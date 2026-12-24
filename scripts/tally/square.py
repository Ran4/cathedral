"""What is on the Tallage: the great balance and its house, the goods that wait for it, and two oxen.

The frame of the balance stands where no street goes (`features/vertikalitet/M7A_tallage_tally_cut.md`).
What moves of it is made by itself, round its pivot, and src/city/tally.rs hangs it up.
"""
from math import ceil, cos, hypot, pi, sin

import numpy as np

from frame import DARK, LIME, OAK, OLD, Carpenter
from kit import UP, Frame, Mason, Side, noise, unit, vec

PLACE = (-213.5, 73.5)
SACKING = vec(0.52, 0.41, 0.28)
LINEN = vec(0.74, 0.62, 0.46)
TARRED = vec(0.085, 0.07, 0.058)
IRON = (1.4, 1.25, 1.1)
# The frame: its two posts, and where the arm hangs.
POSTS = (-218.7, -209.1)
FRAME_Z = 41.0
PIVOT = (-213.9, 4.55, 41.0)
ARM = 3.75
# The house of the balance, from corner to corner.
BOOTH = (-209.0, 31.7, -204.6, 35.0)


def here(x, z, turn=0.0, y=0.02):
    return Frame(x - PLACE[0], z - PLACE[1], turn, y)


def build(k):
    wood = Carpenter(k, Mason(k))
    frame(k, wood)
    booth(k, wood)
    plinth(k, here(-207.6, 38.35, 12))
    goods(k)
    ox(k, here(-220.35, 35.3, 184), (0.040, 0.032, 0.026), 11)
    ox(k, here(-221.65, 35.15, 178), (0.40, 0.29, 0.19), 12)
    yoke(k, here(-221.0, 35.25, 181))


def chain(k, a, b, r=0.016, link=0.11, base=IRON, m=None):
    """Links that stand across each other in turn."""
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
            k.pole(mid - axis * half * 0.8 + w * s * r * 1.7, mid + axis * half * 0.8 + w * s * r * 1.7, r * 0.75, base, m, 4, 1.0, ends=False, spread=0.05)


def frame(k, wood):
    """Two posts on stones, with braces, a great beam and the hooks and chains that hang from it."""
    x0, x1 = (x - PLACE[0] for x in POSTS)
    z = FRAME_Z - PLACE[1]
    f = Frame(0, z, 0, 0.0)
    for x, way in ((x0, 1), (x1, -1)):
        k.block(f, (x - 0.42, x + 0.42), (-0.1, 0.36), (-0.42, 0.42), (1.8, 1.7, 1.55), 0.05, worn=0.3)
        k.solid(f, (x - 0.40, x + 0.40), (-0.40, 0.40), (-0.1, 0.36))
        k.beam((x, 0.3, z), (x, 5.45, z), 0.46, 0.46, OLD * 0.95, chip=0.04, cut=1.2, up=vec(0, 0, 1))
        k.solid(f, (x - 0.23, x + 0.23), (-0.23, 0.23), (0.3, 5.4))
        # Iron straps with their nails, and a knee up to the beam.
        for y in (0.9, 2.2, 3.5, 4.6):
            for s in (-1, 1):
                k.plain(k.iron, f, (x - 0.245, x + 0.245), (y - 0.05, y + 0.05), tuple(sorted((s * 0.225, s * 0.245))), IRON)
                k.plain(k.iron, f, tuple(sorted((x + s * 0.225, x + s * 0.245))), (y - 0.05, y + 0.05), (-0.245, 0.245), IRON)
        k.beam((x + way * 0.15, 3.75, z), (x + way * 1.35, 5.0, z), 0.24, 0.26, OLD * 0.9, chip=0.02)
        for s in (-1, 1):
            k.beam((x, 0.25, z + s * 0.36), (x, 1.75, z + s * 0.12), 0.2, 0.2, OLD * 0.85, up=vec(1, 0, 0), chip=0.02)
    # The beam goes on over the posts, and farther to the house of the balance.
    k.beam((x0 - 1.0, 5.24, z), (x1 + 1.5, 5.24, z), 0.50, 0.52, OLD, chip=0.05, cut=1.4)
    for x in (x0 - 0.75, x1 + 1.25):
        k.plain(k.iron, f, (x - 0.06, x + 0.06), (4.97, 5.51), (-0.265, 0.265), IRON)
    # The sheave and the iron that the arm hangs by.
    px = PIVOT[0] - PLACE[0]
    for s in (-1, 1):
        k.plain(k.iron, f, (px - 0.07, px + 0.07), (4.40, 5.52), tuple(sorted((s * 0.27, s * 0.30))), IRON)
    k.pole((px, 4.55, z - 0.34), (px, 4.55, z + 0.34), 0.055, IRON, k.iron, 8, 1.0)
    # Spare weights on their chains at the ends, over the heads of the people.
    for x, low in ((x0 - 0.72, 2.75), (x1 + 1.2, 2.9)):
        chain(k, (x, 4.98, z), (x, low + 0.42, z))
        weight(k, Frame(x, z, 0, low), 0.17, 0.32)


