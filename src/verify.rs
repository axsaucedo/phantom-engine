//! e2d test: the same hand and the same scenes as in a pane, without a screen, with a clock that only the commands move.
use crate::host::*;
use crate::judge;
use crate::pane::{Event, NAMES};
use crate::{Host, Play, gpu};
use std::io::BufRead;
use std::time::{Duration, Instant};

/// Prints a line without control characters but tab and line break. Ids, texts and mistakes hold words of the scene, which could drive the terminal.
fn say(line: std::fmt::Arguments) {
    std::println!("{}", line.to_string().chars().filter(|c| !c.is_control() || matches!(c, '\t' | '\n')).collect::<String>())
}

/// Every line of this file goes that way.
macro_rules! println { ($($t:tt)*) => { say(format_args!($($t)*)) } }

/// A cell of the terminal in pixels, as on the screen this is made for.
const CELL: (u32, u32) = (16, 33);
/// The picture that a test begins with has the shape of a stage that nobody has given a size, and is as large as in a full tab.
const SIZE: (u32, u32) = (2352, 1470);
/// Room for the largest pane there is.
const ROOM: usize = 6400 * 4000 * 4;
const HELP: &str = "wait MS | click AT | drag AT AT | down AT | move AT | up AT | wheel AT 1|-1 | key K | paste TEXT | size 100x30 | look FILE.png | sheet FILE.png [MS...] | sizes FILE.png | shot FILE.png | zoom AT FILE.png | changes [MS] | hints | find WORD | js CODE | texts | tree | time | expect ... | write FILE TEXT | set FILE PATH JSON | copy FILE FILE | remove FILE. AT is an id or X,Y. What expect knows: ID | no ID | text WORDS | no text WORDS | ID FIELD VALUE | ID at X,Y [WITHIN] | ID moves MS | ID still MS | picture moves MS | picture still MS | rest | no hints";

