# Getting started with e2d and its four projects

**What was checked:** no fresh reader has been through this version yet. The commands of parts 6 and 7 were run by a fresh agent on 2026-12-26, with the version before. Whatever has not been run says so beside it.

## 1. What it is

`e2d` is a program that draws a moving, clickable 2D scene inside a terminal pane. You, or an agent, write one short file that says what is in the scene, and e2d does the drawing, the motion and the mouse. Four projects are built with it: **home** (your agents, alive in a tab), **timeline** (what your agents did), **disk** (where the space of a folder goes) and **monitor** (a run of make as it happens).

This is home, with twelve made-up agents. Amber waits for you, red failed, green is done, blue and pink work, and pale is idle.

![The map of the agents](docs/pictures/home-map.png)

## 2. The idea, and the big decisions

**Think of a web browser.** A browser is a large program, written once. A web page is a small file that the browser opens. The page says "here is a box, and when it is clicked do this", and never how a box is drawn. e2d is that for a terminal pane: e2d is the browser, and a project such as home is the page. There is no HTML in it, and no network. A page here is a list of shapes, texts and lights, which we call a **scene**.

So there are two layers, and they are written in different languages:

- **The engine, e2d, is written in Rust.** It is one program file of 13 MB, from about 4,700 lines of ours. You start it, and you never change it to build something.
- **A project is most often written in JavaScript.** It is a file of 5 to 500 lines, and e2d runs it.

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

3. **Rust for the engine.** C and Zig were a little faster in one test. But they bring no library that Rust cannot use too, and all that we had was in Rust. It ties the engine to Macs, since it speaks to Apple's graphics directly.

4. **JavaScript for the projects, and not a language of our own.** Godot, a well-known game engine, has a language of its own, which is pleasant for people who use it for years. Here the authors are agents. They have read more JavaScript for pictures than anything else, so they write it from memory. And every Mac has it built in, so there is nothing to install.

5. **A second door for every other language.** A program in Python, Go or anything else can print its scene as text, and e2d draws that. Having only this door lost, since it is clumsy for smooth motion. Having only JavaScript lost, since some things exist in another language already: monitor is a Python program. Both doors lead to the same scene, and the second costs about 60 lines.

6. **The words are those that agents know already.** A circle has `x`, `y`, `r` and `fill`, as in the pictures of web pages. The option that lost was neat words of our own. Every one of them would have to be taught in each session, and guessed wrong before.

7. **A whole picture each time, and none when nothing moves.** e2d paints the full pane as one picture and hands it to the terminal, up to 60 times a second under your hand, 20 times for what moves by itself, and never when nothing changes. The option that lost sends only the part that changed. It is cheaper for small things, but ph sometimes showed new parts beside old ones. A related fault gave you the lines across the picture in the first trials: the terminal was still reading a picture while the next was written over it. That is mended.

8. **Checking is a part of the engine and not an extra.** An agent has no eyes on your screen. So the engine itself can run a scene without a screen, click in it, and say what is wrong. The options that lost were screenshots of a real window, which are slow and take your focus, and asking you each time. Part 4 shows how it works.

## 3. The interface

**Did we build a JavaScript SDK?** No, if you mean a package that you install and import into a program of yours. It is the other way round: your file does not call e2d, e2d runs your file. About forty words are simply there in that file, such as `stage`, `circle`, `text` and `onFile`, as `document` is there in a web page. All of them are explained on **one page** of 126 lines, and that page is what an agent reads before it builds. It is the whole interface:

```sh
tmp/target/release/e2d page
```

The program itself has five commands:

| Command | What it does | Who uses it |
|---|---|---|
| `e2d FILE.js` | shows the scene in this pane, and starts it anew when you save the file | you |
| `e2d run PROGRAM` | the same for a program in any language | you |
| `e2d look FILE.js` | makes one picture of it from all sides, and lists what is wrong | an agent |
| `e2d test FILE.js` | clicks, types and drags as it is told, and says whether what should happen did | an agent |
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

- **`const ball = ...`** puts a circle on the `stage`, which is what the pane shows. The stage is 1600 wide and 1000 high in any pane. `draggable: true` is all that it takes to follow your hand. `ball` is now a living thing: change `ball.y`, and it stands elsewhere.
- **`const label = ...`** puts the words "0 hits" at the top, in the middle.
- **`let speed = 0, hits = 0`** are two plain numbers of our own.
- **`onFrame(...)`** is called for each picture. `dt` is the time since the last one, in seconds.
- **`if (pointer.down) return`** lets the ball rest in your hand while you hold it.
- **`speed += 1800 * dt; ball.y += speed * dt`** is gravity: it gets faster, and moves by its speed.
- **`if (ball.y > 900)`** is the floor: the ball turns round and loses a fifth of its speed.
- **`ball.on("click", ...)`** says what a click does. The next line throws it upwards and writes the new count.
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

