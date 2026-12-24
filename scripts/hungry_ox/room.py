"""The public room of the Hungry Ox, after lore/inspiration_images/places/the_hungry_ox/the_hungry_ox_001.png.

It lies at the back of the house, for that is where its people are: from the forenoon until two in the morning
some thirty of them stand in the lane behind it, round Bertran and his pot. So the wall between is three open
bays, and a low roof goes on over the lane. The door to the Cut is on the left, with the evening in it. A dark
passage comes in from the door under the painted ox.
"""
from math import cos, pi, sin

import numpy as np

from tools import BLACK, CLAY, FLAG, HEMP, HONEY, IRON, LIME, OAK, PEWTER, SMOKED, STONE, TALLOW, TIMBER, UP, WAX, WORN, unit, vec
from tools import HOUSE as WHOLE

# The room counts from here in the house. It is as wide as before, and ends at the wall to the lane.
INTO = 16.65
HOUSE = WHOLE.on(0, 0, INTO)
# The room within its walls, along the front and into the house, and the height of its boards.
U0, U1, V0, V1, CEIL = 7.0, 19.55, 0.45, 10.9, 3.02
WALL = 0.45
PASSAGE = (9.35, 10.65, 0.0, 2.20)  # From the painted ox.
CUT = (4.85, 6.25, 0.0, 2.25)  # To the Cut, along the eastern side.
HATCH = (12.6, 14.2, 1.02, 1.95)  # To the kitchen.
SIDE_WINDOWS = (7.75,)
# Where the wall to the lane is open. Bertran stands before the first of them.
BAYS = ((13.80, 15.45, 0.0, 2.42), (15.67, 17.32, 0.0, 2.42), (17.54, 19.19, 0.0, 2.42))
# The roof over the lane: along the wall, and as far as the warehouse on the other side.
LANE = (12.2, 20.15)
GIRDERS = (3.5, 7.25)
POSTS = ((16.5, 7.25), (9.9, 7.25), (13.2, 3.5))
HEARTH = 11.6


def across(u):
    """How far it is from the wall to the warehouse over the lane."""
    return 3.719 - (3.719 - 2.492) * (20 - u) / 10


def reveal(k, w, hole, deep=WALL, base=LIME * 0.8, m=None, sill=False):
    """The sides of a hole in a wall."""
    m = m or k.plaster
    x0, x1, y0, y1 = hole
    k.tint(m, base, 0.05)
    for a, b, way in (((x0, y0), (x0, y1), w.x), ((x1, y0), (x1, y1), -w.x), ((x0, y1), (x1, y1), -w.y), *([((x0, y0), (x1, y0), w.y)] if sill else [])):
        m.quad(w.at(*a, -deep), w.at(*b, -deep), w.at(*b, 0), w.at(*a, 0), normal=way)


def wall(k, w, long, holes, posts, boards=(), base=LIME, high=CEIL):
    """Smoked plaster between oak posts, with a rail at the height of a shoulder and boards behind the benches."""
    k.panel(w, long, high, holes, base, z=0.0, step=0.55, grime=1.3)
    # A dark sill at the foot, and the plate under the joists.
    cut = lambda y0, y1: [(a, b) for a, b in spans(long, [h for h in holes if h[2] < y1 and h[3] > y0])]
    for a, b in cut(0, 0.2):
        k.batten(w, (a, 0.09), (b, 0.09), 0.18, TIMBER * 0.6, thick=0.07, cut=1.4)
    for a, b in cut(1.18, 1.3):
        k.batten(w, (a, 1.24), (b, 1.24), 0.12, TIMBER * 0.9, thick=0.06, cut=1.6)
    k.batten(w, (0, high - 0.27), (long, high - 0.27), 0.20, TIMBER * 0.7, thick=0.10, cut=1.6)
    for x in posts:
        k.batten(w, (x, 0), (x, high - 0.17), 0.21, TIMBER * k.r.uniform(0.75, 1.0), thick=0.11, cut=1.1)
    for a, b in boards:
        n = max(1, round((b - a) / 0.22))
        for j in range(n):
            x = a + (b - a) * (j + 0.5) / n
            k.batten(w, (x, 0.16), (x, 1.19), (b - a) / n - 0.008, WORN * k.r.uniform(0.45, 0.7), z=0.0, thick=0.03)


def spans(long, holes):
    out, x = [], 0.0
    for h in sorted(holes):
        if h[0] > x:
            out.append((x, h[0]))
        x = max(x, h[1])
    return out + ([(x, long)] if x < long else [])


def frame(k, w, hole, wide=0.17, base=TIMBER):
    """The timbers round a door or a hatch, proud of the plaster."""
    x0, x1, y0, y1 = hole
    for x in (x0 - wide / 2, x1 + wide / 2):
        k.beam(w.at(x, y0, 0.0), w.at(x, y1 + wide, 0.0), wide, 0.16, base, up=w.z, chip=0.012, cut=1.0)
    k.beam(w.at(x0 - wide * 1.4, y1 + wide / 2, 0.01), w.at(x1 + wide * 1.4, y1 + wide / 2, 0.01), 0.18, wide * 1.15, base * 0.95, chip=0.014, cut=1.0)


