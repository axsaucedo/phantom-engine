//! What a live canvas costs. Twelve cards, four at work with lights that run round them and along their links. Keys: r rest, l lights 20 times a
//! second, 1 everything drawn again and sent whole, 2 only what changed, 3 what changed is drawn but all is sent, q ends. The mouse drags a card.
//! "cost check" compares the two ways over many frames, "cost time" says how long each step takes. "cost 2 14x6" starts with a way and a tile.
#[path = "../shared/cheap.rs"]
mod cheap;
#[path = "../shared/ink.rs"]
mod ink;
#[path = "../shared/pane.rs"]
mod pane;
use cheap::*;
use ink::*;
use pane::*;
use std::time::{Duration, Instant};
use tiny_skia::{Path, Stroke, StrokeDash};

const SIZE: (f32, f32) = (288.0, 99.0);
const CARDS: [(&str, &str, f32, f32); 12] = [
    ("planner", "splits the work", 0.06, 0.42),
    ("builder", "writes the engine", 0.27, 0.1),
    ("reviewer", "reads the diff", 0.27, 0.36),
    ("docs", "waits for the build", 0.27, 0.62),
    ("release", "idle", 0.27, 0.86),
    ("tests", "runs 214 checks", 0.5, 0.06),
    ("fuzz", "round 12 of 40", 0.5, 0.26),
    ("bench", "done in 4 minutes", 0.5, 0.48),
    ("notes", "idle", 0.5, 0.72),
    ("linux", "builds", 0.75, 0.16),
    ("macos", "builds", 0.75, 0.44),
    ("report", "waits for both", 0.75, 0.76),
];
const LINKS: [(usize, usize); 11] = [(0, 1), (0, 2), (0, 3), (0, 4), (1, 5), (2, 6), (2, 7), (3, 8), (6, 9), (7, 10), (8, 11)];
const WORK: [usize; 4] = [1, 6, 8, 10];

struct Scene {
    at: Vec<(f32, f32)>,
    /// The last is on top.
    order: Vec<usize>,
    held: Option<usize>,
    t: f32,
    bold: Font,
    plain: Font,
}

impl Scene {
    fn new((w, h): (u32, u32)) -> Scene {
        let at = CARDS.iter().map(|c| ((c.2 * w as f32).round(), (c.3 * h as f32).round())).collect();
        Scene { at, order: (0..12).collect(), held: None, t: 0.0, bold: Font::new(650.0), plain: Font::new(450.0) }
    }

    fn items(&self) -> Vec<Item> {
        let mut v: Vec<Item> = vec![];
        let mut put = |path: &Option<Path>, hue, alpha, how| v.extend(path.clone().map(|path| Item { path, hue, alpha, how }));
        let (w, h) = SIZE;
        for (a, b) in LINKS {
            let (p, q) = (self.at[a], self.at[b]);
            let path = link((p.0 + w, p.1 + h / 2.0), (q.0, q.1 + h / 2.0), 50.0);
            let works = WORK.contains(&b);
            put(&path, Hue::Neon, if works { 0.35 } else { 0.15 }, How::Glow(round(5.0)));
            put(&path, Hue::Neon, if works { 0.75 } else { 0.3 }, How::Line(round(2.4)));
            if works {
                let s = Stroke { dash: StrokeDash::new(vec![1.0, 120.0], -(self.t * 45.0) % 121.0), ..round(6.0) };
                put(&path, Hue::Neon, 0.9, How::Glow(Stroke { width: 12.0, ..s.clone() }));
                put(&path, Hue::Of(INK), 0.9, How::Line(s));
            }
        }
        for i in self.order.iter().copied() {
            let (x, y) = self.at[i];
            let edge = card(x, y, w, h, 20.0);
            let bright = if self.held == Some(i) { 1.0 } else { 0.7 };
            put(&edge, Hue::Neon, bright * 0.8, How::Glow(round(if self.held == Some(i) { 14.0 } else { 6.0 })));
            put(&edge, Hue::Down(0x211339, 0x130a22, y, y + h), 1.0, How::Fill);
            put(&edge, Hue::Neon, bright, How::Line(round(2.0)));
            if WORK.contains(&i) {
                let around = 2.0 * (w + h) - 160.0 + std::f32::consts::TAU * 20.0;
                let at = (self.t * 0.09 + i as f32 * 0.13).fract() * around;
                for (long, hue, width, light) in [(0.16, Hue::Neon, 3.0, 9.0), (0.05, Hue::Of(PINK), 3.5, 9.0), (0.012, Hue::Of(0xffffff), 4.5, 12.0)] {
                    let long = long * around;
                    let s = Stroke { dash: StrokeDash::new(vec![long, around - long], long - at), ..round(width) };
                    put(&edge, hue, 0.9, How::Glow(Stroke { width: light, ..s.clone() }));
                    put(&edge, hue, 1.0, How::Line(s));
                }
            }
            put(&self.bold.text(CARDS[i].0, x + 24.0, y + 44.0, 24.0), Hue::Of(INK), 1.0, How::Fill);
            put(&self.plain.text(CARDS[i].1, x + 24.0, y + 76.0, 17.0), Hue::Of(DIM), 1.0, How::Fill);
        }
        v
    }

