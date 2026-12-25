//! Round 3: a general 2D scene, and two ways to write for it.
//!   play FILE.js                a script inside the engine; saved again, it starts anew
//!   play run PROGRAM ARGS...    a program that prints scenes and hears events
//!   play test FILE.js | run ... the same without a screen: commands on standard input, and a clock of its own
#[path = "../shared/gpu.rs"]
mod gpu;
mod host;
#[path = "../shared/ink.rs"]
mod ink;
#[path = "../shared/pane.rs"]
mod pane;
mod scene;
mod shape;
use host::*;
use pane::{Event, Pane};
use scene::Scene;
use serde_json::{Value, json};
use std::io::BufRead;
use std::time::{Duration, Instant};

enum Host {
    Script(Script),
    Program(Program),
}

/// What the hand holds: the node, how far from its corner, whether it has moved, and where it stood.
struct Held {
    id: String,
    grip: (f32, f32),
    from: (f32, f32),
    moved: bool,
    home: (f32, f32),
}

struct Play {
    host: Host,
    scene: Scene,
    held: Option<Held>,
    /// What was pressed, if anything, and where.
    over: (Option<String>, f32, f32),
    told: f32,
    /// A mistake in a handler or a promise. The scene is good, so only a new file takes it away.
    fault: String,
}

impl Play {
    fn new(args: &[String], size: (u32, u32)) -> Play {
        let host = match args {
            [a, words @ ..] if a == "run" && !words.is_empty() => match Program::new(words) {
                Ok(p) => Host::Program(p),
                Err(e) => { eprintln!("{e}"); std::process::exit(1) }
            },
            [f] if f.ends_with(".js") => Host::Script(Script::new(f)),
            _ => { eprintln!("play FILE.js | play run PROGRAM ARGS... | play test FILE.js | play test run PROGRAM ARGS..."); std::process::exit(2) }
        };
        Play { host, scene: Scene::new(size.0, size.1), held: None, over: (None, 0.0, 0.0), told: 0.0, fault: String::new() }
    }

    /// Whether there is something new to see.
    fn next(&mut self, now: f32) -> bool {
        let mut new = false;
        if let Host::Program(_) = self.host && self.scene.fps > 0.0 && now - self.told >= 1.0 / self.scene.fps - 0.002 {
            let e = json!({"type": "frame", "t": now, "dt": now - self.told});
            self.told = now;
            self.tell(&e);
        }
        for _ in 0..4 {
            let got = match &mut self.host { Host::Script(s) => s.next(now), Host::Program(p) => p.next() };
            let Some(got) = got else { break };
            new = true;
            match got.and_then(|v| self.scene.take(&v, now)) {
                Ok(()) => {
                    if let Host::Script(s) = &mut self.host && std::mem::take(&mut s.fresh) { self.fault.clear() }
                    self.scene.wrong.clone_from(&self.fault);
                }
                Err(e) => { self.scene.wrong = e; break }
            }
            // A held node stays in the hand, whatever the new scene says of its place.
            if let Some(h) = self.held.as_ref().filter(|h| h.moved) && let Some(i) = self.scene.nodes.iter().position(|n| n.id == h.id) {
                let (x, y) = self.scene.mouse;
                let p = self.scene.inside(i, x, y, now);
                self.scene.place(i, p.0 - h.grip.0, p.1 - h.grip.1, now, None);
            }
            if let Host::Script(_) = self.host { break }
        }
        if let Some(e) = LOST.with(|l| l.borrow_mut().take()) {
            (self.fault, self.scene.wrong) = (e.clone(), e);
            new = true;
        }
        new
    }

    fn tell(&mut self, e: &Value) {
        let done = match &mut self.host { Host::Script(s) => s.tell(e), Host::Program(p) => p.tell(e) };
        if let Err(e) = done { (self.fault, self.scene.wrong) = (e.clone(), e) }
    }

    fn script(&self) -> bool {
        matches!(self.host, Host::Script(_))
    }

