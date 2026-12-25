//! What the renderers in Rust share: the two scenes as numbers, the frame in a memory map, and the clock. The arguments are those of common.h:
//! SCALE WHAT FRAMES OUT [MORE], where WHAT is 0 for the scene of cards, 1 for it with the effect, and 2 for the waves.
#![allow(dead_code)]
use serde_json::Value;
use std::{f32::consts::TAU, os::fd::AsRawFd, time::Instant};

pub struct Card { pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub r: f32, pub top: u32, pub bottom: u32, pub title: String, pub body: String }
pub struct Dot { pub x: f32, pub y: f32, pub r: f32, pub a: f32, pub c: u32 }
pub struct Scene {
    pub w: f32, pub h: f32, pub ground: u32,
    pub cards: Vec<Card>, pub links: Vec<Vec<f32>>, pub dots: Vec<Dot>, pub path: Vec<(f32, f32)>,
    pub fill: u32, pub alpha: f32, pub stroke: u32, pub width: f32, pub dash: [f32; 2],
    pub n: usize, pub pic: Vec<u8>, pub at: (f32, f32), pub zoom: f32, pub turn: f32,
    pub line: String, pub lx: f32, pub ly: f32, pub ls: f32,
}
pub const NEON: [u32; 4] = [0x00b0ff, 0xff5e87, 0xa870ff, 0x00b0ff];
pub const INK: u32 = 0xf1eaff;
pub const DIM: u32 = 0x9d8fbd;

impl Scene {
    pub fn load() -> Scene {
        let s: Value = serde_json::from_str(include_str!("scene.json")).unwrap();
        let f = |v: &Value| v.as_f64().unwrap() as f32;
        let hex = |v: &Value| u32::from_str_radix(&v.as_str().unwrap()[1..], 16).unwrap();
        let text = |v: &Value| v.as_str().unwrap().to_string();
        let list = |v: &Value| v.as_array().unwrap().clone();
        let (p, q, l) = (&s["path"], &s["picture"], &s["line"]);
        let n = f(&q["size"]) as usize;
        let mut pic = vec![];
        for y in 0..n as i32 {
            for x in 0..n as i32 {
                let d = ((x - n as i32 / 2) as f64).hypot((y - n as i32 / 2) as f64);
                pic.extend([(128.0 + 127.0 * (d / 6.0).sin()) as u8, if (x / 16 + y / 16) % 2 == 1 { 60 } else { 20 }, 255 - (d / 2.0) as u8, 255]);
            }
        }
        Scene {
            w: f(&s["w"]), h: f(&s["h"]), ground: hex(&s["ground"]),
            cards: list(&s["cards"]).iter().map(|c| Card { x: f(&c["x"]), y: f(&c["y"]), w: f(&c["w"]), h: f(&c["h"]), r: f(&c["r"]), top: hex(&c["top"]), bottom: hex(&c["bottom"]), title: text(&c["title"]), body: text(&c["body"]) }).collect(),
            links: list(&s["links"]).iter().map(|l| list(l).iter().map(f).collect()).collect(),
            dots: list(&s["dots"]).iter().map(|d| Dot { x: f(&d["x"]), y: f(&d["y"]), r: f(&d["r"]), a: f(&d["alpha"]), c: hex(&d["fill"]) }).collect(),
            path: list(&p["points"]).iter().map(|q| (f(&q[0]), f(&q[1]))).collect(),
            fill: hex(&p["fill"]), alpha: f(&p["alpha"]), stroke: hex(&p["stroke"]), width: f(&p["width"]), dash: [f(&p["dash"][0]), f(&p["dash"][1])],
            n, pic, at: (f(&q["x"]), f(&q["y"])), zoom: f(&q["scale"]), turn: f(&q["turn"]),
            line: text(&l["text"]), lx: f(&l["x"]), ly: f(&l["y"]), ls: f(&l["size"]),
        }
    }
}

