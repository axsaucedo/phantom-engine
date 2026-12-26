# Getting started with e2d and its six applications

**What changed since your last reading, up to 26 December 2026, 21:00 UTC:**

- **Faster:** a shape that only moves is handed over as numbers. 10,000 moving dots take 8 milliseconds a picture and not 31 (part 3).
- **`js`:** an agent can ask a running scene anything (part 5).
- **Two new applications:** a tower defence game, and the dashboard beside the phantom, with what it costs (part 7).
- **Proposed, not merged:** finished components such as buttons, lists and menus, a diagram editor built with them, and a skill for agents (part 10).
- **Four questions wait for you** (part 9).

**What was checked:** no fresh reader has been through this version yet. Whatever has not been run says so beside it.

## 1. What it is

`e2d` is a program that draws a moving, clickable 2D scene inside a terminal pane. You, or an agent, write one short file that says what is in the scene, and e2d does the drawing, the motion and the mouse. Six applications are built with it: **home** (your agents, alive in a tab), **the dashboard** (your agents beside the phantom, and who needs you), **timeline** (what your agents did), **disk** (where the space of a folder goes), **monitor** (a run of make as it happens) and **towers** (a game).

This is home, with twelve made-up agents. Amber waits for you, red failed, green is done, blue and pink work, and pale is idle.

![The map of the agents](docs/pictures/home-map.png)

## 2. The idea, and the big decisions

**Think of a web browser.** A browser is a large program, written once. A web page is a small file that the browser opens. The page says "here is a box, and when it is clicked do this", and never how a box is drawn. e2d is that for a terminal pane: e2d is the browser, and a project such as home is the page. There is no HTML in it, and no network. A page here is a list of shapes, texts and lights, which we call a **scene**.

So there are two layers, and they are written in different languages:

- **The engine, e2d, is written in Rust.** It is one program file of 13 MB, from about 5,000 lines of ours. You start it, and you never change it to build something.
- **A project is most often written in JavaScript.** It is a file of 5 to 500 lines, or a few of them,, and e2d runs it.

![The parts and what flows between them](docs/pictures/parts.png)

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


A sheet is one picture of a scene at several moments and in several sizes of a pane. An agent looks at it as you would look at the screen.

**What we built, and what is borrowed.** Ours are the scene, the motion, the mouse, the way a picture gets into the pane, the light effects, and all of the checking. Borrowed are two things: **Skia**, the library with which Chrome draws, and the JavaScript that macOS has built in for Safari.

These are the decisions that shape everything else.

1. **A general engine, not a kit for diagrams.** The first design had six fixed parts, such as cards, links and forms. It lost, since each new idea would have needed a change in the engine. Now the engine knows only shapes, text, light and motion, and a card or a graph is 80 lines of JavaScript on top. The other option was to put web technology into the pane. We ran such a program, PixelGUI: it managed 5 pictures a second of a scene for which ours manages 54.

2. **Skia draws, on the graphics card.** The option that lost was to write all of the drawing ourselves. That would be a program of 2 MB with nothing from others in it, and it ran. But a panel of moving waves took 93% of a processor core, and with Skia it takes 8%. The price is a larger program, 110 to 260 MB of memory, and that we cannot mend a fault inside Skia.

3. **Rust for the engine.** C and Zig were a little faster in one test. But they bring no library that Rust cannot use too, and all that we had was in Rust. It ties the engine to Macs, since it speaks to Apple's graphics directly. **Mac only is a design choice,** which you confirmed on 2026-12-26, and not something left undone.

4. **JavaScript for the projects, and not a language of our own.** Godot, a well-known game engine, has a language of its own, which is pleasant for people who use it for years. Here the authors are agents. They have read more JavaScript for pictures than anything else, so they write it from memory. And every Mac has it built in, so there is nothing to install.

5. **A second door for every other language.** A program in Python, Go or anything else can print its scene as text, and e2d draws that. Having only this door lost, since it is clumsy for smooth motion. Having only JavaScript lost, since some things exist in another language already: monitor is a Python program. Both doors lead to the same scene, and the second costs about 60 lines.

