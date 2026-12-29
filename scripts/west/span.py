"""A bridge that crosses nothing. Carpenters have no guild in Ombreval and no yard, so they put a bridge between two lofts
together here on the open ground, a hand's breadth at a time, before they take it apart and raise it over its lane.

Every joint has its number cut beside it in strokes, on both timbers, or nobody would find them again. The end towards
the crossing has its roof already. At the other one the last pair of rafters still hangs from three poles.
"""
from math import cos, pi, sin

import numpy as np

from fronts import Framer
from kit import UP, Mason, Side, unit, vec
from ruin import roof_row
from square import OLD
from wares import colour

# New oak is yellow, and what has stood for some weeks has begun to turn grey.
NEW, AGED = OLD * vec(0.80, 0.70, 0.52), OLD * vec(0.62, 0.58, 0.50)
# Half its length and half its breadth, its floor over the ground, and the top of its posts.
LONG, WIDE, FLOOR, PLATE = 4.8, 1.12, 0.98, 3.12
BAYS = np.linspace(-LONG + 0.12, LONG - 0.12, 5)
RIDGE, EAVE = 1.22, 0.34


def strokes(k, s, u, y, count, r, high=0.085):
    """A number as a carpenter cuts it: one stroke for each, with a cross stroke over the fifth."""
    k.dark.brush, k.dark.shift = colour((0.020, 0.014, 0.010)), np.zeros(2)
    five, rest = divmod(count, 5)
    x = u - 0.022 * (rest + 2 * five - 1) / 2
    def cut(p, q, w=0.0055):
        d = unit(vec(q[0] - p[0], q[1] - p[1], 0))
        n = (-d[1] * w, d[0] * w)
        ring = [(p[0] - n[0], p[1] - n[1]), (q[0] - n[0], q[1] - n[1]), (q[0] + n[0], q[1] + n[1]), (p[0] + n[0], p[1] + n[1])]
        k.dark.face([s.at(a, b, 0.004) for a, b in ring], s.out, [(0, 0)] * 4)
    for _ in range(five):
        cut((x - 0.018, y + high / 2), (x, y - high / 2))
        cut((x + 0.018, y + high / 2), (x, y - high / 2))
        x += 0.044
    for _ in range(rest):
        cut((x + r.uniform(-0.003, 0.003), y - high / 2), (x + r.uniform(-0.003, 0.003), y + high / 2))
        x += 0.024


def trestle(k, plot, x, r):
    """Two pairs of legs under a beam. They stand on the ground as it is."""
    head = plot.f
    top = plot.y(0, 0) + FLOOR - 0.42
    tone = AGED * 0.72
    a, b = head.at(x, 0, -1.62), head.at(x, 0, 1.62)
    a[1] = b[1] = top
    k.beam(a, b, 0.24, 0.22, tone, chip=0.02)
    for z in (-1.18, 1.18):
        for way in (-1, 1):
            foot = plot.at(x + way * 0.36, -0.08, z * 1.12)
            k.beam(foot, head.at(x + way * 0.05, 0, z) * (1, 0, 1) + UP * (top - 0.02), 0.13, 0.13, tone * 1.1, up=head.z, chip=0.012, ends=False)
        k.beam(plot.at(x - 0.27, 0.22, z * 1.09), plot.at(x + 0.27, 0.22, z * 1.09), 0.05, 0.10, tone, chip=0)
    g = plot.spot(x, 0)
    k.solid(g, (-0.42, 0.42), (-1.62, 1.62), (-0.3, float(top - g.o[1]) + 0.12))


