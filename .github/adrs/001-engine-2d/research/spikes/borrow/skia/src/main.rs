//! Skia, on the processor ("cpu") or on the graphics card through Metal ("gpu"), both off screen. "skia probe FILE" tries shaders and an SVG.
#![allow(deprecated)] // the older names for gradients, which are shorter
#[path = "../../bench.rs"]
mod bench;
use bench::*;
use skia_safe::{gradient_shader as shade, textlayout::*, *};
#[path = "gpu.rs"]
mod ours;
mod metal;
mod mix;
#[path = "../../../shared/pane.rs"]
mod pane;
mod probe;

pub fn hex(v: u32, a: f32) -> Color {
    Color::from_argb((a * 255.0 + 0.5) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn paint(c: Color) -> Paint {
    let mut p = Paint::default();
    p.set_anti_alias(true).set_color(c);
    p
}

fn line(p: &Paint, width: f32) -> Paint {
    let mut p = p.clone();
    p.set_style(PaintStyle::Stroke).set_stroke_width(width).set_stroke_cap(PaintCap::Round).set_stroke_join(PaintJoin::Round);
    p
}

fn neon(t: f32) -> Paint {
    let (d, c) = (-t * 45.0, NEON.map(|c| hex(c, 1.0)));
    let mut p = paint(Color::WHITE);
    p.set_shader(shade::linear(((d, d), (d + 450.0, d + 450.0)), &c[..], &[0.0, 0.33, 0.67, 1.0][..], TileMode::Repeat, None, None));
    p
}

fn down(top: Color, bottom: Color, y0: f32, y1: f32) -> Paint {
    let mut p = paint(Color::WHITE);
    p.set_shader(shade::linear(((0.0, y0), (0.0, y1)), &[top, bottom][..], None, TileMode::Clamp, None, None));
    p
}

/// All that glows is drawn once into a picture of a quarter of the size, blurred there and added. A layer at full size takes the processor 70 ms,
/// and on the card it costs no more time but 130 MB.
fn light(c: &Canvas, sigma: f32, draw: impl FnOnce(&Canvas)) {
    let (size, by) = (c.base_layer_size(), c.local_to_device_as_3x3());
    let info = ImageInfo::new((size.width / 4, size.height / 4), ColorType::RGBA8888, AlphaType::Premul, None);
    let picture = |samples: usize| match c.recording_context() {
        Some(mut card) => gpu::surfaces::render_target(&mut card, gpu::Budgeted::Yes, &info, samples, None, None, None, None).unwrap(),
        None => surfaces::raster(&info, None, None).unwrap(),
    };
    let (mut small, mut soft) = (picture(4), picture(0));
    small.canvas().clear(Color::TRANSPARENT).scale((0.25, 0.25)).concat(&by);
    draw(small.canvas());
    let mut p = Paint::default();
    let sigma = sigma * by.scale_x() / 4.0;
    p.set_image_filter(image_filters::blur((sigma, sigma), None, None, None)).set_blend_mode(BlendMode::Src);
    soft.canvas().draw_image(small.image_snapshot(), (0, 0), Some(&p));
    let mut p = Paint::default();
    p.set_blend_mode(BlendMode::Plus);
    c.save();
    c.reset_matrix().scale((4.0, 4.0));
    c.draw_image_with_sampling_options(soft.image_snapshot(), (0, 0), FilterMode::Linear, Some(&p));
    c.restore();
}

pub fn words(fonts: &FontCollection, text: &str, size: f32, bold: bool, c: u32) -> Paragraph {
    let mut style = TextStyle::new();
    style.set_font_size(size).set_color(hex(c, 1.0)).set_font_families(&["Helvetica Neue"]);
    style.set_font_style(if bold { FontStyle::bold() } else { FontStyle::normal() });
    let mut b = ParagraphBuilder::new(&ParagraphStyle::new(), fonts.clone());
    b.push_style(&style);
    b.add_text(text);
    let mut p = b.build();
    p.layout(2000.0);
    p
}

pub fn fonts() -> FontCollection {
    let mut f = FontCollection::new();
    f.set_default_font_manager(FontMgr::new(), None);
    f
}

/// The ripple that quartz.m has, and a glow that is a blur of what is bright. The text is compiled when the program starts.
const RIPPLE: &str = "uniform shader below; uniform float2 middle; uniform float k; uniform float t;
half4 main(float2 p) {
  float2 d = p - middle; float r = length(d) / k;
  return below.eval(p + d / max(r * k, 1) * k * 14 * sin(r / 22 - t * 6) * exp(-r / 500));
}";

/// What does not change between two frames: laid out text, the cards and links, the compiled ripple.
struct Kept {
    text: Vec<Paragraph>,
    cards: Path,
    links: Path,
    shape: Path,
    pic: Image,
    ripple: RuntimeEffect,
}

impl Kept {
    fn new(s: &Scene) -> Kept {
        let f = fonts();
        let mut text: Vec<_> = s.cards.iter().flat_map(|c| [words(&f, &c.title, 32.0, true, INK), words(&f, &c.body, 20.0, false, DIM)]).collect();
        text.push(words(&f, &s.line, s.ls, false, INK));
        let (mut cards, mut links, mut shape) = (PathBuilder::new(), PathBuilder::new(), PathBuilder::new());
        for c in &s.cards { cards.add_rrect(round(c), None, None); }
        for l in &s.links { links.move_to((l[0], l[1])).cubic_to((l[2], l[3]), (l[4], l[5]), (l[6], l[7])); }
        for (i, p) in s.path.iter().enumerate() { if i == 0 { shape.move_to(*p); } else { shape.line_to(*p); } }
        shape.close();
        let info = ImageInfo::new((s.n as i32, s.n as i32), ColorType::RGBA8888, AlphaType::Premul, None);
        Kept {
            text, cards: cards.detach(), links: links.detach(), shape: shape.detach(),
            pic: images::raster_from_data(&info, Data::new_copy(&s.pic), s.n * 4).unwrap(),
            ripple: RuntimeEffect::make_for_shader(RIPPLE, None).unwrap(),
        }
    }
}

fn round(c: &Card) -> RRect {
    RRect::new_rect_xy(Rect::from_xywh(c.x, c.y, c.w, c.h), c.r, c.r)
}

fn cards(c: &Canvas, s: &Scene, kept: &Kept, t: f32) {
    let neon = neon(t);
    c.clear(hex(s.ground, 1.0));
    light(c, 12.0, |c| { c.draw_path(&kept.links, &line(&neon, 12.0)); c.draw_path(&kept.cards, &line(&neon, 12.0)); });
    c.draw_path(&kept.links, &line(&neon, 4.0));
    for (i, d) in s.dots.iter().enumerate() {
        c.draw_circle((d.x + 6.0 * (t * 2.0 + i as f32).sin(), d.y), d.r, &paint(hex(d.c, d.a)));
    }
    c.draw_path(&kept.shape, &paint(hex(s.fill, s.alpha)));
    let mut dashes = line(&paint(hex(s.stroke, 1.0)), s.width);
    dashes.set_stroke_cap(PaintCap::Butt).set_path_effect(PathEffect::dash(&s.dash, 0.0));
    c.draw_path(&kept.shape, &dashes);
    c.save();
    c.translate(s.at).rotate(s.turn.to_degrees(), None).scale((s.zoom, s.zoom));
    c.draw_image_with_sampling_options(&kept.pic, (-(s.n as f32) / 2.0, -(s.n as f32) / 2.0), FilterMode::Linear, None);
    c.restore();
    for (i, a) in s.cards.iter().enumerate() {
        c.draw_rrect(round(a), &down(hex(a.top, 1.0), hex(a.bottom, 1.0), a.y, a.y + a.h));
        c.draw_rrect(round(a), &line(&neon, 3.0));
        for (p, y) in [(&kept.text[i * 2], 70.0), (&kept.text[i * 2 + 1], 120.0)] { p.paint(c, (a.x + 30.0, a.y + y - p.alphabetic_baseline())); }
    }
    let p = &kept.text[24];
    p.paint(c, (s.lx, s.ly - p.alphabetic_baseline()));
}

fn waves(c: &Canvas, s: &Scene, t: f32) {
    c.clear(hex(s.ground, 1.0));
    let tops: Vec<Path> = (0..3).map(|i| {
        let mut b = PathBuilder::new();
        for (j, p) in wave(i, t).into_iter().enumerate() { if j == 0 { b.move_to(p); } else { b.line_to(p); } }
        b.detach()
    }).collect();
    let bow = |i: usize, part: f32| {
        let m = arc(i, t).0;
        let mut b = PathBuilder::new();
        b.add_arc(Rect::from_xywh(m.0 - ARC.0, m.1 - ARC.0, ARC.0 * 2.0, ARC.0 * 2.0), 135.0, 270.0 * part);
        b.detach()
    };
    let bars: Vec<Path> = (0..3).map(|i| bow(i, arc(i, t).1)).collect();
    light(c, 16.0, |c| for i in 0..3 {
        let p = paint(hex(WAVES[i], 1.0));
        c.draw_path(&tops[i], &line(&p, 12.0));
        c.draw_path(&bars[i], &line(&p, ARC.1));
    });
    for i in 0..3 {
        let p = paint(hex(WAVES[i], 1.0));
        c.draw_path(&bow(i, 1.0), &line(&paint(hex(0x2a1650, 1.0)), ARC.1));
        c.draw_path(&bars[i], &line(&p, ARC.1));
        let mut b = PathBuilder::new_path(&tops[i]);
        b.line_to((s.w + 20.0, FOOT + 20.0)).line_to((-20.0, FOOT + 20.0)).close();
        c.draw_path(&b.detach(), &down(hex(WAVES[i], 0.22), hex(s.ground, 0.22), 1000.0, FOOT));
        c.draw_path(&tops[i], &line(&p, 5.0));
    }
}

fn effect(from: &Image, c: &Canvas, kept: &Kept, k: f32, t: f32) {
    let (w, h) = (from.width() as f32, from.height() as f32);
    let below = from.to_shader(None, FilterMode::Linear, None).unwrap();
    let numbers: Vec<u8> = [w / 2.0, h / 2.0, k, t].iter().flat_map(|v| v.to_ne_bytes()).collect();
    let mut p = Paint::default();
    p.set_shader(kept.ripple.make_shader(Data::new_copy(&numbers), &[below.into()], None));
    c.draw_paint(&p);
    // Only what is bright glows: a colour filter takes a quarter off before the blur.
    let less = color_filters::matrix_row_major(&[1.0, 0.0, 0.0, 0.0, -0.25, 0.0, 1.0, 0.0, 0.0, -0.25, 0.0, 0.0, 1.0, 0.0, -0.25, 0.0, 0.0, 0.0, 1.0, 0.0], None);
    p.set_color_filter(less);
    light(c, 16.0 * k, |c| { c.draw_paint(&p); });
}

/// "skia pane WHAT" shows a scene in this pane, 60 times a second. q ends.
fn show() {
    use pane::{Event, Pane};
    use std::time::{Duration, Instant};
    let what = std::env::args().nth(2).unwrap_or_default();
    let s = Scene::load();
    let kept = Kept::new(&s);
    let (mut p, begun) = (Pane::open(), Instant::now());
    loop {
        let ((w, h), (cols, rows)) = (p.pixels(), (p.cols, p.rows - 1));
        // Memory at a page, and as many whole pages as the card wants.
        let long = (w * h * 4) as usize;
        let all = vec![0u8; long + 32768].leak();
        let skip = all.as_ptr().align_offset(16384);
        let out = &mut all[skip..][..long];
        let mut card = metal::Card::new((w as i32, h as i32), out, 4);
        let (k, mut fresh, mut beat) = ((w as f32 / s.w).min(h as f32 / s.h), true, Instant::now());
        'draw: loop {
            let (c, t) = (card.surface.canvas(), begun.elapsed().as_secs_f32());
            c.save();
            c.scale((k, k));
            if what == "waves" { waves(c, &s, t) } else { cards(c, &s, &kept, t) }
            c.restore();
            card.finish(out);
            let mut say = p.picture(1, out, w, h, cols, rows);
            if std::mem::take(&mut fresh) { say = format!("\x1b[2J{say}{}", Pane::places(1, 0, 0, cols, rows)) }
            p.frame(&say);
            beat = (beat + Duration::from_micros(16_667)).max(Instant::now());
            loop {
                match p.next(beat.saturating_duration_since(Instant::now())) {
                    Some((Event::Key('q' | '\x03') | Event::Gone, _)) => return,
                    Some((Event::Resize, _)) => break 'draw,
                    Some(_) => {}
                    None => break,
                }
            }
        }
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("probe") => return probe::main(),
        Some("pane") => return show(),
        Some("mix") => return mix::compare(),
        _ if std::env::args().nth(5).is_some_and(|a| a == "mix") => return run(mix::timed),
        _ => {}
    }
    run(|s, ask, out| {
        let kept = Kept::new(s);
        let size = (ask.w as i32, ask.h as i32);
        let info = ImageInfo::new(size, ColorType::RGBA8888, AlphaType::Premul, None);
        let samples = if ask.more.contains("plain") { 0 } else { 4 };
        // With the effect the shapes go into a picture below, and only that one needs the samples.
        let mut card = ask.more.contains("gpu").then(|| metal::Card::new(size, out, if ask.what == 1 { 0 } else { samples }));
        let row = ask.w as usize * 4;
        // The processor draws straight into the map, but for the effect, which reads what was drawn.
        let mut plain = if card.is_none() { Some(unsafe { surfaces::wrap_pixels(&info, std::slice::from_raw_parts_mut(out.as_mut_ptr(), out.len()), row, None).unwrap().release() }) } else { None };
        let mut under = (ask.what == 1).then(|| match &mut card {
            Some(m) => gpu::surfaces::render_target(&mut m.context, gpu::Budgeted::Yes, &info, samples, None, None, None, None).unwrap(),
            None => surfaces::raster(&info, None, None).unwrap(),
        });
        move |t| {
            {
                let last = match &mut card { Some(m) => &mut m.surface, None => plain.as_mut().unwrap() };
                let to = under.as_mut().unwrap_or(last);
                let c = to.canvas();
                c.save();
                c.scale((ask.k, ask.k));
                if ask.what == 2 { waves(c, s, t) } else { cards(c, s, &kept, t) }
                c.restore();
            }
            if let Some(u) = &mut under {
                let from = u.image_snapshot();
                let last = match &mut card { Some(m) => &mut m.surface, None => plain.as_mut().unwrap() };
                effect(&from, last.canvas(), &kept, ask.k, t);
            }
            if let Some(m) = &mut card { m.finish(out) }
        }
    });
}
