#!/usr/bin/env python3
"""Makes the library of a language from the one list words.json: make.py OUTDIR. A trial: Python, and Rust as a program or inside the engine as WebAssembly."""
import json, pathlib, sys
here, out = pathlib.Path(__file__).parent, pathlib.Path(sys.argv[1])
W = json.loads((here / "words.json").read_text())
every, paint = W["every"].split(), W["paint"].split()
plain = {"group", "image", "particles", "shader"}
fields = {t: f.split() + every + ([] if t in plain else paint) for t, f in W["types"].items()}
py = '''"""e2d from Python. Made by make.py from words.json: do not change it here.

    from e2d import *
    hits = 0
    def view(size): return stage(circle(id="ball", x=size.width / 2, y=200, r=60, fill="#ff5e87", interactive=True, transition=300), text(x=40, y=40, text=f"{hits} hits"))
    def on(e):
        global hits
        if e.type == "click" and e.id == "ball": hits += 1
    run(view, on)
"""
import difflib, json, sys
class _Bag(dict):
    __getattr__ = dict.get
def _node(kind, known, kids, given):
    for k in given:
        if k not in known:
            near = difflib.get_close_matches(k, known, 1)
            raise TypeError(f"{kind}() has no field {k}" + (f". Is it {near[0]}?" if near else "") + f" It has: {' '.join(known)}")
    n = {"type": kind, **{k: v for k, v in given.items() if v is not None}}
    if kids: n["children"] = [k for g in kids for k in (g if isinstance(g, (list, tuple)) else [g]) if k]
    return n
def run(view, on=lambda e: None):
    """Prints view(size) now and after each event that on(e) has heard. e.type, e.id, e.x, e.key and so on; what an event does not have is None."""
    size, last = _Bag(width=1600, height=1000), None
    def show():
        nonlocal last
        s = json.dumps(view(size))
        if s != last: print(s, flush=True); last = s
    show()
    for line in sys.stdin:
        e = _Bag(json.loads(line))
        if e.type == "resize": size.update(e)
        on(e); show()
def quit(code=0): print(json.dumps({"quit": code}), flush=True); sys.exit(code)
def stage(*children, **fields):
    n = _node("stage", ''' + repr(W["stage"].split()) + ''', children, fields); del n["type"]; return n
'''
for t, f in fields.items():
    named = [k for k in f if k in W["types"][t].split()]
    py += f'def {t}(*children, **fields):\n    """{" ".join(named)}, and every node: {" ".join(k for k in f if k not in named)}"""\n    return _node("{t}", {f!r}, children, fields)\n'
(out / "e2d.py").write_text(py)
snake = lambda s: "".join("_" + c.lower() if c.isupper() else c for c in s)
rs = r'''// e2d from Rust. Made by make.py from words.json: do not change it here.
use std::fmt::Write;
pub struct Node(String, String);
pub trait Value { fn json(&self, s: &mut String); }
impl Value for f64 { fn json(&self, s: &mut String) { let _ = write!(s, "{self}"); } }
impl Value for i32 { fn json(&self, s: &mut String) { let _ = write!(s, "{self}"); } }
impl Value for bool { fn json(&self, s: &mut String) { let _ = write!(s, "{self}"); } }
impl Value for &str { fn json(&self, s: &mut String) { s.push('"'); for c in self.chars() { match c { '"' => s.push_str("\\\""), '\\' => s.push_str("\\\\"), c if c < ' ' => { let _ = write!(s, "\\u{:04x}", c as u32); } c => s.push(c) } } s.push('"'); } }
impl<T: Value> Value for [T; 2] { fn json(&self, s: &mut String) { s.push('['); self[0].json(s); s.push(','); self[1].json(s); s.push(']'); } }
impl Node {
    fn new(kind: &str) -> Node { Node(if kind.is_empty() { String::new() } else { format!("\"type\":\"{kind}\"") }, String::new()) }
    pub fn set(mut self, k: &str, v: impl Value) -> Node { if !self.0.is_empty() { self.0.push(','); } let _ = write!(self.0, "\"{k}\":"); v.json(&mut self.0); self }
    pub fn add(mut self, kid: Node) -> Node { if !self.1.is_empty() { self.1.push(','); } self.1.push_str(&kid.text()); self }
    pub fn text(&self) -> String { format!("{{{}{}\"children\":[{}]}}", self.0, if self.0.is_empty() { "" } else { "," }, self.1) }
'''
for k in sorted({k for f in fields.values() for k in f} | set(W["stage"].split())):
    if k in ("text", "children"): continue
    rs += f'    pub fn {"kind_" if k == "type" else ""}{snake(k)}(self, v: impl Value) -> Node {{ self.set("{k}", v) }}\n'
rs += '    pub fn words(self, v: impl Value) -> Node { self.set("text", v) }\n}\n'
for t in [*fields, "stage"]: rs += f'pub fn {t}() -> Node {{ Node::new("{"" if t == "stage" else t}") }}\n'
(out / "e2d.rs").write_text(rs)
print(len(py.splitlines()), "lines of Python,", len(rs.splitlines()), "lines of Rust")
