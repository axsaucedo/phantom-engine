# Round 3: findings

2026-12-25. The question was whether this can be a general 2D engine, like three.js in two dimensions, with shaders and effects, and with the widgets as a library on top. Everything here ran on this Mac, in test mode or in a ph of our own. One Ghostty window of our own was open behind yours for the measurement, as you allowed. Nobody has judged the look or the feel yet.

## In short

1. **Yes, and it is smaller than I guessed.** A general engine with real shaders runs in a pane now, as a spike of about 3,200 lines. I had guessed 6,500.
2. **The rich way is also the cheap one.** Drawn by the graphics card, most scenes cost our program 6 to 16% of a core at 55 pictures a second. On the processor they cost up to 139%. One kind stays dear: large shapes that change their form in every frame.
3. **Agents can use it.** Four fresh workers got one page each and built gauges with waves, a storm, a brick game and a living orb. None is a diagram.
4. **Stay with Rust, let Skia draw, and keep our own shaders.** Skia ends the one weak point, shapes that change in every frame, and brings all scripts and SVG. Our shaders run between its drawings on the same card. Its price is weight.
5. **The widgets are a library now,** 80 lines of JavaScript that the engine knows nothing of.

## See it

In a large ph pane. `ctrl-c` ends each, and `q` the last.

```sh
make -C engine-2d spike-play A=orb/orb
make -C engine-2d spike-play A=script/storm
make -C engine-2d spike-play A=script/bricks
make -C engine-2d spike-play A=canvas/panel
make -C engine-2d spike-play A=show/board
make -C engine-2d spike-play A=show/neon F=--neon
make -C engine-2d spike-skia A=waves
```

Change `state` in `tmp/play/orb/mood.json` while the orb runs: `idle`, `working`, `blocked`, `done` or `error`.

## The options, with what we know now

| | What it can show | Lines | Needs | Cost of a scene that moves | Main risk |
|---|---|---|---|---|---|
| **A. Six parts** (round 2) | Boards, graphs, maps, forms | 2,300 | nothing | 20% with lights, 45% in a drag | Each new idea needs a change in the engine |
| **B. General, on the processor** | Any shape, text, glow, sparks, motion. No shaders | about 2,500 | nothing | 50 to 139% | Too dear for a pane that always moves |
| **C. General, on the graphics card, all our own** | The same, with shaders as on Shadertoy, and tens of thousands of sparks | 3,200 | Metal, so a Mac. Nothing to download | **6 to 32%**, but 93% for large shapes that change in every frame | We own the Metal code, about 700 lines. A bad shader can disturb the screen |
| **D. As C, but Skia draws** and our shaders run between | The same, with all scripts, SVG files, clipping and every way of blending | about 3,000, my estimate | Skia: 20 MB fetched once, C++ that others built | **8% for the scenes tried,** also the one that costs C 89% | A program of 12 MB, 110 to 260 MB of memory, and faults in Skia that we cannot mend |
| **T. The terminal's shader** | A light on what is in ph's neon colour, turning while we send nothing | 10 more, on any of them | ph and Ghostty | none for us | One shader for all. It cannot be ours |

Cost is of our program, in percent of one core, at the size of a full tab. The lines of the spikes are counted, without the widgets. A product also needs checks, more fonts and the faults mended, so I expect D to end near 4,000 and C near 4,500. **I recommend D, with T as a present on top.** C is the choice if you want nothing from others in it. The page for agents and all that they wrote stay the same under both. D is tried as a drawer and in how the two take turns, and not yet under the whole engine.

Left out of all: an editor, physics, sound, 3D.

## The five routes to an effect

One scene of 12 cards at a full tab, with eight effects. The whole table is in [effects.md](effects.md).

| | Glow at 30 pictures a second | What it can do | Caveats |
|---|---|---|---|
| **Processor** | 33% of a core | Soft things: glow, blur, plasma, 10,000 sparks | What differs sharply in each pixel is out of reach: melting glass takes 1,246 ms a frame |
| **Card as the last pass** | 25% | Any shader over a picture that the processor drew | The drawing before it stays dear, so it saves little |
| **Everything on the card** | **3%** | The same, and shapes are nearly free | The card is busier, 9% against 5 |
| **Borrowed, with shaders at run time** | Skia: 5 ms a frame with a ripple, half of it processor. Core Image: 4 ms more a frame | Both take the shader as text | Languages of their own. Skia takes 11 of 18 Shadertoy tests, ours 16 |
| **The terminal's shader** | 0 | One light | See below |

