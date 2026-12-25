//! A scene is a tree of nodes as JSON. This checks it, knows where each node is at a time, draws it and says what is under the pointer.
use crate::gpu::{Gpu, Laid, Pass, Step};
use crate::ink::{Font, blur};
use crate::shape;
use serde_json::{Map, Value};
use std::collections::HashMap;
use tiny_skia::*;

const COMMON: &str = "id type x y rotation scale pivot alpha visible blend children interactive draggable glow animate transition data";
const SHAPE: &str = "fill stroke strokeWidth dash dashOffset lineCap";
const TYPES: [(&str, &str); 13] = [
    ("group", "width height clip"),
    ("rect", "width height radius"),
    ("circle", "r radius"),
    ("ellipse", "rx ry"),
    ("line", "x1 y1 x2 y2"),
    ("polyline", "points"),
    ("polygon", "points"),
    ("path", "d"),
    ("arc", "r radius start end"),
    ("text", "text fontSize fontWeight align width lineHeight"),
    ("image", "src width height"),
    ("shader", "width height code values"),
    ("particles", "rate burst stretch life speed direction spread gravity size sizeEnd color colorEnd width height"),
];
/// Of the root only.
const ROOT: &str = "width height background fps";

pub struct Node {
    pub id: String,
    pub v: Map<String, Value>,
    pub kind: usize,
    pub up: Option<usize>,
    /// What does not change with the time, worked out once.
    path: Option<Path>,
    /// Text wants the filled shape to stand where its first line begins.
    since: f32,
}

impl Node {
    fn raw(&self, k: &str) -> Option<f32> {
        self.v.get(k).and_then(Value::as_f64).map(|v| v as f32)
    }
    pub fn str(&self, k: &str) -> &str {
        self.v.get(k).and_then(Value::as_str).unwrap_or("")
    }
    pub fn is(&self, k: &str) -> bool {
        self.v.get(k).and_then(Value::as_bool).unwrap_or(false)
    }
    pub fn kind(&self) -> &'static str {
        TYPES[self.kind].0
    }
}

pub struct Scene {
    pub nodes: Vec<Node>,
    pub size: (f32, f32),
    pub fps: f32,
    background: Value,
    /// Numbers on their way after a change, by id and field: from, to, when it began, how long.
    glides: HashMap<(String, String), (f32, f32, f32, f32)>,
    fonts: HashMap<u32, Font>,
    images: HashMap<String, Result<Pixmap, String>>,
    gpu: Option<Result<Gpu, String>>,
    pub map: Pixmap,
    back: Vec<u8>,
    pub mouse: (f32, f32),
    pub wrong: String,
    /// What is on the card for a node: the text it was drawn from, its light and itself with their places, and its numbers there.
    kept: HashMap<String, Kept>,
    count: u64,
    /// Drawn by the processor alone, to compare.
    pub plain: bool,
}

struct Kept {
    from: String,
    /// The number on the card, and the box in the places of the node.
    layers: Vec<(u64, [f32; 4])>,
}

fn near<'a>(word: &str, all: &'a str) -> &'a str {
    let w = word.to_lowercase();
    // How many pairs of letters they share, which finds both a wrong ending and a swapped letter.
    let pairs = |s: &str| s.as_bytes().windows(2).map(<[u8]>::to_vec).collect::<Vec<_>>();
    let mine = pairs(&w);
    all.split(' ').max_by_key(|a| pairs(&a.to_lowercase()).iter().filter(|p| mine.contains(p)).count() * 100 / a.len().max(w.len())).unwrap_or("")
}

pub fn ease(name: &str, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    match name {
        "linear" => t,
        "ease-in" => t * t * t,
        "ease-in-out" => if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (2.0 - 2.0 * t).powi(3) / 2.0 },
        "bounce" => {
            // Four hops, each lower than the one before: where one begins, and how high its lowest point stands.
            let (x, low) = if t < 1.0 / 2.75 { (t, 0.0) } else if t < 2.0 / 2.75 { (t - 1.5 / 2.75, 0.75) } else if t < 2.5 / 2.75 { (t - 2.25 / 2.75, 0.9375) } else { (t - 2.625 / 2.75, 0.984375) };
            7.5625 * x * x + low
        }
        "elastic" => if t == 0.0 || t == 1.0 { t } else { 2f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * 2.0944).sin() + 1.0 },
        _ => 1.0 - (1.0 - t).powi(3),
    }
}
const EASES: &str = "linear ease-in ease-out ease-in-out bounce elastic";
/// The numbers that "animate" and "transition" can move.
const MOVES: &str = "x y rotation scale alpha width height radius r rx ry strokeWidth dashOffset fontSize x1 y1 x2 y2 start end";

impl Scene {
    pub fn new(w: u32, h: u32) -> Scene {
        Scene { nodes: vec![], size: (1600.0, 1000.0), fps: 0.0, background: "#0d0718".into(), glides: HashMap::new(), fonts: HashMap::new(), images: HashMap::new(), gpu: None, map: Pixmap::new(w.max(16), h.max(16)).unwrap(), back: vec![], mouse: (0.0, 0.0), wrong: String::new(), kept: HashMap::new(), count: 0, plain: false }
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        self.map = Pixmap::new(w.max(16), h.max(16)).unwrap();
        self.gpu = None;
        self.kept.clear();
    }

    /// Takes a new scene. One with a mistake is not taken, and what is wrong is said.
    pub fn take(&mut self, v: &Value, now: f32) -> Result<(), String> {
        let root = v.as_object().ok_or("a scene is an object with \"children\"")?;
        let mut nodes = vec![];
        self.read(v, "scene", None, &mut nodes)?;
        let mut seen: HashMap<&str, usize> = HashMap::new();
        for (i, n) in nodes.iter().enumerate() {
            if seen.insert(&n.id, i).is_some() {
                return Err(format!("the id \"{}\" is there twice", n.id));
            }
        }
        let was: HashMap<&str, usize> = self.nodes.iter().enumerate().map(|(i, n)| (n.id.as_str(), i)).collect();
        let mut glides = HashMap::new();
        for n in &mut nodes {
            let Some(old) = was.get(n.id.as_str()).map(|i| &self.nodes[*i]) else {
                n.since = now;
                continue;
            };
            n.since = if old.v.get("animate") == n.v.get("animate") { old.since } else { now };
            let long = n.raw("transition").unwrap_or(0.0) / 1000.0;
            for k in MOVES.split(' ') {
                let key = (n.id.clone(), k.to_string());
                let or = if matches!(k, "scale" | "alpha") { 1.0 } else { 0.0 };
                let (a, b) = (old.raw(k).unwrap_or(or), n.raw(k).unwrap_or(or));
                match self.glides.get(&key) {
                    Some(g) if a == b && now < g.2 + g.3 => { glides.insert(key, *g); }
                    _ if a != b && long > 0.0 => { let from = self.num(old, k, or, now); glides.insert(key, (from, b, now, long)); }
                    _ => {}
                }
            }
        }
        self.glides = glides;
        let n = |k: &str, or: f32| root.get(k).and_then(Value::as_f64).map_or(or, |v| v as f32);
        self.size = (n("width", 1600.0).clamp(1.0, 1e5), n("height", 1000.0).clamp(1.0, 1e5));
        self.fps = n("fps", 0.0).clamp(0.0, 60.0);
        self.background = root.get("background").cloned().unwrap_or("#0d0718".into());
        shape::paint(&self.background, Rect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap(), 1.0, BlendMode::SourceOver).map_err(|e| format!("background: {e}"))?;
        self.nodes = nodes;
        Ok(())
    }

