# ADR-001: faster scenes, and a question to a running project

**Status:** decided by the owner on 2026-12-26.

The engine stays small. Two things come in, and each has to be of use to a real project.

## What moves is handed over as numbers

When only `x`, `y` or `rotation` of a shape changed, the script hands the engine three numbers: which shape, which field, which value. Every other change goes as text, as all changes did before.

- **Both ways lead to the same scene.** Each value and each pixel is the same, whichever way a change took.
- **The way of text stays,** for all else and as what the other is compared with.
- **What is doubtful goes as text:** a value that is no plain number or is too large, a shape that glides or moves by itself, and the first time that a field is set. So every mistake is told as before.
- **There is one way to draw.** Equal shapes are not drawn in one step, since their edges come out differently.

One check plays the same random changes both ways, and compares.

## An agent can ask a running project

`js CODE` in `e2d test` runs any JavaScript inside the project and prints the answer as JSON. It sees everything in the file, also what is declared with `let` and `const`, and it can change it.

- A mistake in the question is told as any other, and the session goes on.
- It reaches projects in JavaScript only. A program that prints its scenes is told so.
- What was changed by `js` is not what a hand did. So a test of what a person can do uses the hand.

There is no recording of the past, no going back and no random hands. A tool of that kind comes in only after a real project has missed it.

## How an author writes

There is one way to draw, the shapes of the page. There is no library for other languages: a program prints its scene as text. Rust runs inside the engine as WebAssembly without any help from us.
