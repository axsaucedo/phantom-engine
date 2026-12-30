# ui.js: components for user interfaces

They look finished by themselves, they have all their states, and they share one owner of the keys. You write what is there, and never a colour, a size or a place inside them. This works as it stands:

```js
load("ui.js");
const name = ui.field({ label: "Name", value: "Hanna" });
const save = ui.button("Save", { main: true, does: () => ui.dialog({ title: "Saved", text: name.value }) });
ui.app(ui.column([name, save], { pad: 20 }));
```

`ui.app(part)` fills the pane with it, now and whenever the pane changes. All of it at work: `apps/ui/ui.js`.

## Layout

| | |
|---|---|
| `ui.row([parts], opts)`, `ui.column([parts], opts)` | beside or below each other |
| `ui.panel([parts], { title })` | a column with a ground and an edge. In a row it fills the height |
| `ui.space({ onSize(w, h) })` | a place for what you draw yourself, such as a canvas. `space.add(node)`, and 0, 0 is its corner. `onSize` comes once at the start and then for each other size. It cuts off what is outside, and `space.on("click", f)` hears its empty ground too. Without anything in it, it pushes the parts beside it apart |

**What can be larger is:** a list and a space take what is left both ways, a field takes the width, and buttons and labels are as large as they need. In a column a label wraps. In a row it is one line, gives way first when there is no room, and ends with an ellipsis. Every part takes `width` and `height` in pixels, or `grow: 1` to share what is left. A row, column or panel also takes `gap` and `pad`, and a row `align` (0 top, 0.5 middle, 1 bottom, which it is by itself).

`box.show([parts])` puts other parts into a row, column or panel, such as other fields for another thing that was chosen. After `part.visible = false` call `ui.layout()`.

## Components

Each takes `id` (for tests), `off: true` (not usable), `style` and the options of layout. What is named under "later" can be read and set at any time, and the picture follows.

| | options | later |
|---|---|---|
| `ui.label(text, …)` | `dim`, `bold`, `mono` for letters of one width | `value` |
| `ui.button(text, …)`, or `ui.button(text, f)` | `does(button)`, `key: "s"` is shown on it and works, `main` for the one that matters, `chosen` for one of several | `value` `chosen` `off` |
| `ui.field(…)` | `label`, `value`, `hint` in an empty one, `onChange(value)` at each change by the hand or the keys, `onEnter(value)`, `onLeave(value)`. Enter does not leave the field: say `onEnter: () => ui.focus(null)` for that, and `onLeave` follows | `value` `off`, `all()` marks all |
| `ui.list(…)` | `items` (texts, or objects with `of: item => text`), `columns: ["name", { name: "days", width: 70, align: "right", of: item => text }]` makes it a table, `at`, `empty` is said when there is nothing, `onSelect(item, i)`, `onChoose(item, i)` for a double click or Enter | `items` `at` (-1 is none) `value` (the item) `off` |
| `ui.bar({ File: [items], Edit: () => [items] })` | a function is asked again each time | |
| `ui.menu([items], place)` | opens at `{ x, y }` of the stage, such as an event, or under a component | `close()` |
| `ui.dialog({ title, text, body: [parts], buttons: { Save: f, Cancel: null } })` | Enter is the first button. One whose function gives back `false` leaves it open. `width` is 560. `onClose()` comes however it is closed, also by Escape. Its ids are free for the next dialog at once | `close()` |

An item of a menu is `"-"` or `{ text, does, key, off, chosen }`. Keys of a bar work without opening it. In a test `click menu-file` opens File and `click item-save-as` takes Save as: small letters, and `-` for all else. A row of a list has no such name: `texts` says its id, such as `n47`, and `click n47` takes it. After you have changed an object in a list, say `list.items = list.items`.

## Keys and the hand

- **One component has the keys.** A click gives them to a field or a list, Tab and Shift+Tab go on to any component, `ui.focus(part)` gives them by hand and `ui.focus(null)` takes them. Escape closes the dialog or menu on top, or else leaves the field.
- **Your own keys** go here and not into `on("key")`, which also hears what is typed into a field: `ui.keys({ Delete: remove, ArrowLeft: e => move(-1), "Shift+ArrowLeft": e => move(-10), "Ctrl+Z": undo, paste: e => put(e.text) })`. Ctrl with C, H, I or M does not reach you: the terminal has other uses for them. They come only when no component wants them and no dialog or menu is open. Where you do listen to `on("key")` or `on("click")`, `ui.open` says whether a dialog or menu is open, and still does for the key that closes it.
- A field has a cursor, Shift with arrows or the hand to mark, ctrl-a, ctrl-z, ctrl-y and paste. Up and down in it move the list that stands in the same rows and columns, as in a search, if there is just one. ctrl-c ends the application.
- `ui.inside(node, e)` gives `{ x, y }` of an event as seen from a node, also in a group that is moved or scaled.
- **To write in place** put a field into a space or a group in it: `space.add(f); f.x = 80; f.y = 20; f.place(200, 46); ui.focus(f)`, and take it away in `onLeave`: `f.remove()`.

## The look

`ui.theme` holds all of it: `main` (purple), `hot` (the cursor), `ink`, `dim`, `fill`, `line`, `ground`, `glass` (two colours, above and below, of a panel), `tone` (none; one colour with alpha, such as `"#a870ff14"`, makes the sessions of `map.js` a tone over the terminal's ground, for a stage whose `background` is not solid), `size` (24, of the letters, and all heights follow), `radius`, `gap`, and `zoom` (1), which makes all of it larger as if it were held nearer. The rim of panels, menus, dialogs, the main button and the focus runs from blue over pink to purple and follows `main`; `rim: [three colours]` sets it by hand. Colours are written `#rrggbb`. Set it before you make the first component, or call `ui.layout()` after it. `style` takes the same names for one component:

```js
ui.theme.main = "#00b0ff";
ui.button("Remove", { style: { main: "#ff5e87" }, does: remove });
```

`show: "rest"`, `"hover"`, `"pressed"` or `"focus"` shows a component in that state, standing still and hearing nothing, for a page such as `apps/gallery/gallery.js`. A dialog takes it too, and `ui.menu([items], { show: "hover" })` gives a menu as a part.

There is no right click and no copy yet. The parts of a map of sessions, such as cards and links, are in `map.md` beside this file.