def rafters(k, at, r, tone, mark, z_out=True):
    """A pair of rafters with a collar, from eaves to eaves, in the plane that `at(z, y)` gives."""
    e = WIDE + EAVE
    fall = RIDGE / WIDE
    for way in (-1, 1):
        k.beam(at(way * e, -EAVE * fall), at(-way * 0.05, RIDGE + 0.05), 0.12, 0.15, tone * r.uniform(0.92, 1.08), chip=0.012)
    k.beam(at(-0.66, 0.50), at(0.66, 0.50), 0.10, 0.13, tone * 0.95, chip=0.01)
    a, b = at(0.0, 0.5), at(1.0, 0.5)
    along, up = unit(b - a), unit(at(0, 1.0) - at(0, 0.0))
    out = np.cross(along, up)
    for way in (-1, 1):
        s = Side(at(0, 0), along * way, out * way)
        s.o = s.o + s.out * 0.062
        for u in (-0.55, 0.55):
            strokes(k, _Tilted(s, up), u, 0.50, mark, r, 0.07)


class _Tilted:
    """A side whose heights go along another line than straight up, for what hangs askew."""

    def __init__(self, s, up):
        self.s, self.up, self.out = s, up, s.out

    def at(self, u, y, d=0.0):
        return self.s.o + self.s.along * u + self.up * y + self.out * d


