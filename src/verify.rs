//! e2d test: the same hand and the same scenes as in a pane, without a screen, with a clock that only the commands move.
use crate::host::*;
use crate::pane::Event;
use crate::{Host, Play, gpu};
use std::io::BufRead;
use std::time::{Duration, Instant};

const SIZE: (u32, u32) = (2352, 1470);

struct Test {
    play: Play,
    now: f32,
    bad: bool,
    said: String,
    room: &'static mut [u8],
}

pub fn run(args: &[String]) {
    // Whoever ends a test wants its programs to end too.
    extern "C" fn over(s: libc::c_int) {
        end_all();
        // SAFETY: ends the process at once, which a handler may do.
        unsafe { libc::_exit(128 + s) }
    }
    // SAFETY: the handler only does what a handler may.
    unsafe { for s in [libc::SIGHUP, libc::SIGTERM, libc::SIGINT, libc::SIGQUIT] { libc::signal(s, over as *const () as libc::sighandler_t); } }
    let mut t = Test { play: Play::new(args, SIZE), now: 0.0, bad: false, said: String::new(), room: gpu::page((SIZE.0 * SIZE.1 * 4) as usize) };
    // Cells of 14 by 30 pixels.
    t.play.sized(SIZE.0, SIZE.1, SIZE.0 / 14, SIZE.1 / 30, 0.0);
    let first = Instant::now();
    t.step(0.0);
    while t.play.scene.nodes.is_empty() && t.play.scene.wrong.is_empty() && first.elapsed() < Duration::from_secs(6) { t.step(0.0) }
    for line in std::io::stdin().lock().lines().map_while(Result::ok) { t.command(&line) }
    let bad = t.bad;
    drop(t);
    end_all();
    std::process::exit(bad as i32);
}

impl Test {
    fn wrong(&mut self, what: &str) {
        println!("wrong: {what}");
        self.bad = true;
    }

    fn tell(&mut self) {
        // Each line by itself, so that none of them looks like something that the engine says.
        LOG.with(|l| l.borrow_mut().drain(..).for_each(|l| l.split('\n').for_each(|l| println!("log: {}", l.chars().filter(|c| !c.is_control() || *c == '\t').collect::<String>()))));
        let wrong = self.play.scene.wrong.clone();
        if !wrong.is_empty() && self.said != wrong { self.wrong(&wrong) }
        self.said = wrong;
    }

    /// Lets so many milliseconds pass, 60 moments a second.
    fn step(&mut self, ms: f32) {
        let end = self.now + ms / 1000.0;
        loop {
            self.moment();
            self.tell();
            if self.now >= end { break }
            self.now = (self.now + 1.0 / 60.0).min(end);
        }
    }

    fn moment(&mut self) {
        let w = When { now: self.now, clock: self.now, rest: false };
        self.play.next(w);
        // Commands run in their own time. The clock waits for them, so that a test gives the same each time.
        for _ in 0..100 {
            let Host::Script(s) = &mut self.play.host else { break };
            match s.wait() { Ok(false) => break, Ok(true) => {} Err(e) => (self.play.fault, self.play.scene.wrong) = (e.clone(), e) }
            self.play.next(w);
        }
        if let Host::Program(_) = self.play.host {
            // It runs in its own time, so it gets some of ours.
            std::thread::sleep(Duration::from_millis(4));
            self.play.next(w);
        }
    }

    /// A place in the scene, or the id of a node, in pixels.
    fn at(&mut self, t: &str) -> Option<(f32, f32)> {
        let size = self.play.draw.size;
        let at = match t.split_once(',').and_then(|(x, y)| Some((x.parse::<f32>().ok()?, y.parse::<f32>().ok()?))) { Some(p) => Some(self.play.scene.pixel(p.0, p.1, size)), None => self.play.scene.middle(t, self.now, size) };
        if at.is_none() { self.wrong(&format!("no node has the id {t}")) }
        at
    }

