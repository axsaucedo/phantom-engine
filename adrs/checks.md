# Checks

Scope: `check/`, `apps/*/*.test`, `examples/*/*.test`, `src/verify.rs`, `src/judge.rs`

## Checking is a part of the engine

An author, and above all an agent, has no eyes on the screen. So the program itself runs a scene without a screen.

- `e2d look app.js` writes one picture with several moments and several sizes of a pane, and prints each mistake with its line, hints at what a careful person would point at, what a frame costs and whether it rests. `judge.rs` makes it.
- `e2d test app.js < app.test` works a list of commands with a clock that only the commands move: the hand (`click`, `drag`, `key`, `wheel`, `paste`), expectations (`expect text`, `expect rest`, `expect no hints`), data (`set`, `copy`), pictures (`shot`, `sheet`) and `js`, which asks the running script anything. `verify.rs` is the same hand and the same scenes as in a pane.
- Whatever both print goes through one function in `verify.rs` that leaves out control characters, since ids, texts and mistakes hold words of the scene, and a scene is only data.
- Tried and not built: random clicks until a rule breaks, and going back in time. They found little that `js` does not.

## The checks drive the real program from outside

`make test` runs the files in `check/`. It has two halves: `make test-plain` has those that measure no time, two at a time, and can run beside other work. `make test-timed` has those that do, one by one, and needs a quiet machine. `disk_scan` is with those too, since it holds the size of this folder against `du` and others write there. The nine of the examples are `make test-examples`, and `make test` runs them too when something in `src/` or `lib/` differs from main, since only then can they turn red by a change of ours. `make test-all` runs all of them, four at a time and then the timed ones alone, and turns red for a file in `check/` that is in no list. `make test C=guard` runs one. Each prints `ok` or `FAIL` a line, and ends with the number that failed.

- `check/lib.py` gives them e2d in its test mode, and a pseudo terminal of their own that answers as ph does, so that pictures are counted and nothing is shown anywhere.
- Each check says at its top where its expected answers come from: a real program run live (`du`, plain `make`, a ph of its own), recorded pictures in `check/pictures/`, or only our own rule.
- `dashboard`, `projects`, `spin_ph` and `tears` start a ph of their own, so they need `ph` in the path. Without it they fail and name it. They never ask the ph that somebody works in.
- `disk_scan` needs the scanner `phootprint`, and fails by its name without it.
- `pace`, `memory` and `tears` measure time or memory. On a busy or slowed machine `pace` can fail.
- Before `snake` counts pictures a second it waits up to 90 seconds until others leave room on the graphics card and the processor. If they do not, it says "cannot tell" in front of a number that is too low, and stays red.

## Rules

- A check comes before the feature, fails before it and passes after.
- Never weaken, skip or delete a check to make it pass.
- An application is given to somebody who did not build it, to break it with data of their own. Its own tests find only what its author thought of.
- Whether it looks right and whether dragging feels right, no machine can judge. Give the exact command to see it, and do not claim it.
