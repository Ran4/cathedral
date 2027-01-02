"""The loft of the Hungry Ox: the stair up from the passage, the corridor with its four painted doors, the rooms of
the neighbours, and at the end round the corner the room that is to let.

    uv run --no-project --with numpy python scripts/hungry_ox/loft.py

prints how much there is of each material. loft_bake.py works out the light in it and writes it for the game. It is
the same in both cities, for it counts from the floor of the house and not from that of the taproom.

Metres, Y up. U runs along the front with the painted ox, from 0 to 20, and V into the house, from 0 to 28, as in
`HOUSE`. Y is 0 on the floor of the loft, which lies `FLOOR` over that of the house.
"""
import sys
from math import ceil, cos, pi, sin
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True
from room import cloak, frame, reveal, spans  # noqa: E402
from rooms import plan  # noqa: E402
from tools import CLAY, HEMP, IRON, TIMBER, UP, WORN, Inn, noise, vec  # noqa: E402
from tools import HOUSE as WHOLE  # noqa: E402

FLOOR, HIGH = 3.90, 2.40
DEEP = 28.0
HOUSE = WHOLE
RISE, GOING, STEPS = 0.195, 0.27, 18
# The stairwell and the corridor lie between these two walls. The first tread of stone is the landing at the door.
HALL = (11.25, 12.45)
FOOT, FIRST, TOP = 3.30, 4.40, 9.26
# From the floor of the loft down to the first landing.
LANDING = RISE - FLOOR
END, TURN = 21.0, (12.45, 17.2, 19.7)
ROOMS = dict(mere=(12.65, 19.55, 9.46, 13.9), dunn=(12.65, 19.55, 14.1, 19.5), pell=(9.10, 11.05, 10.5, 15.5), chamber=(15.0, 19.55, 21.2, 27.55))
STAIR_DOOR, STAIR_WALL = (3.30, 4.40), 10.92
# Each of these doors: which wall of the corridor it is in, and from where to where.
DOORS = dict(mere=("east", 11.15, 12.05), pell=("west", 12.55, 13.45), dunn=("east", 16.35, 17.25), chamber=("end", 15.7, 16.7))
DOOR = 2.10
# The ways from here to the new rooms (`rooms/plan.py`), and the door at the head of the stair that nobody opens.
NEW = dict(landing="west", closet="west", brown="end")
SHUT = plan.SHUT
# So far the walls go on over the boards of the ceiling, or one saw past their edge into the empty house.
LAP = 0.03
# The windows in the wall to the Cut, and how high over the floor they are.
WINDOWS = dict(mere=(10.64, 11.64), dunn=(16.54, 17.54), chamber=(22.03, 23.03))
SILL, HEAD, OUTSIDE = 0.62, 1.97, 20.0

# What a brush leaves, as shares of the light that it gives back.
BLUE, GREEN, OCHRE, RED = vec(0.055, 0.15, 0.34), vec(0.07, 0.21, 0.085), vec(0.50, 0.27, 0.05), vec(0.40, 0.045, 0.028)
LIMED, BONE, GOLD, NIGHT = vec(0.64, 0.57, 0.44), vec(0.68, 0.61, 0.47), vec(0.72, 0.43, 0.07), vec(0.020, 0.045, 0.125)
SEA, SOOT, WINE = vec(0.045, 0.16, 0.15), vec(0.022, 0.018, 0.015), vec(0.19, 0.026, 0.022)
PAINT = dict(mere=BLUE, pell=OCHRE, dunn=GREEN, chamber=RED, **{key: vec(*(plan.DOORS[key].paint or (0.10, 0.07, 0.045))) for key in NEW})
# What the pictures of the oak and the plaster give back themselves, so that a colour comes out as it is above.
on_oak = lambda c: np.asarray(c) / vec(0.319, 0.247, 0.180)
on_lime = lambda c: np.asarray(c) / vec(0.390, 0.330, 0.244)
BOARDS = vec(0.92, 0.72, 0.50)


class Zone:
    """What is shown together: `always` with the lights that always burn, and `evening`, which has the flames of the
    lamp that somebody lights."""

    def __init__(self, name, seed):
        self.name = name
        self.always, self.evening = Inn(seed), Inn(seed + 500)


def place(u, y, v, turn=0.0, **more):
    return HOUSE.on(u, y, v, turn=turn, **more)


def four(room):
    """The walls of a room as frames that look into it: to the front, to the Cut, to the lane and to the yard. And how
    long each is, with a function that tells where a place in the house lies along it."""
    u0, u1, v0, v1 = room
    return dict(
        front=(place(u0, 0, v0), u1 - u0, lambda a: a - u0), east=(place(u1, 0, v0, -90), v1 - v0, lambda a: a - v0),
        end=(place(u1, 0, v1, 180), u1 - u0, lambda a: u1 - a), west=(place(u0, 0, v1, 90), v1 - v0, lambda a: v1 - a))


def flat(k, w, points, colour, z=0.004, spread=0.05):
    """A flat piece of paint on a wall."""
    k.tint(k.clay, colour, spread)
    k.clay.face([w.at(x, y, z) for x, y in points], w.z, [(0, 0)] * len(points))


def bar(k, w, x, y, colour, z=0.004, step=0.5):
    """A painted band, in lengths short enough for the light."""
    n = max(1, ceil((x[1] - x[0]) / step))
    k.tint(k.clay, colour, 0.03)
    for j in range(n):
        a, b = (x[0] + (x[1] - x[0]) * (j + e) / n for e in (0, 1))
        k.clay.face([w.at(a, y[0], z), w.at(b, y[0], z), w.at(b, y[1], z), w.at(a, y[1], z)], w.z, [(0, 0)] * 4)


def floor(k, room, along="v", base=BOARDS, wide=0.27):
    """Broad boards, scrubbed white once a year, with black joints between them."""
    u0, u1, v0, v1 = room
    across, long = ((u0, u1), (v0, v1)) if along == "v" else ((v0, v1), (u0, u1))
    spot = (lambda a, b, y: HOUSE.at(a, y, b)) if along == "v" else (lambda a, b, y: HOUSE.at(b, y, a))
    n = max(1, round((across[1] - across[0]) / wide))
    m, r = k.oak, k.r
    for j in range(n):
        a, b = (across[0] + (across[1] - across[0]) * (j + e) / n for e in (0, 1))
        cuts = [long[0]]
        while cuts[-1] < long[1] - 1.0:
            cuts.append(min(long[1], cuts[-1] + r.uniform(1.6, 3.2)))
        cuts[-1] = long[1]
        for c, d in zip(cuts, cuts[1:]):
            k.tint(m, base, 0.16)
            y = -r.uniform(0.0, 0.004)
            g = 0.005
            parts = max(1, ceil((d - c) / 0.5))
            for i in range(parts):
                p, q = (c + g + (d - c - 2 * g) * (i + e) / parts for e in (0, 1))
                m.face([spot(a + g, p, y), spot(b - g, p, y), spot(b - g, q, y), spot(a + g, q, y)], UP, [(a, -p), (b, -p), (b, -q), (a, -q)])
    k.tint(k.clay, SOOT * 0.6, 0.0)
    k.clay.face([HOUSE.at(*q) for q in ((u0 - 0.05, -0.02, v0 - 0.05), (u1 + 0.05, -0.02, v0 - 0.05), (u1 + 0.05, -0.02, v1 + 0.05), (u0 - 0.05, -0.02, v1 + 0.05))], UP, [(0, 0)] * 4)


def ceiling(k, room, across="u", base=TIMBER * 1.15, boards=None, step=0.72, skip=()):
    """Joists with their boards on them. They lie across the room."""
    u0, u1, v0, v1 = room
    run = (v0, v1) if across == "u" else (u0, u1)
    spot = (lambda a, b, y: HOUSE.at(a, y, b)) if across == "u" else (lambda a, b, y: HOUSE.at(b, y, a))
    side = (u0, u1) if across == "u" else (v0, v1)
    n = max(1, round((run[1] - run[0]) / step))
    for j in range(n):
        b = run[0] + (run[1] - run[0]) * (j + 0.5) / n
        if any(x < b < y for x, y in skip):
            continue
        k.beam(spot(side[0], b, HIGH - 0.085), spot(side[1], b, HIGH - 0.085), 0.13, 0.17, base, chip=0.012, cut=1.1, ends=False)
    wide = max(1, round((side[1] - side[0]) / 0.24))
    for j in range(wide):
        a, c = (side[0] + (side[1] - side[0]) * (j + e) / wide for e in (0, 1))
        k.tint(k.oak, base * 0.8 if boards is None else on_oak(boards), 0.14)
        parts = max(1, ceil((run[1] - run[0]) / 0.6))
        for i in range(parts):
            p, q = (run[0] + (run[1] - run[0]) * (i + e) / parts for e in (0, 1))
            k.oak.face([spot(a + 0.003, p, HIGH), spot(c - 0.003, p, HIGH), spot(c - 0.003, q, HIGH), spot(a + 0.003, q, HIGH)], -UP, [(a, -p), (c, -p), (c, -q), (a, -q)])
    k.tint(k.clay, SOOT, 0.0)
    k.clay.face([HOUSE.at(*q) for q in ((u0 - 0.05, HIGH + 0.02, v0 - 0.05), (u1 + 0.05, HIGH + 0.02, v0 - 0.05), (u1 + 0.05, HIGH + 0.02, v1 + 0.05), (u0 - 0.05, HIGH + 0.02, v1 + 0.05))], -UP, [(0, 0)] * 4)


def wall(k, side, holes=(), posts=(), wash=LIMED, dado=SEA, line=BONE, grime=0.9, rail=1.02, timber=TIMBER * 1.1, foot=0.0):
    """Lime over a painted dado, with a line between them, and the timbers of the house."""
    w, long, _ = side
    k.panel(w, long, HIGH + LAP, [(a, b, max(c, rail), d) for a, b, c, d in holes if d > rail], on_lime(wash), z=0.0, step=0.5, grime=grime, foot=rail)
    k.panel(w, long, rail, [(a, b, c, min(d, rail)) for a, b, c, d in holes if c < rail], on_lime(dado), z=0.0, step=0.5, grime=grime * 0.5, foot=foot)
    cut = lambda y0, y1: spans(long, [h for h in holes if h[2] < y1 and h[3] > y0])
    for a, b in cut(rail - 0.05, rail + 0.07):
        bar(k, w, (a, b), (rail - 0.022, rail + 0.022), line)
        bar(k, w, (a, b), (rail + 0.040, rail + 0.050), dado * 0.9)
    for a, b in cut(foot, foot + 0.15):
        k.batten(w, (a, foot + 0.07), (b, foot + 0.07), 0.14, TIMBER * 0.55, thick=0.045, cut=1.3)
    k.batten(w, (0, HIGH - 0.24), (long, HIGH - 0.24), 0.15, timber * 0.8, thick=0.07, cut=1.4)
    for x in posts:
        k.batten(w, (x, foot), (x, HIGH - 0.17), 0.17, timber * k.r.uniform(0.85, 1.05), thick=0.08, cut=0.9)


