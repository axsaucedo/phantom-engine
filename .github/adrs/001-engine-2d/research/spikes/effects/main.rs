//! What an effect costs, by each of three routes: 1 the processor, 2 a last pass on the graphics card, 3 all on the card.
//! "effects probe" tests the way to the card: whether it writes straight into the file that ph reads, and what of GLSL comes through.
//! "effects 2 g 30" starts with a route, an effect and pictures a second. Keys: 1 to 3 the route, 4 one core or four, n none, g glow, b blur,
//! p plasma, w ripple, l rays, c colours apart with grain, m melting glass, s sparks (again for more), r rest, q ends. The mouse drags a card.
//! "effects bench 30" prints what each costs, with so many frames a second, or as fast as it goes with 0.
#[path = "../shared/cheap.rs"]
mod cheap;
mod cpu;
#[path = "../shared/gpu.rs"]
mod gpu;
#[path = "../shared/ink.rs"]
mod ink;
#[path = "../shared/pane.rs"]
mod pane;
mod shaders;
use cheap::*;
use gpu::*;
use ink::*;
use pane::{Event, Pane};
use std::time::{Duration, Instant};
use tiny_skia::{Path, Pixmap, Stroke, StrokeDash};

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

    /// The same for the card to draw. The letters are a picture that tiny-skia made, with each card's text where the card was at first.
    fn shapes(&self, (w, h): (f32, f32)) -> Vec<Shape> {
        let mut v = vec![Shape { rect: [0.0, 0.0, w, h], a: [0.0; 4], b: [0.0; 4], what: [0.0; 4] }];
        let (cw, ch) = SIZE;
        let link = |kind: f32, (a, b): (usize, usize)| {
            let ((x0, y0), (x1, y1)) = (self.at[a], self.at[b]);
            let e = [x0 + cw, y0 + ch / 2.0, x1, y1 + ch / 2.0];
            let (bend, works) = (((e[2] - e[0]).abs() * 0.5).max(50.0), WORK.contains(&b));
            let room = if kind == 3.0 { 64.0 } else { 5.0 };
            let (left, right) = (e[0].min(e[2] - bend) - room, e[2].max(e[0] + bend) + room);
            let (top, foot) = (e[1].min(e[3]) - room, e[1].max(e[3]) + room);
            let long = (e[2] - e[0]).hypot(e[3] - e[1]) * 1.1;
            let alpha = if kind == 3.0 { if works { 0.35 } else { 0.15 } } else if works { 0.75 } else { 0.3 };
            Shape { rect: [left, top, right - left, foot - top], a: e, b: [bend, 2.4, long, 0.0], what: [kind, alpha, if works { self.t * 45.0 % 121.0 } else { -1.0 }, 0.0] }
        };
        let card = |kind: f32, i: usize| {
            let ((x, y), room) = (self.at[i], if kind == 1.0 { 64.0 } else { 3.0 });
            let head = if WORK.contains(&i) { (self.t * 0.09 + i as f32 * 0.13).fract() } else { -1.0 };
            Shape { rect: [x - room, y - room, cw + 2.0 * room, ch + 2.0 * room], a: [x, y, cw, ch], b: [20.0, 2.0, 0.0, 0.0], what: [kind, if self.held == Some(i) { 1.0 } else { 0.7 }, head, 0.0] }
        };
        v.extend(LINKS.map(|l| link(3.0, l)));
        v.extend((0..12).map(|i| card(1.0, i)));
        v.extend(LINKS.map(|l| link(4.0, l)));
        for i in self.order.iter().copied() {
            let ((x, y), home) = (self.at[i], self.home(i, (w, h)));
            v.push(card(2.0, i));
            v.push(Shape { rect: [x.round() + 20.0, y.round() + 20.0, cw - 40.0, ch - 32.0], a: [home.0 + 20.0, home.1 + 20.0, 0.0, 0.0], b: [0.0; 4], what: [5.0, 1.0, 0.0, 0.0] });
        }
        v
    }

    fn home(&self, i: usize, (w, h): (f32, f32)) -> (f32, f32) {
        ((CARDS[i].2 * w).round(), (CARDS[i].3 * h).round())
    }

    fn letters(&self, w: u32, h: u32) -> Pixmap {
        let mut map = Pixmap::new(w, h).unwrap();
        for (i, c) in CARDS.iter().enumerate() {
            let (x, y) = self.home(i, (w as f32, h as f32));
            for (path, hue) in [(self.bold.text(c.0, x + 24.0, y + 44.0, 24.0), INK), (self.plain.text(c.1, x + 24.0, y + 76.0, 17.0), DIM)] {
                map.fill_path(&path.unwrap(), &paint(Hue::Of(hue), 1.0, 0.0), tiny_skia::FillRule::Winding, tiny_skia::Transform::identity(), None);
            }
        }
        map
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

/// The scene at one size, by any route.
struct Show {
    size: (u32, u32),
    cell: (u32, u32),
    cheap: Cheap,
    /// The picture as tiny-skia has it, before any effect.
    all: Vec<u8>,
    gpu: Result<Gpu, String>,
}

/// Milliseconds: drawing, laying ready, waiting for the effect in all, the card's own part of that, and copying back.
type Times = [f32; 5];

impl Show {
    fn new(size: (u32, u32), cell: (u32, u32), s: &Scene) -> Show {
        let gpu = Gpu::new(size.0, size.1).and_then(|mut g| g.letters(s.letters(size.0, size.1).data()).map(|_| g));
        Show { size, cell, cheap: Cheap::new(size.0, size.1, cell), all: vec![0; (size.0 * size.1 * 4) as usize], gpu }
    }

    fn frame(&mut self, way: u32, cores: usize, what: char, many: usize, s: &Scene, t: f32, mouse: (f32, f32), out: &mut [u8]) -> Result<Times, String> {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let ms = |since: Instant| since.elapsed().as_secs_f32() * 1e3;
        let begun = Instant::now();
        let shapes = if way == 3 {
            s.shapes((w, h))
        } else {
            self.cheap.draw(&s.items()).iter().for_each(|p| cheap::put(&mut self.all, self.size.0, self.cell, p));
            vec![]
        };
        let drawn = ms(begun);
        let begun = Instant::now();
        if way == 1 {
            cpu::run(what, &self.all, out, self.size.0 as usize, t, mouse, cores);
            if what == 's' {
                cpu::sparks(out, self.size.0 as usize, many, t, cores);
            }
            return Ok([drawn, 0.0, ms(begun), 0.0, 0.0]);
        }
        let g = self.gpu.as_mut().map_err(|e| e.clone())?;
        let code = shaders::code(what);
        let rect = if what == 'w' { (mouse.0 - 320.0, mouse.1 - 320.0, 640.0, 640.0) } else { (0.0, 0.0, w, h) };
        let passes: Vec<Pass> = code.iter().map(|code| Pass { code, rect, time: t, mouse, values: &[] }).collect();
        let base = if way == 3 { Base::Shapes(&shapes) } else { Base::Picture(&self.all) };
        g.frame(base, &passes, (if what == 's' { many } else { 0 }, t), out)?;
        Ok([drawn, g.ms[0], g.ms[2], g.ms[1], g.ms[3]])
    }
}

/// Processor time of this program so far, in milliseconds.
fn spent() -> f32 {
    // SAFETY: the call fills a struct of its own.
    let u = unsafe {
        let mut u: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut u);
        u
    };
    let ms = |t: libc::timeval| t.tv_sec as f64 * 1e3 + t.tv_usec as f64 / 1e3;
    (ms(u.ru_utime) + ms(u.ru_stime)) as f32
}

