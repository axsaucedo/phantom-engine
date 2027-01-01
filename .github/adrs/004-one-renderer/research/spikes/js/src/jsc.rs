//! JavaScriptCore by its functions in C, as src/host.rs has it. On Linux it is the one of WebKitGTK, which has the same functions.
use crate::{LARGE, LONG, LOST, memory, native};
use std::cell::Cell;
use std::ffi::{CStr, CString, c_char, c_void};
use std::time::Instant;

pub const NAME: &str = "JavaScriptCore";
type Ref = *mut c_void;
type Call = extern "C" fn(Ref, Ref, Ref, usize, *const Ref, *mut Ref) -> Ref;
#[cfg_attr(target_os = "macos", link(name = "JavaScriptCore", kind = "framework"))]
#[cfg_attr(not(target_os = "macos"), link(name = "javascriptcoregtk-6.0"))]
unsafe extern "C" {
    fn JSGlobalContextCreate(class: Ref) -> Ref;
    fn JSGlobalContextRelease(c: Ref);
    fn JSContextGetGroup(c: Ref) -> Ref;
    fn JSContextGetGlobalObject(c: Ref) -> Ref;
    fn JSEvaluateScript(c: Ref, s: Ref, this: Ref, url: Ref, line: i32, e: *mut Ref) -> Ref;
    fn JSStringCreateWithUTF8CString(s: *const c_char) -> Ref;
    fn JSStringRelease(s: Ref);
    fn JSStringGetMaximumUTF8CStringSize(s: Ref) -> usize;
    fn JSStringGetUTF8CString(s: Ref, b: *mut c_char, n: usize) -> usize;
    fn JSValueToStringCopy(c: Ref, v: Ref, e: *mut Ref) -> Ref;
    fn JSValueMakeString(c: Ref, s: Ref) -> Ref;
    fn JSValueMakeUndefined(c: Ref) -> Ref;
    fn JSValueToObject(c: Ref, v: Ref, e: *mut Ref) -> Ref;
    fn JSObjectGetProperty(c: Ref, o: Ref, name: Ref, e: *mut Ref) -> Ref;
    fn JSObjectGetTypedArrayBytesPtr(c: Ref, o: Ref, e: *mut Ref) -> *const f64;
    fn JSObjectSetProperty(c: Ref, o: Ref, name: Ref, v: Ref, a: u32, e: *mut Ref);
    fn JSObjectMakeFunctionWithCallback(c: Ref, name: Ref, f: Call) -> Ref;
    fn JSGarbageCollect(c: Ref);
}

/// The 3 that stand in no header. They are looked up, so that it can be said which of them a system has.
fn hidden(name: &CStr) -> Option<Ref> {
    // SAFETY: only looks a name up among what is loaded.
    let f = unsafe { libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr()) };
    if f.is_null() { eprintln!("this JavaScriptCore has no {}", name.to_string_lossy()); None } else { Some(f) }
}
type Limit = extern "C" fn(Ref, f64, extern "C" fn(Ref, Ref) -> bool, Ref);
type Reject = extern "C" fn(Ref, Ref, *mut Ref);

thread_local! {
    static BEGAN: Cell<Option<Instant>> = const { Cell::new(None) };
    static STOPPED: Cell<Option<&'static str>> = const { Cell::new(None) };
}

extern "C" fn too_much(c: Ref, _: Ref) -> bool {
    limit(c);
    let why = if BEGAN.get().is_some_and(|b| b.elapsed() > LONG) { Some("2 seconds") } else if memory() > LARGE as u64 { Some("1 GB") } else { None };
    if why.is_some() { STOPPED.set(why) }
    why.is_some()
}
fn limit(c: Ref) {
    // SAFETY: the function has had this form in WebKit since many years, and the context is alive.
    if let Some(f) = hidden(c"JSContextGroupSetExecutionTimeLimit") { unsafe { std::mem::transmute::<Ref, Limit>(f)(JSContextGetGroup(c), 0.05, too_much, std::ptr::null_mut()) } }
}

