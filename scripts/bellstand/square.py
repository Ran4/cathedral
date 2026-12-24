"""What stands on the square itself: the great arch with the covered way on it, the platform of the crier
and the wall where the edicts are posted."""
from math import atan2, cos, degrees, pi, sin, sqrt

import numpy as np

import porch
from mason import UP, Frame, noise, unit, vec
from tower import OAK, PALE, STONE, WEST
from watch import FRONT, RUBBLE, TILE, WALK, gable, pitch

# The corner of the watch-house and the corner of the house over the road (omb_i0217). The way goes from one to
# the other, and nothing of it comes down into the street.
FROM, TO = (34.9, -201.5), (27.57, -212.06)
BREADTH = 2.9
SPRING, RISE = 3.6, 2.1
DECK, HEAD, EAVES = WALK, 8.75, 9.2


# Where the block that the city has for the tower is open: between the buttresses, before the watch-house
# and before its gable to the north. `OPEN` in `src/city/bell_square.rs` has the same.
OPEN = [(33.8, -190.25, 35.3, -176.5), (33.8, -201.5, 34.9, -190.25), (46.5, -177.1, 55.8, -176.5)]


def flags(k):
    """Worn flags there. The street stops at the block, and in the city that climbs the soil lies a metre down."""
    for x0, z0, x1, z1 in OPEN:
        k.plain(k.stone, Frame(), (x0 + 0.01, x1), (-0.3, -0.025), (z0, z1 - 0.01), np.array(STONE) * 0.60, skip="d", spread=0)
        long = z1 - z0 > x1 - x0
        a, end = (z0, z1) if long else (x0, x1)
        while a < end - 0.01:
            b = min(end, a + k.r.uniform(0.55, 1.05))
            b = end if end - b < 0.35 else b
            c, d = (x0, x1) if long else (z0, z1)
            cut = [c, c + (d - c) * k.r.uniform(0.38, 0.62), d] if d - c > 0.8 else [c, d]
            for c0, c1 in zip(cut, cut[1:]):
                # Nothing comes in front of the buttresses.
                u, v = (a + 0.012, b - 0.012), (c0 + 0.012, c1 - 0.012)
                # From far away broken edges would be a row of bright dots.
                k.plain(k.stone, Frame(), v if long else u, (-0.2, -0.008 + k.r.uniform(-0.006, 0.006)), u if long else v, np.array(STONE) * k.r.uniform(1.0, 1.3), skip="d", spread=0)
            a = b


def newel(k):
    """The rail of the watch, on the landing 8.71 m up, ends at X 33.80 (`walking_levels`), and the corner of the
    tower stands further in. A pier of its stone fills the gap."""
    f = Frame(34.1, -176.42, 0)
    k.brick(f, (-0.36, 0.34), (8.16, 8.40), (-0.12, 0.10), np.array(STONE) * 0.86, skip="")
    for y0, y1, tone in ((8.40, 9.02, 0.92), (9.02, 9.52, 1.0), (9.52, 9.94, 0.9)):
        k.brick(f, (-0.31, 0.31), (y0, y1 - 0.01), (-0.10, 0.09), np.array(STONE) * tone, skip="")
    k.brick(f, (-0.36, 0.34), (9.94, 10.08), (-0.13, 0.13), np.array(PALE) * 0.95, skip="")
    k.solids.append(([vec(33.79, -176.5), vec(34.41, -176.5), vec(34.41, -176.33), vec(33.79, -176.33)], 8.16, 10.08))


def build(k):
    way(k)
    platform(k)
    posted(k)
    for work in GALLERIES:
        gallery(k, **work)
    flags(k)
    newel(k)
    porch.build(k, sheet)


# Galleries of oak on the houses, as the left side of the picture has them: the wall they hang on, by two corners
# of the plan with the house at the right hand, from where to where along it, and the floor.
GALLERIES = [
    dict(a=(11.34, -216.45), b=(27.57, -212.06), span=(0.8, 13.6), y=5.75, deep=1.45, bays=6, out=0.40),
    dict(a=(-0.36, -199.01), b=(6.70, -212.36), span=(2.0, 13.4), y=6.55, deep=1.35, bays=5, out=0.02),
    dict(a=(-0.63, -155.40), b=(-6.33, -170.22), span=(2.0, 13.8), y=5.9, deep=1.35, bays=5, out=0.40),
    dict(a=(-10.95, -177.44), b=(-16.52, -191.93), span=(1.6, 13.4), y=5.0, deep=1.35, bays=5, out=0.40),
]