**Which of the four projects uses which door:**

| Project | Written as | Where its facts come from |
|---|---|---|
| home | JavaScript file | asks ph for its agents, once a second |
| timeline | JavaScript file | a small Python helper reads the session files |
| disk | JavaScript file | a small Python helper adds up the folder |
| monitor | Python program | runs make itself and listens to it |

## 4. What building looks like

Take disk, which is in the repository and works. It is three files, and most projects look like this:

| File | Lines | What it is for |
|---|---|---|
| `apps/disk/scan.py` | 140 | gets the facts: it adds up a folder and prints the result. It knows nothing about pictures |
| `apps/disk/disk.js` | 389 | the scene: turns those facts into blocks, and says what clicks and keys do |
| `apps/disk/disk.test` | 209 | the test: clicks and types, and says what must be seen |

**Step 1: get the facts.** The scene starts the helper and waits, while the picture goes on. In disk.js this is one call, shortened here:

```js
const out = await run("python3", here + "/scan.py", source);
root = JSON.parse(out).tree;
```

`run` starts any program and gives back what it printed. `here` is the folder of the script. home does the same with `ph ls --json`, once a second.

**Step 2: draw them.** For each folder and file, a function adds a rectangle and a name to the stage, with `rect` and `text`, as in the small example. When you go into a folder, it draws that one.

**Step 3: say what the hand does.** This is from disk.js, also shortened:

```js
on("key", ({ key }) => {
  if (key === "r") return scan();
  if (key === "Enter") enter(picked);
  else if (key === "Escape") out();
});
```

`scan`, `enter` and `out` are functions of disk itself. The engine only says which key it was.

**Step 4: watch it while you write.** Start it in one pane, and change the file in another. Each time you save, it starts anew by itself:

```sh
make -C engine-2d disk A=apps/disk/made.json
```

![Blocks as large as what they hold](docs/pictures/disk.png)

**Step 5: write down what must be true.** A test is a list of plain commands. This is the beginning of disk.test, for a made-up folder whose sizes we chose by hand, so that the right answers are known:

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
ok    disk.test, 71 expectations
0 failed
```

### How an agent does the same

You ask in your own words, and name the page. For example:

> Run `tmp/target/release/e2d page` and read it. Then build a scene that shows the weather of a week from the file week.json. After each change run `e2d look` and look at the picture. Write a test for what a click does.

The agent never sees your screen. It works in this loop:

![How an agent works](docs/pictures/loop.png)

```mermaid
flowchart TD
    page["reads the page, once"]
    write["writes or mends the file"]
    look["e2d look<br/>mistakes, hints and a picture"]
    test["e2d test<br/>clicks, and compares"]
    breaker["another agent tries to break it"]
    you["you look at it, and feel it"]
    page --> write
    write --> look
    look -->|something is wrong| write
    look -->|nothing is wrong, and it looks good| test
    test -->|not as expected| write
    test -->|all as expected| breaker
    breaker -->|found a fault| write
    breaker -->|found nothing| you
