# Architecture

These files are the architecture as it is now, one per area, and the single source of truth. Read them first. A change that alters a decision edits its file in the same change, and git has the history. Where a file and the code disagree, the code wins and the file is fixed.

`e2d` draws a living 2D scene in a pane of a terminal. The engine is one program in Rust that draws with Skia on the graphics card. An application is one JavaScript file that the engine runs inside itself, or a program in any language that prints its scene as lines of JSON. Checks drive the real program from outside.

| File | Covers |
|---|---|
| [engine.md](engine.md) | The program: scenes, the two ways to write an application, drawing, the terminal, pace and cost, and what it refuses |
| [applications.md](applications.md) | The page that authors read, the libraries of components, the six applications and where each gets its facts |
| [checks.md](checks.md) | `look` and `test`, the checks of the engine, where their answers come from, and what no machine can judge |

## What runs

One process, `e2d`, in the pane where it was started, with no server and no configuration. A script runs inside that process. A program behind `e2d run` is a child of it. Applications start helpers of their own: `ph ls --json`, `python3`, `make`.

```mermaid
flowchart LR
    app["an application<br/>a .js file, or a program that prints JSON"]
    engine["e2d<br/>scene, motion, hit test, Skia on Metal"]
    term["the terminal<br/>ph in Ghostty"]
    app -->|a scene of nodes| engine
    engine -->|clicks, keys, sizes| app
    engine -->|whole pictures, by file| term
    term -->|mouse in pixels, keys| engine
```

## How to run it

`make` lists all commands. The ones to know:

```sh
make setup      # once: fetch what the build needs into tmp/
make build      # tmp/target/release/e2d
make gallery    # the components, page by page, in this pane
make run A=app.js
make test       # the checks, about ten minutes. C=guard for one
make lint       # clippy, ruff and shellcheck, and every warning is a mistake
make film       # the films of the README, drawn without a screen
```

It builds and runs on a Mac with an Apple chip only. `make test` is timed, so a busy machine can fail `pace`.

## Where things are

| Folder | What is in it |
|---|---|
| `src/` | the engine, about 5,300 lines of Rust, and `prelude.js`, the words that a script finds |
| `lib/` | components in JavaScript that a script loads: `ui.js`, `map.js` |
| `apps/` | the dashboard, the snake and the gallery of the components |
| `examples/` | four applications that show what can be built: disk, timeline, monitor and towers |
| `check/` | the checks, in Python, and the pictures they compare with |
| `docs/` | `PAGE.md`, which the program prints with `e2d page`, the pictures, and the script that draws the films |
| `skills/e2d/` | a skill that tells an agent how to build with e2d |
| `.github/adrs/` | the design record of how it came to be: research with spikes, the decisions with the options that lost, plans and learnings. It is history and is not kept current |
