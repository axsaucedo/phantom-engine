# The lines across the storm and the waves

2026-12-25. You saw lines across both when the pane was zoomed. The cause is found and mended in the spikes, in `spikes/shared/pane.rs`, which both programs use.

## The cause

**The terminal reads a picture while the next one is being written into the same file.** We wrote 8 files in turn, 60 a second, so a file came round again after 130 ms. A large picture takes the terminal longer. When it needs more time for a picture than we do, it falls behind, and ph lets 256 KB wait for it, which is more than 8 pictures. Then it reads files that we are writing. The upper part is the new picture and the lower part an old one, with a line between them.

**Zooming adds a second fault.** Pictures of the new size went into files whose old commands still waited. Ghostty then finds a file of another length than the command says, and shows nothing until it has caught up.

## The proof

`check/tears.py` plays the terminal in front of a real ph, takes everything in its order, and is slow on purpose. A test picture carries its own number in every row.

| | Old | New |
|---|---|---|
| The terminal needs 0 ms more for a picture | whole | whole |
| It needs 12 to 40 ms more, sizes from 149 by 51 to 300 by 110 cells | of 379 pictures 4 torn, 88 of another size | none |
| Steps that are right, both programs | 6 of 20 | 22 of 22, with two new ones for a tab that comes back |

**In a real Ghostty** (`spikes/ghostty/tears.py`, a window of our own, never in front in any look): held up by 300 ms a picture, the old program shows one clean line across, in 1 of 292 shots. Held up by 400 ms and zoomed back and forth, it shows no picture in 75 of 80. The new one shows a whole picture in all 329 shots that worked, and in 60 more with the last build. One old shot in 292 is few, so the count proves little by itself. The line in it is the proof that this fault looks like that. I did not see lines there without holding Ghostty up: every run went through the wrapper for heavy jobs, which slows our program to about 16 pictures a second. At your 60 a file is written four times as often, so more pictures should be hit. That is reasoned and not measured.

## What was ruled out

- **Scaling.** The pictures fall on whole pixels, zoomed or not. There are no seams between rows in Ghostty.
- **Half a frame from ph.** In no frame that was looked at did the cells name two pictures after a change had settled. ph holds a frame back until it is whole.
- **Too few row marks** was a real fault, but not yours. We had 83 of the protocol's 297, so a picture of more than 83 rows repeated its first row below that. A full screen mostly has fewer. It is mended too.

## The mending

1. **A file is used again only when the terminal is done with it.** macOS keeps the time when a file was last read. We set it to zero when we send a picture and look at it before we use a file again. The terminal takes pictures in their order, so one that was read frees those before it.
2. **Two later pictures have to be read, not one.** About one time in 25 macOS says that a file was read when the terminal had not opened it. I did not find out who reads it.
3. **If no file is free, the program waits.** So it never runs ahead of the terminal: at most two pictures wait, where it was ten. What is typed is still taken in.
4. **The files have one length from the start,** 64 MB with nothing in them, and the command says how much to read (`S`). Only what is written takes room: 4 pictures now and not 8, so half the memory.

It costs no speed that I could measure: 15 to 17 pictures a second before and after, 2 to 3% of a core for the test picture, no writes to the disk.

**A trap for who builds it again:** set the time by the file's name (`utimes`). My first way opened the file for writing, and on closing it macOS put the picture on the disk: 120 MB a second with many small pictures, and a third more work.

## What is left

- **At 60 pictures a second it is not measured.** The wrapper does not let a program run that fast. Whether the lines are gone for you is yours to see.
- **In a tab that nobody sees nothing is read.** Then it draws once a second, which also saves work. A key can wait up to a second there.
- **A terminal that never reads the files gets one picture a second.** `measure.py` was such a one and reads them now.
- **Two windows on one ph.** The first to read a picture frees the files. A second window that is far behind can still tear. Only ph could tell us of both.
- The number "ms a frame" at the bottom of play now holds the waiting too.
- ph could make all this simpler. What it would need is in `PH-FEEDBACK.md`.
