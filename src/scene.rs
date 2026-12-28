//! A scene is a tree of nodes as JSON. This reads and checks it, and knows where each node is at a time and what lies under the pointer.
use crate::draw::{self, Draw, Ink, Laid, Look, Pic, Piece};
use crate::spin;
use serde_json::{Map, Value};
use skia_safe::{BlendMode, Contains, PaintCap, PaintJoin, Path, PathBuilder, RRect, Rect};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::SystemTime;

const COMMON: &str = "id type x y rotation scale pivot alpha visible blend children interactive draggable glow animate transition spin data";
const SHAPE: &str = "fill stroke strokeWidth dash dashOffset lineCap lineJoin";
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
    ("text", "text fontSize fontWeight align width lineHeight maxLines fontFamily"),
    ("image", "src width height"),
    ("shader", "width height code values"),
    ("particles", "rate burst stretch life speed direction spread gravity size sizeEnd color colorEnd width height"),
];
/// Of the root only.
const ROOT: &str = "width height background fps foot typing";

/// The numbers that "animate" and "transition" can move, by place in Node::n. A scale has two, so the last is its second.
const MOVES: [&str; 20] = ["x", "y", "rotation", "scale", "alpha", "width", "height", "radius", "r", "rx", "ry", "strokeWidth", "dashOffset", "fontSize", "x1", "y1", "x2", "y2", "start", "end"];
const X: usize = 0;
const Y: usize = 1;
const TURN: usize = 2;
const SCALE: usize = 3;
const ALPHA: usize = 4;
pub const W: usize = 5;
pub const H: usize = 6;
const ROUND: usize = 7;
const R: usize = 8;
const RX: usize = 9;
const RY: usize = 10;
pub const STROKE: usize = 11;
pub const DASH: usize = 12;
pub const FONT: usize = 13;
const LINE: usize = 14;
const START: usize = 18;
const END: usize = 19;
const SCALE_Y: usize = 20;

const EASES: [&str; 6] = ["linear", "ease-in", "ease-out", "ease-in-out", "bounce", "elastic"];
/// The largest number that a field takes.
const MOST: f64 = 1e5;

fn ease(name: usize, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    match EASES[name] {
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

/// Where something is, how it is turned and how large: x' = a x + c y + x0, y' = b x + d y + y0.
#[derive(Clone, Copy, Debug)]
pub struct At { pub a: f32, pub b: f32, pub c: f32, pub d: f32, pub x: f32, pub y: f32 }

impl At {
    pub fn map(&self, x: f32, y: f32) -> (f32, f32) {
        (self.a * x + self.c * y + self.x, self.b * x + self.d * y + self.y)
    }
    /// First this, and then the one round it.
    fn within(&self, o: &At) -> At {
        let (x, y) = o.map(self.x, self.y);
        At { a: o.a * self.a + o.c * self.b, b: o.b * self.a + o.d * self.b, c: o.a * self.c + o.c * self.d, d: o.b * self.c + o.d * self.d, x, y }
    }
    pub fn back(&self) -> Option<At> {
        let k = self.a * self.d - self.b * self.c;
        if k.abs() < 1e-12 || !k.is_finite() { return None }
        let (a, b, c, d) = (self.d / k, -self.b / k, -self.c / k, self.a / k);
        Some(At { a, b, c, d, x: -(a * self.x + c * self.y), y: -(b * self.x + d * self.y) })
    }
    /// How much larger it makes things, all in all.
    pub fn grow(&self) -> f32 {
        (self.a * self.d - self.b * self.c).abs().sqrt()
    }
    pub fn bounds(&self, r: Rect) -> Rect {
        let p = [(r.left, r.top), (r.right, r.top), (r.left, r.bottom), (r.right, r.bottom)].map(|(x, y)| self.map(x, y));
        let f = |v: [f32; 4]| (v.iter().copied().fold(f32::MAX, f32::min), v.iter().copied().fold(f32::MIN, f32::max));
        let ((l, r), (t, b)) = (f(p.map(|p| p.0)), f(p.map(|p| p.1)));
        Rect::from_ltrb(l, t, r, b)
    }
}

pub struct Place { pub at: At, pub alpha: f32, pub seen: bool, pub blend: BlendMode }

pub enum Shape { Round(RRect), Oval(Rect), Path(Path), Text(Rc<Laid>) }

impl Shape {
    pub fn bounds(&self) -> Rect {
        match self { Shape::Round(r) => *r.rect(), Shape::Oval(r) => *r, Shape::Path(p) => *p.bounds(), Shape::Text(l) => l.area }
    }
    fn path(&self) -> Path {
        match self { Shape::Round(r) => Path::rrect(r, None), Shape::Oval(r) => Path::oval(r, None), Shape::Path(p) => p.clone(), Shape::Text(l) => Path::rect(l.area, None) }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Anim { k: usize, from: Option<f32>, to: f32, long: f32, delay: f32, ease: usize, times: f32, yoyo: bool }

/// A number on its way after a change: which, from, to, when it began, how long.
#[derive(Clone, Copy)]
struct Glide(usize, f32, f32, f32, f32);

#[derive(Clone)]
pub struct Node {
    pub id: String,
    pub v: Map<String, Value>,
    kind: usize,
    /// Its numbers, by MOVES. What was not given has its default, or NaN if there is none.
    n: [f32; 21],
    pivot: (f32, f32),
    anims: Vec<Anim>,
    glides: Vec<Glide>,
    pub since: f32,
    visible: bool,
    hears: bool,
    drags: bool,
    pub clips: bool,
    /// It turns round its pivot for ever, a twelfth of a round in a tenth of a second.
    spins: bool,
    pub look: Look,
    /// A shape that no number of "animate" can change.
    path: Option<Path>,
    pub pic: Option<Rc<Pic>>,
    pub values: Vec<(String, f32)>,
    /// A text of several styles, and all its words.
    pub pieces: Rc<Vec<Piece>>,
    words: Rc<str>,
}

impl Node {
    pub fn str(&self, k: &str) -> &str {
        self.v.get(k).and_then(Value::as_str).unwrap_or("")
    }
    pub fn words(&self) -> &str {
        &self.words
    }
    pub fn kind(&self) -> &'static str {
        TYPES[self.kind].0
    }
    pub fn drags(&self) -> bool {
        self.drags
    }
}

pub struct Scene {
    /// From back to front, each before what is in it.
    pub nodes: Vec<Rc<Node>>,
    ups: Vec<Option<usize>>,
    /// The first node after all that is in it.
    pub ends: Vec<usize>,
    pub size: (f32, f32),
    /// The pane in pixels, and whether the scene has no size of its own and so follows it.
    pane: (f32, f32),
    follows: bool,
    /// Pictures a second that the application asks for, or 0.
    pub fps: f32,
    /// What the line at the bottom of the pane says, in place of the time of a frame and the key that ends.
    pub foot: Option<String>,
    /// Whether a text is typed, so that letters are no keys of the row below.
    pub typing: bool,
    pub background: Ink,
    images: HashMap<String, (Option<SystemTime>, Rc<Pic>)>,
    pub mouse: (f32, f32),
    pub wrong: String,
    /// How many tenths of a second have passed, for what spins. It goes on when all else rests.
    pub step: u32,
}

fn near<'a>(word: &str, all: &'a str) -> &'a str {
    let w = word.to_lowercase();
    // How many pairs of letters they share, which finds both a wrong ending and a swapped letter.
    let pairs = |s: &str| s.as_bytes().windows(2).map(<[u8]>::to_vec).collect::<Vec<_>>();
    let mine = pairs(&w);
    all.split(' ').max_by_key(|a| pairs(&a.to_lowercase()).iter().filter(|p| mine.contains(p)).count() * 100 / a.len().max(w.len())).unwrap_or("")
}

/// Which types have a field, one bit for each, and the root the last.
fn fields() -> &'static HashMap<&'static str, u32> {
    static ALL: OnceLock<HashMap<&'static str, u32>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut m = HashMap::new();
        let mut add = |words: &'static str, bits: u32| words.split(' ').for_each(|w| *m.entry(w).or_insert(0) |= bits);
        add(COMMON, u32::MAX);
        add(SHAPE, 0b11_1111_1110);
        add(ROOT, 1 << 31);
        TYPES.iter().enumerate().for_each(|(i, t)| add(t.1, 1 << i));
        m
    })
}