def weight(k, f, r, h, base=(0.9, 0.8, 0.7)):
    """A cast weight with a ring on top."""
    k.tint(k.iron, base, 0.1)
    k.lathe(k.iron, f, [(0.0, 0.0), (r * 0.94, 0.0), (r, h * 0.08), (r, h * 0.72), (r * 0.82, h * 0.86), (r * 0.36, h * 0.94), (0.0, h * 0.95)], 12)
    n = 8
    for i in range(n):
        a, b = 2 * pi * i / n, 2 * pi * (i + 1) / n
        c = h * 0.95 + r * 0.42
        k.pole(f.at(r * 0.42 * cos(a), c + r * 0.42 * sin(a), 0), f.at(r * 0.42 * cos(b), c + r * 0.42 * sin(b), 0), r * 0.10, base, k.iron, 5, 1.0, ends=False)


def balance(k):
    """The arm with its two scales, round the pivot. It swings when something is weighed."""
    f = Frame()
    k.beam((-ARM - 0.25, 0.0, 0), (ARM + 0.25, 0.0, 0), 0.26, 0.30, OAK * 0.95, chip=0.03, cut=1.3)
    for x in (-ARM, -0.35, 0.35, ARM):
        k.plain(k.iron, f, (x - 0.05, x + 0.05), (-0.165, 0.165), (-0.145, 0.145), IRON)
    # The tongue that shows when it is level.
    k.beam((0, 0.1, 0.16), (0, 0.78, 0.16), 0.05, 0.03, IRON, up=vec(0, 0, 1), chip=0, m=k.iron)
    for s in (-1, 1):
        top = vec(s * ARM, -0.16, 0)
        ring = vec(s * ARM, -0.75, 0)
        chain(k, top, ring, 0.02, 0.13)
        y = -2.15
        if s < 0:
            # A square board for the goods, with a bale on it.
            for i in range(5):
                k.plain(k.oak, Frame(s * ARM, 0), (-0.72 + 0.29 * i, -0.72 + 0.29 * i + 0.27), (y - 0.05, y), (-0.7, 0.7), OLD * 0.9)
            for z in (-0.5, 0.5):
                k.beam((s * ARM - 0.74, y - 0.1, z), (s * ARM + 0.74, y - 0.1, z), 0.1, 0.1, OLD * 0.8, chip=0)
            for a in (-0.66, 0.66):
                for b in (-0.62, 0.62):
                    chain(k, ring, (s * ARM + a, y, b), 0.013, 0.12)
            bundle(k, Frame(s * ARM, 0, 8, y), (1.05, 0.62, 0.92), LINEN, 21)
        else:
            k.tint(k.iron, (1.6, 1.2, 0.8), 0.05)
            k.lathe(k.iron, Frame(s * ARM, 0, 0, y), [(0.0, -0.10), (0.42, -0.07), (0.62, 0.0), (0.66, 0.05), (0.63, 0.05), (0.42, -0.03), (0.0, -0.05)], 18)
            for i in range(4):
                a = pi / 4 + pi / 2 * i
                chain(k, ring, (s * ARM + 0.62 * cos(a), y + 0.04, 0.62 * sin(a)), 0.013, 0.12)
            for x, z, r, h in ((-0.2, 0.08, 0.17, 0.34), (0.2, -0.12, 0.15, 0.28), (0.12, 0.25, 0.11, 0.2)):
                weight(k, Frame(s * ARM + x, z, 0, y - 0.03), r, h)


