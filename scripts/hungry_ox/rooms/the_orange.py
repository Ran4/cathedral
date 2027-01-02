"""The orange room of the Hungry Ox, for one or two who can pay a little.

He who painted the red room had heard from a boatman of a tree with golden fruit, and he let it grow up behind the bed and out over
the boards of the ceiling. He had never seen an orange: they hang two by two, like cherries, and the ox of the house has got one on
each horn. Somebody has put a pip in a pot on the sill since then, and it has come up.

The last to sleep here sold relics, and made them himself. An arm of a saint, gilded, stands on the table, and beside it lie the mould for his
badges of tin and the knife that made knuckles of saints out of a pig's feet. Strips of new linen hang on the line until they are old enough: he dipped them
in oak bark, in the tub. He left in the night, and not with everything.

The pictures are made by `paint_orange.py`. All that has no large picture of its own lies in squares of one of them, for a room may have few meshes.
"""
import hashlib
import tempfile
from math import atan2, ceil, cos, hypot, pi, sin
from pathlib import Path

import drape
import numpy as np
import pictures
from loft import clogs, flame
from room import cloak  # noqa: F401
from shell import *  # noqa: F403
from shell import BOARDS, BONE, CLAY, HEMP, HOUSE, IRON, LAP, SOOT, TIMBER, UP, WORN, noise, on_oak, place, unit, vec
from works import Marked

# --- The pictures --------------------------------------------------------------------------------------------------
pictures.add("orwalls", 1.0)
pictures.add("orprops", 1.0)
LEFT, FREE = pictures.KINDS.pop("orwalls"), pictures.KINDS.pop("orprops")
for name_ in ("orwalls", "orprops"):
    del pictures.TILES[name_]
# Each square of `props`: where it lies, how large it is, and how many metres its picture covers.
SQUARES = dict(
    clay=(0, 0, 128, None), wax=(0, 0, 128, None), straw=(0, 0, 128, None), rope=(128, 0, 128, 0.035), crust=(0, 128, 128, 0.12), leafy=(128, 128, 128, 0.06), linen=(256, 0, 256, 0.16), wool=(512, 0, 256, 0.20),
    cloth=(512, 0, 256, 0.20), hay=(0, 256, 256, 0.26), rush=(256, 256, 256, 0.30), hide=(512, 256, 256, 0.20), earthen=(768, 256, 256, 0.24), iron=(0, 512, 256, 0.16),
    wicker=(256, 512, 256, 0.20), creased=(512, 512, 256, 0.50), coat=(768, 512, 256, 0.50), sacking=(1024, 512, 512, 0.40))
TWICE = np.full(3, 2.0)  # The squares give back half.
for name_, (*_, metres) in SQUARES.items():
    by = {"wax": TWICE * 0.8, "rope": TWICE * pictures.LINEN, "cloth": TWICE * pictures.CANVAS, "iron": TWICE * (0.030, 0.0225, 0.0165)}.get(name_, TWICE)
    pictures.KINDS[name_], pictures.TILES[name_] = ("orprops", by), metres or 1.0
# The sides of the window and the door have the wash of the walls. So the room needs no mesh for other plaster.
for name_, mesh, by in (("plaster", "orwalls", 1.0), ("figure", "orprops", 1.0), ("stripes", "orprops", 1.0), ("sheet", "orprops", 2.0)):
    pictures.KINDS[name_], pictures.TILES[name_] = (mesh, (by, by, by)), 1.0

# The picture of the walls: how many of its pixels are a metre, how high a wall is in them, and where each wall begins. Under them lie the boards of the ceiling.
S, TALL, SHEETS = 370.0, 895, dict(west=(0, 0), end=(1961, 0), east=(0, 895), front=(1961, 895))
ORANGE, MADDER, WELD, WOAD, MOSS, WALNUT, FLEECE = vec(0.66, 0.19, 0.018), vec(0.36, 0.045, 0.022), vec(0.66, 0.44, 0.055), vec(0.050, 0.10, 0.20), vec(0.125, 0.18, 0.050), vec(0.13, 0.065, 0.032), vec(0.62, 0.53, 0.38)
SHEET, CANVAS = vec(0.56, 0.495, 0.375), vec(0.40, 0.32, 0.205)
OLD, TIN = vec(0.54, 0.45, 0.31), vec(0.175, 0.168, 0.150)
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
        super().face(points, normal, (q + (x, y)) / (2048, 1024), normals, tones)
        self.tile, self.shift = tile, shift
        return had


class Exact(Marked):
    """A material whose places in the picture are given as they are."""

    def face(self, points, normal, uv, normals=None, tones=None):
        tile, self.tile, shift, self.shift = self.tile, 1.0, self.shift, np.zeros(2)
        super().face(points, normal, uv, normals, tones)
        self.tile, self.shift = tile, shift


class Striped(Exact):
    """The striped blanket. Its places are metres along it from its foot, and across it. The picture has the whole of its length, and begins again after 0.48 m of its breadth."""

    def face(self, points, normal, uv, normals=None, tones=None):
        q = np.asarray(uv, float)
        x = q[:, 1] / 0.48 * 440
        x = np.minimum(x - np.floor(x.min() / 440 + 1e-6) * 440, 511.0)
        super().face(points, normal, np.stack([(1536.5 + x) / 2048, 1 - np.clip(q[:, 0] / 1.46, 0.0008, 0.9992)], 1), normals, tones)


class Painted(Exact):
    """The walls. What comes from the shell, with metres for its places, gets a piece of the plain wash beside them; `drawn` has places of its own."""

    def drawn(self, *a, **more):
        super().face(*a, **more)

    def face(self, points, normal, uv, normals=None, tones=None):
        q = np.asarray(uv, float)
        low, long = q.min(0), np.maximum(np.ptp(q, 0), 1e-6)
        q = (q - low) * np.minimum(1.0, np.array([1.25, 2.6]) / long)
        x, y = 0.04 + (abs(low[0]) * 7.3 + abs(low[1]) * 3.1) % 1.0 * (1.33 - q[:, 0].max()), 0.05 + (abs(low[1]) * 2.3 + abs(low[0]) * 1.7) % 1.0 * (4.7 - q[:, 1].max())
        super().face(points, normal, np.stack([(3571 + (x + q[:, 0]) * S) / 4096, (y + q[:, 1]) * S / 2048], 1), normals, tones)


def squares(k):
    for name, spot in SQUARES.items():
        k.batches[name] = Square(pictures.TILES[name], k, spot)
    k.batches["plaster"], k.batches["figure"], k.batches["stripes"], k.batches["sheet"] = Painted(1.0, k), Exact(1.0, k), Striped(1.0, k), Exact(1.0, k)


# --- Soft things ---------------------------------------------------------------------------------------------------
smooth = lambda t: np.clip(t, 0, 1) ** 2 * (3 - 2 * np.clip(t, 0, 1))
rough = lambda x, y, seed: float(noise([(x, y, 0.37)], seed)[0])


def surface(m, p, ref, colour, uv, tones=None, both=0.0, close=False, centre=None, spine=None, inward=False):
    """A skin over rows of points. It is smooth, and looks to the side of `ref` at its middle. `colour(i, j)` is the brush of a piece. With `both`
    it has a back as well, so far behind."""
    p = np.asarray(p, float)
    a, b = np.gradient(p, axis=0), np.gradient(p, axis=1)
    if close:
        b = (np.roll(p[:, :-1], -1, 1) - np.roll(p[:, :-1], 1, 1))
        b = np.concatenate([b, b[:, :1]], 1)
    n = np.cross(a, b)
    n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-12)
    for i, j in ((0, 1), (-1, -2)):
        if np.ptp(p[i], 0).max() < 1e-7:  # A row that is one point looks where those round it look.
            e = n[j][:-1].mean(0)
            n[i] = e / max(np.linalg.norm(e), 1e-9)
    way = 0 if ref is None else (n * (p - np.asarray(ref, float) if close else np.asarray(ref, float))).sum(2)
    if spine is not None:
        way = (n * (p - np.asarray(spine, float)[:, None])).sum(2)
    if centre is not None:
        way = (n * (p - np.asarray(centre, float))).sum(2)
    if (way.mean() < 0) != inward:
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
    n = max(6, round(n * 0.86)) if n > 8 and not level else n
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


def settled(flat, start, pins, bounds, **how):
    """What a cloth does that is laid over something and let go. It is worked out once, and then lies in the folder for temporary files."""
    probe, _ = bounds(np.stack(np.meshgrid(np.linspace(-1, 2.2, 90), [-0.05, 0.02], np.linspace(-0.6, 1.5, 70), indexing="ij"), -1).reshape(-1, 3))
    key = hashlib.sha1(b"".join(np.ascontiguousarray(e).tobytes() for e in (flat, start, pins, probe)) + repr(sorted(how.items())).encode()).hexdigest()[:16]
    path = Path(tempfile.gettempdir()) / f"ox_settled_{key}.npy"
    if not path.exists():
        np.save(path, drape.fall(flat, start, pins, bounds, **how))
    return np.load(path)


def over_bed(high, x, z, side, thick, low=lambda x, z: 0.0):
    """`bounds` for `drape.fall`: the bed is as high as `high(x, z)` between its ends `x`, and its side is at Z `side`. Beside it is the floor, or what is as high as `low(x, z)`."""
    us, ws = np.linspace(x[0], x[1], 64), np.linspace(z[0], z[1], 90)
    grid_ = np.array([[high(a, b) for b in ws] for a in us])

    def bounds(p):
        i, j = (np.clip((e - lo) / (hi - lo) * (n - 1), 0, n - 1.001) for e, (lo, hi), n in ((p[:, 0], x, 64), (p[:, 2], z, 90)))
        a, b = i.astype(int), j.astype(int)
        u, v = i - a, j - b
        top = (grid_[a, b] * (1 - u) + grid_[a + 1, b] * u) * (1 - v) + (grid_[a, b + 1] * (1 - u) + grid_[a + 1, b + 1] * u) * v + thick / 2
        on = p[:, 2] > side - thick / 2
        deep = np.where(on, top - p[:, 1], -1.0)
        out = on & (deep > 0) & (p[:, 2] - side + thick / 2 < deep)
        p[:, 2] = np.where(out, side - thick / 2, p[:, 2])
        foot = low(p[:, 0], p[:, 2]) + thick / 2
        p[:, 1] = np.where(on & ~out, np.maximum(p[:, 1], top), np.maximum(p[:, 1], foot))
        return p, out | (deep > 0) | (p[:, 1] <= foot + 1e-4)

    return bounds


def fallen(k, m, f, rows, colour, wide, long, tone=None, both=0.004, fine=None, deep=9.0):
    """A cloth that `drape` has worked out. `tone(s, t)` is what its colour is multiplied by, across it from -1 to 1 and down it from 0 to 1."""
    p = drape.finer(rows, *fine) if fine else rows
    n, c = p.shape[:2]
    # It is darker down in a fold than on its back.
    soft = p[..., 2].copy()
    for _ in range(3):
        soft = (np.roll(soft, 1, 1) + soft + np.roll(soft, -1, 1)) / 3
    lie = 1 + np.clip((p[..., 2] - soft) * deep, -0.025 * deep - 0.02, 0.0155 * deep)
    tones = np.array([[lie[i, j] * (np.ones(3) if tone is None else tone(2 * j / (c - 1) - 1, i / (n - 1))) for j in range(c)] for i in range(n)])
    m.shift = k.r.uniform(0, 1, 2)
    spot = [[f.at(*q) for q in row] for row in p]
    surface(m, spot, f.z, colour, np.array([[(wide * j / (c - 1), long * i / (n - 1)) for j in range(c)] for i in range(n)]), tones, both=both)
    return p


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

    def paint(self, posts, step=0.275, dark=(), hole=None, near=(), lines=(), beams=(), cols=()):
        """The whole wall has one picture. `dark` are places (x, y, radius, how much) that something has blackened.
        `near` are stretches (from, to) that have a flame close by and get smaller pieces, or its shadows would have corners, and `lines` heights where something stands out from the wall. `beams` are where the joists meet it, and `cols` where something that stands against the wall has its edges.
        What lies behind a post or the rail is a piece by itself: no light falls there, and it is not to draw that out over the wall beside it."""
        w, m, top = self.w, self.r.k.plaster, self.r.high + LAP
        fine = lambda a, b: 0.5 if any(a < d and c < b for c, d in near) else 1.0
        cut = lambda s, much=lambda a, b: 1.0: [v for a, b in zip(sorted(s), sorted(s)[1:]) if b - a > 1e-5 for v in np.linspace(a, b, max(1, ceil((b - a) / step / much(a, b))) + 1)[:-1]] + [max(s)]
        x0_, y0_ = SHEETS[w.side]
        uv = lambda x, y: ((x0_ + 1.0 + min(max(x, 0.0), w.long) / w.long * (w.long * S - 2.0)) / 4096, (y0_ + TALL - 1.0 - min(y, 2.413) * S * (TALL - 2) / TALL) / 2048)
        torn_ = hole and [(u, max(v, 0.145)) for u, v in hole]
        box = hole and (min(u for u, _ in torn_) - 0.02, max(u for u, _ in torn_) + 0.02, min(v for _, v in torn_) - 0.01, max(v for _, v in torn_) + 0.02)
        ys = cut({0.0, top, *(y for h in w.gaps for y in h[2:]), *(box[2:] if hole else ()), *lines, 0.128, self.r.high - 0.314, self.r.high - 0.166, self.r.high + 0.002}, lambda a, b: 0.62 if near and 0.1 < a < 1.95 else 1.0)
        xs = {0.0, w.long, *(x for h in w.gaps for x in h[:2]), *(box[:2] if hole else ()), *cols}
        xs |= {e for c_ in near for e in c_ if 0.02 < e < w.long - 0.02} | {e for x in posts for e in (x - 0.077, x + 0.077) if 0.02 < e < w.long - 0.02}
        under = cut(xs | {e for x in beams for e in (x - 0.064, x + 0.064) if 0.02 < e < w.long - 0.02})
        xs = cut(xs, fine)
        m.brush = np.ones(3)

        def tone(x, y):
            t = (1 - 0.14 * float(smooth((y - 1.86) / 0.34))) * (1 + 0.07 * rough(x * 0.7, y * 0.7, self.seed + 5)) + 0.03 * rough(x * 2.3, y * 2.3, self.seed + 6)
            for u, v, q, much in dark:
                t *= 1 - much * np.exp(-(((x - u) / q) ** 2 + ((y - v) / q / (1.8 if y > v else 0.6)) ** 2))
            return t

        for x0, x1, y0, y1 in [(*e, *h) for h in zip(ys, ys[1:]) for e in (zip(under, under[1:]) if h[0] > self.r.high - 0.17 else zip(xs, xs[1:]))]:
            mx, my = (x0 + x1) / 2, (y0 + y1) / 2
            if x1 - x0 < 1e-6 or y1 - y0 < 1e-6 or any(c < mx < d and e < my < f for c, d, e, f in w.gaps) or hole and box[0] < mx < box[1] and box[2] < my < box[3]:
                continue
            q = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
            m.drawn([self.at(x, y) for x, y in q], w.f.z, [uv(x, y) for x, y in q], [self.out(x, y) for x, y in q], [tone(x, y) for x, y in q])
        if hole:
            # What is left of the wall between the broken edge and the pieces round about, whose corners it has to meet.
            mid = (sum(u for u, _ in torn_) / len(torn_), sum(v for _, v in torn_) / len(torn_))

            def rim(q):
                dx, dy = q[0] - mid[0], q[1] - mid[1]
                t = min((box[1] - mid[0]) / dx if dx > 1e-9 else (box[0] - mid[0]) / dx if dx < -1e-9 else 9e9, (box[3] - mid[1]) / dy if dy > 1e-9 else (box[2] - mid[1]) / dy if dy < -1e-9 else 9e9)
                return float(np.clip(mid[0] + dx * t, *box[:2])), float(np.clip(mid[1] + dy * t, *box[2:]))

            def straight(x, y):
                # On the line between the corners of the pieces beside it.
                some, v, e = (xs, x, 0) if min(abs(y - box[2]), abs(y - box[3])) < 1e-6 else (ys, y, 1)
                lo, hi = max(c for c in some if c <= v + 1e-9), min(c for c in some if c >= v - 1e-9)
                t = (v - lo) / (hi - lo) if hi > lo else 0.0
                p, q = ((lo, y), (hi, y)) if e == 0 else ((x, lo), (x, hi))
                return self.at(*p) * (1 - t) + self.at(*q) * t

            corners = [(c, d) for c in box[:2] for d in box[2:]]
            for p, q in zip(torn_, torn_[1:] + torn_[:1]):
                c, d = rim(p), rim(q)
                them = [(p, self.at(*p)), (c, straight(*c)), (d, straight(*d)), (q, self.at(*q))]
                if abs(c[0] - d[0]) > 1e-6 and abs(c[1] - d[1]) > 1e-6:
                    e = min(corners, key=lambda e: hypot(e[0] - (c[0] + d[0]) / 2, e[1] - (c[1] + d[1]) / 2))
                    m.drawn([straight(*c), straight(*e), straight(*d)], w.f.z, [uv(*c), uv(*e), uv(*d)], [self.out(*c), self.out(*e), self.out(*d)], tones=[tone(*c), tone(*e), tone(*d)])
                m.drawn([e for _, e in them], w.f.z, [uv(*e) for e, _ in them], [self.out(*e) for e, _ in them], tones=[tone(*e) for e, _ in them])


def hewn(k, a, b, wide, deep, out, colour, seed, n=10, checks=2):
    """A timber that somebody squared with an axe: no edge is straight, the corners are worn or were bark, and each face has the marks of the adze.
    `a` and `b` lie in the middle of its back, and it stands `deep` out along `out`."""
    g = np.random.default_rng(seed)
    way, out, long = unit(b - a), unit(out), float(np.linalg.norm(b - a))
    side, o = unit(np.cross(way, out)), g.uniform(0, 40)

    def ring(t):
        run = t * long
        w = wide / 2 * (1 + 0.07 * rough(run * 1.5, o, 21)) + 0.0025 * rough(run * 6, o + 2, 22)
        shift, d = 0.013 * rough(run * 0.8, o + 5, 23), deep * (1 + 0.05 * rough(run * 1.6, o + 9, 24)) + 0.0025 * rough(run * 7, o + 4, 25)
        c, e = (0.012 + 0.040 * max(0.0, rough(run * 0.9, o + 13 * q, 26)) + 0.005 * rough(run * 8, o + q, 27) for q in (1, 2))
        return a + (b - a) * t + side * shift, [(-w, 0.0), (-w, d - c), (-w + c, d), (w - e, d), (w, d - e), (w, 0.0)]

    k.oak.shift = g.uniform(0, 1, 2)
    at = [(j + (g.uniform(-0.3, 0.3) if 0 < j < n else 0)) / n for j in range(n + 1)]
    rows = [ring(t) for t in at]
    spot = lambda q, x, z: q + side * x + out * z
    for (q, u), (r, v), t0, t1 in zip(rows, rows[1:], at, at[1:]):
        run = 0.0
        for j in range(5):
            wide_ = hypot(u[j + 1][0] - u[j][0], u[j + 1][1] - u[j][1])
            e = [spot(q, *u[j]), spot(r, *v[j]), spot(r, *v[j + 1]), spot(q, *u[j + 1])]
            look = (-side, -side + out, out, side + out, side)[j]
            k.oak.brush = np.asarray(colour) * g.uniform(0.965, 1.03) * (1.16 if j in (1, 3) else 1.0)
            k.oak.face(e, look, [(run, t0 * long), (run, t1 * long), (run + wide_, t1 * long), (run + wide_, t0 * long)], tones=[0.86 if j == 0 else 1.0, 0.86 if j == 0 else 1.0, 0.86 if j == 4 else 1.0, 0.86 if j == 4 else 1.0])
            run += wide_
    k.clay.brush = vec(0.020, 0.013, 0.009)
    # It is dark within, if one sees in anywhere.
    w, d = wide / 2 - min(0.055, 0.36 * wide), deep - 0.055
    for look, x0, z0, x1, z1 in ((-side, -w, -0.02, -w, d), (out, -w, d, w, d), (side, w, d, w, -0.02)):
        k.clay.face([spot(a, x0, z0), spot(b, x0, z0), spot(b, x1, z1), spot(a, x1, z1)], look, [(0, 0)] * 4)
    # Long cracks from when it dried.
    for _ in range(checks):
        l = min(0.8 * long, g.uniform(0.35, 1.1))
        s0, x0 = g.uniform(0.04, max(0.05, long - l - 0.04)), g.uniform(-0.26, 0.26) * wide
        m, line_ = 5, []
        for i in range(m + 1):
            q, u = ring((s0 + l * i / m) / long)
            line_.append((spot(q, x0 + 0.004 * rough(i * 0.7, o + _, 28), max(z for _x, z in u) + 0.0009), 0.0017 * sin(pi * i / m) ** 0.6 + 0.0002))
        for (c, w0), (d, w1) in zip(line_, line_[1:]):
            k.clay.face([c - side * w0, d - side * w1, d + side * w1, c + side * w0], out, [(0, 0)] * 4)


def timbers(r, side, posts, base=TIMBER):
    """The skirting, the rail under the joists and the posts of a wall, with their pegs."""
    k, w = r.k, r.w[side]
    for x in posts:  # Where the painted bays meet, behind the posts.
        k.clay.brush = vec(0.030, 0.020, 0.013)
        k.clay.face([w.f.at(a, b, -0.010) for a, b in ((x - 0.12, 0), (x + 0.12, 0), (x + 0.12, r.high), (x - 0.12, r.high))], w.f.z, [(0, 0)] * 4)
    f, seed = w.f, 30 * len(side) + int(w.long * 7)
    r.skirting(side, base=TIMBER * 1.05)
    hewn(k, f.at(0, r.high - 0.24, -0.012), f.at(w.long, r.high - 0.24, -0.012), 0.155, 0.085, f.z, base * 0.85, seed, 10, 3)
    for j, x in enumerate(posts):
        hewn(k, f.at(x, 0, -0.012), f.at(x + k.r.uniform(-0.010, 0.010), r.high - 0.20, -0.012), 0.17, 0.079, f.z, base * k.r.uniform(0.85, 1.05), seed + 3 + j, 6, 2)
        for e in (-0.032, 0.030):
            if 0.2 < x < w.long - 0.2:
                y = r.high - 0.235 + e * 0.6 + k.r.uniform(-0.006, 0.006)
                k.pole(f.at(x + e, y, 0.05), f.at(x + e * 1.05, y - 0.002, 0.080 + k.r.uniform(0.002, 0.020)), 0.0125, WORN * k.r.uniform(0.6, 1.0), n=7, thin=0.85)


# What stands on the boards, and darkens them where it does: the middle, half its length and breadth, what it is rounded by, and how it is turned.
def feet():
    out = [(4.535, 14.18, 0.23, 0.46, 0.0, 0), (3.68, 12.865, 0.87, 0.37, 0.0, 0), (0.92, 13.42, 0, 0, 0.195, 0), (3.86, 15.52, 0, 0, 0.12, 0), (1.02, 15.52, 0.44, 0.10, 0.03, 5), (1.62, 10.93, 0, 0, 0.165, 0),
           (4.52, 14.86, 0, 0, 0.135, 0), (1.72, 12.60, 0.035, 0.115, 0.02, 215), (2.02, 12.98, 0.07, 0.11, 0.02, 130), (3.42, 15.62, 0.10, 0.12, 0.02, 176), (2.20, 13.74, 0.56, 0.31, 0.0, -14), (0.60, 15.03, 0.10, 0.10, 0.0, 0), (0.60, 14.32, 0.10, 0.10, 0.0, 0), (0.61, 14.66, 0, 0, 0.10, 0)]
    out += [(u, v, 0.043, 0.043, 0.0, 0) for u in (4.72, 2.79) for v in (12.708, 11.392)]
    for f, them, size in ((place(1.42, 0, 11.52, 20), [(0.198 * cos(2 * pi * j / 3 + 0.5), 0.198 * sin(2 * pi * j / 3 + 0.5)) for j in range(3)], 0.016), (place(4.46, 0, 15.46), [(0.27 * cos(2 * pi * j / 3 + 0.35), 0.27 * sin(2 * pi * j / 3 + 0.35)) for j in range(3)], 0.018),
                          (place(0.64, 0, 10.60), [(x + (-0.03 if x < 0.5 else 0.03), z) for x in (0.085, 1.195) for z in (0.06, 0.56)], 0.030)):
        for x, z in them:
            q = f.at(x, 0, z)
            out.append((*ground(q), 0, 0, size, 0))
    return out


def ground(q):
    """Where over the floor a place of the world is, as U and V."""
    o, x, z = HOUSE.at(0, 0, 0), HOUSE.at(1, 0, 0) - HOUSE.at(0, 0, 0), HOUSE.at(0, 0, 1) - HOUSE.at(0, 0, 0)
    return float((q - o) @ x), float((q - o) @ z)


def far_from(foot, u, v):
    a, b, hu, hv, round_, turn = foot
    c, s_ = cos(np.radians(turn)), sin(np.radians(turn))
    x, y = (u - a) * c - (v - b) * s_, (u - a) * s_ + (v - b) * c
    out = hypot(max(abs(x) - hu, 0.0), max(abs(y) - hv, 0.0)) - round_
    return out if out > 0 or round_ else max(abs(x) - hu, abs(y) - hv)


