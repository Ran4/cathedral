"""The orange room of the Hungry Ox, for one or two who can pay a little.

He who painted the red room had heard from a boatman of a tree with golden fruit, and he let it grow up behind the bed and out over
the boards of the ceiling. He had never seen an orange: they hang two by two, like cherries, and the ox of the house has got one on
each horn. Somebody has put a pip in a pot on the sill since then, and it has come up.

A dyer's traveller was the last to sleep here, and paid in part with yarn. The skeins hang on a line to dry, the tub under them is red, the water
in the basin is orange, and so is the hand on the wall by the door.

The pictures are made by `paint_orange.py`. All that has no large picture of its own lies in squares of one of them, for a room may have few meshes.
"""
from math import atan2, ceil, cos, hypot, pi, sin

import numpy as np
import pictures
from loft import clogs, flame, shelf
from room import cloak  # noqa: F401
from shell import *  # noqa: F403
from shell import BLACK, BLUE, BOARDS, BONE, CLAY, GOLD, HEMP, HOUSE, IRON, LAP, LIMED, OCHRE, RED, SOOT, TIMBER, UP, WINE, WORN, noise, on_lime, on_oak, place, plan, unit, vec
from works import Marked

# --- The pictures --------------------------------------------------------------------------------------------------
pictures.add("orwalls", 1.0)
pictures.add("orprops", 1.0)
pictures.add("orwood", 1.6)
LEFT, FREE = pictures.KINDS.pop("orwalls"), pictures.KINDS.pop("orprops")
for name_ in ("orwalls", "orprops", "orwood"):
    del pictures.TILES[name_]
del pictures.KINDS["orwood"]
# The wood in here is seen from close by, and has a picture with a finer grain than the one of the houses. It gives back as much.
pictures.KINDS["oak"], pictures.TILES["oak"] = ("orwood", (0.92, 1.01, 1.17)), 1.6
# Each square of `props`: where it lies, how large it is, and how many metres its picture covers.
SQUARES = dict(
    clay=(0, 0, 128, None), wax=(0, 0, 128, None), straw=(0, 0, 128, None), rope=(128, 0, 128, 0.035), crust=(0, 128, 128, 0.12), leafy=(128, 128, 128, 0.06), linen=(256, 0, 256, 0.16), wool=(512, 0, 256, 0.20),
    cloth=(512, 0, 256, 0.20), yarn=(768, 0, 256, 0.062), hay=(0, 256, 256, 0.26), rush=(256, 256, 256, 0.30), hide=(512, 256, 256, 0.20), earthen=(768, 256, 256, 0.24), iron=(0, 512, 256, 0.16),
    wicker=(256, 512, 256, 0.20), sacking=(512, 512, 256, 0.13), coat=(768, 512, 256, 0.42))
TWICE = np.full(3, 2.0)  # The squares give back half.
for name_, (*_, metres) in SQUARES.items():
    by = {"wax": TWICE * 0.8, "rope": TWICE * pictures.LINEN, "cloth": TWICE * pictures.CANVAS, "iron": TWICE * (0.030, 0.0225, 0.0165)}.get(name_, TWICE)
    pictures.KINDS[name_], pictures.TILES[name_] = ("orprops", by), metres or 1.0
# The sides of the window and the door have the wash of the walls. So the room needs no mesh for other plaster.
for name_, mesh in (("plaster", "orwalls"), ("figure", "orprops")):
    pictures.KINDS[name_], pictures.TILES[name_] = (mesh, (1.0, 1.0, 1.0)), 1.0

M = 2.24  # A length of the painted wall, and its height.
ORANGE, MADDER, WELD, WOAD, MOSS, WALNUT, FLEECE = vec(0.66, 0.19, 0.018), vec(0.36, 0.045, 0.022), vec(0.66, 0.44, 0.055), vec(0.050, 0.10, 0.20), vec(0.125, 0.18, 0.050), vec(0.13, 0.065, 0.032), vec(0.62, 0.53, 0.38)
SHEET, CANVAS = vec(0.60, 0.545, 0.43), vec(0.43, 0.345, 0.215)
# What the last guest's wood is like, and the house's.
PINE, DARK = WORN * 1.15, WORN * 0.55


class Square(Marked):
    """A material that has one square of the picture. The square repeats within itself, so that any piece not larger than half of it can lie anywhere."""

    def __init__(self, tile, kit, spot):
        super().__init__(tile, kit)
        self.spot = spot

    def face(self, points, normal, uv, normals=None, tones=None):
        x, y, size, metres = self.spot
        had = len(self.p)
        tile, self.tile, shift, self.shift = self.tile, 1.0, self.shift, np.zeros(2)
        if metres is None:
            q = np.full((len(points), 2), 64.0)
        else:
            period = size * 160 / 256
            q = shift + np.asarray(uv, float) / tile
            q = q - np.floor(q.min(0))
            low = q.min(0)
            long = np.maximum(q.max(0) - low, 1e-9)
            most = (size * 0.96 - period) / period
            q = low + (q - low) * np.minimum(1.0, most / long)
            q = size * 0.02 + q * period
        super().face(points, normal, (q + (x, y)) / 1024, normals, tones)
        self.tile, self.shift = tile, shift
        return had


class Grain(Marked):
    """Wood: its picture is twice as long as it is broad."""

    def face(self, points, normal, uv, normals=None, tones=None):
        super().face(points, normal, np.asarray(uv, float) * (2.0, 1.0), normals, tones)


class Exact(Marked):
    """A material whose places in the picture are given as they are."""

    def face(self, points, normal, uv, normals=None, tones=None):
        tile, self.tile, shift, self.shift = self.tile, 1.0, self.shift, np.zeros(2)
        super().face(points, normal, uv, normals, tones)
        self.tile, self.shift = tile, shift


class Painted(Exact):
    """The walls. What comes from the shell, with metres for its places, gets a piece of the plain wash over the frieze; `drawn` has places of its own."""

    def drawn(self, *a, **more):
        super().face(*a, **more)

    def face(self, points, normal, uv, normals=None, tones=None):
        q = np.asarray(uv, float)
        low, long = q.min(0), np.maximum(np.ptp(q, 0), 1e-6)
        q = (q - low) * np.minimum(1.0, np.array([1.0, 0.72]) / long)
        x = 0.1 + (abs(low[0]) * 7.3 + abs(low[1]) * 3.1) % 1.0
        super().face(points, normal, np.stack([(x + q[:, 0]) / M / 2, (0.16 + q[:, 1]) / M], 1), normals, tones)


def squares(k):
    for name, spot in SQUARES.items():
        k.batches[name] = Square(pictures.TILES[name], k, spot)
    k.batches["plaster"], k.batches["figure"] = Painted(1.0, k), Exact(1.0, k)
    k.batches["oak"] = Grain(1.6, k)


# --- Soft things ---------------------------------------------------------------------------------------------------
smooth = lambda t: np.clip(t, 0, 1) ** 2 * (3 - 2 * np.clip(t, 0, 1))
rough = lambda x, y, seed: float(noise([(x, y, 0.37)], seed)[0])


def surface(m, p, ref, colour, uv, tones=None, both=0.0, close=False, centre=None, spine=None):
    """A skin over rows of points. It is smooth, and looks to the side of `ref` at its middle. `colour(i, j)` is the brush of a piece. With `both`
    it has a back as well, so far behind."""
    p = np.asarray(p, float)
    a, b = np.gradient(p, axis=0), np.gradient(p, axis=1)
    if close:
        b = (np.roll(p[:, :-1], -1, 1) - np.roll(p[:, :-1], 1, 1))
        b = np.concatenate([b, b[:, :1]], 1)
    n = np.cross(a, b)
    n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-12)
    way = 0 if ref is None else (n * (p - np.asarray(ref, float) if close else np.asarray(ref, float))).sum(2)
    if spine is not None:
        way = (n * (p - np.asarray(spine, float)[:, None])).sum(2)
    if centre is not None:
        way = (n * (p - np.asarray(centre, float))).sum(2)
    if way.mean() < 0:
        n = -n
    flat = colour if callable(colour) else (lambda i, j: colour)
    for i in range(p.shape[0] - 1):
        for j in range(p.shape[1] - 1):
            at = ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))
            m.brush = np.asarray(flat(i, j), float)
            # A piece that is bent goes in two flat halves, along the line that stands out.
            e = [p[q] for q in at]
            bent = abs((e[2] - e[0]) @ unit(np.cross(e[1] - e[0], e[3] - e[0]))) > 0.0015 if min(np.linalg.norm(e[1] - e[0]), np.linalg.norm(e[3] - e[0])) > 1e-5 else False
            if bent:
                out = (n[at[0]] + n[at[1]] + n[at[2]] + n[at[3]])
                over = ((e[0] + e[2]) - (e[1] + e[3])) @ out > 0
                them = ((at[0], at[1], at[2]), (at[0], at[2], at[3])) if over else ((at[0], at[1], at[3]), (at[1], at[2], at[3]))
            else:
                them = (at,)
            for one in them:
                t = None if tones is None else [tones[q] for q in one]
                way = sum(n[q] for q in one)
                m.face([p[q] for q in one], way, [uv[q] for q in one], [n[q] for q in one], t)
                if both:
                    m.face([p[q] - n[q] * both for q in one], -way, [uv[q] for q in one], [-n[q] for q in one], t)
    if both >= 0.004 and not close:
        # The edge of the cloth, which has a thickness.
        a, b = p.shape[0] - 1, p.shape[1] - 1
        rims = [[(i, 0) for i in range(a + 1)], [(i, b) for i in range(a + 1)], [(0, j) for j in range(b + 1)], [(a, j) for j in range(b + 1)]]
        for k, rim in enumerate(rims):
            for q, r in zip(rim, rim[1:]):
                inner = (q[0], 1) if k == 0 else (q[0], b - 1) if k == 1 else (1, q[1]) if k == 2 else (a - 1, q[1])
                away = p[q] - p[inner]
                m.brush = np.asarray(flat(min(q[0], a - 1), min(q[1], b - 1)), float) * 0.92
                m.face([p[q], p[r], p[r] - n[r] * both, p[q] - n[q] * both], away, [uv[q], uv[r], uv[r] + 0.01, uv[q] + 0.01], tones=None if tones is None else [tones[q], tones[r], tones[r], tones[q]])


def grid(us, vs):
    return np.stack(np.meshgrid(us, vs, indexing="ij"), -1)


def tube(m, path, r, colour, n=6, flat=1.0, spin=0.0, tones=None, ends=True):
    """Something long and round along a path. `r` is its radius, or one for each point."""
    path = np.asarray(path, float)
    r = np.broadcast_to(np.asarray(r, float), len(path))
    way = np.gradient(path, axis=0)
    way /= np.maximum(np.linalg.norm(way, axis=1, keepdims=True), 1e-12)
    x = unit(np.cross(way[0], UP if abs(way[0][1]) < 0.9 else vec(1, 0, 0)))
    run, rows, uv = 0.0, [], []
    for k, (q, d) in enumerate(zip(path, way)):
        x = unit(x - d * (x @ d))
        y = np.cross(d, x)
        run += np.linalg.norm(path[k] - path[k - 1]) if k else 0.0
        a = [2 * pi * j / n + spin for j in range(n + 1)]
        rows.append([q + (x * cos(t) + y * sin(t) * flat) * r[k] for t in a])
        uv.append([(2 * pi * r.max() * j / n, -run) for j in range(n + 1)])
    p, uv = np.array(rows), np.array(uv)
    brush = np.asarray(colour, float)
    for i in range(len(path) - 1):
        for j in range(n):
            at = ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))
            out = [p[e] - path[e[0]] for e in at]
            m.brush = brush if tones is None else brush * tones[i]
            m.face([p[e] for e in at], sum(out), [uv[e] for e in at], out)
    if ends:
        for e, d in ((0, -way[0]), (-1, way[-1])):
            if r[e] > 1e-3:
                m.brush = brush * 0.8
                m.face(p[e][:n], d, uv[e][:n])


def lump(k, m, f, rings, colour, n=14, much=0.05, seed=1, uv=1.0, spread=0.0, tone=None, level=False):
    """Something round that is not quite round: rings of (radius, height) as for `lathe`."""
    p, q, run = [], [], 0.0
    for i, (r, y) in enumerate(rings):
        if i:
            run += hypot(r - rings[i - 1][0], y - rings[i - 1][1])
        row = []
        for j in range(n + 1):
            a = 2 * pi * j / n
            s = r * (1 + much * rough(cos(a) * 1.6 + seed, sin(a) * 1.6 + y * 5, seed) + 0.5 * much * rough(cos(a) * 4, sin(a) * 4 + y * 11, seed + 3))
            row.append(f.at(s * cos(a), y, s * sin(a)))
        p.append(row)
        q.append([(f.x @ (e - f.o), -(f.z @ (e - f.o)) - y) for e in row] if level else [(2 * pi * max(e[0] for e in rings) * j / n * uv, -run) for j in range(n + 1)])
    middle = f.at(0, np.mean([y for _, y in rings]), 0)
    c = np.asarray(colour, float) * (1 + k.r.uniform(-spread, spread))
    m.shift = k.r.uniform(0, 1, 2)
    tones = None if tone is None else np.array([[tone(y / max(rings[-1][1], 1e-6))] * (n + 1) for _, y in rings])
    surface(m, p, middle, c, np.array(q), tones, close=True)


def turned(k, m, f, rings, colour, n=14, spread=0.05):
    """Thrown or turned work, smooth, from the outside in."""
    k.tint(m, colour, spread)
    k.lathe(m, f, rings, n)


def along(f):
    """The frame in which what lies along X of `f` stands up, so that its grain runs along it: give (y, x, -z)."""
    g = f.on()
    g.x, g.y, g.z = f.y, f.x, -f.z
    return g


def plank(k, f, x, y, z, colour, chip=0.007, m=None, spread=0.06, worn=0.15, skip=""):
    k.block(along(f), y, x, (-z[1], -z[0]), colour, chip, m or k.oak, spread, worn, skip)


def stitches(k, m, points, normal, colour, step=0.016, long=0.011, wide=0.0011):
    """Thread along a seam, a stitch at a time. `points` lie on the cloth."""
    points = np.asarray(points, float)
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(points, axis=0), axis=1))])
    at = lambda t: np.array([np.interp(t, run, points[:, e]) for e in range(3)])
    for t in np.arange(step * 0.5, run[-1] - long, step):
        a, b = at(t), at(t + long)
        way = unit(b - a)
        side = unit(np.cross(way, normal))
        b = b + side * k.r.uniform(-0.003, 0.003)
        a, b = a + normal * 0.0035, b + normal * 0.0035
        m.brush = colour * k.r.uniform(0.8, 1.1)
        m.face([a - side * wide, b - side * wide, b + side * wide, a + side * wide], normal, [(0, 0)] * 4)


# --- The walls, the floor and what is over it ----------------------------------------------------------------------
TREE = (0.19, 3.18)  # Where the tree stands on the east wall.


def bulge(x, y, seed):
    """How far a wall of clay stands out from true."""
    return 0.008 * rough(x * 1.1, y * 1.1, seed) + 0.0035 * rough(x * 3.1, y * 3.1, seed + 1)


class Face:
    """A painted wall. `at(x, y, z)` is a place on it, with its bulges, for what is on the wall."""

    def __init__(self, r, side, start):
        self.r, self.w, self.start, self.seed = r, r.w[side], start, 400 + 10 * len(side) + int(start * 10)

    def z(self, x, y):
        near = min([x, self.w.long - x, y, 9.0] + [max(a - x, x - b, lo - y, y - hi, 0.0) for a, b, lo, hi in self.w.gaps])
        return bulge(x, y, self.seed) * float(smooth(near / 0.15))

    def at(self, x, y, z=0.0):
        return self.w.f.at(x, y, self.z(x, y) + z)

    def out(self, x, y):
        e = 0.03
        return self.w.f.way(-(self.z(x + e, y) - self.z(x - e, y)) / (2 * e), -(self.z(x, y + e) - self.z(x, y - e)) / (2 * e), 1)

    def paint(self, posts, tree=None, step=0.24, dark=()):
        """Each bay between two posts was painted by itself: it begins at another place of the picture, here and there the other way round, and has taken the
        years in its own way. `tree` is from where to where the tree stands, and `dark` are places (x, y, radius, how much) that something has blackened."""
        w, m, top = self.w, self.r.k.plaster, self.r.high + LAP
        g = np.random.default_rng(self.seed)
        cut = lambda s, hole: [v for a, b in zip(sorted(s), sorted(s)[1:]) if b - a > 1e-5 for v in np.linspace(a, b, max(1, ceil((b - a) / step)) + 1)[:-1]] + [max(s)]
        down = lambda y: min(y, 2 * M - y)
        ys = cut({0.0, M, top, *(y for h in w.gaps for y in h[2:])}, None)
        edges = [0.0, *(x for x in posts if 0.2 < x < w.long - 0.2), w.long]
        for a, b in zip(edges, edges[1:]):
            shift, turned_ = g.uniform(0, M), g.random() < 0.5
            hue = vec(1, 1, 1) * g.uniform(0.94, 1.05) * vec(g.uniform(0.985, 1.02), 1.0, g.uniform(0.94, 1.05))
            place_ = (lambda x: b - x + shift) if turned_ else (lambda x: x - a + shift)
            xs = {a, b, *(x for h in w.gaps for x in h[:2] if a < x < b)}
            lo = min(place_(a), place_(b))
            for lap in np.arange(ceil(lo / M) * M, lo + b - a, M):
                x = b + shift - lap if turned_ else a - shift + lap
                xs.add(float(np.clip(x, a, b)))
            if tree:
                xs = {x for x in xs if not tree[0] < x < tree[1]} | {t for t in tree if a < t < b}
            xs = cut(xs, None)

            def tone(x, y):
                t = 1 + 0.16 * rough(x * 0.7, y * 0.7, self.seed + 5) + 0.07 * rough(x * 2.3, y * 2.3, self.seed + 6)
                for u, v, q, much in dark:
                    t *= 1 - much * np.exp(-(((x - u) / q) ** 2 + ((y - v) / q / (1.8 if y > v else 0.6)) ** 2))
                return t

            for x0, x1 in zip(xs, xs[1:]):
                for y0, y1 in zip(ys, ys[1:]):
                    mx, my = (x0 + x1) / 2, (y0 + y1) / 2
                    if x1 - x0 < 1e-6 or y1 - y0 < 1e-6 or any(c < mx < d and e < my < f for c, d, e, f in w.gaps):
                        continue
                    q = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
                    if tree and tree[0] < mx < tree[1]:
                        uv = [((1024 + 1 + 1022 * (x - tree[0]) / (tree[1] - tree[0])) / 2048, (767 - 766 * down(y) / M) / 1024) for x, y in q]
                        m.brush = np.ones(3)
                    else:
                        lap = np.floor(place_(mx) / M)
                        uv = [((1 + 1022 * (place_(x) / M - lap)) / 2048, (1023 - 1022 * down(y) / M) / 1024) for x, y in q]
                        m.brush = hue
                    m.drawn([self.at(x, y) for x, y in q], w.f.z, uv, [self.out(x, y) for x, y in q], [tone(x, y) for x, y in q])


