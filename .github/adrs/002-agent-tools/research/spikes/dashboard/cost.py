#!/usr/bin/env python3
"""What the dashboard costs beside a talk: cost.py E2D APP DATA SECONDS TURNS [FLAGS of e2d ...]. One Ghostty window of our own, behind the owner's, with a ph, a
home and a config of our own; the owner said yes to one. The tab has two halves: a still screen at the left, and at the right nothing (a still shell) or the dashboard.
Each case takes turns, so that they have the same load. DATA is copied, and changes are written into the copy. It stops what it started by process id."""
import ctypes, json, os, pathlib, re, shutil, statistics, subprocess, sys, threading, time
ROOT = pathlib.Path(__file__).resolve().parents[6]
sys.path[:0] = [str(ROOT / ".github/adrs/001-engine-2d/research/spikes/shared")]
import measure
E2D, APP, DATA, seconds, turns, FLAGS = sys.argv[1], sys.argv[2], sys.argv[3], float(sys.argv[4]), int(sys.argv[5]), sys.argv[6:]
T = measure.TMP; T.mkdir(parents=True); (T / "room").mkdir()
HOME = T / "home"; (HOME / "stores").mkdir(parents=True)
ENV = measure.NAMED | {"HOME": str(HOME), "PH_SOCK": str(T / "s"), "PH_DIR": str(HOME / ".ph"), "PH_STORES": str(HOME / "stores")}
ph = lambda *a: subprocess.run([measure.PH, *map(str, a)], env=ENV, capture_output=True, text=True, timeout=30).stdout.strip()

# The shader that ph ships, written into our own home.
ph("setup", "--shader")
glsl = sorted(HOME.rglob("*.glsl"), key=lambda f: "bars" in f.name)
mark = re.search(r"PH_SHADER=([0-9a-f]{8})", "".join(f.read_text() for f in HOME.rglob("*.conf")))[1]
CONF = T / "ghostty.conf"
def config(shader):
    CONF.write_text("\n".join(["font-size = 13", "background = 000000", "window-width = 211", "window-height = 61", "window-padding-x = 0", "window-padding-y = 0", "macos-titlebar-style = hidden", "window-save-state = never", "shell-integration = none",
        "confirm-close-surface = false", "auto-update = off", "quit-after-last-window-closed = true", "custom-shader-animation = false", f"command = direct:/usr/bin/python3 -B {T}/inside.py"] + ([f"custom-shader = {f}" for f in glsl] if shader else [])) + "\n")

# In the window: our ph, told once that it has the focus, since ph draws slowly for a window that has not. The real reports are kept from it.
(T / "inside.py").write_text(f'''
import fcntl, os, pty, select, signal, struct, sys, termios, time, tty
sys.stderr = open({str(T / "inside.log")!r}, "w", buffering=1)
env = {ENV | {"PH_SHADER": mark}!r}
pid, fd = pty.fork()
if pid == 0: os.execve({str(measure.PH)!r}, ["ph", "attach"], env)
def size(*_):
    s = fcntl.ioctl(0, termios.TIOCGWINSZ, bytes(8)); fcntl.ioctl(fd, termios.TIOCSWINSZ, s); open({str(T / "size")!r}, "w").write("rows, columns, width, height " + str(struct.unpack("HHHH", s)))
size(); signal.signal(signal.SIGWINCH, size); tty.setraw(0); said = time.time() + 1.5; end = time.time() + 900; n = 0
keys = os.open({str(T / "keys")!r}, os.O_RDWR | os.O_NONBLOCK)
while time.time() < end:
    if said and time.time() > said: os.write(fd, b"\\x1b[I"); said = 0
    for f in select.select([0, fd, keys], [], [], 0.2)[0]:
        try: b = os.read(f, 1 << 16)
        except OSError: sys.exit()
        if not b: sys.exit()
        if f == 0: b = b.replace(b"\\x1b[I", b"").replace(b"\\x1b[O", b"")
        os.write(1 if f == fd else fd, b)
''')

def front():
    out = subprocess.run("/usr/bin/lsappinfo info -only pid $(/usr/bin/lsappinfo front)", shell=True, capture_output=True, text=True, timeout=5).stdout
    return int((re.findall(r"(\d+)", out) or [0])[-1])
def gpu(pids):
    out = subprocess.run(["/usr/sbin/ioreg", "-r", "-c", "AGXDeviceUserClient", "-l", "-w0"], capture_output=True, text=True, timeout=10).stdout
    return [sum(int(n) for b in out.split("+-o ")[1:] if f'"pid {p},' in b for n in re.findall(r'"accumulatedGPUTime"=(\d+)', b)) / 1e9 for p in pids]
def cpu(pid):
    return measure.written(pid)[1]

