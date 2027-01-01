//! Pure Rust without a graphics card: shapes by tiny-skia, letters by cosmic-text.
use cosmic_text::{Attrs, Buffer, Fallback, Family, FontSystem, Metrics, Shaping, SwashCache, SwashContent, Weight, fontdb};
use scenes::{Box4, Draw, Font, Ink, bench::Back};
use std::collections::HashMap;
use tiny_skia::*;

/// Only the fonts that we ship, in this order.
struct Ours;
impl Fallback for Ours {
    fn common_fallback(&self) -> &[&'static str] { &["Inter", "Noto Sans Arabic", "Noto Sans SC", "Noto Color Emoji"] }
    fn forbidden_fallback(&self) -> &[&'static str] { &[] }
    fn script_fallback(&self, _: unicode_script::Script, _: &str) -> &[&'static str] { &[] }
}

pub struct Soft {
    picture: Pixmap,
    fonts: FontSystem,
    letters: SwashCache,
    laid: HashMap<(String, Font, u32), Buffer>,
}

pub fn open(folder: &str) -> Soft {
    let mut db = fontdb::Database::new();
    for file in ["Inter", "JetBrainsMono", "NotoSansArabic", "NotoSansSC", "NotoColorEmoji"] { db.load_font_file(format!("{folder}/{file}.ttf")).expect(file) }
    Soft { picture: Pixmap::new(1, 1).unwrap(), fonts: FontSystem::new_with_locale_and_db_and_fallback("en".into(), db, Ours), letters: SwashCache::new(), laid: HashMap::new() }
}

fn colour(ink: Ink) -> Color { Color::from_rgba8((ink >> 24) as u8, (ink >> 16) as u8, (ink >> 8) as u8, ink as u8) }

fn paint(ink: Ink) -> Paint<'static> { Paint { shader: Shader::SolidColor(colour(ink)), anti_alias: true, ..Default::default() } }

fn shape([x, y, w, h]: Box4, round: f32) -> Path {
    let (r, mut p) = (round.min(w / 2.0).min(h / 2.0), PathBuilder::new());
    if r <= 0.0 { return PathBuilder::from_rect(Rect::from_xywh(x, y, w, h).unwrap()) }
    // How far the two middle points of a cubic lie from the corner, so that it looks like a quarter of a circle.
    let k = r * 0.447_715_2;
    p.move_to(x + r, y);
    p.line_to(x + w - r, y);
    p.cubic_to(x + w - k, y, x + w, y + k, x + w, y + r);
    p.line_to(x + w, y + h - r);
    p.cubic_to(x + w, y + h - k, x + w - k, y + h, x + w - r, y + h);
    p.line_to(x + r, y + h);
    p.cubic_to(x + k, y + h, x, y + h - k, x, y + h - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + k, x + k, y, x + r, y);
    p.close();
    p.finish().unwrap()
}

impl Soft {
    fn lay(&mut self, text: &str, font: Font, size: f32) -> &Buffer {
        let fonts = &mut self.fonts;
        self.laid.entry((text.into(), font, size.to_bits())).or_insert_with(|| {
            let mut b = Buffer::new(fonts, Metrics::new(size, size * 1.5));
            let attrs = match font { Font::Sans => Attrs::new().family(Family::Name("Inter")), Font::Bold => Attrs::new().family(Family::Name("Inter")).weight(Weight::BOLD), Font::Mono => Attrs::new().family(Family::Name("JetBrains Mono")) };
            b.set_size(None, None);
            b.set_text(text, &attrs, Shaping::Advanced, None);
            b.shape_until_scroll(fonts, false);
            b
        })
    }

    /// A pixel over what is there, with so much of it in 255.
    fn over(row: &mut [PremultipliedColorU8], x: i32, [r, g, b]: [u8; 3], a: u32) {
        let Some(p) = usize::try_from(x).ok().and_then(|x| row.get_mut(x)) else { return };
        let mix = |new: u8, old: u8| ((new as u32 * a + old as u32 * (255 - a) + 127) / 255) as u8;
        let alpha = (a + (p.alpha() as u32 * (255 - a) + 127) / 255).min(255) as u8;
        *p = PremultipliedColorU8::from_rgba(mix(r, p.red()).min(alpha), mix(g, p.green()).min(alpha), mix(b, p.blue()).min(alpha), alpha).unwrap();
    }
}

impl Draw for Soft {
    fn clear(&mut self, ink: Ink) { self.picture.fill(colour(ink)) }
    fn fill(&mut self, at: Box4, round: f32, ink: Ink) { self.picture.fill_path(&shape(at, round), &paint(ink), FillRule::Winding, Transform::identity(), None) }
    fn blend(&mut self, at: Box4, round: f32, from: Ink, to: Ink) {
        let stops = vec![GradientStop::new(0.0, colour(from)), GradientStop::new(1.0, colour(to))];
        let shader = LinearGradient::new(Point::from_xy(at[0], 0.0), Point::from_xy(at[0] + at[2], 0.0), stops, SpreadMode::Pad, Transform::identity()).unwrap();
        self.picture.fill_path(&shape(at, round), &Paint { shader, anti_alias: true, ..Default::default() }, FillRule::Winding, Transform::identity(), None);
    }
    fn frame(&mut self, at: Box4, round: f32, width: f32, ink: Ink) {
        self.picture.stroke_path(&shape(at, round), &paint(ink), &Stroke { width, ..Default::default() }, Transform::identity(), None);
    }
    /// tiny-skia has no blur. How far a pixel is from the edge says how much of the shape is left there, which is close to a real blur of a large shape.
    fn soft(&mut self, [x, y, w, h]: Box4, round: f32, blur: f32, ink: Ink) {
        let (wide, far) = (self.picture.width() as usize, blur * 3.0);
        let (mx, my, r) = (x + w / 2.0, y + h / 2.0, round.min(w / 2.0).min(h / 2.0));
        let rgb = [(ink >> 24) as u8, (ink >> 16) as u8, (ink >> 8) as u8];
        let (from, to) = ((x - far).max(0.0) as i32, (x + w + far) as i32);
        for (j, row) in self.picture.pixels_mut().chunks_mut(wide).enumerate().skip((y - far).max(0.0) as usize).take((h + far * 2.0) as usize) {
            for i in from..to {
                let (dx, dy) = ((i as f32 + 0.5 - mx).abs() - w / 2.0 + r, (j as f32 + 0.5 - my).abs() - h / 2.0 + r);
                let d = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r;
                // A curve that is near to the sum of a bell curve.
                let part = 1.0 / (1.0 + (d / blur * 1.7).exp());
                Self::over(row, i, rgb, (part * (ink & 0xff) as f32 + 0.5) as u32);
            }
        }
    }
    fn line(&mut self, through: &[[f32; 2]], width: f32, ink: Ink) {
        let mut p = PathBuilder::new();
        p.move_to(through[0][0], through[0][1]);
        for q in &through[1..] { p.line_to(q[0], q[1]) }
        self.picture.stroke_path(&p.finish().unwrap(), &paint(ink), &Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }, Transform::identity(), None);
    }
    fn width(&mut self, text: &str, font: Font, size: f32) -> f32 { self.lay(text, font, size).layout_runs().map(|r| r.line_w).fold(0.0, f32::max) }
    fn text(&mut self, x: f32, y: f32, text: &str, font: Font, size: f32, ink: Ink) {
        let glyphs: Vec<_> = self.lay(text, font, size).layout_runs().flat_map(|r| r.glyphs.iter().map(|g| g.physical((x, y), 1.0)).collect::<Vec<_>>()).collect();
        let wide = self.picture.width() as usize;
        let rgb = [(ink >> 24) as u8, (ink >> 16) as u8, (ink >> 8) as u8];
        for g in glyphs {
            let Some(i) = self.letters.get_image(&mut self.fonts, g.cache_key) else { continue };
            let (left, top, w) = (g.x + i.placement.left, g.y - i.placement.top, i.placement.width as usize);
            if w == 0 { continue }
            let (each, pixels) = (if i.content == SwashContent::Color { 4 } else { 1 }, self.picture.pixels_mut());
            for (j, line) in i.data.chunks(w * each).enumerate() {
                let Some(row) = usize::try_from(top + j as i32).ok().and_then(|y| pixels.chunks_mut(wide).nth(y)) else { continue };
                for (k, p) in line.chunks(each).enumerate() {
                    let (rgb, a) = if each == 4 { ([p[0], p[1], p[2]], p[3] as u32) } else { (rgb, p[0] as u32 * (ink & 0xff) / 255) };
                    if a > 0 { Self::over(row, left + k as i32, rgb, a) }
                }
            }
        }
    }
}

impl Back for Soft {
    fn device(&self) -> String { "processor".into() }
    fn size(&mut self, (w, h): (u32, u32)) { self.picture = Pixmap::new(w, h).unwrap() }
    fn draw(&mut self) -> &mut dyn Draw { self }
    fn pixels(&mut self, into: &mut Vec<u8>) {
        into.clear();
        into.extend(self.picture.pixels().iter().flat_map(|p| if p.alpha() == 255 { [p.red(), p.green(), p.blue(), 255] } else { let c = p.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }));
    }
}
