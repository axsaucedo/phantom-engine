"""PixelGUI in a pseudo-terminal that plays Ghostty, without ph: plain.py SECONDS WHAT FRAMES [PICTURE.png]. FRAMES is shm, file or inline.
It says yes to the questions about pictures, takes away shared memory as a terminal does, and counts."""
import base64, ctypes, fcntl, os, pathlib, pty, re, struct, sys, termios, time, zlib

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "shared"))
from measure import written

seconds, what, frames = float(sys.argv[1]), sys.argv[2], sys.argv[3]
libc = ctypes.CDLL(None)
pid, fd = pty.fork()
if pid == 0:
    time.sleep(0.3)
    os.execve(HERE / "pixelgui", ["pixelgui", what, frames, ""], {"PATH": "/usr/bin:/bin:/opt/homebrew/bin", "HOME": str(HERE.parents[5] / "tmp/pixelgui"), "TERM": "xterm-ghostty", "TERM_PROGRAM": "ghostty", "LANG": "en_US.UTF-8"})
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 46, 147, 147 * 16, 46 * 33))
os.set_blocking(fd, False)
data, start, begun, was, count = b"", time.time(), None, None, 0
rest = b""
while begun is None or time.time() < begun + seconds:
    if time.time() > start + 30:
        break
    try:
        b = os.read(fd, 1 << 20)
    except BlockingIOError:
        time.sleep(0.001)
        b = b""
    except OSError:
        break
    data += b
    rest += b
    for m in re.finditer(rb"\x1b_G([^;\x1b]*);?([^\x1b]*)\x1b\\|\x1b\[16t|\x1b\[c|\x1b\[\?u|\x1b\[>0?q", rest):
        k, v = m[1], m[2]
        if k is None:
            os.write(fd, {b"\x1b[16t": b"\x1b[6;33;16t", b"\x1b[c": b"\x1b[?62;4c", b"\x1b[?u": b"\x1b[?0u"}.get(m[0], b"\x1bP>|ghostty 1.3.0\x1b\\"))
        elif b"a=q" in k:
            os.write(fd, b"\x1b_G" + re.search(rb"i=\d+", k)[0] + b";OK\x1b\\")
        elif b"t=s" in k:
            libc.shm_unlink(base64.b64decode(v))
        if k and b"a=T" in k and not begun and time.time() > start + 3:
            begun, was, count = time.time(), written(pid), 0
        count += bool(k and b"a=T" in k)
    cut = rest.rfind(b"\x1b_G")
    rest = rest[cut:] if cut >= 0 and b"\x1b\\" not in rest[cut:] else rest[-20:] if rest[-20:].count(b"\x1b") and not rest.endswith(b"\\") else b""
if begun:
    cpu = (written(pid)[1] - was[1]) / (time.time() - begun) * 100
    print(f"{what} {frames}: {cpu:.0f}% of a core, {count / (time.time() - begun):.1f} pictures a second, kinds", {m for m in re.findall(rb"t=[a-z]", data)}, "load", round(os.getloadavg()[0]))
else:
    print("no picture;", len(data), "bytes;", data[-300:])
os.write(fd, b"q")
time.sleep(0.5)
try:
    os.kill(pid, 15)
except OSError:
    pass
os.close(fd)  # a process cannot end while its terminal holds what nobody reads
for _ in range(50):
    if os.waitpid(pid, os.WNOHANG)[0]:
        break
    time.sleep(0.1)
else:
    os.kill(pid, 9)
    os.waitpid(pid, 0)
if len(sys.argv) > 4:
    first = re.search(rb"\x1b_G(a=T,f=32,o=z,s=(\d+),v=(\d+),t=d[^;]*);", data)
    parts, at = [], first.end()
    for m in re.finditer(rb"\x1b_G([^;\x1b]*);([^\x1b]*)\x1b\\", data[first.start():]):
        parts.append(m[2])
        if b"m=1" not in m[1]:
            break
    open(sys.argv[4] + ".raw", "wb").write(zlib.decompress(base64.b64decode(b"".join(parts))))
    print(int(first[2]), int(first[3]))
