//! The graphics card: effects written in the language of Shadertoy, run over a picture with Metal. All unsafe code for Metal is in this file.
//! The memory of a Mac is shared by processor and card. A picture that starts at a memory page is read and written where it lies, without a copy.
//! This is shared/gpu.rs of branch canvas. Changed for Skia: the methods in "Between two drawings of Skia" at its end are new, and shapes.metal is out.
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
/// The code sees them turned as Shadertoy has it: fragCoord and iMouse count from the bottom left of the whole picture.
/// iChannel0 is what the pass before left, iChannel1 the picture before all passes. textureLod reads both made smaller by 2, 4, 8 and so on.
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
    /// The picture before all passes, and two that the passes read and write in turn.
    pictures: [Texture; 3],
    /// What tiny-skia draws once for shapes to show, such as letters.
    letters: Texture,
    /// For pictures that do not start at a page.
    inward: Buffer,
    outward: Buffer,
    /// Each effect by its text, and whether a frame of it was seen to be cheap enough.
    plans: HashMap<String, (Plan, bool)>,
    shapes: Option<[Plan; 2]>,
    list: Option<Buffer>,
    /// Pictures of single shapes, by a number that their owner keeps, and what lays them down.
    sprites: HashMap<u64, Texture>,
    layer: Option<Plan>,
    /// Milliseconds of the last run: laying the picture ready, the card at work, waiting for it in all, and copying back.
    pub ms: [f32; 4],
}

/// Something the card draws itself: where, and numbers that say what. The first of `what` is its kind, see shapes.metal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shape {
    pub rect: [f32; 4],
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub what: [f32; 4],
}

/// Where a frame begins: a picture that was drawn elsewhere, or shapes from back to front.
pub enum Base<'a> {
    Picture(&'a [u8]),
    Shapes(&'a [Shape]),
}

/// An effect that needs longer for a frame is refused, in milliseconds. While the card is at it, all windows of the Mac wait.
pub const MOST: f32 = 200.0;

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
template <typename... T> float2 to2(T... a) { return float2(a...); }
inline float2 to2(float3 a) { return a.xy; }
inline float2 to2(float4 a) { return a.xy; }
template <typename... T> float3 to3(T... a) { return float3(a...); }
inline float3 to3(float4 a) { return a.xyz; }
template <typename... T> float2x2 tom(T... a) { return float2x2(a...); }
inline float2x2 tom(float4 a) { return float2x2(a.xy, a.zw); }
inline float2x2 inverse(float2x2 m) { return float2x2(m[1].y, -m[0].y, -m[1].x, m[0].x) * (1 / determinant(m)); }
inline float3x3 inverse(float3x3 m) { return transpose(float3x3(cross(m[1], m[2]), cross(m[2], m[0]), cross(m[0], m[1]))) * (1 / determinant(m)); }
#define vec2(...) to2(__VA_ARGS__)
#define vec3(...) to3(__VA_ARGS__)
#define mat2(...) tom(__VA_ARGS__)
#define discard discard_fragment()
vertex float4 corner(uint i [[vertex_id]]) { return float4(i == 1 ? 3 : -1, i == 2 ? 3 : -1, 0, 1); }
";

/// Words that are free in GLSL and not in Metal.
const KEPT: &str = " half kernel vertex fragment constant device thread sampler using new this char uchar short ushort long class template operator private public auto union namespace corner paint ";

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
    let structs: Vec<&str> = plain.split("struct ").skip(1).filter_map(|s| s.split(|c: char| !c.is_alphanumeric() && c != '_').next()).collect();
    change(&plain.chars().collect::<Vec<_>>(), &structs, 0)
}