const ALL: [(char, usize, &str); 11] = [('n', 0, "none"), ('g', 0, "glow"), ('b', 0, "blur"), ('p', 0, "plasma"), ('w', 0, "ripple"), ('l', 0, "rays"), ('c', 0, "chroma, grain"), ('m', 0, "melting glass"), ('s', 1000, "sparks 1,000"), ('s', 10_000, "sparks 10,000"), ('s', 100_000, "sparks 100,000")];

fn bench(pace: f32) {
    for size in [(2352u32, 1518u32), (1184, 759)] {
        let mut s = Scene::new(size);
        let mut show = Show::new(size, (16, 33), &s);
        let mut out = vec![0u8; (size.0 * size.1 * 4) as usize];
        // For each route and effect: the times of all frames, and the processor's milliseconds a frame of each turn.
        let mut all: Vec<Vec<(Vec<Times>, Vec<f32>)>> = vec![vec![Default::default(); ALL.len()]; 4];
        let mouse = (size.0 as f32 * 0.4, size.1 as f32 * 0.5);
        for _ in 0..3 {
            for (e, (what, many, _)) in ALL.iter().enumerate() {
                for (r, (way, cores)) in [(1, 1), (1, 4), (2, 1), (3, 1)].into_iter().enumerate() {
                    let (all, begun, mut n) = (&mut all[r][e], Instant::now(), 0);
                    let mut was = 0.0;
                    // The first two are for warming up.
                    while n < 4 || n < 40 && begun.elapsed().as_millis() < if pace > 0.0 { 500 } else { 200 } {
                        if n == 2 {
                            was = spent();
                        }
                        let started = Instant::now();
                        s.t += 0.05;
                        let t = show.frame(way, cores, *what, *many, &s, s.t, mouse, &mut out).unwrap();
                        if n >= 2 {
                            all.0.push(t);
                        }
                        n += 1;
                        if pace > 0.0 {
                            std::thread::sleep(Duration::from_secs_f32(1.0 / pace).saturating_sub(started.elapsed()));
                        }
                    }
                    all.1.push((spent() - was) / (n - 2) as f32);
                }
            }
        }
        let mid = |mut v: Vec<f32>| {
            v.sort_by(f32::total_cmp);
            v[v.len() / 2]
        };
        println!("\n{} by {}, middle of 3 turns in ms, {}", size.0, size.1, if pace > 0.0 { format!("{pace} frames a second") } else { "as fast as it goes".into() });
        println!("{:15}| 1 core: draw effect  cpu | 4 cores: effect  cpu | last pass: draw  wait  card  cpu | all on card: list  wait  card  cpu", "");
        for (e, (_, _, name)) in ALL.iter().enumerate() {
            let c = |r: usize, k: usize| mid(all[r][e].0.iter().map(|t| t[k]).collect());
            let u = |r: usize| mid(all[r][e].1.clone());
            println!("{name:15}|{:13.1}{:7.1}{:5.1} |{:16.1}{:5.1} |{:16.1}{:6.1}{:6.1}{:5.1} |{:18.2}{:6.1}{:6.1}{:5.1}", c(0, 0), c(0, 2), u(0), c(1, 2), u(1), c(2, 0), c(2, 2), c(2, 3), u(2), c(3, 0), c(3, 2), c(3, 3), u(3));
        }
    }
}

