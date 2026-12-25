# What it could be

It is a small 2D engine that lives in a terminal pane. It draws neon lines, cards, letters and glow at true pixels, moves them smoothly, and lets a hand take hold of them. A program describes what is there, and the engine draws it, moves it and says what was clicked or dragged. Its first program is a live map of your agents in ph. It is written in Rust, needs no graphics card, and stays small enough to read in an evening.

## What you would see and do

You open the map in a pane. Every agent is a card, and a line leads to it from the one that opened it. A light runs round those that work. The ones that need you glow amber and stand in a list at the right, longest wait first. You drag the ground to move about, turn the wheel to go closer, and pull a card where you want it. You click a card to read what it says, and one more press takes you to its pane.

## Three shapes

**The smallest useful: the map.** One program for one purpose. The spike's parts, cleaned up: about 1000 lines. A second program would copy from it. My guess is 1 to 2 phases of building.

**Recommended: a small engine, and the map as its first program.** The same picture, but made of nodes in a small tree: a card holds its label and its sign, and a group moves as one. About 1500 lines, of which the engine is about 1100. A second program, such as a board of issues or a graph of a build, starts from the engine and not from a copy.

**Ambitious: an early Godot in a pane.** The engine with scene files, signals by name and scripts, so that you or an agent can make a new picture without Rust, and see it change while it runs. 3000 lines or more. It only pays if you want many such pictures, and it can grow out of the recommended one.

The line counts are estimates. The spikes have about 850 lines of shared parts and 520 for the map.
