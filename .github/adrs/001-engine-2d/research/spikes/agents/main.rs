//! Spike 5. The running agents as a map: who opened whom, what each does, and who waits for the owner. Fed by "ph ls --json", which only reads.
//! Click a card or a row of the list for its details, drag cards and the ground, the wheel zooms, n goes to who waits, f fits all, l lays out anew,
//! w makes the wheel pan, q ends. "agents fake" shows made-up ones, "agents shot JSON FILE" writes one picture as raw pixels.
#[path = "../shared/canvas.rs"]
mod canvas;
#[path = "../shared/ink.rs"]
mod ink;
#[path = "../shared/pane.rs"]
mod pane;
use canvas::*;
use ink::*;
use pane::*;
use serde_json::Value;
use std::f32::consts::TAU;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};
use tiny_skia::{PathBuilder, StrokeDash};

const SIZE: (f32, f32) = (340.0, 116.0);
const PITCH: f32 = 172.0;
/// Pictures a second for what always moves, as ph has it.
const ALWAYS: Duration = Duration::from_millis(50);
/// After so long with nothing new and no hand on it, the map stands still.
const REST: Duration = Duration::from_secs(120);

struct Agent {
    id: String,
    parent: String,
    program: String,
    state: String,
    name: String,
    message: String,
    kind: String,
    folder: String,
    tab: u64,
    x: Glide,
    y: Glide,
    lift: Glide,
    /// 0 when it has just come.
    here: Glide,
    /// Put somewhere by hand: a new layout leaves it there.
    moved: bool,
    since: Instant,
}

impl Agent {
    fn hue(&self) -> Hue {
        match self.state.as_str() {
            "blocked" => Hue::Of(AMBER),
            "done" => Hue::Of(GREEN),
            "error" => Hue::Of(RED),
            _ => Hue::Neon,
        }
    }
    fn waits(&self) -> bool {
        matches!(self.state.as_str(), "blocked" | "done" | "error")
    }
    fn says(&self) -> String {
        if self.message.is_empty() { self.state.clone() } else { self.message.clone() }
    }
}

/// What ph says now, or why it does not. Shells are only counted.
fn read(json: &str, agents: &mut Vec<Agent>, now: Instant) -> Result<(usize, bool), String> {
    let all: Vec<Value> = serde_json::from_str(json).map_err(|e| format!("ph ls --json is not what it was: {e}"))?;
    let text = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_string();
    let (mut shells, mut news) = (0, false);
    let mut ids = vec![];
    for v in &all {
        let state = text(v, "state");
        if state == "none" || state.is_empty() {
            shells += 1;
            continue;
        }
        let (id, folder) = (text(v, "pane"), text(v, "folder"));
        ids.push(id.clone());
        // A pane that nobody named is called after its folder.
        let plain = id.strip_prefix('p').is_some_and(|n| n.parse::<u32>().is_ok());
        let name = if plain { folder.rsplit('/').next().unwrap_or("").to_string() } else { id.clone() };
        let at = agents.iter().position(|a| a.id == id).unwrap_or_else(|| {
            news = true;
            let mut here = Glide::new(0.0);
            here.to(1.0, now);
            agents.push(Agent { id, parent: String::new(), program: String::new(), state: String::new(), name, message: String::new(), kind: String::new(), folder: String::new(), tab: 0, x: Glide::new(f32::NAN), y: Glide::new(0.0), lift: Glide::new(0.0), here, moved: false, since: now });
            agents.len() - 1
        });
        let a = &mut agents[at];
        if a.state != state {
            (a.state, a.since, news) = (state, now, true);
        }
        let message = text(v, "message");
        news |= a.message != message;
        (a.parent, a.program, a.message, a.kind, a.folder, a.tab) = (text(v, "parent"), text(v, "program"), message, text(v, "kind"), folder, v["tab"].as_u64().unwrap_or(0));
    }
    news |= agents.iter().any(|a| !ids.contains(&a.id));
    agents.retain(|a| ids.contains(&a.id));
    Ok((shells, news))
}

