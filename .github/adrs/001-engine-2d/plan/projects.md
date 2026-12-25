# The projects of the first version

What each must do. They are written by fresh agents from the page alone.

## home, what stands in the tab that is always on

`apps/home/home.js`: the agents of ph as something alive.

- **The orb** is one agent: a shader that breathes when it is idle, swirls when it works, pulses in amber when it waits for you, is green when done and red when failed. What it says stands below it. Small lights circle it, one for each other agent that waits for the owner. The one in `research/spikes/play/built/orb/orb.js` is the model: make it at least as good.
- **The map** is all agents: a card for each with its sign, name and last message, a line from the one that opened it, those that wait first and listed at the side, longest wait first.
- A click on the orb, or Space, glides to the map and back. In the map a click on a card shows all it says and since when; a second click, or Enter, goes to its pane with `ph focus`. Arrows walk, Tab goes to the next that waits. The wheel zooms at the pointer, a drag moves the ground, F fits all.
- The data is `ph ls --json`, asked once a second without stopping the picture, and `PH_BIN` or `ph` is the program. `--data FILE` or a file named in `HOME_DATA` takes its place for tests. The orb is the agent named `home` or the one that `HOME_AGENT` names, else the first tab's.
- 0, 1, 12 and 80 agents all look right. Agents come, go, change their state and their parent while a card is held.
- `apps/home/open.sh` opens the tab in the ph it is run in: an agent's pane at the left (the default program of ph, or `HOME_COMMAND`) and home at the right. If the tab is there already it goes to it.

## disk, where the space went

`apps/disk/disk.js`: the disk usage of a folder as nested blocks, as large as what they hold.

- It asks `target/release/disk-usage --json FOLDER` (`DISK_USAGE` names another), which prints the export format of ncdu 1.2, and shows that it scans meanwhile. That repository is read only. `dsize` is the space on disk. A hard link counts once, as in ncdu.
- A folder can have millions of files and an export of hundreds of MB. So a small program of ours between (`apps/disk/scan.py`, Python's standard library, streaming) makes a tree of at most about 20,000 nodes of it: what is too small to see is summed up as "N smaller". The sums must be right to the byte.
- Blocks are laid out as a squarified treemap, folders with their name and size on top, at least three levels deep, so that sizes can be compared by eye. The colour says the kind of file by a few quiet hues, and never amber, green or red.
- A click or Enter glides into a folder, Escape or Backspace out of it, with the path above that can be clicked. The pointer shows the full path, size, share and number of files. Arrows go to the neighbour in that direction. `/` finds by name. `c` copies nothing and deletes nothing: it shows the path to copy.
- A list at the side has the ten largest of what is shown.

## timeline, what the agents did

`apps/timeline/timeline.js`: the sessions of coding agents over hours and days, as lanes on a time line.

- `apps/timeline/sessions.py` (Python's standard library, read only) reads the session files of Claude Code under `~/.claude/projects` (one JSON object a line, with `timestamp`, `type`, `message`, `cwd`, `sessionId`, tool calls and their results) and prints what is needed: for each session its project, start, end, the turns of the person, the stretches where the agent worked, each tool call with its name, its length and whether it failed. `--home DIR`, `--days N` (7 when left out). It must take gigabytes of files in seconds after the first time: it keeps a small summary for each file by size and time of change in `~/Library/Caches/e2d-timeline` or where `--cache` says. It never prints the text of a message, only the first 80 characters of what the person asked.
- One lane for each session, grouped by project, the newest first. Work is a bar, a call a mark on it, a failed call red, waiting for the person amber, and the person's words a small light. Now is a line that moves, if a session is live.
- The wheel zooms in time at the pointer, a drag moves, from a week to a minute, with a scale that has round times at every zoom, in local time, right over the change of summer time. Shift and wheel, or the arrows, go up and down the lanes. The pointer tells what something is. A click on a session shows its story at the side: what was asked, how long it worked, calls by tool, failures. `/` finds a project or words of a request.
- Hundreds of sessions and 100,000 calls stay smooth: what is smaller than a pixel is drawn as one.

## monitor, a build or a test run as it happens

`apps/monitor/monitor.py`, a program that **prints scenes** (the second way of the page): `e2d run python3 apps/monitor/monitor.py [make arguments]` runs `make` with these arguments in the present folder and shows its steps as a graph that lights up.

- How the steps are known, with macOS's make 3.81 and any Makefile, without changing it: `make -pn ARGS` prints the rules, so the steps and what they need are known before; then `make 'SHELL=WRAPPER $@' ARGS` runs each line of a recipe through a small program of ours that is told the target, says when it starts and ends and with what code, and runs the line exactly as the shell would have. Recipes, output, exit code, `-j`, `.PHONY`, recursive make and variables must behave as without us: prove it on several Makefiles by comparing.
- Each step: its name, waiting, running (with its time so far), done (green, with its time), failed (red), skipped as up to date (pale). Links from what it needs, that run round the cards. What runs now is easy to find in a graph of 60 steps: the view follows it until the person moves it.
- The end of the output of the running or the chosen step stands below, with control codes taken out. A click or the arrows choose a step. When it is over it says so with the whole time, and how it ended. `r` runs it again, `q` or ctrl-c ends it with all that it started. Its exit code is that of make.
- `--log FILE` keeps the plain output.
- Lines of `cargo`, `pytest` and tests that count ("12 of 40") show as progress in the step, if that can be read for certain. If not, no guess.

## For every project

- It is used for real, by the owner, at any size of pane: 149 by 49 cells, 211 by 60, 100 by 30, 60 by 40 and a tall narrow one. Nothing is cut off, overlaps or is too small to read at any of them. A pane that is resized or zoomed keeps the place where he is.
- It works with real data of any size, with none, with broken data and with names of every kind (long, Arabic, emoji, control characters).
- It rests when nothing happens. It never writes to what it shows.
- It looks finished: neon on dark purple as the page says, things glide in 200 ms, and amber, green and red mean waiting, done and failed and nothing else.
- What the hand can do is said at the bottom in a few words. Everything the mouse does a key does too.
- Its checks stand beside it as a file that `e2d test` runs, and they pass.
- README.md beside it: what it is, the command to start it, the keys. Short.
