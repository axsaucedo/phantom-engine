# Getting started with e2d and its four projects

**Read this in a ph pane, with a second pane beside it for the commands.** A fresh agent that built nothing here got through all of it on 2026-12-26 at 07:08 UTC, for the second time. The first time took ten minutes. It worked in a ph of its own with a stand-in for the window. It could not try real Ghostty, a real agent in the tab (it used a small stand-in program), and how things look and feel to a person. Parts 1 to 3 and the tables of home and timeline were changed after that, and another fresh agent got through them at 07:49 UTC. The last small changes that it asked for came after it.

## 1. What it is

`e2d` is an engine: a program that draws a moving, clickable 2D scene inside a terminal pane. A project says what is in the scene, and e2d does the drawing, the motion and the mouse. Four projects stand on it: **home** (your agents, alive in a tab), **timeline** (what your agents did), **disk** (where the space of a folder goes) and **monitor** (a run of make as it happens).

This is home, with twelve made-up agents. Amber waits for you, red failed, green is done, blue and pink work, and pale is idle.

![The map of the agents](docs/pictures/home-map.png)

**What is written in what.** The engine is not JavaScript. It is a program in Rust, and it draws with Skia, a drawing library that Chrome uses too. JavaScript is one of two ways to write a *project* for it:

- **A JavaScript file.** e2d runs the file inside itself, with the JavaScript that macOS has built in. There is no Node, no browser and nothing to install.
- **A program in any language,** for example Python, Go or a shell script. e2d starts it, and the program prints its scene as text: one line of JSON for the whole scene, each time that something changes (monitor also once a second, for its clock). Clicks and keys come back to it as lines of JSON.

Why both? A JavaScript file sits inside the engine, so it can move things in every picture and answer the hand at once. JavaScript was chosen because agents write it well from memory, and because it is on every Mac already. The second way is for something that exists in another language, or that changes only now and then.

| Project | Way | Where its facts come from |
|---|---|---|
| home | JavaScript file, `home.js` | asks ph for its agents, once a second |
| timeline | JavaScript file, `timeline.js` | a small Python helper reads the session files |
| disk | JavaScript file, `disk.js` | a small Python helper adds up the folder |
| monitor | Python program, `monitor.py`, that prints scenes | runs make itself and listens to it |

## 2. How it fits together

A project knows nothing about terminals, and e2d knows nothing about agents or folders. Between them go only a scene (a list of shapes, texts and lights) and what the hand did.

```mermaid
flowchart TD
    facts["What it shows<br/>ph, sessions, a folder, make"]
    project["A project<br/>home, timeline, disk, monitor"]
    engine["e2d, the engine<br/>draws, and knows what is hit"]
    pane["ph, then Ghostty<br/>the pane and the window"]
    agent["An agent that builds a project"]
    facts -->|facts| project
    project -->|a scene of shapes| engine
    engine -->|clicks, keys, sizes| project
    engine -->|whole pictures| pane
    pane -->|mouse and keys| engine
    engine -->|a sheet and hints| agent
    agent -->|mends the code| project
```

A sheet, in the diagram, is one picture with several moments and sizes of a scene. An agent looks at it as you would look at the screen.

If you see only the text of the diagram above and no boxes, here it is as a picture:

![The parts and what flows between them](docs/pictures/parts.png)

What happens when you click a card, from top to bottom. It takes about 7 ms from your hand to the new picture leaving e2d.

```mermaid
sequenceDiagram
    participant you as You
    participant ph as ph
    participant engine as e2d
    participant project as The project
    you->>ph: click
    ph->>engine: the place in pixels
    Note over engine: which shape is there?
    engine->>project: click on the card "parser"
    Note over project: chooses the card, the side shows its words
    project->>engine: what changed in the scene
    Note over engine: draws the whole picture on the graphics card
    engine->>ph: the picture
    ph->>you: shown in the window
    Note over engine: nothing moves any more, so no more pictures and no cost
```

## 3. Get started

You need: a large pane of ph in Ghostty, on this Mac. Rust and Python are here already, and nothing is downloaded. Each command works from any folder.

**First, is all there?** Under a second.

```sh
make -C engine-2d setup
```

```
cargo 1.95.0 (f2d3ce0bd 2026-03-21)
all is there
```

**Then see it.** This starts home, the project that shows your agents, but with made-up agents, so that there is something to see at once. It builds what is needed first, which takes a second, since it is built already.

```sh
make -C engine-2d home A="--data apps/home/agents/12.json"
```

`12.json` is that list of twelve made-up agents: their names, what each does and which of them wait. It is made up, for trying home and for the checks. The engine did not make it, and you never need such a file. Without `A=...`, home asks your ph once a second which agents run, and shows those. If none run, the orb is purple and says "No agents are open".