def door(k, w, hole, open_to=100.0, side=1, base=WORN * 0.42, deep=0.0):
    """A leaf of old boards on two straps, folded back into the room."""
    x0, x1, y0, y1 = hole
    wide = x1 - x0 - 0.03
    x = x1 if side > 0 else x0
    h = w.on(x, 0, deep, turn=side * open_to)
    s = -side
    n = 6
    for j in range(n):
        a, b = wide * j / n, wide * (j + 1) / n
        a, b = (s * a, s * b) if s > 0 else (s * b, s * a)
        k.plain(k.oak, h, (a + 0.004, b - 0.004), (y0 + 0.02 + k.r.uniform(0, 0.02), y1 - k.r.uniform(0.02, 0.05)), (-0.025, 0.025), base * k.r.uniform(0.75, 1.2), grain=1)
    for y in (0.35, 1.15, 1.9):
        k.beam(h.at(s * 0.02, y, 0.05), h.at(s * (wide - 0.04), y, 0.05), 0.05, 0.14, base * 0.9, chip=0.008)
        k.beam(h.at(s * 0.0, y, 0.082), h.at(s * wide * 0.8, y, 0.082), 0.012, 0.05, IRON, chip=0, m=k.iron, ends=False)


def shell(k):
    f = HOUSE
    front, back = f.on(U0, 0, V0), f.on(U1, 0, V1, turn=180)
    side, far = f.on(U1, 0, V0, turn=-90), f.on(U0, 0, V1, turn=90)
    wide, deep = U1 - U0, V1 - V0
    move = lambda h, d: (h[0] - d, h[1] - d, h[2], h[3])
    flip = lambda h: (U1 - h[1], U1 - h[0], h[2], h[3])
    pane = lambda s: (s - 0.39, s + 0.39, 1.50, 2.52)
    holes_front = [move(PASSAGE, U0), move(HATCH, U0)]
    wall(k, front, wide, holes_front, (0.1, 2.12, 3.88, 5.35, 7.45, 9.4, 11.0, wide - 0.1), boards=((0.0, 2.0), (8.3, wide)))
    frame(k, front, holes_front[0])
    frame(k, front, holes_front[1], 0.13)
    holes_side = [move(CUT, V0), *(move(pane(s), V0) for s in SIDE_WINDOWS)]
    wall(k, side, deep, holes_side, (0.1, 1.5, 3.05, 4.22, 6.02, 6.55, 8.15, 9.3, deep - 0.1), boards=((0.0, 3.0), (8.2, deep)))
    frame(k, side, holes_side[0], 0.2)
    bays = [flip(b) for b in BAYS]
    wall(k, back, wide, [*bays, (U1 - HEARTH - 1.32, U1 - HEARTH + 1.32, 0.0, 1.62)], (9.95, 11.2, wide - 0.1), base=LIME * 0.9)
    k.beam(back.at(0.0, 2.56, -0.22), back.at(6.1, 2.56, -0.22), 0.44, 0.28, TIMBER * 0.85, chip=0.03, cut=1.3)
    for u in (13.69, 15.56, 17.43, 19.30):
        k.beam(f.at(u, 0.12, V1 + 0.22), f.at(u, 2.44, V1 + 0.22), 0.22, 0.30, TIMBER * 0.95, up=f.z, chip=0.025, cut=0.8)
        k.block(f, (u - 0.16, u + 0.16), (-0.02, 0.14), (V1 + 0.03, V1 + 0.41), FLAG * 1.4, 0.02)
        k.solid(f, (u - 0.13, u + 0.13), (V1 + 0.05, V1 + 0.40), (0, 2.5))
        for s in (-1, 1):
            if 13.7 < u + s < 19.3:
                k.knee(f.at(u + s * 0.1, 1.80, V1 + 0.2), f.at(u + s * 0.62, 2.44, V1 + 0.2), TIMBER * 0.85, 0.12, 0.14, bow=0.08, parts=4)
    wall(k, far, deep, (), (0.1, 1.6, 3.1, 4.2, 5.7, 7.6, 9.0, deep - 0.1), boards=((0.0, deep),), base=LIME * 0.85)
    holes_back = holes_front
    for w, hs in ((front, holes_front), (side, holes_side)):
        for n, h in enumerate(hs):
            reveal(k, w, h, sill=n > 0)
            if n > 0 and w is side:
                k.window(w, *h, deep=0.30, base=TIMBER * 0.9)
                k.beam(w.at(h[0] - 0.12, h[2] - 0.03, 0.05), w.at(h[1] + 0.12, h[2] - 0.03, 0.05), 0.26, 0.06, WORN * 0.6, chip=0.01)
    # The boards overhead, the joists into the house, and two girders along the front on their posts.
    for j in range(48):
        v0, v1 = (V0 + deep * (j + e) / 48 for e in (0, 1))
        k.tint(k.oak, TIMBER * 0.42, 0.25)
        k.oak.shift = k.r.uniform(0, 1, 2)
        k.oak.quad(f.at(U0, CEIL, v0 + 0.004), f.at(U1, CEIL, v0 + 0.004), f.at(U1, CEIL, v1 - 0.004), f.at(U0, CEIL, v1 - 0.004), normal=-UP, long=0)
    k.tint(k.oak, BLACK * 0.1, 0.0)
    k.oak.quad(f.at(U0 - 0.2, CEIL + 0.02, V0 - 0.2), f.at(U1 + 0.2, CEIL + 0.02, V0 - 0.2), f.at(U1 + 0.2, CEIL + 0.02, V1 + 0.4), f.at(U0 - 0.2, CEIL + 0.02, V1 + 0.4), normal=-UP)
    for u in np.arange(U0 + 0.35, U1 - 0.1, 0.62):
        ends = (V0 - 0.1, 9.45 if abs(u - HEARTH + 0.6) < 1.2 else V1 + 0.1)
        k.beam(f.at(u, CEIL - 0.085, ends[0]), f.at(u + k.r.uniform(-0.03, 0.03), CEIL - 0.085, ends[1]), 0.135, 0.17, TIMBER * 0.62, chip=0, cut=1.7, ends=False)
    for v in GIRDERS:
        k.beam(f.at(U0 - 0.1, CEIL - 0.32, v), f.at(U1 + 0.1, CEIL - 0.32, v), 0.31, 0.32, TIMBER * 0.72, chip=0.03, cut=1.5, ends=False)
        for u, s in ((U0, 1), (U1, -1)):
            k.batten(far if s > 0 else side, ((V1 - v) if s > 0 else (v - V0), 0), ((V1 - v) if s > 0 else (v - V0), CEIL - 0.45), 0.27, TIMBER * 0.85, thick=0.18, cut=1.0)
            k.knee(f.at(u + s * 0.16, 1.72, v), f.at(u + s * 0.98, CEIL - 0.46, v), TIMBER * 0.8, 0.17, 0.2, bow=0.12, parts=4)
    for n, (u, v) in enumerate(POSTS):
        post(k, f.on(u, 0, v), n)


