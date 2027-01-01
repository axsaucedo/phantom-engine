//! How each backend of Skia is opened without a window.
use skia_safe::gpu;
use std::any::Any;

type Opened = Result<(Option<gpu::DirectContext>, String, Box<dyn Any>), String>;

pub fn context(how: &str) -> Opened {
    match how {
        "raster" => Ok((None, "processor".into(), Box::new(()))),
        #[cfg(all(target_os = "macos", feature = "metal"))]
        "metal" => metal(),
        #[cfg(feature = "vulkan")]
        "vulkan" => vulkan(),
        "gl" => gl(),
        _ => Err(format!("this build has no {how}")),
    }
}

#[cfg(all(target_os = "macos", feature = "metal"))]
fn metal() -> Opened {
    use objc2::rc::Retained;
    use objc2_metal::*;
    // Metal gives a program without a window no device unless this is linked.
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {}
    let device = MTLCreateSystemDefaultDevice().ok_or("no Metal")?;
    let queue = device.newCommandQueue().ok_or("no queue")?;
    // SAFETY: both live as long as what is handed back.
    let backend = unsafe { gpu::mtl::BackendContext::new(Retained::as_ptr(&device) as _, Retained::as_ptr(&queue) as _) };
    let card = gpu::direct_contexts::make_metal(&backend, None).ok_or("Skia takes no Metal")?;
    Ok((Some(card), device.name().to_string(), Box::new((device, queue))))
}

#[cfg(feature = "vulkan")]
fn vulkan() -> Opened {
    use ash::vk::{self, Handle};
    let say = |e: vk::Result| e.to_string();
    // SAFETY: plain calls with structs that live through them. Nothing is destroyed, since the program ends with them.
    unsafe {
        let entry = ash::Entry::load().map_err(|e| e.to_string())?;
        let app = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_1);
        // MoltenVK is only named to a program that says that it knows a Vulkan with gaps.
        let gaps = cfg!(target_os = "macos");
        let more = if gaps { vec![ash::khr::portability_enumeration::NAME.as_ptr()] } else { vec![] };
        let flags = if gaps { vk::InstanceCreateFlags::ENUMERATE_PORTABILITY_KHR } else { vk::InstanceCreateFlags::empty() };
        let instance = entry.create_instance(&vk::InstanceCreateInfo::default().application_info(&app).enabled_extension_names(&more).flags(flags), None).map_err(say)?;
        let card = *instance.enumerate_physical_devices().map_err(say)?.first().ok_or("no device for Vulkan")?;
        let name = instance.get_physical_device_properties(card).device_name_as_c_str().unwrap_or(c"?").to_string_lossy().into_owned();
        let family = instance.get_physical_device_queue_family_properties(card).iter().position(|q| q.queue_flags.contains(vk::QueueFlags::GRAPHICS)).ok_or("no queue")?;
        let queues = [vk::DeviceQueueCreateInfo::default().queue_family_index(family as u32).queue_priorities(&[1.0])];
        let more = if gaps { vec![ash::khr::portability_subset::NAME.as_ptr()] } else { vec![] };
        let device = instance.create_device(card, &vk::DeviceCreateInfo::default().queue_create_infos(&queues).enabled_extension_names(&more), None).map_err(say)?;
        let queue = device.get_device_queue(family as u32, 0);
        let find = |of: gpu::vk::GetProcOf| match of {
            gpu::vk::GetProcOf::Instance(i, n) => entry.get_instance_proc_addr(vk::Instance::from_raw(i as _), n).map_or(std::ptr::null(), |f| f as _),
            gpu::vk::GetProcOf::Device(d, n) => instance.get_device_proc_addr(vk::Device::from_raw(d as _), n).map_or(std::ptr::null(), |f| f as _),
        };
        let card = {
            let backend = gpu::vk::BackendContext::new_builder(instance.handle().as_raw() as _, card.as_raw() as _, device.handle().as_raw() as _, (queue.as_raw() as _, family), &find, Some(gpu::vk::Version::new(1, 1, 0))).build();
            gpu::direct_contexts::make_vulkan(&backend, None).ok_or("Skia takes no Vulkan")?
        };
        Ok((Some(card), name, Box::new((entry, instance, device))))
    }
}

