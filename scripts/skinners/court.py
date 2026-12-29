"""Skinners' Court after `skinners_court_001.png`: the dark way in under the malt-house, a drying loft with galleries on
one side, a tower of rough stone on the other, and between them a covered way with the stair and the hoist.

By the plan of the city: X, Y over the street, Z. In the city that climbs the court falls three metres from end to end.
So every part names the place it goes up with, and what stands on the ground there goes down below its own floor.
"""
import re
from math import atan2, cos, degrees, hypot, pi, radians, sin
from pathlib import Path

import numpy as np

from mason import UP, Frame, Mason, noise, unit, vec
from porch import crate, flaked, straw, washed
from tower import OAK, PALE, STONE
from watch import LIME, RUBBLE, TILE, casement, framing, gable

RUBBLE, LIME, TILE = np.array(RUBBLE) * (0.70, 0.76, 0.86), np.array(LIME) * (0.97, 1.0, 1.08), np.array(TILE) * (0.80, 0.90, 0.95)
WICKER = np.array((0.95, 0.88, 0.80))
# The corners and the arches are of the grey stone of the masons' lodge.
PALE = np.array(PALE) * (0.84, 0.91, 1.03)
# Old oak that has never seen paint: greyer and lighter than at the Bellstand.
OAK = np.array(OAK) * (1.50, 1.58, 1.68)
# The covered way has stood longest in the rain.
GREY = OAK * (0.94, 1.03, 1.15)
# The clay under the lime, and lime that a hundred years of smoke and lye have been at.
CLAY = np.array((0.36, 0.29, 0.22))
OLD = LIME * (1.02, 1.03, 1.10)
# How far down the ground lies at most under what stands on one floor.
DEEP = -1.7
# Jute, over the picture of the sacking.
BARLEY = np.array((0.74, 0.57, 0.39))
# What goes up with this name has the height of the street under every corner of its own.
GROUND = "ground"
# The great piece of joinery, all on one level: the loft, the corner house, the covered way, the stair and the tower.
COURT = (124.0, 122.0)
# The loft is built square to the city and then turned about its corner by the corner house, so that its front looks to
# the way in.
LOFT = dict(x=(121.2, 131.2), z=(125.4, 129.7))
LOFT_TURN = -14.0
CORNER = dict(x=(114.8, 121.2), z=(120.5, 132.0))
TOWER = dict(x=(118.4, 122.6), z=(103.7, 108.4))
DECK, UPPER, EAVES, RISE = 4.0, 6.75, 9.4, 3.0
WAY = dict(x=(118.5, 121.3), eaves=6.25, rise=0.95)
LANDING = dict(x=(121.3, 123.6), z=(114.6, 117.2))
# The long side of the malt-house to the court, from its corner by the lodge, and where one goes in under it.
MALT = (134.590, 125.238, -95.0)
MOUTH = (-6.5, -1.25)
INWARD = 10.0

SOUTH, NORTH, EAST, WEST = 180.0, 0.0, 90.0, -90.0


