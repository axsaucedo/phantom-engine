#!/usr/bin/env python3
"""How often e2d draws, in a terminal of our own. Expected: ADR-003. What moves by itself goes at 20 pictures a second or as the application asks for, what
glides and what a hand does at 60, nothing is drawn when nothing changes, and all rests some time after the last hand or news. A busy Mac makes fewer
pictures and never more, so the least that is asked for is low."""
from lib import *

def rate(p, seconds):
    n = len(p.times)
    p.go(seconds)
    return (len(p.times) - n) / seconds

def look(what, code, least, most, flags=(), touch=None, seconds=2.0):
    p = Pane(script(code), flags=flags)
    p.go(8, b"\x1b_Ga=T")
    p.go(1.0)
    if touch: touch(p)
    r = rate(p, seconds)
    ok(f"{what}: {r:.0f} a second", least <= r <= most, r)
    p.type("\x03")
    ok("  and ctrl-c ends it", p.gone())
    p.kill()

SPIN = "stage.add(rect({ x: 500, y: 500, width: 200, height: 200, animate: { rotation: { from: 0, to: 360, duration: 2000, repeat: true } } }));"
look("nothing moves", "stage.add(rect({}));", 0, 0)
look("a script with onFrame that changes nothing", "stage.add(rect({})); onFrame(() => {});", 0, 0)
look("animate", SPIN, 10, 21)
look("onFrame", "const r = stage.add(rect({})); onFrame(t => { r.x = t; });", 10, 21)
look("onFrame of a game", "stage.fps = 60; const r = stage.add(rect({})); onFrame(t => { r.x = t; });", 25, 62)
look("a glide", "const r = stage.add(rect({})); r.to({ x: 1000 }, 60000);", 25, 62)
look("no more than --fps", "stage.fps = 60; const r = stage.add(rect({})); onFrame(t => { r.x = t; });", 5, 10.5, flags=("--fps", "10"))
SHADER = "shader({ width: 200, height: 200, code: 'void mainImage(out vec4 c, in vec2 p) { c = vec4(fract(iTime)); }' })"
MOVING = f"[rect({{ animate: {{ rotation: {{ from: 0, to: 360, duration: 2000, repeat: true }} }} }}), {SHADER}, particles({{ rate: 50 }})]"
look("motion in a group that is not visible", f"stage.add(rect({{}}), group({{ visible: false }}, {MOVING}));", 0, 0)
look("motion in a group with alpha 0", f"stage.add(rect({{}}), group({{ alpha: 0 }}, {MOVING}));", 0, 0)
look("the same when it is seen", f"stage.add(rect({{}}), group({{}}, {MOVING}));", 10, 21)
look("what fades in from nothing", "stage.add(rect({ alpha: 0, animate: { alpha: { from: 0, to: 1, duration: 60000 } } }));", 25, 62)
look("at rest", SPIN, 0, 0, flags=("--rest", "0.5"))

# A program that is started at each switch has to be there at once. Our own rule: from the question for the size of a cell, whose answer comes within a few
# ms, to the first picture. It once took 50 ms more, for nothing. The best of 7, since a busy Mac is slower and never faster.
took = []
for _ in range(7):
    p = Pane(script("stage.add(rect({}));")); p.go(8, b"\x1b[16t"); t = time.time(); p.go(8, b"\x1b_Ga=T"); took.append((time.time() - t) * 1000); p.type("\x03"); p.gone(); p.kill()
ok(f"the first picture is there {min(took):.0f} ms after the terminal was asked", min(took) < 45, took)

# Asleep and awake: the time goes on where it stood.
p = Pane(script("const r = stage.add(rect({})); let last = 0, most = 0; onFrame((t, dt) => { r.x = t; most = Math.max(most, dt); console.log('t', t.toFixed(2), 'most', most.toFixed(2)); });"), flags=("--rest", "1"))
def last():
    p.go(0.2)
    return tuple(map(float, re.findall(rb"t ([\d.]+) most ([\d.]+)", p.got)[-1]))
p.go(3.0)
quiet = rate(p, 1.0)
t0, _ = last()
p.go(2.0)
p.type("x")
p.go(0.6)
t1, most = last()
ok("it rests", quiet == 0, quiet)
ok("a key wakes it", t1 > t0, (t0, t1))
ok("and time goes on without a jump", t1 - t0 < 1.2 and most < 0.7, (t0, t1, most))
p.go(2.0)
n = len(p.times)
p.mouse("move", 100, 100)
p.go(0.5)
ok("a movement wakes it", len(p.times) > n)
p.type("\x03"); p.gone(); p.kill()

