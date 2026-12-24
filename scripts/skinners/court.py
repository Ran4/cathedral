"""Skinners' Court after `skinners_court_001.png`: the dark way in under the malt-house, a drying loft with galleries on
one side, a tower of rough stone on the other, and between them a covered way with the stair and the hoist.

By the plan of the city: X, Y over the street, Z. In the city that climbs the court falls three metres from end to end.
So every part names the place it goes up with, and what stands on the ground there goes down below its own floor.
"""
from math import atan2, cos, degrees, hypot, pi, sin

import numpy as np

from mason import UP, Frame, Mason, noise, unit, vec
from porch import WICKER, basket, crate, flaked, straw, washed
from tower import OAK, PALE, STONE
from watch import LIME, RUBBLE, TILE, casement, framing, gable, pitch

RUBBLE, LIME, TILE, OAK = (np.array(v) for v in (RUBBLE, LIME, TILE, OAK))
# How far down the ground lies at most under what stands on one floor.
DEEP = -1.7
# The great piece of joinery, all on one level: the loft, the corner house, the covered way, the stair and the tower.
COURT = (124.0, 122.0)
LOFT = dict(x=(122.0, 131.6), z=(126.0, 132.4))
CORNER = dict(x=(115.6, 122.0), z=(124.6, 132.4))
TOWER = dict(x=(118.4, 122.6), z=(103.7, 108.4))
DECK, UPPER, EAVES, RISE = 4.0, 6.75, 9.4, 3.3
WAY = dict(x=(118.5, 121.3), eaves=6.25, rise=0.95)
LANDING = dict(x=(121.3, 123.6), z=(113.7, 116.3))
# The long side of the malt-house to the court, from its corner by the lodge, and where one goes in under it.
MALT = (134.590, 125.238, -95.0)
MOUTH = (-6.8, -1.0)
INWARD = 10.0

SOUTH, NORTH, EAST, WEST = 180.0, 0.0, 90.0, -90.0


class Court(Mason):
    """The mason's tools, and a list of what goes up with which place."""

    def __init__(self):
        super().__init__(35)
        self.parts = []

    def part(self, where):
        """What is made from here on goes up with one place of the plan, or with a house by its name."""
        self.parts.append((where, {name: len(b.p) for name, b in self.batches.items()}, len(self.solids)))

    def stand(self, x, z, low, high):
        """An upright box that stops a body."""
        self.solids.append(([vec(x[0], z[0]), vec(x[1], z[0]), vec(x[1], z[1]), vec(x[0], z[1])], low, high))


def facing(x, z, way):
    return Frame(x, z, way)


def stained(seed, dark=0.5):
    """Old lime: patches of other mixtures, damp from below and grey where the smoke goes."""
    def tone(p):
        q = np.stack([p[:, 0] * 0.8 + p[:, 2] * 0.8, p[:, 1], np.full(len(p), float(seed))], 1)
        patch = np.clip(noise(q * (0.45, 0.6, 1), seed) * 3, -1, 1) * 0.10
        return 1.0 + patch - dark * np.clip(noise(q * (0.9, 0.22, 1), seed + 2) * 1.4, 0, 0.7) - 0.12 * np.clip(noise(q * (3.1, 2.0, 1), seed + 4), 0, 1)
    return tone


def window(k, f, u, v, cols=2, rows=3, deep=0.17, tone=0.6, shut=False):
    """A window in a wall of timber and lime: a frame of oak, a sill and small panes in lead."""
    (a, b), (c, d) = u, v
    oak = OAK * tone
    for x in (a - 0.03, b + 0.03):
        k.beam(f.at(x, c - 0.10, -deep / 2 + 0.05), f.at(x, d + 0.10, -deep / 2 + 0.05), 0.14, deep + 0.10, oak, up=f.x, chip=0.006, ends=False)
    for y in (c - 0.03, d + 0.03):
        k.beam(f.at(a - 0.10, y, -deep / 2 + 0.06), f.at(b + 0.10, y, -deep / 2 + 0.06), deep + 0.12, 0.13, oak, chip=0.006)
    k.beam(f.at(a - 0.16, c - 0.12, 0.05), f.at(b + 0.16, c - 0.12, 0.05), 0.24, 0.07, oak * 1.1, chip=0.006)
    k.tint(k.glass, (1, 1, 1), 0)
    k.glass.face([f.at(x, y, -deep + 0.03) for x, y in ((a, c), (b, c), (b, d), (a, d))], f.z, [(0, 0), (1, 0), (1, 1), (0, 1)])
    for i in range(1, cols):
        x = a + (b - a) * i / cols
        k.beam(f.at(x, c, -deep + 0.07), f.at(x, d, -deep + 0.07), 0.055, 0.05, oak * 0.9, up=f.z, chip=0, ends=False)
    for j in range(1, rows):
        y = c + (d - c) * j / rows
        k.beam(f.at(a, y, -deep + 0.06), f.at(b, y, -deep + 0.06), 0.035, 0.035, oak * 0.8, up=f.z, chip=0, ends=False)
    if shut:
        for s in (-1, 1):
            wide = (b - a) / 2
            x = a - 0.08 - wide / 2 if s < 0 else b + 0.08 + wide / 2
            for i in range(3):
                z = x + wide * ((i + 0.5) / 3 - 0.5)
                k.beam(f.at(z, c - 0.02, 0.06), f.at(z, d + 0.02, 0.06), wide / 3 - 0.012, 0.03, oak * k.r.uniform(0.75, 1.2), up=f.z, chip=0)


def lath(k, f, u, v, seed, holes=(), base=LIME, dark=0.5):
    """A wall of lime on lath."""
    k.wall(k.lime, f, u, v, base, holes, step=0.55, wet=0.7, tone=stained(seed, dark))


def stones(k, f, u, v, holes=(), tone=1.0, seed=3):
    """A wall of rough stone."""
    k.wall(k.rubble, f, u, v, RUBBLE * tone, holes, step=0.6, tone=washed(seed, 1.2))


