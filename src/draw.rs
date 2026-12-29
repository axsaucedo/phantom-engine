//! Skia draws a scene, on the graphics card: shapes, light, text of all scripts, pictures and sparks. A node with a shader is a pass of gpu.rs between
//! two drawings of Skia. The words of SVG and CSS for paint and paths are read here too.
#![allow(deprecated)] // the older names for gradients, which are shorter
use crate::gpu::{Gpu, Pass};
use crate::scene::{self, At, Node, Scene, Shape};
use serde_json::Value;
use skia_safe::{gpu as sk, textlayout::*, *};
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

pub struct Draw {
    gpu: Gpu,
    context: sk::DirectContext,
    surface: Surface,
    pub size: (i32, i32),
    spark: Image,
    /// Light of shapes that stand still, by all that it depends on: the picture, its corner seen from the corner of the shape, and the last frame.
    lights: HashMap<u64, (Image, (f32, f32), u64)>,
    /// What the shaders of nodes draw into, by size.
    rooms: HashMap<(usize, usize), (Room, Image, u64)>,
    /// Shaders that were too dear, by their text and size, so that they are not tried again in every frame.
    refused: HashMap<(String, usize, usize), String>,
    frame: u64,
}
type Room = objc2::rc::Retained<objc2::runtime::ProtocolObject<dyn objc2_metal::MTLTexture>>;

/// 4 samples a pixel: with these the card fills any path by itself. Without them edges are a little smoother, and the processor draws a mask for each
/// path that is not simple: 200 waves of 60 points took 120 ms a frame and not 6.
fn wrap(gpu: &Gpu, context: &mut sk::DirectContext, size: (i32, i32)) -> Result<Surface, String> {
    // SAFETY: the picture lives in Gpu, and Skia keeps a hold of its own.
    let texture = unsafe { sk::backend_textures::make_mtl(size, sk::Mipmapped::Yes, &sk::mtl::TextureInfo::new(gpu.handles()[2]), "") };
    let props = SurfaceProps::new_with_text_properties(SurfacePropsFlags::empty(), PixelGeometry::Unknown, 0.0, 1.0);
    sk::surfaces::wrap_backend_texture(context, &texture, sk::SurfaceOrigin::TopLeft, 4, ColorType::RGBA8888, None, Some(&props)).ok_or("Skia cannot draw on the graphics card".into())
}

impl Draw {
    pub fn new((w, h): (u32, u32)) -> Result<Draw, String> {
        let size = (w.max(16), h.max(16));
        let gpu = Gpu::new((size.0 as usize, size.1 as usize))?;
        let [device, queue, _] = gpu.handles();
        // SAFETY: both are alive in Gpu, which lives as long as this.
        let mut context = sk::direct_contexts::make_metal(&unsafe { sk::mtl::BackendContext::new(device, queue) }, None).ok_or("Skia cannot use the graphics card")?;
        context.set_resource_cache_limit(96 << 20);
        let size = (size.0 as i32, size.1 as i32);
        let surface = wrap(&gpu, &mut context, size)?;
        // One spark, round and soft.
        let dot: Vec<u8> = (0..64 * 64).flat_map(|i| { let d = (((i % 64) as f32 - 31.5).powi(2) + ((i / 64) as f32 - 31.5).powi(2)) / 1024.0; [((1.0 - d).max(0.0).powi(2) * 255.0) as u8; 4] }).collect();
        let spark = images::raster_from_data(&ImageInfo::new((64, 64), ColorType::RGBA8888, AlphaType::Premul, None), Data::new_copy(&dot), 256).unwrap();
        Ok(Draw { gpu, context, surface, size, spark, lights: HashMap::new(), rooms: HashMap::new(), refused: HashMap::new(), frame: 0 })
    }

    pub fn resize(&mut self, (w, h): (u32, u32)) -> Result<(), String> {
        let size = (w.max(16) as i32, h.max(16) as i32);
        if size == self.size { return Ok(()) }
        self.gpu.resize((size.0 as usize, size.1 as usize))?;
        self.surface = wrap(&self.gpu, &mut self.context, size)?;
        self.size = size;
        self.lights.clear();
        self.rooms.clear();
        self.refused.clear();
        Ok(())
    }

    /// Whether a shader can be taken.
    pub fn check(&mut self, code: &str, values: &[(String, f32)]) -> Result<(), String> {
        self.gpu.check(code, values)
    }

    /// The scene at a time into out, which starts at a page of memory. What goes wrong on the way stands over the picture and is given back.
    pub fn frame(&mut self, s: &Scene, now: f32, out: &mut [u8]) -> Result<(), String> {
        objc2::rc::autoreleasepool(|_| {
            self.frame += 1;
            let wrong = self.scene(s, now).err().unwrap_or_default();
            let said = if s.wrong.is_empty() { &wrong } else { &s.wrong };
            if !said.is_empty() { self.oops(said) }
            self.hand_in();
            self.gpu.last(out)?;
            let now = self.frame;
            self.lights.retain(|_, l| l.2 == now);
            self.rooms.retain(|_, r| r.2 == now);
            LETTERS.with(|l| l.borrow_mut().tidy());
            self.context.perform_deferred_cleanup(std::time::Duration::from_secs(3), None);
            if wrong.is_empty() { Ok(()) } else { Err(wrong) }
        })
    }

    /// What Skia was told goes to the queue, before anything that is handed in after it.
    fn hand_in(&mut self) {
        let _ = self.context.flush_and_submit_surface(&mut self.surface, None);
    }

    fn scene(&mut self, s: &Scene, now: f32) -> Result<(), String> {
        let mut surface = self.surface.clone();
        let c = surface.canvas();
        c.restore_to_count(1);
        c.reset_matrix().clear(Color::TRANSPARENT);
        c.draw_paint(&paint(&s.background, Rect::from_wh(self.size.0 as f32, self.size.1 as f32), 1.0, BlendMode::SrcOver));
        let mut wrong = Ok(());
        // The groups that cut off, and where each of them ends.
        let mut cuts: Vec<usize> = vec![];
        let places = s.places(now, self.size);
        let mut i = 0;
        while i < s.nodes.len() {
            while cuts.last().is_some_and(|end| i >= *end) { cuts.pop(); c.restore(); }
            let (n, p) = (&s.nodes[i], &places[i]);
            if !p.seen || p.alpha <= 0.0 { i = s.ends[i]; continue }
            let kind = n.kind();
            c.set_matrix(&matrix(&p.at).into());
            match kind {
                "group" => if n.clips {
                    c.save();
                    c.clip_rect(Rect::from_wh(s.num(n, scene::W, now), s.num(n, scene::H, now)), None, true);
                    cuts.push(s.ends[i]);
                },
                "image" => self.image(c, n, s, p.alpha, p.blend, now),
                "particles" => { c.reset_matrix(); self.sparks(c, n, &p.at, p.alpha, p.blend, now) }
                "shader" => if let Err(e) = self.shader(c, s, n, p, now) && wrong.is_ok() { wrong = Err(format!("the shader{}: {e}", if n.id.starts_with('~') { String::new() } else { format!(" \"{}\"", n.id) })) },
                _ => if let Some(shape) = s.shape(n, now) { self.shape(c, s, n, &shape, p, now) },
            }
            i += 1;
        }
        c.restore_to_count(1);
        c.reset_matrix();
        wrong
    }

