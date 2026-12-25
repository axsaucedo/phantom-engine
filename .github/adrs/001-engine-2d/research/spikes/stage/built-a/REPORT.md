# Report

All three applications work in the test mode, with two compromises (see "both"). I never saw them in a real terminal.

## What did not work the first time
- `graph.json` ran at once. The error step was 12 px too high: an empty box still costs a default `gap` of 12. My mistake, but the page never gives the default.
- `board.json` failed. The task gives the scene and its data the same file name. I put `columns` beside `data` and pointed `data` at the file itself. The program refuses other keys. Now the data is inside the scene, under `data`. A reader finds `data.columns`, no longer `columns`. The task's fault.
- `both.json` failed. I guessed that `data` takes a list of files. It takes one. The page's limit.
- Drops landed in the wrong place, silently. My column was `flow: right` (a spacer for the least height), and `index` is then counted along x. The page does not say that it follows the flow. This cost the most time.
- `quiet` on a column also dimmed its cards and titles. The page says only "draws a box paler".

## Messages
- Good: `a scene file has data, widgets and show, and not "columns"`. `"data" is an object, or the name of a file with one`. `"live" must be true or false, and is ...`.
- Good: `{steps}: there is no "steps". There is:`, but the list after it was empty in my probes.
- Misleading: `click lint` did the click (event for `lint-card`, file changed) and then said `lint hears nothing of it` and ended with 1. The clickable part is a child with another id.
- Misleading: `drag c1 c1` answers with a sentence about clicks.
- Missing: nothing warns that a fixed `h` is too small. The cards spill out and drops there hit nothing.

## Guessed
- Right: an `each` as the `show` of an `each`; a widget sees the `s` and `s_n` of its caller; `index` does not count the dragged card; an empty box works as a spacer.
- Right: a drop on nothing still sends `drop`, with `on` null. `move.py` ignores it.
- Wrong: links lay out a graph only by its direct children. With the ids one box deeper, the graph became one column without a word.
- Open: exactly on the middle of a card, a drop in a `free` column goes before or after it without a pattern I can see. All 8 drops I tried away from a tie were right.

## Wished for on the page
A least height (`min_h`). Several data files. Widgets from another file. `live` and `click` from a condition. The defaults of `gap` and `pad`. What `index` is measured along. That a box with `state` is drawn as a card even without `card`.

## Awkward
- `live` and `click` depend on the state, so a step is three nearly equal cards in a box that carries the id. There is no "and", so "neither working nor error" is an `if` in an `if`. Links are written twice for the same reason.
- "At least 500 high" needs a `free` box with an invisible 1 x 500 box in it.
- Links to `ship` run behind `unit`, so `docs` seems to lead to `unit`. I found no way to change that; `align` did nothing visible.

## Both
Nesting was easy: a box with `scope` and `use: graph` under the title, and dragging, clicking and links worked at once. Reuse was not: all widgets are copied from the two files. The step ids are `graph/lint` and so on.
One data file was the real obstacle. `steps.json` now also holds a copy of `columns`, and `move.py` writes both files. If another program writes `steps.json` without `columns`, `both.json` breaks. If one edits `board.json`, `both.json` does not see it until the next drag.

I ran stage 77 times, most of them to understand `index`.
