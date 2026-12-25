//! What a person does with a canvas: pan, zoom at the pointer, press, drag, drop. Everything that moves settles in 200 ms.
#![allow(dead_code)]
use crate::ink::{MOVE, ease};
use crate::pane::Event;
use std::time::Instant;

/// A number that goes to where it is sent, fast at first and then settling. Sent somewhere else on its way, it goes on from where it is.
#[derive(Clone, Copy)]
pub struct Glide {
    from: f32,
    to: f32,
    since: Option<Instant>,
}

impl Glide {
    pub fn new(v: f32) -> Glide {
        Glide { from: v, to: v, since: None }
    }
    pub fn set(&mut self, v: f32) {
        *self = Glide::new(v);
    }
    pub fn to(&mut self, v: f32, now: Instant) {
        if v != self.to {
            *self = Glide { from: self.at(now), to: v, since: Some(now) };
        }
    }
    pub fn at(&self, now: Instant) -> f32 {
        let t = self.since.map_or(1.0, |s| now.saturating_duration_since(s).as_secs_f32() / MOVE);
        self.from + (self.to - self.from) * ease(t)
    }
    pub fn end(&self) -> f32 {
        self.to
    }
    pub fn moves(&self, now: Instant) -> bool {
        self.since.is_some_and(|s| now.saturating_duration_since(s).as_secs_f32() < MOVE)
    }
}

pub struct Camera {
    off: [Glide; 2],
    /// The logarithm, so that zooming in and out feel the same.
    zoom: Glide,
    /// While it zooms: a point of the window and the point of the world that stays under it.
    pin: Option<((f32, f32), (f32, f32))>,
}

