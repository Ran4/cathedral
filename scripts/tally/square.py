"""What is on the Tallage: the great balance and its house, the goods that wait for it, and two oxen.

All of it stands where no street goes (`features/vertikalitet/M7A_tallage_tally_cut.md`). What moves
of the balance is made by itself, round its pivot, and src/city/tally.rs hangs it up.
"""
from math import cos, pi, sin

import numpy as np

from bridge import CUT, WALL, lantern
from frame import DARK, Carpenter
from kit import UP, Frame, Mason, Side, noise, unit, vec

PLACE = (-213.5, 73.5)
# The wood here lies in the open and is seen close by: brown, and duller than that of the bridge.
OAK = vec(1.08, 1.02, 0.92)
OLD = vec(1.16, 1.07, 0.94)
SACKING = vec(0.43, 0.30, 0.185)
LINEN = vec(0.66, 0.54, 0.39)
CORD = vec(0.17, 0.115, 0.075)
TARRED = vec(0.105, 0.080, 0.060)
IRON = (1.4, 1.25, 1.1)
SHINGLE = vec(1.30, 1.22, 1.10)
# The balance: its post, and where the arm hangs. The scales hang low enough to be loaded.
POST = (-221.45, 42.6)
PIVOT = (-225.0, 3.28, 42.6)
ARM = 2.2
# The bale is heavier than what lies against it: how much lower its end hangs, for each metre out.
LEAN = 0.11
# The house of the balance, from corner to corner.
BOOTH = (-222.3, 33.4, -218.7, 36.4)


def here(x, z, turn=0.0, y=0.02):
    return Frame(x - PLACE[0], z - PLACE[1], turn, y)


def build(k):
    wood = Carpenter(k, Mason(k))
    frame(k, wood)
    booth(k, wood)
    plinth(k, here(-229.5, 40.9, 100))
    goods(k)
    pair = here(-223.6, 31.7, -25)
    ox(k, pair.on(-0.65, 0, 0, turn=4), (0.050, 0.037, 0.028), 11, nod=0.05, look=-0.16)
    ox(k, pair.on(0.65, 0, -0.12, turn=-3), (0.165, 0.112, 0.072), 12, nod=0.42, look=0.06)
    yoke(k, pair)


def chain(k, a, b, r=0.016, link=0.11, base=IRON, m=None):
    """Links that stand across each other in turn. The thick ones are closed at their ends."""
    m = m or k.iron
    a, b = np.asarray(a, float), np.asarray(b, float)
    long = np.linalg.norm(b - a)
    axis = (b - a) / long
    side = unit(np.cross(axis, vec(0, 0, 1) if abs(axis[2]) < 0.9 else vec(1, 0, 0)))
    other = np.cross(axis, side)
    n = max(1, round(long / link))
    for i in range(n):
        mid = a + axis * long * (i + 0.5) / n
        w = side if i % 2 else other
        half = long / n * 0.62
        for s in (-1, 1):
            k.pole(mid - axis * half * 0.8 + w * s * r * 1.7, mid + axis * half * 0.8 + w * s * r * 1.7, r * 0.75, base, m, 4 if r >= 0.02 else 3, 1.0, ends=False, spread=0.05)
            if r >= 0.02:
                k.pole(mid + axis * half * s * 0.9 - w * r * 2.1, mid + axis * half * s * 0.9 + w * r * 2.1, r * 0.75, base, m, 4, 1.0, ends=False, spread=0.05)


def frame(k, wood):
    """One post on a stone, with an arm that the balance hangs from."""
    x, z = POST[0] - PLACE[0], POST[1] - PLACE[1]
    px = PIVOT[0] - PLACE[0]
    f = Frame(0, z)
    k.block(f, (x - 0.44, x + 0.44), (-0.1, 0.36), (-0.44, 0.44), CUT * 0.8, 0.05, worn=0.3)
    k.solid(f, (x - 0.42, x + 0.42), (-0.42, 0.42), (-0.1, 0.36))
    k.beam((x, 0.3, z), (x, 5.05, z), 0.48, 0.48, OAK * 0.95, chip=0.04, cut=1.2, up=vec(0, 0, 1))
    k.solid(f, (x - 0.24, x + 0.24), (-0.24, 0.24), (0.3, 5.0))
    k.beam((x + 0.85, 4.46, z), (px - 0.6, 4.46, z), 0.40, 0.44, OAK, chip=0.045, cut=1.2)
    k.beam((x - 0.15, 3.30, z), (x - 1.15, 4.27, z), 0.24, 0.26, OAK * 0.9, chip=0.02)
    k.beam((x + 0.15, 3.65, z), (x + 0.72, 4.27, z), 0.2, 0.2, OAK * 0.9, chip=0.02)
    for s in (-1, 1):
        k.beam((x, 0.25, z + s * 0.38), (x, 1.75, z + s * 0.12), 0.2, 0.2, OAK * 0.85, up=vec(1, 0, 0), chip=0.02)
        k.pole((x, 4.95, z + s * 0.2), (px + 0.2, 4.69, z + s * 0.17), 0.022, IRON, k.iron, 6, 1.0)
        k.plain(k.iron, f, (px - 0.05, px + 0.05), (3.14, 3.74), tuple(sorted((s * 0.23, s * 0.26))), IRON)
        for y in (0.9, 2.2, 3.5, 4.85):
            k.plain(k.iron, f, (x - 0.255, x + 0.255), (y - 0.05, y + 0.05), tuple(sorted((s * 0.235, s * 0.255))), IRON)
            k.plain(k.iron, f, tuple(sorted((x + s * 0.235, x + s * 0.255))), (y - 0.05, y + 0.05), (-0.255, 0.255), IRON)
        for u in (px - 0.35, px + 0.35, x - 1.3):
            k.plain(k.iron, f, (u - 0.045, u + 0.045), (4.22, 4.70), tuple(sorted((s * 0.195, s * 0.215))), IRON)
    k.plain(k.iron, f, (px - 0.07, px + 0.07), (3.68, 3.78), (-0.28, 0.28), IRON)
    k.pole((px, PIVOT[1], z - 0.30), (px, PIVOT[1], z + 0.30), 0.05, IRON, k.iron, 8, 1.0)
    chain(k, (px, 4.26, z), (px, 3.74, z), 0.028, 0.17)
    # A spare weight behind the post, over the heads of the people.
    chain(k, (x + 0.7, 4.24, z), (x + 0.7, 3.2, z), 0.02, 0.13)
    weight(k, Frame(x + 0.7, z, 0, 2.78), 0.17, 0.32)
    # The scales swing here.
    for s in (-1, 1):
        k.solid(Frame(px + s * ARM, z), (-0.76, 0.76), (-0.74, 0.74), (0.25, 2.35))


def weight(k, f, r, h, base=(0.9, 0.8, 0.7)):
    """A cast weight with a ring on top."""
    k.tint(k.iron, base, 0.1)
    k.lathe(k.iron, f, [(0.0, 0.0), (r * 0.94, 0.0), (r, h * 0.08), (r, h * 0.72), (r * 0.82, h * 0.86), (r * 0.36, h * 0.94), (0.0, h * 0.95)], 10)
    n = 7
    for i in range(n):
        a, b = 2 * pi * i / n, 2 * pi * (i + 1) / n
        c = h * 0.95 + r * 0.42
        k.pole(f.at(r * 0.42 * cos(a), c + r * 0.42 * sin(a), 0), f.at(r * 0.42 * cos(b), c + r * 0.42 * sin(b), 0), r * 0.10, base, k.iron, 4, 1.0, ends=False)


