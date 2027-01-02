"""The west corridor on the loft of the Hungry Ox: ten metres of it, a metre and a bit wide, from the head of the stair to a
window on the yard, with the orange door and the lilac one on the one side and the white door on the other.

Whoever painted the rooms began a river here, in the blue-green that was left from the hall: water as high as the hand along
both walls, and boats on it that are all on their way to the window (`paint_landing.py` has it). Since then people have hung a ladder before it, and
pegs, and a shelf for the candlesticks that the guests take with them to bed.
"""
from math import cos, exp, radians, sin

import drape
from loft import leaf
from shell import *  # noqa: F403

# The walls here are smoothed by hand, with straw in the clay: a picture of their own (`paint_landing.py`), as light as the lime elsewhere.
pictures.FILES["daub"] = "ox_daub"
pictures.KINDS["plaster"] = ("daub", tuple(0.95 * vec(0.390, 0.330, 0.244) / pictures.even("daub")))
pictures.TILES["plaster"], pictures.FINE["daub"] = 2.0, pictures.FINE["lime"]
# And once more with the river on it, as high as the picture is: two metres of wall with water, and the same two with what is on the water.
pictures.FILES["river"] = "ox_river"
pictures.KINDS["river"], pictures.TILES["river"] = ("river", pictures.KINDS["plaster"][1]), 2.0
FINE = dict(river=pictures.FINE["lime"])
pictures.add("rush", 0.45)
pictures.FILES["weave"] = "ox_weave"
pictures.KINDS["linen"], pictures.TILES["linen"] = ("weave", None), 0.40
# The painted boards, the signs and the saint, each in its place on one picture.
pictures.FILES["trim"] = "ox_trim"
pictures.KINDS["trim"], pictures.TILES["trim"] = ("trim", (1, 1, 1)), 1.0
FINE["trim"] = 0.22
STRIPS = ("orange", "lilac", "white", "sea")
SIGNS = dict(orange=(0.01, 0.01, 0.39, 0.39), lilac=(0.41, 0.01, 0.79, 0.39), white=(0.81, 0.01, 1.19, 0.39), saint=(1.21, 0.01, 1.50, 0.39))
# The window is small and the corridor narrow, and by day the light from it is what one goes towards. And the lanterns may dazzle.
TONE = dict(always=1.35, day=390.0, evening=2.6, glare=3.2, even=0.016, about=0.85, way=1.1)
FILL = [((u, 1.3, 16.60), much) for u, much in ((1.3, 7_500), (4.0, 7_500), (7.0, 8_000), (9.9, 8_500))]
# By day some light comes in from the head of the stair, as a share of what the sky gives.
DAYSPILL = dict(landing=0.021)
# Where something stands on wood or before a wall, how far about it that has corners for its shadow, how close they are, and in which mesh.
TOUCHES = []
# What the wood here looks like in the light. It is not all of one tree: the frame of the house is oak that has gone grey, the boards
# are paler where people walk, smoke has been at what is overhead, and whatever has a handle is ash.
TIMBER, BOARDS, WORN = on_oak(vec(0.138, 0.107, 0.079)), on_oak(vec(0.270, 0.192, 0.122)), on_oak(vec(0.225, 0.156, 0.094))
OVERHEAD, ASH = on_oak(vec(0.110, 0.084, 0.062)), on_oak(vec(0.335, 0.250, 0.160))
PINE = on_oak(vec(0.300, 0.205, 0.108))
# And what a brush that lies on a picture of wood is on a thing that has none, as the end of a stick.
BARE = 1 / on_oak(vec(1, 1, 1))

RAIL = 0.96
LIME = LIMED * 1.02
# The heavy timbers go across here, each on a post at either side. Between them are the joists.
FRAMES = (1.52, 3.63, 5.88, 8.32, 10.60)
JOIST = 0.58
# Each with how strong it is, and whether it burns by day too. The one in the nook is a small one, for whoever looks for the pail in the
# dark, and there somebody puts the light to it at dusk. By the head of the stair one always burns, for whoever goes down.
LANTERNS = {1.84: (220_000, False), 5.02: (190_000, True), 9.42: (170_000, True)}
# In the evening those that always burn have a new candle.
MORE = 190_000
# The shadow of the broom goes aslant over the wall, and the braces are bent piece by piece.
SOFT = dict(river=0.05, oak=0.03)
# The day comes by one window along both walls, and leaves the shadow of a ladder on them.
CALM = (0.30, 4)
# Where the rain came in, before somebody mended the roof, and comes in still when it blows from the yard.
LEAK = (9.62, 17.06)
# Where something hangs or stands before a wall, in U and Y, the lime has corners enough for its shadow, so many metres apart.
BUSY = dict(
    end=[(6.0, 8.3, 0.42, 1.74, 0.055), (1.35, 3.95, 0.98, 1.74, 0.046), (9.3, 10.5, 0.86, 1.50, 0.066), (5.95, 7.25, 0.0, 0.42, 0.07), (3.0, 3.6, 0.0, 0.5, 0.09)],
    front=[(u - 0.5, u + 0.5, 1.28, 2.45, 0.085) for u in LANTERNS] + [(1.0, 2.15, 0.0, 1.1, 0.10)], west=[(0, 20, 0.30, 0.95, 0.10)], east=[])
# And so have the boards: U, V, and how far about it.
FEET = [(6.6, 17.05, 0.72), (3.34, 17.02, 0.30), (1.45, 16.18, 0.42), (9.59, 17.02, 0.30)]
STRAW = vec(0.30, 0.225, 0.105)
# Where each thing is in the second half of the picture, from and to, and where it stands there.
AFLOAT = dict(red=(2.0, 2.5, 2.25), yellow=(2.5, 3.0, 2.75), blue=(3.0, 3.44, 3.25), heron=(3.44, 4.0, 3.72))
# What is painted between two posts or doors: where the first of them stands, in U, and all that one sees there. `fish` is under water.
PAINTED = dict(
    front={(8.32, 10.60): ("red", 9.00, ("red", "yellow", "blue", "fish")), (7.35, 8.32): ("heron", 7.86, ("heron",)), (3.63, 5.88): ("blue", 4.22, ("blue", "heron", "fish")), (0.45, 1.52): ("yellow", 0.95, ("yellow", "fish"))},
    end={(8.32, 10.60): ("heron", 8.72, ("heron", "fish")), (5.30, 5.88): ("red", 5.58, ("red",)), (1.52, 3.63): ("blue", 2.05, ("fish",)), (5.88, 8.32): ("red", 9.5, ("fish",))}, west={}, east={})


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
    # Where all of a row lies in one place, it looks the way that those beside it do together.
    for i in (0, len(p) - 1) if round_ else ():
        if np.linalg.norm(p[i] - p[i].mean(0), axis=1).max() < 1e-4:
            n[i] = unit(n[1 if i == 0 else i - 1].sum(0) + 1e-9)
    down = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=2).mean(1))])
    count = p.shape[1]
    wide = float(np.linalg.norm(np.diff(p, axis=1), axis=2).sum(1).max()) / max(count - 1, 1)
    for i in range(len(p) - 1):
        for j in range(count if round_ else count - 1):
            k = (j + 1) % count
            four = [(i, j), (i, k), (i + 1, k), (i + 1, j)]
            uv = [(j * wide, down[i]), (j * wide + wide, down[i]), (j * wide + wide, down[i + 1]), (j * wide, down[i + 1])]
            m.face([p[q] for q in four], sum(n[q] for q in four), uv, [n[q] for q in four], None if tones is None else [tones[q] for q in four])


def turned(profile, more=3):
    """What a potter or a turner made has no corners but those at its ends."""
    p = np.array(profile, float)
    return [tuple(q) for q in drape.finer(p[:, None].repeat(2, 1), (len(p) - 1) * more + 1, 2)[:, 0]]


def touch(f, far, x=0.0, z=0.0, small=0.026):
    """What stands here darkens the wood under it."""
    TOUCHES.append((f.at(x, 0, z), far, small, "oak"))


def shade(w, x, y, far, small=0.040):
    """Something before this place of a wall throws its shadow there."""
    TOUCHES.append((w.at(x, y, 0), far, small, "river"))


def tube(m, points, size, tone, n=6):
    """A cord, a hem, an edge that is sewn: one smooth thing all along a line of places. `tone` is its colour, or one for each place."""
    p = np.array(points, float)
    way = np.gradient(p, axis=0)
    way /= np.maximum(np.linalg.norm(way, axis=1, keepdims=True), 1e-9)
    x = np.cross(way[0], UP if abs(way[0][1]) < 0.9 else vec(1, 0, 0))
    rows = []
    for q, t, far in zip(p, way, np.broadcast_to(size, len(p))):
        x = unit(x - t * (x @ t))
        z = np.cross(t, x)
        rows.append([q + (x * cos(e) + z * sin(e)) * far for e in np.linspace(0, 2 * pi, n + 1)[:-1]])
    m_tones = np.broadcast_to(np.asarray(tone, float).reshape(-1, 1, 3) if np.ndim(tone) == 2 else np.asarray(tone, float)[None, None], (len(p), n, 3))
    m.brush = vec(1, 1, 1)
    skin(m, rows, tones=m_tones)


def spun(m, f, profile, n=24, tones=None):
    """As `k.lathe`, and round also from foot to rim."""
    rows = [[f.at(a * cos(q), y, a * sin(q)) for q in np.linspace(0, 2 * pi, n + 1)[:-1]] for a, y in profile]
    skin(m, rows, tones=None if tones is None else np.array(tones))


def rod(k, points, r0, r1, base, n=12, rough=0.03, ends=True):
    """One stick, as it grew: the grain runs all the way, and nowhere does it begin anew."""
    p = np.array(points, float)
    way = np.gradient(p, axis=0)
    way /= np.linalg.norm(way, axis=1, keepdims=True)
    x = np.cross(way, UP if abs(way[0][1]) < 0.9 else vec(1, 0, 0))
    x /= np.linalg.norm(x, axis=1, keepdims=True)
    z = np.cross(way, x)
    k.tint(k.oak, base, 0.04)
    rows = []
    for i, (q, a, b) in enumerate(zip(p, x, z)):
        r_ = r0 + (r1 - r0) * i / (len(p) - 1)
        rows.append([q + (a * cos(e) + b * sin(e)) * r_ * (1 + rough * sin(2 * e + 0.9 * i) + rough * 0.6 * sin(3 * e - 1.7 * i)) for e in np.linspace(0, 2 * pi, n + 1)[:-1]])
    skin(k.oak, rows)
    for row, out in ((rows[0], -way[0]), (rows[-1], way[-1])) if ends else ():
        # Round its heart lie the rings, and it cracked from there.
        mid = sum(row) / n
        heart = mid + (row[int(k.r.integers(n))] - mid) * 0.28
        k.tint(k.clay, base * BARE * 0.92, 0.0)
        far = np.linspace(1, 0.03, 11)
        crack = {int(j_): int(d_) for j_, d_ in zip(k.r.integers(0, n, 3), (10, 7, 5))}
        skin(k.clay, [[mid * c + heart * (1 - c) + (p - mid) * c for p in row + row[:1]] for c in far], out, np.array([[vec(1, 1, 1) * (0.86 if i % 2 else 1.04) * (0.72 if i == 0 else 1.0) * (0.30 if j % n in crack and 10 - i < crack[j % n] else 1.0) for j in range(n + 1)] for i in range(11)]))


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


def bent(k, w, points, wide, base, thick, strip=None, start=0.0, flip=False, ends=(False, False), shape=None, rough=0.018):
    """One timber that grew crooked, flat on the wall along a line of places. Its edges are worn, and more in one place than in the
    next. `shape` is how broad it is at each place, as a share, and `rough` how uneven the axe left its edges. `strip` says which of the painted boards it is, if it is one, from `start` metres along that, and `flip` turns it over. `ends`
    says which of its two ends one sees."""
    m, points = k.oak if strip is None else k.trim, np.array(points, float)
    way = np.gradient(points, axis=0)
    side = np.stack([-way[:, 1], way[:, 0]], 1) / np.linalg.norm(way, axis=1, keepdims=True)
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(points, axis=0), axis=1))])
    k.tint(m, base if strip is None else vec(1, 1, 1), 0.0)

    def uv(x, s):
        if strip is None:
            return x, -s
        a = x - 0.112
        a = -0.6 * a if a < 0 else wide - 0.6 * (a - wide) if a > wide else a
        a = a * 0.140 / wide
        return (start + 0.88 * s) / 2, 0.15 * STRIPS.index(strip) + 0.005 + (0.140 - a if flip else a)

    m.shift = np.zeros(2) if strip is not None else k.r.uniform(0, 1, 2)
    seed = float(points.sum())
    own = 1 + rough * np.stack([noise([(s * 3.1, j, seed) for s in run], 23) for j in (0.0, 4.0)], 1)
    if shape is not None:
        own = own * np.asarray(shape, float)[:, None]
    heavy = min(1.0, thick / 0.10)
    worn = np.stack([np.clip(0.011 + heavy * (0.008 * noise([(s * 2.3, j, seed) for s in run], 24) + 0.007 * noise([(s * 9.0, j, seed) for s in run], 25)), 0.004, 0.030) for j in (1.0, 6.0)], 1)
    if strip is None and heavy > 0.7 and abs(points[0][0] - points[-1][0]) < 0.3:
        # Shoulders, baskets and hands have been at the corners of a post.
        high = points[:, 1]
        worn = worn + (0.007 * np.exp(-(((high - 1.25) / 0.30) ** 2)) + 0.004 * np.exp(-(((high - 0.30) / 0.18) ** 2)))[:, None]
    # The adze left it in facets: each takes the light a little differently.
    cut = np.ones((len(points), 5)) if strip is not None else k.r.uniform(0.955, 1.045, (len(points), 5))
    at = lambda i, s, out: w.at(*(points[i] + side[i] * s * wide / 2 * own[i, int(s > 0)]), out)

    def lines(i):
        a, b = worn[i]
        return [(-1.0, -0.02, 0), (-1.0, thick - a, 0.1), (-1 + 2 * a / wide, thick, 0.112), (1 - 2 * b / wide, thick, 0.112 + wide), (1.0, thick - b, 0.124 + wide), (1.0, -0.02, 0.224 + wide)]

    for i in range(len(points) - 1):
        j = i + 1
        one, two = lines(i), lines(j)
        for n, out in enumerate(((-1, 0), (-0.7, 0.7), (0, 1), (0.7, 0.7), (1, 0))):
            s = (side[i] + side[j]) / 2 * out[0]
            (a, za, xa), (b, zb, xb), (c, zc, xc), (d, zd, xd) = one[n], one[n + 1], two[n + 1], two[n]
            m.face([at(i, a, za), at(i, b, zb), at(j, c, zc), at(j, d, zd)], w.way(s[0], s[1], out[1]), [uv(xa, run[i]), uv(xb, run[i]), uv(xc, run[j]), uv(xd, run[j])], tones=[cut[i, n]] * 4)
    for i, seen, s in ((0, ends[0], -1), (len(points) - 1, ends[1], 1)):
        if seen:
            t = way[i] / np.linalg.norm(way[i]) * s
            m.face([at(i, a, z) for a, z, _ in lines(i)], w.way(t[0], t[1], 0), [uv(0.112 + wide * (a + 1) / 2, run[i] + s * (z + 0.02)) for a, z, _ in lines(i)], tones=[vec(1, 1, 1) * 0.8] * 6)


def hewn(k, w, a, b, wide, base, thick, ends=(False, False)):
    """A straight timber between two places on a wall, as straight as the axe had it."""
    a, b = np.array(a, float), np.array(b, float)
    long = float(np.linalg.norm(b - a))
    way = (b - a) / long
    n = max(3, ceil(long / 0.15) + 1)
    off = (0.0035 if long < 1.5 else 0.0065) * noise([(t * long * 1.7, 2.0, float(a.sum() + b.sum())) for t in np.linspace(0, 1, n)], 26)
    bent(k, w, [a + (b - a) * t + np.array([-way[1], way[0]]) * o for t, o in zip(np.linspace(0, 1, n), off)], wide, base, thick, ends=ends, rough=0.018 if long < 1.5 else 0.030)


def painting(k, f, name, x, y, z, parts=4):
    """One of the pictures on the trim, flat in the frame, from the places `x` and `y` of its edges."""
    m, (a, b, c, d) = k.trim, SIGNS[name]
    k.tint(m, vec(1, 1, 1), 0.0)
    m.shift = np.zeros(2)
    for i in range(parts):
        for j in range(parts):
            four = [((i + e) / parts, (j + g) / parts) for e, g in ((0, 0), (1, 0), (1, 1), (0, 1))]
            m.face([f.at(x[0] + (x[1] - x[0]) * s, y[0] + (y[1] - y[0]) * h, z) for s, h in four], f.z, [((a + (c - a) * s) / 2, 1 - (b + (d - b) * h)) for s, h in four])


