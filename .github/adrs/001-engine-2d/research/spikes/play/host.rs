//! Who makes the scenes: a script in JavaScript inside this program, or a program in any language that prints them.
use serde_json::{Value, json};
use std::ffi::{CString, c_char, c_void};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};
use std::time::{Instant, SystemTime};

type Ref = *mut c_void;
type Call = extern "C" fn(Ref, Ref, Ref, usize, *const Ref, *mut Ref) -> Ref;
#[link(name = "JavaScriptCore", kind = "framework")]
unsafe extern "C" {
    fn JSGlobalContextCreate(class: Ref) -> Ref;
    fn JSGlobalContextRelease(c: Ref);
    fn JSContextGetGroup(c: Ref) -> Ref;
    /// Not in Apple's headers, but in the framework's list of names since many years.
    fn JSContextGroupSetExecutionTimeLimit(group: Ref, limit: f64, f: Ref, data: Ref);
    /// The same holds for this one: it tells of promises that failed and that nobody looks after.
    fn JSGlobalContextSetUnhandledRejectionCallback(c: Ref, f: Ref, e: *mut Ref);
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
    fn JSObjectSetProperty(c: Ref, o: Ref, name: Ref, v: Ref, a: u32, e: *mut Ref);
    fn JSObjectMakeFunctionWithCallback(c: Ref, name: Ref, f: Call) -> Ref;
}

struct Js(Ref);

fn words(s: &str) -> Ref {
    // SAFETY: the text ends with a zero, and the call copies it.
    unsafe { JSStringCreateWithUTF8CString(CString::new(s.replace('\0', "")).unwrap().as_ptr()) }
}

impl Js {
    fn new() -> Js {
        // SAFETY: a context of its own, with the native function that the prelude takes away from the global object.
        unsafe {
            let c = JSGlobalContextCreate(std::ptr::null_mut());
            JSContextGroupSetExecutionTimeLimit(JSContextGetGroup(c), 2.0, std::ptr::null_mut(), std::ptr::null_mut());
            let name = words("__native");
            JSObjectSetProperty(c, JSContextGetGlobalObject(c), name, JSObjectMakeFunctionWithCallback(c, name, native), 0, std::ptr::null_mut());
            JSGlobalContextSetUnhandledRejectionCallback(c, JSObjectMakeFunctionWithCallback(c, name, lost), std::ptr::null_mut());
            JSStringRelease(name);
            Js(c)
        }
    }
    fn text(c: Ref, v: Ref) -> String {
        // SAFETY: the buffer is as large as the string says it needs.
        unsafe {
            let s = JSValueToStringCopy(c, v, std::ptr::null_mut());
            if s.is_null() {
                return String::new();
            }
            let mut b = vec![0u8; JSStringGetMaximumUTF8CStringSize(s)];
            let n = JSStringGetUTF8CString(s, b.as_mut_ptr().cast(), b.len());
            JSStringRelease(s);
            b.truncate(n.saturating_sub(1));
            String::from_utf8_lossy(&b).into_owned()
        }
    }
    fn run(&self, code: &str, name: &str) -> Result<String, String> {
        // SAFETY: all of these are made and given back here.
        unsafe {
            let (s, u, mut e) = (words(code), words(name), std::ptr::null_mut());
            let v = JSEvaluateScript(self.0, s, std::ptr::null_mut(), u, 1, &mut e);
            JSStringRelease(s);
            JSStringRelease(u);
            if e.is_null() {
                return Ok(Js::text(self.0, v));
            }
            let said = Js::text(self.0, e);
            let o = JSValueToObject(self.0, e, std::ptr::null_mut());
            let get = |k: &str| {
                let k = words(k);
                let v = if o.is_null() { std::ptr::null_mut() } else { JSObjectGetProperty(self.0, o, k, std::ptr::null_mut()) };
                JSStringRelease(k);
                if v.is_null() { String::new() } else { Js::text(self.0, v) }
            };
            if said.is_empty() || said.starts_with("JavaScript execution terminated") {
                return Err("the script ran for 2 seconds without giving a frame, so it was stopped. Is there a loop without an end?".into());
            }
            // The place in the author's own file, also when a function of the prelude threw it.
            let own = get("stack").lines().find(|l| !l.contains("prelude.js") && l.contains(".js:")).map(|l| l.rsplit('/').next().unwrap_or(l).rsplit('@').next().unwrap_or(l).to_string());
            let place = own.unwrap_or_else(|| format!("line {}", get("line")));
            Err(format!("{said} ({place})"))
        }
    }
}

impl Drop for Js {
    fn drop(&mut self) {
        // SAFETY: made in new(), and nobody else has it.
        unsafe { JSGlobalContextRelease(self.0) }
    }
}

thread_local!(static FONT: std::cell::RefCell<std::collections::HashMap<u32, crate::ink::Font>> = Default::default());

