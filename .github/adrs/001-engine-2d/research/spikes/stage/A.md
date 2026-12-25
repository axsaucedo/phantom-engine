# stage: an application as a scene file

You write one JSON file that says what there is to see and where the values come from. `stage scene FILE.json` shows it, and shows it anew whenever the file or its data changes.

```json
{
  "data": "services.json",
  "widgets": {
    "service": {"id": "{s.name}", "card": true, "w": 420, "state": "{s.state}", "click": true,
      "on": {"click": {"set": "services.{s_n}.state", "to": "working"}},
      "children": [
        {"kind": "text", "text": "{s.name}", "bold": true, "w": 380},
        {"kind": "text", "text": "{s.load} of {limit}", "color": "dim", "if": "s.state != 'idle'"}
      ]}
  },
  "show": {"gap": 24, "children": [
    {"kind": "text", "text": "Services", "size": 32, "bold": true},
    {"each": "services", "as": "s", "show": {"use": "service"}}
  ]}
}
```

with `services.json` beside it: `{"limit": 100, "services": [{"name": "mail", "state": "done", "load": 12}]}`

- `data`: a file beside this one, or the object itself. `{a.b.0.c}` in any text is that value. A text that is only `{a}` keeps its type, so `"value": "{step.part}"` is a number.
- `{"each": "LIST", "as": "x", "show": PART}` repeats a part. `{x}` is the one, `{x_n}` its number from 0. An `"if"` beside it chooses which.
- `"if": "a.b == 'text'"` on any part, also `!=`, or only `a.b` for there and not false. Nothing else can be reckoned: put it in the data.
- `widgets`: parts with a name. `{"use": "NAME", "with": {"x": "{y}"}}` puts one anywhere and gives it values.
- `on`: what an event does, on a part with an id. `click`, or `drop` on the part that is **dragged**. `{"set": "PATH", "to": VALUE}` writes to the data file; `{"run": ["./move.py", "{id}", "{on}", "{index}"]}` starts a program in this folder, which may change the data file in any way. `{id}` is the part, `{on}` where it was dropped, `{index}` before how many of the draggable parts there.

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

`stage test scene FILE.json` reads commands from standard input and uses the same hand as a person: `click ID`, `drag ID ID` (lets go in the middle of the second), `key K`, `wait MS`, `drag ID nothing`, `tree` (prints every part with place and size), `shot FILE.png` (a picture). It prints events and everything that is `wrong`, and ends with 0 if nothing was. On the screen a mistake stands over the last good scene.
