# Proposed research, round 2

**The question has moved.** Round 1 showed that the drawing works. You now want an engine that real applications run on, that agents build with, that costs next to nothing, and whose first application stands in the tab that is always on. This round tests those three things in about an hour of spikes, with two workers at most. Nothing starts before your word, and the letters in `proposed-adrs.md` stay open. This round will rewrite ADR-002, which assumed that people write scenes in Rust.

## 1. What does an agent write?

Round 1 has the measure for plain Rust: the map took 520 lines, and every change needs a new build. So I test two ways that need neither:

- **A. A scene file.** Data that says which parts there are, how they look, and where their values come from. The engine watches the file and shows a change at once.
- **B. A program in any language that prints the scene.** On every change it prints the whole tree as JSON. The engine compares it with the last one by name, and glides whatever moved. Clicks and drops come back as lines of JSON. A widget is just a function that returns a piece of the tree.

I expect B to win: it has no language of its own to learn, and an agent can test it without a screen. A may be better for pictures with little logic.

**The test.** I write one page of documentation for each and a thin runtime under both, from the parts of round 1. Fresh workers get only the page and the program, and build two things that are not the map: a **build graph** that lights up as steps finish, and a **board** with cards dragged between columns. Then each puts its graph inside a card of its board, which is the test of composing. I write the checks before they start. Counted: whether it works the first time, errors, lines, and what they had to guess. It is one run of each, so it shows where the page fails and proves no rate.

## 2. How little can it cost?

Phactory's two studies agree on one rule: **cost is the number of pictures times the price of one.** Nearly all of their gain came from sending fewer. These carry over:

- Nothing at rest. Slow lights get a slow pace, and only what a hand moves gets 60 a second.
- What is the same for the whole picture is worked out once.
- Ghostty draws its whole window for every picture, however small the change. So drawing only a part saves our processor, and saves Ghostty the copying, but not that.
- Compare builds in turns within one run. Shares of the GPU are not steady from run to run.

**The spike** draws only the parts round the lights, keeps finished cards as pixels instead of drawing them again, and sends nothing at rest. The budget to meet, at the size of a full tab:

| | Round 1, our program | Goal, our program |
|---|---|---|
| At rest | not measured | under 1% of a core, no pictures |
| Lights, 20 a second | about 60% | under 15% |
| Dragging, 60 a second | 110 to 168% | under 80%, 95% of frames under 20 ms |
| To the terminal | about 31 KB a frame | under 5 KB |

I also measure what ph's daemon and its client spend to pass a frame on, which round 1 left out. The 31 KB are mostly ph writing every cell of the picture again, because it gives each new picture a new number. If that cannot be avoided from our side, it becomes a line for ph. If the goals are missed, drawing on the graphics card is the next question, and not in this round.

## 3. The tab that is always on

Mostly reading, plus one sketch. Ph's own research on that tab is approved and under way, and I read it without writing there. I answer three things:

- **How they stand together.** My guess: two ordinary panes in one tab, the agent and an application of the engine. The agent changes the picture by the same interface as in 1, so it can show you something and not only say it.
- **What it needs from ph.** Hover, drags that leave the pane, a feed of changes instead of asking every second, and a word when the tab is not in view or you are idle, so that nothing is drawn for nobody.
- **The smallest whole.** Engine, interface, and the map rebuilt on that interface, shown beside an agent. I try it in a ph of my own, never in yours.

## What you get at the end

Findings with commands to run, rewritten ADRs and a rewritten `WHAT-IT-COULD-BE.md`. Then I stop again. No downloads are needed.

## What I need from you

1. **Yes to this round,** or what to change.
2. **May I open one Ghostty window of my own, behind yours,** to measure what a picture costs Ghostty? Phactory's study did so. One of its windows was in front for 4 seconds, for a reason it could not prove. Without your yes I measure only up to where ph hands over, and the share of Ghostty stays unknown.
3. When you have a minute, run this in a pane, since how it feels is still open and the interface builds on it:

```sh
make -C engine-2d spike S=feel
```
