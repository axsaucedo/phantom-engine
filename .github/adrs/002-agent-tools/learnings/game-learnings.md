# What the tower defence game teaches

**The game was a test and not a promise.** The engine was not changed for it, and nothing below is built before you have assessed it.

- **Finished:** a whole game with three levels, a saved game and a table of results. Fresh agents built it from our page alone.
- **What it says about your question:** aim at user interfaces, and do it as a **layer on top** of the engine. That is my recommendation, not a decision.
- **No diagram editor.** This page proposed one as the next test. You said on 2026-12-26, 21:40 UTC, that it is not wanted. What it says about an editor below is out of date.

To play it, in a large pane:

    make -C engine-2d towers

## Your question

You wrote on 2026-12-26:

> on the game we could build a game i would just be cautious as i will mostly be building uis. so here is a consideration whether it could make sense to choose projects in this realm and optimize towards it. Similar to how qt optimizes for uis etc. vs going for full 3d engine. Or whether that would still be a layer on top even. But yeah i'd say still go forward with tower defense, just let's take the learnings and then we can assess whether implement or not

### Even the game was mostly a user interface

I counted the parts of each file that are buttons, lists, panels, text fields, hints, layout and keys. The count goes by sections, so it is rough.

| | Lines in all | Of these user interface |
|---|---|---|
| home | 510 | about 200 |
| disk | 398 | about 240 |
| timeline | 443 | about 185 |
| monitor | 466 | about 170 |
| The game | about 660 | about 315 |
| **Together** | **about 2,480** | **about 1,110, or 45%** |

**Most faults lie there too.** Two agents tried to break the game and found 15 faults. 10 of them were in the user interface. Of the nine faults that agents found in disk and timeline before, 5 were.

### What a user interface needs, and who wrote it by hand

| | Who wrote it for itself | How good it is |
|---|---|---|
| Writing text | timeline, disk, the game | In timeline and disk you can only add and delete at the end. The game has a real cursor in 47 lines, without marking, copying or undo. Its first version put the cursor in the wrong place after a click |
| A list or table that scrolls | home, disk, timeline, monitor, the game | Five versions, all different. Two had real faults |
| Buttons with all their states | home, the game | About 25 lines in the game |
| Layout that follows the pane | all five | Worked out by hand with numbers each time. This is where most faults were |
| Who has the keys | all five | A few words such as "typing" or "asking". Three faults came from it |
| A dialog over the rest | disk, the game | About 10 lines |
| Forms, tabs, menus | nobody | Not needed yet |

We do have a small library, `widgets.js`, with 80 lines. It has cards, rows and columns to look at, and nothing that you can use with a hand. Only home loads it.

### Layer on top, or built in?

**A layer on top.** The reason is what was missing below:

- **Almost everything could be written in JavaScript** on top of the engine as it is. The game proves it: text field, table, buttons, dialog and focus are about 160 lines together.
- **Only two things need the engine itself:** where each letter of a text stands, which a cursor needs, and paste.
- **The engine stays free for everything else,** and a game or a chart pays nothing for it.

Qt does the same, as far as I know: Qt Quick has a general scene below, and its controls are a module of their own on top.

![A layer on top of the engine](pictures/layer.png)

```mermaid
flowchart TD
  A["Diagram editor: the next test"] --> L["A layer for user interfaces, in JavaScript"]
  B["home, disk ... as they are"]
  C["Your next tool"] --> L
  L -->|needs only two new things below| E["The engine: shapes, motion, hand and keys"]
```

**What a layer would look like for an author,** as a sketch and not as a promise:

```js
const name = field({ label: "Name", value: "Hanna" });
const people = table({ columns: ["name", "wave"], rows: results, onChoose: r => show(r) });
dialog("Save it?", { Save: () => save(name.value), Cancel: close });
```

**What can go wrong:** a layer that wants to do everything becomes a second Qt. So it should hold only what two of our projects have already written by hand.

## Should the diagram editor be the next test?

**Yes.** It needs nearly all of it at once: writing text in place, dragging and joining, choosing several things, a side panel with fields, undo and saving. It is also something you might use every day. The game needed only one text field and one table.

## Was `js` useful?

**Yes, clearly, and it should stay.** The builder used it more than any other command.

- **It played whole games in a moment.** Two simulated players played dozens of games in each level. That is how the balance was found, and no picture or click could have done it.
- **It told why something did not move,** and brought the game into rare states such as a hundred results.
- **It has two limits.** After 2 seconds a question is stopped, and the session is over. And if a script draws only when it is woken, the picture does not show what `js` has changed.

Pictures found nearly all faults of looks. Our own hints found nothing real, and once called a good title unreadable because it glows.

## What the game wanted and the engine lacks

| | Would a user interface want it? | Where it belongs |
|---|---|---|
| Where each letter of a text stands | yes, for every text field | engine |
| Paste | yes | engine |
| To hear when the pointer comes over a thing and leaves it | yes | layer |
| To say "somebody is watching, do not rest" | seldom. A monitor might | engine, or the flag `--rest` as today |
| A question by `js` of more than 2 seconds | for tests only | engine |
| That a test shows the rest after a minute, and ends at `quit` | for tests only | engine |
| Cutting off on the canvas | no | the page should say that it is missing |

