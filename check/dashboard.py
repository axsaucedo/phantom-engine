#!/usr/bin/env python3
"""The dashboard from outside: what the map shows (dashboard.test on the made lists), how many pictures it draws in a terminal of our own, and the way to a ph of
our own and back. Expected: our own rules in apps/dashboard/README.md, and ph ls --json of the real ph for what it is told."""
from lib import *
import shutil

APP, NOW = ROOT / "apps/dashboard", 1798300000
DATA = json.loads((APP / "data/27.json").read_text())
os.environ["DASHBOARD_NOW"] = str(NOW)
def changed(f):
    a = json.loads(json.dumps(DATA))
    for p in a: f(p)
    return a

# The lists that are hard.
d = folder()
for f in (APP / "data").iterdir(): shutil.copy(f, d)
def calm(p):
    p.update(waiting_since=None, needs="", kind="", state={"blocked": "working", "error": "idle"}.get(p["state"], p["state"]))
first = [p["pane"] for p in DATA if not p["lead"] and not p["shell"] and not p["needs"]][:7]
def many(p):
    if p["pane"] in first: p.update(state="blocked", waiting_since=NOW - 500 * (first.index(p["pane"]) + 1) ** 2)
one = lambda pane, **more: {**DATA[6], "pane": pane, "message": "m", "about": "", "parent": "", "children": [], "project": "/work/x", **more}
ODD = [one("self", parent="self"), one("a", parent="b"), one("b", parent="a"), one("orphan", parent="gone"), one("p7", tab_name="twin"), one("p8", tab_name="twin"),
    one("x" * 300, state="blocked", message="y" * 3000, waiting_since=NOW - 9999), one("\x1b[31mred\x07\n line", message="\x1b]0;t\x07ctl\x00\x01" + chr(0x202e) + "abc", state="weird"), one("日本語の名前 😀", message="مرحبا 😀", state="error", waiting_since=NOW - 99),
    one("kids", children=[{"id": i, "name": f"kid {i}", "state": "working"} for i in range(30)]), one("nowhere", project="", folder=""), one("bad", children="no", message=None, project=7, waiting_since="soon"), None, 5, {"pane": 9}, one("a"), one("__proto__", state="constructor")]
FORTY = json.loads((APP / "data/40.json").read_text())
again = lambda p: {**p, "pane": p["pane"] + "-2", "tab_name": p["tab_name"] + "-2", "parent": p["parent"] if p["parent"] == "phantom" else p["parent"] + "-2", "needs": "", "kind": "", "waiting_since": None, "state": {"blocked": "working", "error": "idle"}.get(p["state"], p["state"]), "children": []}
for name, a in {"calm": changed(calm), "many": changed(many), "0": [], "odd": ODD, "80": FORTY + [again(p) for p in FORTY[1:]]}.items(): (d / f"{name}.json").write_text(json.dumps(a))
r = subprocess.run([E2D, "--in", d, "test", APP / "dashboard.js", "--data", "live.json"], input=(APP / "dashboard.test").read_text(), capture_output=True, text=True, timeout=200)
said, asked = r.stdout.split("\n"), (APP / "dashboard.test").read_text().count("\njs ")
ok(f"dashboard.test, {sum(l.startswith('ok') for l in said)} expectations", r.returncode == 0 and "ok: rest" in said, [l for l in said if l.startswith("wrong")] or r.stdout[-400:] + r.stderr[-300:])
ok(f"  and all {asked} that it asked by js are so", said.count("js: true") == asked, [l for l in said if l.startswith("js")])

ok("the README says that the phantom comes first above the map", "the phantom first if it waits" in (APP / "README.md").read_text())

# How many pictures: at rest none, for minutes. The ages tick once a minute, and that is one picture.
f = d / "live.json"
def put(a):
    (d / "new").write_text(json.dumps(a)); (d / "new").rename(f)
def drawn(p, seconds):
    n = len(p.times); p.go(seconds); return len(p.times) - n
put(DATA)
p = Pane(str(APP / "dashboard.js"), "--data", str(f), cols=105, rows=61, cell=(16, 33))
p.go(8, b"\x1b_Ga=T"); began = time.time(); p.go(2)
n = drawn(p, 20)
ok("at rest nothing is drawn in 20 s", n == 0, n)
# What nobody sees: other numbers of sessions and tabs, and a second more or less, as ph says it.
for i in range(5):
    put(changed(lambda q: q.update(session=f"other{i}", tab=q["tab"] + i, waiting_since=q["waiting_since"] and q["waiting_since"] + i % 2)))
    n = drawn(p, 1); ok(f"a change that nobody sees, {i + 1}, draws nothing", n == 0, n)
