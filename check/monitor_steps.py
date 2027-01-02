#!/usr/bin/env python3
"""Checks examples/monitor/steps.py: what a makefile does under it must be what plain make does, which is run beside it. The states are our own rule."""
import os, pathlib, shutil, subprocess, sys, tempfile, time
ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "examples/monitor")); sys.dont_write_bytecode = True
import steps
for k in ("MAKEFLAGS", "MFLAGS", "MAKELEVEL"): os.environ.pop(k, None)   # of make test
os.environ.pop("MAKEFLAGS", None)   # whoever runs us may have set his own, and what runs side by side would differ
bad = 0
def ok(what, is_ok, more=""):
    global bad; bad += not is_ok
    print(("ok    " if is_ok else "FAIL  ") + what + ("" if is_ok else f"  {str(more)[:500]}"), flush=True)
(ROOT / "tmp").mkdir(exist_ok=True)
T = pathlib.Path(tempfile.mkdtemp(prefix="with blank ", dir=ROOT / "tmp"))
CASES = {
  "chain": (["all"], "all: a b\n\t@echo all $(X)\na: c\n\t@echo a; echo to err >&2\n\t@echo a again\nb:\n\techo 'b  with  \"quotes\" $$HOME' | tr a-z A-Z > b.txt; cat b.txt\nc:\n\t@echo c\nX = 7\n.PHONY: all a b c\n"),
  "fails": (["all"], "all: a b\na:\n\t@echo a\n\t@exit 3\nb:\n\t@echo b\n"),
  "keeps on": (["-k", "all"], "all: a b\na:\n\t@exit 3\nb:\n\t@echo b\n"),
  "forgiven": (["all"], "all:\n\t-@rm no-such-file 2>/dev/null\n\t@echo on\n"),
  "bash": (["all"], "SHELL := /bin/bash\nall:\n\t@shopt -q posix && echo posix || echo real bash\n"),
  "a shell for one target": (["all"], "all: c b a d\n\t@echo $@ $$0\na: SHELL := /bin/bash\na: c e\n\t@echo $@ $$0 $(shell echo asked $$0)\nd: SHELL = /bin/bash\nb c d e:\n\t@echo $@ $$0\n"),
  "a called make behind a pipe": (["all"], "V = $(shell echo asked)\nall:\n\t@$(MAKE) -s one two 2>&1 | tr a-z A-Z\none:\n\t@echo one $(V)\ntwo: one\n\t@echo two; echo wrong >&2; $(MAKE) -s three | cat\nthree:\n\t@echo three $(V)\n"),
  "a failure behind a pipe": (["all"], "all:\n\t@$(MAKE) -s x 2>&1 | cat\nx:\n\t@exit 3\n"),
  "asks the shell": (["all"], "V := $(shell echo from the shell)\nall:\n\t@echo $(V) $(shell echo late)\n"),
  "calls itself": (["all"], "all: one\n\t@$(MAKE) -s two\none:\n\t@echo one\ntwo:\n\t@echo two level $$MAKELEVEL\n"),
  "calls a make that runs two at once": (["-j3", "all"], "all:\n\t@$(MAKE) -s one two\none two:\n\t@touch $@.here; for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15; do [ -e one.here ] && [ -e two.here ] && exec echo $@ met the other; sleep 0.1; done; echo $@ was alone\n"),
  "in a folder": (["all"], "all:\n\t@mkdir -p sub; printf 'x:\\n\\t@echo in x\\n' > sub/Makefile; $(MAKE) -s -C sub x\n"),
  "files": (["out.txt"], "out.txt: in.txt\n\tcp in.txt out.txt\nin.txt:\n\techo in > in.txt\n"),
  "patterns": (["all"], "all: a.o b.o\n\t@cat a.o b.o\n%.o: %.c\n\t@cp $< $@\na.c b.c:\n\t@echo $@ > $@\n"),
  "variables": (["NAME=a b", "all"], "all:\n\t@echo '$(NAME)' $(words $(NAME)) $(MAKECMDGOALS)\n"),
  "exports": (["all"], "export WHO = me\nall:\n\t@echo $$WHO\n"),
  "loops and many lines": (["all"], "define body\necho 1\necho 2\nendef\nall:\n\t@for i in 1 2 3; do \\\n\t  echo $$i; \\\n\tdone\n\t@$(body)\n"),
  "what a called make says goes to a file": (["all"], "all:\n\t@$(MAKE) -s x > out.txt 2> err.txt\nx:\n\t@echo said; echo wrong >&2\n"),
  "names with blanks and quotes": (["all"], "all: a\\ b it's c\"d\n\t@echo all\na\\ b:\n\t@echo ab\nit's c\"d:\n\t@echo '$(subst ','\\'',$@)'\n"),
  "only touched": (["-t", "all"], "all: a\n\techo all\na:\n\techo a\n"),
  "only told": (["-n", "all"], "all: a\n\techo all\na:\n\techo a\n"),
  "the shell runs a file": (["all"], "V := $(shell echo echo hi > s.sh; $(SHELL) s.sh)\nall:\n\t@echo $(V)\n"),
  "nothing to do": (["all"], "all:\n"),
  "no such goal": (["nowhere"], "all:\n\t@echo x\n"),
  "broken": (["all"], "all:\n    no tab\n"),
}
def till(f, secs=60):
    """Waits for what it wants to see: on a busy Mac a program takes seconds to start."""
    end = time.time() + secs
    while not (r := f()) and time.time() < end: time.sleep(0.05)
    return r
