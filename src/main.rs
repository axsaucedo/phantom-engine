//! e2d: a general 2D engine for a terminal pane. What an application is, docs/PAGE.md says. This file is the hand, the pace and the pane.
mod draw;
mod glsl;
mod gpu;
mod host;
mod judge;
mod pane;
mod scene;
mod spin;
mod verify;
use draw::Draw;
use host::*;
use pane::{Event, Pane};
use scene::Scene;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const USE: &str = "e2d draws 2D scenes in this pane.
  e2d FILE.js [ARGS...]               a script; saved again, it starts anew
  e2d run PROGRAM [ARGS...]           a program that prints scenes and hears events
  e2d look FILE.js [ARGS...]          looks at it once from all sides: a picture of several moments and panes, hints, and what it costs
  e2d test FILE.js [ARGS...]          the same without a screen: commands on standard input, and a clock of its own
  e2d test run PROGRAM [ARGS...]
  e2d page                            the page that says how to write one
Before the file: --in DIR to start from another folder, --fps N for no more than N pictures a second, --half for half the width and height,
--rest N to rest after N seconds without a hand or news (60), --out FILE.png for the picture of look, --neon to have ph's shader light its neon colour.";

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
    draw: Draw,
    held: Option<Held>,
    /// What was pressed, if anything, and where.
    over: (Option<String>, f32, f32),
    /// Where the link leads that was pressed.
    link: Option<String>,
    told: f32,
    /// A mistake in a handler or a promise. The scene is good, so only a new file takes it away.
    fault: String,
    /// Draw half as many pixels each way, by the word of who started it.
    half: bool,
}

impl Play {
    fn new(args: &[String], size: (u32, u32)) -> Play {
        let fail = |e: String, code| -> ! { eprintln!("{e}"); std::process::exit(code) };
        let draw = Draw::new(size).unwrap_or_else(|e| fail(e, 1));
        let host = match args {
            [a, words @ ..] if a == "run" && !words.is_empty() => Host::Program(Program::new(words).unwrap_or_else(|e| fail(e, 1))),
            [f, more @ ..] if f.ends_with(".js") => {
                if !std::path::Path::new(f).is_file() { fail(format!("there is no file {f}"), 2) }
                Host::Script(Script::new(f, more))
            }
            _ => fail(USE.into(), 2),
        };
        Play { host, scene: Scene::new(), draw, held: None, over: (None, 0.0, 0.0), link: None, told: 0.0, fault: String::new(), half: false }
    }

    /// Of how many pixels of the pane one is drawn, each way.
    fn by(&self) -> u32 {
        if self.half || self.scene.soft { 2 } else { 1 }
    }

    /// The pane has this size now, in pixels and cells. The application hears of it before its next scene is drawn.
    fn sized(&mut self, w: u32, h: u32, cols: u32, rows: u32, now: f32) {
        let by = self.by();
        if let Err(e) = self.draw.resize((w / by, h / by)) { self.scene.wrong = e }
        self.scene.paned(w as f32, h as f32);
        match &mut self.host {
            Host::Script(s) => if let Err(e) = s.sized([w, h, cols, rows], now) { (self.fault, self.scene.wrong) = (e.clone(), e) },
            Host::Program(p) => p.sized([w, h, cols, rows]),
        }
        self.told = self.told.min(now);
    }

    /// Lets the application go on. Whether there is something new to see.
    fn next(&mut self, w: When) -> bool {
        let mut new = false;
        if let Host::Program(_) = self.host && !w.rest && self.scene.fps > 0.0 && w.now - self.told >= 1.0 / self.scene.fps - 0.002 {
            let e = json!({"type": "frame", "t": w.now, "dt": w.now - self.told});
            self.told = w.now;
            self.tell(&e, w.now);
        }
        for _ in 0..4 {
            let got = match &mut self.host { Host::Script(s) => s.next(w), Host::Program(p) => p.next().map(|v| v.map(News::All)) };
            let Some(got) = got else { break };
            new = true;
            let taken = got.and_then(|v| {
                match v { News::All(v) => self.scene.take(&v, w.now, &mut self.draw), News::Some(m, l) => { self.scene.moved(&m); self.scene.change(l, w.now, &mut self.draw) } }.map_err(|e| if let Host::Script(s) = &mut self.host { s.refused(&e) } else { e })
            });
            match taken {
                Ok(()) => {
                    if let Host::Script(s) = &mut self.host && std::mem::take(&mut s.fresh) { self.fault.clear() }
                    self.scene.wrong.clone_from(&self.fault);
                }
                Err(e) => { self.scene.wrong = e; break }
            }
            // A held node stays in the hand, whatever the new scene says of its place.
            if let Some(h) = self.held.as_ref().filter(|h| h.moved) && let Some(i) = self.scene.find(&h.id) {
                let ((x, y), grip) = (self.scene.mouse, h.grip);
                let p = self.scene.inside(i, x, y, w.now, self.draw.size);
                self.scene.place(i, p.0 - grip.0, p.1 - grip.1, w.now, None);
            }
            if let Host::Script(_) = self.host { break }
        }
        if let Some(e) = lost() {
            (self.fault, self.scene.wrong) = (e.clone(), e);
            new = true;
        }
        new
    }

