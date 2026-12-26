"""Where the cards of the steps stand, and which way the links between them take."""
HIGH, GAP = 76, 20   # of a card, and what is free under it


def ordered(steps):
    """The steps with what they need before them, and their needs without the circles, which make drops too."""
    after, needs, open = [], {}, set()
    for root in steps:
        todo = [] if root in needs else [(root, iter(steps[root]["needs"]))]
        while todo:
            n, left = todo[-1]
            needs.setdefault(n, []), open.add(n)
            m = next(left, None)
            if m is None:
                after.append(n), open.discard(n), todo.pop()
            elif m not in open:
                needs[n].append(m)
                if m not in needs:
                    todo.append((m, iter(steps[m]["needs"])))
    return after, needs


def place(steps, rows):
    """Columns from left to right, each step behind all that it needs, and no more than so many cards in a column. A link over more than one column gets a lane of its own
    between the cards that it passes, shared by all that lead to the same steps. Gives (column, y of the middle) of each card, the links as
    (from, to, whether that is a lane, the steps it comes from, the steps it leads to), where from and to are such places too, and the number of columns."""
    after, needs = ordered(steps)
    users, column, columns = {n: [] for n in after}, {}, []
    for n in after:
        column[n] = max((column[m] + 1 for m in needs[n]), default=0)
        for m in needs[n]:
            users[m].append(n)
    for n in reversed(after):   # as late as can be, which keeps the links short
        if users[n]:
            column[n] = min(column[u] for u in users[n]) - 1
    those = {}
    for n in after:
        those.setdefault(column[n], []).append(n)
    for c in sorted(those):
        size = -(-len(those[c]) // -(-len(those[c]) // rows))
        columns += [those[c][i:i + size] for i in range(0, len(those[c]), size)]
    column = {n: c for c, names in enumerate(columns) for n in names}
    links = {}
    for n in after:
        here, far = n, max((column[u] for u in users[n]), default=0)
        for d in range(column[n] + 1, far + 1):
            for u in users[n]:
                if column[u] == d:
                    link = links.setdefault((here, u), (set(), set()))
                    link[0].add(n), link[1].add(u)
            on = frozenset(u for u in users[n] if column[u] > d)
            if on:
                lane = (on, d)
                if lane not in column:
                    column[lane] = d
                    columns[d].append(lane)
                link = links.setdefault((here, lane), (set(), set()))
                link[0].add(n), link[1].update(on)
                here = lane
    near = {n: [] for n in column}
    for a, b in links:
        near[a].append(b), near[b].append(a)
    at = {n: (i + 0.5) / len(names) for names in columns for i, n in enumerate(names)}
    for way in (1, -1, 1, -1):   # each beside what it belongs to, so that few links cross
        for names in columns[::way]:
            def beside(n):
                those = [at[m] for m in near[n] if (column[n] - column[m]) * way > 0]
                return sum(those) / len(those) if those else at[n]
            names.sort(key=beside)
            at.update({n: (i + 0.5) / len(names) for i, n in enumerate(names)})
    tall = lambda n: 0 if isinstance(n, tuple) else HIGH
    apart = lambda a, b: (tall(a) + tall(b)) / 2 + GAP
    y = {}
    for names in columns:
        t = 0
        for a, b in zip([None, *names], names):
            t += apart(a, b) if a else 0
            y[b] = t
        for n in names:
            y[n] -= t / 2
    for _ in range(6):   # to the middle of its neighbours, as far as the order and the gaps allow
        for names in columns:
            down = [sum(y[m] for m in near[n]) / len(near[n]) if near[n] else y[n] for n in names]
            up = down[:]
            for i in range(1, len(names)):
                down[i] = max(down[i], down[i - 1] + apart(names[i - 1], names[i]))
            for i in range(len(names) - 2, -1, -1):
                up[i] = min(up[i], up[i + 1] - apart(names[i], names[i + 1]))
            y.update({n: (a + b) / 2 for n, a, b in zip(names, down, up)})
    long = [y[names[-1]] - y[names[0]] + (tall(names[0]) + tall(names[-1])) / 2 for names in columns]
    for names in columns:   # but none higher or lower than the longest column, or columns that were cut would go down like stairs
        high, low = -max(long) / 2 - y[names[0]] + tall(names[0]) / 2, max(long) / 2 - y[names[-1]] - tall(names[-1]) / 2
        for n in names:
            y[n] += max(high, min(low, 0))
    for names in columns[1:]:   # a lane goes on straight where it would only bend by a hair
        for n in names:
            if isinstance(n, tuple):
                y[n] = next((y[m] for m in near[n] if column[m] < column[n] and abs(y[m] - y[n]) < GAP / 2), y[n])
    top = min((y[n] - tall(n) / 2 for n in y), default=0)
    spot = {n: (column[n], y[n] - top) for n in column}
    return {n: spot[n] for n in after}, [(spot[a], spot[b], isinstance(b, tuple), *both) for (a, b), both in links.items()], len(columns)