def gallery(k, a, b, span, y, deep, bays, out, roof=True):
    """A gallery on brackets along the wall of a house. `out` is how far the wall itself leans over its corner."""
    a, b = vec(a[0], 0, a[1]), vec(b[0], 0, b[1])
    d = unit(b - a)
    f = Frame(*(a + d * (span[0] + span[1]) / 2)[[0, 2]], degrees(atan2(-d[2], d[0])))
    f = f.on(z=out)
    half = (span[1] - span[0]) / 2
    oak = np.array(OAK) * k.r.uniform(0.55, 0.8)
    step = 2 * half / bays
    head = y + 2.25
    # The brackets and the floor.
    for i in range(bays + 1):
        x = -half + i * step
        k.beam(f.at(x, y - 0.12, -0.3), f.at(x, y - 0.12, deep + 0.16), 0.17, 0.22, oak)
        p = [(-0.02, y - 1.35), (0.18, y - 0.80), (0.55, y - 0.42), (deep - 0.05, y - 0.22)]
        for u, v in zip(p, p[1:]):
            k.beam(f.at(x, u[1], u[0]), f.at(x, v[1], v[0]), 0.15, 0.16, oak * 0.95, chip=0.006)
        k.beam(f.at(x, y, deep), f.at(x, head, deep), 0.17, 0.17, oak * k.r.uniform(0.9, 1.1), up=f.z)
    k.slab(k.oak, f.at(-half - 0.1, y - 0.02, 0), f.at(half + 0.1, y - 0.02, 0), f.at(half + 0.1, y - 0.02, deep + 0.1), f.at(-half - 0.1, y - 0.02, deep + 0.1), -UP, oak * 0.5, 2, None)
    k.slab(k.oak, f.at(-half - 0.1, y + 0.04, 0), f.at(half + 0.1, y + 0.04, 0), f.at(half + 0.1, y + 0.04, deep + 0.1), f.at(-half - 0.1, y + 0.04, deep + 0.1), UP, oak * 0.9, 2, None)
    k.beam(f.at(-half - 0.1, y + 0.02, deep + 0.05), f.at(half + 0.1, y + 0.02, deep + 0.05), 0.12, 0.20, oak)
    k.beam(f.at(-half - 0.1, y + 1.02, deep + 0.02), f.at(half + 0.1, y + 1.02, deep + 0.02), 0.17, 0.11, oak * 1.15)
    k.beam(f.at(-half - 0.1, head + 0.08, deep), f.at(half + 0.1, head + 0.08, deep), 0.18, 0.2, oak)
    # A breast of boards, and low arches between the posts.
    count = int(2 * half / 0.2)
    for i in range(count):
        x = -half + (i + 0.5) * 2 * half / count
        k.beam(f.at(x, y + 0.1, deep + 0.04), f.at(x, y + 0.98, deep + 0.04), 0.188, 0.03, oak * k.r.uniform(0.7, 1.2), up=f.z, chip=0)
    for x in (-half, half):
        for z in np.arange(0.12, deep, 0.2):
            k.beam(f.at(x, y + 0.1, z), f.at(x, y + 0.98, z), 0.03, 0.188, oak * k.r.uniform(0.7, 1.1), up=f.z, chip=0)
        k.beam(f.at(x, y + 1.02, 0), f.at(x, y + 1.02, deep), 0.12, 0.1, oak)
        k.beam(f.at(x, head + 0.08, 0), f.at(x, head + 0.08, deep), 0.15, 0.18, oak)
    for i in range(bays):
        c = -half + (i + 0.5) * step
        for e in (-1, 1):
            p = [(c + e * step / 2, head - 0.72), (c + e * (step / 2 - 0.16), head - 0.30), (c + e * step / 4, head - 0.06), (c, head)]
            for u, v in zip(p, p[1:]):
                k.beam(f.at(*u, deep), f.at(*v, deep), 0.13, 0.12, oak * 0.95, up=f.z, chip=0.005)
    # The dark behind it, with a door.
    k.slab(k.oak, f.at(-half, y, 0.03), f.at(half, y, 0.03), f.at(half, head, 0.03), f.at(-half, head, 0.03), f.z, oak * 0.42, 1.5, None)
    if roof:
        up = 0.95
        q = [f.at(-half - 0.3, head + 0.06, deep + 0.42), f.at(half + 0.3, head + 0.06, deep + 0.42), f.at(half + 0.3, head + 0.06 + up, 0), f.at(-half - 0.3, head + 0.06 + up, 0)]
        long, run = 2 * half + 0.6, np.hypot(up, deep + 0.42)
        k.grid(k.tile, q, f.way(0, deep + 0.42, up), (int(long / 0.8), 3), [(0, 0), (long, 0), (long, -run), (0, -run)], np.array(TILE) * k.r.uniform(0.8, 1.1), None,
               lambda p: 1 - 0.3 * np.clip(noise(p * 0.7, 41), 0, 1), 0.05)
        k.slab(k.oak, *(v - UP * 0.07 for v in q), f.way(0, -1, 0), oak * 0.45, 2, None)
        k.beam(q[0] - UP * 0.05, q[1] - UP * 0.05, 0.04, 0.13, oak, chip=0)
        for s in (-1, 1):
            k.oak.face([f.at(s * half, head + 0.15, 0), f.at(s * half, head + 0.15, deep), f.at(s * half, head + 0.12 + up, 0)], f.x * s, [(0, 0), (deep, 0), (0, -up)])
    else:
        k.slab(k.oak, f.at(-half - 0.2, head + 0.2, 0), f.at(half + 0.2, head + 0.2, 0), f.at(half + 0.2, head + 0.2, deep + 0.2), f.at(-half - 0.2, head + 0.2, deep + 0.2), UP, oak * 0.7, 2, None)
        k.slab(k.oak, f.at(-half - 0.2, head + 0.14, 0), f.at(half + 0.2, head + 0.14, 0), f.at(half + 0.2, head + 0.14, deep + 0.2), f.at(-half - 0.2, head + 0.14, deep + 0.2), -UP, oak * 0.45, 2, None)
    ring = [f.at(x, 0, z)[[0, 2]] for x, z in ((-half - 0.1, 0), (half + 0.1, 0), (half + 0.1, deep + 0.1), (-half - 0.1, deep + 0.1))]
    k.solids.append((ring, y - 0.24, y + 1.1))
    k.solids.append((ring, head, head + 0.4))


