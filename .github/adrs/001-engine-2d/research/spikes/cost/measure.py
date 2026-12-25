"""What a live canvas costs our program, ph's daemon and ph's client: python3 measure.py TURNS SECONDS MODES PROGRAM:WAY[:TILE] ...

Modes are of rest, lights, drag (lights go on), dragonly. All programs run in turns in one ph of our own (shared/measure.py), each in a pane as
large as a tab, each time from a fresh start. A row is the median of the turns. "KB if" is worked out from the bytes that left ph: what it would
be if ph wrote the cells of a picture as a repeat, and if it wrote no cells at all because a picture that is sent again kept its number.
"""
import ctypes, os, pathlib, re, statistics, subprocess, sys, time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "shared"))
from measure import WINDOW, ph_window, written

CELL = "\U0010eeee".encode()
NAMES = ["ours %", "card %", "MB", "daemon %", "client %", "frames/s", "pictures/s", "KB/s", "KB/frame", "KB if repeat", "KB if kept", "ms median", "ms 95%", "disk MB/s", "load"]


def card(pid):
    """Seconds that the graphics card worked for a process, as the system counts them for everybody to read."""
    out = subprocess.run(["/usr/sbin/ioreg", "-r", "-c", "AGXDeviceUserClient", "-l", "-w0"], capture_output=True, text=True, timeout=10).stdout
    return time.perf_counter(), sum(int(n) for b in out.split("+-o ")[1:] if f'"pid {pid},' in b for n in re.findall(r'"accumulatedGPUTime"=(\d+)', b)) / 1e9


def memory(pid):
    """What a process has to itself in MB, as Activity Monitor shows it."""
    b = (ctypes.c_uint64 * 40)()
    ctypes.CDLL(None).proc_pid_rusage(pid, 2, ctypes.byref(b))
    return b[9] / 1e6


def corner_of(got, sent):
    """The program counts from the corner of its pane. The corner is where most of what came back was sent."""
    return max(((a, b) for a in range(64) for b in range(100)), key=lambda o: sum((x + o[0], y + o[1]) in sent for (x, y), _ in got[:40]))


def one(ph, t, daemon, mode, seconds, program):
    argv = program.split(":")
    pane = ph("new", "--", *argv)
    ph("focus", pane)
    time.sleep(1.5)
    pid = int(subprocess.run(["/usr/bin/pgrep", "-P", str(daemon.pid), "-f", argv[0]], capture_output=True, text=True).stdout.split()[-1])
    drags = mode.startswith("drag")
    if mode in ("rest", "dragonly"):
        os.write(t.fd, b"r")
    x0, y0 = 300, 760
    if drags:
        os.write(t.fd, f"\x1b[<0;{x0};{y0}M".encode())
    time.sleep(1)
    pids = [pid, daemon.pid, t.pid]
    lit = card(pid)
    t.at.clear()
    t.all.clear()
    was, start, sent = [written(p) for p in pids], time.perf_counter(), {}
    if drags:
        for i in range(int(seconds * 60)):
            time.sleep(max(0, start + i / 60 - time.perf_counter()))
            x, y = x0 + 1 + i % 700, y0 + i // 700 + (i * 7) % 90
            sent[x, y] = time.perf_counter()
            os.write(t.fd, f"\x1b[<32;{x};{y}M".encode())
    else:
        time.sleep(seconds)
    took, now = time.perf_counter() - start, [written(p) for p in pids]
    dark = card(pid)
    data = b"".join(b for at, b in list(t.all) if at <= start + took)
    time.sleep(0.3)
    got = [(k, at) for k, at in list(t.at.items())]
    waits = []
    if drags:
        c = corner_of(got, sent)
        waits = sorted(1e3 * (at - sent[k]) for (x, y), at in got if (k := (x + c[0], y + c[1])) in sent)
        os.write(t.fd, f"\x1b[<0;{x};{y}m".encode())
    held = memory(pid)
    os.write(t.fd, b"q")
    time.sleep(0.7)
    frames = data.count(b"\x1b[?2026h")
    per = lambda n: n / 1e3 / max(frames, 1)
    repeat = re.sub(b"(?:%s){4,}" % CELL, lambda m: CELL + b"\x1b[%db" % (len(m[0]) // 4 - 1), data)
    # Only the commands that send pictures would go, and the row with the line of text.
    kept = b"".join(re.findall(rb"\x1b_G[^\x1b]*a=T[^\x1b]*\x1b\\", data)) + b"".join(re.findall(rb"\x1b\[%d;1H.*?\x1b\[0m\x1b\[" % (WINDOW[1] - 1), data))
    q = lambda p: waits[int(p * (len(waits) - 1))] if waits else float("nan")
    cpu = [(b[1] - a[1]) / took * 100 for a, b in zip(was, now)]
    return cpu[:1] + [(dark[1] - lit[1]) / (dark[0] - lit[0]) * 100, held] + cpu[1:] + [frames / took, data.count(b"a=T") / took, len(data) / 1e3 / took, per(len(data)), per(len(repeat)), per(len(kept)), q(0.5), q(0.95), (now[0][0] - was[0][0]) / took / 1e6, os.getloadavg()[0]]


def main(turns, seconds, modes, programs):
    rows = {}
    with ph_window() as (ph, t, daemon):
        for _ in range(turns):
            for mode in modes:
                for p in programs:
                    rows.setdefault((mode, p), []).append(one(ph, t, daemon, mode, seconds, p))
    print(f"{'':32}" + "".join(f"{n:>14}" for n in NAMES))
    for (mode, p), v in rows.items():
        print(f"{mode:9}{pathlib.Path(p).name:23}" + "".join(f"{statistics.median(c):14.1f}" for c in zip(*v)))
        print(f"{'':32}" + "".join(f"{f'{min(c):.1f}-{max(c):.1f}':>14}" for c in zip(*v)))


if __name__ == "__main__":
    main(int(sys.argv[1]), float(sys.argv[2]), sys.argv[3].split(","), sys.argv[4:])