/// Who opened others stands left of them. More than six side by side become columns, half a card apart in height, so that the lines pass between.
fn layout(agents: &mut [Agent], now: Instant) {
    fn put(agents: &mut [Agent], i: usize, x: f32, y: f32, now: Instant) -> f32 {
        let kids: Vec<usize> = (0..agents.len()).filter(|k| *k != i && agents[*k].parent == agents[i].id).collect();
        let next = x + SIZE.0 + 210.0;
        let nested = kids.iter().any(|k| agents.iter().any(|a| a.parent == agents[*k].id));
        let mut high = PITCH;
        if nested || kids.len() <= 6 {
            let mut at = y;
            for k in kids {
                at += put(agents, k, next, at, now);
            }
            high = high.max(at - y);
        } else {
            let rows = kids.len().div_ceil(2).min(6);
            for (n, k) in kids.into_iter().enumerate() {
                let (c, r) = (n / rows, n % rows);
                put(agents, k, next + c as f32 * (SIZE.0 + 70.0), y + r as f32 * PITCH + if c % 2 == 1 { PITCH / 2.0 } else { 0.0 }, now);
            }
            high = high.max((rows as f32 + 0.5) * PITCH);
        }
        let a = &mut agents[i];
        let to = (x, y + (high - PITCH) / 2.0);
        if a.x.end().is_nan() {
            (a.x, a.y) = (Glide::new(to.0), Glide::new(to.1));
        } else if !a.moved {
            a.x.to(to.0, now);
            a.y.to(to.1, now);
        }
        high
    }
    let ids: Vec<String> = agents.iter().map(|a| a.id.clone()).collect();
    let mut roots: Vec<usize> = (0..agents.len()).filter(|i| !ids.contains(&agents[*i].parent)).collect();
    roots.sort_by_key(|i| !agents.iter().any(|a| a.parent == agents[*i].id));
    let mut y = 0.0;
    // Those that opened nobody and were opened by nobody stand in rows of four below.
    let (trees, alone): (Vec<usize>, Vec<usize>) = roots.into_iter().partition(|i| agents.iter().any(|a| a.parent == agents[*i].id));
    for i in trees {
        y += put(agents, i, 0.0, y, now) + 40.0;
    }
    for (n, i) in alone.into_iter().enumerate() {
        put(agents, i, (n % 4) as f32 * (SIZE.0 + 70.0), y + (n / 4) as f32 * PITCH, now);
    }
    // Two that say they opened each other are no tree, and still need a place.
    let lost = agents.iter_mut().filter(|a| a.x.end().is_nan()).enumerate();
    lost.for_each(|(n, a)| (a.x, a.y) = (Glide::new(n as f32 * (SIZE.0 + 70.0)), Glide::new(y + 2.0 * PITCH)));
}

/// The shape of the program: a diamond, a square in a square, two chevrons, or a prompt, as ph's own marks.
fn logo(ink: &mut Ink, program: &str, x: f32, y: f32, r: f32, alpha: f32) {
    let line = |points: &[(f32, f32)], close: bool| {
        let mut b = PathBuilder::new();
        points.iter().enumerate().for_each(|(i, p)| if i == 0 { b.move_to(x + p.0 * r, y + p.1 * r) } else { b.line_to(x + p.0 * r, y + p.1 * r) });
        if close {
            b.close();
        }
        b.finish()
    };
    let hue = Hue::Of(PURPLE);
    let w = r * 0.24;
    match program {
        "claude" => ink.stroke(line(&[(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)], true), hue, alpha, w),
        "codex" => {
            ink.stroke(card(x - r * 0.85, y - r * 0.85, r * 1.7, r * 1.7, r * 0.3), hue, alpha, w);
            ink.fill(card(x - r * 0.3, y - r * 0.3, r * 0.6, r * 0.6, r * 0.1), hue, alpha);
        }
        "copilot" => [-0.45, 0.35].iter().for_each(|d| ink.stroke(line(&[(d - 0.35, -0.7), (d + 0.35, 0.0), (d - 0.35, 0.7)], false), hue, alpha, w)),
        _ => ink.stroke(line(&[(-0.8, -0.6), (-0.1, 0.0), (-0.8, 0.6)], false), hue, alpha, w),
    }
}

