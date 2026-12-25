//! The effects on the processor, in rows that can be shared among cores. What is smooth is worked out small and stretched.
use crate::ink::blur;

type Px = [f32; 4];

/// Gives each core a band of rows, with the number of its first.
fn bands(out: &mut [u8], w: usize, cores: usize, f: impl Fn(usize, &mut [u8]) + Sync) {
    let high = (out.len() / 4 / w).div_ceil(cores);
    if cores == 1 {
        return f(0, out);
    }
    std::thread::scope(|s| {
        for (i, band) in out.chunks_mut(high * w * 4).enumerate() {
            let f = &f;
            s.spawn(move || f(i * high, band));
        }
    });
}

/// The picture k times smaller, each pixel the mean of four in its square, less what is darker than dim.
fn small(from: &[u8], w: usize, h: usize, k: usize, dim: i32) -> (Vec<Px>, usize) {
    let (sw, q) = (w.div_ceil(k) + 1, k / 4);
    let mut v = Vec::with_capacity(sw * (h.div_ceil(k) + 1));
    for y in 0..h.div_ceil(k) + 1 {
        let row = |o: usize| &from[(y * k + o).min(h - 1) * w * 4..][..w * 4];
        let (a, b) = (row(q), row(k - 1 - q));
        for x in 0..sw {
            let (l, r) = ((x * k + q).min(w - 1) * 4, (x * k + k - 1 - q).min(w - 1) * 4);
            v.push(std::array::from_fn(|c| if c == 3 { 0.0 } else { ((a[l + c] as i32 + a[r + c] as i32 + b[l + c] as i32 + b[r + c] as i32) / 4 - dim).max(0) as f32 }));
        }
    }
    (v, sw)
}

/// Stretches a small picture over the large one, and lets `mix` say what becomes of each number and the light on it, in 256ths.
fn stretch(from: &[u8], out: &mut [u8], w: usize, cores: usize, (light, sw): &(Vec<Px>, usize), k: usize, mix: impl Fn(u8, u16) -> u8 + Sync) {
    let (sw, sh) = (*sw, light.len() / sw);
    bands(out, w, cores, |y0, out| {
        let row = |a: usize| -> Vec<f32> {
            let row = &light[a.min(sh - 1) * sw..][..sw];
            (0..w)
                .flat_map(|x| {
                    let s = ((x as f32 + 0.5) / k as f32 - 0.5).max(0.0);
                    let (l, r, t) = (row[s as usize], row[s as usize + 1], s.fract());
                    std::array::from_fn::<f32, 4, _>(|c| (l[c] + (r[c] - l[c]) * t) * 256.0)
                })
                .collect()
        };
        let (mut at, mut up, mut down) = (usize::MAX, vec![], vec![]);
        for (y, out) in out.chunks_exact_mut(w * 4).enumerate() {
            let y = y0 + y;
            let s = ((y as f32 + 0.5) / k as f32 - 0.5).max(0.0);
            let (a, t) = (s as usize, s.fract());
            if a != at {
                up = if a == at.wrapping_add(1) { down } else { row(a) };
                (down, at) = (row(a + 1), a);
            }
            for (((o, f), u), d) in out.iter_mut().zip(&from[y * w * 4..][..w * 4]).zip(&up).zip(&down) {
                *o = mix(*f, (u + (d - u) * t) as u16);
            }
            out.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
        }
    });
}

fn add(f: u8, l: u16) -> u8 {
    f.saturating_add((l >> 8) as u8)
}

pub fn neon(at: f32) -> [f32; 3] {
    const C: [[f32; 3]; 4] = [[0.0, 176.0, 255.0], [255.0, 94.0, 135.0], [168.0, 112.0, 255.0], [0.0, 176.0, 255.0]];
    let t = at.rem_euclid(1.0) * 3.0;
    let i = (t as usize).min(2);
    std::array::from_fn(|c| C[i][c] + (C[i + 1][c] - C[i][c]) * (t - i as f32))
}