    fn shape(&mut self, c: &Canvas, s: &Scene, n: &Node, shape: &Shape, p: &scene::Place, now: f32) {
        let (b, look) = (shape.bounds(), &n.look);
        let wide = s.num(n, scene::STROKE, now);
        let line = look.stroke.as_ref().filter(|_| wide > 0.0);
        if let Some((ink, size, power)) = &look.glow {
            let ink = ink.as_ref().or(line).or(look.fill.as_ref());
            if let Some(ink) = ink { self.light(c, shape, &p.at, (ink, line.map(|_| wide)), look, s.num(n, scene::DASH, now), (*size, power * p.alpha)) }
        }
        // Where a line lies on its own filling, both fade as one.
        let both = look.fill.is_some() && line.is_some() && (p.alpha < 1.0 || p.blend != BlendMode::SrcOver);
        let (alpha, blend) = if both { (1.0, BlendMode::SrcOver) } else { (p.alpha, p.blend) };
        if both {
            let mut all = Paint::default();
            all.set_alpha_f(p.alpha).set_blend_mode(p.blend);
            c.save_layer(&canvas::SaveLayerRec::default().bounds(&b.with_outset((wide, wide))).paint(&all));
        }
        match shape {
            Shape::Text(l) if !n.pieces.is_empty() => pieces(c, l, n, s.num(n, scene::FONT, now), &|ink| paint(ink, b, alpha, blend)),
            _ => if let Some(f) = &look.fill { put(c, shape, &paint(f, b, alpha, blend)) }
        }
        if let Some(l) = line { put(c, shape, &stroke(paint(l, b, alpha, blend), wide, look, s.num(n, scene::DASH, now))) }
        if both { c.restore(); }
    }

    /// Light round a shape: drawn into a picture of a quarter of the size and only as far as it reaches, blurred there, and added to what is there.
    /// It is as round under any scale. That of a shape that stands still or only moves is kept.
    #[allow(clippy::too_many_arguments)]
    fn light(&mut self, c: &Canvas, shape: &Shape, at: &At, (ink, wide): (&Ink, Option<f32>), look: &Look, dash: f32, (size, power): (f32, f32)) {
        const S: f32 = 4.0;
        let k = at.grow();
        let reach = (size * k).clamp(1.0, 400.0);
        let b = shape.bounds();
        let w = wide.unwrap_or(0.0);
        let more = reach * 1.5 + S;
        let r = at.bounds(b.with_outset((w / 2.0, w / 2.0))).with_outset((more, more));
        // What is further outside than the light reaches is not seen.
        let mut seen = r;
        if !seen.intersect(Rect::from_wh(self.size.0 as f32, self.size.1 as f32).with_outset((more, more))) { return }
        // Seen from the corner of the shape, so that moving it changes nothing, but for the part that is cut off by the window.
        let q = Rect::from_ltrb(((seen.left - at.x) / S).floor(), ((seen.top - at.y) / S).floor(), ((seen.right - at.x) / S).ceil(), ((seen.bottom - at.y) / S).ceil());
        let mut key = DefaultHasher::new();
        shape.hash(&mut key);
        ink.hash(&mut key);
        for v in [at.a, at.b, at.c, at.d, reach, w, wide.is_some() as u8 as f32, dash, q.left, q.top, q.right, q.bottom] { v.to_bits().hash(&mut key) }
        look.dash.iter().for_each(|d| d.to_bits().hash(&mut key));
        (look.cap as u8, look.join as u8).hash(&mut key);
        let key = key.finish();
        let frame = self.frame;
        if !self.lights.contains_key(&key) {
            let size = (q.width() as i32, q.height() as i32);
            let mut room = |kind, samples: usize| sk::surfaces::render_target(&mut self.context, sk::Budgeted::Yes, &ImageInfo::new(size, kind, AlphaType::Premul, None), samples, sk::SurfaceOrigin::TopLeft, None, None, None);
            // Finer steps than 8 bits, since what is dark here is made large and brighter.
            let (Some(mut small), Some(mut soft)) = (room(ColorType::RGBA8888, 4), room(ColorType::RGBAF16, 0)) else { return };
            let i = small.canvas();
            i.clear(Color::TRANSPARENT).translate((-q.left, -q.top)).scale((1.0 / S, 1.0 / S)).concat(&matrix(&At { x: 0.0, y: 0.0, ..*at }));
            let p = paint(ink, b, 1.0, BlendMode::SrcOver);
            put(i, shape, &match wide { Some(w) => stroke(p, w + 2.0 / k.max(1e-6), look, dash), None => p });
            // As wide as two rounds of taking the mean of neighbours, which the look was made with.
            let radius = (reach / S / 2.0).round().max(1.0);
            let sigma = (((2.0 * radius + 1.0).powi(2) - 1.0) / 6.0).sqrt();
            let mut p = Paint::default();
            p.set_image_filter(image_filters::blur((sigma, sigma), None, None, image_filters::CropRect::default())).set_blend_mode(BlendMode::Src);
            soft.canvas().draw_image(small.image_snapshot(), (0, 0), Some(&p));
            self.lights.insert(key, (soft.image_snapshot(), (q.left, q.top), frame));
        }
        let l = self.lights.get_mut(&key).unwrap();
        l.2 = frame;
        let mut p = Paint::default();
        let f = power * 1.6;
        p.set_blend_mode(BlendMode::Plus).set_dither(true);
        p.set_color_filter(color_filters::matrix_row_major(&[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, f, 0.0], None));
        let m = Matrix::scale_translate((S, S), (at.x + l.1.0 * S, at.y + l.1.1 * S));
        c.save();
        c.set_matrix(&m.into());
        c.draw_image_with_sampling_options(&l.0, (0, 0), FilterMode::Linear, Some(&p));
        c.restore();
    }

    fn image(&self, c: &Canvas, n: &Node, s: &Scene, alpha: f32, blend: BlendMode, now: f32) {
        let Some(pic) = &n.pic else { return };
        let to = Rect::from_wh(s.num(n, scene::W, now), s.num(n, scene::H, now));
        if to.is_empty() { return }
        let mut p = Paint::default();
        p.set_anti_alias(true).set_alpha_f(alpha).set_blend_mode(blend);
        match &**pic {
            Pic::Pixels(i) => { c.draw_image_rect_with_sampling_options(i, None, to, SamplingOptions::new(FilterMode::Linear, MipmapMode::Linear), &p); }
            Pic::Svg(dom, own, size) => {
                c.save();
                if alpha < 1.0 || blend != BlendMode::SrcOver { c.save_layer(&canvas::SaveLayerRec::default().bounds(&to).paint(&p)); }
                c.clip_rect(to, None, true);
                let mut dom = dom.borrow_mut();
                // One with a size of its own is stretched, and one without fills the room that it is given.
                if *own { c.scale((to.width() / size.0, to.height() / size.1)); dom.set_container_size(*size) } else { dom.set_container_size((to.width(), to.height())) }
                dom.render(c);
                c.restore();
                if alpha < 1.0 || blend != BlendMode::SrcOver { c.restore(); }
            }
        }
    }