    /// Whether what moves is a glide or a hand, and whether something moves by itself.
    fn moves(&self, now: f32) -> (bool, bool) {
        let (slow, fast) = self.scene.moves(now);
        match &self.host {
            Host::Script(s) => (fast || s.tweens || self.held.is_some(), slow || s.frames),
            Host::Program(_) => (fast || self.held.is_some(), slow || self.scene.fps > 0.0),
        }
    }

    fn tell(&mut self, e: &Value, now: f32) {
        let done = match &mut self.host { Host::Script(s) => s.tell(e, now), Host::Program(p) => p.tell(e) };
        if let Err(e) = done { (self.fault, self.scene.wrong) = (e.clone(), e) }
    }

    fn script(&self) -> bool {
        matches!(self.host, Host::Script(_))
    }

    /// What the hand did at a pixel, told to the application. Gives back what was told, for the tests.
    fn hand(&mut self, e: &Event, now: f32) -> Vec<Value> {
        let mut out = vec![];
        let mut say = |s: &mut Play, v: Value| { s.tell(&v, now); out.push(v) };
        let round = |v: f32| (v * 10.0).round() / 10.0;
        let size = self.draw.size;
        let id = |s: &Scene, x, y| s.hit(x, y, now, size).map(|i| s.nodes[i].id.clone());
        match *e {
            Event::Press(0, x, y) => {
                let w = self.scene.world(x, y, size);
                self.scene.mouse = (x, y);
                let hit = self.scene.hit(x, y, now, size);
                let id = hit.map(|i| self.scene.nodes[i].id.clone());
                // A button on a card is no obstacle to dragging the card by it.
                let grip = hit.and_then(|i| self.scene.round(i).find(|i| self.scene.nodes[*i].drags()));
                self.held = grip.map(|i| {
                    let at = self.scene.stands(i, now);
                    let p = self.scene.inside(i, x, y, now, size);
                    Held { id: self.scene.nodes[i].id.clone(), grip: (p.0 - at.0, p.1 - at.1), from: (x, y), moved: false, home: at }
                });
                self.over = (id.clone(), x, y);
                self.link = hit.and_then(|i| self.scene.link(i, x, y, now, size));
                say(self, json!({"type": "pointerdown", "id": id, "x": round(w.0), "y": round(w.1)}));
            }
            Event::Move(_, x, y) => {
                self.scene.mouse = (x, y);
                let w = self.scene.world(x, y, size);
                if let Some(mut h) = self.held.take() {
                    h.moved |= (x - h.from.0).hypot(y - h.from.1) > 6.0;
                    if h.moved && let Some(i) = self.scene.find(&h.id) {
                        let p = self.scene.inside(i, x, y, now, size);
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
                let w = self.scene.world(x, y, size);
                let hit = id(&self.scene, x, y);
                say(self, json!({"type": "pointerup", "id": hit, "x": round(w.0), "y": round(w.1)}));
                match self.held.take() {
                    Some(h) if h.moved => if let Some(i) = self.scene.find(&h.id) {
                        let at = self.scene.stands(i, now);
                        // What lies under it, so it is out of the way while that is asked.
                        let on = self.scene.hit_but(Some(i), x, y, now, size).map(|i| self.scene.nodes[i].id.clone());
                        // A program says where it is from now on. Until then it goes back.
                        if !self.script() { self.scene.place(i, at.0, at.1, now, Some(h.home)) }
                        say(self, json!({"type": "drop", "id": h.id, "on": on, "x": round(w.0), "y": round(w.1), "nodeX": round(at.0), "nodeY": round(at.1)}));
                    },
                    // What was pressed is meant, also if it has moved on since.
                    _ if (x - self.over.1).hypot(y - self.over.2) <= 6.0 => {
                        let mut e = json!({"type": "click", "id": self.over.0.clone(), "x": round(w.0), "y": round(w.1)});
                        if let Some(to) = self.link.take() { (e["type"], e["link"]) = ("link".into(), to.into()) }
                        say(self, e)
                    }
                    _ => {}
                }
            }
            Event::Wheel(dx, dy, x, y, shift) => {
                let (w, id) = (self.scene.world(x, y, size), id(&self.scene, x, y));
                say(self, json!({"type": "wheel", "id": id, "x": round(w.0), "y": round(w.1), "deltaX": dx, "deltaY": -dy, "shift": shift}));
            }
            Event::Paste(ref text) => say(self, json!({"type": "paste", "text": text})),
            Event::Key(ref key, shift) => say(self, json!({"type": "key", "key": key, "shift": shift})),
            _ => {}
        }
        out
    }

    /// The scene into a picture. A shader that turns out to be too dear is told there.
    fn paint(&mut self, now: f32, out: &mut [u8]) {
        if let Err(e) = self.draw.frame(&self.scene, now, out) && self.scene.wrong.is_empty() { self.scene.wrong = e }
    }
}

fn main() {
    // Compiled code only looks whether it has to stop if JavaScriptCore is told so, which it reads when it begins.
    // SAFETY: there is no other thread yet.
    unsafe { std::env::set_var("JSC_usePollingTraps", "1") };
    // A fault of ours, in whichever thread, ends the program: the terminal is given back first, and what was started ends too.
    std::panic::set_hook(Box::new(|what| {
        pane::leave();
        end_all();
        // Who reads what we print has enough, as head does. That is no fault, and it ends as other programs do then.
        if what.to_string().contains("failed printing to stdout") { std::process::exit(128 + libc::SIGPIPE) }
        eprintln!("e2d has a fault and ends. {what}");
        std::process::exit(101);
    }));
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // What stands behind the file is the application's.
    let own = args.iter().position(|a| a.ends_with(".js") || a == "run").unwrap_or(args.len());
    let theirs = args.split_off(own);
    let fail = |e: String| -> ! { eprintln!("{e}"); std::process::exit(2) };
    let mut flag = |f: &str| { let was = args.len(); args.retain(|a| a != f); args.len() < was };
    // The shader of ph lights its neon colour in rows that have a neon letter.
    let (neon, half) = (flag("--neon"), flag("--half"));
    let mut value = |f: &str| -> Option<String> { let i = args.iter().position(|a| a == f)?; if i + 1 < args.len() { args.drain(i..i + 2).nth(1) } else { eprintln!("{f} needs a value"); std::process::exit(2) } };
    // The folder that files are named from, for who may not change into it.
    if let Some(to) = value("--in") && let Err(e) = std::env::set_current_dir(&to) { fail(format!("{to}: {e}")) }
    let number = |f: &str, v: Option<String>, or: f32| v.map_or(or, |v| v.parse().ok().filter(|n| *n > 0.0).unwrap_or_else(|| fail(format!("{f} needs a number, and has {v}"))));
    let most = number("--fps", value("--fps"), 60.0).clamp(1.0, 60.0);
    let rests = number("--rest", value("--rest"), 60.0);
    let out = value("--out");
    let test = args.first().is_some_and(|a| a == "test");
    let look = args.first().is_some_and(|a| a == "look");
    if test || look { args.remove(0); }
    match (args.first().map(String::as_str), theirs.is_empty()) {
        (Some("page"), true) if !test && !look => return print!("{}", include_str!("../docs/PAGE.md")),
        (Some("--help" | "-h" | "help"), true) => return println!("{USE}"),
        (Some(a), _) => fail(format!("{a} is not known here.\n{USE}")),
        (None, true) => fail(USE.into()),
        _ => {}
    }
    if test { return verify::run(&theirs, None) }
    if let Some(f) = ["--out", "--in"].iter().find(|f| (look || test) && theirs.contains(&f.to_string())) { fail(format!("{f} stands before the file: e2d {f} WHERE look app.js")) }
    if look { return verify::run(&theirs, Some(out.as_deref().unwrap_or("e2d-look.png"))) }
    // Who starts us may have a row of its own for the last line, and keys that lead from there to its other screens: each with its first and last column, and whether it is this screen.
    let floor = std::env::var("FLOOR_ROW").ok().map(|row| {
        let keys = std::env::var("FLOOR_KEYS").unwrap_or("[]".into());
        Floor { row, keys: serde_json::from_str(&keys).unwrap_or_else(|e| fail(format!("FLOOR_KEYS has to be a list of [key, from, to, own]: {e}"))) }
    });
    // An argument that is wrong is said before the terminal is taken.
    let mut play = Play::new(&theirs, (16, 16));
    play.half = half;
    show(play, floor, neon, most, rests);
    end_all();
    std::process::exit(QUIT.get().unwrap_or(0));
}

struct Floor { row: String, keys: Vec<(String, f32, f32, bool)> }

fn show(mut play: Play, floor: Option<Floor>, neon: bool, most: f32, rests: f32) {
    let mut p = Pane::open();
    let (start, mut spent, mut said_wrong, mut said) = (Instant::now(), 0f32, String::new(), String::new());
    let clock = || start.elapsed().as_secs_f32();
    // The last time that a hand or news from outside came, how long all has rested so far, and since when it rests now.
    let (mut touched, mut slept, mut resting) = (0f32, 0f32, None::<f32>);
    // Until when a hand is at work.
    let mut hand = 0f32;
    // The button is down in the row of the Floor, and on which of its keys.
    let mut pressed = None::<Option<usize>>;
    loop {
        let (mut w, h) = p.pixels();
        let (mut cols, rows) = (p.cols.max(1), p.rows.max(2) - 1);
        if neon && cols > 1 { (w, cols) = (w - p.cell.0, cols - 1) }
        let (soft, by) = (play.scene.soft, play.by());
        play.sized(w, h, cols, rows, resting.unwrap_or(clock()) - slept);
        let (w, h) = (play.draw.size.0 as u32, play.draw.size.1 as u32);
        let mut fresh = true;
        // Since when a picture waits for the terminal to have read those before it.
        let mut owed = None::<f32>;
        // What spins: whether something does, the step that is shown, and the round that is kept. And whether the picture that waits is a new one or only a step.
        let (mut spins, mut spun, mut round, mut owes) = (false, 0, None::<spin::Round>, false);
        let tenth = |t: f32| (t * 10.0) as u32;
        'draw: loop {
            let t = clock();
            if resting.is_none() && t - touched > rests { resting = Some(t) }
            let now = resting.unwrap_or(t) - slept;
            let new = play.next(When { now, clock: t, rest: resting.is_some() });
            let last = t;
            if news() {
                touched = t;
                if let Some(r) = resting.take() { slept += t - r }
            }
            if play.scene.soft != soft { break 'draw }
            let other = said_wrong != play.scene.wrong;
            said_wrong.clone_from(&play.scene.wrong);
            let (fast, slow) = if resting.is_some() { (false, false) } else { play.moves(now) };
            // Something moves in the picture, and not only in what the application thinks.
            let (a, b) = play.scene.moves(now);
            let still = play.held.is_none() && (resting.is_some() || !(a || b));
            let changed = owes || new || fresh || other || !still;
            let draw = owed.is_some() || changed || spins && tenth(t) != spun && !round.as_ref().is_some_and(spin::Round::whole);
            if draw && !p.free(1) {
                owed.get_or_insert(t);
                owes = changed;
            } else if draw {
                // A step follows the one before and not the clock, or a slow Mac would leave out the same ones again and again.
                if tenth(t) != spun { play.scene.step += 1 }
                (owed, owes, spun) = (None, false, tenth(t));
                let back = if changed { round.take().map(|r| r.back()) } else { None };
                if changed { spins = !play.scene.spins(now, play.draw.size).is_empty() }
                if spins && still && round.is_none() { round = spin::Round::new(&play.scene.spins(now, play.draw.size), (w, h), (cols, rows)) }
                let began = Instant::now();
                // It lands in the file that the terminal reads.
                let picture = p.room(1, (w * h * 4) as usize);
                play.paint(now, picture);
                if !play.scene.background.solid() { draw::straight(picture) }
                if let Some(r) = &mut round { r.keep(play.scene.step, picture, w) }
                let mut out = p.place(1, w, h, cols, rows) + &back.unwrap_or_default();
                if std::mem::take(&mut fresh) {
                    out = format!("\x1b[2J{out}{}", Pane::places(1, 0, 0, cols, rows));
                    if let Some(f) = &floor { out += &p.row(&f.row) }
                    if neon { (1..=rows).for_each(|r| out += &format!("\x1b[{r};{}H\x1b[38;2;184;44;255m·\x1b[0m", cols + 1)) }
                }
                spent += (began.elapsed().as_secs_f32() * 1000.0 - spent) * 0.1;
                let log: String = LOG.with(|l| { let mut l = l.borrow_mut(); let keep = l.len().saturating_sub(1); l.drain(..keep); l.last().cloned().unwrap_or_default() }).chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
                if floor.is_none() {
                    let foot = play.scene.foot.clone().unwrap_or_else(|| format!("{said} {spent:.1} ms a frame   ctrl-c ends"));
                    out += &p.line(&format!("{foot}   {log}"));
                }
                if let Some(s) = round.as_mut().and_then(|r| r.send(&mut p)) { out += &s }
                p.frame(&out);
            }
            // When to go on: 60 times a second for a hand and what glides, 20 for what moves by itself or what the application asks for, and else
            // when a timer, a file, a command or an event says so.
            let own = if play.scene.fps > 0.0 { play.scene.fps } else { 20.0 };
            let every = |rate: f32| 1.0 / rate.min(most) - 0.0007;
            loop {
                if QUIT.get().is_some() { return }
                let t = clock();
                let pace = if resting.is_some() { None } else if fast || t < hand { Some(every(60.0)) } else if slow { Some(every(own)) } else { None };
                // Until a picture that waits can go, only what happens goes on, and nothing moves.
                let due = if owed.is_some() { None } else { pace.map(|s| last + s) };
                if owed.is_some() && p.free(1) { break }
                if due.is_some_and(|d| t >= d) { break }
                if spins && owed.is_none() && tenth(t) != spun {
                    let Some(r) = round.as_mut().filter(|r| r.whole()) else { break };
                    if let Some(s) = r.letters(play.scene.step + 1, &mut p) { p.frame(&s); play.scene.step += 1 }
                    spun = tenth(t);
                }
                let rest = resting.is_some();
                let ask = match &mut play.host { Host::Script(s) => t - last >= if rest { 0.9 } else { every(60.0) } && s.due(When { now, clock: t, rest }), Host::Program(p) => p.waits() };
                if ask || !rest && t - touched > rests { break }
                // A terminal that is behind is soon done, and one that nobody sees is not.
                let look = if let Some(since) = owed { ((t - since) * 0.2).clamp(0.002, 0.05) } else if play.script() || rest { 0.05 } else { 0.02 };
                let look = if spins { look.min((spun + 1) as f32 / 10.0 - t).max(0.001) } else { look };
                let wait = due.map_or(look, |d| (d - t).clamp(0.0, look));
                let Some((e, _)) = p.next(Duration::from_secs_f32(wait)) else { continue };
                match &e {
                    Event::Key(k, _) if k == "\x03" => return,
                    Event::Gone => return,
                    Event::Resize => break 'draw,
                    _ => {}
                }
                if let Some(Floor { keys, .. }) = &floor {
                    let at = |x: f32| keys.iter().position(|k| (k.1..k.2 + 1.0).contains(&(x / p.cell.0 as f32)));
                    let chosen = match &e {
                        Event::Key(k, shift) if !play.scene.typing => keys.iter().position(|o| o.0 == *k && (!shift || k.len() == 1)).map(Some),
                        Event::Press(0, x, y) if *y >= (rows * p.cell.1) as f32 => { pressed = Some(at(*x)); Some(None) }
                        Event::Release(0, x, y) => pressed.take().map(|k| k.filter(|_| *y >= (rows * p.cell.1) as f32 && at(*x) == k)),
                        _ => None,
                    };
                    if let Some(Some(i)) = chosen && !keys[i].3 { QUIT.set(Some(10 + i as i32)); return }
                    if chosen.is_some() { continue }
                }
                let t = clock();
                touched = t;
                if let Some(r) = resting.take() { slept += t - r }
                if let Event::Move(_, x, y) = e { said = format!("@{x},{y}@") }
                let k = 1.0 / by as f32;
                let e = match e {
                    Event::Press(b, x, y) => Event::Press(b, x * k, y * k),
                    Event::Release(b, x, y) => Event::Release(b, x * k, y * k),
                    Event::Move(b, x, y) => Event::Move(b, x * k, y * k),
                    Event::Wheel(a, b, x, y, c) => Event::Wheel(a, b, x * k, y * k, c),
                    e => e,
                };
                hand = t + 0.3;
                play.hand(&e, t - slept);
                // A key is answered at once and does not wait for the next beat. Those that came together share a picture.
                if matches!(e, Event::Key(..) | Event::Paste(..)) && p.heard_all() { break }
            }
        }
    }
}