def ball(k, m, f, size, colour, n=10, flat=1.0):
    k.tint(m, colour, 0.06)
    k.lathe(m, f, [(size * sin(q), size * flat * (1 - cos(q))) for q in np.linspace(0.02, pi - 0.02, max(5, n // 2 + 1))], n)


def bright(side):
    """The ways half between the eye of who walks here and the window, the lantern and the stair, for a thing at the one wall or the other."""
    z = HOUSE.z * side
    return [unit(z * 0.62 + UP * 0.42 - HOUSE.x * 0.66), unit(z * 0.55 + UP * 0.80 + HOUSE.x * 0.10), unit(z * 0.60 + UP * 0.30 + HOUSE.x * 0.74)]


def gleam(m, start, much, sharp, *ways):
    """What is glazed or of metal throws back the light that comes from there: of all that was made in a mesh since it had `start` corners."""
    ways = [unit(np.asarray(w, float)) for w in ways or (UP * 0.55 - HOUSE.x * 0.75 - HOUSE.z * 0.35, UP * 0.80 + HOUSE.x * 0.40 - HOUSE.z * 0.45, UP * 0.5 + HOUSE.z * 0.6 - HOUSE.x * 0.4)]
    for i in range(start, len(m.c)):
        m.c[i] = m.c[i] * (1 + much * max(max(0.0, float(m.n[i] @ w)) ** sharp for w in ways))


def spots(k, f, where, size, tone, count, seed, lift=0.0012):
    """Small things that lie about on a floor or a board, each a flat scrap with corners. `where(r)` is a place for one."""
    r = np.random.default_rng(seed)
    m = k.clay
    for _ in range(count):
        x, z = where(r)
        s, q0, n = size * r.uniform(0.4, 1.0), r.uniform(0, 6), int(r.integers(4, 7))
        k.tint(m, tone * r.uniform(0.7, 1.2), 0.0)
        tip = r.uniform(-0.15, 0.15, 2)
        ring = [(s * r.uniform(0.6, 1.0) * cos(q0 + 2 * pi * j / n), s * r.uniform(0.5, 0.9) * sin(q0 + 2 * pi * j / n)) for j in range(n)]
        m.face([f.at(x + a, lift + abs(a * tip[0] + b * tip[1]), z + b) for a, b in ring], f.y, [(0, 0)] * n)


def hairline(r, side, points, wide=0.0016, seed=0):
    """A crack in the lime, along a line of places that it keeps to only roughly, and as wide as a hair at its end."""
    k, w, rnd = r.k, r.w[side], np.random.default_rng(900 + seed)
    p = np.array([(w.at(u), y) for u, y in points], float)
    fine = np.concatenate([np.linspace(a, b, max(2, ceil(np.linalg.norm(b - a) / 0.022)), endpoint=False) for a, b in zip(p, p[1:])] + [p[-1:]])
    off = np.cumsum(rnd.normal(0, 0.0042, fine.shape), 0)
    t = np.linspace(0, 1, len(fine))[:, None]
    fine = fine + off - off[-1] * t
    way = np.gradient(fine, axis=0)
    way = np.stack([-way[:, 1], way[:, 0]], 1) / np.maximum(np.linalg.norm(way, axis=1, keepdims=True), 1e-9)
    # It opens and closes, and in places there is hardly more than a shade of it. Its one lip stands out and has the light.
    open_ = np.clip(0.55 + 0.75 * noise([(s * 0.31, seed, 0.5) for s in range(len(fine))], 51), 0.10, 1.3)[:, None]
    half = wide / 2 * (1 - 0.7 * t) * open_ * rnd.uniform(0.8, 1.25, (len(fine), 1))
    a, b = fine + way * half, fine - way * half
    lip = b - way * (0.0006 + 0.5 * half)
    k.tint(k.clay, vec(1, 1, 1), 0.0)
    depth = vec(0.36, 0.30, 0.22) + (vec(0.10, 0.075, 0.050) - vec(0.36, 0.30, 0.22)) * np.clip(open_ * 1.3 - 0.15, 0, 1)
    for i in range(len(fine) - 1):
        k.clay.face([w.f.at(*q, 0.0014) for q in (b[i], b[i + 1], a[i + 1], a[i])], w.f.z, [(0, 0)] * 4, tones=[depth[i], depth[i + 1], depth[i + 1], depth[i]])
        if open_[i] > 0.5:
            k.clay.face([w.f.at(*q, 0.0016) for q in (lip[i], lip[i + 1], b[i + 1], b[i])], w.f.z, [(0, 0)] * 4, tones=[LIMED * 1.02] * 4)


# ------------------------------------------------------------------------------------------------- the shell
def smooth(t):
    t = min(1.0, max(0.0, t))
    return t * t * (3 - 2 * t)


class Mural:
    """Where on the picture each place of a wall is. Between two posts or doors it is one piece. The next one begins anew, and
    what is afloat there goes to the window, on both walls."""

    def __init__(self, r, side):
        w, self.r = r.w[side], r.r
        self.away = -1 if side == "end" else 1
        cuts = {0.0, w.long}
        if side in ("front", "end"):
            cuts |= {w.at(u) for u in FRAMES if w.free(w.at(u), 0.09)}
        for a, b, c, d in w.gaps:
            cuts |= {a, b} if d > 1.9 else set()
        cuts = sorted(cuts)
        table = {tuple(sorted((w.at(a), w.at(b)))): what for (a, b), what in PAINTED[side].items()}
        self.bays = []
        for a, b in zip(cuts, cuts[1:]):
            mid = (a + b) / 2
            what = next((what for (c, d), what in table.items() if c < mid < d), None)
            first, u, all_ = what or (None, 0, ())
            shift = AFLOAT[first][2] - self.away * w.at(u) if what else r.r.uniform(0, 2)
            self.bays.append((a, b, shift, all_))
        # A wall is divided where something afloat begins and ends.
        self.lines = {x for a, b, shift, all_ in self.bays for what in all_ if what != "fish" for s in AFLOAT[what][:2] for x in self.where(s, shift, a, b)}

    def where(self, s, shift, a, b):
        x = (s - shift) * self.away
        return [x + 2 * n for n in range(-8, 9) if a < x + 2 * n < b]

    def uv(self, mx, my, x, y):
        """The place on the picture of (x, y), in a piece of wall about (mx, my)."""
        a, b, shift, all_ = next(bay for bay in self.bays if bay[0] <= mx <= bay[1] + 1e-6)
        s = self.away * mx + shift
        base = 2 * np.floor(s / 2)
        half, seen = s - base + 2, 0
        if "fish" in all_ and my < 0.80:
            seen = 2
        if 0.80 < my < 1.52 and any(c < half < d for what in all_ if what != "fish" for c, d, _ in (AFLOAT[what],)):
            seen = 2
        # It is two metres high, and goes on above that as in a mirror.
        up = 3.98 - y if my > 1.99 else y
        return ((self.away * x + shift - base + seen) / 2, -up)


def daub(r, side, bare=()):
    """A wall with the river on it. Hands, sleeves, smoke, rain and eighty years have been at it. `bare` are the
    places where it fell off, as holes."""
    k, w = r.k, r.w[side]
    m, mural = k.river, r.murals[side]
    holes = list(w.gaps) + list(bare)
    k.tint(m, vec(1, 1, 1), 0.0)
    m.shift = np.zeros(2)
    xs, ys = {0.0, w.long} | mural.lines | {bay[0] for bay in mural.bays}, {0.0, 0.07, 0.15, 0.26, 0.42, 0.60, 0.80, RAIL, 1.10, 1.28, 1.52, 1.74, 1.99, 2.10, r.high - 0.27, r.high - 0.13, r.high + LAP}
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
            # All of one size, or one sees where the one size ends and the other begins.
            size = 0.126
            across, up = ceil((x1 - x0) / size), ceil((y1 - y0) / size)
            for i in range(across):
                for j in range(up):
                    q = [(x0 + (x1 - x0) * (i + e) / across, y0 + (y1 - y0) * (j + g) / up) for e, g in ((0, 0), (1, 0), (1, 1), (0, 1))]
                    m.face([w.f.at(x, y, 0) for x, y in q], w.f.z, [mural.uv(mx, my, x, y) for x, y in q], tones=[on_lime(colour(x, y)) for x, y in q])


def complexion(r, side):
    """What lies over the picture at each place of a wall: the dirt, the smoke, and the lime of the last who mended it."""
    w, seed = r.w[side], 41 + len(side)
    lamps = [w.at(u) for u in LANTERNS] if side == "front" else []
    doors = [h for h in w.gaps if h[3] > 1.99]
    leak = w.at(LEAK[0]) if side == "end" else None
    shelf = w.at(10.36) if side == "end" else None

    def colour(x, y):
        big, small = (float(noise([(x * s + 3.1, y * s, 0.7)], seed + i)[0]) for i, s in enumerate((0.9, 3.4)))
        c = LIME * (1 + 0.055 * big + 0.03 * small)
        # The broom, the wet mop and the shoes, as high as they reach.
        splash = smooth(1.25 - y / 0.30 + 0.9 * small)
        c = c * (1 - vec(0.34, 0.40, 0.48) * splash)
        over = smooth((y - RAIL) / 0.05)
        # Somebody has gone over it in places with what lime there was.
        c = c * (1 + 0.07 * over * smooth((float(noise([(x * 1.3, y * 1.6, 5.0)], seed + 9)[0]) - 0.12) * 7))
        c = c * (1 - 0.34 * smooth((y - 1.90) / 0.50)) * vec(1, 0.985, 0.96)
        # Shoulders and sleeves, all the way along.
        rub = float(noise([(x * 1.9, y * 2.4, 9.0)], seed + 4)[0])
        c = c * (1 - over * vec(0.17, 0.22, 0.29) * smooth(0.62 + 1.1 * rub) * smooth(1 - abs(y - 1.24) / 0.27))
        for a, b, *_ in doors:
            near = min(abs(x - a), abs(x - b))
            c = c * (1 - vec(0.34, 0.42, 0.50) * smooth(1.15 - near / 0.30 + 0.5 * small) * smooth(1 - abs(y - 1.14) / 0.40))
        for lamp in lamps:
            c = c * (1 - vec(0.70, 0.72, 0.75) * exp(-((x - lamp - 0.02 * sin(9 * y)) / (0.085 + 0.34 * max(0.0, y - 1.86))) ** 2) * smooth((y - 1.86) / 0.26))
        if shelf is not None:
            # There is always one that is lit before it is taken down, and it has smoked up the wall.
            for at, much in ((shelf + 0.10, 0.50), (shelf + 0.74, 0.40)):
                c = c * (1 - vec(0.94, 0.97, 1.0) * much * exp(-((x - at - 0.025 * sin(7 * y)) / (0.035 + 0.20 * max(0.0, y - 1.40))) ** 2) * smooth((y - 1.42) / 0.16) * smooth((2.16 - y) / 0.55))
        if leak is not None:
            run = 0.05 + 0.07 * smooth((2.1 - y) / 1.1) + 0.02 * sin(9.0 * y)
            c = c * (1 - vec(0.24, 0.38, 0.58) * (exp(-((x - leak - 0.07 * sin(4.1 * y + 0.8)) / run) ** 2) + 0.6 * exp(-((x - leak - 0.14 - 0.10 * (1.9 - y) + 0.03 * sin(9 * y)) / 0.045) ** 2) * smooth((1.95 - y) / 0.2)) * smooth((y - 0.95) / 0.9))
        # Between the ends of the joists nobody has been with the lime since it was new.
        return c * (1 - vec(0.55, 0.62, 0.70) * smooth((y - r.high + 0.15) / 0.06))

    return colour


def fallen(r, side, x, y):
    """A place where the lime came off in a thick cake, and one sees the withies, and the dark behind them, with what is left of the
    clay. `x` and `y` are the ends of the hole."""
    k, w, rnd = r.k, r.w[side].f, r.r
    mx, my, a, b = (x[0] + x[1]) / 2, (y[0] + y[1]) / 2, (x[1] - x[0]) / 2, (y[1] - y[0]) / 2
    n, m, deep = 64, k.river, 0.034
    way = [2 * pi * (j + 0.5) / n for j in range(n)]
    far = [min(a / max(abs(cos(q)), 1e-6), b / max(abs(sin(q)), 1e-6)) for q in way]
    outer = [(mx + cos(q) * f, my + sin(q) * f) for q, f in zip(way, far)]
    # It broke off in lumps, and since then crumbs have gone from the edge.
    big = np.interp(np.arange(n), np.linspace(0, n, 10), np.append(one := rnd.uniform(0.52, 0.94, 9), one[0]))
    crumbs = rnd.uniform(-0.055, 0.055, n)
    much = np.clip(big + 0.25 * np.roll(crumbs, 1) + 0.5 * crumbs + 0.25 * np.roll(crumbs, -1), 0.40, 0.90 - 0.05 * np.abs(crumbs) / 0.055)
    inner = [(mx + (p[0] - mx) * s, my + (p[1] - my) * s) for p, s in zip(outer, much)]
    k.tint(m, vec(1, 1, 1), 0.0)
    m.shift = np.zeros(2)
    wall, mural = complexion(r, side), r.murals[side]
    own = lambda q, by=1.0: on_lime(wall(*q)) * by
    for j in range(n):
        i = (j + 1) % n
        corner = [(x[1], y[1]), (x[0], y[1]), (x[0], y[0]), (x[1], y[0])]
        quad = [inner[j], outer[j], outer[i], inner[i]]
        cut = [c for c in corner if min(way[j], way[i] if i else 9) < np.arctan2(c[1] - my, c[0] - mx) % (2 * pi) < max(way[j], way[i] if i else 2 * pi)]
        quad[2:2] = cut[:1]
        m.face([w.at(*q, 0) for q in quad], w.z, [mural.uv(mx, my, *q) for q in quad], tones=[own(q) for q in quad])
        # The broken edge is pale where the lime is thick, and under it is the clay.
        in_ = [(q[0] + (mx - q[0]) * s, q[1] + (my - q[1]) * s) for q, s in ((inner[j], 0.05 + 0.25 * abs(crumbs[j])), (inner[i], 0.05 + 0.25 * abs(crumbs[i])))]
        for z0, z1, tone, near, far_ in ((0.0, -0.012, LIMED * 0.98, (inner[j], inner[i]), in_), (-0.012, -deep - 0.02, vec(0.255, 0.178, 0.108), in_, in_)):
            lip = [(*near[0], z0), (*near[1], z0), (*far_[1], z1), (*far_[0], z1)]
            k.tint(k.clay, tone, 0.02)
            k.clay.face([w.at(*q) for q in lip], w.way(mx - (inner[j][0] + inner[i][0]) / 2, my - (inner[j][1] + inner[i][1]) / 2, 0), [(0, 0)] * 4, tones=[1.0, 1.0, 0.8, 0.8])
    k.tint(k.clay, vec(0.085, 0.060, 0.040), 0.0)
    k.clay.face([w.at(*q, -deep - 0.016) for q in ((x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1]))], w.z, [(0, 0)] * 4)
    for j in range(max(2, round((y[1] - y[0]) / 0.042))):
        h = y[0] + 0.02 + 0.042 * j
        if h < y[1] - 0.01:
            # The withies go before and behind the stakes, turn by turn.
            tone = vec(0.36, 0.262, 0.160) * rnd.uniform(0.70, 1.2)
            places = np.linspace(x[0] - 0.02, x[1] + 0.02, 9)
            line = [w.at(q, h + 0.004 * sin(9 * q + j), -deep + 0.009 * (-1) ** j * sin(2 * pi * (q - x[0]) / 0.30)) for q in places]
            rod(k, line, 0.0080, 0.0066, on_oak(tone), 7, 0.14, ends=False)
    for q in np.arange(x[0] + 0.07, x[1], 0.15):
        k.pole(w.at(q, y[0] - 0.01, -deep), w.at(q + 0.01, y[1] + 0.01, -deep), 0.012, vec(0.27, 0.190, 0.115), k.clay, 7, 1.0, ends=False)
    # Some of the clay still sits there, with the marks of the withies that it was pressed through.
    for _ in range(9):
        a_, b_ = rnd.uniform(0.15, 0.85), rnd.uniform(0.05, 0.60)
        g = w.on(x[0] + (x[1] - x[0]) * a_, y[0] + (y[1] - y[0]) * b_, -deep)
        k.tint(k.clay, vec(0.29, 0.205, 0.125) * rnd.uniform(0.8, 1.15), 0.06)
        s, turn = rnd.uniform(0.016, 0.036), rnd.uniform(0, 6)
        edge, flat = rnd.uniform(0.62, 1.12, 11), rnd.uniform(0.004, 0.009)
        ring = lambda c, z: [g.at(s * c * cos(q) * edge[i_] * 1.25, s * c * 0.72 * sin(q) * edge[i_], z + 0.0035 * edge[(i_ * 3) % 11] * (c < 1) + 0.0018 * sin(5 * q + turn)) for i_, q in enumerate(np.linspace(0, 2 * pi, 12)[:-1])]
        skin(k.clay, [ring(1.0, -0.008), ring(0.90, flat * 0.7), ring(0.55, flat), ring(0.25, flat * 0.8), ring(0.02, flat)], g.z)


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
        for a, b in ((2.6, v0), (6.9, v0), (4.75, v1), (6.6, v1 - 0.2)):
            t += 0.22 * exp(-((u - a) / 0.42) ** 2 - ((v - b) / 0.5) ** 2)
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
            m.kind = 0 if new else (1, 0, 5, 1, 0)[j]
            k.tint(m, BOARDS * (vec(1.18, 1.12, 1.02) if new else vec(0.84, 0.82, 0.80)), 0.16)
            y, g, tip = -rnd.uniform(0.0, 0.004), rnd.uniform(0.0008, 0.0030), rnd.uniform(-0.0025, 0.0025)
            # No board is straight, and the gap by it is as wide as it will.
            edge = lambda u, e: g + 0.0016 * float(noise([(u * 1.6, 7.0 * j + 31 * e, c)], 44)[0]) + 0.0009 * sin(23 * u + j)
            half = (a + b) / 2
            ends = [c + 0.002]
            while ends[-1] < d - 0.002:
                by = [abs(ends[-1] + 0.05 - u) - far for u, v, far in FEET if abs(v0 + half - v) < far + 0.12]
                ends.append(min(d - 0.002, ends[-1] + (0.085 if by and min(by) < 0 else min(0.40, max(0.085, min(by, default=9))))))
            if len(ends) > 2 and ends[-1] - ends[-2] < 0.03:
                del ends[-2]
            for p, q in zip(ends, ends[1:]):
                fine = 2 if q - p < 0.1 else 1
                across = lambda u: [(a + edge(u, 0), y + tip), *([((a + g + half) / 2, y + tip / 2)] * (fine - 1)), (half, y - 0.0015), *([((half + b - g) / 2, y - tip / 2)] * (fine - 1)), (b - edge(u, 1), y - tip)]
                here, there = across(p), across(q)
                for (e0, y0), (e1, y1), (e2, y2), (e3, y3) in zip(here, here[1:], there, there[1:]):
                    four = [(p, e0, y0), (q, e2, y2), (q, e3, y3), (p, e1, y1)]
                    light = [vec(1, 1, 1) * (0.9 + 0.2 * float(tone(u, v0 + v)[0]) / 1.1) if new else tone(u, v0 + v) for u, v, _ in four]
                    m.face([HOUSE.at(u, h, v0 + v) for u, v, h in four], UP, [(v, -u) for u, v, _ in four], tones=light)
        k.tint(k.clay, IRON * 0.035, 0.1)
        for u in joists:
            for v in (a + 0.045, b - 0.045):
                e = (u + rnd.uniform(-0.012, 0.012), v0 + v + rnd.uniform(-0.008, 0.008))
                s = 0.0058
                k.clay.face([HOUSE.at(e[0] + s * cos(q), 0.0012, e[1] + s * sin(q)) for q in np.linspace(0, 2 * pi, 6)[:-1]], UP, [(0, 0)] * 5)
    m.kind = None
    # A knot fell out, and somebody nailed the lid of a tin box over it.
    f = place(3.34, 0.002, v0 + 0.60, 11)
    k.plain(k.clay, f, (-0.062, 0.062), (0, 0.0016), (-0.050, 0.050), PEWTER * 0.55, skip="d")
    for x, z in ((-0.052, -0.041), (0.052, -0.040), (0.051, 0.042), (-0.053, 0.040)):
        k.tint(k.clay, SOOT, 0.0)
        k.clay.face([f.at(x + 0.005 * cos(q), 0.0022, z + 0.005 * sin(q)) for q in np.linspace(0, 2 * pi, 6)[:-1]], UP, [(0, 0)] * 5)
    r.under(u0, u1, v0, v1)


def mat(r, u, v, wide):
    """Plaited rushes, sewn strip by strip, for the sake of those who sleep. Before the white door it was worn through, and there
    somebody has sewn on a piece of new ones, with what string there was."""
    k, rnd, m = r.k, r.r, r.k.rush
    strips = round(wide / 0.075)
    wide = strips * 0.075
    swing = lambda a: 0.022 * sin(0.9 * a) + 0.009 * sin(2.3 * a + 1)
    lift = lambda a, z: 0.058 * smooth(1 - (a - u[0]) / 0.26) * smooth(1 - z / 0.26) + 0.040 * smooth(1 - (u[1] - a) / 0.18) * smooth(1 - (wide - z) / 0.20) + 0.012 * sin(2.3 * a + 1.2 * sin(3 * z)) ** 4 + 0.006 * sin(5 * a + 9 * z) ** 2
    # It has gone in and out a little wherever somebody stumbled over it.
    give = lambda a, z: z + 0.007 * sin(3.7 * a) * (1 - 2 * z / wide) + 0.003 * sin(9.0 * a + 1.0)
    at = lambda a, z, y=0.0: HOUSE.at(a, 0.013 + y + lift(a, z), v + give(a, z) + swing(a))
    torn = {}
    # No two bundles of rushes had the same colour when they were cut.
    own = rnd.uniform(0.91, 1.09, (97, strips))
    k.tint(m, vec(1, 1, 1), 0.0)
    for j in range(strips):
        c, d = 0.075 * j + 0.0008, 0.075 * (j + 1) - 0.0008
        # Each strip was plaited by itself, and no two of them begin at the same place of the pattern.
        along, row = rnd.uniform(0, 0.45), 0.075 * int(rnd.integers(6))
        runs = [(u[0] + rnd.uniform(0, 0.02), torn[j][0]), (torn[j][1], u[1] - rnd.uniform(0, 0.02))] if j in torn else [(u[0] + rnd.uniform(0, 0.02), u[1] - rnd.uniform(0, 0.02))]
        for a, b in runs:
            n = ceil((b - a) / 0.14)
            xs = np.linspace(a, b, n + 1)

            def tone(x, z):
                tread = smooth(1 - abs(z / wide - 0.5) / 0.40)
                spot = float(noise([(x * 1.6, z * 3.5, 1.0)], 33)[0]) + 0.5 * float(noise([(x * 7, z * 9, 2.0)], 34)[0])
                return own[int(x * 7) % 97, j] * vec(0.205, 0.160, 0.098) * (1.0 + 0.22 * spot) * (1 + vec(0.20, 0.19, 0.17) * tread) * (1 - 0.30 * smooth(1 - min(z, wide - z) / 0.07)) * (1 - 0.25 * sum(smooth(1 - abs(x - e) / 0.10) for e in torn.get(j, ())))

            for p, q in zip(xs, xs[1:]):
                mid = (c + d) / 2
                for z0, z1, y0, y1 in ((c, mid, 0.0, 0.0022), (mid, d, 0.0022, 0.0)):
                    m.face([at(p, z0, y0), at(q, z0, y0), at(q, z1, y1), at(p, z1, y1)], UP + HOUSE.z * (0.05 if y1 < y0 else -0.05), [(p + along, z0 - c + row), (q + along, z0 - c + row), (q + along, z1 - c + row), (p + along, z1 - c + row)], tones=[tone(p, z0), tone(q, z0), tone(q, z1), tone(p, z1)])
            for x, s in ((a, -1), (b, 1)):
                # The blades end as they like.
                if j in torn and x not in (runs[0][0], runs[-1][1]):
                    # The bundles of a strip part, and each ends where it broke.
                    for e0, e1 in zip(np.linspace(c, d, 6), np.linspace(c, d, 6)[1:]):
                        far, aside, sink = rnd.uniform(0.012, 0.075), rnd.uniform(-0.012, 0.012), rnd.uniform(-0.007, 0.004)
                        four = [(x - s * 0.002, e0), (x - s * 0.002, e1), (x + s * far, e0 + (e1 - e0) * 0.70 + aside), (x + s * far, e0 + (e1 - e0) * 0.35 + aside)]
                        shade = rnd.uniform(0.55, 1.05)
                        m.face([at(a_, z_, 0.001 if i_ < 2 else sink) for i_, (a_, z_) in enumerate(four)], UP, [(a_, z_) for a_, z_ in four], tones=[tone(x - s * 0.12, e0) * shade * 1.5] * 4)
                for _ in range(26 if j in torn and x not in (runs[0][0], runs[-1][1]) else 7):
                    z, far = rnd.uniform(c, d), rnd.uniform(0.015, 0.075)
                    k.pole(at(x - s * 0.03, z, 0.000), at(x + s * far, z + rnd.uniform(-0.030, 0.030), rnd.uniform(-0.007, 0.006)), 0.0019, STRAW * rnd.uniform(0.45, 1.1), k.straw, 3, 0.5, ends=False)
    # The edge is bound, and one sees how thick it is.
    xs = np.linspace(u[0] + 0.02, u[1] - 0.02, 42)
    for z in (-0.002, wide + 0.002):
        for p, q in zip(xs, xs[1:]):
            k.pole(at(p, z, -0.002), at(q, z, -0.002), 0.0105, STRAW * vec(0.62, 0.56, 0.48) * rnd.uniform(0.75, 1.0), k.straw, 6, 1.0, ends=False, spread=0.03)
            for c in p + np.cumsum(rnd.uniform(0.02, 0.09, 6)):
                if c > q or rnd.uniform() < 0.25:
                    continue
                # And sewn over.
                k.pole(at(c, z - 0.013, 0.006), at(c + 0.016, z + 0.014, 0.006), 0.0024, STRAW * 0.85, k.straw, 3, 1.0, ends=False)
    # The piece: three strips of this year's rushes, still a little green, across the way of the old ones, and a seam of string round it.
    a0, a1, z0, z1, skew = 4.50, 4.94, 0.135, 0.420, 0.055
    spot = lambda s, t, y=0.0055: at(a0 + (a1 - a0) * s + skew * (t - 0.5) * 0.6, z0 + (z1 - z0) * t - skew * (s - 0.5) * 0.5, y + 0.0035 * sin(pi * s) * sin(pi * t))
    for j in range(6):
        s0, s1 = j / 6 + 0.004, (j + 1) / 6 - 0.004
        green = vec(0.226, 0.190, 0.106) * rnd.uniform(0.90, 1.12)
        for i in range(4):
            t0, t1 = i / 4, (i + 1) / 4
            far = lambda t: (z1 - z0) * t + 0.31 * j
            m.face([spot(s0, t0), spot(s1, t0), spot(s1, t1), spot(s0, t1)], UP, [(far(t0), 0.075 * j), (far(t0), 0.075 * (j + 1)), (far(t1), 0.075 * (j + 1)), (far(t1), 0.075 * j)], tones=[green * (0.84 if t_ in (0, 1) else 1.0) for t_ in (t0, t0, t1, t1)])
    round_ = [(s, 0.0) for s in np.linspace(0, 1, 9)] + [(1.0, t) for t in np.linspace(0, 1, 7)[1:]] + [(s, 1.0) for s in np.linspace(1, 0, 9)[1:]] + [(0.0, t) for t in np.linspace(1, 0, 7)[1:]]
    for (s0, t0), (s1, t1) in zip(round_, round_[1:]):
        k.pole(spot(s0, t0, 0.003), spot(s1, t1, 0.003), 0.0048, STRAW * vec(0.80, 0.78, 0.50), k.straw, 5, 1.0, ends=False, spread=0.05)
        for e in (0.15, 0.48, 0.80):
            s, t, out = s0 + (s1 - s0) * e, t0 + (t1 - t0) * e, 0.030
            far, lean = ((0.0, out if t0 > 0.5 else -out), (0.022, 0.0)) if t0 == t1 else ((out if s0 > 0.5 else -out, 0.0), (0.0, 0.032))
            k.pole(spot(s - far[0], t - far[1] * 1.5, 0.0075), spot(s + far[0] + lean[0], t + far[1] * 1.5 + lean[1], 0.0045), 0.0019, vec(0.42, 0.35, 0.23) * rnd.uniform(0.8, 1.1), k.straw, 4, 1.0, ends=False)


def under_the_roof(r):
    """Boards over joists over the heavy timbers, black over the lanterns and brown where it leaked, and the hatch to the roof."""
    k, rnd, high = r.k, r.r, r.high
    u0, u1, v0, v1 = r.spec.box
    for u in np.arange(u0 + 0.25, u1, JOIST):
        if min(abs(u - f) for f in FRAMES) > 0.17:
            k.oak.kind = int(rnd.choice((0, 0, 1, 4)))
            k.beam(HOUSE.at(u, high - 0.065, v0 - 0.02), HOUSE.at(u, high - 0.065, v1 + 0.02), 0.11 * rnd.uniform(0.9, 1.1), 0.13, OVERHEAD * rnd.uniform(1.0, 1.4), chip=0.014, cut=0.45, ends=False)
    k.oak.kind = None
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
        k.tint(k.oak, OVERHEAD, 0.18)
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
        k.beam(f.at(hatch[0] - 0.05, high - 0.06, v), f.at(hatch[1] + 0.05, high - 0.06, v), 0.07, 0.12, TIMBER * 0.8, chip=0.010, cut=0.5)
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
        # Each frame was cut from the one oak, and two of them hung in the smoke of another house before this.
        k.oak.kind = (1, 4, 0, 1, 4)[n]
        k.beam(HOUSE.at(u, high - 0.115, v0 - 0.02), HOUSE.at(u, high - 0.115, v1 + 0.02), 0.20, 0.23, TIMBER * rnd.uniform(0.85, 1.0), chip=0.020, cut=0.30, ends=False)
        for side in ("front", "end"):
            w = r.w[side]
            x = w.at(u)
            if not w.free(x, 0.09):
                continue
            TOUCHES.append((w.f.at(x, 0, 0.04), 0.19, 0.040, "oak"))
            hewn(k, w.f, (x, 0), (x, high - 0.18), 0.18, TIMBER * rnd.uniform(0.80, 1.02), 0.075)
            for s in (-1, 1):
                if all(x + s * e < a - 0.05 or x + s * e > b + 0.05 for a, b, _, d in w.gaps if d > 1.5 for e in (0.1, 0.3, 0.52)) and 0.1 < x + s * 0.52 < w.long - 0.1 and rnd.random() < 0.72:
                    line = [(x + s * (0.03 + 0.50 * q + 0.055 * sin(pi * q)), 1.62 + 0.57 * q - 0.060 * sin(pi * q)) for q in np.linspace(0, 1, 23)]
                    # It was a branch: broad where it left the tree, and thinner from there.
                    bent(k, w.f, line, 0.105, TIMBER * rnd.uniform(0.82, 1.0), 0.062, shape=[1.34 - 0.52 * q + 0.22 * q**6 + 0.10 * exp(-((q - 0.45) / 0.07) ** 2) * (n % 2) for q in np.linspace(0, 1, 23)], rough=0.055)
                    # It goes into the post with a shoulder, and two pegs hold it at either end.
                    for q, out in ((2, 0.0), (4, 0.012), (19, -0.010), (21, 0.006)):
                        a, b = line[q][0], line[q][1] + out
                        if abs(a - x) > 0.085 or q > 10:
                            k.pole(w.f.at(a, b, 0.055), w.f.at(a + 0.001, b + 0.001, 0.0645 + 0.002 * (q % 3)), 0.0085, WORN * rnd.uniform(0.45, 0.6), n=8)
            # The pegs that hold it.
            for y in (high - 0.30, high - 0.38):
                k.pole(w.f.at(x + 0.02 * (-1) ** n, y, 0.074), w.f.at(x + 0.02 * (-1) ** n, y, 0.0835), 0.010, WORN * 0.55, n=8)
    k.oak.kind = 0
    for side in ("front", "end"):
        hewn(k, r.w[side].f, (0, high - 0.20), (r.w[side].long, high - 0.20), 0.14, TIMBER * 0.82, 0.050)
        skirt(r, side)
    skirt(r, "west")
    k.oak.kind = None


def skirt(r, side):
    w = r.w[side]
    for a, b in r.clear(side, 0.0, 0.16):
        hewn(r.k, w.f, (a, 0.058), (b, 0.058), 0.15, TIMBER * 0.72, 0.025, ends=(True, True))


# ------------------------------------------------------------------------------------------------- what stands there
def horn_lantern(r, w, x, y, strong, size=1.0, out=0.125, always=True):
    """A round lantern of tinned iron with panes of horn, on an arm: it was a boat's. One sees the flame through the horn, which is
    brown by the edges and where it got too hot. If it does not burn `always`, its flame belongs to the evening, and by day one sees the
    horn as it is."""
    k = r.always
    w = w.on(0, 0, 0.10)
    # A plate with two nails on the timber under the roof, an arm with its end rolled up, and under it a stay.
    k.plain(k.iron, w, (x - 0.018, x + 0.018), (y - 0.082, y + 0.042), (0.0, 0.005), IRON * 1.3, skip="b")
    for h in (y + 0.030, y - 0.070):
        ball(k, k.iron, w.on(x, h, 0.004, pitch=90), 0.0065, IRON * 2.0, 6, 0.6)
    k.beam(w.at(x, y, 0.0), w.at(x, y, out + 0.040), 0.013, 0.020, IRON * 1.2, m=k.iron, chip=0)
    curl = [(y + 0.016 - (0.016 - 0.0012 * j) * cos(0.62 * j), out + 0.040 + (0.016 - 0.0012 * j) * sin(0.62 * j)) for j in range(10)]
    for (a, b), (c, d) in zip(curl, curl[1:]):
        k.pole(w.at(x, a, b), w.at(x, c, d), 0.0055, IRON * 1.2, k.iron, 5, 1.0, ends=False)
    bow = [(y - 0.060, 0.004), (y - 0.054, 0.020), (y - 0.042, 0.040), (y - 0.026, 0.060), (y - 0.008, 0.078)]
    for (a, b), (c, d) in zip(bow, bow[1:]):
        k.pole(w.at(x, a, b), w.at(x, c, d), 0.006, IRON, k.iron, 5, 1.0, ends=False)
    top = y - 0.075
    for q in np.linspace(0, 2 * pi, 9)[:-1]:
        k.pole(w.at(x + 0.022 * cos(q), top + 0.040 + 0.024 * sin(q), out), w.at(x + 0.022 * cos(q + pi / 4), top + 0.040 + 0.024 * sin(q + pi / 4), out), 0.0034, IRON * 1.3, k.iron, 4, 1.0, ends=False)
    f = w.on(x, top, out, turn=k.r.uniform(-14, 14))
    a, h = 0.060 * size, 0.165 * size
    shade(w.on(0, 0, -0.10), x, top - 0.34, 0.34)
    # The roof: a cone with holes for the smoke, a cap on that, and a ring of wire to carry it by.
    tin, down, foot = IRON * 2.4, 0.034 + 0.040 * size, -(0.034 + 0.040 * size) - 0.008 - h
    k.tint(k.iron, tin, 0.0)
    spun(k.iron, f, [(0.0, 0.016), (0.020 * size, 0.011), (0.033 * size, -0.003), (0.034 * size, -0.007), (0.024 * size, -0.010), (0.024 * size, -0.022)], 20)
    roof = [(0.024 * size, -0.020), (0.030 * size, -0.030), (a * 1.02, -down + 0.006), (a * 1.20, -down - 0.001), (a * 1.22, -down - 0.005), (a * 1.17, -down - 0.007), (a * 0.98, -down - 0.006)]
    spun(k.iron, f, roof, 24, [[vec(1, 1, 1) * (1.0 + 0.16 * sin(3 * q + i) - 0.10 * (i == 3)) for q in np.linspace(0, 2 * pi, 25)[:-1]] for i in range(len(roof))])
    for row, much in ((0.34, 9), (0.66, 12)):
        for q in np.linspace(0, 2 * pi, much + 1)[:-1] + row:
            at = 0.030 * size + (a * 1.02 - 0.030 * size) * row, -0.030 + (0.036 - down) * row
            g = f.on(at[0] * sin(q), at[1], at[0] * cos(q), turn=q * 180 / pi)
            k.tint(k.iron, IRON * 0.15, 0.0)
            k.iron.face([g.at(0.0036 * cos(e), 0.0040 * sin(e) + 0.0012, 0.0022 - 0.0040 * sin(e)) for e in np.linspace(0, 2 * pi, 7)[:-1]], g.way(0, 0.7, 0.7), [(0, 0)] * 6)
    # The body: a dish below, hoops, and between the panes four straps with a rivet at either end.
    # They are of what wax is, that stops no light: a flame is larger than the one place where it is here, and would throw no such shadow.
    plate, shiny = k.wax, tin * vec(0.016, 0.0125, 0.010) / 0.8
    k.tint(plate, shiny, 0.0)
    spun(plate, f, [(0.0, foot - 0.006), (a * 1.00, foot - 0.006), (a * 1.13, foot - 0.002), (a * 1.14, foot + 0.005), (a * 1.05, foot + 0.007), (a * 1.05, foot + 0.018), (a * 0.99, foot + 0.018)], 24)
    for yy, hh in ((foot + h - 0.006, 0.006), (foot + h * 0.60, 0.0024)):
        spun(plate, f, [(a * 1.005, yy - hh), (a * 1.05, yy - hh), (a * 1.05, yy + hh), (a * 1.005, yy + hh)], 24)
    for q in range(4):
        g = f.on(0, 0, 0, turn=90 * q + 45)
        k.beam(g.at(0, foot + 0.004, a * 1.02), g.at(0, foot + h, a * 1.02), 0.012 * size, 0.005, shiny, up=g.z, m=plate, chip=0, ends=False)
        for yy in (foot + 0.013, foot + h - 0.006):
            ball(k, plate, g.on(0, yy, a * 1.055, pitch=90), 0.0032, shiny * 1.3, 6, 0.6)
    # The door has a hinge on the one strap, and a hook on the next.
    g = f.on(0, 0, 0, turn=45)
    for yy in (foot + 0.3 * h, foot + 0.75 * h):
        k.pole(g.at(0.007, yy - 0.009, a * 1.06), g.at(0.007, yy + 0.009, a * 1.06), 0.0032, shiny * 0.8, plate, 6, 1.0)
    flame = foot + h * 0.46
    for q in range(4):
        g = f.on(0, 0, 0, turn=90 * q)
        n, rows = 12, 15

        def shine(px, py):
            d = float(np.hypot(px, (py - flame) * 0.85))
            # The flame is a drop, round below and drawn out above, and the horn over it is smoked.
            t = (py - flame) / (0.034 * size)
            core = exp(-((px / (0.0098 * size * max(0.22, 1 - 0.55 * t))) ** 2)) * exp(-(abs(t) ** 2.6))
            glow = exp(-((d / (0.044 * size)) ** 2))
            smoked = 1 - 0.50 * smooth((py - foot - 0.55 * h) / (0.4 * h))
            uneven = 1 + 0.16 * sin(190 * px + 2 * sin(40 * py) + 2 * q) + 0.10 * sin(75 * px - 31 * py)
            if always:
                return vec(0.86, 0.48, 0.19) * (0.10 + 0.50 * glow) * smoked * uneven + vec(1.0, 0.74, 0.38) * 1.9 * core
            return vec(0.95, 0.44, 0.115) * (0.06 + 0.60 * glow) * smoked * uneven + vec(1.0, 0.72, 0.36) * 3.4 * core

        shines = k.lit if always else r.evening.batches["flame"]
        shines.brush = vec(1, 1, 1)
        if not always:
            # Horn is yellow and brown in streaks, and never as clear as one would like. Its flame behind it must not light it once more, so it has the light of a fair day for good.
            k.lit.brush = vec(1, 1, 1)
            horn = lambda px, py: vec(0.040, 0.023, 0.009) * (0.50 + 0.55 * (1 - ((py - foot - h / 2) / (h / 2)) ** 2) + 0.34 * sin(190 * px + 2 * sin(40 * py) + 2 * q) * sin(70 * px + 1))
        side = lambda e: (a * 0.97 * sin(radians(90 * (e / n - 0.5))), a * 0.97 * cos(radians(90 * (e / n - 0.5))))
        for i in range(n):
            out = g.way(side(i + 0.5)[0], 0, side(i + 0.5)[1])
            for j in range(rows):
                four = [(*side(i + e), foot + h * (j + d) / rows) for e, d in ((0, 0), (1, 0), (1, 1), (0, 1))]
                shines.face([g.at(px, py, pz) for px, pz, py in four], out, [(0, 0)] * 4, tones=[shine(px, py) for px, _, py in four])
                if not always and j % 3 == 0:
                    four = [(side(i + e)[0] * 0.985, side(i + e)[1] * 0.985, foot + h * (j + d) / rows) for e, d in ((0, 0), (1, 0), (1, 3), (0, 3))]
                    k.lit.face([g.at(px, py, pz) for px, pz, py in four], out, [(0, 0)] * 4, tones=[horn(px, py) for px, _, py in four])
    # Who looks at it is a little dazzled: a shine before it, towards either end of the corridor.
    shine_, heart = r.evening.batches["flame"], f.at(0, flame + 0.01, 0)
    shine_.brush = vec(1, 1, 1)
    dazzle = lambda d: vec(1.0, 0.50, 0.15) * (0.10 * exp(-((d / 0.040) ** 2)) + 0.13 * exp(-((d / 0.105) ** 2))) * smooth((0.26 - d) / 0.08)
    rings, turns = [0.0, 0.018, 0.036, 0.058, 0.085, 0.12, 0.165, 0.21, 0.26], np.linspace(0, 2 * pi, 25)
    for way in (-1, 1):
        at = lambda d, q: heart + HOUSE.x * way * a * 1.35 + UP * d * sin(q) + HOUSE.z * d * cos(q)
        for d0, d1 in zip(rings, rings[1:]):
            for q0, q1 in zip(turns, turns[1:]):
                shine_.face([at(d0, q0), at(d1, q0), at(d1, q1), at(d0, q1)], HOUSE.x * way, [(0, 0)] * 4, tones=[dazzle(d) for d in (d0, d1, d1, d0)])
    (k if always else r.evening).light(f.at(0, foot + h * 0.46, 0), 0.030, strong, True)
    if always:
        r.evening.light(f.at(0, foot + h * 0.46, 0), 0.030, MORE, False)


def stick(k, f, high, base, lit=False):
    """A candlestick with a dish and a ring for the thumb, and as much of a candle as the last guest left."""
    m = k.clay
    touch(f, 0.110, small=0.018)
    start = len(m.c)
    k.tint(m, base, 0.08)
    k.lathe(m, f, [(0.030, 0.0), (0.054, 0.002), (0.064, 0.010), (0.068, 0.021), (0.0715, 0.0235), (0.0725, 0.0215), (0.0715, 0.0250), (0.0660, 0.0245), (0.0600, 0.011), (0.050, 0.006), (0.020, 0.006), (0.0165, 0.012), (0.0150, 0.030), (0.0195, 0.034), (0.0195, 0.036), (0.0145, 0.036), (0.0, 0.028)], 28)
    turn = k.r.uniform(0, 2 * pi)
    g = f.on(0.090 * cos(turn), 0.020, 0.090 * sin(turn), turn=-turn * 180 / pi)
    ring = [g.at(0.0185 * cos(q), 0.0185 * sin(q), 0) for q in np.linspace(0, 2 * pi, 17)]
    for a, b in zip(ring, ring[1:]):
        k.pole(a, b, 0.0030, base, m, 6, 1.0, ends=False, spread=0.0)
    k.plain(m, g, (-0.021, -0.014), (-0.008, 0.010), (-0.006, 0.006), base)
    gleam(m, start, 3.4, 26, *bright(-1))
    if high:
        wax = TALLOW * k.r.uniform(0.85, 1.1)
        k.tint(k.wax, wax, 0.05)
        k.lathe(k.wax, f, [(0.0125, 0.024), (0.0118, high * 0.7 + 0.03), (0.0105, 0.030 + high), (0.004, 0.027 + high), (0.0, 0.025 + high)], 9)
        k.pole(f.at(0, 0.025 + high, 0), f.at(0.004, 0.040 + high, 0.002), 0.0013, SOOT, k.clay, 4, 0.8)
        drips(k, f, wax, high, 0.024, 0.0122, int(k.r.integers(2, 5)))
        # What ran down lies in the dish as it ran.
        k.tint(k.wax, wax * 0.9, 0.05)
        q0 = k.r.uniform(0, 6)
        run = lambda c, y: [f.at(0.026 * c * (1 + 0.45 * sin(q + q0) + 0.20 * sin(3 * q + 2 * q0)) * cos(q), y, 0.026 * c * (1 + 0.45 * sin(q + q0) + 0.20 * sin(3 * q + 2 * q0)) * sin(q)) for q in np.linspace(0, 2 * pi, 17)[:-1]]
        skin(k.wax, [run(1.0, 0.0062), run(0.93, 0.0085), run(0.55, 0.0100)], UP)


def block(k, f, high, base):
    """A piece of a beam with a hole in it."""
    touch(f, 0.080, small=0.016)
    k.tint(k.oak, base, 0.06)
    side = [(-0.034, -0.030), (0.030, -0.034), (0.035, 0.029), (-0.031, 0.033)]
    low, top = [f.at(x, 0, z) for x, z in side], [f.at(x * 0.93, 0.046, z * 0.93) for x, z in side]
    for j in range(4):
        a, b = j, (j + 1) % 4
        k.oak.face([low[a], low[b], top[b], top[a]], (low[a] + low[b]) / 2 - f.o, [(0.07 * j, 0), (0.07 * j + 0.066, 0), (0.07 * j + 0.066, -0.046), (0.07 * j, -0.046)])
    k.tint(k.oak, base * 1.25, 0.06)
    k.oak.face(top, UP, [(0, 0), (0.06, 0), (0.06, 0.006), (0, 0.006)])
    taper(k, f.on(0, 0.040, 0), high)


def socket(k, f, high, base, tall=0.105):
    """Three feet of iron, a stem, and a nose to lift it by."""
    touch(f, 0.085, small=0.016)
    m = k.clay
    k.tint(m, base, 0.05)
    for j in range(3):
        q = 2.1 * j + 0.5
        foot = [f.at(0.050 * t * cos(q), 0.020 * (1 - t) ** 0.6 + 0.004 + 0.008 * sin(pi * t), 0.050 * t * sin(q)) for t in np.linspace(0, 1, 7)]
        for a, b in zip(foot, foot[1:]):
            k.pole(a, b, 0.0046, base, m, 6, 1.0, ends=False, spread=0.0)
        k.pole(foot[-1] - UP * 0.003, foot[-1] + UP * 0.002, 0.0075, base, m, 8, 1.0, spread=0.0)
    k.pole(f.at(0, 0.014, 0), f.at(0, tall, 0), 0.0052, base, m, 8, 0.9, ends=False, spread=0.0)
    k.lathe(m, f, turned([(0.006, tall - 0.010), (0.0125, tall), (0.0140, tall + 0.016), (0.0155, tall + 0.030)]) + [(0.0140, tall + 0.030), (0.0125, tall + 0.008)], 14)
    k.pole(f.at(0.013, tall + 0.006, 0), f.at(0.036, tall + 0.016, 0), 0.0030, base, m, 5, 0.7, spread=0.0)
    taper(k, f.on(0, tall + 0.004, 0), high)


def taper(k, f, high):
    """What is left of a tallow candle that burned in a draught."""
    if not high:
        return
    wax = TALLOW * k.r.uniform(0.80, 1.0)
    k.tint(k.wax, wax, 0.05)
    k.lathe(k.wax, f, turned([(0.0120, 0.0), (0.0122, high * 0.5 + 0.03), (0.0108, 0.027 + high)], 2) + [(0.0095, 0.030 + high), (0.005, 0.026 + high), (0.0, 0.025 + high)], 14)
    k.pole(f.at(0, 0.025 + high, 0), f.at(0.005, 0.039 + high, 0.002), 0.0013, SOOT, k.clay, 4, 0.8)
    drips(k, f, wax, high, 0.0, 0.0119, 4)


def drips(k, f, wax, high, foot, r0, count):
    """What ran down a candle and stopped on its way: it lies close to it, thin at first, and ends in a drop."""
    top = 0.0272 + high
    for n in range(count):
        q, end = k.r.uniform(0, 2 * pi), foot + (top - foot) * k.r.uniform(0.05, 0.72)
        t = np.linspace(0, 1, 9)
        y = top + (end - top) * t
        sway = 0.10 * np.sin(4 * t + 2 * n)
        size = np.interp(t, (0, 0.10, 0.7, 0.88, 0.96, 1), (0.0018, 0.0026, 0.0023, 0.0034, 0.0030, 0.0008)) * k.r.uniform(0.85, 1.2)
        tube(k.wax, [f.at((r0 - 0.0006) * cos(q + e), h, (r0 - 0.0006) * sin(q + e)) for h, e in zip(y, sway)], size, wax * 1.04, 7)


def candles(r):
    """The shelf where everybody takes a light for the night, and puts it back or does not."""
    k, rnd, w = r.k, r.r, r.w["end"]
    a, b, y, deep = w.at(10.36), w.at(9.98) + 0.62, 1.30, 0.20
    a, b = min(a, b), max(a, b)
    k.oak.kind = 2
    k.beam(w.f.at(a, y - 0.014, deep / 2), w.f.at(b, y - 0.014, deep / 2), deep, 0.028, BOARDS * 0.82, chip=0.009, cut=0.12)
    k.beam(w.f.at(a + 0.02, y - 0.06, 0.012), w.f.at(b - 0.02, y - 0.06, 0.012), 0.024, 0.07, BOARDS * 0.70, chip=0.004)
    for x in (a + 0.14, b - 0.14):
        k.beam(w.f.at(x, y - 0.03, deep * 0.80), w.f.at(x, y - 0.21, 0.01), 0.030, 0.036, BOARDS * 0.45, up=w.f.z, chip=0.004, ends=False)
        k.beam(w.f.at(x, y - 0.27, 0.018), w.f.at(x, y - 0.03, 0.018), 0.045, 0.030, BOARDS * 0.45, up=w.f.z, chip=0.004)
    k.oak.kind = None
    # Where a candle fell over, or was put out on the wood, it is burnt black, and brown about that.
    for x, z, s_ in ((a + 0.185, 0.145, 0.016), (a + 0.60, 0.060, 0.022), (a + 0.83, 0.160, 0.012)):
        k.tint(k.clay, BOARDS * BARE * 0.95, 0.0)
        ways = np.linspace(0, 2 * pi, 15)[:-1]
        rings = [[w.f.at(x + s_ * e * cos(q) * (1 + 0.16 * sin(3 * q + z * 90)), y + 0.0008, z + s_ * 0.85 * e * sin(q)) for q in ways] for e in (0.04, 0.45, 0.72, 1.0)]
        skin(k.clay, rings, UP, np.array([[vec(1, 1, 1) * t] * 14 for t in (0.16, 0.20, 0.62, 1.15)]))
    # Seven have their places. One is out, and one came back upside down.
    brass, tin, iron = vec(0.165, 0.112, 0.045), PEWTER * 0.62, vec(0.062, 0.056, 0.051)
    xs = [a + 0.10, a + 0.265, a + 0.43, a + 0.74, a + 0.91]
    for n, (x, high, base) in enumerate(zip(xs, (0.070, 0.022, 0.050, 0.040, 0.095), (tin, iron, None, iron, brass))):
        at = w.f.on(x + rnd.uniform(-0.012, 0.012), y, 0.095 + rnd.uniform(-0.02, 0.025), turn=rnd.uniform(0, 360))
        shade(w.f, x, y + 0.07, 0.13, 0.028)
        if n in (1, 3):
            socket(k, at, high, base * (1.0 if n == 1 else 1.3), 0.060 if n == 1 else 0.120)
        elif base is None:
            block(k, at, high, BOARDS * 0.7)
        else:
            stick(k, at, high, base)
    # Grease, as many years of it as there are boards.
    for j in range(16):
        k.tint(k.wax, TALLOW * rnd.uniform(0.45, 0.75), 0.05)
        cx, cz, s_ = min(max(rnd.choice(xs) + rnd.normal(0, 0.04), a + 0.02), b - 0.02), rnd.uniform(0.05, 0.17), rnd.uniform(0.004, 0.013)
        k.wax.face([w.f.at(cx + s_ * cos(q) * (1 + 0.3 * sin(2 * q + j)), y + 0.0012, cz + s_ * 0.8 * sin(q) * (1 + 0.3 * cos(3 * q + j))) for q in np.linspace(0, 2 * pi, 9)[:-1]], UP, [(0, 0)] * 8)
    # A box of tallow candles hangs by it, with its lid up, and the snuffers on a string.
    g = w.f.on(b + 0.13, y - 0.16, 0.0)
    wood = BOARDS * 0.55
    k.plain(k.oak, g, (-0.07, 0.07), (0.0, 0.34), (0.002, 0.014), wood, skip="b", grain=1)
    k.plain(k.oak, g, (-0.07, 0.07), (0.0, 0.17), (0.085, 0.097), wood * 1.1, skip="", grain=1)
    for x in (-0.07, 0.058):
        k.plain(k.oak, g, (x, x + 0.012), (0.0, 0.172), (0.014, 0.085), wood * 0.9, skip="", grain=1)
        k.plain(k.oak, g, (x, x + 0.012), (0.172, 0.20), (0.014, 0.090), wood * 0.9, grain=1)
    k.plain(k.oak, g, (-0.07, 0.07), (0.0, 0.010), (0.01, 0.09), wood * 0.8)
    for j in range(8):
        x, z = -0.040 + 0.0265 * (j % 4), 0.034 + 0.028 * (j // 4)
        k.pole(g.at(x, 0.02, z), g.at(x + rnd.uniform(-0.006, 0.006), 0.205 + rnd.uniform(-0.03, 0.02), z + rnd.uniform(-0.004, 0.006)), 0.0115, TALLOW * rnd.uniform(0.85, 1.1), k.wax, 7, 0.82)
    # To put them out with: a cone of tin with a ring, on a string.
    cone = w.f.on(b - 0.035, y - 0.262, 0.036, roll=7)
    tube(k.rope_batch, [w.f.at(b - 0.03, y - 0.055, 0.03), cone.at(0.001, 0.13, -0.001), cone.at(0, 0.090, 0.001), cone.at(0, 0.0845, 0.003), cone.at(0, 0.0845, -0.003), cone.at(0.0015, 0.092, -0.001)], 0.0016, HEMP, 5)
    shade(w.f, b - 0.03, y - 0.24, 0.11, 0.030)
    k.tint(k.clay, PEWTER * 0.50, 0.0)
    spun(k.clay, cone, [(0.0235, 0.0), (0.0245, 0.002), (0.0235, 0.004), (0.0165, 0.030), (0.0085, 0.058), (0.0030, 0.072), (0.0, 0.073)], 18, [[vec(1, 1, 1) * (0.65 + 0.75 * max(0.0, cos(2 * pi * e / 18 - 0.9)) ** 2) * (0.45 if i == 3 else 1.0) for e in range(18)] for i in range(7)])
    ring = [cone.at(0.0075 * sin(q), 0.079 - 0.0075 * cos(q), 0) for q in np.linspace(0, 2 * pi, 11)]
    for p, q in zip(ring, ring[1:]):
        k.pole(p, q, 0.0013, PEWTER * 0.55, k.clay, 4, 1.0, ends=False, spread=0.0)


def boots(k, f, size, base, slump=0.2, shaft=1.0, mud=0.6, fallen=0):
    """A pair, turned over the ankle, as they were pulled off. `shaft` 0 is a low shoe, and 1 goes over the ankle. `fallen` is the
    one that lies down, -1 or 1."""
    m, r = k.hide, k.r
    first = len(m.uv)
    for s in (-1, 1):
        g = f.on(s * (0.060 + r.uniform(0, 0.016)) * size, 0, r.uniform(-0.035, 0.035), turn=s * 8 + r.uniform(-13, 13))
        if s == fallen:
            g = f.on(s * 0.085 * size, 0.040 * size, 0.035, turn=s * 24, roll=-s * 84)
        rows, shade = [], []
        path = ((90, 0.018, 0.150, 0.008, 0.009), (90, 0.022, 0.141, 0.026, 0.016), (90, 0.026, 0.115, 0.041, 0.021), (88, 0.031, 0.075, 0.046, 0.027), (80, 0.041, 0.032, 0.041, 0.038), (62, 0.056, -0.010, 0.037, 0.054),
                (40, 0.074, -0.038, 0.036, 0.063), *(((18, 0.076, -0.050, 0.034, 0.050), (10, 0.081, -0.054, 0.034, 0.047)) if shaft < 0.2 else ((18, 0.097, -0.052, 0.035, 0.055), (6, 0.122, -0.056, 0.036, 0.046))))
        path = np.array(path, float)
        # The heel is behind all that, and goes straight down to the sole.
        back = np.array([0.009, 0.016, 0.021, 0.027, 0.038, 0.056, 0.092, 0.060, 0.050])
        back = np.interp(np.linspace(0, 8, 17), range(9), back)
        # Between the toes and the ankle the leather has creased, where the foot bends.
        fine = np.linspace(0, len(path) - 1, 2 * len(path) - 1)
        path = np.stack([np.interp(fine, range(len(path)), column) for column in path.T], 1)
        angles = np.linspace(0, 2 * pi, 13)[:-1]
        for tilt, y, z, a, h in path:
            c_, s_ = cos(radians(tilt)), sin(radians(tilt))
            bend = exp(-(((z - 0.055) / 0.042) ** 2)) if len(rows) % 2 else 0.0
            rows.append([((a * cos(q)) * (1 + 0.03 * bend) + 0.006 * s * max(0.0, z / 0.15), max(0.009, y + (h if q < pi else back[len(rows)]) * s_ * sin(q) * (1 - 0.13 * bend * (q < pi))), z + (h if q < pi else back[len(rows)]) * c_ * sin(q)) for q in angles])
            shade.append(0.98 - 0.34 * bend)
        # The shaft sinks together over the heel.
        away = slump * r.uniform(0.4, 1.3) * s
        for n_, t_ in enumerate(np.linspace(0.14, 1, 7)) if shaft >= 0.2 else ():
            wide = 0.036 + 0.010 * t_ + 0.0026 * (-1) ** n_ * (0.3 + slump)
            rows.append([(away * 0.055 * t_ * t_ + wide * cos(q), 0.122 + 0.105 * shaft * t_ * (1 - 0.35 * slump) + 0.006 * sin(q + 2 * t_), -0.058 - 0.022 * slump * t_ + wide * 1.22 * sin(q)) for q in angles])
            shade.append(0.82 if n_ % 2 else 1.06)
        tones = []
        for row, tone in zip(rows, shade):
            line = []
            for x, y, z in row:
                much = mud * smooth(1.15 - y / 0.045 + 0.9 * float(noise([(x * 30 + 9 * s, y * 30, z * 22 + size)], 15)[0]))
                # The toe is scuffed.
                c = base * tone * (1 + 1.1 * smooth((z - 0.085) / 0.05))
                line.append(c + (MUD * 1.25 - c) * min(1.0, much))
            tones.append(line)
        k.tint(m, vec(1, 1, 1), 0.06)
        rows = [[g.at(size * x, size * y, size * z) for x, y, z in row] for row in rows]
        skin(m, rows, tones=np.array(tones))
        edge = rows[-1]
        k.tint(m, base * 1.15, 0.03)
        middle, down = sum(edge) / len(edge), g.y * size
        skin(m, [edge, [middle + (p - middle) * 0.90 - down * 0.002 for p in edge]], g.y)
        k.tint(m, base * 0.45, 0.0)
        # It is hollow as far as the ankle, and the lining goes where the leather goes, for it may lean over.
        if shaft >= 0.2:
            within = [[sum(row) / len(row) + (p - sum(row) / len(row)) * c for p in row] for row, c in zip(rows[:15:-1], np.linspace(0.90, 0.80, len(rows) - 16))]
        else:
            within = [[middle + (p - middle) * c - down * d for p in edge] for c, d in ((0.90, 0.002), (0.78, 0.014), (0.62, 0.022))]
        k.tint(m, vec(1, 1, 1), 0.0)
        dark = np.linspace(0.42, 0.06, len(within))
        skin(m, [[p - g.y * 0.0005 for p in row] for row in within], g.y, np.array([[base * c] * len(edge) for c in dark]))
        k.tint(m, base * 0.07, 0.0)
        m.face(within[-1], g.y, [(0, 0)] * len(edge))
        # The sole, and a thong round the ankle.
        k.tint(m, base * 0.8 + vec(0.045, 0.032, 0.018), 0.0)
        sole = [(z, a) for z, a in ((-0.111, 0.012), (-0.101, 0.026), (-0.080, 0.034), (-0.03, 0.034), (0.03, 0.041), (0.07, 0.044), (0.115, 0.037), (0.140, 0.024), (0.151, 0.009))]
        outline = [(a + 0.003, z) for z, a in sole] + [(-a - 0.003, z) for z, a in sole[::-1]]
        ring = [[g.at(size * x, size * y, size * z) for x, z in outline] for y in (0.0, 0.0105)]
        skin(m, ring)
        k.tint(m, base * 0.75 + vec(0.030, 0.021, 0.012), 0.0)
        m.face(ring[1], g.y, [(0, 0)] * len(outline))
        if s == fallen:
            m.face(ring[0], -g.y, [(0, 0)] * len(outline))
        # The seam up its side, which everybody has to sew again some time.
        for p, q in zip([row[6 if s > 0 else 0] for row in rows[7:]], [row[6 if s > 0 else 0] for row in rows[8:]]):
            k.pole(p, q, 0.0017 * size, base * 0.40, m, 4, 1.0, ends=False, spread=0.0)
        if s != fallen:
            touch(g, 0.11 * size, 0, -0.035, 0.022)
            touch(g, 0.10 * size, 0, 0.075, 0.022)
        if shaft >= 0.2:
            for p, q in zip(rows[16], rows[16][1:] + rows[16][:1]):
                k.pole(p, q, 0.0036 * size, base * 0.6, m, 4, 1.0, ends=False, spread=0.0)
            # It is closed at the side with toggles of horn.
            for h in (18, 20) if shaft > 0.4 else ():
                a = rows[h][0 if s > 0 else 6]
                out = unit(a - sum(rows[h]) / len(rows[h]))
                k.pole(a + out * 0.004 - g.y * 0.011, a + out * 0.004 + g.y * 0.011, 0.0040, vec(0.16, 0.115, 0.065), m, 8, 0.8)
                k.pole(a + out * 0.004, a + out * 0.002 + g.z * 0.028, 0.0020, base * 0.5, m, 3, 1.0, ends=False)
    # A shoe is cut from one piece of the hide, and that is more even than the whole of it.
    middle = m.uv[first]
    for j in range(first, len(m.uv)):
        m.uv[j] = middle + (m.uv[j] - middle) * 0.05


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
    n = 18
    for j in range(n):
        a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
        k.tint(k.oak, base, 0.14)
        for (r0, y0), (r1, y1), out in (((r_ * 0.84, 0), (r_, high), 1), ((r_ * 0.90, high), (r_ * 0.78, 0.03), -1)):
            q = [f.at(r0 * cos(a + 0.01), y0, r0 * sin(a + 0.01)), f.at(r0 * cos(b - 0.01), y0, r0 * sin(b - 0.01)), f.at(r1 * cos(b - 0.01), y1, r1 * sin(b - 0.01)), f.at(r1 * cos(a + 0.01), y1, r1 * sin(a + 0.01))]
            mid = (a + b) / 2
            # It stands wet, and has gone dark as high as that.
            k.oak.face(q, f.way(cos(mid), 0, sin(mid)) * out, [(0, 0), (0.04, 0), (0.04, -high), (0, -high)], [f.way(cos(e) * out, 0, sin(e) * out) for e in ((a, b, b, a) if out > 0 else (a, b, b, a))])
        q = [f.at(c * cos(e), high, c * sin(e)) for c, e in ((r_ * 0.90, a), (r_ * 0.90, b), (r_, b), (r_, a))]
        k.oak.face(q, UP, [(0, 0), (0.06, 0), (0.06, 0.02), (0, 0.02)])
    for t in (0.20, 0.76):
        k.tint(k.iron, IRON * 1.1, 0.1)
        rr = r_ * (0.84 + 0.16 * t) + 0.003
        k.lathe(k.iron, f, [(rr, high * t - 0.012), (rr + 0.003, high * t), (rr + 0.002, high * t + 0.012)], 27)
    k.tint(k.clay, full if full is not None else SOOT * 1.5, 0.0)
    level = high * (0.55 if full is not None else 0.06)
    # Water gives back the window on the one side, and is dark on the other.
    shine = lambda c, q: vec(1, 1, 1) * (0.55 + 0.30 * c) + vec(3.4, 3.7, 4.0) * exp(-(((c - 0.60) / 0.15) ** 2)) * max(0.0, cos(q - 3.0)) ** 9 * (full is not None)
    ways = np.linspace(0, 2 * pi, 49)
    far = r_ * (0.80 + 0.1 * level / high)
    skin(k.clay, [[f.at(far * c * cos(q), level, far * c * sin(q)) for q in ways] for c in (1.0, 0.86, 0.74, 0.62, 0.50, 0.38, 0.02)], UP, np.array([[shine(c, q) for q in ways] for c in (1.0, 0.86, 0.74, 0.62, 0.50, 0.38, 0.02)]))
    touch(f, r_ + 0.07)
    if bow:
        # It has fallen down on the one side, as a rope does.
        line = [(0.93, high * 0.90, 0.0), (0.985, high + 0.004, 0.02)] + [(1.06 + 0.05 * sin(q), high - 0.012 - 0.36 * high * sin(q) ** 0.75, q) for q in np.linspace(0.10, pi - 0.10, 17)] + [(0.985, high + 0.004, pi - 0.02), (0.93, high * 0.90, pi)]
        tube(k.rope_batch, [f.at(r_ * c * cos(q), y, r_ * c * sin(q)) for c, y, q in line], 0.0068, HEMP * 0.8, 6)
    k.drum(f, r_, (0, high))


def broom(k, foot, head):
    """Birch twigs on a hazel stick."""
    foot, head = np.asarray(foot, float), np.asarray(head, float)
    way = unit(head - foot)
    neck = foot + way * 0.40
    bends = [neck - way * 0.06 + (head - neck + way * 0.06) * t + vec(0.006 * sin(7 * t), 0, 0.004 * sin(5 * t + 1)) for t in np.linspace(0, 1, 12)]
    rod(k, bends, 0.0140, 0.0118, ASH * 0.80, 12, ends=False)
    # Its end is round from all those hands.
    top = [bends[-1] + way * 0.0118 * sin(q) for q in (0, 0.5, 1.0, 1.35)]
    tube(k.clay, top, [0.0118 * cos(q) for q in (0, 0.5, 1.0, 1.35)], ASH * BARE * 0.72, 12)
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


def folded(k, f, wide, deep, high, colour, m=None, seed=0.0, layers=6):
    """A blanket folded in four. X is along its fold, and it lies on the frame."""
    m = m or k.linen
    for j in range(layers):
        t = (j + 0.5) / layers
        dx, dz, turn = k.r.uniform(-0.011, 0.011), k.r.uniform(-0.009, 0.009), k.r.uniform(-0.035, 0.035)
        long, broad = wide / 2 * k.r.uniform(0.95, 1.02), deep / 2 * k.r.uniform(0.94, 1.02)
        k.tint(m, colour * k.r.uniform(0.90, 1.08), 0.02)
        h, mid = high / layers * 0.56, high * t
        rows = []
        for x in np.concatenate([[-1.0, -0.985, -0.95], np.linspace(-0.86, 0.86, 9), [0.95, 0.985, 1.0]]):
            # Each end is a fold too, and its corners hang.
            end = max(0.0, 1 - abs(x) ** 16) ** 0.5
            section = []
            for q in np.linspace(0, 2 * pi, 23)[:-1]:
                c, s_ = cos(q), sin(q)
                z = np.sign(c) * abs(c) ** 0.45 * (broad + 0.005 * sin(4 * x + j + seed)) * (0.985 + 0.015 * end)
                corner = (abs(x) ** 6) * (abs(c) ** 3) * 0.010 * t
                lie = 0.0035 * sin(4.5 * x + 1.3 * j + seed) * sin(9 * z + j) * t
                section.append(f.at(x * long + dx - z * turn, mid + h * (0.20 + 0.80 * end) * np.sign(s_) * abs(s_) ** 0.75 - corner + lie, z + dz + x * long * turn))
            rows.append(section)
        skin(m, rows)
        for row, out in ((rows[0], -f.x), (rows[-1], f.x)):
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
        front = deep - 0.022 + rnd.uniform(0, 0.004)
        k.tint(k.trim, vec(1, 1, 1) * rnd.uniform(0.85, 1.1), 0.0)
        k.trim.shift = np.zeros(2)
        ys, begin = (0.03, 0.10, 0.17, 0.24, 0.31, high - 0.03), (0.02, 0.90, 0.42, 0.10, 0.55)[j]
        row = lambda x: 0.15 * 3 + 0.008 + 0.134 * (x - a) / (b - a)
        for y0, y1 in zip(ys, ys[1:]):
            q = [(a + 0.003, y0), (b - 0.003, y0), (b - 0.003, y1), (a + 0.003, y1)]
            k.trim.face([f.at(x, y, front) for x, y in q], f.z, [((begin + y) / 2, row(x)) for x, y in q])
        for x, s in ((a + 0.003, -1), (b - 0.003, 1)):
            k.oak.face([f.at(x, 0.03, front - 0.02), f.at(x, high - 0.03, front - 0.02), f.at(x, high - 0.03, front), f.at(x, 0.03, front)], f.x * s, [(0, 0), (0, -0.4), (0.02, -0.4), (0.02, 0)], tones=[on_oak(SOOT)] * 4)
    for y, h, begin in ((0.05, 0.09, 0.10), (high - 0.075, 0.07, 0.75)):
        bent(k, f.on(0, 0, deep - 0.032), [(x, y) for x in np.linspace(0, long, 9)], h, None, 0.026, "sea", begin)
    for j, (a, b) in enumerate(((0.0, 0.19), (0.19, 0.41))):
        k.beam(f.at(-0.01, high - 0.017, (a + b) / 2), f.at(long + 0.01, high - 0.017, (a + b) / 2), b - a - 0.004, 0.034, WORN * (1.15 - 0.15 * j), chip=0.010, cut=0.28)
    k.solid(f, (0, long), (0, deep), (0, high))
    # A cushion of sacking with straw in it, sat flat at one end, and patched.
    rows = []
    for t in np.linspace(0, 1, 11):
        edge = (1 - (2 * t - 1) ** 8) ** 0.5
        x = 0.03 + 0.56 * t
        top = (0.098 - 0.038 * exp(-((t - 0.45) / 0.20) ** 2)) * (0.22 + 0.78 * edge)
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
    k.tint(k.linen, vec(0.170, 0.115, 0.075), 0.0)
    for a in (6, 7):
        for b in (3, 4):
            k.linen.face([at(a, b), at(a + 1, b), at(a + 1, b + 1), at(a, b + 1)], UP, [(0.07 * (a + d), 0.05 * (b + e)) for d, e in ((0, 0), (1, 0), (1, 1), (0, 1))])
    edge = [at(6, 3), at(7, 3), at(8, 3), at(8, 4), at(8, 5), at(7, 5), at(6, 5), at(6, 4), at(6, 3)]
    for p, q in zip(edge, edge[1:]):
        for e in np.cumsum(rnd.uniform(0.07, 0.15, 10)) - 0.03:
            if e < 0.97:
                o, lean = p + (q - p) * e, unit(np.cross(q - p, UP)) * 0.0035
                k.pole(o - lean, o + (q - p) * 0.02 + lean + UP * 0.0006, 0.0015, vec(0.46, 0.39, 0.27), k.clay, 3, 1.0, ends=False)
    for x, z in ((0.12, 0.20), (0.40, 0.20), (0.70, 0.20), (0.88, 0.20)):
        touch(f.on(x, high, z), 0.20)
    folded(k, f.on(0.785, high, 0.20, turn=5), 0.34, 0.27, 0.092, vec(0.175, 0.052, 0.040), seed=1.0, layers=4)
    folded(k, f.on(0.780, high + 0.094, 0.19, turn=-4), 0.32, 0.25, 0.060, vec(0.42, 0.38, 0.29), seed=2.4, layers=3)
    mending(r, f, high)
    # On the sill stands a pot of gillyflowers, and somebody's boat of bark waits for its sail.
    w = r.w["west"]
    a, b, lo, *_ = w.gaps[0]
    g = w.f.on(a + 0.17, lo + 0.003, -0.20)
    pot = vec(0.235, 0.120, 0.062)
    k.tint(k.clay, pot, 0.06)
    # A jar that nobody can keep anything else in, since its rim is gone on one side.
    first = len(k.clay.p) if hasattr(k.clay, "p") else 0
    spun(k.clay, g, turned([(0.046, 0), (0.056, 0.006), (0.076, 0.045), (0.080, 0.070), (0.072, 0.098), (0.061, 0.110), (0.063, 0.122)]) + turned([(0.063, 0.122), (0.058, 0.121), (0.056, 0.110), (0.0, 0.108)], 1), 26)
    k.tint(k.clay, vec(0.050, 0.034, 0.022), 0.0)
    k.lathe(k.clay, g, [(0.067, 0.112), (0.0, 0.118)], 10)
    for j in range(15):
        q, far = j * 2.4, 0.075 * (j / 15) ** 0.5
        top = g.at(far * 1.15 * cos(q), 0.118 + rnd.uniform(0.13, 0.24), far * 1.15 * sin(q) + 0.035)
        root = g.at(far * 0.3 * cos(q), 0.112, far * 0.3 * sin(q))
        k.pole(root, top, 0.0022, vec(0.090, 0.105, 0.052), k.straw, 3, 0.7, ends=False)
        for e in range(4):
            p = root + (top - root) * (0.22 + 0.2 * e)
            side = g.way(cos(q + 2.1 * e), 0.55, sin(q + 2.1 * e)) * 0.052
            k.tint(k.straw, vec(0.082, 0.105, 0.046) * (0.9 if e else 1.5), 0.25)
            over = unit(np.cross(side, UP)) * 0.0034
            k.straw.face([p - over, p + side * 0.6 + over * 1.3 + UP * 0.004, p + side * 1.15 - UP * 0.010, p + side * 0.6 - over * 1.3 + UP * 0.004], g.way(0.1, 1, 0.3), [(0, 0)] * 4)
        if j % 3 != 2:
            k.tint(k.straw, (vec(0.30, 0.050, 0.045) if j % 2 else vec(0.40, 0.15, 0.15)), 0.15)
            for e in range(6):
                u, v = 2 * pi * e / 6, 2 * pi * (e + 0.8) / 6
                k.straw.face([top, top + vec(cos(u), 0.35, sin(u)) * 0.019, top + vec(cos(v), 0.35, sin(v)) * 0.019], UP, [(0, 0)] * 3)
    touch(g, 0.13)
    g = w.f.on(b - 0.20, lo + 0.003, -0.15, turn=28)
    touch(g, 0.12)
    bark = vec(0.17, 0.095, 0.05)
    # Cut with a knife from one piece of pine bark: a keel, sides that rise to the stem, and a hollow with the marks of the knife in it.
    wide = lambda x: 0.029 * max(0.0, 1 - abs(x / 0.088) ** 2.4) ** 0.75
    rim = lambda x: 0.026 + 0.013 * abs(x / 0.088) ** 2.2
    places = np.linspace(-0.0875, 0.0875, 15)
    outside = [[g.at(x, rim(x) * y, e * wide(x)) for e, y in ((-1, 1.0), (-0.92, 0.55), (-0.55, 0.14), (0, 0.0), (0.55, 0.14), (0.92, 0.55), (1, 1.0))] for x in places]
    inside = [[g.at(x * 0.86, rim(x) * y, e * wide(x)) for e, y in ((-1, 1.0), (-0.84, 1.0), (-0.62, 0.50), (0, 0.34), (0.62, 0.50), (0.84, 1.0), (1, 1.0))] for x in places]
    k.tint(k.clay, bark, 0.0)
    skin(k.clay, outside, -UP, tones=np.array([[vec(1, 1, 1) * (0.75 + 0.5 * ((3 * i + 2 * j) % 5) / 4) for j in range(7)] for i in range(15)]))
    k.tint(k.clay, bark * 1.9, 0.0)
    skin(k.clay, inside, UP, tones=np.array([[vec(1, 1, 1) * (1.0 if j in (0, 1, 5, 6) else 0.50 + 0.16 * (i % 2)) for j in range(7)] for i in range(15)]))
    k.pole(g.at(0.008, 0.008, 0), g.at(0.012, 0.115, 0.004), 0.0028, WORN, k.clay, 5, 0.7)
    r.spot("sit", u0 + 0.78, (v0 + v1) / 2 + 0.10, 90, seat=(u0 + 0.22, (v0 + v1) / 2 + 0.10), high=high + 0.03)
    # A line before the window, over the box, where nobody walks into what hangs there, and what hangs there gets the sun.
    line = place(0.94, 2.13, v0, -90)
    sags = lambda x: 0.03 - 0.075 * sin(pi * x / (v1 - v0))
    ends = [line.at(x, sags(x), 0) for x in np.linspace(0.015, v1 - v0 - 0.015, 13)]
    for p, q in zip(ends, ends[1:]):
        k.pole(p, q, 0.0055, HEMP * 1.15, k.rope_batch, 6, 1.0, ends=False, spread=0.04)
    for p, s in ((ends[0], 1), (ends[-1], -1)):
        k.pole(p - line.x * 0.02 * s + UP * 0.006, p + line.x * 0.05 * s + UP * 0.006, 0.008, IRON * 1.3, k.iron, 6, 0.8)
    over_line(k, line, 0.27, sags(0.27), drape.over(1, 0.46, 0.42, 0.27, askew=0.10, gather=0.66, sag=0.018), vec(0.235, 0.064, 0.048), 1, fringe=44)
    over_line(k, line, 0.90, sags(0.90), drape.over(2, 0.50, 0.33, 0.37, askew=-0.12, gather=0.64, sag=0.020), vec(0.50, 0.44, 0.335), 2)


def doorways(r):
    """As `Room.doorways` has it, but for the frames: each has the colour of the room behind it, in milk paint, and that is worn."""
    k = r.k
    for w in r.w.values():
        for key, a, b, lo, hi, door in w.holes:
            if key == "window":
                continue
            deep = (door.line[2] - door.line[1]) / 2
            if door.leaf:
                deep = 0.04 if plan.into(door) == r.name else 2 * deep - 0.02
            reveal(k, w.f, (a, b, lo, hi), deep=deep, base=on_lime(LIMED * 0.7), sill=False)
            wide = min(0.14, a - 0.005, w.long - b - 0.005)
            strip = key if key in STRIPS else None
            # It stands a little into the opening, so that the lime in there ends behind it all the way up.
            for x, flip in ((a - wide / 2 + 0.008, False), (b + wide / 2 - 0.008, True)) if wide > 0.04 else ():
                bent(k, w.f, [(x + 0.003 * sin(5 * y + x), y) for y in np.linspace(lo, hi + wide, 21)], wide, TIMBER, 0.072, strip, 0.0, flip)
            top = min(0.16, r.high - hi - 0.02)
            bent(k, w.f, [(x, hi + top / 2) for x in np.linspace(a - wide * 1.3, b + wide * 1.3, 9)], top, TIMBER, 0.085, strip, 0.84, ends=(True, True))
            k.oak.kind = 0
            k.beam(w.f.at(a, lo - 0.012, -deep / 2 + 0.01), w.f.at(b, lo - 0.012, -deep / 2 + 0.01), deep + 0.02, 0.03, BOARDS * 0.74, chip=0, cut=0.12, ends=False)
            k.oak.kind = None


# ------------------------------------------------------------------------------------------------- small things
def mending(r, f, high):
    """What she was at when somebody called: a blue stocking with the needle in its heel, and the wool for it, which rolled off."""
    k, grey = r.k, vec(0.082, 0.112, 0.165)
    g = f.on(0.735, high + 0.158, 0.125, turn=-9)
    path = [(0.000, 0.000, 0.044, 0.016), (0.055, 0.004, 0.046, 0.018), (0.115, 0.000, 0.040, 0.017), (0.160, 0.008, 0.038, 0.020), (0.196, 0.030, 0.040, 0.021), (0.205, 0.070, 0.034, 0.018), (0.198, 0.112, 0.033, 0.015), (0.188, 0.148, 0.022, 0.010), (0.184, 0.160, 0.004, 0.004)]
    rows = []
    for i, (x, z, a, h) in enumerate(path):
        (x0, z0, *_), (x1, z1, *_) = path[max(0, i - 1)], path[min(len(path) - 1, i + 1)]
        way = unit(vec(x1 - x0, 0, z1 - z0))
        side = vec(-way[2], 0, way[0])
        rows.append([g.at(x + side[0] * a * cos(q), h * (1 + sin(q)) * (1 + 0.12 * sin(3 * q + 2 * i)), z + side[2] * a * cos(q)) for q in np.linspace(0, 2 * pi, 15)[:-1]])
    k.tint(k.linen, grey, 0.03)
    tones = np.ones((len(rows), 14, 1)) * np.array([1.25, 1.2, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.8])[:, None, None] * np.ones(3)
    # The heel and the toe were knitted anew, with what was left of white.
    tones[3:6, :] = tones[7:, :] = vec(4.6, 3.3, 1.75)
    # It is knitted: one sees the ribs go along it, and its top is turned down.
    rows = [[p + (q - p) * t for p, q in zip(one, two)] for one, two in zip(rows, rows[1:]) for t in (0, 0.34, 0.67)] + rows[-1:]
    tones = np.repeat(tones, 3, 0)[:len(rows)] * np.where(np.arange(14) % 2, 0.78, 1.14)[None, :, None] * np.where(np.arange(len(rows)) % 2, 0.93, 1.05)[:, None, None]
    skin(k.linen, rows, tones=tones)
    heel = g.at(0.196, 0.043, 0.032)
    k.pole(heel + g.way(-0.018, 0.004, 0.004), heel + g.way(0.034, 0.016, -0.006), 0.0011, PEWTER * 1.6, k.clay, 4, 0.6)
    way = [heel + g.way(-0.018, 0.004, 0.004), g.at(0.140, 0.052, 0.060), g.at(0.090, 0.030, 0.085), g.at(0.040, 0.0015, 0.100), g.at(-0.010, 0.0015, 0.070), g.at(-0.055, 0.010, 0.055)]
    for p, q in zip(way, way[1:]):
        k.pole(p, q, 0.0012, grey * 1.2, k.clay, 3, 1.0, ends=False)
    wool = g.on(-0.085, 0.0, 0.055)
    ball(k, k.linen, wool, 0.031, grey * 1.15, 12, 0.94)
    for j in range(9):
        turn = wool.on(0, 0.029, 0, turn=40 * j, pitch=25 + 130 * ((j * 0.38) % 1))
        ring = [turn.at(0.0315 * cos(q), 0, 0.0315 * sin(q)) for q in np.linspace(0, 2 * pi, 13)]
        for p, q in zip(ring, ring[1:]):
            if p[1] > wool.o[1] + 0.004:
                k.pole(p, q, 0.0013, grey * (1.0 + 0.1 * (j % 4)), k.clay, 3, 1.0, ends=False)


def glazed(k, f, profile, glaze, bare, foot, n=28, seed=0, much=2.0, sharp=70):
    """What a potter dipped with its foot in the hand: bare to a line that wavers, thick and dark above it where the glaze ran together, thin
    and pale on the edges, and streaked all the way."""
    e = np.linspace(0, 2 * pi, n + 1)[:-1]
    runs = np.array([float(noise([(1.9 * cos(q) + 7 * seed, 1.9 * sin(q), 0.3)], 51)[0]) for q in e])
    fine = np.array([float(noise([(7 * cos(q) + 7 * seed, 7 * sin(q), 0.8)], 52)[0]) for q in e])
    start, tones = len(k.clay.c), []
    for i, (a, y) in enumerate(profile):
        last = profile[max(0, i - 1)][0], profile[min(len(profile) - 1, i + 1)][0]
        edge = 1 + 1.1 * smooth((2 * a - sum(last)) / 0.006)
        line = []
        for q, run, thin in zip(e, runs, fine):
            over = smooth((y - foot * (1 + 0.55 * run + 0.25 * thin)) / (0.10 * foot + 1e-4) + 0.5)
            thick = 1 - 0.45 * exp(-(((y - foot * 1.25) / (0.5 * foot)) ** 2))
            line.append(bare * (0.90 + 0.25 * thin) * (1 - over) + glaze * (1 + 0.45 * run + 0.35 * thin) * thick * edge * over)
        tones.append(line)
    k.tint(k.clay, vec(1, 1, 1), 0.0)
    spun(k.clay, f, profile, n, tones)
    gleam(k.clay, start, much, sharp, *bright(1))


def jug(k, f, size, glaze, body):
    """Stoneware, glazed down to where the potter held it, with a handle that he pressed on with his thumb."""
    start = len(k.clay.c)
    glazed(k, f, [(x * size, y * size) for x, y in turned([(0.0, 0.0), (0.040, 0.0), (0.043, 0.004), (0.046, 0.018), (0.0515, 0.034), (0.062, 0.062), (0.064, 0.085), (0.056, 0.115), (0.040, 0.138), (0.036, 0.158), (0.040, 0.172), (0.0425, 0.176), (0.039, 0.177), (0.033, 0.160)], 2) + [(0.0, 0.150 * size)]], glaze, body, 0.040 * size, 28, 1)
    hand = [(0.040, 0.160), (0.062, 0.164), (0.078, 0.148), (0.082, 0.120), (0.076, 0.092), (0.061, 0.075)]
    for (a, b), (c, d) in zip(hand, hand[1:]):
        k.pole(f.at(a * size, b * size, 0), f.at(c * size, d * size, 0), 0.0072 * size, glaze * 0.95, k.clay, 7, 1.0, ends=False, spread=0.0)


def bowl(k, f, size, colour, full=None):
    k.tint(k.clay, colour, 0.03)
    k.lathe(k.clay, f, [(0.0, 0.0), (0.030 * size, 0.0), (0.032 * size, 0.008 * size), (0.060 * size, 0.030 * size), (0.072 * size, 0.052 * size), (0.0745 * size, 0.055 * size), (0.071 * size, 0.055 * size), (0.056 * size, 0.032 * size), (0.0, 0.014 * size)], 28)
    if full is not None:
        k.tint(k.clay, full, 0.0)
        k.lathe(k.clay, f, [(0.052 * size, 0.028 * size), (0.0, 0.027 * size)], 14)


def tray(r, u, v, turn):
    """What was left of somebody's supper, put outside the door for whoever takes it down."""
    k, f = r.k, place(u, 0.0, v, turn)
    k.plain(k.oak, f, (-0.19, 0.19), (0.010, 0.022), (-0.108, 0.108), WORN * 0.85, skip="", grain=0)
    for s in (-1, 1):
        k.beam(f.at(-0.19, 0.028, s * 0.103), f.at(0.19, 0.028, s * 0.103), 0.014, 0.040, WORN * 0.75, chip=0.003)
        k.beam(f.at(s * 0.184, 0.034, -0.103), f.at(s * 0.184, 0.034, 0.103), 0.014, 0.052, WORN * 0.7, chip=0.004)
    touch(f, 0.24)
    jug(k, f.on(-0.105, 0.022, -0.030, turn=35), 1.0, vec(0.088, 0.100, 0.040), vec(0.300, 0.190, 0.110))
    bowl(k, f.on(0.065, 0.022, 0.020), 1.05, vec(0.240, 0.150, 0.080), vec(0.190, 0.115, 0.045))
    spoon = f.on(0.085, 0.055, 0.030, turn=-38, roll=14)
    k.pole(spoon.at(-0.03, 0.010, 0), spoon.at(0.115, 0.022, 0), 0.0042, WORN * 0.7, n=6, thin=0.9)
    # The crust of a loaf, and where she broke it.
    g = f.on(-0.012, 0.022, 0.062, turn=20)
    rows = [[g.at(0.050 * s * cos(q), 0.002 + 0.040 * h * (1 + 0.08 * sin(5 * q)), 0.030 * s * sin(q)) for q in np.linspace(0, 2 * pi, 15)[:-1]] for s, h in ((0.92, 0.0), (1.04, 0.35), (0.92, 0.75), (0.60, 0.98), (0.02, 1.02))]
    k.tint(k.clay, vec(0.255, 0.130, 0.050), 0.05)
    skin(k.clay, rows)
    k.tint(k.clay, vec(0.47, 0.37, 0.225), 0.05)
    half = [g.at(0.036, 0.004 + 0.034 * (0.5 + 0.5 * sin(q)), 0.026 * cos(q)) + g.way(0.016 + 0.004 * sin(4 * q), 0, 0) for q in np.linspace(0, 2 * pi, 12)[:-1]]
    k.clay.face(half, g.x, [(0, 0)] * 11)
    spots(k, f, lambda e: (e.uniform(-0.10, 0.12), e.uniform(0.03, 0.11)), 0.0045, vec(0.42, 0.30, 0.16), 16, 5, 0.0232)
    spots(k, place(u, 0.0, v), lambda e: (e.normal(0, 0.16), 0.16 + 0.10 * e.uniform()), 0.0040, vec(0.40, 0.28, 0.15), 14, 6)


def chamber_pot(r, u, v):
    k, f = r.k, place(u, 0.0, v, 118)
    touch(f, 0.18)
    glaze, bare = vec(0.150, 0.082, 0.034), vec(0.260, 0.140, 0.075)
    glazed(k, f, turned([(0.0, 0.0), (0.062, 0.0), (0.066, 0.006), (0.084, 0.036), (0.094, 0.064), (0.098, 0.092), (0.092, 0.122), (0.104, 0.132), (0.106, 0.137)], 2), glaze, bare, 0.048, 28, 2)
    hand = [(0.094, 0.112), (0.120, 0.116), (0.136, 0.098), (0.134, 0.070), (0.114, 0.052), (0.092, 0.054)]
    for (a, b), (c, d) in zip(hand, hand[1:]):
        k.pole(f.at(a, b, 0), f.at(c, d, 0), 0.0085, glaze * 0.95, k.clay, 7, 1.0, ends=False, spread=0.0)
    # And a lid of wood with a knob, that somebody cut for it.
    lid = f.on(0.004, 0.137, 0.003, roll=2)
    k.tint(k.clay, vec(0.210, 0.145, 0.085), 0.0)
    k.lathe(k.clay, lid, [(0.108, 0.0), (0.109, 0.011), (0.104, 0.014), (0.060, 0.0150), (0.016, 0.015)] + turned([(0.016, 0.015), (0.011, 0.026), (0.018, 0.034), (0.013, 0.042), (0.0, 0.043)]), 28)


def traveller(r, u, v):
    """Somebody came late, and has put down a staff, a blanket in its straps, and a bag, before asking where there is a bed."""
    k, w = r.k, r.w["front"]
    f = place(u, 0.0, v, 4)
    for x in (-0.16, 0.0, 0.16, 0.36):
        touch(f, 0.17, x)
    rows = []
    for x in np.linspace(-0.245, 0.245, 13):
        pinch = 1 - 0.16 * sum(exp(-((x - s) / 0.022) ** 2) for s in (-0.13, 0.13)) - 0.10 * (abs(x) / 0.245) ** 8
        rows.append([f.at(x, 0.082 + 0.080 * pinch * sin(q) * (0.94 + 0.06 * sin(3 * q + 9 * x)), 0.085 * pinch * cos(q) * (1 + 0.03 * sin(2 * q + 14 * x))) for q in np.linspace(0, 2 * pi, 21)[:-1]])
    wool = vec(0.170, 0.185, 0.150)
    stripe = np.array([[wool * (1 + 0.1 * sin(9 * i + j)) if i not in (1, 2, 10, 11) else vec(0.34, 0.28, 0.17) for j in range(20)] for i in range(13)])
    k.tint(k.linen, vec(1, 1, 1), 0.0)
    skin(k.linen, rows, tones=stripe)
    # One sees at its end how it is rolled.
    for row, s in ((rows[0], -1), (rows[-1], 1)):
        k.tint(k.linen, vec(0.15, 0.13, 0.095), 0.0)
        k.linen.face(row, f.x * s, [(p @ f.z, -p[1]) for p in row])
        turn_ = [f.at(s * 0.2475, 0.082 + 0.0095 * q * sin(q), 0.0100 * q * cos(q)) for q in np.linspace(0.6, 7.4, 34)]
        for p, q in zip(turn_, turn_[1:]):
            k.pole(p, q, 0.0038, vec(0.34, 0.28, 0.17), k.clay, 4, 1.0, ends=False)
    for x in (-0.13, 0.13):
        ring = [f.at(x + 0.002 * sin(3 * q), 0.082 + 0.0705 * sin(q), 0.0745 * cos(q)) for q in np.linspace(0, 2 * pi, 19)]
        for p, q in zip(ring, ring[1:]):
            k.beam(p, q, 0.003, 0.016, vec(0.13, 0.080, 0.045), up=f.x, m=k.hide, chip=0, ends=False)
        k.plain(k.iron, f.on(x, 0.150, 0.030, pitch=24), (-0.011, 0.011), (0.0, 0.004), (-0.011, 0.011), IRON * 2.2)
    # The bag leans on it: a flap with a toggle, and one strap that lies on the floor.
    g = f.on(0.355, 0.0, 0.010, turn=-28, pitch=-9)
    hide = vec(0.265, 0.160, 0.080)
    body = []
    for y in np.linspace(0, 1, 9):
        a, b = 0.105 * (1 + 0.14 * sin(pi * y) - 0.10 * y), 0.052 * (0.75 + 0.55 * sin(pi * min(1, 0.15 + y * 0.9)))
        body.append([g.at(a * np.sign(cos(q)) * abs(cos(q)) ** 0.6, 0.004 + 0.215 * y + 0.010 * sin(2 * q + 1) * y, b * np.sign(sin(q)) * abs(sin(q)) ** 0.8 * (1 + 0.07 * sin(5 * q + 6 * y))) for q in np.linspace(0, 2 * pi, 21)[:-1]])
    k.tint(k.hide, hide, 0.03)
    first = len(k.hide.uv)
    skin(k.hide, body)
    k.hide.face(body[-1], g.y, [(p[0], p[2]) for p in body[-1]])
    flap = [[g.at(x * (1 - 0.10 * t**3), 0.224 - 0.150 * t - 0.050 * t * (1 - (x / 0.105) ** 2), -0.045 + 0.118 * min(1.0, t * 3) + 0.010 * sin(pi * t)) for x in np.linspace(-0.108, 0.108, 9)] for t in np.linspace(0, 1, 9)]
    k.tint(k.hide, hide * 0.82, 0.03)
    skin(k.hide, flap, g.way(0, 0.3, 1))
    k.pole(g.at(-0.016, 0.052, 0.084), g.at(0.016, 0.050, 0.084), 0.0050, vec(0.44, 0.36, 0.24), k.clay, 6, 0.8)
    for j in range(first, len(k.hide.uv)):
        k.hide.uv[j] = k.hide.uv[first] + (k.hide.uv[j] - k.hide.uv[first]) * 0.12
    strap = [g.at(-0.100, 0.205, 0.0), g.at(-0.155, 0.180, 0.050), g.at(-0.170, 0.090, 0.095), g.at(-0.130, 0.008, 0.120), g.at(-0.040, 0.005, 0.135), g.at(0.050, 0.005, 0.120), g.at(0.110, 0.060, 0.080), g.at(0.104, 0.190, 0.010)]
    strap = drape.finer(np.array(strap)[:, None].repeat(2, 1), 30, 2)[:, 0]
    for p, q in zip(strap, strap[1:]):
        k.beam(p, q, 0.018, 0.003, hide * 0.7, up=g.z if abs((q - p)[1]) > 0.01 else UP, m=k.hide, chip=0, ends=False)
    # The staff, with an iron foot, a knob, and a shell on a thong.
    x = w.at(5.755)
    foot, head = w.f.at(x + 0.045, 0.004, 0.185), w.f.at(x - 0.010, 1.470, 0.030)
    way = unit(head - foot)
    bends = [foot + (head - foot) * t + w.f.x * 0.008 * sin(9 * t) + w.f.z * 0.006 * sin(6 * t + 1) for t in np.linspace(0.03, 1, 14)]
    rod(k, bends, 0.0128, 0.0142, ASH * 0.55, 12, ends=False)
    k.pole(foot, foot + way * 0.060, 0.0125, IRON * 1.6, k.iron, 8, 1.15)
    ball(k, k.clay, w.f.on(x - 0.010, 1.455, 0.030), 0.023, vec(0.190, 0.115, 0.060), 10)
    shell_ = w.f.on(x + 0.010, 1.315, 0.062, roll=8)
    k.pole(w.f.at(x - 0.004, 1.405, 0.046), shell_.at(0, 0.020, 0), 0.0016, vec(0.12, 0.075, 0.045), k.clay, 4, 1.0, ends=False)
    fan = [shell_.at(0.030 * sin(q) * (1 + 0.05 * (j % 2)), 0.018 - 0.040 * cos(q) * (1 + 0.05 * (j % 2)) * (0.9 if abs(q) > 1 else 1), 0.0) for j, q in enumerate(np.linspace(-1.35, 1.35, 13))]
    k.tint(k.clay, vec(0.56, 0.47, 0.37), 0.0)
    top = shell_.at(0, 0.020, 0.004)
    for j, (p, q) in enumerate(zip(fan, fan[1:])):
        mid = (p + q + top) / 3 + shell_.z * 0.009
        k.clay.face([top, p, mid], shell_.way(-0.2, 0, 1), [(0, 0)] * 3, tones=[0.9, 1.1, 1.05 if j % 2 else 0.75])
        k.clay.face([top, mid, q], shell_.way(0.2, 0, 1), [(0, 0)] * 3, tones=[0.9, 1.05 if j % 2 else 0.75, 1.1])


def keys(r, u, y):
    """Who has taken which bed. Two of the keys are out."""
    k, w = r.k, r.w["front"]
    f = w.f.on(w.at(u), y, 0.0, roll=-1.2)
    k.plain(k.oak, f, (-0.145, 0.145), (-0.055, 0.055), (0.0, 0.020), BOARDS * 0.45, skip="b", grain=1)
    colours = (vec(0.42, 0.135, 0.028), vec(0.215, 0.155, 0.28), vec(0.055, 0.110, 0.220), vec(0.115, 0.160, 0.060))
    for j, colour in enumerate(colours):
        x = -0.105 + 0.070 * j
        k.pole(f.at(x, 0.012, 0.020), f.at(x, 0.018, 0.044), 0.0032, IRON * 1.5, k.iron, 6, 1.0)
        k.pole(f.at(x, 0.018, 0.044), f.at(x, 0.030, 0.045), 0.0032, IRON * 1.5, k.iron, 6, 0.8)
        k.tint(k.clay, colour, 0.0)
        ring = [(x + 0.011 * cos(q), 0.040 + 0.0085 * sin(q)) for q in np.linspace(0, 2 * pi, 9)[:-1]]
        k.clay.face([f.at(a, b, 0.0212) for a, b in ring], f.z, [(0, 0)] * 8)
        if j in (1, 2):
            continue
        g, iron = f.on(x, 0.010, 0.040, roll=(5, 0, 0, -7)[j], pitch=5), IRON * 2.0
        bow = [g.at(0.0125 * cos(q), -0.014 + 0.0135 * sin(q), 0) for q in np.linspace(0, 2 * pi, 13)]
        for p, q in zip(bow, bow[1:]):
            k.pole(p, q, 0.0026, iron, k.iron, 6, 1.0, ends=False)
        k.pole(g.at(0, -0.027, 0), g.at(0, -0.100, 0), 0.0038, iron, k.iron, 7, 1.0)
        for a, b in ((-0.078, 0.019), (-0.092, 0.022)):
            k.plain(k.iron, g, (0.0, b), (a - 0.0045, a + 0.0045), (-0.002, 0.002), iron)
        # A slip of wood hangs at each, in the colour of its door, so that nobody takes it home.
        tag = g.on(-0.012, -0.030, 0.006, roll=(-9, 0, 0, 12)[j])
        k.pole(g.at(-0.006, -0.024, 0.002), tag.at(0, -0.012, 0), 0.0012, HEMP, k.rope_batch, 3, 1.0, ends=False)
        k.plain(k.clay, tag, (-0.013, 0.013), (-0.075, -0.012), (-0.003, 0.003), colour)


def saint(r, u, y):
    """Saint Maren on a board, with a sprig that was green on her day, and a shelf no longer than a hand for a light."""
    k, w = r.k, r.w["end"]
    f = w.f.on(w.at(u), y, 0.0, roll=1.0)
    a, b = 0.082, 0.1075
    k.plain(k.oak, f, (-a, a), (-b, b), (0.004, 0.016), WORN * 0.5, skip="b", grain=1)
    painting(k, f, "saint", (-a, a), (-b, b), 0.0168)
    for p, q in (((-a, -b), (a, -b)), ((-a, b), (a, b)), ((-a, -b), (-a, b)), ((a, -b), (a, b))):
        k.beam(f.at(*p, 0.013), f.at(*q, 0.013), 0.016, 0.024, TIMBER * 0.55, up=f.z, chip=0.002)
    for s in (-1, 1):
        k.pole(f.at(s * 0.055, b, 0.012), f.at(0, b + 0.060, 0.008), 0.0017, HEMP, k.rope_batch, 4, 1.0, ends=False)
    ball(k, k.iron, f.on(0, b + 0.060, 0.004, pitch=90), 0.0055, IRON * 2.0, 6, 0.9)
    k.beam(f.at(-0.075, -b - 0.046, 0.045), f.at(0.075, -b - 0.046, 0.045), 0.090, 0.014, BOARDS * 0.5, chip=0.004, cut=0.3)
    k.beam(f.at(0, -b - 0.100, 0.006), f.at(0, -b - 0.055, 0.050), 0.020, 0.022, BOARDS * 0.42, up=f.z, chip=0.003)
    g = f.on(0.028, -b - 0.039, 0.045)
    k.tint(k.clay, vec(0.235, 0.110, 0.055), 0.05)
    k.lathe(k.clay, g, [(0.0, 0.0), (0.018, 0.0), (0.026, 0.006), (0.027, 0.012), (0.024, 0.012), (0.0, 0.006)], 12)
    k.tint(k.wax, TALLOW * 0.9, 0.03)
    k.lathe(k.wax, g, [(0.016, 0.006), (0.012, 0.012), (0.009, 0.024), (0.003, 0.022), (0.0, 0.021)], 10)
    k.pole(g.at(0, 0.020, 0), g.at(0.003, 0.029, 0.001), 0.0011, SOOT, k.clay, 4, 0.8)
    for j in range(7):
        q, root = k.r.uniform(-0.5, 0.5), f.at(-0.060, b + 0.012, 0.020)
        tip = root + f.way(0.075 * sin(1.1 + q), 0.055 * cos(1.1 + q) - 0.014, 0.010 * k.r.uniform(0.2, 1))
        k.pole(root, tip, 0.0011, vec(0.16, 0.145, 0.075), k.straw, 3, 0.7, ends=False)
        for e in (0.45, 0.65, 0.85, 1.0):
            p = root + (tip - root) * e
            k.tint(k.straw, vec(0.170, 0.165, 0.085) * k.r.uniform(0.7, 1.2), 0.0)
            out = f.way(k.r.uniform(-1, 1), k.r.uniform(-0.6, 1), 0.3) * 0.013
            k.straw.face([p, p + out + f.way(0.003, -0.003, 0), p + out * 1.3, p + out - f.way(0.003, -0.003, 0)], f.z, [(0, 0)] * 4)


def onions(k, p, count=15):
    """Plaited by their necks on a string, and hung where it is dry. Some are gone from the foot of it."""
    r = k.r
    # Three strands of their own straw with a string in it, turned round each other.
    for s_ in range(3):
        q = np.linspace(0, 1, 5 * count)
        turn = 2.1 * s_ + q * count * 2.6
        line = [p + UP * (0.05 - t * (0.07 + 0.0215 * count)) + vec(cos(e), 0, sin(e)) * 0.0052 * (1 - 0.4 * t) for t, e in zip(q, turn)]
        tube(k.straw, line, 0.0044 * (1 - 0.45 * q), np.array([vec(0.235, 0.175, 0.090) * (0.75 + 0.45 * (0.5 + 0.5 * sin(3.1 * e + s_))) for e in turn]), 5)
    for j in range(count):
        q, y = j * 2.25 + r.uniform(-0.3, 0.3), -0.045 - 0.0215 * j
        size = float(r.choice((0.020, 0.026, 0.030, 0.034, 0.039))) * r.uniform(0.94, 1.06) * (1 - 0.15 * j / count)
        out = vec(cos(q), 0, sin(q))
        at = p + UP * y + out * (size + 0.003)
        f = place(0, 0, 0).on(0, 0, 0, turn=0)
        f.o = at - UP * size
        skin_ = (vec(0.100, 0.034, 0.040), vec(0.205, 0.115, 0.052), vec(0.285, 0.190, 0.098), vec(0.165, 0.082, 0.038), vec(0.245, 0.150, 0.075))[int(r.integers(5))]
        k.tint(k.clay, skin_ * r.uniform(0.72, 1.10), 0.05)
        tall = r.uniform(0.82, 1.14)
        # Its skin is thin as paper: lines from the root to the neck, pale where it has come loose, and dark at the root.
        shape = turned([(0.002, 0.000), *((size * x_, size * y_ * tall) for x_, y_ in ((0.55, 0.18), (0.97, 0.75), (0.93, 1.20), (0.50, 1.68), (0.16, 2.0), (0.10, 2.4)))], 1)
        lines = np.convolve(np.tile(r.uniform(0.42, 1.50, 18), 3), (0.25, 0.5, 0.25), "same")[18:36]
        start = len(k.clay.c)
        spun(k.clay, f, shape, 15, [[vec(1, 1, 1) * line * (0.55 + 0.65 * min(1.0, 3.0 * i / len(shape))) * (1.25 if (e * 3 + i) % 11 == 0 else 1.0) for e, line in enumerate(lines[:15])] for i in range(len(shape))])
        gleam(k.clay, start, 0.55, 14, *bright(1))
        for e in range(5):
            k.pole(f.at(0, 0.003, 0), f.at(0.008 * cos(1.3 * e), -0.007 - 0.002 * (e % 3), 0.008 * sin(1.3 * e)), 0.0007, vec(0.30, 0.24, 0.15), k.straw, 3, 0.6, ends=False)
        k.pole(at + UP * size * 1.2, p + UP * (y + 0.050), 0.0026, vec(0.300, 0.220, 0.110), k.straw, 5, 0.6, ends=False)


def cobweb(k, corner, a, b, seed, count=7):
    """In a corner that no broom comes to: threads from the one timber to the other, with the dust of a year on them."""
    r = np.random.default_rng(seed)
    for j in range(count):
        t = (j + r.uniform(0.3, 1.0)) / count
        p, q = corner + a * t * r.uniform(0.8, 1.1), corner + b * t * r.uniform(0.8, 1.1)
        mid = (p + q) / 2 + (corner - (p + q) / 2) * 0.20 - UP * r.uniform(0.004, 0.025)
        for c, d in ((p, mid), (mid, q)):
            k.pole(c, d, 0.0004 + 0.0005 * r.uniform() ** 3, vec(0.19, 0.175, 0.15), k.straw, 3, 1.0, ends=False, spread=0.0)


def shutters(r):
    """One leaf on either side of the window, shut when it blows from the yard. They have the blue of the river, and iron straps."""
    k, w = r.k, r.w["west"]
    a, b, lo, hi = w.gaps[0]
    for side in ("front", "end"):
        # They stand so near the walls that one sees their shadow there.
        for y in np.arange(1.0, 2.2, 0.24):
            shade(r.w[side].f, r.w[side].at(0.70), y, 0.27, 0.036)
    for x, s in ((a - 0.030, 1), (b + 0.030, -1)):
        wide = (b - a) / 2 + 0.01
        # X goes along the leaf, from its hinge out into the room.
        f = w.f.on(x, lo + 0.015, 0.050, turn=-90 - 9 if s > 0 else -90 + 9)
        high = hi - lo - 0.02
        for j in range(2):
            c, d = wide * j / 2 + 0.002, wide * (j + 1) / 2 - 0.002
            for z, out in ((0.0, -1), (0.020, 1)):
                m = k.trim
                k.tint(m, vec(1, 1, 1) * 0.92, 0.05)
                m.shift = np.zeros(2)
                row = lambda e: 0.45 + 0.008 + 0.134 * (e - c) / (d - c)
                ys = np.linspace(0, high, 7)
                for y0, y1 in zip(ys, ys[1:]):
                    m.face([f.at(e, y, z) for e, y in ((c, y0), (d, y0), (d, y1), (c, y1))], f.z * out, [((0.05 + 0.5 * j + 0.9 * y) / 2, row(e)) for e, y in ((c, y0), (d, y0), (d, y1), (c, y1))])
            for e, out in ((c, -1), (d, 1)):
                k.tint(k.oak, TIMBER * 0.7, 0.05)
                k.oak.face([f.at(e, y, z) for y, z in ((0, 0), (high, 0), (high, 0.020), (0, 0.020))], f.x * out, [(0, 0), (0, -high), (0.02, -high), (0.02, 0)])
            for y, out in ((0, -1), (high, 1)):
                k.oak.face([f.at(e, y, z) for e, z in ((c, 0), (d, 0), (d, 0.020), (c, 0.020))], f.y * out, [(0, 0), (0.1, 0), (0.1, 0.02), (0, 0.02)])
        for y in (0.18, high - 0.18):
            for z0, z1 in ((0.020, 0.0245), (-0.0045, 0.0)):
                k.tint(k.iron, IRON * 1.6, 0.05)
                k.iron.face([f.at(e, y + h, z1 if z1 > 0.01 else z0) for e, h in ((-0.010, -0.015), (wide * 0.80, -0.008), (wide * 0.86, 0.0), (wide * 0.80, 0.008), (-0.010, 0.015))], f.z * (1 if z1 > 0.01 else -1), [(0, 0)] * 5)
                for e in (0.05, 0.15, 0.26):
                    if e < wide * 0.8:
                        ball(k, k.iron, f.on(e, y, z1 if z1 > 0.01 else z0, pitch=90 if z1 > 0.01 else -90), 0.0050, IRON * 2.2, 6, 0.6)
            k.pole(f.at(-0.012, y - 0.024, 0.010), f.at(-0.012, y + 0.024, 0.010), 0.0075, IRON * 1.5, k.iron, 7, 1.0)


def footprints(r):
    """It has rained, and who came last went straight to bed. What was under those shoes has dried, and lies there in crumbs."""
    rnd = np.random.default_rng(77)
    for n in range(8):
        s = (-1) ** n
        f = place(10.72 - 0.34 * n, 0.0, 16.56 + 0.085 * s + rnd.normal(0, 0.015), -90 + 7 * s + rnd.uniform(-5, 5))

        def under(e):
            # Most of it falls from the edge of the sole and from the heel.
            heel, q, far = e.uniform() < 0.36, e.uniform(0, 2 * pi), 0.55 + 0.45 * e.uniform() ** 0.5
            a, b, z = (0.028, 0.032, -0.095) if heel else (0.038, 0.066, 0.050)
            return a * far * cos(q) + e.normal(0, 0.003), z + b * far * sin(q) + e.normal(0, 0.004)

        for size, count, tone in ((0.0075, 20, 0.62), (0.0034, 34, 0.85)):
            spots(r.k, f, under, size, MUD * tone, int(count * (1 - n / 9.5)), 300 + n + int(size * 1e5), 0.0016)


def litter(r):
    """What falls and is not swept: lime under the holes, tallow under the shelf, flies on the sill, and straw everywhere."""
    k, lime = r.k, vec(0.46, 0.40, 0.30)
    floor = place(0, 0.0, 0)
    spots(k, floor, lambda e: (6.32 + e.normal(0, 0.16), 17.165 - 0.05 * e.uniform()), 0.011, lime, 12, 11)
    spots(k, floor, lambda e: (e.uniform(0.9, 10.9), 16.055 + 0.03 * e.uniform()), 0.006, lime, 34, 12)
    spots(k, floor, lambda e: (e.uniform(1.0, 10.9), 17.145 - 0.03 * e.uniform()), 0.006, lime, 30, 13)
    spots(k, floor, lambda e: (e.uniform(9.95, 10.40), 17.05 - 0.10 * e.uniform()), 0.008, TALLOW * 0.50, 7, 14)
    w = r.w["west"].f
    a, b, lo, *_ = r.w["west"].gaps[0]
    sill = w.on(a, lo + 0.003, -0.10)
    spots(k, sill, lambda e: (e.uniform(0.20, 0.66), e.uniform(-0.20, 0.06)), 0.0042, vec(0.030, 0.028, 0.032), 8, 15, 0.0015)
    spots(k, sill, lambda e: (0.17 + e.normal(0, 0.06), -0.05 + e.normal(0, 0.05)), 0.008, GREEN * 0.8, 7, 16)
    rnd = np.random.default_rng(18)
    for _ in range(46):
        u, v, q, s = rnd.uniform(0.95, 10.95), 16.6 + rnd.choice((-1, 1)) * rnd.uniform(0.28, 0.54), rnd.uniform(0, pi), rnd.uniform(0.015, 0.050)
        k.pole(HOUSE.at(u - s * cos(q), 0.002, v - s * sin(q)), HOUSE.at(u + s * cos(q), 0.003 + 0.004 * rnd.uniform(), v + s * sin(q)), 0.0013, STRAW * rnd.uniform(0.7, 1.5), k.straw, 3, 0.8, ends=False)


def hung_basket(k, p):
    """Woven, on a rope from the beam, with what nobody put away: dried apples."""
    r = k.r
    f = place(0, 0, 0)
    f.o = p - UP * 0.42
    weave_basket(k, f, 0.105, 0.125, 26, 24, 0.0026)
    for s in (-1, 1):
        k.pole(f.at(s * 0.100, 0.120, 0.0), f.at(0, 0.290, 0), 0.0036, HEMP * 0.8, k.rope_batch, 5, 1.0, ends=False)
        k.pole(f.at(0, 0.120, s * 0.088), f.at(0, 0.290, 0), 0.0036, HEMP * 0.8, k.rope_batch, 5, 1.0, ends=False)
    k.pole(f.at(0, 0.285, 0), p + UP * 0.02, 0.0042, HEMP * 0.8, k.rope_batch, 5, 1.0, ends=False)
    for j in range(13):
        q, far = j * 2.4, 0.082 * (j / 13) ** 0.5
        g = f.on(far * cos(q), 0.105 + 0.018 * (1 - far / 0.08) + r.uniform(0, 0.008), far * sin(q) * 0.88, pitch=r.uniform(-25, 25), roll=r.uniform(-25, 25))
        k.tint(k.clay, vec(0.360, 0.185, 0.075) * r.uniform(0.7, 1.25), 0.08)
        k.lathe(k.clay, g, [(0.008, 0.008), (0.018, 0.0), (0.026, 0.004), (0.027, 0.010), (0.018, 0.013), (0.008, 0.008)], 9)


def who_waits(r):
    """What people have put down along the walls, and what belongs to the house."""
    k, rnd = r.k, r.r
    front, end = r.w["front"], r.w["end"]
    # In the corner by the orange door: the broom, a pail with its rag, and the pots that are clean.
    broom(k, HOUSE.at(1.95, 0.0, 16.17), HOUSE.at(1.75, 1.42, 16.035))
    for y in np.arange(0.40, 1.45, 0.12):
        shade(front.f, front.at(1.95 - 0.20 * y / 1.42), y, 0.11, 0.022)
    g = place(1.14, 0, 16.20, 24)
    pail(k, g, 0.135, 0.235, WORN * 0.62, full=vec(0.085, 0.075, 0.060))
    round_it(k, g, 0.154, 0.249, drape.over(31, 0.20, 0.16, 0.07, gather=0.82, edge=0.008, rows=22, across=22, thick=0.008, bend=0.04, askew=0.35), vec(0.36, 0.31, 0.235))
    g = place(1.455, 0.0, 16.150, 205)
    touch(g, 0.16)
    jug(k, g, 1.15, vec(0.165, 0.085, 0.036), vec(0.300, 0.190, 0.110))
    # Before the white door those who sleep nine to a room have left their shoes, on a board if there was space.
    x0, x1 = end.at(7.20), end.at(6.00)
    shoes = end.f
    k.beam(shoes.at(x0, 0.045, 0.15), shoes.at(x1, 0.045, 0.15), 0.25, 0.026, BOARDS * 0.50, chip=0.008, cut=0.3)
    for x in (x0 + 0.12, x1 - 0.12):
        k.beam(shoes.at(x, 0.016, 0.03), shoes.at(x, 0.016, 0.27), 0.045, 0.032, BOARDS * 0.4, chip=0.004)
    boots(k, shoes.on(x0 + 0.15, 0.058, 0.150, turn=5), 1.05, vec(0.235, 0.140, 0.072), 0.95)
    pattens(k, shoes.on(x0 + 0.43, 0.058, 0.155, turn=-4), 1.0)
    boots(k, shoes.on(x0 + 0.71, 0.058, 0.155, turn=-6), 0.98, vec(0.072, 0.050, 0.037), 0.4, shaft=0.5)
    boots(k, shoes.on(x0 + 0.965, 0.058, 0.165, turn=12), 0.66, vec(0.29, 0.185, 0.095), 0.1, shaft=0.0, mud=0.9)
    # There was no space for the last, who was tired too.
    boots(k, end.f.on(x0 - 0.20, 0.004, 0.205, turn=-14), 1.02, vec(0.125, 0.100, 0.078), 1.2, mud=0.8, fallen=-1)
    # Pegs with what was wet, and one that nobody has asked for since the spring.
    a, b, y = end.at(8.10), end.at(6.06), 1.64
    a, b = min(a, b), max(a, b)
    k.oak.kind = 0
    k.beam(end.f.at(a, y, 0.014), end.f.at(b, y, 0.014), 0.028, 0.095, BOARDS * 0.62, chip=0.009, cut=0.12)
    k.oak.kind = None
    xs = [a + 0.10 + (b - a - 0.2) * j / 6 for j in range(7)]
    for j, x in enumerate(xs):
        if j != 5:
            k.pole(end.f.at(x, y - 0.004, 0.02), end.f.at(x, y + 0.030, 0.115), 0.0115, WORN * 0.75, n=7, thin=0.9)
        else:
            k.pole(end.f.at(x, y - 0.004, 0.02), end.f.at(x, y + 0.004, 0.042), 0.0112, WORN * 1.2, n=7, thin=1.0)
    rail = (-0.068, 0.030, 0.028)
    p = mantle(k, end.f.on(xs[0], y + 0.018, 0), drape.cloak(5, 1.08, 2.0, 0.34, 0.080, 0.004, rail, 34, 60, 0.05, 0.012, 0.0, 5), vec(0.190, 0.124, 0.076), vec(0.215, 0.155, 0.092), 3, mud=0.16)
    # Its loop, and the brass clasp at the neck.
    g = end.f.on(xs[0], y + 0.018, 0)
    loop = [g.at(0.030 * sin(q), -0.030 - 0.034 * cos(q), 0.058 + 0.020 * (1 - cos(q)) * 0.5) for q in np.linspace(pi * 0.12, pi * 1.88, 15)]
    tube(k.clay, loop, 0.0026, vec(0.10, 0.065, 0.040))
    row = p[max(1, round(0.07 * (len(p) - 1)))]
    hold = row[int(row[:, 2].argmax())]
    ball(k, k.clay, g.on(hold[0], hold[1] - 0.006, hold[2] + 0.002, pitch=80), 0.0125, vec(0.17, 0.110, 0.042), 14, 0.5)
    mantle(k, end.f.on(xs[3], y + 0.018, 0), drape.cloak(8, 0.90, 2.0, 0.50, 0.085, 0.004, rail, 30, 56, 0.08, 0.017, 0.0, 11), vec(0.088, 0.118, 0.160), vec(0.17, 0.17, 0.16), 11, mud=0.10, band=vec(0.42, 0.27, 0.075))
    hood(k, end.f.on(xs[2], y + 0.018, 0), rail, vec(0.235, 0.062, 0.044))
    hat(k, end.f.on(xs[4], y + 0.035, 0.085), vec(0.315, 0.225, 0.100))
    g = end.f.on(xs[6], y + 0.022, 0.082)
    coil = [g.at((0.108 + 0.008 * sin(1.7 * q)) * sin(q), -0.006 - (0.150 + 0.011 * cos(0.8 * q)) * (1 - cos(q)), 0.0115 * (q / (2 * pi) - 2)) for q in np.linspace(0, 2 * pi * 4, 97)]
    for p, q in zip(coil, coil[1:]):
        k.pole(p, q, 0.0072, HEMP * 0.72, k.rope_batch, 6, 1.0, ends=False, spread=0.04)
    # The ladder to the hatch hangs across the river.
    w = end.f
    a, b = end.at(3.86), end.at(1.42)
    a, b = min(a, b), max(a, b)
    y0, y1, z = 1.33, 1.64, 0.085
    k.oak.kind = 0
    for x in np.arange(a + 0.05, b, 0.10):
        for y in (y0 - 0.02, y1 - 0.02):
            shade(w, x, y, 0.060, 0.028)
    for y, tone in ((y0, 1.0), (y1, 0.9)):
        # A young ash was split down its middle for the two, and it had grown with a bend.
        rod(k, [w.at(a + (b - a) * t, y + 0.006 * t + 0.011 * sin(4.2 * t + 0.6) + 0.004 * sin(13 * t + 9 * y), z + 0.004 * sin(7 * t)) for t in np.linspace(0, 1, 23)], 0.0245, 0.0200, BOARDS * vec(0.86, 0.90, 0.93) * tone, 14, 0.055)
    for j in range(8):
        x = a + 0.17 + (b - a - 0.34) * j / 7 + 0.006 * sin(5 * j)
        t = (x - a) / (b - a)
        up = lambda y: y + 0.006 * t + 0.011 * sin(4.2 * t + 0.6) + 0.004 * sin(13 * t + 9 * y)
        lo, hi = up(y0), up(y1)
        # The rungs go through the rails, and a wedge in the end of each holds it.
        k.oak.kind = (6, 6, 0, 6, 3, 6, 6, 0)[j]
        rod(k, [w.at(x + 0.003 * sin(3 * j + 9 * e), e, z) for e in (lo - 0.032, lo, lo + 0.032, lo + 0.11, (lo + hi) / 2, hi - 0.11, hi - 0.032, hi, hi + 0.029)], 0.0148, 0.0138, BOARDS * vec(0.92, 0.92, 0.90) * rnd.uniform(0.72, 1.05), 10, 0.0)
    k.oak.kind = None
    for x in (a + 0.44, b - 0.42):
        k.plain(k.iron, w, (x - 0.019, x + 0.019), (y1 + 0.045, y1 + 0.165), (0.0, 0.0055), IRON * vec(3.4, 3.1, 2.9), skip="b")
        for h in (0.065, 0.145):
            ball(k, k.iron, w.on(x, y1 + h, 0.005, pitch=90), 0.0065, IRON * 2.2, 6, 0.6)
        # Out from the plate, down behind the rail, and up before it.
        hook = [(0.100, 0.004), (0.098, 0.016), (0.086, 0.030), (0.060, 0.041), (0.030, 0.048)] + [(0.002 - 0.0295 * sin(q), z - 0.0295 * cos(q)) for q in np.linspace(0, pi, 9)] + [(0.022, z + 0.032), (0.034, z + 0.039)]
        for (a_, b_), (c_, d_) in zip(hook, hook[1:]):
            k.pole(w.at(x, y1 + a_, b_), w.at(x, y1 + c_, d_), 0.0060, IRON * vec(3.2, 2.9, 2.7), k.iron, 8, 1.0, ends=False, spread=0.0)
    # Sheets for the wash in a basket under it.
    g = place(3.34, 0, 17.02, 15)
    linen(k, g, 0.158, 0.25)
    # Under the leak stands a pail, and nobody has asked for whom.
    g = place(LEAK[0] - 0.03, 0, LEAK[1] - 0.035, 65)
    pail(k, g, 0.118, 0.215, WORN * 0.50, full=vec(0.045, 0.050, 0.048))
    # Against fleas and other guests.
    herbs(k, HOUSE.at(5.88, r.high - 0.275, 16.22), vec(0.16, 0.175, 0.11))
    herbs(k, HOUSE.at(5.84, r.high - 0.275, 16.36), vec(0.20, 0.165, 0.10), 0.26)
    herbs(k, HOUSE.at(5.90, r.high - 0.275, 16.97), vec(0.14, 0.15, 0.085), 0.33)
    onions(k, HOUSE.at(3.84, r.high - 0.275, 16.15))
    onions(k, HOUSE.at(3.94, r.high - 0.275, 16.20), 8)
    hung_basket(k, HOUSE.at(8.32, r.high - 0.235, 17.05))
    tray(r, 7.80, 16.128, 2)
    chamber_pot(r, 3.33, 16.135)
    traveller(r, 5.27, 16.125)
    keys(r, 10.815, 1.56)
    saint(r, 9.16, 1.66)


def left_there(r):
    """By the head of the stair, where everybody comes past: the boat that a child pulled along the river and was called away from, the
    jack that one gets one's boots off with, and a mitten."""
    k, rnd = r.k, r.r
    f = place(9.86, 0.0, 16.150, 4)
    # Whittled from a piece of lime, as long as a hand and a half, and painted after the big one on the wall.
    long, high = 0.118, 0.052
    wide = lambda x: 0.040 * max(0.0, 1 - abs(x / long) ** 2.6) ** 0.8
    rim = lambda x: high * (0.74 + 0.42 * abs(x / long) ** 2.4)
    keel = lambda x: 0.016 * abs(x / long) ** 3
    places = np.linspace(-long, long, 19)
    ways = [(-1, 1.0), (-0.97, 0.72), (-0.80, 0.36), (-0.42, 0.08), (0.0, 0.0), (0.42, 0.08), (0.80, 0.36), (0.97, 0.72), (1, 1.0)]
    hull = [[f.at(x, keel(x) + (rim(x) - keel(x)) * y, e * wide(x)) for e, y in ways] for x in places]
    bark, red = vec(0.235, 0.150, 0.080), vec(0.260, 0.050, 0.034)
    k.tint(k.clay, vec(1, 1, 1), 0.0)
    marks = rnd.uniform(0.72, 1.12, (19, 9))
    skin(k.clay, hull, -UP, tones=np.array([[(red if j in (0, 1, 7, 8) else bark) * marks[i, j] for j in range(9)] for i in range(19)]))
    inner = [(-1, 1.0), (-0.80, 0.99), (-0.66, 0.55), (0.0, 0.42), (0.66, 0.55), (0.80, 0.99), (1, 1.0)]
    skin(k.clay, [[f.at(x * 0.95, rim(x) * y, e * wide(x)) for e, y in inner] for x in places], UP, tones=np.array([[bark * (1.25 if j in (0, 1, 5, 6) else 0.50 + 0.12 * ((i + j) % 2)) for j in range(7)] for i in range(19)]))
    # Its mast leans, for it has been round the corner too fast.
    mast = [f.at(0.006 + 0.026 * t, 0.020 + 0.205 * t, 0.018 * t) for t in np.linspace(0, 1, 5)]
    tube(k.clay, mast, np.linspace(0.0036, 0.0026, 5), ASH * BARE * 0.9, 7)
    yard = [mast[3] + f.z * 0.066 * e - UP * (0.004 + 0.010 * e) + f.x * 0.004 for e in np.linspace(-1, 1, 5)]
    tube(k.clay, yard, 0.0026, ASH * BARE * 0.8, 6)
    # A rag for a sail, with two stripes of what was left in the pot.
    rows = [[yard[2] + f.z * 0.062 * e * (1 - 0.10 * t) - UP * (0.010 * e * (1 - t) + 0.112 * t + 0.006 * abs(e) * t) - f.x * (0.030 * sin(pi * min(1.0, 0.15 + 0.85 * t)) * (1 - 0.5 * e * e) + 0.003 * sin(9 * e + 4 * t)) for e in np.linspace(-1, 1, 13)] for t in np.linspace(0, 1, 9)]
    look = np.array([[(vec(0.50, 0.44, 0.33) if j not in (3, 4, 8, 9) else vec(0.090, 0.135, 0.235)) * rnd.uniform(0.92, 1.04) for j in range(13)] for _ in range(9)])
    k.tint(k.linen, vec(1, 1, 1), 0.0)
    for side in (1, -1):
        skin(k.linen, [[q + f.x * side * 0.0009 for q in row] for row in rows], f.x * side, tones=look)
    for a, b in ((rows[-1][0], hull[14][0]), (rows[-1][-1], hull[14][-1]), (mast[4], hull[0][4] + UP * 0.040), (mast[4], hull[18][4] + UP * 0.040)):
        k.pole(a, b, 0.0009, HEMP * 0.8, k.rope_batch, 3, 1.0, ends=False, spread=0.0)
    touch(f, 0.20)
    # The string it is pulled by lies as it fell.
    bow = hull[0][4] + UP * 0.030
    line = [bow, *[HOUSE.at(9.74 - 0.52 * t, 0.0035 + 0.0016 * (i % 2), 16.145 + 0.052 * sin(7.5 * t + 0.4) + 0.040 * t) for i, t in enumerate(np.linspace(0.06, 1, 26))]]
    line += [HOUSE.at(9.205 + 0.034 * cos(q) * (1 - 0.03 * q), 0.0052, 16.215 + 0.030 * sin(q)) for q in np.linspace(-0.6, 9.5, 22)]
    tube(k.rope_batch, line, 0.0017, HEMP * 1.1, 4)
    # The jack: a board with a notch for the heel, and a cleat under it. Heels have made it pale.
    g = place(10.33, 0.0, 17.100, 97)
    shape = [(-0.050, -0.19), (0.050, -0.19), (0.054, 0.02), (0.060, 0.19), (0.040, 0.195), (0.027, 0.135), (0.0, 0.105), (-0.027, 0.135), (-0.040, 0.195), (-0.060, 0.19), (-0.054, 0.02)]
    up = lambda z: 0.014 + 0.052 * (z + 0.19) / 0.385
    k.oak.kind = 3
    k.tint(k.oak, BOARDS * 0.50, 0.0)
    for part in ((0, 1, 2, 10), (10, 2, 6), (2, 3, 4, 5, 6), (10, 6, 7, 8, 9)):
        q = [shape[j] for j in part]
        k.oak.face([g.at(x, up(z), z) for x, z in q], g.y, [(x, -z) for x, z in q], tones=[0.80 + 0.55 * exp(-((z - 0.06) / 0.09) ** 2) for x, z in q])
    for (x0, z0), (x1, z1) in zip(shape, shape[1:] + shape[:1]):
        out = g.way(-(z0 - z1), 0, -(x1 - x0))
        k.oak.face([g.at(x0, up(z0), z0), g.at(x1, up(z1), z1), g.at(x1, up(z1) - 0.014, z1), g.at(x0, up(z0) - 0.014, z0)], out if out @ (g.at((x0 + x1) / 2, 0, (z0 + z1) / 2) - g.at(0, 0, -0.02)) > 0 else -out, [(0, 0), (0, 0.1), (0.014, 0.1), (0.014, 0)], tones=[0.7] * 4)
    k.beam(g.at(-0.052, 0.022, 0.075), g.at(0.052, 0.022, 0.075), 0.032, 0.040, BOARDS * 0.50, chip=0.004)
    k.oak.kind = None
    touch(g, 0.24)
    # One mitten. The other went down the stair.
    g = place(9.05, 0.0, 17.085, -38)
    wool, cuff = vec(0.215, 0.070, 0.050), vec(0.42, 0.36, 0.26)
    for path in ([(0, -0.075, 0.034, 0.010), (0, -0.040, 0.036, 0.011), (0, -0.034, 0.033, 0.010), (0.002, 0.000, 0.041, 0.013), (0.004, 0.040, 0.044, 0.014), (0.006, 0.075, 0.040, 0.013), (0.008, 0.098, 0.026, 0.010), (0.008, 0.106, 0.004, 0.005)], [(0.026, 0.004, 0.012, 0.008), (0.050, 0.024, 0.016, 0.010), (0.064, 0.050, 0.014, 0.009), (0.068, 0.063, 0.003, 0.004)]):
        p = np.array(path)
        fine = np.linspace(0, len(p) - 1, 3 * len(p) - 2)
        p = np.stack([np.interp(fine, np.arange(len(p)), p[:, j]) for j in range(4)], 1)
        rows = [[g.at(x + a * cos(q), 0.001 + h * (1 + sin(q)) * (1 + 0.16 * sin(2 * q + 30 * z)), z + 0.1 * a * sin(2 * q)) for q in np.linspace(0, 2 * pi, 17)[:-1]] for x, z, a, h in p]
        k.tint(k.linen, vec(1, 1, 1), 0.0)
        skin(k.linen, rows, tones=np.array([[(cuff if z < -0.037 else wool) * (0.80 if (i + j) % 2 else 1.10) for j in range(16)] for i, (x, z, a, h) in enumerate(p)]))
    touch(g, 0.13)


def weave_basket(k, f, r_, high, n=26, rounds=23, thick=0.0042):
    """Withies: uprights, and round after round over and under them."""
    m = k.clay
    at = lambda q, t, out=0.0: f.at((r_ * (0.80 + 0.20 * t**0.7) + out) * cos(q), high * t, (r_ * (0.80 + 0.20 * t**0.7) + out) * sin(q) * 0.88)
    tone, hue = vec(0.225, 0.158, 0.090), k.r.uniform(0.78, 1.15, rounds)
    for i in range(rounds):
        y0, y1 = i / rounds, (i + 1) / rounds
        for j in range(n):
            a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
            bulge = thick * (1 if (i + j) % 2 else -1)
            k.tint(m, tone * 0.95 * hue[i], 0.03)
            mid = (a + b) / 2
            for e0, e1, o0, o1 in ((a, mid, 0.0, bulge), (mid, b, bulge, 0.0)):
                # A withy is round: it is lightest along its middle, and where it goes in under an upright it is dark.
                d0, d1 = (1.0 if o > 0 else 0.62 if o < 0 else 0.80 for o in (o0, o1))
                half, full = (y0 + y1) / 2, 0.0022 * thick / 0.0042
                for lo, hi, a0, a1, t0, t1 in ((y0, half, 0.0, full, 0.55, 1.12), (half, y1, full, 0.0, 1.12, 0.70)):
                    q = [at(e0, lo, o0 + a0), at(e1, lo, o1 + a0), at(e1, hi, o1 + a1), at(e0, hi, o0 + a1)]
                    up = 0.30 if lo == half else -0.30
                    m.face(q, f.way(cos(mid), up, sin(mid)), [(0, 0)] * 4, [unit(f.way(cos(e), up, sin(e) * 1.1)) for e in (e0, e1, e1, e0)], tones=[t0 * d0, t0 * d1, t1 * d1, t1 * d0])
    # One does not see through it, and its bottom is woven like the rest.
    k.tint(m, tone * 0.30, 0.0)
    skin(m, [[at(2 * pi * j / 14, t, -0.009) for j in range(14)] for t in (0.0, 0.94)])
    for i in range(5):
        for j in range(n):
            a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
            s0, s1 = 0.02 + 0.98 * i / 5, 0.02 + 0.98 * (i + 1) / 5
            on = lambda q, s: f.at(0.80 * r_ * s * cos(q), 0.003 - 0.004 * ((i + j) % 2) + 0.012 * (1 - s), 0.80 * r_ * s * sin(q) * 0.88)
            k.tint(m, tone * (0.92 if (i + j) % 2 else 0.80) * hue[i % rounds], 0.0)
            m.face([on(a, s0), on(b, s0), on(b, s1), on(a, s1)], -f.y, [(0, 0)] * 4, tones=[0.72, 0.72, 1.0, 1.0])
    for j in range(n * 2):
        a, b = pi * j / n, pi * (j + 1.6) / n
        k.pole(at(a, 1.0, 0.004) + UP * 0.002, at(b, 1.0, -0.002) + UP * 0.012, 0.0062, tone * 1.1, m, 5, 1.0, ends=False, spread=0.2)


def linen(k, f, r_, high):
    """A basket with the sheets for the wash."""
    weave_basket(k, f, r_, high)
    # What lies in it is crumpled, and hangs over the edge on the side where it was thrown in.
    ring = lambda s, y, rough, turn: [f.at(r_ * s * cos(q) * (1 + rough * sin(3 * q + turn)), y + 0.020 * sin(4 * q + turn) * (s > 0.1) + 0.014 * sin(7 * q + 2 * turn), r_ * 0.88 * s * sin(q) * (1 + rough * cos(2 * q + turn))) for q in np.linspace(0, 2 * pi, 19)[:-1]]
    k.tint(k.linen, vec(0.56, 0.50, 0.385), 0.03)
    skin(k.linen, [ring(0.95, high * 0.86, 0.02, 0.0), ring(0.86, high * 1.04, 0.05, 0.6), ring(0.62, high * 1.20, 0.09, 1.5), ring(0.34, high * 1.27, 0.12, 2.6), ring(0.06, high * 1.29, 0.0, 3.0)])
    round_it(k, f, r_ + 0.014, high + 0.016, drape.over(33, 0.26, 0.17, 0.12, gather=0.80, edge=0.010, rows=26, across=26, thick=0.009, bend=0.05, askew=-0.4), vec(0.50, 0.45, 0.35), turn=-125)
    k.drum(f, r_, (0, high))
    touch(f, r_ + 0.08)


MUD = vec(0.195, 0.145, 0.092)


def cloth(k, f, rows, colour, inside=None, fine=None, tone=None, creased=0.0):
    """What `drape` has worked out, seen from both sides. `colour` is that of the side that looks to where Z grows, `inside` of the
    other. `tone(s, t)` is the colour at a place across it and down it, if it has more than one."""
    m = k.linen
    p = drape.finer(rows, *(fine or rows.shape[:2]))
    if creased:
        # It was sat on, slept in and rained on, and has small creases that no net is fine enough for.
        long, wide = np.meshgrid(np.linspace(0, 1, p.shape[0]), np.linspace(0, 1, p.shape[1]), indexing="ij")
        q = np.stack([long.ravel() * 7, wide.ravel() * 11, np.full(long.size, 3.0)], 1)
        p = p + np.array((0, 0, 1)) * (creased * (noise(q, 71) + 0.6 * noise(q * 2.1, 72)) * np.minimum(1, long.ravel() * 6)).reshape(*long.shape, 1)
    n = np.cross(np.gradient(p, axis=1), np.gradient(p, axis=0))
    n *= (1 if n[..., 2].sum() > 0 else -1) / np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
    at = lambda p: [[f.at(*q) for q in row] for row in p]
    look = lambda c: np.array([[c if tone is None else tone(c, s, t) for s in np.linspace(-1, 1, p.shape[1])] for t in np.linspace(0, 1, p.shape[0])]) * np.ones(3)
    k.tint(m, vec(1, 1, 1), 0.0)
    skin(m, at(p + n * 0.0016), f.z, look(np.asarray(colour)))
    skin(m, at(p - n * 0.0016), -f.z, look(np.asarray(colour if inside is None else inside)))
    return p


def round_it(k, f, far, high, rows, colour, turn=0.0):
    """A cloth that hangs over the edge of something round, `far` from the middle of it."""
    a, out = rows[..., 0] / far + radians(turn), far + rows[..., 2]
    return cloth(k, f, np.stack([out * np.sin(a), high + rows[..., 1], out * np.cos(a)], -1), colour, None, (18, 18))


def pleated(seed, long, hem, folds, deep, top=0.055, out=0.080, rail=0.030, rows=22, across=62, thrown=0.0):
    """Heavy wool that hangs by the loop in its neck: narrow at the peg, and from there down in folds that go apart, of which some
    begin only on the way. `thrown` is how far its one side was pulled over the other."""
    r = np.random.default_rng(seed)
    s, t = np.linspace(-1, 1, across)[None], np.linspace(0, 1, rows)[:, None]
    way = s + 0.17 * np.sin(2.1 * pi * s + r.uniform(0, 6)) + 0.07 * np.sin(5.3 * s + r.uniform(0, 6)) + 0.060 * np.sin(2.6 * t + 2 * s + r.uniform(0, 6)) * t
    turn = pi * folds * way + r.uniform(0, 6)
    half = top + (hem - top) * t**0.62
    each = np.floor(turn / (2 * pi)).astype(int) % 64
    strong, late = r.uniform(0.40, 1.30, 64)[each], r.uniform(-0.25, 0.50, 64)[each]
    much = deep * strong * np.clip((t - late) * 2.2, 0.12, 1) * (0.55 + 0.45 * t)
    z = much * (0.5 + 0.5 * np.cos(turn)) ** 1.25 + 0.10 * much * np.cos(2 * turn + 4 * t)
    x = half * s - 0.42 * much * np.sin(turn) + thrown * t * (1 - s**2) + 0.010 * np.sin(4 * t + r.uniform(0, 6))
    # Its shoulders hang, for only the loop is held, and the hem goes up and down with the folds.
    y = -long * t - 0.13 * np.abs(s) ** 1.5 * (1 - t) ** 2 - 0.016 * t * np.cos(turn) - 0.03 * t * s * r.uniform(-1, 1)
    wall = np.where(-y < 0.075, rail, 0.0) + 0.012
    base = np.maximum(wall, out * (1 - t * 2.2) * (1 - 0.55 * s**2))
    return np.stack(np.broadcast_arrays(x, y, base + z), -1)


def mantle(k, f, rows, colour, inside, seed=0, mud=0.13, band=None):
    """Wool on a peg, held by the loop in its neck. It fell as it does (`drape.py`). `band` is the colour of what is woven on at its edges."""
    def tone(c, s, t):
        dirt = smooth((t - (1 - mud) + 0.09 * float(noise([(s * 5, 0.3, seed)], 5)[0]) + 0.05 * float(noise([(s * 17, t * 9, seed)], 6)[0])) / (mud * 0.7)) if mud else 0.0
        if c is inside:
            # One looks into the folds from below and from the side, and there it is the same wool, in its own shade.
            c = inside if abs(s) > 0.975 else colour * 0.80
        c = c * (1 + 0.10 * float(noise([(s * 4, t * 5, seed + 0.5)], 7)[0]))
        # It is darker where the nap is worn off by the knees and where hands took hold of it.
        return c + (MUD - c) * 0.70 * dirt

    p = cloth(k, f, rows, colour, inside, rows.shape[:2] if rows.shape[1] > 60 else (30, 50) if len(rows) > 30 else (18, 36), tone, 0.005)
    # The edge round the neck is turned in and sewn, and the loop sits in it.
    tube(k.linen, [f.at(*a) for a in p[0]], 0.0048, colour * 0.92, 7)
    # And so are its hem and its two edges: wool as thick as this shows how thick it is.
    wet = colour + (MUD - colour) * (0.70 if mud else 0.0)
    down = np.array([colour + (wet - colour) * smooth((t - 0.86) / 0.14) for t in np.linspace(0, 1, len(p))])
    for line, tone_ in ((p[-1], wet), (p[:, 0], down), (p[:, -1], down)):
        tube(k.linen, [f.at(*a) for a in line], 0.0024, np.asarray(tone_) * 0.95, 6)
    if band is not None:
        # Three stripes were woven in before its hem, and the warp is left as a fringe.
        out = np.cross(np.gradient(p, axis=1), np.gradient(p, axis=0))
        out /= np.maximum(np.linalg.norm(out, axis=2, keepdims=True), 1e-9)
        out *= np.sign(out[..., 2].sum())
        level = lambda q, t: q[int(t)] * (1 - t % 1) + q[min(len(q) - 1, int(t) + 1)] * (t % 1)
        rows_ = (len(p) - 1) * np.array((0.905, 0.920, 0.932, 0.958, 0.970, 0.985))
        for a, b, tone_ in zip(rows_[::2], rows_[1::2], (band * 0.8, band, band * 0.8)):
            for side in (1, -1):
                k.tint(k.linen, tone_, 0.03)
                skin(k.linen, [[f.at(*(q + side * 0.0024 * n)) for q, n in zip(level(p, t), level(out, t))] for t in (a, b)], f.z * side)
        r = np.random.default_rng(seed + 900)
        for i in np.linspace(0, p.shape[1] - 1.01, 92):
            a = p[-1, int(i)] * (1 - i % 1) + p[-1, int(i) + 1] * (i % 1)
            k.pole(f.at(*a), f.at(*(a + vec(r.uniform(-0.006, 0.006), -r.uniform(0.022, 0.034), r.uniform(-0.004, 0.006)))), 0.0022, (colour if r.uniform() < 0.6 else band * 0.7) * r.uniform(0.8, 1.1), k.clay, 3, 0.6, ends=False)
    return p


def hood(k, f, rail, colour):
    """A hood with its cape: the cape below, and over it the hood itself, which hangs empty."""
    mantle(k, f, pleated(7, 0.44, 0.155, 2.7, 0.060, rows=18, across=62), colour, vec(0.33, 0.27, 0.17), 7, mud=0.0)
    rows = []
    for t in np.linspace(0, 1, 21):
        wide = 0.030 + 0.056 * sin(pi * min(1.0, 0.1 + t * 0.95)) ** 0.9
        rows.append([f.at(wide * cos(q) * (1 + 0.05 * sin(7 * t + 2 * q)) + 0.014 * t, 0.004 - 0.235 * t - 0.022 * sin(q) * (1 - t), 0.118 + (0.018 + 0.040 * sin(pi * t) ** 0.7) * sin(q) * (1 + 0.24 * sin(3 * q + 5 * t) + 0.12 * sin(5 * q - 8 * t))) for q in np.linspace(0, 2 * pi, 31)[:-1]])
    k.tint(k.linen, colour * 1.08, 0.03)
    # One looks in where the face goes, with its edge rolled.
    hole = lambda i, j: ((i / 20 - 0.60) / 0.27) ** 2 + ((2 * pi * j / 30 - pi / 2 - 0.15) / 0.72) ** 2
    skin(k.linen, rows, tones=np.array([[vec(1, 1, 1) * min(1.0, 0.26 + 0.50 * hole(i, j) ** 2) for j in range(30)] for i in range(21)]))
    at = lambda i, j: rows[int(i)][int(j)] + (rows[min(20, int(i) + 1)][int(j)] - rows[int(i)][int(j)]) * (i % 1) + (rows[int(i)][(int(j) + 1) % 30] - rows[int(i)][int(j)]) * (j % 1) + f.z * 0.002
    rim = [at(20 * (0.60 + 0.26 * sin(q)), 30 / (2 * pi) * (pi / 2 + 0.15 + 0.69 * cos(q))) for q in np.linspace(0, 2 * pi, 25)]
    for p, q in zip(rim, rim[1:]):
        k.pole(p, q, 0.0052, colour * 1.25, k.linen, 6, 1.0, ends=False, spread=0.0)
    # Its tail, long as the fashion was when it was made.
    way = [f.at(0.018, -0.205, 0.122), f.at(0.030, -0.26, 0.132), f.at(0.026, -0.33, 0.134), f.at(0.040, -0.41, 0.128), f.at(0.036, -0.50, 0.118)]
    for j, (p, q) in enumerate(zip(way, way[1:])):
        k.pole(p, q, 0.017 - 0.003 * j, colour * 0.95, k.linen, 7, 0.82, ends=j == 3)


def over_line(k, line, x, y, rows, colour, seed, fringe=0):
    """A cloth over the line, `x` along it, where that hangs so far from the origin."""
    r = np.random.default_rng(700 + seed)
    tone = lambda c, s, t: c * (1 + 0.14 * float(noise([(s * 3, t * 4, seed)], 3)[0])) * (0.80 if fringe and (0.045 < t < 0.06 or 0.94 < t < 0.955) else 1.0)
    f = line.on(x, y, 0)
    p = cloth(k, f, rows, colour, None, (20, 20), tone)
    for side in (0, -1):
        for j in range(fringe):
            i = (j + 0.5) / fringe * (p.shape[1] - 1)
            a = p[side, int(i)] + (p[side, int(i) + 1] - p[side, int(i)]) * (i % 1)
            way, long = vec(r.uniform(-0.25, 0.25), -1, r.uniform(-0.1, 0.2)), r.uniform(0.024, 0.036)
            k.pole(f.at(*(a + vec(0, 0.004, 0))), f.at(*(a + way * long * 0.5)), 0.0030, colour * r.uniform(0.8, 1.2), k.clay, 3, 1.1, ends=False)
            k.pole(f.at(*(a + way * long * 0.5)), f.at(*(a + way * long)), 0.0033, colour * r.uniform(0.8, 1.2), k.clay, 3, 0.5, ends=False)


def hat(k, f, colour):
    """A hat of plaited straw, as they have in the hay, round in the crown and with a brim that the rain has had. It hangs by its crown."""
    g = f.on(0, -0.02, -0.005, pitch=64, roll=7)
    k.tint(k.clay, colour, 0.0)
    n = 36
    ring = lambda a, y, droop=0.0: [g.at(a * cos(q), y + droop * (sin(2 * q + 0.6) + 0.4 * sin(5 * q)), a * 1.06 * sin(q)) for q in np.linspace(0, 2 * pi, n + 1)]
    out = 1 if g.y @ f.z > 0 else -1
    shape = np.array([(0.146, -0.004, 0.014), (0.149, 0.000, 0.014), (0.140, 0.003, 0.012), (0.115, 0.006, 0.007), (0.094, 0.009, 0.003), (0.086, 0.018, 0.0), (0.085, 0.036, 0.0), (0.083, 0.054, 0.002), (0.076, 0.072, 0.003), (0.063, 0.086, 0.004), (0.044, 0.095, 0.004), (0.022, 0.100, 0.002), (0.001, 0.101, 0.0)])
    at = np.linspace(0, len(shape) - 1, 31)
    shape = np.stack([np.interp(at, np.arange(len(shape)), shape[:, j]) for j in range(3)], 1)
    rows = [ring(a + 0.0012 * (i % 2), y * out, d) for i, (a, y, d) in enumerate(shape)]
    # The plait goes round and round, and each of its bundles takes the light in its turn. A strip of linen is tied about the crown.
    look = [[(vec(0.120, 0.045, 0.036) / colour if 11.5 < i < 14.5 else vec(1, 1, 1) * (0.78 if i % 2 else 1.10) * (0.90 + 0.20 * ((j + 2 * (i // 2)) % 2))) * (0.62 if 9 < i < 12 else 1.0) for j in range(n + 1)] for i in range(len(rows))]
    skin(k.clay, rows, g.y * out, tones=np.array(look))
    k.tint(k.clay, colour * 0.55, 0.0)
    skin(k.clay, [ring(0.148, -0.004 * out, 0.014), ring(0.115, 0.000, 0.007), ring(0.083, 0.004 * out)], -g.y * out)


def boards_by_the_doors(r):
    """Who cannot read sees by the board what is behind the door: an orange over a bed, a flower over a bed, and five in one bed."""
    k = r.k
    for key, side, u, lean in (("orange", "front", 3.47, 1.5), ("lilac", "front", 7.78, -2.2), ("white", "end", 4.00, 0.9)):
        w = r.w[side]
        f = w.f.on(w.at(u), 1.56, 0.010, roll=lean, pitch=-2.0)
        s = 0.137
        for j in range(2):
            a, b = (-s, 0.022) if j == 0 else (0.024, s)
            k.plain(k.oak, f, (a, b), (-s + 0.002 * j, s - 0.003 * j), (-0.008, 0.0115), TIMBER * (0.8 + 0.1 * j), skip="b", grain=1)
        painting(k, f, key, (-s + 0.001, s - 0.001), (-s + 0.003, s - 0.004), 0.0122, 5)
        # It hangs by a cord on a nail, and a second nail keeps it from swinging.
        nail = f.at(0, s + 0.075, -0.004)
        for e in (-1, 1):
            k.pole(f.at(e * 0.098, s - 0.016, 0.014), nail + f.z * 0.010, 0.0021, HEMP * 0.9, k.rope_batch, 5, 1.0, ends=False)
            ball(k, k.rope_batch, f.on(e * 0.098, s - 0.016, 0.011, pitch=90), 0.0062, HEMP, 6, 0.6)
        k.pole(nail - f.z * 0.004, nail + f.z * 0.020, 0.0034, IRON * 1.8, k.iron, 6, 1.0)


def cracks(r):
    """Where the house has moved, the lime opened: from a post, from the corner of a door, and from where somebody drove in a nail."""
    lines = dict(front=[((10.50, 1.95), (10.20, 1.78), (9.93, 1.80)), ((8.42, 1.35), (8.62, 1.52), (8.78, 1.83)), ((7.52, 2.08), (7.70, 1.90), (7.98, 1.84)), ((3.20, 2.06), (3.36, 2.00), (3.52, 2.15)), ((3.74, 1.70), (4.10, 1.60), (4.36, 1.72), (4.70, 1.70)), ((5.78, 1.20), (5.60, 1.36), (5.52, 1.66)), ((2.05, 2.08), (1.90, 1.88), (1.66, 1.82))],
                 end=[((10.50, 2.10), (10.24, 1.90), (10.02, 1.94)), ((8.42, 1.80), (8.66, 1.60), (8.74, 1.38)), ((9.62, 2.18), (9.55, 1.90), (9.40, 1.62), (9.44, 1.38)), ((5.42, 2.06), (5.60, 1.90), (5.78, 1.93)), ((4.06, 2.10), (3.92, 1.96), (3.74, 1.98)), ((3.52, 1.16), (3.20, 1.22), (2.92, 1.12)), ((1.62, 1.90), (1.90, 2.02), (2.30, 1.97), (2.52, 2.10))])
    for side, them in lines.items():
        for j, points in enumerate(them):
            hairline(r, side, points, 0.0021 if j % 3 == 0 else 0.0014, 10 * len(side) + j)
            if j % 2 == 0:
                # Another goes off from it.
                (a, b), (c, d) = points[1], points[-1]
                hairline(r, side, [(a, b), (a + (c - a) * 0.5 + 0.03, b + 0.13 * (-1) ** (j // 2)), (a + (c - a) * 0.7, b + 0.24 * (-1) ** (j // 2))], 0.0012, 10 * len(side) + j + 50)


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
    x, y = r.w["end"].at(5.60), 1.50
    for j in range(13):
        a = x - 0.018 * j - 0.022 * (j // 5)
        if j % 5 == 4:
            stroke(k, w.f, [(a + 0.085, y + 0.010), (a + 0.045, y + 0.026), (a + 0.004, y + 0.046)], 0.006, coal, 0.0056)
        else:
            stroke(k, w.f, [(a, y), (a + 0.002, y + 0.028), (a + rnd.uniform(-0.004, 0.004), y + 0.056)], 0.006, coal * rnd.uniform(0.9, 1.6), 0.0052)


def sky_over_the_boats(r):
    """Whoever painted the boats stood on a stool and gave them a sun with a face, and gulls."""
    k, rnd, w = r.k, r.r, r.w["front"]
    gold, red, grey = vec(0.315, 0.215, 0.100), vec(0.255, 0.120, 0.080), vec(0.190, 0.190, 0.178)
    x, y, size = w.at(10.02), 1.70, 0.078
    places = np.linspace(-0.97, 0.97, 13)
    # Not quite round, for it was done in two goes from the left and the right.
    brushed(k, w.f, [(x + size * c, y + size * (1.03 - 0.05 * c) * (1 - c * c) ** 0.5) for c in places], [(x + size * c, y - size * (0.94 + 0.07 * c) * (1 - c * c) ** 0.5) for c in places], gold, 0.0040, 0.07)
    for j in range(16):
        q = 2 * pi * j / 16 + rnd.uniform(-0.09, 0.09)
        a, b = size * rnd.uniform(1.10, 1.22), size * (1.85 if j % 2 else 1.50) * rnd.uniform(0.90, 1.12)
        bend = 0.07 * (j % 2)
        stroke(k, w.f, [(x + d * cos(q + bend * sin(pi * t * 2)), y + d * sin(q + bend * sin(pi * t * 2))) for t, d in zip(np.linspace(0, 1, 7), np.linspace(a, b, 7))], 0.0115, gold * 0.92 if j % 2 else red, 0.0042)
    # A long face with heavy lids, such as the sun has in the almanacs.
    at = lambda a, b: (x + size * a, y + size * b)
    for line, wide in ((((-0.60, 0.22), (-0.42, 0.36), (-0.14, 0.27), (-0.06, 0.02), (-0.10, -0.20)), 0.0042), (((0.12, 0.27), (0.40, 0.36), (0.60, 0.21)), 0.0042), (((-0.54, 0.09), (-0.36, 0.17), (-0.18, 0.08)), 0.0034), (((0.18, 0.08), (0.37, 0.17), (0.55, 0.08)), 0.0034),
                       (((-0.52, 0.07), (-0.36, 0.01), (-0.20, 0.07)), 0.0030), (((0.20, 0.07), (0.37, 0.01), (0.53, 0.07)), 0.0030), (((-0.36, 0.14), (-0.35, 0.05)), 0.0060), (((0.37, 0.14), (0.38, 0.05)), 0.0060),
                       (((-0.10, -0.20), (-0.02, -0.25), (0.09, -0.21)), 0.0040), (((-0.24, -0.47), (-0.02, -0.44), (0.22, -0.47)), 0.0052), (((-0.13, -0.57), (0.0, -0.59), (0.12, -0.57)), 0.0036)):
        stroke(k, w.f, [at(*p) for p in line], wide, red * 0.50, 0.0052)
    for u, h, s_, tip in ((9.66, 1.86, 0.062, 0.1), (9.50, 1.70, 0.050, -0.1), (9.12, 1.90, 0.045, 0.2), (8.98, 1.73, 0.038, 0.0), (10.34, 1.52, 0.055, -0.2)):
        x = w.at(u)
        for e in (-1, 1):
            wing = [(x + e * s_ * t, h + s_ * (0.62 * sin(pi * min(1.0, t * 1.15)) * (1 - 0.35 * t) + tip * e * t)) for t in np.linspace(0, 1, 8)]
            stroke(k, w.f, wing, 0.0105 * s_ / 0.05, grey * rnd.uniform(0.85, 1.2), 0.0042)


def make(r):
    k = r.k
    TOUCHES.clear()
    planks(r)
    under_the_roof(r)
    for side in r.w:
        r.hem(side)
    r.murals = {side: Mural(r, side) for side in r.w}
    bare = dict(front=[(0.36, 0.82, 1.50, 1.83)], end=[(4.52, 4.94, 0.30, 0.58)], west=[], east=[])
    for side in r.w:
        daub(r, side, bare[side])
        for a, b, c, d in bare[side]:
            fallen(r, side, (a, b), (c, d))
            # What came down since somebody swept lies under it.
            z = 0.05 if side == "front" else -0.05
            spots(k, place(*[r.w[side].f.at((a + b) / 2, 0, 0)[0], 0, r.w[side].f.at(0, 0, 0)[2]]), lambda e, z=z: (e.normal(0, 0.13), z * (0.4 + 1.6 * e.uniform())), 0.0062, LIMED * 0.62, 26, 31 + len(side))
    timbers(r)
    doorways(r)
    r.windows()
    for u, (strong, always) in LANTERNS.items():
        horn_lantern(r, r.w["front"].f, r.w["front"].at(u), r.high - 0.175, strong, 1.0 if u > 2 else 0.82, always=always)
    boards_by_the_doors(r)
    cracks(r)
    marks(r)
    sky_over_the_boats(r)
    mat(r, (3.05, 8.75), 16.245, 0.525)
    by_the_window(r)
    shutters(r)
    who_waits(r)
    left_there(r)
    candles(r)
    footprints(r)
    litter(r)
    v0, v1, top = *r.spec.v, r.high
    for u, v, a, b in ((8.43, v0, 0.30, 0.16), (5.77, v1, -0.26, -0.15), (1.63, v1, 0.24, -0.13), (10.70, v1, 0.22, -0.14), (3.52, v0, -0.24, 0.16)):
        cobweb(k, HOUSE.at(u, top - 0.01, v), HOUSE.x * a, HOUSE.z * b - UP * 0.10, int(100 * u))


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