    /// Each spark is a function of its number and the time, so nothing is kept from frame to frame.
    fn sparks(&self, c: &Canvas, n: &Node, t: &At, alpha: f32, blend: BlendMode, now: f32) {
        let span = |k: &str, a: f32, b: f32| match n.v.get(k) { Some(Value::Array(v)) => (v.first().and_then(Value::as_f64).unwrap_or(a as f64) as f32, v.get(1).and_then(Value::as_f64).unwrap_or(b as f64) as f32), Some(v) => { let v = v.as_f64().unwrap_or(0.0) as f32; (v, v) } None => (a, b) };
        let life = span("life", 1000.0, 2000.0);
        let life = (life.0 / 1000.0, life.1 / 1000.0);
        let (speed, size, end) = (span("speed", 40.0, 120.0), span("size", 2.0, 5.0), span("sizeEnd", 0.0, 0.0));
        let raw = |k: &str, or: f32| n.v.get(k).and_then(Value::as_f64).map_or(or, |v| v as f32);
        let (rate, dir, spread, fall) = (raw("rate", 100.0).clamp(0.0, 50000.0), raw("direction", -90.0).to_radians(), raw("spread", 360.0).to_radians(), raw("gravity", 0.0));
        let of = |k: &str| n.v.get(k).and_then(|v| ink(v).ok()).and_then(|i| if let Ink::Flat(c) = i { Some(c) } else { None });
        let a = of("color").unwrap_or([1.0, 0.369, 0.529, 1.0]);
        let b = of("colorEnd").unwrap_or(a);
        let (bw, bh, long) = (raw("width", 0.0), raw("height", 0.0), raw("stretch", 1.0).clamp(1.0, 100.0));
        let age = now - n.since;
        // Those of a burst are all born at once, the others one after the other.
        let burst = raw("burst", 0.0).clamp(0.0, 50000.0) as u32;
        let rate = if burst > 0 { 0.0 } else { rate };
        let (first, last) = if burst > 0 { (0, burst) } else { (((age - life.0.max(life.1)) * rate).max(0.0) as u32, (age.max(0.0) * rate) as u32) };
        let k = t.a.hypot(t.b).max(t.grow().min(1.0));
        let (mut spots, mut colours) = (vec![], vec![]);
        for p in first..last {
            let r = |s: u32| { let v = (p ^ s.wrapping_mul(0x9e37_79b9)).wrapping_mul(0x85eb_ca6b); let v = (v ^ v >> 13).wrapping_mul(0xc2b2_ae35); (v ^ v >> 16) as f32 / u32::MAX as f32 };
            let mix = |s: (f32, f32), x: u32| s.0 + (s.1 - s.0) * r(x);
            let (old, whole) = (if burst > 0 { age } else { age - p as f32 / rate }, mix(life, 1).max(0.01));
            let part = old / whole;
            if !(0.0..1.0).contains(&part) { continue }
            let (to, fast) = (dir + (r(2) - 0.5) * spread, mix(speed, 3));
            let (x, y) = t.map(r(4) * bw + to.cos() * fast * old, r(5) * bh + to.sin() * fast * old + 0.5 * fall * old * old);
            let s = ((mix(size, 6) * (1.0 - part) + mix(end, 7) * part) * k).max(0.3);
            let solid = (a[3] + (b[3] - a[3]) * part) * alpha * (1.0 - part * part) * (part * 12.0).min(1.0);
            // Along the way that it flies, for one that is drawn as a streak.
            let (u, v) = (to.cos() * fast, to.sin() * fast + fall * old);
            let (u, v) = (t.a * u + t.c * v, t.b * u + t.d * v);
            let far = u.hypot(v);
            let (u, v) = if far > 1e-3 { (u / far, v / far) } else { (1.0, 0.0) };
            let (e, f) = ((u * s * long, v * s * long), (-v * s, u * s));
            spots.extend([(x - e.0 - f.0, y - e.1 - f.1), (x + e.0 - f.0, y + e.1 - f.1), (x - e.0 + f.0, y - e.1 + f.1), (x + e.0 + f.0, y + e.1 + f.1)].map(Point::from));
            let of = |i: usize| a[i] + (b[i] - a[i]) * part;
            colours.extend([Color4f::new(of(0), of(1), of(2), solid.clamp(0.0, 1.0)).to_color(); 4]);
        }
        let mut p = Paint::default();
        // Light on light, which is what sparks are, unless their author says otherwise.
        p.set_blend_mode(if n.look.blend.is_none() && blend == BlendMode::SrcOver { BlendMode::Plus } else { blend });
        p.set_shader(self.spark.to_shader(None, SamplingOptions::from(FilterMode::Linear), None));
        for (spots, colours) in spots.chunks(60_000).zip(colours.chunks(60_000)) {
            let corners: Vec<Point> = [(0.0, 0.0), (64.0, 0.0), (0.0, 64.0), (64.0, 64.0)].map(Point::from).into_iter().cycle().take(spots.len()).collect();
            let order: Vec<u16> = (0..spots.len() as u16 / 4).flat_map(|i| [0, 1, 2, 2, 1, 3].map(|k| i * 4 + k)).collect();
            c.draw_vertices(&Vertices::new_copy(vertices::VertexMode::Triangles, spots, &corners, colours, Some(&order)), BlendMode::Modulate, &p);
        }
    }

    /// A shader sees all that is under it, draws a picture as large as its node, and Skia lays that down as it lays down any picture.
    fn shader(&mut self, c: &Canvas, s: &Scene, n: &Node, p: &scene::Place, now: f32) -> Result<(), String> {
        let (w, h, at) = (s.num(n, scene::W, now), s.num(n, scene::H, now), &p.at);
        let Some(back) = at.back() else { return Ok(()) };
        if w <= 0.0 || h <= 0.0 { return Ok(()) }
        let (ww, wh) = (self.size.0 as f32, self.size.1 as f32);
        let (sx, sy) = (at.a.hypot(at.b), at.c.hypot(at.d));
        // One that stands upright is worked out for the very pixels of the window, and only for those that are seen.
        let upright = at.b == 0.0 && at.c == 0.0 && at.a > 0.0 && at.d > 0.0;
        let (corner, size, full, from) = if upright {
            let (x0, y0) = (at.x.max(0.0).floor(), at.y.max(0.0).floor());
            let (x1, y1) = ((at.x + w * at.a).min(ww).ceil(), (at.y + h * at.d).min(wh).ceil());
            if x1 <= x0 || y1 <= y0 { return Ok(()) }
            ((x0, y0), ((x1 - x0) as usize, (y1 - y0) as usize), (w * at.a, h * at.d), (x0 - at.x, y0 - at.y))
        } else {
            let most = 2.0 * ww.max(wh);
            let size = ((w * sx).clamp(1.0, most).ceil(), (h * sy).clamp(1.0, most).ceil());
            ((0.0, 0.0), (size.0 as usize, size.1 as usize), size, (0.0, 0.0))
        };
        let key = (n.str("code").to_string(), size.0, size.1);
        if let Some(e) = self.refused.get(&key) { return Err(e.clone()) }
        let m = back.map(s.mouse.0, s.mouse.1);
        let (o, r, d) = (at.map(0.0, 0.0), at.map(w, 0.0), at.map(0.0, h));
        let pass = Pass {
            code: n.str("code"), values: &n.values, size, full, from, time: now - n.since, mouse: (m.0 / w * full.0, full.1 - m.1 / h * full.1),
            under: [o.0 / ww, o.1 / wh, (r.0 - o.0) / ww, (r.1 - o.1) / wh, (d.0 - o.0) / ww, (d.1 - o.1) / wh],
        };
        self.hand_in();
        if !self.rooms.contains_key(&size) {
            let room = self.gpu.room(size)?;
            // SAFETY: the picture lives beside the image in self.rooms, and Skia keeps a hold of its own.
            let texture = unsafe { sk::backend_textures::make_mtl((size.0 as i32, size.1 as i32), sk::Mipmapped::No, &sk::mtl::TextureInfo::new(objc2::rc::Retained::as_ptr(&room).cast()), "") };
            let image = sk::images::borrow_texture_from(&mut self.context, &texture, sk::SurfaceOrigin::TopLeft, ColorType::RGBA8888, AlphaType::Premul, None).ok_or("Skia cannot use what the shader drew")?;
            self.rooms.insert(size, (room, image, 0));
        }
        let room = self.rooms.get_mut(&size).unwrap();
        room.2 = self.frame;
        if let Err(e) = self.gpu.pass(&pass, &room.0) { self.refused.insert(key, e.clone()); return Err(e) }
        let mut q = Paint::default();
        q.set_anti_alias(true).set_alpha_f(p.alpha).set_blend_mode(p.blend);
        c.save();
        c.clip_rect(Rect::from_wh(w, h), None, true);
        if upright {
            c.reset_matrix().draw_image_with_sampling_options(&room.1, corner, FilterMode::Nearest, Some(&q));
        } else {
            c.draw_image_rect_with_sampling_options(&room.1, None, Rect::from_wh(w, h), SamplingOptions::from(FilterMode::Linear), &q);
        }
        c.restore();
        Ok(())
    }

