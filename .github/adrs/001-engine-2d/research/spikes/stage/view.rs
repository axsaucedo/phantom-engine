//! What is on the stage: the parts of the last scene, each on its way to its place, and what a hand does with them.
use crate::canvas::*;
use crate::ink::*;
use crate::pane::Event;
use crate::tree::*;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::time::Instant;
use tiny_skia::{Path, PathBuilder, Stroke, StrokeDash, Transform};

/// Where a part is shown, in its parent, on its way to where the scene has it.
struct Shown {
    x: Glide,
    y: Glide,
    w: Glide,
    h: Glide,
    here: Glide,
    lift: Glide,
}

pub struct Stage {
    pub fonts: Fonts,
    pub parts: Vec<Part>,
    pub canvas: Canvas,
    shown: HashMap<String, Shown>,
    /// The part that would take what is held, if it were let go now.
    target: Option<usize>,
    /// He has moved the view himself, so a new scene leaves it.
    moved: bool,
    size: (f32, f32),
    pub wrong: String,
    began: Instant,
}

impl Stage {
    pub fn new(w: u32, h: u32) -> Stage {
        let fonts = Fonts { bold: Font::new(650.0), plain: Font::new(450.0) };
        Stage { fonts, parts: vec![], canvas: Canvas::new(), shown: HashMap::new(), target: None, moved: false, size: (w as f32, h as f32), wrong: String::new(), began: Instant::now() }
    }

    pub fn resize(&mut self, w: u32, h: u32, now: Instant) {
        self.size = (w as f32, h as f32);
        self.fit(now);
    }

    pub fn fit(&mut self, now: Instant) {
        self.moved = false;
        if let Some(p) = self.parts.first() {
            let m = 60.0;
            self.canvas.camera.fit((-m, -m, p.w.max(200.0) + m, p.h.max(100.0) + m), self.size, 1.4, now);
        }
    }

    /// A new scene. One with a mistake is not shown: the last good one stays, with what is wrong over it.
    pub fn take(&mut self, scene: &Value, now: Instant) {
        let parts = match layout(scene, &self.fonts) {
            Ok(p) => p,
            Err(e) => return self.wrong = e,
        };
        self.wrong.clear();
        let old = std::mem::take(&mut self.parts);
        let held = self.canvas.holds().map(|i| old[i].id.clone());
        let was: HashMap<&str, usize> = old.iter().enumerate().map(|(i, p)| (p.id.as_str(), i)).collect();
        // Asked before anything is taken out of what is shown, since a place counts from all the boxes round it.
        let seen: Vec<(f32, f32)> = (0..old.len()).map(|i| self.place(&old, i, now)).collect();
        let first = old.is_empty();
        let mut shown = HashMap::new();
        let mut places: HashMap<String, (f32, f32)> = HashMap::new();
        for p in &parts {
            let up = p.inside.map(|i| &parts[i]);
            let to = (p.x - up.map_or(0.0, |u| u.x), p.y - up.map_or(0.0, |u| u.y));
            let base = up.map_or((0.0, 0.0), |u| places[&u.id]);
            let before = was.get(p.id.as_str()).map(|i| seen[*i]);
            let mut s = self.shown.remove(&p.id).unwrap_or_else(|| {
                let mut here = Glide::new(if first { 1.0 } else { 0.0 });
                here.to(1.0, now);
                Shown { x: Glide::new(to.0), y: Glide::new(to.1), w: Glide::new(p.w), h: Glide::new(p.h), here, lift: Glide::new(0.0) }
            });
            if let Some(b) = before {
                // Its parent may be another one now, or move itself: it starts from where it is seen.
                let i = was[p.id.as_str()];
                if old[i].inside.map(|i| &old[i].id) != up.map(|u| &u.id) {
                    s.x.set(b.0 - base.0);
                    s.y.set(b.1 - base.1);
                }
            }
            if held.as_ref() != Some(&p.id) {
                s.x.to(to.0, now);
                s.y.to(to.1, now);
            }
            s.w.to(p.w, now);
            s.h.to(p.h, now);
            places.insert(p.id.clone(), (base.0 + s.x.at(now), base.1 + s.y.at(now)));
            shown.insert(p.id.clone(), s);
        }
        let grown = old.first().map(|p| (p.w, p.h)) != parts.first().map(|p| (p.w, p.h));
        let over = self.target.is_some();
        (self.parts, self.shown, self.target) = (parts, shown, None);
        if let Some(id) = held {
            self.canvas.renumber(self.parts.iter().position(|p| p.id == id));
            // The hand can rest while scenes come, and still let go over the same box.
            if over && self.canvas.holds().is_some_and(|i| self.parts[i].is("drag")) {
                self.target = self.under(self.canvas.mouse.0, self.canvas.mouse.1, now);
            }
        }
        if grown && !self.moved {
            if self.canvas.holds().is_none() { self.fit(now) }
        }
    }