def booth(k, wood):
    """The house of the balance: a low wall, four posts, an open hatch all round and a steep roof of
    slates. The desks and the lamp of the clerks are inside."""
    x0, z0, x1, z1 = BOOTH
    x0, x1, z0, z1 = x0 - PLACE[0], x1 - PLACE[0], z0 - PLACE[1], z1 - PLACE[1]
    mason = wood.mason
    f = Frame()
    k.solid(f, (x0, x1), (z0, z1), (-0.1, 1.06))
    sides = [
        (Side((0, 0, z0), (1, 0, 0), (0, 0, -1)), (x0, x1)), (Side((0, 0, z1), (1, 0, 0), (0, 0, 1)), (x0, x1)),
        (Side((x0, 0, 0), (0, 0, 1), (-1, 0, 0)), (z0, z1)), (Side((x1, 0, 0), (0, 0, 1), (1, 0, 0)), (z0, z1)),
    ]
    for s, u in sides:
        mason.wall(k.wall, s, u, (-0.1, 0.96), base=vec(2.4, 2.3, 2.1), foot=0, seed=91, step=0.6)
        back = Side(s.at(0, 0, -0.32), s.along, -s.out)
        mason.wall(k.wall, back, u, (0.0, 0.96), base=vec(1.2, 1.15, 1.05), seed=92, step=0.9)
        # The board to lean and write on, the rail under the eaves, and short braces.
        k.beam(s.at(u[0] - 0.06, 1.01, -0.12), s.at(u[1] + 0.06, 1.01, -0.12), 0.56, 0.09, OLD, chip=0.015, cut=1.5)
        wood.rail(s, (u[0] - 0.05, u[1] + 0.05), 2.42, 0.24, 0.22, OLD, -0.10)
        for e, way in ((u[0] + 0.1, 1), (u[1] - 0.1, -1)):
            wood.brace(s, (e + way * 0.05, 1.95), (e + way * 0.42, 2.34), 0.12, 0.12, OLD, -0.10)
    for x in (x0 + 0.13, (x0 + x1) / 2, x1 - 0.13):
        for z in (z0 + 0.13, z1 - 0.13):
            k.beam((x, 1.04, z), (x, 2.40, z), 0.24, 0.24, OLD, up=vec(0, 0, 1), chip=0.025)
            k.solid(f, (x - 0.12, x + 0.12), (z - 0.12, z + 0.12), (1.0, 2.5))
    # The roof: hipped, steep, with a short ridge. Slates are tiles here in another colour.
    e, eave, rise = 0.55, 2.38, 2.05
    a, b, c, d = vec(x0 - e, eave, z0 - e), vec(x1 + e, eave, z0 - e), vec(x1 + e, eave, z1 + e), vec(x0 - e, eave, z1 + e)
    m, h = (z0 + z1) / 2, (z1 - z0) / 2 + 0.05
    p, q = vec(x0 + h, eave + rise, m), vec(x1 - h, eave + rise, m)
    slate = vec(1.0, 0.94, 0.86)
    wood.slope(a, b, q, p, sag=0.03, base=slate, seed=93, step=0.6, thick=0.06, m=k.slate)
    wood.slope(b, c, q, q, sag=0.02, base=slate, seed=94, step=0.6, thick=0.06, m=k.slate)
    wood.slope(c, d, p, q, sag=0.03, base=slate, seed=95, step=0.6, thick=0.06, m=k.slate)
    wood.slope(d, a, p, p, sag=0.02, base=slate, seed=96, step=0.6, thick=0.06, m=k.slate)
    for u, v in ((p, q), (a, p), (d, p), (b, q), (c, q)):
        wood.ridge(u, v, 0.11, slate * 0.9, 0.02, k.slate)
    k.solid(f, (x0 - e, x1 + e), (z0 - e, z1 + e), (eave, eave + 0.5))
    k.solid(f, (x0 + 0.4, x1 - 0.4), (z0 + 0.6, z1 - 0.6), (eave + 0.5, eave + rise))
    # Inside: the floor, two desks with open books, a shelf of rolls and boxes, and the lamp.
    k.tint(k.oak, OLD * 0.5, 0.05)
    k.oak.quad((x0, 0.04, z0), (x1, 0.04, z0), (x1, 0.04, z1), (x0, 0.04, z1), normal=UP)
    for x, z, turn in ((x0 + 1.2, z0 + 0.62, 0), (x1 - 1.15, z0 + 0.62, 4)):
        g = Frame(x, z, turn, 1.06)
        for s in (-1, 1):
            k.plain(k.cloth, g.on(s * 0.13, 0.06, 0, roll=s * 9), (-0.13, 0.13), (0, 0.025), (-0.17, 0.17), LINEN * 1.1, spread=0.05)
        k.plain(k.oak, g, (-0.32, 0.32), (0, 0.05), (-0.22, 0.24), OLD * 0.8)
    for i in range(3):
        y = 1.35 + 0.33 * i
        k.beam((x0 + 0.5, y, z1 - 0.42), (x1 - 0.5, y, z1 - 0.42), 0.3, 0.035, OLD * 0.7, chip=0)
        x = x0 + 0.6
        while x < x1 - 0.7:
            w = k.r.uniform(0.09, 0.26)
            if k.r.random() < 0.55:
                k.pole((x + w / 2, y + 0.07, z1 - 0.55), (x + w / 2, y + 0.07, z1 - 0.3), 0.05, LINEN, k.cloth, 7, 1.0)
            else:
                k.plain(k.oak, Frame(x, z1 - 0.42, 0, y + 0.018), (0, w), (0, k.r.uniform(0.12, 0.26)), (-0.12, 0.12), OAK * k.r.uniform(0.5, 1.0))
            x += w + k.r.uniform(0.02, 0.1)
    from bridge import lantern

    lantern(k, vec((x0 + x1) / 2 + 0.3, 2.0, m), eave + 0.3)
    # A great chain with a shackle on the corner post, as the old picture has it.
    for i, (x, z) in enumerate(((x0 - 0.05, z0 + 0.13), (x0 - 0.05, z1 - 0.13))):
        chain(k, (x, 2.2, z), (x, 1.15 - 0.1 * i, z), 0.02, 0.13)


