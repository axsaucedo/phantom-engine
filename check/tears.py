#!/usr/bin/env python3
"""Looks for torn and misplaced pictures: tears.py [PLAY] [SKIA]     exits with 1 if there is one.

Drives the real programs in a real ph of its own and plays the terminal: it takes what ph sends in its order, and for each picture it opens the
file, reads it, and is busy for a while, as Ghostty is. It zooms the pane back and forth, resizes the window up to a full screen, and is slow.

Where the expected answers come from:
- Whole: stamp.js paints its own number into each row of the left half, and the number of the row into the right. So a picture has one number, and
  row y says y more than the first. That is our own rule. For any other program: a file reads the same before and after the terminal has read it.
- In place: the kitty graphics protocol. A placeholder cell says its row and column of the picture by marks from the protocol's list (here
  read from the table in src/pane.rs), so cell x, y of a picture that begins at x0, y0 has to say y - y0 and x - x0, and s by v pixels have
  to be c by r cells of the size that the terminal gave.
- Never far behind: our own rule. What is shown is at most a few pictures older than what the program has made.
"""
import fcntl, os, pathlib, re, shutil, struct, sys, termios, threading, time
ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / ".github/adrs/001-engine-2d/research/spikes/shared"))
import measure
# The checks that import this file need a real ph too. Without one they say so and count as passed, since there is nothing they could try.
measure.PH = pathlib.Path(shutil.which("ph") or measure.PH)
if not measure.PH.exists(): print("skip  there is no ph on this machine"); sys.exit(0)

PLAY = sys.argv[1] if len(sys.argv) > 1 else ROOT / "tmp/target/release/e2d"
SKIA = sys.argv[2] if len(sys.argv) > 2 else ROOT / "tmp/skia-target/release/skia"
PLACE = "\U0010eeee"
LIST = ROOT / "src/pane.rs"
RANGES = re.search(r"RANGES: .*?= \[(.*?)\n    \];", LIST.read_text(), re.S)[1]
MARKS = {chr(c): i for i, c in enumerate(c for a, b in re.findall(r"\((0x\w+), (0x\w+)\)", RANGES) for c in range(int(a, 16), int(b, 16) + 1))}
assert len(MARKS) == 297, "the protocol has 297 marks"
TOKEN = re.compile(rb"\x1b_G([^;\x1b]*);?([^\x1b]*)\x1b\\|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b\[([?<>=]?)([\d;:]*)[ ]?([@-~])|\x1b[^\[\]_P]|\x1bP[^\x1b]*\x1b\\|[^\x1b]+", re.S)