def build(k, w, plot, r):
    f = plot.f.on()
    f.o = f.o * (1, 0, 1) + UP * plot.y(0, 0)
    wood = Framer(k, Mason(k), True)
    for x in (-3.55, 0.0, 3.55):
        trestle(k, plot, x, r)
    # The two long beams, the floor of planks between them, and the plates over the posts.
    number = 0
    for way in (-1, 1):
        z = way * WIDE
        for a, b in ((-LONG, 0.35), (0.35, LONG)):
            k.beam(f.at(a, FLOOR - 0.17, z), f.at(b, FLOOR - 0.17, z), 0.24, 0.28, NEW * r.uniform(0.9, 1.0), chip=0.02, cut=2.3)
        for a, b in ((-LONG, -0.5), (-0.5, LONG)):
            k.beam(f.at(a, PLATE + 0.10, z), f.at(b, PLATE + 0.10, z), 0.20, 0.20, NEW * r.uniform(0.88, 1.0), chip=0.016, cut=2.3)
        s = Side(f.at(0, 0, z), f.x, f.z * way)
        for i, x in enumerate(BAYS):
            number += 1
            k.beam(f.at(x, FLOOR - 0.03, z), f.at(x, PLATE, z), 0.19, 0.19, (NEW if i % 2 else AGED) * r.uniform(0.92, 1.05), up=f.z, chip=0.016)
            for side, d in ((s, 0.0), (Side(f.at(0, 0, z), -f.x, -f.z * way), 0.0)):
                g = Side(side.o + side.out * 0.099, side.along, side.out)
                u = x if side is s else -x
                strokes(k, g, u, PLATE - 0.20, i + 1, r)
                strokes(k, Side(side.o + side.out * 0.104, side.along, side.out), u, PLATE + 0.10, i + 1, r, 0.075)
            # The braces, from the posts up to the plate, two and two like a row of arches.
            for to in (-1, 1):
                if (i == 0 and to < 0) or (i == len(BAYS) - 1 and to > 0):
                    continue
                p = [(x + to * 0.06, PLATE - 0.92), (x + to * 0.16, PLATE - 0.48), (x + to * 0.44, PLATE - 0.14), (x + to * 0.80, PLATE + 0.02)]
                for a, b in zip(p, p[1:]):
                    k.beam(f.at(*a, z), f.at(*b, z), 0.10, 0.15, NEW * 0.92, up=f.way(-(b[1] - a[1]), b[0] - a[0], 0), chip=0.01, spread=0.05, ends=False)
        # Boards as high as a rail on three bays, and nothing yet on the last one.
        for i, (a, b) in enumerate(zip(BAYS, BAYS[1:])):
            k.beam(f.at(a, FLOOR + 1.02, z), f.at(b, FLOOR + 1.02, z), 0.13, 0.12, NEW * 0.95, chip=0.012)
            if i == 0:
                continue
            n = 9
            for j in range(n):
                u0, u1 = a + 0.10 + (b - a - 0.20) * j / n, a + 0.10 + (b - a - 0.20) * (j + 1) / n
                if i == 1 and way > 0 and j < 4:
                    continue
                k.plain(k.oak, f, (u0 + 0.004, u1 - 0.004), (FLOOR, FLOOR + 0.965), (z - 0.02, z + 0.02), (AGED if j % 3 else NEW) * r.uniform(0.72, 1.0), skip="d", spread=0.1)
    n = 38
    for i in range(n):
        x0, x1 = -LONG + 2 * LONG * i / n, -LONG + 2 * LONG * (i + 1) / n
        if i in (1, 2):
            # Two are not down yet: one sees the trestle between them.
            continue
        k.plain(k.oak, f, (x0 + 0.005, x1 - 0.005), (FLOOR - 0.035, FLOOR + 0.015), (-WIDE + 0.10, WIDE - 0.10), (AGED if i % 4 else NEW) * r.uniform(0.66, 0.92), spread=0.08, skip="lr" if i % 5 else "")
    for i, x in enumerate(BAYS):
        k.beam(f.at(x, FLOOR - 0.17, -WIDE), f.at(x, FLOOR - 0.17, WIDE), 0.18, 0.22, AGED * 0.8, chip=0, ends=False)
        k.beam(f.at(x, PLATE + 0.24, -WIDE - 0.14), f.at(x, PLATE + 0.24, WIDE + 0.14), 0.15, 0.16, NEW * 0.95, chip=0.014)
    # The roof: tiles on the half towards the crossing, then laths, then bare rafters.
    over = PLATE + 0.32
    ends = np.linspace(-LONG + 0.12, LONG - 0.12, 9)
    for i, x in enumerate(ends):
        if i == 0:
            continue
        if x < 0.4 or i == len(ends) - 1:
            rafters(k, lambda z, y, x=x: f.at(x, over + y, z), r, NEW, i + 1)
    fall = RIDGE / WIDE
    e = WIDE + EAVE
    roofs, tiles = {}, vec(0.86, 0.80, 0.72)
    s = Side(f.o, f.z, f.x)
    for way in (-1, 1):
        lo, hi = over - EAVE * fall + 0.10, over + RIDGE + 0.14
        roofs[way] = wood.slope(s.at(way * e, lo, LONG + 0.30), s.at(way * e, lo, 0.25), s.at(0, hi, 0.25), s.at(0, hi, LONG + 0.30), sag=0.02, step=1.2, rolls=0.45, base=tiles, seed=31 + way, verge="lr")
        for t in np.linspace(0.06, 0.94, 7):
            z, y = e * (1 - t), lo - 0.03 + (hi - lo) * t
            k.beam(f.at(-2.75 + 0.10 * sin(9 * t), y, way * z), f.at(0.35, y, way * z), 0.055, 0.03, NEW * r.uniform(0.9, 1.1), up=f.way(0, WIDE, way * RIDGE), chip=0)
    wood.seated_ridge(s, 0.0, roofs, (LONG + 0.30, 0.25), tiles, (0.55, 0.70), 4)
    k.beam(f.at(-LONG + 1.0, over + RIDGE - 0.03, 0), f.at(0.4, over + RIDGE - 0.03, 0), 0.10, 0.14, NEW, chip=0)
    # Steps of sawn blocks up to it, and a pole across the other end, where it goes no further.
    # All are as high as each other, from the ground as it is there, and the floor is the last. Whoever plays goes up
    # 22 cm at a time.
    low = plot.y(LONG + 1.61, 0)
    rise = plot.y(0, 0) + FLOOR - low
    for n in range(5):
        x, y = LONG + 0.17 + 0.32 * (4 - n), rise * (n + 1) / 6
        g = plot.spot(x, 0, r.uniform(-3, 3))
        foot = low - g.o[1]
        for j in range(3):
            z0 = -0.72 + 0.48 * j
            k.plain(k.oak, g, (-0.155, 0.155), (-0.2, foot + y - r.uniform(0.0, 0.015)), (z0 + 0.006, z0 + 0.474), NEW * r.uniform(0.7, 0.95), spread=0.12, skip="d")
        k.solid(g, (-0.165, 0.165), (-0.73, 0.73), (-0.3, foot + y))
    k.rope([f.at(-LONG + 0.12, FLOOR + 0.62, -WIDE), f.at(-LONG + 0.12, FLOOR + 0.62, WIDE)], 0.014, slack=0.10, parts=6)
    shears(k, plot, f, over, r)
    # What stops a body: the floor, and the two sides of it.
    k.solid(f, (-LONG, LONG), (-WIDE + 0.05, WIDE - 0.05), (FLOOR - 0.35, FLOOR + 0.015))
    for way in (-1, 1):
        k.solid(f, (-LONG, LONG), sorted((way * (WIDE - 0.10), way * (WIDE + 0.12))), (-0.5, FLOOR + 1.08))
    k.solid(f, (-LONG, LONG), (-WIDE, WIDE), (over, over + RIDGE))
    timber(k, plot, r)
    bench(w, plot, r)
    k.told.append(roof_row(plot, 0, over + 0.6, (0.25, LONG + 0.3), (-WIDE - EAVE, WIDE + EAVE)))


