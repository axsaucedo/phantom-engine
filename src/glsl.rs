//! Shaders in the language of Shadertoy. An author's text is read here, looked through, and written anew for Metal.
//! THE GUARD: nothing can stop a shader that does not end, and while the card is at it the screen of the Mac stands still. So a loop is only taken if its
//! end can be seen here, by counting its rounds. What is looked at is what Metal gets: macros are gone by then, and Metal is given nothing that was not read.
use std::collections::HashMap;
use std::rc::Rc;

/// The most rounds that all loops may need together for one pixel.
const ROUNDS: u64 = 100_000;
/// The most words that a text may grow to when its macros are put in, and how deep brackets may lie in each other.
const LONG: usize = 200_000;
const DEEP: usize = 200;

/// What GLSL has and Metal has not, or under another name.
const WORDS: &str = "#include <metal_stdlib>
using namespace metal;
typedef float2 vec2; typedef float3 vec3; typedef float4 vec4;
typedef int2 ivec2; typedef int3 ivec3; typedef int4 ivec4; typedef uint2 uvec2; typedef uint3 uvec3; typedef uint4 uvec4;
typedef bool2 bvec2; typedef bool3 bvec3; typedef bool4 bvec4;
typedef float2x2 mat2; typedef float3x3 mat3; typedef float4x4 mat4; typedef float2x2 mat2x2; typedef float3x3 mat3x3; typedef float4x4 mat4x4;
template <typename T> T mod(T x, T y) { return x - y * floor(x / y); }
template <typename T> T mod(T x, float y) { return x - y * floor(x / y); }
inline float mod(float x, float y) { return x - y * floor(x / y); }
template <typename T> T atan(T y, T x) { return atan2(y, x); }
template <typename T> T inversesqrt(T x) { return rsqrt(x); }
template <typename T> T radians(T x) { return x * 0.017453292; }
template <typename T> T degrees(T x) { return x * 57.29578; }
template <typename T> T roundEven(T x) { return rint(x); }
template <typename T> T dFdx(T x) { return dfdx(x); }
template <typename T> T dFdy(T x) { return -dfdy(x); }
template <typename T> auto lessThan(T a, T b) -> decltype(a < b) { return a < b; }
template <typename T> auto lessThanEqual(T a, T b) -> decltype(a < b) { return a <= b; }
template <typename T> auto greaterThan(T a, T b) -> decltype(a < b) { return a > b; }
template <typename T> auto greaterThanEqual(T a, T b) -> decltype(a < b) { return a >= b; }
template <typename T> auto equal(T a, T b) -> decltype(a == b) { return a == b; }
template <typename T> auto notEqual(T a, T b) -> decltype(a == b) { return a != b; }
inline float length(float x) { return abs(x); }
inline float distance(float a, float b) { return abs(a - b); }
inline int floatBitsToInt(float x) { return as_type<int>(x); }
inline uint floatBitsToUint(float x) { return as_type<uint>(x); }
inline uint2 floatBitsToUint(float2 x) { return as_type<uint2>(x); }
inline uint3 floatBitsToUint(float3 x) { return as_type<uint3>(x); }
inline float intBitsToFloat(int x) { return as_type<float>(x); }
inline float uintBitsToFloat(uint x) { return as_type<float>(x); }
template <typename... T> float2 e2d_vec2(T... a) { return float2(a...); }
inline float2 e2d_vec2(float3 a) { return a.xy; }
inline float2 e2d_vec2(float4 a) { return a.xy; }
template <typename... T> float3 e2d_vec3(T... a) { return float3(a...); }
inline float3 e2d_vec3(float4 a) { return a.xyz; }
template <typename... T> float2x2 e2d_mat2(T... a) { return float2x2(a...); }
inline float2x2 e2d_mat2(float4 a) { return float2x2(a.xy, a.zw); }
inline float2x2 inverse(float2x2 m) { return float2x2(m[1].y, -m[0].y, -m[1].x, m[0].x) * (1 / determinant(m)); }
inline float3x3 inverse(float3x3 m) { return transpose(float3x3(cross(m[1], m[2]), cross(m[2], m[0]), cross(m[0], m[1]))) * (1 / determinant(m)); }
struct sampler2D { texture2d<float> t; float2 at, right, down, full; float2 of(float2 uv) const { return at + right * uv.x + down * (1 - uv.y); } };
vertex float4 e2d_corner(uint i [[vertex_id]]) { return float4(i == 1 ? 3 : -1, i == 2 ? 3 : -1, 0, 1); }
";

/// Words of C++ and Metal that are free in GLSL. An author's word of these gets a _ and so means nothing but itself.
const KEPT: &str = " half kernel vertex fragment constant device thread threadgroup sampler using new this char uchar short ushort long class template operator private public protected auto union namespace \
alignas alignof and and_eq asm bitand bitor catch compl concept const_cast consteval constexpr constinit co_await co_return co_yield decltype delete dynamic_cast enum explicit export extern friend goto inline \
mutable noexcept not_eq nullptr or or_eq register reinterpret_cast requires signed sizeof static static_assert static_cast thread_local throw try typedef typeid typename unsigned virtual volatile wchar_t xor \
xor_eq metal size_t ptrdiff_t visible stitchable mesh object ";
const TYPES: &str = " void bool int uint float vec2 vec3 vec4 ivec2 ivec3 ivec4 uvec2 uvec3 uvec4 bvec2 bvec3 bvec4 mat2 mat3 mat4 mat2x2 mat3x3 mat4x4 sampler2D ";
const CONTROL: &str = " if else for while do switch case default return break continue discard struct const in out inout highp mediump lowp precision uniform varying attribute layout flat smooth centroid invariant true false ";
const OURS: &str = " iResolution iTime iMouse iFrame iChannel0 iChannelResolution mainImage texture textureLod texelFetch textureSize ";
const MISSING: &str = " iChannel1 iChannel2 iChannel3 iDate iSampleRate iChannelTime iTimeDelta iFrameRate gl_FragCoord gl_FragColor ";
/// Functions that the language has. A value of the same name would hide them.
const BUILT: &str = " abs sign floor ceil fract mod min max clamp mix step smoothstep length distance dot cross normalize reflect refract sin cos tan asin acos atan sinh cosh tanh pow exp log exp2 log2 sqrt inversesqrt radians degrees any all not round trunc dFdx dFdy fwidth transpose inverse determinant ";
const ASSIGN: [&str; 11] = ["=", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<=", ">>="];

fn is(list: &str, w: &str) -> bool {
    list.contains(&format!(" {w} "))
}

#[derive(Clone, Debug)]
struct Tok {
    s: Rc<str>,
    line: u32,
    /// Macros that this word came out of, which are not put in again.
    from: Vec<Rc<str>>,
}

impl Tok {
    fn is(&self, any: &[&str]) -> bool {
        any.contains(&&*self.s)
    }
}

fn word(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
}

type Told<T> = Result<T, String>;
fn no<T>(line: u32, what: impl std::fmt::Display) -> Told<T> {
    Err(format!("line {line}: {what}"))
}

// 1. From the text to words, without comments and macros.

struct Macro {
    /// None if it takes nothing in brackets.
    takes: Option<Vec<Rc<str>>>,
    body: Vec<Tok>,
}
type Macros = HashMap<Rc<str>, Macro>;

fn words(text: &str, line: u32) -> Told<Vec<Tok>> {
    const SIGNS: [&str; 24] = ["<<=", ">>=", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<", ">>", "<=", ">=", "==", "!=", "&&", "||", "^^", "##", "::", "->"];
    let (b, mut i, mut out) = (text.as_bytes(), 0, vec![]);
    while i < b.len() {
        let from = i;
        if b[i].is_ascii_whitespace() { i += 1; continue }
        if b[i].is_ascii_digit() || b[i] == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
            let hex = text[i..].starts_with("0x") || text[i..].starts_with("0X");
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.' || !hex && b"+-".contains(&b[i]) && b"eE".contains(&b[i - 1])) { i += 1 }
        } else if b[i].is_ascii_alphabetic() || b[i] == b'_' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') { i += 1 }
        } else if let Some(s) = SIGNS.iter().find(|s| b[i..].starts_with(s.as_bytes())) {
            if ["##", "::", "->"].contains(s) { return no(line, format!("{s} is not known in a shader")) }
            i += s.len();
        } else if b"()[]{}.,;:?+-*/%<>=!~&|^".contains(&b[i]) {
            i += 1;
        } else {
            return no(line, format!("the sign {} is not known in a shader", text[i..].chars().next().unwrap()));
        }
        out.push(Tok { s: text[from..i].into(), line, from: vec![] });
    }
    Ok(out)
}