/// Each state has a shape of its own, so that the colour is not the only sign.
fn sign(ink: &mut Ink, state: &str, x: f32, y: f32, r: f32, t: f32) {
    let line = |points: &[(f32, f32)]| {
        let mut b = PathBuilder::new();
        points.iter().enumerate().for_each(|(i, p)| if i == 0 { b.move_to(x + p.0 * r, y + p.1 * r) } else { b.line_to(x + p.0 * r, y + p.1 * r) });
        b.finish()
    };
    let (w, dark) = (r * 0.26, Hue::Of(0x160c28));
    match state {
        "working" => {
            ink.stroke(dot(x, y, r * 0.85), Hue::Of(0x3a2a5c), 1.0, w);
            let long = TAU * r * 0.85;
            let part = tiny_skia::Stroke { dash: StrokeDash::new(vec![long * 0.3, long * 0.7], -t * long * 0.35), ..round(w) };
            ink.stroke_as(dot(x, y, r * 0.85), Hue::Neon, 1.0, part);
        }
        "blocked" => {
            ink.fill(dot(x, y, r), Hue::Of(AMBER), 1.0);
            ink.stroke(line(&[(0.0, -0.5), (0.0, 0.08)]), dark, 1.0, w);
            ink.fill(dot(x, y + r * 0.5, w * 0.6), dark, 1.0);
        }
        "done" => {
            ink.fill(dot(x, y, r), Hue::Of(GREEN), 1.0);
            ink.stroke(line(&[(-0.42, 0.04), (-0.1, 0.36), (0.45, -0.32)]), dark, 1.0, w);
        }
        "error" => {
            ink.fill(dot(x, y, r), Hue::Of(RED), 1.0);
            ink.stroke(line(&[(-0.35, -0.35), (0.35, 0.35)]), dark, 1.0, w);
            ink.stroke(line(&[(0.35, -0.35), (-0.35, 0.35)]), dark, 1.0, w);
        }
        "idle" => ink.stroke(dot(x, y, r * 0.7), Hue::Of(DIM), 0.8, w * 0.8),
        // It has not said how it is, and we do not guess.
        _ => [-0.55, 0.0, 0.55].iter().for_each(|d| ink.fill(dot(x + d * r, y, w * 0.55), Hue::Of(DIM), 0.9)),
    }
}

struct Look<'a> {
    bold: &'a Font,
    plain: &'a Font,
    /// Seconds, for what always moves.
    t: f32,
    now: Instant,
    /// The one whose details are open.
    open: Option<&'a str>,
}

