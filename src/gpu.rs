//! The graphics card: the picture that Skia draws into, and the shaders of nodes that run between Skia's drawings. All unsafe code for Metal is here.
//! The memory of a Mac is shared by processor and card, so the last step writes straight into the file that the terminal reads.
use crate::glsl;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::ProtocolObject;
use objc2_foundation::NSString;
use objc2_metal::*;
use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr::NonNull;

// Metal gives a program without a window no device unless this is linked.
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {}

type Buffer = Retained<ProtocolObject<dyn MTLBuffer>>;
type Texture = Retained<ProtocolObject<dyn MTLTexture>>;
type Work = Retained<ProtocolObject<dyn MTLCommandBuffer>>;

/// One shader for one frame. It draws a picture of its own, which Skia then lays down in the place of the node.
pub struct Pass<'a> {
    pub code: &'a str,
    pub values: &'a [(String, f32)],
    /// Pixels of the picture it draws.
    pub size: (usize, usize),
    /// What the author sees as iResolution, and which part of it the picture begins at, from the top left.
    pub full: (f32, f32),
    pub from: (f32, f32),
    /// Where the node's top left corner, its width and its height lie in the whole picture, in parts of it.
    pub under: [f32; 6],
    pub time: f32,
    /// From the bottom left of the node, as iMouse has it.
    pub mouse: (f32, f32),
}

struct Plan {
    run: Retained<ProtocolObject<dyn MTLRenderPipelineState>>,
    /// Whether a frame of it was seen to be cheap enough.
    tried: bool,
    used: u64,
}

pub struct Gpu {
    device: Retained<ProtocolObject<dyn MTLDevice>>,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    size: (usize, usize),
    picture: Texture,
    /// Each shader by its text.
    plans: HashMap<String, Plan>,
    /// What was handed in for this frame, to see afterwards how long each shader took.
    open: Vec<(String, Work)>,
    frame: u64,
}

/// A shader that needs longer for a frame is refused, in milliseconds. While the card is at it, all windows of the Mac wait.
const MOST: f32 = 200.0;
const REST: &str = "the graphics card takes no work";

fn texture(device: &ProtocolObject<dyn MTLDevice>, (w, h): (usize, usize), smaller: bool) -> Result<Texture, String> {
    if w == 0 || h == 0 || w > 16384 || h > 16384 {
        return Err(format!("the graphics card takes no picture of {w} by {h}"));
    }
    // SAFETY: the size was looked at above.
    let kind = unsafe { MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(MTLPixelFormat::RGBA8Unorm, w, h, smaller) };
    kind.setUsage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
    kind.setStorageMode(MTLStorageMode::Private);
    device.newTextureWithDescriptor(&kind).ok_or("no room for a picture on the graphics card".into())
}

impl Gpu {
    pub fn new(size: (usize, usize)) -> Result<Gpu, String> {
        let device = MTLCreateSystemDefaultDevice().ok_or("there is no graphics card that Metal can use")?;
        Ok(Gpu { queue: device.newCommandQueue().ok_or(REST)?, picture: texture(&device, size, true)?, size, plans: HashMap::new(), open: vec![], frame: 0, device })
    }

    pub fn resize(&mut self, size: (usize, usize)) -> Result<(), String> {
        (self.picture, self.size) = (texture(&self.device, size, true)?, size);
        // What was cheap at one size may be dear at another.
        self.plans.values_mut().for_each(|p| p.tried = false);
        Ok(())
    }

    /// The card, the queue and the picture, as Skia wants them.
    pub fn handles(&self) -> [*const c_void; 3] {
        [Retained::as_ptr(&self.device).cast(), Retained::as_ptr(&self.queue).cast(), Retained::as_ptr(&self.picture).cast()]
    }

    /// Room for what a shader draws.
    pub fn room(&self, size: (usize, usize)) -> Result<Texture, String> {
        texture(&self.device, size, false)
    }