```

**It looks.** `e2d look` takes under a second. This is what it said of a small scene with one ball:

```
scene: 3 nodes on a stage of 1600 by 1000, in a pane of 2352 by 1470 pixels
time: 1.2 ms a frame, 0.1 of them for the application and its scene
hints: none
motion: at rest, which costs nothing
```

With it comes one picture: the scene at three moments above, and in three other sizes of a pane below. The agent looks at that picture.

![What an agent looks at](docs/pictures/hello-look.png)

**It tries the hand.** `e2d test` runs a list like the one of disk above. The seconds in it are not real ones, so a test of ten seconds takes a fraction of one.

### What stops a wrong result

Three kinds of mistakes, each with what e2d really answered when I made it on purpose today, in small scenes that are not in the repository.

**A misspelled word** is told with its line, and with what was possible. Nothing fails in silence:

```
wrong: Error: a node has no event "clik". It has: click pointerdown pointerup wheel drag drop. Keys come to on("key", f) (wrong.js:13:11)
```

**Something that runs but looks bad** comes as a hint: letters too small, words cut off or on top of each other, a button too small to hit.

```
hint: too small to read in this pane: n9 "Build a scene": its letters have 18 pixels, those of the terminal 26
```

**Something that looks right but does the wrong thing** is found by the test. Here a click no longer ticked a row in a list:

```
wrong: expected text Done: Build a scene, but there is: "Today" "Done: Read the guide" "Build a scene" "Let an agent build one"
```

**What it cannot stop:** a test finds only what somebody thought of. So for each of the four projects a second agent, which had not built it, tried to break it. Those found 7, 9, 12 and 13 faults in projects that had passed all of their own checks. And no machine says whether it is beautiful or feels right. That stays with you.

The engine and the four projects have 21 checks of their own, and disk.test is one of them. All together take about ten minutes.

## 5. How it fits together, in one click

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

## 6. See the first project

This starts home, the project that shows your agents, but with made-up agents, so that there is something to see at once. It takes about a second.

```sh
make -C engine-2d home A="--data apps/home/agents/12.json"
```

`12.json` is a list of twelve made-up agents: their names, what each does, and which of them wait. You never need such a file. Without `A=...`, home asks your ph once a second which agents run, and shows those. If none run, the orb is purple and says "No agents are open".

You should see the orb. It moves, and two small amber lights go round it, one for each agent that waits for you.

![The orb](docs/pictures/home-orb.png)

Press **Space**: the map comes. Press **Tab**: it goes to the first that waits, `parser`, and the side says what it wants. Now it looks like the picture at the top of this page. Press **Space** again to go back. Enter would go to the pane of an agent, but these have none. **Ctrl-c** ends it and gives you the terminal back.

## 7. The four projects, one by one

Ctrl-c ends each of them. `h j k l` or the arrows move, and Escape lets go or goes back.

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

## 8. Small choices, and what waits for you

You said yes to two keys on 2026-12-26: `q` ends timeline and disk too, and `F` shows all everywhere. **They are not in yet.** They are built, and their checks pass, on a branch of their own named guide-3. Until then `q` ends only monitor, and `F` works only in home.

These are small, and each can be turned back:

| The question | What was chosen | How to change it |
|---|---|---|
| How smooth does the orb move? | 20 pictures a second. 60 is smoother and works your Mac harder | `HOME_FPS=60` in front of the command of home |
| When does a scene go to rest? | After one minute without a hand or news. It stops moving, and wakes at the next key | `--rest 600` before the file makes it ten minutes. I have not run it with 600, only with 5 |
| How often does timeline look for news? | Every 15 seconds, and once a minute when nobody has touched it for five | a number in `apps/timeline/timeline.js` |
| What runs at the left of the tab? | A plain shell | `HOME_COMMAND`, see home above |
| What colour are films and pictures in disk? | Magenta, since red means "failed" everywhere | the list of kinds in `apps/disk/disk.js` |

**Five questions wait for you.**

1. **Shall the wheel make the graph of monitor larger and smaller?** Today, turning the wheel over that graph slides it along. Over the map of home and over timeline, it zooms.
   - Yes: the wheel does the same in all three, and in monitor you slide by dragging.
   - No: all stays as it is.
   - I say yes. It matters little: most graphs fit the pane.
2. **Shall the orb stay sharp?** While it moves, the window of Ghostty uses about a third of one of your Mac's processor cores (35%). It could be painted with half as many dots each way and stretched.
   - Yes: fine threads stay fine, at that cost.
   - No: it looks a little softer, and the cost falls to a fifth of a core (19%).
   - I say yes, since it stops after a minute anyway. This shows the soft one, to compare with part 6:

   ```sh
   make -C engine-2d run A="apps/home/home.js --data apps/home/agents/12.json" F=--half
   ```

3. **May I pass one wish on to the session that builds ph?** ph shows each new picture as soon as it comes, also when the rest of the same moment is still on its way. That is why we always send the whole pane (decision 7).
   - Yes: they get one paragraph that asks ph to wait until a moment is complete. If they build it, small things that move cost nearly half as much (44% less in our trial).
   - No: nothing changes, and nothing is broken.
   - I say yes. It stays between your own projects.
4. **Shall I make it work in tmux?** The answer is in part 9.
   - Yes: about half an hour of an agent's work, and one line that you add to your tmux settings.
   - No: it stays with ph.
   - I say no, unless you still work in tmux.
5. **Shall I try iTerm2?** Also in part 9.
   - Yes: I open one iTerm2 window of its own, run home in it, and tell you what I saw.
   - No: it stays untested there.
   - I say yes, since you have it, and it may simply work.

## 9. Where it runs, and what it cannot do

### Other terminals

e2d needs three things from a terminal: that it shows pictures which stand in a file, that it lets special letters mark the place of the picture, and that it says where the mouse is to the pixel and not only to the letter. The first two come from kitty, another terminal, and have spread.

| Where | Does it work? |
|---|---|
| ph in Ghostty | Yes. This is what it is made for, and where all was tried |
| Ghostty alone, without ph | It should, since Ghostty has all three. Nobody has tried it |
| iTerm2 | Perhaps. It has learned both kinds of pictures: the notes of its version 3.7.10 speak of them, and mend how they are drawn. You have 3.7.9. We found no word of its makers on the mouse. If it lacks that, clicks land up to one letter beside the place. Nobody has tried it |
| tmux, in any terminal | **No.** We tried it on 2026-12-26, with the version you have, 3.4: tmux throws every picture away, and the pane shows nothing useful. It does not know the mouse to the pixel either |
| Terminal.app of macOS | No, as far as we know it shows no pictures of this kind |

**What tmux would take:** tmux lets a program hand pictures through it unread, if `allow-passthrough` is on in your settings. e2d would have to wrap each picture for that, send it again when you come back to a window, and live with a mouse that knows only the letter. So dragging would jump from letter to letter. That is about half an hour of an agent's work with its checks, and a guess, since nobody has built it.

**What iTerm2 would take:** only a look. Open a window of iTerm2, without ph and tmux, and paste this. It is home with the made-up agents, and nobody has run it in iTerm2:

```sh
tmp/target/release/e2d apps/home/home.js --data apps/home/agents/12.json
```

If you see the orb, and a click on it opens the map, it works. If the window stays empty, it does not. Ctrl-c ends it.

### Limits, and whether they matter

- **It runs on this kind of Mac only,** with an Apple chip. It matters if you want to give it to somebody with Linux.
- **A project can do all that you can do.** It may read and write files and start programs, like any script. So do not run a scene from a stranger.
- **A fresh copy of the repository does not build by itself.** The libraries that you allowed us to fetch lie in a folder that is not in git. It matters only on another Mac, or if you delete `tmp`. `make setup` then says what is missing.
- **Timeline: the total of tool calls is a little too high,** by 48 in 33,582 for one week. The bars look the same. It matters only if you quote the number. We think that some calls are written down twice, and have not proven it.
- **Timeline: an agent that waits for a permission looks as if it works.** Its lane stays purple and does not turn amber, since the session files do not note it. It matters if you look there for who needs you. Home does show it, so look there.
- **Home: how long an agent waits is not known at the start.** For all that was so before you opened home, it says "since before 09:12", with the time at which you opened it. From then on it is exact. It matters little if home stays open.
- **Home: with 80 agents in a very small pane, the cards have no names.** There is no room. A larger pane or zooming in shows them.
- **Monitor: some steps can be missing.** If a step of your makefile starts another make and sends its words through a second program, as in `$(MAKE) all | tee log`, you see that step as one card and not what is inside. The build itself runs as always.
- **Monitor: a rare setting is ignored.** A makefile can name another shell for one single step. Monitor then runs that step with the usual shell, and it could fail where plain make does not. It matters only if you use a `SHELL` line for a single target.
- **Disk: in small blocks a number can stand alone.** Many small files share one block that says "199 smaller". Where that has no room, it says only "199". The sizes are right.
- **Two windows on the same ph:** if one of them is slow, a picture could still break into lines there. Nobody has seen it. With one window it does not happen.

### What nobody has verified

- **You looked, and said that the look and the feel seem fine.** No machine can say more.
- **Home with real agents** that work, wait and fail at the same time. It was tried with made-up ones, and with two stand-ins.
- **The tab with `HOME_COMMAND=claude`.** It was tried with a small program in place of claude.

## 10. Where to read more

- [docs/PAGE.md](docs/PAGE.md): the page, all that a scene can do.
- [apps/home](apps/home/README.md), [apps/timeline](apps/timeline/README.md), [apps/disk](apps/disk/README.md), [apps/monitor](apps/monitor/README.md): each project with all of its keys.
- [The three decision records](.github/adrs/001-engine-2d/adrs): the engine, what an agent writes, and the first version, with [all options that were weighed](.github/adrs/001-engine-2d/adrs/options-considered.md).
- [The research](.github/adrs/001-engine-2d/research): what was tried and measured, behind each number here.
- [What we learned about checking](.github/adrs/001-engine-2d/learnings/verification-learnings.md) and [about speed](.github/adrs/001-engine-2d/learnings/speed-learnings.md).
- [DECISIONS.md](DECISIONS.md): every small choice made without you, and how to undo it.
- [PH-FEEDBACK.md](PH-FEEDBACK.md): what would help in ph.
- [src](src) is the engine, [apps](apps) the projects, [check](check) the checks.
