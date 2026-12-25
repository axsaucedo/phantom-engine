# The options that were considered

**The owner approved the recommendations as written on 2026-12-25.** What is decided stands in the three ADRs beside this file. Each decision here has its options in one line and the recommendation in bold. The evidence is in [round-3-findings.md](../research/round-3-findings.md), with the options side by side at its top.

Look at these first, in a large ph pane. `ctrl-c` ends each, and `q` the last.

```sh
make -C engine-2d spike-play A=orb/orb
make -C engine-2d spike-play A=script/storm
make -C engine-2d spike-play A=show/board
make -C engine-2d spike-skia A=waves
```

## ADR-001: what the engine is

**1. How general?**

- a. Six parts, as in round 2. Boards and maps, and nothing else.
- **b. A general 2D scene, with the widgets as a library on top (recommended).** Shapes, paths, text, images, light, sparks, shaders, motion. Cards, links and graphs are a file of JavaScript that anybody can change.
- c. b with more: an editor, physics, sound. None of it is needed when everything is made by programs.

**2. What draws it?**

- a. The processor alone. The simplest, and up to ten times dearer when things move. No shaders.
- b. The graphics card through Metal, all our own. It runs today, and nothing in it is from others. Large shapes that change in every frame stay dear, 93% of a core for a panel of waves, and it lacks other scripts, SVG files and most clipping.
- **c. Skia draws, and our own shaders run between its drawings (recommended).** The same waves cost 8%, and what b lacks is there. The price is a program of 12 MB in place of 2, 110 to 260 MB of memory in place of about 100, and C++ that others build and we cannot mend.

I had expected b. The trial turned it: c ends the one weak point and takes several hundred lines away from us. It is proven as a drawer and in how the two take turns, and not yet under the whole engine, so that is the first thing to build. If it fails there, b is ready.

**3. Which language?** **Rust (recommended).** C and Zig are a little faster in one loop and bring no library that Rust cannot call. All we have works in Rust.

**What it needs:** `skia-safe` 0.159.0 with its built archive, both fetched already with your word, and `objc2` 0.6, `objc2-foundation` 0.3 and `objc2-metal` 0.3 for our shaders, which are in the cargo cache. Yes to this record approves them for the product, where they were approved for the trial. JavaScriptCore runs the scripts and is part of macOS. With b in place of c it is `tiny-skia` 0.12.0 and `ttf-parser` 0.25.1 instead of Skia.

## ADR-002: what an agent writes

**1. Which way?**

- a. Only a program that prints scenes, in any language. Good for what changes now and then, and clumsy for motion.
- b. Only a script in JavaScript inside the engine. Best for motion.
- **c. Both, since they make the same scene (recommended).** The page leads with the script. A map or a board can be printed from Python as before. The second way costs about 60 lines.

**2. Which words?** **Those that models know already (recommended):** SVG and CSS for shapes and paint, PixiJS for nodes, Shadertoy for shaders, and the canvas of a browser for who prefers it. The other choice is words of our own, and each of them must be learned from the page.

**3. How free are shaders?**

- a. A fixed set of effects by name. Nothing can go wrong, and nothing new can be made.
- **b. Any shader as text, with a guard (recommended).** A new one is tried in small pieces and refused above 200 ms a frame. **One thing is not solved: a loop without an end in a shader can freeze your screen until macOS stops it.** So the engine must also refuse loops whose end it cannot see. That comes first when building.

**4. How does an agent see what it made?** **By the test mode (recommended),** with a clock of its own, clicks, drags and pictures.

## ADR-003: what is built first

**1. How far does the first version go?**

- a. The engine with its page, checks and widgets.
- **b. The same, and in the always-on tab beside the agent: the map, and the agent as a living orb (recommended).** You open the tab with one command. Nothing in ph has to change first.
- c. All of it, once ph has a feed of changes.

**2. The budget, as a check that fails when it is broken:** **nothing sent at rest, under 15% of a core at 60 pictures a second for the board, the orb and the storm, and 95% of frames within 20 ms (recommended).** What moves by itself goes at 20 pictures a second, and only your hand gets 60, since each picture costs Ghostty far more than us: 49% of a core at 55 a second and 34 at 20. All rests a minute after your last key, as ph does.

**3. The light of ph's shader?** **As a switch that is off (recommended).** It is free and pretty, but it hangs on a trick. It becomes the rule only if ph promises it.

**4. The 3D renderer?** **Nothing shared, but we copy its way to talk to Metal (recommended).**

**One thing to know:** an application is a program and runs with your rights, whichever way it is written. A script in the engine can read and write files and start commands too. It is no place for code from strangers.

## What I need from you

1. **Yes, or another letter for a decision:** ADR-001 (1b, 2c, 3), ADR-002 (1c, 2, 3b, 4), ADR-003 (1b, 2, 3, 4).
2. **How do they feel** in the hand and to the eye? No machine can say that.
3. **The lines for ph:** may they go to the phactory session? The one that helps most is still the repeat of cells.

After your word I write the ADRs as decided and then the proposed plan, and stop again.