class Court(Mason):
    """The mason's tools, and a list of what goes up with which place."""

    # `core` is the oak that is always drawn and throws the shadows, and so are the walls and the roofs. `oak` and
    # everything small is drawn close by only.
    TILES = dict(Mason.TILES, lime=3.0, flake=3.0, core=2.0, cloth=1.1, wicker=0.8, flags=5.6, dry=5.6, lit=1.0, ember=1.0)
    ALWAYS = ("core", "rubble", "lime", "tile", "glass", "lit", "glow", "flags", "dry")

    def __init__(self):
        super().__init__(35)
        self.parts = []
        # Flames: where in the plan and how high over the floor of their part, how many lumens, and how far they reach.
        self.lamps = []

    def beam(self, a, b, wide, high, base, up=UP, chip=0.014, m=None, slight=False, **more):
        """A stout timber is one plain piece that is always there."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        if m is None and not slight and max(wide, high) >= 0.155 and np.linalg.norm(b - a) >= 1.15:
            m, chip = self.core, chip if chip >= 0.02 else 0
        super().beam(a, b, wide, high, base, up, chip, m=m, **more)

    def bent(self, points, wide, high, base, up, m=None):
        """A timber that grew bent: one squared piece along some points, with its corners shared from length to length."""
        m = m or self.core
        p = [np.asarray(q, float) for q in points]
        ways = [unit(b - a) for a, b in zip(p, p[1:])]
        rings = []
        for i, q in enumerate(p):
            axis = unit(ways[max(i - 1, 0)] + ways[min(i, len(ways) - 1)])
            across = unit(np.cross(axis, up))
            over = np.cross(across, axis)
            rings.append([q + across * x * wide / 2 + over * y * high / 2 for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))])
        self.tint(m, base, 0.08)
        run = 0.0
        for r0, r1, way_ in zip(rings, rings[1:], ways):
            step = np.linalg.norm(sum(r1) / 4 - sum(r0) / 4)
            for k in range(4):
                a, b, c, d = r0[k], r0[(k + 1) % 4], r1[(k + 1) % 4], r1[k]
                side = np.linalg.norm(b - a)
                m.face([a, b, c, d], (a + b) / 2 - sum(r0) / 4, [(k * 0.2, -run), (k * 0.2 + side, -run), (k * 0.2 + side, -run - step), (k * 0.2, -run - step)])
            run += step
        for ring, way_ in ((rings[0], -ways[0]), (rings[-1], ways[-1])):
            m.face(ring, way_, [(0, 0), (0.15, 0), (0.15, 0.15), (0, 0.15)])

    def slab(self, m, *more, **also):
        super().slab(self.core if m is self.oak else m, *more, **also)

    def wall(self, m, f, u, v, base=(1, 1, 1), holes=(), hole=None, step=0.7, **more):
        super().wall(m, f, u, v, base, holes, hole, max(step, 1.0), **more)

    def part(self, where):
        """What is made from here on goes up with one place of the plan, or with a house by its name."""
        self.parts.append((where, {name: len(b.p) for name, b in self.batches.items()}, len(self.solids)))

    def turned(self, piece, pivot, turn):
        """Make a piece square to the city, and then turn all of it about a place of the plan."""
        first, solids = {name: len(b.p) for name, b in self.batches.items()}, len(self.solids)
        piece(self)
        c, s = cos(radians(turn)), sin(radians(turn))
        m, o = np.array(((c, 0, s), (0, 1, 0), (-s, 0, c))), vec(pivot[0], 0, pivot[1])
        for name, b in self.batches.items():
            for i in range(first[name], len(b.p)):
                b.p[i], b.n[i] = m @ (np.asarray(b.p[i]) - o) + o, m @ np.asarray(b.n[i])
        for i in range(solids, len(self.solids)):
            ring, low, high = self.solids[i]
            self.solids[i] = ([(m @ (vec(q[0], 0, q[-1]) - o) + o)[[0, 2]] for q in ring], low, high)

    def stand(self, x, z, low, high):
        """An upright box that stops a body."""
        self.solids.append(([vec(x[0], z[0]), vec(x[1], z[0]), vec(x[1], z[1]), vec(x[0], z[1])], low, high))


class Flakes:
    """The tools of `flaked`, with another batch for what it makes: it is drawn close by only."""

    def __init__(self, k):
        self.k, self.lime = k, k.flake

    def __getattr__(self, name):
        return getattr(self.k, name)


def facing(x, z, way):
    return Frame(x, z, way)


def stained(seed, dark=0.5):
    """Old lime: patches of other mixtures, damp from below and grey where the smoke goes."""
    def tone(p):
        q = np.stack([p[:, 0] * 0.8 + p[:, 2] * 0.8, p[:, 1], np.full(len(p), float(seed))], 1)
        patch = np.clip(noise(q * (0.45, 0.6, 1), seed) * 3, -1, 1) * 0.10
        return 1.0 + patch - dark * np.clip(noise(q * (0.9, 0.22, 1), seed + 2) * 1.4, 0, 0.7) - 0.12 * np.clip(noise(q * (3.1, 2.0, 1), seed + 4), 0, 1)
    return tone


def lit(k, f, u, v):
    """Somebody has a candle behind half a curtain."""
    k.tint(k.lit, (1.0, 0.9, 0.75), 0)
    k.lit.face([f.at(*p, 0) for p in ((u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1]))], f.z, [(0, 0), (1, 0), (1, 1), (0, 1)], tones=[0.8, 1.2, 0.7, 0.35])


def window(k, f, u, v, cols=2, rows=3, deep=0.17, tone=0.6, shut=False, light=False):
    """A window in a wall of timber and lime: a frame of oak, a sill and small panes in lead."""
    (a, b), (c, d) = u, v
    oak = OAK * tone
    for x in (a - 0.03, b + 0.03):
        k.beam(f.at(x, c - 0.10, -deep / 2 + 0.05), f.at(x, d + 0.10, -deep / 2 + 0.05), 0.14, deep + 0.10, oak, up=f.x, chip=0.006, ends=False, slight=True)
    for y in (c - 0.03, d + 0.03):
        k.beam(f.at(a - 0.10, y, -deep / 2 + 0.06), f.at(b + 0.10, y, -deep / 2 + 0.06), deep + 0.12, 0.13, oak, chip=0, slight=True)
    k.beam(f.at(a - 0.16, c - 0.12, 0.05), f.at(b + 0.16, c - 0.12, 0.05), 0.24, 0.07, oak * 1.1, chip=0, slight=True)
    k.tint(k.glass, (1, 1, 1), 0)
    k.glass.face([f.at(x, y, -deep + 0.03) for x, y in ((a, c), (b, c), (b, d), (a, d))], f.z, [(0, 0), (1, 0), (1, 1), (0, 1)])
    if light:
        lit(k, f.on(z=-deep + 0.04), ((a + b) / 2, b), (c, c + (d - c) * 0.62))
    for i in range(1, cols):
        x = a + (b - a) * i / cols
        k.beam(f.at(x, c, -deep + 0.07), f.at(x, d, -deep + 0.07), 0.055, 0.05, oak * 0.9, up=f.z, chip=0, ends=False, slight=True)
    for j in range(1, rows):
        y = c + (d - c) * j / rows
        k.beam(f.at(a, y, -deep + 0.06), f.at(b, y, -deep + 0.06), 0.035, 0.035, oak * 0.8, up=f.z, chip=0, ends=False, slight=True)
    if shut:
        for s in (-1, 1):
            wide = (b - a) / 2
            x = a - 0.08 - wide / 2 if s < 0 else b + 0.08 + wide / 2
            for i in range(3):
                z = x + wide * ((i + 0.5) / 3 - 0.5)
                k.beam(f.at(z, c - 0.02, 0.06), f.at(z, d + 0.02, 0.06), wide / 3 - 0.012, 0.03, oak * k.r.uniform(0.75, 1.2), up=f.z, chip=0, slight=True)


def lath(k, f, u, v, seed, holes=(), base=OLD, dark=0.35):
    """A wall of old lime. Where it has fallen off is in the picture."""
    k.wall(k.lime, f, u, v, base, holes, step=1.1, wet=0.5, tone=stained(seed, dark))


def stones(k, f, u, v, holes=(), tone=1.0, seed=3):
    """A wall of rough stone."""
    k.wall(k.rubble, f, u, v, RUBBLE * tone, holes, step=0.6, tone=washed(seed, 1.2))


def studs(k, f, u, v, step=1.6, tone=0.55, brace=True, holes=()):
    """The timbers of such a wall, with a brace at either end. No post stands before a window, and no brace goes over one."""
    n = max(2, round((u[1] - u[0]) / step))
    half, middle = (u[1] - u[0]) / 2, (u[0] + u[1]) / 2
    posts = [-half + 0.1 + (2 * half - 0.2) * i / n for i in range(n + 1)]
    g = f.on(x=middle)
    oak = OAK * tone
    for i, x in enumerate(posts):
        for a, b in ((h[0] - middle - 0.20, h[1] - middle + 0.20) for h in holes):
            if a < posts[i] < b:
                posts[i] = min((a, b), key=lambda side: abs(side - x))
    posts = [x for i, x in enumerate(posts) if abs(x) <= half - 0.09 and all(abs(x - y) > 0.24 for y in posts[:i])]
    for x in posts:
        k.beam(g.at(x, v[0], 0.03), g.at(x, v[1], 0.03), 0.19, 0.10, oak * k.r.uniform(0.85, 1.12), up=g.z, chip=0.008)
    for y in (v[0] + 0.10, v[1] - 0.10):
        k.beam(g.at(-half - 0.04, y, 0.05), g.at(half + 0.04, y, 0.05), 0.21, 0.13, oak, up=g.z, chip=0.008)
    if brace:
        for a, b in ((posts[0], posts[1]), (posts[-1], posts[-2])):
            if abs(a - b) < 0.55 or any(h[0] - middle < max(a, b) and h[1] - middle > min(a, b) for h in holes):
                continue
            k.beam(g.at(a, v[0] + 0.2, 0.028), g.at(b, v[1] - 0.2, 0.028), 0.16, 0.09, oak * 0.95, up=g.z, chip=0)


def collars(k, f, half, y, rise, tone=0.85):
    """The two timbers across a gable."""
    for part in (0.42, 0.72):
        x = half * (1 - part)
        k.beam(f.at(-x, y + rise * part, 0.04), f.at(x, y + rise * part, 0.04), 0.18, 0.11, OAK * tone, up=f.z, chip=0.008)


def knee(k, f, x, y, z, out, up, wide=0.15, tone=0.6):
    """A bent brace from a post up to what it carries. `out` goes along X of the frame."""
    p = [(-0.02 * np.sign(out), -up - 0.06), (out * 0.07, -up * 0.80), (out * 0.24, -up * 0.44), (out * 0.54, -up * 0.16), (out * 1.02, 0.02)]
    k.bent([f.at(x + a, y + b, z) for a, b in p], wide, wide * 0.95, OAK * tone, f.z)


def balusters(k, a, b, y, high=1.05, step=0.21, tone=0.62):
    """A rail with uprights from a to b, each as (x, z)."""
    a, b = vec(a[0], y, a[1]), vec(b[0], y, b[1])
    long = np.linalg.norm(b - a)
    oak = OAK * tone
    k.beam(a + UP * 0.10, b + UP * 0.10, 0.09, 0.09, oak, chip=0)
    k.beam(a + UP * high, b + UP * high, 0.13, 0.09, oak * 1.35, chip=0, m=k.core)
    n = max(1, round(long / step))
    for i in range(n + 1):
        p = a + (b - a) * i / n
        k.beam(p + UP * 0.12, p + UP * (high - 0.03), 0.05, 0.05, oak * k.r.uniform(0.8, 1.15), up=unit(b - a), chip=0, ends=False)


def roof(k, a, b, half, eaves, rise, over=0.45, ends=(0.35, 0.35), base=TILE, seed=0):
    """Tiles on a ridge from `a` to `b` in the plan. Old rafters sag, and so does it. Of the rafters one sees the ends."""
    a, b = vec(a[0], 0, a[1]), vec(b[0], 0, b[1])
    x = unit(b - a)
    a, b = a - x * ends[0], b + x * ends[1]
    long, out, slope = np.linalg.norm(b - a), np.cross(UP, x), rise / half
    run = hypot(half + over, slope * (half + over))
    top = UP * (eaves + rise)
    for s in (-1, 1):
        n = out * s * slope + UP
        low = out * s * (half + over) + UP * (eaves - slope * over)
        q = [a + low, b + low, b + top, a + top]
        sag = lambda p: 1 + 0.18 * noise(p * 0.45, 31 + seed) - 0.34 * np.clip(noise(p * vec(0.8, 0.5, 0.8), 33 + seed), 0, 1)
        first, count = len(k.tile.p), max(2, round(long / 1.5))
        k.grid(k.tile, q, n, (count, 4), [(0, 0), (long, 0), (long, -run), (0, -run)], np.array(base), None, sag, 0.06)
        d = UP * 0.10
        # The edge goes up and down with the tiles, or one sees the sky between the two.
        k.tile.brush, k.tile.shift = np.array(base) * 0.55, np.zeros(2)
        edge = [k.tile.p[first + 5 * i] for i in range(count + 1)]
        for i in range(count):
            below = [q[0] + (q[1] - q[0]) * j / count - d for j in (i, i + 1)]
            k.tile.face([edge[i], edge[i + 1], below[1], below[0]], out * s, [(0, 0), (1.5, 0), (1.5, 0.1), (0, 0.1)])
        within = out * s * (half - 0.1) + UP * (eaves + slope * 0.1) - d
        # Under the ends that stand out it goes all the way up to the ridge.
        a_, b_ = a + x * (ends[0] + 0.3 if ends[0] > 0.05 else 0), b - x * (ends[1] + 0.3 if ends[1] > 0.05 else 0)
        k.slab(k.oak, a_ + low - d, b_ + low - d, b_ + within, a_ + within, -n, OAK * 0.4, 6, None)
        for e, way_, far in ((a, 1, ends[0]), (b, -1, ends[1])):
            if far <= 0.05:
                # It ends at a wall that is narrower than the roof: close what stands out beside it.
                inner = out * s * (half - 0.1)
                k.tint(k.core, OAK * 0.45, 0)
                k.core.face([e + low, e + low - d, e + within, e + inner + UP * (eaves + slope * 0.1 + 0.05)], -x * way_, [(0, 0), (0, 0.1), (0.5, 0.4), (0.5, 0.5)])
            if far > 0.05:
                k.slab(k.oak, e + low - d, e + low - d + x * way_ * (far + 0.3), e + top - d + x * way_ * (far + 0.3), e + top - d, -n, OAK * 0.4, 6, None)
        for t in np.arange(0.5, long - 0.3, 0.74):
            p = a + x * t + out * s * half + UP * (eaves - 0.14)
            k.beam(p, p + out * s * (over - 0.06) - UP * slope * (over - 0.06), 0.09, 0.12, OAK * 0.6, chip=0)
        for e, way_, far in ((a, -1, ends[0]), (b, 1, ends[1])):
            if far > 0.05:
                k.beam(e + low - UP * 0.085 - x * way_ * 0.05, e + top - UP * 0.085 - x * way_ * 0.05, 0.05, 0.26, OAK * 0.7, chip=0)
    # The ridge, and close by the edges of its tiles.
    k.pole(a + top - UP * 0.01, b + top - UP * 0.01, 0.13, np.array(base) * 0.9, m=k.tile, n=6, thin=1.0)


def floor(k, x, z, y, along="x", tone=0.75, wide=0.26):
    """Boards on a floor, and the dark underside."""
    oak = OAK * tone
    lo, hi = (z if along == "x" else x)
    for a in np.arange(lo, hi - 0.02, wide):
        b, down = min(a + wide - 0.012, hi), y - 0.035 - k.r.uniform(0, 0.007)
        ends = ((x[0], (a + b) / 2), (x[1], (a + b) / 2)) if along == "x" else (((a + b) / 2, z[0]), ((a + b) / 2, z[1]))
        k.beam(*(vec(p, down, q) for p, q in ends), b - a, 0.07, oak * k.r.uniform(0.75, 1.15), chip=0, slight=True)
    k.slab(k.oak, vec(x[0], y - 0.03, z[0]), vec(x[1], y - 0.03, z[0]), vec(x[1], y - 0.03, z[1]), vec(x[0], y - 0.03, z[1]), UP, oak * 0.8, 4, None)
    k.slab(k.oak, vec(x[0], y - 0.08, z[0]), vec(x[1], y - 0.08, z[0]), vec(x[1], y - 0.08, z[1]), vec(x[0], y - 0.08, z[1]), -UP, oak * 0.55, 2, None)


def joists(k, x, z, y, step=0.75, across="z", tone=0.5, deep=0.2):
    a = x if across == "z" else z
    n = max(1, round((a[1] - a[0]) / step))
    for i in range(n + 1):
        p = a[0] + (a[1] - a[0]) * i / n
        q = (vec(p, y, z[0]), vec(p, y, z[1])) if across == "z" else (vec(x[0], y, p), vec(x[1], y, p))
        k.beam(*q, 0.15, deep, OAK * tone * k.r.uniform(0.85, 1.1), chip=0, slight=True)


def arched(k, f, middle, half, spring, rise, deep=0.5, tone=1.0, door=True):
    """A round doorway in a wall of rough stone: its stones, its sides and a dark door."""
    n = 8
    points = [(-half * cos(pi * i / n), spring + rise * sin(pi * i / n)) for i in range(n + 1)]
    k.voussoirs(f, middle, points, 0.26, 0.04, PALE * 0.62 * tone, m=k.stone, jambs=0.0)
    k.reveal(k.rubble, f, middle, points, DEEP, deep, RUBBLE * 0.6 * tone, floor=False)
    if door:
        # The house behind it is empty, and one would see through it between the boards.
        g, top = f.on(x=middle, z=-deep + 0.02), spring + rise + 0.03
        k.slab(k.core, g.at(-half - 0.03, DEEP, 0), g.at(half + 0.03, DEEP, 0), g.at(half + 0.03, top, 0), g.at(-half - 0.03, top, 0), g.z, OAK * 0.10, 6, None)
        g = f.on(x=middle, z=-deep + 0.06)
        for i in range(4):
            x = -half + half * 2 * (i + 0.5) / 4
            top = spring + rise * (1 - (x / half) ** 2) ** 0.5
            k.beam(g.at(x, DEEP, 0), g.at(x, top, 0), half / 2 - 0.012, 0.05, OAK * 0.32 * k.r.uniform(0.8, 1.15), up=g.z, chip=0)
        for y in (0.5, 1.6):
            k.plain(k.iron, g, (-half + 0.05, half - 0.15), (y, y + 0.06), (0.025, 0.04), (1.4, 1.1, 1.0), skip="b")
    return points


# ---------------------------------------------------------------- the drying loft with its galleries
def loft(k):
    (x0, x1), (z0, z1) = LOFT["x"], LOFT["z"]
    f, back, end = facing(x1, z0, SOUTH), facing(x0, z1, NORTH), facing(x1, z1, EAST)
    long, wide = x1 - x0, z1 - z0
    k.ledges += [(DECK, 0.9), (UPPER, 0.8)]
    # The ground floor stands back behind an arcade of stone posts.
    deep = 2.3
    inner = f.on(z=-deep)
    doors = [(2.1, 0.72, 1.9, 0.85), (6.7, 0.85, 1.55, 0.75)]
    left = 0.0
    for middle, half, spring, rise in doors:
        points = arched(k, inner, middle, half, spring, rise, 0.45)
        k.wall(k.rubble, inner, (left, middle + half + 1.1), (DEEP, DECK - 0.06), RUBBLE * 0.80, hole=(middle, points, DEEP), step=0.6)
        left = middle + half + 1.1
    stones(k, inner, (left, long), (DEEP, DECK - 0.06), tone=0.80)
    # The boards of the gallery end before that wall.
    k.slab(k.oak, vec(x0, DECK - 0.08, z0 + 1.74), vec(x1, DECK - 0.08, z0 + 1.74), vec(x1, DECK - 0.08, z0 + deep + 0.05), vec(x0, DECK - 0.08, z0 + deep + 0.05), -UP, OAK * 0.40, 3, None)
    for e, g in ((0, f.on(turn=90)), (1, f.on(x=long, turn=-90))):
        side = (0, deep) if e == 0 else (-deep, 0)
        stones(k, g.on(z=0.25), side, (DEEP, DECK - 0.06), tone=0.7)
    # The ends of the two walls that close the arcade.
    for u in ((0, 0.25), (long - 0.25, long)):
        stones(k, f, u, (DEEP, DECK - 0.1), tone=0.92)
    posts = [0.25, 3.05, 6.05, long - 0.4]
    for u in posts:
        g = f.on(x=u, z=-0.28)
        for y0, y1, w in ((DEEP, 0.35, 0.34), (0.35, 2.35, 0.26), (2.35, 2.62, 0.33)):
            n = max(1, round((y1 - y0) / 0.45))
            for i in range(n):
                a, b = y0 + (y1 - y0) * i / n, y0 + (y1 - y0) * (i + 1) / n
                k.block(g, (-w, w), (a + 0.004, b - 0.004), (-w, w), PALE * 0.52 * k.r.uniform(0.85, 1.1), chip=0.02, worn=0.12, m=k.fine)
        k.plain(k.fine, g, (-0.24, 0.24), (DEEP, 2.62), (-0.24, 0.24), PALE * 0.30, skip="ud")
        k.beam(g.at(-0.75, 2.76, 0), g.at(0.75, 2.76, 0), 0.30, 0.26, OAK * 0.55)
        p = g.at(0, 0, 0)
        k.stand((p[0] - 0.34, p[0] + 0.34), (p[2] - 0.34, p[2] + 0.34), DEEP, 2.7)
    k.beam(f.at(-0.04, 3.05, -0.28), f.at(long, 3.05, -0.28), 0.32, 0.34, OAK * 0.62, cut=2.6)
    joists(k, (x0 + 0.2, x1 - 0.2), (z0 - 0.75, z0 + deep), 3.38, 0.62, "z", 0.5, 0.26)
    for u, s in ((posts[0], 1), (posts[1], -1), (posts[1], 1), (posts[2], -1), (posts[2], 1), (posts[3], -1)):
        knee(k, f, u + 0.3 * s, 2.92, -0.28, 0.75 * s, 0.75, 0.16, 0.55)
    # The gallery: its floor goes out over the arcade, and the rooms stand back.
    out, room = 0.75, 1.75
    floor(k, (x0, x1), (z0 - out, z0 + room), DECK, "x", 0.72)
    k.beam(f.at(0, DECK - 0.12, out - 0.05), f.at(long, DECK - 0.12, out - 0.05), 0.14, 0.24, OAK * 0.75, cut=3.0)
    hall = f.on(z=-room)
    lights = [(1.0, 2.0), (5.2, 6.4)]
    way = (3.3, 4.2)
    lath(k, hall, (0, long), (DECK, UPPER + 0.06), 21, [(a, b, 5.0, 6.15) for a, b in lights] + [(*way, DECK, 6.05)], OLD * 0.8)
    for a, b in lights:
        window(k, hall, (a, b), (5.0, 6.15), 2, 3)
    k.slab(k.oak, hall.at(way[0] - 0.15, DECK - 0.2, -0.12), hall.at(way[1] + 0.15, DECK - 0.2, -0.12), hall.at(way[1] + 0.15, 6.2, -0.12), hall.at(way[0] - 0.15, 6.2, -0.12), hall.z, OAK * 0.3, 2, None)
    for x in way:
        k.beam(hall.at(x, DECK, 0.02), hall.at(x, 6.1, 0.02), 0.14, 0.16, OAK * 0.6, up=hall.z)
    studs(k, hall, (0, long), (DECK, UPPER - 0.2), 1.9, 0.5, False, [*lights, way])
    top = list(np.linspace(0.12, long - 0.12, 5))
    for i, u in enumerate(top):
        k.beam(f.at(u, DECK, out - 0.14), f.at(u, UPPER - 0.28, out - 0.14), 0.20, 0.20, OAK * 0.68 * k.r.uniform(0.9, 1.1), up=f.z)
        # A carved head, and braces to both sides.
        k.beam(f.at(u, UPPER - 0.62, out - 0.14), f.at(u, UPPER - 0.36, out - 0.14), 0.30, 0.30, OAK * 0.72, up=f.z, chip=0.03)
        for s in (-1, 1):
            if 0 <= i + s < len(top):
                knee(k, f, u + 0.1 * s, UPPER - 0.30, out - 0.14, 0.62 * s, 0.6, 0.13, 0.6)
    k.beam(f.at(-0.1, UPPER - 0.2, out - 0.12), f.at(long + 0.05, UPPER - 0.2, out - 0.12), 0.22, 0.24, OAK * 0.68, cut=3.2)
    p, q = f.at(0.1, 0, out - 0.12), f.at(long - 1.55, 0, out - 0.12)
    balusters(k, (p[0], p[2]), (q[0], q[2]), DECK)
    p, r = f.at(0.06, 0, out - 0.12), f.at(0.06, 0, -room)
    balusters(k, (p[0], p[2]), (r[0], r[2]), DECK)
    # The upper floor, out over the gallery.
    up = f.on(z=out + 0.12)
    joists(k, (x0 + 0.1, x1 - 0.1), (z0 - out - 0.24, z0 + room), UPPER - 0.02, 0.62, "z", 0.62, 0.18)
    k.slab(k.oak, vec(x0, UPPER + 0.06, z0 - out - 0.14), vec(x1, UPPER + 0.06, z0 - out - 0.14), vec(x1, UPPER + 0.06, z0 + room), vec(x0, UPPER + 0.06, z0 + room), -UP, OAK * 0.35, 2, None)
    tall = [(0.95, 1.85), (3.05, 4.15), (5.45, 6.55), (7.75, 8.65)]
    lath(k, up, (0, long), (UPPER, EAVES), 22, [(a, b, 7.35, 8.85) for a, b in tall])
    studs(k, up, (0, long), (UPPER, EAVES), 2.4, 0.85, True, tall)
    for i, (a, b) in enumerate(tall):
        window(k, up, (a, b), (7.35, 8.85), 2, 4, light=i in (0, 2))
    # The end to the malt-house, which one sees first.
    stones(k, end, (0, wide), (DEEP, DECK - 0.1), [(2.9, 3.7, 1.5, 2.45)], 0.92, 5)
    casement(k, end, (2.9, 3.7), (1.5, 2.45), deep=0.20, base=RUBBLE * 0.8, bars=True)
    k.beam(end.at(-0.05, DECK - 0.05, 0.05), end.at(wide + 0.05, DECK - 0.05, 0.05), 0.24, 0.26, OAK * 0.6, up=end.z)
    # Up there the gallery is open to this side too.
    lath(k, end, (0, wide - room), (DECK, UPPER), 23, [(1.1, 2.1, 4.95, 6.2)])
    studs(k, end, (0, wide - room), (DECK, UPPER), 2.1, 0.85, False, [(1.1, 2.1)])
    window(k, end, (1.1, 2.1), (4.95, 6.2), 3, 3)
    high = end.on(x=(out + 0.12) / 2)
    half = (wide + out + 0.12) / 2
    middle = high.on(x=wide / 2)
    lath(k, high, (-(out + 0.12) / 2, wide + (out + 0.12) / 2), (UPPER, EAVES), 24, [(0.7, 1.6, 7.4, 8.7), (3.2, 4.1, 7.4, 8.7)])
    window(k, high, (0.7, 1.6), (7.4, 8.7), 2, 4)
    window(k, high, (3.2, 4.1), (7.4, 8.7), 2, 4)
    gable(k, k.lime, middle, half, EAVES, RISE, OLD * 0.9)
    studs(k, high, (-(out + 0.12) / 2, wide + (out + 0.12) / 2), (UPPER, EAVES), 1.3, 0.85, True, [(0.7, 1.6), (3.2, 4.1)])
    collars(k, middle, half, EAVES, RISE)
    ridge = (z0 - out - 0.12 + z1) / 2
    roof(k, (x0 - 3.0, ridge), (x1, ridge), half, EAVES, RISE, 0.5, (0.0, 0.4), TILE * (1.0, 0.92, 0.88), 5)
    # The back, to the lane behind.
    stones(k, back, (0, long), (DEEP, DECK - 0.1), [(2.0, 2.8, 1.6, 2.5), (6.6, 7.4, 1.6, 2.5)], 0.9, 8)
    for a in (2.0, 6.6):
        casement(k, back, (a, a + 0.8), (1.6, 2.5), base=RUBBLE * 0.8, bars=True)
    rows = [(a, a + 0.95, y, y + 1.2) for a in (1.4, 4.4, 7.3) for y in (4.8, 7.5)]
    lath(k, back, (0, long), (DECK - 0.1, EAVES), 25, rows)
    for a, b, y0, y1 in rows:
        window(k, back, (a, b), (y0, y1), 2, 3, shut=y0 < 6)
    studs(k, back.on(z=-0.012), (0, long), (DECK - 0.1, UPPER), 1.6, 0.6, True, rows)
    studs(k, back, (0, long), (UPPER, EAVES), 1.6, 0.6, True, rows)
    # What stops a body.
    k.stand((x0, x1), (z0 + deep, z1), DEEP, EAVES + 1.4)
    for x in ((x0, x0 + 0.25), (x1 - 0.25, x1)):
        k.stand(x, (z0, z0 + deep), DEEP, DECK - 0.26)
    k.stand((x0, x1), (z0 - out - 0.05, z0 + deep), DECK - 0.26, DECK)
    k.stand((x0, x1), (z0 + room - 0.05, z0 + deep), DECK, EAVES)
    k.stand((x0, x1), (z0 - out - 0.2, z0 + room), UPPER - 0.1, EAVES + 0.6)
    k.stand((x0 + 1.5, x1), (z0 - out + 0.05, z0 - out + 0.2), DECK, DECK + 1.1)
    k.stand((x1 - 0.12, x1 + 0.02), (z0 - out, z0 + room), DECK, DECK + 1.1)


def corner(k):
    """The house on the corner, half of stone, where the covered way comes in."""
    (x0, x1), (z0, z1) = CORNER["x"], CORNER["z"]
    f, west, back, east = facing(x1, z0, SOUTH), facing(x0, z0, WEST), facing(x0, z1, NORTH), facing(x1, LOFT["z"][0] + 0.3, EAST)
    wide, long = x1 - x0, z1 - z0
    high, eaves, rise = 6.9, 10.0, 3.5
    points = arched(k, f, 4.6, 0.62, 1.7, 0.6, 0.4)
    k.wall(k.rubble, f, (3.2, wide), (DEEP, 3.4), RUBBLE * 0.95, hole=(4.6, points, DEEP), step=0.6, tone=washed(11, 1.2))
    stones(k, f, (0, 3.2), (DEEP, 3.4), [(1.0, 1.8, 1.4, 2.3)], 0.95, 11)
    casement(k, f, (1.0, 1.8), (1.4, 2.3), base=RUBBLE * 0.85, bars=True)
    stones(k, f, (0, wide), (3.4, high), [(4.55, 5.55, 4.6, 5.9)], 1.05, 12)
    casement(k, f, (4.55, 5.55), (4.6, 5.9), base=RUBBLE * 0.9)
    for i in range(16):
        y0, y1 = DEEP + (high - DEEP) * i / 16, DEEP + (high - DEEP) * (i + 1) / 16
        for u, s in ((0.0, 1), (wide, -1)):
            far = (0.52, 0.30)[i % 2]
            k.brick(f, tuple(sorted((u - 0.02 * s, u + far * s))), (y0 + 0.01, y1 - 0.01), (-0.25, 0.03), PALE * k.r.uniform(0.50, 0.68))
    sides = [((1.6, 2.5), (4.6, 5.8)), ((5.2, 6.1), (4.6, 5.8)), ((8.9, 9.8), (4.6, 5.8)), ((3.4, 4.2), (1.5, 2.4)), ((7.4, 8.2), (1.5, 2.4))]
    stones(k, west, (0, long), (DEEP, high), [(*u, *v) for u, v in sides], 1.0, 13)
    for u, v in sides:
        casement(k, west, u, v, base=RUBBLE * 0.9, bars=v[0] < 3)
    stones(k, back, (0, wide), (DEEP, high), [(2.6, 3.6, 4.6, 5.8)], 0.95, 14)
    casement(k, back, (2.6, 3.6), (4.6, 5.8), base=RUBBLE * 0.9)
    # What one sees from the way in: a door and a window on the ground, and over the gangway a door and a lit room.
    face = LOFT["z"][0] + 0.3 - z0
    points = arched(k, east, 1.55, 0.58, 1.65, 0.55, 0.4)
    k.wall(k.rubble, east, (0, 2.7), (DEEP, DECK - 0.2), RUBBLE * 0.95, hole=(1.55, points, DEEP), step=0.6, tone=washed(15, 1.2))
    stones(k, east, (2.7, face), (DEEP, DECK - 0.2), [(3.5, 4.3, 1.4, 2.3)], 0.95, 15)
    casement(k, east, (3.5, 4.3), (1.4, 2.3), base=RUBBLE * 0.85, bars=True)
    stones(k, east, (0, face), (DECK - 0.2, high), [(3.2, 4.3, 4.75, 6.05), (1.2, 2.05, DECK, 5.95)], 1.05, 16)
    # The loft is turned, and leaves this wall bare at the end of its gallery and behind its back.
    stones(k, east, (-3.75, 0), (DECK - 0.2, high), tone=1.0, seed=17)
    stones(k, east, (-(z1 - LOFT["z"][0] - 0.3), -3.7), (DEEP, high), tone=1.0, seed=18)
    casement(k, east, (3.2, 4.3), (4.75, 6.05), base=RUBBLE * 0.9)
    lit(k, east.on(z=-0.30), (3.76, 4.28), (4.77, 5.5))
    k.slab(k.oak, east.at(1.05, DECK - 0.2, -0.12), east.at(2.2, DECK - 0.2, -0.12), east.at(2.2, 6.1, -0.12), east.at(1.05, 6.1, -0.12), east.z, OAK * 0.36, 2, None)
    for x in (1.16, 2.09):
        k.beam(east.at(x, DECK, 0.02), east.at(x, 6.05, 0.02), 0.15, 0.16, OAK * 0.7, up=east.z)
    for i in range(16):
        y0, y1 = DEEP + (high - DEEP) * i / 16, DEEP + (high - DEEP) * (i + 1) / 16
        k.brick(east, (face - (0.30, 0.52)[i % 2], face + 0.02), (y0 + 0.01, y1 - 0.01), (-0.25, 0.03), PALE * k.r.uniform(0.50, 0.68))
    # The upper floor of timber leans out on every side.
    over = 0.32
    for g, w, seed, holes in ((f.on(z=over), wide, 31, [(1.1, 2.1, 7.7, 9.1), (4.1, 5.1, 7.7, 9.1)]), (west.on(z=over), long, 32, [(1.5, 2.5, 7.7, 9.1), (5.1, 6.1, 7.7, 9.1), (8.8, 9.8, 7.7, 9.1)]),
                              (back.on(z=over), wide, 33, [(2.6, 3.6, 7.7, 9.1)]), (facing(x1, z1, EAST).on(z=over), long, 34, [(8.4, 9.2, 7.65, 9.05), (9.7, 10.7, 7.65, 9.05)])):
        lath(k, g, (-over, w + over), (high, eaves), seed, holes, OLD)
        studs(k, g, (-over, w + over), (high, eaves), 1.9, 0.85, True, holes)
        for a, b, c, d in holes:
            window(k, g, (a, b), (c, d), 2, 4, shut=seed == 32, light=seed == 34 and a > 9)
        for u in np.arange(0.2, w, 0.62):
            k.beam(g.at(u, high - 0.11, -over - 0.05), g.at(u, high - 0.11, 0.06), 0.15, 0.18, OAK * 0.55, chip=0.006)
        # The corners belong to the two gables.
        side = over if seed in (31, 33) else 0
        k.slab(k.oak, g.at(-side, high, -over), g.at(w + side, high, -over), g.at(w + side, high, 0), g.at(-side, high, 0), -UP, OAK * 0.35, 2, None)
    middle = (x0 + x1) / 2
    half = wide / 2 + over
    for g in (facing(middle, z0 - over, SOUTH), facing(middle, z1 + over, NORTH)):
        gable(k, k.lime, g, half, eaves, rise, OLD * 0.95)
        collars(k, g, half, eaves, rise)
        for u in (0.0,):
            k.beam(g.at(u, eaves, 0.03), g.at(u, eaves + rise * (1 - abs(u) / half) - 0.2, 0.03), 0.17, 0.09, OAK * 0.55, up=g.z, chip=0)
    roof(k, (middle, z0 - over), (middle, z1 + over), half, eaves, rise, 0.45, (0.42, 0.42), TILE * (0.95, 0.88, 0.85), 8)
    k.stand((x0, x1), (z0, z1), DEEP, eaves + 1.6)


def tower(k):
    """The stack of rough stone that holds up the far end of the covered way, with a loft of boards on its head."""
    (x0, x1), (z0, z1) = TOWER["x"], TOWER["z"]
    high, eaves, rise = 8.1, 10.0, 2.3
    k.ledges.append((high, 1.5))
    sides = dict(east=(facing(x1, z1, EAST), z1 - z0), north=(facing(x0, z1, NORTH), x1 - x0), west=(facing(x0, z0, WEST), z1 - z0), south=(facing(x1, z0, SOUTH), x1 - x0))
    open_ = dict(east=[(1.0, 1.8, 1.7, 2.8)], north=[(0.75, 2.35, DECK, 6.0)], west=[(1.6, 2.4, 5.0, 6.2)], south=[(1.6, 2.4, 5.0, 6.2)])
    for name, (f, wide) in sides.items():
        stones(k, f, (0, wide), (DEEP, high), open_[name], 0.98, 41)
        for a, b, c, d in open_[name]:
            if name == "north":
                k.slab(k.oak, f.at(a, c, -0.9), f.at(b, c, -0.9), f.at(b, d, -0.9), f.at(a, d, -0.9), f.z, OAK * 0.12, 3, None)
                k.reveal(k.rubble, f, (a + b) / 2, [(-(b - a) / 2, d), ((b - a) / 2, d)], c, 0.9, RUBBLE * 0.5)
            else:
                casement(k, f, (a, b), (c, d), base=RUBBLE * 0.85, bars=c < 3)
        for i in range(20):
            y0, y1 = DEEP + (high - DEEP) * i / 20, DEEP + (high - DEEP) * (i + 1) / 20
            far = (0.55, 0.32)[i % 2]
            k.brick(f, (-0.02, far), (y0 + 0.01, y1 - 0.01), (-0.2, 0.03), PALE * k.r.uniform(0.46, 0.66))
            k.brick(f, (wide - (0.87 - far), wide + 0.02), (y0 + 0.01, y1 - 0.01), (-0.2, 0.03), PALE * k.r.uniform(0.46, 0.66))
        g = f.on(z=0.28)
        for u in np.arange(0.25, wide, 0.72):
            k.beam(g.at(u, high - 0.02, -0.5), g.at(u, high - 0.02, 0.08), 0.17, 0.2, OAK * 0.6)
        side = 0.28 if name in ("north", "south") else -0.53
        k.slab(k.oak, g.at(-side, high + 0.05, -0.8), g.at(wide + side, high + 0.05, -0.8), g.at(wide + side, high + 0.05, 0.05), g.at(-side, high + 0.05, 0.05), -UP, OAK * 0.35, 4, None)
        k.slab(k.oak, g.at(-0.28, high + 0.08, -0.03), g.at(wide + 0.28, high + 0.08, -0.03), g.at(wide + 0.28, eaves, -0.03), g.at(-0.28, eaves, -0.03), g.z, OAK * 0.5, 4, None)
        count = int((wide + 0.56) / 0.24)
        for i in range(count):
            u = -0.28 + (wide + 0.56) * (i + 0.5) / count
            k.beam(g.at(u, high + 0.08, 0), g.at(u, eaves, 0), (wide + 0.56) / count - 0.014, 0.05, OAK * k.r.uniform(0.42, 0.72), up=g.z, chip=0, ends=False, slight=True)
        k.beam(g.at(-0.3, high + 0.12, 0.05), g.at(wide + 0.3, high + 0.12, 0.05), 0.18, 0.14, OAK * 0.65, up=g.z)
        k.beam(g.at(-0.3, eaves - 0.1, 0.05), g.at(wide + 0.3, eaves - 0.1, 0.05), 0.18, 0.14, OAK * 0.65, up=g.z)
    middle, half = (x0 + x1) / 2, (x1 - x0) / 2 + 0.28
    for g in (facing(middle, z0 - 0.28, SOUTH), facing(middle, z1 + 0.28, NORTH)):
        gable(k, k.core, g, half, eaves, rise, OAK * 0.5)
        k.beam(g.at(-half * 0.55, eaves + rise * 0.42, 0.04), g.at(half * 0.55, eaves + rise * 0.42, 0.04), 0.16, 0.1, OAK * 0.6, up=g.z)
    roof(k, (middle, z0 - 0.28), (middle, z1 + 0.28), half, eaves, rise, 0.42, (0.35, 0.35), TILE * (0.9, 0.85, 0.85), 12)
    # A bay of boards, as big as somebody who looks out.
    f, _ = sides["east"]
    g = f.on(x=3.0, z=0.62)
    for a, b, h in ((-0.68, 0.68, g), ):
        window(k, h, (-0.45, 0.45), (5.15, 6.25), 2, 3, 0.12)
        for y0, y1 in ((4.35, 5.0), (6.36, 6.68)):
            for i in range(6):
                u = a + (b - a) * (i + 0.5) / 6
                k.beam(h.at(u, y0, 0), h.at(u, y1, 0), (b - a) / 6 - 0.01, 0.04, OAK * k.r.uniform(0.5, 0.75), up=h.z, chip=0)
        for u in (-0.6, 0.6):
            k.beam(h.at(u, 4.35, 0.0), h.at(u, 6.6, 0.0), 0.16, 0.08, OAK * 0.62, up=h.z, chip=0)
    for s in (-1, 1):
        for i in range(3):
            z = -0.62 + 0.62 * (i + 0.5) / 3
            k.beam(g.at(s * 0.68, 4.35, z), g.at(s * 0.68, 6.6, z), 0.03, 0.2, OAK * k.r.uniform(0.45, 0.7), up=g.z, chip=0)
        k.beam(g.at(s * 0.55, 3.55, -0.6), g.at(s * 0.55, 4.35, -0.06), 0.13, 0.13, OAK * 0.6)
    k.slab(k.oak, g.at(-0.68, 4.36, -0.62), g.at(0.68, 4.36, -0.62), g.at(0.68, 4.36, 0), g.at(-0.68, 4.36, 0), -UP, OAK * 0.35, 2, None)
    for s in (-1, 1):
        k.tint(k.core, OAK * 0.5, 0)
        k.core.face([g.at(s * 0.69, 6.55, 0.02), g.at(s * 0.69, 6.55, -0.62), g.at(s * 0.69, 7.06, -0.62), g.at(s * 0.69, 6.66, 0.02)], g.x * s, [(0, 0), (0.6, 0), (0.6, -0.5), (0, -0.1)])
    q = [g.at(-0.85, 6.55, 0.2), g.at(0.85, 6.55, 0.2), g.at(0.85, 7.1, -0.62), g.at(-0.85, 7.1, -0.62)]
    k.grid(k.tile, q, g.way(0, 0.82, 0.55), (2, 2), [(0, 0), (1.7, 0), (1.7, -1), (0, -1)], TILE * 0.9, None)
    k.slab(k.oak, *(v - UP * 0.05 for v in q), g.way(0, -1, 0), OAK * 0.4, 2, None)
    k.stand((x0, x1), (z0, z1), DEEP, eaves + 1.2)
    k.stand((x1, x1 + 0.66), (z1 - 3.7, z1 - 2.3), 3.6, 7.1)


def way(k):
    """The covered way over the court, closed with boards."""
    (x0, x1), z0, z1 = WAY["x"], TOWER["z"][1], CORNER["z"][0]
    middle, eaves = (x0 + x1) / 2, WAY["eaves"]
    for x in (x0 + 0.17, x1 - 0.17):
        k.beam(vec(x, DECK - 0.14, z0 - 0.3), vec(x, DECK - 0.14, z1 + 0.3), 0.28, 0.26, GREY * 0.58, cut=3.0)
    joists(k, (x0 - 0.08, x1 + 0.08), (z0 + 0.3, z1 - 0.3), DECK - 0.09, 0.8, "x", 0.5, 0.14)
    k.slab(k.oak, vec(x0, DECK - 0.03, z0), vec(x1, DECK - 0.03, z0), vec(x1, DECK - 0.03, z1), vec(x0, DECK - 0.03, z1), -UP, GREY * 0.32, 2, None)
    for turn, x, holes in ((EAST, x1, ((114.8, 116.1, DECK, 5.95), (118.2, 119.1, 5.0, 5.7), (110.4, 111.3, 5.0, 5.7))),
                           (WEST, x0, ((110.4, 111.3, 5.0, 5.7), (114.2, 115.1, 5.0, 5.7), (118.0, 118.9, 5.0, 5.7)))):
        f = facing(x, 0, turn)
        s = -1 if turn == EAST else 1
        cuts = sorted({z0, z1, *(e for h in holes for e in h[:2])})
        for a, b in zip(cuts, cuts[1:]):
            hole = next((h for h in holes if h[0] < (a + b) / 2 < h[1]), None)
            for c, d in ((DECK - 0.2, eaves),) if hole is None else ((DECK - 0.2, hole[2]), (hole[3], eaves)):
                if d - c > 0.25:
                    k.slab(k.oak, f.at(s * a, c, -0.02), f.at(s * b, c, -0.02), f.at(s * b, d, -0.02), f.at(s * a, d, -0.02), f.z, GREY * 0.5, 4, None)
        n = round((z1 - z0) / 0.235)
        for i in range(n):
            z = z0 + (z1 - z0) * (i + 0.5) / n
            hole = next((h for h in holes if h[0] < z < h[1]), None)
            for a, b in ((DECK - 0.22, eaves + 0.05),) if hole is None else ((DECK - 0.22, hole[2]), (hole[3], eaves + 0.05)):
                if b - a > 0.25:
                    k.beam(f.at(s * z, a - k.r.uniform(0, 0.05), 0.02), f.at(s * z, b, 0.02), (z1 - z0) / n - 0.012, 0.045, GREY * k.r.uniform(0.40, 0.72), up=f.z, chip=0, slight=True)
        for y, w in ((DECK - 0.05, 0.2), (5.05, 0.11), (eaves - 0.08, 0.2)):
            k.beam(f.at(s * (z0 - 0.1), y, 0.08), f.at(s * (z1 + 0.1), y, 0.08), w, 0.1, GREY * 0.62, up=f.z, cut=3.0)
        for z in np.arange(z0 + 0.2, z1, 2.28):
            k.beam(f.at(s * z, DECK - 0.2, 0.06), f.at(s * z, eaves, 0.06), 0.18, 0.12, GREY * 0.62, up=f.z)
        for a, b, c, d in holes:
            # Larger than the opening, for one sees them from the side too.
            a, b, c, d = a - 0.12, b + 0.12, c - 0.12, d + 0.12
            k.slab(k.oak, f.at(s * a, c, -0.035), f.at(s * b, c, -0.035), f.at(s * b, d, -0.035), f.at(s * a, d, -0.035), f.z, GREY * 0.10, 2, None)
    roof(k, (middle, z0), (middle, z1), (x1 - x0) / 2, eaves, WAY["rise"], 0.42, (0.0, 0.0), TILE * (0.92, 0.86, 0.84), 15)
    # Struts from the stone at either end, and from the frame under the landing.
    for x in (x0 + 0.17, x1 - 0.17):
        for z, s in ((z0, 1), (z1, -1)):
            k.beam(vec(x, 2.35, z), vec(x, DECK - 0.24, z + s * 1.7), 0.2, 0.22, GREY * 0.55)
        for z, s in ((LANDING["z"][0] + 0.15, -1), (LANDING["z"][1] - 0.15, 1)):
            k.beam(vec(x, DEEP, z), vec(x, DECK - 0.26, z), 0.26, 0.26, GREY * 0.55 * k.r.uniform(0.9, 1.1), up=vec(1, 0, 0))
            k.beam(vec(x, 2.5, z), vec(x, DECK - 0.26, z + s * (1.3 if s < 0 else 1.9)), 0.17, 0.19, GREY * 0.55)
            k.stand((x - 0.14, x + 0.14), (z - 0.14, z + 0.14), DEEP, DECK - 0.26)
        a, b = LANDING["z"][0] + 0.15, LANDING["z"][1] - 0.15
        k.beam(vec(x, 0.5, a), vec(x, 3.2, b), 0.09, 0.17, GREY * 0.5, chip=0)
        k.beam(vec(x + 0.03, 0.5, b), vec(x + 0.03, 3.2, a), 0.09, 0.17, GREY * 0.5, chip=0)
    k.stand((x0, x1), (z0, z1), DECK - 0.27, DECK)
    for x in (x0, x1):
        k.stand((x - 0.06, x + 0.06), (z0, LANDING["z"][0] + 0.2) if x == x1 else (z0, z1), DECK, eaves)
    k.stand((x1 - 0.06, x1 + 0.06), (LANDING["z"][0] + 1.5, z1), DECK, eaves)
    k.stand((x0 - 0.3, x1 + 0.3), (z0, z1), eaves, eaves + 0.9)


def stair(k):
    """Up from the court to the landing by the covered way, and on along it to the gallery of the loft."""
    (x0, x1), (z0, z1) = LANDING["x"], LANDING["z"]
    floor(k, (x0, x1), (z0, z1), DECK, "x", 0.8)
    joists(k, (x0, x1), (z0 + 0.1, z1 - 0.1), DECK - 0.17, 0.8, "x", 0.55, 0.2)
    for x in (x0 + 0.2, x1 - 0.12):
        k.beam(vec(x, DECK - 0.38, z0 - 0.1), vec(x, DECK - 0.38, z1 + 0.1), 0.17, 0.24, OAK * 0.6)
    for z in (z0 + 0.12, z1 - 0.12):
        x = x1 - 0.12
        k.beam(vec(x, DEEP, z), vec(x, DECK + 1.15, z), 0.2, 0.2, OAK * 0.62, up=vec(1, 0, 0))
        k.stand((x - 0.12, x + 0.12), (z - 0.12, z + 0.12), DEEP, DECK)
        k.beam(vec(x, 2.7, z), vec(x - 1.0, DECK - 0.3, z), 0.13, 0.15, OAK * 0.55)
    k.beam(vec(x1 + 0.01, DECK - 0.10, z0), vec(x1 + 0.01, DECK - 0.10, z1), 0.04, 0.16, OAK * 0.6, chip=0)
    # From the landing a gangway goes along the boards of the covered way.
    end, wide = LOFT["z"][0] - 0.75, 1.15
    floor(k, (x0 + 0.05, x0 + wide), (z1, end), DECK, "z", 0.75, 0.28)
    for z in np.arange(z1 + 0.5, end, 1.45):
        k.beam(vec(x0 - 0.1, DECK - 0.17, z), vec(x0 + wide + 0.08, DECK - 0.17, z), 0.14, 0.18, OAK * 0.55)
        k.beam(vec(x0 + 0.03, DECK - 1.0, z), vec(x0 + wide - 0.15, DECK - 0.26, z), 0.11, 0.13, OAK * 0.55)
    k.beam(vec(x0 + wide, DECK - 0.12, z1), vec(x0 + wide, DECK - 0.12, end), 0.1, 0.2, OAK * 0.68, cut=2.8)
    balusters(k, (x0 + wide - 0.06, z1), (x0 + wide - 0.06, end), DECK)
    balusters(k, (x1 - 0.12, z1 - 0.1), (x0 + wide - 0.06, z1 - 0.1), DECK)
    balusters(k, (x0 + 0.05, z0 + 0.1), (x1 - 0.1, z0 + 0.1), DECK)
    # The flight. It goes on below the ground, for that lies lower in the other city.
    go, up, a, b = 0.25, 0.21, z0 + 0.1, z0 + 1.65
    count = 19 + 5
    for i in range(count):
        x, y = x1 + go * i, DECK - up * (i + 1)
        k.beam(vec(x + go / 2, y - 0.03, a - 0.04), vec(x + go / 2, y - 0.03, b + 0.04), go + 0.05, 0.06, OAK * 0.95 * k.r.uniform(0.75, 1.15), chip=0, m=k.core)
        k.stand((x, x + go), (a, b), y - 0.2, y)
    last = x1 + go * count
    for z in (a, b):
        k.beam(vec(x1 - 0.1, DECK - 0.30, z), vec(last, DECK - up * count - 0.24, z), 0.09, 0.32, OAK * 0.62, chip=0.006, cut=2.6)
        foot = x1 + go * 18.4
        posts = np.linspace(x1 + 0.05, foot, 5)
        for x in posts:
            y = DECK - up * (x - x1) / go
            k.beam(vec(x, y - 0.35, z), vec(x, y + 1.02, z), 0.10, 0.10, OAK * 0.65, up=vec(1, 0, 0), chip=0.004)
        for h, w in ((1.0, 0.10), (0.52, 0.07)):
            k.beam(vec(x1 - 0.05, DECK + h, z), vec(foot + 0.1, DECK - up * (foot - x1) / go + h, z), 0.08, w, OAK * (0.95 if h == 1.0 else 0.65), chip=0.004)
        for i in range(6):
            x = x1 + (foot - x1) * i / 6
            y = DECK - up * (x - x1) / go
            k.stand((x, x + (foot - x1) / 6), (z - 0.05, z + 0.05), y - 0.45, y + 0.95)
    k.stand((x0, x1), (z0, z1), DECK - 0.27, DECK)
    k.stand((x0, x0 + wide), (z1, end), DECK - 0.27, DECK)
    k.stand((x0 + wide - 0.12, x0 + wide), (z1 - 0.15, end), DECK, DECK + 1.1)
    k.stand((x0 + wide, x1), (z1 - 0.16, z1 - 0.04), DECK, DECK + 1.1)
    k.stand((x0, x1), (z0 + 0.04, z0 + 0.16), DECK, DECK + 1.1)
    # The hoist: a post on the corner of the landing, a long arm and the bucket.
    x, z = x1 - 0.12, z1 - 0.12
    top = 7.35
    k.beam(vec(x, DECK, z), vec(x, top + 0.25, z), 0.22, 0.22, OAK * 0.66, up=vec(1, 0, 0))
    d = unit(vec(0.80, 0, 0.60))
    near, far = vec(x, top, z) - d * 0.9, vec(x, top, z) + d * 2.5
    k.beam(near, far, 0.19, 0.22, OAK * 0.7)
    for s, r in ((1, 1.35), (-1, 0.75)):
        k.beam(vec(x, top - 1.25, z), vec(x, top - 0.1, z) + d * s * r, 0.13, 0.15, OAK * 0.62)
    side = np.cross(d, UP)
    g = Frame(*(far - d * 0.25)[[0, 2]], degrees(atan2(-d[2], d[0])), top - 0.12)
    k.pulley(g, 0.16)
    hang = 5.15
    k.rope([g.at(0.15, -0.25, 0), g.at(0.15, hang - g.o[1], 0)], 0.016)
    k.rope([g.at(-0.15, -0.25, 0), vec(x, DECK + 1.0, z) + side * 0.14], 0.016)
    b = Frame(*g.at(0.15, 0, 0)[[0, 2]], 0, hang - 0.62)
    k.barrel(b, 0.24, 0.36, OAK * 0.9, n=10, solid=False)
    # One sees it from below.
    k.lathe(k.oak, b, [(0.0, 0.01), (0.223, 0.01)], 10)
    k.pole(b.at(-0.23, 0.33, 0), b.at(0, 0.62, 0), 0.012, (1.3, 1.1, 1.0), k.iron, 5, 1.0)
    k.pole(b.at(0.23, 0.33, 0), b.at(0, 0.62, 0), 0.012, (1.3, 1.1, 1.0), k.iron, 5, 1.0)


# ---------------------------------------------------------------- the way in under the malt-house
def mouth(k):
    f = Frame(*MALT)
    u0, u1 = MOUTH
    roof = 3.62
    k.ledges.append((roof, 1.3))
    # Both sides of the way: rough stone, and what is left of the lime on it.
    for g, along, seed in ((f.on(x=u0, turn=90), (0.0, INWARD), 51), (f.on(x=u1, turn=-90), (-INWARD, 0.0), 57)):
        stones(k, g, along, (DEEP, roof), [(3.6, 4.5, 1.25, 2.05)] if seed == 51 else [], 0.78, seed)
        flaked(Flakes(k), g, along, (0.55, roof - 0.02), lambda u, v: 0.02 + 0.16 * (v - 1.6), LIME * (0.60, 0.53, 0.48), seed, 0.17)
        if seed == 51:
            h = g.on(z=-0.32)
            k.slab(k.rubble, h.at(3.6, 1.25, 0), h.at(4.5, 1.25, 0), h.at(4.5, 2.05, 0), h.at(3.6, 2.05, 0), h.z, RUBBLE * 0.35, 1, None)
            k.reveal(k.rubble, g, 4.05, [(-0.45, 2.05), (0.45, 2.05)], 1.25, 0.32, RUBBLE * 0.6)
    # The stores beside it. What one sees of them from the court is one wall, and one to the wagons.
    store = u0 - 4.2
    stones(k, f, (store, u0), (DEEP, roof), [(u0 - 2.5, u0 - 1.7, 1.5, 2.3)], 0.9, 61)
    casement(k, f, (u0 - 2.5, u0 - 1.7), (1.5, 2.3), base=RUBBLE * 0.8, bars=True)
    g = f.on(x=store, turn=-90)
    doors = [(-3.6, -2.0), (-7.8, -6.2)]
    stones(k, g, (-INWARD, 0), (DEEP, roof), [(a, b, DEEP, 2.5) for a, b in doors], 0.85, 62)
    for a, b in doors:
        k.slab(k.oak, g.at(a, DEEP, -0.12), g.at(b, DEEP, -0.12), g.at(b, 2.5, -0.12), g.at(a, 2.5, -0.12), g.z, OAK * 0.45, 4, None)
        k.reveal(k.rubble, g, (a + b) / 2, [((a - b) / 2, 2.5), ((b - a) / 2, 2.5)], DEEP, 0.13, RUBBLE * 0.5, floor=False)
        k.beam(g.at(a - 0.2, 2.6, 0.0), g.at(b + 0.2, 2.6, 0.0), 0.24, 0.2, OAK * 0.6, up=g.z)
    back = f.on(z=-INWARD, turn=180)
    stones(k, back, (-u0 - 0.05, -store), (DEEP, roof), (), 0.8, 63)
    stones(k, f, (u1, 0.02), (DEEP, roof), (), 0.9, 64)
    stones(k, back, (-0.02, -u1 + 0.05), (DEEP, roof), (), 0.8, 65)
    far = f.on(x=0.0, turn=90)
    stones(k, far.on(z=0.02), (0.0, INWARD), (DEEP, 3.78), (), 0.8, 66)
    # The posts and the lintel that frame the court.
    for u, s in ((u0, 1), (u1, -1)):
        k.beam(f.at(u + 0.17 * s, DEEP, 0.10), f.at(u + 0.17 * s, 3.2, 0.10), 0.34, 0.34, OAK * 0.42, up=f.z, chip=0.02)
        knee(k, f, u + 0.34 * s, 3.14, 0.10, 1.0 * s, 1.0, 0.24, 0.42)
        k.stand(*sided(f, (u, u + 0.34 * s), (-0.07, 0.27)), DEEP, 3.1)
    k.beam(f.at(u0 - 0.4, 3.36, 0.10), f.at(u1 + 0.4, 3.36, 0.10), 0.40, 0.36, OAK * 0.42, up=f.z, chip=0.025, cut=3.0)
    k.beam(f.at(store, 3.70, 0.05), f.at(0.0, 3.70, 0.05), 0.36, 0.24, OAK * 0.5, up=f.z, cut=3.0)
    # More beams than the malt-house shows, for the floor over it bears wet grain.
    for z in (-1.7, -3.9, -6.1, -8.3):
        k.beam(f.at(u0, 3.42, z), f.at(u1, 3.42, z), 0.30, 0.34, OAK * 0.38 * k.r.uniform(0.9, 1.1), chip=0.02, cut=2.8)
        for u, s in ((u0, 1), (u1, -1)):
            knee(k, f, u, 3.3, z, 0.8 * s, 0.8, 0.18, 0.36)
    x, z = [f.at(u, 0, w)[[0, 2]] for u in (store, u0) for w in (-INWARD, 0.0)], None
    k.solids.append(([f.at(u, 0, w)[[0, 2]] for u, w in ((store, 0.0), (u0, 0.0), (u0, -INWARD), (store, -INWARD))], DEEP, roof))
    k.solids.append(([f.at(u, 0, w)[[0, 2]] for u, w in ((u1, 0.0), (0.0, 0.0), (0.0, -INWARD), (u1, -INWARD))], DEEP, roof))
    # A lantern on an arm, ropes on pegs, and hides hung up to drip.
    south, north = f.on(x=u0, turn=90), f.on(x=u1, turn=-90)
    k.beam(south.at(0.62, 2.75, 0.0), south.at(0.62, 2.75, 0.52), 0.05, 0.06, (1.4, 1.1, 1.0), chip=0, m=k.iron)
    k.beam(south.at(0.62, 2.35, 0.0), south.at(0.62, 2.72, 0.38), 0.03, 0.03, (1.4, 1.1, 1.0), chip=0, m=k.iron)
    p = south.at(0.62, 0, 0.47)
    k.lantern(Frame(p[0], p[2], 20, 2.74), 0.20)
    k.lamps.append(((p[0], 2.28, p[2]), 700000, 10.0))
    for j in range(3):
        r = 0.20 + 0.022 * j
        k.rope([south.at(3.0 + r * cos(a), 2.05 - 0.28 + r * 1.3 * sin(a), 0.07 + 0.014 * (j % 2)) for a in np.linspace(0, 2 * pi, 12)], 0.016, n=4)
    k.beam(south.at(3.0, 2.1, 0), south.at(3.0, 2.14, 0.2), 0.045, 0.045, OAK * 0.6, chip=0)
    for i, (u, wide, colour) in enumerate(((-2.32, 0.82, (0.50, 0.38, 0.27)), (-3.12, 0.74, (0.36, 0.25, 0.18)))):
        hide(k, north.on(x=u, y=2.90, z=0.15 + 0.02 * i), wide, 1.45, colour, 71 + i, hung=True)
    for u in (-3.5, -2.0):
        k.beam(north.at(u, 2.78, 0), north.at(u, 2.78, 0.16), 0.045, 0.045, OAK * 0.5, chip=0)
    k.beam(north.at(-3.6, 2.78, 0.12), north.at(-1.9, 2.78, 0.12), 0.05, 0.06, OAK * 0.55, chip=0)
    for i in range(6):
        u = -4.5 - 0.16 * i
        k.beam(north.at(u, DEEP, 0.42), north.at(u + k.r.uniform(-0.2, 0.2), k.r.uniform(2.2, 3.0), 0.05), 0.07, 0.07, OAK * k.r.uniform(0.4, 0.7), chip=0)


def sided(f, u, w):
    """The box round a piece of a frame, in the plan."""
    p = [f.at(a, 0, b) for a in u for b in w]
    return (min(q[0] for q in p), max(q[0] for q in p)), (min(q[2] for q in p), max(q[2] for q in p))


def malting(k):
    """The long blank side of the malt-house over the court: louvres for the malting floors."""
    f = Frame(*MALT).on(z=0.13)
    oak = OAK * 0.5
    for y, high in ((5.0, 1.25), (8.3, 1.15)):
        for i, u in enumerate(np.arange(-1.9, -43.5, -2.35)):
            if y > 6 and i in (3, 4, 5, 6):
                continue
            a, b = u - 0.72, u + 0.72
            k.slab(k.oak, f.at(a, y, 0.01), f.at(b, y, 0.01), f.at(b, y + high, 0.01), f.at(a, y + high, 0.01), f.z, OAK * 0.12, 2, None)
            for x in (a, b):
                k.beam(f.at(x, y - 0.08, 0.05), f.at(x, y + high + 0.08, 0.05), 0.12, 0.10, oak, up=f.z, chip=0, ends=False)
            for v in (y - 0.04, y + high + 0.04):
                k.beam(f.at(a - 0.12, v, 0.06), f.at(b + 0.12, v, 0.06), 0.12, 0.13, oak * 1.1, up=f.z, chip=0)
            for j in range(5):
                v, w = y + high * (j + 0.5) / 5, 0.075
                k.oak.brush = oak * k.r.uniform(0.7, 1.25)
                k.oak.face([f.at(a + 0.05, v - w, 0.10), f.at(b - 0.05, v - w, 0.10), f.at(b - 0.05, v + w, 0.02), f.at(a + 0.05, v + w, 0.02)], f.way(0, 0.5, 0.86), [(0, 0), (0, 1.3), (0.15, 1.3), (0.15, 0)])


# ---------------------------------------------------------------- the work
def hide(k, f, wide, high, base, seed, hung=False):
    """A hide, seen from both sides. It has the shape of its beast, neck up: the legs reach out at the corners, the edge is
    dark and curls, and the scraping has left it in patches."""
    r = np.random.default_rng(seed)
    n, rings = 20, 3
    # How far it reaches each way round, with a neck above, a tail below and four legs.
    legs = ((0.86, 0.30, 0.16), (2.28, 0.30, 0.16), (4.05, 0.34, 0.15), (5.38, 0.34, 0.15), (pi / 2, 0.10, 0.22), (3 * pi / 2, 0.08, 0.12))
    edge = []
    for i in range(n):
        a = 2 * pi * i / n
        far = 0.72 + sum(h * np.exp(-(((a - at + pi) % (2 * pi) - pi) / w) ** 2) for at, h, w in legs) + r.uniform(-0.045, 0.045)
        edge.append((cos(a) * far * wide / 2, sin(a) * far * high / 2))
    down = high * 0.46 if hung else 0.0
    bend = lambda x, y: 0.05 * sin(x * 7 + seed) + 0.03 * sin(y * 5 + seed) + 0.03 * ((x / wide * 2) ** 2 + (y / high * 2) ** 2)
    at = lambda i, j: (edge[i % n][0] * j / rings, edge[i % n][1] * j / rings - down)
    spot = np.array([[(*at(i, j), 0.37 * seed) for j in range(rings + 1)] for i in range(n)]).reshape(-1, 3)
    tone = (1.05 + 0.55 * noise(spot * (3.1, 2.4, 1), seed) + 0.30 * noise(spot * (9.0, 7.0, 1), seed + 1)).reshape(n, rings + 1)
    tone[:, rings] *= 0.50
    tone[:, rings - 1] *= 0.92
    for s in (1, -1):
        k.tint(k.paper, np.array(base) * (1.0 if s > 0 else 0.75), 0.04)
        for i in range(n):
            for j in range(rings):
                c = [(i, j), (i, j + 1), (i + 1, j + 1)] + ([(i + 1, j)] if j else [])
                k.paper.face([f.at(*at(*q), bend(*at(*q)) + 0.006 * s) for q in c], f.z * s, [(0, 0)] * len(c), tones=[tone[u % n, v] for u, v in c])
    return [at(i, rings) for i in range(n)], bend


HAIR = np.array((0.20, 0.125, 0.085))


def stretched(k, f, wide, high, base, seed, fur=None):
    """The hide of an ox drawn flat in a frame: nearly square, with the legs out at the corners, hollow flanks and the neck
    up. Its edge is a shallow bow from cord to cord. The hair is still on above `fur`, from -1 at the foot to 1 at the head,
    and always on the back of such a one. Returns the places of the cords and how far out the hide is there."""
    r = np.random.default_rng(seed)
    m = 14
    n = 4 * m
    near = lambda a, at, w: np.exp(-(((a - at + pi) % (2 * pi) - pi) / w) ** 2)
    # No two beasts are alike, nor the two sides of one.
    legs = [(at + r.uniform(-0.13, 0.13), 0.15 * r.uniform(0.45, 1.45)) for at in (0.80, 2.34, 3.93, 5.49)]
    flanks = [(at + r.uniform(-0.25, 0.25), 0.11 * r.uniform(0.4, 1.7), r.uniform(0.28, 0.48)) for at in (0, pi)]
    neck, lean = pi / 2 + r.uniform(-0.14, 0.14), r.uniform(-0.45, 0.45)
    edge = []
    for i in range(n):
        a = 2 * pi * i / n
        far = 0.88 * (abs(cos(a)) ** 5 + abs(sin(a)) ** 5) ** -0.2
        far += sum(out_ * near(a, at, 0.12) for at, out_ in legs) - sum(in_ * near(a, at, w) for at, in_, w in flanks)
        far += 0.09 * near(a, neck, 0.13) - 0.09 * (near(a, neck - 0.42, 0.17) + near(a, neck + 0.42, 0.17)) + 0.05 * near(a, 3 * pi / 2, 0.10)
        far = far * (1.0 if i % 2 == 0 else 0.955) + r.uniform(-0.018, 0.018)
        edge.append((cos(a) * far * wide / 2, sin(a) * far * high / 2))
    edge = np.array(edge)
    bend = lambda x, y: -0.045 * cos(pi * x / wide) * cos(pi * y / high) + 0.012 * sin(5 * x + 3 * y + seed)
    # Squares, drawn out to the edge: what lies on them has one grain all over.
    for s, count in ((1, m), (-1, m)):
        k.tint(k.paper, np.array(base) * (1.0 if s > 0 else 0.8), 0.03)
        across, up_ = np.meshgrid(np.linspace(-1, 1, count + 1), np.linspace(-1, 1, count + 1), indexing="ij")
        out = np.maximum(abs(across), abs(up_))
        turn_ = (np.arctan2(up_, across) / (2 * pi) * n) % n
        i, t = np.floor(turn_).astype(int) % n, (turn_ % 1)[..., None]
        at = (edge[i] * (1 - t) + edge[(i + 1) % n] * t) * out[..., None]
        u, v = at[..., 0] * 2 / wide, at[..., 1] * 2 / high
        spot = np.stack([u, v, np.full(u.shape, 0.37 * seed)], -1).reshape(-1, 3)
        rough = lambda wide_, tall, own: noise(spot * (wide_, tall, 1), seed + own).reshape(u.shape)
        tone = 1.0 + 0.24 * rough(1.6, 1.4, 0) + 0.16 * rough(4.5, 4.0, 1) - 0.20 * np.exp(-((u / 0.13) ** 2))
        tone = tone[..., None] * np.ones(3)
        # Fat and blood that the knife has not come to yet.
        tone *= 1 + np.clip(rough(2.4, 2.8, 2) - 0.15, 0, 1)[..., None] * np.array((0.05, -0.16, -0.24))
        if fur is not None:
            hair = HAIR / np.array(base) * (1 + 0.40 * rough(6.5, 1.8, 3) + 0.25 * rough(2.0, 1.6, 4))[..., None]
            on = np.clip((v + lean * u + 0.40 * rough(2.6, 1.7, 5) + 0.16 * rough(6.0, 4.0, 6) - (fur if s > 0 else -3)) * 3.5 + 0.5, 0, 1)[..., None]
            tone = tone * (1 - on) + hair * on
        tone *= np.where(out > 0.999, 0.55, np.where(out > 1 - 2.5 / count, 0.88, 1.0))[..., None]
        for i in range(count):
            for j in range(count):
                c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                k.paper.face([f.at(*at[q], bend(*at[q]) + 0.006 * s) for q in c], f.z * s, [(0, 0)] * 4, tones=[tone[q] for q in c])
    return edge[::2], bend


def frame(k, x, z, turn, base, seed, wide=2.05, high=2.30, fur=None):
    """A hide laced into a frame of poles that leans a little, as large as an ox gives."""
    k.part((x, z))
    f = Frame(x, z, turn).on(pitch=-8)
    low = 0.24
    for u in (-wide / 2, wide / 2):
        k.pole(f.at(u, -0.12, 0), f.at(u + k.r.uniform(-0.05, 0.05), high + 0.22, 0), 0.055, OAK * 0.62, n=6)
    for y in (low, high):
        k.pole(f.at(-wide / 2 - 0.2, y + k.r.uniform(-0.03, 0.03), 0.06), f.at(wide / 2 + 0.2, y + k.r.uniform(-0.03, 0.03), 0.06), 0.048, OAK * 0.66, n=6)
    k.beam(f.at(-0.3, high * 0.95, -0.04), Frame(x, z, turn).at(-0.4, 0, -1.10), 0.06, 0.07, OAK * 0.55, chip=0)
    g = f.on(y=(high + low) / 2)
    ring, bend = stretched(k, g, wide * 0.93, (high - low) * 0.94, base, seed, fur)
    for u, v in ring:
        s = min((wide / 2) / max(abs(u), 1e-6), ((high - low) / 2) / max(abs(v), 1e-6))
        k.rope([g.at(u * 0.985, v * 0.985, bend(u, v)), g.at(u * s, v * s, 0.03)], 0.009, n=3)
    a, half = Frame(x, z, turn), wide / 2 + 0.12
    k.solids.append(([a.at(u, 0, w)[[0, 2]] for u, w in ((-half, -0.7), (half, -0.7), (half, 0.2), (-half, 0.2))], -0.5, 2.3))


def basket(k, x, z, r, high, y=0.0, base=WICKER, full=None):
    """Willow, with its weave in the picture. `full` is the colour of what is heaped in it."""
    f = Frame(x, z, k.r.uniform(0, 90), y)
    k.tint(k.wicker, base, 0.12)
    inner = [(r * 0.90, high * 0.97)] if full is not None else [(r * 0.86, high * 0.5), (0, high * 0.45)]
    k.lathe(k.wicker, f, [(r * 0.80, 0), (r * 0.98, high * 0.5), (r, high), (r * 1.05, high + 0.03), (r * 0.94, high + 0.03), *inner], 12)
    if full is not None:
        # Wet hides thrown in one on the other, with their edges over the rim.
        limp(k, f.on(y=high + 0.02), r * 1.04, 0.10, (0.05, 0.19), full, int(100 * r) + int(abs(x) * 10))
        limp(k, f.on(x=0.12 * r, y=high + 0.085, z=-0.10 * r, turn=70), r * 0.72, 0.07, (0.02, 0.07), np.array(full) * 0.62, int(100 * r) + 7)


def limp(k, f, r, high, hang, colour, seed):
    """A wet hide that lies in a heap in a basket: soft folds, and an edge that hangs over the rim, here more and there less.
    It is round all over, for wet leather has no corners."""
    n, rings = 14, 5
    own = np.random.default_rng(seed).uniform(0, 2 * pi, 4)
    lobe = lambda a: 0.5 + 0.28 * sin(2 * a + own[0]) + 0.22 * sin(3 * a + own[1])
    fold = lambda a, t: (0.030 * sin(4 * a + own[2] + 2.2 * t) + 0.018 * sin(7 * a + own[3] - 3 * t)) * t

    def at(i, j):
        a, t = 2 * pi * i / n, j / (rings - 1)
        if j == rings:
            # The edge turns under, so that nobody looks at the back of it.
            p = at(i, j - 1)
            return p * vec(0.93, 1, 0.93) + UP * 0.012
        top = min(t / 0.62, 1.0)
        over = max(0.0, (t - 0.62) / 0.38)
        far = r * (0.95 * top + (0.13 + 0.05 * sin(5 * a + own[0])) * over ** 0.6)
        y = high * (1 - top ** 2.2) + fold(a, t) * (1 - over) - (hang[0] + (hang[1] - hang[0]) * lobe(a)) * over ** 1.4
        return vec(far * cos(a), y, far * sin(a))

    p = np.array([[at(i % n, j) for j in range(rings + 1)] for i in range(n)])
    along, out = np.roll(p, -1, 0) - np.roll(p, 1, 0), np.gradient(p, axis=1)
    normal = np.cross(along, out)
    normal[:, 0] = UP
    normal *= np.where((normal * (p * vec(1, 0, 1) + UP * 0.25)).sum(-1) < 0, -1, 1)[..., None]
    spot = np.concatenate([p[..., :1] / r, p[..., 2:] / r, np.full((n, rings + 1, 1), 0.31 * seed)], -1).reshape(-1, 3)
    tone = 1.0 + 0.30 * noise(spot * (1.7, 1.7, 1), seed).reshape(n, rings + 1)
    # The hair is still on part of it.
    hair = np.clip(noise(spot * (1.1, 1.1, 1), seed + 3).reshape(n, rings + 1) * 4 + 0.2, 0, 1)
    tone = tone * (1 - 0.55 * hair)
    tone[:, rings - 1] *= 0.70
    tone[:, rings] *= 0.45
    k.tint(k.paper, np.array(colour), 0.05)
    for i in range(n):
        for j in range(rings):
            c = [(i, j), (i, j + 1), ((i + 1) % n, j + 1)] + ([((i + 1) % n, j)] if j else [])
            way_ = sum(normal[q] for q in c)
            k.paper.face([f.at(*p[q]) for q in c], f.way(*way_), [(0, 0)] * len(c), [f.way(*normal[q]) for q in c], [tone[q] for q in c])


def draped(k, f, wide, deep, hang, colour, seed, lift=0.0):
    """A hide thrown over a bench: flat on the top, and down over both sides, further on the near one."""
    r = np.random.default_rng(seed)
    n, m = 6, 9
    ends = r.uniform(-0.06, 0.06, (2, n + 1))
    k.tint(k.paper, np.array(colour), 0.06)

    def at(a, b):
        """Across the hide and along it: from the front edge of its hanging end over the bench to the other one."""
        run = -deep / 2 - hang[0] - ends[0][a] + (deep + sum(hang) + ends[0][a] + ends[1][a]) * b / m
        over = max(0.0, abs(run) - deep / 2)
        half = wide / 2 * (1 - 0.22 * (over / max(hang)) ** 2) * (1 + 0.06 * sin(5 * b + seed))
        fold = 0.02 * sin(2.3 * a + seed)
        z = np.sign(run) * (min(abs(run), deep / 2) + 0.03 + (0.02 + fold) * (over > 0)) if abs(run) > deep / 2 - 0.02 else run
        return f.at(half * (2 * a / n - 1), 0.02 + lift + 0.018 * sin(3 * a + 2 * b + seed) * (over == 0) - over, z)

    tone = 1.0 + 0.55 * noise(np.array([(a * 0.8, b * 0.7, 1.9 * seed) for a in range(n + 1) for b in range(m + 1)]), 97).reshape(n + 1, m + 1)
    tone[(0, n), :] *= 0.6
    tone[:, (0, m)] *= 0.55
    for a in range(n):
        for b in range(m):
            corner = [(a, b), (a + 1, b), (a + 1, b + 1), (a, b + 1)]
            q = [at(*c) for c in corner]
            way_ = np.cross(q[1] - q[0], q[3] - q[0])
            t = 2 * (b + 0.5) / m - 1
            way_ = way_ * (1 if way_ @ (UP * 0.4 + f.z * t) > 0 else -1)
            k.paper.face(q, way_, [(0, 0)] * 4, tones=[tone[c] for c in corner])


def table(k, x, z, turn, long=2.2, wide=0.85, seed=0):
    """A bench for the hides, with a pile of them and what drips from it."""
    k.part((x, z))
    f = Frame(x, z, turn)
    for i in range(3):
        v = wide * ((i + 0.5) / 3 - 0.5)
        k.beam(f.at(-long / 2, 0.78, v), f.at(long / 2, 0.78, v), wide / 3 - 0.01, 0.07, OAK * k.r.uniform(0.6, 0.85), chip=0.01, cut=1.2)
    for u in (-long / 2 + 0.25, long / 2 - 0.25):
        for v in (-1, 1):
            k.beam(f.at(u, -0.3, v * wide * 0.52), f.at(u, 0.74, v * wide * 0.34), 0.09, 0.09, OAK * 0.6, up=f.x, chip=0.006)
        k.beam(f.at(u, 0.32, -wide * 0.44), f.at(u, 0.32, wide * 0.44), 0.05, 0.08, OAK * 0.55, chip=0)
    for i, (u, w, hang, c) in enumerate(((-0.52, 0.95, (0.42, 0.18), (0.40, 0.31, 0.24)), (0.55, 0.80, (0.30, 0.34), (0.30, 0.22, 0.17)), (-0.30, 0.62, (0.24, 0.10), (0.46, 0.38, 0.30)))):
        draped(k, f.on(x=u, y=0.815), w, wide, hang, c, seed * 5 + i, 0.03 * (i == 2))
    k.solid(f, (-long / 2, long / 2), (-wide / 2, wide / 2), (-0.5, 0.85))


def pelts(k, x, z, turn, long=2.6):
    """Pelts thrown over a rail. Each is as broad as a sheep, longer behind than before, and dark along its ragged edge."""
    k.part((x, z))
    f = Frame(x, z, turn)
    for u in (-long / 2, long / 2):
        for s in (-1, 1):
            k.beam(f.at(u, -0.3, 0.42 * s), f.at(u, 1.52, -0.05 * s), 0.07, 0.07, OAK * 0.6, up=f.x, chip=0)
    k.pole(f.at(-long / 2 - 0.2, 1.46, 0), f.at(long / 2 + 0.2, 1.46, 0), 0.028, OAK * 0.75, n=6, thin=1.0)
    fur = ((0.25, 0.18, 0.13), (0.42, 0.37, 0.31), (0.17, 0.135, 0.115), (0.33, 0.26, 0.19))
    for i, u in enumerate((-0.92, -0.33, 0.29, 0.90)):
        wide, front, back = k.r.uniform(0.49, 0.58), k.r.uniform(0.55, 0.85), k.r.uniform(0.85, 1.15)
        n, m = 6, 10
        # The legs hang down at the corners.
        ragged = k.r.uniform(-0.025, 0.025, (2, n + 1)) + np.array((0.10, 0.03, -0.03, -0.04, -0.03, 0.03, 0.10))
        k.tint(k.paper, np.array(fur[i]) * 1.15, 0.06)

        def at(a, b, off=0.0):
            """A place on the pelt: across it, and along it from the front end over the rail to the one behind."""
            t = 2 * b / m - 1
            down = (front + ragged[0][a] if t < 0 else back + ragged[1][a]) * max(0.0, abs(t) - 0.08) / 0.92
            # Narrow at the neck, and it bellies out from the rail in soft folds.
            half = wide / 2 * (1 - 0.30 * abs(t) ** 3)
            fold = 0.022 * sin(2.1 * a + i) * min(1, 3 * abs(t))
            depth = np.sign(t) * (0.055 + 0.05 * sin(pi * min(1, abs(t) * 1.1)) + off) + fold
            return f.at(u + half * (2 * a / n - 1), 1.51 + (off if abs(t) < 0.1 else 0) - down, depth)

        tone = 1.0 + 0.55 * noise(np.array([(a * 0.9, b * 0.7, 3.1 * i) for a in range(n + 1) for b in range(m + 1)]), 95).reshape(n + 1, m + 1)
        tone[(0, n), :] *= 0.62
        tone[:, (0, m)] *= 0.55
        for a in range(n):
            for b in range(m):
                corner = [(a, b), (a + 1, b), (a + 1, b + 1), (a, b + 1)]
                for off, side in ((0.012, 1), (0.0, -1)):
                    q = [at(*c, off) for c in corner]
                    way_ = np.cross(q[1] - q[0], q[3] - q[0])
                    out = f.z * np.sign(2 * (b + 0.5) / m - 1) + UP * (0.5 if abs(2 * (b + 0.5) / m - 1) < 0.2 else 0)
                    way_ = way_ * (1 if way_ @ out > 0 else -1) * side
                    if side < 0 and abs(2 * (b + 0.5) / m - 1) < 0.25:
                        continue
                    k.paper.face(q, way_, [(0, 0)] * 4, tones=[tone[c] * (1.0 if side > 0 else 0.6) for c in corner])
    k.solid(f, (-long / 2 - 0.1, long / 2 + 0.1), (-0.45, 0.45), (-0.5, 1.55))


def line(k, a, b, cloths, sag=0.35, seed=0):
    """A washing line. Each cloth is (where on it, how wide, how long, colour)."""
    a, b = np.array(a, float), np.array(b, float)
    way = unit((b - a) * (1, 0, 1))
    side = np.cross(way, UP)
    at = lambda t: a + (b - a) * t - UP * 4 * sag * t * (1 - t)
    k.rope([at(t) for t in np.linspace(0, 1, 13)], 0.010, n=4)
    long = np.linalg.norm(b - a)
    r = np.random.default_rng(seed)
    for t, wide, high, c in cloths:
        k.tint(k.cloth, np.array(c) * (1.70, 1.68, 1.62), 0.04)
        n, m = 6, 3
        lean, ph = r.uniform(-0.06, 0.06), r.uniform(0, 6)
        def p(i, j):
            s = t + wide * (i / n - 0.5) / long
            q = at(s) - UP * (high * j / m + 0.01)
            fold = 0.035 * sin(i * 2.3 + ph) * (0.35 + j / m) + lean * j / m
            return q + side * fold
        for i in range(n):
            for j in range(m):
                q = [p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)]
                uv = [(i / n * wide, j / m * high), ((i + 1) / n * wide, j / m * high), ((i + 1) / n * wide, (j + 1) / m * high), (i / n * wide, (j + 1) / m * high)]
                shade = [1 + 0.16 * sin((i + d) * 2.3 + ph + 1.2) for d in (0, 1, 1, 0)]
                k.cloth.face(q, side, uv, tones=shade)


def yard(k):
    """The work in the court. Everybody's way goes round it (`src/city/skinners/tests.rs`)."""
    # By the way in they wash the hides, and hang them on the rail beside the tub.
    pelts(k, 128.3, 123.7, -14)
    k.part((130.9, 123.9))
    k.barrel(Frame(130.9, 123.9, 0, -0.07), 0.56, 0.58, OAK * 0.72, (0.34, 0.33, 0.30), 16)
    k.part((129.9, 124.75))
    k.barrel(Frame(129.9, 124.75, 0, -0.05), 0.26, 0.42, OAK * 0.62, (0.30, 0.29, 0.26), 10)
    # The benches stand close to the house, under the gangway.
    table(k, 124.0, 121.5, 92, seed=1)
    table(k, 123.7, 118.85, 95, 2.1, seed=3)
    # Two hides in their frames look to the way in, one half scraped and one nearly white, and two to the lane behind.
    frame(k, 126.5, 118.75, 84, (0.70, 0.58, 0.44), 81, fur=0.18)
    frame(k, 126.1, 124.55, 70, (0.54, 0.41, 0.31), 84)
    frame(k, 116.7, 118.55, -80, (0.68, 0.60, 0.50), 86, 1.75, 2.1, fur=0.45)
    frame(k, 116.6, 115.5, -97, (0.48, 0.37, 0.28), 83, 1.75, 2.1)
    # Vats of lye by the tower, and the ash that goes into them.
    for x, z, r, h, c in ((123.9, 107.4, 0.62, 0.95, (0.30, 0.30, 0.27)), (124.0, 105.9, 0.55, 0.85, (0.36, 0.32, 0.24))):
        k.part((x, z))
        k.barrel(Frame(x, z, 0, -0.07), r, h + 0.07, OAK * 0.68, c, 16)
    k.part((125.6, 106.6))
    k.heap(k.lime, Frame(125.6, 106.6), (0.75, 0.6), 0.42, (0.215, 0.23, 0.265), seed=9)
    k.solid(Frame(125.6, 106.6), (-0.5, 0.5), (-0.4, 0.4), (-0.5, 0.36))
    # Under the stair, where nobody can stand.
    for x, z, s in ((124.6, 115.4, 0.7), (125.5, 115.5, 0.55)):
        k.part((x, z))
        crate(k, Frame(x, z), (-s / 2, s / 2), (0.0, s), (-s / 2, s / 2), OAK * 0.7)
        k.solid(Frame(x, z), (-s / 2, s / 2), (-s / 2, s / 2), (-0.5, s))
    for x, z, r, h, full in ((132.0, 123.2, 0.30, 0.44, (0.40, 0.33, 0.25)), (132.55, 123.75, 0.26, 0.34, None), (133.2, 118.95, 0.28, 0.40, (0.30, 0.23, 0.17))):
        k.part((x, z))
        basket(k, x, z, r, h, full=full)
        k.drum(Frame(x, z), r, (-0.4, h))