/// `structs` are the names of the author's own, and `deep` is how many brackets this lies in.
fn change(c: &[char], structs: &[&str], mut deep: i32) -> String {
    let word = |i: usize| c[i..].iter().take_while(|c| c.is_alphanumeric() || **c == '_').collect::<String>();
    // From an open bracket to the one that closes it.
    let close = |from: usize| {
        let mut open = 0;
        (from..c.len()).find(|i| {
            open += "([".contains(c[*i]) as i32 - ")]".contains(c[*i]) as i32;
            open == 0
        })
    };
    let (mut out, mut i, mut refer) = (String::new(), 0, false);
    // Whether something new begins here, outside of all functions.
    let mut begins = true;
    while i < c.len() {
        if begins && deep == 0 && c[i].is_alphabetic() {
            begins = false;
            // Members of a struct know each other in any order, and must not be told twice.
            let end = (i..c.len()).find(|i| ";{=".contains(c[*i])).unwrap_or(c.len());
            if c.get(end) == Some(&';') && c[i..end].contains(&'(') {
                out.extend(c[i..end].iter().filter(|c| **c == '\n'));
                (i, begins) = (end + 1, true);
                continue;
            }
        }
        if c[i].is_alphanumeric() || c[i] == '_' {
            let w = word(i);
            i += w.chars().count();
            // Ray(a, b) and float[3](a, b, c) are written with { }.
            let list = if c.get(i) == Some(&'[') { close(i).map(|e| e + 1).filter(|e| c.get(*e) == Some(&'(')) } else { None };
            let made = list.or((structs.contains(&w.as_str()) && c.get(i) == Some(&'(')).then_some(i));
            if let Some((from, to)) = made.and_then(|from| Some((from, close(from)?))) {
                out += &format!("{}{{{}}}", if list.is_some() { "" } else { &w }, change(&c[from + 1..to], structs, 1));
                i = to + 1;
                continue;
            }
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
                    if KEPT.contains(&format!(" {w} ")) {
                        out += "_";
                    }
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
            out += &format!("= {left} * ({})", change(&c[i + 2..end], structs, 1));
            i = end;
            continue;
        }
        // A line with # ends without a mark, and what follows it is new.
        begins = deep == 0 && (";}".contains(c[i]) || c[i] == '\n' && out.lines().last().is_some_and(|l| l.trim_start().starts_with('#')) || begins && c[i].is_whitespace());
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
        "{WORDS}struct Effect {{ vec3 iResolution; vec4 iMouse; float iTime; int iFrame; texture2d<float> iChannel0, iChannel1; {members}
Effect(constant float *p, texture2d<float> t, texture2d<float> u) : iResolution(p[0], p[1], 1), iMouse(p[2], p[3], p[2], p[3]), iTime(p[4]), iFrame(int(p[4] * 60)), iChannel0(t), iChannel1(u) {{ {set} }}
vec4 texture(texture2d<float> t, vec2 uv) {{ constexpr sampler s(filter::linear); return t.sample(s, vec2(uv.x, 1 - uv.y)); }}
vec4 textureLod(texture2d<float> t, vec2 uv, float l) {{ constexpr sampler s(filter::linear, mip_filter::linear); return t.sample(s, vec2(uv.x, 1 - uv.y), level(l)); }}
ivec2 textureSize(texture2d<float> t, int) {{ return ivec2(t.get_width(), t.get_height()); }}
vec4 texelFetch(texture2d<float> t, ivec2 at, int) {{ return t.read(uint2(at.x, iResolution.y - 1 - at.y)); }}
#line 1 \"effect\"
{}
#line 1 \"engine\"
}};
fragment float4 paint(float4 at [[position]], constant float *p [[buffer(0)]], texture2d<float> t [[texture(0)]], texture2d<float> u [[texture(1)]]) {{
Effect e(p, t, u); vec4 c = vec4(0); e.mainImage(c, vec2(at.x, p[1] - at.y)); return vec4(c.xyz, 1); }}",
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
        let texture = |smaller, storage| {
            // SAFETY: the size was looked at above.
            let kind = unsafe { MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(MTLPixelFormat::RGBA8Unorm, size.0, size.1, smaller) };
            kind.setUsage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
            kind.setStorageMode(storage);
            device.newTextureWithDescriptor(&kind).ok_or("no room for the picture on the graphics card")
        };
        let own = || texture(true, MTLStorageMode::Private);
        // Memory is only taken when it is first written.
        let room = || device.newBufferWithLength_options(size.0 * size.1 * 4, MTLResourceOptions::StorageModeShared).ok_or("no room for the picture on the graphics card");
        Ok(Gpu {
            queue: device.newCommandQueue().ok_or("the graphics card takes no work")?,
            pictures: [own()?, own()?, own()?],
            letters: texture(false, MTLStorageMode::Private)?,
            inward: room()?,
            outward: room()?,
            size,
            plans: HashMap::new(),
            shapes: None,
            list: None,
            sprites: HashMap::new(),
            layer: None,
            ms: [0.0; 4],
            device,
        })
    }

    /// Compiles an effect and keeps it. An error names the line in the author's own text.
    pub fn check(&mut self, code: &str, names: &[String]) -> Result<(), String> {
        let key = names.join(",") + "\n" + code;
        if self.plans.contains_key(&key) {
            return Ok(());
        }
        if let Some(n) = names.iter().find(|n| n.is_empty() || n.starts_with(|c: char| c.is_ascii_digit()) || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')) {
            return Err(format!("\"{n}\" cannot be the name of a value"));
        }
        let plan = self.plan(&program(code, names), "corner", "paint", false)?;
        self.plans.insert(key, (plan, false));
        Ok(())
    }

    /// `light` lays what is drawn over what is there, and adds it where it has no cover of its own.
    fn plan(&self, source: &str, corner: &str, paint: &str, light: bool) -> Result<Plan, String> {
        let library = self.device.newLibraryWithSource_options_error(&NSString::from_str(source), None).map_err(|e| faults(&e.localizedDescription().to_string()))?;
        let function = |name| library.newFunctionWithName(&NSString::from_str(name)).ok_or(format!("the effect has no {name}"));
        let plan = MTLRenderPipelineDescriptor::new();
        plan.setVertexFunction(Some(&*function(corner)?));
        plan.setFragmentFunction(Some(&*function(paint)?));
        // SAFETY: a plan has 8 of these.
        let color = unsafe { plan.colorAttachments().objectAtIndexedSubscript(0) };
        color.setPixelFormat(MTLPixelFormat::RGBA8Unorm);
        color.setBlendingEnabled(light);
        color.setDestinationRGBBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
        color.setDestinationAlphaBlendFactor(MTLBlendFactor::One);
        self.device.newRenderPipelineStateWithDescriptor_error(&plan).map_err(|e| e.localizedDescription().to_string())
    }

    /// Gives the card a picture of letters, as large as the frame, that shapes can show parts of.
    pub fn letters(&mut self, picture: &[u8]) -> Result<(), String> {
        let (w, h) = self.size;
        assert_eq!(picture.len(), w * h * 4);
        // SAFETY: as long as the buffer, and the card is at rest.
        unsafe { std::ptr::copy_nonoverlapping(picture.as_ptr(), self.inward.contents().as_ptr().cast(), picture.len()) };
        let work = self.queue.commandBuffer().ok_or(REST)?;
        self.load(&work, &self.inward, &self.letters)?;
        done(&work).map(|_| ())
    }

    /// Runs the passes in their order over the picture, RGBA with 8 bits each, and puts the result into out. When this returns, out is done.
    pub fn run(&mut self, picture: &[u8], passes: &[Pass], out: &mut [u8]) -> Result<(), String> {
        self.frame(Base::Picture(picture), passes, (0, 0.0), out)
    }

    /// The same from a picture or from shapes, with so many sparks over it at a time.
    pub fn frame(&mut self, base: Base, passes: &[Pass], sparks: (usize, f32), out: &mut [u8]) -> Result<(), String> {
        let (w, h) = self.size;
        if out.len() != w * h * 4 || matches!(base, Base::Picture(p) if p.len() != out.len()) {
            return Err(format!("the picture is not {w} by {h}"));
        }
        for p in passes {
            self.check(p.code, &names(p))?;
        }
        if self.shapes.is_none() && (sparks.0 > 0 || matches!(base, Base::Shapes(_))) {
            let source = WORDS.to_string() + "";
            self.shapes = Some([self.plan(&source, "place", "shape", true)?, self.plan(&source, "spark", "glint", true)?]);
        }
        let begun = Instant::now();
        let from = match base {
            Base::Picture(p) => {
                let own = self.over(p.as_ptr(), p.len());
                if own.is_none() {
                    // SAFETY: the buffer is as long, and no work of the card is under way, since this waits for it.
                    unsafe { std::ptr::copy_nonoverlapping(p.as_ptr(), self.inward.contents().as_ptr().cast(), p.len()) };
                }
                own.or(Some(self.inward.clone()))
            }
            Base::Shapes(s) => {
                let long = size_of_val(s);
                if self.list.as_ref().is_none_or(|l| l.length() < long) {
                    self.list = Some(self.device.newBufferWithLength_options(long.max(1024), MTLResourceOptions::StorageModeShared).ok_or(REST)?);
                }
                // SAFETY: as above.
                unsafe { std::ptr::copy_nonoverlapping(s.as_ptr().cast::<u8>(), self.list.as_ref().unwrap().contents().as_ptr().cast(), long) };
                None
            }
        };
        let to = self.over(out.as_ptr(), out.len());
        self.ms[0] = ms(begun);
        let started = Instant::now();
        let card = autoreleasepool(|_| {
            let mut work = self.queue.commandBuffer().ok_or(REST)?;
            let whole = (0, 0, w, h);
            match (&from, base) {
                (Some(from), _) => self.load(&work, from, &self.pictures[0])?,
                (_, Base::Shapes(s)) => self.draw(&work, &self.pictures[0], MTLLoadAction::Clear, whole, |draw| {
                    draw.setRenderPipelineState(&self.shapes.as_ref().unwrap()[0]);
                    let size = [w as f32, h as f32];
                    // SAFETY: the numbers are copied at once. The list has all shapes, and lives as long as this.
                    unsafe {
                        draw.setVertexBytes_length_atIndex(NonNull::from(&size).cast(), 8, 0);
                        draw.setFragmentBytes_length_atIndex(NonNull::from(&size).cast(), 8, 0);
                        draw.setVertexBuffer_offset_atIndex(self.list.as_deref(), 0, 1);
                        draw.setFragmentBuffer_offset_atIndex(self.list.as_deref(), 0, 1);
                        draw.setFragmentTexture_atIndex(Some(&self.letters), 0);
                        draw.drawPrimitives_vertexStart_vertexCount_instanceCount(MTLPrimitiveType::TriangleStrip, 0, 4, s.len());
                    }
                })?,
                _ => {}
            }
            if passes.iter().any(|p| !self.plans[&key(p)].1) {
                done(&work)?;
                for p in passes {
                    self.trial(p)?;
                }
                work = self.queue.commandBuffer().ok_or(REST)?;
            }
            let keep = passes.iter().any(|p| p.code.contains("iChannel1"));
            let mut now = 0;
            for p in passes {
                let part = part(p, self.size);
                let (x, y, wide, high) = part;
                if wide == 0 || high == 0 {
                    continue;
                }
                let next = if now == 1 { 2 } else { 1 };
                if p.code.contains("textureLod") {
                    self.smaller(&work, &self.pictures[now])?;
                    if now != 0 && p.code.contains("iChannel1") {
                        self.smaller(&work, &self.pictures[0])?;
                    }
                }
                self.pass(&work, p, now, next, MTLLoadAction::DontCare, part)?;
                if part == whole {
                    now = next;
                } else if now == 0 && keep {
                    // The first picture has to stay as it is, so the rest of it goes round the part.
                    self.copy(&work, next, 2, part)?;
                    self.copy(&work, 0, 1, whole)?;
                    self.copy(&work, 2, 1, part)?;
                    now = 1;
                } else {
                    self.copy(&work, next, now, (x, y, wide, high))?;
                }
            }
            if sparks.0 > 0 {
                self.draw(&work, &self.pictures[now], MTLLoadAction::Load, whole, |draw| {
                    draw.setRenderPipelineState(&self.shapes.as_ref().unwrap()[1]);
                    let numbers = [w as f32, h as f32, sparks.1];
                    // SAFETY: the numbers are copied at once.
                    unsafe {
                        draw.setVertexBytes_length_atIndex(NonNull::from(&numbers).cast(), 12, 0);
                        draw.drawPrimitives_vertexStart_vertexCount_instanceCount(MTLPrimitiveType::TriangleStrip, 0, 4, sparks.0);
                    }
                })?;
            }
            let copy = work.blitCommandEncoder().ok_or(REST)?;
            // SAFETY: buffer and texture have the size of the picture.
            unsafe { copy.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(&self.pictures[now], 0, 0, ORIGIN, MTLSize { width: w, height: h, depth: 1 }, to.as_ref().unwrap_or(&self.outward), 0, w * 4, w * h * 4) };
            copy.endEncoding();
            done(&work)
        })?;
        self.ms[1] = card;
        self.ms[2] = ms(started);
        if card > MOST / 2.0 {
            // It was cheap once. With time or the mouse that can change, so it is tried again before the next frame.
            passes.iter().for_each(|p| self.plans.get_mut(&key(p)).unwrap().1 = false);
        }
        let back = Instant::now();
        if to.is_none() {
            // SAFETY: the buffer is as long, and the work has ended.
            unsafe { std::ptr::copy_nonoverlapping(self.outward.contents().as_ptr().cast(), out.as_mut_ptr(), out.len()) };
        }
        self.ms[3] = ms(back);
        Ok(())
    }

    /// Draws a frame of a new effect in pieces of a few rows, so that the screen goes on between them, and stops when it takes too long.
    fn trial(&mut self, p: &Pass) -> Result<(), String> {
        let (x, top, wide, high) = part(p, self.size);
        let (mut y, mut rows, mut spent) = (0, 8, 0.0);
        while y < high && !self.plans[&key(p)].1 {
            rows = rows.min(high - y);
            let work = self.queue.commandBuffer().ok_or(REST)?;
            self.pass(&work, p, 0, 1, MTLLoadAction::DontCare, (x, top + y, wide, rows))?;
            let took = done(&work)?;
            (y, spent) = (y + rows, spent + took);
            if spent > MOST {
                return Err(format!("the effect is too dear: a frame would take about {:.0} ms, and {MOST:.0} is the most", spent * high as f32 / y as f32));
            }
            // The next piece takes about 8 ms, half a frame of the screen.
            rows = ((rows as f32 * 8.0 / took.max(0.5)) as usize).clamp(1, rows * 4);
        }
        self.plans.get_mut(&key(p)).unwrap().1 = true;
        Ok(())
    }

    fn pass(&self, work: &Work, p: &Pass, from: usize, to: usize, load: MTLLoadAction, part: Part) -> Result<(), String> {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let mut numbers = vec![w, h, p.mouse.0, h - p.mouse.1, p.time];
        numbers.extend(p.values.iter().map(|v| v.1));
        self.draw(work, &self.pictures[to], load, part, |draw| {
            draw.setRenderPipelineState(&self.plans[&key(p)].0);
            // SAFETY: the numbers are copied at once, and the corners need none.
            unsafe {
                draw.setFragmentBytes_length_atIndex(NonNull::from(&numbers[0]).cast(), numbers.len() * 4, 0);
                draw.setFragmentTexture_atIndex(Some(&self.pictures[from]), 0);
                draw.setFragmentTexture_atIndex(Some(&self.pictures[0]), 1);
                draw.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
            }
        })
    }

    fn draw(&self, work: &Work, to: &Texture, load: MTLLoadAction, (x, y, width, height): Part, what: impl FnOnce(&ProtocolObject<dyn MTLRenderCommandEncoder>)) -> Result<(), String> {
        let pass = MTLRenderPassDescriptor::renderPassDescriptor();
        // SAFETY: a pass has 8 of these.
        let color = unsafe { pass.colorAttachments().objectAtIndexedSubscript(0) };
        color.setTexture(Some(to));
        color.setLoadAction(load);
        color.setStoreAction(MTLStoreAction::Store);
        let draw = work.renderCommandEncoderWithDescriptor(&pass).ok_or(REST)?;
        draw.setScissorRect(MTLScissorRect { x, y, width, height });
        what(&draw);
        draw.endEncoding();
        Ok(())
    }

    fn load(&self, work: &Work, from: &Buffer, to: &Texture) -> Result<(), String> {
        let (width, height) = self.size;
        let copy = work.blitCommandEncoder().ok_or(REST)?;
        // SAFETY: buffer and texture have the size of the picture.
        unsafe { copy.copyFromBuffer_sourceOffset_sourceBytesPerRow_sourceBytesPerImage_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(from, 0, width * 4, width * height * 4, MTLSize { width, height, depth: 1 }, to, 0, 0, ORIGIN) };
        copy.endEncoding();
        Ok(())
    }

    fn copy(&self, work: &Work, from: usize, to: usize, (x, y, width, height): Part) -> Result<(), String> {
        let (at, size) = (MTLOrigin { x, y, z: 0 }, MTLSize { width, height, depth: 1 });
        let copy = work.blitCommandEncoder().ok_or(REST)?;
        // SAFETY: a part is cut off at the edges of the picture, and all pictures have one size.
        unsafe { copy.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(&self.pictures[from], 0, 0, at, size, &self.pictures[to], 0, 0, at) };
        copy.endEncoding();
        Ok(())
    }

    fn smaller(&self, work: &Work, of: &Texture) -> Result<(), String> {
        let make = work.blitCommandEncoder().ok_or(REST)?;
        make.generateMipmapsForTexture(of);
        make.endEncoding();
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

/// A sprite laid down: its two sides and its corner in pixels, and the light it is taken times. A tint without its last number adds light.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Laid {
    pub sides: [f32; 4],
    pub corner: [f32; 4],
    pub tint: [f32; 4],
}

