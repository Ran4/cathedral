"""What stands in the open yard: the hand crane, the bench with the carved round, stones, lime and
carts, and the mud and the chips under them. All places are in the plan of the city.
"""
from math import cos, hypot, pi, sin

import numpy as np

from kit import UP, Frame, noise, unit, vec
from workshop import HEMP, OAK, OLD, PALE, SOOTY, banker, capital, foil, stack, timber_pile

# The corner of the workshop, and how it is turned.
PLACE = (207.8, 118.3)
TURN = 150.0
# What the roof covers, along the gable and along the side. As ROOF in coswald.rs.
ROOFED = ((-1.15, 14.65), (-0.85, 18.85))
# What the trodden ground does to a stone that has lain on it for a year.
DUSTY = vec(0.86, 0.74, 0.58)
# The same on what was broken off this week. It is grey, or it looks like blocks of wood.
MUDDY = vec(0.80, 0.745, 0.67)
# The slab that the masons draw on lies a little over the yard.
TRACING = (209.6, 107.1, 241.6, 128.1)
TRACING_TOP = 0.105
# The heaps of stone of the plan: place, turn. Each is a box of 5 by 2.8 metres, 1.3 high.
STACKS = {
    "01": (228.2650677, 117.1636353, 7.88221504),
    "02": (189.4352288, 106.1665802, 10.8588362),
    "03": (244.3546982, 115.5201354, -14.0929568),
    "04": (222.9966239, 89.3959975, 7.66503822),
    "05": (245.3208305, 104.9484507, -8.09383370),
}


def here(x, z, turn=0.0, y=None):
    if y is None:
        x0, z0, x1, z1 = TRACING
        y = TRACING_TOP if x0 < x < x1 and z0 < z < z1 else 0.012
    return Frame(x - PLACE[0], z - PLACE[1], turn, y)


def build(k):
    crane(k, here(228.4, 114.1, turn=-35))
    bench(k, here(235.6, 112.4, turn=150))
    trolley(k, here(231.4, 111.4, turn=-68))
    screen(k, here(231.9, 114.75, turn=118))
    lime_pit(k)
    cart(k, here(200.6, 107.2, turn=-9))
    stage(k)
    timber_shed(k, here(212.5, 83.0))
    drawing(k)
    for name, (x, z, turn) in STACKS.items():
        # The capital of the week lies on 03, and a stall stands half in 05.
        heap_of_stone(k, here(x, z, turn, y=0.0), top=name not in ("03", "05"))
    # Odd ones, along the way that the stones take.
    for x, z, turn, size in ((209.3, 112.3, 20, (0.9, 0.42, 0.5)), (204.0, 112.0, -30, (0.7, 0.36, 0.45)), (230.4, 120.6, 40, (0.8, 0.4, 0.5)),
                             (233.6, 117.6, -20, (0.75, 0.38, 0.5))):
        g = here(x, z, turn)
        k.block(g, (-size[0] / 2, size[0] / 2), (-0.03, size[1]), (-size[2] / 2, size[2] / 2), PALE * 0.95, 0.025)
        k.solid(g, (-size[0] / 2, size[0] / 2), (-size[2] / 2, size[2] / 2), (0, size[1]))
    timber_pile(k, here(202.35, 129.85, turn=240), 6.2, 1.0, 2)
    # Short ends fill the corner between the crane and the stones. Nobody could turn round there.
    timber_pile(k, here(230.0, 114.75, turn=7), 1.5, 0.8, 3, thick=0.2)
    for x, z, turn in ((209.4, 110.4, 12), (207.0, 105.9, -8)):
        trestle(k, here(x, z, turn))
    half_done(k)
    offcuts(k)
    litter(k)
    rubble(k)
    chips(k)


def trestle(k, f):
    """A low stand with stones in a row, that somebody has counted."""
    for x in (-0.6, 0.6):
        for s in (-1, 1):
            k.beam(f.at(x, 0, s * 0.36), f.at(x, 0.5, s * 0.22), 0.09, 0.09, OLD, up=f.x, chip=0.01)
    for z in (-0.24, 0.0, 0.24):
        k.beam(f.at(-0.85, 0.54, z), f.at(0.85, 0.54, z), 0.225, 0.07, OLD, chip=0.01)
    a = -0.8
    while a < 0.55:
        b = a + k.r.uniform(0.26, 0.4)
        k.block(f, (a, b), (0.575, 0.575 + k.r.uniform(0.18, 0.27)), (-0.22, 0.2), PALE * 1.04, 0.012, skip="d")
        a = b + 0.03
    k.solid(f, (-0.85, 0.85), (-0.38, 0.38), (0, 0.82))


def crane(k, f):
    """A post on crossed sills with a jib that four braces hold up. X runs out under the jib."""
    r = k.r
    for turn, long in ((0, 0.98), (90, 0.98)):
        g = f.on(turn=turn)
        k.beam(g.at(-long, 0.10, 0), g.at(long, 0.10 + 0.001 * turn, 0), 0.26, 0.24, OLD, chip=0.03, cut=1.2)
        k.solid(g, (-long, long), (-0.13, 0.13), (0, 0.24))
        for s in (-1, 1):
            k.beam(g.at(s * long * 0.92, 0.2, 0), g.at(s * 0.14, 1.75, 0), 0.17, 0.19, OLD, chip=0.02, cut=1.2)
            k.solid(g, tuple(sorted((s * 0.2, s * long * 0.85))), (-0.1, 0.1), (0, 1.25))
    k.post(f, 0, 0, (0.1, 5.35), 0.40, OAK * 0.95, chip=0.035, cut=1.2)
    k.solid(f, (-0.21, 0.21), (-0.21, 0.21), (0, 5.3))
    back, tip = f.at(-1.75, 4.55, 0), f.at(3.0, 6.55, 0)
    k.beam(back, tip, 0.27, 0.33, OAK * 0.95, chip=0.025, cut=1.3)
    along = lambda t: back + (tip - back) * t
    for t, y in ((0.10, 3.0), (0.66, 2.75), (0.83, 3.35)):
        for z in (-0.13, 0.13):
            k.beam(f.at(0, y, z), along(t) + f.z * z * 0.8 - UP * 0.1, 0.15, 0.17, OAK * 0.92, chip=0.018, cut=1.4)
    # Rope wound tight round the post where the struts leave it, and round the jib. What was here
    # before drew 32 times four numbers, and the rest of the yard keeps the numbers that it had.
    k.r.uniform(size=128)
    own, k.r = k.r, np.random.default_rng(31)
    for low, turns in ((2.70, 7), (3.30, 4)):
        wound(k, lambda x, z, t: f.at(x, low + 0.041 * t, z), 0.2, 0.2, turns, 0.021)
    up = unit(np.cross(tip - back, f.z)) * -1
    wound(k, lambda x, z, t: along(0.36) + unit(tip - back) * 0.041 * t + f.z * x + up * z, 0.135, 0.165, 5, 0.021)
    k.r = own
    # The tackle: a block with its wheel under the jib, and one that carries the stone.
    reach = 2.1
    hook = f.at(reach, 5.96, 0)
    stone_y = 1.72 - f.o[1]
    over = f.on(reach, 5.78, 0)
    under = f.on(reach, 3.75, 0)
    for a in (0.02, -0.02):
        k.rope([hook + f.x * a + UP * 0.2, over.at(0, 0.08, 0)], 0.022)
    k.pulley(over, 0.21, OLD * 0.8)
    k.pulley(under.on(0, -0.05, 0, turn=12), 0.17, OLD * 0.8)
    for x, z in ((-0.15, 0), (0.15, 0), (0.05, 0.03)):
        k.rope([over.at(x, -0.28, z), under.at(x * 0.85, -0.2, z)], 0.021)
    # Its fall goes back over the jib to a windlass on the post.
    k.rope([over.at(-0.18, -0.2, 0), along(0.42) + UP * 0.02 - f.z * 0.2, f.at(-0.05, 1.32, -0.42)], 0.02)
    k.pole(f.at(-0.05, 1.3, -0.24), f.at(-0.05, 1.3, -0.72), 0.11, OLD, n=10, thin=1.0)
    for i in range(5):
        k.pole(f.at(-0.05, 1.3, -0.34 - i * 0.05), f.at(-0.05, 1.3, -0.385 - i * 0.05), 0.135, HEMP * (0.9 + 0.2 * (i % 2)), k.rope_batch, 9, 1.0)
    for a in (0.4, 2.0):
        k.pole(f.at(-0.05 - 0.5 * cos(a), 1.3 - 0.5 * sin(a), -0.66), f.at(-0.05 + 0.5 * cos(a), 1.3 + 0.5 * sin(a), -0.66), 0.024, OAK, n=6, thin=1.0)
    k.solid(f, (-0.5, 0.4), (-0.74, -0.2), (0.75, 1.8))
    # The stone hangs by two slings, a hand's breadth over the heap that it is to lie on.
    g = f.on(reach, 0, 0, turn=24)
    y0, y1 = stone_y, stone_y + 0.6
    k.block(g, (-0.44, 0.44), (y0, y1), (-0.36, 0.36), PALE * 1.06, 0.02)
    k.solid(g, (-0.46, 0.46), (-0.38, 0.38), (y0, y1))
    knot = g.at(0, y1 + 0.82, 0)
    for x in (-0.24, 0.24):
        ring = [g.at(x, y1 + 0.012, -0.36), g.at(x, y0 - 0.012, -0.372), g.at(x, y0 - 0.012, 0.372), g.at(x, y1 + 0.012, 0.372)]
        k.rope([knot, *ring, knot], 0.022)
    k.rope([knot, under.at(0, -0.42, 0)], 0.035)
    for i in range(3):
        k.lashing(knot - UP * (0.03 + 0.05 * i), UP, 0.06 - 0.008 * i, 0.05)
    k.rope([g.at(0.3, y0 + 0.2, 0.38), g.at(0.62, 0.9, 0.62), g.at(0.8, 0.02, 0.5)], 0.014, slack=0.05, parts=4)


