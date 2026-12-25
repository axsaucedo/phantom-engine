//! Spike 2. Shows what the terminal says about itself and every event of the mouse as it arrives. q ends.
#[path = "../shared/pane.rs"]
mod pane;
use pane::*;
use std::time::{Duration, Instant};

fn main() {
    let mut p = Pane::open();
    let mut log: Vec<String> = vec![];
    let mut seen = [0u32; 6];
    let (mut last, mut at) = (Instant::now(), (0.0, 0.0));
    let mut gaps: Vec<f32> = vec![];
    loop {
        let (cw, ch) = p.cell;
        let mut s = String::from("\x1b[2J\x1b[38;2;168;112;255m");
        let known = if p.cell_known { "the terminal said so" } else { "a guess, nobody answered" };
        let mean = gaps.iter().sum::<f32>() / gaps.len().max(1) as f32;
        let head = [
            format!("pane {} x {} cells, a cell {cw} x {ch} pixels ({known}), pixels {} x {}", p.cols, p.rows, p.cols * cw, p.rows * ch),
            format!("press {}  release {}  drag {}  hover (moved with no button) {}  wheel {}  with ctrl {}", seen[0], seen[1], seen[2], seen[3], seen[4], seen[5]),
            format!("last at {}, {}; {:.1} ms from one motion to the next", at.0, at.1, mean),
            "Drag slowly: if the numbers go up by ones, these are pixels. Move without a button. Turn the wheel, also sideways and with ctrl. q ends.".into(),
            String::new(),
        ];
        for (i, l) in head.iter().chain(&log).take(p.rows as usize - 1).enumerate() {
            s += &format!("\x1b[{};2H{}", i + 1, l.chars().take(p.cols as usize - 2).collect::<String>());
        }
        // A mark under the pointer, in the cell that the pixels say.
        s += &format!("\x1b[{};{}H\x1b[38;2;255;94;135m◉\x1b[0m", (at.1 / ch as f32) as u32 + 1, (at.0 / cw as f32) as u32 + 1);
        p.frame(&s);
        let mut wait = Duration::from_secs(3600);
        while let Some((e, when)) = p.next(wait) {
            wait = Duration::ZERO;
            let (kind, x, y) = match e {
                Event::Key('q' | '\x03') | Event::Gone => return,
                Event::Press(_, x, y) => (0, x, y),
                Event::Release(_, x, y) => (1, x, y),
                Event::Move(3, x, y) => (3, x, y),
                Event::Move(_, x, y) => (2, x, y),
                Event::Wheel(_, _, x, y, ctrl) => {
                    seen[5] += ctrl as u32;
                    (4, x, y)
                }
                _ => continue,
            };
            seen[kind] += 1;
            if kind == 2 || kind == 3 {
                gaps.push((when - last).as_secs_f32().min(0.1) * 1e3);
                if gaps.len() > 60 {
                    gaps.remove(0);
                }
            }
            (last, at) = (when, (x, y));
            log.insert(0, format!("{:24} {e:?}", p.raw));
            log.truncate(60);
        }
    }
}
