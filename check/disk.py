#!/usr/bin/env python3
"""The program disk in e2d: disk.test on made.json, whose sizes are chosen by hand. Expected: sums and shares of those sizes, and our own rules."""
import shutil
from lib import *

APP = ROOT / "examples/disk"
made = ROOT / "tmp/disk-made.json"   # the test writes to this very copy
shutil.copy(APP / "made.json", made)
words = (APP / "disk.test").read_text()
r = subprocess.run([E2D, "test", APP / "disk.js", made], input=words, cwd=ROOT, capture_output=True, text=True, timeout=200)
bad = [l for l in r.stdout.split("\n") if l.startswith(("wrong", "FAIL", "not"))]
n = sum(l.startswith("expect ") for l in words.split("\n"))
ok(f"disk.test, {n} expectations", r.returncode == 0 and not bad and r.stdout.count("ok: ") == n, bad or r.stdout[-400:] + r.stderr[-300:])
def export(*entries):
    """An export of ncdu with these in the folder /r: a name and its size, or a list with the name of a folder and what is in it."""
    one = lambda e: json.dumps({"name": e[0], "dsize": e[1]}) if isinstance(e, tuple) else "[" + ",\n".join([json.dumps({"name": e[0], "dsize": 0})] + [one(k) for k in e[1:]]) + "]"
    made.write_text('[1,2,{"progname":"by hand"},\n' + one(["/r", *entries]) + "]\n")
def holds(what, *commands):
    t = Test(APP / "disk.js", made, cwd=ROOT); out = t.ask("wait 1500", *commands); t.end(); ok(what, not t.wrong(), t.wrong())
M = 1 << 20
export(*[(f"f{i}.js", (30 - i) * M) for i in range(12)])
holds("a long list of finds stays under the pointer, and a click goes to what is pointed at", "key /", "key f", *["key ArrowDown"] * 11, "expect text \"12 of 12\"", "move 1100,200", "wait 100", "click 1100,200", "wait 400", "expect text /r/f4.js")
export(("n.mov", int(1023.7 * M)), ("t.txt", 1048525))
holds("a size just under the next unit is said in the next", 'expect text "1.0 GiB"', 'expect no text "1024 MiB"', 'expect text "1.0 MiB"', 'expect no text "1024 KiB"')
export(("huge.iso", 100 << 30), ["src", ("a.js", 300 * M), ("b.js", 200 * M)])
for size in ("149x50", "300x110"):
    holds(f"going into a very thin block and out again, at {size}", "size " + size, "wait 300", "key /", "key s", "key r", "key c", "key Enter", "wait 400", "key Enter", *["wait 20"] * 15, 'expect text "Largest in src"', "key Backspace", *["wait 20"] * 15, 'expect text "Largest in r"')
export(("huge.iso", 100 << 30), ("other.iso", 50 << 30), ("tinyneedle.txt", 3 * M))
holds("the arrows go on from something that is too small to have a block", "key /", "key n", "key e", "key e", "key Enter", "wait 400", "expect text /r/tinyneedle.txt", "key ArrowLeft", "wait 300", "expect no text /r/tinyneedle.txt", "expect text /r/huge.iso")
shutil.copy(APP / "made.json", made)
holds("the path is shown in a very low pane too", "size 80x9", "wait 300", "key c", "wait 300", 'expect text "The path, as a shell takes it"', "expect text /home/ada/work/films")
ok("q ends it, and in a search it is a letter", r.stdout.count("quit: 0") == 1, r.stdout[-300:])
end()
