# dashboard

The sessions of ph beside the talk with the phantom: who needs you, who works and who belongs together, without reading.

## What you see

- **The middle is the phantom,** and below it what it does. An empty middle means that nobody needs you.
- **A bubble in amber** is a session that waits for you, with its question. The longer it waits, the larger it is. At most five come in, the oldest first, and a line under the phantom says how many more wait. A blue ring round it means that the session works on meanwhile. A session also comes in when one of its own subagents asks, with that question. When the phantom itself waits it is amber.
- **A bubble in red** is one that broke and that you have not looked at yet. The waiting ones come first.
- **The rim** has all sessions, each project an arc. A session keeps its place: where one ends a gap stays, and a new one comes at the end of its project, for which the others make room by less than one place. Blue works, a full green light is done and not looked at yet. Who rests is a small ring with only its name.
- **Small dots** at a light are its own subagents, at most four and then a number.
- **A faint thread** goes from a session to those that it started.

In a pane narrower than 88 cells the phantom is at the left and the rim is one arc at the right, so that the words have room. Where not all names fit, those that wait have theirs first.

## Start it

```sh
make -C engine-2d dashboard
```

Beside a pane, from any pane of ph (without PANE it is the one you are in):

```sh
ph new --right PANE -- tmp/target/release/e2d apps/dashboard/dashboard.js
```

`--data FILE` shows a list from a file, such as those in `data/`. `PH_BIN` names another ph. `DASHBOARD_NOW=1798300000` is the time of the made lists.

## Keys

| Key | Hand | |
|---|---|---|
| | the pointer over a session or a bubble | a card with all that it says, and its family |
| Page Down, Page Up | wheel over the card | read on in a long one |
| Tab, Shift Tab | | the next that waits: the phantom, then the oldest first, then what broke |
| arrows | | walk along the rim and across |
| Enter | click, also on the card | go to its pane: always the one whose card is open |
| Escape | | let go |
| Q, Ctrl C | | end |

## What it reads, and what it costs

It asks `ph ls --json` every two seconds, and changes nothing in ph but the pane in front, when you ask for that. It writes no file. News is at most about two seconds late.

Measured with 27 panes in a ph of our own, in percent of one core, 20 s each, one run:

| | e2d | ph daemon | the calls | all |
|---|---|---|---|---|
| nothing happens: ask every 2 s | 0.30 | 0.11 | 0.19 | 0.60 |
| nothing happens: `ph feed` stays open | 0.39 | 0.00 | 0.00 | 0.39 |
| a change every second: ask every 2 s | 0.22 | 0.13 | 0.16 | 0.51 |
| a change every second: `ph feed` stays open | 0.35 | 0.24 | 0.33 | 0.92 |

The finished dashboard at rest, 40 s: 0.29, 0.10 and 0.18, together 0.57. What the terminal needs is not in these numbers. They move by about 0.2 from run to run. The feed is cheaper only while nothing happens, and it is not documented to tell of a subagent, so it would need the list as well.

A part of the picture is made anew only when what it shows is another. Nothing is drawn while nothing changes. The ages tick once a minute in one picture, and one that begins to wait glides in for 200 ms. A moving pointer draws one picture each time that it comes to another session or leaves one, at most 20 a second, and nothing over empty ground.

## How it stops

With Q, Ctrl C or its pane. It leaves no process behind.

## Checks

```sh
make -C engine-2d test C=dashboard
```

`dashboard.test` tries what it shows. `check/dashboard.py` starts it, counts pictures in a terminal of our own, and asks a real ph of our own.