# The brightest of the sky stands over the roofs to the north-west: from there, to the middle of the window.
SHINES = ((-7.92, 7.18, 4.94), (0.25, 1.30, 11.48))


def lit(u):
    """Between which V the light from the window lies on the floor, at this U, and between which U it lies at all."""
    (a, h, c), _ = SHINES
    on = lambda u_, v_: c + (v_ - c) / (u_ - a) * (u - a)
    return on(0.05, 10.98), on(0.45, 11.98), a + (0.45 - a) * h / (h - 0.62), a + (0.05 - a) * h / (h - 1.97)


def floor(r):
    """Broad boards that have been scoured for eighty years: hollow where people walk, with the heads of their nails, and one new piece."""
    k, g = r.k, r.r
    u0, u1, v0, v1 = r.spec.box
    n, them = 15, feet()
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
        near = 1.0
        for foot in them:
            d = far_from(foot, u, v)
            if d < 0.09:
                near = min(near, 1 - 0.58 * (1 - float(smooth(max(d, 0.0) / 0.09))))
        return (0.74 + 0.42 * worn(u, v)) * (1 - 0.35 * max(0.0, 1 - edge / 0.35)) * (1 + 0.10 * rough(u * 1.7, v * 0.9, 61)) * near

    def pieces(s, t, p, q):
        """A piece of board, in smaller ones where something stands on it or beside it."""
        mid, size = ((s + t) / 2, (p + q) / 2), max(t - s, q - p)
        if size > 0.16 and any(-0.04 - size * 0.7 < far_from(foot, *mid) < 0.075 + size * 0.7 for foot in them):
            m = (s + t) / 2, (p + q) / 2
            return pieces(s, t, p, m[1]) + pieces(s, t, m[1], q) if q - p >= t - s else pieces(s, m[0], p, q) + pieces(m[0], t, p, q)
        return [(s, t, p, q)]

    _, _, near_, far_ = lit(0.0)
    for j in range(n):
        k.oak.kind = (5, 1, 5, 0, 5, 1, 0, 5)[j * 5 % 8]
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
            k.tint(k.oak, vec(1.30, 1.10, 0.84) if new else BOARDS * vec(1.18, 1.30, 1.58), 0.05 if new else 0.15)
            low, gap, dip = 0.0 if new else -g.uniform(0.0, 0.005), g.uniform(0.0004, 0.0034), g.uniform(0.0, 0.05)
            m = max(2, ceil((d - c) / 0.22))
            tip = g.uniform(-0.03, 0.03)
            for s, t, x, y in ((a + gap, (a + b) / 2, -dip, 0.0), ((a + b) / 2, b - gap, 0.0, dip)):
                rows = [c + 0.002 + (d - c - 0.004) * i / m for i in range(m + 1)]
                v0_, v1_ = lit((s + t) / 2)[:2]
                shines, slant = near_ - 0.10 < t and s < far_ + 0.10, lambda u, v: 0.0
                strips = [s, t]
                if shines:  # Here the boards are cut as the edge of the light lies, and close on both its sides.
                    soft = [v0_ - 0.050, v0_ + 0.050, v0_ + 0.20, v0_ + 0.36, v0_ + 0.52, *(e for e in (v1_ - 0.050, v1_ + 0.050) if e > v0_ + 0.58)]
                    rows = sorted([e for e in rows if e < v0_ - 0.13 or e > max(v1_, v0_ + 0.52) + 0.13 or e in (rows[0], rows[-1])] + [e for e in soft if c + 0.03 < e < d - 0.03])
                    slant = lambda u, v, o=(s + t) / 2, lo=c, hi=d: 0.80 * (u - o) * min(1.0, max(0.0, v - lo - 0.002) / 0.12, max(0.0, hi - 0.002 - v) / 0.12)
                    strips = [s, *(e for e in (near_ - 0.03, near_ + 0.04, far_ - 0.07, far_ + 0.05) if s + 0.015 < e < t - 0.015), t]
                for s0_, t0_, p, q in [(*e, *h) for e in zip(strips, strips[1:]) for h in zip(rows, rows[1:])]:
                    for s_, t_, p_, q_ in pieces(s0_, t0_, p, q):
                        at = [(u, v + slant(u, v)) for u, v in ((s_, p_), (t_, p_), (t_, q_), (s_, q_))]
                        lean = [x + (y - x) * (e[0] - s) / (t - s) for e in at]
                        k.oak.face([HOUSE.at(u, low - 0.0015 * abs(e) / max(dip, 1e-6), v) for (u, v), e in zip(at, lean)], UP, [(u, -v) for u, v in at], [HOUSE.way(-e + tip, 1, 0) for e in lean], [tone(u, v) * (1.0 if not new else 0.85) for u, v in at])
            for at in joists:
                if c - 0.01 <= at <= d + 0.01:
                    for s in (0.05, b - a - 0.05):
                        for off in ((0.03, -0.03) if at in (c, d) else (0.0,)):
                            x, y, e = a + s + g.uniform(-0.01, 0.01), at + off + g.uniform(-0.008, 0.008), g.uniform(0.0045, 0.0065)
                            if c < y < d:
                                k.tint(k.iron, IRON * g.uniform(1.0, 3.2), 0.1)
                                k.iron.face([HOUSE.at(x + e * cos(t), low + 0.0012, y + e * sin(t)) for t in np.linspace(0, 2 * pi, 6)[:-1] + g.uniform(0, 1)], UP, [(0.01 * cos(t), 0.01 * sin(t)) for t in range(5)])
    k.oak.kind = None
    r.under(u0, u1, v0, v1, colour=SOOT * 0.45)


def boards(k, f, x, z, y, colour, things):
    """The upper side of a table or a board, in small pieces where something stands on it, so that it is dark under that. `things` are as `feet`, in the frame `f`."""
    def tone(a, b):
        near = 1.0
        for foot in things:
            d = far_from(foot, a, b)
            if d < 0.045:
                near = min(near, 0.30 + 0.70 * float(smooth(max(d + 0.002, 0.0) / 0.045)) ** 0.75)
        return near

    def pieces(s, t, p, q):
        mid, size = ((s + t) / 2, (p + q) / 2), max(t - s, q - p)
        if size > 0.052 and any(-0.010 - size * 0.6 < far_from(foot, *mid) < 0.020 + size * 0.6 for foot in things):
            m = (s + t) / 2, (p + q) / 2
            return pieces(s, t, p, m[1]) + pieces(s, t, m[1], q) if q - p >= t - s else pieces(s, m[0], p, q) + pieces(m[0], t, p, q)
        return [(s, t, p, q)]

    k.oak.brush, k.oak.shift = np.asarray(colour, float), k.r.uniform(0, 1, 2)
    n = max(1, round((x[1] - x[0]) / 0.21))
    for i in range(n):
        for s, t, p, q in pieces(x[0] + (x[1] - x[0]) * i / n, x[0] + (x[1] - x[0]) * (i + 1) / n, *z):
            at = [(s, p), (t, p), (t, q), (s, q)]
            k.oak.face([f.at(a, y, b) for a, b in at], f.y, [(b, a) for a, b in at], tones=[tone(a, b) for a, b in at])


def stain(k, u, v, size, colour, seed, y=0.0022, old=0.0):
    """Something that dripped on the boards, ran along them and went in. `old` is how far it has been scoured out again."""
    g = np.random.default_rng(seed)
    wood = BOARDS * vec(1.02, 1.06, 1.16) * 0.74

    def blot(a, b, ra, rb, much, n, h):
        k.oak.brush, k.oak.shift = on_oak(colour) * 0.9 * (1 - much) + wood * much, np.zeros(2)
        ring = [(a + ra * cos(t) * (1 + 0.55 * rough(cos(t) * 2.2 + seed, sin(t) * 2.2, seed)), b + rb * sin(t) * (1 + 0.55 * rough(cos(t) * 2.2 + 9, sin(t) * 2.2 + seed, seed))) for t in np.linspace(0, 2 * pi, n + 1)[:-1]]
        k.oak.face([HOUSE.at(a, h, b) for a, b in ring], UP, [(a, -b) for a, b in ring])

    # It went in along the grain: one long spot with a dark heart, and round drops about it that fell from as high.
    if size > 0.03:
        blot(u, v, size * 0.62, size * 1.9, 0.66 + 0.25 * old, 13, y)
        blot(u + 0.08 * size, v - 0.1 * size, size * 0.34, size * 1.15, 0.40 + 0.45 * old, 11, y + 0.0004)
        for e in (-1, 1):
            blot(u + e * size * g.uniform(0.25, 0.5), v + size * g.uniform(-0.6, 0.6), size * 0.07, size * g.uniform(1.4, 2.4), 0.80 + 0.15 * old, 7, y + 0.0003)
    for _ in range(5 if size > 0.03 else 2):
        a, d, q = g.uniform(0, 2 * pi), size * abs(g.normal(0, 1.6)) + 0.01, g.uniform(0.0025, 0.0085)
        blot(u + d * cos(a), v + d * sin(a), q, q * g.uniform(1.0, 1.35), 0.30 + 0.5 * old, 7, y + 0.0006)


def ceiling(r):
    """The tree goes on over the boards above the bed, as far out as the painter could reach from his bench."""
    k = r.k
    u0, u1, v0, v1 = r.spec.box
    joists = [v0 + (v1 - v0) * (j + 0.5) / 7 for j in range(7)]
    wide = (u1 - u0) / 17
    for j, v in enumerate(joists):
        skew = k.r.uniform(-0.012, 0.012)
        k.oak.kind = (0, 5, 0, 2, 0, 5, 2)[j]
        hewn(k, HOUSE.at(u0 - 0.03, r.high + 0.004, v - skew), HOUSE.at(u1 + 0.03, r.high + 0.004, v + skew), (0.135, 0.150, 0.128, 0.152, 0.130, 0.148, 0.138)[j], (0.182, 0.194, 0.176, 0.197, 0.186, 0.178, 0.192)[j], -UP, TIMBER * vec(0.98, 1.02, 1.08) * (0.92, 1.06, 0.82, 1.0, 1.12, 0.86, 0.98)[j], 600 + j, 12, 3)
    k.oak.kind = 0
    n = 17
    for j in range(n):
        a, c = (u0 + (u1 - u0) * (j + e) / n for e in (0, 1))
        k.tint(k.oak, on_oak(vec(0.30, 0.215, 0.135)), 0.14)
        for lo, hi in ((v0 + 0.001, joists[3]), (joists[3], v1 - 0.001)):
            q = [(a + 0.0015, lo), (c - 0.0015, lo), (c - 0.0015, hi), (a + 0.0015, hi)]
            k.oak.face([HOUSE.at(x, r.high, y) for x, y in q], -UP, [(x, -y) for x, y in q])
    k.tint(k.clay, SOOT, 0.0)
    k.clay.face([HOUSE.at(*q) for q in ((u0 - 0.05, r.high + 0.02, v0 - 0.05), (u1 + 0.05, r.high + 0.02, v0 - 0.05), (u1 + 0.05, r.high + 0.02, v1 + 0.05), (u0 - 0.05, r.high + 0.02, v1 + 0.05))], -UP, [(0, 0)] * 4)
    k.plaster.brush = np.ones(3)
    for bay, count in enumerate((6, 10, 9, 4)):
        a, b = joists[bay] + 0.045, joists[bay + 1] - 0.045
        for j in range(count):
            s, t = u1 - wide * j - 0.003, u1 - wide * (j + 1) + 0.003
            y = r.high - 0.003 - k.r.uniform(0, 0.003)
            tone = k.r.uniform(0.86, 1.08)
            slip = k.r.uniform(-0.010, 0.010)
            spot = lambda u, v: ((1024 * bay + 2 + min((u1 - u) * 358, 1020)) / 4096, (1790 + 2 + 254 * np.clip((v - a + 0.02 + slip) / 0.72, 0, 1)) / 2048)
            for c, d in ((a, (a + b) / 2), ((a + b) / 2, b)):
                q = [(s, c), (t, c), (t, d), (s, d)]
                k.plaster.drawn([HOUSE.at(u, y, v) for u, v in q], -UP, [spot(u, v) for u, v in q], tones=[tone] * 4)


# --- The beds ------------------------------------------------------------------------------------------------------
BED = (4.765, 12.75, 2.02, 1.40)  # Its corner by the wall, its length out into the room, and its breadth to the north.


def figure(k, f, x, y, z, box, tones=1.0, parts=4, rows=1):
    """A painted board: a piece (x0, y0, x1, y1) of the picture, in pixels, on a face that looks along Z."""
    a, b, c, d = box
    k.figure.brush = np.ones(3) * tones
    for i in range(parts * rows):
        s, t, v0, v1 = i % parts / parts, (i % parts + 1) / parts, i // parts / rows, (i // parts + 1) / rows
        q = [(s, v0), (t, v0), (t, v1), (s, v1)]
        k.figure.face([f.at(x[0] + (x[1] - x[0]) * u, y[0] + (y[1] - y[0]) * v, z) for u, v in q], f.z, [((a + (c - a) * u) / 2048, (d + (b - d) * v) / 1024) for u, v in q])


def coated(k, f, x, y, z, colour, skip="", m=None, spread=0.06, grain=1):
    k.plain(m or k.coat, f, x, y, z, colour, skip, spread, grain)


TEAL, RUST = vec(0.070, 0.098, 0.078), vec(0.200, 0.088, 0.046)


def knob(k, f, r, colour, m=None):
    turned(k, m or k.coat, f, [(r * 0.62, 0.0), (r * 0.52, r * 0.22), (r * 0.86, r * 0.55), (r, r * 1.05), (r * 0.90, r * 1.55), (r * 0.55, r * 1.95), (0.0, r * 2.10)], colour, 16)


def big_bed(r):
    k, g = r.k, r.r
    u, v, long, wide = BED
    f = place(u, 0, v, 180)  # X from the head out into the room, Z to the north.
    top, post = 0.47, 0.085
    for x, high in ((0.033, 1.06), (long - 0.045, 0.74)):  # Those at the head stand close against the wall, and one sees no light behind them.
        for z in (0.042, wide - 0.042):
            k.beam(f.at(x, 0.0, z), f.at(x, high, z), post, post, TEAL, up=f.x, m=k.coat, chip=0.009, cut=0.3, spread=0.05)
            knob(k, f.on(x, high, z), 0.042, WORN * 1.05, k.oak)
    k.clay.brush = TIMBER * 0.30  # And under the board it is dark down to the tick.
    for j in range(8):
        a, b = (0.08 + (wide - 0.16) * (j + e) / 8 for e in (0, 1))
        k.clay.face([f.at(0.050, 0.28, b), f.at(0.050, 0.28, a), f.at(0.050, 0.47, a), f.at(0.050, 0.47, b)], f.x, [(0, 0)] * 4)
    for z in (0.035, wide - 0.035):
        k.beam(f.at(0.05, top - 0.07, z), f.at(long - 0.05, top - 0.07, z), 0.045, 0.16, TEAL * 1.1, m=k.coat, chip=0.007, cut=0.26, spread=0.05)
    k.beam(f.at(long - 0.045, top - 0.07, 0.05), f.at(long - 0.045, top - 0.07, wide - 0.05), 0.045, 0.16, TEAL * 1.1, m=k.coat, chip=0.007, cut=0.26, spread=0.05)
    # A low board at the foot, with a rail that hands have worn.
    for j in range(6):
        a, b = (0.0865 + (wide - 0.173) * (j + e) / 6 for e in (0, 1))
        for side in (1, -1):
            k.coat.brush, k.coat.shift = RUST * 1.10, np.array((0.13, 0.2))
            x = long - (0.032 if side > 0 else 0.058)
            k.coat.face([f.at(x, 0.4825, a), f.at(x, 0.4825, b), f.at(x, 0.6475, b), f.at(x, 0.6475, a)], f.x * side, [(0, a), (0, b), (0.165, b), (0.165, a)])
    k.beam(f.at(long - 0.045, 0.675, 0.07), f.at(long - 0.045, 0.675, wide - 0.07), 0.055, 0.05, WORN * 0.85, chip=0.012, cut=0.3)
    # The head, with its picture.
    h = f.on(0.055, 0, wide, turn=90)  # X to the south, as one sees it who stands in the room.
    figure(k, h, (0.08, wide - 0.08), (0.47, 0.985), 0.0, (18, 786, 622, 1006), parts=7, rows=3)
    coated(k, f, (0.022, 0.053), (0.40, 0.99), (0.08, wide - 0.08), TEAL * 0.8, "r")
    k.beam(f.at(0.042, 1.005, 0.06), f.at(0.042, 1.005, wide - 0.06), 0.075, 0.06, TEAL * 1.15, m=k.coat, chip=0.012, cut=0.26, spread=0.05)
    k.solid(f, (0, long), (0, wide), (0, 0.62))

    for j in range(5):
        a, b = (1.15 + (long - 1.24) * (j + e) / 5 for e in (0, 1))
        k.sacking.brush = CANVAS * 0.8
        k.sacking.face([f.at(a, 0.44, 0.064), f.at(b, 0.44, 0.064), f.at(b, 0.495, 0.064), f.at(a, 0.495, 0.064)], -f.z, [(a, 0), (b, 0), (b, 0.16), (a, 0.16)])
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
    fall = 0.205
    xs = np.concatenate([np.linspace(0.075, 1.16, 27), np.linspace(1.24, 1.34, 2)])
    ts = np.concatenate([np.linspace(-fall, -0.05, 5), [-0.022, 0.0, 0.03], np.linspace(0.075, wide - 0.06, 16)])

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
        drop *= 1 + 0.03 * rough(x * 2.1, 3.0, seed + 40)  # Its foot is not level.
        return x + 0.01 * sin(9 * s + seed), top + 0.016 + lift - drop, edge - bend * sin(a) * 0.8 - 0.012 - sway

    xs, ts = np.linspace(0.10, 1.34, 31), np.linspace(-fall, wide - 0.06, 40)
    # Beside the bed stands the low one, and there the foot of the sheet comes down on its tick and lies in folds.
    us, ws = np.linspace(0.0, 1.5, 31), np.linspace(-0.46, 0.0, 24)
    lies = np.array([[low_tick(min(max(a - u + LITTLE[0], 0.10), 1.6), min(LITTLE[1] - v + b, LITTLE[3] - 0.04)) for b in ws] for a in us])

    def tick(x, z):
        i, j = np.clip(x / 1.5 * 30, 0, 29.999), np.clip((z + 0.46) / 0.46 * 23, 0, 22.999)
        a, b = i.astype(int), j.astype(int)
        e, h = i - a, j - b
        return (lies[a, b] * (1 - e) + lies[a + 1, b] * e) * (1 - h) + (lies[a, b + 1] * (1 - e) + lies[a + 1, b + 1] * e) * h + 0.007

    thick, slack = 0.014, 1.13  # There is more of it than of the bed, and so it lies in folds.
    flat = np.stack(np.meshgrid(xs * slack, ts * slack, indexing="ij"), -1)
    start = np.array([[(x, hill(x, max(t, 0.10)) + 0.050 + 0.040 * rough(x * 5, t * 5, 83) + 0.030 * rough(x * 11, t * 11, 84), t) for t in ts] for x in xs])
    pins = np.array([[(t > wide - 0.10) or (i in (0, 30) and t > 0.16) or i == 0 for t in ts] for i, x in enumerate(xs)])
    for j, t in enumerate(ts):  # At the head it is tucked in.
        if t < 0.05:
            start[0, j] = (xs[0] + 0.004, 0.518 + min(t, 0.0), 0.02 * smooth(t / 0.05) - 0.024 * smooth(-t / 0.02))
    bed = lambda x, z: 0.507 if z < 0.066 else hill(x, max(z, 0.085)) + 0.004
    spot = settled(flat, start, pins, over_bed(bed, (0.0, 1.5), (-0.02, wide), -0.014, thick, tick), bend=0.02, thick=thick, steps=280)
    def lie_(q):  # Darker in the hollows of its folds than on their backs.
        h = np.where(q[..., 2] > 0.02, q[..., 1], -q[..., 2])
        soft = h.copy()
        for _ in range(4):
            for axis in (0, 1):
                e = np.concatenate([soft.take([0], axis), soft, soft.take([-1], axis)], axis)
                soft = (e.take(range(0, e.shape[axis] - 2), axis) + soft + e.take(range(2, e.shape[axis]), axis)) / 3
        return 1 + np.clip((h - soft) * 14, -0.28, 0.12)

    for i, x in enumerate(xs):
        for j, t in enumerate(ts):
            hid = float(smooth((x - back(t) + 0.10) / 0.10))  # Under the blankets it is pressed flat.
            if spot[i, j, 2] > 0.06:
                spot[i, j, 1] += hid * (min(spot[i, j, 1], hill(x, spot[i, j, 2]) + 0.016) - spot[i, j, 1])
            else:
                spot[i, j, 2] += hid * (max(spot[i, j, 2], -0.030) - spot[i, j, 2])
                spot[i, j, 1] = max(spot[i, j, 1], (top - 0.075) * hid)  # Its corner is drawn up under the blanket.
    near, across = np.linspace(0, 30, 26), np.linspace(0, 39, 33)
    spot, xs, ts = drape.finer(spot, 26, 33), np.interp(near, np.arange(31), xs), np.interp(across, np.arange(40), ts)
    flat = [[((1024 + 3 + 506 * (x - 0.04) / 1.32) / 2048, (3 + 506 * (1 - (t + fall) / (1.36 + fall))) / 1024) for t in ts] for x in xs]
    lie = lie_(spot)
    lie[:, 0] *= 0.72  # Its hem is turned in and sewn.
    lie[:, 1] *= 1.05
    surface(k.sheet, [[f.at(*q) for q in row] for row in spot], UP - f.z * 0.4, SHEET * vec(0.97, 0.955, 0.93), np.array(flat), lie, both=0.0025)
    pillows(k, f.on(0.29, 0, 0), hill, wide)

    def blanket(m, rows, ts, lift, tone, seed, much, bulk=0.006, thick=0.007):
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
        surface(m, spot, UP, tone, np.array(flat), np.array(tones), both=thick)
        return spot

    # Two blankets. The upper one is striped and mended, and its end is thrown back towards the foot.
    def striped(t):
        foot = 1.985 - 0.075 * float(smooth((0.13 - t) / 0.06))
        out = [(foot + (back(t) + 0.03 - foot) * i / 16, 0.0, 0.93 * i / 16) for i in range(17)]
        for a in np.linspace(0, pi, 6)[1:]:
            out.append((back(t) + 0.03 - 0.030 * sin(a), 0.030 * (1 - cos(a)), 0.93 + 0.03 * a))
        flap = 0.40 - 0.10 * t + 0.03 * sin(5 * t)
        return out + [(back(t) + 0.03 + flap * i / 9, 0.060 - 0.016 * (i / 9) ** 3, 1.03 + 0.38 * i / 9) for i in range(1, 10)]

    ts = np.concatenate([np.linspace(-0.275, -0.06, 5), [-0.038, -0.020, -0.006, 0.010, 0.032, 0.058], np.linspace(0.092, wide - 0.05, 17), [wide, wide + 0.04, wide + 0.26]])
    lie = blanket(k.stripes, lambda t: [(x, up, run * 1.455 / 1.41) for x, up, run in striped(t)], ts, 0.030, np.ones(3), 5, 0.006, 0.0035, 0.010)
    # Where it came off the loom its threads were left, and tied a few at a time.
    for (a, a_), (b, b_) in zip(zip(lie[-1], lie[-2]), zip(lie[-1][1:-2], lie[-2][1:-2])):
        for e in (0.14, 0.38, 0.62, 0.86):
            o, way = a * (1 - e) + b * e, unit(a - a_ + (b - b_)) + unit(b - a) * g.normal(0, 0.42)
            side, l = unit(b - a) * 0.0030, g.uniform(0.028, 0.062)
            k.wool.brush = (MADDER * vec(0.55, 1.1, 1.3) if g.random() < 0.6 else vec(0.25, 0.125, 0.050)) * g.uniform(0.6, 1.1)
            mid, end = o + way * l * 0.5 - UP * 0.004, o + way * l * 0.85 + unit(b - a) * g.normal(0, 0.012) - UP * 0.016
            k.wool.face([o - side, o + side, mid + side * 0.9, mid - side * 0.9], UP, [(0, 0), (0.006, 0), (0.006, l / 2), (0, l / 2)])
            k.wool.face([mid - side * 0.9, mid + side * 0.9, end + side * 0.5, end - side * 0.5], UP, [(0, l / 2), (0.006, l / 2), (0.006, l), (0, l)])
    # Patches that somebody has set in with what there was.
    for (i0, i1), (j0, j1), cloth_, thread in (((5, 7), (12, 15), vec(0.135, 0.125, 0.085), FLEECE * 0.7), ((12, 14), (20, 22), vec(0.085, 0.082, 0.085), HEMP)):
        piece = np.array([[lie[i][j] for j in range(j0, j1 + 1)] for i in range(i0, i1 + 1)]) + UP * 0.0035
        # It was torn off something and not cut by a thread, and it has drawn the blanket together round it.
        mid = piece.mean((0, 1))
        turned_ = piece - mid
        c_, s_ = cos(0.16 - 0.3 * (i0 > 9)), sin(0.16 - 0.3 * (i0 > 9))
        for i in range(piece.shape[0]):
            for j in range(piece.shape[1]):
                e = turned_[i, j]
                much = 1 + 0.13 * rough(i * 1.7 + i0, j * 1.9, 77)
                piece[i, j] = mid + vec((e[0] * c_ - e[2] * s_) * much, e[1] + 0.0015, (e[0] * s_ + e[2] * c_) * much)
        k.wool.shift = g.uniform(0, 1, 2)
        surface(k.wool, piece, UP, cloth_, grid(np.arange(piece.shape[0]) * 0.047, np.arange(piece.shape[1]) * 0.07), np.array([[0.80 if i in (0, piece.shape[0] - 1) or j in (0, piece.shape[1] - 1) else 1.1 for j in range(piece.shape[1])] for i in range(piece.shape[0])]))
        ring = [*piece[:, 0], *piece[-1, 1:], *piece[::-1, -1][1:], *piece[0, ::-1][1:]]
        middle = np.mean(ring, 0)
        stitches(k, k.clay, [q + (middle - q) * 0.03 for q in ring], UP, thread * 0.8)