/// Brackets in brackets without end would need as much memory to read.
fn shallow(t: &[Tok]) -> Told<()> {
    let mut deep = 0usize;
    for w in t {
        if w.is(&["(", "[", "{"]) { deep += 1 } else if w.is(&[")", "]", "}"]) { deep = deep.saturating_sub(1) }
        if deep > DEEP { return no(w.line, format!("more than {DEEP} brackets lie in each other")) }
    }
    Ok(())
}

fn read(code: &str) -> Told<Vec<Tok>> {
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
    let mut macros = Macros::new();
    for (n, v) in [("GL_ES", "1"), ("__VERSION__", "300"), ("HW_PERFORMANCE", "1")] { macros.insert(n.into(), Macro { takes: None, body: words(v, 0)? }); }
    let (mut out, mut wait) = (vec![], vec![]);
    // For each #if that is open: whether its lines count, and whether one of its parts did already.
    let mut open: Vec<(bool, bool)> = vec![];
    let mut lines = plain.split('\n').enumerate();
    while let Some((n, l)) = lines.next() {
        let n = n as u32 + 1;
        let mut l = l.trim_end_matches('\r').to_string();
        while l.ends_with('\\') {
            l.pop();
            match lines.next() { Some((_, m)) => l += &format!(" {}", m.trim_end_matches('\r')), None => break }
        }
        let counts = open.iter().all(|o| o.0);
        let Some(d) = l.trim_start().strip_prefix('#') else {
            if counts { wait.extend(words(&l, n)?) }
            continue;
        };
        // All before this line was written with the macros as they are now.
        out.extend(put_in(std::mem::take(&mut wait), &macros)?);
        let d = d.trim_start();
        let (what, more) = d.split_at(d.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(d.len()));
        let name = || -> Told<Rc<str>> { words(more, n)?.first().filter(|t| word(&t.s)).map_or_else(|| no(n, format!("#{what} needs a name")), |t| Ok(t.s.clone())) };
        match what {
            "ifdef" | "ifndef" => { let is = macros.contains_key(&name()?) == (what == "ifdef"); open.push((is, is)) }
            "if" => { let is = counts && truth(&words(more, n)?, &macros)?; open.push((is, is)) }
            "elif" | "else" => {
                let Some((is, last)) = open.split_last() else { return no(n, format!("#{what} without #if")) };
                let now = !is.1 && last.iter().all(|o| o.0) && (what == "else" || truth(&words(more, n)?, &macros)?);
                let had = is.1 || now;
                *open.last_mut().unwrap() = (now, had);
            }
            "endif" => if open.pop().is_none() { return no(n, "#endif without #if") },
            _ if !counts => {}
            "define" => {
                let name = name()?;
                if is(CONTROL, &name) || is(OURS, &name) { return no(n, format!("{name} is a word of the shader language and cannot be a macro")) }
                let after = &more[more.find(&*name).unwrap() + name.len()..];
                let (mut takes, mut body) = (None, words(after, n)?);
                if after.starts_with('(') {
                    let Some(end) = body.iter().position(|t| t.is(&[")"])) else { return no(n, "a ) is missing in this #define") };
                    takes = Some(body[1..end].iter().filter(|t| !t.is(&[","])).map(|t| t.s.clone()).collect());
                    body.drain(..=end);
                }
                macros.insert(name, Macro { takes, body });
            }
            "undef" => { macros.remove(&name()?); }
            "" | "version" | "extension" | "pragma" | "line" => {}
            _ => return no(n, format!("#{what} is not known in a shader")),
        }
    }
    if !open.is_empty() { return Err("an #endif is missing".into()) }
    out.extend(put_in(wait, &macros)?);
    shallow(&out)?;
    Ok(out)
}

/// What stands behind #if.
fn truth(t: &[Tok], macros: &Macros) -> Told<bool> {
    let line = t.first().map_or(0, |t| t.line);
    let (mut i, mut now) = (0, vec![]);
    while i < t.len() {
        now.push(t[i].clone());
        i += 1;
        if !t[i - 1].is(&["defined"]) { continue }
        let round = t.get(i).is_some_and(|t| t.is(&["("]));
        let Some(w) = t.get(i + round as usize) else { return no(line, "#if defined needs a name") };
        now.last_mut().unwrap().s = if macros.contains_key(&w.s) { "1" } else { "0" }.into();
        i += if round { 3 } else { 1 };
    }
    let mut now = put_in(now, macros)?;
    now.iter_mut().filter(|t| word(&t.s)).for_each(|t| t.s = "0".into());
    shallow(&now)?;
    sum(&now, &|_| None).map_or_else(|| no(line, "this #if cannot be worked out here"), |v| Ok(v.yes()))
}

/// Puts macros in until there are none. A word that came out of a macro carries the line where the macro was used.
fn put_in(mut rest: Vec<Tok>, macros: &Macros) -> Told<Vec<Tok>> {
    shallow(&rest)?;
    rest.reverse();
    let (mut out, mut steps) = (vec![], 0);
    while let Some(t) = rest.pop() {
        let Some(m) = macros.get(&t.s).filter(|_| !t.from.contains(&t.s)) else { out.push(t); continue };
        let mut with: Vec<Vec<Tok>> = vec![];
        if let Some(takes) = &m.takes {
            if rest.last().is_none_or(|n| !n.is(&["("])) { out.push(t); continue }
            rest.pop();
            let mut deep = 0;
            with.push(vec![]);
            loop {
                let Some(n) = rest.pop() else { return no(t.line, format!("a ) is missing after {}", t.s)) };
                match &*n.s {
                    ")" if deep == 0 => break,
                    "," if deep == 0 => { with.push(vec![]); continue }
                    "(" | "[" => deep += 1,
                    ")" | "]" => deep -= 1,
                    _ => {}
                }
                with.last_mut().unwrap().push(n);
            }
            if takes.is_empty() && with.len() == 1 && with[0].is_empty() { with.clear() }
            if takes.len() != with.len() { return no(t.line, format!("the macro {} takes {} values and gets {}", t.s, takes.len(), with.len())) }
            for w in &mut with { *w = put_in(std::mem::take(w), macros)? }
        }
        let mut from = t.from.clone();
        from.push(t.s.clone());
        let mut new = vec![];
        for b in &m.body {
            match m.takes.as_ref().and_then(|k| k.iter().position(|k| *k == b.s)) {
                Some(i) => new.extend(with[i].iter().cloned()),
                None => new.push(Tok { s: b.s.clone(), line: t.line, from: from.clone() }),
            }
        }
        steps += 1 + new.len();
        if steps > LONG || out.len() > LONG { return no(t.line, format!("the macro {} makes the text too long", t.s)) }
        rest.extend(new.into_iter().rev());
    }
    Ok(out)
}

