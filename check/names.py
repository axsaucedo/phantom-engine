#!/usr/bin/env python3
"""A script may call its own things as the engine calls its own. Expected: our own rule. Each name that a script finds is taken by a const at the top of a file,
and then the hand, the glide, the canvas and another size of the pane still work."""
from lib import *

def works(what, own, *more):
    out, end = test(own + """
let clicks = 0, sizes = 0; const b = stage.add(rect({ id: "b", x: 100, y: 100, width: 200, height: 100 }));
b.on("click", () => { clicks++; b.to({ x: 400 }, 100); }); on("resize", () => { sizes++; });
const ctx = canvas(); ctx.font = "20px sans"; ctx.textAlign = "center"; ctx.fillText("words", 800, 500);""",
        "click b", "wait 300", "expect b at 500,150", "size 100x40", "js [clicks, sizes]", *more)
    ok(what, end == 0 and "js: [1,1]" in out, out)

works("nothing is taken", "")
for name in ("pointer", "screen", "textWidth", "find", "performance", "copy", "openLink", "run", "textLines", "imageSize", "onFolder"):
    works(f"a const that is called {name}", f"const {name} = null;")
works("an object that is called pointer keeps what is in it", "const pointer = { x: 'mine' };", "js pointer.x === 'mine' || missing")
end()
