"""What an application on play costs in a ph of our own, measured as cost/measure.py does it: measure.py TURNS SECONDS PLAY FILE.js ..."""
import importlib.util, os, pathlib, statistics, sys, time
spec = importlib.util.spec_from_file_location("cost_measure", pathlib.Path(__file__).resolve().parents[1] / "cost/measure.py")
cost = importlib.util.module_from_spec(spec); spec.loader.exec_module(cost)
turns, seconds, play, files = int(sys.argv[1]), float(sys.argv[2]), sys.argv[3], sys.argv[4:]
lock = pathlib.Path(__file__).resolve().parents[6] / "tmp/measure.lock"
lock = pathlib.Path(str(lock).split("/.github/worktrees/")[0] + "/tmp/measure.lock") if "/.github/worktrees/" in str(lock) else lock
until = time.time() + 600
while True:
    try: lock.mkdir(); break
    except FileExistsError:
        if time.time() > until: lock.rmdir()
        time.sleep(1)
try:
    rows = {}
    with cost.ph_window() as (ph, t, daemon):
        for _ in range(turns):
            for f in files:
                rows.setdefault(f, []).append(cost.one(ph, t, daemon, "lights", seconds, f"{play}:{f}"))
                os.write(t.fd, b"\x03"); time.sleep(0.3)
finally:
    lock.rmdir()
for f, v in rows.items():
    print(pathlib.Path(f).name.ljust(12), "  ".join(f"{n} {statistics.median(c):.1f}" for n, c in zip(cost.NAMES, zip(*v)) if n in ("ours %", "daemon %", "client %", "frames/s", "KB/frame", "KB/s", "load")))
