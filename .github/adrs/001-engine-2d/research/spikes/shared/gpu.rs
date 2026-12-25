//! The graphics card: effects written in the language of Shadertoy, run over a picture with Metal. All unsafe code for Metal is in this file.
//! The memory of a Mac is shared by processor and card. A picture that starts at a memory page is read and written where it lies, without a copy.
#![allow(dead_code)]
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::ProtocolObject;
use objc2_foundation::NSString;
use objc2_metal::*;
use std::collections::HashMap;
use std::ptr::NonNull;
use std::time::Instant;

// Metal gives a program without a window no device unless this is linked.
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {}

type Buffer = Retained<ProtocolObject<dyn MTLBuffer>>;
type Texture = Retained<ProtocolObject<dyn MTLTexture>>;
type Plan = Retained<ProtocolObject<dyn MTLRenderPipelineState>>;

/// One effect over a part of the picture. The rect and the mouse are x, y (and w, h) in pixels from the top left, as the pane has them.
/// The code sees its own rect turned as Shadertoy has it: fragCoord and iMouse count from the bottom left of the whole picture.
pub struct Pass<'a> {
    pub code: &'a str,
    pub rect: (f32, f32, f32, f32),
    pub time: f32,
    pub mouse: (f32, f32),
    pub values: &'a [(String, f32)],
}

pub struct Gpu {
    device: Retained<ProtocolObject<dyn MTLDevice>>,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    size: (usize, usize),
    /// The picture so far, and what the next pass is drawn into.
    now: Texture,
    next: Texture,
    /// For pictures that do not start at a page.
    inward: Buffer,
    outward: Buffer,
    plans: HashMap<String, Plan>,
    /// Milliseconds of the last run: laying the picture ready, the card at work, waiting for it in all, and copying back.
    pub ms: [f32; 4],
}

/// What GLSL has and Metal has not, or under another name.
const WORDS: &str = "#include <metal_stdlib>
using namespace metal;
typedef float2 vec2; typedef float3 vec3; typedef float4 vec4;
typedef int2 ivec2; typedef int3 ivec3; typedef int4 ivec4; typedef uint2 uvec2; typedef uint3 uvec3; typedef uint4 uvec4;
typedef bool2 bvec2; typedef bool3 bvec3; typedef bool4 bvec4;
typedef float2x2 mat2; typedef float3x3 mat3; typedef float4x4 mat4;
template <typename T> T mod(T x, T y) { return x - y * floor(x / y); }
template <typename T> T mod(T x, float y) { return x - y * floor(x / y); }
inline float mod(float x, float y) { return x - y * floor(x / y); }
template <typename T> T atan(T y, T x) { return atan2(y, x); }
template <typename T> T inversesqrt(T x) { return rsqrt(x); }
template <typename T> T radians(T x) { return x * 0.017453292; }
template <typename T> T degrees(T x) { return x * 57.29578; }
template <typename T> T dFdx(T x) { return dfdx(x); }
template <typename T> T dFdy(T x) { return -dfdy(x); }
inline float length(float x) { return abs(x); }
#define discard discard_fragment()
vertex float4 corner(uint i [[vertex_id]]) { return float4(i == 1 ? 3 : -1, i == 2 ? 3 : -1, 0, 1); }
";

