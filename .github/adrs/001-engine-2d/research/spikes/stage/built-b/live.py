"""What all three applications share: the data files and the loop."""
import json, os, queue, sys, threading
from pathlib import Path

HERE = Path(__file__).parent


def load(name):
    return json.loads((HERE / name).read_text())


def save(name, data):
    # Replaced in one go, so that nobody reads half a file.
    tmp = HERE / (name + ".tmp")
    tmp.write_text(json.dumps(data, indent=1))
    os.replace(tmp, HERE / name)


def run(scene, event):
    """Prints scene() after each event, and when a data file has changed it."""
    lines = queue.Queue()

    def read():
        for line in sys.stdin:
            lines.put(line)
        lines.put(None)

    threading.Thread(target=read, daemon=True).start()
    last = None
    while True:
        try:
            now = json.dumps(scene())
        except (ValueError, OSError):
            now = last  # another program is in the middle of writing
        if now and now != last:
            print(now, flush=True)
            last = now
        try:
            line = lines.get(timeout=0.5)
        except queue.Empty:
            continue
        if line is None:
            return
        event(json.loads(line))
        last = None  # an event is always answered with a scene
