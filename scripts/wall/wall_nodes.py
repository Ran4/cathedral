"""Where somebody goes who walks up on the wall: the nodes of `assets/world/rooms.json` for the two stairs and for the way from the Stone
Gate to the Harne Gate.

    uv run --no-project --with numpy python scripts/wall/wall_nodes.py

Writes them anew, last in the lists, and leaves the rest of the file as it is. The ids all have `wall` in them. Heights are those of the
level city, which is the one that the simulation knows (`src/ground.rs` lifts them in the other). Run it again when the stairs are packed.
"""
import json
import re

import numpy as np

import wall_plan
from wall_way import DECK, FLOOR, FRONT, PASSES, PORTAL, STRETCH

ROOMS = wall_plan.ROOT / "assets/world/rooms.json"
# A body is so high over what it stands on, and nodes are so far apart at most.
BODY, APART = 0.91, 5.0
# Where the two ends are along their sides, and the roof in the corner. Under that the way goes a little nearer the city, past what lies there.
ENDS, ROOFED, CITY = {"the wall by the Stone Gate": (1, 34.0), "the wall by the Harne Gate": (3, 188.0)}, ("the roof on the wall", 2, 48.0), 0.35
STAIRS = dict(stone="wall_stone_gate", sleeper="wall_sleeper")


def told(street, city="1"):
    """Where one goes on the stairs there and on what, in the level city or ("2") in the one that climbs."""
    rows = [line.split("\t") for line in (wall_plan.ROOT / f"assets/places/{street}.tsv").read_text().splitlines()]
    here = [(r[0], np.array(r[3:], float)) for r in rows if r[0] in ("climb", "step") and r[2] == city]
    return next(n for word, n in here if word == "climb"), [(n[1], n[2:].reshape(-1, 2)) for word, n in here if word == "step"]


def within(ring, p):
    sides = [(b - a)[0] * (p - a)[1] - (b - a)[1] * (p - a)[0] for a, b in zip(ring, np.roll(ring, -1, axis=0))]
    return min(sides) >= -1e-6 or max(sides) <= 1e-6


def stair(name, street):
    """From the street in front of it to its crown, as (id, x, y, z)."""
    climb, steps = told(street)
    foot, stone, landing, end, crown, _ = climb[2:].reshape(-1, 2)
    up = (end - foot) / np.linalg.norm(end - foot)
    floor = lambda p: max(top for top, ring in steps if top < climb[1] + 0.1 and within(ring, p))
    places = [("foot", foot - up * 0.9, 0.0)]
    places += [(word, p, floor(p)) for word, p in (("low", foot + up * 0.4), ("stone", stone + up * 0.15), ("landing", landing - up * 0.15))]
    # The timber is a slope of its own.
    places += [("timber", (landing + end) / 2, (floor(landing - up * 0.15) + climb[1]) / 2)]
    # From the platform straight out through the middle of the gap in the rail. It lies a step sooner or later in the city that climbs,
    # so between the two.
    crown = (crown + told(street, "2")[0][10:12]) / 2
    places += [("top", end, climb[1]), ("end", end + up * ((crown - end) @ up), climb[1]), ("crown", crown, climb[1])]
    return [(f"wall_{name}_{word}", p[0], y + BODY, p[1]) for word, p, y in places]


def walk():
    """Along the three sides, as (id, x, y, z). In a tower it is straight through the middle of the room."""
    out = []
    for edge, _ in STRETCH:
        a, d, long, n = wall_plan.side(edge)
        doors = sorted((e.u, e.u + e.way * (FRONT + 0.8)) for ends in PASSES.values() for e in ends if e.edge == edge)
        named = {u: name for name, (e, u) in ENDS.items() if e == edge} | ({ROOFED[2]: ROOFED[0]} if edge == ROOFED[1] else {})
        first, last = min([*named, *(u for u, _ in doors)]), max([*named, *(u for u, _ in doors)])
        first, last = (0.0 if edge != 1 else first), (long if edge != 3 else last)
        fixed = sorted({first, last, *named, *(u for door in doors for u in door), *(u for name, street in STAIRS.items() for u in crowns(street, edge))})
        for u0, u1 in zip(fixed, fixed[1:]):
            count = max(int(np.ceil((u1 - u0) / APART - 1e-9)), 1)
            us = [u0 + (u1 - u0) * k / count for k in range(count)]
            out += [(edge, u, named.get(u)) for u in us]
        out.append((edge, last, named.get(last)))
    nodes, seen = [], set()
    for edge, u, name in out:
        a, d, long, n = wall_plan.side(edge)
        inside = min((abs(e.u - u) for ends in PASSES.values() for e in ends if e.edge == edge), default=99.0)
        p = a + d * u + n * (CITY if edge == 2 and inside > FRONT + 1.0 else 0.0)
        key = tuple(np.round(p, 2))
        if key in seen:
            continue
        seen.add(key)
        # It rains neither in the towers nor under the roof, and the simulation knows that by these names.
        kind = "room" if inside < PORTAL else "roof" if edge == 2 else "walk"
        nodes.append((name or f"wall_{kind}_{edge}_{u:03.0f}", p[0], (FLOOR if inside < FRONT else DECK) + BODY, p[1]))
    return nodes


def crowns(street, edge):
    """Where along a side of the wall a stair comes up, if it is this one."""
    a, d, long, n = wall_plan.side(edge)
    p = told(street)[0][10:12] - a
    return [float(p @ d)] if 0 < p @ d < long and abs(p @ n) < 4 else []


def main():
    way = walk()
    nodes, edges = list(way), [(a[0], b[0]) for a, b in zip(way, way[1:])]
    for name, street in STAIRS.items():
        up = stair(name, street)
        nodes += up
        edges += [(a[0], b[0]) for a, b in zip(up, up[1:])]
        near = min(way, key=lambda node: np.hypot(node[1] - up[-1][1], node[3] - up[-1][3]))
        edges.append((up[-1][0], near[0]))
    assert len({node[0] for node in nodes}) == len(nodes)
    # Without those of last time. The last in a list has no comma.
    text = re.sub(r",(\n  \])", r"\1", "".join(line for line in ROOMS.read_text().splitlines(True) if " wall" not in line and '"wall' not in line))

    def put(text, word, rows):
        """Last in the list with this name."""
        start = text.index(f'"{word}": [')
        end = text.index("\n  ]", start)
        return text[:end] + "".join(",\n    " + row for row in rows) + text[end:]

    number = lambda v: f"{v:.3f}".rstrip("0").ljust(len(f"{v:.0f}") + 2, "0")
    text = put(text, "nodes", [f'{{"id": "{i}", "at": [{number(x)}, {number(y)}, {number(z)}]}}' for i, x, y, z in nodes])
    text = put(text, "edges", [f'["{a}", "{b}"]' for a, b in edges])
    made = json.loads(text)
    ROOMS.write_text(text)
    print(len(nodes), "nodes", len(edges), "edges; in all", len(made["nodes"]), len(made["edges"]))


if __name__ == "__main__":
    main()