def shears(k, plot, f, over, r):
    """Three poles tied together at the top, with a block and tackle, and the last pair of rafters in the air."""
    top = f.at(-LONG - 0.75, 7.0, 0)
    tone = OLD * vec(0.60, 0.55, 0.47)
    for x, z in ((-LONG + 0.35, -2.55), (-LONG + 0.35, 2.55), (-LONG - 3.6, 0.1)):
        foot = plot.at(x, -0.25, z)
        k.pole(foot, top + unit(top - foot) * 0.55, 0.085, tone * r.uniform(0.9, 1.1), n=7, thin=0.7)
        k.solid(plot.spot(x, z), (-0.13, 0.13), (-0.13, 0.13), (-0.3, 2.2))
    k.lashing(top, UP, 0.16, 0.26)
    g = f.on()
    g.o = top - UP * 0.35
    k.rope([top, g.o], 0.02, n=4)
    k.pulley(g, 0.13, OLD * 0.6)
    hang = f.at(-LONG - 0.55, over + 1.95, 0.0)
    low = f.on()
    low.o = hang + UP * 0.62
    k.pulley(low, 0.11, OLD * 0.6)
    for d in (-0.05, 0.05):
        k.rope([g.at(d, -0.24, 0), low.at(d, -0.08, 0)], 0.013, n=3)
    # The fall of the rope comes down to a peg in the ground, and the rest lies there in a coil.
    peg = plot.at(-LONG - 2.3, 0.18, 1.9)
    k.rope([g.at(0.08, -0.2, 0), peg], 0.013, n=3, slack=0.12, parts=6)
    k.pole(plot.at(-LONG - 2.4, -0.2, 1.98), plot.at(-LONG - 2.2, 0.42, 1.80), 0.035, OLD * 0.5, n=5)
    c = plot.spot(-LONG - 2.1, 2.35)
    for i in range(3):
        ring = [c.at((0.26 - 0.02 * i) * cos(a), 0.02 + 0.03 * i, (0.26 - 0.02 * i) * sin(a)) for a in np.linspace(0, 2 * pi, 11)]
        k.rope(ring, 0.015, n=3)
    turn, tip = np.radians(17), np.radians(6)
    across = f.way(sin(turn) * 1.0, sin(tip), cos(turn))
    across = unit(across)
    up = unit(UP - across * (UP @ across))
    rafters(k, lambda z, y: hang + across * z + up * (y - RIDGE), r, NEW, 1)
    for z in (-0.35, 0.35):
        k.rope([low.at(0, -0.30, 0), hang + across * z + up * (-RIDGE * abs(z) / WIDE + 0.09)], 0.013, n=3)


