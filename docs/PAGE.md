# e2d: a 2D scene in a terminal pane

You write one JavaScript file. `e2d app.js` runs it in a terminal pane and starts it anew whenever you save it. Nodes are plain objects: change a field and the picture follows. What you never set reads as its default: 0 for `x`, `y` and `rotation`, 1 for `scale` and `alpha`.

```js
const ball = stage.add(circle({ id: "ball", x: stage.width / 2, y: 200, r: 60, fill: "#ff5e87", glow: 40, draggable: true }));
const label = stage.add(text({ x: stage.width / 2, y: 40, text: "0 hits", fontSize: 40, align: "center" }));
let speed = 0, hits = 0;
onFrame((t, dt) => {                // seconds since the start, and since the last frame
  if (pointer.down) return;
  speed += 1800 * dt; ball.y += speed * dt;
  const floor = stage.height - 100;
  if (ball.y > floor) { ball.y = floor; speed *= -0.8; }
});
ball.on("click", async () => {
  speed = -900; label.text = ++hits + " hits";
  await ball.to({ scale: 1.4 }, 100);
  ball.to({ scale: 1 }, 500, "elastic");
});
```

- Each type is a function: `rect({...})`, `group({...}, [children])`. A node has `add`, `remove` (itself without an argument, so `g.remove(...list)` with an empty list takes `g` away), `set({...})`, `to({...}, ms, ease)` (a promise; it moves numbers and pairs such as `scale: [2, 1]`; a later `to` of the same field takes over), `toFront()`, and `on(event, f)`. `onFrame` gives back a function that ends it: to move something for a while, end it when it is there, so that the picture rests. A burst of particles removes itself when it is over.
- Events: `click pointerdown pointerup wheel drag drop link` on a node. The global `on("click", f)` hears them wherever they are, also on empty ground, and `key` (`e.key` is a letter or `Enter Tab Space Escape Backspace Delete ArrowUp ArrowDown ArrowLeft ArrowRight Home End PageUp PageDown`, and `e.shift` says whether shift is held, for Tab and those behind it, and Alt with Enter comes as Enter with shift; a wheel event has it too if the terminal passes it on; a click never has it, since the terminal keeps Shift with the hand for marking text, and that a key is let go is not told either) and `pointermove` as well. `on("paste", e => e.text)` gets all that was pasted at once, also with line breaks; without it each letter of it comes as a key. A node behind others that hear nothing is hit through them, and one with `alpha: 0` is not hit: for a place that can be clicked and is not seen, take a fill such as `"#ffffff00"`. `drag` comes when the node has moved already, `drop` goes to the dragged node, after `pointerup`. An event has `x y` on the stage, `target`, `deltaX deltaY` for the wheel (deltaY is 1 or -1 a step, down is 1), and `on` for a drop (the interactive node under it). It goes on to the parent unless `e.stop()`. A node with `draggable: true` follows the hand by itself.
- `pointer.x pointer.y pointer.down`, `find(id)`, `setTimeout`, `setInterval`, `console.log`, `textWidth(text, fontSize, fontWeight)`, `textHeight(text, fontSize, width, fontWeight)`, `textLetters(text, fontSize, fontWeight)` (where each letter of one line stands: a list of `{ from, to, x, width, back }`, in which `text.slice(from, to)` is one letter as a person sees it, and `back` says that it is read to the left, as Hebrew), `textLines(text, fontSize, width, fontWeight)` (where a text breaks that is wrapped in `width`: a list of `{ from, to, width }`, one for each line, for a cursor in a text of several lines), `readText(file)`, `writeText(file, text)`, `load("other.js")` (looks beside your file). Files are named from the folder where e2d was started. There is no `import`, no network and no page.
- What `load` does not find beside your file comes from the library: `load("ui.js")` has `ui`: panels, buttons, text fields, lists, menus, dialogs and a layout that follows the pane, for whatever is worked by hand and keys, and a place in it for what you draw yourself. `load("map.js")` behind it adds the parts of a map of sessions. `lib/ui.md` and `lib/map.md` in the folder of e2d say how.
- With nothing in `onFrame` and no motion, nothing is drawn and it costs nothing. What moves by itself goes at 20 pictures a second, a glide and a hand at 60. `stage.fps = 60` asks for more, for a game, and `stage.soft = true` draws half as many pixels each way, for a large shader of soft light. `stage.foot = "m goes back"` says something of your own in the line at the bottom, in place of the time of a frame and `ctrl-c ends`. Set `stage.typing = true` while a text is typed: whoever starts e2d may have keys of its own in that line, and then letters go to you and not there. The `dt` of the first frame after a rest can be long, so limit it if you move things by it.
- Ctrl C ends the application, whatever it does; all other keys are yours. `quit(code)` ends it from within, for a key such as q.
- Many small shapes cost more than one `path` with all of them in it: draw a thousand marks of one colour as one path.
- **Or draw as on the canvas of a browser:** `const ctx = canvas()` has paths, gradients, `fillText`, `save`, `rotate`, `shadowBlur` and the like, in the places of the stage. Call `clearRect` at the start of each frame.

