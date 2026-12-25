# Proposed research, round 3

**You read it right: as it is, an agent can make cards, lines and diagrams, and not much else.** That limit is in the page, more than in the engine under it. A 2D engine in the sense of three.js is possible without an editor. What we don't know is what it costs in a terminal pane, and what an agent should write for it. This round finds out, in about an hour of spikes with two workers at most. Nothing starts before your word, and the ADR letters stay open.

## The options

The lines for A are counted. The others are my guesses, and the round replaces them with better ones.

| | What you could make | Lines | Needs | Main risk |
|---|---|---|---|---|
| **A. Six parts** (round 2) | Boards, graphs, maps, forms | 2,300 | nothing new | Every new idea needs a change in the engine |
| **B. A general canvas on the processor** | Any shape with its own fill, stroke, gradient and glow, images, wrapped text, scrolling, typing, animation, a fixed set of effects. The widgets are a library on top | about 4,500 | fonts for other scripts | A full pane that always moves costs a lot, about 30% of a core for 20 pictures a second today |
| **C. B with the graphics card** | Also your own shaders, chains of effects, thousands of particles, sprites, SVG files | about 6,500 | Metal, so a Mac | Two ways to draw that must fit together, and faults that are harder to find |
| **D. C, on a renderer that others wrote** | The same as C | about 4,000 of ours | `vello` and about 150 packages | We depend on them for speed, look and faults |

Left out of all four: an editor, physics, sound and 3D. **I expect to recommend C, built as B first,** so that the graphics card is one more way to fill a shape and not a second engine.

## The spikes

1. **Shaders in a pane.** Draw off screen with Metal, straight into the memory that ph reads, so that perhaps nothing has to be copied back. One effect the processor cannot do in time, at full tab size: time a frame, our processor share, and the mouse to the frame. The 3D renderer found the card no faster for a single picture up to 1920 by 1080, mostly because of starting up, but 23 times faster than one core once it runs. We run all the time, so I expect the second to hold, and I test it.
2. **The ceiling without a graphics card.** Glow, blur, noise, waves, distortion and 1,000 to 10,000 particles on the processor, each at full size and at a quarter: which fit in a frame, on one core and on four. I also try what ph's own shader gives a picture for nothing. That may be only its two neon colours.
3. **Own the renderer or borrow one.** One scene drawn by `tiny-skia`, `vello_cpu` and `vello`: speed, look, and code needed.
4. **What an agent writes.** Both ways use names that models already know, from PixiJS, SVG and CSS, instead of words of our own:
   - **Print the scene,** as now, with animation declared in it and shaders as text.
   - **A script inside the engine,** in JavaScript, with a function that is called for every frame. macOS has the engine for it built in, so nothing is downloaded.

   As in round 2, one fresh worker for each gets only the page and builds three things that are not diagrams: a panel of gauges and waves, a scene with a shader and particles, and a small toy that never stands still. I write the checks first, and count what works at once, runs, lines and guesses. I expect the script to win for motion, and printing to stay the simple way for boards and maps.
5. **Widgets as a library.** Card, sign, bar, link and graph written on the general layer, in the language of the winner. The engine may know nothing of them. The test is that the board with the graph inside looks and works as it does today.

A fresh worker then tries to break it. If time runs short, 1 and 4 come first, since they decide the most.

## What you get at the end

The table above with measured numbers, a command to see each option in a pane, new ADRs and a new `WHAT-IT-COULD-BE.md`. Then I stop.

## What I need from you

1. **Yes to this round,** or what to change.
2. **The downloads for spike 3.** Both go under `tmp`, and every package is in [round-3-downloads.md](round-3-downloads.md). I recommend both. Without them the round still runs, and D stays a guess.
   - List 1: `vello_cpu` 0.5.0 from crates.io, 11 new packages.
   - List 2: `vello` 0.12.1 from crates.io, 66 new packages, with `wgpu` 30.0.2 among them.
3. **The Ghostty window,** still open from round 2. It matters more now: with constant motion Ghostty draws its whole window for every picture, and without a window of ours that share stays unknown.
