#!/usr/bin/env python3
"""After every way to end: the terminal is as it was, the pictures are gone, and nothing that was started runs on. Expected: what a terminal program owes."""
import re
from lib import *

OFF = [b"\x1b[?1049l", b"\x1b[?25h", b"\x1b[?1003l", b"\x1b[?1006l", b"\x1b[?1016l"]
KIDS = "run({ limit: 60000 }, 'sh', '-c', 'echo $$ > " + "%s; sleep 40 & sleep 41').then(() => {}, () => {});"

def pictures(pid):
    return pathlib.Path(tempfile.gettempdir()) / "e2d" / f"pictures-{pid}"

def kids(f):
    """The process that wrote its number into f, and what it started."""
    pid = int(f.read_text())
    out = subprocess.run(["ps", "-axo", "pid=,ppid="], capture_output=True, text=True).stdout.split("\n")
    return [pid] + [int(l.split()[0]) for l in out if l.strip() and int(l.split()[1]) == pid]

def look(what, end, code=None, args=None, clean=True, seconds=4):
    f = folder() / "pid"
    a = args(f) if args else [script((code or "stage.add(rect({ animate: { rotation: { to: 360, duration: 900, repeat: true } } }));") + (KIDS % f))]
    p = Pane(*a)
    p.go(8, b"\x1b_Ga=T")
    wait = time.time() + 5
    while not (f.exists() and f.read_text().strip()) and time.time() < wait:
        p.go(0.1)
    p.go(0.5)
    folk, there_before = kids(f), pictures(p.pid).exists()
    end(p)
    gone = p.gone(seconds)
    ok(f"{what}: it ends", gone, p.got[-200:])
    ok("  the terminal is given back", not clean or all(o in p.got[-400:] for o in OFF) and termios.tcgetattr(p.fd) == p.before, p.got[-200:])
    ok("  the pictures are gone", there_before and (not clean or not pictures(p.pid).exists()), (there_before, pictures(p.pid)))
    time.sleep(0.3)
    left = [k for k in folk if there(k)]
    ok(f"  and all {len(folk)} that it started", not left, left)
    for k in left:
        os.kill(k, signal.SIGKILL)
    p.kill()

send = lambda s: lambda p: os.kill(p.pid, s)
look("ctrl-c", lambda p: p.type("\x03"))
look("SIGTERM", send(signal.SIGTERM))
look("SIGHUP", send(signal.SIGHUP))
look("SIGINT", send(signal.SIGINT))
look("after a mistake", lambda p: p.type("\x03"), code="setTimeout(() => { throw new Error('x'); }, 600); stage.add(rect({}));")
look("during a loop without an end", send(signal.SIGTERM), code="stage.add(rect({})); setTimeout(() => { for (;;) { } }, 800);", seconds=8)
look("during exec", send(signal.SIGTERM), code="stage.add(rect({})); setInterval(() => { try { exec('sleep', '30'); } catch (e) { } }, 900);", seconds=8)
PROGRAM = "import os, sys, time, signal, subprocess\nsignal.signal(signal.SIGTERM, signal.SIG_IGN)\nsubprocess.Popen(['sleep', '43'])\nprint('{\"children\": [{\"type\": \"rect\"}]}', flush=True)\nopen(sys.argv[1], 'w').write(str(os.getpid()))\ntime.sleep(44)\n"
look("a program that ignores SIGTERM, by ctrl-c", lambda p: p.type("\x03"), args=lambda f: ["run", "python3", script(PROGRAM, "app.py"), str(f)])
look("a program, by SIGHUP", send(signal.SIGHUP), args=lambda f: ["run", "python3", script(PROGRAM, "app.py"), str(f)])

# Pictures of one that was killed go with the next start.
p = Pane(script("stage.add(rect({}));"))
p.go(8, b"\x1b_Ga=T")
dead = pictures(p.pid)
os.kill(p.pid, signal.SIGKILL)
p.gone()
p.kill()
was = dead.exists()
q = Pane(script("stage.add(rect({}));"))
q.go(8, b"\x1b_Ga=T")
ok("pictures of one that was killed are taken away by the next", was and not dead.exists())
q.type("\x03"); q.gone(); q.kill()

# The test mode.
for what, stop in [("its input ends", None), ("SIGTERM", signal.SIGTERM), ("SIGINT", signal.SIGINT)]:
    f = folder() / "pid"
    t = Test("run", "python3", script(PROGRAM, "app.py"), str(f))
    # Without the mark of ask(), which is a mistake itself.
    t.p.stdin.write("wait 100\n")
    t.p.stdin.flush()
    wait = time.time() + 5
    while not (f.exists() and f.read_text().strip()) and time.time() < wait: time.sleep(0.05)
    folk = kids(f)
    if stop: os.kill(t.p.pid, stop)
    code = t.end()
    time.sleep(0.3)
    left = [k for k in folk if there(k)]
    ok(f"a test ends when {what}, with its program", code == (128 + stop if stop else 0) and not left, (code, left))
    for k in left:
        os.kill(k, signal.SIGKILL)

# What is wrong at the start is said before the terminal is touched.
for args, says in [([], "e2d FILE.js"), (["nothing.js"], "no file"), (["run", "no-such-program"], "no-such-program"), (["--fps", "fast", "a.js"], "--fps"), (["--colour", "a.js"], "--colour")]:
    r = subprocess.run([E2D, *args], capture_output=True, text=True, timeout=20, cwd=TMP)
    ok(f"e2d {' '.join(args)} says what is wrong", r.returncode in (1, 2) and says in r.stderr and "\x1b" not in r.stdout, r)
r = subprocess.run([E2D, "page"], capture_output=True, text=True, timeout=20)
ok("e2d page prints the page", r.returncode == 0 and r.stdout == (ROOT / "docs/PAGE.md").read_text())
end()
