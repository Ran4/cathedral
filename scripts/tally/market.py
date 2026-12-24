"""What lies on the common stalls of the city: apples in baskets, cheeses on a cloth, combs and cakes of
wax. src/city/market_stalls.rs has the stall itself and the fish, and lays these on it.

    uv run --no-project --with numpy python scripts/tally/market.py

prints how much there is. Metres from the middle of a stall, X along its counter. Both long sides are
turned to the public. The material has no picture: all colour and shade is in the corners.
"""
import sys
from math import cos, pi, sin
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True

from kit import UP, Frame, Kit, noise, unit, vec  # noqa: E402

# As in market_stalls.rs.
BOARD, RAIL, POST_X = 1.02, 2.15, 2.31
# The colours go into the pack this many times lighter, since it has them in steps of 1/64.
LIGHTER = 5.0
WITHY = vec(0.30, 0.20, 0.105)
WOOD = vec(0.17, 0.115, 0.070)
# Of each apple the side in the shade and the side that had the sun.
RED = (vec(0.30, 0.19, 0.045), vec(0.26, 0.030, 0.020))
DARK = (vec(0.17, 0.055, 0.025), vec(0.13, 0.014, 0.014))
GREEN = (vec(0.17, 0.21, 0.045), vec(0.25, 0.24, 0.055))
RUSSET = (vec(0.25, 0.19, 0.060), vec(0.27, 0.115, 0.040))
RINDS = [(vec(0.33, 0.215, 0.095), vec(0.43, 0.32, 0.155)), (vec(0.27, 0.195, 0.105), vec(0.38, 0.30, 0.18)), (vec(0.15, 0.10, 0.055), vec(0.235, 0.165, 0.090))]
PASTE = vec(0.50, 0.40, 0.205)
WAXEN = [(vec(0.285, 0.175, 0.055), vec(0.36, 0.235, 0.085)), (vec(0.36, 0.28, 0.145), vec(0.44, 0.36, 0.205)), (vec(0.20, 0.115, 0.038), vec(0.27, 0.165, 0.060))]


def shell(m, f, rings, n, colour, turn=(0.0, 2 * pi)):
    """Rings of (radius, height) round the Y of a frame, from the foot up, each corner with its own colour."""
    around = np.linspace(*turn, n + 1)
    p = [[(r * cos(a), y, r * sin(a)) for a in around] for r, y in rings]
    slope = []
    for i in range(len(rings)):
        (r0, y0), (r1, y1) = rings[max(i - 1, 0)], rings[min(i + 1, len(rings) - 1)]
        slope.append(unit(vec(y1 - y0, r0 - r1, 0)))
    m.brush = vec(1, 1, 1)
    for i in range(len(rings) - 1):
        for j in range(n):
            c = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            if rings[i + 1][0] < 1e-6:
                c = c[:3]
            if rings[i][0] < 1e-6:
                c = [c[0], *c[2:]]
            nn = [f.way(slope[a][0] * cos(around[b]), slope[a][1], slope[a][0] * sin(around[b])) for a, b in c]
            m.face([f.at(*p[a][b]) for a, b in c], sum(nn), [(0, 0)] * len(c), nn, [colour(vec(*p[a][b]), around[b]) for a, b in c])


def apple(k, at, r, skin, whole=False, stalk=False):
    """An apple that lies as it fell. Of those in a heap nobody sees the foot."""
    rnd = k.r
    f = Frame(at[0], at[2], rnd.uniform(0, 360), at[1]).on(pitch=rnd.uniform(-38, 38), roll=rnd.uniform(-38, 38))
    own = rnd.uniform(0.74, 1.14)
    sunny, share, seed = rnd.uniform(0, 2 * pi), rnd.uniform(-0.45, 0.5), int(rnd.integers(999))
    high = rnd.uniform(0.84, 0.98)

    def colour(p, a):
        t = np.clip(0.5 + share + 0.75 * cos(a - sunny) + 0.5 * float(noise([p * 22], seed)[0]), 0, 1)
        pit = np.clip(1 - np.hypot(p[0], p[2]) / (0.42 * r), 0, 1) * (p[1] > 0)
        return (skin[0] * (1 - t) + skin[1] * t) * own * (1 - 0.55 * pit)

    rings = [(0.78, -0.55), (1.0, 0.0), (0.80, 0.58), (0.34, 0.82), (0.0, 0.62)]
    if whole:
        rings = [(0.0, -0.86), (0.50, -0.88), *rings]
    shell(k.goods, f, [(a * r, b * r * high) for a, b in rings], 7, colour)
    if stalk:
        k.beam(f.at(0, 0.6 * r, 0), f.at(0.12 * r, 1.25 * r, 0.05 * r), 0.007, 0.007, vec(0.07, 0.042, 0.022), chip=0, m=k.goods)


