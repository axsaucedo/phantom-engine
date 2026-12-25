# stage: an application as a program that prints scenes

You write a program in any language. It prints the whole scene as **one line of JSON** whenever something has changed, and flushes. It reads events as lines of JSON from standard input. `stage run python3 app.py` starts it; `stage run --watch app.py python3 app.py` starts it anew whenever you save it. With `--every 1` before the program it hears `{"event": "tick"}` once a second: read your files or ask your commands then, and print if something is new. No thread is needed. Its input ends when stage ends.

```python
import json, sys

services = [{"name": "mail", "state": "done", "load": 12}, {"name": "web", "state": "idle", "load": 0}]

def service(s):
    return {"id": s["name"], "card": True, "w": 420, "state": s["state"], "click": True, "children": [
        {"kind": "text", "text": s["name"], "bold": True, "w": 380},
        {"kind": "text", "text": f"{s['load']} of 100", "color": "dim"}]}

def show():
    print(json.dumps({"gap": 24, "children": [
        {"kind": "text", "text": "Services", "size": 32, "bold": True},
        *[service(s) for s in services]]}), flush=True)

show()
for line in sys.stdin:
    e = json.loads(line)
    if e["event"] == "click":
        next(s for s in services if s["name"] == e["id"])["state"] = "working"
    show()
```

A program that ends without an error leaves its last scene standing, so `stage run cat scene.json` shows a file. Print the whole scene every time, never a change: stage finds what is different. Standard output is only for scenes; what goes to standard error is shown if the program ends.

Events:

- `{"event": "click", "id": "mail"}`
- `{"event": "drop", "id": "a", "on": "b", "index": 2, "x": 10, "y": 20}`: `a` was let go over `b`. `index` is where to insert it once it is taken out: before it are so many of the other draggable parts in `b`, counted along the box they stand in. `on` is the nearest part with `drop`, also if a card in it was hit. Dropped on nothing, `on` and `index` are null. The part glides back unless your next scene has it elsewhere.
- `{"event": "key", "key": "n"}`, also `Enter`, `Tab`, `Space`

## Parts

A scene is one part: a JSON object with a "kind" and its fields. Sizes are pixels; the view zooms so that all of it is seen. A scene of about 1800 by 1100 fills it well. Text of 24 reads well, titles 32.

| kind | what it is | its own fields |
|---|---|---|
| `box` (default) | holds other parts in `children` | `flow`: `down` (default), `right`, `free` (children say `x` and `y`), `graph` (places children in columns from left to right by the links between them; parts and links both directly in its `children`). `gap` between children (12), `pad` round them (0, in a card 20), `align` across the flow: `start` `center` `end`, or `fill` to make boxes in it as wide as it is. `card`: true draws a lit panel. `scope`: see Composing. `w`, `h`: the least size; it grows with its children |
| `text` | one line | `text`, `size`, `bold`, `color`, `w` (cuts what is longer) |
| `bar` | how far something is | `value` 0 to 1, `w`, `color` |
| `sign` | a small sign for a `state` | `state`, `size` |
| `path` | a drawing of your own | `d` as in SVG with capitals only (M L H V C Q Z), `box` the width it was drawn in, `w`, `h`, `line`, `fill` |
| `link` | a line from one part to another, in the `children` of the box round both | `from`, `to` (ids), `state`, `live` |

Every part can have an `id`. Give one to everything that can move, be clicked or change place: a part with the same id in the next scene glides to its new place, even in another box. Each id is there once.

- `state` (box, sign, link): `working blocked done error idle unknown`. It sets the colour. Colours by name, for the rest: `neon ink dim purple blue pink amber green red`; amber, green and red only for blocked, done and error.
- `live`: true lets a light run along it. Only for what works right now. `quiet`: true draws a box with all that is in it, or a link, paler.
- `click`: true, `drag`: true, `drop`: true (things can be dropped on it) switch on the events below.

You never say how anything moves or glows.

## Composing

A widget is a part like any other, so it goes in the `children` of any box. If the ids inside could meet others, give the box round it `"scope": "a"`: an id `x` in it is then `a/x` in events, and links in it go on saying `x`.

## Trying it without a screen

`stage test run python3 app.py` reads commands from standard input and uses the same hand as a person: `click ID`, `drag ID ID` (lets go in the middle of the second), `key K`, `wait MS`, `drag ID nothing`, `tree` (prints every part with place and size), `shot FILE.png` (a picture). It prints events and everything that is `wrong`, and ends with 0 if nothing was. On the screen a mistake stands over the last good scene.
