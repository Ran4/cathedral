"""The way along the top of the wall, from the Stone Gate to the Harne Gate: how long it is, the towers that it goes through, and what of
them has to be open.

Plan metres. A tower stands with a corner to the wall on both sides, so the way goes in at a corner. There a porch of stone stands before
it with a low door, and behind that a passage leads through the thickness of the wall into a room. `s` is counted along the way from the
middle of the tower, out through the door, and `v` across it, to the city.
"""
import numpy as np

import wall_plan
from wall_plan import REACH, WALK

# The sides of the wall that one can walk along, each with one run of it: as (edge, run).
STRETCH = ((1, 0), (2, 0), (3, 0))
# The floor of the walk, over the line of the wall, and that of a tower, over its own. A flag is thicker than the slab that lies on the wall.
DECK, FLOOR = WALK + 0.24, WALK + 0.27
# The wall of a tower, and how far from its middle the corners of its room are.
THICK = 1.6
INNER = REACH - THICK * 2**0.5
# The passage: where it begins in the room and where its door is, and half as wide as it is and as its porch is.
PORTAL, FRONT, HALF, PORCH = 5.25, 8.85, 0.72, 1.35
# Its vault over its floor: where it springs, and its rise. The porch from its eaves to its ridge.
ARCH, EAVE, RIDGE = (1.78, 0.34), 2.60, 3.02
# What the wall of the tower leaves out behind a porch: half as wide, and from where to where up.
BEHIND, LOW, HIGH = 1.0, WALK - 0.1, WALK + 2.68
# The ceiling of the room over its floor.
CEILING = 2.90
# A niche that one steps into: half as wide, how deep, and how high.
NICHE, DEEP, TOP = 0.62, 1.14, 2.14
# What one sees out of in it: half as wide outside and inside, and from where to where up over the floor.
SLIT = dict(country=(0.17, 0.36, 0.92, 2.00), city=(0.30, 0.46, 1.00, 1.96))
# Where the niches are along a side of a tower, from its corner.
NICHES = dict(country=(4.35, 7.65), city=(6.0,))
# No tooth of the battlements stands so near the middle of a tower, and no boards of the roof in the north.
CLEAR, ROOFED = 5.2, 5.0


class End:
    """One of the two doors of a tower: the side of the wall that it opens on, where along that the middle of the tower is, and whether
    the way goes on from it (1) or came to it (-1)."""

    def __init__(self, tower, edge, u, way):
        _, d, _, n = wall_plan.side(edge)
        self.o, self.edge, self.u, self.way = tower.middle, edge, u, way
        self.out, self.city = d * way, n

    def at(self, s, v):
        return self.o + self.out * s + self.city * v

    def of(self, p):
        """A place, as (s, v)."""
        q = np.asarray(p) - self.o
        return float(q @ self.out), float(q @ self.city)


def passes():
    """The towers that the way goes through, by their number, with their two doors."""
    out = {}
    for t in wall_plan.towers():
        ends = []
        for edge, _ in STRETCH:
            a, d, long, n = wall_plan.side(edge)
            u, v = (t.middle - a) @ d, (t.middle - a) @ n
            if abs(v) > 0.01 or not -0.01 < u < long + 0.01:
                continue
            runs = [p for p in wall_plan.pieces() if (p.edge, p.run) in STRETCH and p.edge == edge]
            first, last = min(p.u0 for p in runs), max(p.u1 for p in runs)
            ends += [End(t, edge, u, way) for way in (-1, 1) if first < u + way * 9 < last]
        if len(ends) == 2:
            # The first is where one comes from the Stone Gate.
            out[t.index] = sorted(ends, key=lambda e: (e.edge, e.way))
    return out


PASSES = passes()


def near(edge, far):
    """What of a side of the wall lies within a tower that one goes through, as (from, to) along it."""
    return [(e.u - far, e.u + far) for ends in PASSES.values() for e in ends if e.edge == edge]


def clip(ring, normal, reach):
    """The part of a convex ring where `p @ normal <= reach`."""
    out, normal = [], np.asarray(normal, float)
    for a, b in zip(ring, [*ring[1:], ring[0]]):
        a, b = np.asarray(a, float), np.asarray(b, float)
        p, q = a @ normal - reach, b @ normal - reach
        if p <= 0:
            out.append(a)
        if p * q < 0:
            out.append(a + (b - a) * p / (p - q))
    return out


def area(ring):
    return 0.5 * abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, [*ring[1:], ring[0]]))) if len(ring) > 2 else 0.0


class Side:
    """One of the four sides of a tower in the plan: from corner `a` to corner `b`, and the way out of it."""

    def __init__(self, tower, ends, a, b):
        self.a, self.b = a, b
        self.way = (b - a) / np.linalg.norm(b - a)
        self.out = np.array((self.way[1], -self.way[0]))
        self.out = self.out if self.out @ (a - tower.middle) > 0 else -self.out
        # It is one that looks into the city if the middle of it lies on that side of the wall, whichever door one asks by.
        middle = (a + b) / 2 - tower.middle
        corner = ends[0].edge != ends[1].edge
        sides = [middle @ e.city > 0 for e in ends]
        self.kind = "city" if (all(sides) if corner else sides[0]) else "country"
        # Its doors, by the corner that they are at.
        self.doors = [next((e for e in ends if (c - tower.middle) @ e.out > REACH * 0.9), None) for c in (a, b)]

    def u(self, p):
        return float((np.asarray(p) - self.a) @ self.way)

    def depth(self, p):
        """How far behind its face a place is."""
        return float((self.a - np.asarray(p)) @ self.out)

    def at(self, u, depth):
        return self.a + self.way * u - self.out * depth


def sides(tower):
    ring = [tower.middle + np.array(c) * REACH for c in ((0, -1), (1, 0), (0, 1), (-1, 0))]
    return [Side(tower, PASSES[tower.index], ring[k], ring[(k + 1) % 4]) for k in range(4)]


def behind(side):
    """What a side of a tower leaves out behind a porch, as (u0, u1). Where the wall does not run straight at the corner it is all of it on
    one side."""
    out = []
    for door in side.doors:
        if door:
            # Where the two edges of the opening meet the plane of the face.
            us = sorted(side.u(p + door.out * ((side.a - p) @ side.out / (door.out @ side.out))) for p in (door.at(0, -BEHIND), door.at(0, BEHIND)))
            u0, u1 = max(us[0], 0.0), min(us[1], 12.0)
            if u1 - u0 > 0.02:
                out.append((u0, u1))
    return out


def openings(tower):
    """For each side of a tower that one goes through: the doors, as (u0, u1), and the windows, as (the middle, and the numbers of `SLIT`)."""
    if tower.index not in PASSES:
        return None
    return [(behind(s), [(u, SLIT[s.kind]) for u in NICHES[s.kind]]) for s in sides(tower)]


if __name__ == "__main__":
    for t in wall_plan.towers():
        if t.index in PASSES:
            print(t.name, t.high, [(e.edge, round(e.u, 2), e.way) for e in PASSES[t.index]], [(s.kind, [(round(a, 2), round(b, 2)) for a, b in behind(s)]) for s in sides(t)])