def covered(k, f, half, w, bays, sides, past):
    """A covered way of oak: a breast of boards, posts with bent braces that make arches, and tiles. It lies
    along X of the frame, `half` to each end and `w` to each side, and goes on `past` its ends into the houses."""
    oak = np.array(OAK) * 0.72
    far = half + past
    k.slab(k.oak, f.at(-far, DECK, w), f.at(far, DECK, w), f.at(far, DECK, -w), f.at(-far, DECK, -w), UP, oak * 0.7, 2, None)
    k.slab(k.oak, f.at(-far, HEAD + 0.36, w), f.at(far, HEAD + 0.36, w), f.at(far, HEAD + 0.36, -w), f.at(-far, HEAD + 0.36, -w), -UP, oak * 0.4, 2, None)
    step = 2 * half / bays
    for s in sides:
        g = f.on(z=w) if s > 0 else f.on(z=-w, turn=180)
        k.beam(g.at(-far, DECK + 0.10, 0.02), g.at(far, DECK + 0.10, 0.02), 0.22, 0.24, oak)
        k.beam(g.at(-far, DECK + 0.98, 0.03), g.at(far, DECK + 0.98, 0.03), 0.20, 0.13, oak * 1.1)
        k.beam(g.at(-far, HEAD + 0.24, 0.0), g.at(far, HEAD + 0.24, 0.0), 0.24, 0.26, oak)
        for i in range(bays + 1):
            x = -half + i * step
            k.beam(g.at(x, DECK + 0.2, 0.0), g.at(x, HEAD + 0.15, 0.0), 0.20, 0.20, oak * k.r.uniform(0.9, 1.1), up=g.z)
            for e in (-1, 1):
                if abs(x + e * 0.4) > half + 0.1:
                    continue
                # A brace in three pieces, bent like an arch.
                p = [(x + e * 0.09, HEAD - 0.82), (x + e * 0.22, HEAD - 0.36), (x + e * 0.52, HEAD - 0.02), (x + e * step / 2, HEAD + 0.10)]
                for u, v in zip(p, p[1:]):
                    k.beam(g.at(*u, 0.0), g.at(*v, 0.0), 0.16, 0.14, oak, up=g.z, chip=0.006)
        count = int(2 * half / 0.21)
        for i in range(count):
            x = -half + (i + 0.5) * 2 * half / count
            k.beam(g.at(x, DECK + 0.2, 0.035), g.at(x, DECK + 0.94, 0.035), 0.195, 0.03, oak * k.r.uniform(0.75, 1.2), up=g.z, chip=0)
    a, b = f.at(-far, 0, 0), f.at(far, 0, 0)
    pitch(k, (a[0], a[2]), (b[0], b[2]), w, EAVES, 1.6, over=0.42, ends=(0, 0), base=np.array(TILE) * (0.9, 0.86, 0.84), seed=9)