def straw(k, at, way, long, wide=0.0022):
    way = unit(way) * long / 2
    side = unit(np.cross(way, UP + vec(0.01, 0.0, 0.02))) * wide
    k.straw.brush = vec(0.50, 0.375, 0.165) * k.r.uniform(0.5, 1.25)
    n = np.cross(side, way)
    n = n if n[1] >= 0 else -n
    k.straw.face([at - way - side, at - way + side, at + way + side * 0.6, at + way - side * 0.6], n, [(0, 0)] * 4)


def cushion(k, m, f, deep, wide, high, colour, dent=0.35, seed=1, n=(11, 14), uv=1.0, sag=0.0):
    """A sack of feathers, on both its sides, with corners that stick out and a hollow where a head lay. X is its depth and Z its breadth."""
    a, b = np.linspace(-1, 1, n[0] + 1), np.linspace(-1, 1, n[1] + 1)

    def spot(s, t, side):
        fat = max(0.0, (1 - abs(s) ** 2.6) * (1 - abs(t) ** 3.4)) ** 0.55
        pinch = 1 / max(1.0, (abs(s) ** 3.3 + abs(t) ** 3.3) ** (1 / 3.3)) - 0.035 * (1 - s * s) * (abs(t) ** 3) - 0.035 * (1 - t * t) * (abs(s) ** 3)
        x, z = s * deep / 2 * pinch, t * wide / 2 * pinch * (1 + 0.04 * rough(s * 1.3, t * 1.3, seed + 9))
        q = hypot((s + 0.12) / 0.62, (t - 0.10) / 0.40)
        hollow = dent * np.exp(-q * q) if side > 0 else 0
        # Round the dent the ticking is drawn into short creases that run out from it, and at the corners it puckers.
        way = atan2(t - 0.10, s + 0.12)
        wrinkle = 0.13 * max(0.0, sin(7 * way + 2.2 * rough(way * 1.3, q * 1.2, seed))) ** 3 * np.exp(-((q - 1.15) / 0.38) ** 2) + 0.09 * (1 - abs(rough(s * 2 + t, t * 2.5 - s, seed))) ** 4
        y = side * high / 2 * fat * (1 - hollow + wrinkle + 0.10 * rough(s * 1.5, t * 1.5, seed + 2)) * (1.0 if side > 0 else 0.55)
        return f.at(x, y + high * 0.275 - sag * s * s - 0.22 * high * (abs(s) * abs(t)) ** 2.5, z)

    for side in (1, -1):
        m.shift = k.r.uniform(0, 1, 2)
        seam = np.array([[1 - 0.42 * np.exp(-((1 - max(abs(s), abs(t))) / 0.05) ** 2) - 0.10 * np.exp(-((s / 0.5) ** 2 + ((t - 0.12) / 0.4) ** 2)) for t in b] for s in a])
        surface(m, [[spot(s, t, side) for t in b] for s in a], f.y * side, colour, grid(a * deep / 2 * uv, b * wide / 2 * uv), seam)
    # It is sewn together at the one end, and with thread that was at hand.
    stitches(k, k.clay, [spot(s, -0.955, 1) for s in np.linspace(-0.86, 0.86, 9)], unit(f.y - f.z * 0.6), HEMP * 0.8, 0.021, 0.011, 0.0010)


def pillow(k, f, deep, wide, high, colour, seed, dent, at=(-0.05, 0.05)):
    """Linen over feathers: there is more of it than it holds, and so it lies in creases that run in from its seams and towards where a head has been. X is its depth, Z its breadth."""
    n, c, slack = 24, 34, 1.13
    a, b = np.linspace(-1, 1, n), np.linspace(-1, 1, c)
    out = lambda s, t: (s * deep / 2 * (1 - 0.055 * (1 - t * t)), t * wide / 2 * (1 - 0.040 * (1 - s * s)))
    us, ws = np.linspace(-deep * 0.52, deep * 0.52, 40), np.linspace(-wide * 0.52, wide * 0.52, 50)

    def fat(x, z):
        s, t = np.clip(x / deep * 2.06, -1, 1), np.clip(z / wide * 2.06, -1, 1)
        y = high * (np.maximum(0, (1 - np.abs(s) ** 2.6) * (1 - np.abs(t) ** 3.0))) ** 0.52
        q = np.hypot((x - at[0]) / (0.46 * deep), (z - at[1]) / (0.30 * wide))
        return y * (1 - dent * np.exp(-(q**2.0))) * (1 + 0.16 * (rough(x * 9, z * 9, seed) + 0.6 * rough(x * 21, z * 21, seed + 1)))

    grid_ = np.array([[fat(x, z) for z in ws] for x in us])
    flat = np.stack(np.meshgrid(a * deep / 2 * slack, b * wide / 2 * slack, indexing="ij"), -1)
    start = np.zeros((n, c, 3))
    for i, s in enumerate(a):
        for j, t in enumerate(b):
            x, z = out(s, t)
            rim = max(abs(s), abs(t)) > 0.999
            start[i, j] = (x, 0.0 if rim else float(fat(x, z)) + 0.012 + 0.020 * rough(x * 16, z * 16, seed + 3) * (1 - max(abs(s), abs(t)) ** 6), z)
    pins = np.zeros((n, c), bool)
    pins[[0, -1]], pins[:, [0, -1]] = True, True

    def bounds(p):
        i, j = (np.clip((e - lo) / (hi - lo) * (m - 1), 0, m - 1.001) for e, lo, hi, m in ((p[:, 0], us[0], us[-1], 40), (p[:, 2], ws[0], ws[-1], 50)))
        g, h = i.astype(int), j.astype(int)
        u, v = i - g, j - h
        low = (grid_[g, h] * (1 - u) + grid_[g + 1, h] * u) * (1 - v) + (grid_[g, h + 1] * (1 - u) + grid_[g + 1, h + 1] * u) * v
        touch = p[:, 1] < low
        p[:, 1] = np.maximum(p[:, 1], low)
        return p, touch

    p = drape.finer(settled(flat, start, pins, bounds, bend=0.02, thick=0.010, steps=150), 17, 24)
    p[..., 1] -= 0.20 * high * (np.abs(p[..., 0]) / deep * 2 * np.abs(p[..., 2]) / wide * 2) ** 2.5
    soft = p[..., 1].copy()
    for _ in range(3):
        for axis in (0, 1):
            e = np.concatenate([soft.take([0], axis), soft, soft.take([-1], axis)], axis)
            soft = (e.take(range(0, e.shape[axis] - 2), axis) + soft + e.take(range(2, e.shape[axis]), axis)) / 3
    lie = 1 + np.clip((p[..., 1] - soft) * 26, -0.30, 0.10)
    lie[[0, -1]] *= 0.50
    lie[:, [0, -1]] *= 0.50
    lie[[1, -2], 1:-1] *= 0.90
    lie[1:-1, [1, -2]] *= 0.90
    grease = np.exp(-(((p[..., 0] - at[0]) / 0.10) ** 2 + ((p[..., 2] - at[1]) / 0.12) ** 2))[..., None]
    k.creased.shift = k.r.uniform(0, 1, 2)
    uv = grid(np.linspace(0, deep * slack, 17), np.linspace(0, wide * slack, 24))
    surface(k.creased, [[f.at(*q) for q in row] for row in p], f.y, colour, uv, lie[..., None] * (1 - grease * vec(0.10, 0.17, 0.28)))
    under = [[f.at(x, -0.42 * high * (max(0.0, (1 - abs(s) ** 2.6) * (1 - abs(t) ** 3.0))) ** 0.55 - 0.20 * high * (abs(s) * abs(t)) ** 2.5, z) for t in b[::3] for x, z in [out(s, t)]] for s in np.linspace(-1, 1, 7)]
    surface(k.creased, under, -f.y, colour * 0.9, grid(np.linspace(0, deep, 7), np.linspace(0, wide, len(b[::3]))), np.array([[0.62 if i in (0, 6) or j in (0, len(b[::3]) - 1) else 1.0 for j in range(len(b[::3]))] for i in range(7)]))


def pillows(k, f, hill, wide):
    for x, z in ((0.02, 0.42), (-0.06, 1.0)):  # Dark under them, and no hole where no ray came.
        k.clay.brush = SHEET * 0.35
        k.clay.face([f.at(x + a, min(float(hill(0.29 + x + e, z + h)) for e in (-0.17, 0.17) for h in (-0.22, 0.22)) - 0.004, z + b) for a, b in ((-0.19, -0.25), (-0.19, 0.25), (0.19, 0.25), (0.19, -0.25))], UP, [(0, 0)] * 4)
    y = float(hill(0.29, 0.5))
    pillow(k, f.on(0.018, y + 0.026, 0.42, turn=10, roll=-7), 0.42, 0.66, 0.078, SHEET * vec(0.90, 0.87, 0.80), 90, 0.45, (-0.03, 0.08))
    pillow(k, f.on(-0.065, y + 0.098, 1.01, turn=-6, roll=-27), 0.40, 0.62, 0.088, vec(0.50, 0.42, 0.29), 96, 0.22, (-0.02, -0.06))


LITTLE = (4.55, 13.235, 1.74, 0.74, 0.235)  # Its corner in the room, its length, its breadth, and how high its frame is.


def low_tick(x, z):
    """How high the tick of the low bed lies, in its own frame."""
    _, _, long, wide, top = LITTLE
    s, t = np.clip((x - 0.05) / (long - 0.1), 0, 1), np.clip((z - 0.035) / (wide - 0.07), 0, 1)
    y = top - 0.03 + 0.125 * (4 * t * (1 - t)) ** 0.33 * (4 * s * (1 - s)) ** 0.22 + 0.014 * rough(x * 3.5, z * 3.5, 171)
    y -= 0.045 * np.exp(-(((x - 0.85) / 0.5) ** 2 + ((z - 0.25) / 0.16) ** 2))
    # Towards the large bed, and under it, it is pressed flat.
    w = float(smooth((z - 0.33) / 0.11))
    return y * (1 - w) + min(y, 0.268) * w


def truckle(r):
    """The low bed that lives under the large one, pulled half out. It runs on four wheels."""
    k, g = r.k, r.r
    f = place(LITTLE[0], 0, LITTLE[1], 180)
    long, wide, top = LITTLE[2:]
    k.oak.kind, old = 0, WORN * vec(0.60, 0.64, 0.66)
    for x in (0.03, long - 0.03):
        k.beam(f.at(x, top - 0.065, 0.0), f.at(x, top - 0.065, wide), 0.05, 0.12, old, chip=0.008, cut=0.3)
        for z in (0.03, wide - 0.03):
            k.beam(f.at(x, 0.075, z), f.at(x, top + 0.045, z), 0.06, 0.06, old * 0.92, up=f.x, chip=0.008)
            w = f.on(x + (0.045 if x < 1 else -0.045), 0.055, z, turn=0, pitch=90)
            turned(k, k.oak, w.on(0, -0.016, 0), [(0.0, 0.0), (0.050, 0.0), (0.055, 0.006), (0.055, 0.028), (0.050, 0.034), (0.0, 0.034)], DARK * 0.9, 12)
    for z in (0.024, wide - 0.02):
        k.beam(f.at(0.05, top - 0.066, z), f.at(long - 0.05, top - 0.066, z), 0.035, 0.11, old * 1.05, chip=0.007, cut=0.35)
    k.oak.kind = None
    k.solid(f, (0, long), (0, wide), (0, 0.33))

    hill = low_tick
    xs, zs = np.linspace(0.055, long - 0.055, 18), np.linspace(0.038, wide - 0.038, 9)
    k.sacking.shift = g.uniform(0, 1, 2)
    seam = np.array([[1 - 0.25 * (j in (0, 8)) for j in range(9)] for _ in xs])
    surface(k.sacking, [[f.at(x, hill(x, z), z) for z in zs] for x in xs], UP, CANVAS * vec(1.05, 0.98, 0.86), grid(xs, zs), seam)
    cushion(k, k.sacking, f.on(0.24, 0.322, 0.215, turn=-9, roll=-4), 0.31, 0.42, 0.135, CANVAS * vec(1.12, 1.1, 1.05), 0.45, 97, (7, 9))
    # A blanket that was pushed down to the foot. It lies in long folds across the tick, and they hang over the rail.
    n, c, th = 30, 46, 0.018
    a, b = np.linspace(0, 1, c), np.linspace(0, 1, n)
    wide_, deep_ = 1.34, 0.70
    flat = np.stack(np.meshgrid(b * deep_, a * wide_, indexing="ij"), -1)
    start = np.zeros((n, c, 3))
    way = np.cumsum(np.repeat([0.55, 1.5, 0.9, 2.1, 0.7, 1.3, 0.5, 1.0], 6)[:c] * np.random.default_rng(186).uniform(0.7, 1.3, c))
    way = (way - way[0]) / (way[-1] - way[0]) * 2 * pi * 4.0
    for i, t in enumerate(b):
        for j, e in enumerate(a):
            z = 0.40 - 0.43 * min(1.0, t / 0.62)
            x = 0.74 + 0.80 * e + 0.05 * sin(3.0 * t + 1) * (1 - e)
            y = (hill(x, max(z, 0.05)) + 0.030 * float(smooth(t / 0.2)) + 0.010 if t < 0.62 else top + 0.045 - (t - 0.62) * deep_)
            up = 0.026 * (1 + sin(way[j] + 0.9 * sin(2.4 * t))) * (0.66 + 0.42 * sin(way[j] * 0.41 + 2.2)) * (0.25 + 0.75 * float(smooth(t / 0.25)))
            start[i, j] = (x, y + up, z) if t < 0.62 else (x, y, -0.024 - up)
    bed_ = lambda x, z: top + 0.015 if z < 0.045 else hill(x, z)
    pins = np.zeros((n, c), bool)
    pins[0, ::5] = True  # There it goes in under the large bed.
    for j in range(0, c, 5):
        start[0, j, 1] = hill(start[0, j, 0], start[0, j, 2]) + th / 2 + 0.004
    for q in range(4):  # Between its folds it lies on the tick, and there it stays.
        for i, e in ((11, 0.0),):
            j = int(np.abs(way + 0.9 * sin(2.4 * b[i]) - (1.5 * pi + 2 * pi * q)).argmin())
            pins[i, j] = True
            start[i, j, 1] = bed_(start[i, j, 0], start[i, j, 2]) + th / 2 + 0.003
    bed = lambda x, z: top + 0.015 if z < 0.045 else hill(x, z)
    spot = settled(flat, start, pins, over_bed(bed, (0.0, long), (0.0, 0.60), -0.002, th), bend=0.16, thick=th, steps=300)
    k.wool.shift = g.uniform(0, 1, 2)
    spot = drape.finer(spot, 18, 38)
    spot[..., 1] += 0.009 * (spot[..., 2] > 0.02)
    spot[..., 2] -= 0.006 * (spot[..., 2] <= 0.02)
    spot[0, :, 1], spot[1, :, 1] = spot[0, :, 1] - 0.045, spot[1, :, 1] - 0.012
    # It is thick, and its edge is turned in and sewn.
    put = [[f.at(*q) for q in row] for row in spot]
    band = lambda i, j: FLEECE * 0.52 if i not in (12, 14) else WOAD * vec(1.3, 0.95, 0.62)
    h = np.where(spot[..., 2] > 0.01, spot[..., 1], -spot[..., 2])
    soft = h.copy()
    for _ in range(3):
        soft = (np.roll(soft, 1, 1) + soft + np.roll(soft, -1, 1)) / 3
    lie = 1 + np.clip((h - soft) * 14, -0.30, 0.14)
    lie = lie * np.array([[1 - 0.22 * (j in (0, 37)) - 0.25 * (i == 17) + 0.10 * rough(j * 0.2, i * 0.3, 188) for j in range(38)] for i in range(18)])
    surface(k.wool, put, UP + f.way(0, 0, -0.6), band, grid(np.linspace(0, deep_, 18), np.linspace(0, wide_, 38)), lie, both=0.012)
    # Straw that has come out of the tick and lies about on the floor.
    for _ in range(34):
        u, v = g.uniform(2.7, 4.5), 13.28 + abs(g.normal(0, 0.16))
        straw(k, HOUSE.at(u, g.uniform(0.004, 0.010), v), vec(g.normal(), g.normal() * 0.04, g.normal()), g.uniform(0.04, 0.17))
    for _ in range(0):
        straw(k, f.at(0.62 + g.normal(0, 0.05), hill(0.62, 0.05) + 0.004 + g.uniform(-0.02, 0.01), 0.045 - g.uniform(0, 0.04)), f.way(g.normal() * 0.6, -abs(g.normal()) * 0.35, -1), g.uniform(0.05, 0.13))


# --- The window and the line ---------------------------------------------------------------------------------------
def pegged(seed, wide, high, held, slack, rows=30, across=28, bend=0.012, thick=0.008):
    """A cloth that is held on a line at the places `held` along its edge, from 0 to 1, each given as (place, where along X, how high, how far out). There is more cloth than
    line between them, and so it sinks there and hangs in folds that run down from where it is held."""
    g = np.random.default_rng(seed)
    s, t = np.linspace(0, 1, across), np.linspace(0, 1, rows)
    flat = np.stack(np.broadcast_arrays(wide * (s[None] - 0.5) * (1 + 0.03 * np.sin(3 * t[:, None] + seed)), -high * t[:, None]), -1).astype(float)
    at, xs, ys, zs = (np.array(e, float) for e in zip(*held))
    x, y = np.interp(s, at, xs), np.interp(s, at, ys)
    off = np.array([np.min(np.abs(a - at)) for a in s]) * wide
    start = np.zeros((rows, across, 3))
    start[..., 0] = x[None] * (1 + 0.02 * t[:, None])
    wave = np.sin(2 * np.pi * (s * g.uniform(2.2, 3.4) + g.uniform())) + 0.6 * np.sin(2 * np.pi * (s * g.uniform(4.2, 5.6) + g.uniform()))
    start[..., 1] = y[None] - high * t[:, None] - 0.9 * slack * np.minimum(off, 0.08)[None]
    start[..., 2] = np.interp(s, at, zs)[None] + 0.030 * np.sqrt(slack / 0.12) * wave[None] * (0.25 + 0.75 * np.minimum(1, t[:, None] * 3)) + 0.012 * np.sin(5 * t[:, None] + 7 * s[None])
    pins = np.zeros((rows, across), bool)
    for a, b, c, d in held:
        j = int(round(a * (across - 1)))
        for e in (j, j + 1 if j + 1 < across else j - 1):
            pins[0, e], start[0, e] = True, (b + (e - j) * wide / (across - 1) * 0.8, c, d)
    p = settled(flat, start, pins, lambda p: (p, np.zeros(len(p), bool)), bend=bend, thick=thick, steps=340).copy()
    low = np.clip((t[:, None] - 0.80) / 0.20, 0, 1) ** 2  # It was torn off a longer piece, and its foot curls where it dries.
    p[..., 1] += low * (0.018 * np.sin(5 * s + seed) + 0.011 * np.sin(13 * s + 2 * seed))[None]
    p[..., 2] += low * (0.022 * np.sin(4 * s + 0.7 * seed) + 0.012 * np.sin(11 * s))[None]
    edge = np.clip((np.abs(s - 0.5) - 0.40) / 0.10, 0, 1)[None] ** 2
    p[..., 2] += edge * 0.014 * np.sin(6 * t[:, None] + seed) * np.minimum(1, 4 * t[:, None])
    return p


def line(r):
    """The line along the wall with the window. New linen hangs there and turns into what was wound about a saint, and under it is what has dripped."""
    k, g = r.k, r.r
    f, v0, long = r.w["west"].f, 12.16, 2.62
    at = r.w["west"].at
    a, b = HOUSE.at(0.56, 2.07, v0), HOUSE.at(0.56, 2.07, v0 + long)
    # Where on the line, how wide, how far down in front and behind, how askew, how often it was dipped (0 to 1), and how many pieces it is drawn in.
    cloths = ((0.070, 0.24, 0.62, 0.02, 0.10, 0.75, (14, 12), (0.0, 1.0), 0.24), (0.150, 0.13, 0.43, 0.58, -0.12, 0.45, (16, 9), (), 0), (0.315, 0.46, 0.56, 0.02, 0.05, 0.30, (13, 15), (0.0, 0.5, 1.0), 0.10),
              (0.440, 0.13, 0.78, 0.30, 0.16, 0.95, (18, 9), (), 0), (0.560, 0.36, 0.45, 0.02, -0.14, 0.60, (13, 15), (0.0, 0.58, 1.0), 0.24), (0.735, 0.27, 0.66, 0.02, 0.20, 0.20, (14, 13), (0.06, 1.0), 0.27), (0.845, 0.20, 0.50, 0.02, -0.10, 0.85, (13, 11), (0.0, 1.0), 0.20))
    pull = lambda t: sum(w * (c + d) * min(t * (1 - q), q * (1 - t)) for q, w, c, d, *_ in cloths)
    most = max(pull(c[0]) for c in cloths)
    sag = lambda t: HOUSE.at(0.80 - 0.27 * (2 * t - 1) ** 6, 2.07 - 0.17 * pull(t) / most, v0 + long * t)
    tube(k.rope_batch, [sag(t) for t in sorted({0.0, 0.02, 1.0, *(round(c[0] + (e - 0.5) * c[1] * (1 - c[8]) / long, 4) for c in cloths for e in (c[7] or (0.5,)))})], 0.0055, HEMP, 5)
    for p, e in ((a, -1), (b, 1)):
        k.pole(HOUSE.at(0.43, 2.085, v0 if e < 0 else v0 + long), p + UP * 0.01, 0.008, IRON, k.iron, 6, 0.7)
        k.pole(p + UP * 0.01, p + UP * 0.04, 0.006, IRON, k.iron, 5, 0.8)
    for j, (t, wide, front, back, askew, dips, fine, held, slack) in enumerate(cloths):
        q = sag(t)
        h = f.on()
        h.o = q + UP * 0.002
        holy = j == 2
        if held:
            them = []
            for e in held:
                d = sag(t + (e - 0.5) * wide * (1 - slack) / long) - q
                them.append((e, float(d @ h.x), float(d @ h.y) - 0.004, float(d @ h.z) + 0.006))
                peg = h.at(them[-1][1], them[-1][2] + 0.004, them[-1][3] - 0.006)
                for side in (-1, 1):  # A cleft stick holds it.
                    k.pole(peg + h.y * 0.020 + h.z * 0.0035 * side, peg - h.y * 0.034 + h.z * 0.0085 * side, 0.0048, WORN * (0.9 + 0.2 * k.r.uniform()), n=5, thin=0.8)
            rows = pegged(700 + j, wide, front, them, slack)
        else:
            for side in (-1, 1):
                k.pole(h.y * 0.022 + h.o + h.z * 0.0045 * side, h.o - h.y * 0.032 + h.z * 0.0125 * side, 0.0048, WORN, n=5, thin=0.8)
            rows = drape.over(700 + j, wide, front, back, askew=askew, sag=0.006, edge=0.0065, gather=0.80, rows=34, across=14, bend=0.012, thick=0.007)
        tan = vec(0.63, 0.44, 0.26) * dips + vec(0.95, 0.89, 0.78) * (1 - dips)

        def bath(s, t, j=j, tan=tan, dips=dips):
            # It was wrung out and hung up, and the brown has gone down in it and stands in a line wherever it dried first.
            much = 0.80 + 0.30 * rough(s * 1.7 + j, t * 4, 720 + j) + 0.35 * float(smooth((t - 0.72) / 0.28))
            edge = np.exp(-(((0.5 * rough(s * 1.3 + 2 * j, t * 2.2, 730 + j) + 0.10) / 0.05) ** 2))
            return tan ** (much * 1.15) * (1 - 0.20 * edge * dips) * (1 - 0.14 * (abs(s) > 0.93))

        if not holy:
            fallen(k, k.linen, h, rows, SHEET, wide, front + back, bath, 0.0022, fine, 20.0)
            continue
        # And on one of them there is a face, as if somebody had dried it there.
        p = drape.finer(rows, *fine)
        n, c = p.shape[:2]
        flat = np.array([[((768 + 2 + 156 * e / (c - 1)) / 2048, (2 + 252 * i / (n - 1)) / 1024) for e in range(c)] for i in range(n)])
        surface(k.figure, [[h.at(*e) for e in row] for row in p], f.z, np.ones(3), flat, np.array([[1 + 0.08 * rough(e * 0.4, i * 0.4, 741) for e in range(c)] for i in range(n)]), both=0.0022)
    # The tub he dipped them in, and the end of one that is still there.
    q = place(0.92, 0, 13.42, 20)
    tub(k, q, 0.215, 0.30, vec(0.070, 0.036, 0.016))
    h = q.on(0.0, 0.300, 0.204, turn=0)
    rows = drape.over(751, 0.20, 0.235, 0.10, askew=0.25, sag=0.0, edge=0.010, gather=0.72, rows=20, across=12, bend=0.05, thick=0.012)
    fallen(k, k.linen, h, rows, SHEET * vec(0.50, 0.36, 0.23), 0.20, 0.33, lambda s, t: np.ones(3) * (0.80 + 0.5 * abs(t - 0.3)), 0.003, (13, 7))
    for j, (x, z, e) in enumerate(((0.90, 12.62, 0.022), (0.80, 13.32, 0.045), (1.19, 13.30, 0.065), (1.26, 13.47, 0.030), (0.80, 13.60, 0.055), (0.91, 13.73, 0.022), (0.84, 14.25, 0.042), (1.02, 13.06, 0.020), (1.35, 13.62, 0.018))):
        stain(k, x, z, e * 1.15, vec(0.105, 0.060, 0.032), 40 + j, old=(0.1, 0.5, 0.8, 0.0, 0.6)[j % 5])