def balance(k):
    """The arm with its two scales, round the pivot. It swings when something is weighed."""
    f = Frame()
    k.beam((-ARM - 0.28, -(ARM + 0.28) * LEAN, 0), (ARM + 0.28, (ARM + 0.28) * LEAN, 0), 0.24, 0.28, OAK * 0.92, chip=0.03, cut=0.9)
    for x in (-ARM - 0.12, -ARM + 0.12, -0.3, 0.3, ARM - 0.12, ARM + 0.12):
        k.plain(k.iron, f, (x - 0.035, x + 0.035), (x * LEAN - 0.158, x * LEAN + 0.158), (-0.135, 0.135), IRON)
    # The tongue that shows when it is level.
    k.beam((0, 0.1, 0.16), (-0.42 * LEAN, 0.42, 0.16), 0.05, 0.03, IRON, up=vec(0, 0, 1), chip=0, m=k.iron)
    # Lesser weights that hang along it.
    for x, long, r in ((-1.45, 0.12, 0.075), (-0.95, 0.2, 0.06), (0.8, 0.16, 0.07), (1.35, 0.1, 0.085)):
        at = x * LEAN
        chain(k, (x, at - 0.13, 0), (x, at - 0.16 - long, 0), 0.010, 0.07)
        weight(k, Frame(x, 0, 0, at - 0.18 - long - r * 2.4), r, r * 2)
    for s in (-1, 1):
        at = s * ARM * LEAN
        y = at - 2.46
        ring = vec(s * ARM, at - 0.70, 0)
        chain(k, vec(s * ARM, at - 0.14, 0), ring, 0.022, 0.13)
        if s < 0:
            # A square board for the goods, with a bale on it.
            for i in range(5):
                k.plain(k.oak, Frame(s * ARM, 0), (-0.72 + 0.29 * i, -0.72 + 0.29 * i + 0.27), (y - 0.05, y), (-0.7, 0.7), OLD * 0.9)
            for z in (-0.5, 0.5):
                k.beam((s * ARM - 0.74, y - 0.1, z), (s * ARM + 0.74, y - 0.1, z), 0.1, 0.1, OLD * 0.8, chip=0)
            for a in (-0.66, 0.66):
                for b in (-0.62, 0.62):
                    chain(k, ring, (s * ARM + a, y, b), 0.013, 0.12)
            bundle(k, Frame(s * ARM, 0, 8, y), (1.02, 0.62, 0.88), LINEN, 21)
        else:
            k.tint(k.iron, (1.6, 1.2, 0.8), 0.05)
            k.lathe(k.iron, Frame(s * ARM, 0, 0, y), [(0.0, -0.10), (0.42, -0.07), (0.62, 0.0), (0.66, 0.05), (0.63, 0.05), (0.42, -0.03), (0.0, -0.05)], 18)
            for i in range(4):
                a = pi / 4 + pi / 2 * i
                chain(k, ring, (s * ARM + 0.62 * cos(a), y + 0.04, 0.62 * sin(a)), 0.013, 0.12)
            for x, z, r, h in ((-0.2, 0.08, 0.19, 0.40), (0.22, -0.12, 0.16, 0.32), (0.14, 0.26, 0.12, 0.22)):
                weight(k, Frame(s * ARM + x, z, 0, y - 0.03), r, h)


def shingles(k, a, b, c, d, seed):
    """Split oak in rows, from the eaves `a`-`b` up to `d`-`c`."""
    a, b, c, d = (np.asarray(p, float) for p in (a, b, c, d))
    r = np.random.default_rng(seed)
    along = unit(b - a)
    up = np.cross(b - a, d - a if np.linalg.norm(d - a) > 0.1 else c - a)
    up = unit(up if up[1] > 0 else -up)
    rise = unit(np.cross(up, along))
    rise = rise if rise[1] > 0 else -rise
    long = float((d - a) @ rise)
    rows = round(long / 0.18)
    k.oak.brush, k.oak.shift = DARK * 0.5, np.zeros(2)
    under = [p - up * 0.03 for p in (a, b, c, d)]
    k.oak.face(under if np.linalg.norm(c - d) > 0.01 else under[:3], -up, [(0, 0), (1, 0), (1, -1), (0, -1)][: 4 if np.linalg.norm(c - d) > 0.01 else 3])
    for j in range(rows):
        t0, t1 = j / rows, min((j + 1.25) / rows, 1.0)
        p0, p1, q0, q1 = a + (d - a) * t0, b + (c - b) * t0, a + (d - a) * t1, b + (c - b) * t1
        wide = np.linalg.norm(p1 - p0)
        n = max(1, round(wide / 0.2))
        edge = np.sort(np.concatenate([[0, 1], (np.arange(1, n) + r.uniform(-0.25, 0.25, n - 1)) / n]))
        for e, g in zip(edge, edge[1:]):
            slip = rise * -r.uniform(0, 0.025) + up * r.uniform(0.018, 0.034)
            low = [p0 + (p1 - p0) * e + slip, p0 + (p1 - p0) * g + slip]
            top = [q0 + (q1 - q0) * g + up * 0.006, q0 + (q1 - q0) * e + up * 0.006]
            k.tint(k.oak, SHINGLE * r.choice([0.78, 0.95, 1.0, 1.12]), 0.12)
            flat = lambda p: ((p - a) @ along, -((p - a) @ rise))
            k.oak.face([*low, *top], up, [flat(p) for p in (*low, *top)])
            k.oak.face([low[0], low[1], low[1] - up * 0.03, low[0] - up * 0.03], -rise, [(0, 0), (0.2, 0), (0.2, 0.03), (0, 0.03)], tones=[0.5] * 4)


