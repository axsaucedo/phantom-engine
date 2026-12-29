#!/usr/bin/env python3
"""The tower defence game in e2d: towers.test, which plays it by hand and by js, loses and wins, saves and goes on. Expected: the rules of the game, our own."""
from lib import *

APP = ROOT / "examples/towers"
save = folder() / "save.json"   # nobody's own game is touched
r = subprocess.run([E2D, "test", APP / "towers.js", "--seed", "3", "--save", save], input=(APP / "towers.test").read_text(), cwd=TMP, capture_output=True, text=True, timeout=300)
bad = [l for l in r.stdout.split("\n") if l.startswith("wrong")]
ok(f"towers.test, {r.stdout.count(chr(10) + 'ok: ')} expectations", r.returncode == 0 and not bad and "ok: " in r.stdout, bad or r.stdout[-400:] + r.stderr[-300:])
end()
