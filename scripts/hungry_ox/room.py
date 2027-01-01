"""The public room of the Hungry Ox, after lore/inspiration_images/places/the_hungry_ox/the_hungry_ox_001.png.

It lies at the back of the house, for that is where its people are: from the forenoon until two in the morning
some thirty of them stand in the lane behind it, round Bertran and his pot. So the wall between is open in three
bays with the fire among them, and a low roof goes on over the lane. The door to the Cut is on the left, with the
evening in it. A dark passage comes in from the door under the painted ox.

The picture was measured as a room: one stands 4.3 m from the wall with the door, the fire is 3.3 m from that wall,
and the girders are two metres apart.
"""
from math import cos, pi, sin

import numpy as np

from rooms import plan
from tools import BLACK, CLAY, FLAG, HEMP, HONEY, IRON, LIME, OAK, PEWTER, SMOKED, STONE, TALLOW, TIMBER, UP, WAX, WORN, unit, vec
from tools import HOUSE as WHOLE

# The room counts from here in the house, along the front and into it. Then its walls, and the height of its boards.
INTO = 16.65
HOUSE = WHOLE.on(0, 0, INTO)
U0, U1, V0, V1, CEIL = 8.9, 19.55, 1.6, 10.9, 3.10
WALL = 0.45
PASSAGE = (9.35, 10.65, 0.0, 2.20)  # From the painted ox.
HALL = (9.06, 10.92)  # How wide the way in from there is. Beside it are the rooms painted behind the windows.
PALE = vec(0.42, 0.41, 0.39)
CUT = (4.90, 6.30, 0.0, 2.32)  # To the Cut, along the eastern side.
# The ways to the new rooms (`rooms/plan.py`), which lie a step over the floors here.
STEP = plan.STEP


def way(key, along=lambda a: a, back=0.0):
    """The hole of a door in the plan of the new rooms, as (from, to, foot, head) over the floor here. `along` says where a
    place along that wall lies in its frame, and `back` is taken from what the plan says first."""
    door = plan.DOORS[key]
    a, b = sorted(along(x - back) for x in door.along)
    return a, b, STEP + plan.SILLS.get(key, 0.0), STEP + door.high


HATCH, KITCHEN = way("hatch"), way("kitchen")
DANCE = tuple(way(key, back=INTO) for key in ("dance_south", "dance_north"))
SIDE_WINDOWS = (8.35, 10.05)
# Where the wall to the lane is open. Bertran stands before the second of them, and the fire is after it.
BAYS = ((11.50, 13.10, 0.0, 2.42), (13.32, 14.92, 0.0, 2.42), (17.86, 19.24, 0.0, 2.42))
HEARTH = 16.4
# The roof over the lane: along the wall, and as far as the warehouse on the other side.
LANE = (10.6, 20.15)
GIRDERS = (2.1, 4.1, 6.1, 8.1)
POSTS = ((17.65, 8.1), (12.3, 8.1), (12.3, 4.1))


def across(u):
    """How far it is from the wall to the warehouse over the lane."""
    return 3.719 - (3.719 - 2.492) * (20 - u) / 10


def reveal(k, w, hole, deep=WALL, base=LIME * 0.8, m=None, sill=False):
    """The sides of a hole in a wall. At this end they lie a hair behind the timbers round it, which end in the same
    planes."""
    m = m or k.plaster
    x0, x1, y0, y1 = hole
    e = 0.002
    here = lambda x, y: w.at(x - e if x == x0 else x + e, y + e if y == y1 else y - e * sill, 0)
    y0 -= 0 if sill else 0.03  # Into the floor.
    k.tint(m, base, 0.05)
    for a, b, way in (((x0, y0), (x0, y1), w.x), ((x1, y0), (x1, y1), -w.x), ((x0, y1), (x1, y1), -w.y), *([((x0, y0), (x1, y0), w.y)] if sill else [])):
        m.quad(w.at(*a, -deep), w.at(*b, -deep), here(*b), here(*a), normal=way)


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
            half, z = (b - a) / n / 2 - 0.005, 0.030 + k.r.uniform(-0.004, 0.004)
            k.tint(k.oak, WORN * k.r.uniform(0.45, 0.7), 0.14)
            k.oak.shift = k.r.uniform(0, 1, 2)
            k.oak.quad(w.at(x - half, 0.16, z), w.at(x + half, 0.16, z), w.at(x + half, 1.19, z), w.at(x - half, 1.19, z), normal=w.z, long=1)
        k.tint(k.oak, BLACK * 0.25, 0.0)
        k.oak.quad(w.at(a, 0.16, 0.012), w.at(b, 0.16, 0.012), w.at(b, 1.19, 0.012), w.at(a, 1.19, 0.012), normal=w.z, long=1)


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


def doorway(k, w, key, hole, wide=0.15, base=TIMBER):
    """A way to one of the new rooms: its sides as far as the leaf, or halfway if nothing hangs in it, a frame, and a sill of
    oak that one steps over, worn hollow in the middle."""
    door = plan.DOORS[key]
    x0, x1, lo, hi = hole
    deep = door.line[2] - door.line[1]
    deep = deep - 0.02 if door.leaf else deep / 2
    shelf = key in plan.SILLS
    reveal(k, w, hole, deep=deep, sill=shelf)
    frame(k, w, (x0, x1, lo if shelf else 0.0, hi), wide, base)
    if shelf:
        return
    k.beam(w.at(x0, 0.045, -0.04), w.at(x1, 0.045, -0.04), 0.20, 0.145, WORN * 0.62, chip=0.014, cut=0.45)
    if deep > 0.16:
        k.beam(w.at(x0, lo - 0.015, 0.06 - deep / 2), w.at(x1, lo - 0.015, 0.06 - deep / 2), deep - 0.12, 0.03, WORN * 0.8, chip=0, cut=0.45, ends=False)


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
    if open_to:
        k.solid(h, sorted((0, s * wide)), (-0.03, 0.09), (y0, y1))