# News from outside wakes it, and a clock on the wall goes on at rest.
d = folder()
(d / "a.txt").write_text("1")
p = Pane(script("const t = stage.add(text({ text: '' })); const r = stage.add(rect({ animate: { x: { from: 0, to: 9, duration: 900, repeat: true } } })); onFile(args[0], s => { t.text = s; });"), str(d / "a.txt"), flags=("--rest", "1"))
p.go(3.5)
quiet = rate(p, 1.0)
(d / "a.txt").write_text("2")
woke = rate(p, 1.8)
ok("a file that is another one wakes it", quiet == 0 and woke > 4, (quiet, woke))
p.type("\x03"); p.gone(); p.kill()
# What a script writes itself is no news, also when it looks at that file. What somebody else writes there is.
mine = d / "mine.txt"
p = Pane(script("const r = stage.add(rect({ animate: { x: { from: 0, to: 9, duration: 900, repeat: true } } })); let n = 0; writeText(args[0], 'x'); onFile(args[0], () => {}); setInterval(() => { if (n < 1000) writeText(args[0], 'n' + ++n); }, 400);"), str(mine), flags=("--rest", "1"))
p.go(3.5)
quiet = rate(p, 2.0)
ok("a file that the script writes itself does not keep it awake", quiet == 0, quiet)
p.type("\x03"); p.gone(); p.kill()
p = Pane(script("const t = stage.add(text({ text: '' })); let n = 0; setInterval(() => { t.text = 'n' + ++n; }, 20);"), flags=("--rest", "1"))
p.go(3.0)
r = rate(p, 3.0)
ok("timers go on at rest, about once a second", 0.3 <= r <= 1.4, r)
p.type("\x03"); p.gone(); p.kill()

# The hand is quick: from the movement to the picture.
p = Pane(script("const r = stage.add(rect({ id: 'a', x: 100, y: 100, width: 300, height: 300, draggable: true }));"))
p.go(8, b"\x1b_Ga=T")
p.go(0.5)
p.mouse("down", 220, 200)
took = []
for i in range(30):
    p.go(0.05)
    n, t = len(p.times), time.time()
    p.mouse("drag", 230 + i * 5, 210)
    while len(p.times) == n and time.time() < t + 1:
        p.go(0.002)
    took.append((time.time() - t) * 1000)
took.sort()
ok(f"from the hand to the picture: half within {took[15]:.0f} ms, 95% within {took[28]:.0f}", took[15] < 40, took)
p.type("\x03"); p.gone(); p.kill()

# A key is answered at once, also while something glides, and does not wait for the next of 60 beats a second. The line below the picture tells which key a
# picture knows of. Keys that come together are one picture. The quickest half counts, since a busy Mac is slower and never faster.
p = Pane(script("const r = stage.add(rect({})); r.to({ x: 1000 }, 600000); let n = 0; on('key', () => { console.log('key' + ++n + '.'); });"))
p.go(8, b"\x1b_Ga=T"); p.go(1)
took = []
for i in range(60):
    p.go(0.05 + i % 16 / 1000); p.got, p.seen = b"", 0; t = time.time(); p.type("k"); p.go(1, b"key%d." % (i + 1)); took.append((time.time() - t) * 1000)
took.sort()
ok(f"from a key to its picture while something glides: a quarter within {took[15]:.1f} ms, half {took[30]:.1f}, 95% {took[57]:.1f}", took[30] < 9, took)
p.go(0.5); p.got, p.seen = b"", 0; n = len(p.times); t = time.time(); p.type("k" * 60); p.go(3, b"key120."); ok(f"60 keys at once are {len(p.times) - n} pictures and take {(time.time() - t) * 1000:.0f} ms", len(p.times) - n <= 6 and time.time() - t < 0.2, len(p.times) - n)
p.type("\x03"); p.gone(); p.kill()

# A terminal that reads no picture holds up the pictures, and not what the hand does.
f = folder() / "heard"
p = Pane(script("stage.fps = 60; const r = stage.add(rect({})); onFrame(t => { r.x = t; }); on('key', e => writeText(args[0], e.key));"), str(f), blind=True)
p.go(5, b"\x1b_Ga=T")
p.go(2.0)
held = rate(p, 3.0)
p.type("k")
t = time.time()
while not f.exists() and time.time() < t + 2: p.go(0.005)
ok(f"a terminal that is behind gets {held:.1f} pictures a second, and a key is heard after {(time.time() - t) * 1000:.0f} ms", held <= 1.4 and f.exists() and time.time() - t < 0.15, held)
p.type("\x03"); p.gone(); p.kill()

