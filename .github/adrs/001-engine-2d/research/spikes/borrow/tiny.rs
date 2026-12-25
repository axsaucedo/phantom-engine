//! Our own renderer on tiny-skia, as the rounds before made it, with the same scene and the same arguments as common.h.
#[path = "../shared/ink.rs"]
mod ink;
use ink::*;
#[path = "bench.rs"]
mod bench;
use serde_json::Value;
use std::{fs, time::Instant};
use tiny_skia::*;

fn cpu() -> f64 {
    let mut r = unsafe { std::mem::zeroed::<libc::rusage>() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut r) };
    (r.ru_utime.tv_sec + r.ru_stime.tv_sec) as f64 * 1e3 + (r.ru_utime.tv_usec + r.ru_stime.tv_usec) as f64 / 1e3
}

/// The waves of bench.rs, all drawn anew in every frame.
fn waves() {
    use bench::*;
    run(|_, ask, out| {
        let (k, mut ink) = (ask.k, Ink::new(ask.w, ask.h));
        let through = move |p: &[(f32, f32)], close: bool| {
            let mut b = PathBuilder::new();
            p.iter().enumerate().for_each(|(i, p)| if i == 0 { b.move_to(p.0 * k, p.1 * k) } else { b.line_to(p.0 * k, p.1 * k) });
            if close { b.close() }
            b.finish()
        };
        move |t| {
            let bow = |i: usize, part: f32| through(&(0..=60).map(|j| on_arc(arc(i, t).0, part * j as f32 / 60.0)).collect::<Vec<_>>(), false);
            for i in 0..3 {
                let hue = Hue::Of(WAVES[i]);
                let (mut top, bar) = (wave(i, t), bow(i, arc(i, t).1));
                let line = through(&top, false);
                ink.glow(&line, hue, 1.0, 12.0 * k);
                ink.glow(&bar, hue, 1.0, ARC.1 * k);
                ink.stroke(bow(i, 1.0), Hue::Of(0x2a1650), 1.0, ARC.1 * k);
                ink.stroke(bar, hue, 1.0, ARC.1 * k);
                top.extend([(2372.0, FOOT + 20.0), (-20.0, FOOT + 20.0)]);
                ink.fill(through(&top, true), Hue::Down(WAVES[i], 0x0d0718, 1000.0 * k, FOOT * k), 0.22);
                ink.stroke(line, hue, 1.0, 5.0 * k);
            }
            ink.finish();
            out.copy_from_slice(ink.map.data());
        }
    });
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[2] == "2" {
        return waves();
    }
    let (k, frames): (f32, i32) = (a[1].parse().unwrap(), a[3].parse().unwrap());
    let s: Value = serde_json::from_str(include_str!("scene.json")).unwrap();
    let n = |v: &Value| v.as_f64().unwrap() as f32;
    let hex = |v: &Value| u32::from_str_radix(&v.as_str().unwrap()[1..], 16).unwrap();
    let list = |name: &str| s[name].as_array().unwrap().clone();
    let (w, h) = ((n(&s["w"]) * k) as u32, (n(&s["h"]) * k) as u32);
    let (bold, plain) = (Font::new(700.0), Font::new(400.0));

    // The scene, once: what an application would hand over. Letters are shapes, so their paths are made here too.
    let cards: Vec<_> = list("cards").iter().map(|c| {
        let [x, y, w, h, r] = ["x", "y", "w", "h", "r"].map(|f| n(&c[f]));
        (card(x * k, y * k, w * k, h * k, r * k), Hue::Down(hex(&c["top"]), hex(&c["bottom"]), y * k, (y + h) * k),
         bold.text(c["title"].as_str().unwrap(), (x + 30.0) * k, (y + 70.0) * k, 32.0 * k),
         plain.text(c["body"].as_str().unwrap(), (x + 30.0) * k, (y + 120.0) * k, 20.0 * k))
    }).collect();
    let links: Vec<_> = list("links").iter().map(|l| {
        let l: Vec<f32> = l.as_array().unwrap().iter().map(|v| n(v) * k).collect();
        let mut p = PathBuilder::new();
        p.move_to(l[0], l[1]);
        p.cubic_to(l[2], l[3], l[4], l[5], l[6], l[7]);
        p.finish()
    }).collect();
    let dots: Vec<_> = list("dots").iter().map(|d| (n(&d["x"]), n(&d["y"]), n(&d["r"]), n(&d["alpha"]), hex(&d["fill"]))).collect();
    let p = &s["path"];
    let mut b = PathBuilder::new();
    for (i, q) in p["points"].as_array().unwrap().iter().enumerate() {
        let (x, y) = (n(&q[0]) * k, n(&q[1]) * k);
        if i == 0 { b.move_to(x, y) } else { b.line_to(x, y) }
    }
    b.close();
    let shape = b.finish();
    let dash = Stroke { width: n(&p["width"]) * k, dash: StrokeDash::new(vec![n(&p["dash"][0]) * k, n(&p["dash"][1]) * k], 0.0), ..Default::default() };
    let q = &s["picture"];
    let size = n(&q["size"]) as i32;
    let mut pic = Pixmap::new(size as u32, size as u32).unwrap();
    for (i, o) in pic.data_mut().chunks_exact_mut(4).enumerate() {
        let (x, y) = (i as i32 % size, i as i32 / size);
        let d = ((x - size / 2) as f64).hypot((y - size / 2) as f64);
        o.copy_from_slice(&[(128.0 + 127.0 * (d / 6.0).sin()) as u8, if (x / 16 + y / 16) % 2 == 1 { 60 } else { 20 }, 255 - (d / 2.0) as u8, 255]);
    }
    let l = &s["line"];
    let line = plain.text(l["text"].as_str().unwrap(), n(&l["x"]) * k, n(&l["y"]) * k, n(&l["size"]) * k);

    let mut ink = Ink::new(w, h);
    let file = fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&a[4]).unwrap();
    let bytes = (w * h * 4) as usize;
    file.set_len(bytes as u64).unwrap();
    let out = unsafe {
        use std::os::fd::AsRawFd;
        let m = libc::mmap(std::ptr::null_mut(), bytes, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, file.as_raw_fd(), 0);
        std::slice::from_raw_parts_mut(m as *mut u8, bytes)
    };
    let (mut ms, mut used) = (vec![], 0.0);
    for i in if frames > 0 { -20 } else { 0 }..frames.max(1) {
        if i == 0 {
            used = cpu();
        }
        let (at, t) = (Instant::now(), (i + 20) as f32 / 60.0);
        ink.drift = t * 0.1;
        for l in &links {
            ink.glow(l, Hue::Neon, 1.0, 6.0 * k);
            ink.stroke(l.clone(), Hue::Neon, 1.0, 4.0 * k);
        }
        for (i, &(x, y, r, alpha, c)) in dots.iter().enumerate() {
            ink.fill(dot((x + 6.0 * (t * 2.0 + i as f32).sin()) * k, y * k, r * k), Hue::Of(c), alpha);
        }
        ink.fill(shape.clone(), Hue::Of(hex(&p["fill"])), n(&p["alpha"]));
        ink.stroke_as(shape.clone(), Hue::Of(hex(&p["stroke"])), 1.0, dash.clone());
        for c in &cards {
            ink.glow(&c.0, Hue::Neon, 1.0, 6.0 * k);
        }
        ink.finish();
        let turn = Transform::from_translate(-size as f32 / 2.0, -size as f32 / 2.0).post_scale(n(&q["scale"]) * k, n(&q["scale"]) * k)
            .post_rotate(n(&q["turn"]).to_degrees()).post_translate(n(&q["x"]) * k, n(&q["y"]) * k);
        ink.map.draw_pixmap(0, 0, pic.as_ref(), &PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() }, turn, None);
        // Ink lays its ground first, so what lies over the picture is drawn past it.
        let mut over = |p: &Option<Path>, hue, width: Option<f32>| {
            let (p, how) = (p.as_ref().unwrap(), paint(hue, 1.0, t * 0.1));
            match width {
                Some(w) => ink.map.stroke_path(p, &how, &round(w), Transform::identity(), None),
                None => ink.map.fill_path(p, &how, FillRule::Winding, Transform::identity(), None),
            }
        };
        for (edge, shade, title, body) in &cards {
            over(edge, *shade, None);
            over(edge, Hue::Neon, Some(3.0 * k));
            over(title, Hue::Of(INK), None);
            over(body, Hue::Of(DIM), None);
        }
        if line.is_some() {
            over(&line, Hue::Of(INK), None);
        }
        out.copy_from_slice(ink.map.data());
        if i >= 0 {
            ms.push(at.elapsed().as_secs_f64() * 1e3);
        }
    }
    let used = (cpu() - used) / frames.max(1) as f64;
    ms.sort_by(f64::total_cmp);
    println!("{{\"ms\":{:.2},\"p95\":{:.2},\"cpu\":{:.2}}}", ms[ms.len() / 2], ms[ms.len() * 95 / 100], used);
}
