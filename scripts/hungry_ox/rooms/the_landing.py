"""The west corridor on the loft of the Hungry Ox: ten metres of it, a metre and a bit wide, from the head of the stair to a
window on the yard, with the orange door and the lilac one on the one side and the white door on the other.

Whoever painted the rooms began a river here, in the blue-green that was left from the hall: water as high as the hand along
both walls, and boats on it that are all on their way to the window. Since then people have hung a ladder before it, and
pegs, and a shelf for the candlesticks that the guests take with them to bed.
"""
from math import cos, exp, log, radians, sin

from loft import leaf
from room import hanging
from shell import *  # noqa: F403

# The walls here are smoothed by hand, with straw in the clay: a picture of their own (`paint_landing.py`), as light as the lime elsewhere.
pictures.FILES["daub"] = "ox_daub"
pictures.KINDS["plaster"] = ("daub", tuple(0.95 * vec(0.390, 0.330, 0.244) / pictures.even("daub")))
pictures.TILES["plaster"], pictures.FINE["daub"] = 2.0, pictures.FINE["lime"]
pictures.add("rush", 0.45)
# The window is small and the corridor narrow, and by day the light from it is what one goes towards. And the lanterns may dazzle.
TONE = dict(always=1.95, day=40.0, glare=1.5)
FILL = [((u, 1.3, 16.60), much) for u, much in ((1.3, 11_000), (4.0, 8_000), (7.0, 8_000), (9.9, 8_000))]

RAIL = 0.96
# The water, deep and where the brush was nearly dry, and the lime under it all.
DEEP, SHOAL, FOAM = SEA * 1.05, vec(0.10, 0.25, 0.22), BONE * 0.92
# He drew with a thin brush round all that he had filled.
INK = vec(0.060, 0.038, 0.026)
LIME = LIMED * 1.02
# The heavy timbers go across here, each on a post at either side. Between them are the joists.
FRAMES = (1.52, 3.63, 5.88, 8.32, 10.60)
JOIST = 0.58
# Each with how strong it is. The one in the nook is a small one, for whoever looks for the pail in the dark.
LANTERNS = {1.84: 165_000, 5.02: 290_000, 9.42: 300_000}
# Where the rain came in, before somebody mended the roof, and comes in still when it blows from the yard.
LEAK = (9.62, 17.06)
# Where something hangs or stands before a wall, in U and Y, the lime has corners enough for its shadow, so many metres apart.
BUSY = dict(
    end=[(6.0, 8.3, 0.42, 1.74, 0.066), (1.35, 3.95, 1.10, 1.74, 0.072), (9.3, 10.5, 0.86, 1.50, 0.066), (5.95, 7.25, 0.0, 0.42, 0.07), (3.0, 3.6, 0.0, 0.5, 0.09)],
    front=[(u - 0.5, u + 0.5, 1.28, 2.45, 0.085) for u in LANTERNS] + [(1.0, 2.15, 0.0, 1.1, 0.10)], west=[(0, 20, 0.30, 0.95, 0.10)], east=[])
# And so have the boards: U, V, and how far about it.
FEET = [(6.6, 17.05, 0.72), (3.28, 16.98, 0.34), (1.45, 16.18, 0.42), (9.59, 17.02, 0.30)]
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
    sway = lambda line: [(x + r.normal() * 0.0009, y + r.normal() * 0.0009) for x, y in line]
    top, foot = sway(top), sway(foot)
    thin = lambda x, y: 0.34 * smooth(1.5 * float(noise([(x * 21, y * 17, 2.0)], 61)[0]) + 0.25) if dry else 0.0
    look = lambda x, y: (1 + (LIME * 0.85 / np.maximum(colour, 0.02) - 1) * thin(x, y)) * r.uniform(1 - dry, 1 + dry * 0.6)
    tone = [(look(*a), look(*b)) for a, b in zip(foot, top)]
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


def flaked(k, w, x, y, size, colour):
    """Where a flake of the paint went, with an edge as sharp as it broke."""
    r = k.r
    n = int(r.integers(7, 12))
    k.tint(k.plaster, on_lime(colour), 0.05)
    way = np.sort(r.uniform(0, 2 * pi, n))
    ring = [(x + size * r.uniform(0.35, 1.0) * cos(q) * 1.25, y + size * r.uniform(0.35, 1.0) * sin(q)) for q in way]
    if max(np.diff(np.append(way, way[0] + 2 * pi))) < 2.4:
        k.plaster.face([w.at(a, b, 0.0062) for a, b in ring], w.z, [(a, -b) for a, b in ring])