/// GLSL to Metal, line by line, so that an error keeps its line. Only words are changed; the rest is done by names in WORDS.
fn translate(code: &str) -> String {
    // Comments go first, so that no word in them is taken for code.
    let (mut plain, mut rest) = (String::new(), code);
    while let Some(i) = rest.find("//").into_iter().chain(rest.find("/*")).min() {
        plain += &rest[..i];
        let block = rest[i..].starts_with("/*");
        let end = if block { rest[i + 2..].find("*/").map_or(rest.len(), |e| i + e + 4) } else { rest[i..].find('\n').map_or(rest.len(), |e| i + e) };
        plain.push(' ');
        plain.extend(rest[i..end].chars().filter(|c| *c == '\n'));
        rest = &rest[end..];
    }
    plain += rest;
    let c: Vec<char> = plain.chars().collect();
    let word = |i: usize| c[i..].iter().take_while(|c| c.is_alphanumeric() || **c == '_').collect::<String>();
    let (mut out, mut i, mut deep, mut refer) = (String::new(), 0, 0, false);
    while i < c.len() {
        if c[i].is_alphanumeric() || c[i] == '_' {
            let w = word(i);
            i += w.len();
            match w.as_str() {
                "in" | "highp" | "mediump" | "lowp" => {}
                "out" | "inout" => {
                    out += "thread";
                    refer = true;
                }
                "precision" | "uniform" | "varying" if deep == 0 => {
                    while i < c.len() && c[i] != ';' {
                        i += 1;
                    }
                    i += 1;
                }
                // A whole number may be the size of a list, which a member of a struct cannot be unless it is of the struct itself.
                "const" if deep == 0 && c[i..].iter().collect::<String>().trim_start().starts_with("int ") => out += "static constexpr constant",
                _ => {
                    out += &w;
                    if refer {
                        out += "&";
                        refer = false;
                    }
                }
            }
            continue;
        }
        // Metal has no *= of a vector by a matrix, and a part such as p.xz cannot be handed to a function that would do it.
        if c[i] == '*' && c.get(i + 1) == Some(&'=') {
            let (mut at, o, mut inside) = (out.trim_end().len(), out.as_bytes(), 0);
            while at > 0 && (inside > 0 || o[at - 1].is_ascii_alphanumeric() || b"_.]".contains(&o[at - 1])) {
                at -= 1;
                inside += (o[at] == b']') as i32 - (o[at] == b'[') as i32;
            }
            let left = out[at..].trim_end().to_string();
            let mut open = 0;
            let end = (i + 2..c.len()).find(|i| {
                open += "([".contains(c[*i]) as i32 - ")]".contains(c[*i]) as i32;
                open < 0 || c[*i] == ';' || open == 0 && c[*i] == ','
            });
            let end = end.unwrap_or(c.len());
            out += &format!("= {left} * ({})", translate(&c[i + 2..end].iter().collect::<String>()));
            i = end;
            continue;
        }
        deep += "{(".contains(c[i]) as i32 - "})".contains(c[i]) as i32;
        out.push(c[i]);
        i += 1;
    }
    out
}

/// The whole program for one effect. The author's text is inside a struct, so its functions see the time, the picture and the values.
fn program(code: &str, names: &[String]) -> String {
    let members: String = names.iter().map(|n| format!("float {n};")).collect();
    let set: String = names.iter().enumerate().map(|(i, n)| format!("{n} = p[{}];", i + 5)).collect();
    format!(
        "{WORDS}struct Effect {{ vec3 iResolution; vec4 iMouse; float iTime; texture2d<float> iChannel0; {members}
Effect(constant float *p, texture2d<float> t) : iResolution(p[0], p[1], 1), iMouse(p[2], p[3], p[2], p[3]), iTime(p[4]), iChannel0(t) {{ {set} }}
vec4 texture(texture2d<float> t, vec2 uv) {{ constexpr sampler s(filter::linear); return t.sample(s, vec2(uv.x, 1 - uv.y)); }}
vec4 textureLod(texture2d<float> t, vec2 uv, float) {{ return texture(t, uv); }}
vec4 texelFetch(texture2d<float> t, ivec2 at, int) {{ return t.read(uint2(at.x, iResolution.y - 1 - at.y)); }}
#line 1 \"effect\"
{}
#line 1 \"engine\"
}};
fragment float4 paint(float4 at [[position]], constant float *p [[buffer(0)]], texture2d<float> t [[texture(0)]]) {{
Effect e(p, t); vec4 c = vec4(0); e.mainImage(c, vec2(at.x, p[1] - at.y)); return vec4(c.xyz, 1); }}",
        translate(code)
    )
}

