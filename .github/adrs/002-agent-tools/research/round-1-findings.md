# Round 1: what we found

2026-12-26, on an M1 Max with 32 GB, load 8 to 12 from other work. All was run here unless it says "read". The trial is on the branch `workbench`, about 270 lines, and not on main.

## In short

1. **The workbench works, and one idea carries all of it.** The engine writes down everything that comes in: each moment, click, key, file and answer of a program. Played again, that gives the same past. Going back, trying variants and asking who set a value are all the same thing.
2. **JavaScript does not hold us back. Our own hand-over does.** With 10,000 moving shapes the script needs 0.2 ms of 31. About 25 ms go into passing the changes on as text.
3. **We are slower than others today, and it can be mended.** With two small trials 10,000 shapes go from 31 ms to 6.4, which is level with PixiJS when it draws in the usual way.
4. **Many scenes belong into one program.** 16 programs at once finish hardly faster than one after the other. One program tries 8 variants of a moment in 0.2 seconds.

## `ask`: can an agent talk with a running scene? Yes

One session stays open. The agent sends JavaScript that sees everything in the scene's file, also its private variables, and gets data back. It can change them too.

```
js ({speed, hits, y: ball.y})
js: {"speed":540.0000270000002,"hits":0,"y":285.50000855000087}
```

`boxes` gives each thing that is seen as data, with its place in pixels and its text.

## `back`: can we go back in time? Yes, exactly

Four scenes were used for 2 to 4 seconds and noted at 15 moments: home, timeline, disk, and one made to be nasty, with chance, the real clock, sparks and a command. After going back, **all 15 were the same in every value and every pixel.** It took 3 to 33 ms.

It holds since chance and the real time come from the record, and a program that a scene starts is not started again. Not covered: monitor, since there the program stands outside. The time grows with the length of the past, about 7 ms for each second of home. So going back in a past of ten minutes would take about 4 seconds, which was not tried.

## `why`: who set this value? Yes, and free until it is asked

The past is played again with one field under watch.

```
why ball scale
why: [{"at":317,"until":380,"from":1,"to":1.3967999999999998,"times":5,"by":["to() at @ball.js:6:78"]}]
```

So nothing has to be watched beforehand. On disk it takes 17 ms. It knows what the script sets, and not yet what `animate` moves in the engine.

## `many`: how much goes side by side?

Each opens home, uses it for 4 seconds and writes 6 pictures.

| Programs at once | All done after | For each | Memory of all |
|---|---|---|---|
| 1 | 1.8 s | 1.8 s | 169 MB |
| 4 | 7.2 s | 1.8 s | 650 MB |
| 8 | 19.0 s | 2.4 s | 1,256 MB |
| 16 | 47.7 s | 3.0 s | 2,390 MB |

They were run at low priority, as all our heavy work here, so a free Mac may do better. **The answer is `fork`:** the same moment, N times, in one program, each with a change of its own, on one picture. 8 variants of disk take 184 ms and no more memory. Several agents can still have a program each.

## `speed` and `compare`

A dot with a radius of 6 in 2352 by 1470 pixels, each moved by code in each frame. Milliseconds until the picture is really finished.

| Moving shapes | e2d today | with both trials | Canvas of Chrome | PixiJS, a shape each | PixiJS, a picture each | PixiJS, its fast way |
|---|---|---|---|---|---|---|
| 1,000 | 4.2 | 1.6 | 2.4 | 3.0 | 2.5 | 2.2 |
| 5,000 | 15.7 | 3.6 | 10.0 | 4.6 | 3.2 | 2.4 |
| 10,000 | 30.8 | 6.4 | 20.5 | 7.0 | 5.4 | 2.5 |
| 20,000 | 64.8 | 11.2 | 41.5 | 10.2 | 8.2 | 3.5 |
| 100,000 | stops, 1 GB full | 58.2 | 285 | 52.6 | 25.9 | 6.9 |

- **At 60 pictures a second we move about 5,000 shapes today.** The first trial makes it about 20,000, and both together about 28,000.
- **Trial 1, numbers in place of text:** when only x, y or the turn changed, the script gives plain numbers. 30.8 ms become 8.2.
- **Trial 2, one step:** plain circles in a row are copies of one spot. 8.2 become 6.4. **Tested later: this one does not give the same picture.** With 600 dots 1.1% of the pixels differ. With trial 1 alone every pixel is the same.
- **Still open:** the engine looks through all nodes in each frame, also those that stand still. That is most of what is left.
- One path with all marks, as our page advises, needs 17 ms for 10,000 when they move. It is good only for what stands still.
- PixiJS writes less at the end than we do: we also copy the whole picture into memory for the terminal, about 1 ms.
- **Godot was not opened.** Its own code takes the focus at each start (`os_macos.mm`, line 866 of 4.3), and the owner allowed a window only behind the others.

## What others give a program (read)

| | What a program can ask | What we take |
|---|---|---|
| [Replay.io, for browsers](https://docs.replay.io/reference/replay-mcp/tools) | About 45 tools for agents on a recording: evaluate at a past moment, log at a line, why a part was drawn again | The nearest to our idea. It looks into a recording. Ours can go on from there with a change |
| [rr, for C and C++](https://github.com/rr-debugger/rr/wiki/Usage) | Record, play again exactly, go backwards to the last write of a value | `why` |
| [Bevy, a game engine](https://docs.rs/bevy/latest/bevy/remote/index.html) | Query, change and watch everything in a running game over HTTP. No picture and no control of time in its list | Everything can be asked, by any program |
| [Godot](https://docs.godotengine.org/en/stable/tutorials/scripting/debug/overview_of_debugging_tools.html) | A person sees and changes the running tree in the editor. The page names no way for a program | Little |
| [Playwright, for web pages](https://playwright.dev/docs/clock) | A clock that a script stops and moves, and a trace with pictures before and after each act | A trace that is kept when a test fails |
| [fast-check, for tests](https://fast-check.dev/docs/advanced/model-based-testing/) | Random acts, and the shortest way to the fault | Round 2 |
| Unity, by add-ons of others | Run code, press keys, take pictures in the editor | They show the demand. We have it built in |

We found no engine that gives an agent all of it in one: exact time, questions in code, and variants.

## What changes for round 2

Nothing in the plan. None of the reasons to change it came true. The workbench gets two more words, `rule` and `hunt`, for the spike with random hands. Then fresh agents show whether it helps.
