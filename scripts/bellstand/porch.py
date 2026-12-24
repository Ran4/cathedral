"""Bellfoot Passage: the porch under the stair of the watch, after `bellfoot_passage_001.png`. One comes in from Bell
Way at the mouth and goes out to the square by an arch in the wall of edicts. On the other side the low wall is open
between two posts of the stair.

The stair itself, the mouth and the ties under the boards are the game's own (`src/city/walking_levels`). Nothing
lower than 2.5 m stands where the walls of the plan were not, but for what the people there have always walked round.
"""
from math import cos, pi, sin

import numpy as np

from mason import UP, Frame, arch, noise, vec
from tower import OAK, PALE, STONE
from watch import RUBBLE

# The two walls as the streets were baked round them: from X to X, how high, and both from Z to Z.
SOUTH, NORTH = (34.45, 35.15, 3.95), (39.95, 40.65, 2.45)
BACK, MOUTH = -176.5, -163.5
# The arch to the square: its middle, half its breadth, where it springs and how much it rises.
MID, HALF, SPRING, RISE = -167.0, 2.1, 1.85, 1.0
ARCH = arch(HALF, SPRING, RISE, 18)
# Where the low wall is open, between the bents of the stair at Z -171.40 and -167.72.
GATE = (-171.26, -167.86)
BENTS = (-171.40, -167.72)
WALL = np.array(RUBBLE) * 0.92
FLAG = np.array((0.80, 0.72, 0.62))
LIME = np.array((1.50, 1.27, 1.00))
WICKER = np.array((1.75, 1.36, 0.88))
# Little sky comes in under the boards, and the shade in the corners is reckoned from that alone. This is for what
# the walls and the paving outside throw back.
INDOORS = 1.55

# The frames of the four faces. Along the first and the third X is Z + 170, along the others the other way.
SQUARE = Frame(34.40, -170.0, -90)
# Chalk is drawn 6 mm before the solid of a wall, so this one lies behind that with its plaster.
INNER = Frame(35.128, -170.0, 90)
SHADE = Frame(39.94, -170.0, -90)
YARD = Frame(40.66, -170.0, 90)


def along(f, z):
    return (z + 170.0) * f.x[2]


def flaked(k, f, u, v, keep, base, seed, cell=0.165, thick=0.020):
    """What is left of the plaster on a wall: islands with a broken edge that stands a finger's breadth proud.
    `keep(u, v)` is how sure it is to be there, about -1 to 1."""
    nu, nv = max(1, round((u[1] - u[0]) / cell)), max(1, round((v[1] - v[0]) / cell))
    us, vs = np.linspace(*u, nu + 1), np.linspace(*v, nv + 1)
    a, b = np.meshgrid(us, vs, indexing="ij")
    p = np.stack([a.ravel() * 0.62, b.ravel() * 0.75, np.full(a.size, 3.1 * seed)], 1)
    field = noise(p * 1.25, seed) * 0.62 + noise(p * 3.3, seed + 1) * 0.50 + noise(p * 8.0, seed + 2) * 0.34
    # The foot of a wall has lost it to the damp, all of it and not in scraps.
    field = (field + keep(a.ravel(), b.ravel()) - 2.4 * np.clip(0.95 + 0.25 * noise(p * 1.7, seed + 8) - b.ravel(), 0, 1)).reshape(a.shape)
    k.lime.brush = np.asarray(base, float)
    shift = f.o @ f.x
    for i in range(nu):
        for j in range(nv):
            ring = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            h = [field[q] for q in ring]
            if max(h) <= 0:
                continue
            out, cut = [], []
            for n in range(4):
                (q, r), (s, t) = (ring[n], ring[(n + 1) % 4]), (h[n], h[(n + 1) % 4])
                q, r = np.array((us[q[0]], vs[q[1]])), np.array((us[r[0]], vs[r[1]]))
                if s > 0:
                    out.append(q)
                if (s > 0) != (t > 0):
                    w = q + (r - q) * s / (s - t)
                    out.append(w)
                    cut.append((w, s > 0))
            at = [f.at(x, y, thick) for x, y in out]
            # Damp and smoke, and lighter where a piece has fallen from it lately.
            stain = 0.86 + 0.22 * noise(np.array([(shift + x, y, seed) for x, y in out]) * (0.9, 0.7, 1), seed + 5) + 0.10 * noise(np.array([(shift + x, y, seed) for x, y in out]) * (3.1, 2.3, 1), seed + 6)
            tone = [float(np.mean(w)) * s for w, s in zip(k.weather(np.array(at), np.repeat(f.z[None], len(at), 0), 0.6), stain)]
            k.lime.face(at, f.z, [(shift + x, -y) for x, y in out], tones=tone)
            if len(cut) == 2:
                (p0, leaves), (p1, _) = cut
                q = [f.at(*p0, thick), f.at(*p1, thick), f.at(*p1, -0.01), f.at(*p0, -0.01)]
                way = np.cross(q[1] - q[0], f.z) * (1 if leaves else -1)
                k.lime.face(q, way, [(0, 0), (0.2, 0), (0.2, 0.03), (0, 0.03)], tones=[tone[0] * 0.75] * 4)


