"""Runs make as it is and knows which step runs. No scene here, only facts: Make(args) starts it, look() says what is new.

make is given a shell of ours for the lines of its recipes (line.sh), which runs each as the real one would. The graph comes from make's own list of
its rules, asked for with -n and a shell that does nothing, so nothing is run for it, not even the lines with $(MAKE) that -n does run."""
import codecs, fcntl, os, pathlib, re, shutil, signal, struct, subprocess, tempfile, time

HERE = pathlib.Path(__file__).resolve().parent
NONE = "e2d-no-such-goal"
# What SHELL is for make: our line.sh, told the target in quotes, since a name can have blanks and quotes of its own.
LINE = r"""SHELL=%s/line ':$(subst ','\'',$@)'"""
KEPT = 200000   # letters of what a step has said
CODES = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b[@-_]|[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]")


def plain(text):
    """Without colours and other codes. Of a line that was written over again and again only the last stays."""
    return "\n".join(CODES.sub("", l.rstrip("\r").rpartition("\r")[2]) for l in text.split("\n"))


def goals(args):
    """What is asked for among the arguments of make, and the rest."""
    out, rest, takes = [], [], False
    for before, a in zip(["", *args], args):
        if re.fullmatch(r"-[jl]|--jobs|--load-average|--max-load", before) and re.fullmatch(r"[\d.]+", a):
            rest[-1] += a if before[1] != "-" else "=" + a   # their number may stand apart
        elif takes or a.startswith("-") or "=" in a:
            takes = not takes and a in ("-C", "-f", "-I", "-o", "-W", "--directory", "--file", "--makefile")
            rest.append(a)
        else:
            out.append(a)
    return out, rest


def asks(args, letters, *words):
    """Whether one of these flags is there, also among others such as -kt."""
    return any(a in words or re.fullmatch(rf"-[a-zA-Z]*[{letters}][a-zA-Z]*(j\d*)?", a) and a[1] not in "CfIoWjl" for a in args)


def rules(args, cwd, program="make"):
    """The steps that the goals can lead to: name -> {"needs": [...]}, in make's order. And the shell that the makefile wants."""
    want, rest = goals(args)
    rest = [a.replace("t", "") if asks([a], "t") else a for a in rest if not re.fullmatch(r"-j\d*|-[kstB]|--touch|--jobs(=\d+)?", a)]   # -t would touch the files even now

    def ask(*more, **env):
        try:
            return subprocess.run([program, *more], cwd=cwd, env=os.environ | env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, errors="surrogateescape", timeout=60).stdout
        except subprocess.TimeoutExpired:   # then the steps come up as they begin
            return ""
    db = ask("-pq", *rest, NONE)
    shell = re.findall(r"^SHELL :?= (.+)$", db, re.M)
    # Those of single targets stand only here, since below ours is in the place of all.
    shells = {t: s for t, s in re.findall(r"^([^\s#:=][^:=\n]*?):(?!=).*\n(?:#.*\n)*?# SHELL :?= ([^$\n]+)$", db, re.M)}
    # Only with the real goals does make look for what its patterns, such as %.o, lead to.
    with tempfile.TemporaryDirectory(prefix="e2d-make-") as t:
        os.symlink(HERE / "line.sh", t + "/line")
        whole = ask("-pn", *rest, *want, LINE % t, E2D_STEPS="", E2D_SHELL=shell[-1] if shell else "/bin/sh")
    db = whole if "\n# Files\n" in whole else db
    first = re.findall(r"^\.DEFAULT_GOAL :?= (.+)$", db, re.M)
    known, no_target = {}, False
    lines = db.partition("\n# Files\n")[2].split("\n")
    for i, line in enumerate(lines):
        if line.startswith("# Not a target"):
            no_target = True
            continue
        m = re.match(r"([^\s#:=][^:=]*?):(?!=) ?(.*)$", line)
        if m and not line.startswith("\t"):
            if not no_target and m[1] != NONE:
                needs = [n for n in m[2].replace(":", " ").split() if n != "|"]
                block = []
                for l in lines[i + 1:]:
                    if not l:
                        break
                    block.append(l)
                # What has neither a line to run nor a need is a file that is simply there.
                known[m[1]] = {"needs": needs, "runs": any(l.startswith("\t") for l in block), "shell": shells.get(m[1])}
            no_target = False
    steps, todo = {}, [g for g in (want or first[:1])]
    while todo:
        n = todo.pop(0)
        if n in steps or n.startswith(".") and n not in want or n not in known or not (known[n]["runs"] or known[n]["needs"]):
            continue
        steps[n] = known[n]
        todo += known[n]["needs"]
    for s in steps.values():
        s["needs"] = [n for n in dict.fromkeys(s["needs"]) if n in steps]
    # A shell for one target is also that of what it needs, unless make has come there by another way before.
    seen, todo = set(), [(g, None) for g in reversed(want or first[:1])]
    while todo:
        n, above = todo.pop()
        if n in steps and n not in seen:
            seen.add(n)
            steps[n]["shell"] = steps[n]["shell"] or above
            todo += [(k, steps[n]["shell"]) for k in reversed(steps[n]["needs"])]
    return steps, (shell[-1] if shell else "/bin/sh")