def booth(k, wood):
    """The house of the balance: a low wall, posts, an open hatch all round and a steep roof of
    shingles. The desks and the lamp of the clerks are inside."""
    x0, z0, x1, z1 = BOOTH
    x0, x1, z0, z1 = x0 - PLACE[0], x1 - PLACE[0], z0 - PLACE[1], z1 - PLACE[1]
    mason = wood.mason
    f = Frame()
    # Nobody reaches in over the board, to the shelf and the lamp.
    k.solid(f, (x0 - 0.05, x1 + 0.05), (z0 - 0.05, z1 + 0.05), (-0.1, 2.4))
    sides = [
        (Side((0, 0, z0), (1, 0, 0), (0, 0, -1)), (x0, x1)), (Side((0, 0, z1), (1, 0, 0), (0, 0, 1)), (x0, x1)),
        (Side((x0, 0, 0), (0, 0, 1), (-1, 0, 0)), (z0, z1)), (Side((x1, 0, 0), (0, 0, 1), (1, 0, 0)), (z0, z1)),
    ]
    for s, u in sides:
        mason.wall(k.wall, s, u, (-0.1, 0.96), base=WALL * 0.9, foot=0, seed=91, step=0.5)
        back = Side(s.at(0, 0, -0.32), s.along, -s.out)
        mason.wall(k.wall, back, u, (0.0, 0.96), base=WALL * 0.6, seed=92, step=0.9)
        # The board to lean and write on, the rail under the eaves, and short braces.
        k.beam(s.at(u[0] - 0.06, 1.01, -0.12), s.at(u[1] + 0.06, 1.01, -0.12), 0.56, 0.09, OLD, chip=0.015, cut=1.5)
        wood.rail(s, (u[0] - 0.05, u[1] + 0.05), 2.42, 0.24, 0.22, OAK * 0.85, -0.10)
        for e, way in ((u[0] + 0.1, 1), (u[1] - 0.1, -1)):
            wood.brace(s, (e + way * 0.05, 1.95), (e + way * 0.42, 2.34), 0.12, 0.12, OAK * 0.85, -0.10)
    for x in (x0 + 0.13, (x0 + x1) / 2, x1 - 0.13):
        for z in (z0 + 0.13, z1 - 0.13):
            k.beam((x, 1.04, z), (x, 2.40, z), 0.24, 0.24, OAK * 0.85, up=vec(0, 0, 1), chip=0.025)
    # The roof: hipped and steep, with a short ridge and boards over its corners.
    e, eave, rise = 0.5, 2.38, 2.2
    a, b, c, d = vec(x0 - e, eave, z0 - e), vec(x1 + e, eave, z0 - e), vec(x1 + e, eave, z1 + e), vec(x0 - e, eave, z1 + e)
    m, h = (z0 + z1) / 2, (z1 - z0) / 2 + 0.05
    p, q = vec(x0 + h, eave + rise, m), vec(x1 - h, eave + rise, m)
    for i, ring in enumerate(((a, b, q, p), (b, c, q, q), (c, d, p, q), (d, a, p, p))):
        shingles(k, *ring, 93 + i)
    for u, v in ((p, q), (a, p), (d, p), (b, q), (c, q)):
        k.beam(u + UP * 0.03, v + UP * 0.03, 0.2, 0.05, SHINGLE * 0.8, chip=0.01, cut=1.0)
    k.solid(f, (x0 - e, x1 + e), (z0 - e, z1 + e), (eave, eave + 0.5))
    k.solid(f, (x0 + 0.4, x1 - 0.4), (z0 + 0.6, z1 - 0.6), (eave + 0.5, eave + rise))
    # Inside: the floor, two desks with open books, a small balance, a shelf of rolls and boxes, and the lamp.
    k.tint(k.oak, OLD * 0.5, 0.05)
    k.oak.quad((x0, 0.04, z0), (x1, 0.04, z0), (x1, 0.04, z1), (x0, 0.04, z1), normal=UP)
    for x, z, turn in ((x0 + 0.85, z0 + 0.42, 0), (x1 - 0.85, z0 + 0.45, 4), (x0 + 0.42, z1 - 1.0, 90)):
        g = Frame(x, z, turn, 1.06)
        k.plain(k.oak, g, (-0.32, 0.32), (0, 0.05), (-0.22, 0.24), OLD * 0.8)
        for s in (-1, 1):
            k.plain(k.cloth, g.on(s * 0.13, 0.06, 0, roll=s * 9), (-0.13, 0.13), (0, 0.025), (-0.17, 0.17), vec(0.62, 0.54, 0.40), spread=0.05)
    for i in range(15):
        w = (x1 - x0 - 0.3) / 15
        k.plain(k.oak, Frame(x0 + 0.15 + w * (i + 0.5), z1 - 0.2, 0, 1.04), (-w / 2 + 0.003, w / 2 - 0.003), (0, 1.36), (-0.02, 0.02), OLD * 1.25, spread=0.2, skip="ud")
    g = Frame((x0 + x1) / 2 - 0.55, z0 + 0.15, 0, 1.06)
    for x, r in ((0, 0.055), (0.16, 0.045), (0.29, 0.036), (0.40, 0.028)):
        weight(k, g.on(x, 0, 0), r, r * 2, (2.4, 1.7, 0.9))
    for i in range(3):
        y = 1.35 + 0.33 * i
        k.beam((x0 + 0.5, y, z1 - 0.42), (x1 - 0.5, y, z1 - 0.42), 0.3, 0.035, OLD * 0.7, chip=0)
        x = x0 + 0.6
        while x < x1 - 0.7:
            w = k.r.uniform(0.09, 0.26)
            if k.r.random() < 0.55:
                k.pole((x + w / 2, y + 0.07, z1 - 0.55), (x + w / 2, y + 0.07, z1 - 0.3), 0.05, vec(0.50, 0.42, 0.29), k.cloth, 7, 1.0)
            else:
                k.plain(k.oak, Frame(x, z1 - 0.42, 0, y + 0.018), (0, w), (0, k.r.uniform(0.12, 0.26)), (-0.12, 0.12), OAK * k.r.uniform(0.5, 1.0))
            x += w + k.r.uniform(0.02, 0.1)
    lantern(k, vec((x0 + x1) / 2 + 0.3, 2.0, m), eave + 0.3)
    # A great chain on each corner post, as the old picture has it.
    for i, (x, z) in enumerate(((x0 - 0.05, z0 + 0.13), (x0 - 0.05, z1 - 0.13))):
        chain(k, (x, 2.2, z), (x, 1.15 - 0.1 * i, z), 0.02, 0.13)


def plinth(k, f):
    """The block that the sealed weights of the town stand on, with the greatest of them."""
    y = -0.05
    for i, h in enumerate((0.34, 0.30, 0.32)):
        w = 0.62 - 0.03 * i
        cut = -0.1 if i % 2 else 0.12
        for a, b in ((-w, cut), (cut, w)):
            k.block(f, (a + 0.004, b - 0.004), (y + 0.003, y + h - 0.003), (-w * 0.86, w * 0.86), CUT * 0.70, 0.03, worn=0.2)
        y += h
    k.block(f, (-0.68, 0.68), (y, y + 0.13), (-0.6, 0.6), CUT * 0.76, 0.035)
    top = y + 0.13
    k.tint(k.iron, (1.5, 1.2, 0.9), 0.05)
    k.lathe(k.iron, f.on(-0.12, top, 0), [(0.30, 0.0), (0.33, 0.05), (0.27, 0.12), (0.29, 0.40), (0.34, 0.46), (0.34, 0.50), (0.27, 0.50), (0.0, 0.48)], 16)
    for a in (0, pi):
        k.pole(f.on(-0.12, top, 0).at(0.29 * cos(a), 0.36, 0.05), f.on(-0.12, top, 0).at(0.29 * cos(a), 0.36, -0.05), 0.05, IRON, k.iron, 6)
    weight(k, f.on(0.42, top, 0.18), 0.13, 0.26)
    weight(k, f.on(0.42, top, -0.2), 0.10, 0.2)
    k.solid(f, (-0.66, 0.66), (-0.58, 0.58), (-0.1, top + 0.45))
    for x, z, r in ((0.95, 0.1, 0.17), (0.92, -0.32, 0.15), (1.28, -0.08, 0.13)):
        weight(k, f.on(x, -0.02, z), r, r * 2)
    k.solid(f, (0.72, 1.42), (-0.5, 0.3), (-0.1, 0.45))


# Goods.


def lines(cords, n):
    """Where the corners of a side lie, from -1 to 1: at its cords, and close to its edges."""
    if n < 8:
        inner = (1 / 3,) if cords == 2 else (0.42,)
        half = [*inner, 0.84, 1.0]
    else:
        half = [1 / 3 if cords == 2 else 0.30, 0.62, 0.89, 1.0]
    return np.array([-v for v in reversed(half)] + [0.0] + half)