6. **The words are those that agents know already.** A circle has `x`, `y`, `r` and `fill`, as in the pictures of web pages. The option that lost was neat words of our own. Every one of them would have to be taught in each session, and guessed wrong before.

7. **A whole picture each time, and none when nothing moves.** e2d paints the full pane as one picture and hands it to the terminal, up to 60 times a second under your hand, 20 times for what moves by itself, and never when nothing changes. The option that lost sends only the part that changed. It is cheaper for small things, but ph sometimes showed new parts beside old ones. A related fault gave you the lines across the picture in the first trials: the terminal was still reading a picture while the next was written over it. That is mended.

8. **Checking is a part of the engine and not an extra.** An agent has no eyes on your screen. So the engine itself can run a scene without a screen, click in it, and say what is wrong. The options that lost were screenshots of a real window, which are slow and take your focus, and asking you each time. Part 5 shows how it works, and where it is still thin.

## 3. The interface

**Did we build a JavaScript SDK?** No, if you mean a package that you install and import into a program of yours. It is the other way round: your file does not call e2d, e2d runs your file. About forty words are simply there in that file, such as `stage`, `circle`, `text` and `onFile`, as `document` is there in a web page. All of them are explained on **one page** of 127 lines, and that page is what an agent reads before it builds. It is the whole interface:

```sh
tmp/target/release/e2d page
```

**Is this Node?** No. macOS has the JavaScript of Safari built in, as a library named JavaScriptCore, and e2d carries your file into it. So there is no `import`, no npm package and no web page. A file may read and write files, start programs and load other files beside it. It has no network of its own. You decided that this needs no fence for now.

**Does the speed of JavaScript hold the engine back? No, and now we have numbers.** With 10,000 shapes that all move, the script itself takes 0.2 milliseconds a picture. What was slow was our own handing over of the changes, and that is mended:

| Shapes that all move | A picture took | It takes now |
|---|---|---|
| 5,000 | 16 ms | 6 ms |
| 10,000 | 31 ms | 8 ms |
| 20,000 | 65 ms | 17 ms |

60 pictures a second leave 16 milliseconds. So about 20,000 moving shapes are the limit, where it was 5,000. PixiJS, a fast engine for browsers, takes 7 for 10,000 when it draws a shape for each. Nothing changes for you or for an agent.

The program itself has five commands:

| Command | What it does | Who uses it |
|---|---|---|
| `e2d FILE.js` | shows the scene in this pane, and starts it anew when you save the file | you |
| `e2d run PROGRAM` | the same for a program in any language | you |
| `e2d look FILE.js` | makes one picture of it from all sides, and lists what is wrong | an agent |
| `e2d test FILE.js` | clicks, types and drags as it is told, says whether what should happen did, and answers questions about what is inside | an agent |
| `e2d page` | prints the page | an agent |

In the commands of this guide e2d stands with its full path, since it is not installed anywhere else.

**The whole of a small example.** This is a complete project, and the first thing on the page. A ball falls and bounces, you can drag it, and a click throws it up and counts. I have not run it for this guide.

```js
const ball = stage.add(circle({ id: "ball", x: 800, y: 200, r: 60, fill: "#ff5e87", glow: 40, draggable: true }));
const label = stage.add(text({ x: 800, y: 40, text: "0 hits", fontSize: 40, align: "center" }));
let speed = 0, hits = 0;
onFrame((t, dt) => {
  if (pointer.down) return;
  speed += 1800 * dt; ball.y += speed * dt;
  if (ball.y > 900) { ball.y = 900; speed *= -0.8; }
});
ball.on("click", async () => {
  speed = -900; label.text = ++hits + " hits";
  await ball.to({ scale: 1.4 }, 100);
  ball.to({ scale: 1 }, 500, "elastic");
});
```

