//! vello_cpu, with one thread, or with "4" four bands at once. Letters are left out: the question is how fast it fills and strokes.
#[path = "../../bench.rs"]
mod bench;
use bench::*;
use std::sync::Arc;
use vello_cpu::color::{AlphaColor, Srgb};
use vello_cpu::kurbo::{Affine, Arc as Bow, BezPath, Cap, Circle, Join, Rect, RoundedRect, Shape, Stroke};
use vello_cpu::peniko::{BlendMode, ColorStop, ColorStops, Compose, Extend, Gradient, ImageQuality, ImageSampler, LinearGradientPosition, Mix};
use vello_cpu::{Image, ImageSource, Pixmap, PixmapMut, RenderContext, Resources};
use vello_cpu::filter_effects::{EdgeMode, Filter, FilterPrimitive};

fn hex(v: u32, a: f32) -> AlphaColor<Srgb> {
    AlphaColor::from_rgba8((v >> 16) as u8, (v >> 8) as u8, v as u8, (a * 255.0 + 0.5) as u8)
}

fn shades(a: (f64, f64), b: (f64, f64), stops: &[(f32, AlphaColor<Srgb>)], extend: Extend) -> Gradient {
    let stops: Vec<ColorStop> = stops.iter().map(|s| ColorStop::from(*s)).collect();
    Gradient { kind: LinearGradientPosition { start: a.into(), end: b.into() }.into(), stops: ColorStops(stops.as_slice().into()), extend, ..Default::default() }
}

fn neon(t: f32) -> Gradient {
    let d = -t as f64 * 45.0;
    shades((d, d), (d + 450.0, d + 450.0), &[(0.0, hex(NEON[0], 1.0)), (0.33, hex(NEON[1], 1.0)), (0.67, hex(NEON[2], 1.0)), (1.0, hex(NEON[3], 1.0))], Extend::Repeat)
}

fn round(width: f64) -> Stroke {
    Stroke::new(width).with_caps(Cap::Round).with_join(Join::Round)
}

fn through(p: &[(f32, f32)]) -> BezPath {
    let mut b = BezPath::new();
    p.iter().enumerate().for_each(|(i, p)| if i == 0 { b.move_to((p.0 as f64, p.1 as f64)) } else { b.line_to((p.0 as f64, p.1 as f64)) });
    b
}

/// A band of the picture with all that it needs, so that each can have a thread.
struct Band {
    top: u32,
    c: RenderContext,
    small: RenderContext,
    kept: (Resources, Resources),
}