def closed(k, f, w):
    """Boards in the end of a covered way, where its roof stands over that of the house it comes to."""
    k.slab(k.oak, f.at(-w, EAVES - 0.6, 0), f.at(w, EAVES - 0.6, 0), f.at(w, EAVES, 0), f.at(-w, EAVES, 0), f.z, np.array(OAK) * 0.5, 1.5, None)
    gable(k, k.oak, f, w, EAVES, 1.55, np.array(OAK) * 0.5)


def way(k):
    a, b = vec(FROM[0], 0, FROM[1]), vec(TO[0], 0, TO[1])
    long = np.linalg.norm(b - a)
    d = (b - a) / long
    middle = (a + b) / 2
    half, w = long / 2, BREADTH / 2
    turn = degrees(atan2(-d[2], d[0]))
    # Z of this frame looks to the square.
    f = Frame(middle[0], middle[2], turn)
    if f.z[0] > 0:
        f = Frame(middle[0], middle[2], turn + 180)
    n = 26
    open_ = half - 0.35
    curve = [(-open_ * cos(pi * i / n), SPRING + RISE * sin(pi * i / n)) for i in range(n + 1)]
    k.ledges.append((DECK - 0.1, 1.2))
    for s in (1, -1):
        g = f.on(z=w) if s > 0 else f.on(z=-w, turn=180)
        # The wall over the arch goes on into both houses.
        k.wall(k.rubble, g, (-half - 1.5, half + 1.5), (SPRING, DECK - 0.1), np.array(RUBBLE) * 1.05, hole=(0, curve, SPRING))
        k.voussoirs(g, 0, curve, 0.55, 0.06, np.array(PALE) * 0.86)
        # The stones that carry it, out from the corners by steps.
        for e in (-1, 1):
            for i, out in enumerate((0.05, 0.30, 0.62)):
                x0, x1 = sorted((e * (half + 1.2), e * (half + 0.27 - out)))
                k.brick(g, (x0, x1), (SPRING - 0.78 + 0.26 * i, SPRING - 0.52 + 0.26 * i), (-w - 0.01, 0.05), np.array(PALE) * k.r.uniform(0.7, 0.85))
        k.band([(g.at(-half - 1.2, 0, 0)[0], g.at(-half - 1.2, 0, 0)[2]), (g.at(half + 1.2, 0, 0)[0], g.at(half + 1.2, 0, 0)[2])], DECK - 0.14,
               [(0, -0.12), (0.12, 0), (0.12, 0.14), (0, 0.2)], PALE, closed=False)
    # Under the arch.
    for (x0, y0), (x1, y1) in zip(curve, curve[1:]):
        q = [f.at(x0, y0, -w), f.at(x1, y1, -w), f.at(x1, y1, w), f.at(x0, y0, w)]
        k.grid(k.rubble, q, f.way(y1 - y0, -(x1 - x0), 0), (1, 5), [(0, x0), (0, x1), (2 * w, x1), (2 * w, x0)], np.array(RUBBLE) * 0.92, 0.5)
    covered(k, f, half, w, 6, (1, -1), 1.0)
    # Struts from the stone up to the plate.
    for s in (1, -1):
        g = f.on(z=w) if s > 0 else f.on(z=-w, turn=180)
        for x in np.arange(-half + 0.4, half, 2 * half / 6):
            k.beam(g.at(x, DECK - 0.55, 0.05), g.at(x, DECK + 0.05, 0.30), 0.14, 0.14, np.array(OAK) * 0.65)
    far = b if (f.at(half, 0, 0) - b) @ (f.at(half, 0, 0) - b) < 1 else a
    end = f.on(x=half + 1.0, turn=90) if far is b else f.on(x=-half - 1.0, turn=-90)
    closed(k, end, w)
    # It turns at the corner and goes on along the front of the watch-house, to the tower.
    z0, z1 = FROM[1], -190.25
    front = Frame((FROM[0] + FRONT) / 2, (z0 + z1) / 2, WEST)
    covered(k, front, (z1 - z0) / 2, (FRONT - FROM[0]) / 2, 5, (1,), 0.75)
    # A lantern under the crown of the arch, for the road.
    k.lantern(f.on(y=SPRING + RISE + 0.02), 0.3)
    ring = lambda x0, x1, z0, z1: [f.at(x, 0, z)[[0, 2]] for x, z in ((x0, z0), (x1, z0), (x1, z1), (x0, z1))]
    box = lambda x0, x1, lo, hi: k.solids.append(([vec(x0, z0), vec(x1, z0), vec(x1, z1), vec(x0, z1)], lo, hi))
    box(FROM[0] - 0.1, FROM[0] + 0.06, DECK, DECK + 1.15)
    box(FROM[0] - 0.3, FRONT, HEAD + 0.1, EAVES + 0.9)
    cuts = [open_ * s for s in (0, 0.45, 0.7, 0.85, 0.94, 1)] + [half]
    for a0, a1 in zip(cuts, cuts[1:]):
        under = SPRING + RISE * sqrt(max(0, 1 - (a1 / open_) ** 2))
        for e in (-1, 1):
            k.solids.append((ring(*sorted((e * a0, e * a1)), -w, w), under, DECK))
    for e in (-1, 1):
        for i, out in enumerate((0.05, 0.30, 0.62)):
            k.solids.append((ring(*sorted((e * (half + 0.4), e * (half + 0.27 - out))), -w, w), SPRING - 0.78 + 0.26 * i, SPRING))
    for s in (-1, 1):
        z0, z1 = sorted((s * (w - 0.06), s * (w + 0.1)))
        k.solids.append((ring(-half, half, z0, z1), DECK, DECK + 1.15))
    k.solids.append((ring(-half, half, -w - 0.3, w + 0.3), HEAD + 0.1, EAVES + 0.9))


