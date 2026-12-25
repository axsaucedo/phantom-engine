//! What an effect costs, by each of three routes: 1 the processor, 2 a last pass on the graphics card, 3 all on the card.
//! "effects probe" tests the way to the card: whether it writes straight into the file that ph reads, and what of GLSL comes through.
#[path = "../shared/gpu.rs"]
mod gpu;
use gpu::*;
use std::time::Instant;

/// Does the card write into the file itself? And what does that save?
fn probe() {
    let (w, h) = (2352u32, 1518u32);
    let long = (w * h * 4) as usize;
    let begun = Instant::now();
    let mut g = Gpu::new(w, h).unwrap();
    println!("the card is ready after {:.1} ms", begun.elapsed().as_secs_f32() * 1e3);
    let code = "void mainImage(out vec4 o, in vec2 p) {\n o = vec4(texture(iChannel0, p / iResolution.xy).rgb * k, 1.0); if (p.y < 1.0) o = vec4(1,0,0,1);\n}";
    let values = [("k".to_string(), 1.0)];
    let begun = Instant::now();
    g.check(code, &["k".to_string()]).unwrap();
    println!("one effect compiles in {:.1} ms", begun.elapsed().as_secs_f32() * 1e3);
    let picture: Vec<u8> = (0..long).map(|i| if i % 4 == 3 { 255 } else { (i as u32).wrapping_mul(2654435761).rotate_left(9) as u8 }).collect();
    let mut want = picture.clone();
    want[long - w as usize * 4..].chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[255, 0, 0, 255]));
    let pass = || Pass { code, rect: (0.0, 0.0, w as f32, h as f32), time: 0.0, mouse: (0.0, 0.0), values: &values };
    // A file as the pane makes it, mapped by hand here since there is no terminal.
    let path = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../tmp/probe.rgba"));
    let map = |path: &std::path::Path| {
        use std::os::fd::AsRawFd;
        let f = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(path).unwrap();
        f.set_len(long as u64).unwrap();
        // SAFETY: a new map of a new file of this length, used only below and never given back.
        unsafe {
            let at = libc::mmap(std::ptr::null_mut(), long, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, f.as_raw_fd(), 0);
            assert!(at != libc::MAP_FAILED);
            std::slice::from_raw_parts_mut(at.cast::<u8>(), long)
        }
    };
    let file = map(&path);
    let mut plain = vec![0u8; long + 64];
    let odd = (64 - plain.as_ptr() as usize % 64) % 64 + 1; // surely not at a page
    for turn in 0..4 {
        for (name, direct) in [("straight into the file", true), ("copied back and into the file", false)] {
            file.fill(0);
            let begun = Instant::now();
            if direct {
                g.run(&picture, &[pass()], file).unwrap();
            } else {
                g.run(&picture, &[pass()], &mut plain[odd.min(63)..][..long]).unwrap();
                file.copy_from_slice(&plain[odd.min(63)..][..long]);
            }
            let took = begun.elapsed().as_secs_f32() * 1e3;
            // Read the way another program does, not through our map.
            let right = std::fs::read(&path).unwrap() == want;
            println!("turn {turn}: {name}: {took:.2} ms, ready {:.2} card {:.2} waited {:.2} back {:.2}; the file is {}", g.ms[0], g.ms[1], g.ms[2], g.ms[3], if right { "right" } else { "WRONG" });
        }
    }
    let _ = std::fs::remove_file(path);
}

fn main() {
    probe();
}