def shell(k):
    f, r = HOUSE, k.r
    front, back = f.on(U0, 0, V0), f.on(U1, 0, V1, turn=180)
    side, far = f.on(U1, 0, V0, turn=-90), f.on(U0, 0, V1, turn=90)
    wide, deep = U1 - U0, V1 - V0
    move = lambda h, d: (h[0] - d, h[1] - d, h[2], h[3])
    flip = lambda h: (U1 - h[1], U1 - h[0], h[2], h[3])
    pane = lambda s: (s - 0.38, s + 0.38, 1.48, 2.33)
    holes_front = [move(PASSAGE, U0), move(HATCH, U0), move(KITCHEN, U0)]
    wall(k, front, wide, holes_front, (0.1, 2.1, 2.62, 4.65, 7.7, 9.2, wide - 0.1), boards=((4.8, holes_front[2][0] - 0.15), (holes_front[2][1] + 0.15, wide)))
    frame(k, front, holes_front[0])
    doorway(k, front, "hatch", holes_front[1], 0.13)
    doorway(k, front, "kitchen", holes_front[2], 0.15, vec(0.045, 0.16, 0.15) * 2.2)
    holes_side = [move(CUT, V0), *(move(pane(s), V0) for s in SIDE_WINDOWS)]
    wall(k, side, deep, holes_side, (0.1, 1.2, 2.5, 5.55, 7.6, deep - 0.1), boards=((0.0, 2.6), (4.95, deep)))
    frame(k, side, holes_side[0], 0.24)
    # From the post of the door to the second joist.
    k.knee(side.at(4.82, 1.95, 0.06), side.at(4.82, CEIL - 0.13, 1.15), TIMBER * 0.8, 0.18, 0.2, bow=0.14, parts=4)
    bays = [flip(b) for b in BAYS]
    wall(k, back, wide, [*bays, (U1 - HEARTH - 0.95, U1 - HEARTH + 0.95, 0.0, 2.02)], (8.15, 9.3, wide - 0.1), base=LIME * 0.9)
    for a, b in ((11.2, 15.05), (17.7, U1)):
        k.beam(f.at(a, 2.56, V1 + 0.205), f.at(b, 2.56, V1 + 0.205), 0.44, 0.28, TIMBER * 0.85, chip=0.03, cut=1.0)
    for u in (11.39, 13.21, 15.03, 17.75, 19.35):
        k.beam(f.at(u, 0.12, V1 + 0.22), f.at(u, 2.44, V1 + 0.22), 0.21, 0.30, TIMBER * 0.95, up=f.z, chip=0.025, cut=0.8)
        k.block(f, (u - 0.16, u + 0.16), (-0.02, 0.14), (V1 + 0.03, V1 + 0.41), FLAG * 1.4, 0.02)
        k.solid(f, (u - 0.13, u + 0.13), (V1 + 0.05, V1 + 0.40), (0, 2.5))
        for s in (-1, 1):
            if any(a < u + s * 0.4 < b for a, b, *_ in BAYS):
                k.knee(f.at(u + s * 0.1, 1.84, V1 + 0.2), f.at(u + s * 0.56, 2.44, V1 + 0.2), TIMBER * 0.85, 0.12, 0.14, bow=0.08, parts=4)
    # To the dancing floor, on both sides of the long table there.
    turned = lambda h: (V1 - h[1], V1 - h[0], h[2], h[3])
    south, north = (turned(h) for h in DANCE)
    wall(k, far, deep, (south, north), (0.1, 2.8, 4.8, deep - 0.1), boards=((0.0, south[0] - 0.17), (south[1] + 0.17, north[0] - 0.17), (north[1] + 0.17, deep)), base=LIME * 0.85)
    for key, h in zip(("dance_south", "dance_north"), (south, north)):
        doorway(k, far, key, h, 0.17)
        # It carries the joists of the loft and the end of a girder.
        k.beam(far.at(h[0] - 0.24, h[3] + 0.15, -0.03), far.at(h[1] + 0.24, h[3] + 0.15, -0.03), 0.30, 0.30, TIMBER * 0.9, chip=0.03, cut=1.0)
    for w, hs in ((front, holes_front[:1]), (side, holes_side)):
        for n, h in enumerate(hs):
            reveal(k, w, h, sill=n > 0)
            if n > 0 and w is side:
                k.window(w, *h, deep=0.30, base=TIMBER * 0.9, behind=0.004)
                k.beam(w.at(h[0] - 0.12, h[2] - 0.03, 0.05), w.at(h[1] + 0.12, h[2] - 0.03, 0.05), 0.26, 0.06, WORN * 0.6, chip=0.01)
    # The boards overhead, the joists into the house, and the girders over them all on their posts.
    n = 42
    for j in range(n):
        v0, v1 = (V0 + deep * (j + e) / n for e in (0, 1))
        k.tint(k.oak, TIMBER * 0.42, 0.25)
        k.oak.shift = r.uniform(0, 1, 2)
        k.oak.quad(f.at(U0, CEIL, v0 + 0.004), f.at(U1, CEIL, v0 + 0.004), f.at(U1, CEIL, v1 - 0.004), f.at(U0, CEIL, v1 - 0.004), normal=-UP, long=0)
    k.tint(k.oak, BLACK * 0.1, 0.0)
    k.oak.quad(f.at(U0 - 0.2, CEIL + 0.02, V0 - 0.2), f.at(U1 + 0.2, CEIL + 0.02, V0 - 0.2), f.at(U1 + 0.2, CEIL + 0.02, V1 + 0.4), f.at(U0 - 0.2, CEIL + 0.02, V1 + 0.4), normal=-UP)
    for u in np.arange(U0 + 0.35, U1 - 0.1, 0.70):
        end = 9.2 if abs(u - HEARTH) < 1.1 else V1 + 0.1
        k.beam(f.at(u, CEIL - 0.085, V0 - 0.1), f.at(u + r.uniform(-0.03, 0.03), CEIL - 0.085, end), r.uniform(0.15, 0.2), 0.17, TIMBER * 0.62, chip=0, cut=1.6, ends=False)
    low = CEIL - 0.17
    for v in GIRDERS:
        k.beam(f.at(U0 - 0.1, low - 0.135, v), f.at(U1 + 0.1, low - 0.135, v), 0.26, 0.27, TIMBER * 0.72, chip=0.03, cut=1.3, ends=False)
        for u, s in ((U0, 1), (U1, -1)):
            if s < 0 and CUT[0] - 0.3 < v < CUT[1] + 0.2 or s > 0 and any(a - 0.1 < v < b + 0.1 for a, b, *_ in DANCE):
                continue
            k.batten(far if s > 0 else side, ((V1 - v) if s > 0 else (v - V0), 0), ((V1 - v) if s > 0 else (v - V0), low - 0.25), 0.25, TIMBER * 0.85, thick=0.16, cut=1.0)
            k.knee(f.at(u + s * 0.14, 1.95, v), f.at(u + s * 0.80, low - 0.26, v), TIMBER * 0.8, 0.16, 0.18, bow=0.12, parts=4)
    for n, (u, v) in enumerate(POSTS):
        post(k, f.on(u, 0, v), n)


def post(k, f, n):
    """An old mast that bears a girder, on its stone, polished by backs up to the shoulder."""
    k.block(f, (-0.23, 0.23), (-0.02, 0.16), (-0.23, 0.23), FLAG * 1.5, 0.03)
    r = k.r
    rings = [(0.155, 0.16), (0.150, 0.9), (0.146, 1.5), (0.142, 2.02), (0.165, 2.04), (0.175, 2.09), (0.150, 2.13), (0.150, 2.24), (0.19, 2.27), (0.21, 2.36), (0.21, CEIL - 0.42)]
    k.tint(k.oak, WORN * (0.80 if n == 0 else 0.6), 0.05)
    k.lathe(k.oak, f, rings, 14)
    k.beam(f.at(-0.62, CEIL - 0.48, 0), f.at(0.62, CEIL - 0.48, 0), 0.24, 0.13, TIMBER * 0.8, chip=0.02)
    for s in (-1, 1):
        k.knee(f.at(s * 0.13, 1.88, 0), f.at(s * 0.86, CEIL - 0.43, 0), TIMBER * 0.85, 0.13, 0.15, bow=0.10, parts=4)
    k.drum(f, 0.17, (0, 2.5))
    if n == 0:
        # A line made fast to it by somebody who could not leave a post alone.
        for t in range(5):
            a = [f.at(0.165 * cos(q), 1.50 + 0.035 * t + 0.035 * q / (2 * pi), 0.165 * sin(q)) for q in np.linspace(0, 2 * pi, 11)]
            for p, q in zip(a, a[1:]):
                k.pole(p, q, 0.016, HEMP * 0.8, k.rope_batch, 5, 1.0, ends=False)
        k.rope([f.at(0.17, 1.62, 0.02), f.at(0.24, 1.2, 0.05), f.at(0.19, 0.86, 0.10)], 0.014, HEMP * 0.8)


