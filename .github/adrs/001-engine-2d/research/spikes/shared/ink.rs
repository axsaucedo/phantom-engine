//! The drawing side: neon lines, glow, cards and letters with tiny-skia, at true pixels.
//! All glow is drawn small, blurred once and laid under everything, so its price does not grow with what glows.
#![allow(dead_code)]
use tiny_skia::*;

pub const BLUE: u32 = 0x00b0ff;
pub const PINK: u32 = 0xff5e87;
pub const PURPLE: u32 = 0xa870ff;
pub const AMBER: u32 = 0xffb020;
pub const GREEN: u32 = 0x2ee6a0;
pub const RED: u32 = 0xff3b4e;
pub const INK: u32 = 0xf1eaff;
pub const DIM: u32 = 0x9d8fbd;

/// How long everything that moves takes, and its curve: fast, then settling.
pub const MOVE: f32 = 0.2;
pub fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Hue {
    /// The colour of a line is that of its place in the window, as ph's own lines have it.
    Neon,
    Of(u32),
    /// From the first colour at the first height to the second at the second.
    Down(u32, u32, f32, f32),
}

pub fn colour(hex: u32, alpha: f32) -> Color {
    let c = |s: u32| (hex >> s & 255) as f32 / 255.0;
    Color::from_rgba(c(16), c(8), c(0), alpha.clamp(0.0, 1.0)).unwrap()
}

/// One thing to draw. A frame is a list of these from back to front, so two frames can be compared.
#[derive(Clone, PartialEq)]
pub struct Item {
    pub path: Path,
    pub hue: Hue,
    pub alpha: f32,
    pub how: How,
}

#[derive(Clone, PartialEq)]
pub enum How {
    Fill,
    Line(Stroke),
    /// Light under everything, as wide as this line before it is blurred.
    Glow(Stroke),
}

struct Todo {
    path: Path,
    hue: Hue,
    alpha: f32,
    line: Option<Stroke>,
}

/// The small picture that holds the glow is this many times smaller.
pub const S: usize = 4;

pub struct Ink {
    pub map: Pixmap,
    /// Each colour with its grain below it, so that light can be added in one step.
    pub ground: Vec<u16>,
    pub glow: Pixmap,
    todo: Vec<Todo>,
    /// Turns of the colours, 0 to 1.
    pub drift: f32,
    /// A field of points on the ground: where one is, how far apart, how bright.
    pub dots: Option<(f32, f32, f32, f32)>,
}

impl Ink {
    pub fn new(w: u32, h: u32) -> Ink {
        let (w, h) = (w.max(16), h.max(16));
        let mut ground = vec![255 << 8; (w * h * 4) as usize];
        for (i, p) in ground.chunks_exact_mut(4).enumerate() {
            let (x, y) = ((i as u32 % w) as f32 / w as f32, (i as u32 / w) as f32 / h as f32);
            // Very dark purple, a little lighter at the top middle. The grain keeps the steps between so few shades from showing as rings.
            let l = (1.0 - ((x - 0.5).powi(2) * 1.6 + (y - 0.3).powi(2) * 1.4)).max(0.0);
            for (c, (low, high)) in [(6.0, 17.0), (3.0, 9.0), (13.0, 31.0)].into_iter().enumerate() {
                p[c] = ((low + (high - low) * l + grain(i)) as u16) << 8 | (grain(i) * 256.0) as u16;
            }
        }
        let small = |n: u32| n.div_ceil(S as u32) + 1;
        Ink { map: Pixmap::new(w, h).unwrap(), ground, glow: Pixmap::new(small(w), small(h)).unwrap(), todo: vec![], drift: 0.0, dots: None }
    }

    pub fn fill(&mut self, path: Option<Path>, hue: Hue, alpha: f32) {
        self.todo.extend(path.map(|path| Todo { path, hue, alpha, line: None }));
    }

    pub fn stroke(&mut self, path: Option<Path>, hue: Hue, alpha: f32, width: f32) {
        self.stroke_as(path, hue, alpha, round(width));
    }

    pub fn stroke_as(&mut self, path: Option<Path>, hue: Hue, alpha: f32, line: Stroke) {
        self.todo.extend(path.map(|path| Todo { path, hue, alpha, line: Some(line) }));
    }

    /// Light around a line. It lies under all that is filled or stroked, whenever it is asked for.
    pub fn glow(&mut self, path: &Option<Path>, hue: Hue, alpha: f32, width: f32) {
        self.glow_as(path, hue, alpha, round(width));
    }