/// A frame of a general scene, from back to front.
pub enum Step<'a> {
    Sprite(u64, Vec<Laid>),
    Effect(Pass<'a>),
}

const LAYER: &str = "struct Laid { float4 sides; float4 corner; float4 tint; };
struct Spot { float4 at [[position]]; float2 uv; float4 tint; };
vertex Spot lay(uint i [[vertex_id]], uint n [[instance_id]], constant float2 &size [[buffer(0)]], constant Laid *all [[buffer(1)]]) {
    constant Laid &l = all[n]; float2 uv = float2(i & 1, i >> 1), p = l.sides.xy * uv.x + l.sides.zw * uv.y + l.corner.xy;
    return { float4(p.x / size.x * 2 - 1, 1 - p.y / size.y * 2, 0, 1), uv, l.tint }; }
fragment float4 show(Spot s [[stage_in]], texture2d<float> t [[texture(0)]]) { constexpr sampler m(filter::linear); return t.sample(m, s.uv) * s.tint; }
";

impl Gpu {
    pub fn has(&self, sprite: u64) -> bool {
        self.sprites.contains_key(&sprite)
    }

    pub fn keep(&mut self, of: impl Fn(u64) -> bool) {
        self.sprites.retain(|k, _| of(*k));
    }

    /// Keeps a picture of a shape on the card, premultiplied RGBA.
    pub fn sprite(&mut self, id: u64, (w, h): (usize, usize), rgba: &[u8]) -> Result<(), String> {
        if w == 0 || h == 0 || w > 16384 || h > 16384 || rgba.len() != w * h * 4 {
            return Err(format!("no picture of a shape can be {w} by {h}"));
        }
        // What Metal makes on the way is given back at once: with a shape that changes in every frame it would grow without end.
        // SAFETY: the size was looked at above, and the memory is as long.
        autoreleasepool(|_| unsafe {
            let kind = MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(MTLPixelFormat::RGBA8Unorm, w, h, false);
            let t = self.device.newTextureWithDescriptor(&kind).ok_or("no room for a shape on the graphics card")?;
            t.replaceRegion_mipmapLevel_withBytes_bytesPerRow(MTLRegion { origin: ORIGIN, size: MTLSize { width: w, height: h, depth: 1 } }, 0, NonNull::new(rgba.as_ptr() as *mut _).unwrap(), w * 4);
            self.sprites.insert(id, t);
            Ok(())
        })
    }

