//! Spike 1. The same six boxes in four ways: 1 text cells, 2 one whole picture a frame, 3 a picture with real text in it, 4 only the parts of the
//! picture that changed. Keys 1 to 4 switch, the mouse drags a box, q ends. "ways shot FILE" writes the picture as raw pixels and ends.
#[path = "../shared/ink.rs"]
mod ink;
#[path = "../shared/pane.rs"]
mod pane;
use ink::*;
use pane::*;
use std::time::{Duration, Instant};

const NAMES: [&str; 6] = ["planner", "builder", "reviewer", "tests", "docs", "release"];
const LINKS: [(usize, usize); 6] = [(0, 1), (0, 2), (1, 3), (2, 4), (3, 5), (4, 5)];
/// A part of the picture that is sent by itself, in cells.
const PART: (u32, u32) = (14, 6);

struct Scene {
    at: [(f32, f32); 6],
    size: (f32, f32),
    held: Option<usize>,
}

impl Scene {
    /// In whole cells at first, so that text cells and pictures start the same.
    fn new(p: (u32, u32), cell: (u32, u32)) -> Scene {
        let (cw, ch) = (cell.0 as f32, cell.1 as f32);
        let cells = |x: f32, y: f32| ((p.0 as f32 * x / cw).round() * cw, (p.1 as f32 * y / ch).round() * ch);
        Scene { at: [cells(0.06, 0.42), cells(0.3, 0.2), cells(0.3, 0.64), cells(0.54, 0.12), cells(0.54, 0.7), cells(0.78, 0.4)], size: (18.0 * cw, 3.0 * ch), held: None }
    }

    fn ends(&self, (a, b): (usize, usize)) -> ((f32, f32), (f32, f32)) {
        let (a, b, h) = (self.at[a], self.at[b], self.size.1 / 2.0);
        ((a.0 + self.size.0, a.1 + h), (b.0, b.1 + h))
    }

    fn draw(&self, ink: &mut Ink, font: Option<&Font>) {
        for l in LINKS {
            let (a, b) = self.ends(l);
            let path = link(a, b, 60.0);
            ink.glow(&path, Hue::Neon, 0.5, 5.0);
            ink.stroke(path, Hue::Neon, 0.8, 2.5);
        }
        for (i, (x, y)) in self.at.into_iter().enumerate() {
            let (w, h) = self.size;
            let path = card(x, y, w, h, 18.0);
            let lit = if self.held == Some(i) { 1.0 } else { 0.55 };
            ink.glow(&path, Hue::Neon, lit, 8.0);
            ink.fill(path.clone(), Hue::Of(0x160c28), 1.0);
            ink.stroke(path, Hue::Neon, 1.0, 2.0);
            if let Some(f) = font {
                let size = h * 0.3;
                ink.fill(f.text(NAMES[i], x + (w - f.width(NAMES[i], size)) / 2.0, y + h * 0.6, size), Hue::Of(INK), 1.0);
            }
        }
    }

