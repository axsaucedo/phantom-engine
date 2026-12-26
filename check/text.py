#!/usr/bin/env python3
"""Text of many scripts. Expected: that a font has real letters for it (not the box for what is missing), widths of the system's font as Pillow measures it
from the same file, and joining of Arabic letters, which makes a word another width than its letters alone."""
import numpy as np
from PIL import ImageFont
from lib import *

def area(t):
    a = t.shot()
    lit = np.abs(a - a[0, 0]).max(axis=2) > 30
    return a, lit

def drawn(s):
    t = Test(script(f"stage.background = '#000'; stage.add(text({{ x: 100, y: 100, text: {json.dumps(s)}, fontSize: 160, fill: '#ffffff' }}));"))
    a, lit = area(t)
    ok(f"nothing is wrong with {s}", not t.wrong(), t.wrong())
    t.end()
    return a, lit

none = drawn("\U000105a0\U000105a1")[1]  # a script that this Mac has no font for, or one that shows as boxes
pictures = {}
for name, s in {"Latin": "Ab", "Japanese": "日本", "Arabic": "مرحبا", "Hindi": "नमस्ते", "Hebrew": "שלום", "Thai": "ไทย", "Korean": "한국", "emoji": "🙂🚀"}.items():
    a, lit = drawn(s)
    pictures[name] = a
    ok(f"{name} is drawn", lit.sum() > 2000, lit.sum())
    ok(f"{name} is not the box for a missing letter", (lit != none).sum() > 2000, (lit != none).sum())
colours = {tuple(c // 32) for c in pictures["emoji"].reshape(-1, 3)[::7]}
ok("emoji have colours of their own", len(colours) > 12, len(colours))

# Widths.
words = ["Hello world", "iiiiii", "WWW", "1234567890", "a b  c", "The quick brown fox"]
f = "/System/Library/Fonts/SFNSRounded.ttf"
for weight in (450, 700):
    out, code = test("console.log(JSON.stringify(%s.map(w => textWidth(w, 100, %d))));" % (json.dumps(words), weight), "wait 1")
    got = json.loads(out[0][5:])
    # Large, since Pillow rounds each letter to whole pixels.
    font = ImageFont.truetype(f, 1000, layout_engine=ImageFont.Layout.BASIC)
    axes = font.get_variation_axes()
    font.set_variation_by_axes([weight if b"eight" in x["name"] else x["default"] for x in axes])
    want = [font.getlength(w) / 10 for w in words]
    # Kerning moves pairs of letters a little, and the plain measure has none.
    ok(f"widths at weight {weight} are those of the font within 4%", all(abs(a - b) < 0.04 * b for a, b in zip(got, want)), list(zip(got, want)))
out, _ = test("console.log(textWidth('مرحبا', 100), [...'مرحبا'].reduce((s, c) => s + textWidth(c, 100), 0));", "wait 1")
whole, letters = map(float, out[0][5:].split())
ok("Arabic letters join, so a word is narrower than its letters", whole < 0.9 * letters, (whole, letters))
out, _ = test("console.log(textWidth('a', 100), textWidth('a ', 100), textWidth('', 100));", "wait 1")
a, b, c = map(float, out[0][5:].split())
ok("a space at the end counts, and nothing has no width", b > a + 10 and c == 0, (a, b, c))

# Wrapping, align and lineHeight.
def box(fields, s="one two three four five six seven eight nine ten"):
    t = Test(script(f"stage.background = '#000'; stage.add(text({{ x: 400, y: 100, text: '{s}', fontSize: 40, fill: '#fff', {fields} }}));"))
    _, lit = area(t)
    t.end()
    ys, xs = np.nonzero(lit)
    rows = np.nonzero(np.diff(np.concatenate([[0], lit.any(axis=1).astype(int), [0]])) == 1)[0]
    return xs.min() / 1.47, xs.max() / 1.47, rows / 1.47, lit
l, r, rows, _ = box("width: 300")
ok("text stays inside its width", 398 <= l and r <= 701, (l, r))
ok("and takes more than one line", len(rows) >= 3, rows)
step = np.diff(box("width: 300, lineHeight: 2", "HHHH HHHHHHHH HHHHHHHH HHHHHHHH")[2])
ok("lines stand lineHeight times fontSize apart", len(step) == 3 and np.allclose(step, 80, atol=1.5), step)
l, r, _, _ = box("align: 'center'", "middle")
ok("without a width, center is round x", abs((l + r) / 2 - 400) < 3, (l, r))
l, r, _, _ = box("align: 'right'", "middle")
ok("and right ends at x", abs(r - 400) < 5, (l, r))
l, r, _, _ = box("align: 'right', width: 300", "middle")
ok("with a width, right ends at its right side", abs(r - 700) < 5, (l, r))
# Sharp under any scale: a large scale of a small font has edges as sharp as a large font.
def edge(code):
    t = Test(script("stage.background = '#000'; stage.add(" + code + ");"))
    a = t.shot()[:, :, 0]
    t.end()
    return ((a > 20) & (a < 235)).sum() / max(1, (a >= 235).sum())
big, scaled = edge("text({ x: 100, y: 100, text: 'Sharp', fontSize: 300, fill: '#fff' })"), edge("text({ x: 100, y: 100, text: 'Sharp', fontSize: 10, scale: 30, fill: '#fff' })")
ok("text is as sharp under a scale of 30", scaled < big * 1.3 + 0.01, (big, scaled))
t = Test(script("const w = s => textWidth(s, 30, 450, 'mono'); console.log('widths', w('iiii'), w('MMMM'), w('0000'), textWidth('iiii', 30), textWidth('MMMM', 30)); stage.add(text({ text: 'fn main()', fontFamily: 'mono' }));"))
t.ask("wait 50")
w = [float(v) for v in [l for l in t.all if "widths" in l][0].split()[2:]]
ok("letters of one width have one width, and the others not", w[0] == w[1] == w[2] > 60 and w[3] < w[4] / 2 and not t.wrong(), w)
t.end()
end()