def bent(k, w, points, wide, base, thick, worn=None):
    """One timber that grew crooked, flat on the wall along a line of places. Its edges are worn. `worn(x, y, edge)` is the colour at each
    place of it, if it has more than one."""
    m, points = k.oak, np.array(points, float)
    way = np.gradient(points, axis=0)
    side = np.stack([-way[:, 1], way[:, 0]], 1) / np.linalg.norm(way, axis=1, keepdims=True)
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(points, axis=0), axis=1))])
    k.tint(m, base if worn is None else vec(1, 1, 1), 0.1)
    edge, own = 0.012, k.r.uniform(0.95, 1.05, (len(points), 2))
    at = lambda i, s, out: w.at(*(points[i] + side[i] * s * wide / 2 * own[i, int(s > 0)]), out)
    for i in range(len(points) - 1):
        j, u, v = i + 1, -run[i], -run[i + 1]
        lines = [(-1.0, -0.02, 0), (-1.0, thick - edge, 0.1), (-1 + 2 * edge / wide, thick, 0.112), (1 - 2 * edge / wide, thick, 0.112 + wide), (1.0, thick - edge, 0.124 + wide), (1.0, -0.02, 0.224 + wide)]
        for (a, za, xa), (b, zb, xb), out in zip(lines, lines[1:], ((-1, 0), (-0.7, 0.7), (0, 1), (0.7, 0.7), (1, 0))):
            s = (side[i] + side[j]) / 2 * out[0]
            tones = worn and [on_oak(worn(*(points[e] + side[e] * f * wide / 2), abs(f))) for e, f in ((i, a), (i, b), (j, b), (j, a))]
            m.face([at(i, a, za), at(i, b, zb), at(j, b, zb), at(j, a, za)], w.way(s[0], s[1], out[1]), [(xa, u), (xb, u), (xb, v), (xa, v)], tones=tones)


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
            size = min([s for a, b, c, d, s in BUSY[side] if min(w.at(a), w.at(b)) < mx < max(w.at(a), w.at(b)) and c < my < d] or [9])
            across, up = ceil((x1 - x0) / size), ceil((y1 - y0) / size)
            for i in range(across):
                for j in range(up):
                    q = [(x0 + (x1 - x0) * (i + e) / across, y0 + (y1 - y0) * (j + g) / up) for e, g in ((0, 0), (1, 0), (1, 1), (0, 1))]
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
        # Shoulders and sleeves, all the way along.
        rub = float(noise([(x * 1.9, y * 2.4, 9.0)], seed + 4)[0])
        c = c * (1 - vec(0.15, 0.19, 0.25) * smooth(0.62 + 1.1 * rub) * smooth(1 - abs(y - 1.24) / 0.27))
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
        # Wave beside wave, as he had seen them in some book, none as long or as high as the next, and here and there he forgot one.
        xs, crest, at = [], [], a
        while at < b:
            long, high = rnd.uniform(0.13, 0.29), rnd.uniform(0.008, 0.027)
            lean = rnd.uniform(0.38, 0.62)
            for e in np.linspace(0, 1, 7)[:-1]:
                up = e**(log(0.5) / log(lean))
                xs.append(at + long * e)
                crest.append(RAIL + 0.004 + high * sin(pi * up) ** 0.9 + 0.003 * sin(2.1 * at))
            at += long
        xs, crest = [x for x in xs if x < b] + [b], crest[:len([x for x in xs if x < b])] + [RAIL + 0.006]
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
    """Bulrushes, each with two long leaves that the wind has hold of."""
    r = k.r
    for j in range(count):
        a, h = x + r.uniform(-0.20, 0.20), r.uniform(0.26, 0.56)
        lean = r.uniform(0.02, 0.16)
        green = vec(0.060, 0.105, 0.045) * r.uniform(0.75, 1.5)
        stem = lambda t: (a + lean * t**2.2, RAIL - 0.11 + (h + 0.11) * t)
        stroke(k, w, [stem(t) for t in np.linspace(0, 1, 9)], 0.0095, green, 0.0046)
        for s in (-1, 1):
            far, up = r.uniform(0.07, 0.17) * s + 0.05, h * r.uniform(0.55, 0.95)
            stroke(k, w, [(a + far * t**1.8, RAIL - 0.11 + (up + 0.10) * (t - 0.30 * t**4)) for t in np.linspace(0, 1, 9)], 0.017, green * r.uniform(0.8, 1.4), 0.0044 + 0.0002 * j)
        if j % 2 == 0:
            stroke(k, w, [stem(t) for t in np.linspace(0.76, 0.95, 5)], 0.030, vec(0.145, 0.070, 0.030), 0.0058)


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
            half = (a + b) / 2
            ends = [c + 0.002]
            while ends[-1] < d - 0.002:
                by = [abs(ends[-1] + 0.05 - u) - far for u, v, far in FEET if abs(v0 + half - v) < far + 0.12]
                ends.append(min(d - 0.002, ends[-1] + (0.085 if by and min(by) < 0 else min(0.40, max(0.085, min(by, default=9))))))
            if len(ends) > 2 and ends[-1] - ends[-2] < 0.03:
                del ends[-2]
            for p, q in zip(ends, ends[1:]):
                fine = 2 if q - p < 0.1 else 1
                across = [(a + g, y + tip), *([((a + g + half) / 2, y + tip / 2)] * (fine - 1)), (half, y - 0.0015), *([((half + b - g) / 2, y - tip / 2)] * (fine - 1)), (b - g, y - tip)]
                for (e0, y0), (e1, y1) in zip(across, across[1:]):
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
    """Plaited rushes, sewn strip by strip, for the sake of those who sleep. Before the white door the strips in the middle are
    worn through, each where it gave way."""
    k, rnd, m = r.k, r.r, r.k.rush
    strips = round(wide / 0.075)
    wide = strips * 0.075
    swing = lambda a: 0.022 * sin(0.9 * a) + 0.012 * sin(2.3 * a + 1)
    lift = lambda a, z: 0.034 * smooth(1 - (a - u[0]) / 0.20) * smooth(1 - z / 0.22) + 0.004 * sin(5 * a + 9 * z) ** 2
    at = lambda a, z, y=0.0: HOUSE.at(a, 0.009 + y + lift(a, z), v + z + swing(a))
    torn = {3: (4.62, 4.80), 4: (4.47, 4.90), 5: (4.44, 5.03), 6: (4.60, 4.86)}
    k.tint(m, vec(1, 1, 1), 0.0)
    for j in range(strips):
        c, d = 0.075 * j + 0.0008, 0.075 * (j + 1) - 0.0008
        runs = [(u[0] + rnd.uniform(0, 0.02), torn[j][0]), (torn[j][1], u[1] - rnd.uniform(0, 0.02))] if j in torn else [(u[0] + rnd.uniform(0, 0.02), u[1] - rnd.uniform(0, 0.02))]
        for a, b in runs:
            n = ceil((b - a) / 0.14)
            xs = np.linspace(a, b, n + 1)

            def tone(x, z):
                tread = smooth(1 - abs(z / wide - 0.5) / 0.40)
                spot = float(noise([(x * 1.6, z * 3.5, 1.0)], 33)[0]) + 0.5 * float(noise([(x * 7, z * 9, 2.0)], 34)[0])
                return vec(0.300, 0.222, 0.112) * (1.08 + 0.30 * spot) * (1 - vec(0.26, 0.28, 0.30) * tread) * (1 - 0.25 * sum(smooth(1 - abs(x - e) / 0.10) for e in torn.get(j, ())))

            for p, q in zip(xs, xs[1:]):
                mid = (c + d) / 2
                for z0, z1, y0, y1 in ((c, mid, 0.0, 0.0022), (mid, d, 0.0022, 0.0)):
                    m.face([at(p, z0, y0), at(q, z0, y0), at(q, z1, y1), at(p, z1, y1)], UP + HOUSE.z * (0.05 if y1 < y0 else -0.05), [(p, z0), (q, z0), (q, z1), (p, z1)], tones=[tone(p, z0), tone(q, z0), tone(q, z1), tone(p, z1)])
            for x, s in ((a, -1), (b, 1)):
                # The blades end as they like.
                for _ in range(9 if j in torn and x not in (runs[0][0], runs[-1][1]) else 5):
                    z, far = rnd.uniform(c, d), rnd.uniform(0.015, 0.075)
                    k.pole(at(x - s * 0.03, z, -0.001), at(x + s * far, z + rnd.uniform(-0.025, 0.025), -0.006), 0.0019, STRAW * rnd.uniform(0.6, 1.2), k.straw, 3, 0.5, ends=False)
    # The edge is bound, and one sees how thick it is.
    xs = np.linspace(u[0] + 0.02, u[1] - 0.02, 42)
    for z in (-0.002, wide + 0.002):
        for p, q in zip(xs, xs[1:]):
            k.pole(at(p, z, -0.003), at(q, z, -0.003), 0.0068, STRAW * rnd.uniform(0.62, 0.95), k.straw, 5, 1.0, ends=False, spread=0.03)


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
def horn_lantern(r, w, x, y, strong, size=1.0, out=0.20):
    """A square lantern of tinned iron with panes of horn, on an arm: it was a boat's. One sees the flame through the horn, which is
    brown by the edges and where it got too hot."""
    k = r.always
    tin = vec(0.060, 0.050, 0.040)
    k.beam(w.at(x, y, 0.0), w.at(x, y, out + 0.05), 0.016, 0.022, IRON, m=k.iron, chip=0)
    bow = [(y - 0.17, 0.0), (y - 0.13, 0.055), (y - 0.055, 0.115), (y - 0.008, 0.145)]
    for (a, b), (c, d) in zip(bow, bow[1:]):
        k.pole(w.at(x, a, b), w.at(x, c, d), 0.006, IRON, k.iron, 5, 1.0, ends=False)
    top = y - 0.075
    for q in np.linspace(0, 2 * pi, 9)[:-1]:
        k.pole(w.at(x + 0.022 * cos(q), top + 0.040 + 0.024 * sin(q), out), w.at(x + 0.022 * cos(q + pi / 4), top + 0.040 + 0.024 * sin(q + pi / 4), out), 0.0034, IRON * 1.3, k.iron, 4, 1.0, ends=False)
    f = w.on(x, top, out, turn=k.r.uniform(-14, 14))
    a, h = 0.060 * size, 0.165 * size
    # The roof: a smoke cap with holes over a pyramid that overhangs.
    k.tint(k.iron, IRON * 2.6, 0.05)
    k.lathe(k.iron, f, [(0.0, 0.016), (0.020 * size, 0.010), (0.034 * size, -0.004), (0.033 * size, -0.010), (0.022 * size, -0.010), (0.022 * size, -0.034)], 12)
    eave, neck, down = a * 1.28, 0.022 * size, 0.034 + 0.040 * size
    for q in range(4):
        g = f.on(0, 0, 0, turn=90 * q)
        k.iron.face([g.at(-eave, -down, eave), g.at(eave, -down, eave), g.at(neck, -0.030, neck), g.at(-neck, -0.030, neck)], g.way(0, 0.9, 0.5), [(0, 0)] * 4)
        k.iron.face([g.at(-eave, -down, eave), g.at(eave, -down, eave), g.at(eave, -down - 0.008, eave), g.at(-eave, -down - 0.008, eave)], g.z, [(0, 0)] * 4)
        k.iron.face([g.at(-eave, -down - 0.008, eave), g.at(eave, -down - 0.008, eave), g.at(a * 0.9, -down - 0.008, a * 0.9), g.at(-a * 0.9, -down - 0.008, a * 0.9)], -UP, [(0, 0)] * 4)
        foot = -down - 0.008 - h
        k.beam(g.at(a, -down - 0.006, a), g.at(a, foot, a), 0.011, 0.011, IRON * 2.2, m=k.iron, chip=0, ends=False)
        for yy, hh in ((foot + 0.005, 0.013), (-down - 0.013, 0.009), (foot + h * 0.60, 0.004)):
            k.beam(g.at(-a, yy, a), g.at(a, yy, a), 0.007, hh, IRON * 2.2, m=k.iron, chip=0, ends=False)
        # The pane, with corners enough for the flame to be seen in it.
        n, rows = 6, 9
        flame = foot + h * 0.46

        def shine(px, py):
            d = float(np.hypot(px, (py - flame) * 0.85))
            core = exp(-((px / (0.0125 * size)) ** 2)) * exp(-(((py - flame) / (0.030 * size)) ** 2))
            glow = exp(-((d / (0.052 * size)) ** 2))
            warm = vec(0.86, 0.56, 0.30) * (0.10 + 0.34 * glow) + vec(1.0, 0.95, 0.85) * 1.5 * core
            return warm * (0.55 if py < foot + 0.02 else 1.0)

        k.lit.brush = vec(1, 1, 1)
        for i in range(n):
            for j in range(rows):
                four = [(-a + 2 * a * (i + e) / n, foot + h * (j + d) / rows) for e, d in ((0, 0), (1, 0), (1, 1), (0, 1))]
                k.lit.face([g.at(px, py, a * 0.94) for px, py in four], g.z, [(0, 0)] * 4, tones=[shine(*p) for p in four])
    k.iron.face([f.at(s * a * 1.08, foot, c * a * 1.08) for s, c in ((-1, -1), (1, -1), (1, 1), (-1, 1))], -UP, [(0, 0)] * 4)
    k.light(f.at(0, foot + h * 0.46, 0), 0.022, strong, True)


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


