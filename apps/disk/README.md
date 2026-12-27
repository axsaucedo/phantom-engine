# disk

Shows where the space of a folder went: blocks inside blocks, each as large as what it holds, coloured by the kind of file. It only reads.

```sh
make disk A=FOLDER
```

This is run from the root of the repository, and without `A=` it shows the repository. A folder is scanned by [disk-usage](https://github.com/axsaucedo/phootprint), which has to be in the path, or be named by `DISK_USAGE`. A saved export of ncdu or of `disk-usage --json` needs no scanner: `make disk A=apps/disk/made.json` shows a made one.

| the hand | the key | |
|---|---|---|
| move over a block or a row | arrows, or `h j k l` | path, size, share and number of files |
| click a block or a row | `Enter` | go into the folder, or the folder that a file is in |
| click a name in the path at the top | `Esc`, `Backspace` | go out |
| click "find" | `/` | find by a part of the name; `Tab` or the arrows for the next, `Enter` goes there |
| click "path" | `c` | show the path as a shell takes it. Nothing is copied |
| click "scan again" | `r` | scan again and stay where you are |
| click "all" | `f` | all of it again, from any depth |
| click "end" | `q`, `ctrl-c` | end |

Sizes are the space on disk in units of 1024, and a file with several names counts once, as in ncdu. What is too small to see is summed up as "N smaller". To see inside such a part, start it on that folder. `scan.py` makes the tree of at most 20,000 parts; `DISK_USAGE` names another scanner.

The checks are in `disk.test`, with data made by hand in `made.json` and `odd.json`. The first line says how to run them. `check/disk_scan.py` compares the sums with those of `du`, `check/disk_pane.py` tries it in a terminal of its own, and `check/disk_hues.py` measures the colours.
