# Task

Build three small applications with `stage`, a program that shows live scenes in a terminal. `PAGE.md` beside this file is all there is to know about it. `./stage` is the program. Put everything in `app/`, which holds the data already.

1. `app/graph.json`: a build graph from `steps.json`. One part for each step, with the step's name as its id, its `state`, its name, and how far it is (`part`, 0 to 1). A link from each step to those that need it. What works right now is lit. When another program changes `steps.json`, the picture follows within 2 seconds. A click on a step whose state is `error` sets it to `working`, in `steps.json` and on the screen. A click on any other does nothing.
2. `app/board.json`: a board from `board.json`. The columns stand side by side, with the column's name as its id, each at least 500 high. The cards in them have their `id` as id. A card is dragged to another column, or to another place in its own, and lands before or after the others as it was dropped. `board.json` is changed so that it is still there after a new start. A card dropped on nothing stays.
3. `app/both.json`: the board, with the whole graph inside the card `c2`, under its title. Everything from 1 and 2 still works, and the graph goes along when its card is dragged. Use the graph and the board from 1 and 2 again as far as the page lets you.

The applications are started from inside `app/`, and `app/` may be copied elsewhere. It should look good: a person will look at it.