## The world outside

- **The pane:** `stage.width stage.height` are its pixels and follow it, so one unit is one pixel: a text of 28 is as large as the terminal's own, and a larger pane has more room and not larger letters. `screen.cols screen.rows` are its cells of 16 by 33 pixels. Place everything in one function `layout()`, call it at the start and by `on("resize", layout)`, and build for panes from 60 by 41 cells to 211 by 61. **For a game with a field of a fixed size,** say `stage.width = 1600; stage.height = 1000`: then all of it is made larger or smaller to fit, and what is left over at the sides has the background.
- **Files:** `onFile("data.json", s => { const d = JSON.parse(s); ... })` gives the text at once if the file is there, and again whenever somebody else changes it. What you write yourself with `writeText` does not come back, so draw it yourself. When it is not there you hear nothing, and also nothing when it goes away; a program may be caught half way through writing it, so keep what you had when it cannot be read. Draw something for a file that is not there yet too. A change is seen within half a second, also in a test.
- **A folder:** `onFolder("entries", names => { ... })` gives the names in it at once, in their order, and again whenever somebody else adds, changes or removes a file there. It does not say which one, so read again what you show. It does not look into folders inside, and names that begin with a point are left out, which is a place for your own notes.
- **Commands:** `const out = await run("git", "status", "--short")` gives what it printed, and throws if it fails or takes more than 60 seconds (`run({ limit: 5000 }, ...)` for less). The picture goes on meanwhile. Call it again with `setInterval` for what changes.
- **The clipboard:** `copy(text)` puts a text there, through the terminal. **An address:** `openLink("https://...")` opens it in the browser, and refuses all but `https`, `http` and `mailto`. A test does neither and says `copied:` or `opened:` in a `log:` line.
- `performance.now()` is the time of the scene, in a test too. `Date.now()` is the real one.
- What you name yourself at the top of a file is seen by the files that you load: a `const line` of yours takes the function `line` from them. Text with control characters shows boxes, so take them out of what you did not write yourself.
- `args` is a list of the words behind the file on the command line, `here` the folder of your file, and `env("HOME")` one variable, or null.
- **It is quiet when nobody looks:** a minute without a hand or news stops frames and motion until the next one, and timers go on.

## Nodes

The stage is as large as the pane, unless you give it a `width` and `height` of its own. x goes right, y goes down, angles are degrees, times are milliseconds. Later nodes lie over earlier ones.

| type | its own fields |
|---|---|
| `group` | holds others; `width`, `height` with `clip: true` cut off all that is outside, also light |
| `rect` | `width` `height` `radius`; x, y is its top left corner |
| `circle`, `ellipse` | `r`, or `rx` `ry`; x, y is the middle |
| `arc` | a part of a circle: `r`, `start`, `end` in degrees, 0 to the right and on clockwise |
| `line`, `polyline`, `polygon` | `x1 y1 x2 y2`, or `points: [[x, y], ..]` |
| `path` | `d`, all of SVG's path language |
| `text` | `text` (or a list, see Text of several styles) `fontSize` `fontWeight` 100 to 900, `width` to wrap in, `maxLines` to end the last line with "…" where more would follow (needs a `width`), `align` left center right, `lineHeight`, `fontFamily: "mono"` for letters of one width, as for code; x, y is the top left, and the letters stand on y + 0.98 `fontSize`, so for two sizes on one line move the smaller one down by 0.98 of the difference. Without a `width`, center and right are round x |
| `image` | `src` a PNG, JPEG or SVG file, named from the folder of your file, `width`, `height`. With one of the two it keeps its form, and with none it has the size of its file. `imageSize(src)` gives that as `{ width, height }`, to place what stands beside it, and throws if the file is no picture |
| `particles` | round sparks of light. `rate` a second, or `burst`: so many at once, and then no more. `stretch: 10` makes them streaks, as rain. `life` in ms, `speed` in units a second, `direction` (-90 is up), `spread`, `gravity`, `size`, `sizeEnd`, `color`, `colorEnd`, `width` `height` of the area where they begin, with x, y as its top left corner. `life`, `speed` and the sizes can be `[least, most]` |
| `shader` | `width` `height` (the whole stage if not said), `code`, `values`. See Shaders |