// 2. Sums that are known before the shader runs, with the rules of the card for whole numbers.

#[derive(Clone, Copy, Debug, PartialEq)]
enum Num { I(i32), U(u32), F(f32), B(bool) }
use Num::*;

impl Num {
    fn f(self) -> f32 { match self { I(v) => v as f32, U(v) => v as f32, F(v) => v, B(v) => v as u8 as f32 } }
    fn i(self) -> i32 { match self { I(v) => v, U(v) => v as i32, F(v) => v as i32, B(v) => v as i32 } }
    fn yes(self) -> bool { match self { F(v) => v != 0.0, v => v.i() != 0 } }
    /// As a variable of this type holds it.
    fn to(self, kind: &str) -> Option<Num> {
        Some(match kind { "int" => I(self.i()), "uint" => U(match self { F(v) => v as u32, v => v.i() as u32 }), "float" => F(self.f()), "bool" => B(self.yes()), _ => return None })
    }
}

fn number(s: &str) -> Option<Num> {
    let low = s.to_ascii_lowercase();
    if let Some(h) = low.strip_prefix("0x") {
        let v = u32::from_str_radix(h.trim_end_matches('u'), 16).ok()?;
        return Some(if h.ends_with('u') || v > i32::MAX as u32 { U(v) } else { I(v as i32) });
    }
    if let Some(u) = low.strip_suffix('u') { return u.parse().ok().map(U) }
    if low.bytes().all(|b| b.is_ascii_digit()) {
        if low.len() > 1 && low.starts_with('0') { return i32::from_str_radix(&low, 8).ok().map(I) }
        return low.parse().ok().map(I);
    }
    low.trim_end_matches("lf").trim_end_matches('f').parse::<f32>().ok().map(F)
}

/// The value of an expression, if every name in it is known.
fn sum(t: &[Tok], known: &dyn Fn(&str) -> Option<Num>) -> Option<Num> {
    let mut at = Sum { t, i: 0, known };
    let v = at.all(0)?;
    (at.i == t.len()).then_some(v)
}

struct Sum<'a> {
    t: &'a [Tok],
    i: usize,
    known: &'a dyn Fn(&str) -> Option<Num>,
}

impl Sum<'_> {
    fn peek(&self) -> &str {
        self.t.get(self.i).map_or("", |t| &t.s)
    }
    fn eat(&mut self, s: &str) -> Option<()> {
        (self.peek() == s).then(|| self.i += 1)
    }
    fn one(&mut self) -> Option<Num> {
        let s = self.t.get(self.i)?.s.clone();
        self.i += 1;
        match &*s {
            "(" => { let v = self.all(0)?; self.eat(")")?; Some(v) }
            "-" => Some(match self.one()? { I(v) => I(v.wrapping_neg()), U(v) => U(v.wrapping_neg()), v => F(-v.f()) }),
            "+" => self.one(),
            "!" => Some(B(!self.one()?.yes())),
            "~" => Some(match self.one()? { U(v) => U(!v), v => I(!v.i()) }),
            "true" => Some(B(true)),
            "false" => Some(B(false)),
            w if word(w) && self.peek() == "(" => {
                self.i += 1;
                let a = self.all(0)?;
                let b = if self.eat(",").is_some() { Some(self.all(0)?) } else { None };
                self.eat(")")?;
                Some(match (w, b) {
                    ("int" | "uint" | "float" | "bool", None) => a.to(w)?,
                    ("floor", None) => F(a.f().floor()),
                    ("ceil", None) => F(a.f().ceil()),
                    ("abs", None) => match a { I(v) => I(v.wrapping_abs()), v => F(v.f().abs()) },
                    ("min", Some(b)) => match (a, b) { (I(a), I(b)) => I(a.min(b)), (a, b) => F(a.f().min(b.f())) },
                    ("max", Some(b)) => match (a, b) { (I(a), I(b)) => I(a.max(b)), (a, b) => F(a.f().max(b.f())) },
                    _ => return None,
                })
            }
            w if word(w) => (self.known)(w),
            w => number(w),
        }
    }
    fn all(&mut self, least: u8) -> Option<Num> {
        let mut a = self.one()?;
        loop {
            let op = self.peek().to_string();
            let op = op.as_str();
            let level = match op { "||" | "^^" => 1, "&&" => 2, "|" => 3, "^" => 4, "&" => 5, "==" | "!=" => 6, "<" | ">" | "<=" | ">=" => 7, "<<" | ">>" => 8, "+" | "-" => 9, "*" | "/" | "%" => 10, _ => return Some(a) };
            if level <= least { return Some(a) }
            self.i += 1;
            let b = self.all(level)?;
            macro_rules! either { ($a:expr, $b:expr) => { match op { "==" => return_b($a == $b), "!=" => return_b($a != $b), "<" => return_b($a < $b), ">" => return_b($a > $b), "<=" => return_b($a <= $b), ">=" => return_b($a >= $b), _ => None } } }
            fn return_b(b: bool) -> Option<Num> { Some(B(b)) }
            macro_rules! whole { ($k:ident, $a:expr, $b:expr) => { match op { "+" => $k($a.wrapping_add($b)), "-" => $k($a.wrapping_sub($b)), "*" => $k($a.wrapping_mul($b)), "/" => $k($a.checked_div($b)?), "%" => $k($a.checked_rem($b)?), "<<" => $k($a.wrapping_shl($b as u32)), ">>" => $k($a.wrapping_shr($b as u32)), "&" => $k($a & $b), "|" => $k($a | $b), _ => $k($a ^ $b) } } }
            a = match (op, a, b) {
                ("||", ..) => B(a.yes() || b.yes()),
                ("^^", ..) => B(a.yes() != b.yes()),
                ("&&", ..) => B(a.yes() && b.yes()),
                (_, F(_), _) | (_, _, F(_)) => { let (a, b) = (a.f(), b.f()); match either!(a, b) { Some(v) => v, None => F(match op { "+" => a + b, "-" => a - b, "*" => a * b, "/" => a / b, _ => return None }) } }
                (_, U(_), _) | (_, _, U(_)) => { let (a, b) = (a.i() as u32, b.i() as u32); match either!(a, b) { Some(v) => v, None => whole!(U, a, b) } }
                _ => { let (a, b) = (a.i(), b.i()); match either!(a, b) { Some(v) => v, None => whole!(I, a, b) } }
            };
        }
    }
}

// 3. Reading the program: what its loops need, who calls whom, and the same text for Metal.

struct Func {
    name: Rc<str>,
    takes: Vec<String>,
    outs: Vec<bool>,
    /// 0 for one that is only told beforehand.
    line: u32,
    /// Rounds of its own loops, and whom it calls.
    rounds: u64,
    calls: Vec<Call>,
}

