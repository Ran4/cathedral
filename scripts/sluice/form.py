"""The Old Sluice: the eight-sided gatehouse that ends the Cut and what leans against it.

X = 0 is the middle of the Cut and Z = 0 the old building line at world Z -406, with the street
at positive Z. Y counts from the street before the gate. Below `HEAD_M` nothing may pass Z = 0
but slabs too thin to stop a foot: a node of the walking net lies 0.375 m before the wall. The
back stands on the floor of the house instead, for its door is there, and every loose thing on
the ground where it was set down.
"""
from contextlib import contextmanager
from math import cos, pi, sin

import numpy as np

from stone import UP, Batch, Carpenter, Mason, Wall, broken, chain, noise, unit, vec

HEAD_M = 2.5
# How far the masonry goes down. The street rises and falls along the house.
DEEP = -1.5
WIDE, LONG = 25.0, 42.0

# The gatehouse in plan: half its front, how far back the front lies, half its breadth.
FOOT, WAIST, HEAD = (5.30, 0.0, 10.40), (5.14, 0.17, 10.23), (4.52, 0.66, 9.74)
BACK = -21.0
# Its set-offs and its eaves.
STEP, LEDGE, EAVES = 4.8, 10.0, 15.2
RIDGE = 17.7
# The bay between the two lifting slots, and the slots: from, to, along the front.
BAY, SLOT = 2.85, (2.85, 3.75)
BAY_BACK = -0.50

# Either side of it: the wall with the low arch, and the two timber houses.
LEFT_Z, SHED_X, SHED_Z = -2.7, -15.5, -0.4
ARCH = dict(middle=-12.15, half=1.45, spring=1.5, rise=1.2)
LEFT_BACK, YARD_BACK, YARD_X = -5.6, -15.0, -21.0
RIGHT_Z, RIGHT_X, CORNER_Z = -2.6, 17.0, -0.8
REAR = -28.0

WARM, PALE, DARK = vec(1.0, 0.98, 0.95), vec(1.28, 1.25, 1.18), vec(0.62, 0.60, 0.58)
HOLE = vec(0.10, 0.095, 0.09)
OAK, GREY_OAK, TAR = vec(3.7, 4.1, 4.7), vec(7.0, 8.4, 10.4), vec(1.3, 1.35, 1.45)
RUST = vec(2.2, 1.35, 0.95)


def ring(plan):
    """The three street sides of the gatehouse and its flanks, from left to right."""
    half, back, side = plan
    leg = side - half
    points = [(-side, BACK), (-side, -back - leg), (-half, -back), (half, -back), (side, -back - leg), (side, BACK)]
    return [Wall.between(a, b) for a, b in zip(points, points[1:])]


class Works:
    def __init__(self):
        self.rough, self.cut = Batch(7.2), Batch(2.4)
        self.wood, self.plaster, self.tile, self.slate = (Batch(7.0) for _ in range(4))
        self.iron, self.cloth, self.soot, self.lime = Batch(1.0), Batch(2.0), Batch(1.0), Batch(3.0)
        self.mason = Mason(self.rough, self.cut, 1744)
        self.joiner = Carpenter(self.wood, 1745)
        self.smith = Carpenter(self.iron, 1746)
        self.solids = []
        self.glow, self.flakes = Batch(1.0), Batch(2.4)
        # Where each part takes its height: the street before the gate, the floor of the house,
        # and then the ground under every loose thing by itself.
        self.stands, self.on = [(0.0, 0.05), None], 0
        self.runs = []

    def batches(self):
        return {name: b for name, b in vars(self).items() if isinstance(b, Batch)}

    @contextmanager
    def stand(self, number):
        """All that is made within stands on this one."""
        before, counts = self.on, {name: len(b.p) for name, b in self.batches().items()}
        self.on = number
        yield
        self.on = before
        self.runs += [(name, counts[name], len(b.p), number) for name, b in self.batches().items() if len(b.p) > counts[name]]

    @contextmanager
    def thing(self, x, z, turn=0.0):
        """Something loose, made round X = Z = 0 and then set down here, turned to the left."""
        self.stands.append((float(x), float(z)))
        counts = {name: len(b.p) for name, b in self.batches().items()}
        solids = len(self.solids)
        with self.stand(len(self.stands) - 1):
            yield
        c, s = cos(turn), sin(turn)
        round_ = np.array([(c, 0, s), (0, 1, 0), (-s, 0, c)])
        for name, b in self.batches().items():
            for k in range(counts[name], len(b.p)):
                b.p[k], b.n[k] = round_ @ b.p[k] + vec(x, 0, z), round_ @ b.n[k]
        for k in range(solids, len(self.solids)):
            plan, low, high, on = self.solids[k]
            self.solids[k] = ([(c * a + s * b + x, -s * a + c * b + z) for a, b in plan], low, high, on)

    def solid(self, plan, y):
        """An upright prism that stops a body. The plan is convex."""
        self.solids.append(([tuple(map(float, p)) for p in plan], *map(float, y), self.on))

    def box(self, x, z, y):
        self.solid([(x[0], z[0]), (x[1], z[0]), (x[1], z[1]), (x[0], z[1])], y)

    def stain(self, wall, u, y, d):
        """What the rain has washed down from a ledge."""
        start = (u[0] * 0.37 + y[1] * 0.61) % 1.0
        m = self.soot
        m.brush = (1.0, 1.0, 1.0, 1.5)
        m.face([wall.at(a, b, d + 0.03) for a, b in ((u[0], y[0]), (u[1], y[0]), (u[1], y[1]), (u[0], y[1]))], wall.out,
               [(start + (a - u[0]) / 7.0, b) for a, b in ((u[0], 1), (u[1], 1), (u[1], 0), (u[0], 0))])


def gatehouse(w):
    """Three storeys of wall, each a little behind the one below."""
    s = w.mason
    foot, waist, head = ring(FOOT), ring(WAIST), ring(HEAD)
    for k, (low, mid, top) in enumerate(zip(foot, waist, head)):
        front = k == 2
        n = low.length
        if not front:
            seen = k in (1, 3)
            cell = 0.42 if seen else 1.4
            uneven = 0.02 if seen else 0.0
            s.panel(low, (0, n), (DEEP, STEP), 0, cell=cell, uneven=uneven, base=WARM)
            s.panel(mid, (0, mid.length), (STEP, LEDGE), 0, cell=cell, uneven=uneven, base=WARM)
            if seen:
                s.slope(low, (0, n), (STEP, STEP + 0.22), (-0.14, 0.0), WARM)
                s.slope(mid, (0, mid.length), (LEDGE, LEDGE + 0.50), (-0.80, 0.02), WARM)
                band(w, mid, (0, mid.length), LEDGE, 0.0)
            else:
                s.slope(mid, (0, mid.length), (LEDGE, LEDGE + 0.4), (-0.42, 0.02), WARM, long=(1.2, 1.8))
    upper(w, head)
    front_wall(w, foot[2], waist[2])
    for low, high, y, reach in ((foot, foot, (DEEP, STEP), (0.34, 0.60)), (waist, waist, (STEP + 0.1, LEDGE - 0.2), (0.30, 0.54)),
                                (head, head, (LEDGE + 0.3, EAVES - 0.12), (0.26, 0.48))):
        for k in range(4):
            here = low[k].moved(low[k].length)
            s.quoins(here, low[k + 1], y, base=WARM * 0.93, reach=reach)
    # The back above the yards.
    back = Wall.between((HEAD[2], BACK), (-HEAD[2], BACK))
    s.panel(back, (0, back.length), (4.0, EAVES), 0, cell=1.6, uneven=0, base=WARM)
    side = FOOT[2]
    # A dark core behind it all, so that no crack between two pieces shows the sky.
    s.rough.brush = HOLE * 0.5
    plan = ring((4.2, 1.5, 8.9))
    for wall in (*plan, Wall.between((8.9, BACK + 0.8), (-8.9, BACK + 0.8))):
        s.rough.flat(wall, [(0, DEEP), (wall.length, DEEP), (wall.length, EAVES), (0, EAVES)])
    half, leg = FOOT[0], FOOT[2] - FOOT[0]
    w.solid([(-half, 0), (half, 0), (side, -leg), (side, BACK), (-side, BACK), (-side, -leg)], (DEEP, EAVES))


def band(w, wall, u, y, d):
    """Rough stones along a ledge. In places they have come down, and no two lie quite level."""
    s, a = w.mason, u[0]
    while a < u[1] - 0.1:
        b = min(u[1], a + s.r.uniform(1.1, 2.6))
        if s.r.random() > 0.16:
            lift = s.r.uniform(-0.045, 0.035)
            s.row(wall, (a, b), (y - 0.21 + lift, y + 0.02 + lift), (d - 0.1, d + 0.09), long=(0.4, 1.0), base=WARM * 0.92, reach=0.04, chip=0.04)
        a = b + s.r.uniform(0.0, 0.12)


def slit(w, wall, u, y, d=0.0, wide=0.26, base=WARM, dressed=False):
    """A narrow light in the wall. Gives the hole to leave in the masonry."""
    s = w.mason
    a, b = u - wide / 2, u + wide / 2
    s.reveal(wall, (a, b), y, (d - 0.62, d), DARK, back=HOLE * 0.5)
    if not dressed:
        s.block(wall, (a - 0.20, b + 0.16), (y[1], y[1] + 0.17), (d - 0.12, d + 0.012), base * 0.93, spread=0.05)
        return (a, b, y[0], y[1])
    at = y[0]
    while at < y[1] - 0.05:
        to = min(y[1], at + s.r.uniform(0.24, 0.42))
        for side in (-1, 1):
            long = s.r.uniform(0.16, 0.36)
            e = a if side < 0 else b
            span = (e - long, e) if side < 0 else (e, e + long)
            s.block(wall, span, (at + 0.004, to - 0.004), (d - 0.12, d + s.r.uniform(0.012, 0.035)), base * 1.05)
        at = to
    s.block(wall, (a - 0.24, b + 0.22), (y[1], y[1] + 0.24), (d - 0.12, d + 0.045), base * 1.05)
    s.block(wall, (a - 0.16, b + 0.18), (y[0] - 0.17, y[0]), (d - 0.12, d + 0.06), base * 1.05)
    return (a, b, y[0], y[1])


def socket(w, wall, u, y, d, wide, base=WARM):
    """A square hole that once held a beam."""
    span = (u - wide / 2, u + wide / 2)
    w.mason.reveal(wall, span, (y, y + wide), (d - 0.35, d), DARK, back=HOLE * 0.6)
    return (*span, y, y + wide)


def upper(w, head):
    """The watch storey under the eaves: slits, beam holes, old plaster, black runs of rain."""
    s = w.mason
    foot = LEDGE
    for k, wall in enumerate(head):
        n = wall.length
        if k in (0, 4):
            s.panel(wall, (0, n), (4.0, EAVES), 0, cell=1.5, uneven=0, base=WARM)
            continue
        if k == 2:
            at = [(n / 2 + u, (11.9, 13.2)) for u in (-2.84, 0.0, 2.82)]
            holes = [socket(w, wall, n / 2 + u, y, 0, 0.17) for u, y in ((-2.35, 14.3), (1.55, 14.3), (-0.45, 14.42))]
        elif k == 1:
            at = [(n - 2.0, (11.8, 13.0)), (n - 5.2, (11.8, 12.9))]
            holes = [socket(w, wall, n - 3.5, 14.2, 0, 0.17)]
        else:
            at = [(1.35, (11.9, 13.2)), (4.0, (11.85, 13.1)), (6.4, (11.9, 13.1))]
            holes = [socket(w, wall, 2.7, 14.3, 0, 0.17)]
        holes += [slit(w, wall, u, y) for u, y in at]
        s.panel(wall, (0, n), (foot, EAVES), 0, holes=holes, base=WARM * (1.05 if k == 2 else 1.0))
        proud(w, wall, (0.6, n - 0.6), (foot + 0.6, EAVES - 0.5), 0, 0.3, holes)
        # Rain comes over the eaves in the same places every year.
        for u, long, wide in {
            1: ((1.2, 3.4, 0.7), (4.1, 2.6, 0.6), (6.2, 3.6, 0.7)),
            2: ((0.7, 2.4, 0.5), (1.75, 4.3, 0.6), (3.0, 3.0, 0.5), (3.75, 4.8, 0.62), (5.3, 3.6, 0.5), (6.15, 4.9, 0.7), (8.3, 3.2, 0.6)),
            3: ((0.9, 3.4, 0.6), (2.4, 4.4, 0.7), (5.1, 3.1, 0.7)),
        }[k]:
            w.stain(wall, (u - wide / 2, u + wide / 2), (EAVES - long, EAVES), 0)
    # Of the lime-wash there is most where the eaves shelter it.
    coat = lambda x, y, at, wide, high: max(0.0, 1.25 - ((x - at[0]) / wide) ** 2 - ((y - at[1]) / high) ** 2)
    n = head[2].length
    w.lime.brush = vec(0.95, 0.94, 0.92)
    s.lime(w.lime, head[2], (0.4, n - 0.1), (LEDGE + 0.8, EAVES - 0.3), 0.022,
           lambda u, y: 0.8 * coat(u, y, (6.6, 13.3), 2.6, 2.0) + 0.25 * coat(u, y, (2.6, 12.0), 2.6, 1.6))
    s.lime(w.lime, head[1], (1.0, head[1].length - 0.2), (LEDGE + 0.8, EAVES - 0.3), 0.022,
           lambda u, y: 0.55 * coat(u, y, (4.4, 13.7), 3.0, 1.5))
    s.lime(w.lime, head[3], (0.1, head[3].length - 0.1), (LEDGE + 0.6, EAVES - 0.2), 0.022,
           lambda u, y: 1.1 * coat(u, y, (4.0, 12.9), 4.4, 2.7))


