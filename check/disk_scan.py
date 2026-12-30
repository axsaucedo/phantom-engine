#!/usr/bin/env python3
"""Checks examples/disk/scan.py. The expected sums come from macOS's own du on the same folder, and from trees whose sizes we made ourselves."""
import json, os, pathlib, shutil, subprocess, sys, tempfile
ROOT = pathlib.Path(__file__).resolve().parent.parent
SCAN = [sys.executable, str(ROOT / "examples/disk/scan.py")]
if not shutil.which(os.environ.get("PHOOTPRINT", "phootprint")): sys.exit("FAIL  phootprint is missing on this machine, so nothing was tried")
bad = 0
def ok(what, is_ok, more=""):
    global bad; bad += not is_ok
    print(("ok    " if is_ok else "FAIL  ") + what + ("" if is_ok else f"  {str(more)[:300]}"), flush=True)
def scan(folder, **env):
    r = subprocess.run(SCAN + [str(folder)], capture_output=True, text=True, env=os.environ | env, timeout=300)
    return json.loads(r.stdout) if r.returncode == 0 else r
def adds_up(n):
    """Every folder is its own size, what is shown in it and what is summed up."""
    return "c" not in n or (n["s"] == n["o"] + sum(k["s"] for k in n["c"]) + n["r"][0] and n["f"] == sum(k["f"] for k in n["c"]) + n["r"][1] and all(map(adds_up, n["c"])))
def count(n): return 1 + sum(map(count, n.get("c", [])))

(ROOT / "tmp").mkdir(exist_ok=True)
T = pathlib.Path(tempfile.mkdtemp(dir=ROOT / "tmp"))
try:
    names = ["plain.txt", "a b.py", "عربي.md", "🚀.png", 'quote".js', "back\\slash", "new\nline", "x" * 200 + ".zip", ".hidden"]
    d = T / "names"; d.mkdir()
    for i, n in enumerate(names): (d / n).write_bytes(b"x" * (5000 * (i + 1)))
    os.link(d / "plain.txt", d / "second name.txt")
    deep = d
    for i in range(60): deep = deep / f"deep{i}"
    deep.mkdir(parents=True); (deep / "end").write_bytes(b"y" * 100000)
    many = d / "many"; many.mkdir()
    for i in range(3000): (many / f"f{i}").write_bytes(b"z" * (i % 7 + 1))
    du = lambda f: int(subprocess.run(["/usr/bin/du", "-sk", f], capture_output=True, text=True).stdout.split()[0]) * 1024
    t = scan(d)
    ok("the whole is that of du", t["total"] == du(d), (t["total"], du(d)))
    ok("every folder adds up to the byte", adds_up(t["tree"]))
    ok("every name comes through", set(names) <= {k["n"] for k in t["tree"]["c"]}, [k["n"] for k in t["tree"]["c"]])
    m = next(k for k in t["tree"]["c"] if k["n"] == "many")
    ok("a folder of 3000 keeps the sum of the small ones", m["f"] == 3000 and m["s"] == du(many), (m["f"], m["s"], du(many)))
    ok("a limit holds and the sums stay", count(scan(d, NODES="50")["tree"]) <= 50 and adds_up(scan(d, NODES="50")["tree"]))
    e = T / "empty"; e.mkdir()
    ok("an empty folder", scan(e)["files"] == 0)
    ok("no folder is said", "no folder" in scan(T / "nothing").stderr)
    shut = T / "shut"; shut.mkdir(); (shut / "in").mkdir(); (shut / "in/f").write_text("x"); os.chmod(shut / "in", 0)
    s = scan(shut); os.chmod(shut / "in", 0o755)
    ok("a folder that may not be read is marked", s["tree"].get("e") == 1, s)
    # The kind of a folder counts what is summed up in it, and that is all of it here.
    kinds = T / "kinds"; (kinds / "in").mkdir(parents=True); (kinds / "big.zip").write_bytes(b"x" * 5_000_000)
    for i in range(500): (kinds / "in" / f"f{i}.js").write_bytes(b"z" * 2500)
    n = next(k for k in scan(kinds, NODES="3")["tree"]["c"] if k["n"] == "in")
    ok("the kind of a folder counts what is too small to be shown", (n["k"], n["b"], n["s"]) == ("code", du(kinds / "in"), du(kinds / "in")) and not n["c"], n)
    (T / "link").symlink_to(d)
    ok("a link that is named itself is the folder it leads to", (lambda s: isinstance(s, dict) and s["total"])(scan(T / "link")) == du(d), scan(T / "link"))
    nest = '[1,2,{"progname":"x"},\n' + "".join('[{"name":"d","dsize":0},\n' for _ in range(3000)) + '{"name":"f.js","dsize":7}' + "]" * 3001 + "\n"
    r = subprocess.run(SCAN + ["-"], input=nest, capture_output=True, text=True)
    ok("3000 folders in each other", r.returncode == 0 and json.loads(r.stdout)["total"] == 7, r.stderr[-200:])
    r = subprocess.run(SCAN + ["-"], input='[{"name":"/a"},{"name":"b"}]', capture_output=True, text=True)
    ok("what is written otherwise is said to be no export", "no export of ncdu" in r.stderr, r.stderr)
    r = subprocess.run(SCAN + ["-"], input='[1,2,{"progname":"x"},\n[{"name":"/r","dsize":0},\n{"name":"progname","dsize":7},\n[{"name":"progname","dsize":0},\n{"name":"z.js","dsize":5}]]]\n', capture_output=True, text=True)
    ok("a file and a folder of the name progname count", r.returncode == 0 and (json.loads(r.stdout)["total"], json.loads(r.stdout)["files"]) == (12, 2), r.stdout + r.stderr)
    r = subprocess.run(SCAN + ["-"], input=b'[1,2,{"progname":"x"},\n[{"name":"/r","dsize":0},\n{"name":"caf\xe9.txt","dsize":7}]]\n', capture_output=True)
    ok("a name that is not UTF-8 comes through as its byte", r.returncode == 0 and os.fsencode(json.loads(r.stdout)["tree"]["c"][0]["n"]) == b"caf\xe9.txt", r.stderr)
    ok("an export that breaks off is said", "whole" in subprocess.run(SCAN + ["-"], input='[1,2,{"progname":"x"},\n[{"name":"/a","dsize":0},\n{"name":"b","dsize":1},\n', capture_output=True, text=True).stderr)
    real = scan(ROOT)
    ok("this repository is that of du", abs(real["total"] - du(ROOT)) <= 4096 * 64, (real["total"], du(ROOT)))  # it may change meanwhile
    ok("and adds up", adds_up(real["tree"]) and real["nodes"] <= 20000, real["nodes"])
finally:
    shutil.rmtree(T, ignore_errors=True)
print(f"{bad} failed"); sys.exit(bad > 0)