struct Call {
    name: Rc<str>,
    /// The types of what is handed over, as far as they can be seen.
    takes: Vec<Option<String>>,
    times: u64,
    line: u32,
}

type Names = HashMap<Rc<str>, (String, Option<Num>)>;

struct Reader {
    t: Vec<Tok>,
    i: usize,
    out: String,
    line: u32,
    structs: Vec<Rc<str>>,
    /// The type of each name, and its value if it can never be another one. The first are those outside of all functions.
    names: Vec<Names>,
    funcs: Vec<Func>,
    /// How often the place that is being read is run.
    times: u64,
    count: u32,
    deep: usize,
    /// Parts of vectors that are handed to a function which changes them: these go through a variable, before and after the statement.
    before: Vec<String>,
    after: Vec<String>,
}

/// Where the bracket at from is closed.
fn close(t: &[Tok], from: usize) -> Option<usize> {
    let mut deep = 0;
    (from..t.len()).find(|i| {
        deep += t[*i].is(&["(", "["]) as i32 - t[*i].is(&[")", "]"]) as i32;
        deep == 0
    })
}

fn split<'a>(t: &'a [Tok], by: &str) -> Vec<&'a [Tok]> {
    let (mut deep, mut from, mut out) = (0, 0, vec![]);
    for (i, w) in t.iter().enumerate() {
        deep += w.is(&["(", "["]) as i32 - w.is(&[")", "]"]) as i32;
        if deep == 0 && &*w.s == by { out.push(&t[from..i]); from = i + 1 }
    }
    out.push(&t[from..]);
    out
}

/// Whether a name stands there as itself and not as the part of something.
fn names(t: &[Tok], i: usize, n: &str) -> bool {
    &*t[i].s == n && !(i > 0 && t[i - 1].is(&["."]))
}

fn changes(t: &[Tok]) -> Option<&Tok> {
    t.iter().find(|t| t.is(&ASSIGN) || t.is(&["++", "--"]))
}

const HOW: &str = "Write a loop with a counter of its own and an end that is a number, and leave it early with break: for (int i = 0; i < 64; i++) { if (done) break; ... }";

impl Reader {
    fn at(&self, k: usize) -> &str {
        self.t.get(self.i + k).map_or("", |t| &t.s)
    }
    fn now(&self) -> u32 {
        self.t.get(self.i).or(self.t.last()).map_or(1, |t| t.line)
    }
    fn put(&mut self, s: &str, line: u32) {
        while self.line < line { self.out.push('\n'); self.line += 1 }
        self.out.push(' ');
        self.out += s;
    }
    /// Takes this word and writes it.
    fn eat(&mut self, s: &str) -> Told<()> {
        if self.at(0) != s { return no(self.now(), if self.i < self.t.len() { format!("{s} is missing before {}", self.at(0)) } else { format!("{s} is missing at the end") }) }
        let l = self.now();
        self.put(s, l);
        self.i += 1;
        Ok(())
    }
    /// The words from here to the first of these that is not in brackets, which stays.
    fn until(&mut self, stop: &[&str]) -> Told<Vec<Tok>> {
        let (from, mut deep) = (self.i, 0);
        while let Some(t) = self.t.get(self.i) {
            if deep == 0 && t.is(stop) { return Ok(self.t[from..self.i].to_vec()) }
            deep += t.is(&["(", "["]) as i32 - t.is(&[")", "]"]) as i32;
            if t.is(&["{", "}"]) { return no(t.line, format!("{} stands where a {} is expected", t.s, stop[0])) }
            if t.is(&[";"]) { return no(t.line, format!("a {} is missing before this ;", if deep > 0 { ")" } else { stop[0] })) }
            if deep < 0 { return no(t.line, format!("there is one {} too many", t.s)) }
            self.i += 1;
        }
        no(self.now(), format!("{} is missing at the end", stop[0]))
    }
    fn known(&self, w: &str) -> bool {
        is(TYPES, w) || self.structs.iter().any(|s| &**s == w)
    }
    /// Whether something is made here: a type, and then a name.
    fn makes(&self) -> bool {
        if ["const", "highp", "mediump", "lowp", "precision", "uniform", "varying", "struct"].contains(&self.at(0)) { return true }
        let behind = if self.at(1) == "[" { close(&self.t, self.i + 1).map_or("", |e| self.t.get(e + 1).map_or("", |t| &t.s)) } else { self.at(1) };
        self.known(self.at(0)) && word(behind)
    }
    fn find(&self, w: &str) -> Option<&(String, Option<Num>)> {
        self.names.iter().rev().find_map(|n| n.get(w))
    }
    fn value(&self, w: &str) -> Option<Num> {
        self.find(w)?.1
    }
    fn name(&mut self, n: Rc<str>, kind: &str, v: Option<Num>) {
        self.names.last_mut().unwrap().insert(n, (kind.into(), v));
    }

    fn program(&mut self) -> Told<()> {
        while self.i < self.t.len() {
            if self.at(0) == ";" { self.i += 1; continue }
            while ["highp", "mediump", "lowp"].contains(&self.at(0)) { self.i += 1 }
            if self.known(self.at(0)) && word(self.at(1)) && self.at(2) == "(" { self.function()? } else if self.makes() { self.made(true)? } else {
                return no(self.now(), format!("{} cannot stand outside of a function", self.at(0)));
            }
        }
        Ok(())
    }

    fn function(&mut self) -> Told<()> {
        let (kind, line, name) = (self.at(0).to_string(), self.now(), self.t[self.i + 1].s.clone());
        self.i += 3;
        let takes = self.until(&[")"])?;
        self.i += 1;
        let (mut head, mut kinds, mut outs, mut own) = (vec![], vec![], vec![], HashMap::new());
        for p in split(&takes, ",").into_iter().filter(|p| !(p.is_empty() || p.len() == 1 && p[0].is(&["void"]))) {
            let (out, fixed) = (p.iter().any(|t| t.is(&["out", "inout"])), p.iter().any(|t| t.is(&["const"])));
            let p: Vec<Tok> = p.iter().filter(|t| !t.is(&["in", "out", "inout", "const", "highp", "mediump", "lowp"])).cloned().collect();
            if p.is_empty() || !self.known(&p[0].s) { return no(line, format!("{name} takes something without a type that is known{}", p.first().map_or(String::new(), |t| format!(": {}", t.s)))) }
            let kind = p[0].s.to_string();
            // Both float a[3] and float[3] a.
            let list = p.iter().position(|t| t.is(&["["])).and_then(|b| Some((b, close(&p, b)?)));
            let called = p.iter().enumerate().skip(1).find(|(i, t)| word(&t.s) && list.is_none_or(|(a, b)| *i < a || *i > b)).map(|(_, t)| t.s.clone());
            let shown = called.as_ref().map_or(String::new(), |c| own_word(c));
            head.push(match list {
                Some((a, b)) => format!("thread {}{} (&{shown})[{}]", if out { "" } else { "const " }, own_word(&kind), p[a + 1..b].iter().map(|t| &*t.s).collect::<Vec<_>>().join(" ")),
                None if out => format!("thread {} &{shown}", own_word(&kind)),
                None => format!("{}{} {shown}", if fixed { "const " } else { "" }, own_word(&kind)),
            });
            if let Some(c) = called { own.insert(c, (kind.clone(), None)); }
            kinds.push(kind);
            outs.push(out);
        }
        // Metal sees all functions at once, so one that is only told beforehand is left out. What it changes is wanted from here on.
        if self.at(0) == ";" {
            self.i += 1;
            self.funcs.push(Func { name, takes: kinds, outs, line: 0, rounds: 0, calls: vec![] });
            return Ok(());
        }
        self.put(&format!("{} {}({})", own_word(&kind), own_word(&name), head.join(", ")), line);
        self.funcs.push(Func { name, takes: kinds, outs, line, rounds: 0, calls: vec![] });
        self.names.push(own);
        self.times = 1;
        self.block()?;
        self.names.pop();
        Ok(())
    }