/// One picture of a route and an effect as raw pixels, to look at.
fn shot(way: u32, what: char, many: usize, path: &str) {
    let size = (2352, 1518);
    let mut s = Scene::new(size);
    s.t = 3.0;
    let mut out = vec![0; (size.0 * size.1 * 4) as usize];
    let t = Show::new(size, (16, 33), &s).frame(way, 4, what, many, &s, 3.0, (900.0, 700.0), &mut out);
    println!("{t:?}");
    std::fs::write(path, out).unwrap();
}

fn live(args: &[String]) {
    let letter = |i: usize, or: char| args.get(i).and_then(|a| a.chars().next()).unwrap_or(or);
    let (mut way, mut what) = (letter(0, '2') as u32 - 48, letter(1, 'g'));
    let fps: f32 = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(30.0);
    let mut many: usize = args.get(3).and_then(|a| a.parse().ok()).unwrap_or(10_000);
    let (mut cores, mut moves) = (1, true);
    let mut p = Pane::open();
    'size: loop {
        let (w, h) = p.pixels();
        let (cols, rows) = (p.cols, p.rows - 1);
        let mut s = Scene::new((w, h));
        let mut show = Show::new((w, h), p.cell, &s);
        let (mut fresh, mut grip, mut said, mut mouse, mut mean) = (true, (0.0, 0.0), String::new(), (w as f32 * 0.4, h as f32 * 0.5), [0.0f32; 6]);
        let (mut due, mut last) = (Instant::now(), Instant::now());
        loop {
            let now = Instant::now();
            if moves {
                s.t += (now - last).as_secs_f32().min(0.1);
                // A frame for the mouse serves the motion as well, so the next one is due a full step after it.
                let step = Duration::from_secs_f32(1.0 / fps);
                due = if now >= due { (due + step).max(now) } else { now + step };
            }
            last = now;
            let mut out = if fresh { "\x1b_Ga=d,d=A,q=2\x1b\\\x1b[0m\x1b[2J".to_string() + &Pane::places(1, 0, 0, cols, rows) } else { String::new() };
            fresh = false;
            let times = show.frame(way, cores, what, many, &s, s.t, mouse, p.room(1, (w * h * 4) as usize));
            out += &p.place(1, w, h, cols, rows);
            let name = ALL.iter().find(|a| a.0 == what).map_or("none", |a| a.2).split(' ').next().unwrap();
            let route = ["", "processor", "last pass", "all on the card"][way as usize];
            out += &p.line(&match times {
                Ok(t) => {
                    [t[0], t[1], t[2], t[3], t[4], now.elapsed().as_secs_f32() * 1e3].iter().zip(&mut mean).for_each(|(t, m)| *m += (t - *m) * 0.1);
                    format!("{said} {way} {route}{} {name}  draw {:.1} effect {:.1} (card {:.1}) all {:.1} ms  1-3 route, 4 cores, n g b p w l c m s effects, r rest, q ends", if way == 1 { format!(" on {cores}") } else { String::new() }, mean[0], mean[1] + mean[2] + mean[4], mean[3], mean[5])
                }
                Err(e) => format!("{said} {}", e.lines().next().unwrap_or("")),
            });
            p.frame(&out);
            let mut news = false;
            while !news {
                let mut wait = if moves { due.saturating_duration_since(Instant::now()) } else { Duration::from_secs(3600) };
                news = moves;
                while let Some((e, _)) = p.next(wait) {
                    wait = Duration::ZERO;
                    news = true;
                    match e {
                        Event::Key('q' | '\x03') | Event::Gone => return,
                        Event::Key('r') => moves = !moves,
                        Event::Key(c @ '1'..='3') => (way, fresh) = (c as u32 - 48, true),
                        Event::Key('4') => cores = 5 - cores,
                        Event::Key('s') if what == 's' => many = if many == 100_000 { 1000 } else { many * 10 },
                        Event::Key(c) if ALL.iter().any(|a| a.0 == c) => what = c,
                        Event::Resize => continue 'size,
                        Event::Press(0, x, y) => grip = s.grab(x, y).unwrap_or_default(),
                        Event::Move(b, x, y) => {
                            if let (0, Some(i)) = (b, s.held) {
                                s.at[i] = (x - grip.0, y - grip.1);
                            }
                            (said, mouse) = (format!("@{x},{y}@"), (x, y));
                        }
                        Event::Release(..) => s.held = None,
                        _ => {}
                    }
                }
            }
        }
    }
}

