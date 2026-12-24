"""The watch-house: the low stone ranges round the foot of the tower, on the rest of its ground."""
import numpy as np

from mason import UP, Frame, arch, noise, vec
from tower import EAST, NORTH, OAK, PALE, SOUTH, STONE, WEST

RUBBLE = (2.15, 2.30, 2.50)
LIME = (0.80, 0.76, 0.70)
TILE = (0.50, 0.55, 0.58)
# The long range by the south: its walls, its eaves and its ridge along X. Its south wall has the door that the
# street net knows, so it stands where the city has it.
LONG = dict(x=(34.9, 55.8), z=(-201.5, -190.25), eaves=10.4, rise=6.2)
# Along its front to the square the covered way from the arch goes on to the tower, on top of this wall.
FRONT, WALK = 37.7, 6.45
# The short one behind the tower, with its gable to the north.
SHORT = dict(x=(46.5, 55.8), z=(-190.25, -177.1), eaves=7.4, rise=6.2)
DOOR = 44.8


def side(x, z, turn):
    """A frame on a wall that begins at a place in the plan and goes to the right as one looks at it."""
    return Frame(x, z, turn)


def build(k):
    k.ledges += [(10.4, 1.1), (7.4, 1.0)]
    long_range(k)
    short_range(k)
    chimneys(k)
    solids(k)


def casement(k, f, u, v, m=None, deep=0.34, lights=2, base=RUBBLE, bars=False, shut=0):
    """A square window: its sides, a frame of stone, dark glass in lead and now and then a shutter."""
    m = m or k.rubble
    (a, b), (c, d) = u, v
    points = [(a - (a + b) / 2, d), (b - (a + b) / 2, d)]
    k.reveal(m, f, (a + b) / 2, points, c, deep, base)
    w = 0.17
    for x0, x1, y0, y1, out in ((a - w, a, c, d, 0.035), (b, b + w, c, d, 0.035), (a - w - 0.05, b + w + 0.05, d, d + 0.24, 0.05), (a - w - 0.07, b + w + 0.07, c - 0.17, c, 0.11)):
        k.brick(f, (x0, x1), (y0, y1), (-0.02, out), np.array(PALE) * k.r.uniform(0.72, 0.9))
    g = f.on(z=-deep + 0.02)
    k.tint(k.glass, (1, 1, 1), 0)
    k.glass.face([g.at(x, y, 0) for x, y in ((a, c), (b, c), (b, d), (a, d))], f.z, [(0, 0), (1, 0), (1, 1), (0, 1)])
    for i in range(1, lights):
        x = a + (b - a) * i / lights
        k.beam(g.at(x, c, 0.09), g.at(x, d, 0.09), 0.10, 0.14, np.array(STONE) * 0.8, up=f.z, chip=0.02, m=k.stone, ends=False)
    n = max(2, round((d - c) / 0.24))
    for i in range(1, n):
        y = c + (d - c) * i / n
        k.beam(g.at(a, y, 0.02), g.at(b, y, 0.02), 0.034, 0.015, (0.6, 0.6, 0.6), up=f.z, chip=0, m=k.iron, ends=False)
    if bars:
        for x in np.arange(a + 0.13, b - 0.05, 0.17):
            k.pole(f.at(x, c, -0.10), f.at(x, d, -0.10), 0.020, (0.8, 0.75, 0.7), m=k.iron, n=4, thin=1.0, ends=False)
    if shut:
        wide = (b - a) / 2
        for s in (-1, 1):
            x = a - w - wide + 0.02 if s < 0 else b + w - 0.02
            for i in range(3):
                k.beam(f.at(x + wide * (i + 0.5) / 3, c, 0.07), f.at(x + wide * (i + 0.5) / 3, d, 0.07), wide / 3 - 0.012, 0.03, np.array(OAK) * k.r.uniform(0.7, 1.0), up=f.z, chip=0)
            for y in (c + 0.2, d - 0.2):
                k.beam(f.at(x, y, 0.10), f.at(x + wide, y, 0.10), 0.09, 0.03, np.array(OAK) * 0.8, chip=0)


