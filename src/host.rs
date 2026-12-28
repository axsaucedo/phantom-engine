//! Who makes the scenes: a script in JavaScript inside this program, or a program in any language that prints them. Also the commands that a script runs.
use serde_json::{Map, Value, json};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::ffi::{CString, c_char, c_void};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, SyncSender, TrySendError, channel, sync_channel};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

type Ref = *mut c_void;
type Call = extern "C" fn(Ref, Ref, Ref, usize, *const Ref, *mut Ref) -> Ref;
#[link(name = "JavaScriptCore", kind = "framework")]
unsafe extern "C" {
    fn JSGlobalContextCreate(class: Ref) -> Ref;
    fn JSGlobalContextRelease(c: Ref);
    /// Not in the headers either. The one that is there only asks for it, and it never comes while a test runs without a pause.
    fn JSSynchronousGarbageCollectForDebugging(c: Ref);
    fn JSContextGetGroup(c: Ref) -> Ref;
    /// Not in Apple's headers, but in the framework's list of names since many years.
    fn JSContextGroupSetExecutionTimeLimit(group: Ref, limit: f64, f: extern "C" fn(Ref, Ref) -> bool, data: Ref);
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
    fn JSValueGetTypedArrayType(c: Ref, v: Ref, e: *mut Ref) -> i32;
    fn JSObjectGetTypedArrayLength(c: Ref, o: Ref, e: *mut Ref) -> usize;
    fn JSObjectGetTypedArrayBytesPtr(c: Ref, o: Ref, e: *mut Ref) -> *const f64;
    fn JSObjectSetProperty(c: Ref, o: Ref, name: Ref, v: Ref, a: u32, e: *mut Ref);
    fn JSObjectMakeFunctionWithCallback(c: Ref, name: Ref, f: Call) -> Ref;
}

/// A script gets so many seconds of the processor at a time, and may take so much memory in all.
const LONG: f64 = 2.0;
/// How often that is looked at, in seconds.
const LOOK: f64 = 0.05;
const LARGE: u64 = 1 << 30;
/// The most that a program may print in one line, and a command in all.
const LINE: u64 = 64 << 20;

/// What was started is ended with this program, however that ends, so its groups are kept where a signal can find them.
static GROUPS: [AtomicI32; 16] = [const { AtomicI32::new(0) }; 16];

/// Ends all that was started. Safe in the handler of a signal.
pub fn end_all() {
    for g in &GROUPS {
        let g = g.swap(0, Ordering::Relaxed);
        // SAFETY: the groups are those of our own children, taken out of the list before they are reaped.
        if g > 0 { unsafe { libc::kill(-g, libc::SIGKILL) }; }
    }
}

fn start(words: &[String], input: Stdio) -> Result<Child, String> {
    let c = Command::new(&words[0]).args(&words[1..]).env_remove("JSC_usePollingTraps").stdin(input).stdout(Stdio::piped()).stderr(Stdio::piped()).process_group(0).spawn().map_err(|e| format!("{} does not start: {e}", words[0]))?;
    let id = c.id() as i32;
    if !GROUPS.iter().any(|g| g.compare_exchange(0, id, Ordering::Relaxed, Ordering::Relaxed).is_ok()) { eprintln!("too many programs run at once") }
    Ok(c)
}

fn finish(c: &mut Child) -> Option<std::process::ExitStatus> {
    let id = c.id() as i32;
    // What it left running goes too, before its number can be another's.
    // SAFETY: the group is that of our own child, which is not reaped before this.
    unsafe { libc::kill(-id, libc::SIGKILL) };
    let done = c.wait().ok();
    GROUPS.iter().for_each(|g| { let _ = g.compare_exchange(id, 0, Ordering::Relaxed, Ordering::Relaxed); });
    done
}

static HERE: OnceLock<String> = OnceLock::new();
/// The script itself, with its whole name.
static OWN: OnceLock<String> = OnceLock::new();
/// The folder of the script, or that where a program was started.
pub fn here() -> &'static str {
    HERE.get_or_init(|| std::env::current_dir().map_or(".".into(), |d| d.display().to_string()))
}

/// A file as a scene and load() name it: from the folder of the script.
pub fn beside(file: &str) -> String {
    if file.starts_with('/') { file.into() } else { format!("{}/{file}", here()) }
}

thread_local! {
    static LOST: RefCell<Option<String>> = const { RefCell::new(None) };
    /// The code that the application wants to end with.
    pub static QUIT: Cell<Option<i32>> = const { Cell::new(None) };
    pub static LOG: RefCell<Vec<String>> = const { RefCell::new(vec![]) };
    /// When the script that runs began, by the clock of the processor, and why it was stopped if it was.
    static BEGAN: Cell<f64> = const { Cell::new(0.0) };
    static STOPPED: Cell<Option<&'static str>> = const { Cell::new(None) };
    /// What files and commands said the last time, to see when there is news from outside.
    static SAID: RefCell<HashMap<String, u64>> = RefCell::new(HashMap::new());
    static NEWS: Cell<bool> = const { Cell::new(false) };
    /// Files that the script looks at: how each was, and whether it waits for it with onFile.
    static FILES: RefCell<HashMap<String, (Stamp, bool)>> = RefCell::new(HashMap::new());
    /// Folders that the script waits for, each with what was in it.
    static FOLDERS: RefCell<HashMap<String, Option<Names>>> = RefCell::new(HashMap::new());
    static JOBS: RefCell<Jobs> = RefCell::new(Jobs::new());
    static ARGS: RefCell<Vec<String>> = const { RefCell::new(vec![]) };
}