impl Gpu {
    pub fn new(w: u32, h: u32) -> Result<Gpu, String> {
        let size = (w as usize, h as usize);
        if w == 0 || h == 0 || w > 16384 || h > 16384 {
            return Err(format!("the graphics card takes no picture of {w} by {h}"));
        }
        let device = MTLCreateSystemDefaultDevice().ok_or("there is no graphics card that Metal can use")?;
        // SAFETY: the size was looked at above.
        let kind = unsafe { MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(MTLPixelFormat::RGBA8Unorm, size.0, size.1, false) };
        kind.setUsage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
        kind.setStorageMode(MTLStorageMode::Private);
        let texture = || device.newTextureWithDescriptor(&kind).ok_or("no room for the picture on the graphics card");
        // Memory is only taken when it is first written.
        let room = || device.newBufferWithLength_options(size.0 * size.1 * 4, MTLResourceOptions::StorageModeShared).ok_or("no room for the picture on the graphics card");
        Ok(Gpu { queue: device.newCommandQueue().ok_or("the graphics card takes no work")?, now: texture()?, next: texture()?, inward: room()?, outward: room()?, size, plans: HashMap::new(), ms: [0.0; 4], device })
    }

    /// Compiles an effect and keeps it. An error names the line in the author's own text.
    pub fn check(&mut self, code: &str, names: &[String]) -> Result<(), String> {
        let key = names.join(",") + "\n" + code;
        if self.plans.contains_key(&key) {
            return Ok(());
        }
        let library = self.device.newLibraryWithSource_options_error(&NSString::from_str(&program(code, names)), None).map_err(|e| faults(&e.localizedDescription().to_string()))?;
        let function = |name| library.newFunctionWithName(&NSString::from_str(name)).ok_or(format!("the effect has no {name}"));
        let plan = MTLRenderPipelineDescriptor::new();
        plan.setVertexFunction(Some(&*function("corner")?));
        plan.setFragmentFunction(Some(&*function("paint")?));
        // SAFETY: a plan has 8 of these.
        unsafe { plan.colorAttachments().objectAtIndexedSubscript(0) }.setPixelFormat(MTLPixelFormat::RGBA8Unorm);
        let plan = self.device.newRenderPipelineStateWithDescriptor_error(&plan).map_err(|e| e.localizedDescription().to_string())?;
        self.plans.insert(key, plan);
        Ok(())
    }