    /// What is wrong, over the last good scene.
    fn oops(&mut self, text: &str) {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let k = (w / 1600.0).clamp(0.5, 1.5);
        let short: String = text.chars().take(1200).collect();
        let l = lay(&short, &[], 24.0 * k, 450.0, Some((w - 140.0 * k).max(50.0)), 0.0, 1.4, 0, false);
        let all = Rect::from_xywh(40.0 * k, 40.0 * k, w - 80.0 * k, (l.area.height() + 48.0 * k).min(h - 80.0 * k).max(20.0));
        let c = self.surface.canvas();
        c.reset_matrix();
        let mut p = Paint::new(Color4f::new(0.063, 0.031, 0.118, 0.95), None);
        c.draw_round_rect(all, 18.0 * k, 18.0 * k, p.set_anti_alias(true));
        let mut p = Paint::new(Color4f::new(1.0, 0.231, 0.306, 1.0), None);
        c.draw_round_rect(all, 18.0 * k, 18.0 * k, p.set_anti_alias(true).set_style(PaintStyle::Stroke).set_stroke_width(2.0));
        c.save();
        c.clip_rect(all, None, true).translate((70.0 * k, 64.0 * k));
        put(c, &Shape::Text(l), Paint::new(Color4f::new(0.945, 0.918, 1.0, 1.0), None).set_anti_alias(true));
        c.restore();
    }
}

fn matrix(a: &At) -> Matrix {
    Matrix::new_all(a.a, a.c, a.x, a.b, a.d, a.y, 0.0, 0.0, 1.0)
}

fn put(c: &Canvas, s: &Shape, p: &Paint) {
    match s {
        Shape::Round(r) if r.is_rect() => { c.draw_rect(r.rect(), p); }
        Shape::Round(r) => { c.draw_rrect(r, p); }
        Shape::Oval(r) => { c.draw_oval(r, p); }
        Shape::Path(l) => { c.draw_path(l, p); }
        // Large letters are drawn as the shapes that they are, since Skia makes pictures of letters only up to a size, and soft ones before that.
        Shape::Text(l) => match l.outline.as_ref().filter(|_| { let m = c.local_to_device_as_3x3(); l.size * m.scale_y().hypot(m.skew_x()) > 100.0 }) {
            Some(o) => { c.draw_path(o, p); }
            None => l.runs.iter().for_each(|b| { c.draw_text_blob(&b.0, (0, 0), p); }),
        },
    }
}

/// Unlike a plain text it has no shapes for very large letters, so those over 100 pixels are a little softer.
/// A text of several styles: the grounds, the letters over them, and a thin line under each link.
fn pieces(c: &Canvas, l: &Laid, n: &Node, size: f32, paint: &dyn Fn(&Ink) -> Paint) {
    let ink = |i: usize| n.pieces[i].fill.as_ref().or(n.look.fill.as_ref());
    for (r, i) in &l.boxes {
        let Some(back) = &n.pieces[*i].back else { continue };
        c.draw_round_rect(Rect::from_ltrb(r.left - PAD * size, r.top + 0.04 * size, r.right + PAD * size, r.bottom), 0.27 * size, 0.27 * size, &paint(back));
    }
    for (b, i) in &l.runs { if let Some(f) = ink(*i) { c.draw_text_blob(b, (0, 0), &paint(f)); } }
    for (r, i) in l.boxes.iter().filter(|b| n.pieces[b.1].link.is_some()) {
        let Some(f) = ink(*i) else { continue };
        let mut p = paint(f);
        p.set_alpha_f(p.alpha_f() * 0.5);
        c.draw_rect(Rect::from_xywh(r.left, r.top + 1.2 * size, r.width(), 0.058 * size), &p);
    }
}

/// The paint of a line.
pub fn stroke(mut p: Paint, wide: f32, look: &Look, dash: f32) -> Paint {
    p.set_style(PaintStyle::Stroke).set_stroke_width(wide).set_stroke_cap(look.cap).set_stroke_join(look.join).set_stroke_miter(10.0);
    if !look.dash.is_empty() { p.set_path_effect(PathEffect::dash(&look.dash, dash)); }
    p
}

/// How a node is painted, read once.
#[derive(Clone)]
pub struct Look {
    pub fill: Option<Ink>,
    pub stroke: Option<Ink>,
    /// Its own colour, how far it reaches, and how strong it is.
    pub glow: Option<(Option<Ink>, f32, f32)>,
    pub dash: Vec<f32>,
    pub cap: PaintCap,
    pub join: PaintJoin,
    pub blend: Option<BlendMode>,
}

pub enum Pic {
    Pixels(Image),
    /// Whether it has a size of its own, and that or the size of its viewBox.
    Svg(RefCell<svg::Dom>, bool, (f32, f32)),
}

/// The most points of a picture, which is more than the largest cameras in common use make. They take 600 MB.
const MOST: i64 = 150_000_000;

/// Only of a file, since a device or a pipe that a scene names can go on for ever.
fn bytes(file: &str) -> Result<Vec<u8>, String> {
    if std::fs::metadata(file).is_ok_and(|m| !m.is_file()) { return Err(format!("\"src\" {file}: it is not a file")) }
    std::fs::read(file).map_err(|e| format!("\"src\" {file}: {e}"))
}

impl Pic {
    pub fn read(file: &str) -> Result<Pic, String> {
        let bytes = bytes(file)?;
        let start = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]).into_owned();
        if let Some(at) = start.find("<svg") {
            let dom = svg::Dom::from_bytes(&bytes, FontMgr::new()).map_err(|_| format!("\"src\" {file}: this SVG file cannot be read. Is it well formed?"))?;
            let own = dom.root().intrinsic_size();
            let head = &start[at..start[at..].find('>').map_or(start.len(), |e| at + e)];
            let view: Vec<f32> = head.split_once("viewBox").map_or(vec![], |v| v.1.trim_start_matches(['=', ' ']).trim_start_matches(['"', '\'']).split(['"', '\'']).next().unwrap_or("").split([' ', ',']).filter_map(|n| n.parse().ok()).collect());
            let good = view.len() == 4 && view[2] > 0.0 && view[3] > 0.0;
            if head.contains("viewBox") && !good { return Err(format!("\"src\" {file}: its viewBox is not four numbers, such as viewBox=\"0 0 100 100\"")) }
            return match (own.width > 0.0 && own.height > 0.0, good) {
                (true, _) => Ok(Pic::Svg(RefCell::new(dom), true, (own.width, own.height))),
                (_, true) => Ok(Pic::Svg(RefCell::new(dom), false, (view[2], view[3]))),
                _ => Err(format!("\"src\" {file}: this SVG says neither width and height nor a viewBox, so nobody knows its size")),
            };
        }
        let none = || format!("\"src\" {file}: it must be a PNG, JPEG or SVG file");
        let i = Image::from_encoded(Data::new_copy(&bytes)).ok_or_else(none)?;
        // Its size stands at its start. A file of 400 KB can hold 400 million points, and each takes 4 bytes.
        if i.width() as i64 * i.height() as i64 > MOST { return Err(format!("\"src\" {file}: it has {} by {} points, and {} million in all are the most", i.width(), i.height(), MOST / 1_000_000)) }
        i.make_raster_image(None, None).map(Pic::Pixels).ok_or_else(none)
    }
    /// How large the picture in a file is. One of pixels says so at its start and is not unpacked for it.
    pub fn measure(file: &str) -> Result<(f32, f32), String> {
        let bytes = bytes(file)?;
        match Image::from_encoded(Data::new_copy(&bytes)) { Some(i) => Ok((i.width() as f32, i.height() as f32)), None => Pic::read(file).map(|p| p.size()) }
    }
    pub fn size(&self) -> (f32, f32) {
        match self { Pic::Pixels(i) => (i.width() as f32, i.height() as f32), Pic::Svg(_, _, s) => *s }
    }
}

// Letters.

/// A part of a text with a look of its own. What it does not say is that of its node.
#[derive(Clone, Default)]
pub struct Piece {
    text: String,
    size: Option<f32>,
    weight: Option<f32>,
    mono: Option<bool>,
    fill: Option<Ink>,
    /// The colour of the ground behind it, as behind code.
    back: Option<Ink>,
    pub link: Option<String>,
}

/// How far a ground reaches out to both sides, in sizes of the letters.
const PAD: f32 = 0.23;