def step(k, w, hole, deep=0.1):
    """Half of the worn board that lies in a doorway. The other half is the other room's."""
    a, b, foot, _ = hole
    k.beam(w.at(a, foot - 0.012, -deep / 2 + 0.01), w.at(b, foot - 0.012, -deep / 2 + 0.01), deep + 0.02, 0.03, WORN * 1.2, chip=0, cut=0.45, ends=False)


def doorway(k, side, at, colour, deep=0.1, foot=0.0, head=DOOR):
    """The sides of the hole as far as the leaf, and a frame in the colour of the door. Gives the hole."""
    w, _, along = side
    a, b = sorted(along(x) for x in at)
    hole = (a, b, foot, foot + head)
    reveal(k, w, hole, deep=deep, base=on_lime(LIMED * 0.8))
    frame(k, w, hole, 0.13, on_oak(colour * 0.85))
    step(k, w, hole, deep)
    return hole


def onward(k, side, key):
    """A way to one of the new rooms. Its leaf hangs on their side of the wall, so all its depth is seen from here. Where
    nothing hangs the other half is theirs."""
    door = plan.DOORS[key]
    thick = door.line[2] - door.line[1]
    return doorway(k, side, door.along, PAINT[key], thick - 0.02 if door.leaf else thick / 2, head=door.high)


def window(k, side, name):
    """A hole in the thick wall to the Cut, with its sides splayed white and a broad board for a sill."""
    w, _, along = side
    a, b = sorted(along(x) for x in WINDOWS[name])
    hole = (a, b, SILL, HEAD)
    deep = OUTSIDE - ROOMS[name][1]
    reveal(k, w, hole, deep=deep - 0.02, base=on_lime(LIMED * 1.1))
    k.beam(w.at(a - 0.07, SILL - 0.02, -deep / 2 + 0.03), w.at(b + 0.07, SILL - 0.02, -deep / 2 + 0.03), deep + 0.02, 0.045, BOARDS * 0.95, chip=0.008, cut=0.6)
    for x in (a - 0.055, b + 0.055):
        k.beam(w.at(x, SILL, 0.0), w.at(x, HEAD + 0.1, 0.0), 0.11, 0.09, on_oak(PAINT[name] * 0.8), up=w.z, chip=0.008, cut=0.7)
    k.beam(w.at(a - 0.15, HEAD + 0.055, 0.005), w.at(b + 0.15, HEAD + 0.055, 0.005), 0.11, 0.11, on_oak(PAINT[name] * 0.8), chip=0.008, cut=0.7)
    return hole


def bed(k, f, long, wide, blanket, stripes, high=0.44, post=0.62):
    """A plain bed with its head at the X = 0 of the frame, and Z across it. Straw, a sheet, a blanket with stripes."""
    for x in (0.03, long - 0.03):
        for z in (0.04, wide - 0.04):
            k.beam(f.at(x, 0, z), f.at(x, post if x < 1 else high + 0.06, z), 0.07, 0.07, WORN * 0.55, up=f.x, chip=0.008)
    for z in (0.04, wide - 0.04):
        k.beam(f.at(0, high - 0.14, z), f.at(long, high - 0.14, z), 0.05, 0.15, WORN * 0.6, chip=0.008, cut=0.8)
    k.plain(k.oak, f, (0.0, 0.035), (high - 0.05, post - 0.06), (0.04, wide - 0.04), WORN * 0.6, grain=0)
    k.beam(f.at(long - 0.02, high - 0.12, 0.05), f.at(long - 0.02, high - 0.12, wide - 0.05), 0.05, 0.18, WORN * 0.55, chip=0.008)
    bedding(k, f, (0.05, long - 0.04), (0.05, wide - 0.05), high, blanket, stripes)
    k.solid(f, (0, long), (0, wide), (0, high + 0.1))


def bedding(k, f, x, z, y, blanket, stripes, turned=0.16):
    """Straw under linen, a pillow at the low X, and a blanket in broad stripes with its edge turned down."""
    m, r = k.clay, k.r
    n, rows = 7, 16
    seed = r.uniform(0, 6)
    puff = lambda s, t: y + 0.055 * (sin(pi * t) ** 0.45) + 0.010 * sin(5 * s + seed + 3 * t) * sin(pi * t)
    at = lambda s, t, up=0.0: f.at(x[0] + (x[1] - x[0]) * s, puff(s, t) + up, z[0] + (z[1] - z[0]) * t)
    way = lambda s, t: f.way(0, 1, (0.055 * 0.45 * pi * cos(pi * t) * max(sin(pi * t), 0.15) ** -0.55) / -(z[1] - z[0]))
    for i in range(rows):
        s0, s1 = i / rows, (i + 1) / rows
        for j in range(n):
            t0, t1 = j / n, (j + 1) / n
            if s0 < 0.26:
                colour = vec(0.60, 0.55, 0.44)
            elif s0 < 0.26 + turned * 0.5:
                colour = vec(0.66, 0.60, 0.48)
            else:
                colour = [blanket, *stripes][[0, 0, 1, 0, 2, 0, 1][i % 7] % (len(stripes) + 1)]
            up = 0.0 if s0 < 0.26 else 0.018 if s0 >= 0.26 + turned * 0.5 else 0.026
            k.tint(m, colour, 0.03)
            q = [(s0, t0), (s1, t0), (s1, t1), (s0, t1)]
            m.face([at(*e, up) for e in q], f.y, [(0, 0)] * 4, [way(*e) for e in q])
    # Its edges hang a hand down on both sides and at the foot.
    for j, t in ((0, 0.0), (1, 1.0)):
        for i in range(rows):
            s0, s1 = i / rows, (i + 1) / rows
            colour = vec(0.58, 0.53, 0.42) if s0 < 0.26 else [blanket, *stripes][[0, 0, 1, 0, 2, 0, 1][i % 7] % (len(stripes) + 1)]
            k.tint(m, colour * 0.9, 0.03)
            drop = 0.06 if s0 < 0.26 else 0.15
            out = (0.012 if t else -0.012)
            a, b = at(s0, t, 0.02), at(s1, t, 0.02)
            m.face([a, b, b - UP * drop + f.z * out, a - UP * drop + f.z * out], f.z * (1 if t else -1), [(0, 0)] * 4)
    a = [at(1.0, t / n, 0.02) for t in range(n + 1)]
    k.tint(m, blanket * 0.9, 0.03)
    for p, q in zip(a, a[1:]):
        m.face([p, q, q - UP * 0.15 + f.x * 0.012, p - UP * 0.15 + f.x * 0.012], f.x, [(0, 0)] * 4)
    pillow(k, f.on(x[0] + 0.17, y + 0.05, (z[0] + z[1]) / 2), 0.27, (z[1] - z[0]) * 0.80)


def pillow(k, f, deep, wide, colour=vec(0.66, 0.61, 0.50), high=0.11):
    """A sack of feathers with a dent in it."""
    m, n, rows = k.clay, 8, 6
    k.tint(m, colour, 0.03)
    edge = lambda t: max(0.0, 1 - abs(2 * t - 1) ** 3.2) ** 0.6
    at = lambda s, t: f.at((s - 0.5) * deep, high * edge(s) * edge(t) * (1 - 0.30 * sin(pi * s) * sin(pi * t) ** 2), (t - 0.5) * wide)
    way = lambda s, t: np.cross(at(s, t + 0.02) - at(s, t - 0.02), at(s + 0.02, t) - at(s - 0.02, t))
    for i in range(rows):
        for j in range(n):
            q = [(i / rows, j / n), ((i + 1) / rows, j / n), ((i + 1) / rows, (j + 1) / n), (i / rows, (j + 1) / n)]
            ways = [v if (v := way(*e)) @ UP > 0 else -v for e in q]
            m.face([at(*e) for e in q], UP, [(0, 0)] * 4, [w if np.linalg.norm(w) > 1e-9 else UP for w in ways])


def clogs(k, f, size=1.0, base=WORN, paint=None):
    """A pair of wooden shoes, with the toes along Z."""
    for s in (-1, 1):
        g = f.on(s * 0.062 * size, 0, 0, turn=s * 5 + k.r.uniform(-6, 6))
        k.tint(k.clay, vec(0.30, 0.20, 0.11) if paint is None else paint, 0.1)
        long, wide = 0.25 * size, 0.046 * size
        rows = [(-0.5, 0.62, 0.060), (-0.38, 0.86, 0.066), (-0.12, 0.90, 0.070), (0.02, 0.95, 0.088), (0.20, 1.0, 0.084), (0.38, 0.72, 0.066), (0.50, 0.20, 0.070)]
        rings = []
        for t, w, h in rows:
            ring = [g.at(wide * w * cos(a), max(0.0, h * size * (0.5 + 0.5 * sin(a))), t * long) for a in np.linspace(-pi / 2, 3 * pi / 2, 9)[:-1]]
            rings.append(ring)
        for a, b in zip(rings, rings[1:]):
            for j in range(8):
                q = [a[j], a[(j + 1) % 8], b[(j + 1) % 8], b[j]]
                middle = sum(q) / 4
                k.clay.face(q, middle - g.at(0, 0.035 * size, (middle - g.o) @ g.z), [(0, 0)] * 4)
        k.clay.face(rings[0], -g.z, [(0, 0)] * 8)
        k.clay.face(rings[-1], g.z, [(0, 0)] * 8)
        # Where the foot goes in.
        k.tint(k.clay, SOOT * 1.5, 0.05)
        k.clay.face([g.at(x * wide, 0.071 * size, z * long) for x, z in ((-0.45, -0.36), (0.45, -0.36), (0.55, -0.12), (0.3, 0.0), (-0.3, 0.0), (-0.55, -0.12))], UP, [(0, 0)] * 6)


def chest(k, f, long, deep, high, colour, band=IRON, lid=True):
    """A chest of boards on a plinth, painted, with two straps. X is its length, and it opens towards Z."""
    k.plain(k.oak, f, (0.02, long - 0.02), (0.0, 0.07), (0.02, deep - 0.02), WORN * 0.4)
    k.block(f, (0, long), (0.06, high - 0.07), (0, deep), on_oak(colour), 0.008, m=k.oak, worn=0)
    k.block(f, (-0.02, long + 0.02), (high - 0.07, high), (-0.01, deep + 0.025), on_oak(colour * 0.85), 0.012, m=k.oak, worn=0)
    for x in (long * 0.2, long * 0.8):
        k.plain(k.iron, f, (x - 0.022, x + 0.022), (0.07, high - 0.075), (deep, deep + 0.006), band, skip="bdu")
        k.plain(k.iron, f, (x - 0.022, x + 0.022), (high - 0.001, high + 0.006), (0.0, deep + 0.03), band, skip="d")
    k.plain(k.iron, f, (long / 2 - 0.05, long / 2 + 0.05), (high - 0.22, high - 0.075), (deep, deep + 0.010), band, skip="b")
    k.solid(f, (0, long), (0, deep), (0, high))