You should see the orb. It moves, and two small amber lights go round it, one for each agent that waits for you.

![The orb](docs/pictures/home-orb.png)

Press **Space**: the map comes. Press **Tab**: it goes to the first that waits, `parser`, and the side says what it wants. Now it looks like the picture at the top of this page. Press **Space** again to go back. Enter would go to the pane of an agent, but these have none. **Ctrl-c** ends it and gives you the terminal back.

## 4. Features, one by one

### Home: your own agents in a tab

It opens a tab with a shell or an agent at the left and home at the right. If the tab is there already, it goes to it.

```sh
make -C engine-2d tab
```

You should see the orb of the agent at the left. Until an agent runs there, it is a plain shell and the orb is idle. **Your keys go to the left pane first. Click the orb once: that opens the map, and from then on Space, Tab and the others reach home.** The pane is narrow, so the list of who waits stands below the map and not beside it. Ctrl-c ends home once you have clicked it, and the same command brings it back. **Take care:** without the click, Ctrl-c goes to the left pane and can end the agent there.

To start with an agent, put its command in front, when the tab is not open yet. This starts the program `claude` itself, and not a shell function of yours with that name. Nobody has tried it with the real one:

```sh
HOME_COMMAND=claude make -C engine-2d tab
```

The orb is one agent and the map is all of them:

| The orb | means |
|---|---|
| breathes, purple | the agent is idle |
| swirls, blue | it works |
| pulses, amber | it waits for you |
| calm, green | it is done |
| shivers, red | it failed |
| small lights round it | one for each other agent that waits |

| On the map | means |
|---|---|
| a card | an agent, below the one that opened it |
| an amber link | leads to one that waits |
| the side | who waits, with the longest wait at the top |

| Key | Hand | |
|---|---|---|
| Space | click the orb | the map, and back |
| Tab | click in the list at the side | the next that waits for you |
| arrows, or h j k l | click a card | choose an agent, and read all that it says |
| Enter | click it again | **go to its pane** |
| + - | wheel | zoom |
| | drag | move the ground |
| F | | see all of them |
| Escape | click the ground | let go. Escape once more goes back to the orb |

Verified: run by a fresh agent on 2026-12-26, with twelve made-up agents and every key, and `make tab` with two stand-in agents, where Enter went to the right pane. Nobody has seen it with real agents that work, wait and fail.

### Timeline: what your agents did

One lane for each session of Claude Code, grouped by project, for the last 7 days. It reads the session files and never writes to them. The first start takes about ten seconds, and later ones about one, since it keeps a small summary of each file in `~/Library/Caches/e2d-timeline`.

```sh
make -C engine-2d timeline
```

To see it with made-up sessions first:

```sh
make -C engine-2d timeline A="--data apps/timeline/sample.json"
```

Press **j**, then **Enter**, for the story of the first session:

![A session and its story](docs/pictures/timeline-story.png)

| In a lane | means |
|---|---|
| a small pink light above | you asked something |
| dark purple | the agent works |
| bright purple | it calls a tool. One call is a thin tick, and calls close together make one block. Zoom in to see each |
| red at the foot | the part of those calls that failed |
| a thin line | nothing happened |
| amber | it waits for you |

| Key | Hand | |
|---|---|---|
| + - | wheel | zoom, from all days to a minute |
| h l | drag | earlier and later |
| j k | | choose a lane |
| page down, page up | wheel over the names | move the list, when there are more lanes than fit |
| a | | from one thing that you asked to the next |
| Enter | click | the story of a session, and Escape closes it |
| / | click the field | find a project or words of what you asked |
| n p | point at it | from mark to mark, with what it was |
| 0, Space | | all of it, and back to now |

Ctrl-c ends it.

Verified: run by a fresh agent on 2026-12-26, every key with the made-up sessions, and the start with the real ones.

### Disk: where the space goes

Blocks inside blocks, each as large as what it holds. The colour is the kind of file. It only reads, and it cannot delete.

```sh
make -C engine-2d disk A=engine-2d
```

Put any folder after `A=`. A made-up one, the same as in the picture:

```sh
make -C engine-2d disk A=apps/disk/made.json
```

![Blocks as large as what they hold](docs/pictures/disk.png)

| Key | Hand | |
|---|---|---|
| arrows, or h j k l | point at a block | its path, size and share |
| Enter | click | go in |
| Escape | click a name at the top | go out |
| / | click "find" | find by a part of the name |
| c | click "path" | show the path as a shell takes it. It is not copied |
| r | click "scan again" | scan again, and stay where you are |