    fn block(&mut self) -> Told<()> {
        self.eat("{")?;
        self.names.push(HashMap::new());
        while self.at(0) != "}" {
            if self.i >= self.t.len() { return no(self.now(), "} is missing at the end") }
            self.statement()?;
        }
        self.names.pop();
        self.eat("}")
    }

    fn statement(&mut self) -> Told<()> {
        self.deep += 1;
        if self.deep > DEEP { return no(self.now(), "too many statements lie in each other") }
        let done = self.one_statement();
        self.deep -= 1;
        done
    }

    fn one_statement(&mut self) -> Told<()> {
        let line = self.now();
        match self.at(0) {
            "{" => self.block(),
            ";" => self.eat(";"),
            "if" | "switch" => {
                let w = self.at(0).to_string();
                self.eat(&w)?;
                self.eat("(")?;
                let t = self.until(&[")"])?;
                self.write(&t)?;
                self.eat(")")?;
                self.statement()?;
                if w == "if" && self.at(0) == "else" { self.eat("else")?; self.statement()? }
                Ok(())
            }
            "case" => { self.eat("case")?; let t = self.until(&[":"])?; self.write(&t)?; self.eat(":") }
            "default" => { self.eat("default")?; self.eat(":") }
            "return" => { self.eat("return")?; let t = self.until(&[";"])?; self.write(&t)?; self.eat(";") }
            "break" | "continue" => { let w = self.at(0).to_string(); self.eat(&w)?; self.eat(";") }
            "discard" => { self.i += 1; self.put("discard_fragment()", line); self.eat(";") }
            "while" | "do" => no(line, format!("a {} loop is not taken, since nobody can see that it ends, and one that does not would freeze the screen. {HOW}", self.at(0))),
            "for" => self.count(),
            "else" => no(line, "else without if"),
            _ if self.makes() => self.made(false),
            _ => {
                let t = self.until(&[";"])?;
                let from = self.out.len();
                self.write(&t)?;
                if !self.before.is_empty() {
                    let (a, b) = (std::mem::take(&mut self.before).concat(), std::mem::take(&mut self.after).concat());
                    self.out.insert_str(from, &format!(" {{ {a}"));
                    self.out += &format!("; {b} }}");
                }
                self.eat(";")
            }
        }
    }

    /// Something is made: numbers, lists, structs.
    fn made(&mut self, outside: bool) -> Told<()> {
        let (line, from) = (self.now(), self.out.len());
        let (mut fixed, mut gone) = (false, false);
        while ["const", "highp", "mediump", "lowp", "precision", "uniform", "varying"].contains(&self.at(0)) {
            fixed |= self.at(0) == "const";
            gone |= ["precision", "uniform", "varying"].contains(&self.at(0));
            self.i += 1;
        }
        if gone { self.until(&[";"])?; self.i += 1; return Ok(()) }
        if self.at(0) == "struct" {
            self.eat("struct")?;
            let Some(name) = self.t.get(self.i).filter(|t| word(&t.s)).map(|t| t.s.clone()) else { return no(line, "a struct needs a name") };
            self.put(&own_word(&name), line);
            self.i += 1;
            self.eat("{")?;
            self.names.push(HashMap::new());
            while self.at(0) != "}" {
                if !self.known(self.at(0)) && !["highp", "mediump", "lowp"].contains(&self.at(0)) { return no(self.now(), format!("a struct holds things with a type, and this is {}", self.at(0))) }
                self.made(false)?;
            }
            self.names.pop();
            self.eat("}")?;
            self.structs.push(name.clone());
            if self.at(0) == ";" { return self.eat(";") }
            // One is made at once: as if its type stood here again.
            self.put(";", line);
            self.i -= 1;
            self.t[self.i] = Tok { s: name, line: self.now(), from: vec![] };
        }
        if !self.known(self.at(0)) { return no(line, format!("{} is no type that is known", self.at(0))) }
        let kind = self.at(0).to_string();
        // A whole number may be the size of a list, which a member of a struct can only be if it is of the struct itself.
        self.put(&format!("{}{}", if fixed && outside && kind == "int" && self.at(1) != "[" { "static constexpr constant " } else if fixed { "const " } else { "" }, own_word(&kind)), line);
        self.i += 1;
        // A size that stands at the type goes behind each name, as C has it.
        let mut all = None;
        if self.at(0) == "[" { self.i += 1; all = Some(self.until(&["]"])?); self.i += 1 }
        loop {
            let Some(name) = self.t.get(self.i).filter(|t| word(&t.s)).cloned() else { return no(self.now(), format!("a name is missing after {kind}")) };
            if is(TYPES, &name.s) || is(CONTROL, &name.s) { return no(name.line, format!("{} is a word of the language and cannot be a name. Is a ; missing before it?", name.s)) }
            self.i += 1;
            let mut size = all.clone();
            if self.at(0) == "[" { self.i += 1; size = Some(self.until(&["]"])?); self.i += 1 }
            self.put(&own_word(&name.s), name.line);
            let given = if self.at(0) == "=" { self.i += 1; Some(self.until(&[",", ";"])?) } else { None };
            if let Some(s) = &size {
                self.put("[", name.line);
                // Without a size it is as long as what it is made from.
                match given.as_ref().and_then(|g| Some((g, g.iter().position(|t| t.is(&["("]))?))) {
                    Some((g, b)) if s.is_empty() => self.put(&split(&g[b + 1..g.len() - 1], ",").len().to_string(), name.line),
                    _ => self.write(s)?,
                }
                self.put("]", name.line);
            }
            let mut value = None;
            if let Some(g) = &given {
                self.put("=", name.line);
                self.write(g)?;
                if fixed && size.is_none() { value = sum(g, &|w| self.value(w)).and_then(|v| v.to(&kind)) }
            }
            self.name(name.s, &if size.is_some() { format!("{kind}[]") } else { kind.clone() }, value);
            if self.at(0) != "," { break }
            self.eat(",")?;
        }
        self.eat(";")?;
        if !self.before.is_empty() {
            let (a, b) = (std::mem::take(&mut self.before).concat(), std::mem::take(&mut self.after).concat());
            self.out.insert_str(from, &format!(" {a}"));
            self.out += &format!(" {b}");
        }
        Ok(())
    }