    /// Where a part is seen now, in the scene.
    fn place(&self, parts: &[Part], i: usize, now: Instant) -> (f32, f32) {
        let mut at = (0.0, 0.0);
        let mut i = Some(i);
        while let Some(n) = i {
            if let Some(s) = self.shown.get(&parts[n].id) {
                at = (at.0 + s.x.at(now), at.1 + s.y.at(now));
            }
            i = parts[n].inside;
        }
        at
    }

    fn has(&self, i: usize, x: f32, y: f32, now: Instant) -> bool {
        let (px, py) = self.place(&self.parts, i, now);
        let p = &self.parts[i];
        (px..px + p.w).contains(&x) && (py..py + p.h).contains(&y)
    }

    fn within(&self, mut i: usize, of: usize) -> bool {
        while i != of {
            match self.parts[i].inside {
                Some(up) => i = up,
                None => return false,
            }
        }
        true
    }

    /// The middle of a part in the window, for the tests.
    pub fn middle(&self, id: &str, now: Instant) -> Option<(f32, f32)> {
        let i = self.parts.iter().position(|p| p.id == id)?;
        let (x, y) = self.place(&self.parts, i, now);
        Some(self.canvas.camera.screen(x + self.parts[i].w / 2.0, y + self.parts[i].h / 2.0, now))
    }

    fn under(&self, x: f32, y: f32, now: Instant) -> Option<usize> {
        let w = self.canvas.camera.world(x, y, now);
        let hold = self.canvas.holds()?;
        (0..self.parts.len()).rev().find(|i| self.parts[*i].is("drop") && !self.within(*i, hold) && self.has(*i, w.0, w.1, now))
    }

