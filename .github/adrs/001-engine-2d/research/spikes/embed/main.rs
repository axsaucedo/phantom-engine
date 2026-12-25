//! The same work in JavaScript (macOS) and Lua (LuaJIT): move N nodes and hand the scene over as JSON, which the engine then reads.
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::time::Instant;
type P = *mut c_void;

#[cfg(feature = "js")]
mod lang {
    use super::*;
    unsafe extern "C" {
        fn JSGlobalContextCreate(c: P) -> P;
        fn JSEvaluateScript(c: P, s: P, t: P, u: P, l: i32, e: *mut P) -> P;
        fn JSStringCreateWithUTF8CString(s: *const c_char) -> P;
        fn JSStringRelease(s: P);
        fn JSStringGetMaximumUTF8CStringSize(s: P) -> usize;
        fn JSStringGetUTF8CString(s: P, b: *mut c_char, n: usize) -> usize;
        fn JSValueToStringCopy(c: P, v: P, e: *mut P) -> P;
    }
    pub struct Vm(P);
    impl Vm {
        pub fn new() -> Vm { Vm(unsafe { JSGlobalContextCreate(std::ptr::null_mut()) }) }
        pub fn run(&self, code: &str) -> String {
            unsafe {
                let s = JSStringCreateWithUTF8CString(CString::new(code).unwrap().as_ptr());
                let mut e = std::ptr::null_mut();
                let v = JSEvaluateScript(self.0, s, std::ptr::null_mut(), std::ptr::null_mut(), 1, &mut e);
                JSStringRelease(s);
                let t = JSValueToStringCopy(self.0, if e.is_null() { v } else { e }, std::ptr::null_mut());
                let mut b = vec![0u8; JSStringGetMaximumUTF8CStringSize(t)];
                let n = JSStringGetUTF8CString(t, b.as_mut_ptr().cast(), b.len());
                JSStringRelease(t);
                b.truncate(n - 1);
                String::from_utf8(b).unwrap()
            }
        }
    }
    pub const WORK: &str = include_str!("work.js");
    pub fn give(call: &str) -> String { call.into() }
    pub fn set(n: usize) -> String { format!("var N = {n}") }
}
#[cfg(feature = "lua")]
mod lang {
    use super::*;
    unsafe extern "C" {
        fn luaL_newstate() -> P;
        fn luaL_openlibs(l: P);
        fn luaL_loadstring(l: P, s: *const c_char) -> c_int;
        fn lua_pcall(l: P, n: c_int, r: c_int, f: c_int) -> c_int;
        fn lua_tolstring(l: P, i: c_int, n: *mut usize) -> *const c_char;
        fn lua_settop(l: P, i: c_int);
    }
    pub struct Vm(P);
    impl Vm {
        pub fn new() -> Vm { unsafe { let l = luaL_newstate(); luaL_openlibs(l); Vm(l) } }
        pub fn run(&self, code: &str) -> String {
            unsafe {
                let s = CString::new(code).unwrap();
                let _ = luaL_loadstring(self.0, s.as_ptr()) != 0 || lua_pcall(self.0, 0, 1, 0) != 0;
                let p = lua_tolstring(self.0, -1, std::ptr::null_mut());
                let out = if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() };
                lua_settop(self.0, 0);
                out
            }
        }
    }
    pub const WORK: &str = include_str!("work.lua");
    pub fn give(call: &str) -> String { format!("return {call}") }
    pub fn set(n: usize) -> String { format!("N = {n}") }
}

fn main() {
    let a = Instant::now();
    let vm = lang::Vm::new();
    vm.run("1");
    let start = a.elapsed().as_secs_f32() * 1e3;
    for n in [100, 1000, 5000] {
        let vm = lang::Vm::new();
        vm.run(&lang::set(n));
        let said = vm.run(lang::WORK);
        assert!(!said.contains("rror"), "{said}");
        let (mut own, mut step, mut read) = (vec![], vec![], vec![]);
        for f in 0..180 {
            let a = Instant::now();
            vm.run(&lang::give(&format!("step({})", f as f32 / 60.0)));
            let b = Instant::now();
            let s = vm.run(&lang::give(&format!("frame({})", f as f32 / 60.0)));
            let c = Instant::now();
            let v: serde_json::Value = serde_json::from_str(&s).unwrap_or_else(|e| panic!("{e}: {}", &s[..s.len().min(200)]));
            assert_eq!(v["children"].as_array().unwrap().len(), n);
            step.push((b - a).as_secs_f32() * 1e3);
            own.push((c - b).as_secs_f32() * 1e3);
            read.push(c.elapsed().as_secs_f32() * 1e3);
        }
        let mid = |v: &mut Vec<f32>| { v.drain(..60); v.sort_by(f32::total_cmp); (v[v.len() / 2], v[v.len() * 95 / 100]) };
        let (s, o, r) = (mid(&mut step), mid(&mut own), mid(&mut read));
        println!("{n:5} nodes: moving them {:.2} ms, moving them and the JSON {:.2} (95% {:.2}), reading it in Rust {:.2}", s.0, o.0, o.1, r.0);
    }
    println!("start-up {start:.1} ms");
}