def proud(w, wall, u, y, d, per_m2, holes=(), base=WARM):
    """Here and there a stone that stands out from the others."""
    s = w.mason
    taken = [(h[0] - 0.4, h[1] + 0.4, h[2] - 0.35, h[3] + 0.4) for h in holes]
    for _ in range(int((u[1] - u[0]) * (y[1] - y[0]) * per_m2)):
        long, high = s.r.uniform(0.26, 0.62), s.r.uniform(0.17, 0.30)
        a, lo = s.r.uniform(u[0], u[1] - long), s.r.uniform(y[0], y[1] - high)
        here = (a, a + long, lo, lo + high)
        if any(here[0] < t[1] and here[1] > t[0] and here[2] < t[3] and here[3] > t[2] for t in taken):
            continue
        taken.append(here)
        s.block(wall, here[:2], here[2:], (d - 0.05, d + s.r.uniform(0.008, 0.026)), base * 0.93, chip=0.025, spread=0.07)


def front_wall(w, foot, waist):
    """The lower front: two piers, two slots for a gate that is gone, and the arch walled up."""
    s = w.mason
    c = foot.length / 2
    wall = foot.moved(c)
    back = -WAIST[1]
    for side in (-1, 1):
        span = tuple(sorted((side * SLOT[1], side * FOOT[0])))
        low, high = [], []
        if side < 0:
            # The niche with what is left of a wheel, a small light and the socket of a chain.
            low += [slit(w, wall, -4.35, (3.3, 4.0), 0, 0.3, dressed=True), socket(w, wall, -4.25, 1.9, 0, 0.42)]
            niche = (-5.02, -4.22, 5.5, 8.2)
            high += [niche]
        else:
            low += [socket(w, wall, 4.35, 2.75, 0, 0.36)]
            high += [slit(w, wall, 4.7, (6.1, 7.7), back, 0.26)]
        s.panel(wall, span, (DEEP, STEP), 0, holes=low, base=WARM, cell=0.34)
        s.panel(wall, span, (STEP, LEDGE), back, holes=high, base=WARM, cell=0.34)
        proud(w, wall, (span[0] + 0.1, span[1] - 0.45), (0.3, STEP - 0.3), -0.028, 0.4, low)
        proud(w, wall, (span[0] + 0.1, span[1] - 0.45), (STEP + 0.4, LEDGE - 0.5), back, 0.4, high)
        s.slope(wall, span, (STEP, STEP + 0.20), (back, -0.05), WARM)
        s.slope(wall, (span[0] - 0.05, span[1] + 0.05), (LEDGE, LEDGE + 0.34), (-HEAD[1] - 0.02, back + 0.02), WARM, long=(0.3, 0.7))
        band(w, wall, span, LEDGE, back)
        # The side of the pier towards the slot.
        flank = side * SLOT[1]
        for (y0, y1), out in (((DEEP, STEP), 0.0), ((STEP, LEDGE), back)):
            s.rough.brush = DARK * 1.2
            rows = np.linspace(y0, y1, 9)
            for a, b in zip(rows, rows[1:]):
                s.rough.face([wall.at(flank, a, out - 1.1), wall.at(flank, a, out), wall.at(flank, b, out), wall.at(flank, b, out - 1.1)],
                             wall.along * -side, [(0, -a), (1.1, -a), (1.1, -b), (0, -b)])
        if side < 0:
            niche_wheel(w, wall, niche, back)
    bay(w, wall)
    slots(w, wall)


def niche_wheel(w, wall, hole, d):
    s = w.mason
    a, b, lo, hi = hole
    mid, half = (a + b) / 2, (b - a) / 2
    s.reveal(wall, (a, b), (lo, hi), (d - 0.55, d), DARK, back=HOLE * 1.6)
    curve = s.arch(wall, mid, half, hi - half, half * 0.98, 0.22, (d - 0.12, d + 0.008), 7, WARM * 0.93, uneven=0.006)
    s.spandrel(wall, curve, hi, d - 0.004, WARM)
    for e, way in ((a, -1), (b, 1)):
        s.cut.brush = WARM * 0.85
        rows = np.linspace(lo, hi - half, 5)
        for y0, y1 in zip(rows, rows[1:]):
            # The edge is bevelled all the way up.
            s.cut.face([wall.at(e, y0, d - 0.06), wall.at(e, y1, d - 0.06), wall.at(e + way * 0.06, y1, d + 0.004), wall.at(e + way * 0.06, y0, d + 0.004)],
                       wall.out - wall.along * way, [(0, -y0), (0, -y1), (0.08, -y1), (0.08, -y0)])
    s.block(wall, (a - 0.16, b + 0.14), (lo - 0.2, lo), (d - 0.3, d + 0.09), WARM * 0.95)
    hub = (mid, lo + 1.0)
    for k in range(14):
        t, u = 2 * pi * k / 14, 2 * pi * (k + 1) / 14
        w.smith.round(wall.at(hub[0] + 0.3 * cos(t), hub[1] + 0.3 * sin(t), d - 0.3), wall.at(hub[0] + 0.3 * cos(u), hub[1] + 0.3 * sin(u), d - 0.3),
                      0.035, n=5, base=RUST, ends=False)
    w.smith.round(wall.at(hub[0], hub[1] - 0.9, d - 0.33), wall.at(hub[0], hub[1] + 1.0, d - 0.33), 0.05, n=6, base=RUST * 0.8)


def bay(w, wall):
    """The water gate. Its arch was filled in when the river was led round the walls."""
    s = w.mason
    half, spring, rise = 2.14, 7.0, 0.43
    top = 8.20
    d = BAY_BACK
    s.panel(wall, (-BAY, BAY), (top, LEDGE), d, base=WARM * 1.02)
    for side in (-1, 1):
        span = tuple(sorted((side * half, side * BAY)))
        s.panel(wall, span, (DEEP, top), d, base=WARM)
        # Dressed jambs with the bolts of the old frame.
        y = DEEP
        while y < spring - 0.02:
            to = min(spring, y + s.r.uniform(0.34, 0.6))
            wide = s.r.choice([0.42, 0.55])
            a = side * half
            s.block(wall, tuple(sorted((a, a + side * wide))), (y + 0.005, to - 0.005), (d - 0.3, d + s.r.uniform(0.012, 0.03)), WARM * 1.0, spread=0.06)
            y = to
        for y in (1.5, 2.8, 4.1, 5.35, 6.4):
            at = wall.at(side * (half + 0.22), y, d + 0.05)
            w.smith.round(at, at + wall.out * 0.10, 0.085, 0.06, n=8, base=RUST * 0.7)
            w.smith.round(at + wall.out * 0.07, at + wall.out * 0.19, 0.03, n=6, base=RUST * 0.8)
        s.panel(wall, span, (top - 0.02, top), d, base=WARM)
    curve = s.arch(wall, 0, half, spring, rise, 0.36, (d - 0.3, d + 0.012), 15, WARM * 0.95, uneven=0.01)
    s.spandrel(wall, [(max(-half, min(half, a)), b) for a, b in curve], top, d - 0.004, WARM)
    # The filling: smaller stone, lime-washed once, and set back a hand's breadth.
    fill = d - 0.16
    s.rough.shift = vec(0.31, 0.47)
    s.panel(wall, (-half, half), (DEEP, spring + rise), fill, base=PALE * 0.86, cell=0.3, uneven=0.025)
    s.rough.shift = np.zeros(2)
    proud(w, wall, (-half + 0.1, half - 0.1), (0.4, 6.4), fill, 0.25, base=PALE * 0.8)
    w.lime.brush = vec(1.0, 0.985, 0.95)
    s.lime(w.lime, wall, (-half + 0.02, half - 0.02), (0.9, spring + rise), fill + 0.032,
           lambda u, y: 0.62 * max(0.0, min(1.0, 1.5 - (u / 2.6) ** 2 - ((y - 5.0) / 3.1) ** 2)))
    # A sill of long worn stones where the water ran over.
    s.row(wall, (-half - 0.1, half + 0.1), (-0.4, 0.17), (fill - 0.1, d + 0.24), long=(0.8, 1.5), base=WARM * 0.85, reach=0.03, chip=0.05)
    for u, long in ((-1.5, 2.2), (0.5, 1.7), (1.4, 2.6)):
        w.stain(wall, (u - 0.2, u + 0.2), (spring + 0.4 - long, spring + 0.4), fill + 0.03)
    # Broken bearers of the lifting floor, and the flat stones that kept the rain off it.
    s.row(wall, (-2.6, -0.35), (LEDGE - 0.17, LEDGE + 0.03), (d - 0.1, -0.10), long=(0.7, 1.4), base=WARM * 0.92, reach=0.06, chip=0.05)
    s.row(wall, (0.75, 2.7), (LEDGE - 0.21, LEDGE - 0.01), (d - 0.1, -0.12), long=(0.6, 1.3), base=WARM * 0.92, reach=0.06, chip=0.05)
    for a, b, y in ((-4.0, -2.55, LEDGE - 0.12), (2.5, 4.05, LEDGE - 0.15)):
        w.joiner.beam(wall.at(a, y, -0.12), wall.at(b, y + 0.03, -0.10), 0.36, 0.24, GREY_OAK * 0.8, chip=0.05)
    s.slope(wall, (-BAY, BAY), (LEDGE + 0.02, LEDGE + 0.2), (-HEAD[1] - 0.02, d + 0.05), WARM)
    j = w.joiner
    for u, y, lean in ((-1.95, 8.95, -0.45), (-1.45, 9.15, -0.40), (0.1, 8.85, 0.0), (2.0, 8.75, 0.5)):
        a = wall.at(u, y, d - 0.2)
        j.beam(a, a + wall.out * 0.62 + wall.along * lean * 0.9 + UP * (-0.42 if lean else -0.05), 0.15, 0.17, GREY_OAK * 0.55, chip=0.02)


def slots(w, wall):
    """Two upright slots, lined with oak and hung with chain. The left one ends on a shelf."""
    s, j = w.mason, w.joiner
    a, b = SLOT
    front, deep = -0.10, -1.0
    for side, foot in ((-1, 3.95), (1, 0.3)):
        mid = side * (a + b) / 2
        low, high = mid - 0.17, mid + 0.17
        top = LEDGE - 0.24
        # The end of the wall of the gate, up to the front below the slot and behind its post.
        for y0, y1, out, tone in ((DEEP, foot, -0.03, WARM * 0.8), (foot, LEDGE, front - 0.18, DARK * 0.6)):
            rows = np.linspace(y0, y1, max(1, round((y1 - y0) / 0.6)) + 1)
            for a0, a1 in zip(rows, rows[1:]):
                s.rough.brush = tone
                s.rough.face([wall.at(side * a, a0, BAY_BACK - 0.1), wall.at(side * a, a0, out), wall.at(side * a, a1, out), wall.at(side * a, a1, BAY_BACK - 0.1)],
                             wall.along * -side, [(0, -a0), (0.5, -a0), (0.5, -a1), (0, -a1)])
        for x in (low - 0.14, high + 0.14):
            j.beam(wall.at(x, foot, front - 0.13), wall.at(x + s.r.uniform(-0.02, 0.02), top + 0.1, front - 0.13), 0.27, 0.27, GREY_OAK * 0.75, up=wall.out, chip=0.03)
        # Within it is as good as black.
        rows = np.linspace(foot, top, 10)
        for y0, y1 in zip(rows, rows[1:]):
            for x, way in ((low, 1), (high, -1)):
                s.rough.brush = HOLE * 2.2
                s.rough.face([wall.at(x, y0, deep), wall.at(x, y0, front - 0.2), wall.at(x, y1, front - 0.2), wall.at(x, y1, deep)],
                             wall.along * way, [(0, -y0), (0.8, -y0), (0.8, -y1), (0, -y1)])
            s.rough.brush = HOLE * 0.8
            s.rough.flat(wall, [(low - 0.3, y0), (high + 0.3, y0), (high + 0.3, y1), (low - 0.3, y1)], deep)
        s.rough.brush = HOLE
        s.rough.face([wall.at(x, top + 0.05, d) for x, d in ((low, deep), (high, deep), (high, front), (low, front))], -UP, [(0, 0)] * 4)
        chain(w.smith, w.iron, wall.at(mid + 0.02, top, -0.42), wall.at(mid - 0.02, foot + 0.25, -0.38), link=0.19, bar=0.021, base=RUST * 0.75)
        # A block of oak with an iron shoe where the gate came to rest.
        j.beam(wall.at(mid - 0.42, foot + 0.05, front - 0.05), wall.at(mid + 0.42, foot + 0.05, front - 0.05), 0.34, 0.24, OAK * 0.8, chip=0.03)
        if side > 0:
            y = 3.95
            j.beam(wall.at(mid - 0.4, y, -0.16), wall.at(mid + 0.46, y, -0.16), 0.30, 0.17, OAK * 0.8, chip=0.03)
            j.beam(wall.at(mid - 0.38, 1.75, -0.2), wall.at(mid + 0.42, 1.75, -0.2), 0.3, 0.13, OAK * 0.8, chip=0.03)
        else:
            span = tuple(sorted((-a, -b)))
            hole = (mid - 0.25, mid + 0.25, 2.7, 3.45)
            s.reveal(wall, hole[:2], hole[2:], (-0.8, -0.03), DARK * 0.7, back=HOLE * 0.5)
            s.panel(wall, span, (DEEP, foot), -0.03, holes=[hole], base=WARM, cell=0.34)
        u, y, high = (4.35, 2.95, STEP) if side > 0 else (-4.25, 2.1, 3.25)
        chain(w.smith, w.iron, wall.at(u, high, 0.0), wall.at(u, y, -0.03), link=0.15, bar=0.016, base=RUST * 0.75)
        if side > 0:
            s.panel(wall, (a, b), (DEEP, foot), -0.03, base=WARM, cell=0.4)