def by_the_arch(f, u, v, room):
    """How far a place on a wall is from the stones round the arch, below zero upon them."""
    x = np.abs(u - along(f, MID)) / (HALF + room)
    y = np.clip(v - SPRING, 0, None) / (RISE + room)
    return (np.hypot(x, y) - 1) * HALF


def walls(k):
    k.ledges += [(NORTH[2], 0.8)]
    span = lambda f, z0, z1: tuple(sorted((along(f, z0), along(f, z1))))
    # To the porch the wall of edicts is rough, with old plaster.
    f = INNER
    k.wall(k.rubble, f, span(f, BACK, MOUTH), (-0.3, 3.16), WALL * 0.9 * INDOORS, hole=(along(f, MID), ARCH, -0.3), step=0.5, wet=0.6)
    k.voussoirs(f, along(f, MID), ARCH, 0.30, 0.03, np.array(PALE) * 0.80 * INDOORS)
    flaked(k, f, span(f, BACK, MOUTH), (0.45, 3.14), lambda u, v: np.minimum(0.16 + 0.10 * (v - 1.6), by_the_arch(f, u, v, 0.36) * 2.2), LIME * INDOORS * 0.9, 4)
    # The low wall, to the porch and to the yard, and its worn top.
    for f, tone, seed in ((SHADE, 0.88 * INDOORS, 7), (YARD, 1.0, 9)):
        for z0, z1 in ((BACK, GATE[0] - 0.30), (GATE[1] + 0.30, MOUTH)):
            u = span(f, z0, z1)
            k.wall(k.rubble, f, u, (-0.3, NORTH[2] - 0.12), WALL * tone, step=0.5)
            flaked(k, f, u, (0.4, NORTH[2] - 0.14), lambda u, v: 0.10 + 0.16 * (v - 1.3), LIME * tone, seed)
    for z0, z1 in ((BACK, GATE[0] - 0.30), (GATE[1] + 0.30, MOUTH)):
        z = z0
        while z < z1 - 0.01:
            end = min(z1, z + k.r.uniform(0.5, 0.95))
            end = z1 if z1 - end < 0.3 else end
            k.block(Frame(), (NORTH[0] - 0.05, NORTH[1] + 0.05), (NORTH[2] - 0.13, NORTH[2] + k.r.uniform(-0.012, 0.0)), (z + 0.006, end - 0.006),
                    np.array(PALE) * k.r.uniform(0.66, 0.86), chip=0.03, worn=0.2, m=k.stone, skip="d")
            z = end
    # Its end at the mouth, and the ends that the opening left, in larger stones between the posts and the wall.
    for z, s in ((GATE[0], -1), (GATE[1], 1)):
        y = -0.1
        while y < NORTH[2] - 0.14:
            high = min(NORTH[2] - 0.13, y + k.r.uniform(0.28, 0.42))
            a, b = sorted((z + s * 0.02, z + s * k.r.uniform(0.42, 0.62)))
            for x0, x1 in ((NORTH[0] - 0.035, 40.15), (40.45, NORTH[1] + 0.035)):
                k.block(Frame(), (x0, x1), (y + 0.006, high - 0.006), (a, b), np.array(PALE) * k.r.uniform(0.50, 0.72), chip=0.022, m=k.stone)
            y = high
    k.wall(k.rubble, Frame(40.3, MOUTH - 0.01, 0), (-0.35, 0.35), (-0.3, NORTH[2] - 0.12), WALL, step=0.5)
    k.wall(k.rubble, Frame(34.8, MOUTH - 0.01, 0), (-0.40, 0.36), (-0.3, SOUTH[2]), WALL, step=0.5)


