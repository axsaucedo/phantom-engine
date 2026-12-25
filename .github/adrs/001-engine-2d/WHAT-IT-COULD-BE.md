# What it could be

It is a small 2D engine for the terminal that agents write for. Think of three.js in two dimensions: shapes, light, sparks, shaders and motion, at true pixels, in a pane. An agent writes a short script and sees at once what it made. You can touch all of it.

## What you would see and do

You open the tab that is always on. At the left is your agent, in its ordinary terminal. At the right it is there as a living orb. It breathes when it has nothing to do and swirls when it works. It turns amber when it needs you, and small lights circle it for each one that waits. You click it, and the map of all your agents opens.

You say "show me how the build is doing". The agent writes fifty lines, and there is a panel with round gauges and waves that rise with the load. You say "put that on the board", and it stands inside a card, because anything goes into anything. You drag the card to another column. While you wait, you ask for a small game, and it writes that too.

None of these was built into the engine. A card is a widget from a library. A gauge is an arc and a number. The orb is a shader of sixty lines. What an agent makes well can go into the library, and the next one starts from there.

## Three shapes

**The smallest useful: cards and maps.** The six parts of round 2 with the map on them. Good for boards and graphs. Each new kind of picture would need work in the engine.

**Recommended: the general engine on the graphics card, with a library of widgets.** Skia draws the shapes and letters, and our own shaders do the rest. About 4,000 lines of ours when it is solid, of which most exist as a spike. It has one page for agents, a test mode, and the board, the map and the orb as its first applications, in the tab beside the agent. It runs on your Mac.

**Ambitious: a place where it all collects.** Agents keep what they made and build on each other's work. ph gives it a fixed place, feeds it its changes, and lends its own shader to pictures that ask for it. This needs work in ph, and it grows out of the recommended one without starting over.

The line counts are those of the spikes, so what is built may differ.