/// The Mac's own OpenGL, which Apple has deprecated, in software or on the card as it likes.
#[cfg(target_os = "macos")]
fn gl() -> Opened {
    use std::ffi::c_void;
    use std::ptr::null_mut;
    #[link(name = "OpenGL", kind = "framework")]
    unsafe extern "C" {
        fn CGLChoosePixelFormat(wants: *const i32, out: *mut *mut c_void, n: *mut i32) -> i32;
        fn CGLCreateContext(format: *mut c_void, share: *mut c_void, out: *mut *mut c_void) -> i32;
        fn CGLSetCurrentContext(c: *mut c_void) -> i32;
    }
    // Accelerated, and OpenGL 3.2 or later.
    let wants = [73, 99, 0x3200, 0];
    let (mut format, mut context, mut n) = (null_mut(), null_mut(), 0);
    // SAFETY: the list ends with 0, and each call fills what it is given.
    let bad = unsafe { CGLChoosePixelFormat(wants.as_ptr(), &mut format, &mut n) != 0 || CGLCreateContext(format, null_mut(), &mut context) != 0 || CGLSetCurrentContext(context) != 0 };
    if bad { return Err("no OpenGL".into()) }
    finish(gpu::gl::Interface::new_native().ok_or("no functions of OpenGL")?, Box::new(()))
}

/// OpenGL through EGL without a window.
#[cfg(not(target_os = "macos"))]
fn gl() -> Opened {
    use std::ffi::{CString, c_char, c_void};
    use std::ptr::{null, null_mut};
    type P = *mut c_void;
    // SAFETY: the types are those of EGL's header, and each list ends with EGL_NONE, 0x3038.
    unsafe {
        let lib: &'static _ = Box::leak(Box::new(libloading::Library::new("libEGL.so.1").map_err(|e| e.to_string())?));
        macro_rules! get { ($n:literal, $t:ty) => { *lib.get::<$t>($n).map_err(|e| e.to_string())? } }
        let find = get!(b"eglGetProcAddress", extern "C" fn(*const c_char) -> *const c_void);
        let show = find(c"eglGetPlatformDisplayEXT".as_ptr());
        if show.is_null() { return Err("EGL opens nothing without a window".into()) }
        let show: extern "C" fn(u32, P, *const i32) -> P = std::mem::transmute(show);
        // Mesa without a window system.
        let display = show(0x31DD, null_mut(), null());
        if get!(b"eglInitialize", extern "C" fn(P, *mut i32, *mut i32) -> u32)(display, null_mut(), null_mut()) == 0 { return Err("EGL doesn't start".into()) }
        get!(b"eglBindAPI", extern "C" fn(u32) -> u32)(0x30A2);
        let context = get!(b"eglCreateContext", extern "C" fn(P, P, P, *const i32) -> P)(display, null_mut(), null_mut(), [0x3098, 3, 0x30FB, 3, 0x3038].as_ptr());
        if context.is_null() || get!(b"eglMakeCurrent", extern "C" fn(P, P, P, P) -> u32)(display, null_mut(), null_mut(), context) == 0 { return Err("EGL gives no context".into()) }
        let all = gpu::gl::Interface::new_load_with(|n| CString::new(n).map_or(null(), |n| find(n.as_ptr()))).ok_or("no functions of OpenGL")?;
        finish(all, Box::new(()))
    }
}

fn finish(all: gpu::gl::Interface, held: Box<dyn Any>) -> Opened {
    let card = gpu::direct_contexts::make_gl(all, None).ok_or("Skia takes no OpenGL")?;
    Ok((Some(card), "OpenGL".into(), held))
}
