"""Text for the scene: what fits where, and what the words of a step say about how far it is."""
import re, unicodedata

import steps as facts

# The widths of the letters from space to ~ at size 100 and weight 600. e2d would tell them, but each scene needs hundreds at once. check/pieces.py holds them against e2d.
WIDE = [20,30,44,63,63,85,69,23,36,36,44,63,27,44,27,36,64,47,59,62,63,61,63,56,63,63,27,27,63,63,63,52,88,67,63,70,69,57,54,72,72,25,54,65,54,85,71,75,60,75,63,62,59,70,66,95,67,65,63,36,36,36,44,41,49,53,58,53,58,54,34,58,57,23,23,52,23,84,56,56,58,58,35,50,34,56,52,77,51,53,49,36,36,36,63]
JOINERS = chr(0x200C) + chr(0x200D)


def letter(c):
    o = ord(c)
    if 32 <= o < 127:
        return WIDE[o - 32]
    return 0 if unicodedata.category(c) == "Mn" else 126 if o > 0x1F000 else 100 if unicodedata.east_asian_width(c) in "WFA" else 78


def wide(text, size):
    return sum(map(letter, text)) * size / 100


def clean(text):
    """What cannot be seen, or would turn the line round, is written out."""
    return "".join(c if c.isprintable() or c in JOINERS else " " if c.isspace() else f"\\x{ord(c) - 0xDC00:02x}" if 0xDC80 <= ord(c) <= 0xDCFF else c.encode("unicode_escape").decode() for c in text)


def short(text, size, room):
    """The middle goes first: the end of a path tells more than what is before it."""
    if wide(text, size) <= room:
        return text
    a, b, left = "", "", room - size * 0.8
    while True:
        end = len(a) > len(b)
        c = text[-1 - len(b)] if end else text[len(a)]
        left -= letter(c) * size / 100
        if left < 0:
            return a + "…" + b
        a, b = (a, c + b) if end else (a + c, b)


def fold(text, size, room):
    """The lines as they stand in so much room in letters of one width, each folded at a blank if there is one near its end."""
    letter = lambda c: 62 if c.isascii() else 0 if unicodedata.category(c) == "Mn" else 103 if unicodedata.east_asian_width(c) in "WF" else 64
    out = []
    for line in facts.plain(text).split("\n"):
        line = clean(line.expandtabs(8))
        while len(line) * size * 1.03 > room:
            n, left = 0, room
            while n < len(line) and (left := left - letter(line[n]) * size / 100) >= 0:
                n += 1
            if n == len(line):
                break
            n = max(1, n)
            blank = line.rfind(" ", n // 2, n)
            n = blank + 1 if blank > 0 else n
            out.append(line[:n])
            line = line[n:]
        out.append(line)
    return out[:-1] if not out[-1] else out


def span(s):
    s = max(0, s)
    if s < 60:
        return f"{s:.1f} s" if s < 10 else f"{int(s)} s"
    h, m, s = int(s // 3600), int(s % 3600 // 60), int(s % 60)
    return f"{h}:{m:02}:{s:02}" if h else f"{m}:{s:02}"


def progress(text):
    """How far a step is by its own words, as (part of 1, words), or None. Only what says it for certain counts: pytest and cmake with "[ 45%]" at an edge of the line,
    cargo with "running 40 tests" and a line for each, and counts such as "12 of 40" or "[12/40]" once they have gone up."""
    text, best, was = facts.plain(text[-40000:]), (-1, None), (0, 0)
    for m in re.finditer(r"^\[ *(\d{1,3})%\] |\s\[ *(\d{1,3})%\]$", text, re.M):
        n = int(m[1] or m[2])
        if n <= 100:
            best = m.start(), (n / 100, f"{n}%")
    for m in re.finditer(r"^running (\d+) tests?$", text, re.M):
        n, all = len(re.findall(r"^test .+ \.\.\. (?:ok|FAILED|ignored)", text[m.end():].partition("\nrunning ")[0], re.M)), int(m[1])
        if 0 < all >= n and m.start() > best[0]:
            best = m.start(), (n / all, f"{n} of {all}")
    for m in re.finditer(r"\b(\d+) of (\d+)\b|[\[(](\d+)/(\d+)[\])]", text):
        n, all = (int(x) for x in m.groups() if x)
        if was[1] == all and was[0] < n <= all and m.start() > best[0]:
            best = m.start(), (n / all, f"{n} of {all}")
        was = n, all
    return best[1]