    /// What the hand did at a pixel, told to the application. Gives back what was told, for the tests.
    fn hand(&mut self, e: &Event, now: f32) -> Vec<Value> {
        let mut out = vec![];
        let mut say = |s: &mut Play, v: Value| { s.tell(&v); out.push(v) };
        let round = |v: f32| (v * 10.0).round() / 10.0;
        match *e {
            Event::Press(0, x, y) => {
                let w = self.scene.world(x, y);
                self.scene.mouse = (x, y);
                let hit = self.scene.hit(x, y, now);
                let id = hit.map(|i| self.scene.nodes[i].id.clone());
                // A button on a card is no obstacle to dragging the card by it.
                let grip = hit.and_then(|i| std::iter::successors(Some(i), |i| self.scene.nodes[*i].up).find(|i| self.scene.nodes[*i].is("draggable")));
                self.held = grip.map(|i| {
                    let at = self.scene.stands(i, now);
                    let p = self.scene.inside(i, x, y, now);
                    Held { id: self.scene.nodes[i].id.clone(), grip: (p.0 - at.0, p.1 - at.1), from: (x, y), moved: false, home: at }
                });
                self.over = (id.clone(), x, y);
                say(self, json!({"type": "pointerdown", "id": id, "x": round(w.0), "y": round(w.1)}));
            }
            Event::Move(_, x, y) => {
                self.scene.mouse = (x, y);
                let w = self.scene.world(x, y);
                if let Some(mut h) = self.held.take() {
                    h.moved |= (x - h.from.0).hypot(y - h.from.1) > 6.0;
                    if h.moved && let Some(i) = self.scene.nodes.iter().position(|n| n.id == h.id) {
                        let p = self.scene.inside(i, x, y, now);
                        let to = (p.0 - h.grip.0, p.1 - h.grip.1);
                        self.scene.place(i, to.0, to.1, now, None);
                        if self.script() { say(self, json!({"type": "drag", "id": h.id, "x": round(w.0), "y": round(w.1), "nodeX": to.0, "nodeY": to.1})) }
                    }
                    self.held = Some(h);
                }
                // A program that prints hears of it if it wants frames, since each move is a line for it to read.
                if self.script() || self.scene.fps > 0.0 { say(self, json!({"type": "pointermove", "x": round(w.0), "y": round(w.1)})) }
            }
            Event::Release(0, x, y) => {
                let w = self.scene.world(x, y);
                let hit = self.scene.hit(x, y, now).map(|i| self.scene.nodes[i].id.clone());
                say(self, json!({"type": "pointerup", "id": hit, "x": round(w.0), "y": round(w.1)}));
                match self.held.take() {
                    Some(h) if h.moved => {
                        if let Some(i) = self.scene.nodes.iter().position(|n| n.id == h.id) {
                            let at = self.scene.stands(i, now);
                            // What lies under it, so it is out of the way while that is asked.
                            let seen = self.scene.nodes[i].v.insert("visible".into(), false.into());
                            let on = self.scene.hit(x, y, now).map(|i| self.scene.nodes[i].id.clone());
                            match seen { Some(v) => self.scene.nodes[i].v.insert("visible".into(), v), None => self.scene.nodes[i].v.remove("visible") };
                            // A program says where it is from now on. Until then it goes back.
                            if !self.script() { self.scene.place(i, at.0, at.1, now, Some(h.home)) }
                            say(self, json!({"type": "drop", "id": h.id, "on": on, "x": round(w.0), "y": round(w.1), "nodeX": round(at.0), "nodeY": round(at.1)}));
                        }
                    }
                    // What was pressed is meant, also if it has moved on since.
                    _ if (x - self.over.1).hypot(y - self.over.2) <= 6.0 => say(self, json!({"type": "click", "id": self.over.0.clone(), "x": round(w.0), "y": round(w.1)})),
                    _ => {}
                }
            }
            Event::Wheel(dx, dy, x, y, _) => {
                let w = self.scene.world(x, y);
                let id = self.scene.hit(x, y, now).map(|i| self.scene.nodes[i].id.clone());
                say(self, json!({"type": "wheel", "id": id, "x": round(w.0), "y": round(w.1), "deltaX": dx, "deltaY": -dy}));
            }
            Event::Key(c) => {
                let key = match c { '\r' => "Enter".into(), '\t' => "Tab".into(), '\x1b' => "Escape".into(), '\x7f' => "Backspace".into(), c => c.to_string() };
                say(self, json!({"type": "key", "key": key}));
            }
            _ => {}
        }
        out
    }

