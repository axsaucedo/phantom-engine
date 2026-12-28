# home

The tab that is always on: the agents of ph as something alive.

- **The orb** is one agent. It breathes when it is idle, swirls when it works, pulses in amber when it waits for you, is green when done and red when it failed. What it says stands below it, and a small light circles it for each other agent that waits for you.
- **The map** is all of them: each a card below the one that opened it, those that wait first, and at the side those that wait, the longest at the top.

## Start it

From the root of the repository:

```sh
make tab
```

In a pane of ph this opens a tab with an agent at the left and home at the right, or goes to it if it is there. `HOME_COMMAND` is the command of the agent, else it is ph's default program. `E2D_BIN` is the engine, else the one that `make build` made.

`e2d home.js` alone shows it in the pane you are in. It asks `ph ls --json` once a second (`PH_BIN` for another ph) and changes nothing there but the pane in front, when you ask for it. The orb is the agent called `home`, or the one that `HOME_AGENT` names, else the one of the first tab. `--data FILE` or `HOME_DATA` shows a list from a file. `HOME_FPS=60` moves the orb at 60 pictures a second in place of 20, which costs the terminal more.

ph does not say since when an agent is in its state, so home notes when it saw the change. What was so before home was started reads "since before 09:12".

## Keys

| Key | Hand | |
|---|---|---|
| Space | click on the orb | to the map, and back |
| Tab | click in the list at the side | the next that waits |
| H J K L, arrows | click on a card | walk; the side shows all that the agent says |
| Enter | second click, or the button | go to its pane |
| + - | wheel | zoom |
| | drag | move the ground |
| F | | fit all |
| U D | wheel over the side | read on in a long message |
| Backspace | click on the ground | let go. Backspace once more goes back to the orb |

In a pane of less than 20 rows what you read covers the map: Backspace brings it back.

## Checks

```sh
make test C=home
```

`home.test` is what `e2d test` runs on the made lists in `agents/`. `check.sh` runs it, and tries what needs ph with a stand-in.
