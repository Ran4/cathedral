"""The stalls of the Wickmarket, each where it always stood, and what lies between them."""
from math import cos, pi, radians, sin

import numpy as np

from houses import ASH, BROWN, CREAM, MOSS, UMBER, goods
from works import BLACK, BOARD, CANVAS, HEMP, HONEY, IRON, OAK, STONE, TALLOW, UP, WAX, at, unit, vec

# As `stand_pose` in market_stalls.rs: the middle, the turn, and the room of each along its long side and
# its short one, where two of them share ground.
STALLS = {
    "01": (-12.931, 259.361, -2.27, 5.0, 2.8, 0.0),
    "02": (-3.646, 256.680, -18.07, 5.0, 2.8, 0.0),
    "03": (-42.725, 234.049, -11.03, 5.0, 2.8, 0.0),
    "04": (-42.572, 249.156, -2.30, 5.0, 2.8, 0.0),
    "05": (-30.087, 234.422, 14.98, 5.0, 1.52, 0.64),
    "06": (-15.525, 263.505, -0.66, 5.0, 2.8, 0.0),
    "07": (-10.472, 227.084, 8.62, 5.0, 2.8, 0.0),
    "08": (-34.446, 260.890, -7.11, 5.0, 2.8, 0.0),
    "09": (-30.064, 233.376, 3.86, 5.0, 1.52, -0.64),
    "10": (1.550, 254.368, -9.72, 5.0, 2.36, -0.22),
    "11": (11.862, 251.614, 10.54, 5.0, 2.36, -0.22),
    "12": (-29.132, 267.596, -12.89, 5.0, 2.8, 0.0),
    "osanne": (12.6, 245.0, -8.0, 5.2, 3.0, 0.0),
}


def spot(name):
    x, z, turn, wide, deep, off = STALLS[name]
    return at(x, z, turn).on(0, 0, off), wide, deep


def posts(k, f, wide, deep, high, back=None, r=0.13):
    for x in (-wide / 2 + 0.12, wide / 2 - 0.12):
        for z in (-deep / 2 + 0.12, deep / 2 - 0.12):
            k.post(f, x, z, (0, back if back and z < 0 else high), r, OAK, lean=0.03, chip=0.012, cut=1.5)


def cover(k, f, wide, deep, low, high):
    """Nobody who stands below or before the counter sees the sky through it, and nobody flies through. The counters have the
    solids of the plan."""
    k.solid(f, (-wide / 2 - 0.1, wide / 2 + 0.1), (-deep / 2 - 0.1, deep / 2 + 0.35), (low, high))


def booth(k, f, wide, deep, tiles=MOSS, ware="tapers", ridge=1.15, high=2.45):
    """A little house of boards with a steep roof, open to the front over its counter."""
    r = k.r
    posts(k, f, wide, deep, high)
    x0, x1, z0, z1 = -wide / 2 + 0.05, wide / 2 - 0.05, -deep / 2 + 0.05, deep / 2 - 0.05
    for g, long in ((f.on(x1, 0, z0, turn=180), x1 - x0), (f.on(x0, 0, z0, turn=-90), z1 - z0), (f.on(x1, 0, z1, turn=90), z1 - z0)):
        x = 0.0
        while x < long:
            b = min(r.uniform(0.18, 0.3), long - x)
            up = high if long > deep else (1.05 if (x if g.z @ f.x > 0 else long - x) < deep * 0.45 else high)
            for z, way in ((0.0, 1), (-0.03, -1)):
                k.tint(k.oak, BOARD * (0.8 if way > 0 else 0.5), 0.2)
                k.oak.quad(g.at(x + 0.004, 0.05, z), g.at(x + b - 0.004, 0.05, z), g.at(x + b - 0.004, up, z), g.at(x + 0.004, up, z), normal=g.z * way)
            x += b
    for z in (-deep / 2 + 0.12, deep / 2 - 0.12):
        k.beam(f.at(-wide / 2 - 0.2, high, z), f.at(wide / 2 + 0.2, high, z), 0.13, 0.15, OAK, chip=0.01)
    s = f.on(0, 0, 0, turn=90)
    half = deep / 2 + 0.35
    for e in (-1, 1):
        k.slope(s, (e * half, high - 0.18), (0, high + ridge), (-wide / 2 - 0.3, wide / 2 + 0.3), tiles, 0.05, step=0.9, thick=0.06)
    k.ridge(s, 0, high + ridge, (-wide / 2 - 0.32, wide / 2 + 0.32), sag=0.05)
    cover(k, f, wide, deep, high, high + ridge * 0.6)
    for x, way in ((x0, -1), (x1, 1)):
        q = [(-deep / 2, high), (deep / 2, high), (0, high + ridge - 0.1)]
        for off, side in ((0, way), (-0.03 * way, -way)):
            k.tint(k.oak, BOARD * (0.75 if side == way else 0.4), 0.1)
            k.oak.face([f.at(x + off, y, z) for z, y in q], f.x * side, [(z, -y) for z, y in q])
    t = f.on(0, 0, deep / 2 - 0.5)
    k.table(t, wide - 0.5, 0.75, 0.92, solid=False)
    goods(k, t, wide - 0.6, 0.72, 0.92, ware, lit=0.35)
    shelf = f.on(0, 0, -deep / 2 + 0.28)
    for y in (1.2, 1.7):
        k.beam(shelf.at(-wide / 2 + 0.2, y, 0), shelf.at(wide / 2 - 0.2, y, 0), 0.3, 0.04, OAK, chip=0, ends=False)
        x = -wide / 2 + 0.35
        while x < wide / 2 - 0.35:
            rr = r.uniform(0.08, 0.13)
            k.cake(shelf.on(x, y + 0.02, 0), rr, r.uniform(0.1, 0.24), WAX if r.random() < 0.7 else HONEY)
            x += 2 * rr + r.uniform(0.04, 0.3)
    k.broach(f.at(-wide / 2 + 0.25, high - 0.12, deep / 2 - 0.2), f.at(wide / 2 - 0.25, high - 0.12, deep / 2 - 0.2), int(wide / 0.13), 0.55, 0.018)