def lines(k):
    """The washing, and hides that dry over the heads of everybody."""
    linen, grey, brown, wine = (0.66, 0.62, 0.57), (0.42, 0.42, 0.43), (0.42, 0.33, 0.25), (0.20, 0.06, 0.065)
    line(k, (123.5, 4.1, 117.0), (130.75, 4.0, 127.05), [(0.20, 1.0, 1.05, brown), (0.33, 0.7, 0.85, linen), (0.43, 0.55, 0.7, linen), (0.55, 0.62, 0.95, linen), (0.68, 0.42, 0.6, grey), (0.76, 0.5, 0.8, wine), (0.88, 0.9, 1.0, brown)], 0.62, 5)
    line(k, (122.4, DECK + 1.95, 117.4), (122.4, DECK + 1.95, 124.9), [(0.3, 0.8, 0.8, linen), (0.6, 0.6, 0.7, grey)], 0.12, 6)


# ---------------------------------------------------------------- the floor
def courses():
    """The stones in the picture of the wet flags, as src/city/ilvane/courses.rs has them: (from, to, where each begins)."""
    text = (Path(__file__).resolve().parents[2] / "src/city/ilvane/courses.rs").read_text()
    text = text[text.index("COURSES"):]
    rows = re.findall(r"\(\s*\[([\d.]+), ([\d.]+)\],\s*&\[([^\]]*)\]", text)
    return [(float(a), float(b), [float(v) for v in s.split(",") if v.strip()]) for a, b, s in rows]


