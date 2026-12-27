"""What a program costs in a ph of our own, as cost/measure.py does it, under the shared lock: inpane.py TURNS SECONDS PROGRAM:ARG[:ARG] ..."""
import importlib.util, os, pathlib, statistics, sys, time

spec = importlib.util.spec_from_file_location("cost_measure", pathlib.Path(__file__).resolve().parents[1] / "cost/measure.py")
cost = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cost)

LOCK = pathlib.Path(__file__).resolve().parents[6] / "tmp/measure.lock"
until = time.time() + 900
while True:
    try:
        LOCK.mkdir()
        break
    except FileExistsError:
        if time.time() - LOCK.stat().st_mtime > 600:
            LOCK.rmdir()
        elif time.time() > until:
            sys.exit("the lock never came free")
        time.sleep(1)
rows = {}
try:
    with cost.ph_window() as (ph, t, daemon):
        for _ in range(int(sys.argv[1])):
            for p in sys.argv[3:]:
                try:
                    rows.setdefault(p, []).append(cost.one(ph, t, daemon, "lights", float(sys.argv[2]), p))
                except Exception as e:
                    print(p, "failed:", repr(e))
                os.write(t.fd, b"\x03")
                time.sleep(0.5)
finally:
    LOCK.rmdir()
for p, v in rows.items():
    print(p.split("/")[-1].ljust(24), "  ".join(f"{n} {statistics.median(c):.1f}" for n, c in zip(cost.NAMES, zip(*v)) if n in ("ours %", "daemon %", "client %", "pictures/s", "KB/frame", "KB/s", "disk MB/s", "load")))
