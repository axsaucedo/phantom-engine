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

/// Small texts in the language of Shadertoy. Each paints green if its own sum is right, so this tests the meaning and not only the compiling.
const TEXTS: &[(&str, &str)] = &[
    ("origin at the bottom left", "void mainImage(out vec4 o, in vec2 p){ bool ok = p.y < 32.0 ? texture(iChannel0, p/iResolution.xy).b > 0.5 : texture(iChannel0, p/iResolution.xy).b < 0.5; o = vec4(!ok, ok, 0, 1); }"),
    ("mod below 0, atan of two, fract", "void mainImage(out vec4 o, in vec2 p){ bool ok = abs(mod(-1.0, 3.0) - 2.0) < 1e-4 && abs(atan(1.0, -1.0) - 2.35619) < 1e-4 && abs(fract(-0.25) - 0.75) < 1e-4 && mod(vec2(-1.0), 3.0).y > 1.9; o = vec4(!ok, ok, 0, 1); }"),
    ("mat2 in columns, p.xy *= m", "mat2 rot(float a){ float c = cos(a), s = sin(a); return mat2(c, -s, s, c); }\nvoid mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1,0,0); p.xy *= rot(1.5707963); vec2 q = vec2(1,0); q = rot(1.5707963) * q; bool ok = abs(p.y - 1.0) < 1e-3 && abs(q.y + 1.0) < 1e-3; o = vec4(!ok, ok, 0, 1); }"),
    ("inout, functions in any order", "void two(inout vec3 p, out float d);\nvoid mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1); float d; two(p, d); bool ok = p.x == 2.0 && d == 5.0; o = vec4(!ok, ok, 0, 1); }\nvoid two(inout vec3 p, out float d){ p *= 2.0; d = 5.0; }"),
    ("the same without a line ahead", "void two(inout vec3 p, out float d){ p *= 2.0; d = 5.0; }\nvoid mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1); float d; two(p, d); bool ok = p.x == 2.0 && d == 5.0; o = vec4(!ok, ok, 0, 1); }"),
    ("const, #define, a global that changes", "#define N 4\nconst float PI = 3.14159;\nconst int M = 3;\nconst vec3 C = vec3(0.1, 0.2, 0.3);\nfloat g = 0.0;\nvoid add(){ g += 1.0; }\nvoid mainImage(out vec4 o, in vec2 f){ float a[M]; for (int i = 0; i < N; i++) add(); a[2] = g; bool ok = a[2] == 4.0 && PI > 3.0 && C.z > 0.29; o = vec4(!ok, ok, 0, 1); }"),
    ("struct made with its name", "struct Ray { vec3 o; vec3 d; };\nvoid mainImage(out vec4 o, in vec2 f){ Ray r = Ray(vec3(0), vec3(1)); bool ok = r.d.x == 1.0; o = vec4(!ok, ok, 0, 1); }"),
    ("list made with its type", "void mainImage(out vec4 o, in vec2 f){ float k[3] = float[3](1.0, 2.0, 3.0); bool ok = k[2] == 3.0; o = vec4(!ok, ok, 0, 1); }"),
    ("p.xz handed to an inout", "void turn(inout vec2 p){ p = p.yx; }\nvoid mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1,2,3); turn(p.xz); bool ok = p.x == 3.0; o = vec4(!ok, ok, 0, 1); }"),
    ("vec2 of a vec3", "void mainImage(out vec4 o, in vec2 f){ vec2 a = vec2(vec3(1,2,3)); bool ok = a.y == 2.0; o = vec4(!ok, ok, 0, 1); }"),
    ("mat2 of a vec4", "void mainImage(out vec4 o, in vec2 f){ mat2 m = mat2(cos(1.0 + vec4(0,33,11,0))); bool ok = abs(m[0].x - cos(1.0)) < 1e-3; o = vec4(!ok, ok, 0, 1); }"),
    ("p.st for p.xy", "void mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1,2,3); bool ok = p.st.y == 2.0; o = vec4(!ok, ok, 0, 1); }"),
    ("inverse of a matrix", "void mainImage(out vec4 o, in vec2 f){ mat2 m = inverse(mat2(2,0,0,2)); bool ok = m[0].x == 0.5; o = vec4(!ok, ok, 0, 1); }"),
    ("names that Metal keeps", "float half(float x){ return x * 0.5; }\nvoid mainImage(out vec4 o, in vec2 f){ bool ok = half(2.0) == 1.0; o = vec4(!ok, ok, 0, 1); }"),
    ("min, max, clamp, mix, step with numbers", "void mainImage(out vec4 o, in vec2 f){ vec3 a = clamp(max(vec3(-1,0.5,2), 0.0), 0.0, 1.0), b = mix(a, vec3(1), 0.5), c = smoothstep(0.0, 1.0, a), d = pow(a, vec3(2.0)) + step(0.5, a); bool ok = b.x == 0.5 && c.z == 1.0 && d.y == 1.25; o = vec4(!ok, ok, 0, 1); }"),
    ("dFdx, dFdy, fwidth", "void mainImage(out vec4 o, in vec2 f){ bool ok = abs(dFdx(f.x) - 1.0) < 1e-3 && abs(dFdy(f.y) - 1.0) < 1e-3 && fwidth(f.x) > 0.9; o = vec4(!ok, ok, 0, 1); }"),
    ("bits, uint, texelFetch, textureSize", "uint h(uint x){ x ^= x >> 16u; x *= 0x45d9f3bu; return x; }\nvoid mainImage(out vec4 o, in vec2 f){ bool ok = float(h(5u) & 255u) >= 0.0 && texelFetch(iChannel0, ivec2(f), 0).a == 1.0 && textureSize(iChannel0, 0).x == 64; o = vec4(!ok, ok, 0, 1); }"),
    ("iMouse, iFrame", "void mainImage(out vec4 o, in vec2 f){ bool ok = iMouse.x == 10.0 && iMouse.y == 44.0 && iFrame >= 0; o = vec4(!ok, ok, 0, 1); }"),
];