type Stamp = Option<(i64, i64, u64, u64)>;
fn stamp(file: &str) -> Stamp {
    std::fs::metadata(file).ok().map(|m| (m.mtime(), m.mtime_nsec(), m.size(), m.ino()))
}

/// What is in a folder, by name, but for what is hidden. None if there is no such folder.
type Names = Vec<(String, Stamp)>;
fn names(folder: &str) -> Option<Names> {
    let mut all: Names = std::fs::read_dir(folder).ok()?.flatten().map(|f| f.file_name().to_string_lossy().into_owned()).filter(|n| !n.starts_with('.')).map(|n| { let s = stamp(&format!("{folder}/{n}")); (n, s) }).collect();
    all.sort();
    Some(all)
}

/// The script wrote this file itself, which is no news to it.
fn own(file: &str) {
    let Ok(full) = std::fs::canonicalize(file) else { return };
    let Some(name) = full.file_name().map(|n| n.to_string_lossy().into_owned()).filter(|n| !n.starts_with('.')) else { return };
    FOLDERS.with(|f| for (folder, all) in f.borrow_mut().iter_mut() {
        let Some(all) = all.as_mut().filter(|_| std::fs::canonicalize(folder).is_ok_and(|f| Some(f.as_path()) == full.parent())) else { continue };
        all.retain(|n| n.0 != name);
        all.push((name.clone(), stamp(file)));
        all.sort();
    });
}

/// A mistake in a promise that nobody looked after.
pub fn lost() -> Option<String> {
    LOST.with(|l| l.borrow_mut().take())
}

/// Whether something came from outside since this was asked last: a file or a command says something new.
pub fn news() -> bool {
    NEWS.with(|n| n.replace(false))
}

/// What something said. If it is not what it said before, there is news. Gives back whether it is new here, also for the first time.
fn heard(what: String, said: &str) -> bool {
    let mut h = DefaultHasher::new();
    said.hash(&mut h);
    let h = h.finish();
    let old = SAID.with(|s| s.borrow_mut().insert(what, h));
    if old.is_some_and(|old| old != h) { NEWS.set(true) }
    old != Some(h)
}

// JavaScript.

struct Js(Ref);

fn words(s: &str) -> Ref {
    // SAFETY: the text ends with a zero, and the call copies it.
    unsafe { JSStringCreateWithUTF8CString(CString::new(s.replace('\0', "")).unwrap().as_ptr()) }
}

/// Seconds that this thread has worked. Waiting does not count, so a busy Mac stops no script.
fn worked() -> f64 {
    // SAFETY: fills a struct of its own.
    unsafe {
        let mut t: libc::timespec = std::mem::zeroed();
        libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t);
        t.tv_sec as f64 + t.tv_nsec as f64 / 1e9
    }
}

/// The memory of this program.
fn memory() -> u64 {
    // SAFETY: fills a struct of its own, of the version that is asked for.
    unsafe {
        let mut r: libc::rusage_info_v4 = std::mem::zeroed();
        libc::proc_pid_rusage(libc::getpid(), libc::RUSAGE_INFO_V4, (&raw mut r).cast());
        r.ri_phys_footprint
    }
}

/// Asked now and then while a script runs: whether it has to stop.
extern "C" fn too_much(c: Ref, _: Ref) -> bool {
    // JavaScriptCore asks once for each limit that is set.
    // SAFETY: the context is the one that runs, and this very call is where a new limit may be set.
    unsafe { JSContextGroupSetExecutionTimeLimit(JSContextGetGroup(c), LOOK, too_much, std::ptr::null_mut()) };
    let why = if worked() - BEGAN.get() > LONG { Some("the script ran for 2 seconds without giving a frame, so it was stopped. Is there a loop without an end?") } else if memory() > LARGE + BASE.load(Ordering::Relaxed) { Some(FULL) } else { None };
    if why.is_some() { STOPPED.set(why) }
    why.is_some()
}
const FULL: &str = "the script filled 1 GB of memory, so it was stopped. Is there a list that grows without end?";
static BASE: AtomicU64 = AtomicU64::new(0);
/// When the script that runs now began, in milliseconds of all threads, and one more. 0 while none runs.
static RUNS: AtomicU64 = AtomicU64::new(0);
fn spent() -> u64 {
    // SAFETY: fills a struct of its own.
    unsafe {
        let mut t: libc::timespec = std::mem::zeroed();
        libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, &mut t);
        t.tv_sec as u64 * 1000 + t.tv_nsec as u64 / 1_000_000
    }
}

/// JavaScriptCore asks nobody while it works in one of its own functions, such as a join of something huge. What it cannot stop ends the program,
/// with the terminal given back and the reason said, before it takes the memory of the whole Mac.
fn look_after() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| { std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_millis(250));
        let began = RUNS.load(Ordering::Relaxed);
        if began == 0 { continue }
        let why = if memory() > 2 * LARGE + BASE.load(Ordering::Relaxed) { "the script filled 2 GB of memory and could not be stopped, so e2d ended. Is a single call given too much to do?" }
            else if spent() + 1 - began > 10_000 { "the script ran for 10 seconds and could not be stopped, so e2d ended. Is a single call given too much to do?" }
            else if crate::pane::over() { "" } else { continue };
        crate::pane::leave();
        end_all();
        if !why.is_empty() { println!("wrong: {why}") }
        let _ = std::io::stdout().flush();
        // SAFETY: ends the process at once. The thread of the script would never come to an end of its own.
        unsafe { libc::_exit(1) }
    }); });
}

