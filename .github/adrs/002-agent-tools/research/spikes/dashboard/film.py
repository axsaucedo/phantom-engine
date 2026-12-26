#!/usr/bin/env python3
"""A short film of the dashboard from made-up data: film.py E2D DASHBOARD_DIR OUT.mp4. Each picture is taken in e2d test, by its own clock, so it shows what the pane shows."""
import json, os, pathlib, shutil, subprocess, sys
e2d, app, out = sys.argv[1], pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3])
T = out.parent / "frames"; shutil.rmtree(T, ignore_errors=True); T.mkdir(parents=True)
now, list_ = 1798300000, json.loads((app / "data/27.json").read_text())
want = {p["pane"]: (p["state"], p.get("waiting_since"), p.get("message", ""), p.get("needs", ""), p.get("kind", "")) for p in list_ if p.get("waiting_since") or p["state"] == "error"}
for p in list_:
    if p["pane"] in want: p.update(state="working", waiting_since=None, needs="", kind="", message="Goes on with its part")
f = T / "live.json"; f.write_text(json.dumps(list_)); n = 0; do = ["size 105x61", "wait 2500"]
def film(seconds):
    global n
    for _ in range(int(seconds * 25)): do.extend((f"shot {T}/{n:04}.png", "wait 40")); n += 1
film(1.5)
for pane, (state, since, message, needs, kind) in sorted(want.items(), key=lambda w: w[1][1] or now):
    i = next(i for i, p in enumerate(list_) if p["pane"] == pane)
    list_[i].update(state=state, waiting_since=since, message=message, needs=needs, kind=kind)
    (T / f"{pane}.json").write_text(json.dumps(list_)); do.append(f"copy {T}/{pane}.json {f}"); film(1.6)
do.append("key Tab"); film(1.2); do.append("key Tab"); film(1.2); do.append("key Escape"); film(0.8)
r = subprocess.run([e2d, "test", app / "dashboard.js", "--data", f], input="\n".join(do) + "\n", capture_output=True, text=True, timeout=500, env=os.environ | {"DASHBOARD_NOW": str(now)})
print([l for l in r.stdout.split("\n") if l.startswith("wrong")][:3], n, "pictures")
subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-framerate", "25", "-i", T / "%04d.png", "-vf", "scale=1000:-2", "-pix_fmt", "yuv420p", "-crf", "20", out], check=True)
shutil.rmtree(T)
