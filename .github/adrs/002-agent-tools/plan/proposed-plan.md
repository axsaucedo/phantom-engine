# Plan: faster scenes, `js`, and a real project

**The game (A) is being built, as a test for learnings and not as a promise.** You said on 2026-12-26: "still go forward with tower defense, just let's take the learnings and then we can assess whether implement or not". The engine is not changed for it. Your question whether we should aim at user interfaces stands in the [learnings](../learnings/game-learnings.md), and is answered there when the game is done.

## 1. The project that tests it all: A was chosen

It has to be more complex than the four we have. You asked for "an actual game", "an actual program" or "a mini renderer". One of each:

| | What it is | What it strains |
|---|---|---|
| **A. A tower defence game.** *Recommended* | A map with a path, waves of enemies, towers that you place and improve, coins, lives, several levels, and a saved game. All with the mouse and single keys | Hundreds of moving things for minutes. Much hidden state, so `js` has something to answer: why did this tower not shoot? It can feel good or bad, which only you can judge |
| B. A diagram editor | Boxes and lines that you draw, move, name and join, with undo and saving | Dragging, writing text, undo, many small rules. Useful in daily work. Little motion, so it hardly needs the speed |
| C. A mini renderer | A 3D object that turns under your hand, with light and thousands of faces | Speed, almost alone. There is little state, so it says little about `js` |

**Why A:** it is the only one that needs both new things. It also needs no held keys, which ph drops today. No sound: that was left out by choice.

## 2. Speed: numbers in place of text (done)

1. The check first: the same random changes on both ways, compared by value and by pixel.
2. The change itself, about 35 lines.
3. **Done when** the check passes, all other checks pass, and 10,000 moving shapes take under 10 ms where they took 31.

## 3. `js` (done)

1. The checks first: ask a known value, change one and see it, make a mistake and go on.
2. The command, about 15 lines, and a short part in the page that agents read.
3. **Done when** the checks pass.

## 4. Building the project

1. One fresh agent builds it from the page alone, with `js` at hand, in small steps.
2. A second fresh agent tries to break it, with data of its own.
3. What it finds is mended, each with a check.
4. You play it.

About 4 to 8 runs of fresh agents on your plan, at most 20. Nothing is downloaded.

## 5. Was `js` useful?

No formal test. We look at two things and write them on half a page:

- what the agents asked with `js`, and which faults they found by it that a picture or a click did not show,
- what they missed, and wrote for themselves instead.

**If `js` was hardly used, it goes out again.** It is 28 lines.

The learnings also say what the game wanted and the engine lacks, whether a user interface would want the same, and whether the diagram editor should be the next test.

## 6. Not yet answered by you

You left no note on these, so they are not begun:

- **More of the hand and the keys:** right click, Ctrl and Alt, paste, copy. About 60 lines, a guess.
- **Two kinds of motion:** a glide of any number, and a shape that moves along a curve. About 60 lines, a guess.

The game shows whether they are missed.

## How it is built

One branch, small commits, each with its check. It is merged after all checks and lint. Before a merge I say here what failed and why, if anything did.