def wound(k, at, wide, high, turns, r):
    """A rope wound round a squared timber, one turn on the other. `at(x, z, t)` is the place after `t` turns,
    `wide` and `high` are half of the timber. It lies on the faces and goes over the broken edges."""
    a, b, c = wide + r * 0.8, high + r * 0.8, 0.05
    ring = [(-a + c, -b), (a - c, -b), (a, -b + c), (a, b - c), (a - c, b), (-a + c, b), (-a, b - c), (-a, -b + c)]
    way = [at(*ring[i % 8], i / 8) for i in range(8 * turns + 1)]
    for i, (p, q) in enumerate(zip(way, way[1:])):
        k.pole(p, q, r, HEMP * (0.85 + 0.3 * ((i // 8) % 2)), k.rope_batch, 4, 1.0, ends=False, spread=0.05)


def bench(k, f):
    """The heavy table in front of everything, and on it the piece of tracery."""
    r = k.r
    long, wide, high = 2.5, 1.15, 0.86
    for i in range(4):
        z = -wide / 2 + wide * (i + 0.5) / 4
        a, b = -long / 2 + r.uniform(-0.05, 0.05), long / 2 + r.uniform(-0.05, 0.05)
        k.beam(f.at(a, high - 0.06, z), f.at(b, high - 0.06 + r.uniform(-0.006, 0.006), z), wide / 4 - 0.007, 0.12, OLD * 0.62, chip=0.014, cut=0.7, spread=0.08)
    for z in (-wide / 2 + 0.07, wide / 2 - 0.07):
        k.beam(f.at(-long / 2 + 0.1, high - 0.21, z), f.at(long / 2 - 0.1, high - 0.21, z), 0.09, 0.17, OLD * 0.66, chip=0.012, cut=0.8)
    for x in (-long / 2 + 0.3, long / 2 - 0.3):
        for s in (-1, 1):
            k.beam(f.at(x + 0.07 * np.sign(x), 0, s * (wide / 2 - 0.02)), f.at(x, high - 0.12, s * (wide / 2 - 0.16)), 0.13, 0.13, OLD, up=f.z, chip=0.014)
        k.beam(f.at(x, 0.3, -wide / 2 + 0.05), f.at(x, 0.3, wide / 2 - 0.05), 0.08, 0.12, OLD, chip=0.01)
    k.solid(f, (-long / 2, long / 2), (-wide / 2, wide / 2), (0, high))
    # It leans on a chip, towards whoever stands before the bench.
    tracery(k, f.on(0.2, high + 0.196, 0.06, turn=-24, pitch=-64), PALE * 1.12)
    k.block(f.on(0.28, high, -0.13, turn=-24), (-0.2, 0.2), (0, 0.17), (-0.08, 0.07), PALE, 0.014)
    k.solid(f, (-0.16, 0.6), (-0.34, 0.38), (high, high + 0.4))
    tools(k, f.on(0, high, 0))
    # A mould of the same round, cut out of a thin board, and a cup.
    k.barrel(f.on(-0.98, high, 0.30), 0.06, 0.13, (0.75, 0.62, 0.48), full=(0.25, 0.2, 0.15), n=10, solid=False)
    k.barrel(f.on(-0.72, high, 0.41), 0.055, 0.11, (0.62, 0.5, 0.4), full=(0.25, 0.2, 0.15), n=10, solid=False)
    # Beside it a cask with a coil of rope on its lid.
    c = f.on(-1.72, 0, 0.1)
    k.barrel(c, 0.36, 0.78, OLD * 0.95)
    for i in range(11):
        t = i / 11
        ring = 0.27 + 0.035 * sin(i * 2.4)
        n = 14
        for j in range(n):
            a, b = 2 * pi * j / n + i, 2 * pi * (j + 1) / n + i
            y = 0.80 + 0.021 * i
            k.pole(c.at(ring * cos(a), y, ring * sin(a)), c.at(ring * cos(b), y + 0.002, ring * sin(b)), 0.021, HEMP * 1.05, k.rope_batch, 5, 1.0, ends=False, spread=0.06)


def scroll():
    """The line of the scroll: an S of two rounds that touch, each wound in at its end."""
    r, lean = 0.165, 0.21
    t = np.linspace(0, 1, 90)
    a = lean + t * 5.35
    way = r * (1 - 0.30 * t**2.2)
    one = np.stack([-r * cos(lean) + way * np.cos(a), -r * sin(lean) + way * np.sin(a)], 1)
    return np.concatenate([one[::-1], -one]), np.array([-r * cos(lean), -r * sin(lean)])


def tracery(k, f, base):
    """A piece of flowing tracery for the north tower, half done, as on the bench in the old picture: an S
    of two rounds with a moulded edge, three deep foils with points between them in each, a dagger on either
    side. One corner still has the rough stone on it, and both ends are broken as they came from the bed."""
    line, middle = scroll()
    half, deep, count = (0.365, 0.225), 0.10, (80, 48)
    u, v = np.meshgrid(*(np.linspace(-h, h, n + 1) for h, n in zip(half, count)), indexing="ij")
    ease = lambda x: np.clip(x, 0, 1) ** 2 * (3 - 2 * np.clip(x, 0, 1))
    rough = noise(np.stack([u * 34, v * 34, u * 0], -1).reshape(-1, 3), 5).reshape(u.shape)
    fine = noise(np.stack([u * 90, v * 90, u * 0], -1).reshape(-1, 3), 6).reshape(u.shape)
    d = np.min([np.hypot(u - x, v - y) for x, y in line], 0)
    face = 0.0011 * fine
    for s in (-1, 1):
        c = middle * s
        within = np.hypot(u - c[0], v - c[1])
        face -= 0.007 * ease((0.150 - within) / 0.012)
        foils = np.max([0.0585 - np.hypot(u - c[0] - 0.0635 * cos(a), v - c[1] - 0.0635 * sin(a)) for a in (s * 1.2 + 2 * pi * i / 3 for i in range(3))], 0)
        face += 0.007 * np.exp(-(((foils + 0.007) / 0.006) ** 2)) - 0.048 * ease(foils / 0.019)
        # A leaf lies on the ground of each foil.
        face += 0.018 * ease((foils - 0.024) / 0.028)
        # The dagger between the round and the edge. One of them is only scratched on.
        x, y = u + s * 0.015 - s * 0.03, v - s * 0.150
        x, y = x * cos(0.5) - y * sin(0.5) * 0.4, y + 0.25 * x
        dagger = 1 - (x / 0.085) ** 2 - np.abs(y / 0.030) ** 1.5
        face -= 0.040 * ease(dagger / 0.55) if s > 0 else 0.004 * np.exp(-((dagger / 0.12) ** 2))
    # The moulded edge of the scroll, with a hollow on either side.
    face += 0.017 * np.sqrt(np.clip(1 - (d / 0.0155) ** 2, 0, 1)) - 0.010 * np.exp(-(((d - 0.0235) / 0.006) ** 2))
    raw = ease((u * 1.0 - v * 0.9 - 0.36) / 0.05)
    face = face * (1 - raw) + raw * (0.020 + 0.007 * rough)
    # The outline: straight along the sides, broken at the ends, and one corner gone.
    end, side = np.abs(u / half[0]) ** 5, np.abs(v / half[1]) ** 5
    lost = np.clip(-u / half[0] + v / half[1] - 1.45, 0, None)
    ragged = noise(np.stack([u * 13, v * 13, u * 0], -1).reshape(-1, 3), 7).reshape(u.shape)
    x = u - np.sign(u) * end * (0.016 + 0.016 * ragged + 0.004 * rough) + 0.09 * lost
    y = v - np.sign(v) * side * (0.003 + 0.004 * ragged + 0.0015 * rough) - 0.055 * lost
    p = np.stack([x, y, face], -1)
    along, over = np.gradient(p, axis=0), np.gradient(p, axis=1)
    normal = np.cross(along, over)
    m = k.fine
    k.tint(m, base, 0.02)
    dust = 0.40 + 0.60 * np.clip((face + 0.045) / 0.048, 0, 1)
    at = lambda q: f.at(*p[q])
    for i in range(count[0]):
        for j in range(count[1]):
            c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            m.face([at(q) for q in c], f.z, [(p[q][0], -p[q][1]) for q in c], [f.way(*normal[q]) for q in c], [dust[q] for q in c])
    # Its sides, all the way round. The picture runs on over the corners.
    a, b = count
    rim = [(i, 0) for i in range(0, a, 4)] + [(a, j) for j in range(0, b, 3)] + [(i, b) for i in range(a, 0, -4)] + [(0, j) for j in range(b, 0, -3)]
    run = 0.0
    for q, r in zip(rim, rim[1:] + rim[:1]):
        way = p[r] - p[q]
        step = hypot(way[0], way[1])
        low = [p[e] * (1, 1, 0) - (0, 0, deep) for e in (q, r)]
        m.face([at(q), at(r), f.at(*low[1]), f.at(*low[0])], f.way(way[1], -way[0], 0), [(run, -p[q][2]), (run + step, -p[r][2]), (run + step, deep), (run, deep)])
        run += step


def tools(k, f):
    """Mallets, chisels, a pair of dividers and a square, left where a hand put them."""
    r = k.r
    for x, z, turn in ((0.98, 0.18, 35), (1.02, -0.22, 62)):
        g = f.on(x, 0.055, z, turn=turn)
        k.pole(g.at(-0.06, 0.012, 0), g.at(0.09, 0.012, 0), 0.062, OAK * 1.05, n=10, thin=0.86)
        k.pole(g.at(0.09, 0.005, 0), g.at(0.27, -0.025, 0), 0.017, OAK * 1.2, n=6, thin=1.1)
    for i in range(9):
        x, z, turn = r.uniform(-0.55, 0.95), r.uniform(0.22, 0.48) * r.choice([-1, 1]), r.uniform(-30, 50)
        if -0.2 < x < 0.62:
            x = 0.68 + 0.03 * i if i % 2 else -0.62 - 0.03 * i
        g = f.on(x, 0.012, z, turn=turn)
        long = r.uniform(0.17, 0.26)
        k.pole(g.at(0, 0, 0), g.at(long, 0, 0), 0.009, (2.4, 2.2, 2.0), k.iron, 5, 1.0)
        k.beam(g.at(long, 0, 0), g.at(long + 0.045, 0, 0), 0.028, 0.006, (3.0, 2.8, 2.6), chip=0, m=k.iron)
    g = f.on(0.62, 0.01, -0.36, turn=-15)
    for s in (-1, 1):
        k.pole(g.at(0, 0.004, 0), g.at(0.42, 0.004, s * 0.11), 0.008, (2.2, 2.0, 1.8), k.iron, 5, 0.5)
    g = f.on(-0.85, 0.008, -0.38, turn=8)
    k.beam(g.at(0, 0, 0), g.at(0.5, 0, 0), 0.045, 0.012, OAK * 1.25, chip=0)
    k.beam(g.at(0.02, 0, 0), g.at(0.02, 0, 0.32), 0.045, 0.012, OAK * 1.25, chip=0)


def trolley(k, f):
    """A low truck with a load of white stone."""
    r = k.r
    for z in (-0.40, 0.40):
        k.beam(f.at(-0.98, 0.27, z), f.at(0.98, 0.27, z), 0.12, 0.12, OLD, chip=0.014, cut=1.0)
    for x in np.linspace(-0.85, 0.85, 5):
        k.beam(f.at(x, 0.35, -0.52), f.at(x, 0.35, 0.52), 0.24, 0.05, OLD, chip=0.008)
    for x in (-0.6, 0.6):
        k.pole(f.at(x, 0.17, -0.55), f.at(x, 0.17, 0.55), 0.04, OLD, n=8, thin=1.0)
        for z in (-0.50, 0.50):
            k.tint(k.oak, OLD * 0.7)
            k.lathe(k.oak, f.on(x, 0.17, z, pitch=90), [(0, -0.05), (0.15, -0.05), (0.17, -0.035), (0.17, 0.035), (0.15, 0.05), (0, 0.05)], 14)
            k.tint(k.iron, (1.5, 1.2, 1.0), 0.05)
            k.lathe(k.iron, f.on(x, 0.17, z, pitch=90), [(0.174, -0.036), (0.174, 0.036)], 14)
    # The pole lies on the ground.
    k.beam(f.at(0.95, 0.24, 0), f.at(1.95, 0.04, 0.12), 0.08, 0.08, OLD, chip=0.01)
    k.beam(f.at(1.93, 0.05, -0.15), f.at(1.93, 0.05, 0.4), 0.06, 0.06, OLD, chip=0.01)
    y = 0.378
    rows = (((-0.86, -0.30), (-0.29, 0.27), (0.28, 0.86)), ((-0.80, -0.18), (-0.16, 0.36), (0.38, 0.8)))
    for level, row in enumerate(rows):
        for i, (a, b) in enumerate(row):
            for z0, z1 in ((-0.47, 0.0), (0.012, 0.47)):
                if level and i == 2 and z0 < 0:
                    continue
                h = r.uniform(0.27, 0.31)
                k.block(f.on(0, 0, 0, turn=r.uniform(-2, 2)), (a, b), (y + level * 0.30, y + level * 0.30 + h), (z0 + 0.02 * level, z1 - 0.02 * level), PALE * r.uniform(0.98, 1.1), 0.016)
    k.block(f.on(-0.2, y + 0.615, 0.05, turn=9), (-0.33, 0.33), (0, 0.2), (-0.24, 0.24), PALE * 1.05, 0.016)
    k.solid(f, (-1.0, 1.0), (-0.55, 0.55), (0, 1.15))
    k.solid(f, (1.0, 1.95), (-0.1, 0.25), (0, 0.3))


def screen(k, f):
    """A stone out of a parapet, with a blind arch cut in its face."""
    w, h, d = 1.25, 0.98, 0.62

    def high(u, v):
        v = v + h / 2
        z = 0.0
        for c in (-0.31, 0.31):
            x = abs(u - c)
            if x > 0.275:
                continue
            half, spring = 0.25, 0.46
            if v < 0.1 or v > 0.93:
                continue
            reach = half - x if v < spring else 0.40 - hypot(x + 0.15, (v - spring) * 0.92)
            if reach > 0:
                z = -min(0.07, reach * 1.6)
                # Two small lights with a foiled eye over them.
                for s in (-0.12, 0.12):
                    y = abs((u - c) - s)
                    arch = 0.095 - y if v < 0.44 else 0.15 - hypot(y + 0.055, v - 0.44)
                    if arch > 0:
                        z -= min(0.045, arch * 2)
                eye = foil(u - c, v - 0.63, 4, 0.045, 0.045)
                if eye > 0:
                    z -= min(0.045, eye * 2.4)
        return z + 0.003 * float(noise([(u * 9, v * 9, 1)], 7)[0])

    k.carved(f.on(0, h / 2, d / 2), (w, h), (52, 40), high, deep=0.1, base=PALE)
    k.block(f, (-w / 2, w / 2), (-0.02, h), (-d / 2, d / 2 - 0.09), PALE, 0.02)
    # Its top is still rough.
    for i in range(7):
        x = -w / 2 + 0.1 + i * 0.175
        k.block(f.on(x, h - 0.02, k.r.uniform(-0.12, 0.12), turn=k.r.uniform(-40, 40)), (-0.11, 0.11), (0, k.r.uniform(0.04, 0.1)), (-0.13, 0.13), PALE, 0.03)
    k.solid(f, (-w / 2, w / 2), (-d / 2, d / 2 + 0.02), (0, h + 0.05))


def half_done(k):
    """What the masons have between the crane and the bench: stone from the quarry, stone that is square, and
    stone that is half of what it is to be. One squeezes through between them."""
    foot_stone(k, here(230.25, 113.42, turn=-20), 0.9)
    g = here(231.25, 113.5, turn=30)
    k.block(g, (-0.4, 0.4), (-0.03, 0.46), (-0.3, 0.3), PALE * 0.86, 0.04, worn=0.3)
    k.solid(g, (-0.4, 0.4), (-0.3, 0.3), (0, 0.46))
    banker(k, here(234.1, 115.95, turn=18), None, size=(1.05, 0.85), solid=False)
    foot_stone(k, here(234.1, 115.95, turn=18).on(y=0.72), 0.8, solid=False)
    k.solid(here(234.1, 115.95, turn=18), (-0.53, 0.53), (-0.43, 0.43), (0, 1.4))
    k.block(here(226.75, 114.98, turn=24), (-0.36, 0.36), (-0.03, 0.58), (-0.28, 0.28), PALE * 0.9, 0.045, worn=0.3)
    k.solid(here(226.75, 114.98, turn=24), (-0.36, 0.36), (-0.28, 0.28), (0, 0.58))
    # Drums for a pier, two on each other.
    for x, z, y, size, tone in ((236.5, 117.6, 0.0, 0.42, 0.95), (236.53, 117.57, 0.47, 0.41, 1.04), (237.35, 118.3, 0.0, 0.42, 0.9)):
        g = here(x, z, turn=40 * x).on(y=y)
        k.tint(k.stone, PALE * tone, 0.04)
        k.lathe(k.stone, g, [(0.0, 0.0), (size - 0.02, 0.0), (size, 0.02), (size, 0.44), (size - 0.02, 0.46), (0.0, 0.46)], 16)
    k.drum(here(236.5, 117.6), 0.42, (0, 0.93), n=10)
    k.drum(here(237.35, 118.3), 0.42, (0, 0.46), n=10)
    stack(k, here(233.35, 121.0, turn=14), (-1.15, 1.15), (-0.62, 0.62), 0.92, loose=2)
    rough_heap(k, here(235.75, 120.75), 1.25, 0.8, 34)
    k.barrel(here(204.0, 126.35), 0.22, 0.45, OLD * 0.9)
    # On the other side of the way, where the carts are emptied.
    rough_heap(k, here(196.75, 105.35), 1.3, 0.75, 34)


def foot_stone(k, f, long, solid=True):
    """A stone for the foot of a pier. One half has its rolls, and the other is still square."""
    r, top, back = k.r, 0.62, -0.3
    edge = [(0.36, 0.0), (0.36, 0.13), (0.335, 0.15), (0.355, 0.19), (0.355, 0.23), (0.33, 0.27), (0.27, 0.29), (0.25, 0.32), (0.26, 0.35),
            (0.29, 0.37), (0.30, 0.40), (0.28, 0.44), (0.21, 0.46), (0.20, top)]
    k.tint(k.stone, PALE * 1.05, 0.03)
    left = -long / 2
    for (d0, y0), (d1, y1) in zip(edge, edge[1:]):
        k.stone.quad(f.at(left, y0, d0), f.at(0, y0, d0), f.at(0, y1, d1), f.at(left, y1, d1), normal=f.way(0, d0 - d1, y1 - y0))
    ring = [(back, top / 2), (back, 0.0), *edge, (back, top)]
    k.stone.face([f.at(left, y, d) for d, y in ring], -f.x, ring)
    k.stone.quad(f.at(left, top, back), f.at(0, top, back), f.at(0, top, 0.2), f.at(left, top, 0.2), normal=f.y)
    k.stone.quad(f.at(left, 0, back), f.at(0, 0, back), f.at(0, top, back), f.at(left, top, back), normal=-f.z)
    k.block(f, (0, long / 2), (-0.02, top + 0.02), (back - 0.01, 0.385), PALE * 0.94, 0.03, worn=0.25)
    # The strokes of the chisel have come this far.
    for i in range(3):
        k.block(f, (-0.07 * (i + 1), -0.07 * i), (0.0, 0.29 - 0.08 * i), (0.2, 0.378 - 0.006 * i), PALE * 0.98, 0.008)
    if solid:
        k.solid(f, (left, long / 2), (back, 0.38), (0, top))


def rough_heap(k, f, reach, high, count):
    """Stone as it comes from the quarry, tipped off a cart."""
    r = k.r
    for i in range(count):
        a, t = 2.4 * i + r.uniform(-0.4, 0.4), ((i + 0.5) / count) ** 0.5
        s = r.uniform(0.20, 0.34) * (1.15 - 0.4 * t)
        g = f.on(reach * t * cos(a), max(0.4 * s, high * (1 - t) ** 0.8 - 0.3 * s), reach * t * sin(a), turn=r.uniform(0, 360), pitch=r.uniform(-24, 24), roll=r.uniform(-24, 24))
        k.block(g, (-s * r.uniform(0.7, 1.2), s), (-s * 0.6, s * r.uniform(0.5, 0.8)), (-s * r.uniform(0.6, 0.9), s * 0.8), PALE * r.uniform(0.62, 0.94), 0.05, worn=0.35)
    k.drum(f, reach + 0.1, (0, 0.42), n=12)
    k.drum(f, reach * 0.72, (0, high * 0.75), n=12)
    k.drum(f, reach * 0.4, (0, high + 0.12), n=10)


def litter(k):
    """Broken boards and wedges, trodden into the dirt."""
    r, taken = k.r, [ring for ring, low, _ in k.solids if low < 0.3]
    for x, z, reach, count in ((229.6, 112.4, 2.4, 6), (234.0, 117.0, 2.8, 9), (206.6, 113.6, 3.2, 8), (199.4, 104.8, 3.0, 6), (208.6, 127.4, 3.4, 9), (192.6, 109.4, 3.0, 7),
                               (238.6, 119.6, 2.4, 6), (212.4, 86.6, 4.4, 8)):
        for _ in range(count):
            a, d, long = r.uniform(0, 2 * pi), reach * r.power(1.4), r.uniform(0.25, 1.3)
            g = here(x + d * cos(a), z + d * sin(a), r.uniform(0, 360))
            a, b = g.at(-long / 2, 0.03, 0), g.at(long / 2, 0.03 + r.uniform(0, 0.025), 0)
            if any(inside(ring, q[0], q[2]) for ring in taken for q in (a, g.o, b)) or swept(g.o[0] + PLACE[0], g.o[2] + PLACE[1]) > -0.4:
                continue
            k.beam(a, b, r.uniform(0.05, 0.17), 0.028, OLD * DUSTY ** r.uniform(0, 0.6) * r.uniform(0.6, 1.05), chip=0)


def inside(ring, x, z):
    """Is a place in the plan of a solid?"""
    turns = [(b[0] - a[0]) * (z - a[1]) - (b[1] - a[1]) * (x - a[0]) for a, b in zip(ring, [*ring[1:], ring[0]])]
    return min(turns) >= 0 or max(turns) <= 0


# Where offcuts lie, off every way that somebody walks: a place, how far they reach and how many.
OFFCUTS = (
    (229.8, 112.9, 1.7, 22), (232.7, 113.0, 1.3, 18), (234.4, 114.5, 1.7, 26), (231.7, 117.0, 1.9, 30), (235.2, 118.4, 2.0, 26), (233.2, 122.4, 1.6, 16),
    (206.4, 111.9, 1.5, 12), (202.5, 110.4, 1.6, 14), (198.0, 106.6, 2.0, 18), (191.9, 107.4, 1.8, 14), (222.4, 91.6, 2.2, 14), (243.4, 107.4, 1.6, 10),
)


def offcuts(k):
    """Corners and ends that nobody needs, from a fist to a loaf of bread for ten. The largest is as high as a
    step, so nobody is stopped by one."""
    r, taken = k.r, [ring for ring, low, _ in k.solids if low < 0.3]
    for x, z, reach, count in OFFCUTS:
        for _ in range(count):
            a, d = r.uniform(0, 2 * pi), reach * r.power(1.5)
            s, tone = r.uniform(0.05, 0.15), r.uniform(0.66, 1.02)
            g = here(x + d * cos(a), z + d * sin(a), r.uniform(0, 360)).on(pitch=r.uniform(-9, 9), roll=r.uniform(-9, 9))
            if any(inside(ring, g.o[0], g.o[2]) for ring in taken) or swept(g.o[0] + PLACE[0], g.o[2] + PLACE[1]) > 0.2:
                continue
            k.block(g, (-s * r.uniform(0.8, 1.5), s), (-0.03, s * r.uniform(0.7, 1.25)), (-s * 0.9, s * r.uniform(0.5, 0.9)), PALE * MUDDY ** r.uniform(0, 1) * tone, 0.018, m=k.fine, worn=0.3, skip="d")


def lime_pit(k):
    """The pit where the lime is slaked, white all round, with its tubs."""
    r = k.r
    f = here(206.1, 109.7)
    n = 13
    for i in range(n):
        a = 2 * pi * i / n
        g = f.on(1.22 * cos(a), 0, 1.22 * sin(a), turn=-a * 180 / pi + 90 + r.uniform(-7, 7))
        k.block(g, (-0.29, 0.29), (-0.05, 0.2 + r.uniform(-0.03, 0.07)), (-0.17, 0.17), PALE * vec(1.1, 1.1, 1.12), 0.03)
    # White, but not so white that the sun leaves no shape in it.
    k.tint(k.lime, (0.90, 0.89, 0.86), 0.0)
    k.lathe(k.lime, f, [(1.12, 0.10), (0.7, 0.115), (0.3, 0.105), (0.0, 0.11)], 18)
    k.drum(f, 1.42, (0, 0.24), n=12)
    k.heap(k.lime, here(204.35, 109.0), (0.95, 0.75), 0.55, (0.88, 0.87, 0.83), seed=5)
    k.drum(here(204.35, 109.0), 0.72, (0, 0.5))
    k.heap(k.lime, here(207.6, 108.5), (0.55, 0.45), 0.2, (0.82, 0.80, 0.75), seed=8)
    k.barrel(here(205.0, 111.2), 0.42, 0.66, OLD, full=(0.94, 0.93, 0.90))
    k.barrel(here(207.9, 109.75), 0.24, 0.42, OLD, full=(0.96, 0.95, 0.92))
    # The hoe lies over the rim.
    k.pole(f.at(-0.1, 0.14, 0.25), f.at(1.85, 0.36, 1.0), 0.02, OAK, n=6, thin=1.0)
    k.beam(f.at(-0.24, 0.12, 0.1), f.at(-0.04, 0.12, 0.42), 0.18, 0.02, (1.6, 1.4, 1.2), chip=0, m=k.iron)
    for i, (x, z) in enumerate(((203.6, 110.4), (203.35, 109.85), (203.75, 110.0))):
        g = here(x, z, turn=40 * i, y=0.012 + (0.24 if i == 2 else 0))
        k.tint(k.cloth, (0.72, 0.69, 0.62), 0.06)
        k.lathe(k.cloth, g, [(0.05, 0), (0.24, 0.03), (0.27, 0.13), (0.2, 0.22), (0.07, 0.27), (0.09, 0.31), (0, 0.3)], 9)
    k.solid(here(203.55, 110.1), (-0.45, 0.45), (-0.5, 0.5), (0, 0.5))


def cart(k, f):
    """A cart from the quarry, tipped on its shafts, with three stones still on it."""
    tip = f.on(0, 0.68, 0, roll=-9)
    for z in (-0.52, 0.52):
        k.beam(tip.at(-1.25, 0.12, z), tip.at(3.0, 0.10, z * 0.82), 0.11, 0.12, OLD, chip=0.014, cut=1.2)
    for x in np.arange(-1.15, 1.2, 0.25):
        k.beam(tip.at(x, 0.21, -0.68), tip.at(x + 0.01, 0.21, 0.68), 0.24, 0.045, OLD, chip=0)
    for s in (-1, 1):
        k.wheel(f.on(0, 0.68, s * 0.86, roll=k.r.uniform(0, 30)), 0.66, OLD)
        for x in (-1.1, 0.0, 1.05):
            k.beam(tip.at(x, 0.2, s * 0.66), tip.at(x, 0.72, s * 0.72), 0.07, 0.07, OLD, up=f.z, chip=0.008)
        k.beam(tip.at(-1.2, 0.66, s * 0.72), tip.at(1.2, 0.66, s * 0.72), 0.05, 0.14, OLD, chip=0.008, cut=1.2)
    k.pole(f.at(0, 0.68, -0.95), f.at(0, 0.68, 0.95), 0.05, OLD, n=8, thin=1.0)
    for x0, x1, h, z0, z1 in ((-1.0, -0.25, 0.44, -0.5, 0.5), (-0.2, 0.42, 0.40, -0.52, 0.0), (-0.18, 0.5, 0.36, 0.04, 0.5)):
        k.block(tip, (x0, x1), (0.235, 0.235 + h), (z0, z1), PALE * 1.03, 0.02)
    k.solid(f, (-1.3, 1.25), (-0.96, 0.96), (0, 1.5))
    k.solid(f, (1.25, 2.95), (-0.52, 0.52), (0, 0.75))


def stage(k):
    """The loading stage beside the gable, as high as a cart with its load, with a post to lift by."""
    r = k.r
    f = Frame(0, 0, TURN, 0.012).on(15.8, 0, 2.55)
    w, d, high = 1.85, 1.35, 2.15
    for x in (-w, 0, w):
        for z in (-d, d):
            k.post(f, x, z, (-0.2, high - 0.1), 0.24, OLD, chip=0.02, cut=1.2)
        k.beam(f.at(x, high - 0.18, -d - 0.25), f.at(x, high - 0.18, d + 0.3), 0.22, 0.24, OLD, chip=0.018, cut=1.4)
    for z in (-d, d):
        k.beam(f.at(-w, 0.25, z), f.at(0, high - 0.4, z), 0.12, 0.14, OLD, chip=0.01)
        k.beam(f.at(w, 0.25, z), f.at(0, high - 0.4, z), 0.12, 0.14, OLD, chip=0.01)
    x = -w - 0.3
    while x < w + 0.3:
        b = r.uniform(0.2, 0.31)
        k.beam(f.at(x + b / 2, high, -d - 0.3 + r.uniform(-0.08, 0.08)), f.at(x + b / 2, high, d + 0.35 + r.uniform(-0.08, 0.12)), b - 0.01, 0.07, OLD, chip=0, cut=1.4)
        x += b
    k.solid(f, (-w - 0.15, w + 0.15), (-d - 0.15, d + 0.15), (-0.2, high + 0.03))
    for x0, x1, z0, z1, h in ((-1.6, -0.75, -0.9, -0.3, 0.4), (-0.6, 0.15, -1.0, -0.45, 0.36), (-1.4, -0.8, -0.2, 0.4, 0.34), (0.95, 1.6, 0.2, 0.75, 0.42)):
        k.block(f, (x0, x1), (high + 0.04, high + 0.04 + h), (z0, z1), PALE, 0.02)
    # Under it, dark: casks and odd stone.
    stack(k, f, (-1.5, -0.3), (-1.0, 0.6), 0.9, base=SOOTY * 1.3, solid=False, loose=0)
    k.barrel(f.on(0.7, 0, 0.6), 0.36, 0.8, OLD * 0.8, solid=False)
    k.barrel(f.on(1.35, 0, 0.2), 0.34, 0.76, OLD * 0.8, solid=False)
    # The post, its arm, and a wheel.
    k.post(f, 0.55, -0.75, (0.0, 6.3), 0.26, OLD, chip=0.022, cut=1.3)
    a, b = f.at(0.55, 6.1, -1.3), f.at(0.55, 6.1, 1.9)
    k.beam(a, b, 0.2, 0.24, OLD, chip=0.018, cut=1.3)
    k.beam(f.at(0.55, 4.6, -0.65), f.at(0.55, 5.98, 0.75), 0.15, 0.16, OLD, chip=0.014)
    k.pulley(f.on(0.55, 5.9, 1.65, turn=90), 0.15, OLD * 0.8)
    k.rope([f.at(0.55, 5.6, 1.78), f.at(0.55, 3.0, 1.78)], 0.018)
    k.rope([f.at(0.55, 5.6, 1.52), f.at(0.62, 2.5, -0.5)], 0.018, slack=0.12, parts=5)
    # Two planks come down to it from the gallery.
    for z in (-1.02, -0.72):
        k.beam(f.at(-1.2, high + 0.07, z + 0.35), f.at(-1.95, 3.62, z - 0.85), 0.28, 0.05, OAK, chip=0)


def timber_shed(k, f):
    """An open shed on the north side of the yard, where long timber dries, and what leans on it."""
    r = k.r
    w, back, front = 6.5, -2.3, 2.2
    rise = lambda z: 3.35 + (4.35 - 3.35) * (z - back) / (front - back)
    for x in np.linspace(-w, w, 5):
        for z in (back, front):
            k.block(f, (x - 0.24, x + 0.24), (-0.3, 0.16), (z - 0.24, z + 0.24), PALE * 0.85, 0.025)
            k.post(f, x, z, (0.14, rise(z) - 0.14), 0.24, OLD, lean=0.03, chip=0.02, cut=1.4)
            k.solid(f, (x - 0.19, x + 0.19), (z - 0.19, z + 0.19), (-0.3, 3.0))
            for s in (-1, 1):
                if abs(x + s) < w:
                    k.beam(f.at(x + s * 0.08, rise(z) - 1.0, z), f.at(x + s * 0.8, rise(z) - 0.2, z), 0.12, 0.13, OLD, chip=0.008)
        k.beam(f.at(x, rise(back - 0.3), back - 0.3), f.at(x, rise(front + 0.6), front + 0.6), 0.16, 0.18, OLD, chip=0.012, cut=1.5)
    for z in (back, front):
        k.beam(f.at(-w - 0.4, rise(z) - 0.12, z), f.at(w + 0.4, rise(z) - 0.12, z), 0.18, 0.2, OLD, chip=0.014, cut=1.6)
    # Its roof is of boards, two deep, with a stone here and there against the wind.
    x = -w - 0.6
    while x < w + 0.6:
        b = r.uniform(0.24, 0.36)
        for y, a, c in ((0.13, back - 0.55, 0.3), (0.17, 0.0, front + 0.85)):
            tail = r.uniform(-0.1, 0.1)
            k.beam(f.at(x + b / 2, rise(a) + y, a), f.at(x + b / 2, rise(c + tail) + y, c + tail), b - 0.012, 0.035, OLD * r.uniform(0.9, 1.25), chip=0)
        x += b
    for _ in range(9):
        x, z = r.uniform(-w, w), r.uniform(back, front)
        k.block(f.on(x, rise(z) + 0.19, z, turn=r.uniform(0, 90), pitch=-12.5), (-0.17, 0.17), (0, 0.13), (-0.13, 0.13), PALE * 0.75, 0.03)
    for i in range(int(2 * w / 0.3)):
        x = -w + 0.15 + i * 0.3
        k.beam(f.at(x, 0.25, back - 0.14), f.at(x, 2.3 + r.uniform(-0.05, 0.05), back - 0.14), 0.285, 0.03, OLD * r.uniform(0.85, 1.15), up=f.z, chip=0)
    k.solid(f, (-w, w), (back - 0.2, back - 0.05), (-0.3, 2.35))
    # Baulks in three bays and planks in the fourth, and bent timber for the next arch before them.
    for x, long, wide, rows, thick in ((-4.75, 2.9, 1.9, 4, 0.3), (-1.55, 2.9, 1.9, 5, 0.24), (1.7, 2.8, 1.8, 3, 0.34), (4.9, 2.8, 1.7, 7, 0.09)):
        timber_pile(k, f.on(x, 0, -1.0), long, wide, rows, thick)
    k.solid(f, (-w, w), (back - 0.1, 0.05), (0, 1.2))
    timber_pile(k, f.on(-3.2, 0, 3.7, turn=3), 7.4, 1.3, 2, 0.32)
    for i in range(9):
        x = 6.75 + 0.05 * (i % 3)
        k.pole(f.at(x + 0.5, 0, -1.9 + i * 0.32), f.at(x, 4.6 + r.uniform(-0.5, 0.9), -1.5 + i * 0.26), 0.055, OAK * r.uniform(0.8, 1.1), n=6)
    k.solid(f, (6.6, 7.35), (-2.05, 0.8), (0, 3.0))


def drawing(k):
    """The next window, drawn out in its full size on the masons' slab, where nothing stands on it."""
    f = here(216.4, 122.6, turn=180, y=TRACING_TOP + 0.005)
    k.tint(k.lime, (0.95, 0.93, 0.88), 0.0)

    def line(p, q, wide=0.028):
        p, q = vec(p[0], 0, p[1]), vec(q[0], 0, q[1])
        side = unit(np.cross(q - p, UP)) * wide / 2
        k.lime.quad(*(f.at(*v) for v in (p - side, q - side, q + side, p + side)), normal=UP)

    def arc(x, z, r, a, b, wide=0.028):
        t = np.linspace(a, b, max(3, int(abs(b - a) * r / 0.22)))
        for s, e in zip(t, t[1:]):
            line((x + r * cos(s), z + r * sin(s)), (x + r * cos(e), z + r * sin(e)), wide)

    half, foot, spring = 2.6, 3.4, -0.4
    radius = 1.62 * half
    end = float(np.arccos((radius - half) / radius))
    for more, wide in ((0.0, 0.034), (0.3, 0.024)):
        for s in (-1, 1):
            line((s * (half + more), foot), (s * (half + more), spring), wide)
            c = s * (half - radius)
            stop = float(np.arccos((radius - half) / (radius + more)))
            t = np.linspace(0, stop, 18)
            at = [(c + s * (radius + more) * cos(v), spring - (radius + more) * sin(v)) for v in t]
            for p, q in zip(at, at[1:]):
                line(p, q, wide)
    line((-half - 1.0, foot), (half + 1.0, foot), 0.022)
    line((-half - 0.7, spring), (half + 0.7, spring), 0.016)
    line((0, foot + 0.5), (0, spring - radius * sin(end) - 0.7), 0.016)
    third = half * 2 / 3
    for x in (-third / 2, third / 2):
        for d in (-0.08, 0.08):
            line((x + d, foot), (x + d, spring - 0.2))
    for c in (-third, 0, third):
        arc(c - third * 0.25, spring - 0.1, third * 0.75, -1.23, 0)
        arc(c + third * 0.25, spring - 0.1, third * 0.75, pi, pi + 1.23)
    arc(0, spring - 2.15, 1.0, 0, 2 * pi, 0.034)
    arc(0, spring - 2.15, 0.84, 0, 2 * pi)
    for i in range(6):
        a = 2 * pi * i / 6
        arc(0.48 * cos(a), spring - 2.15 + 0.48 * sin(a), 0.25, 0, 2 * pi, 0.022)


def heap_of_stone(k, f, top):
    """Real stones round the plain box that the city puts there. Its solid is the city's too."""
    r = k.r
    x, z, high = 2.5, 1.4, 1.3
    levels = [0.0, 0.34, 0.66, 0.99, high - (0.004 if not top else 0.0)]
    for i, (y0, y1) in enumerate(zip(levels, levels[1:])):
        for turn, half, deep in ((0, x, z), (180, x, z), (90, z, x), (-90, z, x)):
            g = f.on(turn=turn)
            a = -half
            while a < half - 0.05:
                b = a + r.uniform(0.55, 1.15)
                if half - b < 0.4:
                    b = half
                out = r.uniform(0.012, 0.05)
                k.block(g, (a + 0.005, b - 0.005), (y0 + 0.004 - (0.03 if i == 0 else 0), y1 - 0.003), (deep - 0.3, deep + out), PALE * r.uniform(0.82, 1.04), 0.018, skip=("b", "bu", "bud")[(i < 3) + (i == 0)])
                a = b
    if not top:
        return
    # One more course lies over part of it, and a few stones that wait for a cart.
    a = -x + r.uniform(0, 0.4)
    while a < x - 0.4:
        b = min(a + r.uniform(0.6, 1.1), x)
        for z0, z1 in ((-z, -z / 3), (-z / 3, z / 3), (z / 3, z)):
            if r.random() < 0.72:
                h = r.uniform(0.02, 0.05) if r.random() < 0.5 else r.uniform(0.26, 0.34)
                if h > 0.2:
                    k.solid(f, (a, b), (z0, z1), (high - 0.05, high + h))
                k.block(f.on(turn=r.uniform(-1.5, 1.5)), (a + 0.008, b - 0.008), (high - 0.02, high + h), (z0 + 0.008, z1 - 0.008), PALE * r.uniform(0.86, 1.06), 0.018, skip="d")
            else:
                k.block(f, (a + 0.008, b - 0.008), (high - 0.02, high + 0.012), (z0 + 0.008, z1 - 0.008), PALE * 0.9, 0.018, skip="d")
        a = b


# Where the work leaves its mark: a place, how far it reaches, and how thick the chips lie.
WORK = (
    (227.8, 115.0, 6.4, 1.0), (235.6, 114.4, 4.6, 1.0), (231.2, 113.2, 3.6, 0.9), (206.1, 109.8, 5.2, 0.35),
    (206.4, 116.6, 6.4, 0.8), (201.0, 113.6, 5.6, 0.7), (200.8, 107.6, 4.2, 0.4), (204.4, 126.0, 7.0, 0.4),
    (213.5, 114.6, 6.4, 0.3), (220.0, 117.4, 6.6, 0.3), (194.8, 109.0, 5.0, 0.4), (198.4, 119.6, 8.0, 0.4),
    (214.0, 122.0, 6.0, 0.15), (222.0, 123.0, 5.0, 0.15), (193.0, 124.0, 9.0, 0.2), (190.4, 114.0, 6.0, 0.2),
    (232.6, 108.2, 4.6, 0.3), (226.4, 110.4, 5.4, 0.3), (240.4, 118.6, 5.6, 0.35), (235.4, 123.4, 5.0, 0.25), (209.6, 129.4, 6.0, 0.25),
    (210.6, 135.0, 4.6, 0.15), (191.0, 104.6, 5.4, 0.25), (228.0, 121.6, 5.0, 0.2), (196.0, 131.0, 8.0, 0.25), (204.6, 133.0, 5.0, 0.15), (187.0, 130.0, 5.0, 0.15),
)


def chips(k):
    """Flakes from the chisels, thickest where most is cut. They are too small for the shadow map."""
    r = k.r
    total = sum(w * reach**2 for _, _, reach, w in WORK)
    k.tint(k.fine, PALE, 0.0)
    for x, z, reach, w in WORK:
        for _ in range(int(1300 * w * reach**2 / total)):
            a, d = r.uniform(0, 2 * pi), reach * r.power(1.4) * 0.95
            g = here(x + d * cos(a), z + d * sin(a), r.uniform(0, 360))
            s = 0.02 + 0.09 * r.power(0.5)
            k.fine.brush = PALE * MUDDY ** r.uniform(0, 1.2) * r.uniform(0.55, 1.0)
            tip = g.at(r.uniform(-0.3, 0.3) * s, s * r.uniform(0.35, 0.8), r.uniform(-0.3, 0.3) * s)
            n = r.integers(3, 5)
            if swept(g.o[0] + PLACE[0], g.o[2] + PLACE[1]) > 0.4:
                continue
            ring = [g.at(s * r.uniform(0.7, 1.25) * cos(t), 0.004, s * r.uniform(0.6, 1.0) * sin(t)) for t in np.arange(n) * 2 * pi / n]
            for p, q in zip(ring, ring[1:] + ring[:1]):
                k.fine.face([p, q, tip], (p + q) / 2 - g.o + UP * 0.02, [(0, 0), (s, 0), (s / 2, -s)])


def rubble(k):
    """Broken pieces as large as a fist or a loaf, in drifts beside the stones that they came from."""
    r = k.r
    for x, z, reach, count in ((229.6, 112.7, 2.6, 110), (233.4, 111.4, 2.4, 90), (232.6, 116.4, 2.4, 90), (227.2, 112.6, 2.2, 60), (206.9, 112.9, 3.0, 70),
                               (202.2, 110.2, 2.4, 50), (198.6, 106.0, 2.8, 50), (209.4, 108.8, 2.0, 36), (205.6, 119.6, 2.6, 44), (212.6, 118.0, 3.4, 40),
                               (235.0, 118.6, 2.6, 80), (236.2, 110.2, 1.8, 30), (221.0, 114.6, 3.6, 40), (208.8, 125.6, 2.8, 44), (210.4, 131.6, 3.0, 36),
                               (240.4, 119.4, 2.8, 44), (192.4, 110.6, 2.8, 44), (228.6, 121.6, 2.6, 36), (216.6, 111.6, 3.0, 30), (190.4, 104.0, 2.4, 30)):
        for _ in range(count):
            a, d = r.uniform(0, 2 * pi), reach * r.power(1.2)
            s = 0.025 + 0.10 * r.power(0.6)
            if swept(x + d * cos(a), z + d * sin(a)) > 0.2:
                continue
            g = here(x + d * cos(a), z + d * sin(a), r.uniform(0, 360)).on(pitch=r.uniform(-16, 16), roll=r.uniform(-16, 16))
            k.tint(k.fine, PALE * MUDDY ** r.uniform(0, 1) * r.uniform(0.62, 1.0), 0.08)
            high = s * r.uniform(0.45, 0.9)
            low = [g.at(p * s * r.uniform(0.75, 1.2), -0.02, q * s * r.uniform(0.6, 1.0)) for p, q in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
            top = [g.at(p * s * r.uniform(0.3, 0.95), high * r.uniform(0.7, 1.1), q * s * r.uniform(0.3, 0.85)) for p, q in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
            k.fine.quad(*top, normal=g.y)
            for i in range(4):
                j = (i + 1) % 4
                k.fine.quad(low[i], low[j], top[j], top[i], normal=(low[i] + low[j]) / 2 - g.at(0, 0, 0))


def beyond(x, z):
    """How far a place is out of the trodden ground: 0 well inside, 1 where the last of it ends."""
    least = 9.0
    for a, b, reach, _ in WORK:
        least = min(least, hypot(x - a, z - b) - reach * 1.02)
    return max(least / 2.2 + 0.5, swept(x, z))


def swept(x, z):
    """The masons keep the slab clean where the next window is drawn: over 1 there, and 0 a step away."""
    dx, dz = max(212.3 - x, 0, x - 220.5), max(118.2 - z, 0, z - 127.4)
    return 1.2 - hypot(dx, dz) / 1.1


def roofed(x, z):
    """How far in under the roof a place is, in metres. Under 0 it rains there."""
    f = Frame(0, 0, TURN)
    at = vec(x - PLACE[0], 0, z - PLACE[1])
    return min(min(at @ way - a, b - at @ way) for way, (a, b) in zip((f.x, -f.z), ROOFED))


def earth():
    """The floor of the workshop. No rain comes there, so it is the same dirt without its water, and lies
    whole. The mud laps over its edge."""
    f = Frame(0, 0, TURN)
    (x0, x1), (z0, z1) = ROOFED
    xs, zs = np.linspace(x0, x1, 21), np.linspace(z0, z1, 26)
    p = np.array([f.at(x, 0, -z) + UP * 0.031 for x in xs for z in zs], np.float32)
    n = len(zs)
    i = [q for a in range(len(xs) - 1) for b in range(n - 1) for q in ((a * n + b, a * n + b + 1, (a + 1) * n + b + 1), (a * n + b, (a + 1) * n + b + 1, (a + 1) * n + b))]
    i = np.array(i, np.uint32)
    if np.cross(p[i[0, 1]] - p[i[0, 0]], p[i[0, 2]] - p[i[0, 0]])[1] < 0:
        i = i[:, ::-1].copy()
    return dict(p=p, n=np.tile(np.array([0, 1, 0], np.float32), (len(p), 1)), uv=on_sheet(p), c=np.tile(np.array([1.45, 1.45, 1.45, 1], np.float32), (len(p), 1)), i=i)


def on_sheet(p):
    """Where a place lies in the picture of the mud. The tracks of the carts run along the picture, and the
    carts come and go along X."""
    return (np.stack([p[:, 2] + PLACE[1], p[:, 0] + PLACE[0]], 1) / 7.0).astype(np.float32)


def mud():
    """The dirt over the paving, as two sheets: one on the yard and one on the masons' slab. Its fourth
    number says how thick it lies. The heights are over the ground."""
    x0, z0, x1, z1 = TRACING
    p, c, i = [], [], []
    step = 0.8
    for on_slab in (False, True):
        xs = np.arange(181.2, 243.8, step)
        zs = np.arange(100.4, 141.0, step)
        if on_slab:
            xs, zs = np.linspace(x0, x1, 41), np.linspace(z0, z1, 27)
        first = {}
        for a in range(len(xs) - 1):
            for b in range(len(zs) - 1):
                corners = [(a, b), (a, b + 1), (a + 1, b + 1), (a + 1, b)]
                if min(beyond(xs[m], zs[n]) for m, n in corners) > 1.1:
                    continue
                if min(roofed(xs[m], zs[n]) for m, n in corners) > 1.4:
                    continue
                if not on_slab:
                    # The slab hides what lies under it.
                    if all(x0 + 0.05 < xs[m] < x1 - 0.05 and z0 + 0.05 < zs[n] < z1 - 0.05 for m, n in corners):
                        continue
                for key in corners:
                    if key not in first:
                        first[key] = len(p)
                        x, z = xs[key[0]], zs[key[1]]
                        p.append((x - PLACE[0], (TRACING_TOP + 0.008) if on_slab else 0.037, z - PLACE[1]))
                        tone = 1 + 0.10 * float(noise([(x / 3.1, 0, z / 3.1)], 21)[0])
                        # Never over 1: the camera of the game does not clip it.
                        t = min(1.0, max(0.0, 1.25 - 1.15 * beyond(x, z)), max(0.0, 1 - roofed(x, z) / 1.4))
                        c.append((tone, tone, tone, t * t * (3 - 2 * t)))
                q = [first[key] for key in corners]
                i += [(q[0], q[1], q[2]), (q[0], q[2], q[3])]
    p = np.array(p, np.float32)
    uv = on_sheet(p)
    n = np.tile(np.array([0, 1, 0], np.float32), (len(p), 1))
    return dict(p=p, n=n, uv=uv, c=np.array(c, np.float32), i=np.array(i, np.uint32))