    /// A loop. Its counter is run here, to see that it ends and after how many rounds. In Metal the body only gets a copy of the counter that cannot be
    /// changed, or a second counter ends the loop, so what was seen here holds there.
    fn count(&mut self) -> Told<()> {
        let line = self.now();
        self.i += 1;
        if self.at(0) != "(" { return no(line, "( is missing after for") }
        self.i += 1;
        let first = self.until(&[";"])?;
        self.i += 1;
        let ends = self.until(&[";"])?;
        self.i += 1;
        let step = self.until(&[")"])?;
        self.i += 1;
        // The counters: name, type and the number that each begins with.
        let own = first.first().is_some_and(|t| is(TYPES, &t.s));
        let mut starts: Vec<(Rc<str>, String, Option<Num>)> = vec![];
        for p in split(&first[own as usize..], ",") {
            let Some(n) = p.first().filter(|t| word(&t.s)) else { continue };
            let kind = if own { first[0].s.to_string() } else { self.find(&n.s).map_or(String::new(), |n| n.0.clone()) };
            let v = if p.len() > 2 && p[1].is(&["="]) { sum(&p[2..], &|w| self.value(w)).and_then(|v| v.to(&kind)) } else { None };
            starts.push((n.s.clone(), kind, v));
        }
        if let Some(t) = changes(&ends) { return no(t.line, format!("the condition of this loop changes something with {}, so its end cannot be seen. {HOW}", t.s)) }
        let (c, kind, n) = match self.rounds_of(&starts, &ends, &step, line) {
            Ok(found) => found,
            Err(why) => return no(line, if why.contains("break") { why } else { format!("{why}. {HOW}") }),
        };
        if !own && self.names[0].contains_key(&c) { return no(line, format!("the counter {c} belongs to all functions, so another one may change it. Write for (int {c} = 0; ...)")) }
        self.count += 1;
        let id = self.count;
        self.names.push(HashMap::new());
        let hidden: Rc<str> = format!("e2d_c{id}").into();
        let head = |t: &[Tok]| -> Vec<Tok> { (0..t.len()).map(|i| if own && names(t, i, &c) { Tok { s: hidden.clone(), ..t[i].clone() } } else { t[i].clone() }).collect() };
        if own { for s in &starts { self.name(s.0.clone(), &s.1, None) } }
        self.put(&if own { "for (".to_string() } else { format!("{{ int e2d_n{id} = 0; for (") }, line);
        self.write(&head(&first))?;
        self.put(&if own { ";".to_string() } else { format!("; e2d_n{id}++ < {n} && (") }, line);
        self.write(&head(&ends))?;
        self.put(if own { ";" } else { ");" }, line);
        self.write(&head(&step))?;
        self.put(")", line);
        if !self.before.is_empty() { return no(line, "a part such as p.xz cannot be handed to a function that changes it in the head of a loop") }
        if own { self.put(&format!("{{ const {kind} {} = {hidden};", own_word(&c)), line) }
        let was = self.times;
        self.times = self.times.saturating_mul(n.max(1));
        if self.times > ROUNDS { return no(line, format!("the loops in each other need {} rounds for one pixel, and {ROUNDS} is the most. Take fewer steps", self.times)) }
        let f = self.funcs.last_mut().unwrap();
        f.rounds = f.rounds.saturating_add(self.times);
        let from = self.i;
        self.statement()?;
        // Metal would see it too, but says it less well.
        let body = &self.t[from..self.i];
        for i in 0..body.len() {
            let near = |k: usize, any: &[&str]| body.get(k).is_some_and(|t| t.is(any));
            if names(body, i, &c) && (near(i + 1, &["++", "--"]) || near(i + 1, &ASSIGN) && !(i > 0 && is(TYPES, &body[i - 1].s)) || i > 0 && near(i - 1, &["++", "--"])) {
                return no(body[i].line, format!("the body of this loop changes its counter {c}, so its end cannot be seen. Let the head count, and use another variable in the body"));
            }
        }
        self.times = was;
        self.names.pop();
        let l = self.line;
        self.put("}", l);
        Ok(())
    }

    /// The counter of a loop, its type, and how many rounds it goes at the most, or why that cannot be seen.
    fn rounds_of(&self, starts: &[(Rc<str>, String, Option<Num>)], ends: &[Tok], step: &[Tok], line: u32) -> Told<(Rc<str>, String, u64)> {
        // One part of the condition must be enough by itself: one name that counts, and numbers. Less than the smaller of two is less than each.
        let mut parts: Vec<Vec<Tok>> = split(ends, "&&").iter().map(|p| p.to_vec()).collect();
        for p in parts.clone() {
            if let Some(m) = p.iter().position(|t| t.is(&["min"])).filter(|m| *m > 0 && p[m - 1].is(&["<", "<="]) && p.get(m + 1).is_some_and(|t| t.is(&["("])) && close(&p, m + 1) == Some(p.len() - 1)) {
                parts.extend(split(&p[m + 2..p.len() - 1], ",").into_iter().map(|a| [&p[..m], a].concat()));
            }
        }
        // A function may change what is handed to it.
        let sly = |p: &[Tok], c: &str| (0..p.len()).any(|i| names(p, i, c)) && (changes(p).is_some() || p.iter().any(|t| self.funcs.iter().any(|f| f.name == t.s && f.outs.contains(&true))));
        let mut why = "the end of this loop cannot be seen".to_string();
        for p in &parts {
            let open: Vec<&Rc<str>> = (0..p.len()).filter(|i| word(&p[*i].s) && names(p, *i, &p[*i].s) && p.get(i + 1).is_none_or(|n| !n.is(&["("])) && !p[*i].is(&["true", "false"]) && (starts.iter().any(|s| s.0 == p[*i].s) || self.value(&p[*i].s).is_none())).map(|i| &p[i].s).collect();
            let Some((c, kind, begins)) = open.iter().find_map(|o| starts.iter().find(|s| s.0 == **o)) else {
                if let Some(o) = open.first() { why = format!("the end of this loop cannot be seen: {o} gets no number at the start of the loop") }
                continue;
            };
            if let Some(o) = open.iter().find(|o| ***o != *c) {
                why = format!("the end of this loop cannot be seen, since {o} is not a number that is fixed. Write a number, a const or a #define there, and leave with break: for ({kind} {c} = ...; {c} < {}; ...) {{ if ({c} >= {kind}({o})) break; ... }}", if kind == "float" { "100.0" } else { "100" });
                continue;
            }
            let Some(mut v) = *begins else { why = format!("the end of this loop cannot be seen: its counter {c} does not begin with a number that is fixed"); continue };
            let (moves, others): (Vec<&[Tok]>, Vec<&[Tok]>) = split(step, ",").into_iter().partition(|p| p.len() > 1 && p[0].s == *c && (p[1].is(&ASSIGN) || p.len() == 2) || p.len() == 2 && p[1].s == *c);
            let [m] = moves[..] else { why = format!("the end of this loop cannot be seen: the last part of its head must move the counter {c} once, as in {c}++"); continue };
            if others.iter().any(|p| sly(p, c)) || split(ends, "&&").iter().any(|p| sly(p, c)) { why = format!("the end of this loop cannot be seen: its head changes the counter {c} in more than one place"); continue }
            let word = |s: &str| Tok { s: s.into(), line, from: vec![] };
            let moved = if m.len() == 2 {
                if !(m[0].is(&["++", "--"]) || m[1].is(&["++", "--"])) { continue }
                vec![word(c), word(if m.iter().any(|t| t.is(&["++"])) { "+" } else { "-" }), word("1")]
            } else if m[1].is(&["="]) { m[2..].to_vec() } else {
                [vec![word(c), word(&m[1].s[..m[1].s.len() - 1]), word("(")], m[2..].to_vec(), vec![word(")")]].concat()
            };
            let with = |t: &[Tok], v: Num| sum(t, &|w| if *w == **c { Some(v) } else { self.value(w) });
            let mut n = 0;
            loop {
                match with(p, v) { Some(on) if on.yes() => {} Some(_) => return Ok((c.clone(), kind.clone(), n)), None => break }
                n += 1;
                if n > ROUNDS { why = format!("this loop does not end within {ROUNDS} rounds, which is the most, or it never ends"); break }
                match with(&moved, v).and_then(|v| v.to(kind)) { Some(w) => v = w, None => { why = format!("the end of this loop cannot be seen: the step of its counter {c} is not a number that is fixed"); break } }
            }
        }
        Err(why)
    }