    fn read(&mut self, v: &Value, at: &str, up: Option<usize>, out: &mut Vec<Node>) -> Result<(), String> {
        let o = v.as_object().ok_or_else(|| format!("{at}: a node is an object, and this is {}", v.to_string().chars().take(60).collect::<String>()))?;
        let name = o.get("type").and_then(Value::as_str).unwrap_or("group");
        let kind = TYPES.iter().position(|t| t.0 == name).ok_or_else(|| {
            let all = TYPES.map(|t| t.0).join(" ");
            format!("{at}: there is no type \"{name}\". Did you mean \"{}\"? There are: {all}", near(name, &all))
        })?;
        let say = |e: String| format!("{at} ({name}{}): {e}", o.get("id").and_then(Value::as_str).map_or(String::new(), |i| format!(" \"{i}\"")));
        let fields = format!("{COMMON} {}{}{}", TYPES[kind].1, if matches!(kind, 1..=9) { format!(" {SHAPE}") } else { String::new() }, if up.is_none() { format!(" {ROOT}") } else { String::new() });
        for (k, x) in o {
            if !fields.split(' ').any(|f| f == k) {
                let known = [("color", "fill"), ("colour", "fill"), ("opacity", "alpha"), ("angle", "rotation"), ("lineWidth", "strokeWidth"), ("cornerRadius", "radius"), ("rx", "radius"), ("zIndex", "toFront()")];
                let meant = known.iter().find(|a| a.0 == k).map_or_else(|| near(k, &fields), |a| a.1);
                return Err(say(format!("it has no \"{k}\". Did you mean \"{meant}\"? What is your own goes into \"data\". It has: {fields}")));
            }
            let want = match k.as_str() {
                "id" | "type" | "text" | "d" | "src" | "code" | "align" | "blend" | "lineCap" => ("a text", x.is_string()),
                "children" | "points" | "dash" => ("a list", x.is_array()),
                "visible" | "interactive" | "draggable" | "clip" => ("true or false", x.is_boolean()),
                "fill" | "stroke" | "background" | "color" | "colorEnd" => ("a colour or a gradient", x.is_string() || x.is_object() || x.is_number()),
                "scale" => ("a number or [x, y]", x.is_number() || x.is_array()),
                "pivot" => ("[x, y]", x.is_array()),
                "glow" => ("a number or an object", x.is_number() || x.is_object()),
                "size" | "sizeEnd" | "speed" | "life" => ("a number or [least, most]", x.is_number() || x.is_array()),
                "animate" | "values" => ("an object", x.is_object()),
                "data" => ("", true),
                _ => ("a number", x.is_number()),
            };
            if !want.1 {
                return Err(say(format!("\"{k}\" must be {}, and is {}", want.0, x.to_string().chars().take(60).collect::<String>())));
            }
            if x.as_f64().is_some_and(|n| n.abs() > 1e5) && !matches!(k.as_str(), "fill" | "stroke" | "background" | "color" | "colorEnd") {
                return Err(say(format!("\"{k}\" is {x}, and 100000 is the most")));
            }
        }
        shape::blend(o.get("blend").and_then(Value::as_str).unwrap_or("")).map_err(say)?;
        let b = Rect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap();
        for k in ["fill", "stroke", "color", "colorEnd"] {
            if let Some(p) = o.get(k) {
                shape::paint(p, b, 1.0, BlendMode::SourceOver).map_err(|e| say(format!("\"{k}\": {e}")))?;
            }
        }
        for (k, a) in o.get("animate").and_then(Value::as_object).into_iter().flatten() {
            if !MOVES.split(' ').any(|m| m == k) {
                return Err(say(format!("\"animate\" cannot move \"{k}\". It moves: {MOVES}")));
            }
            let e = a.get("ease").and_then(Value::as_str).unwrap_or("ease-out");
            if !EASES.split(' ').any(|m| m == e) {
                return Err(say(format!("there is no ease \"{e}\". There are: {EASES}")));
            }
            if a.get("to").and_then(Value::as_f64).is_none() || a.get("duration").and_then(Value::as_f64).is_none_or(|d| d <= 0.0) {
                return Err(say(format!("\"animate\": \"{k}\" needs \"to\" and \"duration\" in ms: {{\"from\": 0, \"to\": 360, \"duration\": 2000, \"repeat\": true}}")));
            }
            if let Some(w) = a.as_object().and_then(|a| a.keys().find(|k| !"from to duration delay ease repeat yoyo".split(' ').any(|f| f == *k))) {
                return Err(say(format!("\"animate\" has no \"{w}\". It has: from to duration delay ease repeat yoyo")));
            }
        }
        let mut n = Node { id: o.get("id").and_then(Value::as_str).map_or_else(|| format!("~{at}"), String::from), v: o.clone(), kind, up, path: None, since: 0.0 };
        n.v.remove("children");
        n.path = self.fixed(&n).map_err(say)?;
        if name == "image" {
            let src = n.str("src").to_string();
            let got = self.images.entry(src.clone()).or_insert_with(|| Pixmap::load_png(&src).map_err(|e| format!("\"src\" {src}: {e}. It must be a PNG file")));
            if let Err(e) = got { return Err(say(e.clone())) }
        }
        if name == "shader" {
            let names: Vec<String> = n.v.get("values").and_then(Value::as_object).into_iter().flatten().map(|v| v.0.clone()).collect();
            let (w, h) = (self.map.width(), self.map.height());
            match self.gpu.get_or_insert_with(|| Gpu::new(w, h)) {
                Ok(g) => g.check(&whole(n.str("code")), &all_names(&names)).map_err(|e| say(format!("\"code\": {e}")))?,
                Err(e) => return Err(say(e.clone())),
            }
        }
        let me = out.len();
        out.push(n);
        for (i, k) in o.get("children").and_then(Value::as_array).into_iter().flatten().enumerate() {
            self.read(k, &format!("{at}.children[{i}]"), Some(me), out)?;
        }
        Ok(())
    }

    /// The shapes that no number of "animate" can change.
    fn fixed(&mut self, n: &Node) -> Result<Option<Path>, String> {
        Ok(match n.kind() {
            "path" => Some(shape::path(n.str("d"))?),
            "polyline" | "polygon" => {
                let mut p = PathBuilder::new();
                let list = n.v.get("points").and_then(Value::as_array).ok_or("it needs \"points\": [[0, 0], [10, 20]]")?;
                // Both ways that are in use: pairs, and all numbers in one list.
                let flat: Vec<f32> = list.iter().flat_map(|p| p.as_array().map_or_else(|| vec![p.as_f64()], |a| a.iter().map(Value::as_f64).collect())).map(|v| v.unwrap_or(f64::NAN) as f32).collect();
                if flat.iter().any(|v| !v.is_finite() || v.abs() > 1e6) || flat.len() % 2 != 0 {
                    return Err("\"points\" is a list of pairs of numbers".into());
                }
                flat.chunks_exact(2).enumerate().for_each(|(i, q)| if i == 0 { p.move_to(q[0], q[1]) } else { p.line_to(q[0], q[1]) });
                if n.kind() == "polygon" { p.close() }
                p.finish()
            }
            _ => None,
        })
    }