    pub fn glow_as(&mut self, path: &Option<Path>, hue: Hue, alpha: f32, line: Stroke) {
        if let Some(p) = path {
            let t = Transform::from_scale(1.0 / S as f32, 1.0 / S as f32);
            self.glow.stroke_path(p, &paint(hue, alpha, self.drift), &line, t, None);
        }
    }

    /// The plain way to draw a list of items: all of it, every time.
    pub fn show(&mut self, items: &[Item]) {
        for i in items {
            match &i.how {
                How::Fill => self.fill(Some(i.path.clone()), i.hue, i.alpha),
                How::Line(s) => self.stroke_as(Some(i.path.clone()), i.hue, i.alpha, s.clone()),
                How::Glow(s) => self.glow_as(&Some(i.path.clone()), i.hue, i.alpha, s.clone()),
            }
        }
        self.finish();
    }

    /// Makes the picture: the ground, the light, then everything sharp in its order.
    pub fn finish(&mut self) {
        self.light();
        if let Some(d) = self.dots {
            self.field(d);
        }
        for t in std::mem::take(&mut self.todo) {
            let p = paint(t.hue, t.alpha, self.drift);
            match t.line {
                Some(s) => self.map.stroke_path(&t.path, &p, &s, Transform::identity(), None),
                None => self.map.fill_path(&t.path, &p, FillRule::Winding, Transform::identity(), None),
            }
        }
    }

    /// Written straight into the pixels, since a thousand circles as shapes would cost more than all the rest.
    fn field(&mut self, (x0, y0, step, bright): (f32, f32, f32, f32)) {
        let (w, h) = (self.map.width() as i32, self.map.height() as i32);
        let data = self.map.data_mut();
        let mut y = y0.rem_euclid(step);
        while y < h as f32 {
            let mut x = x0.rem_euclid(step);
            while x < w as f32 {
                for py in y as i32 - 1..=y as i32 + 2 {
                    for px in x as i32 - 1..=x as i32 + 2 {
                        let far = ((px as f32 + 0.5 - x).powi(2) + (py as f32 + 0.5 - y).powi(2)).sqrt();
                        let a = (1.9 - far).clamp(0.0, 1.0) * bright;
                        if a > 0.0 && (0..w).contains(&px) && (0..h).contains(&py) {
                            let p = &mut data[((py * w + px) * 4) as usize..][..3];
                            p.iter_mut().zip([120.0, 90.0, 190.0]).for_each(|(p, c)| *p = (*p as f32 + (c - *p as f32) * a) as u8);
                        }
                    }
                }
                x += step;
            }
            y += step;
        }
    }

    fn light(&mut self) {
        let (sw, sh) = (self.glow.width() as usize, self.glow.height() as usize);
        let near = spread(&self.glow, (0, 0, sw, sh));
        self.glow.fill(Color::TRANSPARENT);
        let (w, h) = (self.map.width() as usize, self.map.height() as usize);
        let band = h.div_ceil(4);
        let (near, ground) = (&near, &self.ground);
        std::thread::scope(|s| {
            for (b, out) in self.map.data_mut().chunks_mut(band * w * 4).enumerate() {
                s.spawn(move || lay(out, (0, b * band, w), ground, w, near, (0, 0, sw, sh)));
            }
        });
    }
}

/// The light of a part of the small picture of glowing lines, from x, y and w by h pixels: four numbers for each, so that the compiler can do
/// them in one step.
pub fn spread(glow: &Pixmap, (x, y, w, h): (usize, usize, usize, usize)) -> Vec<[f32; 4]> {
    let mut near = Vec::with_capacity(w * h);
    for y in y..y + h {
        near.extend(glow.data()[(y * glow.width() as usize + x) * 4..][..w * 4].chunks_exact(4).map(|p| [p[0] as f32, p[1] as f32, p[2] as f32, 0.0]));
    }
    // Two widths of light: a tight one that makes the line look hot and a wide one that fills the air round it.
    blur(&mut near, w, 1);
    let mut wide = near.clone();
    blur(&mut wide, w, 5);
    near.iter_mut().zip(&wide).for_each(|(n, w)| *n = std::array::from_fn(|c| n[c] * 0.55 + w[c] * 1.5));
    near
}

