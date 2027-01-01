"""The west corridor on the loft of the Hungry Ox: ten metres of it, a metre and a bit wide, from the head of the stair to a
window on the yard, with the orange door and the lilac one on the one side and the white door on the other.

Whoever painted the rooms began a river here, in the blue-green that was left from the hall: water as high as the hand along
both walls, and boats on it that are all on their way to the window. Since then people have hung a ladder before it, and
pegs, and a shelf for the candlesticks that the guests take with them to bed.
"""
from dataclasses import replace
from math import cos, exp, radians, sin

from loft import lantern, leaf
from room import hanging
from shell import *  # noqa: F403

RAIL = 0.96
# The water, deep and where the brush was nearly dry, and the lime under it all.
DEEP, SHOAL, FOAM = SEA * 1.05, vec(0.10, 0.25, 0.22), BONE * 0.92
# He drew with a thin brush round all that he had filled.
INK = vec(0.060, 0.038, 0.026)
LIME = LIMED * 1.02
# The heavy timbers go across here, each on a post at either side. Between them are the joists.
FRAMES = (1.52, 3.63, 5.88, 8.32, 10.60)
JOIST = 0.58
LANTERNS = (4.72, 9.42)
# Where the rain came in, before somebody mended the roof, and comes in still when it blows from the yard.
LEAK = (9.62, 17.06)
STRAW = vec(0.30, 0.225, 0.105)


# ------------------------------------------------------------------------------------------------- tools
def skin(m, rows, way=None, tones=None):
    """A smooth surface through rows of points. They go round it, or from edge to edge when `way` says where it looks."""
    p = np.array(rows, float)
    round_ = way is None
    along = np.gradient(p, axis=0)
    across = np.roll(p, -1, 1) - np.roll(p, 1, 1) if round_ else np.gradient(p, axis=1)
    n = np.cross(across, along)
    out = p - p.mean(1, keepdims=True) if round_ else np.broadcast_to(way, p.shape)
    n *= 1 if (n * out).sum() > 0 else -1
    length = np.linalg.norm(n, axis=2, keepdims=True)
    n = np.where(length > 1e-9, n / np.maximum(length, 1e-9), out / np.maximum(np.linalg.norm(out, axis=2, keepdims=True), 1e-9))
    down = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=2).mean(1))])
    count = p.shape[1]
    wide = float(np.linalg.norm(np.diff(p, axis=1), axis=2).sum(1).max()) / max(count - 1, 1)
    for i in range(len(p) - 1):
        for j in range(count if round_ else count - 1):
            k = (j + 1) % count
            four = [(i, j), (i, k), (i + 1, k), (i + 1, j)]
            uv = [(j * wide, down[i]), (j * wide + wide, down[i]), (j * wide + wide, down[i + 1]), (j * wide, down[i + 1])]
            m.face([p[q] for q in four], sum(n[q] for q in four), uv, [n[q] for q in four], None if tones is None else [tones[q] for q in four])


def oval(f, x, y, z, a, b, n=10, pitch=0.0):
    """A ring of points that lies level, or tipped towards Z."""
    return [f.at(x + a * cos(q), y + b * sin(q) * sin(pitch), z + b * sin(q) * cos(pitch)) for q in np.linspace(0, 2 * pi, n + 1)[:-1]]


def brushed(k, w, top, foot, colour, z=0.003, dry=0.16):
    """Paint on the lime, between two lines of places from the left to the right. The brush was not even."""
    m = k.plaster
    k.tint(m, on_lime(colour), 0.06)
    r = k.r
    tone = [(r.uniform(1 - dry, 1 + dry * 0.6), r.uniform(1 - dry, 1 + dry * 0.6)) for _ in top]
    for j in range(len(top) - 1):
        q = [foot[j], foot[j + 1], top[j + 1], top[j]]
        m.face([w.at(x, y, z) for x, y in q], w.z, [(x, -y) for x, y in q], tones=[tone[j][0], tone[j + 1][0], tone[j + 1][1], tone[j][1]])


def stroke(k, w, points, wide, colour, z=0.004):
    """One stroke of the brush, broad in the middle and thin where it was set down and lifted."""
    points = np.array(points, float)
    way = np.gradient(points, axis=0)
    side = np.stack([-way[:, 1], way[:, 0]], 1) / np.maximum(np.linalg.norm(way, axis=1, keepdims=True), 1e-9)
    half = wide / 2 * np.sin(np.linspace(0.18, pi - 0.25, len(points)))[:, None] * k.r.uniform(0.85, 1.15, (len(points), 1))
    brushed(k, w, points + side * half, points - side * half, colour, z, 0.10)


def slab(k, w, x, y, colour, z=0.004):
    """A patch of paint with corners."""
    brushed(k, w, [(x[0], y[1]), (x[1], y[1])], [(x[0], y[0]), (x[1], y[0])], colour, z, 0.08)


def bent(k, w, points, wide, base, thick):
    """One timber that grew crooked, flat on the wall along a line of places. Its edges are worn."""
    m, points = k.oak, np.array(points, float)
    way = np.gradient(points, axis=0)
    side = np.stack([-way[:, 1], way[:, 0]], 1) / np.linalg.norm(way, axis=1, keepdims=True)
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(points, axis=0), axis=1))])
    k.tint(m, base, 0.1)
    edge, own = 0.010, k.r.uniform(0.93, 1.06, (len(points), 2))
    at = lambda i, s, out: w.at(*(points[i] + side[i] * s * wide / 2 * own[i, int(s > 0)]), out)
    for i in range(len(points) - 1):
        j, u, v = i + 1, -run[i], -run[i + 1]
        lines = [(-1.0, -0.02, 0), (-1.0, thick - edge, 0.1), (-1 + 2 * edge / wide, thick, 0.112), (1 - 2 * edge / wide, thick, 0.112 + wide), (1.0, thick - edge, 0.124 + wide), (1.0, -0.02, 0.224 + wide)]
        for (a, za, xa), (b, zb, xb), out in zip(lines, lines[1:], ((-1, 0), (-0.7, 0.7), (0, 1), (0.7, 0.7), (1, 0))):
            s = (side[i] + side[j]) / 2 * out[0]
            m.face([at(i, a, za), at(i, b, zb), at(j, b, zb), at(j, a, za)], w.way(s[0], s[1], out[1]), [(xa, u), (xb, u), (xb, v), (xa, v)])


# ------------------------------------------------------------------------------------------------- the shell
def smooth(t):
    t = min(1.0, max(0.0, t))
    return t * t * (3 - 2 * t)


def daub(r, side, bare=()):
    """The lime of a wall with the river on it. Hands, sleeves, smoke, rain and eighty years have been at it. `bare` are the
    places where it fell off, as holes."""
    k, w = r.k, r.w[side]
    m = k.plaster
    holes = list(w.gaps) + list(bare)
    k.tint(m, vec(1, 1, 1), 0.0)
    xs, ys = {0.0, w.long}, {0.0, 0.10, 0.24, 0.42, 0.60, 0.76, RAIL, 1.10, 1.28, 1.50, 1.74, 1.94, 2.10, 2.24, r.high + LAP}
    for a, b, c, d in holes:
        xs |= {a, b}
        ys |= {c, d}
    edges = sorted(xs)
    xs = [x for a, b in zip(edges, edges[1:]) for x in np.linspace(a, b, max(1, ceil((b - a) / 0.20)) + 1)[:-1]] + [w.long]
    ys = sorted(ys)
    colour = complexion(r, side)
    for x0, x1 in zip(xs, xs[1:]):
        for y0, y1 in zip(ys, ys[1:]):
            mx, my = (x0 + x1) / 2, (y0 + y1) / 2
            if x1 - x0 < 1e-6 or y1 - y0 < 1e-6 or any(a < mx < b and c < my < d for a, b, c, d in holes):
                continue
            q = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
            m.face([w.f.at(x, y, 0) for x, y in q], w.f.z, [(x, -y) for x, y in q], tones=[on_lime(colour(x, y, my < RAIL)) for x, y in q])


def complexion(r, side):
    """The colour that a wall has at each place of it."""
    w, seed = r.w[side], 41 + len(side)
    lamps = [w.at(u) for u in LANTERNS] if side == "front" else []
    doors = [h for h in w.gaps if h[3] > 1.99]
    leak = w.at(LEAK[0]) if side == "end" else None

    def colour(x, y, water):
        big, small = (float(noise([(x * s + 3.1, y * s, 0.7)], seed + i)[0]) for i, s in enumerate((0.9, 3.4)))
        if water:
            c = DEEP * (1 + 0.16 * big) + (SHOAL - DEEP) * smooth(0.45 + 0.9 * small)
            # Worn through by sleeves and baskets where it stands out most, and by the broom below.
            worn = smooth((small + 0.5 * big) * 1.7 - 0.38) * smooth(1 - abs(y - 0.66) / 0.34) + 0.6 * smooth(0.5 - y / 0.22) * smooth(small + 0.6)
            c = c + (LIME * vec(0.66, 0.60, 0.50) - c) * min(0.8, worn)
            return c * (1 - 0.42 * smooth(1 - y / 0.30))
        c = LIME * (1 + 0.13 * big + 0.06 * small)
        # Somebody has gone over it in places with what lime there was.
        c = c * (1 + 0.14 * smooth((float(noise([(x * 1.3, y * 1.6, 5.0)], seed + 9)[0]) - 0.2) * 5))
        c = c * (1 - 0.30 * smooth((y - 1.95) / 0.45)) * vec(1, 0.985, 0.96)
        for a, b, *_ in doors:
            near = min(abs(x - a), abs(x - b))
            c = c * (1 - vec(0.24, 0.30, 0.38) * smooth(1 - near / 0.34) * smooth(1 - abs(y - 1.16) / 0.38))
        for lamp in lamps:
            c = c * (1 - vec(0.62, 0.64, 0.66) * exp(-((x - lamp) / 0.17) ** 2) * smooth((y - 1.86) / 0.40))
        if leak is not None:
            run = 0.11 + 0.05 * sin(5.0 * y) + 0.03 * sin(13.0 * y)
            c = c * (1 - vec(0.24, 0.38, 0.58) * exp(-((x - leak - 0.03 * sin(3 * y)) / run) ** 2) * smooth((y - 0.95) / 0.9))
        return c

    return colour


