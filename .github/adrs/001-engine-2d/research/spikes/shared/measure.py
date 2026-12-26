"""Drives a spike inside a real ph and measures it: python3 measure.py SECONDS RATE PROGRAM ARGS... [-- NAME=x,y ...]

Starts a ph daemon of its own (own socket and HOME in ./tmp) and the real `ph attach` in a pseudo-terminal, and plays Ghostty with cells of
16 by 33 pixels, as large as the owner's. It drags the mouse RATE times a second and looks for `@x,y@`, which each spike prints with the frame that
shows that mouse. So the time is from the bytes of the mouse entering ph to the frame leaving ph. What Ghostty adds is not in it.
"""
import base64, contextlib, ctypes, fcntl, os, pathlib, pty, re, shutil, statistics, struct, subprocess, sys, termios, threading, time

ROOT = pathlib.Path(__file__).resolve().parents[6]
TMP = ROOT / f"tmp/ph-{os.getpid()}"  # short, since a socket's path can have 104 characters
PH = pathlib.Path.home() / ".local/bin/ph"
CELL, WINDOW = (16, 33), (int(os.environ.get("COLS", 149)), int(os.environ.get("ROWS", 51)))
NAMED = {"PATH": "/usr/bin:/bin", "LANG": "en_US.UTF-8", "SHELL": "/bin/sh", "PH_DEFAULT_CMD": "/bin/sh", "TERM": "xterm-ghostty"}


def written(pid):
    """Bytes that a process wrote to the disk, and its processor time in seconds."""
    b = (ctypes.c_uint64 * 40)()
    ctypes.CDLL(None).proc_pid_rusage(pid, 2, ctypes.byref(b))
    info = (ctypes.c_uint32 * 2)()
    ctypes.CDLL(None).mach_timebase_info(info)
    return b[19], (b[2] + b[3]) * info[0] / info[1] / 1e9


class Terminal:
    def __init__(self, argv, env):
        self.text, self.at, self.bytes, self.all, self.took = b"", {}, 0, [], 0
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            time.sleep(0.3)
            os.execve(argv[0], argv, env)
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", WINDOW[1], WINDOW[0], WINDOW[0] * CELL[0], WINDOW[1] * CELL[1]))
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        probed = False
        while True:
            try:
                b = os.read(self.fd, 1 << 20)
            except OSError:
                return
            if not b:
                return
            now = time.perf_counter()
            self.bytes += len(b)
            self.text = self.text[-4000:] + b
            self.all.append((now, b))
            if not probed and b"\x1b[c" in self.text:
                probed = True
                os.write(self.fd, b"\x1bP>|ghostty 1.4.0\x1b\\\x1b[?0u\x1b[6;%d;%dt\x1b[?62c" % (CELL[1], CELL[0]))
            # A terminal reads the file of each picture, and a program that sends them waits for that.
            for m in re.finditer(rb"\x1b_G[^;\x1b]*t=f[^;\x1b]*;([^\x1b]+)\x1b\\", self.text):
                if m[1] != self.took:
                    self.took = m[1]
                    with contextlib.suppress(OSError), open(base64.b64decode(m[1]), "rb", 0) as f:
                        f.read(1)
            for m in re.finditer(rb"@([\d.]+),([\d.]+)@", self.text):
                self.at.setdefault((int(float(m[1])), int(float(m[2]))), now)


@contextlib.contextmanager
def ph_window():
    """A ph of our own with a window: the command, the window, the daemon."""
    (TMP / "home/stores").mkdir(parents=True)
    env = NAMED | {"HOME": str(TMP / "home"), "PH_SOCK": str(TMP / "s"), "PH_DIR": str(TMP / "home"), "PH_STORES": str(TMP / "home/stores")}
    ph = lambda *a: subprocess.run([PH, *map(str, a)], env=env, capture_output=True, text=True, timeout=30).stdout.strip()
    daemon = subprocess.Popen([PH, "daemon", TMP / "s", TMP / "layout.json", TMP / "log.jsonl"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    t = None
    try:
        until = time.time() + 10
        while not (TMP / "s").exists() and time.time() < until:
            time.sleep(0.1)
        ph("new")
        t = Terminal([str(PH), "attach"], env)
        time.sleep(1.5)
        yield ph, t, daemon
    finally:
        for p in [t and t.pid, daemon.pid]:
            if p:
                try:
                    os.kill(p, 15)
                    os.waitpid(p, 0)
                except OSError:
                    pass
        shutil.rmtree(TMP, ignore_errors=True)


def main(seconds, rate, argv):
    with ph_window() as (ph, t, daemon):
        pane = ph("new", "--", *argv)
        ph("focus", pane)
        time.sleep(1.5)
        pid = int(subprocess.run(["/usr/bin/pgrep", "-P", str(daemon.pid), "-f", argv[0]], capture_output=True, text=True).stdout.split()[0])
        send = lambda b, x, y, end="M": os.write(t.fd, f"\x1b[<{b};{x};{y}{end}".encode())
        # Where the first box of a spike is, in pixels of the window.
        x0, y0 = int(os.environ.get("X", 300)), int(os.environ.get("Y", 760))
        send(0, x0, y0)
        t.at.clear()
        t.bytes, start, sent, was = 0, time.perf_counter(), {}, written(pid)
        for i in range(int(seconds * rate)):
            time.sleep(max(0, start + i / rate - time.perf_counter()))
            x, y = x0 + 1 + i % 700, y0 + i // 700 + (i * 7) % 90
            sent[x, y] = time.perf_counter()
            send(32, x, y)
        took = time.perf_counter() - start
        time.sleep(0.5)
        now = written(pid)
        send(0, x, y, "m")
        got = t.at.items()
        if not got:
            return print("nothing came back:", ph("read", pane)[-300:])
        # The program counts from the corner of its pane. The corner is where most of what came back was sent.
        corner = max(((a, b) for a in range(64) for b in range(100)), key=lambda o: sum((x + o[0], y + o[1]) in sent for (x, y), _ in list(got)[:40]))
        waits = sorted(1e3 * (at - sent[k]) for (x, y), at in got if (k := (x + corner[0], y + corner[1])) in sent)
        q = lambda p: waits[int(p * (len(waits) - 1))]
        line = [l for l in ph("read", pane).splitlines() if " ms" in l][-1:]
        print(f"{' '.join(argv[-1:])[-10:]:10} {len(got) / took:5.1f} frames/s of {rate:.0f} asked; mouse to frame {q(0.5):.0f} ms, 95% under {q(0.95):.0f}; {t.bytes / took / 1e6:.2f} MB/s to the terminal; disk {(now[0] - was[0]) / took / 1e6:.0f} MB/s; processor {(now[1] - was[1]) / took * 100:.0f}%; load {os.getloadavg()[0]:.0f}")
        print("          ", *line)


if __name__ == "__main__":
    main(float(sys.argv[1]), float(sys.argv[2]), sys.argv[3:])
