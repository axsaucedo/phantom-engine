# Build or borrow: who draws the picture

2026-12-25, round 3, spike 4. "Ran" means that I ran it here. "Read" means that I read it online on this day.

## Skia (ran, new)

**Skia on the graphics card draws both scenes anew in 2 ms, and asks 0.6 ms of the processor.** That is the scene of cards against 27 ms for ours, and the waves, the weak point of `play`, against 23. On the processor alone it is no faster than ours. PixelGUI, `vello_cpu` and Blend2D follow, and then this note is written anew.

| Full tab, ms a frame (95%), processor | Cards | Cards and effect | Waves | Memory, MB |
|---|---|---|---|---|
| Ours, tiny-skia | 24.5 (25.5), 27.5 | none | 19.9 (20.5), 23.0 | 63 |
| Skia, processor | 27.0 (28.2), 26.9 | 147 (175), 146 | 26.0 (32.7), 26.2 | 15 |
| **Skia, Metal, 4 samples** | 1.6 (3.1), 0.6 | 5.0 (14.8), 2.5 | **1.7 (3.6), 0.6** | 241 to 319 |
| Skia, Metal, no samples | 1.9 (2.2), 0.8 | 2.9 (3.4), 1.0 | 5.0 (6.3), 3.4 | 119 to 359 |

The middle of 3 turns with a load of 67 to 73, waiting for the card and the frame in our map included.

## The answer before Skia


1. **Keep our own renderer, and borrow what macOS has for the two things we lack.** No library I could run is faster on the processor: ours, Cairo and Core Graphics all need about 25 ms for a full tab. What we lack is letters of all scripts and effects.
2. **Letters are solved without a download.** Core Text draws straight into our picture, from Rust, with about 60 lines of bindings and no new package. Japanese, Arabic, Hindi and emoji come out right, and a line costs 0.05 ms once it is laid out. That was an open fault of round 2.
3. **Effects as a last pass on the graphics card cost 4 ms a frame** through Core Image, with a shader given as text while the program runs, reading back included. The 4 ms are processor time, probably copying. The context has the Metal device, but asking for the software renderer instead gave the same times, so I have no proof from outside that the card does the work.
4. **Drawing everything on the card is what makes a full pane cheap:** 4 ms of processor a frame against 27. The price is that all shapes are ours to write as shaders, and text is missing.
5. **Skia is still worth its download.** It is the only candidate that could replace points 2 to 4 at once. If it is not clearly better than them, we do not need it.
6. **Look at PixelGUI before we build much more.** It is new since `what-exists.md` and close to what we plan. See below.

## The numbers (ran)

One scene, `spikes/borrow/scene.json`: 12 cards with gradient, neon line and glow, 40 letters on each, 14 curves, 200 see-through circles, a turned picture, a path of 500 points with dashes, and a line in four scripts. All of it is drawn again for every frame, 60 frames after 20 to warm up. The middle of 3 turns, Apple M1 Max, load 12 to 14 from other work. Quarter means a quarter of the pixels.

| | Full tab, ms (95%) | Quarter, ms | Processor a frame, full | With effect, full: ms, processor | Start, ms | Memory, MB |
|---|---|---|---|---|---|---|
| **Ours, tiny-skia** (Rust) | 24.0 (25.3) | 9.6 | 27.0 | none | 40 | 63 |
| **Cairo and Pango** (C) | 24.8 (25.4) | 9.0 | 24.7 | none | 170 | 30 |
| **Core Graphics, Core Text, Core Image** (C) | 26.4 (27.3) | 9.2 | 26.4 | 30.4, 30.4 | 60, with effect 120 | 45, with effect 149 |
| **WebKit** without a window, canvas and WebGL | 8.9 (9.6) | 3.7 | 12.6 | 110 (274), 52.6 | 370 | 283, with effect 542 |
| **WebGPU in Deno**, all on the card, **no text** | 18.1 (18.5) | 14.3 | 3.6 | 18.5, 4.0 | 130 | 103, with effect 147 |

How to read it:

