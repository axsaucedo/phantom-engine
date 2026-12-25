//! Can our own renderer have the letters of every script without a new package? Core Text draws straight into the pixels of a tiny-skia picture,
//! since both keep them as premultiplied RGBA. The bindings are written by hand: letters OUT.raw
use std::{ffi::c_void, time::Instant};
type P = *const c_void;
#[repr(C)]
#[derive(Clone, Copy)]
struct M(f64, f64, f64, f64, f64, f64);

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGColorSpaceCreateDeviceRGB() -> P;
    fn CGBitmapContextCreate(data: *mut u8, w: usize, h: usize, bits: usize, row: usize, space: P, info: u32) -> P;
    fn CGContextSetTextMatrix(c: P, m: M);
    fn CGContextSetTextPosition(c: P, x: f64, y: f64);
    fn CGContextSetRGBFillColor(c: P, r: f64, g: f64, b: f64, a: f64);
}
#[link(name = "CoreText", kind = "framework")]
unsafe extern "C" {
    static kCTFontAttributeName: P;
    static kCTForegroundColorFromContextAttributeName: P;
    fn CTFontCreateWithName(name: P, size: f64, m: P) -> P;
    fn CTLineCreateWithAttributedString(s: P) -> P;
    fn CTLineDraw(l: P, c: P);
}
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFBooleanTrue: P;
    static kCFTypeDictionaryKeyCallBacks: u8;
    static kCFTypeDictionaryValueCallBacks: u8;
    fn CFStringCreateWithBytes(a: P, s: *const u8, n: isize, encoding: u32, external: u8) -> P;
    fn CFDictionaryCreate(a: P, k: *const P, v: *const P, n: isize, kc: *const u8, vc: *const u8) -> P;
    fn CFAttributedStringCreate(a: P, s: P, how: P) -> P;
    fn CFRelease(p: P);
}

unsafe fn string(s: &str) -> P {
    unsafe { CFStringCreateWithBytes(std::ptr::null(), s.as_ptr(), s.len() as isize, 0x0800_0100, 0) }
}

/// A line, laid out: letters that the font lacks come from the fonts of the system.
unsafe fn line(text: &str, size: f64) -> P {
    unsafe {
        let (name, text) = (string("Helvetica Neue"), string(text));
        let font = CTFontCreateWithName(name, size, std::ptr::null());
        let (k, v) = ([kCTFontAttributeName, kCTForegroundColorFromContextAttributeName], [font, kCFBooleanTrue]);
        let how = CFDictionaryCreate(std::ptr::null(), k.as_ptr(), v.as_ptr(), 2, &raw const kCFTypeDictionaryKeyCallBacks, &raw const kCFTypeDictionaryValueCallBacks);
        let whole = CFAttributedStringCreate(std::ptr::null(), text, how);
        let line = CTLineCreateWithAttributedString(whole);
        for p in [name, text, font, how, whole] {
            CFRelease(p);
        }
        line
    }
}

fn main() {
    let (w, h) = (2352u32, 1518u32);
    let mut map = tiny_skia::Pixmap::new(w, h).unwrap();
    map.fill(tiny_skia::Color::from_rgba8(13, 7, 24, 255));
    let text = "日本語のテキスト  مرحبا بالعالم  नमस्ते दुनिया  🙂🚀👩‍💻";
    let ms = |t: Instant| t.elapsed().as_secs_f64() * 1e3;
    unsafe {
        let c = CGBitmapContextCreate(map.data_mut().as_mut_ptr(), w as usize, h as usize, 8, w as usize * 4, CGColorSpaceCreateDeviceRGB(), 1);
        CGContextSetRGBFillColor(c, 0.945, 0.918, 1.0, 1.0);
        CGContextSetTextMatrix(c, M(1.0, 0.0, 0.0, 1.0, 0.0, 0.0));
        let t = Instant::now();
        CFRelease(line(text, 44.0));
        println!("first layout {:.2} ms", ms(t));
        let t = Instant::now();
        for _ in 0..100 {
            CFRelease(line(text, 44.0));
        }
        println!("later layout {:.3} ms", ms(t) / 100.0);
        let l = line(text, 44.0);
        for turn in ["first", "later"] {
            let t = Instant::now();
            for i in 0..24 {
                CGContextSetTextPosition(c, 60.0, 60.0 + 60.0 * i as f64);
                CTLineDraw(l, c);
            }
            println!("{turn} drawing {:.3} ms a line", ms(t) / 24.0);
        }
    }
    std::fs::write(std::env::args().nth(1).unwrap(), map.data()).unwrap();
}