def roof_of_slate(w):
    """A low roof with a sagging edge over the eight sides."""
    s, j = w.slate, w.joiner
    half, back, side = HEAD
    out = 0.42
    grow = out * 0.414
    pts = [(-side - out, BACK - 0.3), (-side - out, -back - (side - half) + grow), (-half - grow, -back + out),
           (half + grow, -back + out), (side + out, -back - (side - half) + grow), (side + out, BACK - 0.3)]
    eave = [vec(x, EAVES + 0.13, z) for x, z in pts]
    a, b = vec(0, RIDGE, -9.6), vec(0, RIDGE, BACK + 7)
    s.brush = vec(1.0, 0.97, 0.92)
    for p, q, tops in ((eave[0], eave[1], (a, b)), (eave[1], eave[2], (a,)), (eave[2], eave[3], (a,)),
                       (eave[3], eave[4], (a,)), (eave[4], eave[5], (b, a)), (eave[5], eave[0], (b,))):
        x = unit(q - p)
        corners = [p, q, *tops]
        up = unit(np.cross(np.cross(x, UP), x) * 0 + UP)
        normal = np.cross(q - p, tops[0] - p)
        normal = normal if normal[1] > 0 else -normal
        slope = unit(np.cross(normal, x))
        slope = slope if slope[1] > 0 else -slope
        s.face(corners, normal, [((k - p) @ x, -((k - p) @ slope)) for k in corners])
        del up
    # What is seen from the street is the edge: loose slates, rafters and the plate below.
    for k in range(1, 4):
        p, q = eave[k], eave[k + 1]
        x, n = unit(q - p), float(np.linalg.norm(q - p))
        inward = unit(a * vec(1, 0, 1) - (p + q) / 2 * vec(1, 0, 1))
        # The edge sags a little between the corners and has a thickness of a few slates.
        dip = lambda t: -0.05 * sin(pi * t / n) + 0.012 * sin(5.1 * t + k)
        cuts = np.linspace(0, n, max(3, round(n / 0.32)) + 1)
        s.brush = vec(1.15, 1.12, 1.08)
        for t0, t1 in zip(cuts, cuts[1:]):
            c0, c1 = (p + x * t + UP * dip(t) - inward * w.mason.r.uniform(0.02, 0.045) for t in (t0, t1))
            rise = UP * 0.14 + inward * 0.6
            s.face([c0 + UP * 0.04, c1 + UP * 0.04, c1 + rise + UP * 0.02, c0 + rise + UP * 0.02], UP - inward * 0.2, [(t0, 0), (t1, 0), (t1, -0.6), (t0, -0.6)])
            s.face([c0 - UP * 0.035, c1 - UP * 0.035, c1 + UP * 0.04, c0 + UP * 0.04], -inward, [(t0, 0), (t1, 0), (t1, -0.07), (t0, -0.07)])
            s.face([c0 - UP * 0.035, c1 - UP * 0.035, c1 + rise - UP * 0.05, c0 + rise - UP * 0.05], -UP, [(t0, 0), (t1, 0), (t1, -0.6), (t0, -0.6)])
        # The two edges part at a corner, by as much as they turn.
        if k > 1:
            old = unit(a * vec(1, 0, 1) - (eave[k - 1] + p) / 2 * vec(1, 0, 1))
            for up, way in ((0.03, UP), (-0.04, -UP)):
                s.face([p + UP * up, p + old * 0.6 + UP * (up + 0.13), p + inward * 0.6 + UP * (up + 0.13)], way, [(0, 0), (0, -0.6), (0.4, -0.6)])
            ends = [p - old * 0.045, p - inward * 0.045]
            s.face([ends[0] - UP * 0.05, ends[1] - UP * 0.05, ends[1] + UP * 0.05, ends[0] + UP * 0.05], -old - inward, [(0, 0), (0.05, 0), (0.05, -0.1), (0, -0.1)])
        # Boards close the eaves from below.
        w.wood.brush = TAR * 0.8
        w.wood.face([p - UP * 0.08, q - UP * 0.08, q + inward * 0.7 - UP * 0.02, p + inward * 0.7 - UP * 0.02], -UP, [(0, 0), (0, -n), (0.7, -n), (0.7, 0)])
        for t in np.arange(0.35, n, 0.95):
            t += w.mason.r.uniform(-0.12, 0.12)
            foot = p + x * t - UP * 0.17
            j.beam(foot + inward * 0.75 + UP * 0.03, foot + inward * 0.10 - UP * 0.03, 0.14, 0.17, GREY_OAK * 0.55, chip=0.02)
        lay = lambda t, y, d: p + x * t + inward * (out - d) + UP * (y - p[1])
        ends = np.linspace(-0.2, n + 0.15, 4 if n > 8.5 else 3)
        for t0, t1 in zip(ends, ends[1:]):
            y0, y1 = (EAVES - 0.20 + 0.9 * dip(max(0, min(n, t))) + w.mason.r.uniform(-0.02, 0.02) for t in (t0, t1))
            j.beam(lay(t0, y0, 0.09), lay(t1 - 0.02, y1, 0.09), 0.34, 0.30, GREY_OAK * w.mason.r.uniform(0.85, 1.1), chip=0.045)

def wheel(w):
    """The lifting wheel on its beam, out over the corner. Nobody has turned it for seventy years."""
    j, i = w.joiner, w.smith
    root, tip = vec(-3.4, 14.45, -1.35), vec(-7.75, 14.80, 0.32)
    way = unit(tip - root)
    j.beam(root, tip, 0.46, 0.50, GREY_OAK * 0.75, chip=0.06)
    j.beam(tip, tip + way * 0.02, 0.44, 0.48, GREY_OAK * 1.5, chip=0.06)
    j.beam(vec(-5.15, 12.5, -0.75), root + way * 2.9 - UP * 0.2, 0.24, 0.28, GREY_OAK * 0.65, chip=0.04)
    for t in (2.2, 4.55):
        at = root + way * t
        for y in (-0.25, 0.25):
            i.beam(at + UP * y - np.cross(way, UP) * 0.24, at + UP * y + np.cross(way, UP) * 0.24, 0.10, 0.03, RUST * 0.8)
    hub = vec(-7.35, 13.12, -0.10)
    # Seen from the street it hangs a little askew.
    face = unit(vec(0.22, 0.05, 1.0))
    x = unit(np.cross(UP, face))
    y = np.cross(face, x)
    on = lambda r, t, d=0.0: hub + (x * cos(t) + y * sin(t)) * r + face * d
    for d in (-0.17, 0.17):
        n = 20
        for k in range(n):
            j.beam(on(1.14, 2 * pi * k / n, d), on(1.14, 2 * pi * (k + 1.04) / n, d), 0.13, 0.26, TAR * 1.7, up=face * 0 + unit(on(1, 2 * pi * (k + 0.5) / n) - hub), chip=0.01)
        for k in range(4):
            t = pi * k / 4 + 0.2
            j.beam(on(-1.08, t, d), on(1.08, t, d), 0.10, 0.16, TAR * 1.7, up=face, chip=0.01)
    for k in range(16):
        t = 2 * pi * k / 16
        j.beam(on(1.14, t, -0.17), on(1.14, t, 0.17), 0.10, 0.10, TAR * 1.4)
    for k, t in enumerate((0.5, 2.05, 3.65, 5.2)):
        j.beam(on(1.0, t), on(1.78, t), 0.16, 0.16, OAK * 0.75, up=face, chip=0.03)
        j.beam(on(1.54, t), on(1.80, t), 0.24, 0.24, GREY_OAK * 0.45 if k == 1 else OAK * 0.7, up=face, chip=0.04)
    i.round(on(0, 0, -0.36), on(0, 0, 0.36), 0.13, n=10, base=RUST * 0.7)
    i.round(on(0, 0, -0.42), on(0, 0, 0.42), 0.055, n=8, base=RUST)
    for d in (-0.33, 0.33):
        i.beam(on(0, 0, d), vec(hub[0], 14.7, hub[2]) + face * d, 0.09, 0.03, RUST * 0.8, up=x)
    # The chain goes over the drum, and both its ends are made fast to the ring that the boat hangs from.
    for dx in (-0.28, 0.26):
        for d in (-0.09, 0.10):
            top = hub + x * dx + face * d
            chain(i, w.iron, top, vec(-7.33 + dx * 0.20, WATER + 2.43, -0.14 + d * 0.4), link=0.16, bar=0.018, base=RUST * 0.8)


def boards(w, wall, u, y, d, base, wide=(0.17, 0.30), top=None):
    """Upright planks, none quite like the next. `top` says how high they go at a point."""
    r, a = w.mason.r, u[0]
    while a < u[1] - 1e-3:
        b = min(u[1], a + r.uniform(*wide))
        if u[1] - b < 0.08:
            b = u[1]
        lo, out = y[0] - r.uniform(0, 0.07), d + r.uniform(0, 0.03)
        w.wood.brush = np.asarray(base) * r.uniform(0.7, 1.25)
        w.wood.shift = r.uniform(0, 1, 2)
        ha, hb = (top(a), top(b)) if top else (y[1], y[1])
        w.wood.flat(wall, [(a + 0.004, lo), (b - 0.004, lo), (b - 0.004, hb), (a + 0.004, ha)], out)
        w.wood.face([wall.at(a, lo, d - 0.03), wall.at(b, lo, d - 0.03), wall.at(b, lo, out), wall.at(a, lo, out)], -UP, [(0, 0), (0, a - b), (0.05, a - b), (0.05, 0)])
        # It is dark between two of them, for nobody looks through the house.
        tone, w.wood.brush = w.wood.brush, TAR * 0.3
        w.wood.flat(wall, [(a, lo), (b, lo), (b, hb), (a, ha)], d - 0.028)
        w.wood.brush = tone
        for x, way in ((a + 0.004, -1), (b - 0.004, 1)):
            high = ha if way < 0 else hb
            w.wood.face([wall.at(x, lo, d - 0.03), wall.at(x, lo, out), wall.at(x, high, out), wall.at(x, high, d - 0.03)], wall.along * way,
                        [(0, 0), (0.05, 0), (0.05, lo - high), (0, lo - high)])
        a = b
    w.wood.shift = np.zeros(2)


def window(w, wall, u, y, d, shutter=None, bars=False):
    """A small casement in a timber wall, dark behind its bars."""
    (a, b), (lo, hi) = u, y
    j = w.joiner
    m = w.iron
    m.brush = vec(0.35, 0.42, 0.5)
    m.flat(wall, [(a, lo), (b, lo), (b, hi), (a, hi)], d + 0.012)
    for x in (a, b):
        j.beam(wall.at(x, lo - 0.05, d + 0.03), wall.at(x, hi + 0.05, d + 0.03), 0.09, 0.12, OAK * 0.8, up=wall.out)
    for v, more in ((lo, 0.12), (hi, 0.07)):
        j.beam(wall.at(a - more, v, d + 0.05), wall.at(b + more, v, d + 0.05), 0.16 if v == lo else 0.12, 0.09, OAK * 0.8)
    n = max(1, round((b - a) / 0.32))
    for k in range(1, n):
        x = a + (b - a) * k / n
        j.beam(wall.at(x, lo, d + 0.035), wall.at(x, hi, d + 0.035), 0.035, 0.04, OAK * 0.6, up=wall.out)
    j.beam(wall.at(a, (lo + hi) / 2 + 0.08, d + 0.035), wall.at(b, (lo + hi) / 2 + 0.08, d + 0.035), 0.04, 0.035, OAK * 0.6)
    if bars:
        for x in np.arange(a + 0.1, b, 0.13):
            w.smith.round(wall.at(x, lo, d + 0.09), wall.at(x, hi, d + 0.09), 0.012, n=5, base=RUST)
    for side in shutter or ():
        x = a - 0.05 if side < 0 else b + 0.05
        span = (x - (b - a) * 0.52, x) if side < 0 else (x, x + (b - a) * 0.52)
        boards(w, wall, span, (lo, hi), d + 0.05, OAK * 0.65, (0.12, 0.18))
        for v in (lo + 0.15, hi - 0.15):
            j.beam(wall.at(span[0], v, d + 0.095), wall.at(span[1], v, d + 0.095), 0.03, 0.09, OAK * 0.6)


def framed(w, wall, u, y, d, posts, base, windows=(), braces=(), rails=(), wood=OAK * 0.62, top=True):
    """Plaster between oak. `posts` and `rails` count from the corner of the wall."""
    m, j = w.plaster, w.joiner
    (a, b), (lo, hi) = u, y
    m.brush = np.asarray(base, float)
    xs, ys = np.linspace(a, b, max(2, round((b - a) / 0.9)) + 1), np.linspace(lo, hi, max(1, round((hi - lo) / 0.9)) + 1)
    for p, q in zip(xs, xs[1:]):
        for e, f in zip(ys, ys[1:]):
            m.flat(wall, [(p, e), (q, e), (q, f), (p, f)], d)
    face = d + 0.035
    for x in posts:
        j.beam(wall.at(x, lo, face), wall.at(x + j.r.uniform(-0.02, 0.02), hi, face), 0.20, 0.13, wood, up=wall.out, chip=0.015)
    for v in (lo + 0.09, *rails, *([hi - 0.10] if top else [])):
        j.beam(wall.at(a, v, face + 0.01), wall.at(b, v + j.r.uniform(-0.02, 0.02), face + 0.01), 0.14, 0.19, wood, chip=0.015)
    for p, q in braces:
        j.beam(wall.at(*p, face - 0.006), wall.at(*q, face - 0.006), 0.17, 0.12, wood, up=wall.out, chip=0.015)
    for spot in windows:
        window(w, wall, *spot[:2], d, *spot[2:])


def jetty(w, wall, u, y, d, step, wood=OAK * 0.6):
    """The ends of the floor beams under a storey that stands out by `step`, and the beam they carry."""
    j = w.joiner
    n = max(2, round((u[1] - u[0]) / 0.95))
    for k in range(n + 1):
        x = u[0] + 0.14 + (u[1] - u[0] - 0.28) * k / n + (j.r.uniform(-0.13, 0.13) if 0 < k < n else 0)
        j.beam(wall.at(x, y - 0.13, d - 0.5), wall.at(x + j.r.uniform(-0.02, 0.02), y - 0.14, d + step - j.r.uniform(0.0, 0.10)), 0.21, 0.23, wood * 0.8, chip=0.03)
    j.beam(wall.at(u[0] - 0.04, y + 0.08, d + step - 0.02), wall.at(u[1] + 0.04, y + 0.08, d + step - 0.02), 0.24, 0.24, wood, chip=0.025)
    w.wood.brush = TAR * 0.6
    w.wood.face([wall.at(u[0], y, d - 0.1), wall.at(u[1], y, d - 0.1), wall.at(u[1], y, d + step), wall.at(u[0], y, d + step)], -UP,
                [(0, 0), (0, -(u[1] - u[0])), (step, -(u[1] - u[0])), (step, 0)])
    for x in (u[0] + 0.15, (u[0] + u[1]) / 2, u[1] - 0.15):
        j.beam(wall.at(x, y - 0.85, d + 0.02), wall.at(x, y - 0.16, d + step - 0.05), 0.13, 0.15, wood * 0.9, up=wall.along, chip=0.02)


