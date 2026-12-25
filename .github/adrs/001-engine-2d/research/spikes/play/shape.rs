//! Words of SVG and CSS turned into shapes and paint: colours, gradients, and the "d" of a path.
use serde_json::Value;
use tiny_skia::*;

pub fn colour(s: &str) -> Result<[f32; 4], String> {
    let s = s.trim();
    let bad = || format!("\"{s}\" is no colour. Write \"#ff5e87\", \"#ff5e8780\", \"rgba(255, 94, 135, 0.5)\", \"hsl(300, 80%, 60%)\" or a name such as \"white\"");
    if let Some(h) = s.strip_prefix('#') {
        let h: String = if h.len() <= 4 { h.chars().flat_map(|c| [c, c]).collect() } else { h.into() };
        let n = u32::from_str_radix(&h, 16).map_err(|_| bad())?;
        let n = match h.len() { 6 => n << 8 | 255, 8 => n, _ => return Err(bad()) };
        return Ok([24, 16, 8, 0].map(|b| (n >> b & 255) as f32 / 255.0));
    }
    if let Some((name, rest)) = s.split_once('(') {
        let n: Vec<f32> = rest.trim_end_matches(')').split([',', ' ', '/']).filter(|w| !w.is_empty())
            .map(|w| match w.strip_suffix('%') { Some(p) => p.parse::<f32>().map(|p| p / 100.0), None => w.trim_end_matches("deg").parse() }).collect::<Result<_, _>>().map_err(|_| bad())?;
        let a = n.get(3).copied().unwrap_or(1.0);
        return match (name.trim_end_matches('a'), n.len()) {
            ("rgb", 3 | 4) => Ok([n[0] / 255.0, n[1] / 255.0, n[2] / 255.0, a].map(|c| c.clamp(0.0, 1.0))),
            ("hsl", 3 | 4) => {
                let f = |k: f32| {
                    let k = (k + n[0].rem_euclid(360.0) / 30.0) % 12.0;
                    n[2] - n[1] * n[2].min(1.0 - n[2]) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
                };
                Ok([f(0.0), f(8.0), f(4.0), a].map(|c| c.clamp(0.0, 1.0)))
            }
            _ => Err(bad()),
        };
    }
    let hex = match s {
        "white" => "#fff", "black" => "#000", "transparent" | "none" => "#0000", "red" => "#f00", "green" => "#008000", "blue" => "#00f", "yellow" => "#ff0", "orange" => "#ffa500",
        "purple" => "#800080", "pink" => "#ffc0cb", "hotpink" => "#ff69b4", "cyan" => "#0ff", "magenta" => "#f0f", "gray" | "grey" => "#808080", "gold" => "#ffd700", "lime" => "#0f0",
        "violet" => "#ee82ee", "silver" => "#c0c0c0", "navy" => "#000080", "teal" => "#008080", "coral" => "#ff7f50", "deepskyblue" => "#00bfff",
        _ => return Err(bad()),
    };
    colour(hex)
}

fn solid(c: [f32; 4], alpha: f32) -> Color {
    Color::from_rgba(c[0], c[1], c[2], (c[3] * alpha).clamp(0.0, 1.0)).unwrap_or(Color::TRANSPARENT)
}