fn words() {
    let mut g = Gpu::new(64, 64).unwrap();
    // The lower half is blue.
    let picture: Vec<u8> = (0..64 * 64).flat_map(|i| [0, 0, if i >= 32 * 64 { 255 } else { 0 }, 255]).collect();
    let mut out = vec![0; picture.len()];
    for (what, code) in TEXTS {
        let r = g.run(&picture, &[Pass { code, rect: (0.0, 0.0, 64.0, 64.0), time: 1.0, mouse: (10.0, 20.0), values: &[] }], &mut out);
        let right = out.chunks_exact(4).all(|p| p == [0, 255, 0, 255]);
        println!("{what:45} {}", match r { Err(e) => e.lines().next().unwrap().to_string(), Ok(()) if right => "right".into(), Ok(()) => format!("WRONG {:?} {:?}", &out[..4], &out[64 * 63 * 4..][..4]) });
    }
}

/// How long the card is held by a dear effect, what a small job of somebody else waits meanwhile, and where run() says no.
fn dear() {
    let (w, h) = (2352u32, 1518u32);
    let picture = vec![9u8; (w * h * 4) as usize];
    let mut out = picture.clone();
    let code = "void mainImage(out vec4 o, in vec2 p) { float x = p.x; for (int i = 0; i < int(n); i++) x = sin(x + p.y); o = vec4(x, 0, 0, 1); }";
    let wait = |ms: u64| {
        std::thread::spawn(move || {
            let mut small = Gpu::new(64, 64).unwrap();
            let (from, mut to) = (vec![0u8; 64 * 64 * 4], vec![0u8; 64 * 64 * 4]);
            let (until, mut all) = (Instant::now() + std::time::Duration::from_millis(ms), vec![]);
            while Instant::now() < until {
                let begun = Instant::now();
                small.run(&from, &[], &mut to).unwrap();
                all.push(begun.elapsed().as_secs_f32() * 1e3);
                std::thread::sleep(std::time::Duration::from_millis(3));
            }
            all.sort_by(f32::total_cmp);
            (all[all.len() / 2], *all.last().unwrap())
        })
    };
    let idle = wait(400).join().unwrap();
    println!("a small job alone: middle {:.1} ms, longest {:.1}", idle.0, idle.1);
    for n in [20.0f32, 100.0, 300.0, 600.0, 1200.0, 20000.0] {
        let mut g = Gpu::new(w, h).unwrap();
        let v = [("n".to_string(), n)];
        let other = wait(600);
        std::thread::sleep(std::time::Duration::from_millis(60));
        let begun = Instant::now();
        let first = g.run(&picture, &[Pass { code, rect: (0.0, 0.0, w as f32, h as f32), time: 0.0, mouse: (0.0, 0.0), values: &v }], &mut out);
        let took = begun.elapsed().as_secs_f32() * 1e3;
        let mut frames = 0;
        let again = Instant::now();
        while first.is_ok() && g.ms[1] < MOST && again.elapsed().as_millis() < 300 {
            frames += 1;
            if g.run(&picture, &[Pass { code, rect: (0.0, 0.0, w as f32, h as f32), time: 0.0, mouse: (0.0, 0.0), values: &v }], &mut out).is_err() {
                break;
            }
        }
        let o = other.join().unwrap();
        println!("{n} steps a pixel: first {took:.0} ms, card {:.1} ms a frame, {frames} more frames; the other's job: middle {:.1}, longest {:.1}; {}", g.ms[1], o.0, o.1, first.err().unwrap_or("runs".into()));
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("probe") => probe(),
        Some("words") => words(),
        Some("dear") => dear(),
        _ => println!("effects probe, words or dear"),
    }
}
