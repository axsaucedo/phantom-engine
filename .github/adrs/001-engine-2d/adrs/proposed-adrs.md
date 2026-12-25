# Proposed ADRs

Three records. Each decision has its options in one line and my recommendation in bold. **All are proposed. Nothing is decided until you say so.** The evidence is in [round-1-findings.md](../research/round-1-findings.md), and early Godot is in [godot-2d.md](../research/godot-2d.md).

Try the two that matter most first, in a large ph pane:

```sh
make -C engine-2d spike S=feel
make -C engine-2d spike S=agents
```

## ADR-001: how it draws

**1. What is the full capability?**

- **a. The useful parts of SVG, written in Rust, with glow, animation and interaction on top (recommended).** Paths, strokes with dashes, fills, gradients, text, move and scale. All five spikes are made of these.
- b. The same, and it opens SVG files. Good for icons and logos made elsewhere. Needs `resvg`, a download. It can be added later without changing anything.
- c. Full SVG with its filters and its own animation. The largest, and its glow is about ten times too slow.

**2. Cells, pictures or both?**

- **a. Pictures, with one row of real text at the bottom (recommended).** Smooth and sharp. In a terminal without pictures it says so and ends.
- b. Pictures, and a plain version in cells for other terminals. Works over any connection, but it is a second way to draw everything.
- c. Cells only. Costs nearly nothing, and jumps instead of gliding.

**3. How much is drawn, how often?**

- a. The whole picture each time. The simplest. Lights that always run cost about 60% of a core at full size.
- **b. The whole picture while a hand or a glide moves things, 60 times a second, and only the parts round the lights otherwise, 20 times a second. Nothing at rest (recommended).** I expect this to cut the 60% to well under half. A pane a quarter as large takes 46% at 60 a second, so the area is what counts. The parts alone are not tried, so that is the first thing to prove when building.

**The rasteriser** is `tiny-skia` 0.12.0 with `ttf-parser` 0.25.1 for letters. Both draw shapes and read fonts and are no engine. Both are in the cargo cache already. Saying yes to this record approves them as dependencies. Letters come from the fonts of the Mac, with a second one for what the first lacks, such as Japanese. Emoji have colours and are left out at first.

## ADR-002: how much of early Godot

- a. No tree: a list of boxes, a list of lines, a camera. The least code, about 500 lines beside drawing and terminal. A group, or a badge on a card, is special code each time.
- **b. A small tree (recommended).** Nodes with a parent, a place and a scale. What is drawn last is hit first. The one that is pressed keeps the mouse until it is let go. A camera, and glides of 200 ms. About 700 lines. Events are a Rust enum and not signals by name, and scenes are written in Rust.
- c. Early Godot for real: signals by name, scene files, scripts. 2000 lines or more before the scripts.

b takes Godot's idea and leaves its machinery. It can grow into c without starting over, where a would have to change how places are counted.

## ADR-003: what it is, and the first program

**1. Library, program or plugin?**

- **a. One Rust package: the engine as a library, the map as a program that uses it (recommended).** You start the map in a pane like any program. It becomes a ph plugin when ph has plugins, and the plugin research says that such a plugin is just a program in a pane.
- b. Only the map, with no library. Less now, and a copy for the second program.
- c. A ph plugin first. ph has no interface for one yet, so this would wait on ph.

**2. How does it relate to the 3D renderer?**

- **a. Two projects that know nothing of each other (recommended).** They share one idea, the way to send a picture to a pane, in about 250 lines. We copy that and tell the renderer about the memory map.
- b. A third package for the shared part. Cleaner, and one more thing to keep in step, for 250 lines.
- c. One engine for both. They draw in different ways, so little would be shared.

**3. What does the map show, beside the sidebar of ph?**

The sidebar already lists every pane with its state, by project or by tab, names who opened a pane, and has a key for who waits. The map should not be a second sidebar.

- a. As in the spike: who opened whom as a tree, what each says now, and who waits for you.
- **b. The same, and a second press on a card goes to that pane (recommended).** That moves your view in ph, so it happens only by your own hand.
- c. More than ph knows: issues, pull requests, notes, as in the picture you sent. Each needs its own source. Better as a second program on the engine.

## What I need from you

1. How does `feel` feel, and should the wheel zoom or pan? `w` switches it.
2. Does the look of `agents` go the right way?
3. Yes or another letter for each decision: ADR-001 (1a, 2a, 3b), ADR-002 (b), ADR-003 (1a, 2a, 3b).
4. The three downloads: `resvg` is only needed for 1b, `vello_cpu` is not needed, and sembl is only for trying it by hand. I would now skip all three.

After your word I write the ADRs as decided and then the proposed plan, and stop again.