def timbers(r, side, posts, base=TIMBER):
    """The skirting, the rail under the joists and the posts of a wall."""
    k, w = r.k, r.w[side]
    r.skirting(side, base=TIMBER * 0.62)
    k.batten(w.f, (0, r.high - 0.24), (w.long, r.high - 0.24), 0.15, base * 0.85, thick=0.07, cut=1.0)
    for x in posts:
        k.batten(w.f, (x, 0), (x + k.r.uniform(-0.008, 0.008), r.high - 0.20), 0.17, base * k.r.uniform(0.85, 1.05), thick=0.066, cut=0.6)


def floor(r):
    """Broad boards that have been scoured for eighty years: hollow where people walk, with the heads of their nails, and one new piece."""
    k, g = r.k, r.r
    u0, u1, v0, v1 = r.spec.box
    n = 15
    joists = [v0 + (v1 - v0) * (j + 0.5) / 7 for j in range(7)]
    # Where people walk: from the door to the bed, to the table and to the basin.
    ways = [((2.6, 15.8), (2.3, 12.2)), ((2.3, 13.4), (1.3, 11.5)), ((2.6, 15.2), (4.1, 15.2)), ((2.3, 12.2), (2.5, 11.0))]

    def worn(u, v):
        best = 9.0
        for (a, b), (c, d) in ways:
            t = min(1.0, max(0.0, ((u - a) * (c - a) + (v - b) * (d - b)) / ((c - a) ** 2 + (d - b) ** 2)))
            best = min(best, hypot(u - a - t * (c - a), v - b - t * (d - b)))
        return float(np.exp(-((best / 0.34) ** 2)))

    def tone(u, v):
        edge = min(u - u0, u1 - u, v - v0, v1 - v)
        return (0.74 + 0.42 * worn(u, v)) * (1 - 0.35 * max(0.0, 1 - edge / 0.35)) * (1 + 0.10 * rough(u * 1.7, v * 0.9, 61))

    for j in range(n):
        a, b = (u0 + (u1 - u0) * (j + e) / n for e in (0, 1))
        cuts = [v0]
        for at in joists[1:-1]:
            if g.random() < 0.28 and at - cuts[-1] > 1.2:
                cuts.append(at)
        cuts.append(v1)
        if j == 4:
            cuts = [v0, joists[2], joists[4], v1]
        for c, d in zip(cuts, cuts[1:]):
            new = j == 4 and c == joists[2]
            k.tint(k.oak, vec(1.45, 1.12, 0.74) if new else BOARDS * 1.05, 0.05 if new else 0.17)
            low, gap, dip = 0.0 if new else -g.uniform(0.0, 0.005), g.uniform(0.0025, 0.006), g.uniform(0.0, 0.05)
            m = max(2, ceil((d - c) / 0.22))
            tip = g.uniform(-0.03, 0.03)
            for i in range(m):
                p, q = (c + 0.002 + (d - c - 0.004) * (i + e) / m for e in (0, 1))
                for s, t, x, y in ((a + gap, (a + b) / 2, -dip, 0.0), ((a + b) / 2, b - gap, 0.0, dip)):
                    at = [(s, p), (t, p), (t, q), (s, q)]
                    lean = [x, y, y, x]
                    k.oak.face([HOUSE.at(u, low - (0.0 if e else 0.0015), v) for (u, v), e in zip(at, lean)], UP, [(u, -v) for u, v in at], [HOUSE.way(-e + tip, 1, 0) for e in lean], [tone(u, v) * (1.0 if not new else 0.85) for u, v in at])
            for at in joists:
                if c - 0.01 <= at <= d + 0.01:
                    for s in (0.05, b - a - 0.05):
                        for off in ((0.03, -0.03) if at in (c, d) else (0.0,)):
                            x, y, e = a + s + g.uniform(-0.01, 0.01), at + off + g.uniform(-0.008, 0.008), g.uniform(0.0045, 0.0065)
                            if c < y < d:
                                k.tint(k.iron, IRON * g.uniform(1.0, 3.2), 0.1)
                                k.iron.face([HOUSE.at(x + e * cos(t), low + 0.0012, y + e * sin(t)) for t in np.linspace(0, 2 * pi, 6)[:-1] + g.uniform(0, 1)], UP, [(0.01 * cos(t), 0.01 * sin(t)) for t in range(5)])
    r.under(u0, u1, v0, v1, colour=SOOT * 0.45)


def stain(k, u, v, size, colour, seed, y=0.0022, old=0.0):
    """Something that dripped on the boards, ran along them and went in. `old` is how far it has been scoured out again."""
    g = np.random.default_rng(seed)
    wood = on_oak(vec(0.19, 0.125, 0.070))

    def blot(a, b, ra, rb, much, n, h):
        k.oak.brush, k.oak.shift = on_oak(colour) * 0.9 * (1 - much) + wood * much, np.zeros(2)
        ring = [(a + ra * cos(t) * (1 + 0.55 * rough(cos(t) * 2.2 + seed, sin(t) * 2.2, seed)), b + rb * sin(t) * (1 + 0.55 * rough(cos(t) * 2.2 + 9, sin(t) * 2.2 + seed, seed))) for t in np.linspace(0, 2 * pi, n + 1)[:-1]]
        k.oak.face([HOUSE.at(a, h, b) for a, b in ring], UP, [(a, -b) for a, b in ring])

    # A rim that has dried out, what is darker within it, a run along the grain, and drops round about.
    blot(u, v, size, size * 1.5, 0.62 + 0.3 * old, 15, y)
    blot(u + 0.1 * size, v + 0.1 * size, size * 0.66, size * 1.05, 0.22 + 0.6 * old, 12, y + 0.0004)
    if size > 0.03:
        blot(u + 0.25 * size, v + size * 1.9, size * 0.10, size * 1.1, 0.45 + 0.4 * old, 7, y + 0.0003)
    for _ in range(3 if size > 0.03 else 1):
        a, d = g.uniform(0, 2 * pi), size * g.uniform(1.7, 3.2)
        blot(u + d * cos(a), v + d * sin(a), size * g.uniform(0.06, 0.15), size * g.uniform(0.08, 0.24), 0.35 + 0.5 * old, 6, y)


def ceiling(r):
    """The tree goes on over the boards above the bed, as far out as the painter could reach from his bench."""
    k = r.k
    u0, u1, v0, v1 = r.spec.box
    joists = [v0 + (v1 - v0) * (j + 0.5) / 7 for j in range(7)]
    wide = (u1 - u0) / 17
    for j, v in enumerate(joists):
        # They go in to the wall on both sides, and the holes were filled by hand.
        skew = k.r.uniform(-0.012, 0.012)
        k.beam(HOUSE.at(u0 - 0.12, r.high - 0.092, v - skew), HOUSE.at(u1 + 0.12, r.high - 0.092, v + skew), 0.14 + k.r.uniform(-0.01, 0.012), 0.185, TIMBER * 0.95 * k.r.uniform(0.88, 1.08), chip=0.012, cut=0.9, ends=False)
        for side, w in (("west", r.w["west"]), ("east", r.w["east"])):
            x = w.at(v)
            for e in (-1, 1):
                k.earthen.shift = k.r.uniform(0, 1, 2)
                k.earthen.brush = vec(0.47, 0.385, 0.255) * k.r.uniform(0.85, 1.1)
                out = [(0.0, 0.0), (0.030, 0.006), (0.052, 0.050), (0.036, 0.095), (0.046, 0.150), (0.0, 0.180)]
                q = [(x + e * (0.066 + a * k.r.uniform(0.7, 1.4)), r.high - 0.165 + b, 0.004 if a else 0.020) for a, b in out]
                k.earthen.face([w.f.at(*c) for c in q], w.f.z + w.f.x * e * 0.3, [c[:2] for c in q])
    n = 17
    for j in range(n):
        a, c = (u0 + (u1 - u0) * (j + e) / n for e in (0, 1))
        k.tint(k.oak, on_oak(vec(0.30, 0.215, 0.135)), 0.14)
        for lo, hi in ((v0 - 0.05, joists[3]), (joists[3], v1 + 0.05)):
            q = [(a + 0.003, lo), (c - 0.003, lo), (c - 0.003, hi), (a + 0.003, hi)]
            k.oak.face([HOUSE.at(x, r.high, y) for x, y in q], -UP, [(x, -y) for x, y in q])
    k.tint(k.clay, SOOT, 0.0)
    k.clay.face([HOUSE.at(*q) for q in ((u0 - 0.05, r.high + 0.02, v0 - 0.05), (u1 + 0.05, r.high + 0.02, v0 - 0.05), (u1 + 0.05, r.high + 0.02, v1 + 0.05), (u0 - 0.05, r.high + 0.02, v1 + 0.05))], -UP, [(0, 0)] * 4)
    k.plaster.brush = np.ones(3)
    for bay, (from_, back, boards) in enumerate(((0.10, False, 9), (0.02, True, 11), (0.13, False, 10))):
        a, b = joists[bay] + 0.06, joists[bay + 1] - 0.06
        for j in range(boards):
            s, t = u1 - wide * j - 0.003, u1 - wide * (j + 1) + 0.003
            y = r.high - 0.003 - k.r.uniform(0, 0.003)
            tone = k.r.uniform(0.86, 1.08)
            spot = lambda u, v: ((1025 + (u1 - u) / 2.99 * 1022) / 2048, (769 + 254 * ((v - a + from_) / 0.75 if not back else 1 - (v - a + from_) / 0.75)) / 1024)
            for c, d in ((a, (a + b) / 2), ((a + b) / 2, b)):
                q = [(s, c), (t, c), (t, d), (s, d)]
                k.plaster.drawn([HOUSE.at(u, y, v) for u, v in q], -UP, [spot(*e) for e in q], tones=[tone] * 4)


# --- The beds ------------------------------------------------------------------------------------------------------
BED = (4.765, 12.75, 2.02, 1.40)  # Its corner by the wall, its length out into the room, and its breadth to the north.


def figure(k, f, x, y, z, box, tones=1.0, parts=4, rows=1):
    """A painted board: a piece (x0, y0, x1, y1) of the picture, in pixels, on a face that looks along Z."""
    a, b, c, d = box
    k.figure.brush = np.ones(3) * tones
    for i in range(parts * rows):
        s, t, v0, v1 = i % parts / parts, (i % parts + 1) / parts, i // parts / rows, (i // parts + 1) / rows
        q = [(s, v0), (t, v0), (t, v1), (s, v1)]
        k.figure.face([f.at(x[0] + (x[1] - x[0]) * u, y[0] + (y[1] - y[0]) * v, z) for u, v in q], f.z, [((a + (c - a) * u) / 1024, (d + (b - d) * v) / 1024) for u, v in q])


def coated(k, f, x, y, z, colour, skip="", m=None, spread=0.06, grain=1):
    k.plain(m or k.coat, f, x, y, z, colour, skip, spread, grain)


TEAL, RUST = vec(0.055, 0.120, 0.092), vec(0.33, 0.085, 0.030)


def knob(k, f, r, colour, m=None):
    turned(k, m or k.coat, f, [(r * 0.55, 0.0), (r * 0.5, r * 0.3), (r, r * 1.1), (r * 0.9, r * 1.8), (0.0, r * 2.2)], colour, 10)


def big_bed(r):
    k, g = r.k, r.r
    u, v, long, wide = BED
    f = place(u, 0, v, 180)  # X from the head out into the room, Z to the north.
    top, post = 0.47, 0.085
    for x, high in ((0.045, 1.06), (long - 0.045, 0.74)):
        for z in (0.042, wide - 0.042):
            k.beam(f.at(x, 0.0, z), f.at(x, high, z), post, post, TEAL, up=f.x, m=k.coat, chip=0.009, cut=0.3, spread=0.05)
            knob(k, f.on(x, high, z), 0.042, ORANGE * 0.9)
    # One foot is short, and stands on an end of a plank and a chip.
    plank(k, f.on(long - 0.05, 0, 0.04, turn=17), (-0.075, 0.085), (0.0, 0.030), (-0.055, 0.060), WORN * 0.8, 0.004)
    plank(k, f.on(long - 0.05, 0.030, 0.04, turn=-8), (-0.050, 0.065), (0.0, 0.016), (-0.040, 0.042), PINE, 0.003)
    for z in (0.035, wide - 0.035):
        k.beam(f.at(0.05, top - 0.07, z), f.at(long - 0.05, top - 0.07, z), 0.045, 0.16, TEAL * 1.1, m=k.coat, chip=0.007, cut=0.26, spread=0.05)
    k.beam(f.at(long - 0.045, top - 0.07, 0.05), f.at(long - 0.045, top - 0.07, wide - 0.05), 0.045, 0.16, TEAL * 1.1, m=k.coat, chip=0.007, cut=0.26, spread=0.05)
    # A low board at the foot, with a rail that hands have worn.
    coated(k, f, (long - 0.058, long - 0.032), (top + 0.0, 0.66), (0.08, wide - 0.08), RUST, "db", grain=0)
    k.beam(f.at(long - 0.045, 0.675, 0.07), f.at(long - 0.045, 0.675, wide - 0.07), 0.055, 0.05, WORN * 0.85, chip=0.012, cut=0.3)
    # The head, with its picture.
    h = f.on(0.055, 0, wide, turn=90)  # X to the south, as one sees it who stands in the room.
    figure(k, h, (0.08, wide - 0.08), (0.47, 0.985), 0.0, (18, 786, 622, 1006), parts=7, rows=3)
    coated(k, f, (0.022, 0.053), (0.40, 0.99), (0.08, wide - 0.08), TEAL * 0.8, "r")
    k.beam(f.at(0.042, 1.005, 0.06), f.at(0.042, 1.005, wide - 0.06), 0.075, 0.06, TEAL * 1.15, m=k.coat, chip=0.012, cut=0.26, spread=0.05)
    k.solid(f, (0, long), (0, wide), (0, 0.62))

    # A tick of straw in coarse canvas, with the hollow of whoever lay there, nearer to the room.
    def hill(x, z):
        side = (np.clip(z / wide, 0, 1) * (1 - np.clip(z / wide, 0, 1)) * 4) ** 0.30
        end = (np.clip((x - 0.06) / 1.9, 0, 1) * (1 - np.clip((x - 0.06) / 1.9, 0, 1)) * 4) ** 0.22
        y = top - 0.01 + 0.135 * side * end + 0.012 * rough(x * 3, z * 3, 71) * side
        for a, b, c, d, deep in ((0.95, 0.46, 0.55, 0.20, 0.060), (0.50, 0.44, 0.16, 0.17, 0.018), (1.25, 1.02, 0.50, 0.17, 0.022)):
            y -= deep * np.exp(-(((x - a) / c) ** 2 + ((z - b) / d) ** 2))
        return y

    xs, zs = np.linspace(0.07, long - 0.075, 19), np.linspace(0.062, wide - 0.062, 15)
    k.sacking.shift = g.uniform(0, 1, 2)
    flat = grid(xs, zs)
    surface(k.sacking, [[f.at(x, hill(x, z) - 0.030, z) for z in zs] for x in xs], UP, CANVAS, flat)  # Well under the cloth, or it would come through.
    # Two lines across the bed: where the blankets are thrown back, and how far up they came.
    back = lambda t: 1.06 - 0.20 * np.clip(t, 0, wide) + 0.03 * sin(3.1 * t)
    # The linen over the tick, pulled out on the side where somebody got up, and hanging down there.
    fall = 0.26
    xs = np.concatenate([np.linspace(0.075, 1.12, 27), np.linspace(1.18, 1.34, 3)])
    ts = np.concatenate([np.linspace(-fall, -0.05, 6), [-0.022, 0.0, 0.03], np.linspace(0.075, wide - 0.06, 25)])

    def crease(x, t, seed, much):
        """Folds that run out from where the sleeper turned over."""
        a = atan2(t - 0.5, x - 1.0)
        far = hypot(t - 0.5, x - 1.0)
        ridge = (1 - abs(rough(a * 2.6, far * 1.7, seed))) ** 6 + 0.7 * (1 - abs(rough(a * 4.3 + 7, far * 2.6, seed + 1))) ** 7
        return much * ridge * float(smooth(far / 0.25))

    def over(x, t, lift, seed, edge=-0.022, bulk=0.0):
        """Cloth on the bed: on top of the tick, over the rail, and down."""
        if t >= 0:
            y = hill(x, min(max(t, 0.10), wide - 0.07)) + lift
            if t < 0.10:
                y = y + (top + 0.016 + lift - y) * float(smooth((0.10 - t) / 0.10))
            return x, y, t
        s, bend = -t, 0.035
        a = min(pi / 2, s / bend)
        drop = bend * (1 - cos(a)) + max(0.0, s - bend * pi / 2)
        sway = (0.016 + 2.2 * bulk) * (sin(x * 17 + seed) + 0.6 * sin(x * 31 + 2 * seed)) * float(smooth(s / 0.2))
        drop *= 1 + bulk * 14 * rough(x * 2.1, 3.0, seed + 40)  # Its foot is not level.
        return x + 0.01 * sin(9 * s + seed), top + 0.016 + lift - drop, edge - bend * sin(a) * 0.8 - 0.012 - sway

    spot = []
    for x in xs:
        row = []
        for t in ts:
            hem = 0.07 * sin(x * 2.9 + 0.5) + 0.03 * sin(x * 7.7) if t < -0.02 else 0.0
            q = over(x, t * (1 + hem * 2.2), 0.007, 3)
            free = float(smooth((back(t) - 0.07 - x) / 0.10))  # Under the blankets it lies flat.
            row.append(f.at(q[0], q[1] + (crease(x, t, 81, 0.028) * free if t > 0.0 else 0.0), q[2]))
        spot.append(row)
    grime = np.array([[1 - 0.20 * np.exp(-(((x - 0.95) / 0.5) ** 2 + ((t - 0.46) / 0.22) ** 2)) for t in ts] for x in xs])
    k.linen.shift = g.uniform(0, 1, 2)
    surface(k.linen, spot, UP, SHEET, grid(xs, ts), grime, both=0.003)
    pillows(k, f.on(0.29, 0, 0), hill, wide)

    def blanket(m, rows, ts, lift, tone, seed, much, bulk=0.006):
        """`rows(t)` gives for each row how far from the head it lies, how high over its bed, and how far along the cloth."""
        spot, tones, flat = [[] for _ in rows(0.0)], [[] for _ in rows(0.0)], [[] for _ in rows(0.0)]
        for t in ts:
            for i, (x, up, run) in enumerate(rows(t)):
                b = t if t <= wide else 2 * wide - t
                q = over(x, b, lift + up, seed, edge=-0.034, bulk=bulk)
                z = q[2]
                if t > wide:  # Down between the bed and the wall on the other side.
                    z = wide + 0.03 + 0.012 * sin(x * 15)
                    q = (q[0], top + 0.03 + lift + up - (t - wide) * 0.96, z)
                wave = much * (1 + rough(x * 2.3, t * 2.3, seed) + 0.5 * rough(x * 5.5, t * 5.5, seed + 1)) + (crease(x, t, seed + 9, much * 1.5) if t > 0 else 0)
                if up > 0.02:
                    wave = wave * 1.3 + 0.022 * float(smooth(up / 0.05)) * (1 + rough(x * 3, t * 3, seed + 4))
                spot[i].append(f.at(q[0], q[1] + (wave if -0.02 < t < wide else 0.0), z))
                tones[i].append((1 + 0.10 * rough(run * 2, t * 2, seed + 6)) * (0.80 if 0.005 < up < 0.03 else 1.0))
                flat[i].append((run, t))
        m.shift = k.r.uniform(0, 1, 2)
        surface(m, spot, UP, tone, np.array(flat), np.array(tones), both=0.007)
        return spot

    # Two blankets. The upper one is striped and mended, and its end is thrown back towards the foot.
    def striped(t):
        out = [(1.985 + (back(t) + 0.03 - 1.985) * i / 20, 0.0, 0.93 * i / 20) for i in range(21)]
        for a in np.linspace(0, pi, 6)[1:]:
            out.append((back(t) + 0.03 - 0.030 * sin(a), 0.030 * (1 - cos(a)), 0.93 + 0.03 * a))
        flap = 0.40 - 0.10 * t + 0.03 * sin(5 * t)
        return out + [(back(t) + 0.03 + flap * i / 9, 0.060 - 0.016 * (i / 9) ** 3, 1.03 + 0.38 * i / 9) for i in range(1, 10)]

    ts = np.concatenate([np.linspace(-0.27, -0.06, 6), [-0.03, 0.0, 0.035], np.linspace(0.085, wide - 0.05, 24), [wide, wide + 0.04, wide + 0.26]])
    stripes = {1: ORANGE * 0.85, 2: WELD * 0.85, 4: ORANGE * 0.85, 11: MOSS * 1.1, 12: ORANGE * 0.75, 13: MOSS * 1.1, 33: ORANGE * 0.85, 32: WELD * 0.85, 30: ORANGE * 0.85}
    base = vec(0.23, 0.062, 0.030)

    def tone(i, j):
        # Patches that somebody has set in with what there was.
        if 6 <= i <= 8 and 12 <= j <= 15:
            return vec(0.20, 0.19, 0.15)
        if 15 <= i <= 17 and 24 <= j <= 26:
            return WOAD * 1.3
        return stripes.get(i, base)

    lie = blanket(k.wool, striped, ts, 0.030, tone, 5, 0.006)
    for (i0, i1), (j0, j1), thread in (((6, 9), (12, 16), FLEECE), ((15, 18), (24, 27), ORANGE)):
        ring = [lie[i][j0] for i in range(i0, i1 + 1)] + [lie[i1][j] for j in range(j0 + 1, j1 + 1)] + [lie[i][j1] for i in range(i1 - 1, i0 - 1, -1)] + [lie[i0][j] for j in range(j1 - 1, j0 - 1, -1)]
        middle = np.mean(ring, 0)
        stitches(k, k.clay, [q + (middle - q) * 0.03 for q in ring], UP, thread * 0.8)
    # The edge of an undyed one under it, which shows at the head and the side.
    under = lambda t: [(x, 0.0, 1.3 - x) for x in np.linspace(1.30, back(t) - 0.055 - 0.035 * sin(4 * t + 1), 8)]
    blanket(k.wool, under, ts[:-2], 0.010, FLEECE * 0.72, 15, 0.004, 0.0)