def post(k, f, n):
    """An old mast that bears a girder, on its stone, polished by backs up to the shoulder."""
    k.block(f, (-0.23, 0.23), (-0.02, 0.16), (-0.23, 0.23), FLAG * 1.5, 0.03)
    r = k.r
    rings = [(0.155, 0.16), (0.150, 0.9), (0.146, 1.5), (0.142, 2.02), (0.165, 2.04), (0.175, 2.09), (0.150, 2.13), (0.150, 2.24), (0.19, 2.27), (0.21, 2.36), (0.21, CEIL - 0.47)]
    k.tint(k.oak, WORN * (0.80 if n == 0 else 0.6), 0.05)
    k.lathe(k.oak, f, rings, 14)
    k.beam(f.at(-0.62, CEIL - 0.53, 0), f.at(0.62, CEIL - 0.53, 0), 0.24, 0.13, TIMBER * 0.8, chip=0.02)
    for s in (-1, 1):
        k.knee(f.at(s * 0.13, 1.88, 0), f.at(s * 0.86, CEIL - 0.6, 0), TIMBER * 0.85, 0.13, 0.15, bow=0.10, parts=4)
    k.drum(f, 0.17, (0, 2.5))
    if n == 0:
        # A line made fast to it by somebody who could not leave a post alone.
        for t in range(5):
            a = [f.at(0.165 * cos(q), 1.50 + 0.035 * t + 0.035 * q / (2 * pi), 0.165 * sin(q)) for q in np.linspace(0, 2 * pi, 11)]
            for p, q in zip(a, a[1:]):
                k.pole(p, q, 0.016, HEMP * 0.8, k.rope_batch, 5, 1.0, ends=False)
        k.rope([f.at(0.17, 1.62, 0.02), f.at(0.24, 1.2, 0.05), f.at(0.19, 0.86, 0.10)], 0.014, HEMP * 0.8)