def bundle(k, f, size, base=SACKING, seed=1, cords=(2, 1), soft=0.085, m=None, n=8):
    """A bale: cloth or wool sewn into canvas and corded hard, so that it swells between the cords. Its
    ends are folded in like those of a parcel."""
    m = m or k.sack
    keep, k.r = k.r, np.random.default_rng(seed)
    half = np.array(size) / 2
    k.tint(m, base, 0.10)
    across = [half[0] * (2 * (i + 1) / (cords[0] + 1) - 1) for i in range(cords[0])]
    deep = [half[2] * (2 * (i + 1) / (cords[1] + 1) - 1) for i in range(cords[1])]
    shift = k.r.uniform(-9, 9, 3)
    squeeze = lambda at, places: np.max([np.exp(-(((at - c) / 0.085) ** 2)) for c in places], axis=0)

    def skin(p):
        """Places on the box, from its middle: rounded, swollen, and drawn in under the cords."""
        s = p / half
        s = s / (np.abs(s) ** 7).sum(1, keepdims=True) ** (1 / 7)
        t = s * half
        lump = 0.040 * noise(t * 2.1 + shift, seed) + 0.026 * noise(t * 5.0 + shift, seed + 1)
        tight = np.maximum(squeeze(t[:, 0], across), squeeze(t[:, 2], deep))
        belt = np.exp(-((t[:, 1] / 0.08) ** 2)) * (np.maximum(np.abs(s[:, 0]), np.abs(s[:, 2])) > 0.9)
        # The ends are folded in from their corners.
        fold = np.exp(-(((np.abs(s[:, 1]) - np.abs(s[:, 2])) / 0.13) ** 2)) * (np.abs(s[:, 0]) > 0.93) * (np.abs(s[:, 1]) > 0.25)
        fat = 1 + lump + soft * (0.45 - 0.95 * np.maximum(tight, belt)) - 0.035 * fold
        # It has settled: broad at the foot, and nothing goes down into what it lies on.
        out = t * fat[:, None]
        out[:, 1] = np.maximum(out[:, 1], -half[1])
        dark = (1 - 0.30 * np.maximum(tight, belt)) * (1 - 0.40 * fold) * (0.66 + 0.34 * np.clip((s[:, 1] + 1) / 0.8, 0, 1)) * (1 + 0.16 * noise(t * 1.6 - shift, seed + 2))
        return out, dark

    place = lambda q: f.at(q[0], q[1] + half[1], q[2])
    for out, along, counts in (((1, 0, 0), (0, 0, 1), (cords[1], 1)), ((-1, 0, 0), (0, 0, 1), (cords[1], 1)), ((0, 0, 1), (1, 0, 0), (cords[0], 1)), ((0, 0, -1), (1, 0, 0), (cords[0], 1)), ((0, 1, 0), (1, 0, 0), (cords[0], cords[1]))):
        out, along = np.array(out, float), np.array(along, float)
        up = np.cross(out, along)
        up = up if up.sum() > 0 else -up
        us, vs = lines(counts[0], n), lines(counts[1], n)
        lu, lv = float(np.abs(along) @ half), float(np.abs(up) @ half)
        flat = np.array([out * half + along * u * lu + up * v * lv for u in us for v in vs])
        p, dark = skin(flat)
        e = 0.03
        side = np.cross(skin(flat + along * e)[0] - skin(flat - along * e)[0], skin(flat + up * e)[0] - skin(flat - up * e)[0])
        side *= np.sign(side @ out)[:, None]
        at = lambda i, j: i * len(vs) + j
        for i in range(len(us) - 1):
            for j in range(len(vs) - 1):
                c = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]
                q = [place(p[a]) for a in c]
                way = np.cross(q[2] - q[0], q[3] - q[1])
                if np.linalg.norm(way) < 1e-9:
                    continue
                way = way if way @ f.way(*side[c].sum(0)) > 0 else -way
                m.face(q, way, [(us[i + a] * lu, -vs[j + b] * lv) for a, b in ((0, 0), (1, 0), (1, 1), (0, 1))], [f.way(*side[a]) for a in c], [dark[a] for a in c])
    rise, top = ((-0.96, -0.4, 0.1, 0.6, 0.93), (-0.9, -0.45, 0.0, 0.45, 0.9)) if n >= 8 else ((-0.96, 0.0, 0.8), (-0.8, 0.0, 0.8))
    x, y, z = half
    for c in across:
        path = [(c, v * y, -z) for v in rise] + [(c, y, v * z) for v in top] + [(c, v * y, z) for v in reversed(rise)]
        cord(k, f, skin(np.array(path))[0], half[1])
    for c in deep:
        path = [(-x, v * y, c) for v in rise] + [(v * x, y, c) for v in top] + [(x, v * y, c) for v in reversed(rise)]
        cord(k, f, skin(np.array(path))[0], half[1])
    turn = (-0.9, -0.3, 0.3, 0.9) if n >= 8 else (-0.8, 0.0, 0.8)
    path = [(v * x, 0, -z) for v in turn] + [(x, 0, v * z) for v in turn] + [(-v * x, 0, z) for v in turn] + [(-x, 0, -v * z) for v in turn]
    path = np.array([*path, path[0]])
    cord(k, f, skin(path)[0], half[1])
    # The knot, where they meet, and its loose ends.
    c = across[0] if across else 0.0
    knot = skin(np.array([(c, y, deep[0] if deep else 0.0)]))[0][0]
    k.plain(k.rope_batch, f.on(knot[0], knot[1] + half[1] + 0.005, knot[2], turn=35), (-0.045, 0.045), (0, 0.045), (-0.035, 0.035), CORD, skip="d")
    for way in (-1, 1):
        a = k.r.uniform(0.2, 0.9) * way
        ends = [(c, y, knot[2]), (c + 0.10 * a, y, knot[2] + 0.12 * way), (c + 0.22 * a, y, knot[2] + 0.2 * way)]
        cord(k, f, skin(np.array(ends))[0], half[1], 0.012)
    k.r = keep


def cord(k, f, way, lift, r=0.019):
    """A rope that lies tight on a bale: a ridge of two faces."""
    m = k.rope_batch
    k.tint(m, CORD, 0.12)
    out = way / np.linalg.norm(way * (1.0, 1.4, 1.0), axis=1, keepdims=True)
    run = 0.0
    side = np.array([unit(np.cross(way[min(i + 1, len(way) - 1)] - way[max(i - 1, 0)], out[i])) for i in range(len(way))])
    at = lambda i, s, h: f.at(*(way[i] + side[i] * s * r + out[i] * h + (0, lift, 0)))
    for i in range(len(way) - 1):
        step = float(np.linalg.norm(way[i + 1] - way[i]))
        for s in (-1, 1):
            q = [at(i, s, -0.008), at(i + 1, s, -0.008), at(i + 1, 0, r * 1.25), at(i, 0, r * 1.25)]
            normals = [f.way(*(side[j] * s * a + out[j] * b)) for j, a, b in ((i, 1, 0.3), (i + 1, 1, 0.3), (i + 1, 0, 1), (i, 0, 1))]
            m.face(q, sum(normals), [(0, -run), (0, -run - step), (0.035, -run - step), (0.035, -run)], normals)
        run += step


def sack(k, f, r, h, base=LINEN, seed=3):
    """A full sack, tied at the neck."""
    n, rings = 18, 11
    keep, k.r = k.r, np.random.default_rng(seed + 500)
    k.tint(k.sack, base, 0.12)
    shift, phase = k.r.uniform(-9, 9, 3), k.r.uniform(0, 6, 3)
    way = 2.4 * seed
    slump = k.r.uniform(0.35, 0.75)

    def skin(a, t):
        """The angle round it, and how far up: it sags at the foot, draws in slowly under the cord, and
        the mouth stands out like a frill."""
        body = 1.05 - 0.55 * np.maximum(0.24 - t, 0) ** 1.2 * 2.2 - 0.30 * np.maximum(t - 0.24, 0) ** 2
        neck = np.clip((t - 0.52) / 0.33, 0, 1)
        fat = body * (1 - neck**1.7 * 0.70) + np.clip((t - 0.86) / 0.14, 0, 1) * 0.24
        pleat = np.clip((t - 0.45) / 0.35, 0, 1)
        fat = fat * (1 + pleat * (0.13 * np.cos(6 * a + phase[0]) + 0.07 * np.cos(4 * a + phase[1])))
        x, y, z = np.cos(a), t, np.sin(a)
        q = np.stack([x * 1.1, y * 2.6, z * 1.1], 1)
        fat = fat * (1 + (0.16 * noise(q + shift, seed) + 0.07 * noise(q * 2.7 + shift, seed + 1)) * (1 - 0.7 * neck))
        lean = r * slump * t**2.2
        high = h * (t - 0.06 * np.clip(1 - np.abs(t - 0.45) / 0.45, 0, 1) * np.cos(a - way))
        return np.stack([r * fat * x + lean * np.cos(way), high, r * 0.86 * fat * z + lean * np.sin(way)], 1)

    ts = np.array([0, 0.06, 0.17, 0.30, 0.43, 0.55, 0.66, 0.76, 0.84, 0.88, 0.94, 1.0])
    a, t = (v.ravel() for v in np.meshgrid(2 * pi * np.arange(n + 1) / n, ts))
    p = skin(a, t)
    side = np.cross(skin(a, np.minimum(t + 0.015, 1)) - skin(a, np.maximum(t - 0.015, 0)), skin(a + 0.08, t) - skin(a - 0.08, t))
    side *= np.sign((side * np.stack([np.cos(a), 0 * a, np.sin(a)], 1)).sum(1) + 1e-9)[:, None]
    dark = (0.62 + 0.38 * np.clip(t / 0.28, 0, 1)) * (1 - 0.35 * np.exp(-(((t - 0.85) / 0.05) ** 2))) * (1 + 0.14 * noise(p * 3 + shift, seed + 2))
    for i in range(rings):
        for j in range(n):
            c = [i * (n + 1) + j, i * (n + 1) + j + 1, (i + 1) * (n + 1) + j + 1, (i + 1) * (n + 1) + j]
            q = [f.at(*p[v]) for v in c]
            way_ = np.cross(q[2] - q[0], q[3] - q[1])
            if np.linalg.norm(way_) < 1e-9:
                continue
            nn = [f.way(*side[v]) for v in c]
            way_ = way_ if way_ @ sum(unit(v) for v in nn) > 0 else -way_
            k.sack.face(q, way_, [(a[v] * r, -t[v] * h) for v in c], nn, [dark[v] for v in c])
    neck = r * slump * 0.86**2.2
    k.lashing(f.at(neck * cos(way), h * 0.86, neck * sin(way)), UP, r * 0.34, 0.05, CORD * 1.3)
    k.r = keep