def pitch(k, a, b, half, eaves, rise, over=0.45, ends=(0.35, 0.35), base=TILE, seed=0):
    """A tiled roof on a ridge from `a` to `b` in the plan. Old rafters sag, and so does it."""
    a, b = vec(a[0], 0, a[1]), vec(b[0], 0, b[1])
    long = np.linalg.norm(b - a)
    x = (b - a) / long
    a, b = a - x * ends[0], b + x * ends[1]
    long += sum(ends)
    out = np.cross(UP, x)
    slope = rise / half
    run = np.hypot(half + over, slope * (half + over))
    nu, nv = max(2, int(long / 0.9)), 7
    for s in (-1, 1):
        n = out * s * slope + UP
        q = [a + out * s * (half + over) + UP * (eaves - slope * over), b + out * s * (half + over) + UP * (eaves - slope * over), b + UP * (eaves + rise), a + UP * (eaves + rise)]
        uv = [(0, 0), (long, 0), (long, -run), (0, -run)]
        sag = lambda p: 1 + 0.18 * noise(p * 0.45, 31 + seed) - 0.34 * np.clip(noise(p * vec(0.8, 0.5, 0.8), 33 + seed), 0, 1)
        k.grid(k.tile, q, n, (nu, nv), uv, np.array(base), None, sag, 0.07)
        low = [q[0], q[1], q[1] - UP * 0.10 - out * s * 0.02, q[0] - UP * 0.10 - out * s * 0.02]
        k.slab(k.tile, *low, out * s, np.array(base) * 0.55, 3, None)
        # The boards under it, where it goes out over the walls, and the ends of the rafters.
        d = UP * 0.10
        k.slab(k.oak, q[0] - d, q[1] - d, b + out * s * (half - 0.1) + UP * (eaves + slope * 0.1) - d, a + out * s * (half - 0.1) + UP * (eaves + slope * 0.1) - d, -n, np.array(OAK) * 0.4, 3, None)
        for e, way, far in ((a, 1, ends[0]), (b, -1, ends[1])):
            if far > 0.05:
                foot, top = e + out * s * (half + over) + UP * (eaves - slope * over) - d, e + UP * (eaves + rise) - d
                k.slab(k.oak, foot, foot + x * way * (far + 0.4), top + x * way * (far + 0.4), top, -n, np.array(OAK) * 0.4, 3, None)
        for t in np.arange(0.5, long - 0.3, 0.62):
            p = a + x * t + out * s * half + UP * (eaves - 0.14)
            k.beam(p, p + out * s * (over - 0.06) - UP * slope * (over - 0.06), 0.09, 0.12, np.array(OAK) * 0.75, chip=0)
        for e, way in ((a, -1), (b, 1)):
            k.beam(e + out * s * (half + over) + UP * (eaves - slope * over - 0.07) - x * way * 0.05, e + UP * (eaves + rise - 0.07) - x * way * 0.05, 0.05, 0.26, np.array(OAK) * 0.85, chip=0)
    # Ridge tiles.
    m = max(2, int(long / 0.42))
    for i in range(m):
        p, q = a + x * long * i / m, a + x * long * (i + 1) / m
        k.pole(p + UP * (eaves + rise - 0.01), q + UP * (eaves + rise + 0.015), 0.13, np.array(base) * k.r.uniform(0.8, 1.05), m=k.tile, n=6, thin=0.92, ends=True)


def hipped(k, a, b, half, eaves, rise):
    """The roof of the long range: a gable at its far end, and to the square a slope as steep as the sides."""
    run = 4.6
    pitch(k, (a[0] + run, a[1]), b, half, eaves, rise, ends=(0.0, 0.3))
    slope, over = rise / half, 0.45
    low = eaves - slope * over
    long = np.hypot(half + over, slope * (half + over))
    sag = lambda p: 1 + 0.18 * noise(p * 0.45, 31) - 0.34 * np.clip(noise(p * vec(0.8, 0.5, 0.8), 33), 0, 1)
    top = vec(a[0] + run, eaves + rise, a[1])
    for s in (-1, 1):
        foot = vec(a[0] - 0.3, low, a[1] + s * (half + over))
        back = vec(a[0] + run, low, a[1] + s * (half + over))
        n = 7
        for i in range(n):
            q = [foot + (top - foot) * i / n, back + (top - back) * i / n, back + (top - back) * (i + 1) / n, foot + (top - foot) * (i + 1) / n]
            uv = [(v[0] - a[0], -long * t) for v, t in zip(q, (i / n, i / n, (i + 1) / n, (i + 1) / n))]
            k.grid(k.tile, q, vec(0, half + over, s * slope * (half + over)), (max(1, 5 - i), 1), uv, np.array(TILE), None, sag, 0.0)
        k.pole(foot + UP * 0.02, top + UP * 0.02, 0.13, np.array(TILE) * 0.9, m=k.tile, n=6, thin=1.0, ends=False)
    left, right = (vec(a[0] - 0.3, low, a[1] + s * (half + over)) for s in (-1, 1))
    n = 7
    for i in range(n):
        q = [left + (top - left) * i / n, right + (top - right) * i / n, right + (top - right) * (i + 1) / n, left + (top - left) * (i + 1) / n]
        fall = np.hypot(run + 0.3, eaves + rise - low)
        uv = [(v[2] - a[1], -fall * t) for v, t in zip(q, (i / n, i / n, (i + 1) / n, (i + 1) / n))]
        k.grid(k.tile, q, vec(-(eaves + rise - low), run + 0.3, 0), (max(1, 9 - i), 1), uv, np.array(TILE), None, sag, 0.0)


