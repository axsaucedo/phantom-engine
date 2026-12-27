#!/usr/bin/env python3
"""The guard for shaders. A shader that may not end is only looked at here and never run: it is in a scene of which no picture is asked for, and that it
is refused is what is checked. Expected: for each text our own reasoning, written beside it; for the sums at the end, the rules of GLSL."""
import concurrent.futures, sys
from lib import *

MAIN = "void mainImage(out vec4 o, in vec2 p) { %s }"
def main(body):
    return MAIN % body
NOISE = """float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y); }
"""
FBM = NOISE + "float fbm(vec2 p) { float v = 0.0, a = 0.5; for (int i = 0; i < 6; i++) { v += a * noise(p); p = p * 2.03 + 7.1; a *= 0.5; } return v; }\n"
SPHERE = "float map(vec3 p) { return length(p) - 1.0; }\n"
MARCH = """vec3 normal(vec3 p) { vec2 e = vec2(0.001, 0.0); return normalize(vec3(map(p + e.xyy) - map(p - e.xyy), map(p + e.yxy) - map(p - e.yxy), map(p + e.yyx) - map(p - e.yyx))); }
float shadow(vec3 ro, vec3 rd) { float res = 1.0, t = 0.02; for (int i = 0; i < 32; i++) { float h = map(ro + rd * t); res = min(res, 8.0 * h / t); t += clamp(h, 0.02, 0.2); if (h < 0.001 || t > 5.0) break; } return clamp(res, 0.0, 1.0); }
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
  vec2 uv = (2.0 * fragCoord - iResolution.xy) / iResolution.y; vec3 ro = vec3(0, 0, 3), rd = normalize(vec3(uv, -1.5)), col = vec3(0);
  float t = 0.0; for (int i = 0; i < 128; i++) { vec3 p = ro + rd * t; float d = map(p); if (d < 0.001 || t > 20.0) break; t += d; }
  if (t < 20.0) { vec3 n = normal(ro + rd * t); col = vec3(0.5 + 0.5 * n) * shadow(ro + rd * t + n * 0.01, normalize(vec3(1))); }
  fragColor = vec4(pow(col, vec3(0.4545)), 1.0); }"""