# The platform keeps the place that the city gives it, and its height, for the hen sleeps on a corner of it.
STAGE = dict(x=(10.3, 23.3), z=(-171.0, -163.0), y=0.8)
STAND = dict(x=(16.2, 22.4), z=(-169.9, -164.7), y=1.9)


def deck(k, x, z, y, tone=1.15, wide=0.27):
    oak = np.array(OAK) * tone
    for a in np.arange(x[0], x[1] - 0.02, wide):
        reach = k.r.uniform(-0.03, 0.05, 2)
        b = min(a + wide - 0.012, x[1])
        k.beam(vec((a + b) / 2, y - 0.035 - k.r.uniform(0, 0.006), z[0] - reach[0]), vec((a + b) / 2, y - 0.035 - k.r.uniform(0, 0.006), z[1] + reach[1]), b - a, 0.07, oak * k.r.uniform(0.75, 1.15), chip=0.008, cut=2.0)


def rail(k, a, b, y, tone=1.1, high=1.05):
    a, b = vec(a[0], y, a[1]), vec(b[0], y, b[1])
    oak = np.array(OAK) * tone
    n = max(1, round(np.linalg.norm(b - a) / 1.75))
    for i in range(n + 1):
        p = a + (b - a) * i / n
        k.beam(p - UP * 0.35, p + UP * (high + k.r.uniform(0.06, 0.30)), 0.12, 0.12, oak * k.r.uniform(0.85, 1.1), up=unit(b - a))
    side = np.cross(unit(b - a), UP) * 0.075
    for h in (high, high * 0.52):
        k.beam(a + UP * h + side - unit(b - a) * 0.15, b + UP * (h + k.r.uniform(-0.03, 0.03)) + side + unit(b - a) * 0.15, 0.05, 0.12, oak * k.r.uniform(0.85, 1.1))