    fn num(&self, n: &Node, k: &str, or: f32, now: f32) -> f32 {
        if let Some(a) = n.v.get("animate").and_then(|a| a.get(k)) {
            let f = |k: &str, or: f32| a.get(k).and_then(Value::as_f64).map_or(or, |v| v as f32);
            let raw = n.raw(k).unwrap_or(or);
            let (from, to, long) = (f("from", raw), f("to", raw), f("duration", 1000.0) / 1000.0);
            let t = (now - n.since - f("delay", 0.0) / 1000.0).max(0.0) / long;
            let times = match a.get("repeat") { Some(Value::Bool(true)) => f32::INFINITY, Some(r) => r.as_f64().map_or(1.0, |r| r as f32 + 1.0), None => 1.0 };
            let (turn, part) = if t >= times { ((times - 1.0).max(0.0), 1.0) } else { (t.floor(), t.fract()) };
            let part = if a.get("yoyo").and_then(Value::as_bool).unwrap_or(false) && turn as i64 % 2 == 1 { 1.0 - part } else { part };
            return from + (to - from) * ease(a.get("ease").and_then(Value::as_str).unwrap_or("ease-out"), part);
        }
        if let Some(g) = self.glides.get(&(n.id.clone(), k.to_string())) {
            return g.0 + (g.1 - g.0) * ease("ease-out", (now - g.2) / g.3);
        }
        n.raw(k).unwrap_or(or)
    }

    /// For what a hand moves: it is there at once.
    pub fn place(&mut self, i: usize, x: f32, y: f32, now: f32, home: Option<(f32, f32)>) {
        let id = self.nodes[i].id.clone();
        for (k, v, h) in [("x", x, home.map(|h| h.0)), ("y", y, home.map(|h| h.1))] {
            match h {
                Some(h) => { self.nodes[i].v.insert(k.into(), h.into()); self.glides.insert((id.clone(), k.into()), (v, h, now, 0.2)); }
                None => { self.nodes[i].v.insert(k.into(), v.into()); self.glides.remove(&(id.clone(), k.to_string())); }
            }
        }
    }

    fn view(&self) -> Transform {
        let (w, h) = (self.map.width() as f32, self.map.height() as f32);
        let k = (w / self.size.0).min(h / self.size.1);
        Transform::from_row(k, 0.0, 0.0, k, (w - self.size.0 * k) / 2.0, (h - self.size.1 * k) / 2.0)
    }

    /// From a pixel of the picture to a place in the scene.
    pub fn world(&self, x: f32, y: f32) -> (f32, f32) {
        let v = self.view();
        ((x - v.tx) / v.sx, (y - v.ty) / v.sx)
    }

    pub fn pixel(&self, x: f32, y: f32) -> (f32, f32) {
        let v = self.view();
        (x * v.sx + v.tx, y * v.sx + v.ty)
    }

    pub fn stands(&self, i: usize, now: f32) -> (f32, f32) {
        (self.num(&self.nodes[i], "x", 0.0, now), self.num(&self.nodes[i], "y", 0.0, now))
    }

    /// A pixel in the places of the box round a node.
    pub fn inside(&self, i: usize, x: f32, y: f32, now: f32) -> (f32, f32) {
        let up = self.nodes[i].up.map_or(self.view(), |u| self.all(now)[u].0);
        let mut p = Point::from_xy(x, y);
        if let Some(t) = up.invert() { t.map_point(&mut p) }
        (p.x, p.y)
    }

    fn own(&self, n: &Node, now: f32) -> Transform {
        let f = |k: &str, or: f32| self.num(n, k, or, now);
        let two = |k: &str| n.v.get(k).and_then(Value::as_array).map(|a| (a.first().and_then(Value::as_f64).unwrap_or(0.0) as f32, a.get(1).and_then(Value::as_f64).unwrap_or(0.0) as f32));
        let (sx, sy) = two("scale").unwrap_or_else(|| { let s = f("scale", 1.0); (s, s) });
        let p = two("pivot").unwrap_or((0.0, 0.0));
        Transform::from_translate(-p.0, -p.1).post_concat(Transform::from_scale(sx, sy)).post_concat(Transform::from_rotate(f("rotation", 0.0))).post_concat(Transform::from_translate(f("x", 0.0), f("y", 0.0)))
    }

    /// Where every node is, in pixels, how solid it is, and whether it is seen.
    fn all(&self, now: f32) -> Vec<(Transform, f32, bool)> {
        let mut out: Vec<(Transform, f32, bool)> = Vec::with_capacity(self.nodes.len());
        for n in &self.nodes {
            let up = n.up.map_or((self.view(), 1.0, true), |u| out[u]);
            out.push((self.own(n, now).post_concat(up.0), up.1 * self.num(n, "alpha", 1.0, now).clamp(0.0, 1.0), up.2 && n.v.get("visible").and_then(Value::as_bool).unwrap_or(true)));
        }
        out
    }

    fn font(&mut self, weight: f32) -> &Font {
        self.fonts.entry(weight as u32).or_insert_with(|| Font::new(weight))
    }

    /// The outline of a node in its own places, at a time.
    fn outline(&mut self, i: usize, now: f32) -> Option<Path> {
        let n = &self.nodes[i];
        let f = |k: &str, or: f32| self.num(n, k, or, now);
        match n.kind() {
            "rect" => { let (w, h) = (f("width", 100.0), f("height", 100.0)); if f("radius", 0.0) > 0.0 { crate::ink::card(0.0, 0.0, w, h, f("radius", 0.0)) } else { Rect::from_xywh(0.0, 0.0, w, h).map(PathBuilder::from_rect) } }
            "circle" => PathBuilder::from_circle(0.0, 0.0, f("r", f("radius", 50.0))),
            "ellipse" => { let (a, b) = (f("rx", 50.0), f("ry", 30.0)); Rect::from_xywh(-a, -b, 2.0 * a, 2.0 * b).and_then(PathBuilder::from_oval) }
            "arc" => {
                let (r, from, to) = (f("r", f("radius", 50.0)), f("start", 0.0), f("end", 90.0));
                let by = (to - from).clamp(-359.99, 359.99);
                let at = |a: f32| (r * a.to_radians().cos(), r * a.to_radians().sin());
                let ((x, y), (u, v)) = (at(from), at(from + by));
                if by.abs() < 0.01 { return None }
                shape::path(&format!("M{x} {y}A{r} {r} 0 {} {} {u} {v}", (by.abs() > 180.0) as u8, (by > 0.0) as u8)).ok()
            }
            "line" => { let mut p = PathBuilder::new(); p.move_to(f("x1", 0.0), f("y1", 0.0)); p.line_to(f("x2", 100.0), f("y2", 0.0)); p.finish() }
            "text" => {
                let (size, weight, width, tall) = (f("fontSize", 24.0), n.raw("fontWeight").unwrap_or(450.0).clamp(100.0, 900.0), n.raw("width"), n.raw("lineHeight").unwrap_or(1.3));
                let (text, align) = (n.str("text").to_string(), n.str("align").to_string());
                let font = self.font(weight);
                let mut lines = vec![];
                for l in text.split('\n') {
                    let mut line = String::new();
                    for w in l.split_inclusive(' ') {
                        if width.is_some_and(|m| !line.is_empty() && font.width(&format!("{line}{}", w.trim_end()), size) > m) { lines.push(std::mem::take(&mut line)) }
                        line += w;
                    }
                    lines.push(line);
                }
                let mut all = PathBuilder::new();
                for (k, l) in lines.iter().enumerate() {
                    let l = l.trim_end();
                    let part = match align.as_str() { "center" | "middle" => 0.5, "right" | "end" => 1.0, _ => 0.0 };
                    let x = part * (width.unwrap_or(0.0) - font.width(l, size));
                    if let Some(p) = font.text(l, x, size * (0.98 + k as f32 * tall), size) { all.push_path(&p) }
                }
                all.finish()
            }
            _ => n.path.clone(),
        }
    }

