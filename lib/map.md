# map.js: the parts of a map of sessions

Cards of glass, links, an orb, boards and signs. Each is one node. You place it by its `x` and `y`, and what you change later glides in 200 ms. Two sessions and their link:

```js
load("ui.js"); load("map.js");
const shop = ui.session({ name: "shop", state: "working", says: "Counts the stock", x: 60, y: 200 });
const basket = ui.session({ name: "basket", state: "blocked", age: 47, says: "May I drop the old table?", x: 600, y: 80 });
stage.add(ui.link(shop, basket, { state: "blocked" }), shop, basket);
```

To see all of it: `make gallery`.

**States** are the same everywhere: `working`, `blocked` (waits for you), `asking` (waits for you and works on), `error`, `done` and `idle`, which is also what an unknown one looks like. An **age** is a number of minutes, or a text of your own.

| | options | later |
|---|---|---|
| `ui.session({ … })` | `name`, `state`, `says`, `age`, `children` (its helpers as small dots: states, or objects with a `state`), `size`: `"line"`, `"card"` with one line of words, or `"large"` with all of them, `lines` for at most so many lines of words in a large one, `onChoose(session)`, `does(session)`, `chosen` | `name` `state` `says` `age` `helpers` (the children: a node has children of its own) `size` `lines` `chosen` |
| `ui.link(from, to, { state })` | between sessions, boards and orbs. It follows both ends, also on a glide and in the hand | `state` |
| `ui.orb({ state, says, waits })` | `size` is 420, with its light. `waits: 3` puts three amber lights round it | `state` `says` `waits` |
| `ui.board({ title, items, onChoose(item) })` | items are `{ name, state, age, says, parent }`, and `parent` is the name of who started it | `title` `items` |
| `ui.mark(state)` | the sign alone. `size` is 26 | `state` |
| `ui.waits(age)` | the amber sign with the age | `age` |
| `ui.counts({ blocked: 4, done: 2 })` | the signs with their numbers. What is 0 is left out | `value` |

All take `id`, `x`, `y`, `width`, `height`, `style` and `show` as in `ui.md`, and also stand in its rows and columns. Several at once: `basket.set({ state: "done", says: "All is well", age: undefined })`. To move one: `basket.to({ x: 400, y: 300 })`. How large one is: `basket.w` and `basket.h`, which are the new size at once.

- **Links** go into the same group as their ends and before them, so that they lie below. `link.remove()` also makes the ends forget it. To an end that stands below and not to the right, a link leaves at the foot and turns in, as in a list.
- **The hand and the keys:** with `onChoose` a click chooses a session, and those beside it in the group are not chosen any more. `does` comes with a second click or Enter, or with the first click if there is no `onChoose`. Tab goes from one to the next. In a board the arrows go from line to line. Without either function a part hears nothing.

## What moves costs

Who works has a ring that turns all the time, and a map with 13 of them takes about 6 percent of a core. All else moves once when it changes and then rests in its colour: the sign of another state turns in by itself. When something has happened, call `pulse()`: the light round a session swells and settles, small lights run along a link, or the orb turns, for about a second and a half. `alive: true`, also later, lets it run for ever, which takes about a quarter of a processor core.
