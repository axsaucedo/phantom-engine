//! Today's way on the Mac: Core Graphics and Core Text with the fonts of the system.
use objc2_core_foundation::*;
use objc2_core_graphics::*;
use objc2_core_text::*;
use scenes::{Box4, Draw, Font, Ink, bench::Back};
use std::{collections::HashMap, ptr};

pub struct Apple {
    c: CFRetained<CGContext>,
    space: CFRetained<CGColorSpace>,
    data: Vec<u8>,
    size: (usize, usize),
    laid: HashMap<(String, Font, u32, Ink), (CFRetained<CTLine>, f32)>,
}

fn context(data: &mut [u8], (w, h): (usize, usize), space: &CGColorSpace) -> CFRetained<CGContext> {
    // SAFETY: the memory is w times h pixels of 4 bytes, and outlives the context. 1 is the alpha last and multiplied.
    let c = unsafe { CGBitmapContextCreate(data.as_mut_ptr().cast(), w, h, 8, w * 4, Some(space), 1) }.expect("a context");
    // From the top left, as the scenes have it.
    CGContext::translate_ctm(Some(&c), 0.0, h as f64);
    CGContext::scale_ctm(Some(&c), 1.0, -1.0);
    c
}

pub fn open() -> Apple {
    let (space, mut data) = (CGColorSpace::new_device_rgb().unwrap(), vec![0; 4]);
    Apple { c: context(&mut data, (1, 1), &space), space, data, size: (1, 1), laid: HashMap::new() }
}

fn colour(ink: Ink) -> CFRetained<CGColor> {
    let p = |s: u32| (ink >> s & 0xff) as f64 / 255.0;
    CGColor::new_generic_rgb(p(24), p(16), p(8), p(0))
}

fn rect([x, y, w, h]: Box4) -> CGRect { CGRect { origin: CGPoint { x: x as f64, y: y as f64 }, size: CGSize { width: w as f64, height: h as f64 } } }

impl Apple {
    fn shape(&self, at: Box4, round: f32) {
        let r = round.min(at[2] / 2.0).min(at[3] / 2.0) as f64;
        // SAFETY: a null matrix is none.
        let p = unsafe { CGPath::with_rounded_rect(rect(at), r, r, ptr::null()) };
        CGContext::begin_path(Some(&self.c));
        CGContext::add_path(Some(&self.c), Some(&p));
    }