fn short(v: &Value) -> String {
    let s: String = v.to_string().chars().take(60).collect();
    if v.is_null() { s + " (which is also what NaN and Infinity become)" } else { s }
}

impl Scene {
    pub fn new() -> Scene {
        Scene { nodes: vec![], ups: vec![], ends: vec![], size: (1600.0, 1000.0), pane: (1600.0, 1000.0), follows: true, fps: 0.0, foot: None, typing: false, background: draw::ink(&"#0d0718".into()).unwrap(), images: HashMap::new(), mouse: (0.0, 0.0), wrong: String::new(), step: 0 }
    }

    /// Takes a new scene. One with a mistake is not taken, and what is wrong is said.
    pub fn take(&mut self, v: &Value, now: f32, draw: &mut Draw) -> Result<(), String> {
        let root = v.as_object().ok_or("a scene is an object with \"children\"")?;
        let (size, was) = (self.root_size(root), self.size);
        self.size = size;
        let got = self.tree(v, now, draw);
        if got.is_err() { self.size = was }
        got
    }

    fn tree(&mut self, v: &Value, now: f32, draw: &mut Draw) -> Result<(), String> {
        let old: HashMap<String, Rc<Node>> = self.nodes.iter().map(|n| (n.id.clone(), n.clone())).collect();
        let (mut nodes, mut ups, mut ends) = (vec![], vec![], vec![]);
        let mut path = vec![];
        self.read(v, None, &mut path, &old, now, draw, (&mut nodes, &mut ups, &mut ends))?;
        let mut seen: HashMap<&str, usize> = HashMap::with_capacity(nodes.len());
        for (i, n) in nodes.iter().enumerate() {
            if let Some(a) = seen.insert(&n.id, i) { return Err(format!("the id \"{}\" is there twice: a {} and a {}. Each node has an id of its own, and stands in one place", n.id, nodes[a].kind(), n.kind())) }
        }
        self.of_root(v.as_object().unwrap())?;
        (self.nodes, self.ups, self.ends) = (nodes, ups, ends);
        Ok(())
    }

    /// As large as it says, else as large as the pane.
    fn root_size(&self, o: &Map<String, Value>) -> (f32, f32) {
        let n = |k: &str, or: f32| o.get(k).and_then(Value::as_f64).unwrap_or(or.into()).clamp(1.0, MOST) as f32;
        (n("width", self.pane.0), n("height", self.pane.1))
    }

    /// The pane has this size now, in pixels.
    pub fn paned(&mut self, w: f32, h: f32) {
        self.pane = (w, h);
        if self.follows { self.size = self.pane }
    }

    fn of_root(&mut self, o: &Map<String, Value>) -> Result<(), String> {
        let ground = o.get("background").map_or_else(|| draw::ink(&"#0d0718".into()), draw::ink).map_err(|e| format!("\"background\" of the stage: {e}"))?;
        self.background = ground;
        self.size = self.root_size(o);
        self.follows = !o.contains_key("width") && !o.contains_key("height");
        self.foot = o.get("foot").and_then(Value::as_str).map(|s| s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect());
        self.fps = o.get("fps").and_then(Value::as_f64).unwrap_or(0.0).clamp(0.0, 60.0) as f32;
        self.typing = o.get("typing").and_then(Value::as_bool).unwrap_or(false);
        Ok(())
    }