def basket(k, x, z, skins, r=0.335, high=0.17):
    """A low basket of withies, heaped."""
    f, m, rnd, n, rows = Frame(x, z, k.r.uniform(0, 90), BOARD), k.goods, k.r, 16, 5
    base = WITHY * rnd.uniform(0.75, 1.1)
    m.brush = vec(1, 1, 1)
    for i in range(rows):
        t0, t1 = i / rows, (i + 1) / rows
        for j in range(n):
            a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
            c = [r * (0.80 + 0.20 * (t0 + t1) / 2) + (0.009 if (i + e) % 2 else -0.004) for e in (j, j + 1)]
            q = [f.at(c[0] * cos(a), high * t0, c[0] * sin(a)), f.at(c[1] * cos(b), high * t0, c[1] * sin(b)), f.at(c[1] * cos(b), high * t1, c[1] * sin(b)), f.at(c[0] * cos(a), high * t1, c[0] * sin(a))]
            nn = [f.way(cos(a), -0.55, sin(a)), f.way(cos(b), -0.55, sin(b)), f.way(cos(b), 0.65, sin(b)), f.way(cos(a), 0.65, sin(a))]
            over = [1.12 if (i + e) % 2 else 0.62 for e in (j, j + 1)]
            tone = rnd.uniform(0.86, 1.12)
            m.face(q, f.way(cos((a + b) / 2), 0, sin((a + b) / 2)), [(0, 0)] * 4, nn, [base * v * tone for v in (over[0] * 0.72, over[1] * 0.72, over[1], over[0])])
    # The brim, and the wall inside it.
    brim = [(r - 0.005, high - 0.018), (r + 0.022, high), (r + 0.016, high + 0.024), (r - 0.012, high + 0.022), (r - 0.024, high - 0.05)]
    shell(m, f, brim, n, lambda p, a: base * (0.80 + 0.30 * (round(a / (2 * pi) * n) % 2)))
    # Between the apples it is dark. Without a floor one saw the street through the basket.
    m.brush = vec(0.030, 0.018, 0.010)
    m.face([f.at((r - 0.02) * cos(2 * pi * j / n), high - 0.05, (r - 0.02) * sin(2 * pi * j / n)) for j in range(n)], UP, [(0, 0)] * n)
    size = 0.054
    spots = [(0.245, 0.0, 12), (0.135, 0.052, 6), (0.03, 0.098, 1)]
    for far, up, count in spots:
        for j in range(count):
            a = 2 * pi * (j + rnd.uniform(-0.16, 0.16)) / count + up * 9
            d = (far + rnd.uniform(-0.012, 0.012)) * r / 0.335
            y = BOARD + high - 0.012 + up + rnd.uniform(-0.008, 0.010)
            apple(k, (x + d * cos(a), y, z + d * sin(a)), size * rnd.uniform(0.90, 1.10), skins[int(rnd.integers(len(skins)))], stalk=rnd.random() < 0.22)


def loose(k, x, z, skin):
    apple(k, (x, BOARD + 0.052, z), 0.052, skin, whole=True, stalk=True)