    fn lay(&mut self, text: &str, font: Font, size: f32, ink: Ink) -> &(CFRetained<CTLine>, f32) {
        self.laid.entry((text.into(), font, size.to_bits(), ink)).or_insert_with(|| {
            let s = CFMutableAttributedString::new(None, 0).unwrap();
            // SAFETY: every range is inside the string, and each attribute has the type its name asks for.
            unsafe {
                let kind = if font == Font::Mono { CTFontUIFontType::UserFixedPitch } else { CTFontUIFontType::System };
                let plain = CTFont::new_ui_font_for_language(kind, size as f64, None).unwrap();
                let b = CTFontSymbolicTraits::TraitBold;
                let f = if font == Font::Bold { plain.copy_with_symbolic_traits(0.0, ptr::null(), b, b).unwrap_or(plain) } else { plain };
                CFMutableAttributedString::replace_string(Some(&s), CFRange { location: 0, length: 0 }, Some(&CFString::from_str(text)));
                let all = CFRange { location: 0, length: text.encode_utf16().count() as isize };
                CFMutableAttributedString::set_attribute(Some(&s), all, Some(kCTFontAttributeName), Some(&f));
                CFMutableAttributedString::set_attribute(Some(&s), all, Some(kCTForegroundColorAttributeName), Some(&colour(ink)));
                let line = CTLine::with_attributed_string(&s);
                let wide = line.typographic_bounds(ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
                (line, wide as f32)
            }
        })
    }
}

impl Draw for Apple {
    fn clear(&mut self, ink: Ink) {
        let all = [0.0, 0.0, self.size.0 as f32, self.size.1 as f32];
        CGContext::clear_rect(Some(&self.c), rect(all));
        self.fill(all, 0.0, ink);
    }
    fn fill(&mut self, at: Box4, round: f32, ink: Ink) {
        self.shape(at, round);
        CGContext::set_fill_color_with_color(Some(&self.c), Some(&colour(ink)));
        CGContext::fill_path(Some(&self.c));
    }
    fn blend(&mut self, at: Box4, round: f32, from: Ink, to: Ink) {
        let parts: Vec<f64> = [from, to].iter().flat_map(|i| [24, 16, 8, 0].map(|s| (i >> s & 0xff) as f64 / 255.0)).collect();
        CGContext::save_g_state(Some(&self.c));
        self.shape(at, round);
        CGContext::clip(Some(&self.c));
        // SAFETY: 2 colours of 4 parts, and no places means from one end to the other.
        let g = unsafe { CGGradient::with_color_components(Some(&self.space), parts.as_ptr(), ptr::null(), 2) };
        let p = |x: f32| CGPoint { x: x as f64, y: 0.0 };
        CGContext::draw_linear_gradient(Some(&self.c), g.as_deref(), p(at[0]), p(at[0] + at[2]), CGGradientDrawingOptions(0));
        CGContext::restore_g_state(Some(&self.c));
    }
    fn frame(&mut self, at: Box4, round: f32, width: f32, ink: Ink) {
        self.shape(at, round);
        CGContext::set_line_width(Some(&self.c), width as f64);
        CGContext::set_stroke_color_with_color(Some(&self.c), Some(&colour(ink)));
        CGContext::stroke_path(Some(&self.c));
    }
    /// Core Graphics only knows shadows, so the shape itself is drawn far outside and its shadow falls here.
    fn soft(&mut self, [x, y, w, h]: Box4, round: f32, blur: f32, ink: Ink) {
        const FAR: f32 = 10000.0;
        CGContext::save_g_state(Some(&self.c));
        // The offset of a shadow isn't turned with the picture. Its blur is twice the sigma.
        CGContext::set_shadow_with_color(Some(&self.c), CGSize { width: FAR as f64, height: 0.0 }, blur as f64 * 2.0, Some(&colour(ink)));
        self.shape([x - FAR, y, w, h], round);
        CGContext::set_fill_color_with_color(Some(&self.c), Some(&colour(ink | 0xff)));
        CGContext::fill_path(Some(&self.c));
        CGContext::restore_g_state(Some(&self.c));
    }
    fn line(&mut self, through: &[[f32; 2]], width: f32, ink: Ink) {
        CGContext::begin_path(Some(&self.c));
        CGContext::move_to_point(Some(&self.c), through[0][0] as f64, through[0][1] as f64);
        for p in &through[1..] { CGContext::add_line_to_point(Some(&self.c), p[0] as f64, p[1] as f64) }
        CGContext::set_line_width(Some(&self.c), width as f64);
        CGContext::set_line_cap(Some(&self.c), CGLineCap::Round);
        CGContext::set_line_join(Some(&self.c), CGLineJoin::Round);
        CGContext::set_stroke_color_with_color(Some(&self.c), Some(&colour(ink)));
        CGContext::stroke_path(Some(&self.c));
    }
    fn width(&mut self, text: &str, font: Font, size: f32) -> f32 { self.lay(text, font, size, 0xff).1 }
    fn text(&mut self, x: f32, y: f32, text: &str, font: Font, size: f32, ink: Ink) {
        let line = self.lay(text, font, size, ink).0.clone();
        // Letters stand on their heads in a picture from the top left, so they're turned back.
        CGContext::set_text_matrix(Some(&self.c), CGAffineTransform { a: 1.0, b: 0.0, c: 0.0, d: -1.0, tx: 0.0, ty: 0.0 });
        CGContext::set_text_position(Some(&self.c), x as f64, y as f64);
        // SAFETY: both are alive.
        unsafe { line.draw(&self.c) };
    }
}

impl Back for Apple {
    fn device(&self) -> String { "processor".into() }
    fn size(&mut self, (w, h): (u32, u32)) {
        self.size = (w as usize, h as usize);
        let mut data = vec![0; self.size.0 * self.size.1 * 4];
        self.c = context(&mut data, self.size, &self.space);
        self.data = data;
    }
    fn draw(&mut self) -> &mut dyn Draw { self }
    fn pixels(&mut self, into: &mut Vec<u8>) {
        into.clear();
        // SAFETY: it's the memory that the context draws into, and nothing draws now.
        let data = unsafe { std::slice::from_raw_parts(CGBitmapContextGetData(Some(&self.c)) as *const u8, self.data.len()) };
        into.extend(data.chunks_exact(4).flat_map(|p| { let a = p[3] as u32; let whole = |v: u8| (v as u32 * 255 + a / 2).checked_div(a).unwrap_or(0).min(255) as u8; if a == 255 { [p[0], p[1], p[2], 255] } else { [whole(p[0]), whole(p[1]), whole(p[2]), p[3]] } }));
    }
}