# Why some times here have ROUND added: since 27 December 2026 the owner wants the marks of who works to turn all the time. After each change e2d draws them for one
# round as whole pictures, twelve steps of 100 ms and a little, and only then nothing. Without marks that turn the limits are those before the plus. Whatever takes
# longer than this is a fault: do not raise it without a reason as good as that one.
ROUND = 1.3
# A change is a glide of 200 ms, and for another state a light that swells for about a second and a half. Then the rings of who works are drawn for one round of 1.2 s,
# and from then on they turn without a picture (check/spin.py).
def burst(seconds):
    n = len(p.times); p.go(seconds); t = p.times[n:]
    return len(t), (t[-1] - t[0] if t else 0)
a = changed(lambda q: None); a[2]["message"] = "Runs the last ten"; put(a)
n, span = burst(3.5); ok(f"other words draw {n} pictures in {span:.1f} s", n >= 3 and span < 2.6, (n, span))
n = drawn(p, 3); ok("  and then it rests", n == 0, n)
a[6].update(state="blocked", waiting_since=NOW, kind="question", message="Which of the two?"); put(a)
n, span = burst(5); ok(f"one that begins to wait draws {n} pictures in {span:.1f} s", n >= 3 and span < 2.6 + ROUND, (n, span))
n = drawn(p, 3); ok("  and then it rests", n == 0, n)
n, span = burst(max(1, began + 66 - time.time()))
ok(f"the minute is one glide of the ages: {n} pictures in {span * 1000:.0f} ms", 1 <= n and span < 0.5 + ROUND, (n, span))
for size in [(40, 20), (211, 64), (60, 40), (41, 21), (105, 61)]: p.size(*size); p.go(0.15)
p.go(2.5); ok("sizes that follow each other end in the right one", p.picture()[:2] == (105 * 16, 60 * 33), p.picture()[:2])
n = drawn(p, 2); ok("  and it rests again", n == 0, n)
# The hand: nothing over empty ground or within one session, and never more than 20 pictures a second, whatever it passes over.
def hand(p, seconds, where):
    n, t, i = len(p.times), time.time(), 0
    while time.time() < t + seconds: p.mouse("move", *where(i)); p.go(1 / 60); i += 1
    return len(p.times) - n
hand(p, 0.5, lambda i: (1200, 60)); p.go(0.5)
n = hand(p, 2, lambda i: (1100 + i % 100, 40 + i % 60)); ok("a pointer over empty ground draws nothing", n == 0, n)
n = hand(p, 2, lambda i: (1300 + i % 100, 1820 + i % 60)); ok("  nor on the empty ground of the map", n == 0, n)
n = len(p.times); hand(p, 2, lambda i: (60 + i % 100, 1000 + i % 10)); t = p.times[n:]
ok(f"within one session its card opens once: {len(t)} pictures in {(t[-1] - t[0]) * 1000 if t else 0:.0f} ms", t and t[-1] - t[0] < 0.5 + ROUND, t)
n = len(p.times); p.mouse("move", 1200, 60); p.go(2.5); t = p.times[n:]
ok(f"  and when it rests on empty ground the card closes: {len(t)} pictures in {(t[-1] - t[0]) * 1000 if t else 0:.0f} ms", t and t[-1] - t[0] < 0.5 + ROUND, t)
# A hand that holds the map takes it along: a picture for nearly each move, and the last one is where it was let go.
n = len(p.times); p.mouse("down", 1300, 1820)
for i in range(30): p.mouse("drag", 1300 - i * 8, 1820 - i * 5); p.go(1 / 60)
n = len(p.times) - n; p.mouse("up", 1300 - 232, 1820 - 145); ok(f"30 moves of a hand that holds the map draw {n} pictures", n >= 10, n)
p.type("\x7f"); p.go(3)
# It is looked at after 50 ms and again after 100: by then this one is 540 pixels further down, on another card or on none.
n = hand(p, 2, lambda i: (500, 300 + i % 16 * 90)); ok("a pointer that passes over the sessions draws nothing", n == 0, n)
p.type("q"); ok("q ends it", p.gone() and p.code == 0, p.code); p.kill()

# Its ends, and the ground of the terminal that is seen between the cards.
def shown():
    p = Pane(str(APP / "dashboard.js"), "--data", str(APP / "data/12.json"), cols=105, rows=61, cell=(16, 33)); p.go(8, b"\x1b_Ga=T"); p.go(2); return p
