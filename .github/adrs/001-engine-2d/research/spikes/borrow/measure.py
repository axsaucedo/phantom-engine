"""Times programs in turns under the shared lock: python3 measure.py OUTDIR scene NAME... | loop NAME... Prints the middle of 3 turns as JSON lines.

Each program prints {"ms", "p95", "cpu"} for a frame. The start is a run of one frame, timed from outside, and the memory is what
/usr/bin/time calls the peak footprint. WebKit draws in other processes, so it counts its memory itself."""
import json, os, pathlib, re, statistics, subprocess, sys, time

HERE, OUT = pathlib.Path(__file__).resolve().parent, pathlib.Path(sys.argv[1])
LOCK = pathlib.Path(__file__).resolve().parents[6] / "tmp/measure.lock"
LOOP = HERE.parent / "loop"
if sys.argv[2] == "scene":
    # A name may carry words for the program after a colon: skia:gpu. WHAT is 0 the cards, 1 with the effect, 2 the waves.
    can = {**{f"skia:mix:{w}": "0" for w in ["plain", "cut", "box", "both", "wait", "copies"]}, "tiny": "02", "cairo": "0", "quartz": "01", "web": "01", "webgpu": "01", "skia:cpu": "012", "skia:gpu": "012", "skia:gpu:plain": "012", "vello": "02", "vello:4": "02", "blend": "02", "blend:4": "02"}
    start = lambda n: ["sh", str(HERE / "webgpu.sh")] if n == "webgpu" else [str(OUT / n.split(":")[0])]
    jobs = {(n, k, what): [*start(n), k, what] for n in sys.argv[3:] or [n for n in can if ":mix:" not in n] for k in ["1", "0.5"] for what in can[n]}
else:
    jobs = {(n,): ["sh", str(LOOP / "run.sh"), n] for n in sys.argv[3:]}


def run(argv, frames, more=()):
    p = subprocess.run(["/usr/bin/time", "-l", *argv, frames, str(OUT / "measure.raw"), *more], capture_output=True, text=True, timeout=90)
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
            more = j[0].split(":")[1:]
            r = run(argv, "60", more)
            r["start"] = run(argv, "0", more).get("start")
            got[j].append(r)
    finally:
        LOCK.rmdir()
for j, rs in got.items():
    ok = [r for r in rs if "ms" in r]
    mid = {k: round(statistics.median(r[k] for r in ok), 1) for k in ["ms", "p95", "cpu", "start", "mb"]} if ok else rs
    print(json.dumps([*j, mid, [r["ms"] for r in ok]]))