    /// The best that letters can do: lines of braille points, boxes of line characters.
    fn cells(&self, cols: u32, rows: u32, cell: (u32, u32)) -> String {
        let (cw, ch) = (cell.0 as f32, cell.1 as f32);
        let mut grid = vec![(' ', PURPLE); (cols * rows) as usize];
        let mut put = |x: i32, y: i32, c: char, hue: u32| {
            if (0..cols as i32).contains(&x) && (0..rows as i32).contains(&y) {
                let g = &mut grid[y as usize * cols as usize + x as usize];
                // Two points in one cell join.
                let both = |c: char| (0x2800..0x2900).contains(&(c as u32));
                *g = (if both(c) && both(g.0) { char::from_u32(g.0 as u32 | c as u32).unwrap() } else { c }, hue);
            }
        };
        for l in LINKS {
            let (a, b) = self.ends(l);
            let d = ((b.0 - a.0).abs() * 0.5).max(60.0);
            for i in 0..=600 {
                let (t, u) = (i as f32 / 600.0, 1.0 - i as f32 / 600.0);
                let mix = |p: [f32; 4]| u * u * u * p[0] + 3.0 * u * u * t * p[1] + 3.0 * u * t * t * p[2] + t * t * t * p[3];
                let (x, y) = (mix([a.0, a.0 + d, b.0 - d, b.0]) / cw * 2.0, mix([a.1, a.1, b.1, b.1]) / ch * 4.0);
                let bit = [[0, 1, 2, 6], [3, 4, 5, 7]][x as usize % 2][y as usize % 4];
                put(x as i32 / 2, y as i32 / 4, char::from_u32(0x2800 + (1 << bit)).unwrap(), BLUE);
            }
        }
        for (i, (x, y)) in self.at.into_iter().enumerate() {
            let (x, y, w) = ((x / cw).round() as i32, (y / ch).round() as i32, (self.size.0 / cw) as i32);
            let hue = if self.held == Some(i) { PINK } else { PURPLE };
            for (r, ends) in ["╭─╮", "│ │", "╰─╯"].iter().enumerate() {
                let e: Vec<char> = ends.chars().collect();
                (0..w).for_each(|c| put(x + c, y + r as i32, if c == 0 { e[0] } else if c == w - 1 { e[2] } else { e[1] }, hue));
            }
            let from = x + (w - NAMES[i].len() as i32) / 2;
            NAMES[i].chars().enumerate().for_each(|(n, c)| put(from + n as i32, y + 1, c, INK));
        }
        let mut s = String::new();
        for (y, row) in grid.chunks(cols as usize).enumerate() {
            s += &format!("\x1b[{};1H", y + 1);
            let mut last = 0;
            for (c, hue) in row {
                if *hue != last {
                    s += &format!("\x1b[38;2;{};{};{}m", hue >> 16, hue >> 8 & 255, hue & 255);
                    last = *hue;
                }
                s.push(*c);
            }
        }
        s + "\x1b[0m"
    }

