# The dashboard beside the phantom

**It is ready to try.** It shows your agent sessions in the right half of a tab, beside the talk. This page has your two answers: how complex it is, and what it costs.

![The dashboard with 27 sessions](pictures/dashboard.png)

All names in the pictures are made up. A [film of 14 seconds](pictures/dashboard.mp4) shows how it moves.

## Try it

From any pane of ph, this opens it at the right of that pane:

    ph new --right -- tmp/target/release/e2d apps/dashboard/dashboard.js

It shows your real sessions. `q` closes it.

## The idea

**The empty middle is the message.** The phantom stands in the middle and your sessions round it, each project an arc. A session that needs you comes in as an amber bubble with its question. So when nothing is in the middle, nobody needs you, and you see that without reading.

- **The longer it waits, the larger the bubble.** At most five come in, the oldest first, and a line says how many more wait.
- **Red and smaller** is a session that broke, until you have looked at it.
- **Each session keeps its place,** so that you learn where it lives. Resting ones step back.
- **A click goes to the pane.** The pointer over a session shows all that it says, and who started whom.

Two other ideas were drawn and lost:

| | Why it lost |
|---|---|
| [A tree](pictures/sketch-tree.png), the phantom as its root | It shows families best and is the safe second. But one reads it like a list |
| [A window of coloured glass](pictures/sketch-glass.png), size is urgency | The loudest. But nearly every session moves when one begins to wait, so nothing has a place |

## How complex is it?

**Small.** 319 lines of JavaScript in one file, and **nothing new in the engine.** It reads one thing, `ph ls --json`, every two seconds, and writes nothing.

A fresh agent found eight faults in it. All are mended, each with a check. The worst was that a question of a subagent did not count as waiting.

## What does it cost?

**At rest about 2% of one core. That is close to nothing.** In percent of one core, for all three programs together, beside a still talk:

| | Without it | With it | **Extra** | Of the extra, Ghostty |
|---|---|---|---|---|
| Nothing happens | 5.9 | 7.5 | **1.6** | 1.4 |
| A change every 10 seconds | 5.9 | 7.9 | **2** | 1.6 |
| A change every second | 5.9 | 9.4 | **3.5** | 2.6 |
| A hand that sweeps over it | 19.3 | 45.6 | **26** | 18 |

Add about 0.5 for asking ph every two seconds. In this measurement the list came from a file.

**For comparison:** home, with its orb that always moves, takes 26 extra at rest.

**How sure is this?** Each number is the middle of three turns of 12 seconds, in a real Ghostty window of 2704 by 1698 pixels, behind all others. The load of the Mac was 9 to 29, since other work was running. An earlier run gave 3.4 at rest and 7 with a change every second, and one with more turns gave 0.9 at rest. So take **1 to 3 at rest, and 3 to 7 while much changes.** On a larger screen it is more, since the picture has more pixels.

### Why it is cheap

- **Nothing is drawn while nothing changes.** Not one picture, for minutes. The ages tick once a minute, in one picture.
- **A change is a short motion:** 13 pictures in 200 ms when one begins to wait, one picture for new words.
- **A moving pointer** draws only when it comes to another session, at most 20 times a second.

### Could it be cheaper still?

| | Saves | Costs in looks |
|---|---|---|
| No motion at all | a little, only at a change | a bubble is suddenly there, and the eye may miss it |
| Half as many pixels | about 13 while a hand sweeps, next to nothing at rest | softer letters. I would not |
| ph tells of news by itself, instead of being asked | about 0.2 at rest, but it costs more while much changes | nothing |

**I would leave it as it is.** Nearly all that is left is Ghostty putting a new picture on the screen.

## For the builder of the phantom

- **Start:** the command above, with the name of the phantom's pane behind `--right`. I tried it beside a shell in a ph of my own, and **not in the phantom's own tab.**
- **It reads** `ph ls --json`. `PH_BIN` names another ph. The phantom is the pane with `lead` or `phantom` set to true.
- **It changes** only the pane in front, by `ph focus`, after a click or Enter.
- **It stops** with its pane or with `q`, and leaves no process behind. If ph does not answer it says so, and goes on trying.
- **Width:** from 88 columns on it is a full circle. In less it is half a circle, with the phantom at the left.
- **What ph could do for it:** `waiting_since` moves by a second between two calls, and nothing tells of a subagent that asks except the full list.

## Open questions

1. **Do you like the circle?** If not, the tree is drawn and could take its place.
2. **Should finished sessions come in too,** in green, until you have looked? Today they are only a green light at the rim, so that the middle stays for what needs you.
3. **Five bubbles at most:** is that right for your days?

Whether it feels intuitive only you can say.
