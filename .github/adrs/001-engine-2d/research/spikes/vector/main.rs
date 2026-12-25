//! Spike 3. Four hand-made pictures in the look, from the parts of SVG: paths, strokes with dashes, fills, gradients, text, transforms, and the
//! animation of their numbers. Keys 1 to 4 show one large, 0 all; g changes how the glow is made; f changes 60 to 30 a second; q ends.
//! "vector bench" times each way of glow at the size of a pane, "vector shot SECONDS WAY FILE" writes one picture as raw pixels.
#[path = "../shared/ink.rs"]
mod ink;
#[path = "../shared/pane.rs"]
mod pane;
use ink::*;
use pane::*;
use std::f32::consts::TAU;
use std::time::{Duration, Instant};
use tiny_skia::{LineCap, Path, PathBuilder, Pixmap, StrokeDash, Transform};

/// The path of an SVG file, as far as these pictures need it: M L C Q Z with places counted from the corner.
fn d(text: &str) -> Option<Path> {
    let mut p = PathBuilder::new();
    let spaced: String = text.chars().flat_map(|c| if c.is_alphabetic() { vec![' ', c, ' '] } else { vec![if c == ',' { ' ' } else { c }] }).collect();
    let mut words = spaced.split_whitespace().peekable();
    let mut verb = "M";
    while let Some(w) = words.peek() {
        if w.parse::<f32>().is_err() {
            verb = words.next().unwrap();
            if verb == "Z" {
                p.close();
                continue;
            }
        }
        let mut n = || words.next().and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.0);
        match verb {
            "M" => p.move_to(n(), n()),
            "L" => p.line_to(n(), n()),
            "Q" => p.quad_to(n(), n(), n(), n()),
            "C" => p.cubic_to(n(), n(), n(), n(), n(), n()),
            _ => return None,
        }
    }
    p.finish()
}

/// The phi of ph's logo in a box of 100: a ring that is open at the top left, with its stem.
const PHI: &str = "M 30 27 C 14 36 8 58 20 72 C 32 86 58 86 72 70 C 86 54 82 28 64 22 C 52 18 48 28 48 40 L 48 98";

fn arc(x: f32, y: f32, r: f32, from: f32, to: f32) -> Option<Path> {
    let mut p = PathBuilder::new();
    let n = ((to - from).abs() * r / 6.0).ceil().max(2.0) as usize;
    for i in 0..=n {
        let a = from + (to - from) * i as f32 / n as f32;
        let (x, y) = (x + a.cos() * r, y + a.sin() * r);
        if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) }
    }
    p.finish()
}

fn put(p: Option<Path>, x: f32, y: f32, k: f32) -> Option<Path> {
    p.and_then(|p| p.transform(Transform::from_row(k, 0.0, 0.0, k, x, y)))
}

/// One dash of a line and nothing after it.
fn dash(width: f32, long: f32, rest: f32, at: f32) -> tiny_skia::Stroke {
    tiny_skia::Stroke { dash: StrokeDash::new(vec![long.max(0.01), rest.max(0.01)], -at), line_cap: LineCap::Round, ..round(width) }
}

#[derive(Clone, Copy, PartialEq)]
enum Glow {
    Small,
    Strokes,
    None,
}

struct Pen<'a> {
    ink: &'a mut Ink,
    glow: Glow,
}

impl Pen<'_> {
    fn neon(&mut self, path: Option<Path>, hue: Hue, alpha: f32, line: tiny_skia::Stroke) {
        let width = line.width;
        let wide = |by: f32| tiny_skia::Stroke { width: width + by, ..line.clone() };
        match self.glow {
            Glow::Small => self.ink.glow_as(&path, hue, alpha * 0.9, wide(5.0)),
            // Ever wider and fainter lines over each other, which is what a program without a blur does.
            Glow::Strokes => (1..=9).rev().for_each(|i| self.ink.stroke_as(path.clone(), hue, alpha * 0.035, wide(i as f32 * 7.0))),
            Glow::None => {}
        }
        self.ink.stroke_as(path, hue, alpha, line);
    }
}

fn mark(p: &mut Pen, x: f32, y: f32, s: f32, t: f32) {
    let k = s / 100.0;
    // The line draws itself, stays, and goes.
    let turn = t % 5.0;
    let shown = ease(turn / 1.4) * (1.0 - ease((turn - 4.2) / 0.8));
    let long = 330.0 * k;
    p.neon(put(d(PHI), x, y, k), Hue::Neon, 0.15, round(6.0 * k));
    p.neon(put(d(PHI), x, y, k), Hue::Neon, 1.0, dash(6.0 * k, long * shown, long * 2.0, 0.0));
}

