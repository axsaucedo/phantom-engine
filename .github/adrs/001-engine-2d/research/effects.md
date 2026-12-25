# What does an effect cost, and by which route?

Measured on 2026-12-25 on an M1 Max with Metal, at 2352 by 1518 pixels (a full tab) and at 1184 by 759 (a quarter of it). Three routes draw one scene of 12 cards, 11 links and letters, and lay the same effects over it.

## The answer

**Draw everything on the graphics card.** With a glow over the whole tab, 30 pictures a second cost our program 3% of a core, against 25% with the card only for the last pass and 33% without it. A card dragged at 60 a second costs 7%, against 65 and 80%, and the mouse is on the picture after 7 ms, against 17 and 19.

**The effect is not what costs. Our own drawing is.** The last pass saves only the effect's 4 to 12 ms, and tiny-skia still needs 6.5 ms for the 28% of the picture that changed. On the card that is 0.01 ms for a list of shapes.

**The card writes straight into the file that ph reads.** So nothing is read back. This works, and it is what makes both routes cheap.

**The price of the third route is code of ours:** each kind of shape is a small shader. Here are five: ground, card, link, their light, and a piece of a picture. Any path, dashes, clipping and letters still come from tiny-skia, as a picture that is drawn once.

## The numbers

Milliseconds a frame at 30 frames a second, the middle of 3 turns. "Card" is the time the card itself is busy. The load was 49 at the start, from other work.

| Full tab | Processor, 1 core | 4 cores | Last pass on the card | card | All on the card | card |
|---|---|---|---|---|---|---|
| The drawing before it | 6.5 | 6.5 | 6.5 | | 0.01 | |
| No effect | 0.3 | 0.3 | 1.6 | 0.4 | 3.3 | 2.7 |
| Wide glow | 4.2 | 2.1 | 2.4 | 1.5 | 4.6 | 3.8 |
| Blur of all | 6.3 | 4.0 | 4.3 | 3.2 | 5.5 | 5.0 |
| Plasma | 4.0 | 2.0 | 1.7 | 0.8 | 3.7 | 3.0 |
| Ripple at the pointer | 6.4 | 3.4 | 1.9 | 0.6 | 3.4 | 2.8 |
| Light rays | 11.9 | 10.1 | 5.3 | 4.4 | 6.7 | 5.6 |
| Colours apart, grain | 7.9 | 2.6 | 1.7 | 0.6 | 3.5 | 2.9 |
| **Melting glass** | **1,246** | **393** | 3.7 | 2.7 | 5.3 | 4.5 |
| Sparks, 1,000 | 0.6 | 0.6 | 1.6 | 0.6 | 3.2 | 2.7 |
| Sparks, 10,000 | 2.9 | 1.7 | 1.7 | 0.6 | 3.5 | 2.9 |
| Sparks, 100,000 | 28 | 7.3 | 2.6 | 1.6 | 3.7 | 3.3 |

At a quarter of the area the drawing takes 3.5 ms, the smooth effects 1.0 to 3.1 on one core, the glass 405, and the card 0.1 to 2.6. The ripple does not shrink, since it has a size of its own.

In a pane of a ph of our own, in percent, the middle of 3 turns. "Card" is the share of the graphics card that our program had. All send one whole picture a frame.

| | Processor | Last pass | card | All on the card | card |
|---|---|---|---|---|---|
| Glow, 20 a second | 22 | 16 | 3 | 2.0 | 6 |
| Glow, 30 | 33 | 25 | 5 | 3.0 | 9 |
| Glow, 60 | 65 | 48 | 10 | 4.8 | 19 |
| No effect, 30 | 22 | 24 | 2 | 3.0 | 7 |
| Rays, 30 | 57 | 25 | 10 | 3.2 | 16 |
| Glass, 30 | cannot | 25 | 7 | 3.1 | 11 |
| Glow and drag, 60 | 80 | 65 | 9 | 7.2 | 19 |
| Mouse to frame, 95% under | 19 ms, 28 | 17 ms, 22 | | 7 ms, 12 | |
| Memory of the program | 134 MB | 183 MB | | 133 MB | |

ph's daemon costs 4.6, 7 and 14% for 20, 30 and 60 pictures a second on every route, and gets the same 31 KB a frame out. So at 60 pictures ph now costs more than we do.

## What fits on one core

