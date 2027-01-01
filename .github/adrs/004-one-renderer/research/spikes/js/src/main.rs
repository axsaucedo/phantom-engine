//! The same scripts of e2d in 3 engines: JavaScriptCore, QuickJS-ng and V8, one for each build. The prelude, the libraries and the applications are those of the
//! repository, unchanged. What draws or measures letters is made up here: 0.55 of the size for each letter.
//!   js run APP      what it made, as a sum that must be the same in every engine, and how long a frame took
//!   js limits       whether what has no end is stopped
//!   js words        what the engine knows, and how it names the place of a mistake
use serde_json::{Value, json};
use std::time::{Duration, Instant};

#[cfg(feature = "jsc")]
#[path = "jsc.rs"]
mod engine;
#[cfg(feature = "quickjs")]
#[path = "quickjs.rs"]
mod engine;
#[cfg(feature = "v8")]
#[path = "v8.rs"]
mod engine;
/// The program without an engine, to see what an engine adds to its size.
#[cfg(not(any(feature = "jsc", feature = "quickjs", feature = "v8")))]
mod engine {
    pub const NAME: &str = "none";
    pub struct Js;
    impl Js {
        pub fn new() -> Js { let _ = super::native; Js }
        pub fn run(&self, _: &str, _: &str) -> Result<String, String> { Err("no engine".into()) }
        pub fn numbers(&self, _: &str, _: usize) -> Vec<f64> { vec![] }
        pub fn tidy(&self) {}
    }
}
use engine::Js;

pub const LONG: Duration = Duration::from_secs(2);
pub const LARGE: usize = 1 << 30;
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../../");

thread_local! { pub static LOST: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) }; }

/// The functions that the host gives to a script. `eval` runs a further script in the same place, for load().
pub fn native(name: &str, a: &str, eval: &mut dyn FnMut(&str, &str) -> Result<String, String>) -> String {
    let a: Vec<Value> = serde_json::from_str(a).unwrap_or_default();
    let s = |i: usize| a.get(i).and_then(Value::as_str).unwrap_or("").to_string();
    let num = |i: usize, or: f64| a.get(i).and_then(Value::as_f64).unwrap_or(or);
    let said = match a.first() { Some(Value::Array(w)) => w.iter().map(|w| w.as_str().or(w["text"].as_str()).unwrap_or("").to_string()).collect(), _ => s(0) };
    let wide = |t: &str| t.chars().count() as f64 * num(1, 24.0) * 0.55;
    let lines = || said.split('\n').map(|l| (wide(l) / num(2, 1e5).max(1.0)).ceil().max(1.0)).sum::<f64>();
    let done: Result<Value, String> = match name {
        "width" => Ok(said.split('\n').map(wide).fold(0.0, f64::max).into()),
        "tall" => Ok((lines() * num(1, 24.0) * 1.3).into()),
        "lines" => Ok(json!([[0, said.encode_utf16().count(), wide(&said)]])),
        "letters" => Ok(said.chars().enumerate().map(|(i, _)| json!([i, i + 1, i as f64 * wide("x"), wide("x"), false])).collect()),
        "load" => std::fs::read_to_string(format!("{ROOT}lib/{}", s(0))).map_err(|e| e.to_string()).and_then(|c| eval(&c, &s(0))).map(|_| Value::Null),
        "log" => { if std::env::var_os("LOG").is_some() { eprintln!("{}", s(0)) } Ok(Value::Null) }
        "read" => Err("no file".into()),
        "write" | "watch" | "folder" | "copy" | "open" | "run" | "env" | "quit" => Ok(Value::Null),
        "size" => Ok(json!([100, 100])),
        _ => Err("no such function".into()),
    };
    match done { Ok(v) => json!({"ok": v}), Err(e) => json!({"error": e}) }.to_string()
}

/// The memory of this program: what macOS counts for it, and on Linux what of it is in memory.
pub fn memory() -> u64 {
    #[cfg(target_os = "macos")]
    // SAFETY: fills a struct of its own, of the version that is asked for.
    unsafe {
        let mut r: libc::rusage_info_v4 = std::mem::zeroed();
        libc::proc_pid_rusage(libc::getpid(), libc::RUSAGE_INFO_V4, (&raw mut r).cast());
        r.ri_phys_footprint
    }
    #[cfg(not(target_os = "macos"))]
    { std::fs::read_to_string("/proc/self/status").ok().and_then(|s| s.split_once("VmRSS:")?.1.split_whitespace().next()?.parse::<u64>().ok()).unwrap_or(0) << 10 }
}