/// What "text" says: a text, or a list of texts and pieces. All the words, and the pieces if there are any.
pub fn told(v: &Value) -> Result<(String, Vec<Piece>), String> {
    const HAS: [&str; 7] = ["text", "fontSize", "fontWeight", "fontFamily", "fill", "back", "link"];
    let list = match v { Value::String(s) => return Ok((s.clone(), vec![])), Value::Array(a) => a, _ => return Err("\"text\" must be a text, or a list of texts and pieces".into()) };
    let all = list.iter().map(|v| {
        let o = match v { Value::String(s) => return Ok(Piece { text: s.clone(), ..Piece::default() }), Value::Object(o) => o, _ => return Err(format!("a piece of a text is a text or an object such as {{ \"text\": \"bold\", \"fontWeight\": 700 }}, and this is {v}")) };
        if let Some(k) = o.keys().find(|k| !HAS.contains(&k.as_str())) { return Err(format!("a piece of a text has no \"{k}\". It has: {}", HAS.join(" "))) }
        let words = |k: &str| o.get(k).map(|v| v.as_str().map(String::from).ok_or(format!("\"{k}\" of a piece must be a text, and is {v}"))).transpose();
        let number = |k: &str| o.get(k).map(|v| v.as_f64().filter(|n| *n > 0.0 && *n <= 1e5).map(|n| n as f32).ok_or(format!("\"{k}\" of a piece must be a number over 0, and is {v}"))).transpose();
        let paint = |k: &str| o.get(k).map(|v| ink(v).map_err(|e| format!("\"{k}\" of a piece: {e}"))).transpose();
        Ok(Piece { text: words("text")?.ok_or(format!("a piece needs \"text\", and this is {v}"))?, size: number("fontSize")?, weight: number("fontWeight")?, mono: words("fontFamily")?.map(|f| f == "mono"), fill: paint("fill")?, back: paint("back")?, link: words("link")?.filter(|l| !l.is_empty()) })
    }).collect::<Result<Vec<Piece>, String>>()?;
    Ok((all.iter().map(|p| p.text.as_str()).collect(), all))
}

/// Text that is laid out: its letters with their places, how wide its longest line is, and the box round all lines.
pub struct Laid {
    /// Letters, and the piece that they belong to.
    runs: Vec<(TextBlob, usize)>,
    /// Where the pieces with a ground or a link stand, one box for each line that they are in.
    pub boxes: Vec<(Rect, usize)>,
    pub width: f32,
    pub area: Rect,
    size: f32,
    /// All letters as one shape, if they have shapes. Pictures such as emoji have none.
    outline: Option<Path>,
    key: u64,
}

struct Letters {
    fonts: FontCollection,
    provider: TypefaceFontProvider,
    /// The rounded letters, and those of one width.
    faces: [Option<Typeface>; 2],
    weights: Vec<(u32, bool)>,
    kept: HashMap<u64, (Rc<Laid>, u64)>,
    turn: u64,
}

impl Piece {
    /// Where its last letter begins, which carries the room behind it, or its end if that letter may be made of several signs.
    fn tail(&self) -> usize {
        match self.text.chars().next_back() { Some(c) if c == ' ' || c.is_ascii_graphic() || ('\u{3000}'..'\u{fb00}').contains(&c) => self.text.len() - c.len_utf8(), _ => self.text.len() }
    }
}

/// The room behind a piece, for its own ground and for that of the next one. As space behind a letter it falls away at the end of a line, so that code at the
/// start of the next one stands where all lines begin.
fn behind(pieces: &[Piece], i: usize, size: f32) -> f32 {
    pieces[i..].iter().take(2).filter(|p| p.back.is_some()).count() as f32 * PAD * size
}

thread_local!(static LETTERS: RefCell<Letters> = RefCell::new(Letters::new()));

/// Lays text out. Without a width nothing is wrapped, and the lines stand round x by align: 0 to its right, 1 to its left.
/// Where each letter of one line stands, in the order of the text: from which unit of JavaScript to which, its left edge, how wide it is, and whether it
/// is read to the left. A letter is what a person sees as one.
pub fn letters(text: &str, size: f32, weight: f32, mono: bool) -> Vec<(usize, usize, f32, f32, bool)> {
    let mut p = LETTERS.with(|l| l.borrow_mut().paragraph(text, &[], size.clamp(0.1, 1e5), weight, 0.0, 1.3, 0, mono));
    p.layout(f32::INFINITY);
    let (mut out, mut at, long) = (vec![], 0, text.encode_utf16().count());
    while at < long {
        let Some(g) = p.get_glyph_info_at_utf16_offset(at) else { break };
        let (r, b) = (g.grapheme_cluster_text_range, g.grapheme_layout_bounds);
        out.push((at, r.end.max(at + 1), b.left, b.width(), g.text_direction == TextDirection::RTL));
        at = r.end.max(at + 1);
    }
    out
}

/// Where a text breaks that is wrapped in a width: from which unit of JavaScript to which, without the sign that ends a line, and how wide each line is.
pub fn lines((text, pieces): &(String, Vec<Piece>), size: f32, weight: f32, width: f32, mono: bool) -> Vec<(usize, usize, f32)> {
    let mut p = LETTERS.with(|l| l.borrow_mut().paragraph(text, pieces, size.clamp(0.1, 1e5), weight, 0.0, 1.3, 0, mono));
    p.layout(width.max(1.0));
    let units: Vec<u16> = text.encode_utf16().collect();
    let all: Vec<(usize, f32)> = p.get_line_metrics().iter().map(|l| (l.start_index.min(units.len()), l.width as f32)).collect();
    if all.is_empty() { return vec![(0, units.len(), 0.0)] }
    let ends = all.iter().skip(1).map(|l| l.0).chain([units.len()]).enumerate();
    // The last line has no sign at its end, or there would be one more.
    all.iter().zip(ends).map(|(l, (i, end))| (l.0, if i + 1 < all.len() && end > l.0 && units[end - 1] == b'\n' as u16 { end - 1 } else { end }, l.1)).collect()
}

#[allow(clippy::too_many_arguments)]
pub fn lay(text: &str, pieces: &[Piece], size: f32, weight: f32, width: Option<f32>, align: f32, tall: f32, most: usize, mono: bool) -> Rc<Laid> {
    LETTERS.with(|l| l.borrow_mut().lay(text, pieces, size, weight, width, align, tall, most, mono))
}

impl Letters {
    fn new() -> Letters {
        // The system's rounded letters, and all fonts of the system behind them for other scripts.
        let system = FontMgr::new();
        let faces = ["Rounded", "Mono"].map(|f| std::fs::read(format!("/System/Library/Fonts/SFNS{f}.ttf")).ok().and_then(|mut b| {
            // The table for the space between letters by size: Skia would put in that for 12 points at every size. Under another name nobody finds it.
            if let Some(t) = b.get_mut(12..4096).and_then(|h| h.chunks_exact_mut(16).find(|t| t.starts_with(b"trak"))) { t[..4].copy_from_slice(b"none") }
            system.new_from_data(Data::new_copy(&b), None)
        }));
        let provider = TypefaceFontProvider::new();
        let mut fonts = FontCollection::new();
        fonts.set_asset_font_manager(Some(provider.clone().into()));
        fonts.set_default_font_manager(system, None);
        Letters { fonts, provider, faces, weights: vec![], kept: HashMap::new(), turn: 0 }
    }

    fn tidy(&mut self) {
        self.turn += 1;
        let turn = self.turn;
        if self.kept.len() > 300 { self.kept.retain(|_, k| k.1 + 100 > turn) }
    }

    #[allow(clippy::too_many_arguments)]
    fn lay(&mut self, text: &str, pieces: &[Piece], size: f32, weight: f32, width: Option<f32>, align: f32, tall: f32, most: usize, mono: bool) -> Rc<Laid> {
        let mut key = DefaultHasher::new();
        text.hash(&mut key);
        for v in [size, weight, width.unwrap_or(-1.0), align, tall, most as f32, mono as u8 as f32] { v.to_bits().hash(&mut key) }
        for p in pieces { (&p.text, p.size.map(f32::to_bits), p.weight.map(f32::to_bits), p.mono, p.back.is_some(), p.link.is_some()).hash(&mut key) }
        let (key, turn) = (key.finish(), self.turn);
        if let Some(k) = self.kept.get_mut(&key) { k.1 = turn; return k.0.clone() }
        let made = Rc::new(self.make(text, pieces, size.clamp(0.1, 1e5), weight, width, align, tall, most, mono, key));
        // Words that are only measured come without a frame that would tidy them away.
        if self.kept.len() > 3000 { self.kept.clear() }
        self.kept.insert(key, (made.clone(), turn));
        made
    }