    /// Into the picture of the scene, on the card if it can. For the tests and for mistakes.
    fn draw(&mut self, now: f32) {
        if self.scene.wrong.is_empty() {
            let mut out = vec![0; self.scene.map.data().len()];
            match self.scene.on_card(now, &mut out) {
                Ok(true) => return self.scene.map.data_mut().copy_from_slice(&out),
                Ok(false) => {}
                Err(e) => self.scene.wrong = e,
            }
        }
        if let Err(e) = self.scene.draw(now) { self.scene.wrong = e }
        if !self.scene.wrong.is_empty() { self.scene.oops() }
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // To compare: the processor alone, and the shader of ph, which lights its neon colour in rows that have a neon letter.
    let mut flag = |f: &str| { let was = args.len(); args.retain(|a| a != f); args.len() < was };
    let (plain, neon, half) = (flag("--plain"), flag("--neon"), flag("--half"));
    // The folder that files are named from, for who may not change into it.
    if let Some(i) = args.iter().position(|a| a == "--in") && i + 1 < args.len() {
        let to = args.drain(i..i + 2).nth(1).unwrap();
        if let Err(e) = std::env::set_current_dir(&to) { eprintln!("{to}: {e}"); std::process::exit(2) }
    }
    // Two ways to spare the terminal: fewer pictures a second, and pictures of half the size that it makes large.
    let mut fps = 60f32;
    if let Some(i) = args.iter().position(|a| a == "--fps") && i + 1 < args.len() {
        fps = args.drain(i..i + 2).nth(1).unwrap().parse().unwrap_or(60.0f32).clamp(1.0, 60.0);
    }
    if args.first().is_some_and(|a| a == "test") {
        return test(&args[1..]);
    }
    // An argument that is wrong is said before the terminal is taken.
    let mut play = Play::new(&args, (16, 16));
    play.scene.plain = plain;
    let mut p = Pane::open();
    let (start, mut spent, mut said_wrong) = (Instant::now(), 0f32, String::new());
    loop {
        let (mut w, h) = p.pixels();
        let (mut cols, rows) = (p.cols, p.rows - 1);
        if neon && cols > 1 { (w, cols) = (w - p.cell.0, cols - 1) }
        let by = if half { 2 } else { 1 };
        let (w, h) = (w / by, h / by);
        play.scene.resize(w, h);
        let (mut fresh, mut said) = (true, String::new());
        'draw: loop {
            let began = Instant::now();
            let now = start.elapsed().as_secs_f32();
            let new = play.next(now);
            let news = said_wrong != play.scene.wrong;
            said_wrong.clone_from(&play.scene.wrong);
            if new || fresh || news || play.scene.moves(now) || play.held.is_some() {
                // On the card the picture lands in the file that ph reads. What the card cannot do the processor draws.
                let on_card = match play.scene.on_card(now, p.room(1, (w * h * 4) as usize)) { Ok(b) => b, Err(e) => { play.scene.wrong = e; false } };
                let mut out = if on_card { p.place(1, w, h, cols, rows) } else { play.draw(now); p.picture(1, play.scene.map.data(), w, h, cols, rows) };
                if fresh {
                    out = format!("\x1b[2J{out}{}", Pane::places(1, 0, 0, cols, rows));
                    if neon { (1..=rows).for_each(|r| out += &format!("\x1b[{r};{}H\x1b[38;2;184;44;255m·\x1b[0m", cols + 1)) }
                }
                fresh = false;
                spent += (began.elapsed().as_secs_f32() * 1000.0 - spent) * 0.1;
                let log: String = LOG.with(|l| l.borrow().last().cloned().unwrap_or_default()).chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
                out += &p.line(&format!("{said} {spent:.1} ms a frame   ctrl-c ends   {log}"));
                p.frame(&out);
            }
            let wants = match &play.host { Host::Script(s) => s.wants(), Host::Program(_) => (play.scene.fps > 0.0).then(|| (1.0 / play.scene.fps - (now - play.told)).max(0.0)) };
            let beat = if play.scene.moves(now) || wants == Some(0.0) { 0.0 } else { wants.unwrap_or(0.05).min(0.05) };
            let until = began + Duration::from_secs_f32(1.0 / fps - 0.0007).max(Duration::from_secs_f32(beat));
            loop {
                let Some((e, _)) = p.next(until.saturating_duration_since(Instant::now())) else { break };
                match e {
                    Event::Key('\x03') | Event::Gone => return,
                    Event::Resize => break 'draw,
                    _ => {}
                }
                if let Event::Move(_, x, y) = e { said = format!("@{x},{y}@") }
                let k = 1.0 / by as f32;
                let e = match e {
                    Event::Press(b, x, y) => Event::Press(b, x * k, y * k),
                    Event::Release(b, x, y) => Event::Release(b, x * k, y * k),
                    Event::Move(b, x, y) => Event::Move(b, x * k, y * k),
                    Event::Wheel(a, b, x, y, c) => Event::Wheel(a, b, x * k, y * k, c),
                    e => e,
                };
                play.hand(&e, start.elapsed().as_secs_f32());
                if Instant::now() >= until { break }
            }
        }
    }
}