def saddle(batch, x, z, eave, ridge, along, over=0.35, ends=0.25, wood=None, joiner=None, base=(1, 1, 1), sag=0.10):
    """A roof of two slopes over a plan, its ridge along x or z. The ridge sags."""
    (x0, x1), (z0, z1) = x, z
    run, across = ((x0 - ends, x1 + ends), (z0, z1)) if along == "x" else ((z0 - ends, z1 + ends), (x0, x1))
    mid = (across[0] + across[1]) / 2
    half = (across[1] - across[0]) / 2
    drop = (ridge - eave) * over / half
    at = lambda r, c, y: vec(r, y, c) if along == "x" else vec(c, y, r)
    n = max(2, round((run[1] - run[0]) / 1.6))
    batch.brush = np.asarray(base, float)
    slope = float(np.hypot(half + over, ridge - eave + drop))
    for side in (-1, 1):
        edge = mid + side * (half + over)
        for k in range(n):
            r0, r1 = (run[0] + (run[1] - run[0]) * t / n for t in (k, k + 1))
            dip = lambda r: sag * sin(pi * (r - run[0]) / (run[1] - run[0]))
            quad = [at(r0, edge, eave - drop), at(r1, edge, eave - drop), at(r1, mid, ridge - dip(r1)), at(r0, mid, ridge - dip(r0))]
            normal = np.cross(quad[1] - quad[0], quad[3] - quad[0])
            normal = normal if normal[1] > 0 else -normal
            batch.face(quad, normal, [(r0, 0), (r1, 0), (r1, -slope), (r0, -slope)])
            thick = UP * 0.07
            out = at(0, side, 0) - at(0, 0, 0)
            batch.face([quad[0] - thick, quad[1] - thick, quad[1], quad[0]], out, [(r0, 0.07), (r1, 0.07), (r1, 0), (r0, 0)])
            if joiner:
                wood.brush = TAR * 0.6
                wood.face([quad[0] - thick, quad[1] - thick, quad[2] - thick, quad[3] - thick], -normal, [(0, 0), (0, r0 - r1), (slope, r0 - r1), (slope, 0)])
        if joiner:
            for r, way in ((run[0], -1), (run[1], 1)):
                joiner.beam(at(r, edge, eave - drop - 0.09), at(r, mid, ridge - 0.09), 0.07, 0.22, OAK * 0.6)
    for k in range(n * 3):
        r0, r1 = (run[0] + (run[1] - run[0]) * t / (n * 3) for t in (k, k + 1))
        y = ridge - sag * sin(pi * (r0 - run[0]) / (run[1] - run[0]))
        low = y - 0.17 * (ridge - eave) / half - 0.01
        for side in (-1, 1):
            quad = [at(r0, mid, y + 0.10), at(r1, mid, y + 0.10), at(r1, mid + side * 0.17, low), at(r0, mid + side * 0.17, low)]
            batch.face(quad, UP + (at(0, side, 0) - at(0, 0, 0)), [(r0, 0), (r1, 0), (r1, 0.2), (r0, 0.2)])
        for r, way in ((r0, -1), (r1, 1)):
            if r in run:
                batch.face([at(r, mid, y + 0.10), at(r, mid - 0.17, low), at(r, mid + 0.17, low)], at(way, 0, 0), [(0, 0), (0.2, 0.2), (0, 0.2)])


def gable(batch, wall, u, eave, ridge, d, base):
    batch.brush = np.asarray(base, float)
    mid = (u[0] + u[1]) / 2
    batch.flat(wall, [(u[0], eave), (u[1], eave), (mid, ridge)], d)


def left(w):
    """The wall with the low arch, the plank loft over it, the shed beside it and the yard behind."""
    s, j = w.mason, w.joiner
    end = -FOOT[0] - (-LEFT_Z)
    front = Wall.between((SHED_X, LEFT_Z), (end, LEFT_Z))
    n = front.length
    x = lambda v: v - SHED_X
    top, loft, upper_top = 3.75, 6.5, 10.6
    mid, half, spring, rise = ARCH["middle"], ARCH["half"], ARCH["spring"], ARCH["rise"]
    crown = spring + rise
    hole = (x(mid - half), x(mid + half), DEEP, crown)
    s.panel(front, (0, n), (DEEP, top), 0, holes=[hole], base=DARK * 1.35, cell=0.4)
    curve = s.arch(front, x(mid), half, spring, rise, 0.42, (-0.5, 0.05), 13, WARM * 0.92)
    s.spandrel(front, curve, crown, 0, DARK * 1.35)
    for e, way in ((x(mid - half), -1), (x(mid + half), 1)):
        y = DEEP
        while y < spring - 0.02:
            to = min(spring, y + s.r.uniform(0.3, 0.5))
            long = s.r.uniform(0.3, 0.55)
            s.block(front, tuple(sorted((e, e + way * long))), (y + 0.004, to - 0.004), (-0.5, s.r.uniform(0.03, 0.06)), WARM * 0.9)
            y = to
    proud(w, front, (0.1, n - 0.2), (0.4, top - 0.4), 0, 0.6, [(hole[0] - 0.4, hole[1] + 0.4, DEEP, crown + 0.4)], DARK * 1.4)
    # The passage: walls and a barrel vault, dark but for what falls in from the yard.
    deep = LEFT_BACK - LEFT_Z
    cuts = np.linspace(-0.3, deep, 5)
    for d0, d1 in zip(cuts, cuts[1:]):
        k = 0.55 + 0.6 * abs((d0 + d1) / 2 / deep - 0.5)
        for e, way in ((hole[0], 1), (hole[1], -1)):
            s.rough.brush = DARK * k
            for y0, y1 in ((DEEP, 0.4), (0.4, spring)):
                s.rough.face([front.at(e, y0, d1), front.at(e, y0, d0), front.at(e, y1, d0), front.at(e, y1, d1)], front.along * way,
                             [(d1, -y0), (d0, -y0), (d0, -y1), (d1, -y1)])
        for (a, y0), (b, y1) in zip(curve, curve[1:]):
            s.rough.brush = DARK * k * 0.9
            mean = front.at(x(mid), spring, 0) - front.at((a + b) / 2, (y0 + y1) / 2, 0)
            s.rough.face([front.at(a, y0, d0), front.at(b, y1, d0), front.at(b, y1, d1), front.at(a, y0, d1)], mean, [(a, d0), (b, d0), (b, d1), (a, d1)])
    # A grate of iron, dry and worn, with the stubs of a few candles at its foot.
    at = -0.28
    for u in np.arange(hole[0] + 0.12, hole[1], 0.17):
        high = spring + rise * max(0.0, 1 - ((u - x(mid)) / half) ** 2) ** 0.5 - 0.03
        w.smith.round(front.at(u, -0.2, at), front.at(u, high, at), 0.019, n=6, base=RUST * 0.8)
    for y in (0.35, 1.2, 2.0):
        w.smith.beam(front.at(hole[0], y, at + 0.02), front.at(hole[1], y, at + 0.02), 0.02, 0.065, RUST * 0.8)
    m = w.plaster
    for u, tall in ((0.45, 0.07), (0.62, 0.04), (0.71, 0.10), (1.25, 0.05), (1.42, 0.03), (2.2, 0.08), (2.31, 0.05)):
        spot = front.at(hole[0] + u, 0.02, at + 0.13 + 0.05 * sin(9 * u))
        w.joiner.round(spot, spot + UP * tall, 0.021, 0.019, n=7, base=vec(1.25, 1.18, 0.95), batch=m)
    # Over the arch a loft of planks, then a band of masonry with one little window.
    jetty(w, front, (0, n + 1.2), top, 0, 0.36)
    loft_wall = front.moved(d=0.36)
    boards(w, loft_wall, (0, n + 1.2), (top + 0.1, loft), 0, GREY_OAK * 0.6)
    for u in (0.1, 2.3, 4.6, n + 1.0):
        j.beam(loft_wall.at(u, top + 0.1, 0.06), loft_wall.at(u, loft, 0.06), 0.2, 0.16, OAK * 0.55, up=front.out)
    for v in (top + 1.0, loft - 0.12):
        j.beam(loft_wall.at(0, v, 0.07), loft_wall.at(n + 1.2, v, 0.07), 0.14, 0.17, OAK * 0.55)
    for u in (0.25, 2.45):
        span = (u, u + 1.95)
        boards(w, loft_wall, span, (top + 1.15, loft - 0.3), 0.07, OAK * 0.5, (0.2, 0.3))
        for v in (top + 1.4, loft - 0.55):
            j.beam(loft_wall.at(span[0] + 0.05, v, 0.13), loft_wall.at(span[1] - 0.05, v, 0.13), 0.03, 0.11, OAK * 0.5)
    # The window sits where it is seen from far down the Cut.
    pane = (3.3, 4.2, 7.75, 9.3)
    s.panel(front, (0, n + 1.2), (loft, upper_top), 0.2, holes=[pane], base=WARM * 0.86)
    s.reveal(front, pane[:2], pane[2:], (-0.35, 0.2), DARK, back=HOLE)
    bow = s.arch(front, (pane[0] + pane[1]) / 2, 0.45, pane[3] - 0.45, 0.445, 0.24, (0.0, 0.215), 7, WARM * 0.95, uneven=0.008)
    s.spandrel(front, bow, pane[3], 0.196, WARM * 0.86)
    s.block(front, (pane[0] - 0.15, pane[1] + 0.15), (pane[2] - 0.18, pane[2]), (0.0, 0.29), WARM * 0.95)
    j.beam(front.at((pane[0] + pane[1]) / 2, pane[2], 0.0), front.at((pane[0] + pane[1]) / 2, pane[3], 0.0), 0.07, 0.07, OAK * 0.7, up=front.out)
    j.beam(front.at(pane[0], 8.55, 0.0), front.at(pane[1], 8.55, 0.0), 0.07, 0.07, OAK * 0.7)
    w.lime.brush = vec(0.98, 0.965, 0.93)
    s.lime(w.lime, front, (0.1, n + 1.1), (loft + 0.15, upper_top - 0.1), 0.222,
           lambda u, y: 0.0 if pane[0] - 0.35 < u < pane[1] + 0.35 and pane[2] - 0.25 < y < pane[3] + 0.3 else 1.25 - abs(y - 9.2) / 3.2)
    for u, long in ((1.1, 2.6), (2.5, 1.9), (5.3, 3.0), (6.5, 2.2)):
        w.stain(front, (u - 0.3, u + 0.3), (upper_top - long, upper_top), 0.2)
    j.beam(front.at(-0.1, loft + 0.02, 0.34), front.at(n + 1.2, loft + 0.02, 0.34), 0.3, 0.22, OAK * 0.6)
    s.row(front, (0, n + 1.2), (upper_top - 0.05, upper_top + 0.16), (-0.1, 0.33), base=WARM * 0.8)
    inner = Wall.between((end, LEFT_BACK), (SHED_X, LEFT_BACK))
    s.panel(inner, (0, inner.length), (crown, upper_top), 0, cell=1.2, uneven=0, base=WARM * 0.85)
    for a, b in ((0, end - mid - half), (end - mid + half, inner.length)):
        s.panel(inner, (a, b), (DEEP, crown), 0, cell=1.2, uneven=0, base=WARM * 0.85)
    # Its west end stands clear of the shed.
    gap = Wall.between((SHED_X, LEFT_BACK), (SHED_X, LEFT_Z + 0.2))
    s.panel(gap, (0, gap.length), (3.0, upper_top + 0.1), 0, base=WARM * 0.84, cell=0.6)
    s.rough.flat(gap, [(0, upper_top + 0.1), (gap.length, upper_top + 0.1), (0, upper_top + 1.0)], 0)
    boards(w, gap.moved(d=0.02), (gap.length - 0.45, gap.length + 0.16), (top + 0.1, loft), 0, GREY_OAK * 0.55)
    lean = [(SHED_X - 0.2, upper_top + 0.1, LEFT_Z + 0.5), (-8.8, upper_top + 0.1, LEFT_Z + 0.5), (-8.8, upper_top + 1.0, LEFT_BACK - 0.2), (SHED_X - 0.2, upper_top + 1.0, LEFT_BACK - 0.2)]
    w.slate.brush = vec(0.95, 0.93, 0.9)
    w.slate.quad(*lean)
    under = [vec(*q) - UP * 0.09 for q in lean]
    w.slate.face([under[0], under[1], vec(*lean[1]), vec(*lean[0])], front.out, [(0, 0.09), (7, 0.09), (7, 0), (0, 0)])
    for (p, q), way in (((3, 0), -1), ((1, 2), 1)):
        w.slate.face([under[p], under[q], vec(*lean[q]), vec(*lean[p])], front.along * way, [(0, 0.09), (3.4, 0.09), (3.4, 0), (0, 0)])
    w.wood.brush = TAR * 0.6
    w.wood.face(under, -UP, [(0, 0), (0, -7), (3.4, -7), (3.4, 0)])
    s.panel(inner, (0, inner.length), (upper_top, upper_top + 0.98), 0, cell=2, uneven=0, base=WARM * 0.85)
    # The solids. The grate is as shut as the wall it stands in.
    x0, x1 = mid - half, mid + half
    w.box((SHED_X, x0), (LEFT_BACK, LEFT_Z), (DEEP, upper_top))
    w.box((x1, end), (LEFT_BACK, LEFT_Z), (DEEP, upper_top))
    w.box((x0, x1), (LEFT_BACK, LEFT_Z), (crown - 0.05, upper_top))
    # Nobody gets past the grate, so the yard behind is as good as solid.
    w.box((x0, x1), (LEFT_BACK, LEFT_Z - 0.25), (DEEP, crown - 0.05))
    w.box((YARD_X, -FOOT[2]), (YARD_BACK, LEFT_BACK), (DEEP, 2.4))
    shed(w)


