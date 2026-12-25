"""The board of board.json."""
from live import load, run, save


def card(c, inside):
    return {"id": c["id"], "card": True, "drag": True, "pad": 20, "gap": 20, "children": [
        {"kind": "text", "text": c["title"], "size": 24, "w": 360}, *inside]}


def column(col, inside):
    # The empty box keeps an empty column high, and the column still grows with its cards.
    # It has a row of its own: a column that flowed right itself would count drops from left to right.
    return {"id": col["name"], "card": True, "drop": True, "pad": 20, "children": [{"flow": "right", "gap": 0, "children": [
        {"w": 1, "h": 700},
        {"gap": 16, "children": [
            {"flow": "right", "gap": 12, "align": "center", "w": 400, "children": [
                {"kind": "text", "text": col["name"], "size": 28, "bold": True},
                {"kind": "text", "text": str(len(col["cards"])), "size": 24, "color": "dim"}]},
            *[card(c, inside.get(c["id"], [])) for c in col["cards"]]]}]}]}


def scene(inside={}):
    """inside: parts to show in a card under its title, by the card's id."""
    return {"pad": 40, "gap": 32, "children": [
        {"kind": "text", "text": "Board", "size": 32, "bold": True},
        {"flow": "right", "gap": 24, "align": "start", "children": [
            column(c, inside) for c in load("board.json")["columns"]]}]}


def event(e):
    if e["event"] != "drop" or e["on"] is None:
        return
    data = load("board.json")
    to = next((c for c in data["columns"] if c["name"] == e["on"]), None)
    if to is None:
        return
    for col in data["columns"]:
        for c in col["cards"]:
            if c["id"] == e["id"]:
                col["cards"].remove(c)
                to["cards"].insert(e["index"], c)
                save("board.json", data)
                return


if __name__ == "__main__":
    run(scene, event)
