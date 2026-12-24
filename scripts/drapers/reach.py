"""Where the six cloth halls of the Draper's Reach stand, and how high the ground is before each.

A place in a hall is (s, y, d): along its front from the corner nearest the Wickmarket, up from its
own floor, and out from the wall that the plan has. `d` is less than nothing in the house.
"""
import json
import os
import sys
from math import atan2, degrees
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.dont_write_bytecode = True
sys.path[1:1] = [str(ROOT / "scripts/wickmarket"), str(ROOT / "scripts/coswald")]
from kit import Frame  # noqa: E402

# The heights of the city that climbs, as ground.py writes them: x0, z0, step and h in rows along X.
GROUND = Path(os.environ.get("DRAPERS_GROUND", HERE / "ground.npz"))
_grid = dict(np.load(GROUND)) if GROUND.exists() else None
LIFTS = {row.split("\t")[0]: float(row.split("\t")[1]) for row in (ROOT / "src/city/foundations/houses.tsv").read_text().splitlines()[1:]}
PLAN = json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())


def ground(x, z):
    """The height of the ground in the city that climbs."""
    g = _grid
    h = g["h"]
    u = np.clip((np.asarray(x, float) - g["x0"]) / g["step"], 0, h.shape[0] - 1.001)
    v = np.clip((np.asarray(z, float) - g["z0"]) / g["step"], 0, h.shape[1] - 1.001)
    i, j = u.astype(int), v.astype(int)
    a, b = u - i, v - j
    return (h[i, j] * (1 - a) + h[i + 1, j] * a) * (1 - b) + (h[i, j + 1] * (1 - a) + h[i + 1, j + 1] * a) * b


class Hall:
    def __init__(self, n):
        house = next(b for b in PLAN["buildings"] if b["id"] == f"named_cloth_hall_{n}")
        self.n, self.id = n, house["id"]
        ring = np.array(house["polygon"], float)
        self.ring, self.lift = ring, LIFTS[self.id]
        self.place = ring.mean(0)
        along, deep = ring[1] - ring[0], ring[3] - ring[0]
        self.L, self.W = np.linalg.norm(along), np.linalg.norm(deep)
        self.u, self.out = along / self.L, -deep / self.W
        turn = degrees(atan2(-self.u[1], self.u[0]))
        o = ring[0] - self.place
        # As one who stands in the street sees the front: X to the right, Z out to the street.
        c = ring[1] - self.place
        self.f = Frame(c[0], c[1], turn + 180)
        # Along the hall: X out to the street, Z from the Wickmarket on.
        self.g = Frame(o[0], o[1], turn + 90)

    def at(self, s, y, d):
        return self.g.at(d, y, s)

    def plan(self, s, d):
        return self.ring[0] + self.u * s + self.out * d

    def sd(self, p):
        """The place in the hall of a point of its mesh."""
        q = np.asarray(p, float)[[0, 2]] + self.place - self.ring[0]
        return q @ self.u, q @ self.out

    def rise(self, p):
        """How high the ground is there over the floor of the house, in the city that climbs."""
        return float(ground(p[0] + self.place[0], p[2] + self.place[1])) - self.lift


HALLS = {n: Hall(n) for n in range(1, 7)}