fn gauge(p: &mut Pen, f: &Font, x: f32, y: f32, s: f32, t: f32) {
    let (cx, cy, r) = (x + s / 2.0, y + s / 2.0, s * 0.42);
    let steps = [0.2, 0.55, 0.35, 0.82, 0.6];
    let i = (t / 1.5) as usize;
    let v = steps[i % 5] + (steps[(i + 1) % 5] - steps[i % 5]) * ease((t % 1.5) / MOVE);
    let (from, all) = (TAU * 0.375, TAU * 0.75);
    p.ink.stroke(arc(cx, cy, r, from, from + all), Hue::Of(0x2a1a48), 1.0, s * 0.035);
    p.neon(arc(cx, cy, r, from, from + all * v), Hue::Neon, 1.0, round(s * 0.035));
    for i in 0..=40 {
        let a = from + all * i as f32 / 40.0;
        let long = if i % 10 == 0 { 0.8 } else { 0.86 };
        let mut b = PathBuilder::new();
        b.move_to(cx + a.cos() * r * long, cy + a.sin() * r * long);
        b.line_to(cx + a.cos() * r * 0.9, cy + a.sin() * r * 0.9);
        p.ink.stroke(b.finish(), Hue::Of(if i as f32 / 40.0 <= v { PURPLE } else { 0x3a2a5c }), 1.0, s * 0.006);
    }
    let text = format!("{:.0}%", v * 100.0);
    p.ink.fill(f.text(&text, cx - f.width(&text, s * 0.17) / 2.0, cy + s * 0.06, s * 0.17), Hue::Of(INK), 1.0);
    p.ink.fill(f.text("context", cx - f.width("context", s * 0.055) / 2.0, cy + s * 0.15, s * 0.055), Hue::Of(DIM), 1.0);
}

fn strings(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, t: f32) {
    for i in 0..7 {
        let f = i as f32;
        let mut b = PathBuilder::new();
        for n in 0..=80 {
            let u = n as f32 / 80.0;
            // Tied at both ends, free in the middle.
            let free = (u * std::f32::consts::PI).sin();
            let v = ((u * 7.0 + t * 1.1 + f * 0.5).sin() * 0.6 + (u * 13.0 - t * 0.7 + f).sin() * 0.25) * free * (0.3 + 0.12 * f);
            let (px, py) = (x + u * w, y + h / 2.0 + v * h * 0.42);
            if n == 0 { b.move_to(px, py) } else { b.line_to(px, py) }
        }
        p.neon(b.finish(), Hue::Neon, 0.35 + 0.09 * f, round(2.0));
    }
}

fn agent(p: &mut Pen, f: &Font, x: f32, y: f32, w: f32, t: f32) {
    let h = w * 0.36;
    let r = h * 0.16;
    let edge = card(x, y, w, h, r);
    p.ink.fill(edge.clone(), Hue::Down(0x1f1236, 0x120a20, y, y + h), 1.0);
    p.neon(edge.clone(), Hue::Neon, 0.6, round(2.0));
    // A light with a white head runs round the card: pieces of the same line, shorter and lighter towards the head.
    let round_it = 2.0 * (w + h) - 8.0 * r + TAU * r;
    let at = (t * 0.45).fract() * round_it;
    for (long, hue, width) in [(0.22, Hue::Neon, 3.0), (0.09, Hue::Of(PINK), 4.0), (0.02, Hue::Of(0xffffff), 5.0)] {
        // Where the tail passes the start of the line the dash goes on from its end by itself, since dashes repeat.
        let long = long * round_it;
        p.neon(edge.clone(), hue, 0.9, dash(width, long, round_it - long, at - long));
    }
    let (cx, cy, k) = (x + h * 0.36, y + h * 0.36, h * 0.13);
    p.neon(d("M 0 -1 L 1 0 L 0 1 L -1 0 Z").and_then(|q| q.transform(Transform::from_rotate(t * 40.0).post_scale(k, k).post_translate(cx, cy))), Hue::Of(PURPLE), 1.0, round(3.0));
    p.ink.fill(f.text("builder", x + h * 0.66, y + h * 0.43, h * 0.2), Hue::Of(INK), 1.0);
    p.ink.fill(f.text("writes the vector spike", x + h * 0.66, y + h * 0.64, h * 0.115), Hue::Of(DIM), 1.0);
    let (bx, by, bw, bh) = (x + h * 0.24, y + h * 0.8, w - h * 0.48, h * 0.035);
    p.ink.fill(card(bx, by, bw, bh, bh), Hue::Of(0x2a1a48), 1.0);
    p.ink.fill(card(bx, by, bw * (0.5 - 0.45 * (t * 0.8).cos()), bh, bh), Hue::Neon, 1.0);
}