**The trick that makes the third work for any shape:** the processor draws a shape once, with its glow, and the card keeps that small picture. After that it only lays it down: moved, turned, grown, faded, or added as light. So there is no shader for each kind of shape. What changes its form in every frame is drawn anew each time. That is why a panel of waves is the dearest of what the workers made.

**The card writes straight into the file that ph reads,** so nothing is copied back.

**What whole applications cost** in a ph of our own at a full tab, the middle of 3 turns at a load of about 20:

| | On the card | On the processor | Pictures a second |
|---|---|---|---|
| The orb | 6% | | 55 |
| The storm | 6.5% | 16% | 56 |
| The brick game | 10% | | 55 |
| Round 2's board with the graph | 13% | 139% | 54 |
| Rings with glow and sparks | 16% | 125% | 55, and 40 |
| A few shapes on the browser's canvas | 32% | 50% | 56 |
| **Gauges with waves** | **93%** | 118% | 54, and 26 |
| At rest | 0.6% | 0.5% | 0 |

The gauges are the weak point. Their waves cross the whole pane and have another form in every frame, so the processor draws and blurs them each time. The cure is Skia, which draws such waves for 8%.

## Build or borrow, and in which language

You approved four downloads, and all are tried. All numbers are in [borrow.md](borrow.md) and [languages.md](languages.md). The two scenes are drawn anew in every frame, at a full tab.

| | Cards, ms a frame | Waves, ms a frame | |
|---|---|---|---|
| **Skia on the graphics card** | **1.6** | **1.7** | Text of all scripts and emoji, SVG, clipping, blending |
| Ours on the processor | 24.5 | 19.9 | |
| `vello_cpu`, in four parts | 5.4 | 6.9 | The best without a graphics card. No text |
| Blend2D, with four threads | 11.5 | 12.0 | No gain for us, and it leaves out dashes without a word |
| Cairo, and Core Graphics of macOS | 25, 26 | | No faster than ours |

- **The waves in a pane of ph:** 8% of a core with Skia, 89 with ours. Ours also runs a script there, which is a small part of it.
- **Our shaders between Skia's drawings work.** Skia draws, our shader bends the picture, Skia draws over it, and our shader runs over the whole. The pixels are the same bit for bit as with full copies in between, and the frame takes 2.4 ms.
- **Skia's own shader language is not enough.** Of 18 small tests in the language of Shadertoy it gets 11 right and ours 16. So ours stays.
- **PixelGUI is no base for us.** It runs in ph only by a detour, and draws the waves 5 times a second at a full core. It is made for applications like an editor. Its way with text input, selection and long lists is worth copying. It also ships a helper that listens to every scroll on the Mac, which we took out before running it.
- **Leaving Rust gains nothing.** The same loop takes 2.8 ms in C, 3.9 in Zig, 5.0 in Rust, 9.8 in LuaJIT, 11.3 in Go, 16 in Deno and 37 in Python. Outside Rust and C++, a good 2D library is mostly Skia with a binding.

## What an agent writes

All ways make the same scene, a tree of nodes with names from SVG, PixiJS and CSS. So the engine under them is one.

| | Script with live nodes | Script with a browser's canvas | Program that prints |
|---|---|---|---|
| Right in the first version | panel | panel, bricks | panel |
| Passes all checks at the end | all three | all three | panel and storm |
| Runs until content | 20 | 16 | 32 |
| Lines for the three | 304 | 421 | 333 |

- It is one run of each, so it shows where a way hurts, and proves no rate.
- **The game that failed was my fault.** The engine did not tell a printing program where the pointer goes. It does now, and nobody has tried the game again.
- All three storms had a dead click at first, and in all three the page or the engine was to blame. That is mended too.
- **Then a smaller model got the mended page** and built the orb. Its picture was right at once, with one mistake that the message named. I looked at all five states.
- **JavaScript inside the engine wins for motion.** It is part of macOS, it costs 0.1 to 0.8 ms a frame, and a loop without an end is stopped after 2 seconds. Lua is as fast but has to be shipped, and models know it less well. We tested its speed only.
- **Printing stays** for what changes now and then, in any language, such as the map.

## The terminal's own shader

ph's shader already runs over the whole window. We ran a copy of it off screen, with numbers from a ph of our own.