impl Js {
    fn new() -> Js {
        STOPPED.set(None);
        BASE.store(memory(), Ordering::Relaxed);
        look_after();
        // SAFETY: a context of its own, with the native function that the prelude takes away from the global object.
        unsafe {
            let c = JSGlobalContextCreate(std::ptr::null_mut());
            JSContextGroupSetExecutionTimeLimit(JSContextGetGroup(c), LOOK, too_much, std::ptr::null_mut());
            let name = words("__native");
            JSObjectSetProperty(c, JSContextGetGlobalObject(c), name, JSObjectMakeFunctionWithCallback(c, name, native), 0, std::ptr::null_mut());
            JSGlobalContextSetUnhandledRejectionCallback(c, JSObjectMakeFunctionWithCallback(c, name, promise), std::ptr::null_mut());
            JSStringRelease(name);
            Js(c)
        }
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
            String::from_utf8(b).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
        }
    }
    /// A field of what was thrown.
    fn get(c: Ref, e: Ref, k: &str) -> String {
        // SAFETY: the object is asked only if there is one.
        unsafe {
            let (o, k) = (JSValueToObject(c, e, std::ptr::null_mut()), words(k));
            let v = if o.is_null() { std::ptr::null_mut() } else { JSObjectGetProperty(c, o, k, std::ptr::null_mut()) };
            JSStringRelease(k);
            if v.is_null() { String::new() } else { Js::text(c, v) }
        }
    }
    /// Numbers in groups of three, from an array that the script fills.
    fn numbers(&self, name: &str, n: usize) -> Vec<[f64; 3]> {
        // SAFETY: it is looked whether it is an array of doubles (8 in the header of JavaScriptCore) with room for so many, and nothing runs while they are copied.
        unsafe {
            let (c, k, no) = (self.0, words(name), std::ptr::null_mut());
            let a = JSObjectGetProperty(c, JSContextGetGlobalObject(c), k, no);
            JSStringRelease(k);
            if a.is_null() || JSValueGetTypedArrayType(c, a, no) != 8 || JSObjectGetTypedArrayLength(c, a, no) < n * 3 { return vec![] }
            std::slice::from_raw_parts(JSObjectGetTypedArrayBytesPtr(c, a, no).cast(), n).to_vec()
        }
    }
    fn run(&self, code: &str, name: &str) -> Result<String, String> {
        BEGAN.set(worked());
        RUNS.store(spent() + 1, Ordering::Relaxed);
        let got = self.eval(code, name);
        RUNS.store(0, Ordering::Relaxed);
        // One that was stopped while its promises ran gives no mistake by itself.
        if let Some(why) = STOPPED.get() { return Err(why.into()) }
        got
    }
    fn eval(&self, code: &str, name: &str) -> Result<String, String> {
        // SAFETY: all of these are made and given back here.
        unsafe {
            let (s, u, mut e) = (words(code), words(name), std::ptr::null_mut());
            let v = JSEvaluateScript(self.0, s, std::ptr::null_mut(), u, 1, &mut e);
            JSStringRelease(s);
            JSStringRelease(u);
            if e.is_null() { return Ok(Js::text(self.0, v)) }
            let said = Js::text(self.0, e);
            let place = own_place(&Js::get(self.0, e, "stack")).or_else(|| Some(format!("{} line {}", short(name), Some(Js::get(self.0, e, "line")).filter(|l| l != "undefined" && !l.is_empty())?)));
            Err(format!("{} ({})", if said.is_empty() { "something empty was thrown" } else { &said }, place.unwrap_or("no place is known: throw new Error(\"...\") has one, and a plain text has not".into())))
        }
    }
}

fn short(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}

/// The place in the author's own file, also when a function of the prelude threw it.
fn own_place(stack: &str) -> Option<String> {
    stack.lines().find(|l| !l.contains("prelude.js") && l.contains(".js:")).map(|l| short(l).rsplit('@').next().unwrap_or(l).to_string())
}

impl Drop for Js {
    fn drop(&mut self) {
        // SAFETY: made in new(), and nobody else has it.
        unsafe { JSGlobalContextRelease(self.0) }
    }
}

/// A promise that failed: what it failed with, and where.
extern "C" fn promise(c: Ref, _: Ref, _: Ref, n: usize, args: *const Ref, _: *mut Ref) -> Ref {
    // SAFETY: the promise and its reason are handed over, and only read if both are there.
    unsafe {
        if n > 1 {
            let e = *args.add(1);
            let place = own_place(&Js::get(c, e, "stack")).map_or(String::new(), |p| format!(" ({p})"));
            LOST.with(|l| *l.borrow_mut() = Some(format!("{}{place}, in a promise", Js::text(c, e))));
        }
        JSValueMakeUndefined(c)
    }
}