- 60 frames a second leave 16.7 ms. **No renderer on the processor makes a full tab from scratch in that time.** Drawing only what changed stays necessary, whoever draws.
- The start is one frame timed from outside, to about 10 ms. The processor column does not count the graphics card. WebKit's counts its helper processes.
- Ours uses four threads for the light and one for the rest. The others use one.
- The glow is not the same everywhere. Ours has two widths of light, the others one, and Deno has it as a formula with small stars where links meet. So 10% between two rows means nothing.
- The 18 ms of WebGPU are mostly waiting: at a quarter of the pixels it is still 14, with 1.4 of processor. I think Deno asks only now and then whether the card is done. A program of ours on Metal should wait less, which is for spike 1 to show.

I looked at every picture. They show the same scene.

| | Lines for the scene | To ship | Cannot do |
|---|---|---|---|
| Ours | 117, on 390 of ink.rs | 1.1 MB, one file | Other scripts and emoji (now solved, see above), shaders |
| Cairo and Pango | 102, blur is ours | 25 libraries, 11.7 MB | Blur, shaders. Its pixels are BGRA, so each frame is turned round |
| Core Graphics and the rest | 122 | nothing, macOS has it | A repeating gradient, a gradient as a pen. Mac only |
| WebKit | 96 to host, 92 for the page | nothing, macOS has it | Blur on a canvas. Mac only |
| WebGPU in Deno | 191 | Deno, 130 MB | Any text. Soft edges of a filled path are not done |

## What surprised me

- **WebKit works with no window, no icon in the Dock and no focus.** But it slows a page that nobody sees. Without two settings, one run of two came down to a frame a second. Asking the view for a snapshot took 0.3 to 2 seconds even with them, so the page must hand its pixels over itself.
- **It is the fastest at plain drawing,** since its canvas is on the graphics card. But the effect stutters: 110 ms, up to 274, and one later run fell to under a frame a second with both settings on. In a short trial the same steps took about 30 ms. I found no cause, so I do not trust it for steady motion. At a quarter of the size it is 8.5 ms and steady.
- **Core Graphics takes 35 ms to make one small picture large.** Accelerate does it in a few. Without that the row above would say 60.
- **Deno fails without a word** when a shader has a variable called `half`, a type in Metal. The error has no text. An agent that writes shaders would be lost there, so our engine must always pass on what the compiler says.

## What each would cost to depend on