class Ghostty(measure.Terminal):
    """One thread that does all in its order, so what it is behind with waits in the pty, in ph's client and in ph."""

    def read(self):
        import base64
        self.slow, self.stamped = 0, True
        self.new()
        self.cells, self.pics, self.at_x, self.at_y, self.fg = {}, {}, 0, 0, None
        held, probed = b"", False
        while True:
            try:
                b = os.read(self.fd, 1 << 16)
            except OSError:
                return
            if not b:
                return
            held += b
            if not probed and b"\x1b[c" in held:
                probed = True
                os.write(self.fd, b"\x1bP>|ghostty 1.4.0\x1b\\\x1b[?0u\x1b[6;%d;%dt\x1b[?62c" % (measure.CELL[1], measure.CELL[0]))
            # What may go on in the next read is left for it.
            cut = held.rfind(b"\x1b")
            whole = len(held)
            if cut >= 0 and not re.match(rb"\x1b(_[^\x1b]*$|\][^\x07\x1b]*$|P[^\x1b]*$|\[[^@-~]*$|$)", held[cut:]) is None:
                whole = cut
            elif cut < 0 or b"\x1b" in held:
                # Marks may follow the last character: it waits, unless something else came after it.
                tail = held.rfind(PLACE.encode())
                if tail > cut and len(held) - tail < 12:
                    whole = tail
                elif len(held) - cut < 4 or held[-1] >= 0x80:
                    whole = max((i for i in range(len(held) - 4, len(held)) if i > 0 and held[i] >= 0xC0), default=len(held))
            for m in TOKEN.finditer(held[:whole]):
                if m[1] is not None:
                    self.graphics(dict(k.split("=") for k in m[1].decode().split(",") if "=" in k), base64.b64decode(m[2]))
                elif m[5]:
                    self.control(m[3], m[4].decode(), m[5])
                elif not m[0].startswith(b"\x1b"):
                    self.print(m[0].decode("utf-8", "replace"))
            held = held[whole:]

    def new(self):
        self.sizes, self.taken, self.torn, self.strange, self.gone, self.numbers, self.frames, self.wrong, self.last = 0, 0, 0, 0, 0, [], 0, [], ""

    def control(self, private, args, end):
        n = [int(a) for a in re.split("[;:]", args) if a]
        if end == b"H":
            self.at_y, self.at_x = (n + [1])[0] - 1, (n + [1, 1])[1] - 1
        elif end == b"G":
            self.at_x = (n or [1])[0] - 1
        elif end == b"K" and n == [2]:
            self.cells = {k: v for k, v in self.cells.items() if k[1] != self.at_y}
        elif end == b"J":
            self.cells = {}
        elif end == b"m":
            for i in range(len(n)):
                if n[i : i + 2] == [38, 2]:
                    self.fg = n[i + 2] << 16 | n[i + 3] << 8 | n[i + 4]
                    break
            else:
                self.fg = None if not n or 0 in n or 39 in n else self.fg
        elif end == b"l" and private == b"?" and 2026 in n:
            self.look()

    def print(self, text):
        i = 0
        while i < len(text):
            c, i = text[i], i + 1
            if c < " ":
                continue
            marks = []
            while i < len(text) and text[i] in MARKS:
                marks.append(MARKS[text[i]])
                i += 1
            if c != PLACE:
                self.cells.pop((self.at_x, self.at_y), None)
            elif marks:
                self.cells[self.at_x, self.at_y] = (self.fg, *(marks + [0])[:2])
            else:
                was = self.cells.get((self.at_x - 1, self.at_y), (self.fg, 0, -1))
                self.cells[self.at_x, self.at_y] = (self.fg, was[1], was[2] + 1)
            self.at_x += 1

    def graphics(self, k, data):
        if k.get("a") == "d":
            self.pics.pop(int(k.get("i", 0)), None)
        if k.get("a") != "T" or k.get("t") != "f":
            return
        w, h = int(k["s"]), int(k["v"])
        self.pics[int(k["i"])] = tuple(int(k[n]) for n in "svcr")
        self.taken += 1
        try:
            f = os.open(data, os.O_RDONLY)
        except FileNotFoundError:
            self.gone += 1
            return
        some = [os.pread(f, 4096, i * w * 4) for i in range(0, h, 32)]
        # The command can say how much of the file is the picture. If it does not, that is all of it.
        got, left = [], int(k.get("S", 0)) or 1 << 40
        while left and (b := os.read(f, min(left, 1 << 20))):
            got.append(b)
            left -= len(b)
        px = b"".join(got)
        long = len(px)
        torn = some != [os.pread(f, 4096, i * w * 4) for i in range(0, h, 32)]
        os.close(f)
        self.sizes += long != w * h * 4
        if self.stamped and not torn and long == w * h * 4:
            row, one, two = w * 4, (w // 2 - 32) * 4, (w // 2 + 32) * 4
            left = set(zip(px[one::row], px[one + 1 :: row], px[one + 2 :: row]))
            torn = len(left) != 1
            first = px[two] << 8 | px[two + 1]
            self.strange += [a << 8 | b for a, b in zip(px[two::row], px[two + 1 :: row])] != [first + y for y in range(h)]
            r, g, b = min(left)
            self.numbers.append(r << 16 | g << 8 | b)
        self.torn += torn
        time.sleep(self.slow / 1000)

    def look(self):
        """After each frame: is every cell of a picture where that picture has it?"""
        self.frames += 1
        if self.frames % 7 or not self.cells:
            return
        cells, bad = self.cells, ""
        x0, y0 = min(x for x, _ in cells), min(y for _, y in cells)
        ids = {v[0] for v in cells.values()}
        if len(ids) > 1:
            bad = f"cells of {len(ids)} pictures at once"
        elif (p := self.pics.get(min(ids))) is None:
            bad = "cells of a picture that was not sent"
        elif (p[0], p[1]) != (p[2] * measure.CELL[0], p[3] * measure.CELL[1]):
            bad = "%d by %d pixels over %d by %d cells" % p
        elif len(cells) != p[2] * p[3]:
            bad = f"{len(cells)} cells for a picture of {p[2]} by {p[3]}"
        elif at := next((a for a, v in cells.items() if v[1:] != (a[1] - y0, a[0] - x0)), None):
            bad = f"cell {at[0] - x0}, {at[1] - y0} shows {cells[at][2]}, {cells[at][1]}"
        self.last = bad
        if bad:
            self.wrong.append(bad)

    def size(self, cols, rows):
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, cols * measure.CELL[0], rows * measure.CELL[1]))


