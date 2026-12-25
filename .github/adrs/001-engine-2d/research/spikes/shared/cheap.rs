//! Draws again only what changed. The picture is cut into tiles of whole cells. Two lists of items are compared, the tiles that a changed item
//! touches are drawn again from all items that reach them, and those tiles are what has to be sent.
#![allow(dead_code)]
use crate::ink::*;
pub use crate::pane::Part;
use tiny_skia::*;

/// A tile in cells, unless with_tile says another. Few and large ones cost less to send, small ones less to draw. Of six sizes this one cost
/// least for the program and ph together.
const TILE: (u32, u32) = (14, 3);
/// How far light reaches past its line, in small pixels: two blurs of 1 and two of 5, one for the soft enlarging, and one for a smooth edge.
const REACH: usize = 14;

/// An item as it was drawn last, with what is dear to work out: the outline of its line and where it is.
struct Kept {
    item: Item,
    outline: Option<Path>,
    /// The tiles that it or its light reaches.
    tiles: Vec<usize>,
    /// Its colours and how much of each pixel it covers, with their place, once it was drawn a second time without a change.
    pixels: Option<(Pixmap, Mask, usize, usize)>,
    drawn: bool,
}

/// What has more pixels than this is drawn from its shape each time: a long curve is mostly air.
const LARGEST: f32 = 65536.0;

pub struct Cheap {
    /// Where tiles are drawn. Shapes are drawn whole, since cutting them off at a tile moves their edges a little, so what lies round the tiles
    /// that were asked for is spoilt. That is no harm: a tile is always begun anew from the ground.
    map: Pixmap,
    ground: Vec<u16>,
    glow: Pixmap,
    cell: (u32, u32),
    tile: (u32, u32),
    /// Tiles across and down.
    grid: (usize, usize),
    before: Vec<Kept>,
    fresh: bool,
}

impl Cheap {
    pub fn new(w: u32, h: u32, cell: (u32, u32)) -> Cheap {
        Cheap::with_tile(w, h, cell, TILE)
    }

    pub fn with_tile(w: u32, h: u32, cell: (u32, u32), tile: (u32, u32)) -> Cheap {
        let Ink { map, ground, glow, .. } = Ink::new(w, h);
        let grid = (map.width().div_ceil(tile.0 * cell.0) as usize, map.height().div_ceil(tile.1 * cell.1) as usize);
        Cheap { map, ground, glow, cell, tile, grid, before: vec![], fresh: true }
    }

    /// The items from back to front. Gives back the tiles that look different now, or may.
    pub fn draw(&mut self, items: &[Item]) -> Vec<Part> {
        let mark = |k: &Kept, dirty: &mut [bool]| k.tiles.iter().for_each(|t| dirty[*t] = true);
        let mut dirty = vec![self.fresh; self.grid.0 * self.grid.1];
        self.fresh = false;
        let mut old: std::collections::VecDeque<Kept> = std::mem::take(&mut self.before).into();
        let mut now = Vec::with_capacity(items.len());
        for (i, item) in items.iter().enumerate() {
            // What is not in both lists in the same order is marked. A longer way to match them would mark a little less, never more rightly.
            match old.iter().position(|k| k.item == *item) {
                // It is further on. Either those before it are gone, or it came forward and they are still to come.
                Some(n) if n == 0 || !items[i + 1..].iter().any(|i| *i == old[0].item) => {
                    old.drain(..n).for_each(|k| mark(&k, &mut dirty));
                    now.extend(old.pop_front());
                }
                _ => {
                    let k = self.keep(item);
                    mark(&k, &mut dirty);
                    now.push(k);
                }
            }
        }
        old.iter().for_each(|k| mark(k, &mut dirty));
        self.before = now;
        let parts = (0..dirty.len()).filter(|n| dirty[*n]).collect::<Vec<_>>();
        if parts.is_empty() {
            return vec![];
        }
        let (glows, sharp): (Vec<&mut Kept>, Vec<&mut Kept>) = self.before.iter_mut().filter(|k| k.tiles.iter().any(|t| dirty[*t])).partition(|k| matches!(k.item.how, How::Glow(_)));
        let most = (self.map.width() as usize, self.map.height() as usize);
        let size = ((self.tile.0 * self.cell.0) as usize, (self.tile.1 * self.cell.1) as usize);
        let pixels = |x: usize, y: usize| ((x * size.0).min(most.0), (y * size.1).min(most.1));
        self.glow.fill(Color::TRANSPARENT);
        glows.iter().for_each(|k| k.put(&mut self.glow, Transform::from_scale(1.0 / S as f32, 1.0 / S as f32)));
        // Neighbours are lit in one go, since light needs a margin round each piece.
        for y in 0..self.grid.1 {
            for x in 0..self.grid.0 {
                let wide = (x..self.grid.0).take_while(|x| dirty[y * self.grid.0 + x]).count();
                if wide == 0 {
                    continue;
                }
                let row = |y: usize| y * self.grid.0 + x..y * self.grid.0 + x + wide;
                let high = (y..self.grid.1).take_while(|y| dirty[row(*y)].iter().all(|d| *d)).count();
                (y..y + high).for_each(|y| dirty[row(y)].fill(false));
                let (from, to) = (pixels(x, y), pixels(x + wide, y + high));
                light(&mut self.map, &self.glow, &self.ground, from, to);
            }
        }
        sharp.into_iter().for_each(|k| k.draw(&mut self.map));
        parts.into_iter().map(|n| self.part(n)).collect()
    }