Every node can have: `id` `x` `y` `rotation` `scale` (a number or `[x, y]`) `pivot: [x, y]` (the point of the node that is put at x, y) `alpha` `visible` `children` `blend` (normal add screen multiply overlay darken lighten difference erase), and `data` for whatever is your own. Any other field is a mistake.

**Text of several styles:** `text` can be a list of texts and pieces, which wraps as one. A piece can have `fontSize` `fontWeight` `fontFamily` `fill`, `back` (the colour of a rounded ground behind it, as behind code) and `link`. What it does not say is that of the node. All stand on one line, whatever their size. `textWidth`, `textHeight` and `textLines` take such a list too.

```js
stage.add(text({ x: 60, y: 60, width: 700, fontSize: 28, text: ["Read ", { text: "the plan", link: "https://example.org", fill: "#00b0ff" }, ", run ", { text: "make test", fontFamily: "mono", fontSize: 25, back: "#a870ff2a" }, " and ", { text: "look", fontWeight: 700 }, "."] }));
```

A link has a thin line under it. A click on it is the event `link` with `e.link`, and no `click`. If nobody listens by `on("link", f)`, on the node, round it or everywhere, an address of the web or of mail opens in the browser and all else is only told in the log. A program that prints gets `{"type": "link", "id", "link"}`, and nothing opens by itself.

Shapes and text have `fill`, `stroke`, `strokeWidth`, `dash: [on, off]`, `dashOffset`, and `glow`: how far its light reaches, or `{ "size": 30, "color": "#ff5e87", "strength": 1 }`. A paint is a CSS colour, or `{ "type": "linear", "x1": 0, "y1": 0, "x2": 1, "y2": 0, "stops": [[0, "#00b0ff"], [1, "#ff5e87"]] }`, or `"radial"` with `cx cy r`, all in parts of the shape's box. The stage has a `background` paint. With one that is not solid, such as `"#0d071800"`, the terminal's own ground and its wallpaper are seen through it.

**Motion without code:** `"animate": { "rotation": { "from": 0, "to": 360, "duration": 4000, "repeat": true, "ease": "linear" } }` moves any number of a node (also `yoyo`, `delay`, and a number for `repeat`; eases: linear ease-in ease-out ease-in-out bounce elastic).

**What shows that something works:** `"spin": true` turns a node round its pivot for ever, one round in 1.2 seconds in twelve steps. It costs a few percent of a core where `animate` with `repeat` costs about 25, since after the first round no picture is sent, only letters. So take it for loading marks, and keep them small. It turns on when all else rests, and `expect rest` holds with it.

## Shaders

`code` is what you would write on Shadertoy: `void mainImage(out vec4 fragColor, in vec2 fragCoord)` with `iTime`, `iResolution`, `iMouse`, and `texture(iChannel0, uv)` for what lies under the node. The origin is the bottom left of the node, which can be turned and scaled as any other. The pointer hits it, and by the box round it, as every shape but a circle. `fragColor.a` says how much it covers. Each name in `values` is a float you can use in the code and change at any time. **Change values and never the text of `code`:** a new text is compiled, which stops the picture for a quarter of a second.

A shader is read before it runs, since one without an end would stop the whole screen. Loops are `for (int i = 0; i < 40; i++)`: a counter that starts at a number, is compared with one that can be worked out, and moves by a fixed step; leave early with `break`. `while`, `do` and a function that calls itself are refused, and so are more than 100,000 rounds in all. One that takes more than 200 ms for a picture is stopped, and aim for less than 5 (`time` in a test says it). There is one channel, `iChannel0`; there are no other textures, buffers or frames before this one.

## Or a program in any language

`e2d run python3 app.py` (and `e2d look run python3 app.py`, `e2d test run ...`) starts a program that prints the whole scene as **one line of JSON** whenever something has changed, and flushes. It reads events as lines of JSON from standard input. The nodes and fields are the same, with `"type"` and `"children"`.

```python
import json, sys

hits, y, size = 0, 200, {"width": 2352, "height": 1470}

def show():
    print(json.dumps({"width": size["width"], "height": size["height"], "children": [
        {"type": "text", "x": size["width"] / 2, "y": 40, "text": f"{hits} hits", "fontSize": 40, "align": "center"},
        {"type": "circle", "id": "ball", "x": size["width"] / 2, "y": y, "r": 60, "fill": "#ff5e87", "glow": 40, "interactive": True, "transition": 300}]}), flush=True)

show()
for line in sys.stdin:
    e = json.loads(line)
    if e["type"] == "resize": size = e
    elif e["type"] == "click" and e["id"] == "ball": hits, y = hits + 1, size["height"] - y
    else: continue
    show()
```