FLAGS_M = 5.6
# Where in that picture the pools are, as (from, to) along the courses and across them.
POOLS = ((1.55, 2.50, 1.28, 2.42), (2.92, 3.86, 3.12, 4.78), (4.02, 5.56, 3.0, 4.1), (0.15, 1.6, 3.68, 5.05))


def pool(u0, u1, v0, v1):
    return any(u0 % FLAGS_M < b and (u1 - 0.01) % FLAGS_M > a and v0 < d and v1 > c for a, b, c, d in POOLS)


DRY = [(a, b, v0, v1) for v0, v1, starts in courses() for a, b in zip(starts, starts[1:]) if not pool(a, b, v0, v1)]
# The water goes down this way: from the terraces, across the court and in under the malt-house.
GUTTER = ((107.6, 115.4), (113.6, 116.9), (121.4, 119.2), (127.2, 121.1), (133.6, 121.9), (139.4, 122.0), (144.9, 121.6))
# Where the floor ends in the dirt.
PAVED = ((166.6, 113.6), (152.0, 114.0), (146.6, 115.0), (134.0, 116.6), (133.6, 109.4), (128.6, 104.4), (118.2, 102.6), (111.0, 104.6), (105.6, 109.6), (102.6, 116.4), (103.0, 124.4), (107.4, 131.6), (113.4, 133.6),
         (124.0, 133.4), (133.2, 132.6), (134.4, 126.6), (145.6, 127.4), (147.0, 121.0), (156.0, 119.8), (166.0, 119.0))