def gable(k, m, f, half, eaves, rise, base, low=None):
    """The triangle of a wall under its roof, in steps so that the weather shows."""
    low = eaves if low is None else low
    n = 6
    for i in range(n):
        y0, y1 = eaves + rise * i / n, eaves + rise * (i + 1) / n
        a, b = half * (1 - i / n), half * (1 - (i + 1) / n)
        k.slab(m, f.at(-a, y0, 0), f.at(a, y0, 0), f.at(b, y1, 0), f.at(-b, y1, 0), f.z, base)


def framing(k, f, half, y0, y1, posts, rise=0.0, tone=0.62):
    """Squared oak in front of a plastered wall. With `rise` it goes up into the gable."""
    oak = np.array(OAK) * tone
    top = lambda x: y1 + (rise * (1 - abs(x) / half) if rise else 0)
    for x in posts:
        k.beam(f.at(x, y0, 0.03), f.at(x, top(x) - 0.12, 0.03), 0.20, 0.10, oak * k.r.uniform(0.85, 1.1), up=f.z, chip=0.008)
    for y in (y0 + 0.11, y1 - 0.11):
        k.beam(f.at(-half, y, 0.045), f.at(half, y, 0.045), 0.22, 0.12, oak, up=f.z, chip=0.008)
    if rise:
        for part in (0.42, 0.72):
            x = half * (1 - part)
            k.beam(f.at(-x, y1 + rise * part, 0.04), f.at(x, y1 + rise * part, 0.04), 0.18, 0.11, oak, up=f.z, chip=0.008)
    for a, b in ((posts[0], posts[1]), (posts[-1], posts[-2])):
        k.beam(f.at(a, y0 + 0.25, 0.028), f.at(b, y1 - 0.25, 0.028), 0.17, 0.09, oak * 0.95, up=f.z, chip=0)


