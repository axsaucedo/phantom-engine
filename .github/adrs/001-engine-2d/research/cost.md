# How little can a live canvas cost?

Measured on 2026-12-25 on an M1 Max, at 2352 by 1518 pixels, in a ph of our own. The machine was at a load of 8 to 15 on 10 cores.

## The answer

**Every goal for our own program is met.** At rest it costs nothing that can be measured and sends no picture. Lights 20 times a second cost 13% of a core, and round 1's way 50%. Dragging a card with the lights on costs 42 to 44%, and round 1's way 164%. From the mouse to the frame it is 9 ms, 95% under 14.

**The goal of 5 KB a frame to the terminal is missed by six times, and only ph can change that.** It is 31 KB with one whole picture, and 43 to 48 KB with many small ones. With one small change in ph it would be 4.7 to 4.9 KB, by my sums.

**What I would build: draw only what changed, and still send the whole picture** (way 3). It costs us about 1 point more than sending the parts, costs ph's daemon a little less, and writes the least to the terminal. What Ghostty pays for a whole picture against parts is not measured, and could turn this round.

## The numbers

Median of 3 turns of 4 seconds. Processor in percent of one core. "Drag" has the lights on, 60 mouse moves a second.

| | Way | Our program | ph's daemon | ph's client | Frames a second | Pictures a second | KB a frame | KB a second | Mouse to frame, 95% under |
|---|---|---|---|---|---|---|---|---|---|
| Rest | all four | 0.0 | 0.1 | 0.0 | 0 | 0 | 0 | 0 | |
| Lights | 1, code of round 1 | 50 | 4.7 | 0.3 | 20 | 20 | 31 | 621 | |
| | 1, faster light | 30 | 4.6 | 0.3 | 20 | 20 | 31 | 627 | |
| | 2, parts | 12.8 | 5.0 | 0.4 | 20 | 926 | 43 | 868 | |
| | 3, drawn as 2, sent as 1 | 13.4 | 4.6 | 0.3 | 20 | 20 | 31 | 622 | |
| Drag | 1, code of round 1 | 164 | 15.8 | 1.1 | 56 | 56 | 31 | 1,752 | 28 ms, 36 |
| | 1, faster light | 106 | 17.3 | 1.1 | 60 | 60 | 31 | 1,874 | 18 ms, 19 |
| | 2, parts | 42 | 19.0 | 1.5 | 60 | 2,620 | 48 | 2,872 | 9 ms, 14 |
| | 3, drawn as 2, sent as 1 | 44 | 17.3 | 1.1 | 60 | 60 | 31 | 1,875 | 9 ms, 14 |

The highest single turn with lights was 15.0% for way 2 and 15.9% for way 3, so the goal of 15% holds in the median and not with room to spare. A drag with the lights off costs 34 and 36%.

## Where the savings come from

- **Draw only the tiles that change:** 28% of the picture with lights, 27% in a drag. Light reaches 56 pixels past its line, so four small lights still touch 45 tiles of 176.
- **Lay the light in whole rows.** This helps the full picture as well: 50 to 30%.
- **Keep what stands still as pixels.** Letters and edges were half of the rest.
- Making the list of 114 items takes 0.26 ms a frame and cloning it 0.02, so cloning paths is no cost worth a thought.

**More pictures cost ph more, but slowly.** With lights the daemon takes 4.6% for 1 picture a frame, 5.0% for 46 and 13% for 164. Very small tiles save us nothing and cost ph three times as much, so a tile has 14 by 3 cells.

## Why 31 KB leave ph, and what ph would have to change

We send about 300 bytes. ph gives every picture that comes in a new number of its own, also when it has the number of the one before (`command` in `src/pictures.rs`). That number is the colour of all its 6,762 placeholder cells, so all rows differ, and `draw::diff` writes a row whole if one cell in it differs, 4 bytes a cell. Smaller pictures do not help: lights and drags touch 37 to 46 of the 46 rows, and each piece of a row adds its colour and marks. I found nothing on our side that avoids it.

Either of these would do. Both sizes are worked out from the bytes that were recorded, and neither was built.

1. **Write the cells of a picture as a repeat.** In `draw::diff`, where `pictures::follows` says that a cell only goes on from the one before, count such cells and write one `ESC [ n b`. ph's own file view does this towards ph since `6c3ef1db`. One whole picture: 31 to 4.7 KB with lights and 4.9 in a drag. Parts: 43 to 27. To try first: whether Ghostty repeats a placeholder as it should.
2. **Keep the number** when a program sends a picture again with the same number and size. No cell changes then: about 0.2 KB for one picture, 8.7 for parts, since each part names its file. To try first: whether Ghostty then shows the new picture at once and never a gap. The new number may be there for that reason.

The first is the smaller change and enough for the goal.

## What carries over from phactory

- Cost is pictures times the price of one, so send none at rest. Holds: 0.0%.
- Slow lights at 20 a second, and only what the hand moves at 60. Holds: while a card is dragged the lights keep their own pace.
- What is the same for many pixels is worked out once. Holds: light is stretched once for four rows.
- What always stays the same should leave early. Holds, as tiles and kept pixels.
- Rest a minute after his last act, 5 seconds on battery. Should be copied. The spike rests by a key only.
- A terminal that is behind gets one fresh frame and no queue. ph does it for its client. We are not told when that happens.
- Compare builds in turns in one run. Holds: one turn of three was a quarter dearer for all ways alike.

What does not:

- "Drawing a part of the window saves nothing." True of a shader in Ghostty. We draw our own pixels, so for us it is the largest saving.
- Leaner shader, the gate for text, the clock of the palette: they are about Ghostty's GPU and its shader, and we have none.
- The night's soak says that ph's daemon neither leaks nor hangs. It had no pictures in it, so it says nothing about 60 a second for hours.

## How it was measured

`cost/measure.py` starts one ph of its own, plays Ghostty and runs each way in turns, each time from a fresh start. The first row of each group is the same scene built with the drawing code from before this spike. "cost check" draws 180 frames with a card dragged over others, things that come and go, and lights. What the parts make together is at most 1 of 255 off from the whole picture. A check against the code from before was needed too: it found six empty rows that both new ways shared.

```sh
make -C .github/worktrees/cost spike S=cost
make -C .github/worktrees/cost spike S=cost A=check
```

## What was not measured

- **Ghostty's own share, an open line.** No window was allowed. It has to copy 14 MB for a whole picture and about 4 for the parts, and that may decide between ways 2 and 3.
- Drift of the colours, the field of points, pan and zoom. Each changes every pixel, so each frame costs what way 1 costs: about 30% at 20 a second.
- How it looks and feels. Only the owner can say.
- A run of hours, and a scene with more than 12 cards.