def plinth(k, f):
    """The block that the sealed weights of the town stand on, with the greatest of them."""
    y = -0.05
    for i, h in enumerate((0.34, 0.30, 0.32)):
        w = 0.62 - 0.03 * i
        cut = -0.1 if i % 2 else 0.12
        for a, b in ((-w, cut), (cut, w)):
            k.block(f, (a + 0.004, b - 0.004), (y + 0.003, y + h - 0.003), (-w * 0.86, w * 0.86), (2.1, 2.0, 1.8), 0.03, worn=0.2)
        y += h
    k.block(f, (-0.68, 0.68), (y, y + 0.13), (-0.6, 0.6), (2.3, 2.2, 2.0), 0.035)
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


def bundle(k, f, size, base=SACKING, seed=1, cords=(3, 2), soft=0.13, m=None):
    """A bale: cloth or wool sewn into canvas and corded hard, so that it swells between the cords."""
    m = m or k.sack
    w, h, d = size
    k.tint(m, base, 0.08)
    n = 9
    faces = [((1, 0, 0), (0, 0, 1)), ((-1, 0, 0), (0, 0, 1)), ((0, 0, 1), (1, 0, 0)), ((0, 0, -1), (1, 0, 0)), ((0, 1, 0), (1, 0, 0))]
    across = [w * (i + 1) / (cords[0] + 1) - w / 2 for i in range(cords[0])]
    deep = [d * (i + 1) / (cords[1] + 1) - d / 2 for i in range(cords[1])]

    def skin(p):
        """A place on the box, rounded, swollen, and drawn in under the cords."""
        q = np.array(p, float)
        s = np.array([q[0] * 2 / w, (q[1] - h / 2) * 2 / h, q[2] * 2 / d])
        r = np.sum(np.abs(s) ** 5) ** 0.2
        s = s / max(r, 1e-6)
        fold = 0.035 * float(noise([(q[0] * 5, q[1] * 5, q[2] * 5)], seed)[0]) + 0.05 * float(noise([(q[0] * 1.7, q[1] * 1.7, q[2] * 1.7)], seed + 1)[0])
        tight = max([np.exp(-(((q[0] - c) / 0.07) ** 2)) for c in across] + [np.exp(-(((q[2] - c) / 0.07) ** 2)) for c in deep])
        fat = 1 + fold + soft * 0.35 - soft * 0.55 * tight
        out = np.array([s[0] * w / 2 * fat, h / 2 + s[1] * h / 2 * (1 + (fat - 1) * (0.6 if s[1] > 0 else 0)), s[2] * d / 2 * fat])
        return f.at(*out)

    mid = f.at(0, h * 0.45, 0)
    for out, along in faces:
        out, along = np.array(out, float), np.array(along, float)
        up = np.cross(out, along)
        half = np.array([w, h, d]) / 2
        grid = [[None] * (n + 1) for _ in range(n + 1)]
        for i in range(n + 1):
            for j in range(n + 1):
                u, v = -1 + 2 * i / n, -1 + 2 * j / n
                grid[i][j] = skin((out + along * u + up * v) * half + np.array([0, h / 2, 0]))
        lu, lv = float(np.abs(along) @ half), float(np.abs(up) @ half)
        for i in range(n):
            for j in range(n):
                q = [grid[i][j], grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]]
                way = np.cross(q[2] - q[0], q[3] - q[1])
                c = sum(q) / 4
                way = way if way @ (c - mid) > 0 else -way
                if np.linalg.norm(way) < 1e-9:
                    continue
                nn = [unit(unit(p - mid) * 0.35 + unit(way)) for p in q]
                m.face(q, way, [((i + a) / n * 2 * lu, -(j + b) / n * 2 * lv) for a, b in ((0, 0), (1, 0), (1, 1), (0, 1))], nn)
    for x in across:
        ring = [(x, 0.02, -d / 2), (x, h / 2, -d / 2), (x, h, -d / 2), (x, h, 0), (x, h, d / 2), (x, h / 2, d / 2), (x, 0.02, d / 2)]
        cord(k, [skin(p) for p in ring], mid)
    for z in deep:
        ring = [(-w / 2, 0.02, z), (-w / 2, h / 2, z), (-w / 2, h, z), (0, h, z), (w / 2, h, z), (w / 2, h / 2, z), (w / 2, 0.02, z)]
        cord(k, [skin(p) for p in ring], mid)


