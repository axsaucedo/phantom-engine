"""What the checks share: e2d in its test mode, a terminal of our own for the pane, and the count of what failed."""
import base64, contextlib, json, os, pathlib, pty, re, select, signal, struct, subprocess, sys, tempfile, termios, threading, time, fcntl

ROOT = pathlib.Path(__file__).resolve().parents[1]
E2D = os.environ.get("E2D", str(ROOT / "tmp/target/release/e2d"))
TMP = ROOT / "tmp/check"
TMP.mkdir(parents=True, exist_ok=True)
failed = 0

def ok(what, good, more=""):
    global failed
    failed += not good
    print(("ok    " if good else "FAIL  ") + what + ("" if good else f"  {str(more)[:500]}"), flush=True)
    return good

def end():
    print(f"{failed} failed")
    sys.exit(failed > 0)

def folder():
    return pathlib.Path(tempfile.mkdtemp(dir=TMP))

def raw(code, name="app.js", at=None):
    f = (at or folder()) / name
    f.write_text(code)
    return str(f)

# The checks count in a stage of this size, so that their places are the same in every pane. On the same line, so that a mistake keeps its place.
STAGE = "stage.width = 1600; stage.height = 1000; "
def script(code, name="app.js", at=None):
    return raw((STAGE if name.endswith(".js") else "") + code, name, at)

class Test:
    """e2d test, worked line by line. An unknown command is answered at once, so it marks the end of what came before."""
    def __init__(self, *args, limit=240, flags=(), cwd=None):
        self.p = subprocess.Popen([E2D, *flags, "test", *args], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, cwd=cwd or TMP)
        self.watch = threading.Timer(limit, self.p.kill)
        self.watch.start()
        self.all = []

    def ask(self, *commands):
        out = []
        try:
            for c in commands + ("mark",):
                self.p.stdin.write(c + "\n")
            self.p.stdin.flush()
        except BrokenPipeError:
            pass
        for line in self.p.stdout:
            if line.startswith('wrong: "mark"'):
                break
            out.append(line.rstrip("\n"))
        self.all += out
        return out

    def events(self, *commands):
        return [json.loads(l[7:]) for l in self.ask(*commands) if l.startswith("event: ")]

    def wrong(self):
        return [l for l in self.all if l.startswith("wrong")]

    def shot(self, name=None):
        import numpy as np
        from PIL import Image
        f = name or str(TMP / f"shot-{os.getpid()}.png")
        self.ask("shot " + f)
        return np.asarray(Image.open(f).convert("RGB")).astype(np.int32)

    def end(self):
        """Closes its input. Gives the code that it ends with."""
        try:
            self.p.stdin.close()
        except BrokenPipeError:
            pass
        try:
            self.p.wait(20)
        except subprocess.TimeoutExpired:
            self.p.kill()
        self.watch.cancel()
        return self.p.returncode

def test(code, *commands, args=(), **more):
    """A script worked through at once: all lines that it said, and its code at the end."""
    # Without the mark, which is a mistake itself.
    t = Test(script(code), *args, **more)
    try:
        t.p.stdin.write("".join(c + "\n" for c in commands))
        t.p.stdin.close()
    except BrokenPipeError:
        pass
    out = [l.rstrip("\n") for l in t.p.stdout]
    return out, t.end()

class Pane:
    """A terminal of our own that answers the size of a cell, as ph does. Nothing is shown anywhere."""
    def __init__(self, *args, cols=80, rows=25, cell=(14, 30), flags=(), blind=False, program=None):
        self.blind = blind
        self.cell, self.got, self.times, self.seen = cell, b"", [], 0
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            os.chdir(TMP)
            os.execv(program or E2D, [program or E2D, *flags, *args])
        self.size(cols, rows)
        self.before = termios.tcgetattr(self.fd)
        self.code = None

    def size(self, cols, rows):
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, cols * self.cell[0], rows * self.cell[1]))

    def go(self, seconds, until=None):
        """Reads for so long, or until something is there. Notes when each picture came."""
        end = time.time() + seconds
        while time.time() < end and not (until and until in self.got):
            if select.select([self.fd], [], [], 0.02)[0]:
                try:
                    b = os.read(self.fd, 1 << 20)
                except OSError:
                    return False
                if not b:
                    return False
                self.got += b
                self.times += [time.time()] * b.count(b"\x1b_Ga=T")
                self.read()
                if b"\x1b[16t" in b:
                    self.type(f"\x1b[6;{self.cell[1]};{self.cell[0]}t")
        return True

    def read(self):
        """A terminal reads the file of each picture, and e2d waits for that."""
        if self.blind: return
        start = self.seen
        for m in re.finditer(rb"\x1b_G[^;\x1b]*t=f[^;\x1b]*;([^\x1b]+)\x1b\\", self.got[start:]):
            self.seen = start + m.end()
            with contextlib.suppress(OSError), open(base64.b64decode(m[1]), "rb", 0) as f:
                f.read(1)

    def type(self, s):
        os.write(self.fd, s.encode())

    def mouse(self, what, x, y):
        """In pixels. what: down, up, move, drag."""
        b, last = {"down": (0, "M"), "up": (0, "m"), "move": (35, "M"), "drag": (32, "M")}[what]
        self.type(f"\x1b[<{b};{x};{y}{last}")

    def picture(self):
        """The last picture of the whole pane that was sent: its size and its file. Number 2 is the small one with what spins."""
        head, data = self.got.rsplit(b"\x1b_Ga=T,U=1,q=2,i=1,", 1)[1].split(b"\x1b\\", 1)[0].split(b";", 1)
        v = dict(p.split("=") for p in head.decode().strip(",").split(","))
        return int(v["s"]), int(v["v"]), base64.b64decode(data).decode()

    def gone(self, seconds=8):
        end = time.time() + seconds
        while time.time() < end:
            self.go(0.05)
            p, code = os.waitpid(self.pid, os.WNOHANG)
            if p:
                self.code = code
                return True
        return False

    def kill(self):
        if self.code is None:
            try:
                os.kill(self.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        # Closed before the wait: a program is not gone on macOS while its last words to the terminal are unread, and nobody reads them any more.
        try:
            os.close(self.fd)
        except OSError:
            pass
        if self.code is None: os.waitpid(self.pid, 0)

def busy():
    """How many percent of the graphics card are in use, by whoever it is."""
    m = re.search(r'"Device Utilization %"=(\d+)', subprocess.run(["ioreg", "-r", "-d", "1", "-c", "IOAccelerator"], capture_output=True, text=True).stdout)
    return int(m[1]) if m else 0

def calm(seconds=90):
    """Waits until others leave room on the graphics card and the processor, before pictures a second are counted. Gives back what to say if they do not: then nobody can tell, and the check stays red."""
    end, full = time.time() + seconds, lambda: os.getloadavg()[0] / os.cpu_count() > 1.5
    while time.time() < end:
        if not full() and max(busy() for _ in range(3) if not time.sleep(0.3)) < 60: return ""
        time.sleep(2)
    if full(): return "cannot tell, the processor is full: "
    return f"cannot tell, others use {busy()} % of the graphics card: "

def there(pid):
    """Whether a process is there and is not a dead one that nobody took away."""
    s = subprocess.run(["ps", "-o", "stat=", "-p", str(pid)], capture_output=True, text=True).stdout.strip()
    return bool(s) and not s.startswith("Z")