def shed(w):
    s, j = w.mason, w.joiner
    top = 4.3
    front = Wall.between((-WIDE, SHED_Z), (SHED_X, SHED_Z))
    n = front.length
    door = (5.2, 7.6, DEEP, 2.75)
    s.panel(front, (0, n), (DEEP, 3.0), 0, holes=[door], base=WARM * 0.82, cell=0.5)
    s.reveal(front, door[:2], (DEEP, door[3]), (-0.25, 0), DARK, sides="lrt")
    boards(w, front, (door[0], door[1]), (DEEP, door[3]), -0.2, OAK * 0.55)
    for y in (0.5, 2.2):
        w.smith.beam(front.at(door[0], y, -0.15), front.at(door[0] + 1.0, y, -0.15), 0.02, 0.07, RUST * 0.8)
        w.smith.beam(front.at(door[1], y, -0.15), front.at(door[1] - 1.0, y, -0.15), 0.02, 0.07, RUST * 0.8)
    j.beam(front.at(door[0] - 0.4, door[3] + 0.13, 0.0), front.at(door[1] + 0.4, door[3] + 0.13, 0.0), 0.3, 0.28, GREY_OAK * 0.5, chip=0.03)
    proud(w, front, (0.2, n - 0.6), (0.3, 2.6), 0, 0.5, [door], WARM * 0.85)
    boards(w, front, (0, n), (3.0, top), 0.02, GREY_OAK * 0.45)
    j.beam(front.at(-0.05, 3.02, 0.06), front.at(n + 0.05, 3.02, 0.06), 0.2, 0.2, OAK * 0.6)
    flank = Wall.between((SHED_X, SHED_Z), (SHED_X, LEFT_Z))
    s.panel(flank, (0, flank.length), (DEEP, 3.0), 0, base=WARM * 0.82)
    # The gable goes up to its roof and no further.
    half = (SHED_Z - LEFT_BACK) / 2
    pitch = lambda t: top + (6.8 - top) * max(0.0, 1 - abs(t - half) / half) - 0.05
    boards(w, flank, (0, flank.length), (3.0, top), 0.02, GREY_OAK * 0.5, top=pitch)
    s.quoins(front.moved(n), flank, (DEEP, 2.9), base=WARM * 0.88)
    # The range along the west lane goes on behind it, and closes the yard on two sides.
    west = Wall.between((-WIDE, REAR), (-WIDE, SHED_Z))
    n, turn = west.length, LEFT_BACK - REAR
    s.panel(west, (0, n), (DEEP, 3.4), 0, holes=[slit(w, west, u, (1.6, 2.5)) for u in (5.0, 10.5, 16.0, 21.0)], base=WARM * 0.9, cell=0.7, before=LONG + REAR)
    proud(w, west, (0.3, n - 0.6), (0.3, 3.0), 0, 0.3, [(u - 0.3, u + 0.3, 1.5, 2.6) for u in (5.0, 10.5, 16.0, 21.0)], WARM * 0.85)
    s.quoins(west.moved(n), front, (DEEP, 2.9), base=WARM * 0.88)
    boards(w, west, (0, turn), (3.4, 5.4), 0.02, GREY_OAK * 0.42)
    boards(w, west, (turn, n), (3.0, top), 0.02, GREY_OAK * 0.45, top=lambda t: pitch(n - t))
    saddle(w.tile, (-WIDE, SHED_X), (LEFT_BACK, SHED_Z), top, 6.8, "x", over=0.3, wood=w.wood, joiner=j, base=vec(0.82, 0.8, 0.78))
    saddle(w.slate, (-WIDE, YARD_X), (REAR, LEFT_BACK), 5.4, 7.4, "z", over=0.0, wood=w.wood, joiner=j, ends=0.02)
    for a, b, high, tone in (((YARD_X, LEFT_BACK), (YARD_X, YARD_BACK), 5.4, 1.15), ((YARD_X, YARD_BACK), (-FOOT[2], YARD_BACK), 6.0, 1.25), ((SHED_X, LEFT_BACK), (YARD_X, LEFT_BACK), 4.4, 1.0)):
        wall = Wall.between(a, b)
        s.panel(wall, (0, wall.length), (DEEP, high), 0, cell=0.9, uneven=0.01, base=WARM * tone)
        s.row(wall, (0, wall.length), (high - 0.1, high + 0.1), (-0.4, 0.08), base=WARM * 0.9, long=(0.6, 1.2))
    m = w.slate
    m.brush = vec(0.95, 0.93, 0.9)
    m.quad(vec(YARD_X, 6.05, YARD_BACK), vec(-HEAD[2], 6.05, YARD_BACK), vec(-HEAD[2], 6.9, REAR), vec(YARD_X, 6.9, REAR))
    m.quad(vec(-FOOT[2], 6.5, BACK), vec(FOOT[2], 6.5, BACK), vec(FOOT[2], 6.9, REAR), vec(-FOOT[2], 6.9, REAR))
    w.box((-WIDE, SHED_X), (LEFT_BACK, SHED_Z), (DEEP, 5.6))
    w.box((-WIDE, YARD_X), (REAR, LEFT_BACK), (DEEP, 6.4))
    w.box((YARD_X, -FOOT[2]), (REAR, YARD_BACK), (DEEP, 6.0))
    w.box((-FOOT[2], FOOT[2]), (REAR, BACK), (DEEP, 6.5))


def right(w):
    """What leans on the gate where the street bends away: a tall narrow house almost as high as
    the gate, a lower one beside it, and the house at the corner of the lane."""
    lime = vec(0.93, 0.90, 0.83)
    x0, x1 = FOOT[0] - RIGHT_Z, 12.6
    tall = Wall.between((x0, RIGHT_Z), (x1, RIGHT_Z))
    n = tall.length
    stone_foot(w, tall, 3.3, [(1.9, 2.5, 1.35, 2.1)])
    storeys(w, tall, x0, x1, lime, [
        (3.3, 6.0, 0.42, (0.1, 1.2, 2.5, 3.6, n - 0.1), [((1.35, 2.35), (4.4, 5.5), "shut")], [((3.5, 3.6), (2.6, 5.8))]),
        (6.0, 8.8, 0.42, (0.1, 1.5, 3.2, n - 0.1), [((1.7, 2.9), (7.0, 8.1), (-1, 1))], [((0.2, 6.3), (1.4, 8.6)), ((n - 0.2, 6.3), (3.4, 8.6))]),
        (8.8, 12.4, 0.0, (0.1, n - 0.1), [((2.0, 2.7), (10.4, 11.4), "shut")], []),
    ], 12.4, 14.9, vec(1.12, 1.0, 0.93))
    for u, long in ((0.8, 2.4), (3.4, 3.0), (4.3, 1.8)):
        w.stain(tall, (u - 0.25, u + 0.25), (12.3 - long, 12.3), 0.84)
    low = Wall.between((x1, RIGHT_Z), (RIGHT_X, RIGHT_Z))
    n = low.length
    stone_foot(w, low, 3.0, [])
    storeys(w, low, x1, RIGHT_X, lime * 0.93, [
        (3.0, 5.7, 0.70, (0.1, 1.4, 2.9, n - 0.1), [((1.55, 2.75), (4.0, 5.1), (-1, 1))], [((n - 0.2, 3.3), (3.1, 5.5))]),
        (5.7, 8.3, 0.38, (0.1, 1.1, 2.2, 3.3, n - 0.1), [((0.0, 0.0), (0, 0), "none")], [((0.2, 8.1), (1.0, 5.9)), ((n - 0.2, 8.1), (3.4, 5.9))]),
    ], 8.3, 10.9, vec(1.0, 0.92, 0.86))
    # The upper storey of the low house is planked from the middle to its corner.
    boards(w, low.moved(d=1.08), (2.25, n), (5.95, 8.2), 0.03, GREY_OAK * 0.55)
    chimney(w, vec(11.4, 13.0, -7.4), 16.1)
    lantern(w, tall)
    corner(w, lime)
    w.box((x0, x1), (RIGHT_Z - 8.2, RIGHT_Z), (DEEP, 13.0))
    w.box((x1, RIGHT_X), (RIGHT_Z - 8.2, RIGHT_Z), (DEEP, 9.2))


def stone_foot(w, front, high, panes):
    """The ground floor of a timber house. Its few windows are barred."""
    s, n = w.mason, front.length
    s.panel(front, (0, n), (DEEP, high), 0, holes=panes, base=WARM * 0.9)
    for pane in panes:
        s.reveal(front, pane[:2], pane[2:], (-0.35, 0), DARK, back=HOLE)
        for u in np.arange(pane[0] + 0.12, pane[1], 0.14):
            w.smith.round(front.at(u, pane[2], -0.1), front.at(u, pane[3], -0.1), 0.014, n=5, base=RUST)
        s.block(front, (pane[0] - 0.25, pane[1] + 0.25), (pane[3], pane[3] + 0.26), (-0.2, 0.03), WARM * 0.95)
        s.block(front, (pane[0] - 0.15, pane[1] + 0.18), (pane[2] - 0.16, pane[2]), (-0.2, 0.06), WARM * 0.95)
    proud(w, front, (0.2, n - 0.2), (0.3, high - 0.5), 0, 0.4, panes, WARM * 0.92)


def storeys(w, front, x0, x1, base, levels, eave, ridge, tiles):
    """Timber storeys that step out over the street, under a roof with its eaves towards it."""
    j, n, out = w.joiner, front.length, 0.0
    for lo, hi, step, posts, spots, braces in levels:
        if step:
            jetty(w, front, (0, n), lo, out, step)
        out += step
        seen = [spot for spot in spots if spot[2] not in ("shut", "none")]
        framed(w, front, (0, n), (lo + 0.05, hi), out, posts, base, seen, braces, (lo + 0.95,) if len(posts) > 2 else ())
        # The plaster begins a hand's breadth over the storey below. Without this one saw the sky through the house,
        # from far up the street, where no floor beams stand out before it.
        w.plaster.flat(front, [(0, lo), (n, lo), (n, lo + 0.05), (0, lo + 0.05)], out)
        for u, y, kind in spots:
            if kind == "shut":
                hatch(w, front, u, y, out)
        for x, facing in ((x0, -1), (x1, 1)):
            a, b = (x, RIGHT_Z - 8.2), (x, RIGHT_Z + out)
            side = Wall.between(a, b) if facing < 0 else Wall.between(b, a)
            k = side.length
            w.plaster.flat(side, [(0, lo), (k, lo), (k, lo + 0.05), (0, lo + 0.05)], 0)
            near = lambda t: k - t if facing < 0 else t
            framed(w, side, (0, k), (lo + 0.05, hi), 0, [near(t) for t in (0.1, 1.6, 3.3)], base * 0.96, (),
                   [((near(1.4), hi - 0.2), (near(0.2), lo + 0.3))] if len(posts) > 2 else (), (lo + 0.95,) if len(posts) > 2 else ())
    z = (RIGHT_Z - 8.2, RIGHT_Z + out)
    saddle(w.tile, (x0 + 0.1, x1 - 0.1), z, eave, ridge, "x", over=0.44, ends=0.22, wood=w.wood, joiner=j, base=tiles, sag=0.14)
    for x, facing in ((x0, -1), (x1, 1)):
        wall = Wall.between((x, z[0]), (x, z[1])) if facing < 0 else Wall.between((x, z[1]), (x, z[0]))
        k = wall.length
        gable(w.plaster, wall, (0, k), eave, ridge - 0.05, 0.02, base * 0.92)
        for t in (0.3, 0.5, 0.7):
            j.beam(wall.at(k * t, eave, 0.05), wall.at(k * t, eave + (ridge - eave) * (1 - abs(2 * t - 1)) - 0.1, 0.05), 0.18, 0.12, OAK * 0.75, up=wall.out)
        j.beam(wall.at(0, eave + 0.05, 0.05), wall.at(k, eave + 0.05, 0.05), 0.14, 0.2, OAK * 0.75)


def hatch(w, wall, u, y, d):
    """A window behind closed shutters."""
    j = w.joiner
    boards(w, wall, u, y, d + 0.05, GREY_OAK * 0.5, (0.13, 0.22))
    for v in (y[0] + 0.18, y[1] - 0.18):
        j.beam(wall.at(u[0] + 0.03, v, d + 0.10), wall.at(u[1] - 0.03, v, d + 0.10), 0.03, 0.10, OAK * 0.7)
    for x in u:
        j.beam(wall.at(x, y[0] - 0.08, d + 0.04), wall.at(x, y[1] + 0.08, d + 0.04), 0.11, 0.14, OAK * 0.75, up=wall.out)
    for v in y:
        j.beam(wall.at(u[0] - 0.12, v, d + 0.05), wall.at(u[1] + 0.12, v, d + 0.05), 0.15, 0.11, OAK * 0.75)


def chimney(w, at, top):
    s = w.mason
    half = 0.5
    ring_ = [(at[0] - half, at[2] + half), (at[0] + half, at[2] + half), (at[0] + half, at[2] - half), (at[0] - half, at[2] - half)]
    for a, b in zip(ring_, ring_[1:] + ring_[:1]):
        wall = Wall.between(a, b)
        s.panel(wall, (0, 1), (at[1] - 1.5, top), 0, base=WARM * 1.05, cell=0.5, uneven=0.02)
        s.block(wall, (-0.08, 1.08), (top - 0.45, top - 0.25), (-0.1, 0.09), WARM)
        s.block(wall, (-0.05, 1.05), (top, top + 0.16), (-0.3, 0.05), WARM * 0.9)
    s.rough.brush = HOLE
    s.rough.face([vec(x, top + 0.1, z) for x, z in ring_], UP, [(0, 0)] * 4)