def studs(k, f, u, v, step=1.15, tone=0.55, brace=True):
    """The timbers of such a wall, with a brace at either end."""
    n = max(2, round((u[1] - u[0]) / step))
    half, middle = (u[1] - u[0]) / 2, (u[0] + u[1]) / 2
    posts = [-half + 0.1 + (2 * half - 0.2) * i / n for i in range(n + 1)]
    g = f.on(x=middle)
    oak = OAK * tone
    for x in posts:
        k.beam(g.at(x, v[0], 0.03), g.at(x, v[1], 0.03), 0.19, 0.10, oak * k.r.uniform(0.85, 1.12), up=g.z, chip=0.008)
    for y in (v[0] + 0.10, v[1] - 0.10):
        k.beam(g.at(-half - 0.04, y, 0.05), g.at(half + 0.04, y, 0.05), 0.21, 0.13, oak, up=g.z, chip=0.008)
    if brace:
        for a, b in ((posts[0], posts[1]), (posts[-1], posts[-2])):
            k.beam(g.at(a, v[0] + 0.2, 0.028), g.at(b, v[1] - 0.2, 0.028), 0.16, 0.09, oak * 0.95, up=g.z, chip=0)


def knee(k, f, x, y, z, out, up, wide=0.15, tone=0.6):
    """A bent brace in three pieces, from a post up to what it carries. `out` goes along X of the frame."""
    p = [(0.02 * np.sign(out), -up), (out * 0.28, -up * 0.42), (out * 0.62, -up * 0.10), (out, 0.0)]
    for a, b in zip(p, p[1:]):
        k.beam(f.at(x + a[0], y + a[1], z), f.at(x + b[0], y + b[1], z), wide, wide * 0.95, OAK * tone, up=f.z, chip=0.006)


def balusters(k, a, b, y, high=1.05, step=0.17, tone=0.62):
    """A rail with turned uprights from a to b, each as (x, z)."""
    a, b = vec(a[0], y, a[1]), vec(b[0], y, b[1])
    long = np.linalg.norm(b - a)
    oak = OAK * tone
    k.beam(a + UP * 0.10, b + UP * 0.10, 0.09, 0.09, oak, chip=0.004)
    k.beam(a + UP * high, b + UP * high, 0.13, 0.09, oak * 1.35, chip=0.006)
    n = max(1, round(long / step))
    for i in range(n + 1):
        p = a + (b - a) * i / n
        k.beam(p + UP * 0.12, p + UP * (high - 0.03), 0.045, 0.045, oak * k.r.uniform(0.8, 1.15), up=unit(b - a), chip=0, ends=False)


def floor(k, x, z, y, along="x", tone=0.75, wide=0.26):
    """Boards on a floor, and the dark underside."""
    oak = OAK * tone
    lo, hi = (z if along == "x" else x)
    for a in np.arange(lo, hi - 0.02, wide):
        b, down = min(a + wide - 0.012, hi), y - 0.035 - k.r.uniform(0, 0.007)
        ends = ((x[0], (a + b) / 2), (x[1], (a + b) / 2)) if along == "x" else (((a + b) / 2, z[0]), ((a + b) / 2, z[1]))
        k.beam(*(vec(p, down, q) for p, q in ends), b - a, 0.07, oak * k.r.uniform(0.75, 1.15), chip=0.006, cut=2.4)
    k.slab(k.oak, vec(x[0], y - 0.08, z[0]), vec(x[1], y - 0.08, z[0]), vec(x[1], y - 0.08, z[1]), vec(x[0], y - 0.08, z[1]), -UP, oak * 0.55, 2, None)


def joists(k, x, z, y, step=0.75, across="z", tone=0.5, deep=0.2):
    a = x if across == "z" else z
    n = max(1, round((a[1] - a[0]) / step))
    for i in range(n + 1):
        p = a[0] + (a[1] - a[0]) * i / n
        q = (vec(p, y, z[0]), vec(p, y, z[1])) if across == "z" else (vec(x[0], y, p), vec(x[1], y, p))
        k.beam(*q, 0.15, deep, OAK * tone * k.r.uniform(0.85, 1.1), chip=0.006)