    /// From tiles to pixels, cut off at the end of the picture.
    fn pixels(&self, x: usize, y: usize) -> (usize, usize) {
        ((x * (self.tile.0 * self.cell.0) as usize).min(self.map.width() as usize), (y * (self.tile.1 * self.cell.1) as usize).min(self.map.height() as usize))
    }

    fn keep(&self, item: &Item) -> Kept {
        let (line, scale, reach) = match &item.how {
            How::Fill => (None, 1.0, 2.0),
            How::Line(s) => (Some(s), 1.0, 2.0),
            How::Glow(s) => (Some(s), 1.0 / S as f32, (REACH * S) as f32),
        };
        // The same two steps that stroke_path takes. It draws lines thinner than a pixel in another way, so those are left to it.
        let outline = line.filter(|s| s.width * scale > 1.0).and_then(|s| match &s.dash {
            Some(d) => item.path.dash(d, scale)?.stroke(s, scale),
            None => item.path.stroke(s, scale),
        });
        let path = outline.as_ref().unwrap_or(&item.path);
        let mut dirty = vec![false; self.grid.0 * self.grid.1];
        let mut reaches = |points: &[Point], by: f32| {
            let edge = |f: fn(f32, f32) -> f32, of: fn(&Point) -> f32| points.iter().map(of).reduce(f).unwrap();
            let tiles = |from: f32, to: f32, size: u32, most: usize| ((from - by).max(0.0) / size as f32) as usize..most.min(((to + by) / size as f32 + 1.0).max(0.0) as usize);
            for y in tiles(edge(f32::min, |p| p.y), edge(f32::max, |p| p.y), self.tile.1 * self.cell.1, self.grid.1) {
                let across = tiles(edge(f32::min, |p| p.x), edge(f32::max, |p| p.x), self.tile.0 * self.cell.0, self.grid.0);
                across.for_each(|x| dirty[y * self.grid.0 + x] = true);
            }
        };
        match line {
            // Step by step, so that a long curve does not count as the whole field it crosses.
            Some(s) => steps(path, |p| reaches(p, reach + s.width)),
            None => reaches(path.points(), reach),
        }
        Kept { item: item.clone(), outline, tiles: (0..dirty.len()).filter(|n| dirty[*n]).collect(), pixels: None, drawn: false }
    }

    fn part(&self, n: usize) -> Part {
        let (tx, ty) = (n % self.grid.0, n / self.grid.0);
        let ((x0, y0), (x1, y1)) = (self.pixels(tx, ty), self.pixels(tx + 1, ty + 1));
        let mut rgba = Vec::with_capacity((x1 - x0) * (y1 - y0) * 4);
        (y0..y1).for_each(|y| rgba.extend_from_slice(&self.map.data()[(y * self.map.width() as usize + x0) * 4..][..(x1 - x0) * 4]));
        let cells = |n: usize, size: u32| (n as u32).div_ceil(size);
        Part { n: n as u32, x: tx as u32 * self.tile.0, y: ty as u32 * self.tile.1, cols: cells(x1 - x0, self.cell.0), rows: cells(y1 - y0, self.cell.1), rgba }
    }
}

