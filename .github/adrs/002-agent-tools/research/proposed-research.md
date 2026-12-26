# Proposed research: tools with which an agent works on a running scene

**Waits for the approval of the owner. Nothing here has begun.** Written on 2026-12-26 from the notes on the guide and on [ANSWERS.md](../../../../ANSWERS.md).

**The main question:** what must the engine give an agent so that it can find out by itself why a scene is wrong, and make it better quickly?

Four smaller questions go with it: how fast are we, is SVG the better way to write, which languages do we support, and which basics are missing.

## What you decide here

1. **The plan as a whole:** two rounds of research, then decisions, then building. My recommendation is yes.
2. **One download,** and the use of three programs that are on this Mac already. They are listed at the end.
3. **One window of Godot** behind yours for the comparison, never in front. Without it we compare only with a browser.

## The idea

Today an agent writes down commands and expected answers, runs them, and reads the result. That is how people test. An agent can do much more: it reads fast, never tires, and can try twenty things at once. So the tool should be less like a list of tests and more like a **workbench on a running scene.**

An example of how it could feel. The words are only a sketch:

```js
const s = open("disk.js", { size: "149x50" })   // no screen, a clock of its own
s.click("src"); s.wait(100)
s.look()                                        // a picture, and the whole tree as data
s.find("block").filter(b => b.width < 0)        // any question, in JavaScript
s.why("label7", "x")                            // who set this value last, and when
s.back(50)                                      // 50 ms earlier
s.fork(8, (t, i) => t.set("glide", 100 + i * 50)).look()   // eight variants from this moment, on one sheet
s.keep("the glide never overshoots")            // what was learned becomes a test
```

Tests do not go away. They are what is left over when an agent has understood something. That is a better source of tests than guessing them beforehand.

## Round 1: the workbench, and our speed

Each spike answers one question with the smallest code that can, and ends with real output.

1. **`ask`: can an agent talk with a running scene?** One session stays open, the agent sends JavaScript and gets data back. It can stop, step, change a value and look. *Good if* a question about the scene is answered without starting it anew and without a change to its file.
2. **`back`: can we go back in time?** The state of a script cannot simply be copied. I would record all that comes in, and play it again quickly up to the wished moment, since the engine has its own clock. *Good if* the same moment comes out exactly the same, and quickly enough to use without thinking. Programs that a scene starts, and the real time, are the hard part.
3. **`many`: how much can go side by side?** 1, 4, 8 and 16 scenes at once, for variants, for sizes, and for several agents on the same moment. A scene takes 110 to 260 MB today, so memory may be the limit. Measured step by step, with a cap on memory, and stopped before it disturbs the Mac.
4. **`why`: can the engine tell the cause?** It notes for each value which line of the script set it last. *Good if* this costs little enough to be always on in a session.
5. **`speed`: where does JavaScript give in?** 100, 1,000, 10,000 and 100,000 moving shapes. The time is split between the script, our scene and the drawing, so that we know which one to mend. With it goes one try at drawing many copies of a shape in a single step, which we do not do today.
6. **`compare`: are we slow?** The same moving shapes in PixiJS and plain canvas in a browser, and in Godot. The same size, the same Mac. It answers your question about the 100,000 shapes with numbers.

**Beside the spikes, reading:** what others give for looking into a running program. Godot, Unity, Bevy and Phaser among the engines. The developer tools of browsers, Playwright with its recorded traces, and debuggers that go back in time, such as rr. For each: what can a program ask, and not only a person with a mouse? What is worth taking?

**After round 1** you get a page of findings, and I say what changes for round 2.

## Round 2: does it help, and what do agents like to write?

7. **`faults`: does the workbench help at all?** This is the most important measurement. I plant about ten faults in copies of our projects: wrong sums, wrong order, a glide that ends in the wrong place. Fresh agents that know nothing look for them in three ways: with plain pictures, with today's `test`, and with the workbench. We count what they find, how many steps they take, and what they wrongly call a fault. *If the workbench does not find clearly more, we do not build it.*
8. **`rules`: random hands.** The agent states what must always be true, and the engine clicks, types and resizes at random and gives the shortest way to break it. Tried on the faults that the breakers found in disk and monitor, before they were mended.
9. **`svg`: how should an agent write?** Fresh agents make the same three things in two ways: with our words, and as SVG whose parts then come alive. You judge the pictures without knowing which is which. I count mistakes and rounds.
10. **`words`: which languages?** The same small tool, written by fresh agents in Python: once printing JSON as today, once with our words from a small library that a program makes from one list. It shows whether the words are worth it, and what the next language would cost. A short try with Rust follows, as a program and inside the engine by WebAssembly, if JavaScriptCore allows that.
11. **`basics`: what do ph and Ghostty let through?** A key that is let go, Ctrl, Alt and Cmd, right click, copy and paste, and whether anybody looks at the pane. Only what comes through can be built without a change in ph.

## What would be built, as far as I can say today

Decided only after the research, in at most three decision records. The order that I expect:

1. The workbench: a session that stays open, looking as data, going back.
2. Tests in JavaScript, kept from sessions, with rules and random hands. The old commands stay until the projects have moved over.
3. Variants and sizes side by side.
4. Speed, if the comparison shows that we are behind.
5. The basics, those first that ph lets through today.
6. SVG whose parts live, and the words for other languages, if their spikes say yes.
7. **A real game as the proof,** built by a fresh agent with the workbench only. It needs speed, held keys and good tools at once.

## What would change this plan

- **Going back is not exact.** Then the workbench can only start anew and play forward, and `fork` becomes slower.
- **Scenes side by side take too much memory.** Then one process has to hold several scenes, which is a larger change in the engine.
- **Agents find no more faults with it.** Then we stop, and put the work into the basics and the game.

## Rules for the work

At most two workers at once. Each spike has a limit of 45 minutes, after which I look and decide. All goes under `tmp` and in worktrees, and nothing touches main but findings. Each program that could grow has a cap on its memory. Your ph, your windows and your browser stay untouched.

## Downloads and programs: these need your word

| What | Exact version and source | Why |
|---|---|---|
| **PixiJS,** to download | 8.24.0, one archive from `https://registry.npmjs.org/pixi.js/-/pixi.js-8.24.0.tgz`, 81 MB when unpacked, MIT licence. Only the ready file in it is used, and its install scripts are not run | The best known fast 2D engine for JavaScript, to compare speed |
| **Godot,** on this Mac already | 4.3, in `/Applications/Godot.app` | To compare speed, and to try what it lets a program ask. It needs the one window. The newest is 4.8, and 4.3 will do for this |
| **Chromium of Playwright,** on this Mac already | build 1255, run without a window and with an empty profile | To run PixiJS and plain canvas. Your own Chrome is not used |
| **Python Playwright,** on this Mac already | as installed | To drive that Chromium, and to look at its recorded traces |

Reading documentation online needs no download. If a spike needs anything else, I ask again.

**Your word:** "yes" approves both rounds, the download, and the one window of Godot behind yours. Or tell me what to leave out.
