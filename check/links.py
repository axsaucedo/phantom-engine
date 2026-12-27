#!/usr/bin/env python3
"""The clipboard and links. Expected: OSC 52 of xterm says how a program hands a text to the clipboard, and macOS opens an address with open. A stand-in for open
comes first in PATH, so that no browser ever opens."""
from lib import *

d = folder(); (d / "bin").mkdir(); opened = d / "opened.txt"
(d / "bin/open").write_text(f'#!/bin/sh\nprintf "%s\\n" "$*" >> "{opened}"\n'); (d / "bin/open").chmod(0o755)
os.environ["PATH"] = f"{d / 'bin'}:{os.environ['PATH']}"
def was_opened(p, n, seconds=5):
    end = time.time() + seconds
    while time.time() < end:
        p.go(0.05)
        if opened.exists() and len(opened.read_text().splitlines()) >= n: break
    return opened.read_text().splitlines() if opened.exists() else []

p = Pane(script("stage.add(rect({})); on('key', e => { if (e.key === 'c') copy('größe 👍\\nzwei'); if (e.key === 'o') openLink('https://example.org/a?b=1&c=\\'2\\''); });"))
p.go(8, b"\x1b_Ga=T"); p.go(0.3); p.type("c"); p.go(5, b"\x1b]52;"); p.go(0.3)
m = re.search(rb"\x1b\]52;c;([A-Za-z0-9+/=]*)(?:\x07|\x1b\\)", p.got)
ok("copy() hands the text to the clipboard of the terminal", m and base64.b64decode(m[1]).decode() == "größe 👍\nzwei", m)
p.type("o"); all = was_opened(p, 1); ok("openLink() opens an address, as it is", all == ["https://example.org/a?b=1&c='2'"], all)
p.type("\x03"); p.gone(); p.kill()

out, code = test("copy('two\\nlines'); openLink('https://example.org');", "wait 50")
ok("a test says it and does neither", code == 0 and "log: copied: two" in out and "log: lines" in out and "log: opened: https://example.org" in out, out)
for bad in ("file:///etc/passwd", "/Applications/Calculator.app", "-a Calculator", "javascript:alert(1)", " https://example.org", ""):
    out, code = test(f"openLink({json.dumps(bad)});", "wait 50"); ok(f"not opened: {bad!r}", code == 1 and any("openLink" in l and "app.js:1" in l for l in out), out)
ok("and no other was opened", len(opened.read_text().splitlines()) == 1, opened.read_text())

end()
