//! Skia and our own shader passes in one frame, on one card and one queue: the cards, a pass that bends a box of them, shapes and text over it, and a
//! pass over the whole. "skia SCALE 0 FRAMES OUT mix WAY" times a way, and "skia mix FRAMES" compares the pixels of all ways.
//! WAY is plain (no passes, one drawing), cut (Skia in two goes, no passes), box (the first pass), both (all of it), wait (all, and waiting after
//! each step), once (all, with a new surface for each drawing), or copies (all, with every step through the memory of the processor).
use crate::{bench::*, ours::*, *};
use skia_safe::{Surface, gpu as sk};

const BEND: &str = "void mainImage(out vec4 o, in vec2 p) {
  vec2 d = p - iMouse.xy; float r = max(length(d), 1.0);
  o = texture(iChannel0, (p + d / r * sin(r * 0.06 - iTime * 6.0) * 14.0) / iResolution.xy) + vec4(0.03, 0.0, 0.06, 0.0); }";
/// Whole numbers and bits, which Skia's own shader language does not have.
const GRAIN: &str = "float grain(uvec2 p, uint s) { return float((((p.x * 73856093u) ^ (p.y * 19349663u) ^ (s * 83492791u)) * 0x9e3779b1u) >> 28u) / 255.0; }
void mainImage(out vec4 o, in vec2 p) {
  vec2 uv = p / iResolution.xy, d = vec2((uv.x - 0.5) * 0.006, 0);
  o = vec4(texture(iChannel0, uv - d).r, texture(iChannel0, uv).g, texture(iChannel0, uv + d).b, 1) + grain(uvec2(p), uint(iTime * 24.0)); }";

/// Skia on the card and the queue of `Gpu`, drawing into its first picture.
pub struct Mix {
    gpu: Gpu,
    context: sk::DirectContext,
    surface: Surface,
    size: (i32, i32),
    over: Paragraph,
    /// For the careful way: a second one with a queue and pictures of its own.
    apart: Gpu,
}

fn wrap(context: &mut sk::DirectContext, texture: *const std::ffi::c_void, size: (i32, i32)) -> Surface {
    // SAFETY: the picture lives in Gpu, and Skia keeps a hold of its own.
    let texture = unsafe { sk::backend_textures::make_mtl(size, sk::Mipmapped::Yes, &sk::mtl::TextureInfo::new(texture), "") };
    sk::surfaces::wrap_backend_texture(context, &texture, sk::SurfaceOrigin::TopLeft, 4, ColorType::RGBA8888, None, None).unwrap()
}

impl Mix {
    pub fn new(size: (i32, i32)) -> Mix {
        let gpu = Gpu::new(size.0 as u32, size.1 as u32).unwrap();
        let [device, queue, texture] = gpu.handles();
        // SAFETY: both are alive in Gpu.
        let mut context = sk::direct_contexts::make_metal(&unsafe { sk::mtl::BackendContext::new(device, queue) }, None).unwrap();
        let surface = wrap(&mut context, texture, size);
        Mix { gpu, context, surface, size, over: words(&fonts(), "over the bent box  日本語 مرحبا 🙂", 54.0, true, INK), apart: Gpu::new(size.0 as u32, size.1 as u32).unwrap() }
    }

    /// What Skia was told goes to the queue, before anything that we hand in after it.
    fn hand_in(&mut self, wait: bool) {
        let _ = self.context.flush_and_submit_surface(&mut self.surface, wait.then_some(sk::SyncCpu::Yes));
    }

    fn shapes(&mut self, k: f32, t: f32) {
        let c = self.surface.canvas();
        c.save();
        c.scale((k, k));
        let neon = neon(t);
        light(c, 12.0, |c| { c.draw_circle((1176.0, 759.0), 150.0, &line(&neon, 14.0)); });
        c.draw_circle((1176.0, 759.0), 150.0, &line(&neon, 6.0));
        c.draw_rrect(RRect::new_rect_xy(Rect::from_xywh(760.0, 940.0, 1000.0, 120.0), 30.0, 30.0), &paint(hex(0x140a26, 0.7)));
        self.over.paint(c, (800.0, 962.0));
        c.restore();
    }

