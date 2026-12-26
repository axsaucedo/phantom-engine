# Timeline: what the agents did

The sessions of Claude Code over hours and days, one lane each, grouped by project. It reads the session files under `~/.claude/projects` and never writes to them. A small summary of each file is kept in `~/Library/Caches/e2d-timeline`, so that only the first start takes long.

```sh
tmp/judge/e2d apps/timeline/timeline.js
```

Behind the file: `--days N` (7 when left out), `--home DIR`, `--cache DIR`, or `--data FILE` with what `sessions.py` printed.

A bar is work, brighter where a call ran and brightest where many did. A light tick is one call. Red is a call that failed, amber a wait for you, a small pink light something you asked. The blue line is now, and a blue dot a session at work. When a session has nothing in what you see, its lane says when it was.

| | hand | key |
|---|---|---|
| zoom, from all days to a minute | wheel | `+` `-` |
| move in time | drag | `h` `l` or left and right |
| up and down the lanes | drag, shift and wheel, or the wheel over the names | `j` `k` or down and up |
| the story of a session | click | `enter` |
| close it, let go | click beside it | `escape` |
| what something is | point at it | `n` `p` go from mark to mark, `a` `A` from request to request |
| find a project or words of a request | click the field | `/`, then `enter` keeps and `escape` clears |
| back to now, all of it | | `space`, `0` |

The checks are `timeline.test`, on `sample.json`, which is made up, and `check/timeline.py`, which runs it and more:

```sh
python3 check/timeline.py
```