def hearth(k):
    """A breast of stones with an old ship's timber across it. The chimney of the house stands over it."""
    f = HOUSE.on(HEARTH, 0, 0)
    r = k.r
    z0, z1 = 9.42, 11.12  # The face of the breast, and the back of the fire.
    k.flags(f, (-1.75, 1.75), (8.7, z0 + 0.12), 0.0, 0.5, FLAG * 0.8)
    for s in (-1, 1):
        y = 0.0
        while y < 1.62:
            h = min(r.uniform(0.22, 0.36), 1.62 - y)
            split = r.uniform(0.35, 0.65)
            a, b = sorted((s * 1.32, s * 1.86))
            for x0, x1 in (((a, b),) if r.random() < 0.45 else ((a, a + (b - a) * split), (a + (b - a) * split, b))):
                k.block(f, (x0, x1), (y, y + h - 0.004), (z0 + r.uniform(-0.02, 0.02), V1 + 0.05), STONE * vec(0.42, 0.34, 0.26) * r.uniform(0.8, 1.1), 0.03, spread=0.12)
            y += h
        k.solid(f, sorted((s * 1.32, s * 1.86)), (z0, V1), (0, 2.4))
        # The cheek of the fire, black.
        k.tint(k.stone, STONE * 0.10, 0.1)
        k.stone.quad(f.at(s * 1.32, 0, z0), f.at(s * 1.32, 1.62, z0), f.at(s * 1.18, 1.62, z1), f.at(s * 1.18, 0, z1), normal=f.x * -s)
    k.tint(k.stone, STONE * 0.13, 0.1)
    k.stone.quad(f.at(-1.2, 0, z1), f.at(1.2, 0, z1), f.at(1.2, 1.9, z1 - 0.2), f.at(-1.2, 1.9, z1 - 0.2), normal=-f.z)
    k.stone.quad(f.at(-1.32, 0.10, z0 + 0.12), f.at(1.32, 0.10, z0 + 0.12), f.at(1.2, 0.10, z1), f.at(-1.2, 0.10, z1), normal=UP)
    k.stone.quad(f.at(-1.32, 0.0, z0 + 0.12), f.at(1.32, 0.0, z0 + 0.12), f.at(1.32, 0.10, z0 + 0.12), f.at(-1.32, 0.10, z0 + 0.12), normal=-f.z)
    k.solid(f, (-1.32, 1.32), (z0 + 0.12, z1), (0, 1.0))
    # The timber, the shelf on it, and the hood up to the boards.
    k.beam(f.at(-2.05, 1.77, z0 + 0.10), f.at(2.05, 1.77, z0 + 0.10), 0.36, 0.30, TIMBER * 0.9, chip=0.035, cut=1.0)
    k.beam(f.at(-2.15, 1.95, z0 + 0.06), f.at(2.15, 1.95, z0 + 0.06), 0.46, 0.055, WORN * 0.7, chip=0.012, cut=1.0)
    k.solid(f, (-1.9, 1.9), (z0 - 0.1, V1), (1.6, CEIL))
    k.tint(k.plaster, SMOKED * 0.9, 0.06)
    a, b, lean = 1.86, 1.0, 10.4 - HEARTH
    lo, hi = 1.98, CEIL
    n = 8
    for j in range(n):
        t0, t1 = j / n, (j + 1) / n
        spot = lambda t, y: f.at((-a + 2 * a * t) * (1 - y) + (lean * 0.6 - b + 2 * b * t) * y, lo + (hi - lo) * y, (z0 + 0.12) * (1 - y) + (z0 + 0.42) * y)
        for y0, y1, tone in ((0, 0.4, 0.8), (0.4, 1.0, 0.5)):
            k.plaster.face([spot(t0, y0), spot(t1, y0), spot(t1, y1), spot(t0, y1)], -f.z, [(t0 * 3.7, -y0), (t1 * 3.7, -y0), (t1 * 3.7, -y1), (t0 * 3.7, -y1)], tones=[1.0 if y0 == 0 else 0.75, 1.0 if y0 == 0 else 0.75, tone, tone])
    for s in (-1, 1):
        k.plaster.quad(f.at(s * a, lo, z0 + 0.12), f.at(lean * 0.6 + s * b, hi, z0 + 0.42), f.at(lean * 0.6 + s * b, hi, V1), f.at(s * a, lo, V1), normal=f.x * s)
    # The fire: logs on two dogs, embers, and flames as tongues of light.
    k.fire(f.on(0, 0.12, 10.22), 1.5, 0.55, 0.14, 46)
    for x0, x1, y, z, rr in ((-0.72, 0.66, 0.26, 10.09, 0.085), (-0.6, 0.74, 0.25, 10.33, 0.095), (-0.55, 0.5, 0.41, 10.21, 0.075)):
        k.pole(f.at(x0, y, z), f.at(x1, y + r.uniform(-0.03, 0.05), z + r.uniform(-0.05, 0.05)), rr, TIMBER * 0.35, k.oak, 9, 0.92)
    for x in (-0.55, 0.55):
        k.pole(f.at(x, 0.10, 9.87), f.at(x, 0.62, 9.87), 0.022, IRON, k.iron, 6, 0.8)
        k.pole(f.at(x, 0.24, 9.87), f.at(x, 0.24, 10.52), 0.018, IRON, k.iron, 5, 1.0)
    for _ in range(30):
        x, z, high = r.uniform(-0.62, 0.62), r.uniform(10.02, 10.42), r.uniform(0.22, 0.72) * (1 - 0.5 * abs(r.uniform(-1, 1)))
        tongue(k, f.on(x, r.uniform(0.28, 0.48), z), r.uniform(0.05, 0.13), high)
    k.light(f.at(0, 0.72, 10.09), 0.30, 5_200_000, True)
    # A crane with a kettle, and what stands about a fire.
    k.pole(f.at(-1.16, 0.1, 9.77), f.at(-1.16, 1.5, 9.77), 0.024, IRON, k.iron, 6, 1.0)
    k.pole(f.at(-1.16, 1.42, 9.77), f.at(0.12, 1.42, 10.02), 0.02, IRON, k.iron, 6, 1.0)
    k.pole(f.at(0.05, 1.42, 10.01), f.at(0.05, 1.12, 10.01), 0.010, IRON, k.iron, 5, 1.0, ends=False)
    k.tint(k.iron, IRON * 0.9, 0.05)
    k.lathe(k.iron, f.on(0.05, 0.80, 10.01), [(0.0, 0.0), (0.15, 0.03), (0.21, 0.13), (0.19, 0.25), (0.205, 0.28), (0.18, 0.27), (0.0, 0.2)], 14)
    pots(k, f)


