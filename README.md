<h1 align="center"><img src="docs/banner.png" alt="phantom-engine: a 2D engine for terminals" width="820"></h1>

A 2D engine that draws a living scene in a pane of a terminal: smooth shapes, text of every script, light and shaders on the graphics card, with a hand that can point, click, drag and scroll. The engine is one program, `e2d`, written in Rust on Skia. What you write for it is one JavaScript file, or a program in any language that prints its scene as lines of JSON.

![Three applications: disk glides into a folder and out, timeline zooms into two days of sessions, and the dashboard shows 26 sessions as a map that is dragged and brought back.](docs/apps.webp)

```js
const ball = stage.add(circle({ x: 800, y: 400, r: 60, fill: "#ff5e87", glow: 40, draggable: true }));
ball.on("click", () => ball.to({ scale: 1.4 }, 200));
```

![A ball of twelve lines falls, bounces, is thrown up by a click and follows the hand. Then a snake runs through dots of light, eats and grows.](docs/film.webp)

## What you need

- A Mac with an Apple chip. The engine speaks to Metal and to the JavaScript that macOS has built in, so it builds nowhere else. That is a choice.
- Xcode's command line tools (`xcode-select --install`) and [Rust](https://rustup.rs). It is built with Rust 1.95, and older ones are untried.
- A terminal that shows pictures by the graphics protocol of kitty, with its placeholder characters, and tells the mouse to the pixel. **It was tried only in [ph](https://github.com/axsaucedo/phactory), a terminal multiplexer for agent sessions, inside [Ghostty](https://ghostty.org).** Ghostty alone and [kitty](https://sw.kovidgoyal.net/kitty/) should work, and nobody has tried them. **iTerm2 is not supported today.** Version 3.7.9 shows the pictures, but it reached 33 a second where 60 were asked for, on up to 1.9 processor cores, and once it stopped reading after 35 seconds. The Mac was busy when that was measured.
- Python 3 for the applications disk, timeline and monitor. The checks and the films also need numpy and Pillow.

`e2d look` and `e2d test` draw without a screen, so they work in any terminal.

## Install and try

```sh
git clone https://github.com/axsaucedo/phantom-engine
cd phantom-engine
make setup     # once: fetches Skia, 16 MB, and the crates, into tmp/ and nowhere else
make build     # makes tmp/target/release/e2d, without the network
```

`make setup` checks the sum of the Skia that it fetches, which [rust-skia](https://github.com/rust-skia/rust-skia) has built, so neither ninja nor the source of Skia is needed. Use `make build` and not `cargo build`: it also signs the program so that macOS lets it compile JavaScript, and without that scripts are about ten times slower.

In any terminal, a picture of a scene at several moments and sizes, with hints at what is wrong:

```sh
tmp/target/release/e2d --out tmp/look.png look docs/ball.js
```

The narrow panel of 60x41 cells stays empty here: the ball takes its place from the width at the start and does not follow a pane that shrinks.

In a pane of ph in Ghostty, the real thing. Ctrl-c ends each. In tmux they start too, and show only placeholder characters:

```sh
make run A=docs/ball.js                             # a ball that bounces. Save the file, and it starts anew
make gallery                                        # every component, page by page
make towers                                         # a tower defence game
make snake                                          # the snake. A game is kept when you quit
make dashboard A="--data apps/dashboard/data/27.json"  # sessions as a map, made up
make disk A=examples/disk/made.json                 # where the space of a folder goes, with a made-up folder
make timeline A="--data examples/timeline/sample.json"  # what agents did over two days, made up
make monitor                                        # a made build as it happens
```

[WALKTHROUGH.md](WALKTHROUGH.md) explains the idea, how to write an application and how to check it, with pictures. [docs/PAGE.md](docs/PAGE.md) is the whole interface on one page, and `tmp/target/release/e2d page` prints it. Below, `e2d` stands for that whole path. [CHANGES.md](CHANGES.md) says what is gone or at another place, for whoever built on an earlier state.

## What is built on it

![A tower defence game: three towers are placed beside the road, and two waves come at double speed.](docs/towers.webp)

Every picture of these films was drawn by the engine itself, without a screen, from the keys and clicks in [docs/film.py](docs/film.py). `make film` draws them again, in some minutes, over the old ones. All names and numbers in them are made up.

The dashboard and the snake are in `apps/`, with the gallery of the components. The other four are in `examples/`: they show what can be built, and each has a README and a test too.

| Application | What it is | Needs |
|---|---|---|
| [dashboard](apps/dashboard/README.md) | the sessions of ph as a map, and who waits | ph, or a made list |
| [timeline](examples/timeline/README.md) | the sessions of Claude Code over hours and days | session files under `~/.claude/projects`, or a made file |
| [disk](examples/disk/README.md) | where the space of a folder goes | the scanner [phootprint](https://github.com/axsaucedo/phootprint), or a saved export of ncdu |
| [monitor](examples/monitor/README.md) | a run of make as it happens | make |
| [towers](examples/towers/README.md) | a tower defence game with three levels | nothing |
| [snake](apps/snake/README.md) | the snake, for a pane beside agents that work | nothing |

## What works

- Shapes with the words of SVG and CSS: rectangles, circles, arcs, lines, polygons, any path, gradients, dashes, glow and blend modes
- Text of all scripts, wrapped and measured, in one style or several, with links in it, images, particles, and a canvas as in a browser
- Shaders written as on Shadertoy, read before they run so that one without an end cannot stop the screen
- Events on any node: click, drag and drop, wheel, keys, paste. A node with `draggable: true` follows the hand by itself
- Motion by `to`, by `animate` without code, or in each frame. Nothing is drawn and nothing is spent while nothing moves
- Files that are watched, programs that are run, and a second door for any language: print the scene as JSON
- Components in JavaScript on top: buttons, fields, lists, menus, dialogs, and the cards and links of a map
- `e2d look` and `e2d test`, with which an author, or an agent, sees and tries its own work without a screen

## What is missing on purpose

- Any system but macOS on an Apple chip
- Sound, physics and 3D
- A fence round scripts. See the next part
- Selecting text in a scene with the mouse. A script can copy with `copy(text)`, and paste works
- A library for Python. A program in another language prints JSON and gets less than a script: no `onFrame`, and it cannot ask how wide a word is

Not there yet: it does not know when a key is let go, tmux is not supported, and no terminal but ph in Ghostty was tried.

## Take care: an application is a program

A JavaScript file that e2d runs has all the rights of whoever runs it: it can start any program, read and write any file, and read the environment, and it is read again each time the file changes. So run somebody else's application as you would run their shell script, and read it first. A program behind `e2d run` has the same rights. Only the scene that it prints is data.

## How it is checked

There are 43 checks in `check/`. `make test` runs 34 of them, and the nine of the examples too when something in `src/` or `lib/` differs from main. It has two halves: `make test-plain` measures no time and can run beside other work, and `make test-timed` needs a quiet machine for some minutes. Each drives the real program from outside: in its test mode, in a pseudo terminal of its own, and four of them in a real ph of their own. Each says where its expected answers come from.

The last full run is of 28 December 2026, with ph and phootprint there: all 42 of that day passed, in one run of 14 minutes on a quiet machine.

- Those of `make test-timed` can fail on a busy machine, so run them alone then.
- `tears`, `projects`, `spin_ph` and the last part of `dashboard` need ph, and `disk_scan` needs phootprint. Without it they fail and name it.
- Whether a scene looks right and whether dragging feels right, no check can say.
- The tests of an application find what its author thought of. So each application was also tried with odd data by a reader who had not built it.

```sh
make test            # about ten minutes
make test C=guard    # one check
make test-examples   # those of the four examples
make test-all        # all 43, whatever has changed, with a count at the end
make lint            # clippy, ruff and shellcheck
```

[adrs/](adrs/README.md) has the architecture as it is today, and [.github/adrs/](.github/adrs/README.md) the notebook of how it came to be.

## License

[Apache-2.0](LICENSE). The engine draws with [Skia](https://skia.org) and runs scripts in JavaScriptCore, and is not part of either project. [NOTICE](NOTICE) says what comes from where.