def hearth(k):
    """A breast of stones with an old ship's timber across it. Its flue goes up inside the gable."""
    f = HOUSE.on(HEARTH, 0, 0)
    r = k.r
    z0, z1, foot, top = 9.38, 11.12, 0.28, 1.72  # The face, the back of the fire, its bed, and the head of the opening.
    half, out = 0.95, 1.35
    k.flags(f, (-1.5, 1.5), (8.7, z0 + 0.1), 0.0, 0.5, FLAG * 0.8)
    for s in (-1, 1):
        y = 0.0
        while y < top:
            h = min(r.uniform(0.22, 0.36), top - y)
            split = r.uniform(0.35, 0.65)
            a, b = sorted((s * half, s * out))
            for x0, x1 in (((a, b),) if r.random() < 0.55 else ((a, a + (b - a) * split), (a + (b - a) * split, b))):
                k.block(f, (x0, x1), (y, y + h - 0.004), (z0 + r.uniform(-0.02, 0.02), V1 + 0.05), STONE * vec(0.42, 0.34, 0.26) * r.uniform(0.8, 1.1), 0.03, spread=0.12)
            y += h
        k.solid(f, sorted((s * half, s * out)), (z0, V1), (0, 2.4))
        # The cheek of the fire, black, a hair before the faces of the stones.
        k.tint(k.stone, STONE * 0.06, 0.1)
        k.stone.quad(f.at(s * (half - 0.018), 0, z0 + 0.03), f.at(s * (half - 0.018), top, z0 + 0.03), f.at(s * (half - 0.12), top, z1), f.at(s * (half - 0.12), 0, z1), normal=f.x * -s)
    k.tint(k.stone, STONE * vec(0.11, 0.085, 0.06), 0.1)
    k.stone.quad(f.at(-half, 0, z1), f.at(half, 0, z1), f.at(half, top + 0.3, z1 - 0.25), f.at(-half, top + 0.3, z1 - 0.25), normal=-f.z)
    k.tint(k.stone, STONE * 0.10, 0.1)
    k.stone.quad(f.at(-half, foot, z0 + 0.10), f.at(half, foot, z0 + 0.10), f.at(half, foot, z1), f.at(-half, foot, z1), normal=UP)
    for x0, x1 in ((-half, -0.3), (-0.3, 0.38), (0.38, half)):
        k.block(f, (x0, x1), (0.0, foot + 0.01), (z0 + 0.03, z0 + 0.32), STONE * vec(0.36, 0.29, 0.22), 0.03)
    k.solid(f, (-half, half), (z0 + 0.05, z1), (0, 1.0))
    # The timber, the shelf on it, and the hood up to the boards.
    k.beam(f.at(-1.62, top + 0.14, z0 + 0.10), f.at(1.62, top + 0.14, z0 + 0.10), 0.36, 0.30, TIMBER * 0.9, chip=0.035, cut=0.8)
    k.beam(f.at(-1.72, top + 0.315, z0 + 0.05), f.at(1.72, top + 0.315, z0 + 0.05), 0.48, 0.05, WORN * 0.7, chip=0.012, cut=0.8)
    k.solid(f, (-1.5, 1.5), (z0 - 0.1, V1), (1.7, CEIL))
    k.tint(k.plaster, SMOKED * 1.3, 0.06)
    a, b, lo, hi = 1.38, 0.95, top + 0.34, CEIL
    n = 8
    for j in range(n):
        t0, t1 = j / n, (j + 1) / n
        spot = lambda t, y: f.at((-a + 2 * a * t) * (1 - y) + (-b + 2 * b * t) * y, lo + (hi - lo) * y, (z0 + 0.12) * (1 - y) + (z0 + 0.42) * y)
        for y0, y1, tone in ((0, 0.4, 0.8), (0.4, 1.0, 0.5)):
            k.plaster.face([spot(t0, y0), spot(t1, y0), spot(t1, y1), spot(t0, y1)], -f.z, [(t0 * 2.8, -y0), (t1 * 2.8, -y0), (t1 * 2.8, -y1), (t0 * 2.8, -y1)], tones=[1.0 if y0 == 0 else 0.75, 1.0 if y0 == 0 else 0.75, tone, tone])
    for s in (-1, 1):
        k.plaster.quad(f.at(s * a, lo, V1), f.at(s * a, lo, z0 + 0.12), f.at(s * b, hi, z0 + 0.42), f.at(s * b, hi, V1), normal=f.x * s)
    # The fire: logs on two dogs, embers, and flames as tongues of light.
    mid = 10.30
    k.fire(f.on(0, foot, mid), 1.2, 0.5, 0.12, 40)
    for x0, x1, y, z, rr in ((-0.62, 0.56, 0.15, -0.12, 0.08), (-0.5, 0.62, 0.14, 0.12, 0.09), (-0.45, 0.42, 0.29, 0.0, 0.07)):
        k.pole(f.at(x0, foot + y, mid + z), f.at(x1, foot + y + r.uniform(-0.03, 0.05), mid + z + r.uniform(-0.05, 0.05)), rr, TIMBER * 0.35, k.oak, 9, 0.92)
    for x in (-0.45, 0.45):
        k.pole(f.at(x, foot, mid - 0.34), f.at(x, foot + 0.46, mid - 0.34), 0.020, IRON, k.iron, 6, 0.8)
        k.pole(f.at(x, foot + 0.12, mid - 0.34), f.at(x, foot + 0.12, mid + 0.3), 0.017, IRON, k.iron, 5, 1.0)
    k.fires.append((f.at(0, foot + 0.15, mid), 0.48, 0.74))
    k.blaze(*k.fires[-1])
    k.light(f.at(0, foot + 0.45, mid - 0.14), 0.26, 2_700_000, True)
    # A crane with a kettle on its hook.
    k.pole(f.at(-0.84, foot, z0 + 0.35), f.at(-0.84, top - 0.12, z0 + 0.35), 0.024, IRON, k.iron, 6, 1.0)
    k.pole(f.at(-0.84, top - 0.2, z0 + 0.35), f.at(0.22, top - 0.2, z0 + 0.6), 0.02, IRON, k.iron, 6, 1.0)
    k.pole(f.at(0.15, top - 0.2, z0 + 0.59), f.at(0.15, 1.18, z0 + 0.59), 0.010, IRON, k.iron, 5, 1.0, ends=False)
    k.tint(k.iron, IRON * 0.9, 0.05)
    k.lathe(k.iron, f.on(0.15, 0.88, z0 + 0.59), [(0.0, 0.0), (0.13, 0.03), (0.18, 0.12), (0.16, 0.22), (0.175, 0.25), (0.155, 0.24), (0.0, 0.18)], 14)
    # What hangs and stands about a fire: a pan, a ladle, and a dozen pots.
    k.tint(k.iron, IRON * 3, 0.05)
    k.lathe(k.iron, f.on(-1.17, 1.32, z0 - 0.02, pitch=90), [(0.0, 0.0), (0.12, 0.0), (0.145, 0.035), (0.135, 0.035), (0.11, 0.012), (0.0, 0.012)], 14)
    k.pole(f.at(-1.17, 1.44, z0 - 0.03), f.at(-1.17, 1.72, z0 - 0.03), 0.010, IRON, k.iron, 5, 1.0)
    k.pole(f.at(1.12, 1.68, z0 - 0.03), f.at(1.14, 1.2, z0 - 0.05), 0.009, IRON, k.iron, 5, 1.0)
    x, kinds = -1.55, 0
    while x < 1.42:
        w = r.uniform(0.08, 0.14)
        g = f.on(x + w, top + 0.34, z0 + 0.03 + r.uniform(-0.05, 0.04))
        tone = [CLAY * 0.8, vec(0.22, 0.17, 0.11), CLAY * 1.1, vec(0.12, 0.10, 0.085)][int(r.integers(4))]
        if kinds % 3 == 1:
            k.bowl(g, w * 1.05, w * 0.9, tone)
        else:
            k.jug(g, w * 0.92, r.uniform(0.18, 0.31), tone, handle=r.random() < 0.6)
        x += 2 * w + r.uniform(0.01, 0.07)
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
            # All on one hook.
            old = p + vec(0.012 * (j - 2), 0.004, 0)
            for s in range(1, 5):
                new = q + vec(0.012 * sin(s * 1.7 + j), -l * s / 4, 0.012 * cos(s * 1.3 + j))
                k.pole(old, new, 0.019 * (1.05 - 0.14 * s), vec(0.12, 0.055, 0.03), k.clay, 5, 0.88, ends=s == 4)
                old = new
    elif kind == "line":
        for j in range(3):
            rr = 0.15 + 0.024 * j
            a = [p + vec(rr * 0.72 * sin(q), -rr * 1.55 * (1 - cos(q)) * 0.5 - 0.02, 0.026 * (j - 1)) for q in np.linspace(0, 2 * pi, 12)]
            for s, t in zip(a, a[1:]):
                k.pole(s, t, 0.012, HEMP * 0.62, k.rope_batch, 4, 1.0, ends=False)
        with k.undone():
            # There was a fourth round.
            for _ in range(11):
                k.pole(p, p - UP, 0.011, HEMP, k.rope_batch, 4, 1.0, ends=False)
    elif kind == "trap":
        f = HOUSE.on()
        f.o = np.array(p, float) - UP * long
        k.tint(k.wicker, vec(0.55, 0.42, 0.30), 0.1)
        k.lathe(k.wicker, f, [(0.0, 0.0), (0.05, 0.02), (0.12, long * 0.35), (0.13, long * 0.62), (0.07, long * 0.92), (0.085, long)], 12)
        k.pole(p, p + UP * 0.12, 0.006, HEMP * 0.6, k.rope_batch, 4, 1.0, ends=False)


