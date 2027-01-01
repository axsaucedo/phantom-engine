//! Pure Rust: shapes and glyphs by Vello, on the processor or through wgpu on a graphics card, and text laid out by parley.
use parley::{FontContext, FontFamily, FontFamilyName, FontWeight, Layout, LayoutContext, PositionedLayoutItem, StyleProperty, fontique};
use scenes::{Box4, Draw, Font, Ink, bench::Back};
use std::{collections::HashMap, rc::Rc, sync::Arc};
use vello_cpu::{kurbo::{BezPath, Cap, Join, Point, Rect, RoundedRect, Shape, Stroke, Affine}, peniko::{Color, Gradient}};

/// The families behind the first one, for letters that it lacks.
const REST: [&str; 4] = ["Inter", "Noto Sans Arabic", "Noto Sans SC", "Noto Color Emoji"];

struct Text {
    fonts: FontContext,
    room: LayoutContext<()>,
    laid: HashMap<(String, Font, u32), Rc<Layout<()>>>,
}

impl Text {
    fn new(folder: &str) -> Text {
        let mut collection = fontique::Collection::new(fontique::CollectionOptions { shared: false, system_fonts: false });
        for file in ["Inter", "JetBrainsMono", "NotoSansArabic", "NotoSansSC", "Noto-COLRv1"] {
            let bytes = std::fs::read(format!("{folder}/{file}.ttf")).expect(file);
            collection.register_fonts(parley::fontique::Blob::new(Arc::new(bytes)), None);
        }
        Text { fonts: FontContext { collection, source_cache: Default::default() }, room: LayoutContext::new(), laid: HashMap::new() }
    }

    fn lay(&mut self, text: &str, font: Font, size: f32) -> Rc<Layout<()>> {
        let (fonts, room) = (&mut self.fonts, &mut self.room);
        self.laid.entry((text.into(), font, size.to_bits())).or_insert_with(|| {
            let mut b = room.ranged_builder(fonts, text, 1.0, false);
            let first = if font == Font::Mono { "JetBrains Mono" } else { "Inter" };
            let names: Vec<FontFamilyName> = [first].into_iter().chain(REST).map(FontFamilyName::named).collect();
            b.push_default(StyleProperty::FontFamily(FontFamily::List(names.into())));
            b.push_default(StyleProperty::FontSize(size));
            if font == Font::Bold { b.push_default(StyleProperty::FontWeight(FontWeight::BOLD)) }
            let mut l: Layout<()> = b.build(text);
            l.break_all_lines(None);
            Rc::new(l)
        }).clone()
    }
}

fn colour(ink: Ink) -> Color { Color::from_rgba8((ink >> 24) as u8, (ink >> 16) as u8, (ink >> 8) as u8, ink as u8) }
fn rect([x, y, w, h]: Box4) -> Rect { Rect::new(x as f64, y as f64, (x + w) as f64, (y + h) as f64) }
fn shape(at: Box4, round: f32) -> BezPath { RoundedRect::from_rect(rect(at), round as f64).to_path(0.1) }

/// The 2 renderers have the same words for everything, and no type in common.
macro_rules! draw {
    ($t:ty) => {
        impl Draw for $t {
            fn clear(&mut self, ink: Ink) {
                self.scene.reset();
                let all = [0.0, 0.0, self.scene.width() as f32, self.scene.height() as f32];
                if ink & 0xff > 0 { self.fill(all, 0.0, ink) }
            }
            fn fill(&mut self, at: Box4, round: f32, ink: Ink) {
                self.scene.set_paint(colour(ink));
                if round > 0.0 { self.scene.fill_path(&shape(at, round)) } else { self.scene.fill_rect(&rect(at)) }
            }
            fn blend(&mut self, at: Box4, round: f32, from: Ink, to: Ink) {
                let p = |x: f32| Point::new(x as f64, 0.0);
                self.scene.set_paint(Gradient::new_linear(p(at[0]), p(at[0] + at[2])).with_stops([colour(from), colour(to)]));
                self.scene.fill_path(&shape(at, round));
            }
            fn frame(&mut self, at: Box4, round: f32, width: f32, ink: Ink) {
                self.scene.set_paint(colour(ink));
                self.scene.set_stroke(Stroke::new(width as f64));
                self.scene.stroke_path(&shape(at, round));
            }
            fn soft(&mut self, at: Box4, round: f32, blur: f32, ink: Ink) {
                self.scene.set_paint(colour(ink));
                self.scene.fill_blurred_rounded_rect(&rect(at), round, blur);
            }
            fn line(&mut self, through: &[[f32; 2]], width: f32, ink: Ink) {
                let mut p = BezPath::new();
                for (i, q) in through.iter().enumerate() {
                    let q = Point::new(q[0] as f64, q[1] as f64);
                    if i == 0 { p.move_to(q) } else { p.line_to(q) }
                }
                self.scene.set_paint(colour(ink));
                self.scene.set_stroke(Stroke::new(width as f64).with_caps(Cap::Round).with_join(Join::Round));
                self.scene.stroke_path(&p);
            }
            fn width(&mut self, text: &str, font: Font, size: f32) -> f32 { self.text.lay(text, font, size).full_width() }
            fn text(&mut self, x: f32, y: f32, text: &str, font: Font, size: f32, ink: Ink) {
                let l = self.text.lay(text, font, size);
                self.scene.set_paint(colour(ink));
                for line in l.lines() {
                    for item in line.items() {
                        let PositionedLayoutItem::GlyphRun(run) = item else { continue };
                        let base = run.baseline();
                        let glyphs: Vec<_> = run.positioned_glyphs().map(|g| vello_cpu::Glyph { id: g.id, x: g.x, y: g.y - base }).collect();
                        self.scene.set_transform(Affine::translate((x as f64, y as f64)));
                        let r = run.run();
                        let axes: Vec<i16> = r.normalized_coords().iter().map(|c| c.to_bits()).collect();
                        let _ = self.scene.glyph_run(&mut self.held, r.font()).font_size(r.font_size()).normalized_coords(&axes).fill_glyphs(glyphs.into_iter());
                        self.scene.reset_transform();
                    }
                }
            }
        }
    };
}

