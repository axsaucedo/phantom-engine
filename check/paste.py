#!/usr/bin/env python3
"""Paste arrives whole, through a terminal of our own. Expected: what bracketed paste of xterm says: ESC [ ? 2004 h, then ESC [ 200 ~ TEXT ESC [ 201 ~."""
import os
from lib import *

d = folder(); said = d / "said.txt"
LISTEN = "stage.add(rect({ width: 9, height: 9 })); let all = []; const tell = s => { all.push(s); writeText(%s, JSON.stringify(all)); }; on('key', e => tell('key ' + e.key));" % json.dumps(str(said))
def pane(code):
    said.unlink(missing_ok=True)
    p = Pane(script(code)); p.go(8, b"\x1b_Ga=T"); p.go(0.3)
    return p
def heard(p, n, seconds=5):
    end = time.time() + seconds
    while time.time() < end:
        p.go(0.05)
        try: all = json.loads(said.read_text())
        except (OSError, ValueError): continue
        if len(all) >= n: return all
    return said.read_text() if said.exists() else "nothing"

p = pane(LISTEN + "on('paste', e => tell(e.text));")
ok("it asks the terminal for it", b"\x1b[?2004h" in p.got)
p.type("\x1b[200~one two\x1b[201~x"); got = heard(p, 2); ok("a paste is one event, and the key after it is a key", got == ["one two", "key x"], got)
p.type("\x1b[200~a\r\nb\rc\nd\x1b[201~"); got = heard(p, 3); ok("line breaks of all kinds are one kind", got[2:] == ["a\nb\nc\nd"], got)
p.type("\x1b[200~q\x1b[A\x03 שלום 👍🏽\x1b[201~"); got = heard(p, 4); ok("keys in it are only text, also ctrl-c", got[3:] == ["q\x1b[A\x03 שלום 👍🏽"], got)
n = 4
for cut in range(1, 14):
    s = "\x1b[200~äb\x1b[201~".encode()
    os.write(p.fd, s[:cut]); time.sleep(0.002 if s[:cut].endswith(b"\x1b") else 0.03); os.write(p.fd, s[cut:]); n += 1
got = heard(p, n); ok("in two pieces, wherever they part", got[4:] == ["äb"] * 13, got[4:])
long = "0123456789 line\n" * 20000
def feed():
    b = ("\x1b[200~" + long + "\x1b[201~").encode()
    while b: b = b[os.write(p.fd, b[:900]):]
f = threading.Thread(target=feed, daemon=True); began = time.time(); f.start()
got = heard(p, n + 1, 20); ok("320 kB with 20,000 lines come whole", got[n:] == [long], (len(got), time.time() - began))
p.type("\x1b"); got = heard(p, n + 2); ok("escape by itself is still a key", got[-1] == "key Escape", got[-1][:50])
p.type("\x1b[200~and no end"); p.go(0.3); p.type("\x03"); ok("a paste without an end does not keep ctrl-c away", p.gone(4))
ok("and it is switched off at the end", b"\x1b[?2004l" in p.got[-400:], p.got[-200:]); p.kill()

p = pane(LISTEN); p.type("\x1b[200~aB 1\n\x1b[201~")
got = heard(p, 5); ok("who does not ask for it gets keys, as before", got == ["key a", "key B", "key Space", "key 1", "key Enter"], got); p.type("\x03"); p.gone(4); p.kill()

out, code = test(LISTEN.replace("writeText", "((f, s) => console.log(s)); void ") + "on('paste', e => console.log('got', JSON.stringify(e.text)));", "wait 50", "paste two  words\\nand a line")
ok("e2d test has a command for it", 'log: got "two  words\\nand a line"' in out and code == 0, out)
out, code = test("stage.add(rect({ width: 9, height: 9 })); on('paste', e => console.log(JSON.stringify(e.text))); on('key', e => console.log('key', JSON.stringify([...e.key].map(c => c.charCodeAt(0)))));", "wait 50", "paste  two spaces  ", "key Ctrl+S", "key Ctrl+z")
ok("  which keeps the spaces at both ends, and ctrl with a letter is what a terminal sends", 'log: " two spaces  "' in out and "log: key [19]" in out and "log: key [26]" in out and code == 0, out)
out, code = test("stage.add(rect({ width: 9, height: 9 }));", "wait 50", "key Ctrl+I"); ok("  and ctrl that no application hears is refused", code == 1 and any("as Backspace, Tab and Enter" in l for l in out), out)
end()