def cord(k, way, mid, r=0.013):
    k.rope([p + unit(p - mid) * 0.012 for p in way], r, (0.22, 0.15, 0.09), 4)


def sack(k, f, r, h, base=LINEN, seed=3, lying=False):
    """A full sack, tied at the neck. A lying one has its weight on the ground."""
    n, rings = 12, 8
    k.tint(k.sack, base, 0.1)
    grid = []
    for i in range(rings + 1):
        t = i / rings
        if lying:
            z, fat = (t - 0.5) * h, sin(pi * min(max(t, 0.03), 0.95)) ** 0.5
            ring = [(r * fat * cos(a), max(r * 0.72 * fat * (sin(a) + 0.82), 0.0), z) for a in (2 * pi * j / n for j in range(n))]
        else:
            fat = (1.0 - 0.10 * abs(t - 0.35)) if t < 0.72 else max(0.16, 1 - ((t - 0.72) / 0.2) ** 1.4 * 0.84) if t < 0.92 else 0.16 + (t - 0.92) * 2.2
            ring = [(r * fat * cos(a), h * t, r * 0.86 * fat * sin(a)) for a in (2 * pi * j / n for j in range(n))]
        bump = [1 + 0.09 * float(noise([(x * 5, y * 4, z * 5)], seed)[0]) for x, y, z in ring]
        grid.append([f.at(x * b, y, z * b) for (x, y, z), b in zip(ring, bump)])
    mid = f.at(0, h * 0.4 if not lying else r * 0.5, 0)
    for i in range(rings):
        for j in range(n):
            q = [grid[i][j], grid[i][(j + 1) % n], grid[i + 1][(j + 1) % n], grid[i + 1][j]]
            way = np.cross(q[2] - q[0], q[3] - q[1])
            if np.linalg.norm(way) < 1e-9:
                continue
            c = sum(q) / 4 - mid
            axis = f.z if lying else UP
            c = c - axis * (c @ axis) * 0.7
            way = way if way @ c > 0 else -way
            k.sack.face(q, way, [(j * 0.15, -i * h / rings), (j * 0.15 + 0.15, -i * h / rings), (j * 0.15 + 0.15, -(i + 1) * h / rings), (j * 0.15, -(i + 1) * h / rings)],
                        [unit(unit(p - mid) * 0.5 + unit(way)) for p in q])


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
    k.tint(k.plain_, base, 0.08)
    form = [(0.0, 0.0), (0.42, 0.0), (0.52, 0.04), (0.86, 0.28), (1.0, 0.50), (0.93, 0.68), (0.62, 0.83), (0.42, 0.89), (0.40, 0.94), (0.50, 0.98), (0.50, 1.0), (0.38, 1.0), (0.34, 0.9)]
    k.lathe(k.plain_, f, [(r * a, h * b) for a, b in form], 16)
    for s in (-1, 1):
        p = [f.at(s * r * a, h * b, 0) for a, b in ((0.42, 0.93), (0.72, 0.95), (0.86, 0.86), (0.80, 0.76))]
        for a, b in zip(p, p[1:]):
            k.pole(a, b, r * 0.075, base, k.plain_, 6, 1.0, ends=False, spread=0.0)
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
    k.solid(f, (-1.55, 1.4), (-0.95, 0.95), (0, 1.3))
    k.solid(f, (1.4, 3.05), (-0.6, 0.6), (0, 0.7))


