# A walk through e2d

This page says what e2d is, why it is built this way, and how to build something with it. Every command is run from the root of the repository, after `make setup` and `make build`. [README.md](README.md) says what the build needs.

## What it is

`e2d` draws a moving, clickable 2D scene inside a terminal pane. **Think of a web browser.** A browser is a large program, written once, and a page is a small file that it opens. e2d is that for a terminal pane, with no HTML and no network. A page here is a list of shapes, texts and lights, which we call a **scene**.

- **The engine** is one program of 13 MB, from about 5,300 lines of Rust. You never change it to build something.
- **An application** is most often one JavaScript file, or a few of them, that the engine runs. It can also be a program in any language that prints its scene.

![The parts and what flows between them](docs/pictures/parts.png)

This is one of them, the dashboard, with 26 made-up agents. Amber waits for you, red failed, green is done, a ring that turns works, and pale is idle.

![The map of the agents](docs/pictures/dashboard.png)

## The big decisions

- **A general engine, not a kit for diagrams.** It knows shapes, text, light and motion. A card or a graph is JavaScript on top, so a new idea needs no change in the engine.
- **Skia draws, on the graphics card.** A panel of moving waves took 93% of a processor core with drawing of our own, and takes 8% with Skia. The price is a larger program, and 110 to 260 MB of memory for each open scene.
- **Mac only.** It speaks to Apple's graphics directly, and runs scripts in the JavaScript that macOS has built in. This is a choice.
- **JavaScript, with the words of the web.** The authors are mostly agents, and they write `circle` with `x`, `y`, `r` and `fill` from memory. Words of our own would have to be taught each time.
- **A second door for every other language.** A program prints its scene as JSON. It gets less than a script, and costs the engine little.
- **A whole picture each time, and none when nothing moves.** Up to 60 pictures a second under your hand, 20 for what moves by itself, and none at rest.
- **Checking is a part of the engine.** An agent has no eyes on your screen, so the engine runs a scene without one, clicks in it, and says what is wrong.

The reasons in full, with the options that lost, are in [the decision records](.github/adrs/001-engine-2d/adrs).

## Write one

This is a complete application. A ball falls and bounces, you can drag it, and a click throws it up and counts.

```js
const ball = stage.add(circle({ id: "ball", x: stage.width / 2, y: 200, r: 60, fill: "#ff5e87", glow: 40, draggable: true }));
const label = stage.add(text({ x: stage.width / 2, y: 40, text: "0 hits", fontSize: 40, align: "center" }));
let speed = 0, hits = 0;
onFrame((t, dt) => {
  if (pointer.down) return;
  speed += 1800 * dt; ball.y += speed * dt;
  const floor = stage.height - 100;
  if (ball.y > floor) { ball.y = floor; speed *= -0.8; }
});
ball.on("click", async () => {
  speed = -900; label.text = ++hits + " hits";
  await ball.to({ scale: 1.4 }, 100);
  ball.to({ scale: 1 }, 500, "elastic");
});
```

- **`stage`** is what the pane shows. It is there before your file runs, as `document` is in a browser, and so are `circle`, `text` and `onFrame`. There is nothing to import.
- **`ball`** is a living thing: change `ball.y`, and it stands elsewhere. `draggable: true` is all that it takes to follow your hand.
- **`onFrame`** is called for each picture, and `dt` is the time since the last one in seconds. Without it, and with no motion, nothing is drawn.
- **`ball.on("click", ...)`** says what a click does. A click goes to the shape, then to the group round it, as on a web page.
- **`ball.to(...)`** glides there in so many milliseconds, and can be waited for.

Start it, change the file in another pane, and each time you save it starts anew:

```sh
make run A=docs/ball.js
```

**All other words are on one page,** [docs/PAGE.md](docs/PAGE.md), which `e2d page` prints. It is all that an agent reads before it builds, and it has an example of the second door in Python.

**Facts come from outside.** A script starts a program with `run("ph", "ls", "--json")`, or hears of a changed file with `onFile("data.json", ...)`. It has no network of its own, so it uses `run("curl", ...)`. It also has no fence: a script can do all that you can do, so run only those that you trust.

**Buttons, fields, lists, menus and dialogs are finished.** `load("ui.js")` brings them, and you say what is there but no colour, size or place. `load("map.js")` adds the parts of a map of sessions. [lib/ui.md](lib/ui.md) and [lib/map.md](lib/map.md) say how, and `make gallery` shows all of them.

**A skill for agents** says when to take e2d, how to work, and what has to be true before they say "done". To give it to Claude Code, link it once:

