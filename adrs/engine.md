# The engine

Scope: `src/`, `build.sh`, `Cargo.toml`

`e2d` is one program. It reads scenes, draws them into the pane it runs in, and tells the application what the hand did. [docs/PAGE.md](../docs/PAGE.md) is the interface in full, and the program prints it with `e2d page`. The reasons, with the options that lost, are in [.github/adrs/001-engine-2d/adrs](../.github/adrs/001-engine-2d/adrs).

## A general engine of shapes, text, light and motion

- A scene is a tree of nodes as JSON: `group rect circle ellipse arc line polyline polygon path text image particles shader`. `scene.rs` reads and checks it, knows where each node is at a time, and what lies under the pointer. A field that is not known is a mistake, with its place.
- The engine knows no cards, buttons or graphs. Those are JavaScript on top, in `lib/`.
- The words are those that authors know already: SVG and CSS for shapes and paint, the canvas of a browser, Shadertoy for shaders.

## Two ways to write an application, and one scene behind both

- **A script.** `e2d app.js` runs a JavaScript file inside the program, in JavaScriptCore, which is a part of macOS. `prelude.js` gives it `stage`, the node functions, events, `onFrame`, `run`, `onFile` and the rest. There is no `import`, no network and no fence: a script can read and write files and start programs. A saved file starts anew.
- **A program.** `e2d run PROGRAM` starts a program in any language that prints the whole scene as one line of JSON whenever it changes, and reads events as lines. It has less: no `onFrame` of its own, and it cannot ask how large a text is.
- `host.rs` holds both. Three functions of JavaScriptCore that are not in Apple's headers are used: one stops a script after 2 seconds, one tells of failed promises, one tidies the memory of a script. Without the first an endless loop freezes the picture, and without the third a long run fills a gigabyte, which `check/memory.py` sees.
- `build.sh` signs the program with `e2d.entitlements`, since macOS lets JavaScript be compiled to machine code only in a program that says so. That makes scripts about ten times as fast.

## Skia draws on the graphics card, and shaders are our own

- `draw.rs` draws with Skia (the crate `skia-safe`, pinned to one version) into a Metal texture that `gpu.rs` owns. The price is a program of 13 MB and 110 to 260 MB of memory for each scene that is open.
- A node with a shader is a pass of our own on Metal between Skia's drawings. `glsl.rs` reads the author's text in the language of Shadertoy and writes it anew for Metal.
- **The engine protects the machine.** A shader is read before it runs: loops need a counter with a fixed end, `while`, `do` and recursion are refused, and so are more than 100,000 rounds. One that takes more than 200 ms for a picture is stopped. The time is its own: beside each piece an empty one is measured, and only what is more counts, since on a card that others fill even nothing takes 7 ms. A piece that brings it over the limit is drawn once more and the shorter time counts, since a card can stop for a moment.
- It speaks to Metal directly, so it runs on a Mac with an Apple chip only. That is a choice and not something left undone.

## A whole picture each time, and none when nothing moves

- `pane.rs` puts the terminal in raw mode, asks for the mouse in pixels and the size of a cell, and sends each picture by a file, in the graphics protocol of kitty. The picture is not written anew while the terminal still reads it, since that tore pictures into lines.
- The whole pane is one picture. Sending only the changed parts costs 44% less for a small moving sign, but ph showed parts of two moments together.
- A hand and a glide go at 60 pictures a second, what moves by itself at 20, and nothing is drawn when nothing changes. After a minute without a hand or news, frames and motion stop until the next one. `--rest N` changes that minute.
- `spin.rs` is the one exception: what has `spin: true` is drawn whole for one round, and after that only letters change, so a mark that turns for ever costs a few percent of a core.
- A key is answered at once and does not wait for the next beat.
- **The last line can belong to whoever starts e2d.** With `FLOOR_ROW` it shows that text as it is, in place of `stage.foot`. `FLOOR_KEYS` is a list of `[key, from, to, own]`, with the first and last column of each: such a key, or a click between its columns, ends e2d with code 10 and its place in the list, and the application hears nothing. The one marked `own` does nothing. While `stage.typing` is true only the click counts. So several programs share one row of keys without a line of code in each.

## What it costs

In percent of one core, at the size of a large pane, measured on 2026-12-26:

| | The program | ph | Ghostty |
|---|---|---|---|
| A picture that stands still | under 0.5 | 0.2 | 6, as any window |
| An orb that moves, 20 pictures a second | 3 | 4.5 | 35 |

From the hand to the picture leaving e2d it takes about 7 ms. About 20,000 shapes that all move are the limit at 60 pictures a second. The terminal is the dear part, not the drawing.

## Text of several styles, links, copying and folders

- **A text of several styles is a list in `text`** and not a node of its own, so width, align and maxLines hold for it as they are.
- **A link that nobody listens to opens by itself,** only `https`, `http` and `mailto`, and never for a program that prints its scene.
- **`copy` goes through the terminal** (OSC 52) and not through `pbcopy`, so it works from another machine too. A terminal that refuses it says nothing.
- **`onFolder` gives all names and not which file changed.** It looks every half second, as `onFile` does, and leaves out hidden files and what the script wrote itself.

Why: scripts had to work around each of these, and one way in the engine is less than one in every application.

## Known and left

- It does not know when a key is let go, since the terminal does not say so.
- No selecting of text in a scene with the mouse. `copy(text)` and paste work.
- No sound, no physics, no 3D, by choice.
- It was tried in ph in Ghostty only. Ghostty alone should work and nobody has tried it. tmux is not supported: a trial is described in [.github/adrs/001-engine-2d/research/tmux.md](../.github/adrs/001-engine-2d/research/tmux.md).
- A second, slower window on the same ph could still see a torn picture.
- `e2d ... | head` ends with an error of its own.

## The build

`build.sh` does both steps. `make setup` is the only one that reaches the network: it fetches the crates of `Cargo.lock` and a Skia that rust-skia has built into `tmp/`, once, and checks the sha256 of Skia. `make build` is a cargo build into `tmp/target` and is offline for everybody.

The features of `skia-safe` in `Cargo.toml` have to be a set for which rust-skia offers a built Skia, since the archive is named after them. For any other set the crate builds Skia from source, which needs ninja.