def lantern(w, front):
    """A great iron cage on an arm of oak, out from the corner of the tall house. Whoever comes
    down the Cut sees it against the pale wall of the gate."""
    j, i = w.joiner, w.smith
    root, tip = front.at(0.75, 7.45, -0.6), vec(6.55, 7.62, -0.22)
    way = tip - root
    j.beam(root, tip, 0.23, 0.27, GREY_OAK * 0.9, chip=0.045)
    j.beam(front.at(0.12, 6.15, 0.30), root + way * 0.66 - UP * 0.1, 0.16, 0.18, GREY_OAK * 0.7, chip=0.03)
    top = root + way * 0.93 - UP * 0.14
    chain(i, w.iron, top, top - UP * 0.5, link=0.14, bar=0.016, base=RUST * 0.8)
    c = top - UP * 0.5
    six = [vec(cos(pi * k / 3), 0, sin(pi * k / 3)) for k in range(7)]
    hoops = ((0.15, -0.09), (0.35, -0.35), (0.30, -1.16), (0.14, -1.36))
    for r, y in hoops:
        for a, b in zip(six, six[1:]):
            i.round(c + a * r + UP * y, c + b * r + UP * y, 0.026, n=5, base=RUST * 0.8)
    for a in six[:6]:
        for (r0, y0), (r1, y1) in zip(hoops, hoops[1:]):
            i.round(c + a * r0 + UP * y0, c + a * r1 + UP * y1, 0.021, n=5, base=RUST * 0.8)
    for a, b in zip(six, six[1:]):
        w.iron.brush = RUST * 0.7
        w.iron.face([c - UP * 0.02, c + a * 0.39 - UP * 0.34, c + b * 0.39 - UP * 0.34], UP * 0.3 + (a + b) / 2, [(0, 0)] * 3)
        w.glow.face([c + a * 0.27 - UP * 1.14, c + b * 0.27 - UP * 1.14, c + b * 0.31 - UP * 0.38, c + a * 0.31 - UP * 0.38], a + b, [(0, 0)] * 4)
    w.glow.face([c + a * 0.27 - UP * 1.14 for a in six[:6]], -UP, [(0, 0)] * 6)
    i.round(c, c - UP * 0.06, 0.07, n=6, base=RUST)


def corner(w, lime):
    """The lower house at the corner of the lane, its gable to the street."""
    s, j = w.mason, w.joiner
    one, eave, ridge = 2.85, 5.55, 9.4
    front = Wall.between((RIGHT_X, CORNER_Z), (WIDE, CORNER_Z))
    n = front.length
    holes = [(1.2, 1.95, 1.3, 2.05), (5.6, 6.35, 1.3, 2.05)]
    s.panel(front, (0, n), (DEEP, one), 0, holes=holes, base=WARM * 0.86)
    for hole in holes:
        s.reveal(front, hole[:2], hole[2:], (-0.35, 0), DARK, back=HOLE)
        s.block(front, (hole[0] - 0.22, hole[1] + 0.22), (hole[3], hole[3] + 0.24), (-0.2, 0.05), WARM * 0.95)
        window(w, front, (hole[0] + 0.04, hole[1] - 0.04), (hole[2] + 0.04, hole[3] - 0.04), -0.2, None, True)
    proud(w, front, (0.2, n - 0.6), (0.3, 2.4), 0, 0.6, holes, WARM * 0.88)
    side = Wall.between((RIGHT_X, RIGHT_Z - 0.2), (RIGHT_X, CORNER_Z))
    s.panel(side, (0, side.length), (DEEP, one), 0, base=WARM * 0.86)
    s.quoins(side.moved(side.length), front, (DEEP, one - 0.1), base=WARM * 0.92)
    lane = Wall.between((WIDE, CORNER_Z), (WIDE, -10.0))
    s.panel(lane, (0, lane.length), (DEEP, one), 0, base=WARM * 0.9, cell=0.6, holes=[slit(w, lane, 5.0, (1.5, 2.2))])
    s.quoins(front.moved(n), lane, (DEEP, one - 0.1), base=WARM * 0.92)
    jetty(w, front, (0, n), one, 0, 0.40)
    framed(w, front, (0, n), (one + 0.05, eave), 0.40, (0.1, 1.4, 2.9, 5.1, 6.6, n - 0.1), lime * 1.02,
           [((3.4, 4.6), (3.85, 4.95), (-1, 1))], [((0.2, eave - 0.2), (1.2, one + 0.3)), ((n - 0.2, eave - 0.2), (n - 1.2, one + 0.3))], (one + 0.95,))
    # The gable steps out once more.
    jetty(w, front, (0, n), eave, 0.40, 0.36)
    face = 0.76
    gable(w.plaster, front, (0, n), eave, ridge, face, lime)
    mid = n / 2
    for u in (1.4, 2.7, mid, n - 2.7, n - 1.4):
        high = eave + (ridge - eave) * (1 - abs(u - mid) / mid) - 0.12
        j.beam(front.at(u, eave + 0.1, face + 0.03), front.at(u, high, face + 0.03), 0.19, 0.13, OAK * 0.62, up=front.out)
    j.beam(front.at(1.6, eave + 1.6, face + 0.04), front.at(n - 1.6, eave + 1.6, face + 0.04), 0.14, 0.19, OAK * 0.62)
    window(w, front, (mid + 0.25, mid + 1.0), (eave + 0.55, eave + 1.35), face, None)
    for x, z0, z1 in ((RIGHT_X, -10.0, CORNER_Z + 0.4), (WIDE, CORNER_Z + 0.4, -10.0)):
        wall = Wall.between((x, z0), (x, z1))
        k = wall.length
        near = k - 0.1 if x == RIGHT_X else 0.1
        framed(w, wall, (0, k), (one - 0.02, eave), 0, (near, abs(near - 1.6), abs(near - 3.4), abs(near - 5.6), k - near), lime * 0.95,
               [((k / 2 - 0.4, k / 2 + 0.4), (3.9, 4.9))] if x == WIDE else (), (), (one + 0.95,))
    saddle(w.tile, (RIGHT_X, WIDE - 0.36), (-10.0, CORNER_Z + face), eave, ridge, "z", over=0.36, ends=0.34, wood=w.wood, joiner=j, base=vec(0.88, 0.84, 0.8))
    w.box((RIGHT_X, WIDE), (-10.0, CORNER_Z), (DEEP, 7.2))


def ranges(w):
    """What lies along the lane behind the timber houses, down to the keeper's rooms."""
    s, j = w.mason, w.joiner
    lane = Wall.between((WIDE, -10.0), (WIDE, REAR))
    holes = [slit(w, lane, u, (1.7, 2.6)) for u in (2.5, 7.0, 12.5)]
    s.panel(lane, (0, lane.length), (DEEP, 5.6), 0, holes=holes, base=WARM * 0.9, cell=0.7, before=CORNER_Z + 10.0)
    proud(w, lane, (0.3, lane.length - 0.3), (0.2, 5.2), 0, 0.3, holes)
    saddle(w.slate, (FOOT[2] - 0.6, WIDE - 0.36), (REAR, -10.0), 5.6, 9.0, "z", wood=w.wood, joiner=j, ends=0.02)
    w.box((FOOT[2], WIDE), (REAR, RIGHT_Z - 8.2), (DEEP, 7.4))
    w.box((RIGHT_X, WIDE), (RIGHT_Z - 8.2, -10.0), (DEEP, 7.2))


def rear(w):
    """The back, towards the town wall. The keeper's door is in the middle of it."""
    s, j = w.mason, w.joiner
    z = -LONG
    ends = (-WIDE, -7.0, 8.5, WIDE)
    for (a, b), eave, ridge, roof in zip(zip(ends, ends[1:]), (6.2, 7.9, 5.8), (9.6, 11.6, 9.2), (w.slate, w.slate, w.tile)):
        wall = Wall.between((b, z), (a, z))
        n = wall.length
        holes = []
        if a < 0 < b:
            holes.append((b - 0.675, b + 0.675, DEEP, 2.5))
            holes += [slit(w, wall, b + u, (1.7, 2.5)) for u in (-4.2, 4.2)] + [slit(w, wall, b + u, (5.0, 6.0), 0, 0.42) for u in (-5.0, -1.4, 2.0, 5.2)]
            # The city lines the doorway with oak at 0.675 and 2.5. The stones stand a little back from it,
            # for in one plane with it they flickered.
            for side in (-1, 1):
                e, y = b + side * 0.69, DEEP
                while y < 2.48:
                    to = min(2.5, y + s.r.uniform(0.3, 0.5))
                    s.block(wall, tuple(sorted((e, e + side * s.r.uniform(0.24, 0.45)))), (y + 0.004, to - 0.004), (-0.2, 0.05), PALE * 0.85)
                    y = to
            s.block(wall, (b - 1.1, b + 1.1), (2.515, 2.86), (-0.2, 0.07), PALE * 0.85)
        else:
            holes += [slit(w, wall, u, (1.7, 2.6)) for u in np.arange(2.6, n - 1, 4.4)]
            holes += [slit(w, wall, u, (4.3, 5.1), 0, 0.36) for u in np.arange(4.8, n - 1, 4.4)]
        s.panel(wall, (0, n), (DEEP, eave), 0, holes=holes, base=WARM * 0.92, cell=0.6, before=WIDE - b)
        proud(w, wall, (0.3, n - 0.3), (0.2, eave - 0.4), 0, 0.35, holes + ([(b - 1.2, b + 1.2, DEEP, 3.0)] if a < 0 < b else []))
        saddle(roof, (a + (0.36 if a == -WIDE else 0), b - (0.36 if b == WIDE else 0)), (z, REAR), eave, ridge, "x", over=0.34, ends=0.05, wood=w.wood, joiner=j)
        for x, facing in ((a, -1), (b, 1)):
            side = Wall.between((x, z), (x, REAR)) if facing < 0 else Wall.between((x, REAR), (x, z))
            outer = abs(x) == WIDE
            s.panel(side, (0, side.length), (DEEP if outer else 5.5, eave), 0, base=WARM * 0.9, cell=0.7, uneven=0.02 if outer else 0,
                    before=CORNER_Z - REAR if x == WIDE else 0.0,
                    holes=[slit(w, side, u, (1.7, 2.6)) for u in (4.0, 9.5)] if outer else ())
            s.rough.brush = WARM * 0.9
            s.rough.flat(side, [(0, eave), (side.length, eave), (side.length / 2, ridge - 0.04)], 0)
            if outer:
                other = (wall if facing < 0 else side)
                first = wall.moved(n) if facing < 0 else side.moved(side.length)
                s.quoins(first, side if facing < 0 else wall, (DEEP, eave - 0.1), base=WARM * 0.96)
                del other
        inner = Wall.between((a, REAR), (b, REAR))
        s.panel(inner, (0, n), (4.0, eave), 0, base=WARM * 0.9, cell=2.0, uneven=0)
    chimney(w, vec(4.6, 9.8, z + 6.5), 13.4)
    w.box((-WIDE, WIDE), (-LONG, REAR), (DEEP, 8.0))


# How high the water stood while the Cut still ran.
WATER = 3.55


