# What the tower defence game teaches

**The game was a test and not a promise.** The engine was not changed for it, and nothing below is built before you have assessed it.

- **Finished:** a whole game with three levels, a saved game and a table of results. Fresh agents built it from our page alone.
- **What it says about your question:** aim at user interfaces, and do it as a **layer on top** of the engine. That is my recommendation, not a decision.
- **Next test:** the diagram editor. Yes, I would take it.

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

**Two faults of ours came to light.** They are not mended:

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