/// Fills `out`, which begins at the pixel x0, y0 of the picture, with the ground and the light on it, wide pixels in each row. The rows of the
/// ground and of `out` are those of the whole picture, full pixels long. The light may be of a part, from lx, ly in its own small pixels.
pub fn lay(out: &mut [u8], (x0, y0, wide): (usize, usize, usize), ground: &[u16], full: usize, light: &[[f32; 4]], (lx, ly, sw, sh): (usize, usize, usize, usize)) {
    // A row of the light made as wide as the picture serves four or eight rows of it, and the loops over whole rows are what the compiler makes fast.
    let stretch = |a: usize| -> Vec<f32> {
        let row = &light[(a - ly).min(sh - 1) * sw..][..sw];
        (x0..x0 + wide)
            .flat_map(|x| {
                let sx = ((x as f32 + 0.5) / S as f32 - 0.5).max(0.0);
                let (l, r, t) = (row[sx as usize - lx], row[sx as usize - lx + 1], sx.fract());
                std::array::from_fn::<f32, 4, _>(|c| (l[c] + (r[c] - l[c]) * t) * 256.0)
            })
            .collect()
    };
    let (mut at, mut up, mut down) = (None, vec![], vec![]);
    for (y, out) in out.chunks_mut(full * 4).enumerate() {
        let y = y0 + y;
        let sy = ((y as f32 + 0.5) / S as f32 - 0.5).max(0.0);
        let (a, t) = (sy as usize, sy.fract());
        if at != Some(a) {
            up = if a > 0 && at == Some(a - 1) { down } else { stretch(a) };
            down = stretch(a + 1);
            at = Some(a);
        }
        let from = &ground[(y * full + x0) * 4..][..wide * 4];
        for (((p, g), u), d) in out[..wide * 4].iter_mut().zip(from).zip(&up).zip(&down) {
            *p = (g.saturating_add((u + (d - u) * t) as u16) >> 8) as u8;
        }
    }
}

/// Up to one step of brightness, different for each pixel and always the same.
fn grain(i: usize) -> f32 {
    ((i as u32).wrapping_mul(0x9e37_79b1).rotate_left(13).wrapping_mul(0x85eb_ca6b) >> 24) as f32 / 256.0
}

/// Twice the mean of 2r + 1 neighbours each way, which is close to a true blur.
pub fn blur(v: &mut [[f32; 4]], w: usize, r: usize) {
    let (k, h) = (1.0 / (2 * r + 1) as f32, v.len() / w);
    let more = |s: [f32; 4], a: [f32; 4]| std::array::from_fn(|c| s[c] + a[c]);
    let less = |s: [f32; 4], a: [f32; 4]| std::array::from_fn(|c| s[c] - a[c]);
    let mut to = vec![[0f32; 4]; v.len()];
    for _ in 0..2 {
        for (from, to) in v.chunks_exact(w).zip(to.chunks_exact_mut(w)) {
            let mut sum = [0f32; 4];
            for x in 0..w + r {
                if x < w {
                    sum = more(sum, from[x]);
                }
                if x > 2 * r {
                    sum = less(sum, from[x - 2 * r - 1]);
                }
                if x >= r {
                    to[x - r] = sum.map(|s| s * k);
                }
            }
        }
        // Down the picture a whole row at a time, which the compiler makes fast.
        let mut sum = vec![[0f32; 4]; w];
        for y in 0..h + r {
            if y < h {
                sum.iter_mut().zip(&to[y * w..][..w]).for_each(|(s, a)| *s = more(*s, *a));
            }
            if y > 2 * r {
                sum.iter_mut().zip(&to[(y - 2 * r - 1) * w..][..w]).for_each(|(s, a)| *s = less(*s, *a));
            }
            if y >= r {
                v[(y - r) * w..][..w].iter_mut().zip(&sum).for_each(|(o, s)| *o = s.map(|s| (s * k).max(0.0)));
            }
        }
    }
}

pub fn paint(hue: Hue, alpha: f32, drift: f32) -> Paint<'static> {
    // One turn of the colours takes 900 pixels, in the order that ph's lines have.
    const TURN: f32 = 450.0;
    let stop = GradientStop::new;
    let shader = match hue {
        Hue::Of(c) => Shader::SolidColor(colour(c, alpha)),
        Hue::Neon => {
            let stops = vec![stop(0.0, colour(BLUE, alpha)), stop(0.33, colour(PINK, alpha)), stop(0.67, colour(PURPLE, alpha)), stop(1.0, colour(BLUE, alpha))];
            let d = -drift.fract() * TURN;
            LinearGradient::new(Point::from_xy(d, d), Point::from_xy(d + TURN, d + TURN), stops, SpreadMode::Repeat, Transform::identity()).unwrap()
        }
        Hue::Down(a, b, y0, y1) => {
            LinearGradient::new(Point::from_xy(0.0, y0), Point::from_xy(0.0, y1.max(y0 + 1.0)), vec![stop(0.0, colour(a, alpha)), stop(1.0, colour(b, alpha))], SpreadMode::Pad, Transform::identity()).unwrap()
        }
    };
    Paint { shader, anti_alias: true, ..Default::default() }
}

