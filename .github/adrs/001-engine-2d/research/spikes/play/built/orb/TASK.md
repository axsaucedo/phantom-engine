# Task

Build one small thing with `play`, a program that shows live 2D scenes in a terminal. `PAGE.md` beside this file is all there is to know about it, `./play` is the program.

`app/orb.js` shows an agent as a living orb, from `app/mood.json`. No cards and no boxes. The orb fills the middle of the stage, is made with a shader, and is never quite still. Its colour and its movement tell its `state`: `idle` breathes slowly, `working` swirls, faster the higher `load` is, `blocked` is amber and pulses, `done` is green and calm, `error` is red and shivers. As many small lights as `waiting` says circle round it, each with the id `wait0`, `wait1` and so on. What it `says` stands below it, in a text with the id `says`. A click on the orb sends a ripple of light outward. When another program changes `mood.json`, all of it changes over smoothly, within 2 seconds. It should look good and feel alive: a person will look at it.

It is started from inside `app/`, and `app/` may be copied elsewhere.