def boots(k, f, size, base, slump=0.2, shaft=1.0, mud=0.6, fallen=0):
    """A pair, turned over the ankle, as they were pulled off. `shaft` 0 is a low shoe, and 1 goes over the ankle. `fallen` is the
    one that lies down, -1 or 1."""
    m, r = k.clay, k.r
    for s in (-1, 1):
        g = f.on(s * (0.056 + r.uniform(0, 0.012)) * size, 0, r.uniform(-0.03, 0.03), turn=s * 5 + r.uniform(-9, 9))
        if s == fallen:
            g = f.on(s * 0.085 * size, 0.040 * size, 0.035, turn=s * 24, roll=-s * 84)
        rows, shade = [], []
        path = ((90, 0.018, 0.150, 0.008, 0.009), (90, 0.022, 0.141, 0.026, 0.016), (90, 0.026, 0.115, 0.041, 0.021), (88, 0.031, 0.075, 0.046, 0.027), (80, 0.041, 0.032, 0.041, 0.038), (62, 0.056, -0.010, 0.037, 0.054),
                (40, 0.074, -0.038, 0.036, 0.063), (18, 0.097, -0.052, 0.035, 0.055), (6, 0.122, -0.056, 0.036, 0.046))
        path = path[:7 if shaft < 0.2 else 9]
        angles = np.linspace(0, 2 * pi, 15)[:-1]
        for tilt, y, z, a, h in path:
            c_, s_ = cos(radians(tilt)), sin(radians(tilt))
            rows.append([(a * cos(q) + 0.006 * s * max(0.0, z / 0.15), max(0.007, y + h * s_ * sin(q)), z + h * c_ * sin(q)) for q in angles])
            shade.append(0.95)
        # The shaft sinks together over the heel.
        away = slump * r.uniform(0.4, 1.3) * s
        for n_, t_ in enumerate(np.linspace(0.14, 1, 7)) if shaft >= 0.2 else ():
            wide = 0.036 + 0.010 * t_ + 0.0045 * (-1) ** n_ * (0.3 + slump)
            rows.append([(away * 0.055 * t_ * t_ + wide * cos(q), 0.122 + 0.105 * shaft * t_ * (1 - 0.35 * slump) + 0.006 * sin(q + 2 * t_), -0.058 - 0.022 * slump * t_ + wide * 1.22 * sin(q)) for q in angles])
            shade.append(0.82 if n_ % 2 else 1.06)
        tones = []
        for row, tone in zip(rows, shade):
            line = []
            for x, y, z in row:
                much = mud * smooth(1.15 - y / 0.045 + 0.9 * float(noise([(x * 30 + 9 * s, y * 30, z * 22 + size)], 15)[0]))
                # The toe is scuffed.
                c = base * tone * (1 + 0.55 * smooth((z - 0.10) / 0.05))
                line.append(c + (MUD * 0.9 - c) * min(1.0, much))
            tones.append(line)
        k.tint(m, vec(1, 1, 1), 0.06)
        rows = [[g.at(size * x, size * y, size * z) for x, y, z in row] for row in rows]
        skin(m, rows, tones=np.array(tones))
        edge = rows[-1]
        k.tint(m, base * 1.5, 0.03)
        middle, down = sum(edge) / len(edge), g.y * size
        skin(m, [edge, [middle + (p - middle) * 0.90 - down * 0.003 for p in edge]], g.y)
        k.tint(m, base * 0.25, 0.0)
        floor_ = [middle + (p - middle) * 0.72 - down * (0.09 if shaft >= 0.2 else 0.045) for p in edge]
        skin(m, [[middle + (p - middle) * 0.90 - down * 0.003 for p in edge], floor_], g.y)
        m.face(floor_, g.y, [(0, 0)] * 14)
        # The sole, and a thong round the ankle.
        k.tint(m, base * 0.45, 0.0)
        sole = [(z, a) for z, a in ((-0.128, 0.016), (-0.10, 0.036), (-0.03, 0.036), (0.07, 0.046), (0.12, 0.038), (0.147, 0.014))]
        outline = [(a + 0.003, z) for z, a in sole] + [(-a - 0.003, z) for z, a in sole[::-1]]
        ring = [[g.at(size * x, size * y, size * z) for x, z in outline] for y in (0.0, 0.0085)]
        skin(m, ring)
        if s == fallen:
            m.face(ring[0], -g.y, [(0, 0)] * len(outline))
        if shaft >= 0.2:
            for p, q in zip(rows[8], rows[8][1:] + rows[8][:1]):
                k.pole(p, q, 0.0036 * size, base * 0.6, m, 4, 1.0, ends=False, spread=0.0)


