//! The 3 made-up scenes, and the small interface that a backend has to fill to draw them. All numbers are pixels from the top left.

pub mod bench;

/// 0xRRGGBBAA, not multiplied.
pub type Ink = u32;
/// x, y, width, height.
pub type Box4 = [f32; 4];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Font { Sans, Bold, Mono }

pub trait Draw {
    fn clear(&mut self, ink: Ink);
    fn fill(&mut self, at: Box4, round: f32, ink: Ink);
    /// From one ink on the left to the other on the right.
    fn blend(&mut self, at: Box4, round: f32, from: Ink, to: Ink);
    fn frame(&mut self, at: Box4, round: f32, width: f32, ink: Ink);
    /// A soft shape, for a shadow or a glow. `blur` is the sigma.
    fn soft(&mut self, at: Box4, round: f32, blur: f32, ink: Ink);
    /// A line through points, with round ends and corners.
    fn line(&mut self, through: &[[f32; 2]], width: f32, ink: Ink);
    fn width(&mut self, text: &str, font: Font, size: f32) -> f32;
    /// `y` is the base line. The backend shapes the letters, and finds another font for those that this one lacks.
    #[allow(clippy::too_many_arguments)]
    fn text(&mut self, x: f32, y: f32, text: &str, font: Font, size: f32, ink: Ink);
}

pub const A: (u32, u32) = (1400, 1800);
pub const B: (u32, u32) = (1000, 440);
pub const C: (u32, u32) = (1600, 1000);

const GROUND: Ink = 0x0d0718ff;
const INK: Ink = 0xf1eaffff;
const DIM: Ink = 0xa995d0ff;
const PURPLE: Ink = 0xa870ffff;
const BLUE: Ink = 0x00b0ffff;
const PINK: Ink = 0xff5e87ff;
const PANEL: Ink = 0x1a1030ff;
const LINE: Ink = 0x2a2340ff;

pub const PAGE: &str = include_str!("../a.md");

/// Words of one line with their looks: bold between two stars, code between backticks.
fn words(s: &str) -> Vec<(String, Font)> {
    let (mut out, mut font, mut word) = (vec![], Font::Sans, String::new());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        let turn = match c {
            '*' if it.peek() == Some(&'*') => { it.next(); Font::Bold }
            '`' => Font::Mono,
            _ => Font::Sans,
        };
        if turn != Font::Sans {
            if !word.is_empty() { out.push((std::mem::take(&mut word), font)) }
            font = if font == turn { Font::Sans } else { turn };
            continue;
        }
        word.push(c);
        // Chinese and Japanese break after any letter.
        if c == ' ' || ('\u{2e80}'..'\u{fe00}').contains(&c) { out.push((std::mem::take(&mut word), font)) }
    }
    if !word.is_empty() { out.push((word, font)) }
    out
}

/// A paragraph, broken into lines. Where it ends.
#[allow(clippy::too_many_arguments)]
fn paragraph(d: &mut dyn Draw, s: &str, x: f32, y: f32, wide: f32, size: f32, ink: Ink, whole: Option<Font>) -> f32 {
    let (step, mut y) = (size * 1.5, y);
    let right = s.chars().next().is_some_and(|c| ('\u{590}'..'\u{900}').contains(&c));
    let mut lines: Vec<Vec<(String, Font)>> = vec![vec![]];
    let mut at = 0.0;
    for (w, f) in words(s) {
        let f = whole.unwrap_or(f);
        let n = d.width(&w, f, size);
        if at + n > wide && at > 0.0 { lines.push(vec![]); at = 0.0 }
        at += n;
        let line = lines.last_mut().unwrap();
        match line.last_mut() {
            Some(l) if l.1 == f => l.0.push_str(&w),
            _ => line.push((w, f)),
        }
    }
    for line in lines {
        let mut at = x;
        for (t, f) in line {
            let n = d.width(&t, f, size);
            if right { at = x + wide - d.width(t.trim_end(), f, size) }
            if f == Font::Mono { d.fill([at - 4.0, y + size * 0.15, n + 8.0, size * 1.25], 6.0, PANEL) }
            d.text(at, y + size * 1.08, &t, f, size, if f == Font::Mono { BLUE } else { ink });
            at += n;
        }
        y += step;
    }
    y
}