def gate(k):
    """The posts of the stair go on to the ground and carry a beam, so the wall between them could come down."""
    oak = np.array(OAK) * 0.95 * INDOORS
    for z in BENTS:
        k.block(Frame(), (40.07, 40.53), (-0.1, 0.16), (z - 0.21, z + 0.21), np.array(PALE) * 0.8, chip=0.03, m=k.stone, skip="d")
        k.beam(vec(40.3, 0.14, z), vec(40.3, 2.47, z), 0.28, 0.28, oak * k.r.uniform(0.9, 1.05), up=vec(0, 0, 1), chip=0.02)
    k.beam(vec(40.3, 2.60, BENTS[0] - 0.42), vec(40.3, 2.60, BENTS[1] + 0.42), 0.32, 0.27, oak, chip=0.022, cut=1.2)
    for z, s in ((BENTS[0], 1), (BENTS[1], -1)):
        # Bent knees, as the picture has under its arch.
        way = [(z + s * 0.11, 1.72), (z + s * 0.22, 2.08), (z + s * 0.46, 2.34), (z + s * 0.86, 2.50)]
        for (z0, y0), (z1, y1) in zip(way, way[1:]):
            k.beam(vec(40.3, y0, z0), vec(40.3, y1, z1), 0.17, 0.17, oak * 0.95, up=vec(1, 0, 0), chip=0.012)
    # The two ties end over the low wall. Here is what they rest on.
    for z in (-166.60, -171.40):
        k.block(Frame(), (39.92, 40.14), (NORTH[2] - 0.02, 2.70), (z - 0.19, z + 0.19), np.array(PALE) * 0.72, chip=0.02, m=k.stone)
        k.block(Frame(), (39.80, 40.12), (2.70, 2.885), (z - 0.17, z + 0.17), np.array(PALE) * 0.78, chip=0.02, m=k.stone)


def ceiling(k):
    """Brown boards on their joists, with a crack here and there, and the long plate that they end on."""
    oak = np.array((0.86, 0.72, 0.58)) * INDOORS
    x0, x1 = SOUTH[1] - 0.05, 38.47
    count = 15
    for i in range(count):
        a, b = x0 + (x1 - x0) * i / count, x0 + (x1 - x0) * (i + 1) / count
        z = BACK
        while z < MOUTH - 0.05:
            end = min(MOUTH, z + k.r.uniform(2.6, 4.6))
            y = 3.150 + k.r.uniform(0, 0.012)
            k.slab(k.oak, (a + 0.004, y, z + 0.004), (b - 0.004, y, z + 0.004), (b - 0.004, y, end - 0.004), (a + 0.004, y, end - 0.004), -UP, oak * k.r.uniform(0.72, 1.18), 1.3, None)
            z = end
    k.slab(k.oak, (x0, 3.19, BACK), (x0, 3.19, MOUTH), (x1, 3.19, MOUTH), (x1, 3.19, BACK), -UP, oak * 0.15, 6, None)
    k.slab(k.oak, (x0, 3.24, BACK), (x1, 3.24, BACK), (x1, 3.24, MOUTH), (x0, 3.24, MOUTH), UP, oak * 0.9, 1.6, None)
    for i in range(1, 8):
        z = BACK + (MOUTH - BACK) * i / 8
        k.beam(vec(x0 - 0.02, 3.08, z), vec(38.52, 3.08, z), 0.13, 0.14, oak * k.r.uniform(0.95, 1.2), chip=0.01, cut=1.2)
    k.beam(vec(38.585, 3.29, BACK), vec(38.585, 3.29, MOUTH), 0.27, 0.40, oak * 1.15, chip=0.02, cut=1.6)