def ox(k, w, x, y, size, colour, horn=BONE, z=0.006, side=1):
    """An ox as the painter of the sign has it, in flat colour: it walks towards +X, or away from it."""
    s = lambda *points: [(x + side * size * a, y + size * b) for a, b in points]
    flat(k, w, s((-0.95, 0.10), (-0.60, -0.16), (0.10, -0.22), (0.62, -0.06), (0.70, 0.30), (0.42, 0.52), (-0.10, 0.44), (-0.72, 0.46), (-0.96, 0.32)), colour, z)
    for a, wide in ((-0.82, 0.17), (-0.52, 0.15), (0.24, 0.15), (0.50, 0.16)):
        flat(k, w, s((a - wide / 2, 0.05), (a + wide / 2, 0.05), (a + wide * 0.34, -0.72), (a - wide * 0.34, -0.72)), colour * 0.92, z)
        flat(k, w, s((a - wide * 0.42, -0.72), (a + wide * 0.42, -0.72), (a + wide * 0.46, -0.80), (a - wide * 0.46, -0.80)), SOOT, z + 0.001)
    flat(k, w, s((0.55, 0.06), (0.86, -0.02), (1.16, -0.10), (1.30, 0.02), (1.24, 0.20), (1.00, 0.44), (0.74, 0.50), (0.55, 0.42)), colour * 1.06, z + 0.001)
    flat(k, w, s((1.14, -0.09), (1.29, 0.02), (1.25, 0.12), (1.10, 0.02)), BONE * 0.75, z + 0.002)
    for a, b in (((0.82, 0.46), (0.94, 0.45)), ((1.00, 0.42), (1.08, 0.36))):
        flat(k, w, s(a, b, (b[0] + 0.15, b[1] + 0.22), (b[0] + 0.10, b[1] + 0.40), (b[0] + 0.03, b[1] + 0.24)), horn, z + 0.002)
    flat(k, w, s((0.66, 0.40), (0.72, 0.47), (0.50, 0.50), (0.46, 0.42)), colour * 0.8, z + 0.003)
    flat(k, w, s((0.985, 0.235), (1.03, 0.235), (1.03, 0.28), (0.985, 0.28)), SOOT * 0.5, z + 0.003)
    flat(k, w, s((-0.95, 0.34), (-1.02, 0.30), (-1.09, -0.22), (-1.04, -0.40), (-0.99, -0.22), (-0.95, 0.20)), colour * 0.75, z)


def sun(k, w, x, y, r, colour=GOLD, rays=8, z=0.005):
    """A small sun or a star: a disk with its rays."""
    flat(k, w, [(x + r * 0.45 * cos(a), y + r * 0.45 * sin(a)) for a in np.linspace(0, 2 * pi, 9)[:-1]], colour, z)
    for j in range(rays):
        a = 2 * pi * (j + 0.25) / rays
        c, s, d = cos(a), sin(a), 0.16
        flat(k, w, [(x + r * (0.42 * c - d * s), y + r * (0.42 * s + d * c)), (x + r * (0.42 * c + d * s), y + r * (0.42 * s - d * c)), (x + r * c, y + r * s)], colour, z)


def leaf(k, w, x, y, size, turn, colour, z=0.005):
    c, s = cos(turn), sin(turn)
    spot = lambda a, b: (x + size * (a * c - b * s), y + size * (a * s + b * c))
    flat(k, w, [spot(*q) for q in ((0, 0), (0.35, -0.22), (0.75, -0.18), (1.1, 0.0), (0.75, 0.18), (0.35, 0.22))], colour, z)


def vine(k, w, x, y, colour=GREEN, berries=RED, high=0.055, step=0.30):
    """A painted branch that winds along a wall."""
    n = max(2, round((x[1] - x[0]) / 0.075))
    spot = lambda t: (t, y + high * sin(2 * pi * (t - x[0]) / (2 * step)))
    k.tint(k.clay, colour * 0.7, 0.02)
    for j in range(n):
        (a, b), (c, d) = (spot(x[0] + (x[1] - x[0]) * (j + e) / n) for e in (0, 1))
        k.clay.face([w.at(a, b - 0.006, 0.005), w.at(c, d - 0.006, 0.005), w.at(c, d + 0.006, 0.005), w.at(a, b + 0.006, 0.005)], w.z, [(0, 0)] * 4)
    for j in range(int((x[1] - x[0]) / step)):
        t = x[0] + step * (j + 0.5)
        a, b = spot(t)
        up = 1 if j % 2 else -1
        leaf(k, w, a, b, 0.085, up * 1.0, colour * 1.25)
        leaf(k, w, a, b, 0.075, pi - up * 1.1, colour)
        flat(k, w, [(t + step / 2 + 0.020 * cos(q), y + 0.020 * sin(q)) for q in np.linspace(0, 2 * pi, 7)[:-1]], berries, 0.006)


def shelf(k, w, x, y, deep=0.24, thick=0.035, base=BOARDS * 0.9):
    k.beam(w.at(x[0], y - thick / 2, deep / 2), w.at(x[1], y - thick / 2, deep / 2), deep, thick, base, chip=0.008, cut=0.6)
    for a in (x[0] + 0.16, x[1] - 0.16):
        k.beam(w.at(a, y - thick, deep * 0.45), w.at(a, y - 0.24, 0.0), 0.045, 0.05, base * 0.7, up=w.z, chip=0.004, ends=False)


def pegs(k, w, x, y, count):
    k.beam(w.at(x[0], y, 0.015), w.at(x[1], y, 0.015), 0.03, 0.10, WORN * 0.6, chip=0.006, cut=0.6)
    for j in range(count):
        a = x[0] + (x[1] - x[0]) * (j + 0.5) / count
        k.pole(w.at(a, y, 0.02), w.at(a, y + 0.035, 0.13), 0.013, WORN * 0.8, n=6)


def candle(zone, f, strong, high=0.11, r=0.017):
    """A candle in its dish on a bracket or a board. It is lit in the evening alone."""
    k = zone.always
    k.bowl(f, 0.062, 0.02, IRON * 0.14)
    k.candle(f.on(0, 0.010, 0), r, high, lit=False, base=vec(0.72, 0.62, 0.42), n=8)
    flame(zone.evening, f.on(0, 0.010 + high, 0), strong)


def flame(k, f, strong, high=0.06):
    """The flame is drawn with the lamp. `strong` is what the tone of the room asks for."""
    k.ribbons(k.batches["flame"], f.on(0, -0.004, 0), 0.014, high * 1.25, 4, (0.3, 0.3 + pi / 2), lambda u: vec(2.4, 0.55 + 0.95 * (1 - u), 0.10 + 0.32 * (1 - u) ** 2) * (1 - u**3) * 0.9)
    k.light(f.at(0, high * 0.45, 0), 0.015, strong, True)


def bracket(k, w, x, y):
    k.beam(w.at(x, y - 0.015, 0.0), w.at(x, y - 0.015, 0.17), 0.12, 0.025, WORN * 0.7, chip=0.004)
    k.beam(w.at(x, y - 0.14, 0.0), w.at(x, y - 0.03, 0.12), 0.03, 0.03, WORN * 0.5, up=w.z, chip=0)


# ------------------------------------------------------------------------------------------------- the stair and the corridor
def nosing(v):
    """How high the stair is at a place, by the line over the edges of its treads."""
    return max(LANDING, min(0.0, LANDING + RISE * (v - FIRST) / GOING + RISE))


def for_good(k, side):
    """The door at the head of the stair, on the right. It was nailed up before anybody here came: an iron bar lies across it
    with a lock that has rusted into one lump, and a lath is nailed over the gap. Gives the hole."""
    w, _, along = side
    # Tarred long ago, and gone grey where it has worn off. The iron has a skin of rust, and more light on it than soot has.
    colour, iron, rust, r = vec(0.115, 0.095, 0.078), vec(0.115, 0.098, 0.082), vec(0.25, 0.098, 0.038), k.r
    hole = doorway(k, side, SHUT.along, vec(0.085, 0.066, 0.050), deep=0.11, head=SHUT.high)
    a, b, _, head = hole
    k.tint(k.clay, SOOT * 0.3, 0.0)
    k.clay.face([w.at(x, y, -0.105) for x, y in ((a, 0), (b, 0), (b, head), (a, head))], w.z, [(0, 0)] * 4)
    n = 5
    for j in range(n):
        x0, x1 = (a + 0.015 + (b - a - 0.03) * (j + e) / n for e in (0, 1))
        y0, y1 = 0.025 + r.uniform(0, 0.02), head - 0.02 - r.uniform(0, 0.015)
        k.plain(k.oak, w, (x0 + 0.004, x1 - 0.004), (y0, y1), (-0.095, -0.062 + r.uniform(0, 0.005)), on_oak(colour * r.uniform(0.7, 1.5)), grain=1)
    for y in (0.36, 1.78):
        k.beam(w.at(a + 0.03, y, -0.045), w.at(b - 0.03, y, -0.045), 0.030, 0.13, on_oak(colour * 1.25), chip=0.006)
        k.beam(w.at(a + 0.02, y, -0.026), w.at(a + 0.62, y, -0.026), 0.010, 0.045, iron, m=k.clay, chip=0, ends=False)
        for x in (a + 0.10, a + 0.32, a + 0.54):
            k.pole(w.at(x, y, -0.022), w.at(x, y, -0.012), 0.012, iron * 1.5, k.clay, 6, 0.6)
    bar_y = 1.06
    k.beam(w.at(a - 0.10, bar_y, 0.085), w.at(b + 0.10, bar_y, 0.085), 0.016, 0.060, iron * 1.15, m=k.clay, chip=0)
    for x in (a - 0.065, b + 0.065):
        k.beam(w.at(x, bar_y - 0.055, 0.083), w.at(x, bar_y + 0.055, 0.083), 0.026, 0.040, iron * 0.8, up=w.z, m=k.clay, chip=0)
        k.pole(w.at(x, bar_y, 0.09), w.at(x, bar_y, 0.112), 0.016, iron * 1.5, k.clay, 7, 0.7)
    # The staple, and the lock on it.
    x = b - 0.17
    for s in (-1, 1):
        k.pole(w.at(x + s * 0.022, bar_y - 0.02, 0.098), w.at(x + s * 0.022, bar_y - 0.085, 0.104), 0.0065, rust, k.clay, 6, 1.0, ends=False)
    k.pole(w.at(x - 0.022, bar_y - 0.02, 0.098), w.at(x + 0.022, bar_y - 0.02, 0.098), 0.0065, rust, k.clay, 6, 1.0)
    k.plain(k.clay, w, (x - 0.045, x + 0.045), (bar_y - 0.175, bar_y - 0.075), (0.082, 0.120), rust * 0.9)
    k.plain(k.clay, w, (x - 0.050, x + 0.050), (bar_y - 0.095, bar_y - 0.083), (0.080, 0.123), rust * 1.25)
    k.plain(k.clay, w, (x - 0.007, x + 0.007), (bar_y - 0.145, bar_y - 0.115), (0.118, 0.1225), SOOT * 0.5)
    # A lath over the gap at the top, with bent nails, and straw stuffed along the floor against the draught.
    k.beam(w.at(a - 0.06, head - 0.16, 0.088), w.at(b + 0.05, head - 0.05, 0.088), 0.018, 0.075, WORN * 0.75, chip=0.01, cut=0.5)
    for x, y in ((a - 0.03, head - 0.155), (a + 0.01, head - 0.15), (b + 0.02, head - 0.055), (b - 0.02, head - 0.062)):
        k.pole(w.at(x, y, 0.095), w.at(x + r.uniform(-0.01, 0.01), y - 0.006, 0.112), 0.005, IRON * 2, k.iron, 5, 1.0)
    for _ in range(90):
        x = r.uniform(a + 0.01, b - 0.06)
        turn, y = r.uniform(-0.5, 0.5), r.uniform(0.004, 0.035)
        k.pole(w.at(x, y, r.uniform(-0.055, 0.02)), w.at(x + 0.07 * cos(turn), y + r.uniform(-0.003, 0.012), r.uniform(-0.05, 0.02)), 0.0022, vec(0.24, 0.17, 0.075) * r.uniform(0.6, 1.1), k.clay, 3, 1.0, ends=False)
    return hole


