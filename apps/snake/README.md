# snake

The game that everybody knows, for a pane beside agents that work. Eat, grow, and do not run into a wall or into yourself.

```sh
make snake
```

| Key | |
|---|---|
| arrows, `hjkl` or `wasd` | turn. The first one begins, whichever it is |
| Space, P | pause and go on. After a pause there is a moment before it moves |
| G | go to the pane of the session that waits for you, and pause |
| Q, ctrl-c | end. The game is kept, and comes back paused where it was |

- A berry is one point and makes the snake two cells longer. After every sixth a spark comes for a short time, which is three points and one cell.
- It gets faster with the score, from 6.5 to 13 cells a second.
- A turn that comes early in a cell counts for that cell. Right before a wall time is slow for a moment.
- In ph it says at the top who waits for you. It asks `ph ls` every three seconds and changes nothing there. `--alone` leaves that out.
- The field is made for the pane in which a game begins, and grows and shrinks with the pane after that.
- The words of a card stand where they hide neither the snake nor the berry. When a long snake leaves no such room, they still keep off its head.
- While nobody plays nothing is drawn, so it costs nothing.
The game stands in `~/Library/Caches/e2d-snake.json`, or where `--save FILE` says. `make test C=snake` plays it.
