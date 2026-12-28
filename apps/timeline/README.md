# Timeline: what the agents did

The sessions of Claude Code over hours and days, one lane each, grouped by project. It reads the session files under `~/.claude/projects` and never writes to them. A small summary of each file is kept in `~/Library/Caches/e2d-timeline`, so that only the first start takes long.

```sh
make timeline
```

This is run from the root of the repository. In `A="..."`: `--days N` (7 when left out), `--home DIR` for another home folder with a `.claude/projects` in it, `--cache DIR`, or `--data FILE` with what `sessions.py` printed.

A bar is work, brighter where a call ran and brightest where many did. A light tick is one call. Red is a call that failed, and where many calls are one mark it is as high as their part of it. A search that found nothing and a call that was declined or forbidden are not red: the pointer says "said no". Amber is a wait for you, a small pink light something you asked. The blue line is now, and a blue dot a session at work. When a session has nothing in what you see, its lane says when it was.

| | hand | key |
|---|---|---|
| zoom, from all days to a minute | wheel | `+` `-` |
| move in time | drag | `h` `l` or left and right |
| up and down the lanes | drag, shift and wheel, or the wheel over the names | `j` `k` or down and up, `page down` `page up` `home` `end` |
| the story of a session | click | `enter` |
| read on in the story | wheel or drag | `page down` `page up` `home` `end` |
| close it, let go | click beside it | `backspace` |
| what something is | point at it | `n` `p` go from mark to mark, `a` `A` from request to request |
| find a project or words of a request | click the field | `/`, then `enter` keeps and `escape` clears |
| back to now, all of it | | `space`, `f` or `0` |
| end | | `q`, `ctrl-c` |

The checks are `timeline.test`, on `sample.json`, which is made up, and `check/timeline.py`, which runs it and more:

```sh
make test C=timeline
```