    pub fn moves(&self, now: f32) -> bool {
        self.glides.values().any(|g| now < g.2 + g.3)
            || self.nodes.iter().any(|n| n.kind() == "shader" || n.kind() == "particles" && (n.raw("burst").is_none() || now < n.since + 2.0f32.max(n.v.get("life").map_or(2.0, |l| l.as_f64().or(l.get(1).and_then(Value::as_f64)).unwrap_or(2000.0) as f32 / 1000.0))) || n.v.get("animate").and_then(Value::as_object).is_some_and(|a| a.values().any(|a| {
                let f = |k: &str| a.get(k).and_then(Value::as_f64).unwrap_or(0.0) as f32 / 1000.0;
                match a.get("repeat") { Some(Value::Bool(true)) => true, r => now < n.since + f("delay") + f("duration") * (1.0 + r.and_then(Value::as_f64).unwrap_or(0.0) as f32) + 0.02 }
            })))
    }

    /// The topmost node under a pixel that hears the hand, itself or a box round it.
    pub fn hit(&mut self, x: f32, y: f32, now: f32) -> Option<usize> {
        let all = self.all(now);
        for i in (0..self.nodes.len()).rev() {
            let hears = std::iter::successors(Some(i), |i| self.nodes[*i].up).find(|i| self.nodes[*i].is("interactive") || self.nodes[*i].is("draggable"));
            let (Some(h), (t, _, true)) = (hears, all[i]) else { continue };
            let Some(back) = t.invert() else { continue };
            let mut p = Point::from_xy(x, y);
            back.map_point(&mut p);
            let n = &self.nodes[i];
            let all_of = if n.kind() == "shader" { self.size } else { (0.0, 0.0) };
            let (w, hh) = (self.num(n, "width", all_of.0, now), self.num(n, "height", all_of.1, now));
            let inside = match n.kind() {
                "circle" => p.x.hypot(p.y) <= self.num(n, "r", self.num(n, "radius", 50.0, now), now),
                "group" | "image" | "shader" | "particles" => w > 0.0 && (0.0..=w).contains(&p.x) && (0.0..=hh).contains(&p.y),
                _ => {
                    // A thin line is hard to hit, so it has a few pixels more.
                    let more = n.raw("strokeWidth").unwrap_or(0.0) / 2.0 + if matches!(n.kind(), "line" | "polyline" | "path" | "arc") { 4.0 } else { 0.0 };
                    self.outline(i, now).is_some_and(|o| { let b = o.bounds(); p.x >= b.left() - more && p.x <= b.right() + more && p.y >= b.top() - more && p.y <= b.bottom() + more })
                }
            };
            if inside { return Some(h) }
        }
        None
    }

    /// The middle of a node in pixels, for the tests.
    pub fn middle(&mut self, id: &str, now: f32) -> Option<(f32, f32)> {
        let i = self.nodes.iter().position(|n| n.id == id)?;
        let t = self.all(now)[i].0;
        let n = &self.nodes[i];
        let (w, h) = (self.num(n, "width", 0.0, now), self.num(n, "height", 0.0, now));
        let mut p = match n.kind() {
            "group" | "image" | "shader" | "particles" => {
                // A box without a size has the middle of the first thing in it.
                if w == 0.0 && let Some(k) = self.nodes.iter().position(|k| k.up == Some(i)) { let id = self.nodes[k].id.clone(); return self.middle(&id, now) }
                Point::from_xy(w / 2.0, h / 2.0)
            }
            _ => { let b = self.outline(i, now)?.bounds(); Point::from_xy((b.left() + b.right()) / 2.0, (b.top() + b.bottom()) / 2.0) }
        };
        t.map_point(&mut p);
        Some((p.x, p.y))
    }

