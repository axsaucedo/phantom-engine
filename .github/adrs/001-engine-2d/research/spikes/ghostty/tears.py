#!/usr/bin/env python3
"""Looks for torn pictures in a real Ghostty: tears.py OUT_DIR SHOTS PLAY_OR_SKIA ARGS... One window of our own, behind the owner's, with a ph, a home and a
config of our own, closed by its process id. It zooms the pane, takes SHOTS pictures of that window alone and leaves them in OUT_DIR as PNG.
With stamp.js beside check/tears.py each picture has one colour left of its middle, so two colours there are two pictures."""
import os, pathlib, re, shutil, subprocess, sys, threading, time
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "shared")]
import measure
OUT, shots, argv = pathlib.Path(sys.argv[1]), int(sys.argv[2]), sys.argv[3:]
FONT = os.environ.get("FONT", "13")
# Milliseconds that each picture is held up on its way to Ghostty, as if Ghostty were that much slower.
LATE, STILL = int(os.environ.get("LATE", 0)), "STILL" in os.environ
OUT.mkdir(parents=True, exist_ok=True)
T = measure.TMP; (T / "room").mkdir(parents=True); HOME = T / "home"; (HOME / "stores").mkdir(parents=True)
ENV = measure.NAMED | {"HOME": str(HOME), "PH_SOCK": str(T / "s"), "PH_DIR": str(HOME / ".ph"), "PH_STORES": str(HOME / "stores")}
ph = lambda *a: subprocess.run([measure.PH, *map(str, a)], env=ENV, capture_output=True, text=True, timeout=30).stdout.strip()
CONF = T / "ghostty.conf"
CONF.write_text("\n".join([f"font-size = {FONT}", "background = 000000", "window-width = 400", "window-height = 200", "window-padding-x = 0", "window-padding-y = 0", "macos-titlebar-style = hidden", "window-save-state = never",
    "shell-integration = none", "confirm-close-surface = false", "auto-update = off", "quit-after-last-window-closed = true", f"command = direct:/usr/bin/python3 -B {T}/inside.py"]) + "\n")
(T / "winid.swift").write_text('''import CoreGraphics
import Foundation
let pid = Int(CommandLine.arguments[1])!
for w in CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as! [[String: Any]] where (w[kCGWindowOwnerPID as String] as? Int) == pid && (w[kCGWindowLayer as String] as? Int) == 0 {
    let b = w[kCGWindowBounds as String] as! [String: Any]
    if (b["Height"] as! Double) > 100 { print(w[kCGWindowNumber as String]!, w[kCGWindowIsOnscreen as String] ?? 0, b["X"]!, b["Y"]!, b["Width"]!, b["Height"]!) }
}''')
# In the window: our ph, told once that it has the focus. The real reports are kept from it.
(T / "inside.py").write_text(f'''
import fcntl, os, pty, select, signal, struct, sys, termios, time, tty
env = {ENV!r}
pid, fd = pty.fork()
if pid == 0: os.execve({str(measure.PH)!r}, ["ph", "attach"], env)
def size(*_):
    s = fcntl.ioctl(0, termios.TIOCGWINSZ, bytes(8)); fcntl.ioctl(fd, termios.TIOCSWINSZ, s); open({str(T / "size")!r}, "w").write(str(struct.unpack("HHHH", s)))
size(); signal.signal(signal.SIGWINCH, size); tty.setraw(0); n = 0; said = time.time() + 1.5; end = time.time() + 280
while time.time() < end:
    if said and time.time() > said: os.write(fd, b"\\x1b[I"); said = 0
    for f in select.select([0, fd], [], [], 0.2)[0]:
        try: b = os.read(f, 1 << 16)
        except OSError: sys.exit()
        if not b: sys.exit()
        if f == 0: b = b.replace(b"\\x1b[I", b"").replace(b"\\x1b[O", b"")
        os.write(fd if f == 0 else 1, b)
        if f != 0:
            c = b.count(b"_Gi="); n += c; time.sleep(c * {LATE} / 1000)
            if c: open({str(T / "count")!r}, "w").write(str(n))
''')