| | For | Against | Verdict |
|---|---|---|---|
| **Our own on tiny-skia** | One file, small, we can mend it. Rust alone | [tiny-skia](https://github.com/linebender/tiny-skia) moves slowly: last commit 2026-12-13, no releases on GitHub (read) | **keep** |
| **Core Text** | All scripts and emoji, laid out by the system | Mac only. Linux would need [cosmic-text](https://github.com/pop-os/cosmic-text) or [parley](https://github.com/linebender/parley) (read) | **take now** |
| **Core Image or Metal** | Shaders as text at run time, 4 ms | Mac only | **take for effects**, as spike 1 decides |
| **WebKit** | Models know the page language best. All of CSS, SVG and text | 283 MB, three more processes, private rules for unseen pages, stutter | not as the core |
| **Cairo and Pango** | Old, solid, runs everywhere | No faster than ours, 25 libraries, no effects | no |
| **Skia** | Shapes, text, SVG, shaders at run time | 16 MB archive of C++, built by the people behind the binding and not by Google | **test**, needs the yes |
| **vello_cpu** | Rust, [0.5.0](https://crates.io/crates/vello_cpu), often second to Blend2D in [Linebender's own tests](https://linebender.org/blog/tmil-19/) (read, 2025) | Young, no shaders | **test** as a faster base under ours |
| **Blend2D** | The fastest in most tests | C++ with a compiler for machine code inside, [no releases](https://github.com/blend2d/blend2d), no shaders | test last |
| **[ThorVG](https://github.com/thorvg/thorvg)** (C++) | MIT, C interface, 155 KB core, SVG, Lottie, blur and shadow. Says it is 2.23 times as fast as Skia on the processor (read, its own test) | No shaders of your own on its page, and nothing said on joining letters of other scripts | **new: better than Blend2D for us, worth a place on the list** |
| **[Rive](https://github.com/rive-app/rive-runtime)** (C++) | MIT, very good renderer, soft edges without blur, scripts in Luau | Made for files from its editor, graphics card only | read only |
| **[femtovg](https://github.com/femtovg/femtovg)** (Rust) | Canvas interface, letters shaped, alive | Graphics card only, no own shaders on its page | no |
| **[vello](https://github.com/linebender/vello)** (Rust) | Shapes on the card, 0.12.1 | 66 new packages | no |
| **raylib, SDL, NanoVG** | Small, known | raylib wants a window by default, NanoVG has no releases | no |

On an M1 Max, [one independent test](https://gasiulis.name/parallel-rasterization-on-cpu/) has the tiger at 0.8 ms in Blend2D, 5.9 in Skia and 11 in Core Graphics, mostly with several threads and about three years ago (read). So a faster base could matter for scenes with many shapes. For ours, large soft areas cost the most, and there a faster rasteriser helps less.

## PixelGUI: somebody builds nearly this

[PixelGUI](https://github.com/zenbu-labs/terminal-browser/tree/HEAD/pixel) by zenbu-labs is a library for graphical applications in the terminal. The repository is from 2026-07, has about 5,500 stars, and is changed daily. MIT, version 0.5.3 of 2026-12-23. **I read its documentation and parts of its code, and ran nothing.**

- **React on top, a Rust engine below, and the engine draws with tiny-skia,** as ours does. Boxes with flexbox, text, input, images, video, web pages through Chromium, and any SVG path with fill, stroke and dashes.
- **It has [shaders on the processor](https://github.com/zenbu-labs/terminal-browser/blob/HEAD/pixel/AGENT-DOCS.md#shaders).** They are text in a small language of its own, compiled while it runs, without loops. They work on blocks of pixels or up to 1,024 particles. Errors say the line and column. A frame that does not change costs nothing.
- **It says what is slow:** the same scale of a large text costs 2 ms when the engine does it and about 100 ms as a program for each pixel. So its shaders are for small areas, and ours should have the same two levels.
- **In a multiplexer it is worse by its own words.** It sends shared memory, files or text, and its code has a path with placeholder characters. ph takes files and placeholders, so it may run there. That is a guess.
- It has a page for agents, 77 KB long. Ours has under 5.

Also new or not in `what-exists.md`: [katui](https://github.com/h4ks-com/katui) (Rust, on tiny-skia too, widgets and a game canvas, bindings for Python, Node, Go and C, 4 stars, since 2026-11), [Ripl](https://github.com/andrewcourtice/ripl) (one scene for canvas, SVG, WebGPU and a terminal, but there in braille characters), [OpenTUI](https://github.com/anomalyco/opentui) with three.js drawn into cells, and browsers in the terminal such as [KittyBrowser](https://github.com/graiz/KittyBrowser), [termium](https://github.com/codr1/termium) and [casty](https://github.com/sanohiro/casty). All read only.

**What that means:** the idea is sound, and others chose the same base. What nobody has is what we have in ph: a map of agents, neon that ph lights, and a program that prints a scene in any language. Before the ADRs are final I would run PixelGUI for an hour in a ph of our own. It needs a yes for `@zenbu-labs/pixel` 0.5.3 and `@zenbu-labs/pixel-native-darwin-arm64` 0.5.3 from npm, with `react-reconciler` 0.33 and React.

## Ready for the yes: Skia, vello_cpu, Blend2D

The scene, the clock, the driver and the pictures to compare with are there. For each only a frame function is missing, about 100 lines like `tiny.rs`.

1. **Skia.** `tiny.rs` with `skia_safe`: a raster surface wrapped round our memory map, then the same on Metal with reading back. Glow by `MaskFilter::blur`, letters by `textlayout`, the ripple by `RuntimeEffect::make_for_shader` with the shader as text. Measure both ways of drawing, the size of the program, the time to compile a shader, and what an error in one says.
2. **vello_cpu.** The same through its `RenderContext`, with one thread and with four. Glow stays ours. Measure the 500-point path and the 200 circles apart, since that is where it should win.
3. **Blend2D.** Built by `cmake`, called from a `blend.m` on `common.h`, which saves a binding for the trial. The same measures.

Add the name to `jobs` in `measure.py`. **What decides:** Skia must draw the full scene with the effect in under 10 ms, or save us clearly more code than its size costs. vello_cpu must halve the 24 ms.

## Run it again

```sh
sh .github/adrs/001-engine-2d/research/spikes/borrow/build.sh
python3 .github/adrs/001-engine-2d/research/spikes/borrow/measure.py tmp/borrow scene
```
