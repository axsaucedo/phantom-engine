# The map beside the phantom

**It is your first still, the map, and it runs.** It shows your agent sessions in the right half of a tab, beside the talk.

![The map with 27 sessions](pictures/dashboard.png)

All names in the pictures are made up. A [film of 14 seconds](pictures/dashboard.mp4) shows how it moves.

## Try it

From any pane of ph, this opens it at the right of that pane:

    ph new --right -- tmp/target/release/e2d apps/dashboard/dashboard.js

It shows your real sessions. `Tab` or `q` closes it.

## What you see

- **From left to right: who started whom.** The phantom, what it started, and what those started.
- **Amber waits for you,** as a large card with its question. The families that wait longest are at the top. The line above the map names who waits, and for how long.
- **Red broke, green is done** and not looked at yet. Who rests steps back, and becomes a line when the pane is full.
- **The pointer on a card** opens it, and it says all. **A click** goes to its pane.
- `n` goes to the next that waits, `Enter` to its pane.

## What does it cost?

**At rest it adds 1.7% of one core. That is close to nothing.** In percent of one core, for our program, ph and Ghostty together, beside a still talk:

| | Without it | With it | **Extra** | Of the extra, Ghostty |
|---|---|---|---|---|
| Nothing happens | 5.7 | 7.4 | **1.7** | 1.4 |
| A change every 10 seconds | 5.7 | 16.6 | **11** | 7.4 |
| A change every second | 5.7 | 37.8 | **32** | 20 |
| A hand that sweeps over it | 20.7 | 59.9 | **39** | 23 |

**On an ordinary day it is between the first two lines.** With 29 of your sessions open there was something new about every 30 seconds, counted over three minutes in the morning of 27 December. When many work at once it is more.

**It costs more than the ring did while things change,** which took 2 and 3.5 in the second and third line. Each change lets a light run along the link and round the card for a second and a half, and that is about 20 to 37 pictures. At rest both are the same.

**How sure is this?** Each number is the middle of three turns of 12 seconds, in a real Ghostty window of 2704 by 1698 pixels, behind all others. The turns differ by 3 at most. The load of the Mac was 14 to 38, since other work was running. The list came from a file, so add about 0.5 for asking ph every two seconds.

**To make it cheaper:** let the light run only when a state changes or somebody asks, and not for each new word. In the three minutes that was 2 of the 6 changes. I would do it only if you see the cost.

## How fast is it there?

In the phantom's tab, `Tab` switches between your list of tasks and the map, and ph starts the map anew each time. **The whole map is there after about 140 to 170 milliseconds.** It was 260. Half of the gain was a wait of 50 milliseconds in the engine that nobody needed, so every e2d program now starts that much sooner. The other half is that the map asks ph before it does anything else.

Now and then ph's answer comes a moment late. Then the pane is empty and dark for about 50 milliseconds first.

## How complex is it?

**Small.** About 250 lines of JavaScript in one file. All that is drawn is a [component](components.md), and the file only says who stands where. It reads one thing, `ph ls --json`, every two seconds, and writes nothing.

## For the builder of the phantom

- **Start:** the command above, with a pane behind `--right`, or in a pane that is there.
- **Stop:** `Tab`, `q` or ctrl-c, and it ends with code 0. Closing its pane or a signal to end works too. No process stays behind.
- **It changes** only the pane in front, by `ph focus`, after a click or Enter.
- **`PH_BIN`** names another ph. The phantom is the pane with `lead` or `phantom` set to true.
- If ph does not answer it says so, and goes on trying.

## Known

- An open card lies over its neighbours.
- In a very wide pane with few sessions the right side stays empty.
- I did not try it in the phantom's own tab.

Whether it feels intuitive only you can say.