/// The second scene, like the panel that costs play the most: three curves whose 200 points are new in every frame, and three thick arcs.
pub const WAVES: [u32; 3] = [0xa870ff, 0x00b0ff, 0xff5e87];
pub const FOOT: f32 = 1518.0;
pub fn wave(i: usize, t: f32) -> Vec<(f32, f32)> {
    let (k, speed) = ([0.0031, 0.0042, 0.0055][i], [0.8, -1.1, 1.5][i]);
    let phase = i as f32 * 2.0 + speed * t * 2.0;
    (0..200).map(|j| {
        let x = -20.0 + j as f32 * 2392.0 / 199.0;
        let high = 90.0 + 70.0 * (x * 0.002 + t * 0.7).sin();
        (x, 1080.0 + i as f32 * 88.0 + high * (0.7 * (x * k + phase).sin() + 0.3 * (x * k * 2.3 - phase * 1.7).sin()))
    }).collect()
}
/// An arc: its middle, and how far of its 270 degrees it goes. It is 32 wide with a radius of 230 and begins at the lower left.
pub const ARC: (f32, f32) = (230.0, 32.0);
pub fn arc(i: usize, t: f32) -> ((f32, f32), f32) {
    ((450.0 + i as f32 * 726.0, 440.0), 0.5 + 0.45 * (t * 1.3 + i as f32 * 1.7).sin())
}
pub fn on_arc(c: (f32, f32), part: f32) -> (f32, f32) {
    let a = (0.375 + 0.75 * part) * TAU;
    (c.0 + ARC.0 * a.cos(), c.1 + ARC.0 * a.sin())
}

unsafe extern "C" {
    fn mmap(a: *mut u8, n: usize, prot: i32, flags: i32, fd: i32, at: i64) -> *mut u8;
    fn clock() -> u64;
}

pub struct Ask { pub w: u32, pub h: u32, pub k: f32, pub what: u32, pub more: String }

/// "paced" among the words that follow OUT asks for 55 frames a second, as a pane has them, since a core that rests in between runs slower.
/// Times the frames that `make` knows how to draw into the bytes of the map.
pub fn run<F: FnMut(f32)>(make: impl FnOnce(&'static Scene, Ask, &'static mut [u8]) -> F) {
    let a: Vec<String> = std::env::args().collect();
    let s: &'static Scene = Box::leak(Box::new(Scene::load()));
    let (k, frames): (f32, i32) = (a[1].parse().unwrap(), a[3].parse().unwrap());
    let ask = Ask { w: (s.w * k) as u32, h: (s.h * k) as u32, k, what: a[2].parse().unwrap(), more: a[5..].join(" ") };
    let bytes = (ask.w * ask.h * 4) as usize;
    let file = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&a[4]).unwrap();
    file.set_len(bytes as u64).unwrap();
    let out = unsafe { std::slice::from_raw_parts_mut(mmap(std::ptr::null_mut(), bytes, 3, 1, file.as_raw_fd(), 0), bytes) };
    let paced = ask.more.contains("paced");
    let mut frame = make(s, ask, out);
    let (mut ms, mut used) = (vec![], 0);
    for i in if frames > 0 { -20 } else { 0 }..frames.max(1) {
        if i == 0 { used = unsafe { clock() } }
        let at = Instant::now();
        frame((i + 20) as f32 / 60.0);
        if i >= 0 { ms.push(at.elapsed().as_secs_f64() * 1e3) }
        if paced { std::thread::sleep(std::time::Duration::from_secs_f64(1.0 / 55.0).saturating_sub(at.elapsed())) }
    }
    let used = (unsafe { clock() } - used) as f64 / 1e3 / frames.max(1) as f64;
    ms.sort_by(f64::total_cmp);
    println!("{{\"ms\":{:.2},\"p95\":{:.2},\"cpu\":{:.2}}}", ms[ms.len() / 2], ms[ms.len() * 95 / 100], used);
}
