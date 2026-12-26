#!/usr/bin/env python3
"""What a picture costs Ghostty: one window of our own, behind the owner's, with a ph, a home and a config of our own. The owner said yes to one.
window.py TURNS SECONDS BIN_DIR... [-- CASE...]. Several folders of e2d take turns in each case, so that they have the same load. A case is a word of its name. It says at the end for how long the window was in front, if it ever was, and stops what it started by process id."""
import ctypes, json, os, pathlib, re, shutil, statistics, subprocess, sys, threading, time
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "shared")]
import measure
turns, seconds, more = int(sys.argv[1]), float(sys.argv[2]), sys.argv[3:]
cut = more.index("--") if "--" in more else len(more)
BINS, WORDS = [pathlib.Path(b) for b in more[:cut]], more[cut + 1:]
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
    CONF.write_text("\n".join(["font-size = 13", "background = 000000", "window-width = 149", "window-height = 51", "window-padding-x = 0", "window-padding-y = 0", "macos-titlebar-style = hidden", "window-save-state = never", "shell-integration = none",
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
while time.time() < end:
    if said and time.time() > said: os.write(fd, b"\\x1b[I"); said = 0
    for f in select.select([0, fd], [], [], 0.2)[0]:
        try: b = os.read(f, 1 << 16)
        except OSError: sys.exit()
        if not b: sys.exit()
        if f == 0: b = b.replace(b"\\x1b[I", b"").replace(b"\\x1b[O", b"")
        os.write(fd if f == 0 else 1, b)
''')

def front():
    out = subprocess.run("/usr/bin/lsappinfo info -only pid $(/usr/bin/lsappinfo front)", shell=True, capture_output=True, text=True, timeout=5).stdout
    return int((re.findall(r"(\d+)", out) or [0])[-1])
def gpu(pids):
    out = subprocess.run(["/usr/sbin/ioreg", "-r", "-c", "AGXDeviceUserClient", "-l", "-w0"], capture_output=True, text=True, timeout=10).stdout
    return [sum(int(n) for b in out.split("+-o ")[1:] if f'"pid {p},' in b for n in re.findall(r'"accumulatedGPUTime"=(\d+)', b)) / 1e9 for p in pids]
def cpu(pid):
    return measure.written(pid)[1]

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
    # e2d and the projects, with their own made-up data.
    apps = HERE.parents[5] / "apps"
    agents = apps / "home/agents"
    quiet = T / "quiet.json"; quiet.write_text(json.dumps(json.loads((agents / "1.json").read_text())))
    # A small sign that turns, at the left in the upper half, on a panel that stands still.
    sign = T / "sign.js"; sign.write_text((HERE.parent / "play/show/neon.js").read_text() + "\nstage.add(rect({ x: 200, y: 200, width: 30, height: 30, fill: '#a870ff', animate: { rotation: { from: 0, to: 360, duration: 2000, repeat: true } } }));\n")
    CASES = lambda e2d: {
        "a still picture": [e2d, HERE.parent / "play/show/neon.js"],
        "a small sign on it": [e2d, sign],
        "the map of home": [e2d, apps / "home/home.js", "--data", agents / "12.json"],
        "disk, at rest": [e2d, apps / "disk/disk.js", apps / "disk/made.json"],
        "home, the orb": [e2d, apps / "home/home.js", "--data", quiet],
        "home, the orb at half size": [e2d, "--half", apps / "home/home.js", "--data", quiet],
        "storm": [e2d, HERE.parent / "play/built/script/storm.js"],
    }
    for shader in (False,) if WORDS else (False, True):
        config(shader); os.kill(pid, 31); time.sleep(2)   # SIGUSR2: it reads its config again
        for _ in range(turns):
            for name, BIN in [(n, b) for n in CASES(None) if not WORDS or any(w in n for w in WORDS) for b in BINS]:
                argv = CASES(BIN / "e2d")[name]
                pane = ph("new", "--", *argv); ph("focus", pane); time.sleep(2.5)
                if "map" in name: ph("send", pane, "--key", "Space"); time.sleep(1.5)
                own = int(subprocess.run(["/usr/bin/pgrep", "-P", str(daemon.pid), "-f", str(BIN / "e2d")], capture_output=True, text=True).stdout.split()[-1])
                if len(BINS) > 1: name += ", " + BIN.name
                a, c, s, o, t = gpu([pid, server]), cpu(pid), cpu(daemon.pid), cpu(own), time.time()
                time.sleep(seconds)
                b, d, e, q, u = gpu([pid, server]), cpu(pid), cpu(daemon.pid), cpu(own), time.time()
                line = (ph("read", pane).strip().splitlines() or [""])[-1][-70:]
                rows.setdefault((shader, name), []).append([100 * (d - c) / (u - t), 100 * (b[0] - a[0]) / (u - t), 100 * (b[1] - a[1]) / (u - t), 100 * (e - s) / (u - t), 100 * (q - o) / (u - t), 100 * (d - c + e - s + q - o) / (u - t), os.getloadavg()[0]])
                ph("close", pane); time.sleep(0.3)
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
print(f"{'':34}{'Ghostty cpu %':>15}{'its card %':>12}{'WindowServer card %':>21}{'ph daemon %':>13}{'e2d %':>9}{'the three %':>13}{'load':>7}")
for (shader, name), v in rows.items():
    m = [statistics.median(c) for c in zip(*v)]
    print(f"{('ph shader, ' if shader else 'no shader, ') + name:45}{m[0]:6.1f}{m[1]:11.1f}{m[2]:14.1f}{m[3]:16.1f}{m[4]:9.1f}{m[5]:13.1f}{m[6]:7.0f}")