    /// What the hand did, as a line for the application, if it is one it hears of.
    pub fn event(&mut self, e: &Event, now: Instant) -> Option<Value> {
        let parts = &self.parts;
        let places: Vec<(f32, f32)> = (0..parts.len()).map(|i| self.place(parts, i, now)).collect();
        let top = |x: f32, y: f32| (0..parts.len()).rev().find(|i| {
            let (p, at) = (&parts[*i], places[*i]);
            (p.is("drag") || p.is("click")) && (at.0..at.0 + p.w).contains(&x) && (at.1..at.1 + p.h).contains(&y)
        });
        // A button in a card is no obstacle to dragging the card by it.
        let hit = |x: f32, y: f32| {
            let i = top(x, y)?;
            std::iter::successors(Some(i), |i| parts[*i].inside).find(|i| parts[*i].is("drag")).or(Some(i))
        };
        let clicked = if let Event::Release(0, x, y) = e {
            let w = self.canvas.camera.world(*x, *y, now);
            top(w.0, w.1).and_then(|i| std::iter::successors(Some(i), |i| parts[*i].inside).find(|i| parts[*i].is("click")))
        } else { None };
        let mut canvas = std::mem::replace(&mut self.canvas, Canvas::new());
        let (before, off) = (canvas.holds(), canvas.camera.off(now));
        let did = canvas.event(e, now, hit, |i| places[i]);
        self.moved |= canvas.camera.off(now) != off || matches!(e, Event::Wheel(..));
        self.canvas = canvas;
        if let (Some(b), true) = (before, before != self.canvas.holds())
            && let Some(s) = self.shown.get_mut(&self.parts[b].id)
        {
            s.lift.to(0.0, now);
        }
        let home = |s: &mut Stage, i: usize| {
            let p = &s.parts[i];
            let up = p.inside.map_or((0.0, 0.0), |u| (s.parts[u].x, s.parts[u].y));
            let to = (p.x - up.0, p.y - up.1);
            if let Some(n) = s.shown.get_mut(&p.id) {
                n.x.to(to.0, now);
                n.y.to(to.1, now);
            }
        };
        match did {
            Did::Grab(i) if self.parts[i].is("drag") => self.shown.get_mut(&self.parts[i].id)?.lift.to(1.0, now),
            Did::Drag(i, x, y) if self.parts[i].is("drag") => {
                let up = self.parts[i].inside.map_or((0.0, 0.0), |u| places[u]);
                let s = self.shown.get_mut(&self.parts[i].id)?;
                s.x.set(x - up.0);
                s.y.set(y - up.1);
                self.target = self.under(self.canvas.mouse.0, self.canvas.mouse.1, now);
            }
            Did::Drop(i, ..) if self.parts[i].is("drag") => {
                let (x, y) = self.canvas.camera.world(self.canvas.mouse.0, self.canvas.mouse.1, now);
                let on = self.target.take();
                // Between which of those that are in there already.
                let index = on.map(|t| {
                    // They can stand in a box within the one that takes the drop, and flow as that one does.
                    let row = |k: usize| self.parts[k].inside.is_some_and(|b| self.parts[b].str("flow") == "right");
                    let across = (0..self.parts.len()).find(|k| *k != i && self.parts[*k].is("drag") && self.within(*k, t)).is_some_and(row);
                    (0..self.parts.len()).filter(|k| *k != i && self.parts[*k].is("drag") && self.within(*k, t)).filter(|k| {
                        let (p, at) = (&self.parts[*k], places[*k]);
                        if across { at.0 + p.w / 2.0 < x } else { at.1 + p.h / 2.0 < y }
                    }).count()
                });
                home(self, i);
                return Some(json!({"event": "drop", "id": self.parts[i].id, "on": on.map(|t| self.parts[t].id.clone()), "index": index, "x": x.round(), "y": y.round()}));
            }
            // A scene took its drag away while it was held.
            Did::Drop(i, ..) | Did::Cancel(i) => {
                self.target = None;
                home(self, i)
            }
            Did::Click(Some(i)) => {
                // A scene can have moved it under the finger.
                home(self, i);
                return clicked.map(|i| json!({"event": "click", "id": self.parts[i].id}));
            }
            _ => {}
        }
        match e {
            Event::Key(c) if !c.is_control() || "\r\t".contains(*c) => Some(json!({"event": "key", "key": match c { '\r' => "Enter".into(), '\t' => "Tab".into(), ' ' => "Space".into(), c => c.to_string() }})),
            _ => None,
        }
    }

    pub fn moves(&self, now: Instant) -> bool {
        self.canvas.camera.moves(now) || self.shown.values().any(|s| [s.x, s.y, s.w, s.h, s.here, s.lift].iter().any(|g| g.moves(now)))
    }

    pub fn lively(&self) -> bool {
        self.parts.iter().any(|p| p.is("live") || (p.kind == "sign" && p.str("state") == "working"))
    }

    pub fn items(&self, now: Instant) -> Vec<Item> {
        // Lights go 20 times a second, also while a hand moves something 60 times.
        let mut out = Out { items: vec![], z: self.canvas.camera.zoom(now), t: (now.saturating_duration_since(self.began).as_secs_f32() * 20.0).floor() / 20.0 };
        let mut kids = vec![vec![]; self.parts.len()];
        self.parts.iter().enumerate().for_each(|(i, p)| if let Some(u) = p.inside { kids[u].push(i) });
        let held = self.canvas.holds().filter(|i| self.parts[*i].is("drag"));
        if !self.parts.is_empty() {
            self.part(0, 1.0, held, &kids, &mut out, now);
        }
        if let Some(i) = held {
            self.part(i, 1.0, None, &kids, &mut out, now);
        }
        if !self.wrong.is_empty() {
            self.oops(&mut out);
        }
        out.items
    }

