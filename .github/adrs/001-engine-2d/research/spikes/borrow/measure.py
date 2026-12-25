"""Times programs in turns under the shared lock: python3 measure.py OUTDIR scene|loop. Prints the middle of 3 turns as JSON lines.

Each program prints {"ms", "p95", "cpu"} for a frame. The start is a run of one frame, timed from outside, and the memory is what
/usr/bin/time calls the peak footprint. WebKit draws in other processes, so it counts its memory itself."""
import json, os, pathlib, re, statistics, subprocess, sys, time

HERE, OUT = pathlib.Path(__file__).resolve().parent, pathlib.Path(sys.argv[1])
LOCK = pathlib.Path("tmp/measure.lock")
LOOP = HERE.parent / "loop"
if sys.argv[2] == "scene":
    gpu = ["sh", str(HERE / "webgpu.sh")]
    jobs = {(n, k, fx): [*(gpu if n == "webgpu" else [str(OUT / n)]), k, fx] for n in ["tiny", "cairo", "quartz", "web", "webgpu"]
            for k in ["1", "0.5"] for fx in "01" if fx == "0" or n in ("quartz", "web", "webgpu")}
else:
    jobs = {(n,): ["sh", str(LOOP / "run.sh"), n] for n in sys.argv[3:]}


def run(argv, frames):
    p = subprocess.run(["/usr/bin/time", "-l", *argv, frames, str(OUT / "measure.raw")], capture_output=True, text=True, timeout=90)
    wall = float(re.search(r"([\d.]+) real", p.stderr)[1]) * 1e3
    mb = int(re.search(r"(\d+)  peak memory", p.stderr)[1]) / 1e6
    try:
        return {"mb": mb, **json.loads(p.stdout.splitlines()[-1]), "start": wall}
    except (IndexError, ValueError):
        return {"failed": (p.stdout + p.stderr)[:200], "start": wall}  # a run of one frame says nothing


got = {j: [] for j in jobs}
for turn in range(3):
    until = time.time() + 1500
    while True:
        try:
            LOCK.mkdir()
            break
        except FileExistsError:
            if time.time() - LOCK.stat().st_mtime > 600:
                LOCK.rmdir()  # whoever held it is gone
            elif time.time() > until:
                sys.exit("the lock never came free")
            time.sleep(1)
    try:
        print("turn", turn, "load", os.getloadavg(), file=sys.stderr)
        t0 = time.time()
        for j, argv in jobs.items():
            if time.time() - t0 > 170:
                print("out of time before", j, file=sys.stderr)
                break
            r = run(argv, "60")
            r["start"] = run(argv, "0").get("start")
            got[j].append(r)
    finally:
        LOCK.rmdir()
for j, rs in got.items():
    ok = [r for r in rs if "ms" in r]
    mid = {k: round(statistics.median(r[k] for r in ok), 1) for k in ["ms", "p95", "cpu", "start", "mb"]} if ok else rs
    print(json.dumps([*j, mid, [r["ms"] for r in ok]]))