def arched(k, f, middle, half, spring, rise, deep=0.5, tone=1.0, door=True):
    """A round doorway in a wall of rough stone: its stones, its sides and a dark door."""
    n = 8
    points = [(-half * cos(pi * i / n), spring + rise * sin(pi * i / n)) for i in range(n + 1)]
    k.voussoirs(f, middle, points, 0.26, 0.04, np.array(PALE) * 0.62 * tone, m=k.stone, jambs=0.0)
    k.reveal(k.rubble, f, middle, points, DEEP, deep, RUBBLE * 0.6 * tone, floor=False)
    if door:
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
    doors = [(2.1, 0.72, 1.75, 0.62), (6.7, 0.85, 1.55, 0.75)]
    left = 0.0
    for middle, half, spring, rise in doors:
        points = arched(k, inner, middle, half, spring, rise, 0.45)
        k.wall(k.rubble, inner, (left, middle + half + 1.1), (DEEP, DECK - 0.3), RUBBLE * 0.80, hole=(middle, points, DEEP), step=0.6)
        left = middle + half + 1.1
    stones(k, inner, (left, long), (DEEP, DECK - 0.3), tone=0.80)
    for e, g in ((0, f.on(turn=-90)), (1, f.on(x=long, turn=90))):
        side = (0, deep) if e == 0 else (-deep, 0)
        stones(k, g.on(z=-0.02), side, (DEEP, DECK - 0.3), tone=0.7)
    posts = [0.25, 3.05, 6.05, 9.2]
    for u in posts:
        g = f.on(x=u, z=-0.28)
        for y0, y1, w in ((DEEP, 0.35, 0.34), (0.35, 2.35, 0.26), (2.35, 2.62, 0.33)):
            n = max(1, round((y1 - y0) / 0.45))
            for i in range(n):
                a, b = y0 + (y1 - y0) * i / n, y0 + (y1 - y0) * (i + 1) / n
                k.block(g, (-w, w), (a + 0.004, b - 0.004), (-w, w), np.array(PALE) * 0.52 * k.r.uniform(0.85, 1.1), chip=0.02, worn=0.12, m=k.fine)
        k.beam(g.at(-0.75, 2.76, 0), g.at(0.75, 2.76, 0), 0.30, 0.26, OAK * 0.55)
        p = g.at(0, 0, 0)
        k.stand((p[0] - 0.34, p[0] + 0.34), (p[2] - 0.34, p[2] + 0.34), DEEP, 2.7)
    k.beam(f.at(0, 3.05, -0.28), f.at(long, 3.05, -0.28), 0.32, 0.34, OAK * 0.62, cut=2.6)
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
    lath(k, hall, (0, long), (DECK, UPPER - 0.2), 21, [(a, b, 5.0, 6.15) for a, b in lights] + [(*way, DECK, 6.05)], LIME * 0.8)
    for a, b in lights:
        window(k, hall, (a, b), (5.0, 6.15), 2, 3)
    k.slab(k.oak, hall.at(way[0], DECK, -0.12), hall.at(way[1], DECK, -0.12), hall.at(way[1], 6.05, -0.12), hall.at(way[0], 6.05, -0.12), hall.z, OAK * 0.3, 2, None)
    for x in way:
        k.beam(hall.at(x, DECK, 0.02), hall.at(x, 6.1, 0.02), 0.14, 0.16, OAK * 0.6, up=hall.z)
    studs(k, hall, (0, long), (DECK, UPPER - 0.2), 1.9, 0.5, False)
    top = [0.12, 2.45, 4.85, 7.2, 9.48]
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
    k.slab(k.oak, vec(x0, UPPER + 0.06, z0 - out), vec(x1, UPPER + 0.06, z0 - out), vec(x1, UPPER + 0.06, z0 + room), vec(x0, UPPER + 0.06, z0 + room), -UP, OAK * 0.35, 2, None)
    tall = [(0.95, 1.85), (3.05, 4.15), (5.45, 6.55), (7.75, 8.65)]
    lath(k, up, (0, long), (UPPER, EAVES), 22, [(a, b, 7.35, 8.85) for a, b in tall])
    studs(k, up, (0, long), (UPPER, EAVES), 1.2, 0.55)
    for a, b in tall:
        window(k, up, (a, b), (7.35, 8.85), 2, 4)
    # The end to the malt-house, which one sees first.
    stones(k, end, (0, wide), (DEEP, DECK - 0.1), [(3.9, 4.7, 1.5, 2.45)], 0.92, 5)
    casement(k, end, (3.9, 4.7), (1.5, 2.45), base=RUBBLE * 0.8, bars=True)
    k.beam(end.at(-0.05, DECK - 0.05, 0.05), end.at(wide + 0.05, DECK - 0.05, 0.05), 0.24, 0.26, OAK * 0.6, up=end.z)
    # Up there the gallery is open to this side too.
    lath(k, end, (0, wide - room), (DECK, UPPER), 23, [(1.6, 2.7, 4.95, 6.2)])
    studs(k, end, (0, wide - room), (DECK, UPPER), 1.2, 0.55)
    window(k, end, (1.6, 2.7), (4.95, 6.2), 3, 3)
    high = end.on(x=(out + 0.12) / 2)
    half = (wide + out + 0.12) / 2
    middle = high.on(x=wide / 2)
    lath(k, high, (-(out + 0.12) / 2, wide + (out + 0.12) / 2), (UPPER, EAVES), 24, [(1.2, 2.2, 7.4, 8.7), (4.6, 5.6, 7.4, 8.7)])
    window(k, high, (1.2, 2.2), (7.4, 8.7), 2, 4)
    window(k, high, (4.6, 5.6), (7.4, 8.7), 2, 4, shut=True)
    gable(k, k.lime, middle, half, EAVES, RISE, LIME * 0.92)
    n = 6
    framing(k, middle, half, UPPER, EAVES, [-half + 0.12 + (2 * half - 0.24) * i / n for i in range(n + 1)], RISE, 0.55)
    ridge = (z0 - out - 0.12 + z1) / 2
    pitch(k, (x0 - 3.0, ridge), (x1, ridge), half, EAVES, RISE, 0.5, (0.0, 0.4), TILE * (1.0, 0.92, 0.88), 5)
    # The back, to the lane behind.
    stones(k, back, (0, long), (DEEP, DECK - 0.1), [(2.0, 2.8, 1.6, 2.5), (6.6, 7.4, 1.6, 2.5)], 0.9, 8)
    for a in (2.0, 6.6):
        casement(k, back, (a, a + 0.8), (1.6, 2.5), base=RUBBLE * 0.8, bars=True)
    rows = [(a, a + 0.95, y, y + 1.2) for a in (1.4, 4.4, 7.3) for y in (4.8, 7.5)]
    lath(k, back, (0, long), (DECK - 0.1, EAVES), 25, rows)
    for a, b, y0, y1 in rows:
        window(k, back, (a, b), (y0, y1), 2, 3, shut=y0 < 6)
    studs(k, back, (0, long), (DECK - 0.1, UPPER), 1.2, 0.5)
    studs(k, back, (0, long), (UPPER, EAVES), 1.2, 0.5)
    # What stops a body.
    k.stand((x0, x1), (z0 + deep, z1), DEEP, EAVES + 1.4)
    k.stand((x0, x1), (z0 - out - 0.05, z0 + deep), DECK - 0.26, DECK)
    k.stand((x0, x1), (z0 + room - 0.05, z0 + deep), DECK, EAVES)
    k.stand((x0, x1), (z0 - out - 0.2, z0 + room), UPPER - 0.1, EAVES + 0.6)
    k.stand((x0 + 1.5, x1), (z0 - out + 0.05, z0 - out + 0.2), DECK, DECK + 1.1)
    k.stand((x1 - 0.12, x1 + 0.02), (z0 - out, z0 + room), DECK, DECK + 1.1)