- At 30 a second there are 33 ms. All but the glass fit, but a scene that moves with a glow then takes a third of a core, and rays more than half. 100,000 sparks with the drawing take 36 ms and do not.
- **The algorithm wins for what is smooth.** Glow, blur, plasma and rays are worked out 4 or 8 times smaller and stretched. That is why one core needs 4 to 12 ms.
- **The route wins for what is sharp and different in each pixel.** The glass sends a ray through each pixel, up to 40 steps past 8 balls. It cannot be made small without losing its edge. With all the waiting it is about 340 times faster on the card.
- Four cores help little where the small part runs on one (rays), and cost as much processor in all.

## The way into the file

Pictures go to ph in a file that is mapped into memory. Metal takes that map as a buffer of its own (`newBufferWithBytesNoCopy`), and the last step of a frame copies into it on the card.

- **It works.** The file, read another way than through our map, is right to the last byte as soon as the command buffer is complete, in all 16 runs. It stays raw RGBA.
- **It saves about 1.2 ms a frame of 14 MB**: about 1.5 ms in all, against 2.5 to 3 with a copy back and a copy into the file. The first picture into a new file takes 9 to 14 ms, since its memory is taken then. There are 8 files.
- The start must lie at a memory page, which a map always does. What tiny-skia draws into is so large that it did as well, so nothing is copied on the way in either.

## What an author can write

The language is Shadertoy's: `mainImage`, `iTime`, `iResolution`, `iMouse`, `iFrame`, `iChannel0`, and values by name. Of 18 small texts that check their own sums, 16 are right. Errors name the author's own line.

- **Does not come through:** a part such as `p.xz` handed to a function that changes it (common in ray marchers), `p.st` for `p.xy`, sounds, other pictures, and buffers that remember the frame before.
- **iChannel1 is an addition:** the picture before all passes. Without it a glow in two passes loses the picture it should lie on. `textureLod` reads smaller copies, which keeps the samples of a wide glow few (16 here).
- **Starting:** the card is ready in 35 to 40 ms. A new effect takes about 170 ms to compile, and next to nothing when this program had it before. So it belongs on a thread of its own, or the picture stands still once. The spike does not do that.

**What can go wrong is a dear effect, since all windows share the card.** So the first frame of a new effect is drawn in pieces of a few rows. When these need more than 200 ms, it is refused: "the effect is too dear: a frame would take about 626 ms". An effect that turns dear later is tried again in this way before its next frame. With 22 ms of work in each frame, a small job of another queue waited 1 ms and at most 8. I would warn from 8 ms on, half a frame at 60.

**An endless loop is not caught by this.** One row of it never ends, and only macOS can stop it. I did not try that on your screen. A program that takes effects from an agent needs a limit on loops in the text, or a process of its own for the card.

## What is surprising

- The last pass is hardly worth it without an effect (24 against 22%), and with a glow it saves only 8 points.
- The card is slower when it has little to do. The same frame takes it 1.1 ms without a pause and 2.7 at 30 a second, most likely because it lowers its clock, as phactory found. So its share looks larger than its work.
- All on the card keeps the card busier than the last pass, since a link looks at 20 pieces of its curve for each pixel near it. That can be made cheaper, and I did not try.
- 100,000 sparks need no memory and no list: each works out its place from its number and the time.

## How the pictures differ

I looked at shots of all routes side by side. The effects are the same to the eye but for these: the processor's glow and rays are a little softer, its sparks sit on whole pixels, and light that runs round a card has a square corner on the third route. Whether it looks right is for the owner.

## How it was measured

`effects bench 30` takes turns between the routes for each effect, 3 times. The pane was measured with `cost/measure.py`, now with the share of the card from `ioreg`, as phactory's perf-100x-a does it. The load on 10 cores was 13 to 68, from other work on this Mac, so read differences under a tenth as none.

```sh
make -C engine-2d spike S=effects A="3 g 30"
make -C engine-2d spike S=effects A="bench 30"
make -C engine-2d spike S=effects A=words
```

These work once the branch is merged. Keys: 1 to 3 the route, 4 one core or four, `n g b p w l c m s` the effect, r rest, q ends. The mouse drags a card.

## What was not measured

- **Ghostty's own share, an open line.** It gets the same whole picture on every route.
- Power, hours of running, a second program on the card at the same time, and any Mac but this one.
- A scene with hundreds of shapes, or with many paths that change. The third route is proven for this scene only.
- An endless loop, see above.
