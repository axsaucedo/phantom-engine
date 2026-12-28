# Cheaper motion: what I found, and three decisions for you

27 December 2026. Status: **dropped by the owner on 28 December 2026, after the first decision was built and measured:** [what came out](../learnings/parts-learnings.md). What follows is the proposal as it was before.

**In short: small motion can cost half. Dragging the map cannot be made cheap this way, only cheaper by showing fewer pictures.**

## What costs

Percent of one core, for ph and Ghostty together, on top of a window that stands still. Each is the middle of two turns of 10 seconds in a real Ghostty, behind your windows. The test picture is as large as the right half of a large window.

| Way | Extra | Against today |
|---|---|---|
| **A small thing moves, 20 pictures a second** | | |
| Today: the whole picture each time | 22 | |
| Only the box that changed, a fifteenth of the pane | **10** | **54% less** |
| **All moves, as when you drag** | | |
| Today: 60 pictures a second | 55 | |
| 30 pictures a second | **34** | **38% less** |
| 60 a second at half the sharpness | 42 | 23% less |
| Letters alone move one large picture | 64 | dearer, and it jumps by whole letters. Out |

The numbers of dragging do not hold what e2d itself needs, about 18. The Mac was busy, with a load of 32 to 96, so read them as sizes and not as exact.

## Why it was refused before, and what is new

On 26 December the changed part was sent under the same number, and ph showed pieces of two moments. The new way is the one of the marks that turn: the new box goes first, under a number of its own, and one picture later the letters switch to it.

I let two boxes change together in a real ph, zoomed and hid the pane, and cut the frames in the middle on purpose:

| | Right | Wrong |
|---|---|---|
| The way of 26 December | 1,753 | **19** |
| The new way | 1,632 | **0** |

**One limit:** it holds only if all letters of a switch go out in one piece. When I cut those too, about 2 of 100 frames were wrong while zooming. With large boxes that could happen by itself, so it has to be part of the check.

## The three decisions

1. **Small motion sends only its box.** What changes is found by comparing, and above a third of the pane the whole picture goes as today. It is shown one picture later, 17 to 50 ms, so what your hand holds stays as it is today. *I recommend yes.* It helps cards that open, lights that swell and signs that turn in.
2. **Dragging the map at 30 pictures a second in place of 60.** Two lines, but your hand may feel it. *I recommend that you try both first*, and I decide nothing.
3. **Half the sharpness while something moves.** *I recommend no.* It saves less than 30 pictures a second and looks soft.

## If you say yes to the first

It runs overnight and ends in **review**, not in a merge. The check: the test above with real scenes, no wrong frame in 2,000, the picture is the same to the last pixel as the whole one, and the costs measured again. If one frame is wrong, it is not kept, as last time.

The scripts: [ways.py](../research/spikes/ways.py) for the costs, [moments.py](../research/spikes/moments.py) for the two moments.