def crate(k, f, size, base=OLD, lid=True, irons=True):
    """A chest of boards with battens, bound in iron."""
    w, h, d = size
    n = max(2, round(h / 0.2))
    for i in range(n):
        y0, y1 = h * i / n + 0.004, h * (i + 1) / n - 0.004
        e = k.r.uniform(-0.006, 0.006)
        k.plain(k.oak, f, (-w / 2 + e, w / 2 + e), (y0, y1), (-d / 2 - e, d / 2 - e), base, spread=0.14, skip="ud", grain=0)
    if lid:
        m = max(2, round(d / 0.22))
        for i in range(m):
            k.plain(k.oak, f, (-w / 2 - 0.02, w / 2 + 0.02), (h, h + 0.03), (-d / 2 + d * i / m + 0.003, -d / 2 + d * (i + 1) / m - 0.003), base * 1.08, spread=0.14, skip="d", grain=0)
    for x in (-w * 0.36, w * 0.36):
        for s in (-1, 1):
            k.plain(k.iron if irons else k.oak, f, (x - 0.03, x + 0.03), (0, h + 0.032), tuple(sorted((s * d / 2, s * (d / 2 + 0.014)))), IRON if irons else base * 0.8)
        k.plain(k.iron if irons else k.oak, f, (x - 0.03, x + 0.03), (h + 0.03, h + 0.042), (-d / 2 - 0.014, d / 2 + 0.014), IRON if irons else base * 0.8)


def jar(k, f, r, h, base, full=False):
    """An oil jar with a neck, two ears and a cloth tied over the mouth."""
    k.tint(k.clay, np.asarray(base) * 1.7, 0.08)
    # A foot, a belly without edges, and a lip.
    form = [(0.0, 0.0), (0.44, 0.0), (0.46, 0.035), (0.42, 0.06), *((0.44 + 0.56 * sin(pi / 2 * t) ** 0.9, 0.06 + 0.44 * t) for t in np.linspace(0.12, 1, 6)),
            *((0.42 + 0.58 * cos(pi / 2 * t) ** 0.8, 0.50 + 0.38 * t) for t in np.linspace(0.18, 0.98, 6)), (0.40, 0.94), (0.50, 0.98), (0.50, 1.0), (0.38, 1.0), (0.34, 0.9)]
    k.lathe(k.clay, f, [(r * a, h * b) for a, b in form], 20)
    for s in (-1, 1):
        p = [f.at(s * r * a, h * b, 0) for a, b in ((0.42, 0.93), (0.72, 0.95), (0.86, 0.86), (0.80, 0.76))]
        for a, b in zip(p, p[1:]):
            k.pole(a, b, r * 0.075, np.asarray(base) * 1.6, k.clay, 6, 1.0, ends=False, spread=0.0)
    if full:
        k.tint(k.cloth, LINEN * 0.9, 0.1)
        k.lathe(k.cloth, f, [(r * 0.60, h * 0.92), (r * 0.55, h * 1.0), (r * 0.40, h * 1.035), (0.0, h * 1.05)], 12)
        k.lashing(f.at(0, h * 0.94, 0), UP, r * 0.54, 0.03)


def basket(k, f, r, h, base=(1.9, 1.45, 1.0), n=22, rows=9):
    """Wicker: rods that go over and under the stakes."""
    m = k.oak
    k.tint(m, np.asarray(base) * 0.55, 0.05)
    k.lathe(m, f, [(r * 0.78 - 0.02, 0.0), (r - 0.02, h)], n)
    k.lathe(m, f, [(r - 0.035, h), (r * 0.80 - 0.03, 0.05), (0.0, 0.05)], n)
    for i in range(rows):
        t = (i + 0.5) / rows
        c = r * (0.78 + 0.22 * t)
        k.tint(m, base, 0.18)
        for j in range(n):
            a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
            out = [c + 0.012 * (1 if (i + e) % 2 else -0.4) for e in (j, j + 1)]
            hh = h / rows * 0.5
            q = [f.at(out[0] * cos(a), h * t - hh, out[0] * sin(a)), f.at(out[1] * cos(b), h * t - hh, out[1] * sin(b)),
                 f.at(out[1] * cos(b), h * t + hh, out[1] * sin(b)), f.at(out[0] * cos(a), h * t + hh, out[0] * sin(a))]
            m.face(q, f.way(cos(a), 0, sin(a)), [(j * 0.1, -t), (j * 0.1 + 0.1, -t), (j * 0.1 + 0.1, -t - 0.05), (j * 0.1, -t - 0.05)],
                   [f.way(cos(a), -0.4, sin(a)), f.way(cos(b), -0.4, sin(b)), f.way(cos(b), 0.5, sin(b)), f.way(cos(a), 0.5, sin(a))])
    for j in range(n):
        a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
        k.pole(f.at(r * cos(a), h, r * sin(a)), f.at(r * cos(b), h, r * sin(b)), 0.022, base, m, 5, 1.0, ends=False, spread=0.1)


def cart(k, f, base=OLD):
    """A carrier's cart tipped on its shafts. X is the way it goes."""
    for z in (-0.55, 0.55):
        k.beam(f.at(-1.5, 0.80, z), f.at(1.35, 0.72, z), 0.11, 0.13, base, chip=0.012, cut=1.2)
        k.beam(f.at(1.2, 0.72, z), f.at(3.0, 0.14, z * 0.72), 0.09, 0.10, base, chip=0.012, cut=1.2)
    for i in range(9):
        x = -1.45 + 0.31 * i
        k.plain(k.oak, f.on(x, 0.875 - 0.028 * (x + 1.5), 0), (0, 0.29), (0, 0.035), (-0.66, 0.66), base * 1.05, spread=0.16)
    for z in (-0.66, 0.66):
        k.beam(f.at(-1.5, 1.28, z * 1.06), f.at(1.3, 1.20, z * 1.06), 0.06, 0.08, base, chip=0.008)
        for x in np.linspace(-1.4, 1.2, 6):
            k.beam(f.at(x, 0.80, z), f.at(x, 1.27, z * 1.06), 0.05, 0.05, base, up=f.x, chip=0)
    for s in (-1, 1):
        k.wheel(f.on(-0.25, 0.62, s * 0.82), 0.58, base * 0.95)
    k.pole(f.at(-0.25, 0.62, -0.9), f.at(-0.25, 0.62, 0.9), 0.06, base * 0.8, n=8, thin=1.0)
    k.solid(f, (-1.55, 1.4), (-0.95, 0.95), (0, 2.15))
    k.solid(f, (1.4, 3.05), (-0.6, 0.6), (0, 0.7))


def pile(k, f, seed, base=(SACKING, LINEN, LINEN), high=(0.75, 0.70, 0.62), n=8):
    """Two bales and one on top of them."""
    bundle(k, f.on(-0.62, 0, 0), (1.15, high[0], 1.0), base[0], seed, n=n)
    bundle(k, f.on(0.62, 0, 0.05, turn=5), (1.1, high[1], 1.05), base[1] * 0.9, seed + 1, n=n)
    bundle(k, f.on(0.0, max(high[:2]) - 0.02, 0.0, turn=-7), (1.25, high[2], 0.95), base[2], seed + 2, n=n)
    k.solid(f, (-1.25, 1.25), (-0.6, 0.65), (0, max(high[:2]) + high[2]))