def boat(w):
    """The last boat was in the chains when the water was let out, and nobody has taken it down. It hangs where
    it floated, and whoever stands under it stands on the bed of the Cut."""
    m, j, i = w.wood, w.joiner, w.smith
    turn, lean, roll = 0.62, 0.115, 0.13
    mid = vec(-7.33, WATER - 0.24, -0.14)
    along = vec(cos(turn) * cos(lean), sin(lean), sin(turn) * cos(lean))
    side0 = unit(np.cross(UP, along))
    up = unit(np.cross(along, side0))
    side, up = side0 * cos(roll) + up * sin(roll), up * cos(roll) - side0 * sin(roll)
    at = lambda x, y, z: mid + along * x + up * y + side * z
    long = 2.2
    # Half its breadth at the gunwale, the height of that, the bottom and half the breadth there.
    def rib(s):
        wide = 0.66 * (1 - max(0, s) ** 2.7 * 0.95) * (1 - 0.30 * max(0, -s) ** 2)
        return wide, 0.52 + 0.20 * s * s + 0.07 * max(0, s) ** 3, 0.02 + 0.16 * max(0, s) ** 4, wide * (0.70 - 0.25 * max(0, s) ** 2)
    n, strakes = 14, 4
    stations = np.linspace(-1, 1, n + 1)
    def skin(s, t, z, out):
        wide, top, low, flat = rib(s)
        bulge = 0.09 * sin(pi * min(1, t * 1.05)) * (1 - max(0, s) ** 3)
        return at(s * long + 0.16 * max(0, s) ** 3 * t, low + (top - low) * t, z * (flat + (wide - flat) * t + bulge + out))
    for z in (-1, 1):
        for k in range(strakes):
            t0, t1 = k / strakes, (k + 1) / strakes
            tone = (TAR * 1.5 if k < 2 else GREY_OAK * 0.52) * j.r.uniform(0.85, 1.12)
            for a, b in zip(stations, stations[1:]):
                # Clinker: the lower edge of each plank laps over the one below.
                q = [skin(a, t0, z, 0.030), skin(b, t0, z, 0.030), skin(b, t1, z, 0.008), skin(a, t1, z, 0.008)]
                m.brush = tone
                m.shift = vec(0.13 * k, 0.21 * z)
                uv = [(0.0, -a * long), (0.0, -b * long), (0.16, -b * long), (0.16, -a * long)]
                m.face(q, side * z, uv)
                under = [skin(a, t0, z, 0.0), skin(b, t0, z, 0.0), q[1], q[0]]
                m.brush = tone * 0.4
                m.face(under, -up, uv)
                m.brush = GREY_OAK * 0.34
                m.face([skin(a, t0, z, -0.022), skin(b, t0, z, -0.022), skin(b, t1, z, -0.022), skin(a, t1, z, -0.022)], -side * z, uv)
        rim = [skin(s, 1.0, z, 0.012) for s in stations]
        for p, q in zip(rim, rim[1:]):
            j.beam(p, q, 0.075, 0.055, GREY_OAK * 0.62, up=up, chip=0.01)
    for a, b in zip(stations, stations[1:]):
        fa, fb = rib(a), rib(b)
        q = [at(a * long, fa[2], -fa[3]), at(b * long, fb[2], -fb[3]), at(b * long, fb[2], fb[3]), at(a * long, fa[2], fa[3])]
        uv = [(0, -a * long), (0, -b * long), (0.9, -b * long), (0.9, -a * long)]
        m.brush = TAR * 1.6
        m.face(q, -up, uv)
        m.brush = GREY_OAK * 0.30
        m.face([p + up * 0.03 for p in q], up, uv)
    # The transom, the stem and the thwarts.
    w0, t0, l0, f0 = rib(-1)
    stern = [at(-long, l0, -f0), at(-long, l0, f0), skin(-1, 0.5, 1, 0.01), at(-long, t0 + 0.04, w0), at(-long, t0 + 0.04, -w0), skin(-1, 0.5, -1, 0.01)]
    m.brush = GREY_OAK * 0.52
    m.face(stern, -along, [((p - mid) @ side, -(p - mid) @ up) for p in stern])
    m.face([p + along * 0.04 for p in stern], along, [((p - mid) @ side, -(p - mid) @ up) for p in stern])
    j.beam(at(long * 0.985, 0.10, 0), at(long + 0.20, 0.96, 0), 0.10, 0.13, GREY_OAK * 0.6, up=along, chip=0.02)
    for s in (-0.55, 0.02, 0.52):
        wide = rib(s)[0]
        j.beam(at(s * long, 0.40, -wide), at(s * long, 0.40, wide), 0.23, 0.04, GREY_OAK * 0.6, up=up, chip=0.008)
    for s in (-0.8, -0.28, 0.27, 0.72):
        for z in (-1, 1):
            j.beam(skin(s, 0.05, z, -0.05), skin(s, 0.95, z, -0.05), 0.05, 0.05, GREY_OAK * 0.45, up=along, chip=0.01)
    j.beam(at(-long * 0.98, 0.08, 0), at(long * 0.8, 0.10, 0), 0.10, 0.09, TAR * 1.5, up=up, chip=0.02)
    # Two slings of chain go round under her and up to the ring that the wheel let down.
    ringed = vec(-7.33, WATER + 2.35, -0.14)
    for s in (-0.60, 0.56):
        low, flat = rib(s)[2:]
        under = [at(s * long, low - 0.035, z * flat * 0.98) for z in (-1, 1)]
        sides = [[skin(s, t, z, 0.050) for t in (0.0, 0.35, 0.70)] + [skin(s, 1.0, z, 0.075) + up * 0.05] for z in (-1, 1)]
        path = [ringed - UP * 0.09, *sides[0][::-1], *under, *sides[1], ringed - UP * 0.09]
        for p, q in zip(path, path[1:]):
            chain(i, w.iron, p, q, link=0.14, bar=0.014, base=RUST * 0.75)
        # Her rail is worn down under the chain, and shod.
        for z in (-1, 1):
            i.beam(skin(s - 0.03, 1.0, z, 0.030) + up * 0.034, skin(s + 0.03, 1.0, z, 0.030) + up * 0.034, 0.12, 0.014, RUST * 0.7, up=up)
    n = 12
    for k in range(n):
        a, b = 2 * pi * k / n, 2 * pi * (k + 1) / n
        i.round(ringed + vec(0.11 * cos(a), 0.11 * sin(a), 0), ringed + vec(0.11 * cos(b), 0.11 * sin(b), 0), 0.024, n=5, base=RUST * 0.8, ends=False)
    # Grey silt round the gate, as high as the water stood. It crept highest in the corners and dried to nothing at its
    # upper edge, and since then the rain has drawn it down in streaks.
    foot = ring(FOOT)
    front = foot[2].moved(foot[2].length / 2)
    drift = lambda *at: 0.5 + 0.5 * float(noise(vec(*at)[None], 31)[0])
    for i, (wall, (a, b), d) in enumerate(((foot[1], (0, foot[1].length), 0.026), (foot[3], (0, foot[3].length), 0.026),
                                           (front, (-FOOT[0], -SLOT[1]), 0.026), (front, (SLOT[1], FOOT[0]), 0.026), (front, (-2.12, 2.12), BAY_BACK - 0.12),
                                           (front, (-BAY, -2.14), BAY_BACK + 0.026), (front, (2.14, BAY), BAY_BACK + 0.026))):
        # None of it hangs before the holes in the two piers.
        holes = [(-4.50, -4.20, 3.3, 4.0), (-4.46, -4.04, 1.9, 2.32), (4.17, 4.53, 2.75, 3.11)] if wall is front else []

        def silt(u, y):
            if any(h[0] - 0.21 < u < h[1] + 0.21 and h[2] - 0.21 < y < h[3] + 0.21 for h in holes):
                return 0.0
            corner = abs(2 * (u - a) / (b - a) - 1) ** 3
            below = WATER - 0.02 + 0.20 * corner + 0.20 * (1 - corner) * (drift(u * 0.9, 0, i) - 0.5) - y
            long = 0.55 + 2.2 * drift(u * 3.1, y * 0.15, i + 7) ** 2
            soft = lambda x: np.clip(x, 0, 1) ** 2 * (3 - 2 * np.clip(x, 0, 1))
            return 0.74 * soft(below / 0.24) * (1 - soft((below - 0.22) / long))
        w.lime.brush = vec(0.22, 0.22, 0.217)
        first = len(w.lime.p)
        w.mason.lime(w.lime, wall, (a, b), (WATER - 2.0, WATER + 0.22), d, silt, cell=0.20)
        # The one patch of the picture that is whole, to and fro: elsewhere it has holes where the lime has fallen off.
        fold = lambda x: abs(x % 2 - 1)
        for k in range(first, len(w.lime.p)):
            u, v = w.lime.uv[k] * w.lime.tile
            w.lime.uv[k] = vec(0.16 + 0.23 * fold(u * 1.1), 0.21 + 0.11 * fold(v * 1.9))
    # Grass has seeded itself in what blew into her.
    r = np.random.default_rng(12)
    g = w.plaster
    for _ in range(46):
        s, z = r.uniform(-0.9, 0.55), r.uniform(-0.85, 0.85)
        foot = at(s * long, 0.30, z * rib(s)[0] * 0.8)
        tip = foot + up * r.uniform(0.28, 0.62) + vec(r.uniform(-0.16, 0.16), 0, r.uniform(-0.16, 0.16))
        bend = (foot + tip) / 2 + UP * 0.05
        across = unit(np.cross(tip - foot, vec(r.uniform(-1, 1), 0, 1)))
        g.brush = vec(0.78, 0.66, 0.30) * r.uniform(0.5, 0.95)
        # Three sides that close round nothing: a blade of two would be seen through from its edge.
        deep = unit(np.cross(tip - foot, across))
        edges = [across * 0.011, deep * 0.005 - across * 0.011, -deep * 0.005 - across * 0.011]
        for p, q in zip(edges, edges[1:] + edges[:1]):
            out = p + q
            g.face([foot + p, foot + q, bend + q * 0.8, bend + p * 0.8], out, [(0, 0)] * 4)
            g.face([bend + p * 0.8, bend + q * 0.8, tip], out, [(0, 0)] * 3)