- **`const ball = ...`** puts a circle on the `stage`, which is what the pane shows. Yes, `stage` is a global that the engine puts there before your file runs, like `document` in a browser. So are `circle`, `onFrame` and the others. The stage is 1600 wide and 1000 high in any pane. `draggable: true` is all that it takes to follow your hand. `ball` is now a living thing: change `ball.y`, and it stands elsewhere.
  It is a circle only because a ball is round. There are also `rect`, `ellipse`, `arc`, `line`, `polyline`, `polygon`, `path` for any outline as in SVG, `text`, `image`, `particles` and `shader`, and `group` to hold several. Many engines cut all of these into triangles and show the corners when you zoom. Skia draws the true curve at every size, so a circle stays a circle.
- **`const label = ...`** puts the words "0 hits" at the top, in the middle.
- **`let speed = 0, hits = 0`** are two plain numbers of our own.
- **`onFrame(...)`** is called for each picture. `dt` is the time since the last one, in seconds.
- **`if (pointer.down) return`** lets the ball rest in your hand while you hold it.
- **`speed += 1800 * dt; ball.y += speed * dt`** is gravity: it gets faster, and moves by its speed.
- **`if (ball.y > 900)`** is the floor: the ball turns round and loses a fifth of its speed.
- **`ball.on("click", ...)`** says what a click does. This is the events framework, and it is small: `click`, `pointerdown`, `pointerup`, `wheel`, `drag` and `drop` on any shape, and `key`, `resize` and `pointermove` for the whole. A click goes to the shape, then to the group round it, as on a web page. The next line throws it upwards and writes the new count.
- **`await ball.to({ scale: 1.4 }, 100)`** makes it larger, in 100 milliseconds, and waits for that. The last line brings it back in 500, with a bounce.

There is no window to open, no drawing, and nothing about terminals.

**The same kind of thing through the second door,** in Python, also from the page, and also not run for this guide:

```python
import json, sys

hits, y, size = 0, 200, {"width": 1600, "height": 1000}

def show():
    print(json.dumps({"width": size["width"], "height": size["height"], "children": [
        {"type": "text", "x": size["width"] / 2, "y": 40, "text": f"{hits} hits", "fontSize": 40, "align": "center"},
        {"type": "circle", "id": "ball", "x": size["width"] / 2, "y": y, "r": 60, "fill": "#ff5e87", "glow": 40, "interactive": True, "transition": 300}]}), flush=True)

show()
for line in sys.stdin:
    e = json.loads(line)
    if e["type"] == "resize": size = e
    elif e["type"] == "click" and e["id"] == "ball": hits, y = hits + 1, size["height"] - y
    else: continue
    show()
```

- **`show`** prints the whole scene as one line of text, in JSON, which is a common way to write data down. e2d reads that line and draws it.
- **`for line in sys.stdin`** waits for what comes back. When you click or change the size of the pane, e2d sends one line that says so.
- **The `if` lines** remember the size of the pane, count a click on the ball, and leave out everything else. Then `show` prints the scene again, all of it. The program never says what changed: e2d sees that by itself, and `"transition": 300` lets the ball glide to its new place.

**Why does Python not have the same `stage`?** You are right that the two doors are not equal. Through the second one there is no `stage`, no `ball.on("click")` and no `onFrame`. A program gets lines of text and has to sort them itself, and it cannot ask how wide a word will be. We built it as the smallest thing that works for every language, in about 60 lines.

A small Python library could give the same words: `stage.add(circle(...))`, `ball.on("click", ...)`, `ball.to(...)`. Under it the same JSON would travel. It is not very complex, perhaps 200 to 300 lines, which is a guess. The real price is that every new word of the engine must be added twice, taught twice and checked twice. And it stays slower for motion in each picture, since every step goes from one program to another and back.

**It is not built, for now.** A trial on 2026-12-26 gave a tool of 137 lines in place of 195, and it was not faster to write. You were "still not super convinced". It can come back when you want more tools in Python.

**Which application uses which door:**

