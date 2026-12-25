# Proposed research, round 1

**The question:** what is the smallest good 2D engine that lives in a ph pane, draws smooth neon vector pictures, and lets a person drag, pan and zoom them?

The spikes below that need no download start at once, on your word from the brief. The downloads at the end wait for you.

## What we know already

- **Pictures reach a ph pane fast enough.** The 3D renderer measured 60 a second at 640x400 and 30 a second at 1280x800, sent as files. By the text stream it is 2 to 13. We take its method: raw pixels in a file, 8 file names in turn, one picture number.
- **ph seems to pass on the mouse in pixels.** Its source has it since 2026-12-24 (mode 1016), and an answer to "how large is a cell". The 3D renderer's notes say that ph gives no cell size. Spike 2 runs both, on the ph you have installed.
- **ph passes only pictures that stand in cells.** A cell shows either a piece of picture or a letter, never a letter over a picture. That shapes spike 1.
- **Somebody has built something close.** [sembl](https://github.com/JosephHampton/sembl) is a diagram editor in the terminal with drag, zoom and connect. It sends each node once as its own picture and then only moves it, so a drag costs about 60 bytes. In ph such a picture can probably move only by whole cells. Known from its README, not yet run.

## The spikes

Each is a throwaway in `research/spikes/<name>/`, answers one question, and ends with a command you can run. All use made-up data except the last.

1. **`ways`: which way to draw?** Six boxes with labels, joined by lines, one of them draggable. (a) Text cells only. (b) One full picture a frame. (c) A picture with the labels as real terminal text in it. I add (d), each box its own small picture that is only moved, as sembl does. Measured: time to draw, bytes sent, pictures a second that leave ph, sharpness of the text.
2. **`mouse`: what does a program in a pane get?** Press, release, motion, wheel, modifiers, cells or pixels, cell size, and motion with no button down (needed to light up what is under the pointer).
3. **`vector`: how much of SVG is enough?** Four hand-made pictures in the look, drawn with paths, strokes, fills, gradients, text and transforms, and animated. The open point is glow: a true blur is costly, so I compare it with cheaper ways. Measured at 30 and 60 pictures a second at the size of a pane.
4. **`feel`: does it feel right?** Drag a node with its lines following, pan, zoom at the pointer, settle in 200 ms. Measured: time from the mouse event to the picture leaving ph. What Ghostty adds after that, I cannot measure.
5. **`agents`: the map as a sketch.** The same pieces, fed by `ph ls --json`, which is only read. A click shows details in the sketch itself and never moves your view.

They are in Rust, share one small file for the terminal side, and stay under a few hundred lines each.

**The rasteriser is `tiny-skia` 0.12.0, with `ttf-parser` 0.25.1 for letters.** Both are already in this machine's cargo cache from other projects, so nothing is downloaded. They draw shapes and read fonts, nothing more. This is for the spikes only. Whether the engine keeps them is for the ADRs.

## Beside the spikes

One worker reads the source of what exists, online: early Godot (1.0 and 2.1: nodes, canvas items, transforms, input, signals), sembl, [kitbuf](https://github.com/fornwall/kitbuf) (a pixel canvas for the terminal), and the boards of agents that are desktop apps (nodeterm, Horizon, cate). For each: what it draws and how, how input reaches it, what we would reuse.

## Downloads: these need your word

Everything goes under `./tmp`. Nothing is installed.

| What | Exact version and source | Why |
|---|---|---|
| `resvg` and `usvg`, with the crates they need | 0.51.0, crates.io | To read real SVG files and compare our pictures with a known-good renderer. It draws with `tiny-skia` too, so it is the natural way if you want SVG files |
| `vello_cpu`, with the crates it needs | 0.5.0, crates.io | A newer, possibly much faster rasteriser. Only worth it if `tiny-skia` is too slow at pane size |
| sembl, source only, about 8 MB | commit `0ceaf33ca6667d8994f27fc7c009598ecff41eec`, github.com/JosephHampton/sembl | To run the closest existing thing by hand. It is a Node program with no dependencies; I read its code before I start it |

I recommend yes to `resvg` and sembl, and to hold `vello_cpu` until spike 3 says whether we need it.

kitbuf is left out: its Rust crate needs Rust 1.100 and you have 1.95.

## When the round is done

`research/round-1-findings.md`: what held, what broke, and a command for each spike. Then the proposed ADRs, and I stop for you.