def straw(k, at, way, long, wide=0.0022):
    way = unit(way) * long / 2
    side = unit(np.cross(way, UP + vec(0.01, 0.0, 0.02))) * wide
    k.straw.brush = vec(0.50, 0.375, 0.165) * k.r.uniform(0.5, 1.25)
    n = np.cross(side, way)
    n = n if n[1] >= 0 else -n
    k.straw.face([at - way - side, at - way + side, at + way + side * 0.6, at + way - side * 0.6], n, [(0, 0)] * 4)


def cushion(k, m, f, deep, wide, high, colour, dent=0.35, seed=1, n=(9, 12), uv=1.0, sag=0.0):
    """A sack of feathers, on both its sides, with corners that stick out and a hollow where a head lay. X is its depth and Z its breadth."""
    a, b = np.linspace(-1, 1, n[0] + 1), np.linspace(-1, 1, n[1] + 1)

    def spot(s, t, side):
        fat = max(0.0, (1 - abs(s) ** 2.6) * (1 - abs(t) ** 3.4)) ** 0.55
        pinch = 1 / max(1.0, (abs(s) ** 5 + abs(t) ** 5) ** 0.2) - 0.035 * (1 - s * s) * (abs(t) ** 3) - 0.035 * (1 - t * t) * (abs(s) ** 3)
        x, z = s * deep / 2 * pinch, t * wide / 2 * pinch * (1 + 0.04 * rough(s * 1.3, t * 1.3, seed + 9))
        hollow = dent * np.exp(-((s / 0.55) ** 2 + ((t - 0.12) / 0.42) ** 2)) if side > 0 else 0
        wrinkle = 0.07 * (1 - abs(rough(s * 2 + t, t * 2.5 - s, seed))) ** 5
        y = side * high / 2 * fat * (1 - hollow + wrinkle + 0.10 * rough(s * 1.5, t * 1.5, seed + 2)) * (1.0 if side > 0 else 0.55)
        return f.at(x, y + high * 0.275 - sag * s * s - 0.22 * high * (abs(s) * abs(t)) ** 2.5, z)

    for side in (1, -1):
        m.shift = k.r.uniform(0, 1, 2)
        surface(m, [[spot(s, t, side) for t in b] for s in a], f.y * side, colour, grid(a * deep / 2 * uv, b * wide / 2 * uv))


def pillows(k, f, hill, wide):
    y = float(hill(0.29, 0.5))
    cushion(k, k.linen, f.on(0.015, y + 0.006, 0.42, turn=9, roll=-7), 0.42, 0.64, 0.19, SHEET * 1.08, 0.62, 90, sag=0.02)
    cushion(k, k.linen, f.on(-0.065, y + 0.055, 1.01, turn=-6, roll=-27), 0.40, 0.60, 0.18, vec(0.56, 0.47, 0.32), 0.40, 96, sag=0.03)


def truckle(r):
    """The low bed that lives under the large one, pulled half out. It runs on four wheels."""
    k, g = r.k, r.r
    f = place(4.55, 0, 13.235, 180)
    long, wide, top = 1.74, 0.74, 0.235
    for x in (0.03, long - 0.03):
        k.beam(f.at(x, top - 0.065, 0.0), f.at(x, top - 0.065, wide), 0.05, 0.12, PINE * 0.72, chip=0.008, cut=0.3)
        for z in (0.03, wide - 0.03):
            k.beam(f.at(x, 0.075, z), f.at(x, top + 0.045, z), 0.06, 0.06, PINE * 0.66, up=f.x, chip=0.008)
            w = f.on(x + (0.045 if x < 1 else -0.045), 0.055, z, turn=0, pitch=90)
            turned(k, k.oak, w.on(0, -0.016, 0), [(0.0, 0.0), (0.050, 0.0), (0.055, 0.006), (0.055, 0.028), (0.050, 0.034), (0.0, 0.034)], DARK * 0.9, 12)
    for z in (0.02, wide - 0.02):
        k.beam(f.at(0.05, top - 0.06, z), f.at(long - 0.05, top - 0.06, z), 0.035, 0.11, PINE * 0.75, chip=0.007, cut=0.35)
    k.solid(f, (0, long), (0, wide), (0, 0.33))

    def hill(x, z):
        s, t = np.clip((x - 0.05) / (long - 0.1), 0, 1), np.clip((z - 0.035) / (wide - 0.07), 0, 1)
        y = top - 0.03 + 0.125 * (4 * t * (1 - t)) ** 0.33 * (4 * s * (1 - s)) ** 0.22 + 0.014 * rough(x * 3.5, z * 3.5, 171)
        y -= 0.045 * np.exp(-(((x - 0.85) / 0.5) ** 2 + ((z - 0.25) / 0.16) ** 2))
        # Under the large bed it is pressed flat.
        return min(y, 0.29) if z > 0.46 else y

    xs, zs = np.linspace(0.055, long - 0.055, 18), np.linspace(0.038, wide - 0.038, 9)
    k.sacking.shift = g.uniform(0, 1, 2)
    seam = np.array([[1 - 0.25 * (j in (0, 8)) for j in range(9)] for _ in xs])
    surface(k.sacking, [[f.at(x, hill(x, z), z) for z in zs] for x in xs], UP, CANVAS * vec(1.05, 0.98, 0.86), grid(xs, zs), seam)
    cushion(k, k.sacking, f.on(0.23, 0.315, 0.24, turn=-9, roll=-5), 0.30, 0.44, 0.13, CANVAS * vec(1.12, 1.1, 1.05), 0.45, 97, (7, 9))
    # A blanket that was kicked to the foot. It hangs over the rail, and its end lies on the floor in folds.
    a, b = np.linspace(0, 1, 27), np.concatenate([np.linspace(0, 0.52, 9), np.linspace(0.57, 0.80, 5), np.linspace(0.84, 1.0, 5)])
    spot = []
    for s in a:
        row = []
        ridge = 0.5 + 0.5 * sin(19 * s + 1.2 * sin(5 * s)) * (0.6 + 0.4 * sin(7 * s + 2))  # The folds in which it hangs.
        for t in b:
            x = 0.90 + 0.70 * s + 0.07 * sin(5 * t + 1) + 0.03 * rough(s * 4, t * 4, 181)
            fold = 0.055 * (1 - abs(rough(s * 3.1, t * 1.3, 183))) ** 3 + 0.035 * (1 - abs(rough(s * 5.3 + 3, t * 2.1, 185))) ** 4 + 0.05 * sin(pi * s) ** 0.7
            fold *= float(smooth(s / 0.10)) * float(smooth((1 - s) / 0.10)) * 0.9 + 0.1
            z, run = 0.58 - 1.08 * t, 0.0
            if z >= -0.01:
                y = hill(x, max(z, 0.05)) + 0.012 + fold
            else:
                run, high = -z, top + 0.030  # How far down it has come, and from where.
                down = min(run, high - 0.012)
                y = high - down + 0.5 * fold * float(smooth(1 - run / 0.10))
                z = -0.030 - 0.030 * ridge * float(smooth(run / 0.12)) - 0.010 * float(smooth(run / 0.04))
                if run > high - 0.012:  # On the floor.
                    out = run - (high - 0.012)
                    z -= out * (0.75 + 0.25 * sin(6 * s + 1))
                    y = 0.012 + 0.030 * ridge * float(smooth(1 - out / 0.30)) + 0.010 * (1 + rough(s * 9, t * 9, 187))
                    x += 0.05 * out * sin(9 * s)
            row.append(f.at(x, y, z))
        spot.append(row)
    k.wool.shift = g.uniform(0, 1, 2)
    tone = lambda i, j: (FLEECE * 0.50 if j not in (14, 16) else WALNUT * 1.5) * (1.0 if not (4 <= i <= 7 and 4 <= j <= 6) else 0.62)
    surface(k.wool, spot, UP + f.way(0, 0, -0.6), tone, grid(a * 0.95, b * 1.25), both=0.007)
    ring = [spot[i][4] for i in range(4, 9)] + [spot[8][j] for j in range(5, 8)] + [spot[i][7] for i in range(7, 3, -1)] + [spot[4][j] for j in range(6, 3, -1)]
    stitches(k, k.clay, ring, UP, WALNUT * 1.2)
    # Straw that has come out of the tick and lies about on the floor.
    for _ in range(70):
        u, v = g.uniform(2.7, 4.5), 13.28 + abs(g.normal(0, 0.16))
        straw(k, HOUSE.at(u, g.uniform(0.004, 0.010), v), vec(g.normal(), g.normal() * 0.04, g.normal()), g.uniform(0.04, 0.17))
    for _ in range(16):
        straw(k, f.at(0.62 + g.normal(0, 0.05), hill(0.62, 0.05) + 0.004 + g.uniform(-0.02, 0.01), 0.045 - g.uniform(0, 0.04)), f.way(g.normal() * 0.6, g.normal() * 0.5, -1), g.uniform(0.05, 0.13))


# --- The window and the yarn ---------------------------------------------------------------------------------------
def skein(k, p, way, long, colour, seed, fat=0.030, hank=False):
    """Yarn over a line at `p`: many strands, none as long as the next, gathered where they lie over the line and loose at the foot, where one sees that they
    are loops. A thread holds them together near the top. `hank` is one that has been twisted and hung by its end. `way` runs along the line."""
    r = np.random.default_rng(seed)
    side = unit(np.cross(way, UP))
    tie = lambda c, a, b: [c + way * a * cos(q) + side * b * sin(q) + UP * 0.002 * sin(3 * q) for q in np.linspace(0, 2 * pi, 8)]

    def thread(ring, thick=0.0022):
        for a, b in zip(ring, ring[1:]):
            k.pole(a, b, thick, FLEECE * 0.75, k.clay, 3, 1.0, ends=False)

    if hank:
        # Two ropes of it that go round each other, and an eye at the top through which the line goes.
        n = 20
        for part in range(2):
            path, fats = [], []
            for i in range(n + 1):
                t = i / n
                q = pi * part + 1.3 + 4.2 * pi * max(0.0, t - 0.10)
                open_ = 0.016 + 0.010 * np.exp(-((t - 0.05) / 0.06) ** 2)
                path.append(p + UP * (0.012 - long * t) + (way * cos(q) + side * sin(q)) * open_ * (1.0 if i else 0.3))
                fats.append(0.021 * (0.62 + 0.55 * sin(pi * min(1.0, 0.10 + t * 0.95)) ** 0.7))
            k.yarn.shift = r.uniform(0, 1, 2)
            tube(k.yarn, path, fats, colour * r.uniform(0.88, 1.06), 7, 1.0, 0, [0.80 + 0.22 * sin(8.4 * pi * i / n + pi * part) for i in range(n + 1)])
        thread(tie(p - UP * long * 0.93, 0.030, 0.026))
        # Its ends stand out below the thread.
        for _ in range(5):
            a = r.uniform(0, 2 * pi)
            o = way * cos(a) + side * sin(a)
            tube(k.yarn, [p - UP * long * 0.92 + o * 0.012, p - UP * (long * 0.97) + o * 0.022, p - UP * (long + r.uniform(0.02, 0.05)) + o * 0.026], (0.007, 0.008, 0.005), colour * r.uniform(0.8, 1.1), 4)
        return
    strands, lean, knot = 6, r.uniform(-0.06, 0.06), r.uniform(0.15, 0.24)
    near = []
    for part in range(strands):
        s = (part / (strands - 1)) * 2 - 1 + r.uniform(-0.14, 0.14)
        own, thick = long * (1 - 0.10 * abs(s) ** 1.5 + r.uniform(-0.085, 0.05)), fat * r.uniform(0.40, 0.54)
        depth, drift, phase, turn = r.uniform(0.014, 0.024), r.uniform(-0.012, 0.012), r.uniform(0, 6), r.uniform(0.5, 1.5) * r.choice((-1, 1))
        # Down in front, round the foot, and up again behind. Each loop has turned a little, so that one looks into it.
        way_ = [(1, d, 0.0) for d in (0.0, 0.07, knot, 0.46, 0.76)] + [(cos(q), 1.0, sin(q)) for q in np.linspace(0.25, pi - 0.25, 4)] + [(-1, d, 0.0) for d in (0.66, 0.30, 0.06)]
        path, fats, tones = [], [], []
        for front, d, down in way_:
            open_ = depth * (0.55 + 0.45 * d)
            y = -d * (own - open_) - down * open_
            gather = 0.40 if d <= knot else 0.40 + 0.95 * ((d - knot) / (1 - knot)) ** 0.8  # How far the strands lie apart.
            o = fat * 1.55 * s * gather + lean * d + drift * d * d + 0.004 * sin(8 * d + phase)
            z, q = front * (0.009 if d < 0.01 else open_ * (0.55 if d == knot else 1.0)), turn * max(0.0, d - knot)
            path.append(p + UP * (0.009 + y) + side * (z * cos(q) + 0.005 * sin(5 * d + phase) * d) + way * (o + z * sin(q)))
            fats.append(thick * ((0.72 if d == knot else 0.86) + 0.20 * d + 0.08 * sin(7 * d + phase)))
            tones.append((1.0 if front > 0 else 0.66) * (1 - 0.18 * down))
            if d == knot:
                near.append((o, thick * 0.72))
        k.yarn.shift = r.uniform(0, 1, 2)
        tube(k.yarn, path, fats, colour * r.uniform(0.76, 1.16), 4, 1.0, r.uniform(0, 1.5), tones, ends=False)
        if part % 2:
            a = path[6] + way * r.uniform(-0.01, 0.01)
            k.pole(a, a - UP * r.uniform(0.03, 0.07) + way * r.uniform(-0.02, 0.02), 0.0014, colour * 0.9, k.clay, 3, 0.6, ends=False)
    lo, hi = min(o - t for o, t in near), max(o + t for o, t in near)
    c = p + UP * (0.009 - long * knot * 0.97) + way * (lo + hi) / 2
    for e in (0.0, 0.006, 0.011):
        thread(tie(c - UP * e, (hi - lo) / 2 + 0.002, 0.0145 + fat * 0.38))
    k.pole(c + side * 0.030 + way * 0.01, c + side * 0.034 - UP * 0.075 + way * 0.018, 0.0018, FLEECE * 0.75, k.clay, 3, 1.0, ends=False)