def fallen(r, side, x, y):
    """A place where the lime came off and shows the clay and the withies behind it. `x` and `y` are the ends of the hole."""
    k, w, rnd = r.k, r.w[side].f, r.r
    mx, my, a, b = (x[0] + x[1]) / 2, (y[0] + y[1]) / 2, (x[1] - x[0]) / 2, (y[1] - y[0]) / 2
    n, m = 22, k.plaster
    way = [2 * pi * (j + 0.5) / n for j in range(n)]
    far = [min(a / max(abs(cos(q)), 1e-6), b / max(abs(sin(q)), 1e-6)) for q in way]
    outer = [(mx + cos(q) * f, my + sin(q) * f) for q, f in zip(way, far)]
    much = np.convolve(rnd.uniform(0.42, 0.98, n + 2), [0.2, 0.6, 0.2], "valid")
    inner = [(mx + (p[0] - mx) * s, my + (p[1] - my) * s) for p, s in zip(outer, much)]
    k.tint(m, vec(1, 1, 1), 0.0)
    wall = complexion(r, side)
    own = lambda q, by=1.0: on_lime(wall(*q, q[1] < RAIL)) * by
    for j in range(n):
        i = (j + 1) % n
        corner = [(x[1], y[1]), (x[0], y[1]), (x[0], y[0]), (x[1], y[0])]
        quad = [inner[j], outer[j], outer[i], inner[i]]
        cut = [c for c in corner if min(way[j], way[i] if i else 9) < np.arctan2(c[1] - my, c[0] - mx) % (2 * pi) < max(way[j], way[i] if i else 2 * pi)]
        quad[2:2] = cut[:1]
        m.face([w.at(*q, 0) for q in quad], w.z, [(q[0], -q[1]) for q in quad], tones=[own(q) for q in quad])
        lip = [(*inner[j], 0.0), (*inner[i], 0.0), (*inner[i], -0.024), (*inner[j], -0.024)]
        m.face([w.at(*q) for q in lip], w.way(mx - (inner[j][0] + inner[i][0]) / 2, my - (inner[j][1] + inner[i][1]) / 2, 0), [(0, 0), (0.1, 0), (0.1, 0.03), (0, 0.03)], tones=[on_lime(LIME * by) for by in (1.0, 1.0, 0.55, 0.55)])
    clay = vec(0.205, 0.140, 0.080)
    k.tint(k.clay, clay, 0.0)
    for j in range(5):
        for i in range(4):
            q = [(x[0] + (x[1] - x[0]) * (j + e) / 5, y[0] + (y[1] - y[0]) * (i + g) / 4) for e, g in ((0, 0), (1, 0), (1, 1), (0, 1))]
            k.clay.face([w.at(*p, -0.024) for p in q], w.z, [(0, 0)] * 4, tones=[0.75 + 0.45 * float(noise([(p[0] * 14, p[1] * 14, 0.2)], 77)[0] + 0.5) for p in q])
    for j in range(max(2, round((y[1] - y[0]) / 0.055))):
        h = y[0] + 0.03 + 0.055 * j
        if h < y[1] - 0.01:
            bow = 0.006 * (-1) ** j
            k.pole(w.at(x[0] - 0.01, h + rnd.uniform(-0.006, 0.006), -0.024 + bow), w.at(x[1] + 0.01, h + rnd.uniform(-0.006, 0.006), -0.024 - bow), 0.0075, vec(0.24, 0.165, 0.09) * rnd.uniform(0.7, 1.2), k.clay, 5, 0.9, ends=False)


def river(r, side, clear=()):
    """The water's edge and the strokes in it. `clear` is where nobody painted, for something stood there then."""
    k, w, rnd = r.k, r.w[side], r.r
    for a, b in r.clear(side, RAIL - 0.3, RAIL + 0.04):
        n = max(2, ceil((b - a) / 0.030))
        xs = np.linspace(a, b, n + 1)
        phase = rnd.uniform(0, 6)
        # Wave beside wave, as he had seen them in some book, none as high as the next.
        size = lambda x: 0.020 + 0.006 * sin(1.7 * x + phase) + 0.004 * sin(4.1 * x)
        crest = [RAIL + size(x) * abs(sin(pi * (x + 0.02 * sin(2.3 * x)) / 0.185 + phase)) ** 0.85 for x in xs]
        brushed(k, w.f, list(zip(xs, crest)), [(x, RAIL - 0.012) for x in xs], DEEP * 1.1, 0.002, 0.14)
        line = [(x, y + 0.006) for x, y in zip(xs, crest)]
        brushed(k, w.f, line, [(x, y - 0.0095 - 0.003 * sin(9 * x)) for x, y in line], FOAM, 0.0032, 0.22)
        for row, (y, tone, part) in enumerate(((0.845, FOAM * 0.72, 0.62), (0.70, SHOAL * 1.35, 0.55), (0.53, SHOAL * 1.15, 0.45), (0.36, SHOAL * 0.95, 0.30))):
            x = a + rnd.uniform(0.05, 0.5)
            while x < b - 0.28:
                long = rnd.uniform(0.28, 0.62)
                if rnd.random() < part and x + long < b - 0.03 and not any(c < x + long / 2 < d for c, d in clear):
                    t = np.linspace(0, long, 9)
                    stroke(k, w.f, [(x + s, y + 0.016 * sin(2 * pi * s / 0.30 + row) + 0.010 * sin(3 * (x + s))) for s in t], rnd.uniform(0.010, 0.017), tone * rnd.uniform(0.8, 1.15))
                x += long + rnd.uniform(0.06, 0.5)


def boat(k, w, x, size, hull, sail, stripe, way=-1, y=RAIL + 0.01):
    """A cog under sail, by one who has seen many. `way` is where it goes to along X."""
    s = lambda a, b: (x + way * size * a, y + size * b)
    order = (lambda t, f: (t, f)) if way > 0 else (lambda t, f: (t[::-1], f[::-1]))
    line = lambda fn: [s(a, fn(a)) for a in np.linspace(-0.55, 0.55, 12)]
    top, foot = line(lambda a: 0.17 + 0.42 * a * a + 0.05 * a), line(lambda a: -0.06 + 0.62 * a * a)
    brushed(k, w, *order(top, foot), hull, 0.0044)
    for at, tone in ((0.72, 0.62), (0.40, 1.45)):
        seam = [(p[0], q[1] + (p[1] - q[1]) * at) for p, q in zip(top, foot)]
        stroke(k, w, seam[1:-1], 0.016 * size / 0.5, hull * tone, 0.0054)
    # The mast, the yard with the sail, which the wind fills, and a pennant.
    stroke(k, w, [s(0.02, 0.15), s(0.02, 0.6), s(0.02, 1.16)], 0.030 * size, hull * 0.7, 0.0046)
    rows = np.linspace(0, 1, 9)
    lee = lambda t: 0.40 + 0.11 * sin(pi * t)
    for j in range(5):
        a, b = j / 5, (j + 1) / 5
        edge = lambda e: [s(-0.36 + (0.36 + lee(t)) * e + 0.09 * sin(pi * t), 1.04 - 0.66 * t - 0.05 * sin(pi * e)) for t in rows]
        left, right = edge(a), edge(b)
        m = k.plaster
        k.tint(m, on_lime(sail if j % 2 == 0 else stripe), 0.05)
        for i in range(8):
            q = [left[i], right[i], right[i + 1], left[i + 1]]
            m.face([w.at(*p, 0.005) for p in q], w.z, [(p[0], -p[1]) for p in q], tones=[1.0 + 0.1 * sin(i + j)] * 4)
    left, right = [[s(-0.36 + (0.36 + lee(t)) * e + 0.09 * sin(pi * t), 1.04 - 0.66 * t - 0.05 * sin(pi * e)) for t in rows] for e in (0, 1)]
    for edge in (left, right, [s(-0.36 + (0.36 + lee(1)) * e, 0.38 - 0.05 * sin(pi * e)) for e in rows], top, foot):
        stroke(k, w, edge, 0.019 * size + 0.002, INK, 0.0060)
    # Those on board look over the side.
    for a, tone in ((-0.30, WINE), (-0.17, BLUE * 1.2), (0.28, OCHRE)):
        b = 0.20 + 0.42 * a * a
        slab(k, w, sorted(s(a + e, 0)[0] for e in (-0.030, 0.030)), (s(0, b)[1], s(0, b + 0.075)[1]), vec(0.52, 0.33, 0.20), 0.0042)
        slab(k, w, sorted(s(a + e, 0)[0] for e in (-0.036, 0.036)), (s(0, b + 0.060)[1], s(0, b + 0.098)[1]), tone, 0.0043)
    stroke(k, w, [s(-0.40, 1.05), s(0.02, 1.075), s(0.45, 1.05)], 0.032 * size, hull * 0.6, 0.0062)
    stroke(k, w, [s(0.02, 1.17), s(0.16, 1.20), s(0.30, 1.155)], 0.075 * size, stripe, 0.0056)
    for a, b in ((-0.50, 0.30), (0.50, 0.31)):
        stroke(k, w, [s(a, b), s((a + 0.02) / 2, 0.70), s(0.02, 1.10)], 0.010 * size, hull * 0.5, 0.0043)


def fish(k, w, x, y, size, colour, way=-1):
    t = np.linspace(0, 1, 9)
    body = lambda s: 0.23 * sin(pi * s**0.8) * (1 - 0.35 * s)
    at = lambda s, h: (x + way * size * (0.5 - s), y + size * (h + 0.05 * sin(3 * s)))
    top, foot = [at(s, body(s)) for s in t], [at(s, -body(s) * 0.85) for s in t]
    brushed(k, w, top, foot, colour, 0.0042)
    brushed(k, w, [at(0.93, 0.03), at(1.18, 0.19)], [at(0.93, -0.03), at(1.18, -0.17)], colour * 0.85, 0.0044)
    stroke(k, w, [at(0.26, 0.15), at(0.30, 0.0), at(0.25, -0.13)], size * 0.035, colour * 0.5, 0.005)
    stroke(k, w, [at(0.12, 0.06), at(0.15, 0.07)], size * 0.07, SOOT, 0.0052)
    for line in (top, foot):
        stroke(k, w, line, 0.0045, INK, 0.0054)


def swan(k, w, x, size, way=-1, y=RAIL + 0.012):
    at = lambda a, b: (x + way * size * a, y + size * b)
    t = np.linspace(-0.5, 0.5, 11)
    brushed(k, w, [at(a, 0.16 + 0.17 * cos(pi * (a + 0.08)) + 0.09 * max(0, -a)) for a in t], [at(a, 0.28 * a * a - 0.01) for a in t], BONE, 0.0044)
    body = [at(a, 0.16 + 0.17 * cos(pi * (a + 0.08)) + 0.09 * max(0, -a)) for a in t]
    stroke(k, w, body, 0.006, INK, 0.0049)
    neck = [at(0.40 + 0.10 * sin(2.6 * s), 0.16 + 0.60 * s) for s in np.linspace(0, 1, 8)] + [at(0.53, 0.79), at(0.60, 0.72)]
    stroke(k, w, neck, 0.10 * size + 0.010, INK, 0.0047)
    stroke(k, w, neck, 0.10 * size, BONE, 0.0050)
    stroke(k, w, [at(0.59, 0.74), at(0.66, 0.69), at(0.73, 0.665)], 0.06 * size, RED * 0.9, 0.0056)
    for j in range(3):
        stroke(k, w, [at(-0.36 + 0.10 * j, 0.25 - 0.03 * j), at(-0.14 + 0.1 * j, 0.15), at(0.10 + 0.06 * j, 0.20)], 0.02 * size, BONE * 0.62, 0.0052)


