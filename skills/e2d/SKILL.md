---
name: e2d
description: Build something to see and touch in a terminal pane with e2d, a 2D engine for a terminal pane on a Mac - a dashboard, a live view of data, a chart, a small tool with keys and mouse, a game. Use when the user wants a visual or interactive view in the terminal or in a ph pane, also when they do not name e2d. Not for plain text output, and not for a page in a browser.
---

# Build with e2d

One JavaScript file is one application. `$E2D app.js WORDS` runs it in the pane, with the words in `args`.

```sh
E2D=/path/of/phantom-engine/tmp/target/release/e2d
```

The path is that of the clone of https://github.com/axsaucedo/phantom-engine on this machine: the folder two above the real place of this file. If the program is missing, run `make build` in that folder.

## 1. Decide what is seen first

Write one sentence: who looks at it, and what they must see in the first second. Everything else steps back behind that.

## 2. Read the page

Run `$E2D page` and read all of it. It has every shape, event and command. A field that is not on it is refused, so do not guess.

The stage is as large as the pane. Place everything from `stage.width` and `stage.height`, in one function that you call at the start and on `resize`.

## 3. Look at the look

Open `docs/pictures/dashboard.png` in that folder. Yours has to stand beside it: dark glass, thin neon rims, a glow only round what matters, quiet things that step back.

Finished components come with the engine and have that look. Take them before you draw a part yourself:

- Buttons, text fields, lists, tables, menus, dialogs, panels: `load("ui.js")`. Read `lib/ui.md` in that folder first.
- Things that belong together, with a state each, such as sessions, jobs or services: `load("ui.js"); load("map.js")`. It has cards, links with lights, an orb and boards. Read `lib/map.md` too.

For a chart or a picture of your own there are plain cards that hold any shape:

```js
load("widgets.js");
const a = stage.add(card([text({ text: "parser", fontSize: 26 }), text({ text: "Reads the report", fontSize: 21 })], { state: "working", w: 300, x: 60, y: 60 }));
const b = stage.add(card([row([sign("blocked"), text({ text: "ledger", fontSize: 26 })])], { state: "blocked", w: 300, x: 520, y: 60 }));
stage.add(link(a, b, stage, { state: "blocked" }));
```

A state is `working`, `blocked`, `done`, `error` or `idle`. `working` has a light that runs for ever, which costs: leave the state out where nothing has to move. `NEON` is the paint of the rim, for shapes of your own: `stroke: NEON`.

## 4. Make data that hurts

Make files with nothing in them, one thing, the usual amount and far too much, with very long names, an emoji, Arabic, and one that is cut off in the middle. Never put real data of the user into the repository.

## 5. Build in small steps

After each step:

1. Run `$E2D look app.js` and open the picture that it writes. Repair each `wrong:` line. Repair each `hint:`, or know why it stays.
2. Compare the picture with your sentence of step 1. If something else is seen first, change size, light or place.
3. Try each new key and click: `printf '%s\n' 'wait 300' 'click ID' 'wait 300' 'shot a.png' | $E2D --in FOLDER test app.js WORDS`. FOLDER is a new one with a copy of the data in it, since tests change files. For a file that grows, prepare a longer one and use `copy`.
4. If something does not happen, ask before you change code: a line `js EXPRESSION` in the test answers from inside the running script.

## 6. Keep what you tried

Beside the file write `app.test` with `expect` lines, so that `$E2D --in FOLDER test app.js WORDS < app.test` ends with 0, and a short `README.md` with the command in full paths and the keys.

## 7. Check before you say that it is done

Say in your answer which of these you ran:

- `app.test` ends with 0, and `look` has no `wrong:`.
- You have looked at it at 60x41, 100x31 and 211x61, and with each file of step 4.
- A key does what the mouse does, and `q` ends it.
- `expect rest` holds while nothing happens. What moves all the time costs the terminal a quarter of a core.

## 8. Let another agent break it

Start one with the folder and this task alone: "Find what is really wrong for somebody who uses this. Bring data of your own. Mend nothing." Repair what it finds, each with a line in `app.test`. If you cannot start one, say that nobody but you has tried it.

Then give the user the command, one sentence on what to look at first, and leave to them whether it looks and feels right.