def goods(w):
    """What people have set down in the two corners, where the wall leaves room, and as far
    forward there as the old line of the wall lets it, for it is seen from the Cut."""
    s, j = w.mason, w.joiner
    ladders(w)
    with w.thing(-8.05, -0.80, -0.10):
        cart(w)
    with w.thing(-9.95, -2.0, 0.06):
        # Sawn timber that was never used.
        for k in range(9):
            row, x = k // 4, -0.36 + 0.23 * (k % 4) + 0.1 * (k // 4)
            j.beam(vec(x, 0.10 + 0.17 * row, -0.6 + 0.06 * (k % 3)), vec(x + 0.05 * (k % 2), 0.11 + 0.17 * row, 0.55 - 0.09 * (k % 4)), 0.19, 0.15, GREY_OAK * 0.55, chip=0.015)
        w.box((-0.48, 0.60), (-0.62, 0.58), (DEEP, 0.62))
    # Squared stones left over from the filling of the arch.
    with w.thing(-8.72, -2.22, 0.12):
        for x, y, d, long, high in ((-0.36, 0.0, 0.26, 0.62, 0.30), (0.10, 0.0, 0.22, 0.44, 0.26), (-0.22, 0.29, 0.20, 0.55, 0.27)):
            for side in (-1, 1):
                s.block(Wall((0, 0, 0), (0, 0, side)), (x * side - (long if side < 0 else 0), x * side + (0 if side < 0 else long)), (y, y + high), (0, d), WARM * 1.05)
        w.box((-0.42, 0.56), (-0.27, 0.27), (DEEP, 0.6))
    # Wine for the keeper, and what the basket-maker has not yet fetched.
    for x, z, r, h, turn in ((-15.05, -1.0, 0.38, 1.0, 0), (-14.25, -0.55, 0.35, 0.92, 0), (-14.95, -0.42, 0.31, 0.78, 0),
                             (9.35, -0.55, 0.38, 1.02, 0), (10.2, -0.45, 0.34, 0.9, 0), (9.95, -1.2, 0.36, 0.96, 0),
                             (16.5, -1.35, 0.36, 0.95, 0), (16.45, -0.6, 0.33, 0.86, 0)):
        with w.thing(x, z, turn):
            barrel(w, vec(0, 0, 0), r, h)
            w.solid([(r * cos(pi * k / 4), r * sin(pi * k / 4)) for k in range(8)], (DEEP, h))
    for x, z, r, h, full in ((8.6, -0.42, 0.33, 0.46, True), (15.65, -1.0, 0.33, 0.5, False), (15.75, -0.35, 0.27, 0.38, True)):
        with w.thing(x, z):
            basket(w, vec(0, 0, 0), r, h, full)
            w.solid([(r * cos(pi * k / 4), r * sin(pi * k / 4)) for k in range(8)], (DEEP, h + (0.55 if full else 0.05)))
    # Stakes in a bundle against the slanting wall, and firewood under the jetty.
    side = ring(FOOT)[3]
    with w.stand(0):
        for k in range(15):
            t = 0.95 + 0.055 * (k % 8) + s.r.uniform(-0.02, 0.02)
            j.round(side.at(t, -0.25, 0.28 + 0.09 * (k // 8)), side.at(t + s.r.uniform(-0.08, 0.10), s.r.uniform(1.35, 1.9), 0.07 + 0.07 * (k // 8)),
                    0.034, 0.018, n=6, base=GREY_OAK * s.r.uniform(0.4, 0.75))
        w.solid([(p[0], p[2]) for p in (side.at(0.8, 0, 0.05), side.at(0.8, 0, 0.5), side.at(1.55, 0, 0.5), side.at(1.55, 0, 0.05))], (DEEP, 1.95))
    with w.thing(12.7, -2.28):
        for k in range(34):
            row = k // 8
            x = -0.62 + 0.17 * (k % 8) + 0.085 * (row % 2) + 0.03 * row
            j.round(vec(x, 0.08 + 0.145 * row, -0.27), vec(x, 0.08 + 0.145 * row, 0.26 + s.r.uniform(-0.05, 0.05)), s.r.uniform(0.06, 0.085), n=7, base=GREY_OAK * s.r.uniform(0.35, 0.8))
        w.box((-0.78, 0.82), (-0.31, 0.33), (DEEP, 0.75))
    # Posts that keep the carts off the walls.
    for x, z, h, lean in ((-15.2, -0.2, 0.0, 0.0), (-10.35, -0.24, 0.12, 0.04), (-5.95, -0.24, 0.06, -0.03), (6.5, -0.26, 0.1, 0.05),
                          (11.6, -0.24, 0.0, -0.05), (13.9, -0.24, 0.14, 0.02), (17.35, -0.30, 0.05, 0.03), (21.0, -0.32, 0.1, -0.03), (24.6, -0.32, 0.0, 0.0)):
        if h or x > 0:
            with w.thing(x, z, s.r.uniform(-0.3, 0.3)):
                post(w, 0.95 + h, lean)
    flags(w)


def ladders(w):
    """Two ladders against the slanting wall on the left."""
    j, slant = w.joiner, ring(FOOT)[1]
    for u, out, high, wide, lean in ((4.15, 0.98, 5.3, 0.50, 0.5), (5.2, 0.86, 4.2, 0.46, -0.05)):
        rails = []
        for side in (-1, 1):
            a = slant.at(u + side * wide / 2, -0.25, out)
            b = slant.at(u + lean + side * wide / 2 * 0.9, high, 0.10)
            rails.append((a, b))
            j.round(a, b, 0.058, 0.048, n=7, base=GREY_OAK * 0.7)
        for t in np.arange(0.07, 0.98, 0.31 / high):
            p, q = (a + (b - a) * t for a, b in rails)
            j.round(p, q, 0.027, n=6, base=GREY_OAK * 0.65)
    w.solid([(p[0], p[2]) for p in (slant.at(3.85, 0, 1.0), slant.at(5.5, 0, 1.0), slant.at(5.5, 0, 0.0), slant.at(3.85, 0, 0.0))], (DEEP, 2.4))


def post(w, high, lean):
    """A squared post with a pointed head and an iron band."""
    j, m, r = w.joiner, w.wood, 0.115
    foot, head = vec(0, -0.4, 0), vec(lean, high - 0.12, lean * 0.4)
    j.beam(foot, head, 2 * r, 2 * r, GREY_OAK * 0.5, up=vec(0, 0, 1), chip=0.035)
    rim = [head + vec(a * r * 0.86, 0, b * r * 0.86) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    for a, b in zip(rim, rim[1:] + rim[:1]):
        m.face([a, b, head + UP * 0.13], UP * 0.4 + (a + b) / 2 - head, [(0, 0), (0.2, 0), (0.1, -0.15)])
    at = foot + (head - foot) * 0.84
    w.smith.beam(at - UP * 0.03, at + UP * 0.03, 2 * r + 0.024, 2 * r + 0.024, RUST * 0.7, up=vec(0, 0, 1), chip=0.03)
    w.box((-r + min(lean, 0), r + max(lean, 0)), (-r, r), (DEEP, high))


def flags(w):
    """What is left of the paving before the gate: worn flags in lanes along the street. At the
    sill they lie close, and further out the dust has taken more and more of them. They are too
    thin to stop a foot, and lie on the ground wherever it is."""
    m, r, wide = w.flakes, np.random.default_rng(52), 4.6
    a = -wide
    while a < wide - 0.01:
        b = a + r.uniform(0.60, 1.05)
        if wide - b < 0.45:
            b = wide
        z = 0.06
        while z < 8.0:
            to = z + r.uniform(0.75, 1.55)
            x, along = (a + b) / 2, (z + to) / 2
            if 1.25 - along / 5.2 + 0.62 * float(noise(vec(0.42 * x, 0, 0.36 * along), 23)[0]) > 0.5:
                flag(m, r, (a + 0.016, b - 0.016), (z + 0.016, to - 0.016))
            z = to
        a = b


def flag(m, r, x, z):
    """One of them, its edges worn down into the dust and now and then a corner gone."""
    rim = [(x[0], z[0]), (x[1], z[0]), (x[1], z[1]), (x[0], z[1])]
    rim = [vec(a + r.uniform(-0.018, 0.018), 0, b + r.uniform(-0.025, 0.025)) for a, b in rim]
    if r.random() < 0.35:
        k, cut = int(r.integers(4)), r.uniform(0.12, 0.32, 2)
        ends = [rim[k] + (rim[(k + way) % 4] - rim[k]) * share for way, share in zip((-1, 1), cut)]
        rim[k:k + 1] = ends
    middle = sum(rim) / len(rim)
    top, n = r.uniform(0.040, 0.050), len(rim)
    m.shift = r.uniform(0, 1, 2)
    inner = [p + unit(middle - p) * 0.085 + UP * top for p in rim]
    # Not much lighter than the street, or they look like sheets of paper laid out on it.
    m.brush = vec(0.31, 0.287, 0.243) * r.uniform(0.80, 1.22)
    m.face(inner, UP, [(p[0], p[2]) for p in inner])
    # The worn edge has the colour of the dust.
    m.brush = vec(0.25, 0.22, 0.17)
    for k in range(n):
        p, q = rim[k] + UP * 0.012, rim[(k + 1) % n] + UP * 0.012
        m.face([p, q, inner[(k + 1) % n], inner[k]], UP + unit((p + q) / 2 - middle) * 0.25, [(v[0], v[2]) for v in (p, q, inner[(k + 1) % n], inner[k])])


def barrel(w, at, r, h):
    j = w.joiner
    rows = [(0.0, 0.84), (0.25, 0.97), (0.5, 1.0), (0.75, 0.97), (1.0, 0.84)]
    tint = OAK * w.mason.r.uniform(0.9, 1.3)
    for (a, p), (b, q) in zip(rows, rows[1:]):
        j.round(at + UP * h * a, at + UP * h * b, r * p, r * q, n=14, base=tint, ends=False)
    for t in (0.12, 0.33, 0.67, 0.88):
        k = 0.86 + 0.14 * (1 - (2 * t - 1) ** 2)
        w.smith.round(at + UP * (h * t - 0.025), at + UP * (h * t + 0.025), r * k + 0.012, n=14, base=RUST * 0.7)
    j.round(at + UP * (h - 0.05), at + UP * (h + 0.003), r * 0.845, n=14, base=tint * 0.8)


def basket(w, at, r, h, full):
    """Wicker, and in some of them a heap of withies."""
    j = w.joiner
    for k in range(9):
        y0, y1 = h * k / 9, h * (k + 1) / 9
        j.round(at + UP * y0, at + UP * (y1 + 0.004), r * (0.78 + 0.22 * k / 9) + 0.012 * (k % 2), r * (0.80 + 0.22 * k / 9) + 0.012 * (k % 2), n=13, base=GREY_OAK * (0.85 if k % 2 else 0.6), ends=False)
    j.round(at, at + UP * (h * 0.985), r * 0.77, r * 0.97, n=13, base=GREY_OAK * 0.4)
    for k in range(16 if full else 0):
        t = 2.4 * k
        a = at + vec(0.6 * r * cos(t), h * 0.6, 0.6 * r * sin(t)) * (0.4 + 0.6 * (k % 3) / 2)
        j.round(a, a + vec(0.16 * cos(t + 1), w.mason.r.uniform(0.4, 0.75), 0.16 * sin(t + 1)), 0.013, 0.007, n=5, base=GREY_OAK * w.mason.r.uniform(0.5, 0.9))


def sack(m, at, long, size, turn, tone, seed):
    """A full sack that lies: a flat seam at one end, and at the other the cord and the mouth above it.
    `size` is half its breadth and its height."""
    along, around = 20, 18
    s, t = np.meshgrid(np.linspace(0, 1, along + 1), np.linspace(0, 2 * pi, around + 1), indexing="ij")
    neck = 0.88
    # How full it is: the seam is broad and flat, the cord pulls it together.
    body = np.clip(s / neck, 0, 1)
    broad = np.where(s < neck, 0.70 + 0.30 * np.sin(pi * body) ** 0.7 - 0.52 * np.clip((body - 0.72) / 0.28, 0, 1) ** 2, 0.18 + 0.22 * (s - neck) / (1 - neck))
    tall = np.where(s < neck, 0.10 + 0.90 * np.sin(pi * np.clip(body * 0.93 + 0.01, 0, 1)) ** 0.55, 0.0)
    tall = np.maximum(tall * (1 - 0.55 * np.clip((body - 0.72) / 0.28, 0, 1) ** 2), 0.18 + 0.20 * np.clip((s - neck) / (1 - neck), 0, 1))
    lump = noise(np.stack([s * 3.4, np.cos(t) * 1.1, np.sin(t) * 1.1], -1).reshape(-1, 3), 60 + seed).reshape(s.shape)
    pull = np.exp(-((s - neck) / 0.17) ** 2)
    folds = np.sin(7 * t + 2.0 * np.sin(t + seed)) * pull
    wide = size[0] * broad * (1 + 0.09 * lump + 0.13 * folds)
    high = size[1] * tall * (1 + 0.09 * lump + 0.13 * folds)
    # It is flat below, where it lies.
    x, y, z = long * (s - 0.5) + 0.03 * lump, high * (np.maximum(np.sin(t), -0.5) + 0.5) / 1.5 + 0.10 * size[1] * np.clip((s - 0.7) / 0.3, 0, 1), wide * np.cos(t)
    x[:, -1], y[:, -1], z[:, -1] = x[:, 0], y[:, 0], z[:, 0]
    p = np.stack([at[0] + x * cos(turn) - z * sin(turn), at[1] + y, at[2] + x * sin(turn) + z * cos(turn)], -1)
    over = np.concatenate([p[:, -2:-1], p, p[:, 1:2]], 1)
    n = np.cross(np.gradient(p, axis=0), (over[:, 2:] - over[:, :-2]) / 2)
    middle = p[:, :-1].mean(1, keepdims=True)
    n = n * np.where((n * (p - middle)).sum(-1, keepdims=True) < 0, -1, 1)
    n = n / np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-9)
    shade = tone * (0.86 + 0.14 * np.clip(n[..., 1], -1, 1)) * (1 + 0.16 * lump + 0.30 * folds)
    first = len(m.p)
    for i in range(along + 1):
        for k in range(around + 1):
            m.p.append(p[i, k])
            m.n.append(n[i, k])
            m.uv.append(vec(k * 0.09, i * long / along) / m.tile + 0.31 * seed)
            m.c.append(vec(0.74, 0.64, 0.48) * shade[i, k])
    for i in range(along):
        for k in range(around):
            q = [first + (i + a) * (around + 1) + k + b for a, b in ((0, 0), (1, 0), (1, 1), (0, 1))]
            way = np.cross(m.p[q[2]] - m.p[q[0]], m.p[q[3]] - m.p[q[1]]) @ sum(m.n[v] for v in q)
            m.i += [(q[0], q[1], q[2]), (q[0], q[2], q[3])] if way > 0 else [(q[0], q[2], q[1]), (q[0], q[3], q[2])]
    # The seam and the mouth are shut.
    for i, out in ((0, -1), (along, 1)):
        m.brush = vec(0.74, 0.64, 0.48) * tone * 0.45
        ring = [p[i, k] for k in range(around)]
        m.face(ring, vec(cos(turn), 0, sin(turn)) * out, [(0, 0)] * around)


def cart(w):
    """A handcart with full sacks, its shafts to the left, set down out of the way."""
    j, i = w.joiner, w.smith
    x0, x1, half, bed = -0.95, 0.95, 0.44, 0.70
    for z in (-half, half):
        out = 0.10 if z > 0 else -0.10
        # The shafts go on in front of the bed, and the ends of them rest on the ground.
        j.beam(vec(x1, bed, z), vec(x0, bed, z), 0.08, 0.11, OAK * 1.15)
        j.beam(vec(x0 + 0.1, bed, z), vec(x0 - 0.75, bed - 0.10, z * 0.8), 0.07, 0.08, OAK * 1.15)
        for x in np.linspace(x0 + 0.08, x1 - 0.05, 9):
            j.beam(vec(x, bed, z), vec(x, bed + 0.46, z + out), 0.045, 0.05, OAK * 1.2)
        j.beam(vec(x0, bed + 0.46, z + out), vec(x1 + 0.03, bed + 0.46, z + out), 0.06, 0.07, OAK * 1.2)
    for x in np.linspace(x0 + 0.1, x1 - 0.1, 8):
        j.beam(vec(x, bed + 0.07, -half - 0.03), vec(x, bed + 0.07, half + 0.03), 0.225, 0.03, OAK)
    j.beam(vec(x0 + 0.05, bed, -0.02), vec(x0 + 0.05, 0.02, 0.0), 0.07, 0.07, OAK)
    axle = vec(0.18, 0.52, 0)
    j.beam(axle - vec(0, 0, half + 0.10), axle + vec(0, 0, half + 0.10), 0.1, 0.1, OAK)
    for z in (-half - 0.14, half + 0.14):
        n, r = 16, 0.51
        on = lambda t, q=r: vec(axle[0] + q * cos(t), axle[1] + q * sin(t), z)
        for k in range(n):
            t, u = 2 * pi * k / n, 2 * pi * (k + 1.05) / n
            j.beam(on(t), on(u), 0.07, 0.085, OAK * 1.1, up=unit(on((t + u) / 2) - vec(axle[0], axle[1], z)))
            if k % 2 == 0:
                j.beam(on(t, 0.05), on(t, 0.47), 0.035, 0.05, OAK * 1.15, up=vec(0, 0, 1))
        j.round(vec(axle[0], axle[1], z - 0.09), vec(axle[0], axle[1], z + 0.09), 0.085, n=10, base=OAK)
        i.round(vec(axle[0], axle[1], z - 0.11), vec(axle[0], axle[1], z + 0.11), 0.03, n=8, base=RUST)
    # Two sacks side by side, and one thrown across them.
    lie = bed + 0.085
    sack(w.cloth, vec(0.02, lie, -0.22), 1.52, (0.235, 0.33), 0.03, 0.92, 1)
    sack(w.cloth, vec(-0.06, lie, 0.23), 1.46, (0.225, 0.31), pi - 0.04, 1.0, 2)
    sack(w.cloth, vec(0.08, lie + 0.255, 0.02), 1.34, (0.265, 0.33), 0.16, 1.06, 3)
    w.box((x0 - 0.05, x1 + 0.05), (-half - 0.2, half + 0.2), (DEEP, 1.45))
    w.box((x0 - 0.75, x0 - 0.05), (-half, half), (DEEP, 0.78))


def weather(name, a):
    """Rain, soot and hands, painted into the corners of the stone and the plaster."""
    p, n, c = a["p"].astype(float), a["n"].astype(float), a["c"].astype(float)
    if name not in ("rough", "cut", "plaster", "lime"):
        return
    up = n[:, 1]
    cloud = noise(p * vec(0.13, 0.11, 0.13), 1)
    light = 1 + 0.19 * cloud + 0.11 * noise(p * 0.40, 2)
    run = noise(p * vec(1.35, 0.055, 1.35), 3) * 0.6 + noise(p * vec(3.4, 0.12, 3.4), 4) * 0.4
    side = np.abs(up) < 0.4
    soot = np.zeros(len(p))
    gate = np.hypot(p[:, 0], p[:, 2] + 8) < 14.5
    # It lies thick round the two slots, and the rain has washed the open walls.
    slot = (np.abs(np.abs(p[:, 0]) - sum(SLOT) / 2) < 0.95) & (p[:, 2] > -1.3)
    much = np.where(slot, 1.0, 0.75)
    for ledge, long in ((EAVES, 4.4), (LEDGE, 3.0), (STEP, 1.5)):
        below = ledge - p[:, 1]
        soot = np.maximum(soot, np.where((below > 0) & (below < long) & side & gate, (1 - below / long) * (0.46 + 1.15 * run) * much, 0))
    light = np.where(side, light + 0.08 * run, light)
    foot = np.where(p[:, 1] < 3.2, (1 - p[:, 1] / (2.9 + 0.8 * cloud)), 0).clip(0, 1)
    light -= 0.20 * foot + 0.26 * np.where(p[:, 1] < 1.7, 1 - p[:, 1] / 1.7, 0).clip(0, 1)
    light = np.where(up > 0.4, light - 0.12 + 0.05 * run, light)
    light = np.where(up < -0.5, light - 0.28, light)
    # Under the old line of the water the gate is darker, as far as the houses beside it. It has no edge.
    gate = side & (np.abs(p[:, 0]) + p[:, 2] < 5.45) & (p[:, 2] > -7)
    wet = ((WATER + 0.20 + 0.25 * run - p[:, 1]) / 0.6).clip(0, 1)
    light = np.where(gate, light * (1 - 0.32 * wet * wet * (3 - 2 * wet)), light)
    light = np.maximum(light - 0.55 * soot.clip(0, 1), 0.20)
    moss = np.where(up > 0.4, 0.08, 0)
    c[:, 0] *= light
    c[:, 1] *= light * (1 + 0.6 * moss - 0.03 * foot)
    c[:, 2] *= light * (1 - moss + 0.06 * soot - 0.09 * foot)
    a["c"] = c.astype(np.float32)


def build():
    """The meshes by material, the runs of corners in them that do not stand with the front, the
    places that things stand on, and the solids with the number of their place."""
    w = Works()
    for part in (gatehouse, roof_of_slate, wheel, boat, left, right, ranges, goods):
        part(w)
    with w.stand(1):
        rear(w)
    meshes = {name: b.arrays() for name, b in w.batches().items()}
    for name, a in meshes.items():
        weather(name, a)
    return meshes, w.runs, w.stands, w.solids


if __name__ == "__main__":
    meshes, runs, stands, solids = build()
    for name, a in meshes.items():
        low = a["p"][a["p"][:, 1] < HEAD_M]
        far = f"below {HEAD_M} m it reaches z {low[:, 2].max():.3f}" if len(low) else ""
        print(f"{name:8} {len(a['p']):7} corners {len(a['i']):7} triangles", far)
    print("triangles", sum(len(a["i"]) for a in meshes.values()), "solids", len(solids), "places", len(stands))