# The way from the passage to the fire, across that of the carts, and the floor before its mouth.
HEARTH = ((152.9, 115.6), (157.7, 115.6), (156.7, 109.0), (156.4, 101.0), (157.6, 97.0), (158.4, 92.4), (149.4, 92.4), (149.9, 96.4), (151.7, 100.4), (152.2, 109.0))


def to_line(p, line):
    """How far each point is from a line of corners."""
    best = np.full(len(p), 1e9)
    for a, b in zip(line, line[1:]):
        a, b = np.array(a), np.array(b)
        t = np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
        best = np.minimum(best, np.linalg.norm(p - a - t[:, None] * (b - a), axis=1))
    return best


def within(p, ring):
    out = np.zeros(len(p), bool)
    for (x0, z0), (x1, z1) in zip(ring, ring[1:] + ring[:1]):
        out ^= ((z0 > p[:, 1]) != (z1 > p[:, 1])) & (p[:, 0] < (x1 - x0) * (p[:, 1] - z0) / ((z1 - z0) or 1e-9) + x0)
    return out


def paving(k):
    """Wet flags that end raggedly in the dirt, with the gutter through them. Where a roof is, the flags are dry."""
    r = np.random.default_rng(77)
    mouth_ = Frame(*MALT)
    # The courses lie across the way in.
    turn = np.array(((mouth_.z[0], mouth_.z[2]), (mouth_.x[0], mouth_.x[2])))
    middle = np.array((122.0, 119.0))
    out = lambda q: (np.asarray(q, float) @ turn) + middle
    c, s_ = cos(radians(LOFT_TURN)), sin(radians(LOFT_TURN))
    o = (LOFT["x"][0], LOFT["z"][0])
    houses = [[(b["x"][0] + 0.25, b["z"][0] + e), (b["x"][1] - 0.25, b["z"][0] + e), (b["x"][1] - 0.25, b["z"][1] - 0.25), (b["x"][0] + 0.25, b["z"][1] - 0.25)] for b, e in ((LOFT, 2.6), (CORNER, 0.25), (TOWER, 0.25))]
    houses[0] = [(o[0] + c * (x - o[0]) + s_ * (z - o[1]), o[1] - s_ * (x - o[0]) + c * (z - o[1])) for x, z in houses[0]]
    houses.append([(BIN["x"][0] + 0.2, BIN["z"][0] + 0.2), (BIN["x"][1] - 0.2, BIN["z"][0] + 0.2), (BIN["x"][1] - 0.2, BIN["z"][1]), (BIN["x"][0] + 0.2, BIN["z"][1])])
    houses.append([(KILN["x"][0] + 0.2, KILN["z"][0]), (KILN["x"][1] - 0.2, KILN["z"][0]), (KILN["x"][1] - 0.2, KILN["z"][1] - 0.2), (KILN["x"][0] + 0.2, KILN["z"][1] - 0.2)])
    malt_ = [tuple(mouth_.at(u, 0, w)[[0, 2]]) for u, w in ((-45, 0.0), (0.0, 0.0), (0.0, -34.0), (-45, -34.0))]
    sides = [[tuple(mouth_.at(u, 0, w)[[0, 2]]) for u, w in ((a, -0.2), (b, -0.2), (b, -INWARD), (a, -INWARD))] for a, b in ((MOUTH[0] - 4.2, MOUTH[0] - 0.25), (MOUTH[1] + 0.25, 0.0))]
    ragged = lambda p: noise(np.stack([p[:, 0] * 0.35, p[:, 0] * 0, p[:, 1] * 0.35], 1), 61) * 1.4 + r.uniform(-0.25, 0.25, len(p))
    for band in range(-8, 7):
        shift = r.uniform(0, FLAGS_M)
        for v0, v1, starts in courses():
            cuts = np.concatenate([np.array(starts) + FLAGS_M * n for n in range(-9, 6)])
            low, high = band * FLAGS_M + v0, band * FLAGS_M + v1
            ends = np.append(cuts[1:], cuts[0] + 15 * FLAGS_M)
            centre = out(np.stack([(cuts + ends) / 2 - shift, np.full(len(cuts), (low + high) / 2)], 1))
            edge = np.max([to_line(centre, ring + ring[:1]) * np.where(within(centre, list(ring)), 1, -1) for ring in (PAVED, HEARTH)], 0) + ragged(centre)
            there = (edge > 0) & (to_line(centre, GUTTER) > 0.36)
            for ring in houses + sides:
                there &= ~within(centre, ring)
            roofed = within(centre, malt_)
            # Under a roof no pool stands: such a stone gets the picture of another.
            damp = np.array([pool(a, b, v0, v1) for a, b in zip(cuts, ends)]) & roofed
            # Stones that lie side by side go in one piece.
            i = 0
            while i < len(cuts):
                if not there[i]:
                    i += 1
                    continue
                j = i
                while j + 1 < len(cuts) and there[j + 1] and roofed[j + 1] == roofed[i] and not damp[i] and not damp[j + 1] and ends[j + 1] - cuts[i] < 1.7:
                    j += 1
                corners = np.array([(cuts[i], low), (ends[j], low), (ends[j], high), (cuts[i], high)])
                at = out(corners - (shift, 0))
                loose = min(edge[i:j + 1]) < 0.7
                over = 0.042 if loose else 0.050
                m = k.dry if roofed[i] else k.flags
                m.brush, m.shift = np.array((1.0, 1.0, 1.02)) * (0.9 if loose else 1.0), np.zeros(2)
                tones = 1 + 0.16 * noise(np.stack([at[:, 0] * 0.5, at[:, 0] * 0, at[:, 1] * 0.5], 1), 63)
                uv = [(c[0], c[1] - band * FLAGS_M) for c in corners]
                if damp[i]:
                    size = np.array((ends[i] - cuts[i], v1 - v0))
                    u, w, s, t = min(DRY, key=lambda q: abs(q[1] - q[0] - size[0]) + 2 * abs(q[3] - q[2] - size[1]) + r.uniform(0, 0.06))
                    uv = [(u, s), (w, s), (w, t), (u, t)]
                m.face([vec(p[0], over, p[1]) for p in at], UP, uv, tones=list(tones))
                i = j + 1


