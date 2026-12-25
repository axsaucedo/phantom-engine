# Build or borrow: who draws the picture

2026-12-25, round 3, spike 4, written anew after the downloads. "Ran" means that I ran it here. "Read" means that I read it online on this day.

## The answer

1. **Take Skia as the drawer under `play`, on the graphics card.** Three waves and three gauges that change their form in every frame cost 8% of a core in a pane of ph at 60 pictures a second. The same scene costs `play` 89%. The scene of cards costs Skia 8% too, so there is no longer a kind of scene that is expensive.
2. **Keep our own way for shaders.** Skia's shader language takes only part of what is on Shadertoy, and ours on Metal takes more. Both can work on one card and one picture.
3. **Keep our engine, and do not build on PixelGUI.** It runs in ph only by a detour, and there it makes 5 pictures a second of the same panel at a full core. Four of its ideas are worth copying.
4. **`vello_cpu` is the best drawer without a graphics card,** and the one to remember for Linux. Blend2D gives us nothing.
5. **The price of Skia is weight:** 10 MB of program in place of 1 to 2, about 240 MB of memory in place of 60, and C++ that we cannot mend.

If the owner does not want that weight, the second choice is `play` as it is, with `vello_cpu` in four bands for shapes that change.

## The numbers (ran)

Two scenes at 2352 by 1518, all drawn again for every frame. **Cards:** 12 cards with gradient, neon line and glow, text, 14 curves, 200 see-through circles, a turned picture, a path of 500 points with dashes, a line in four scripts. **Waves:** three curves of 200 points over the full width with line, gradient fill and wide glow, and three thick arcs with glow, all points new in every frame. The middle of 3 turns of 60 frames, Apple M1 Max.

| ms a frame, then processor | Cards | Waves | Cards at a quarter | Memory, MB | Threads |
|---|---|---|---|---|---|
| **Skia on the card** (Rust, C++) | **1.6, 0.6** | **1.7, 0.6** | 1.1, 0.6 | 241 to 262 | 1 |
| Skia on the processor | 27.0, 26.9 | 26.0, 26.2 | 8.1, 8.2 | 15 | 1 |
| **Ours, tiny-skia** (Rust) | 24.5, 27.5 | 19.9, 23.0 | 10.0, 10.8 | 63 | 4 for the light |
| **`vello_cpu`** (Rust), no text | 14.3, 14.2 | 17.1, 16.9 | 5.6, 5.5 | 13 | 1 |
| the same in four bands of ours | 5.4, 17.2 | 6.9, 17.9 | 2.9, 8.5 | 18 | 4 |
| **Blend2D** (C++), no text, no dashes | 22.3, 21.8 | 21.2, 21.0 | 5.9, 5.8 | 19 | 1 |
| the same with its own threads | 11.5, 22.5 | 12.0, 22.1 | 3.6, 6.7 | 21 | 4 |
| Cairo and Pango (C) | 24.8, 24.7 | not run | 9.0, 9.0 | 30 | 1 |
| Core Graphics and Core Text (C) | 26.4, 26.4 | not run | 9.2, 9.3 | 45 | 1 |
| WebKit without a window | 8.9, 12.6 | not run | 3.7, 5.0 | 283 | its own |
| WebGPU in Deno, all shapes ours, no text | 18.1, 3.6 | not run | 14.3, 1.4 | 103 | 1 |

- **The load was 12 to 14 for the last four rows, about 70 for Skia, and 32 to 46 for `vello_cpu` and Blend2D.** Ours ran in all three, and its cards took 24.0, 24.5 and 27.4. So trust ratios, and not 10%.
- The time includes waiting for the card and the frame in our own mapped memory. The processor column does not count what the card does.
- 95% of Skia's frames on the card stay under 3 to 6 ms. The first frame takes 0.1 to 0.2 seconds with the start.
- I looked at every picture. The glow differs a little between them.

**In a pane of a ph of our own,** 3 turns of 5 seconds, measured as `cost/measure.py` does:

| | Our program | ph's daemon | Pictures a second | KB a picture to the terminal |
|---|---|---|---|---|
| Waves, Skia (`skia pane waves`) | **8%** | 14% | 60 | 31 |
| Cards, Skia | 8% | 14% | 58 | 31 |
| Waves, `play` with `waves.js` | 89% | 13% | 53 | 31 |
| Waves, PixelGUI | 100% | 10% | **5** | 1364 |

`play` runs a script in JavaScript as well, and Skia's row has its scene in Rust. That is a small part of the 81 points, but I did not measure it apart. With Skia, ph's daemon costs more than we do.

## Skia

**What it does (ran).**
- **Text of all scripts** through `textlayout`: Japanese, Arabic, Hindi and emoji are right, with fonts of the system.
- **SVG:** gradients, clips, masks, patterns, dashes and a blur are right. Read in 16 ms and drawn by the processor in 33 to 49. **CSS in a `<style>` is ignored, and text in an SVG finds no second font,** so Arabic and emoji become boxes there.
- **The effect,** our ripple and a glow, is about 20 lines and costs 5.0 ms, 2.5 of processor. On the processor it takes 147 ms, so without a card there are no free shaders.
- **It needs 4 samples for a pixel** on the card. Without them the processor draws a mask for each path, and the waves cost 3.4 ms of processor in place of 0.6.
- A smaller limit for what it keeps on the card made every frame about 8 ms dearer, so the memory is the price.

**Its shaders.** A text compiles in 0.02 to 0.3 ms. The first frame with it takes 20 to 140 ms, since Metal compiles then, and 1 to 10 ms when the Mac has seen it before. An error names the line, shows it and marks the place:

```
error: 2: unknown identifier 'lenght'
  float r = lenght(p);
            ^^^^^^
```

I gave it 27 texts in the language of Shadertoy, those that branch `canvas` tests its own translator with, wrapped in a few lines that give them their names. **18 compile. Of the 18 small ones that check their own sum, 11 are right,** where ours gets 16 right (`effects.md`). The other 9 need rewriting: `#define`, `%` and whole numbers with bits, loops that end on a second condition, lists made in place, a `vec2` made of a `vec3`, `dFdx`, a function called `half`. Blurred reading with `textureLod` compiles only because I dropped the blur. That is what agents write from memory, so ours, which turns GLSL into Metal, stays.

**What it would replace in `play`** (branch `canvas`, lines counted there):

| File | Goes | Stays |
|---|---|---|
| `play/scene.rs`, 852 | about 280: `draw`, `on_card`, `shape`, `keep`, `glow`, `particles`, the clips | reading, checking, animation, picking |
| `shared/gpu.rs`, 686 | about 120: sprites and laying them down | the translator, its errors, the passes |
| `play/shape.rs`, 188 | about 95: reading SVG paths | colours, gradients |
| `shared/ink.rs`, 390 | all, for `play` | |

In their place come about 250 lines, which is my estimate from the 230 of this spike. The two ways of drawing in `play`, one for the processor and one for the card, become one. Clips and all ways of blending then work on the card, which today fall back to the processor.

**What it adds:** a build that needs an archive of 16 MB from the people behind the binding, a handful of crates, and 25 seconds for a first build. **What I did not try:** a shader pass of ours between two of Skia's drawings. My spike copies Skia's texture with commands of its own, so the door is open, but each pass makes Skia finish first.

## PixelGUI

[PixelGUI](https://github.com/zenbu-labs/terminal-browser/tree/HEAD/pixel) 0.5.3, MIT, React over a Rust engine on tiny-skia. **Ran in plain node, which nothing stopped.**

- **Its documented way needs a patched Electron,** even for a program without web pages. I took the parts under it, which are not meant for that.
- **`native-scroll-helper` listens to every scroll on the whole Mac** and asks where all windows are. I took it out of the copy that ran. The engine works without it.
- **In ph the pane stays empty.** It sends pictures without the placeholder characters that ph wants. Told that it is in tmux, it sends those, and shows. Then each picture goes as text, up to 1.4 MB. Sent as files, it stops after a few pictures when much changes.
- **In a terminal that takes shared memory,** played by a script of mine, the waves reach 5 pictures a second at 106% of a core, and 19 without light. So ph is not what holds it up.
- **Its shaders are for small areas:** 480 by 300 pixels cost 36% of a core in ph at 55 pictures a second, a full pane 92% at 10.
- **Text:** Japanese and emoji are right, but Arabic letters stand alone and in the wrong order, and Hindi is broken.
- **It has no light of its own.** I blurred what lies under a clear box. A wrong `viewBox` draws nothing and says nothing.

**Better than ours,** by its documentation: text input, selection, long lists, flexbox, web pages, video, developer tools, and cells for terminals without pictures. At rest it costs 0.1%, like ours. **Worse:** everything that moves and glows. It is made for applications like an editor, and we make living pictures.

**To copy:** a shader that does not read the time runs once. A limit on pictures a second for each shader. Two levels of effects, with the common ones done by the engine. Only the part of a picture that changed is drawn again.

## `vello_cpu` and Blend2D

- **`vello_cpu` 0.5.0 is faster than ours, but not much faster:** 17 ms for the waves against 20, with a third less processor. Its own threads need the crate `ordered-channel`, which was not on the list, so I cut the picture into four bands with a context each. That gives 7 ms. It has a blur of its own, one file of 1.3 MB, and no shaders.
- **Blend2D at `58ca946` is no faster here,** since most of our pixels are soft light and gradients and not edges. **It ignores dashes and says nothing,** keeps its pixels as BGRA, and has no blur.

## The others

| | Verdict |
|---|---|
| **Core Text** from Rust, 60 lines of our own, no package (ran, `letters.rs`) | The way to all scripts if Skia is not taken: 0.05 ms a line |
| **Core Image** (ran) | Shaders as text at run time, but Metal of our own does it better |
| **WebKit** (ran) | Fastest to write for, but it slows pages that nobody sees, and its effect stuttered up to seconds |
| **Cairo, Core Graphics** (ran) | No faster than ours |
| **WebGPU in Deno** (ran) | 130 MB to ship, no text. An error had no text either |
| [ThorVG](https://github.com/thorvg/thorvg) (read) | Small, SVG and Lottie, [says](https://github.com/thorvg/thorvg) it is 2.2 times as fast as Skia on the processor. Interesting only without a card |
| [Rive](https://github.com/rive-app/rive-runtime), [femtovg](https://github.com/femtovg/femtovg), [vello](https://github.com/linebender/vello), raylib, SDL, NanoVG (read) | No reason to prefer them to Skia |

## See it, and run it again

In a large pane of ph, `q` ends it. The program is built already, and works as long as this worktree stands:

```sh
tmp/borrow/skia pane waves
tmp/borrow/skia pane cards
```

`build.sh` in `spikes/borrow` builds all, offline. `measure.py OUTDIR scene NAME...` times both scenes, `inpane.py TURNS SECONDS PROGRAM:ARG...` measures in a ph of its own, and `skia probe` tries shaders and an SVG.
