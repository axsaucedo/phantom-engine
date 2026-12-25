#!/usr/bin/env python3
"""What an application in a pane can get from the shader that Ghostty runs for ph. Off screen, with a ph of our own and the shader it ships.
Needs moderngl, numpy, pillow and pyte: phactory's tmp/venv has them, and we only run it. shader.py OUT_DIR"""
import os, pathlib, re, struct, subprocess, sys, time, zlib
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "shared"))
import measure
import moderngl, numpy as np, pyte
from PIL import Image, ImageDraw, ImageFont

OUT = pathlib.Path(sys.argv[1]); OUT.mkdir(parents=True, exist_ok=True)
CW, CH = measure.CELL
ROWS, COLS = measure.WINDOW[1], measure.WINDOW[0]
if (COLS, ROWS) != (149, 51): print("window", COLS, ROWS)

# ph writes its shader into a home of our own, with the number that says which one it is.
home = measure.TMP / "setup"; home.mkdir(parents=True)
env = measure.NAMED | {"HOME": str(home), "PH_DIR": str(home / ".ph"), "PH_SOCK": str(home / "s")}
said = subprocess.run([measure.PH, "setup", "--shader"], env=env, capture_output=True, text=True, timeout=30)
files = sorted(home.rglob("*.glsl"))
conf = "".join(f.read_text() for f in home.rglob("*.conf"))
mark = re.search(r"PH_SHADER=([0-9a-f]{8})", conf)
print("shader files:", [f.name for f in files], "mark:", bool(mark))
glsl = {f.name: f.read_text() for f in files}
panes, bars = (next(t for n, t in glsl.items() if ("bars" in n) == b) for b in (False, True))
measure.NAMED["PH_SHADER"] = mark[1]

HEAD = """#version 410 core
uniform vec3 iResolution; uniform vec4 iCurrentCursor; uniform vec4 iPreviousCursor; uniform float iTime; uniform float iTimeCursorChange; uniform vec3 iBackgroundColor; uniform vec3 iPalette[256]; uniform sampler2D iChannel0; out vec4 o_;
void mainImage(out vec4 c, in vec2 f);
void main() { mainImage(o_, vec2(gl_FragCoord.x, gl_FragCoord.y)); }
"""
class Shader:
    def __init__(self, *texts):
        self.c = moderngl.create_standalone_context(require=410)
        corners = self.c.buffer(np.array([-1, -1, 3, -1, -1, 3], "f4"))
        self.parts = [(p := self.c.program(vertex_shader="#version 410 core\nin vec2 v; void main() { gl_Position = vec4(v, 0, 1); }", fragment_shader=HEAD + t), self.c.vertex_array(p, corners, "v")) for t in texts]
    def run(self, im, pal, t=10.0, times=1):
        """The picture, and the milliseconds of the card for it."""
        data, size, ms = im.tobytes(), im.size, 0.0
        for p, v in self.parts:
            tex = self.c.texture(size, 3, data, alignment=1); tex.use(0)
            f = self.c.simple_framebuffer(size, 3); f.use()
            for k, x in dict(iResolution=(*size, 1.0), iCurrentCursor=(0, 0, 0, 0), iPreviousCursor=(0, 0, 0, 0), iTime=t, iTimeCursorChange=0.0, iBackgroundColor=(0, 0, 0), iPalette=[((v >> 16) / 255, (v >> 8 & 255) / 255, (v & 255) / 255) for v in pal]).items():
                if k in p: p[k].value = x
            best = 1e9
            for _ in range(times):
                q = self.c.query(time=True)
                with q: v.render()
                best = min(best, q.elapsed / 1e6)
            ms += best
            data = f.read(alignment=1); tex.release(); f.release()
        return Image.frombytes("RGB", size, data), ms

NEON = (184, 44, 255)
def picture(w, h):
    im = Image.new("RGB", (w * 2, h * 2), (13, 7, 24)); d = ImageDraw.Draw(im)
    d.ellipse((80, 80, 460, 460), outline=NEON, width=16); d.line((560, 420, 760, 120, 960, 420, 1160, 120), fill=NEON, width=14, joint="curve")
    d.rounded_rectangle((1280, 100, 1760, 440), 60, fill=NEON); d.ellipse((1900, 100, 2240, 440), fill=(255, 94, 135))
    return im.resize((w, h), Image.LANCZOS)