- **For nothing:** letters in ph's neon colour get its turning colours and light. **Pictures do too, if each of their rows has one neon letter beside it,** since ph marks rows by their letters. They move while we send nothing. That is a trick, and a change in ph could end it.
- **With a change in ph:** a picture can say in its own first pixels what it wants, so the 240 numbers are no limit. A changed copy of the shader gave a picture a ripple or a glow in this way. The card's time for the whole window rose from 1.7 ms to 2.2 and 2.6.
- **Where it ends:** there is one shader for the window, so an application cannot bring its own. It works in Ghostty with ph only. The program never sees the result. Every pixel of every picture pays, in all panes.

## How the look is made without any shader

You asked how rounds 1 and 2 got their light. The processor works out every pixel, in this order:

1. It fills the ground with a dark purple that is a little lighter at the top, with a fine grain so that no rings show.
2. It draws every line that glows a second time, into a small picture a quarter as wide and high.
3. It blurs that small picture twice, once a little and once a lot. Blurring is taking the mean of neighbours, and in the small picture there are 16 times fewer.
4. It stretches it back to full size and adds it to the ground. That is the light in the air.
5. It draws the sharp shapes and letters over it. The neon colour of a line depends on its place in the window, as ph's own lines have it.

A shader does the same sums, but the graphics card does them for thousands of pixels at a time.

## What Ghostty spends

One window of our own, about the size of yours, behind it, with its own ph and config. It was open three times, one after the other, for about 8 minutes in all, and was never in front, in 873 looks at two a second. It is closed. The middle of 3 turns, at a load of 23 to 51, in percent of one core, and of the graphics card.

| | Ghostty's processor | its share of the card | the same with ph's shader |
|---|---|---|---|
| A still picture | 7% | 2% | 7%, 4% |
| The orb, 55 pictures a second | 49% | 8% | 49%, 13% |
| The orb, 30 | 38% | 3% | 36%, 6% |
| The orb, 20 | 34% | 2% | 32%, 5% |
| The orb, 55, at half the width and height | 41% | 7% | 39%, 13% |
| **The orb, 20, at half the width and height** | **19%** | 3% | 19%, 5% |
| Lights as whole pictures, 20 | 35% | 2% | 33%, 5% |
| Lights as many small parts, 20 | 49% | 5% | 47%, 9% |

- **Ghostty is the dear part now.** For the orb it takes 49%, ph 12 and we 6.
- **Whole pictures are right.** Sending only the parts that changed costs Ghostty more, so the open question of round 2 is settled.
- **What helps is fewer and smaller pictures.** The orb at 20 a second and half the size costs Ghostty 19% in place of 49. Clouds and light lose little by that, and letters do. Whether it looks good enough is for you to say:

```sh
make -C engine-2d spike-play A=orb/orb F="--fps 20"
make -C engine-2d spike-play A=orb/orb F="--fps 20 --half"
```

## What a fresh worker found

A fresh worker tried to break it for 15 minutes and found 33 faults. All are in [break-round-3.md](break-round-3.md) with their inputs.

**Mended,** and tried again with its inputs: shapes that change in every frame filled the memory, 35 MB a minute. A command started by a script could freeze the picture for good. Mistakes in handlers and in promises were silent. A mistake that was undone stayed on the screen. A button on a card kept the card from being dragged. A click on something that moved on was lost.

**Open, and first when building:**

- **A loop without an end in a shader.** Nothing stops it but macOS, and your screen may stand still until then. Nobody tried it.
- A shader that is turned or mirrored comes out wrong, and clipping does not cut light, sparks or shaders. The pages say so now.
- The light of a shape that is stretched unevenly is stretched as well, and a shape far larger than the window is soft.
- The pointer hits the box round a shape and not the shape.
- 200 large shapes that are equal take 1.9 GB, since each keeps its own picture.
- A script that fills memory in a loop reaches 3 GB before it is stopped.

**What held:** 142 of 160 random pictures are the same on the card and on the processor but for a mean of 2 of 255. The worst eight were looked at, and all come from light.

## Still open

- ph now costs as much as we do: 12 to 16% of a core at 55 pictures a second. The repeat in `PH-FEEDBACK.md` would help.
- Skia is not yet under the engine. Until then letters of other scripts are missing there, SVG files are not read, and clipping goes to the processor.
- Everything moves at up to 60 pictures a second, also what could do with 20. Round 2's pace and its rest are not built in here.
