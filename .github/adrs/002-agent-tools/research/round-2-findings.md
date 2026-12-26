# Round 2: what we found

2026-12-26. 17 runs of fresh agents on your plan, all with Sonnet 5.6, each about one to three minutes. Everything was run here. One run for each case is little, so small differences mean nothing.

## In short

1. **The workbench does not help agents to find clearly more.** We had said before that it is not built then. So it is not built as I had proposed it.
2. **Two small parts of it earn their place:** `js`, to ask a running scene, and `hunt`, random hands.
3. **The best finder is a fresh agent that is told to bring its own data.** It found nine faults that are still in disk and timeline today.
4. **Nodes and SVG give equally good pictures.** A library for Python makes a tool a third shorter. Rust runs inside the engine today, with nothing new to install.
5. **ph lets everything through but the release of a key.**

## `faults`: does the workbench help?

**First, ten faults that I had planted,** each seen to make a difference before. The agents could read the code.

| | Pictures only | Today's `test` | Workbench |
|---|---|---|---|
| disk, 3 planted | 3 | 3 | 3 |
| timeline, 4 planted | 3 | 3 | 3 |
| home, 3 planted | 2 | 2 | 2 |
| **Found** | **8 of 10** | **8 of 10** | **8 of 10** |
| Of these seen to happen, and not only read | 1 | 8 | 8 |
| Time together | 3.2 min | 4.4 min | 6.2 min |
| Wrongly called a fault | none that I found | none that I found | none that I found |

With pictures only, the agents simply read the code and were the fastest. So planted faults of one line are too easy to tell the ways apart. The two that all of them missed are sums that do not add up on the screen: "3 sessions" over two rows, and counts that give 11 of 12 agents. One agent came near the second and described another effect of it.

**So I added a harder part that was not in the plan:** disk and timeline as they were before our breakers came, with nothing planted. Pictures only was left out there.

| | Today's `test` | Workbench |
|---|---|---|
| Old disk | 5 | 9 |
| Old timeline | 10 | 10 |
| **Together** | **15** | **19** |
| Time together | 5.5 min | 4.8 min |

19 against 15 leans to the workbench, but all of it comes from one run on disk. That is not "clearly more". I tried eight of these claims on today's versions, and all eight were true. The others I did not check one by one.

**What they used:** each of the five agents had all the new commands. Of the four whose sessions I counted, all four used `js` a lot, one used `why`, one used `rule` and `hunt`, and **none went back in time or tried variants.**

### Nine faults that are in our projects today

I tried each one on the version of that day. All nine are mended since, each with a check that failed before.

- **disk:** in a long find list, pointing at a row moves the list, and a click opens another file.
- **disk:** a file or folder called `progname` in an export is left out, or stops the scan.
- **disk:** a size just under the next unit reads "1024 MiB".
- **disk:** going into a very thin block brings errors while it glides.
- **disk:** the arrows do nothing after a find that leads to something too small to have a block.
- **disk:** an export with one name that is not UTF-8 does not open.
- **disk:** in a very low pane the card with the path shows only "…".
- **timeline:** a click on a lane while you type in the find field opens another session.
- **timeline:** `n`, `p` and `a` do not bring the lane into view when it was scrolled away.

## `rules`: random hands

You state what must always be true. `hunt` clicks, types, drags and resizes by chance until it is not true, and then takes away every step that is not needed.

| Tried on | Result |
|---|---|
| Old disk, rule "the line lies round what is picked" | Broken after 10 acts, in 0.1 s. Shortest way: one drag and one wait |
| Old timeline, **without any rule** | An error after 2,144 acts, in 8.6 s. Shortest way: 6 commands |
| Today's disk, timeline and home | 6,240 acts, nothing breaks |

Both old faults are real ones that were found by hand then. I knew the first when I wrote its rule, which makes that one easy. It did not find the nine faults above, since those need special data. Monitor could not be tried: a program outside cannot be played again.

## `svg`: how should an agent draw?

Two agents made the same three things, one with our nodes and one as SVG whose parts then move. **Please judge without looking up which is which:** left or right, for each pair. The answer is in `spikes/svg/answer.md`.

![Two robots](pictures/pair-robot.png)

![Two sets of gauges](pictures/pair-gauges.png)

![Two flows](pictures/pair-flow.png)

| | Nodes | SVG |
|---|---|---|
| Mistakes the engine told | 0 | 0 |
| Runs until content | 13 | 15 |
| Lines | 228 | 236 |
| Time | 77 s | 104 s |

Both agents missed the same two things: **a node that moves along a curve,** and **a glide of any number,** such as the number in a gauge.

## `words`: which languages?

Two agents made the same board of tasks in Python. One prints JSON as today, and one uses a small library that a program makes from one list of our words.

| | JSON | Library |
|---|---|---|
| Lines | 195 | 137 |
| Our 11 checks of what it does | all pass | all pass |
| Hints at three sizes | 0 | 1, a false alarm of ours about text with a glow |
| Time | 72 s | 90 s |

- **One list, many languages.** The list has 19 lines. The program that makes the libraries for Python and Rust has 72.
- **Rust as a program** draws 5,000 moving dots in 21 ms a frame, since it prints all of it as text each time.
- **Rust inside the engine** moves the same dots in 0.13 ms, and the whole frame takes 6.4 ms. It is WebAssembly, 688 bytes, and today's engine runs it as it is. The drawing itself still goes through JavaScript.

## `basics`: what gets through ph?

Tried with a ph of my own and a program that notes each byte.

| | Gets through? |
|---|---|
| Ctrl, Alt, Shift and Cmd with a letter | Yes, if the terminal sends them. Ghostty keeps some Cmd keys for itself, which I did not try |
| Right and middle click, right drag, wheel to the side | Yes |
| Paste, as one piece | Yes |
| Copy | Yes, says ph's own documentation. Not tried here |
| Whether anybody looks: another window or another tab in front | Yes, both |
| A key that is held | Comes as the same key again |
| **A key that is let go** | **No. ph drops it.** A game that needs "as long as the key is down" needs a change in ph |

## What did not go as planned

- Godot was not opened, as round 1 says.
- The harder part of `faults` came after I had seen the first results. It is marked as such above.
- The faults that breakers had found in monitor were not tried with random hands.
