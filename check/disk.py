#!/usr/bin/env python3
"""The program disk in e2d: disk.test on made.json, whose sizes are chosen by hand. Expected: sums and shares of those sizes, and our own rules."""
import shutil
from lib import *

APP = ROOT / "apps/disk"
made = ROOT / "tmp/disk-made.json"   # the test writes to this very copy
shutil.copy(APP / "made.json", made)
words = (APP / "disk.test").read_text()
r = subprocess.run([E2D, "test", APP / "disk.js", made], input=words, cwd=ROOT, capture_output=True, text=True, timeout=200)
bad = [l for l in r.stdout.split("\n") if l.startswith(("wrong", "FAIL", "not"))]
n = sum(l.startswith("expect ") for l in words.split("\n"))
ok(f"disk.test, {n} expectations", r.returncode == 0 and not bad and r.stdout.count("ok: ") == n, bad or r.stdout[-400:] + r.stderr[-300:])
ok("q ends it, and in a search it is a letter", r.stdout.count("quit: 0") == 1, r.stdout[-300:])
end()
