#!/usr/bin/env python3
"""The program monitor from outside: monitor.test in e2d, and in a terminal of our own how it ends. Expected: the code of make run beside it, and for the rest our own rules."""
import lib, shutil
from lib import *

APP = ROOT / "apps/monitor"
os.environ["E2D"] = lib.E2D
os.environ.pop("MAKEFLAGS", None), os.environ.pop("MAKELEVEL", None)

d = folder()
(d / "old.txt").touch()
r = subprocess.run([E2D, "test", "run", sys.executable, APP / "monitor.py", "-f", APP / "made.mk"], cwd=d, stdin=open(APP / "monitor.test"), capture_output=True, text=True, timeout=200)
bad = [l for l in r.stdout.split("\n") if l and not l.startswith(("ok", "event"))]
ok("monitor.test", r.returncode == 0 and not bad and r.stdout.count("ok: ") == (APP / "monitor.test").read_text().count("\nexpect "), bad or r.stdout[-300:] + r.stderr[-300:])

# A graph wider than any number that e2d takes.
(d / "Makefile").write_text("all: t0\n" + "".join(f"t{i}: t{i + 1}\n" for i in range(900)) + "t900:\n\t@echo first\n")
r = subprocess.run([E2D, "test", "run", sys.executable, APP / "monitor.py", "-C", d], input="size 100x30\nwait 6000\nexpect title text t900\nkey ArrowLeft\nkey ArrowRight\nwait 300\nexpect step:t899\ndrag 800,150 500,150\nwait 300\nexpect rest\n", capture_output=True, text=True, timeout=60)
ok("900 steps in a row are drawn", r.returncode == 0 and "wrong" not in r.stdout, r.stdout[-400:])
(d / "Makefile").write_text("all: t0\n" + "".join(f"t{i}: t{i + 1}\n" for i in range(29)) + "t29:\n\t@echo first\n")
r = subprocess.run([E2D, "test", "run", sys.executable, APP / "monitor.py", "-C", d], input="size 100x30\nwait 3000\nexpect no step:t0\nkey f\nwait 400\nexpect step:t29\nexpect step:t0\nkey Escape\nwait 400\nexpect no step:t0\n", capture_output=True, text=True, timeout=60)
ok("f shows the whole graph, and Escape goes back", r.returncode == 0 and "wrong" not in r.stdout, r.stdout[-400:])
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