def timber(k, plot, r):
    """Beams that have been squared, laid up on bearers to dry, and a heap of what the axes took off them."""
    z = 5.0
    for x in (-3.0, 0.2, 3.3):
        k.beam(plot.at(x, 0.08, z - 0.75), plot.at(x, 0.08, z + 0.75), 0.20, 0.18, AGED * 0.6, chip=0)
    y = 0.18
    for row, count in enumerate((5, 4, 3)):
        for i in range(count):
            c = z + (i - (count - 1) / 2) * 0.29
            a, b = -3.9 + r.uniform(-0.4, 0.4), 3.9 + r.uniform(-0.5, 0.5)
            k.beam(plot.at(a, y + 0.12, c), plot.at(b, y + 0.12, c), 0.24, 0.23, (NEW if r.random() < 0.5 else AGED) * r.uniform(0.75, 1.0), chip=0.014, cut=2.2)
        y += 0.24
        if row < 2:
            for x in (-2.8, 0.3, 3.1):
                k.beam(plot.at(x, y + 0.02, z - 0.62 + 0.12 * row), plot.at(x, y + 0.02, z + 0.62 - 0.12 * row), 0.06, 0.04, AGED * 0.7, chip=0)
            y += 0.045
    k.solid(plot.spot(0, z), (-4.2, 4.2), (-0.75, 0.75), (-0.3, 0.98))
    chips = vec(1.0, 0.86, 0.58)
    k.heap(k.oak, plot.spot(-5.1, 4.6), (0.75, 0.60), 0.30, NEW * chips * 0.9, 11, 4, 0.2, 3)


def trunks(k, plot, r):
    """Oaks as they were felled, with their bark on, chocked with stones. One of them has been begun with the axe."""
    bark = vec(0.42, 0.36, 0.30)
    thick, y = 0.25, 0.22
    for row, count in enumerate((4, 3, 2)):
        for i in range(count):
            z = (i - (count - 1) / 2) * 2 * thick * 1.04
            a, b = -4.1 + r.uniform(-0.35, 0.35), 4.1 + r.uniform(-0.5, 0.4)
            big = thick * r.uniform(0.90, 1.0)
            if r.random() < 0.5:
                a, b = b, a
            p, q = plot.at(a, y, z), plot.at(b, y, z)
            begun = row == 2 and i == 0
            if begun:
                k.beam(p, q, 1.55 * big, 1.5 * big, NEW * 0.95, chip=0.05, cut=2.3)
                continue
            k.pole(p, q, big, bark, n=12, thin=0.80, ends=False, spread=0.10)
            axis = unit(q - p)
            x = unit(np.cross(axis, UP))
            for e, way, wide in ((p, -axis, big), (q, axis, big * 0.80)):
                # The sawn end, with the ring of bark about it.
                ring = [x * cos(t) + UP * sin(t) for t in np.linspace(0, 2 * pi, 13)[:-1]]
                k.tint(k.oak, bark * 0.7, 0.05)
                k.oak.face([e + o * wide for o in ring], way, [(o @ x * wide, o @ UP * wide) for o in ring])
                k.tint(k.oak, NEW * r.uniform(0.75, 1.0), 0.05)
                k.oak.face([e + way * 0.006 + o * wide * 0.88 for o in ring], way, [(o @ x * wide, o @ UP * wide) for o in ring])
        y += 2 * thick * 0.88
    for x in (-2.8, 2.6):
        for way in (-1, 1):
            g = plot.spot(x + r.uniform(-0.2, 0.2), way * 1.12, r.uniform(0, 60))
            k.block(g, (-0.16, 0.16), (-0.05, 0.17), (-0.12, 0.12), vec(0.50, 0.455, 0.395), 0.04, skip="d")
    k.solid(plot.spot(0, 0), (-4.4, 4.4), (-1.06, 1.06), (-0.3, 0.62))
    k.solid(plot.spot(0, 0), (-4.4, 4.4), (-0.75, 0.75), (0.62, 1.35))


