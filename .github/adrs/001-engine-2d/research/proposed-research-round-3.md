# Proposed research, round 3

**You read it right: as it is, an agent can make cards, lines and diagrams, and not much else.** That limit is in the page, more than in the engine under it. A 2D engine in the sense of three.js is possible without an editor. What we don't know is what it costs in a terminal pane, whether to build or borrow it, and what an agent should write for it. This round finds out, in about an hour and a half of spikes with two workers at most. Nothing starts before your word, and the ADR letters stay open.

## The options

The lines for A are counted. The others are my guesses, and the round replaces them with better ones.

| | What you could make | Our lines | Needs | Main risk |
|---|---|---|---|---|
| **A. Six parts** (round 2) | Boards, graphs, maps, forms | 2,300 | nothing new | Every new idea needs a change in the engine |
| **B. A general canvas on the processor** | Any shape with its own fill, stroke, gradient and glow, images, wrapped text, scrolling, typing, animation, a fixed set of effects. The widgets are a library on top | about 4,500 | fonts for other scripts | A full pane that always moves costs a lot, about 30% of a core for 20 pictures a second today |
| **C. B with the graphics card, our own** | Also your own shaders, chains of effects, thousands of particles, sprites | about 6,500 | Metal, so a Mac | Two ways to draw that must fit together, and faults that are harder to find |
| **D. The same as C, on a library** | The same, with SVG files and good text from the start | about 3,500 | Skia, for example | Megabytes of C++ that we cannot mend, and its way of doing things |

**The terminal's own shader** can be added to any of them, but replaces none (see 3). Left out of all: an editor, physics, sound and 3D. I lean to C or D, with B's page for the agent in both, so that what is under it can change later.

## The spikes

1. **Shaders of our own in a pane.** Draw off screen with Metal, straight into the memory that ph reads, so that perhaps nothing has to be copied back. One effect the processor cannot do in time, at full tab size: time a frame, our processor share, and the mouse to the frame. The 3D renderer found the card no faster for a single picture up to 1920 by 1080, mostly because of starting up, but 23 times faster than one core once it runs. We run all the time, so I expect the second to hold.
2. **The ceiling without a graphics card.** Glow, blur, noise, waves, distortion and up to 10,000 particles on the processor, at full size and at a quarter: which fit in a frame, on one core and on four.
3. **The shader that Ghostty runs already.** I have read ph's shader and its numbers, and this is what I expect to confirm, off screen with a copy of the shader:
   - **For nothing:** text in ph's neon colour gets the turning colours and a light round it. They move while we send nothing. A picture seems to get this only in rows that also have a neon letter, since ph marks rows by their letters.
   - **With a change in ph,** which I would write as a request: light for pictures, and a few fixed effects such as a glow or a ripple. The 240 numbers are taken, so I test whether a picture can carry its own numbers in a few of its pixels.
   - **Where it ends:** there is one shader for the whole window, so an application cannot bring its own. It works in Ghostty only, the program never sees the result, and every pixel of every picture pays, in all panes.
4. **Build or borrow, in any language.** One scene and one shader, drawn by each, against ours: speed, look, our code, size, and how it is built. C and C++ libraries are called from Rust, so the engine need not change its language.

   | | What it is | In this round |
   |---|---|---|
   | Skia (C++) | What Chrome draws with. Shapes, text, SVG, effects, and shaders given as text while it runs. A Rust binding is kept up to date | **spike** |
   | `vello_cpu` (Rust), Blend2D (C++) | Fast shapes on the processor, no shaders | **spike** |
   | Cairo (C) | Old and solid, no shaders. It is on this Mac already | **spike** |
   | ThorVG (C++) | Shapes, SVG, Lottie animations and fixed effects. Its Rust binding calls itself unfinished | read only |
   | `vello` (Rust) | Shapes on the graphics card, with 66 new packages | read only |
   | NanoVG (C) | Small. Its Rust binding is from 2018 | read only |
   | raylib, SDL (C) | Made for games with a window of their own | read only |

5. **What an agent writes.** Both ways use names that models already know, from PixiJS, SVG and CSS, instead of words of our own:
   - **Print the scene,** as now, with animation declared in it and shaders as text.
   - **A script inside the engine,** in JavaScript, with a function that is called for every frame. macOS has the engine for it built in.

   One fresh worker for each gets only the page and builds three things that are not diagrams: a panel of gauges and waves, a scene with a shader and particles, and a small toy that never stands still. I write the checks first, and count what works at once, runs, lines and guesses. I expect the script to win for motion, and printing to stay the simple way for boards and maps.
6. **Widgets as a library.** Card, sign, bar, link and graph written on the general layer, in the language of the winner. The engine may know nothing of them, and the board with the graph inside must look and work as it does today.

A fresh worker then tries to break it. If time runs short, 1, 4 with Skia, and 5 come first, since they decide the most.

## What you get at the end

The table above with measured numbers, a command to see each option in a pane, new ADRs and a new `WHAT-IT-COULD-BE.md`. The findings also explain in plain words how today's look is made without any shader. Then I stop.

## What I need from you

1. **Yes to this round,** or what to change.
2. **The downloads for spike 4.** They go under `tmp`, and every package and commit is in [round-3-downloads.md](round-3-downloads.md). I recommend all three. If you want only one, take Skia, because without it D stays a guess.
   - List 1: Skia through `skia-safe` 0.159.0, 15 new packages and one archive of 15 MB, built by the makers of the binding.
   - List 2: `vello_cpu` 0.5.0, 11 new packages.
   - List 3: Blend2D and its helper `asmjit`, as source at two fixed commits.
3. **The Ghostty window,** still open from round 2. It matters more now: Ghostty draws its whole window for every picture, and runs ph's shader over it. Without a window of ours that share stays unknown.
