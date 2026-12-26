#!/usr/bin/env python3
"""How many scenes can go side by side, each a program of its own? many.py E2D APPS OUT     Ends what it started above 3 GB together.
Each opens home with 12 agents, uses it for 4 seconds of its own clock, and draws 6 pictures. Memory is what macOS calls the footprint."""
import subprocess, sys, time, pathlib, re, ctypes, threading
E2D, APPS, T = sys.argv[1], pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]).resolve(); T.mkdir(parents=True, exist_ok=True)
def foot(pid):
    b = (ctypes.c_uint64 * 40)(); return b[9] / 1e6 if ctypes.CDLL(None).proc_pid_rusage(pid, 4, ctypes.byref(b)) == 0 else 0
print(f"{'side by side':>12}{'seconds':>9}{'a scene':>9}{'MB each':>9}{'MB all':>8}")
for n in (1, 2, 4, 8, 16):
    t = time.time(); ps = []
    for i in range(n):
        p = subprocess.Popen([E2D, "test", str(APPS / "home/home.js"), "--data", str(APPS / "home/agents/12.json")], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, cwd=T)
        p.stdin.write("wait 1000\nkey Space\nwait 3000\n" + "".join(f"wait 100\nshot {T}/many-{i}-{j}.png\n" for j in range(6)) + "js 1\n"); p.stdin.flush(); ps.append(p)
    most = 0; over = False; done = [False] * n
    def read(i):
        for l in ps[i].stdout:
            if l.startswith("js:"): done[i] = True; return
    for i in range(n): threading.Thread(target=read, args=(i,), daemon=True).start()
    while not all(done) and time.time() - t < 60:
        m = sum(foot(p.pid) for p in ps); most = max(most, m)
        if m > 3000: over = True; break
        time.sleep(0.02)
    took = time.time() - t; most = max(most, sum(foot(p.pid) for p in ps))
    for p in ps: p.kill(); p.wait()
    print(f"{n:12}{took:9.2f}{took / n:9.2f}{most / n:9.0f}{most:8.0f}" + ("  stopped: over 3 GB" if over else "" if all(done) else "  not done in 60 s"), flush=True)
    if over: break
for f in T.glob("many-*.png"): f.unlink()
