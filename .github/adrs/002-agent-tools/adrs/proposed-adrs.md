# Proposed decisions: the next iteration

**These wait for you.** Nothing is built before your word. Each has one question and a recommendation. The numbers are in [round 1](../research/round-1-findings.md) and [round 2](../research/round-2-findings.md).

## 1. How do we get fast?

Today 10,000 moving shapes take 31 ms a frame. JavaScript needs 0.2 of that.

- **A. Hand over changed numbers as numbers, and draw equal dots in one step.** *Recommended.* 6.4 ms in the trial, about the same as PixiJS. Scenes stay as they are. About 60 lines.
- B. Only the first half. 8.2 ms, about 40 lines.
- C. Leave it. 5,000 moving shapes at 60 pictures a second are enough for all we have.

## 2. What do agents get for finding faults?

- **A. Two new commands for `e2d test`: `js`, to ask the running scene anything, and `hunt`, random hands with the shortest way to a fault.** *Recommended.* And one habit without code: after each change to a project, a fresh agent tries it with data of its own.
- B. The whole workbench, with going back, variants and `why`. It works exactly, but the agents found no clearly more with it, and used those parts hardly or never.
- C. Nothing. Today's commands found as much on planted faults.

`hunt` needs the record of the past inside, so A is about 200 lines. Going back is then there, and simply not offered.

## 3. What can be written, and with which words?

- **A. Our nodes stay the one way to draw. Python gets the library made from one list. New are: right click, Ctrl and Alt, paste and copy, rest as soon as nobody looks, a glide of any number, and a node that moves along a curve.** *Recommended.*
- B. As A, and SVG as a second way to draw. About 60 lines more and a second thing to learn, for pictures that were as good. If you clearly prefer the SVG pictures, take this.
- C. As A, and a library for Rust too. Rust can run inside the engine already, so I would wait until somebody needs it.

The release of a key is not in it, since ph drops it. That would be a wish for ph.

## Beside the decisions

**Nine faults in disk and timeline** wait to be mended. That needs no decision record, only your yes.

**The order I would take:** the nine faults, speed, `js` and `hunt`, then the words, and a small real game at the end as the proof.