/// Does the card write into the file itself? And what does that save?
fn probe() {
    let (w, h) = (2352u32, 1518u32);
    let long = (w * h * 4) as usize;
    let begun = Instant::now();
    let mut g = Gpu::new(w, h).unwrap();
    println!("the card is ready after {:.1} ms", begun.elapsed().as_secs_f32() * 1e3);
    let code = "void mainImage(out vec4 o, in vec2 p) {\n o = vec4(texture(iChannel0, p / iResolution.xy).rgb * k, 1.0); if (p.y < 1.0) o = vec4(1,0,0,1);\n}";
    let values = [("k".to_string(), 1.0)];
    let begun = Instant::now();
    g.check(code, &["k".to_string()]).unwrap();
    println!("one effect compiles in {:.1} ms", begun.elapsed().as_secs_f32() * 1e3);
    let picture: Vec<u8> = (0..long).map(|i| if i % 4 == 3 { 255 } else { (i as u32).wrapping_mul(2654435761).rotate_left(9) as u8 }).collect();
    let mut want = picture.clone();
    want[long - w as usize * 4..].chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[255, 0, 0, 255]));
    let pass = || Pass { code, rect: (0.0, 0.0, w as f32, h as f32), time: 0.0, mouse: (0.0, 0.0), values: &values };
    // The number makes a text that this Mac has never compiled. The second time it comes out of the system's own store.
    let new = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() % 1_000_000;
    for turn in ["never seen", "seen before"] {
        let begun = Instant::now();
        let mut g = Gpu::new(w, h).unwrap();
        let ready = begun.elapsed().as_secs_f32() * 1e3;
        let each: Vec<String> = "gbpwlcm"
            .chars()
            .map(|c| {
                let begun = Instant::now();
                g.check(&(shaders::code(c).unwrap() + &format!("\nfloat extra() {{ return {new}.0; }}")), &[]).unwrap();
                format!("{c} {:.0}", begun.elapsed().as_secs_f32() * 1e3)
            })
            .collect();
        println!("{turn}: the card in {ready:.0} ms, then each effect in ms: {}", each.join(", "));
    }
    // A file as the pane makes it, mapped by hand here since there is no terminal.
    let path = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../tmp/probe.rgba"));
    let map = |path: &std::path::Path| {
        use std::os::fd::AsRawFd;
        let f = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(path).unwrap();
        f.set_len(long as u64).unwrap();
        // SAFETY: a new map of a new file of this length, used only below and never given back.
        unsafe {
            let at = libc::mmap(std::ptr::null_mut(), long, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, f.as_raw_fd(), 0);
            assert!(at != libc::MAP_FAILED);
            std::slice::from_raw_parts_mut(at.cast::<u8>(), long)
        }
    };
    let file = map(&path);
    let mut plain = vec![0u8; long + 64];
    let odd = (64 - plain.as_ptr() as usize % 64) % 64 + 1; // surely not at a page
    for turn in 0..4 {
        for (name, direct) in [("straight into the file", true), ("copied back and into the file", false)] {
            file.fill(0);
            let begun = Instant::now();
            if direct {
                g.run(&picture, &[pass()], file).unwrap();
            } else {
                g.run(&picture, &[pass()], &mut plain[odd.min(63)..][..long]).unwrap();
                file.copy_from_slice(&plain[odd.min(63)..][..long]);
            }
            let took = begun.elapsed().as_secs_f32() * 1e3;
            // Read the way another program does, not through our map.
            let right = std::fs::read(&path).unwrap() == want;
            println!("turn {turn}: {name}: {took:.2} ms, ready {:.2} card {:.2} waited {:.2} back {:.2}; the file is {}", g.ms[0], g.ms[1], g.ms[2], g.ms[3], if right { "right" } else { "WRONG" });
        }
    }
    let _ = std::fs::remove_file(path);
}