def stair(zone):
    k = zone.always
    u0, u1 = HALL
    r = k.r
    paints = (BLUE, OCHRE, GREEN, RED)
    # The landing is one worn stone at the height of the first step, out to the passage.
    k.block(HOUSE, (STAIR_WALL + 0.004, u1), (LANDING - 0.12, LANDING), (FOOT, FIRST), vec(0.50, 0.46, 0.40), 0.012, worn=0)
    for j in range(1, STEPS + 1):
        y, v = LANDING + RISE * j, FIRST + GOING * (j - 1)
        # The third one creaks: a new board, which nobody has worn yet.
        new = j == 3
        tone = vec(1.55, 1.25, 0.92) if new else WORN * r.uniform(0.95, 1.15)
        k.beam(HOUSE.at(u0, y - 0.022, v + GOING / 2 - 0.012), HOUSE.at(u1, y - 0.022, v + GOING / 2 - 0.012), GOING + 0.04, 0.044, tone, chip=0.010, cut=0.45, ends=False)
        # The risers have the colours of the doors up there, worn off in the middle where the toes come.
        m = k.clay
        for a in range(6):
            x0, x1 = (u0 + (u1 - u0) * (a + e) / 6 for e in (0, 1))
            wear = lambda x: 0.62 * max(0.0, 1 - abs(x - (u0 + u1) / 2) / 0.34)
            paint = vec(0.34, 0.25, 0.15) if new else paints[j % 4]
            tones = [paint * 1.7 * (1 - wear(x)) + vec(0.15, 0.105, 0.065) * wear(x) for x in (x0, x1)]
            k.tint(m, vec(1, 1, 1), 0.02)
            m.face([HOUSE.at(x0, y - RISE, v), HOUSE.at(x1, y - RISE, v), HOUSE.at(x1, y - 0.02, v), HOUSE.at(x0, y - 0.02, v)], -HOUSE.z, [(0, 0)] * 4, tones=[tones[0], tones[1], tones[1] * 0.8, tones[0] * 0.8])
    # Over the last one lies the floor of the corridor.
    low = place(u0, 0, FOOT)
    long = END - FOOT
    sides = dict(west=(place(u0, 0, END, 90), long, lambda v: END - v), east=(place(u1, 0, FOOT, -90), long, lambda v: v - FOOT))
    foot = lambda v: nosing(v) - 0.24 if v < TOP + 0.1 else 0.0
    for name, (w, _, along) in sides.items():
        holes = []
        if name == "west":
            a, b = sorted(map(along, STAIR_DOOR))
            holes.append((a, b, LANDING, LANDING + DOOR + 0.1))
            reveal(k, w, holes[0], deep=u0 - STAIR_WALL, base=on_lime(LIMED * 0.8))
            frame(k, w, holes[0], 0.14, on_oak(SEA))
        # The turn of the corridor is open to the east.
        top = TURN[2] if name == "east" else END
        for house, (which, d0, d1) in DOORS.items():
            if which == name:
                holes.append(doorway(k, sides[name], (d0, d1), PAINT[house]))
        if name == "west":
            holes += [onward(k, sides[name], key) for key, which in NEW.items() if which == name]
            holes.append(for_good(k, sides[name]))
        m = k.plaster
        k.tint(m, vec(1, 1, 1), 0.0)
        cuts = {FOOT, top, *np.arange(FIRST, TOP + 0.01, GOING * 2)}
        for a, b, *_ in holes:
            cuts |= {FOOT + a, FOOT + b} if name == "east" else {END - a, END - b}
        cuts = sorted(c for c in cuts if c <= top)
        fine = sorted({v for a, b in zip(cuts, cuts[1:]) for v in np.linspace(a, b, max(1, ceil((b - a) / 0.5)) + 1)})
        for v0, v1 in zip(fine, fine[1:]):
            rows = 10 if v0 < TOP - 0.01 else 3
            middle = along((v0 + v1) / 2)
            taken = [h for h in holes if h[0] < middle < h[1]]
            base = lambda v: foot(v)
            # Lime over the dado, which goes up with the stair.
            bands = [(lambda v: nosing(v) + 1.02, lambda v: HIGH + LAP, LIMED, rows), (base, lambda v: nosing(v) + 1.02, SEA, 2)]
            for under, over, wash, parts in bands:
                for j in range(parts):
                    q = [(v, under(v) + (over(v) - under(v)) * (j + e) / parts) for v, e in ((v0, 0), (v1, 0), (v1, 1), (v0, 1))]
                    if taken:
                        lo, hi = taken[0][2:]
                        q = [(v, y) for v, y in q]
                        if max(y for _, y in q) <= hi and min(y for _, y in q) >= lo - 0.3:
                            continue
                        q = [(v, max(y, hi)) for v, y in q]
                    m.brush = on_lime(wash)
                    tones = [(1 - 0.35 * max(0.0, 1 - (y - foot(v)) / 0.7) - 0.18 * max(0.0, 1 - (HIGH - y) / 0.5)) * (1 + 0.10 * float(noise([(v * 0.8, y * 0.8, 0.3)], 41)[0])) for v, y in q]
                    m.face([w.at(along(v), y, 0) for v, y in q], w.z, [(along(v), -y) for v, y in q], tones=tones)
            if not taken:
                for lo, hi, paint in ((0.998, 1.042, BONE), (1.060, 1.070, SEA * 0.9)):
                    k.tint(k.clay, paint, 0.03)
                    k.clay.face([w.at(along(v), nosing(v) + h, 0.004) for v, h in ((v0, lo), (v1, lo), (v1, hi), (v0, hi))], w.z, [(0, 0)] * 4)
                # A string of board along the stair, and the skirting of the corridor.
                if v1 - v0 > 0.02:
                    k.batten(w, (along(v0), foot(v0) + 0.16 if v0 < TOP else 0.07), (along(v1), foot(v1) + 0.16 if v1 < TOP else 0.07), 0.16 if v0 < TOP else 0.14, TIMBER * 0.55, thick=0.045)
        # Under the ceiling, as far as the way to the other corridor, which is higher than a door.
        high = [h for h in holes if h[3] > DOOR + 0.05 and h[2] == 0.0]
        for a, b in spans(abs(along(top) - along(FOOT)), [(h[0] - 0.13, h[1] + 0.13) for h in high]):
            k.batten(w, (a, HIGH - 0.24), (b, HIGH - 0.24), 0.15, TIMBER * 0.85, thick=0.07, cut=1.4)
        for v in (TOP + 0.16, 14.75, 18.2):
            if not any(h[0] - 0.2 < along(v) < h[1] + 0.2 for h in holes):
                k.batten(w, (along(v), 0), (along(v), HIGH - 0.17), 0.17, TIMBER, thick=0.08, cut=0.9)
        k.batten(w, (along(FOOT + 0.1), LANDING), (along(FOOT + 0.1), HIGH - 0.17), 0.17, TIMBER * 0.9, thick=0.08, cut=0.9)
    # The wall behind the one who comes in, with an ox over the door to welcome them.
    k.panel(low, u1 - u0, HIGH + LAP, (), on_lime(LIMED), z=0.0, step=0.5, grime=0.9, foot=LANDING + 1.02)
    k.panel(low, u1 - u0, LANDING + 1.02, (), on_lime(SEA), z=0.0, step=0.5, grime=0.5, foot=LANDING)
    bar(k, low, (0, u1 - u0), (LANDING + 0.998, LANDING + 1.042), BONE)
    ox(k, low, 0.57, LANDING + 2.95, 0.36, WINE)
    sun(k, low, 0.86, LANDING + 3.62, 0.15)
    # The rail, polished by eighty years of hands.
    east = sides["east"][0]
    rail = lambda v: (east.at(v - FOOT, nosing(v) + 0.90, 0.085))
    stops = [FIRST - 0.35, FIRST - GOING, TOP - GOING, TOP + 0.5]
    for a, b in zip(stops, stops[1:]):
        k.pole(rail(a), rail(b), 0.026, vec(0.95, 0.60, 0.32), n=8, thin=1.0)
    for v in (FIRST, 6.0, 7.6, TOP):
        k.pole(east.at(v - FOOT, nosing(v) + 0.84, 0.0), rail(v) - UP * 0.02, 0.012, IRON, k.iron, 5, 1.0)
    lantern(zone, east, FIRST - 0.15 - FOOT, LANDING + 2.75, 330_000)
    lantern(zone, east, 7.3 - FOOT, HIGH - 0.10, 300_000)