def floor(k):
    """Dry, worn flags of many sizes. They go on through the arch and the gate. No water lies under a roof."""
    k.plain(k.stone, Frame(), (SOUTH[1], NORTH[0]), (-0.2, -0.012), (BACK, MOUTH), np.array(STONE) * 0.24, skip="dlr", spread=0)
    k.plain(k.stone, Frame(), (34.42, SOUTH[1]), (-0.2, -0.012), (MID - HALF, MID + HALF), np.array(STONE) * 0.24, skip="dr", spread=0)
    k.plain(k.stone, Frame(), (NORTH[0], 40.64), (-0.2, -0.012), GATE, np.array(STONE) * 0.24, skip="dl", spread=0)

    def lay(x0, x1, z0, z1):
        z = z0
        while z < z1 - 0.01:
            deep = min(z1 - z, k.r.uniform(0.55, 1.05))
            deep = z1 - z if z1 - z - deep < 0.3 else deep
            x = x0
            while x < x1 - 0.01:
                wide = min(x1 - x, k.r.uniform(0.55, 1.45))
                wide = x1 - x if x1 - x - wide < 0.3 else wide
                sunk = k.r.uniform(-0.010, 0.012)
                # What so many feet have trodden is lighter and lower.
                worn = np.exp(-((x + wide / 2 - 37.4) ** 2) / 1.6)
                k.block(Frame(), (x + 0.007, x + wide - 0.007), (-0.1, 0.030 - 0.012 * worn + sunk), (z + 0.007, z + deep - 0.007), FLAG * k.r.uniform(0.80, 1.14) * (0.92 + 0.22 * worn), chip=0.022, worn=0.25, m=k.fine, skip="d")
                x += wide
            z += deep

    lay(SOUTH[1], NORTH[0], BACK, MOUTH)
    lay(34.43, SOUTH[1], MID - HALF, MID + HALF)
    lay(NORTH[0], 40.63, *GATE)


def straw(k, x, z, many, long=(0.10, 0.34), y=0.045, base=(1.35, 1.05, 0.55)):
    for _ in range(many):
        a, l = k.r.uniform(0, 2 * pi), k.r.uniform(*long)
        p = vec(k.r.uniform(*x), y + k.r.uniform(0, 0.03), k.r.uniform(*z))
        d, s = vec(cos(a), k.r.uniform(-0.05, 0.05), sin(a)) * l, vec(-sin(a), 0, cos(a)) * 0.006
        k.tint(k.oak, np.array(base) * k.r.uniform(0.6, 1.1), 0.05)
        k.oak.face([p - s, p + d - s, p + d + s, p + s], UP, [(0, 0), (0, 0.2), (0.01, 0.2), (0.01, 0)])


