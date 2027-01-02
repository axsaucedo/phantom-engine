# dashboard

The sessions of ph as a map, beside the talk with the phantom: who waits for you, who works and who started whom, in one glance.

## What you see

- **The phantom is at the left.** To its right stands what it started, and right of those what they started, each joined to its parent by a link.
- **Who waits for you is amber,** with a large card and its question, two or three lines of it. The families that wait longest are at the top. A ring round the amber sign means that the session works on meanwhile. A session also waits when one of its own subagents asks, with that question.
- **Above the map:** how many agents, how many in each state, and who waits with the age: the phantom first if it waits, since it is the one you talk to, and then the oldest first. The oldest is always named, and what has no room is a number. A long name ends with dots.
- **Red** broke. **Green** is done and not looked at yet. Who works has a ring that turns. Who rests steps back. Small dots on a card are its own subagents.
- **What the phantom did not start** stands below it, the roots of one project under the name of that project. Two projects of the same folder name say the folder above as well: acme/web, globex/web.

The map paints no ground of its own, so the terminal's ground and its wallpaper show as in the pane beside it. The cards are a purple tone of 8 percent over it, as on the board. Frames, signs and words are solid, and nothing shines through a card from behind.

A session keeps its place. Only when somebody begins or ends to wait does the order change, in a glide of 200 ms.

When the pane is full, first who rests becomes a slim line, then as many of one parent as the pane has no room for fold into one line ("5 rest"), which names them under the pointer and opens by a click or Enter, then all others become lines, then a question gets shorter. Room that is left after a step goes back to the first sessions from the top. 40 sessions fit so in a pane of about 85 by 50 cells. Beyond that the wheel and Page Up and Page Down move the map. A family deeper than the pane is wide goes on below its parent.

## Start it

From the root of the repository:

```sh
make dashboard
```

Beside a pane, from any pane of ph (without PANE it is the one you are in):

```sh
ph new --right PANE -- "$PWD/tmp/target/release/e2d" "$PWD/apps/dashboard/dashboard.js"
```

As the map of ph, which the Phactory Floor beside the phantom opens. It is a plugin of ph, and needs a ph whose plugins can have a line `map`:

```sh
make plugin
ph plugins add tmp/plugin/dashboard
```

`y` on its page is all it takes. The plugin has the built `e2d` in it, so the `y` is for that program too, and it stays when this folder moves. After a change, `make plugin` and then `ph plugins update dashboard`.

`--data FILE` shows a list from a file, such as those in `data/`. `PH_BIN` names another ph. `DASHBOARD_NOW=1798300000` is the time of the made lists.

## Keys

| Key | Hand | |
|---|---|---|
| | the pointer stays on a session | its card opens and says all |
| | hold and move | the map goes with the hand, any way, and stays there. N, the arrows, H J K L, G G, Shift G and Backspace bring it back |
| Ctrl D, Ctrl U | | half a pane down or up |
| Page Down, Page Up | wheel | move the map, or read on in a long card |
| N, Shift N | | the next that waits: the phantom, then the oldest first, then what broke and was not looked at |
| arrows, H J K L | | walk from card to card |
| G G, Shift G | | the topmost card, the lowest card |
| Enter | click | go to its pane: always the one whose card is open. On a line of the rest: show them |
| Backspace | | one step back: let go of the open card, then bring the map back, then fold again what was opened, and then end |
| M, Tab, Q, Ctrl C | | end. In the phantom's tab ph then shows what was in this pane before the map |

## How fast it is there

It starts anew at each switch, so it asks ph before it does anything else. From the start to the whole map it takes about 140 to 170 ms, measured with real sessions while the Mac was busy.

## What it reads, and what moves

It asks `ph ls --json` every two seconds, and changes nothing in ph but the pane in front, when you ask for that. It writes no file. News is at most about two seconds late. Why it asks and does not keep a feed open: asking costs 0.6 percent of a core with 27 panes, and the feed does not tell of subagents.

**Only the rings of who works turn all the time.** They cost no pictures: their twelve steps are kept once, and then only letters change. Everything else moves once and then rests in its colour. Another word fades in, in 200 ms. Another state turns its sign in, and the light round that card swells once for about a second and a half. Only one such light swells at a time, however much changes. After each change the rings are drawn for one round, 1.2 seconds, so a word is about 26 pictures and a state about 52, measured. The ages tick once a minute. A pointer that passes draws nothing: a card opens when the pointer has stayed on it for a tenth of a second.

All that is drawn is a part of `lib/ui.js` or `lib/map.js`. The dashboard only says who stands where.

## Checks

```sh
make test C=dashboard
```

`dashboard.test` tries what the map shows with 0, 1, 3, 12, 27, 40 and 80 sessions, odd and torn lists and all sizes. `check/dashboard.py` starts it, counts pictures in a terminal of our own, and asks a real ph of our own. Whether it looks right only you can say.
