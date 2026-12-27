//! What an agent needs to judge its own work in one look: many moments in one picture, what changed, and what a careful person would point at.
use crate::scene::Scene;
use skia_safe::{Contains, AlphaType, Color, ColorType, Data, Font, FontMgr, FontStyle, Image, ImageInfo, Paint, Rect, SamplingOptions, images, surfaces};
use std::collections::BTreeMap;

/// The sizes of panes that a scene is looked at in: a full tab, a full screen, a half, a quarter, and a narrow one at the side.
pub const PANES: [(u32, u32); 5] = [(149, 50), (211, 61), (100, 31), (60, 41), (44, 61)];
/// Letters of the terminal have about 26 pixels on this screen. Below this nobody reads with ease.
const SMALL: f32 = 18.0;

/// A node as it stands in the picture.
#[derive(Clone)]
pub struct Seen { pub i: usize, pub id: String, pub kind: &'static str, pub area: Rect, pub alpha: f32, pub text: String, pub clip: Option<Rect> }

pub fn seen(s: &Scene, now: f32, size: (i32, i32)) -> Vec<Seen> {
    let all = s.places(now, size);
    let boxed = |i: usize| {
        let w = |k: &str| s.nodes[i].v.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        let (w, h) = (w("width"), w("height"));
        (w > 0.0 && h > 0.0).then(|| Rect::from_wh(w, h))
    };
    let mut out = vec![];
    for (i, n) in s.nodes.iter().enumerate() {
        if !all[i].seen || all[i].alpha < 0.02 { continue }
        let own = match n.kind() {
            "group" => continue,
            "shader" => Some(boxed(i).unwrap_or(Rect::from_wh(s.size.0, s.size.1))),
            "image" | "particles" => boxed(i),
            _ => s.shape(n, now).map(|p| p.bounds()),
        };
        let Some(own) = own else { continue };
        let clip = s.round(i).skip(1).filter(|u| s.nodes[*u].clips).filter_map(|u| boxed(u).map(|b| all[u].at.bounds(b))).reduce(|a, b| { let mut a = a; if a.intersect(b) { a } else { Rect::new_empty() } });
        let area = all[i].at.bounds(own);
        // What is wholly cut away is not seen.
        if clip.is_some_and(|c| !c.intersects(area)) { continue }
        out.push(Seen { i, id: n.id.clone(), kind: n.kind(), area, alpha: all[i].alpha, text: if n.kind() == "text" { n.words().into() } else { String::new() }, clip });
    }
    out
}

fn short(s: &str) -> String {
    let t: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() > 36 { t.chars().take(35).collect::<String>() + "…" } else { t }
}

fn light(p: [f32; 3]) -> f32 {
    let f = |c: f32| if c > 0.03928 { ((c + 0.055) / 1.055).powf(2.4) } else { c / 12.92 };
    0.2126 * f(p[0]) + 0.7152 * f(p[1]) + 0.0722 * f(p[2])
}

/// What a careful person would point at. Each names the node, and none of them is sure to be wrong: a hint is not a fault.
pub fn hints(s: &Scene, now: f32, size: (i32, i32), picture: &[u8]) -> Vec<String> {
    let all = seen(s, now, size);
    let (w, h) = (size.0 as f32, size.1 as f32);
    let places = s.places(now, size);
    let mut out: Vec<String> = vec![];
    let texts: Vec<&Seen> = all.iter().filter(|n| n.kind == "text" && !n.text.trim().is_empty() && n.alpha > 0.15 && n.area.intersects(Rect::from_wh(w, h))).collect();
    // What a group cuts off lies on nothing.
    let left = |n: &Seen| { let mut a = n.area; if n.clip.is_none_or(|c| a.intersect(c)) { a } else { Rect::new_empty() } };
    // The same words in the same trouble many times are said once, with how many.
    let mut many: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut say = |what: &'static str, who: String| many.entry(what).or_default().push(who);
    // A large view over the rest, with a veil between: what is under it is out of play until it closes, and no fault.
    let under = |a: Rect, i: usize, before: usize| all.iter().any(|v| v.i > i && v.i < before && matches!(v.kind, "rect" | "shader" | "path") && v.alpha > 0.3 && covers(v.area, a) && v.area.width() * v.area.height() > a.width() * a.height() * 3.0 && filled(s, v));
    // A box between two texts, such as a tip over a list, keeps them apart where they would meet.
    let apart = |a: Rect, i: usize, before: usize| all.iter().any(|v| v.i > i && v.i < before && v.kind == "rect" && v.alpha > 0.6 && covers(v.area, a) && filled(s, v));
    for t in texts.iter().filter(|t| !under(t.area, t.i, usize::MAX)) {
        let tall = s.nodes[t.i].v.get("fontSize").and_then(|v| v.as_f64()).unwrap_or(24.0) as f32 * places[t.i].at.grow();
        let name = format!("{} \"{}\"", t.id, short(&t.text));
        if tall < SMALL { say("too small to read in this pane", format!("{name}: its letters have {tall:.0} pixels, those of the terminal 26")) }
        let l = left(t);
        let over = [(-l.left, "left"), (-l.top, "top"), (l.right - w, "right"), (l.bottom - h, "bottom")];
        if let Some((by, side)) = over.iter().max_by(|a, b| a.0.total_cmp(&b.0)).filter(|o| o.0 > 3.0) { say("runs out of the picture", format!("{name}: by {by:.0} pixels at the {side}")) }
        if let Some(c) = t.clip {
            // Above and below it is a list that scrolls. At the sides, words lose their ends.
            let cut = (c.left - t.area.left).max(t.area.right - c.right);
            if cut > 3.0 { say("is cut off by the group it is in", format!("{name}: by {cut:.0} pixels")) }
        }
        // The smallest box under it that holds the beginning of the text is the one that it is meant to stand in.
        let start = (t.area.left + 1.0, t.area.center_y());
        let holder = all.iter().filter(|b| b.i < t.i && b.kind == "rect" && b.alpha > 0.15 && b.area.left <= start.0 && b.area.right > start.0 && b.area.top <= start.1 && b.area.bottom > start.1)
            // Not one that a card between them hides.
            .filter(|b| !all.iter().any(|c| c.i > b.i && c.i < t.i && c.kind == "rect" && c.alpha > 0.5 && filled(s, c) && covers(c.area, b.area)))
            .min_by(|a, b| (a.area.width() * a.area.height()).total_cmp(&(b.area.width() * b.area.height())));
        if let Some(b) = holder {
            let by = (t.area.right - b.area.right).max(left(t).bottom - b.area.bottom - tall * 0.3);
            // A bar that is filled as far as something is, is no box for a text.
            if by > 2.0 && b.area.height() > tall { say("runs out of the box under it", format!("{name}: by {by:.0} pixels, out of {}", b.id)) }
        }
        if let Some(ratio) = contrast(s, t, places[t.i].at.grow(), size, picture) && ratio < 2.6 { say("is hard to tell from its ground", format!("{name}: a contrast of {ratio:.1}, and 4.5 reads well")) }
    }
    let mut order: Vec<usize> = (0..texts.len()).collect();
    order.sort_by(|a, b| texts[*a].area.left.total_cmp(&texts[*b].area.left));
    for (k, a) in order.iter().enumerate() {
        let a = texts[*a];
        for b in order[k + 1..].iter().map(|b| texts[*b]).take_while(|b| b.area.left < a.area.right) {
            let (p, q) = (left(a), left(b));
            let (x, y) = (p.right.min(q.right) - p.left.max(q.left), p.bottom.min(q.bottom) - p.top.max(q.top));
            let least = a.area.height().min(b.area.height());
            // The same words twice are a shadow or a glow, and a box of letters has air above and below.
            if x > 4.0 && y > least * 0.35 && a.text != b.text && a.alpha.min(b.alpha) > 0.3 && !under(if a.i < b.i { a.area } else { b.area }, a.i.min(b.i), a.i.max(b.i)) && !apart(Rect::from_ltrb(p.left.max(q.left), p.top.max(q.top), p.right.min(q.right), p.bottom.min(q.bottom)), a.i.min(b.i), a.i.max(b.i)) { say("stand on each other", format!("{} \"{}\" and {} \"{}\"", a.id, short(&a.text), b.id, short(&b.text))) }
        }
    }
    for n in s.nodes.iter().filter(|n| n.v.get("interactive").or(n.v.get("draggable")).and_then(|v| v.as_bool()).unwrap_or(false)).take(80) {
        let Some(i) = s.find(&n.id) else { continue };
        if !places[i].seen || places[i].alpha < 0.02 { continue }
        let mine: Vec<Rect> = all.iter().filter(|a| s.round(a.i).any(|u| u == i)).map(|a| a.area).filter(|a| a.intersects(Rect::from_wh(w, h))).collect();
        let hit = mine.iter().any(|a| [(0.5, 0.5), (0.1, 0.5), (0.9, 0.5), (0.5, 0.1), (0.5, 0.9), (0.25, 0.25), (0.75, 0.75)].iter().any(|(x, y)| {
            let p = (a.left + a.width() * x, a.top + a.height() * y);
            s.hit(p.0, p.1, now, size).is_some_and(|h| h == i || s.round(h).any(|u| u == i))
        }));
        if !mine.is_empty() && !hit && !mine.iter().all(|a| under(*a, s.ends[i] - 1, usize::MAX) && veiled(&all, *a, s.ends[i] - 1, w * h)) { say("can never be hit, though it listens", format!("{} ({})", n.id, n.kind())) }
    }
    for (what, who) in many {
        for one in who.iter().take(4) { out.push(format!("{what}: {one}")) }
        if who.len() > 4 { out.push(format!("{what}: {} more", who.len() - 4)) }
    }
    out
}

fn covers(a: Rect, b: Rect) -> bool {
    a.left <= b.left + 1.0 && a.top <= b.top + 1.0 && a.right >= b.right - 1.0 && a.bottom >= b.bottom - 1.0
}

/// Whether something as large as most of the picture lies over a place, which is a veil and not a mistake.
fn veiled(all: &[Seen], a: Rect, i: usize, whole: f32) -> bool {
    all.iter().any(|v| v.i > i && covers(v.area, a) && v.area.width() * v.area.height() > whole * 0.4)
}

fn filled(s: &Scene, v: &Seen) -> bool {
    match s.nodes[v.i].v.get("fill") {
        // A shader covers as it likes.
        None => v.kind == "shader",
        Some(f) => f.as_str().is_none_or(|f| crate::draw::colour(f).is_ok_and(|c| c[3] > 0.3)),
    }
}

/// How a text stands out from what is round its letters: 1 is not at all, 21 is white on black.
fn contrast(s: &Scene, t: &Seen, grow: f32, size: (i32, i32), picture: &[u8]) -> Option<f32> {
    let fill = match s.nodes[t.i].v.get("fill") { None => [0.945, 0.918, 1.0, 1.0], Some(v) => crate::draw::colour(v.as_str()?).ok()? };
    // The light of a text lies round its letters and is not their ground. That is a thin frame just outside of the light.
    let reach = s.nodes[t.i].look.glow.as_ref().map_or(0.0, |g| g.1 * grow);
    let letters = t.area.with_outset((reach, reach));
    let mut a = if reach > 0.0 { letters.with_outset((6.0, 6.0)) } else { t.area };
    if !a.intersect(Rect::from_wh(size.0 as f32, size.1 as f32)) || a.width() < 4.0 || a.height() < 4.0 { return None }
    // Letters cover less than half of their box, so the shade that is there most often is the ground. Light on it spreads it over shades beside each other, which
    // count together, or the letters, all of one shade, would be taken for it.
    let mut count = [(0u32, [0f32; 3]); 32];
    for y in (a.top as usize..a.bottom as usize).step_by(2) {
        for x in (a.left as usize..a.right as usize).step_by(2) {
            if reach > 0.0 && letters.contains(Rect::from_xywh(x as f32, y as f32, 1.0, 1.0)) { continue }
            let p = &picture[(y * size.0 as usize + x) * 4..][..3];
            let c = [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0];
            let bin = &mut count[((c[0] + c[1] + c[2]) / 3.0 * 31.0) as usize];
            bin.0 += 1;
            (0..3).for_each(|k| bin.1[k] += c[k]);
        }
    }
    let most = count.windows(3).max_by_key(|w| w.iter().map(|c| c.0).sum::<u32>())?;
    let ground: [f32; 3] = std::array::from_fn(|k| most.iter().map(|c| c.1[k]).sum::<f32>() / most.iter().map(|c| c.0).sum::<u32>().max(1) as f32);
    let solid = fill[3] * t.alpha;
    let ink: [f32; 3] = std::array::from_fn(|k| fill[k] * solid + ground[k] * (1.0 - solid));
    let (a, b) = (light(ink), light(ground));
    Some((a.max(b) + 0.05) / (a.min(b) + 0.05))
}

pub fn image(rgba: &[u8], size: (i32, i32)) -> Option<Image> {
    images::raster_from_data(&ImageInfo::new(size, ColorType::RGBA8888, AlphaType::Premul, None), Data::new_copy(rgba), size.0 as usize * 4)
}

/// Many pictures in one, each with a line of words above it, so that a model looks once and pays for one small picture.
pub fn sheet(tiles: &[(String, Image)], across: usize, wide: i32) -> Option<Image> {
    const WORDS: i32 = 26;
    let across = across.min(tiles.len()).max(1);
    let w = (wide - (across as i32 + 1) * 6) / across as i32;
    let tall: Vec<i32> = tiles.chunks(across).map(|row| row.iter().map(|t| (t.1.height() as f32 * (w as f32 / t.1.width() as f32)).min(w as f32 * 1.1) as i32).max().unwrap_or(0)).collect();
    let mut s = surfaces::raster_n32_premul((wide, tall.iter().sum::<i32>() + (WORDS + 6) * tall.len() as i32))?;
    let c = s.canvas();
    c.clear(Color::from_rgb(58, 52, 70));
    let font = Font::from_typeface(FontMgr::new().legacy_make_typeface(None, FontStyle::normal())?, 17.0);
    let mut ink = Paint::default();
    ink.set_color(Color::WHITE).set_anti_alias(true);
    let mut y = 0;
    for (row, tall) in tiles.chunks(across).zip(&tall) {
        for (i, (words, picture)) in row.iter().enumerate() {
            let x = 6 + i as i32 * (w + 6);
            let k = (w as f32 / picture.width() as f32).min(*tall as f32 / picture.height() as f32);
            c.draw_str(words, (x, y + 19), &font, &ink);
            let to = Rect::from_xywh(x as f32, (y + WORDS) as f32, picture.width() as f32 * k, picture.height() as f32 * k);
            c.draw_image_rect_with_sampling_options(picture, None, to, SamplingOptions::from(skia_safe::CubicResampler::mitchell()), &Paint::default());
        }
        y += tall + WORDS + 6;
    }
    Some(s.image_snapshot())
}

/// How much of a picture is another one, in parts of a hundred, and where.
pub fn differs(a: &[u8], b: &[u8], wide: usize) -> (f32, Option<Rect>) {
    let (mut n, mut r) = (0u32, (usize::MAX, usize::MAX, 0, 0));
    for (i, (p, q)) in a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate() {
        if (0..3).any(|k| p[k].abs_diff(q[k]) > 12) {
            let (x, y) = (i % wide, i / wide);
            n += 1;
            r = (r.0.min(x), r.1.min(y), r.2.max(x), r.3.max(y));
        }
    }
    (n as f32 * 400.0 / a.len() as f32, (n > 0).then(|| Rect::new(r.0 as f32, r.1 as f32, r.2 as f32 + 1.0, r.3 as f32 + 1.0)))
}

/// Words of a line, where "two words" in quotes are one.
pub fn words(line: &str) -> Vec<String> {
    let (mut out, mut word, mut open, mut any) = (vec![], String::new(), false, false);
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => (open, any) = (!open, true),
            '\\' if open => if let Some(c) = chars.next() { word.push(if c == 'n' { '\n' } else { c }) },
            c if c.is_whitespace() && !open => if any || !word.is_empty() { out.push(std::mem::take(&mut word)); any = false },
            c => word.push(c),
        }
    }
    if any || !word.is_empty() { out.push(word) }
    out
}