    fn command(&mut self, line: &str) {
        let w: Vec<&str> = line.split_whitespace().collect();
        let now = self.now;
        let mut events = vec![];
        match w[..] {
            [] => return,
            ["wait", ms] if ms.parse::<f32>().is_ok_and(|m| (0.0..1e9).contains(&m)) => self.step(ms.parse().unwrap()),
            ["tree"] => {
                let s = &self.play.scene;
                for (i, n) in s.nodes.iter().enumerate() {
                    let p = s.stands(i, now);
                    let more: Vec<String> = n.v.iter().filter(|(k, _)| !["id", "type", "x", "y", "code"].contains(&k.as_str())).map(|(k, v)| format!("{k}={}", v.to_string().chars().take(60).collect::<String>())).collect();
                    println!("{}{} {} at {:.1},{:.1} {}", "  ".repeat(s.deep(i)), n.kind(), n.id, p.0, p.1, more.join(" "));
                }
            }
            ["shot", file] => {
                self.play.paint(now, self.room);
                self.tell();
                match save(self.room, self.play.draw.size, file) { Ok(()) => println!("shot: {file}"), Err(e) => self.wrong(&e) }
            }
            ["time"] => {
                // Sixty frames, with what the application does in them.
                let (mut whole, mut own) = (0f32, 0f32);
                for _ in 0..60 {
                    let a = Instant::now();
                    self.now += 1.0 / 60.0;
                    self.moment();
                    let b = Instant::now();
                    self.play.paint(self.now, self.room);
                    own += (b - a).as_secs_f32() * 1000.0 / 60.0;
                    whole += a.elapsed().as_secs_f32() * 1000.0 / 60.0;
                }
                self.tell();
                println!("time: {whole:.1} ms a frame, {own:.1} of them for the application and its scene");
            }
            ["key", k] => match k {
                "Enter" => events = self.play.hand(&Event::Key('\r'), now),
                "Tab" => events = self.play.hand(&Event::Key('\t'), now),
                "Space" => events = self.play.hand(&Event::Key(' '), now),
                "Escape" => events = self.play.hand(&Event::Key('\x1b'), now),
                "Backspace" => events = self.play.hand(&Event::Key('\x7f'), now),
                k if k.chars().count() == 1 => events = self.play.hand(&Event::Key(k.chars().next().unwrap()), now),
                k => self.wrong(&format!("there is no key {k}. There are: letters, Enter Tab Space Escape Backspace")),
            },
            ["move", t] | ["click", t] | ["down", t] | ["up", t] | ["wheel", t, _] | ["drag", t, _] => {
                let Some(a) = self.at(t) else { return };
                let (down, up) = (Event::Press(0, a.0, a.1), Event::Release(0, a.0, a.1));
                match w[0] {
                    "move" => events = self.play.hand(&Event::Move(3, a.0, a.1), now),
                    "down" => events = self.play.hand(&down, now),
                    "up" => events = self.play.hand(&up, now),
                    "wheel" => events = self.play.hand(&Event::Wheel(0.0, if w[2].starts_with('-') { 1.0 } else { -1.0 }, a.0, a.1, false), now),
                    "click" => { events = self.play.hand(&down, now); events.extend(self.play.hand(&up, now)) }
                    _ => {
                        let Some(b) = self.at(w[2]) else { return };
                        events = self.play.hand(&down, now);
                        for n in 1..=8 {
                            let t = n as f32 / 8.0;
                            events.extend(self.play.hand(&Event::Move(0, a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t), self.now));
                            self.step(16.0);
                        }
                        events.extend(self.play.hand(&Event::Release(0, b.0, b.1), self.now));
                    }
                }
            }
            _ => self.wrong(&format!("\"{line}\" is none of: wait MS, move AT, click AT, down AT, up AT, drag AT AT, wheel AT 1|-1, key K, tree, time, shot FILE.png. AT is an id or X,Y")),
        }
        events.iter().filter(|e| !["pointermove", "drag"].contains(&e["type"].as_str().unwrap_or(""))).for_each(|e| println!("event: {e}"));
        if !events.is_empty() {
            if let Host::Program(_) = self.play.host { std::thread::sleep(Duration::from_millis(60)) }
            self.step(0.0);
        }
    }
}

/// A picture into a PNG file.
pub fn save(rgba: &[u8], size: (i32, i32), file: &str) -> Result<(), String> {
    use skia_safe::*;
    let info = ImageInfo::new(size, ColorType::RGBA8888, AlphaType::Premul, None);
    let png = images::raster_from_data(&info, Data::new_copy(rgba), size.0 as usize * 4).and_then(|i| i.encode(None, EncodedImageFormat::PNG, None)).ok_or("the picture cannot be written as PNG")?;
    std::fs::write(file, png.as_bytes()).map_err(|e| format!("{file}: {e}"))
}