    /// The type of what is handed over, if that can be seen at once.
    fn kind_of(&self, t: &[Tok]) -> Option<String> {
        match t {
            [n] if word(&n.s) => self.find(&n.s).map(|n| n.0.clone()),
            [n] => number(&n.s).map(|n| match n { I(_) => "int", U(_) => "uint", _ => "float" }.to_string()),
            [n, d, p] if d.is(&["."]) => self.find(&n.s).filter(|k| k.0.starts_with("vec")).map(|_| if p.s.len() == 1 { "float".into() } else { format!("vec{}", p.s.len()) }),
            [n, b, ..] if b.is(&["("]) && is(TYPES, &n.s) => (close(t, 1) == Some(t.len() - 1)).then(|| n.s.to_string()),
            _ => None,
        }
    }

    /// An expression, in the words of Metal.
    fn write(&mut self, t: &[Tok]) -> Told<()> {
        let level = |t: &[Tok], hit: &dyn Fn(&Tok) -> bool| { let mut deep = 0; t.iter().position(|w| { deep += w.is(&["(", "["]) as i32 - w.is(&[")", "]"]) as i32; deep == 0 && hit(w) }) };
        // Metal has no *= of a vector by a matrix.
        if let Some(k) = level(t, &|w| w.is(&["*="])) {
            let mut from = 0;
            while let Some(p) = level(&t[from..k], &|w| w.is(&[",", "?", ":"]) || w.is(&ASSIGN)) { from += p + 1 }
            let left = &t[from..k];
            if !left.iter().any(|w| w.is(&["++", "--", "("])) {
                let to = level(&t[k + 1..], &|w| w.is(&[","])).map_or(t.len(), |p| k + 1 + p);
                self.write(&t[..k])?;
                self.put("=", t[k].line);
                self.write(left)?;
                self.put("* (", t[k].line);
                self.write(&t[k + 1..to])?;
                self.put(")", t[k].line);
                return self.write(&t[to..]);
            }
        }
        let mut i = 0;
        while i < t.len() {
            let (s, line) = (t[i].s.clone(), t[i].line);
            let next = t.get(i + 1).map_or("", |n| &n.s);
            if &*s == "[" && next == "[" { return no(line, "[[ is not known in a shader") }
            if t[i].is(&["(", "["]) {
                let Some(end) = close(t, i) else { return no(line, format!("{s} is never closed")) };
                self.put(&s, line);
                self.write(&t[i + 1..end])?;
                self.put(&t[end].s, t[end].line);
                i = end + 1;
                continue;
            }
            if !word(&s) { self.put(if &*s == "^^" { "!=" } else { s.strip_suffix("lf").unwrap_or(&s) }, line); i += 1; continue }
            if i > 0 && t[i - 1].is(&["."]) {
                // The third way to name the parts of a vector, which Metal lacks.
                let part = s.len() <= 4 && s.chars().all(|c| "stpq".contains(c)) && !self.t.windows(2).any(|w| self.known(&w[0].s) && w[1].s == s && !w[0].is(&["return"]) && !self.structs.is_empty());
                self.put(&if part { s.chars().map(|c| match c { 's' => 'x', 't' => 'y', 'p' => 'z', _ => 'w' }).collect() } else { own_word(&s) }, line);
                i += 1;
                continue;
            }
            if is(MISSING, &s) && self.find(&s).is_none() { return no(line, format!("there is no {s} here. There are iResolution, iTime, iFrame, iMouse, iChannel0 (what lies under the node) and your own \"values\"")) }
            if is(CONTROL, &s) && !t[i].is(&["true", "false"]) { return no(line, format!("{s} stands in the middle of an expression. Is a ; missing before it?")) }
            let known = self.known(&s);
            // float[3](a, b, c), and Ray(a, b) of a struct, are written with { }.
            let list = if known && next == "[" { close(t, i + 1).map(|e| e + 1).filter(|e| t.get(*e).is_some_and(|n| n.is(&["("]))) } else { (known && !is(TYPES, &s) && next == "(").then_some(i + 1) };
            if let Some((from, to)) = list.and_then(|f| Some((f, close(t, f)?))) {
                self.put(&if next == "[" { "{".to_string() } else { format!("{} {{", own_word(&s)) }, line);
                self.write(&t[from + 1..to])?;
                self.put("}", t[to].line);
                i = to + 1;
                continue;
            }
            if next == "(" && !known && let Some(end) = close(t, i + 1) {
                self.call(&s, if end == i + 2 { vec![] } else { split(&t[i + 2..end], ",") }, line)?;
                self.put(")", t[end].line);
                i = end + 1;
                continue;
            }
            self.put(&if next == "(" && t[i].is(&["vec2", "vec3", "mat2"]) { format!("e2d_{s}") } else { own_word(&s) }, line);
            i += 1;
        }
        Ok(())
    }

    /// A call but for its last bracket. Part of a vector cannot be handed to a function that changes it, so it goes through a variable.
    fn call(&mut self, s: &Rc<str>, given: Vec<&[Tok]>, line: u32) -> Told<()> {
        let takes: Vec<Option<String>> = given.iter().map(|g| self.kind_of(g)).collect();
        let meant = self.meant(s, &takes).first().map(|f| (self.funcs[*f].outs.clone(), self.funcs[*f].takes.clone()));
        let times = self.times;
        if let Some(f) = self.funcs.last_mut() { f.calls.push(Call { name: s.clone(), takes, times, line }) }
        self.put(&own_word(s), line);
        self.put("(", line);
        for (n, g) in given.iter().enumerate() {
            if n > 0 { self.put(",", line) }
            let part = g.len() > 2 && g[g.len() - 2].is(&["."]) && g.last().unwrap().s.chars().all(|c| "xyzwrgbastpq".contains(c));
            let Some((outs, takes)) = meant.as_ref().filter(|m| part && m.0.get(n) == Some(&true)) else { self.write(g)?; continue };
            debug_assert!(outs.len() == takes.len());
            self.count += 1;
            let (name, at) = (format!("e2d_p{}", self.count), self.out.len());
            let was = self.line;
            self.write(g)?;
            let text = self.out.split_off(at).replace('\n', " ");
            self.line = was;
            self.before.push(format!("{} {name} = {text}; ", own_word(&takes[n])));
            self.after.push(format!("{text} = {name}; "));
            self.put(&name, line);
        }
        Ok(())
    }