def disc(k, f, r, high, colours, n=18, slice_=0.0, inside=PASTE):
    """A cheese or a cake of wax. `slice_` is the angle that somebody has cut out of it."""
    seed, own = int(k.r.integers(999)), k.r.uniform(0.86, 1.1)
    low, top = colours

    def colour(p, a):
        t = np.clip(0.5 + 0.8 * float(noise([p * 9], seed)[0]) + 0.5 * float(noise([p * 25], seed + 1)[0]), 0, 1)
        edge = np.clip((np.hypot(p[0], p[2]) / r - 0.82) / 0.18, 0, 1)
        return (low * (1 - t) + top * t) * own * (0.62 + 0.38 * np.clip(p[1] / (0.45 * high), 0, 1)) * (1 - 0.18 * edge)

    turn = (slice_, 2 * pi)
    sag = 0.018 * high
    shell(k.goods, f, [(r * 0.955, 0.0), (r * 1.0, high * 0.18), (r * 1.015, high * 0.52), (r * 0.985, high * 0.88), (r * 0.93, high), (r * 0.5, high - sag), (0.0, high - 2 * sag)], n if not slice_ else n - 3, colour, turn)
    if slice_:
        for a, way in ((slice_, -1), (0.0, 1)):
            out = f.way(-sin(a) * way, 0, cos(a) * way)
            # The paste is darker towards the rind.
            q = [(0, 0), (r * 0.80, 0), (r * 0.955, 0), (r * 1.01, high * 0.5), (r * 0.93, high), (r * 0.78, high), (0, high - 2 * sag)]
            mids = [(0.0, high * 0.5), (r * 0.82, high * 0.5)]
            at = lambda p: f.at(p[0] * cos(a), p[1], p[0] * sin(a))
            pale, rim = inside, inside * vec(0.72, 0.62, 0.48)
            for piece, tones in (([q[0], q[1], mids[1], mids[0]], [pale * 0.7, rim * 0.8, pale, pale]), ([mids[0], mids[1], q[5], q[6]], [pale, pale, rim, pale]),
                                 ([q[1], q[2], q[3], mids[1]], [rim * 0.8, low * 0.8, low, pale]), ([mids[1], q[3], q[4], q[5]], [pale, low, low, rim])):
                k.goods.brush = vec(1, 1, 1)
                k.goods.face([at(p) for p in piece], out, [(0, 0)] * 4, tones=tones)


def cloth(k, x, z, wide, deep):
    """Linen under the cheeses, with a fold or two."""
    seed = int(k.r.integers(999))
    us, vs = np.linspace(-wide / 2, wide / 2, 13), np.linspace(-deep / 2, deep / 2, 9)
    height = lambda u, v: BOARD + 0.004 + 0.012 * max(0.0, float(noise([(u * 3.1, 0, v * 1.3)], seed)[0]) + 0.25)
    crooked = lambda u, v: (u + 0.03 * float(noise([(v * 3, 1, u)], seed + 1)[0]), v + 0.03 * float(noise([(u * 3, 5, v)], seed + 2)[0]))
    k.goods.brush = vec(1, 1, 1)
    linen = vec(0.35, 0.28, 0.185)
    for a, b in zip(us, us[1:]):
        for c, d in zip(vs, vs[1:]):
            q, tones, nn = [], [], []
            for u, v in ((a, c), (a, d), (b, d), (b, c)):
                e = 0.02
                nn.append(unit(vec(height(u - e, v) - height(u + e, v), 2 * e, height(u, v - e) - height(u, v + e))))
                p, s = crooked(u, v)
                q.append(vec(x + p, height(u, v), z + s))
                tones.append(linen * (0.88 + 0.2 * float(noise([(u * 2, 3, v * 2)], seed + 3)[0])))
            k.goods.face(q, UP, [(0, 0)] * 4, nn, tones)