- Print the whole scene every time, never a change. A node with the same `id` stays the same node: its animations go on, and with `"transition": 300` its numbers glide to the new ones.
- The first event is `{"type": "resize", "width", "height", "cols", "rows"}`, and it comes again whenever the pane changes. Then `click pointerdown pointerup wheel` with `id` (null on empty ground), `x`, `y`, `key` and `{"type": "paste", "text"}`. A node hears the hand if it or a group round it has `"interactive": true`. One with `"draggable": true` follows the hand by itself, and at the end you get `{"type": "drop", "id", "on", "nodeX", "nodeY"}`. It glides back unless your next scene has it there.
- With `"fps": 30` on the stage you also get `{"type": "frame", "t": seconds, "dt": seconds}` and `pointermove`. Leave it out if `animate` and `transition` are enough: then nothing runs when nothing moves.
- `{"measure": [{"text": "a word", "fontSize": 24, "fontWeight": 600}]}` as a line asks how large texts are, and shows nothing. The answer is the event `{"type": "measured", "sizes": [[width, height]]}`, in the same order. Each can have `text` (also a list of pieces), `fontSize`, `fontWeight`, `fontFamily`, and `width`, at which it wraps. Ask for many at once, and keep what you were told.
- `{"quit": 0}` as a line ends e2d with that code. Your last scene stands if you end without it. At ctrl-c you get SIGTERM, and have half a second before you and all that you started are killed. A `quit` that you print then is not heard.
- Standard output is only for scenes. What goes to standard error is shown if the program ends.

## The look

Neon on very dark purple: purple `#a870ff`, blue `#00b0ff`, hot pink `#ff5e87`, ink `#f1eaff`, on `#0d0718`. Amber `#ffb020`, green `#2ee6a0` and red `#ff3b4e` only mean waiting, done and failed.

## Seeing whether it is good

**After every change: `e2d look app.js` (options such as `--in DIR` and `--out FILE.png` stand before the file), and look at the picture that it writes (`e2d-look.png`, or `--out FILE.png`).** In one image it has the first two seconds and three other sizes of panes. With it come a few lines: each mistake with its line (`wrong:`), each `hint:` at what a careful person would point at (text below 18 pixels, cut off, hard to read, on other text or out of its box, and buttons that cannot be hit), what a frame costs, and whether it rests when nothing moves. **When there are no hints, nothing is broken, which is not yet good:** agents who stopped there had titles cut to one word and letters of three sizes side by side. Large panes are small in that image, so look at one with `size 211x61` and `shot FILE.png` in a test too. It is good when nothing is wrong, you can explain each hint that is left, and the picture looks finished to you at every size.

What it does under a hand and with other data, `e2d test app.js < app.test` tries, with a clock of its own, so that nothing takes long. One command a line:

```
# a click opens the card
click card
wait 300
expect detail
expect text "3 agents"
expect card at 400,120
set data.json agents.0.state "blocked"
wait 1000
expect text blocked
size 60x41
expect no hints
expect rest
```

- The hand: `click AT`, `down AT`, `move AT`, `up AT`, `drag AT AT`, `wheel AT 1`, `key K` (a letter or a name such as `ArrowUp`, `Shift+Tab` or `Ctrl+S`), `paste TEXT` (`\n` is a line break). AT is an id or a place on the stage such as `400,300`. `wait MS` lets time pass, and waits as well for each `run` that is under way.
- Expectations end the test with 1 if they are not so, and say what is there instead: `ID`, `no ID`, `text WORDS`, `no text WORDS`, `ID FIELD VALUE`, `ID at X,Y [WITHIN]`, `ID moves MS` (more than a pixel in the next MS, from now), `ID still MS`, `picture moves MS`, `picture still MS`, `rest`, `no hints`.
- Data: `write FILE TEXT`, `set FILE a.0.b JSON`, `copy FROM TO`, `remove FILE`. `size 100x31` makes the pane another size, in cells; one row of it is for the line at the bottom. **These change your real files.** Try with a copy of the data: `e2d --in COPY test app.js`, or give the file as an argument.
- Looking: `look FILE.png` in a test looks from all sides at the state that you have brought it to, such as an open view. `sheet FILE.png 0 100 200 400` (moments in one image, such as those of a motion), `zoom AT FILE.png` (one place at full size), `sizes FILE.png`, `shot FILE.png`, `changes 500` (what is another after so long), `find WORD`, `texts`, `tree`, `hints`, `time`.
- **Asking:** `js CODE` runs JavaScript inside your script and prints the answer as JSON. It sees all that the file has, also `let` and `const`, and can call and change it: `js [score, towers.length]`, `js towers.filter(t => !t.target).map(t => t.id)`, `js level = 5; start()`. Use it for what no picture shows, such as why something did not happen. What a person can do, try with the hand. It is for scripts, not for a program that prints scenes.