fn straight(rgba: impl Iterator<Item = [u8; 4]>, into: &mut Vec<u8>) {
    into.extend(rgba.flat_map(|[r, g, b, a]| {
        if a == 255 { return [r, g, b, 255] }
        let whole = |v: u8| (v as u32 * 255 + a as u32 / 2).checked_div(a as u32).unwrap_or(0).min(255) as u8;
        [whole(r), whole(g), whole(b), a]
    }));
}

pub struct Cpu { scene: vello_cpu::RenderContext, held: vello_cpu::Resources, text: Text, picture: vello_cpu::Pixmap }

pub fn cpu(folder: &str) -> Cpu { Cpu { scene: vello_cpu::RenderContext::new(1, 1), held: vello_cpu::Resources::new(), text: Text::new(folder), picture: vello_cpu::Pixmap::new(1, 1) } }

draw!(Cpu);

impl Back for Cpu {
    fn device(&self) -> String { "processor".into() }
    fn size(&mut self, (w, h): (u32, u32)) {
        self.scene = vello_cpu::RenderContext::new(w as u16, h as u16);
        self.picture = vello_cpu::Pixmap::new(w as u16, h as u16);
    }
    fn draw(&mut self) -> &mut dyn Draw { self }
    fn pixels(&mut self, into: &mut Vec<u8>) {
        self.scene.flush();
        self.scene.render(&mut self.picture, &mut self.held);
        into.clear();
        straight(self.picture.data().iter().map(|p| [p.r, p.g, p.b, p.a]), into);
    }
}

#[cfg(feature = "gpu")]
pub use card::{Gpu, gpu};

#[cfg(feature = "gpu")]
mod card {
    use super::*;
    use vello_gpu::{RenderOptions, RenderSize, RenderTarget, RenderTargetConfig, Renderer, Scene, TextureBindings};

    pub struct Gpu { scene: Scene, held: vello_gpu::Resources, text: Text, device: wgpu::Device, queue: wgpu::Queue, name: String, renderer: Renderer, picture: wgpu::Texture, depth: wgpu::TextureView, back: wgpu::Buffer }

    fn room(device: &wgpu::Device, queue: &wgpu::Queue, width: u16, height: u16) -> (Renderer, vello_gpu::Resources, wgpu::Texture, wgpu::TextureView, wgpu::Buffer) {
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let (renderer, held) = Renderer::new(device, queue, &RenderTargetConfig { format, width, height });
        let depth = renderer.create_depth_texture_view(&RenderSize { width, height });
        let size = wgpu::Extent3d { width: width.into(), height: height.into(), depth_or_array_layers: 1 };
        let picture = device.create_texture(&wgpu::TextureDescriptor { label: None, size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[] });
        let back = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: wide(width) as u64 * height as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        (renderer, held, picture, depth, back)
    }

    /// A graphics card wants rows of whole 256 bytes.
    fn wide(width: u16) -> u32 { (width as u32 * 4).next_multiple_of(256) }

    pub fn gpu(folder: &str) -> Result<Gpu, String> {
        // WGPU_BACKEND=vulkan, metal or gl chooses, else wgpu does.
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let card = pollster::block_on(instance.request_adapter(&Default::default())).map_err(|e| e.to_string())?;
        let (device, queue) = pollster::block_on(card.request_device(&Default::default())).map_err(|e| e.to_string())?;
        let info = card.get_info();
        let (renderer, held, picture, depth, back) = room(&device, &queue, 64, 64);
        Ok(Gpu { scene: Scene::new(64, 64), held, text: Text::new(folder), name: format!("{} by {:?}", info.name, info.backend), device, queue, renderer, picture, depth, back })
    }

    draw!(Gpu);

    impl Back for Gpu {
        fn device(&self) -> String { self.name.clone() }
        fn size(&mut self, (w, h): (u32, u32)) {
            self.scene = Scene::new(w as u16, h as u16);
            (self.renderer, self.held, self.picture, self.depth, self.back) = room(&self.device, &self.queue, w as u16, h as u16);
        }
        fn draw(&mut self) -> &mut dyn Draw { self }
        fn pixels(&mut self, into: &mut Vec<u8>) {
            let (w, h) = (self.scene.width(), self.scene.height());
            let view = self.picture.create_view(&Default::default());
            let mut work = self.device.create_command_encoder(&Default::default());
            self.renderer.render(&self.scene, &mut self.held, &mut work, RenderTarget { view: &view, depth_view: Some(&self.depth) }, &TextureBindings::new(), RenderOptions::default()).expect("a frame");
            let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(wide(w)), rows_per_image: None };
            work.copy_texture_to_buffer(self.picture.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &self.back, layout }, self.picture.size());
            self.queue.submit([work.finish()]);
            self.back.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("pixels"));
            self.device.poll(wgpu::PollType::wait_indefinitely()).expect("the card");
            into.clear();
            let data = self.back.slice(..).get_mapped_range().expect("pixels");
            for row in data.chunks_exact(wide(w) as usize).take(h as usize) { straight(row[..w as usize * 4].chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]), into) }
            drop(data);
            self.back.unmap();
        }
    }
}