fn draw(ink: &mut Ink, font: &Font, glow: Glow, one: u32, t: f32) {
    let (w, h) = (ink.map.width() as f32, ink.map.height() as f32);
    ink.drift = t * 0.05;
    let mut p = Pen { ink, glow };
    for i in 1..=4 {
        if one != 0 && one != i {
            continue;
        }
        let (x, y, w, h) = if one == 0 { (((i - 1) % 2) as f32 * w / 2.0, ((i - 1) / 2) as f32 * h / 2.0, w / 2.0, h / 2.0) } else { (0.0, 0.0, w, h) };
        let s = w.min(h) * 0.7;
        let (mx, my) = (x + (w - s) / 2.0, y + (h - s) / 2.0);
        match i {
            1 => mark(&mut p, mx, my, s, t),
            2 => gauge(&mut p, font, mx, my, s, t),
            3 => strings(&mut p, x + w * 0.08, y + h * 0.15, w * 0.84, h * 0.7, t),
            _ => {
                let cw = (w * 0.76).min(h * 1.9);
                agent(&mut p, font, x + (w - cw) / 2.0, y + (h - cw * 0.36) / 2.0, cw, t)
            }
        }
    }
    p.ink.finish();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let font = Font::new(600.0);
    let way = |s: &str| match s {
        "strokes" => Glow::Strokes,
        "none" => Glow::None,
        _ => Glow::Small,
    };
    if args.first().is_some_and(|a| a == "shot") {
        let mut ink = Ink::new(2352, 1518);
        draw(&mut ink, &font, way(&args[2]), 0, args[1].parse().unwrap());
        return std::fs::write(&args[3], ink.map.data()).unwrap();
    }
    if args.first().is_some_and(|a| a == "bench") {
        for (w, h) in [(1176, 759), (2352, 1518)] {
            let mut ink = Ink::new(w, h);
            for name in ["none", "small", "strokes"] {
                let mut took: Vec<f32> = (0..60)
                    .map(|i| {
                        let start = Instant::now();
                        draw(&mut ink, &font, way(name), 0, i as f32 / 12.0);
                        start.elapsed().as_secs_f32() * 1e3
                    })
                    .collect();
                took.sort_by(f32::total_cmp);
                println!("{w}x{h} glow {name:8} {:5.1} ms, 95% under {:5.1}", took[30], took[57]);
            }
            // The same blur at true size, as a measure of what an SVG filter costs: only the blurs, without drawing or laying it under.
            let map = Pixmap::new(w, h).unwrap();
            let mut v: Vec<f32> = map.data().chunks_exact(4).flat_map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect();
            let start = Instant::now();
            blur(&mut v, w as usize, h as usize, 4);
            blur(&mut v, w as usize, h as usize, 20);
            println!("{w}x{h} a blur at true size, alone {:5.1} ms", start.elapsed().as_secs_f32() * 1e3);
        }
        return;
    }
    let (mut glow, mut one, mut rate) = (Glow::Small, 0, 60);
    let mut p = Pane::open();
    let began = Instant::now();
    loop {
        let (w, h) = p.pixels();
        let (cols, rows) = (p.cols, p.rows - 1);
        let mut ink = Ink::new(w, h);
        let mut fresh = true;
        let (mut spent, mut beat, mut count, mut since, mut real) = (0.0, Instant::now(), 0, Instant::now(), 0.0);
        'draw: loop {
            let start = Instant::now();
            draw(&mut ink, &font, glow, one, began.elapsed().as_secs_f32());
            spent += (start.elapsed().as_secs_f32() * 1e3 - spent) * 0.1;
            count += 1;
            if since.elapsed().as_secs_f32() > 0.5 {
                (real, count, since) = (count as f32 / since.elapsed().as_secs_f32(), 0, Instant::now());
            }
            let mut out = p.picture(1, ink.map.data(), w, h, cols, rows);
            if fresh {
                out = format!("\x1b[2J{out}{}", Pane::places(1, 0, 0, cols, rows));
                fresh = false;
            }
            let name = match glow {
                Glow::Small => "small blur",
                Glow::Strokes => "wide strokes",
                Glow::None => "none",
            };
            out += &p.line(&format!(" {w} x {h}, {real:.0} pictures a second, draw {spent:.1} ms, glow: {name}   0-4 which  g glow  f 60 or 30  q ends"));
            p.frame(&out);
            let step = Duration::from_micros(1_000_000 / rate);
            beat = (beat + step).max(Instant::now());
            loop {
                match p.next(beat.saturating_duration_since(Instant::now())) {
                    Some((Event::Key('q' | '\x03') | Event::Gone, _)) => return,
                    Some((Event::Key(c @ '0'..='4'), _)) => one = c as u32 - 48,
                    Some((Event::Key('g'), _)) => {
                        glow = match glow {
                            Glow::Small => Glow::Strokes,
                            Glow::Strokes => Glow::None,
                            Glow::None => Glow::Small,
                        }
                    }
                    Some((Event::Key('f'), _)) => rate = 90 - rate,
                    Some((Event::Resize, _)) => break 'draw,
                    Some(_) => {}
                    None => break,
                }
            }
        }
    }
}
