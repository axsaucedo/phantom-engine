# Proposed ADRs

Three records, rewritten after round 3. Each decision has its options in one line and my recommendation in bold. **All are proposed. Nothing is decided until you say so.** The evidence is in [round-3-findings.md](../research/round-3-findings.md), with the options side by side at its top.

Look at these first, in a large ph pane. `ctrl-c` ends each.

```sh
make -C engine-2d spike-play A=orb/orb
make -C engine-2d spike-play A=script/storm
make -C engine-2d spike-play A=show/board
```

## ADR-001: what the engine is

**1. How general?**

- a. Six parts, as in round 2. Boards and maps, and nothing else.
- **b. A general 2D scene, with the widgets as a library on top (recommended).** Shapes, paths, text, images, light, sparks, shaders, motion. Cards, links and graphs are a file of JavaScript that anybody can change.
- c. b with more: an editor, physics, sound. None of it is needed when everything is made by programs.

**2. What draws it?**

- a. The processor alone. The simplest, and four to ten times dearer when things move. No shaders.
- **b. The graphics card through Metal, with our own code (recommended).** The processor draws a shape once, and the card does the rest. About 700 lines for the card. Macs only.
- c. Skia. More from the start, such as SVG files, for 20 MB that others built. Not tried, since it waits for the download. If you want to be sure, say yes to that one before you decide this.

**3. Which language?** **Rust (recommended).** C and Zig are a little faster in one loop and bring no library that Rust cannot call. All we have works in Rust.

**What it needs:** `tiny-skia` 0.12.0, `ttf-parser` 0.25.1, and `objc2` 0.6, `objc2-foundation` 0.3 and `objc2-metal` 0.3 for the card. All are in the cargo cache already, and yes to this record approves them. Core Text gives the letters of other scripts, and JavaScriptCore runs the scripts. Both are part of macOS.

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

1. **Yes, or another letter for a decision:** ADR-001 (1b, 2b, 3), ADR-002 (1c, 2, 3b, 4), ADR-003 (1b, 2, 3, 4).
2. **The downloads,** in the table at the top of [proposed-research-round-3.md](../research/proposed-research-round-3.md). Skia could turn ADR-001 2 from b to c. An hour with PixelGUI would show what others do better. `vello_cpu` and Blend2D matter less now, since the processor draws each shape only once.
3. **How do they feel** in the hand and to the eye? No machine can say that.
4. **The lines for ph:** may they go to the phactory session?

After your word I write the ADRs as decided and then the proposed plan, and stop again.