    /// The cells where a name stands, in way 3.
    fn names(&self, cell: (u32, u32)) -> Vec<(i32, i32, &'static str)> {
        let (cw, ch) = (cell.0 as f32, cell.1 as f32);
        self.at.iter().zip(NAMES).map(|(a, n)| (((a.0 + (self.size.0 - n.len() as f32 * cw) / 2.0) / cw).round() as i32, ((a.1 + ch) / ch).round() as i32, n)).collect()
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let font = Font::new(600.0);
    if args.first().is_some_and(|a| a == "shot") {
        let (w, h) = (2352, 1518);
        let (mut ink, scene) = (Ink::new(w, h), Scene::new((w, h), (16, 33)));
        scene.draw(&mut ink, Some(&font));
        ink.finish();
        std::fs::write(&args[1], ink.map.data()).unwrap();
        return println!("{w}x{h}");
    }
    let mut way: u32 = args.first().and_then(|a| a.parse().ok()).unwrap_or(2);
    let mut p = Pane::open();
    'size: loop {
        let (w, h) = p.pixels();
        let (cols, rows) = (p.cols, p.rows - 1);
        let mut scene = Scene::new((w, h), p.cell);
        let mut ink = Ink::new(w, h);
        let mut grab = (0.0, 0.0);
        let (mut fresh, mut before) = (true, vec![]);
        let mut spent: Vec<[f32; 3]> = vec![];
        let mut said = String::new();
        loop {
            let start = Instant::now();
            let mut out = String::new();
            if fresh {
                out += "\x1b_Ga=d,d=A,q=2\x1b\\\x1b[0m\x1b[2J";
                before.clear();
            }
            let mut drawn = start;
            if way == 1 {
                out += &scene.cells(cols, rows, p.cell);
            } else {
                scene.draw(&mut ink, (way != 3).then_some(&font));
                ink.finish();
                drawn = Instant::now();
                if way == 4 {
                    out += &parts(&mut p, ink.map.data(), &before, w, h);
                    before.clear();
                    before.extend_from_slice(ink.map.data());
                } else {
                    out += &p.picture(1, ink.map.data(), w, h, cols, rows);
                }
                if way == 3 || (way == 2 && fresh) {
                    out += &Pane::places(1, 0, 0, cols, rows);
                }
                if way == 3 {
                    for (x, y, n) in scene.names(p.cell).into_iter().filter(|n| n.0 >= 0 && n.1 >= 0) {
                        out += &format!("\x1b[{};{}H\x1b[38;2;241;234;255;48;2;22;12;40m{n}\x1b[0m", y + 1, x + 1);
                    }
                }
            }
            fresh = false;
            let sent = p.sent;
            out += &p.line(&format!("{said} way {way} of 1 cells  2 picture  3 picture + text  4 changed parts   drag a box, q ends   {}", mean(&spent)));
            p.frame(&out);
            spent.push([(drawn - start).as_secs_f32() * 1e3, drawn.elapsed().as_secs_f32() * 1e3, (p.sent - sent) as f32 / 1e3]);
            if spent.len() > 30 {
                spent.remove(0);
            }
            // Nothing moves by itself, so a new frame waits for the mouse. All that came while the last was drawn goes into one.
            let mut wait = Duration::from_secs(3600);
            while let Some((e, _)) = p.next(wait) {
                wait = Duration::ZERO;
                match e {
                    Event::Key('q' | '\x03') | Event::Gone => return,
                    Event::Key(c @ '1'..='4') => (way, fresh, spent) = (c as u32 - 48, true, vec![]),
                    Event::Resize => continue 'size,
                    Event::Press(0, x, y) => {
                        scene.held = (0..6).rev().find(|i| {
                            let a = scene.at[*i];
                            (a.0..a.0 + scene.size.0).contains(&x) && (a.1..a.1 + scene.size.1).contains(&y)
                        });
                        if let Some(i) = scene.held {
                            grab = (x - scene.at[i].0, y - scene.at[i].1);
                        }
                    }
                    Event::Move(0, x, y) => {
                        if let Some(i) = scene.held {
                            scene.at[i] = (x - grab.0, y - grab.1);
                        }
                        said = format!("@{x},{y}@");
                    }
                    Event::Release(..) => scene.held = None,
                    _ => {}
                }
            }
        }
    }
}

fn mean(v: &[[f32; 3]]) -> String {
    let m = |i: usize| v.iter().map(|t| t[i]).sum::<f32>() / v.len().max(1) as f32;
    format!("draw {:.1} ms, send {:.1} ms, {:.0} KB of text", m(0), m(1), m(2))
}

/// Way 4: the picture as tiles, each with a number of its own. Only a tile with another pixel is sent.
fn parts(p: &mut Pane, now: &[u8], before: &[u8], w: u32, h: u32) -> String {
    let (tw, th) = (PART.0 * p.cell.0, PART.1 * p.cell.1);
    let mut s = String::new();
    let mut tile = vec![];
    for ty in 0..h.div_ceil(th) {
        for tx in 0..w.div_ceil(tw) {
            let (x, y) = (tx * tw, ty * th);
            let (pw, ph) = (tw.min(w - x), th.min(h - y));
            let row = |v: &[u8], r: u32| -> std::ops::Range<usize> {
                let a = (((y + r) * w + x) * 4) as usize;
                debug_assert!(a < v.len());
                a..a + pw as usize * 4
            };
            if !before.is_empty() && (0..ph).all(|r| now[row(now, r)] == before[row(before, r)]) {
                continue;
            }
            tile.clear();
            (0..ph).for_each(|r| tile.extend_from_slice(&now[row(now, r)]));
            let id = 100 + ty * 100 + tx;
            let (c, r) = (pw / p.cell.0, ph / p.cell.1);
            s += &p.picture(id, &tile, pw, ph, c, r);
            if before.is_empty() {
                s += &Pane::places(id, tx * PART.0, ty * PART.1, c, r);
            }
        }
    }
    s
}
