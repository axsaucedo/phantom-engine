//! 1 small interface with several backends behind it: flexible BACKEND FONTS OUT FRAMES, with the backend raster, metal, vulkan, gl, soft, vello, vello-gpu, raw-vulkan, raw-gl or apple.
use scenes::bench::{Back, run};

fn open(how: &str, fonts: &str) -> Result<Box<dyn Back>, String> {
    let _ = fonts;
    match how {
        #[cfg(feature = "soft")]
        "soft" => Ok(Box::new(soft::open(fonts))),
        #[cfg(feature = "vello")]
        "vello" => Ok(Box::new(vello::cpu(fonts))),
        #[cfg(feature = "vello-gpu")]
        "vello-gpu" => vello::gpu(fonts).map(|v| Box::new(v) as Box<dyn Back>),
        #[cfg(feature = "raw")]
        "raw-vulkan" => raw::vulkan::open().map(|r| Box::new(r) as Box<dyn Back>),
        #[cfg(feature = "raw")]
        "raw-gl" => raw::gl::open().map(|r| Box::new(r) as Box<dyn Back>),
        #[cfg(all(target_os = "macos", feature = "apple"))]
        "apple" => Ok(Box::new(apple::open())),
        #[cfg(feature = "skia")]
        "raster" | "metal" | "vulkan" | "gl" => skia::open(how, fonts).map(|s| Box::new(s) as Box<dyn Back>),
        _ => Err(format!("this build has no {how}")),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, how, fonts, out, frames] = &args[..] else { panic!("flexible BACKEND FONTS OUT FRAMES") };
    run(how, out, frames.parse().expect("frames"), || open(how, fonts).unwrap_or_else(|e| { eprintln!("{how}: {e}"); std::process::exit(1) }));
}