def long_range(k):
    (x0, x1), (z0, z1), eaves, rise = LONG["x"], LONG["z"], LONG["eaves"], LONG["rise"]
    mid, half = (z0 + z1) / 2, (z1 - z0) / 2
    # The front to the square is one high wall of stone, and the covered way goes along the top of it.
    f = side(x0, mid, WEST)
    gate = arch(1.55, 2.2, 1.3, 12)
    windows = [(-4.3, -3.2, 4.3, 5.6), (-0.65, 0.65, 4.3, 5.6), (3.1, 4.2, 4.3, 5.6)]
    # The old gate of the yard, walled up long ago.
    k.wall(k.rubble, f, (-half, half), (-0.3, 4.05), RUBBLE, hole=(-1.2, gate, -0.3))
    k.reveal(k.rubble, f, -1.2, gate, -0.3, 0.32, RUBBLE, floor=False)
    k.voussoirs(f, -1.2, gate, 0.42, 0.05, np.array(PALE) * 0.82, jambs=0.0)
    g = f.on(z=-0.32)
    k.wall(k.rubble, g, (-2.75, 0.35), (-0.3, 3.5), np.array(RUBBLE) * 0.86, holes=[(-1.75, -0.65, 1.5, 2.2)])
    casement(k, g, (-1.75, -0.65), (1.5, 2.2), deep=0.3, lights=1, bars=True, base=np.array(RUBBLE) * 0.86)
    k.wall(k.rubble, f, (-half, half), (4.05, WALK), RUBBLE, holes=windows)
    for w in windows:
        casement(k, f, w[:2], w[2:], bars=w[0] < -2)
    # Behind the way the house goes up another storey.
    k.wall(k.lime, side(FRONT, mid, WEST), (-half, half), (WALK, eaves), np.array(LIME) * 0.6, step=1.0)
    # The long walls. The door is where the street net has it.
    f = side((x0 + x1) / 2, z0, SOUTH)
    c = (x0 + x1) / 2
    span = (x1 - x0) / 2
    # The leaf, its frame and the step are the city's own (`home_doors`), in a hole of this size.
    d, w = c - DOOR, 0.675
    k.wall(k.rubble, f, (d - 1.2, d + 1.2), (-0.3, 3.4), RUBBLE, holes=[(d - w, d + w, -0.3, 2.5)])
    for s in (-1, 1):
        y, i = 0.12, 0
        while y < 2.5:
            high = min(2.56, y + k.r.uniform(0.32, 0.5))
            a, b = sorted((s * (w + 0.07), s * (w + (0.50 if i % 2 else 0.34))))
            k.brick(f, (d + a, d + b), (y, high - 0.012), (-0.02, 0.05), np.array(PALE) * k.r.uniform(0.75, 0.95))
            y, i = high, i + 1
    k.brick(f, (d - w - 0.45, d + w + 0.45), (2.62, 3.05), (-0.02, 0.07), np.array(PALE) * 0.85)
    small = [(-8.6, -7.8, 1.6, 2.4), (-5.2, -4.4, 1.6, 2.4), (6.6, 7.4, 1.6, 2.4)]
    k.wall(k.rubble, f, (-span, d - 1.2), (-0.3, 3.4), RUBBLE, holes=[w for w in small if w[1] < d - 1.2])
    k.wall(k.rubble, f, (d + 1.2, span), (-0.3, 3.4), RUBBLE, holes=[w for w in small if w[0] > d + 1.2])
    tall = [(x - 0.55, x + 0.55, 4.3, 5.6) for x in (-8.0, -4.2, 0.2, 4.4)]
    top = [(x - 0.5, x + 0.5, 7.9, 9.1) for x in (-8.2, -3.0, 2.6)]
    k.wall(k.rubble, f, (-span, span), (3.4, WALK), RUBBLE, holes=tall)
    # Over the wall the end of the covered way is open to the south, where the arch comes in.
    k.wall(k.rubble, f, (-span, c - FRONT), (WALK, eaves), RUBBLE, holes=top)
    for w in small:
        casement(k, f, w[:2], w[2:], bars=True, lights=1)
    for w in tall + top:
        casement(k, f, w[:2], w[2:])
    # To the north it shows only beyond the tower and over the short range.
    f = side(c, z1, NORTH)
    k.wall(k.rubble, f, (46.5 - c, span), (6.0, eaves), RUBBLE)
    k.wall(k.rubble, f, (-span, 46.6 - c), (10.0, eaves), RUBBLE)
    # The gable to the east, all of stone.
    f = side(x1, mid, EAST)
    back = [(-3.6, -2.5, 4.4, 5.8), (2.4, 3.5, 4.4, 5.8), (-0.55, 0.55, 7.9, 9.3)]
    k.wall(k.rubble, f, (-half, half), (-0.3, eaves), RUBBLE, holes=back)
    gable(k, k.rubble, f, half, eaves, rise, RUBBLE)
    for w in back:
        casement(k, f, w[:2], w[2:])
    hipped(k, (FRONT, mid), (x1, mid), half, eaves, rise)