def trestle(k, x, z, y0, y1, tone=1.0):
    """Posts and crossed braces under the edge of a deck."""
    oak = np.array(OAK) * tone
    corners = [vec(x[0], 0, z[0]), vec(x[0], 0, z[1]), vec(x[1], 0, z[1]), vec(x[1], 0, z[0])]
    for a, b in zip(corners, corners[1:] + corners[:1]):
        long = np.linalg.norm(b - a)
        n = max(2, round(long / 1.9))
        way = (b - a) / long
        inn = np.cross(UP, way) * 0.10
        for i in range(n):
            p, q = a + (b - a) * i / n + inn * -1, a + (b - a) * (i + 1) / n + inn * -1
            k.beam(p + UP * y0, p + UP * (y1 - 0.07), 0.17, 0.17, oak * k.r.uniform(0.85, 1.15), up=way)
            if y1 - y0 > 0.5 and i % 2 == 0:
                k.beam(p + UP * (y0 + 0.12), q + UP * (y1 - 0.25), 0.06, 0.12, oak * 0.95)
                if y1 - y0 > 0.9:
                    k.beam(q + UP * (y0 + 0.12), p + UP * (y1 - 0.25), 0.06, 0.12, oak * 0.85)
        k.beam(a + UP * (y1 - 0.17), b + UP * (y1 - 0.17), 0.14, 0.2, oak)