def pattens(k, f, size):
    """Wooden soles on two ridges each, to go through the yard in with one's shoes on."""
    wood, m = vec(0.255, 0.175, 0.098), k.clay
    for s in (-1, 1):
        g = f.on(s * 0.062, 0, k.r.uniform(-0.03, 0.03), turn=s * 3 + k.r.uniform(-7, 7))
        sole = [(-0.128, 0.018), (-0.10, 0.037), (-0.03, 0.034), (0.07, 0.048), (0.12, 0.040), (0.150, 0.012)]
        outline = [(a, z) for z, a in sole] + [(-a, z) for z, a in sole[::-1]]
        k.tint(m, wood, 0.05)
        ring = lambda y, by=1.0: [g.at(size * x * by, size * y, size * z * by) for x, z in outline]
        skin(m, [ring(0.034), ring(0.052)])
        skin(m, [ring(0.052), ring(0.054, 0.93)], g.y)
        m.face(ring(0.054, 0.93), g.y, [(0, 0)] * len(outline), tones=[vec(1, 1, 1) * (0.62 if abs(z) < 0.09 or z < 0 else 1.0) for _, z in outline])
        for z in (-0.085, 0.060):
            k.plain(m, g, (-0.034 * size, 0.034 * size), (0.0, 0.036 * size), ((z - 0.014) * size, (z + 0.014) * size), MUD * 0.9)
        strap = [[g.at(size * 0.047 * cos(q), size * (0.046 + 0.052 * sin(q)), size * (z + 0.012 * sin(q))) for q in np.linspace(0, pi, 10)] for z in (0.022, 0.060)]
        k.tint(m, vec(0.075, 0.050, 0.034), 0.03)
        skin(m, strap, g.y)
        skin(m, [[p - g.y * 0.003 for p in row] for row in strap], -g.y)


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
        paint, front = painted(SEA * 1.5, 31 + j, ""), deep - 0.022 + rnd.uniform(0, 0.004)
        k.tint(k.oak, vec(1, 1, 1) * rnd.uniform(0.9, 1.1), 0.0)
        ys = (0.03, 0.10, 0.17, 0.24, 0.31, high - 0.03)
        for y0, y1 in zip(ys, ys[1:]):
            q = [(a + 0.003, y0), (b - 0.003, y0), (b - 0.003, y1), (a + 0.003, y1)]
            k.oak.face([f.at(x, y, front) for x, y in q], f.z, [(x + 0.31 * j, -y) for x, y in q], tones=[on_oak(paint(x, y + (0.5 if y > 0.2 else 0.12), 0.3)) for x, y in q])
        for x, s in ((a + 0.003, -1), (b - 0.003, 1)):
            k.oak.face([f.at(x, 0.03, front - 0.02), f.at(x, high - 0.03, front - 0.02), f.at(x, high - 0.03, front), f.at(x, 0.03, front)], f.x * s, [(0, 0), (0, -0.4), (0.02, -0.4), (0.02, 0)], tones=[on_oak(SOOT)] * 4)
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
    k.tint(k.linen, BLUE * 0.50 + 0.035, 0.0)
    for a in (6, 7):
        for b in (3, 4):
            k.linen.face([at(a, b), at(a + 1, b), at(a + 1, b + 1), at(a, b + 1)], UP, [(0.07 * (a + d), 0.05 * (b + e)) for d, e in ((0, 0), (1, 0), (1, 1), (0, 1))])
    edge = [at(6, 3), at(7, 3), at(8, 3), at(8, 4), at(8, 5), at(7, 5), at(6, 5), at(6, 4), at(6, 3)]
    for p, q in zip(edge, edge[1:]):
        for e in np.arange(0.125, 1.0, 0.25):
            o = p + (q - p) * e
            k.pole(o - (q - p) * 0.07 + UP * 0.001, o + (q - p) * 0.07 + UP * 0.001, 0.0021, BONE * 0.9, k.clay, 3, 1.0, ends=False)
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
    over_line(k, line, 0.13, 0.36, 0.44, 0.30, vec(0.215, 0.062, 0.048), 1, fringe=22)
    over_line(k, line, 0.64, 0.40, 0.37, 0.33, vec(0.50, 0.44, 0.335), 2)