    /// Runs the passes in their order over the picture, RGBA with 8 bits each, and puts the result into out. When this returns, out is done.
    pub fn run(&mut self, picture: &[u8], passes: &[Pass], out: &mut [u8]) -> Result<(), String> {
        let (w, h) = self.size;
        if picture.len() != w * h * 4 || out.len() != w * h * 4 {
            return Err(format!("the picture is not {w} by {h}"));
        }
        for p in passes {
            self.check(p.code, &names(p))?;
        }
        let begun = Instant::now();
        let from = self.over(picture.as_ptr(), picture.len());
        if from.is_none() {
            // SAFETY: the buffer is as long, and no work of the card is under way, since run waits for it.
            unsafe { std::ptr::copy_nonoverlapping(picture.as_ptr(), self.inward.contents().as_ptr().cast(), picture.len()) };
        }
        let to = self.over(out.as_ptr(), out.len());
        self.ms[0] = ms(begun);
        let started = Instant::now();
        autoreleasepool(|_| {
            let work = self.queue.commandBuffer().ok_or("the graphics card takes no work")?;
            let all = MTLSize { width: w, height: h, depth: 1 };
            let copy = work.blitCommandEncoder().ok_or("the graphics card takes no work")?;
            // SAFETY: buffer and texture have the size of the picture.
            unsafe { copy.copyFromBuffer_sourceOffset_sourceBytesPerRow_sourceBytesPerImage_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(from.as_ref().unwrap_or(&self.inward), 0, w * 4, w * h * 4, all, &self.now, 0, 0, MTLOrigin { x: 0, y: 0, z: 0 }) };
            copy.endEncoding();
            for p in passes {
                let edge = |v: f32, most: usize| v.clamp(0.0, most as f32) as usize;
                let (x, y) = (edge(p.rect.0, w), edge(p.rect.1, h));
                let (wide, high) = (edge((p.rect.0 + p.rect.2).ceil(), w).saturating_sub(x), edge((p.rect.1 + p.rect.3).ceil(), h).saturating_sub(y));
                if wide == 0 || high == 0 {
                    continue;
                }
                let pass = MTLRenderPassDescriptor::renderPassDescriptor();
                // SAFETY: a pass has 8 of these.
                let color = unsafe { pass.colorAttachments().objectAtIndexedSubscript(0) };
                color.setTexture(Some(&self.next));
                color.setLoadAction(MTLLoadAction::DontCare);
                color.setStoreAction(MTLStoreAction::Store);
                let draw = work.renderCommandEncoderWithDescriptor(&pass).ok_or("the graphics card takes no work")?;
                draw.setRenderPipelineState(&self.plans[&(names(p).join(",") + "\n" + p.code)]);
                draw.setScissorRect(MTLScissorRect { x, y, width: wide, height: high });
                let mut numbers = vec![w as f32, h as f32, p.mouse.0, h as f32 - p.mouse.1, p.time];
                numbers.extend(p.values.iter().map(|v| v.1));
                // SAFETY: the numbers are copied at once, and the corners need none.
                unsafe {
                    draw.setFragmentBytes_length_atIndex(NonNull::from(&numbers[0]).cast(), numbers.len() * 4, 0);
                    draw.setFragmentTexture_atIndex(Some(&self.now), 0);
                    draw.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
                }
                draw.endEncoding();
                if (wide, high) == (w, h) {
                    std::mem::swap(&mut self.now, &mut self.next);
                } else {
                    let (at, size) = (MTLOrigin { x, y, z: 0 }, MTLSize { width: wide, height: high, depth: 1 });
                    let copy = work.blitCommandEncoder().ok_or("the graphics card takes no work")?;
                    // SAFETY: the part was cut off at the edges of the picture above.
                    unsafe { copy.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(&self.next, 0, 0, at, size, &self.now, 0, 0, at) };
                    copy.endEncoding();
                }
            }
            let copy = work.blitCommandEncoder().ok_or("the graphics card takes no work")?;
            // SAFETY: as above.
            unsafe { copy.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(&self.now, 0, 0, MTLOrigin { x: 0, y: 0, z: 0 }, all, to.as_ref().unwrap_or(&self.outward), 0, w * 4, w * h * 4) };
            copy.endEncoding();
            work.commit();
            work.waitUntilCompleted();
            if work.status() != MTLCommandBufferStatus::Completed {
                return Err(work.error().map_or("the graphics card did not finish".into(), |e| format!("the graphics card did not finish: {}", e.localizedDescription())));
            }
            self.ms[1] = ((work.GPUEndTime() - work.GPUStartTime()) * 1e3) as f32;
            Ok(())
        })?;
        self.ms[2] = ms(started);
        let back = Instant::now();
        if to.is_none() {
            // SAFETY: the buffer is as long, and the work has ended.
            unsafe { std::ptr::copy_nonoverlapping(self.outward.contents().as_ptr().cast(), out.as_mut_ptr(), out.len()) };
        }
        self.ms[3] = ms(back);
        Ok(())
    }

    /// The memory itself as a buffer of the card, if it starts at a page. The buffer must not outlive it, so none is kept.
    fn over(&self, at: *const u8, long: usize) -> Option<Buffer> {
        // SAFETY: only asks for a number.
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as usize;
        if at as usize % page != 0 {
            return None;
        }
        // SAFETY: memory is given out in whole pages, so the rest of the last page is there too, and the card touches only the picture.
        unsafe { self.device.newBufferWithBytesNoCopy_length_options_deallocator(NonNull::new(at as *mut _)?, long.next_multiple_of(page), MTLResourceOptions::StorageModeShared, None) }
    }
}

fn names(p: &Pass) -> Vec<String> {
    p.values.iter().map(|v| v.0.clone()).collect()
}

fn ms(since: Instant) -> f32 {
    since.elapsed().as_secs_f32() * 1e3
}

/// Of all that the compiler says, only the errors in the author's text, as "line 3: ...".
fn faults(all: &str) -> String {
    let own: Vec<String> = all.lines().filter_map(|l| l.split_once("effect:")?.1.split_once(": error: ").map(|(at, what)| format!("line {}: {what}", at.split(':').next().unwrap_or("?")))).collect();
    if own.is_empty() { all.into() } else { own.join("\n") }
}
