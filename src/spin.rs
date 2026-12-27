//! What spins while all else stands still, for next to nothing. Each whole picture is dear for the terminal. So the first round is drawn whole, and the cells
//! under what spins are kept from each step. They go to the terminal once, as one small picture, and from then on a step only names other cells of it.
use crate::pane::{Pane, cell};
use skia_safe::Rect;
use std::fmt::Write;

/// How many steps a round has. One takes a tenth of a second.
pub const STEPS: u32 = 12;
/// How many cells stand beside each other in the small picture.
const ACROSS: usize = 200;
/// The number of the small picture for the terminal.
const ID: u32 = 2;

pub struct Round {
    cells: Vec<(u32, u32)>,
    /// A cell in pixels.
    cell: (usize, usize),
    kept: Vec<u8>,
    /// Which steps are kept, one bit each.
    have: u32,
    sent: bool,
}

impl Round {
    /// None where it cannot go by cells: a cell is no whole number of pixels, or the marks for rows and columns do not reach.
    pub fn new(boxes: &[Rect], (w, h): (u32, u32), (cols, rows): (u32, u32)) -> Option<Round> {
        if w % cols != 0 || h % rows != 0 || cols > 297 || rows > 297 { return None }
        let (cw, ch) = (w / cols, h / rows);
        let mut cells = vec![];
        for b in boxes {
            let to = |v: f32, by: u32, most: u32| ((v / by as f32).floor().max(0.0) as u32).min(most);
            for y in to(b.top, ch, rows)..to(b.bottom + ch as f32, ch, rows) { for x in to(b.left, cw, cols)..to(b.right + cw as f32, cw, cols) { cells.push((y, x)) } }
        }
        cells.sort_unstable();
        cells.dedup();
        let cell = (cw as usize, ch as usize);
        let mut r = Round { cells, cell, kept: vec![], have: 0, sent: false };
        if r.cells.is_empty() || r.high() > 297 { return None }
        r.kept = vec![0; r.long()];
        Some(r)
    }
    fn across(&self) -> usize { self.cells.len().min(ACROSS) }
    fn high(&self) -> usize { self.cells.len().div_ceil(ACROSS) * STEPS as usize }
    fn long(&self) -> usize { self.across() * self.cell.0 * self.high() * self.cell.1 * 4 }
    /// Where a cell stands in the small picture at a step.
    fn at(&self, i: usize, step: u32) -> (usize, usize) { ((step % STEPS) as usize * self.cells.len().div_ceil(ACROSS) + i / ACROSS, i % ACROSS) }

    pub fn keep(&mut self, step: u32, picture: &[u8], w: u32) {
        let ((cw, ch), from, to) = (self.cell, w as usize * 4, self.across() * self.cell.0 * 4);
        for (i, (y, x)) in self.cells.iter().enumerate() {
            let (row, col) = self.at(i, step);
            for l in 0..ch {
                let (a, b) = ((*y as usize * ch + l) * from + *x as usize * cw * 4, (row * ch + l) * to + col * cw * 4);
                self.kept[b..b + cw * 4].copy_from_slice(&picture[a..a + cw * 4]);
            }
        }
        self.have |= 1 << (step % STEPS);
    }
    pub fn whole(&self) -> bool { self.have == (1 << STEPS) - 1 }

    /// The small picture, once the round is whole and the terminal has read the one before.
    pub fn send(&mut self, p: &mut Pane) -> Option<String> {
        if self.sent || !self.whole() || !p.free(ID) { return None }
        let (across, high) = (self.across(), self.high());
        p.room(ID, self.kept.len()).copy_from_slice(&self.kept);
        (self.sent, self.kept) = (true, vec![]);
        Some(p.place(ID, (across * self.cell.0) as u32, (high * self.cell.1) as u32, across as u32, high as u32))
    }
    /// The letters of a step. None until the terminal has read the small picture: a busy one is shown the letters first, and with them a piece of the round before.
    pub fn letters(&mut self, step: u32, p: &mut Pane) -> Option<String> {
        if !self.sent { return self.send(p) }
        if !p.taken(ID) { return None }
        let mut out = String::new();
        self.name(&mut out, ID, |i| { let (row, col) = self.at(i, step); (row as u32, col as u32) });
        Some(out)
    }
    /// The large picture is seen in these cells again.
    pub fn back(&self) -> String {
        let mut out = String::new();
        if self.sent { self.name(&mut out, 1, |i| self.cells[i]) }
        out
    }
    fn name(&self, out: &mut String, id: u32, of: impl Fn(usize) -> (u32, u32)) {
        let mut last = (u32::MAX, 0);
        let _ = write!(out, "\x1b[38;2;0;0;{id}m");
        for (i, (y, x)) in self.cells.iter().enumerate() {
            if last != (*y, *x) { let _ = write!(out, "\x1b[{};{}H", y + 1, x + 1); }
            let (row, col) = of(i);
            cell(out, row, col);
            last = (*y, x + 1);
        }
        *out += "\x1b[0m";
    }
}
