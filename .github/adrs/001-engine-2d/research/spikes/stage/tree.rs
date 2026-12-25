//! From the JSON of a scene to parts with a place and a size. Every mistake is said with the place where it is, because whoever wrote it reads only that.
use crate::ink::Font;
use serde_json::{Map, Value};
use std::collections::HashMap;

pub struct Fonts {
    pub bold: Font,
    pub plain: Font,
}

/// One part, laid out: x and y count from the corner of the whole scene.
#[derive(Clone, Debug)]
pub struct Part {
    pub id: String,
    pub v: Map<String, Value>,
    pub kind: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// The part it stands in, by its place in the list.
    pub inside: Option<usize>,
}

const KINDS: [(&str, &str); 6] = [
    ("box", "flow gap pad w h card state live quiet children scope align"),
    ("text", "text size color bold w"),
    ("bar", "value w color"),
    ("sign", "state size"),
    ("path", "d box w h line fill color"),
    ("link", "from to state live quiet"),
];
const ALL: &str = "kind id x y click drag drop";
const STATES: &str = "working blocked done error idle unknown";
const COLORS: &str = "neon ink dim purple blue pink amber green red";

type Oops = String;

/// No number in a scene is larger, and no part stands further out. The rasteriser fails on numbers far beyond.
pub const LARGEST: f32 = 100_000.0;

impl Part {
    pub fn num(&self, k: &str, or: f32) -> f32 {
        self.v.get(k).and_then(Value::as_f64).map_or(or, |v| v as f32)
    }
    pub fn str(&self, k: &str) -> &str {
        self.v.get(k).and_then(Value::as_str).unwrap_or("")
    }
    pub fn is(&self, k: &str) -> bool {
        self.v.get(k).and_then(Value::as_bool).unwrap_or(false)
    }
}

fn near<'a>(word: &str, all: &'a str) -> &'a str {
    // The one that shares most letters at the start is what was meant, more often than not.
    all.split(' ').max_by_key(|a| a.chars().zip(word.chars()).take_while(|(a, b)| a == b).count()).unwrap_or("")
}

fn check(v: &Map<String, Value>, kind: &str, fields: &str, at: &str) -> Result<(), Oops> {
    for (k, x) in v {
        if !fields.split(' ').chain(ALL.split(' ')).any(|f| f == k) {
            return Err(format!("{at}: a {kind} has no \"{k}\". Did you mean \"{}\"? It has: {fields} {ALL}", near(k, &format!("{fields} {ALL}"))));
        }
        let want = match k.as_str() {
            "x" | "y" | "w" | "h" | "gap" | "pad" | "size" | "value" | "line" | "box" => ("a number", x.is_number()),
            "card" | "live" | "quiet" | "click" | "drag" | "drop" | "bold" | "fill" => ("true or false", x.is_boolean()),
            "children" => ("a list", x.is_array()),
            _ => ("a text", x.is_string()),
        };
        if !want.1 {
            return Err(format!("{at}: \"{k}\" must be {}, and is {x}", want.0));
        }
        if x.as_f64().is_some_and(|n| n.abs() > LARGEST as f64) {
            return Err(format!("{at}: \"{k}\" is {x}, and {LARGEST} is the most"));
        }
        let one_of = |all: &str| match x.as_str() {
            Some(s) if !all.split(' ').any(|a| a == s) => Err(format!("{at}: \"{k}\" cannot be \"{s}\". It is one of: {all}")),
            _ => Ok(()),
        };
        match k.as_str() {
            "state" => one_of(STATES)?,
            "color" => one_of(COLORS)?,
            "flow" => one_of("down right free graph")?,
            "align" => one_of("start center end fill")?,
            _ => {}
        }
    }
    Ok(())
}

