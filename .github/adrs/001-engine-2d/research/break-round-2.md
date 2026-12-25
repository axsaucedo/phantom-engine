# Round 2: trying to break stage

Run: 2026-12-25-engine-2d. Harness: tmp/break2/brk/main.rs (built as tmp/break2/target/release/brk), inputs in tmp/break2/in. No source in the worktree is changed.

## Faults

### A flood of scenes hangs stage and eats all memory (claims 1 and 5) - high
`tmp/break2/target-n/release/stage run /usr/bin/python3 tmp/break2/in/loop.py tmp/break2/in/small.txt` (a loop that prints one small scene without a pause; do not run it without a memory limit). 477 MB after 0.75 s, 1500 MB after about 2 s, where my limit stopped it. Ctrl-c is not heard, TERM neither, and 0 or 1 pictures come. `stage test run /usr/bin/yes SCENE` does the same. Cause: the channel has no limit, and take() in stage/main.rs loops until it is empty, which it never is. A program with a pause of 1 ms between scenes of 100 cards is fine.

### A huge size crashes stage, and the program can go on without it (claims 1, 3 and 5) - high
`{"card":true,"w":1e11}`: panic in tiny-skia alpha_runs.rs, exit 101, also when a good scene stood before. The same from 1e10 or 1e11 on for h, x of a linked part, size of a text or a sign, w of a bar, and for tmp/break2/in/path-1e30.json. The terminal is given back. A program that ignores HUP is left running (tmp/break2/in/last.py), since nobody ends it on a panic. "stage test" ends with 0 for the same scene, because it does not draw.

### A live link that is very long uses seconds and much memory for each frame (claim 3) - medium
tmp/break2/in/far-live-link-1e8.json (two cards, x 1e8, a live link): 2.1 s for a frame, 20 frames a second wanted, 1151 MB. At x 1e6 a frame takes 23 ms.

### Text in other scripts is not drawn, and nothing says so (claim 3) - medium
tmp/break2/in/scripts.json: Japanese, Arabic, Hindi, Hebrew, Korean and emoji have the width 0 and draw nothing. Only Greek and Russian come. `tree` shows `text ja at 0,0 size 0x32`, and stage says no mistake. Cause: Font::glyphs in shared/ink.rs leaves out what the one font does not have.

### A part that moves to a box further on jumps before it glides (claim 2) - high
Four columns, card c, a scene moves it. Run `tmp/break2/target/release/brk glide`. Seen before, and at the same moment after the scene:
```
col1 to col0: 432 -> 432, end 120   (right)
col1 to col2: 432 -> 120, end 744   (jumps 312 to the left)
col2 to col3: 744 -> 120, end 1056  (jumps 624)
```
Cause: Stage::take in stage/view.rs asks place(&old, i), which walks up through self.shown, but the boxes that come earlier in the scene are already taken out of self.shown and count as 0. From the first column, or to an earlier box, it looks right.

### A drop is lost when a scene arrives while the hand rests (claim 2) - high
Hold c over col2, any scene comes (also the same one), let go without a further move: `{"event":"drop","id":"c","index":null,"on":null}`. With 1 pixel of movement it says `"on":"col2"`. Same command. Cause: take() sets target to None and only a move finds it anew. An application that prints on every tick meets this each time a hand rests on the target.

### What is held stays where it was let go, away from its place, if it lost its drag (claim 2) - medium
Same command: c is held, the scene comes without "drag", let go: a second later c is still at 774,150, its place is 432,60. It stays until another scene comes.

### A part that is only pressed when a scene moves it stays behind (claim 2) - medium
Press c, a scene moves it from col1 to col3, release without a move: a second later it is seen at 120,60 and its place is 1056,60. Until another scene comes.

### A held part jumps from the hand when the scene gives it another parent further on (claim 2) - low
Hand at 774, part at 462 until the next move. Same cause as the first.

