//! Spike 4. Does it feel right? Drag a box and its lines follow, drag the ground to pan, the wheel zooms at the pointer, all settles in 200 ms.
//! w makes the wheel pan (then ctrl and wheel zooms), g snaps boxes to the points, f fits all, Escape puts back what you hold, q ends.
//! "feel shot FILE" writes one picture as raw pixels.
#[path = "../shared/canvas.rs"]
mod canvas;
#[path = "../shared/ink.rs"]
mod ink;
#[path = "../shared/pane.rs"]
mod pane;
use canvas::*;
use ink::*;
use pane::*;
use std::time::{Duration, Instant};

const SIZE: (f32, f32) = (300.0, 104.0);
const GRID: f32 = 48.0;
const LINKS: [(usize, usize); 9] = [(0, 1), (0, 2), (1, 3), (1, 4), (2, 4), (2, 5), (3, 6), (4, 6), (5, 7)];
const NAMES: [(&str, &str); 8] = [("plan", "what to build"), ("draw", "paths and glow"), ("input", "mouse and keys"), ("shapes", "cards and lines"), ("canvas", "pan and zoom"), ("drag", "hold and let go"), ("map", "all together"), ("feel", "is it right?")];

struct Thing {
    x: Glide,
    y: Glide,
    /// 1 while it is held: a little larger, and brighter.
    lift: Glide,
}

fn draw(ink: &mut Ink, f: &Font, c: &Canvas, things: &[Thing], order: &[usize], now: Instant) {
    let z = c.camera.zoom(now);
    let (ox, oy) = c.camera.off(now);
    let step = if z < 0.45 { GRID * 2.0 } else { GRID };
    ink.dots = Some((ox, oy, step * z, 0.35 * ((z - 0.15) * 2.0).clamp(0.0, 1.0)));
    let place = |i: usize| c.camera.screen(things[i].x.at(now), things[i].y.at(now), now);
    let (w, h) = (SIZE.0 * z, SIZE.1 * z);
    for (a, b) in LINKS {
        let (p, q) = (place(a), place(b));
        let path = link((p.0 + w, p.1 + h / 2.0), (q.0, q.1 + h / 2.0), 70.0 * z);
        let lit = things[a].lift.at(now).max(things[b].lift.at(now));
        ink.glow(&path, Hue::Neon, 0.35 + 0.5 * lit, 5.0);
        ink.stroke(path, Hue::Neon, 0.7 + 0.3 * lit, (2.5 * z).clamp(1.5, 4.0));
    }
    for &i in order {
        let (x, y) = place(i);
        let lit = things[i].lift.at(now);
        let k = 1.0 + 0.04 * lit;
        let (x, y, w, h) = (x - w * (k - 1.0) / 2.0, y - h * (k - 1.0) / 2.0, w * k, h * k);
        if x > ink.map.width() as f32 || y > ink.map.height() as f32 || x + w < 0.0 || y + h < 0.0 {
            continue;
        }
        let edge = card(x, y, w, h, h * 0.2);
        ink.glow(&edge, Hue::Neon, 0.4 + 0.6 * lit, 6.0 + 8.0 * lit);
        ink.fill(edge.clone(), Hue::Down(0x211339, 0x130a22, y, y + h), 1.0);
        ink.stroke(edge, Hue::Neon, 0.75 + 0.25 * lit, 2.0);
        if h > 34.0 {
            ink.fill(f.text(NAMES[i].0, x + h * 0.28, y + h * 0.46, h * 0.28), Hue::Of(INK), 1.0);
        }
        if h > 56.0 {
            ink.fill(f.text(NAMES[i].1, x + h * 0.28, y + h * 0.74, h * 0.19), Hue::Of(DIM), 1.0);
        }
    }
    ink.finish();
}