def reeds(k, w, x, count):
    for _ in range(count):
        a, h = x + k.r.uniform(-0.16, 0.16), k.r.uniform(0.24, 0.62)
        lean = k.r.uniform(-0.08, 0.10)
        stroke(k, w, [(a + lean * t * t, RAIL - 0.10 + (h + 0.1) * t) for t in np.linspace(0, 1, 7)], 0.013, GREEN * k.r.uniform(0.7, 1.4), 0.0046)
        if k.r.random() < 0.4:
            stroke(k, w, [(a + lean * t * t, RAIL - 0.10 + (h + 0.1) * t) for t in np.linspace(0.80, 0.97, 4)], 0.030, vec(0.17, 0.085, 0.035), 0.0052)


def planks(r):
    """The floor: five broad boards side by side, trodden hollow and pale in the middle, with their nails."""
    k, rnd = r.k, r.r
    u0, u1, v0, v1 = r.spec.box
    m = k.oak
    cuts = [0.0, 0.215, 0.475, 0.70, 0.955, 1.2]
    joists = np.arange(u0 + 0.25, u1, JOIST)

    def tone(u, v):
        middle = smooth(1 - abs(v - (v0 + 0.58)) / 0.42)
        t = 0.60 + 0.52 * middle + 0.13 * float(noise([(u * 0.9, v * 4, 0.4)], 12)[0])
        for a, b in ((2.6, v0), (6.9, v0), (4.75, v1)):
            t += 0.16 * exp(-((u - a) / 0.42) ** 2 - ((v - b) / 0.5) ** 2)
        # Where the pail stood before, and where it stands.
        for a, b in ((LEAK[0] - 0.05, LEAK[1] - 0.12), (1.95, 16.25)):
            t -= 0.34 * smooth(1.35 - float(np.hypot(u - a, v - b)) / 0.24)
        return max(0.25, t) * vec(1, 0.985, 0.96)

    for j, (a, b) in enumerate(zip(cuts, cuts[1:])):
        long = [u0]
        while long[-1] < u1 - 1.2:
            long.append(float(joists[np.argmin(abs(joists - long[-1] - rnd.uniform(1.9, 3.6)))]))
        long[-1] = u1
        for c, d in zip(long, long[1:]):
            new = j == 3 and c < 7.4 < d
            k.tint(m, BOARDS * (vec(1.18, 1.10, 0.98) if new else vec(0.80, 0.76, 0.70)), 0.13)
            y, g, tip = -rnd.uniform(0.0, 0.004), rnd.uniform(0.003, 0.006), rnd.uniform(-0.0025, 0.0025)
            parts = max(1, ceil((d - c) / 0.40))
            half = (a + b) / 2
            for i in range(parts):
                p, q = (c + 0.002 + (d - c - 0.004) * (i + e) / parts for e in (0, 1))
                for e0, e1, y0, y1 in ((a + g, half, y + tip, y - 0.0015), (half, b - g, y - 0.0015, y - tip)):
                    four = [(p, e0, y0), (q, e0, y0), (q, e1, y1), (p, e1, y1)]
                    light = [vec(1, 1, 1) * (0.9 + 0.2 * float(tone(u, v0 + v)[0]) / 1.1) if new else tone(u, v0 + v) for u, v, _ in four]
                    m.face([HOUSE.at(u, h, v0 + v) for u, v, h in four], UP, [(v, -u) for u, v, _ in four], tones=light)
        k.tint(k.clay, IRON * 0.035, 0.1)
        for u in joists:
            for v in (a + 0.045, b - 0.045):
                e = (u + rnd.uniform(-0.012, 0.012), v0 + v + rnd.uniform(-0.008, 0.008))
                s = 0.0058
                k.clay.face([HOUSE.at(e[0] + s * cos(q), 0.0012, e[1] + s * sin(q)) for q in np.linspace(0, 2 * pi, 6)[:-1]], UP, [(0, 0)] * 5)
    # A knot fell out, and somebody nailed the lid of a tin box over it.
    f = place(3.34, 0.002, v0 + 0.60, 11)
    k.plain(k.clay, f, (-0.062, 0.062), (0, 0.0016), (-0.050, 0.050), PEWTER * 0.55, skip="d")
    for x, z in ((-0.052, -0.041), (0.052, -0.040), (0.051, 0.042), (-0.053, 0.040)):
        k.tint(k.clay, SOOT, 0.0)
        k.clay.face([f.at(x + 0.005 * cos(q), 0.0022, z + 0.005 * sin(q)) for q in np.linspace(0, 2 * pi, 6)[:-1]], UP, [(0, 0)] * 5)
    r.under(u0, u1, v0, v1)


def mat(r, u, v, wide):
    """Plaited rushes, sewn strip by strip, for the sake of those who sleep. It is through before the white door."""
    k, rnd = r.k, r.r
    strips, long = round(wide / 0.060), 0.043
    n = round((u[1] - u[0]) / long)
    m = k.straw
    swing = lambda a: 0.022 * sin(0.9 * a) + 0.012 * sin(2.3 * a + 1)
    lift = lambda i, j: 0.034 * smooth(1 - i / 4.5) * smooth(1 - j / 3.5) + 0.006 * sin(0.7 * i + j) ** 2
    hole = lambda a, b: (a - 4.72) ** 2 / 0.075 + (b - 0.68) ** 2 / 0.028 < 1 + 0.5 * sin(9 * a + 5 * b)
    for j in range(strips):
        for i in range(n):
            a, b = (u[0] + long * (i + e) for e in (0, 1))
            c, d = (wide * (j + e) / strips for e in (0, 1))
            if hole((a + b) / 2, (c + d) / 2 / wide):
                continue
            tread = smooth(1 - abs((c + d) / 2 / wide - 0.5) / 0.42)
            base = STRAW * (0.86 + 0.34 * tread) * rnd.uniform(0.84, 1.14)
            # Each round of the plait goes over the last, on a slant.
            mid, tip = (c + d) / 2, 0.006
            skew = long * 0.55
            at = lambda x, z, y: HOUSE.at(x, 0.004 + y + lift((x - u[0]) / long, j), v + z + swing(x))
            for z0, z1, s in ((c + 0.002, mid, 1), (mid, d - 0.002, -1)):
                k.tint(m, base, 0.12)
                near, away = (0.0, skew) if s > 0 else (skew, 0.0)
                m.face([at(a + near, z0, tip * 0.4), at(b + near, z0, tip), at(b + away, z1, tip), at(a + away, z1, tip * 0.4)], UP + HOUSE.z * 0.28 * s, [(0, 0)] * 4, tones=[0.70, 1.0, 1.0, 0.70])
    k.tint(m, STRAW * 0.5, 0.0)
    for i in range(n):
        a, b = (u[0] + long * (i + e) for e in (0, 1))
        for z, way in ((0.0, -HOUSE.z), (wide, HOUSE.z)):
            j = 0 if z == 0 else strips
            at = lambda x, y: HOUSE.at(x, y + lift((x - u[0]) / long, j), v + z + swing(x))
            m.face([at(a, 0.0), at(b, 0.0), at(b, 0.009), at(a, 0.009)], way, [(0, 0)] * 4)
    for end, s in ((u[0], -1), (u[1], 1)):
        for _ in range(34):
            z, far = rnd.uniform(0.01, wide - 0.01), rnd.uniform(0.02, 0.085)
            turn = rnd.uniform(-0.03, 0.03)
            y = 0.008 + (lift(0, z / 0.060) if s < 0 else 0)
            k.pole(HOUSE.at(end - s * 0.03, y, v + z + swing(end)), HOUSE.at(end + s * far, 0.004 + y * 0.4, v + z + turn + swing(end)), 0.0026, STRAW * rnd.uniform(0.7, 1.3), m, 3, 0.5, ends=False)


def under_the_roof(r):
    """Boards over joists over the heavy timbers, black over the lanterns and brown where it leaked, and the hatch to the roof."""
    k, rnd, high = r.k, r.r, r.high
    u0, u1, v0, v1 = r.spec.box
    for u in np.arange(u0 + 0.25, u1, JOIST):
        if min(abs(u - f) for f in FRAMES) > 0.17:
            k.beam(HOUSE.at(u, high - 0.065, v0 - 0.02), HOUSE.at(u, high - 0.065, v1 + 0.02), 0.11 * rnd.uniform(0.9, 1.1), 0.13, TIMBER * rnd.uniform(0.75, 1.0), chip=0.014, cut=0.45, ends=False)
    hatch = (6.98, 7.60)

    def tone(u, v):
        t = vec(1, 1, 1) * (0.82 + 0.16 * float(noise([(u * 1.1, v * 5, 0.1)], 31)[0]))
        for lamp in LANTERNS:
            t = t * (1 - 0.72 * exp(-((u - lamp) / 0.30) ** 2 - ((v - v0 - 0.20) / 0.24) ** 2))
        far = float(np.hypot((u - LEAK[0]) / 1.5, v - LEAK[1]))
        ring = exp(-((far - 0.34) / 0.05) ** 2) + 0.55 * smooth(1 - far / 0.36)
        return t * (1 - vec(0.22, 0.36, 0.52) * min(1.0, ring))

    count = 5
    for j in range(count):
        a, b = (v0 + (v1 - v0) * (j + e) / count for e in (0, 1))
        k.tint(k.oak, TIMBER * 0.92, 0.16)
        parts = ceil((u1 - u0) / 0.22)
        for i in range(parts):
            p, q = (u0 + (u1 - u0) * (i + e) / parts for e in (0, 1))
            four = [(p, a + 0.003), (q, a + 0.003), (q, b - 0.003), (p, b - 0.003)]
            k.oak.face([HOUSE.at(u, high, v) for u, v in four], -UP, [(v, -u) for u, v in four], tones=[tone(u, v) for u, v in four])
    k.tint(k.clay, SOOT, 0.0)
    k.clay.face([HOUSE.at(*q) for q in ((u0 - 0.05, high + 0.02, v0 - 0.05), (u1 + 0.05, high + 0.02, v0 - 0.05), (u1 + 0.05, high + 0.02, v1 + 0.05), (u0 - 0.05, high + 0.02, v1 + 0.05))], -UP, [(0, 0)] * 4)
    # The hatch lies over the joists that were cut for it.
    f = place(0, 0, 0)
    for v in (v0 + 0.20, v1 - 0.22):
        k.beam(f.at(hatch[0] - 0.05, high - 0.06, v), f.at(hatch[1] + 0.05, high - 0.06, v), 0.07, 0.12, TIMBER * 1.15, chip=0.010, cut=0.5)
    for j in range(3):
        a, b = (v0 + 0.235 + (v1 - v0 - 0.49) * (j + e) / 3 for e in (0, 1))
        k.beam(f.at(hatch[0], high - 0.018, (a + b) / 2), f.at(hatch[1], high - 0.018, (a + b) / 2), b - a - 0.006, 0.024, BOARDS * rnd.uniform(0.42, 0.56), chip=0.004)
    for u in (hatch[0] + 0.11, hatch[1] - 0.11):
        k.beam(f.at(u, high - 0.042, v0 + 0.25), f.at(u, high - 0.042, v1 - 0.27), 0.065, 0.024, BOARDS * 0.45, chip=0.006)
    ring = [f.at((hatch[0] + hatch[1]) / 2, high - 0.075 - 0.032 * (1 - cos(q)), v1 - 0.34 + 0.032 * sin(q)) for q in np.linspace(0, 2 * pi, 11)]
    for a, b in zip(ring, ring[1:]):
        k.pole(a, b, 0.005, IRON * 1.4, k.iron, 5, 1.0, ends=False)