def line(r):
    """The line along the wall with the window, and under it what has dripped."""
    k, g = r.k, r.r
    u = 0.80
    a, b = HOUSE.at(0.56, 2.07, 12.16), HOUSE.at(0.56, 2.07, 14.78)
    n = 20
    sag = lambda t: HOUSE.at(u - (u - 0.53) * (2 * t - 1) ** 6, 2.07 - 0.10 * 4 * t * (1 - t), 12.16 + 2.62 * t)
    path = [sag(i / n) for i in range(n + 1)]
    tube(k.rope_batch, path, 0.0055, HEMP, 5)
    for p, s in ((a, -1), (b, 1)):
        k.pole(HOUSE.at(0.43, 2.085, 12.16 if s < 0 else 14.78), p + UP * 0.01, 0.008, IRON, k.iron, 6, 0.7)
        k.pole(p + UP * 0.01, p + UP * 0.04, 0.006, IRON, k.iron, 5, 0.8)
    tones = (ORANGE, ORANGE * vec(0.85, 0.72, 0.8), MADDER, WELD, FLEECE * 0.95, ORANGE * vec(1.02, 1.25, 1.6), MADDER * vec(1.35, 1.9, 1.7), MOSS, WELD * vec(1.0, 0.88, 0.7), ORANGE * 0.9, WALNUT)
    places = (0.065, 0.115, 0.205, 0.30, 0.345, 0.47, 0.515, 0.565, 0.725, 0.80, 0.845)
    for j, (t, tone) in enumerate(zip(places, tones)):
        hank = j in (2, 7)
        skein(k, sag(t), unit(sag(t + 0.01) - sag(t - 0.01)), 0.40 if hank else (0.66, 0.52, 0.60, 0.46, 0.63, 0.68, 0.50, 0.58, 0.64, 0.47, 0.70)[j], tone, 300 + j, g.uniform(0.027, 0.038), hank)
    # A tub that was the dyer's, and is the house's now.
    tub(k, place(0.92, 0, 13.42, 20), 0.215, 0.30, vec(0.30, 0.075, 0.018))
    for j, (x, z, s) in enumerate(((0.83, 12.55, 0.055), (0.90, 12.78, 0.030), (0.78, 13.02, 0.040), (1.19, 13.30, 0.075), (1.26, 13.47, 0.035), (0.80, 13.80, 0.050), (0.91, 13.93, 0.022), (0.84, 14.15, 0.042), (1.02, 13.06, 0.020), (1.35, 13.62, 0.018), (0.74, 12.40, 0.020))):
        stain(k, x, z, s * 1.15, (MADDER * 0.9 if j % 3 == 1 else ORANGE * vec(0.50, 0.42, 0.5)), 40 + j, old=(0.1, 0.5, 0.8, 0.0, 0.6)[j % 5])