FONT = ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 26)
def window(term, pic):
    """The cells as Ghostty would draw them, with our picture where its characters stand."""
    im = Image.new("RGB", (COLS * CW, ROWS * CH)); d = ImageDraw.Draw(im); at = None
    for y in range(ROWS):
        for x in range(COLS):
            c = term.buffer[y][x]
            col = "#" + c.fg if re.fullmatch("[0-9a-f]{6}", c.fg) else "#bbbbbb"
            if re.fullmatch("[0-9a-f]{6}", c.bg): d.rectangle((x * CW, y * CH, x * CW + CW - 1, y * CH + CH - 1), fill="#" + c.bg)
            if c.data[:1] == "\U0010eeee": at = at or (x, y)
            elif c.data.strip(): d.text((x * CW, y * CH + 25), c.data, font=FONT, fill=col, anchor="ls")
    if at: im.paste(pic, (at[0] * CW, at[1] * CH))
    return im, at

PROGRAM = r'''
import sys, time, base64, os
cols, rows, beside, path = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3] == "beside", sys.argv[4]
sys.path.insert(0, sys.argv[5])
MARKS = [0x305, 0x30d, 0x30e, 0x310, 0x312, 0x33d, 0x33e, 0x33f, 0x346, 0x34a, 0x34b, 0x34c, 0x350, 0x351, 0x352, 0x357, 0x35b, 0x363, 0x364, 0x365, 0x366, 0x367, 0x368, 0x369]
out = "\x1b[2J\x1b[H\x1b[38;2;184;44;255mneon letters\x1b[0m"
name = base64.b64encode(path.encode()).decode()
out += f"\x1b_Ga=T,U=1,q=2,i=7,f=32,t=f,s={cols * 16},v={rows * 33},c={cols},r={rows};{name}\x1b\\"
for r in range(rows):
    out += f"\x1b[{r + 5};3H\x1b[38;2;0;0;7m" + "".join("\U0010eeee" + chr(MARKS[r]) + chr(MARKS[0]) if c == 0 else "\U0010eeee" for c in range(cols)) + "\x1b[0m"
    if beside: out += f"\x1b[{r + 5};{cols + 4}H\x1b[38;2;184;44;255m|\x1b[0m"
sys.stdout.write(out); sys.stdout.flush(); time.sleep(60)
'''

def seen(beside):
    """What ph sends to a window with its shader: the cells and the numbers."""
    w, h = 140, 16
    pic = picture(w * CW, h * CH)
    raw = measure.TMP / "p.rgba"; prog = measure.TMP / "p.py"
    with measure.ph_window() as (ph, t, daemon):
        pic.convert("RGBA").tobytes and raw.write_bytes(pic.convert("RGBA").tobytes()); prog.write_text(PROGRAM)
        ph("look", "colours=always")
        pane = ph("new", "--", "/usr/bin/python3", prog, w, h, "beside" if beside else "alone", raw, HERE)
        ph("focus", pane); time.sleep(2.5)
        data = b"".join(b for _, b in t.all)
    pal = [0] * 256
    for m in re.finditer(rb"\x1b\]4((?:;\d+;(?:#|rgb:)[0-9a-f/]+)+)(?:\x1b\\|\x07)", data):
        for i, c in re.findall(rb";(\d+);#([0-9a-f]{6})", m[1]): pal[int(i)] = int(c, 16)
    term = pyte.Screen(COLS, ROWS); s = pyte.ByteStream(term)
    s.feed(re.sub(rb"\x1b\].*?(\x1b\\|\x07)|\x1b\[\d* q", b"", re.sub(rb"\x1b_G.*?\x1b\\", b"", data, flags=re.S), flags=re.S))
    return window(term, pic) + (pal,)