def goods(k):
    """What is far from where people stop has bales with fewer corners."""
    r = k.r
    brown = vec(0.20, 0.135, 0.080)
    # What frames the balance for whoever comes in from the east: the great heap before the warehouse.
    h = here(-229.6, 33.7, 4)
    crate(k, h, (1.5, 0.82, 1.0), OAK * 0.75)
    crate(k, h.on(-0.1, 0.86, 0.02, turn=4), (1.25, 0.62, 0.85), OLD)
    bundle(k, h.on(-0.05, 1.53, 0, turn=-5), (1.2, 0.5, 0.82), LINEN, 41)
    crate(k, h.on(-1.62, 0, 0.1, turn=-3), (1.45, 0.92, 1.0), OLD * 0.8)
    bundle(k, h.on(-1.6, 0.96, 0.1, turn=6), (1.25, 0.62, 0.95), brown, 42)
    k.solid(h, (-2.4, 0.78), (-0.55, 0.65), (0, 2.02))
    g = here(-228.2, 32.15, -14)
    bundle(k, g, (1.25, 0.60, 0.95), TARRED, 43)
    bundle(k, g.on(0.05, 0.59, 0.05, turn=14), (1.0, 0.45, 0.8), TARRED * 1.7, 44)
    k.solid(g, (-0.68, 0.68), (-0.52, 0.55), (0, 1.05))
    g = here(-229.7, 31.3, 8)
    bundle(k, g, (1.35, 0.80, 1.0), SACKING * 1.15, 45)
    bundle(k, g.on(-0.05, 0.79, 0.02, turn=-11), (1.1, 0.52, 0.85), LINEN * 0.9, 46)
    k.solid(g, (-0.72, 0.72), (-0.55, 0.55), (0, 1.32))
    g = here(-231.35, 31.6, -6)
    bundle(k, g, (1.25, 0.72, 1.0), brown * 1.2, 47)
    bundle(k, g.on(0.05, 0.71, 0, turn=9), (1.05, 0.55, 0.8), SACKING, 48)
    k.solid(g, (-0.68, 0.68), (-0.55, 0.55), (0, 1.28))
    for x, z, rad, high, base in ((-227.0, 31.25, 0.34, 1.0, (0.105, 0.043, 0.025)), (-226.92, 32.15, 0.27, 0.74, (0.050, 0.040, 0.032)), (-227.6, 30.75, 0.25, 0.66, (0.085, 0.046, 0.028)), (-226.5, 31.75, 0.29, 0.82, (0.125, 0.068, 0.039))):
        jar(k, here(x, z, r.uniform(0, 180)), rad, high, base, full=z > 31.5)
    k.solid(here(-227.02, 31.5), (-0.86, 0.84), (-1.02, 0.94), (0, 0.98))
    for x, z, rad, high in ((-228.6, 29.95, 0.36, 0.80), (-229.35, 29.75, 0.33, 0.92), (-228.85, 29.25, 0.34, 0.74), (-230.05, 29.95, 0.35, 0.78)):
        sack(k, here(x, z, 70 * x), rad, high, LINEN * r.uniform(0.72, 0.95), int(-40 * x) % 97)
    k.solid(here(-229.35, 29.65), (-1.05, 1.1), (-0.72, 0.68), (0, 0.86))
    # On the other side of the way to the balance, before its house.
    pile(k, here(-220.35, 30.2, -6), 34)
    basket(k, here(-219.05, 31.75), 0.38, 0.76)
    k.drum(here(-219.05, 31.75), 0.40, (0, 0.78))
    g = here(-220.35, 32.15, 5)
    crate(k, g, (1.0, 0.58, 0.7), OLD * 0.85)
    bundle(k, g.on(-0.05, 0.62, 0, turn=-8), (0.82, 0.40, 0.6), brown * 1.5, 38)
    k.solid(g, (-0.52, 0.52), (-0.37, 0.37), (0, 1.03))
    sack(k, here(-219.45, 32.45, 30), 0.29, 0.78, LINEN * 0.9, 39)
    k.drum(here(-219.45, 32.45), 0.33, (0, 0.8))
    # Behind the heap: bales on rails, sacks upright on a board, and casks for the salt.
    p = here(-230.3, 38.2, -12)
    for i in range(3):
        k.beam(p.at(-1.5, 0.09, -0.6 + 0.6 * i), p.at(1.5, 0.09, -0.6 + 0.6 * i), 0.14, 0.16, OLD * 0.8, chip=0.01)
    pile(k, p.on(0, 0.17, 0), 71)
    k.solid(p, (-1.5, 1.5), (-0.68, 0.68), (0, 0.4))
    b = here(-229.3, 44.4, 3)
    for z in (-0.3, 0.3):
        k.beam(b.at(-1.3, 0.08, z), b.at(1.3, 0.08, z), 0.5, 0.06, OLD, chip=0)
    for i in range(4):
        sack(k, b.on(-1.0 + 0.66 * i, 0.11, 0.12 * (-1) ** i, turn=30 * i), 0.31, r.uniform(0.92, 1.08), LINEN * r.uniform(0.8, 1.05), 60 + i)
    k.solid(b, (-1.35, 1.35), (-0.55, 0.55), (0, 1.05))
    for x, z in ((-230.9, 41.6), (-231.75, 42.1), (-231.05, 42.55)):
        k.barrel(here(x, z), 0.36, 0.92, OLD)
    k.barrel(here(-231.3, 42.05, 0, 0.94), 0.34, 0.86, OLD * 1.1)
    # Round the balance and before the hatch of its house: what is to be weighed next.
    g = here(-222.95, 35.35, 84)
    bundle(k, g.on(-0.55, 0, 0), (1.0, 0.66, 0.78), SACKING * 1.1, 91)
    bundle(k, g.on(-0.5, 0.65, 0.02, turn=9), (0.85, 0.42, 0.66), LINEN, 92)
    crate(k, g.on(0.52, 0, 0), (0.95, 0.62, 0.72), OAK * 0.8)
    sack(k, g.on(0.42, 0.65, 0, turn=20), 0.27, 0.66, LINEN * 0.85, 93)
    k.solid(g, (-1.08, 1.02), (-0.42, 0.42), (0, 1.12))
    g = here(-225.2, 44.9, -5)
    pile(k, g, 94, (brown, SACKING, LINEN), (0.62, 0.66, 0.5))
    k.barrel(here(-223.35, 44.7), 0.34, 0.88, OLD)
    k.barrel(here(-222.7, 45.2), 0.31, 0.8, OLD * 0.85)
    basket(k, here(-226.95, 45.0), 0.38, 0.72)
    k.drum(here(-226.95, 45.0), 0.40, (0, 0.74))
    g = here(-226.0, 39.7, 24)
    for x, z, rad, high in ((-0.62, 0.05, 0.31, 0.88), (0.0, 0.18, 0.33, 0.78), (0.58, -0.02, 0.29, 0.92), (0.02, -0.45, 0.30, 0.70)):
        sack(k, g.on(x, 0, z, turn=80 * x), rad, high, LINEN * r.uniform(0.75, 1.0), int(97 + 10 * x))
    k.solid(g, (-0.92, 0.86), (-0.72, 0.48), (0, 0.9))
    # By the foot of the arch: a cart with pale bales, as the old picture has it, and two casks.
    c = here(-228.3, 68.3, 8)
    cart(k, c, OLD * 0.9)
    for x, y, z, turn in ((-1.0, 0.92, -0.32, 2), (-1.0, 0.92, 0.33, -3), (-0.15, 0.90, -0.33, 1), (-0.15, 0.90, 0.32, 4), (0.70, 0.88, -0.32, -4), (0.70, 0.88, 0.33, 2), (-0.62, 1.30, -0.05, 9), (0.28, 1.29, 0.06, -7), (-0.2, 1.67, 0.0, 14)):
        bundle(k, c.on(x, y, z, turn=turn), (0.80, 0.40, 0.60), LINEN * r.uniform(1.15, 1.45), int(100 + 10 * x + 7 * z + 20 * y), cords=(2, 1), n=6)
    for x, z in ((-230.9, 66.3), (-230.15, 65.95)):
        k.barrel(here(x, z), 0.36, 0.92, OLD * 0.9)
    # North of the street: a loaded cart, and what has come off the last one.
    c = here(-208.1, 29.6, -90)
    cart(k, c)
    bundle(k, c.on(-0.85, 0.92, 0.0, turn=2), (1.1, 0.70, 1.08), SACKING * 1.1, 31, n=6)
    bundle(k, c.on(0.42, 0.88, 0.02, turn=-3), (1.05, 0.66, 1.05), LINEN * 0.95, 32, n=6)
    bundle(k, c.on(-0.35, 1.58, 0.0, turn=8), (1.3, 0.55, 1.0), LINEN, 33, n=6)
    basket(k, here(-205.6, 32.2), 0.42, 0.82)
    k.drum(here(-205.6, 32.2), 0.44, (0, 0.85))
    pile(k, here(-204.6, 30.6, -8), 81, (SACKING, brown, LINEN), n=6)
    g = here(-207.5, 33.6, 10)
    crate(k, g.on(-0.72, 0, 0), (1.35, 0.72, 0.95), OLD * 0.9)
    bundle(k, g.on(0.72, 0, 0.04, turn=4), (1.2, 0.72, 1.0), SACKING, 84, n=6)
    bundle(k, g.on(-0.62, 0.77, 0, turn=6), (1.15, 0.5, 0.82), LINEN * 0.95, 85, n=6)
    k.solid(g, (-1.42, 1.36), (-0.52, 0.6), (0, 1.28))
    c = here(-205.0, 61.4, 96)
    cart(k, c, OLD * 0.85)
    bundle(k, c.on(-0.85, 0.92, 0.0, turn=-2), (1.1, 0.62, 1.05), LINEN, 98, n=6)
    bundle(k, c.on(0.40, 0.88, 0.0, turn=3), (1.1, 0.66, 1.05), LINEN * 0.92, 99, n=6)
    bundle(k, c.on(-0.25, 1.50, 0.0, turn=-6), (1.35, 0.5, 0.95), LINEN * 1.05, 100, n=6)
    # Beside the great stone.
    s = here(-204.0, 55.6, 15)
    crate(k, s, (1.2, 0.7, 0.8), OLD * 0.9)
    bundle(k, s.on(1.35, 0, 0.1, turn=12), (1.1, 0.68, 0.95), SACKING, 87, n=6)
    bundle(k, s.on(0.1, 0.74, 0, turn=-9), (1.0, 0.5, 0.7), LINEN * 0.92, 88, n=6)
    k.solid(s, (-0.65, 1.95), (-0.45, 0.62), (0, 1.22))


