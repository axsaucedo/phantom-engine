# What the first version taught us about checking

## One page is enough for an agent

- Two fresh agents each built an application from `docs/PAGE.md` alone. The first found two repairs and called it good after them. The second called it good. After that the four projects were built from the page as well.
- `e2d look` gives one sheet with three moments, three sizes, hints, time and motion in a quarter of a second. Agents look after each change because it is that cheap.
- Hints say what is measurable: letters too small, words out of the picture, words over words. "No hints" is not yet good, and the page says so. An agent still has to look.

## The builder does not see what a breaker sees

Each project was well by its own checks before a fresh worker got it. The breakers of home, monitor and disk then found 7, 9 and 12 faults. The worst were:

- monitor changed what a build makes: a step that wrote to a file through `$(MAKE)` left it empty.
- home said "Nobody waits for you" when it could not know, since ph did not answer.
- disk drew the line round the wrong block when a click followed a move within 200 ms.

All three are about truth and time, and none shows in a still picture of made data.

## A check can be wrong too

- **A stand-in terminal must drop what lies outside a smaller window.** Ours kept it, and said that two pictures were shown at once. Counting those cells proved it: they come only when the window shrinks.
- **Judge what moves at the end of a frame.** A look from outside falls into the middle of one now and then.
- **Memory needs a long run.** The caches of the graphics card fill for up to 24,000 frames, which looks like a leak.
- **A program that is overwritten while it runs is killed by macOS** at its next start, with code 137 and no word. Write a new file beside it and rename it.