/// Small texts in the language of Shadertoy. Each paints green if its own sum is right, so this tests the meaning and not only the compiling.
const TEXTS: &[(&str, &str)] = &[
    ("origin at the bottom left", "void mainImage(out vec4 o, in vec2 p){ bool ok = p.y < 32.0 ? texture(iChannel0, p/iResolution.xy).b > 0.5 : texture(iChannel0, p/iResolution.xy).b < 0.5; o = vec4(!ok, ok, 0, 1); }"),
    ("mod below 0, atan of two, fract", "void mainImage(out vec4 o, in vec2 p){ bool ok = abs(mod(-1.0, 3.0) - 2.0) < 1e-4 && abs(atan(1.0, -1.0) - 2.35619) < 1e-4 && abs(fract(-0.25) - 0.75) < 1e-4 && mod(vec2(-1.0), 3.0).y > 1.9; o = vec4(!ok, ok, 0, 1); }"),
    ("mat2 in columns, p.xy *= m", "mat2 rot(float a){ float c = cos(a), s = sin(a); return mat2(c, -s, s, c); }\nvoid mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1,0,0); p.xy *= rot(1.5707963); vec2 q = vec2(1,0); q = rot(1.5707963) * q; bool ok = abs(p.y - 1.0) < 1e-3 && abs(q.y + 1.0) < 1e-3; o = vec4(!ok, ok, 0, 1); }"),
    ("inout, functions in any order", "void two(inout vec3 p, out float d);\nvoid mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1); float d; two(p, d); bool ok = p.x == 2.0 && d == 5.0; o = vec4(!ok, ok, 0, 1); }\nvoid two(inout vec3 p, out float d){ p *= 2.0; d = 5.0; }"),
    ("the same without a line ahead", "void two(inout vec3 p, out float d){ p *= 2.0; d = 5.0; }\nvoid mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1); float d; two(p, d); bool ok = p.x == 2.0 && d == 5.0; o = vec4(!ok, ok, 0, 1); }"),
    ("const, #define, a global that changes", "#define N 4\nconst float PI = 3.14159;\nconst int M = 3;\nconst vec3 C = vec3(0.1, 0.2, 0.3);\nfloat g = 0.0;\nvoid add(){ g += 1.0; }\nvoid mainImage(out vec4 o, in vec2 f){ float a[M]; for (int i = 0; i < N; i++) add(); a[2] = g; bool ok = a[2] == 4.0 && PI > 3.0 && C.z > 0.29; o = vec4(!ok, ok, 0, 1); }"),
    ("struct made with its name", "struct Ray { vec3 o; vec3 d; };\nvoid mainImage(out vec4 o, in vec2 f){ Ray r = Ray(vec3(0), vec3(1)); bool ok = r.d.x == 1.0; o = vec4(!ok, ok, 0, 1); }"),
    ("list made with its type", "void mainImage(out vec4 o, in vec2 f){ float k[3] = float[3](1.0, 2.0, 3.0); bool ok = k[2] == 3.0; o = vec4(!ok, ok, 0, 1); }"),
    ("p.xz handed to an inout", "void turn(inout vec2 p){ p = p.yx; }\nvoid mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1,2,3); turn(p.xz); bool ok = p.x == 3.0; o = vec4(!ok, ok, 0, 1); }"),
    ("vec2 of a vec3", "void mainImage(out vec4 o, in vec2 f){ vec2 a = vec2(vec3(1,2,3)); bool ok = a.y == 2.0; o = vec4(!ok, ok, 0, 1); }"),
    ("mat2 of a vec4", "void mainImage(out vec4 o, in vec2 f){ mat2 m = mat2(cos(1.0 + vec4(0,33,11,0))); bool ok = abs(m[0].x - cos(1.0)) < 1e-3; o = vec4(!ok, ok, 0, 1); }"),
    ("p.st for p.xy", "void mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1,2,3); bool ok = p.st.y == 2.0; o = vec4(!ok, ok, 0, 1); }"),
    ("inverse of a matrix", "void mainImage(out vec4 o, in vec2 f){ mat2 m = inverse(mat2(2,0,0,2)); bool ok = m[0].x == 0.5; o = vec4(!ok, ok, 0, 1); }"),
    ("names that Metal keeps", "float half(float x){ return x * 0.5; }\nvoid mainImage(out vec4 o, in vec2 f){ bool ok = half(2.0) == 1.0; o = vec4(!ok, ok, 0, 1); }"),
    ("min, max, clamp, mix, step with numbers", "void mainImage(out vec4 o, in vec2 f){ vec3 a = clamp(max(vec3(-1,0.5,2), 0.0), 0.0, 1.0), b = mix(a, vec3(1), 0.5), c = smoothstep(0.0, 1.0, a), d = pow(a, vec3(2.0)) + step(0.5, a); bool ok = b.x == 0.5 && c.z == 1.0 && d.y == 1.25; o = vec4(!ok, ok, 0, 1); }"),
    ("dFdx, dFdy, fwidth", "void mainImage(out vec4 o, in vec2 f){ bool ok = abs(dFdx(f.x) - 1.0) < 1e-3 && abs(dFdy(f.y) - 1.0) < 1e-3 && fwidth(f.x) > 0.9; o = vec4(!ok, ok, 0, 1); }"),
    ("bits, uint, texelFetch, textureSize", "uint h(uint x){ x ^= x >> 16u; x *= 0x45d9f3bu; return x; }\nvoid mainImage(out vec4 o, in vec2 f){ bool ok = float(h(5u) & 255u) >= 0.0 && texelFetch(iChannel0, ivec2(f), 0).a == 1.0 && textureSize(iChannel0, 0).x == 64; o = vec4(!ok, ok, 0, 1); }"),
    ("iMouse, iFrame", "void mainImage(out vec4 o, in vec2 f){ bool ok = iMouse.x == 10.0 && iMouse.y == 44.0 && iFrame >= 0; o = vec4(!ok, ok, 0, 1); }"),
];