| Project | Written as | Where its facts come from |
|---|---|---|
| home | JavaScript file | asks ph for its agents, once a second |
| the dashboard | JavaScript file | asks ph for its agents, every two seconds |
| timeline | JavaScript file | a small Python helper reads the session files |
| disk | JavaScript file | a small Python helper adds up the folder |
| monitor | Python program | runs make itself and listens to it |
| towers | JavaScript files | has its own rules, and keeps a saved game |

## 4. What building looks like

Take disk, which is in the repository and works. It is three files, and most projects look like this:

| File | Lines | What it is for |
|---|---|---|
| `apps/disk/scan.py` | 143 | gets the facts: it adds up a folder and prints the result. It knows nothing about pictures |
| `apps/disk/disk.js` | 397 | the scene: turns those facts into blocks, and says what clicks and keys do |
| `apps/disk/disk.test` | 224 | the test: clicks and types, and says what must be seen |

**Step 1: get the facts.** The scene starts the helper and waits, while the picture goes on. In disk.js this is one call, shortened here:

```js
const out = await run("python3", here + "/scan.py", source);
root = JSON.parse(out).tree;
```

**Why does JavaScript start Python here?** The script inside e2d draws, and it has no word to walk through a folder. Any program can do that part. We took Python since it is on this Mac, and it could be Go or a shell line. `run` starts any program and gives back what it printed. `here` is the folder of the script. home does the same with `ph ls --json`, once a second.

**Step 2: draw them.** For each folder and file, a function adds a rectangle and a name to the stage, with `rect` and `text`, as in the small example. When you go into a folder, it draws that one. **What draws them:** disk.js only adds them to the stage. After that e2d sees that the stage has changed, and Skia paints it. No line of disk.js draws.

**Step 3: say what the hand does.** This is from disk.js, also shortened:

```js
on("key", ({ key }) => {
  if (key === "r") return scan();
  if (key === "Enter") enter(picked);
  else if (key === "Escape") out();
});
```

`scan`, `enter` and `out` are **not** words of the engine. They are functions that stand further up in disk.js: `scan` is step 1, `enter` goes into the block that is chosen, and `out` goes up one folder. From the engine come only `on`, and which key it was.

**Step 4: watch it while you write.** Start it in one pane, and change the file in another. Each time you save, it starts anew by itself:

```sh
make -C engine-2d disk A=apps/disk/made.json
```

![Blocks as large as what they hold](docs/pictures/disk.png)

**How it reaches the world outside.** There are three ways, and the applications live on them:

- **From JavaScript, start a program:** `run("ph", "ls", "--json")`. This is how home knows your agents.
- **From JavaScript, watch a file:** `onFile("data.json", ...)` is called when somebody else changes it. So an agent can steer a scene by writing a file.
- **From outside, be the program:** monitor runs make itself, and prints scenes about it.

For anything on a network you take one of these, for example `run("curl", ...)`.

**Step 5: look at it.** This is where `e2d look` comes in, before any test. It makes a picture for the agent and lists what is wrong. Part 5 shows it.

**Step 6: write down what must be true.** A test is a list of plain commands. This is the beginning of disk.test, for a made-up folder whose sizes we chose by hand, so that the right answers are known:

```
expect text "1000 MiB"
expect text "12 files"
expect text "60.0% of work"
...
key l
wait 300
expect text "30.0% of work"
```

The last three lines press `l`, which goes to the block at the right, wait 300 milliseconds, and look whether the side now speaks of that block. This runs all of it, in about two seconds:

```sh
make -C engine-2d test C=disk
```

```
== disk
ok    disk.test, 75 expectations
...
0 failed
```

## 5. How an agent checks its work

An agent has no eyes on your screen. So the engine shows it pictures, does what it says, and answers its questions.

![The loop of an agent](docs/pictures/loop.png)