def comb(k, x, z, turn, wide=0.66, deep=0.44):
    """A comb in its tray. Some of its cells are still shut."""
    f, m, rnd = Frame(x, z, turn, BOARD), k.goods, k.r
    high = 0.075
    for a, b, c, d in ((-wide / 2 - 0.02, wide / 2 + 0.02, -deep / 2 - 0.02, -deep / 2), (-wide / 2 - 0.02, wide / 2 + 0.02, deep / 2, deep / 2 + 0.02), (-wide / 2 - 0.02, -wide / 2, -deep / 2, deep / 2), (wide / 2, wide / 2 + 0.02, -deep / 2, deep / 2)):
        k.plain(m, f, (a, b), (0, high), (c, d), WOOD * rnd.uniform(0.85, 1.15), skip="d")
    m.brush = vec(0.075, 0.030, 0.006)
    m.face([f.at(a, 0.030, b) for a, b in ((-wide / 2, -deep / 2), (wide / 2, -deep / 2), (wide / 2, deep / 2), (-wide / 2, deep / 2))], UP, [(0, 0)] * 4)
    size, y = 0.043, 0.056
    step = size * 3**0.5
    corner = [(cos(pi / 3 * i + pi / 6), sin(pi / 3 * i + pi / 6)) for i in range(6)]
    seed = int(rnd.integers(999))
    v, row = -deep / 2 + size * 0.95, 0
    while v < deep / 2 - size * 0.8:
        u = -wide / 2 + step * (0.5 if row % 2 == 0 else 1.0)
        while u < wide / 2 - step * 0.45:
            wax = vec(0.33, 0.205, 0.060) * (1 + 0.35 * float(noise([(u * 5, 0, v * 5)], seed)[0])) * rnd.uniform(0.88, 1.1)
            lift = y + 0.012 * float(noise([(u * 4, 2, v * 4)], seed + 1)[0])
            out, inner = [(u + size * a, v + size * b) for a, b in corner], [(u + size * 0.74 * a, v + size * 0.74 * b) for a, b in corner]
            shut = float(noise([(u * 3.2, 7, v * 3.2)], seed + 2)[0]) > 0.35
            m.brush = vec(1, 1, 1)
            for i in range(6):
                j = (i + 1) % 6
                m.face([f.at(out[i][0], lift, out[i][1]), f.at(out[j][0], lift, out[j][1]), f.at(inner[j][0], lift + 0.004, inner[j][1]), f.at(inner[i][0], lift + 0.004, inner[i][1])], UP, [(0, 0)] * 4, tones=[wax * 0.6, wax * 0.6, wax, wax])
                if not shut:
                    a, b = corner[i], corner[j]
                    m.face([f.at(inner[i][0], lift + 0.004, inner[i][1]), f.at(inner[j][0], lift + 0.004, inner[j][1]), f.at(inner[j][0], 0.031, inner[j][1]), f.at(inner[i][0], 0.031, inner[i][1])], f.way(-a[0] - b[0], 0.0, -a[1] - b[1]), [(0, 0)] * 4, tones=[wax * 0.8, wax * 0.8, wax * 0.16, wax * 0.16])
            if shut:
                m.face([f.at(a, lift + 0.004, b) for a, b in inner], UP, [(0, 0)] * 6, tones=[wax * vec(1.12, 1.18, 1.35)] * 6)
            u += step
        v += size * 1.5
        row += 1


def tapers(k, x):
    """Pairs of candles by their common wick over the rail."""
    r = k.r
    for i in range(9):
        at = vec(x + (i - 4) * 0.205 + r.uniform(-0.03, 0.03), RAIL + 0.028, 0)
        wax = WAXEN[1 if i % 3 else 0][1] * r.uniform(0.85, 1.1)
        long = r.uniform(0.36, 0.48)
        for way in (-1, 1):
            top = at + vec(way * 0.03, -0.14, way * 0.045)
            k.pole(at, top, 0.005, vec(0.10, 0.065, 0.035), k.goods, 4, 1.0, ends=False)
            k.pole(top - UP * long, top, 0.027, wax, k.goods, 7, 0.55)


def provisions(k):
    r = k.r
    for (x, z), skins in zip(((0.62, -0.50), (1.50, -0.44), (0.72, 0.42), (1.58, 0.48)), ((RED, RED, DARK), (GREEN, GREEN, RUSSET), (RUSSET, GREEN, RED), (DARK, RED))):
        basket(k, x + r.uniform(-0.03, 0.03), z + r.uniform(-0.03, 0.03), skins)
    for x, z, skin in ((1.08, -0.86, RED), (1.19, -0.90, DARK), (1.12, 0.88, RUSSET), (0.22, 0.05, GREEN), (2.03, -0.02, RED)):
        loose(k, x, z, skin)
    cloth(k, -1.18, -0.02, 1.86, 1.72)
    on = BOARD + 0.010
    disc(k, Frame(-1.72, -0.44, 20, on), 0.215, 0.125, RINDS[0])
    disc(k, Frame(-1.70, -0.45, 80, on + 0.124), 0.200, 0.115, RINDS[1])
    disc(k, Frame(-1.13, -0.42, 118, on), 0.225, 0.135, RINDS[0], slice_=0.95)
    disc(k, Frame(-1.70, 0.36, 200, on), 0.190, 0.105, RINDS[2])
    disc(k, Frame(-1.22, 0.40, 250, on), 0.205, 0.120, RINDS[1], slice_=0.70)
    for x, z in ((-0.66, -0.62), (-0.50, -0.50), (-0.69, -0.44), (-0.53, -0.32), (-0.72, -0.27)):
        disc(k, Frame(x, z, r.uniform(0, 360), on), 0.066, 0.052, RINDS[1], n=10)
    comb(k, -0.62, 0.38, 84, 0.60, 0.42)