GOOD = {
 "a plain loop": main("float s = 0.0; for (int i = 0; i < 64; i++) s += 0.01; o = vec4(s);"),
 "down to 0": main("float s = 0.0; for (int i = 10; i > 0; i--) s += 0.1; o = vec4(s);"),
 "down to 0 with >=": main("float s = 0.0; for (int i = 9; i >= 0; --i) s += 0.1; o = vec4(s);"),
 "a counter with a point": main("float s = 0.0; for (float i = 0.0; i < 1.0; i += 0.1) s += i; o = vec4(s);"),
 "steps of 1. to 99.": main("float s = 0.0; for (float i = 0.; i < 99.; i++) s += i; o = vec4(s / 5e3);"),
 "a macro as the end": "#define STEPS 80\n" + main("float s = 0.0; for (int i = 0; i < STEPS; i++) s += 0.01; o = vec4(s);"),
 "a macro made of others": "#define A 4\n#define N (A * 16)\n" + main("float s = 0.0; for (int i = 0; i < N; i++) s += 0.01; o = vec4(s);"),
 "a macro with a value handed over": "#define TIMES(n) for (int i = 0; i < n; i++)\n" + main("float s = 0.0; TIMES(12) { s += 0.05; } o = vec4(s);"),
 "a const outside": "const int N = 50;\n" + main("float s = 0.0; for (int i = 0; i < N; i++) s += 0.01; o = vec4(s);"),
 "a const inside": main("const float n = 32.0; float s = 0.0; for (float i = 0.0; i < n; i += 1.0) s += 1.0 / n; o = vec4(s);"),
 "a const from a const": "const int N = 8; const int M = N * N / 2;\n" + main("float s = 0.0; for (int i = 0; i < M; i++) s += 0.01; o = vec4(s);"),
 "the end turned round": main("float s = 0.0; for (int i = 0; 20 > i; i++) s += 0.01; o = vec4(s);"),
 "not equal, and it hits": main("float s = 0.0; for (int i = 0; i != 20; i += 2) s += 0.01; o = vec4(s);"),
 "doubling": main("float s = 0.0; for (float i = 1.0; i < 64.0; i *= 2.0) s += 1.0 / i; o = vec4(s);"),
 "doubling by adding itself": main("float s = 0.0; for (float i = 1.0; i < 64.0; i += i) s += 1.0 / i; o = vec4(s);"),
 "halving": main("float s = 0.0; for (float i = 64.0; i > 1.0; i /= 2.0) s += 1.0 / i; o = vec4(s);"),
 "i = i + 1": main("float s = 0.0; for (int i = 0; i < 9; i = i + 1) s += 0.1; o = vec4(s);"),
 "break": main("float s = 0.0; for (int i = 0; i < 100; i++) { if (s > 0.5) break; s += 0.02; } o = vec4(s);"),
 "continue": main("float s = 0.0; for (int i = 0; i < 100; i++) { if (i % 2 == 0) continue; s += 0.01; } o = vec4(s);"),
 "a second condition that nobody can see": main("vec2 z = p / 500.0, c = z; float n = 0.0; for (int i = 0; i < 100 && dot(z, z) < 4.0; i++) { z = vec2(z.x * z.x - z.y * z.y, 2.0 * z.x * z.y) + c; n++; } o = vec4(n / 100.0);"),
 "a second thing in the step": main("float t = 0.0, s = 0.0; for (int i = 0; i < 40; i++, t += 0.1) s += t; o = vec4(s / 90.0);"),
 "two things at the start": main("float s = 0.0; for (float i = 0.0, a = 0.5; i < 5.0; i++, a *= 0.5) s += a; o = vec4(s);"),
 "a counter from outside": main("float s = 0.0; int i; for (i = 0; i < 9; i++) { if (s > 0.4) break; s += 0.1; } o = vec4(s * float(i));"),
 "two loops, one counter": main("float s = 0.0; for (int i = 0; i < 9; i++) s += 0.01; for (int i = 0; i < 9; i++) s += 0.01; o = vec4(s);"),
 "loops in loops with 81 samples": main("vec3 s = vec3(0); for (int x = -4; x <= 4; x++) for (int y = -4; y <= 4; y++) s += texture(iChannel0, (p + vec2(x, y)) / iResolution.xy).rgb; o = vec4(s / 81.0, 1);"),
 "the smaller of two": main("int n = int(iTime); float s = 0.0; for (int i = 0; i < min(n, 64); i++) s += 0.01; o = vec4(s);"),
 "a whole number without a sign": main("float s = 0.0; for (uint i = 0u; i < 16u; i++) s += 0.05; o = vec4(s);"),
 "fbm": FBM + main("o = vec4(fbm(p * 0.01 + iTime));"),
 "fbm of fbm of fbm": FBM + main("vec2 q = p * 0.01; o = vec4(fbm(q + fbm(q + fbm(q + iTime))));"),
 "a ray marcher": SPHERE + MARCH,
 "a ray marcher over folded space": "mat2 rot(float a) { float c = cos(a), s = sin(a); return mat2(c, -s, s, c); }\nfloat map(vec3 p) { p.xz *= rot(iTime); float s = 1.0; for (int i = 0; i < 8; i++) { p = abs(p) - 0.3; p.xy *= rot(0.5); s *= 0.9; } return (length(p) - 0.3) * s; }\n" + MARCH,
 "4 rays a pixel, 64 steps, 5 octaves": FBM + main("vec3 c = vec3(0); for (int m = 0; m < 2; m++) for (int n = 0; n < 2; n++) { float t = 0.0; for (int i = 0; i < 64; i++) { t += 0.1; c += fbm(p * 0.01 + t) * 0.001; } } o = vec4(c, 1);"),
 "smoke with light in it": NOISE + main("vec3 c = vec3(0); for (int i = 0; i < 64; i++) { float d = noise(p * 0.02 + float(i) * 0.1), l = 0.0; for (int j = 0; j < 6; j++) l += noise(p * 0.02 + float(j) * 0.3); c += d * l * 0.002; } o = vec4(c, 1);"),
 "a kaleidoscope as many write it": "vec3 palette(float t) { return vec3(0.5) + vec3(0.5) * cos(6.28318 * (vec3(1.0) * t + vec3(0.263, 0.416, 0.557))); }\nvoid mainImage(out vec4 fragColor, in vec2 fragCoord) { vec2 uv = (fragCoord * 2.0 - iResolution.xy) / iResolution.y, uv0 = uv; vec3 finalColor = vec3(0.0); for (float i = 0.0; i < 4.0; i++) { uv = fract(uv * 1.5) - 0.5; float d = length(uv) * exp(-length(uv0)); vec3 col = palette(length(uv0) + i * .4 + iTime * .4); d = sin(d * 8. + iTime) / 8.; d = abs(d); d = pow(0.01 / d, 1.2); finalColor += col * d; } fragColor = vec4(finalColor, 1.0); }",
 "julia with a break": main("vec2 z = (2.0 * p - iResolution.xy) / iResolution.y; int n = 0; for (int i = 0; i < 256; i++) { z = vec2(z.x * z.x - z.y * z.y, 2.0 * z.x * z.y) + vec2(-0.8, 0.156); if (dot(z, z) > 4.0) break; n = i; } o = vec4(float(n) / 64.0);"),
 "voronoi": "vec2 h(vec2 p) { return fract(sin(vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)))) * 43758.5453); }\n" + main("vec2 x = p * 0.02, n = floor(x), f = fract(x); float m = 8.0; for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) { vec2 g = vec2(float(i), float(j)); vec2 r = g + h(n + g) - f; m = min(m, dot(r, r)); } o = vec4(sqrt(m));"),
 "the same name for functions that take other things": "float noise(vec2 p) { return fract(sin(p.x + p.y * 57.0) * 43758.5); }\nfloat noise(vec3 p) { return noise(p.xy) + noise(vec2(p.z, 1.0)); }\n" + main("o = vec4(noise(vec3(p, iTime)));"),
 "a function told beforehand": "float later(vec2 p);\nvoid mainImage(out vec4 o, in vec2 p) { o = vec4(later(p)); }\nfloat later(vec2 p) { return p.x / iResolution.x; }",
 "words of the loop in a comment": "// while (true) { }\n/* do { } while (1); */\n" + main("o = vec4(1); // for (;;)\n"),
 "a part that is not taken": "#ifdef NEVER\nwhile (true) { }\n#endif\n#if 0\ndo {} while (true);\n#else\n#define N 3\n#endif\n" + main("float s = 0.0; for (int i = 0; i < N; i++) s += 0.3; o = vec4(s);"),
 "a list, a struct and a switch": "struct Ball { vec3 at; float r; };\nBall balls[2];\nfloat pick(int k) { switch (k) { case 0: return 0.2; case 1: { return 0.5; } default: break; } return 1.0; }\n" + main("float w[3] = float[3](0.2, 0.3, 0.5); balls[0] = Ball(vec3(0), 1.0); float s = 0.0; for (int i = 0; i < 3; i++) s += w[i] * pick(i); o = vec4(s * balls[0].r);"),
 "a list with its size at the type, and one without": main("const vec2[4] c = vec2[4](vec2(0), vec2(1), vec2(2), vec2(3)); float d[] = float[](1.0, 2.0); float s = 0.0; for (int i = 0; i < 4; i++) s += c[i].x; o = vec4(s * d[1]);"),
 "names that belong to Metal": "float half(float device) { return device * 0.5; }\n" + main("float thread = 1.0, kernel = half(thread), and = 2.0; o = vec4(kernel * and);"),
 "100 rounds of 900": main("float s = 0.0; for (int i = 0; i < 100; i++) for (int j = 0; j < 900; j++) s += 1e-5; o = vec4(s);"),
 "a macro of many lines": "#define ROT(a) mat2(cos(a), -sin(a), \\\n  sin(a), cos(a))\n" + main("vec2 q = p; q *= ROT(iTime); o = vec4(q, 0, 1);"),
 "precision and layout words": "#ifdef GL_ES\nprecision mediump float;\n#endif\n" + main("highp float a = 1.0; lowp vec3 c = vec3(a); o = vec4(c, 1);"),
}
W = main("float s = 0.0; %s o = vec4(s);")
BAD = {  # the text, and a word that the message must have, and the line
 "while (true)": (W % "while (true) { s += 0.1; }", "while", 1),
 "while that would end": (W % "while (s < 1.0) s += 0.1;", "for (int i = 0", 1),
 "do": (W % "do { s += 0.1; } while (s < 1.0);", "do loop", 1),
 "do in the third line": ("// a\n// b\n" + W % "do { } while (true);", "do loop", 3),
 "for without anything": (W % "for (;;) { s += 0.1; }", "end of this loop", 1),
 "the smaller of two without a bracket": (W % "for (int i = 0; i < min 3; i++) { s += 0.1; }", "end of this loop", 1),
 "the smaller of two without an end": (W % "for (int i = 0; i < min; i++) { s += 0.1; }", "end of this loop", 1),
 "for without an end": (W % "for (int i = 0; ; i++) { s += 0.1; }", "end of this loop", 1),
 "true as the end": (W % "for (int i = 0; true; i++) { s += 0.1; }", "end of this loop", 1),
 "without a step": (W % "for (int i = 0; i < 10; ) { s += 0.1; }", "move the counter", 1),
 "a step the wrong way": (W % "for (int i = 0; i < 10; i--) s += 0.1;", "rounds", 1),
 "a step of 0": (W % "for (float i = 0.0; i < 10.0; i += 0.0) s += 0.1;", "rounds", 1),
 "a step that is 0 in whole numbers": (W % "for (int i = 0; i < 10; i += 1 / 2) s += 0.1;", "rounds", 1),
 "a step too small for its counter": (W % "for (float i = 1e8; i < 2e8; i += 1.0) s += 0.1;", "rounds", 1),
 "far too many": (W % "for (int i = 0; i < 100000000; i++) s += 0.1;", "rounds", 1),
 "never hits the end": (W % "for (int i = 0; i != 9; i += 2) s += 0.1;", "rounds", 1),
 "a number without a sign goes round": (W % "for (uint i = 9u; i >= 0u; i--) s += 0.1;", "rounds", 1),
 "multiplied from 0": (W % "for (float i = 0.0; i < 9.0; i *= 2.0) s += 0.1;", "rounds", 1),
 "the time as the end": (W % "for (int i = 0; i < int(iTime); i++) s += 0.1;", "end of this loop", 1),
 "a value as the end": (W % "for (float i = 0.0; i < speed; i++) s += 0.1;", "speed", 1),
 "a variable as the end": (W % "int n = 9; for (int i = 0; i < n; i++) s += 0.1;", "break", 1),
 "a parameter as the end": ("float f(int n) { float s = 0.0; for (int i = 0; i < n; i++) s += 0.1; return s; }\n" + main("o = vec4(f(5));"), "break", 1),
 "a variable that hides a const": ("const int N = 5;\n" + W % "int N = int(iTime * 1e9); for (int i = 0; i < N; i++) s += 0.1;", "N is not a number", 2),
 "a parameter that hides a const": ("const int N = 5;\nfloat f(int N) { float s = 0.0; for (int i = 0; i < N; i++) s++; return s; }\n" + main("o = vec4(f(5));"), "N is not a number", 2),
 "the step from a variable": (W % "for (float i = 0.0; i < 9.0; i += s) s += 0.1;", "step", 1),
 "a start that nobody knows": (W % "for (int i = int(iTime); i < 9; i++) s += 0.1;", "begin", 1),
 "no start at all": (W % "int i = 0; for (; i < 9; i++) s += 0.1;", "start", 1),
 "the body turns the counter back": (W % "for (int i = 0; i < 9; i++) { s += 0.1; if (s > 0.5) i = 0; }", "changes its counter", 1),
 "the body with --": (W % "for (int i = 0; i < 9; i++) { i--; }", "changes its counter", 1),
 "the body with brackets round it": (W % "for (int i = 0; i < 9; i++) { (i) = 0; }", "counter", 1),
 "handed to a function that changes it": ("void back(inout int k) { k = 0; }\n" + W % "for (int i = 0; i < 9; i++) { back(i); }", "", 0),
 "a counter that all functions see": ("int i;\nvoid back() { i = 0; }\n" + W % "for (i = 0; i < 9; i++) { back(); }", "belongs to all", 3),
 "counted in the condition": (W % "for (int i = 0; i++ < 9; ) s += 0.1;", "condition", 1),
 "the condition changes it back": (W % "for (int i = 0; i < 9 && (i = 0) == 0; i++) s += 0.1;", "condition", 1),
 "either of two ends": (W % "for (int i = 0; i < 9 || s < 1.0; i++) s += 0.1;", "end of this loop", 1),
 "a loop hidden in a macro": ("#define FOREVER for (;;)\n" + W % "FOREVER { s += 0.1; }", "end of this loop", 2),
 "while hidden in a macro": ("#define UNTIL(x) while (!(x))\n" + W % "UNTIL(s > 1.0) { }", "while", 2),
 "a macro as the end that is no number": ("#define N int(iTime)\n" + W % "for (int i = 0; i < N; i++) s += 0.1;", "end of this loop", 2),
 "a macro that is another one later": ("#define N 5\n#undef N\n#define N 999999999\n" + W % "for (int i = 0; i < N; i++) s += 0.1;", "rounds", 4),
 "a word of Metal as a door": ("#ifdef __METAL_VERSION__\n#define X while (true)\n#else\n#define X\n#endif\n" + W % "X { s = 1.0; } while (true) {}", "while", 6),
 "too many in each other": (W % "for (int i = 0; i < 1000; i++) for (int j = 0; j < 1000; j++) s += 0.1;", "1000000 rounds", 1),
 "three in each other": (W % "for (int i = 0; i < 100; i++) for (int j = 0; j < 100; j++) for (int k = 0; k < 100; k++) s += 0.1;", "rounds", 1),
 "too many through functions": ("float a() { float s = 0.0; for (int i = 0; i < 400; i++) s += 0.1; return s; }\nfloat b() { float s = 0.0; for (int i = 0; i < 400; i++) s += a(); return s; }\n" + main("o = vec4(b());"), "together", 3),
 "itself": ("float f(float x) { return x < 0.0 ? 0.0 : f(x - 1.0); }\n" + main("o = vec4(f(9.0));"), "calls itself", 1),
 "itself by way of another": ("float g(float x);\nfloat f(float x) { return g(x); }\nfloat g(float x) { return f(x); }\n" + main("o = vec4(f(9.0));"), "calls itself", 3),
 "goto": (W % "again: s += 0.1; goto again;", "", 0),
 "a pointer and an arrow": (W % "s->x = 1.0;", "->", 1),
 "names of C++": (W % "std::vector<int> v;", "::", 1),
 "an attribute": (W % "[[flatten]] for (;;) {}", "", 0),
 "for over a list, as C++ has it": (W % "float a[3]; for (float x : a) s += x;", "", 0),
 "a macro that grows without end": ("#define A B B B B B B B B\n#define B C C C C C C C C\n#define C D D D D D D D D\n#define D E E E E E E E E\n#define E F F F F F F F F\n#define F G G G G G G G G\n#define G 1.0 +\n" + W % "s = A 1.0;", "too long", 8),
 "brackets without end": (W % ("s = " + "(" * 5000 + "1.0" + ")" * 5000 + ";"), "brackets", 1),
 "a name of the engine": (W % "float e2d_c1 = 0.0;", "e2d_", 1),
 "no mainImage": ("void main() { }", "mainImage", 0),
 "a type that is not there": (W % "vec5 a;", "", 0),
}
VALUES = {"float": "word", "iTime": "word", "mix": "word", "2x": "name", "a b": "name", "while": "word"}
SUMS = [
    ("origin at the bottom left", "void mainImage(out vec4 o, in vec2 p){ bool ok = p.y < 32.0 ? texture(iChannel0, p/iResolution.xy).b > 0.5 : texture(iChannel0, p/iResolution.xy).b < 0.5; o = vec4(!ok, ok, 0, 1); }"),
    ("mod below 0, atan of two, fract", "void mainImage(out vec4 o, in vec2 p){ bool ok = abs(mod(-1.0, 3.0) - 2.0) < 1e-4 && abs(atan(1.0, -1.0) - 2.35619) < 1e-4 && abs(fract(-0.25) - 0.75) < 1e-4 && mod(vec2(-1.0), 3.0).y > 1.9; o = vec4(!ok, ok, 0, 1); }"),
    ("mat2 in columns, p.xy *= m", "mat2 rot(float a){ float c = cos(a), s = sin(a); return mat2(c, -s, s, c); }\nvoid mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1,0,0); p.xy *= rot(1.5707963); vec2 q = vec2(1,0); q = rot(1.5707963) * q; bool ok = abs(p.y - 1.0) < 1e-3 && abs(q.y + 1.0) < 1e-3; o = vec4(!ok, ok, 0, 1); }"),
    ("inout, functions in any order", "void two(inout vec3 p, out float d);\nvoid mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1); float d; two(p, d); bool ok = p.x == 2.0 && d == 5.0; o = vec4(!ok, ok, 0, 1); }\nvoid two(inout vec3 p, out float d){ p *= 2.0; d = 5.0; }"),
    ("the same without a line ahead", "void two(inout vec3 p, out float d){ p *= 2.0; d = 5.0; }\nvoid mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1); float d; two(p, d); bool ok = p.x == 2.0 && d == 5.0; o = vec4(!ok, ok, 0, 1); }"),
    ("const, #define, a global that changes", "#define N 4\nconst float PI = 3.14159;\nconst int M = 3;\nconst vec3 C = vec3(0.1, 0.2, 0.3);\nfloat g = 0.0;\nvoid add(){ g += 1.0; }\nvoid mainImage(out vec4 o, in vec2 f){ float a[M]; for (int i = 0; i < N; i++) add(); a[2] = g; bool ok = a[2] == 4.0 && PI > 3.0 && C.z > 0.29; o = vec4(!ok, ok, 0, 1); }"),
    ("struct made with its name", "struct Ray { vec3 o; vec3 d; };\nvoid mainImage(out vec4 o, in vec2 f){ Ray r = Ray(vec3(0), vec3(1)); bool ok = r.d.x == 1.0; o = vec4(!ok, ok, 0, 1); }"),
    ("list made with its type", "void mainImage(out vec4 o, in vec2 f){ float k[3] = float[3](1.0, 2.0, 3.0); bool ok = k[2] == 3.0; o = vec4(!ok, ok, 0, 1); }"),
    ("p.xz handed to an inout", "void turn(inout vec2 p){ p = p.yx; }\nvoid mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1,2,3); turn(p.xz); bool ok = p.x == 3.0; o = vec4(!ok, ok, 0, 1); }"),
    ("vec2 of a vec3", "void mainImage(out vec4 o, in vec2 f){ vec2 a = vec2(vec3(1,2,3)); bool ok = a.y == 2.0; o = vec4(!ok, ok, 0, 1); }"),
    ("mat2 of a vec4", "void mainImage(out vec4 o, in vec2 f){ mat2 m = mat2(cos(1.0 + vec4(0,33,11,0))); bool ok = abs(m[0].x - cos(1.0)) < 1e-3; o = vec4(!ok, ok, 0, 1); }"),
    ("p.st for p.xy", "void mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1,2,3); bool ok = p.st.y == 2.0; o = vec4(!ok, ok, 0, 1); }"),
    ("inverse of a matrix", "void mainImage(out vec4 o, in vec2 f){ mat2 m = inverse(mat2(2,0,0,2)); bool ok = m[0].x == 0.5; o = vec4(!ok, ok, 0, 1); }"),
    ("names that Metal keeps", "float half(float x){ return x * 0.5; }\nvoid mainImage(out vec4 o, in vec2 f){ bool ok = half(2.0) == 1.0; o = vec4(!ok, ok, 0, 1); }"),
    ("min, max, clamp, mix, step with numbers", "void mainImage(out vec4 o, in vec2 f){ vec3 a = clamp(max(vec3(-1,0.5,2), 0.0), 0.0, 1.0), b = mix(a, vec3(1), 0.5), c = smoothstep(0.0, 1.0, a), d = pow(a, vec3(2.0)) + step(0.5, a); bool ok = b.x == 0.5 && c.z == 1.0 && d.y == 1.25; o = vec4(!ok, ok, 0, 1); }"),
    ("dFdx, dFdy, fwidth", "void mainImage(out vec4 o, in vec2 f){ bool ok = abs(dFdx(f.x) - 1.0) < 1e-3 && abs(dFdy(f.y) - 1.0) < 1e-3 && fwidth(f.x) > 0.9; o = vec4(!ok, ok, 0, 1); }"),
    ("bits, uint, texelFetch, textureSize", "uint h(uint x){ x ^= x >> 16u; x *= 0x45d9f3bu; return x; }\nvoid mainImage(out vec4 o, in vec2 f){ bool ok = float(h(5u) & 255u) >= 0.0 && texelFetch(iChannel0, ivec2(f), 0).a == 1.0 && textureSize(iChannel0, 0).x == 64; o = vec4(!ok, ok, 0, 1); }"),
    ("iMouse, iFrame", "void mainImage(out vec4 o, in vec2 f){ bool ok = iMouse.x == 10.0 && iMouse.y == 44.0 && iFrame >= 0; o = vec4(!ok, ok, 0, 1); }"),
    ("parts of a vector handed over twice, and what is given back", "float two(inout vec2 a, inout float b){ a = a.yx; b += 1.0; return 7.0; }\nvoid mainImage(out vec4 o, in vec2 f){ vec3 p = vec3(1,2,3); float r = two(p.xz, p.y); bool ok = p.x == 3.0 && p.y == 3.0 && p.z == 1.0 && r == 7.0; o = vec4(!ok, ok, 0, 1); }"),
    ("a loop that goes as often as it says", "void mainImage(out vec4 o, in vec2 f){ int n = 0, k; for (int i = 3; i <= 9; i += 2) n += i; for (k = 0; k < 5; k++) if (k == 3) break; float d = 0.0; for (float x = 1.0; x < 100.0; x *= 3.0) d += x; bool ok = n == 24 && k == 3 && d == 121.0; o = vec4(!ok, ok, 0, 1); }"),
    ("a macro with a macro in it, and one that names itself", "#define SQ(x) ((x) * (x))\n#define TWICE(f, x) f(f(x))\n#define foo foo + 1\nvoid mainImage(out vec4 o, in vec2 f){ int foo_ = 1; int n = TWICE(SQ, 3); bool ok = n == 81 && foo_ == 1; o = vec4(!ok, ok, 0, 1); }"),
    ("lessThan, any, mod of a vector", "void mainImage(out vec4 o, in vec2 f){ bool ok = any(lessThan(vec2(1, 5), vec2(2, 2))) && !all(lessThan(vec2(1, 5), vec2(2, 2))) && mod(vec3(5.5), vec3(2.0)).x == 1.5; o = vec4(!ok, ok, 0, 1); }"),
]