    fn part(&self, i: usize, alpha: f32, not: Option<usize>, kids: &[Vec<usize>], out: &mut Out, now: Instant) {
        let (p, z) = (&self.parts[i], out.z);
        let Some(s) = self.shown.get(&p.id).filter(|_| not != Some(i)) else { return };
        let at = self.place(&self.parts, i, now);
        let (x, y) = self.canvas.camera.screen(at.0, at.1, now);
        let (w, h, lift) = (s.w.at(now) * z, s.h.at(now) * z, s.lift.at(now));
        let state = p.str("state");
        let alpha = alpha * s.here.at(now) * if p.is("quiet") { 0.5 } else { 1.0 };
        match p.kind {
            "text" => {
                let size = p.num("size", 24.0) * z;
                let f = if p.is("bold") { &self.fonts.bold } else { &self.fonts.plain };
                if size > 7.0 {
                    out.fill(f.text(&f.fit(p.str("text"), size, w + 1.0), x, y + size * 0.98, size), hue(p.str("color"), Hue::Of(INK)), alpha);
                }
            }
            "bar" => {
                out.fill(card(x, y, w, h, h), Hue::Of(0x2a1a48), alpha);
                let v = p.num("value", 0.0).clamp(0.0, 1.0);
                if v > 0.0 {
                    out.fill(card(x, y, (w * v).max(h), h, h), hue(p.str("color"), Hue::Neon), alpha);
                }
            }
            "sign" => sign(out, state, x + w / 2.0, y + h / 2.0, w / 2.0, alpha),
            "path" => {
                let k = (w / p.num("box", 48.0)).min(100.0);
                let path = path(p.str("d")).ok().and_then(|d| d.transform(Transform::from_row(k, 0.0, 0.0, k, x, y)));
                let c = hue(p.str("color"), Hue::Neon);
                if p.is("fill") { out.fill(path, c, alpha) } else { out.neon(path, c, alpha, p.num("line", 3.0) * z, 0.5) }
            }
            "link" => {
                let end = |id: &str| self.parts.iter().position(|q| q.id == id).map(|n| (self.place(&self.parts, n, now), n));
                let (Some((a, an)), Some((b, bn))) = (end(p.str("from")), end(p.str("to"))) else { return };
                let (pa, pb) = (&self.parts[an], &self.parts[bn]);
                let from = self.canvas.camera.screen(a.0 + pa.w, a.1 + pa.h / 2.0, now);
                let to = self.canvas.camera.screen(b.0, b.1 + pb.h / 2.0, now);
                let path = link(from, to, 40.0 * z);
                out.neon(path.clone(), state_hue(state), alpha * if state == "idle" || state.is_empty() { 0.6 } else { 0.9 }, 2.4 * z, 0.4);
                if p.is("live") {
                    let far = 120.0 * z;
                    let s = Stroke { dash: StrokeDash::new(vec![1.0, far], -(out.t * 45.0 * z) % (far + 1.0)), ..round((6.0 * z).max(3.0)) };
                    out.glow(path.clone(), Hue::Neon, 0.9, Stroke { width: 12.0, ..s.clone() });
                    out.line(path, Hue::Of(INK), 0.9 * alpha, s);
                }
            }
            _ => {
                let target = self.target == Some(i);
                if p.is("card") || !state.is_empty() || p.is("live") || target {
                    let r = (20.0 * z).min(h * 0.25);
                    let edge = card(x, y, w, h, r);
                    let (c, bright) = (state_hue(state), if matches!(state, "" | "idle" | "unknown") && lift == 0.0 && !target { 0.5 } else { 1.0 });
                    out.glow(edge.clone(), c, alpha * bright * 0.7, round(5.0 + 8.0 * lift));
                    out.fill(edge.clone(), Hue::Down(0x211339, 0x130a22, y, y + h), alpha);
                    out.line(edge.clone(), c, alpha * bright, round(2.0));
                    if p.is("live") {
                        let around = 2.0 * (w + h) - 8.0 * r + TAU * r;
                        let at = (out.t * 0.09 + i as f32 * 0.13).fract() * around;
                        for (long, hue, width, light) in [(0.16, Hue::Neon, 3.0, 9.0), (0.05, Hue::Of(PINK), 3.5, 9.0), (0.012, Hue::Of(0xffffff), 4.5, 12.0)] {
                            let long = long * around;
                            let s = Stroke { dash: StrokeDash::new(vec![long, around - long], long - at), ..round(width) };
                            out.glow(edge.clone(), hue, 0.9 * alpha, Stroke { width: light, ..s.clone() });
                            out.line(edge.clone(), hue, alpha, s);
                        }
                    }
                }
                let (links, rest): (Vec<usize>, Vec<usize>) = kids[i].iter().partition(|k| self.parts[**k].kind == "link");
                links.into_iter().chain(rest).for_each(|k| self.part(k, alpha, not, kids, out, now));
            }
        }
    }