def tongue(k, f, wide, high):
    """One flame: a bent leaf of light, seen from both sides."""
    m, r = k.glow, k.r
    bend, a = r.uniform(-0.3, 0.3) * high, r.uniform(-0.5, 0.5)
    ts = (0.0, 0.25, 0.6, 1.0)
    ws = (0.5, 1.0, 0.6, 0.0)
    for (s, u), (t, v) in zip(zip(ts, ws), zip(ts[1:], ws[1:])):
        spot = lambda e, w, q: f.at(q * w * wide * cos(a) + bend * e * e, high * e, q * w * wide * sin(a))
        q = [spot(s, u, -1), spot(s, u, 1), spot(t, v, 1), spot(t, v, -1)]
        tone = lambda e: 1.25 - 0.75 * e
        for way in (f.z, -f.z):
            m.brush = vec(1.0, 0.95, 0.9)
            m.face(q, way, [(0, 0)] * 4, tones=[tone(s), tone(s), tone(t), tone(t)])


def pots(k, f):
    r = k.r
    x = -1.95
    kinds = 0
    while x < 1.85:
        w = r.uniform(0.09, 0.17)
        g = f.on(x + w, 1.978, 9.46 + r.uniform(-0.05, 0.04))
        tone = [CLAY * 0.8, vec(0.22, 0.17, 0.11), CLAY * 1.1, vec(0.12, 0.10, 0.085)][int(r.integers(4))]
        if kinds % 3 == 1:
            k.bowl(g, w * 1.05, w * 0.9, tone)
        else:
            k.jug(g, w * 0.92, r.uniform(0.2, 0.34), tone, handle=r.random() < 0.6)
        x += 2 * w + r.uniform(0.02, 0.10)
        kinds += 1


def ring(k, f, r, high, n):
    """An iron hoop on three chains with a tallow candle on every point."""
    m = k.iron
    q = [2 * pi * j / 20 for j in range(21)]
    for y in (0.0, 0.055):
        for a, b in zip(q, q[1:]):
            k.pole(f.at(r * cos(a), y, r * sin(a)), f.at(r * cos(b), y, r * sin(b)), 0.011, IRON, m, 5, 1.0, ends=False)
    for j in range(3):
        a = 2 * pi * j / 3 + 0.3
        steps = 9
        for s in range(steps):
            p, t = s / steps, (s + 0.8) / steps
            k.pole(f.at(r * (1 - p) * cos(a), 0.05 + high * p, r * (1 - p) * sin(a)), f.at(r * (1 - t) * cos(a), 0.05 + high * t, r * (1 - t) * sin(a)), 0.009, IRON, m, 4, 1.0, ends=False)
        k.pole(f.at(-r * cos(a), 0.02, -r * sin(a)), f.at(r * cos(a), 0.02, r * sin(a)), 0.009, IRON, m, 4, 1.0, ends=False)
    k.pole(f.at(0, high + 0.05, 0), f.at(0, high + 0.4, 0), 0.010, IRON, m, 5, 1.0, ends=False)
    for j in range(n):
        a = 2 * pi * j / n + 0.1
        g = f.on(r * cos(a), 0.05, r * sin(a))
        k.tint(m, IRON, 0.05)
        k.lathe(m, g, [(0.012, -0.02), (0.05, 0.012), (0.052, 0.02), (0.0, 0.014)], 9)
        tall = k.r.uniform(0.06, 0.15)
        k.candle(g.on(0, 0.012, 0), 0.02, tall, lit=True, base=TALLOW * 1.1, n=8)
        k.tint(k.wax, TALLOW, 0.05)
        for _ in range(2):
            b = k.r.uniform(0, 2 * pi)
            k.pole(g.at(0.045 * cos(b), 0.012, 0.045 * sin(b)), g.at(0.047 * cos(b), -k.r.uniform(0.03, 0.09), 0.047 * sin(b)), 0.006, TALLOW, k.wax, 5, 0.4, ends=False)