**Two faults of ours came to light.** Both are mended since 2026-12-26, 21:20 UTC:

- **A script that writes a file of its own keeps the picture awake.** The page says that this does not come back as news, but it starts the minute anew.
- **The hint for text that is hard to read** takes the glow of the text for its ground.

**The speed change brought the game little.** It draws its map on the canvas, where shapes are not handed over one by one. A picture in the largest wave takes 5 to 6 ms, so there was room anyway.

## How strong is all this?

- One game, by one agent, with one model. Two others tried to break it.
- The lines are counted roughly, and I decided what counts as user interface.
- I tried it in a ph of my own: 55 pictures a second for 90 seconds, at 12% of a core.
- **Whether it is fun and feels right, only you can say.** No person has played a whole game.

## What you decided

On 2026-12-26, 19:15 UTC: "ok run a spike for (1), as that is a common thing for game engines anyways, i know that menu components would be. but should be worth creating things that would be styled etc." So option 1 runs as a spike. You also asked what option 2 means, and it is said more clearly below.

## What the options were

1. **The layer and the diagram editor together.** *Recommended.* The first pieces come from what is written already. The editor shows at once whether they are any good.
2. **The diagram editor alone,** with its buttons, lists and fields written by hand inside it. Only afterwards the shared pieces are pulled out of what the editor turned out to need. Option 1 writes the shared pieces and the editor together.
3. **Neither for now.** The engine stays as it is, and you use what is there.

With 1 or 2 the two new things in the engine need your yes as well: where a letter stands, and paste.

---

# Replies

## "is this a problem tho? or are you saying that we could use qt instead here?"

**It is a small problem today, and no, I do not mean that we should use Qt.**

**What the worry is:** a layer is easy to begin and hard to stop. Each project asks for one more field, one more kind of list, one more option. Qt has had some thirty years and many people for that. We would have to look after every piece ourselves, and agents would have more to read before they can begin.

**At our size it is not a real problem yet.** The spike aims at about 400 lines and six components. One rule keeps it so: a piece comes in when two projects need it, and goes out when none does.

**Could we use Qt itself in a pane?** In principle yes. I would not. This is from what I know, and not tried:

- **Qt draws into windows, and a terminal pane is none.** It can draw into a picture in memory, which we would send to the pane as we do now. We would still have to pass on every click and key ourselves.
- **It is large.** It would be a download of hundreds of megabytes, a second language with rules of its own, and a build for each tool. Our engine is one program of 13 MB and one JavaScript file for a tool.
- **It is not made for agents.** They could not look at their work and ask it questions as they do now with `look`, `test` and `js`. We would build that again.
- **What we would gain** is real: text fields, tables and menus that have been right for decades, also for Arabic and for people who cannot see.

**Other toolkits:**

| | Why not |
|---|---|
| Textual, Ratatui, Ink | Made for terminals, but they draw with letters and not with pixels. No smooth motion, no curves, no light |
| A browser without a window | Can do everything, but takes hundreds of megabytes of memory for each tool |
| egui or iced, in Rust | The closest. Small, and they can draw into a picture. But each tool has to be compiled, and the look would have to be made anew |

So a small layer of our own is right as long as it stays small. **If you ever want whole forms with dozens of kinds of fields, ask again.** Then something ready-made is worth a spike.

## "Should we also build a skill? Sounds like if we want to have a first class for agents it would be via this no?"

**Yes.** The page tells an agent what the engine can do. A skill also tells it when to use the engine, and how to work until the result is good. Without one, an agent in another repository does not even know that e2d exists.

**What it would hold,** short enough to be read in one go:

1. **When to take it:** something to see and touch in a terminal pane. And when not: plain text is enough, or it has to run in a browser.
2. **The loop:** write, `look`, repair, `test` with the hand, ask with `js`, look again.
3. **The page,** as `e2d page` prints it. The skill calls it and does not copy it, so that the two never differ.
4. **The components** of the layer, once you have seen them and they stay.
5. **What has to be true before it says "done":** no `wrong`, every hint explained, seen at several sizes, worked by hand and by keys, tried with empty, broken and very large data, at rest when nothing happens, and tried by a second agent that did not build it.

**The last point is the most valuable.** In all our rounds, fresh agents with data of their own found the most.

**Where it would live:** in this repository, so that it changes together with the engine. Installing it for all your agents touches your agent settings, so that step is yours: I give you the command.

**It is now part of the spike.** A first version is written there and tried with a fresh agent that has only the skill. You see the result on the end page of the spike.

## Your other notes

You wrote "ok" to the diagram editor as the next test, to `js` staying, and to the list of what the engine lacks. The spike builds only two things of that list, where a letter stands and paste, and nothing is merged before you have seen it.