def front():
    out = subprocess.run("/usr/bin/lsappinfo info -only pid $(/usr/bin/lsappinfo front)", shell=True, capture_output=True, text=True, timeout=5).stdout
    return int((re.findall(r"(\d+)", out) or [0])[-1])

subprocess.run(["/usr/bin/swiftc", "-O", str(T / "winid.swift"), "-o", str(T / "winid")], check=True, timeout=200)
daemon = subprocess.Popen([measure.PH, "daemon", T / "s", T / "layout.json", T / "log.jsonl"], env=ENV, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
pid, ahead, looks, stop = None, 0, 0, False
def watch():
    global ahead, looks
    while not stop:
        try: looks += 1; ahead += front() == pid
        except Exception: pass
        time.sleep(0.5)
try:
    until = time.time() + 10
    while not (T / "s").exists() and time.time() < until: time.sleep(0.1)
    ph("new")
    subprocess.run(["/usr/bin/open", "-g", "-n", "-a", "/Applications/Ghostty.app", str(T / "room"), "--args", "--config-default-files=false", f"--config-file={CONF}"], check=True, env={"PATH": "/usr/bin:/bin", "HOME": os.path.expanduser("~")}, timeout=20)
    for _ in range(100):
        p = subprocess.run(["/usr/bin/pgrep", "-f", f"MacOS/ghostty.*{CONF}"], capture_output=True, text=True).stdout.split()
        if p: break
        time.sleep(0.1)
    pid = int(p[0])
    threading.Thread(target=watch, daemon=True).start()
    time.sleep(4)
    win = subprocess.run([T / "winid", str(pid)], capture_output=True, text=True, timeout=10).stdout.split("\n")[0]
    print("rows, columns, width, height", (T / "size").read_text() if (T / "size").exists() else "?", "| window (id, shown, x, y, w, h)", win, flush=True)
    pane = ph("new", "--", *argv); ph("new", "--right", pane, "--", "/bin/cat"); ph("focus", pane); time.sleep(2)
    for n in range(shots):
        # STILL=1 zooms once and waits, so that what is seen comes from a terminal that is behind and not from the change of size.
        if n % (1000 if STILL else 20) == 0: ph("zoom", pane); time.sleep(15 if STILL else 1.5)
        time.sleep(LATE / 1000)   # until there is another picture
        r = subprocess.run(["/usr/sbin/screencapture", "-x", "-o", "-l", win.split()[0], str(OUT / f"{n:03}.png")], capture_output=True, text=True, timeout=20)
        if r.returncode: print("screencapture:", r.returncode, r.stderr.strip())
        if n % 20 == 10 and not STILL: ph("zoom", pane, "--off"); time.sleep(1.5)
        if n == 5:
            a, s = measure.written(pid)[1], time.time(); n = int((T / "count").read_text()); time.sleep(3); took = time.time() - s
            print(f"{(int((T / 'count').read_text()) - n) / took:.0f} pictures a second, Ghostty takes {100 * (measure.written(pid)[1] - a) / took:.0f}% of a core, load {os.getloadavg()[0]:.0f}", flush=True)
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
if any("stamp" in a for a in argv):
    from PIL import Image
    import numpy as np
    bad = 0
    for f in sorted(OUT.glob("*.png")):
        a = np.asarray(Image.open(f).convert("RGB")).astype(int)
        # The stamp's right side is green, which finds the picture's middle. Left of it is one colour.
        green = (a[:, :, 1] > 90) & (a[:, :, 0] < 30) & (a[:, :, 2] < 30)
        cols = np.nonzero(green.sum(axis=0) > a.shape[0] // 4)[0]
        if len(cols) == 0: print(f.name, "has no picture"); bad += 1; continue
        # Only as far as both sides have the same picture, without its first and last rows.
        rows = np.nonzero(green[:, cols[0] + 8])[0]
        top = rows[0] + 8
        cuts = np.nonzero(np.abs(np.diff(a[top : rows[-1] - 8, cols[0] - 16], axis=0)).max(axis=1) > 3)[0]
        torn = len(cuts) > 0
        bad += torn
        if torn: print(f.name, "colours change in rows", (cuts[:6] + top).tolist())
    print(f"{bad} of {len(list(OUT.glob('*.png')))} shots show more than one picture")