/// What each node is and where, by its id.
type Seen = std::collections::BTreeMap<String, (&'static str, (f32, f32), serde_json::Map<String, serde_json::Value>)>;

struct Test {
    play: Play,
    now: f32,
    bad: bool,
    said: String,
    room: &'static mut [u8],
}

/// Works an application by the commands on standard input, or with a file to look into, looks at it once from all sides.
pub fn run(args: &[String], look: Option<&str>) {
    // Whoever ends a test wants its programs to end too.
    extern "C" fn over(s: libc::c_int) {
        end_all();
        // SAFETY: ends the process at once, which a handler may do.
        unsafe { libc::_exit(128 + s) }
    }
    // SAFETY: the handler only does what a handler may.
    unsafe { for s in [libc::SIGHUP, libc::SIGTERM, libc::SIGINT, libc::SIGQUIT] { libc::signal(s, over as *const () as libc::sighandler_t); } }
    let mut t = Test { play: Play::new(args, SIZE), now: 0.0, bad: false, said: String::new(), room: gpu::page(ROOM) };
    t.play.sized(SIZE.0, SIZE.1, SIZE.0 / CELL.0, SIZE.1 / CELL.1, 0.0);
    let first = Instant::now();
    t.step(0.0);
    while t.play.scene.nodes.is_empty() && t.play.scene.wrong.is_empty() && first.elapsed() < Duration::from_secs(6) { t.step(0.0) }
    match look {
        Some(file) => { t.look(file); }
        None => for line in std::io::stdin().lock().lines().map_while(Result::ok) { t.command(&line) },
    }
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
        if let Some(c) = QUIT.take() { println!("quit: {c}") }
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
        self.play.scene.step = (self.now * 10.0 + 0.001) as u32;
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

    fn done(&mut self, r: Result<(), String>) {
        match r { Ok(()) => self.step(0.0), Err(e) => self.wrong(&e) }
    }

    fn paint(&mut self) -> usize {
        let long = self.play.draw.size.0 as usize * self.play.draw.size.1 as usize * 4;
        self.play.paint(self.now, &mut self.room[..long]);
        self.tell();
        long
    }

    fn picture(&mut self) -> skia_safe::Image {
        let long = self.paint();
        judge::image(&self.room[..long], self.play.draw.size).expect("a picture of these pixels")
    }

    fn keep(&mut self, i: &skia_safe::Image, file: &str) {
        let done = i.encode(None, skia_safe::EncodedImageFormat::PNG, None).ok_or("the picture cannot be written as PNG".to_string()).and_then(|b| std::fs::write(file, b.as_bytes()).map_err(|e| format!("{file}: {e}")));
        match done { Ok(()) => println!("picture: {file} ({} by {})", i.width(), i.height()), Err(e) => self.wrong(&e) }
    }

    fn sheet(&mut self, tiles: &[(String, skia_safe::Image)], across: usize, file: &str) {
        match judge::sheet(tiles, across, 1500) { Some(i) => self.keep(&i, file), None => self.wrong("the sheet cannot be made") }
    }

    fn moments(&mut self, at: &[f32]) -> Vec<(String, skia_safe::Image)> {
        let begun = self.now;
        at.iter().map(|ms| {
            self.step((begun + ms / 1000.0 - self.now).max(0.0) * 1000.0);
            (format!("{:.2} s", self.now), self.picture())
        }).collect()
    }

    /// Another pane, with the time that a glide takes.
    fn pane(&mut self, (cols, rows): (u32, u32)) {
        let (w, h) = (cols * CELL.0, rows.max(2) * CELL.1 - CELL.1);
        if w as usize * h as usize * 4 > ROOM || cols == 0 { return self.wrong(&format!("a pane of {cols}x{rows} cells is larger than any screen")) }
        self.pixels((w as i32, h as i32));
    }

    fn pixels(&mut self, (w, h): (i32, i32)) {
        self.play.sized(w as u32, h as u32, w as u32 / CELL.0, h as u32 / CELL.1, self.now);
        self.step(400.0);
    }

    fn size(&mut self, s: &str) {
        match s.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))) {
            Some(p) => self.pane(p),
            None => self.wrong("a size is that of a pane in cells, such as 100x30"),
        }
    }

    fn sizes(&mut self) -> Vec<(String, skia_safe::Image)> {
        let was = self.play.draw.size;
        let out = judge::PANES.iter().map(|p| { self.pane(*p); (format!("{}x{} cells", p.0, p.1), self.picture()) }).collect();
        self.pixels(was);
        out
    }

    fn hints(&mut self) -> Vec<String> {
        let long = self.paint();
        // A scene that stopped half way has faults that only follow from that.
        if !self.play.scene.wrong.is_empty() { return vec![] }
        judge::hints(&self.play.scene, self.now, self.play.draw.size, &self.room[..long])
    }

    /// All that one wants to know after a change, in one picture and a few lines.
    fn look(&mut self, file: &str) {
        let mut tiles = self.moments(&[0.0, 500.0, 2000.0]);
        let was @ (w, h) = self.play.draw.size;
        println!("scene: {} nodes on a stage of {:.0} by {:.0}, in a pane of {} by {} pixels", self.play.scene.nodes.len(), self.play.scene.size.0, self.play.scene.size.1, w, h);
        let mut said: Vec<(String, Vec<String>)> = vec![("".into(), self.hints())];
        self.command("time");
        for p in &judge::PANES[1..4] {
            self.pane(*p);
            tiles.push((format!("{}x{} cells", p.0, p.1), self.picture()));
            said.push((format!("in {}x{} cells: ", p.0, p.1), self.hints()));
        }
        self.pixels(was);
        let mut any = false;
        // What was said of one pane is not said again of the others, where only its numbers differ.
        let mut known = std::collections::HashSet::new();
        for (place, hints) in &said {
            let new: Vec<_> = hints.iter().filter(|h| known.insert(if h.matches(": ").count() > 1 { h.rsplit_once(": ").unwrap().0 } else { h.as_str() })).collect();
            for h in new.iter().take(8) { println!("hint: {place}{h}"); any = true }
            if new.len() > 8 { println!("hint: {place}{} more, which the command hints of e2d test tells", new.len() - 8) }
        }
        if !any { println!("hints: none") }
        // At rest nothing should be drawn. What moves by itself without being seen costs the same as what is seen.
        let (a, b) = self.play.moves(self.now);
        if a || b {
            let long = self.paint();
            let before = self.room[..long].to_vec();
            self.step(700.0);
            self.paint();
            let same = judge::differs(&before, &self.room[..long], w as usize).0;
            println!("motion: {}", if same < 0.002 { "it asks for pictures all the time, though nothing in them moves".into() } else { format!("{same:.1}% of the picture changes in 0.7 s without a hand") });
        } else { println!("motion: at rest, which costs nothing") }
        self.sheet(&tiles, 3, file);
    }

    fn find(&mut self, word: &str) {
        let (s, now, size) = (&self.play.scene, self.now, self.play.draw.size);
        let low = word.to_lowercase();
        let mut n = 0;
        for a in judge::seen(s, now, size).iter().filter(|a| a.id.to_lowercase().contains(&low) || a.kind == low || a.text.to_lowercase().contains(&low)) {
            n += 1;
            if n > 40 { continue }
            let ((x, y), (u, v)) = (s.world(a.area.left, a.area.top, size), s.world(a.area.right, a.area.bottom, size));
            println!("{} {} from {x:.0},{y:.0} to {u:.0},{v:.0} on the stage{}{}", a.kind, a.id, if a.alpha < 0.99 { format!(", alpha {:.2}", a.alpha) } else { String::new() }, if a.text.is_empty() { String::new() } else { format!(" \"{}\"", a.text.chars().take(60).collect::<String>()) });
        }
        if n > 40 { println!("and {} more", n - 40) }
        if n == 0 { println!("nothing that is seen has {word} in its id, type or text") }
    }

    /// What is another in a while: nodes that came, went or have other fields, and how much of the picture.
    fn changes(&mut self, ms: f32) {
        let keep = |t: &Test| -> Seen { t.play.scene.nodes.iter().enumerate().map(|(i, n)| (n.id.clone(), (n.kind(), t.play.scene.stands(i, t.now), n.v.clone()))).collect() };
        let long = self.paint();
        let (before, was) = (self.room[..long].to_vec(), keep(self));
        self.step(ms);
        self.paint();
        let is = keep(self);
        let mut lines = vec![];
        for (id, (kind, at, v)) in &is {
            let Some((_, old, w)) = was.get(id) else { lines.push(format!("new: {kind} {id} at {:.0},{:.0}", at.0, at.1)); continue };
            let mut parts = vec![];
            if (at.0 - old.0).abs() + (at.1 - old.1).abs() > 0.05 { parts.push(format!("from {:.0},{:.0} to {:.0},{:.0}", old.0, old.1, at.0, at.1)) }
            let cut = |v: Option<&serde_json::Value>| v.map_or("nothing".into(), |v| v.to_string().chars().take(40).collect::<String>());
            for k in v.keys().chain(w.keys().filter(|k| !v.contains_key(*k))).filter(|k| !["x", "y", "code"].contains(&k.as_str()) && v.get(*k) != w.get(*k)) { parts.push(format!("{k} {} -> {}", cut(w.get(k)), cut(v.get(k)))) }
            if !parts.is_empty() { lines.push(format!("{kind} {id}: {}", parts.join(", "))) }
        }
        lines.extend(was.iter().filter(|(id, _)| !is.contains_key(*id)).map(|(id, w)| format!("gone: {} {id}", w.0)));
        lines.iter().take(30).for_each(|l| println!("change: {l}"));
        if lines.len() > 30 { println!("change: {} nodes more", lines.len() - 30) }
        let (part, place) = judge::differs(&before, &self.room[..long], self.play.draw.size.0 as usize);
        let size = self.play.draw.size;
        match place {
            Some(r) => { let ((a, b), (c, d)) = (self.play.scene.world(r.left, r.top, size), self.play.scene.world(r.right, r.bottom, size)); println!("changes: {} nodes, and {part:.1}% of the picture, all of it from {a:.0},{b:.0} to {c:.0},{d:.0}", lines.len()) }
            None => println!("changes: {} nodes, and nothing in the picture", lines.len()),
        }
    }

    /// One thing that must be so. It says "ok", or what is there in its place.
    fn expect(&mut self, w: &[&str]) {
        let line = w.join(" ");
        let now = self.now;
        let answer: Result<(), String> = match w {
            [] => Err(format!("says what must be so: {HELP}")),
            ["no", "hints"] => { let h = self.hints(); if h.is_empty() { Ok(()) } else { Err(format!("{} hints: {}", h.len(), h.join("; "))) } }
            ["rest"] => {
                // A glide may still end, and what a moment before asked for.
                self.step(1000.0);
                let (a, b) = self.play.moves(self.now);
                if a || b { Err("it still moves, or asks for frames".into()) } else { Ok(()) }
            }
            ["no", "text", more @ ..] => { let t = more.join(" "); if self.says(&t).is_some() { Err("it is there".into()) } else { Ok(()) } }
            ["text", more @ ..] => {
                let t = more.join(" ");
                if self.says(&t).is_some() { Ok(()) } else { Err(format!("there is: {}", judge::seen(&self.play.scene, now, self.play.draw.size).iter().filter(|n| n.kind == "text").map(|n| format!("\"{}\"", n.text)).collect::<Vec<_>>().join(" ").chars().take(500).collect::<String>())) }
            }
            ["no", id] => if self.there(id) { Err("it is there".into()) } else { Ok(()) },
            ["picture", how @ ("moves" | "still"), ms] if ms.parse::<f32>().is_ok() => {
                let long = self.paint();
                let before = self.room[..long].to_vec();
                self.step(ms.parse().unwrap());
                self.paint();
                let part = judge::differs(&before, &self.room[..long], self.play.draw.size.0 as usize).0;
                if (part > 0.002) == (*how == "moves") { Ok(()) } else { Err(format!("{part:.2}% of the picture changes")) }
            }
            [id, ..] if self.play.scene.find(id).is_none() => {
                let near: Vec<&str> = self.play.scene.nodes.iter().map(|n| n.id.as_str()).filter(|i| !i.starts_with('~')).take(30).collect();
                Err(format!("no node has the id {id}. There are: {}", near.join(" ")))
            }
            [id] => if self.there(id) { Ok(()) } else { Err("it is in the scene, but nobody can see it".into()) },
            [id, how @ ("moves" | "still"), ms] if ms.parse::<f32>().is_ok() => {
                let a = self.play.scene.middle(id, now, self.play.draw.size);
                self.step(ms.parse().unwrap());
                let b = self.play.scene.middle(id, self.now, self.play.draw.size);
                let far = match (a, b) { (Some(a), Some(b)) => (a.0 - b.0).hypot(a.1 - b.1), _ => 0.0 };
                if (far > 1.0) == (*how == "moves") { Ok(()) } else { Err(format!("it goes {far:.1} pixels")) }
            }
            [id, "at", place, more @ ..] => {
                let i = self.play.scene.find(id).unwrap();
                let (is, d) = (self.play.scene.stands(i, now), more.first().and_then(|m| m.parse().ok()).unwrap_or(1.0f32));
                match place.split_once(',').and_then(|(x, y)| Some((x.parse::<f32>().ok()?, y.parse::<f32>().ok()?))) {
                    Some(p) if (p.0 - is.0).abs() <= d && (p.1 - is.1).abs() <= d => Ok(()),
                    Some(_) => Err(format!("it stands at {:.1},{:.1}", is.0, is.1)),
                    None => Err("a place is X,Y".into()),
                }
            }
            [id, field, more @ ..] if !more.is_empty() => {
                let i = self.play.scene.find(id).unwrap();
                let want = more.join(" ");
                match self.play.scene.nodes[i].v.get(*field) {
                    None => Err(format!("it has no {field}")),
                    Some(v) => {
                        let same = match v { serde_json::Value::String(s) => *s == want, serde_json::Value::Number(n) => want.parse::<f64>().is_ok_and(|w| (n.as_f64().unwrap_or(f64::NAN) - w).abs() <= 0.01f64.max(w.abs() * 1e-3)), v => serde_json::from_str::<serde_json::Value>(&want).is_ok_and(|w| w == *v) };
                        if same { Ok(()) } else { Err(format!("{field} is {}", v.to_string().chars().take(200).collect::<String>())) }
                    }
                }
            }
            _ => Err(format!("this cannot be asked. {HELP}")),
        };
        match answer { Ok(()) => println!("ok: {line}"), Err(e) => self.wrong(&format!("expected {line}, but {e}")) }
    }

    fn there(&self, id: &str) -> bool {
        let Some(i) = self.play.scene.find(id) else { return false };
        // A group is seen when something in it is.
        judge::seen(&self.play.scene, self.now, self.play.draw.size).iter().any(|n| self.play.scene.round(n.i).any(|u| u == i))
    }

    fn says(&self, t: &str) -> Option<String> {
        judge::seen(&self.play.scene, self.now, self.play.draw.size).into_iter().find(|n| n.kind == "text" && n.text.contains(t)).map(|n| n.id)
    }

    fn command(&mut self, line: &str) {
        let all = judge::words(line);
        let w: Vec<&str> = all.iter().map(String::as_str).collect();
        let now = self.now;
        let mut events = vec![];
        match w[..] {
            [] => return,
            [c, ..] if c.starts_with('#') => return,
            ["look", file] => return self.look(file),
            ["sheet", file, ref more @ ..] => {
                let at: Vec<f32> = if more.is_empty() { vec![0.0, 200.0, 500.0, 1000.0, 2000.0, 4000.0] } else { more.iter().filter_map(|m| m.parse().ok()).filter(|m| (0.0..1e7).contains(m)).collect() };
                if at.is_empty() { return self.wrong("the moments of a sheet are milliseconds from now: sheet FILE.png 0 200 1000") }
                let tiles = self.moments(&at);
                return self.sheet(&tiles, 3, file);
            }
            ["sizes", file] => { let tiles = self.sizes(); return self.sheet(&tiles, 3, file) }
            ["zoom", at, file] => {
                let Some(p) = self.at(at) else { return };
                let i = self.picture();
                // 500 by 320 pixels round it, at their full size.
                let (w, h) = (500.min(i.width()), 320.min(i.height()));
                let from = skia_safe::IRect::from_xywh((p.0 as i32 - w / 2).clamp(0, i.width() - w), (p.1 as i32 - h / 2).clamp(0, i.height() - h), w, h);
                match i.make_subset(None, from, skia_safe::image::RequiredProperties::default()) { Some(i) => self.keep(&i, file), None => self.wrong("nothing to zoom at") }
                return;
            }
            ["size", s] => return self.size(s),
            ["hints"] => {
                let all = self.hints();
                all.iter().for_each(|h| println!("hint: {h}"));
                if all.is_empty() { println!("hints: none") }
                return;
            }
            ["texts"] => {
                for n in judge::seen(&self.play.scene, now, self.play.draw.size).iter().filter(|n| n.kind == "text") { println!("{} \"{}\"", n.id, n.text.replace('\n', "\\n")) }
                return;
            }
            ["find", word] => return self.find(word),
            ["js", _, ..] => {
                let Host::Script(s) = &mut self.play.host else { return self.wrong("js asks an application in JavaScript, and this is a program of its own") };
                match s.ask(rest(line, 1)) { Ok(s) => println!("js: {s}"), Err(e) => self.wrong(&e) }
                return self.step(0.0)
            }
            ["changes"] => return self.changes(1000.0),
            ["changes", ms] if ms.parse::<f32>().is_ok_and(|m| (0.0..1e7).contains(&m)) => return self.changes(ms.parse().unwrap()),
            ["expect", ref what @ ..] => return self.expect(what),
            ["write", file, ..] => return self.done(std::fs::write(file, rest(line, 2)).map_err(|e| format!("{file}: {e}"))),
            ["copy", from, to] => return self.done(std::fs::copy(from, to).map(|_| ()).map_err(|e| format!("{from}: {e}"))),
            ["remove", file] => return self.done(std::fs::remove_file(file).map_err(|e| format!("{file}: {e}"))),
            ["set", file, path, _, ..] => return self.done(set(file, path, rest(line, 3))),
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
                self.play.paint(now, &mut self.room[..self.play.draw.size.0 as usize * self.play.draw.size.1 as usize * 4]);
                self.tell();
                match save(&self.room[..self.play.draw.size.0 as usize * self.play.draw.size.1 as usize * 4], self.play.draw.size, file) { Ok(()) => println!("shot: {file}"), Err(e) => self.wrong(&e) }
            }
            ["time"] => {
                // Sixty frames, with what the application does in them.
                let (mut whole, mut own) = (0f32, 0f32);
                for _ in 0..60 {
                    let a = Instant::now();
                    self.now += 1.0 / 60.0;
                    self.moment();
                    let b = Instant::now();
                    self.play.paint(self.now, &mut self.room[..self.play.draw.size.0 as usize * self.play.draw.size.1 as usize * 4]);
                    own += (b - a).as_secs_f32() * 1000.0 / 60.0;
                    whole += a.elapsed().as_secs_f32() * 1000.0 / 60.0;
                }
                self.tell();
                println!("time: {whole:.1} ms a frame, {own:.1} of them for the application and its scene");
            }
            ["key", k] => {
                let (k, shift) = k.strip_prefix("Shift+").map_or((k, false), |k| (k, true));
                // As a terminal sends it: one letter below the space. These four are something else there.
                let ctrl = k.strip_prefix("Ctrl+").and_then(|c| c.parse::<char>().ok()).filter(char::is_ascii_alphabetic).map(|c| c.to_ascii_uppercase());
                if let Some(c) = ctrl.filter(|c| "CHIM".contains(*c)) { return self.wrong(&format!("Ctrl+{c} reaches no application: ctrl-c ends it, and a terminal sends Ctrl+H, Ctrl+I and Ctrl+M as Backspace, Tab and Enter")) }
                let low = ctrl.map(|c| ((c as u8 & 31) as char).to_string());
                let k = low.as_deref().unwrap_or(k);
                if k.chars().count() == 1 || NAMES.iter().any(|n| n.0 == k) { events = self.play.hand(&Event::Key(k.into(), shift || k.chars().count() == 1 && k.chars().any(char::is_uppercase)), now) }
                else { self.wrong(&format!("there is no key {k}. There are: letters, {}, Shift+ before one and Ctrl+ before a letter", NAMES.map(|n| n.0).join(" "))) }
            }
            // One space ends the word paste, and all others are the text's own.
            ["paste", ..] => events = self.play.hand(&Event::Paste(line.trim_start().split_once(char::is_whitespace).map_or("", |l| l.1).replace("\\n", "\n")), now),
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
            _ => return self.wrong(&format!("\"{line}\" is no command. There are: {HELP}")),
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

/// What stands behind so many words of a line, as it is, since JSON has quotes of its own.
fn rest(line: &str, words: usize) -> &str {
    (0..words).fold(line.trim(), |l, _| l.split_once(char::is_whitespace).map_or("", |l| l.1.trim_start()))
}

/// Changes one value in a JSON file: gauges.0.value. What is missing on the way is made.
fn set(file: &str, path: &str, json: &str) -> Result<(), String> {
    use serde_json::Value;
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let mut all: Value = serde_json::from_str(&text).map_err(|e| format!("{file} is no JSON: {e}"))?;
    let mut at = &mut all;
    for k in path.split('.') {
        at = match at {
            Value::Array(a) => { let n = a.len(); a.get_mut(k.parse::<usize>().map_err(|_| format!("{k} in {path} is no number of a list"))?).ok_or(format!("the list has {n}, and {path} asks for {k}"))? }
            Value::Object(o) => o.entry(k).or_insert(Value::Null),
            other => { *other = serde_json::json!({}); other.as_object_mut().unwrap().entry(k).or_insert(Value::Null) }
        };
    }
    // A word that is no JSON is a text.
    *at = serde_json::from_str(json).unwrap_or_else(|_| json.into());
    // As a good program does it: nobody reads half a file.
    let new = format!("{file}.new");
    // A link of that name, in a folder of a stranger, would be written through.
    let _ = std::fs::remove_file(&new);
    std::fs::write(&new, serde_json::to_string_pretty(&all).unwrap()).and_then(|_| std::fs::rename(&new, file)).map_err(|e| format!("{file}: {e}"))
}