# Oxen.


def loft(k, m, f, rings, n=12, base=(1, 1, 1), tone=None, caps=True, parts=1, swell=None):
    """A skin over rings. A ring is (centre, half breadth, half height, along) with `along` the way out.
    Between two rings it is drawn in `parts`, and `swell` says how far bones and flesh lift it. The
    hair runs along the rings' way."""
    rows = np.array([(*c, w, h, *unit(vec(*axis))) for c, w, h, axis in rings], float)
    if parts > 1:
        # A smooth line through every ring.
        slope = np.gradient(rows, axis=0)
        fine = []
        for i in range(len(rows) - 1):
            for t in np.arange(parts) / parts:
                fine.append((2 * t**3 - 3 * t**2 + 1) * rows[i] + (t**3 - 2 * t**2 + t) * slope[i] + (3 * t**2 - 2 * t**3) * rows[i + 1] + (t**3 - t**2) * slope[i + 1])
        rows = np.array([*fine, rows[-1]])
    turn = 2 * pi * np.arange(n) / n
    grid = np.empty((len(rows), n, 3))
    for i, row in enumerate(rows):
        axis = unit(row[5:])
        side = unit(np.cross(UP if abs(axis[1]) < 0.95 else vec(0, 0, 1), axis))
        up = np.cross(axis, side)
        w, h = np.maximum(row[3:5], 0.004)
        grid[i] = row[:3] + np.outer(w * np.cos(turn), side) + np.outer(h * np.sin(turn), up)
    away = grid - rows[:, None, :3]
    if swell:
        far = np.linalg.norm(away, axis=2, keepdims=True)
        grid = grid + away / far * np.array([[swell(p) for p in ring] for ring in grid])[..., None]
    along = np.gradient(grid, axis=0)
    around = np.roll(grid, -1, 1) - np.roll(grid, 1, 1)
    normals = np.cross(around, along)
    normals *= np.sign(np.sum(normals * away, 2, keepdims=True))
    m.brush, m.shift = np.asarray(base, float), k.r.uniform(0, 1, 2)
    shade = tone or (lambda p: 1.0)
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(rows[:, :3], axis=0), axis=1))])
    girth = max(1, round(pi * float(np.mean(rows[:, 3:5].sum(1))) / m.tile)) * m.tile
    for i in range(len(rows) - 1):
        for j in range(n):
            t = (j + 1) % n
            c = [(i, j), (i, t), (i + 1, t), (i + 1, j)]
            nn = [normals[a] for a in c]
            u = (j / n * girth, (j + 1) / n * girth)
            uv = [(u[0], run[i]), (u[1], run[i]), (u[1], run[i + 1]), (u[0], run[i + 1])]
            axis = unit(rows[i, 5:])
            if abs(unit(sum(nn)) @ axis) > 0.6 and abs(axis[1]) < 0.5:
                # Where it closes behind, the hair hangs straight down.
                uv = [(grid[a][0], -grid[a][1]) for a in c]
            m.face([f.at(*grid[a]) for a in c], f.way(*sum(nn)), uv,
                   [f.way(*v) for v in nn], [shade(grid[a]) for a in c])
    if caps:
        for ring, row, s in ((grid[0], rows[0], -1), (grid[-1], rows[-1], 1)):
            m.face([f.at(*p) for p in ring], f.way(*unit(row[5:]) * s), [(p[0], -p[1]) for p in ring], tones=[shade(p) for p in ring])


class Bent:
    """A frame where what is before the shoulders hangs down by `nod` and goes aside by `look`."""

    def __init__(self, f, nod, look):
        self.f, self.nod, self.look, self.way = f, nod, look, f.way

    def at(self, x, y, z):
        far = min(max((z - 0.85) / 0.85, 0), 1.2) ** 1.25
        return self.f.at(x + self.look * far, y - self.nod * far, z - 0.18 * self.nod * far)


