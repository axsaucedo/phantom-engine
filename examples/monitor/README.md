# monitor

A run of `make` as it happens: each step is a card that lights up, with links from what it needs. Below stands the end of the output of the step that runs, or of the one you choose. Your makefile stays as it is.

## Start it

In the folder of the makefile, with the arguments that you give to make:

```sh
python3 /path/of/phantom-engine/examples/monitor/monitor.py -j4 test
```

A made build to look at, from the root of the repository. `make monitor A="-j3 -f examples/monitor/demo.mk FAIL=1"` is one that fails:

```sh
make monitor
```

It ends with the code of make. It starts `e2d` by itself: the one that `E2D` names, or the one in the path, or the one that `make build` made. `e2d run python3 monitor.py` works too, but then the code is 0 after ctrl-c.

`--log FILE` adds the plain output to a file. What several steps say at the same moment can stand in another order there than make has it.

## What a card says

| | |
|---|---|
| pale ring | has not begun |
| blue and pink, with its time | runs. `12 of 40` and a bar when its own words say so for certain: `cargo test`, `pytest`, `cmake`, or a count that goes up |
| green | done, with its time |
| red | failed, with its code |
| pale | up to date, or not reached because something before it failed |

Steps of a make that a step calls come up when they begin, also if its output goes through a pipe, as in `$(MAKE) x | tee log`. Then their words stand with the step that called it.

The lines of recipes run in a small shell script of ours, so a makefile that prints or compares `$(SHELL)` sees that. The lines themselves run in the shell that the makefile wants, also in one that it sets for a single target. Only one set for a pattern such as `%.o`, or in a makefile that a step calls, is not heeded.

## Keys

| Key | Hand | |
|---|---|---|
| arrows, or `h j k l` | click on a card | choose a step |
| Tab | | the next that runs, or that failed |
| Backspace | click on "follow" | follow what runs again |
| Enter | click on the output | all of the pane for the output, and back |
| PageUp PageDown | wheel over the output | read back |
| m | | what make itself said |
| f | | all of the graph, however long. Backspace makes it readable again |
| r | | run it again, when it is over |
| q, ctrl-c | | end, with all that make has started |
| | wheel | make the graph larger or smaller, round the pointer. Backspace gives it its own size again |
| | drag, or shift and wheel | move the graph |

The words at the bottom can be clicked too.

## Checks

`check/monitor.py` tries it from outside with `monitor.test` and `made.mk`, `check/monitor_steps.py` compares runs with plain make.