def basket(k, x, z, r, high, y=0.04, base=WICKER, full=None):
    """Willow, woven in rows that go in and out, with a plaited rim."""
    f = Frame(x, z, k.r.uniform(0, 90), y)
    rows = max(4, round(high / 0.055))
    for i in range(rows):
        t, u = i / rows, (i + 1) / rows
        belly = lambda s: r * (0.80 + 0.20 * sin(pi * min(1, 0.25 + 0.55 * s)))
        k.tint(k.oak, base * (0.62 if i % 2 else 0.86) * k.r.uniform(0.9, 1.1), 0)
        out = 0.010 if i % 2 else 0.0
        k.lathe(k.oak, f, [(belly(t) + out, high * t), (belly(u) + out, high * u)], 16)
    top = r * (0.80 + 0.20 * sin(pi * 0.80))
    k.tint(k.oak, base * 0.95, 0)
    k.lathe(k.oak, f, [(top + 0.004, high - 0.03), (top + 0.028, high - 0.005), (top + 0.014, high + 0.022), (top - 0.016, high + 0.012), (top - 0.03, high - 0.05)], 16)
    if full is None:
        k.tint(k.oak, base * 0.28, 0)
        k.lathe(k.oak, f, [(top - 0.02, high - 0.02), (top - 0.05, high * 0.35), (0.0, high * 0.30)], 16)
    else:
        # Cloth or roots, heaped.
        k.tint(k.paper, full, 0.05)
        for j in range(9):
            a, d = j * 2.4, (0.0 if j == 0 else top * 0.52)
            s = top * k.r.uniform(0.34, 0.46)
            g = f.on(x=d * cos(a), y=high - 0.03, z=d * sin(a))
            k.tint(k.paper, np.array(full) * k.r.uniform(0.75, 1.15), 0.03)
            k.lathe(k.paper, g, [(s, -0.05), (s * 0.92, s * 0.32), (s * 0.55, s * 0.62), (0.0, s * 0.72)], 8)


def crate(k, f, x, y, z, base):
    """Split boards on four corner posts, open between them."""
    for a in (x[0] + 0.03, x[1] - 0.03):
        for b in (z[0] + 0.03, z[1] - 0.03):
            k.plain(k.oak, f, (a - 0.028, a + 0.028), y, (b - 0.028, b + 0.028), base * 0.8)
    rows = max(2, round((y[1] - y[0]) / 0.16))
    for i in range(rows):
        lo = y[0] + (y[1] - y[0]) * i / rows
        hi = lo + (y[1] - y[0]) / rows - 0.022
        for b in (z[0], z[1] - 0.018):
            k.plain(k.oak, f, (x[0] - 0.004, x[1] + 0.004), (lo, hi), (b, b + 0.018), base * k.r.uniform(0.75, 1.1))
        for a in (x[0], x[1] - 0.018):
            k.plain(k.oak, f, (a, a + 0.018), (lo, hi), z, base * k.r.uniform(0.75, 1.1))
    k.plain(k.oak, f, (x[0] + 0.02, x[1] - 0.02), (y[0] + 0.02, y[0] + 0.05), (z[0] + 0.02, z[1] - 0.02), base * 0.3)


