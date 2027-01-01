//! V8, by the crate v8 of Deno, which brings it built.
use crate::{LARGE, LONG, LOST, native};
use std::cell::RefCell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, Once, OnceLock};
use std::time::{Duration, Instant};

pub const NAME: &str = "V8";

pub struct Js { c: v8::Global<v8::Context>, i: RefCell<v8::OwnedIsolate>, watch: Arc<Watch> }

/// Nobody asks us while a script runs, so a thread of its own looks at the clock.
struct Watch {
    /// When the script has to be done. 0 while none runs, 1 when all is over.
    until: AtomicU64,
    stopped: AtomicBool,
    full: AtomicBool,
    i: v8::IsolateHandle,
}

fn ms() -> u64 {
    static ZERO: OnceLock<Instant> = OnceLock::new();
    ZERO.get_or_init(Instant::now).elapsed().as_millis() as u64 + 2
}

fn eval(scope: &mut v8::PinScope, code: &str, name: &str) -> Result<String, String> {
    v8::tc_scope!(let t, scope);
    let (code, name) = (v8::String::new(t, code).ok_or("too long")?, v8::String::new(t, name).unwrap());
    let from = v8::ScriptOrigin::new(t, name.into(), 0, 0, false, 0, None, false, false, false, None);
    let got = v8::Script::compile(t, code, Some(&from)).and_then(|s| s.run(t));
    if let Some(v) = got { return Ok(v.to_rust_string_lossy(t)) }
    let e = t.exception().map_or("stopped".into(), |e| e.to_rust_string_lossy(t));
    let line = t.message().and_then(|m| m.get_line_number(t)).unwrap_or(0);
    let stack = t.stack_trace().map_or(String::new(), |s| s.to_rust_string_lossy(t));
    Err(format!("{e} | line {line} | {stack}"))
}

fn call(scope: &mut v8::PinScope, a: v8::FunctionCallbackArguments, mut r: v8::ReturnValue) {
    let (name, a) = (a.get(0).to_rust_string_lossy(scope), a.get(1).to_rust_string_lossy(scope));
    let said = native(&name, &a, &mut |code, name| eval(scope, code, name));
    r.set(v8::String::new(scope, &said).unwrap().into());
}

unsafe extern "C" fn promise(m: v8::PromiseRejectMessage) {
    v8::callback_scope!(unsafe scope, &m);
    let t = if m.get_event() == v8::PromiseRejectEvent::PromiseRejectWithNoHandler { m.get_value().map(|v| v.to_rust_string_lossy(scope)) } else { None };
    LOST.with(|l| *l.borrow_mut() = t);
}

/// V8 ends the whole program at its limit. So it gets some more room, and the script is stopped.
unsafe extern "C" fn full(w: *mut c_void, now: usize, _: usize) -> usize {
    // SAFETY: the watch lives as long as the isolate.
    let w = unsafe { &*(w as *const Watch) };
    w.full.store(true, SeqCst);
    w.i.terminate_execution();
    now + (256 << 20)
}

impl Js {
    pub fn new() -> Js {
        static ONCE: Once = Once::new();
        ONCE.call_once(|| {
            if let Ok(f) = std::env::var("V8_FLAGS") { v8::V8::set_flags_from_string(&f) }
            v8::V8::initialize_platform(v8::new_default_platform(0, false).make_shared());
            v8::V8::initialize();
        });
        let mut i = v8::Isolate::new(v8::CreateParams::default().heap_limits(0, LARGE));
        i.set_promise_reject_callback(promise);
        let watch = Arc::new(Watch { until: AtomicU64::new(0), stopped: AtomicBool::new(false), full: AtomicBool::new(false), i: i.thread_safe_handle() });
        i.add_near_heap_limit_callback(full, Arc::as_ptr(&watch) as *mut c_void);
        let w = watch.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_millis(50));
            match w.until.load(SeqCst) {
                1 => return,
                t if t > 1 && ms() > t => { w.stopped.store(true, SeqCst); w.i.terminate_execution(); }
                _ => {}
            }
        });
        let c = {
            v8::scope!(let scope, &mut i);
            let c = v8::Context::new(scope, Default::default());
            let scope = &mut v8::ContextScope::new(scope, c);
            let (k, f) = (v8::String::new(scope, "__native").unwrap(), v8::Function::new(scope, call).unwrap());
            c.global(scope).set(scope, k.into(), f.into());
            v8::Global::new(scope, c)
        };
        Js { c, i: RefCell::new(i), watch }
    }
    pub fn run(&self, code: &str, name: &str) -> Result<String, String> {
        self.watch.until.store(ms() + LONG.as_millis() as u64, SeqCst);
        let i = &mut *self.i.borrow_mut();
        let got = {
            v8::scope!(let scope, i);
            let c = v8::Local::new(scope, &self.c);
            let scope = &mut v8::ContextScope::new(scope, c);
            eval(scope, code, name)
        };
        i.perform_microtask_checkpoint();
        self.watch.until.store(0, SeqCst);
        if self.watch.full.load(SeqCst) { Err("1 GB".into()) } else if self.watch.stopped.load(SeqCst) { Err("2 seconds".into()) } else { got }
    }
    pub fn numbers(&self, name: &str, n: usize) -> Vec<f64> {
        let i = &mut *self.i.borrow_mut();
        v8::scope!(let scope, i);
        let c = v8::Local::new(scope, &self.c);
        let scope = &mut v8::ContextScope::new(scope, c);
        let k = v8::String::new(scope, name).unwrap();
        let a = v8::Local::<v8::Float64Array>::try_from(c.global(scope).get(scope, k.into()).unwrap()).unwrap();
        let mut v = vec![0f64; n];
        // SAFETY: the same memory as bytes.
        a.copy_contents(unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr().cast(), n * 8) });
        v
    }
    pub fn tidy(&self) { self.i.borrow_mut().low_memory_notification() }
}

impl Drop for Js {
    fn drop(&mut self) { self.watch.until.store(1, SeqCst) }
}