fn draw(ink: &mut Ink, l: &Look, c: &Canvas, agents: &[Agent]) {
    let now = l.now;
    let z = c.camera.zoom(now);
    let (ox, oy) = c.camera.off(now);
    ink.drift = l.t * 0.012;
    ink.dots = Some((ox, oy, 48.0 * z * if z < 0.45 { 2.0 } else { 1.0 }, 0.35 * ((z - 0.15) * 2.0).clamp(0.0, 1.0)));
    let place = |a: &Agent| c.camera.screen(a.x.at(now), a.y.at(now), now);
    let (w, h) = (SIZE.0 * z, SIZE.1 * z);
    for a in agents {
        let Some(from) = agents.iter().find(|p| p.id == a.parent) else { continue };
        let (p, q) = (place(from), place(a));
        // The curve is over before the first column, and passes the cards there straight.
        let first = p.0 + w + 210.0 * z;
        let end = if a.moved || from.moved { q.0 } else { q.0.min(first) };
        let mut path = link((p.0 + w, p.1 + h / 2.0), (end, q.1 + h / 2.0), 50.0 * z);
        if end < q.0 {
            let mut b = PathBuilder::new();
            path.iter().for_each(|p| b.push_path(p));
            b.move_to(end, q.1 + h / 2.0);
            b.line_to(q.0, q.1 + h / 2.0);
            path = b.finish();
        }
        let here = a.here.at(now);
        let (hue, lit) = if a.waits() { (a.hue(), 0.8) } else { (Hue::Neon, if a.state == "working" { 0.75 } else { 0.3 }) };
        let lit = (lit + a.lift.at(now) * 0.3).min(1.0) * here;
        ink.glow(&path, hue, lit * 0.45, 5.0);
        ink.stroke(path.clone(), hue, lit, (2.4 * z).clamp(1.5, 4.0));
        if a.state == "working" {
            // Small lights run from who opened it to who works.
            let far = 120.0 * z;
            let s = tiny_skia::Stroke { dash: StrokeDash::new(vec![1.0, far], -(l.t * 45.0 * z) % (far + 1.0)), ..round((6.0 * z).max(3.0)) };
            ink.glow_as(&path, Hue::Neon, 0.9, tiny_skia::Stroke { width: 12.0, ..s.clone() });
            ink.stroke_as(path, Hue::Of(INK), 0.9, s);
        }
    }
    let mut order: Vec<&Agent> = agents.iter().collect();
    order.sort_by(|a, b| a.lift.end().total_cmp(&b.lift.end()));
    for a in order {
        let (x, y) = place(a);
        let (lit, here) = (a.lift.at(now), a.here.at(now));
        let k = (1.0 + 0.04 * lit) * (0.9 + 0.1 * here);
        let (x, y, w, h) = (x - w * (k - 1.0) / 2.0, y - h * (k - 1.0) / 2.0, w * k, h * k);
        if x > ink.map.width() as f32 || y > ink.map.height() as f32 || x + w < 0.0 || y + h < 0.0 {
            continue;
        }
        let r = h * 0.2;
        let edge = card(x, y, w, h, r);
        let quiet = matches!(a.state.as_str(), "idle" | "unknown");
        let mut bright = if quiet { 0.4 } else { 0.85 };
        if a.state == "blocked" {
            // It breathes for six seconds, then the light stays.
            let s = now.saturating_duration_since(a.since).as_secs_f32();
            bright = if s < 6.0 { 0.65 + 0.35 * (s * TAU / 1.5).cos() } else { 1.0 };
        }
        if l.open == Some(a.id.as_str()) {
            bright = 1.0;
        }
        let bright = (bright + lit * 0.3).min(1.0) * here;
        ink.glow(&edge, a.hue(), bright * if quiet { 0.4 } else { 0.8 }, 6.0 + 8.0 * lit);
        ink.fill(edge.clone(), Hue::Down(0x211339, 0x130a22, y, y + h), here);
        ink.stroke(edge.clone(), a.hue(), bright, 2.0);
        if a.state == "working" {
            let around = 2.0 * (w + h) - 8.0 * r + TAU * r;
            let at = (l.t * 0.09 + a.tab as f32 * 0.13).fract() * around;
            for (long, hue, width, light) in [(0.16, Hue::Neon, 3.0, 9.0), (0.05, Hue::Of(PINK), 3.5, 9.0), (0.012, Hue::Of(0xffffff), 4.5, 12.0)] {
                let long = long * around;
                let s = tiny_skia::Stroke { dash: StrokeDash::new(vec![long, around - long], long - at), ..round(width) };
                ink.glow_as(&edge, hue, 0.9 * here, tiny_skia::Stroke { width: light, ..s.clone() });
                ink.stroke_as(edge.clone(), hue, here, s);
            }
        }
        let text = if quiet { 0.7 } else { 1.0 } * here;
        sign(ink, &a.state, x + w - h * 0.27, y + h * 0.29, h * 0.115, l.t);
        logo(ink, &a.program, x + h * 0.29, y + h * 0.36, h * 0.12, text);
        if h > 30.0 {
            let room = w - h * 1.1;
            let size = h * 0.235;
            ink.fill(l.bold.text(&l.bold.fit(&a.name, size, room), x + h * 0.55, y + h * 0.44, size), Hue::Of(INK), text);
        }
        if h > 56.0 {
            let size = h * 0.165;
            let hue = if a.waits() { a.hue() } else { Hue::Of(DIM) };
            ink.fill(l.plain.text(&l.plain.fit(&a.says(), size, w - h * 0.5), x + h * 0.24, y + h * 0.77, size), hue, text);
        }
    }
    let list = waiting(agents);
    let wide = ink.map.width() as f32;
    if !list.is_empty() {
        let high = 74.0 + list.len() as f32 * ROW;
        glass(ink, wide - LIST - 28.0, 28.0, LIST, high);
        ink.fill(l.bold.text(&format!("{} waiting for you", agents.iter().filter(|a| a.waits()).count()), wide - LIST - 2.0, 70.0, 24.0), Hue::Of(INK), 1.0);
        for (n, i) in list.iter().enumerate() {
            let (a, y) = (&agents[*i], 90.0 + n as f32 * ROW);
            sign(ink, &a.state, wide - LIST + 12.0, y + ROW * 0.45, 13.0, l.t);
            ink.fill(l.bold.text(&l.bold.fit(&a.name, 23.0, LIST - 90.0), wide - LIST + 42.0, y + ROW * 0.4, 23.0), Hue::Of(INK), 1.0);
            ink.fill(l.plain.text(&l.plain.fit(&a.says(), 19.0, LIST - 90.0), wide - LIST + 42.0, y + ROW * 0.78, 19.0), Hue::Of(DIM), 1.0);
        }
    }
    if let Some(a) = l.open.and_then(|id| agents.iter().find(|a| a.id == id)) {
        // Below the list, where no card is hidden.
        let (w, h) = (LIST, 300.0);
        let (x, y) = (wide - LIST - 28.0, if list.is_empty() { 28.0 } else { 74.0 + list.len() as f32 * ROW + 52.0 });
        glass(ink, x, y, w, h);
        logo(ink, &a.program, x + 42.0, y + 44.0, 14.0, 1.0);
        sign(ink, &a.state, x + w - 42.0, y + 44.0, 14.0, l.t);
        ink.fill(l.bold.text(&l.bold.fit(&a.name, 28.0, w - 150.0), x + 72.0, y + 54.0, 28.0), Hue::Of(INK), 1.0);
        let opened = agents.iter().filter(|k| k.parent == a.id).count();
        let state = if a.kind.is_empty() { a.state.clone() } else { format!("{}, a {}", a.state, a.kind) };
        let by = if a.parent.is_empty() { "nobody".into() } else { a.parent.clone() };
        for (n, (k, v)) in [("state", state), ("says", a.message.clone()), ("folder", a.folder.replacen(&std::env::var("HOME").unwrap_or("-".into()), "~", 1)), ("pane", format!("{} in tab {}", a.id, a.tab)), ("from", by), ("opened", opened.to_string())].into_iter().enumerate() {
            let y = y + 98.0 + n as f32 * 34.0;
            ink.fill(l.plain.text(k, x + 28.0, y, 20.0), Hue::Of(DIM), 1.0);
            let v = if v.is_empty() { "nothing".into() } else { v };
            ink.fill(l.plain.text(&l.plain.fit(&v, 20.0, w - 140.0), x + 112.0, y, 20.0), Hue::Of(INK), 1.0);
        }
    }
    ink.finish();
}

