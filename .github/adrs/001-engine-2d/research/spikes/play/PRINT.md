# play: a 2D scene as printed JSON

You write a program in any language. It prints the whole scene as **one line of JSON** whenever something has changed, and flushes. It reads events as lines of JSON from standard input. `play run python3 app.py` starts it in a terminal pane.

```python
import json, sys

hits, y = 0, 200

def show():
    print(json.dumps({"fps": 0, "children": [
        {"type": "text", "x": 800, "y": 40, "text": f"{hits} hits", "fontSize": 40, "align": "center"},
        {"type": "circle", "id": "ball", "x": 800, "y": y, "r": 60, "fill": "#ff5e87", "glow": 40, "interactive": True, "transition": 300,
         "animate": {"scale": {"from": 1, "to": 1.1, "duration": 900, "repeat": True, "yoyo": True}}}]}), flush=True)

show()
for line in sys.stdin:
    e = json.loads(line)
    if e["type"] == "click" and e["id"] == "ball":
        hits, y = hits + 1, 1000 - y
        show()
```

- Print the whole scene every time, never a change. A node with the same `id` stays the same node: its animations go on, and with `"transition": 300` its numbers glide to the new ones.
- With `"fps": 30` on the stage you get `{"type": "frame", "t": seconds, "dt": seconds}` so often, and can print the next scene. You also get `{"type": "pointermove", "x": .., "y": ..}` then. Leave it out if `animate` and `transition` are enough: then nothing runs when nothing moves.
- Events: `click pointerdown pointerup wheel` with `id` (null on empty ground), `x`, `y` on the stage, and `{"type": "key", "key": "a"}`, also `Enter Tab Space Escape Backspace`. A node hears the hand if it or a group round it has `"interactive": true`. One with `"draggable": true` follows the hand by itself, and at the end you get `{"type": "drop", "id": "ball", "on": ID or null, "nodeX": .., "nodeY": ..}`. It glides back unless your next scene has it there.
- Standard output is only for scenes. What goes to standard error is shown if the program ends.

## Nodes

The stage is 1600 by 1000 unless you say `width` and `height`, and fits itself to the window. x goes right, y goes down, angles are degrees, times are milliseconds. Later nodes lie over earlier ones.

| type | its own fields |
|---|---|
| `group` | holds others; `width`, `height` with `clip: true` cut off the shapes, text and images that are outside, and not light, particles or shaders |
| `rect` | `width` `height` `radius`; x, y is its top left corner |
| `circle`, `ellipse` | `r`, or `rx` `ry`; x, y is the middle |
| `arc` | a part of a circle: `r`, `start`, `end` in degrees, 0 to the right and on clockwise |
| `line`, `polyline`, `polygon` | `x1 y1 x2 y2`, or `points: [[x, y], ..]` |
| `path` | `d`, all of SVG's path language |
| `text` | `text` `fontSize` `fontWeight` 100 to 900, `width` to wrap in, `align` left center right, `lineHeight`; x, y is the top left. Without a `width`, center and right are round x |
| `image` | `src` a PNG file, `width`, `height` |
| `particles` | round sparks of light. `rate` a second, or `burst`: so many at once, and then no more. `stretch: 10` makes them streaks, as rain. `life` in ms, `speed` in units a second, `direction` (-90 is up), `spread`, `gravity`, `size`, `sizeEnd`, `color`, `colorEnd`, `width` `height` of the area where they begin, with x, y as its top left corner. `life`, `speed` and the sizes can be `[least, most]` |
| `shader` | `width` `height` (the whole stage if not said), `code`, `values`. See Shaders |

Every node can have: `id` `x` `y` `rotation` `scale` (a number or `[x, y]`) `pivot: [x, y]` (the point of the node that is put at x, y) `alpha` `visible` `children` `blend` (normal add screen multiply overlay darken lighten difference erase), and `data` for whatever is your own. Any other field is a mistake.

Shapes and text have `fill`, `stroke`, `strokeWidth`, `dash: [on, off]`, `dashOffset`, and `glow`: how far its light reaches, or `{ "size": 30, "color": "#ff5e87", "strength": 1 }`. A paint is a CSS colour, or `{ "type": "linear", "x1": 0, "y1": 0, "x2": 1, "y2": 0, "stops": [[0, "#00b0ff"], [1, "#ff5e87"]] }`, or `"radial"` with `cx cy r`, all in parts of the shape's box. The stage has a `background` paint.

**Motion without code:** `"animate": { "rotation": { "from": 0, "to": 360, "duration": 4000, "repeat": true, "ease": "linear" } }` moves any number of a node (also `yoyo`, `delay`, and a number for `repeat`; eases: linear ease-in ease-out ease-in-out bounce elastic).

## Shaders

`code` is what you would write on Shadertoy: `void mainImage(out vec4 fragColor, in vec2 fragCoord)` with `iTime`, `iResolution`, `iMouse`, and `texture(iChannel0, uv)` for what lies under the node. The origin is the bottom left of the node, which cannot be turned or mirrored. The pointer hits it, and by the box round it, as every shape but a circle. `fragColor.a` says how much it covers. Each name in `values` is a float you can use in the code and change at any time without a delay.

## The look

Neon on very dark purple: purple `#a870ff`, blue `#00b0ff`, hot pink `#ff5e87`, ink `#f1eaff`, on `#0d0718`. Amber `#ffb020`, green `#2ee6a0` and red `#ff3b4e` only mean waiting, done and failed.

## Trying it without a screen

`play test run python3 app.py` reads commands from standard input: `wait MS` lets time pass (at once, by a clock of its own), `click AT`, `down AT`, `move AT`, `up AT`, `drag AT AT`, `wheel AT 1`, `key K`, `tree` (prints every node), `shot FILE.png`. AT is an id or a place on the stage such as `400,300`. It prints events, what you log, and everything that is `wrong`, and ends with 0 if nothing was. On the screen a mistake stands over the picture.
