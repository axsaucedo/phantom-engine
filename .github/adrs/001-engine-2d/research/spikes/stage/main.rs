//! Round 2, question 1. One runtime under two ways to write an application:
//!   stage scene FILE.json          a scene file with data beside it (way A)
//!   stage run PROGRAM ARGS...      a program that prints scenes and hears events (way B); --watch FILE before it starts it anew when FILE changes, --every SECONDS tells it the time so that it can look at files
//!   stage test scene|run ...       the same without a screen: commands on standard input, answers on standard output
#[path = "../shared/canvas.rs"]
mod canvas;
#[path = "../shared/cheap.rs"]
mod cheap;
mod file;
#[path = "../shared/ink.rs"]
mod ink;
#[path = "../shared/pane.rs"]
mod pane;
mod tree;
mod view;
use ink::Ink;
use pane::*;
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};
use view::Stage;

enum Source {
    File(file::SceneFile),
    Program { every: Option<Duration>, last: Instant, words: Vec<String>, watch: Option<String>, stamp: Option<std::time::SystemTime>, child: Option<Child>, heard: Receiver<Result<Value, String>> },
}

fn start(words: &[String]) -> (Option<Child>, Receiver<Result<Value, String>>) {
    let (send, heard) = channel();
    let mut child = match Command::new(&words[0]).args(&words[1..]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
        Ok(c) => c,
        Err(e) => {
            let _ = send.send(Err(format!("{} does not start: {e}", words[0])));
            return (None, heard);
        }
    };
    let (out, err) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    std::thread::spawn(move || {
        let said = std::thread::spawn(move || {
            let all: Vec<String> = BufReader::new(err).lines().map_while(Result::ok).collect();
            all[all.len().saturating_sub(6)..].join(" | ")
        });
        for (n, line) in BufReader::new(out).lines().map_while(Result::ok).enumerate().filter(|l| !l.1.trim().is_empty()) {
            let scene = serde_json::from_str(&line).map_err(|e| format!("line {} that the program printed is not JSON: {e}: {}", n + 1, line.chars().take(80).collect::<String>()));
            if send.send(scene).is_err() {
                return;
            }
        }
        let said = said.join().unwrap_or_default();
        let _ = send.send(Err(format!("the program has ended. {said}")));
    });
    (Some(child), heard)
}

impl Source {
    fn new(args: &[String]) -> Source {
        let usage = || -> ! {
            eprintln!("stage scene FILE.json | stage run [--watch FILE] [--every SECONDS] PROGRAM ARGS... | stage test scene|run ...");
            std::process::exit(2)
        };
        match args.first().map(String::as_str) {
            Some("scene") if args.len() == 2 => Source::File(file::SceneFile::new(&args[1])),
            Some("run") if args.len() > 1 => {
                let (mut watch, mut every, mut words) = (None, None, &args[1..]);
                while words.len() > 2 && words[0].starts_with("--") {
                    match words[0].as_str() {
                        "--watch" => watch = Some(words[1].clone()),
                        "--every" => every = Some(Duration::from_secs_f32(words[1].parse::<f32>().ok().filter(|s| *s >= 0.05).unwrap_or_else(|| usage()))),
                        _ => usage(),
                    }
                    words = &words[2..];
                }
                let (child, heard) = start(words);
                let mut s = Source::Program { every, last: Instant::now(), words: words.to_vec(), watch, stamp: None, child, heard };
                s.changed();
                s
            }
            _ => usage(),
        }
    }

    fn changed(&mut self) -> bool {
        let Source::Program { watch: Some(f), stamp, .. } = self else { return false };
        let now = std::fs::metadata(f).and_then(|m| m.modified()).ok();
        let new = now.is_some() && now != *stamp;
        *stamp = now.or(*stamp);
        new
    }