def gutter(k):
    """Two rows of raised stones with the water between them. A stone is one of those in the picture."""
    r = np.random.default_rng(78)
    rows = [q for q in DRY if q[3] - q[2] > 0.24]
    path = np.array(GUTTER)
    long = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    at = lambda s: np.array([np.interp(s, long, path[:, i]) for i in (0, 1)])
    side = lambda s: (lambda d: np.array((-d[1], d[0])) / np.linalg.norm(d))(at(min(s + 0.6, long[-1])) - at(max(s - 0.6, 0)))
    mouth_ = Frame(*MALT)
    for e in (-1, 1):
        s = 0.0
        while s < long[-1] - 0.2:
            u0, u1, v0, v1 = rows[r.integers(len(rows))]
            t = min(s + max(0.4, u1 - u0) * r.uniform(1.0, 1.25), long[-1])
            inner, outer = 0.13 + r.uniform(-0.012, 0.012), 0.40 + r.uniform(-0.02, 0.03)
            q = [at(s + 0.008) + side(s) * e * inner, at(t - 0.008) + side(t) * e * inner, at(t - 0.008) + side(t) * e * outer, at(s + 0.008) + side(s) * e * outer]
            under = (q[0] + q[2]) / 2 @ np.array((1, 0)) > mouth_.at(-3, 0, 0)[0]
            m = k.dry if under else k.flags
            m.brush, m.shift = np.array((1.08, 1.08, 1.10)) * r.uniform(0.8, 1.1), np.zeros(2)
            high = 0.075 + r.uniform(-0.008, 0.01)
            uv = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]
            top = [vec(p[0], high - (0.018 if i > 1 else 0), p[1]) for i, p in enumerate(q)]
            m.face(top, UP, uv)
            for a, b, dark in ((0, 1, 0.42), (1, 2, 0.5), (2, 3, 0.7), (3, 0, 0.5)):
                p, w = top[a], top[b]
                way = np.cross(w - p, UP)
                way = way if way @ ((p + w) / 2 - sum(top) / 4) > 0 else -way
                m.face([p, w, w * (1, 0, 1), p * (1, 0, 1)], way, [(u0 + 0.05, v0 + 0.05), (u1 - 0.05, v0 + 0.05), (u1 - 0.05, v0 + 0.1), (u0 + 0.05, v0 + 0.1)], tones=[dark] * 4)
            s = t
    # The bed: stones that are always wet, and the water that stands on them here and there.
    n = round(long[-1] / 0.45)
    wet = np.array([0.5 + 1.1 * sin(0.9 * i) * sin(0.37 * i + 1) + r.uniform(-0.3, 0.3) for i in range(n + 1)])
    for i in range(n):
        s, t = long[-1] * i / n, long[-1] * (i + 1) / n
        a, b, da, db = at(s), at(t), side(s), side(t)
        m = k.dry if a[0] > mouth_.at(-3, 0, 0)[0] else k.flags
        u0, _, v0, v1 = DRY[r.integers(len(DRY))]
        m.brush, m.shift = np.array((0.62, 0.62, 0.62)) * r.uniform(0.75, 1.0), np.zeros(2)
        m.face([vec(p[0], 0.036, p[1]) for p in (a - da * 0.17, b - db * 0.17, b + db * 0.17, a + da * 0.17)], UP, [(u0, v0), (u0 + 0.4, v0), (u0 + 0.4, v1), (u0, v1)])
        w0, w1 = (np.clip(w, 0, 1) * 0.115 for w in (wet[i], wet[i + 1]))
        if m is k.dry or max(w0, w1) < 0.02:
            continue
        # A pool of the picture is as smooth all over.
        m.brush = np.array((0.45, 0.47, 0.48))
        c = r.uniform(-0.03, 0.03, 2) + (0.99, 4.42)
        off = 0.03 * sin(1.7 * i), 0.03 * sin(1.7 * (i + 1))
        m.face([vec(p[0], 0.044, p[1]) for p in (a + da * (off[0] - w0), b + db * (off[1] - w1), b + db * (off[1] + w1), a + da * (off[0] + w0 + 1e-3))], UP,
               [(c[0] - 0.08, c[1] - 0.05), (c[0] + 0.08, c[1] - 0.05), (c[0] + 0.08, c[1] + 0.05), (c[0] - 0.08, c[1] + 0.05)])