def goods(k):
    r = k.r
    # By the way in from the east, on both sides of the street. To the left a loaded cart and bales.
    c = here(-208.35, 28.9, 72)
    cart(k, c)
    bundle(k, c.on(-0.85, 0.92, 0.0, turn=3), (1.15, 0.72, 1.2), SACKING * 1.1, 31)
    bundle(k, c.on(0.45, 0.88, 0.05, turn=-4), (1.1, 0.66, 1.15), LINEN * 0.95, 32)
    bundle(k, c.on(-0.35, 1.56, 0.0, turn=8), (1.3, 0.55, 1.0), LINEN, 33)
    basket(k, here(-206.35, 27.6), 0.42, 0.82)
    k.drum(here(-206.35, 27.6), 0.44, (0, 0.85))
    pile = here(-204.6, 30.6, -8)
    bundle(k, pile.on(-0.62, 0, 0), (1.15, 0.75, 1.0), SACKING, 34)
    bundle(k, pile.on(0.62, 0, 0.05, turn=5), (1.1, 0.70, 1.05), LINEN * 0.9, 35)
    bundle(k, pile.on(0.0, 0.73, 0.0, turn=-7), (1.25, 0.62, 0.95), LINEN, 36)
    k.solid(pile, (-1.25, 1.25), (-0.6, 0.65), (0, 1.38))
    # To the right the great heap: chests, tarred packs, jars and sacks.
    h = here(-223.4, 32.2, 6)
    crate(k, h.on(0, 0, 0), (1.5, 0.78, 0.95))
    crate(k, h.on(-0.1, 0.82, 0.02, turn=4), (1.25, 0.66, 0.85), OLD * 1.15)
    bundle(k, h.on(-0.05, 1.52, 0, turn=-5), (1.2, 0.55, 0.85), LINEN, 41)
    crate(k, h.on(-1.6, 0, 0.1, turn=-3), (1.45, 0.92, 1.0), OLD * 0.8)
    bundle(k, h.on(-1.6, 0.96, 0.1, turn=6), (1.25, 0.62, 0.95), vec(0.26, 0.17, 0.10), 42)
    k.solid(h, (-2.4, 0.78), (-0.55, 0.65), (0, 2.05))
    g = here(-221.35, 31.0, -14)
    bundle(k, g.on(0, 0, 0), (1.25, 0.60, 0.95), TARRED, 43)
    bundle(k, g.on(0.05, 0.58, 0.05, turn=14), (1.0, 0.45, 0.8), TARRED * 1.6, 44)
    k.solid(g, (-0.68, 0.68), (-0.52, 0.55), (0, 1.02))
    g = here(-220.15, 29.45, 10)
    bundle(k, g, (1.35, 0.82, 1.0), vec(0.44, 0.33, 0.21), 45)
    k.solid(g, (-0.72, 0.72), (-0.55, 0.55), (0, 0.85))
    for x, z, rad, high, base in ((-219.25, 30.75, 0.33, 0.95, (0.20, 0.085, 0.042)), (-219.35, 31.6, 0.27, 0.74, (0.060, 0.048, 0.038)), (-220.0, 31.35, 0.25, 0.66, (0.15, 0.080, 0.045)), (-219.75, 32.2, 0.29, 0.80, (0.24, 0.130, 0.070))):
        jar(k, here(x, z, r.uniform(0, 180)), rad, high, base, full=z > 31.5)
    k.solid(here(-219.62, 31.45), (-0.72, 0.68), (-1.05, 1.08), (0, 0.95))
    for x, z, turn in ((-221.7, 29.3, 20), (-222.35, 29.9, -30), (-222.0, 28.75, 70)):
        sack(k, here(x, z, turn), 0.34, 0.92, LINEN * r.uniform(0.75, 0.95), 50 + int(turn), lying=True)
    sack(k, here(-222.05, 29.45, 40, 0.42), 0.33, 0.9, LINEN * 0.8, 57, lying=True)
    k.solid(here(-222.0, 29.35), (-0.95, 0.75), (-1.0, 1.0), (0, 0.7))
    # Sacks upright by the frame, on a low board, and casks for the salt.
    b = here(-222.0, 42.6, 3)
    k.beam(b.at(-1.3, 0.08, -0.3), b.at(1.3, 0.08, -0.3), 0.5, 0.06, OLD, chip=0)
    k.beam(b.at(-1.3, 0.08, 0.3), b.at(1.3, 0.08, 0.3), 0.5, 0.06, OLD, chip=0)
    for i in range(4):
        sack(k, b.on(-1.0 + 0.66 * i, 0.11, 0.12 * (-1) ** i, turn=30 * i), 0.31, r.uniform(0.92, 1.08), LINEN * r.uniform(0.8, 1.05), 60 + i)
    k.solid(b, (-1.35, 1.35), (-0.55, 0.55), (0, 1.05))
    for x, z in ((-224.6, 41.2), (-225.45, 41.7), (-224.75, 42.15)):
        k.barrel(here(x, z), 0.36, 0.92, OLD)
    k.barrel(here(-225.0, 41.65, 0, 0.94), 0.34, 0.86, OLD * 1.1)
    # Beside the great stone, and against the foot of the lofts.
    s = here(-204.0, 55.6, 15)
    crate(k, s, (1.2, 0.7, 0.8), OLD * 0.9)
    bundle(k, s.on(1.35, 0, 0.1, turn=12), (1.1, 0.68, 0.95), SACKING, 46)
    bundle(k, s.on(0.1, 0.74, 0, turn=-9), (1.0, 0.5, 0.7), LINEN * 0.92, 47)
    k.solid(s, (-0.65, 1.95), (-0.45, 0.62), (0, 1.22))
    p = here(-227.0, 36.3, -20)
    for i in range(3):
        k.beam(p.at(-1.5, 0.09, -0.6 + 0.6 * i), p.at(1.5, 0.09, -0.6 + 0.6 * i), 0.14, 0.16, OLD * 0.8, chip=0.01)
    for a, c_, y, size, base, seed in ((-0.75, 0, 0.17, (1.3, 0.8, 1.15), SACKING * 0.95, 71), (0.68, 0.05, 0.17, (1.3, 0.76, 1.1), SACKING, 72), (0.0, 0, 0.95, (1.4, 0.7, 1.1), LINEN * 0.95, 73)):
        bundle(k, p.on(a, y, c_, turn=4 * a), size, base, seed)
    k.solid(p, (-1.5, 1.45), (-0.65, 0.7), (0, 1.62))


