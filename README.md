# engine-2d

`e2d` draws a living 2D scene in a pane of a terminal: smooth shapes, letters and light on the graphics card, with a hand that can point, click, drag and scroll. The engine is written in Rust and draws with Skia. What you write for it is one JavaScript file, which the engine runs inside itself, or a program in any language that prints its scene as lines of JSON. It is made for ph in Ghostty on a Mac with an Apple chip.

```js
const ball = stage.add(circle({ x: 800, y: 400, r: 60, fill: "#ff5e87", glow: 40, draggable: true }));
ball.on("click", () => ball.to({ scale: 1.4 }, 200));
```

**New here? Start with [GETTING-STARTED.md](GETTING-STARTED.md).**

## Build it

You need a Mac with an Apple chip, Xcode's command line tools and Rust. It is built with Rust 1.95, and older ones are untried. In the folder of this repository:

```sh
make setup    # once: fetches Skia, 16 MB, and the crates, into tmp/ and nowhere else
make build    # makes tmp/target/release/e2d, without the network
make gallery  # shows the components, in this pane. q ends it
```

`make setup` checks the sum of the Skia that it fetches, which rust-skia has built, so neither ninja nor the source of Skia is needed. Use `make build` and not `cargo build`: it also signs the program so that macOS lets it compile JavaScript, and without that scripts are about ten times slower.

Four projects stand on it. In a pane of ph:

```sh
make tab        # an agent at the left, and at the right the orb and the map of all agents
make timeline   # what the agents did over hours and days
make disk       # where the space of a folder goes. It needs the program disk-usage, named by DISK_USAGE
make monitor    # a run of make as it happens
```

- `docs/PAGE.md`, or `e2d page`, is all that a person or an agent needs to write for it.
- `e2d look app.js` gives one picture with moments, sizes and hints, and `e2d test app.js` tries it by commands. So an agent sees what it made.
- `apps/` has the projects, each with a README, `lib/widgets.js` has cards, links and boards, and `check/` has the checks: `make test`.
- `.github/adrs/001-engine-2d/` says why it is as it is, and `STATUS.md` where it stands.
