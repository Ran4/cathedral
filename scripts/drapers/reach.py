"""Where the six cloth halls of the Draper's Reach stand, and how high the ground is before each.

A place in a hall is (s, y, d): along its front from the corner nearest the Wickmarket, up from its
own floor, and out from the wall that the plan has. `d` is less than nothing in the house.
"""
import json
import os
import sys
from functools import cached_property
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


# How far in each hall is open.
ROOM = {1: -6.4, 2: -5.0, 3: -3.0, 4: -5.0, 5: -3.0, 6: -4.4}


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
        """How high the ground is there over the floor of the house, in the city that climbs. Within the old wall
        it is that of the new floor."""
        s, d = self.sd(p)
        if 0 < s < self.L and d < 0:
            u, v = s / self.L * (self.floor.shape[0] - 1), min(1.0, d / ROOM[self.n]) * (self.floor.shape[1] - 1)
            i, j = int(min(u, self.floor.shape[0] - 1.001)), int(min(v, self.floor.shape[1] - 1.001))
            a, b, f = u - i, v - j, self.floor
            return float((f[i, j] * (1 - a) + f[i + 1, j] * a) * (1 - b) + (f[i, j + 1] * (1 - a) + f[i + 1, j + 1] * a) * b)
        return float(ground(p[0] + self.place[0], p[2] + self.place[1])) - self.lift

    @cached_property
    def floor(self):
        """The floor within the old wall, by how far along the hall and how far in. Nobody saw the ground there
        when the house was whole, and it has steps. This is smooth, and meets the street along the open sides."""
        n, m = round(self.L / 0.25) + 1, round(-ROOM[self.n] / 0.25) + 1
        s, d = np.meshgrid(np.linspace(0, self.L, n), np.linspace(0, ROOM[self.n], m), indexing="ij")
        at = self.ring[0] + s[..., None] * self.u + d[..., None] * self.out
        # A hand outside of the wall, where the street is.
        at = np.where((d == 0)[..., None], at + 0.02 * self.out, at)
        f = ground(at[..., 0], at[..., 1]) - self.lift
        ends = f[[0, -1]].copy()
        # A step at an end is taken out as well: from the corner in, no steeper than one in twelve.
        for row in ends:
            for j in range(1, m):
                row[j] = np.clip(row[j], row[j - 1] - 0.02, row[j - 1] + 0.02)
        f[[0, -1]] = ends
        f[1:-1, 1:] = f[1:-1, :1]
        for _ in range(6000):
            f[1:-1, 1:-1] += 0.9 * ((f[2:, 1:-1] + f[:-2, 1:-1] + f[1:-1, 2:] + f[1:-1, :-2]) / 4 - f[1:-1, 1:-1])
            f[1:-1, -1] = f[1:-1, -2]
        return f


HALLS = {n: Hall(n) for n in range(1, 7)}
