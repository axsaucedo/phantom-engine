"""Runs inside a terminal and sends pictures as md-editor and e2d do. Writes what came of it to OUT/NAME.json, with photos of the screen. probe.py OUT NAME
The colours are counted in the photo, so the answer is what was shown and not what the terminal says of it."""
import base64, ctypes, json, mmap, os, re, select, statistics, subprocess, sys, termios, time, traceback, tty
from multiprocessing import resource_tracker, shared_memory

out, name = sys.argv[1:3]
said = {"terminal": name, "TERM": os.environ.get("TERM"), "TERM_PROGRAM": os.environ.get("TERM_PROGRAM")}
t = os.open("/dev/tty", os.O_RDWR)
before = termios.tcgetattr(t)
tty.setraw(t)
MARKS = [0x305, 0x30d, 0x30e, 0x310, 0x312, 0x33d, 0x33e, 0x33f, 0x346, 0x34a, 0x34b, 0x34c, 0x350, 0x351, 0x352, 0x357, 0x35b, 0x363, 0x364, 0x365, 0x366, 0x367, 0x368, 0x369, 0x36a, 0x36b, 0x36c, 0x36d, 0x36e, 0x36f]
PLACE = "\U0010eeee"

def send(s):
    b = s.encode()
    while b: b = b[os.write(t, b):]

def hear(end, wait=3.0):
    got, until = b"", time.time() + wait
    while time.time() < until and not re.search(end, got):
        if select.select([t], [], [], 0.02)[0]: got += os.read(t, 65536)
    return got

def ask(s, end, wait=1.0):
    send(s)
    return hear(end, wait).decode("latin1").replace("\x1b", "ESC")

