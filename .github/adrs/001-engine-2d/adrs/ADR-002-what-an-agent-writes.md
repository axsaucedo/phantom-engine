# ADR-002: what an agent writes

**Status:** decided by the owner on 2026-12-25.

An application is written by an agent, from one page of documentation. There are two ways, and both make the same scene, a tree of nodes.

- **A script in JavaScript inside the engine.** Nodes are live objects, and a function runs for each frame. The page leads with it.
- **A program in any language that prints the scene** as a line of JSON when something changes, and reads events as lines of JSON. It suits what changes now and then.

**The words are those that models know:** SVG and CSS for shapes and paint, PixiJS for nodes, Shadertoy for shaders, and the canvas of a browser.

## Why JavaScript and not a small language of our own

Godot has one that looks like Python, and it is pleasant for people who learn it once and use it for years. Our authors are models. They have read more JavaScript for pictures than any other language, so they write it from memory, and a language of our own would have to be taught by the page each time. macOS has a fast engine for it built in, so there is nothing to ship, to update or to mend. Four fresh workers wrote working scenes from one page, and none of their troubles came from the language. Who prefers Python prints scenes from Python.

## Shaders

A shader is a small program that the graphics card runs for every pixel. An agent can write any, as text. The engine guards the screen:

- It refuses a loop whose end it cannot see before the shader runs, since such a loop can freeze the screen.
- It tries a new shader in small pieces, and refuses one that needs more than 200 ms for a frame.

## How an agent verifies its work

This is a part of the engine and not an extra. One command runs an application without a screen and with a clock of its own. It gives pictures of several moments, what changed between them, the tree, the timings, and each mistake with its line. It clicks, drags and types like a person, and changes data files on the way. No mistake is silent. The page and this loop are good when fresh agents build from the page alone and say so.

An application is a program and runs with the owner's rights. It is no place for code from strangers.