/// A colour, a number as in PixiJS, or {"type": "linear" | "radial", "stops": [[0, "#.."], ..]} with x1 y1 x2 y2, or cx cy r, in parts of the box of the shape.
pub fn paint(v: &Value, b: Rect, alpha: f32, blend: BlendMode) -> Result<Paint<'static>, String> {
    let shader = match v {
        Value::String(s) => Shader::SolidColor(solid(colour(s)?, alpha)),
        Value::Number(n) => Shader::SolidColor(solid(colour(&format!("#{:06x}", n.as_u64().unwrap_or(0) & 0xffffff))?, alpha)),
        Value::Object(o) => {
            let n = |k: &str, or: f32| o.get(k).and_then(Value::as_f64).map_or(or, |v| v as f32);
            let at = |x: f32, y: f32| Point::from_xy(b.x() + x * b.width(), b.y() + y * b.height());
            let mut stops = vec![];
            let list = o.get("stops").and_then(Value::as_array).ok_or("a gradient needs \"stops\": [[0, \"#ff5e87\"], [1, \"#00b0ff\"]]")?;
            for (i, s) in list.iter().enumerate() {
                let (at, c) = match s {
                    Value::Array(a) if a.len() == 2 => (a[0].as_f64().unwrap_or(0.0) as f32, a[1].as_str().unwrap_or("")),
                    Value::Object(s) => (s.get("offset").and_then(Value::as_f64).unwrap_or(0.0) as f32, s.get("color").and_then(Value::as_str).unwrap_or("")),
                    Value::String(s) => (i as f32 / (list.len().max(2) - 1) as f32, s.as_str()),
                    _ => return Err("a stop is [0.5, \"#ff5e87\"]".into()),
                };
                stops.push(GradientStop::new(at, solid(colour(c)?, alpha)));
            }
            // A box without any size has no gradient.
            let flat = || Shader::SolidColor(Color::TRANSPARENT);
            match o.get("type").and_then(Value::as_str).unwrap_or("linear") {
                "linear" => LinearGradient::new(at(n("x1", 0.0), n("y1", 0.0)), at(n("x2", 0.0), n("y2", 1.0)), stops, SpreadMode::Pad, Transform::identity()).unwrap_or_else(flat),
                "radial" => {
                    let c = at(n("cx", 0.5), n("cy", 0.5));
                    RadialGradient::new(c, 0.0, c, (n("r", 0.5) * b.width().max(b.height())).max(0.01), stops, SpreadMode::Pad, Transform::identity()).unwrap_or_else(flat)
                }
                t => return Err(format!("a gradient is \"linear\" or \"radial\", and not \"{t}\"")),
            }
        }
        v => return Err(format!("a paint is a colour or a gradient, and this is {v}")),
    };
    Ok(Paint { shader, blend_mode: blend, anti_alias: true, ..Default::default() })
}

pub fn blend(s: &str) -> Result<BlendMode, String> {
    Ok(match s {
        "" | "normal" | "source-over" => BlendMode::SourceOver,
        "add" | "lighter" | "plus-lighter" => BlendMode::Plus,
        "screen" => BlendMode::Screen,
        "multiply" => BlendMode::Multiply,
        "overlay" => BlendMode::Overlay,
        "darken" => BlendMode::Darken,
        "lighten" => BlendMode::Lighten,
        "difference" => BlendMode::Difference,
        "erase" | "destination-out" => BlendMode::DestinationOut,
        _ => return Err(format!("\"blend\" cannot be \"{s}\". It is one of: normal add screen multiply overlay darken lighten difference erase")),
    })
}