### A program that does not read its input freezes stage for good (claims 1 and 5) - high
`tmp/break2/in/bad.py`, case "never reads": the program prints one scene and sleeps, 9000 keys are typed. Then ctrl-c does nothing, and kill -TERM does nothing. Only kill -9 ends it, which leaves the program running and the terminal raw. Cause: tell() in stage/main.rs writes to the pipe in the main loop and blocks when it is full, and TERM only sets a flag. With --every 1 a tick has 18 bytes, so 64 KB are full after about an hour without any key.

### A mistake that is not said (claim 1) - medium
Same file. No red panel comes, and nothing else is said on the screen, when: the program prints nothing (7 s), prints a scene without an end of line, prints one byte that is not UTF-8 (reading stops there for good, later scenes are ignored), or ends while a program it started goes on. "stage test" does say the first two.

### The program is left running when stage has no terminal, and in test mode by TERM or INT (claim 5) - medium
`tmp/break2/target-n/release/stage run /bin/sleep 986001 < /dev/null` says "this needs a terminal", ends with 1, and the sleep goes on. `stage test run /bin/sleep 986002` stopped by TERM or by INT leaves it too.

### --watch leaves what the program had started (claim 5) - medium
`tmp/break2/in/procs.py`: with `stage run --watch FILE /bin/sh -c 'echo SCENE; sleep N; true'` each save leaves one more sleep, since only the direct child is killed. They end when the terminal is closed, unless they ignore HUP: such a one is also left after its pane is closed in a ph of our own (tmp/break2/in/close.py).

### A window of 0 by 0 cells: panic at shared/cheap.rs:223 (claim 1) - low
Terminal is given back.

### cheap.rs is up to 14 of 255 off, not 1 (claim 4) - low, not to be seen
`tmp/break2/target/release/brk fuzz 10 120`: 240 random runs of up to 120 frames (seeds 10-119 and 1000-1129), 10 runs with a fault: 2 to 14 off, in 1 to 5 numbers of the picture. Smallest: one line of width 1.5, drawn from (560.0011, 190.96722) to (582.6628, 251.93307), the same in three frames, while another item near it changes. Cause: from the second drawing on, the line is kept as a mask that was drawn moved to its own corner, and there the edge is rounded another way. Scenes: tmp/break2/fault-34.json, fault-51.json, fault-74.json, fault-101.json (the last scene of each run; the run itself is `fuzz 34 35`).

### stage scene: a click that runs a command freezes the window until it ends (outside the five claims) - see below
tmp/break2/in/scene-run.json. `stage test` hangs on it: stopped by my limit of 6 s. Command::output() is called in the main loop (stage/file.rs), so a pane should freeze too, but my try in a pane did not hit the card, so that is read from the code and not seen.

### Slow, not broken
500 live parts (tmp/break2/in/parts-500.json): 72 to 96 ms a frame, asked are 50. A mistake of 200 KB text (huge-word.json): 0.3 s a frame. 20000 parts: over 2 s a frame.

## What held
- An unchanged scene at the same moment never sends a tile: 0 in about 28000 frames, with pan, zoom, drag, appearing, vanishing, order changed, odd sizes. Outside the mask fault above the picture is at most 1 off. Resize is not driven: it starts a new Cheap. Lights (live, working) are meant to send.
- Bad JSON, NaN, 1e999, a program that exits, wrong lines in a flood: said in red, the last scene stays.
- Negative and zero sizes, empty lists, a graph in a card in a graph with the same ids under scopes, a ring of 60, a link to itself, 60 boxes deep (70 is said as a recursion limit), 2 MB of text.
- What vanished or was renamed in the hand is let go cleanly. A move to an earlier box glides rightly.
- Ctrl-c, TERM and closing the pane (in a ph of our own) leave no process for a program itself or a plain child of it, and give the terminal back. INT and QUIT from outside end stage without giving the terminal back.
- Windows of 1 row or 1 column.
- Not tried: the Ghostty window, kill -9 of stage beyond what is said above, way A beyond a few files.