def cloak(k, f, wide=0.52, long=1.15, base=vec(0.10, 0.10, 0.12)):
    """A wet cloak on its peg."""
    m, r = k.cloth, k.r
    k.tint(m, base, 0.12)
    turn = r.uniform(0, 6)
    ts = np.linspace(0, 1, 6)
    n = 12
    def spot(i, t):
        a = pi * (i / n - 0.5) * 0.96
        w = wide / 2 * (0.16 + 0.84 * t ** 0.55)
        d = 0.05 + 0.13 * t ** 0.6 + 0.028 * sin(i * 2.1 + turn) * t
        return f.at(w * sin(a) + 0.02 * sin(turn + 4 * t), -long * t * (1 - 0.05 * sin(i * 1.3 + turn)), d * cos(a) * 1.0 + 0.02)
    for i in range(n):
        for s, t in zip(ts, ts[1:]):
            q = [spot(i, s), spot(i + 1, s), spot(i + 1, t), spot(i, t)]
            way = np.cross(q[1] - q[0], q[3] - q[0])
            fold = 1 + 0.25 * sin(i * 2.1 + turn)
            m.face(q, way if way @ f.z > 0 else -way, [(i / n * wide * 1.6, s * long), ((i + 1) / n * wide * 1.6, s * long), ((i + 1) / n * wide * 1.6, t * long), (i / n * wide * 1.6, t * long)], tones=[fold, fold, fold * (1 - 0.3 * t), fold * (1 - 0.3 * t)])
    k.pole(f.at(0, 0.02, -0.02), f.at(0, 0.05, 0.10), 0.013, WORN * 0.6, n=6)


def hanging(k, p, kind, long=0.6):
    """What is hung under the joists to be out of the way of rats: eels, onions, a net, a coil of line."""
    r = k.r
    if kind == "eels":
        for j in range(5):
            q = p + vec(0.05 * (j - 2), 0, r.uniform(-0.04, 0.04))
            l = long * r.uniform(0.8, 1.15)
            old = q
            for s in range(1, 5):
                new = q + vec(0.012 * sin(s * 1.7 + j), -l * s / 4, 0.012 * cos(s * 1.3 + j))
                k.pole(old, new, 0.019 * (1.05 - 0.14 * s), vec(0.12, 0.055, 0.03), k.clay, 7, 0.88, ends=s == 4)
                old = new
    elif kind == "line":
        for j in range(4):
            rr = 0.15 + 0.018 * j
            a = [p + vec(rr * 0.72 * sin(q), -rr * 1.55 * (1 - cos(q)) * 0.5 - 0.02, 0.02 * (j - 1.5)) for q in np.linspace(0, 2 * pi, 15)]
            for s, t in zip(a, a[1:]):
                k.pole(s, t, 0.011, HEMP * 0.62, k.rope_batch, 5, 1.0, ends=False)
    elif kind == "trap":
        f = HOUSE.on()
        f.o = np.array(p, float) - UP * long
        k.tint(k.wicker, vec(0.55, 0.42, 0.30), 0.1)
        k.lathe(k.wicker, f, [(0.0, 0.0), (0.05, 0.02), (0.12, long * 0.35), (0.13, long * 0.62), (0.07, long * 0.92), (0.085, long)], 12)
        k.pole(p, p + UP * 0.12, 0.006, HEMP * 0.6, k.rope_batch, 4, 1.0, ends=False)


