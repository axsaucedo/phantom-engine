#!/usr/bin/env python3
"""What a script finds of the world outside: the size of a picture, a folder that changes. Expected: the files are made here, so what they are is known."""
from PIL import Image
from lib import *

d = folder()
Image.new("RGB", (300, 120), "red").save(d / "a.png"); Image.new("RGB", (64, 500), "red").save(d / "b.jpg")
(d / "own.svg").write_text('<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40"><rect width="80" height="40"/></svg>')
(d / "view.svg").write_text('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 30 90"><rect width="30" height="90"/></svg>')
(d / "words.png").write_text("no picture")
app = script("""stage.width = screen.width; stage.height = screen.height; stage.background = "#000"; const at = f => { const s = imageSize(f); return [s.width, s.height]; };
stage.add(image({ id: "pic", src: "a.png", x: 100, y: 100, width: 150 }));""", at=d)
t = Test(app)
for name, want in (("a.png", [300, 120]), ("b.jpg", [64, 500]), ("own.svg", [80, 40]), ("view.svg", [30, 90])):
    out = t.ask(f"js at('{name}')"); ok(f"the size of {name}, named from the folder of the script", out == [f"js: {json.dumps(want, separators=(',', ':'))}"], out)
out = t.ask(f"js at('{d}/a.png')"); ok("and by its whole name", out == ["js: [300,120]"], out)
red = t.shot()[:, :, 0] > 120; x, y = red.any(axis=0).nonzero()[0], red.any(axis=1).nonzero()[0]
ok("an image with one side alone keeps its form", (x.min(), x.max(), y.min(), y.max()) == (100, 249, 100, 159), (x.min(), x.max(), y.min(), y.max()))
ok("nothing was wrong", not t.wrong(), t.wrong()); t.end()
for name, word in (("none.png", "No such file"), ("words.png", "PNG, JPEG or SVG")):
    out, end_ = test(f"imageSize({json.dumps(str(d / name))});", "wait 50")
    ok(f"told with its place: {name}", end_ == 1 and any(word in l and name in l and "app.js:1" in l for l in out), out)

# A folder that is followed: at once, then when a file comes, changes or goes, and not for what the script writes or for what is hidden.
f = folder(); (f / "one.json").write_text("1"); (f / "deep").mkdir()
t = Test(script("const told = []; onFolder(args[0], names => told.push(names)); onFolder(args[1], names => told.push(names));"), str(f), str(d / "later"))
def told(*commands):
    out = t.ask(*commands, "wait 600", "js told.splice(0)"); return json.loads(out[-1][4:])
names = told(); ok("the names at once, in their order", names == [["deep", "one.json"]], names)
names = told(); ok("nothing while nothing changes", names == [], names)
(f / "two.json").write_text("2"); names = told(); ok("a file has come", names == [["deep", "one.json", "two.json"]], names)
(f / "one.json").write_text("one"); names = told(); ok("a file has changed", names == [["deep", "one.json", "two.json"]], names)
(f / "new").write_text("3"); (f / "new").replace(f / "two.json"); names = told(); ok("a file was put in the place of another", names == [["deep", "one.json", "two.json"]], names)
(f / "one.json").unlink(); names = told(); ok("a file is gone", names == [["deep", "two.json"]], names)
(f / ".hidden").write_text("4"); names = told(); ok("what begins with a point says nothing", names == [], names)
names = told(f"js writeText({json.dumps(str(f / 'mine.json'))}, 'x')"); ok("what the script writes itself does not come back", names == [], names)
(f / "mine.json").write_text("not mine"); names = told(); ok("until somebody else changes it", names == [["deep", "mine.json", "two.json"]], names)
(d / "later").mkdir(); (d / "later/a").write_text("a"); names = told(); ok("a folder that was not there yet", names == [["a"]], names)
ok("nothing was wrong with the folders", not t.wrong(), t.wrong()); t.end()

end()