def sheet(k, f, wide, deep, dye, ware="wax", front=2.62, back=3.15, lit=False):
    """A counter below one sloping sheet of canvas on spars."""
    r = k.r
    posts(k, f, wide, deep, front, back, 0.10)
    g = f.on(-wide / 2, 0, -deep / 2 + 0.1)
    k.awning(g, wide, deep + 0.25, back, front, dye, poles=False, torn=0.12, sag=0.24)
    cover(k, f, wide, deep, front, back)
    for x in (-wide / 2 + 0.12, wide / 2 - 0.12):
        k.rope([f.at(x, front - 0.05, deep / 2 - 0.1), f.at(x * 1.0, 1.0, deep / 2 - 0.12)], 0.011, HEMP)
    t = f.on(0, 0, deep / 2 - 0.62)
    k.table(t, wide - 0.45, 0.85, 0.88, solid=False)
    goods(k, t, wide - 0.6, 0.8, 0.88, ware, lit=0.35)
    if lit:
        k.lamp(f.on(wide * 0.28, front, deep / 2 - 0.55), 0.17)
    b = f.on(0, 0, -deep / 2 + 0.42)
    k.table(b, wide * 0.55, 0.55, 0.62, solid=False, drips=False)
    goods(k, b, wide * 0.5, 0.5, 0.62, "wax")
    k.broach(f.at(-wide / 2 + 0.2, front - 0.1, 0.1), f.at(wide / 2 - 0.2, front - 0.1, 0.1), int(wide / 0.15), 0.5, 0.017)


def island(k, f, wide, deep, tiles=BROWN):
    """A hot-work island: the fire, the kettle and the rack of the dipper, now and then below a roof."""
    if tiles is not None:
        shelter(k, f, wide, deep, tiles)
    # The one below a roof stands behind the row, where its light is not seen.
    dipping(k, f, wide, deep, 1.2 if tiles is None else 0)


def shelter(k, f, wide, deep, tiles):
    posts(k, f, wide * 0.92, deep, 2.85, r=0.15)
    s = f.on(0, 0, 0, turn=90)
    for e in (-1, 1):
        k.slope(s, (e * (deep / 2 + 0.3), 2.62), (0, 3.85), (-wide / 2 - 0.05, wide / 2 + 0.05), tiles, 0.05, step=0.9, thick=0.06)
    k.ridge(s, 0, 3.85, (-wide / 2 - 0.08, wide / 2 + 0.08), sag=0.05)
    cover(k, f, wide, deep, 2.7, 3.4)
    for z in (-deep / 2 + 0.12, deep / 2 - 0.12):
        k.beam(f.at(-wide / 2, 2.78, z), f.at(wide / 2, 2.78, z), 0.14, 0.16, OAK, chip=0.012)
    for x in (-wide * 0.46 + 0.12, wide * 0.46 - 0.12):
        k.beam(f.at(x, 2.8, -deep / 2), f.at(x, 2.8, deep / 2), 0.14, 0.15, OAK, chip=0.012)
        k.beam(f.at(x, 2.85, 0), f.at(x, 3.75, 0), 0.12, 0.12, OAK, up=f.z, chip=0)
    k.broach(f.at(-wide / 2 + 0.4, 2.62, deep / 2 - 0.12), f.at(wide / 2 - 0.4, 2.62, deep / 2 - 0.12), 26, 0.6, 0.02)


