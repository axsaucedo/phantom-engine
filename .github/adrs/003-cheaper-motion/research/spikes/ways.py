#!/usr/bin/env python3
"""What a way of moving costs ph and Ghostty. All pictures are made and written before, so this program itself does next to nothing and is not what is measured.
cost.py starts it in the place of the dashboard: ways.py is copied as WAY-RATE.py, and its name says what to do.
  whole   the whole pane anew at each step          half    the same with half as many pixels each way, made larger by the terminal
  patch   only a box of a third by a fifth of the pane, each time under a new number: first the picture, one step later the letters that name it
  replace the same box under one number, letters only once: the way that was tried on 26 December and mixed two moments
  letters one large picture, once, and all letters anew at each step: it moves by whole cells"""
import base64, fcntl, os, pathlib, re, select, struct, sys, termios, time, tty
import numpy as np
ROOT = pathlib.Path(__file__).resolve().parents[5]; way, rate = pathlib.Path(__file__).stem.split("-"); rate = float(rate)
src = (ROOT / "src/pane.rs").read_text(); part = src[src.index("const RANGES"):src.index("let c = RANGES")]
MARK = [chr(c) for a, b in re.findall(r"\((0x\w+), (0x\w+)\)", part) for c in range(int(a, 16), int(b, 16) + 1)]
P = chr(0x10eeee); T = ROOT / f"tmp/ways-{os.getpid()}"; T.mkdir(parents=True)
rows, cols, pw, ph = struct.unpack("HHHH", fcntl.ioctl(0, termios.TIOCGWINSZ, bytes(8))); rows -= 1
cw, ch = (pw // cols, ph // (rows + 1)) if pw else (16, 34)
rng = np.random.default_rng(1)
def picture(w, h, shift):
    y, x = np.mgrid[0:h, 0:w]; a = np.zeros((h, w, 4), np.uint8); a[..., 3] = 255
    a[..., 0] = 13 + 40 * (np.sin((x + shift) / 90) > 0.6); a[..., 1] = 7; a[..., 2] = 24 + (80 * np.exp(-(((x + shift * 3) % 400 - 200) / 60.0) ** 2)).astype(np.uint8) + (y % 60 < 2) * 90
    return a
def file(name, a): f = T / name; f.write_bytes(a.tobytes()); return base64.b64encode(str(f).encode()).decode(), a.shape[1], a.shape[0]
def place(i, f, c, r): return f"\x1b_Ga=T,U=1,q=2,i={i},f=32,t=f,s={f[1]},v={f[2]},c={c},r={r};{f[0]}\x1b\\"
def cells(i, x0, y0, c, r, dx=0, dy=0): return f"\x1b[38;2;0;0;{i}m" + "".join(f"\x1b[{y0 + y + 1};{x0 + 1}H" + "".join(P + MARK[y + dy] + MARK[x + dx] for x in range(c)) for y in range(r)) + "\x1b[0m"
def out(s): sys.stdout.write("\x1b[?2026h" + s + "\x1b[?2026l"); sys.stdout.flush()
N = 8; W, H = cols * cw, rows * ch
bc, br = cols // 3, rows // 5; bx, by = cols // 3, rows // 3
if way == "half": files = [file(f"{i}", picture(W // 2, H // 2, i * 6)) for i in range(N)]
elif way == "letters": files = [file("0", picture((cols + 16) * cw, rows * ch, 0))]
else: files = [file(f"{i}", picture(W, H, i * 12)) for i in range(N if way == "whole" else 1)]
box = [file(f"b{i}", picture(bc * cw, br * ch, i * 12)) for i in range(N)]
tty.setraw(0); sys.stdout.write("\x1b[?1049h\x1b[?25l\x1b[2J")
out(place(1, files[0], cols + (16 if way == "letters" else 0), rows) + cells(1, 0, 0, cols, rows)); n, ids = 0, [2, 3, 4, 5]
if way == "replace": out(place(2, box[0], bc, br) + cells(2, bx, by, bc, br))
next_ = time.perf_counter() + 1.5; was = None
while True:
    if select.select([0], [], [], max(0, next_ - time.perf_counter()))[0] and os.read(0, 100) in (b"q", b"\x03", b""): break
    if time.perf_counter() < next_: continue
    next_ += 1 / rate; n += 1
    if next_ < time.perf_counter(): next_ = time.perf_counter()
    if way in ("whole", "half"): out(place(1, files[n % N], cols, rows))
    elif way == "replace": out(place(2, box[n % N], bc, br))
    elif way == "patch": out((cells(was, bx, by, bc, br) if was else "") + place(ids[n % 4], box[n % N], bc, br)); was = ids[n % 4]
    elif way == "letters": out(cells(1, 0, 0, cols, rows, dx=n % 16))
sys.stdout.write("\x1b[?1049l"); sys.stdout.flush()