def goods(k):
    """The two baskets and the crate stand where they always did, for whoever waits for the rain walks round them
    (`src/city/bellfoot_wait.rs`). The rest is along the walls, no further out than a body comes."""
    basket(k, 35.70, -170.0, 0.33, 0.42, full=(0.72, 0.60, 0.42))
    basket(k, 35.65, -171.1, 0.29, 0.36)
    oak = np.array(OAK) * 0.72 * INDOORS
    crate(k, Frame(35.55, -172.65), (-0.35, 0.35), (0.0, 0.64), (-0.25, 0.25), oak * 1.2)
    # A bench along the low wall, with what was not sold.
    f = Frame(39.77, -173.7, 0)
    k.beam(f.at(0, 0.45, -1.7), f.at(0, 0.45, 1.7), 0.31, 0.055, oak * 1.1, chip=0.012, cut=1.2)
    for z in (-1.45, 0.0, 1.45):
        k.plain(k.oak, f, (-0.13, 0.13), (0.03, 0.425), (z - 0.035, z + 0.035), oak * 0.8, skip="ud")
    basket(k, 39.77, -174.7, 0.15, 0.24, y=0.478, full=(0.34, 0.42, 0.52))
    basket(k, 39.77, -173.75, 0.15, 0.20, y=0.478, full=(0.9, 0.78, 0.55))
    basket(k, 39.77, -172.75, 0.14, 0.26, y=0.478)
    k.solids.append(([vec(39.61, -175.4), vec(39.95, -175.4), vec(39.95, -172.0), vec(39.61, -172.0)], 0.0, 0.48))
    # Planks and poles that lean in the corner by the tower.
    for i in range(7):
        x = 38.55 + 0.17 * i + k.r.uniform(-0.03, 0.03)
        k.beam(vec(x, 0.03, -176.25 + 0.02 * (i % 2)), vec(x + k.r.uniform(-0.12, 0.12), k.r.uniform(1.9, 2.75), -176.46), 0.15, 0.035, oak * k.r.uniform(0.7, 1.25), up=vec(0, 0, 1), chip=0.006)
    k.solids.append(([vec(38.45, -176.5), vec(39.75, -176.5), vec(39.75, -176.22), vec(38.45, -176.22)], 0.0, 2.3))
    # Rope on a peg, by the crate.
    for j in range(4):
        r = 0.17 + 0.012 * j
        ring = [vec(35.24 + 0.012 * (j % 2), 1.52 - 0.22 + r * 1.25 * sin(a), -173.75 + r * cos(a)) for a in np.linspace(0, 2 * pi, 15)]
        k.rope(ring, 0.014)
    k.beam(vec(35.14, 1.53, -173.75), vec(35.36, 1.57, -173.75), 0.045, 0.045, oak, chip=0.004)
    straw(k, (35.2, 36.3), (-173.4, -169.5), 60)
    straw(k, (39.2, 39.9), (-175.6, -171.9), 40)
    straw(k, (35.2, 39.8), (-176.4, -175.6), 40)


def bed(k):
    """Where Gile of Harne sleeps, under the stair and against the low wall by the mouth."""
    straw(k, (39.18, 39.90), (-167.2, -164.5), 230, (0.14, 0.42), 0.045)
    k.tint(k.paper, (0.42, 0.36, 0.30), 0)
    n, m = 7, 4
    g = lambda i, j: vec(39.24 + 0.62 * j / m + 0.03 * sin(i * 1.7), 0.095 + 0.030 * sin(i * 2.1 + j) * sin(j * 1.9), -166.75 + 1.5 * i / n + 0.04 * sin(j * 2.3))
    for i in range(n):
        for j in range(m):
            q = [g(i, j), g(i + 1, j), g(i + 1, j + 1), g(i, j + 1)]
            k.paper.face(q, UP, [(0, 0)] * 4, tones=[0.9 + 0.25 * sin(a * 2.1 + b) for a, b in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))])
    # His bundle.
    k.tint(k.paper, (0.62, 0.52, 0.40), 0)
    k.lathe(k.paper, Frame(39.62, -164.85, 0, 0.04), [(0.17, 0.0), (0.20, 0.08), (0.15, 0.17), (0.05, 0.22), (0.06, 0.27), (0.0, 0.27)], 10)


def door(k):
    """The cellar of the watch, which is barred. Everybody can see it, and it hides nothing."""
    f = Frame(36.825, BACK, 0)
    oak = np.array(OAK) * 0.55 * INDOORS
    k.plain(k.oak, f, (-0.62, 0.62), (0.03, 2.14), (0.0, 0.025), oak * 0.2, skip="bd", spread=0)
    for i in range(6):
        k.plain(k.oak, f, (-0.60 + 0.2 * i + 0.006, -0.40 + 0.2 * i - 0.006), (0.05, 2.12), (0.02, 0.075), oak * k.r.uniform(0.75, 1.15), skip="b")
    for y in (0.45, 1.70):
        k.plain(k.iron, f, (-0.58, 0.52), (y, y + 0.07), (0.075, 0.088), (1.5, 1.2, 1.0), skip="b")
    k.beam(f.at(-0.78, 1.10, 0.13), f.at(0.78, 1.10, 0.13), 0.13, 0.12, oak * 1.35, up=f.z, chip=0.01)
    for s in (-1, 1):
        k.plain(k.iron, f, (s * 0.70 - 0.03, s * 0.70 + 0.03), (0.98, 1.24), (0.0, 0.215), (1.4, 1.15, 1.0), skip="b")
        y = 0.0
        while y < 2.12:
            high = min(2.15, y + k.r.uniform(0.3, 0.5))
            a, b = sorted((s * 0.63, s * k.r.uniform(0.84, 1.02)))
            k.brick(f, (a, b), (y + 0.005, high - 0.005), (-0.02, 0.06), np.array(PALE) * k.r.uniform(0.55, 0.75))
            y = high
    k.brick(f, (-1.0, 1.0), (2.155, 2.50), (-0.02, 0.08), np.array(PALE) * 0.68)


