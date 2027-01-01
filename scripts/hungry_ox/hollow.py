"""What stops a body in the walls and the floors of the Hungry Ox: the whole house less all that is air in it.

    uv run --no-project --with numpy python scripts/hungry_ox/hollow.py

writes `assets/places/ox_house.tsv`: for each city the boxes that are left, as (u from, u to, foot, top, v from, v to) over
the floor of the house, from under it to the ceiling of the loft. What stands in the rooms is in their own files.

Every way through a wall is as wide and as high here as it is drawn. A window stops a body, but one can lean out of
those on the loft that were there first.
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import loft  # noqa: E402
import room  # noqa: E402
from rooms import plan  # noqa: E402

PLACES = HERE.parents[1] / "assets/places"
TOP = loft.FLOOR + loft.HIGH
HEAD = 2.56  # Of the passage, over the floor of the public room.


def below(city):
    """The air on the ground floor."""
    up, into, wall = plan.RISE[city], room.INTO, room.WALL
    (a, b), front = room.HALL, room.V0 + room.INTO
    door = room.PASSAGE
    end = front - wall
    out = [
        # In under the painted ox, along the passage and up its steps.
        (*door[:2], 0.0, 2.28, 0.0, wall),
        (a, b, 0.0, HEAD + up, wall, end - (0.25 + 0.30 * round(up / 0.15) if up else 0.0)),
        (*door[:2], up, up + door[3], end, front),
        (room.U0, room.U1, up, up + room.CEIL + 0.02, front, room.V1 + into),
        # To the Cut, over its one step, and to the lane.
        (room.U1, room.U1 + 0.12, up, up + room.CUT[3], *(v + into for v in room.CUT[:2])),
        (room.U1 + 0.12, 20.0, up + (0.17 if up else 0.0), up + room.CUT[3], *(v + into for v in room.CUT[:2])),
        *((u0, u1, up, up + high, room.V1 + into, plan.DEEP) for u0, u1, _, high in room.BAYS),
    ]
    steps = round(up / 0.15)
    for j in range(steps):
        from_ = end - 0.25 - 0.30 * (steps - j)
        out.append((a, b, 0.15 * (j + 1), HEAD + up, from_, end if j == steps - 1 else from_ + 0.30))
    return out


def rooms(city):
    """The new rooms on both floors, and the ways to them."""
    out = []
    for name, s in plan.ROOMS.items():
        foot = s.lift(city)
        for u0, u1, v0, v1 in (s.box, *((s.more,) if s.more else ())):
            out.append((u0, u1, foot, foot + s.high, v0, v1))
    for key, d in plan.DOORS.items():
        foot = max(plan.floor_of(name, city) for name in d.rooms)
        y = (foot + plan.SILLS.get(key, 0.0), foot + d.high)
        axis, *line = d.line
        out.append((*line, *y, *d.along) if axis == "u" else (*d.along, *y, *line))
    return out


def above():
    return [(a, b, loft.FLOOR + c, loft.FLOOR + d, e, f) for a, b, c, d, e, f in loft.hollows()]


def left(part, air):
    """What is left of a box when the air is taken out of it, in boxes as tall as they can be."""
    boxes = []
    inside = [tuple(f(a, b) for a, b, f in zip(h, part, (max, min) * 3)) for h in air]
    inside = [tuple(round(x, 5) for x in h) for h in inside if h[0] < h[1] and h[2] < h[3] and h[4] < h[5]]
    cuts = [sorted({part[2 * k], part[2 * k + 1], *(v for h in inside for v in h[2 * k:2 * k + 2])}) for k in range(3)]
    full = np.ones([len(c) - 1 for c in cuts], bool)
    for h in inside:
        at = [slice(c.index(h[2 * k]), c.index(h[2 * k + 1])) for k, c in enumerate(cuts)]
        full[tuple(at)] = False
    while full.any():
        # From the first free corner as far up as it goes, then along the front, and then into the house.
        first = np.argwhere(full)[0]
        end = first + 1
        for axis in (1, 0, 2):
            while end[axis] < full.shape[axis]:
                grown = [slice(a, b) for a, b in zip(first, end)]
                grown[axis] = slice(end[axis], end[axis] + 1)
                if not full[tuple(grown)].all():
                    break
                end[axis] += 1
        full[tuple(slice(a, b) for a, b in zip(first, end))] = False
        boxes.append(tuple(cuts[k][e[k]] for k in range(3) for e in (first, end)))
    return boxes


def house(city):
    """In the city on level ground the street goes on in under the door, so nothing is solid under that."""
    foot = -1.0 if plan.RISE[city] else 0.0
    return left((0.0, plan.WIDE, foot, TOP, 0.0, plan.DEEP), [*below(city), *rooms(city), *above()])


def main():
    rows = ["# Written by scripts/hungry_ox/hollow.py: u from and to, foot and top over the floor of the house, v from and to."]
    for city in plan.RISE:
        boxes = house(city)
        rows += ["\t".join([city, *(f"{x:.5g}" for x in b)]) for b in boxes]
        print(city, len(boxes), "boxes")
    (PLACES / "ox_house.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
