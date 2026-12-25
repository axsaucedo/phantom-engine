# What it could be

It is a way for your agents to show you things and take your hand. An agent writes a small program that says what there is to see: cards, lines, signs, buttons. The engine draws it in neon in a terminal pane, moves everything smoothly, and tells the program what you clicked or dragged. It costs next to nothing when nothing happens.

## What you would see and do

You open the tab that is always on. At the left is your agent, in its ordinary terminal. At the right is the map: every agent is a card, with a line from the one that opened it, a light round those that work and amber round those that need you. You click a card and go to its pane.

You say "show me what is left before the release". The agent writes thirty lines, and the picture at the right becomes a board. You drag a card to another column, and the agent reads what you did from the file. You ask for the build inside that card, and it puts the graph there, because any widget goes into any box. Two agents have questions, and you answer them by clicking.

## Three shapes

**The smallest useful: the map alone.** It has one purpose and is written in Rust. It is the least work, and an agent can change nothing about it without building it anew.

**Recommended: the engine, its page, and the map as the first application, beside the agent.** The engine is about 2300 lines of Rust. The page is one screen that an agent reads before it writes. The map is about 50 lines of Python. The spikes are close to this, so what is left is to make them solid: links that go round cards, text that wraps, letters of other scripts, the budget as a check, resting as ph does, and one command that opens the tab.

**Ambitious: a place where applications collect.** The agent keeps those it made, you call them up by name, and ph has a fixed place for them. ph feeds them its changes and tells them when nobody looks. This needs work in ph and grows out of the recommended one without starting over.

The line counts are those of the spikes, so what is built may differ.
