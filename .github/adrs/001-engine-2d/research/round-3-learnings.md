# Round 3: learnings, as they happen

- 2026-12-25. **One scene, several ways to make it.** Printing a scene, a script with live nodes, and the canvas calls of a browser all end as the same tree in JSON. So the choice of what an agent writes does not split the engine. The general layer is about 1,200 lines beside the parts of round 1.
- 2026-12-25. **A script inside the engine needs no dependency on macOS.** JavaScriptCore is part of the system, and 15 of its C functions are enough. A loop without an end is stopped after 2 seconds, and a mistake is said with its line. The function that sets that limit is not in Apple's headers, only in the framework.
- 2026-12-25. **Much of what a download would bring is on this Mac already:** Core Graphics, Core Text, Core Image, Metal, WebKit, JavaScriptCore, Cairo with Pango, LuaJIT, and WebGPU in Deno.
