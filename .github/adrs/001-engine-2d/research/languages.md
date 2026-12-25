# Languages, and engines with a script on top

2026-12-25, round 3, spike 4. "Ran" means that I ran it here. "Read" means that I read it online on this day. Dates of releases and commits are from the GitHub API.

## The answer

1. **Stay with Rust for the engine.** Only C and Zig, and Swift with its checks off, were a little faster in the same loop, and none has better 2D libraries that we could not call from Rust. Skia, which is C++, now draws both test scenes from Rust in 2 ms (ran, see [borrow.md](borrow.md)). Leaving would cost about 2,300 lines that work, with the mended faults of two rounds in them, and gain nothing we could name.
2. **The language of the application is a different question,** and there the engine should not care. Printing a scene works from every language already. For motion, a script inside the engine is right, and the choice is between JavaScript and Lua.
3. **No script may touch pixels.** Even the fastest script needs 10 to 16 ms for a full tab that C fills in 3. Every engine below draws that line in the same place: the script says what is there, and the core or a shader makes the pixels.

## The same loop in each (ran)

60 frames of a moving gradient and 1,000 moving dots with soft edges, at 2352 by 1518, into a memory map. Every pixel is worked out in floating point, on one core, in the plainest way the language has. The middle of 3 turns, load about 16, and 66 for Java, where C still took 2.9. All pictures match that of C to 2 of 255, but for Pillow, whose circles have hard edges.

| | ms a frame (95%) | Memory, MB | The program | Ships as |
|---|---|---|---|---|
| **C** (clang) | 2.8 (3.3) | 1.1 | 34 KB | one file |
| **Zig** 0.15.2 | 3.9 (4.2) | 1.1 | 34 KB | one file |
| **Swift** without checks | 4.6 (5.1) | 1.7 | 58 KB | one file, its library is in macOS |
| **Rust** 1.95 | 5.0 (5.8) | 1.1 | 510 KB | one file |
| **LuaJIT** 2.1 | 9.8 (10.4) | 1.4 | a script and 0.5 MB | the engine with Lua inside |
| **Java** 17 | 10.5 (15.6) | 109 | a script and Java | not one file in a simple way |
| **Go** 1.25 | 11.3 (11.8) | 2.8 | 2.5 MB | one file |
| **Go**, C draws | 2.8 (3.3) | 3.2 | 2.6 MB | one file, needs a C compiler to build |
| **TypeScript** in Deno | 16.0 (20.5) | 33 | a script and 130 MB | `deno compile` makes one large file (not tried) |
| the same, into a memory map | 13.9 (18.8) | 19 | | needs `--allow-ffi` |
| **Swift** with checks | 19.2 (20.3) | 1.7 | 58 KB | |
| **Python** with numpy | 37.3 (38.7) | 76 | a script and Python | not one file in a simple way |
| Python, dots by Pillow | 12.2 (12.7) | 79 | | |

- Start-up, one frame included, was 70 to 100 ms for the compiled ones and Lua, 140 for Deno, 220 for Python and 560 for Java from its source. The clock counts in steps of 10 ms and the machine was busy, so only the last three differ for sure.
- The gap between C and Rust is one loop in its plainest form. I tried Rust without its limits on numbers, and that explains only a small part of it. 2 ms are no reason to change.
- Python spends most of its time on the 1,000 small dots, not on the gradient, as the row with Pillow shows. Many small calls are what a slow language cannot do.
- Zig 0.15.2 could not link against the system library of this macOS. With clang as the linker it works.
- Not tried: Kotlin, C#, Julia, Haxe, and Ruby, which is installed. They are in the list below.

## Calling C (ran)

| | One call | How |
|---|---|---|
| Rust, C, Zig, Swift | as in C, not measured apart | `extern "C"`; Zig reads C headers itself; Swift through a module map |
| LuaJIT | 1 ns compiled, 59 ns when interpreted | `ffi.cdef` with the C declaration as text |
| Deno | 2 ns | `Deno.dlopen`, and a permission |
| Go | 33 ns | cgo |
| Python | 534 ns | ctypes |

A scene of 1,000 shapes with a call for each costs a script 2 µs to 60 µs, and Python half a millisecond. So the calls are not the problem for any of them.

## What 2D libraries are alive (read)