def lantern(zone, w, x, y, strong, size=0.11, out=0.20):
    """A lantern on an iron arm, over the heads of all who pass. Somebody has filled it at dusk as long as anyone can
    remember. `w` is the frame of its wall."""
    k = zone.always
    k.beam(w.at(x, y, 0.0), w.at(x, y, out + 0.04), 0.022, 0.022, IRON, m=k.iron, chip=0)
    k.beam(w.at(x, y - 0.20, 0.0), w.at(x, y - 0.01, out * 0.75), 0.016, 0.016, IRON, m=k.iron, chip=0, ends=False)
    k.lamp(w.on(x, y, out), size, strong=0)
    k.light(w.at(x, y - 0.33 - size * 0.9, out), 0.03, strong, True)


def corridor(zone):
    k = zone.always
    u0, u1 = HALL
    a, b, v0 = TURN
    floor(k, (u0, u1, TOP - 0.02, END), "v")
    floor(k, (a, b, v0, END), "u")
    ceiling(k, (u0, u1, FOOT, END), "u")
    ceiling(k, (a, b, v0, END), "v")
    arm = (a, b, v0, END)
    sides = four(arm)
    wall(k, sides["front"], posts=(0.12, 2.4))
    hole = doorway(k, sides["end"], DOORS["chamber"][1:], RED)
    # No post between the red door and the other one: the board of the chamber and the licence hang there.
    wall(k, sides["end"], [hole, onward(k, sides["end"], "brown")], posts=(2.9,))
    # At the end of it all stands the ox itself, and looks at whoever comes round the corner.
    w, long, _ = sides["east"]
    k.panel(w, long, HIGH + LAP, (), on_lime(vec(0.62, 0.40, 0.14)), z=0.0, step=0.5, grime=0.9)
    bar(k, w, (0, long), (0.0, 0.42), GREEN * 0.9)
    for j in range(15):
        x = (j + 0.5) * long / 15
        flat(k, w, [(x - 0.035, 0.40), (x + 0.035, 0.40), (x + k.r.uniform(-0.03, 0.03), 0.40 + k.r.uniform(0.07, 0.15))], GREEN * k.r.uniform(0.8, 1.3))
    ox(k, w, long / 2 - 0.08, 1.02, 0.50, RED * 0.9)
    sun(k, w, long - 0.26, 1.86, 0.17, BONE)
    for y in (0.03, HIGH - 0.05):
        k.batten(w, (0, y), (long, y), 0.10, TIMBER * 0.7, thick=0.05)
    # The end of the long wall, past the turn.
    back = four((u0, u1, v0, END))["end"]
    wall(k, back, posts=(0.1,))
    long_wall = place(u1, 0, FOOT, -90)
    lantern(zone, long_wall, 10.62 - FOOT, HIGH - 0.05, 260_000)
    lantern(zone, long_wall, 15.35 - FOOT, HIGH - 0.05, 260_000)
    lantern(zone, sides["end"][0], sides["end"][2](14.3), HIGH - 0.05, 300_000)
    # Who lives where: their shoes by the door, and a picture on a board over it, for not everybody reads.
    for name, count in (("mere", 2), ("pell", 1), ("dunn", 1), ("chamber", 0), ("brown", 1), ("closet", 0)):
        which, d0, d1 = DOORS[name] if name in DOORS else (NEW[name], *plan.DOORS[name].along)
        if which == "end":
            w, along = sides["end"][0], sides["end"][2]
        elif which == "east":
            w, along = place(u1, 0, FOOT, -90), lambda v: v - FOOT
        else:
            w, along = place(u0, 0, END, 90), lambda v: END - v
        x0, x1 = sorted((along(d0), along(d1)))
        if name in ("brown", "closet"):
            # There is no room for it on the other side.
            x1 = x0 - 0.66
        for j in range(count):
            clogs(k, w.on(x1 + 0.28 + 0.27 * j, 0, 0.17, turn=4), 1.0 - 0.1 * j, paint=[None, PAINT[name] * 1.1][j])
        token(k, w.on(x1 + 0.34, 1.56, 0.012), name)


def token(k, f, name):
    """A small board with what they do: a pot, a ladle, a dish, and a bed for whoever comes."""
    s = 0.15
    k.plain(k.oak, f, (-s, s), (-s, s), (-0.01, 0.018), on_oak(BONE * 0.9), skip="b")
    for a, b in (((-s, -s), (s, -s)), ((-s, s), (s, s)), ((-s, -s), (-s, s)), ((s, -s), (s, s))):
        k.beam(f.at(*a, 0.012), f.at(*b, 0.012), 0.022, 0.03, on_oak(PAINT[name]), up=f.z, chip=0, ends=False)
    z, c = 0.021, PAINT[name]
    round_ = lambda x, y, r, colour, e=0.0: flat(k, f, [(x + r * cos(q), y + r * sin(q)) for q in np.linspace(0, 2 * pi, 15)[:-1]], colour, z + e)
    if name == "mere":
        flat(k, f, [(-0.08, -0.03), (-0.055, -0.085), (0.055, -0.085), (0.08, -0.03), (0.07, 0.025), (-0.07, 0.025)], c, z)
        flat(k, f, [(-0.088, 0.022), (0.088, 0.022), (0.088, 0.038), (-0.088, 0.038)], c * 0.7, z + 0.001)
        for x in (-0.03, 0.0, 0.03):
            flat(k, f, [(x - 0.004, 0.05), (x + 0.004, 0.05), (x + 0.012, 0.085), (x + 0.002, 0.115), (x - 0.002, 0.08)], c, z)
    elif name == "pell":
        flat(k, f, [(0.005, -0.01), (0.022, -0.02), (0.085, 0.105), (0.070, 0.112)], c * 0.8, z)
        round_(-0.02, -0.045, 0.055, c)
        round_(-0.02, -0.045, 0.040, c * 0.55, 0.001)
    elif name == "dunn":
        round_(0.0, 0.0, 0.095, c)
        round_(0.0, 0.0, 0.072, BONE, 0.001)
        round_(0.0, 0.0, 0.050, c * 1.3, 0.002)
    elif name == "closet":
        # A broom, for whoever is sent to fetch it.
        flat(k, f, [(-0.006, -0.03), (0.006, -0.03), (0.006, 0.115), (-0.006, 0.115)], c * 1.2, z)
        flat(k, f, [(-0.030, -0.030), (0.030, -0.030), (0.030, -0.012), (-0.030, -0.012)], RED, z + 0.002)
        flat(k, f, [(-0.058, -0.110), (0.058, -0.110), (0.030, -0.030), (-0.030, -0.030)], OCHRE, z + 0.001)
    else:
        flat(k, f, [(-0.10, -0.045), (0.10, -0.045), (0.10, -0.02), (-0.10, -0.02)], c, z)
        for x in (-0.095, 0.095):
            flat(k, f, [(x - 0.009, -0.085), (x + 0.009, -0.085), (x + 0.009, 0.03 - x * 0.35), (x - 0.009, 0.03 - x * 0.35)], c * 0.8, z + 0.001)
        flat(k, f, [(-0.085, -0.02), (-0.045, -0.02), (-0.045, 0.012), (-0.085, 0.012)], BONE * 0.8, z + 0.001)
        flat(k, f, [(0.05, 0.05), (0.075, 0.042), (0.092, 0.062), (0.086, 0.088), (0.062, 0.096), (0.076, 0.072)], OCHRE, z)


def at_the_door(zone):
    """What one sees in the passage: a frame round the hole in its wall, and over it a board with a bed and a moon."""
    k = zone.always
    w = place(STAIR_WALL, -FLOOR, 0, -90)
    hole = (*STAIR_DOOR, RISE, RISE + DOOR + 0.1)
    for x in (hole[0] - 0.07, hole[1] + 0.07):
        k.beam(w.at(x, 0.0, 0.03), w.at(x, hole[3] + 0.12, 0.03), 0.14, 0.18, on_oak(SEA * 1.1), up=w.z, chip=0.010, cut=0.8)
    k.beam(w.at(hole[0] - 0.14, hole[3] + 0.05, 0.03), w.at(hole[1] + 0.14, hole[3] + 0.05, 0.03), 0.18, 0.10, on_oak(SEA * 1.1), chip=0.010, cut=0.6)
    # It hangs out from the post, so that one sees it from the door under the painted ox.
    f = w.on(hole[0] - 0.07, 1.86, 0.36, turn=90)
    k.beam(w.at(hole[0] - 0.07, 2.13, 0.0), w.at(hole[0] - 0.07, 2.13, 0.60), 0.035, 0.035, IRON, m=k.iron, chip=0)
    for s in (-1, 1):
        k.pole(f.at(s * 0.14, 0.13, 0), f.at(s * 0.14, 0.27, 0), 0.006, IRON, k.iron, 4, 1.0, ends=False)
    for turn in (0, 180):
        g = f.on(0, 0, 0, turn=turn)
        k.plain(k.oak, g, (-0.22, 0.22), (-0.14, 0.14), (0.0, 0.016), on_oak(NIGHT * 2.2), skip="b")
        for a, b in (((-0.22, -0.14), (0.22, -0.14)), ((-0.22, 0.14), (0.22, 0.14)), ((-0.22, -0.14), (-0.22, 0.14)), ((0.22, -0.14), (0.22, 0.14))):
            k.beam(g.at(*a, 0.010), g.at(*b, 0.010), 0.024, 0.026, on_oak(GOLD), up=g.z, chip=0, ends=False)
        z = 0.019
        flat(k, g, [(-0.15, -0.075), (0.15, -0.075), (0.15, -0.035), (-0.15, -0.035)], RED, z)
        for x in (-0.145, 0.145):
            flat(k, g, [(x - 0.011, -0.115), (x + 0.011, -0.115), (x + 0.011, 0.02 - x * 0.28), (x - 0.011, 0.02 - x * 0.28)], GOLD, z + 0.001)
        flat(k, g, [(-0.13, -0.035), (-0.06, -0.035), (-0.06, 0.008), (-0.13, 0.008)], BONE, z)
        flat(k, g, [(0.055, 0.045), (0.095, 0.030), (0.125, 0.062), (0.115, 0.100), (0.075, 0.115), (0.098, 0.078)], BONE, z)
        for x, y in ((-0.09, 0.085), (-0.01, 0.055), (0.02, 0.105)):
            sun(k, g, x, y, 0.016, GOLD, 5, z)


# ------------------------------------------------------------------------------------------------- the neighbours
def neighbour(zone, name, wash, dado, line, posts):
    """A room with its walls, floor, ceiling, door and window."""
    k = zone.always
    room = ROOMS[name]
    sides = four(room)
    which, d0, d1 = DOORS[name]
    inner = dict(east="west", west="east", end="front")[which]
    holes = {side: [] for side in sides}
    holes[inner].append(doorway(k, sides[inner], (d0, d1), PAINT[name]))
    if name in WINDOWS:
        holes["east"].append(window(k, sides["east"], name))
    for side, them in sides.items():
        wall(k, them, holes[side], posts.get(side, (0.1, them[1] - 0.1)), wash, dado, line, grime=0.7)
    return sides