    /// The name of the font of a weight.
    fn family(&mut self, weight: f32, mono: bool) -> (u32, String) {
        let w = weight.clamp(100.0, 900.0) as u32;
        let family = format!("e2d {w} {mono}");
        if !self.weights.contains(&(w, mono)) && let Some(f) = &self.faces[mono as usize] {
            let axis = [font_arguments::variation_position::Coordinate { axis: FourByteTag::from_chars('w', 'g', 'h', 't'), value: w as f32 }];
            let made = f.clone_with_arguments(&skia_safe::FontArguments::new().set_variation_design_position(font_arguments::VariationPosition { coordinates: &axis }));
            self.provider.register_typeface(made.unwrap_or(f.clone()), family.as_str());
            self.weights.push((w, mono));
        }
        (w, family)
    }

    /// The text with its fonts, before it has a width.
    #[allow(clippy::too_many_arguments)]
    fn paragraph(&mut self, text: &str, pieces: &[Piece], size: f32, weight: f32, align: f32, tall: f32, most: usize, mono: bool) -> Paragraph {
        let (w, family) = self.family(weight, mono);
        let own: Vec<(u32, String)> = pieces.iter().map(|p| self.family(p.weight.unwrap_or(weight), p.mono.unwrap_or(mono))).collect();
        let mut line = StrutStyle::new();
        line.set_font_families(&[&family]).set_font_size(size).set_height(tall).set_height_override(true).set_strut_enabled(true).set_force_strut_height(true);
        let mut all = ParagraphStyle::new();
        all.set_strut_style(line).set_text_align(match align { 0.0 => TextAlign::Left, 1.0 => TextAlign::Right, _ => TextAlign::Center }).turn_hinting_off().set_apply_rounding_hack(false).set_replace_tab_characters(true);
        if most > 0 { all.set_max_lines(most).set_ellipsis("…"); }
        let style = |size: f32, (w, family): &(u32, String), room: f32| {
            let mut style = TextStyle::new();
            style.set_font_size(size).set_font_families(&[family]).set_subpixel(true).set_letter_spacing(room).set_font_style(FontStyle::new(font_style::Weight::from(*w as i32), font_style::Width::NORMAL, font_style::Slant::Upright));
            style
        };
        let mut b = ParagraphBuilder::new(&all, self.fonts.clone());
        if pieces.is_empty() { b.push_style(&style(size, &(w, family), 0.0)).add_text(text); }
        for (i, (p, f)) in pieces.iter().zip(&own).enumerate() {
            let (cut, room) = (p.tail(), behind(pieces, i, size));
            let size = p.size.unwrap_or(size);
            b.push_style(&style(size, f, 0.0)).add_text(&p.text[..cut]).pop();
            if cut < p.text.len() { b.push_style(&style(size, f, room)).add_text(&p.text[cut..]).pop(); }
        }
        b.build()
    }

    #[allow(clippy::too_many_arguments)]
    fn make(&mut self, text: &str, pieces: &[Piece], size: f32, weight: f32, width: Option<f32>, align: f32, tall: f32, most: usize, mono: bool, key: u64) -> Laid {
        let mut p = self.paragraph(text, pieces, size, weight, align, tall, most, mono);
        p.layout(width.unwrap_or(f32::INFINITY));
        let long = if width.is_some() { p.longest_line() } else { p.max_intrinsic_width() };
        if width.is_none() && align > 0.0 { p.layout(long.ceil() + 1.0) }
        let room = width.unwrap_or(if align > 0.0 { long.ceil() + 1.0 } else { 0.0 });
        let dx = if width.is_none() { -align * room } else { 0.0 };
        // The first line stands where a line of CSS with this font would, and the others by lineHeight under it.
        let dy = 0.98 * size - p.alphabetic_baseline();
        let (mut runs, mut outline) = (vec![], Some(PathBuilder::new()));
        // Where each piece begins, in bytes.
        let begins: Vec<usize> = pieces.iter().scan(0, |at, p| { let from = *at; *at += p.text.len(); Some(from) }).collect();
        let of = |byte: u32| begins.partition_point(|b| *b <= byte as usize).saturating_sub(1);
        p.visit(|_, info| {
            let Some(i) = info.filter(|i| i.count() > 0) else { return };
            // With hinting macOS makes letters bolder than their outlines are.
            let mut font = i.font().clone();
            font.set_hinting(FontHinting::None).set_subpixel(true);
            let o = i.origin();
            let places: Vec<Point> = i.positions().iter().map(|p| Point::new(p.x + o.x + dx, p.y + o.y + dy)).collect();
            for (g, p) in i.glyphs().iter().zip(&places) {
                match (font.get_path(*g), &mut outline) { (Some(g), Some(o)) => { o.add_path_with_offset(&g, *p, path::AddPathMode::Append); } _ => outline = None }
            }
            // Pieces that differ only in their colour come in one run.
            let whose: Vec<usize> = i.utf8_starts()[..i.count()].iter().map(|b| of(*b)).collect();
            let mut from = 0;
            for part in whose.chunk_by(|a, b| a == b) {
                let to = from + part.len();
                let mut b = TextBlobBuilder::new();
                let (glyphs, at) = b.alloc_run_pos(&font, part.len(), None);
                glyphs.copy_from_slice(&i.glyphs()[from..to]);
                at.copy_from_slice(&places[from..to]);
                runs.extend(b.make().map(|b| (b, part[0])));
                from = to;
            }
        });
        // The mark that ends a text that is cut off is no part of it, and looks as what it stands behind.
        if p.did_exceed_max_lines() && let [.., before, mark] = &mut runs[..] { mark.1 = before.1 }
        let (mut boxes, mut at) = (vec![], 0);
        for (i, piece) in pieces.iter().enumerate() {
            let (from, to) = (at, at + piece.text.encode_utf16().count());
            at = to;
            if piece.back.is_none() && piece.link.is_none() || from == to { continue }
            for l in p.get_line_metrics() {
                let (a, b) = (from.max(l.start_index), to.min(l.end_excluding_whitespaces));
                if a >= b { continue }
                let r = p.get_rects_for_range(a..b, RectHeightStyle::Tight, RectWidthStyle::Tight);
                let (left, right) = r.iter().fold((f32::MAX, f32::MIN), |(a, b), t| (a.min(t.rect.left), b.max(t.rect.right)));
                // The room behind its last letter is not its own.
                let right = if b == to && piece.tail() < piece.text.len() { right - behind(pieces, i, size) } else { right };
                let top = l.baseline as f32 + dy - 0.98 * size;
                if right > left { boxes.push((Rect::from_ltrb(left + dx, top, right + dx, top + 1.3 * size), i)) }
            }
        }
        let outline = outline.map(|mut o| o.detach());
        let lines = p.line_number().max(1) as f32;
        let left = dx + align * (room - long);
        Laid { runs, boxes, width: long, area: Rect::from_xywh(left, 0.0, long, lines * tall * size), size, outline, key }
    }
}

impl Hash for Shape {
    fn hash<H: Hasher>(&self, h: &mut H) {
        let mut f = |v: &[f32]| v.iter().for_each(|v| v.to_bits().hash(h));
        match self {
            Shape::Round(r) => { let (b, q) = (r.rect(), r.radii(rrect::Corner::UpperLeft)); f(&[1.0, b.left, b.top, b.right, b.bottom, q.x]) }
            Shape::Oval(b) => f(&[2.0, b.left, b.top, b.right, b.bottom]),
            Shape::Path(p) => { p.points().iter().for_each(|p| f(&[p.x, p.y])); p.verbs().iter().for_each(|v| (*v as u8).hash(h)) }
            Shape::Text(l) => l.key.hash(h),
        }
    }
}

// Paint, in the words of CSS and SVG.