/// Lays a scene out. Links come last in the list of a box but are drawn first.
pub fn layout(scene: &Value, fonts: &Fonts) -> Result<Vec<Part>, Oops> {
    let mut parts = vec![];
    build(scene, "scene", "", None, &mut parts, fonts)?;
    if let Some(p) = parts.iter().find(|p| [p.x, p.y, p.w, p.h].iter().any(|n| n.abs() > LARGEST)) {
        return Err(format!("\"{}\" stands at {:.0},{:.0} and is {:.0} by {:.0}, and {LARGEST} is the most", p.id, p.x, p.y, p.w, p.h));
    }
    let mut seen: HashMap<String, usize> = HashMap::new();
    for (i, p) in parts.iter().enumerate() {
        if let Some(_) = seen.insert(p.id.clone(), i) {
            return Err(format!("the id \"{}\" is there twice. Give the box round one of them a \"scope\", which goes before every id in it", p.id));
        }
    }
    for p in parts.iter().filter(|p| p.kind == "link") {
        for end in ["from", "to"] {
            if !seen.contains_key(p.str(end)) {
                return Err(format!("the link \"{}\" goes {end} \"{}\", and no part has that id", p.id, p.str(end)));
            }
        }
    }
    Ok(parts)
}

fn build(v: &Value, at: &str, scope: &str, inside: Option<usize>, parts: &mut Vec<Part>, f: &Fonts) -> Result<usize, Oops> {
    let Value::Object(o) = v else { return Err(format!("{at}: a part is an object, and this is {}", v.to_string().chars().take(60).collect::<String>())) };
    let name = o.get("kind").and_then(Value::as_str).unwrap_or("box");
    let Some((kind, fields)) = KINDS.iter().find(|k| k.0 == name) else {
        return Err(format!("{at}: there is no kind \"{name}\". There are: box text bar sign path link"));
    };
    check(o, kind, fields, at)?;
    if *kind == "path" {
        crate::view::path(o.get("d").and_then(Value::as_str).unwrap_or("")).map_err(|e| format!("{at}: {e}"))?;
    }
    let mut o = o.clone();
    let own = |s: &str| if scope.is_empty() { s.to_string() } else { format!("{scope}/{s}") };
    let id = match o.get("id").and_then(Value::as_str) {
        Some(id) => own(id),
        // A part without a name has that of its place, so it still glides as long as it keeps it.
        None if *kind == "link" => own(&format!("{}>{}", o.get("from").and_then(Value::as_str).unwrap_or(""), o.get("to").and_then(Value::as_str).unwrap_or(""))),
        None => format!("{}~{}", inside.map_or("", |i| &parts[i].id), at.rsplit('.').next().unwrap_or("")),
    };
    for end in ["from", "to"] {
        if let Some(Value::String(s)) = o.get_mut(end) {
            *s = own(s);
        }
    }
    let kids = match o.remove("children") {
        Some(Value::Array(a)) => a,
        _ => vec![],
    };
    let me = parts.len();
    parts.push(Part { id, kind, v: o, x: 0.0, y: 0.0, w: 0.0, h: 0.0, inside });
    let inner = match parts[me].str("scope") {
        "" => scope.to_string(),
        s => own(s),
    };
    let mut places = vec![];
    for (n, k) in kids.iter().enumerate() {
        places.push(build(k, &format!("{at}.children[{n}]"), &inner, Some(me), parts, f)?);
    }
    let (w, h) = size(me, &places, parts, f);
    let p = &mut parts[me];
    // A box is never too small for what is in it.
    let least = |n: f32, own: f32| if p.kind == "box" { n.max(own) } else { n };
    (p.w, p.h) = (least(p.num("w", w), w), least(p.num("h", h), h));
    if inside.is_none() {
        shift(parts, me, 0.0, 0.0);
    }
    Ok(me)
}

/// Children know only their place in their parent until the whole tree is there.
fn shift(parts: &mut Vec<Part>, me: usize, x: f32, y: f32) {
    let mut done: HashMap<usize, (f32, f32)> = HashMap::from([(me, (x, y))]);
    for i in me..parts.len() {
        let (px, py) = parts[i].inside.and_then(|p| done.get(&p)).copied().unwrap_or((0.0, 0.0));
        parts[i].x += px;
        parts[i].y += py;
        done.insert(i, (parts[i].x, parts[i].y));
    }
}

