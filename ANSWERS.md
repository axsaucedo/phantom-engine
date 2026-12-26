# Answers to your notes on the guide

Your notes of 26 December 2026, 08:35 UTC, each with its answer. I count 29 in the file that I got. The part numbers are those of [GETTING-STARTED.md](GETTING-STARTED.md) as it is now.

**The short version:** JavaScript does not slow us down today, but we have not measured where it would. The verification is a good base and too thin, and I recommend to build a better one before anything else. After that comes a real game, since it strains the engine most.

## 1. The interface

> They have read more JavaScript for pictures than anything else, so they write it from memory
>
> **You:** ok

Nothing changed here. JavaScript stays.

In the guide: part 2

> **You:** you are saying that our engine runs js, but does that meant htat we are constrained at all by hte speed of js? or not

Not in anything we have built. JavaScript only says what is where, and Rust and the graphics card do the drawing. In a small scene the script takes 0.1 of 1.2 milliseconds a picture, and at 60 pictures a second there are 16 to spend. It will hold us back when a script moves thousands of things itself in every picture. We have not measured where that begins, and I recommend to measure it first.

In the guide: part 3

> **You:** so verthign has to be a circle in this engine? normally they are polys no?

No, the example is a circle only because it is a ball. There are also rectangles, ellipses, arcs, lines, polygons, free outlines, text, images, sparks and shaders. Many engines do cut everything into triangles. Ours hands the true curve to Skia, so a circle stays round at every zoom.

In the guide: part 3

> **You:** ok so this is our events framework?

Yes, and that is nearly all of it. A shape can hear `click`, `pointerdown`, `pointerup`, `wheel`, `drag` and `drop`, and the whole scene hears `key`, `resize` and `pointermove`. A click goes to the shape and then to the group round it, as on a web page. One thing is missing: it does not know when a key is let go.

In the guide: part 3

> **You:** is stage a global variable that we inject?

Yes. The engine puts `stage` there before your file runs, like `document` in a browser. The same is true of `circle`, `text`, `onFrame` and the others, about forty words in all.

In the guide: part 3

> **You:** ok but it seems that we dont provide the same level of sdk no? so here its expected that the interface is json? why dont we have the same "stage" global object and sdk for python? is it no t better to just keep the sdk consistent? or does this add significant complexity?

You are right, Python gets less. It prints the scene as JSON and has no `stage`, because we built the smallest thing that works for every language.

**I recommend the same words for Python, and JSON for all other languages.** The cost is perhaps 200 to 300 lines, which is a guess. The lasting cost is that every new word must be added, taught and checked twice. Smooth motion stays better in JavaScript, since Python runs outside the engine.

In the guide: part 3, and question 1 in part 9

> **You:** ok but why do we hav a js runnign a pyhton, is this suppsed to be node?

It is not Node. It is the JavaScript of Safari, which macOS has built in, and it runs inside e2d. It can read files and start programs, but it has no word to walk through a folder. So disk starts a small Python program for that and gets the list back. It could be any other program.

In the guide: parts 3 and 4

> **You:** what draws them?

e2d does. disk.js only puts the blocks on the stage. The engine sees that the stage has changed, and Skia paints it on the graphics card.

In the guide: part 4

> **You:** where is this defined? not clear at all

`scan()` is a function in disk.js itself, further up in the same file. It is not a word of the engine. The guide did not say so, and now it does.

In the guide: part 4

> **You:** btw how does e2d interact with other things? like externals stuff? through javascript? or the external program?

Both. From JavaScript, `run(...)` starts any program and gives back what it printed, and `onFile(...)` hears when a file changes. Or an outside program holds the scene itself and prints it, as monitor does. There is no network of its own, so for that a scene starts a program such as `curl`.

In the guide: part 4

## 2. Verification

> **You:** is this really hte best way to provide tests here? it's very hardcoded no? can't we hav a better framework for agent verificaiton? is this what you meant an agent verification capability? is this really it?

No, it is not the best way, and yes, it is hardcoded. A test says "click at 850,300" and "expect 60.0% of work", so it breaks when a block moves though nothing is wrong. What exists is this list of commands, plus `look`, and no more.

**I recommend a better framework, before any new feature.** Tests are written in JavaScript like the scene. They state rules, such as "the blocks in a folder add up to the folder", and the engine tries hundreds of random clicks and sizes to break them. The cost is a real piece of work in the engine and more to teach on the page. I have not estimated it yet.

In the guide: part 5, and question 2 in part 9

> **You:** where is the look tho?

It was missing in that example. The agent runs `e2d look` after every change, before any test. It is now a step of its own, in front of the test.

In the guide: part 4, step 5

> **You:** ok is this the optimal loop tho? does agents have hte righgt debuggong tools? where do the tests come in? dont see how this fits together

The order is: write, `look`, mend, `test`, and then another agent tries to break it. The debugging tools are real but basic: an agent can stop at any moment and ask for every shape, all texts, what changed, and the cost. It cannot record what you did and play it back, and it cannot compare with the last good version. So it works, and it is not optimal. I would add both after the framework above.

In the guide: part 5, with a new diagram

> **You:** this really should be optimized. look is actually a picture? or is there also programmatic output that the agent could read?

Both. `look` writes a picture and prints text: mistakes with their line, hints such as "too small to read", and the cost. The full list of shapes with their values comes only from `test`. I would put it into `look` too, so that one call gives everything. That is a small change.

In the guide: part 5

> **You:** how thorough is this correcrtness check ? was this tested or is this more left for futr.? btw wehre are the learnings and where is the "next up potential items on roadmap"?

It was used for real on all four projects, and it was not thorough enough. All four passed their own tests, and then other agents found 7, 9, 12 and 13 faults in them. We have never measured whether agents make fewer mistakes with it than with plain screenshots. I would measure that by planting faults and counting how many a fresh agent finds. The learnings and the roadmap were missing, and both are there now.