def furniture(k):
    f, r = HOUSE, k.r
    side, far = f.on(U1, 0, V0, turn=-90), f.on(U0, 0, V1, turn=90)
    wet = ((18.8, 5.6, 1.5), (18.0, 5.2, 1.1), (10.0, 2.0, 0.9))
    k.flags(f, (U0, U1), (V0, 8.7), 0.0, 0.6, FLAG, wet)
    k.flags(f, (U0, HEARTH - 1.5), (8.7, V1), 0.0, 0.6, FLAG * 0.9)
    k.flags(f, (HEARTH + 1.5, U1), (8.7, V1), 0.0, 0.6, FLAG * 0.9)
    k.flags(f.on(U1, 0, 0), (0, WALL + 0.02), (CUT[0], CUT[1]), 0.0, 0.5, FLAG * 0.8, ((0.2, 5.6, 2.0),))
    k.flags(f, (PASSAGE[0], PASSAGE[1]), (V0 - WALL, V0), 0.0, 0.5, FLAG * 0.8)
    for a, b in ((11.3, 15.05), (17.75, U1)):
        k.flags(f, (a, b), (V1, V1 + WALL - 0.02), 0.0, 0.5, FLAG * 0.8)
    for x, z, n in (((U0 + 0.1, U1 - 0.3), (1.9, 8.8), 500), ((14.6, 18.6), (4.9, 8.2), 1900), ((13.8, 17.6), (2.6, 5.2), 700)):
        k.rushes(f, x, z, n)
    # The long table in the middle with the post behind it, the one where one stands, and those to the right.
    a = f.on(16.75, 0, 6.95, turn=2)
    k.long_table(a, 3.0, 1.05, planks=4)
    # A little out of the row, and each to a millimetre where it stood when the streets were baked round them.
    for x, z in ((-1.0733, -0.84), (-0.3562, -0.80), (0.4518, -0.86), (1.1731, -0.80), (1.6202, 0.1)):
        r.uniform()
        k.stool(a.on(x, 0, z))
    k.bench(a.on(-0.15, 0, 0.76), 2.5)
    b = f.on(15.45, 0, 4.42, turn=7)
    k.long_table(b, 1.95, 0.86, planks=3)
    k.stool(b.on(-0.62, 0, -0.76))
    k.stool(b.on(-1.24, 0, 0.14))
    c = f.on(13.3, 0, 6.15, turn=-6)
    k.long_table(c, 1.9, 0.80)
    k.bench(c.on(0, 0, 0.64), 1.8)
    for x in (-0.55, 0.5):
        k.stool(c.on(x, 0, -0.66))
    d = f.on(9.62, 0, 6.9, turn=90)
    k.long_table(d, 2.5, 0.74)
    k.bench(d.on(0, 0, -0.56), 2.4)
    for x in (-0.8, 0.1, 0.9):
        k.stool(d.on(x, 0, 0.62))
    ware(k, a, 3.0, 1.05, 3, 8)
    ware(k, c, 1.9, 0.80, 2, 4)
    ware(k, d, 2.5, 0.74, 2, 5)
    # Nearest to the eye: the jug, the mug, the cloth and the candle in its dish.
    top = 0.76
    k.jug(b.on(0.33, top, 0.02), 0.09, 0.23, vec(0.13, 0.046, 0.02), n=16)
    k.mug(b.on(0.58, top, 0.03), 0.048, 0.135, vec(0.10, 0.075, 0.055))
    k.dip(b.on(-0.34, top, -0.06), 0.12, 0.022)
    rag(k, b.on(0.05, top, -0.43))
    k.bowl(b.on(-0.7, top, 0.22), 0.11, 0.06, CLAY * 0.8, full=vec(0.10, 0.06, 0.03))
    # A bench by the fire for Cobb Hawser, with his bowl.
    k.bench(f.on(14.35, 0, 8.85, turn=12), 1.1, high=0.42)
    k.bowl(f.on(14.1, 0.42, 8.88), 0.10, 0.06, CLAY * 0.7)
    for p, rr, high, n in ((f.on(16.2, 2.20, 6.95), 0.33, 0.40, 6), (f.on(13.2, 2.22, 6.1), 0.30, 0.38, 5)):
        ring(k, p, rr, high, n)
    # Hooks along the wall with the door and round the post: eels and fish from the smokehouse, traps and line. They hang
    # clear of the struts.
    for u, v, kind, long in ((19.15, 6.88, "eels", 0.60), (18.75, 6.76, "eels", 0.48), (19.2, 7.3, "trap", 0.45), (18.7, 7.45, "line", 0), (19.1, 7.75, "eels", 0.5), (18.0, 7.80, "trap", 0.42), (17.15, 8.33, "line", 0), (16.6, 8.0, "trap", 0.5), (15.2, 8.2, "eels", 0.42), (14.7, 8.0, "eels", 0.5), (13.0, 8.33, "line", 0), (11.3, 6.2, "trap", 0.48), (10.4, 4.2, "line", 0), (18.9, 3.76, "line", 0)):
        k.pole(f.at(u, CEIL + 0.01, v), f.at(u, CEIL - 0.44, v), 0.006, IRON, k.iron, 4, 1.0, ends=False)
        hanging(k, f.at(u, CEIL - 0.44, v), kind, long)
    for w, x, tone in ((side, 5.35, vec(0.16, 0.16, 0.20)), (side, 5.85, vec(0.20, 0.155, 0.11)), (far, 3.55, vec(0.13, 0.15, 0.16)), (far, 4.05, vec(0.22, 0.17, 0.12)), (far, 5.35, vec(0.17, 0.12, 0.09)), (far, 4.45, vec(0.14, 0.14, 0.17))):
        cloak(k, w.on(x, 1.92, 0.06), long=r.uniform(1.0, 1.25), base=tone)
    # A dip on a bracket or a sill wherever somebody has to see what they pay with.
    front, back = f.on(U0, 0, V0), f.on(U1, 0, V1, turn=180)
    for w, x, y in ((side, 1.9, 1.62), (side, 7.35, 1.62), (far, 3.05, 1.62), (far, 6.1, 1.62), (front, 3.6, 2.255), (front, 5.3, 1.62), (back, 8.75, 1.65)):
        k.beam(w.at(x, y - 0.015, 0.0), w.at(x, y - 0.015, 0.24), 0.10, 0.025, WORN * 0.6, chip=0)
        k.dip(w.on(x, y, 0.15), r.uniform(0.06, 0.11), 0.018)
    for s in SIDE_WINDOWS:
        for x in (-0.18, 0.16):
            k.dip(side.on(s - V0 + x, 1.48, -0.10), r.uniform(0.05, 0.10), 0.016)
    # Casks on their stillage, and over them the slate with what the crews owe: strokes, month upon month.
    for u in (16.55, 17.35, 18.15):
        k.barrel(f.on(u, 0.66, V0 + 0.07, pitch=90), 0.32, 0.80, WORN * 0.6, solid=False)
        k.pole(f.at(u, 0.52, V0 + 0.86), f.at(u, 0.50, V0 + 0.98), 0.016, WORN, n=6)
    for z in (0.3, 0.72):
        k.beam(f.at(16.1, 0.30, V0 + z), f.at(18.6, 0.30, V0 + z), 0.12, 0.14, TIMBER * 0.6, chip=0.01)
    k.solid(f, (16.1, 18.6), (V0, V0 + 0.88), (0, 1.0))
    slate(k, front.on(8.45, 1.42, 0.10), 1.5, 0.74)
    for j in range(6):
        x, z = 19.28 - 0.09 * j, V0 + 0.14 + 0.04 * (j % 3)
        k.pole(f.at(x - 0.30, 0.0, z + 0.26), f.at(x + 0.04, 2.72 + 0.03 * j, z - 0.03), 0.021, WORN * r.uniform(0.45, 0.75), n=7, thin=0.85)
    k.solid(f, (18.40, U1), (V0, V0 + 0.46), (0, 2.5))
    k.coil(f.on(19.1, 0.0, 3.3), 0.24, 5, 0.028, HEMP * 0.55)
    k.barrel(f.on(19.15, 0, 4.0), 0.26, 0.72, WORN * 0.55)
    # Bertran's pot, at his back.
    p = f.on(14.1, 0, 10.35)
    for j in range(3):
        a = 2 * pi * j / 3 + 0.5
        k.pole(p.at(0.36 * cos(a), 0, 0.36 * sin(a)), p.at(0.26 * cos(a), 0.5, 0.26 * sin(a)), 0.02, IRON, k.iron, 6, 1.0)
    k.tint(k.iron, IRON * 0.9, 0.05)
    k.lathe(k.iron, p.on(0, 0.34, 0), [(0.0, 0.0), (0.22, 0.03), (0.33, 0.18), (0.31, 0.38), (0.34, 0.42), (0.30, 0.41), (0.28, 0.33)], 16)
    k.tint(k.clay, vec(0.12, 0.075, 0.035), 0.05)
    k.lathe(k.clay, p.on(0, 0.34, 0), [(0.29, 0.33), (0.0, 0.34)], 14)
    k.pole(p.at(0.1, 0.62, 0.0), p.at(0.34, 1.12, -0.1), 0.014, WORN * 0.7, n=6)
    k.fire(p, 0.42, 0.42, 0.05, 9)
    k.fires.append((p.at(0, 0.03, 0), 0.17, 0.27))
    k.blaze(*k.fires[-1], t=2.9)
    k.light(p.at(0, 0.16, 0), 0.10, 300_000, True)
    k.drum(p, 0.36, (0, 0.78))