    /// What is wrong, over the last good scene.
    fn oops(&self, out: &mut Out) {
        let (size, wide) = (24.0, self.size.0 - 80.0);
        let mut lines = vec![String::new()];
        for word in self.wrong.split_whitespace() {
            let last = lines.last_mut().unwrap();
            if !last.is_empty() && self.fonts.plain.width(&format!("{last} {word}"), size) > wide - 110.0 { lines.push(word.into()) } else { *last = format!("{last} {word}") }
        }
        lines.truncate(8);
        let edge = card(40.0, 40.0, wide, 40.0 + lines.len() as f32 * 34.0, 18.0);
        out.fill(edge.clone(), Hue::Of(0x10081e), 0.95);
        out.line(edge, Hue::Of(RED), 1.0, round(2.0));
        sign(out, "error", 74.0, 72.0, 13.0, 1.0);
        for (n, l) in lines.iter().enumerate() {
            out.fill(self.fonts.plain.text(l.trim(), 104.0, 80.0 + n as f32 * 34.0, size), Hue::Of(INK), 1.0);
        }
    }
}

struct Out {
    items: Vec<Item>,
    z: f32,
    t: f32,
}

impl Out {
    fn add(&mut self, path: Option<Path>, hue: Hue, alpha: f32, how: How) {
        self.items.extend(path.filter(|_| alpha > 0.0).map(|path| Item { path, hue, alpha, how }));
    }
    fn fill(&mut self, p: Option<Path>, h: Hue, a: f32) {
        self.add(p, h, a, How::Fill)
    }
    fn line(&mut self, p: Option<Path>, h: Hue, a: f32, s: Stroke) {
        self.add(p, h, a, How::Line(s))
    }
    fn glow(&mut self, p: Option<Path>, h: Hue, a: f32, s: Stroke) {
        self.add(p, h, a, How::Glow(s))
    }
    fn neon(&mut self, p: Option<Path>, h: Hue, a: f32, width: f32, glow: f32) {
        self.glow(p.clone(), h, a * glow, round(width + 3.0));
        self.line(p, h, a, round(width.max(1.5)));
    }
}

fn hue(name: &str, or: Hue) -> Hue {
    match name {
        "neon" => Hue::Neon,
        "ink" => Hue::Of(INK),
        "dim" => Hue::Of(DIM),
        "purple" => Hue::Of(PURPLE),
        "blue" => Hue::Of(BLUE),
        "pink" => Hue::Of(PINK),
        "amber" => Hue::Of(AMBER),
        "green" => Hue::Of(GREEN),
        "red" => Hue::Of(RED),
        _ => or,
    }
}