/// The whole of SVG's path language.
pub fn path(d: &str) -> Result<Path, String> {
    let b = d.as_bytes();
    let (mut i, mut p) = (0, PathBuilder::new());
    let (mut at, mut start, mut back) = ((0f32, 0f32), (0f32, 0f32), (0f32, 0f32));
    let (mut verb, mut before) = (b' ', b' ');
    let skip = |i: &mut usize| while *i < b.len() && (b[*i].is_ascii_whitespace() || b[*i] == b',') { *i += 1 };
    loop {
        skip(&mut i);
        if i >= b.len() {
            break;
        }
        if b[i].is_ascii_alphabetic() {
            verb = b[i];
            i += 1;
        } else if verb.to_ascii_uppercase() == b'Z' || verb == b' ' {
            return Err(format!("\"d\": a letter such as M or L is missing before place {i}"));
        }
        let mut n = |flag: bool| -> Result<f32, String> {
            skip(&mut i);
            let from = i;
            if flag {
                i += 1;
            } else {
                if i < b.len() && (b[i] == b'-' || b[i] == b'+') { i += 1 }
                let mut dot = false;
                while i < b.len() && (b[i].is_ascii_digit() || (b[i] == b'.' && !dot) || b[i] == b'e' || (b[i] == b'-' && b[i - 1] == b'e')) {
                    dot |= b[i] == b'.';
                    i += 1;
                }
            }
            d.get(from..i.min(b.len())).and_then(|s| s.parse::<f32>().ok()).filter(|n| n.abs() < 1e6).ok_or(format!("\"d\": a number is missing or too large after {} at place {from}", verb as char))
        };
        let rel = verb.is_ascii_lowercase();
        let o = if rel { at } else { (0.0, 0.0) };
        let v = verb.to_ascii_uppercase();
        let two = |f: &mut dyn FnMut(bool) -> Result<f32, String>| -> Result<(f32, f32), String> { Ok((o.0 + f(false)?, o.1 + f(false)?)) };
        let old = at;
        match v {
            b'M' => { at = two(&mut n)?; start = at; p.move_to(at.0, at.1); verb = if rel { b'l' } else { b'L' } }
            b'L' => { at = two(&mut n)?; p.line_to(at.0, at.1) }
            b'H' => { at.0 = o.0 + n(false)?; p.line_to(at.0, at.1) }
            b'V' => { at.1 = o.1 + n(false)?; p.line_to(at.0, at.1) }
            b'C' | b'S' => {
                let a = if v == b'C' { two(&mut n)? } else if b"CS".contains(&before) { (2.0 * old.0 - back.0, 2.0 * old.1 - back.1) } else { old };
                let c = two(&mut n)?;
                at = two(&mut n)?;
                p.cubic_to(a.0, a.1, c.0, c.1, at.0, at.1);
                back = c;
            }
            b'Q' | b'T' => {
                let c = if v == b'Q' { two(&mut n)? } else if b"QT".contains(&before) { (2.0 * old.0 - back.0, 2.0 * old.1 - back.1) } else { old };
                at = two(&mut n)?;
                p.quad_to(c.0, c.1, at.0, at.1);
                back = c;
            }
            b'A' => {
                let (rx, ry, turn, large, sweep) = (n(false)?.abs(), n(false)?.abs(), n(false)?.to_radians(), n(true)? != 0.0, n(true)? != 0.0);
                at = two(&mut n)?;
                arc(&mut p, old, at, rx, ry, turn, large, sweep);
            }
            b'Z' => { p.close(); at = start }
            _ => return Err(format!("\"d\" has the letter {}, which SVG does not know", verb as char)),
        }
        before = v;
    }
    p.finish().ok_or("\"d\" draws nothing".into())
}

/// The arc of the SVG specification, appendix B.2.4, as curves of at most a quarter turn.
#[allow(clippy::too_many_arguments)]
fn arc(p: &mut PathBuilder, a: (f32, f32), b: (f32, f32), rx: f32, ry: f32, turn: f32, large: bool, sweep: bool) {
    if rx < 1e-6 || ry < 1e-6 || a == b {
        return p.line_to(b.0, b.1);
    }
    let (sin, cos) = turn.sin_cos();
    let (dx, dy) = ((a.0 - b.0) / 2.0, (a.1 - b.1) / 2.0);
    let (x, y) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    let grow = ((x / rx).powi(2) + (y / ry).powi(2)).sqrt().max(1.0);
    let (rx, ry) = (rx * grow, ry * grow);
    let q = (rx * y).powi(2) + (ry * x).powi(2);
    let k = (((rx * ry).powi(2) - q).max(0.0) / q).sqrt() * if large == sweep { -1.0 } else { 1.0 };
    let (cx, cy) = (k * rx * y / ry, -k * ry * x / rx);
    let mid = (cos * cx - sin * cy + (a.0 + b.0) / 2.0, sin * cx + cos * cy + (a.1 + b.1) / 2.0);
    let from = ((y - cy) / ry).atan2((x - cx) / rx);
    let mut by = ((-y - cy) / ry).atan2((-x - cx) / rx) - from;
    if sweep && by < 0.0 { by += std::f32::consts::TAU } else if !sweep && by > 0.0 { by -= std::f32::consts::TAU }
    let parts = (by.abs() / 1.5708).ceil().max(1.0);
    let (step, t) = (by / parts, (by / parts / 4.0).tan() * 4.0 / 3.0);
    let at = |x: f32, y: f32| (mid.0 + cos * rx * x - sin * ry * y, mid.1 + sin * rx * x + cos * ry * y);
    for n in 0..parts as i32 {
        let ((s0, c0), (s1, c1)) = ((from + step * n as f32).sin_cos(), (from + step * (n + 1) as f32).sin_cos());
        let (u, v, w) = (at(c0 - t * s0, s0 + t * c0), at(c1 + t * s1, s1 - t * c1), at(c1, s1));
        p.cubic_to(u.0, u.1, v.0, v.1, w.0, w.1);
    }
}