fn all(things: &[Thing]) -> (f32, f32, f32, f32) {
    let edge = |f: fn(f32, f32) -> f32, of: fn(&Thing) -> f32| things.iter().map(of).reduce(f).unwrap();
    let (x, y): (fn(&Thing) -> f32, fn(&Thing) -> f32) = (|t| t.x.end(), |t| t.y.end());
    (edge(f32::min, x) - 100.0, edge(f32::min, y) - 100.0, edge(f32::max, x) + SIZE.0 + 100.0, edge(f32::max, y) + SIZE.1 + 100.0)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let font = Font::new(600.0);
    let start: [(f32, f32); 8] = [(0.0, 384.0), (480.0, 144.0), (480.0, 624.0), (960.0, 0.0), (960.0, 384.0), (960.0, 768.0), (1440.0, 192.0), (1440.0, 672.0)];
    let mut things: Vec<Thing> = start.iter().map(|(x, y)| Thing { x: Glide::new(*x), y: Glide::new(*y), lift: Glide::new(0.0) }).collect();
    let mut order: Vec<usize> = (0..8).collect();
    let mut c = Canvas::new();
    if args.first().is_some_and(|a| a == "shot") {
        let mut ink = Ink::new(2352, 1518);
        let now = Instant::now();
        things[4].lift.set(1.0);
        c.camera.fit(all(&things), (2352.0, 1518.0), 1.4, now);
        draw(&mut ink, &font, &c, &things, &order, now + Duration::from_secs(1));
        return std::fs::write(&args[1], ink.map.data()).unwrap();
    }
    let mut p = Pane::open();
    let (mut snap, mut first, mut said) = (false, true, String::new());
    let (mut spent, mut late) = (0.0f32, 0.0f32);
    loop {
        let (w, h) = p.pixels();
        let (cols, rows) = (p.cols, p.rows - 1);
        let mut ink = Ink::new(w, h);
        if first {
            c.camera.fit(all(&things), (w as f32, h as f32), 1.4, Instant::now());
        }
        first = false;
        let mut fresh = true;
        let mut heard: Option<Instant> = None;
        'draw: loop {
            let now = Instant::now();
            draw(&mut ink, &font, &c, &things, &order, now);
            spent += (now.elapsed().as_secs_f32() * 1e3 - spent) * 0.1;
            let mut out = p.picture(1, ink.map.data(), w, h, cols, rows);
            if fresh {
                out = format!("\x1b[2J{out}{}", Pane::places(1, 0, 0, cols, rows));
                fresh = false;
            }
            let wheel = if c.wheel_pans { "pans" } else { "zooms" };
            out += &p.line(&format!("{said} drag a box or the ground, w wheel {wheel}, g grid {}, f fit, Esc back, q ends   draw {spent:.1} ms, mouse to sent {late:.1} ms", if snap { "on" } else { "off" }));
            p.frame(&out);
            if let Some(at) = heard.take() {
                late += (at.elapsed().as_secs_f32() * 1e3 - late) * 0.1;
            }
            let still = |now| c.camera.moves(now) || things.iter().any(|t| t.x.moves(now) || t.y.moves(now) || t.lift.moves(now));
            // While something glides the next picture has its moment. What the mouse does is drawn at once, but no sooner than ph shows it.
            let glides = still(now);
            let beat = now + Duration::from_millis(if glides { 16 } else { 3_600_000 });
            loop {
                let wait = if heard.is_some() { (now + Duration::from_millis(9)).saturating_duration_since(Instant::now()) } else { beat.saturating_duration_since(Instant::now()) };
                let Some((e, at)) = p.next(wait) else { break };
                match e {
                    Event::Key('q' | '\x03') | Event::Gone => return,
                    Event::Resize => break 'draw,
                    Event::Key('w') => c.wheel_pans ^= true,
                    Event::Key('g') => snap ^= true,
                    Event::Key('f') => {
                        if let Some(i) = c.holds() {
                            things[i].lift.to(0.0, at);
                        }
                        c.renumber(None);
                        c.camera.fit(all(&things), (w as f32, h as f32), 1.4, at)
                    }
                    _ => {}
                }
                heard = heard.or(Some(at));
                if let Event::Move(0, x, y) = e {
                    said = format!("@{x},{y}@");
                }
                let hit = |x: f32, y: f32| order.iter().rev().copied().find(|i| (0.0..SIZE.0).contains(&(x - things[*i].x.at(at))) && (0.0..SIZE.1).contains(&(y - things[*i].y.at(at))));
                let before = c.holds();
                let did = c.event(&e, at, hit, |i| (things[i].x.at(at), things[i].y.at(at)));
                // A drag that ended outside of the pane: ph tells nobody, and the next press is the first we hear.
                if let (Some(b), true) = (before, before != c.holds()) {
                    things[b].lift.to(0.0, at);
                }
                match did {
                    Did::Grab(i) => {
                        things[i].lift.to(1.0, at);
                        order.retain(|o| *o != i);
                        order.push(i);
                        held_from(&mut things[i], at);
                    }
                    Did::Drag(i, x, y) => {
                        things[i].x.set(x);
                        things[i].y.set(y);
                    }
                    Did::Drop(i, dx, dy) => {
                        let to = (things[i].x.at(at) + dx, things[i].y.at(at) + dy);
                        let near = |v: f32| if snap { (v / GRID).round() * GRID } else { v };
                        things[i].x.to(near(to.0), at);
                        things[i].y.to(near(to.1), at);
                    }
                    Did::Cancel(i) => {
                        let (x, y) = c.was.unwrap_or_default();
                        things[i].x.to(x, at);
                        things[i].y.to(y, at);
                    }
                    _ => {}
                }
            }
        }
    }
}

/// A box that is caught while it glides stays where it is.
fn held_from(t: &mut Thing, now: Instant) {
    let (x, y) = (t.x.at(now), t.y.at(now));
    t.x.set(x);
    t.y.set(y);
}
