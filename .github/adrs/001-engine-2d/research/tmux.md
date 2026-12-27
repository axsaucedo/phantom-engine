# Does e2d work inside tmux?

Yes, with a small change to one file, `src/pane.rs` (38 insertions(+), 7 deletions(-)). The owner asked for this trial on 2026-12-26. It is on the branch `tmux-spike` and not on main.

Tried with tmux 3.4 on a socket of its own with no config, behind a terminal that the script plays, and once inside a ph of its own. **Nobody has looked at it yet,** and a real Ghostty window was not opened.

## What works

| Tried | Result |
|---|---|
| Pictures reach the terminal behind tmux | Yes, as large as the pane, and each cell names its right place |
| Click, drag and wheel, with tmux's `mouse` on and off | Yes. A drag of 10 cells moves a shape by exactly 160 pixels |
| Two e2d side by side | Yes, each with its own picture |
| A window that is hidden and shown again | The picture is there again after 0.9 seconds |
| Detach, then attach from another terminal | The pictures are there after 0.6 to 0.8 seconds |
| Pace | 54 pictures a second, where the scene asks for 60 |
| tmux inside ph | ph passes the pictures on |

## What it took

1. tmux throws pictures away unless they are wrapped, and allows wrapped ones only with `allow-passthrough`. e2d turns that on for its own pane, so no config has to change.
2. All panes share one terminal, so two e2d with picture number 1 would show the same picture. Each takes one of 240 numbers by its process id. Two could still take the same, about once in 240.
3. The numbers begin at 16. tmux writes the first 16 colours in another form, and the number of a picture travels as a colour. The first run found this.
4. tmux draws parts of a row anew when it likes, so each cell names its row and its column.
5. tmux drops pictures while a window is hidden and tells nobody. So the last picture goes again once a second.

## What stays worse than in ph alone

- **The mouse is exact to one letter only,** so what you drag moves in steps of a letter: 16 pixels sideways and 34 down in the trial. tmux 3.4 does not pass on more.
- A picture that stands still is sent once a second, so it no longer costs nothing. What it costs Ghostty is not measured.
- Over ssh it cannot work, since pictures go by file. That is by design and was not tried.

Run it again: `python3 .github/worktrees/tmux/.github/adrs/001-engine-2d/research/spikes/tmux/tmux.py .github/worktrees/tmux/tmp/target/release/e2d`