extern "C" fn native(c: Ref, _: Ref, _: Ref, n: usize, args: *const Ref, _: *mut Ref) -> Ref {
    if n < 2 {
        // SAFETY: the context is the one that calls.
        return unsafe { JSValueMakeUndefined(c) };
    }
    // SAFETY: there are at least two of them, checked above.
    let (name, a) = unsafe { (Js::text(c, *args), Js::text(c, *args.add(1))) };
    let a: Vec<Value> = serde_json::from_str(&a).unwrap_or_default();
    let s = |i: usize| a.get(i).and_then(Value::as_str).unwrap_or("").to_string();
    let done: Result<Value, String> = match name.as_str() {
        "log" => { LOG.with(|l| l.borrow_mut().push(s(0))); Ok(Value::Null) }
        "read" => std::fs::read_to_string(s(0)).map(Value::from).map_err(|e| format!("{}: {e}", s(0))),
        // As a script of its own and not by eval, which would keep its names to itself.
        "load" => std::fs::read_to_string(s(0)).map_err(|e| format!("{}: {e}", s(0))).and_then(|code| std::mem::ManuallyDrop::new(Js(c)).run(&code, &s(0)).map(|_| Value::Null)),
        "write" => std::fs::write(s(0), s(1)).map(|_| Value::Null).map_err(|e| format!("{}: {e}", s(0))),
        "width" => FONT.with(|f| Ok(f.borrow_mut().entry(a.get(2).and_then(Value::as_f64).unwrap_or(450.0) as u32).or_insert_with(|| crate::ink::Font::new(a.get(2).and_then(Value::as_f64).unwrap_or(450.0) as f32)).width(&s(0), a.get(1).and_then(Value::as_f64).unwrap_or(24.0) as f32).into())),
        "exec" => {
            let w: Vec<String> = a.first().and_then(Value::as_array).into_iter().flatten().filter_map(|w| w.as_str().map(String::from)).collect();
            if w.is_empty() { Err("exec needs the words of a command".into()) } else { command(&w) }
        }
        _ => Err("no such function".into()),
    };
    let out = words(&match done { Ok(v) => json!({"ok": v}), Err(e) => json!({"error": e}) }.to_string());
    // SAFETY: the value takes the text over, and the string is given back.
    unsafe {
        let v = JSValueMakeString(c, out);
        JSStringRelease(out);
        v
    }
}
/// The picture stands while it runs, so it gets 3 seconds and is ended then, with all it has started.
fn command(w: &[String]) -> Result<Value, String> {
    let mut c = Command::new(&w[0]).args(&w[1..]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).process_group(0).spawn().map_err(|e| format!("{}: {e}", w[0]))?;
    let read = |mut r: Box<dyn std::io::Read + Send>| std::thread::spawn(move || { let mut b = vec![]; let _ = r.read_to_end(&mut b); String::from_utf8_lossy(&b).into_owned() });
    let (out, err) = (read(Box::new(c.stdout.take().unwrap())), read(Box::new(c.stderr.take().unwrap())));
    let until = Instant::now() + std::time::Duration::from_secs(3);
    while !out.is_finished() || !err.is_finished() {
        if Instant::now() > until {
            // SAFETY: the group is that of our own child, which is not reaped before this.
            unsafe { libc::kill(-(c.id() as i32), libc::SIGKILL) };
            let _ = c.wait();
            return Err(format!("{} ran for 3 seconds, and the picture stands while it runs, so it was ended", w[0]));
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    match c.wait() {
        Ok(s) if s.success() => Ok(out.join().unwrap_or_default().into()),
        _ => Err(format!("{} failed: {}", w[0], err.join().unwrap_or_default().trim())),
    }
}

/// A promise that failed: what it failed with, and where.
extern "C" fn lost(c: Ref, _: Ref, _: Ref, n: usize, args: *const Ref, _: *mut Ref) -> Ref {
    // SAFETY: the promise and its reason are handed over, and only read if both are there.
    unsafe {
        if n > 1 {
            let e = *args.add(1);
            let o = JSValueToObject(c, e, std::ptr::null_mut());
            let k = words("stack");
            let at = if o.is_null() { String::new() } else { Js::text(c, JSObjectGetProperty(c, o, k, std::ptr::null_mut())) };
            JSStringRelease(k);
            let place = at.lines().find(|l| !l.contains("prelude.js") && l.contains(".js:")).map_or(String::new(), |l| format!(" ({})", l.rsplit(['/', '@']).next().unwrap_or(l)));
            LOST.with(|l| *l.borrow_mut() = Some(format!("{}{place}, in a promise", Js::text(c, e))));
        }
        JSValueMakeUndefined(c)
    }
}
thread_local!(pub static LOST: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) });
thread_local!(pub static LOG: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) });

pub struct Script {
    file: String,
    js: Js,
    stamp: Option<SystemTime>,
    last: String,
    began: Option<f32>,
    seen: f32,
    broken: bool,
    /// The file was read anew, so what was wrong before no longer counts.
    pub fresh: bool,
}