impl Band {
    fn draw(&mut self, s: &Scene, ask: &Ask, t: f32, pic: &Arc<Pixmap>, out: &mut [u8]) {
        let k = ask.k as f64;
        let place = Affine::translate((0.0, -(self.top as f64))) * Affine::scale(k);
        // The light, four times smaller and blurred, with room above and below for what reaches in from the next band.
        let g = &mut self.small;
        g.reset();
        g.set_transform(Affine::translate((0.0, 16.0)) * Affine::scale(0.25) * place);
        let sigma = if ask.what == 2 { 16.0 } else { 12.0 }; // in the numbers of the scene, since the filter goes through the transform
        g.push_filter_layer(Filter::from_primitive(FilterPrimitive::gaussian_blur(sigma, EdgeMode::None)));
        let (tops, bars): (Vec<_>, Vec<_>) = (0..3).map(|i| {
            let (m, part) = arc(i, t);
            let from = 0.75 * std::f64::consts::PI;
            (through(&wave(i, t)), Bow::new((m.0 as f64, m.1 as f64), (ARC.0 as f64, ARC.0 as f64), from, part as f64 * 1.5 * std::f64::consts::PI, 0.0).to_path(0.1))
        }).unzip();
        let links: Vec<BezPath> = s.links.iter().map(|l| {
            let mut b = BezPath::new();
            let p = |i: usize| (l[i] as f64, l[i + 1] as f64);
            b.move_to(p(0));
            b.curve_to(p(2), p(4), p(6));
            b
        }).collect();
        let cards: Vec<BezPath> = s.cards.iter().map(|c| RoundedRect::from_rect(Rect::new(c.x as f64, c.y as f64, (c.x + c.w) as f64, (c.y + c.h) as f64), c.r as f64).to_path(0.1)).collect();
        if ask.what == 2 {
            for i in 0..3 {
                g.set_paint(hex(WAVES[i], 1.0));
                g.set_stroke(round(12.0));
                g.stroke_path(&tops[i]);
                g.set_stroke(round(ARC.1 as f64));
                g.stroke_path(&bars[i]);
            }
        } else {
            g.set_paint(neon(t));
            g.set_stroke(round(12.0));
            links.iter().chain(&cards).for_each(|p| g.stroke_path(p));
        }
        g.pop_layer();
        g.flush();
        let mut soft = Pixmap::new(g.width(), g.height());
        g.render(&mut soft, &mut self.kept.0);

        let c = &mut self.c;
        c.reset();
        c.set_paint(hex(s.ground, 1.0));
        c.fill_rect(&Rect::new(0.0, 0.0, c.width() as f64, c.height() as f64));
        let sampler = ImageSampler { x_extend: Extend::Pad, y_extend: Extend::Pad, quality: ImageQuality::Medium, alpha: 1.0 };
        c.set_paint(Image { image: ImageSource::Pixmap(Arc::new(soft)), sampler });
        c.set_paint_transform(Affine::translate((0.0, -64.0)) * Affine::scale(4.0));
        c.set_blend_mode(BlendMode::new(Mix::Normal, Compose::Plus));
        c.fill_rect(&Rect::new(0.0, 0.0, c.width() as f64, c.height() as f64));
        c.set_blend_mode(BlendMode::default());
        c.reset_paint_transform();
        c.set_transform(place);
        if ask.what == 2 {
            for i in 0..3 {
                let m = arc(i, t).0;
                c.set_stroke(round(ARC.1 as f64));
                c.set_paint(hex(0x2a1650, 1.0));
                c.stroke_path(&Bow::new((m.0 as f64, m.1 as f64), (ARC.0 as f64, ARC.0 as f64), 0.75 * std::f64::consts::PI, 1.5 * std::f64::consts::PI, 0.0).to_path(0.1));
                c.set_paint(hex(WAVES[i], 1.0));
                c.stroke_path(&bars[i]);
                let mut under = tops[i].clone();
                under.line_to((2372.0, FOOT as f64 + 20.0));
                under.line_to((-20.0, FOOT as f64 + 20.0));
                under.close_path();
                c.set_paint(shades((0.0, 1000.0), (0.0, FOOT as f64), &[(0.0, hex(WAVES[i], 0.22)), (1.0, hex(s.ground, 0.22))], Extend::Pad));
                c.fill_path(&under);
                c.set_paint(hex(WAVES[i], 1.0));
                c.set_stroke(round(5.0));
                c.stroke_path(&tops[i]);
            }
        } else {
            c.set_paint(neon(t));
            c.set_stroke(round(4.0));
            links.iter().for_each(|l| c.stroke_path(l));
            for (i, d) in s.dots.iter().enumerate() {
                c.set_paint(hex(d.c, d.a));
                c.fill_path(&Circle::new(((d.x + 6.0 * (t * 2.0 + i as f32).sin()) as f64, d.y as f64), d.r as f64).to_path(0.1));
            }
            let mut shape = through(&s.path);
            shape.close_path();
            c.set_paint(hex(s.fill, s.alpha));
            c.fill_path(&shape);
            c.set_paint(hex(s.stroke, 1.0));
            c.set_stroke(Stroke::new(s.width as f64).with_caps(Cap::Butt).with_dashes(0.0, s.dash.map(|d| d as f64)));
            c.stroke_path(&shape);
            let half = s.n as f64 / 2.0;
            c.set_transform(place * Affine::translate((s.at.0 as f64, s.at.1 as f64)) * Affine::rotate(s.turn as f64) * Affine::scale(s.zoom as f64) * Affine::translate((-half, -half)));
            c.set_paint(Image { image: ImageSource::Pixmap(pic.clone()), sampler });
            c.fill_rect(&Rect::new(0.0, 0.0, s.n as f64, s.n as f64));
            c.set_transform(place);
            c.set_stroke(round(3.0));
            for (a, p) in s.cards.iter().zip(&cards) {
                c.set_paint(shades((0.0, a.y as f64), (0.0, (a.y + a.h) as f64), &[(0.0, hex(a.top, 1.0)), (1.0, hex(a.bottom, 1.0))], Extend::Pad));
                c.fill_path(p);
                c.set_paint(neon(t));
                c.stroke_path(p);
            }
        }
        c.flush();
        c.render(PixmapMut::new(c.width(), c.height(), out).unwrap(), &mut self.kept.1);
    }
}

fn main() {
    run(|s, ask, out| {
        let n = if ask.more.contains('4') { 4 } else { 1 };
        let mut pic = Pixmap::new(s.n as u16, s.n as u16);
        pic.data_as_u8_slice_mut().copy_from_slice(&s.pic);
        let (pic, high) = (Arc::new(pic), ask.h.div_ceil(n));
        let mut bands: Vec<Band> = (0..n).map(|i| {
            let (top, w) = (i * high, ask.w as u16);
            let h = high.min(ask.h - top) as u16;
            Band { top, c: RenderContext::new(w, h), small: RenderContext::new(w.div_ceil(4), h.div_ceil(4) + 32), kept: (Resources::new(), Resources::new()) }
        }).collect();
        let row = ask.w as usize * 4;
        move |t| std::thread::scope(|threads| {
            for (b, part) in bands.iter_mut().zip(out.chunks_mut(high as usize * row)) {
                let (ask, pic) = (&ask, &pic);
                if n == 1 { b.draw(s, ask, t, pic, part) } else { threads.spawn(move || b.draw(s, ask, t, pic, part)); }
            }
        })
    });
}