    fn grab(&mut self, x: f32, y: f32) -> Option<(f32, f32)> {
        let hit = |i: &usize| (0.0..SIZE.0).contains(&(x - self.at[*i].0)) && (0.0..SIZE.1).contains(&(y - self.at[*i].1));
        self.held = self.order.iter().copied().rev().find(hit);
        let i = self.held?;
        self.order.retain(|o| *o != i);
        self.order.push(i);
        Some((x - self.at[i].0, y - self.at[i].1))
    }
}

/// The scene at step n of a made up session: lights always, a card dragged over others for some of it, things that come and go, and a rest.
fn step(s: &mut Scene, n: usize) -> Vec<Item> {
    if n % 10 != 9 {
        s.t = n as f32 * 0.05;
    }
    match n % 60 {
        5 => s.grab(s.at[0].0 + 5.0, s.at[0].1 + 5.0).map_or((), |_| ()),
        6..45 => s.at[0] = (141.0 + (n % 60 - 5) as f32 * 41.3, 640.0 - ((n % 60) as f32 * 0.2).sin() * 520.7),
        45 => s.held = None,
        50 => s.at[0] = (-120.5, 1440.2),
        _ => {}
    }
    let mut v = s.items();
    if n / 7 % 2 == 1 {
        let ring = dot(1900.0, 700.0 + n as f32, 90.0);
        v.insert(9, Item { path: ring.clone().unwrap(), hue: Hue::Of(AMBER), alpha: 0.8, how: How::Glow(round(9.0)) });
        v.push(Item { path: ring.unwrap(), hue: Hue::Of(AMBER), alpha: 0.5, how: How::Line(round(0.7)) });
        // One of the texts goes away.
        v.remove(v.len() - 2);
    }
    v
}

/// Writes a part into a whole picture that is w wide.
fn put(all: &mut [u8], w: u32, cell: (u32, u32), p: &Part) {
    let wide = (p.cols * cell.0 * 4) as usize;
    for (r, row) in p.rgba.chunks_exact(wide).enumerate() {
        all[((p.y * cell.1) as usize + r) * w as usize * 4 + (p.x * cell.0 * 4) as usize..][..wide].copy_from_slice(row);
    }
}

fn check() {
    let (w, h, cell) = (2352u32, 1518u32, (16, 33));
    for tile in [(14, 3), (8, 3), (49, 4)] {
        let (mut s, mut whole, mut cheap) = (Scene::new((w, h)), Ink::new(w, h), Cheap::with_tile(w, h, cell, tile));
        // What a terminal would show: only the parts are written into it.
        let mut shown = vec![0u8; (w * h * 4) as usize];
        let (mut most, mut off, mut sent, mut still) = (0, 0, 0, 0);
        for n in 0..180 {
            let items = step(&mut s, n);
            whole.show(&items);
            let parts = cheap.draw(&items);
            parts.iter().for_each(|p| put(&mut shown, w, cell, p));
            assert!(shown.chunks_exact(4).all(|p| p[3] == 255), "a place that nothing was drawn on");
            for (a, b) in shown.iter().zip(whole.map.data()) {
                most = most.max(a.abs_diff(*b));
                off += (a != b) as usize;
            }
            sent += parts.iter().map(|p| p.rgba.len()).sum::<usize>();
            still += cheap.draw(&items).len();
        }
        println!("tile {tile:?}: 180 frames, most {most} of 255 off, {:.4}% of channels off at all, {:.0}% of the picture drawn again, {still} parts for an unchanged list", off as f64 / 180.0 / (w * h * 4) as f64 * 100.0, sent as f64 / 180.0 / (w * h * 4) as f64 * 100.0);
        assert!(most <= 1 && still == 0, "the cheap picture is not the whole one");
    }
}