const LIST: f32 = 460.0;
const ROW: f32 = 64.0;

/// A panel over the map.
fn glass(ink: &mut Ink, x: f32, y: f32, w: f32, h: f32) {
    let edge = card(x, y, w, h, 22.0);
    ink.fill(edge.clone(), Hue::Of(0x10081e), 0.92);
    ink.stroke(edge, Hue::Neon, 0.6, 2.0);
}

/// Who needs him most is first, and among those who has waited longest.
fn waiting(agents: &[Agent]) -> Vec<usize> {
    let mut v: Vec<usize> = (0..agents.len()).filter(|i| agents[*i].waits()).collect();
    v.sort_by_key(|i| (["blocked", "error", "done"].iter().position(|s| *s == agents[*i].state), agents[*i].since));
    v.truncate(8);
    v
}

fn fit(c: &mut Canvas, agents: &[Agent], size: (u32, u32), now: Instant) {
    if agents.is_empty() {
        return;
    }
    let edge = |f: fn(f32, f32) -> f32, of: fn(&Agent) -> f32| agents.iter().map(of).reduce(f).unwrap();
    let (x, y): (fn(&Agent) -> f32, fn(&Agent) -> f32) = (|a| a.x.end(), |a| a.y.end());
    let b = (edge(f32::min, x) - 70.0, edge(f32::min, y) - 70.0, edge(f32::max, x) + SIZE.0 + 70.0, edge(f32::max, y) + SIZE.1 + 70.0);
    // The list and the details have their own room at the right, unless the window is small.
    let list = if size.0 < 1400 { 0.0 } else { LIST + 28.0 };
    c.camera.fit(b, (size.0 as f32 - list, size.1 as f32), 1.4, now);
}