def dipping(k, f, wide, deep, strong=1.2):
    k.hearth(f.on(-0.75, 0, 0), 1.7, 1.35, 0.64, 0.52, WAX, solid=False, strong=strong, smoke=0.62 if strong else 0.42)
    # The frame that the dipper turns: every arm carries a rod of tapers.
    k.pole(f.at(1.25, 0, 0), f.at(1.25, 2.0, 0), 0.06, OAK, n=8)
    for a in range(6):
        c, s_ = cos(pi * a / 3), sin(pi * a / 3)
        k.pole(f.at(1.25, 1.9, 0), f.at(1.25 + 0.72 * c, 1.86, 0.72 * s_), 0.022, OAK, n=5, thin=1.0)
        q = f.on(1.25 + 0.7 * c, 1.8, 0.7 * s_, turn=90 - 60 * a)
        k.broach(q.at(-0.3, 0, 0), q.at(0.3, 0, 0), 8, 0.5, 0.016)
    k.barrel(f.on(wide / 2 - 0.45, 0, -deep / 2 + 0.5), 0.3, 0.8, OAK, full=TALLOW * 0.85, solid=False)
    k.barrel(f.on(-wide / 2 + 0.4, 0, deep / 2 - 0.45), 0.33, 0.86, OAK * 1.1, solid=False)
    k.basket(f.on(-wide / 2 + 0.45, 0, -deep / 2 + 0.45), 0.32, 0.44, full="tapers")


def trestles(k, f, wide, deep):
    """No roof, only a long board, a rack of candles and tubs."""
    t = f.on(0, 0, deep * 0.12)
    k.table(t, wide - 0.4, 0.95, 0.86, solid=False)
    goods(k, t, wide - 0.6, 0.9, 0.86, "tapers", lit=0.35)
    for x in (-wide / 2 + 0.15, 0.0, wide / 2 - 0.15):
        k.post(f, x, -deep / 2 + 0.2, (0, 2.3), 0.09, OAK, lean=0.05, chip=0.01)
    for y in (2.2, 1.45):
        k.broach(f.at(-wide / 2 + 0.1, y, -deep / 2 + 0.2), f.at(wide / 2 - 0.1, y, -deep / 2 + 0.2), int(wide / 0.115), 0.58, 0.018)


def laden(k, f, wide, deep):
    """A cart that sells from its bed, with barrels and baskets beside it."""
    k.cart(f.on(-0.9, 0, 0), "wax", solid=False)
    k.barrel(f.on(1.95, 0, -0.75), 0.36, 0.95, OAK, solid=False)
    k.barrel(f.on(2.05, 0, 0.1), 0.33, 0.86, OAK * 1.1, full=HONEY, solid=False)
    k.basket(f.on(1.35, 0, 0.95), 0.33, 0.45, full="tapers")
    k.basket(f.on(2.15, 0, 0.95), 0.30, 0.38, full="wax")


def fruit(k, f, wide, deep, dye):
    """Somebody has to feed them all: baskets of apples and roots on a slanting board."""
    r = k.r
    posts(k, f, wide, deep, 2.62, 3.1, 0.10)
    k.awning(f.on(-wide / 2, 0, -deep / 2 + 0.1), wide, deep + 0.2, 3.1, 2.62, dye, poles=False, torn=0.12, sag=0.24)
    cover(k, f, wide, deep, 2.62, 3.1)
    t = f.on(0, 0, 0.35)
    k.table(t, wide - 0.4, 1.3, 0.72, solid=False, drips=False)
    for i in range(7):
        for j in range(2):
            g = t.on(-wide / 2 + 0.62 + i * 0.63, 0.73, -0.3 + j * 0.62)
            k.basket(g, 0.27, 0.2)
            tone = [(0.42, 0.07, 0.035), (0.34, 0.30, 0.06), (0.40, 0.20, 0.06), (0.32, 0.26, 0.16)][int(r.integers(4))]
            for _ in range(9):
                a, d = r.uniform(0, 2 * pi), 0.2 * r.random() ** 0.5
                k.tint(k.wax, vec(*tone), 0.25)
                s = r.uniform(0.038, 0.05)
                k.lathe(k.wax, g.on(d * cos(a), 0.13 + 0.05 * (1 - d / 0.2), d * sin(a)), [(s * 0.5, 0), (s, s * 0.9), (0, s * 1.8)], 6)