fn size(me: usize, kids: &[usize], parts: &mut [Part], f: &Fonts) -> (f32, f32) {
    let p = parts[me].clone();
    match p.kind {
        "text" => {
            let s = p.num("size", 24.0);
            let font = if p.is("bold") { &f.bold } else { &f.plain };
            return (font.width(p.str("text"), s).ceil(), (s * 1.3).ceil());
        }
        "bar" => return (200.0, 8.0),
        "sign" => return (p.num("size", 26.0), p.num("size", 26.0)),
        "path" => return (48.0, 48.0),
        "link" => return (0.0, 0.0),
        _ => {}
    }
    let kids: Vec<usize> = kids.iter().copied().filter(|k| parts[*k].kind != "link").collect();
    let (pad, gap) = (p.num("pad", if p.is("card") { 20.0 } else { 0.0 }), p.num("gap", 12.0));
    let (mut w, mut h) = (0f32, 0f32);
    match p.str("flow") {
        "right" | "down" | "" => {
            let across = p.str("flow") == "right";
            let mut at = 0.0;
            for k in &kids {
                let c = &mut parts[*k];
                if across { c.x += pad + at } else { c.y += pad + at }
                at += if across { c.w } else { c.h } + gap;
                (w, h) = if across { (at - gap, h.max(c.h)) } else { (w.max(c.w), at - gap) };
            }
            let align = p.str("align");
            let (iw, ih) = ((p.num("w", 0.0) - 2.0 * pad).max(w), (p.num("h", 0.0) - 2.0 * pad).max(h));
            for k in &kids {
                let c = &mut parts[*k];
                if align == "fill" && c.kind == "box" {
                    if across { c.h = ih } else { c.w = iw }
                }
                let room = if across { ih - c.h } else { iw - c.w };
                let by = room * if align == "center" { 0.5 } else if align == "end" { 1.0 } else { 0.0 };
                if across { c.y += pad + by } else { c.x += pad + by }
            }
        }
        flow => {
            if flow == "graph" {
                graph(me, &kids, parts, p.num("gap", 60.0));
            }
            for k in &kids {
                let c = &mut parts[*k];
                if flow == "free" {
                    (c.x, c.y) = (c.num("x", 0.0), c.num("y", 0.0));
                }
                c.x += pad;
                c.y += pad;
                (w, h) = (w.max(c.x - pad + c.w), h.max(c.y - pad + c.h));
            }
        }
    }
    (w + 2.0 * pad, h + 2.0 * pad)
}

/// Columns from left to right: a part stands one column after the last of those that link to it.
fn graph(me: usize, kids: &[usize], parts: &mut [Part], gap: f32) {
    let at = |id: &str| kids.iter().position(|k| parts[*k].id == id);
    let links: Vec<(usize, usize)> = parts.iter().filter(|p| p.kind == "link" && p.inside == Some(me)).filter_map(|l| Some((at(l.str("from"))?, at(l.str("to"))?))).collect();
    let mut col = vec![0usize; kids.len()];
    // As often as there are parts and no more, so that a ring ends too.
    for _ in 0..kids.len() {
        for (a, b) in &links {
            if a != b {
                col[*b] = col[*b].max((col[*a] + 1).min(kids.len() - 1));
            }
        }
    }
    let cols = col.iter().max().map_or(0, |c| c + 1);
    let row = gap * 0.6;
    let high = |c: usize| kids.iter().zip(&col).filter(|k| *k.1 == c).map(|k| parts[*k.0].h + row).sum::<f32>() - row;
    let most = (0..cols).map(high).fold(0.0, f32::max);
    let mut x = 0.0;
    let mut places = vec![];
    for c in 0..cols {
        let here: Vec<usize> = (0..kids.len()).filter(|k| col[*k] == c).collect();
        if here.is_empty() {
            continue;
        }
        let mut y = (most - high(c)) / 2.0;
        let mut wide = 0f32;
        for k in here {
            let p = &parts[kids[k]];
            places.push((kids[k], x, y));
            y += p.h + row;
            wide = wide.max(p.w);
        }
        x += wide + gap * 1.6;
    }
    places.into_iter().for_each(|(k, x, y)| (parts[k].x, parts[k].y) = (x, y));
}
