// 5,000 dots, moved by Rust: once as a program that prints, once inside the engine as WebAssembly.
#[allow(dead_code)] mod e2d;
use e2d::*;
use std::io::{BufRead, Write};
fn main() {
    let out = std::io::stdout(); let mut n = 0;
    let mut show = |t: f64| { let mut s = stage().fps(60); for i in 0..5000 { let a = i as f64; s = s.add(circle().x(800.0 + (a * 0.7 + t).cos() * a / 7.0).y(500.0 + (a * 0.7 + t).sin() * a / 12.0).r(4).fill("#a870ff")); } let mut o = out.lock(); let _ = writeln!(o, "{}", s.text()); let _ = o.flush(); };
    show(0.0);
    for line in std::io::stdin().lock().lines() { if line.unwrap().contains("\"frame\"") { n += 1; show(n as f64 / 60.0); } }
}
