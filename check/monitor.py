#!/usr/bin/env python3
"""The program monitor from outside: monitor.test in e2d, and in a terminal of our own how it ends. Expected: the code of make run beside it, and for the rest our own rules."""
import lib, shutil
from lib import *

APP = ROOT / "examples/monitor"
os.environ["E2D"] = lib.E2D
os.environ.pop("MAKEFLAGS", None), os.environ.pop("MAKELEVEL", None)

d = folder()
(d / "old.txt").touch()
r = subprocess.run([E2D, "test", "run", sys.executable, APP / "monitor.py", "-f", APP / "made.mk"], cwd=d, stdin=open(APP / "monitor.test"), capture_output=True, text=True, timeout=200)
bad = [l for l in r.stdout.split("\n") if l and not l.startswith(("ok", "event"))]
ok("monitor.test", r.returncode == 0 and not bad and 0 < r.stdout.count("ok: ") == (APP / "monitor.test").read_text().count("\nexpect "), bad or r.stdout[-300:] + r.stderr[-300:])

# A graph wider than any number that e2d takes.
(d / "Makefile").write_text("all: t0\n" + "".join(f"t{i}: t{i + 1}\n" for i in range(900)) + "t900:\n\t@echo first\n")
r = subprocess.run([E2D, "test", "run", sys.executable, APP / "monitor.py", "-C", d], input="size 100x30\nwait 6000\nexpect title text t900\nkey ArrowLeft\nkey ArrowRight\nwait 300\nexpect step:t899\ndrag 800,150 500,150\nwait 300\nexpect rest\n", capture_output=True, text=True, timeout=60)
ok("900 steps in a row are drawn", r.returncode == 0 and "wrong" not in r.stdout, r.stdout[-400:])
(d / "Makefile").write_text("all: t0\n" + "".join(f"t{i}: t{i + 1}\n" for i in range(29)) + "t29:\n\t@echo first\n")
r = subprocess.run([E2D, "test", "run", sys.executable, APP / "monitor.py", "-C", d], input="size 100x30\nwait 3000\nexpect no step:t0\nkey f\nwait 400\nexpect step:t29\nexpect step:t0\nkey Escape\nwait 400\nexpect step:t0\nkey Backspace\nwait 400\nexpect no step:t0\n", capture_output=True, text=True, timeout=60)
ok("f shows the whole graph, and Backspace goes back", r.returncode == 0 and "wrong" not in r.stdout, r.stdout[-400:])
# The wheel, in the words that e2d and a program say to each other: what is under the pointer stays there, as in every map. 20 rows of 10 steps, more than fits.
(d / "Makefile").write_text("all:" + "".join(f" r{r}c9" for r in range(20)) + "\n" + "".join(f"r{r}c{c}:" + (f" r{r}c{c - 1}" if c else "") + "\n\t@true\n" for r in range(20) for c in range(10)))
p = subprocess.Popen([sys.executable, APP / "monitor.py", "-C", d], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
scenes = []
threading.Thread(target=lambda: [scenes.append(json.loads(l)) for l in p.stdout], daemon=True).start()
def say(**e):
    p.stdin.write(json.dumps(e) + "\n"); p.stdin.flush(); time.sleep(0.4)
    g = next(n for n in scenes[-1]["children"][0]["children"] if n.get("id") == "graph"); return g["x"], g["y"], g["scale"]
# A graph that is long is drawn from a place near what is seen, and this one is short enough to be drawn from its corner.
def under(g, x, y): return (x - g[0]) / g[2], (y - g[1]) / g[2]
def wheel(by, x=1000, y=300, across=0, **more): return say(type="wheel", id="graph", x=x, y=y, deltaX=across, deltaY=by, **more)
# The first picture comes late on a slow Mac, and then the graph still has to come to rest.
p.stdin.write(json.dumps({"type": "resize", "width": 1600, "height": 990}) + "\n"); p.stdin.flush()
until = time.time() + 60
while not scenes and time.time() < until: time.sleep(0.1)
time.sleep(6)
a = say(type="drop", id="graph", nodeX=-900, nodeY=-600)
b = wheel(-1); near = lambda a, b, by=0.6: all(abs(i - j) < by for i, j in zip(a, b))
ok("the wheel makes the graph of monitor larger", abs(b[2] / a[2] - 1.25) < 0.01, (a, b))
ok("  and what is under the pointer stays there", near(under(a, 1000, 300), under(b, 1000, 300)), (a, b))
c = wheel(-1, 400, 200); ok("  also at another place", c[2] > b[2] and near(under(b, 400, 200), under(c, 400, 200)), (b, c))
c = wheel(1, 400, 200); ok("  and the other way it goes back", near(b, c, 1.5), (b, c))
c = wheel(1, shift=True); ok("with shift it moves the graph across", c[2] == b[2] and c[0] < b[0] - 20 and abs(c[1] - b[1]) < 1.5, (b, c))
c = wheel(0, across=-1); ok("  and so does a wheel that goes across", near(b, c, 1.5), (b, c))
for _ in range(16): c = wheel(-1)
ok("it ends at three times the size", 2.9 < c[2] <= 3.01, c)
for _ in range(24): c = wheel(1)
low = c[2]; say(type="key", key="f"); ok("  and where all of it is seen, as with f", abs(say(type="key", key="f")[2] - low) < 0.01, (low, c))
c = wheel(-1); ok("from all of it the wheel goes on", abs(c[2] / low - 1.25) < 0.01, (low, c))
say(type="key", key="Backspace"); c = say(type="key", key="Backspace"); ok("Backspace gives the graph its own size again", abs(c[2] - a[2]) < 0.001, (a, c))
p.stdin.close(); p.wait(10)
(d / "Makefile").write_text("fine:\n\t@echo fine\nbad:\n\techo oh; exit 9\nlong:\n\t@trap '' TERM; echo $$$$ > pid; while :; do sleep 0.2; done\nask:\n\t@read x; echo \"got $$x.\"\n")
lib.E2D = sys.executable   # so that the terminal starts monitor.py as a person does
def run(goal, key, wait=2.5, *more):
    p = Pane(APP / "monitor.py", *more, "-C", d, goal, cols=100, rows=30, cell=(16, 33))
    p.go(wait); p.type(key); gone = p.gone(); p.kill()
    return gone and os.waitstatus_to_exitcode(p.code)
for goal in ("fine", "bad", "nowhere"):
    want = subprocess.run(["make", "-C", d, goal], capture_output=True).returncode
    ok(f"q after '{goal}' gives the code of make, {want}", run(goal, "q") == want)
ok("ctrl-c after the end gives it too", run("bad", "\x03") == 2)
ok("a goal that asks gets no answer from the keys", run("ask", "q") == subprocess.run(["make", "-C", d, "ask"], stdin=subprocess.DEVNULL, capture_output=True).returncode)
for name, key in (("q", "q"), ("ctrl-c", "\x03")):
    code = run("long", key); time.sleep(2)
    ok(f"{name} ends what runs, though it does not hear, and the code is not 0", code and not there((d / "pid").read_text().strip()), code)
# From a shell, as a person starts it: what ends only us ends e2d too, and the shell has its terminal back.
lib.E2D = "/bin/sh"
for s in (signal.SIGTERM, signal.SIGHUP):
    p = Pane("-c", '"$@"; echo "code $? after"', "sh", sys.executable, APP / "monitor.py", "-C", d, "long", cols=100, rows=30, cell=(16, 33))
    p.go(2.5); us = subprocess.run(["pgrep", "-P", str(p.pid)], capture_output=True, text=True).stdout.split()
    os.kill(int(us[0]), s); gone = p.gone(); p.kill(); time.sleep(2)
    ok(f"{s.name} gives the terminal back, and nothing goes on", gone and b"\x1b[?1049l" in p.got and re.search(rb"code [1-9]\d* after", p.got.rpartition(b"\x1b[?1049l")[2]) and not there((d / "pid").read_text().strip()), p.got[-200:])
lib.E2D = sys.executable
run("bad", "q", 2.5, "--log", d / "log")
ok("--log keeps the plain output in its order", (d / "log").read_text().splitlines() == ["echo oh; exit 9", "oh", "make: *** [bad] Error 9"], (d / "log").read_text())
shutil.rmtree(d)
end()
