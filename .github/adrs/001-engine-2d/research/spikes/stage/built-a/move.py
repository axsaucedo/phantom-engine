#!/usr/bin/env python3
"""move.py CARD COLUMN INDEX: put a card into a column of the board.

A scene reads one data file only. board.json holds the board as its own data,
and steps.json holds a copy of the columns, so that both.json sees the two.
"""
import json, os, sys


def load(name):
    with open(name) as f:
        return json.load(f)


def save(name, value):
    with open(name + ".new", "w") as f:
        json.dump(value, f, indent=1)
    os.replace(name + ".new", name)  # never a half-written file


card_id, column, index = sys.argv[1:4]
board = load("board.json")
columns = board["data"]["columns"]
target = next((c for c in columns if c["name"] == column), None)
source = next((c for c in columns if any(k["id"] == card_id for k in c["cards"])), None)
if target and source:
    card = next(k for k in source["cards"] if k["id"] == card_id)
    source["cards"].remove(card)
    target["cards"].insert(int(index), card)
    save("board.json", board)
    save("steps.json", {**load("steps.json"), "columns": columns})
