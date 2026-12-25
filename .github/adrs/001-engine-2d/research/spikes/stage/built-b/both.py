"""The board, with the build graph inside the card c2."""
import board
import graph
from live import run

SCOPE = "build"


def scene():
    return board.scene({"c2": [{"scope": SCOPE, "children": [graph.scene()]}]})


def event(e):
    scope, _, rest = e.get("id", "").partition("/")
    if scope == SCOPE and rest:
        graph.event({**e, "id": rest})
    else:
        board.event(e)


if __name__ == "__main__":
    run(scene, event)
