# Report: canvas page

All three work in test mode. I ran play 16 times, always as `play test`. I never saw it in a terminal, so speed and feel there are unchecked. `first/` is the version from before the first run.

## What did not work the first time
- Storm: a click did nothing. I used the global `on("click")`, which the page's event line allows. It stays silent unless an interactive node lies under the pointer. The page does not say this. Global `pointerdown` does fire without one.
- Storm, second try: `sky.on("click")` did nothing either. A shader without `width` and `height` is drawn over the whole stage but a click does not hit it. I count this as a bug of the program. `stage.on("click")` works everywhere, and the page never mentions it.
- Storm: the sparks of a burst vanished after 130 ms. I set `rate` to 0 to stop new ones, and that removes the living ones too. A probe showed that any change of `rate` redraws the whole cloud. The page does not say so. I draw the sparks on the canvas instead.
- My own taste errors: grey mud from three fills under the waves, a ball trail of beads, a sky too dark, a lightning bolt with no visible light.
- Panel and bricks behaved correctly from the first run. Only their look changed.

## Messages of the program
- There was never a `wrong` line, and every run whose exit code I took ended with 0, also when clicks did nothing. That misled me most.
- Helpful: the event lines. `"id":null` and no `click` line was the only hint that nothing was hit.
- Not helpful: `tree` prints every canvas path as a node, some 150 to 170 lines for one frame. The nodes with ids drown in it.

## What I guessed
- `canvas()` lies in the order in which it is called, so nodes added later are above it. Right.
- `readText` may be a promise, so I used `await`. It works. I read the file every 250 ms, since the page names no way to watch it.
- `rgba()`, `#rrggbbaa`, `globalAlpha`, `globalCompositeOperation = "lighter"`, `createRadialGradient`, `lineCap` work as in a browser. They do.
- `stage.background` can be set from the script, and `shader.values.x` can be assigned directly. Both right.
- `pointer.x` before the first move is unknown to me. The paddle is clamped to the stage in any case.
- From the task: a missed ball keeps the score, and a cleared wall comes back after 2.5 s with the score at 0.

## What I wished for
- One sentence: "for a click anywhere use `stage.on("click", f)`".
- A burst for particles: `count` or `burst: 80`, and a `rate` of 0 that lets the living ones finish.
- A warning when a node has a click handler but can never be hit.
- `tree` without the canvas paths, or `tree ID`. A fixed seed for `Math.random` in test mode, and a `wait until`.
- A list of what the canvas does and does not have. "And the like" makes me guess.

## Awkward to write
- A gauge is split in two: its ring on the canvas, its id and texts as nodes, with the places kept equal by hand.
- To test the game I wrote a second script that loads it, fixes `Math.random` and sets `pointer.x`. That worked well, but the page does not suggest it.

## What I could not make look as I wanted
- `shadowBlur` on a thin line is faint. The bolt needs a second, wide stroke. The ball's trail shows small steps at its edges, since a stroke cannot taper.
- Many quick clicks burn to white where they overlap.
