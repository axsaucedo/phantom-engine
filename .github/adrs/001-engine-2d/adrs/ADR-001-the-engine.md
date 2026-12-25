# ADR-001: the engine

**Status:** decided by the owner on 2026-12-25.

`e2d` is a general 2D engine for a terminal pane. An application describes a scene, and the engine draws it, moves it and says what a hand does with it.

- **What it draws:** shapes, paths, text of all scripts, images, SVG files, light, sparks, shaders, and motion. Cards, links and graphs are a library in JavaScript on top, and the engine has no word for them. There is no physics, no sound, no editor and no 3D.
- **Who draws:** Skia, on the graphics card. Effects are shaders of our own through Metal, and run between Skia's drawings on the same device and queue. The last step writes the picture into the file that ph reads, so nothing is copied back.
- **Why both:** Skia draws large shapes that change in every frame for 8% of a core, where our own code needs 89. Its shader language takes 11 of 18 small Shadertoy tests, and ours 16.
- **The language is Rust.** It needs `skia-safe` 0.159.0 with its built archive, `objc2` 0.6, `objc2-foundation` 0.3, `objc2-metal` 0.3, `serde_json` and `libc`. JavaScriptCore is part of macOS. It runs on Macs only.
- **It shares no code with the 3D renderer.** It uses the same way to talk to Metal.

**What we give up:** the program has about 12 MB and takes 110 to 260 MB of memory, and a fault in Skia is not ours to mend.

## How a picture reaches the terminal

One whole picture goes for each frame, as raw pixels in a file that is mapped into memory, with placeholder characters that are written once. Sending only the parts that changed costs Ghostty more. A file is never written while the terminal may still read it.

## The light of ph's own shader

It is a switch that is off. It lights ph's neon colour in rows that have a neon letter, which is a trick and nothing that ph promises.