bad = 0


def step(t, name, act, seconds):
    """What is wrong in the moment of a change is only counted. After it nothing may be."""
    global bad
    act()
    t.new()
    time.sleep(0.8)
    soon = len(t.wrong)
    t.wrong = []
    time.sleep(seconds)
    n = t.numbers
    back = sum(a > b for a, b in zip(n, n[1:]))
    ok = t.taken > 3 and not (t.torn or t.sizes or t.strange or t.gone or t.wrong or back)
    bad += not ok
    print(f"{'ok   ' if ok else 'WRONG'} {name:44} {t.taken:4} pictures, {t.torn} torn, {t.sizes} of another size, {t.strange} with rows out of place, {t.gone} without a file, {back} older than the one before, {len(t.wrong)} frames misplaced {t.wrong[:1] or ''} ({soon} while it changed)", flush=True)


def main():
    measure.Terminal = Ghostty
    measure.WINDOW = (149, 51)
    # The spike of round 1 has the fault and stays as it was. With the word "spike" it shows that this check sees it.
    for argv, stamped in (([SKIA, "pane", "waves"], False),) if sys.argv[1:] == ["spike"] else (([PLAY, ROOT / "check/stamp.js"], True),):
        if not pathlib.Path(argv[0]).exists(): sys.exit(f"not built: {argv[0]}")
        with measure.ph_window() as (ph, t, _):
            t.stamped = stamped
            pane = ph("new", "--", *argv)
            ph("new", "--right", pane, "--", "/bin/cat")
            ph("focus", pane)
            time.sleep(2)
            what = pathlib.Path(argv[0]).name
            for cols, rows, slow in ((149, 51, 0), (149, 51, 25), (211, 64, 12), (211, 64, 40), (300, 110, 30)):
                def zoom():
                    t.slow = slow
                    t.size(cols, rows)
                    ph("zoom", pane)
                step(t, f"{what}, {cols} by {rows}, zoomed, {slow} ms a picture", zoom, 2)
                step(t, f"{what}, {cols} by {rows}, in its place, {slow} ms", lambda: ph("zoom", pane, "--off"), 1)
            # Another tab for 3 seconds, in which the terminal takes no picture. The last one has to be whole when it is seen again, and motion goes on.
            ph("focus", "--tab", 1)
            time.sleep(3)
            step(t, f"{what}, back from another tab", lambda: ph("focus", pane), 1)
    print("all pictures are whole and in place" if not bad else f"{bad} steps are wrong")
    sys.exit(bad > 0)


if __name__ == "__main__":
    main()
