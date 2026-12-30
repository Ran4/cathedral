"""Open ground that is no street: `plots.tsv`, for `mask.py`.

A row has five columns with a tab between them:

* name: any, but no two alike.
* owner: whose it is, one of OWNERS. Everybody has their own part of the file.
* city: `level`, `terraces` or `both`.
* ground: `earth` is the pale earth of a yard with a little straw, `garden` dug earth, darker and without straw,
  `trodden` hard dark earth as before the great doors along the Cut, and `stone` the cobbles of a yard out to its corners.
* corners: `x,z` in metres of the plan with a space between them, three or more, round the ground either way.

The stone, the gutter, the puddles and the ruts of the wagons end at all of them, and on the last alone the stone goes on.
The flags before a door stay. The streets have a mesh of their own that is cobbles whatever the picture says, so none
of these may reach into one.
"""
from math import hypot
from pathlib import Path

FILE = Path(__file__).with_name("plots.tsv")
OWNERS = ("maren", "tally", "wickmarket", "bellstand", "gator")
CITIES = dict(level=("level",), terraces=("terraces",), both=("level", "terraces"))
GROUNDS = ("earth", "garden", "trodden", "stone")
# The picture of the streets reaches from here to there.
LOW, HIGH = (-408.0, -504.0), (392.0, 392.0)


def read():
    """Every row as its name, its owner, its cities, its ground and its corners, and what is wrong with the file."""
    rows, wrong, names = [], [], set()
    for number, line in enumerate(FILE.read_text().splitlines()[1:], 2):
        if not line.strip() or line.startswith("#"):
            continue
        cells = line.split("\t")
        here = f"plots.tsv:{number}"
        if len(cells) != 5:
            wrong.append(f"{here}: {len(cells)} columns with a tab between them and not five")
            continue
        name, owner, city, ground, corners = (cell.strip() for cell in cells)
        here = f"{here} ({name}, {owner})"
        for word, known in ((owner, OWNERS), (city, tuple(CITIES)), (ground, GROUNDS)):
            if word not in known:
                wrong.append(f"{here}: {word!r} is none of {', '.join(known)}")
        if name in names:
            wrong.append(f"{here}: another has that name")
        names.add(name)
        try:
            ring = [tuple(map(float, corner.split(","))) for corner in corners.split()]
            assert len(ring) > 2 and all(len(corner) == 2 for corner in ring)
        except (ValueError, AssertionError):
            wrong.append(f"{here}: the corners are no three or more of x,z")
            continue
        if not all(LOW[k] < corner[k] < HIGH[k] for corner in ring for k in (0, 1)):
            wrong.append(f"{here}: a corner lies outside the picture")
        if city in CITIES and ground in GROUNDS:
            rows.append((name, owner, CITIES[city], ground, ring))
    return rows, wrong


def sides(ring):
    return list(zip(ring, ring[1:] + ring[:1]))


def inside(p, ring):
    within = False
    for (ax, az), (bx, bz) in sides(ring):
        if (az > p[1]) != (bz > p[1]) and p[0] < (bx - ax) * (p[1] - az) / (bz - az) + ax:
            within = not within
    return within


def crosses(a, b, c, d):
    turn = lambda p, q, r: (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    return turn(a, b, c) * turn(a, b, d) < 0 and turn(c, d, a) * turn(c, d, b) < 0


def to_line(p, a, b):
    ex, ez = b[0] - a[0], b[1] - a[1]
    t = min(1.0, max(0.0, ((p[0] - a[0]) * ex + (p[1] - a[1]) * ez) / max(ex * ex + ez * ez, 1e-9)))
    return hypot(p[0] - a[0] - t * ex, p[1] - a[1] - t * ez)


def apart(ring, a, b):
    """How far it is from a ring to a line, and 0 where they meet."""
    if inside(a, ring) or inside(b, ring) or any(crosses(c, d, a, b) for c, d in sides(ring)):
        return 0.0
    return min(min(to_line(p, a, b) for p in ring), min(to_line(p, c, d) for c, d in sides(ring) for p in (a, b)))


def check(streets):
    """The rows, if nothing is wrong with them. `streets` has the breadth and the points of each, by its name."""
    rows, wrong = read()
    for name, owner, _, _, ring in rows:
        for street, breadth, points in streets:
            near = min(apart(ring, a, b) for a, b in zip(points, points[1:]))
            # Its edge is soft anyway.
            if near < breadth / 2 - 0.15:
                wrong.append(f"{name} ({owner}) goes {breadth / 2 - near:.2f} m into the street {street}")
    for k, (name, owner, cities, _, ring) in enumerate(rows):
        for other, whose, theirs, _, ring_ in rows[:k]:
            if set(cities) & set(theirs) and (inside(ring[0], ring_) or inside(ring_[0], ring) or any(crosses(*a, *b) for a in sides(ring) for b in sides(ring_))):
                wrong.append(f"{name} ({owner}) and {other} ({whose}) lie on each other")
    return rows, wrong
