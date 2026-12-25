"""Runs make as it is and knows which step runs. No scene here, only facts: Make(args) starts it, look() says what is new.

make is given a shell of ours for the lines of its recipes (line.sh), which runs each as the real one would. The graph comes from make's own list of
its rules, asked for with a goal that does not exist, so nothing is run for it."""
import os, pathlib, re, shutil, signal, subprocess, tempfile, time

HERE = pathlib.Path(__file__).resolve().parent
NONE = "e2d-no-such-goal"
CODES = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b[@-_]|[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]")


def plain(text):
    """Without colours and other codes. Of a line that was written over again and again only the last stays."""
    return "\n".join(CODES.sub("", l.rstrip("\r").rpartition("\r")[2]) for l in text.split("\n"))


def goals(args):
    """What is asked for among the arguments of make, and the rest."""
    out, rest, takes = [], [], False
    for a in args:
        if takes or a.startswith("-") or "=" in a:
            takes = not takes and a in ("-C", "-f", "-I", "-o", "-W", "--directory", "--file", "--makefile")
            rest.append(a)
        else:
            out.append(a)
    return out, rest


def rules(args, cwd, program="make"):
    """The steps that the goals can lead to: name -> {"needs": [...]}, in make's order. And the shell that the makefile wants."""
    want, rest = goals(args)
    rest = [a for a in rest if not re.fullmatch(r"-j\d*|-k|-s|-B|--jobs(=\d+)?", a)]
    db = subprocess.run([program, "-pq", *rest, NONE], cwd=cwd, capture_output=True, text=True, errors="replace", timeout=60).stdout
    shell = re.findall(r"^SHELL :?= (.+)$", db, re.M)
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
                known[m[1]] = {"needs": needs, "runs": any(l.startswith("\t") for l in block)}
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
    return steps, (shell[-1] if shell else "/bin/sh")


class Make:
    """One run. steps: name -> {needs, state, began, ended, code}. States: idle, working, done, error, and skipped when it ended without them."""

    def __init__(self, args, cwd=".", program="make", log=None):
        self.args, self.cwd = list(args), os.path.abspath(cwd)
        found, shell = rules(self.args, self.cwd, program)
        self.steps = {n: self.new(s["needs"]) for n, s in found.items()}
        self.folder = pathlib.Path(tempfile.mkdtemp(prefix="e2d-make-"))
        (self.folder / "events").touch()
        self.read, self.ids, self.outs, self.text, self.log = 0, {}, {}, {}, open(log, "a", errors="replace") if log else None
        self.began, self.ended, self.code = time.time(), None, None
        env = os.environ | {"E2D_STEPS": str(self.folder), "E2D_SHELL": shell}
        # A folder with a blank in its name would be cut in two by make, so it finds us by a link without one.
        link = self.folder / "line"
        os.symlink(HERE / "line.sh", link)
        self.main = open(self.folder / "make.out", "wb")
        self.p = subprocess.Popen([program, *self.args, f"SHELL={link} $@"], cwd=self.cwd, env=env, stdin=subprocess.DEVNULL, stdout=self.main, stderr=subprocess.STDOUT, start_new_session=True)
        self.outs["make"] = [open(self.folder / "make.out", "rb"), None]

    @staticmethod
    def new(needs):
        return {"needs": needs, "state": "idle", "began": None, "ended": None, "code": None, "open": 0}

    def step(self, level, folder, target):
        """A make that is called by make has steps of its own, told apart by their folder and depth."""
        if level <= 1 and target in self.steps:
            return target
        name = target if level <= 1 else f"{os.path.relpath(folder, self.cwd)}: {target}" if folder != self.cwd else f"{target} ({level})"
        self.steps.setdefault(name, self.new([]))
        return name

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
                if w[0] == "start" and len(w) == 5:
                    name = self.step(int(w[2] or 1), w[3], w[4])
                    s = self.steps[name]
                    s["state"], s["began"], s["open"] = "working", s["began"] or now, s["open"] + 1
                    self.ids[w[1]] = name
                    self.outs[w[1]] = [None, name]
                elif w[0] == "end" and w[1] in self.ids:
                    s = self.steps[self.ids[w[1]]]
                    s["open"], s["ended"] = s["open"] - 1, now
                    # A line can be told to fail without harm ("-rm x"), so only the end of make says whether that counted.
                    s["code"] = int(w[2]) or s["code"] or 0
        for id, out in self.outs.items():
            try:
                out[0] = out[0] or open(self.folder / f"{id}.out", "rb")
            except OSError:
                continue
            b = out[0].read()
            if b:
                new = True
                t = b.decode("utf-8", "replace")
                self.text[out[1]] = (self.text.get(out[1], "") + t)[-200000:]
                if self.log:
                    self.log.write(t)
                    self.log.flush()
        # Between two lines of a recipe nothing runs for a moment, so a step is over only when that has lasted.
        for s in self.steps.values():
            if s["state"] == "working" and s["open"] <= 0 and time.time() - s["ended"] > 0.3:
                s["state"] = "done"
                new = True
        if over:
            self.code, self.ended = self.p.returncode, time.time()
            said = "".join(self.text.values())
            for n, s in self.steps.items():
                target = n.rpartition(": ")[2].partition(" (")[0]
                failed = s["code"] and re.search(r"\*\*\* \[(?:[^\]\n]*: )?" + re.escape(target) + r"\]", said)
                s["state"] = "error" if failed or s["open"] > 0 else "done" if s["began"] or (s["needs"] and self.code == 0) else "skipped"
            if self.log:
                self.log.close()
        return new

    def end(self):
        """Ends make with all that it started, and takes the notes away."""
        if self.p.poll() is None:
            for sig, wait in ((signal.SIGTERM, 1.5), (signal.SIGKILL, 5)):
                try:
                    os.killpg(self.p.pid, sig)
                    self.p.wait(wait)
                    break
                except subprocess.TimeoutExpired:
                    pass
                except ProcessLookupError:
                    break
        self.look()
        for f, _ in self.outs.values():
            if f:
                f.close()
        self.main.close()
        shutil.rmtree(self.folder, ignore_errors=True)