    pub fn draw(&mut self, now: f32) -> Result<(), String> {
        let full = Rect::from_xywh(0.0, 0.0, self.map.width() as f32, self.map.height() as f32).unwrap();
        self.map.fill(Color::BLACK);
        let ground = shape::paint(&self.background, full, 1.0, BlendMode::SourceOver)?;
        self.map.fill_rect(full, &ground, Transform::identity(), None);
        let all = self.all(now);
        let mut clips: HashMap<usize, Option<Mask>> = HashMap::new();
        for i in 0..self.nodes.len() {
            let (t, alpha, seen) = all[i];
            if !seen || alpha <= 0.0 { continue }
            // Every box round it that cuts off, in one mask.
            if self.nodes[i].kind() == "group" && self.nodes[i].is("clip") {
                let mut m = self.clip_of(i, &clips).cloned().unwrap_or_else(|| { let mut m = Mask::new(self.map.width(), self.map.height()).unwrap(); m.fill_path(&PathBuilder::from_rect(full), FillRule::Winding, false, Transform::identity()); m });
                let n = &self.nodes[i];
                if let Some(r) = Rect::from_xywh(0.0, 0.0, self.num(n, "width", 0.0, now), self.num(n, "height", 0.0, now)) { m.intersect_path(&PathBuilder::from_rect(r), FillRule::Winding, true, t) }
                clips.insert(i, Some(m));
                continue;
            }
            let path = self.outline(i, now);
            let mask = self.clip_of(i, &clips);
            let n = &self.nodes[i];
            let mode = shape::blend(n.str("blend"))?;
            match n.kind() {
                "group" => {}
                "shader" => self.shader(i, t, alpha, now)?,
                "particles" => self.particles(i, t, alpha, now)?,
                "image" => {
                    if let Some(Ok(img)) = self.images.get(n.str("src")) {
                        let (w, h) = (self.num(n, "width", img.width() as f32, now), self.num(n, "height", img.height() as f32, now));
                        let t = t.pre_scale(w / img.width() as f32, h / img.height() as f32);
                        self.map.draw_pixmap(0, 0, img.as_ref(), &PixmapPaint { opacity: alpha, blend_mode: mode, quality: FilterQuality::Bilinear }, t, mask);
                    }
                }
                kind => {
                    let Some(path) = path else { continue };
                    let b = path.bounds();
                    let line = Stroke { width: self.num(n, "strokeWidth", 2.0, now).max(0.0), line_cap: if n.str("lineCap") == "butt" { LineCap::Butt } else { LineCap::Round }, line_join: LineJoin::Round, dash: n.v.get("dash").and_then(Value::as_array).and_then(|d| StrokeDash::new(d.iter().map(|v| v.as_f64().unwrap_or(0.0) as f32).collect(), self.num(n, "dashOffset", 0.0, now))), ..Default::default() };
                    let white = Value::from("#f1eaff");
                    // What nobody gave a paint is seen, and a line has no inside.
                    let (fill, stroke) = (n.v.get("fill"), n.v.get("stroke"));
                    let open = matches!(kind, "line" | "polyline" | "arc");
                    let fill = if open { None } else { fill.or(if stroke.is_none() { Some(&white) } else { None }) };
                    let stroke = stroke.or(if open { Some(n.v.get("fill").unwrap_or(&white)) } else { None });
                    if let Some(g) = n.v.get("glow") {
                        let f = |k: &str, or: f32| g.get(k).and_then(Value::as_f64).map_or(or, |v| v as f32);
                        let (size, power) = (g.as_f64().map_or(f("size", 20.0), |v| v as f32), f("strength", 1.0));
                        let c = g.get("color").unwrap_or(stroke.or(fill).unwrap_or(&white)).clone();
                        let (p, l) = (shape::paint(&c, b, alpha, BlendMode::SourceOver)?, stroke.map(|_| line.clone()));
                        glow(&mut self.map, &path, &p, l, t, size, power);
                    }
                    if let Some(c) = fill { self.map.fill_path(&path, &shape::paint(c, b, alpha, mode)?, FillRule::Winding, t, mask) }
                    if let Some(c) = stroke { self.map.stroke_path(&path, &shape::paint(c, b, alpha, mode)?, &line, t, mask) }
                }
            }
        }
        Ok(())
    }