fn words() {
    let mut g = Gpu::new(64, 64).unwrap();
    // The lower half is blue.
    let picture: Vec<u8> = (0..64 * 64).flat_map(|i| [0, 0, if i >= 32 * 64 { 255 } else { 0 }, 255]).collect();
    let mut out = vec![0; picture.len()];
    for (what, code) in TEXTS {
        let r = g.run(&picture, &[Pass { code, rect: (0.0, 0.0, 64.0, 64.0), time: 1.0, mouse: (10.0, 20.0), values: &[] }], &mut out);
        let right = out.chunks_exact(4).all(|p| p == [0, 255, 0, 255]);
        println!("{what:45} {}", match r { Err(e) => e.lines().next().unwrap().to_string(), Ok(()) if right => "right".into(), Ok(()) => format!("WRONG {:?} {:?}", &out[..4], &out[64 * 63 * 4..][..4]) });
    }
}

/// Passes in a row, over parts, at a size that fits no row of memory, against sums done here.
fn chain() {
    let (w, h) = (301usize, 203usize);
    let mut g = Gpu::new(w as u32, h as u32).unwrap();
    let picture: Vec<u8> = (0..w * h * 4).map(|i| if i % 4 == 3 { 255 } else { (i * 7919 >> 3) as u8 }).collect();
    let turn = "void mainImage(out vec4 o, in vec2 p) { o = 1.0 - texture(iChannel0, p / iResolution.xy); }";
    let first = "void mainImage(out vec4 o, in vec2 p) { o = texture(iChannel1, p / iResolution.xy); }";
    let pass = |code, rect| Pass { code, rect, time: 0.0, mouse: (0.0, 0.0), values: &[] };
    let (all, part, off) = ((0.0, 0.0, w as f32, h as f32), (10.0, 20.0, 50.0, 30.0), (-20.0, 190.0, 60.0, 90.0));
    let turned = |inside: &dyn Fn(usize, usize) -> bool| -> Vec<u8> { picture.iter().enumerate().map(|(i, p)| if i % 4 < 3 && inside(i / 4 % w, i / 4 / w) { 255 - p } else { *p }).collect() };
    let in_part = |x: usize, y: usize| (10..60).contains(&x) && (20..50).contains(&y);
    for (what, passes, want) in [
        ("no pass", vec![], picture.clone()),
        ("all of it", vec![pass(turn, all)], turned(&|_, _| true)),
        ("a part", vec![pass(turn, part)], turned(&in_part)),
        ("a part over the edge", vec![pass(turn, off)], turned(&|x, y| x < 40 && y >= 190)),
        ("a part outside", vec![pass(turn, (400.0, 0.0, 9.0, 9.0))], picture.clone()),
        ("all, then a part back", vec![pass(turn, all), pass(turn, part)], turned(&|x, y| !in_part(x, y))),
        ("all, then a part as it was at first", vec![pass(turn, all), pass(first, part)], turned(&|x, y| !in_part(x, y))),
        ("a part, all, all, a part as at first", vec![pass(turn, part), pass(turn, all), pass(turn, all), pass(first, part)], picture.clone()),
    ] {
        let mut out = vec![0; picture.len()];
        // Twice, since the first frame of an effect also runs its trial.
        let right: Vec<bool> = (0..2).map(|_| g.run(&picture, &passes, &mut out).map(|_| out == want).unwrap()).collect();
        println!("{what:45} {}", if right == [true, true] { "right" } else { "WRONG" });
    }
    println!("{:45} {:?}", "a list that is too short", g.run(&picture[4..], &[], &mut vec![0; picture.len()]));
    println!("{:45} {:?}", "an error in the third line", g.check("// one\n/* two */\nvoid mainImage(out vec4 o, in vec2 p) { o = vec4(q); }", &[]));
    println!("{:45} {:?}", "no mainImage", g.check("float a() { return 1.0; }", &[]));
    println!("{:45} {:?}", "one bracket too many", g.check("void mainImage(out vec4 o, in vec2 p) { o = vec4(1); } }", &[]));
    println!("{:45} {:?}", "a value with a bad name", g.check(turn, &["my value".into()]));
}