const MOVES: &str = "const all = Array.from({ length: 1000 }, (_, i) => stage.add(rect({ x: i, y: i % 97, width: 9, height: 9 }))); onFrame(t => { for (let i = 0; i < 1000; i++) { all[i].x = 800 + 700 * Math.sin(t + i * .01); all[i].y = 500 + 400 * Math.cos(t * .7 + i * .02); } });";
/// Plays the snake: to the berry, where that kills nobody.
const PLAY: &str = r#"(() => { const key = k => __event(JSON.stringify({ type: "key", key: k, shift: false })); if (mode !== "play") return key(mode === "ready" ? "ArrowRight" : "Enter");
  const to = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].map(k => [k, next(WAYS[k])]).filter(([, c]) => !deadly(c)).map(([k, c]) => [k, Math.hypot(c[0] - g.berry[0], c[1] - g.berry[1])]).sort((a, b) => a[1] - b[1]);
  if (to.length) key(to[0][0]); })()"#;
/// The next page of the gallery, and the hand somewhere on it.
const TURN: &str = r#"__event(JSON.stringify({ type: "key", key: "ArrowDown", shift: false })); __event(JSON.stringify({ type: "pointermove", x: 800, y: 300 }))"#;

fn start(js: &Js, app: &str) -> Result<(), String> {
    js.run(&std::fs::read_to_string(format!("{ROOT}src/prelude.js")).unwrap(), "prelude.js")?;
    js.run(r#"globalThis.args = ["--alone", "--seed", "5"]; globalThis.here = "."; Object.assign(screen, { width: 1600, height: 1000, cols: 160, rows: 50 }); stage.width = 1600; stage.height = 1000;"#, "start.js")?;
    let code = if app == "moves" { MOVES.into() } else { std::fs::read_to_string(format!("{ROOT}apps/{app}/{app}.js")).unwrap() };
    js.run(&code, &format!("{app}.js"))?;
    Ok(())
}

fn run(app: &str) -> Result<Value, String> {
    let base = memory();
    let b = Instant::now();
    let js = Js::new();
    let engine = b.elapsed();
    start(&js, app)?;
    let (mut sum, mut bytes, mut v) = (0xcbf29ce484222325u64, 0, vec![]);
    let mut add = |b: &[u8]| for b in b { sum = (sum ^ *b as u64).wrapping_mul(0x100000001b3) };
    let (mut first, n) = (None, 3000);
    for i in 0..n {
        let t = i as f64 / 60.0;
        let b2 = Instant::now();
        js.run(&format!("__frame({t}, {}, {t}, false)", 1.0 / 60.0), "frame.js")?;
        let s = js.run("__scene()", "frame.js")?;
        js.run("__busy()", "frame.js")?;
        let many = s.split_once("\"moved\":").map_or(0, |m| m.1.split(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap_or(0));
        let moved = if many > 0 { js.numbers("__moved", many) } else { vec![] };
        v.push(b2.elapsed().as_secs_f64() * 1000.0);
        first.get_or_insert(b.elapsed());
        bytes += s.len();
        add(s.as_bytes());
        // Engines may round the last digit of a sine in another way.
        for m in moved { add(&((m * 1e6).round() as i64).to_le_bytes()) }
        if app == "snake" && i % 3 == 0 { js.run(PLAY, "play.js")?; }
        if app == "gallery" && i % 30 == 29 { js.run(TURN, "turn.js")?; }
    }
    let now = memory();
    js.tidy();
    let tidy = memory();
    let mut late = v[n / 2..].to_vec();
    late.sort_by(f64::total_cmp);
    let (r, mb) = (|x: f64| (x * 1000.0).round() / 1000.0, |m: u64| ((m.saturating_sub(base)) as f64 / 1e5).round() / 10.0);
    Ok(json!({"app": app, "sum": format!("{sum:016x}"), "scene bytes": bytes, "engine ms": r(engine.as_secs_f64() * 1000.0), "to the first frame ms": r(first.unwrap().as_secs_f64() * 1000.0),
        "frame ms": {"first 100": r(v[..100].iter().sum::<f64>() / 100.0), "middle": r(late[late.len() / 2]), "99 of 100": r(late[late.len() * 99 / 100]), "worst": r(late[late.len() - 1])}, "MB more": mb(now), "MB more after tidying": mb(tidy)}))
}

const ENDLESS: [(&str, &str); 7] = [
    ("a loop", "for (;;) {}"),
    ("a loop in a promise", "Promise.resolve().then(() => { for (;;) {} }); 1"),
    ("a pattern that never ends", "/^(a+)+$/.test('a'.repeat(40) + 'b')"),
    ("a list that grows", "const a = []; for (;;) a.push({ x: a.length })"),
    ("one huge join", "Array(5e8).join('ab').length"),
    ("one huge sort", "Array.from({ length: 3e7 }, (_, i) => i * 7919 % 1e7).sort().length"),
    ("calls without an end", "const f = () => 1 + f(); f()"),
];

fn limits() -> Value {
    let me = std::env::current_exe().unwrap();
    ENDLESS.iter().enumerate().map(|(i, (name, _))| {
        let b = Instant::now();
        let mut c = std::process::Command::new(&me).args(["limit", &i.to_string()]).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn().unwrap();
        let end = loop {
            if let Some(s) = c.try_wait().unwrap() { break s.to_string() }
            if b.elapsed().as_secs() > 15 { let _ = c.kill(); let _ = c.wait(); break "not stopped in 15 seconds".into() }
            std::thread::sleep(Duration::from_millis(20));
        };
        let mut said = String::new();
        let _ = std::io::Read::read_to_string(&mut c.stdout.take().unwrap(), &mut said);
        (name.to_string(), json!({"end": end, "said": said.trim(), "seconds": (b.elapsed().as_secs_f64() * 10.0).round() / 10.0}))
    }).collect()
}

fn words() -> Value {
    let js = Js::new();
    let ask = |code: &str| js.run(code, "ask.js").unwrap_or_else(|e| format!("wrong: {e}"));
    let mut all = serde_json::Map::new();
    for (k, code) in [
        ("Intl", "typeof Intl"),
        ("letters as seen", r"[...new Intl.Segmenter(undefined, { granularity: 'grapheme' }).segment('e\u0301👩‍🚀')].length"),
        ("order of names", "['Zoë', 'Émile', 'eva'].sort((a, b) => a.localeCompare(b)).join()"),
        ("numbers as read", "(1234567.5).toLocaleString()"),
        ("letters in a pattern", r"'Zoë 7'.replace(/[^\p{L}\p{N}]+/gu, '-')"),
        ("scripts in a pattern", r"/\p{Script=Arabic}/u.test('م')"),
        ("findLast, groupBy, toSorted", "[typeof [].findLast, typeof Object.groupBy, typeof [].toSorted].join()"),
        ("names stay between scripts", "const kept = 5; 1"),
        ("and are there", "kept"),
        ("where", "function inner() { return new Error('x').stack }\ninner()"),
    ] { all.insert(k.into(), ask(code).into()); }
    let wrong = |code: &str| Value::from(js.run(code, "app.js").map_or_else(|e| e, |v| format!("no mistake: {v}")));
    all.insert("a mistake".into(), wrong("let a = 1;\n\nfunction f() { a.b.c }\nf()"));
    all.insert("a wrong letter".into(), wrong("let b = 1;\n  let = = 2"));
    let _ = js.run("Promise.reject(new Error('nobody looks')); 1", "app.js");
    all.insert("a promise that nobody looks after".into(), LOST.with(|l| l.borrow_mut().take()).map_or(Value::Null, Value::from));
    all.into()
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let said = match a.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["run", app] => run(app).unwrap_or_else(|e| json!({"app": app, "wrong": e})),
        ["limits"] => limits(),
        ["limit", i] => {
            let js = Js::new();
            let said = js.run(ENDLESS[i.parse::<usize>().unwrap()].1, "app.js");
            drop(js);
            let said = said.map_or_else(|e| format!("stopped: {e}"), |v| format!("came to its end: {v}"));
            // e2d goes on with a new one after that.
            println!("{} / and then {:?}", said.chars().take(150).collect::<String>(), Js::new().run("1 + 1", "app.js"));
            return;
        }
        ["words"] => words(),
        _ => { eprintln!("js run APP | limits | words"); std::process::exit(2) }
    };
    println!("{}", json!({"engine": engine::NAME, "said": said}));
}