def platform(k):
    x, z, y = STAGE["x"], STAGE["z"], STAGE["y"]
    # Steps cut into the side towards the watch-house.
    step = (11.4, 12.9)
    deck(k, (x[0], step[0]), z, y)
    deck(k, step, (z[0] + 0.96, z[1]), y)
    deck(k, (step[1], x[1]), z, y)
    trestle(k, x, z, 0.0, y)
    # The first is lower, for the paving of the city that climbs is 4 cm under the floor of the tower.
    tops = [0.16, 0.373, 0.587]
    for i in range(3):
        k.plain(k.oak, Frame(), step, (0.0, tops[i]), (z[0] + 0.32 * i, z[0] + 0.32 * (i + 1) + 0.02), np.array(OAK) * (1.0 + 0.05 * i), skip="d")
    # What lies under it is dark.
    k.plain(k.oak, Frame(), (x[0] + 0.5, x[1] - 0.5), (0.0, y - 0.10), (z[0] + 1.1, z[1] - 0.5), np.array(OAK) * 0.34, skip="du", spread=0)
    a, b, h = STAND["x"], STAND["z"], STAND["y"]
    deck(k, a, b, h)
    trestle(k, a, b, y, h)
    k.plain(k.oak, Frame(), (a[0] + 0.35, a[1] - 0.35), (y, h - 0.10), (b[0] + 0.35, b[1] - 0.35), np.array(OAK) * 0.36, skip="du", spread=0)
    rise, tread = (h - y) / 6, 0.29
    for i in range(5):
        k.plain(k.oak, Frame(), (a[0] - tread * (5 - i), a[0] - tread * (4 - i) + 0.02), (y, y + rise * (i + 1)), (b[0] + 0.1, b[0] + 1.2), np.array(OAK) * (0.95 + 0.04 * i), skip="d")
    # The crier faces the crowd over an open edge. Behind there is a rail.
    rail(k, (a[1], b[0]), (a[1], b[1]), h)
    rail(k, (a[1], b[1]), (a[0] + 3.4, b[1]), h)
    rail(k, (a[1], b[0]), (a[0], b[0]), h)
    rail(k, (x[1] - 0.1, z[0] + 0.1), (x[1] - 0.1, z[1] - 0.1), y)
    rail(k, (step[1] + 0.2, z[0] + 0.1), (x[1] - 0.1, z[0] + 0.1), y)
    # A post with a lantern, for what is cried after dark, and a chest for the rolls.
    p = Frame(a[1] - 0.25, b[1] - 0.25)
    k.beam(p.at(0, h, 0), p.at(0, h + 2.9, 0), 0.15, 0.15, np.array(OAK) * 0.8, up=p.z)
    k.beam(p.at(0.05, h + 2.7, 0), p.at(-0.75, h + 2.7, 0), 0.09, 0.11, np.array(OAK) * 0.8)
    k.lantern(p.on(x=-0.65, y=h + 2.62), 0.24)
    k.plain(k.oak, Frame(20.9, -169.2, 8), (-0.55, 0.55), (h, h + 0.52), (-0.3, 0.3), np.array(OAK) * 0.7, skip="d")
    k.plain(k.oak, Frame(20.9, -169.2, 8), (-0.58, 0.58), (h + 0.52, h + 0.58), (-0.33, 0.33), np.array(OAK) * 0.85, skip="")
    solid = lambda u, v, lo, hi: k.solids.append(([vec(u[0], v[0]), vec(u[1], v[0]), vec(u[1], v[1]), vec(u[0], v[1])], lo, hi))
    solid((x[0], step[0]), z, 0, y)
    solid((step[1], x[1]), z, 0, y)
    solid(step, (z[0] + 0.96, z[1]), 0, y)
    for i in range(3):
        solid(step, (z[0] + 0.32 * i, z[0] + 0.32 * (i + 1)), 0, tops[i])
    solid(a, b, y, h)
    for i in range(5):
        solid((a[0] - tread * (5 - i), a[0] - tread * (4 - i)), (b[0] + 0.1, b[0] + 1.2), y, y + rise * (i + 1))
    r = 0.07
    solid((a[1] - r, a[1] + r), b, h, h + 1.1)
    solid((a[0] + 3.4, a[1]), (b[1] - r, b[1] + r), h, h + 1.1)
    solid(a, (b[0] - r, b[0] + r), h, h + 1.1)
    solid((x[1] - 0.17, x[1] - 0.03), z, y, y + 1.1)
    solid((step[1] + 0.2, x[1]), (z[0] + 0.03, z[0] + 0.17), y, y + 1.1)
    solid((20.3, 21.5), (-169.55, -168.85), h, h + 0.58)