def build(k):
    f, w, d = spot("06")
    island(k, f, w, d, None)
    f, w, d = spot("01")
    sheet(k, f.on(turn=180), w, d, vec(0.68, 0.70, 0.73), "tapers", lit=True)
    f, w, d = spot("02")
    booth(k, f.on(turn=180), w, d, BROWN, "wax")
    f, w, d = spot("10")
    sheet(k, f.on(turn=180), w, d, vec(0.50, 0.46, 0.43), "wax")
    f, w, d = spot("11")
    booth(k, f.on(turn=0), w, d, MOSS, "tapers", 1.0)
    f, w, d = spot("osanne")
    sheet(k, f.on(turn=180), w, d, vec(0.78, 0.80, 0.84), "tapers", 2.66, 3.25)
    f, w, d = spot("08")
    island(k, f, w, d, BROWN)
    f, w, d = spot("12")
    booth(k, f.on(turn=180), w, d, BROWN, "wax", 1.2)
    f, w, d = spot("04")
    laden(k, f, w, d)
    f, w, d = spot("03")
    fruit(k, f, w, d, vec(0.52, 0.56, 0.50))
    f, w, d = spot("05")
    trestles(k, f, w, d)
    f, w, d = spot("09")
    sheet(k, f.on(turn=180), w, d, vec(0.60, 0.60, 0.62), "wax", 2.62, 2.95)
    between(k)


def moved(k):
    """The stall before the great stair. In the city that climbs it stands six metres to the side."""
    f, w, d = spot("07")
    fruit(k, f, w, d, vec(0.62, 0.58, 0.54))


def bothy(k, f, wide, deep, dye, ware="wax", tiles=None, solid=True, lit=False):
    """A seller who has no licence for a stall has a counter and a roof all the same."""
    r = k.r
    high = r.uniform(2.62, 2.72)
    for x in (-wide / 2 + 0.07, wide / 2 - 0.07):
        for z, y in ((-deep / 2 + 0.07, high + 0.42), (deep / 2 - 0.07, high)):
            k.pole(f.at(x, 0, z), f.at(x + r.uniform(-0.03, 0.03), y, z), 0.05, OAK * r.uniform(0.85, 1.2), n=6, thin=0.9)
    if tiles is None:
        k.awning(f.on(-wide / 2 - 0.1, 0, -deep / 2 - 0.05), wide + 0.2, deep + 0.4, high + 0.45, high, dye, poles=False, torn=0.12, sag=0.2)
    else:
        s = f.on(0, 0, 0, turn=90)
        k.slope(s, (-deep / 2 - 0.35, high - 0.02), (deep / 2 + 0.1, high + 0.62), (-wide / 2 - 0.15, wide / 2 + 0.15), tiles, 0.05, step=0.9, thick=0.06)
    cover(k, f, wide, deep, high, high + 0.45)
    t = f.on(0, 0, deep / 2 - 0.36)
    k.table(t, wide - 0.2, 0.62, 0.86, solid=False)
    goods(k, t, wide - 0.3, 0.58, 0.86, ware, lit=0.4)
    k.broach(f.at(-wide / 2 + 0.1, high - 0.1, deep / 2 - 0.12), f.at(wide / 2 - 0.1, high - 0.1, deep / 2 - 0.12), int(wide / 0.12), 0.5, 0.018)
    if lit:
        k.lamp(f.on(wide * 0.3, high - 0.08, deep / 2 - 0.45), 0.17)
    # Behind the counter hangs a cloth against the draught, and a shelf stands on crates.
    curtain(k, f.on(0, 0, -deep / 2 + 0.05), (-wide / 2 + 0.06, wide / 2 - 0.06), (0.42, high + 0.3), dye)
    k.barrel(f.on(-wide / 2 + 0.42, 0, -deep / 2 + 0.42), 0.27, 0.72, OAK, full=TALLOW * 0.85, solid=False)
    if solid:
        k.solid(f, (-wide / 2, wide / 2), (-deep / 2, deep / 2), (0, 1.9))


