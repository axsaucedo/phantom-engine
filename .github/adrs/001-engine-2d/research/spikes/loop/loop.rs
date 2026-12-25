// loop.c in Rust.
use std::{fs, os::fd::AsRawFd, time::Instant};
const W: usize = 2352;
const H: usize = 1518;

fn frame(p: &mut [u8], i: usize) {
    const C: [[f32; 3]; 3] = [[0.0, 176.0, 255.0], [255.0, 94.0, 135.0], [168.0, 112.0, 255.0]];
    for (y, row) in p.chunks_exact_mut(W * 4).enumerate() {
        for (x, q) in row.chunks_exact_mut(4).enumerate() {
            let v = (x + y + 8 * i) as f32 / 900.0;
            let v = (2.0 * (v - v as i32 as f32) - 1.0).abs();
            q.copy_from_slice(&[(13.0 + 77.0 * v) as u8, (7.0 + 33.0 * v) as u8, (24.0 + 136.0 * v) as u8, 255]);
        }
    }
    for j in 0..1000 {
        let x = (j * 37 % W) as f32 + 40.0 * (i as f32 / 20.0 + j as f32).sin();
        let y = (j * 91 % H) as f32 + 40.0 * (i as f32 / 25.0 + j as f32).cos();
        for v in (y - 7.0).max(0.0) as usize..(y + 8.0).min(H as f32).ceil() as usize {
            for u in (x - 7.0).max(0.0) as usize..(x + 8.0).min(W as f32).ceil() as usize {
                let k = (6.5 - ((u as f32 - x).powi(2) + (v as f32 - y).powi(2)).sqrt()).clamp(0.0, 1.0) * 0.8;
                for (q, c) in p[(v * W + u) * 4..][..3].iter_mut().zip(C[j % 3]) {
                    *q = (*q as f32 + (c - *q as f32) * k) as u8;
                }
            }
        }
    }
}

unsafe extern "C" {
    fn mmap(a: *mut u8, n: usize, prot: i32, flags: i32, fd: i32, at: i64) -> *mut u8;
    fn clock() -> u64;
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n: usize = a[1].parse().unwrap();
    let f = fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&a[2]).unwrap();
    f.set_len((W * H * 4) as u64).unwrap();
    let p = unsafe { std::slice::from_raw_parts_mut(mmap(std::ptr::null_mut(), W * H * 4, 3, 1, f.as_raw_fd(), 0), W * H * 4) };
    if n == 0 {
        return frame(p, 0);
    }
    let c = unsafe { clock() };
    let mut ms: Vec<f64> = (0..n).map(|i| { let t = Instant::now(); frame(p, i); t.elapsed().as_secs_f64() * 1e3 }).collect();
    let c = unsafe { clock() } - c;
    ms.sort_by(f64::total_cmp);
    println!("{{\"ms\":{:.2},\"p95\":{:.2},\"cpu\":{:.2}}}", ms[n / 2], ms[n * 95 / 100], c as f64 / 1e3 / n as f64);
}