def sheet(k, f, x, y, w, h, tilt=0.0, layer=0.0, small=False):
    """A posted edict: old paper, a little loose at a corner, with rows that nobody can read from here."""
    r = k.r
    tone = np.array([(1.0, 0.95, 0.84), (0.80, 0.71, 0.56), (0.92, 0.84, 0.68), (0.62, 0.52, 0.39), (0.72, 0.63, 0.49)][r.integers(5)]) * r.uniform(0.82, 1.05)
    k.tint(k.paper, tone, 0)
    c, s = cos(tilt), sin(tilt)
    curl = r.uniform(0.01, 0.07, 4) * (r.random(4) < 0.6) * (0.35 if small else 1)
    nu, nv = (3, 3) if small else (4, 5)
    # Wind and hands have torn the edges, and now and then a corner is gone.
    tear = r.uniform(0, 0.06 if small else 0.035, (nu + 1, nv + 1, 2))
    lost = r.integers(0, 4) if r.random() < 0.35 else -1

    def at(u, v, off=0.0):
        lift = 0.012 + off + curl[0] * max(0, 1 - u * 2.2) * max(0, 1 - v * 2.2) + curl[1] * max(0, u * 2.2 - 1.2) * max(0, 1 - v * 2.2)
        a, b = (u - 0.5) * w, (v - 0.5) * h
        return f.at(x + a * c - b * s, y + a * s + b * c, lift + layer)

    def edge(i, j):
        u, v = i / nu, j / nv
        u += tear[i, j, 0] * ((i == 0) - (i == nu))
        v += tear[i, j, 1] * ((j == 0) - (j == nv))
        return at(u, v)

    for i in range(nu):
        for j in range(nv):
            if lost == (i == nu - 1) + 2 * (j == nv - 1) and i in (0, nu - 1) and j in (0, nv - 1):
                corner = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                outer = [(0, 0), (nu, 0), (0, nv), (nu, nv)][lost]
                k.paper.face([edge(*q) for q in corner if q != outer], f.z, [(0, 0), (1, 0), (1, 1)])
                continue
            # The foot of a sheet is damp, and browner.
            old = k.paper.brush
            k.paper.brush = old * (0.80 + 0.20 * (j + 0.5) / nv) * r.uniform(0.94, 1.04)
            k.paper.quad(edge(i, j), edge(i + 1, j), edge(i + 1, j + 1), edge(i, j + 1), normal=f.z)
            k.paper.brush = old
    ink = np.array((0.16, 0.13, 0.10))
    k.tint(k.paper, tone * 0.30 + ink, 0)
    rows = int(h / (0.034 if small else 0.075))
    for j in range(1, rows):
        v = 1 - (j + 0.4) / (rows + 0.6)
        if j == 2:
            continue
        end = r.uniform(0.6, 0.9) if j in (1, rows - 1) else 0.9
        thick = (0.016 if j > 1 else 0.036) * (0.42 if small else 1)
        for u0, u1 in ((0.1, (0.1 + end) / 2), ((0.1 + end) / 2, end)):
            a, b = at(u0, v, 0.004), at(u1, v, 0.004)
            up = f.y * thick
            if small and r.random() < 0.10:
                continue
            k.paper.quad(a, b, b + up, a + up, normal=f.z)
    if small:
        # Its nail.
        k.tint(k.paper, (0.12, 0.10, 0.09), 0)
        n = at(0.5, 0.94, 0.006)
        k.paper.quad(n - f.x * 0.008, n + f.x * 0.008, n + f.x * 0.008 + f.y * 0.016, n - f.x * 0.008 + f.y * 0.016, normal=f.z)


def posted(k):
    """The west wall of the porch, in rough stone, and what the city has nailed to it."""
    f = Frame(34.45 - 0.05, -170.0, WEST)
    ends = (-6.5, 6.5)
    k.ledges.append((3.95, 0.9))
    hole = porch.along(f, porch.MID)
    k.wall(k.rubble, f, ends, (-0.2, 3.95), np.array(RUBBLE) * 0.92, hole=(hole, porch.ARCH, -0.2), step=0.5)
    k.brick(f, (ends[1] - 0.001, ends[1]), (0, 3.95), (-0.05, 0.0), RUBBLE)
    # Its cap is broken, a stone here and a stone there.
    x = ends[0]
    while x < ends[1] - 0.2:
        w = k.r.uniform(0.35, 0.8)
        if not -4.75 < x < 2.2:
            k.block(f, (x, min(x + w, ends[1]) - 0.01), (3.95, 3.95 + k.r.uniform(0.06, 0.38)), (-0.62, 0.05), (0.8, 0.76, 0.70), m=k.fine)
        x += w
    # In three heaps, each new one over the old.
    heaps = [(-0.75, 2.25, 9, 0.75), (-2.7, 2.2, 10, 1.05), (-4.7, 2.1, 7, 0.95), (6.0, 2.1, 2, 0.05)]
    for middle, up, many, wide in heaps:
        for i in range(many):
            w, h = (k.r.uniform(0.62, 0.95), k.r.uniform(0.85, 1.30)) if i % 3 else (k.r.uniform(0.42, 0.6), k.r.uniform(0.5, 0.75))
            x = np.clip(middle + k.r.uniform(-wide, wide), ends[0] + 0.6, ends[1] - 0.55)
            y = np.clip(up + k.r.uniform(-0.75, 0.75), 0.35 + h / 2, 3.75 - h / 2)
            sheet(k, f, x, y, w, h, k.r.uniform(-0.10, 0.10), 0.006 * i)
    # And two on the tower, where the crier has done with them.
    g = Frame(33.8, -183.375, WEST)
    for x, y, w, h in ((3.1, 1.95, 0.8, 1.1), (-3.1, 2.05, 0.75, 1.05), (3.05, 3.05, 0.6, 0.75)):
        sheet(k, g, x, y, w, h, k.r.uniform(-0.08, 0.08))
