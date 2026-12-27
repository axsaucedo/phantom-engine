# engine-2d

`e2d` draws a living 2D scene in a pane of a terminal: smooth shapes, letters and light on the graphics card, with a hand that can point, click, drag and scroll. The engine is written in Rust and draws with Skia. What you write for it is one JavaScript file, which the engine runs inside itself, or a program in any language that prints its scene as lines of JSON. It is made for ph in Ghostty on a Mac with an Apple chip.

```js
const ball = stage.add(circle({ x: 800, y: 400, r: 60, fill: "#ff5e87", glow: 40, draggable: true }));
ball.on("click", () => ball.to({ scale: 1.4 }, 200));
```

**New here? Start with [GETTING-STARTED.md](GETTING-STARTED.md).**

Four projects stand on it. In a pane of ph:

```sh
make -C engine-2d tab        # an agent at the left, and at the right the orb and the map of all agents
make -C engine-2d timeline   # what the agents did over hours and days
make -C engine-2d disk       # where the space of a folder goes
make -C engine-2d monitor    # a run of make as it happens
```

- `docs/PAGE.md`, or `e2d page`, is all that a person or an agent needs to write for it.
- `e2d look app.js` gives one picture with moments, sizes and hints, and `e2d test app.js` tries it by commands. So an agent sees what it made.
- `apps/` has the projects, each with a README, `lib/widgets.js` has cards, links and boards, and `check/` has the checks: `make test`.
- `.github/adrs/001-engine-2d/` says why it is as it is, and `STATUS.md` where it stands.

## What the build needs

A Mac with an Apple chip, Xcode's command line tools and Rust. It is built with Rust 1.95, and older ones are untried. ninja and the source of Skia are not needed: the build takes a Skia that rust-skia has built, 16 MB.

Here the build is offline and takes its parts from `tmp/`, where the approved downloads lie. A fresh copy of the repository has none of them: `make setup` says what is missing.