/// Colours for a line of Rust, as simple as can be.
fn code(l: &str) -> Vec<(String, Ink)> {
    if l.trim_start().starts_with("//") { return vec![(l.into(), DIM)] }
    let (l, rest) = l.split_once("//").map_or((l, None), |(a, b)| (a, Some(["//", b].concat())));
    let mut out: Vec<(String, Ink)> = vec![];
    let mut word = String::new();
    for c in l.chars().chain(['\0']) {
        if c.is_alphanumeric() || c == '_' { word.push(c); continue }
        if !word.is_empty() {
            let ink = match word.as_str() {
                "fn" | "let" | "if" | "else" => PINK,
                "f32" | "usize" => BLUE,
                w if w.starts_with(|c: char| c.is_ascii_digit()) => PURPLE,
                _ => INK,
            };
            out.push((std::mem::take(&mut word), ink));
        }
        if c != '\0' { out.push((c.into(), DIM)) }
    }
    if let Some(r) = rest { out.push((r, DIM)) }
    out
}

/// The page, moved up by `scroll`. How high all of it is.
pub fn a(d: &mut dyn Draw, scroll: f32) -> f32 {
    d.clear(GROUND);
    let (x, wide, mut y) = (90.0, A.0 as f32 - 180.0, 60.0 - scroll);
    let (mut fenced, mut row) = (false, 0);
    for l in PAGE.lines() {
        if l.starts_with("```") { fenced = !fenced; y += 14.0; continue }
        if fenced {
            d.fill([x, y - 2.0, wide, 42.0], 0.0, PANEL);
            let mut at = x + 24.0;
            for (t, ink) in code(l) {
                d.text(at, y + 28.0, &t, Font::Mono, 25.0, ink);
                at += d.width(&t, Font::Mono, 25.0);
            }
            y += 38.0;
            continue;
        }
        if let Some(cells) = l.strip_prefix('|') {
            if cells.starts_with('-') { continue }
            if row == 0 { d.fill([x, y, wide, 50.0], 8.0, PANEL) }
            let (font, ink) = if row == 0 { (Font::Bold, PURPLE) } else { (Font::Sans, INK) };
            for (i, c) in cells.split('|').map(str::trim).enumerate() { d.text(x + 20.0 + i as f32 * wide / 4.0, y + 34.0, c, font, 26.0, ink) }
            y += 50.0;
            d.fill([x, y, wide, 2.0], 0.0, LINE);
            row += 1;
            continue;
        }
        row = 0;
        if l.is_empty() {
            y += 18.0;
        } else if let Some(t) = l.strip_prefix("# ") {
            y = paragraph(d, t, x, y, wide, 56.0, INK, Some(Font::Bold));
            d.blend([x, y, 260.0, 5.0], 2.5, PURPLE, PINK);
            y += 14.0;
        } else if let Some(t) = l.strip_prefix("## ") {
            y = paragraph(d, t, x, y + 10.0, wide, 38.0, PURPLE, Some(Font::Bold));
        } else if let Some(t) = l.strip_prefix("### ") {
            y = paragraph(d, t, x, y + 6.0, wide, 31.0, BLUE, Some(Font::Bold));
        } else if let Some(t) = l.strip_prefix("- ") {
            d.fill([x + 8.0, y + 16.0, 10.0, 10.0], 5.0, PINK);
            y = paragraph(d, t, x + 40.0, y, wide - 40.0, 28.0, INK, None);
        } else {
            y = paragraph(d, l, x, y, wide, 28.0, INK, None);
        }
    }
    y + scroll + 60.0
}