# ---------------------------------------------------------------- under the malt-house
def sack(k, f, r=0.27, high=0.62, base=(1, 1, 1), tied=True):
    """A sack of barley that has sunk together, with its neck tied."""
    k.tint(k.cloth, BARLEY * np.array(base), 0.10)
    top = [(0.055, high * 0.93), (0.11, high * 1.07), (0.0, high * 1.04)] if tied else [(0.0, high * 0.9)]
    k.lathe(k.cloth, f, [(r * 0.85, 0.0), (r * 1.06, high * 0.16), (r * 0.98, high * 0.55), (r * 0.52, high * 0.84), *top], 9)


def lying(k, x, z, y, turn, base=(1, 1, 1)):
    """A full sack on its side."""
    f = Frame(x, z, turn, y).on(y=0.19, pitch=90).on(y=-0.36)
    k.tint(k.cloth, BARLEY * np.array(base), 0.12)
    k.lathe(k.cloth, f, [(0.0, -0.01), (0.19, 0.03), (0.225, 0.30), (0.18, 0.62), (0.05, 0.73), (0.10, 0.80), (0.0, 0.79)], 8)


def workbench(k):
    """Somebody has a bench inside, by the wall, out of the rain."""
    f = Frame(*MALT)
    g = f.on(x=MOUTH[0] + 0.62, z=-3.5, turn=90)
    p = g.o[[0, 2]]
    table(k, p[0], p[1], degrees(atan2(-g.x[2], g.x[0])), 2.3, 0.8, 4)
    for u, w, r, h, full in ((-1.75, 0.10, 0.36, 0.62, (0.42, 0.33, 0.22)), (1.7, 0.0, 0.30, 0.42, None)):
        q = g.at(u, 0, w)[[0, 2]]
        k.part(tuple(q))
        basket(k, q[0], q[1], r, h, y=0.0, base=WICKER, full=full)
        k.drum(Frame(*q), r, (-0.4, h))
    # The stool that goes with it.
    q = g.at(0.1, 0, 0.92)[[0, 2]]
    k.part(tuple(q))
    s = Frame(*q, 12)
    k.beam(s.at(-0.42, 0.46, 0), s.at(0.42, 0.46, 0), 0.30, 0.06, OAK * 0.6)
    for a in (-0.32, 0.32):
        for b in (-0.1, 0.1):
            k.beam(s.at(a, -0.2, b * 1.5), s.at(a, 0.44, b), 0.055, 0.055, OAK * 0.55, chip=0)
    k.solid(s, (-0.42, 0.42), (-0.16, 0.16), (-0.4, 0.5))


# Where the posts by the way through stand.
ALONG = (148.4, 153.2, 158.0, 162.8)
# A bin for the grain stands before the way in, so that one goes round its corner and no wagon does.
# It closes round one of the piers that the game has under the malt-house.
BIN = dict(x=(147.35, 157.4), z=(119.4, 126.55))
KILN = dict(x=(151.2, 156.4), z=(88.9, 93.3))


def bins(k):
    """The grain bin of boards on stone, with a hatch to every bay and what has run out of it."""
    (x0, x1), (z0, z1) = BIN["x"], BIN["z"]
    top = 3.62
    for x, z, way_, long in ((x1, z0, SOUTH, x1 - x0), (x0, z0, WEST, z1 - z0), (x0, z1, NORTH, x1 - x0), (x1, z1, EAST, z1 - z0)):
        f = facing(x, z, way_)
        stones(k, f, (0, long), (DEEP, 0.85), (), 0.8, 81)
        k.slab(k.oak, f.at(0, 0.8, -0.06), f.at(long, 0.8, -0.06), f.at(long, top, -0.06), f.at(0, top, -0.06), f.z, OAK * 0.48, 4, None)
        n = round(long / 0.28) if way_ in (SOUTH, WEST) else 0
        for i in range(n):
            k.beam(f.at(long * (i + 0.5) / n, 0.8, -0.05), f.at(long * (i + 0.5) / n, top, -0.05), long / n - 0.014, 0.05, OAK * k.r.uniform(0.42, 0.70), up=f.z, chip=0, ends=False, slight=True)
        bays = max(2, round(long / 2.4))
        # The posts on the corners belong to the long sides.
        short = way_ in (WEST, EAST)
        for i in range(short, bays + 1 - short):
            k.beam(f.at(long * i / bays, 0.8, 0.02), f.at(long * i / bays, top, 0.02), 0.2, 0.16, OAK * 0.52, up=f.z)
        for y in (0.88, 2.1, top - 0.12):
            k.beam(f.at(-0.05 + 0.15 * short, y, 0.055), f.at(long + 0.05 - 0.15 * short, y, 0.055), 0.16, 0.12, OAK * 0.55, up=f.z, chip=0.006, cut=2.8)
        if way_ in (SOUTH, WEST):
            for i in range(bays):
                g = f.on(x=long * (i + 0.5) / bays, z=0.07)
                k.slab(k.oak, g.at(-0.34, 1.0, 0), g.at(0.34, 1.0, 0), g.at(0.34, 1.7, 0), g.at(-0.34, 1.7, 0), g.z, OAK * 0.16, 2, None)
                for s in (-1, 1):
                    k.beam(g.at(0.38 * s, 0.95, 0.02), g.at(0.38 * s, 1.95, 0.02), 0.08, 0.08, OAK * 0.62, up=g.z, chip=0)
                # A slide of boards that is drawn up by a peg.
                high = 1.12 + 0.35 * ((i * 0.618) % 1)
                k.plain(k.oak, g, (-0.33, 0.33), (high, high + 0.68), (0.01, 0.04), OAK * 0.7, skip="b")
                k.beam(g.at(-0.4, 0.98, 0.06), g.at(0.4, 0.98, 0.06), 0.16, 0.06, OAK * 0.6, chip=0.004)
                if i == 1:
                    h = g.on(z=0.32)
                    # It lies on the street, which is lower than the floor of the malt-house in the other city.
                    h = Frame(h.o[0], h.o[2], way_)
                    k.part((h.o[0], h.o[2]))
                    k.heap(k.lime, h, (0.50, 0.36), 0.42, (0.60, 0.42, 0.21), seed=23)
                    k.solid(h, (-0.36, 0.36), (-0.36, 0.26), (-0.5, 0.34))
                    k.part("named_malt_house")
    k.stand((x0, x1), (z0, z1), DEEP, top)


def embers(k, e):
    """Nothing lights these: their own colour is what one sees, from a dull red to the yellow in the middle of the fire."""
    r = k.r
    for i in range(46):
        far = r.uniform(0, 1) ** 0.6
        a, size = r.uniform(0, 2 * pi), r.uniform(0.026, 0.060) * (1.25 - 0.4 * far)
        heat = np.clip(1.15 - 0.95 * far + r.uniform(-0.30, 0.20), 0.05, 1.15)
        g = e.on(x=0.66 * far * cos(a), y=0.10 * (1 - far) ** 1.2, z=0.36 * far * sin(a), turn=r.uniform(0, 90), pitch=r.uniform(-24, 24))
        k.plain(k.ember, g, (-size, size), (-0.03, size * r.uniform(0.6, 1.0)), (-size, size), (heat, 0.20 * heat * heat, 0.014 * heat), skip="d", spread=0)
    for u, w, turn_ in ((-0.22, 0.06, 24), (0.20, -0.04, -31), (0.02, 0.10, 78)):
        g = e.on(x=u, y=0.13, z=w, turn=turn_)
        k.pole(g.at(-0.30, -0.02, 0), g.at(0.30, 0.05, 0), 0.040, OAK * 0.10, n=6, thin=0.9)