far = lambda a, b, box: float(np.abs(np.asarray(a.crop(box)).astype(int) - np.asarray(b.crop(box)).astype(int)).max(axis=2).mean())
plain = Shader(panes, bars)
for beside in (False, True):
    im, at, pal = seen(beside)
    if not at or not any(pal): print("nothing came:", at, any(pal)); continue
    x, y = at[0] * CW, at[1] * CH
    ring, wave, block, pink = [(x + a // 2, y + 20, x + b // 2, y + 250) for a, b in ((60, 480), (540, 1180), (1260, 1780), (1880, 2260))]
    word = (at[0] * CW - 2 * CW, (at[1] - 4) * CH, at[0] * CW + 12 * CW, (at[1] - 3) * CH)
    now, ms = plain.run(im, pal, times=40)
    later = list(pal); later[34] = (later[34] & 255) | 30000 << 8
    turned, _ = plain.run(im, later)
    print(f"\n{'a neon letter in each row beside the picture' if beside else 'the picture alone'}: version {pal[16] & 0xffff}, {ms:.2f} ms of the card")
    for name, box in (("letters", word), ("ring", ring), ("wave", wave), ("filled block", block), ("pink ball", pink)):
        print(f"  {name:13} changed by the shader {far(im, now, box):6.1f}   and moves though nothing is sent {far(now, turned, box):6.1f}")
    im.save(OUT / f"{'beside' if beside else 'alone'}-before.png"); now.save(OUT / f"{'beside' if beside else 'alone'}-after.png")
KEEP = (im, at, pal)

# A request to ph, tried on a copy: a picture that says in its own first pixels what it wants. Black and white only, since colours are moved on the way.
im, at, pal = KEEP
HOOK = """
float bit_(vec2 at, int i) { return step(0.5, texture(iChannel0, (at + vec2(float(i) * 4.0 + 2.0, 2.0)) / iResolution.xy).g); }
float byte_(vec2 at, int i) { float v = 0.0; for (int k = 0; k < 8; k++) v = v * 2.0 + bit_(at, i * 8 + k); return v; }
"""
def hooked(text, effect):
    main = text.index("void mainImage(")
    call = f"""
void mainImage(out vec4 c, in vec2 f) {{ theirImage(c, f);
  vec2 at = vec2({at[0] * CW}.0, {at[1] * CH}.0), s = f - at; vec2 size = vec2({im_w}.0, {im_h}.0);
  if (s.x < 0.0 || s.y < 0.0 || s.x >= size.x || s.y >= size.y) return;
  if (byte_(at, 0) != 165.0) return;
  float kind = byte_(at, 1), power = byte_(at, 2) / 255.0; {effect} }}
"""
    return text[:main] + HOOK + text[main:].replace("void mainImage(", "void theirImage(", 1) + call
im_w, im_h = 140 * CW, 16 * CH
coded = im.copy(); d = ImageDraw.Draw(coded); bits = "".join(f"{v:08b}" for v in (165, 1, 180))
for i, b in enumerate(bits): d.rectangle((at[0] * CW + i * 4, at[1] * CH, at[0] * CW + i * 4 + 3, at[1] * CH + 3), fill=(255,) * 3 if b == "1" else (0,) * 3)
EFFECTS = {
  "ripple": "if (kind == 1.0) { vec2 v = s - size * 0.5; float r = length(v); c.rgb = texture(iChannel0, (f + normalize(v + 0.01) * sin(r * 0.05 - iTime * 5.0) * 14.0 * power) / iResolution.xy).rgb; }",
  "glow": "if (kind == 1.0) { vec3 l = vec3(0.0); for (int i = 0; i < 48; i++) { float a = float(i) * 2.399963, r = sqrt(float(i) + 0.5) * 5.0; vec3 t = texture(iChannel0, (f + vec2(cos(a), sin(a)) * r) / iResolution.xy).rgb; l += t * smoothstep(0.35, 0.8, max(t.r, t.b)) / (1.0 + r * 0.06); } c.rgb += l / 48.0 * 2.6 * power; }",
}
print("\na picture that carries its own numbers, with a changed copy of the shader")
_, base = plain.run(coded, pal, times=40)
for name, e in EFFECTS.items():
    sh = Shader(panes, hooked(bars, e))
    a, ms = sh.run(coded, pal, times=40); b, _ = sh.run(coded, pal, t=10.3); off, _ = sh.run(im, pal)
    plainly, _ = plain.run(im, pal)
    whole = (at[0] * CW, at[1] * CH, at[0] * CW + im_w, at[1] * CH + im_h)
    print(f"  {name:7} changes the picture by {far(coded, a, whole):.1f}, moves by itself {far(a, b, whole):.1f}, without the numbers it does nothing ({far(off, plainly, (0, 0, *im.size)):.2f}); {ms:.2f} ms of the card for the window where it was {base:.2f}")
    a.save(OUT / f"request-{name}.png")
import shutil; shutil.rmtree(measure.TMP, ignore_errors=True)