def tub(k, f, r, high, full, staves=14):
    """A tub of staves, no two as high, with two that are longer and have holes for a stick."""
    for j in range(staves):
        a, b = 2 * pi * j / staves, 2 * pi * (j + 1) / staves
        ear = j in (0, staves // 2)
        h = high * (1.28 if ear else k.r.uniform(0.985, 1.02))
        k.tint(k.oak, WORN * 0.75, 0.16)
        spot = lambda q, y, s=0.0: f.at((r * (0.90 + 0.10 * y / high) - s) * cos(q), y, (r * (0.90 + 0.10 * y / high) - s) * sin(q))
        e, mid = 0.004, (a + b) / 2
        out = f.way(cos(mid), 0, sin(mid))
        ways = [f.way(cos(a), 0, sin(a)), f.way(cos(b), 0, sin(b))]
        arc = r * 2 * pi / staves
        k.oak.face([spot(a + e, 0), spot(b - e, 0), spot(b - e, h), spot(a + e, h)], out, [(0, 0), (arc, 0), (arc, -h), (0, -h)], [ways[0], ways[1], ways[1], ways[0]])
        k.oak.face([spot(a + e, high * 0.62, 0.018), spot(b - e, high * 0.62, 0.018), spot(b - e, h, 0.018), spot(a + e, h, 0.018)], -out, [(0, 0), (arc, 0), (arc, -h * 0.4), (0, -h * 0.4)], [-ways[0], -ways[1], -ways[1], -ways[0]], [0.55, 0.55, 0.9, 0.9])
        k.oak.face([spot(a + e, h), spot(b - e, h), spot(b - e, h, 0.018), spot(a + e, h, 0.018)], UP, [(0, 0), (arc, 0), (arc, 0.02), (0, 0.02)])
    for y in (0.17, 0.74):
        rr = r * (0.90 + 0.10 * y) + 0.004
        k.tint(k.iron, IRON * 1.8, 0.1)
        k.lathe(k.iron, f, [(rr, high * y - 0.014), (rr + 0.003, high * y + 0.014)], staves)
    k.tint(k.clay, full, 0.0)
    for (r0, r1), much in (((0.935, 0.80), 0.55), ((0.80, 0.45), 1.0), ((0.45, 0.0), 1.12)):
        k.clay.brush = full * much
        k.lathe(k.clay, f, [(r * r0, high * 0.66), (r * r1, high * 0.66)], staves)
    k.drum(f, r, (0, high))


def leafy(k, f, long, wide, colour, bend=0.25, m=None, fold=0.20):
    """A leaf: X along its rib from the stalk. Two halves that stand up from the rib a little."""
    m = m or k.leafy
    rows = [(0.0, 0.0), (0.18, 0.55), (0.42, 1.0), (0.70, 0.78), (1.0, 0.0)]
    k.tint(m, colour, 0.15)
    rib = lambda s: (long * s, -bend * long * s * s, 0.0)
    for side in (-1, 1):
        for (s, a), (t, b) in zip(rows, rows[1:]):
            p, q = rib(s), rib(t)
            edge = lambda e, c: (e[0], e[1] + fold * wide * c, side * wide / 2 * c)
            them = [p, q, edge(q, b), edge(p, a)] if a and b else [p, q, edge(q, b)] if b else [p, q, edge(p, a)]
            uv = [(0.0, s), (0.0, t), (0.5 * b, t), (0.5 * a, s)] if a and b else [(0.0, s), (0.0, t), (0.5 * b, t)] if b else [(0.0, s), (0.0, t), (0.5 * a, s)]
            for way in (1, -1):
                m.face([f.at(*e) for e in them], f.way(0, way, -side * fold * way * 1.2), [(0.03 + 0.02 * x * side, 0.06 * y) for x, y in uv])


def window(r):
    """The pot with the pip that came up, the shutters, and a curtain that has faded along its folds."""
    k, g = r.k, r.r
    w = r.w["west"]
    _, a, b, lo, hi, _ = next(h for h in w.holes if h[0] == "window")
    f = w.f
    # The sill is broad, and things are set down there.
    pot = f.on((a + b) / 2 + 0.10, lo + 0.003, -0.20, turn=30)
    turned(k, k.earthen, pot, [(0.0, 0.004), (0.100, 0.0), (0.112, 0.018), (0.106, 0.019), (0.092, 0.006), (0.0, 0.008)], CLAY * 1.5, 16)
    turned(k, k.earthen, pot.on(0, 0.007, 0), [(0.062, 0.0), (0.078, 0.06), (0.090, 0.125), (0.100, 0.128), (0.102, 0.150), (0.092, 0.152), (0.084, 0.130), (0.080, 0.125)], CLAY * 1.75, 16)
    lump(k, k.hay, pot.on(0, 0.125, 0), [(0.084, 0.0), (0.05, 0.012), (0.0, 0.016)], vec(0.055, 0.036, 0.022), 10, 0.1, 5)
    # The crack in it is held by a wire.
    k.lathe(k.iron, pot.on(0, 0.075, 0), [(0.0835, 0.0), (0.0855, 0.004), (0.084, 0.008)], 16)
    stem = [pot.at(0.004 * sin(4 * t), 0.13 + 0.25 * t, 0.006 * sin(3 * t + 1)) for t in np.linspace(0, 1, 6)]
    tube(k.clay, stem, np.linspace(0.0042, 0.0018, 6), vec(0.16, 0.15, 0.06), 5)
    k.pole(pot.at(0.012, 0.12, 0.004), pot.at(0.018, 0.40, 0.010), 0.003, WORN, k.oak, 4, 0.9)
    for j in range(13):
        t = 0.24 + 0.76 * (j + 1) / 13
        p = pot.on(0.004 * sin(4 * t), 0.13 + 0.25 * t, 0.006 * sin(3 * t + 1), turn=j * 137.5, pitch=0, roll=g.uniform(14, 38) * (1 - 0.3 * t) + 20 * (j > 10))
        leafy(k, p.on(0.006, 0, 0), g.uniform(0.060, 0.092) * (1 - 0.40 * max(0, t - 0.6) / 0.4), g.uniform(0.030, 0.040), vec(0.060, 0.155, 0.028) * (1 + 0.9 * max(0.0, t - 0.75)), 0.35)
    # A candle end, and a feather somebody found.
    stub(k, f.on(a + 0.16, lo + 0.003, -0.13), 0.019, 0.026)
    # The shutters stand back against the wall.
    wide = (b - a) / 2 + 0.01
    for side, hinge in ((-1, a - 0.10), (1, b + 0.10)):
        h = f.on(hinge, 0, 0.075, turn=-side * 7.0)
        y0, y1 = lo - 0.03, hi + 0.01
        far = side * wide
        if hinge + far > w.long - 0.1 or hinge + far < 0.1:
            far = side * min(wide, (w.long - 0.12 - hinge) if side > 0 else hinge - 0.12)
        n = 3
        for j in range(n):
            p, q = sorted((far * j / n, far * (j + 1) / n))
            k.block(h, (p + 0.002, q - 0.002), (y0 - g.uniform(0, 0.006), y1 + g.uniform(0, 0.006)), (0.0, 0.022), ORANGE * vec(0.72, 0.80, 1.1) if j != 1 or side > 0 else WORN * 0.55, 0.004, m=k.coat if j != 1 or side > 0 else k.coat, spread=0.10, worn=0)
        for y in (y0 + 0.16, y1 - 0.16):
            k.beam(h.at(far * 0.03, y, 0.030), h.at(far * 0.96, y, 0.030), 0.085, 0.018, ORANGE * vec(0.62, 0.70, 1.0), up=h.z, m=k.coat, chip=0.004, cut=0.2)
            k.beam(h.at(-far * 0.14, y, 0.042), h.at(far * 0.62, y, 0.042), 0.028, 0.005, IRON, up=h.z, m=k.iron, chip=0, cut=0.12)
            for s in (0.12, 0.34, 0.56):
                k.lathe(k.iron, h.on(far * s, y, 0.044, pitch=90), [(0.008, 0.0), (0.005, 0.005), (0.0, 0.006)], 6)
    # The curtain on its rod, pushed aside, short, and with a hem that has been let down.
    rod = hi + 0.17
    z = 0.155
    k.pole(f.at(a - 0.20, rod, z), f.at(b + 0.22, rod + 0.008, z), 0.010, WORN * 0.8, n=7, thin=0.9)
    for x in (a - 0.14, b + 0.15):
        k.beam(f.at(x, rod - 0.005, 0.04), f.at(x, rod - 0.005, z + 0.01), 0.022, 0.03, DARK, chip=0.003)
    curtain(k, f, (a - 0.165, a + 0.135), rod, 0.80, z, ORANGE * vec(0.95, 1.12, 1.5), 6, 41)
    curtain(k, f, (b + 0.035, b + 0.185), rod, 0.84, z, ORANGE * vec(0.92, 1.05, 1.4), 4, 47)


def curtain(k, f, x, top, foot, z, colour, folds, seed):
    """Thin linen on loops, in folds that are never alike."""
    n, rows = folds * 6, 8
    rng = np.random.default_rng(seed)
    phase = np.cumsum(rng.uniform(0.55, 1.45, folds + 2))
    phase = (phase - phase[0]) / (phase[folds] - phase[0])
    turn = lambda s: np.interp(s, phase, 2 * pi * np.arange(len(phase)))
    deep = rng.uniform(0.016, 0.034, folds + 3)
    p, uv, tones = [], [], []
    for i in range(rows + 1):
        t = i / rows
        row, flat, shade = [], [], []
        for j in range(n + 1):
            s = j / n
            d = np.interp(s * folds, np.arange(folds + 3), deep) * (0.65 + 0.55 * t)
            a = turn(s) + 0.9 * sin(2.2 * t + seed) * t
            flare = 1 + 0.16 * t * (1 + 0.5 * sin(seed))
            mid = (x[0] + x[1]) / 2
            row.append(f.at(mid + (x[0] + (x[1] - x[0]) * s - mid) * flare + 0.010 * sin(3 * t + 5 * s + seed), top + 0.012 - (top - foot) * t + 0.012 * sin(5 * s + seed) * t, z + d * sin(a)))
            flat.append((s * (x[1] - x[0]) * 2.3, t * (top - foot)))
            shade.append((0.94 + 0.18 * sin(a)) * (1.0 - 0.10 * t))
        p.append(row)
        uv.append(flat)
        tones.append(shade)
    k.linen.shift = rng.uniform(0, 1, 2)
    hem = rows - 1
    surface(k.linen, p, f.z, lambda i, j: colour if i < hem else colour * vec(0.80, 0.70, 0.8), np.array(uv), np.array(tones), both=0.0025)
    for j in range(folds + 1):
        q = f.at(x[0] + (x[1] - x[0]) * (j + 0.1) / (folds + 0.3), top, z)
        ring = [q + UP * 0.016 * cos(a) + f.z * 0.016 * sin(a) for a in np.linspace(0, 2 * pi, 8)]
        for a, b in zip(ring, ring[1:]):
            k.pole(a, b, 0.0022, IRON * 2, k.iron, 4, 1.0, ends=False)


# --- The table -----------------------------------------------------------------------------------------------------
def stub(k, f, r, high, lit=False, dish=True):
    """A candle that has burned down and run over in its dish of iron. Gives where its wick is."""
    if dish:
        turned(k, k.iron, f, [(0.030, 0.0), (0.058, 0.006), (0.064, 0.016), (0.060, 0.017), (0.050, 0.008), (0.0, 0.006)], IRON * 2.2, 14)
        ring = [f.at(0.060 + 0.020 * (1 - cos(a)), 0.012 + 0.016 * sin(a), 0.0) for a in np.linspace(-0.6, 2 * pi - 1.4, 9)]
        tube(k.iron, ring, 0.0035, IRON * 2, 5)
    wax = vec(0.74, 0.62, 0.40)
    g = f.on(0, 0.006, 0)
    lump(k, k.wax, g, [(r * 1.9, 0.0), (r * 1.5, 0.006), (r * 1.08, 0.014), (r, high * 0.6), (r * 1.04, high * 0.93), (r * 0.86, high), (r * 0.55, high - 0.005), (0.0, high - 0.007)], wax, 11, 0.14, int(high * 1000), tone=lambda t: 0.88 + 0.16 * t)
    for _ in range(3):
        a = k.r.uniform(0, 2 * pi)
        k.pole(g.at(r * 0.98 * cos(a), high * 0.97, r * 0.98 * sin(a)), g.at(r * 1.12 * cos(a), high * k.r.uniform(0.25, 0.6), r * 1.12 * sin(a)), 0.0035, wax, k.wax, 5, 1.5)
    k.pole(g.at(0, high - 0.010, 0), g.at(0.002, high + 0.012, 0), 0.0016, SOOT, k.clay, 4, 1.0)
    return g.on(0, high + 0.006, 0)


def bundle(k, f, r, colour, tie, seed, m=None, open_=None):
    """A little bag tied at its neck, with the corners of the cloth standing up."""
    m = m or k.linen
    lump(k, m, f, [(0.0, 0.0), (r * 0.80, 0.003), (r * 1.02, r * 0.45), (r * 0.94, r * 0.95), (r * 0.55, r * 1.38), (r * 0.24, r * 1.58), (r * 0.30, r * 1.75), (r * 0.52, r * 2.02), (r * 0.30, r * 1.90), (0.0, r * 1.66)], colour, 12, 0.16, seed, 1.9)
    k.pole(f.at(0, r * 1.54, 0), f.at(0, r * 1.63, 0), r * 0.285, tie, k.rope_batch, 8, 1.0, ends=False)


def table(r):
    """What the traveller left on the table: a stick with all the colours on it, a mortar, little bags, and the supper."""
    k, g = r.k, r.r
    f = place(0.64, 0, 10.60)
    long, deep, top = 1.28, 0.62, 0.745
    planks = ((0.0, 0.205), (0.205, 0.43), (0.43, deep))
    for j, (a, b) in enumerate(planks):
        plank(k, f, (-0.012 * j, long + 0.014 * (1 - j)), (top - 0.040, top - 0.002 * (j == 1)), (a + 0.002, b - 0.002), WORN * (1.02, 0.90, 1.10)[j], worn=0.25)
    for x in (0.085, long - 0.085):
        for z in (0.07, deep - 0.07):
            s, t = (-1 if x < 0.5 else 1), (-1 if z < 0.3 else 1)
            k.beam(f.at(x + s * 0.030, 0.0, z + t * 0.012), f.at(x, top - 0.04, z), 0.062, 0.062, DARK * 1.15, up=f.x, chip=0.009, cut=0.4)
        k.beam(f.at(x, top - 0.085, 0.05), f.at(x, top - 0.085, deep - 0.05), 0.03, 0.09, DARK * 1.05, chip=0.005)
        k.beam(f.at(x, 0.15, 0.06), f.at(x, 0.15, deep - 0.06), 0.045, 0.05, DARK * 1.1, chip=0.008)
    k.beam(f.at(0.09, 0.15, deep / 2), f.at(long - 0.09, 0.15, deep / 2), 0.05, 0.05, WORN * 0.75, chip=0.012, cut=0.4)
    for z in (0.045, deep - 0.045):
        k.beam(f.at(0.08, top - 0.085, z), f.at(long - 0.08, top - 0.085, z), 0.025, 0.085, DARK, chip=0.004, cut=0.5)
    k.solid(f, (0, long), (0, deep), (0, top))
    on = lambda x, z, turn=0.0, y=0.0: f.on(x, top + y, z, turn=turn)
    # The stick of colours: a flat piece of wood with a tuft of each in a hole of its own.
    q = on(0.60, 0.43, 11)
    plank(k, q, (-0.25, 0.25), (0.0, 0.011), (-0.026, 0.026), PINE * 1.25, 0.003, worn=0)
    tones = (MADDER, MADDER * 1.9, ORANGE, ORANGE * vec(1.0, 1.35, 1.6), WELD, WELD * vec(1.1, 1.25, 1.8), MOSS * 1.5, MOSS, WOAD * 1.6, WOAD, WALNUT, FLEECE)
    order = (2, 0, 3, 1, 5, 4, 7, 6, 10, 8, 11, 9)
    for j, e in enumerate(order):
        if j == 7:
            continue  # That one he gave away.
        x = -0.225 + 0.45 * j / (len(tones) - 1) + g.uniform(-0.010, 0.010)
        lean, much = g.uniform(-0.75, 0.75), g.uniform(0.75, 1.35)
        for s in (-1, 0, 1) if j % 3 else (-1, 1):
            a, l = lean + 0.28 * s + g.uniform(-0.12, 0.12), g.uniform(0.045, 0.070) * much
            path = [q.at(x + 0.002 * s, 0.013, -0.012), q.at(x + a * 0.01, 0.022, 0.008), q.at(x + a * 0.025, 0.014, 0.030), q.at(x + a * 0.55 * l, 0.005 + 0.004 * abs(s), 0.030 + l * 0.6), q.at(x + a * l, 0.004, 0.030 + l)]
            k.yarn.shift = g.uniform(0, 1, 2)
            tube(k.yarn, path, np.array((0.0035, 0.0055, 0.0050, 0.0060, 0.0072)) * g.uniform(0.8, 1.1), tones[e] * g.uniform(0.85, 1.15), 5)
    # The mortar, with what was ground in it last.
    q = on(0.235, 0.195)
    stone = vec(0.36, 0.34, 0.30)
    lump(k, k.earthen, q, [(0.052, 0.0), (0.056, 0.010), (0.050, 0.022), (0.070, 0.070), (0.078, 0.108), (0.070, 0.112), (0.060, 0.085), (0.040, 0.050), (0.0, 0.040)], stone, 16, 0.03, 61)
    lump(k, k.hay, q.on(0, 0.052, 0), [(0.045, 0.0), (0.025, 0.010), (0.0, 0.013)], ORANGE * 0.8, 10, 0.2, 62)
    k.pole(q.at(-0.010, 0.058, 0.006), q.at(0.085, 0.172, -0.030), 0.011, WORN * 1.1, n=8, thin=1.25)
    lump(k, k.hay, on(0.375, 0.215), [(0.040, 0.0006), (0.026, 0.005), (0.010, 0.011), (0.0, 0.012)], ORANGE * 0.62, 13, 0.5, 63)
    for _ in range(46):
        x, z, s = 0.365 + g.normal(0, 0.035), 0.235 + g.normal(0, 0.035), g.uniform(0.0010, 0.0034)
        k.tint(k.clay, ORANGE * 0.55, 0.25)
        k.clay.face([on(x, z).at(s * cos(a), 0.0009 + 0.0004 * _ / 46, s * 1.4 * sin(a)) for a in g.uniform(0, 1) + np.linspace(0, 2 * pi, 6)[:-1]], UP, [(0, 0)] * 5)
    # Bags: madder, weld, and one that stands open with roots in it.
    bundle(k, on(0.115, 0.40, 30), 0.050, SHEET * 0.85, MADDER * 2, 65)
    bundle(k, on(0.055, 0.285, 70), 0.042, CANVAS * 1.15, HEMP, 66, k.sacking)
    q = on(0.47, 0.145)
    lump(k, k.sacking, q, [(0.0, 0.0), (0.060, 0.002), (0.074, 0.030), (0.070, 0.062), (0.080, 0.078), (0.074, 0.084), (0.058, 0.066), (0.030, 0.074), (0.0, 0.078)], CANVAS * 1.05, 13, 0.14, 67, 1.8)
    for _ in range(22):
        a, b, l = g.uniform(0, 2 * pi), g.uniform(0, 0.050), g.uniform(0.03, 0.060)
        p = q.at(b * cos(a), 0.083 - 6.0 * b * b + g.uniform(-0.002, 0.008), b * sin(a))
        d = q.way(g.normal(), g.normal() * 0.35, g.normal())
        k.pole(p - unit(d) * l / 2, p + unit(d) * l / 2, g.uniform(0.0035, 0.006), vec(0.24, 0.062, 0.022) * g.uniform(0.7, 1.4), k.clay, 5, 0.6)
    # Supper: a bowl with its spoon, the heel of a loaf, a rind of cheese and a mug that lies on its side.
    q = on(0.985, 0.36, 20)
    glaze = vec(0.33, 0.115, 0.030)
    turned(k, k.earthen, q, [(0.040, 0.0), (0.044, 0.008), (0.078, 0.034), (0.096, 0.062), (0.100, 0.066), (0.093, 0.066), (0.074, 0.038), (0.030, 0.018), (0.0, 0.015)], glaze, 18)
    lump(k, k.hay, q.on(0, 0.016, 0), [(0.050, 0.004), (0.034, 0.008), (0.0, 0.007)], vec(0.20, 0.12, 0.045), 11, 0.5, 68)
    spoon(k, q.on(0.012, 0.034, 0.0, turn=-35, roll=20), 0.17)
    loaf(k, on(1.14, 0.22, 35))
    wedge(k, on(0.800, 0.245, -62), 0.088, 0.042, 0.62)
    for _ in range(16):
        x, z, s = 1.02 + g.normal(0, 0.09), 0.25 + g.normal(0, 0.07), g.uniform(0.0016, 0.0042)
        if abs(x - 0.985) > 0.11 or abs(z - 0.36) > 0.11:
            k.tint(k.clay, vec(0.42, 0.27, 0.12), 0.3)
            k.lathe(k.clay, on(x, z, g.uniform(0, 90)), [(s, 0), (s * 0.8, s * 1.1), (0, s * 1.4)], 4)
    mug(k, on(0.905, 0.500, 68, 0.0405).on(0, 0, 0, roll=90), 0.040, 0.105, vec(0.20, 0.155, 0.085))
    jug(k, on(1.155, 0.47, 200), 0.076, 0.225, vec(0.30, 0.115, 0.035))
    wick = stub(k, on(0.66, 0.20, 140), 0.017, 0.060)
    flame(r.evening, wick, 300_000)
    shears(k, on(0.36, 0.49, -28))
    # A ball of yarn that has rolled, and its thread over the edge and across the floor.
    ball(k, on(0.865, 0.085, 0), 0.040, MADDER * 1.25, 71)
    # Beneath: a basket with fleece, and a stool that was pushed back.
    basket(k, place(1.62, 0, 10.93, 15), 0.20, 0.22)
    crumple(k, k.linen, place(1.62, 0.20, 10.93, 40), 0.185, 0.055, SHEET * 0.92, 120)


def crumple(k, m, f, r, high, colour, seed, mark=None):
    """Cloth that somebody has pressed down in a basket, with a corner of it over the brim."""
    n, rows = 24, 9
    p, uv, tones = [], [], []
    for i in range(rows + 1):
        t = i / rows
        row, shade = [], []
        for j in range(n + 1):
            a = 2 * pi * j / n
            c, s = cos(a), sin(a)
            o = r * 1.02 * t
            x, z = o * c / r, o * s / r
            fold = (1 - abs(rough(x * 1.7 + 0.8 * z, z * 1.1 + 4, seed))) ** 3 + 0.7 * (1 - abs(rough(x * 3.1 - z * 1.4, z * 3.3, seed + 1))) ** 4
            y = high * (1 - 0.75 * t ** 2.2) + 0.060 * fold * (1 - 0.6 * t ** 4) - 0.030
            over = float(np.exp(-(((a - 1.0) / 0.42) ** 2))) * max(0.0, t - 0.72) / 0.28
            row.append(f.at((o + 0.050 * over) * c, y * (1 - over) + over * (0.030 - 0.10 * over) + 0.035 * over * (1 - over) * 4, (o + 0.050 * over) * s))
            shade.append(0.72 + 0.34 * min(1.0, fold * 0.8 + 0.1))
        p.append(row)
        tones.append(shade)
        uv.append([(o * cos(2 * pi * j / n), o * sin(2 * pi * j / n)) for j in range(n + 1)])
    m.shift = k.r.uniform(0, 1, 2)
    surface(m, p, UP, lambda i, j: colour if mark is None or (i + 2 * j) % 11 > 1 else mark, np.array(uv), np.array(tones), both=0.0025)


def mug(k, f, r, high, colour):
    turned(k, k.earthen, f, [(r * 0.80, 0.0), (r * 0.98, high * 0.14), (r, high * 0.5), (r * 0.88, high * 0.86), (r * 0.95, high), (r * 0.85, high), (r * 0.78, high * 0.84), (r * 0.86, high * 0.45), (r * 0.7, high * 0.1), (0, high * 0.08)], colour, 14)
    tube(k.earthen, [f.at(r * (0.90 + 0.72 * cos(a) * (abs(a) < 1.58)), high * (0.52 + 0.27 * sin(a)), 0) for a in np.linspace(-pi / 2, pi / 2, 8)], r * 0.15, colour * 0.95, 6, ends=False)


def jug(k, f, r, high, colour):
    """A jug with a belly, a lip that somebody has knocked a piece off, and glaze that stopped half way down."""
    low = [(0.0, 0.002), (r * 0.62, 0.0), (r * 0.66, high * 0.03), (r * 0.88, high * 0.18), (r, high * 0.38)]
    up = [(r, high * 0.38), (r * 0.94, high * 0.55), (r * 0.70, high * 0.74), (r * 0.55, high * 0.84), (r * 0.60, high * 0.95), (r * 0.68, high), (r * 0.60, high * 0.995), (r * 0.48, high * 0.86), (r * 0.50, high * 0.70), (0, high * 0.60)]
    turned(k, k.earthen, f, low, CLAY * 1.55, 18, 0.03)
    turned(k, k.earthen, f, up, colour, 18, 0.03)
    tube(k.earthen, [f.at(r * 0.56 + r * 0.66 * sin(a) ** 0.8, high * (0.92 - 0.46 * a / pi), 0) for a in np.linspace(0.02, pi - 0.02, 10)], r * 0.13, colour * 0.9, 7, 0.7)


def spoon(k, f, long):
    k.tint(k.oak, WORN * 1.2, 0.05)
    k.pole(f.at(-long * 0.72, 0.006, 0), f.at(0.0, 0.0, 0), 0.0045, WORN * 1.2, n=6, thin=1.1)
    k.lathe(k.oak, f.on(0.022, -0.002, 0), [(0.0, -0.008), (0.018, -0.004), (0.025, 0.004), (0.022, 0.004), (0.012, -0.002), (0.0, -0.003)], 10)


def loaf(k, f):
    """The end of a round loaf, torn."""
    p, uv = [], []
    for i in range(7):
        a = pi / 2 * i / 6
        row, flat = [], []
        for j in range(12):
            t = pi * 1.06 * j / 11
            r = 0.082 * (1 + 0.06 * rough(cos(t) * 2, sin(t) * 2 + a, 131)) * cos(a * 0.96)
            row.append(f.at(r * cos(t), 0.070 * sin(a) * (1 + 0.07 * rough(t * 2, a * 2, 132)), r * sin(t)))
            flat.append((t * 0.08, a * 0.08))
        p.append(row)
        uv.append(flat)
    uv = np.array(uv)
    surface(k.crust, p, UP, lambda i, j: vec(0.38, 0.185, 0.065) * (1.25 if i > 3 else 1.0), uv)
    inner = []
    for i in range(5):
        t = i / 4
        inner.append([f.at(0.082 * (2 * j / 8 - 1) * 0.97, 0.070 * t * (1 - (2 * j / 8 - 1) ** 2) ** 0.5, -0.004 - 0.016 * rough(j * 0.9, t * 4, 133) * (0 < i < 4)) for j in range(9)])
    surface(k.crust, inner, -f.z, vec(0.62, 0.47, 0.27), grid(np.linspace(0, 0.07, 5), np.linspace(0, 0.16, 9)))


def wedge(k, f, r, high, wide):
    """A piece of hard cheese with its rind. It has dried and bent a little at the point."""
    n = 6
    arc = [(r * cos(wide * (j / n - 0.5)), r * sin(wide * (j / n - 0.5))) for j in range(n + 1)]
    ring = [*arc, (0.012, 0.004), (0.006, -0.003)]
    c, top = vec(0.56, 0.43, 0.20), lambda x: high * (0.86 + 0.14 * min(1.0, x / r)) - 0.0015 * sin(90 * x)
    k.tint(k.earthen, c, 0.0)
    k.earthen.face([f.at(x, top(x), z) for x, z in ring], f.y, ring, tones=[0.72] * (n + 1) + [1.0, 1.0])
    for j, (a, b) in enumerate(zip(ring, [*ring[1:], ring[0]])):
        out = f.way(b[1] - a[1], 0, a[0] - b[0])
        mid = f.at((a[0] + b[0]) / 2 - 0.045, 0, (a[1] + b[1]) / 2) - f.o
        out = out if out @ mid > 0 else -out
        m = k.crust if j < n else k.earthen
        k.tint(m, vec(0.27, 0.155, 0.060) if j < n else c * 0.92, 0.03)
        m.face([f.at(a[0], 0, a[1]), f.at(b[0], 0, b[1]), f.at(b[0], top(b[0]), b[1]), f.at(a[0], top(a[0]), a[1])], out, [(0, 0), (0.02, 0), (0.02, high), (0, high)])


def shears(k, f):
    """Shears of one piece, with a bow for a spring."""
    bow = [f.at(0.10 + 0.024 * sin(a), 0.006, 0.0 - 0.021 * cos(a)) for a in np.linspace(-0.3, pi + 0.3, 9)]
    tube(k.iron, bow, 0.0035, IRON * 3, 5, 0.6)
    for s in (-1, 1):
        k.pole(bow[0 if s < 0 else -1], f.at(0.0, 0.006, s * 0.010), 0.0036, IRON * 3, k.iron, 5, 1.0)
        k.tint(k.iron, IRON * 5, 0.05)
        k.iron.face([f.at(0.0, 0.007, s * 0.013), f.at(0.0, 0.007, s * -0.001), f.at(-0.105, 0.007, s * 0.006 - 0.004), f.at(-0.06, 0.007, s * 0.014)], UP, [(0, 0), (0, 0.012), (0.1, 0.01), (0.06, 0)])


def ball(k, f, r, colour, seed):
    """Yarn wound into a ball, in three directions."""
    g = np.random.default_rng(seed)
    lump(k, k.yarn, f, [(0.0, 0.0), (r * 0.60, r * 0.18), (r * 0.95, r * 0.66), (r, r), (r * 0.90, r * 1.42), (r * 0.52, r * 1.85), (0.0, 2 * r)], colour * 0.85, 11, 0.05, seed)
    for j in range(5):
        h = f.on(0, r, 0, turn=g.uniform(0, 360), pitch=g.uniform(-80, 80))
        ring = [h.at(r * 1.015 * cos(a), g.uniform(-0.002, 0.002), r * 1.015 * sin(a)) for a in np.linspace(0, 2 * pi, 12)]
        for a, b in zip(ring, ring[1:]):
            k.pole(a, b, 0.0026, colour * (1.0 + 0.04 * j), k.clay, 3, 1.0, ends=False, spread=0.03)


def basket(k, f, r, high, colour=vec(0.42, 0.28, 0.135), n=18, solid=True, handle=False):
    rings = [(0.0, 0.006), (r * 0.78, 0.0), (r * 0.86, high * 0.25), (r * 0.95, high * 0.62), (r, high)]
    k.tint(k.wicker, colour, 0.05)
    k.lathe(k.wicker, f, rings, n)
    k.lathe(k.wicker, f, [(r * 0.97, high), (r * 0.91, high * 0.6), (r * 0.82, high * 0.25), (0.0, high * 0.2)], n)
    # A brim of rods that go round each other.
    for s in (0, 1):
        ring = [f.at((r + 0.004 * cos(5 * a + pi * s)) * cos(a), high + 0.006 + 0.008 * sin(5 * a + pi * s), (r + 0.004 * cos(5 * a + pi * s)) * sin(a)) for a in np.linspace(0, 2 * pi, 31)]
        tube(k.clay, ring, 0.0065, colour * vec(0.75, 0.68, 0.6) * (0.8 + 0.3 * s), 4, ends=False)
    if handle:
        tube(k.clay, [f.at(r * cos(a), high * 0.9 + 0.20 * sin(a), 0) for a in np.linspace(0, pi, 13)], 0.008, colour * 0.6, 5)
    if solid:
        k.drum(f, r, (0, high))


# --- The rest of the house's things, and what people wear ----------------------------------------------------------
def rough_stool(k, f, high=0.45, r=0.165, seat=True):
    """Three legs in a slab that was round once."""
    lump(k, k.oak, f.on(0, high - 0.045, 0), [(0.0, 0.0), (r * 0.94, 0.0), (r, 0.010), (r * 0.99, 0.036), (r * 0.95, 0.045), (0.0, 0.042)], WORN * 0.95, 16, 0.025, 141, level=True)
    for j in range(3):
        a = 2 * pi * j / 3 + 0.5
        k.pole(f.at(r * 1.20 * cos(a), 0, r * 1.20 * sin(a)), f.at(r * 0.55 * cos(a), high - 0.02, r * 0.55 * sin(a)), 0.019, DARK * 1.2, n=7, thin=0.85, ends=False)
    k.drum(f, r, (0, high))


def chest(r):
    """A chest with two birds on it. Something was in the way when the lid came down."""
    k, g = r.k, r.r
    long, deep, high = 0.92, 0.46, 0.54
    f = place(4.765, 0, 13.72, -90)  # X to the south along the wall, Z out into the room.
    h = f
    lid = 0.060
    figure(k, h, (0.012, long - 0.012), (0.075, high - lid), deep, (640 + 10, 768 + 22, 1024 - 10, 1024 - 8), parts=6, rows=3)
    for z0, z1, skip in ((0.0, deep, "f"),):
        coated(k, h, (0.0, long), (0.055, high - lid), (z0, z1), RUST * 0.95, "dub" + skip, grain=0)
    for x in (0.0, long):
        k.beam(h.at(x + (0.022 if x < 0.5 else -0.022), 0.0, deep - 0.012), h.at(x + (0.022 if x < 0.5 else -0.022), high - lid, deep - 0.012), 0.055, 0.045, RUST * 0.8, up=h.z, m=k.coat, chip=0.007, cut=0.25)
    k.beam(h.at(-0.01, 0.045, deep / 2), h.at(long + 0.01, 0.045, deep / 2), deep + 0.02, 0.05, DARK * 0.9, chip=0.008, cut=0.4)
    # The lid is ajar by the breadth of a sleeve.
    c = h.on(0, high - lid, 0.0, pitch=-3.2)
    for j in range(2):
        plank(k, c, (-0.022, long + 0.022), (0.0, 0.032), (deep * 0.52 * j, deep * (0.52 if j == 0 else 1.0) + (0.0 if j == 0 else 0.024)), RUST * (0.95, 1.1)[j], m=k.coat, spread=0.05, worn=0.2)
    for x in (long * 0.17, long * 0.83):
        k.beam(c.at(x, 0.034, 0.0), c.at(x, 0.034, deep + 0.022), 0.032, 0.005, IRON * 1.4, m=k.iron, chip=0, cut=0.12)
        k.beam(c.at(x, 0.036, deep + 0.026), c.at(x, -0.05, deep + 0.026), 0.032, 0.005, IRON * 1.4, up=c.z, m=k.iron, chip=0)
        for z in (0.05, 0.20, 0.36):
            k.lathe(k.iron, c.on(x + k.r.uniform(-0.005, 0.005), 0.036, z), [(0.0075, 0.0), (0.005, 0.004), (0.0, 0.005)], 6)
    k.plain(k.iron, h, (long / 2 - 0.042, long / 2 + 0.042), (high - lid - 0.125, high - lid - 0.012), (deep, deep + 0.006), IRON * 1.6, "b")
    k.plain(k.clay, h, (long / 2 - 0.005, long / 2 + 0.005), (high - lid - 0.085, high - lid - 0.055), (deep + 0.005, deep + 0.0068), SOOT * 0.3, "b")
    # The sleeve that hangs out.
    p, uv = [], []
    for i in range(10):
        t = i / 9
        row = []
        for j in range(8):
            s = j / 7 - 0.5
            y = high - lid + 0.008 - max(0.0, t - 0.14) * 0.25
            z = deep - 0.02 + min(t, 0.14) * 0.36 + 0.010 + 0.016 * sin(9 * s + 3 * t) * t
            row.append(h.at(0.64 + s * (0.13 + 0.05 * t) + 0.03 * t * t, y, z))
        p.append(row)
        uv.append([(j * 0.02, t * 0.27) for j in range(8)])
    surface(k.linen, p, h.z, lambda i, j: vec(0.30, 0.36, 0.34) * (0.7 if i == 8 else 1.0), np.array(uv), both=0.004)
    k.solid(h, (0, long), (0, deep), (0, high))
    # On it: a folded blanket for the cold, and a hat.
    top = h.on(0.25, high + 0.012, deep * 0.44, turn=-5, pitch=-3.2)
    folded(k, k.wool, top.on(0.0, 0.0, 0.0, turn=-4), 0.42, 0.33, 0.088, MOSS * 1.2, 150, 2)
    folded(k, k.linen, top.on(0.015, 0.086, 0.010, turn=11), 0.33, 0.27, 0.052, vec(0.50, 0.42, 0.29), 151, 2)


def folded(k, m, f, wide, deep, high, colour, seed, n=3):
    """A cloth folded flat and not by a ruler: its front shows the rounded folds one over the other, its ends the edges of the layers, and the top lies as it will."""
    ply = high / n
    for j in range(n):
        y0 = ply * j
        top = j == n - 1
        slip, turn = 0.006 * rough(j * 3.1, 1, seed), 0.012 * rough(j * 2.3, 5, seed)
        rim = [(-deep / 2, 0.0), *((deep / 2 - ply * 0.5 + ply * 0.55 * sin(a), ply * 0.5 - ply * 0.5 * cos(a)) for a in np.linspace(0.2, pi, 6))]
        rim += [(deep * e, ply) for e in ((0.30, 0.10, -0.10, -0.30, -0.44) if top else ())] + [(-deep / 2, ply * (0.72 if top else 1.0))]
        xs = [-0.5, -0.48, -0.42, -0.24, -0.08, 0.08, 0.24, 0.42, 0.48, 0.5]
        p = []
        for s in xs:
            x, pinch = s * wide * (1 - 0.010 * (j % 2)), {0.5: 0.25, 0.48: 0.74}.get(abs(s), 1.0)
            row = []
            for z, y in rim:
                sag = (-0.16 * high * (1 - (2 * s) ** 2) + 0.016 * rough(x * 6, z * 6, seed + 7) + 0.016 * (1 - abs(rough(x * 4 + 3, z * 9, seed + 8))) ** 6) * (top and y > ply * 0.9)
                row.append(f.at(x + slip + turn * z, y0 + ply * 0.5 + (y - ply * 0.5) * pinch + sag + 0.003 * rough(x * 6, j * 2.0, seed + 3), z + 0.006 * rough(x * 5, j, seed + 1)))
            p.append(row)
        run = np.concatenate([[0], np.cumsum([hypot(a[0] - b[0], a[1] - b[1]) for a, b in zip(rim, rim[1:])])])
        m.shift = k.r.uniform(0, 1, 2)
        dim = np.array([[0.62 if 0 < e < 2 or (not top and e == len(rim) - 2) else 1.0 for e in range(len(rim))] for _ in xs])
        surface(m, p, None, colour * (1 + 0.06 * rough(j, 3, seed)), grid(np.array(xs) * wide, run), dim, centre=f.at(0, y0 + ply * 0.5, 0))
        for row, way in ((p[0], -f.x), (p[-1], f.x)):
            m.brush = colour * 0.72
            m.face(row, way, [(z, y) for z, y in rim])


def garment(k, f, wide, long, colour, seed, hem=None, m=None):
    """A cloak on a peg, by the loop in its neck. The hood falls over, the shoulders slope, and from there it hangs almost straight, in folds that are
    deep at the foot. It lies against the wall on one side more than on the other."""
    m = m or k.wool
    n, rows = 32, 14
    g = np.random.default_rng(seed)
    folds, where = g.uniform(0.45, 1.5, 12), np.cumsum(g.uniform(0.6, 1.5, 12))
    where = (where - where[0]) / (where[-1] - where[0]) * 2 - 1
    wave = lambda s: np.tanh(1.7 * sin(np.interp(s, where, pi * np.arange(12)) + 0.4)) * np.interp(s, where, folds)
    p, uv, tones = [], [], []
    for i in range(rows + 1):
        t = (i / rows) ** 1.25
        row, flat, shade = [], [], []
        w = wide / 2 * (0.13 + 0.62 * (1 - np.exp(-t / 0.085)) + 0.25 * t)
        for j in range(n + 1):
            s = 2 * j / n - 1
            a = s * pi * 0.52
            much = float(smooth((t - 0.03) / 0.5))
            fold = wave(s + 0.10 * sin(3 * t + seed) * t)
            deep = (0.040 + 0.055 * (1 - np.exp(-t / 0.12)) + 0.030 * t) * (0.25 + 0.75 * cos(a) ** 0.7 if cos(a) > 0 else 0.25) + 0.042 * (fold + 0.4) * much * (0.4 + 0.6 * cos(a))
            drop = -long * t * (1 + 0.05 * s) - 0.045 * abs(s) * (1 - np.exp(-t / 0.05)) + 0.012 * fold * t
            row.append(f.at(w * sin(a) + 0.035 * t * t + 0.018 * fold * much, drop, max(0.004, deep + 0.006)))
            flat.append((s * wide * 0.8, t * long))
            shade.append((1 + 0.20 * fold * much) * (1 - 0.30 * max(0.0, t - 0.80) / 0.20) * (0.42 if j == n // 2 + 2 and t > 0.10 else 1.0))
        p.append(row)
        uv.append(flat)
        tones.append(shade)
    m.shift = g.uniform(0, 1, 2)
    surface(m, p, f.z, (lambda i, j: hem if hem is not None and i == rows - 1 else colour), np.array(uv), np.clip(np.array(tones), 0.35, 1.4), both=0.006)
    tube(m, [f.at(0.016, -0.02, 0.030), f.at(0.010, 0.018, 0.012), f.at(-0.010, 0.018, 0.012), f.at(-0.016, -0.02, 0.030)], 0.005, colour * 0.8, 4, ends=False)
    # The hood, which hangs in front with its opening down.
    q, flat = [], []
    for i in range(8):
        t = i / 7
        row = []
        for j in range(11):
            s = 2 * j / 10 - 1
            a = s * pi * 0.5
            w = 0.045 + 0.085 * sin(pi * min(1.0, 0.15 + 0.72 * t)) ** 0.8
            row.append(f.at(w * sin(a) + 0.02 * t, -0.005 - 0.30 * t - 0.035 * cos(a) * t + 0.01 * sin(7 * s), 0.060 + 0.018 * sin(pi * t) + (0.050 + 0.030 * sin(pi * t)) * cos(a) + 0.010 * sin(5 * s + 6 * t) * t))
        q.append(row)
        flat.append([(s * 0.14, t * 0.3) for s in np.linspace(-1, 1, 11)])
    surface(m, q, f.z, colour * 1.06, np.array(flat), np.array([[1.0 - 0.25 * (i == 7)] * 11 for i in range(8)]), both=0.006)


def pegs(r, face, x, y, count, turn=0):
    k, w = r.k, r.w[face.w.side].f
    k.beam(w.at(x[0], y, 0.020), w.at(x[1], y + turn, 0.020), 0.032, 0.095, WORN * 0.62, chip=0.006, cut=0.3)
    out = []
    for j in range(count):
        a = x[0] + (x[1] - x[0]) * (j + 0.5) / count
        b = y + turn * (j + 0.5) / count
        k.pole(w.at(a, b, 0.03), w.at(a + k.r.uniform(-0.004, 0.004), b + 0.030, 0.125), 0.012, WORN * k.r.uniform(0.7, 1.0), n=7, thin=0.8)
        out.append(w.on(a, b + 0.018, 0.075))
    return out


def hat(k, f, colour):
    """A hat of felt with a broad brim that has been rained on."""
    p, uv = [], []
    rings = [(0.0, 0.115), (0.045, 0.118), (0.078, 0.100), (0.090, 0.060), (0.094, 0.018), (0.105, 0.004), (0.145, -0.002), (0.178, -0.004)]
    for i, (q, y) in enumerate(rings):
        row, flat = [], []
        for j in range(19):
            a = 2 * pi * j / 18
            wave = 0.028 * sin(2 * a + 0.6) * max(0.0, (q - 0.10) / 0.08) + 0.008 * sin(5 * a) * max(0.0, (q - 0.10) / 0.08)
            dent = -0.022 * np.exp(-((a - pi) / 0.9) ** 2) * (q < 0.08)
            row.append(f.at(q * cos(a), y + wave + dent, q * 1.06 * sin(a)))
            flat.append((q * cos(a), q * sin(a)))
        p.append(row)
        uv.append(flat)
    surface(k.wool, p, f.y, lambda i, j: colour if i != 3 else colour * 0.45, np.array(uv), both=0.005)


def satchel(k, f):
    """A leather bag on a strap, fat at the foot, with a flap."""
    n, rows = 10, 8
    for side in (1, -1):
        p, uv = [], []
        for i in range(rows + 1):
            t = i / rows
            row = []
            for j in range(n + 1):
                s = 2 * j / n - 1
                fat = 0.065 * max(0.0, 1 - s**4) ** 0.5 * (0.25 + 0.75 * sin(pi * min(1, 0.12 + 0.80 * t)) ** 0.8)
                row.append(f.at(s * 0.145 * (0.90 + 0.12 * t), -0.42 - 0.235 * t + 0.008 * s * s, 0.055 + side * fat * (1.0 if side > 0 else 0.5)))
            p.append(row)
            uv.append([(j * 0.03, t * 0.235) for j in range(n + 1)])
        surface(k.hide, p, f.z * side, vec(0.26, 0.125, 0.052), np.array(uv))
    p = [[f.at(s * 0.147 * (1 - 0.10 * t), -0.412 - 0.15 * t * (1 - 0.35 * s * s), 0.058 + 0.072 * sin(pi * min(1, 0.10 + 0.55 * t)) * max(0.05, 1 - s**4) ** 0.5 + 0.006) for s in np.linspace(-1, 1, 9)] for t in np.linspace(0, 1, 6)]
    surface(k.hide, p, f.z, vec(0.20, 0.092, 0.040), grid(np.linspace(0, 0.16, 6), np.linspace(0, 0.29, 9)), both=0.004)
    k.plain(k.iron, f, (-0.012, 0.012), (-0.555, -0.525), (0.126, 0.131), IRON * 4, "b")
    for s in (-1, 1):
        q = [f.at(s * 0.012, 0.004, 0.030), f.at(s * 0.055, -0.14, 0.055), f.at(s * 0.115, -0.30, 0.060), f.at(s * 0.140, -0.44, 0.058)]
        tube(k.hide, q, 0.011, vec(0.17, 0.078, 0.034), 4, 0.25, pi / 4)


def boot(k, f, high, colour, slump=0.0, seed=1):
    """An ankle boot of soft leather, turned, with a sole that stands out a little, a seam round it and a lace. The toe is along Z."""
    hide = lambda p, ref, c, uv, **more: surface(k.hide, p, ref, c, np.asarray(uv) * 1.6, **more)
    # The outline of the sole, by its length: to the left and to the right.
    foot = [(-0.128, 0.014), (-0.118, 0.028), (-0.090, 0.036), (-0.050, 0.035), (-0.010, 0.034), (0.035, 0.042), (0.070, 0.047), (0.105, 0.040), (0.132, 0.024), (0.146, 0.008)]
    inner = lambda z: 0.010 * max(0.0, (z + 0.02) / 0.16) ** 1.5
    ring = [(inner(z) - w, z) for z, w in foot] + [(inner(z) + w * 0.92, z) for z, w in foot[::-1]]
    wider = [(x * 1.07, z * 1.03) for x, z in ring]
    k.hide.shift, k.hide.brush = k.r.uniform(0, 1, 2), colour * 0.42
    for (a, b), (c, d) in zip(wider, wider[1:] + wider[:1]):
        k.hide.face([f.at(a, 0, b), f.at(c, 0, d), f.at(c, 0.008, d), f.at(a, 0.008, b)], f.way((a + c) / 2, 0, (b + d) / 2), [(0, 0), (0.02, 0), (0.02, 0.01), (0, 0.01)])
    for y, way, c in ((0.008, 1, 0.50), (0.0, -1, 0.40)):
        k.hide.brush = colour * c
        k.hide.face([f.at(x, y, z) for x, z in wider], f.y * way, [(x, z) for x, z in wider])
    # The upper, from the heel to the toe: how high it is over the middle.
    rise = lambda z: np.interp(z, (-0.128, -0.105, -0.03, 0.01, 0.045, 0.085, 0.120, 0.146), (0.055, 0.090, 0.098, 0.086, 0.064, 0.048, 0.036, 0.016))
    p, uv = [], []
    for z, w in foot:
        h, row = rise(z), []
        for a in np.linspace(0, pi, 11):
            bulge_ = 1 + 0.10 * sin(a) * (1 if z < 0.03 else 0.6)
            row.append(f.at(inner(z) - w * cos(a) * bulge_ * (1 if a < pi / 2 else 0.92), 0.006 + h * sin(a) ** 0.72 - 0.005 * (1 - abs(rough(a * 2, z * 30, seed))) ** 4 * (0.0 < z < 0.08), z))
        p.append(row)
        uv.append([(0.017 * j, z) for j in range(11)])
    hide(p, f.at(0, 0.02, 0), colour, uv, centre=f.at(0, 0.01, 0.0))
    # The leg: it folds over its own weight.
    rows, middles, m = [], [], 9
    for i in range(m):
        t = i / (m - 1)
        r = 0.041 + 0.012 * t + 0.0055 * sin(11 * t + seed) * (0.4 + slump)
        c = f.at(0.030 * slump * sin(3.2 * t) * t, 0.072 + high * t * (1 - 0.38 * slump * t), -0.058 - 0.055 * slump * t * t)
        middles.append(c)
        rows.append([c + f.way(r * cos(a), (0.012 * slump * sin(2 * a + seed) + 0.006 * sin(3 * a + 1)) * t, r * 1.20 * sin(a)) for a in np.linspace(0, 2 * pi, 15)])
    flat = np.array([[(0.022 * j, high * i / (m - 1)) for j in range(15)] for i in range(m)])
    tone = np.array([[0.72 + 0.30 * abs(sin(11 * i / (m - 1) + seed)) * (0.4 + 0.6 * slump) + 0.20 * (1 - slump)] * 15 for i in range(m)])
    hide(rows, middles[m // 2], lambda i, j: colour * (1.0 if i < m - 2 else 1.25), flat, tones=tone, close=True)
    within = [[c + (e - c) * 0.91 for e in row] for c, row in zip(middles, rows)][::-1]
    hide(within[:5], middles[m // 2] + f.y * 9, colour * 0.40, flat[:5])
    surface(k.hide, [rows[-1], within[0]], f.y, colour * 1.1, np.array([flat[0], flat[0] + (0, 0.005)]))
    # A lace through the front, tied on the outer side.
    for y in (0.095, 0.125):
        t = (y - 0.072) / high
        c = f.at(0.030 * slump * sin(3.2 * t) * t, y, -0.058 - 0.055 * slump * t * t)
        loop = [c + f.way(0.0475 * cos(a), 0.004 * sin(2 * a), 0.0565 * sin(a)) for a in np.linspace(0, 2 * pi, 13)]
        tube(k.hide, loop, 0.0028, colour * 0.55, 4, ends=False)
    tube(k.hide, [loop[0], loop[0] + f.way(0.012, -0.02, 0.01), loop[0] + f.way(0.010, -0.055, 0.016)], 0.0025, colour * 0.55, 4)


def herbs(k, p, long, stalk, heads, count, seed, tie=True):
    """A bunch hung by its foot to dry. Its heads are all at the end, and it spreads there."""
    g = np.random.default_rng(seed)
    k.pole(p + UP * 0.10, p, 0.0025, HEMP, k.rope_batch, 4, 1.0, ends=False)
    k.pole(p + UP * 0.006, p - UP * 0.020, 0.017, HEMP, k.rope_batch, 7, 1.0)
    for j in range(count):
        a, out = g.uniform(0, 2 * pi), g.uniform(0.02, 0.10) ** 1.0
        l = long * g.uniform(0.75, 1.08)
        top = p + vec(0.010 * cos(a), 0.035 * g.random(), 0.010 * sin(a))
        mid = p + vec(out * 0.45 * cos(a), -l * 0.55, out * 0.45 * sin(a))
        end = p + vec(out * cos(a), -l, out * sin(a))
        c = stalk * g.uniform(0.7, 1.25)
        for s, t in ((top, mid), (mid, end)):
            k.pole(s, t, 0.0022, c, k.clay, 3, 0.9, ends=False)
        f = place(0, 0, 0, g.uniform(0, 360))
        f.o = mid + (end - mid) * g.uniform(0.0, 0.5)
        leafy(k, f.on(0, 0, 0, roll=-g.uniform(30, 75)), g.uniform(0.04, 0.07), 0.016, stalk * g.uniform(0.8, 1.3), 0.4, fold=0.3)
        if heads is not None:
            f.o = end
            h = f.on(0, 0, 0, pitch=180 + g.uniform(-30, 30))
            r = g.uniform(0.014, 0.021)
            k.tint(k.wool, heads, 0.22)
            k.lathe(k.wool, h, [(r * 0.25, -0.010), (r, 0.002), (r * 0.75, 0.010), (0.0, 0.006)], 8)


def washstand(r):
    """Three legs, a board with a hole for the basin, and water that nobody has carried down."""
    k, g = r.k, r.r
    f = place(4.46, 0, 15.46)
    high = 0.74
    lump(k, k.oak, f.on(0, high - 0.032, 0), [(0.0, 0.0), (0.245, 0.0), (0.255, 0.010), (0.250, 0.030), (0.0, 0.032)], WORN * 0.85, 18, 0.018, 161, level=True)
    for j in range(3):
        a = 2 * pi * j / 3 + 0.35
        k.beam(f.at(0.27 * cos(a), 0, 0.27 * sin(a)), f.at(0.20 * cos(a), high - 0.03, 0.20 * sin(a)), 0.042, 0.042, DARK * 1.2, up=f.way(sin(a), 0, -cos(a)), chip=0.006, cut=0.4)
        b = 2 * pi * (j + 1) / 3 + 0.35
        k.pole(f.at(0.252 * cos(a), 0.22, 0.252 * sin(a)), f.at(0.252 * cos(b), 0.22, 0.252 * sin(b)), 0.013, DARK * 1.3, n=6, thin=1.0)
    k.drum(f, 0.25, (0, high))
    b = f.on(-0.035, high, 0.005)
    white = vec(0.55, 0.47, 0.33)
    turned(k, k.earthen, b, [(0.070, 0.0), (0.078, 0.008), (0.125, 0.040), (0.158, 0.082), (0.174, 0.090), (0.176, 0.096), (0.150, 0.092), (0.118, 0.050)], white, 22, 0.03)
    k.tint(k.clay, vec(0.42, 0.155, 0.040), 0.0)
    for (r0, r1), much in (((0.146, 0.128), 0.50), ((0.128, 0.09), 0.86), ((0.09, 0.0), 1.05)):
        k.clay.brush = vec(0.36, 0.145, 0.045) * much
        k.lathe(k.clay, b, [(r0, 0.0725), (r1, 0.0725)], 22)
    jug(k, f.on(0.165, high, 0.135, turn=120), 0.062, 0.215, white * 0.95)
    # A towel on its nail, with the marks of two hands that were not clean.
    w = r.w["end"]
    x = w.at(4.10)
    k.pole(w.f.at(x, 1.50, 0.0), w.f.at(x, 1.515, 0.055), 0.005, IRON, k.iron, 5, 1.0)
    p, uv = [], []
    for i in range(13):
        t = i / 12
        row = []
        for j in range(13):
            s = 2 * j / 12 - 1
            wide = 0.02 + 0.115 * t**0.55
            row.append(w.f.at(x + s * wide + 0.010 * sin(5 * t), 1.508 - 0.60 * t + 0.02 * s * t, 0.030 + 0.020 * (1 - abs(s)) + 0.014 * sin(8 * s + 2 * t) * float(smooth(t / 0.3))))
        p.append(row)
        uv.append([(j * 0.025, t * 0.6) for j in range(13)])
    mark = lambda i, j: (i in (7, 8) and j in (3, 4)) or (i in (8, 9) and j in (8, 9))
    surface(k.linen, p, w.f.z, lambda i, j: ORANGE * vec(0.95, 1.5, 4.0) if mark(i, j) else SHEET * (1.0 if i != 11 else 0.55), np.array(uv), both=0.003)
    # A pail to empty it in, and a pot for the night that stands where one finds it in the dark.
    tub(k, place(3.86, 0, 15.52, 50), 0.135, 0.235, vec(0.16, 0.085, 0.035), 12)


def hand(k, face, x, y, turn, colour, size=1.0, right=1):
    """A hand that somebody set against the lime while it was wet with colour."""
    def dab(a, b, rx, ry, lean, strong):
        c, s = cos(turn), sin(turn)
        ring = []
        for q in np.linspace(0, 2 * pi, 10)[:-1]:
            p, o = rx * cos(q), ry * sin(q)
            p, o = a * right + p * cos(lean) - o * sin(lean), b + p * sin(lean) + o * cos(lean)
            ring.append((x + size * (p * c - o * s), y + size * (p * s + o * c)))
        k.tint(k.clay, colour * strong, 0.0)
        k.clay.face([face.at(u, v, 0.0022) for u, v in ring], face.w.f.z, [(0, 0)] * len(ring))
    dab(0.0, 0.0, 0.034, 0.038, 0.0, 1.0)
    dab(0.004, -0.028, 0.026, 0.020, 0.0, 1.15)
    for j, (a, b, l, lean) in enumerate(((-0.030, 0.062, 0.027, 0.16), (-0.010, 0.074, 0.030, 0.05), (0.011, 0.072, 0.029, -0.06), (0.030, 0.056, 0.023, -0.20))):
        dab(a, b, 0.0078, l, lean * right, 1.0 + 0.08 * (j % 2))
    dab(-0.050, 0.012, 0.0095, 0.027, 0.75 * right, 1.05)


def mat(k, f, long, wide):
    """A mat of plaited rush. One corner curls, and there is a hole where the bed stands nearest."""
    a, b = np.linspace(-long / 2, long / 2, 15), np.linspace(-wide / 2, wide / 2, 9)
    def spot(x, z):
        curl = 0.050 * max(0.0, (x / long + z / wide) - 0.72) ** 1.3 * 4 + 0.022 * max(0.0, (-x / long + z / wide) - 0.76) * 4
        return f.at(x + 0.012 * sin(7 * z), 0.011 + 0.004 * rough(x * 4, z * 4, 191) + curl, z + 0.010 * sin(5 * x + 1))
    p = [[spot(x, z) for z in b] for x in a]
    tones = np.array([[(0.80 if i in (0, 14) or j in (0, 8) else 1.0) * (1 + 0.15 * rough(x * 2, z * 2, 193)) for j, z in enumerate(b)] for i, x in enumerate(a)])
    k.rush.shift = np.zeros(2)
    surface(k.rush, p, UP, vec(0.42, 0.315, 0.170), grid(a, b)[..., ::-1], tones, both=0.009)
    # Its edge is bound with cord.
    rim = [spot(x, b[0]) for x in a] + [spot(a[-1], z) for z in b[1:]] + [spot(x, b[-1]) for x in a[::-1][1:]] + [spot(a[0], z) for z in b[::-1][1:]]
    tube(k.rope_batch, [q - UP * 0.003 for q in rim], 0.0075, HEMP * 0.75, 5, ends=False)


def small_things(r, faces):
    k, g = r.k, r.r
    north, east, west, south = (faces[s] for s in ("front", "east", "west", "end"))
    # A shelf over the table.
    w = r.w["front"]
    y = 1.50
    shelf(k, w.f, (0.30, 1.52), y, 0.22, 0.032, WORN * 0.95)
    on = lambda x, z=0.11, turn=0.0: w.f.on(x, y + 0.001, z, turn=turn)
    jug(k, on(0.43, 0.115, 60), 0.064, 0.185, vec(0.11, 0.15, 0.055))
    mug(k, on(0.565, 0.10, 220), 0.042, 0.095, vec(0.30, 0.115, 0.035))
    mug(k, on(0.665, 0.125, 190), 0.040, 0.088, vec(0.24, 0.085, 0.028))
    # A dish that was broken and is in one piece again, by its rivets.
    d = w.f.on(0.86, y + 0.128, 0.045, pitch=76)
    turned(k, k.earthen, d, [(0.06, -0.022), (0.118, 0.0), (0.126, 0.004), (0.120, 0.008), (0.070, -0.010)], vec(0.56, 0.47, 0.32), 22)
    turned(k, k.earthen, d, [(0.070, -0.010), (0.0, -0.012)], ORANGE * 0.75, 22)
    crack = [d.at(a, 0.0012 + h, b) for a, b, h in ((-0.116, 0.020, 0.005), (-0.06, 0.012, -0.007), (0.00, -0.006, -0.010), (0.05, 0.004, -0.009), (0.115, -0.014, 0.005))]
    for a, b in zip(crack, crack[1:]):
        k.pole(a, b, 0.0011, SOOT, k.clay, 3, 1.0, ends=False)
    # A box of bark with a lid, a little ox that a child had, and a heap of candle ends.
    b = on(1.085, 0.11, 10)
    turned(k, k.coat, b, [(0.0, 0.0), (0.066, 0.0), (0.066, 0.062), (0.071, 0.062), (0.071, 0.086), (0.066, 0.090), (0.0, 0.091)], vec(0.38, 0.215, 0.095), 20)
    little_ox(k, on(1.285, 0.115, 205))
    k.pole(on(1.43).at(0.0, 0.012, -0.05), on(1.43).at(0.012, 0.012, 0.045), 0.011, vec(0.72, 0.60, 0.38), k.wax, 7, 0.9)
    k.pole(on(1.43).at(0.026, 0.011, -0.03), on(1.43).at(0.020, 0.011, 0.060), 0.010, vec(0.66, 0.54, 0.33), k.wax, 7, 0.9)
    # Things on nails under it.
    for x, l in ((1.35, 0.0),):
        k.pole(w.f.at(x, 1.36, 0.0), w.f.at(x, 1.372, 0.04), 0.004, IRON, k.iron, 5, 1.0)
    # Pegs over the chest, with what people left.
    a = r.w["east"]
    at = pegs(r, east, (a.at(13.62), a.at(15.12)), 1.66, 5, -0.012)
    garment(k, at[3], 0.50, 1.02, vec(0.115, 0.100, 0.062), 7, vec(0.07, 0.058, 0.036))
    satchel(k, at[1])
    hat(k, at[0].on(0, -0.055, 0.035, pitch=78, turn=0), vec(0.13, 0.085, 0.050))
    # A candle by the head of the bed, on a bracket, and the soot of all those before it.
    x = w.at(4.36)
    k.beam(w.f.at(x, 1.345, 0.0), w.f.at(x, 1.345, 0.165), 0.13, 0.024, WORN * 0.8, chip=0.005)
    k.knee(w.f.at(x, 1.16, 0.02), w.f.at(x, 1.33, 0.13), DARK, 0.03, 0.03, bow=0.02)
    wick = stub(k, w.f.on(x, 1.358, 0.095, turn=50), 0.018, 0.095)
    flame(r.evening, wick, 260_000)
    # Somebody has counted nights with the point of a knife.
    k.tint(k.clay, vec(0.62, 0.54, 0.40), 0.0)
    for j in range(17):
        u = w.at(3.28) + 0.021 * j + 0.012 * (j // 5) + g.uniform(-0.003, 0.003)
        lean, h = g.uniform(-0.006, 0.006), g.uniform(0.042, 0.055)
        k.clay.face([north.at(u - 0.0015, 1.36, 0.0018), north.at(u + 0.0015, 1.36, 0.0018), north.at(u + 0.0011 + lean, 1.36 + h, 0.0018), north.at(u - 0.0011 + lean, 1.36 + h, 0.0018)], w.f.z, [(0, 0)] * 4)
    # The hands of the last guest by the door.
    d = r.w["end"]
    hand(k, south, d.at(3.35), 1.22, 0.16, ORANGE * vec(0.72, 0.60, 0.8))
    hand(k, south, d.at(3.47), 0.90, -0.35, ORANGE * vec(0.66, 0.66, 1.0), 0.97, -1)
    # A broom behind the door, and a rolled tick with a cord round it.
    broom(k, place(1.70, 0, 15.60), r.w["end"].f)
    rolled(k, place(1.02, 0, 15.52, 5))


def on_the_walls(r, faces):
    """What has been mended, what has not, and what hangs there."""
    k = r.k
    north, east, west, south = (faces[s] for s in ("front", "east", "west", "end"))
    a, b, c, d = (r.w[s].at for s in ("front", "east", "west", "end"))
    lime = vec(0.60, 0.53, 0.40)
    patch(k, north, a(3.42), 1.86, 0.17, 0.12, lime, 501)
    patch(k, north, a(2.20), 0.42, 0.13, 0.17, lime * vec(0.95, 0.80, 0.62), 503)
    patch(k, west, c(14.25), 0.62, 0.12, 0.22, lime * vec(0.96, 0.86, 0.72), 507)
    scar(k, west, c(13.05), 0.36, 0.23, 0.17, 509)
    patch(k, south, d(3.78), 1.95, 0.20, 0.10, lime, 511)
    patch(k, east, b(14.55), 2.00, 0.12, 0.09, lime, 515)
    for side, w, x, y, what in ((south, r.w["end"], d(1.17), 1.86, "sieve"), (west, r.w["west"], c(15.12), 1.84, "coil")):
        k.pole(w.f.at(x, y, 0.0), w.f.at(x, y + 0.018, 0.095), 0.011, WORN * 0.8, n=7, thin=0.8)
        sieve(k, w.f.on(x + 0.01, y - 0.195, 0.004, roll=8)) if what == "sieve" else coil(k, w.f.on(x, y + 0.012, 0.0))
    # His other shirt hangs between the two posts, where the light comes.
    w = r.w["front"].f
    shirt(k, w.on(a(2.40), 1.90, 0.0), SHEET * 0.88, 5, ORANGE * vec(0.72, 0.95, 2.2))
    k.pole(w.at(a(2.40), 1.885, 0.0), w.at(a(2.40), 1.905, 0.085), 0.006, IRON * 1.5, k.iron, 5, 1.0)
    # Nails that held something once, and one that still holds a rush cross.
    for side, x, y in ((north, a(3.18), 1.72), (north, a(2.74), 1.93), (south, d(1.86), 1.62), (south, d(3.55), 1.70), (west, c(13.72), 1.58), (east, b(15.55), 1.86)):
        k.pole(side.at(x, y, -0.002), side.at(x + 0.003, y + 0.010, 0.030), 0.0035, IRON * 1.6, k.iron, 5, 1.0)
    q = south.w.f.on(d(1.86), 1.55, 0.024)
    for turn in (0.0, 1.0):
        for e in range(4):
            s, t = (e - 1.5) * 0.009, 0.085 if turn else 0.12
            ends = [q.at(s, -t, 0.004 * (e % 2)), q.at(s * 0.7, t * 0.8, 0.005)] if not turn else [q.at(-t, 0.02 + s, 0.006), q.at(t, 0.02 + s * 0.7, 0.004 * (e % 2))]
            k.pole(*ends, 0.0048, vec(0.46, 0.34, 0.145) * k.r.uniform(0.8, 1.15), k.straw, 4, 0.8)
    k.pole(q.at(-0.014, 0.008, 0.008), q.at(0.014, 0.032, 0.008), 0.0045, MADDER * 1.2, k.clay, 5, 1.0)
    # Over the door.
    horseshoe(k, south.w.f.on(d(2.66), 2.085, 0.075))


def little_ox(k, f):
    """A toy whittled out of a piece of firewood, and painted with what was over."""
    c = vec(0.30, 0.055, 0.028)
    k.block(f, (-0.048, 0.040), (0.034, 0.078), (-0.019, 0.019), c, 0.009, m=k.coat, spread=0.02, worn=0)
    k.block(f, (0.030, 0.076), (0.058, 0.094), (-0.015, 0.015), c * 1.05, 0.008, m=k.coat, spread=0.02, worn=0)
    for x in (-0.038, 0.030):
        for z in (-0.012, 0.012):
            k.beam(f.at(x, 0.0, z), f.at(x, 0.040, z), 0.011, 0.011, c * 0.8, up=f.x, m=k.coat, chip=0.002)
    for z in (-1, 1):
        k.pole(f.at(0.044, 0.090, z * 0.010), f.at(0.052, 0.112, z * 0.026), 0.0035, BONE, k.clay, 5, 0.4)


def broom(k, f, w):
    """Birch twigs on a stick, leaned in the corner."""
    a, b = f.at(0.0, 0.34, -0.05), HOUSE.at(1.60, 1.42, 15.765)
    k.pole(a, b, 0.013, WORN * 0.95, n=7, thin=0.9)
    g = k.r
    axis = unit(b - a)
    for j in range(34):
        t = 2 * pi * j / 34
        o = vec(cos(t), 0, sin(t))
        k.pole(a + axis * 0.10 + o * 0.016, a - axis * g.uniform(0.27, 0.345) + o * g.uniform(0.03, 0.075), 0.0030, vec(0.17, 0.105, 0.060) * g.uniform(0.6, 1.3), k.clay, 3, 0.5, ends=False)
    for s in (0.02, 0.075):
        k.pole(a + axis * (s - 0.012), a + axis * (s + 0.012), 0.027, HEMP, k.rope_batch, 8, 1.0, ends=False)


def rolled(k, f, long=0.92, r=0.165):
    """Another tick, rolled and tied, for the one who comes third. It lies along X, flat where it rests, and shows its end."""
    n, rows = 18, 12
    p, uv = [], []
    sag = lambda y: max(y, -r * 0.80)
    for i in range(rows + 1):
        t = i / rows
        row = []
        pinch = 1 - 0.17 * np.exp(-((t - 0.27) / 0.05) ** 2) - 0.17 * np.exp(-((t - 0.70) / 0.05) ** 2)
        for j in range(n + 1):
            a = 2 * pi * j / n
            q = r * (1 + 0.05 * sin(3 * a + 4 * t) + 0.05 * rough(cos(a) * 2, sin(a) * 2 + t * 4, 201)) * pinch
            row.append(f.at(long * (t - 0.5) + 0.012 * sin(a * 2), r * 0.82 + sag(q * sin(a) * 0.94), q * cos(a) * 1.06))
        p.append(row)
        uv.append([(1.15 * j / n, long * t) for j in range(n + 1)])
    k.sacking.shift = k.r.uniform(0, 1, 2)
    surface(k.sacking, p, f.at(0, r, 0), lambda i, j: CANVAS * (1.10 if j % 5 else 0.55), np.array(uv), close=True)
    # Both its ends: the cloth goes round and round, with the straw pressed flat in it.
    for e in (-1, 1):
        x = e * long / 2
        k.tint(k.hay, vec(0.22, 0.155, 0.070), 0.0)
        ring = [q - f.x * e * 0.014 for q in p[0 if e < 0 else -1][:-1]]
        k.hay.face(ring, f.x * e, [(f.z @ (q - f.o), q[1]) for q in ring])
        old = None
        for s in np.linspace(0, 1, 44):
            a, o = e * s * 2 * pi * 2.9 + 0.5, 0.016 + (r * 0.90 - 0.016) * s
            q = [f.at(x + e * h, r * 0.82 + sag((o + d) * sin(a) * 0.94), (o + d) * cos(a) * 1.06) for d, h in ((-0.010, -0.014), (-0.005, 0.010), (0.007, 0.010), (0.011, -0.014))]
            if old:
                for c in range(3):
                    k.sacking.brush = CANVAS * (0.60, 1.15, 0.60)[c]
                    out = f.x * e + (f.way(0, sin(a), cos(a)) * (-1.2, 0, 1.2)[c])
                    k.sacking.face([old[c], old[c + 1], q[c + 1], q[c]], out, [(0, s), (0.02, s), (0.02, s + 0.02), (0, s + 0.02)])
            old = q
    for t in (0.27, 0.70):
        ring = [f.at(long * (t - 0.5) + 0.01 * sin(a), r * 0.82 + sag(r * 0.86 * sin(a)), r * 0.90 * cos(a)) for a in np.linspace(0, 2 * pi, 19)]
        tube(k.rope_batch, ring, 0.0075, HEMP * 0.9, 5, ends=False)
    k.solid(f, (-long / 2, long / 2), (-r, r), (0, 2 * r))


def torn(x, y, wide, high, seed, n):
    """An outline that broke and was not drawn."""
    g = np.random.default_rng(seed)
    out = []
    for a in np.linspace(0, 2 * pi, n + 1)[:-1]:
        c, s = cos(a), sin(a)
        q = 1 + 0.42 * rough(c * 1.3 + seed, s * 1.3, seed) + 0.26 * rough(c * 3.4, s * 3.4 + seed, seed + 1) + g.uniform(-0.10, 0.10)
        out.append((x + wide * c * q, y + high * s * q))
    return out


def patch(k, face, x, y, wide, high, colour, seed, m=None, out=0.0035, n=30):
    """Where somebody has put new lime on a wall, spread thin at its edge, and had none of the colour."""
    ring = torn(x, y, wide, high, seed, n)
    m = m or k.earthen
    m.shift = k.r.uniform(0, 1, 2)
    g = np.random.default_rng(seed)
    thin = [g.uniform(0.62, 0.92) for _ in ring]
    for s, t, c in ((1.0, 0.70, 1.0), (0.70, 0.0, 1.05)):
        for j, (a, b) in enumerate(zip(ring, ring[1:] + ring[:1])):
            i = (j + 1) % n
            shade = [c * (thin[e] if s == 1.0 else 1.0) for e in (j, i)]
            q = [(x + (u - x) * s, y + (v - y) * s, h) for (u, v), h in ((a, s == 1.0), (b, s == 1.0))] + ([(x + (u - x) * t, y + (v - y) * t, 0) for u, v in (b, a)] if t else [(x, y, 0)])
            m.brush = np.asarray(colour, float)
            m.face([face.at(u, v, 0.0006 if edge else out) for u, v, edge in q], face.w.f.z, [(u, v) for u, v, _ in q], tones=[*shade, *([1.05, 1.05] if t else [1.05])])


def scar(k, face, x, y, wide, high, seed):
    """Where the lime has come down altogether: an edge in two coats, clay that has dried in cracks, and the withies woven about their stakes."""
    f = face.w.f
    ring, outer = torn(x, y, wide, high, seed, 40), torn(x, y, wide * 1.10, high * 1.12, seed, 40)
    g = np.random.default_rng(seed + 5)
    outer = [(a + g.uniform(-0.012, 0.012), b + g.uniform(-0.012, 0.012)) for a, b in outer]
    k.earthen.shift = k.r.uniform(0, 1, 2)
    for j in range(40):
        i = (j + 1) % 40
        k.earthen.brush = vec(0.50, 0.43, 0.31)
        # The upper edge throws a shadow into the hole, and the lower one catches the light.
        k.earthen.face([face.at(*outer[j], 0.0012), face.at(*outer[i], 0.0012), face.at(*ring[i], 0.0045), face.at(*ring[j], 0.0045)], f.z, [outer[j], outer[i], ring[i], ring[j]], tones=[g.uniform(0.7, 1.0), g.uniform(0.7, 1.0), 1.0, 1.0])
        k.earthen.brush = vec(0.155, 0.092, 0.048)
        for s, t in ((1.0, 0.86), (0.86, 0.45), (0.45, 0.0)):
            spot = lambda e, s_: (x + (ring[e][0] - x) * s_, y + (ring[e][1] - y) * s_)
            dim = lambda e, s_: 0.30 if s_ == 1.0 else (0.62 if ring[e][1] > y + 0.3 * high and s_ > 0.8 else 1.05)
            q = [(j, s), (i, s), (i, t), (j, t)] if t else [(j, s), (i, s), (j, 0.0)]
            k.earthen.face([face.at(*spot(*e), 0.0046 - 0.003 * (1 - e[1])) for e in q], f.z, [spot(*e) for e in q], tones=[dim(*e) for e in q])
    inside = lambda a, b: min(1.0, max(0.0, 1.0 - hypot((a - x) / wide, (b - y) / high)))
    bark = vec(0.235, 0.150, 0.085)
    for j, u in enumerate((-0.42, 0.02, 0.44)):
        half = high * 0.80 * (1 - u * u) ** 0.5
        path = [face.at(x + wide * u + 0.006 * sin(4 * t), y + half * t, 0.004 + 0.007 * inside(x + wide * u, y + half * t) ** 0.5) for t in np.linspace(-1, 1, 6)]
        tube(k.oak, path, (0.004, 0.011, 0.012, 0.012, 0.010, 0.004), on_oak(bark * 0.85), 6, 0.8)
    for j, v in enumerate((-0.52, -0.12, 0.26, 0.60)):
        half = wide * (0.84, 0.80, 0.55, 0.70)[j] * (1 - v * v) ** 0.5
        mid = (0.0, 0.0, -0.20 * wide, 0.05 * wide)[j]
        path = [face.at(x + mid + half * t, y + high * v + 0.005 * sin(5 * t + j), 0.007 + 0.007 * sin(pi * (t * half / wide / 0.44 + j + 0.5)) + 0.004 * (1 - t * t)) for t in np.linspace(-1, 1, 11)]
        tube(k.clay, path, [0.003, *[0.0065] * 9, 0.003], bark * k.r.uniform(0.75, 1.15), 5)
    # What fell lies below.
    for _ in range(16):
        a, b, s = x + g.normal(0, wide * 0.7), abs(g.normal(0, 0.07)) + 0.055, g.uniform(0.004, 0.015)
        h = f.on(a, 0.0, b, turn=g.uniform(0, 360))
        lump(k, k.earthen, h, [(s, 0.0), (s * 0.8, s * 0.6), (0.0, s * 0.7)], vec(0.48, 0.41, 0.29) * g.uniform(0.6, 1.05), 5, 0.5, seed + _)


def sieve(k, f, r=0.215):
    """A sieve of bent ash with a bottom of plaited rush. It hangs there because nobody has carried it down."""
    n = 26
    ring = [(cos(2 * pi * j / n), sin(2 * pi * j / n)) for j in range(n + 1)]
    for (a, b), (c, d) in zip(ring, ring[1:]):
        for s, lo, hi, way, tone in ((r, 0.004, 0.085, 1, 1.0), (r - 0.007, 0.030, 0.085, -1, 0.7)):
            k.coat.brush = vec(0.42, 0.265, 0.125) * tone
            k.coat.face([f.at(a * s, b * s, lo), f.at(c * s, d * s, lo), f.at(c * s, d * s, hi), f.at(a * s, b * s, hi)], f.way(a + c, b + d, 0) * way, [(0, 0), (0, 0.05), (0.08, 0.05), (0.08, 0)])
        k.coat.brush = vec(0.46, 0.30, 0.15)
        k.coat.face([f.at(a * r, b * r, 0.085), f.at(c * r, d * r, 0.085), f.at(c * (r - 0.007), d * (r - 0.007), 0.085), f.at(a * (r - 0.007), b * (r - 0.007), 0.085)], f.z, [(0, 0), (0, 0.05), (0.007, 0.05), (0.007, 0)])
    k.rush.shift, k.rush.brush = np.zeros(2), vec(0.36, 0.26, 0.135)
    s = r - 0.006
    for (a, b), (c, d) in zip(ring, ring[1:]):
        k.rush.face([f.at(0, 0, 0.030), f.at(a * s, b * s, 0.030), f.at(c * s, d * s, 0.030)], f.z, [(0, 0), (a * s * 0.6, b * s * 0.6), (c * s * 0.6, d * s * 0.6)], tones=[1.0, 0.72, 0.72])
    for j in (3, 9, 16, 22):
        k.pole(f.at(r * 1.01 * ring[j][0], r * 1.01 * ring[j][1], 0.012), f.at(r * 1.01 * ring[j][0], r * 1.01 * ring[j][1], 0.072), 0.003, HEMP, k.clay, 4, 1.0)


def coil(k, f, r=0.14):
    """A rope in a coil on a peg, and its end let through."""
    g = np.random.default_rng(77)
    for j in range(5):
        a, b, z = r * g.uniform(0.85, 1.08), r * g.uniform(1.25, 1.55), 0.030 + 0.012 * (j % 3)
        path = [f.at(a * sin(q) * (0.55 + 0.45 * sin(q / 2) ** 2), -b * (1 - cos(q)) + 0.010, z + 0.006 * sin(3 * q + j)) for q in np.linspace(0, 2 * pi, 15)]
        tube(k.rope_batch, path, 0.0085, HEMP * g.uniform(0.75, 1.05), 5, ends=False)
    path = [f.at(-0.03, -0.10, 0.060), f.at(0.0, -0.085, 0.072), f.at(0.03, -0.11, 0.062), f.at(0.035, -0.30, 0.055), f.at(0.050, -0.52, 0.045)]
    tube(k.rope_batch, path, 0.0085, HEMP * 0.95, 5)


def shirt(k, f, colour, seed, stained):
    """A shirt of linen over a peg by its neck. Its sleeves are set in and hang limp, and the cuffs are what one may think of somebody who dyes."""
    m = k.linen
    g = np.random.default_rng(seed)
    rows, n = 15, 24
    p, uv, tones = [], [], []
    for i in range(rows + 1):
        t = (i / rows) ** 1.2
        half = 0.045 + 0.110 * (1 - np.exp(-t / 0.055)) + 0.055 * t
        row, shade = [], []
        for j in range(n + 1):
            s = 2 * j / n - 1
            w = sin(10.0 * s + 1.5 * sin(2.2 * s + seed) + 0.9 * t) + 0.5 * sin(17 * s + 2 * t + 1)
            fold = np.tanh(1.5 * w) * float(smooth((t - 0.02) / 0.30))
            drop = -0.80 * t - 0.085 * s * s * (1 - np.exp(-t / 0.05)) * (1 - 0.5 * t) - 0.014 * fold * t + 0.035 * s * t - 0.016 * (1 - s * s) * np.exp(-t / 0.03)
            row.append(f.at(half * s + 0.010 * fold - 0.02 * t * t, drop, 0.012 + (0.020 + 0.026 * (1 - np.exp(-t / 0.1))) * cos(s * pi * 0.48) + 0.020 * (1 + fold) * (0.35 + 0.65 * t) * (1 - s ** 8)))
            shade.append(0.90 + 0.15 * fold)
        p.append(row)
        uv.append([(s * half * 1.3, 0.80 * t) for s in np.linspace(-1, 1, n + 1)])
        tones.append(shade)
    m.shift = g.uniform(0, 1, 2)
    surface(m, p, f.z, lambda i, j: colour * (0.86 if i == rows - 1 else 1.0), np.array(uv), np.array(tones), both=0.004)
    # The opening of the neck: a band, and the dark between its front and its back.
    ring = [f.at(0.050 * cos(a), -0.012 + 0.016 * sin(a), 0.030 - 0.026 * sin(a)) for a in np.linspace(0, 2 * pi, 15)]
    k.linen.brush = colour * 0.30
    k.linen.face(ring[:-1], f.way(0, 0.5, 1), [(0.05 * cos(a), 0.03 * sin(a)) for a in np.linspace(0, 2 * pi, 15)[:-1]])
    tube(m, ring, 0.0055, colour * 0.95, 5, ends=False)
    m.brush = colour * 0.34
    m.face([f.at(-0.005, -0.026, 0.062), f.at(0.006, -0.026, 0.062), f.at(0.002, -0.125, 0.082), f.at(-0.001, -0.125, 0.082)], f.z, [(0, 0), (0.01, 0), (0.01, 0.1), (0.0, 0.1)])
    for e in (-1, 1):
        # A sleeve is two skins with nothing in them: it goes out along the shoulder, falls from there, and folds where the elbow was.
        way_ = [(0.030, -0.040, 0.018), (0.075, -0.056, 0.034), (0.112, -0.080, 0.050), (0.138, -0.118, 0.056), (0.150, -0.170, 0.055), (0.156, -0.235, 0.050), (0.157, -0.300, 0.050), (0.150, -0.345, 0.041), (0.150, -0.385, 0.046), (0.152, -0.440, 0.041), (0.146, -0.495, 0.040), (0.147, -0.545, 0.034), (0.144, -0.570, 0.026), (0.144, -0.600, 0.029)]
        rows_, n_ = len(way_) - 1, 12
        q, flat, shade = [], [], []
        sway, slack = g.uniform(-0.012, 0.012), 1 + 0.05 * e
        for i, (x, y, wide) in enumerate(way_):
            t = i / rows_
            (x0, y0, _), (x1, y1, _) = way_[max(0, i - 1)], way_[min(rows_, i + 1)]
            d = unit(vec(x1 - x0, y1 - y0, 0))
            mid = f.at(e * (x + sway * t * t), y * slack, 0.036 + 0.010 * sin(5 * t + e) - 0.006 * t)
            over_ = f.way(-e * d[1], d[0], 0)  # Across the sleeve, as it lies against the wall.
            deep = 0.017 * (1 + 0.35 * sin(11 * t + 2 * e)) * min(1.0, 0.5 + 2 * t)
            row, tint_ = [], []
            for j in range(n_ + 1):
                a = 2 * pi * j / n_
                fold = 0.0055 * sin(3 * a + 7 * t + e) * min(1.0, 4 * t)
                row.append(mid + over_ * (wide + fold) * cos(a) + f.z * (deep + fold) * sin(a))
                tint_.append((0.90 + 0.10 * sin(3 * a + 7 * t + e) + 0.06 * sin(a)) * (0.84 if i in (7, 12) else 1.0))
            q.append(row)
            shade.append(tint_)
            flat.append([(0.10 * 2 * j / n_, -y) for j in range(n_ + 1)])
        m.shift = g.uniform(0, 1, 2)
        wet = lambda i, j: colour if i < 8 + (j * 5 % 3) else colour * 0.55 + stained * 0.45 if i < 11 else stained
        surface(m, q, None, wet, np.array(flat), np.array(shade), close=True, spine=[sum(e[:-1]) / n_ for e in q])
        m.brush = stained * 0.35
        m.face(q[-1][:-1], -f.y, flat[-1][:-1])


def horseshoe(k, f):
    """Over the door, with its ends up, and one of its nails bent."""
    path = [f.at(0.058 * sin(a) * (1.0 if abs(a) < 1.9 else 0.90), -0.066 * cos(a), 0.006) for a in np.linspace(-2.45, 2.45, 15)]
    tube(k.iron, path, [0.010 + 0.003 * cos(a) for a in np.linspace(-2.45, 2.45, 15)], IRON * 3.0, 4, 0.45, pi / 4)
    for a in (-1.6, 1.5):
        k.pole(f.at(0.058 * sin(a), -0.066 * cos(a), 0.0), f.at(0.058 * sin(a) + 0.004, -0.066 * cos(a) + 0.006, 0.022), 0.003, IRON * 2, k.iron, 4, 1.0)


def make(r):
    squares(r.k)
    r.shell(floor=None, over=None, wall=None)
    k = r.k
    faces = {side: Face(r, side, start) for side, start in (("front", 0.35), ("east", 1.30), ("end", 0.90), ("west", 1.75))}
    at = {side: r.w[side].at for side in faces}
    # The posts of each wall, and what has darkened it: soot over a candle, backs that lean, hands by the door and by the bed, wet by the tub.
    for side, posts, tree, dark in (
        ("front", (0.085, 1.74, 2.98, 4.265), None, ((at["front"](4.36), 1.50, 0.13, 0.62), (at["front"](1.10), 1.02, 0.30, 0.20), (at["front"](3.60), 0.62, 0.45, 0.22))),
        ("east", (0.105, 3.265, 5.215), TREE, ((at["east"](14.30), 1.02, 0.26, 0.20), (at["east"](15.35), 0.92, 0.22, 0.28))),
        ("end", (0.085, 4.265), None, ((at["end"](3.30), 1.15, 0.20, 0.30), (at["end"](1.95), 1.20, 0.16, 0.18), (at["end"](4.25), 0.85, 0.22, 0.30), (at["end"](1.0), 0.35, 0.40, 0.22))),
        ("west", (0.085, 1.72, 3.20, 5.215), None, ((at["west"](13.45), 0.32, 0.36, 0.34), (at["west"](12.35), 0.95, 0.20, 0.22), (at["west"](15.2), 1.05, 0.35, 0.18))),
    ):
        faces[side].paint(posts, tree, dark=dark)
        timbers(r, side, posts)
    floor(r)
    ceiling(r)
    big_bed(r)
    truckle(r)
    window(r)
    line(r)
    table(r)
    rough_stool(k, place(1.42, 0, 11.52, 20))
    chest(r)
    washstand(r)
    mat(k, place(2.28, 0, 13.55, -14), 1.12, 0.66)
    small_things(r, faces)
    on_the_walls(r, faces)
    boot(k, place(2.44, 0, 12.72, 215), 0.20, vec(0.27, 0.135, 0.060), 0.45, 3)
    boot(k, place(2.13, 0.046, 12.86, 130).on(0, 0, 0, roll=84), 0.20, vec(0.25, 0.125, 0.056), 0.80, 5)
    clogs(k, place(3.42, 0, 15.62, 176), 1.0, paint=ORANGE * vec(0.60, 0.62, 1.0))
    basket(k, place(4.52, 0, 14.86, 0), 0.165, 0.20, handle=True)
    for j, c in enumerate((WELD, MADDER * 1.2, FLEECE, ORANGE, WOAD * 1.4)):
        a = 2 * pi * j / 5
        ball(k, place(4.52 + 0.070 * cos(a), 0.105 + 0.025 * (j % 2), 14.86 + 0.070 * sin(a)), 0.046, c, 210 + j)
    # Marigolds, tansy and something that keeps the fleas away, under the joists.
    joist = lambda j: 10.5 + 5.3 * (j + 0.5) / 7
    for u, j, l, stalk, heads, n, s in ((1.95, 1, 0.36, vec(0.16, 0.17, 0.065), ORANGE * 0.9, 15, 1), (2.22, 1, 0.33, vec(0.17, 0.16, 0.07), WELD * 0.9, 13, 2), (1.68, 1, 0.40, vec(0.14, 0.16, 0.09), None, 14, 3), (3.35, 5, 0.34, vec(0.17, 0.15, 0.065), ORANGE * vec(0.8, 0.75, 1), 13, 4)):
        herbs(k, HOUSE.at(u, r.high - 0.27, joist(j)), l, stalk, heads, n, 220 + s)
    r.spot("lie", 2.45, 12.05, -90, seat=(3.72, 12.20), high=0.58)
    r.spot("lie", 2.45, 13.05, -90, seat=(3.70, 13.05), high=0.33)
    r.spot("sit", 1.55, 11.95, 180, seat=(1.42, 11.52), high=0.45)


# It has one window, to the west, behind a deep wall: what comes in goes further here than it does where there are two.
TONE = dict(day=42.0, even=0.20)
# The bodies and the walls throw about more in the half by the door, where no flame burns.
FILL = [((1.5, 1.3, 11.8), 30_000), ((3.7, 1.3, 11.8), 30_000), ((1.5, 1.3, 14.4), 50_000), ((3.7, 1.3, 14.4), 50_000)]
FINE = dict(oak=0.15)
# Where the eye is, where it looks, and the angle from top to bottom: U, height over the floor, V.
VIEWS = dict(
    bed=((1.55, 1.55, 14.1), (4.3, 0.85, 12.0), 62), tree=((2.0, 1.5, 12.3), (4.8, 1.30, 12.25), 72), table=((1.75, 1.45, 12.15), (1.05, 0.85, 10.6), 60), yarn=((2.35, 1.55, 13.4), (0.5, 1.15, 13.2), 66),
    window=((1.75, 1.5, 12.1), (0.5, 1.2, 11.4), 62), chest=((2.75, 1.5, 14.2), (4.8, 0.85, 14.35), 62), pillow=((2.9, 1.5, 13.6), (4.3, 0.6, 12.4), 55), board=((1.25, 1.25, 11.25), (1.15, 0.78, 10.85), 62), over=((3.2, 1.0, 12.3), (3.9, 2.4, 12.0), 75))