#[derive(Clone, PartialEq)]
pub enum Ink {
    Flat([f32; 4]),
    /// Whether it is round, its four numbers (x1 y1 x2 y2, or cx cy r) in parts of the box of the shape, and its colours with their places.
    Many(bool, [f32; 4], Vec<Color>, Vec<f32>),
}

impl Ink {
    /// Whether nothing is seen through it.
    pub fn solid(&self) -> bool {
        match self { Ink::Flat(c) => c[3] >= 1.0, Ink::Many(_, _, c, _) => c.iter().all(|c| c.a() == 255) }
    }
}

/// As a terminal wants it: each colour whole. Skia has it multiplied by its alpha already.
pub fn straight(picture: &mut [u8]) {
    for p in picture.chunks_exact_mut(4).filter(|p| !matches!(p[3], 0 | 255)) {
        let a = p[3] as u32;
        for v in &mut p[..3] { *v = ((*v as u32 * 255 + a / 2) / a).min(255) as u8 }
    }
}

impl Hash for Ink {
    fn hash<H: Hasher>(&self, h: &mut H) {
        match self {
            Ink::Flat(c) => c.iter().for_each(|v| v.to_bits().hash(h)),
            Ink::Many(round, n, c, at) => { round.hash(h); n.iter().chain(at).for_each(|v| v.to_bits().hash(h)); c.iter().for_each(|c| (c.a(), c.r(), c.g(), c.b()).hash(h)) }
        }
    }
}

pub fn paint(ink: &Ink, b: Rect, alpha: f32, blend: BlendMode) -> Paint {
    let mut p = Paint::default();
    p.set_anti_alias(true).set_blend_mode(blend);
    match ink {
        Ink::Flat(c) => { p.set_color4f(Color4f::new(c[0], c[1], c[2], c[3] * alpha), None); }
        Ink::Many(round, n, colours, at) => {
            let to = |x: f32, y: f32| Point::new(b.left + x * b.width(), b.top + y * b.height());
            let shader = if *round { gradient_shader::radial(to(n[0], n[1]), (n[2] * b.width().max(b.height())).max(0.01), &colours[..], &at[..], TileMode::Clamp, None, None) } else { gradient_shader::linear((to(n[0], n[1]), to(n[2], n[3])), &colours[..], &at[..], TileMode::Clamp, None, None) };
            // Few shades over a long way show as steps without this.
            p.set_dither(true).set_alpha_f(alpha);
            match shader { Some(s) => { p.set_shader(s); } None => { p.set_color4f(Color4f::from(*colours.last().unwrap()), None); } }
        }
    }
    p
}

/// A colour, a number as in PixiJS, or a gradient: {"type": "linear" | "radial", "stops": [[0, "#.."], ..]}.
pub fn ink(v: &Value) -> Result<Ink, String> {
    let o = match v {
        Value::String(s) => return Ok(Ink::Flat(colour(s)?)),
        Value::Number(n) => return Ok(Ink::Flat(colour(&format!("#{:06x}", n.as_u64().filter(|n| *n <= 0xffffff).ok_or(format!("{n} is no colour. A number is one from 0 to 0xffffff"))?))?)),
        Value::Object(o) => o,
        v => return Err(format!("a paint is a colour or a gradient, and this is {v}")),
    };
    const HOW: &str = "a gradient is {\"type\": \"linear\", \"x1\": 0, \"y1\": 0, \"x2\": 1, \"y2\": 0, \"stops\": [[0, \"#ff5e87\"], [1, \"#00b0ff\"]]}, or \"radial\" with cx cy r";
    let round = match o.get("type").map_or(Some("linear"), Value::as_str) { Some("linear") => false, Some("radial") => true, _ => return Err(format!("{HOW}, and its type is {}", o["type"])) };
    let names = if round { ["cx", "cy", "r", ""] } else { ["x1", "y1", "x2", "y2"] };
    if let Some(k) = o.keys().find(|k| *k != "type" && *k != "stops" && !names.contains(&k.as_str())) { return Err(format!("{HOW}, and it has no \"{k}\"")) }
    let mut n = if round { [0.5, 0.5, 0.5, 0.0] } else { [0.0, 0.0, 0.0, 1.0] };
    // Who says one end means the other to be 0, as SVG has it for y.
    if !round && o.contains_key("x2") && !o.contains_key("y2") { n[3] = 0.0 }
    for (n, k) in n.iter_mut().zip(names) { if let Some(v) = o.get(k) { *n = v.as_f64().ok_or(format!("{HOW}, and its \"{k}\" is {v}"))? as f32 } }
    let list = o.get("stops").and_then(Value::as_array).filter(|l| !l.is_empty()).ok_or(format!("{HOW}, and this one has no stops"))?;
    let (mut colours, mut at) = (vec![], vec![]);
    for (i, s) in list.iter().enumerate() {
        let (p, c) = match s {
            Value::Array(a) if a.len() == 2 => (a[0].as_f64(), a[1].as_str()),
            Value::Object(s) => (s.get("offset").and_then(Value::as_f64), s.get("color").and_then(Value::as_str)),
            Value::String(s) => (Some(i as f64 / (list.len().max(2) - 1) as f64), Some(s.as_str())),
            _ => (None, None),
        };
        let (Some(p), Some(c)) = (p, c) else { return Err(format!("a stop is [0.5, \"#ff5e87\"], and this is {s}")) };
        let c = colour(c)?;
        colours.push(Color4f::new(c[0], c[1], c[2], c[3]).to_color());
        at.push((p as f32).clamp(at.last().copied().unwrap_or(0.0), 1.0));
    }
    Ok(Ink::Many(round, n, colours, at))
}

/// The names of CSS.
const NAMES: &str = "aliceblue f0f8ff antiquewhite faebd7 aqua 00ffff aquamarine 7fffd4 azure f0ffff beige f5f5dc bisque ffe4c4 black 000000 blanchedalmond ffebcd blue 0000ff blueviolet 8a2be2 brown a52a2a burlywood deb887 cadetblue 5f9ea0 chartreuse 7fff00 chocolate d2691e coral ff7f50 cornflowerblue 6495ed cornsilk fff8dc crimson dc143c cyan 00ffff darkblue 00008b darkcyan 008b8b darkgoldenrod b8860b darkgray a9a9a9 darkgreen 006400 darkgrey a9a9a9 darkkhaki bdb76b darkmagenta 8b008b darkolivegreen 556b2f darkorange ff8c00 darkorchid 9932cc darkred 8b0000 darksalmon e9967a darkseagreen 8fbc8f darkslateblue 483d8b darkslategray 2f4f4f darkslategrey 2f4f4f darkturquoise 00ced1 darkviolet 9400d3 deeppink ff1493 deepskyblue 00bfff dimgray 696969 dimgrey 696969 dodgerblue 1e90ff firebrick b22222 floralwhite fffaf0 forestgreen 228b22 fuchsia ff00ff gainsboro dcdcdc ghostwhite f8f8ff gold ffd700 goldenrod daa520 gray 808080 green 008000 greenyellow adff2f grey 808080 honeydew f0fff0 hotpink ff69b4 indianred cd5c5c indigo 4b0082 ivory fffff0 khaki f0e68c lavender e6e6fa lavenderblush fff0f5 lawngreen 7cfc00 lemonchiffon fffacd lightblue add8e6 lightcoral f08080 lightcyan e0ffff lightgoldenrodyellow fafad2 lightgray d3d3d3 lightgreen 90ee90 lightgrey d3d3d3 lightpink ffb6c1 lightsalmon ffa07a lightseagreen 20b2aa lightskyblue 87cefa lightslategray 778899 lightslategrey 778899 lightsteelblue b0c4de lightyellow ffffe0 lime 00ff00 limegreen 32cd32 linen faf0e6 magenta ff00ff maroon 800000 mediumaquamarine 66cdaa mediumblue 0000cd mediumorchid ba55d3 mediumpurple 9370db mediumseagreen 3cb371 mediumslateblue 7b68ee mediumspringgreen 00fa9a mediumturquoise 48d1cc mediumvioletred c71585 midnightblue 191970 mintcream f5fffa mistyrose ffe4e1 moccasin ffe4b5 navajowhite ffdead navy 000080 oldlace fdf5e6 olive 808000 olivedrab 6b8e23 orange ffa500 orangered ff4500 orchid da70d6 palegoldenrod eee8aa palegreen 98fb98 paleturquoise afeeee palevioletred db7093 papayawhip ffefd5 peachpuff ffdab9 peru cd853f pink ffc0cb plum dda0dd powderblue b0e0e6 purple 800080 rebeccapurple 663399 red ff0000 rosybrown bc8f8f royalblue 4169e1 saddlebrown 8b4513 salmon fa8072 sandybrown f4a460 seagreen 2e8b57 seashell fff5ee sienna a0522d silver c0c0c0 skyblue 87ceeb slateblue 6a5acd slategray 708090 slategrey 708090 snow fffafa springgreen 00ff7f steelblue 4682b4 tan d2b48c teal 008080 thistle d8bfd8 tomato ff6347 turquoise 40e0d0 violet ee82ee wheat f5deb3 white ffffff whitesmoke f5f5f5 yellow ffff00 yellowgreen 9acd32 transparent 00000000 none 00000000";

