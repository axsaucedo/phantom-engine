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
- **A ring that turns: it works.** It turns all the time, so you see that the map is not frozen.
- **Red broke, green is done** and not looked at yet. Who rests steps back, and becomes a line when the pane is full.
- **The pointer on a card** opens it, and it says all. **A click** goes to its pane.
- **Hold and drag** to move the map. It stays where you let go. `Escape` brings it back.
- `n` goes to the next that waits, `Enter` to its pane.

## What does it cost?

**At rest it adds 6.4% of one core, with 13 marks that turn.** In percent of one core, for our program, ph and Ghostty together, beside a still talk:

| | Without it | With it | **Extra** | The frozen map of this morning |
|---|---|---|---|---|
| Nothing happens, the marks turn | 5.9 | 12.3 | **6.4** | 1.7 |
| A change every 10 seconds | 5.9 | 18.1 | **12** | 11 |
| A change every second | 5.9 | 44.1 | **38** | 32 |
| A hand that drags the map | 20.1 | 83.7 | **64** | 39, and nothing moved |

**On an ordinary day it is between the first two lines.** With 29 of your sessions open there was something new about every 30 seconds, counted over three minutes in the morning of 27 December.

### How the marks turn for so little

I tried three ways, with the same 13 marks:

| | Extra |
|---|---|
| Whole pictures, 20 a second | 25 |
| Whole pictures, 10 a second | 14 |
| Whole pictures, 5 a second | 10 |
| **The steps once in a small picture, then only letters, 10 a second. This is built** | **6** |

The first round is drawn whole, and the cells under the marks are kept. From then on no picture is sent. Any application can use it: `spin: true`.

## What made it feel gimmicky?

**Things that pretended to move stood still.** Each card that works had a comet on its rim, and each link two lights, and all of them were frozen. They told you nothing. And for each new word a light ran round the map.

All of that is gone. Now one thing turns: the mark of who works. Everything else moves once when it changes and then rests in its colour: a new state turns its sign in, and the light round the card swells once. A new word only fades in.

**How sure is this?** Each number is the middle of two turns of 20 seconds, in a real Ghostty window of 2704 by 1698 pixels, behind all others. The turns differ by 6 at most, and by 1 without the hand. The three ways that are not built were measured for 10 seconds, twice, on a busier Mac. The load of the Mac was 30 to 64, since other work was running. The list came from a file, so add about 0.5 for asking ph every two seconds.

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
