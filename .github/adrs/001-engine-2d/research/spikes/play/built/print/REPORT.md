# Report
Result: the panel and the storm do what the task asks. The game does not: its paddle does not follow a moving pointer, because `play` never tells the program that the pointer moved. It goes to where you press, or moves with A and D.

## What did not work the first time
- **Paddle (page and program).** The page lists no move event. I guessed one and took x from any event. `move AT` in test mode gives the program nothing: not on empty ground, not on an interactive or draggable node, not during a press, not in `frame`. The test accepts `move` without a word, so it looks as if it should work.
- **Burst on click (page is wrong).** The page says `click` has `id` null on empty ground. Empty ground gives only `pointerdown` and `pointerup`, never `click`. My first storm did nothing when clicked.
- **Interactive shader (program).** `"interactive": true` on a shader is accepted, but the shader never hears the hand. With it on the stage instead, a click over a rect came as `~scene`, but over the shader still nothing. I now use `pointerdown`.
- **Sparks (page and program).** I gave particles a high rate for 0.15 s and then 0. Every spark in flight vanished at once. The same with a new rate of 1. The page does not say that a changed rate wipes what flies. Bursts and brick pieces are now single nodes with `animate`.
- **Rain (my guess).** Particles are round dots, so rain looked like stars. `scale: [0.6, 12]` on the node did not stretch them. The rain is now in the shader.
- **Panel.** It worked at once. I only made the waves taller and faster.

## Messages of the program
- Good: `it has no "events" ... It has: id type x y ...` names the node and lists all fields. Also good: the text for a bad `animate`, a bad `interactive` and an unknown test command.
- Silly: `it has no "foo". Did you mean "lineCap"?`. Also `lineCap` and `cursor` exist but are not on the page.
- Misleading by silence: exit 0 and no `wrong` while the clicks, the moves and the interactive shader all did nothing.
- The page says the test prints what you log. My lines on standard error did not appear in a run that ended well.
- `key ArrowLeft` sends the key "A". No warning.

## What I had to guess
- The name of a move event (there is none), and the names of special keys (still unknown, so I use a and d).
- That shader colour is not multiplied by alpha. It looked right.
- That an animation without `repeat` stays at its end, and that a path takes a dash like SVG. Both held.
- That `t` in `frame` goes on when fps goes from 0 to 30. I took the first frame after a press as its start.
- Where x, y of `particles` is: I took the top left of the area.

## What I wished for
- `pointermove`, or x and y of the pointer in every `frame`. Without it no game or hover can be made this way.
- `click` on empty ground, as the page says. A `burst: 40` for particles, and streaks.
- A list of key names, and a `wrong` for a node that can never hear the hand.

## Awkward to write
- An arc for a gauge: a path, a dash and a dashOffset. An `arc` with a start and an end would do.
- Text cannot count up by `transition`, so the panel runs at 30 fps and eases by itself, also to look at the file.
- 32 circles with three animations each for one burst, and removing them by hand later.

## Not as I wanted
- Real rain and sparks from `particles`. A slight banding shows in dark background gradients in the pictures.
- I saw still pictures only. How it moves on a real screen, and how fast, is not tested.

I ran play 32 times in test mode, about half of them to find out about events and particles. I also called `play help` once. data.json is as it was; pictures are in shots/.