    fn clip_of<'a>(&self, i: usize, clips: &'a HashMap<usize, Option<Mask>>) -> Option<&'a Mask> {
        std::iter::successors(self.nodes[i].up, |i| self.nodes[*i].up).find_map(|u| clips.get(&u)).and_then(Option::as_ref)
    }

    /// The whole text of a node's shader, its place in pixels, its time, and its values.
    fn effect(&self, i: usize, t: Transform, alpha: f32, now: f32) -> (String, (f32, f32, f32, f32), f32, Vec<(String, f32)>) {
        let n = &self.nodes[i];
        let (w, h) = (self.num(n, "width", self.size.0, now), self.num(n, "height", self.size.1, now));
        let rect = (t.tx, t.ty, w * t.sx, h * t.sy);
        let mut values: Vec<(String, f32)> = n.v.get("values").and_then(Value::as_object).into_iter().flatten().map(|(k, v)| (k.clone(), v.as_f64().unwrap_or(0.0) as f32)).collect();
        let full = self.map.height() as f32;
        values.extend(PLACE.split(' ').map(String::from).zip([rect.0, full - rect.1 - rect.3, rect.2, rect.3, alpha]));
        (whole(n.str("code")), rect, now - n.since, values)
    }

    /// A shader sees all that is under it and lies in its place in the order, so what comes after it is drawn over it.
    fn shader(&mut self, i: usize, t: Transform, alpha: f32, now: f32) -> Result<(), String> {
        let (code, rect, time, values) = self.effect(i, t, alpha, now);
        let (pw, ph) = (self.map.width(), self.map.height());
        self.back.resize((pw * ph * 4) as usize, 0);
        let pass = Pass { code: &code, rect, time, mouse: self.mouse, values: &values };
        if let Ok(g) = self.gpu.get_or_insert_with(|| Gpu::new(pw, ph)) {
            g.run(self.map.data(), &[pass], &mut self.back)?;
            self.map.data_mut().copy_from_slice(&self.back);
        }
        Ok(())
    }

    /// Each one is a function of its number and the time, so nothing is kept from frame to frame: x, y, how large, and its light.
    fn sparks(&self, i: usize, t: Transform, alpha: f32, now: f32) -> Result<Vec<(f32, f32, f32, [f32; 3], (f32, f32))>, String> {
        let n = &self.nodes[i];
        let span = |k: &str, a: f32, b: f32| match n.v.get(k) { Some(Value::Array(v)) => (v.first().and_then(Value::as_f64).unwrap_or(a as f64) as f32, v.get(1).and_then(Value::as_f64).unwrap_or(b as f64) as f32), Some(v) => { let v = v.as_f64().unwrap_or(0.0) as f32; (v, v) } None => (a, b) };
        let (life, speed, size, end) = ({ let l = span("life", 1000.0, 2000.0); (l.0 / 1000.0, l.1 / 1000.0) }, span("speed", 40.0, 120.0), span("size", 2.0, 5.0), span("sizeEnd", 0.0, 0.0));
        let (rate, dir, spread, fall) = (n.raw("rate").unwrap_or(100.0).clamp(0.0, 50000.0), n.raw("direction").unwrap_or(-90.0).to_radians(), n.raw("spread").unwrap_or(360.0).to_radians(), n.raw("gravity").unwrap_or(0.0));
        let c = |k: &str, or: &str| shape::colour(n.v.get(k).and_then(Value::as_str).unwrap_or(or));
        let a = c("color", "#ff5e87")?;
        let b = n.v.get("colorEnd").map_or(Ok(a), |_| c("colorEnd", ""))?;
        let (bw, bh) = (n.raw("width").unwrap_or(0.0), n.raw("height").unwrap_or(0.0));
        let age = now - n.since;
        // Those of a burst are all born at once, the others one after the other.
        let burst = n.raw("burst").unwrap_or(0.0).clamp(0.0, 50000.0) as u32;
        let rate = if burst > 0 { 0.0 } else { rate };
        let (first, last) = if burst > 0 { (0, burst) } else { (((age - life.1) * rate).max(0.0) as u32, (age * rate) as u32) };
        let k = (t.sx * t.sx + t.ky * t.ky).sqrt();
        Ok((first..last).filter_map(|p| {
            let r = |s: u32| { let v = (p ^ s.wrapping_mul(0x9e37_79b9)).wrapping_mul(0x85eb_ca6b); let v = (v ^ v >> 13).wrapping_mul(0xc2b2_ae35); (v ^ v >> 16) as f32 / u32::MAX as f32 };
            let mix = |s: (f32, f32), x: u32| s.0 + (s.1 - s.0) * r(x);
            let (old, whole) = (if burst > 0 { age } else { age - p as f32 / rate }, mix(life, 1).max(0.01));
            let part = old / whole;
            if !(0.0..1.0).contains(&part) { return None }
            let (to, fast) = (dir + (r(2) - 0.5) * spread, mix(speed, 3));
            let mut at = Point::from_xy(r(4) * bw + to.cos() * fast * old, r(5) * bh + to.sin() * fast * old + 0.5 * fall * old * old);
            t.map_point(&mut at);
            let s = ((mix(size, 6) * (1.0 - part) + mix(end, 7) * part) * k).max(0.3);
            let solid = (a[3] + (b[3] - a[3]) * part) * alpha * (1.0 - part * part) * (part * 12.0).min(1.0);
            // Which way it flies in pixels, for one that is drawn as a streak.
            let (u, v) = (to.cos() * fast, to.sin() * fast + fall * old);
            let way = Point::from_xy(t.sx * u + t.kx * v, t.ky * u + t.sy * v);
            let long = way.x.hypot(way.y).max(1e-3);
            Some((at.x, at.y, s, [0, 1, 2].map(|c| (a[c] + (b[c] - a[c]) * part) * solid), (way.x / long, way.y / long)))
        }).collect())
    }

    fn particles(&mut self, i: usize, t: Transform, alpha: f32, now: f32) -> Result<(), String> {
        let all = self.sparks(i, t, alpha, now)?;
        let (w, h) = (self.map.width() as i32, self.map.height() as i32);
        let data = self.map.data_mut();
        for (px, py, s, col, _) in all {
            let reach = s.ceil() as i32 + 1;
            // Light on light, which is what sparks are: added to what is there.
            for y in (py as i32 - reach).max(0)..(py as i32 + reach + 1).min(h) {
                for x in (px as i32 - reach).max(0)..(px as i32 + reach + 1).min(w) {
                    let d = ((x as f32 + 0.5 - px).powi(2) + (y as f32 + 0.5 - py).powi(2)) / (s * s);
                    if d < 1.0 {
                        let f = (1.0 - d) * (1.0 - d) * 256.0;
                        let q = &mut data[((y * w + x) * 4) as usize..][..3];
                        q.iter_mut().zip(col).for_each(|(q, c)| *q = q.saturating_add((c * f) as u8));
                    }
                }
            }
        }
        Ok(())
    }

    /// The whole scene on the graphics card, into out. A shape is drawn by the processor once, with its light, and after that the card only
    /// lays it down. False if there is something that this way cannot do, such as clipping and most ways of blending.
    pub fn on_card(&mut self, now: f32, out: &mut [u8]) -> Result<bool, String> {
        if self.plain || !self.wrong.is_empty() || self.nodes.iter().any(|n| n.is("clip") || !matches!(n.str("blend"), "" | "normal" | "add" | "lighter")) {
            return Ok(false);
        }
        let (w, h) = (self.map.width(), self.map.height());
        if self.gpu.get_or_insert_with(|| Gpu::new(w, h)).is_err() {
            return Ok(false);
        }
        let all = self.all(now);
        // What each step is, before the borrow of the card: a sprite, or the number of a node with an effect.
        enum Do { Lay(u64, Vec<Laid>), Effect(usize) }
        let mut todo = vec![];
        let ground = self.background.to_string();
        if self.kept.get("\0ground").is_none_or(|k| k.from != ground) {
            let full = Rect::from_xywh(0.0, 0.0, w as f32, h as f32).unwrap();
            // A ground is soft, so a small one that the card makes large would do, but for the steps between so few shades.
            let mut m = Pixmap::new(w, h).unwrap();
            m.fill(Color::BLACK);
            m.fill_rect(full, &shape::paint(&self.background, full, 1.0, BlendMode::SourceOver)?, Transform::identity(), None);
            // A grain of one step hides the steps between so few shades.
            for (i, p) in m.data_mut().chunks_exact_mut(4).enumerate() {
                let g = ((i as u32).wrapping_mul(0x9e37_79b1).rotate_left(13).wrapping_mul(0x85eb_ca6b) >> 30) as u8;
                p[..3].iter_mut().for_each(|c| *c = c.saturating_add(g / 2).saturating_sub(g / 3));
            }
            self.keep("\0ground", ground, vec![(m, [0.0, 0.0, w as f32, h as f32])])?;
        }
        if self.kept.get("\0spark").is_none() {
            let mut m = Pixmap::new(64, 64).unwrap();
            for (i, p) in m.data_mut().chunks_exact_mut(4).enumerate() {
                let d = (((i % 64) as f32 - 31.5).powi(2) + ((i / 64) as f32 - 31.5).powi(2)) / 1024.0;
                p.fill(((1.0 - d).max(0.0).powi(2) * 255.0) as u8);
            }
            self.keep("\0spark", String::new(), vec![(m, [0.0; 4])])?;
        }
        todo.push(Do::Lay(self.kept["\0ground"].layers[0].0, vec![Laid { sides: [w as f32, 0.0, 0.0, h as f32], corner: [0.0; 4], tint: [1.0; 4] }]));
        for i in 0..self.nodes.len() {
            let (t, alpha, seen) = all[i];
            if !seen || alpha <= 0.0 { continue }
            let kind = self.nodes[i].kind();
            match kind {
                "group" => {}
                "shader" => todo.push(Do::Effect(i)),
                "particles" => {
                    let id = self.kept["\0spark"].layers[0].0;
                    let long = self.nodes[i].raw("stretch").unwrap_or(1.0).clamp(1.0, 100.0);
                    todo.push(Do::Lay(id, self.sparks(i, t, alpha, now)?.into_iter().map(|(x, y, s, c, (u, v))| (x, y, s, c, [u * s * long, v * s * long, -v * s, u * s])).map(|(x, y, _, c, [a, b, d, e])| Laid { sides: [2.0 * a, 2.0 * b, 2.0 * d, 2.0 * e], corner: [x - a - d, y - b - e, 0.0, 0.0], tint: [c[0], c[1], c[2], 0.0] }).collect()));
                }
                _ => {
                    let zoom = (t.sx * t.sx + t.ky * t.ky).sqrt();
                    let n = &self.nodes[i];
                    // Where it is, how it is turned and how solid it is are for the card. All else makes another picture. It may grow by a tenth
                    // before it is drawn anew.
                    let mut from = format!("{kind}{:.0}", (zoom.max(1e-3).ln() / 0.0953).ceil());
                    for (k, v) in &n.v {
                        if !["x", "y", "rotation", "alpha", "scale", "pivot", "animate", "transition", "interactive", "draggable", "data", "visible", "blend"].contains(&k.as_str()) { from += &format!(" {k}={v}") }
                    }
                    for k in ["width", "height", "radius", "r", "rx", "ry", "strokeWidth", "dashOffset", "fontSize", "x1", "y1", "x2", "y2", "start", "end"] {
                        if n.v.get("animate").is_some_and(|a| a.get(k).is_some()) || self.glides.contains_key(&(n.id.clone(), k.to_string())) { from += &format!(" {k}:{}", self.num(n, k, 0.0, now)) }
                    }
                    let id = n.id.clone();
                    if self.kept.get(&id).is_none_or(|k| k.from != from) {
                        let made = self.shape(i, now, 1.1f32.powf((zoom.max(1e-3).ln() / 0.0953).ceil()))?;
                        self.keep(&id, from, made)?;
                    }
                    let add = matches!(self.nodes[i].str("blend"), "add" | "lighter");
                    for (id, b) in &self.kept[&id].layers {
                        let (mut p, mut q, mut r) = (Point::from_xy(b[0], b[1]), Point::from_xy(b[0] + b[2], b[1]), Point::from_xy(b[0], b[1] + b[3]));
                        t.map_point(&mut p);
                        t.map_point(&mut q);
                        t.map_point(&mut r);
                        todo.push(Do::Lay(*id, vec![Laid { sides: [q.x - p.x, q.y - p.y, r.x - p.x, r.y - p.y], corner: [p.x, p.y, 0.0, 0.0], tint: [alpha, alpha, alpha, if add { 0.0 } else { alpha }] }]));
                    }
                }
            }
        }
        // What is gone from the scene goes from the card.
        let there: std::collections::HashSet<&str> = self.nodes.iter().map(|n| n.id.as_str()).chain(["\0ground", "\0spark"]).collect();
        self.kept.retain(|k, _| there.contains(k.as_str()));
        let ids: std::collections::HashSet<u64> = self.kept.values().flat_map(|k| k.layers.iter().map(|l| l.0)).collect();
        type Values = Vec<(String, f32)>;
        let effects: Vec<Option<(String, (f32, f32, f32, f32), f32, Values)>> = todo.iter().map(|d| if let Do::Effect(i) = d { Some(self.effect(*i, all[*i].0, all[*i].1, now)) } else { None }).collect();
        let steps: Vec<Step> = todo.into_iter().zip(&effects).map(|(d, e)| match (d, e) {
            (Do::Lay(id, l), _) => Step::Sprite(id, l),
            (_, Some((code, rect, time, values))) => Step::Effect(Pass { code, rect: *rect, time: *time, mouse: self.mouse, values }),
            _ => unreachable!(),
        }).collect();
        if let Some(Ok(g)) = &mut self.gpu {
            g.keep(|id| ids.contains(&id));
            g.scene(&steps, out)?;
        }
        Ok(true)
    }

    fn keep(&mut self, id: &str, from: String, made: Vec<(Pixmap, [f32; 4])>) -> Result<(), String> {
        let mut layers = vec![];
        for (m, b) in made {
            self.count += 1;
            if let Some(Ok(g)) = &mut self.gpu { g.sprite(self.count, (m.width() as usize, m.height() as usize), m.data())? }
            layers.push((self.count, b));
        }
        self.kept.insert(id.into(), Kept { from, layers });
        Ok(())
    }

    /// A shape by itself, k pixels for one of its own: its light, four times smaller, and then its body.
    fn shape(&mut self, i: usize, now: f32, k: f32) -> Result<Vec<(Pixmap, [f32; 4])>, String> {
        if self.nodes[i].kind() == "image" {
            let n = &self.nodes[i];
            let Some(Ok(img)) = self.images.get(n.str("src")) else { return Ok(vec![]) };
            let (w, h) = (self.num(n, "width", img.width() as f32, now), self.num(n, "height", img.height() as f32, now));
            return Ok(vec![(img.clone(), [0.0, 0.0, w, h])]);
        }
        let Some(path) = self.outline(i, now) else { return Ok(vec![]) };
        let n = &self.nodes[i];
        let look = self.look(n, now, &path)?;
        let b = path.bounds();
        // No larger than twice the window, whatever it is.
        let most = 2.0 * self.map.width().max(self.map.height()) as f32;
        let mut out = vec![];
        let mut layer = |k: f32, more: f32, draw: &mut dyn FnMut(&mut Pixmap, Transform)| {
            let k = k.min(most / (b.width().max(b.height()) + 2.0 * more).max(1.0));
            let more = more + 2.0 / k;
            let (x, y, w, h) = (b.left() - more, b.top() - more, b.width() + 2.0 * more, b.height() + 2.0 * more);
            let (pw, ph) = ((w * k).ceil().max(1.0), (h * k).ceil().max(1.0));
            if let Some(mut m) = Pixmap::new(pw as u32, ph as u32) {
                draw(&mut m, Transform::from_row(k, 0.0, 0.0, k, -x * k, -y * k));
                out.push((m, [x, y, pw / k, ph / k]));
            }
        };
        let wide = if look.stroke.is_some() { look.line.width / 2.0 } else { 0.0 };
        if let Some((paint, size, power)) = &look.glow {
            let size = size.min(400.0 / k);
            layer(k / 4.0, size * 1.5 + wide, &mut |m, t| {
                match look.stroke.is_some() {
                    true => m.stroke_path(&path, paint, &Stroke { width: look.line.width + 2.0 / k, ..look.line.clone() }, t, None),
                    false => m.fill_path(&path, paint, FillRule::Winding, t, None),
                }
                let mut v: Vec<[f32; 4]> = m.pixels().iter().map(|p| [p.red() as f32, p.green() as f32, p.blue() as f32, 0.0]).collect();
                blur(&mut v, m.width() as usize, (size * k / 8.0).round().max(1.0) as usize);
                // No cover of its own, so the card adds it as light.
                m.data_mut().chunks_exact_mut(4).zip(&v).for_each(|(p, v)| { for c in 0..3 { p[c] = (v[c] * power * 1.6).min(255.0) as u8 } p[3] = 0 });
            });
        }
        layer(k, wide, &mut |m, t| {
            if let Some(p) = &look.fill { m.fill_path(&path, p, FillRule::Winding, t, None) }
            if let Some(p) = &look.stroke { m.stroke_path(&path, p, &look.line, t, None) }
        });
        Ok(out)
    }

    /// The paints of a shape at full strength, and its light: paint, reach and strength.
    fn look(&self, n: &Node, now: f32, path: &Path) -> Result<Look, String> {
        let b = path.bounds();
        let line = Stroke { width: self.num(n, "strokeWidth", 2.0, now).max(0.0), line_cap: if n.str("lineCap") == "butt" { LineCap::Butt } else { LineCap::Round }, line_join: LineJoin::Round, dash: n.v.get("dash").and_then(Value::as_array).and_then(|d| StrokeDash::new(d.iter().map(|v| v.as_f64().unwrap_or(0.0) as f32).collect(), self.num(n, "dashOffset", 0.0, now))), ..Default::default() };
        let white = Value::from("#f1eaff");
        // What nobody gave a paint is seen, and a line has no inside.
        let open = matches!(n.kind(), "line" | "polyline" | "arc");
        let (own, edge) = (n.v.get("fill"), n.v.get("stroke"));
        let fill = if open { None } else { own.or(if edge.is_none() { Some(&white) } else { None }) };
        let stroke = edge.or(if open { Some(own.unwrap_or(&white)) } else { None });
        let paint = |v: &Value| shape::paint(v, b, 1.0, BlendMode::SourceOver);
        let glow = match n.v.get("glow") {
            Some(g) => {
                let f = |k: &str, or: f32| g.get(k).and_then(Value::as_f64).map_or(or, |v| v as f32);
                Some((paint(g.get("color").unwrap_or(stroke.or(fill).unwrap_or(&white)))?, g.as_f64().map_or(f("size", 20.0), |v| v as f32).max(1.0), f("strength", 1.0)))
            }
            None => None,
        };
        Ok(Look { fill: fill.map(paint).transpose()?, stroke: stroke.map(paint).transpose()?, line, glow })
    }

    /// What is wrong, over the last good scene.
    pub fn oops(&mut self) {
        let text = self.wrong.clone();
        let w = self.map.width() as f32;
        let font = self.font(450.0);
        let (mut lines, mut line) = (vec![], String::new());
        for word in text.split_inclusive([' ', '\n']) {
            if font.width(&format!("{line}{word}"), 24.0) > w - 140.0 { lines.push(std::mem::take(&mut line)) }
            line += word.trim_end_matches('\n');
            if word.ends_with('\n') { lines.push(std::mem::take(&mut line)) }
        }
        lines.push(line);
        lines.truncate(10);
        let paths: Vec<Path> = lines.iter().enumerate().filter_map(|(i, l)| font.text(l, 70.0, 82.0 + i as f32 * 34.0, 24.0)).collect();
        let edge = crate::ink::card(40.0, 40.0, w - 80.0, 36.0 + lines.len() as f32 * 34.0, 18.0).unwrap();
        let p = |c: u32, a: f32| Paint { shader: Shader::SolidColor(crate::ink::colour(c, a)), ..Default::default() };
        self.map.fill_path(&edge, &p(0x10081e, 0.95), FillRule::Winding, Transform::identity(), None);
        self.map.stroke_path(&edge, &p(crate::ink::RED, 1.0), &crate::ink::round(2.0), Transform::identity(), None);
        paths.iter().for_each(|t| self.map.fill_path(t, &p(crate::ink::INK, 1.0), FillRule::Winding, Transform::identity(), None));
    }
}