# Oxen.


def loft(k, m, f, rings, n=12, base=(1, 1, 1), tone=None, caps=True):
    """A skin over rings. A ring is (centre, half breadth, half height, along) with `along` the way out."""
    points, normals = [], []
    for c, w, h, axis in rings:
        axis = unit(vec(*axis))
        side = unit(np.cross(UP if abs(axis[1]) < 0.95 else vec(0, 0, 1), axis))
        up = np.cross(axis, side)
        turn = [2 * pi * j / n for j in range(n)]
        points.append([vec(*c) + side * w * cos(a) + up * h * sin(a) for a in turn])
        normals.append([unit(side * cos(a) / max(w, 1e-3) + up * sin(a) / max(h, 1e-3)) for a in turn])
    m.brush, m.shift = np.asarray(base, float), np.zeros(2)
    shade = tone or (lambda p: 1.0)
    out = lambda p: f.at(*p)
    for i in range(len(rings) - 1):
        for j in range(n):
            t = (j + 1) % n
            q = [points[i][j], points[i][t], points[i + 1][t], points[i + 1][j]]
            nn = [normals[i][j], normals[i][t], normals[i + 1][t], normals[i + 1][j]]
            m.face([out(p) for p in q], f.way(*sum(nn)), [(p[2], -p[1]) for p in q], [f.way(*v) for v in nn], [shade(p) for p in q])
    if caps:
        for ring, axis in ((points[0], -unit(vec(*rings[0][3]))), (points[-1], unit(vec(*rings[-1][3])))):
            m.face([out(p) for p in ring], f.way(*axis), [(p[0], -p[1]) for p in ring], tones=[shade(p) for p in ring])


