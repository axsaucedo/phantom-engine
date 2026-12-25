# Round 2: findings

2026-12-25. The question was whether agents can build with this engine, how little it can cost, and how it joins the always-on tab. A fresh worker then tried to break it, and most of what it found is mended. Everything here ran on this Mac, in test mode or in a ph of our own. No Ghostty window was opened. Nobody has judged the look or the feel yet.

## In short

1. **An agent should write a program that prints the scene.** Three fresh workers got a page of documentation and no code. With this way, everything passed my checks, and one widget went into another without special code.
2. **The cost goals are met, but for lights and for the bytes that ph sends on.** An application costs 0.1% of a core at rest and 45% while a card is dragged. Moving lights cost 20%, and the goal was 15%.
3. **The smallest version of the tab works** in a ph of our own: the map beside an agent's pane, and the agent changes the picture while it runs.

## 1. What an agent writes

Both ways ran on one runtime, `stage`, with the same parts: box, text, bar, sign, path and link. The task was a build graph from a file, a board with cards to drag, and then the graph inside a card of the board. I wrote the checks before the workers began.

| | A: a scene file | B: a program that prints scenes |
|---|---|---|
| First version, before the first run | graph right, the other two failed | all worked, but a card dropped in its own column landed first |
| Last version | all checks pass | all checks pass |
| Runs of `stage` until content | 77 | 16 |
| Lines the worker wrote | 569 | 171 |
| Graph inside the card | copies of all widgets and of the data | 22 lines that use the other two files |

It is one run of each, by the same model, so it shows where a way hurts and proves no rate. One failure of A was the fault of my task, which gave the scene and its data the same file name. Two were not: a scene file has one data file, and it cannot say "neither working nor failed" without an `if` in an `if`. A grows into a small language of its own, and B borrows one that agents know.

**Then a smaller model got the mended page,** and built something new: questions from agents, answered with a click. Its first version worked, after 71 lines and before it had run the program once. I checked that myself.

**The map on this interface is 42 lines, and the engine under it about 2300.** In Rust it is 538, though that one also has logos, dragging, details and a list of who waits.

What we learned from their reports, and mended:

- Where a dropped card lands was counted along the wrong box. My own check missed it at first, because it believed the program. It now goes by where the cards stood.
- A button inside a card stopped the card from being dragged. Now a press that moves drags the card, and one that does not is a click.
- Boxes grow with what is in them. A program can ask to be told the time, so following a file needs no thread.

Still open: a link that skips a column runs behind the card between. Two workers complained, and it shows in the picture. Text does not wrap. Both belong in the engine, since an application cannot mend them.

## 2. What it costs

The full table, and what carries over from phactory, is in [cost.md](cost.md). At 2352 by 1518 pixels, in percent of one core, the middle of 3 turns:

| | Round 1 | The drawing alone | An application on `stage` | Goal |
|---|---|---|---|---|
| At rest | no pictures, 0.0 | no pictures, 0.0 | no pictures, 0.1 | under 1 |
| Lights, 20 a second | 50 | 13 | 20 | under 15 |
| Dragging, 60 a second | 164 | 44 | 45 | under 80 |
| Mouse to frame, 95% under | 36 ms | 14 ms | 16 ms | 20 ms |
| To the terminal, a frame | 31 KB | 31 KB | 31 KB | under 5 KB |
| ph's daemon, lights and drag | 5 and 16 | 5 and 17 | 5 and 17 | |

The first two columns draw one scene and the third another of the same size, with turning signs as well, so the 20 is not all the price of the interface.

- **Draw only what changed, and send the whole picture.** Sending only the parts saves us 1 point, costs ph a little more and makes more bytes. Ghostty may see it the other way round.
- **The 31 KB can only be mended in ph.** It gives each picture a new number, and that number is the colour of every cell. Written as a repeat it would be about 5 KB. That is worked out, not built.
- Pan, zoom and drifting colours change every pixel, so they still cost what a full picture does, about 30% at 20 a second.

**Not measured: what Ghostty itself spends.** That needs a window of our own.

## 3. The tab that is always on

ph's own research now says that the session is an ordinary agent with a fixed place, that it reads files and asks for what is running, and that it sees reports and not steps. That fits: the agent answers in words, and an application beside it shows the state of things and takes clicks.

**Tried:** two panes in one tab, a made-up agent and the map. A new state of the agent is on the map after 1.3 s at most, since the map asks once a second. The agent edits the program from its own pane, and the picture follows within half a second. So the agent needs no new command to change what you see. It writes a file.

What it needs from ph, most useful first:

1. **A feed of changes.** ph has a stream (`subscribe`), but it carries the output of every pane as well. One with only the changes of state would end the asking once a second.
2. **Whether anyone looks.** ph does not tell a program that its tab is hidden or that you are idle. So lights in a hidden tab go on for two minutes, for nobody.
3. **Drags that leave the pane, and hover.** Both are from round 1. The first matters more here, because the pane is only half the window.
4. **The repeat** from part 2.

None of these stops a first version.

## What a fresh worker found

A fresh worker tried to break `stage` for 12 minutes and found a fault in every claim. Its report, with the smallest input for each, is [break-round-2.md](break-round-2.md).

**Mended,** and tried again with its inputs:

- A program that printed without a pause filled the memory, and one that never read its input froze `stage` for good. Now the first is slowed down and the second is reported. The picture goes on in both, and `ctrl-c` works.
- Very large numbers crashed it. Now it says where they are, and that 100,000 is the most.
- A drop was lost when a scene arrived while the hand rested on the target. A card moving to a later column jumped up to 624 pixels first. A held or pressed card could stay in the wrong place.
- Programs were left running after `--watch`, after some signals, and without a terminal.
- A program that prints nothing, or bytes that are no text, is now told so.
- One more turned up while mending: a program that ended normally got a red message over its good scene.

**Still open:**

- Text in Japanese, Arabic, Hebrew, Hindi, Korean and emoji draws nothing, and nothing says so. It needs more fonts.
- 500 cards with all lights on take 72 to 96 ms a frame, where 50 are asked for.
- Drawing only what changed was off by up to 14 of 255 in 10 of 240 random runs, in 1 to 5 numbers of a picture. Nobody can see that, but "at most 1" is not true.
- A program that ends while one it started goes on is not reported.
- In way A, a click that runs a slow command holds up the picture.
- A change of the pane's size was not tried by the worker.

## Run it

In a large ph pane, and `ctrl-c` ends each. They run on copies in `tmp/apps`.

```sh
make -C engine-2d spike-app A=both
make -C engine-2d spike-app A=ask
make -C engine-2d spike-app A=map
make -C engine-2d spike S=cost
```

Save `tmp/apps/both.py` with a change while it runs, and the picture follows. The page that the workers got is `.github/adrs/001-engine-2d/research/spikes/stage/B.md`.