def corner(k):
    """The house on the corner, half of stone, where the covered way comes in."""
    (x0, x1), (z0, z1) = CORNER["x"], CORNER["z"]
    f, west, back, east = facing(x1, z0, SOUTH), facing(x0, z0, WEST), facing(x0, z1, NORTH), facing(x1, z0 + 1.4, EAST)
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
            k.brick(f, tuple(sorted((u - 0.02 * s, u + far * s))), (y0 + 0.01, y1 - 0.01), (-0.25, 0.03), np.array(PALE) * k.r.uniform(0.50, 0.68))
    stones(k, west, (0, long), (DEEP, high), [(1.6, 2.5, 4.6, 5.8), (5.0, 5.9, 4.6, 5.8), (3.3, 4.1, 1.5, 2.4)], 1.0, 13)
    for u, v in (((1.6, 2.5), (4.6, 5.8)), ((5.0, 5.9), (4.6, 5.8)), ((3.3, 4.1), (1.5, 2.4))):
        casement(k, west, u, v, base=RUBBLE * 0.9, bars=v[0] < 3)
    stones(k, back, (0, wide), (DEEP, high), [(2.6, 3.6, 4.6, 5.8)], 0.95, 14)
    casement(k, back, (2.6, 3.6), (4.6, 5.8), base=RUBBLE * 0.9)
    stones(k, east, (0, 1.4), (DEEP, UPPER), (), 0.9, 15)
    # The upper floor of timber leans out on every side.
    over = 0.32
    for g, w, seed, holes in ((f.on(z=over), wide, 31, [(1.1, 2.1, 7.7, 9.1), (4.1, 5.1, 7.7, 9.1)]), (west.on(z=over), long, 32, [(1.5, 2.5, 7.7, 9.1), (4.9, 5.9, 7.7, 9.1)]),
                              (back.on(z=over), wide, 33, [(2.6, 3.6, 7.7, 9.1)]), (facing(x1, z1, EAST).on(z=over), long, 34, [(6.35, 7.25, 7.7, 9.0)])):
        lath(k, g, (-over, w + over), (high, eaves), seed, holes, LIME * 0.98)
        studs(k, g, (-over, w + over), (high, eaves), 1.15, 0.55)
        for a, b, c, d in holes:
            window(k, g, (a, b), (c, d), 2, 4, shut=seed == 32)
        for u in np.arange(0.2, w, 0.62):
            k.beam(g.at(u, high - 0.11, -over - 0.05), g.at(u, high - 0.11, 0.06), 0.15, 0.18, OAK * 0.55, chip=0.006)
        k.slab(k.oak, g.at(-over, high, -over), g.at(w + over, high, -over), g.at(w + over, high, 0), g.at(-over, high, 0), -UP, OAK * 0.35, 2, None)
    middle = (x0 + x1) / 2
    half = wide / 2 + over
    for g in (facing(middle, z0 - over, SOUTH), facing(middle, z1 + over, NORTH)):
        gable(k, k.lime, g, half, eaves, rise, LIME * 0.95)
        framing(k, g, half, high, eaves, [-half + 0.1, half - 0.1], rise, 0.55)
        for u in (-1.3, 0.0, 1.3):
            k.beam(g.at(u, eaves, 0.03), g.at(u, eaves + rise * (1 - abs(u) / half) - 0.2, 0.03), 0.17, 0.09, OAK * 0.55, up=g.z, chip=0)
    pitch(k, (middle, z0 - over), (middle, z1 + over), half, eaves, rise, 0.45, (0.42, 0.42), TILE * (0.95, 0.88, 0.85), 8)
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
            k.brick(f, (-0.02, far), (y0 + 0.01, y1 - 0.01), (-0.2, 0.03), np.array(PALE) * k.r.uniform(0.46, 0.66))
            k.brick(f, (wide - (0.87 - far), wide + 0.02), (y0 + 0.01, y1 - 0.01), (-0.2, 0.03), np.array(PALE) * k.r.uniform(0.46, 0.66))
        g = f.on(z=0.28)
        for u in np.arange(0.25, wide, 0.72):
            k.beam(g.at(u, high - 0.02, -0.5), g.at(u, high - 0.02, 0.08), 0.17, 0.2, OAK * 0.6)
        count = int((wide + 0.56) / 0.24)
        for i in range(count):
            u = -0.28 + (wide + 0.56) * (i + 0.5) / count
            k.beam(g.at(u, high + 0.08, 0), g.at(u, eaves, 0), (wide + 0.56) / count - 0.014, 0.05, OAK * k.r.uniform(0.42, 0.72), up=g.z, chip=0)
        k.beam(g.at(-0.3, high + 0.12, 0.05), g.at(wide + 0.3, high + 0.12, 0.05), 0.18, 0.14, OAK * 0.65, up=g.z)
        k.beam(g.at(-0.3, eaves - 0.1, 0.05), g.at(wide + 0.3, eaves - 0.1, 0.05), 0.18, 0.14, OAK * 0.65, up=g.z)
    middle, half = (x0 + x1) / 2, (x1 - x0) / 2 + 0.28
    for g in (facing(middle, z0 - 0.28, SOUTH), facing(middle, z1 + 0.28, NORTH)):
        gable(k, k.oak, g, half, eaves, rise, OAK * 0.5)
        k.beam(g.at(-half * 0.55, eaves + rise * 0.42, 0.04), g.at(half * 0.55, eaves + rise * 0.42, 0.04), 0.16, 0.1, OAK * 0.6, up=g.z)
    pitch(k, (middle, z0 - 0.28), (middle, z1 + 0.28), half, eaves, rise, 0.42, (0.35, 0.35), TILE * (0.9, 0.85, 0.85), 12)
    # A bay of boards, as big as somebody who looks out.
    f, _ = sides["east"]
    g = f.on(x=3.0, z=0.62)
    for a, b, h in ((-0.68, 0.68, g), ):
        window(k, h, (-0.45, 0.45), (5.15, 6.25), 2, 3, 0.12)
        for y0, y1 in ((4.35, 5.0), (6.36, 6.6)):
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
        k.beam(vec(x, DECK - 0.14, z0 - 0.3), vec(x, DECK - 0.14, z1 + 0.3), 0.28, 0.26, OAK * 0.58, cut=3.0)
    joists(k, (x0 - 0.08, x1 + 0.08), (z0 + 0.3, z1 - 0.3), DECK - 0.09, 0.8, "x", 0.5, 0.14)
    k.slab(k.oak, vec(x0, DECK - 0.03, z0), vec(x1, DECK - 0.03, z0), vec(x1, DECK - 0.03, z1), vec(x0, DECK - 0.03, z1), -UP, OAK * 0.32, 2, None)
    for turn, x, holes in ((EAST, x1, ((113.9, 115.2, DECK, 5.95), (118.6, 119.5, 5.0, 5.7), (121.4, 122.3, 5.0, 5.7), (110.4, 111.3, 5.0, 5.7))),
                           (WEST, x0, ((110.4, 111.3, 5.0, 5.7), (115.0, 115.9, 5.0, 5.7), (119.8, 120.7, 5.0, 5.7)))):
        f = facing(x, 0, turn)
        s = -1 if turn == EAST else 1
        n = round((z1 - z0) / 0.235)
        for i in range(n):
            z = z0 + (z1 - z0) * (i + 0.5) / n
            hole = next((h for h in holes if h[0] < z < h[1]), None)
            for a, b in ((DECK - 0.22, eaves + 0.05),) if hole is None else ((DECK - 0.22, hole[2]), (hole[3], eaves + 0.05)):
                if b - a > 0.25:
                    k.beam(f.at(s * z, a - k.r.uniform(0, 0.05), 0.02), f.at(s * z, b, 0.02), (z1 - z0) / n - 0.012, 0.045, OAK * k.r.uniform(0.40, 0.72), up=f.z, chip=0, ends=False)
        for y, w in ((DECK - 0.05, 0.2), (5.05, 0.11), (eaves - 0.08, 0.2)):
            k.beam(f.at(s * (z0 - 0.1), y, 0.08), f.at(s * (z1 + 0.1), y, 0.08), w, 0.1, OAK * 0.62, up=f.z, cut=3.0)
        for z in np.arange(z0 + 0.2, z1, 2.28):
            k.beam(f.at(s * z, DECK - 0.2, 0.07), f.at(s * z, eaves, 0.07), 0.18, 0.12, OAK * 0.62, up=f.z)
        for a, b, c, d in holes:
            if c > DECK:
                k.slab(k.oak, f.at(s * a, c, -0.1), f.at(s * b, c, -0.1), f.at(s * b, d, -0.1), f.at(s * a, d, -0.1), f.z, OAK * 0.10, 2, None)
            else:
                k.slab(k.oak, f.at(s * a, c, -0.3), f.at(s * b, c, -0.3), f.at(s * b, d, -0.3), f.at(s * a, d, -0.3), f.z, OAK * 0.10, 2, None)
    pitch(k, (middle, z0), (middle, z1), (x1 - x0) / 2, eaves, WAY["rise"], 0.42, (0.0, 0.0), TILE * (0.92, 0.86, 0.84), 15)
    # Struts from the stone at either end, and from the frame under the landing.
    for x in (x0 + 0.17, x1 - 0.17):
        for z, s in ((z0, 1), (z1, -1)):
            k.beam(vec(x, 2.35, z), vec(x, DECK - 0.24, z + s * 1.7), 0.2, 0.22, OAK * 0.55)
        for z, s in ((LANDING["z"][0] + 0.15, -1), (LANDING["z"][1] - 0.15, 1)):
            k.beam(vec(x, DEEP, z), vec(x, DECK - 0.26, z), 0.26, 0.26, OAK * 0.55 * k.r.uniform(0.9, 1.1), up=vec(1, 0, 0))
            k.beam(vec(x, 2.5, z), vec(x, DECK - 0.26, z + s * (1.3 if s < 0 else 1.9)), 0.17, 0.19, OAK * 0.55)
            k.stand((x - 0.14, x + 0.14), (z - 0.14, z + 0.14), DEEP, DECK - 0.26)
        a, b = LANDING["z"][0] + 0.15, LANDING["z"][1] - 0.15
        k.beam(vec(x, 0.5, a), vec(x, 3.2, b), 0.09, 0.17, OAK * 0.5, chip=0)
        k.beam(vec(x, 0.5, b), vec(x, 3.2, a), 0.09, 0.17, OAK * 0.5, chip=0)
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
        k.beam(vec(x, DECK - 0.38, z0 - 0.1), vec(x, DECK - 0.38, z1 + 0.1), 0.2, 0.24, OAK * 0.6)
    for z in (z0 + 0.12, z1 - 0.12):
        x = x1 - 0.12
        k.beam(vec(x, DEEP, z), vec(x, DECK + 1.15, z), 0.2, 0.2, OAK * 0.62, up=vec(1, 0, 0))
        k.stand((x - 0.12, x + 0.12), (z - 0.12, z + 0.12), DEEP, DECK)
        k.beam(vec(x, 2.7, z), vec(x - 1.0, DECK - 0.3, z), 0.13, 0.15, OAK * 0.55)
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
    go, up, a, b = 0.28, 0.2, z0 + 0.1, z0 + 1.65
    count = 19 + 4
    for i in range(count):
        x, y = x1 + go * i, DECK - up * (i + 1)
        k.beam(vec(x + go / 2, y - 0.03, a - 0.04), vec(x + go / 2, y - 0.03, b + 0.04), go + 0.05, 0.06, OAK * 0.95 * k.r.uniform(0.75, 1.15), chip=0.008)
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
    k.barrel(b, 0.24, 0.36, OAK * 0.9, n=14, solid=False)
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
        flaked(k, g, along, (0.55, roof - 0.02), lambda u, v: 0.05 + 0.16 * (v - 1.6), LIME * 0.62, seed, 0.11)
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
        for i in range(6):
            u = a + (b - a) * (i + 0.5) / 6
            k.beam(g.at(u, DEEP, -0.12), g.at(u, 2.5, -0.12), (b - a) / 6 - 0.012, 0.06, OAK * k.r.uniform(0.35, 0.6), up=g.z, chip=0)
        k.beam(g.at(a - 0.2, 2.6, 0.0), g.at(b + 0.2, 2.6, 0.0), 0.24, 0.2, OAK * 0.6, up=g.z)
    back = f.on(z=-INWARD, turn=180)
    stones(k, back, (-u0, -store), (DEEP, roof), (), 0.8, 63)
    stones(k, f, (u1, -0.02), (DEEP, roof), (), 0.9, 64)
    stones(k, back, (0.0, -u1), (DEEP, roof), (), 0.8, 65)
    far = f.on(x=0.0, turn=90)
    stones(k, far.on(z=0.02), (0.0, INWARD), (DEEP, roof), (), 0.8, 66)
    # The posts and the lintel that frame the court.
    for u, s in ((u0, 1), (u1, -1)):
        k.beam(f.at(u + 0.17 * s, DEEP, 0.10), f.at(u + 0.17 * s, 3.1, 0.10), 0.34, 0.34, OAK * 0.42, up=f.z, chip=0.02)
        knee(k, f, u + 0.34 * s, 3.05, 0.10, 1.0 * s, 1.0, 0.24, 0.42)
        k.stand(*sided(f, (u, u + 0.34 * s), (-0.07, 0.27)), DEEP, 3.1)
    k.beam(f.at(u0 - 0.4, 3.27, 0.10), f.at(u1 + 0.4, 3.27, 0.10), 0.40, 0.42, OAK * 0.42, up=f.z, chip=0.025, cut=3.0)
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
    k.beam(south.at(2.0, 2.75, 0.0), south.at(2.0, 2.75, 0.62), 0.05, 0.06, (1.4, 1.1, 1.0), chip=0, m=k.iron)
    k.beam(south.at(2.0, 2.35, 0.0), south.at(2.0, 2.72, 0.45), 0.03, 0.03, (1.4, 1.1, 1.0), chip=0, m=k.iron)
    p = south.at(2.0, 0, 0.56)
    k.lantern(Frame(p[0], p[2], 20, 2.74), 0.24)
    for j in range(5):
        r = 0.20 + 0.014 * j
        k.rope([south.at(3.0 + r * cos(a), 2.05 - 0.28 + r * 1.3 * sin(a), 0.07 + 0.012 * (j % 3)) for a in np.linspace(0, 2 * pi, 15)], 0.013)
    k.beam(south.at(3.0, 2.1, 0), south.at(3.0, 2.14, 0.2), 0.045, 0.045, OAK * 0.6, chip=0)
    for i, u in enumerate((-2.3, -2.75, -3.15)):
        hide(k, north.on(x=u, y=2.75, z=0.10 + 0.03 * i), 0.5, 1.35, (0.50, 0.38, 0.27), 71 + i, hung=True)
    k.beam(north.at(-3.6, 2.78, 0.12), north.at(-1.9, 2.78, 0.12), 0.05, 0.06, OAK * 0.55, chip=0)
    for i in range(6):
        u = -4.5 - 0.16 * i
        k.beam(north.at(u, DEEP, 0.42), north.at(u + k.r.uniform(-0.2, 0.2), k.r.uniform(2.2, 3.0), 0.05), 0.07, 0.07, OAK * k.r.uniform(0.4, 0.7), chip=0)


