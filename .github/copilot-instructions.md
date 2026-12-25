# Working in engine-2d

The owner is at the keyboard for this project. It follows the `workflow-automations:repo-new-adr-rpi` skill: **every `proposed-*.md` waits for his approval before its work starts,** and no worker approves in his place.

- **Keep it simple.** The simplest thing that works: no frameworks, no abstractions for a future nobody asked for. Fewer files and fewer lines win.
- **Read first.** `RUN.md` is the brief. The design record is in `.github/adrs/001-engine-2d/`: research, ADRs, plan, learnings. `DECISIONS.md` lists choices made without him and how to undo them. `STATUS.md` says where the work stands, in three parts: what landed, what to try with the exact command, what waits on him.
- **Run id.** `2026-12-25-engine-2d`. Every commit body ends with the line `Run: 2026-12-25-engine-2d`. Every worker brief states it.
- **Commit eagerly, in very small steps.** One logical change per commit, as soon as it works. Conventional subject (`feat:`, `fix:`, `test:`, `refactor:`, `docs:`, `chore:`, `build:`) and a body that says why and how it was verified. Aim for under about 150 lines of product code in a commit. Never one commit for a phase.
- **Branches.** Workers build in git worktrees under `.github/worktrees/<slug>` (gitignored), one branch each. The orchestrator merges into main with `git merge --no-ff` after checking the merged result, removes the worktree in the same step, and pushes main.
- **Research is hands-on.** Run what exists before reading about it, and run spikes that each test one question with the smallest code that can. Keep the real output. A spike that shows an idea does not work is a result.
- **Checks come before features,** once building starts. A check drives the real program from outside. Say where each expected answer comes from: a real program run live, recorded data, a specification, or only our own rule.
- **What only he can judge.** Whether it looks right and whether dragging feels right cannot be checked by a machine. Give him the exact command to see it, and do not claim it.
- **Never weaken, skip or delete a check to make it pass.** Only the writer of a holdout check may change it.
- **A fresh worker tries to break it** after each phase, not only at the end.
- **phactory.** You run in a pane of ph, his terminal multiplexer for agents. Run `ph skill` once. Never touch his running ph or `~/.ph`; a ph daemon of your own for a spike is fine, and nothing you start may take his focus or move his view. Whenever ph gets in your way, lacks something or surprises you, add a dated line to `PH-FEEDBACK.md`.
- **Machine safety.** Temp files go in `./tmp` (gitignored). Never touch his tmux, terminal, shell rc, editor config, agent settings, other repositories, or any real account or live service. Other repositories are read-only. No sudo. No system installs. Stop every process you start, by its process id and never by a pattern.
- **Downloads need his word.** List every tool or package you want, with exact source and version, in a proposal, and download nothing before he approves the list. Everything goes under `./tmp`.
- **Go easy on the machine.** At most two workers at once, two parallel jobs, one core for a program in a check. Give every wait a limit. Time one unit of a long job before starting it.
- **Never show secrets.** Never print or list environment variables, tokens, keychains or credential files. No `env`, `printenv`, `set` or `export -p`. If you must know about one, test only whether it is set.
- **Check a name before you start it.** Never start a program by a bare name before `type NAME` shows that it is not his alias or function for a real account or profile.
- **Never change directory** in a script or a shared command. Use full paths, `git -C`, `make -C`, `cargo --manifest-path`.
- **Absolute paths for him.** Every command and file he is given has an absolute path and works alone in a fresh shell in any folder.
- **The look.** Everything drawn follows phactory's purple neon, smooth and finished, never a default terminal program. Read `docs/look.md` and never write there. The two neon colours `#b82cff` and `#370d4d` are for what ph's shader should light in a ph pane; elsewhere purple `#a870ff`, blue `#00b0ff` and hot pink `#ff5e87` on very dark purple. Amber, green and red mean blocked, done and error and nothing else. Things move in 200 ms, fast then settling.
- **Writing.** Short plain sentences, present tense, no em-dashes, straight quotes, no hard-wrapped Markdown. Code comments say why, not what.

## Commands

Run everything through `make`; `make` alone lists the targets.

## Agent instruction files

`.github/copilot-instructions.md` is the one real file. `CLAUDE.md` and `AGENTS.md` at the root are symlinks to it. Only ever edit the real file.
