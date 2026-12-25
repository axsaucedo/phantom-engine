"""What an application on stage costs, measured as cost/measure.py does it: measure.py TURNS SECONDS STAGE
12 cards, of which 4 are at work, and one to drag. ph, the terminal and the data are our own."""
import importlib.util, os, pathlib, statistics, sys, tempfile

spec = importlib.util.spec_from_file_location("cost_measure", pathlib.Path(__file__).resolve().parents[1] / "cost/measure.py")
cost = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cost)

APP = '''import json, sys
work = sys.argv[1] != "rest"
def card(n):
    s = "working" if work and n % 3 == 1 else "idle"
    return {"id": f"c{n}", "card": True, "w": 380, "h": 170, "x": n % 4 * 480, "y": n // 4 * 330, "state": s, "live": s == "working", "drag": True, "children": [
        {"flow": "right", "align": "center", "children": [{"kind": "sign", "state": s}, {"kind": "text", "text": f"card {n}", "bold": True, "size": 28}]},
        {"kind": "text", "text": "Reads the report of the last phase", "size": 20, "color": "dim"}]}
links = [{"kind": "link", "from": f"c{n}", "to": f"c{n + 1}", "live": work and n % 3 == 0} for n in range(11) if n % 4 != 3]
print(json.dumps({"flow": "free", "children": [card(n) for n in range(12)] + links}), flush=True)
for line in sys.stdin:
    pass
'''

turns, seconds, stage = int(sys.argv[1]), float(sys.argv[2]), sys.argv[3]
rows = {}
with tempfile.NamedTemporaryFile("w", suffix=".py") as app, cost.ph_window() as (ph, t, daemon):
    app.write(APP)
    app.flush()
    for _ in range(turns):
        for mode in ["rest", "lights", "drag"]:
            rows.setdefault(mode, []).append(cost.one(ph, t, daemon, mode, seconds, f"{stage}:run:/usr/bin/python3:{app.name}:{mode}"))
            os.write(t.fd, b"\x03")
for mode, v in rows.items():
    print(mode.ljust(8), "  ".join(f"{n} {statistics.median(c):.1f} ({min(c):.1f}-{max(c):.1f})" for n, c in zip(cost.NAMES, zip(*v)) if n not in ("KB if repeat", "KB if kept")))