def curtain(k, f, x, y, dye):
    """A sheet of sacking that hangs from a line in folds, sewn of two widths. Its foot is dirty from the street."""
    r, m = k.r, k.cloth
    k.tint(m, dye * CANVAS * 1.35, 0.08)
    wide, high = x[1] - x[0], y[1] - y[0]
    n, seam, turn = max(8, round(wide / 0.14)), r.uniform(0.35, 0.65), r.uniform(0, 6)
    fold = lambda s: sin(s * wide * 13 + turn + 1.3 * sin(s * wide * 3.1 + turn))
    ts, tones = (0.0, 0.12, 0.55, 1.0), (0.80, 1.0, 1.0, 0.62)

    def spot(s, t):
        drop = 0.05 * abs(sin(pi * s * n / 4)) * (1 - t) + t * 0.05 * sin(s * wide * 4 + turn)
        return f.at(x[0] + wide * s, y[1] - high * t - drop, -0.05 * fold(s) * (0.35 + 0.65 * t) - 0.05 * t)

    for i in range(n):
        a, b = i / n, (i + 1) / n
        for (s, u), (t, v) in zip(zip(ts, tones), zip(ts[1:], tones[1:])):
            q = [spot(a, s), spot(b, s), spot(b, t), spot(a, t)]
            shade = lambda e: (1 + 0.22 * fold(e)) * (0.84 if a > seam else 1.0)
            m.face(q, -f.z, [(a * wide, s * high), (b * wide, s * high), (b * wide, t * high), (a * wide, t * high)], tones=[shade(a) * u, shade(b) * u, shade(b) * v, shade(a) * v])


def heap(k, places):
    """Baskets and tubs that somebody put down together."""
    r = k.r
    for x, z, rr, h, full in places:
        g = at(x, z)
        if full == "tub":
            k.barrel(g, rr, h, OAK * r.uniform(0.9, 1.2), full=[TALLOW * 0.85, HONEY, None][int(r.integers(3))])
        else:
            k.basket(g, rr, h, full=full)
            k.drum(g, rr, (0, h))


def between(k):
    """What stands about between them. Nobody has a way or a place where it stands."""
    r = k.r
    CLOTHS = vec(0.60, 0.58, 0.56), vec(0.74, 0.76, 0.78), vec(0.52, 0.48, 0.42), vec(0.66, 0.62, 0.52)
    # Two of them before the square opens, one on either side of the street from the gate, two more by the
    # cistern, and one against the wall of the workshop at the gate.
    bothy(k, at(-24.9, 258.9, 8), 2.5, 1.7, CLOTHS[0], "wax", lit=True)
    bothy(k, at(-11.95, 266.9, -14), 2.1, 1.7, CLOTHS[1], "tapers", lit=True)
    bothy(k, at(-11.3, 277.1, 180), 1.6, 1.0, CLOTHS[0], "wax")
    k.cart(at(-24.4, 261.9, 197), "wax")
    for x, z, size in ((-15.6, 265.2, 5.2), (-16.2, 261.4, 4.2), (-19.8, 268.5, 2.8), (-26.0, 268.6, 4.2), (-26.9, 251.4, 4.0), (-27.0, 247.8, 3.2), (-35.0, 259.0, 4.4), (-24.6, 257.2, 3.6),
                       (-6.4, 239.9, 4.0), (-7.4, 264.4, 3.4), (-12.9, 257.3, 4.2), (-3.2, 258.8, 3.8), (11.6, 249.5, 3.6)):
        k.spilt(x, z, size, r.uniform(0, 360))
    k.cart(at(-2.6, 263.45, 87), "sacks")  # In the open bay of the lower house, between its posts.
    heap(k, ((-27.0, 259.1, 0.36, 0.95, "tub"), (-27.1, 260.0, 0.32, 0.8, "tub"), (-27.0, 263.5, 0.36, 0.44, "rope"), (-27.35, 262.7, 0.30, 0.38, "tapers"),
             (-22.6, 268.4, 0.34, 0.9, "tub"), (-23.3, 268.0, 0.30, 0.4, "wax"), (-23.2, 268.8, 0.32, 0.42, "rope"),
             (-14.6, 265.4, 0.36, 0.46, "rope"), (-13.85, 265.35, 0.30, 0.4, "wax"), (-15.5, 265.4, 0.36, 0.95, "tub"),
             (-7.15, 256.0, 0.36, 0.95, "tub"), (-6.98, 256.75, 0.32, 0.8, "tub"),
             (-30.75, 246.6, 0.34, 0.44, "rope"), (0.3, 256.9, 0.34, 0.44, "tapers"), (4.75, 253.3, 0.36, 0.95, "tub"), (-39.4, 250.4, 0.36, 0.95, "tub"),
             (-33.1, 263.2, 0.36, 0.46, "rope"), (-6.9, 230.6, 0.34, 0.9, "tub")))