/// The same hand and the same scenes as in a pane, with a clock that only the commands move.
fn test(args: &[String]) {
    let mut play = Play::new(args, (2352, 1470));
    let (mut now, mut bad, mut said) = (0f32, false, String::new());
    let step = |play: &mut Play, now: &mut f32, ms: f32, said: &mut String, bad: &mut bool| {
        let end = *now + ms / 1000.0;
        loop {
            play.next(*now);
            if let Host::Program(_) = play.host {
                // It runs in its own time, so it gets some of ours.
                std::thread::sleep(Duration::from_millis(4));
                play.next(*now);
            }
            LOG.with(|l| l.borrow_mut().drain(..).for_each(|l| println!("log: {l}")));
            if !play.scene.wrong.is_empty() && *said != play.scene.wrong { println!("wrong: {}", play.scene.wrong); *bad = true }
            said.clone_from(&play.scene.wrong);
            if *now >= end { break }
            *now = (*now + 1.0 / 60.0).min(end);
        }
    };
    let first = Instant::now();
    step(&mut play, &mut now, 0.0, &mut said, &mut bad);
    while play.scene.nodes.is_empty() && play.scene.wrong.is_empty() && first.elapsed() < Duration::from_secs(6) { step(&mut play, &mut now, 0.0, &mut said, &mut bad) }
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let w: Vec<&str> = line.split_whitespace().collect();
        // A place in the scene, or the id of a node.
        let at = |s: &mut Play, t: &str, now: f32| match t.split_once(',').and_then(|(x, y)| Some((x.parse::<f32>().ok()?, y.parse::<f32>().ok()?))) { Some(p) => Some(s.scene.pixel(p.0, p.1)), None => s.scene.middle(t, now) };
        let mut events = vec![];
        match w[..] {
            [] => continue,
            ["wait", ms] => step(&mut play, &mut now, ms.parse().unwrap_or(100.0), &mut said, &mut bad),
            ["tree"] => for i in 0..play.scene.nodes.len() {
                let s = play.scene.stands(i, now);
                let n = &play.scene.nodes[i];
                let deep = std::iter::successors(n.up, |u| play.scene.nodes[*u].up).count();
                let more: Vec<String> = n.v.iter().filter(|(k, _)| !["id", "type", "x", "y", "code"].contains(&k.as_str())).map(|(k, v)| format!("{k}={}", v.to_string().chars().take(60).collect::<String>())).collect();
                println!("{}{} {} at {:.1},{:.1} {}", "  ".repeat(deep), n.kind(), n.id, s.0, s.1, more.join(" "));
            },
            ["shot", file] => { play.draw(now); match play.scene.map.save_png(file) { Ok(_) => println!("shot: {file}"), Err(e) => { println!("wrong: {e}"); bad = true } } }
            // The processor draws all from now on, or no longer.
            ["plain"] => play.scene.plain ^= true,
            ["time"] => {
                // Sixty frames, with what the application does in them.
                let (mut whole, mut own) = (0f32, 0f32);
                for _ in 0..60 {
                    let a = Instant::now();
                    now += 1.0 / 60.0;
                    play.next(now);
                    let b = Instant::now();
                    play.draw(now);
                    own += (b - a).as_secs_f32() * 1000.0 / 60.0;
                    whole += a.elapsed().as_secs_f32() * 1000.0 / 60.0;
                }
                println!("time: {whole:.1} ms a frame, {own:.1} of them for the application and its scene");
            }
            ["key", k] => events = play.hand(&Event::Key(match k { "Enter" => '\r', "Tab" => '\t', "Space" => ' ', "Escape" => '\x1b', "Backspace" => '\x7f', k if k.chars().count() == 1 => k.chars().next().unwrap(), k => { println!("wrong: there is no key {k}. There are: letters, Enter Tab Space Escape Backspace"); bad = true; continue } }), now),
            ["move", t] | ["click", t] | ["down", t] | ["up", t] | ["wheel", t, _] | ["drag", t, _] => {
                let Some(a) = at(&mut play, t, now) else { println!("wrong: no node has the id {t}"); bad = true; continue };
                match w[0] {
                    "move" => events = play.hand(&Event::Move(3, a.0, a.1), now),
                    "down" => events = play.hand(&Event::Press(0, a.0, a.1), now),
                    "up" => events = play.hand(&Event::Release(0, a.0, a.1), now),
                    "wheel" => events = play.hand(&Event::Wheel(0.0, if w[2].starts_with('-') { 1.0 } else { -1.0 }, a.0, a.1, false), now),
                    "click" => { events = play.hand(&Event::Press(0, a.0, a.1), now); events.extend(play.hand(&Event::Release(0, a.0, a.1), now)) }
                    _ => {
                        let Some(b) = at(&mut play, w[2], now) else { println!("wrong: no node has the id {}", w[2]); bad = true; continue };
                        events = play.hand(&Event::Press(0, a.0, a.1), now);
                        for n in 1..=8 {
                            let t = n as f32 / 8.0;
                            events.extend(play.hand(&Event::Move(0, a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t), now));
                            step(&mut play, &mut now, 16.0, &mut said, &mut bad);
                        }
                        events.extend(play.hand(&Event::Release(0, b.0, b.1), now));
                    }
                }
            }
            _ => { println!("wrong: \"{line}\" is none of: wait MS, move AT, click AT, down AT, up AT, drag AT AT, wheel AT 1|-1, key K, tree, shot FILE.png. AT is an id or X,Y"); bad = true }
        }
        events.iter().filter(|e| !["pointermove", "drag"].contains(&e["type"].as_str().unwrap_or(""))).for_each(|e| println!("event: {e}"));
        if !events.is_empty() {
            let quiet = if let Host::Program(_) = play.host { 60 } else { 0 };
            std::thread::sleep(Duration::from_millis(quiet));
            step(&mut play, &mut now, 0.0, &mut said, &mut bad);
        }
    }
    drop(play);
    std::process::exit(bad as i32);
}