def slate(k, f, wide, high):
    """A slate in its frame. Strokes in fives, in rows: no word and no number."""
    r = k.r
    k.tint(k.stone, vec(0.10, 0.105, 0.115), 0.03)
    k.stone.quad(f.at(-wide / 2, 0, 0), f.at(wide / 2, 0, 0), f.at(wide / 2, high, 0), f.at(-wide / 2, high, 0), normal=f.z)
    for a, b in (((-wide / 2 - 0.03, 0), (wide / 2 + 0.03, 0)), ((-wide / 2 - 0.03, high), (wide / 2 + 0.03, high)), ((-wide / 2, 0), (-wide / 2, high)), ((wide / 2, 0), (wide / 2, high))):
        k.beam(f.at(*a, 0.005), f.at(*b, 0.005), 0.06, 0.04, TIMBER * 0.9, up=f.z, chip=0)
    m = k.straw
    for row in range(7):
        x, y = -wide / 2 + 0.09, high - 0.10 - row * 0.092
        for _ in range(int(r.integers(3, 9))):
            five = int(r.integers(2, 6))
            for j in range(five):
                m.brush = vec(0.55, 0.54, 0.50) * r.uniform(0.6, 1.1)
                a, b = ((x + 0.014 * j, y), (x + 0.014 * j + r.uniform(-0.004, 0.004), y + 0.05)) if j < 4 else ((x - 0.008, y + 0.012), (x + 0.052, y + 0.04))
                w = 0.0035
                m.face([f.at(a[0] - w, a[1], 0.003), f.at(a[0] + w, a[1], 0.003), f.at(b[0] + w, b[1], 0.003), f.at(b[0] - w, b[1], 0.003)], f.z, [(0, 0)] * 4)
            x += 0.115
            if x > wide / 2 - 0.12:
                break