    pub fn frame(&mut self, way: &str, s: &Scene, kept: &Kept, k: f32, t: f32, out: &mut [u8]) {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let bend = Pass { code: BEND, rect: (700.0 * k, 420.0 * k, 960.0 * k, 660.0 * k), time: t, mouse: (w / 2.0, h / 2.0), values: &[] };
        let grain = Pass { code: GRAIN, rect: (0.0, 0.0, w, h), time: t, mouse: (0.0, 0.0), values: &[] };
        let wait = way == "wait";
        let c = self.surface.canvas();
        c.save();
        c.scale((k, k));
        cards(c, s, kept, t);
        c.restore();
        if way == "copies" {
            self.through(out, &bend);
        } else if way != "plain" {
            self.hand_in(wait);
            if way != "cut" { self.gpu.between(&bend, wait).unwrap() }
        }
        if way == "once" { self.surface = wrap(&mut self.context, self.gpu.handles()[2], self.size) }
        self.shapes(k, t);
        if way == "copies" {
            self.through(out, &grain);
            return;
        }
        self.hand_in(wait);
        if matches!(way, "both" | "wait" | "once") { self.gpu.between(&grain, wait).unwrap() }
        self.gpu.last(out).unwrap();
        if way == "once" { self.surface = wrap(&mut self.context, self.gpu.handles()[2], self.size) }
    }

    /// The careful way: out of Skia, through the pass by itself, and back into Skia as a picture. Nothing is shared.
    fn through(&mut self, out: &mut [u8], pass: &Pass) {
        self.hand_in(true);
        let info = ImageInfo::new(self.size, ColorType::RGBA8888, AlphaType::Premul, None);
        let mut plain = vec![0u8; out.len()];
        assert!(self.surface.read_pixels(&info, &mut plain, self.size.0 as usize * 4, (0, 0)));
        self.apart.run(&plain, &[Pass { ..*pass }], out).unwrap();
        let image = images::raster_from_data(&info, Data::new_copy(out), self.size.0 as usize * 4).unwrap();
        let mut p = Paint::default();
        p.set_blend_mode(BlendMode::Src);
        self.surface.canvas().draw_image(&image, (0, 0), Some(&p));
    }
}

/// Memory that starts at a page, never given back.
fn page(long: usize) -> &'static mut [u8] {
    let all = vec![0u8; long + 32768].leak();
    let skip = all.as_ptr().align_offset(16384);
    &mut all[skip..][..long]
}

pub fn compare() {
    let n: usize = std::env::args().nth(2).unwrap().parse().unwrap();
    let (s, size) = (Scene::load(), (2352, 1518));
    let kept = Kept::new(&s);
    let long = (size.0 * size.1 * 4) as usize;
    let (want, got) = (page(long), page(long));
    let mut sure = Mix::new(size);
    for way in ["both", "once", "wait"] {
        let mut mix = Mix::new(size);
        let (mut most, mut off, mut bad) = (0, 0, 0);
        for i in 0..n {
            let t = i as f32 / 7.0;
            sure.frame("copies", &s, &kept, 1.0, t, want);
            mix.frame(way, &s, &kept, 1.0, t, got);
            let d: Vec<u8> = want.iter().zip(got.iter()).map(|(a, b)| a.abs_diff(*b)).collect();
            (most, off) = (most.max(*d.iter().max().unwrap()), off + d.iter().filter(|d| **d > 0).count());
            bad += d.iter().any(|d| *d > 1) as usize;
        }
        println!("{way}: {n} frames against copies: most {most} of 255, {:.4}% of the numbers differ, {bad} frames by more than 1", off as f64 / (n * long) as f64 * 100.0);
    }
    // The race itself: as fast as it goes, without copies between, against the same frames with a wait after each step.
    let (mut fast, mut slow, mut unlike) = (Mix::new(size), Mix::new(size), 0);
    for i in 0..n * 10 {
        let t = i as f32 / 60.0;
        fast.frame("both", &s, &kept, 1.0, t, got);
        slow.frame("wait", &s, &kept, 1.0, t, want);
        unlike += (want != got) as usize;
    }
    println!("both against wait: {unlike} of {} frames differ", n * 10);
    let u = fast.context.resource_cache_usage();
    println!("Skia keeps {:.0} MB in {} things", u.resource_bytes as f64 / 1e6, u.resource_count);
}

pub fn timed(s: &'static Scene, ask: Ask, out: &'static mut [u8]) -> impl FnMut(f32) {
    let way = ask.more.split(' ').nth(1).unwrap().to_string();
    let (kept, mut mix) = (Kept::new(s), Mix::new((ask.w as i32, ask.h as i32)));
    // "keep N" lets Skia keep N MB.
    if let Some(n) = ask.more.split(' ').skip_while(|w| *w != "keep").nth(1) { mix.context.set_resource_cache_limit(n.parse::<usize>().unwrap() << 20) }
    move |t| mix.frame(&way, s, &kept, ask.k, t, out)
}