def kiln(k):
    """The kiln, where the malt dries over a slow fire. Its mouth looks to those who go through the passage."""
    (x0, x1), (z0, z1) = KILN["x"], KILN["z"]
    k.ledges.append((3.4, 1.2))
    f = facing(x0, z1, NORTH)
    long, half, spring, rise = x1 - x0, 0.95, 0.95, 0.80
    n = 10
    points = [(-half * cos(pi * i / n), spring + rise * sin(pi * i / n)) for i in range(n + 1)]
    for turn, u, wide in ((SOUTH, (x1, z0), long), (WEST, (x0, z0), z1 - z0), (EAST, (x1, z1), z1 - z0)):
        stones(k, facing(*u, turn), (0, wide), (DEEP, 3.62), (), 0.72, 85)
    k.wall(k.rubble, f, (0, long), (DEEP, 3.62), RUBBLE * 0.72, hole=(long / 2, points, 0.18), step=0.6)
    k.voussoirs(f, long / 2, points, 0.28, 0.05, PALE * 0.42, m=k.stone, jambs=0.18)
    k.reveal(k.rubble, f, long / 2, points, 0.18, 1.1, RUBBLE * (1.5, 0.75, 0.38))
    g = f.on(x=long / 2, z=-1.08)
    k.slab(k.rubble, g.at(-half, 0.1, 0), g.at(half, 0.1, 0), g.at(half, 1.75, 0), g.at(-half, 1.75, 0), g.z, RUBBLE * (1.5, 0.62, 0.22), 1, None)
    # Embers, and the straw that feeds them.
    k.tint(k.ember, (1.0, 1.0, 1.0), 0)
    apart(k, 41, embers, f.on(x=long / 2, y=0.185, z=-0.60))
    # These lie on the street, and that is not quite level.
    k.part((153.0, 94.0))
    straw(k, (x0 + 0.5, x1 - 1.6), (z1 + 0.15, z1 + 1.1), 60, y=0.053, base=(1.2, 1.0, 0.62))
    k.part((155.5, 93.7))
    for i in range(13):
        row = 0 if i < 5 else 1 if i < 9 else 2 if i < 12 else 3
        across = (i - (0, 5, 9, 12)[row]) * 0.17 + row * 0.085
        p = f.on(x=long - 1.05 + across, y=0.08 + 0.145 * row, z=0.42)
        k.pole(p.at(0, 0, -0.36), p.at(k.r.uniform(-0.02, 0.02), 0, 0.36), 0.083, OAK * k.r.uniform(0.55, 0.95), n=6, thin=1.0)
    k.solid(f, (long - 1.2, long - 0.2), (0.0, 0.8), (-0.4, 0.55))
    k.part("named_malt_house")
    k.lamps.append((tuple(f.at(long / 2, 0.80, 0.75)), 1500000, 14.0))
    k.beam(f.at(0.5, 0.0, 0.5), f.at(0.42, 1.7, 0.03), 0.045, 0.045, OAK * 0.8, chip=0)
    k.stand((x0, x1), (z0, z1), DEEP, 3.62)


POSTS = ((143.0, 86.6), (142.2, 104.6), (149.6, 87.2), (149.2, 105.2), (158.2, 88.2), (157.2, 105.8))


def apart(k, seed, piece, *more):
    """Make a piece with chances of its own, so that nothing else in the court changes with it."""
    own, k.r = k.r, np.random.default_rng(seed)
    piece(k, *more)
    k.r = own


HOUSE = np.array(((138.512, 80.409), (165.410, 82.762), (161.488, 127.591), (134.590, 125.238)))


def underside(k):
    """What one walks under: the boards of the malting floor on their joists, in the grain that the game's own flat ones lack,
    and a plate all round it, for between the wall and the ceiling of the game one saw the sky."""
    a, b, c, d = HOUSE
    ends = (a + b) / 2, (d + c) / 2
    run, wide = np.linalg.norm(ends[1] - ends[0]), np.linalg.norm(b - a)
    along, across = (ends[1] - ends[0]) / run, (b - a) / wide
    at = lambda s, t, y: vec(*(ends[0] + along * s + across * t), y)[[0, 2, 1]]
    lengthy, sideways = vec(along[0], 0, along[1]), vec(across[0], 0, across[1])
    # The joists of the game lie at these places (`build_covered_passages`). Each gets a sleeve.
    n = int((run - 1.6) // 1.7)
    places = [run * (i + 1) / (n + 1) for i in range(n)]
    half = wide / 2 - 0.14
    for s in places:
        k.tint(k.oak, OAK * 0.46, 0.16)
        cuts = np.linspace(-half, half, 5)
        for t0, t1 in zip(cuts, cuts[1:]):
            tone = k.r.uniform(0.88, 1.12)
            for q, way_, u in (
                ([(-0.103, 3.612), (0.103, 3.612)], -UP, 0.0),
                ([(-0.103, 3.76), (-0.103, 3.612)], -lengthy, 0.2),
                ([(0.103, 3.612), (0.103, 3.76)], lengthy, 0.4),
            ):
                (e0, y0), (e1, y1) = q
                k.oak.face([at(s + e0, t0, y0), at(s + e1, t0, y1), at(s + e1, t1, y1), at(s + e0, t1, y0)], way_, [(u, -t0), (u + 0.2, -t0), (u + 0.2, -t1), (u, -t1)], tones=[tone] * 4)
    # The boards lie across the joists, and butt on every fifth.
    rows = round(wide / 0.45)
    step = wide / rows
    for i in range(rows):
        t0, t1 = -wide / 2 + step * i + 0.007, -wide / 2 + step * (i + 1) - 0.007
        stops = [0.0] + [places[j] for j in range(i * 2 % 5, n, 5)] + [run]
        for s0, s1 in zip(stops, stops[1:]):
            k.tint(k.oak, OAK * 0.40, 0.34)
            y = 3.752 - k.r.uniform(0, 0.006)
            k.oak.face([at(s0 + 0.003, t0, y), at(s0 + 0.003, t1, y), at(s1 - 0.003, t1, y), at(s1 - 0.003, t0, y)], -UP, [(0, -s0), (t1 - t0, -s0), (t1 - t0, -s1), (0, -s1)])
    middle = HOUSE.mean(0)
    for p, q in zip(HOUSE, np.roll(HOUSE, -1, 0)):
        d_ = (q - p) / np.linalg.norm(q - p)
        in_ = np.array((-d_[1], d_[0]))
        in_ = in_ if (middle - p) @ in_ > 0 else -in_
        p, q = p + in_ * 0.09 + d_ * 0.02, q + in_ * 0.09 - d_ * 0.02
        k.beam(vec(p[0], 3.735, p[1]), vec(q[0], 3.735, q[1]), 0.15, 0.26, OAK * 0.44, chip=0, m=k.core, cut=5.0)


def malt(k):
    """Malt Passage: the posts that bear the floors, warm sacks, and the hatch that they go up through."""
    k.part("named_malt_house")
    k.over = len(k.parts) - 1
    apart(k, 71, underside)
    for i, (x, z) in enumerate(POSTS):
        k.part("named_malt_house")
        f = Frame(x, z, -5)
        k.block(f, (-0.30, 0.30), (-1.2, 0.0), (-0.30, 0.30), PALE * 0.5, chip=0.03, m=k.fine)
        k.block(f, (-0.26, 0.26), (0.0, 0.42), (-0.26, 0.26), PALE * 0.52, chip=0.03, m=k.fine)
        k.beam(f.at(0, 0.42, 0), f.at(0, 3.30, 0), 0.30, 0.30, OAK * 0.42 * k.r.uniform(0.9, 1.1), up=f.x, chip=0.02)
        for s in (-1, 1):
            knee(k, f, 0.13 * s, 3.36, 0, 0.85 * s, 0.85, 0.17, 0.42)
        k.solid(f, (-0.30, 0.30), (-0.30, 0.30), (-1.2, 3.4))
    k.part("named_malt_house")
    for row in ((0, 2, 4), (1, 3, 5)):
        a, b = (np.array(POSTS[row[n]]) for n in (0, -1))
        d = (b - a) / np.linalg.norm(b - a)
        a, b = a - d * 1.6, b + d * 1.6
        k.beam(vec(a[0], 3.47, a[1]), vec(b[0], 3.47, b[1]), 0.30, 0.28, OAK * 0.42, cut=2.8)
    # Along the way through: posts on the side of the carts, and a beam over it from each to the bin.
    for x in ALONG:
        # Past the bin they stand on both sides.
        a, b = vec(x, 0, 114.55), vec(x - 0.35, 0, (BIN["z"][0] + 0.1) if x < BIN["x"][1] else 119.9)
        for foot in (a, b)[:1 if x < BIN["x"][1] else 2]:
            f = Frame(foot[0], foot[2], -5)
            for n, (y0, y1, w) in enumerate(((-1.5, -0.75, 0.31), (-0.75, -0.18, 0.29), (-0.18, 0.30, 0.25))):
                k.block(f, (-w, w), (y0 + 0.006, y1 - 0.006), (-w, w), PALE * (0.56, 0.49, 0.42) * k.r.uniform(0.8, 1.15), chip=0.03, worn=0.08, m=k.fine)
            k.beam(f.at(0, 0.28, 0), f.at(0, 3.55, 0), 0.26, 0.26, OAK * 0.46, up=f.x)
            k.plain(k.fine, f, (-0.23, 0.23), (-1.5, 0.28), (-0.23, 0.23), PALE * 0.28, skip="ud")
            k.solid(f, (-0.26, 0.26), (-0.26, 0.26), (-1.5, 3.3))
        # Narrower than the posts, which hide its ends.
        k.beam(a + UP * 2.78, b + UP * 2.78, 0.22, 0.30, OAK * 0.46, up=UP)
        if x > BIN["x"][1] or x < BIN["x"][0] + 1.5:
            k.bent([a + (b - a) * t + UP * (3.35 - 0.42 * sin(pi * t)) for t in np.linspace(0, 1, 6)], 0.2, 0.2, OAK * 0.42, vec(1, 0, 0))
        for e, s in ((a, 1), (b, -1)):
            d = unit(b - a) * s
            k.bent([e + d * r + UP * y for r, y in ((0.08, 1.92), (0.14, 2.16), (0.30, 2.42), (0.56, 2.60), (0.90, 2.68))], 0.17, 0.17, OAK * 0.46, f.x)
    # Between them boards to over a man's head, but for the gap that the sacks come in by.
    for x0, x1 in ((ALONG[0], ALONG[1]), (ALONG[2], ALONG[3])):
        w = Frame((x0 + x1) / 2, 114.55, 180)
        half = (x1 - x0) / 2 - 0.13
        k.slab(k.oak, w.at(-half, -1.0, -0.02), w.at(half, -1.0, -0.02), w.at(half, 2.15, -0.02), w.at(-half, 2.15, -0.02), w.z, OAK * 0.42, 6, None)
        k.slab(k.oak, w.at(-half, -1.0, -0.03), w.at(half, -1.0, -0.03), w.at(half, 2.15, -0.03), w.at(-half, 2.15, -0.03), -w.z, OAK * 0.42, 6, None)
        n = round(2 * half / 0.27)
        for i in range(n):
            u = -half + 2 * half * (i + 0.5) / n
            for z in (0.0, -0.055):
                k.beam(w.at(u, -1.0, z), w.at(u, 2.12 + k.r.uniform(0, 0.07), z), 2 * half / n - 0.014, 0.035, OAK * k.r.uniform(0.40, 0.66), up=w.z, chip=0, ends=False, slight=True)
        for y in (0.35, 1.75):
            k.beam(w.at(-half, y, 0.06), w.at(half, y, 0.06), 0.17, 0.08, OAK * 0.55, up=w.z)
        k.solid(w, (-half, half), (-0.09, 0.09), (-1.2, 2.15))
    # The hatch, with a sack on its way up.
    x, z = 151.0, 117.0
    for s in (-1, 1):
        k.beam(vec(x - 0.75, 3.55, z + 0.62 * s), vec(x + 0.75, 3.55, z + 0.62 * s), 0.14, 0.16, OAK * 0.6)
        k.beam(vec(x + 0.62 * s, 3.55, z - 0.75), vec(x + 0.62 * s, 3.55, z + 0.75), 0.14, 0.16, OAK * 0.6)
    k.rope([vec(x, 3.7, z), vec(x, 2.92, z)], 0.018)
    sack(k, Frame(x, z, 30, 2.28), 0.24, 0.62)
    # Lanterns, which make the grain look warmer than it is.
    bins(k)
    kiln(k)
    for x in ALONG[:3]:
        k.lantern(Frame(x - 0.28, 118.35, 10, 2.66), 0.17)
        k.lamps.append(((x - 0.28, 2.2, 118.2), 700000, 10.0))
    # Two more on long hooks over the way to the kiln, where it was too dark to see the flags at night.
    for x, z in ((154.4, 112.0), (154.0, 103.4)):
        apart(k, 73, lambda k: k.pole(vec(x, 3.74, z), vec(x, 2.64, z), 0.009, (1.3, 1.1, 1.0), k.iron, 4, 1.0, ends=False))
        apart(k, 74, lambda k: k.lantern(Frame(x, z, 10, 2.66), 0.17))
        k.lamps.append(((x, 2.2, z), 1187500, 12.0))
    # Further in hang the three old lanterns of the passage, which the game has.
    # A breast of boards from post to post keeps the carts and the grain apart from those who go through.
    for (x0, z0), (x1, z1) in (((143.0, 106.9), (151.3, 107.6)), ((157.0, 108.1), (160.6, 108.4))):
        a, b = np.array((x0, z0)), np.array((x1, z1))
        d = (b - a) / np.linalg.norm(b - a)
        f = Frame(*((a + b) / 2), degrees(atan2(-d[1], d[0])))
        half = np.linalg.norm(b - a) / 2
        for u in np.linspace(-half, half, max(3, round(half))):
            k.beam(f.at(u, -0.9, 0), f.at(u, 1.28, 0), 0.16, 0.16, OAK * 0.55, up=f.x)
        for y in (-0.34, -0.02, 0.30, 0.62, 0.94):
            k.beam(f.at(-half - 0.1, y, 0.09), f.at(half + 0.1, y, 0.09), 0.05, 0.27, OAK * k.r.uniform(0.45, 0.7), up=UP, chip=0, m=k.core)
        k.beam(f.at(-half - 0.15, 1.22, 0.02), f.at(half + 0.15, 1.22, 0.02), 0.22, 0.08, OAK * 0.75)
        k.solid(f, (-half - 0.15, half + 0.15), (-0.10, 0.14), (-0.8, 1.27))
    # Heaps of sacks. The townspeople who come in from the rain stand within 6 m of (149; 104.5), so none lie there.
    for i, (x, z, turn) in enumerate(((158.2, 94.7, 85), (148.3, 95.3, 0), (151.2, 118.75, 0), (144.2, 87.8, -5), (155.0, 118.7, 0))):
        k.part((x, z))
        f = Frame(x, z, turn)
        rows = ((-0.55, 0.0), (0.0, 0.0), (0.55, 0.0), (-0.28, 0.36), (0.28, 0.36), (0.0, 0.72))
        for n, (a, y) in enumerate(rows if i != 3 else rows[:3]):
            p = f.at(a + k.r.uniform(-0.04, 0.04), 0, k.r.uniform(-0.05, 0.05))
            lying(k, p[0], p[2], y, turn + k.r.uniform(-7, 7) + (180 if n % 2 else 0), k.r.uniform(0.7, 1.1))
        k.solid(f, (-0.80, 0.80), (-0.42, 0.42), (-0.5, 0.9))
        for a, b in ((1.12, 0.12), (1.05, -0.45)):
            p = f.at(a, 0, b)[[0, 2]]
            k.part(tuple(p))
            sack(k, Frame(*p, k.r.uniform(0, 90)), 0.25, 0.60, tied=b > 0)
            k.drum(Frame(*p), 0.25, (-0.5, 0.55))
    # Barley that has been turned, and what it is measured in.
    # It lies by the kiln, out of the way of those who come in from the rain.
    x, z = 149.3, 91.0
    k.part((x, z))
    k.heap(k.lime, Frame(x, z, 15), (1.35, 0.95), 0.40, (0.62, 0.42, 0.20), seed=19)
    k.barrel(Frame(x - 1.65, z + 0.3), 0.27, 0.34, OAK * 0.8, (0.62, 0.42, 0.20), 16)
    # The rake that it is turned with leans on the wall of the kiln.
    k.beam(vec(x + 1.22, -0.1, z + 0.5), vec(x + 1.84, 1.35, z + 0.6), 0.04, 0.04, OAK * 0.8, chip=0)
    k.solids.append(([vec(x + a, z + b) for a, b in ((-1.1, -0.7), (1.1, -0.7), (1.1, 0.7), (-1.1, 0.7))], -0.4, 0.4))


def build(k):
    k.part(COURT)
    k.turned(loft, (LOFT["x"][0], LOFT["z"][0]), LOFT_TURN)
    for piece in (corner, tower, way, stair, lines):
        piece(k)
    k.part("named_malt_house")
    mouth(k)
    malting(k)
    malt(k)
    yard(k)
    workbench(k)
    k.part(GROUND)
    paving(k)
    gutter(k)
