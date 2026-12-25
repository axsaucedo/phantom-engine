# Report: three things written from PAGE.md

All three run in the test mode without a `wrong`. I never saw them in a real terminal, so speed and feel are not checked. `first/` is the version before the first run. My pictures and probes are in `try/`.

## What did not work the first time
- `panel.js` worked at once. I only changed its looks.
- `storm.js`: the click did nothing. I used the global `on("click")`. It only fires when a node with a handler of its own is under the pointer. The page does not say so.
- `storm.js`, second try: `sky.on("click")` did nothing either. A shader without `width` and `height` fills the stage but is not hit by the pointer. With a size it is hit. I count this as a fault of the program. Global `on("pointerdown")` works everywhere, and I use that.
- `storm.js` and `bricks.js`: the bursts vanished after 0.1 s. Setting `rate` to 0 (or 0.001) removes the particles already in the air. The page does not say so, and I expected them to live out their `life`.
- `bricks.js` did not start: I put a field of my own, `color`, on a rect. "Nodes are plain objects" led me to that. I keep the colours in a Map now.
- `bricks.js`: sparks lay behind the bricks, because the bricks are added later. My mistake.

## Messages of the program
- Helped: `it has no "color" ... It has: id type x y ...`. Exact, with the node and all its fields. Its guess `Did you mean "glow"?` was wrong (`fill` was meant).
- That list names `interactive`, `cursor`, `transition` and `lineCap`, which the page does not explain.
- Misled by silence: a click that reaches nobody prints `pointerdown` and `pointerup` with `id: null`, and no hint why there is no `click`.
- No message for the vanished particles or the shader that cannot be hit. I found both only by pictures and probes.

## What I had to guess
- `readText` can be awaited, and reads the file anew each time. Right.
- `stage.background = ...` can be set from the script. Right.
- `x y` of `particles` is the top left of its area, and `spread: 360` means all directions. Looks right.
- Ends of strokes are round. They are. An SVG arc in `d` can change on each frame. It can.
- `shader.values.name = 1` is enough, without `set`. Right.
- Whether particles stay behind when their node moves. I did not try, and built the ball's tail from circles.

## What I wished for
- A burst: `count` or `burst(70)` on `particles`, and `rate = 0` that lets the living ones finish. Every game needs it.
- Global `click` that always fires, or one sentence that says when it does.
- An arc or ring node with a start and an end. Every gauge needs it.
- Particles as streaks, for rain. A field for my own data on a node.
- In the test mode: change a file or set a value between two commands. I had to feed the input slowly from the shell.

## Awkward, or not as I wanted
- Rain from round particles looked like stars, so the rain is in the shader. Bursts are 70 circles with `to`, much more code than one node.
- The tail of the ball is 30 circles, and their edges show close up. A line that gets thinner and fades is not possible.
- Dark gradients of the background show faint bands. To test a whole game I needed a copy of `bricks.js` with a paddle that plays by itself.

I ran play 20 times: 15 for the three things, 5 for small probes.