def painted(colour, seed, key):
    """Paint on oak, forty years old. It is gone where hands and baskets come by, at the edges and by the floor, and has paled."""
    colour = np.asarray(colour) * 0.58 + vec(0.16, 0.14, 0.12) * 0.62
    bare = vec(0.150, 0.098, 0.058)

    def worn(x, y, edge):
        streak = float(noise([(x * 23 + seed, y * 2.6, 0.4)], 7 + seed)[0]) + 0.6 * float(noise([(x * 60, y * 9, 1.4)], 8 + seed)[0])
        much = 0.34 * edge + 0.66 * smooth(1 - abs(y - 1.06) / 0.34) + 0.62 * smooth(1 - y / 0.26) + 0.50 * streak - 0.50
        c = colour * (1 + 0.16 * streak)
        return c + (bare - c) * min(0.92, smooth(much * 1.6))

    return worn


def doorways(r):
    """As `Room.doorways` has it, but for the frames: each has the colour of the room behind it, and that is worn."""
    k = r.k
    for w in r.w.values():
        for n, (key, a, b, lo, hi, door) in enumerate(w.holes):
            if key == "window":
                continue
            deep = (door.line[2] - door.line[1]) / 2
            if door.leaf:
                deep = 0.04 if plan.into(door) == r.name else 2 * deep - 0.02
            reveal(k, w.f, (a, b, lo, hi), deep=deep, base=on_lime(LIMED * 0.7), sill=False)
            worn = painted(door.paint or TIMBER, 3 * n + len(key), key)
            wide = min(0.14, a - 0.005, w.long - b - 0.005)
            for x in (a - wide / 2, b + wide / 2) if wide > 0.04 else ():
                bent(k, w.f, [(x + 0.003 * sin(5 * y + x), y) for y in np.linspace(lo - 0.02, hi + wide, 17)], wide, TIMBER, 0.072, worn)
            top = min(0.16, r.high - hi - 0.02)
            bent(k, w.f, [(x, hi + top / 2) for x in np.linspace(a - wide * 1.3, b + wide * 1.3, 9)], top, TIMBER, 0.085, worn)
            k.beam(w.f.at(a, lo - 0.012, -deep / 2 + 0.01), w.f.at(b, lo - 0.012, -deep / 2 + 0.01), deep + 0.02, 0.03, WORN * 1.1, chip=0, cut=0.45, ends=False)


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
    x0, x1 = end.at(7.20), end.at(6.00)
    shoes = end.f
    k.beam(shoes.at(x0, 0.045, 0.15), shoes.at(x1, 0.045, 0.15), 0.25, 0.026, BOARDS * 0.50, chip=0.008, cut=0.3)
    for x in (x0 + 0.12, x1 - 0.12):
        k.beam(shoes.at(x, 0.016, 0.03), shoes.at(x, 0.016, 0.27), 0.045, 0.032, BOARDS * 0.4, chip=0.004)
    boots(k, shoes.on(x0 + 0.15, 0.058, 0.150, turn=5), 1.05, vec(0.150, 0.088, 0.046), 0.95)
    pattens(k, shoes.on(x0 + 0.43, 0.058, 0.155, turn=-4), 1.0)
    boots(k, shoes.on(x0 + 0.71, 0.058, 0.155, turn=-6), 0.98, vec(0.052, 0.044, 0.040), 0.4, shaft=0.5)
    boots(k, shoes.on(x0 + 0.965, 0.058, 0.165, turn=12), 0.66, vec(0.215, 0.135, 0.070), 0.1, shaft=0.0, mud=0.9)
    # There was no space for the last, who was tired too.
    boots(k, end.f.on(x0 - 0.20, 0.004, 0.205, turn=-14), 1.02, vec(0.120, 0.112, 0.100), 1.2, mud=0.8, fallen=-1)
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
    mantle(k, end.f.on(xs[0] + 0.03, y, 0.045), 0.46, 1.10, vec(0.180, 0.108, 0.060), 3, lean=0.02)
    mantle(k, end.f.on(xs[3], y, 0.045), 0.37, 0.80, vec(0.082, 0.108, 0.142), 11, mud=0.10, lean=-0.015, neck=0.13)
    hood(k, end.f.on(xs[2], y, 0.045), vec(0.205, 0.058, 0.042))
    hat(k, end.f.on(xs[4], y + 0.035, 0.085), vec(0.155, 0.115, 0.075))
    hanging(k, end.f.at(xs[6], y + 0.022, 0.085), "line")
    # The ladder to the hatch hangs across the river.
    w = end.f
    a, b = end.at(3.86), end.at(1.42)
    a, b = min(a, b), max(a, b)
    y0, y1, z = 1.33, 1.64, 0.085
    for y, tone in ((y0, 1.0), (y1, 0.9)):
        k.pole(w.at(a, y, z), w.at(b, y + 0.006, z), 0.026, WORN * 0.72 * tone, n=12, thin=0.84)
    for j in range(8):
        x = a + 0.17 + (b - a - 0.34) * j / 7
        k.pole(w.at(x, y0 - 0.02, z), w.at(x, y1 + 0.02, z), 0.0145, WORN * rnd.uniform(0.55, 1.2), n=8, thin=1.0)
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