def mere(zone):
    """Gude the cook and her girl Lise: two beds in one blue, and what the two of them have washed."""
    k = zone.always
    sides = neighbour(zone, "mere", vec(0.58, 0.56, 0.46), BLUE * 0.8, BONE, {})
    room = ROOMS["mere"]
    u0, u1, v0, v1 = room
    floor(k, room, "u")
    ceiling(k, room, "v")
    bed(k, place(18.5, 0, v1 - 0.03, 180), 1.95, 0.92, BLUE * 1.1, (BONE, RED))
    bed(k, place(16.2, 0, v0 + 0.03), 1.80, 0.85, vec(0.30, 0.36, 0.50), (BLUE, GOLD))
    chest(k, place(14.4, 0, v0 + 0.02), 1.0, 0.45, 0.50, BLUE)
    f = place(18.6, 0, 12.75)
    k.board(f, (-0.02, 0.82), (-0.02, 0.62), 0.72, planks=2, base=WORN * 1.1)
    for x in (0.05, 0.75):
        for z in (0.05, 0.55):
            k.beam(f.at(x, 0, z), f.at(x, 0.69, z), 0.06, 0.06, WORN * 0.6, up=f.x, chip=0.006)
    k.solid(f, (0, 0.82), (0, 0.62), (0, 0.75))
    k.jug(f.on(0.62, 0.72, 0.42), 0.075, 0.20, BLUE * 0.9)
    k.bowl(f.on(0.25, 0.72, 0.15), 0.11, 0.06, CLAY * 1.4)
    k.stool(place(18.2, 0, 12.9))
    w, long, along = sides["front"]
    shelf(k, w, (along(13.0), along(14.2)), 1.42)
    for j, x in enumerate((13.15, 13.42, 13.72, 14.0)):
        k.jug(w.on(along(x), 1.42, 0.12), 0.06 + 0.012 * (j % 2), 0.15 + 0.03 * (j % 3), [CLAY * 1.3, BLUE, BONE * 0.8, OCHRE * 0.6][j], handle=j % 2 == 0)
    # The line with the washing, along the wall behind the beds.
    line = [HOUSE.at(13.0, 2.05, 13.25), HOUSE.at(14.7, 1.97, 13.25), HOUSE.at(16.5, 2.05, 13.25)]
    for a, b in zip(line, line[1:]):
        k.pole(a, b, 0.006, HEMP, k.rope_batch, 4, 1.0, ends=False)
    for u, wide, drop, colour in ((13.5, 0.50, 0.62, BONE), (14.15, 0.34, 0.42, BLUE * 1.6), (14.75, 0.40, 0.70, vec(0.50, 0.30, 0.20)), (15.35, 0.46, 0.50, GOLD * 0.8)):
        n = 5
        bend = lambda q: 0.02 * sin(q * 17)
        for j in range(n):
            a, b = (u + wide * ((j + e) / n - 0.5) for e in (0, 1))
            for s in (-1, 1):
                k.tint(k.clay, colour, 0.03)
                q = [(a, 1.99, 13.25 + bend(a) + s * 0.006), (b, 1.99, 13.25 + bend(b) + s * 0.006), (b, 1.99 - drop, 13.25 + bend(b) * 2 + s * 0.02), (a, 1.99 - drop, 13.25 + bend(a) * 2 + s * 0.02)]
                k.clay.face([HOUSE.at(*p) for p in q], HOUSE.z * s, [(0, 0)] * 4, [HOUSE.way(9 * bend(x + 0.1), 0, s) for x in (a, b, b, a)])
    w = sides["end"][0]
    pegs(k, sides["west"][0], (0.25, 1.35), 1.62, 4)
    cloak(k, sides["west"][0].on(0.55, 1.60, 0.07), 0.44, 1.0, vec(0.20, 0.30, 0.55))
    vine(k, sides["front"][0], (5.0, 6.7), 1.45, BLUE * 1.2, GOLD)
    bracket(k, sides["east"][0], 13.35 - v0, 1.42)
    candle(zone, sides["east"][0].on(13.35 - v0, 1.42, 0.10), 300_000)


def dunn(zone):
    """Rohese, who washes up for the whole house and owns nothing that is not put away."""
    k = zone.always
    sides = neighbour(zone, "dunn", vec(0.60, 0.59, 0.44), GREEN * 0.85, GOLD * 0.8, {})
    room = ROOMS["dunn"]
    u0, u1, v0, v1 = room
    floor(k, room, "u")
    ceiling(k, room, "v")
    bed(k, place(u1 - 2.12, 0, v1 - 0.95), 2.0, 0.92, GREEN * 1.3, (GOLD * 0.8, BONE))
    chest(k, place(u1 - 3.4, 0, v1 - 0.03, 180).on(-0.9, 0, 0), 0.9, 0.45, 0.52, GREEN)
    f = place(18.75, 0, 14.7)
    k.board(f, (0, 0.78), (-0.02, 1.1), 0.74, planks=2, base=WORN * 1.2)
    for x in (0.07, 0.70):
        for z in (0.06, 1.02):
            k.beam(f.at(x, 0, z), f.at(x, 0.71, z), 0.06, 0.06, WORN * 0.6, up=f.x, chip=0.006)
    k.solid(f, (0, 0.78), (0, 1.1), (0, 0.77))
    k.stool(place(18.3, 0, 15.3))
    # Nine dishes on a rack, in the order of their size. They were her mother's.
    w, long, along = sides["front"]
    for y in (1.18, 1.56):
        shelf(k, w, (along(14.6), along(17.0)), y, 0.16)
        for j in range(5 if y < 1.3 else 4):
            r = 0.155 - 0.012 * j
            g = w.on(along(14.9) + 0.46 * j, y + r, 0.045, pitch=-82)
            k.tint(k.clay, [GREEN * 1.5, BONE, OCHRE, BONE, GREEN][j % 5], 0.06)
            k.lathe(k.clay, g, [(r * 0.6, -0.012), (r, 0.0), (r * 0.93, 0.008), (r * 0.62, -0.002)], 14)
            k.tint(k.clay, [BONE, GREEN, BONE, BLUE, GOLD][j % 5], 0.06)
            k.lathe(k.clay, g, [(r * 0.62, -0.002), (0.0, 0.0)], 14)
    # Herbs under the joists.
    for v in (15.0, 15.5, 16.0):
        p = HOUSE.at(13.6, HIGH - 0.16, v)
        for j in range(7):
            a = 2 * pi * j / 7
            k.pole(p, p + vec(0.07 * cos(a), -0.34 - 0.05 * (j % 3), 0.07 * sin(a)), 0.012, GREEN * k.r.uniform(0.6, 1.2), k.clay, 4, 1.6, ends=False)
    vine(k, sides["west"][0], (2.7, 5.0), 1.45, GREEN, RED)
    pegs(k, sides["west"][0], (0.5, 1.5), 1.62, 3)
    cloak(k, sides["west"][0].on(0.85, 1.60, 0.07), 0.46, 1.05, vec(0.16, 0.30, 0.17))
    bracket(k, sides["east"][0], 14.95 - v0 + 0.9, 1.42)
    candle(zone, sides["east"][0].on(14.95 - v0 + 0.9, 1.42, 0.10), 300_000)


def pell(zone):
    """Jonet, a cook without a kitchen: a narrow room over the passage, with her spoons on the wall."""
    k = zone.always
    sides = neighbour(zone, "pell", vec(0.62, 0.52, 0.33), OCHRE * 0.75, WINE, {})
    room = ROOMS["pell"]
    u0, u1, v0, v1 = room
    floor(k, room, "v")
    ceiling(k, room, "u")
    bed(k, place(u0 + 0.02, 0, v1 - 0.02, 90), 1.9, 0.88, OCHRE * 0.8, (WINE, BONE))
    chest(k, place(u0 + 0.02, 0, v0 + 1.35, 90), 0.95, 0.42, 0.48, OCHRE * 0.8)
    k.stool(place(10.4, 0, 11.2))
    w, long, along = sides["west"]
    a = along(v0 + 1.9)
    k.beam(w.at(a - 0.9, 1.66, 0.015), w.at(a + 0.5, 1.66, 0.015), 0.03, 0.08, WORN * 0.6, chip=0.006, cut=0.6)
    for j in range(8):
        x = a - 0.8 + 0.17 * j
        long_ = 0.30 + 0.05 * ((j * 3) % 4)
        k.pole(w.at(x, 1.66, 0.045), w.at(x, 1.66 - long_, 0.045), 0.009, vec(0.9, 0.62, 0.36), n=5, thin=0.9)
        k.tint(k.clay, vec(0.30, 0.19, 0.10) * k.r.uniform(0.8, 1.5), 0.05)
        k.lathe(k.clay, w.on(x, 1.66 - long_ - 0.035, 0.045, pitch=-90), [(0.0, -0.016), (0.032 + 0.006 * (j % 3), -0.004), (0.030, 0.006), (0.0, -0.004)], 9)
    vine(k, sides["front"][0], (0.3, 1.6), 1.45, WINE, GREEN)
    bracket(k, sides["front"][0], 1.0, 1.62)
    candle(zone, sides["front"][0].on(1.0, 1.62, 0.10), 240_000)


# ------------------------------------------------------------------------------------------------- the room to let
# Where the things in it stand, which the game asks for too (`loft.rs`).
BED = (15.0, 16.08, 24.66, 26.84)
CHEST = (15.02, 15.60, 22.60, 23.90)
TABLE = (18.80, 19.53, 23.50, 24.85)
TABLE_TOP = 0.74
SHELF = (17.55, 19.40, 1.42, 0.25)
BREAST = (15.45, 17.35, 26.90)