/// A card that the ground of the terminal shows through.
pub fn b(d: &mut dyn Draw) {
    d.clear(0);
    let card = [40.0, 30.0, 920.0, 370.0];
    d.soft([40.0, 42.0, 920.0, 370.0], 26.0, 16.0, 0x000000a0);
    d.fill(card, 26.0, 0x1a1030c8);
    d.frame(card, 26.0, 2.5, 0xa870ffb0);
    d.blend([40.0, 62.0, 6.0, 306.0], 3.0, PURPLE, PINK);
    d.text(84.0, 98.0, "May the north lamp burn all night?", Font::Bold, 36.0, INK);
    d.text(84.0, 138.0, "Lighthouse · 4 minutes ago", Font::Sans, 24.0, DIM);
    paragraph(d, "It uses **2 litres of oil** more than on other nights. The harbour expects `7` ships, and the fog is thick.", 84.0, 164.0, 830.0, 27.0, INK, None);
    d.soft([84.0, 300.0, 170.0, 62.0], 31.0, 12.0, 0xa870ff90);
    d.blend([84.0, 300.0, 170.0, 62.0], 31.0, PURPLE, PINK);
    d.text(142.0, 341.0, "Yes", Font::Bold, 28.0, 0x0b0912ff);
    d.frame([278.0, 300.0, 170.0, 62.0], 31.0, 2.5, 0xa995d0a0);
    d.text(345.0, 341.0, "No", Font::Bold, 28.0, INK);
}

/// A snake that glides for ever, `t` in seconds.
pub fn c(d: &mut dyn Draw, t: f32) {
    d.clear(GROUND);
    let (w, h) = (C.0 as f32, C.1 as f32);
    for i in 0..30 { for j in 0..17 { d.fill([50.0 + i as f32 * 52.0, 90.0 + j as f32 * 52.0, 3.0, 3.0], 1.5, LINE) } }
    d.frame([24.0, 64.0, w - 48.0, h - 88.0], 22.0, 3.0, 0xa870ff80);
    let way = |s: f32| [w / 2.0 + (w / 2.0 - 140.0) * (s * 0.9).sin(), h / 2.0 + 20.0 + (h / 2.0 - 150.0) * (s * 1.7).sin()];
    let body: Vec<[f32; 2]> = (0..90).map(|i| way(t - i as f32 * 0.016)).collect();
    let head = body[0];
    d.soft([head[0] - 50.0, head[1] - 50.0, 100.0, 100.0], 50.0, 24.0, 0xa870ffa0);
    d.line(&body, 38.0, 0x6a3fc0ff);
    d.line(&body, 26.0, PURPLE);
    d.line(&body[..45], 10.0, 0xd8c0ffff);
    d.fill([head[0] - 23.0, head[1] - 23.0, 46.0, 46.0], 23.0, 0xd8c0ffff);
    for s in [-1.0, 1.0] { d.fill([head[0] - 5.0 + s * 9.0, head[1] - 9.0, 10.0, 12.0], 5.0, GROUND) }
    let beat = 1.0 + 0.12 * (t * 5.0).sin();
    let berry = [1180.0, 320.0];
    d.soft([berry[0] - 30.0, berry[1] - 30.0, 60.0, 60.0], 30.0, 18.0 * beat, PINK);
    d.fill([berry[0] - 20.0 * beat, berry[1] - 20.0 * beat, 40.0 * beat, 40.0 * beat], 20.0 * beat, PINK);
    for i in 0..40 {
        let (k, age) = (i as f32, (t * 0.7 + i as f32 * 0.37).fract());
        let (far, turn) = (age * 190.0, k * 2.4);
        let fade = ((1.0 - age) * 220.0) as u32;
        d.fill([berry[0] + far * turn.cos() - 4.0, berry[1] + far * turn.sin() - 4.0, 8.0, 8.0], 4.0, 0xff5e8700 | fade);
    }
    d.text(40.0, 44.0, &format!("Score {}", (t * 3.0) as u32), Font::Bold, 30.0, INK);
    d.text(w - 210.0, 44.0, "Best 128", Font::Sans, 28.0, DIM);
}
