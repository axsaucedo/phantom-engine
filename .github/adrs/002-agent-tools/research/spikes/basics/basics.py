#!/usr/bin/env python3
"""What ph lets through to a program in its pane. A ph of our own in a terminal of our own, which sends what Ghostty sends. basics.py REPO TMP"""
import os, pathlib, sys, time
repo, tmp = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]).resolve(); tmp.mkdir(parents=True, exist_ok=True); sys.argv[1:] = []
sys.path.insert(0, str(repo / "check"))
import tears
from tears import measure
out = tmp / "came.txt"; out.unlink(missing_ok=True)
CASES = [("letter a", b"a"), ("ctrl b", b"\x1b[98;5u"), ("ctrl shift b", b"\x1b[98;6u"), ("alt b", b"\x1b[98;3u"), ("cmd b", b"\x1b[98;9u"), ("ctrl i, not tab", b"\x1b[105;5u"), ("shift enter", b"\x1b[13;2u"), ("held a repeats", b"\x1b[97;1:2u"), ("a is let go", b"\x1b[97;1:3u"),
  ("shift alone", b"\x1b[57441;2u"), ("left click", b"\x1b[<0;300;300M\x1b[<0;300;300m"), ("right click", b"\x1b[<2;300;300M\x1b[<2;300;300m"), ("middle click", b"\x1b[<1;300;300M\x1b[<1;300;300m"), ("ctrl click", b"\x1b[<16;300;300M\x1b[<16;300;300m"),
  ("right drag", b"\x1b[<2;300;300M\x1b[<34;340;300M\x1b[<2;340;300m"), ("wheel to the side", b"\x1b[<66;300;300M"), ("paste", b"\x1b[200~two\nlines\x1b[201~"), ("nobody looks", b"\x1b[O"), ("looks again", b"\x1b[I")]
with measure.ph_window() as (ph, t, _):
    t.stamped = False
    pane = ph("new", "--", sys.executable, str(pathlib.Path(__file__).with_name("probe.py")), str(out)); time.sleep(1.5)
    ph("zoom", pane); ph("focus", pane); time.sleep(1)
    print("at the start:", out.read_text().split() if out.exists() else "nothing")
    for name, b in CASES:
        n = out.stat().st_size if out.exists() else 0
        os.write(t.fd, b); time.sleep(0.35)
        print(f"{name:20}{b!r:46}{' '.join(out.read_text()[n:].split()) if out.exists() else ''}", flush=True)
    other = ph("new", "--", "/bin/cat"); time.sleep(0.8)
    for name, do in (("the first in front", lambda: ph("focus", pane)), ("another tab in front", lambda: ph("focus", other)), ("back to the first", lambda: ph("focus", pane))):
        n = out.stat().st_size; do(); time.sleep(0.8); print(f"{name:66}{' '.join(out.read_text()[n:].split())}")
