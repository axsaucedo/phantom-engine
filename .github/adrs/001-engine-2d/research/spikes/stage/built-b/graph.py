"""The build graph of steps.json."""
from live import load, run, save


def step(s, w):
    return {"id": s["name"], "card": True, "state": s["state"], "click": s["state"] == "error", "pad": 16, "gap": 12,
            "children": [
                {"flow": "right", "gap": 10, "align": "center", "children": [
                    {"kind": "sign", "state": s["state"], "size": 24},
                    {"kind": "text", "text": s["name"], "bold": True, "size": 24, "w": w - 66}]},
                {"kind": "bar", "value": s["part"], "w": w - 32},
                {"flow": "right", "gap": 8, "children": [
                    {"kind": "text", "text": s["state"], "color": "dim", "size": 18, "w": w - 90},
                    {"kind": "text", "text": f"{s['part']:.0%}", "color": "dim", "size": 18, "w": 50}]}]}


def link(a, b):
    live = b["state"] == "working"
    return {"kind": "link", "from": a["name"], "to": b["name"], "live": live, "quiet": not live,
            "state": "working" if live else "done" if a["state"] == "done" else "idle"}


def ordered(steps, by_name):
    """Steps with a link that skips a column go to the edges, so that it does not run behind another step."""
    def depth(s):
        return 1 + max((depth(by_name[n]) for n in s["needs"]), default=0)

    far = {n for s in steps for n in s["needs"] if depth(s) > depth(by_name[n]) + 1}
    outer = [s for s in steps if s["name"] in far]
    return outer[::2] + [s for s in steps if s["name"] not in far] + outer[1::2]


def scene(w=200, gap=56):
    steps = load("steps.json")["steps"]
    by_name = {s["name"]: s for s in steps}
    return {"flow": "graph", "gap": gap, "children": [
        *[step(s, w) for s in ordered(steps, by_name)],
        *[link(by_name[n], s) for s in steps for n in s["needs"]]]}


def event(e):
    if e["event"] != "click":
        return
    data = load("steps.json")
    for s in data["steps"]:
        if s["name"] == e["id"] and s["state"] == "error":
            s["state"] = "working"
            save("steps.json", data)


def page():
    return {"pad": 40, "gap": 32, "children": [
        {"kind": "text", "text": "Build", "size": 32, "bold": True}, scene(270, 90)]}


if __name__ == "__main__":
    run(page, event)