def sided(f, u, w):
    """The box round a piece of a frame, in the plan."""
    p = [f.at(a, 0, b) for a in u for b in w]
    return (min(q[0] for q in p), max(q[0] for q in p)), (min(q[2] for q in p), max(q[2] for q in p))


def malting(k):
    """The long blank side of the malt-house over the court: louvres for the malting floors, a gallery and a sack hoist."""
    f = Frame(*MALT).on(z=0.13)
    oak = OAK * 0.5
    for y, high in ((5.0, 1.25), (8.3, 1.15)):
        for i, u in enumerate(np.arange(-1.9, -43.5, -2.35)):
            if y > 6 and i in (3, 4, 5, 6):
                continue
            a, b = u - 0.72, u + 0.72
            k.slab(k.oak, f.at(a, y, 0.01), f.at(b, y, 0.01), f.at(b, y + high, 0.01), f.at(a, y + high, 0.01), f.z, OAK * 0.10, 2, None)
            for x in (a, b):
                k.beam(f.at(x, y - 0.08, 0.05), f.at(x, y + high + 0.08, 0.05), 0.12, 0.10, oak, up=f.z, chip=0)
            for v in (y - 0.04, y + high + 0.04):
                k.beam(f.at(a - 0.12, v, 0.06), f.at(b + 0.12, v, 0.06), 0.12, 0.13, oak * 1.1, up=f.z, chip=0)
            n = 6
            for j in range(n):
                v = y + high * (j + 0.5) / n
                k.beam(f.at(a + 0.05, v, 0.06), f.at(b - 0.05, v, 0.06), 0.03, 0.17, oak * k.r.uniform(0.7, 1.25), up=f.way(0, 0.75, 0.66), chip=0, ends=False)