pub fn run(what: char, from: &[u8], out: &mut [u8], w: usize, t: f32, (mx, my): (f32, f32), cores: usize) {
    let h = from.len() / 4 / w;
    match what {
        'g' => {
            let mut s = small(from, w, h, 8, 35);
            blur(&mut s.0, s.1, 2);
            let near = s.0.clone();
            blur(&mut s.0, s.1, 7);
            s.0.iter_mut().zip(near).for_each(|(a, b)| *a = std::array::from_fn(|c| (a[c] * 3.0 + b[c] * 1.0).min(255.0)));
            stretch(from, out, w, cores, &s, 8, |f, l| add(f, l));
        }
        'b' => {
            let mut s = small(from, w, h, 4, 0);
            blur(&mut s.0, s.1, 2);
            stretch(from, out, w, cores, &s, 4, |_, l| (l >> 8) as u8);
        }
        'p' => {
            let (sw, sh) = (w.div_ceil(8) + 1, h.div_ceil(8) + 1);
            let light = (0..sw * sh).map(|i| {
                let (x, y) = ((i % sw) as f32 * 8.0, h as f32 - (i / sw) as f32 * 8.0);
                let v = (x * 0.006 + t).sin() + (y * 0.008 - t * 0.7).sin() + ((x + y) * 0.005 + t * 0.5).sin() + ((x * x + y * y).sqrt() * 0.007 - t).sin();
                let c = neon(v * 0.2);
                let k = 0.12 + 0.05 * v;
                [c[0] * k.max(0.0), c[1] * k.max(0.0), c[2] * k.max(0.0), 0.0]
            });
            stretch(from, out, w, cores, &(light.collect(), sw), 8, |f, l| add(f, l));
        }
        'w' => bands(out, w, cores, |y0, out| {
            const R: f32 = 320.0;
            out.copy_from_slice(&from[y0 * w * 4..][..out.len()]);
            for (y, row) in out.chunks_exact_mut(w * 4).enumerate() {
                let dy = (y0 + y) as f32 + 0.5 - my;
                let half = (R * R - dy * dy).max(0.0).sqrt();
                for x in (mx - half).max(0.0) as usize..((mx + half).max(0.0) as usize).min(w) {
                    let dx = x as f32 + 0.5 - mx;
                    let r = (dx * dx + dy * dy).sqrt().max(1.0);
                    let k = 1.0 - (r / R).min(1.0);
                    let a = (r * 0.06 - t * 6.0).sin() * 14.0 * k * k;
                    let (sx, sy) = ((x as f32 + dx / r * a).clamp(0.0, w as f32 - 2.0), ((y0 + y) as f32 + dy / r * a).clamp(0.0, h as f32 - 2.0));
                    let (fx, fy) = ((sx.fract() * 256.0) as u32, (sy.fract() * 256.0) as u32);
                    let at = (sy as usize * w + sx as usize) * 4;
                    let light = (a.max(0.0) * 3.0) as u32;
                    for c in 0..3 {
                        let mix = |i: usize| from[i + c] as u32 * (256 - fx) + from[i + 4 + c] as u32 * fx;
                        row[x * 4 + c] = (((mix(at) * (256 - fy) + mix(at + w * 4) * fy) >> 16) + light).min(255) as u8;
                    }
                }
            }
        }),
        'l' => {
            // Four samples towards the pointer, three times, each time four times as far: 64 for the price of 12.
            let (mut s, sw) = small(from, w, h, 4, 60);
            let sh = s.len() / sw;
            blur(&mut s, sw, 1);
            for far in [1.0 / 128.0, 1.0 / 32.0, 1.0 / 8.0] {
                s = (0..sw * sh)
                    .map(|i| {
                        let (x, y) = ((i % sw) as f32, (i / sw) as f32);
                        let (dx, dy) = ((mx / 4.0 - x) * far, (my / 4.0 - y) * far);
                        let mut sum = s[i];
                        for n in 1..4 {
                            let n = n as f32;
                            let p = s[((y + dy * n).clamp(0.0, sh as f32 - 1.0) as usize) * sw + (x + dx * n).clamp(0.0, sw as f32 - 1.0) as usize];
                            sum = std::array::from_fn(|c| sum[c] + p[c]);
                        }
                        sum.map(|s| s * 0.25)
                    })
                    .collect();
            }
            s.iter_mut().for_each(|p| *p = p.map(|p| (p * 2.2).min(255.0)));
            stretch(from, out, w, cores, &(s, sw), 4, |f, l| add(f, l));
        }
        'c' => {
            let far = |x: usize, by: f32| (x as f32 + (x as f32 - w as f32 / 2.0) * by).clamp(0.0, w as f32 - 1.0) as usize * 4;
            let table: Vec<(u32, u32)> = (0..w).map(|x| (far(x, -0.006) as u32, far(x, 0.006) as u32 + 2)).collect();
            let seed = (t * 24.0) as u32;
            bands(out, w, cores, |y0, out| {
                for (y, row) in out.chunks_exact_mut(w * 4).enumerate() {
                    let from = &from[(y0 + y) * w * 4..][..w * 4];
                    let salt = ((y0 + y) as u32).wrapping_mul(19349663) ^ seed.wrapping_mul(83492791);
                    for (x, (o, (r, b))) in row.chunks_exact_mut(4).zip(&table).enumerate() {
                        let n = ((x as u32).wrapping_mul(73856093) ^ salt).wrapping_mul(0x9e37_79b1) >> 28;
                        let put = |v: u8| v.saturating_add(n as u8);
                        o.copy_from_slice(&[put(from[*r as usize]), put(from[x * 4 + 1]), put(from[*b as usize]), 255]);
                    }
                }
            });
        }
        'm' => bands(out, w, cores, |y0, out| {
            let balls = balls(w as f32, h as f32, t);
            for (y, row) in out.chunks_exact_mut(w * 4).enumerate() {
                let y = (y0 + y) as f32 + 0.5;
                for (x, o) in row.chunks_exact_mut(4).enumerate() {
                    o.copy_from_slice(&glass(from, w, h, &balls, x as f32 + 0.5, y));
                }
            }
        }),
        _ => out.copy_from_slice(from),
    }
}

