#!/usr/bin/env python3
"""Is the past exactly the same when it is played again? back.py E2D APPS
For each project: open it, use it for some seconds, note one number for all nodes and one for all pixels at three moments, go back to each, and compare.
The expected answer is the program's own first run."""
import subprocess, sys, re, time, pathlib, threading
E2D, APPS = sys.argv[1], pathlib.Path(sys.argv[2]); T = pathlib.Path(sys.argv[3]); T.mkdir(parents=True, exist_ok=True)
SPARKS = T / "sparks.js"
SPARKS.write_text('const d = stage.add(text({ x: 20, y: 20, text: "", fontSize: 30 })); stage.add(particles({ x: 800, y: 500, rate: 80 }));\nconst b = stage.add(circle({ id: "b", x: 100, y: 500, r: 40, fill: "#a870ff", draggable: true }));\nonFrame((t) => { b.y = 500 + 200 * Math.sin(t) + Math.random() * 20; d.text = String(new Date()) + Date.now(); });\nb.on("click", async () => { d.fill = "#ff5e87"; const o = await run("date", "+%N"); b.x += o.length + Math.random() * 100; });')
CASES = {
    "chance, clock, sparks, a command": ([SPARKS], ["wait 500", "click b", "wait 700", "drag b 900,600", "wait 900"]),
    "home, 12 agents": ([APPS / "home/home.js", "--data", APPS / "home/agents/12.json"], ["wait 1000", "key Space", "wait 700", "key j", "wait 1500", "key F", "wait 900"]),
    "timeline": ([APPS / "timeline/timeline.js", "--data", APPS / "timeline/sample.json"], ["wait 800", "wheel 800,500 -1", "wait 700", "key j", "wait 700", "key Enter", "wait 900"]),
    "disk": ([APPS / "disk/disk.js", APPS / "disk/made.json"], ["wait 800", "click 850,300", "wait 700", "key Enter", "wait 500", "key Backspace", "wait 900"]),
}
bad = 0
for name, (argv, commands) in CASES.items():
    p = subprocess.Popen([E2D, "test", *map(str, argv)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, cwd=T)
    limit = threading.Timer(90, p.kill); limit.start()
    out = []
    def ask(c, starts):
        p.stdin.write(c + "\n"); p.stdin.flush()
        for l in p.stdout:
            out.append(l.strip())
            if l.startswith(starts): return l.strip()
        raise SystemExit(name + ": ended\n" + "\n".join(out[-5:]))
    marks = []
    for c in commands:
        p.stdin.write(c + "\n")
        if c.startswith("wait"): marks.append(ask("mark", "mark:"))
    end = int(re.search(r"at (\d+) ms", marks[-1])[1]); lines = []
    for m in reversed(marks):
        at = int(re.search(r"at (\d+) ms", m)[1]); t = time.time()
        b = ask("to " + re.search(r"(\d+) acts", m)[1], "back:"); took = time.time() - t; again = ask("mark", "mark:"); end = int(re.search(r"at (\d+) ms", again)[1])
        nodes, pixels = [x == y for x, y in zip(m.split()[1:3], again.split()[1:3])][::-1]
        same = nodes and pixels; bad += not same
        lines.append(f"   {'same ' if same else 'OTHER'} at {at} ms (scene {'same' if nodes else 'other'}, pixels {'same' if pixels else 'other'}); {b[6:]}")
    print(name); print("\n".join(lines)); w = [l for l in out if l.startswith("wrong")]; w and print("   ", w[:3])
    p.stdin.close(); p.wait(20); limit.cancel()
print(bad, "moments differ"); sys.exit(bad > 0)