struct Look {
    fill: Option<Paint<'static>>,
    stroke: Option<Paint<'static>>,
    line: Stroke,
    glow: Option<(Paint<'static>, f32, f32)>,
}

/// Where a node with a shader is, which its author does not hear of.
const PLACE: &str = "nodeX nodeY nodeW nodeH nodeAlpha";
fn all_names(own: &[String]) -> Vec<String> {
    own.iter().cloned().chain(PLACE.split(' ').map(String::from)).collect()
}

/// The author's text sees a picture as large as its node, with its own corner, and is laid over what is there by the alpha it gives.
fn whole(code: &str) -> String {
    format!("vec2 nodeFull;
vec4 nodeTexture(texture2d<float> t, vec2 uv) {{ return texture(t, (vec2(nodeX, nodeY) + uv * vec2(nodeW, nodeH)) / nodeFull); }}
#define mainImage nodeImage
#define texture nodeTexture
#line 1 \"effect\"
{code}
#undef mainImage
#undef texture
void mainImage(out vec4 c, in vec2 at) {{
nodeFull = iResolution.xy; vec4 under = texture(iChannel0, at / nodeFull); vec4 over = vec4(0.0, 0.0, 0.0, 1.0);
iResolution = vec3(nodeW, nodeH, 1.0); iMouse = iMouse - vec4(nodeX, nodeY, nodeX, nodeY);
nodeImage(over, at - vec2(nodeX, nodeY)); c = vec4(mix(under.rgb, over.rgb, clamp(over.a * nodeAlpha, 0.0, 1.0)), 1.0); }}
")
}

/// Light round a shape, in its place in the order. It is worked out four times smaller and only where it reaches.
fn glow(map: &mut Pixmap, path: &Path, paint: &Paint, line: Option<Stroke>, t: Transform, size: f32, power: f32) {
    const S: f32 = 4.0;
    let k = (t.sx * t.sx + t.ky * t.ky).sqrt();
    let reach = (size * k).clamp(1.0, 400.0);
    let Some(b) = path.clone().transform(t).map(|p| p.bounds()) else { return };
    let more = reach * 1.5 + line.as_ref().map_or(0.0, |l| l.width * k);
    let (w, h) = (map.width() as f32, map.height() as f32);
    let (x0, y0) = (((b.left() - more).max(0.0) / S).floor(), ((b.top() - more).max(0.0) / S).floor());
    let (x1, y1) = (((b.right() + more).min(w) / S).ceil() + 1.0, ((b.bottom() + more).min(h) / S).ceil() + 1.0);
    if x1 - x0 < 2.0 || y1 - y0 < 2.0 { return }
    let Some(mut small) = Pixmap::new((x1 - x0) as u32, (y1 - y0) as u32) else { return };
    let st = t.post_concat(Transform::from_row(1.0 / S, 0.0, 0.0, 1.0 / S, -x0, -y0));
    match line {
        Some(l) => small.stroke_path(path, paint, &Stroke { width: l.width + 2.0 / k, ..l }, st, None),
        None => small.fill_path(path, paint, FillRule::Winding, st, None),
    }
    let (sw, sh) = (small.width() as usize, small.height() as usize);
    let mut v: Vec<[f32; 4]> = small.pixels().iter().map(|p| [p.red() as f32, p.green() as f32, p.blue() as f32, 0.0]).collect();
    blur(&mut v, sw, (reach / S / 2.0).round().max(1.0) as usize);
    let (mw, mh) = (map.width() as usize, map.height() as usize);
    let (left, right) = ((x0 * S) as usize, ((x1 - 1.0) * S).min(mw as f32) as usize);
    let (top, low) = ((y0 * S) as usize, ((y1 - 1.0) * S).min(mh as f32) as usize);
    // Where each column of the picture lies between two of the small one, the same for every row.
    let cols: Vec<(usize, f32)> = (left..right).map(|x| { let s = ((x as f32 + 0.5) / S - 0.5 - x0).max(0.0); ((s as usize).min(sw - 2), s.fract()) }).collect();
    let (cols, v) = (&cols, &v);
    let band = (low - top).div_ceil(4).max(1);
    std::thread::scope(|s| {
        for (n, out) in map.data_mut()[top * mw * 4..low * mw * 4].chunks_mut(band * mw * 4).enumerate() {
            s.spawn(move || {
                let mut row = vec![[0f32; 4]; sw];
                for (k, out) in out.chunks_exact_mut(mw * 4).enumerate() {
                    let sy = (((top + n * band + k) as f32 + 0.5) / S - 0.5 - y0).max(0.0);
                    let (a, t) = ((sy as usize).min(sh - 2), sy.fract());
                    let mut most = 0f32;
                    for ((r, u), d) in row.iter_mut().zip(&v[a * sw..]).zip(&v[(a + 1) * sw..]) {
                        *r = std::array::from_fn(|c| (u[c] + (d[c] - u[c]) * t) * power * 1.6);
                        most = most.max(r[0]).max(r[1]).max(r[2]);
                    }
                    // Most rows of a wide light are nearly dark, and the middle of a ring is quite.
                    if most < 1.0 { continue }
                    for (out, (l, t)) in out[left * 4..right * 4].chunks_exact_mut(4).zip(cols) {
                        let (p, q) = (row[*l], row[*l + 1]);
                        for c in 0..3 { out[c] = out[c].saturating_add((p[c] + (q[c] - p[c]) * t) as u8) }
                    }
                }
            });
        }
    });
}