fn state_hue(state: &str) -> Hue {
    hue(match state { "blocked" => "amber", "done" => "green", "error" => "red", _ => "neon" }, Hue::Neon)
}

/// The path of an SVG file, with places counted from the corner: M L H V C Q Z.
pub fn path(text: &str) -> Result<Path, String> {
    let mut spaced = String::new();
    text.chars().for_each(|c| if c.is_alphabetic() && c != 'e' { spaced.extend([' ', c, ' ']) } else { spaced.push(if c == ',' { ' ' } else { c }) });
    let mut words = spaced.split_whitespace().peekable();
    let (mut p, mut verb, mut at) = (PathBuilder::new(), "", (0.0, 0.0));
    while let Some(w) = words.peek().copied() {
        if w.parse::<f32>().is_err() {
            verb = words.next().unwrap();
            if verb == "Z" { p.close(); continue }
        }
        let mut n = || words.next().and_then(|w| w.parse::<f32>().ok()).filter(|n| n.abs() <= LARGEST).ok_or(format!("\"d\" has too few numbers after {verb}, or one over {LARGEST}"));
        match verb {
            "M" => { at = (n()?, n()?); p.move_to(at.0, at.1) }
            "L" => { at = (n()?, n()?); p.line_to(at.0, at.1) }
            "H" => { at.0 = n()?; p.line_to(at.0, at.1) }
            "V" => { at.1 = n()?; p.line_to(at.0, at.1) }
            "Q" => { let c = (n()?, n()?); at = (n()?, n()?); p.quad_to(c.0, c.1, at.0, at.1) }
            "C" => { let c = (n()?, n()?, n()?, n()?); at = (n()?, n()?); p.cubic_to(c.0, c.1, c.2, c.3, at.0, at.1) }
            _ => return Err(format!("\"d\" can have M L H V C Q Z in capitals, and not \"{verb}\"")),
        }
    }
    p.finish().ok_or("\"d\" draws nothing".into())
}

/// Each state has a shape of its own, so that the colour is not the only sign.
fn sign(out: &mut Out, state: &str, x: f32, y: f32, r: f32, a: f32) {
    let line = |points: &[(f32, f32)]| {
        let mut b = PathBuilder::new();
        points.iter().enumerate().for_each(|(i, p)| if i == 0 { b.move_to(x + p.0 * r, y + p.1 * r) } else { b.line_to(x + p.0 * r, y + p.1 * r) });
        b.finish()
    };
    let (w, dark) = (r * 0.26, Hue::Of(0x160c28));
    match state {
        "working" => {
            out.line(dot(x, y, r * 0.85), Hue::Of(0x3a2a5c), a, round(w));
            let long = TAU * r * 0.85;
            out.line(dot(x, y, r * 0.85), Hue::Neon, a, Stroke { dash: StrokeDash::new(vec![long * 0.3, long * 0.7], -out.t * long * 0.35), ..round(w) });
        }
        "blocked" => {
            out.fill(dot(x, y, r), Hue::Of(AMBER), a);
            out.line(line(&[(0.0, -0.5), (0.0, 0.08)]), dark, a, round(w));
            out.fill(dot(x, y + r * 0.5, w * 0.6), dark, a);
        }
        "done" => {
            out.fill(dot(x, y, r), Hue::Of(GREEN), a);
            out.line(line(&[(-0.42, 0.04), (-0.1, 0.36), (0.45, -0.32)]), dark, a, round(w));
        }
        "error" => {
            out.fill(dot(x, y, r), Hue::Of(RED), a);
            out.line(line(&[(-0.35, -0.35), (0.35, 0.35)]), dark, a, round(w));
            out.line(line(&[(0.35, -0.35), (-0.35, 0.35)]), dark, a, round(w));
        }
        "unknown" => [-0.55, 0.0, 0.55].iter().for_each(|d| out.fill(dot(x + d * r, y, w * 0.55), Hue::Of(DIM), a)),
        _ => out.line(dot(x, y, r * 0.7), Hue::Of(DIM), a * 0.8, round(w * 0.8)),
    }
}