impl Camera {
    pub fn new() -> Camera {
        Camera { off: [Glide::new(0.0); 2], zoom: Glide::new(0.0), pin: None }
    }
    pub fn zoom(&self, now: Instant) -> f32 {
        self.zoom.at(now).exp()
    }
    pub fn off(&self, now: Instant) -> (f32, f32) {
        match self.pin {
            Some((p, w)) => (p.0 - w.0 * self.zoom(now), p.1 - w.1 * self.zoom(now)),
            None => (self.off[0].at(now), self.off[1].at(now)),
        }
    }
    pub fn screen(&self, x: f32, y: f32, now: Instant) -> (f32, f32) {
        let ((ox, oy), z) = (self.off(now), self.zoom(now));
        (x * z + ox, y * z + oy)
    }
    pub fn world(&self, x: f32, y: f32, now: Instant) -> (f32, f32) {
        let ((ox, oy), z) = (self.off(now), self.zoom(now));
        ((x - ox) / z, (y - oy) / z)
    }
    pub fn moves(&self, now: Instant) -> bool {
        self.zoom.moves(now) || self.off.iter().any(|o| o.moves(now))
    }
    /// Everything stays where it is now. Whoever takes hold of the ground, or moves it, has it at once, also in the middle of a zoom.
    fn stop(&mut self, now: Instant) {
        let off = self.off(now);
        self.zoom.set(self.zoom.at(now));
        self.place(off);
    }
    fn place(&mut self, off: (f32, f32)) {
        self.pin = None;
        (self.off[0], self.off[1]) = (Glide::new(off.0), Glide::new(off.1));
    }
    pub fn zoom_at(&mut self, p: (f32, f32), times: f32, now: Instant) {
        let w = self.world(p.0, p.1, now);
        let to = (self.zoom.end() + times.ln()).clamp(0.2f32.ln(), 4f32.ln());
        self.pin = Some((p, w));
        self.zoom.to(to, now);
    }
    /// Shows this part of the world in this part of the window.
    pub fn fit(&mut self, (x0, y0, x1, y1): (f32, f32, f32, f32), size: (f32, f32), most: f32, now: Instant) {
        let z = (size.0 / (x1 - x0)).min(size.1 / (y1 - y0)).clamp(0.2, most);
        let off = self.off(now);
        self.place(off);
        self.zoom.to(z.ln(), now);
        self.off[0].to(size.0 / 2.0 - (x0 + x1) / 2.0 * z, now);
        self.off[1].to(size.1 / 2.0 - (y0 + y1) / 2.0 * z, now);
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Did {
    Nothing,
    /// Something was taken hold of. It moves only after a few pixels, so that a click does not shift it.
    Grab(usize),
    Drag(usize, f32, f32),
    /// Let go, with how far it still glides.
    Drop(usize, f32, f32),
    Cancel(usize),
    Click(Option<usize>),
}

/// What the button holds: a thing, with where it was and where it was gripped, or the ground.
struct Held {
    what: Option<usize>,
    from: (f32, f32),
    grip: (f32, f32),
    off: (f32, f32),
    moved: bool,
    /// The last places with their times, for the speed at the end.
    trail: Vec<(f32, f32, Instant)>,
}

pub struct Canvas {
    pub camera: Camera,
    pub mouse: (f32, f32),
    pub wheel_pans: bool,
    /// Where the thing that was held last had been, to put it back.
    pub was: Option<(f32, f32)>,
    held: Option<Held>,
}

impl Canvas {
    pub fn new() -> Canvas {
        Canvas { camera: Camera::new(), mouse: (-1.0, -1.0), wheel_pans: false, was: None, held: None }
    }

    pub fn holds(&self) -> Option<usize> {
        self.held.as_ref().and_then(|h| h.what)
    }

    /// What is held has another number now, or is gone.
    pub fn renumber(&mut self, what: Option<usize>) {
        match (&mut self.held, what) {
            (Some(h), Some(_)) => h.what = what,
            _ => self.held = None,
        }
    }

    /// hit says what is at a point of the world, place where a thing is.
    pub fn event(&mut self, e: &Event, now: Instant, hit: impl Fn(f32, f32) -> Option<usize>, place: impl Fn(usize) -> (f32, f32)) -> Did {
        match *e {
            Event::Press(0, x, y) => {
                self.mouse = (x, y);
                let grip = self.camera.world(x, y, now);
                let what = hit(grip.0, grip.1);
                self.camera.stop(now);
                let off = self.camera.off(now);
                self.was = what.map(&place);
                self.held = Some(Held { what, from: what.map_or((0.0, 0.0), &place), grip, off, moved: false, trail: vec![(x, y, now)] });
                what.map_or(Did::Nothing, Did::Grab)
            }
            Event::Move(b, x, y) => {
                self.mouse = (x, y);
                let Some(h) = self.held.as_mut().filter(|_| b == 0) else { return Did::Nothing };
                let start = h.trail[0];
                h.moved |= (x - start.0).hypot(y - start.1) > 6.0;
                if !h.moved {
                    return Did::Nothing;
                }
                h.trail.push((x, y, now));
                if h.trail.len() > 9 {
                    h.trail.remove(1);
                }
                match h.what {
                    Some(i) => {
                        let (from, grip) = (h.from, h.grip);
                        let w = self.camera.world(x, y, now);
                        Did::Drag(i, from.0 + w.0 - grip.0, from.1 + w.1 - grip.1)
                    }
                    None => {
                        let to = (h.off.0 + x - start.0, h.off.1 + y - start.1);
                        self.camera.place(to);
                        Did::Nothing
                    }
                }
            }
            Event::Release(0, x, y) => {
                self.mouse = (x, y);
                let Some(h) = self.held.take() else { return Did::Nothing };
                if !h.moved {
                    return Did::Click(h.what);
                }
                // The curve starts at three times its mean speed, so a third of the way that this speed makes in the time goes on without a jolt.
                let (a, b) = (h.trail[1.max(h.trail.len().saturating_sub(5)).min(h.trail.len() - 1)], (x, y, now));
                let long = now.saturating_duration_since(a.2).as_secs_f32().max(0.016);
                let go = |d: f32| if long > 0.1 { 0.0 } else { (d / long * MOVE / 3.0).clamp(-240.0, 240.0) };
                let glide = (go(b.0 - a.0), go(b.1 - a.1));
                match h.what {
                    Some(i) => Did::Drop(i, glide.0 / self.camera.zoom(now), glide.1 / self.camera.zoom(now)),
                    None => {
                        let off = self.camera.off(now);
                        self.camera.off[0].to(off.0 + glide.0, now);
                        self.camera.off[1].to(off.1 + glide.1, now);
                        Did::Nothing
                    }
                }
            }
            Event::Wheel(dx, dy, x, y, ctrl) => {
                self.mouse = (x, y);
                // The hand has the ground already.
                if self.held.as_ref().is_some_and(|h| h.what.is_none()) {
                    return Did::Nothing;
                }
                if self.wheel_pans && !ctrl {
                    self.camera.stop(now);
                    let off = self.camera.off(now);
                    self.camera.place((off.0 - dx * 40.0, off.1 + dy * 40.0));
                } else if dy != 0.0 {
                    self.camera.zoom_at((x, y), 1.1f32.powf(dy), now);
                }
                Did::Nothing
            }
            Event::Key('\x1b') => {
                let Some(h) = self.held.take() else { return Did::Nothing };
                h.what.filter(|_| h.moved).map_or(Did::Nothing, Did::Cancel)
            }
            _ => Did::Nothing,
        }
    }
}