def timbers(r):
    """The frames of the house go through the corridor: a post at either wall, a beam over them, and a strut that grew crooked."""
    k, rnd, high = r.k, r.r, r.high
    v0, v1 = r.spec.v
    for n, u in enumerate(FRAMES):
        k.beam(HOUSE.at(u, high - 0.115, v0 - 0.02), HOUSE.at(u, high - 0.115, v1 + 0.02), 0.20, 0.23, TIMBER * rnd.uniform(0.85, 1.0), chip=0.020, cut=0.30, ends=False)
        for side in ("front", "end"):
            w = r.w[side]
            x = w.at(u)
            if not w.free(x, 0.09):
                continue
            k.batten(w.f, (x, 0), (x, high - 0.22), 0.18, TIMBER * rnd.uniform(0.80, 1.02), z=0.0, thick=0.15, cut=0.35)
            for s in (-1, 1):
                if all(x + s * e < a - 0.05 or x + s * e > b + 0.05 for a, b, _, d in w.gaps if d > 1.5 for e in (0.1, 0.3, 0.52)) and 0.1 < x + s * 0.52 < w.long - 0.1 and rnd.random() < 0.72:
                    line = [(x + s * (0.03 + 0.50 * q + 0.055 * sin(pi * q)), 1.62 + 0.57 * q - 0.060 * sin(pi * q)) for q in np.linspace(0, 1, 9)]
                    bent(k, w.f, line, 0.105, TIMBER * 0.9, 0.062)
            # The pegs that hold it.
            for y in (high - 0.30, high - 0.38):
                k.pole(w.f.at(x + 0.02 * (-1) ** n, y, 0.074), w.f.at(x + 0.02 * (-1) ** n, y, 0.090), 0.012, WORN * 0.8, n=7)
    for side in ("front", "end"):
        k.batten(r.w[side].f, (0, high - 0.20), (r.w[side].long, high - 0.20), 0.14, TIMBER * 0.82, z=0.0, thick=0.10, cut=0.6)
        skirt(r, side)
    skirt(r, "west")


def skirt(r, side):
    w = r.w[side]
    for a, b in r.clear(side, 0.0, 0.16):
        r.k.batten(w.f, (a, 0.065), (b, 0.065), 0.15, TIMBER * 0.50, z=0.0, thick=0.05, cut=0.45)


# ------------------------------------------------------------------------------------------------- what stands there
def stick(k, f, high, base, lit=False):
    """A candlestick with a dish and a ring for the thumb, and as much of a candle as the last guest left."""
    m = k.clay
    k.tint(m, base, 0.08)
    k.lathe(m, f, [(0.030, 0.0), (0.056, 0.003), (0.068, 0.014), (0.071, 0.016), (0.069, 0.018), (0.052, 0.008), (0.018, 0.008), (0.0155, 0.030), (0.019, 0.034), (0.0150, 0.034), (0.0, 0.026)], 13)
    turn = k.r.uniform(0, 2 * pi)
    g = f.on(0.083 * cos(turn), 0.016, 0.083 * sin(turn), turn=-turn * 180 / pi)
    ring = [g.at(0.017 * cos(q), 0.017 * sin(q), 0) for q in np.linspace(0, 2 * pi, 9)]
    for a, b in zip(ring, ring[1:]):
        k.pole(a, b, 0.0032, base, m, 4, 1.0, ends=False, spread=0.0)
    if high:
        wax = TALLOW * k.r.uniform(0.85, 1.1)
        k.tint(k.wax, wax, 0.05)
        k.lathe(k.wax, f, [(0.0125, 0.024), (0.0118, high * 0.7 + 0.03), (0.0105, 0.030 + high), (0.004, 0.027 + high), (0.0, 0.025 + high)], 9)
        k.pole(f.at(0, 0.025 + high, 0), f.at(0.004, 0.040 + high, 0.002), 0.0013, SOOT, k.clay, 4, 0.8)
        for _ in range(int(k.r.integers(1, 4))):
            q = k.r.uniform(0, 2 * pi)
            k.pole(f.at(0.0112 * cos(q), 0.026 + high, 0.0112 * sin(q)), f.at(0.0135 * cos(q), 0.030 + high * k.r.uniform(0.2, 0.7), 0.0135 * sin(q)), 0.0032, wax, k.wax, 5, 1.1)
        k.tint(k.wax, wax * 0.9, 0.05)
        k.lathe(k.wax, f, [(0.030, 0.0085), (0.024, 0.0125), (0.0, 0.0125)], 9)