    fn end(&mut self) {
        if let Source::Program { child: Some(c), .. } = self {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    fn next(&mut self) -> Option<Result<Value, String>> {
        if self.changed() {
            self.end();
            if let Source::Program { words, child, heard, .. } = self {
                (*child, *heard) = start(words);
            }
        }
        if let Source::Program { every: Some(e), last, .. } = self
            && last.elapsed() >= *e
        {
            *last = Instant::now();
            let _ = self.tell(&serde_json::json!({"event": "tick"}));
        }
        match self {
            Source::File(f) => f.look(),
            Source::Program { heard, .. } => heard.try_recv().ok(),
        }
    }

    fn tell(&mut self, e: &Value) -> Result<(), String> {
        match self {
            Source::File(f) => f.event(e),
            Source::Program { child: Some(c), .. } => {
                // One that has ended is told of elsewhere.
                let _ = c.stdin.as_mut().map(|i| writeln!(i, "{e}").and_then(|_| i.flush()));
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

fn take(stage: &mut Stage, source: &mut Source) -> bool {
    let mut new = false;
    while let Some(s) = source.next() {
        match s {
            Ok(v) => stage.take(&v, Instant::now()),
            Err(e) => stage.wrong = e,
        }
        new = true;
    }
    new
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "test") {
        return test(&args[1..]);
    }
    let mut source = Source::new(&args);
    let mut p = Pane::open();
    let (w, h) = p.pixels();
    let mut stage = Stage::new(w, h);
    let mut touched = Instant::now();
    loop {
        let (w, h) = p.pixels();
        let (cols, rows) = (p.cols, p.rows - 1);
        let mut cheap = cheap::Cheap::new(w, h, p.cell);
        let mut all = vec![0u8; (w * h * 4) as usize];
        stage.resize(w, h, Instant::now());
        let (mut fresh, mut said) = (true, String::new());
        'draw: loop {
            if take(&mut stage, &mut source) {
                touched = Instant::now();
            }
            let now = Instant::now();
            // Only what changed is drawn, and the whole picture is sent: that costs ph least.
            let parts = cheap.draw(&stage.items(now));
            let mut out = String::new();
            if !parts.is_empty() {
                parts.iter().for_each(|part| cheap::put(&mut all, w, p.cell, part));
                out = p.picture(1, &all, w, h, cols, rows);
            }
            if fresh {
                out = format!("\x1b[2J{out}{}", Pane::places(1, 0, 0, cols, rows));
                fresh = false;
            }
            if !out.is_empty() {
                out += &p.line(&format!("{said} drag the ground, wheel zooms, ctrl-f fits, ctrl-c ends"));
                p.frame(&out);
            }
            let glides = stage.moves(now);
            // A light that nobody touched for two minutes rests.
            let lights = stage.lively() && now.saturating_duration_since(touched) < Duration::from_secs(120);
            let beat = if glides { Some(16) } else if lights { Some(50) } else { None }.map(|ms| now + Duration::from_millis(ms));
            let mut heard = false;
            loop {
                let until = if heard { now + Duration::from_millis(9) } else { beat.unwrap_or(now + Duration::from_secs(3600)) };
                let left = until.saturating_duration_since(Instant::now());
                // At rest nothing is drawn, but a new scene is looked for.
                let got = p.next(left.min(Duration::from_millis(30)));
                let Some((e, at)) = got else {
                    if take(&mut stage, &mut source) {
                        touched = Instant::now();
                        break;
                    }
                    if Instant::now() >= until { break } else { continue }
                };
                (heard, touched) = (true, at);
                match e {
                    Event::Key('\x03') | Event::Gone => return source.end(),
                    Event::Key('\x06') => stage.fit(at),
                    Event::Resize => break 'draw,
                    _ => {}
                }
                if let Event::Move(0, x, y) = e {
                    said = format!("@{x},{y}@");
                }
                if let Some(v) = stage.event(&e, at)
                    && let Err(e) = source.tell(&v)
                {
                    stage.wrong = e;
                }
            }
        }
    }
}

/// Works the same stage by the same hand as in a pane, for whoever has no screen.
fn test(args: &[String]) {
    let mut source = Source::new(args);
    let mut stage = Stage::new(2352, 1518);
    let mut bad = false;
    let mut said = String::new();
    // Until nothing new has come for a while, or the time is up.
    let mut settle = |stage: &mut Stage, source: &mut Source, ms: u64| {
        let (start, mut last) = (Instant::now(), Instant::now());
        while start.elapsed() < Duration::from_millis(ms.max(5000)) && last.elapsed() < Duration::from_millis(ms) {
            if take(stage, source) {
                last = Instant::now();
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        if !stage.wrong.is_empty() && stage.wrong != said {
            println!("wrong: {}", stage.wrong);
        }
        said = stage.wrong.clone();
        !stage.wrong.is_empty()
    };
    let first = Instant::now();
    while stage.parts.is_empty() && stage.wrong.is_empty() && first.elapsed() < Duration::from_secs(5) {
        take(&mut stage, &mut source);
        std::thread::sleep(Duration::from_millis(5));
    }
    if stage.parts.is_empty() && stage.wrong.is_empty() {
        println!("wrong: no scene came in 5 seconds. A program must print one at the start and flush it");
        bad = true;
    }
    bad |= settle(&mut stage, &mut source, 300);
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let words: Vec<&str> = line.split_whitespace().collect();
        let hand = |stage: &mut Stage, source: &mut Source, e: Event| -> Option<String> {
            let v = stage.event(&e, Instant::now())?;
            println!("event: {v}");
            if let Err(e) = source.tell(&v) {
                stage.wrong = e;
            }
            v["id"].as_str().map(String::from)
        };
        let mut wait = 300;
        match words[..] {
            [] => continue,
            ["wait", ms] => {
                let end = Instant::now() + Duration::from_millis(ms.parse().unwrap_or(300));
                while Instant::now() < end {
                    take(&mut stage, &mut source);
                    std::thread::sleep(Duration::from_millis(5));
                }
                wait = 1;
            }
            ["tree"] => {
                for p in &stage.parts {
                    let deep = std::iter::successors(p.inside, |i| stage.parts[*i].inside).count();
                    let more: Vec<String> = p.v.iter().filter(|(k, _)| !["id", "kind"].contains(&k.as_str())).map(|(k, v)| format!("{k}={v}")).collect();
                    println!("{}{} {} at {:.0},{:.0} size {:.0}x{:.0} {}", "  ".repeat(deep), p.kind, p.id, p.x, p.y, p.w, p.h, more.join(" "));
                }
            }
            ["shot", file] => {
                let mut ink = Ink::new(2352, 1518);
                ink.show(&stage.items(Instant::now()));
                match ink.map.save_png(file) {
                    Ok(_) => println!("shot: {file}"),
                    Err(e) => println!("wrong: {e}"),
                }
            }
            ["key", k] => {
                hand(&mut stage, &mut source, Event::Key(match k { "Enter" => '\r', "Tab" => '\t', "Space" => ' ', k => k.chars().next().unwrap() }));
            }
            ["click", id] | ["drag", id, _] => {
                let now = Instant::now();
                let to = words.get(2).copied();
                // The corner of the window is always empty ground.
                let end = if to == Some("nothing") { Some((2.0, 2.0)) } else { stage.middle(to.unwrap_or(id), now) };
                let (Some(a), Some(b)) = (stage.middle(id, now), end) else {
                    println!("wrong: no part has the id {id}{}", to.map_or(String::new(), |t| format!(" or {t}")));
                    bad = true;
                    continue;
                };
                hand(&mut stage, &mut source, Event::Press(0, a.0, a.1));
                let held = stage.canvas.holds().map(|i| stage.parts[i].id.clone());
                if to.is_some() && held.as_deref() != Some(id) {
                    println!("wrong: a press on {id} takes hold of {}. A part needs \"drag\" to be true, and no other such part over its middle", held.as_deref().unwrap_or("nothing"));
                    bad = true;
                }
                if to.is_some() {
                    for n in 1..=8 {
                        let t = n as f32 / 8.0;
                        hand(&mut stage, &mut source, Event::Move(0, a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
                        std::thread::sleep(Duration::from_millis(16));
                    }
                }
                if hand(&mut stage, &mut source, Event::Release(0, b.0, b.1)).as_deref() != Some(id) {
                    println!("no event: {id} does not hear of it. For a click it needs \"click\" to be true, for a drag \"drag\", and no other such part over its middle");
                }
            }
            _ => {
                println!("wrong: \"{line}\" is none of: click ID, drag ID ID, drag ID nothing, key K, wait MS, tree, shot FILE.png");
                bad = true;
            }
        }
        bad |= settle(&mut stage, &mut source, wait);
    }
    source.end();
    std::process::exit(bad as i32);
}