# ---------------------------------------------------------------- the work
def hide(k, f, wide, high, base, seed, hung=False):
    """A hide, seen from both sides: no two edges are the same, and it is paler where it is scraped."""
    n = 18
    r = np.random.default_rng(seed)
    # The shape of a skin: narrow at the neck, wide at the belly, with the legs out at the corners.
    ring = []
    for i in range(n):
        a = 2 * pi * i / n
        legs = 0.16 * max(0, cos(2 * (a - pi / 4)) ** 2 * abs(sin(2 * a))) * 2
        s = 0.80 + legs + r.uniform(-0.05, 0.05)
        ring.append((wide / 2 * cos(a) * s * 1.05, (high / 2 * sin(a) * s * 1.05) - (high / 2 if hung else 0)))
    bend = lambda x, y: 0.05 * sin(x * 7 + seed) + 0.03 * sin(y * 5 + seed)
    middle = (0.0, -high / 2 if hung else 0.0)
    for s in (1, -1):
        k.tint(k.paper, np.array(base) * (1.0 if s > 0 else 0.8), 0.06)
        for (x0, y0), (x1, y1) in zip(ring, ring[1:] + ring[:1]):
            m0, m1 = ((x0 + middle[0]) / 2, (y0 + middle[1]) / 2), ((x1 + middle[0]) / 2, (y1 + middle[1]) / 2)
            at = lambda q: f.at(q[0], q[1], bend(*q) + 0.006 * s)
            k.paper.face([at(middle), at(m0), at(m1)], f.z * s, [(0, 0)] * 3, tones=[1.25, 1.12, 1.12])
            k.paper.face([at(m0), at((x0, y0)), at((x1, y1)), at(m1)], f.z * s, [(0, 0)] * 4, tones=[1.12, 0.72, 0.72, 1.12])
    return ring, bend