def furniture(k):
    f, r = HOUSE, k.r
    wet = ((18.6, 5.4, 1.7), (17.6, 4.6, 1.2), (10.0, 1.0, 1.0))
    k.flags(f, (U0, U1), (V0, 8.7), 0.0, 0.6, FLAG, wet)
    k.flags(f, (U0, HEARTH - 1.75), (8.7, V1), 0.0, 0.6, FLAG * 0.9)
    k.flags(f, (HEARTH + 1.75, U1), (8.7, V1), 0.0, 0.6, FLAG * 0.9)
    k.flags(f.on(U1, 0, 0), (0, WALL + 0.02), (CUT[0], CUT[1]), 0.0, 0.5, FLAG * 0.8, ((0.2, 5.5, 2.0),))
    k.flags(f, (PASSAGE[0], PASSAGE[1]), (0, V0), 0.0, 0.5, FLAG * 0.8)
    k.flags(f, (13.7, U1), (V1, V1 + WALL - 0.02), 0.0, 0.5, FLAG * 0.8)
    for x, z, n in (((U0 + 0.1, U1 - 0.3), (0.7, 8.8), 800), ((14.0, 18.6), (4.9, 7.9), 900), ((15.0, 19.0), (2.6, 5.2), 420)):
        k.rushes(f, x, z, n)
    # The long table in the middle, the one in the corner where one stands, and those along the walls.
    a = f.on(16.1, 0, 6.45, turn=4)
    k.long_table(a, 3.7, 0.86)
    for x, z, t in ((-1.3, -0.72, 0), (-0.55, -0.70, 0), (0.35, -0.74, 0), (1.2, -0.70, 0), (-2.2, 0.05, 0)):
        k.stool(a.on(x, 0, z))
    k.bench(a.on(0.1, 0, 0.72), 3.0)
    b = f.on(16.75, 0, 3.75, turn=16)
    k.long_table(b, 1.75, 0.80, planks=3)
    k.bench(b.on(0, 0, -0.68), 1.6)
    d = f.on(8.3, 0, 5.2, turn=90)
    k.long_table(d, 3.2, 0.78)
    k.bench(d.on(0, 0, -0.62), 3.0)
    for x in (-1.0, 0.1, 1.1):
        k.stool(d.on(x, 0, 0.66))
    e = f.on(12.4, 0, 1.75)
    k.long_table(e, 1.7, 0.74)
    k.bench(e.on(0, 0, -0.62), 1.5)
    ware(k, a, 3.7, 0.86, 3, 7)
    ware(k, d, 3.2, 0.78, 2, 6)
    ware(k, e, 1.7, 0.74, 1, 2)
    # In the corner of the picture: the jug, the mug, the cloth and the candle.
    top = 0.76
    k.jug(b.on(0.18, top, 0.02), 0.095, 0.235, vec(0.36, 0.13, 0.05))
    k.mug(b.on(0.42, top, 0.10), 0.046, 0.12, vec(0.10, 0.075, 0.055))
    k.dip(b.on(-0.52, top, 0.12), 0.12, 0.021)
    rag(k, b.on(-0.12, top + 0.004, 0.16))
    for p, rr, high, n, strong in ((f.on(15.75, 2.02, 5.6), 0.46, 0.40, 7, 1.5), (f.on(9.0, 2.02, 5.0), 0.36, 0.40, 5, 1.0)):
        ring(k, p, rr, high, n)
    # Hooks, gear and cloaks.
    for u, v, kind, long in ((19.0, 6.75, "eels", 0.62), (18.6, 6.95, "eels", 0.5), (19.1, 7.05, "line", 0), (18.2, 7.0, "trap", 0.42), (15.6, 7.3, "trap", 0.55), (15.2, 7.05, "line", 0), (14.2, 7.4, "eels", 0.45), (11.0, 7.3, "line", 0), (8.4, 7.1, "trap", 0.5)):
        k.pole(f.at(u, CEIL - 0.1, v), f.at(u, CEIL - 0.42, v), 0.006, IRON, k.iron, 4, 1.0, ends=False)
        hanging(k, f.at(u, CEIL - 0.42, v), kind, long)
    side = f.on(U1, 0, V0, turn=-90)
    for x, tone in ((8.45, vec(0.10, 0.10, 0.13)), (8.95, vec(0.13, 0.10, 0.075)), (9.6, vec(0.08, 0.095, 0.10)), (10.1, vec(0.15, 0.12, 0.09))):
        cloak(k, side.on(x, 1.92, 0.04), long=r.uniform(1.0, 1.25), base=tone)
    # Quants and oars in the corner by the door to the Cut.
    for j in range(6):
        x, z = 19.3 - 0.10 * j, 0.62 + 0.05 * (j % 3)
        k.pole(f.at(x - 0.35, 0.0, z + 0.28), f.at(x + 0.05, 2.75 + 0.03 * j, z - 0.05), 0.022, WORN * r.uniform(0.45, 0.75), n=7, thin=0.85)
    k.coil(f.on(18.9, 0.0, 1.45), 0.24, 5, 0.028, HEMP * 0.55)
    for x, z in ((18.95, 2.2),):
        k.barrel(f.on(x, 0, z), 0.27, 0.72, WORN * 0.55)
    # Three casks on their stillage beside the hatch, where the ale is drawn.
    for u in (15.05, 15.85, 16.65):
        k.barrel(f.on(u, 0.66, 0.52, pitch=90), 0.32, 0.80, WORN * 0.6, solid=False)
    for z in (0.75, 1.2):
        k.beam(f.at(14.6, 0.30, z), f.at(17.1, 0.30, z), 0.12, 0.14, TIMBER * 0.6, chip=0.01)
    k.solid(f, (14.6, 17.1), (V0, 1.36), (0, 1.0))
    # Bertran's pot, at his back.
    p = f.on(14.55, 0, 10.2)
    for j in range(3):
        a = 2 * pi * j / 3 + 0.5
        k.pole(p.at(0.36 * cos(a), 0, 0.36 * sin(a)), p.at(0.26 * cos(a), 0.5, 0.26 * sin(a)), 0.02, IRON, k.iron, 6, 1.0)
    k.tint(k.iron, IRON * 0.9, 0.05)
    k.lathe(k.iron, p.on(0, 0.34, 0), [(0.0, 0.0), (0.22, 0.03), (0.33, 0.18), (0.31, 0.38), (0.34, 0.42), (0.30, 0.41), (0.28, 0.33)], 16)
    k.tint(k.clay, vec(0.12, 0.075, 0.035), 0.05)
    k.lathe(k.clay, p.on(0, 0.34, 0), [(0.29, 0.33), (0.0, 0.34)], 14)
    k.pole(p.at(0.1, 0.62, 0.0), p.at(0.34, 1.12, -0.1), 0.014, WORN * 0.7, n=6)
    k.fire(p.on(0, 0.0, 0), 0.4, 0.4, 0.08, 14)
    k.light(p.at(0, 0.16, 0), 0.10, 260_000, True)
    k.drum(p, 0.36, (0, 0.78))