/// How long the card is held by a dear effect, what a small job of somebody else waits meanwhile, and where run() says no.
fn dear() {
    let (w, h) = (2352u32, 1518u32);
    let picture = vec![9u8; (w * h * 4) as usize];
    let mut out = picture.clone();
    let code = "void mainImage(out vec4 o, in vec2 p) { float x = p.x; for (int i = 0; i < int(n); i++) x = sin(x + p.y); o = vec4(x, 0, 0, 1); }";
    let wait = |ms: u64| {
        std::thread::spawn(move || {
            let mut small = Gpu::new(64, 64).unwrap();
            let (from, mut to) = (vec![0u8; 64 * 64 * 4], vec![0u8; 64 * 64 * 4]);
            let (until, mut all) = (Instant::now() + std::time::Duration::from_millis(ms), vec![]);
            while Instant::now() < until {
                let begun = Instant::now();
                small.run(&from, &[], &mut to).unwrap();
                all.push(begun.elapsed().as_secs_f32() * 1e3);
                std::thread::sleep(std::time::Duration::from_millis(3));
            }
            all.sort_by(f32::total_cmp);
            (all[all.len() / 2], *all.last().unwrap())
        })
    };
    let idle = wait(400).join().unwrap();
    println!("a small job alone: middle {:.1} ms, longest {:.1}", idle.0, idle.1);
    for n in [20.0f32, 100.0, 300.0, 600.0, 1200.0, 20000.0] {
        let mut g = Gpu::new(w, h).unwrap();
        let v = [("n".to_string(), n)];
        let other = wait(600);
        std::thread::sleep(std::time::Duration::from_millis(60));
        let begun = Instant::now();
        let first = g.run(&picture, &[Pass { code, rect: (0.0, 0.0, w as f32, h as f32), time: 0.0, mouse: (0.0, 0.0), values: &v }], &mut out);
        let took = begun.elapsed().as_secs_f32() * 1e3;
        let mut frames = 0;
        let again = Instant::now();
        while first.is_ok() && g.ms[1] < MOST && again.elapsed().as_millis() < 300 {
            frames += 1;
            if g.run(&picture, &[Pass { code, rect: (0.0, 0.0, w as f32, h as f32), time: 0.0, mouse: (0.0, 0.0), values: &v }], &mut out).is_err() {
                break;
            }
        }
        let o = other.join().unwrap();
        println!("{n} steps a pixel: first {took:.0} ms, card {:.1} ms a frame, {frames} more frames; the other's job: middle {:.1}, longest {:.1}; {}", g.ms[1], o.0, o.1, first.err().unwrap_or("runs".into()));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|a| a.as_str()) {
        Some("probe") => probe(),
        Some("words") => {
            words();
            chain();
        }
        Some("dear") => dear(),
        Some("bench") => bench(args.get(1).and_then(|a| a.parse().ok()).unwrap_or(0.0)),
        Some("shot") => shot(args[1].parse().unwrap(), args[2].chars().next().unwrap(), 10_000, &args[3]),
        _ => live(&args),
    }
}
