# ADR-003: the first version, and its speed

**Status:** decided by the owner on 2026-12-25.

The first version is the engine with its page, its checks and its library, and projects that are used for real: the always-on tab with the map of the agents and the orb, a disk explorer, a session time line, and a monitor for builds and tests. Nothing in ph has to change first.

## The budget

It is a check, and it fails when it is broken. At the size of a full tab:

- **At rest:** no picture is sent, and under 1% of a core.
- **In motion:** under 15% of a core at 60 pictures a second for the board, the orb and the storm.
- **From the hand to the frame:** 95% within 20 ms.
- **Memory:** flat over thousands of frames.

## What makes it fast

- **Nothing is drawn when nothing changes.** The best picture is the one that is not made.
- **Three paces.** What moves by itself goes at 20 pictures a second, what a hand moves at 60, and all rests a minute after the last key.
- **The card draws, and writes the result where ph reads it.** The processor only says what is there.
- **Half the width and height** for scenes that are soft, such as clouds and light, by the word of the application.
- **The library lays out once,** and not in every frame.

## Where the time goes now, and what is next

For the orb at 55 pictures a second Ghostty takes 49% of a core, ph 12 and we 6. At 20 a second and half the size Ghostty takes 19. So the next savings are outside of our drawing: fewer and smaller pictures, and in ph a repeat of cells, which would cut 31 KB a picture to about 5, and a word when nobody looks.