fn time() {
    let (w, h) = (2352u32, 1518u32);
    for (what, drag) in [("lights", false), ("drag", true)] {
        for tile in [(147, 46), (49, 6), (28, 6), (14, 6), (14, 3), (8, 3), (4, 2)] {
            let (mut s, mut cheap) = (Scene::new((w, h)), Cheap::with_tile(w, h, (16, 33), tile));
            cheap.draw(&s.items());
            if drag {
                s.grab(145.0, 645.0);
            }
            let (mut t, mut parts, mut area, mut rows) = ([0.0f32; 3], 0, 0, 0);
            for n in 0..100 {
                // While something is dragged the lights still have their own pace, a third of the frames.
                s.t = if drag { n / 3 } else { n } as f32 * 0.05;
                if drag {
                    s.at[0] = (141.0 + n as f32 * 7.0, 637.0 + (n * 7 % 90) as f32);
                }
                let a = Instant::now();
                let items = s.items();
                let b = Instant::now();
                std::hint::black_box(items.clone());
                let c = Instant::now();
                let p = cheap.draw(&items);
                let d = Instant::now();
                [b - a, c - b, d - c].iter().zip(&mut t).for_each(|(d, t)| *t += d.as_secs_f32() * 10.0);
                parts += p.len();
                area += p.iter().map(|p| p.rgba.len()).sum::<usize>();
                rows += (0..46).filter(|y| p.iter().any(|p| (p.y..p.y + p.rows).contains(y))).count();
            }
            println!("{what:6} tile {tile:?}: make the list {:.2} ms, clone it {:.2}, draw {:.2}; {} parts, {}% of the picture, {} of 46 rows a frame", t[0], t[1], t[2], parts / 100, area / (w * h * 4) as usize, rows / 100);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|a| a.as_str()) {
        Some("check") => return check(),
        Some("time") => return time(),
        _ => {}
    }
    let mut way = args.first().and_then(|a| a.parse().ok()).unwrap_or(2);
    let tile = args.get(1).and_then(|a| a.split_once('x')).and_then(|(c, r)| Some((c.parse().ok()?, r.parse().ok()?))).unwrap_or((14, 3));
    let mut p = Pane::open();
    let mut lights = true;
    'size: loop {
        let (w, h) = p.pixels();
        let (cols, rows) = (p.cols, p.rows - 1);
        let mut s = Scene::new((w, h));
        let mut whole = Ink::new(w, h);
        let mut cheap = Cheap::with_tile(w, h, p.cell, tile);
        let mut all = vec![0u8; (w * h * 4) as usize];
        let (mut fresh, mut grip, mut said, mut spent) = (true, (0.0, 0.0), String::new(), 0.0f32);
        let mut lit = Instant::now();
        loop {
            let now = Instant::now();
            if lights && now >= lit {
                s.t += 0.05;
                // From when it was due, so that 20 a second are 20, but not to catch up after a pause.
                lit = (lit + Duration::from_millis(50)).max(now);
            }
            let items = s.items();
            let mut out = String::new();
            if fresh {
                out += "\x1b_Ga=d,d=A,q=2\x1b\\\x1b[0m\x1b[2J";
            }
            if way == 1 {
                whole.show(&items);
                out += &p.picture(1, whole.map.data(), w, h, cols, rows);
                if fresh {
                    out += &Pane::places(1, 0, 0, cols, rows);
                }
            } else {
                if fresh {
                    cheap = Cheap::with_tile(w, h, p.cell, tile);
                }
                let parts = cheap.draw(&items);
                if way == 2 {
                    out += &p.parts(100, &parts, fresh);
                } else {
                    parts.iter().for_each(|part| put(&mut all, w, p.cell, part));
                    out += &p.picture(1, &all, w, h, cols, rows);
                    if fresh {
                        out += &Pane::places(1, 0, 0, cols, rows);
                    }
                }
            }
            fresh = false;
            spent += (now.elapsed().as_secs_f32() * 1e3 - spent) * 0.1;
            out += &p.line(&format!("{said} way {way} of 1 all, 2 what changed, 3 drawn as 2 and sent as 1   {}   r rest, l lights, drag a card, q ends   {spent:.1} ms", if lights { "lights" } else { "rest" }));
            p.frame(&out);
            // Wait for something to show. All that came while the last frame was drawn goes into one.
            let mut news = false;
            while !news {
                // While a card is held the lights go with its frames, and do not ask for more of their own.
                let mut wait = match (lights, s.held) {
                    (false, _) => Duration::from_secs(3600),
                    (_, None) => lit.saturating_duration_since(Instant::now()),
                    _ => Duration::from_millis(100),
                };
                news = lights;
                while let Some((e, _)) = p.next(wait) {
                    wait = Duration::ZERO;
                    news = true;
                    match e {
                        Event::Key('q' | '\x03') | Event::Gone => return,
                        Event::Key('r') => lights = false,
                        Event::Key('l') => lights = true,
                        Event::Key(c @ '1'..='3') => (way, fresh) = (c as u32 - 48, true),
                        Event::Resize => continue 'size,
                        Event::Press(0, x, y) => grip = s.grab(x, y).unwrap_or_default(),
                        Event::Move(0, x, y) => {
                            if let Some(i) = s.held {
                                s.at[i] = (x - grip.0, y - grip.1);
                            }
                            said = format!("@{x},{y}@");
                        }
                        Event::Release(..) => s.held = None,
                        _ => {}
                    }
                }
            }
        }
    }
}