    /// Takes what only moved: the place in the list, x or y or the turn, and the value. The script hands over only numbers that a scene may have.
    pub fn moved(&mut self, all: &[[f64; 3]]) {
        for [i, which, v] in all {
            let Some(n) = self.nodes.get_mut(*i as usize).map(Rc::make_mut) else { continue };
            let (k, name) = [(X, "x"), (Y, "y"), (TURN, "rotation")][(*which as usize).min(2)];
            // As in text: a zero has no sign, and a whole number stays one.
            let v = v + 0.0;
            if n.n[k] != v as f32 { n.glides.retain(|g| g.0 != k) }
            n.n[k] = v as f32;
            n.v.insert(name.into(), if v.fract() == 0.0 { (v as i64).into() } else { v.into() });
        }
    }

    /// Takes nodes that changed, by their places in the list, each without what is in it. If one has a mistake, none is taken.
    pub fn change(&mut self, list: Vec<(usize, Map<String, Value>)>, now: f32, draw: &mut Draw) -> Result<(), String> {
        let mut new = vec![];
        for (i, o) in list {
            let Some(old) = self.nodes.get(i).cloned() else { return Err("the script and the engine do not mean the same nodes. This is a fault of the engine".into()) };
            let place = || std::iter::successors(Some(i), |i| self.ups[*i]).collect::<Vec<_>>().iter().rev().skip(1).map(|i| format!(".{}", self.nodes[*i].id)).collect::<String>();
            let (up, path) = (self.ups[i].is_some(), format!("scene{}", place()));
            let mut n = self.one(&o, &|| path.clone(), up, draw)?;
            settle(&mut n, Some(&old), now);
            new.push((i, n, o));
        }
        for (i, n, o) in new {
            if i == 0 { self.of_root(&o)? }
            if n.id != self.nodes[i].id && self.nodes.iter().any(|m| m.id == n.id) { return Err(format!("the id \"{}\" is there twice", n.id)) }
            self.nodes[i] = Rc::new(n);
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    fn read(&mut self, v: &Value, up: Option<usize>, path: &mut Vec<usize>, old: &HashMap<String, Rc<Node>>, now: f32, draw: &mut Draw, out: (&mut Vec<Rc<Node>>, &mut Vec<Option<usize>>, &mut Vec<usize>)) -> Result<(), String> {
        let place = || format!("scene{}", path.iter().map(|i| format!(".children[{i}]")).collect::<String>());
        let o = v.as_object().ok_or_else(|| format!("{}: a node is an object, and this is {}", place(), short(v)))?;
        let id = o.get("id").and_then(Value::as_str).map_or_else(|| format!("~{}", place()), String::from);
        let old_one = old.get(&id);
        let kids = o.get("children");
        // One that is as it was is not looked at again. An image is, since its file may be another one.
        let same = old_one.is_some_and(|w| up.is_some() && w.kind() != "image" && w.v.len() + kids.is_some() as usize == o.len() && w.v.iter().all(|(k, x)| o.get(k) == Some(x)));
        let node = if same { old_one.unwrap().clone() } else {
            let mut n = self.one(o, &place, up.is_some(), draw)?;
            n.id = id;
            settle(&mut n, old_one.map(|n| &**n), now);
            Rc::new(n)
        };
        let me = out.0.len();
        out.0.push(node);
        out.1.push(up);
        out.2.push(0);
        for (i, k) in kids.and_then(Value::as_array).into_iter().flatten().enumerate() {
            path.push(i);
            self.read(k, Some(me), path, old, now, draw, (out.0, out.1, out.2))?;
            path.pop();
        }
        out.2[me] = out.0.len();
        Ok(())
    }

    /// One node by itself.
    fn one(&mut self, o: &Map<String, Value>, at: &dyn Fn() -> String, inside: bool, draw: &mut Draw) -> Result<Node, String> {
        let name = match o.get("type") { None => "group", Some(Value::String(s)) => s, Some(v) => return Err(format!("{}: \"type\" must be a text, and is {}", at(), short(v))) };
        let kind = TYPES.iter().position(|t| t.0 == name).ok_or_else(|| {
            let all = TYPES.map(|t| t.0).join(" ");
            format!("{}: there is no type \"{name}\". Did you mean \"{}\"? There are: {all}", at(), near(name, &all))
        })?;
        let say = |e: String| format!("{} ({name}{}): {e}", at(), o.get("id").and_then(Value::as_str).map_or(String::new(), |i| format!(" \"{i}\"")));
        let shape = matches!(kind, 1..=9);
        let bits = 1 << kind | if inside { 0 } else { 1 << 31 };
        for (k, x) in o {
            if fields().get(k.as_str()).is_none_or(|f| f & bits == 0) {
                let all = format!("{COMMON} {}{}{}", TYPES[kind].1, if shape { format!(" {SHAPE}") } else { String::new() }, if inside { String::new() } else { format!(" {ROOT}") });
                let known = [("color", "fill"), ("colour", "fill"), ("opacity", "alpha"), ("angle", "rotation"), ("lineWidth", "strokeWidth"), ("cornerRadius", "radius"), ("rx", "radius"), ("zIndex", "toFront()")];
                let meant = known.iter().find(|a| a.0 == k).map_or_else(|| near(k, &all), |a| a.1);
                return Err(say(format!("it has no \"{k}\". Did you mean \"{meant}\"? What is your own goes into \"data\". It has: {all}")));
            }
            let numbers = |x: &Value, least: usize, most: usize| x.as_array().is_some_and(|a| (least..=most).contains(&a.len()) && a.iter().all(|v| v.as_f64().is_some_and(|v| v.abs() <= MOST)));
            let want = match k.as_str() {
                "text" => ("a text, or a list of texts and pieces", x.is_string() || x.is_array()),
                "id" | "type" | "d" | "src" | "code" | "align" | "blend" | "lineCap" | "lineJoin" | "fontFamily" | "foot" => ("a text", x.is_string()),
                "children" | "points" => ("a list", x.is_array()),
                "dash" => ("a list of numbers from 0 to 100000, such as [12, 8], and not all 0", numbers(x, 0, 1000) && x.as_array().unwrap().iter().all(|v| v.as_f64() >= Some(0.0)) && (x.as_array().unwrap().is_empty() || x.as_array().unwrap().iter().any(|v| v.as_f64() > Some(0.0)))),
                "visible" | "interactive" | "draggable" | "clip" | "typing" | "spin" => ("true or false", x.is_boolean()),
                "fill" | "stroke" | "background" => ("a colour or a gradient", x.is_string() || x.is_object() || x.is_number()),
                "color" | "colorEnd" => ("a colour, since sparks have no gradient", x.is_string() || x.is_number()),
                "scale" => ("a number or [x, y], up to 100000", x.is_number() || numbers(x, 2, 2)),
                "pivot" => ("[x, y], up to 100000", numbers(x, 2, 2)),
                "glow" => ("a number or an object", x.is_number() || x.is_object()),
                "size" | "sizeEnd" | "speed" | "life" => ("a number or [least, most], up to 100000", x.is_number() || numbers(x, 2, 2)),
                "animate" | "values" => ("an object", x.is_object()),
                "data" => ("", true),
                _ => ("a number", x.is_number()),
            };
            if !want.1 { return Err(say(format!("\"{k}\" must be {}, and is {}", want.0, short(x)))) }
            if x.as_f64().is_some_and(|n| n.abs() > MOST) && !matches!(k.as_str(), "fill" | "stroke" | "background" | "color" | "colorEnd" | "data") { return Err(say(format!("\"{k}\" is {x}, and 100000 is the most"))) }
        }
        let text = |k: &str| o.get(k).and_then(Value::as_str);
        let raw = |k: &str| o.get(k).and_then(Value::as_f64).map(|v| v as f32);
        let is = |k: &str| o.get(k).and_then(Value::as_bool);
        if let Some(a) = text("fontFamily").filter(|a| *a != "mono") { return Err(say(format!("\"fontFamily\" cannot be \"{a}\". It is \"mono\", for letters of one width, or left out"))) }
        if let Some(a) = text("align").filter(|a| !["left", "center", "right", "start", "middle", "end"].contains(a)) { return Err(say(format!("\"align\" cannot be \"{a}\". It is one of: left center right"))) }
        let cap = match text("lineCap") { None | Some("round") => PaintCap::Round, Some("butt") => PaintCap::Butt, Some("square") => PaintCap::Square, Some(c) => return Err(say(format!("\"lineCap\" cannot be \"{c}\". It is one of: round butt square"))) };
        let join = match text("lineJoin") { None | Some("round") => PaintJoin::Round, Some("miter") => PaintJoin::Miter, Some("bevel") => PaintJoin::Bevel, Some(j) => return Err(say(format!("\"lineJoin\" cannot be \"{j}\". It is one of: round miter bevel"))) };

        // Its numbers, with those that nobody gave.
        let mut n = [f32::NAN; 21];
        for (i, k) in MOVES.iter().enumerate() { if let Some(v) = raw(k) { n[i] = v } }
        n[SCALE_Y] = n[SCALE];
        if let Some(Value::Array(a)) = o.get("scale") { (n[SCALE], n[SCALE_Y]) = (a[0].as_f64().unwrap() as f32, a[1].as_f64().unwrap() as f32) }
        let mut or = |k: usize, v: f32| if n[k].is_nan() { n[k] = v };
        for (k, v) in [(X, 0.0), (Y, 0.0), (TURN, 0.0), (SCALE, 1.0), (SCALE_Y, 1.0), (ALPHA, 1.0), (STROKE, 2.0), (DASH, 0.0), (FONT, 24.0), (LINE, 0.0), (LINE + 1, 0.0), (LINE + 2, 100.0), (LINE + 3, 0.0), (START, 0.0), (END, 90.0), (RX, 50.0), (RY, 30.0)] { or(k, v) }
        match name {
            "rect" => { or(W, 100.0); or(H, 100.0) }
            "circle" | "arc" => { let r = raw("radius").unwrap_or(50.0); or(R, r) }
            "shader" => { or(W, self.size.0); or(H, self.size.1) }
            "text" => {}
            _ => {}
        }

        // Its colours.
        let ink = |k: &str| o.get(k).map(|v| draw::ink(v).map_err(|e| say(format!("\"{k}\": {e}")))).transpose();
        let (own, edge) = (ink("fill")?, ink("stroke")?);
        for k in ["color", "colorEnd"] { ink(k)?; }
        // What nobody gave a paint is seen, and a line has no inside.
        let white = || Some(Ink::Flat([0.945, 0.918, 1.0, 1.0]));
        let open = matches!(name, "line" | "polyline" | "arc");
        let (fill, stroke) = if !shape { (None, None) } else if open { (None, edge.or(own).or_else(white)) } else { (own.or_else(|| if edge.is_none() { white() } else { None }), edge) };
        let glow = match o.get("glow") {
            Some(Value::Object(g)) => {
                if let Some(k) = g.keys().find(|k| !["size", "color", "strength"].contains(&k.as_str())) { return Err(say(format!("\"glow\" has no \"{k}\". It has: size color strength"))) }
                let num = |k: &str, or: f32| g.get(k).map_or(Ok(or), |v| v.as_f64().filter(|v| (0.0..=MOST).contains(v)).map(|v| v as f32).ok_or(say(format!("\"glow\": \"{k}\" must be a number from 0 up, and is {}", short(v)))));
                Some((g.get("color").map(draw::ink).transpose().map_err(|e| say(format!("\"glow\": {e}")))?, num("size", 20.0)?, num("strength", 1.0)?))
            }
            Some(v) => v.as_f64().map(|v| (None, v as f32, 1.0)),
            None => None,
        }.filter(|g| g.1 > 0.0 && g.2 > 0.0);
        if o.contains_key("glow") && !shape { return Err(say(format!("a {name} cannot glow. Shapes and text can"))) }
        let mut dash: Vec<f32> = o.get("dash").and_then(Value::as_array).into_iter().flatten().filter_map(|v| v.as_f64()).map(|v| v as f32).collect();
        // As SVG has it: one number is both the line and the gap.
        if dash.len() % 2 == 1 { dash.extend(dash.clone()) }

        // How it moves.
        let mut anims = vec![];
        for (k, a) in o.get("animate").and_then(Value::as_object).into_iter().flatten() {
            let Some(at) = MOVES.iter().position(|m| m == k) else { return Err(say(format!("\"animate\" cannot move \"{k}\". It moves: {}", MOVES.join(" ")))) };
            let bad = |what: &str| say(format!("\"animate\": \"{k}\" {what}. Write {{\"from\": 0, \"to\": 360, \"duration\": 2000, \"repeat\": true}}"));
            let Some(a) = a.as_object() else { return Err(bad("must be an object")) };
            if let Some(w) = a.keys().find(|k| !["from", "to", "duration", "delay", "ease", "repeat", "yoyo"].contains(&k.as_str())) { return Err(say(format!("\"animate\" has no \"{w}\". It has: from to duration delay ease repeat yoyo"))) }
            let e = a.get("ease").map_or(Some("ease-out"), Value::as_str).unwrap_or("");
            let Some(ease) = EASES.iter().position(|m| *m == e) else { return Err(say(format!("there is no ease \"{e}\". There are: {}", EASES.join(" ")))) };
            let num = |k: &str| a.get(k).map(|v| v.as_f64().filter(|v| v.abs() <= if ["from", "to"].contains(&k) { MOST } else { 1e9 }).map(|v| v as f32).ok_or(bad(&format!("has \"{k}\": {}, which must be a number up to 100000", short(v))))).transpose();
            let (Some(to), Some(long)) = (num("to")?, num("duration")?.filter(|d| *d > 0.0)) else { return Err(bad("needs \"to\", and \"duration\" in ms")) };
            let times = match a.get("repeat") { Some(Value::Bool(true)) => f32::INFINITY, None | Some(Value::Bool(false)) => 1.0, Some(_) => num("repeat")?.unwrap() + 1.0 };
            // The radius of a circle has two names.
            let at = if at == ROUND && matches!(name, "circle" | "arc") { R } else { at };
            let one = Anim { k: at, from: num("from")?, to, long: long / 1000.0, delay: num("delay")?.unwrap_or(0.0) / 1000.0, ease, times: times.max(1.0), yoyo: a.get("yoyo").and_then(Value::as_bool).unwrap_or(false) };
            if at == SCALE { anims.push(Anim { k: SCALE_Y, ..one.clone() }) }
            anims.push(one);
        }

        // What belongs to its type.
        let path = match name {
            "path" => Some(draw::path(text("d").ok_or(say("it needs \"d\", such as \"M0 0 L100 50\"".into()))?).map_err(say)?),
            "polyline" | "polygon" => Some(points(o, name == "polygon").map_err(say)?),
            _ => None,
        };
        let (words, pieces) = if name == "text" { draw::told(o.get("text").ok_or(say("it needs \"text\"".into()))?).map_err(say)? } else { Default::default() };
        let pic = if name == "image" { Some(self.pic(text("src").ok_or(say("it needs \"src\", the name of a file".into()))?).map_err(say)?) } else { None };
        if let Some(p) = &pic {
            let (w, h) = p.size();
            // One side alone keeps the form.
            match (n[W].is_nan(), n[H].is_nan()) { (true, true) => (n[W], n[H]) = (w, h), (true, _) => n[W] = n[H] * w / h, (_, true) => n[H] = n[W] * h / w, _ => {} }
        }
        let mut values = vec![];
        if name == "shader" {
            for (k, v) in o.get("values").and_then(Value::as_object).into_iter().flatten() { values.push((k.clone(), v.as_f64().ok_or(say(format!("\"values\": \"{k}\" must be a number, and is {}", short(v))))? as f32)) }
            draw.check(text("code").ok_or(say("it needs \"code\", as on Shadertoy".into()))?, &values).map_err(|e| say(format!("\"code\": {e}")))?;
        }
        let mut v = o.clone();
        v.remove("children");
        Ok(Node {
            id: text("id").unwrap_or("").into(), v, kind, n, anims, glides: vec![], since: 0.0, path, pic, values, pieces: Rc::new(pieces), words: words.into(),
            pivot: o.get("pivot").and_then(Value::as_array).map_or((0.0, 0.0), |a| (a[0].as_f64().unwrap() as f32, a[1].as_f64().unwrap() as f32)),
            visible: is("visible").unwrap_or(true), drags: is("draggable").unwrap_or(false), hears: is("interactive").unwrap_or(false) || is("draggable").unwrap_or(false), clips: is("clip").unwrap_or(false), spins: is("spin").unwrap_or(false),
            look: Look { fill, stroke, glow, dash, cap, join, blend: text("blend").map(draw::blend).transpose().map_err(say)? },
        })
    }

    /// A picture by its file, read again when the file is another one.
    fn pic(&mut self, src: &str) -> Result<Rc<Pic>, String> {
        let file = crate::host::beside(src);
        let time = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
        if let Some(p) = self.images.get(src).filter(|p| p.0 == time && time.is_some()) { return Ok(p.1.clone()) }
        let p = Rc::new(Pic::read(&file)?);
        self.images.insert(src.into(), (time, p.clone()));
        Ok(p)
    }

    pub fn num(&self, n: &Node, k: usize, now: f32) -> f32 {
        if !n.anims.is_empty() && let Some(a) = n.anims.iter().find(|a| a.k == k) {
            let from = a.from.unwrap_or(if n.n[k].is_nan() { 0.0 } else { n.n[k] });
            let t = (now - n.since - a.delay).max(0.0) / a.long;
            let (turn, part) = if t >= a.times { (a.times.ceil() - 1.0, if a.times.fract() == 0.0 { 1.0 } else { a.times.fract() }) } else { (t.floor(), t.fract()) };
            let part = if a.yoyo && turn as i64 % 2 == 1 { 1.0 - part } else { part };
            return from + (a.to - from) * ease(a.ease, part);
        }
        if !n.glides.is_empty() && let Some(g) = n.glides.iter().find(|g| g.0 == k) { return g.1 + (g.2 - g.1) * ease(2, (now - g.3) / g.4) }
        n.n[k]
    }

    /// The outline of a node in its own places, at a time.
    pub fn shape(&self, n: &Node, now: f32) -> Option<Shape> {
        let f = |k: usize| self.num(n, k, now);
        Some(match n.kind() {
            "rect" => {
                let b = Rect::from_wh(f(W).max(0.0), f(H).max(0.0));
                let r = if n.n[ROUND].is_nan() && n.anims.is_empty() { 0.0 } else { let r = f(ROUND); if r.is_nan() { 0.0 } else { r.clamp(0.0, b.width().min(b.height()) / 2.0) } };
                if b.is_empty() { return None }
                Shape::Round(RRect::new_rect_xy(b, r, r))
            }
            "circle" => { let r = f(R).max(0.0); Shape::Oval(Rect::from_ltrb(-r, -r, r, r)) }
            "ellipse" => { let (a, b) = (f(RX).max(0.0), f(RY).max(0.0)); Shape::Oval(Rect::from_ltrb(-a, -b, a, b)) }
            "arc" => {
                let (r, from, to) = (f(R).max(0.0), f(START), f(END));
                if (to - from).abs() < 0.01 { return None }
                let mut p = PathBuilder::new();
                p.add_arc(Rect::from_ltrb(-r, -r, r, r), from, (to - from).clamp(-359.99, 359.99));
                Shape::Path(p.detach())
            }
            "line" => Shape::Path(Path::line((f(LINE), f(LINE + 1)), (f(LINE + 2), f(LINE + 3)))),
            "text" => {
                let raw = |k: &str, or: f32| n.v.get(k).and_then(Value::as_f64).map_or(or, |v| v as f32);
                let w = f(W);
                Shape::Text(draw::lay(n.words(), &n.pieces, f(FONT), raw("fontWeight", 450.0), (!w.is_nan()).then_some(w.max(1.0)), match n.str("align") { "center" | "middle" => 0.5, "right" | "end" => 1.0, _ => 0.0 }, raw("lineHeight", 1.3), raw("maxLines", 0.0) as usize, n.str("fontFamily") == "mono"))
            }
            _ => Shape::Path(n.path.clone()?),
        })
    }

    /// For what a hand moves: it is there at once, and home says that it glides back. The hand takes over from what moved it.
    pub fn place(&mut self, i: usize, x: f32, y: f32, now: f32, home: Option<(f32, f32)>) {
        let n = Rc::make_mut(&mut self.nodes[i]);
        n.glides.retain(|g| g.0 != X && g.0 != Y);
        n.anims.retain(|a| a.k != X && a.k != Y);
        for (k, name, v, h) in [(X, "x", x, home.map(|h| h.0)), (Y, "y", y, home.map(|h| h.1))] {
            let to = h.unwrap_or(v);
            n.v.insert(name.into(), to.into());
            n.n[k] = to;
            if h.is_some() { n.glides.push(Glide(k, v, to, now, 0.2)) }
        }
    }

    fn view(&self, (w, h): (i32, i32)) -> At {
        let (w, h) = (w as f32, h as f32);
        let k = (w / self.size.0).min(h / self.size.1);
        At { a: k, b: 0.0, c: 0.0, d: k, x: (w - self.size.0 * k) / 2.0, y: (h - self.size.1 * k) / 2.0 }
    }

    /// From a pixel of the picture to a place in the scene, and back.
    pub fn world(&self, x: f32, y: f32, size: (i32, i32)) -> (f32, f32) {
        self.view(size).back().map_or((0.0, 0.0), |b| b.map(x, y))
    }
    pub fn pixel(&self, x: f32, y: f32, size: (i32, i32)) -> (f32, f32) {
        self.view(size).map(x, y)
    }

    pub fn stands(&self, i: usize, now: f32) -> (f32, f32) {
        (self.num(&self.nodes[i], X, now), self.num(&self.nodes[i], Y, now))
    }

    pub fn find(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.id == id)
    }

    /// A node and all that it lies in, from the inside out.
    pub fn round(&self, i: usize) -> impl Iterator<Item = usize> {
        std::iter::successors(Some(i), |i| self.ups[*i])
    }

    /// A pixel in the places of the box round a node.
    pub fn inside(&self, i: usize, x: f32, y: f32, now: f32, size: (i32, i32)) -> (f32, f32) {
        let up = self.round(i).skip(1).fold(None, |a: Option<At>, i| { let own = self.own(&self.nodes[i], now); Some(a.map_or(own, |a| a.within(&own))) });
        let view = self.view(size);
        up.map_or(view, |u| u.within(&view)).back().map_or((0.0, 0.0), |b| b.map(x, y))
    }

    fn own(&self, n: &Node, now: f32) -> At {
        let f = |k: usize| self.num(n, k, now);
        let spun = if n.spins { (self.step % spin::STEPS) as f32 * 360.0 / spin::STEPS as f32 } else { 0.0 };
        let (sin, cos) = (f(TURN) + spun).to_radians().sin_cos();
        let (sx, sy, (px, py)) = (f(SCALE), f(SCALE_Y), n.pivot);
        let (a, b, c, d) = if sin == 0.0 { (sx * cos, 0.0, 0.0, sy * cos) } else { (sx * cos, sx * sin, -sy * sin, sy * cos) };
        At { a, b, c, d, x: f(X) - a * px - c * py, y: f(Y) - b * px - d * py }
    }

    /// Where every node is in a picture of this size, how solid it is, and whether it is seen.
    pub fn places(&self, now: f32, size: (i32, i32)) -> Vec<Place> {
        let mut out: Vec<Place> = Vec::with_capacity(self.nodes.len());
        let view = self.view(size);
        for (n, up) in self.nodes.iter().zip(&self.ups) {
            let own = self.own(n, now);
            let (at, alpha, seen, blend) = match up { Some(u) => { let u = &out[*u]; (own.within(&u.at), u.alpha, u.seen, u.blend) } None => (own.within(&view), 1.0, true, BlendMode::SrcOver) };
            // A way of blending holds for all in a group, as in PixiJS.
            out.push(Place { at, alpha: alpha * self.num(n, ALPHA, now).clamp(0.0, 1.0), seen: seen && n.visible, blend: n.look.blend.unwrap_or(blend) });
        }
        out
    }

    /// The boxes in the picture in which something that is seen spins, with its light.
    pub fn spins(&self, now: f32, size: (i32, i32)) -> Vec<Rect> {
        if !self.nodes.iter().any(|n| n.spins) { return vec![] }
        let all = self.places(now, size);
        (0..self.nodes.len()).filter(|i| self.nodes[*i].spins && all[*i].seen && all[*i].alpha > 0.0).map(|i| {
            let (x, y) = all[i].at.map(self.nodes[i].pivot.0, self.nodes[i].pivot.1);
            let far = (i..self.ends[i]).filter_map(|j| {
                let (n, at) = (&self.nodes[j], &all[j].at);
                let (b, wide) = (self.shape(n, now)?.bounds(), n.look.glow.as_ref().map_or(0.0, |g| g.1) + if n.look.stroke.is_some() { self.num(n, STROKE, now) } else { 0.0 });
                Some([(b.left, b.top), (b.right, b.top), (b.left, b.bottom), (b.right, b.bottom)].iter().map(|c| { let p = at.map(c.0, c.1); (p.0 - x).hypot(p.1 - y) }).fold(0.0, f32::max) + wide * at.grow() + 1.0)
            }).fold(0.0, f32::max);
            Rect::from_ltrb(x - far, y - far, x + far, y + far)
        }).collect()
    }

    /// Whether something moves by itself, and whether something glides to an end, which is seen better.
    pub fn moves(&self, now: f32) -> (bool, bool) {
        let (mut slow, mut fast) = (false, false);
        let mut skip = 0;
        for (i, n) in self.nodes.iter().enumerate() {
            if i < skip { continue }
            // What nobody sees asks for no pictures, unless it is on its way to be seen. Its motion goes by the clock, so it stands right when it is shown.
            let appears = n.glides.iter().any(|g| g.0 == ALPHA && now < g.3 + g.4) || n.anims.iter().any(|a| a.k == ALPHA && now < n.since + a.delay + a.long * a.times);
            if !n.visible || self.num(n, ALPHA, now) <= 0.0 && !appears { skip = self.ends[i]; continue }
            fast |= n.glides.iter().any(|g| now < g.3 + g.4 + 0.02);
            for a in &n.anims { if a.times.is_infinite() { slow = true } else { fast |= now < n.since + a.delay + a.long * a.times + 0.02 } }
            slow |= match n.kind() {
                // One that knows no time and no hand stands still.
                "shader" => n.v.get("code").and_then(Value::as_str).is_some_and(|c| ["iTime", "iFrame", "iMouse"].iter().any(|w| c.contains(w))),
                "particles" if n.v.contains_key("burst") => now < n.since + 0.1 + match n.v.get("life") { Some(Value::Array(a)) => a.iter().filter_map(Value::as_f64).fold(0.0, f64::max), Some(v) => v.as_f64().unwrap_or(2000.0), None => 2000.0 } as f32 / 1000.0,
                "particles" => true,
                _ => false,
            };
        }
        (slow, fast)
    }

    /// The topmost node under a pixel that hears the hand, itself or a box round it. A shape is hit where it is drawn, and one that is closed also inside.
    pub fn hit(&self, x: f32, y: f32, now: f32, size: (i32, i32)) -> Option<usize> {
        self.hit_but(None, x, y, now, size)
    }

    /// The same as if one node were not there, such as the one in the hand.
    pub fn hit_but(&self, but: Option<usize>, x: f32, y: f32, now: f32, size: (i32, i32)) -> Option<usize> {
        let all = self.places(now, size);
        // In its own places, if it can be turned back.
        let local = |i: usize| all[i].at.back().map(|b| b.map(x, y));
        let within = |n: &Node, (x, y): (f32, f32)| { let (w, h) = (self.num(n, W, now), self.num(n, H, now)); w > 0.0 && h > 0.0 && (0.0..=w).contains(&x) && (0.0..=h).contains(&y) };
        for i in (0..self.nodes.len()).rev() {
            if !all[i].seen || all[i].alpha <= 0.0 || but.is_some_and(|b| (b..self.ends[b]).contains(&i)) { continue }
            // A link hears the hand where it stands, and the rest of its text only if somebody listens.
            let link = !self.nodes[i].pieces.is_empty() && local(i).is_some_and(|p| self.link_in(i, p, now).is_some());
            let Some(h) = (if link { Some(i) } else { self.round(i).find(|i| self.nodes[*i].hears) }) else { continue };
            let (Some(p), n) = (local(i), &self.nodes[i]) else { continue };
            let inside = link || match n.kind() {
                "group" | "image" | "shader" | "particles" => within(n, p),
                kind => self.shape(n, now).is_some_and(|s| {
                    // A thin line is hard to hit, so it has a few pixels more on each side.
                    let k = all[i].at.grow().max(1e-6);
                    let line = n.look.stroke.is_some() as u8 as f32 * self.num(n, STROKE, now);
                    let wide = if n.look.stroke.is_some() { line.max(1.0 / k) + 8.0 / k } else { 0.0 };
                    let b = s.bounds();
                    if p.0 < b.left - wide || p.0 > b.right + wide || p.1 < b.top - wide || p.1 > b.bottom + wide { return false }
                    let path = s.path();
                    if (n.look.fill.is_some() || !matches!(kind, "path" | "line" | "polyline" | "arc")) && path.contains(p) { return true }
                    if n.look.stroke.is_none() { return false }
                    let mut edge = PathBuilder::new();
                    let look = Look { dash: vec![], ..n.look.clone() };
                    skia_safe::path_utils::fill_path_with_paint(&path, &draw::stroke(Default::default(), wide, &look, 0.0), &mut edge, None, None) && edge.detach().contains(p)
                }),
            };
            if inside && self.round(i).skip(1).filter(|u| self.nodes[*u].clips).all(|u| local(u).is_some_and(|p| within(&self.nodes[u], p))) { return Some(h) }
        }
        None
    }

    fn link_in(&self, i: usize, p: (f32, f32), now: f32) -> Option<String> {
        let n = &self.nodes[i];
        if n.pieces.iter().all(|p| p.link.is_none()) { return None }
        let Some(Shape::Text(l)) = self.shape(n, now) else { return None };
        l.boxes.iter().filter(|b| b.0.contains(skia_safe::Point::from(p))).find_map(|b| n.pieces[b.1].link.clone())
    }

    /// Where the link leads that a node has at a pixel.
    pub fn link(&self, i: usize, x: f32, y: f32, now: f32, size: (i32, i32)) -> Option<String> {
        self.link_in(i, self.places(now, size)[i].at.back()?.map(x, y), now)
    }

    /// The middle of a node in pixels, for the tests.
    pub fn middle(&self, id: &str, now: f32, size: (i32, i32)) -> Option<(f32, f32)> {
        let i = self.find(id)?;
        let n = &self.nodes[i];
        let (w, h) = (self.num(n, W, now), self.num(n, H, now));
        let p = match n.kind() {
            "group" | "image" | "shader" | "particles" => {
                // A box without a size has the middle of the first thing in it.
                if (w.is_nan() || w == 0.0) && self.ends[i] > i + 1 { return self.middle(&self.nodes[i + 1].id, now, size) }
                (if w.is_nan() { 0.0 } else { w / 2.0 }, if h.is_nan() { 0.0 } else { h / 2.0 })
            }
            _ => { let b = self.shape(n, now)?.bounds(); (b.center_x(), b.center_y()) }
        };
        Some(self.places(now, size)[i].at.map(p.0, p.1))
    }

    /// How deep a node lies, for the tree of the tests.
    pub fn deep(&self, i: usize) -> usize {
        self.round(i).count() - 1
    }
}

/// Both ways that are in use: pairs, and all numbers in one list.
fn points(o: &Map<String, Value>, close: bool) -> Result<Path, String> {
    const HOW: &str = "\"points\" is a list of pairs of numbers: [[0, 0], [10, 20]]";
    let list = o.get("points").and_then(Value::as_array).ok_or(format!("it needs \"points\". {HOW}"))?;
    let mut flat: Vec<f32> = Vec::with_capacity(list.len() * 2);
    for p in list {
        match p { Value::Array(a) if a.len() == 2 => flat.extend(a.iter().map(|v| v.as_f64().unwrap_or(f64::NAN) as f32)), v => flat.push(v.as_f64().unwrap_or(f64::NAN) as f32) }
    }
    if flat.iter().any(|v| !v.is_finite() || v.abs() > 1e6) || !flat.len().is_multiple_of(2) { return Err(HOW.into()) }
    let mut p = PathBuilder::new();
    flat.chunks_exact(2).enumerate().for_each(|(i, q)| if i == 0 { p.move_to((q[0], q[1])); } else { p.line_to((q[0], q[1])); });
    if close { p.close(); }
    Ok(p.detach())
}

/// A node that was there before goes on from where it was: its time, and with "transition" its numbers.
fn settle(n: &mut Node, old: Option<&Node>, now: f32) {
    let Some(old) = old else { n.since = now; return };
    n.since = if old.anims == n.anims && old.v.get("burst") == n.v.get("burst") { old.since } else { now };
    let long = n.v.get("transition").and_then(Value::as_f64).unwrap_or(0.0) as f32 / 1000.0;
    for k in 0..21 {
        let (a, b) = (old.n[k], n.n[k]);
        if a.is_nan() || b.is_nan() { continue }
        match old.glides.iter().find(|g| g.0 == k) {
            Some(g) if a == b && now < g.3 + g.4 => n.glides.push(*g),
            g if a != b && long > 0.0 => n.glides.push(Glide(k, g.map_or(a, |g| g.1 + (g.2 - g.1) * ease(2, (now - g.3) / g.4)), b, now, long)),
            _ => {}
        }
    }
}