```sh
mkdir -p ~/.claude/skills
ln -s "$PWD/skills/e2d" ~/.claude/skills/e2d
```

## Check it without a screen

![The loop of an agent](docs/pictures/loop.png)

**`e2d look app.js`** writes one picture of several moments and several sizes of a pane, and prints what a program can read: each mistake with its line, hints, what a frame costs, and whether the scene rests.

![What an agent looks at](docs/pictures/hello-look.png)

**`e2d test app.js < app.test`** does what a list of commands says, on a clock that only the commands move:

```
expect text "60.0% of work"
key l
wait 300
expect text "30.0% of work"
expect rest
```

It also answers questions: `tree` prints every shape with its values, `changes 500` what is another half a second later, and `js items.size` whatever you ask the running script.

A test finds only what its author thought of. So after each piece of work, somebody who did not build it tries to break it, with data of their own.

## What happens at a click

It takes about 7 ms from your hand to the new picture leaving e2d.

![What happens at a click](docs/pictures/click.png)

## Six applications, and what each taught

| Start | What it is | What it taught |
|---|---|---|
| `make dashboard A="--data apps/dashboard/data/27.json"` | the sessions of ph as a map, and who waits | What is cheap is not a faster picture but none at all. The marks that turn are sent once |
| `make snake` | a small game beside your work | A game that rests costs nothing, so it can stay open |
| `make towers` | a tower defence game | Even a game is nearly half user interface, which led to the components |
| `make timeline A="--data examples/timeline/sample.json"` | what your agents did | One `path` with all marks of a colour is cheap, also with 100,000 of them |
| `make disk A=examples/disk/made.json` | where the space of a folder goes | One file name with a broken letter made the whole picture fail |
| `make monitor A="-j3 -f examples/monitor/demo.mk FAIL=1"` | a run of make as it happens, a Python program | The second door was the weakest part of the engine, and most of its faults came out here |

Each has a README with all of its keys: [dashboard](apps/dashboard/README.md), [snake](apps/snake/README.md), [towers](examples/towers/README.md), [timeline](examples/timeline/README.md), [disk](examples/disk/README.md), [monitor](examples/monitor/README.md).

![The tenth wave of towers](docs/pictures/towers.png)

![A session and its story in timeline](docs/pictures/timeline-story.png)

![Blocks of disk, as large as what they hold](docs/pictures/disk.png)

![A build that failed, in monitor](docs/pictures/monitor-failed.png)

## What we learned

- **One page is enough for an agent.** With words that it knows from the web, it writes a working scene without an example of ours.
- **The terminal is the dear part, not our drawing.** Ghostty's cost follows the number of dots a second. So the best picture is the one that is not sent.
- **Send whole pictures.** Sending parts saved 44% for a small moving sign, but ph now and then showed parts of two moments together.
- **Who builds does not see what a breaker sees.** It held in every round, up to the last one.
- **Real data breaks what made-up data does not.** Of nine faults that agents found in disk and timeline, at least seven needed odd data or an odd size of the pane.
- **Most of what we build is user interface,** also when it is a game.
- **The engine must protect the Mac.** It refuses a shader whose end it cannot see, and stops a script after 2 seconds.

## Limits

- **About 20,000 moving shapes** at 60 pictures a second. Shapes that stand still are cheap.
- **It does not know when you let go of a key,** since ph drops that. For a game in which you hold an arrow to run, it is a real gap.
- **No selecting of text in a scene with the mouse.** A script can copy with `copy(text)`, and paste works.
- **No sound, no physics, no 3D, and no library for Python.** This is by choice.
- **Tried only in ph in Ghostty.** Ghostty alone should work, and nobody has tried it. iTerm2 is too slow today. tmux works in [a trial](.github/adrs/001-engine-2d/research/tmux.md), and not yet in e2d.

## What could come next

| | What | Why |
|---|---|---|
| 1 | Only the changed part of a picture, once the terminal can wait | Up to 44% cheaper for small motion |
| 2 | tmux | The trial in tmux works |
| 3 | A key that is let go | Begins in the terminal |

## Where to read more

- [adrs/](adrs/README.md): the architecture as it is today.
- [.github/adrs/](.github/adrs/README.md): how it came to be, with [what the components showed](.github/adrs/002-agent-tools/learnings/ui-layer.md), and what we learned about [checking](.github/adrs/001-engine-2d/learnings/verification-learnings.md) and [speed](.github/adrs/001-engine-2d/learnings/speed-learnings.md).