| | Alive | Asleep or done |
|---|---|---|
| **Rust** | [vello](https://github.com/linebender/vello) 0.12.1, [resvg](https://github.com/linebender/resvg) 0.51, [skia-safe](https://github.com/rust-skia/rust-skia), [femtovg](https://github.com/femtovg/femtovg) 0.29, [wgpu](https://github.com/gfx-rs/wgpu) 31, [bevy](https://github.com/bevyengine/bevy) 0.20, [macroquad](https://github.com/not-fl3/macroquad) | [raqote](https://github.com/jrmuizel/raqote) |
| **C, C++** | [Skia](https://github.com/google/skia), [ThorVG](https://github.com/thorvg/thorvg) 1.1.4, [Blend2D](https://github.com/blend2d/blend2d), [plutovg](https://github.com/sammycage/plutovg) 1.3.3, [raylib](https://github.com/raysan5/raylib) 6.2, [SDL](https://github.com/libsdl-org/SDL) 3.4, [sokol](https://github.com/floooh/sokol) | [NanoVG](https://github.com/memononen/nanovg) |
| **Go** | [Ebitengine](https://github.com/hajimehoshi/ebiten) 2.10, [canvas](https://github.com/tdewolff/canvas), [gogpu/gg](https://github.com/gogpu/gg) without C, 174 stars, [Gio](https://github.com/gioui/gio) | [fogleman/gg](https://github.com/fogleman/gg), since 2021 |
| **Zig** | [z2d](https://github.com/vancluever/z2d), Latin letters only | [mach](https://github.com/hexops/mach) is slow |
| **Swift** | Core Graphics, Core Text, Core Image, Metal (ran, see [borrow.md](borrow.md)) | |
| **TypeScript** | [PixiJS](https://github.com/pixijs/pixijs) 8.24, [Konva](https://github.com/konvajs/konva), [two.js](https://github.com/jonobr1/two.js), [p5.js](https://github.com/processing/p5.js) 2.4, [Phaser](https://github.com/phaserjs/phaser) 4.3; without a browser [skia-canvas](https://github.com/samizdatco/skia-canvas) and [@napi-rs/canvas](https://github.com/Brooooooklyn/canvas) | [lottie-web](https://github.com/airbnb/lottie-web), since 2024 |
| **Python** | [skia-python](https://github.com/kyamagu/skia-python), [pygame-ce](https://github.com/pygame-community/pygame-ce), [pygfx](https://github.com/pygfx/pygfx), [Manim](https://github.com/ManimCommunity/manim) | [pygame](https://github.com/pygame/pygame) |
| **Lua** | [LÖVE](https://github.com/love2d/love), [Defold](https://github.com/defold/defold), [Solar2D](https://github.com/coronalabs/corona). All bring their own C++ | |
| **C#, Java, Kotlin** | [SkiaSharp](https://github.com/mono/SkiaSharp), [MonoGame](https://github.com/MonoGame/MonoGame), [libGDX](https://github.com/libgdx/libgdx), [Skija](https://github.com/HumbleUI/Skija), [Skiko](https://github.com/JetBrains/skiko) | |
| **Ruby, Julia, Haxe** | [ruby2d](https://github.com/ruby2d/ruby2d), [Luxor](https://github.com/JuliaGraphics/Luxor.jl), [HaxeFlixel](https://github.com/HaxeFlixel/flixel) | |

**The pattern:** outside Rust, C and C++, a good 2D library is mostly Skia with a binding. Changing the language does not open a door that Rust has closed.

## What leaving Rust would cost

The parts of `stage` and its drawing are about 2,300 lines. The drawing, about 600, is easy to write again. The rest is hard-won: input in pixels, flow control, placeholders that ph accepts, drawing only what changed, and the faults that the breaking worker found. C and Zig bring back crashes of the kind Rust prevents. Go is twice as slow in the pixel loop. Swift ties us to the Mac for good, and its default checks cost a factor of four.

## Engines with a fast core and a script (read)

| | Core | On top | How the two talk | Own shaders |
|---|---|---|---|---|
| **Godot** 4.8 | C++ | GDScript, C#, others | `_draw()` runs once, and [its commands are kept](https://docs.godotengine.org/en/stable/tutorials/2d/custom_drawing_in_2d.html) until `queue_redraw()` | [text](https://docs.godotengine.org/en/stable/tutorials/shaders/shader_reference/canvas_item_shader.html) with `TIME`, `UV`, `SCREEN_UV` |
| **LÖVE** 11.5 | [C++ modules](https://github.com/love2d/love/tree/main/src/modules/graphics) | Lua | The program calls draw functions every frame | GLSL as text |
| **Defold** 1.14 | C++ | Lua | [Messages](https://defold.com/manuals/message-passing/) between objects. [A render script in Lua](https://defold.com/manuals/render/) says what is drawn in which order, the engine sorts out and batches | yes, with constants set by name |
| **Solar2D** | C++ | Lua | A tree of objects whose properties the script sets | [a table](https://docs.coronalabs.com/guide/graphics/customEffects.html) with the shader as text and parameters with name, default, least and most |
| **Rive** | C++ | [Luau](https://rive.app/blog/scripting-is-live-in-rive) | Typed protocols: a script is a node, a path effect or a converter, and not the master | not said |
| **Flutter** | [Impeller](https://github.com/flutter/flutter/blob/main/engine/src/flutter/impeller/README.md), C++ | Dart | Lists of drawing commands | compiled when the application is built, so that nothing stutters |
| **PixelGUI** (ran) | Rust, tiny-skia | React in Node | A description of the tree, from which the engine finds what changed. Slow for what moves and glows, 5 pictures a second for a full panel | [text in a small language](https://github.com/zenbu-labs/terminal-browser/blob/HEAD/pixel/AGENT-DOCS.md#shaders), on the processor |
| **PixiJS** 8 | TypeScript, WebGL and WebGPU | the same | A tree. [Shapes are built once and shared](https://pixijs.com/8.x/guides/components/scene-objects/graphics), and building them each frame is advised against | [filters](https://pixijs.com/8.x/guides/components/filters) on any node |
| **p5.js** 2, Processing | JavaScript, Java | the same | `setup` and `draw` | [shaders written in JavaScript](https://beta.p5js.org/tutorials/intro-to-p5-strands/) |
| **Ebitengine** 2.10 | Go | Go | `Update` and `Draw` | [Kage](https://ebitengine.org/en/documents/shader.html), looks like Go, compiled at run time, without structs |
| **Motion Canvas** | TypeScript | the same | Motion as generator functions | [a string on a node](https://motioncanvas.io/docs/shaders/), experimental |
| **Manim** | Python on [Cairo or OpenGL](https://docs.manim.community/en/stable/guides/deep_dive.html) | the same | Animations as objects, made into a film | through OpenGL |
| **Lottie** | [ThorVG](https://github.com/thorvg/thorvg), [dotlottie-rs](https://github.com/LottieFiles/dotlottie-rs) | a file | All motion is in the data | no |
| **Bevy**, macroquad, raylib, **GPUI**, Slint | Rust or C | the same (Slint has its own language) | [Bevy](https://bevy.org/learn/quick-start/introduction/) breaks its interface about every three months | varies |

[GPUI](https://zed.dev/blog/videogame) of Zed is the best lesson for drawing on the card. It has only five kinds of things, each with a shader of its own. Shadows are a formula and not a blur, and letters are drawn once by the system and kept in one picture. My WebGPU spike does the first two and needs 3.6 ms of processor for a full tab.

## What to copy

1. **Keep what was drawn until told otherwise** (Godot, PixiJS). It fits drawing only what changed, and a program at rest costs nothing.
2. **A shader is text on any node, with named parameters and defaults** (Solar2D, Motion Canvas). `time`, `uv` and the size are always there (Godot).
3. **Two levels of effects** (PixelGUI, PixiJS): a fixed set that the engine does fast, such as glow, blur, shift and ripple, and free shaders for the rest.
4. **Errors in a shader with line and column** (PixelGUI, and Skia, which also shows the line). Deno shows how bad it is without.
5. **`setup` once and a function for every frame** (p5.js, LÖVE, Ebitengine). Every model knows that shape.
6. **Do not copy** messages between objects, scenes that only an editor can make, or a language of our own.

## Which script inside the engine

| | For | Against |
|---|---|---|
| **JavaScript**, by JavaScriptCore of macOS | Nothing to ship. Models write it best. The names of PixiJS and canvas fit | Mac only. An application of ours may have to be signed for its compiler (from memory, not tested). [quickjs-ng](https://github.com/quickjs-ng/quickjs) 0.19 or [rquickjs](https://github.com/DelSkayn/rquickjs) elsewhere, slower |
| **LuaJIT**, through [mlua](https://github.com/mlua-rs/mlua) | 0.5 MB, 1.4 MB of memory, fastest to start, calls C for 1 ns | Models know it less well, counts from 1, no types |
| **[Luau](https://luau.org/sandbox)**, through mlua | Made to be safe with foreign code: no files, and the host can stop a script. Types | Least known to models |

**I recommend JavaScript for the application, and the engine in Rust under it.** Spike 5 has fresh workers write both, and that should decide, not this table. Whatever wins, the engine needs a limit on how long a script may run, as Luau has, since one endless loop would freeze the picture.
