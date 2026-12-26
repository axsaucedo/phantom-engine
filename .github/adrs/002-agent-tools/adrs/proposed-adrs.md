# Decision record: the next iteration of e2d

**Status: answered by you on 2026-12-26.** What you decided stands in [Replies](#replies) at the end, and as it holds from now on in [ADR-001](ADR-001-faster-scenes-and-js.md). What is built and in which order stands in the [plan](../plan/proposed-plan.md).

- **Finished:** both rounds of the research you approved. The nine faults that agents found on the way are mended.
- **This record decides:** 1. whether we make moving pictures faster. 2. which tools agents get for finding faults. 3. what is added for those who write a project.
- **Stays open:** whether rich tools help agents. Our test of that was too thin to settle it. I propose a third round for exactly this question.

| | I recommend | New code |
|---|---|---|
| 1. Speed | Hand over changed numbers as numbers. **Not** the second change | about 35 lines |
| 2. Tools | `js` now. Then a fair test, before anything bigger | about 15 lines |
| 3. Writing | More of the hand and the keys, two kinds of motion. No library and no SVG yet | about 120 lines, a guess |

**Three things are different from the short version you saw.** I tested more for this record. The second speed change does not give the same picture. `hunt` is not worth building yet. And the Python library can wait.

---

# 1. Speed

## What it is about

A scene is made of shapes. Each time one moves, the script tells the engine what changed. Today it writes the whole shape as text, and the engine reads the text and builds the shape again. With many moving shapes that costs far more than the script itself.

## What we know

Milliseconds for one picture, with dots that all move. 16 ms is 60 pictures a second.

| Moving dots | Today | Numbers | Numbers, and dots in one step | PixiJS, a shape each |
|---|---|---|---|---|
| 5,000 | 15.7 | 5.6 | 3.6 | 4.6 |
| 10,000 | 30.8 | 8.2 | 6.4 | 7.0 |
| 20,000 | 64.8 | 16.6 | 11.2 | 10.2 |

**How strong is it?** The times are strong for this one case: measured on your Mac, each the middle of many pictures, and the gain is large. But the case is made up. **None of our four projects needs it.** Home takes 2.6 ms for a picture. It matters for a game, or for a picture with thousands of moving parts.

## Does it add too much complexity?

**The first change: no. The second: yes, for what it gives.**

**First change: numbers in place of text.** When only x, y or the turn of a shape changed, the script hands over three numbers: which shape, which field, which value. Everything else goes the old way.

![Two ways into one scene](pictures/two-ways.png)

```mermaid
flowchart TD
  A["The script changes a field"] -->|only x, y or turn| B["New: as a number"]
  A -->|anything else| C["Today: as text"]
  B --> D["One scene"]
  C --> D
  D --> E["One way to draw"]
```

- **What is new afterwards:** a second way into the scene. Drawing stays as it is.
- **What must stay equal:** the scene, and so every pixel, whichever way a change took.
- **What can go wrong:** a field is changed on one way and forgotten on the other. Or a value that the old way refuses slips through, such as one that is too large. The trial sends those the old way.
- **What I tested:** home, disk and timeline at 16 moments, also in the middle of glides, and a scene of 600 moving dots. **Every pixel was the same.** The values inside the scene were not written the same in home, timeline and the dots. I think that is 5 against 5.0, and have not looked. It has to be the same before this goes in, since tests compare values.
- **How it is checked for good:** one check plays the same scenes both ways, with random changes, and compares each value and each pixel. The old way stays, so there is always something to compare with.

**Second change: equal dots in one step.** Plain circles in a row become copies of one small picture of a circle.

- **What is new afterwards:** a second way to draw a circle, with rules for when it may be used.
- **What I tested:** in the scene of 600 dots, 1.1% of all pixels differ, some by a lot (102 of 255). Home differs at each of its 5 moments. It is at the edges of the circles, as far as I can tell. A circle would look slightly different depending on what stands beside it.
- **What it gives:** 8.2 ms become 6.4. That is little beside the first change.

## Options

| | Lines | New paths | Moving shapes at 60 a second |
|---|---|---|---|
| **A. Numbers only.** *Recommended* | about 35 | one, into the scene | about 20,000 |
| B. Numbers, and dots in one step | about 60 | two, and circles that differ | about 28,000 |
| C. Leave it | 0 | none | about 5,000 |

**C is a good answer too** if you do not want a game soon.

**For a project author:** nothing to learn, nothing to change. **For an agent:** the same. It no longer has to avoid many moving shapes.

---

# 2. Tools for agents

## What it is about

You asked for rich tools with which an agent can look into a running project, not for a fixed set of commands. I built a trial of that:

| Tool | What it does |
|---|---|
| `js` | Runs any JavaScript inside the running project and gives back the answer |
| `back` | Goes back to an earlier moment, exactly |
| `why` | Says which line of code set a value |
| `fork` | Tries several variants of one moment, side by side |
| `hunt` | Clicks and types by chance until a rule is broken, and gives the shortest way there |

All of them work. The question was whether they **help**.

## What we know

Fresh agents looked for faults in our projects, each with one set of tools.

| | Pictures only | Today's `test` | With the new tools |
|---|---|---|---|
| Ten faults that I had planted | 8 | 8 | 8 |
| Real faults in old versions of disk and timeline | not tried | 15 | 19 |

**How strong is it? Weak, in both directions.**

- **The planted faults were too easy.** Each was one changed line in a file of about 400 lines. Agents found them by reading the code. No tool can shine there.
- **One run for each case.** All of the lead of 19 to 15 comes from one agent on disk. On timeline it was 10 to 10.
- **One model,** Sonnet 5.6.
- **The new tools had one line of explanation each.** Of four agents whose sessions I counted, none used `back` or `fork`, and one each used `why` and `hunt`. That may mean they are of no use. It may also mean that nobody had shown what they are for.
- **Only finding faults was tried.** Making something, or tuning how a motion feels, was not. There I would expect `fork` and `back` to matter most, and I have no proof.

So the test does not show that the tools help. It does not show that they are useless either.

## Does it only work in simple contexts?

**For `js`: no. For `hunt`: largely yes.**

**`js` worked in our real projects,** and all four agents used it again and again. They used it to:

- read what no picture shows, such as which find is picked, or the exact size of a frame,
- call one function alone, such as the one that writes "1 h 30 min", with values of their own,
- jump into a state without clicking there.

Its limit: it works for projects in JavaScript. Monitor is a Python program, and `js` cannot look into it.

**`hunt` found two real old faults in under 10 seconds.** For one I already knew the fault when I wrote the rule. The other was an error that the engine itself reported. But:

- **It found none of the nine real faults.** 6,240 random acts on today's disk, timeline and home came back clean, while those nine were in there.
- **At least seven of the nine need special data or an odd size,** such as a file called `progname`, or a pane of 9 rows. Random clicks do not make data.
- **It needs somebody to say what is right.** "1024 MiB" breaks no rule unless somebody has thought of it.
- **It cannot do monitor,** since a program outside cannot be played again.

**Is it worth its 200 lines? Not now.** About 65 of them are `hunt` itself. The rest is the record of everything that came in, which every answer from outside then has to pass through. That is real complexity in the middle of the engine: whoever adds a new kind of input and forgets the record breaks it without a sound. `js` alone needs none of that.

## What would be a fair test?

**A third round, and I recommend it before anything bigger than `js` is built.**

- **Four tasks that reading cannot solve:** find real faults that need several steps. Say why a value is wrong in a project of more than 1,000 lines. Tune a motion until it fits a description. Build a small game from nothing.
- **Three ways:** today's `test`. The same with `js`. All the tools, with a page that shows each one in use.
- **Five runs each,** so 60 in all, each about 2 to 5 minutes. The middle way tells whether `js` alone is already enough.
- **Hidden checks count the results,** written by somebody who does not build the tools. You judge the motion blind.
- **The bar is set before the first run:** a tool is built if agents with it solve at least a quarter more, or need half the time.

**It needs your own word,** since the mandate allows 20 runs a spike.

![js now, then the fair test](pictures/round-3.png)

```mermaid
flowchart TD
  A["Now: js alone"] --> B["Round 3: the fair test"]
  B -->|clearly better| C["A decision for you: which tools are built"]
  B -->|not better| D["js stays, no more"]
```

## Options

| | Lines | What is new inside | What can go wrong |
|---|---|---|---|
| **A. `js` now, then round 3.** *Recommended* | about 15 | one command that runs code in the project | an agent changes the state by asking, and then tests something that no hand could reach |
| B. `js` alone, no round 3 | about 15 | the same | we never learn whether your idea of rich tools was right |
| C. `js` and `hunt` now | about 200 | the record of all that comes in | as above, and a gap in the record gives a false past |
| D. All the tools now | about 300 | the record, and a watch on each field | the most code, on the weakest proof |
| E. Nothing | 0 | nothing | agents go on guessing what is inside |

**How `js` is checked:** ask for a value that is known, change one and see it in the picture, and give it a mistake, which must be told and must not end the session.

**For a project author:** nothing changes. **For an agent:** one more command, and one habit that costs no code: after each change, a fresh agent tries the project with data of its own. That is what found the nine faults.

---

# 3. What an author can write

## What it is about

Four separate questions. You can say yes or no to each.

## 3a. More of the hand and the keys

I tried in a ph of my own what reaches a program in a pane.

| | Reaches us | In e2d today |
|---|---|---|
| Right and middle click | yes | no |
| Ctrl, Alt and Cmd with a letter | yes, if the terminal sends them | only shift |
| Paste, in one piece | yes | no |
| Whether the pane has the focus | yes | no |
| Copy | ph's documentation says yes, not tried | no |
| **A key that is let go** | **no, ph drops it** | not possible |

**Strong,** since each byte was written down, but tried once and not with real keys in Ghostty.

**A correction:** I had proposed that a picture rests as soon as nobody looks. That would be wrong. ph tells which pane has the focus, not which one is seen. Home beside your agent would freeze while you look at it. So a project may hear of the focus, and nothing rests because of it.

**Cost:** about 60 lines, a guess. They extend one place, which reads the keys and the mouse. Each kind gets a case in the check that types into a terminal of our own. The risk is small. **I recommend it.**

## 3b. Two kinds of motion

Both agents that drew the pictures below missed the same two things and wrote them by hand:

- a glide of any number, such as the number in a gauge,
- a shape that moves along a curve.

**Weak in number, two agents, but both said it unasked.** About 60 lines, a guess, in the script part only. They are checked by known points on a known curve. **I recommend it.**

## 3c. A library for Python

Today a program in another language prints its scene as text. In the trial, one list of our words makes a small library for Python and one for Rust.

| The same tool in Python | Printing text | With the library |
|---|---|---|
| Lines | 195 | 137 |
| My 11 checks | all pass | all pass |
| Time the agent took | 72 s | 90 s |

**Weak: one run each.** It is shorter, but it was not faster to write, and no mistake was avoided that the engine does not tell anyway. The cost stays: about 90 lines, one more thing to explain, and a check that the list still fits the engine. **I recommend to wait** until you want more tools in Python. The trial is kept.

**Rust** needs nothing. It runs inside the engine today, as WebAssembly, and moves 5,000 dots in 0.13 ms.

## 3d. SVG as a second way to draw

Two agents made the same three things. One used our shapes, the other wrote SVG whose parts then move. Neither had a mistake, and both needed about as many lines (228 and 236).

**The question for you: in each pair, is left or right better?** I do not say which is which. The sides were thrown by a coin.

**Pair 1, robots**

![Two robots](../research/pictures/pair-robot.png)

**Pair 2, gauges**

![Two sets of gauges](../research/pictures/pair-gauges.png)

**Pair 3, flows**

![Two flows](../research/pictures/pair-flow.png)

**Cost:** about 60 lines for a reader that knows only a part of SVG. What it does not know it has to refuse clearly, and people will bring files from elsewhere that use more. **I recommend no, unless you clearly prefer the SVG side.** One run each, so your eye is the main proof here.

## Options

| | Lines | What an author and an agent have to learn |
|---|---|---|
| **A. 3a and 3b.** *Recommended* | about 120 | a few new events and two new words |
| B. A, and the library for Python | about 210 | the same, and one short file for those who write Python |
| C. B, and SVG | about 270 | two ways to draw the same thing |
| D. Nothing | 0 | nothing. Right click and paste stay impossible |

---

# What I need from you

1. **Speed:** A, B or C? I recommend A.
2. **Tools:** A, B, C, D or E? I recommend A, which includes your yes to 60 runs on your plan.
3. **Writing:** A, B, C or D? I recommend A.
4. **The pictures:** left or right, for each of the three pairs?

**The order after your yes:** `js`, then speed, then the hand and the motion, then round 3. Line counts come from the trial where one exists, and are marked as a guess where not.

---

# Replies

## "ok and did you run them vs the real projects? ie the ones we said we'd build after? or still todo"

**Half done, half still to do.**

- **Done:** the tools ran on our own real projects home, timeline and disk, as they are today and in old versions with their real faults.
- **Not done:** monitor, since it is a Python program and the tools reach only JavaScript.
- **Still to do, and the more important half:** the projects we said would come after, such as a game. None of them is built. So nobody has yet *made* something larger with these tools. All agents only looked for faults in something finished.

That is what the plan now ends with.

## "The rust sounds interesting as its native, so whether theres more to it"

**There is more to it than the library, but less than the word "native" promises.**

- **The library** only makes the text of a program shorter. A Rust program that prints its scene is even the slowest way we have: 21 ms a picture for 5,000 dots.
- **Rust inside the engine** is something else. The code runs in the same program as the script, prints nothing, and works directly in shared memory. The file in the trial had 688 bytes.
- **What it would give:** speed for heavy calculation, such as thousands of things that push each other, a simulation, a search through large data, or a small 3D renderer. It would also let you use Rust code that exists already.
- **What it would not give:** faster drawing. The shapes still belong to the script. For the simple dots of the trial Rust took 0.13 ms, and plain JavaScript took the same.
- **What it costs:** a build step before each start, and mistakes in Rust that are harder to read than those in a script.

So it is a candidate for the day when a real project calculates more than JavaScript can carry. It works today without any change in the engine, so nothing is lost by waiting.

## What you decided

| | Your word | So |
|---|---|---|
| Numbers in place of text | "ok" | **Yes.** It is being built |
| Dots in one step | "If really too mch then eya skip. I dont want brittle stuf at this stage" | **Skipped** |
| `js` | "ok lets first se if its useful for an actual real project(s)" | **Yes,** and a real project is its test |
| `hunt`, `back`, `why`, `fork` | "may be useless" | **Not built** |
| A third round with 60 runs | "we may be overthinking it, let's just see if useful in more complex projects" | **No** |
| Library for Python | "stll not super convinced of thsi one, but maybe" | **Not now** |
| Rust inside the engine | "sounds interesting" | **Later, if a project needs it** |
| SVG | "ok" to my no | **No** |
| More of the hand and the keys, two kinds of motion | no note | **Open.** I do not take silence as a yes |
