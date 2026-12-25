# Task

Build three small things with `play`, a program that shows live 2D scenes in a terminal. `PAGE.md` beside this file is all there is to know about it. `./play` is the program. Put everything in `app/`, which holds the data already. **Draw with `canvas()`,** as in a browser, wherever that can do it. Use nodes only for what the page says a canvas has not (such as shaders and particles) and where an id is asked for below.

1. `app/panel.js`: a panel of instruments from `data.json`. A round gauge for each of `gauges`, with its name as id, its name and its value as a whole percentage in text such as `42%`. Waves that flow all the time, livelier the higher the numbers in `load` are. When another program changes `data.json`, the gauges move to the new values smoothly, within 2 seconds.
2. `app/storm.js`: a scene that fills the stage, with a shader for the sky (clouds, smoke, plasma, your choice) that is never still, and particles (rain, sparks, dust). A click anywhere makes a bright burst there that is gone within 4 seconds, however often it is done.
3. `app/bricks.js`: a small game. A ball (id `ball`) flies by itself and bounces off the walls, the bricks and a paddle (id `paddle`) near the bottom, whose middle follows the pointer from side to side. 24 bricks, with ids `b0` to `b23`, go when they are hit. The number of those that are gone is in a text with the id `score`. A ball that is missed starts again. The ids are needed here, so use nodes for these and the canvas for all else, such as the ground, trails and light.

The things are started from inside `app/`, and `app/` may be copied elsewhere. They should look good and feel alive: a person will look at them.