def bench(k, plot, r):
    """Two horses with a beam that is being cut to shape, the tools on it, and the stool that Ansel Pell has rented. It is
    tied to a horse, for he has lost one before."""
    z = 2.95
    x0, x1 = 0.6, 3.2
    for x in (x0, x1):
        k.beam(plot.at(x, 0.64, z - 0.42), plot.at(x, 0.64, z + 0.42), 0.13, 0.13, AGED * 0.7, chip=0.01)
        for e in (-1, 1):
            for w in (-1, 1):
                k.beam(plot.at(x + w * 0.20, -0.03, z + e * 0.40), plot.at(x + w * 0.03, 0.62, z + e * 0.30), 0.065, 0.065, AGED * 0.72, up=plot.f.z, chip=0, ends=False)
        k.solid(plot.spot(x, z), (-0.22, 0.22), (-0.45, 0.45), (-0.3, 0.72))
    k.beam(plot.at(-0.3, 0.82, z), plot.at(4.1, 0.82, z), 0.22, 0.22, NEW, chip=0.016, cut=1.9)
    k.solid(plot.spot(1.9, z), (-2.2, 2.2), (-0.12, 0.12), (0.5, 0.95))
    # An adze and a chisel on it, and an axe in its end.
    top = 0.932
    k.pole(plot.at(0.9, top + 0.02, z - 0.05), plot.at(1.62, top + 0.02, z + 0.06), 0.017, OLD * 0.55, n=5)
    g = plot.spot(1.64, z + 0.06, -12)
    k.plain(k.iron, g, (-0.03, 0.03), (top - 0.005, top + 0.045), (-0.10, 0.10), (3.0, 2.8, 2.6), grain=0)
    k.pole(plot.at(2.35, top + 0.015, z + 0.02), plot.at(2.50, top + 0.015, z + 0.05), 0.016, OLD * 0.6, n=5)
    k.beam(plot.at(2.50, top + 0.012, z + 0.05), plot.at(2.72, top + 0.012, z + 0.09), 0.03, 0.008, (3.2, 3.0, 2.8), m=k.iron, chip=0)
    strokes(k, Side(plot.at(3.72, 0, z - 0.112), -plot.f.x, -plot.f.z), 0.0, 0.84, 4, r)
    # The shavings under it.
    k.leaf.shift = np.zeros(2)
    for _ in range(70):
        p = plot.spot(r.uniform(0.1, 3.8), z + r.normal(0, 0.38), r.uniform(0, 360))
        long, wide = r.uniform(0.04, 0.11), r.uniform(0.010, 0.022)
        k.leaf.brush = colour(vec(0.300, 0.225, 0.120) * r.uniform(0.75, 1.05))
        k.leaf.face([p.at(-long, 0.012, -wide), p.at(long, 0.012 + r.uniform(0, 0.02), -wide), p.at(long, 0.012 + r.uniform(0, 0.02), wide), p.at(-long, 0.012, wide)], UP, [(0, 0)] * 4)
    f = plot.spot(4.35, z + 0.75, 20)
    seat = OLD * 0.50
    k.lathe(k.oak, f, [(0.0, 0.40), (0.175, 0.40), (0.18, 0.44), (0.0, 0.445)], 12)
    k.tint(k.oak, seat, 0.03)
    k.lathe(k.oak, f, [(0.17, 0.405), (0.182, 0.42), (0.178, 0.45), (0.0, 0.452)], 12)
    for a in (0.3, 0.3 + 2 * pi / 3, 0.3 + 4 * pi / 3):
        k.pole(f.at(0.21 * cos(a), -0.02, 0.21 * sin(a)), f.at(0.10 * cos(a), 0.41, 0.10 * sin(a)), 0.019, seat * 0.9, n=5, thin=1.1)
    k.rope([f.at(-0.13, 0.30, -0.10), plot.at(x1 + 0.17, 0.12, z + 0.38)], 0.008, base=(0.62, 0.48, 0.32), n=3, slack=0.10, parts=5)
    k.solid(f, (-0.2, 0.2), (-0.2, 0.2), (-0.3, 0.46))