def lane(k):
    """The low roof over the lane where they all stand: joists from the wall to the warehouse, boards, and lanterns."""
    f, r = HOUSE, k.r
    w0 = V1 + WALL
    top = lambda t: 3.02 - 0.10 * t
    for u in np.arange(LANE[0], LANE[1] + 0.01, 0.62):
        k.beam(f.at(u, top(0) - 0.09, w0 - 0.35), f.at(u, top(1) - 0.09, w0 + across(u) - 0.02), 0.13, 0.17, TIMBER * 0.62, chip=0, cut=1.3, ends=False)
    n = 14
    for j in range(n):
        t0, t1 = j / n, (j + 1) / n
        a, b = LANE
        q = [f.at(a, top(t0), w0 + t0 * across(a)), f.at(b, top(t0), w0 + t0 * across(b)), f.at(b, top(t1), w0 + t1 * across(b)), f.at(a, top(t1), w0 + t1 * across(a))]
        k.tint(k.oak, TIMBER * 0.45, 0.25)
        k.oak.shift = r.uniform(0, 1, 2)
        k.oak.quad(*q, normal=-UP, long=0)
        k.tint(k.oak, BLACK * 0.8, 0.2)
        k.oak.quad(*(p + UP * 0.05 for p in q), normal=UP, long=0)
    for u in LANE:
        k.beam(f.at(u, top(0) - 0.08, w0), f.at(u, top(1) - 0.08, w0 + across(u)), 0.10, 0.26, TIMBER * 0.7, chip=0.015, cut=1.2)
    # Between two joists, over the heads of all.
    for u in (12.15, 15.25, 18.35):
        k.lamp(f.on(u, 2.94, w0 + 1.7), 0.14, strong=0)
        k.light(f.at(u, 2.94 - 0.47, w0 + 1.7), 0.04, 1_300_000, True)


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
    """A linen cloth that somebody wiped with and left over the edge of the table, which is the X of the frame. It lies
    in a few soft folds on the board and hangs down in them before it."""
    m = k.cloth
    k.tint(m, vec(0.55, 0.62, 1.05), 0.05)
    n, wide, bend = 13, 0.31, 0.020
    # Along the cloth: how far in from the edge on the board, round it, and how far down.
    rows = [0.34, 0.27, 0.20, 0.13, 0.06, 0.0, -0.035, -0.075, -0.12, -0.165]
    smooth = lambda t: min(1.0, max(0.0, t)) ** 2 * (3 - 2 * min(1.0, max(0.0, t)))

    def spot(i, s):
        t = i / n - 0.5
        folds = 0.5 + 0.5 * sin(2 * pi * (2.3 * t + 0.35 * s) + 0.7) * (0.8 + 0.2 * sin(9 * t))
        down = smooth(-s / 0.09)
        x = wide * t * (1 - 0.13 * down) + 0.10 * s + 0.012 * sin(17 * s + 3 * t)
        if s >= 0:
            # Where it was let go it is a little rucked.
            ruck = 0.016 * smooth((s - 0.10) / 0.14) * (0.5 + 0.5 * sin(26 * s + 5 * t))
            return vec(x, 0.004 + (0.007 + 0.010 * smooth(s / 0.2)) * folds + ruck, s + 0.05 * t * smooth(s / 0.2))
        a = min(pi / 2, -s / bend)
        fall = max(0.0, -s - bend * pi / 2) * (1 + 0.10 * sin(7 * t + 1))
        return vec(x, 0.004 + 0.007 * folds * (1 - down) - bend * (1 - cos(a)) - fall, -bend * sin(a) - 0.004 - 0.026 * folds * down)

    def way(i, s):
        out = unit(np.cross(spot(i, s + 0.004) - spot(i, s - 0.004), spot(i + 0.05, s) - spot(i - 0.05, s)))
        return f.way(*(out if out[1] - out[2] > 0 else -out))

    for s, t in zip(rows, rows[1:]):
        for i in range(n):
            at = [(i, s), (i + 1, s), (i + 1, t), (i, t)]
            q = [spot(*e) for e in at]
            side = np.cross(q[1] - q[0], q[2] - q[0])
            m.face([f.at(*p) for p in q], f.way(*(side if side[1] - side[2] > 0 else -side)), [(p[0], e[1]) for p, e in zip(q, at)], [way(*e) for e in at])