```mermaid
flowchart TD
    write["the agent writes or mends the file"]
    look["e2d look"]
    eyes["a picture: moments and sizes"]
    data["text: mistakes with their line, hints, cost"]
    test["e2d test: clicks, types, asks"]
    facts["text: each shape and value, what changed, ok or wrong"]
    breaker["another agent tries to break it"]
    you["you look and feel"]
    checks["the checks of the engine itself"]
    write --> look
    look --> eyes
    look --> data
    eyes --> test
    data --> test
    test --> facts
    facts -->|something is wrong| write
    facts -->|all is as expected| breaker
    breaker -->|found a fault| write
    breaker -->|found nothing| you
    checks -.->|say that look and test can be trusted| test
```

### What the agent gets back

**Is `look` a picture, or can a program read it? Both.** It writes one picture for the eyes of the agent, and prints lines that it can read:

```
scene: 3 nodes on a stage of 1600 by 1000, in a pane of 2352 by 1470 pixels
time: 1.2 ms a frame, 0.1 of them for the application and its scene
hints: none
motion: at rest, which costs nothing
```

![What an agent looks at](docs/pictures/hello-look.png)

**`test` is also the debugger.** An agent can stop at any moment and ask. `tree` prints every shape with its values, and `find` says where one is:

```
group stage at 0.0,0.0 background="#0d0718" height=1000 width=1600
  text n2 at 800.0,90.0 align="center" fill="#f1eaff" fontSize=56 text="Drag me, or click"
  circle ball at 800.0,500.0 draggable=true fill="#a870ff" glow=60 interactive=true r=90
circle ball from 710,410 to 890,590 on the stage
```

There are also `texts` for all words, `changes 500` for what is another half a second later, `time` for the cost, and `console.log` in the script.

**New: `js` asks the running scene anything.** It runs JavaScript inside the application and prints the answer. This is home with its twelve made-up agents:

```
js [list.length, queue.map(a => a.name)]
js: [12,["parser","ledger"]]
```

`list` and `queue` are variables of home itself. So an agent can see why something did not happen, and not only that it did not. The builder of the game used it more than any other command: it let two made-up players play dozens of whole games in moments, to find out whether the game is fair. It works for applications in JavaScript, so not for monitor. A question that takes more than 2 seconds is stopped, and then the test has to be started again.

**A mistake is told with its place.** I made this one on purpose:

```
wrong: Error: a node has no event "clik". It has: click pointerdown pointerup wheel drag drop. Keys come to on("key", f) (wrong.js:13:11)
```

### Where the tests sit

There are two kinds.

- **Tests of a project,** such as disk.test above. The agent that builds the project writes them.
- **The 25 checks of the engine and the applications.** They run e2d from outside, and ask whether a click hits the right shape, whether a picture arrives whole, whether memory stays flat, whether a loop without an end is stopped. Without them an agent could not trust what `look` and `test` say.

### What is strong, and what is thin

**Strong:** it needs no screen, takes less than a second, runs on a clock of its own, and names each mistake. Fresh agents built all six applications with it, most of them from the page alone.

**Thin:** the tests of a project find only what its author thought of. In every round, a fresh agent with data of its own found faults in applications whose own tests all passed: 15 in the game and 8 in the dashboard.

**So the best tool we have is a habit and not a program:** after each piece of work, somebody who did not build it tries to break it.

### What we tried and did not build

You asked for rich tools for agents. We built a trial of them on 2026-12-26 and measured it with fresh agents:

| Tool | What came of it |
|---|---|
| `js`, to ask a running scene | **Built.** All agents used it again and again |
| `hunt`, random clicks until a rule breaks | Not built. It found two old faults in seconds, but none of nine real ones |
| Going back in time, variants side by side, who set a value | Not built. They worked, and hardly any agent used them |

With the new tools, agents found 19 real faults, and 15 without. That is a thin difference from few runs. So you decided: `js` stays, and real projects show whether more is needed.

## 6. How it fits together, in one click

What happens when you click a card, from top to bottom. It takes about 7 ms from your hand to the new picture leaving e2d.

![What happens at a click](docs/pictures/click.png)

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

## 7. The six applications: what each taught

Each was built to test the engine from another side. Ctrl-c ends each.