MUD = vec(0.195, 0.145, 0.092)


def mantle(k, f, wide, long, colour, seed=0, mud=0.16, lean=0.0, neck=0.16):
    """Wool on a peg. It hangs by the neck, so that the shoulders fall to either side, and a few folds begin there. They go apart
    downwards, no two alike, and the smaller give out before they are at the hem."""
    m, r = k.linen, np.random.default_rng(900 + seed)
    n, ts = 42, (0.0, 0.02, 0.05, 0.10, 0.17, 0.26, 0.36, 0.47, 0.58, 0.69, 0.79, 0.88, 0.95, 1.0)
    middle = np.sort(r.uniform(-0.85, 0.85, 4) * 0.45 + np.array([-0.62, -0.18, 0.24, 0.66]) * 0.75)
    folds = [(c * r.uniform(0.35, 0.6), c, r.uniform(0.075, 0.15), r.uniform(0.034, 0.062), r.uniform(0.0, 0.14), 1.0 if j % 2 else r.uniform(0.3, 1.0)) for j, c in enumerate(middle)]
    rows, shade = [], []
    wave = r.uniform(0, 6, 4)
    for t in ts:
        row, tone = [], []
        half = wide / 2 * (0.30 + 0.70 * smooth(t / 0.72) ** 0.8)
        for j in range(n + 1):
            s = 2 * j / n - 1
            deep = 0.0
            for c0, c1, w, high, start, last in folds:
                c = c0 + (c1 - c0) * smooth(t / 0.6)
                deep += high * smooth((t - start) / 0.30) * (1 - (1 - last) * smooth((t - 0.45) / 0.5)) * exp(-(((s - c) / w) ** 2))
            deep += 0.004 * sin(9 * s + wave[0] + 3 * t) * smooth(t / 0.2)
            fall = neck * abs(s) ** 1.5 * (1 - 0.72 * t)
            hem = 0.016 * sin(2.6 * s + wave[1]) + 0.007 * sin(8 * s + wave[2]) - 0.35 * deep
            belly = (0.040 + 0.022 * smooth(t / 0.2)) * (1 - abs(s) ** 4) + 0.010
            x = half * (s + 0.05 * sin(3 * s + wave[3])) + lean * t * t + 0.006 * sin(5 * t + 2 * s)
            row.append(f.at(x, 0.012 - long * t * (1 + hem) - fall, belly + deep))
            dirt = smooth((t - (1 - mud) + 0.09 * float(noise([(s * 3, 0.3, seed)], 5)[0]) + 0.05 * float(noise([(s * 11, t * 9, seed)], 6)[0])) / (mud * 0.7)) if mud else 0.0
            worn = 1 + 0.10 * float(noise([(s * 2.5, t * 5, seed + 0.5)], 7)[0])
            c = colour * worn * (0.52 + 0.52 * min(1.0, deep / 0.036))
            tone.append(c + (MUD - c) * 0.75 * dirt)
        rows.append(row)
        shade.append(tone)
    k.tint(m, vec(1, 1, 1), 0.0)
    before = len(m.uv)
    skin(m, rows, f.z, np.array(shade))
    # Wool is spun finer than the sheets of the house.
    for q in range(before, len(m.uv)):
        m.uv[q] = tuple(np.asarray(m.uv[q]) * 1.7)
    # The collar is rolled, and has a loop.
    for p, q in zip(rows[0], rows[0][1:]):
        k.pole(p, q, 0.0085, colour * 0.9, k.clay, 6, 1.0, ends=False, spread=0.03)
    middle = rows[0][n // 2]
    k.pole(middle, middle + UP * 0.020 + f.z * 0.004, 0.0035, colour * 0.6, k.clay, 5, 1.0, ends=False)


def hood(k, f, colour):
    """A hood with its cape: the cape below, and over it the hood itself, which hangs empty."""
    mantle(k, f.on(0, 0, -0.008), 0.27, 0.43, colour, 7, mud=0.0, neck=0.10)
    rows = []
    for t in np.linspace(0, 1, 9):
        wide = 0.040 + 0.045 * sin(pi * min(1.0, t * 1.05)) ** 0.8
        rows.append([f.at(wide * cos(q) + 0.012 * t, 0.006 - 0.225 * t - 0.018 * sin(q), 0.058 + (0.016 + 0.030 * sin(pi * t) ** 0.7) * sin(q) * (1 + 0.16 * sin(3 * q + 5 * t))) for q in np.linspace(0, 2 * pi, 19)[:-1]])
    k.tint(k.linen, colour * 1.08, 0.03)
    skin(k.linen, rows)
    # Its tail, long as the fashion was when it was made.
    way = [f.at(0.018, -0.205, 0.070), f.at(0.030, -0.26, 0.078), f.at(0.026, -0.33, 0.080), f.at(0.040, -0.41, 0.074), f.at(0.036, -0.50, 0.066)]
    for j, (p, q) in enumerate(zip(way, way[1:])):
        k.pole(p, q, 0.017 - 0.003 * j, colour * 0.95, k.linen, 7, 0.82, ends=j == 3)


def over_line(k, line, x, wide, front, back, colour, seed, fringe=0):
    """A cloth over a line. Its corners hang lowest, the line sinks under it, and it has the folds that a wet hand left."""
    r = np.random.default_rng(700 + seed)
    m, n = k.linen, 20
    c, w = np.sort(r.uniform(0.08, 0.92, 4)), r.uniform(0.05, 0.13, 4)
    high = r.uniform(0.010, 0.026, 4)
    shift = r.uniform(0, 6, 3)

    def at(s, t, side):
        long = front if side > 0 else back
        deep = sum(h * exp(-(((s - a) / b) ** 2)) for a, b, h in zip(c, w, high)) * smooth(t / 0.45)
        y = -0.010 * sin(pi * s) - long * t * (1 + 0.10 * (2 * s - 1) ** 2 + 0.035 * sin(5 * s + shift[0]))
        gather = 1 - 0.16 * t * (1 - t) * 2 - 0.05 * t
        return line.at(x + wide / 2 + wide * (s - 0.5) * gather + 0.010 * t * sin(3 * t + shift[1]), y, side * (0.006 + 0.012 * smooth(t / 0.15)) + deep * (1 if side > 0 else 0.5) + 0.004 * sin(13 * s + shift[2]) * t)

    k.tint(m, vec(1, 1, 1), 0.0)
    ts = np.linspace(0, 1, 11)
    for side, steps in ((1, ts), (-1, ts[::2])):
        rows = [[at(s, t, side) for s in np.linspace(0, 1, n + 1)] for t in steps]
        tone = np.array([[colour * (1 + 0.10 * float(noise([(s * 4, t * 3, seed)], 3)[0])) * (0.92 if t > 0.95 else 1.0) for s in np.linspace(0, 1, n + 1)] for t in steps])
        skin(m, rows, line.z * side, tone)
        # A cloth is seen from both sides.
        skin(m, [[p - line.z * side * 0.002 for p in row] for row in rows], -line.z * side, tone * 0.8)
        for j in range(fringe):
            p = at((j + 0.5) / fringe, 1.0, side)
            k.pole(p + UP * 0.003, p + line.way(r.uniform(-0.3, 0.3), -1, 0.1) * r.uniform(0.030, 0.048), 0.0024, colour * r.uniform(0.7, 1.1), k.clay, 3, 0.6, ends=False)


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
    """Who cannot read sees by the board what is behind the door: an orange over a bed, a flower over a bed, and nothing but beds."""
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
            for j in range(4):
                bed(-0.056 + 0.112 * (j % 2), 0.040 - 0.100 * (j // 2), 0.046, [BLUE * 1.2, RED * 0.9, GREEN * 1.2, OCHRE * 0.9][j])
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
    doorways(r)
    r.windows()
    f, e = r.w["front"].f, r.w["end"].f
    hull = vec(0.15, 0.075, 0.035)
    boat(k, f, r.w["front"].at(9.05), 0.60, hull, BONE * 0.95, RED * 0.95)
    swan(k, f, r.w["front"].at(7.98), 0.30, y=RAIL - 0.235)
    boat(k, f, r.w["front"].at(5.28), 0.50, hull * 1.25, OCHRE, WINE * 1.3)
    boat(k, f, r.w["front"].at(4.16), 0.42, hull * 0.9, BONE * 0.9, BLUE * 1.1)
    boat(k, e, r.w["end"].at(1.95), 0.26, hull, BONE * 0.9, GREEN * 1.2, way=1, y=RAIL + 0.005)
    reeds(k, f, r.w["front"].at(5.72), 7)
    reeds(k, e, r.w["end"].at(8.75), 11)
    reeds(k, f, r.w["front"].at(0.95), 6)
    for side, u, y, size, colour, way in (("front", 9.80, 0.55, 0.19, OCHRE * 0.9, -1), ("front", 8.72, 0.66, 0.15, BONE * 0.7, -1), ("front", 7.95, 0.42, 0.22, RED * 0.7, -1), ("front", 5.55, 0.62, 0.16, BONE * 0.7, -1), ("front", 4.70, 0.48, 0.21, OCHRE * 0.85, -1), ("end", 9.00, 0.62, 0.20, BONE * 0.7, 1), ("end", 8.45, 0.45, 0.15, RED * 0.7, 1), ("end", 2.65, 0.55, 0.20, OCHRE * 0.85, 1)):
        fish(k, r.w[side].f, r.w[side].at(u), y, size, colour, way)
    for u, strong in LANTERNS.items():
        horn_lantern(r, r.w["front"].f, r.w["front"].at(u), r.high - 0.10, strong, 1.0 if strong > 200_000 else 0.82)
    for side, count in (("front", 120), ("end", 130)):
        w = r.w[side]
        for _ in range(count):
            x, y = r.r.uniform(0.05, w.long - 0.05), RAIL - 0.03 - abs(r.r.normal()) * 0.22
            if y < 0.12 or any(a - 0.05 < x < b + 0.05 and c < y < d for a, b, c, d in w.gaps + bare[side]):
                continue
            # Where one came off the next one follows.
            for _ in range(int(r.r.integers(1, 4))):
                flaked(k, w.f, x + r.r.normal() * 0.035, min(RAIL - 0.02, y + r.r.normal() * 0.03), r.r.uniform(0.006, 0.024), LIME * r.r.uniform(0.60, 0.88))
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