/// Where eight balls of glass are, from the top left, and how large.
fn balls(w: f32, h: f32, t: f32) -> [[f32; 4]; 8] {
    std::array::from_fn(|i| {
        let i = i as f32;
        [w * (0.5 + 0.4 * (t * 0.3 + i * 2.1).sin()), h * (0.5 - 0.38 * (t * 0.37 + i * 1.3).sin()), 60.0 * (t * 0.5 + i).sin(), h * (0.08 + 0.05 * (i * 1.7).sin().abs())]
    })
}

/// A ray straight into the picture, that walks until it meets the balls, which melt into each other where they are near.
fn glass(from: &[u8], w: usize, h: usize, balls: &[[f32; 4]; 8], x: f32, y: f32) -> [u8; 4] {
    let far = |z: f32, x: f32, y: f32| {
        let mut d = 1e9f32;
        for b in balls {
            let e = ((x - b[0]).powi(2) + (y - b[1]).powi(2) + (z - b[2]).powi(2)).sqrt() - b[3];
            let k = (0.5 + 0.5 * (e - d) / 60.0).clamp(0.0, 1.0);
            d = e + (d - e) * k - 60.0 * k * (1.0 - k);
        }
        d
    };
    let own = (y as usize * w + x as usize) * 4;
    let mut z = 300.0;
    // Most rays pass far from all balls.
    if balls.iter().any(|b| (x - b[0]).powi(2) + (y - b[1]).powi(2) < (b[3] + 60.0).powi(2)) {
        for _ in 0..40 {
            let d = far(z, x, y);
            if d < 0.5 {
                let (a, b, c) = (far(z, x + 1.0, y) - d, far(z, x, y + 1.0) - d, far(z + 1.0, x, y) - d);
                let l = 1.0 / (a * a + b * b + c * c).sqrt().max(1e-4);
                let (nx, ny, nz) = (a * l, b * l, c * l);
                let at = ((y - ny * 50.0).clamp(0.0, h as f32 - 1.0) as usize * w + (x - nx * 50.0).clamp(0.0, w as f32 - 1.0) as usize) * 4;
                let (rim, hue) = ((1.0 - nz).max(0.0).powi(3), neon((x + y) / 900.0));
                let shine = (nx * -0.4 + ny * -0.6 + nz * 0.69).max(0.0).powi(60) * 200.0;
                let p = |c: usize| (from[at + c] as f32 * 0.9 + hue[c] * rim + shine).min(255.0) as u8;
                return [p(0), p(1), p(2), 255];
            }
            z -= d;
            if z < -300.0 {
                break;
            }
        }
    }
    [from[own], from[own + 1], from[own + 2], 255]
}

/// Little lights that drift, added to the picture. Each place comes from its number and the time, as in shapes.metal.
pub fn sparks(out: &mut [u8], w: usize, many: usize, t: f32, cores: usize) {
    let h = out.len() / 4 / w;
    let part = |i: u32, by: u32| {
        let i = i.wrapping_mul(by);
        let i = (i ^ i >> 15).wrapping_mul(0x2c1b_3c6d);
        ((i ^ i >> 12) >> 8) as f32 / 16777216.0
    };
    let dot: [[f32; 7]; 7] = std::array::from_fn(|y| std::array::from_fn(|x| (1.0 - ((x as f32 - 3.0).powi(2) + (y as f32 - 3.0).powi(2)) / 12.25).max(0.0).powi(2)));
    bands(out, w, cores, |y0, out| {
        let rows = (out.len() / 4 / w) as i32;
        for i in 1..=many as u32 {
            let (a, b, c) = (part(i, 2654435769), part(i, 3242174889), part(i, 2447445413));
            let y = ((b - t * 0.03 * (0.4 + c)).rem_euclid(1.0) * h as f32) as i32 - 3 - y0 as i32;
            if y < -6 || y >= rows {
                continue;
            }
            let x = ((a + t * 0.02 * (c - 0.5)).rem_euclid(1.0) * w as f32 + 30.0 * (t * 0.7 + b * 44.0).sin()) as i32 - 3;
            if x < 0 || x + 7 > w as i32 {
                continue;
            }
            let bright = 0.55 + 0.45 * (t * 2.0 + a * 60.0).sin();
            let hue = neon(if c < 0.33 { 0.0 } else if c < 0.66 { 0.3334 } else { 0.6667 });
            for (r, line) in dot.iter().enumerate() {
                let y = y + r as i32;
                if (0..rows).contains(&y) {
                    for (p, k) in out[(y as usize * w + x as usize) * 4..][..28].chunks_exact_mut(4).zip(line) {
                        (0..3).for_each(|c| p[c] = p[c].saturating_add((hue[c] * bright * k) as u8));
                    }
                }
            }
        }
    });
}