class Make:
    """One run. steps: name -> {needs, runs, state, began, ended, code, fresh}. States: idle, working, done, error, and skipped when it went on or ended
    without them. fresh says of a skipped one that it was up to date, and not that make never came to it."""

    def __init__(self, args, cwd=".", program="make", log=None):
        self.args, self.cwd = list(args), os.path.abspath(cwd)
        found, shell = rules(self.args, self.cwd, program)
        self.steps = {n: self.new(s["needs"], s["runs"]) for n, s in found.items()}
        self.folder = pathlib.Path(tempfile.mkdtemp(prefix="e2d-make-"))
        (self.folder / "events").touch()
        (self.folder / "shells").write_text("".join(f"{s['shell']}\t{n}\n" for n, s in found.items() if s["shell"]), errors="surrogateescape")
        self.read, self.ids, self.outs, self.text, self.log = 0, {}, {}, {}, open(log, "a", errors="replace") if log else None
        self.began, self.ended, self.code = time.time(), None, None
        # How many steps make runs at once, and the steps that wait for a make they have called, which take no place among these.
        jobs = [a for a in goals(self.args)[1] if re.fullmatch(r"-[a-zA-Z]*j\d*|--jobs(=\d+)?", a)]
        self.jobs, self.callers = int(re.search(r"\d*$", jobs[-1])[0] or 1e9) if jobs else 1, set()
        env = os.environ | {"E2D_STEPS": str(self.folder), "E2D_SHELL": shell}
        if env.pop("MAKELEVEL", None):   # started by a make itself, which has told us its own flags, and that ours would be one below it
            env.pop("MAKEFLAGS", None), env.pop("MFLAGS", None)
        env.pop("E2D_LINE", None), env.pop("E2D_LEVEL", None)
        # A folder with a blank in its name would be cut in two by make, so it finds us by a link without one.
        link = self.folder / "line"
        os.symlink(HERE / "line.sh", link)
        self.main = open(self.folder / "make.out", "wb")
        self.p = subprocess.Popen([program, *self.args, LINE % self.folder], cwd=self.cwd, env=env, stdin=subprocess.DEVNULL, stdout=self.main, stderr=subprocess.STDOUT, start_new_session=True)
        self.outs["make"] = [open(self.folder / "make.out", "r+b"), None, codecs.getincrementaldecoder("utf-8")("replace"), False]
        # e2d leaves us half a second at ctrl-c, too little for a step that does not hear. This one goes on, and hears of our end since its input ends with us.
        self.guard = subprocess.Popen(["/bin/sh", "-c", 'read x || { kill -TERM -- "-$0"; sleep 1.5; kill -KILL -- "-$0"; }; cat >/dev/null; rm -rf "$1"', str(self.p.pid), str(self.folder)],
                                      stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)

    def disarm(self):
        """make is over by itself: what it left running stays, as without us, and its number may soon be that of another."""
        try:
            self.guard.stdin.write(b"over\n")
            self.guard.stdin.flush()
        except OSError:
            pass

    @staticmethod
    def new(needs, runs=True):
        return {"needs": needs, "runs": runs, "state": "idle", "began": None, "ended": None, "code": None, "open": 0, "fresh": False}

    def pass_by(self, name):
        """make runs a step only when it is through with all that it needs, so what has not run by then was up to date, or only a name for others."""
        for n in self.behind(name):
            s = self.steps[n]
            if s["state"] == "idle":
                s["state"], s["fresh"] = ("skipped", True) if s["runs"] or not self.ran(n) else ("done", False)

    def step(self, level, folder, target):
        """A make that is called by make has steps of its own, told apart by their folder and depth."""
        if level <= 1 and target in self.steps:
            return target
        name = target if level <= 1 else f"{os.path.relpath(folder, self.cwd)}: {target}" if folder != self.cwd else f"{target} ({level})"
        self.steps.setdefault(name, self.new([]))
        return name

    def failed(self, name, s):
        """A line can fail without harm, and only what make says of it tells whether that counted."""
        target = name.rpartition(": ")[2].partition(" (")[0]
        return bool(s["code"]) and any(re.search(r"\*\*\* \[(?:[^\]\n]*: )?" + re.escape(target) + r"\]", t) for t in self.text.values())

    def look(self):
        """Takes in what has happened. True if anything has."""
        over = self.code is None and self.p.poll() is not None
        new = over
        with open(self.folder / "events", errors="surrogateescape") as f:
            f.seek(self.read)
            for line in iter(f.readline, ""):
                if not line.endswith("\n"):
                    break
                self.read = f.tell()
                new = True
                now, w = time.time(), line.rstrip("\n").split("\t")
                if w[0] == "start" and len(w) == 6:
                    name = self.step(int(w[2] or 1), w[3], w[4])
                    s = self.steps[name]
                    # A step of a make that a line of another step has called is what that one waits for.
                    above = self.ids.get(w[5])
                    if above and above != name:
                        self.callers.add(above)
                    if above and above != name and name not in self.steps[above]["needs"]:
                        self.steps[above]["needs"].append(name)
                    if not s["began"]:
                        self.pass_by(name)
                    s["state"], s["began"], s["open"] = "working", s["began"] or now, s["open"] + 1
                    self.ids[w[1]] = name
                    self.outs[w[1]] = [None, name, codecs.getincrementaldecoder("utf-8")("replace"), False]
                elif w[0] == "end" and w[1] in self.ids:
                    self.outs[w[1]][3] = True
                    s = self.steps[self.ids[w[1]]]
                    s["open"], s["ended"] = s["open"] - 1, now
                    # A line can be told to fail without harm ("-rm x"), so only the end of make says whether that counted.
                    s["code"] = int(w[2]) or s["code"] or 0
        late = ""
        for id, out in list(self.outs.items()):
            try:
                out[0] = out[0] or open(self.folder / f"{id}.out", "r+b")
            except OSError:
                continue
            at, size = out[0].tell(), os.fstat(out[0].fileno()).st_size
            if not self.log and size - at > 5 * KEPT:   # nobody will see it, and a step without an end writes faster than we read
                out[0].seek(size - 4 * KEPT)
            b = out[0].read(size - out[0].tell()) if size > at else b""
            if size >> 24 > at >> 24:   # what was read gives its place on the disk back: F_PUNCHHOLE
                fcntl.fcntl(out[0], 99, struct.pack("IIqq", 0, 0, 0, size >> 12 << 12))
            if out[3]:   # a long makefile has more lines than one may have files open
                out[0].close()
                del self.outs[id]
            if b:
                new = True
                t = out[2].decode(b)
                self.text[out[1]] = (self.text.get(out[1], "") + t)[-KEPT:]
                if id == "make" and "*** " in t:   # what it says of a failed line comes after the words of that line, which are read after this
                    cut = t.rfind("\n", 0, t.find("*** ")) + 1
                    t, late = t[:cut], t[cut:]
                if self.log:
                    self.log.write(t)
        if self.log and new:
            self.log.write(late)
            self.log.flush()
        # Between two lines of a recipe nothing runs for a moment, so a step is over only when that has lasted.
        # It is over sooner if others have taken its place.
        works = [(n, s) for n, s in self.steps.items() if s["state"] == "working"]
        rest = sorted((s["ended"], n) for n, s in works if s["open"] <= 0 and n not in self.callers)
        gone = {n for _, n in rest[:max(0, sum(n not in self.callers for n, _ in works) - self.jobs)]}
        for n, s in works:
            if s["open"] <= 0 and (n in gone or time.time() - s["ended"] > 0.3):
                s["state"] = "error" if self.failed(n, s) else "done"
                new = True
        if over:
            self.code, self.ended = self.p.returncode, time.time()
            self.disarm()
            for n, s in self.steps.items():
                s["state"] = "error" if self.failed(n, s) or s["open"] > 0 else "done" if s["began"] or s["state"] == "done" else "skipped"
            for n, s in self.steps.items():
                if self.code == 0 and not s["runs"] and self.ran(n):
                    s["state"] = "done"
                s["fresh"] = s["state"] == "skipped" and (s["fresh"] or self.code == 0) and not asks(self.args, "nt", "--dry-run", "--just-print", "--recon", "--touch")
            if self.log:
                self.log.close()
        return new

    def behind(self, name):
        """All that the step needs, and what that needs."""
        seen, todo = {name}, list(self.steps[name]["needs"])
        while todo:
            n = todo.pop()
            if n not in seen:
                seen.add(n)
                todo += self.steps[n]["needs"]
        return seen - {name}

    def ran(self, name):
        return any(self.steps[n]["began"] for n in self.behind(name))

    def end(self):
        """Ends make with all that it started, also what outlives make itself, and takes the notes away."""
        if self.p.poll() is None:
            for sig, wait in ((signal.SIGTERM, 1.5), (signal.SIGKILL, 5)):
                try:
                    os.killpg(self.p.pid, sig)
                    until = time.time() + wait
                    while time.time() < until:
                        self.p.poll()
                        os.killpg(self.p.pid, 0)
                        time.sleep(0.02)
                except (ProcessLookupError, PermissionError):   # macOS says the second of a group with only dead ones in it
                    break
            self.p.wait(5)
        self.look()
        self.disarm()
        self.guard.stdin.close()
        self.guard.wait(5)
        for out in self.outs.values():
            if out[0]:
                out[0].close()
        self.main.close()
        shutil.rmtree(self.folder, ignore_errors=True)