fn string(s: &str) -> Ref {
    // SAFETY: the text ends with a zero, and the call copies it.
    unsafe { JSStringCreateWithUTF8CString(CString::new(s.replace('\0', "")).unwrap().as_ptr()) }
}
fn text(c: Ref, v: Ref) -> String {
    // SAFETY: the buffer is as large as the string says it needs.
    unsafe {
        let s = JSValueToStringCopy(c, v, std::ptr::null_mut());
        if s.is_null() { return String::new() }
        let mut b = vec![0u8; JSStringGetMaximumUTF8CStringSize(s)];
        let n = JSStringGetUTF8CString(s, b.as_mut_ptr().cast(), b.len());
        JSStringRelease(s);
        b.truncate(n.saturating_sub(1));
        String::from_utf8_lossy(&b).into_owned()
    }
}
fn get(c: Ref, o: Ref, k: &str) -> Ref {
    // SAFETY: the object is asked only if there is one.
    unsafe {
        let (o, k) = (JSValueToObject(c, o, std::ptr::null_mut()), string(k));
        let v = if o.is_null() { JSValueMakeUndefined(c) } else { JSObjectGetProperty(c, o, k, std::ptr::null_mut()) };
        JSStringRelease(k);
        v
    }
}
fn eval(c: Ref, code: &str, name: &str) -> Result<String, String> {
    // SAFETY: all of these are made and given back here.
    unsafe {
        let (s, u, mut e) = (string(code), string(name), std::ptr::null_mut());
        let v = JSEvaluateScript(c, s, std::ptr::null_mut(), u, 1, &mut e);
        JSStringRelease(s);
        JSStringRelease(u);
        if e.is_null() { Ok(text(c, v)) } else { Err(format!("{} | line {} | {}", text(c, e), text(c, get(c, e, "line")), text(c, get(c, e, "stack")))) }
    }
}
extern "C" fn call(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, _: *mut Ref) -> Ref {
    // SAFETY: there are as many values as it says, and the new one belongs to the context that calls.
    unsafe {
        if n < 2 { return JSValueMakeUndefined(c) }
        let s = string(&native(&text(c, *a), &text(c, *a.add(1)), &mut |code, name| eval(c, code, name)));
        let v = JSValueMakeString(c, s);
        JSStringRelease(s);
        v
    }
}
extern "C" fn promise(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, _: *mut Ref) -> Ref {
    // SAFETY: as above.
    unsafe {
        if n > 1 { let t = text(c, *a.add(1)); LOST.with(|l| *l.borrow_mut() = Some(t)) }
        JSValueMakeUndefined(c)
    }
}

pub struct Js(Ref);
impl Js {
    pub fn new() -> Js {
        STOPPED.set(None);
        // SAFETY: a context of its own, with 2 functions of ours.
        unsafe {
            let c = JSGlobalContextCreate(std::ptr::null_mut());
            limit(c);
            let (name, no) = (string("__native"), std::ptr::null_mut());
            JSObjectSetProperty(c, JSContextGetGlobalObject(c), name, JSObjectMakeFunctionWithCallback(c, name, call), 0, no);
            if let Some(f) = hidden(c"JSGlobalContextSetUnhandledRejectionCallback") { std::mem::transmute::<Ref, Reject>(f)(c, JSObjectMakeFunctionWithCallback(c, name, promise), no) }
            JSStringRelease(name);
            Js(c)
        }
    }
    pub fn run(&self, code: &str, name: &str) -> Result<String, String> {
        BEGAN.set(Some(Instant::now()));
        let got = eval(self.0, code, name);
        STOPPED.get().map_or(got, |w| Err(w.into()))
    }
    pub fn numbers(&self, name: &str, n: usize) -> Vec<f64> {
        // SAFETY: the script of the repository has an array of doubles under this name, with room for so many.
        unsafe { std::slice::from_raw_parts(JSObjectGetTypedArrayBytesPtr(self.0, get(self.0, JSContextGetGlobalObject(self.0), name), std::ptr::null_mut()), n).to_vec() }
    }
    pub fn tidy(&self) {
        // SAFETY: the context is alive, and nothing runs in it now.
        unsafe { match hidden(c"JSSynchronousGarbageCollectForDebugging") { Some(f) => std::mem::transmute::<Ref, extern "C" fn(Ref)>(f)(self.0), None => JSGarbageCollect(self.0) } }
    }
}
impl Drop for Js {
    // SAFETY: made in new(), and nobody else has it.
    fn drop(&mut self) { unsafe { JSGlobalContextRelease(self.0) } }
}