def tub(k, f, r, high, full, staves=20):
    """A tub of staves, no two as high, with two that are longer and have holes for a stick."""
    k.oak.kind = 0
    for j in range(staves):
        a, b = 2 * pi * j / staves, 2 * pi * (j + 1) / staves
        ear = j in (0, staves // 2)
        h = high * (1.28 if ear else k.r.uniform(0.985, 1.02))
        k.tint(k.oak, WORN * vec(0.50, 0.52, 0.52), 0.16)
        spot = lambda q, y, s=0.0: f.at((r * (0.90 + 0.10 * y / high) - s) * cos(q), y, (r * (0.90 + 0.10 * y / high) - s) * sin(q))
        e, mid = -0.0004, (a + b) / 2
        out = f.way(cos(mid), 0, sin(mid))
        ways = [f.way(cos(a), 0, sin(a)), f.way(cos(b), 0, sin(b))]
        arc = r * 2 * pi / staves
        k.oak.face([spot(a + e, 0), spot(b - e, 0), spot(b - e, h), spot(a + e, h)], out, [(0, 0), (arc, 0), (arc, -h), (0, -h)], [ways[0], ways[1], ways[1], ways[0]])
        k.oak.face([spot(a + e, high * 0.62, 0.018), spot(b - e, high * 0.62, 0.018), spot(b - e, h, 0.018), spot(a + e, h, 0.018)], -out, [(0, 0), (arc, 0), (arc, -h * 0.4), (0, -h * 0.4)], [-ways[0], -ways[1], -ways[1], -ways[0]], [0.55, 0.55, 0.9, 0.9])
        k.oak.face([spot(a + e, h), spot(b - e, h), spot(b - e, h, 0.018), spot(a + e, h, 0.018)], UP, [(0, 0), (arc, 0), (arc, 0.02), (0, 0.02)])
    k.oak.kind = None
    for y in (0.17, 0.74):
        rr = r * (0.90 + 0.10 * y) + 0.004
        k.tint(k.iron, IRON * 1.8, 0.1)
        k.lathe(k.iron, f, [(rr, high * y - 0.014), (rr + 0.003, high * y + 0.014)], staves)
    pool(k, f, r * 0.94, high * 0.66, full, 24, full * 1.9 + 0.03)
    k.drum(f, r, (0, high))


def pool(k, f, r, y, colour, n=20, scum=None, clear=None):
    """What stands in a vessel: one level face, dark where the side shades it, with a broken line of scum along it. Through what is `clear` one sees the vessel by its
    edge, in that colour, and less and less of it where it is deeper."""
    k.clay.brush = np.asarray(colour, float)
    g = np.random.default_rng(int(r * 1e4))
    for (a, ta), (b, tb) in zip(((1.0, 0.30), (0.94, 0.62), (0.80, 0.92), (0.50, 1.0)), ((0.94, 0.62), (0.80, 0.92), (0.50, 1.0), (0.0, 1.03))):
        for j in range(n):
            c, d = 2 * pi * j / n, 2 * pi * (j + 1) / n
            q = [(a, c, ta), (a, d, ta), (b, d, tb), (b, c, tb)] if b else [(a, c, ta), (a, d, ta), (0.0, 0.0, tb)]
            if clear is None:
                tones = [t * (1 + 0.16 * rough(3 * e * cos(u) + y * 50, 3 * e * sin(u), 44)) for e, u, t in q]
            else:
                see = lambda e: (1.0, 0.90, 0.72, 0.34, 0.16)[(1.0, 0.94, 0.80, 0.50, 0.0).index(e)]
                tones = [(see(e) * np.asarray(clear) / np.asarray(colour) + 1 - see(e)) * (0.66 if e == 1.0 else 1.0) * (1 + 0.20 * rough(2.5 * e * cos(u), 2.5 * e * sin(u), 45)) for e, u, t in q]
            k.clay.face([f.at(r * e * cos(t), y, r * e * sin(t)) for e, t, _ in q], f.y, [(0, 0)] * len(q), tones=tones)
    if scum is not None:
        k.clay.brush = np.asarray(scum, float)
        for _ in range(6):
            a, l, e, w = g.uniform(0, 2 * pi), g.uniform(0.15, 0.7), g.uniform(0.86, 0.955), g.uniform(0.006, 0.018)
            m = 4
            line_ = [(a + l * i / m, e + 0.015 * sin(9 * i + _), w * sin(pi * (i + 0.15) / (m + 0.3))) for i in range(m + 1)]
            for (c, o, h), (d, q, i) in zip(line_, line_[1:]):
                k.clay.face([f.at(r * x * cos(t), y + 0.0008, r * x * sin(t)) for x, t in ((o - h, c), (o + h, c), (q + i, d), (q - i, d))], f.y, [(0, 0)] * 4, tones=[0.7, 0.5, 0.5, 0.7])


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
                m.face([f.at(e[0], e[1] + 0.0004 * way, e[2]) for e in them], f.way(0, way, -side * fold * way * 1.2), [(0.03 + 0.02 * x * side, 0.06 * y) for x, y in uv])


def window(r):
    """The pot with the pip that came up, the shutters, and a curtain that has faded along its folds."""
    k, g = r.k, r.r
    w = r.w["west"]
    _, a, b, lo, hi, _ = next(h for h in w.holes if h[0] == "window")
    f = w.f
    # The sill is broad, and things are set down there.
    pot = f.on((a + b) / 2 + 0.10, lo + 0.004, -0.20, turn=30)
    # It was for cooking until it cracked: round below, black from the fire, with an ear and a piece gone from its rim.
    k.earthen.shift = g.uniform(0, 1, 2)
    them, rows, flat, shade = [(0.055, 0.0), (0.084, 0.018), (0.103, 0.055), (0.104, 0.088), (0.092, 0.118), (0.081, 0.132), (0.086, 0.147), (0.094, 0.156), (0.088, 0.158), (0.078, 0.140), (0.074, 0.120)], [], [], []
    for i, (q, y) in enumerate(them):
        gone = [0.014 * np.exp(-(((j - 15) / 1.3) ** 2)) * max(0.0, (y - 0.125) / 0.033) for j in range(21)]
        rows.append([pot.at(q * (1 + 0.02 * sin(2 * pi * j / 20 * 2 + 1)) * cos(2 * pi * j / 20), y - gone[j], q * sin(2 * pi * j / 20)) for j in range(21)])
        flat.append([(0.6 * j / 20, -0.02 * i) for j in range(21)])
        shade.append([(0.42 + 0.58 * float(smooth((y - 0.02 + 0.022 * rough(j * 0.5, 3.0, 88)) / 0.10))) * (0.6 if i > 8 else 1.0) for j in range(21)])
    surface(k.earthen, rows, None, CLAY * vec(0.72, 0.70, 0.72), np.array(flat), np.array(shade), close=True, spine=[pot.at(0, y, 0) for _, y in them])
    tube(k.earthen, [pot.at(0.088, 0.146, 0), pot.at(0.116, 0.150, 0), pot.at(0.136, 0.125, 0), pot.at(0.130, 0.092, 0), pot.at(0.102, 0.078, 0)], (0.010, 0.009, 0.009, 0.009, 0.012), CLAY * vec(0.64, 0.62, 0.64), 7)
    lump(k, k.hay, pot.on(0, 0.125, 0), [(0.084, 0.0), (0.05, 0.012), (0.0, 0.016)], vec(0.055, 0.036, 0.022), 10, 0.1, 5)
    # The crack in it is held by a wire.
    k.lathe(k.iron, pot.on(0, 0.116, 0), [(0.0930, -0.004), (0.0945, 0.0), (0.0900, 0.004)], 20)
    crack = [pot.at(0.1050 * cos(a), y, 0.1050 * sin(a)) for a, y in ((4.55, 0.098), (4.62, 0.080), (4.50, 0.066), (4.58, 0.050))]
    tube(k.clay, crack, 0.0012, SOOT, 3, ends=False)
    stem = [pot.at(0.004 * sin(4 * t), 0.13 + 0.25 * t, 0.006 * sin(3 * t + 1)) for t in np.linspace(0, 1, 6)]
    tube(k.clay, stem, np.linspace(0.0042, 0.0018, 6), vec(0.16, 0.15, 0.06), 5)
    k.pole(pot.at(0.012, 0.12, 0.004), pot.at(0.018, 0.40, 0.010), 0.003, WORN, k.oak, 4, 0.9)
    for j in range(13):
        t = 0.24 + 0.76 * (j + 1) / 13
        p = pot.on(0.004 * sin(4 * t), 0.13 + 0.25 * t, 0.006 * sin(3 * t + 1), turn=j * 137.5, pitch=0, roll=g.uniform(14, 38) * (1 - 0.3 * t) + 20 * (j > 10))
        leafy(k, p.on(0.006, 0, 0), g.uniform(0.060, 0.092) * (1 - 0.40 * max(0, t - 0.6) / 0.4), g.uniform(0.030, 0.040), vec(0.052, 0.118, 0.026) * (1 + 0.9 * max(0.0, t - 0.75)), 0.35, m=k.clay)
    # Knuckles and teeth on a rag, to whiten in the sun: a pig's.
    q = f.on(a + 0.20, lo + 0.005, -0.195, turn=-9)
    rag = [[q.at(x + 0.008 * rough(z * 9, 2, 761), 0.0012 + 0.0035 * abs(rough(x * 12, z * 12, 762)), z + 0.010 * rough(x * 9, 3, 763)) for x in np.linspace(-0.125, 0.125, 7)] for z in np.linspace(-0.115, 0.115, 6)]
    surface(k.linen, rag, UP, SHEET * vec(0.82, 0.72, 0.56), grid(np.linspace(0, 0.23, 6), np.linspace(0, 0.25, 7)), both=0.0015)
    for i, (x, z, l, turn) in enumerate(((-0.088, -0.072, 0.040, 84), (-0.050, -0.066, 0.036, 101), (-0.012, -0.070, 0.042, 92), (0.030, -0.060, 0.034, 78), (0.074, -0.070, 0.039, 95), (-0.080, 0.000, 0.030, 70), (-0.040, 0.004, 0.027, 112), (0.004, -0.004, 0.030, 88), (0.066, 0.016, 0.028, 20))):
        bone(k, q.on(x, 0.010, z, turn=turn), l, 0.0052)
    for i in range(7):
        lump(k, k.clay, q.on(-0.080 + 0.024 * i + g.uniform(-0.004, 0.004), 0.004, 0.066 + g.uniform(-0.010, 0.010), turn=g.uniform(0, 360), roll=80), [(0.0032, 0.0), (0.0048, 0.006), (0.0044, 0.011), (0.0, 0.013)], BONE * vec(1.15, 1.05, 0.85) * g.uniform(0.75, 1.05), 5, 0.2, 770 + i)
    # A candle end.
    stub(k, f.on(a + 0.395, lo + 0.003, -0.11), 0.019, 0.026)
    boards(k, f, (a - 0.045, b + 0.045), (-0.40, 0.030), lo + 0.0032, BOARDS * 0.9, [(a + 0.20, -0.195, 0.120, 0.110, 0.0, -9), ((a + b) / 2 + 0.10, -0.20, 0, 0, 0.070, 0), (a + 0.395, -0.11, 0, 0, 0.045, 0)])
    # Behind them, in the chink, it is dark.
    for x in (a - 0.125, b + 0.125):
        k.clay.brush = TIMBER * 0.30
        k.clay.face([f.at(x - 0.035, lo - 0.05, 0.006), f.at(x + 0.035, lo - 0.05, 0.006), f.at(x + 0.035, hi + 0.10, 0.006), f.at(x - 0.035, hi + 0.10, 0.006)], f.z, [(0, 0)] * 4)
    # The shutters stand back against the wall.
    wide, k.oak.kind = (b - a) / 2 + 0.01, 0
    for side, hinge in ((-1, a - 0.10), (1, b + 0.10)):
        h = f.on(hinge, 0, 0.075, turn=-side * 7.0)
        y0, y1 = lo - 0.03, hi + 0.01
        far = side * wide
        if hinge + far > w.long - 0.1 or hinge + far < 0.1:
            far = side * min(wide, (w.long - 0.12 - hinge) if side > 0 else hinge - 0.12)
        n = 3
        for j in range(n):
            p, q = sorted((far * j / n, far * (j + 1) / n))
            e = -0.008 if j == 1 else 0.002  # The middle one lies behind the edges of the others.
            k.block(h, (p + e, q - e), (y0 - g.uniform(0, 0.006), y1 + g.uniform(0, 0.006)), (0.0, 0.0185 if j == 1 else 0.022), WORN * vec(0.92, 0.98, 1.10) * (0.95, 0.78, 1.05)[j] * (0.92 if side > 0 else 1.06), 0.004, m=k.oak, spread=0.10, worn=0.2)
        for y in (y0 + 0.16, y1 - 0.16):
            k.beam(h.at(far * 0.03, y, 0.030), h.at(far * 0.96, y, 0.030), 0.085, 0.018, WORN * 0.80, up=h.z, chip=0.004, cut=0.2)
            k.beam(h.at(-far * 0.14, y, 0.042), h.at(far * 0.62, y, 0.042), 0.028, 0.005, IRON, up=h.z, m=k.iron, chip=0, cut=0.12)
            pin = -far * 0.15
            k.pole(h.at(pin, y - 0.034, 0.041), h.at(pin, y + 0.030, 0.041), 0.0085, IRON * 1.2, k.iron, 7, 1.0)
            k.pole(h.at(pin, y - 0.026, 0.041), h.at(pin - far * 0.05, y - 0.026, -0.060), 0.0075, IRON, k.iron, 6, 1.0)
            for s in (0.12, 0.34, 0.56):
                k.lathe(k.iron, h.on(far * s, y, 0.044, pitch=90), [(0.008, 0.0), (0.005, 0.005), (0.0, 0.006)], 6)
    k.oak.kind = None
    # The curtain on its rod, pushed aside, short, and with a hem that has been let down.
    rod = hi + 0.17
    z = 0.172
    k.pole(f.at(a - 0.26, rod, z), f.at(b + 0.22, rod + 0.008, z), 0.010, WORN * 0.8, n=7, thin=0.9)
    for x in (a - 0.24, b + 0.15):
        k.beam(f.at(x, rod - 0.005, 0.04), f.at(x, rod - 0.005, z + 0.01), 0.022, 0.03, DARK, chip=0.003)
    curtain(k, f, (a - 0.215, a + 0.020), rod, 0.86, z, vec(0.50, 0.41, 0.265), 41)


def curtain(k, f, x, top, foot, z, colour, seed):
    """Thin linen on loops, pushed aside. No two of its folds are alike, for it has hung here for years and nobody has laid it in order."""
    rng = np.random.default_rng(seed)
    wide, long, rows, cols, rings = 0.98, top - foot, 30, 56, 8
    s, t = np.linspace(0, 1, cols), np.linspace(0, 1, rows)
    flat = np.stack(np.broadcast_arrays(wide * s[None], -long * (1 + 0.016 * np.sin(4 * s[None] + 1)) * t[:, None]), -1).astype(float)
    at = np.cumsum(rng.uniform(0.35, 1.7, rings))
    at = (at - at[0]) / (at[-1] - at[0])
    ring = np.round(np.linspace(0, cols - 1, rings)).astype(int)
    start = np.zeros((rows, cols, 3))
    start[..., 0] = (x[0] + (x[1] - x[0]) * np.interp(s, ring / (cols - 1), at))[None]
    # Between two rings it goes out into the room, or in towards the wall.
    way = np.zeros(cols)
    for j, (a, b) in enumerate(zip(ring, ring[1:])):
        e = np.linspace(0, 1, b - a + 1)
        way[a:b + 1] = (1 if j % 2 else -0.8) * 0.052 * np.sin(pi * e) * rng.uniform(0.8, 1.1)
    start[..., 1] = -long * t[:, None] - 0.018 * np.abs(way[None]) / 0.05 * (1 - t[:, None])
    start[..., 2] = z + way[None] * (0.55 + 0.45 * t[:, None])
    pins = np.zeros((rows, cols), bool)
    pins[0, ring] = True

    def bounds(p):
        touch = p[:, 2] < 0.136
        p[:, 2] = np.maximum(p[:, 2], 0.136)
        return p, touch

    p = drape.finer(settled(flat, start, pins, bounds, bend=0.05, thick=0.014, steps=300), 11, 36)
    h = p[..., 2]
    soft = h.copy()
    for _ in range(3):
        soft = (np.roll(soft, 1, 1) + soft + np.roll(soft, -1, 1)) / 3
    lie = 1 + np.clip((h - soft) * 16, -0.30, 0.14)
    lie = lie * (1.04 - 0.10 * np.linspace(0, 1, 11)[:, None])
    k.linen.shift = rng.uniform(0, 1, 2)
    surface(k.linen, [[f.at(q[0], top - 0.008 + q[1], q[2]) for q in row] for row in p], f.z, lambda i, j: colour if i < 9 else colour * vec(0.90, 0.85, 0.77), grid(np.linspace(0, long, 11), np.linspace(0, wide, 36)), lie, both=0.0012)
    for j in ring:
        q = f.at(start[0, j, 0], top, z)
        them = [q + UP * 0.016 * cos(a) + f.z * 0.016 * sin(a) for a in np.linspace(0, 2 * pi, 7)]
        for a, b in zip(them, them[1:]):
            k.pole(a, b, 0.0022, IRON * 2, k.iron, 3, 1.0, ends=False)


# --- The table -----------------------------------------------------------------------------------------------------
def stub(k, f, r, high, lit=False, dish=True):
    """A candle that has burned down and run over in its dish of iron. Gives where its wick is."""
    if dish:
        turned(k, k.clay, f, [(0.030, 0.0), (0.058, 0.006), (0.064, 0.016), (0.060, 0.017), (0.050, 0.008), (0.0, 0.006)], vec(0.050, 0.045, 0.040), 18)
        ring = [f.at(0.060 + 0.020 * (1 - cos(a)), 0.012 + 0.016 * sin(a), 0.0) for a in np.linspace(-0.6, 2 * pi - 1.4, 9)]
        tube(k.clay, ring, 0.0035, vec(0.050, 0.045, 0.040), 5)
    wax = vec(0.74, 0.62, 0.40)
    g = f.on(0, 0.006, 0)
    lump(k, k.wax, g, [(r * 1.9, 0.0), (r * 1.5, 0.006), (r * 1.08, 0.014), (r * 1.04, high * 0.93), (r * 0.86, high), (r * 0.55, high - 0.005), (0.0, high - 0.007)], wax, 15, 0.14, int(high * 1000), tone=lambda t: 0.88 + 0.16 * t)
    for _ in range(3):
        a = k.r.uniform(0, 2 * pi)
        k.pole(g.at(r * 0.98 * cos(a), high * 0.97, r * 0.98 * sin(a)), g.at(r * 1.12 * cos(a), high * k.r.uniform(0.25, 0.6), r * 1.12 * sin(a)), 0.0035, wax, k.wax, 5, 1.5)
    k.pole(g.at(0, high - 0.010, 0), g.at(0.002, high + 0.012, 0), 0.0016, SOOT, k.clay, 4, 1.0)
    return g.on(0, high + 0.006, 0)


def bundle(k, f, r, colour, tie, seed, m=None, n=22):
    """A little bag tied at its neck, with the corners of the cloth standing up."""
    m = m or k.linen
    lump(k, m, f, [(0.0, 0.0), (r * 0.86, 0.002), (r * 1.06, r * 0.30), (r * 1.05, r * 0.66), (r * 0.84, r * 1.00), (r * 0.50, r * 1.24), (r * 0.27, r * 1.36), (r * 0.25, r * 1.43), (r * 0.33, r * 1.54), (r * 0.42, r * 1.68), (r * 0.30, r * 1.74), (r * 0.12, r * 1.66), (0.0, r * 1.64)][::1 if n > 10 else 2], colour, n if n < 10 else 28, 0.17, seed, 1.9)
    k.pole(f.at(0, r * 1.35, 0), f.at(0, r * 1.44, 0), r * 0.29, tie, k.rope_batch, 8, 1.0, ends=False)


def bone(k, f, long, r, tint=1.0):
    """A bone that lies along X, thick at its ends."""
    c = BONE * vec(1.08, 1.0, 0.86) * tint * k.r.uniform(0.85, 1.08)
    e = long / 2
    tube(k.clay, [f.at(x * e, 0.10 * r * sin(3 * x), 0.18 * r * cos(2.4 * x)) for x in (-1.0, -0.86, -0.58, 0.55, 0.84, 1.0)], np.array((0.85, 1.35, 0.78, 0.74, 1.22, 0.72)) * r, c, 5, 0.86)


def badge(k, f, kind, size, tint=1.0, stub_=False):
    """A badge of tin and lead as pilgrims wear: a crown of reeds, a leaf in flames, a shell or a hand, cast flat with what is drawn on it standing up. It lies in X and Z."""
    if kind == 0:  # A crown, with its prongs bent.
        rim = [(-0.80, -0.55), (0.80, -0.55), (0.92, 0.50), (0.52, 0.02), (0.30, 0.86), (0.04, 0.12), (-0.24, 0.92), (-0.48, 0.05), (-0.95, 0.42)]
    elif kind == 1:  # A leaf.
        rim = [(0.0, 1.05), (0.30, 0.62), (0.56, 0.52), (0.44, 0.16), (0.64, -0.06), (0.36, -0.34), (0.30, -0.66), (0.05, -0.74), (0.05, -1.05), (-0.05, -1.05), (-0.05, -0.74), (-0.34, -0.60), (-0.38, -0.28), (-0.62, 0.0), (-0.44, 0.22), (-0.52, 0.56), (-0.26, 0.64)]
    elif kind == 2:  # A round one.
        rim = [(cos(a) * (1 + 0.05 * sin(3 * a)), sin(a)) for a in np.linspace(0, 2 * pi, 12)[:-1]]
    else:  # A hand.
        rim = [(0.30, -1.0), (0.36, -0.20), (0.66, 0.16), (0.55, 0.32), (0.34, 0.12), (0.32, 0.86), (0.16, 0.88), (0.12, 0.30), (0.08, 1.04), (-0.09, 1.04), (-0.10, 0.30), (-0.16, 0.90), (-0.31, 0.86), (-0.34, -0.20), (-0.30, -1.0)]
    c = TIN * tint * k.r.uniform(0.70, 1.15)
    if kind != 2:  # What is drawn on it: stones in a crown, the ribs of a leaf, the lines between the fingers. And where the tin ran in, a stub is left.
        lines = {0: [((-0.62, -0.34), (0.66, -0.34)), ((-0.28, 0.02), (-0.24, 0.55)), ((0.30, 0.02), (0.29, 0.52))], 1: [((0.0, -0.8), (0.0, 0.75)), ((0.0, 0.0), (0.34, 0.28)), ((0.0, -0.1), (-0.34, 0.16)), ((0.0, -0.4), (0.24, -0.22))],
                 3: [((-0.22, -0.72), (0.24, -0.70)), ((0.0, -0.1), (0.0, 0.3)), ((-0.18, -0.52), (0.20, -0.50))]}[kind]
        for a, b in lines:
            a, b = vec(a[0], 0, a[1]) * size, vec(b[0], 0, b[1]) * size
            side = unit(np.cross(b - a, UP)) * size * 0.055
            k.clay.brush = c * 1.45
            k.clay.face([f.at(*(q + vec(0, 0.0043, 0))) for q in (a - side, a + side, b + side, b - side)], f.y, [(0, 0)] * 4)
    if stub_ and k.r.random() < 0.5:
        k.pole(f.at(0.1 * size, 0.0018, -0.6 * size), f.at(0.22 * size, 0.0018, -1.5 * size), 0.0022, c * 0.8, k.clay, 4, 0.7)
    mid = f.at(0, 0.0030, 0)
    q = [(f.at(x * size, 0.0004, y * size), f.at(x * size * 0.84, 0.0040, y * size * 0.84)) for x, y in rim]
    for (a, a_), (b, b_) in zip(q, q[1:] + q[:1]):
        out = unit((a + b) / 2 - f.o)
        k.clay.brush = c * (0.78 + 0.62 * float(out @ unit(f.x * 0.5 + f.z * 0.9)))
        k.clay.face([a, b, b_, a_], unit(out + f.y), [(0, 0)] * 4)
        k.clay.brush = c * (0.86 + 0.16 * float(unit((a_ + b_) / 2 - f.o) @ f.x))
        k.clay.face([a_, b_, mid], f.y, [(0, 0)] * 3)
    for s, t in ((0.72, 0.56), (0.34, 0.04)) if kind == 2 else ():  # Lines that stand up in it.
        ring = [(f.at(s * size * cos(a), 0.0050, s * size * sin(a)), f.at(t * size * cos(a), 0.0044, t * size * sin(a))) for a in np.linspace(0, 2 * pi, 7)]
        for (a, a_), (b, b_) in zip(ring, ring[1:]):
            k.clay.brush = c * 1.55
            k.clay.face([a, b, b_, a_], f.y, [(0, 0)] * 4)


def gilt(a, y):
    """Where in the strip with the gold a place is: so far round, from 0 to 1, and so high, in metres."""
    return (768 + 160 + 3 + 90 * (a if a <= 1 else 2 - a)) / 2048, (2 + 252 * (1 - min(y, 0.42) / 0.42)) / 1024


def saint(k, f):
    """The arm of a saint: limewood, gilded on red bole, and made last winter. Its sleeve falls in folds, there is an opening in it with a bone behind, and two fingers are
    raised. The gold has gone where one takes hold of it, and the tip of the one finger is broken off, and white."""
    m = k.figure

    def skin(rows, y0, tone=None, n=None):
        """Rings of places (x, y, z), closed. The gold goes round it there and back, so that it meets itself."""
        n = len(rows[0]) - 1
        round__ = min(1.0, float(np.mean([sum(np.linalg.norm(np.subtract(a, b)) for a, b in zip(row, row[1:])) for row in rows])) / 0.40)
        flat = np.array([[gilt((2 * j / n if 2 * j <= n else 2 - 2 * j / n) * round__, y) for j in range(n + 1)] for y in y0])
        surface(m, [[f.at(*q) for q in row] for row in rows], None, np.ones(3), flat, np.ones((len(rows), n + 1)) if tone is None else np.array(tone), close=True, spine=[f.at(*np.mean(row[:-1], 0)) for row in rows])

    round_ = lambda a, b, y, n, x=0.0, z=0.0, square=1.0: [(x + a * np.sign(cos(t)) * abs(cos(t)) ** square, y, z + b * np.sign(sin(t)) * abs(sin(t)) ** square) for t in np.linspace(0, 2 * pi, n + 1)]
    foot = ((0.072, 0.0), (0.076, 0.005), (0.076, 0.017), (0.068, 0.024), (0.064, 0.031), (0.067, 0.037), (0.060, 0.041))
    skin([round_(a, a * 0.84, y, 32) for a, y in foot], [y for _, y in foot], [[0.9 if i in (3, 4) else 1.1] * 33 for i in range(7)])
    # The sleeve: wide below, and in folds that hang from the wrist.
    ys = (0.036, 0.046, 0.062, 0.085, 0.104, 0.124, 0.144, 0.162, 0.177, 0.188, 0.190, 0.204, 0.206, 0.196)
    wide = (0.0600, 0.0612, 0.0602, 0.0568, 0.0536, 0.0500, 0.0464, 0.0430, 0.0405, 0.0395, 0.0435, 0.0435, 0.0390, 0.0200)
    rows, tone = [], []
    for i, (y, q) in enumerate(zip(ys, wide)):
        fold = 0.10 * float(smooth((0.186 - y) / 0.03)) * (0.6 + 0.4 * (0.18 - min(y, 0.18)) / 0.18)
        wave = [sin(7 * t + 2.5 * y / 0.2 + 1.2 * sin(2 * t)) for t in np.linspace(0, 2 * pi, 43)]
        rows.append([(a * (1 + fold * w), y, b * (1 + fold * w)) for (a, _, b), w in zip(round_(q, q * 0.80, y, 42), wave)])
        tone.append([0.30 if i == 13 else (1.0 + 0.24 * w * (y < 0.17)) for w in wave])
    skin(rows, ys, tone)
    # The opening, with its frame, and what one is to kneel for.
    ring = lambda q, z: [f.at(0.012 * q * cos(a), 0.110 + 0.028 * q * sin(a), z) for a in np.linspace(0, 2 * pi, 13)]
    k.clay.brush = SOOT * 0.5
    k.clay.face(ring(1.0, 0.0490)[:-1], f.z, [(0, 0)] * 12)
    tube(k.clay, ring(1.10, 0.0495), 0.0034, vec(0.255, 0.165, 0.060), 5, ends=False)
    bone(k, f.on(0.001, 0.109, 0.0505, roll=86), 0.042, 0.0038, 0.8)
    # The hand: thin at the wrist, broad over the knuckles, and flat.
    them = ((0.196, 0.0190, 0.0150, 0.0), (0.216, 0.0178, 0.0138, 0.0), (0.232, 0.0192, 0.0140, 0.0), (0.250, 0.0262, 0.0148, 0.0015), (0.272, 0.0312, 0.0150, 0.0025), (0.292, 0.0325, 0.0138, 0.0020), (0.304, 0.0315, 0.0120, 0.0010), (0.310, 0.0270, 0.0085, 0.0))
    skin([round_(a, b, y, 22, x, square=0.82) for y, a, b, x in them], [q[0] for q in them], [[0.72 if i == 0 else 0.90 if i == 1 else 1.0 + 0.14 * sin(2 * pi * j / 22) for j in range(23)] for i in range(8)])

    def finger(path, r, cut_=False):
        path = np.array(path, float)
        if len(path) < 9:  # Bent in a round, and not at corners.
            at, much = np.arange(len(path), dtype=float), np.linspace(0, len(path) - 1, 2 * len(path) - 1)
            soft = np.stack([np.interp(much, at, path[:, e]) for e in range(3)], 1)
            soft[1:-1] = (soft[:-2] + 2 * soft[1:-1] + soft[2:]) / 4
            path, r = soft, np.interp(much, at, r)
        rows = []
        for i, q in enumerate(path):
            d = unit(path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)])
            x = unit(vec(1, 0, 0) - d * d[0])
            y = np.cross(d, x)
            rows.append([tuple(q + (x * cos(t) + y * sin(t)) * r[i]) for t in np.linspace(0, 2 * pi, 11)])
        skin(rows, [0.24 + 1.2 * i * 0.013 + 9 * r[0] * path[0][0] for i in range(len(path))], [[0.74 if i == 0 else 1.0] * 11 for i in range(len(path))])
        if cut_:
            k.clay.brush = vec(0.44, 0.335, 0.20)
            k.clay.face([f.at(q[0], q[1] + 0.0022 * sin(2.3 * j), q[2]) for j, q in enumerate(rows[-1][:-1])], f.y, [(0, 0)] * 10)

    finger([(-0.0205, 0.298, 0.0), (-0.0240, 0.318, 0.001), (-0.0262, 0.332, 0.0015), (-0.0268, 0.338, 0.0015), (-0.0280, 0.354, 0.003), (-0.0284, 0.360, 0.0035), (-0.0288, 0.374, 0.006), (-0.0288, 0.3785, 0.0068), (-0.0288, 0.3800, 0.0071)], (0.0084, 0.0076, 0.0078, 0.0080, 0.0068, 0.0070, 0.0058, 0.0038, 0.0003))
    finger([(-0.0030, 0.300, 0.0), (-0.0030, 0.322, 0.001), (-0.0028, 0.340, 0.001), (-0.0026, 0.346, 0.001), (-0.0020, 0.364, 0.003), (-0.0019, 0.369, 0.0035)], (0.0088, 0.0080, 0.0083, 0.0085, 0.0073, 0.0070), True)
    for x in (0.0140, 0.0268):  # Two that are bent into the palm.
        finger([(x, 0.296, 0.001), (x, 0.312, 0.004), (x, 0.319, 0.012), (x - 0.001, 0.313, 0.0205), (x - 0.002, 0.300, 0.0225), (x - 0.003, 0.287, 0.0195), (x - 0.003, 0.283, 0.0175)], (0.0080, 0.0079, 0.0080, 0.0076, 0.0068, 0.0055, 0.0003))
    finger([(0.0230, 0.246, 0.003), (0.0315, 0.258, 0.012), (0.0300, 0.272, 0.022), (0.0205, 0.283, 0.0285), (0.0110, 0.288, 0.0300), (0.0070, 0.2895, 0.0300)], (0.0096, 0.0090, 0.0080, 0.0074, 0.0050, 0.0003))