    /// Draws sprites and effects in their order. An effect sees all that lies under it.
    pub fn scene(&mut self, steps: &[Step], out: &mut [u8]) -> Result<(), String> {
        let (w, h) = self.size;
        if out.len() != w * h * 4 {
            return Err(format!("the picture is not {w} by {h}"));
        }
        if self.layer.is_none() {
            self.layer = Some(self.plan(&(WORDS.to_string() + LAYER), "lay", "show", true)?);
        }
        for s in steps {
            if let Step::Effect(p) = s {
                self.check(p.code, &names(p))?;
                self.trial(p)?;
            }
        }
        let all: Vec<Laid> = steps.iter().flat_map(|s| if let Step::Sprite(_, l) = s { l.as_slice() } else { &[] }).copied().collect();
        let long = size_of_val(&all[..]);
        if self.list.as_ref().is_none_or(|l| l.length() < long) {
            self.list = Some(self.device.newBufferWithLength_options(long.max(4096) * 2, MTLResourceOptions::StorageModeShared).ok_or(REST)?);
        }
        // SAFETY: the buffer is as long, and no work of the card is under way.
        unsafe { std::ptr::copy_nonoverlapping(all.as_ptr().cast::<u8>(), self.list.as_ref().unwrap().contents().as_ptr().cast(), long) };
        let to = self.over(out.as_ptr(), out.len());
        let started = Instant::now();
        let card = autoreleasepool(|_| {
            let work = self.queue.commandBuffer().ok_or(REST)?;
            let whole = (0, 0, w, h);
            let (mut now, mut i, mut first, mut load) = (0, 0, 0, MTLLoadAction::Clear);
            while i < steps.len() || load == MTLLoadAction::Clear {
                self.draw(&work, &self.pictures[now], load, whole, |draw| {
                    draw.setRenderPipelineState(self.layer.as_ref().unwrap());
                    let size = [w as f32, h as f32];
                    // SAFETY: the size is copied at once, and the list has as many as were counted.
                    unsafe {
                        draw.setVertexBytes_length_atIndex(NonNull::from(&size).cast(), 8, 0);
                        while let Some(Step::Sprite(id, l)) = steps.get(i) {
                            if let (Some(t), false) = (self.sprites.get(id), l.is_empty()) {
                                draw.setVertexBuffer_offset_atIndex(self.list.as_deref(), first * size_of::<Laid>(), 1);
                                draw.setFragmentTexture_atIndex(Some(t), 0);
                                draw.drawPrimitives_vertexStart_vertexCount_instanceCount(MTLPrimitiveType::TriangleStrip, 0, 4, l.len());
                            }
                            first += l.len();
                            i += 1;
                        }
                    }
                })?;
                load = MTLLoadAction::Load;
                while let Some(Step::Effect(p)) = steps.get(i) {
                    i += 1;
                    let part = part(p, self.size);
                    if part.2 == 0 || part.3 == 0 { continue }
                    if p.code.contains("textureLod") { self.smaller(&work, &self.pictures[now])? }
                    let next = (now + 1) % 2;
                    self.pass(&work, p, now, next, MTLLoadAction::DontCare, part)?;
                    if part == whole { now = next } else { self.copy(&work, next, now, part)? }
                }
            }
            let copy = work.blitCommandEncoder().ok_or(REST)?;
            // SAFETY: buffer and texture have the size of the picture.
            unsafe { copy.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(&self.pictures[now], 0, 0, ORIGIN, MTLSize { width: w, height: h, depth: 1 }, to.as_ref().unwrap_or(&self.outward), 0, w * 4, w * h * 4) };
            copy.endEncoding();
            done(&work)
        })?;
        (self.ms[1], self.ms[2]) = (card, ms(started));
        if to.is_none() {
            // SAFETY: the buffer is as long, and the work has ended.
            unsafe { std::ptr::copy_nonoverlapping(self.outward.contents().as_ptr().cast(), out.as_mut_ptr(), out.len()) };
        }
        Ok(())
    }
}

