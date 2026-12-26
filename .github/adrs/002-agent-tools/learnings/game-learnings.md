# What the tower defence game teaches

**State:** the game is being built. This page is filled when it is done.

**The game is a test and not a promise.** The engine is not changed for its sake. What it misses is written down here, with whether a user interface would miss the same. Nothing of it is built before the owner has assessed it.

## An open question for the next record

The owner, on 2026-12-26, on the choice of the project:

> on the game we could build a game i would just be cautious as i will mostly be building uis. so here is a consideration whether it could make sense to choose projects in this realm and optimize towards it. Similar to how qt optimizes for uis etc. vs going for full 3d engine. Or whether that would still be a layer on top even. But yeah i'd say still go forward with tower defense, just let's take the learnings and then we can assess whether implement or not

**In short:** should the engine and its test projects be aimed at user interfaces, as Qt is, or is that a layer on top of a general engine?

It is **not decided.** When the game is done, this page answers as far as the evidence goes:

1. What does a user interface need that a game does not? Writing text, lists that scroll, layout that follows the pane, focus and keys, forms, tables.
2. Which of these did home, disk, timeline, monitor and the game have to write for themselves, and in how many lines?
3. What would a layer of widgets on top look like, against building them into the engine?
4. Should the diagram editor be the next test? The owner named it as closer to what he builds.