pub fn round(width: f32) -> Stroke {
    Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }
}

pub fn card(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0);
    let k = r * 0.4477; // what is left of a corner's control point for a round one
    let mut p = PathBuilder::new();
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
    p.finish()
}

/// A line from the right side of one thing to the left side of another.
pub fn link(a: (f32, f32), b: (f32, f32), bend: f32) -> Option<Path> {
    let d = ((b.0 - a.0).abs() * 0.5).max(bend);
    let mut p = PathBuilder::new();
    p.move_to(a.0, a.1);
    p.cubic_to(a.0 + d, a.1, b.0 - d, b.1, b.0, b.1);
    p.finish()
}

pub fn dot(x: f32, y: f32, r: f32) -> Option<Path> {
    PathBuilder::from_circle(x, y, r)
}

/// Letters as shapes, from a font that every Mac has.
pub struct Font(ttf_parser::Face<'static>);

impl Font {
    pub fn new(weight: f32) -> Font {
        let bytes = std::fs::read("/System/Library/Fonts/SFNSRounded.ttf").expect("the system's rounded font");
        let mut f = ttf_parser::Face::parse(Box::leak(bytes.into_boxed_slice()), 0).expect("a font");
        f.set_variation(ttf_parser::Tag::from_bytes(b"wght"), weight);
        Font(f)
    }

    fn glyphs(&self, text: &str) -> Vec<(ttf_parser::GlyphId, f32)> {
        let mut x = 0.0;
        text.chars()
            .filter_map(|c| self.0.glyph_index(c))
            .map(|g| {
                let at = x;
                x += self.0.glyph_hor_advance(g).unwrap_or(0) as f32;
                (g, at)
            })
            .collect()
    }

    pub fn width(&self, text: &str, size: f32) -> f32 {
        let units: u32 = text.chars().filter_map(|c| self.0.glyph_index(c)).map(|g| self.0.glyph_hor_advance(g).unwrap_or(0) as u32).sum();
        units as f32 * size / self.0.units_per_em() as f32
    }

    /// The text as it fits in a width, with three dots if it does not.
    pub fn fit(&self, text: &str, size: f32, width: f32) -> String {
        if text.len() < 200 && self.width(text, size) <= width {
            return text.into();
        }
        // No card has room for more, and each letter that is too many is measured again.
        let mut s: String = text.chars().take(200).collect();
        while !s.is_empty() && self.width(&s, size) + self.width("…", size) > width {
            s.pop();
        }
        s.trim_end().to_string() + "…"
    }

    /// The text with the foot of its letters at y.
    pub fn text(&self, text: &str, x: f32, y: f32, size: f32) -> Option<Path> {
        struct Pen(PathBuilder, f32, f32, f32);
        impl ttf_parser::OutlineBuilder for Pen {
            fn move_to(&mut self, x: f32, y: f32) {
                self.0.move_to(self.1 + x * self.3, self.2 - y * self.3)
            }
            fn line_to(&mut self, x: f32, y: f32) {
                self.0.line_to(self.1 + x * self.3, self.2 - y * self.3)
            }
            fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
                self.0.quad_to(self.1 + a * self.3, self.2 - b * self.3, self.1 + x * self.3, self.2 - y * self.3)
            }
            fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
                let (px, py, k) = (self.1, self.2, self.3);
                self.0.cubic_to(px + a * k, py - b * k, px + c * k, py - d * k, px + x * k, py - y * k)
            }
            fn close(&mut self) {
                self.0.close()
            }
        }
        let k = size / self.0.units_per_em() as f32;
        let mut pen = Pen(PathBuilder::new(), 0.0, y, k);
        for (g, at) in self.glyphs(text) {
            pen.1 = x + at * k;
            self.0.outline_glyph(g, &mut pen);
        }
        pen.0.finish()
    }
}
