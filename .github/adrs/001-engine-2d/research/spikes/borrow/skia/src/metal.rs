//! Skia on the graphics card without a window, and the frame from there into the map.
use skia_safe::{AlphaType, ColorType, ImageInfo, Surface, gpu::{Budgeted, DirectContext, SurfaceOrigin, direct_contexts, mtl, surfaces}};
use std::ffi::{CStr, c_void};
type Id = *mut c_void;

#[link(name = "Metal", kind = "framework")]
#[link(name = "CoreGraphics", kind = "framework")] // without it a program that shows nothing gets no device
unsafe extern "C" {
    fn MTLCreateSystemDefaultDevice() -> Id;
}
#[link(name = "objc")]
unsafe extern "C" {
    fn sel_registerName(name: *const i8) -> Id;
    fn objc_msgSend();
}

/// A message without arguments, or with those in the type.
macro_rules! send {
    ($to:expr, $name:literal $(, $v:expr => $t:ty)* ; $back:ty) => {{
        let f: unsafe extern "C" fn(Id, Id $(, $t)*) -> $back = std::mem::transmute(objc_msgSend as *const c_void);
        f($to, sel_registerName(CStr::from_bytes_with_nul(concat!($name, "\0").as_bytes()).unwrap().as_ptr()) $(, $v)*)
    }};
}

pub struct Card {
    pub context: DirectContext,
    pub surface: Surface,
    size: (i32, i32),
    queue: Id,
    /// The map itself as memory of the card.
    map: Id,
}

impl Card {
    /// With 4 samples a pixel the card fills any path itself. Without them the processor draws a mask for each path that is not simple.
    pub fn new(size: (i32, i32), out: &mut [u8], samples: usize) -> Card {
        unsafe {
            let device = MTLCreateSystemDefaultDevice();
            let queue = send!(device, "newCommandQueue"; Id);
            let back = mtl::BackendContext::new(device as mtl::Handle, queue as mtl::Handle);
            let mut context = direct_contexts::make_metal(&back, None).unwrap();            let info = ImageInfo::new(size, ColorType::RGBA8888, AlphaType::Premul, None);
            let surface = surfaces::render_target(&mut context, Budgeted::Yes, &info, samples, SurfaceOrigin::TopLeft, None, None, None).unwrap();
            // Whole memory pages, as a map has them anyway.
            let long = out.len().next_multiple_of(16384);
            let map = send!(device, "newBufferWithBytesNoCopy:length:options:deallocator:", out.as_mut_ptr() => *mut u8, long => usize, 0 => usize, std::ptr::null_mut() => Id; Id);
            assert!(!map.is_null());
            Card { context, surface, size, queue, map }
        }
    }

    /// Lets the card draw, copy into the map, and waits. Skia's own read_pixels would copy once more by the processor.
    pub fn finish(&mut self, _: &mut [u8]) {
        let _ = self.context.flush_and_submit();
        let texture = surfaces::get_backend_texture(&mut self.surface, skia_safe::surface::BackendHandleAccess::FlushRead).unwrap();
        let _ = self.context.submit(None);
        #[repr(C)]
        struct Three(usize, usize, usize);
        unsafe {
            let info = texture.metal_texture_info().unwrap();
            let work = send!(self.queue, "commandBuffer"; Id);
            let copy = send!(work, "blitCommandEncoder"; Id);
            let (w, h) = (self.size.0 as usize, self.size.1 as usize);
            send!(copy, "copyFromTexture:sourceSlice:sourceLevel:sourceOrigin:sourceSize:toBuffer:destinationOffset:destinationBytesPerRow:destinationBytesPerImage:",
                info.texture() as Id => Id, 0 => usize, 0 => usize, Three(0, 0, 0) => Three, Three(w, h, 1) => Three, self.map => Id, 0 => usize, w * 4 => usize, w * h * 4 => usize; ());
            send!(copy, "endEncoding"; ());
            send!(work, "commit"; ());
            send!(work, "waitUntilCompleted"; ());
        }
    }
}