def short_range(k):
    (x0, x1), (z0, z1), eaves, rise = SHORT["x"], SHORT["z"], SHORT["eaves"], SHORT["rise"]
    mid, half = (x0 + x1) / 2, (x1 - x0) / 2
    f = side(mid, z1, NORTH)
    low = 3.7
    below = [(-2.9, -2.0, 1.5, 2.6), (1.6, 2.5, 1.5, 2.6)]
    k.wall(k.rubble, f, (-half, half), (-0.3, low), RUBBLE, holes=below)
    for w in below:
        casement(k, f, w[:2], w[2:], bars=True, lights=1)
    upper = f.on(z=0.30)
    lights = [(-2.9, -1.7, 4.9, 6.2), (1.3, 2.5, 4.9, 6.2), (-0.55, 0.55, 8.6, 9.8)]
    lime = np.array(LIME) * (0.86, 0.84, 0.80)
    k.wall(k.lime, upper, (-half, half), (low + 0.1, eaves), lime, holes=lights[:2], step=0.5)
    gable(k, k.lime, upper, half, eaves, rise, lime)
    for w in lights[:2]:
        casement(k, upper, w[:2], w[2:], m=k.lime, deep=0.2, base=lime, shut=1)
    k.slab(k.oak, upper.at(-0.55, 8.6, 0.05), upper.at(0.55, 8.6, 0.05), upper.at(0.55, 9.8, 0.05), upper.at(-0.55, 9.8, 0.05), f.z, np.array(OAK) * 0.35, 3, None)
    framing(k, upper, half, low, eaves, [-4.5, -3.2, -1.2, 0.8, 3.0, 4.5], rise)
    k.slab(k.oak, f.at(-half, low, 0), f.at(half, low, 0), f.at(half, low, 0.32), f.at(-half, low, 0.32), -UP, np.array(OAK) * 0.45, 3, None)
    for x in np.arange(-half + 0.3, half, 0.7):
        k.beam(f.at(x, low - 0.08, -0.2), f.at(x, low - 0.08, 0.40), 0.16, 0.19, np.array(OAK) * 0.7)
    f = side(x1, (z0 + z1) / 2, EAST)
    span = (z1 - z0) / 2
    holes = [(-4.6, -3.6, 1.5, 2.6), (2.6, 3.6, 1.5, 2.6), (-3.2, -2.0, 4.7, 5.9), (2.0, 3.2, 4.7, 5.9)]
    k.wall(k.rubble, f, (-span, span), (-0.3, eaves), RUBBLE, holes=holes)
    for w in holes:
        casement(k, f, w[:2], w[2:], bars=w[2] < 3, lights=1 if w[2] < 3 else 2)
    pitch(k, (mid, z1), (mid, z0), half, eaves, rise, ends=(0.72, 0.0), base=np.array(TILE) * (0.92, 0.98, 1.02), seed=4)


CHIMNEYS = [(44.0, -197.6, 18.4), (52.6, -194.4, 19.2), (53.2, -183.2, 14.6)]


def chimneys(k):
    for x, z, top in CHIMNEYS:
        f = Frame(x, z)
        low = 8.0
        for turn in (WEST, NORTH, EAST, SOUTH):
            g = Frame(x, z, turn)
            wide, away = (0.62, 0.46) if turn in (NORTH, SOUTH) else (0.46, 0.62)
            k.wall(k.rubble, g.on(z=away), (-wide, wide), (low, top), RUBBLE)
        box = [(x - 0.62, z - 0.46), (x - 0.62, z + 0.46), (x + 0.62, z + 0.46), (x + 0.62, z - 0.46)]
        k.band(box, top - 0.35, [(0, 0), (0.12, 0.1), (0.12, 0.35), (0, 0.35)], np.array(PALE) * 0.8)
        k.brick(f, (-0.62, 0.62), (top - 0.02, top), (-0.46, 0.46), np.array(STONE) * 0.35, skip="lrbfd")
        for s in (-0.27, 0.27):
            k.lathe(k.tile, f.on(x=s), [(0.17, top - 0.02), (0.14, top + 0.5), (0.16, top + 0.55), (0.10, top + 0.55), (0.10, top + 0.1)], 9)


def solids(k):
    def box(x0, x1, z0, z1, y0, y1):
        k.solids.append(([vec(x0, z0), vec(x1, z0), vec(x1, z1), vec(x0, z1)], y0, y1))

    (x0, x1), (z0, z1), eaves, rise = LONG["x"], LONG["z"], LONG["eaves"], LONG["rise"]
    box(x0, x1, z0, z1, 0, WALK)
    box(FRONT, x1, z0, z1, WALK, eaves)
    mid, half = (z0 + z1) / 2, (z1 - z0) / 2
    for i in range(4):
        w = half * (1 - (i + 0.35) / 4)
        box(FRONT + 4.6 * (i + 0.35) / 4, x1, mid - w, mid + w, eaves + rise * i / 4, eaves + rise * (i + 1) / 4)
    (x0, x1), (z0, z1), eaves, rise = SHORT["x"], SHORT["z"], SHORT["eaves"], SHORT["rise"]
    box(x0, x1, z0, z1, 0, eaves)
    mid, half = (x0 + x1) / 2, (x1 - x0) / 2
    for i in range(4):
        w = half * (1 - (i + 0.35) / 4)
        box(mid - w, mid + w, z0, z1, eaves + rise * i / 4, eaves + rise * (i + 1) / 4)
    for x, z, top in CHIMNEYS:
        box(x - 0.62, x + 0.62, z - 0.46, z + 0.46, 8, top)
