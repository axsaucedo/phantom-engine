"""make clean, in a copy of the Makefile below a folder with a blank in its name: it takes what the build made and nothing beside it."""
import shutil
from lib import *

d = folder(); at = d / "Code old" / "e2d"; beside = d / "Code" / "note.md"; fetched = at / "tmp/downloads/part"
made = [at / "tmp" / n / "file" for n in ("target", "check", "film")]
for f in [beside, fetched, *made]:
    f.parent.mkdir(parents=True, exist_ok=True); f.write_text("made up")
shutil.copy(ROOT / "Makefile", at)
subprocess.run(["make", "-s", "clean"], cwd=at, check=True)
ok("the folder whose name is the first word of ours stays", beside.exists())
ok("what setup fetched stays", fetched.exists())
ok("what build, test and film made is gone", not any(f.exists() for f in made))
shutil.rmtree(d)
end()