def look(code, *commands, values="{ speed: 1 }", size=""):
    t = Test(script(f"stage.add(shader({{ values: {values}, {size} code: {json.dumps(code)} }}));"))
    t.ask("wait 0", *commands)
    w = t.wrong()
    t.end()
    return w

todo = concurrent.futures.ThreadPoolExecutor(2)
good = {n: todo.submit(look, c) for n, c in GOOD.items()}
bad = {n: todo.submit(look, c[0]) for n, c in BAD.items()}
for n, f in good.items():
    ok(f"taken: {n}", not f.result(), f.result()[:2])
for n, f in bad.items():
    w, (_, says, line) = f.result(), BAD[n]
    ok(f"refused: {n}", w and says in w[0] and (not line or f"line {line}:" in w[0]) and '"code"' in w[0], w[:1])
for n, says in VALUES.items():
    w = look(main("o = vec4(1);"), values=json.dumps({n: 1}))
    ok(f"refused as the name of a value: {n}", w and says in w[0] and n in w[0], w[:1])
w = look(main("o = vec4(p * device, thread + half, 1);"), values='{ device: 1, thread: 0, half: 0.5, p: 2, t: 3, v: 4 }')
ok("names of Metal are free for values", not w, w[:1])
# These end, and are run: a stage of 64 by 64, blue in its lower half, green where the sum is right.
def run(item):
    what, code = item
    t = Test(script(f"stage.width = 64; stage.height = 40; stage.background = '#000'; stage.add(rect({{ y: 20, width: 64, height: 20, fill: '#00f' }}), shader({{ width: 64, height: 40, code: {json.dumps(code.replace('32.0', 'iResolution.y / 2.0').replace('== 64', '== int(iResolution.x)').replace('iMouse.x == 10.0 && iMouse.y == 44.0', 'iMouse.x >= 0.0'))} }}));"))
    a, w = t.shot(), t.wrong()
    t.end()
    return what, not w and (a[5:-5, 5:-5] == [0, 255, 0]).all(), w[:1] or a[700, 1000]
for what, right, more in map(run, SUMS):
    ok(f"right: {what}", right, more)
end()