type Work = ProtocolObject<dyn MTLCommandBuffer>;
/// x, y, w and h in whole pixels, inside the picture.
type Part = (usize, usize, usize, usize);
const ORIGIN: MTLOrigin = MTLOrigin { x: 0, y: 0, z: 0 };
const REST: &str = "the graphics card takes no work";

fn part(p: &Pass, (w, h): (usize, usize)) -> Part {
    let edge = |v: f32, most: usize| v.clamp(0.0, most as f32) as usize;
    let (x, y) = (edge(p.rect.0, w), edge(p.rect.1, h));
    (x, y, edge((p.rect.0 + p.rect.2).ceil(), w).saturating_sub(x), edge((p.rect.1 + p.rect.3).ceil(), h).saturating_sub(y))
}

/// Gives the work to the card and waits. Says how long the card was at it.
fn done(work: &Work) -> Result<f32, String> {
    work.commit();
    work.waitUntilCompleted();
    if work.status() != MTLCommandBufferStatus::Completed {
        return Err(work.error().map_or("the graphics card did not finish".into(), |e| format!("the graphics card did not finish: {}", e.localizedDescription())));
    }
    Ok(((work.GPUEndTime() - work.GPUStartTime()) * 1e3) as f32)
}

fn key(p: &Pass) -> String {
    names(p).join(",") + "\n" + p.code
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
    if all.contains("no member named 'mainImage'") {
        return "the effect has no mainImage(out vec4 fragColor, in vec2 fragCoord)".into();
    }
    if own.is_empty() { all.into() } else { own.join("\n") }
}