pub fn colour(s: &str) -> Result<[f32; 4], String> {
    let s = s.trim();
    let bad = || format!("\"{s}\" is no colour. Write \"#ff5e87\", \"#ff5e8780\", \"rgba(255, 94, 135, 0.5)\", \"hsl(300, 80%, 60%)\" or a name of CSS such as \"tomato\"");
    if let Some(h) = s.strip_prefix('#') {
        let h: String = if h.len() <= 4 { h.chars().flat_map(|c| [c, c]).collect() } else { h.into() };
        let n = u32::from_str_radix(&h, 16).map_err(|_| bad())?;
        let n = match h.len() { 6 => n << 8 | 255, 8 => n, _ => return Err(bad()) };
        return Ok([24, 16, 8, 0].map(|b| (n >> b & 255) as f32 / 255.0));
    }
    if let Some((name, rest)) = s.split_once('(') {
        let n: Vec<f32> = rest.trim_end_matches(')').split([',', ' ', '/']).filter(|w| !w.is_empty())
            .map(|w| match w.strip_suffix('%') { Some(p) => p.parse::<f32>().map(|p| p / 100.0), None => w.trim_end_matches("deg").parse() }).collect::<Result<_, _>>().map_err(|_| bad())?;
        if n.iter().any(|v| !v.is_finite()) { return Err(bad()) }
        let a = n.get(3).copied().unwrap_or(1.0);
        return match (name.trim_end_matches('a'), n.len()) {
            ("rgb", 3 | 4) => { let k = if rest.contains('%') { 1.0 } else { 255.0 }; Ok([n[0] / k, n[1] / k, n[2] / k, a].map(|c| c.clamp(0.0, 1.0))) }
            ("hsl", 3 | 4) => {
                let f = |k: f32| {
                    let k = (k + n[0].rem_euclid(360.0) / 30.0) % 12.0;
                    n[2] - n[1] * n[2].min(1.0 - n[2]) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
                };
                Ok([f(0.0), f(8.0), f(4.0), a].map(|c| c.clamp(0.0, 1.0)))
            }
            _ => Err(bad()),
        };
    }
    let low = s.to_ascii_lowercase();
    let mut names = NAMES.split(' ');
    while let (Some(n), Some(hex)) = (names.next(), names.next()) { if n == low { return colour(&format!("#{hex}")) } }
    Err(bad())
}

pub fn blend(s: &str) -> Result<BlendMode, String> {
    Ok(match s {
        "normal" | "source-over" => BlendMode::SrcOver,
        "add" | "lighter" | "plus-lighter" => BlendMode::Plus,
        "screen" => BlendMode::Screen,
        "multiply" => BlendMode::Multiply,
        "overlay" => BlendMode::Overlay,
        "darken" => BlendMode::Darken,
        "lighten" => BlendMode::Lighten,
        "difference" => BlendMode::Difference,
        "erase" | "destination-out" => BlendMode::DstOut,
        _ => return Err(format!("\"blend\" cannot be \"{s}\". It is one of: normal add screen multiply overlay darken lighten difference erase")),
    })
}

/// The whole of SVG's path language.
pub fn path(d: &str) -> Result<Path, String> {
    let b = d.as_bytes();
    let (mut i, mut p) = (0, PathBuilder::new());
    let (mut at, mut start, mut back) = ((0f32, 0f32), (0f32, 0f32), (0f32, 0f32));
    let (mut verb, mut before) = (b' ', b' ');
    let skip = |i: &mut usize| while *i < b.len() && (b[*i].is_ascii_whitespace() || b[*i] == b',') { *i += 1 };
    loop {
        skip(&mut i);
        if i >= b.len() { break }
        if b[i].is_ascii_alphabetic() {
            verb = b[i];
            i += 1;
        } else if verb.eq_ignore_ascii_case(&b'Z') || verb == b' ' {
            return Err(format!("\"d\": a letter such as M or L is missing before place {i}"));
        }
        if before == b' ' && !verb.eq_ignore_ascii_case(&b'M') { return Err(format!("\"d\" begins with {}, and a path begins with M", verb as char)) }
        let mut n = |flag: bool| -> Result<f32, String> {
            skip(&mut i);
            let from = i;
            if flag {
                i += 1;
            } else {
                if i < b.len() && (b[i] == b'-' || b[i] == b'+') { i += 1 }
                let mut dot = false;
                while i < b.len() && (b[i].is_ascii_digit() || (b[i] == b'.' && !dot) || b[i] == b'e' || (b[i] == b'-' && b[i - 1] == b'e')) {
                    dot |= b[i] == b'.';
                    i += 1;
                }
            }
            d.get(from..i.min(b.len())).and_then(|s| s.parse::<f32>().ok()).filter(|n| n.abs() < 1e6).ok_or(format!("\"d\": a number is missing or too large after {} at place {from}", verb as char))
        };
        let rel = verb.is_ascii_lowercase();
        let o = if rel { at } else { (0.0, 0.0) };
        let v = verb.to_ascii_uppercase();
        let two = |f: &mut dyn FnMut(bool) -> Result<f32, String>| -> Result<(f32, f32), String> { Ok((o.0 + f(false)?, o.1 + f(false)?)) };
        let old = at;
        match v {
            b'M' => { at = two(&mut n)?; start = at; p.move_to(at); verb = if rel { b'l' } else { b'L' } }
            b'L' => { at = two(&mut n)?; p.line_to(at); }
            b'H' => { at.0 = o.0 + n(false)?; p.line_to(at); }
            b'V' => { at.1 = o.1 + n(false)?; p.line_to(at); }
            b'C' | b'S' => {
                let a = if v == b'C' { two(&mut n)? } else if b"CS".contains(&before) { (2.0 * old.0 - back.0, 2.0 * old.1 - back.1) } else { old };
                let c = two(&mut n)?;
                at = two(&mut n)?;
                p.cubic_to(a, c, at);
                back = c;
            }
            b'Q' | b'T' => {
                let c = if v == b'Q' { two(&mut n)? } else if b"QT".contains(&before) { (2.0 * old.0 - back.0, 2.0 * old.1 - back.1) } else { old };
                at = two(&mut n)?;
                p.quad_to(c, at);
                back = c;
            }
            b'A' => {
                let (rx, ry, turn, large, sweep) = (n(false)?.abs(), n(false)?.abs(), n(false)?, n(true)? != 0.0, n(true)? != 0.0);
                at = two(&mut n)?;
                p.arc_to_radius((rx, ry), turn, if large { path_builder::ArcSize::Large } else { path_builder::ArcSize::Small }, if sweep { PathDirection::CW } else { PathDirection::CCW }, at);
            }
            b'Z' => { p.close(); at = start }
            _ => return Err(format!("\"d\" has the letter {}, which SVG does not know", verb as char)),
        }
        before = v;
    }
    if before == b' ' { return Err("\"d\" draws nothing".into()) }
    Ok(p.detach())
}