impl Kept {
    /// Something sharp, onto the picture.
    fn draw(&mut self, on: &mut Pixmap) {
        let b = self.outline.as_ref().unwrap_or(&self.item.path).bounds();
        let thin = matches!(self.item.how, How::Line(_)) && self.outline.is_none();
        let inside = b.left() > 1.0 && b.top() > 1.0 && b.right() + 2.0 < on.width() as f32 && b.bottom() + 2.0 < on.height() as f32;
        if self.drawn && self.pixels.is_none() && inside && !thin && b.width() * b.height() < LARGEST {
            let (x, y) = (b.left().floor() - 1.0, b.top().floor() - 1.0);
            let (w, h) = ((b.right() - x) as u32 + 2, (b.bottom() - y) as u32 + 2);
            let (mut own, mut cover, to) = (Pixmap::new(w, h).unwrap(), Mask::new(w, h).unwrap(), Transform::from_translate(-x, -y));
            own.fill_rect(Rect::from_xywh(x, y, w as f32, h as f32).unwrap(), &paint(self.item.hue, self.item.alpha, 0.0), to, None);
            cover.fill_path(self.outline.as_ref().unwrap_or(&self.item.path), FillRule::Winding, true, to);
            self.pixels = Some((own, cover, x as usize, y as usize));
        }
        self.drawn = true;
        let Some((own, cover, x, y)) = &self.pixels else { return self.put(on, Transform::identity()) };
        let (wide, full) = (own.width() as usize, on.width() as usize);
        // The two ways in which tiny-skia lays one colour over another, to the last bit: a full one, and one that shows what is below.
        let part = |n: u16| (n + 255) >> 8;
        for (r, (row, cover)) in own.data().chunks_exact(wide * 4).zip(cover.data().chunks_exact(wide)).enumerate() {
            let under = on.data_mut()[((y + r) * full + x) * 4..][..wide * 4].chunks_exact_mut(4);
            let all = under.zip(row.chunks_exact(4)).zip(cover).map(|((d, s), c)| (d, s, *c as u16));
            if self.item.alpha < 1.0 {
                all.for_each(|(d, s, k)| {
                    let left = 255 - part(s[3] as u16 * k);
                    (0..4).for_each(|c| d[c] = (part(s[c] as u16 * k) + part(d[c] as u16 * left)) as u8);
                });
            } else {
                all.for_each(|(d, s, k)| (0..4).for_each(|c| d[c] = part(s[c] as u16 * k + d[c] as u16 * (255 - k)) as u8));
            }
        }
    }

    fn put(&self, on: &mut Pixmap, to: Transform) {
        let p = paint(self.item.hue, self.item.alpha, 0.0);
        match (&self.item.how, &self.outline) {
            (How::Line(s) | How::Glow(s), None) => on.stroke_path(&self.item.path, &p, s, to, None),
            (_, o) => on.fill_path(o.as_ref().unwrap_or(&self.item.path), &p, FillRule::Winding, to, None),
        }
    }
}

/// Puts the ground and the light on it into one piece of the picture.
fn light(map: &mut Pixmap, glow: &Pixmap, ground: &[u16], (x0, y0): (usize, usize), (x1, y1): (usize, usize)) {
    let full = map.width() as usize;
    let from = |n: usize| (n / S).saturating_sub(REACH);
    let to = |n: usize, most: u32| (n.div_ceil(S) + REACH).min(most as usize);
    let (lx, ly) = (from(x0), from(y0));
    let part = (lx, ly, to(x1, glow.width()) - lx, to(y1, glow.height()) - ly);
    lay(&mut map.data_mut()[(y0 * full + x0) * 4..][..((y1 - y0 - 1) * full + x1 - x0) * 4], (x0, y0, x1 - x0), ground, full, &spread(glow, part), part);
}

/// The points of each step of a path.
fn steps(path: &Path, mut each: impl FnMut(&[Point])) {
    let (mut at, mut start) = (Point::zero(), Point::zero());
    for s in path.segments() {
        match s {
            PathSegment::MoveTo(p) => start = p,
            PathSegment::LineTo(p) => each(&[at, p]),
            PathSegment::QuadTo(a, p) => each(&[at, a, p]),
            PathSegment::CubicTo(a, b, p) => each(&[at, a, b, p]),
            PathSegment::Close => each(&[at, start]),
        }
        at = match s {
            PathSegment::MoveTo(p) | PathSegment::LineTo(p) | PathSegment::QuadTo(_, p) | PathSegment::CubicTo(_, _, p) => p,
            PathSegment::Close => start,
        };
    }
}

/// Lays a part into the whole picture, for a way to send that knows only that.
pub fn put(all: &mut [u8], w: u32, cell: (u32, u32), p: &Part) {
    let wide = (p.cols * cell.0 * 4) as usize;
    for (r, row) in p.rgba.chunks_exact(wide).enumerate() {
        all[((p.y * cell.1) as usize + r) * w as usize * 4 + (p.x * cell.0 * 4) as usize..][..wide].copy_from_slice(row);
    }
}