def passage(k, drop):
    """The way in from under the painted ox: low and dark, with benches for those who wait, and the room at the end
    of it. The house stands lower than the lane behind it in the city that climbs, by `drop`, and there four steps go
    up into the room. It is wider than its two doors, so that one does not have to go sideways past a cask."""
    f, r = HOUSE, k.r
    a, b = HALL
    v0, v1, head = -INTO + WALL, V0 - WALL, 2.56
    steps = round(drop / 0.15)
    foot = v1 - 0.25 - 0.30 * steps
    k.flags(f, (a, b), (v0, foot), -drop, 0.55, FLAG * 0.8, ((10.0, v0 + 0.6, 1.3),))
    k.flags(f, PASSAGE[:2], (-INTO + 0.02, v0), -drop, 0.5, FLAG * 0.7)
    for j in range(steps):
        z = foot + 0.30 * j
        k.block(f, (a, b), (-drop - 0.05, -drop + drop / steps * (j + 1)), (z, z + 0.32), FLAG * 0.95, 0.02)
    k.flags(f, (a, b), (foot + 0.30 * steps, v1), 0.0, 0.5, FLAG * 0.8)
    long = v1 - v0
    posts = [0.12, *np.arange(2.3, long - 1.0, 2.3), long - 0.12]
    right, left = f.on(b, -drop, v0, turn=-90), f.on(a, -drop, v1, turn=90)
    store = way("store", lambda v: v - v0, INTO)
    games, brew = (way(key, lambda v: v1 - v, INTO) for key in ("games", "brew"))
    for w, holes, boards in ((right, {"store": store}, ((0.0, store[0] - 0.14), (store[1] + 0.14, 6.0))), (left, {"games": games, "brew": brew}, ((brew[1] + 0.14, long),))):
        wall(k, w, long, holes.values(), posts if w is right else [long - p for p in posts], boards=boards, base=LIME * 0.9, high=head + drop)
        for key, hole in holes.items():
            doorway(k, w, key, hole, 0.14, np.asarray(plan.DOORS[key].paint) * 2.2 + TIMBER * 0.4)
    # The two ends, each with its door.
    for w, up in ((f.on(a, -drop, v0), 0.0), (f.on(b, -drop, v1, turn=180), drop)):
        x0, x1 = (PASSAGE[0] - a, PASSAGE[1] - a) if up == 0 and w.z @ f.z > 0 else (b - PASSAGE[1], b - PASSAGE[0])
        hole = (x0, x1, up, up + (2.28 if w.z @ f.z > 0 else PASSAGE[3]))
        k.panel(w, b - a, head + drop, [hole], LIME * 0.8, z=0.0, step=0.55, grime=1.3)
        # The hole into the room has its sides from there.
        reveal(k, w, hole, deep=WALL if w.z @ f.z > 0 else 0.0)
        frame(k, w, hole, 0.15)
    n = 7
    for j in range(n):
        u0, u1 = (a + (b - a) * (j + e) / n for e in (0, 1))
        k.tint(k.oak, TIMBER * 0.42, 0.25)
        k.oak.shift = r.uniform(0, 1, 2)
        k.oak.quad(f.at(u0 + 0.003, head, v0), f.at(u1 - 0.003, head, v0), f.at(u1 - 0.003, head, v1), f.at(u0 + 0.003, head, v1), normal=-UP, long=1)
    k.tint(k.oak, BLACK * 0.1, 0.0)
    k.oak.quad(f.at(a - 0.1, head + 0.02, v0 - 0.1), f.at(b + 0.1, head + 0.02, v0 - 0.1), f.at(b + 0.1, head + 0.02, v1 + 0.1), f.at(a - 0.1, head + 0.02, v1 + 0.1), normal=-UP)
    for p in posts[1:-1]:
        k.beam(f.at(a, head - 0.10, v0 + p), f.at(b, head - 0.10, v0 + p), 0.22, 0.20, TIMBER * 0.75, chip=0.02, cut=0.8, ends=False)
        for u, s in ((a, 1), (b, -1)):
            k.knee(f.at(u + s * 0.10, head - 0.62, v0 + p), f.at(u + s * 0.52, head - 0.19, v0 + p), TIMBER * 0.8, 0.12, 0.13, bow=0.07, parts=3)
    # What is under the stair, shut, and a dip on its bracket wherever the last one no longer reaches.
    for w, x in ((right, 7.95),):
        hole = (x - 0.42, x + 0.42, 0.0, 1.92)
        frame(k, w, hole, 0.14)
        door(k, w, hole, 0, deep=0.03)
    for w, x in ((right, 5.6), (left, long - 8.7), (right, 12.6), (left, long - 3.4)):
        k.beam(w.at(x, 1.535, 0.0), w.at(x, 1.535, 0.24), 0.10, 0.025, WORN * 0.6, chip=0)
        k.dip(w.on(x, 1.55, 0.15), r.uniform(0.07, 0.11), 0.018)
    # The lantern that says that they are at home.
    k.lamp(f.on(10.0, head - 0.02, v0 + 1.15), 0.15, strong=0)
    k.light(f.at(10.0, head - 0.42, v0 + 1.15), 0.04, 700_000, True)
    for w, x in ((left, long - 2.6), (right, 14.2)):
        k.bench(w.on(x, 0, 0.22), 1.5, high=0.45, deep=0.26)
    for w, x, tone in ((right, 13.7, vec(0.20, 0.155, 0.11)), (left, long - 4.15, vec(0.13, 0.15, 0.16))):
        cloak(k, w.on(x, 1.88, 0.06), long=r.uniform(1.0, 1.2), base=tone)
    k.barrel(f.on(b - 0.30, -drop, v0 + 6.9), 0.25, 0.68, WORN * 0.5)
    door(k, f.on(PASSAGE[0], -drop, v0), (0.0, PASSAGE[1] - PASSAGE[0], 0, 2.26), 96, side=-1, deep=0.03)


def threshold(k, drop, ground):
    """Before the door to the Cut: flags, worn hollow and wet, that hold what is left of the day, and a lantern high on
    the wall. The yard lies a step over the floor in the city that climbs. `ground` tells how high it lies."""
    f, r = HOUSE, k.r
    # From there on the flags of the Cut lie, on a bank of their own.
    far = 21.32
    rows = 12
    for j in range(rows):
        z0, z1 = (3.7 + 4.8 * (j + e) / rows for e in (0, 1))
        cuts = [20.03]
        while cuts[-1] < far - 0.3:
            cuts.append(min(far, cuts[-1] + r.uniform(0.38, 0.95)))
        # Its edge is where the stones ran out.
        if len(cuts) > 3 and r.random() < 0.6:
            cuts.pop()
        for a, b in zip(cuts, cuts[1:]):
            q = [(a + 0.012, z0 + 0.012), (b - 0.012, z0 + 0.012), (b - 0.012, z1 - 0.012), (a + 0.012, z1 - 0.012)]
            k.tint(k.apron, PALE, 0.16)
            k.apron.shift = r.uniform(0, 1, 2)
            low = r.uniform(0.018, 0.030)
            k.apron.quad(*(f.at(u, ground(u, v) + low, v) for u, v in q), normal=UP)
    k.beam(f.at(20.0, 3.22, 7.0), f.at(20.62, 3.22, 7.0), 0.05, 0.06, TIMBER * 0.6, chip=0)
    k.pole(f.at(20.02, 2.92, 7.0), f.at(20.42, 3.2, 7.0), 0.016, IRON, k.iron, 6, 1.0)
    k.lamp(f.on(20.55, 3.19, 7.0), 0.15, strong=0)
    k.light(f.at(20.55, 2.79, 7.0), 0.04, 1_000_000, True)


def by_the_hatch(k):
    """What stands on the board of the hatch, which the cooks push out over it, and what comes in there and by the doors of the
    fires and the lanterns in the rooms behind."""
    f = HOUSE
    u0, u1, sill, _ = HATCH
    deep = WALL / 2
    k.beam(f.at(u0, sill - 0.03, V0 - deep / 2 + 0.07), f.at(u1, sill - 0.03, V0 - deep / 2 + 0.07), deep + 0.16, 0.06, WORN * 0.75, chip=0.012, cut=0.5)
    for u in (u0 + 0.2, u1 - 0.2):
        k.knee(f.at(u, sill - 0.38, V0 + 0.03), f.at(u, sill - 0.06, V0 + 0.13), TIMBER * 0.8, 0.07, 0.09, bow=0.03, parts=3)
    k.bowl(f.on(11.98, sill, V0 - 0.02), 0.13, 0.07, CLAY * 0.9, full=vec(0.10, 0.06, 0.03))
    k.bowl(f.on(12.28, sill, V0 + 0.01), 0.11, 0.06, CLAY * 0.7, full=vec(0.10, 0.06, 0.03))
    k.jug(f.on(13.02, sill, V0 - 0.05), 0.10, 0.27, vec(0.13, 0.046, 0.02))
    k.dip(f.on(12.62, sill, V0 - 0.07), 0.09, 0.02)
    behind = V0 - WALL
    for u, y, v, lumens in ((12.5, 1.9, behind - 1.1, 260_000), (15.26, 1.7, behind - 0.9, 240_000), (U0 - WALL - 1.3, 1.9, sum(DANCE[0][:2]) / 2, 330_000), (U0 - WALL - 1.3, 1.9, sum(DANCE[1][:2]) / 2, 330_000)):
        k.light(f.at(u, y, v), 0.12, lumens, True)