/// Between two drawings of Skia, which draws into the first picture on the same queue.
impl Gpu {
    /// The card, the queue and the first picture, as Skia wants them.
    pub fn handles(&self) -> [*const std::ffi::c_void; 3] {
        [Retained::as_ptr(&self.device).cast(), Retained::as_ptr(&self.queue).cast(), Retained::as_ptr(&self.pictures[0]).cast()]
    }

    /// One pass over the first picture, which Skia has handed in to the queue. It stays in the first picture, and nobody waits, unless `wait`.
    pub fn between(&mut self, p: &Pass, wait: bool) -> Result<(), String> {
        self.check(p.code, &names(p))?;
        self.trial(p)?;
        let part = part(p, self.size);
        if part.2 == 0 || part.3 == 0 { return Ok(()) }
        autoreleasepool(|_| {
            let work = self.queue.commandBuffer().ok_or(REST)?;
            if p.code.contains("textureLod") { self.smaller(&work, &self.pictures[0])? }
            self.pass(&work, p, 0, 1, MTLLoadAction::DontCare, part)?;
            self.copy(&work, 1, 0, part)?;
            if wait { return done(&work).map(|_| ()) }
            work.commit();
            Ok(())
        })
    }

    /// The first picture into out, which starts at a page. This waits for all that went before.
    pub fn last(&mut self, out: &mut [u8]) -> Result<f32, String> {
        let (w, h) = self.size;
        let to = self.over(out.as_ptr(), out.len()).ok_or("the memory does not start at a page")?;
        autoreleasepool(|_| {
            let work = self.queue.commandBuffer().ok_or(REST)?;
            let copy = work.blitCommandEncoder().ok_or(REST)?;
            // SAFETY: buffer and texture have the size of the picture.
            unsafe { copy.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(&self.pictures[0], 0, 0, ORIGIN, MTLSize { width: w, height: h, depth: 1 }, &to, 0, w * 4, w * h * 4) };
            copy.endEncoding();
            done(&work)
        })
    }
}