### The dashboard beside the phantom: who needs you?

**Tests:** whether a scene can stand beside your work all day and cost next to nothing.

**What you see:** the phantom in the middle, your sessions round it. Who needs you comes into the middle as an amber bubble with its question, and grows the longer it waits. An empty middle means that nobody needs you.

![The dashboard with 27 made-up sessions](.github/adrs/002-agent-tools/learnings/pictures/dashboard.png)

Open it from any pane of ph, at the right of that pane:

```sh
ph new --right -- tmp/target/release/e2d apps/dashboard/dashboard.js
```

**What it costs,** extra beside a talk that stands still. This is for our program, ph and Ghostty together, in percent of one processor core:

| | Extra |
|---|---|
| Nothing happens | 1 to 3 |
| Much changes | 3 to 7 |
| A hand sweeps over it | 26 |

Home takes 26 all the time, since its orb always moves. **Taught:** what is cheap is not a faster picture but none at all. The dashboard draws nothing while nothing changes. It has 319 lines and needed nothing new in the engine. [The whole page about it](.github/adrs/002-agent-tools/learnings/dashboard.md).

### Towers: can it carry a game?

**Tests:** many things that move for minutes, and much that goes on behind the picture.

![The tenth wave](docs/pictures/towers.png)

```sh
make -C engine-2d towers
```

A tower defence game with three levels, a saved game and a table of results. A picture in the largest wave takes 5 to 6 milliseconds, so there is room.

**Taught:** even a game is nearly half user interface. Buttons, lists, a text field and a table took about 315 of its 660 lines, and 10 of its 15 faults were there. That led to the components of part 10. [What it taught](.github/adrs/002-agent-tools/learnings/game-learnings.md).

### Home: is it good enough to be always on?

**Tests:** a shader, live facts once a second, and long hours in a tab.

**Taught:** motion is what costs, and not in our program but in the window: 6% of a processor core at rest, 35% with the orb moving. So what moves by itself goes at 20 pictures a second, and all stops after a minute.

**Found:** arrow keys did not arrive at all, which is mended. A hidden shape could keep the picture awake. And no program is told that nobody is looking at its tab, so it goes on for nobody.

![The orb](docs/pictures/home-orb.png)

```sh
make -C engine-2d home A="--data apps/home/agents/12.json"
```

`12.json` is a list of twelve made-up agents. Without `A=...` it shows yours. Space opens the map.

### Timeline: how much can it draw?

**Tests:** very wide scenes, long text, and 100,000 marks at once.

**Taught:** drawing small shapes one by one was slow then. One `path` with all marks of a colour is cheap as long as they stand still, and 100,000 marks then take 6.7 milliseconds.

**Found:** no number may be over 100,000, which one meets when zooming far in. What scrolls needs a cover above and below, since cutting off does not cut the glow.

![A session and its story](docs/pictures/timeline-story.png)

```sh
make -C engine-2d timeline A="--data apps/timeline/sample.json"
```

### Disk: smooth zoom, and ugly names

**Tests:** many nested blocks, gliding into one, and every odd file name there is.

**Taught:** real data breaks what made-up data does not. A file name with a broken letter made the whole picture fail.

**Found:** a glide could not change width and height by different amounts, which is mended. There is **no clipboard:** a scene can show a path, but you cannot copy it. And text in a picture cannot be selected.

![Blocks as large as what they hold](docs/pictures/disk.png)

```sh
make -C engine-2d disk A=apps/disk/made.json
```

### Monitor: is the second door real?

**Tests:** a Python program that prints scenes, a graph that changes fast, and output that never ends.

**Taught:** the second door was the weakest part of the engine. Nearly all that was wrong there came out here.

**Found:** e2d did not end when the program ended, and killed it without a warning. Both are mended. Still open: a program cannot ask how wide a word is, so monitor carries its own table of letter widths. And a test of a program runs in real time, so it is slower and less exact.

![A build that failed](docs/pictures/monitor-failed.png)