def last_dip(k, drop):
    """One more dip on its bracket, where the way in ends before the room: no other light comes there."""
    w = HOUSE.on(HALL[0], -drop, -1.25, turn=90)
    k.beam(w.at(0, 1.535, 0.0), w.at(0, 1.535, 0.24), 0.10, 0.025, WORN * 0.6, chip=0)
    k.dip(w.on(0, 1.55, 0.15), 0.09, 0.018)


def joints(k, drop):
    """What closes the house where two things meet, so that nobody looks past a post or a stone into the empty house.
    `src/city/hungry_ox/tests.rs` looks for such places."""
    f, r = HOUSE, k.r
    end = V1 + WALL
    # The wall behind the posts of the bays, out to the edges of the holes in its face (HOLES in the same file).
    for u0, u1, _, high in BAYS:
        k.tint(k.oak, TIMBER * 0.55, 0.05)
        for u, s in ((u0, 1), (u1, -1)):
            for z0, z1, e0, e1 in ((V1, V1 + 0.37, 0.012, 0.012), (V1 + 0.37, end, 0.012, 0.0)):
                k.oak.quad(f.at(u - s * e0, -0.03, z0), f.at(u - s * e1, -0.03, z1), f.at(u - s * e1, high + 0.1, z1), f.at(u - s * e0, high + 0.1, z0), normal=f.x * s)
        k.oak.quad(f.at(u0 - 0.02, high + 0.002, V1), f.at(u1 + 0.02, high + 0.002, V1), f.at(u1 + 0.02, high - 0.03, end), f.at(u0 - 0.02, high - 0.03, end), normal=-UP, long=0)
    # The floor beside the hearth, and as far as the face of every wall.
    for a, b in ((HEARTH - 1.5, HEARTH - 1.14), (HEARTH + 1.14, HEARTH + 1.5)):
        k.flags(f, (a, b), (9.48, V1), 0.0, 0.5, FLAG * 0.85)
    k.tint(k.clay, FLAG * 0.1, 0.05)
    a, b, w = *HALL, 0.44
    for u0, u1, v0, v1, y in (
        (U0 - w, U0 + w, V0 - w, V1 + w, 0.0), (U1 - w, U1 + w, V0 - w, V1 + w, 0.0), (U0, U1, V0 - w, V0 + w, 0.0), (U0, U1, V1 - w, V1 + w, 0.0),
        (HEARTH - 1.5, HEARTH + 1.5, 9.3, V1, 0.0), (11.0, 15.3, V1, end, 0.0), (17.5, U1 + w, V1, end, 0.0), (U1, U1 + WALL, CUT[0] - w, CUT[1] + w, 0.0),
        (a - w, a + w, -INTO + WALL - w, V0 - WALL + w, -drop), (b - w, b + w, -INTO + WALL - w, V0 - WALL + w, -drop),
        (PASSAGE[0] - w, PASSAGE[1] + w, -INTO, -INTO + WALL, -drop), (PASSAGE[0] - w, PASSAGE[1] + w, V0 - WALL, V0, 0.0),
    ):
        k.clay.quad(f.at(u0, y - 0.029, v0), f.at(u1, y - 0.029, v0), f.at(u1, y - 0.029, v1), f.at(u0, y - 0.029, v1), normal=UP)
    # The edge of the floor in every hole that one walks through.
    near = 0.002
    for p, q, y, way in (
        *(((u0, end - near), (u1, end - near), 0.0, -f.z) for u0, u1, *_ in BAYS),
        ((U1 + WALL - near, CUT[0]), (U1 + WALL - near, CUT[1]), 0.0, -f.x), ((PASSAGE[0], near - INTO), (PASSAGE[1], near - INTO), -drop, f.z),
    ):
        k.clay.quad(f.at(p[0], y - 0.03, p[1]), f.at(q[0], y - 0.03, q[1]), f.at(q[0], y, q[1]), f.at(p[0], y, p[1]), normal=way)
    # The flue over the fire: soot, and no end to it. The kettle hangs by its handle.
    g = f.on(HEARTH, 0, 0)
    arc = [g.at(0.15 + 0.162 * cos(q), 1.115 + 0.082 * sin(q), 9.97) for q in np.linspace(0, pi, 9)]
    for p, q in zip(arc, arc[1:]):
        k.pole(p, q, 0.008, IRON * 1.5, k.iron, 5, 1.0, ends=False)
    z0, z1, y0, y1, half = 9.40, V1 + 0.1, 1.68, 2.05, 1.36
    k.tint(k.stone, STONE * 0.05, 0.05)
    # Outside, the lime of the hood goes on down behind the shelf and leans on the stones.
    k.tint(k.plaster, SMOKED * 1.1, 0.05)
    for s in (-1, 1):
        for m, foot, low, x, way in ((k.stone, 0.952, y0, 0.952, -s), (k.plaster, 1.354, 1.66, 1.38, s)):
            m.quad(g.at(s * foot, low, z0), g.at(s * foot, low, z1), g.at(s * x, y1 + 0.02, z1), g.at(s * x, y1 + 0.02, z0), normal=g.x * way)
    k.stone.quad(g.at(-half, y1, z0), g.at(half, y1, z0), g.at(half, y1, z1), g.at(-half, y1, z1), normal=-UP)
    k.stone.quad(g.at(-half, y0, z0 + 0.02), g.at(half, y0, z0 + 0.02), g.at(half, y1, z0 + 0.02), g.at(-half, y1, z0 + 0.02), normal=g.z)


def build(k, out, drop=0.0, ground=lambda u, v: 0.0):
    """`k` takes what is within, which carries its light with it, and `out` what the sky, the rain and the lamps of
    the city come to."""
    shell(k)
    hearth(k)
    furniture(k)
    passage(k, drop)
    # A lantern on a hook in the reveal of the door, against the farther post, for those who come from the Cut.
    k.lamp(HOUSE.on(U1 + 0.24, 2.27, CUT[1] - 0.17), 0.11, strong=0)
    k.light(HOUSE.at(U1 + 0.24, 1.80, CUT[1] - 0.17), 0.03, 130_000, True)
    door(k, HOUSE.on(U1, 0, V0, turn=-90), (CUT[0] - V0, CUT[1] - V0, 0, CUT[3]), 128, side=-1, deep=0.06)
    if drop:
        k.block(HOUSE, (U1 + 0.12, U1 + WALL - 0.02), (-0.02, 0.17), (CUT[0], CUT[1]), FLAG * 0.9, 0.02)
    # After all the rest, or every stone and board before them would come out otherwise than it did.
    by_the_hatch(k)
    joints(k, drop)
    last_dip(k, drop)
    lane(out)
    threshold(out, drop, ground)