Ctrl-c ends it.

Verified: run by a fresh agent on 2026-12-26, all of the table on the made-up folder. On this repository it only started it and looked. An earlier agent reported that 2,555 folders have the same size as in `du`, to the byte.

### Monitor: a run of make as it happens

Each step is a card that lights up when it runs. Below stands what it says. Your makefile stays as it is. `monitor.py` ends with the same code as make (`make monitor` always ends with 0, since it is only for looking).

A made-up build that fails on purpose, 13 seconds:

```sh
make -C engine-2d monitor A="-j3 -f apps/monitor/demo.mk FAIL=1"
```

While it runs:

![A build that runs](docs/pictures/monitor.png)

And at the end. The red one is chosen for you, with the line that says why:

![A build that failed](docs/pictures/monitor-failed.png)

For a real makefile, start it in the folder of that makefile with what you would give to make, or name the folder with `-C`. This one is ours and takes about two seconds:

```sh
python3 apps/monitor/monitor.py -C engine-2d test C=disk
```

You should see two green cards, `build` and `test`, and `0 failed` below. **Take care:** this one runs the real thing.

| Key | Hand | |
|---|---|---|
| arrows, or h j k l | click a card | choose a step and read what it said |
| Tab | | the next that runs, or that failed |
| Escape | click on "follow" | let go of the step, and follow what runs |
| Enter | click the words | the whole pane for the words, and back |
| m | | what make itself said |
| r | | run it again, when it is over |
| q | | end, with all that make has started |

Verified: run by a fresh agent on 2026-12-26, all of the table with the made-up build. The real one it ran, looked at and ended. After `q` in the middle of a run nothing of make was left.

### Write your own

Paste this. It writes a scene of eight lines and starts it.

```sh
cat > tmp/hello.js <<'END'
stage.add(text({ x: 800, y: 90, text: "Drag me, or click", fontSize: 56, align: "center", fill: "#f1eaff" }));
const ball = stage.add(circle({ id: "ball", x: 800, y: 500, r: 90, fill: "#a870ff", glow: 60, draggable: true }));
ball.on("click", async () => {
  ball.fill = "#ff5e87";
  await ball.to({ scale: 1.5 }, 200);
  await ball.to({ scale: 1 }, 600, "elastic");
  ball.fill = "#a870ff";
});
END
make -C engine-2d run A=tmp/hello.js
```

You should see a purple ball. Drag it. Click it, and it swells, turns pink and springs back. Leave it open, change `#a870ff` in the file from another pane (it stands there twice) and save: the scene starts anew with the other colour, and the ball is back in the middle. Ctrl-c ends it.

All that one can use stands on one page, `docs/PAGE.md`.

Verified: run by a fresh agent on 2026-12-26, also the change of colour while it runs.

### Agents see what they made

This is how an agent works on a scene without a screen, and why the four projects could be built by agents. It looks from all sides at once, in about a second:

```sh
tmp/target/release/e2d look --out tmp/hello.png tmp/hello.js
```

```
scene: 3 nodes on a stage of 1600 by 1000, in a pane of 2352 by 1470 pixels
time: 1.2 ms a frame, 0.1 of them for the application and its scene
hints: none
motion: at rest, which costs nothing
picture: tmp/hello.png (1500 by 912)
```

The picture has three moments above and three sizes of panes below:

![The sheet that an agent sees](docs/pictures/hello-look.png)

A hint is something that a careful person would point at: letters too small, words cut off, a button too small to hit. Then it tries the hand, on a clock of its own, so it takes no time:

```sh
printf 'click ball\nwait 200\nexpect ball fill "#ff5e87"\nwait 1000\nexpect ball fill "#a870ff"\nexpect rest\n' | tmp/target/release/e2d test tmp/hello.js
```

```
event: {"id":"ball","type":"pointerdown","x":800.0,"y":500.0}
event: {"id":"ball","type":"pointerup","x":800.0,"y":500.0}
event: {"id":"ball","type":"click","x":800.0,"y":500.0}
ok: ball fill #ff5e87
ok: ball fill #a870ff
ok: rest
```

Verified: run by a fresh agent on 2026-12-26. Two more agents built an application of their own from the page alone.

### The lines across the picture are gone

In the first trials (two moving pictures, a storm and waves) you saw lines across a zoomed pane. The program wrote a new picture into a file that the terminal was still reading. Now it waits until a file has been read. Open any project, zoom its pane and drag something: no lines should come.

The check that looks for them opens a ph of its own, zooms and resizes it, and reads each picture. It takes about 35 seconds:

```sh
python3 check/tears.py | tail -1
```