# The keys as a terminal sends them. Expected: the sequences of xterm, and the names of a browser but for Space.
f = folder() / "keys"
p = Pane(script("const got = []; stage.add(rect({})); on('key', e => { got.push((e.shift ? 'shift ' : '') + e.key); writeText(args[0], got.join(',')); }); on('wheel', e => { got.push('wheel ' + e.shift); writeText(args[0], got.join(',')); });"), str(f))
p.go(5, b"\x1b_Ga=T")
KEYS = [("\x1b[A", "ArrowUp"), ("\x1b[B", "ArrowDown"), ("\x1b[C", "ArrowRight"), ("\x1b[D", "ArrowLeft"), ("\x1bOA", "ArrowUp"), ("\x1bOC", "ArrowRight"), ("\x1b[H", "Home"), ("\x1b[F", "End"), ("\x1b[1~", "Home"), ("\x1b[4~", "End"),
    ("\x1b[5~", "PageUp"), ("\x1b[6~", "PageDown"), ("\x1b[3~", "Delete"), ("\x1b[1;2A", "shift ArrowUp"), ("\x1b[1;5C", "ArrowRight"), ("\x1b[3;2~", "shift Delete"), ("\t", "Tab"), ("\x1b[Z", "shift Tab"), (" ", "Space"), ("\r", "Enter"), ("\x7f", "Backspace"),
    ("a", "a"), ("A", "shift A"), ("C", "shift C"), ("5", "5"), ("ß", "ß"), ("\x1b[<65;50;50M", "wheel false"), ("\x1b[<69;50;50M", "wheel true"),
    # Alt and Enter come as escape and Enter in one piece. One after the other they are two keys.
    ("\x1b\r", "shift Enter"), ("\x1b", "Escape"), ("\r", "Enter")]
for k, _ in KEYS:
    p.type(k)
    p.go(0.06)
p.go(0.3)
got = f.read_text().split(",")
ok(f"{len(KEYS)} keys have their names", got == [n for _, n in KEYS], [(a, b) for a, (_, b) in zip(got, KEYS) if a != b] or got)
p.type("\x1b[B\x1b[Bx")
p.go(0.3)
ok("also three at once", f.read_text().split(",")[len(KEYS):] == ["ArrowDown", "ArrowDown", "x"], f.read_text())
p.type("\x03"); p.gone(); p.kill()

# The size of the pane: known at the start, told when it changes, and no picture of the old scene in the new size.
p = Pane(script("function go() { stage.width = screen.width; stage.height = screen.height; } go(); const t = stage.add(text({ y: 40, text: '', fontSize: 30 })); const say = () => { console.log(screen.width, screen.height, screen.cols, screen.rows); }; say(); on('resize', e => { go(); console.log('now', e.width, e.height, e.cols, e.rows); });"), cols=60, rows=20)
p.go(8, b"\x1b_Ga=T")
p.go(0.3)
ok("a script knows its size at the start", b"840 570 60 19" in p.got and p.picture()[:2] == (840, 570), p.got[-200:])
p.size(100, 41)
p.go(1.5)
ok("and hears of another one, and the picture has it", b"now 1400 1200 100 40" in p.got and p.picture()[:2] == (1400, 1200), (p.got[-200:], p.picture()[:2]))
p.type("\x03"); p.gone(); p.kill()
p = Pane(script("stage.soft = true; stage.add(rect({}));"), cols=60, rows=20)
p.go(8, b"\x1b_Ga=T")
p.go(0.5)
ok("stage.soft halves the picture", p.picture()[:2] == (420, 285), p.picture()[:2])
p.type("\x03"); p.gone(); p.kill()
py = "import sys, json\nfor l in sys.stdin:\n    e = json.loads(l)\n    print('first' if e['type'] == 'resize' else 'other', e.get('width'), file=open(sys.argv[1], 'a'), flush=True)\n    if e['type'] == 'resize': print(json.dumps({'width': e['width'], 'height': e['height'], 'children': [{'type': 'text', 'text': 'w%d' % e['width']}]}), flush=True)\n    if e['type'] == 'key': break\n"
f = folder() / "heard"
p = Pane("run", "python3", script(py, "app.py"), str(f), cols=60, rows=20)
p.go(8, b"\x1b_Ga=T")
p.go(0.5)
one = p.picture()[:2]
p.size(100, 41)
p.go(1.5)
two = p.picture()[:2]
p.type("q")
p.go(1.0)
ok("a program hears of the size first, and of each change", one == (840, 570) and two == (1400, 1200) and f.read_text().split("\n")[0] == "first 840" and "first 1400" in f.read_text(), (one, two, f.read_text()))
p.type("\x03"); p.gone(); p.kill()
# Sizes that no window should have.
for c, r in [(1, 1), (1, 3), (3, 1), (0, 0), (300, 100)]:
    p = Pane(script(SPIN), cols=c, rows=r)
    p.go(2.0)
    p.type("\x03")
    ok(f"a pane of {c} by {r} cells holds and ends", p.gone(), p.got[-200:])
    p.kill()
end()
