#!/usr/bin/env python3
"""A row of the one who starts e2d stands in the last line of the pane, and its keys end the program with a code that says which. Expected: our own rule, as adrs/engine.md has it, played with real keys and a real pointer through a terminal of our own."""
from lib import *

ROW = "\x1b[1mFloor\x1b[0m  \x1b[38;2;255;94;135mm map\x1b[0m  M metrics  Tab next"
KEYS = [["f", 0, 4, False], ["m", 7, 11, True], ["M", 14, 22, False], ["Tab", 25, 32, False]]
APP = "stage.foot = 'mine'; const t = stage.add(text({ x: 40, y: 80, fontSize: 30, text: 'none' })); on('key', e => { writeText(args[0], (readText(args[0]) || '') + e.key + (e.shift ? '+' : '') + ' '); if (e.key === 't') stage.typing = true; if (e.key === 'n') stage.typing = false; if (e.key === 'q') quit(3); });"

def open_(row=ROW, keys=KEYS, **more):
    told = {"FLOOR_ROW": row, "FLOOR_KEYS": None if keys is None else keys if isinstance(keys, str) else json.dumps(keys)}
    for k, v in told.items():
        if v is not None: os.environ[k] = v
    f = folder() / "heard"; f.write_text("")
    p = Pane(script(APP), str(f), **more)
    for k in told: os.environ.pop(k, None)
    p.heard = f
    p.go(8, b"\x1b_Ga=T"); p.go(0.6)
    return p

def click(p, col, to=None, line=24):
    x, y = 14 * col + 7, 30 * line + 15
    p.mouse("down", x, y); p.go(0.1); p.mouse("up", 14 * (col if to is None else to) + 7, y)

def code(do, **more):
    p = open_(**more); do(p); gone = p.gone(3); c, heard = os.waitstatus_to_exitcode(p.code) if gone else None, p.heard.read_text(); p.kill(); return c, heard

p = open_()
last = lambda p: p.got.rsplit(b"\x1b[25;1H", 1)[-1]
ok("the row stands in the last line, with its colours", ROW.encode() in last(p), last(p)[:200])
ok("  and neither the foot of the program nor the time of a frame", b"mine" not in p.got and b"ms a frame" not in p.got)
ok("  and what is too long is cut and not wrapped", b"\x1b[?7l" + ROW.encode() in p.got and p.got.rfind(b"\x1b[?7h") > p.got.rfind(b"\x1b[?7l"))
tall = p.picture()[:2]
p.got = b""; p.size(100, 30); p.go(1.5)
ok("another size draws it anew, in the new last line", b"\x1b[30;1H" in p.got and ROW.encode() in p.got, p.got[-200:])
p.type("m"); p.go(0.5)
ok("the key of the screen that is open does nothing", not p.gone(0.3) and p.heard.read_text() == "", p.heard.read_text())
p.type("x"); p.go(0.5)
ok("  and every other key goes to the program", p.heard.read_text() == "x ", p.heard.read_text())
p.kill()

for key, sent, want in (("f", "f", 10), ("M", "M", 12), ("Tab", "\t", 13)):
    got = code(lambda p: p.type(sent)); ok(f"{key} ends it with {want}, and the program does not hear it", got == (want, ""), got)
got = code(lambda p: (p.type("\x1b[Z"), p.go(0.4), p.type("q"))); ok("Tab with shift is not Tab", got == (3, "Tab+ q "), got)
for name, col, want in (("the first column of a key", 14, 12), ("its last column", 22, 12), ("the first key", 0, 10)):
    got = code(lambda p: click(p, col)); ok(f"a click on {name} ends it with {want}", got == (want, ""), got)
quit_ = lambda p: (p.go(0.4), p.type("q"))
for name, do in (("between two keys", lambda p: click(p, 12)), ("on the screen that is open", lambda p: click(p, 8)), ("that is let go on another key", lambda p: click(p, 14, 2)), ("one line above the row", lambda p: click(p, 14, line=23))):
    got = code(lambda p: (do(p), quit_(p))); ok(f"a click {name} does nothing", got[0] == 3, got)
got = code(lambda p: (p.type("t"), p.go(0.5), p.type("fmM\t"), quit_(p))); ok("while a text is typed all letters go to the program", got == (3, "t f m M+ Tab q "), got)
got = code(lambda p: (p.type("t"), p.go(0.5), click(p, 0))); ok("  and a click still counts", got == (10, "t "), got)
got = code(lambda p: (p.type("tfn"), p.go(0.5), p.type("f"))); ok("  and afterwards the keys count again", got == (10, "t f n "), got)

p = open_(row=None, keys=None)
ok("without a row the foot is that of the program", b"mine" in p.got and b"\x1b[?7l" not in p.got, p.got[-200:])
ok("  and the picture is as high", p.picture()[:2] == tall, (tall, p.picture()))
p.type("fmM"); p.go(0.5)
ok("  and all keys go to the program", p.heard.read_text() == "f m M+ ", p.heard.read_text()); p.kill()
p = open_(keys="no list"); ok("keys that are no list are said before the terminal is taken", p.gone(3) and os.waitstatus_to_exitcode(p.code) == 2 and b"FLOOR_KEYS" in p.got and b"\x1b[?1049h" not in p.got, p.got[-200:]); p.kill()
end()
