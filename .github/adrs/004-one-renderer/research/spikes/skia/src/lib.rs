//! Skia behind our small interface. What differs between its backends is only how a context is opened, which is in open.rs.
mod open;
use scenes::{Box4, Draw, Font, Ink, bench::Back};
use skia_safe::{gpu, textlayout::*, *};
use std::collections::HashMap;

pub struct Skia {
    surface: Surface,
    card: Option<gpu::DirectContext>,
    device: String,
    fonts: FontCollection,
    widths: HashMap<(String, Font, u32), f32>,
    laid: HashMap<(String, Font, u32, Ink), Paragraph>,
    /// What keeps the window system's context alive.
    _held: Box<dyn std::any::Any>,
}

/// From a folder with the free fonts.
fn fonts(folder: &str) -> FontCollection {
    let (system, mut provider) = (FontMgr::new(), TypefaceFontProvider::new());
    for (name, file, weight) in [("text", "Inter", 400), ("bold", "Inter", 700), ("code", "JetBrainsMono", 400), ("arabic", "NotoSansArabic", 400), ("chinese", "NotoSansSC", 400), ("emoji", "Noto-COLRv1", 400)] {
        let bytes = std::fs::read(format!("{folder}/{file}.ttf")).expect(file);
        let face = system.new_from_data(Data::new_copy(&bytes), None).expect(file);
        let axis = [font_arguments::variation_position::Coordinate { axis: FourByteTag::from_chars('w', 'g', 'h', 't'), value: weight as f32 }];
        let own = face.clone_with_arguments(&skia_safe::FontArguments::new().set_variation_design_position(font_arguments::VariationPosition { coordinates: &axis }));
        provider.register_typeface(own.unwrap_or(face), name);
    }
    let mut fonts = FontCollection::new();
    fonts.set_asset_font_manager(Some(provider.into()));
    fonts
}

/// `how` is raster, metal, vulkan or gl.
pub fn open(how: &str, folder: &str) -> Result<Skia, String> {
    let (card, device, held) = open::context(how)?;
    Ok(Skia { surface: surfaces::raster_n32_premul((1, 1)).unwrap(), card, device, fonts: fonts(folder), widths: HashMap::new(), laid: HashMap::new(), _held: held })
}

fn colour(ink: Ink) -> Color { Color::from_argb(ink as u8, (ink >> 24) as u8, (ink >> 16) as u8, (ink >> 8) as u8) }

fn paint(ink: Ink) -> Paint {
    let mut p = Paint::default();
    p.set_anti_alias(true).set_color(colour(ink));
    p
}

fn shape([x, y, w, h]: Box4, round: f32) -> RRect { RRect::new_rect_xy(Rect::from_xywh(x, y, w, h), round, round) }

fn lay(fonts: &FontCollection, text: &str, font: Font, size: f32, ink: Ink) -> Paragraph {
    let first = match font { Font::Sans => "text", Font::Bold => "bold", Font::Mono => "code" };
    let mut style = TextStyle::new();
    style.set_font_size(size).set_font_families(&[first, "text", "arabic", "chinese", "emoji"]).set_color(colour(ink)).set_subpixel(true);
    let mut line = ParagraphStyle::new();
    // Skia does not look for the direction itself, and would put the full stop of an Arabic line on the wrong side.
    if text.chars().find(|c| c.is_alphabetic()).is_some_and(|c| ('\u{590}'..'\u{900}').contains(&c)) { line.set_text_direction(TextDirection::RTL); }
    let mut b = ParagraphBuilder::new(&line, fonts.clone());
    b.push_style(&style).add_text(text);
    let mut p = b.build();
    p.layout(f32::INFINITY);
    let wide = p.max_intrinsic_width().ceil();
    p.layout(wide);
    p
}

impl Draw for Skia {
    fn clear(&mut self, ink: Ink) { self.surface.canvas().clear(colour(ink)); }
    fn fill(&mut self, at: Box4, round: f32, ink: Ink) { self.surface.canvas().draw_rrect(shape(at, round), &paint(ink)); }
    fn blend(&mut self, at: Box4, round: f32, from: Ink, to: Ink) {
        let mut p = paint(from);
        let inks = [colour(from).into(), colour(to).into()];
        let g = gradient::Gradient::new(gradient::Colors::new_evenly_spaced(&inks, TileMode::Clamp, None), gradient::Interpolation::default());
        p.set_shader(shaders::linear_gradient(((at[0], 0.0), (at[0] + at[2], 0.0)), &g, None));
        self.surface.canvas().draw_rrect(shape(at, round), &p);
    }
    fn frame(&mut self, at: Box4, round: f32, width: f32, ink: Ink) {
        let mut p = paint(ink);
        p.set_style(PaintStyle::Stroke).set_stroke_width(width);
        self.surface.canvas().draw_rrect(shape(at, round), &p);
    }
    fn soft(&mut self, at: Box4, round: f32, blur: f32, ink: Ink) {
        let mut p = paint(ink);
        p.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, blur, None));
        self.surface.canvas().draw_rrect(shape(at, round), &p);
    }
    fn line(&mut self, through: &[[f32; 2]], width: f32, ink: Ink) {
        let mut p = paint(ink);
        p.set_style(PaintStyle::Stroke).set_stroke_width(width).set_stroke_cap(PaintCap::Round).set_stroke_join(PaintJoin::Round);
        let points: Vec<Point> = through.iter().map(|p| Point::new(p[0], p[1])).collect();
        self.surface.canvas().draw_path(&Path::polygon(&points, false, None, None), &p);
    }
    fn width(&mut self, text: &str, font: Font, size: f32) -> f32 {
        let fonts = &self.fonts;
        *self.widths.entry((text.into(), font, size.to_bits())).or_insert_with(|| lay(fonts, text, font, size, 0xff).max_intrinsic_width())
    }
    fn text(&mut self, x: f32, y: f32, text: &str, font: Font, size: f32, ink: Ink) {
        let fonts = &self.fonts;
        let p = self.laid.entry((text.into(), font, size.to_bits(), ink)).or_insert_with(|| lay(fonts, text, font, size, ink));
        p.paint(self.surface.canvas(), (x, y - p.alphabetic_baseline()));
    }
}

fn info((w, h): (i32, i32), alpha: AlphaType) -> ImageInfo { ImageInfo::new((w, h), ColorType::RGBA8888, alpha, None) }

impl Back for Skia {
    fn device(&self) -> String { self.device.clone() }
    fn size(&mut self, (w, h): (u32, u32)) {
        let info = info((w as i32, h as i32), AlphaType::Premul);
        self.surface = match &mut self.card {
            Some(c) => gpu::surfaces::render_target(c, gpu::Budgeted::No, &info, None, gpu::SurfaceOrigin::TopLeft, None, false, None),
            None => surfaces::raster(&info, None, None),
        }.expect("a surface");
    }
    fn draw(&mut self) -> &mut dyn Draw { self }
    fn pixels(&mut self, into: &mut Vec<u8>) {
        let (w, h) = (self.surface.width(), self.surface.height());
        into.resize((w * h * 4) as usize, 0);
        assert!(self.surface.read_pixels(&info((w, h), AlphaType::Unpremul), into, w as usize * 4, (0, 0)), "no pixels came back");
    }
}
