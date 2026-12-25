"""The tools of the Hungry Ox. They are those of the Wickmarket, in the frame of this house.

Metres, Y up. `HOUSE` stands at the first corner of the plan: X runs along the front with the painted ox, from 0
to 20, and Z into the house, from 0 to 28. Y is 0 on its floor.
"""
import sys
from math import cos, pi, sin
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "wickmarket"))
sys.dont_write_bytecode = True
from works import BLACK, BOARD, GREY, HEMP, HONEY, IRON, OAK, STONE, TALLOW, UP, WAX, Frame, Works, noise, unit, vec  # noqa: E402, F401

# The first corner of named_hungry_ox in ombreval_buildings.json, and how the house is turned.
CORNER = (-248.68212737938467, -351.6751683458078)
HOUSE = Frame(0, 0, 5.0)
WIDE, DEEP = 20.0, 28.0

# Eighty years of smoke. The plaster is the colour of a kipper, and the oak nearly black under the boards.
LIME = vec(0.86, 0.66, 0.42)
SMOKED = vec(0.33, 0.25, 0.175)
TIMBER = vec(0.44, 0.34, 0.24)
WORN = vec(0.62, 0.43, 0.27)
FLAG = vec(0.30, 0.27, 0.23)
CLAY = vec(0.30, 0.13, 0.055)
PEWTER = vec(0.20, 0.20, 0.19)
# What a tallow flame gives, in lumens. The camera is set for the street at noon.
CANDLE = 62_000