p = shown(); w, high, f = p.picture(); a = pathlib.Path(f).read_bytes()[:w * high * 4][3::4]
ok("the ground of the terminal is seen in more than a third of the map", a.count(0) > len(a) / 3, a.count(0) / len(a))
ok("  and through its cards, which are a tone of 8 percent", sum(a.count(v) for v in (19, 20, 21)) > len(a) / 10, [round(a.count(v) / len(a), 3) for v in (19, 20, 21, 255)])
ok("its foot names the key that goes back, and no time", b"backspace goes back" in p.got and b"ms a frame" not in p.got and b"ctrl-c ends" not in p.got)
p.type("m"); ok("m ends it", p.gone() and p.code == 0, p.code); p.kill()
p = shown(); p.type("\x1b"); ok("Escape does not end it", not p.gone(1.5))
p.type("n"); p.go(0.5); p.type("\x7f"); ok("Backspace lets go of a card and does not end it", not p.gone(1.5))
p.type("\x7f"); ok("  and with nothing to let go of it ends", p.gone() and p.code == 0, p.code); p.kill()

# No ph at all.
os.environ["PH_BIN"] = str(d / "no-such-ph")
p = Pane(str(APP / "dashboard.js"), cols=60, rows=40, cell=(16, 33)); p.go(5)
n = drawn(p, 5); ok("without a ph it says so once and rests", n == 0 and p.times, n)
p.type("\t"); ok("  and Tab ends it, for ph to show its list of tasks in the same pane", p.gone() and p.code == 0, p.code); p.kill()

# A real ph, our own: its socket, its folder and its home are in tmp.
PH = pathlib.Path(shutil.which("ph") or pathlib.Path.home() / ".local/bin/ph")
if not PH.exists(): ok("ph is missing on this machine, so the last part was not tried", False); end()
h = ROOT / f"tmp/d{os.getpid()}"; (h / "stores").mkdir(parents=True)
del os.environ["DASHBOARD_NOW"]
env = {"PATH": "/usr/bin:/bin", "LANG": "en_US.UTF-8", "SHELL": "/bin/sh", "PH_DEFAULT_CMD": "/bin/sh", "TERM": "xterm-ghostty", "HOME": str(h), "PH_SOCK": str(h / "s"), "PH_DIR": str(h), "PH_STORES": str(h / "stores"), "PH_BIN": str(PH)}
ph = lambda *a: subprocess.run([PH, *map(str, a)], env=env, capture_output=True, text=True, timeout=30).stdout
front = lambda: [q["pane"] for q in json.loads(ph("ls", "--json")) if q["focused"]]
def session(name, state, words="says a word"):
    ph("new", "-n", name, "--", "/bin/sh", "-c", 'while read s w; do printf "\\033]7501;state=%s:msg=%s\\033\\\\" "$s" "$w"; done')
    tell(name, state, words)
def tell(name, state, words): ph("send", name, f"{state} {base64.b64encode(words.encode()).decode()}", "--enter")
daemon = subprocess.Popen([PH, "daemon", h / "s", h / "layout.json", h / "log.jsonl"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
p = None
try:
    until = time.time() + 10
    while not (h / "s").exists() and time.time() < until: time.sleep(0.1)
    for name in ("alpha", "beta", "gamma"): session(name, "working")
    time.sleep(1)
    keep = dict(os.environ); os.environ.update(env)
    p = Pane(str(APP / "dashboard.js"), cols=105, rows=61, cell=(16, 33)); os.environ.clear(); os.environ.update(keep)
    p.go(8, b"\x1b_Ga=T"); p.go(3)
    n = drawn(p, 12); ok("beside a real ph at rest nothing is drawn in 12 s", n == 0, n)
    tell("beta", "blocked:kind=question", "Which one?"); t, n = time.time(), len(p.times)
    while len(p.times) == n and time.time() < t + 5: p.go(0.02)
    ok(f"one that asks is seen after {time.time() - t:.1f} s", len(p.times) > n and time.time() - t < 2.6)
    p.go(5); n = drawn(p, 12); ok("  and nothing is drawn after its light has run, though ph says the second anew", n == 0, n)
    ph("focus", "gamma"); p.go(0.5); p.type("n"); p.go(0.5); p.type("\r"); p.go(1.5)
    ok("n and Enter go to who waits", front() == ["beta"], front())
    p.type("\x03"); ok("ctrl-c ends it", p.gone()); p.kill()
    pane = ph("new", "--right", "alpha", "--", E2D, APP / "dashboard.js").strip(); time.sleep(4)
    mine = lambda: subprocess.run(["/usr/bin/pgrep", "-P", str(daemon.pid), "-f", "dashboard.js"], capture_output=True, text=True).stdout.split()
    was = mine(); ph("close", pane); time.sleep(2)
    ok("in a pane beside another it runs, and closing that leaves no process", len(was) == 1 and not mine() and not there(was[0]), (was, mine()))
finally:
    if p: p.kill()
    daemon.terminate(); daemon.wait(10); time.sleep(0.5); shutil.rmtree(h, ignore_errors=True)
end()