def table(r):
    """What the seller of relics left on the table: the arm, what he cast and carved with, and his supper."""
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
    things = [(0.235, 0.195, 0, 0, 0.054, 0), (0.500, 0.118, 0, 0, 0.074, 0), (0.300, 0.515, 0.046, 0.034, 0.0, 24), (0.115, 0.40, 0, 0, 0.040, 0), (0.055, 0.285, 0, 0, 0.034, 0), (0.66, 0.285, 0, 0, 0.040, 0), (0.985, 0.36, 0, 0, 0.041, 0),
              (1.145, 0.245, 0.030, 0.0, 0.045, 35), (0.863, 0.279, 0.022, 0.0, 0.020, -62), (0.905, 0.49, 0.045, 0.0, 0.012, 68), (1.155, 0.47, 0, 0, 0.054, 0), (0.630, 0.470, 0.150, 0.085, 0.0, 7), (0.300, 0.338, 0.10, 0.0, 0.010, 12)]
    for j, (a, b) in enumerate(planks):
        top_ = top - 0.002 * (j == 1) + 0.0016
        boards(k, f, (-0.012 * j + 0.004, long + 0.014 * (1 - j) - 0.004), (a + 0.005, b - 0.005), top_, WORN * (1.02, 0.90, 1.10)[j], things)
    # The arm, a little turned away, and as tall as the jug and half as much again.
    saint(k, on(0.500, 0.118, -16))
    # His mould is two pieces of soapstone. The one lies open, with a leaf cut into it and the way for the tin.
    stone_ = vec(0.190, 0.165, 0.125)
    q = on(0.300, 0.515, 24)
    k.block(q, (-0.052, 0.052), (0.0, 0.023), (-0.040, 0.040), stone_, 0.004, m=k.earthen, spread=0.03, worn=0)
    for x, kind in ((-0.024, 1), (0.024, 0)):
        rim = [(0.0, 0.022), (0.010, 0.012), (0.008, 0.002), (0.013, -0.004), (0.006, -0.016), (0.0, -0.019), (-0.006, -0.016), (-0.013, -0.004), (-0.008, 0.002), (-0.010, 0.012)] if kind else [(0.0185 * cos(a) * (1 if i % 2 else 0.70), 0.0185 * sin(a) * (1 if i % 2 else 0.70)) for i, a in enumerate(np.linspace(0, 2 * pi, 15)[:-1])]
        for off, much, tone in ((0.0016, 1.0, 0.22), (0.0021, 0.62, 0.50), (0.0025, 0.26, 0.20)):
            k.clay.brush = stone_ * tone
            k.clay.face([q.at(x + a * much, 0.023 + off, b * much + 0.004) for a, b in rim], UP, [(0, 0)] * len(rim))
        k.clay.brush = stone_ * 0.22
        k.clay.face([q.at(x - 0.0026, 0.0246, -0.013), q.at(x - 0.0080, 0.0246, -0.0385), q.at(x + 0.0080, 0.0246, -0.0385), q.at(x + 0.0026, 0.0246, -0.013)], UP, [(0, 0)] * 4)
    k.block(on(0.392, 0.560, 62).on(0.0, 0.016, 0.0, roll=17), (-0.052, 0.052), (0.0, 0.022), (-0.040, 0.040), stone_ * 1.10, 0.004, m=k.earthen, spread=0.03, worn=0)
    # The ladle, with a skin of tin that went hard in it.
    q = on(0.520, 0.375, 198)
    turned(k, k.iron, q, [(0.012, 0.0), (0.026, 0.006), (0.034, 0.020), (0.036, 0.026), (0.032, 0.026), (0.024, 0.012), (0.0, 0.010)], IRON * 1.3, 16)
    k.lathe(k.clay, q.on(0, 0.0125, 0), [(0.0245, 0.0), (0.012, 0.0006), (0.0, 0.0002)], 12) if k.tint(k.clay, TIN * 0.9, 0.0) is None else None
    tube(k.iron, [q.at(0.034, 0.024, 0), q.at(0.060, 0.032, 0.001), q.at(0.110, 0.026, 0.003), q.at(0.165, 0.012, 0.004), q.at(0.178, 0.006, 0.004)], (0.0042, 0.0036, 0.0036, 0.0046, 0.0040), IRON * 1.2, 5, 0.55)
    # What he had cast lies on a rag, counted in rows, and one is not as the others.
    q = on(0.630, 0.470, 7)
    rag = [[q.at(x + 0.006 * rough(z * 9, 2, 811), 0.0052 + 0.0040 * max(0.0, rough(x * 14, z * 14, 812)) * (max(abs(x) / 0.155, abs(z) / 0.09) > 0.7), z + 0.007 * rough(x * 9, 3, 813)) for x in np.linspace(-0.155, 0.155, 9)] for z in np.linspace(-0.088, 0.088, 6)]
    surface(k.wool, rag, UP, vec(0.080, 0.070, 0.055), grid(np.linspace(0, 0.18, 6), np.linspace(0, 0.31, 9)), both=0.002)
    for j in range(13):
        if j in (4, 10):
            continue
        x, z = -0.122 + 0.060 * (j % 5) + 0.022 * (j // 5) + g.uniform(-0.005, 0.005), -0.050 + 0.049 * (j // 5) + g.uniform(-0.004, 0.004)
        badge(k, q.on(x, 0.0066, z, turn=g.normal(180, 14)), (0, 1, 2, 3, 1, 0, 2, 1, 0, 3, 2, 1, 0)[j], g.uniform(0.0165, 0.0200), stub_=True)
    # Under his knife there are chips of bone, and a knuckle that is half a saint's.
    for _ in range(26):
        x, z, e, a = 0.800 + g.normal(0, 0.045), 0.560 - abs(g.normal(0, 0.030)), g.uniform(0.003, 0.010), g.uniform(0, pi)
        k.tint(k.clay, BONE * vec(1.1, 1.0, 0.85), 0.2)
        c, d = vec(cos(a), 0.15 * g.normal(), sin(a)) * e, vec(-sin(a), 0, cos(a)) * 0.0016
        o = on(x, z).at(0, 0.0022, 0)
        k.clay.face([o - c - d, o - c + d, o + c + d * 0.4, o + c - d * 0.4], UP, [(0, 0)] * 4)
    bone(k, on(0.795, 0.520, 30, 0.007), 0.052, 0.0068)
    bone(k, on(0.742, 0.560, 100, 0.006), 0.040, 0.0058)
    for x, z, e in ((0.452, 0.392, 0.0085), (0.474, 0.404, 0.0046), (0.497, 0.382, 0.0032), (0.385, 0.455, 0.0060), (0.560, 0.345, 0.0040), (0.436, 0.418, 0.0028)):  # Tin that ran beside the mould.
        k.tint(k.clay, TIN * 1.1, 0.1)
        k.lathe(k.clay, on(x, z, 70 * x), [(e, 0.002), (e * 0.8, 0.0034), (0.0, 0.0042)], 8)
    for _ in range(34):  # Bone meal.
        a, e = g.uniform(0, 2 * pi), 0.058 + abs(g.normal(0, 0.026))
        x, z, q = 0.235 + e * cos(a), 0.195 + e * sin(a), g.uniform(0.0012, 0.0036)
        k.tint(k.clay, BONE * 0.95, 0.1)
        k.clay.face([on(x, z).at(q * cos(t), 0.0024, q * sin(t)) for t in (0.3, 1.6, 2.9, 4.4)], UP, [(0, 0)] * 4)
    # The mortar, with what was ground in it last.
    q = on(0.235, 0.195)
    stone = vec(0.265, 0.225, 0.165)
    lump(k, k.earthen, q, [(0.052, 0.0), (0.056, 0.010), (0.050, 0.022), (0.070, 0.070), (0.078, 0.108), (0.070, 0.112), (0.060, 0.085), (0.040, 0.050), (0.0, 0.040)], stone, 28, 0.03, 61)
    lump(k, k.hay, q.on(0, 0.052, 0), [(0.045, 0.0), (0.025, 0.010), (0.0, 0.013)], BONE * 0.95, 10, 0.2, 62)
    k.pole(q.at(-0.010, 0.058, 0.006), q.at(0.085, 0.172, -0.030), 0.011, WORN * 1.1, n=8, thin=1.25)
    # Two bags: earth from a holy place, and hair.
    bundle(k, on(0.115, 0.40, 30), 0.050, vec(0.215, 0.060, 0.040), HEMP, 65, k.wool)
    bundle(k, on(0.055, 0.285, 70), 0.042, CANVAS * 1.15, HEMP, 66, k.sacking)
    # Supper: a bowl with its spoon, the heel of a loaf, a rind of cheese and a mug that lies on its side.
    q = on(0.985, 0.36, 20)
    glaze = vec(0.27, 0.125, 0.050)
    turned(k, k.earthen, q, [(0.040, 0.0), (0.044, 0.008), (0.078, 0.034), (0.096, 0.062), (0.100, 0.066), (0.093, 0.066), (0.074, 0.038), (0.030, 0.018), (0.0, 0.015)], glaze, 27)
    lump(k, k.hay, q.on(0, 0.016, 0), [(0.050, 0.004), (0.034, 0.008), (0.0, 0.007)], vec(0.20, 0.12, 0.045), 11, 0.5, 68)
    spoon(k, q.on(0.016, 0.052, 0.0, turn=-35, roll=-22), 0.19)
    loaf(k, on(1.14, 0.22, 35))
    wedge(k, on(0.818, 0.262, -62), 0.082, 0.040, 0.95)
    for _ in range(16):
        x, z, s = 1.02 + g.normal(0, 0.09), 0.25 + g.normal(0, 0.07), g.uniform(0.0016, 0.0042)
        if abs(x - 0.985) > 0.11 or abs(z - 0.36) > 0.11:
            k.tint(k.clay, vec(0.42, 0.27, 0.12), 0.3)
            k.lathe(k.clay, on(x, z, g.uniform(0, 90)), [(s, 0), (s * 0.8, s * 1.1), (0, s * 1.4)], 4)
    mug(k, on(0.905, 0.500, 68, 0.0405).on(0, 0, 0, roll=90), 0.040, 0.105, vec(0.20, 0.155, 0.085))
    jug(k, on(1.155, 0.47, 200), 0.076, 0.225, vec(0.215, 0.100, 0.045), 32)
    wick = stub(k, on(0.66, 0.285, 140), 0.017, 0.060)
    flame(r.evening, wick, 340_000)
    knife(k, on(0.300, 0.338, 12))
    # Beneath: a basket with fleece, and a stool that was pushed back.
    basket(k, place(1.62, 0, 10.93, 15), 0.20, 0.22)
    q = place(1.62, 0.145, 10.93, 15)
    folded(k, k.linen, q.on(-0.012, 0.0, -0.010, turn=6), 0.235, 0.225, 0.052, SHEET * 0.85, 120, 2)
    folded(k, k.linen, q.on(0.016, 0.052, 0.004, turn=-13, roll=3), 0.220, 0.190, 0.044, CANVAS * 1.35, 121, 2)
    folded(k, k.linen, q.on(-0.008, 0.100, 0.012, turn=21, pitch=-5), 0.200, 0.165, 0.034, SHEET * 0.98, 122, 2)


def mug(k, f, r, high, colour):
    turned(k, k.earthen, f, [(r * 0.80, 0.0), (r * 0.98, high * 0.14), (r, high * 0.5), (r * 0.88, high * 0.86), (r * 0.95, high), (r * 0.85, high), (r * 0.78, high * 0.84), (r * 0.86, high * 0.45), (r * 0.7, high * 0.1), (0, high * 0.08)], colour, 22)
    tube(k.earthen, [f.at(r * (0.90 + 0.72 * cos(a) * (abs(a) < 1.58)), high * (0.52 + 0.27 * sin(a)), 0) for a in np.linspace(-pi / 2, pi / 2, 12)], r * 0.15, colour * 0.95, 6, ends=False)


def jug(k, f, r, high, colour, n=20):
    """A jug with a belly, a lip that somebody has knocked a piece off, and glaze that stopped half way down."""
    low = [(0.0, 0.002), (r * 0.62, 0.0), (r * 0.66, high * 0.03), (r * 0.88, high * 0.18), (r * 0.968, high * 0.28), (r, high * 0.38)]
    up = [(r, high * 0.38), (r * 0.990, high * 0.47), (r * 0.935, high * 0.56), (r * 0.83, high * 0.655), (r * 0.69, high * 0.745), (r * 0.575, high * 0.82), (r * 0.552, high * 0.87), (r * 0.60, high * 0.95), (r * 0.68, high), (r * 0.60, high * 0.995), (r * 0.48, high * 0.86), (r * 0.50, high * 0.70), (0, high * 0.60)]
    turned(k, k.earthen, f, low, CLAY * 1.55, n, 0.03)
    turned(k, k.earthen, f, up, colour, n, 0.03)
    tube(k.earthen, [f.at(r * 0.56 + r * 0.66 * sin(a) ** 0.8, high * (0.92 - 0.46 * a / pi), 0) for a in np.linspace(0.02, pi - 0.02, 15)], r * 0.13, colour * 0.9, 8, 0.7)


def spoon(k, f, long):
    wood_ = vec(0.235, 0.145, 0.080)
    k.pole(f.at(-long * 0.72, 0.006, 0), f.at(0.0, 0.0, 0), 0.0045, WORN * 1.2, n=7, thin=1.1)
    # Its bowl is long, with a thin edge.
    for side, ring in ((-1, ((0.0, -0.010), (0.6, -0.006), (1.0, 0.004))), (1, ((1.0, 0.004), (0.62, -0.002), (0.0, -0.006)))):
        surface(k.clay, [[f.at(0.026 + 0.033 * q * cos(a), y + 0.001, 0.022 * q * sin(a)) for a in np.linspace(0, 2 * pi, 15)] for q, y in ring], f.y * side, wood_ * (1.0 if side < 0 else 1.25), grid(np.zeros(3), np.zeros(15)), np.array([[1.0 if q == 1.0 else 0.72] * 15 for q, _ in ring]))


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
    n = 10
    arc = [(r * cos(wide * (j / n - 0.5)), r * sin(wide * (j / n - 0.5))) for j in range(n + 1)]
    ring = [*arc, (0.012, 0.004), (0.006, -0.003)]
    c, top = vec(0.47, 0.35, 0.155), lambda x: high * (0.86 + 0.14 * min(1.0, x / r)) - 0.0015 * sin(90 * x)
    k.tint(k.earthen, c, 0.0)
    k.earthen.face([f.at(x, top(x), z) for x, z in ring], f.y, ring, tones=[0.72] * (n + 1) + [1.0, 1.0])
    for j, (a, b) in enumerate(zip(ring, [*ring[1:], ring[0]])):
        out = f.way(b[1] - a[1], 0, a[0] - b[0])
        mid = f.at((a[0] + b[0]) / 2 - 0.045, 0, (a[1] + b[1]) / 2) - f.o
        out = out if out @ mid > 0 else -out
        m = k.clay if j < n else k.earthen
        k.tint(m, vec(0.27, 0.155, 0.060) if j < n else c * 0.92, 0.03)
        m.face([f.at(a[0], 0, a[1]), f.at(b[0], 0, b[1]), f.at(b[0], top(b[0]), b[1]), f.at(a[0], top(a[0]), a[1])], out, [(0, 0), (0.02, 0), (0.02, high), (0, high)])


def knife(k, f):
    """A short knife for carving: a blade that has been ground hollow, and a handle of horn with a cord round it."""
    tube(k.clay, [f.at(x, 0.0095 + 0.0008 * sin(20 * x), 0.001 * sin(30 * x)) for x in np.linspace(-0.105, 0.0, 6)], (0.0080, 0.0095, 0.0085, 0.0088, 0.0080, 0.0070), vec(0.115, 0.075, 0.045), 7, 0.78)
    for x in (-0.018, -0.013, -0.008):
        k.pole(f.at(x - 0.0022, 0.0095, 0), f.at(x + 0.0022, 0.0095, 0), 0.0092, HEMP * 0.8, k.rope_batch, 7, 1.0, ends=False)
    edge = [(0.0, 0.0060, -0.0055), (0.055, 0.0050, -0.0062), (0.085, 0.0036, -0.0030), (0.100, 0.0026, 0.0035)]
    back = [(0.0, 0.0066, 0.0062), (0.055, 0.0056, 0.0066), (0.085, 0.0042, 0.0060), (0.100, 0.0026, 0.0035)]
    for (a, b), (c, d) in zip(zip(edge, back), zip(edge[1:], back[1:])):
        k.clay.brush = vec(0.135, 0.130, 0.120)
        k.clay.face([f.at(*a), f.at(*c), f.at(*d), f.at(*b)], UP, [(0, 0)] * 4, tones=[1.5, 1.5, 0.8, 0.8])


def basket(k, f, r, high, colour=vec(0.42, 0.28, 0.135), n=15, solid=True, handle=False):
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
    lump(k, k.oak, f.on(0, high - 0.045, 0), [(0.0, 0.0), (r * 0.94, 0.0), (r, 0.010), (r * 0.99, 0.036), (r * 0.95, 0.045), (0.0, 0.042)], WORN * 0.95, 34, 0.025, 141, level=True)
    for j in range(3):
        a = 2 * pi * j / 3 + 0.5
        k.pole(f.at(r * 1.20 * cos(a), 0, r * 1.20 * sin(a)), f.at(r * 0.55 * cos(a), high - 0.02, r * 0.55 * sin(a)), 0.019, DARK * 1.2, n=7, thin=0.85, ends=False)
    k.drum(f, r, (0, high))


def chest(r):
    """A chest with two birds on it."""
    k = r.k
    long, deep, high = 0.92, 0.46, 0.54
    f = place(4.765, 0, 13.72, -90)  # X to the south along the wall, Z out into the room.
    h = f
    lid = 0.060
    figure(k, h, (0.012, long - 0.012), (0.075, high - lid), deep, (640 + 10, 768 + 22, 1024 - 10, 1024 - 8), parts=6, rows=3)
    for z0, z1, skip in ((0.0, deep, "f"),):
        coated(k, h, (0.0, long), (0.055, high - lid), (z0, z1), RUST * vec(0.62, 1.02, 1.15) * 0.95, "dub" + skip, grain=0)
    for x in (0.0, long):
        k.beam(h.at(x + (0.022 if x < 0.5 else -0.022), 0.0, deep - 0.012), h.at(x + (0.022 if x < 0.5 else -0.022), high - lid, deep - 0.012), 0.055, 0.045, RUST * vec(0.62, 1.02, 1.15) * 0.8, up=h.z, m=k.coat, chip=0.007, cut=0.25)
    k.beam(h.at(-0.01, 0.045, deep / 2), h.at(long + 0.01, 0.045, deep / 2), deep + 0.02, 0.05, DARK * 0.9, chip=0.008, cut=0.4)
    # The lid has warped, and does not shut.
    c = h.on(0, high - lid, 0.0, pitch=-3.2)
    for j in range(2):
        plank(k, c, (-0.022, long + 0.022), (0.0, 0.032), (deep * 0.52 * j, deep * (0.52 if j == 0 else 1.0) + (0.0 if j == 0 else 0.024)), RUST * vec(0.62, 1.02, 1.15) * (0.95, 1.1)[j], m=k.coat, spread=0.05, worn=0.2)
    for x in (long * 0.17, long * 0.83):
        k.beam(c.at(x, 0.034, 0.0), c.at(x, 0.034, deep + 0.022), 0.032, 0.005, IRON * 1.4, m=k.iron, chip=0, cut=0.12)
        k.beam(c.at(x, 0.036, deep + 0.026), c.at(x, -0.05, deep + 0.026), 0.032, 0.005, IRON * 1.4, up=c.z, m=k.iron, chip=0)
        for z in (0.05, 0.20, 0.36):
            k.lathe(k.iron, c.on(x + k.r.uniform(-0.005, 0.005), 0.036, z), [(0.0075, 0.0), (0.005, 0.004), (0.0, 0.005)], 6)
    k.plain(k.iron, h, (long / 2 - 0.042, long / 2 + 0.042), (high - lid - 0.125, high - lid - 0.012), (deep, deep + 0.006), IRON * 1.6, "b")
    k.plain(k.clay, h, (long / 2 - 0.005, long / 2 + 0.005), (high - lid - 0.085, high - lid - 0.055), (deep + 0.005, deep + 0.0068), SOOT * 0.3, "b")
    k.solid(h, (0, long), (0, deep), (0, high))
    # On it he put his box, and left it open.
    k.oak.kind = None
    box(k, h.on(0.560, high + 0.010, deep * 0.50, turn=-7, pitch=-3.2), k.r)


def folded(k, m, f, wide, deep, high, colour, seed, n=3):
    """A cloth folded flat and not by a ruler: its front shows the rounded folds one over the other, its ends the edges of the layers, and the top lies as it will."""
    ply = high / n
    for j in range(n):
        y0 = ply * j
        top = j == n - 1
        slip, turn = 0.006 * rough(j * 3.1, 1, seed), 0.012 * rough(j * 2.3, 5, seed)
        rim = [(-deep / 2, 0.0), *((deep / 2 - ply * 0.5 + ply * 0.55 * sin(a), ply * 0.5 - ply * 0.5 * cos(a)) for a in np.linspace(0.3, pi, 5))]
        rim += [(deep * e, ply) for e in ((0.30, 0.10, -0.10, -0.30, -0.44) if top else ())] + [(-deep / 2, ply * (0.72 if top else 1.0))]
        xs = [-0.5, -0.48, -0.36, -0.12, 0.12, 0.36, 0.48, 0.5]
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


def by_the_shoulders(seed, long, hem, across=0.47, apart=0.32, lower=0.0, back=0.004, thick=0.016, bend=0.09, rows=30, cols=53, rail=None):
    """How a coat or a shirt hangs from two pegs: a tube of cloth, flat, that is open at the back where nobody sees it. Its first row is the seam of the shoulders and the round of the neck.
    The second peg is `lower` than the first."""
    neck = 2 * across + 0.05
    turn = (hem - neck) / long
    inner = neck / turn
    t, s = np.linspace(0, 1, rows), np.linspace(-0.5, 0.5, cols)
    a, far = s[None] * turn, inner + long * t[:, None]
    flat = np.stack([far * np.sin(a), -far * np.cos(a)], -1)
    half = across / 2 * (1 + 0.28 * t[:, None])
    q = np.abs(s)
    x = np.where(q < 0.25, 4 * q, 2 - 4 * q) * np.sign(s)
    out = np.where(q < 0.25, 0.066, 0.022) + 0.0 * s
    start = np.zeros((rows, cols, 3))
    start[..., 0] = half * x[None] + 0.010 * np.sin(5 * t[:, None] + seed)
    start[..., 1] = -long * t[:, None] - 0.10 * np.maximum(0, np.abs(x[None]) - apart / across) - (0.06 * (1 - (x * across / apart) ** 2) * (np.abs(x) < apart / across))[None] * (1 - t[:, None])
    start[..., 2] = back + out[None] + 0.016 * np.sin(x * 9 + 3 * t[:, None] + seed)[None].reshape(rows, cols) * np.minimum(1, 3 * t[:, None])
    pins = np.zeros((rows, cols), bool)
    for side in (-1, 1):
        for front in (True, False):
            e = apart / across / 4
            j = int(np.abs(s - side * (e if front else 0.5 - e)).argmin())
            for d in (-1, 0, 1) if front else (0,):
                pins[0, j + d] = True
                start[0, j + d] = (side * apart / 2 + side * d * side * 0.014, -lower * (side > 0), back + (0.070 if front else 0.034))

    def bounds(p):
        low = np.full(len(p), back + thick / 2)
        if rail:
            low = np.where((p[:, 1] > rail[0]) & (p[:, 1] < rail[1]), low + rail[2], low)
        touch = p[:, 2] < low
        p[:, 2] = np.maximum(p[:, 2], low)
        return p, touch

    p = settled(flat, start, pins, bounds, bend=bend, thick=thick, steps=420).copy()
    for i in range(8):
        for j in range(cols):
            e = abs(p[i, j, 0]) / (apart / 2)
            if abs(s[j]) < 0.25 and e < 1:  # In front it hangs in a bow, and one sees in to its back.
                p[i, j, 1] -= 0.062 * (1 - e * e) ** 1.3 * (1 - i / 8)
                p[i, j, 2] += 0.014 * (1 - e * e) * (1 - i / 8)
            if e > 1:
                p[i, j, 1] -= 0.045 * float(smooth((e - 1) / 0.5)) * (1 - i / 8)
    return p


def arms(k, m, f, body, colour, them, tone, both=0.0, off=0.0):
    """The two sleeves of what hangs `by_the_shoulders`. Each goes out from the hole for the arm and falls, flat and a little turned, with creases where the elbow was.
    `them` are two times (seed, length, lean, half its breadth at the shoulder, at the cuff)."""
    for side, (seed, long, lean, top, cuff) in zip((-1, 1), them):
        row = body[0]
        o = row[row[:, 0].argmin() if side < 0 else row[:, 0].argmax()].copy()  # The point of the shoulder.
        o[1] = row[np.abs(row[:, 0] - o[0]) < 0.045][:, 1].max()
        high = (0.0, 0.05, 0.12, 0.21, 0.32, 0.42, 0.51, 0.60, 0.70, 0.775, 0.825, 0.870, 0.885, 0.935, 1.0)
        n, c = len(high) - 1, 11
        spine, rows, flat, shade = [], [], [], []
        before = 0.0
        for i in range(n + 1):
            t = high[i]
            free = float(smooth(t / 0.30))
            x = o[0] + side * (0.016 * free + off * free) + lean * t * t - side * 0.034 * (1 - free) + 0.007 * sin(7 * t + seed) * free
            y = o[1] + 0.006 - top * (1 - free) - (long * t + 0.030) * (0.35 + 0.65 * free) * min(1.0, t * 30 + 0.2)
            wide = top + (cuff - top) * t**0.7
            # It hangs before the body, and so lies on whatever of that stands out there.
            near = (np.abs(body[..., 0] - x) < wide * 0.9) & (np.abs(body[..., 1] - y) < 0.05)
            front = float(body[..., 2][near].max()) if near.any() else 0.02
            before = max(front, before * 0.97) if i else front
            z = (o[2] + 0.004) * (1 - free) + free * (before + 0.17 * wide + 0.003)
            mid = vec(x, y, z)
            turn_ = (0.22 + 0.20 * sin(2.3 * t + seed)) * free
            way1 = vec(0.10 * side, 1, 0) * (1 - free) + vec(side * cos(turn_), 0.30 * (1 - free), sin(turn_)) * free
            way1 = way1 / np.linalg.norm(way1)
            way2 = vec(0, 0, 1) * (1 - free) + vec(-side * sin(turn_), 0, cos(turn_)) * free
            row_, tones_ = [], []
            for j in range(c + 1):
                a = 2 * pi * j / c
                elbow = np.exp(-(((t - 0.52) / 0.12) ** 2))
                fold = 0.14 * rough(a * 1.1 + 2.0, t * 2.2, seed) + 0.20 * elbow * sin(26 * t + 2.2 * sin(a + seed)) + 0.12 * sin(3 * a + 4 * t + seed) * free
                e, h = wide * cos(a) * (1 + 0.5 * fold * free), 0.18 * wide * sin(a) * (1 + 1.5 * fold)
                q = mid + way1 * e + way2 * h
                q[2] = max(q[2], 0.006)
                row_.append(f.at(*q))
                tones_.append(tone(a / pi - 1, t, 0 if side < 0 else 1, long) * (1 + 0.45 * fold) * (0.72 if i == 0 else 1.0))
            rows.append(row_)
            shade.append(tones_)
            flat.append([(2 * wide * j / c, long * t) for j in range(c + 1)])
            spine.append(f.at(*mid))
        m.shift = k.r.uniform(0, 1, 2)
        surface(m, rows, None, colour, np.array(flat), np.array(shade), both=both, close=True, spine=spine)


def opening(k, f, p, to, colour, wide=0.0035):
    """The slit or the edge down the front of a garment, as far as row `to`: it gapes at the top."""
    mid = p.shape[1] // 2
    k.clay.brush = np.asarray(colour)
    for i in range(to):
        (a, b), (c, d) = ((f.at(*(p[q, mid] + vec(e * wide * (1 + 2.2 * (1 - q / to) ** 3), 0, 0.0035))) for e in (-1, 1)) for q in (i, i + 1))
        k.clay.face([a, b, d, c], f.z, [(0, 0)] * 4)


def shirt(k, f, colour, seed):
    """A shirt of linen from two pegs, by its shoulders. There is nobody in it: it has fallen together as cloth does, and so have its sleeves, the one before it and the other behind."""
    m, wall = k.creased, 0.006
    body = by_the_shoulders(31, 0.72, 1.10, 0.44, 0.31, 0.020, wall, 0.014, 0.07)
    grime = lambda s, t: (np.ones(3) - vec(0.10, 0.17, 0.27) * max(0.0, 1 - t / 0.10)) * (1 - 0.12 * float(smooth((t - 0.90) / 0.1))) * (1 + 0.06 * rough(s * 3, t * 4, seed))
    p = fallen(k, m, f, body, colour, 0.80, 0.80, grime, 0.003, (15, 27))
    # The band of its neck, with its slit.
    c = p.shape[1]
    tube(m, [f.at(*q) for q in p[0][round(c * 0.315): round(c * 0.69)]], 0.0075, colour * 0.92, 5)
    opening(k, f, p, 5, colour * 0.16, 0.003)
    worn = lambda s, t, which, long: (np.ones(3) - vec(0.16, 0.24, 0.34) * float(smooth((t - 0.84) / 0.16))) * (0.84 if 0.045 < (1 - t) * long < 0.060 else 1.0)
    arms(k, m, f, p, colour, ((62, 0.56, -0.020, 0.072, 0.056), (66, 0.60, 0.075, 0.070, 0.054)), worn, off=0.016)


def mantle(k, f, colour, seed, rail):
    """A travelling cloak of thick wool on a peg, by the loop in its neck, with the streets of forty towns along its hem."""
    mud = vec(0.20, 0.155, 0.105) / np.asarray(colour, float)

    def worn(s, t):
        wet = float(smooth((t - 0.86 + 0.09 * rough(s * 6, 0.3, seed)) / 0.10))
        sun = 1 + 0.14 * rough(s * 4, t * 5, seed + 1) + 0.26 * max(0.0, 1 - t / 0.25)
        return (np.ones(3) * sun) * (1 - wet) + mud * wet * (0.75 + 0.4 * rough(s * 9, t * 14, seed + 2))

    rows = drape.cloak(seed, long=1.06, hem=1.60, neck=0.40, out=0.072, back=-0.050, rail=rail, rows=34, across=46, bend=0.20, thick=0.021, loop=3)
    p = fallen(k, k.wool, f, rows, colour, 1.4, 1.06, worn, 0.007, (18, 30), 16.0)
    c = p.shape[1]
    # The hood lies over it, and a patch has been set in low down.
    hood = drape.cloak(seed + 7, long=0.34, hem=0.66, neck=0.34, out=0.100, back=0.010, rows=16, across=30, bend=0.14, thick=0.020, loop=3)
    fallen(k, k.wool, f.on(0, 0.006, 0.006), hood, colour * 1.06, 0.7, 0.34, lambda s, t: np.ones(3) * (1.10 - 0.25 * float(smooth((t - 0.9) / 0.1))), 0.007, (10, 24), 14.0)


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
    rings = [(0.0, 0.113), (0.030, 0.118), (0.055, 0.116), (0.074, 0.106), (0.085, 0.086), (0.091, 0.056), (0.094, 0.018), (0.105, 0.004), (0.145, -0.002), (0.178, -0.004)]
    for i, (q, y) in enumerate(rings):
        row, flat = [], []
        for j in range(31):
            a = 2 * pi * j / 30
            wave = 0.019 * sin(2 * a + 0.6) * max(0.0, (q - 0.10) / 0.08) + 0.008 * sin(5 * a) * max(0.0, (q - 0.10) / 0.08)
            dent = -0.022 * np.exp(-((a - pi) / 0.9) ** 2) * (q < 0.08)
            row.append(f.at(q * cos(a), y + wave + dent, q * 1.06 * sin(a)))
            flat.append((q * cos(a), q * sin(a)))
        p.append(row)
        uv.append(flat)
    surface(k.wool, p, f.y, lambda i, j: colour if i != 5 else colour * 0.45, np.array(uv), both=0.005)


def satchel(k, f):
    """A bag of leather on a strap. It has a side of its own all round between front and back, a flap with a seam along its edge, and a toggle of horn."""
    hide, dark = vec(0.235, 0.118, 0.052), vec(0.165, 0.080, 0.036)
    half, top, low = 0.135, -0.425, -0.655
    # The outline of the front, from the upper left down and round to the upper right.
    line_ = [(-half * 0.94, top), (-half, top - 0.10), (-half * 1.03, low + 0.055), (-half * 0.90, low + 0.016), (-half * 0.62, low), (0.0, low - 0.006), (half * 0.62, low), (half * 0.90, low + 0.016), (half * 1.03, low + 0.055), (half, top - 0.10), (half * 0.94, top)]
    fat = lambda y: 0.022 + 0.030 * float(smooth((top - y) / 0.17))
    k.hide.shift = k.r.uniform(0, 1, 2)
    # Back and front, each of them a skin that stands out in its middle.
    for side in (1, -1):
        rows, flat = [], []
        for y in (top, top - 0.05, top - 0.10, low + 0.055, low + 0.016, low):
            t = (y - top) / (low - top)
            w = float(np.interp(-y, [-b for _, b in line_[:6]], [-a for a, _ in line_[:6]]))
            row = []
            for s in np.linspace(-1, 1, 9):
                row.append(f.at(w * s, y - 0.006 * (1 - s * s) * t, 0.052 + side * (fat(y) + 0.013 * (1 - s * s) * sin(pi * min(1.0, t + 0.15))) * (1.0 if side > 0 else 0.55) + 0.003 * rough(s * 2, t * 3, 411)))
            rows.append(row)
            flat.append([(w * s, y) for s in np.linspace(-1, 1, 9)])
        surface(k.hide, rows, f.z * side, hide * (1.0 if side > 0 else 0.8), np.array(flat))
    for (a, b), (c, d) in zip(line_, line_[1:]):
        k.hide.brush = dark * 1.1
        k.hide.face([f.at(a, b, 0.052 + fat(b)), f.at(c, d, 0.052 + fat(d)), f.at(c, d, 0.052 - 0.55 * fat(d)), f.at(a, b, 0.052 - 0.55 * fat(b))], f.way(b - d, c - a, 0) if (a + c) * (b - d) > 0 or abs(b - d) < 1e-3 else f.way(d - b, a - c, 0), [(0, 0), (0.05, 0), (0.05, 0.04), (0, 0.04)])
    rim = [f.at(a * 1.005, b - 0.001, 0.053 + fat(b)) for a, b in line_]
    tube(k.hide, rim, 0.0032, dark, 4, ends=False)  # The seam, that stands out as a welt.
    # The flap comes over from behind.
    ts = np.linspace(0, 1, 8)
    rows = []
    for t in ts:
        w = half * (0.97 - 0.10 * max(0.0, t - 0.55) / 0.45)
        y = top + 0.012 * sin(pi * min(1, t / 0.28)) if t < 0.28 else top - 0.145 * (t - 0.28) / 0.72
        z = 0.030 + 0.058 * t / 0.28 if t < 0.28 else 0.058 + fat(y) + 0.016 * sin(pi * min(1.0, (t - 0.2) * 0.9))
        rows.append([f.at(w * s, y - 0.030 * (1 - abs(s) ** 2.4) * max(0.0, t - 0.28), z + 0.004 * (1 - s * s) + 0.003 * rough(s * 2, t * 2, 419)) for s in np.linspace(-1, 1, 11)])
    surface(k.hide, rows, f.z + f.y * 0.5, hide * 0.90, grid(ts * 0.2, np.linspace(0, 0.27, 11)), np.array([[1.0 + 0.12 * (0.3 < t < 0.45)] * 11 for t in ts]), both=0.0045)
    edge_ = [rows[i][0] * 0.94 + rows[i][1] * 0.06 for i in (3, 4, 5, 6)] + [rows[-1][j] * 0.90 + rows[-2][j] * 0.10 for j in range(11)] + [rows[i][-1] * 0.94 + rows[i][-2] * 0.06 for i in (6, 5, 4, 3)]
    stitches(k, k.clay, edge_, f.z, vec(0.42, 0.33, 0.20), 0.013, 0.008, 0.0009)
    mid = rows[-1][5]
    k.pole(mid + f.way(-0.024, 0.006, 0.010), mid + f.way(0.024, 0.008, 0.010), 0.0062, BONE * 0.8, k.clay, 7, 0.8)
    tube(k.hide, [mid + f.way(0, 0.034, 0.002), mid + f.way(0.004, 0.010, 0.017), mid + f.way(0.002, -0.022, 0.010)], 0.0030, dark * 0.8, 4, ends=False)
    for s in (-1, 1):
        q = [f.at(s * 0.010, 0.004, 0.030), f.at(s * 0.046, -0.14, 0.046), f.at(s * 0.098, -0.30, 0.052), f.at(s * half * 0.97, top - 0.012, 0.052), f.at(s * half * 1.01, top - 0.075, 0.052)]
        tube(k.hide, q, 0.0125, dark, 4, 0.22, pi / 4)


def boot(k, f, high, colour, slump=0.0, seed=1):
    """An ankle boot of soft leather, turned, with a sole that stands out a little, a seam round it and a lace. The toe is along Z."""
    hide = lambda p, ref, c, uv, **more: surface(k.hide, p, ref, c, np.asarray(uv) * 1.6, **more)
    # The outline of the sole, by its length: to the left and to the right.
    foot = [(-0.128, 0.014), (-0.118, 0.028), (-0.090, 0.036), (-0.050, 0.035), (-0.010, 0.034), (0.035, 0.042), (0.070, 0.047), (0.105, 0.040), (0.132, 0.024), (0.144, 0.011), (0.149, 0.0015)]
    at_ = np.linspace(0, 1, 17)
    foot = [(float(np.interp(a, np.linspace(0, 1, 11), [w for w, _ in foot])), float(np.interp(a, np.linspace(0, 1, 11), [z for _, z in foot]))) for a in at_]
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
    rise = lambda z: np.interp(z, (-0.128, -0.105, -0.03, 0.01, 0.045, 0.085, 0.120, 0.144, 0.149), (0.055, 0.090, 0.098, 0.086, 0.064, 0.048, 0.036, 0.020, 0.003))
    p, uv = [], []
    for z, w in foot:
        h, row = rise(z), []
        for a in np.linspace(0, pi, 11):
            bulge_ = 1 + 0.10 * sin(a) * (1 if z < 0.03 else 0.6)
            row.append(f.at(inner(z) - w * cos(a) * bulge_ * (1 if a < pi / 2 else 0.92), 0.006 + h * sin(a) ** 0.72 - 0.005 * (1 - abs(rough(a * 2, z * 30, seed))) ** 4 * (0.0 < z < 0.08), z))
        p.append(row)
        uv.append([(0.017 * j, z) for j in range(11)])
    heel = np.array(p[0])  # And its heel is closed.
    p.insert(0, [e * 0.35 + heel.mean(0) * 0.65 + f.way(0, 0, -0.007) for e in heel])
    uv.insert(0, [(x, z - 0.01) for x, z in uv[0]])
    hide(p, f.at(0, 0.02, 0), colour, uv, centre=f.at(0, 0.01, 0.0))
    # The leg: it folds over its own weight.
    rows, middles, m = [], [], 12
    for i in range(m):
        t = i / (m - 1)
        r = 0.043 + 0.007 * t + (0.0065 * sin(13 * t + seed) + 0.0035 * sin(23 * t + 2 * seed)) * (0.4 + slump)
        c = f.at(0.030 * slump * sin(3.2 * t) * t, 0.072 + high * t * (1 - 0.38 * slump * t), -0.058 - 0.055 * slump * t * t)
        middles.append(c)
        rows.append([c + f.way(r * cos(a), (0.006 * slump * sin(2 * a + seed) + 0.003 * sin(3 * a + 1)) * t, r * 1.20 * sin(a)) for a in np.linspace(0, 2 * pi, 15)])
    flat = np.array([[(0.023 * j, high * i / (m - 1)) for j in range(15)] for i in range(m)])
    tone = np.array([[0.78 + 0.34 * abs(sin(6.5 * i / (m - 1) + seed / 2 + 0.8)) * (0.4 + 0.6 * slump) + 0.20 * (1 - slump)] * 15 for i in range(m)])
    hide(rows, middles[m // 2], lambda i, j: colour * (1.0 if i < m - 2 else 1.25), flat, tones=tone, close=True)
    within = [[c + (e - c) * 0.91 for e in row] for c, row in zip(middles, rows)][::-1]
    hide(within[:9], None, colour * 0.34, flat[:9], spine=middles[::-1][:9], inward=True)
    surface(k.hide, [rows[-1], within[0]], f.y, colour * 1.1, np.array([flat[0], flat[0] + (0, 0.005)]))
    # A lace through the front, tied on the outer side.
    for y in (0.095, 0.125):
        t = (y - 0.072) / high
        c = f.at(0.030 * slump * sin(3.2 * t) * t, y, -0.058 - 0.055 * slump * t * t)
        loop = [c + f.way(0.0475 * cos(a), 0.004 * sin(2 * a), 0.0565 * sin(a)) for a in np.linspace(0, 2 * pi, 13)]
        tube(k.hide, loop, 0.0028, colour * 0.55, 4, ends=False)
    tube(k.hide, [loop[0], loop[0] + f.way(0.012, -0.02, 0.01), loop[0] + f.way(0.010, -0.055, 0.016)], 0.0025, colour * 0.55, 4)


def herbs(k, p, long, stalk, heads, count, seed, tie=True):
    """A bunch hung by its foot to dry: thin stalks that have bent as they dried, close together, and heads that hang from them and have shrunk."""
    g = np.random.default_rng(seed)
    k.pole(p + UP * 0.10, p, 0.0025, HEMP, k.rope_batch, 4, 1.0, ends=False)
    k.pole(p + UP * 0.004, p - UP * 0.014, 0.0135, HEMP, k.rope_batch, 7, 1.0)
    for j in range(count):
        a, out = g.uniform(0, 2 * pi), 0.062 * g.random() ** 0.7
        l, o = long * g.uniform(0.62, 1.05), vec(cos(a), 0, sin(a))
        bend = vec(g.normal(), 0, g.normal()) * 0.012
        q = [p + o * 0.008 + UP * 0.030 * g.random(), p + o * out * 0.45 + bend - UP * l * 0.45, p + o * out * 0.9 + bend * 0.4 - UP * l * 0.82]
        q.append(q[-1] + o * g.uniform(0.0, 0.022) + vec(g.normal(), 0, g.normal()) * 0.008 - UP * l * 0.18)
        c = stalk * g.uniform(0.55, 1.25) * vec(g.uniform(0.9, 1.35), 1, 0.95)
        tube(k.clay, q, (0.0019, 0.0016, 0.0013, 0.0009), c, 3, ends=False)
        for _ in range(1):  # A leaf that has rolled up.
            i = g.choice((1, 1, 2))
            at, w, s = q[i] + (q[i + 1] - q[i]) * g.random(), g.uniform(0.002, 0.005), g.uniform(0.018, 0.045)
            way = unit(o * g.uniform(0.2, 1.0) + vec(g.normal(), 0, g.normal()) * 0.5 - UP * g.uniform(0.6, 1.6))
            flat = unit(np.cross(way, vec(g.normal(), 0.2, g.normal()))) * w
            tip, mid = at + way * s - UP * s * 0.25, at + way * s * 0.55
            k.clay.brush = c * vec(0.9, 1.15, 0.9) * g.uniform(0.7, 1.3)
            n = np.cross(way, flat)
            for e in (1, -1):
                k.clay.face([at, mid + flat, tip, mid - flat], n * e, [(0, 0)] * 4)
        if heads is not None and g.random() < 0.72:
            end, way = q[-1], unit(q[-1] - q[-2] - UP * 0.01)
            x = unit(np.cross(way, vec(0.3, 0.1, 1)))
            y = np.cross(way, x)
            r, h = g.uniform(0.0055, 0.0105), g.uniform(0.013, 0.024)
            tint = heads * g.uniform(0.45, 1.15) * vec(1, g.uniform(0.75, 1.1), 1)
            turn_ = g.uniform(0, 6)
            ring = lambda d, b: [end + way * d + (x * cos(t) + y * sin(t)) * b * (1 + 0.22 * sin(3 * t + turn_)) for t in turn_ + np.linspace(0, 2 * pi, 6)]
            old = ring(-0.003, 0.0015)
            for d, b, tone in ((0.002, r * 0.55, stalk * 0.8), (h * 0.55, r, tint), (h, r * 0.72, tint * 1.2)):
                new = ring(d, b)
                k.clay.brush = np.asarray(tone, float)
                for u in range(5):
                    k.clay.face([old[u], old[u + 1], new[u + 1], new[u]], (old[u] + new[u + 1]) / 2 - end - way * (d - 0.004), [(0, 0)] * 4, tones=[0.8, 0.8, 1.1, 0.7 + 0.5 * (u % 2)])
                old = new
            k.clay.brush = tint * 0.45
            k.clay.face([*old[:-1]], way, [(0, 0)] * 5)


def washstand(r):
    """Three legs, a board with a hole for the basin, and water that nobody has carried down."""
    k = r.k
    f = place(4.46, 0, 15.46)
    high = 0.74
    k.oak.kind = 0
    lump(k, k.oak, f.on(0, high - 0.032, 0), [(0.0, 0.0), (0.245, 0.0), (0.255, 0.010), (0.250, 0.030), (0.0, 0.032)], WORN * 0.72, 36, 0.018, 161, level=True)
    for j in range(3):
        a = 2 * pi * j / 3 + 0.35
        k.beam(f.at(0.27 * cos(a), 0, 0.27 * sin(a)), f.at(0.20 * cos(a), high - 0.03, 0.20 * sin(a)), 0.042, 0.042, DARK * 1.2, up=f.way(sin(a), 0, -cos(a)), chip=0.006, cut=0.4)
        b = 2 * pi * (j + 1) / 3 + 0.35
        k.pole(f.at(0.252 * cos(a), 0.22, 0.252 * sin(a)), f.at(0.252 * cos(b), 0.22, 0.252 * sin(b)), 0.013, DARK * 1.3, n=6, thin=1.0)
    k.oak.kind = None
    k.drum(f, 0.25, (0, high))
    b = f.on(-0.035, high, 0.005)
    white = vec(0.50, 0.42, 0.29)
    turned(k, k.earthen, b, [(0.070, 0.0), (0.078, 0.008), (0.125, 0.040), (0.158, 0.082), (0.174, 0.090), (0.176, 0.096), (0.150, 0.092), (0.118, 0.050)], white, 34, 0.03)
    pool(k, b, 0.147, 0.0725, vec(0.175, 0.125, 0.075), 20, None, clear=vec(0.44, 0.36, 0.235))
    jug(k, f.on(0.165, high, 0.135, turn=120), 0.062, 0.215, white * 0.95)
    # A candle end, in its own wax on the board.
    wick = stub(k, f.on(0.145, high, -0.150), 0.016, 0.055)
    flame(r.evening, wick, 190_000)
    # A towel on its nail, with the marks of hands that were not clean.
    w = r.w["end"]
    x = w.at(4.10)
    for e in (-0.24, 0.24):
        k.pole(w.f.at(x + e, 1.455, 0.0), w.f.at(x + e, 1.475, 0.085), 0.009, WORN * 0.8, n=6, thin=0.9)
    k.pole(w.f.at(x - 0.29, 1.487, 0.070), w.f.at(x + 0.28, 1.480, 0.068), 0.0085, WORN * 1.1, n=7, thin=0.9)
    rows = drape.over(61, 0.44, 0.47, 0.30, askew=0.16, edge=0.010, gather=0.84, rows=28, across=22, bend=0.05, thick=0.010, wall=-0.062)

    def used(s, t):
        # Hands that were wiped on it, more than once.
        much = sum(q * np.exp(-(((s - a) / b) ** 2 + ((t - c) / d) ** 2)) for a, b, c, d, q in ((-0.35, 0.30, 0.55, 0.10, 0.9), (0.30, 0.22, 0.70, 0.13, 0.7), (-0.1, 0.5, 0.82, 0.10, 0.35)))
        much = float(np.clip(much * (0.75 + 0.7 * rough(s * 5, t * 11, 62)), 0, 1))
        return (1 - much) * np.ones(3) + much * np.array((0.62, 0.45, 0.28)) * (1 - 0.15 * (0.90 < t < 0.94))

    fallen(k, k.linen, w.f.on(x + 0.02, 1.4925, 0.069), rows, SHEET, 0.44, 0.77, used, 0.003, (24, 17))
    # A pail to empty it in, and a pot for the night that stands where one finds it in the dark.
    tub(k, place(3.86, 0, 15.52, 50), 0.135, 0.235, vec(0.16, 0.085, 0.035), 12)


def mat(k, f, long, wide):
    """A mat of rush: ten plaited bands, sewn together side by side. It has been trodden flat, but for one corner, and at its ends the rush has come loose."""
    g, n = np.random.default_rng(191), 10
    a, b = np.linspace(-long / 2, long / 2, 15), np.linspace(-wide / 2, wide / 2, 2 * n + 1)

    def spot(x, z, seam=0.0):
        s, t = x / long + 0.5, z / wide + 0.5
        curl = 0.055 * max(0.0, s + t - 1.62) ** 1.5 * 4.3
        return f.at(x + 0.010 * sin(7 * z) - 0.5 * curl, 0.0125 + 0.0025 * rough(x * 4, z * 4, 191) + curl - 0.0045 * seam, z + 0.010 * sin(5 * x + 1) - 0.4 * curl)

    p = [[spot(x, z, float(j % 2 == 0)) for j, z in enumerate(b)] for x in a]
    own = g.uniform(0.84, 1.10, n + 1)
    tones = np.array([[(0.50 if j % 2 == 0 else 1.12) * own[j // 2] * (1 + 0.18 * rough(x * 2, z * 2, 193)) * (1 - 0.30 * np.exp(-((x / 0.30) ** 2 + (z / 0.16) ** 2))) for j, z in enumerate(b)] for x in a])
    k.rush.shift = np.zeros(2)
    surface(k.rush, p, UP, vec(0.46, 0.345, 0.185), np.stack(np.meshgrid(a, np.arange(2 * n + 1) * 0.03, indexing="ij"), -1)[..., ::-1], tones, both=0.009)
    for e in (-1, 1):
        for j in range(36):
            z = wide * (j + g.uniform(-0.4, 0.4)) / 36 - wide / 2 * 0.985
            l = g.uniform(0.012, 0.055) * (1.5 if g.random() < 0.15 else 1.0)
            straw(k, spot(e * long / 2, z) - UP * 0.004 + f.x * e * l * 0.35, f.way(e, g.normal() * 0.05 - 0.02, g.normal() * 0.45), l, 0.0026)


def small_things(r, faces):
    k, g = r.k, r.r
    north, east, west, south = (faces[s] for s in ("front", "east", "west", "end"))
    # A shelf over the table.
    w = r.w["front"]
    y = 1.50
    k.beam(w.f.at(0.30, y - 0.016, 0.11), w.f.at(1.52, y - 0.016, 0.11), 0.22, 0.032, WORN * 0.95, chip=0.008, cut=0.6)
    for a, lean in ((0.47, 0.006), (1.35, -0.008)):
        k.beam(w.f.at(a + lean, y - 0.262, 0.016), w.f.at(a, y - 0.032, 0.016), 0.056, 0.030, WORN * 0.66, up=w.f.z, chip=0.006)
        k.beam(w.f.at(a + lean * 0.8, y - 0.215, 0.020), w.f.at(a, y - 0.026, 0.172), 0.044, 0.036, WORN * 0.60, up=w.f.z, chip=0.006)
        k.lathe(k.iron, w.f.on(a + lean, y - 0.244, 0.030, pitch=90), [(0.007, 0.0), (0.005, 0.004), (0.0, 0.005)], 6)
    on = lambda x, z=0.11, turn=0.0: w.f.on(x, y + 0.001, z, turn=turn)
    boards(k, w.f, (0.31, 1.51), (0.004, 0.212), y + 0.0016, WORN * 0.95, [(0.43, 0.115, 0, 0, 0.046, 0), (0.565, 0.10, 0, 0, 0.032, 0), (0.622, 0.150, 0, 0, 0.030, 0), (0.86, 0.06, 0.06, 0.012, 0, 0), (1.005, 0.125, 0, 0, 0.066, 0), (1.120, 0.070, 0.036, 0.0, 0.014, 25), (1.40, 0.11, 0.008, 0.045, 0.012, 0)])
    jug(k, on(0.43, 0.115, 60), 0.064, 0.185, vec(0.095, 0.115, 0.055))
    mug(k, on(0.565, 0.085, 250), 0.042, 0.095, vec(0.30, 0.115, 0.035))
    beaker = vec(0.145, 0.085, 0.040)  # And one of wood, that stands on its mouth.
    turned(k, k.coat, on(0.622, 0.150), [(0.041, 0.0), (0.0385, 0.030), (0.035, 0.066), (0.031, 0.072), (0.0, 0.071)], beaker * 1.6, 16)
    for h, q in ((0.018, 0.0402), (0.052, 0.0368)):
        k.lathe(k.coat, on(0.622, 0.150), [(q + 0.0004, h - 0.003), (q + 0.0018, h), (q, h + 0.003)], 14)
    # A dish that was broken and is in one piece again, by its rivets.
    d = w.f.on(0.86, y + 0.128, 0.045, pitch=76)
    turned(k, k.earthen, d, [(0.06, -0.022), (0.118, 0.0), (0.126, 0.004), (0.120, 0.008), (0.070, -0.010)], vec(0.56, 0.47, 0.32), 32)
    turned(k, k.earthen, d, [(0.070, -0.010), (0.0, -0.012)], vec(0.36, 0.155, 0.045), 32)
    for e in (-0.055, 0.062):
        k.pole(on(0.86 + e, 0.098).at(0, -0.004, 0), on(0.86 + e, 0.098).at(0.002, 0.030, 0.003), 0.0055, WORN * 0.9, n=6, thin=0.8)
    crack = [d.at(a, 0.0012 + h, b) for a, b, h in ((-0.116, 0.020, 0.005), (-0.06, 0.012, -0.007), (0.00, -0.006, -0.010), (0.05, 0.004, -0.009), (0.115, -0.014, 0.005))]
    for a, b in zip(crack, crack[1:]):
        k.pole(a, b, 0.0006, WALNUT * 1.4, k.clay, 3, 1.0, ends=False)
    # A box of bark with a lid, a little ox that a child had, and a heap of candle ends.
    b = on(1.005, 0.125, 10)
    turned(k, k.coat, b, [(0.0, 0.0), (0.066, 0.0), (0.066, 0.062), (0.071, 0.062), (0.071, 0.086), (0.066, 0.090), (0.0, 0.091)], vec(0.38, 0.215, 0.095), 20)
    little_ox(k, on(1.120, 0.070, 196))
    k.pole(on(1.39).at(0.0, 0.012, -0.05), on(1.39).at(0.012, 0.012, 0.045), 0.011, vec(0.72, 0.60, 0.38), k.wax, 7, 0.9)
    k.pole(on(1.39).at(0.026, 0.011, -0.03), on(1.39).at(0.020, 0.011, 0.060), 0.010, vec(0.66, 0.54, 0.33), k.wax, 7, 0.9)
    # Things on nails under it.
    for x, l in ((1.35, 0.0),):
        k.pole(w.f.at(x, 1.36, 0.0), w.f.at(x, 1.372, 0.04), 0.004, IRON, k.iron, 5, 1.0)
    # Pegs over the chest, with what people left.
    a = r.w["east"]
    at = pegs(r, east, (a.at(13.62), a.at(15.12)), 1.66, 5, -0.012)
    mantle(k, a.f.on(a.at(14.805), 1.668 - 0.009, 0.055), vec(0.118, 0.092, 0.066), 7, (-0.085, 0.040, 0.040))
    satchel(k, at[1])
    q = at[0].on(0, -0.060, 0.082, pitch=97, turn=0)
    hat(k, q, vec(0.120, 0.088, 0.060))
    for j, (e, far) in enumerate(((0.25, 0.139), (0.95, 0.146), (1.75, 0.141))):  # He wore his own wares.
        badge(k, q.on(far * cos(e), 0.006 + 0.019 * sin(2 * e + 0.6) * (far - 0.10) / 0.08, far * sin(e), turn=40 * j), (2, 0, 3)[j], 0.019)
    # His staff, with an iron foot and a gourd for water, leans beside them.
    foot, head = HOUSE.at(4.60, 0.0, 14.985), HOUSE.at(4.742, 1.60, 14.925)
    k.pole(foot, head, 0.0135, WORN * 0.95, n=8, thin=0.92)
    way = unit(head - foot)
    k.pole(foot, foot + way * 0.07, 0.0150, IRON * 1.6, k.iron, 8, 1.1)
    for h, e in ((1.02, 0.021), (1.045, 0.025), (1.07, 0.021), (1.50, 0.020), (1.52, 0.024), (1.54, 0.020)):
        k.pole(foot + way * (h * 1.02 - 0.012), foot + way * (h * 1.02 + 0.012), e, WORN * 0.85, n=9, thin=1.0, spread=0.02)
    q = foot + way * 1.50 + HOUSE.way(-0.040, 0, 0.012)
    k.pole(foot + way * 1.535, q + UP * 0.012, 0.0028, HEMP, k.rope_batch, 4, 1.0, ends=False)
    h = HOUSE.on()
    h.o = q - UP * 0.215
    lump(k, k.hide, h, [(0.0, 0.0), (0.034, 0.005), (0.055, 0.030), (0.058, 0.055), (0.046, 0.085), (0.026, 0.108), (0.024, 0.122), (0.034, 0.145), (0.036, 0.163), (0.026, 0.183), (0.012, 0.196), (0.011, 0.215), (0.0, 0.217)], vec(0.34, 0.205, 0.085), 16, 0.03, 821)
    k.lathe(k.rope_batch, h.on(0, 0.113, 0), [(0.0260, -0.006), (0.0300, 0.0), (0.0260, 0.006)], 12) if k.tint(k.rope_batch, HEMP * 0.8, 0.0) is None else None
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
    # A broom behind the door, and a rolled tick with a cord round it.
    broom(k, place(1.70, 0, 15.60), r.w["end"].f)
    rolled(k, place(1.02, 0, 15.52, 5))


def on_the_walls(r, faces):
    """What has been mended, what has not, and what hangs there."""
    k = r.k
    north, east, west, south = (faces[s] for s in ("front", "east", "west", "end"))
    a, b, c, d = (r.w[s].at for s in ("front", "east", "west", "end"))
    scar(k, west, broken(c(13.02), 0.37))
    for side, w, x, y, what in ((south, r.w["end"], d(1.17), 1.80, "basket"), ):
        k.pole(w.f.at(x, y, 0.0), w.f.at(x, y + 0.018, 0.095), 0.011, WORN * 0.8, n=7, thin=0.8)
        basket(k, w.f.on(x + 0.01, y - 0.150, 0.010, pitch=86, turn=0), 0.155, 0.150)
    # His other shirt hangs between the two posts, where the light comes.
    w = r.w["front"].f
    shirt(k, w.on(a(2.80), 1.90, 0.0), SHEET * vec(0.90, 0.90, 0.88), 5)
    for e, y in ((-0.155, 1.898), (0.155, 1.878)):
        k.pole(w.at(a(2.80) + e, y - 0.012, 0.0), w.at(a(2.80) + e, y + 0.006, 0.095), 0.009, WORN * 0.8, n=7, thin=0.85)
    # Nails that held something once, and one that still holds a rush cross.
    for side, x, y in ((south, d(1.86), 1.62),):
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
    n, rows = 24, 8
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
        for s in np.linspace(0, 1, 28):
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
        q = 1 + 0.34 * rough(c * 1.1 + seed, s * 1.1, seed) + 0.13 * rough(c * 3.4, s * 3.4 + seed, seed + 1) + 0.06 * rough(c * 9, s * 9 + seed, seed + 2) + g.uniform(-0.018, 0.018)
        out.append((x + wide * c * q, y + high * s * q))
    return out


def patch(k, face, x, y, wide, high, colour, seed, out=0.0022, n=32):
    """Where somebody has put new lime on a wall, flat with the old and thin towards its edge, and had none of the colour."""
    g = np.random.default_rng(seed)
    ring = []
    for a in np.linspace(0, 2 * pi, n + 1)[:-1]:
        c, s = cos(a), sin(a)
        q = 1 + 0.20 * rough(c * 1.3 + seed, s * 1.3, seed) + 0.10 * rough(c * 4.4, s * 4.4 + seed, seed + 1) + g.uniform(-0.025, 0.025)
        ring.append((x + wide * (abs(c) ** 0.8 * np.sign(c)) * q, y + high * (abs(s) ** 0.8 * np.sign(s)) * q))
    own = (0.10 + g.uniform(0, 1.6), 0.30)
    thin = [g.uniform(0.84, 0.94) for _ in ring]
    for s, t in ((1.0, 0.88), (0.88, 0.0)):
        for j, (a, b) in enumerate(zip(ring, ring[1:] + ring[:1])):
            i = (j + 1) % n
            shade = [thin[e] if s == 1.0 else 0.99 for e in (j, i)]
            q = [(x + (u - x) * s, y + (v - y) * s, h) for (u, v), h in ((a, s == 1.0), (b, s == 1.0))] + ([(x + (u - x) * t, y + (v - y) * t, 0) for u, v in (b, a)] if t else [(x, y, 0)])
            k.plaster.brush = np.asarray(colour, float)
            k.plaster.drawn([face.at(u, v, 0.0005 if edge else out) for u, v, edge in q], face.w.f.z, [((3571 + (own[0] + u - x + 1.4 * wide) * 170) / 4096, (own[1] + v - y + 1.4 * high) * S / 2048) for u, v, _ in q], tones=[*shade, *([0.99, 0.99] if t else [1.02])])


SCAR = (0.235, 0.150, 531)  # Half its breadth, half its height, and the number it was broken by.


def broken(x, y):
    wide, high, seed = SCAR
    return [(x + (a - x) * min(1.0, 1.45 * wide / max(1e-6, abs(a - x))), max(b, 0.150)) for a, b in torn(x, y, wide, high, seed, 44)]


def scar(k, face, ring):
    """Where the lime has come down altogether, and some of the clay with it. The wall is open there as deep as three fingers: a skin of lime at the edge, clay
    with straw in it that crumbles, and behind that the withies, woven about their stakes."""
    f, g = face.w.f, np.random.default_rng(77)
    n, x, y = len(ring), sum(a for a, _ in ring) / len(ring), sum(b for _, b in ring) / len(ring)
    # The place to which it opens lies up in one corner of it.
    at_ = (x + 0.055, y + 0.025)
    to = lambda s: float(smooth((1 - s) / 0.25))
    spot = lambda q, s, z: face.at(x + (at_[0] - x) * to(s) + (q[0] - x) * s, y + (at_[1] - y) * to(s) + (q[1] - y) * s, z)
    # Here the clay is gone to the rods, and there it still sits over half of them.
    wear = [0.60 + 0.32 * rough(1.5 * cos(atan2(b - y, a - x)) + 3, 1.5 * sin(atan2(b - y, a - x)), 79) + 0.13 * rough(a * 22, b * 22, 80) + g.uniform(-0.04, 0.04) for a, b in ring]
    wear = [float(np.clip(w, 0.20, 0.66)) for w in wear]
    rim = [0.985 - 0.10 * max(0.0, rough(a * 30, b * 30, 82)) for a, b in ring]
    steps = [([1.0] * n, 0.0, 1.0), (rim, -0.006, 0.80), ([e - (0.45 + 0.35 * rough(a * 24, b * 24, 87)) * (e - w) for e, w, (a, b) in zip(rim, wear, ring)], -0.013, 1.05), ([w + 0.05 for w in wear], -0.017, 0.95), (wear, -0.026, 0.60), ([w * 0.95 for w in wear], -0.046, 0.30)]
    clay = vec(0.215, 0.130, 0.070)
    k.earthen.shift = g.uniform(0, 1, 2)
    for e, ((s, z, t), (u, w, v)) in enumerate(zip(steps, steps[1:])):
        for j in range(n):
            i = (j + 1) % n
            white = float(np.clip(0.45 + 1.3 * rough(cos(2 * pi * j / n) * 1.5, sin(2 * pi * j / n) * 1.5, 86), 0, 1))
            k.earthen.brush = np.ones(3)
            own = [clay * (1.45 - 0.45 * min(e, 1)) * (1 - white * (e == 0)) + vec(0.36, 0.25, 0.145) * white * (e == 0)] * 4 if e == 0 else [clay * (1 + 0.28 * rough((q_[0] - x) * 26, (q_[1] - y) * 26 + 3 * e_, 84)) for q_, e_ in ((ring[j], e), (ring[i], e), (ring[i], e + 1), (ring[j], e + 1))]
            rag = lambda q, e: 0.007 * rough((q % n) * 1.9, e * 3.1, 78) if e in (2, 3) else 0.0
            q = [spot(ring[j], s[j], z + rag(j, e)), spot(ring[i], s[i], z + rag(i, e)), spot(ring[i], u[i], w + rag(i, e + 1)), spot(ring[j], u[j], w + rag(j, e + 1))]
            inward = f.at(x, y, 0) - (q[0] + q[1]) / 2
            k.earthen.face(q, f.z + unit(inward) * (1.4 if e in (0, 3, 4) else 0.5), [tuple(x_ + (c_ - x_) * s_ for c_, x_ in zip(ring[e_], (x, y))) for e_, s_ in ((j, s[j]), (i, s[i]), (i, u[i]), (j, u[j]))], tones=[c_ * t_ for c_, t_ in zip(own, (t, t, v, v))])
    k.earthen.brush = clay * 0.62
    for j in range(n):
        i = (j + 1) % n
        k.earthen.face([spot(ring[j], wear[j] * 0.95, -0.046), spot(ring[i], wear[i] * 0.95, -0.046), face.at(*at_, -0.046)], f.z, [ring[j], ring[i], (x, y)])
    # Whoever looks along the wall is not to see out past its edge.
    (a, b), (c, d) = ((max(0.01, min(e) - 0.36), max(e) + 0.36) for e in zip(*ring))
    k.clay.brush = clay * 0.30
    k.clay.face([f.at(a, c, -0.056), f.at(b, c, -0.056), f.at(b, d, -0.056), f.at(a, d, -0.056)], f.z, [(0, 0)] * 4)
    for j in range(n):
        p, q = ((x + (ring[e][0] - x) * 1.01, y + (ring[e][1] - y) * 1.01) for e in (j, (j + 1) % n))
        for z0, z1 in ((-0.001, -0.016), (-0.016, -0.056)):
            k.clay.face([f.at(*p, z0), f.at(*q, z0), f.at(*q, z1), f.at(*p, z1)], f.at(x, y, 0) - f.at((p[0] + q[0]) / 2, (p[1] + q[1]) / 2, 0), [(0, 0)] * 4)
    # How far the hole goes at one height, and at one place along the wall.
    inner = [(x + (at_[0] - x) * to(w) + (a - x) * w * 0.99, y + (at_[1] - y) * to(w) + (b - y) * w * 0.99) for (a, b), w in zip(ring, wear)]

    def reach(at, e):
        out = []
        for p, q in zip(inner, inner[1:] + inner[:1]):
            if (p[e] - at) * (q[e] - at) < 0:
                out.append(p[1 - e] + (q[1 - e] - p[1 - e]) * (at - p[e]) / (q[e] - p[e]))
        return (min(out), max(out)) if len(out) > 1 else None

    bark = on_oak(vec(0.255, 0.175, 0.105))
    gap = 0.118
    for j in range(-4, 5):
        u = x + 0.02 + gap * j
        r_ = reach(u, 0)
        if r_ and r_[1] - r_[0] > 0.03:
            tube(k.oak, [face.at(u + 0.004 * sin(3 * t), r_[0] - 0.01 + (r_[1] - r_[0] + 0.02) * t, -0.024) for t in np.linspace(0, 1, 4)], 0.0115, bark * g.uniform(0.75, 0.95), 6, 0.9, ends=False)
    low, high = min(b for _, b in inner), max(b for _, b in inner)
    for row, v in enumerate(np.arange(low + 0.008, high - 0.004, 0.0185)):
        r_ = reach(v, 1)
        if not r_ or r_[1] - r_[0] < 0.03 or row == 7:
            continue
        m = max(3, ceil((r_[1] - r_[0]) / (gap / 2.6)))
        tip = g.uniform(-0.012, 0.004, 2)
        if row in (2, 5):  # Some are broken off.
            tip[row == 5] += (0.45 if row == 2 else -0.5) * (r_[1] - r_[0]) * (1 if row == 2 else 1)
        path = []
        for t in np.linspace(0, 1, m + 1):
            a = r_[0] + tip[0] + (r_[1] - r_[0] + tip[1] - tip[0]) * t
            path.append(face.at(a, v + 0.0025 * sin(23 * a + row), -0.022 + 0.0135 * cos(pi * ((a - x - 0.02) / gap + row))))
        tube(k.oak, path, 0.0078 * g.uniform(0.85, 1.15), bark * vec(1, g.uniform(0.9, 1.0), g.uniform(0.8, 1.0)) * g.uniform(0.70, 1.20), 5, 1.0, 0.3)
    # Clay that still sits between them, and straw that sticks out of it.
    for _ in range(7):
        j = int(g.integers(n))
        q = spot(ring[j], wear[j] * g.uniform(0.55, 0.97), -0.019)
        h = f.on(turn=g.uniform(0, 360), pitch=g.uniform(40, 120))
        h.o = q
        lump(k, k.earthen, h, [(0.0, -0.010), (g.uniform(0.012, 0.022), 0.0), (0.0, 0.010)], clay * g.uniform(0.75, 1.05), 7, 0.5, 90 + _)
    for _ in range(26):
        j = int(g.integers(n))
        q = spot(ring[j], wear[j] * g.uniform(0.98, 1.04), -0.014)
        way = unit(f.at(x, y, 0) - q + f.way(g.normal() * 0.12, g.normal() * 0.12, 0.03))
        l, side = g.uniform(0.012, 0.040), unit(np.cross(way, f.z)) * 0.0011
        k.clay.brush = vec(0.30, 0.21, 0.095) * g.uniform(0.6, 1.1)
        k.clay.face([q - side, q + side, q + way * l + side * 0.5, q + way * l - side * 0.5], f.z, [(0, 0)] * 4)
    # From its corners the wall has cracked on.
    for j, l in ((3, 0.16), (13, 0.11), (20, 0.20), (31, 0.09)):
        q, way = np.array(ring[j % n]), unit(np.array(ring[j % n]) - (x, y)) + (0, 0.35)
        path = [q - unit(way) * 0.004]
        for _ in range(10):
            way = unit(way) + g.normal(0, 0.38, 2)
            path.append(path[-1] + unit(way) * l / 10)
        for i, (a, b) in enumerate(zip(path, path[1:])):
            o = np.array((a[1] - b[1], b[0] - a[0])) / np.linalg.norm(b - a)
            w0, w1 = 0.0014 * (1 - i / 10) + 0.0002, 0.0014 * (1 - (i + 1) / 10) + 0.0002
            if min(a[1], b[1]) > 0.15:
                k.clay.brush = clay * 0.40
                k.clay.face([face.at(*(a - o * w0), 0.0011), face.at(*(b - o * w1), 0.0011), face.at(*(b + o * w1), 0.0011), face.at(*(a + o * w0), 0.0011)], f.z, [(0, 0)] * 4)
    # What fell lies below: brown crumbs, dust, and a flake of the lime.
    for _ in range(13):
        a, b, r_ = x + g.normal(0, 0.15), 0.050 + abs(g.normal(0, 0.045)), g.uniform(0.0035, 0.012)
        h = f.on(a, 0.0, b, turn=g.uniform(0, 360))
        lump(k, k.earthen, h, [(r_, 0.0), (r_ * 0.8, r_ * 0.5), (0.0, r_ * 0.62)], (clay * g.uniform(0.8, 1.25)) if _ % 9 else vec(0.36, 0.28, 0.18), 5, 0.5, 120 + _)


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


def horseshoe(k, f):
    """Over the door, with its ends up, and one of its nails bent."""
    path = [f.at(0.058 * sin(a) * (1.0 if abs(a) < 1.9 else 0.90), -0.066 * cos(a), 0.006) for a in np.linspace(-2.45, 2.45, 15)]
    tube(k.iron, path, [0.010 + 0.003 * cos(a) for a in np.linspace(-2.45, 2.45, 15)], IRON * 3.0, 4, 0.45, pi / 4)
    for a in (-1.6, 1.5):
        k.pole(f.at(0.058 * sin(a), -0.066 * cos(a), 0.0), f.at(0.058 * sin(a) + 0.004, -0.066 * cos(a) + 0.006, 0.022), 0.003, IRON * 2, k.iron, 4, 1.0)


def pack(r):
    """In the corner: a bench that is a plank on two blocks. On it stand his sack and the blankets of the house."""
    k, g = r.k, r.r
    f = place(0.46, 0, 15.13, 90)  # X along the wall to the north, Z out into the room.
    f = f if f.z @ HOUSE.way(1, 0, 0) > 0 else place(0.46, 0, 14.19, -90)
    long, deep, top = 0.94, 0.27, 0.415
    k.oak.kind = 2
    for x in (0.10, long - 0.13):
        k.beam(f.at(x, 0.0, deep / 2), f.at(x + 0.01, top - 0.038, deep / 2), 0.17, 0.15, WORN * 0.55, up=f.x, chip=0.014, cut=0.3)
    plank(k, f, (0.0, long), (top - 0.040, top), (0.004, deep), WORN * 0.80, 0.009, worn=0.3)
    k.oak.kind = None
    k.solid(f, (0, long), (0, deep + 0.03), (0, top))
    # The sack has slid together against the wall, and its neck is tied with what was his strap.
    q = f.on(0.205, top, 0.135, turn=12)
    lump(k, k.sacking, q, [(0.0, 0.0), (0.135, 0.002), (0.166, 0.030), (0.160, 0.085), (0.132, 0.165), (0.092, 0.235), (0.058, 0.272), (0.036, 0.290), (0.040, 0.305), (0.066, 0.335), (0.052, 0.348), (0.0, 0.325)], CANVAS * 0.82, 20, 0.24, 401, 1.0, tone=lambda t: 0.82 + 0.24 * min(1.0, 1.6 * t))
    k.pole(q.at(0, 0.284, 0), q.at(0, 0.298, 0), 0.041, HEMP * 0.8, k.rope_batch, 9, 1.0, ends=False)
    strap = [(0.03, 0.292, 0.035), (0.07, 0.235, 0.095), (0.085, 0.13, 0.150), (0.07, 0.03, 0.160), (0.050, -0.030, 0.158), (0.042, -0.080, 0.160)]
    tube(k.hide, [q.at(*e) for e in strap], 0.013, vec(0.165, 0.080, 0.036), 4, 0.26, pi / 4)
    folded(k, k.wool, f.on(0.655, top + 0.002, 0.140, turn=-4), 0.42, 0.25, 0.088, vec(0.118, 0.120, 0.072), 150, 2)
    folded(k, k.linen, f.on(0.665, top + 0.088, 0.145, turn=9), 0.33, 0.22, 0.052, vec(0.46, 0.385, 0.265), 151, 2)
    # Reeds under the bench, bound in a bundle: with these Saint Maren was crowned, all four hundred of them.
    o = f.on(0.555, 0.055, 0.225, turn=-7)
    for j in range(24):
        a, d = g.uniform(0, 2 * pi), 0.046 * g.random() ** 0.5
        m = 0.62 * g.uniform(0.84, 1.08)
        ends = [o.at(-m / 2, d * sin(a), d * cos(a)), o.at(0.0, d * sin(a) * 0.9, d * cos(a) * 0.9), o.at(m / 2 + g.uniform(-0.03, 0.03), d * sin(a) * 1.15, d * cos(a) * 1.25)]
        tube(k.straw, ends, (0.0048, 0.0046, 0.0036), vec(0.38, 0.30, 0.135) * g.uniform(0.6, 1.25), 5)
    for x in (-0.17, 0.15):
        for e in (-0.005, 0.004):
            tube(k.rope_batch, [o.at(x + e, 0.049 * sin(a), 0.049 * cos(a)) for a in np.linspace(0, 2 * pi, 12)], 0.0036, MADDER * 0.9, 4, ends=False)
    # And a firkin of lye, where bones lie until they are clean.
    q = f.on(0.16, 0, 0.205, turn=30)
    tub(k, q, 0.105, 0.20, vec(0.27, 0.245, 0.175), 11)
    for x, z, y, turn, lean, l in ((0.035, 0.01, 0.150, 20, 62, 0.15), (-0.030, 0.025, 0.145, 130, 48, 0.13), (0.0, -0.045, 0.145, 250, 55, 0.14)):
        bone(k, q.on(x, y, z, turn=turn, roll=lean), l, 0.0095, 0.95)


def box(k, f, g):
    """A pedlar's box of thin pine, as wide as a man: rooms in it for what is sold by the piece, and in the lid a red cloth with badges sewn to it."""
    long, deep, high, t = 0.46, 0.255, 0.115, 0.009
    k.oak.kind = 6
    x0, x1, z0, z1 = -long / 2, long / 2, -deep / 2, deep / 2
    c = PINE * 0.82
    plank(k, f, (x0, x1), (0.0, high), (z1 - t, z1), c, 0.002, spread=0.05, worn=0.3)
    plank(k, f, (x0, x1), (0.0, high), (z0, z0 + t), c * 0.95, 0.002, spread=0.05, worn=0.3)
    for x in (x0, x1 - t):
        k.block(f, (x, x + t), (0.0, high), (z0 + t, z1 - t), c * 0.9, 0.002, m=k.oak, spread=0.05, worn=0.3)
    plank(k, f, (x0 + t, x1 - t), (0.004, 0.016), (z0 + t, z1 - t), c * 0.55, 0.001, spread=0.05, worn=0)
    rooms = [x0 + t, -0.085, 0.060, x1 - t]
    for x in rooms[1:-1]:
        k.block(f, (x - 0.003, x + 0.003), (0.016, 0.078), (z0 + t, z1 - t), c * 0.8, 0.001, m=k.oak, spread=0.05, worn=0.2)
    plank(k, f, (x0 + t, x1 - t), (0.016, 0.074), (-0.003, 0.003), c * 0.8, 0.001, spread=0.05, worn=0.2)
    # The lid leans back against the wall.
    h = f.on(0, high, z0 + 0.004, pitch=-103).on(0, 0, 0, roll=180)
    plank(k, h, (x0, x1), (-0.008, 0.0), (0.0, deep), c * 0.92, 0.002, spread=0.05, worn=0.3)
    for x, e in ((x0, 1), (x1 - 0.008, -1)):
        k.block(h, (x, x + 0.008), (0.0, 0.020), (0.0, deep), c * 0.9, 0.002, m=k.oak, spread=0.04, worn=0.3)
    plank(k, h, (x0 + 0.008, x1 - 0.008), (0.0, 0.020), (deep - 0.008, deep), c * 0.9, 0.002, spread=0.04, worn=0.3)
    k.oak.kind = None
    rag = [[h.at(x, 0.0016 + 0.0030 * abs(rough(x * 10, z * 10, 831)), z) for x in np.linspace(x0 + 0.012, x1 - 0.012, 12)] for z in np.linspace(0.010, deep - 0.014, 8)]
    surface(k.wool, rag, h.y, vec(0.185, 0.040, 0.030), grid(np.linspace(0, 0.24, 8), np.linspace(0, 0.43, 12)))
    for j in range(15):
        if j in (3, 9):  # Sold, and the thread hangs there.
            k.pole(h.at(x0 + 0.055 + 0.088 * (j % 5), 0.006, 0.060 + 0.070 * (j // 5)), h.at(x0 + 0.064 + 0.088 * (j % 5), 0.007, 0.046 + 0.070 * (j // 5)), 0.0006, HEMP, k.clay, 3, 1.0, ends=False)
            continue
        badge(k, h.on(x0 + 0.055 + 0.088 * (j % 5) + g.uniform(-0.007, 0.007), 0.006, 0.055 + 0.070 * (j // 5) + g.uniform(-0.006, 0.006), turn=g.normal(0, 11)), (0, 2, 1, 3, 0, 1, 0, 3, 2, 1, 2, 1, 3, 0, 2)[j], g.uniform(0.0185, 0.0230), 1.05)
    for x in (x0 + 0.09, x1 - 0.09):
        k.beam(f.at(x, high + 0.003, z0 + 0.030), f.at(x, high * 0.96, z0 - 0.002), 0.020, 0.003, vec(0.15, 0.075, 0.035), up=f.y, m=k.hide, chip=0)
    # What is in its rooms: little purses with a pinch of something in each, bones, splinters of a holy door, and a heap of badges.
    for j, (x, z, c_) in enumerate(((-0.185, 0.060, MADDER * 0.75), (-0.130, 0.075, OLD * 0.9), (-0.178, 0.095, WOAD * 1.3), (-0.118, 0.030, MADDER * 0.9), (-0.155, 0.030, MOSS * 0.9))):
        bundle(k, f.on(x, 0.018 + 0.010 * (j > 2), z, turn=50 * j, roll=g.uniform(-20, 20)), 0.021, c_, HEMP, 840 + j, k.wool, 8)
    for j in range(9):
        bone(k, f.on(-0.012 + g.uniform(-0.035, 0.035), 0.024 + 0.006 * (j // 3), 0.060 + g.uniform(-0.030, 0.030), turn=g.uniform(0, 180), roll=g.uniform(-9, 9)), g.uniform(0.045, 0.062), 0.0052)
    for j in range(13):
        a, o = g.uniform(-0.5, 0.5), f.on(0.140 + g.uniform(-0.020, 0.020), 0.020 + 0.0022 * j, 0.062 + g.uniform(-0.018, 0.018))
        k.pole(o.at(-0.040 * cos(a), 0, -0.040 * sin(a)), o.at(0.040 * cos(a), 0.002, 0.040 * sin(a)), 0.0042, WORN * g.uniform(0.35, 0.8), n=4, thin=0.5)
    for j in range(7):
        badge(k, f.on(-0.150 + g.uniform(-0.045, 0.045), 0.018 + 0.0035 * j, -0.062 + g.uniform(-0.030, 0.030), turn=g.uniform(0, 360), pitch=g.uniform(-16, 16), roll=g.uniform(-16, 16)), int(g.integers(4)), 0.0195, 0.9)
    # Strips of the old linen, rolled up, each tied with a red thread.
    for j, (x, z, r_) in enumerate(((-0.040, -0.085, 0.023), (0.010, -0.080, 0.020), (-0.015, -0.040, 0.021), (0.110, -0.085, 0.024), (0.165, -0.070, 0.021), (0.140, -0.035, 0.019))):
        q = f.on(x, 0.016 + r_, z, turn=g.uniform(-25, 25) + 90 * (j % 2), pitch=90)
        roll_(k, q, r_, 0.046, OLD * g.uniform(0.62, 0.95))


def roll_(k, f, r, long, colour):
    """A strip of linen rolled up, from its side. Y is its axis."""
    k.linen.shift = k.r.uniform(0, 1, 2)
    k.linen.brush = np.asarray(colour)
    k.lathe(k.linen, f, [(r * 0.90, -long / 2), (r, -long / 2 + 0.003), (r, long / 2 - 0.003), (r * 0.90, long / 2)], 11)
    for e in (-1, 1):  # The turns of it, seen from its end.
        rings = [(r * q, 0.0015 * (i % 2)) for i, q in enumerate((0.92, 0.62, 0.28))]
        for i, ((a, h), (b, d)) in enumerate(zip(rings, rings[1:])):
            k.linen.brush = np.asarray(colour) * (0.55 if i % 2 else 1.0)
            for c in range(7):
                p, q = 2 * pi * c / 7, 2 * pi * (c + 1) / 7
                k.linen.face([f.at(a * cos(p), e * (long / 2 - h), a * sin(p)), f.at(a * cos(q), e * (long / 2 - h), a * sin(q)), f.at(b * cos(q), e * (long / 2 - d), b * sin(q)), f.at(b * cos(p), e * (long / 2 - d), b * sin(p))], f.y * e, [(a, p * 0.01), (a, q * 0.01), (b, q * 0.01), (b, p * 0.01)])
    k.lathe(k.clay, f, [(r * 1.01, -0.0016), (r * 1.06, 0.0), (r * 1.01, 0.0016)], 12) if k.tint(k.clay, MADDER * 0.9, 0.0) is None else None


def make(r):
    squares(r.k)
    r.k.oak.kind = 0  # Fine in its grain, the frame of the window too.
    r.shell(floor=None, over=None, wall=None)
    r.k.oak.kind = None
    k = r.k
    faces = {side: Face(r, side, start) for side, start in (("front", 0.35), ("east", 1.30), ("end", 0.90), ("west", 1.75))}
    at = {side: r.w[side].at for side in faces}
    # The posts of each wall, and what has darkened it: soot over a candle, backs that lean, hands by the door and by the bed, wet by the tub.
    for side, posts, dark in (
        ("front", (0.085, 1.74, 2.98, 4.265), ()), ("east", (0.105, 3.265, 5.215), ()), ("end", (0.085, 4.265), ()),
        ("west", (0.085, 1.72, 3.20, 5.215), ((at["west"](13.45), 0.32, 0.36, 0.20),)),
    ):
        near = {"front": ((0.10, 1.60), (2.55, 2.95), (3.05, 4.35)), "east": ((3.345, 5.3),), "end": ((0.10, 1.9), (3.10, 4.35))}.get(side, ())
        faces[side].paint(posts, dark=dark, hole=broken(at["west"](13.02), 0.37) if side == "west" else None, near=near, lines=dict(front=(1.465, 1.505, *np.arange(0.80, 1.45, 0.07)), east=(0.79,)).get(side, ()), beams=[at[side](10.5 + 5.3 * (j + 0.5) / 7) for j in range(7)] if side in ("east", "west") else (), cols=list(np.arange(0.21, 0.86, 0.07)) if side == "front" else [at[side](v) for v in (BED[1] + 0.0005, BED[1] - BED[3] - 0.0005)] if side == "east" else ())
        timbers(r, side, posts)
    def of(kind, make, *args):
        k.oak.kind = kind
        make(*args)
        k.oak.kind = None

    floor(r)
    of(0, ceiling, r)
    of(7, big_bed, r)
    of(3, truckle, r)
    of(0, window, r)
    line(r)
    of(0, table, r)
    of(6, rough_stool, k, place(1.42, 0, 11.52, 20))
    chest(r)
    of(7, washstand, r)
    mat(k, place(2.20, 0, 13.74, -14), 1.12, 0.62)
    of(5, small_things, r, faces)
    on_the_walls(r, faces)
    pack(r)
    boot(k, place(1.72, 0, 12.60, 215), 0.20, vec(0.155, 0.092, 0.056), 0.62, 3)
    boot(k, place(2.02, 0.041, 12.98, 130).on(0, 0, 0, roll=84), 0.20, vec(0.148, 0.087, 0.054), 0.85, 5)
    clogs(k, place(3.42, 0, 15.62, 176), 1.0)
    basket(k, place(4.52, 0, 14.86, 0), 0.165, 0.20, handle=True)
    for j, (x, y, z, e, turn, lean) in enumerate(((0.055, 0.075, 0.030, 0.050, 20, 90), (-0.060, 0.080, 0.045, 0.044, 110, 90), (0.005, 0.085, -0.070, 0.047, 65, 80), (-0.010, 0.145, 0.010, 0.046, 160, 72))):
        roll_(k, place(4.52, 0, 14.86).on(x, y, z, turn=turn, pitch=lean), e, 0.095, SHEET * (0.95, 0.72, 0.86, 1.0)[j])
    # Marigolds, tansy and something that keeps the fleas away, under the joists.
    joist = lambda j: 10.5 + 5.3 * (j + 0.5) / 7
    for u, j, l, stalk, heads, n, s in ((2.06, 1, 0.43, vec(0.16, 0.17, 0.065), vec(0.40, 0.175, 0.045), 15, 1), (2.20, 1, 0.27, vec(0.17, 0.16, 0.07), vec(0.40, 0.285, 0.075), 13, 2), (1.57, 1, 0.37, vec(0.14, 0.16, 0.09), None, 14, 3)):
        herbs(k, HOUSE.at(u, r.high - 0.27, joist(j)), l, stalk, heads, int(n * 0.82), 220 + s)
    r.spot("lie", 2.45, 12.05, -90, seat=(3.72, 12.20), high=0.58)
    r.spot("lie", 2.45, 13.05, -90, seat=(3.70, 13.05), high=0.33)
    r.spot("sit", 1.55, 11.95, 180, seat=(1.42, 11.52), high=0.45)


# It has one window, to the west, behind a deep wall: what comes in goes further here than it does where there are two.
TONE = dict(day=58.0, way=90.0, even=0.110, evening=2.5, glare=3.2, about=1.0)
# Most of the day comes from a bright piece of sky, and lies on the floor before the window. From where, to where, its breadth and height, and how bright it is beside the rest.
BOUNCE = 0.06
CALM = (0.30, 4)  # The light from the window has an edge, and is to keep it.
SKIES = [(*SHINES, 0.45, 0.45, 195.0)]
# The bodies and the walls throw about more in the half by the door, where no flame burns.
FILL = [((1.5, 1.3, 11.8), 30_000), ((3.7, 1.3, 11.8), 30_000), ((1.5, 1.3, 14.4), 36_000), ((3.5, 1.3, 14.2), 44_000)]
FINE = dict(oak=0.34, plaster=0.42)
# Where the eye is, where it looks, and the angle from top to bottom: U, height over the floor, V.
VIEWS = dict(
    bed=((1.55, 1.55, 14.1), (4.3, 0.85, 12.0), 62), tree=((2.0, 1.5, 12.3), (4.8, 1.30, 12.25), 72), table=((1.75, 1.45, 12.15), (1.05, 0.85, 10.6), 60), line=((2.35, 1.55, 13.4), (0.5, 1.15, 13.2), 66),
    window=((1.75, 1.5, 12.1), (0.5, 1.2, 11.4), 62), chest=((2.75, 1.5, 14.2), (4.8, 0.85, 14.35), 62), pillow=((2.9, 1.5, 13.6), (4.3, 0.6, 12.4), 55), board=((1.25, 1.25, 11.25), (1.15, 0.78, 10.85), 62), saint=((1.30, 1.22, 11.12), (1.02, 0.92, 10.72), 46), box=((3.55, 1.22, 13.95), (4.62, 0.66, 14.28), 46), over=((3.2, 1.0, 12.3), (3.9, 2.4, 12.0), 75))