def lane(k):
    """The low roof over the lane where they all stand: joists from the wall to the warehouse, boards, and two lanterns."""
    f, r = HOUSE, k.r
    w0 = V1 + WALL
    top = lambda u, t: 2.98 - 0.10 * t
    for j, u in enumerate(np.arange(LANE[0], LANE[1] + 0.01, 0.62)):
        far = across(u) - 0.02
        k.beam(f.at(u, top(u, 0) - 0.09, w0 - 0.35), f.at(u, top(u, 1) - 0.09, w0 + far), 0.13, 0.17, TIMBER * 0.62, chip=0, cut=1.3, ends=False)
    n = 14
    for j in range(n):
        t0, t1 = j / n, (j + 1) / n
        a, b = LANE
        q = [f.at(a, top(a, t0), w0 + t0 * across(a)), f.at(b, top(b, t0), w0 + t0 * across(b)), f.at(b, top(b, t1), w0 + t1 * across(b)), f.at(a, top(a, t1), w0 + t1 * across(a))]
        k.tint(k.oak, TIMBER * 0.45, 0.25)
        k.oak.shift = r.uniform(0, 1, 2)
        k.oak.quad(*q, normal=-UP, long=0)
        k.tint(k.oak, BLACK * 0.8, 0.2)
        k.oak.quad(*(p + UP * 0.05 for p in q), normal=UP, long=0)
    for u in LANE:
        k.beam(f.at(u, 2.90, w0), f.at(u, 2.80, w0 + across(u)), 0.10, 0.26, TIMBER * 0.7, chip=0.015, cut=1.2)
    for u in (15.0, 18.4):
        k.lamp(f.on(u, 2.80, w0 + 1.55), 0.17, strong=0)
        k.light(f.at(u, 2.80 - 0.50, w0 + 1.55), 0.04, 900_000, True)


def ware(k, f, long, deep, dips, mugs):
    """Bowls and mugs where people left them."""
    r, top = k.r, 0.76
    for j in range(dips):
        x = -long / 2 + long * (j + 0.5) / dips + r.uniform(-0.1, 0.1)
        k.dip(f.on(x, top, r.uniform(-0.06, 0.06)), r.uniform(0.06, 0.12), 0.018)
    for j in range(mugs):
        x, s = -long / 2 + long * (j + 0.5) / mugs + r.uniform(-0.08, 0.08), 1 if j % 2 else -1
        z = s * deep * r.uniform(0.22, 0.34)
        k.bowl(f.on(x, top, z), r.uniform(0.09, 0.12), 0.06, CLAY * r.uniform(0.6, 1.0), full=vec(0.10, 0.06, 0.03) if r.random() < 0.6 else None)
        k.mug(f.on(x + 0.17, top, z * 0.8), base=[PEWTER, vec(0.10, 0.075, 0.055), CLAY * 0.8][int(r.integers(3))])


def rag(k, f):
    m = k.cloth
    k.tint(m, vec(0.20, 0.17, 0.14), 0.05)
    n = 7
    spot = lambda i, j: f.at((i / n - 0.5) * 0.36 + 0.02 * sin(j * 2.0), 0.018 + 0.016 * sin(i * 1.9 + j) * cos(j * 1.6), (j / n - 0.5) * 0.26 + 0.015 * sin(i * 1.7))
    for i in range(n):
        for j in range(n):
            q = [spot(i, j), spot(i + 1, j), spot(i + 1, j + 1), spot(i, j + 1)]
            way = np.cross(q[3] - q[0], q[1] - q[0])
            m.face(q, way, [(i / n * 0.4, j / n * 0.3), ((i + 1) / n * 0.4, j / n * 0.3), ((i + 1) / n * 0.4, (j + 1) / n * 0.3), (i / n * 0.4, (j + 1) / n * 0.3)])


def build(k):
    shell(k)
    hearth(k)
    furniture(k)
    f = HOUSE
    lane(k)
    door(k, f.on(U1, 0, V0, turn=-90), (CUT[0] - V0, CUT[1] - V0, 0, CUT[3]), 160, side=-1, deep=0.10)
