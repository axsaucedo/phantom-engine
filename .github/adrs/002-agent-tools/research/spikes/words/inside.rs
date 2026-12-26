#![no_std]
#[panic_handler] fn p(_: &core::panic::PanicInfo) -> ! { loop {} }
static mut XY: [f64; 200000] = [0.0; 200000];
#[no_mangle] pub extern "C" fn place() -> *const f64 { &raw const XY as *const f64 }
#[no_mangle] pub extern "C" fn step(n: usize, dt: f64) { unsafe { let p = &raw mut XY as *mut f64; for i in 0..n { let (x, y) = (*p.add(2*i), *p.add(2*i+1)); let (dx, dy) = (x - 800.0, y - 500.0); *p.add(2*i) = x - dy * dt; *p.add(2*i+1) = y + dx * dt; } } }