def ox(k, f, colour, seed):
    """A heavy ox at rest. Z is the way it looks."""
    colour = np.asarray(colour, float)
    m = k.plain_

    def tone(p):
        spot = float(noise([(p[0] * 2.2, p[1] * 2.2, p[2] * 1.6)], seed)[0])
        return (1.0 + 0.22 * spot) * (0.72 + 0.28 * min(max((p[1] - 0.45) / 0.9, 0), 1))

    ahead = (0, 0, 1)
    body = [((0, 1.13, -1.03), 0.10, 0.16, ahead), ((0, 1.12, -0.98), 0.24, 0.28, ahead), ((0, 1.09, -0.80), 0.345, 0.37, ahead), ((0, 1.05, -0.50), 0.365, 0.375, ahead),
            ((0, 0.99, -0.12), 0.40, 0.415, ahead), ((0, 0.99, 0.25), 0.395, 0.425, ahead), ((0, 1.05, 0.58), 0.345, 0.45, ahead), ((0, 1.10, 0.82), 0.27, 0.40, ahead),
            ((0, 1.17, 1.00), 0.185, 0.29, (0, 0.18, 1)), ((0, 1.25, 1.20), 0.145, 0.215, (0, 0.2, 1)), ((0, 1.29, 1.34), 0.12, 0.16, (0, 0.1, 1))]
    loft(k, m, f, body, 14, colour, tone)
    head = [((0, 1.37, 1.27), 0.125, 0.10, (0, -0.55, 0.85)), ((0, 1.31, 1.38), 0.135, 0.135, (0, -0.65, 0.75)), ((0, 1.20, 1.50), 0.105, 0.12, (0, -0.72, 0.7)),
            ((0, 1.08, 1.61), 0.082, 0.092, (0, -0.72, 0.7)), ((0, 0.99, 1.69), 0.085, 0.085, (0, -0.72, 0.7)), ((0, 0.95, 1.72), 0.06, 0.055, (0, -0.72, 0.7))]
    loft(k, m, f, head, 12, colour * 0.92, tone)
    loft(k, m, f, [((0, 0.975, 1.70), 0.082, 0.07, (0, -0.7, 0.7)), ((0, 0.935, 1.735), 0.055, 0.045, (0, -0.7, 0.7))], 10, colour * 0.3 + 0.03)
    for s in (-1, 1):
        # Horns out, forwards and up at the tip.
        p = [(0.09, 1.415, 1.27), (0.20, 1.44, 1.29), (0.31, 1.45, 1.35), (0.38, 1.49, 1.43), (0.41, 1.57, 1.49)]
        for i, (a, b) in enumerate(zip(p, p[1:])):
            r0 = 0.036 * (1 - i * 0.22)
            k.pole(f.at(s * a[0], a[1], a[2]), f.at(s * b[0], b[1], b[2]), r0, (0.55, 0.50, 0.40) if i < 3 else (0.12, 0.11, 0.10), m, 7, 0.76, ends=i == 3, spread=0.02)
        loft(k, m, f, [((s * 0.12, 1.35, 1.25), 0.03, 0.045, (s, -0.1, -0.1)), ((s * 0.20, 1.335, 1.235), 0.028, 0.06, (s, -0.1, -0.1)), ((s * 0.27, 1.31, 1.22), 0.01, 0.02, (s, -0.1, -0.1))], 7, colour * 0.8, tone)
        k.pole(f.at(s * 0.118, 1.275, 1.44), f.at(s * 0.126, 1.275, 1.442), 0.02, (0.02, 0.018, 0.015), m, 7, 1.0, spread=0.0)
        # Legs: the joints of the fore ones bend forwards and those of the hind ones back.
        step = 0.07 * s
        fore = [((s * 0.22, 0.92, 0.66), 0.125, 0.19), ((s * 0.215, 0.70, 0.68), 0.092, 0.125), ((s * 0.205, 0.47, 0.70 + step), 0.066, 0.075), ((s * 0.205, 0.40, 0.705 + step), 0.062, 0.070),
                ((s * 0.205, 0.17, 0.69 + step), 0.046, 0.052), ((s * 0.205, 0.10, 0.70 + step), 0.056, 0.062), ((s * 0.205, 0.075, 0.71 + step), 0.066, 0.078), ((s * 0.205, 0.0, 0.725 + step), 0.074, 0.092)]
        hind = [((s * 0.22, 1.00, -0.74), 0.14, 0.26), ((s * 0.23, 0.76, -0.76), 0.115, 0.185), ((s * 0.225, 0.54, -0.86 - step), 0.066, 0.092), ((s * 0.22, 0.46, -0.88 - step), 0.056, 0.076),
                ((s * 0.22, 0.18, -0.82 - step), 0.046, 0.054), ((s * 0.22, 0.10, -0.81 - step), 0.058, 0.064), ((s * 0.22, 0.075, -0.80 - step), 0.066, 0.078), ((s * 0.22, 0.0, -0.785 - step), 0.074, 0.092)]
        for leg in (fore, hind):
            loft(k, m, f, [(c, w, d, (0, -1, 0.0)) for c, w, d in leg[:7]], 9, colour * 0.86, tone, caps=False)
            loft(k, m, f, [(c, w, d, (0, -1, 0.0)) for c, w, d in leg[6:]], 9, (0.07, 0.06, 0.05))
    # The tail with its tuft, and the loose skin under the neck.
    p = [(0, 1.28, -1.02), (0, 1.16, -1.10), (0.02, 0.85, -1.12), (0.03, 0.62, -1.11), (0.03, 0.38, -1.12)]
    for i, (a, b) in enumerate(zip(p, p[1:])):
        k.pole(f.at(*a), f.at(*b), 0.028 if i < 3 else 0.04, colour * (0.8 if i < 3 else 0.35), m, 6, 0.8 if i < 3 else 0.4, spread=0.02)
    loft(k, m, f, [((0, 0.98, 1.16), 0.022, 0.12, ahead), ((0, 0.86, 0.98), 0.035, 0.16, ahead), ((0, 0.74, 0.78), 0.04, 0.12, ahead), ((0, 0.70, 0.6), 0.02, 0.05, ahead)], 8, colour * 0.8, tone)
    k.solid(f, (-0.40, 0.40), (-1.15, 1.72), (0, 1.5))


def yoke(k, f):
    """The bar over both necks, with its bows and the chain that goes back to a ring in the ground."""
    k.beam(f.at(-1.05, 1.60, 1.02), f.at(1.05, 1.60, 1.02), 0.13, 0.15, OAK, chip=0.02, cut=0.7)
    for s in (-1, 1):
        for e in (-0.2, 0.2):
            k.pole(f.at(s * 0.65 + e, 1.58, 1.02), f.at(s * 0.65 + e * 0.95, 1.12, 1.05), 0.02, OAK * 0.9, n=6, thin=1.0)
    chain(k, f.at(0, 1.52, 1.0), f.at(0, 0.45, 0.3), 0.017, 0.12)
    chain(k, f.at(0, 0.45, 0.3), f.at(0, 0.06, -0.6), 0.017, 0.12)