def apples(k):
    kinds = ((RED, DARK), (GREEN, GREEN, RUSSET), (RUSSET, RED), (RED, RED, DARK), (DARK,), (RUSSET, GREEN), (RED, GREEN, RUSSET), (GREEN,))
    for i, skins in enumerate(kinds):
        basket(k, -1.62 + 1.08 * (i % 4) + k.r.uniform(-0.04, 0.04), (-0.46, 0.46)[i // 4] + k.r.uniform(-0.04, 0.04), skins)
    for x, z, skin in ((-1.08, -0.86, RED), (-0.96, -0.90, RED), (0.02, 0.88, GREEN), (1.10, 0.86, RUSSET), (1.08, -0.84, DARK)):
        loose(k, x, z, skin)


def wax(k):
    k.beam(vec(-POST_X, RAIL, 0), vec(POST_X, RAIL, 0), 0.046, 0.046, WOOD, chip=0, m=k.goods)
    for side in (-1, 1):
        tapers(k, side * 1.06)
        comb(k, side * 0.55, side * 0.48, 4 * side)
        comb(k, side * 1.62, -side * 0.46, 88)
        for x, z, r, high, kind, count in ((0.52, -0.50, 0.17, 0.075, 0, 3), (0.96, -0.62, 0.14, 0.085, 1, 2), (1.20, 0.55, 0.19, 0.080, 2, 2), (1.66, 0.42, 0.13, 0.070, 1, 3)):
            y = BOARD
            for i in range(count):
                size = r * k.r.uniform(0.9, 1.05)
                tall = high * k.r.uniform(0.85, 1.15)
                disc(k, Frame(side * x + k.r.uniform(-0.02, 0.02), side * z + k.r.uniform(-0.02, 0.02), k.r.uniform(0, 360), y), size, tall, WAXEN[kind], n=14)
                y += tall - 0.002


def build():
    """What lies on each kind of stall, as one mesh, and what throws its shade on it."""
    made = {}
    for name, lay in (("provis", provisions), ("apples", apples), ("wax", wax)):
        Kit.TILES.setdefault("goods", 1.0)
        k = Kit(sum(name.encode()))
        lay(k)
        shade = Kit(1)
        shade.plain(shade.oak, Frame(), (-2.22, 2.22), (BOARD - 0.08, BOARD), (-1.08, 1.08))
        made[name] = (k.goods.arrays(), shade.oak.arrays())
    return made


def checks(name, a):
    """What the tests of market_stalls.rs ask."""
    p, i = a["p"], a["i"]
    assert (np.abs(p[:, 0]) < 2.4).all() and (np.abs(p[:, 2]) < 1.08).all(), name
    assert (p[:, 1] > BOARD - 0.001).all() and (p[:, 1] < RAIL + 0.05).all(), (name, p[:, 1].min(), p[:, 1].max())
    assert (np.abs(p[:, 1] - BOARD) < 0.001).any(), name
    assert (p[:, 1] > 1.9).any() == (name == "wax"), name
    q, n = (p[i[:, k]].astype(float) for k in range(3)), np.round(a["n"] * 127)
    x, y, z = q
    turned = np.einsum("ij,ij->i", np.cross(y - x, z - x), n[i].sum(1)) <= 0
    assert not turned.any(), (name, int(turned.sum()), x[turned][:3])


if __name__ == "__main__":
    for name, (goods, _) in build().items():
        print(name, len(goods["i"]), "triangles, brightest", goods["c"][:, :3].max().round(2))
        checks(name, goods)