```
all pictures are whole and in place
```

Verified: run by a fresh agent on 2026-12-26, which also zoomed and dragged home: 209 pictures, none torn. In a real Ghostty window the builder counted 0 torn in 389, and 1 in 292 the old way. Nobody has looked with their eyes yet.

## 5. Decisions made without you

| The question | What was chosen | The alternative | How to undo it |
|---|---|---|---|
| How often does it draw? | 20 pictures a second for what moves by itself, 60 under your hand, none at rest | 60 always, which costs Ghostty much more | `HOME_FPS=60` in front of `make ... home`, or `stage.fps = 60` in a scene |
| The orb sharp or cheap? | Sharp. It costs Ghostty 35% of a core while it moves | Half size, softer, 19% | `F=--half`, as in question 4 below |
| Send only what changed? | No, always the whole picture | Cut the picture into 4 strips and send only those that changed: 44% cheaper for a small sign that turns, but ph sometimes shows strips of two moments | Once ph holds pictures until a frame ends. [The numbers](.github/adrs/001-engine-2d/learnings/speed-learnings.md) |
| When does it rest? | One minute without a hand or news stops all motion | Never | `make -C engine-2d run A="apps/home/home.js --data apps/home/agents/12.json" F="--rest 5"` stops the orb after 5 seconds, and any number does |
| How often does timeline read? | Every 15 seconds, and once a minute after five minutes without a hand | Always every 15 seconds, 4 to 5% of a core | `300000` in `apps/timeline/timeline.js` |
| What runs at the left of the tab? | A shell | An agent | `HOME_COMMAND`, or change `apps/home/open.sh` |
| What colour is media in disk? | Magenta, since red means failed | Red | the kinds in `apps/disk/disk.js` |

The smaller ones are in `DECISIONS.md`.

**These wait for you.** A word is enough for each.

1. **Should `q` end timeline and disk too, as it does monitor?** I say yes. Home stays, since it is meant to be always on.
2. **Should F show all everywhere?** It is F in home and 0 in timeline. I say yes, and 0 goes on working.
3. **Should the wheel zoom in monitor too?** It moves the graph there and zooms in home and timeline. I say yes.
4. **Does the orb stay sharp?** I say yes. Try these one at a time, with Ctrl-c between them. The first is the smoothest, the second how it is, the third the cheapest:

   ```sh
   HOME_FPS=60 make -C engine-2d home A="--data apps/home/agents/12.json"
   make -C engine-2d home A="--data apps/home/agents/12.json"
   make -C engine-2d run A="apps/home/home.js --data apps/home/agents/12.json" F=--half
   ```

5. **May the note about pictures go to ph?** `PH-FEEDBACK.md` has it. With it, moving panels would cost almost half. I say yes.

## 6. Known limits and what nobody verified

- **Nobody has judged the look or the feel of the drag by eye and hand.** Machines measured them, and agents looked at pictures. That is yours.
- **Only this Mac, only ph in Ghostty.** Without ph, other terminals were not tried.
- **Real Ghostty was tried for lines with the engine, not with each finished project.** There it was 0 torn pictures in 389. The projects were tried in a stand-in for the terminal.
- **Timeline counts 0.14% too many calls** (33,582 against 33,534 by hand). A question for permission does not show as waiting, since the files do not mark it.
- **Home says "since before 09:12"** for what was so before it started, since ph does not tell the time. With 80 agents in a very small pane the map has no names.
- **Monitor** does not show the steps of a make whose words go through a pipe, and does not heed a `SHELL` set for one target alone.
- **Disk** shows a bare number where "199 smaller" has no room, and one file alone is one large grey block.
- **A fresh copy of the repository does not build,** since the approved downloads lie in `tmp/`, which is not in git. `make setup` says what is missing.

## 7. Where to read more

- [README.md](README.md): the engine on half a page.
- [docs/PAGE.md](docs/PAGE.md): all that a scene can do, for people and agents.
- [apps/home](apps/home/README.md), [apps/timeline](apps/timeline/README.md), [apps/disk](apps/disk/README.md), [apps/monitor](apps/monitor/README.md): each project with all of its keys.
- [STATUS.md](STATUS.md): what landed and what it costs.
- [DECISIONS.md](DECISIONS.md): what was chosen without you, and how to undo each.
- [.github/adrs/001-engine-2d](.github/adrs/001-engine-2d): the design record, with research, decisions, plan and learnings.
- [PH-FEEDBACK.md](PH-FEEDBACK.md): what would help in ph.
- [src](src) is the engine, [apps](apps) the projects, [check](check) the 21 checks: `make -C engine-2d test` runs them all in about ten minutes.