def lamps(k):
    # The lights are where they always hung (`build_bellfoot_passage`).
    for z in (-166.86, -172.2):
        k.lantern(Frame(36.825, z).on(y=3.09), 0.17)
    k.beam(vec(35.13, 2.96, -164.7), vec(35.80, 2.96, -164.7), 0.035, 0.05, (1.5, 1.2, 1.0), chip=0, m=k.iron)
    k.beam(vec(35.14, 2.66, -164.7), vec(35.52, 2.94, -164.7), 0.028, 0.03, (1.5, 1.2, 1.0), chip=0, m=k.iron)
    k.lantern(Frame(35.72, -164.7).on(y=2.95), 0.17)


def papers(k, sheet):
    """What came off the wall to the square, and what was here. They are smaller than those out there."""
    # Beside the mouth stays free: the ward chalks its sign there.
    for f, heaps in ((INNER, ((-169.9, 1.80, 5, 0.22), (-172.0, 1.85, 11, 0.85), (-174.7, 1.75, 13, 1.0))), (SHADE, ((-172.9, 1.62, 8, 0.9), (-175.1, 1.62, 8, 0.7), (-166.6, 1.6, 5, 0.6))), (YARD, ((-173.2, 1.55, 11, 1.05), (-166.2, 1.5, 6, 0.75)))):
        top = 2.95 if f is INNER else 2.25
        light = 1.0 if f is YARD else INDOORS * 1.15
        for z, up, many, wide in heaps:
            for i in range(many):
                w, h = k.r.uniform(0.26, 0.46), k.r.uniform(0.38, 0.66)
                x, y = along(f, z + k.r.uniform(-wide, wide)), up + k.r.uniform(-0.42, 0.42)
                first = len(k.paper.c)
                sheet(k, f, x, min(y, top - h / 2), w, h, k.r.uniform(-0.10, 0.10), 0.026 + 0.004 * i)
                k.paper.c[first:] = [c * light for c in k.paper.c[first:]]


def solids(k):
    def box(x, z, y0, y1):
        k.solids.append(([vec(x[0], z[0]), vec(x[1], z[0]), vec(x[1], z[1]), vec(x[0], z[1])], y0, y1))

    x = SOUTH[:2]
    box(x, (BACK, MID - HALF), 0.0, SOUTH[2])
    box(x, (MID + HALF, MOUTH), 0.0, SOUTH[2])
    cuts = [HALF * s for s in (0, 0.45, 0.7, 0.85, 0.95, 1)]
    for a, b in zip(cuts, cuts[1:]):
        under = SPRING + RISE * max(0.0, 1 - (b / HALF) ** 2) ** 0.5
        for s in (-1, 1):
            box(x, tuple(sorted((MID + s * a, MID + s * b))), under, SOUTH[2])
    x = NORTH[:2]
    box(x, (BACK, GATE[0]), 0.0, NORTH[2])
    box(x, (GATE[1], MOUTH), 0.0, NORTH[2])
    box((40.14, 40.46), (GATE[0], GATE[1]), 2.46, 2.74)
    for z, s in ((GATE[0], 1), (GATE[1], -1)):
        box((40.21, 40.39), tuple(sorted((z, z + s * 0.30))), 2.10, 2.46)


def build(k, sheet):
    for part in (walls, gate, ceiling, floor, goods, bed, door, lamps, solids):
        part(k)
    papers(k, sheet)
