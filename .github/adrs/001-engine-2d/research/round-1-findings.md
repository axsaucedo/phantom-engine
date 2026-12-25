# Round 1: what held and what broke

All five spikes run, on 2026-12-25, with no download. The short answer: **a smooth, sharp neon canvas in a ph pane works today, by sending one whole picture a frame.** What you alone can judge is whether it looks and feels right.

Try them in a ph pane, best with the pane as large as the window. Every one ends with `q`.

```sh
make -C engine-2d spike S=feel
make -C engine-2d spike S=agents
make -C engine-2d spike S=agents A=fake
make -C engine-2d spike S=vector
make -C engine-2d spike S=ways
make -C engine-2d spike S=mouse
```

## How it is measured

`shared/measure.py` starts a ph of its own, plays Ghostty, drags the mouse 60 times a second and waits for the frame that shows it. The pane is as large as a whole tab of yours: 147 by 47 cells, 2352 by 1518 pixels of picture. The time runs from the mouse entering ph to the frame leaving ph. **What Ghostty adds to draw it is not measured.** The machine was at a load of 8 to 16 on 10 cores.

## 1. Ways to draw

| Way | Frames a second, 60 asked | Mouse to frame, 95% under | Processor, of one core | Look |
|---|---|---|---|---|
| 1 text cells | 60 | 1 ms, 1 | 1% | jumps by whole cells, no glow |
| 2 one whole picture | 60 | 13 ms, 14 | 110% | smooth, sharp, glows |
| 3 picture with real text in it | 60 | 13 ms, 14 | 108% | the names jump by cells while their box glides |
| 4 only the parts that changed | 60 | 14 ms, 16 | 118% | as 2 |

**Way 2 wins.** Letters drawn into the picture at true pixels look sharp, so real text buys nothing, and it cannot lie over a picture in ph. Sending parts saves nothing here, because drawing is what costs. In a pane a quarter as large the canvas of spike 4 takes 6 ms and 46%.

**One thing nearly went wrong.** Writing whole pictures to files the usual way put about 800 MB/s on the disk, by `iostat`. That would wear an SSD out. Writing through a memory map of the same file brings it down to what the machine writes anyway, also over 75 seconds, and sending from 3 ms to 0.4 ms. The 3D renderer sends pictures by file as well and should be looked at.

## 2. The mouse

ph passes on more than the 3D renderer's notes say. Press, release, drag, the wheel up, down and sideways, and ctrl all arrive, **in pixels**. The pane can ask for the size of a cell and gets it (16 by 33 in the test).

Two things are missing, both now in `PH-FEEDBACK.md`:

- **No hover.** ph does not ask the terminal for motion without a button, so nothing can light up under the pointer.
- **A drag that leaves the pane is lost,** with its release. The program thinks the button is still down. The spike lets go at the next press.

## 3. Vector pictures

The parts of SVG that these pictures need are few: paths, strokes with round ends and dashes, fills, linear gradients, text as shapes, and move and scale. Dashes with a moving start make most of the animation: lines that draw themselves, lights that run round a card.

**Glow is what SVG does badly.** Its way is a blur at true size.

| Glow, at 2352x1518 | Whole picture |
|---|---|
| none | 13 ms |
| drawn four times smaller, blurred, laid under | 17 ms |
| nine wide faint strokes | 96 ms |
| a blur at true size, as an SVG filter does | 65 ms for the blur alone |

So the small blur costs 4 ms, however much glows, and in still pictures it looks smoother than the strokes. Press `g` in the spike to compare. 60 a second fits at full size, but only just.

## 4. Feel

Boxes, ground and zoom move with the pointer and settle in 200 ms. Full size runs at 60 a second, 17 ms from mouse to frame, 95% under 24. Try both: `w` makes the wheel pan instead of zoom, `g` snaps to the points.

## 5. The agents map

It reads `ph ls --json` once a second and changes nothing. A card says the name, the program, the state by colour and by shape, and what the agent says. Lines say who opened whom, and small lights run to those that work. At the right is who waits for you, longest first. A drag runs at 57 a second, 28 ms from mouse to frame.

**What always moves costs all the time.** With lights running 20 times a second, as ph has it, the map takes about 60% of a core at full size. It rests after 2 minutes with nothing new. This is the weakest point. Drawing only the small part round the lights would cut it, and is not tried.

## What a fresh worker found when it tried to break this

- **The numbers hold.** It read the pictures themselves: 600 mouse moves gave 600 pictures, 13 ms in the middle, and each showed the right place. With 120 moves a second it was slower, 68 pictures a second and 22 ms.
- **The canvas slipped in the middle of a zoom,** by up to 745 pixels. The map crashed when an agent went away while a card was held. One key made a spike deaf. All are fixed, and its own scripts now pass.
- **A terminal that falls far behind can show a torn picture.** We write 8 files in turn, so a file is written again after 130 ms. A reader up to 120 ms late is always clean. Nothing tells us that the terminal is behind. Whether Ghostty ever is, only a look at it says: if you see a tear, tell me.
- **Emoji and Japanese are not drawn,** since the spikes read one font. Names and messages of agents can have them, so the engine needs a second font to fall back on.

Its report is in `tmp/report-break-round-1.md`.

## What was not checked

How it looks and feels in your Ghostty. What Ghostty needs to draw it. SVG files, which need `resvg`. sembl, which waits for your word. Any terminal but the one that the test plays.

## Another round?

Not before the decisions. `vello_cpu` is not needed for this: `tiny-skia` holds 60 a second. The open cost, the lights, is better answered while building.