impl Script {
    pub fn new(file: &str) -> Script {
        Script { file: file.into(), js: Js::new(), stamp: None, last: String::new(), began: None, seen: 0.0, broken: false, fresh: false }
    }

    /// One frame: the file anew if it was saved, then what the script does at this time, then the scene if it is another one.
    pub fn next(&mut self, now: f32) -> Option<Result<Value, String>> {
        let stamp = std::fs::metadata(&self.file).and_then(|m| m.modified()).ok();
        let mut run = || -> Result<Option<Value>, String> {
            if self.began.is_none() || (stamp.is_some() && stamp != self.stamp) {
                (self.stamp, self.js, self.began, self.seen, self.broken) = (stamp, Js::new(), Some(now), now, false);
                // Also the same scene as before is told, since a mistake may stand over it.
                self.last.clear();
                self.fresh = true;
                self.js.run(include_str!("prelude.js"), "prelude.js")?;
                let code = std::fs::read_to_string(&self.file).map_err(|e| format!("{}: {e}", self.file))?;
                self.js.run(&code, &self.file)?;
            }
            if self.broken {
                return Ok(None);
            }
            self.js.run(&format!("__frame({}, {})", now - self.began.unwrap_or(now), now - self.seen), "frame.js")?;
            self.seen = now;
            let s = self.js.run("__scene()", "frame.js")?;
            if s == self.last {
                return Ok(None);
            }
            let v = serde_json::from_str(&s).map_err(|e| format!("the scene is no JSON: {e}"))?;
            self.last = s;
            Ok(Some(v))
        };
        let got = run().transpose();
        // A mistake is said once, and the script rests until it is saved again.
        self.broken |= matches!(got, Some(Err(_)));
        got
    }
    pub fn tell(&mut self, e: &Value) -> Result<(), String> {
        if self.broken {
            return Ok(());
        }
        self.js.run(&format!("__event({})", json!(e.to_string())), "event.js").map(|_| ())
    }
    /// In how many seconds it wants to be asked again. None if only when something happens.
    pub fn wants(&self) -> Option<f32> {
        if self.broken { return None }
        self.js.run("__busy()", "frame.js").ok()?.parse().ok().filter(|t| *t >= 0.0)
    }
}

const ENDED: &str = "the program has ended.";

pub struct Program {
    child: Child,
    heard: Receiver<Result<Value, String>>,
    tell: SyncSender<String>,
    since: Instant,
    any: bool,
}

impl Program {
    pub fn new(words: &[String]) -> Result<Program, String> {
        let (send, heard) = sync_channel(4);
        let (tell, told) = sync_channel::<String>(1000);
        let mut child = Command::new(&words[0]).args(&words[1..]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).process_group(0).spawn().map_err(|e| format!("{} does not start: {e}", words[0]))?;
        let (out, err, mut input) = (child.stdout.take().unwrap(), child.stderr.take().unwrap(), child.stdin.take().unwrap());
        std::thread::spawn(move || told.iter().all(|e| writeln!(input, "{e}").is_ok()));
        std::thread::spawn(move || {
            let said = std::thread::spawn(move || {
                let all: Vec<String> = BufReader::new(err).lines().map_while(Result::ok).collect();
                all[all.len().saturating_sub(6)..].join("\n")
            });
            for (n, line) in BufReader::new(out).split(b'\n').map_while(Result::ok).enumerate().filter(|l| !l.1.trim_ascii().is_empty()) {
                let v = serde_json::from_slice(&line).map_err(|e| format!("line {} that the program printed is not JSON: {e}: {}", n + 1, String::from_utf8_lossy(&line).chars().take(80).collect::<String>()));
                if send.send(v).is_err() { return }
            }
            let said = said.join().unwrap_or_default();
            let _ = send.send(Err(format!("{ENDED} {said}")));
        });
        Ok(Program { child, heard, tell, since: Instant::now(), any: false })
    }
    pub fn next(&mut self) -> Option<Result<Value, String>> {
        match self.heard.try_recv() {
            // One that ends without a word after a scene leaves it standing.
            Ok(Err(e)) if self.any && e.trim() == ENDED => None,
            Ok(v) => { self.any = true; Some(v) }
            Err(_) if !self.any && self.since.elapsed().as_secs() >= 5 => { self.any = true; Some(Err("no scene came in 5 seconds. A program prints one at the start, ends the line and flushes".into())) }
            Err(_) => None,
        }
    }
    pub fn tell(&mut self, e: &Value) -> Result<(), String> {
        match self.tell.try_send(e.to_string()) {
            Err(TrySendError::Full(_)) => Err("the program does not read its input, and 1000 events wait for it".into()),
            _ => Ok(()),
        }
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        // SAFETY: the group is that of our own child, which is not reaped before this.
        unsafe { libc::kill(-(self.child.id() as i32), libc::SIGKILL) };
        let _ = self.child.wait();
    }
}
