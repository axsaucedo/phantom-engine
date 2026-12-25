# Report

stage ran 16 times, always in test mode, on copies of `app/` in `try/`. All three applications work there. I did not see them in a terminal, and saw no motion.

## What did not work the first time
- Cards landed in the wrong place. In its own column a card always came first, even when let go under all others. The index follows the `flow` of the box with `drop`. My column had `flow: right`, for a trick with its height, so stage counted from left to right. The page does not say this. This cost the most: 7 runs.
- The first test hid it. One card landed right because its x was one pixel to the right of the other's middle. The first runs of `board.py` and `both.py` ended with 0 with this fault in them.
- The board was too dark to read. I set `quiet` on the columns, and it also dims every part inside, down to the graph. The page says it "draws a box or link paler". Half the page, half me.
- In the graph the link from docs to ship ran straight behind unit and looked like docs to unit. `flow: graph` does not lead links round parts. I now order the steps so that such a link starts at the edge of its column.
- The first pictures were small in the view. The page gives the size that fills it, I did not follow it.

## Messages of the program
- "docs hears nothing of it. For a click it needs "click" to be true, and no other such part over its middle": clear and right. But a click that should do nothing is then `wrong` and ends with 1, so I cannot test "does nothing" and get 0.
- `drag c3 c3` gives the same words about a click, though I dragged. That misleads.
- Nothing warns about a `drop` box that flows right while its cards stand below each other.
- `tree` is very good. It showed names like `~scene~children[0]`, which I used to drop on nothing. It is long, and I had to filter it.

## What I had to guess
- That `index` is the place to insert at once the dragged card is taken out. Right.
- That draggable parts deeper in the `drop` box count too. Right.
- That `on` is the column when I drop on a card, or on a step inside a card. Right.
- That a part inside a draggable card can be clicked, and that dragging from there moves the card. Right.
- That a box with only `w` and `h` is invisible and takes room. Right.
- That the order of children is their order within a column of `graph`. Right.
- That a scene may be printed without an event before it. Right.
- That standard input ends when stage ends. I leave then. Not checked.

## What I wished the page said
- `index` goes along the `flow` of the box with `drop`. `quiet` dims all that is inside.
- A smallest height or width (`minh`). How to drop on nothing in a test. How to follow a file: the example only waits for input.

## Awkward to write
- "At least 500 high": `h` is fixed, so I put an empty box beside the cards, in a row inside the column.
- Text to the right edge: there is no way to fill or push, so I count widths by hand.
- Waiting for input and a file at once needs a thread and a queue, in `live.py`, which all three share.

## both.py
It took 22 lines. `board.scene` takes parts to put into a card, and `graph.scene()` goes there in a box with `scope`. Events that begin with `build/` go to the graph without that prefix, the rest to the board. Nothing in stage stood in the way. Taking the prefix off is my work each time. Cards beside the wide one stay narrow, since a card cannot fill its column.
