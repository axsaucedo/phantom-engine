#!/usr/bin/env python3
"""Where does a frame of e2d go when N shapes move? speed.py E2D     Milliseconds a frame, the middle of 3 runs of 30 frames each."""
import subprocess, sys, re, pathlib, os, statistics
E2D, HERE = sys.argv[1], pathlib.Path(__file__).resolve().parent
print(f"{'':26}{'N':>8}{'script':>9}{'tell':>9}{'read':>9}{'scene':>9}{'draw':>9}{'all':>9}{'a second':>10}")
for how, more, title in (("nodes", {}, "as it is"), ("nodes", {"E2D_FAST": "1"}, "numbers handed over"), ("nodes", {"E2D_FAST": "1", "E2D_BATCH": "1"}, "and drawn in one step"), ("some", {}, "only 1% moves"), ("path", {}, "3 paths with all")):
    for n in (100, 1000, 5000, 10000, 20000, 50000, 100000):
        env = dict(os.environ) | more
        try: r = subprocess.run([E2D, "test", str(HERE / "dots.js"), str(n), how], input="wait 60\n" + "split\n" * 3, env=env, capture_output=True, text=True, timeout=100).stdout
        except subprocess.TimeoutExpired: print(f"{title:26}{n:8}  more than 100 s"); break
        w = [l for l in r.splitlines() if l.startswith('wrong')]
        if w: print(f"{title:26}{n:8}  {w[0][:150]}", flush=True); break
        rows = [[float(x) for x in re.findall(r" ([\d.]+)", l)] for l in r.splitlines() if l.startswith("split:")]
        if not rows: print(f"{title:26}{n:8}  " + (r.strip().splitlines() or ["nothing"])[-1][:150]); break
        m = [statistics.median(c) for c in zip(*rows)]; a = sum(m)
        print(f"{title:26}{n:8}" + "".join(f"{v:9.2f}" for v in m) + f"{a:9.1f}{1000 / a:10.0f}", flush=True)
        if a > 700: break