def chamber(zone):
    """A painter lodged here who could not pay, and so he painted. The boards over the bed are the night, the bed has
    oxen on it, and the grate in the chimney has the light of the fire in the taproom below."""
    k = zone.always
    room = ROOMS["chamber"]
    u0, u1, v0, v1 = room
    sides = neighbour(zone, "chamber", vec(0.68, 0.56, 0.33), RED * 0.62, BONE, dict(front=(0.1, 2.35, 4.45), end=(0.1, 4.45), west=(0.1, 2.5, 6.25), east=(0.1, 2.25, 4.1, 6.25)))
    floor(k, room, "v", BOARDS * 1.08)
    ceiling(k, room, "u", TIMBER * 1.1, NIGHT * 1.5)
    stars(k, room)
    vine(k, sides["front"][0], (1.95, 4.3), 1.17, GREEN, RED)
    w, _, along = sides["east"]
    vine(k, w, (along(23.3), along(27.45)), 1.17, GREEN, RED)
    w, _, along = sides["west"]
    vine(k, w, (along(24.5), along(21.35)), 1.17, GREEN, RED)
    box_bed(k)
    chimney(zone)
    chest(k, place(CHEST[0], 0, CHEST[3], 90), CHEST[3] - CHEST[2], CHEST[1] - CHEST[0], 0.58, BLUE * 0.9)
    # Flowers on its front, in the hand of the same painter.
    f = place(CHEST[1] + 0.001, 0, CHEST[3], 90)
    for x in (0.47, 0.83):
        sun(k, f, x, 0.32, 0.075, [GOLD, BONE][x > 0.5], 7, 0.006)
    # The table stands under nothing but the wall beside the window, with room for what one owns.
    f = place(TABLE[0], 0, TABLE[2])
    wide, long = TABLE[1] - TABLE[0], TABLE[3] - TABLE[2]
    k.board(f.on(wide, 0, 0, turn=-90), (0, long), (0, wide), TABLE_TOP, planks=3, base=WORN * 1.25)
    for x in (0.08, wide - 0.08):
        for z in (0.10, long - 0.10):
            k.beam(f.at(x, 0, z), f.at(x, TABLE_TOP - 0.05, z), 0.07, 0.07, on_oak(GREEN * 1.1), up=f.x, chip=0.006)
    for z in (0.10, long - 0.10):
        k.beam(f.at(0.08, 0.16, z), f.at(wide - 0.08, 0.16, z), 0.04, 0.05, on_oak(GREEN), chip=0.004)
    k.beam(f.at(wide / 2, 0.16, 0.10), f.at(wide / 2, 0.16, long - 0.10), 0.05, 0.05, on_oak(GREEN), chip=0.004)
    k.solid(f, (0, wide), (0, long), (0, TABLE_TOP))
    k.stool(place(18.42, 0, 24.15))
    w, _, along = sides["end"]
    a, b = sorted((along(SHELF[0]), along(SHELF[1])))
    shelf(k, w, (a, b), SHELF[2], SHELF[3])
    rug(k, place(17.35, 0, 24.35, 8), 0.95, 0.62)
    # A stand with a jug and a basin between the door and the window.
    f = place(18.95, 0, 21.24)
    k.board(f, (0, 0.56), (0, 0.44), 0.76, planks=2, base=WORN)
    for x in (0.05, 0.51):
        for z in (0.05, 0.39):
            k.beam(f.at(x, 0, z), f.at(x, 0.73, z), 0.045, 0.045, WORN * 0.7, up=f.x, chip=0.004)
    k.solid(f, (0, 0.56), (0, 0.44), (0, 0.78))
    k.bowl(f.on(0.19, 0.76, 0.22), 0.16, 0.085, BONE * 0.95, full=vec(0.16, 0.19, 0.20))
    k.jug(f.on(0.45, 0.76, 0.20), 0.07, 0.22, BLUE)
    w, _, along = sides["front"]
    pegs(k, w, (along(17.05), along(18.6)), 1.62, 5)
    w, _, along = sides["east"]
    x = along(25.15)
    bracket(k, w, x, 1.40)
    candle(zone, w.on(x, 1.40, 0.10), 420_000, 0.13, 0.020)
    # The handle that the curtain of the window would have, if the last one had not taken it along.
    k.pole(w.at(along(21.85), HEAD + 0.19, 0.10), w.at(along(23.2), HEAD + 0.19, 0.10), 0.011, IRON, k.iron, 6, 1.0)
    curtain(k, w.on(0, 0, 0.10), (along(23.06), along(23.24)), HEAD + 0.18, 0.72, RED * 0.95, 7)


def stars(k, room):
    """Gold on the blue boards between the joists, thicker over the bed, and one great sun."""
    u0, u1, v0, v1 = room
    r = np.random.default_rng(1204)
    w = place(u0, HIGH - 0.003, v0, 0, pitch=90)
    look = w.z @ UP
    # A frame that looks down, with X along the front.
    if look > 0:
        w = place(u0, HIGH - 0.003, v1, 0, pitch=-90)
    n = max(1, round((v1 - v0) / 0.72))
    joists = [v0 + (v1 - v0) * (j + 0.5) / n for j in range(n)]
    down = lambda u, v: ((HOUSE.at(u, HIGH, v) - w.o) @ w.x, (HOUSE.at(u, HIGH, v) - w.o) @ w.y)
    for _ in range(150):
        u, v = r.uniform(u0 + 0.1, u1 - 0.1), v0 + (v1 - v0 - 0.2) * r.uniform(0, 1) ** 0.7 + 0.1
        size = r.choice((0.022, 0.030, 0.045), p=(0.5, 0.35, 0.15))
        if min(abs(v - j) for j in joists) < 0.065 + size:
            continue
        sun(k, w, *down(u, v), size, GOLD * r.uniform(0.7, 1.1), int(r.choice((5, 6))), 0.0)
    bay = (joists[-2] + joists[-3]) / 2
    sun(k, w, *down(17.3, bay), 0.25, GOLD * 1.1, 12, 0.001)
    flat(k, w, [(a + 0.085 * cos(q), b + 0.085 * sin(q)) for a, b in [down(17.3, bay)] for q in np.linspace(0, 2 * pi, 15)[:-1]], vec(0.80, 0.52, 0.13), 0.002)


def box_bed(k):
    """A bed like a little house against the yard wall. It looks to the window, and has a curtain."""
    u0, u1, v0, v1 = BED
    high = 2.02
    frame_, panel = on_oak(GREEN * 1.05), on_oak(OCHRE * 0.9)
    f = place(u1, 0, v1, 90)  # X from the chimney towards the door, and Z out into the room.
    long, deep = v1 - v0, u1 - u0
    inner = f.on(0, 0, -deep)
    # Its back, its two ends and its roof, all boards.
    for j in range(8):
        a, b = long * j / 8, long * (j + 1) / 8
        k.plain(k.oak, inner, (a + 0.003, b - 0.003), (0.30, high - 0.06), (0.02, 0.04), BOARDS * k.r.uniform(0.75, 0.95), skip="blrud")
    for x, s in ((0.0, 1), (long, -1)):
        k.plain(k.oak, f, sorted((x, x + s * 0.045)), (0.0, high), (-deep + 0.01, -0.02), frame_ * 0.9, skip="b", grain=1)
    k.plain(k.oak, f, (0, long), (high - 0.05, high), (-deep, -0.01), frame_ * 0.8, skip="b", grain=0)
    # The front: posts, a board below with the two oxen, and a cornice with a vine.
    for x in (0.05, long - 0.05):
        k.beam(f.at(x, 0, -0.03), f.at(x, high, -0.03), 0.10, 0.10, frame_, up=f.z, chip=0.010, cut=0.8)
    low = 0.56
    # Whoever lies there sees them from behind as well, and oak is only drawn from before.
    k.plain(k.oak, f, (0.1, long - 0.1), (0.04, low - 0.04), (-0.055, -0.025), panel, skip="ud", grain=0)
    k.beam(f.at(0.1, low - 0.02, -0.03), f.at(long - 0.1, low - 0.02, -0.03), 0.09, 0.06, frame_, chip=0.008, cut=0.7)
    k.beam(f.at(0.1, 0.05, -0.03), f.at(long - 0.1, 0.05, -0.03), 0.08, 0.10, frame_ * 0.9, chip=0.006, cut=0.7)
    for x, side in ((long * 0.28, 1), (long * 0.72, -1)):
        ox(k, f, x, 0.315, 0.20, WINE, z=-0.021, side=side)
    sun(k, f, long / 2, 0.32, 0.11, GOLD * 1.1, 10, -0.021)
    k.plain(k.oak, f, (-0.04, long + 0.04), (high - 0.24, high - 0.02), (-0.045, 0.012), on_oak(WINE * 1.5), grain=0)
    k.beam(f.at(-0.06, high + 0.005, -0.02), f.at(long + 0.06, high + 0.005, -0.02), 0.13, 0.05, frame_, chip=0.010, cut=0.8)
    vine(k, f.on(0, 0, 0.010), (0.1, long - 0.1), high - 0.13, GREEN * 1.5, GOLD, high=0.035, step=0.23)
    bedding(k, f.on(0.05, 0, -deep + 0.05), (0.0, long - 0.1), (0.0, deep - 0.12), 0.44, RED * 0.85, (GOLD * 0.9, BLUE * 1.3))
    # The sky goes on over whoever lies there.
    w = f.on(0, high - 0.052, -deep, pitch=90)
    w = w if w.z @ UP < 0 else f.on(0, high - 0.052, 0, pitch=-90)
    k.plain(k.oak, f, (0.05, long - 0.05), (high - 0.056, high - 0.050), (-deep + 0.02, -0.05), on_oak(NIGHT * 1.6), skip="ubflr", grain=0)
    r = np.random.default_rng(77)
    for _ in range(26):
        q = f.at(r.uniform(0.15, long - 0.15), high - 0.057, r.uniform(-deep + 0.12, -0.15))
        sun(k, w, (q - w.o) @ w.x, (q - w.o) @ w.y, r.choice((0.018, 0.026)), GOLD, 5, (q - w.o) @ w.z)
    # The curtain is drawn back to the foot.
    k.pole(f.at(0.1, high - 0.27, -0.045), f.at(long - 0.1, high - 0.27, -0.045), 0.011, IRON, k.iron, 6, 1.0)
    curtain(k, f.on(0, 0, -0.045), (long - 0.46, long - 0.11), high - 0.27, low + 0.02, RED, 9)
    k.solid(f, (0, long), (-deep, 0.0), (0, high))


def curtain(k, f, x, top, foot, colour, folds):
    """Cloth on rings, pushed together in deep folds."""
    m, n = k.clay, folds * 4
    at = lambda s, t: (x[0] + (x[1] - x[0]) * s, top + (foot - top) * t, 0.030 * sin(2 * pi * folds / 2 * s) * (0.75 + 0.25 * t) + 0.006 * sin(9 * s + 5 * t))
    rows = (0.0, 0.3, 0.6, 0.85, 1.0)
    for i in range(n):
        s0, s1 = i / n, (i + 1) / n
        k.tint(m, colour * (1 + 0.28 * sin(2 * pi * folds / 2 * (s0 + s1) / 2)), 0.02)
        for a, b in zip(rows, rows[1:]):
            q = [at(s0, a), at(s1, a), at(s1, b), at(s0, b)]
            slope = lambda s: 0.030 * pi * folds * cos(2 * pi * folds / 2 * s) / (x[1] - x[0])
            m.face([f.at(*p) for p in q], f.z, [(0, 0)] * 4, [f.way(-slope(s) * 0.5, 0, 1) for s in (s0, s1, s1, s0)])
            m.face([f.at(p[0], p[1], p[2] - 0.006) for p in q], -f.z, [(0, 0)] * 4, [f.way(slope(s) * 0.5, 0, -1) for s in (s0, s1, s1, s0)])
    for j in range(folds):
        k.pole(f.at(x[0] + (x[1] - x[0]) * (j + 0.5) / folds, top + 0.018, -0.004), f.at(x[0] + (x[1] - x[0]) * (j + 0.5) / folds, top - 0.018, 0.004), 0.016, IRON, k.iron, 6, 1.0)