class Inn(Works):
    TILES = dict(Works.TILES, clay=1.0, straw=1.0, apron=Works.TILES["stone"])

    def jug(self, f, r=0.09, high=0.24, base=CLAY, handle=True, n=9):
        """A jug of glazed clay with a wide belly and a lip."""
        m = self.clay
        self.tint(m, base, 0.12)
        self.lathe(m, f, [(r * 0.62, 0), (r * 0.98, high * 0.28), (r, high * 0.48), (r * 0.66, high * 0.80), (r * 0.72, high), (r * 0.62, high * 0.985), (r * 0.56, high * 0.80), (0, high * 0.62)], n)
        if handle:
            old = None
            for k in range(6):
                a = -pi / 2 + pi * k / 5
                p = f.at(r * 0.80 + r * 0.62 * cos(a), high * 0.62 + high * 0.24 * sin(a), 0)
                if old is not None:
                    self.pole(old, p, r * 0.11, base, m, 4, 1.0, ends=False)
                old = p

    def mug(self, f, r=0.042, high=0.11, base=PEWTER):
        self.tint(self.clay, base, 0.15)
        self.lathe(self.clay, f, [(r * 0.9, 0), (r, high * 0.1), (r * 0.94, high), (r * 0.82, high), (r * 0.8, high * 0.75), (0, high * 0.75)], 8)

    def bowl(self, f, r=0.11, high=0.06, base=CLAY * 0.9, full=None):
        self.tint(self.clay, base, 0.12)
        self.lathe(self.clay, f, [(r * 0.45, 0), (r * 0.9, high * 0.6), (r, high), (r * 0.92, high), (r * 0.75, high * 0.55), (0, high * 0.45)], 9)
        if full is not None:
            self.tint(self.clay, full, 0.05)
            self.lathe(self.clay, f, [(r * 0.85, high * 0.78), (0, high * 0.80)], 9)

    def coil(self, f, r, turns=4, thick=0.028, base=HEMP):
        """A line laid up in rings."""
        for k in range(turns):
            rr, y = r * (1 - 0.10 * (k % 3)), thick * 1.6 * k
            ring = [f.at(rr * cos(pi * j / 6), y, rr * sin(pi * j / 6)) for j in range(13)]
            for a, b in zip(ring, ring[1:]):
                self.pole(a, b, thick, base, self.rope_batch, 4, 1.0, ends=False, spread=0.05)

    def flame(self, f, high=0.055):
        """Each flame shines by itself: `bake.py` works out where."""
        super().flame(f, high)
        self.light(f.at(0, high * 0.6, 0), 0.012, CANDLE, True)

    def dip(self, f, high=0.10, r=0.016, lit=True):
        """A tallow dip in its dish, in a pool of its own fat."""
        self.bowl(f, 0.075, 0.022, IRON * 0.12)
        self.candle(f.on(0, 0.012, 0), r, high, lit=lit, base=TALLOW * 1.1, n=7)

    def stool(self, f, high=0.46, r=0.17):
        self.tint(self.oak, WORN * 0.8, 0.12)
        self.lathe(self.oak, f, [(0.0, high - 0.045), (r * 0.97, high - 0.045), (r, high - 0.02), (r * 0.97, high), (0, high)], 12)
        for k in range(3):
            a = 2 * pi * k / 3 + 0.4
            self.pole(f.at(r * 1.18 * cos(a), 0, r * 1.18 * sin(a)), f.at(r * 0.55 * cos(a), high - 0.03, r * 0.55 * sin(a)), 0.02, WORN * 0.6, n=6, thin=0.9, ends=False)
        self.drum(f, r, (0, high))

    def bench(self, f, long, high=0.46, deep=0.27):
        self.board(f, (-long / 2, long / 2), (-deep / 2, deep / 2), high)
        for x in (-long / 2 + 0.28, long / 2 - 0.28):
            for z in (-1, 1):
                self.beam(f.at(x, 0, z * deep * 0.62), f.at(x, high - 0.05, z * deep * 0.25), 0.06, 0.05, WORN * 0.55, up=f.x, chip=0.006, ends=False)
        self.solid(f, (-long / 2, long / 2), (-deep / 2, deep / 2), (0, high))

    def board(self, f, x, z, high, thick=0.05, planks=1, base=WORN):
        """A top of planks, scarred, with worn edges and gaps between them."""
        for k in range(planks):
            a, b = (z[0] + (z[1] - z[0]) * (k + e) / planks for e in (0, 1))
            self.beam(f.at(x[0] - self.r.uniform(0, 0.015), high - thick / 2, (a + b) / 2), f.at(x[1] + self.r.uniform(0, 0.015), high - thick / 2, (a + b) / 2), b - a - 0.006, thick, base * self.r.uniform(0.86, 1.1), chip=0.012, cut=0.9)

    def long_table(self, f, long, deep=0.82, high=0.76, planks=3):
        """A top on two trestles with a stretcher, as it stands in the middle of the picture."""
        self.board(f, (-long / 2, long / 2), (-deep / 2, deep / 2), high, 0.06, planks)
        n = max(2, round(long / 1.7))
        for k in range(n):
            x = -long / 2 + 0.35 + (long - 0.7) * k / (n - 1)
            for z in (-1, 1):
                self.beam(f.at(x, 0, z * deep * 0.40), f.at(x, high - 0.06, z * deep * 0.24), 0.09, 0.08, WORN * 0.5, up=f.x, chip=0.01, ends=False)
            self.beam(f.at(x, high - 0.10, -deep * 0.42), f.at(x, high - 0.10, deep * 0.42), 0.08, 0.08, WORN * 0.5, chip=0.008)
        self.beam(f.at(-long / 2 + 0.3, 0.2, 0), f.at(long / 2 - 0.3, 0.2, 0), 0.07, 0.09, WORN * 0.45, chip=0.008)
        self.solid(f, (-long / 2, long / 2), (-deep / 2, deep / 2), (0, high))

    def flags(self, f, x, z, y=0.0, size=0.62, base=FLAG, wet=()):
        """A floor of worn stones. `wet` are places (x, z, radius) where people bring in the rain."""
        m, r = self.stone, self.r
        rows = max(1, round((z[1] - z[0]) / size))
        for j in range(rows):
            z0, z1 = (z[0] + (z[1] - z[0]) * (j + e) / rows for e in (0, 1))
            cuts = [x[0]]
            while cuts[-1] < x[1] - 0.3:
                cuts.append(min(x[1], cuts[-1] + size * r.uniform(0.7, 1.7)))
            cuts[-1] = x[1]
            for a, b in zip(cuts, cuts[1:]):
                low = y - r.uniform(0.0, 0.012)
                g = 0.011
                self.tint(m, base * (0.62 if any((((a + b) / 2 - p) ** 2 + ((z0 + z1) / 2 - q) ** 2) ** 0.5 < s for p, q, s in wet) else 1.0), 0.22)
                m.shift = r.uniform(0, 1, 2)
                q = [(a + g, z0 + g), (b - g, z0 + g), (b - g, z1 - g), (a + g, z1 - g)]
                i = [(a + g + 0.03, z0 + g + 0.03), (b - g - 0.03, z0 + g + 0.03), (b - g - 0.03, z1 - g - 0.03), (a + g + 0.03, z1 - g - 0.03)]
                m.face([f.at(u, low, v) for u, v in i], UP, i)
                for k in range(4):
                    n = (k + 1) % 4
                    way = f.way((q[k][0] + q[n][0]) / 2 - (a + b) / 2, 0.12, (q[k][1] + q[n][1]) / 2 - (z0 + z1) / 2)
                    m.face([f.at(q[k][0], low - 0.012, q[k][1]), f.at(q[n][0], low - 0.012, q[n][1]), f.at(i[n][0], low, i[n][1]), f.at(i[k][0], low, i[k][1])], UP + 0.4 * unit(way), [q[k], q[n], i[n], i[k]])
        self.tint(m, base * 0.25, 0.02)
        m.face([f.at(u, y - 0.024, v) for u, v in ((x[0], z[0]), (x[1], z[0]), (x[1], z[1]), (x[0], z[1]))], UP, [(0, 0), (1, 0), (1, 1), (0, 1)])

    def rushes(self, f, x, z, count, y=0.004):
        """Rushes strewn on the floor, trodden into heaps along the benches."""
        r, m = self.r, self.straw
        for _ in range(count):
            u, v, a, long = r.uniform(*x), r.uniform(*z), r.uniform(0, pi), r.uniform(0.18, 0.55)
            m.brush = vec(0.34, 0.26, 0.15) * r.uniform(0.25, 1.1)
            d, w, h = vec(cos(a), 0, sin(a)) * long / 2, vec(-sin(a), 0, cos(a)) * r.uniform(0.0025, 0.005), r.uniform(0.003, 0.03)
            c = vec(u, y + h, v)
            tip = r.uniform(-0.012, 0.02)
            m.face([f.at(*q) for q in (c - d - w, c - d + w, c + d + UP * tip)], UP, [(0, 0)] * 3)