def picture(w, h, ink=((255, 0, 0, 255), (0, 255, 0, 255), (0, 0, 255, 255), (255, 255, 0, 255))):
    """4 quarters, each of one colour."""
    row = lambda a, b: bytes(a) * (w // 2) + bytes(b) * (w - w // 2)
    return row(*ink[:2]) * (h // 2) + row(*ink[2:]) * (h - h // 2)

def command(how, data, id, w, h, c, r, more=""):
    return f"\x1b_Ga=T,U=1,i={id},f=32,t={how},s={w},v={h},c={c},r={r}{more};{base64.b64encode(data).decode()}\x1b\\"

def places(id, x, y, c, r, each):
    s = f"\x1b[38;2;{id >> 16 & 255};{id >> 8 & 255};{id & 255}m"
    for row in range(r):
        s += f"\x1b[{y + row + 1};{x + 1}H"
        # e2d names each column, md-editor only the first and has the rest repeated (REP).
        s += "".join(f"{PLACE}{chr(MARKS[row])}{chr(MARKS[k])}" for k in range(c)) if each else f"{PLACE}{chr(MARKS[row])}{chr(MARKS[0])}{PLACE}\x1b[{c - 2}b"
    return s + "\x1b[0m"

def photo(what):
    time.sleep(0.7)
    f = f"{out}/{name}-{what}.png"
    subprocess.run(["import", "-window", "root", f], check=True)
    raw = subprocess.run(["convert", f, "-depth", "8", "rgb:-"], capture_output=True, check=True).stdout
    n = {}
    for i in range(0, len(raw), 3): n[raw[i:i + 3]] = n.get(raw[i:i + 3], 0) + 1
    return n

def shown(n, cells):
    """What part of each quarter is there, of 1."""
    return {k: round(n.get(bytes(v), 0) / (cells * cell[0] * cell[1] / 4), 2) for k, v in {"red": (255, 0, 0), "green": (0, 255, 0), "blue": (0, 0, 255), "yellow": (255, 255, 0)}.items()}

def sent_off(f): os.utime(f, (0, time.time()))
def was_read(f): return os.stat(f).st_atime > 0

def e2d_file(f, data):
    """As Pane::map does: a file of 64 MB that is written through a map, of which the command names the length."""
    with open(f, "w+b") as o:
        o.truncate(64 << 20)
        m = mmap.mmap(o.fileno(), 64 << 20)
        m[:len(data)] = data
        m.close()
    sent_off(f)

def step(key, f):
    send("\x1b_Ga=d,d=A,q=2\x1b\\\x1b[0m\x1b[2J")
    try: said[key] = f()
    except Exception: said[key] = {"wrong": traceback.format_exc()[-400:]}

try:
    send("\x1b[2J\x1b[?25l")
    said["version"] = ask("\x1b[>q", rb"\x1b\\")
    a = ask("\x1b[16t", rb"t")
    m = re.search(r"\[6;(\d+);(\d+)t", a)
    cell = (int(m[2]), int(m[1])) if m else (10, 20)
    said["cell"] = cell if m else f"no answer: {a!r}"
    # 1 and 2 mean that it knows the mode, 0 that it does not.
    said["modes"] = {k: ask(f"\x1b[?{k}$p", rb"y") for k in (1003, 1006, 1016, 2004, 2026)}
    said["question of md-editor"] = ask("\x1b_Ga=q,U=1,i=1,s=1,v=1,f=24;AAAA\x1b\\\x1b[c", rb"\x1b\[\?[\d;]*c")
    C, R = 20, 8
    w, h = C * cell[0], R * cell[1]

    def ways(folder):
        def go():
            f = f"{folder}/md.rgba"; open(f, "wb").write(picture(w, h))
            a1 = ask(command("f", f.encode(), 11, w, h, C, R), rb"\x1b\\")
            send(places(11, 2, 1, C, R, False))
            g = f"{folder}/e2d.rgba"; e2d_file(g, picture(w, h)); early = was_read(g)
            a2 = ask(command("f", g.encode(), 0x10203, w, h, C, R, f",S={w * h * 4}"), rb"\x1b\\")
            send("\x1b[?2026h" + places(0x10203, 30, 1, C, R, True) + "\x1b[?2026l")
            time.sleep(0.2)
            r = {"md-editor": a1, "e2d": a2, "read, before and after": [early, was_read(g)]}
            return {**r, "shown": shown(photo("files" + folder.replace("/", "-")), 2 * C * R)}
        return go
    for d in sys.argv[3:]:
        os.makedirs(d, exist_ok=True)
        step(f"by file in {d}", ways(d))

    def alpha():
        # Half of white on a black ground is about 188 or 128, by how it is blended. What counts is that it is neither 0 nor 255.
        f = f"{sys.argv[3]}/alpha.rgba"; open(f, "wb").write(picture(w, h, ((255, 255, 255, 128),) * 4))
        send("\x1b]11;#000000\x1b\\")
        a = ask(command("f", f.encode(), 12, w, h, C, R), rb"\x1b\\"); send(places(12, 2, 1, C, R, True))
        n = photo("alpha"); most = sorted(((v, tuple(k)) for k, v in n.items()), reverse=True)[:3]
        return {"answer": a, "most seen colours": most}
    step("half transparent", alpha)

    def others():
        s = shared_memory.SharedMemory(create=True, size=w * h * 4, name="e2dprobe"); s.buf[:w * h * 4] = picture(w, h)
        a1 = ask(command("s", b"/e2dprobe", 13, w, h, C, R), rb"\x1b\\"); send(places(13, 2, 1, C, R, True))
        gone = not os.path.exists("/dev/shm/e2dprobe")
        try: s.close(); resource_tracker.unregister("/e2dprobe", "shared_memory")
        except Exception: pass
        f = "/tmp/tty-graphics-protocol-probe"; open(f, "wb").write(picture(w, h))
        a2 = ask(command("t", f.encode(), 14, w, h, C, R), rb"\x1b\\"); send(places(14, 30, 1, C, R, True))
        return {"shared memory": a1, "memory is gone after": gone, "temporary file": a2, "file is gone after": not os.path.exists(f), "shown": shown(photo("others"), 2 * C * R)}
    step("by other ways", others)

    def pace():
        """A whole picture of 1600 by 1000: until the terminal says OK, and until its file says that it was read."""
        W, H, n, all = 1600, 1000, 60, {}
        data = picture(W, H); f = f"{sys.argv[3]}/pace.rgba"
        def by(one):
            v = []
            for _ in range(n): v.append(one() * 1000)
            return {"middle ms": round(statistics.median(v), 2), "95 of 100": round(sorted(v)[int(n * .95)], 2)}
        def answer(how, name, more=""):
            b = time.perf_counter(); a = ask(command(how, name, 15, W, H, 40, 10, more), rb"\x1b\\"); assert "OK" in a, a
            return time.perf_counter() - b
        e2d_file(f, data)
        all["file, answered"] = by(lambda: answer("f", f.encode(), f",S={len(data)}"))
        def read():
            sent_off(f); b = time.perf_counter(); send(command("f", f.encode(), 15, W, H, 40, 10, f",S={len(data)},q=2"))
            while not was_read(f):
                if time.perf_counter() - b > 1: raise Exception("never read")
                time.sleep(0.0002)
            return time.perf_counter() - b
        try: all["file, read"] = by(read)
        except Exception as e: all["file, read"] = str(e)
        def shm():
            s = shared_memory.SharedMemory(create=True, size=len(data), name="e2dpace"); s.buf[:len(data)] = data; r = answer("s", b"/e2dpace"); s.close()
            try: resource_tracker.unregister("/e2dpace", "shared_memory")
            except Exception: pass
            return r
        all["shared memory, answered"] = by(shm)
        def direct():
            b64 = base64.b64encode(data).decode(); b = time.perf_counter()
            for i in range(0, len(b64), 4096):
                last = i + 4096 >= len(b64)
                send(f"\x1b_G{f'a=T,U=1,i=15,f=32,s={W},v={H},c=40,r=10,' if i == 0 else ''}m={0 if last else 1};{b64[i:i + 4096]}\x1b\\")
            a = hear(rb"\x1b\\", 5).decode("latin1"); assert "OK" in a, a
            return time.perf_counter() - b
        n = 10
        all["in the text itself, answered"] = by(direct)
        return all
    step("pace", pace)
finally:
    send("\x1b_Ga=d,d=A,q=2\x1b\\\x1b[?25h\x1b[0m")
    termios.tcsetattr(t, termios.TCSANOW, before)
    json.dump(said, open(f"{out}/{name}.json", "w"), indent=1)