```sh
make -C engine-2d monitor A="-j3 -f apps/monitor/demo.mk FAIL=1"
```

## 8. What we learned

- **One page is enough for an agent.** With words that it knows from the web, it writes a working scene without an example of ours.
- **The terminal is the dear part, not our drawing.** Ghostty's cost follows the number of dots a second. So the best picture is the one that is not sent.
- **Send whole pictures.** Sending parts saved 44% for a small moving sign, but ph now and then showed parts of two moments together.
- **Who builds does not see what a breaker sees.** It held in every round, up to the last one.
- **Real data breaks what made-up data does not.** Of nine faults that agents found in disk and timeline, at least seven needed odd data or an odd size of the pane.
- **Most of what we build is user interface,** also when it is a game.
- **The engine must protect the Mac.** It refuses a shader whose end it cannot see, and stops a script after 2 seconds.

## 9. Limits, what you decided, and what is open

### Four questions wait for you, since 26 December, 20:38 UTC

1. **The components and the diagram editor:** into main? They are done, and wait on a branch.
2. **The default size of a stage:** shall a new scene begin at the natural size of the pane, and not at 1600 by 1000? I recommend yes. On the fixed stage, letters shrink to 14 pixels in a small pane, where those of the terminal have 26.
3. **Shift with a click, right click and copy:** shall I build them? The editor shows that they are missed.
4. **The skill:** do you want it for all your agents?

[All four with their reasons](.github/adrs/002-agent-tools/learnings/ui-layer.md).

### Limits of the engine

- **About 20,000 moving shapes** at 60 pictures a second. Shapes that stand still are cheap.
- **It does not know when you let go of a key.** ph drops that. For a game in which you hold an arrow to run, it is a real gap.
- **No copying and no selecting of text in a scene.** Paste and a finished text field exist on the branch of the components, and not in main.
- **No sound, no physics, no 3D.** This is by choice.
- **Memory:** 110 to 260 MB for each scene that is open.
- **Two windows on the same ph:** if one is slow, a picture could still break into lines there. Nobody has seen it.
- **A script can do all that you can do.** You said that this is fine for now.

From the projects, one line: timeline shows a week's total of tool calls that is 48 too high in about 33,000. This is a small counting mistake in our display.

### Where it runs

e2d needs three things from a terminal: that it shows pictures which stand in a file, that it lets special letters mark their place, and that it tells the mouse to the pixel.

| Where | Does it work? |
|---|---|
| ph in Ghostty | Yes. All was tried there |
| Ghostty without ph | It should. Nobody has tried it |
| iTerm2 | Perhaps. It has learned such pictures, and your version is 3.7.9. You said yes to a try, and it is still to be done |
| tmux | Not on main yet. The trial of 2026-12-26 works with a small change: pictures, clicks, dragging, two scenes side by side, detaching. The mouse is exact only to one letter. [The report](.github/adrs/001-engine-2d/research/tmux.md) |

### What you decided on 2026-12-26

- **Mac only** is a design choice.
- **Scripts are not restricted** for now.
- **All small choices stay,** the orb stays sharp, and the wheel shall zoom in monitor too, which is not built yet.
- **`q` ends timeline and disk, and `F` shows all in timeline, disk and monitor.** Both are in.
- **Changes as numbers: yes. Drawing equal dots in one step: no,** since you want nothing brittle now, and it changed the edges of circles.
- **`js`: yes. `hunt`: no. A formal third round of research: no,** real projects show it.
- **A library for Python: not now. SVG as a second way to draw: no.**
- **To do, once the decisions are final:** the repository shall build from a fresh copy. Today the libraries that it needs lie in a folder that is not in git.
- **The wish for ph goes to the session that builds it.** You wanted to understand it better:

> Think of a page that is changed in four places at once. We send ph four small pictures, and then a mark that says "that was all". ph waits for the mark before it shows new **letters**. But it shows each **picture** as soon as it comes. So for a moment you can see two new pieces beside two old ones. To avoid that we always send one large picture of the whole pane, also when only a small sign in it turns. The wish is that ph waits for the mark with pictures too. Then we can send only the piece that changed, and a small thing that moves costs 44% less. Nothing is broken without it.

