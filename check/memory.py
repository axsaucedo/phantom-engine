#!/usr/bin/env python3
"""The memory stays where it is over 50,000 frames of shapes, words, shaders and nodes that are all other ones in each frame. Expected: our own rule. What is
kept from frame to frame has a limit, so once that is full nothing may grow any more. That is after 17,000 to 24,000 frames of this, seen over 150,000 on 2026-12-26: 235 MB from there to the end."""
from lib import *

CODE = """
const g = stage.add(group({}));
let n = 0;
onFrame(t => {
  n++;
  while (g.children && g.children.length > 12) g.children[0].remove();
  g.add(rect({ x: n * 37 % 1500, y: n * 53 % 900, width: 20 + n % 90, height: 30 + n % 70, radius: n % 9, fill: '#a870ff', glow: n % 7 ? 0 : 10 + n % 30 }));
  g.add(path({ d: 'M' + n % 1500 + ' 0 C 100 ' + n % 900 + ' 700 300 ' + n * 7 % 1600 + ' 900', stroke: 'hsl(' + n % 360 + ', 90%, 60%)', strokeWidth: 3 }));
  g.add(text({ x: n * 11 % 1200, y: n * 13 % 900, text: 'frame ' + n, fontSize: 20 + n % 300 / 7 }));
  if (n % 50 === 0) g.add(shader({ x: 100, y: 100, width: 200 + n % 100, height: 200, code: 'void mainImage(out vec4 c, in vec2 p) { c = vec4(p / iResolution.xy, ' + n / 50 % 90 + '.0 / 90.0, 0.5); }' }));
});
"""
def memory(pid):
    """What Activity Monitor calls memory, in MB: also what the graphics card has for it."""
    import ctypes
    b = (ctypes.c_uint64 * 40)()
    assert ctypes.CDLL("libproc.dylib").proc_pid_rusage(pid, 2, b) == 0
    return b[9] / 1e6

t = Test(script(CODE), limit=900)
seen = []
def go(thousands):
    for i in range(thousands):
        for _ in range(17): t.ask("time")
        seen.append(memory(t.p.pid))
go(50)
first, last = sum(seen[26:32]) / 6, sum(seen[44:]) / 6
# Now and then the memory of JavaScript or of the system takes one step of 10 to 30 MB, up or down, and stays there: three runs of 150,000 frames on
# 27 December 2026 ended at 238, 242 and 212 MB. A leak grows on. So after a step it goes on as long again, and the same limit holds from there.
if last >= first * 1.02:
    print(f"      it went from {first:.0f} to {last:.0f} MB: a leak grows on, a step does not"); go(25)
    first, last = last, sum(seen[69:]) / 6
print("      MB after each thousand frames:", " ".join(f"{m:.0f}" for m in seen))
ok("the program is there to the end", t.p.poll() is None and min(seen) > 50, min(seen))
ok(f"{len(seen) * 1.02:.0f},000 frames: {first:.0f} MB when all is full, then {last:.0f}", last < first * 1.02 and not t.wrong(), t.wrong()[:3])
ok("and never more than 500 MB", max(seen) < 500, max(seen))
t.end()

# A program that writes to its standard error without an end of a line. 300 MB, and then it waits: what e2d keeps of it are the last words.
f = folder() / "app.py"
f.write_text("""import sys, time
print('{"children": [{"type": "rect"}]}', flush=True)
for _ in range(300): sys.stderr.write("x" * 1000000)
sys.stderr.write("\\nthe last words\\n"); sys.stderr.flush(); time.sleep(3); sys.exit(1)""")
t = Test("run", sys.executable, str(f), limit=120); t.ask("wait 100"); least = memory(t.p.pid); most, until = least, time.time() + 40
while time.time() < until and not any("ended" in l for l in t.all): t.ask("wait 100"); most = max(most, memory(t.p.pid)); time.sleep(0.05)
ok(f"300 MB of errors in one line take {most - least:.0f} MB", most - least < 60, (least, most))
ok("  and its last words are told", any("the last words" in l for l in t.all), t.all[-2:]); t.end()

# Words that are only measured, and what a script leaves behind while no picture is drawn.
t = Test(script("const n = stage.add(text({ text: 'a' })); setInterval(() => { for (let i = 0; i < 20; i++) textWidth('abc' + Math.random(), 20); n.text = String(Math.random()); const g = stage.add(group({}, Array.from({ length: 50 }, () => rect({ data: 'x'.repeat(2000) })))); g.remove(); }, 100);"), limit=200)
m = []
for _ in range(4):
    t.ask("wait 300000")
    m.append(memory(t.p.pid))
ok(f"20 minutes of its clock without a picture: {' '.join(f'{v:.0f}' for v in m)} MB", max(m) < 450 and m[-1] < m[0] * 1.3 and not t.wrong(), t.wrong())
t.end()
end()