def under(args, cwd, limit=120):
    m = steps.Make(args, cwd); end = time.time() + limit
    while m.code is None and time.time() < end: m.look(); time.sleep(0.02)
    time.sleep(0.05); m.look(); m.end(); return m
try:
    for name, (args, text) in CASES.items():
        got = []
        for how in ("make", "ours"):
            d = T / f"{name} {how}"; d.mkdir(); (d / "Makefile").write_text(text)
            left = lambda: sorted((str(f.relative_to(d)), f.read_text()) for f in d.rglob("*") if f.is_file())
            clean = lambda out: sorted(out.replace(str(d), "D").splitlines())
            if how == "make":
                r = subprocess.run(["make", *args], cwd=d, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True); got.append((r.returncode, clean(r.stdout), left()))
            else:
                last = under(args, d); got.append((last.code, clean("".join(last.text.values())), left()))
        ok(f"{name}: same code, same words, same files", got[0] == got[1], got)
        if name == "chain":
            ok("the graph and its end", {n: (s["needs"], s["state"]) for n, s in last.steps.items()} == {"all": (["a", "b"], "done"), "a": (["c"], "done"), "b": ([], "done"), "c": ([], "done")}, last.steps)
            ok("each step has its own words", last.text["a"] == "a\nto err\na again\n", last.text)
        if name == "fails": ok("the failed step is told, and what never ran", {n: s["state"] for n, s in last.steps.items()} == {"all": "skipped", "a": "error", "b": "skipped"}, last.steps)
        if name == "only told": ok("what was only told is not up to date", not any(s["fresh"] for s in last.steps.values()), last.steps)
        if name == "forgiven": ok("a line that may fail does not", last.steps["all"]["state"] == "done", last.steps)
        if name == "a called make behind a pipe": ok("  and its steps are seen", {n: s["state"] for n, s in last.steps.items()} == {"all": "done", "one (2)": "done", "two (2)": "done", "three (3)": "done"}, last.steps)
        if name == "a failure behind a pipe": ok("  and the step that failed is told", {n: s["state"] for n, s in last.steps.items()} == {"all": "done", "x (2)": "error"}, last.steps)
        if name == "in a folder": ok("a make in a folder has its own steps", any("sub" in n and "x" in n for n in last.steps), list(last.steps))
    d = T / "side by side"; d.mkdir(); (d / "Makefile").write_text("all: " + " ".join(f"t{i}" for i in range(12)) + "\n" + "".join(f"t{i}:\n\t@sleep 0.2; echo {i}; sleep 0.2\n" for i in range(12)))
    m = steps.Make(["-j6"], d); most = 0; t = time.time()
    while m.code is None and time.time() - t < 30: m.look(); most = max(most, sum(s["open"] > 0 for s in m.steps.values())); time.sleep(0.02)
    ok("with -j6 six run at once and are seen to", most == 6 and m.code == 0, (most, m.code)); m.end()
    d = T / "fast"; d.mkdir(); (d / "Makefile").write_text("all: " + " ".join(f"t{i}" for i in range(80)) + "\n" + "".join(f"t{i}:\n\t@echo {i}\n" for i in range(80)))
    m = steps.Make(["-j3"], d); most = 0; t = time.time()
    while m.code is None and time.time() - t < 30: m.look(); most = max(most, sum(s["state"] == "working" for s in m.steps.values())); time.sleep(0.02)
    ok("with -j3 never more than three are said to run", 0 < most <= 3 and m.code == 0, (most, m.code)); m.end()
    d = T / "built"; d.mkdir(); (d / "Makefile").write_text("all: prog\nprog: a.o b.o\n\tcat a.o b.o > prog\n%.o: %.c\n\tcp $< $@\n.PHONY: all\n"); (d / "a.c").write_text("a"); (d / "b.c").write_text("b")
    seen = lambda m: {n: s["state"] + (" fresh" if s["fresh"] else "") for n, s in m.steps.items()}
    ok("what is built runs, and a name for others is done with them", seen(under([], d)) == {"all": "done", "prog": "done", "a.o": "done", "b.o": "done"})
    m = under([], d); ok("built again all is up to date", seen(m) == dict.fromkeys(["all", "prog", "a.o", "b.o"], "skipped fresh"), seen(m))
    os.utime(d / "a.c", (time.time() + 5,) * 2); (d / "prog").unlink(); (d / "Makefile").write_text((d / "Makefile").read_text().replace("\tcat", "\tsleep 1; cat"))
    m = steps.Make([], d); time.sleep(0.8); m.look(); ok("what make passed by is known while it runs", (m.steps["b.o"]["state"], m.steps["b.o"]["fresh"], m.steps["prog"]["state"]) == ("skipped", True, "working"), seen(m)); m.end()
    d = T / "called"; d.mkdir(); (d / "Makefile").write_text("all:\n\t@$(MAKE) -s one\none:\n\t@echo one\n"); m = under([], d)
    ok("a step waits for those of the make that it calls", m.steps["all"]["needs"] == ["one (2)"], m.steps)
    os.environ["MAKELEVEL"], os.environ["MAKEFLAGS"] = "1", "s"; m = under([], d); del os.environ["MAKELEVEL"], os.environ["MAKEFLAGS"]
    ok("started by a make it is the same", list(m.steps) == ["all", "one (2)"], list(m.steps))
    ok("the number of -j may stand apart", (steps.goals(["-j", "4", "all"]), steps.goals(["--jobs", "4"])) == ((["all"], ["-j4"]), ([], ["--jobs=4"])))
    d = T / "many"; d.mkdir(); (d / "Makefile").write_text("all:\n" + "\t@echo é\n" * 100); import resource; was = resource.getrlimit(resource.RLIMIT_NOFILE); resource.setrlimit(resource.RLIMIT_NOFILE, (64, was[1])); m = under([], d); resource.setrlimit(resource.RLIMIT_NOFILE, was)
    ok("100 lines need no 100 open files", m.text.get("all") == "é\n" * 100, len(m.text.get("all", "")))
    gone = lambda what: not subprocess.run(["/usr/bin/pgrep", "-f", what], capture_output=True, text=True).stdout
    d = T / "goes on"; d.mkdir(); (d / "Makefile").write_text("all: a b c\na:\n\t@exit 3\nb:\n\t-@exit 4\nc:\n\t@sleep 60\n"); m = steps.Make(["-k"], d); t = time.time(); told = {"all": "idle", "a": "error", "b": "done", "c": "working"}
    while {n: s["state"] for n, s in m.steps.items()} != told and time.time() - t < 30: m.look(); time.sleep(0.05)   # a busy Mac needs longer, and c still runs then
    ok("with -k a failed step is told while others run, and a forgiven one is not", {n: s["state"] for n, s in m.steps.items()} == told, m.steps); m.end()
    d = T / "stubborn"; d.mkdir(); (d / "Makefile").write_text("all:\n\t@trap '' TERM; sleep 98764 & while :; do sleep 98763; done\n"); m = steps.Make([], d); ran = till(lambda: not gone("^sleep 98764") and not gone("^sleep 98763")); m.end()
    ok("what does not hear is ended all the same", ran and till(lambda: gone("^sleep 9876[34]"), 10), ran)
    d = T / "killed"; d.mkdir(); (d / "Makefile").write_text("all:\n\t@sleep 98762\n")
    p = subprocess.Popen([sys.executable, "-c", "import sys, time; sys.path.insert(0, sys.argv[1]); import steps; m = steps.Make([], sys.argv[2]); print(m.folder, flush=True); time.sleep(60)", str(ROOT / "examples/monitor"), str(d)], stdout=subprocess.PIPE, text=True)
    folder = p.stdout.readline().strip(); ran = till(lambda: not gone("^sleep 98762")); p.kill(); p.wait(); till(lambda: gone("^sleep 98762") and not os.path.exists(folder), 20)
    ok("when we are killed with -9 make ends too", ran and gone("^sleep 98762") and not os.path.exists(folder), (ran, folder))
    d = T / "ended"; d.mkdir(); (d / "Makefile").write_text("all:\n\t@sleep 98765 & sleep 98765\n"); m = steps.Make([], d); ran = till(lambda: not gone("^sleep 98765")); m.look(); m.end()
    ok("ended by us it leaves nothing", ran and till(lambda: gone("^sleep 98765"), 10) and not m.folder.exists(), ran)
    ok("codes and lines written over are cleaned", steps.plain("\x1b[31mred\x1b[0m\n10%\r50%\r100%\nx\x07") == "red\n100%\nx")
    d = T / "endless"; d.mkdir(); (d / "Makefile").write_text("all:\n\t@yes 'some words'\n"); m = steps.Make([], d); till(lambda: any(f.stat().st_size for f in m.folder.glob("[0-9]*.out"))); t = time.time(); most = 0
    while time.time() - t < 2: m.look(); most = max(most, sum(f.stat().st_blocks * 512 for f in m.folder.glob("*.out"))); time.sleep(0.05)
    said, ours = m.text.get("all", ""), resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    ok("a step without an end fills neither the disk nor the memory", most < 400e6 and "some words" in said and len(said) <= 200000 and ours < 200e6, (most, ours, len(said), said[:40], sorted(set(said))[:12], m.code, sorted(f.name for f in m.folder.iterdir()))); m.end()
    import words; t = time.time(); lines = words.fold("x" * 200000 + "\nab cd", 22, 500); ok("a line without a blank is folded soon, and nothing is lost", time.time() - t < 1 and "".join(lines) == "x" * 200000 + "ab cd" and lines[-1] == "ab cd", time.time() - t)
    s, _ = steps.rules([], ROOT); ok("the makefile of this repository is read and nothing is run", "help" in s, s)
finally:
    shutil.rmtree(T, ignore_errors=True)
print(f"{bad} failed"); sys.exit(bad > 0)
