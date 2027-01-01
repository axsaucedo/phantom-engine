//! Draws the scenes with a backend, keeps 1 picture of each and measures how long a frame takes, with its pixels back in our memory.
use crate::{A, B, C, Draw, a, b, c};
use std::time::Instant;

pub trait Back {
    /// Which device draws, as it names itself.
    fn device(&self) -> String;
    /// A new empty picture of this size.
    fn size(&mut self, size: (u32, u32));
    fn draw(&mut self) -> &mut dyn Draw;
    /// The finished picture as the terminal takes it: red, green, blue, alpha, not multiplied.
    fn pixels(&mut self, into: &mut Vec<u8>);
}

/// Seconds of processor used so far by all threads, and the most memory so far in MB.
fn used() -> (f64, f64) {
    // SAFETY: the call fills the struct that it is given.
    let u = unsafe { let mut u = std::mem::zeroed(); libc::getrusage(libc::RUSAGE_SELF, &mut u); u };
    let s = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 / 1e6;
    (s(u.ru_utime) + s(u.ru_stime), u.ru_maxrss as f64 / if cfg!(target_os = "macos") { 1048576.0 } else { 1024.0 })
}

fn keep(path: &str, (w, h): (u32, u32), pixels: &[u8]) {
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).expect(path)), w, h);
    e.set_color(png::ColorType::Rgba);
    e.write_header().unwrap().write_image_data(pixels).unwrap();
}

/// `make` is measured too, since a graphics card has to be opened before the first picture.
pub fn run(name: &str, out: &str, frames: usize, make: impl FnOnce() -> Box<dyn Back>) {
    let begin = Instant::now();
    let mut back = make();
    let opened = begin.elapsed().as_secs_f64() * 1e3;
    let mut pixels = vec![];
    for (scene, size) in [("a", A), ("b", B), ("c", C)] {
        back.size(size);
        let mut frame = |i: usize, pixels: &mut Vec<u8>| {
            let d = back.draw();
            match scene { "a" => { a(d, (i % 10) as f32 * 40.0); } "b" => b(d), _ => c(d, 4.0 + i as f32 / 60.0) }
            back.pixels(pixels);
        };
        let first = Instant::now();
        let first = { frame(0, &mut pixels); first.elapsed().as_secs_f64() * 1e3 };
        keep(&format!("{out}/{name}-{scene}.png"), size, &pixels);
        let (cpu, mut times) = (used().0, vec![]);
        for i in 1..=frames {
            let t = Instant::now();
            frame(i, &mut pixels);
            times.push(t.elapsed().as_secs_f64() * 1e3);
        }
        let cpu = (used().0 - cpu) * 1e3 / frames.max(1) as f64;
        times.sort_by(f64::total_cmp);
        let (middle, worst) = (times.get(frames / 2).copied().unwrap_or(0.0), times.last().copied().unwrap_or(0.0));
        println!(r#"{{"backend":"{name}","device":"{}","scene":"{scene}","open_ms":{opened:.1},"first_ms":{first:.1},"frames":{frames},"middle_ms":{middle:.2},"worst_ms":{worst:.2},"cpu_ms":{cpu:.2},"peak_mb":{:.0}}}"#, back.device(), used().1);
    }
}
