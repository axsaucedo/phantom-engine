# Sending only what changed: built, measured, not worth keeping

28 December 2026. Built on the branch `cheaper-motion`, not merged. **The owner has dropped it.** The branch is kept, with the check `check/parts.py` that is named here.

## The costs

Percent of one core for e2d, ph and Ghostty together, on top of the same window without it. A real Ghostty behind the other windows, 169 by 49 cells, two turns of 10 seconds each, a load of about 5.

| | Before | After |
|---|---|---|
| A small thing moves, 20 pictures a second | 34 | 24 |
| The map, a change every second | 46 | 44 |
| The map, dragged by a hand | 65 | 52 |
| The map, dragged, `--drag 30` | 65 | 47 |

Two turns are few, and single turns lie up to 13 apart. The second row is no difference. The third has no reason in the code, since a hand still sends whole pictures, so it shows how far the numbers wander, and the last row has to be read with that.

The research promised half for a small thing. It left out that e2d itself has to draw and compare the whole picture first, which costs it more than before (3.0 to 5.5).

## The frames

`check/parts.py` compares each frame that is seen with the state drawn whole, to the last pixel. Of 6,566 frames 2 mixed two moments, both while the pane changed its size: a frame that was already on its way is laid out by ph in the new pane. The engine cannot call it back. The proposal says that one wrong frame is enough not to keep it. 6 more showed a picture that was missing or of another size for one frame, which the engine without this does too.

## What is red

`make test` ends with 2, `make lint` with 0.

- **A crash.** In a pane of 1 to 3 cells e2d ends with "the room starts at a page". The picture is drawn into memory of its own first, and small memory does not start at a page.
- **A terminal that is behind** gets 6.7 pictures a second and not 1, since each number of a picture has its own allowance.
- `spin` and `projects` read only the picture with number 1, and one of them demands that a pane never shows two pictures at once. That is what this does by design. I did not change these checks.

Both faults can be mended. I did not go on, since the gain does not pay for them.