os.mkfifo(T / "keys")
daemon = subprocess.Popen([measure.PH, "daemon", T / "s", T / "layout.json", T / "log.jsonl"], env=ENV, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
pid, ahead, looks, stop = None, 0, 0, False
def watch():
    global ahead, looks
    while not stop:
        try: looks += 1; ahead += front() == pid
        except Exception: pass
        time.sleep(0.5)
rows = {}
try:
    until = time.time() + 10
    while not (T / "s").exists() and time.time() < until: time.sleep(0.1)
    ph("new")
    config(False)
    was = front()
    subprocess.run(["/usr/bin/open", "-g", "-n", "-a", "/Applications/Ghostty.app", str(T / "room"), "--args", "--config-default-files=false", f"--config-file={CONF}"], check=True, env={"PATH": "/usr/bin:/bin", "HOME": os.path.expanduser("~")}, timeout=20)
    for _ in range(100):
        p = subprocess.run(["/usr/bin/pgrep", "-f", f"MacOS/ghostty.*{CONF}"], capture_output=True, text=True).stdout.split()
        if p: break
        time.sleep(0.1)
    pid = int(p[0])
    threading.Thread(target=watch, daemon=True).start()
    time.sleep(4)
    print("front app unchanged when it opened:", front() == was, "| size", (T / "size").read_text() if (T / "size").exists() else "?", flush=True)
    if not (T / "size").exists():
        raise SystemExit("nothing runs in the window: " + ((T / "inside.log").read_text() if (T / "inside.log").exists() else "the program never started"))
    server = int(subprocess.run(["/usr/bin/pgrep", "-x", "WindowServer"], capture_output=True, text=True).stdout.split()[0])
    config(True); os.kill(pid, 31); time.sleep(2)   # with the shader of ph, as the owner has it
    live = T / "live.json"
    (T / "left.py").write_text("import time\nfor i in range(40): print('  a line of the talk with the phantom,', i)\ntime.sleep(3000)\n")
    keys = os.open(T / "keys", os.O_RDWR | os.O_NONBLOCK)
    size = re.findall(r"\d+", (T / "size").read_text()); wide, high = int(size[2]), int(size[3])
    def change(n):
        a = json.loads(live.read_text()); s = [p for p in a if not p.get("lead") and p["state"] in ("working", "idle")][n % 5]
        s["state"] = "idle" if s["state"] == "working" else "working"; s["message"] = f"step {n}"; live.write_text(json.dumps(a))
    def drag(n):
        x, y = int(wide * 0.75 + 200 * ((n % 60) / 60 - 0.5)), int(high * 0.5 + 150 * ((n % 47) / 47 - 0.5))
        os.write(keys, (f"\x1b[<0;{x};{y}M" if n == 0 else f"\x1b[<32;{x};{y}M").encode())
    CASES = {"without the dashboard": None, "without, a hand that drags": (1 / 60, drag), "at rest": (0, None), "a change every 10 s": (10, change), "a change every second": (1, change), "a hand that drags": (1 / 60, drag)}
    # ONLY="rest,without" takes the cases with one of these words.
    CASES = {n: d for n, d in CASES.items() if any(w in n for w in os.environ.get("ONLY", "").split(","))}
    for turn in range(turns):
        for name, does in CASES.items():
            shutil.copy(DATA, live)
            left = ph("new", "--", "/usr/bin/python3", T / "left.py"); time.sleep(0.5)
            right = ph("new", "--right", left, "--", *(["/bin/cat"] if name.startswith("without") else [E2D, *FLAGS, APP, "--data", live])); ph("focus", left); time.sleep(4)
            found = subprocess.run(["/usr/bin/pgrep", "-P", str(daemon.pid), "-f", str(live)], capture_output=True, text=True).stdout.split()
            own = int(found[-1]) if found else None
            take = lambda: (gpu([pid, server]), cpu(pid), cpu(daemon.pid), cpu(own) if own else 0.0, time.time())
            (a, c, s, o, t), n = take(), 0
            while time.time() - t < seconds:
                if does and does[1] and time.time() - t >= n * does[0]: does[1](n); n += 1
                time.sleep(0.004 if does and does[0] and does[0] < 0.1 else 0.05)
            (b, d, e, q, u) = take()
            if "hand" in name: os.write(keys, b"\x1b[<0;10;10m")
            rows.setdefault(name, []).append([100 * (q - o) / (u - t), 100 * (e - s) / (u - t), 100 * (d - c) / (u - t), 100 * (d - c + e - s + q - o) / (u - t), 100 * (b[0] - a[0]) / (u - t), 100 * (b[1] - a[1]) / (u - t), os.getloadavg()[0]])
            print(f"turn {turn + 1}, {name}: " + " ".join(f"{v:.1f}" for v in rows[name][-1]), "" if own or name.startswith("without") else "THE DASHBOARD DID NOT RUN", flush=True)
            for p in (right, left): ph("close", p)
            time.sleep(0.4)
finally:
    stop = True
    for p in (pid, daemon.pid):
        try:
            if p: os.kill(p, 15)
        except ProcessLookupError: pass
    daemon.wait(10)
    for _ in range(50):
        try: pid and os.kill(pid, 0)
        except ProcessLookupError: break
        time.sleep(0.1)
    else: print("the window is still there, pid", pid)
    shutil.rmtree(T, ignore_errors=True)
print(f"our window was in front in {ahead} of {looks} looks, two a second")
head = ["e2d", "ph", "Ghostty", "the three", "its card", "screen card", "load"]
print(f"{'percent of one core, the middle of ' + str(turns):42}" + "".join(f"{h:>12}" for h in head))
for name, v in rows.items():
    print(f"{name:42}" + "".join(f"{statistics.median(c):12.1f}" for c in zip(*v)))
    print(f"{'   the least and the most':42}" + "".join(f"{min(c):6.1f}{max(c):6.1f}" for c in zip(*v)))
