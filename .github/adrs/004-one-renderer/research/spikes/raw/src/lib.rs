//! Vulkan and OpenGL with no library above them. Each shape is a box for 1 small shader. There is no text: a graphics card knows no letters, so that would
//! take shaping, a rasteriser and a picture with all glyphs in it, which we would write or take from a library.
pub mod gl;
pub mod vulkan;
use scenes::{Box4, Draw, Font, Ink};

/// What the shader gets for each shape.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shape { at: [f32; 4], from: [f32; 4], to: [f32; 4], how: [f32; 4] }

#[derive(Default)]
pub struct Shapes { all: Vec<Shape>, ground: [f32; 4] }

/// As many as 1 picture may have here.
const MOST: usize = 4096;

fn colour(ink: Ink) -> [f32; 4] { [24, 16, 8, 0].map(|s| (ink >> s & 0xff) as f32 / 255.0) }

impl Shapes {
    fn put(&mut self, at: Box4, from: Ink, to: Ink, how: [f32; 4]) { self.all.push(Shape { at, from: colour(from), to: colour(to), how }) }
    fn bytes(&self) -> &[u8] {
        assert!(self.all.len() <= MOST, "too many shapes");
        // SAFETY: a shape is 16 numbers without gaps.
        unsafe { std::slice::from_raw_parts(self.all.as_ptr().cast(), size_of_val(&self.all[..])) }
    }
}

impl Draw for Shapes {
    fn clear(&mut self, ink: Ink) { self.all.clear(); let c = colour(ink); self.ground = [c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]] }
    fn fill(&mut self, at: Box4, round: f32, ink: Ink) { self.put(at, ink, ink, [round.min(at[2] / 2.0).min(at[3] / 2.0), 0.0, 0.0, 0.0]) }
    fn blend(&mut self, at: Box4, round: f32, from: Ink, to: Ink) { self.put(at, from, to, [round.min(at[2] / 2.0).min(at[3] / 2.0), 0.0, 0.0, 0.0]) }
    fn frame(&mut self, at: Box4, round: f32, width: f32, ink: Ink) { self.put(at, ink, ink, [round, width, 0.0, 0.0]) }
    fn soft(&mut self, at: Box4, round: f32, blur: f32, ink: Ink) { self.put(at, ink, ink, [round, 0.0, blur, 0.0]) }
    fn line(&mut self, through: &[[f32; 2]], width: f32, ink: Ink) { for w in through.windows(2) { self.put([w[0][0], w[0][1], w[1][0], w[1][1]], ink, ink, [width / 2.0, 0.0, 0.0, 1.0]) } }
    /// A guess, so that the page still breaks its lines.
    fn width(&mut self, text: &str, _: Font, size: f32) -> f32 { text.chars().count() as f32 * size * 0.55 }
    fn text(&mut self, _: f32, _: f32, _: &str, _: Font, _: f32, _: Ink) {}
}

fn straight(data: &[u8], into: &mut Vec<u8>) {
    into.extend(data.chunks_exact(4).flat_map(|p| {
        let a = p[3] as u32;
        if a == 255 { return [p[0], p[1], p[2], 255] }
        let whole = |v: u8| (v as u32 * 255 + a / 2).checked_div(a).unwrap_or(0).min(255) as u8;
        [whole(p[0]), whole(p[1]), whole(p[2]), p[3]]
    }));
}