/// Asks ph once a second, beside the pictures.
fn listen(fake: bool) -> Receiver<Result<String, String>> {
    let (send, receive) = channel();
    std::thread::spawn(move || {
        let ph = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/bin/ph");
        loop {
            let said = if fake {
                Ok(include_str!("fake.json").to_string())
            } else {
                match std::process::Command::new(&ph).args(["ls", "--json"]).output() {
                    Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout).into_owned()),
                    Ok(o) => Err(String::from_utf8_lossy(&o.stderr).trim().to_string()),
                    Err(e) => Err(format!("ph does not start: {e}")),
                }
            };
            if send.send(said).is_err() {
                return;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
    receive
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (bold, plain) = (Font::new(650.0), Font::new(450.0));
    let mut agents: Vec<Agent> = vec![];
    let mut c = Canvas::new();
    let began = Instant::now();
    if args.first().is_some_and(|a| a == "shot") {
        let json = std::fs::read_to_string(&args[1]).unwrap();
        read(&json, &mut agents, began).unwrap();
        layout(&mut agents, began);
        fit(&mut c, &agents, (2352, 1518), began);
        let mut ink = Ink::new(2352, 1518);
        let open = agents.get(1).map(|a| a.id.clone());
        draw(&mut ink, &Look { bold: &bold, plain: &plain, t: 7.3, now: began + Duration::from_secs(7), open: open.as_deref() }, &c, &agents);
        return std::fs::write(&args[2], ink.map.data()).unwrap();
    }
    let ph = listen(args.first().is_some_and(|a| a == "fake"));
    let mut p = Pane::open();
    let (mut open, mut wrong, mut shells, mut said): (Option<String>, String, usize, String) = (None, String::new(), 0, String::new());
    let mut spent = 0.0f32;
    let (mut touched, mut answered) = (Instant::now(), Instant::now());
    loop {
        let size = p.pixels();
        let (w, h) = size;
        let (cols, rows) = (p.cols, p.rows - 1);
        let mut ink = Ink::new(w, h);
        let mut fresh = true;
        fit(&mut c, &agents, size, Instant::now());
        'draw: loop {
            while let Ok(r) = ph.try_recv() {
                let now = Instant::now();
                let before = agents.len();
                let held = c.holds().map(|i| agents[i].id.clone());
                answered = now;
                match r.and_then(|j| read(&j, &mut agents, now)) {
                    Ok((n, news)) => {
                        (shells, wrong) = (n, String::new());
                        if news {
                            touched = now;
                        }
                        if agents.len() != before && c.holds().is_none() {
                            layout(&mut agents, now);
                            fit(&mut c, &agents, size, now);
                        }
                    }
                    Err(e) => wrong = e,
                }
                // Another may have its place in the list by now.
                if let Some(id) = held {
                    c.renumber(agents.iter().position(|a| a.id == id));
                }
            }
            let now = Instant::now();
            draw(&mut ink, &Look { bold: &bold, plain: &plain, t: began.elapsed().as_secs_f32(), now, open: open.as_deref() }, &c, &agents);
            spent += (now.elapsed().as_secs_f32() * 1e3 - spent) * 0.1;
            let mut out = p.picture(1, ink.map.data(), w, h, cols, rows);
            if fresh {
                out = format!("\x1b[2J{out}{}", Pane::places(1, 0, 0, cols, rows));
                fresh = false;
            }
            let silent = now.saturating_duration_since(answered).as_secs();
            if silent >= 5 {
                wrong = format!("ph has not answered for {silent} s, this is how it was then");
            }
            let count = if wrong.is_empty() { format!("{} agents, {shells} other panes", agents.len()) } else { wrong.clone() };
            out += &p.line(&format!("{said} {count}   click for details, drag, wheel {}, n who waits, f fit, l lay out, q ends   draw {spent:.1} ms", if c.wheel_pans { "pans" } else { "zooms" }));
            p.frame(&out);
            let glides = c.camera.moves(now) || agents.iter().any(|a| [a.x, a.y, a.lift, a.here].iter().any(|g| g.moves(now)));
            let lively = agents.iter().any(|a| a.state == "working" || (a.state == "blocked" && now.saturating_duration_since(a.since).as_secs() < 6));
            let beat = now + if glides { Duration::from_millis(16) } else if lively && now.saturating_duration_since(touched) < REST { ALWAYS } else { Duration::from_secs(1) };
            let mut heard = false;
            loop {
                let until = if heard { now + Duration::from_millis(9) } else { beat };
                let Some((e, at)) = p.next(until.saturating_duration_since(Instant::now())) else { break };
                (heard, touched) = (true, at);
                if let Event::Move(0, x, y) = e {
                    said = format!("@{x},{y}@");
                }
                // These move the view themselves, so the hand lets go first.
                if matches!(e, Event::Key('f' | 'l' | 'n')) {
                    c.renumber(None);
                    agents.iter_mut().for_each(|a| a.lift.to(0.0, at));
                }
                match e {
                    Event::Key('q' | '\x03') | Event::Gone => return,
                    Event::Resize => break 'draw,
                    Event::Key('w') => c.wheel_pans ^= true,
                    Event::Key('f') => fit(&mut c, &agents, size, at),
                    Event::Key('l') => {
                        agents.iter_mut().for_each(|a| a.moved = false);
                        layout(&mut agents, at);
                        fit(&mut c, &agents, size, at);
                    }
                    Event::Key('n') => {
                        // The next one after the one that is open.
                        let list = waiting(&agents);
                        let n = list.iter().position(|i| Some(&agents[*i].id) == open.as_ref()).map_or(0, |n| n + 1);
                        if let Some(i) = list.get(n % list.len().max(1)) {
                            show(&mut c, &agents[*i], size, at);
                            open = Some(agents[*i].id.clone());
                        }
                    }
                    Event::Key('\x1b') if c.holds().is_none() => open = None,
                    Event::Press(0, x, y) => {
                        let list = waiting(&agents);
                        let n = ((y - 90.0) / ROW).floor();
                        if x > w as f32 - LIST - 28.0 && n >= 0.0 && (n as usize) < list.len() {
                            show(&mut c, &agents[list[n as usize]], size, at);
                            open = Some(agents[list[n as usize]].id.clone());
                            continue;
                        }
                    }
                    _ => {}
                }
                let hit = |x: f32, y: f32| (0..agents.len()).rev().find(|i| (0.0..SIZE.0).contains(&(x - agents[*i].x.at(at))) && (0.0..SIZE.1).contains(&(y - agents[*i].y.at(at))));
                let before = c.holds();
                let did = c.event(&e, at, hit, |i| (agents[i].x.at(at), agents[i].y.at(at)));
                if let (Some(b), true) = (before, before != c.holds()) {
                    agents[b].lift.to(0.0, at);
                }
                match did {
                    Did::Grab(i) => agents[i].lift.to(1.0, at),
                    Did::Drag(i, x, y) => {
                        agents[i].moved = true;
                        agents[i].x.set(x);
                        agents[i].y.set(y);
                    }
                    Did::Drop(i, dx, dy) => {
                        let to = (agents[i].x.at(at) + dx, agents[i].y.at(at) + dy);
                        agents[i].x.to(to.0, at);
                        agents[i].y.to(to.1, at);
                    }
                    Did::Cancel(i) => {
                        let (x, y) = c.was.unwrap_or_default();
                        agents[i].x.to(x, at);
                        agents[i].y.to(y, at);
                    }
                    Did::Click(what) => open = what.map(|i| agents[i].id.clone()),
                    Did::Nothing => {}
                }
            }
        }
    }
}

/// The view flies to one of them. It is only the view of this map, never that of ph.
fn show(c: &mut Canvas, a: &Agent, size: (u32, u32), now: Instant) {
    let (x, y) = (a.x.end() + SIZE.0 / 2.0, a.y.end() + SIZE.1 / 2.0);
    c.camera.fit((x - 700.0, y - 450.0, x + 700.0, y + 450.0), (size.0 as f32, size.1 as f32), 1.4, now);
}
