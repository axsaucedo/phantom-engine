use crate::{MOST, Shape, Shapes, straight};
use glow::HasContext;
use scenes::{Draw, bench::Back};
use std::ffi::{CString, c_char, c_void};
use std::ptr::{null, null_mut};

pub struct Gl { shapes: Shapes, gl: glow::Context, name: String, size: (u32, u32), scale: Option<glow::UniformLocation>, picture: Option<glow::Renderbuffer>, data: Vec<u8> }

type P = *mut c_void;

/// The Mac's own OpenGL 3.2 or later without a window.
#[cfg(target_os = "macos")]
fn context() -> Result<glow::Context, String> {
    #[link(name = "OpenGL", kind = "framework")]
    unsafe extern "C" {
        fn CGLChoosePixelFormat(wants: *const i32, out: *mut P, n: *mut i32) -> i32;
        fn CGLCreateContext(format: P, share: P, out: *mut P) -> i32;
        fn CGLSetCurrentContext(c: P) -> i32;
        fn dlsym(from: P, name: *const c_char) -> P;
    }
    let (mut format, mut made, mut n) = (null_mut(), null_mut(), 0);
    // SAFETY: the list ends with 0, and each call fills what it is given. -2 looks in all libraries.
    unsafe {
        if CGLChoosePixelFormat([73, 99, 0x3200, 0].as_ptr(), &mut format, &mut n) != 0 || CGLCreateContext(format, null_mut(), &mut made) != 0 || CGLSetCurrentContext(made) != 0 { return Err("no OpenGL".into()) }
        Ok(glow::Context::from_loader_function(|n| CString::new(n).map_or(null(), |n| dlsym(-2isize as P, n.as_ptr()) as _)))
    }
}

/// OpenGL 3.3 through EGL, by Mesa without a window system.
#[cfg(not(target_os = "macos"))]
fn context() -> Result<glow::Context, String> {
    // SAFETY: the types are those of EGL's header, and each list ends with EGL_NONE, 0x3038.
    unsafe {
        let lib: &'static _ = Box::leak(Box::new(libloading::Library::new("libEGL.so.1").map_err(|e| e.to_string())?));
        macro_rules! get { ($n:literal, $t:ty) => { *lib.get::<$t>($n).map_err(|e| e.to_string())? } }
        let find = get!(b"eglGetProcAddress", extern "C" fn(*const c_char) -> *const c_void);
        let show = find(c"eglGetPlatformDisplayEXT".as_ptr());
        if show.is_null() { return Err("EGL opens nothing without a window".into()) }
        let show: extern "C" fn(u32, P, *const i32) -> P = std::mem::transmute(show);
        let display = show(0x31DD, null_mut(), null());
        if get!(b"eglInitialize", extern "C" fn(P, *mut i32, *mut i32) -> u32)(display, null_mut(), null_mut()) == 0 { return Err("EGL doesn't start".into()) }
        get!(b"eglBindAPI", extern "C" fn(u32) -> u32)(0x30A2);
        let made = get!(b"eglCreateContext", extern "C" fn(P, P, P, *const i32) -> P)(display, null_mut(), null_mut(), [0x3098, 3, 0x30FB, 3, 0x3038].as_ptr());
        if made.is_null() || get!(b"eglMakeCurrent", extern "C" fn(P, P, P, P) -> u32)(display, null_mut(), null_mut(), made) == 0 { return Err("EGL gives no context".into()) }
        Ok(glow::Context::from_loader_function(|n| CString::new(n).map_or(null(), |n| find(n.as_ptr()))))
    }
}

pub fn open() -> Result<Gl, String> {
    let gl = context()?;
    // SAFETY: the context is current on this thread, and stays so.
    unsafe {
        let program = gl.create_program()?;
        // OpenGL 3.3 has no places for what goes from one shader to the other, so they meet by their names.
        let plain = |s: &str| s.lines().map(|l| if l.contains(" out ") && l.contains("location") && !l.contains("vec4 ink") || l.contains("location") && (l.contains("flat in") || l.contains("in vec2 at")) { l.split_once(") ").unwrap().1 } else { l }).collect::<Vec<_>>().join("\n");
        for (kind, text) in [(glow::VERTEX_SHADER, include_str!("shape.vert")), (glow::FRAGMENT_SHADER, include_str!("shape.frag"))] {
            let s = gl.create_shader(kind)?;
            gl.shader_source(s, &format!("#version 330 core\n#define VERTEX gl_VertexID\nuniform vec2 SIZE;\n{}", plain(text)));
            gl.compile_shader(s);
            if !gl.get_shader_compile_status(s) { return Err(gl.get_shader_info_log(s)) }
            gl.attach_shader(program, s);
        }
        gl.link_program(program);
        if !gl.get_program_link_status(program) { return Err(gl.get_program_info_log(program)) }
        gl.use_program(Some(program));
        gl.bind_vertex_array(Some(gl.create_vertex_array()?));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(gl.create_buffer()?));
        gl.buffer_data_size(glow::ARRAY_BUFFER, (MOST * size_of::<Shape>()) as i32, glow::STREAM_DRAW);
        for i in 0..4 {
            gl.enable_vertex_attrib_array(i);
            gl.vertex_attrib_pointer_f32(i, 4, glow::FLOAT, false, size_of::<Shape>() as i32, i as i32 * 16);
            gl.vertex_attrib_divisor(i, 1);
        }
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(gl.create_framebuffer()?));
        gl.enable(glow::BLEND);
        gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        let name = gl.get_parameter_string(glow::RENDERER);
        Ok(Gl { shapes: Shapes::default(), scale: gl.get_uniform_location(program, "SIZE"), name, size: (0, 0), picture: None, data: vec![], gl })
    }
}

impl Back for Gl {
    fn device(&self) -> String { self.name.clone() }
    fn size(&mut self, (w, h): (u32, u32)) {
        let gl = &self.gl;
        // SAFETY: as in open.
        unsafe {
            if let Some(p) = self.picture.take() { gl.delete_renderbuffer(p) }
            let p = gl.create_renderbuffer().expect("a picture");
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(p));
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, w as i32, h as i32);
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(p));
            assert_eq!(gl.check_framebuffer_status(glow::FRAMEBUFFER), glow::FRAMEBUFFER_COMPLETE);
            gl.viewport(0, 0, w as i32, h as i32);
            gl.uniform_2_f32(self.scale.as_ref(), w as f32, h as f32);
            self.picture = Some(p);
        }
        self.size = (w, h);
        self.data = vec![0; (w * h * 4) as usize];
    }
    fn draw(&mut self) -> &mut dyn Draw { &mut self.shapes }
    fn pixels(&mut self, into: &mut Vec<u8>) {
        let (gl, [r, g, b, a]) = (&self.gl, self.shapes.ground);
        // SAFETY: as in open. The bottom row of OpenGL is our top row, since nothing here turns the picture over, and it is read in the same order.
        unsafe {
            gl.clear_color(r, g, b, a);
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.buffer_sub_data_u8_slice(glow::ARRAY_BUFFER, 0, self.shapes.bytes());
            gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, self.shapes.all.len() as i32);
            gl.read_pixels(0, 0, self.size.0 as i32, self.size.1 as i32, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut self.data)));
        }
        into.clear();
        straight(&self.data, into);
    }
}