def frame(k, x, z, turn, base, seed):
    """A hide laced into a frame of poles that leans a little."""
    k.part((x, z))
    f = Frame(x, z, turn).on(pitch=-7)
    wide, high = 1.45, 1.85
    for u in (-wide / 2, wide / 2):
        k.pole(f.at(u, -0.1, 0), f.at(u, high + 0.2, 0), 0.045, OAK * 0.7, n=6)
    for y in (0.28, high):
        k.pole(f.at(-wide / 2 - 0.15, y, 0.05), f.at(wide / 2 + 0.15, y, 0.05), 0.04, OAK * 0.72, n=6)
    k.beam(f.at(-0.3, high * 0.95, -0.04), Frame(x, z, turn).at(-0.4, 0, -0.95), 0.05, 0.06, OAK * 0.6, chip=0)
    g = f.on(y=(high + 0.28) / 2)
    ring, bend = hide(k, g, wide * 0.86, (high - 0.28) * 0.92, base, seed)
    for u, v in ring[::1]:
        s = min((wide / 2) / max(abs(u), 1e-6), ((high - 0.28) / 2) / max(abs(v), 1e-6))
        k.rope([g.at(u, v, bend(u, v)), g.at(u * s, v * s, 0.0)], 0.006, n=3)
    a = Frame(x, z, turn)
    k.solids.append(([a.at(u, 0, w)[[0, 2]] for u, w in ((-0.85, -0.6), (0.85, -0.6), (0.85, 0.2), (-0.85, 0.2))], -0.5, 1.9))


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
    for i, (u, s, c) in enumerate(((-0.45, 0.62, (0.62, 0.45, 0.31)), (0.42, 0.5, (0.50, 0.36, 0.25)))):
        g = f.on(x=u, y=0.815, turn=20 * i + seed * 13)
        for j in range(3):
            k.heap(k.paper, g.on(y=0.05 * j, turn=35 * j), (s * (1 - 0.13 * j), 0.36 * (1 - 0.12 * j)), 0.11, np.array(c) * (0.75 + 0.18 * j), 12, 3, 0.35, seed * 7 + j + 3 * i)
    k.solid(f, (-long / 2, long / 2), (-wide / 2, wide / 2), (-0.5, 0.85))


def beamhouse(k, x, z, turn, seed=0):
    """The scraping beam: half a log that slopes down from two legs, with a wet hide over it."""
    k.part((x, z))
    f = Frame(x, z, turn)
    a, b = f.at(0, 1.05, -0.75), f.at(0, 0.12, 0.75)
    k.pole(a, b, 0.24, OAK * 0.62, n=9, thin=1.0)
    for s in (-1, 1):
        k.beam(f.at(0.10 * s, 0.95, -0.62), f.at(0.36 * s, -0.3, -0.75), 0.10, 0.10, OAK * 0.6, chip=0.006)
    k.tint(k.paper, (0.62, 0.46, 0.34), 0.03)
    axis = unit(b - a)
    up = np.cross(f.x, axis)
    up = up if up[1] > 0 else -up
    n = 8
    at = lambda t, e: a + (b - a) * t + (f.x * sin(e) + up * cos(e)) * (0.262 + 0.01 * sin(9 * t + 5 * e)) - UP * max(0, abs(e) - 1.5) * 0.16
    for i in range(5):
        for j in range(n):
            t0, t1 = 0.12 + 0.13 * i, 0.12 + 0.13 * (i + 1)
            e0, e1 = -2.1 + 4.2 * j / n, -2.1 + 4.2 * (j + 1) / n
            m = (e0 + e1) / 2
            for s in (1, -1):
                k.paper.face([at(t0, e0), at(t1, e0), at(t1, e1), at(t0, e1)], (f.x * sin(m) + up * cos(m)) * s, [(0, 0)] * 4, tones=[0.8 + 0.45 * cos(e) ** 2 for e in (e0, e0, e1, e1)])
    k.solid(f, (-0.4, 0.4), (-0.95, 0.95), (-0.5, 1.2))


