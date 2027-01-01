#!/usr/bin/env python3
"""After every way to end: the terminal is as it was, the pictures are gone, and nothing that was started runs on. Expected: what a terminal program owes."""
import shutil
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
PROGRAM = "import os, sys, time, signal, subprocess\nsignal.signal(signal.SIGTERM, signal.SIG_IGN)\nsubprocess.Popen(['sleep', '43'])\nprint('{\"children\": [{\"type\": \"rect\"}]}', flush=True)\nopen(sys.argv[1], 'w').write(str(os.getpid()))\ntime.sleep(44)\n"
look("a program that ignores SIGTERM, by ctrl-c", lambda p: p.type("\x03"), args=lambda f: ["run", "python3", script(PROGRAM, "app.py"), str(f)])
look("a program, by SIGHUP", send(signal.SIGHUP), args=lambda f: ["run", "python3", script(PROGRAM, "app.py"), str(f)])

# A shell between the pane and e2d, as in a script, ends first when the pane is closed. Then e2d is in the background of the terminal, and what reads or sets a terminal from there is stopped, for ever.
app = script("stage.add(rect({}));")
# A shell by hand reads the file that ENV names and keeps its lines in the history of whoever runs this, so it gets a history of its own.
os.environ["HISTFILE"] = str(folder() / "history"); os.environ.pop("ENV", None)
p = Pane("-i", program="/bin/sh")
p.go(1)
p.type(f"/bin/sh -c '{E2D} {app}; echo over'\n")
p.go(8, b"\x1b_Ga=T")
mine = lambda: [int(l.split()[0]) for l in subprocess.run(["ps", "-axo", "pid=,command="], capture_output=True, text=True).stdout.split("\n") if f"{E2D} {app}" in l and "/bin/sh" not in l]
before = mine()
os.kill(p.pid, signal.SIGHUP)
p.go(1)
p.kill()
time.sleep(1)
ok("e2d in a script ends with its pane", len(before) == 1 and not mine(), (before, mine()))
for k in mine(): os.kill(k, signal.SIGKILL)

# Who reads the answers of a test may have enough, as head has. Expected: the code of a program that ends by SIGPIPE, as cat has it, and no word.
def enough(*command):
    r = subprocess.run(["/bin/bash", "-c", '"$@" | head -1 >/dev/null; echo "${PIPESTATUS[0]}"', "bash", *map(str, command)], input="tree\n" * 400, capture_output=True, text=True, timeout=60); return r.stdout.strip(), r.stderr
big = folder() / "big"; big.write_text("line\n" * 200000)
mine_, cats = enough(E2D, "test", script("for (let i = 0; i < 200; i++) stage.add(rect({ x: i }));")), enough("/bin/cat", big)
ok("head ends a test without a fault", mine_ == cats == ("141", ""), (mine_, cats))

# A fault in the engine itself. Somebody takes the folder of the pictures away, so it cannot write the next one, which is a panic. The terminal is not its to keep.
# It keeps up to eight files open and would go on in those, so the pane gets larger than they are and it needs a new one.
look("a panic", lambda p: (shutil.rmtree(pictures(p.pid)), p.size(300, 200), p.go(1.5)), seconds=8)
# And before the first picture: a folder that cannot be made is said, and the terminal was never touched.
no = folder() / "file"; no.write_text(""); keep = os.environ.get("TMPDIR"); os.environ["TMPDIR"] = str(no)
p = Pane(script("stage.add(rect({}));"))
if keep is None: del os.environ["TMPDIR"]
else: os.environ["TMPDIR"] = keep
ok("no folder for the pictures: it ends and says so", p.gone(8) and b"folder" in p.got and p.code != 0, p.got[-300:])
ok("  and the terminal is as it was", termios.tcgetattr(p.fd) == p.before and b"\x1b[?1049h" not in p.got, p.got[-200:]); p.kill()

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

# An application ends by itself, with a code, and a program hears that it is over before it is killed.
HEARS = "import signal, sys, time\ndef end(*a):\n    open(sys.argv[1], 'w').write('heard')\n    sys.exit(0)\nsignal.signal(signal.SIGTERM, end)\nprint('{\"children\": [{\"type\": \"rect\"}]}', flush=True)\nfor line in sys.stdin:\n    if '\"q\"' in line: print('{\"quit\": 5}', flush=True)\n"
for what, key, code, make in [
    ("quit(3) in a script", "q", 3, lambda f: [script("stage.add(rect({})); on('key', e => { if (e.key === 'q') quit(3); });")]),
    ("a program that prints quit", "q", 5, lambda f: ["run", "python3", script(HEARS, "app.py"), str(f)]),
    ("ctrl-c to a program", "\x03", 0, lambda f: ["run", "python3", script(HEARS, "app.py"), str(f)])]:
    f = folder() / "heard"
    p = Pane(*make(f))
    p.go(8, b"\x1b_Ga=T")
    p.go(0.5)
    p.type(key)
    ok(f"{what} ends e2d with {code}", p.gone(4) and os.waitstatus_to_exitcode(p.code) == code, p.code)
    ok("  and the terminal is given back", all(o in p.got[-400:] for o in OFF), p.got[-200:])
    if len(make(f)) > 1: ok("  and the program hears of it", f.exists() and f.read_text() == "heard")
    p.kill()

# What is wrong at the start is said before the terminal is touched.
for args, says in [([], "e2d FILE.js"), (["nothing.js"], "no file"), (["run", "no-such-program"], "no-such-program"), (["--fps", "fast", "a.js"], "--fps"), (["--colour", "a.js"], "--colour")]:
    r = subprocess.run([E2D, *args], capture_output=True, text=True, timeout=20, cwd=TMP)
    ok(f"e2d {' '.join(args)} says what is wrong", r.returncode in (1, 2) and says in r.stderr and "\x1b" not in r.stdout, r)
r = subprocess.run([E2D, "page"], capture_output=True, text=True, timeout=20)
ok("e2d page prints the page", r.returncode == 0 and r.stdout == (ROOT / "docs/PAGE.md").read_text())
end()
