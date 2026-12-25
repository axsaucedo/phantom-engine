# Proposed research, round 3

**Approved by the owner on 2026-12-25 and under way:** "ok test all these", with a wider look at languages. **The downloads are approved too, on the same day, all four:**

| | Source | Exact version | Size | Why |
|---|---|---|---|---|
| **1. Skia**, take this one if only one | crates.io, and a built archive from `github.com/rust-skia/skia-binaries` | `skia-safe` 0.159.0 with 15 new crates | 3.6 MB and 16.3 MB | The only one that brings shapes, text, SVG and shaders at run time together |
| **2. vello_cpu** | crates.io | `vello_cpu` 0.5.0, 11 new crates | 1.3 MB | The newest renderer in Rust for the processor, to hold ours against |
| **3. Blend2D** | GitHub, as source | `blend2d` at `58ca946`, `asmjit` at `c5e044a` | about 18 MB at most | Known as the fastest in C++ on the processor |

| **4. PixelGUI**, new on 2026-12-25 | npm | `@zenbu-labs/pixel` 0.5.3, `@zenbu-labs/pixel-native-darwin-arm64` 0.5.3, `react` 19.2, `react-reconciler` 0.33 | about 25 MB unpacked | An open project that builds nearly this: React over an engine in Rust, for the terminal. An hour with it before the ADRs are final could save us weeks, or show why ours differs |

They go under `tmp` and nowhere else. Every package and the full commits are in [round-3-downloads.md](round-3-downloads.md). Until then, everything that needs none of them runs. The Ghostty window is open too, and none is opened.

**You read it right: as it is, an agent can make cards, lines and diagrams, and not much else.** That limit is in the page, more than in the engine under it. A 2D engine in the sense of three.js is possible without an editor. What we don't know is what it costs in a terminal pane, whether to build or borrow it, and what an agent should write for it. This round finds out, with two workers at most at once. The ADR letters stay open.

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
   | Skia (C++) | What Chrome draws with. Shapes, text, SVG, effects, and shaders given as text while it runs. A Rust binding is kept up to date | **spike**, waits for the download |
   | `vello_cpu` (Rust), Blend2D (C++) | Fast shapes on the processor, no shaders | **spike**, waits for the downloads |
   | Cairo and Pango (C) | Old and solid, no shaders. On this Mac already | **spike** |
   | Core Graphics, Core Text, Core Image (C and Objective-C) | What macOS itself draws with. Letters of all scripts, and effects with own kernels | **spike** |
   | WebKit (macOS) | A web page drawn off screen: HTML, CSS, SVG, canvas and WebGL, which models know best | **spike**, for speed and memory |
   | WebGPU in Deno (TypeScript) | Real shaders from a script, installed already | **spike** |
   | ThorVG (C++) | Shapes, SVG, Lottie animations and fixed effects. Its Rust binding calls itself unfinished | read only |
   | `vello` (Rust) | Shapes on the graphics card, with 66 new packages | read only |
   | NanoVG (C) | Small. Its Rust binding is from 2018 | read only |
   | raylib, SDL (C) | Made for games with a window of their own | read only |

   **The languages** are Rust, C, C++, Go, Swift, Zig, TypeScript, Python and Lua, and others if they are worth it. For each: which 2D libraries are alive, whether it can fill a full tab in time, how it ships, and what it would cost to leave Rust. Each that is installed here draws one frame loop for real. Then the engines that keep a fast core and a script on top: Godot, LÖVE, Defold, Ebitengine, PixiJS, Bevy and others, read for what they put on which side.

5. **What an agent writes.** Both ways use names that models already know, from PixiJS, SVG and CSS, instead of words of our own:
   - **Print the scene,** as now, with animation declared in it and shaders as text.
   - **A script inside the engine,** in JavaScript, with a function that is called for every frame. macOS has the engine for it built in. The same in Lua, with LuaJIT, to compare speed and what it costs to embed.

   One fresh worker for each gets only the page and builds three things that are not diagrams: a panel of gauges and waves, a scene with a shader and particles, and a small toy that never stands still. I write the checks first, and count what works at once, runs, lines and guesses. I expect the script to win for motion, and printing to stay the simple way for boards and maps.
6. **Widgets as a library.** Card, sign, bar, link and graph written on the general layer, in the language of the winner. The engine may know nothing of them, and the board with the graph inside must look and work as it does today.

A fresh worker then tries to break it. If time runs short, 1, 4 with Skia, and 5 come first, since they decide the most.

**The routes to effects are tested side by side,** with one scene and the same effects: on the processor, as a last pass on the graphics card, everything on the graphics card, in a borrowed renderer, and by the terminal's own shader. For each: cost, what it can do, and its caveats.

## What you get at the end

The table above with measured numbers, a command to see each option in a pane, new ADRs and a new `WHAT-IT-COULD-BE.md`. The findings also explain in plain words how today's look is made without any shader. Then I stop.

## What I need from you

1. **The downloads,** in the table at the top. I recommend all three.
2. **The Ghostty window.** Ghostty draws its whole window for every picture, and runs ph's shader over it. Without a window of ours that share stays unknown.