def ox(k, stand, colour, seed, nod=0.0, look=0.0):
    """A heavy ox at rest. Z is the way it looks."""
    f = Bent(stand, nod, look)
    colour = np.asarray(colour, float)
    m = k.hide

    def swell(p):
        """The bones under the skin: hips, shoulder blades, ribs, the ridge of the back, and folds."""
        x, y, z = abs(p[0]), p[1], p[2]
        lump = lambda a, b, c, wide, high: high * np.exp(-(((x - a) / wide[0]) ** 2 + ((y - b) / wide[1]) ** 2 + ((z - c) / wide[2]) ** 2))
        out = lump(0.26, 1.36, -0.60, (0.085, 0.08, 0.075), 0.095) + lump(0.12, 1.36, -0.97, (0.06, 0.08, 0.06), 0.06)
        out -= lump(0.20, 1.40, -0.80, (0.09, 0.09, 0.08), 0.035)
        out += lump(0.33, 1.15, 0.60, (0.2, 0.26, 0.15), 0.045) + lump(0.0, 1.5, 0.62, (0.12, 0.2, 0.22), 0.04)
        out -= lump(0.34, 1.22, -0.36, (0.2, 0.13, 0.12), 0.06) + lump(0.33, 1.12, 0.36, (0.2, 0.3, 0.08), 0.025)
        out += 0.010 * sin(z * 34) * np.exp(-(((z - 0.05) / 0.28) ** 2) - ((y - 1.02) / 0.22) ** 2)
        return out + 0.012 * float(noise([(p[0] * 7, p[1] * 7, p[2] * 5)], seed + 3)[0])

    def tone(p):
        spot = float(noise([(p[0] * 2.2, p[1] * 2.2, p[2] * 1.6)], seed)[0])
        return (1.0 + 0.22 * spot) * (0.72 + 0.28 * min(max((p[1] - 0.45) / 0.9, 0), 1))

    ahead = (0, 0, 1)
    body = [((0, 1.13, -1.03), 0.10, 0.16, ahead), ((0, 1.12, -0.98), 0.24, 0.28, ahead), ((0, 1.09, -0.80), 0.345, 0.37, ahead), ((0, 1.05, -0.50), 0.365, 0.375, ahead),
            ((0, 0.99, -0.12), 0.40, 0.415, ahead), ((0, 0.99, 0.25), 0.395, 0.425, ahead), ((0, 1.07, 0.58), 0.355, 0.50, ahead), ((0, 1.12, 0.82), 0.29, 0.44, ahead),
            ((0, 1.18, 1.00), 0.21, 0.32, (0, 0.18, 1)), ((0, 1.25, 1.20), 0.145, 0.215, (0, 0.2, 1)), ((0, 1.29, 1.34), 0.12, 0.16, (0, 0.1, 1))]
    loft(k, m, f, body, 22, colour, tone, parts=3, swell=swell)
    # A short head with a broad brow and a broad muzzle.
    head = [((0, 1.39, 1.25), 0.115, 0.09, (0, -0.55, 0.85)), ((0, 1.34, 1.35), 0.150, 0.145, (0, -0.65, 0.75)), ((0, 1.25, 1.44), 0.128, 0.140, (0, -0.72, 0.7)),
            ((0, 1.15, 1.52), 0.098, 0.112, (0, -0.74, 0.68)), ((0, 1.06, 1.59), 0.108, 0.100, (0, -0.74, 0.68)), ((0, 1.015, 1.625), 0.085, 0.075, (0, -0.74, 0.68))]
    loft(k, m, f, head, 14, colour * 0.92, tone, parts=2)
    loft(k, m, f, [((0, 1.045, 1.615), 0.100, 0.082, (0, -0.7, 0.7)), ((0, 1.005, 1.655), 0.075, 0.055, (0, -0.7, 0.7))], 10, colour * 0.3 + 0.03)
    for s in (-1, 1):
        # Horns out, forwards and up at the tip.
        p = [(0.09, 1.415, 1.27), (0.22, 1.44, 1.28), (0.35, 1.44, 1.33), (0.44, 1.49, 1.42), (0.475, 1.60, 1.48)]
        for i, (a, b) in enumerate(zip(p, p[1:])):
            r0 = 0.046 * (1 - i * 0.22)
            k.pole(f.at(s * a[0], a[1], a[2]), f.at(s * b[0], b[1], b[2]), r0, (0.27, 0.22, 0.145) if i < 3 else (0.06, 0.05, 0.045), k.plain_, 7, 0.76, ends=i == 3, spread=0.02)
        loft(k, m, f, [((s * 0.12, 1.35, 1.25), 0.03, 0.045, (s, -0.1, -0.1)), ((s * 0.20, 1.335, 1.235), 0.028, 0.06, (s, -0.1, -0.1)), ((s * 0.27, 1.31, 1.22), 0.01, 0.02, (s, -0.1, -0.1))], 7, colour * 0.8, tone)
        k.pole(f.at(s * 0.128, 1.29, 1.415), f.at(s * 0.146, 1.29, 1.418), 0.022, (0.02, 0.018, 0.015), k.plain_, 7, 1.0, spread=0.0)
        # Legs: the joints of the fore ones bend forwards and those of the hind ones back.
        step = 0.07 * s
        fore = [((s * 0.22, 0.92, 0.66), 0.125, 0.19), ((s * 0.215, 0.70, 0.68), 0.092, 0.125), ((s * 0.205, 0.47, 0.70 + step), 0.066, 0.075), ((s * 0.205, 0.40, 0.705 + step), 0.062, 0.070),
                ((s * 0.205, 0.17, 0.69 + step), 0.040, 0.047), ((s * 0.205, 0.10, 0.70 + step), 0.056, 0.062), ((s * 0.205, 0.075, 0.71 + step), 0.066, 0.078), ((s * 0.205, 0.0, 0.725 + step), 0.074, 0.092)]
        hind = [((s * 0.22, 1.00, -0.74), 0.14, 0.26), ((s * 0.23, 0.78, -0.78), 0.110, 0.175), ((s * 0.225, 0.56, -0.90 - step), 0.058, 0.100), ((s * 0.22, 0.47, -0.93 - step), 0.048, 0.078),
                ((s * 0.22, 0.18, -0.83 - step), 0.038, 0.047), ((s * 0.22, 0.10, -0.81 - step), 0.058, 0.064), ((s * 0.22, 0.075, -0.80 - step), 0.066, 0.078), ((s * 0.22, 0.0, -0.785 - step), 0.074, 0.092)]
        for leg in (fore, hind):
            # It begins inside the body, so that the flesh of the thigh has no edge.
            (x, y, z), w, d = leg[0]
            root = ((x * 0.62, y + 0.24, z), w * 0.45, d * 0.45)
            loft(k, m, f, [(c, w, d, (0, -1, 0.0)) for c, w, d in (root, *leg[:7])], 10, colour * 0.80, tone, caps=False, parts=2)
            loft(k, m, f, [(c, w, d, (0, -1, 0.0)) for c, w, d in leg[6:]], 9, (0.07, 0.06, 0.05))
    for i in range(9):
        a = -0.08 + 0.02 * i
        k.pole(f.at(a, 1.455, 1.27), f.at(a * 1.5 + k.r.uniform(-0.02, 0.02), 1.31 + k.r.uniform(-0.03, 0.03), 1.44), 0.022, colour * k.r.uniform(0.7, 1.2), m, 5, 0.3, spread=0.1)
    # The tail with its tuft, and the loose skin under the neck.
    p = [(0, 1.28, -1.02), (0, 1.16, -1.10), (0.02, 0.85, -1.12), (0.03, 0.62, -1.11), (0.03, 0.38, -1.12)]
    for i, (a, b) in enumerate(zip(p, p[1:])):
        k.pole(f.at(*a), f.at(*b), 0.026 if i < 3 else 0.055, colour * (0.8 if i < 3 else 0.35), m, 6, 0.85 if i < 3 else 0.35, spread=0.02)
    loft(k, m, f, [((0, 0.98, 1.16), 0.022, 0.12, ahead), ((0, 0.86, 0.98), 0.035, 0.16, ahead), ((0, 0.74, 0.78), 0.04, 0.12, ahead), ((0, 0.70, 0.6), 0.02, 0.05, ahead)], 8, colour * 0.8, tone)
    k.solid(stand, (-0.40, 0.40), (-1.15, 1.72), (0, 1.5))


def yoke(k, f):
    """The bar over both necks, with a bow round each and the chain for the load."""
    k.solid(f, (-1.1, 1.1), (-1.3, 1.75), (0, 1.5))
    k.beam(f.at(-1.05, 1.56, 1.02), f.at(1.05, 1.56, 1.02), 0.16, 0.17, OAK, chip=0.03, cut=0.7)
    for s in (-1, 1):
        bow = [(0.255, 1.56), (0.255, 1.08), *((0.255 * cos(a), 1.08 - 0.27 * sin(a)) for a in np.linspace(0, pi, 9)[1:-1]), (-0.255, 1.08), (-0.255, 1.56)]
        for (x0, y0), (x1, y1) in zip(bow, bow[1:]):
            k.pole(f.at(s * 0.65 + x0, y0, 1.04), f.at(s * 0.65 + x1, y1, 1.04), 0.022, OAK * 0.8, n=6, thin=1.0, ends=False, spread=0.03)
    chain(k, f.at(0, 1.48, 1.02), f.at(0, 0.92, 1.02), 0.021, 0.14)