    /// Checks and compiles a shader and keeps it. An error names the line in the author's own text.
    pub fn check(&mut self, code: &str, values: &[(String, f32)]) -> Result<(), String> {
        let key = key(code, values);
        if let Some(p) = self.plans.get_mut(&key) {
            p.used = self.frame;
            return Ok(());
        }
        let names: Vec<&str> = values.iter().map(|v| v.0.as_str()).collect();
        let source = glsl::program(code, &names)?;
        let run = autoreleasepool(|_| {
            let library = self.device.newLibraryWithSource_options_error(&NSString::from_str(&source), None).map_err(|e| glsl::faults(&e.localizedDescription().to_string()))?;
            let function = |name| library.newFunctionWithName(&NSString::from_str(name)).ok_or(format!("the shader has no {name}"));
            let plan = MTLRenderPipelineDescriptor::new();
            plan.setVertexFunction(Some(&*function("e2d_corner")?));
            plan.setFragmentFunction(Some(&*function("e2d_paint")?));
            // SAFETY: a plan has 8 of these.
            unsafe { plan.colorAttachments().objectAtIndexedSubscript(0) }.setPixelFormat(MTLPixelFormat::RGBA8Unorm);
            self.device.newRenderPipelineStateWithDescriptor_error(&plan).map_err(|e| e.localizedDescription().to_string())
        })?;
        // One that is written anew for each frame must not fill the memory.
        if self.plans.len() > 60 {
            let now = self.frame;
            self.plans.retain(|_, p| p.used + 2 > now);
        }
        self.plans.insert(key, Plan { run, tried: false, used: self.frame });
        Ok(())
    }

    /// Runs a shader into a picture of its own, after all that was handed in before. Nobody waits, but for the first time.
    pub fn pass(&mut self, p: &Pass, to: &Texture) -> Result<(), String> {
        self.check(p.code, p.values)?;
        let key = key(p.code, p.values);
        autoreleasepool(|_| {
            if p.code.contains("textureLod") {
                let work = self.queue.commandBuffer().ok_or(REST)?;
                let make = work.blitCommandEncoder().ok_or(REST)?;
                make.generateMipmapsForTexture(&self.picture);
                make.endEncoding();
                work.commit();
            }
            if !self.plans[&key].tried {
                self.trial(p, &key, to)?;
            }
            let work = self.queue.commandBuffer().ok_or(REST)?;
            self.draw(&work, p, &key, to, (0, p.size.1))?;
            work.commit();
            self.open.push((key, work));
            Ok(())
        })
    }

    /// Draws a frame of a new shader in pieces of a few rows, so that the screen goes on between them, and stops when it takes too long.
    fn trial(&mut self, p: &Pass, key: &str, to: &Texture) -> Result<(), String> {
        let high = p.size.1;
        let (mut y, mut rows, mut spent) = (0, 2, 0.0);
        while y < high {
            rows = rows.min(high - y);
            let mut took = self.piece(p, key, to, (y, rows))?;
            // A card can stop for a moment, as for the first picture of a new shader on a virtual one. What is dear is so a second time too.
            if spent + took > MOST {
                took = took.min(self.piece(p, key, to, (y, rows))?);
            }
            (y, spent) = (y + rows, spent + took);
            if spent > MOST {
                return Err(format!("the shader is too dear: a frame would take about {:.0} ms, and {MOST:.0} is the most", spent * high as f32 / y as f32));
            }
            // The next piece takes about 8 ms, half a frame of the screen.
            rows = ((rows as f32 * 8.0 / took.max(0.5)) as usize).clamp(1, rows * 4);
        }
        self.plans.get_mut(key).unwrap().tried = true;
        Ok(())
    }

    /// Draws a few rows and says how long the card took for them.
    fn piece(&self, p: &Pass, key: &str, to: &Texture, rows: (usize, usize)) -> Result<f32, String> {
        let work = self.queue.commandBuffer().ok_or(REST)?;
        self.draw(&work, p, key, to, rows)?;
        // What others draw in between is in this time too, on a full card most of it. It is in that of an empty piece as well, so only what is more is the shader's own.
        Ok(done(&work)? - self.empty(to)?)
    }

    /// How long the card takes just now for a piece with nothing in it.
    fn empty(&self, to: &Texture) -> Result<f32, String> {
        let pass = MTLRenderPassDescriptor::renderPassDescriptor();
        // SAFETY: a pass has 8 of these.
        let color = unsafe { pass.colorAttachments().objectAtIndexedSubscript(0) };
        color.setTexture(Some(to));
        color.setLoadAction(MTLLoadAction::Load);
        color.setStoreAction(MTLStoreAction::Store);
        let work = self.queue.commandBuffer().ok_or(REST)?;
        work.renderCommandEncoderWithDescriptor(&pass).ok_or(REST)?.endEncoding();
        done(&work)
    }