def rug(k, f, a, b):
    """Rags braided and sewn in an oval, every round another shirt."""
    rings, n = 9, 40
    tones = (RED, BONE * 0.8, BLUE, GOLD * 0.8, GREEN, WINE, BONE * 0.7, BLUE * 1.4, OCHRE)
    spot = lambda q, j: f.at(a * (1 - j / rings) * cos(q), 0.012, b * (1 - j / rings) * sin(q)) if j < rings else f.at(0, 0.012, 0)
    for j in range(rings):
        for i in range(n):
            p, q = 2 * pi * i / n, 2 * pi * (i + 1) / n
            k.tint(k.clay, tones[j % len(tones)] * (1.1 if (i + j) % 2 else 0.85), 0.05)
            k.clay.face([spot(p, j), spot(q, j), spot(q, j + 1), spot(p, j + 1)][:4 if j < rings - 1 else 3], UP, [(0, 0)] * (4 if j < rings - 1 else 3))
    k.tint(k.clay, WINE * 0.6, 0.02)
    for i in range(n):
        p, q = 2 * pi * i / n, 2 * pi * (i + 1) / n
        edge = lambda t, y: f.at(a * 1.005 * cos(t), y, b * 1.005 * sin(t))
        k.clay.face([edge(p, 0.0), edge(q, 0.0), edge(q, 0.013), edge(p, 0.013)], f.way(cos(p), 0.1, sin(p)), [(0, 0)] * 4)


def chimney(zone):
    """The flue from the hearth below goes up here and keeps the wall warm. Behind a grate in it one sees the glow."""
    k = zone.always
    u0, u1, v0 = BREAST
    v1 = ROOMS["chamber"][3]
    w = place(u1, 0, v0, 180)
    wide = u1 - u0
    mid, half, low, top = wide * 0.5, 0.24, 0.30, 0.72
    hole = (mid - half, mid + half, low, top)
    k.panel(w, wide, HIGH + LAP, [hole], on_lime(vec(0.66, 0.55, 0.36)), z=0.0, step=0.4, grime=0.8)
    # Its two sides.
    for f in (HOUSE.on(u1, 0, v1, turn=90), HOUSE.on(u0, 0, v0, turn=-90)):
        k.panel(f, v1 - v0, HIGH + LAP, (), on_lime(vec(0.66, 0.55, 0.36)), z=0.0, step=0.4, grime=0.8)
        k.batten(f, (0, 0.05), (v1 - v0, 0.05), 0.10, TIMBER * 0.5, thick=0.03)
    # A mantel with room for a few small things, on two stones.
    k.beam(w.at(-0.08, 1.20, 0.07), w.at(wide + 0.08, 1.20, 0.07), 0.24, 0.07, WORN * 0.9, chip=0.012, cut=0.6)
    for x in (0.16, wide - 0.16):
        k.block(w, (x - 0.06, x + 0.06), (1.00, 1.165), (-0.02, 0.13), vec(0.62, 0.56, 0.46), 0.012)
    sun(k, w, mid, 1.78, 0.34, GOLD * 0.95, 16)
    flat(k, w, [(mid + 0.13 * cos(q), 1.78 + 0.13 * sin(q)) for q in np.linspace(0, 2 * pi, 19)[:-1]], vec(0.82, 0.55, 0.15), 0.006)
    for s in (-1, 1):
        flat(k, w, [(mid + s * 0.042 + 0.012 * cos(q), 1.80 + 0.012 * sin(q)) for q in np.linspace(0, 2 * pi, 8)[:-1]], SOOT, 0.007)
    for a, b in zip(np.linspace(-0.055, 0.055, 7), np.linspace(-0.055, 0.055, 7)[1:]):
        y = lambda x: 1.735 + 6.0 * x * x
        flat(k, w, [(mid + a, y(a) - 0.005), (mid + b, y(b) - 0.005), (mid + b, y(b) + 0.005), (mid + a, y(a) + 0.005)], SOOT, 0.007)
    # The grate: stones round it, soot behind it, and the red light from below.
    stone = vec(0.52, 0.47, 0.40)
    k.block(w, (mid - half - 0.14, mid - half), (low - 0.02, top), (-0.12, 0.035), stone, 0.012)
    k.block(w, (mid + half, mid + half + 0.14), (low - 0.02, top), (-0.12, 0.035), stone, 0.012)
    k.block(w, (mid - half - 0.16, mid + half + 0.16), (top, top + 0.13), (-0.12, 0.045), stone * 0.95, 0.012)
    k.block(w, (mid - half - 0.16, mid + half + 0.16), (low - 0.12, low), (-0.12, 0.075), stone * 0.9, 0.012)
    k.tint(k.clay, SOOT * 0.8, 0.0)
    back = -0.42
    for q, way in (
        (((mid - half, low, 0), (mid - half, top, 0), (mid - half, top, back), (mid - half, low, back)), w.x), (((mid + half, low, 0), (mid + half, top, 0), (mid + half, top, back), (mid + half, low, back)), -w.x),
        (((mid - half, low, back), (mid + half, low, back), (mid + half, top, back), (mid - half, top, back)), w.z), (((mid - half, top, 0), (mid + half, top, 0), (mid + half, top, back), (mid - half, top, back)), -w.y)):
        k.clay.face([w.at(*p) for p in q], way, [(0, 0)] * 4)
    # The draught is red where it comes up, and nearly nothing under the top.
    m = k.glow
    for j in range(5):
        a, b = (low + (top - low) * (j + e) / 5 for e in (0, 1))
        tone = lambda y: vec(0.95, 0.24, 0.045) * max(0.0, 1 - (y - low) / (top - low)) ** 1.5 + vec(0.05, 0.010, 0.003)
        m.brush = vec(1, 1, 1)
        m.face([w.at(mid - half, a, back + 0.01), w.at(mid + half, a, back + 0.01), w.at(mid + half, b, back + 0.01), w.at(mid - half, b, back + 0.01)], w.z, [(0, 0)] * 4, tones=[tone(a), tone(a), tone(b), tone(b)])
    m.face([w.at(mid - half, low + 0.004, back), w.at(mid + half, low + 0.004, back), w.at(mid + half, low + 0.004, 0), w.at(mid - half, low + 0.004, 0)], UP, [(0, 0)] * 4, tones=[vec(1.5, 0.45, 0.09), vec(1.5, 0.45, 0.09), vec(0.5, 0.11, 0.02), vec(0.5, 0.11, 0.02)])
    for j in range(9):
        x = mid - half + 2 * half * (j + 0.5) / 9
        k.pole(w.at(x, low, -0.03), w.at(x, top, -0.03), 0.009, IRON, k.iron, 6, 1.0, ends=False)
    for y in (low + 0.12, top - 0.10):
        k.beam(w.at(mid - half, y, -0.03), w.at(mid + half, y, -0.03), 0.012, 0.03, IRON, m=k.iron, chip=0, ends=False)
    k.light(w.at(mid, low + 0.20, 0.05), 0.12, 210_000, True)
    k.solid(HOUSE, (u0, u1), (v0, v1), (0, HIGH))


# ------------------------------------------------------------------------------------------------- what stops a body
def hollows(sill=0.10):
    """All that is air up there, as boxes of (u from, u to, y from, y to, v from, v to) over the floor of the loft. One
    can lean out of a window, but not fall out of it: so much of the hole stops a body."""
    u0, u1 = HALL
    out = [(u0, u1, LANDING, HIGH, FOOT, FIRST)]
    for j in range(1, STEPS + 1):
        out.append((u0, u1, LANDING + RISE * j, HIGH, FIRST + GOING * (j - 1), FIRST + GOING * j))
    out += [(u0, u1, 0.0, HIGH, TOP, END), (*TURN[:2], 0.0, HIGH, TURN[2], END)]
    out += [(a, b, 0.0, HIGH, c, d) for a, b, c, d in ROOMS.values()]
    out.append((STAIR_WALL, u0, LANDING, LANDING + DOOR + 0.1, *STAIR_DOOR))
    for name, (which, a, b) in DOORS.items():
        gap = dict(east=(u1, ROOMS["mere"][0]), west=(ROOMS["pell"][1], u0), end=(END, ROOMS["chamber"][2]))[which]
        out.append((a, b, 0.0, DOOR, *gap) if which == "end" else (*gap, 0.0, DOOR, a, b))
    out += [(ROOMS[name][1], OUTSIDE - sill, SILL, HEAD, a, b) for name, (a, b) in WINDOWS.items()]
    return out


def loft_leaf(shut=("mere", "pell", "dunn")):
    """The leaves of the doors as the game hangs them, for the pictures: corners, faces and colour of every board."""
    out = {}
    for name, (which, a, b) in DOORS.items():
        at_ = dict(east=(HALL[1] + ROOMS["mere"][0]) / 2, west=(HALL[0] + ROOMS["pell"][1]) / 2, end=(END + ROOMS["chamber"][2]) / 2)[which]
        boards = []
        for j in range(5):
            lo, hi = (a + 0.03 + (b - a - 0.06) * (j + e) / 5 for e in (0, 1))
            tone = PAINT[name] * (0.85 + 0.08 * (j * 3 % 4))
            if name in shut:
                box = (lo, hi, at_ - 0.03, at_ + 0.03) if which == "end" else (at_ - 0.03, at_ + 0.03, lo, hi)
            else:
                box = (b - 0.03, b + 0.03, at_ + lo - a, at_ + hi - a)
            u0, u1, v0, v1 = box
            p = [HOUSE.at(u, y, v) for v in (v0, v1) for y in (0.03, DOOR - 0.02) for u in (u0, u1)]
            boards.append((p, [(0, 1, 3, 2), (4, 5, 7, 6), (0, 1, 5, 4), (2, 3, 7, 6), (0, 2, 6, 4), (1, 3, 7, 5)], tone))
        out[name] = boards
    return out


def build():
    zones = [Zone(name, 2100 + 7 * j) for j, name in enumerate(("hall", "mere", "dunn", "pell", "chamber"))]
    hall, *rest = zones
    stair(hall)
    corridor(hall)
    at_the_door(hall)
    for zone, make in zip(rest, (mere, dunn, pell, chamber)):
        make(zone)
    return zones


if __name__ == "__main__":
    for zone in build():
        for part, k in (("always", zone.always), ("evening", zone.evening)):
            m = {name: len(b.i) for name, b in k.batches.items() if b.i}
            print(zone.name, part, m, "sum", sum(m.values()), "lights", len(k.lights), "solids", len(k.solids))