extern "C" fn native(c: Ref, _: Ref, _: Ref, n: usize, args: *const Ref, _: *mut Ref) -> Ref {
    // SAFETY: the context is the one that calls.
    if n < 2 { return unsafe { JSValueMakeUndefined(c) } }
    // SAFETY: there are at least two of them, checked above.
    let (name, a) = unsafe { (Js::text(c, *args), Js::text(c, *args.add(1))) };
    let a: Vec<Value> = serde_json::from_str(&a).unwrap_or_default();
    let s = |i: usize| a.get(i).and_then(Value::as_str).unwrap_or("").to_string();
    let num = |i: usize, or: f64| a.get(i).and_then(Value::as_f64).unwrap_or(or);
    let list = |i: usize| a.get(i).and_then(Value::as_array).into_iter().flatten().filter_map(|w| w.as_str().map(String::from)).collect::<Vec<String>>();
    let words_of = |a: &[Value]| crate::draw::told(a.first().unwrap_or(&Value::Null));
    let read = |f: String| std::fs::read(&f).map(|b| String::from_utf8_lossy(&b).into_owned()).map_err(|e| format!("{f}: {e}"));
    let done: Result<Value, String> = match name.as_str() {
        "log" => { LOG.with(|l| l.borrow_mut().push(s(0))); Ok(Value::Null) }
        "read" => read(s(0)).map(|t| { FILES.with(|f| { let mut f = f.borrow_mut(); let was = f.get(&s(0)).is_some_and(|f| f.1); f.insert(s(0), (stamp(&s(0)), was)) }); heard(s(0), &t); t.into() }),
        "watch" => {
            let now = stamp(&s(0));
            FILES.with(|f| f.borrow_mut().insert(s(0), (now, true)));
            match read(s(0)) {
                Ok(t) => { heard(s(0), &t); Ok(t.into()) }
                Err(_) => { LOG.with(|l| l.borrow_mut().push(format!("onFile: there is no {} yet, so its function waits for it", s(0)))); Ok(Value::Null) }
            }
        }
        "folder" => {
            let all = names(&s(0));
            let said = all.as_ref().map_or(Value::Null, |a| a.iter().map(|n| n.0.as_str()).collect::<Vec<_>>().into());
            if all.is_none() { LOG.with(|l| l.borrow_mut().push(format!("onFolder: there is no {} yet, so its function waits for it", s(0)))) }
            FOLDERS.with(|f| f.borrow_mut().insert(s(0), all));
            Ok(said)
        }
        // As a script of its own and not by eval, which would keep its names to itself.
        "load" => {
            let file = beside(&s(0));
            let library = match s(0).as_str() { "widgets.js" => include_str!("../lib/widgets.js"), "ui.js" => include_str!("../lib/ui.js"), "map.js" => include_str!("../lib/map.js"), _ => "" };
            // A script that has the name of a part of the library means that part and not itself.
            let there = std::fs::canonicalize(&file).is_ok_and(|f| f.to_str() != OWN.get().map(String::as_str));
            let code = if there || library.is_empty() { read(file) } else { Ok(library.to_string()) };
            code.and_then(|code| std::mem::ManuallyDrop::new(Js(c)).eval(&code, &s(0)).map(|_| Value::Null))
        }
        // It is known then, so that it does not come back, but what a script says itself is no news.
        "write" => std::fs::write(s(0), s(1)).map(|_| { let news = NEWS.get(); heard(s(0), &s(1)); NEWS.set(news); own(&s(0)); Value::Null }).map_err(|e| format!("{}: {e}", s(0))),
        "width" => words_of(&a).map(|(t, p)| crate::draw::lay(&t, &p, num(1, 24.0) as f32, num(2, 450.0) as f32, None, 0.0, 1.3, 0, s(3) == "mono").width.into()),
        "letters" => Ok(json!(crate::draw::letters(&s(0), num(1, 24.0) as f32, num(2, 450.0) as f32, s(3) == "mono"))),
        "lines" => words_of(&a).map(|t| json!(crate::draw::lines(&t, num(1, 24.0) as f32, num(3, 450.0) as f32, num(2, 1e5) as f32, s(4) == "mono"))),
        "tall" => words_of(&a).map(|(t, p)| crate::draw::lay(&t, &p, num(1, 24.0) as f32, num(3, 450.0) as f32, Some(num(2, 1e5).max(1.0) as f32), 0.0, 1.3, 0, s(4) == "mono").area.height().into()),
        "copy" => { if !crate::pane::copy(&s(0)) { LOG.with(|l| l.borrow_mut().push(format!("copied: {}", s(0)))) } Ok(Value::Null) }
        // A test only says what it would have opened.
        "open" => { if crate::pane::shown() { JOBS.with(|j| j.borrow_mut().add((0, vec!["open".into(), s(0)], Duration::from_secs(10)))) } else { LOG.with(|l| l.borrow_mut().push(format!("opened: {}", s(0)))) } Ok(Value::Null) }
        "size" => crate::draw::Pic::measure(&beside(&s(0))).map(|(w, h)| json!([w, h])),
        "exec" => { let w = list(0); if w.is_empty() { Err("exec needs the words of a command".into()) } else { let t = command(&w, Duration::from_secs(3)); if let Ok(t) = &t { heard(w.join("\0"), t); } t.map(Value::from) } }
        "run" => { let w = list(1); if w.is_empty() { Err("run needs the words of a command".into()) } else { JOBS.with(|j| j.borrow_mut().add((num(0, 0.0) as u64, w, Duration::from_millis(num(2, 60000.0).max(1.0) as u64)))); Ok(Value::Null) } }
        "quit" => { QUIT.set(Some(num(0, 0.0) as i32)); Ok(Value::Null) }
        "env" => Ok(std::env::var(s(0)).map_or(Value::Null, Value::from)),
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

// Commands.

/// Runs a command to its end and gives what it printed. After its time it is ended, with all that it has started.
fn command(w: &[String], limit: Duration) -> Result<String, String> {
    let mut c = start(w, Stdio::null())?;
    let read = |mut r: Box<dyn Read + Send>| std::thread::spawn(move || { let mut b = vec![]; let _ = r.by_ref().take(LINE + 1).read_to_end(&mut b); String::from_utf8_lossy(&b).into_owned() });
    let (out, err) = (read(Box::new(c.stdout.take().unwrap())), read(Box::new(c.stderr.take().unwrap())));
    let until = Instant::now() + limit;
    let mut wait = 1;
    while !out.is_finished() || !err.is_finished() {
        if Instant::now() > until || crate::pane::over() {
            finish(&mut c);
            return Err(format!("{} ran for {} and was ended. {}", w[0], if limit.as_millis() < 1000 { format!("{} ms", limit.as_millis()) } else { format!("{} seconds", limit.as_secs_f32()) }, if limit.as_secs() == 3 { "exec stops the picture while it runs. For what takes longer there is await run(...)" } else { "run({ limit: ms }, ...) gives it more time" }));
        }
        std::thread::sleep(Duration::from_millis(wait));
        wait = (wait * 2).min(20);
    }
    // It closed what it writes to, and may still be at its end for a moment.
    while c.try_wait().ok().flatten().is_none() && Instant::now() < until && !crate::pane::over() { std::thread::sleep(Duration::from_millis(1)) }
    let mut said = String::new();
    match finish(&mut c) {
        s if out.is_finished() && s.is_some() && { said = out.join().unwrap_or_default(); said.len() as u64 > LINE } => Err(format!("{} printed more than 64 MB, so it was ended", w[0])),
        Some(s) if s.success() => Ok(said),
        s => Err(format!("{} failed ({}): {}", w[0], s.map_or("it is gone".into(), |s: std::process::ExitStatus| s.to_string()), err.join().unwrap_or_default().trim())),
    }
}

type Job = (u64, Vec<String>, Duration);
type Done = (u64, String, Result<String, String>);

/// Commands beside the picture, at most 8 at a time.
struct Jobs {
    wait: VecDeque<Job>,
    running: usize,
    /// Of an older script, whose answers nobody wants.
    gone: Vec<u64>,
    active: Vec<u64>,
    send: Sender<Done>,
    done: Receiver<Done>,
    /// Ended, and not told yet.
    ended: VecDeque<Done>,
}

impl Jobs {
    fn new() -> Jobs {
        let (send, done) = channel();
        Jobs { wait: VecDeque::new(), running: 0, gone: vec![], active: vec![], send, done, ended: VecDeque::new() }
    }
    fn add(&mut self, j: Job) {
        self.wait.push_back(j);
        self.go();
    }
    fn go(&mut self) {
        while self.running < 8 && let Some((id, w, limit)) = self.wait.pop_front() {
            self.running += 1;
            self.active.push(id);
            let send = self.send.clone();
            std::thread::spawn(move || { let said = command(&w, limit); let _ = send.send((id, w.join("\0"), said)); });
        }
    }
    /// Whether one has ended.
    fn ready(&mut self) -> bool {
        if self.ended.is_empty() { let d = self.next(false); self.ended.extend(d) }
        !self.ended.is_empty()
    }
    /// What has ended, or None. With a wait, the next one that ends.
    fn next(&mut self, wait: bool) -> Option<Done> {
        if let Some(d) = self.ended.pop_front() { return Some(d) }
        while self.running > 0 {
            let d = if wait { self.done.recv().ok()? } else { self.done.try_recv().ok()? };
            self.running -= 1;
            self.go();
            if let Some(i) = self.gone.iter().position(|g| *g == d.0) { self.gone.swap_remove(i); continue }
            self.active.retain(|a| *a != d.0);
            return Some(d);
        }
        None
    }
    fn forget(&mut self) {
        self.wait.clear();
        self.ended.clear();
        self.gone.append(&mut self.active);
    }
}

pub enum News {
    All(Value),
    /// Only what changed: numbers of nodes that moved, each with the place in the tree, which field and the value, and nodes with all their fields.
    Some(Vec<[f64; 3]>, Vec<(usize, Map<String, Value>)>),
}

/// When to ask a script.
#[derive(Clone, Copy)]
pub struct When {
    /// The time of the scene, which stands at rest, and that of the timers, which does not.
    pub now: f32,
    pub clock: f32,
    pub rest: bool,
}

pub struct Script {
    file: String,
    js: Js,
    stamp: Stamp,
    began: Option<(f32, f32)>,
    seen: f32,
    broken: bool,
    /// The next look at the files that it waits for.
    look: f32,
    /// The file was read anew, so what was wrong before no longer counts.
    pub fresh: bool,
    pub tweens: bool,
    pub frames: bool,
    /// On the clock of the timers.
    pub timer: Option<f32>,
    /// Pixels and cells of the pane.
    screen: [u32; 4],
    /// With so much memory it is time to tidy.
    full: u64,
}

impl Script {
    pub fn new(file: &str, args: &[String]) -> Script {
        let full = std::fs::canonicalize(file).map_or(file.to_string(), |f| f.display().to_string());
        let _ = OWN.set(full.clone());
        let _ = HERE.set(full.rsplit_once('/').map_or(".".into(), |f| if f.0.is_empty() { "/".into() } else { f.0.to_string() }));
        ARGS.with(|a| *a.borrow_mut() = args.to_vec());
        Script { file: file.into(), js: Js::new(), stamp: None, began: None, seen: 0.0, broken: false, look: 0.0, fresh: false, tweens: false, frames: false, timer: None, screen: [0; 4], full: 128 << 20 }
    }

    /// The pane has this size now. A script that runs hears of it if it is another one.
    pub fn sized(&mut self, s: [u32; 4], now: f32) -> Result<(), String> {
        if std::mem::replace(&mut self.screen, s) == s || self.began.is_none() || self.broken { return Ok(()) }
        self.js.run(&format!("{}__screen({}, {}, {}, {})", self.at(now), s[0], s[1], s[2], s[3]), "resize.js").map(|_| ())
    }

    /// Says what time it is, before something that happened is told.
    fn at(&self, now: f32) -> String {
        format!("__at({});", now - self.began.map_or(now, |b| b.0))
    }

    /// Whether there is a reason to ask it although nothing moves and nothing happened: its file, one that it waits for, a command that ended, a timer.
    pub fn due(&mut self, w: When) -> bool {
        self.began.is_none() || stamp(&self.file) != self.stamp || !self.broken && (JOBS.with(|j| j.borrow_mut().ready()) || w.clock >= self.look || self.timer.is_some_and(|t| w.clock >= t))
    }

    /// One moment: the file anew if it was saved, then what the script does at this time, then what is new in the scene.
    pub fn next(&mut self, w: When) -> Option<Result<News, String>> {
        let got = self.moment(w).transpose();
        if let Some(Err(_)) = got { self.stop() }
        got
    }

    /// A mistake is said once, and the script rests until it is saved again. One that was stopped gives its memory back.
    fn stop(&mut self) {
        self.broken = true;
        (self.tweens, self.frames, self.timer) = (false, false, None);
        JOBS.with(|j| j.borrow_mut().forget());
        if STOPPED.get().is_some() { self.js = Js::new() }
    }

    fn moment(&mut self, w: When) -> Result<Option<News>, String> {
        let now_stamp = stamp(&self.file);
        if self.began.is_none() || now_stamp.is_some() && now_stamp != self.stamp {
            JOBS.with(|j| j.borrow_mut().forget());
            FILES.with(|f| f.borrow_mut().clear());
            FOLDERS.with(|f| f.borrow_mut().clear());
            (self.stamp, self.js, self.began, self.seen, self.broken, self.fresh) = (now_stamp, Js::new(), Some((w.now, w.clock)), w.now, false, true);
            self.js.run(include_str!("prelude.js"), "prelude.js")?;
            let [width, height, cols, rows] = self.screen;
            self.js.run(&format!("globalThis.args = {}; globalThis.here = {}; Object.assign(screen, {}); stage.width = screen.width; stage.height = screen.height;", json!(ARGS.with(|a| a.borrow().clone())), json!(here()), json!({"width": width, "height": height, "cols": cols, "rows": rows})), "start.js")?;
            let code = std::fs::read(&self.file).map_err(|e| format!("{}: {e}", self.file))?;
            let code = String::from_utf8(code).map_err(|_| format!("{}: this file is not text in UTF-8", self.file))?;
            self.js.run(&code, &self.file)?;
            NEWS.set(true);
        }
        if self.broken { return Ok(None) }
        let (began, start) = self.began.unwrap();
        while let Some((id, what, said)) = JOBS.with(|j| j.borrow_mut().next(false)) { self.ended(id, what, said, w.now)? }
        if w.clock >= self.look {
            // Half a second is soon enough for an eye, and costs nothing.
            self.look = w.clock + 0.5;
            // What a script leaves behind, such as the place where each node was made, is heavier than JavaScriptCore knows, so it is told when to tidy.
            let base = BASE.load(Ordering::Relaxed);
            if memory() > base + self.full {
                // SAFETY: the context is alive, and nothing runs in it now.
                unsafe { JSSynchronousGarbageCollectForDebugging(self.js.0) };
                self.full = (memory().saturating_sub(base) * 3 / 2).max(128 << 20);
            }
            // What grows a little in each frame is not seen while it runs.
            if memory() > LARGE + BASE.load(Ordering::Relaxed) { STOPPED.set(Some(FULL)); return Err(FULL.into()) }
            let files: Vec<(String, Stamp, bool)> = FILES.with(|f| f.borrow().iter().map(|(n, s)| (n.clone(), s.0, s.1)).collect());
            for (name, was, wants) in files {
                let is = stamp(&name);
                if is == was { continue }
                FILES.with(|f| f.borrow_mut().insert(name.clone(), (is, wants)));
                let Ok(text) = std::fs::read(&name) else { continue };
                let text = String::from_utf8_lossy(&text).into_owned();
                if !heard(name.clone(), &text) { continue }
                NEWS.set(true);
                if wants { self.js.run(&format!("{}__file({})", self.at(w.now), json!(json!([name, text]).to_string())), "file.js")?; }
            }
            for folder in FOLDERS.with(|f| f.borrow().keys().cloned().collect::<Vec<_>>()) {
                let is = names(&folder);
                let said = is.as_ref().map(|a| a.iter().map(|n| n.0.clone()).collect::<Vec<_>>());
                let was = FOLDERS.with(|f| f.borrow_mut().insert(folder.clone(), is.clone()));
                if was == Some(is) { continue }
                let Some(said) = said else { continue };
                NEWS.set(true);
                self.js.run(&format!("{}__folder({})", self.at(w.now), json!(json!([folder, said]).to_string())), "file.js")?;
            }
        }
        self.js.run(&format!("__frame({}, {}, {}, {})", w.now - began, w.now - self.seen, w.clock - start, w.rest), "frame.js")?;
        self.seen = w.now;
        let s = self.js.run("__scene()", "frame.js")?;
        self.busy(w)?;
        if s.is_empty() { return Ok(None) }
        let s = whole(s);
        let v: Value = serde_json::from_str(&s).map_err(|e| if e.to_string().contains("recursion") { deep(&s, e.column()) } else { format!("the scene is no JSON: {e}") })?;
        let Value::Object(mut o) = v else { return Err("the scene is no object".into()) };
        if let Some(all) = o.remove("all") { return Ok(Some(News::All(all))) }
        let list = o.remove("set").and_then(|s| if let Value::Array(a) = s { Some(a) } else { None }).unwrap_or_default();
        let moved = o.remove("moved").and_then(|n| n.as_u64()).map_or(vec![], |n| self.js.numbers("__moved", n as usize / 3));
        Ok(Some(News::Some(moved, list.into_iter().filter_map(|p| match p { Value::Array(mut p) if p.len() == 2 => match (p.pop(), p.pop()) { (Some(Value::Object(o)), Some(i)) => Some((i.as_u64()? as usize, o)), _ => None }, _ => None }).collect())))
    }

    /// A question of a test, or a change, as JavaScript. The answer is JSON.
    pub fn ask(&mut self, code: &str) -> Result<String, String> {
        self.js.run(&format!("__ask({})", json!(code)), "ask.js").map_err(|e| if e.contains("variable: __ask") { "the script was stopped after its mistake, so nobody is left to ask. Mend it and start the test again".into() } else { e.rsplit_once(" (ask.js").map_or(e.clone(), |w| w.0.into()) })
    }

    /// What it wants next.
    fn busy(&mut self, w: When) -> Result<(), String> {
        let b = self.js.run("__busy()", "frame.js")?;
        let b: Vec<f32> = b.split(' ').filter_map(|n| n.parse().ok()).collect();
        if let [t, f, s] = b[..] { (self.tweens, self.frames, self.timer) = (t > 0.0, f > 0.0, (s >= 0.0).then_some(w.clock + s)) }
        Ok(())
    }

    fn ended(&mut self, id: u64, what: String, said: Result<String, String>, now: f32) -> Result<(), String> {
        let (ok, said) = match said { Ok(s) => (true, s), Err(e) => (false, e) };
        heard(what, &said);
        self.js.run(&format!("{}__ran({})", self.at(now), json!(json!([id, ok, said]).to_string())), "run.js").map(|_| ())
    }

    /// Waits for the commands that run, which a test does before its clock goes on. Whether there were any.
    pub fn wait(&mut self) -> Result<bool, String> {
        let Some((id, what, said)) = JOBS.with(|j| j.borrow_mut().next(true)) else { return Ok(false) };
        self.ended(id, what, said, self.seen).inspect_err(|_| self.stop()).map(|_| true)
    }

    pub fn tell(&mut self, e: &Value, now: f32) -> Result<(), String> {
        if self.broken { return Ok(()) }
        let done = self.js.run(&format!("{}__event({})", self.at(now), json!(e.to_string())), "event.js").map(|_| ());
        if STOPPED.get().is_some() { self.stop() }
        done
    }

    /// The scene was not taken, so all of it is wanted the next time. Says where the node was made that the mistake names.
    pub fn refused(&mut self, why: &str) -> String {
        let id = why.split_once(" (").and_then(|w| w.1.split_once("\"): ")).and_then(|w| w.0.split_once(" \"")).map(|w| w.1).or_else(|| why.strip_prefix("the id \"").and_then(|w| w.split_once('"')).map(|w| w.0));
        let place = id.and_then(|id| self.js.run(&format!("__where({})", json!(id)), "where.js").ok()).and_then(|s| own_place(&s));
        let _ = self.js.run("__again()", "frame.js");
        place.map_or(why.to_string(), |p| format!("{why} (made at {p})"))
    }
}

/// Half a letter, as in the name of a file that is no UTF-8, becomes the mark for a letter that nobody knows. JSON may not have it, and one odd name
/// must not take the whole picture away.
fn whole(s: String) -> String {
    if !s.contains("\\ud") { return s }
    let (mut out, mut rest) = (String::with_capacity(s.len()), s.as_str());
    while let Some(i) = rest.find('\\') {
        out.push_str(&rest[..i]);
        let half = |r: &str| r.len() >= 6 && r.starts_with("\\ud") && r.as_bytes()[3] >= b'8';
        // What JavaScript writes as such a sign is always half a letter, since it writes whole ones as they are.
        if half(&rest[i..]) { out.push('\u{fffd}'); rest = &rest[i + 6..] } else { out.push_str(&rest[i..i + 2]); rest = &rest[i + 2..] }
    }
    out + rest
}

/// The node where a tree became too deep to read: the last one that is named before that place.
fn deep(s: &str, column: usize) -> String {
    let end = (0..=column.min(s.len())).rev().find(|i| s.is_char_boundary(*i)).unwrap_or(0);
    let id = s[..end].rsplit_once("\"id\":").and_then(|r| r.1.trim_start().strip_prefix('"')).and_then(|r| r.split('"').next()).unwrap_or("");
    format!("the nodes lie too deep in each other, and about 60 is the most{}. Put them beside each other", if id.is_empty() { String::new() } else { format!(". It is too deep at \"{id}\"") })
}

// A program.

const ENDED: &str = "the program has ended.";

pub struct Program {
    child: Child,
    heard: Receiver<Result<Value, String>>,
    tell: SyncSender<String>,
    since: Instant,
    any: bool,
    last: Value,
    /// Read, and not looked at yet.
    peek: Option<Result<Value, String>>,
    screen: [u32; 4],
}

/// How wide and how high each of these texts is, told in the words of a text node.
fn measured(all: &Value) -> Result<Vec<[f32; 2]>, String> {
    let all = all.as_array().ok_or("it is a list of texts, such as [{\"text\": \"a word\", \"fontSize\": 24}]")?;
    all.iter().map(|v| {
        let o = v.as_object().filter(|o| o.contains_key("text")).ok_or(format!("each needs \"text\", and this is {v}"))?;
        const HAS: [&str; 5] = ["text", "fontSize", "fontWeight", "fontFamily", "width"];
        if let Some(k) = o.keys().find(|k| !HAS.contains(&k.as_str())) { return Err(format!("it has no \"{k}\". It has: {}", HAS.join(" "))) }
        let num = |k: &str| o.get(k).and_then(Value::as_f64).map(|n| n as f32);
        let (t, p) = crate::draw::told(&o["text"])?;
        let l = crate::draw::lay(&t, &p, num("fontSize").unwrap_or(24.0), num("fontWeight").unwrap_or(450.0), num("width").map(|w| w.max(1.0)), 0.0, 1.3, 0, o.get("fontFamily").is_some_and(|f| f == "mono"));
        Ok([l.width, l.area.height()])
    }).collect()
}

impl Program {
    pub fn new(words: &[String]) -> Result<Program, String> {
        let (send, heard) = sync_channel(4);
        let (tell, told) = sync_channel::<String>(1000);
        let mut child = start(words, Stdio::piped())?;
        let (out, err, mut input) = (child.stdout.take().unwrap(), child.stderr.take().unwrap(), child.stdin.take().unwrap());
        std::thread::spawn(move || told.iter().all(|e| writeln!(input, "{e}").is_ok()));
        std::thread::spawn(move || {
            let said = std::thread::spawn(move || {
                let (mut err, mut last): (_, VecDeque<String>) = (BufReader::new(err), VecDeque::new());
                // A line may never end, so a long one is taken in pieces. Only the last six are told.
                loop {
                    let mut l = vec![];
                    match err.by_ref().take(4096).read_until(b'\n', &mut l) { Ok(0) | Err(_) => break, _ => {} }
                    last.push_back(String::from_utf8_lossy(&l).trim_end_matches('\n').into());
                    if last.len() > 6 { last.pop_front(); }
                }
                Vec::from(last).join("\n")
            });
            let (mut out, mut n) = (BufReader::new(out), 0);
            loop {
                let mut line = vec![];
                n += 1;
                match out.by_ref().take(LINE).read_until(b'\n', &mut line) { Ok(0) | Err(_) => break, _ => {} }
                if line.trim_ascii().is_empty() { continue }
                if line.len() as u64 == LINE { let _ = send.send(Err(format!("line {n} that the program printed is longer than 64 MB. A scene is one line, and ends"))); break }
                let v = serde_json::from_slice(&line).map_err(|e| {
                    let s = String::from_utf8_lossy(&line);
                    if e.to_string().contains("recursion") { return format!("line {n} that the program printed: {}", deep(&s, e.column())) }
                    let near: String = String::from_utf8_lossy(&line[e.column().saturating_sub(40).min(line.len())..]).chars().take(60).collect();
                    format!("line {n} that the program printed is not JSON: {e}: ...{}", near.trim_end())
                });
                if send.send(v).is_err() { return }
            }
            let said = said.join().unwrap_or_default();
            let _ = send.send(Err(format!("{ENDED} {said}")));
        });
        Ok(Program { child, heard, tell, since: Instant::now(), any: false, last: Value::Null, peek: None, screen: [0; 4] })
    }
    /// The first event says how large the pane is, and one more each time that it changes. A scene for the old size is not worth showing, so its
    /// next one is waited for a moment.
    pub fn sized(&mut self, s: [u32; 4]) {
        if std::mem::replace(&mut self.screen, s) == s { return }
        let _ = self.tell(&json!({"type": "resize", "width": s[0], "height": s[1], "cols": s[2], "rows": s[3]}));
        let until = Instant::now() + Duration::from_millis(if self.any { 100 } else { 0 });
        while !self.waits() && Instant::now() < until { std::thread::sleep(Duration::from_millis(3)) }
    }
    /// Whether it said something, or should have.
    pub fn waits(&mut self) -> bool {
        if self.peek.is_none() { self.peek = self.heard.try_recv().ok() }
        self.peek.is_some() || !self.any && self.since.elapsed().as_secs() >= 5
    }
    pub fn next(&mut self) -> Option<Result<Value, String>> {
        loop {
            return match self.peek.take().map_or_else(|| self.heard.try_recv(), Ok) {
                // One that ends without a word after a scene leaves it standing.
                Ok(Err(e)) if self.any && e.trim() == ENDED => None,
                Ok(Ok(v)) if v.get("quit").is_some() => { self.any = true; QUIT.set(Some(v["quit"].as_i64().unwrap_or(0) as i32)); continue }
                Ok(Ok(v)) if v.get("measure").is_some() => match measured(&v["measure"]) {
                    Ok(s) => { let _ = self.tell(&json!({"type": "measured", "sizes": s})); continue }
                    Err(e) => Some(Err(format!("\"measure\": {e}"))),
                },
                // The same scene again is no news.
                Ok(Ok(v)) if v == self.last => { self.any = true; continue }
                Ok(v) => { self.any = true; if let Ok(v) = &v { NEWS.set(true); self.last.clone_from(v) } else { self.last = Value::Null } Some(v) }
                Err(_) if !self.any && self.since.elapsed().as_secs() >= 5 => { self.any = true; Some(Err("no scene came in 5 seconds. A program prints one at the start, ends the line and flushes".into())) }
                Err(_) => None,
            };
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
        // It may have something to end or to write down. Who does not listen has half a second.
        // SAFETY: the group is that of our own child, which is not reaped before this.
        unsafe { libc::kill(-(self.child.id() as i32), libc::SIGTERM) };
        let until = Instant::now() + Duration::from_millis(500);
        while Instant::now() < until && matches!(self.child.try_wait(), Ok(None)) { std::thread::sleep(Duration::from_millis(5)) }
        finish(&mut self.child);
    }
}