## 10. What could come next

### Proposed: finished components, an editor and a skill

This is a trial that you asked for. **It is done, and not merged.** It waits for your answers above.

**Components** are buttons, text fields, lists, tables, menus and dialogs that look finished by themselves. An author writes what is there, and no colour, size or place:

```js
load("ui.js");
const name = ui.field({ label: "Name", value: "Hanna" });
const save = ui.button("Save", { main: true, does: () => ui.dialog({ title: "Saved", text: name.value }) });
ui.app(ui.column([name, save], { pad: 20 }));
```

They are 366 lines of JavaScript on top of the engine, and 72 lines in it. The find list of disk, written anew with them as a trial, needs 9 lines in place of 27.

**A diagram editor** was built with them in nine minutes, by an agent that had nothing but the skill:

![The diagram editor](.github/adrs/002-agent-tools/learnings/pictures/editor.png)

You can try it without a merge:

```sh
tmp/target/release/e2d apps/editor/editor.js tmp/try.json
```

**A skill for agents** tells them when to take e2d, how to work, and what has to be true before they say "done". With it a smaller model built a viewer for CSV files in two and a half minutes.

**Is e2d the right base for applications, and not only for games?** Yes, as far as we can tell. An engine made only for applications would be about a fifth smaller, and not much simpler. What was missing is the layer of components, and the default size of question 2.

### What happened with the projects that you named

| You named | What happened |
|---|---|
| The disk usage tool, the always-on tab | Built, as disk and home |
| An actual game | Built, as towers |
| An actual program | The diagram editor, on the branch |
| A mini renderer | Not built. Rust can run inside the engine for such calculation, which was tried |
| A Markdown renderer, a browser | Not built. You called the first overkill, and the second probably too much |
| Interactive parts inside terminal output | Not begun. ph would have to keep a picture with its lines as they scroll |

### The roadmap, in the order I would take

| | What | Why |
|---|---|---|
| 1 | Your four answers of part 9 | The components, the editor and the skill wait for them |
| 2 | The dashboard in the phantom's own tab | It is tried beside a shell only. The session that builds the phantom knows how to start it |
| 3 | A repository that builds from a fresh copy | Needed before anybody else uses it |
| 4 | Only the changed part of a picture, once ph can wait | Up to 44% cheaper for small motion |
| 5 | tmux into main, and a try in iTerm2 | The trial in tmux works. You have not said whether it shall come in |
| 6 | A key that is let go | Begins in ph |

## 11. Where to read more

- [docs/PAGE.md](docs/PAGE.md): the page, all that a scene can do.
- [apps/home](apps/home/README.md), [apps/timeline](apps/timeline/README.md), [apps/disk](apps/disk/README.md), [apps/monitor](apps/monitor/README.md), [apps/dashboard](apps/dashboard/README.md), [apps/towers](apps/towers/README.md): each application with all of its keys.
- **The newest:** [what the components and the editor showed](.github/adrs/002-agent-tools/learnings/ui-layer.md), [the dashboard](.github/adrs/002-agent-tools/learnings/dashboard.md), and [what holds since your decisions](.github/adrs/002-agent-tools/adrs/ADR-001-faster-scenes-and-js.md).
- [The three decision records](.github/adrs/001-engine-2d/adrs), with [all options that were weighed](.github/adrs/001-engine-2d/adrs/options-considered.md).
- [The research](.github/adrs/001-engine-2d/research): what was tried and measured.
- [What we learned about checking](.github/adrs/001-engine-2d/learnings/verification-learnings.md) and [about speed](.github/adrs/001-engine-2d/learnings/speed-learnings.md).
- [DECISIONS.md](DECISIONS.md): every small choice, and how to undo it.
- [PH-FEEDBACK.md](PH-FEEDBACK.md): what would help in ph.