def pelts(k, x, z, turn, long=2.4):
    """Pelts over a rail, with the hair on."""
    k.part((x, z))
    f = Frame(x, z, turn)
    for u in (-long / 2, long / 2):
        for s in (-1, 1):
            k.beam(f.at(u, -0.3, 0.42 * s), f.at(u, 1.52, -0.05 * s), 0.07, 0.07, OAK * 0.6, up=f.x, chip=0)
    k.pole(f.at(-long / 2 - 0.2, 1.46, 0), f.at(long / 2 + 0.2, 1.46, 0), 0.045, OAK * 0.75, n=6, thin=1.0)
    n = 11
    for i in range(n):
        u = -long / 2 + 0.16 + (long - 0.32) * i / (n - 1)
        c = np.array(((0.40, 0.27, 0.17), (0.52, 0.40, 0.28), (0.28, 0.20, 0.15), (0.60, 0.52, 0.42), (0.36, 0.25, 0.18))[i % 5])
        w, h = k.r.uniform(0.10, 0.15), k.r.uniform(0.62, 0.95)
        k.tint(k.paper, c, 0.08)
        for s in (-1, 1):
            rows = [(1.50, 0.7, 0.0), (1.40, 1.0, 0.07), (1.40 - h * 0.4, 1.12, 0.09), (1.40 - h * 0.8, 0.95, 0.075), (1.40 - h, 0.45, 0.05)]
            for (y0, a0, z0), (y1, a1, z1) in zip(rows, rows[1:]):
                for t0, t1 in ((-1, 0), (0, 1)):
                    q = [(u + w * a0 * t0, y0, s * (z0 + 0.03 * (1 - abs(t0)))), (u + w * a0 * t1, y0, s * (z0 + 0.03 * (1 - abs(t1)))),
                         (u + w * a1 * t1, y1, s * (z1 + 0.03 * (1 - abs(t1)))), (u + w * a1 * t0, y1, s * (z1 + 0.03 * (1 - abs(t0))))]
                    k.paper.face([f.at(*p) for p in q], f.way((t0 + t1) * 0.5, 0.1, s), [(0, 0)] * 4, tones=[0.7 if t0 else 1.2, 1.2 if t0 else 0.7, 1.2 if t0 else 0.7, 0.7 if t0 else 1.2])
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
        k.tint(k.rope_batch, np.array(c), 0.04)
        n, m = 6, 4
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
                for s in (1, -1):
                    k.rope_batch.face([v + side * 0.004 * s for v in q], side * s, uv, tones=shade)


def yard(k):
    """The work in the court. Everybody's way goes round it (`src/city/skinners/tests.rs`)."""
    pelts(k, 129.9, 118.3, 8)
    # Two wash the hides at the way in.
    k.part((130.4, 124.0))
    f = Frame(130.4, 124.0)
    k.barrel(f, 0.56, 0.52, OAK * 0.85, (0.34, 0.33, 0.30), 18)
    k.barrel(Frame(129.3, 124.55), 0.26, 0.42, OAK * 0.7, (0.30, 0.29, 0.26), 12)
    table(k, 125.9, 119.4, 100, seed=1)
    table(k, 116.6, 118.6, 82, 2.5, seed=2)
    beamhouse(k, 124.2, 121.6, 130)
    beamhouse(k, 122.6, 123.3, 115, 1)
    frame(k, 117.0, 122.6, -58, (0.72, 0.58, 0.43), 81)
    frame(k, 116.7, 115.4, -96, (0.66, 0.50, 0.36), 83)
    # Vats of lye by the tower, and the ash that goes into them.
    for x, z, r, h, c in ((123.9, 107.4, 0.62, 0.95, (0.30, 0.30, 0.27)), (124.0, 105.9, 0.55, 0.85, (0.36, 0.32, 0.24))):
        k.part((x, z))
        k.barrel(Frame(x, z), r, h, OAK * 0.75, c, 18)
    k.part((125.6, 106.6))
    k.heap(k.lime, Frame(125.6, 106.6), (0.75, 0.6), 0.42, (0.42, 0.42, 0.44), seed=9)
    # Under the stair, where nobody can stand.
    for x, z, s in ((124.6, 114.6, 0.7), (125.5, 114.7, 0.55)):
        k.part((x, z))
        crate(k, Frame(x, z), (-s / 2, s / 2), (0.0, s), (-s / 2, s / 2), OAK * 0.7)
        k.solid(Frame(x, z), (-s / 2, s / 2), (-s / 2, s / 2), (-0.5, s))
    for x, z, r, h, full in ((132.6, 118.55, 0.30, 0.44, (0.60, 0.50, 0.36)), (133.4, 118.75, 0.26, 0.34, None), (127.6, 125.3, 0.28, 0.40, (0.45, 0.33, 0.24))):
        k.part((x, z))
        basket(k, x, z, r, h, y=0.0, base=WICKER * 1.1, full=full)
        k.drum(Frame(x, z), r, (-0.4, h))


def lines(k):
    """The washing, and hides that dry over the heads of everybody."""
    linen, grey, brown, wine = (0.80, 0.74, 0.62), (0.52, 0.52, 0.50), (0.60, 0.48, 0.34), (0.30, 0.10, 0.10)
    line(k, (123.5, 3.95, 114.2), (131.2, 3.75, 125.5), [(0.20, 1.0, 1.05, brown), (0.33, 0.7, 0.85, linen), (0.43, 0.55, 0.7, linen), (0.55, 0.62, 0.95, linen), (0.68, 0.42, 0.6, grey), (0.76, 0.5, 0.8, wine), (0.88, 0.9, 1.0, brown)], 0.30, 5)
    line(k, (122.5, DECK + 2.0, 120.0), (122.4, DECK + 2.0, 125.2), [(0.3, 0.8, 0.8, linen), (0.6, 0.6, 0.7, grey)], 0.12, 6)


def drain(k):
    """The gutter down the middle of the court, each stone on the ground where it lies."""
    points = [(133.6, 121.9), (127.2, 121.0), (121.4, 119.0), (113.6, 116.8)]
    for (x0, z0), (x1, z1) in zip(points, points[1:]):
        long = hypot(x1 - x0, z1 - z0)
        n = round(long / 1.05)
        turn = degrees(atan2(-(z1 - z0), x1 - x0))
        for i in range(n):
            t = (i + 0.5) / n
            x, z = x0 + (x1 - x0) * t, z0 + (z1 - z0) * t
            k.part((x, z))
            f = Frame(x, z, turn + k.r.uniform(-1.5, 1.5))
            half = long / n / 2 - 0.01
            for v0, v1, y, tone in ((-0.36, -0.13, 0.035, 0.62), (0.13, 0.36, 0.035, 0.62), (-0.13, 0.13, 0.006, 0.26)):
                k.brick(f, (-half, half), (-0.12, y + k.r.uniform(-0.008, 0.008)), (v0, v1), STONE * np.array(tone * k.r.uniform(0.85, 1.12)), skip="d")


def build(k):
    k.part(COURT)
    for piece in (loft, corner, tower, way, stair, lines):
        piece(k)
    k.part("named_malt_house")
    mouth(k)
    malting(k)
    yard(k)
    drain(k)