In the guide: part 5, learnings in part 8, roadmap in part 10

> **You:** but again is this the right approach?

The base is right: the engine itself runs the scene without a screen, clicks in it and says what is wrong. The 21 checks of the engine and the projects are worth keeping, since without them an agent could not trust the tools. What is wrong is to rely on fixed answers that the author thought of. Rules and random clicks are the better way.

In the guide: part 5

## 3. The projects

> **You:** this entire section is useless as it is, i would be more interested about the learnigns that each has brought, and the limitations that it tested or that it found or etc.

The section is replaced. In short:

- **Home** taught that motion is what costs, and that the cost is in the terminal: 6% of a processor core at rest, 35% with the orb moving.
- **Timeline** taught that 100,000 separate shapes are too many, and that one outline with all of them is cheap.
- **Disk** taught that real data breaks things: one odd file name made the whole picture fail. It also found that there is no clipboard.
- **Monitor** taught that the way in for other languages was the weakest part of the engine.

In the guide: part 7

> **You, on the small choices:** these are all fine.

They all stay as they are, and they are no longer in the guide. The list with how to undo each is in [DECISIONS.md](DECISIONS.md).

In the guide: part 9

> **You, on the wheel in monitor:** i dont really care. yes is fine.

Then the wheel shall make the graph larger and smaller. It is not built yet, and it is a small change.

In the guide: part 9

> **You, on the orb:** i also dont care, sure., these questions are pretty useless honestly, i prefer questions about the engine not the projects

The orb stays sharp. The questions about projects are gone. There are four about the engine now: the same words for Python, the verification framework, key release and the clipboard, and which terminals we support.

In the guide: part 9

## 4. Limits and decisions

> **You, on the note to the session that builds ph:** yes defnitely, but i need to understand this better.

When we change a picture in several pieces, ph shows each piece as soon as it comes. So for a moment you could see new pieces beside old ones. To avoid that, we send the whole picture each time, even when only a small sign turns. If ph waited until all pieces are there, a small moving thing would cost 44% less. Nothing is broken without it. The master session passes the note on.

In the guide: part 9

> **You, on tmux:** ok then try it i want to know the spike.

**It works, with a small change to one file.** Pictures, clicks, dragging and the wheel all come through tmux, at 54 pictures a second. Two scenes side by side work, and so do hiding a window, detaching and attaching again. No tmux setting of yours has to change.

One thing stays worse: the mouse is exact only to one letter, so what you drag moves in small jumps. I tried it with a tmux and a terminal of my own, and nobody has looked at it yet. It is not in the product. To see it, paste this in a ph pane, and end it with ctrl-c:

```sh
/opt/homebrew/bin/tmux -L e2d-try -f /dev/null new-session "tmp/target/release/e2d apps/home/home.js --data apps/home/agents/12.json"
```

**I recommend to take it in.** The cost is that every later change of the engine must be tried in tmux as well. What it took is in [the report of the trial](.github/adrs/001-engine-2d/research/tmux.md).

In the guide: part 9

> **You, on iTerm2:** yes

Not done yet. It may work, since iTerm2 has learned this kind of picture, and nobody has tried it.

In the guide: part 9

> **You, on Mac only:** this is fine. let's make this exlpicit design choice.

Done. It is written down as a design choice. The cost is that nobody on Linux can use it.

In the guide: parts 2 and 9

> **You, on a project can do all that you can do:** ok and this is fine no? do we need to restrict it? goes back to my quesiton above about just runnign rand js vs otherwise

It is fine, and we restrict nothing for now. A scene is like any script that you run yourself. It matters only on the day when you run a scene from somebody you do not trust.

In the guide: part 9

> **You, on a repository that does not build by itself:** ok make todo, once we finalise ecisions etc

It is on the roadmap as a to-do, after the decisions. Until then e2d builds only on this Mac, since the libraries that it needs are not in git.

In the guide: parts 9 and 10

> **You, on "by 48 in 33,582":** you mean agent has too many tool calls? as in we should optimize it?

No. Your agents do not make too many calls, and there is nothing to optimise. Timeline counts 48 calls too many in about 33,000, so the number that it shows is a little too high. That is a small mistake in our display.

In the guide: part 9, one line

> **You:** just realised a lot of these are on projet, focus first on limitations on engine, if relevant relative to projects, bt i dont care yet about the projects themselves as much other than their function to properly test the engien to the fullest

The limits are now those of the engine. The main ones: how many moving things it takes is not measured, it does not know when a key is let go, there is no clipboard and no text field, and each open scene takes 110 to 260 MB of memory.

In the guide: part 9

## 5. What comes next

> **You:** what other projects should we test to validate that everything works? perhaps an actual game? or an actual program? or something like a mini rendere? what hapepned withthe options i gave yesteday?

**What you named:** the disk usage tool is built, as disk. The always-on tab is built, as home. For the "others" we proposed timeline and monitor, and both are built. The Markdown renderer and the browser are not built: you called the first overkill, and the second probably too much. Interactive parts inside ordinary terminal output are not begun, since you put them second or third and ph has to change first.

**What I recommend, in this order:**

1. **A real game.** It strains the engine most: many moving things, hits, held keys, 60 pictures a second for minutes. The cost is that the engine must first learn when a key is let go, which also depends on ph and Ghostty.
2. **A real program in which you write,** such as a board of notes. It shows all that is missing for tools. The cost is a text field, selecting and a clipboard in the engine.
3. **A mini renderer,** a 3D object that turns. It is the smallest of the three, and it shows what thousands of changing outlines cost.

Before all three I would build the better verification, so that they are checked with it.

In the guide: part 10