    fn draw(&self, work: &ProtocolObject<dyn MTLCommandBuffer>, p: &Pass, key: &str, to: &Texture, (y, rows): (usize, usize)) -> Result<(), String> {
        let pass = MTLRenderPassDescriptor::renderPassDescriptor();
        // SAFETY: a pass has 8 of these.
        let color = unsafe { pass.colorAttachments().objectAtIndexedSubscript(0) };
        color.setTexture(Some(to));
        // Where a shader says discard, nothing is there.
        color.setClearColor(MTLClearColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.0 });
        color.setLoadAction(if y == 0 { MTLLoadAction::Clear } else { MTLLoadAction::Load });
        color.setStoreAction(MTLStoreAction::Store);
        let mut numbers = vec![p.full.0, p.full.1, p.mouse.0, p.mouse.1, p.time, p.from.0, p.from.1];
        numbers.extend(p.under);
        numbers.extend(p.values.iter().map(|v| v.1));
        let draw = work.renderCommandEncoderWithDescriptor(&pass).ok_or(REST)?;
        draw.setScissorRect(MTLScissorRect { x: 0, y, width: p.size.0, height: rows });
        draw.setRenderPipelineState(&self.plans[key].run);
        // SAFETY: the numbers are copied at once and are fewer than the 4 KB that may go this way (glsl.rs counts the values). The corners need none.
        unsafe {
            draw.setFragmentBytes_length_atIndex(NonNull::from(&numbers[0]).cast(), numbers.len() * 4, 0);
            draw.setFragmentTexture_atIndex(Some(&self.picture), 0);
            draw.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
        }
        draw.endEncoding();
        Ok(())
    }

    /// The finished picture into out, which starts at a page of memory. This waits for all that went before.
    pub fn last(&mut self, out: &mut [u8]) -> Result<(), String> {
        let (w, h) = self.size;
        assert!(out.len() == w * h * 4, "the room is as large as the picture");
        self.frame += 1;
        let done = autoreleasepool(|_| {
            let to = self.over(out)?;
            let work = self.queue.commandBuffer().ok_or(REST)?;
            let copy = work.blitCommandEncoder().ok_or(REST)?;
            let from = MTLOrigin { x: 0, y: 0, z: 0 };
            // SAFETY: buffer and texture have the size of the picture.
            unsafe { copy.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(&self.picture, 0, 0, from, MTLSize { width: w, height: h, depth: 1 }, &to, 0, w * 4, w * h * 4) };
            copy.endEncoding();
            done(&work)
        });
        for (key, work) in std::mem::take(&mut self.open) {
            // It was cheap once. With time or the mouse that can change, so it is tried again before its next frame.
            if ((work.GPUEndTime() - work.GPUStartTime()) * 1e3) as f32 > MOST / 2.0 && let Some(p) = self.plans.get_mut(&key) { p.tried = false }
        }
        done.map(|_| ())
    }

    /// The memory itself as a buffer of the card. It must not outlive the memory, so none is kept.
    fn over(&self, out: &mut [u8]) -> Result<Buffer, String> {
        // SAFETY: only asks for a number.
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as usize;
        assert!((out.as_ptr() as usize).is_multiple_of(page), "the room starts at a page");
        // SAFETY: memory is given out in whole pages, so the rest of the last page is there too, and the card touches only the picture.
        unsafe { self.device.newBufferWithBytesNoCopy_length_options_deallocator(NonNull::new_unchecked(out.as_mut_ptr().cast()), out.len().next_multiple_of(page), MTLResourceOptions::StorageModeShared, None) }.ok_or("the graphics card cannot write into the file of the picture".into())
    }
}

/// Memory for one picture that starts at a page, for who has no file. Never given back.
pub fn page(long: usize) -> &'static mut [u8] {
    let all = vec![0u8; long + 32768].leak();
    let skip = all.as_ptr().align_offset(16384);
    &mut all[skip..][..long]
}

/// Gives the work to the card and waits. Says how long the card was at it.
fn done(work: &ProtocolObject<dyn MTLCommandBuffer>) -> Result<f32, String> {
    work.commit();
    work.waitUntilCompleted();
    if work.status() != MTLCommandBufferStatus::Completed {
        return Err(work.error().map_or("the graphics card did not finish".into(), |e| format!("the graphics card did not finish: {}", e.localizedDescription())));
    }
    Ok(((work.GPUEndTime() - work.GPUStartTime()) * 1e3) as f32)
}

fn key(code: &str, values: &[(String, f32)]) -> String {
    let mut k = String::with_capacity(code.len() + 32);
    values.iter().for_each(|v| { k += &v.0; k.push(',') });
    k.push('\n');
    k + code
}