def candles(r):
    """The shelf where everybody takes a light for the night, and puts it back or does not."""
    k, rnd, w = r.k, r.r, r.w["end"]
    a, b, y, deep = w.at(10.36), w.at(9.98) + 0.62, 1.30, 0.20
    a, b = min(a, b), max(a, b)
    k.beam(w.f.at(a, y - 0.014, deep / 2), w.f.at(b, y - 0.014, deep / 2), deep, 0.028, BOARDS * 0.62, chip=0.007, cut=0.3)
    k.beam(w.f.at(a + 0.02, y - 0.06, 0.012), w.f.at(b - 0.02, y - 0.06, 0.012), 0.024, 0.07, BOARDS * 0.5, chip=0.004)
    for x in (a + 0.14, b - 0.14):
        k.beam(w.f.at(x, y - 0.03, deep * 0.80), w.f.at(x, y - 0.21, 0.01), 0.030, 0.036, BOARDS * 0.45, up=w.f.z, chip=0.004, ends=False)
        k.beam(w.f.at(x, y - 0.27, 0.018), w.f.at(x, y - 0.03, 0.018), 0.045, 0.030, BOARDS * 0.45, up=w.f.z, chip=0.004)
    # Seven have their places. One is out, and one came back upside down.
    brass, tin, iron = vec(0.30, 0.19, 0.055), PEWTER * 0.95, vec(0.085, 0.075, 0.066)
    xs = [a + 0.10, a + 0.265, a + 0.43, a + 0.74, a + 0.91]
    for n, (x, high, base) in enumerate(zip(xs, (0.085, 0.030, 0.0, 0.055, 0.115), (tin, brass, iron, tin, iron))):
        stick(k, w.f.on(x + rnd.uniform(-0.012, 0.012), y, 0.095 + rnd.uniform(-0.02, 0.025)), high, base)
    # A box of tallow candles hangs by it, with its lid up, and the snuffers on a string.
    g = w.f.on(b + 0.13, y - 0.16, 0.0)
    wood = BOARDS * 0.55
    k.plain(k.oak, g, (-0.07, 0.07), (0.0, 0.34), (0.002, 0.014), wood, skip="b", grain=1)
    k.plain(k.oak, g, (-0.07, 0.07), (0.0, 0.17), (0.085, 0.097), wood * 1.1, skip="", grain=1)
    for x in (-0.07, 0.058):
        k.plain(k.oak, g, (x, x + 0.012), (0.0, 0.20), (0.010, 0.090), wood * 0.9, grain=1)
    k.plain(k.oak, g, (-0.07, 0.07), (0.0, 0.010), (0.01, 0.09), wood * 0.8)
    for j in range(8):
        x, z = -0.040 + 0.0265 * (j % 4), 0.034 + 0.028 * (j // 4)
        k.pole(g.at(x, 0.02, z), g.at(x + rnd.uniform(-0.006, 0.006), 0.205 + rnd.uniform(-0.03, 0.02), z + rnd.uniform(-0.004, 0.006)), 0.0115, TALLOW * rnd.uniform(0.85, 1.1), k.wax, 7, 0.82)
    k.pole(w.f.at(b - 0.03, y - 0.055, 0.03), w.f.at(b - 0.035, y - 0.185, 0.034), 0.0018, HEMP, k.rope_batch, 3, 1.0, ends=False)
    for s in (-1, 1):
        k.pole(w.f.at(b - 0.035, y - 0.18, 0.034), w.f.at(b - 0.035 + 0.020 * s, y - 0.275, 0.030), 0.0042, iron, k.clay, 5, 0.8)
    k.plain(k.clay, w.f, (b - 0.063, b - 0.030), (y - 0.305, y - 0.272), (0.022, 0.040), iron)


def boots(k, f, size, base, slump=0.2, old=0.0):
    """A pair of low boots, turned over the ankle, as they were pulled off."""
    for s in (-1, 1):
        g = f.on(s * (0.058 + k.r.uniform(0, 0.014)) * size, 0, k.r.uniform(-0.03, 0.03), turn=s * 5 + k.r.uniform(-9, 9))
        m = k.clay
        k.tint(m, base, 0.07)
        rows = []
        path = ((90, 0.018, 0.150, 0.008, 0.009), (90, 0.022, 0.141, 0.026, 0.016), (90, 0.026, 0.115, 0.041, 0.021), (88, 0.031, 0.075, 0.046, 0.027), (80, 0.041, 0.032, 0.041, 0.038), (62, 0.056, -0.010, 0.037, 0.054),
                (40, 0.074, -0.038, 0.036, 0.063), (18, 0.097, -0.052, 0.035, 0.055), (6, 0.122, -0.056, 0.036, 0.046))
        shade = []
        for tilt, y, z, a, h in path:
            c_, s_ = cos(radians(tilt)), sin(radians(tilt))
            rows.append([g.at(size * (a * cos(q) + 0.006 * s * max(0.0, z / 0.15)), size * max(0.007, y + h * s_ * sin(q)), size * (z + h * c_ * sin(q))) for q in np.linspace(0, 2 * pi, 15)[:-1]])
            shade.append(0.95)
        # The shaft sinks together over the heel.
        away = slump * k.r.uniform(0.4, 1.3) * s
        for n_, t_ in enumerate(np.linspace(0.14, 1, 7)):
            wide = 0.036 + 0.010 * t_ + 0.0045 * (-1) ** n_ * (0.3 + slump)
            rows.append([g.at(size * (away * 0.055 * t_ * t_ + wide * cos(q)), size * (0.122 + 0.105 * t_ * (1 - 0.35 * slump) + 0.006 * sin(q + 2 * t_)), size * (-0.058 - 0.022 * slump * t_ + wide * 1.22 * sin(q))) for q in np.linspace(0, 2 * pi, 15)[:-1]])
            shade.append(0.8 if n_ % 2 else 1.08)
        skin(m, rows, tones=np.array(shade)[:, None, None] * np.ones((len(rows), 14, 3)))
        edge = rows[-1]
        k.tint(m, base * 1.5, 0.03)
        middle = sum(edge) / len(edge)
        skin(m, [edge, [middle + (p - middle) * 0.90 - UP * 0.003 for p in edge]], UP)
        k.tint(m, base * 0.25, 0.0)
        skin(m, [[middle + (p - middle) * 0.90 - UP * 0.003 for p in edge], [middle + (p - middle) * 0.72 - UP * 0.09 * size for p in edge]], UP)
        m.face([middle + (p - middle) * 0.72 - UP * 0.09 * size for p in edge], UP, [(0, 0)] * 14)
        # The sole, and a thong round the ankle.
        k.tint(m, base * 0.45, 0.0)
        sole = [(z, a) for z, a in ((-0.128, 0.016), (-0.10, 0.036), (-0.03, 0.036), (0.07, 0.046), (0.12, 0.038), (0.147, 0.014))]
        outline = [(a + 0.003, z) for z, a in sole] + [(-a - 0.003, z) for z, a in sole[::-1]]
        ring = [[g.at(size * x, y, size * z) for x, z in outline] for y in (0.0, 0.0085 * size)]
        skin(m, ring)
        for p, q in zip(rows[8], rows[8][1:] + rows[8][:1]):
            k.pole(p, q, 0.0036 * size, base * 0.6, m, 4, 1.0, ends=False, spread=0.0)


def pail(k, f, r_, high, base, full=None, bow=True):
    """Staves and two hoops, with a rope to carry it by."""
    n = 12
    for j in range(n):
        a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
        k.tint(k.oak, base, 0.14)
        for (r0, y0), (r1, y1), out in (((r_ * 0.84, 0), (r_, high), 1), ((r_ * 0.90, high), (r_ * 0.78, 0.03), -1)):
            q = [f.at(r0 * cos(a + 0.01), y0, r0 * sin(a + 0.01)), f.at(r0 * cos(b - 0.01), y0, r0 * sin(b - 0.01)), f.at(r1 * cos(b - 0.01), y1, r1 * sin(b - 0.01)), f.at(r1 * cos(a + 0.01), y1, r1 * sin(a + 0.01))]
            mid = (a + b) / 2
            k.oak.face(q, f.way(cos(mid), 0, sin(mid)) * out, [(0, 0), (0.06, 0), (0.06, -high), (0, -high)], [f.way(cos(e) * out, 0, sin(e) * out) for e in ((a, b, b, a) if out > 0 else (a, b, b, a))])
        q = [f.at(c * cos(e), high, c * sin(e)) for c, e in ((r_ * 0.90, a), (r_ * 0.90, b), (r_, b), (r_, a))]
        k.oak.face(q, UP, [(0, 0), (0.06, 0), (0.06, 0.02), (0, 0.02)])
    for t in (0.20, 0.76):
        k.tint(k.iron, IRON * 1.1, 0.1)
        rr = r_ * (0.84 + 0.16 * t) + 0.003
        k.lathe(k.iron, f, [(rr, high * t - 0.012), (rr + 0.003, high * t), (rr + 0.002, high * t + 0.012)], 16)
    k.tint(k.clay, full if full is not None else SOOT * 1.5, 0.0)
    level = high * (0.55 if full is not None else 0.06)
    k.lathe(k.clay, f, [(r_ * (0.80 + 0.1 * level / high), level), (0.0, level)], 12)
    if bow:
        lean = k.r.uniform(-0.05, 0.05)
        old = None
        for q in np.linspace(0, pi, 9):
            p = f.at(r_ * 0.97 * cos(q), high * 0.97 + 0.5 * r_ * sin(q), r_ * 0.62 * sin(q) + lean * sin(q))
            if old is not None:
                k.pole(old, p, 0.0065, HEMP * 0.8, k.rope_batch, 5, 1.0, ends=False, spread=0.03)
            old = p
    k.drum(f, r_, (0, high))


def broom(k, foot, head):
    """Birch twigs on a hazel stick."""
    foot, head = np.asarray(foot, float), np.asarray(head, float)
    way = unit(head - foot)
    neck = foot + way * 0.40
    k.pole(neck - way * 0.06, head, 0.0135, WORN * 0.95, n=7, thin=0.85)
    x = unit(np.cross(way, UP if abs(way[1]) < 0.9 else vec(1, 0, 0)))
    z = np.cross(way, x)
    for j in range(46):
        a, d = j * 2.4, (j / 46) ** 0.5
        side = x * cos(a) + z * sin(a)
        tip = foot + side * 0.085 * d * k.r.uniform(0.7, 1.25) + way * k.r.uniform(0.0, 0.09)
        tip[1] = max(tip[1], 0.004 + (foot[1] if foot[1] > 0 else 0))
        mid = neck * 0.5 + tip * 0.5 + side * 0.012 * d
        tone = vec(0.155, 0.090, 0.055) * k.r.uniform(0.6, 1.35)
        k.pole(neck + side * 0.020 * d + way * 0.03, mid, 0.0032, tone, k.straw, 3, 0.9, ends=False)
        k.pole(mid, tip, 0.0029, tone, k.straw, 3, 0.35, ends=False)
    for h in (0.0, 0.035):
        for j in range(3):
            k.pole(neck + way * (h + 0.006 * j - 0.02), neck + way * (h + 0.006 * (j + 1) - 0.02), 0.0235 - 0.002 * (h > 0), vec(0.30, 0.20, 0.10), k.straw, 9, 1.0, ends=False)


def folded(k, f, wide, deep, high, colour, m=None, seed=0.0):
    """A blanket folded in four. X is along its fold, and it lies on the frame."""
    m = m or k.linen
    layers = 4
    for j in range(layers):
        y0, y1 = high * j / layers + 0.001, high * (j + 1) / layers
        dx, dz = 0.010 * sin(3 * j + seed), 0.008 * cos(2 * j + seed)
        k.tint(m, colour, 0.06)
        h, mid = (y1 - y0) / 2, (y0 + y1) / 2
        rows = []
        for x in np.linspace(-wide / 2, wide / 2, 7):
            sag = 0.006 * sin(5 * x + j + seed)
            section = []
            for q in np.linspace(0, 2 * pi, 15)[:-1]:
                c, s = cos(q), sin(q)
                z = np.sign(c) * abs(c) ** 0.35 * (deep / 2 + 0.006 * sin(4 * x + j))
                section.append(f.at(x + dx, mid + h * np.sign(s) * abs(s) ** 0.7 + sag * (j + 1) / layers, z + dz))
            rows.append(section)
        skin(m, rows)
        for row, out in ((rows[0], -f.x), (rows[-1], f.x)):
            k.tint(m, colour * 0.8, 0.03)
            m.face(row, out, [(p @ f.z, -p[1]) for p in row])


def hose(k, line, x, long, colour, turn=1):
    """One leg of a pair of hose, over the line at a height, with the foot away from it. `line` has X along it."""
    m = k.clay
    k.tint(m, colour, 0.05)
    rows, tones = [], []
    path = [(0.0, 0.0, 0.056, 0.014), (0.12, 0.0, 0.055, 0.020), (0.30, 0.004, 0.047, 0.022), (0.48, 0.0, 0.041, 0.020), (0.66, -0.004, 0.044, 0.022), (0.80, 0.0, 0.033, 0.019), (0.88, 0.010, 0.034, 0.020), (0.94, 0.045, 0.036, 0.020), (0.975, 0.090, 0.028, 0.017), (0.99, 0.125, 0.010, 0.008)]
    for t, aside, a, b in path:
        bend = smooth((t - 0.82) / 0.16)
        rows.append([line.at(x + turn * (aside + a * cos(q) * (1 - 0.55 * bend)), -long * t - a * cos(q) * 0.75 * bend, b * sin(q) + 0.008 * sin(5 * t)) for q in np.linspace(0, 2 * pi, 11)[:-1]])
        tones.append([vec(1, 1, 1) * (0.9 + 0.13 * sin(7 * t + 2 * q)) for q in range(10)])
    skin(m, rows, tones=np.array(tones))


def herbs(k, p, colour, long=0.30):
    """A bunch of wormwood against fleas, hung with its heads down."""
    for j in range(30):
        a, d = j * 2.4, (j / 30) ** 0.5
        tip = p + vec(0.060 * d * cos(a), -long * k.r.uniform(0.75, 1.05), 0.060 * d * sin(a))
        tone = colour * k.r.uniform(0.6, 1.3)
        k.pole(p + vec(0.008 * cos(a), -0.02, 0.008 * sin(a)), tip, 0.0022, tone * 0.8, k.straw, 3, 0.6, ends=False)
        for e in range(4):
            q = p + (tip - p) * (0.52 + 0.14 * e)
            side = vec(cos(a + e * 2), -0.5, sin(a + e * 2)) * 0.024
            m = k.straw
            k.tint(m, tone, 0.15)
            m.face([q, q + side + UP * 0.007, q + side * 1.5 - UP * 0.01, q + side * 0.7 - UP * 0.014], vec(sin(a), 0.3, -cos(a)), [(0, 0)] * 4)
    for j in range(3):
        k.pole(p + vec(0, -0.024 - 0.006 * j, 0), p + vec(0, -0.030 - 0.006 * j, 0), 0.012, HEMP, k.rope_batch, 7, 1.0, ends=False)
    k.pole(p, p + UP * 0.045, 0.0025, HEMP, k.rope_batch, 4, 1.0, ends=False)


def by_the_window(r):
    """A box to sit on under the window, where one waits for somebody, or mends while there is light."""
    k, rnd = r.k, r.r
    u0, _, v0, v1 = r.spec.box
    f = place(u0, 0, v1, 90)  # X from the white side to the orange one, and Z out into the corridor.
    long, deep, high = v1 - v0, 0.40, 0.43
    for j in range(5):
        a, b = long * j / 5, long * (j + 1) / 5
        k.plain(k.oak, f, (a + 0.003, b - 0.003), (0.03, high - 0.035), (deep - 0.045, deep - 0.022 + rnd.uniform(0, 0.004)), on_oak(SEA * 1.3) * rnd.uniform(0.85, 1.15), skip="bud", grain=1)
    for y, h in ((0.05, 0.09), (high - 0.075, 0.07)):
        k.beam(f.at(0, y, deep - 0.018), f.at(long, y, deep - 0.018), 0.028, h, on_oak(SEA * 1.05), chip=0.006, cut=0.25)
    for j, (a, b) in enumerate(((0.0, 0.19), (0.19, 0.41))):
        k.beam(f.at(-0.01, high - 0.017, (a + b) / 2), f.at(long + 0.01, high - 0.017, (a + b) / 2), b - a - 0.004, 0.034, WORN * (1.15 - 0.15 * j), chip=0.010, cut=0.28)
    k.solid(f, (0, long), (0, deep), (0, high))
    # A cushion of sacking with straw in it, sat flat at one end, and patched.
    rows = []
    for t in np.linspace(0, 1, 11):
        edge = (1 - (2 * t - 1) ** 8) ** 0.5
        x = 0.05 + 0.62 * t
        top = (0.072 - 0.026 * exp(-((t - 0.45) / 0.22) ** 2)) * (0.25 + 0.75 * edge)
        ring = []
        for q in np.linspace(0, 2 * pi, 17)[:-1]:
            c, s = cos(q), sin(q)
            ring.append(f.at(x + 0.008 * sin(4 * q), high + 0.006 + top * (0.5 + 0.5 * np.sign(s) * abs(s) ** 0.8) + 0.004 * sin(11 * t + 3 * q) * (s > 0), 0.205 + (0.160 * (0.82 + 0.18 * edge)) * np.sign(c) * abs(c) ** 0.55))
        rows.append(ring)
    k.tint(k.linen, vec(0.30, 0.205, 0.105), 0.03)
    skin(k.linen, rows)
    for row, way in ((rows[0], -f.x), (rows[-1], f.x)):
        k.linen.face(row, way, [(p @ f.z, -p[1]) for p in row])
    at = lambda a, b: rows[a][b] + UP * 0.0024
    k.tint(k.clay, BLUE * 1.3, 0.0)
    for a in (6, 7):
        for b in (3, 4):
            k.clay.face([at(a, b), at(a + 1, b), at(a + 1, b + 1), at(a, b + 1)], UP, [(0, 0)] * 4)
    edge = [at(6, 3), at(7, 3), at(8, 3), at(8, 4), at(8, 5), at(7, 5), at(6, 5), at(6, 4), at(6, 3)]
    for p, q in zip(edge, edge[1:]):
        for e in np.arange(0.1, 1.0, 0.2):
            o = p + (q - p) * e
            k.pole(o - (q - p) * 0.05 + UP * 0.001, o + (q - p) * 0.05 + UP * 0.001, 0.0012, BONE, k.clay, 3, 1.0, ends=False)
    folded(k, f.on(0.95, high, 0.20, turn=6), 0.36, 0.27, 0.085, WINE * 1.5, seed=1.0)
    folded(k, f.on(0.945, high + 0.090, 0.19, turn=-5), 0.33, 0.25, 0.055, vec(0.42, 0.38, 0.29), seed=2.4)
    # On the sill stands a pot of gillyflowers, and somebody's boat of bark waits for its sail.
    w = r.w["west"]
    a, b, lo, *_ = w.gaps[0]
    g = w.f.on(a + 0.17, lo + 0.003, -0.20)
    pot = vec(0.33, 0.145, 0.06)
    k.tint(k.clay, pot, 0.06)
    k.lathe(k.clay, g, [(0.050, 0), (0.054, 0.01), (0.072, 0.105), (0.080, 0.110), (0.081, 0.128), (0.072, 0.128), (0.066, 0.108), (0.0, 0.108)], 14)
    k.tint(k.clay, vec(0.050, 0.034, 0.022), 0.0)
    k.lathe(k.clay, g, [(0.067, 0.112), (0.0, 0.118)], 10)
    for j in range(15):
        q, far = j * 2.4, 0.075 * (j / 15) ** 0.5
        top = g.at(far * 1.15 * cos(q), 0.118 + rnd.uniform(0.13, 0.24), far * 1.15 * sin(q) + 0.035)
        root = g.at(far * 0.3 * cos(q), 0.112, far * 0.3 * sin(q))
        k.pole(root, top, 0.0022, GREEN * 0.9, k.straw, 3, 0.7, ends=False)
        for e in range(4):
            p = root + (top - root) * (0.22 + 0.2 * e)
            side = g.way(cos(q + 2.1 * e), 0.55, sin(q + 2.1 * e)) * 0.052
            k.tint(k.straw, vec(0.075, 0.125, 0.070) * 1.3, 0.25)
            over = unit(np.cross(side, UP)) * 0.0034
            k.straw.face([p - over, p + side * 0.6 + over * 1.3 + UP * 0.004, p + side * 1.15 - UP * 0.010, p + side * 0.6 - over * 1.3 + UP * 0.004], g.way(0.1, 1, 0.3), [(0, 0)] * 4)
        if j % 3 != 2:
            k.tint(k.straw, (RED * 1.15 if j % 2 else vec(0.52, 0.16, 0.18)), 0.15)
            for e in range(6):
                u, v = 2 * pi * e / 6, 2 * pi * (e + 0.8) / 6
                k.straw.face([top, top + vec(cos(u), 0.35, sin(u)) * 0.019, top + vec(cos(v), 0.35, sin(v)) * 0.019], UP, [(0, 0)] * 3)
    g = w.f.on(b - 0.20, lo + 0.003, -0.15, turn=28)
    bark = vec(0.17, 0.095, 0.05)
    hull = lambda out: [[g.at(x, y * (0.9 if out else 1.0) + 0.012 * (x / 0.085) ** 2, s * 0.030 * (1 - (x / 0.088) ** 2) * (0.35 + y / 0.045) * (1.0 if out else 0.82)) for y, s in ((0.030, -1), (0.012, -1), (0.0, 0.0) if out else (0.008, 0.0), (0.012, 1), (0.030, 1))] for x in np.linspace(-0.085, 0.085, 9)]
    k.tint(k.clay, bark, 0.0)
    skin(k.clay, hull(True), -UP)
    k.tint(k.clay, bark * 2.0, 0.0)
    skin(k.clay, hull(False), UP)
    k.pole(g.at(0.008, 0.008, 0), g.at(0.012, 0.115, 0.004), 0.0028, WORN, k.clay, 5, 0.7)
    r.spot("sit", u0 + 0.78, (v0 + v1) / 2 + 0.10, 90, seat=(u0 + 0.22, (v0 + v1) / 2 + 0.10), high=high + 0.03)
    # A line across the corner, where the sun comes in the afternoon.
    line = place(1.10, 2.02, v0, -90)
    ends = (line.at(0.02, 0.02, 0), line.at(0.55, -0.012, 0), line.at(v1 - v0 - 0.02, 0.03, 0))
    k.rope(ends, 0.0035, HEMP * 0.9, 4, parts=3)
    hose(k, line, 0.135, 0.52, vec(0.16, 0.045, 0.040))
    hose(k, line.on(0, 0.0, 0.010), 0.262, 0.545, vec(0.16, 0.045, 0.040), 1)
    # A towel, pinched over the line by nothing at all.
    m = k.linen
    k.tint(m, vec(0.52, 0.46, 0.35), 0.03)
    rows = []
    for t in np.linspace(0, 1, 8):
        rows.append([line.at(0.74 + 0.30 * s + 0.008 * sin(6 * t), 0.014 - 0.40 * t - 0.02 * sin(4 * s) * t, 0.006 + (0.010 + 0.016 * t) * sin(9.5 * s + 1.2 * t)) for s in np.linspace(0, 1, 12)])
    skin(m, rows, line.z)
    rows = [[p - line.z * 0.003 for p in row] for row in rows[:6]]
    skin(m, rows, -line.z)


def faded(r):
    """The frames of the doors have the colours of the rooms, as they are after forty years of hands."""
    grey = vec(0.20, 0.145, 0.095)
    for w in r.w.values():
        for n, (key, a, b, lo, hi, door) in enumerate(w.holes):
            if key != "window" and door.paint:
                c = np.asarray(door.paint)
                w.holes[n] = (key, a, b, lo, hi, replace(door, paint=tuple(c * 0.66 + grey * (0.34 if key != "white" else 0.45))))


def who_waits(r):
    """What people have put down along the walls, and what belongs to the house."""
    k, rnd = r.k, r.r
    front, end = r.w["front"], r.w["end"]
    # In the corner by the orange door: the broom, a pail with its rag, and the pots that are clean.
    broom(k, HOUSE.at(1.90, 0.0, 16.17), HOUSE.at(1.70, 1.42, 16.035))
    g = place(1.30, 0, 16.20, 24)
    pail(k, g, 0.135, 0.235, WORN * 0.62, full=vec(0.085, 0.075, 0.060))
    k.tint(k.linen, vec(0.36, 0.31, 0.235), 0.04)
    rows = []
    for t in np.linspace(0, 1, 9):
        drop = smooth((t - 0.38) / 0.4)
        rows.append([g.at(0.135 * 0.94 + 0.055 * (t - 0.42) * (1 - drop) + 0.018 * drop + 0.008 * sin(8 * s + 5 * t) * (0.3 + t), 0.243 - 0.05 * max(0.0, 0.38 - t) - 0.19 * max(0.0, t - 0.42) + 0.006 * sin(9 * s), (s - 0.5) * (0.16 + 0.04 * t)) for s in np.linspace(0, 1, 9)])
    skin(k.linen, rows, g.way(1, 1, 0))
    pots = vec(0.20, 0.085, 0.035), vec(0.115, 0.125, 0.050), vec(0.25, 0.155, 0.065)
    for (u, v, y, tip), glaze in zip(((1.475, 16.145, 0.0, 0), (1.480, 16.150, 0.062, 3)), pots):
        g = place(u, y, v, 40 * y, roll=tip)
        k.tint(k.clay, glaze, 0.05)
        k.lathe(k.clay, g, [(0.088, 0.0), (0.098, 0.004), (0.094, 0.016), (0.100, 0.055), (0.088, 0.100), (0.062, 0.120), (0.058, 0.126), (0.050, 0.122), (0.0, 0.120)], 16)
    # Before the white door those who sleep nine to a room have left their shoes, on a board if there was space.
    x0, x1 = end.at(5.44) - 0.02, end.at(6.66)
    x0, x1 = min(x0, x1), max(x0, x1)
    shoes = end.f
    k.beam(shoes.at(x0, 0.045, 0.15), shoes.at(x1, 0.045, 0.15), 0.25, 0.026, BOARDS * 0.50, chip=0.008, cut=0.3)
    for x in (x0 + 0.12, x1 - 0.12):
        k.beam(shoes.at(x, 0.016, 0.03), shoes.at(x, 0.016, 0.27), 0.045, 0.032, BOARDS * 0.4, chip=0.004)
    x = x0 + 0.14
    for n, (size, base, slump) in enumerate(((1.04, vec(0.105, 0.060, 0.034), 0.25), (0.96, vec(0.060, 0.045, 0.036), 0.9), (1.08, vec(0.150, 0.088, 0.046), 0.1), (0.92, vec(0.085, 0.060, 0.048), 0.5))):
        boots(k, shoes.on(x, 0.058, 0.155, turn=rnd.uniform(-8, 8)), size, base, slump)
        x += 0.295 + rnd.uniform(-0.01, 0.02)
    boots(k, place(5.62, 0, 16.78, 148), 1.05, vec(0.075, 0.052, 0.036), 1.3)
    # Pegs with what was wet, and one that nobody has asked for since the spring.
    a, b, y = end.at(8.10), end.at(6.06), 1.64
    a, b = min(a, b), max(a, b)
    k.beam(end.f.at(a, y, 0.014), end.f.at(b, y, 0.014), 0.028, 0.095, BOARDS * 0.45, chip=0.007, cut=0.3)
    xs = [a + 0.10 + (b - a - 0.2) * j / 6 for j in range(7)]
    for j, x in enumerate(xs):
        if j != 5:
            k.pole(end.f.at(x, y - 0.004, 0.02), end.f.at(x, y + 0.030, 0.115), 0.0115, WORN * 0.75, n=7, thin=0.9)
        else:
            k.pole(end.f.at(x, y - 0.004, 0.02), end.f.at(x, y + 0.004, 0.042), 0.0112, WORN * 1.2, n=7, thin=1.0)
    mantle(k, end.f.on(xs[0] + 0.03, y, 0.0), 0.44, 1.12, vec(0.205, 0.125, 0.070), vec(0.30, 0.24, 0.16), 5, 0.6)
    mantle(k, end.f.on(xs[3], y, 0.0), 0.36, 0.86, vec(0.080, 0.110, 0.150), vec(0.12, 0.10, 0.08), 4, 2.3)
    hood(k, end.f.on(xs[2], y + 0.01, 0.085), vec(0.20, 0.055, 0.040))
    hat(k, end.f.on(xs[4], y + 0.035, 0.085), vec(0.155, 0.115, 0.075))
    hanging(k, end.f.at(xs[6], y + 0.022, 0.085), "line")
    # The ladder to the hatch hangs across the river.
    w = end.f
    a, b = end.at(3.86), end.at(1.42)
    a, b = min(a, b), max(a, b)
    y0, y1, z = 1.33, 1.64, 0.085
    for y, tone in ((y0, 1.0), (y1, 0.9)):
        k.pole(w.at(a, y, z), w.at(b, y + 0.006, z), 0.026, WORN * 0.72 * tone, n=8, thin=0.84)
    for j in range(8):
        x = a + 0.17 + (b - a - 0.34) * j / 7
        k.pole(w.at(x, y0 - 0.02, z), w.at(x, y1 + 0.02, z), 0.0145, WORN * rnd.uniform(0.55, 1.2), n=6, thin=1.0)
    for x in (a + 0.44, b - 0.42):
        for p, q in (((x, y1 + 0.075, 0.0), (x, y1 + 0.045, z * 0.5)), ((x, y1 + 0.045, z * 0.5), (x, y1 - 0.036, z)), ((x, y1 - 0.036, z), (x, y1 - 0.030, z + 0.030)), ((x, y1 - 0.030, z + 0.030), (x, y1 + 0.018, z + 0.040))):
            k.pole(w.at(*p), w.at(*q), 0.0062, IRON * 1.2, k.iron, 5, 1.0)
    # Sheets for the wash in a basket under it.
    g = place(3.28, 0, 16.985, 15)
    linen(k, g, 0.185, 0.27)
    # Under the leak stands a pail, and nobody has asked for whom.
    g = place(LEAK[0] - 0.03, 0, LEAK[1] - 0.035, 65)
    pail(k, g, 0.118, 0.215, WORN * 0.50, full=vec(0.045, 0.050, 0.048))
    # Against fleas and other guests.
    herbs(k, HOUSE.at(5.88, r.high - 0.275, 16.22), vec(0.16, 0.175, 0.11))
    herbs(k, HOUSE.at(5.84, r.high - 0.275, 16.36), vec(0.20, 0.165, 0.10), 0.26)
    herbs(k, HOUSE.at(5.90, r.high - 0.275, 16.97), vec(0.14, 0.15, 0.085), 0.33)


def linen(k, f, r_, high):
    """A basket of withies, woven: uprights, and round after round over and under them."""
    n, m, rounds = 18, k.clay, 15
    at = lambda q, t, out=0.0: f.at((r_ * (0.80 + 0.20 * t**0.7) + out) * cos(q), high * t, (r_ * (0.80 + 0.20 * t**0.7) + out) * sin(q) * 0.88)
    tone = vec(0.235, 0.150, 0.070)
    for i in range(rounds):
        y0, y1 = i / rounds, (i + 1) / rounds
        for j in range(n):
            a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
            bulge = 0.0055 * (1 if (i + j) % 2 else -1)
            k.tint(m, tone * (1.12 if (i + j) % 2 else 0.66), 0.14)
            mid = (a + b) / 2
            for e0, e1, o0, o1 in ((a, mid, 0.0, bulge), (mid, b, bulge, 0.0)):
                q = [at(e0, y0, o0), at(e1, y0, o1), at(e1, y1, o1), at(e0, y1, o0)]
                m.face(q, f.way(cos(mid), 0, sin(mid)), [(0, 0)] * 4, tones=[0.7, 0.7, 1.1, 1.1])
    for j in range(n * 2):
        a, b = pi * j / n, pi * (j + 1.6) / n
        k.pole(at(a, 1.0, 0.004) + UP * 0.002, at(b, 1.0, -0.002) + UP * 0.012, 0.0062, tone * 1.1, m, 5, 1.0, ends=False, spread=0.2)
    inner = [at(2 * pi * j / 12, 1.0, -0.012) for j in range(12)]
    # What lies in it is crumpled, and hangs over the edge on the side where it was thrown in.
    ring = lambda s, y, rough, turn: [f.at(r_ * s * cos(q) * (1 + rough * sin(3 * q + turn)), y + 0.020 * sin(4 * q + turn) * (s > 0.1) + 0.014 * sin(7 * q + 2 * turn), r_ * 0.88 * s * sin(q) * (1 + rough * cos(2 * q + turn))) for q in np.linspace(0, 2 * pi, 19)[:-1]]
    k.tint(k.linen, vec(0.56, 0.50, 0.385), 0.03)
    skin(k.linen, [ring(0.95, high * 0.86, 0.02, 0.0), ring(0.86, high * 1.04, 0.05, 0.6), ring(0.62, high * 1.20, 0.09, 1.5), ring(0.34, high * 1.27, 0.12, 2.6), ring(0.06, high * 1.29, 0.0, 3.0)])
    rows = []
    for t in np.linspace(0, 1, 9):
        over = smooth((t - 0.30) / 0.28)
        rows.append([f.at((r_ * (0.45 + 0.60 * min(1.0, t / 0.5)) + 0.014 * over + 0.010 * sin(9 * s + 3 * t) * (0.4 + t)) * cos(0.9 * (s - 0.5) - 2.2), high * (1.24 - 0.10 * min(1.0, t / 0.4)) - 0.24 * max(0.0, t - 0.45) ** 1.0 + 0.010 * sin(11 * s + 4 * t) * (1 - over), (r_ * (0.45 + 0.60 * min(1.0, t / 0.5)) + 0.014 * over + 0.010 * sin(9 * s + 3 * t)) * 0.9 * sin(0.9 * (s - 0.5) - 2.2)) for s in np.linspace(0, 1, 11)])
    k.tint(k.linen, vec(0.47, 0.42, 0.33), 0.03)
    skin(k.linen, rows, f.way(cos(-2.2), 0.8, sin(-2.2)))
    k.drum(f, r_, (0, high))


def mantle(k, f, wide, long, colour, lining, folds=5, turn=0.0):
    """A cloak on its peg by the loop at its neck. It falls in folds that open downwards, one side of it before the other."""
    m = k.clay
    n, rows = 44, []
    ts = (0.0, 0.03, 0.08, 0.16, 0.28, 0.42, 0.58, 0.74, 0.88, 1.0)
    shade = []
    for t in ts:
        row, tone = [], []
        spread = wide / 2 * (0.20 + 0.80 * smooth(t / 0.9) ** 0.75)
        for j in range(n + 1):
            s = 2 * j / n - 1
            fold = sin(folds * pi * s + turn + 0.5 * sin(3 * t + 4 * s))
            deep = 0.006 + 0.034 * smooth(t / 0.5) * (0.65 + 0.35 * sin(2.3 * s + turn))
            x = spread * (s + 0.05 * sin(2 * folds * pi * s + turn)) + 0.02 * sin(turn + 3 * t)
            belly = (0.045 + 0.060 * smooth(t / 0.3)) * (1 - abs(s) ** 3)
            hem = 0.022 * sin(3 * s + turn) + 0.010 * sin(folds * pi * s)
            row.append(f.at(x, -long * t * (1 + hem) - 0.045 * s * s * smooth(t / 0.1), 0.018 + belly + deep * fold))
            tone.append(vec(1, 1, 1) * (0.80 + 0.28 * fold) * (1 - 0.18 * smooth((t - 0.8) / 0.2)))
        rows.append(row)
        shade.append(tone)
    k.tint(m, colour, 0.03)
    skin(m, rows, f.z, np.array(shade))
    k.tint(m, lining, 0.03)
    skin(m, [[p - f.z * 0.005 for p in row[:9]] for row in rows[3:]], -f.z)
    skin(m, [[p - f.z * 0.005 for p in row[-9:]] for row in rows[3:]], -f.z)
    # Mud along the hem, and the cord at the neck.
    k.pole(f.at(0, 0.0, 0.03), f.at(0, 0.035, 0.085), 0.004, colour * 0.6, m, 5, 1.0, ends=False)


def hood(k, f, colour):
    """A hood with its cape, hung by its point."""
    k.tint(k.clay, colour, 0.04)
    rows = []
    for t in np.linspace(0, 1, 9):
        wide = 0.018 + 0.105 * smooth(t / 0.55) + 0.045 * smooth((t - 0.55) / 0.45)
        rows.append([f.at(wide * cos(q) + 0.010 * sin(5 * t), -0.46 * t, 0.030 * (0.4 + t) * sin(q) * (1 + 0.45 * sin(4 * q + 3 * t)) - 0.045 * t) for q in np.linspace(0, 2 * pi, 19)[:-1]])
    skin(k.clay, rows, tones=np.array([[vec(1, 1, 1) * (0.86 + 0.20 * sin(4 * 2 * pi * j / 18 + 3 * i / 8)) for j in range(18)] for i in range(9)]))
    k.tint(k.clay, colour * 0.25, 0.0)
    k.clay.face([f.at(0.052 * cos(q), -0.20 - 0.075 * sin(q), 0.030 + 0.006 * sin(q)) for q in np.linspace(0, 2 * pi, 13)[:-1]], f.z, [(0, 0)] * 12)


def hat(k, f, colour):
    """A felt hat with a broad brim that has been rained on, hung by its crown."""
    g = f.on(0, -0.02, -0.005, pitch=64, roll=7)
    k.tint(k.clay, colour, 0.04)
    n = 20
    ring = lambda a, y, droop=0.0: [g.at(a * cos(q), y + droop * sin(2 * q + 0.6), a * 1.06 * sin(q)) for q in np.linspace(0, 2 * pi, n + 1)[:-1]]
    out = 1 if g.y @ f.z > 0 else -1
    skin(k.clay, [ring(0.155, 0.0, 0.014), ring(0.120, 0.006 * out, 0.008), ring(0.086, 0.010 * out), ring(0.083, 0.055 * out), ring(0.070, 0.085 * out), ring(0.030, 0.094 * out, 0.004)], g.y * out)
    k.tint(k.clay, colour * 0.4, 0.0)
    k.lathe(k.clay, g, [(0.0865, 0.012 * out), (0.0855, 0.030 * out)], n)


def boards_by_the_doors(r):
    """Who cannot read sees by the board what is behind the door: an orange sun over a bed, a flower, and nine beds in a row."""
    k = r.k
    for key, side, u, colour in (("orange", "front", 3.47, OCHRE * vec(1.15, 0.85, 0.5)), ("lilac", "front", 7.78, vec(0.24, 0.11, 0.34)), ("white", "end", 4.00, BONE)):
        w = r.w[side]
        f = w.f.on(w.at(u), 1.565, 0.014, roll=(1.5, -2.5, 0.8)[len(key) % 3])
        s = 0.135
        k.plain(k.oak, f, (-s, s), (-s, s), (-0.010, 0.012), on_oak(BONE * 0.8), skip="b", grain=1)
        for a, b in (((-s, -s), (s, -s)), ((-s, s), (s, s)), ((-s, -s), (-s, s)), ((s, -s), (s, s))):
            k.beam(f.at(*a, 0.008), f.at(*b, 0.008), 0.018, 0.026, on_oak(colour * (0.8 if key != "white" else 0.55)), up=f.z, chip=0, ends=False)
        def bed(x, y, z, c):
            slab(k, f, (x - z, x + z), (y - z * 0.20, y + z * 0.16), c, 0.0135)
            slab(k, f, (x - z * 0.90, x - z * 0.48), (y + z * 0.16, y + z * 0.42), BONE * 0.95, 0.0137)
            slab(k, f, (x - z * 1.06, x - z * 0.90), (y - z * 0.55, y + z * 0.85), c * 0.45, 0.0142)
            slab(k, f, (x + z * 0.90, x + z * 1.06), (y - z * 0.55, y + z * 0.45), c * 0.45, 0.0142)

        if key == "orange":
            bed(0.0, -0.065, 0.085, colour * 0.8)
            brushed(k, f, [(0.046 * cos(q), 0.050 + 0.046 * sin(q)) for q in np.linspace(pi, 0, 9)], [(0.046 * cos(q), 0.050 - 0.046 * sin(q)) for q in np.linspace(pi, 0, 9)], colour, 0.0135)
            leaf(k, f, 0.004, 0.094, 0.040, 0.5, GREEN * 1.2, 0.0145)
        elif key == "lilac":
            bed(0.0, -0.075, 0.085, colour * 1.2)
            stroke(k, f, [(0.0, -0.04), (0.004, 0.02), (0.0, 0.075)], 0.007, GREEN, 0.0135)
            for j in range(11):
                a, b = 0.026 * (1 - j / 13) * sin(2.4 * j), 0.018 + 0.0072 * j
                brushed(k, f, [(a - 0.010, b), (a, b + 0.011), (a + 0.010, b)], [(a - 0.010, b), (a, b - 0.011), (a + 0.010, b)], colour * (1.0 + 0.5 * (j % 3)), 0.0140)
            leaf(k, f, 0.0, -0.01, 0.055, 0.6, GREEN * 1.2, 0.0145)
            leaf(k, f, 0.0, -0.01, 0.050, 2.6, GREEN, 0.0145)
        else:
            for j in range(9):
                bed(-0.072 + 0.072 * (j % 3), 0.064 - 0.074 * (j // 3), 0.026, [BLUE * 1.6, RED, OCHRE, GREEN * 1.4, WINE, BLUE][(j * 5) % 6])
        for x, y in ((0, s - 0.018), (0, -s + 0.018)):
            k.pole(f.at(x, y, 0.010), f.at(x, y, 0.019), 0.005, IRON * 1.5, k.iron, 5, 0.8)


def marks(r):
    """What those who wait do with a knife, and with a burnt stick."""
    k, rnd = r.k, r.r
    w = r.w["front"]
    # How tall the children of the house were, one summer after the other, on the post at the head of the corridor.
    x = w.at(10.60)
    k.tint(k.clay, TIMBER * 0.10, 0.0)
    for y in (0.83, 0.885, 0.955, 1.01, 1.035, 1.12, 1.215, 1.29):
        a = x - 0.085 + rnd.uniform(0, 0.02)
        b = a + rnd.uniform(0.035, 0.060)
        k.clay.face([w.f.at(p, h, 0.0765) for p, h in ((a, y), (b, y + 0.003), (b, y + 0.006), (a, y + 0.0055))], w.f.z, [(0, 0)] * 4)
    # By the box under the window, at the height of a child who sits: an ox, with all its legs on one side.
    w = r.w["end"]
    x, y = w.at(1.17), 0.66
    coal = vec(0.045, 0.040, 0.036)
    s = lambda a, b: (x + 0.15 * a, y + 0.15 * b)
    for line in (((-0.6, 0.35), (-0.2, 0.46), (0.3, 0.42), (0.62, 0.36)), ((-0.6, 0.35), (-0.66, 0.05), (-0.52, -0.02), (0.1, -0.08), (0.5, 0.0), (0.62, 0.36)), ((0.62, 0.36), (0.80, 0.52), (1.02, 0.40), (0.98, 0.20), (0.70, 0.16)), ((0.82, 0.52), (0.78, 0.74), (0.90, 0.84)), ((0.94, 0.48), (1.06, 0.68), (1.02, 0.80)),
                 ((-0.45, -0.02), (-0.47, -0.45)), ((-0.25, -0.04), (-0.22, -0.46)), ((0.22, -0.07), (0.20, -0.47)), ((0.42, -0.02), (0.45, -0.44)), ((-0.62, 0.30), (-0.80, 0.10), (-0.78, -0.12))):
        stroke(k, w.f, [s(*p) for p in line], 0.0075, coal * rnd.uniform(0.9, 1.7), 0.0052)
    # So many nights has somebody slept here, in fives.
    x, y = r.w["end"].at(5.62), 1.42
    for j in range(13):
        a = x - 0.018 * j - 0.022 * (j // 5)
        if j % 5 == 4:
            stroke(k, w.f, [(a + 0.085, y + 0.010), (a + 0.045, y + 0.026), (a + 0.004, y + 0.046)], 0.006, coal, 0.0056)
        else:
            stroke(k, w.f, [(a, y), (a + 0.002, y + 0.028), (a + rnd.uniform(-0.004, 0.004), y + 0.056)], 0.006, coal * rnd.uniform(0.9, 1.6), 0.0052)


def make(r):
    k = r.k
    planks(r)
    under_the_roof(r)
    for side in r.w:
        r.hem(side)
    bare = dict(front=[(0.36, 0.82, 1.50, 1.83)], end=[(4.52, 4.94, 0.30, 0.58)], west=[], east=[])
    for side in r.w:
        daub(r, side, bare[side])
        for a, b, c, d in bare[side]:
            fallen(r, side, (a, b), (c, d))
    river(r, "front")
    river(r, "end")
    timbers(r)
    faded(r)
    r.doorways()
    r.windows()
    f, e = r.w["front"].f, r.w["end"].f
    hull = vec(0.15, 0.075, 0.035)
    boat(k, f, r.w["front"].at(9.05), 0.60, hull, BONE * 0.95, RED * 0.95)
    swan(k, f, r.w["front"].at(8.05), 0.26)
    boat(k, f, r.w["front"].at(5.28), 0.50, hull * 1.25, OCHRE, WINE * 1.3)
    boat(k, f, r.w["front"].at(4.16), 0.42, hull * 0.9, BONE * 0.9, BLUE * 1.1)
    boat(k, e, r.w["end"].at(1.95), 0.26, hull, BONE * 0.9, GREEN * 1.2, way=1, y=RAIL + 0.005)
    reeds(k, f, r.w["front"].at(5.72), 7)
    reeds(k, e, r.w["end"].at(8.75), 11)
    reeds(k, f, r.w["front"].at(0.95), 6)
    for side, u, y, size, colour, way in (("front", 9.80, 0.55, 0.19, OCHRE * 0.9, -1), ("front", 8.72, 0.66, 0.15, BONE * 0.7, -1), ("front", 7.95, 0.42, 0.22, RED * 0.7, -1), ("front", 5.55, 0.62, 0.16, BONE * 0.7, -1), ("front", 4.70, 0.48, 0.21, OCHRE * 0.85, -1), ("end", 9.00, 0.62, 0.20, BONE * 0.7, 1), ("end", 8.45, 0.45, 0.15, RED * 0.7, 1), ("end", 2.65, 0.55, 0.20, OCHRE * 0.85, 1)):
        fish(k, r.w[side].f, r.w[side].at(u), y, size, colour, way)
    for u in LANTERNS:
        lantern(r, r.w["front"].f, r.w["front"].at(u), r.high - 0.10, 300_000)
    boards_by_the_doors(r)
    marks(r)
    mat(r, (3.05, 8.75), 16.30, 0.60)
    by_the_window(r)
    who_waits(r)
    candles(r)


# Where the eye is, where it looks, and the angle from top to bottom: U, height over the floor, V.
VIEWS = dict(
    hall=((10.95, 1.62, 16.62), (3.0, 1.05, 16.60), 70),
    back=((1.05, 1.60, 16.70), (8.0, 1.10, 16.55), 70),
    shelf=((9.35, 1.55, 16.30), (10.15, 1.25, 17.15), 62),
    pegs=((8.75, 1.60, 16.30), (6.7, 1.05, 17.15), 70),
    nook=((2.55, 1.60, 16.45), (0.75, 0.75, 16.70), 66),
    shoes=((4.95, 1.45, 16.35), (6.0, 0.35, 17.1), 60),
    river=((7.35, 1.55, 16.95), (9.4, 1.05, 16.0), 70),
    ladder=((4.6, 1.6, 16.25), (2.6, 1.1, 17.2), 70),
)