    /// The functions that such a call can mean.
    fn meant(&self, name: &str, takes: &[Option<String>]) -> Vec<usize> {
        let all: Vec<usize> = (0..self.funcs.len()).filter(|f| &*self.funcs[*f].name == name && self.funcs[*f].takes.len() == takes.len()).collect();
        let exact: Vec<usize> = all.iter().copied().filter(|f| self.funcs[*f].takes.iter().zip(takes).all(|(a, b)| b.as_ref() == Some(a))).collect();
        if exact.is_empty() { all } else { exact }
    }

    /// The rounds of a function with all that it calls. None may come back to itself, which no card can do.
    fn rounds(&self, f: usize, path: &mut Vec<usize>, done: &mut HashMap<usize, u64>) -> Told<u64> {
        if let Some(n) = done.get(&f) { return Ok(*n) }
        path.push(f);
        let mut all = self.funcs[f].rounds;
        for c in &self.funcs[f].calls {
            let mut most = 0;
            for g in self.meant(&c.name, &c.takes).into_iter().filter(|g| self.funcs[*g].line > 0) {
                if let Some(p) = path.iter().position(|p| *p == g) {
                    let way: Vec<&str> = path[p..].iter().chain([&g]).map(|f| &*self.funcs[*f].name).collect();
                    return no(c.line, format!("{} calls itself ({}), which no graphics card can do. Write it as a loop, or, if these are functions of the same name, give each a name of its own", way[0], way.join(" > ")));
                }
                most = most.max(self.rounds(g, path, done)?);
            }
            all = all.saturating_add(c.times.saturating_mul(most));
        }
        path.pop();
        done.insert(f, all);
        Ok(all)
    }
}

fn own_word(w: &str) -> String {
    if is(KEPT, w) || w.starts_with("__") { format!("{w}_") } else { w.into() }
}

/// Reads an author's text and says what is wrong with it, or gives it back for Metal, line by line.
pub fn check(code: &str, values: &[&str]) -> Result<String, String> {
    if values.len() > 500 { return Err(format!("there are {} values, and 500 is the most", values.len())) }
    for n in values {
        if !word(n) || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { return Err(format!("\"{n}\" cannot be the name of a value: it is made of letters, digits and _")) }
        if [TYPES, CONTROL, OURS, MISSING, BUILT].iter().any(|l| is(l, n)) || n.starts_with("gl_") || n.starts_with("e2d_") { return Err(format!("\"{n}\" is a word of the shader language and cannot be the name of a value. Take another name, such as \"my_{n}\"")) }
    }
    let mut r = Reader { t: read(code)?, i: 0, out: String::new(), line: 1, structs: vec![], names: vec![HashMap::new()], funcs: vec![], times: 1, count: 0, deep: 0, before: vec![], after: vec![] };
    if let Some(t) = r.t.iter().find(|t| t.s.starts_with("e2d_")) { return no(t.line, format!("{} begins with e2d_, which belongs to the engine", t.s)) }
    values.iter().for_each(|v| r.name((*v).into(), "float", None));
    [("iResolution", "vec3"), ("iMouse", "vec4"), ("iTime", "float"), ("iFrame", "int"), ("iChannel0", "sampler2D")].iter().for_each(|(n, k)| r.name((*n).into(), k, None));
    r.program()?;
    let Some(main) = r.funcs.iter().position(|f| &*f.name == "mainImage" && f.line > 0) else { return Err("there is no void mainImage(out vec4 fragColor, in vec2 fragCoord)".into()) };
    let line = r.funcs[main].line;
    if r.funcs[main].takes != ["vec4", "vec2"] || r.funcs[main].outs != [true, false] { return no(line, "it must be void mainImage(out vec4 fragColor, in vec2 fragCoord)") }
    let mut done = HashMap::new();
    for f in 0..r.funcs.len() { r.rounds(f, &mut vec![], &mut done)?; }
    if done[&main] > ROUNDS { return no(line, format!("all loops together, with those of the functions that are called, need up to {} rounds for one pixel, and {ROUNDS} is the most. Take fewer steps", done[&main])) }
    Ok(r.out)
}

/// The whole program for one shader. The author's text is inside a struct, so its functions see the time, the picture and the values.
/// The numbers are those of gpu.rs: 13 of the engine, and then the values.
pub fn program(code: &str, values: &[&str]) -> Result<String, String> {
    let own = check(code, values)?;
    let members: String = values.iter().map(|n| format!("float {};", own_word(n))).collect();
    let set: String = values.iter().enumerate().map(|(i, n)| format!("{} = e2d_v[{}];", own_word(n), i + 13)).collect();
    Ok(format!(
        "{WORDS}struct e2d_Shader {{ vec3 iResolution; vec4 iMouse; float iTime; int iFrame; sampler2D iChannel0; vec3 iChannelResolution[1]; {members}
e2d_Shader(constant float *e2d_v, texture2d<float> e2d_t) : iResolution(e2d_v[0], e2d_v[1], 1), iMouse(e2d_v[2], e2d_v[3], e2d_v[2], e2d_v[3]), iTime(e2d_v[4]), iFrame(int(e2d_v[4] * 60)),
iChannel0{{ e2d_t, float2(e2d_v[7], e2d_v[8]), float2(e2d_v[9], e2d_v[10]), float2(e2d_v[11], e2d_v[12]), float2(e2d_v[0], e2d_v[1]) }} {{ iChannelResolution[0] = iResolution; {set} }}
vec4 texture(sampler2D t, vec2 uv, float e2d_bias = 0) {{ constexpr sampler s(filter::linear); return t.t.sample(s, t.of(uv)); }}
vec4 textureLod(sampler2D t, vec2 uv, float l) {{ constexpr sampler s(filter::linear, mip_filter::linear); return t.t.sample(s, t.of(uv), level(l)); }}
ivec2 textureSize(sampler2D t, int) {{ return ivec2(t.full); }}
vec4 texelFetch(sampler2D t, ivec2 at, int) {{ constexpr sampler s(filter::nearest); return t.t.sample(s, t.of((float2(at) + 0.5) / t.full)); }}
#line 1 \"shader\"
{own}
#line 1 \"engine\"
}};
fragment float4 e2d_paint(float4 at [[position]], constant float *v [[buffer(0)]], texture2d<float> t [[texture(0)]]) {{
e2d_Shader e(v, t); vec4 c = vec4(0, 0, 0, 1); e.mainImage(c, vec2(at.x + v[5], v[1] - at.y - v[6])); float a = clamp(c.a, 0.0, 1.0); return vec4(c.xyz * a, a); }}"
    ))
}

/// Of all that the compiler says, only the errors in the author's text, as "line 3: ...", in the words of GLSL.
pub fn faults(all: &str) -> String {
    let own: Vec<String> = all.lines().filter_map(|l| l.split_once("shader:")?.1.split_once(": error: ").map(|(at, what)| {
        let mut what = what.to_string();
        for (a, b) in [("float2x2", "mat2"), ("float3x3", "mat3"), ("float4x4", "mat4"), ("float2", "vec2"), ("float3", "vec3"), ("float4", "vec4"), ("metal::", ""), ("e2d_Shader::", ""), ("e2d_", ""), ("thread ", "")] { what = what.replace(a, b) }
        if what.contains("cannot assign to variable") && what.contains("const-qualified") { what += ". The counter of a loop can only be changed in the head of the loop" }
        format!("line {}: {what}", at.split(':').next().unwrap_or("?"))
    })).collect();
    if own.is_empty() { all.into() } else { own.join("\n") }
}
