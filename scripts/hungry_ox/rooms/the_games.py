"""Ede Rook's room of the Hungry Ox: the table for dice, the long board for coins, the merels, and she herself who sees it all.

Sea green, as the one who paints this house had it left over, and then thirty years of tallow and charcoal. The table for
dice is the capstan of a barge, and the lamp over the long board is an ox yoke. What people could not pay with hangs on
the wall behind Ede, each with its tally, until they come for it.
"""
from math import ceil, cos, hypot, pi, sin

import numpy as np
import pictures
from loft import lantern
from paint_games import GAP, PLACES, WIDE
from shell import *  # noqa: F403

pictures.add("gawood", 0.72)
pictures.add("games", 1.0)
# The things that lie in the one picture, and how many metres each of them covers there.
PARTS = dict(fortune=("wheel", 1.0), baize=("baize", 1.0), bone=("bone", 0.1), glaze=("glaze", 0.42), pewter=("pewter", 0.36), leather=("leather", 0.46), weave=("weave", 0.26),
             black=("black", 0.36), wool=("wool", 0.44), fleece=("fleece", 0.40), plait=("plait", 0.26), hemp=("hemp", 0.14), slate=("slate", 0.7), food=("food", 0.26))
pictures.KINDS.update({name: ("games", None) for name in PARTS})
FINE = dict(gawood=0.34, fortune=0.30, baize=0.16, wool=0.25, weave=0.25, leather=0.25, black=0.30)

# What a thing gives back of the light. The green is the colour that the room is known for.
DEEP, WASH, TRIM = vec(0.030, 0.088, 0.080), vec(0.150, 0.235, 0.170), vec(0.34, 0.27, 0.15)
PALE, HONEY_, DARK, RED_ELM = vec(0.31, 0.195, 0.10), vec(0.205, 0.108, 0.046), vec(0.082, 0.044, 0.022), vec(0.17, 0.072, 0.033)
FE, RUST, BRASS, TIN = vec(0.060, 0.056, 0.054), vec(0.11, 0.055, 0.032), vec(0.36, 0.23, 0.075), vec(0.30, 0.295, 0.28)
CHALK = vec(0.62, 0.61, 0.57)


class Patch(Marked):
    """A material that lies in a part of the picture of the room. It begins anew where that part ends, and its brush is the colour
    that the thing has, as with the pictures that repeat."""

    def __init__(self, kit, name, metres):
        super().__init__(1.0, kit)
        x, y, w, h = PLACES[name]
        self.corner, self.wide = vec(x + GAP, y + GAP) / WIDE, vec(w - 2 * GAP, h - 2 * GAP) / WIDE
        self.metres = metres * vec(1.0, (h - 2 * GAP) / (w - 2 * GAP))
        whole = pictures.even("games")
        self.own = whole
        self.by = whole / pictures.picture("games")[y + GAP:y + h - GAP, x + GAP:x + w - GAP].mean((0, 1))

    def put(self, points, normal, uv, normals, tones, by):
        brush, shift = self.brush, self.shift
        self.brush, self.shift = brush * by, np.zeros(2)
        super().face(points, normal, uv, normals, tones)
        self.brush, self.shift = brush, shift

    def face(self, points, normal, uv, normals=None, tones=None):
        q = np.asarray(uv, float) + self.shift * self.metres
        low = q.min(0)
        q = (q - low) * np.minimum(1, self.metres / np.maximum(np.ptp(q, 0), 1e-9))
        low = low - np.floor(low / self.metres) * self.metres
        low = np.minimum(low, self.metres - q.max(0))
        self.put(points, normal, self.corner + (q + low) / self.metres * self.wide, normals, tones, self.by)

    def lay(self, points, normal, uv, normals=None, tones=None, own=True):
        """A piece of the picture as it is painted: `uv` goes from 0 to 1 over the part."""
        self.put(points, normal, self.corner + np.asarray(uv, float) * self.wide, normals, tones, self.own if own else self.by)


smooth = lambda t: min(1.0, max(0.0, t)) ** 2 * (3 - 2 * min(1.0, max(0.0, t)))
blend = lambda a, b, t: np.asarray(a) * (1 - min(1.0, max(0.0, t))) + np.asarray(b) * min(1.0, max(0.0, t))


def wave(x, y, seed=0):
    return float(noise([(x, y, 0.37)], seed)[0])


# ------------------------------------------------------------------------------------------------- how things are made
def sheet(m, grid, way, tones=None, uv=None, back=0.0, behind=0.6):
    """A bent surface through points in rows, smooth, that looks the way of `way`. With `back` it has another side so far behind."""
    g = np.asarray(grid, float)
    a, b = np.gradient(g, axis=0, edge_order=1), np.gradient(g, axis=1, edge_order=1)
    n = np.cross(a, b)
    n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
    if n.mean((0, 1)) @ way < 0:
        n = -n
    if uv is None:
        down = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(g, axis=0), axis=2).mean(1))])
        over = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(g, axis=1), axis=2).max(0))])
        uv = [[(x, -y) for x in over] for y in down]
    rows, cols = g.shape[:2]
    for side in (1, -1) if back else (1,):
        h = g if side > 0 else g - n * back
        for i in range(rows - 1):
            for j in range(cols - 1):
                k = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
                t = [1.0 if tones is None else tones[a][b] for a, b in k]
                m.face([h[e] for e in k], sum(n[e] for e in k) * side, [uv[a][b] for a, b in k], [n[e] * side for e in k], t if side > 0 else [np.asarray(s) * behind for s in t])


def skin(m, rings, caps=(True, True), tones=None):
    """A closed hull through rings of points. `tones` has one for each ring."""
    g = np.asarray(rings, float)
    rows, n = g.shape[:2]
    a = np.gradient(g, axis=0, edge_order=1)
    b = np.roll(g, -1, 1) - np.roll(g, 1, 1)
    way = np.cross(a, b)
    way /= np.maximum(np.linalg.norm(way, axis=2, keepdims=True), 1e-9)
    out = g - g.mean(1, keepdims=True)
    if (way * out).sum() < 0:
        way = -way
    wide = np.linalg.norm(np.roll(g, -1, 1) - g, axis=2).mean(0)
    over = np.concatenate([[0], np.cumsum(wide)])
    down = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(g, axis=0), axis=2).mean(1))])
    tone = lambda i: 1.0 if tones is None else tones[i]
    for i in range(rows - 1):
        for j in range(n):
            k = (j + 1) % n
            m.face([g[i, j], g[i, k], g[i + 1, k], g[i + 1, j]], way[i, j] + way[i, k] + way[i + 1, j] + way[i + 1, k],
                   [(over[j], -down[i]), (over[j + 1], -down[i]), (over[j + 1], -down[i + 1]), (over[j], -down[i + 1])], [way[i, j], way[i, k], way[i + 1, k], way[i + 1, j]], [tone(i), tone(i), tone(i + 1), tone(i + 1)])
    for end, other, yes in ((0, 1, caps[0]), (-1, -2, caps[1])):
        if yes:
            o = g[end].mean(0) - g[other].mean(0)
            x = unit(g[end][0] - g[end].mean(0))
            z = np.cross(unit(o), x)
            m.face(list(g[end]), o, [((p - g[end][0]) @ x, (p - g[end][0]) @ z) for p in g[end]], tones=[np.asarray(tone(end)) * 0.9] * n)


def oval(f, a, b, n=8, y=0.0, start=0.0):
    """A ring in the plane of X and Z of a frame."""
    return [f.at(a * cos(t), y, b * sin(t)) for t in round_about(n, start)]


def tube(k, m, points, radii, base, n=6, spread=0.06, caps=(True, True), flat=1.0):
    """A bent round piece through points, with a radius at each."""
    k.tint(m, base, spread)
    p = [np.asarray(q, float) for q in points]
    radii = [radii] * len(p) if np.isscalar(radii) else radii
    rings, side = [], None
    for j, q in enumerate(p):
        way = unit(p[min(j + 1, len(p) - 1)] - p[max(j - 1, 0)])
        x = np.cross(way, UP if side is None else np.cross(side, way))
        if side is None and np.linalg.norm(x) < 0.1:
            x = np.cross(way, vec(1, 0, 0))
        side = unit(x) if side is None else unit(side - way * (side @ way))
        up = np.cross(side, way)
        rings.append([q + side * radii[j] * cos(t) + up * radii[j] * flat * sin(t) for t in round_about(n)])
    skin(m, rings, caps)


def plank(k, f, x, z, top, thick, base, wear=None, m=None, chip=0.007, cut=0.36, rough=0.004, spread=0.14, ends=True, skip_under=False):
    """A board of polished wood along the X of a frame. Its edges were never quite straight. `wear(x, z)` is what years have done to
    its colour there: a tone, or a colour of its own."""
    m = m or k.gawood
    k.tint(m, base, spread)
    r = k.r
    n = max(1, ceil((x[1] - x[0]) / cut))
    seed = int(r.integers(1 << 20))
    xs = np.linspace(x[0], x[1], n + 1)
    lo, hi = z
    c = min(chip, thick / 3, (hi - lo) / 4)
    rings = []
    for a in xs:
        l, h = lo + rough * wave(a * 1.7, 0.0, seed), hi + rough * wave(a * 1.7, 5.0, seed)
        y = top + rough * 0.4 * wave(a * 0.9, 9.0, seed)
        b = top - thick
        rings.append([(l + c, y), (h - c, y), (h, y - c), (h, b + c * 0.5), (h - c * 0.5, b), (l + c * 0.5, b), (l, b + c * 0.5), (l, y - c)])
    tone = (lambda a, b: 1.0) if wear is None else wear
    brush = m.brush
    run = [0.0]
    for p, q in zip(rings[0], rings[0][1:] + rings[0][:1]):
        run.append(run[-1] + hypot(q[0] - p[0], q[1] - p[1]))
    for i, (a, b) in enumerate(zip(xs, xs[1:])):
        for j in range(8):
            if skip_under and j == 4:
                continue
            e = (j + 1) % 8
            p, q, s, t = rings[i][j], rings[i][e], rings[i + 1][e], rings[i + 1][j]
            way = f.way(0, *{0: (1, 0), 1: (1, 1), 2: (0, 1), 3: (-1, 1), 4: (-1, 0), 5: (-1, -1), 6: (0, -1), 7: (1, -1)}[j])
            shade = 1.0 if j in (0, 1, 7) else 0.86
            m.face([f.at(a, p[1], p[0]), f.at(a, q[1], q[0]), f.at(b, s[1], s[0]), f.at(b, t[1], t[0])], way, [(run[j], -a), (run[j + 1], -a), (run[j + 1], -b), (run[j], -b)],
                   tones=[np.asarray(tone(u, w[0])) * shade for u, w in ((a, p), (a, q), (b, s), (b, t))])
    if ends:
        for a, ring, s in ((xs[0], rings[0], -1), (xs[-1], rings[-1], 1)):
            m.face([f.at(a, y, w) for w, y in ring], f.x * s, [(w, y * 0.3) for w, y in ring], tones=[np.asarray(tone(a, w)) * 0.55 for w, _ in ring])


def disc(k, m, f, r, high, thick, base, n=14, dish=0.0, wear=(1.0, 1.0), chip=0.008, under=True, wobble=0.0, spread=0.12):
    """A round board with its grain going one way, hollowed by whoever sat on it. `wear` is the tone in the middle and at the edge."""
    k.tint(m, base, spread)
    way = [(cos(t), sin(t)) for t in round_about(n, k.r.uniform(0, 1))]
    far = [1 + wobble * k.r.uniform(-1, 1) for _ in range(n)]
    ring = lambda s, y: [f.at(s * e * c, y, s * e * d) for (c, d), e in zip(way, far)]
    flat = lambda s: [(s * c, s * d) for c, d in way]
    a, b = r * 0.55, r - chip
    m.face(ring(a, high - dish), f.y, flat(a), tones=[wear[0]] * n)
    inner, outer, edge, low = ring(a, high - dish), ring(b, high), ring(r, high - chip), ring(r, high - thick)
    for j in range(n):
        e = (j + 1) % n
        (c, d), (g, h) = way[j], way[e]
        m.face([inner[j], outer[j], outer[e], inner[e]], f.y, [(a * c, a * d), (b * c, b * d), (b * g, b * h), (a * g, a * h)], tones=[wear[0], wear[1], wear[1], wear[0]])
        m.face([outer[j], edge[j], edge[e], outer[e]], f.way(c + g, 1.4, d + h), [(b * c, b * d), (r * c, r * d), (r * g, r * h), (b * g, b * h)], tones=[wear[1] * 1.15] * 4)
        w = 2 * pi * r / n
        m.face([edge[j], low[j], low[e], edge[e]], f.way(c + g, 0, d + h), [(0, -j * w), (thick, -j * w), (thick, -j * w - w), (0, -j * w - w)], [f.way(c, 0, d), f.way(c, 0, d), f.way(g, 0, h), f.way(g, 0, h)], [wear[1] * 0.8] * 4)
    if under:
        m.face(low, -f.y, flat(r), tones=[0.6] * n)


def strokes(k, f, lines, wide=0.004, colour=CHALK, y=0.0015):
    """Marks on a board: (x0, z0, x1, z1) in the plane of X and Z of a frame, which looks up. They are chalk, or cuts that are full of dirt."""
    m = k.clay
    for x0, z0, x1, z1 in lines:
        long = max(hypot(x1 - x0, z1 - z0), 1e-6)
        a, b = -(z1 - z0) / long * wide / 2, (x1 - x0) / long * wide / 2
        k.tint(m, colour, 0.12)
        s = k.r.uniform(0.6, 1.0)
        m.face([f.at(x0 - a, y, z0 - b), f.at(x0 + a, y, z0 + b), f.at(x1 + a * s, y, z1 + b * s), f.at(x1 - a * s, y, z1 - b * s)], f.y, [(0, 0)] * 4)


def fives(k, f, x, z, count, step=0.014, long=0.05, colour=CHALK, wide=0.004):
    """A score: strokes in fives along X."""
    out = []
    for j in range(count):
        five, one = divmod(j, 5)
        x0 = x + five * step * 6
        if one == 4:
            out.append((x0 - step * 0.6, z + long * 0.75, x0 + step * 3.7, z + long * 0.25))
        else:
            out.append((x0 + one * step + k.r.normal(0, 0.0015), z + k.r.uniform(0, 0.005), x0 + one * step + k.r.normal(0, 0.003), z + long * k.r.uniform(0.85, 1.05)))
    strokes(k, f, out, wide, colour)


def knot(k, at, r, base=HEMP * 0.6):
    f = place(0, 0, 0)
    f.o = np.asarray(at, float)
    k.tint(k.hemp, base, 0.1)
    k.lathe(k.hemp, f, [(r * 0.3, -r * 0.7), (r, -r * 0.3), (r * 0.9, r * 0.4), (r * 0.3, r * 0.8)], 6)


# ------------------------------------------------------------------------------------------------- what one drinks from
def handle(k, m, f, r, y0, y1, out, thick, base, n=5):
    """A bent ear on the side of X."""
    pts = [f.at(r - 0.004 + out * sin(pi * t) ** 0.7, y0 + (y1 - y0) * t, 0) for t in np.linspace(0, 1, 7)]
    tube(k, m, pts, thick, base, n, caps=(False, False), flat=1.5)


def ale(k, f, r, y, colour=vec(0.085, 0.038, 0.012), foam=False):
    k.tint(k.clay, vec(0.42, 0.33, 0.20) if foam else colour, 0.08)
    ring = [f.at(r * cos(t), y, r * sin(t)) for t in round_about(10)]
    k.clay.face(ring, f.y, [(0, 0)] * 10)


def tankard(k, f, r=0.046, high=0.13, base=None, full=0.7, lid=False, n=11):
    """A mug of staves, as the cooper makes them from what is left over."""
    base = HONEY_ * 0.9 if base is None else base
    m = k.gawood
    at = lambda s, t, y: f.at(s * cos(t), y, s * sin(t))
    for j in range(n):
        a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
        k.tint(m, base, 0.20)
        way = f.way(cos((a + b) / 2), 0.05, sin((a + b) / 2))
        g = 0.03
        m.face([at(r * 1.10, a + g, 0), at(r * 1.10, b - g, 0), at(r * 0.94, b - g, high), at(r * 0.94, a + g, high)], way, [(0, 0), (0.03, 0), (0.03, -high), (0, -high)], tones=[0.7, 0.7, 1.1, 1.1])
        m.face([at(r * 0.94, a, high), at(r * 0.94, b, high), at(r * 0.80, b, high), at(r * 0.80, a, high)], f.y, [(0, 0), (0.03, 0), (0.03, 0.01), (0, 0.01)], tones=[1.2] * 4)
        m.face([at(r * 0.80, a, high), at(r * 0.80, b, high), at(r * 0.84, b, high * 0.3), at(r * 0.84, a, high * 0.3)], -way, [(0, 0), (0.03, 0), (0.03, high), (0, high)], tones=[0.8, 0.8, 0.4, 0.4])
    for t in (0.16, 0.72):
        s = r * (1.10 - 0.16 * t) + 0.0015
        k.tint(k.gawood, DARK * 1.3, 0.1)
        k.lathe(k.gawood, f, [(s, high * t - 0.007), (s + 0.002, high * t), (s, high * t + 0.007)], n)
    if full:
        ale(k, f, r * 0.82, high * (0.3 + 0.62 * full), foam=full > 0.9)
    k.beam(f.at(r * 1.02, high * 0.80, 0), f.at(r * 1.95, high * 0.74, 0), 0.018, 0.016, base * 0.9, m=m, chip=0.003)
    k.beam(f.at(r * 1.06, high * 0.24, 0), f.at(r * 1.85, high * 0.34, 0), 0.018, 0.016, base * 0.9, m=m, chip=0.003)
    k.beam(f.at(r * 1.84, high * 0.28, 0), f.at(r * 1.90, high * 0.84, 0), 0.018, 0.016, base * 0.9, up=f.x, m=m, chip=0.003)


def beaker(k, f, r=0.040, high=0.105, base=CLAY, full=0.6, ear=True, m=None):
    """A mug of clay or of pewter with a belly, glazed as far as the potter could hold it."""
    m = m or k.glaze
    k.tint(m, base, 0.14)
    k.lathe(m, f, [(r * 0.80, 0), (r * 0.84, high * 0.08), (r * 1.08, high * 0.34), (r * 1.0, high * 0.66), (r * 0.94, high * 0.94), (r * 0.99, high), (r * 0.90, high), (r * 0.86, high * 0.9), (r * 0.94, high * 0.45)], 11)
    k.tint(k.clay, base * 0.3, 0.1)
    k.lathe(k.clay, f, [(r * 0.94, high * 0.45), (0.0, high * 0.42)], 9)
    if full:
        ale(k, f, r * 0.9, high * (0.45 + 0.45 * full))
    if ear:
        handle(k, m, f, r * 0.98, high * 0.24, high * 0.84, r * 0.62, r * 0.13, base)


def crock(k, f, r=0.085, high=0.25, base=CLAY, n=14, glazed=None, ear=True):
    """A jug with a broad belly and a lip that has been chipped. The glaze ends where the potter held it."""
    m = k.glaze
    rows = [(r * 0.66, 0), (r * 0.72, high * 0.03), (r * 0.99, high * 0.27), (r, high * 0.42), (r * 0.82, high * 0.64), (r * 0.56, high * 0.79), (r * 0.58, high * 0.92), (r * 0.66, high), (r * 0.58, high * 0.99), (r * 0.48, high * 0.80), (0.0, high * 0.6)]
    low = 3
    k.tint(m, base, 0.1)
    k.lathe(m, f, rows[:low + 1], n)
    k.tint(m, base if glazed is None else glazed, 0.06)
    k.lathe(m, f, rows[low:], n)
    if ear:
        handle(k, m, f, r * 0.72, high * 0.44, high * 0.93, r * 0.62, r * 0.13, base if glazed is None else glazed, 6)
    # The lip that it pours with.
    k.tint(m, base if glazed is None else glazed, 0.05)
    a, b = r * 0.60, high
    m.face([f.at(-a * 0.8, b, a * 0.55), f.at(-a * 0.8, b, -a * 0.55), f.at(-a * 1.75, b + 0.012, 0)], f.y, [(0, 0), (0.03, 0), (0.015, 0.03)])
    for s in (-1, 1):
        m.face([f.at(-a * 0.8, b, s * a * 0.55), f.at(-a * 1.75, b + 0.012, 0), f.at(-a * 0.85, b * 0.90, 0)], f.way(-0.3, -0.5, s), [(0, 0), (0.03, 0), (0.015, 0.03)])


def penny(k, f, r=0.0125, face=0, base=None):
    """A worn penny, or a spark as they say here."""
    m, n, h = k.bone, 9, 0.0022
    m.brush = vec(1.25, 1.1, 0.9) * k.r.uniform(0.5, 0.95) if base is None else base
    ring = [(cos(t), sin(t)) for t in round_about(n, k.r.uniform(0, 1))]
    y = (288 + 48 * face + 24) / 400
    m.lay([f.at(r * a, h, r * b) for a, b in ring], f.y, [(0.5 + 0.40 * a, y + 0.0575 * b) for a, b in ring])
    for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]):
        m.lay([f.at(r * a, 0, r * b), f.at(r * c, 0, r * d), f.at(r * c, h, r * d), f.at(r * a, h, r * b)], f.way(a + c, 0, b + d), [(0.1, y)] * 4, tones=[0.7] * 4)


def pennies(k, f, count, face=0):
    """A pile that somebody has straightened with two fingers."""
    for j in range(count):
        penny(k, f.on(k.r.normal(0, 0.0012), 0.0022 * j, k.r.normal(0, 0.0012)), 0.0125 * k.r.uniform(0.94, 1.04), face)


def die(k, f, size=0.0165, up=6, tone=1.0):
    """A die of bone. Opposite faces make seven, for Ede looks at them every night."""
    m, s = k.bone, size / 2
    m.brush = vec(1.25, 1.1, 0.88) * tone * k.r.uniform(0.85, 1.05)
    side = {1: 2, 2: 3, 3: 1, 4: 5, 5: 4, 6: 3}[up]
    other = ({1, 2, 3, 4, 5, 6} - {up, 7 - up, side, 7 - side})
    front = min(other)
    c = s * 0.80
    for number, way, a, b in ((up, f.y, f.x, f.z), (7 - up, -f.y, f.x, f.z), (side, f.x, f.y, f.z), (7 - side, -f.x, f.y, f.z), (front, f.z, f.x, f.y), (7 - front, -f.z, f.x, f.y)):
        o = f.o + f.y * s + way * s
        y = (48 * (number - 1) + 24) / 400
        m.lay([o + a * p * c + b * q * c for p, q in ((-1, -1), (1, -1), (1, 1), (-1, 1))], way, [(0.5 + 0.30 * p, y + 0.050 * q) for p, q in ((-1, -1), (1, -1), (1, 1), (-1, 1))])
    # Its edges are worn round.
    axes = (f.x, f.y, f.z)
    o = f.o + f.y * s
    for i in range(3):
        u, v, w = axes[i], axes[(i + 1) % 3], axes[(i + 2) % 3]
        for p in (-1, 1):
            for q in (-1, 1):
                m.lay([o + v * p * s + w * q * c - u * c, o + v * p * s + w * q * c + u * c, o + v * p * c + w * q * s + u * c, o + v * p * c + w * q * s - u * c], v * p + w * q, [(0.3, 0.985)] * 4, tones=[1.08] * 4)
    for p in (-1, 1):
        for q in (-1, 1):
            for t in (-1, 1):
                m.lay([o + axes[0] * p * s + axes[1] * q * c + axes[2] * t * c, o + axes[0] * p * c + axes[1] * q * s + axes[2] * t * c, o + axes[0] * p * c + axes[1] * q * c + axes[2] * t * s], axes[0] * p + axes[1] * q + axes[2] * t, [(0.3, 0.985)] * 3, tones=[1.1] * 3)


def cup(k, f, r=0.038, high=0.095, base=vec(0.13, 0.062, 0.030)):
    """A cup of boiled leather for the dice, sewn down one side."""
    m = k.leather
    k.tint(m, base, 0.12)
    k.lathe(m, f, [(r * 0.86, 0), (r * 0.9, high * 0.06), (r * 0.96, high * 0.5), (r * 1.06, high * 0.95), (r * 1.06, high), (r * 0.98, high), (r * 0.88, high * 0.5)], 12)
    k.tint(m, base * 0.4, 0.05)
    k.lathe(m, f, [(r * 0.88, high * 0.5), (0.0, high * 0.1)], 10)
    k.tint(k.clay, vec(0.30, 0.22, 0.12), 0.05)
    for j in range(6):
        y = high * (0.12 + 0.14 * j)
        s = r * (0.92 + 0.13 * y / high) + 0.001
        k.clay.face([f.at(s, y, -0.004), f.at(s, y + 0.002, 0.004), f.at(s, y + 0.005, 0.004), f.at(s, y + 0.003, -0.004)], f.x, [(0, 0)] * 4)


# ------------------------------------------------------------------------------------------------- what one sits on
def stool(k, f, high=0.47, r=0.165, base=None, legs=3, kind="round", mended=False):
    """Three legs wedged into a slab. No two of them came from the same hand."""
    base = HONEY_ if base is None else base
    q = k.r
    if kind == "round":
        disc(k, k.gawood, f, r, high, q.uniform(0.034, 0.05), base, 13, 0.008, (1.22, 0.92), wobble=0.012)
    else:
        for s in (-1, 1):
            plank(k, f, (-r * 1.12, r * 1.12), sorted((s * 0.003, s * r * 0.86)), high, 0.036, base, lambda x, z: 1.18 - 0.5 * abs(x) / r * (abs(z) / r + 0.3), cut=0.2)
    turn = q.uniform(0, 6)
    feet = []
    for j in range(legs):
        a = 2 * pi * j / legs + turn
        foot, head = f.at(r * 1.14 * cos(a), 0, r * 1.14 * sin(a)), f.at(r * 0.60 * cos(a), high - 0.03, r * 0.60 * sin(a))
        mid = foot + (head - foot) * 0.45
        k.tint(k.gawood, base * 0.72, 0.16)
        tube(k, k.gawood, [foot, foot + (head - foot) * 0.2, mid, head], [0.013, 0.017, 0.020, 0.015], base * 0.72 * q.uniform(0.85, 1.1), 7)
        # Where the leg comes up through the seat, with its wedge.
        if kind == "round":
            disc(k, k.gawood, f.on(r * 0.56 * cos(a), high - 0.0035, r * 0.56 * sin(a)), 0.014, 0.0, 0.004, base * 0.55, 8, under=False, chip=0.001)
        feet.append(mid - (head - foot) * 0.14)
    if legs == 4 or q.random() < 0.5:
        for a, b in zip(feet, feet[1:] + feet[:1]):
            k.pole(a, b, 0.0095, base * 0.62, k.gawood, 6, 1.0, ends=False)
    if mended:
        a = 2 * pi / legs + turn
        foot, head = f.at(r * 1.14 * cos(a), 0, r * 1.14 * sin(a)), f.at(r * 0.60 * cos(a), high - 0.03, r * 0.60 * sin(a))
        way = head - foot
        k.pole(foot + way * 0.30 + f.way(0.02, 0, 0.012), foot + way * 0.62 + f.way(0.016, 0, 0.01), 0.011, PALE, k.gawood, 5, 1.0)
        for t in (0.34, 0.37, 0.40, 0.53, 0.56, 0.59):
            k.pole(foot + way * t, foot + way * (t + 0.024), 0.031, HEMP * 0.55, k.rope_batch, 7, 1.0, ends=False)
    k.drum(f, r, (0, high))


def bench(k, f, long, high=0.46, deep=0.32, base=None, wear=(), wall=False, split=False):
    """A slab on two feet, shiny where people sit. X is its length."""
    base = HONEY_ * 0.9 if base is None else base
    shine = lambda x, z: 0.74 + sum(0.62 * np.exp(-(((x - c) / 0.20) ** 2)) for c in wear) * (1 if z > -deep * 0.2 else 0.8)
    if split:
        plank(k, f, (-long / 2, long / 2), (-deep / 2, -0.004), high, 0.05, base, shine)
        plank(k, f, (-long / 2 - 0.02, long / 2 - 0.03), (0.004, deep / 2), high - 0.003, 0.05, base * 1.12, shine)
    else:
        plank(k, f, (-long / 2, long / 2), (-deep / 2, deep / 2), high, 0.055, base, shine, rough=0.008)
    n = max(2, round(long / 1.5))
    for j in range(n):
        x = -long / 2 + 0.24 + (long - 0.48) * j / (n - 1)
        # A board on end, with an arch cut out of its foot.
        g = f.on(x, 0, 0)
        for s in (-1, 1):
            k.beam(g.at(0, 0, s * deep * 0.40), g.at(0, high - 0.05, s * deep * 0.27), deep * 0.26, 0.042, base * 0.62, up=f.x, m=k.gawood, chip=0.006, ends=False)
        k.beam(g.at(0, high - 0.16, -deep * 0.34), g.at(0, high - 0.16, deep * 0.34), 0.20, 0.040, base * 0.58, up=f.x, m=k.gawood, chip=0.004, ends=False)
    k.beam(f.at(-long / 2 + 0.2, high - 0.15, 0), f.at(long / 2 - 0.2, high - 0.15, 0), 0.035, 0.07, base * 0.6, m=k.gawood, chip=0.006)
    k.solid(f, (-long / 2, long / 2), (-deep / 2, deep / 2), (0, high))


def cushion(k, f, a, b, high, base, m=None, n=7, dent=0.35, stripes=None):
    """A sack of wool or chaff that has been sat on. Its corners stand out."""
    m = m or k.wool
    edge = lambda t: max(0.0, 1 - abs(2 * t - 1) ** 2.6) ** 0.55
    seed = int(k.r.integers(1 << 20))
    pull = lambda s, t: 1 - 0.10 * sin(pi * t) * (1 - abs(2 * s - 1)) * 0
    k.tint(m, base, 0.06)
    for side in (1, -1):
        g, tone = [], []
        for i in range(n + 1):
            s = i / n
            g.append([])
            tone.append([])
            for j in range(n + 1):
                t = j / n
                puff = edge(s) * edge(t) * (1 - (dent * sin(pi * s) ** 2 * sin(pi * t) ** 2 if side > 0 else 0)) * (1 + 0.10 * wave(3 * s, 3 * t, seed))
                inx, inz = 1 - 0.09 * sin(pi * t), 1 - 0.09 * sin(pi * s)
                y = high * 0.42 + (high * 0.62 if side > 0 else -high * 0.42) * puff
                g[-1].append(f.at((s - 0.5) * a * inx, y, (t - 0.5) * b * inz))
                c = 1.0 - 0.28 * (1 - puff)
                if stripes is not None and int(t * 7.999) % 3 == 1:
                    c = c * np.asarray(stripes) / np.asarray(base)
                tone[-1].append(c)
        sheet(m, g, f.y * side, tone)


def pelt(k, f, a, b, drop=0.0, base=vec(0.50, 0.43, 0.30), lie=0.03, n=(9, 7)):
    """A sheepskin. X is its length, and past Z = b / 2 - drop it hangs over the edge."""
    seed = int(k.r.integers(1 << 20))
    k.tint(k.fleece, base, 0.06)
    g, tone = [], []
    for i in range(n[0] + 1):
        s = i / n[0] * 2 - 1
        g.append([])
        tone.append([])
        for j in range(n[1] + 1):
            t = j / n[1] * 2 - 1
            # Legs at the four corners, a neck at one end.
            reach = 1 - 0.16 * (1 - abs(t)) * (1 if s > 0 else 0.3) - 0.13 * cos(pi * s) * abs(t) + 0.05 * wave(2 * s, 2 * t, seed)
            x, z = s * a / 2 * reach, t * b / 2 * (1 - 0.16 * (1 - abs(s) ** 2) + 0.05 * wave(2 * t + 7, 2 * s, seed))
            over = z - (b / 2 - drop)
            y = lie * (1 - max(abs(s), abs(t)) ** 4) + 0.010 * wave(7 * s, 7 * t, seed) + 0.006
            p = (x, y, z) if drop == 0 or over < 0 else (x, y - over * 0.95, b / 2 - drop + 0.02 + 0.10 * min(over, 0.1))
            g[-1].append(f.at(*p))
            tone[-1].append(0.82 + 0.3 * wave(5 * s, 5 * t, seed + 1) + 0.12 * (1 - abs(t)))
    sheet(k.fleece, g, f.y + f.z * 0.3, tone)


# ------------------------------------------------------------------------------------------------- what one wears
def cloak(k, f, long=1.1, wide=0.44, base=vec(0.06, 0.055, 0.06), m=None, hood=True, n=30, folds=None):
    """A cloak that hangs by its neck from a peg. Everything falls from there in folds as deep as a hand, and one side of it always hangs
    lower than the other."""
    m = m or k.weave
    q = k.r
    turn, seed = q.uniform(0, 6), int(q.integers(1 << 20))
    k.tint(m, base, 0.08)
    rows = (0.0, 0.035, 0.09, 0.17, 0.28, 0.42, 0.58, 0.74, 0.88, 1.0)
    folds, lean, low = folds or q.uniform(3.6, 5.2), q.uniform(-0.10, 0.10), q.uniform(-0.07, 0.07)
    # Each fold has a width of its own.
    way = np.cumsum([0.0] + [min(2.0, max(0.3, 1 + 0.75 * wave(1.7 * i * folds / n, 0.3, seed))) for i in range(n)])
    way = way / way[-1]
    g, tone = [], []
    for t in rows:
        g.append([])
        tone.append([])
        broad = 0.16 + 0.52 * min(1.0, t / 0.20) ** 0.8 + 0.32 * t
        for i in range(n + 1):
            s = i / n
            a = 2 * pi * folds * way[i] + turn + 0.7 * wave(2.2 * t, 3 * s, seed + 1)
            fold = sin(a) * (1 - 0.25 * sin(a) ** 2)
            body = max(0.0, 1 - (2 * s - 1) ** 2) ** 0.5
            deep = (0.012 + 0.036 * min(1.0, t / 0.25) + 0.012 * t) * (0.35 + 0.65 * body)
            x = (s - 0.5) * wide * broad * (1 + 0.10 * lean * (1 if s > 0.5 else -1)) + lean * 0.35 * long * t * 0.5 + 0.010 * cos(a)
            z = 0.030 + (0.045 + 0.055 * min(1.0, t / 0.3)) * body + deep * fold
            y = 0.012 - long * t * (1 + low * (2 * s - 1)) - 0.085 * abs(2 * s - 1) ** 1.5 * min(1.0, t / 0.10) * (1 - 0.6 * t) + (0.016 * fold + 0.020 * wave(4 * s, 0, seed + 2)) * (t == 1)
            g[-1].append(f.at(x, y, max(0.010, z)))
            mud = smooth((t - 0.78) / 0.22) * (0.55 + 0.45 * wave(5 * s, 1, seed))
            tone[-1].append((0.80 + 0.38 * fold) * (1 - 0.35 * mud) * (0.80 + 0.20 * min(1.0, t / 0.15)))
    sheet(m, g, f.z, tone)
    if hood:
        # It lies folded over in front, with its point down.
        k.tint(m, base * 1.05, 0.05)
        g, tone, side = [], [], q.uniform(-0.03, 0.03)
        for i in range(8):
            t = i / 7
            g.append([])
            tone.append([])
            for j in range(15):
                s = j / 14 * 2 - 1
                half = 0.035 + 0.115 * sin(pi * min(1.0, 0.18 + 0.62 * t)) * (1 - 0.25 * t)
                fold = sin(3.2 * pi * abs(s) + 5 * t + turn)
                y = 0.014 - (0.30 - 0.15 * abs(s) ** 1.4) * t
                z = 0.055 + (0.045 + 0.075 * sin(pi * min(1, 0.25 + 0.6 * t))) * (1 - s * s) ** 0.6 + 0.012 * fold * t
                g[-1].append(f.at(s * half + side * t, y, z))
                tone[-1].append(0.86 + 0.26 * fold * min(1, 2 * t) - 0.25 * (i == 7))
        sheet(m, g, f.z, tone)


def hat(k, f, r=0.17, base=vec(0.075, 0.055, 0.04), band=None, m=None, crown=0.11, sag=0.03, torn=0.0):
    """A hat of felt or straw, with its crown along Y."""
    m = m or k.wool
    k.tint(m, base, 0.06)
    turn, n = k.r.uniform(0, 6), 18
    c = r * 0.50
    def brim(t, s):
        y = -sag * ((s - c) / (r - c)) * (0.6 + 0.4 * sin(2 * t + turn)) if s > c else 0.0
        e = s if s < r - 1e-6 or not torn else s * (1 - torn * smooth(sin(t) * 2.4))
        return f.at(e * cos(t), y, e * sin(t) * 0.94)
    at = round_about(n)
    rings = [[brim(t, r) for t in at], [brim(t, r * 0.78) for t in at], [brim(t, c * 1.05) for t in at], [f.at(c * 0.98 * cos(t), crown * 0.45, c * 0.93 * sin(t)) for t in at],
             [f.at(c * 0.90 * cos(t), crown * 0.86, c * 0.83 * sin(t)) for t in at], [f.at(c * 0.55 * cos(t), crown * (1.02 - 0.06 * abs(sin(t))), c * 0.45 * sin(t)) for t in at]]
    for a, b, up in zip(rings, rings[1:], (1, 1, 0, 0, 1)):
        for j in range(n):
            e = (j + 1) % n
            o = f.way(cos(at[j]), 0.25, sin(at[j])) if not up else f.y
            w = f.way(cos(at[e]), 0.25, sin(at[e])) if not up else f.y
            s = 2 * pi * r / n
            m.face([a[j], a[e], b[e], b[j]], o + w, [(j * s, 0), (j * s + s, 0), (j * s + s, 0.06), (j * s, 0.06)], [o, w, w, o], [0.85, 0.85, 1.05, 1.05])
    m.face(rings[-1], f.y, [(c * cos(t), c * sin(t)) for t in at])
    m.face(rings[0], -f.y, [(r * cos(t), r * sin(t)) for t in at], tones=[0.55] * n)
    if band is not None:
        k.tint(k.leather, band, 0.05)
        k.lathe(k.leather, f, [(c * 1.02, 0.004), (c * 1.01, 0.022)], n)


def boot(k, f, high=0.34, base=vec(0.085, 0.048, 0.028), lean=0.0, slump=1.0):
    """A boot that has been worn through three winters. Its toe is along Z."""
    m = k.leather
    k.tint(m, base, 0.06)
    seed = int(k.r.integers(1 << 20))
    rings = []
    for t, a, b, z in ((1.0, 0.062, 0.070, -0.035), (0.97, 0.058, 0.066, -0.035), (0.80, 0.056, 0.064, -0.03), (0.62, 0.050, 0.060, -0.022), (0.48, 0.047, 0.055, -0.03), (0.34, 0.042, 0.052, -0.03), (0.20, 0.043, 0.060, -0.025), (0.06, 0.040, 0.060, -0.03)):
        side = lean * t * t * 0.16 + 0.012 * slump * wave(t * 6, 0, seed)
        rings.append([f.at(side + a * cos(q), high * t + 0.02 * slump * sin(q) * (t > 0.9), z + b * sin(q)) for q in round_about(10)])
    skin(m, rings, (False, False))
    k.tint(k.clay, SOOT * 0.8, 0.05)
    k.clay.face([p - f.y * 0.03 for p in rings[1]], f.y, [(0, 0)] * 10)
    k.tint(m, base * 0.9, 0.05)
    foot = []
    for z, a, h in ((-0.095, 0.022, 0.045), (-0.085, 0.036, 0.075), (-0.03, 0.040, 0.115), (0.03, 0.042, 0.105), (0.08, 0.046, 0.072), (0.13, 0.043, 0.056), (0.165, 0.030, 0.045), (0.178, 0.012, 0.030)):
        foot.append([f.at(a * cos(q), max(0.004, h * 0.48 + h * 0.52 * sin(q)), z) for q in round_about(10, 0.3)])
    skin(m, foot)
    k.tint(m, base * 0.4, 0.05)
    for a, b in zip(foot[1:-1], foot[2:-1]):
        pass
    ring = [(0.024, -0.098), (0.040, -0.08), (0.043, -0.02), (0.048, 0.07), (0.046, 0.13), (0.030, 0.172), (0.0, 0.185)]
    ring = ring + [(-x, z) for x, z in ring[-2::-1]]
    m.face([f.at(x, 0.009, z) for x, z in ring], f.y, ring, tones=[0.7] * len(ring))
    for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]):
        m.face([f.at(a, 0, b), f.at(c, 0, d), f.at(c, 0.009, d), f.at(a, 0.009, b)], f.way(a + c, 0, b + d - 0.07), [(0, 0), (0.03, 0), (0.03, 0.01), (0, 0.01)], tones=[0.6] * 4)


def glove(k, f, base=vec(0.16, 0.095, 0.05), side=1):
    """A glove that lies on its back, as the hand left it. Its fingers are along Z."""
    m = k.leather
    k.tint(m, base, 0.08)
    rings = [[f.at(a * cos(q), 0.012 + h * sin(q), z) for q in round_about(8)] for z, a, h in ((-0.13, 0.048, 0.010), (-0.09, 0.040, 0.010), (-0.05, 0.034, 0.012), (0.0, 0.042, 0.014), (0.045, 0.041, 0.011))]
    skin(m, rings, (True, True))
    for j in range(4):
        x = 0.030 - 0.020 * j
        long = (0.060, 0.072, 0.068, 0.050)[j]
        tube(k, m, [f.at(x, 0.012, 0.035), f.at(x * 1.15, 0.018 + 0.004 * (j % 2), 0.045 + long * 0.55), f.at(x * 1.25, 0.008, 0.045 + long)], [0.011, 0.0105, 0.007], base, 6)
    tube(k, m, [f.at(side * 0.034, 0.012, -0.02), f.at(side * 0.062, 0.014, 0.012), f.at(side * 0.070, 0.010, 0.040)], [0.012, 0.011, 0.007], base, 6)


def purse(k, f, size=0.06, base=vec(0.15, 0.075, 0.035), cord=True):
    """A bag of leather drawn together with a cord. It stands or hangs by its neck along Y."""
    seed = int(k.r.integers(1 << 20))
    k.tint(k.leather, base, 0.06)
    rows = [(0.55, 0.0), (0.95, 0.12), (1.06, 0.45), (0.92, 0.85), (0.52, 1.22), (0.26, 1.42), (0.44, 1.66), (0.52, 1.74)]
    skin(k.leather, [[f.at(size * a * (1 + 0.09 * sin(5 * q + 2 * y) * min(1.0, y)) * cos(q), size * y, size * a * (1 + 0.09 * sin(5 * q + 2 * y) * min(1.0, y)) * 0.86 * sin(q)) for q in round_about(13)] for a, y in rows], (True, True))
    if cord:
        k.tint(k.hemp, HEMP * 0.4, 0.05)
        k.lathe(k.hemp, f, [(size * 0.29, size * 1.36), (size * 0.33, size * 1.42), (size * 0.29, size * 1.48)], 9)


# ------------------------------------------------------------------------------------------------- casks and iron
def cask(k, f, r, high, base, n=18, hoops=(0.07, 0.24, 0.76, 0.93), solid=True, head=True, belly=0.13, sunk=0.03):
    """A cask of staves. Each of them has a colour of its own, and its heads lie a thumb down."""
    m = k.gawood
    ys = np.linspace(0, 1, 7)
    wide = lambda t: r * (1 - belly * (2 * t - 1) ** 2)
    for j in range(n):
        a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
        k.tint(m, base, 0.22)
        for s, t in zip(ys, ys[1:]):
            lean = (wide(s) - wide(t)) / (high * (t - s))
            o, p = f.way(cos(a), lean, sin(a)), f.way(cos(b), lean, sin(b))
            g = 0.012
            q = [f.at(wide(y) * cos(c), high * y, wide(y) * sin(c)) for y, c in ((s, a + g), (s, b - g), (t, b - g), (t, a + g))]
            m.face(q, o + p, [(0, -s * high), (2 * pi * r / n, -s * high), (2 * pi * r / n, -t * high), (0, -t * high)], [o, p, p, o], [0.8 if y in (0, 1) else 1.0 for y in (s, s, t, t)])
        for y, s in ((0, -1), (1, 1)):
            m.face([f.at(c * cos(e), high * y, c * sin(e)) for c, e in ((wide(y), a), (wide(y), b), (wide(y) - 0.022, b), (wide(y) - 0.022, a))], f.y * s, [(0, 0), (0.1, 0), (0.1, 0.02), (0, 0.02)], tones=[1.1] * 4)
            m.face([f.at((wide(y) - 0.022) * cos(e), high * y - s * d, (wide(y) - 0.022) * sin(e)) for d, e in ((0, a), (0, b), (sunk, b), (sunk, a))], f.way(-cos((a + b) / 2), 0, -sin((a + b) / 2)), [(0, 0), (0.1, 0), (0.1, 0.03), (0, 0.03)], tones=[0.8] * 4)
    for t in hoops:
        s = wide(t) + 0.002
        k.tint(k.black, FE * k.r.uniform(0.9, 1.5), 0.1)
        k.lathe(k.black, f, [(wide(t - 0.02) + 0.001, high * t - 0.018), (wide(t - 0.02) + 0.005, high * t - 0.016), (wide(t + 0.02) + 0.005, high * t + 0.016), (wide(t + 0.02) + 0.001, high * t + 0.018)], n)
    if head:
        for y, s in ((0, -1), (1, 1)):
            planks(k, f.on(0, high * y - s * sunk, 0), wide(y) - 0.02, base * 0.95, s)
    if solid:
        k.drum(f, r, (0, high))


def planks(k, f, r, base, side=1, count=5, m=None, tone=1.0):
    """A round of boards, as in the head of a cask."""
    m = m or k.gawood
    for j in range(count):
        a, b = -r + 2 * r * j / count, -r + 2 * r * (j + 1) / count
        k.tint(m, base, 0.16)
        edge = [(x + (0.002 if x == a else -0.002 if x == b else 0), (max(0.0, r * r - x * x)) ** 0.5) for x in (a, (a + b) / 2, b)]
        ring = edge + [(x, -z) for x, z in edge[::-1]]
        ring = [p for n, p in enumerate(ring) if n == 0 or hypot(p[0] - ring[n - 1][0], p[1] - ring[n - 1][1]) > 1e-4]
        m.face([f.at(x, 0, z) for x, z in ring], f.y * side, ring, tones=[tone] * len(ring))


def bolt(k, f, r=0.008, base=FE):
    """The head of a nail or a rivet, along Y."""
    k.tint(k.iron, IRON * 1.6, 0.2)
    k.lathe(k.iron, f, [(r, 0), (r * 0.75, r * 0.5), (0, r * 0.7)], 6)


def strap(k, f, x, z, y0, y1, base=FE):
    """A flat piece of iron that lies on something: from x to x and z to z, between two heights over it."""
    k.plain(k.black, f, x, (y0, y1), z, base, skip="d")


def dish(k, f, r=0.05, base=FE):
    k.tint(k.black, base, 0.1)
    k.lathe(k.black, f, [(r * 0.6, 0.0), (r, 0.012), (r * 1.02, 0.017), (r * 0.95, 0.016), (r * 0.6, 0.005), (0.0, 0.005)], 11)


def lit_candle(r, f, strong, high=0.09, thick=0.014, n=8, runs=3):
    """A tallow candle with what has run down it. Somebody lights it at dusk."""
    from loft import flame

    k = r.k
    k.tint(k.wax, vec(0.70, 0.59, 0.38), 0.05)
    k.lathe(k.wax, f, [(thick * 1.9, 0.0), (thick * 1.45, 0.006), (thick * 1.02, 0.020), (thick, high * 0.9), (thick * 0.94, high), (thick * 0.55, high - 0.004), (0.0, high - 0.006)], n)
    for _ in range(runs):
        a, long = k.r.uniform(0, 2 * pi), high * k.r.uniform(0.25, 0.8)
        p = f.at(thick * cos(a), high * 0.98, thick * sin(a))
        k.pole(p, p - f.y * long, thick * 0.20, vec(0.72, 0.61, 0.40), k.wax, 5, 1.35, spread=0.04)
    k.tint(k.clay, SOOT * 0.5, 0.0)
    k.pole(f.at(0, high - 0.008, 0), f.at(0.002, high + 0.012, 0), 0.0016, SOOT * 0.6, k.clay, 4, 1.0)
    flame(r.evening, f.on(0, high + 0.004, 0), strong)
    return high


def tally(k, f, long=0.15, base=PALE, cuts=7):
    """A stick of hazel split down its length, with a cut for each that is owed. It lies along X, and its cuts look to Z."""
    k.beam(f.at(0, 0, 0), f.at(long, 0, 0), 0.013, 0.009, base * k.r.uniform(0.7, 1.15), up=f.y, m=k.gawood, chip=0.0015, spread=0.16)
    k.tint(k.clay, base * 0.22, 0.05)
    for j in range(cuts):
        x = long * 0.28 + j * 0.011 + (0.008 if j > 4 else 0)
        if x < long - 0.01:
            k.clay.face([f.at(a, b, 0.0068) for a, b in ((x, -0.0045), (x + 0.0035, -0.0045), (x + 0.0035, 0.0045), (x, 0.0045))], f.z, [(0, 0)] * 4)


def tag(k, p, way, long=0.10):
    """The tally that hangs by a string from what was left as a pledge."""
    f = place(0, 0, 0)
    f.o, f.y, f.z = np.asarray(p, float), UP, unit(np.asarray(way, float))
    f.x = np.cross(f.y, f.z)
    k.pole(f.at(0, 0, 0), f.at(0.004, -0.05, 0.004), 0.0015, HEMP * 0.7, k.rope_batch, 4, 1.0, ends=False)
    g = f.on(0.004, -0.05, 0.006, roll=-90 + k.r.uniform(-9, 9))
    tally(k, g, long, cuts=int(k.r.integers(3, 8)))


# ------------------------------------------------------------------------------------------------- the room itself
GIRDER, POST = 4.72, (4.72, 12.35)
DICE, BOARD, BRAZIER, FORTUNE, MERELS = (6.45, 13.62), (2.95, 15.56), (3.05, 13.35), 13.72, (0.98, 11.22)
EDE = (8.02, 15.98)
CASKS = (6.45, 10.37)


def traffic(u, v):
    """Where the floor is worn bare by feet, from 0 to 1."""
    near = lambda a, b, r: np.exp(-(((u - a) ** 2 + (v - b) ** 2) / r**2))
    path = max(np.exp(-((v - 11.55 - 0.05 * sin(u * 2)) / 0.55) ** 2) * (1 if u > 1.6 else 0.6), np.exp(-((u - 5.05) / 0.45) ** 2) * (1 if 11.3 < v < 16 else 0), 0.9 * near(5.35, 15.5, 0.55), 0.8 * np.exp(-((v - 14.85) / 0.4) ** 2) * (1 if u < 7.3 else 0), 0.9 * near(8.3, 10.8, 0.9))
    ring = np.exp(-((hypot(u - DICE[0], v - DICE[1]) - 1.2) / 0.28) ** 2) * 0.75
    return min(1.0, max(path, ring))


def floor(r):
    """Broad boards from wall to wall, grey with dirt along the walls and worn to the yellow where people go."""
    k, q = r.k, r.r
    m = k.oak
    u0, u1, v0, v1 = r.spec.box
    dirty, bare = on_oak(vec(0.070, 0.050, 0.032)), on_oak(vec(0.185, 0.118, 0.064))
    wet, burnt = on_oak(vec(0.026, 0.017, 0.011)), on_oak(vec(0.012, 0.009, 0.007))
    pools = [(CASKS[0] - 0.35, 10.75, 0.55), (CASKS[0] + 0.5, 10.95, 0.28), (7.4, 14.55, 0.17), (2.0, 14.9, 0.22), (5.75, 12.35, 0.2), (1.75, 12.2, 0.18)]
    v, j = v0, 0
    while v < v1 - 0.01:
        wide = min(q.uniform(0.20, 0.34), v1 - v)
        if v1 - v - wide < 0.12:
            wide = v1 - v
        cuts = [u0]
        while cuts[-1] < u1 - 0.9:
            cuts.append(min(u1, cuts[-1] + q.uniform(1.5, 3.4)))
        cuts[-1] = u1
        for a, b in zip(cuts, cuts[1:]):
            k.tint(m, vec(1, 1, 1), 0.13)
            y, tip, g = -q.uniform(0, 0.004), q.uniform(-0.0025, 0.0025), 0.003
            n = max(1, ceil((b - a) / 0.30))
            seed = int(q.integers(1 << 20))
            def tone(u, w):
                t = traffic(u, w) * (0.75 + 0.35 * wave(u * 1.7, w * 1.7, 5)) + 0.16 * wave(u * 4, w * 4, 6)
                c = blend(dirty, bare, t + 0.10)
                for a_, b_, s in pools:
                    c = blend(c, wet, 1.25 * smooth(1.6 - hypot(u - a_, w - b_) / s * (1 + 0.35 * wave(u * 6, w * 6, 9))))
                d = hypot(u - BRAZIER[0], w - BRAZIER[1])
                return blend(c, burnt, 0.75 * smooth(1.55 - d / 0.45 + 0.4 * wave(u * 7, w * 7, 11)))
            us = np.linspace(a + g * 0.6, b - g * 0.6, n + 1)
            for s, t in zip(us, us[1:]):
                c = [(s, v + g), (t, v + g), (t, v + wide - g), (s, v + wide - g)]
                m.face([HOUSE.at(x, y + (tip if w > v + 0.05 else -tip), w) for x, w in c], UP, [(w - v + seed % 7 * 0.1, -x) for x, w in c], tones=[tone(x, w) for x, w in c])
            # Two nails at each end and now and then between.
            k.tint(k.clay, SOOT * 0.5, 0.1)
            for x in (a + 0.05, b - 0.05, (a + b) / 2):
                for w in (v + wide * 0.22, v + wide * 0.78):
                    k.clay.face([HOUSE.at(x + d * 0.005, y + 0.0022, w + e * 0.005) for d, e in ((-1, -0.6), (0.4, -1), (1, 0.5), (-0.3, 1))], UP, [(0, 0)] * 4)
        v += wide
        j += 1
    r.under(u0, u1, v0, v1)


def wainscot(r, side, high=1.14):
    """Boards on end, painted the green of the room, with a rail on top. The paint is gone where backs and boots have been."""
    k, w, q = r.k, r.w[side], r.r
    m = k.gawood
    green, wood = DEEP, vec(0.105, 0.058, 0.028)
    backs = dict(front=(1.55, 2.3, 3.0, 3.6), end=(4.5, 5.2, 6.0, 6.9, 7.4), west=(2.2, 3.8), east=(3.2, 3.9)).get(side, ())
    for a, b in r.clear(side, 0.02, high + 0.02):
        x = a
        while x < b - 0.01:
            wide = min(q.uniform(0.15, 0.25), b - x)
            if b - x - wide < 0.07:
                wide = b - x
            z, seed = 0.022 + q.uniform(-0.004, 0.004), int(q.integers(1 << 20))
            k.tint(m, vec(1, 1, 1), 0.10)
            g = 0.0025
            fade = q.uniform(0.8, 1.2)
            def tone(u, y):
                rub = sum(np.exp(-((u - c) / 0.20) ** 2) for c in backs) * np.exp(-((y - 0.80) / 0.20) ** 2) * 1.0
                kick = smooth((0.34 - y) / 0.30) * 0.75
                t = rub + kick + 0.34 * wave(u * 9, y * 2.3, 31) + 0.10
                return blend(green * fade * (0.9 + 0.25 * wave(u * 2, y * 2, 33)), wood * 0.8, smooth((t - 0.28) / 0.5)) * (1 - 0.35 * smooth((0.16 - y) / 0.16))
            ys = (0.0, 0.14, 0.34, 0.58, 0.82, 1.0, high)
            for s, t in zip(ys, ys[1:]):
                c = [(x + g, s), (x + wide - g, s), (x + wide - g, t), (x + g, t)]
                m.face([w.f.at(*p, z) for p in c], w.f.z, [(p[0] - x + seed % 5 * 0.15, -p[1]) for p in c], tones=[tone(*p) for p in c])
            x += wide
        k.tint(k.clay, SOOT * 0.5, 0.0)
        k.clay.face([w.f.at(x, y, 0.012) for x, y in ((a, 0), (b, 0), (b, high), (a, high))], w.f.z, [(0, 0)] * 4)
        plank(k, w.f, (a, b), (0.0, 0.075), high + 0.032, 0.034, vec(1, 1, 1), lambda u, z: blend(vec(0.050, 0.115, 0.095), vec(0.16, 0.085, 0.038), 0.45 + 0.5 * wave(u * 2.2, 3, 37) + (0.3 if z > 0.05 else 0)), spread=0.05, cut=0.4, ends=True)
        k.batten(w.f, (a, 0.055), (b, 0.055), 0.12, TIMBER * 0.42, z=0.02, thick=0.045, cut=1.3)


def limewash(r, side, foot=1.12):
    """Green wash over lime, brown under the joists with what the candles gave off, paler where something was taken down."""
    k, w, q = r.k, r.w[side], r.r
    m = k.plaster
    k.tint(m, vec(1, 1, 1), 0.02)
    gaps = [(a, b, max(c, foot), d) for a, b, c, d in w.gaps if d > foot]
    high, long = r.high + LAP, w.long
    fill = lambda s, step: sorted({round(float(v), 5) for a, b in zip(sorted(s), sorted(s)[1:]) for v in np.linspace(a, b, max(1, ceil((b - a) / step)) + 1)})
    xs = fill({0.0, long, *(e for g in gaps for e in g[:2])}, 0.34)
    ys = fill({foot, high, *(e for g in gaps for e in g[2:])}, 0.30)
    brown = vec(0.085, 0.066, 0.040)
    seed = dict(front=51, east=52, end=53, west=54)[side]
    def tone(x, y):
        t = smooth((y - 1.75) / 0.95) * 0.80 + 0.20 * wave(x * 1.1, y * 1.3, seed) + 0.12 * smooth((0.5 - min(x, long - x)) / 0.5)
        c = blend(WASH * (1 + 0.16 * wave(x * 2.1, y * 2.1, seed + 9)), brown, t + 0.14)
        for a, b, lo, hi in gaps:
            if hi < 2.3 and a - 0.4 < x < b + 0.4:
                c = c * (1 - 0.22 * smooth(1 - abs(y - lo) / 0.5))
        return on_lime(c)
    for x0, x1 in zip(xs, xs[1:]):
        for y0, y1 in zip(ys, ys[1:]):
            if any(a < (x0 + x1) / 2 < b and c < (y0 + y1) / 2 < d for a, b, c, d in gaps):
                continue
            p = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
            m.face([w.f.at(x, y, 0) for x, y in p], w.f.z, [(x, -y) for x, y in p], tones=[tone(*e) for e in p])
    # Where the wash has come off in a piece: lime, and here and there the clay under it.
    for _ in range(round(long * 1.3)):
        x, y = q.uniform(0.25, long - 0.25), q.choice([q.uniform(1.25, 1.5), q.uniform(1.3, 2.4)])
        size = q.uniform(0.03, 0.13) * (1.3 if q.random() < 0.2 else 1)
        if any(a - 0.2 < x < b + 0.2 and c - 0.2 < y < d + 0.2 for a, b, c, d in gaps):
            continue
        flake(k, w.f, x, y, size, q.uniform(0.6, 1.5), vec(0.27, 0.25, 0.165) * q.uniform(0.6, 1.0) * (1 - 0.45 * smooth((y - 1.7) / 0.9)), 0.0015)
        if size > 0.075:
            flake(k, w.f, x + 0.1 * size, y - 0.1 * size, size * 0.55, 1.0, vec(0.15, 0.085, 0.045), 0.003)


def flake(k, f, x, y, size, tall, colour, z):
    q = k.r
    n = 20
    a, b, c = q.uniform(0, 2 * pi, 3)
    far = [0.85 + 0.22 * sin(2 * t + a) + 0.16 * sin(3 * t + b) + 0.09 * sin(7 * t + c) + q.uniform(-0.05, 0.05) for t in round_about(n)]
    ring = [(x + size * a * cos(t), y + size * tall * a * sin(t)) for t, a in zip(round_about(n), far)]
    k.tint(k.plaster, on_lime(colour), 0.04)
    k.plaster.face([f.at(a, b, z) for a, b in ring], f.z, [(a, -b) for a, b in ring], tones=q.uniform(0.85, 1.1, n))


def timbers(r):
    """What bears the house: posts in the walls, a plate under the joists, a girder down the middle with a post under it."""
    k = r.k
    for side, xs in dict(front=(0.09, 1.95, 4.27, 7.30), end=(0.09, 1.55, 4.14, 6.35, 8.32), west=(0.09, 2.18, 4.05, 6.71), east=(1.38, 3.66, 6.71)).items():
        w = r.w[side]
        for a, b in [(0.0, w.long)]:
            k.batten(w.f, (a, r.high - 0.25), (b, r.high - 0.25), 0.17, TIMBER * 0.62, thick=0.11, cut=1.2)
        for x in xs:
            if w.free(x, 0.09):
                k.batten(w.f, (x, 1.17), (x, r.high - 0.32), 0.17, TIMBER * r.r.uniform(0.6, 0.85), thick=0.085, cut=0.6)
    low = r.high - 0.18
    u0, u1, v0, v1 = r.spec.box
    k.beam(HOUSE.at(GIRDER, low - 0.12, v0 - 0.02), HOUSE.at(GIRDER, low - 0.12, v1 + 0.02), 0.25, 0.25, TIMBER * 0.72, chip=0.026, cut=0.7, ends=False)
    # The post was the mast of something. Hands and shoulders have blackened it, and cut in it how tall a child was.
    f = place(*[POST[0], 0, POST[1]])
    k.tint(k.gawood, vec(1, 1, 1), 0.03)
    tone = lambda y: blend(vec(0.060, 0.032, 0.016), vec(0.20, 0.10, 0.042), 1 - abs(y - 1.15) / 0.75)
    rings = [(0.118, 0.10), (0.122, 0.30), (0.118, 0.62), (0.112, 0.95), (0.110, 1.28), (0.110, 1.62), (0.112, 1.92), (0.118, low - 0.50)]
    skin(k.gawood, [oval(f, a, a, 14, y) for a, y in rings], (False, False), [tone(y) for _, y in rings])
    k.block(f, (-0.17, 0.17), (0.0, 0.11), (-0.17, 0.17), on_oak(DARK * 0.9), 0.016, m=k.oak)
    k.beam(f.at(0, low - 0.33, -0.55), f.at(0, low - 0.33, 0.55), 0.22, 0.17, TIMBER * 0.8, chip=0.02)
    for s in (-1, 1):
        k.knee(f.at(0, 1.86, s * 0.08), f.at(0, low - 0.38, s * 0.50), TIMBER * 0.72, 0.11, 0.12, bow=0.10, parts=4)
    k.drum(f, 0.13, (0, 2.4))
    for side, x in (("front", r.w["front"].at(GIRDER)), ("end", r.w["end"].at(GIRDER))):
        w = r.w[side]
        k.knee(w.f.at(x, 1.72, 0.07), w.f.at(x, low - 0.24, 0.62), TIMBER * 0.72, 0.14, 0.16, bow=0.12, parts=4)
    return f


# ------------------------------------------------------------------------------------------------- the table for dice
def dice_table(r, f):
    """The barrel of a capstan stands on its four feet and bears a round table with a rim, so that no die is lost."""
    k, q = r.k, r.r
    sides, inner, outer, bed, rim = 12, 0.690, 0.790, 0.745, 0.845
    half = pi / sides
    # The cloth, stretched over boards and tucked in under the rim.
    m = k.baize
    m.brush = vec(1, 1, 1)
    rings = (0.0, 0.22, 0.42, 0.58, inner + 0.01)
    spot = lambda s, t: f.at(s * cos(t), bed + 0.0025 * wave(s * 5 * cos(t), s * 5 * sin(t), 3) + 0.012 * smooth((s - 0.60) / 0.1), s * sin(t))
    uv = lambda s, t: (0.5 + s * cos(t) * 0.69, 0.5 + s * sin(t) * 0.69)
    n = 24
    for a, b in zip(rings, rings[1:]):
        for j in range(n):
            t0, t1 = 2 * pi * j / n, 2 * pi * (j + 1) / n
            c = [(a, t0), (b, t0), (b, t1), (a, t1)][1 if a == 0 else 0:] if a else [(0, 0), (b, t0), (b, t1)]
            m.lay([spot(*e) for e in c], f.y, [uv(*e) for e in c], tones=[1.25 - 0.45 * smooth((s - 0.55) / 0.14) for s, _ in c])
    # The rim: twelve pieces of elm, mitred, rubbed bright on top by sleeves.
    w = k.gawood
    prof = [(inner, bed - 0.03), (inner + 0.004, rim - 0.018), (inner + 0.016, rim - 0.004), (inner + 0.034, rim), (outer - 0.030, rim - 0.002), (outer - 0.008, rim - 0.014), (outer, rim - 0.034), (outer - 0.004, bed - 0.05), (outer - 0.022, bed - 0.075), (inner + 0.02, bed - 0.075)]
    shine = (0.75, 0.85, 1.35, 1.65, 1.65, 1.45, 1.0, 0.75, 0.55, 0.45)
    for j in range(sides):
        t0, t1 = 2 * pi * j / sides, 2 * pi * (j + 1) / sides
        k.tint(w, RED_ELM, 0.20)
        g = 0.0025
        run = 0.0
        for (a, y), (b, z), s, t in zip(prof, prof[1:], shine, shine[1:]):
            step = hypot(b - a, z - y)
            mid = (t0 + t1) / 2
            out = f.way(cos(mid) * (z - y) * -1, b - a, sin(mid) * (z - y) * -1)
            p = [f.at(a * cos(t0 + g / a), y, a * sin(t0 + g / a)), f.at(a * cos(t1 - g / a), y, a * sin(t1 - g / a)), f.at(b * cos(t1 - g / b), z, b * sin(t1 - g / b)), f.at(b * cos(t0 + g / b), z, b * sin(t0 + g / b))]
            side = f.way(cos(mid), 0, sin(mid))
            centre = f.at((inner + outer) / 2 * cos(mid), (bed + rim) / 2 - 0.02, (inner + outer) / 2 * sin(mid))
            way = sum(p) / 4 - centre
            along = 2 * outer * sin(half)
            w.face(p, out if out @ way > 0 else -out, [(run, 0), (run, -along), (run + step, -along), (run + step, 0)], tones=[s, s, t, t])
            run += step
        # A strap of iron over every other joint, with two nails.
        if j % 2 == 0:
            e = f.on(outer * 0.996 * cos(t0), 0, outer * 0.996 * sin(t0), turn=90 - np.degrees(t0))
            k.plain(k.black, e, (-0.05, 0.05), (bed - 0.035, bed - 0.005), (-0.004, 0.005), FE * 1.3, skip="b")
            for x in (-0.035, 0.035):
                bolt(k, e.on(x, bed - 0.02, 0.005, pitch=90), 0.006)
    # Two boards under the cloth, and the head of the capstan with the holes for its bars.
    for turn in (20, 110):
        k.beam(f.on(turn=turn).at(-0.66, bed - 0.10, 0), f.on(turn=turn).at(0.66, bed - 0.10, 0), 0.13, 0.055, DARK, m=w, chip=0.008)
    k.tint(k.clay, DARK * 0.25, 0.0)
    k.clay.face([f.at(0.7 * cos(t), bed - 0.055, 0.7 * sin(t)) for t in round_about(12, half)], -f.y, [(0, 0)] * 12)
    k.tint(w, HONEY_ * 0.62, 0.05)
    k.lathe(w, f, [(0.13, 0.20), (0.135, 0.44), (0.19, 0.47), (0.205, 0.49), (0.205, 0.60), (0.19, 0.62), (0.10, 0.62)], 16)
    for j in range(8):
        t = 2 * pi * j / 8 + 0.2
        e = f.on(0.206 * cos(t), 0.545, 0.206 * sin(t), turn=90 - np.degrees(t))
        k.tint(k.clay, SOOT * 0.25, 0.0)
        k.clay.face([e.at(x, y, 0.0) for x, y in ((-0.03, -0.03), (0.03, -0.03), (0.03, 0.03), (-0.03, 0.03))], e.z, [(0, 0)] * 4)
        # The whelps that the cable ran on, hollowed by it.
        k.beam(f.at(0.155 * cos(t), 0.16, 0.155 * sin(t)), f.at(0.150 * cos(t), 0.45, 0.150 * sin(t)), 0.05, 0.05, HONEY_ * 0.75, up=e.z, m=w, chip=0.01, ends=False)
    for y in (0.475, 0.612):
        k.tint(k.black, FE * 1.2, 0.05)
        k.lathe(k.black, f, [(0.207, y - 0.010), (0.212, y), (0.207, y + 0.010)], 16)
    for turn in (25, 115, 205, 295):
        g = f.on(turn=turn)
        tube(k, w, [g.at(0.06, 0.20, 0), g.at(0.20, 0.16, 0), g.at(0.36, 0.075, 0), g.at(0.50, 0.035, 0)], [0.055, 0.050, 0.042, 0.034], HONEY_ * 0.5, 8)
    k.drum(f, 0.77, (0.40, rim), 12)
    k.drum(f, 0.40, (0, 0.45))
    # What lies on it just now.
    top = bed + 0.003
    for x, z, turn, up, tone in ((0.05, 0.03, 24, 6, 1.0), (0.115, -0.05, 61, 2, 0.96), (-0.33, 0.24, 10, 1, 0.85)):
        die(k, f.on(x, top, z, turn=turn), up=up, tone=tone)
    cup(k, f.on(-0.20, top + 0.036, 0.30, turn=40, roll=97))
    cup(k, f.on(0.44, top, 0.22, turn=200), 0.036, 0.09, vec(0.085, 0.04, 0.022))
    for x, z, count, face in ((0.33, -0.28, 5, 0), (0.37, -0.255, 2, 1), (-0.43, -0.16, 7, 0), (-0.395, -0.185, 3, 0), (0.12, 0.47, 4, 1)):
        pennies(k, f.on(x, top, z), count, face)
    for _ in range(13):
        a, s = q.uniform(0, 2 * pi), q.uniform(0.06, 0.48)
        penny(k, f.on(s * cos(a) * 0.8 - 0.05, top, s * sin(a), turn=q.uniform(0, 90)), face=int(q.integers(2)))
    # The score in chalk on the rim, before each that plays.
    for t, count in ((0.35, 7), (1.9, 3), (3.5, 11), (5.1, 4)):
        g = f.on((outer - 0.052) * cos(t), rim + 0.0005, (outer - 0.052) * sin(t), turn=-90 - np.degrees(t))
        fives(k, g, -0.05, -0.02, count, 0.011, 0.036, wide=0.0035)
    tankard(k, f.on(-0.52, top, 0.12, turn=130), full=0.5)
    beaker(k, f.on(0.13, top, -0.545, turn=250), base=CLAY * 0.9, full=0.5)
    beaker(k, f.on(0.54, top, 0.06, turn=-30), 0.037, 0.10, TIN, 0.3, m=k.pewter)


# ------------------------------------------------------------------------------------------------- the long board
def long_board(r, f, long=3.95):
    """A board for shoving coins: two planks of elm that are waxed every week, with lines across its far end and a gutter all round. Who
    plays stands at its +X."""
    k, q = r.k, r.r
    high, wide = 0.865, 0.46
    waxed = lambda x, z: blend(vec(0.24, 0.125, 0.052), vec(0.40, 0.235, 0.105), 0.55 + 0.45 * np.exp(-((z / 0.15) ** 2)) + 0.12 * wave(x * 1.3, z * 4, 71)) * (1 - 0.25 * smooth((x - long / 2 + 0.35) / 0.35))
    for a, b in ((-wide / 2, -0.012), (-0.010, wide / 2)):
        plank(k, f, (-long / 2 + 0.11, long / 2 - 0.03), (a, b), high, 0.055, vec(1, 1, 1), waxed, rough=0.0012, spread=0.05, chip=0.005, cut=0.30)
    # The gutter and its rail, with the corner that somebody has mended.
    for s in (-1, 1):
        z = s * (wide / 2 + 0.062)
        plank(k, f, (-long / 2, long / 2), sorted((s * (wide / 2 - 0.02), s * (wide / 2 + 0.085))), high - 0.050, 0.025, DARK * 1.2, cut=0.6)
        rail = lambda x, z: 0.8 + 0.5 * smooth((x - long / 2 + 1.1) / 0.8) + 0.25 * wave(x * 2, s * 3, 73)
        plank(k, f, (-long / 2, long / 2), sorted((s * (wide / 2 + 0.082), s * (wide / 2 + 0.112))), high + 0.012, 0.088, HONEY_ * 0.82, rail, chip=0.010, cut=0.45)
    for x in (-long / 2 + 0.014, long / 2 + 0.004):
        k.beam(f.at(x, high - 0.030, -wide / 2 - 0.112), f.at(x, high - 0.030, wide / 2 + 0.112), 0.030, 0.080, HONEY_ * 0.85, m=k.gawood, chip=0.009)
    plank(k, f, (-long / 2, -long / 2 + 0.13), (-wide / 2, wide / 2), high - 0.050, 0.025, DARK * 1.1)
    strap(k, f, (long / 2 - 0.05, long / 2 + 0.022), (wide / 2 + 0.078, wide / 2 + 0.118), high - 0.02, high + 0.016, FE * 1.4)
    # Lines cut across, full of wax and dirt: nine beds at the far end, and one to shove from.
    cut = vec(0.030, 0.014, 0.007)
    for j in range(10):
        x = -long / 2 + 0.24 + 0.125 * j
        strokes(k, f.on(0, high, 0), [(x, -wide / 2 + 0.012, x + q.uniform(-0.002, 0.002), wide / 2 - 0.012)], 0.0045, cut, 0.0014)
    strokes(k, f.on(0, high, 0), [(long / 2 - 0.42, -wide / 2 + 0.012, long / 2 - 0.42, wide / 2 - 0.012), (-long / 2 + 0.24, 0.0, -long / 2 + 0.24 + 1.125, 0.0)], 0.0045, cut, 0.0016)
    # Three trestles of ship's oak, braced with one long rail.
    for x in (-long / 2 + 0.42, 0.06, long / 2 - 0.46):
        g = f.on(x, 0, 0)
        k.beam(g.at(0, high - 0.11, -0.30), g.at(0, high - 0.11, 0.30), 0.10, 0.10, DARK * 1.25, m=k.gawood, chip=0.012)
        for s in (-1, 1):
            k.beam(g.at(0, 0.05, s * 0.27), g.at(0, high - 0.15, s * 0.13), 0.085, 0.075, DARK * 1.2, up=f.x, m=k.gawood, chip=0.010, ends=False)
            k.beam(g.at(-0.10, 0.03, s * 0.28), g.at(0.10, 0.03, s * 0.28), 0.09, 0.06, DARK, m=k.gawood, chip=0.012)
        k.beam(g.at(0, 0.30, -0.24), g.at(0, 0.30, 0.24), 0.05, 0.09, DARK * 1.1, m=k.gawood, chip=0.008)
    k.beam(f.at(-long / 2 + 0.30, 0.36, 0), f.at(long / 2 - 0.34, 0.36, 0), 0.05, 0.10, DARK * 1.1, m=k.gawood, chip=0.008, cut=0.9)
    k.solid(f, (-long / 2, long / 2), (-wide / 2 - 0.11, wide / 2 + 0.11), (0, high))
    top = high + 0.0012
    for x, z, face in ((-1.66, 0.05, 0), (-1.42, -0.11, 1), (-1.30, 0.13, 0), (-1.13, 0.02, 0), (-0.94, -0.06, 1), (-0.62, 0.12, 1), (-0.15, -0.03, 0)):
        penny(k, f.on(x, top, z, turn=q.uniform(0, 90)), 0.0155, face)
    for x, z in ((-1.2, wide / 2 + 0.045), (-1.86, -0.08), (-0.4, -wide / 2 - 0.05)):
        penny(k, f.on(x, high - 0.049, z), 0.0155, 1)
    pennies(k, f.on(long / 2 - 0.16, top, -0.15), 4, 1)
    penny(k, f.on(long / 2 - 0.13, top, -0.11), 0.0155)
    # Chalk on the rail, and the lump of beeswax in its rag.
    fives(k, f.on(long / 2 - 0.9, high + 0.0125, wide / 2 + 0.085), 0, 0.003, 8, 0.012, 0.020, wide=0.0035)
    fives(k, f.on(long / 2 - 0.9, high + 0.0125, -wide / 2 - 0.109), 0, 0.003, 6, 0.012, 0.020, wide=0.0035)


# ------------------------------------------------------------------------------------------------- the merels and the tables
def merels_table(r, f):
    """A small table under the window. Three squares are cut into its top, and years of thumbs have darkened the crossings."""
    k, q = r.k, r.r
    high, a, b = 0.735, 0.90, 0.78
    dark = lambda x, z: blend(vec(0.28, 0.155, 0.070), vec(0.115, 0.060, 0.028), 0.15 + 1.3 * smooth((max(abs(x) / a, abs(z) / b) - 0.40) / 0.14) * 0.6 + 0.35 * wave(x * 4, z * 4, 81))
    for j in range(3):
        z0, z1 = -b / 2 + b * j / 3, -b / 2 + b * (j + 1) / 3
        plank(k, f, (-a / 2 + q.uniform(-0.012, 0.012), a / 2 + q.uniform(-0.012, 0.012)), (z0 + 0.0015, z1 - 0.0015), high + q.uniform(-0.0015, 0.0015), 0.045, vec(1, 1, 1), dark, spread=0.07, cut=0.15, rough=0.002)
    for x in (-a / 2 + 0.07, a / 2 - 0.07):
        k.beam(f.at(x, high - 0.070, -b / 2 + 0.05), f.at(x, high - 0.070, b / 2 - 0.05), 0.045, 0.06, DARK * 1.3, m=k.gawood, chip=0.006)
        for s in (-1, 1):
            g = f.on(x, 0, s * (b / 2 - 0.09))
            k.tint(k.gawood, HONEY_ * 0.7, 0.08)
            k.lathe(k.gawood, g, [(0.026, 0), (0.030, 0.05), (0.022, 0.10), (0.034, 0.16), (0.030, 0.30), (0.024, 0.46), (0.036, 0.52), (0.036, high - 0.05)], 9)
        k.beam(f.at(x, 0.12, -b / 2 + 0.10), f.at(x, 0.12, b / 2 - 0.10), 0.035, 0.045, HONEY_ * 0.6, m=k.gawood, chip=0.006)
    k.beam(f.at(-a / 2 + 0.07, 0.12, 0), f.at(a / 2 - 0.07, 0.12, 0), 0.035, 0.045, HONEY_ * 0.6, m=k.gawood, chip=0.006)
    for s in (-1, 1):
        k.beam(f.at(-a / 2 + 0.09, high - 0.085, s * (b / 2 - 0.09)), f.at(a / 2 - 0.09, high - 0.085, s * (b / 2 - 0.09)), 0.025, 0.08, HONEY_ * 0.65, m=k.gawood, chip=0.004)
    k.solid(f, (-a / 2, a / 2), (-b / 2, b / 2), (0, high))
    g, cut = f.on(0.02, high, 0.0), vec(0.022, 0.011, 0.006)
    step = 0.073
    lines = []
    for n in (1, 2, 3):
        s = n * step
        lines += [(-s, -s, s, -s), (s, -s, s, s), (s, s, -s, s), (-s, s, -s, -s)]
    lines += [(step, 0, 3 * step, 0), (-3 * step, 0, -step, 0), (0, step, 0, 3 * step), (0, -3 * step, 0, -step)]
    strokes(k, g, [tuple(e + q.normal(0, 0.0012) for e in line) for line in lines], 0.0052, cut, 0.0022)
    points = [(n * step * x, n * step * z) for n in (1, 2, 3) for x in (-1, 0, 1) for z in (-1, 0, 1) if (x, z) != (0, 0)]
    k.tint(k.clay, cut, 0.1)
    for x, z in points:
        k.clay.face([g.at(x + 0.0075 * cos(t), 0.0024, z + 0.0075 * sin(t)) for t in round_about(8)], f.y, [(0, 0)] * 8)
    # A game that is half done: nine of bog oak, and nine that were sawn from a cow's leg. Ede has put a button for the one that was marked.
    order = q.permutation(len(points))
    def man(at, pale):
        k.tint(k.clay, vec(0.50, 0.42, 0.27) if pale else vec(0.022, 0.017, 0.014), 0.18)
        s = q.uniform(0.0135, 0.0155)
        k.lathe(k.clay, at, [(s * 0.96, 0), (s, 0.003), (s * 0.97, 0.008), (s * 0.80, 0.0095), (0, 0.0088)], 11)
    for n, j in enumerate(order[:13]):
        x, z = points[j]
        man(g.on(x + q.normal(0, 0.002), 0.0022, z + q.normal(0, 0.002)), n % 2 == 0)
    for n, (x, z) in enumerate(((0.34, 0.20), (0.375, 0.225), (0.345, 0.25), (-0.36, -0.22))):
        man(f.on(x, high + 0.001, z), n == 3)
    disc(k, k.pewter, f.on(0.315, high + 0.004, 0.222), 0.011, 0.0, 0.003, BRASS, 9, under=False, chip=0.001)
    beaker(k, f.on(-0.33, high, 0.25, turn=70), base=vec(0.10, 0.12, 0.055), full=0.4)
    tankard(k, f.on(0.34, high, -0.24, turn=-60), 0.043, 0.12, RED_ELM, 0.75)


def tables_cask(r, f):
    """A hogshead on end, with a round top nailed to it, and on that a board for tables in its open box."""
    k, q = r.k, r.r
    cask(k, f, 0.365, 0.715, HONEY_ * 0.62, 20, head=False, belly=0.10)
    high = 0.752
    wear = lambda x, z: 0.85 + 0.5 * smooth(1 - hypot(x, z) / 0.5) + 0.2 * wave(x * 5, z * 5, 83)
    rr = 0.475
    for j in range(5):
        a, b = -rr + 2 * rr * j / 5, -rr + 2 * rr * (j + 1) / 5
        k.tint(k.gawood, HONEY_, 0.18)
        zs = np.linspace(a + 0.0015, b - 0.0015, 4)
        edge = [(z, (max(0.0, rr * rr - z * z)) ** 0.5) for z in zs]
        ring = [(x, z) for z, x in edge] + [(-x, z) for z, x in edge[::-1]]
        ring = [p for n, p in enumerate(ring) if hypot(p[0] - ring[n - 1][0], p[1] - ring[n - 1][1]) > 1e-3]
        k.gawood.face([f.at(x, high, z) for x, z in ring], f.y, [(z, -x) for x, z in ring], tones=[wear(*p) * 0.9 for p in ring])
        k.gawood.face([f.at(x, high - 0.034, z) for x, z in ring], -f.y, [(z, -x) for x, z in ring], tones=[0.4] * len(ring))
        for (x0, z0), (x1, z1) in zip(ring, ring[1:] + ring[:1]):
            if abs(hypot(x0, z0) - rr) < 0.01 and abs(hypot(x1, z1) - rr) < 0.01 and x0 * x1 > 0:
                k.gawood.face([f.at(x0, high, z0), f.at(x1, high, z1), f.at(x1, high - 0.034, z1), f.at(x0, high - 0.034, z0)], f.way(x0 + x1, 0, z0 + z1), [(0, 0), (0, -0.1), (0.03, -0.1), (0.03, 0)], tones=[1.2, 1.2, 0.7, 0.7])
    k.drum(f, 0.46, (0.70, high), 12)
    g = f.on(0.02, high, 0.0, turn=90 + 7)
    a, b, rim = 0.52, 0.40, 0.028
    bed = vec(0.105, 0.052, 0.024)
    for s in (-1, 1):
        plank(k, g, sorted((s * 0.006, s * a / 2)), (-b / 2, b / 2), 0.012, 0.011, bed, spread=0.05, cut=0.3)
        for z in (-1, 1):
            k.beam(g.at(s * 0.003, 0.016, z * b / 2), g.at(s * (a / 2 + 0.006), 0.016, z * b / 2), 0.012, rim + 0.005, RED_ELM * 0.9, m=k.gawood, chip=0.003)
        for x in (0.006, a / 2):
            k.beam(g.at(s * x, 0.016, -b / 2 - 0.006), g.at(s * x, 0.016, b / 2 + 0.006), 0.012, rim + 0.005, RED_ELM * 0.9, m=k.gawood, chip=0.003)
        for z in (-0.11, 0.11):
            k.plain(k.pewter, g, sorted((0.0, s * 0.03)), (0.0345, 0.0362), (z - 0.01, z + 0.01), BRASS, skip="d")
    step = (a / 2 - 0.020) / 6
    k.tint(k.clay, vec(1, 1, 1), 0)
    spots = []
    for s in (-1, 1):
        for j in range(6):
            x = s * (0.016 + step * (j + 0.5))
            for z in (-1, 1):
                k.clay.brush = vec(0.27, 0.055, 0.030) * q.uniform(0.7, 1.1) if (j + (z > 0) + (s > 0)) % 2 else vec(0.42, 0.34, 0.20) * q.uniform(0.7, 1.0)
                k.clay.face([g.at(x - step * 0.44, 0.0132, z * (b / 2 - 0.008)), g.at(x + step * 0.44, 0.0132, z * (b / 2 - 0.008)), g.at(x, 0.0132, z * 0.035)], g.y, [(0, 0)] * 3)
                spots.append((x, z))
    # Fifteen on each side, as they stand when somebody has gone to fetch more ale.
    left = [[15, vec(0.45, 0.37, 0.23)], [15, vec(0.045, 0.026, 0.017)]]
    for n in q.permutation(len(spots))[:11]:
        x, z = spots[n]
        who = left[int(n) % 2]
        for c in range(min(who[0], int(q.integers(1, 5)))):
            who[0] -= 1
            k.tint(k.clay, who[1], 0.14)
            at = g.on(x + q.normal(0, 0.0015), 0.0135, z * (b / 2 - 0.026 - 0.034 * c) + q.normal(0, 0.002))
            k.lathe(k.clay, at, [(0.0165, 0), (0.0165, 0.006), (0.0145, 0.0075), (0.010, 0.0075), (0.009, 0.006), (0, 0.006)], 11)
    for x, z, up, turn in ((0.10, 0.015, 3, 20), (0.145, -0.02, 5, 70)):
        die(k, g.on(x, 0.0132, z, turn=turn), 0.013, up)
    beaker(k, f.on(0.02, high, 0.385, turn=100), 0.038, 0.10, TIN * 0.9, 0.5, m=k.pewter)
    beaker(k, f.on(0.13, high, -0.36, turn=10), 0.040, 0.10, CLAY * 1.1, 0.0)
    dish(k, f.on(0.345, high, 0.20), 0.055, FE * 1.2)
    lit_candle(r, f.on(0.345, high + 0.005, 0.20), LUMENS["cask"], 0.075, 0.016)


# ------------------------------------------------------------------------------------------------- what burns
LUMENS = dict(dice=300_000, yoke=300_000, pan=330_000, cask=240_000, ede=330_000, wall=900_000, coals=800_000)
TONE = dict(always=2.0, day=34.0, evening=2.8, glare=1.2)


def cross_lamp(r, f, post):
    """Two laths across each other with a candle on each end, let down over the table on a line that goes to the post."""
    k = r.k
    y = 1.80
    for turn, d in ((18, 0.0), (108, 0.018)):
        g = f.on(0, y + d, 0, turn=turn)
        k.beam(g.at(-0.36, 0, 0), g.at(0.36, 0, 0), 0.050, 0.026, HONEY_ * 0.55, m=k.gawood, chip=0.005)
        for s in (-1, 1):
            e = g.on(s * 0.32, 0.013, 0)
            dish(k, e, 0.050, FE * 1.1)
            k.pole(e.at(0, 0, 0), e.at(0, 0.02, 0), 0.016, FE, k.black, 7, 1.0)
            lit_candle(r, e.on(0, 0.006, 0), LUMENS["dice"], k.r.uniform(0.045, 0.10), 0.0145)
            # Tallow hangs under the dish.
            for _ in range(2):
                a = k.r.uniform(0, 2 * pi)
                p = e.at(0.044 * cos(a), 0.010, 0.044 * sin(a))
                k.pole(p, p - UP * k.r.uniform(0.02, 0.06), 0.005, vec(0.66, 0.56, 0.36), k.wax, 5, 0.4, spread=0.04)
    top = r.high - 0.20
    hook = f.at(0, y + 0.42, 0)
    for turn in (18, 108, 198, 288):
        g = f.on(0, y, 0, turn=turn)
        k.pole(g.at(0.27, 0.02, 0), hook, 0.004, HEMP * 0.5, k.rope_batch, 4, 1.0, ends=False)
    knot(k, hook, 0.016)
    k.pole(hook, f.at(0, top - 0.06, 0), 0.007, HEMP * 0.55, k.rope_batch, 5, 1.0, ends=False)
    # Over a wheel under the joist, along to the girder, over another, and down to a cleat.
    g = f.on(0, top + 0.02, 0, turn=0)
    for z in (-0.022, 0.022):
        k.plain(k.gawood, g, (-0.035, 0.035), (-0.12, 0.02), (z - 0.006, z + 0.006), HONEY_ * 0.5)
    k.pole(g.at(0, -0.075, -0.028), g.at(0, -0.075, 0.028), 0.028, HONEY_ * 0.8, k.gawood, 10, 1.0)
    a, b = f.at(0, top - 0.05, 0), post.at(0.15, top - 0.30, 0.10)
    cleat = post.at(0.118, 1.22, 0.03)
    k.rope([a, b], 0.0065, HEMP * 0.55, 5, slack=0.02, parts=6)
    k.rope([b, cleat], 0.0065, HEMP * 0.55, 5)
    k.beam(post.at(0.122, 1.12, 0.03), post.at(0.122, 1.32, 0.03), 0.022, 0.022, HONEY_ * 0.5, up=post.z, m=k.gawood, chip=0.005)
    for j in range(5):
        for s in (-1, 1):
            k.pole(post.at(0.136 + 0.004 * j, 1.22 - s * 0.075, 0.03 - 0.016), post.at(0.136 + 0.004 * j, 1.22 + s * 0.075, 0.03 + 0.016), 0.006, HEMP * 0.52, k.rope_batch, 4, 1.0, ends=False)
    k.rope([post.at(0.14, 1.18, 0.05), post.at(0.16, 0.98, 0.07), post.at(0.155, 0.80, 0.05), post.at(0.15, 0.96, 0.02), post.at(0.14, 1.2, 0.02)], 0.006, HEMP * 0.52)


def yoke_lamp(r, f):
    """The yoke of a pair of oxen hangs over the long board by its own rings, with a candle where each neck was and one between."""
    k = r.k
    y = 1.86
    at = lambda x: y + 0.055 * cos(2 * pi * abs(x) / 0.62) * (1 if abs(x) < 0.62 else 0.55)
    xs = np.linspace(-0.68, 0.68, 23)
    k.tint(k.gawood, HONEY_ * 0.72, 0.03)
    rings = []
    for x in xs:
        thick = 0.060 + 0.018 * cos(2 * pi * abs(x) / 0.62) - 0.022 * smooth((abs(x) - 0.60) / 0.08)
        rings.append([f.at(x, at(x) + thick * 0.95 * sin(t), thick * 0.82 * cos(t)) for t in round_about(10)])
    skin(k.gawood, rings, tones=[0.85 + 0.4 * (0.5 - 0.5 * cos(2 * pi * abs(x) / 0.62)) for x in xs])
    for x in (-0.31, 0.0, 0.31):
        e = f.on(x, at(x) + 0.060 + 0.016 * cos(2 * pi * abs(x) / 0.62) - 0.008, 0)
        dish(k, e, 0.054, FE * 1.15)
        lit_candle(r, e.on(0, 0.006, 0), LUMENS["yoke"], k.r.uniform(0.05, 0.11), 0.0155)
        for _ in range(3):
            a = k.r.uniform(0, 2 * pi)
            p = e.at(0.048 * cos(a), 0.010, 0.048 * sin(a))
            k.pole(p, p - UP * k.r.uniform(0.02, 0.07), 0.005, vec(0.66, 0.56, 0.36), k.wax, 5, 0.4, spread=0.04)
    # The holes of the bows, one of which is still in it.
    for x in (-0.42, -0.20):
        pass
    for s in (-1, 1):
        for x in (0.42, 0.20):
            k.tint(k.clay, SOOT * 0.4, 0.0)
            k.clay.face([f.at(s * x + 0.013 * cos(t), at(x) + 0.006 + 0.013 * sin(t), 0.0655) for t in round_about(8)], f.z, [(0, 0)] * 8)
        p = f.at(s * 0.50, at(0.5) + 0.05, 0)
        top = f.at(s * 0.50, r.high - 0.17, 0)
        links = 11
        for j in range(links):
            a, b = p + (top - p) * (j / links), p + (top - p) * ((j + 1.25) / links)
            side = f.z * 0.011 if j % 2 else f.x * 0.011
            for e in (-1, 1):
                k.pole(a + side * e, b + side * e, 0.0035, IRON, k.iron, 4, 1.0, ends=False)
        k.tint(k.black, FE, 0.05)
        ring = [f.at(s * 0.50 + 0.074 * 0 , at(0.5) + 0.070 * sin(t), 0.064 * cos(t)) for t in round_about(12)]
        for a, b in zip(ring, ring[1:] + ring[:1]):
            k.pole(a, b, 0.006, FE, k.black, 5, 1.0, ends=False)


def pan_lamp(r, f):
    """An iron pan of grease with a wick in its beak and another under it for the drip, on a hanger with teeth."""
    k = r.k
    y = 1.60
    for d, s in ((0.0, 1.0), (-0.075, 1.12)):
        g = f.on(0, y + d, 0)
        k.tint(k.black, FE * 1.1, 0.06)
        n = 14
        at = lambda a, e: (0.055 * s * e * cos(a) * (1 + 0.75 * max(0.0, cos(a)) ** 6), 0.052 * s * e * sin(a) * (1 - 0.35 * max(0.0, cos(a)) ** 4))
        ring = lambda e, h: [g.at(at(a, e)[0], h, at(a, e)[1]) for a in round_about(n)]
        skin(k.black, [ring(0.55, 0.0), ring(0.92, 0.006), ring(1.0, 0.024), ring(0.94, 0.024), ring(0.86, 0.010)], (True, False))
        k.tint(k.wax, vec(0.42, 0.33, 0.17), 0.05)
        k.wax.face(ring(0.90, 0.016), UP, [(0, 0)] * n)
    k.beam(f.at(-0.060, y + 0.02, 0), f.at(-0.064, y + 0.24, 0), 0.014, 0.006, FE, up=f.x, m=k.black, chip=0)
    k.beam(f.at(-0.064, y + 0.24, 0), f.at(0.0, y + 0.27, 0), 0.014, 0.006, FE, m=k.black, chip=0)
    k.beam(f.at(-0.060, y - 0.07, 0), f.at(-0.060, y + 0.03, 0), 0.012, 0.005, FE, up=f.x, m=k.black, chip=0)
    top = r.high - 0.17
    k.beam(f.at(0, y + 0.25, 0), f.at(0, top, 0), 0.022, 0.005, FE, up=f.x, m=k.black, chip=0)
    for j in range(9):
        h = y + 0.34 + 0.05 * j
        k.tint(k.black, FE, 0.05)
        k.black.face([f.at(0.010, h, 0), f.at(0.030, h + 0.012, 0), f.at(0.010, h + 0.030, 0)], f.z, [(0, 0), (0.02, 0), (0, 0.03)])
        k.black.face([f.at(0.010, h, -0.002), f.at(0.030, h + 0.012, -0.002), f.at(0.010, h + 0.030, -0.002)], -f.z, [(0, 0), (0.02, 0), (0, 0.03)])
    from loft import flame

    k.pole(f.at(0.055, y + 0.016, 0), f.at(0.098, y + 0.030, 0), 0.0035, vec(0.10, 0.08, 0.06), k.clay, 5, 0.8)
    flame(r.evening, f.on(0.098, y + 0.030, 0), LUMENS["pan"], 0.07)


def embers(k, f, r):
    """A bed that glows in its cracks, and on it charcoal: black, or grey with ash on the side that has been up for a while."""
    q = k.r
    hot = lambda x, z: smooth(0.62 + 0.9 * wave(x * 16, z * 16, 41) + 0.35 * (1 - hypot(x, z) / r))
    low, mid, top = vec(0.035, 0.008, 0.004), vec(1.25, 0.36, 0.055), vec(2.0, 0.95, 0.24)
    colour = lambda t: blend(low, mid, t / 0.8) if t < 0.8 else blend(mid, top, (t - 0.8) * 5)
    rise = lambda s: 0.055 * (1 - (s / r) ** 2)
    k.glow.brush = vec(1, 1, 1)
    rings, n = (0.0, 0.04, 0.08, 0.12, 0.16, r), 18
    for a, b in zip(rings, rings[1:]):
        for j in range(n):
            t0, t1 = 2 * pi * j / n, 2 * pi * (j + 1) / n
            p = [(a * cos(t0), a * sin(t0)), (b * cos(t0), b * sin(t0)), (b * cos(t1), b * sin(t1)), (a * cos(t1), a * sin(t1))][1 if a == 0 else 0:]
            k.glow.face([f.at(x, rise(hypot(x, z)), z) for x, z in p], UP, [(0, 0)] * len(p), tones=[colour(hot(x, z)) * (1 - 0.65 * smooth((hypot(x, z) - 0.13) / 0.08)) for x, z in p])
    for j in range(64):
        a, s = q.uniform(0, 2 * pi), (r - 0.02) * q.random() ** 0.55
        x, z = s * cos(a), s * sin(a)
        size, ash = q.uniform(0.013, 0.027), q.random() ** 1.6
        g = f.on(x, rise(s) + size * 0.5 + (0.018 if j % 5 == 0 else 0), z, turn=q.uniform(0, 360), pitch=q.uniform(-60, 60), roll=q.uniform(-30, 30))
        cut = q.uniform(0.75, 1.15, (3, 6))
        rows = [[g.at(size * e * c * cos(t), y * size, size * e * c * sin(t)) for t, c in zip(round_about(6), cut[i])] for i, (e, y) in enumerate(((0.75, -0.9), (1.0, 0.0), (0.7, 0.85)))]
        m = k.glow if j % 3 == 0 else k.clay
        black, grey = vec(0.010, 0.009, 0.009), vec(0.21, 0.19, 0.175)
        over = blend(black, grey, ash)
        k.tint(m, vec(1, 1, 1), 0.0)
        skin(m, rows, tones=[vec(0.95, 0.24, 0.04), vec(0.42, 0.075, 0.015), vec(0.075, 0.030, 0.022) + over * 0.10] if j % 3 == 0 else [black, over * 0.8, over])


def brazier(r, f):
    """A basket of iron on three feet, with charcoal in it that glows as long as the house is open. It stands in a tray of sand, for the boards
    round it have been alight."""
    k, q = r.k, r.r
    k.tint(k.black, FE * 1.3, 0.05)
    n = 20
    k.lathe(k.black, f, [(0.40, 0.0), (0.425, 0.045), (0.432, 0.052), (0.415, 0.052), (0.40, 0.02)], n)
    k.tint(k.food, vec(0.155, 0.130, 0.098), 0.03)
    k.lathe(k.food, f, [(0.412, 0.026), (0.30, 0.032), (0.16, 0.044), (0.0, 0.050)], n)
    for j in range(3):
        a = 2 * pi * j / 3 + 0.5
        tube(k, k.black, [f.at(0.335 * cos(a), 0.035, 0.335 * sin(a)), f.at(0.27 * cos(a), 0.18, 0.27 * sin(a)), f.at(0.232 * cos(a), 0.36, 0.232 * sin(a)), f.at(0.262 * cos(a), 0.56, 0.262 * sin(a)), f.at(0.30 * cos(a), 0.635, 0.30 * sin(a))], [0.012, 0.012, 0.012, 0.011, 0.008], FE, 6)
        # Each foot ends in a curl.
        disc(k, k.black, f.on(0.345 * cos(a), 0.046, 0.345 * sin(a), pitch=90, turn=-np.degrees(a)), 0.018, 0.006, 0.012, FE, 9)
    k.tint(k.black, FE * 1.2, 0.05)
    k.lathe(k.black, f, [(0.10, 0.305), (0.19, 0.325), (0.238, 0.385), (0.252, 0.455), (0.262, 0.46), (0.258, 0.475), (0.244, 0.47), (0.226, 0.39), (0.17, 0.345), (0.0, 0.335)], n)
    for y, s in ((0.515, 0.258), (0.575, 0.272)):
        ring = [f.at(s * cos(t), y, s * sin(t)) for t in round_about(18)]
        for a, b in zip(ring, ring[1:] + ring[:1]):
            k.pole(a, b, 0.0065, FE, k.black, 5, 1.0, ends=False)
    for j in range(15):
        a = 2 * pi * (j + 0.3) / 15
        k.pole(f.at(0.250 * cos(a), 0.46, 0.250 * sin(a)), f.at(0.272 * cos(a), 0.58, 0.272 * sin(a)), 0.005, FE, k.black, 4, 1.0, ends=False)
    embers(k, f.on(0, 0.395, 0), 0.215)
    k.fires.append((f.at(0, 0.47, 0), 0.13, 0.17))
    k.blaze(*k.fires[-1])
    k.light(f.at(0, 0.60, 0), 0.14, LUMENS["coals"], True)
    k.drum(f, 0.40, (0, 0.62), 10)
    # Tongs, and the scuttle with what is to go on it.
    for s in (-1, 1):
        k.pole(f.at(0.285 + 0.012 * s, 0.06, 0.27), f.at(0.20 + 0.03 * s, 0.68, 0.19), 0.006, FE, k.black, 5, 0.9)
    bolt(k, f.on(0.215, 0.60, 0.205), 0.011)


def hanging_cloth(r, w, x, top, wide, tall):
    """The painted cloth, from a pole on two hooks. It is not flat, and its lower edge has curled."""
    k = r.k
    m = k.fortune
    m.brush = vec(1, 1, 1)
    f = w.f
    cols, rows = 22, 16
    deep = lambda s, t: 0.050 + (0.004 + 0.020 * t) * sin(2 * pi * (2.15 * s + 0.16 * t) + 0.6) + 0.012 * t * sin(2 * pi * 4.7 * s + 1.1 + 2 * t) + 0.045 * smooth((t - 0.90) / 0.10) ** 2 * (0.6 + 0.4 * sin(7 * s))
    sag = lambda s, t: 0.018 * sin(pi * ((s * 5) % 1)) * (1 - t) ** 3
    spot = lambda s, t: f.at(x + (s - 0.5) * wide * (1 - 0.02 * sin(pi * t)), top - sag(s, t) - tall * t * (1 + 0.012 * sin(5 * s + 1)), deep(s, t))
    g = [[spot(j / cols, i / rows) for j in range(cols + 1)] for i in range(rows + 1)]
    a, b = np.gradient(np.array(g), axis=0), np.gradient(np.array(g), axis=1)
    n = np.cross(a, b)
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    if n.mean((0, 1)) @ f.z < 0:
        n = -n
    for i in range(rows):
        for j in range(cols):
            e = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            m.lay([g[p][q] for p, q in e], f.z, [(q / cols, p / rows) for p, q in e], [n[p, q] for p, q in e])
            if i == rows - 1:
                m.lay([g[p][q] - n[p, q] * 0.003 for p, q in e], -f.z, [(0.5, 0.3)] * 4, tones=[0.35] * 4)
    for j in range(cols):
        # A frayed hem.
        for _ in range(2):
            s = (j + k.r.random()) / cols
            p = spot(s, 1.0)
            k.tint(k.clay, vec(0.30, 0.22, 0.12), 0.2)
            long = k.r.uniform(0.008, 0.03)
            k.clay.face([p, p + f.x * 0.002, p - UP * long + f.x * k.r.uniform(-0.01, 0.01)], f.z, [(0, 0)] * 3)
    k.pole(f.at(x - wide / 2 - 0.08, top + 0.012, 0.050), f.at(x + wide / 2 + 0.07, top + 0.016, 0.050), 0.014, HONEY_ * 0.5, k.gawood, 8, 0.95)
    for j in range(6):
        e = x - wide / 2 + wide * j / 5 * 0.98 + 0.01 * wide
        k.tint(k.clay, vec(0.34, 0.26, 0.15), 0.08)
        g_ = f.on(e, top + 0.012, 0.050, roll=90)
        k.lathe(k.clay, g_, [(0.0175, -0.012), (0.019, 0.0), (0.0175, 0.012)], 8)
    for s in (-1, 1):
        e = x + s * (wide / 2 + 0.035)
        k.beam(f.at(e, top - 0.004, 0.0), f.at(e, top - 0.004, 0.066), 0.012, 0.010, IRON, m=k.iron, chip=0)
        k.beam(f.at(e, top - 0.008, 0.068), f.at(e, top + 0.030, 0.068), 0.012, 0.008, IRON, up=f.x, m=k.iron, chip=0)


# ------------------------------------------------------------------------------------------------- Ede, and what she keeps
def high_chair(r, f):
    """It came out of a church that fell down: a seat so high that she sees over the heads of all who stand. X goes to her left."""
    k = r.k
    w = k.gawood
    oak = HONEY_ * 0.66
    seat, a, b = 0.72, 0.56, 0.47
    for x in (-a / 2, a / 2):
        k.beam(f.at(x, 0, -b / 2), f.at(x, 1.50, -b / 2 - 0.05), 0.060, 0.060, oak, up=f.z, m=w, chip=0.009, cut=0.5)
        k.beam(f.at(x, 0, b / 2), f.at(x, 0.99, b / 2), 0.060, 0.060, oak, up=f.z, m=w, chip=0.009, cut=0.5)
        # Arms, bright where her hands lie, and a knob on each.
        plank(k, f.on(x, 0, 0, turn=90), (-b / 2 - 0.06, b / 2 + 0.02), (-0.040, 0.040), 1.015, 0.035, HONEY_, lambda u, z: 0.8 + 0.8 * smooth(1 - (u + b / 2) / 0.3))
        k.tint(w, HONEY_ * 1.2, 0.05)
        k.lathe(w, f.on(x, 1.50, -b / 2 - 0.05), [(0.030, 0), (0.018, 0.015), (0.036, 0.045), (0.034, 0.075), (0.0, 0.098)], 10)
        for y in (0.16, seat - 0.05):
            k.beam(f.at(x, y, -b / 2), f.at(x, y, b / 2), 0.035, 0.06, oak * 0.9, m=w, chip=0.006)
        k.plain(w, f, (x - 0.012, x + 0.012), (seat, 0.985), (-b / 2 + 0.02, b / 2 - 0.02), oak * 0.8)
    for y, z in ((seat - 0.05, -b / 2), (seat - 0.05, b / 2), (0.16, -b / 2)):
        k.beam(f.at(-a / 2, y, z), f.at(a / 2, y, z), 0.035, 0.07, oak * 0.9, m=w, chip=0.006)
    plank(k, f, (-a / 2 - 0.02, a / 2 + 0.02), (-b / 2 - 0.02, b / 2 + 0.045), seat, 0.030, HONEY_ * 0.8)
    # Where she has her feet: two boards, hollow in the middle.
    plank(k, f, (-a / 2 - 0.03, a / 2 + 0.03), (b / 2 - 0.01, b / 2 + 0.20), 0.30, 0.035, HONEY_ * 0.75, lambda x, z: 0.75 + 0.9 * np.exp(-((abs(x) - 0.11) / 0.09) ** 2))
    for s in (-1, 1):
        k.beam(f.at(s * (a / 2 - 0.02), 0.0, b / 2 + 0.17), f.at(s * (a / 2 - 0.02), 0.27, b / 2 + 0.14), 0.045, 0.045, oak, up=f.z, m=w, chip=0.006)
    # Its back: four boards with a pointed arch and a five of holes, as on a die.
    for j in range(4):
        x0, x1 = -a / 2 + 0.03 + (a - 0.06) * j / 4, -a / 2 + 0.03 + (a - 0.06) * (j + 1) / 4
        k.plain(w, f.on(0, 0, -b / 2 - 0.02, pitch=-3), (x0 + 0.002, x1 - 0.002), (seat, 1.40), (-0.012, 0.012), oak * k.r.uniform(0.85, 1.15))
    g = f.on(0, 0, -b / 2 - 0.045)
    for s in (-1, 1):
        pts = [g.at(s * (a / 2 - 0.02) * cos(t) ** 0.9, 1.40 + 0.27 * sin(t) ** 1.1, 0) for t in np.linspace(0, pi / 2, 7)]
        for p, q in zip(pts, pts[1:]):
            k.beam(p, q, 0.05, 0.05, oak * 1.1, up=f.z, m=w, chip=0.008)
    fan = [g.at((a / 2 - 0.02) * cos(t), 1.39 + 0.27 * sin(t) ** 1.1, 0.004) for t in np.linspace(0, pi, 13)]
    k.tint(w, oak * 0.95, 0.03)
    w.face(fan, f.z, [((p - g.o) @ g.x, -(p - g.o) @ UP) for p in fan])
    for x, y in ((0, 1.53), (-0.085, 1.45), (0.085, 1.45), (-0.06, 1.585), (0.06, 1.585)):
        k.tint(k.clay, SOOT * 0.5, 0.0)
        k.clay.face([g.at(x + 0.020 * cos(t), y + 0.020 * sin(t), 0.0065) for t in round_about(10)], f.z, [(0, 0)] * 10)
    k.beam(f.at(-a / 2, 1.385, -b / 2 - 0.036), f.at(a / 2, 1.385, -b / 2 - 0.036), 0.05, 0.06, oak * 1.1, m=w, chip=0.008)
    cushion(k, f.on(0, seat, 0.01), 0.47, 0.42, 0.085, vec(0.20, 0.030, 0.025), stripes=vec(0.30, 0.19, 0.06))
    cushion(k, f.on(0.02, seat + 0.25, -b / 2 + 0.065, pitch=78), 0.40, 0.33, 0.085, vec(0.055, 0.10, 0.085), k.weave, dent=0.2)
    k.solid(f, (-a / 2 - 0.04, a / 2 + 0.04), (-b / 2 - 0.08, b / 2 + 0.2), (0, 1.5))


def strongbox(r, f):
    """Oak as thick as a hand with iron all over it, two locks, and a chain to the post of the house. X is its length, and it opens to Z."""
    k = r.k
    a, b, h = 0.68, 0.42, 0.40
    for z in (0.06, b - 0.06):
        k.beam(f.at(0.03, 0.045, z), f.at(a - 0.03, 0.045, z), 0.08, 0.09, DARK, m=k.gawood, chip=0.01)
    o = f.on(0, 0.09, 0)
    for j in range(3):
        k.plain(k.gawood, o, (0, a), (h * 0.7 * j / 3 + 0.001, h * 0.7 * (j + 1) / 3 - 0.001), (0, b), HONEY_ * 0.55 * k.r.uniform(0.85, 1.15), skip="ud", grain=0)
    n = 6
    arch = [(b / 2 - (b / 2 + 0.008) * cos(t), h * 0.7 + 0.004 + 0.105 * sin(t) ** 0.8) for t in np.linspace(0, pi, n + 1)]
    for j, ((z0, y0), (z1, y1)) in enumerate(zip(arch, arch[1:])):
        k.tint(k.gawood, HONEY_ * 0.6, 0.15)
        way = f.way(0, z1 - z0, -(y1 - y0))
        k.gawood.face([o.at(-0.005, y0, z0), o.at(a + 0.005, y0, z0), o.at(a + 0.005, y1, z1), o.at(-0.005, y1, z1)], way, [(0, 0), (0, -a), (0.07, -a), (0.07, 0)])
    for x, s in ((-0.005, -1), (a + 0.005, 1)):
        k.tint(k.gawood, HONEY_ * 0.5, 0.05)
        k.gawood.face([o.at(x, y, z) for z, y in arch], f.x * s, [(y, z) for z, y in arch])
    for x in (0.045, 0.17, a / 2, a - 0.17, a - 0.045):
        k.plain(k.black, o, (x - 0.021, x + 0.021), (0.0, h * 0.7), (b, b + 0.005), FE * 1.25, skip="bd")
        k.plain(k.black, o, (x - 0.021, x + 0.021), (0.0, h * 0.7), (-0.005, 0), FE * 1.25, skip="fd")
        for (z0, y0), (z1, y1) in zip(arch, arch[1:]):
            k.tint(k.black, FE * 1.25, 0.05)
            way = unit(vec(0, z1 - z0, -(y1 - y0))) * 0.005
            k.black.face([o.at(x - 0.021, y0 + way[1], z0 + way[2]), o.at(x + 0.021, y0 + way[1], z0 + way[2]), o.at(x + 0.021, y1 + way[1], z1 + way[2]), o.at(x - 0.021, y1 + way[1], z1 + way[2])], f.way(*way), [(0, 0), (0.04, 0), (0.04, 0.07), (0, 0.07)])
        for y in (0.04, 0.14, 0.235):
            bolt(k, o.on(x, y, b + 0.005, pitch=90), 0.0085)
        for (z0, y0), (z1, y1) in list(zip(arch, arch[1:]))[3:]:
            bolt(k, o.on(x, (y0 + y1) / 2 + 0.005, (z0 + z1) / 2 + 0.002, pitch=30), 0.0085)
    for y in (0.012, h * 0.7 - 0.022):
        k.plain(k.black, o, (-0.004, a + 0.004), (y, y + 0.034), (b, b + 0.007), FE * 1.15, skip="b")
        for s in (-0.004, a):
            k.plain(k.black, o, (s, s + 0.004), (y, y + 0.034), (0, b), FE * 1.15)
    for x in (0.235, a - 0.235):
        # A hasp with a lock on it that looks like a heart.
        k.plain(k.black, o, (x - 0.018, x + 0.018), (0.16, 0.315), (b + 0.006, b + 0.013), FE * 1.6, skip="b")
        g = o.on(x, 0.155, b + 0.028)
        k.tint(k.black, FE * 2.0, 0.05)
        shape = [(0.0, -0.045), (0.030, -0.012), (0.032, 0.014), (0.016, 0.026), (-0.016, 0.026), (-0.032, 0.014), (-0.030, -0.012)]
        skin(k.black, [[g.at(p * s, q_ * s, z) for p, q_ in shape] for z, s in ((-0.012, 0.9), (-0.006, 1.0), (0.006, 1.0), (0.012, 0.88))])
        tube(k, k.black, [g.at(0.018 * cos(t), 0.024 + 0.026 * sin(t), 0) for t in np.linspace(0, pi, 7)], 0.0045, FE * 1.8, 5)
        k.tint(k.clay, SOOT * 0.2, 0)
        k.clay.face([g.at(p, q_, 0.0125) for p, q_ in ((-0.003, -0.018), (0.003, -0.018), (0.002, 0.002), (-0.002, 0.002))], f.z, [(0, 0)] * 4)
    for s, x in ((-1, -0.004), (1, a + 0.004)):
        tube(k, k.black, [o.at(x + s * 0.005, 0.19, b / 2 - 0.06), o.at(x + s * 0.022, 0.15, b / 2 - 0.05), o.at(x + s * 0.028, 0.14, b / 2), o.at(x + s * 0.022, 0.15, b / 2 + 0.05), o.at(x + s * 0.005, 0.19, b / 2 + 0.06)], 0.007, FE * 1.4, 6)
    k.solid(f, (0, a), (0, b), (0, 0.50))
    return o


def chain(k, points, link=0.034, thick=0.0042, base=FE * 1.3):
    """Links one after the other, each turned across the last."""
    p = [np.asarray(q, float) for q in points]
    along = [p[0]]
    for a, b in zip(p, p[1:]):
        n = max(1, round(np.linalg.norm(b - a) / (link * 0.72)))
        along += [a + (b - a) * (j + 1) / n for j in range(n)]
    for j, (a, b) in enumerate(zip(along, along[1:])):
        way = unit(b - a)
        x = np.cross(way, UP if abs(way[1]) < 0.8 else vec(1, 0, 0))
        x = unit(x) if j % 2 else unit(np.cross(way, x))
        mid, h, w = (a + b) / 2, link / 2, link * 0.30
        ring = [mid + way * h * c + x * w * s for c, s in ((1, 0.35), (0.6, 1), (-0.6, 1), (-1, 0.35), (-1, -0.35), (-0.6, -1), (0.6, -1), (1, -0.35))]
        for c, d in zip(ring, ring[1:] + ring[:1]):
            k.pole(c, d, thick, base, k.black, 4, 1.0, ends=False)


def scales(r, f):
    """A small balance: a die that is heavier on one side does not lie still in it."""
    k = r.k
    disc(k, k.gawood, f, 0.065, 0.018, 0.018, HONEY_ * 0.7, 12)
    k.tint(k.pewter, BRASS, 0.05)
    k.lathe(k.pewter, f, [(0.014, 0.016), (0.006, 0.030), (0.005, 0.12), (0.009, 0.13), (0.005, 0.14), (0.005, 0.245), (0.010, 0.255), (0.0, 0.268)], 8)
    tip = 0.016
    k.beam(f.at(-0.115, 0.235 - tip, 0), f.at(0.115, 0.235 + tip, 0), 0.006, 0.010, BRASS, m=k.pewter, chip=0.001)
    for s in (-1, 1):
        top = f.at(s * 0.113, 0.232 + s * tip, 0)
        g = f.on(s * 0.113, 0.075 + s * tip, 0)
        for t in round_about(3, 0.4):
            k.pole(top, g.at(0.036 * cos(t), 0.010, 0.036 * sin(t)), 0.0008, HEMP * 0.5, k.rope_batch, 3, 1.0, ends=False)
        k.tint(k.pewter, BRASS, 0.05)
        k.lathe(k.pewter, g, [(0.010, -0.004), (0.030, 0.001), (0.039, 0.011), (0.036, 0.011), (0.028, 0.004), (0, 0.0)], 11)
    die(k, f.on(-0.113, 0.076 - tip, 0, turn=30), 0.015, 4)


def fiddle(r, f):
    """A fiddle of five strings that has two. It hangs by its neck, along Y, with its belly to Z."""
    k = r.k
    half = lambda t: 0.088 * (1 - 0.34 * np.exp(-(((t - 0.50) / 0.13) ** 2))) * max(0.0, 1 - abs(2 * t - 1) ** 5.5) ** 0.5 * (1.08 - 0.16 * t)
    ts = [0.0, 0.02, 0.06, 0.13, 0.22, 0.32, 0.41, 0.5, 0.59, 0.68, 0.78, 0.87, 0.94, 0.98, 1.0]
    long = 0.36
    edge = [(half(t), -long * (1 - t)) for t in ts]
    ring = edge + [(-x, y) for x, y in edge[-2:0:-1]]
    m = k.gawood
    for z, s, tone in ((0.046, 1, RED_ELM * 1.5), (0.0, -1, RED_ELM)):
        k.tint(m, tone, 0.03)
        for (x0, y0), (x1, y1) in zip(edge, edge[1:]):
            m.face([f.at(-x0, y0, z), f.at(x0, y0, z), f.at(x1, y1, z), f.at(-x1, y1, z)], f.z * s, [(-x0, -y0), (x0, -y0), (x1, -y1), (-x1, -y1)], [f.way(-x0 * 4, 0, 1 * s), f.way(x0 * 4, 0, s), f.way(x1 * 4, 0, s), f.way(-x1 * 4, 0, s)])
    k.tint(m, RED_ELM * 0.7, 0.03)
    for (x0, y0), (x1, y1) in zip(ring, ring[1:] + ring[:1]):
        way = f.way(y1 - y0, -(x1 - x0), 0)
        way = way if way @ f.way(x0 + x1, y0 + y1 + long, 0) > 0 else -way
        m.face([f.at(x0, y0, 0), f.at(x1, y1, 0), f.at(x1, y1, 0.046), f.at(x0, y0, 0.046)], way, [(0, 0), (0, -0.05), (0.046, -0.05), (0.046, 0)])
    k.beam(f.at(0, -0.03, 0.036), f.at(0, 0.17, 0.030), 0.034, 0.022, RED_ELM * 0.8, up=f.z, m=m, chip=0.004)
    k.plain(m, f, (-0.016, 0.016), (-0.16, 0.17), (0.044, 0.054), vec(0.022, 0.016, 0.012))
    k.block(f, (-0.040, 0.040), (0.17, 0.245), (0.018, 0.040), RED_ELM * 0.9, 0.008, m=m)
    for x, y in ((-0.022, 0.195), (0.0, 0.215), (0.022, 0.195), (-0.014, 0.23), (0.014, 0.23)):
        k.pole(f.at(x, y, 0.035), f.at(x, y, 0.066), 0.0045, vec(0.03, 0.02, 0.014), m, 6, 1.1)
    for s in (-1, 1):
        k.tint(k.clay, SOOT * 0.3, 0)
        k.clay.face([f.at(s * (0.040 + 0.011 * cos(t)), -0.175 + 0.034 * sin(t), 0.0475) for t in np.linspace(-pi / 2, pi / 2, 7)], f.z, [(0, 0)] * 7)
    k.plain(m, f, (-0.030, 0.030), (-0.232, -0.226), (0.046, 0.064), PALE)
    k.plain(m, f, (-0.018, 0.018), (-0.335, -0.265), (0.047, 0.053), vec(0.03, 0.02, 0.014))
    for x in (-0.012, 0.004):
        k.pole(f.at(x, -0.27, 0.053), f.at(x, -0.229, 0.0655), 0.0008, TALLOW * 0.8, k.wax, 3, 1.0, ends=False)
        k.pole(f.at(x, -0.229, 0.0655), f.at(x, 0.19, 0.050), 0.0008, TALLOW * 0.8, k.wax, 3, 1.0, ends=False)
    k.pole(f.at(0.012, 0.21, 0.05), f.at(0.05, 0.06, 0.07), 0.0008, TALLOW * 0.8, k.wax, 3, 1.0, ends=False)


def drum_(r, f, rr=0.13, high=0.15):
    """A tabor with its lines slack. It hangs on its side, along Y."""
    k = r.k
    k.tint(k.gawood, vec(0.25, 0.07, 0.035), 0.05)
    k.lathe(k.gawood, f, [(rr, 0), (rr, high)], 16)
    for y in (0.0, high):
        k.tint(k.gawood, PALE, 0.05)
        k.lathe(k.gawood, f, [(rr + 0.002, y - 0.012), (rr + 0.008, y - 0.010), (rr + 0.008, y + 0.010), (rr + 0.002, y + 0.012), (rr - 0.008, y + 0.010)], 16)
    for y, s in ((0.0, -1), (high, 1)):
        k.tint(k.food, vec(0.50, 0.42, 0.29), 0.03)
        k.food.face([f.at((rr - 0.003) * cos(t), y + s * 0.006, (rr - 0.003) * sin(t)) for t in round_about(16)], f.y * s, [(0.12 * cos(t), 0.12 * sin(t)) for t in round_about(16)])
    for j in range(16):
        a, b = 2 * pi * j / 16, 2 * pi * (j + 1) / 16
        y0, y1 = (0.0, high) if j % 2 else (high, 0.0)
        k.pole(f.at((rr + 0.009) * cos(a), y0, (rr + 0.009) * sin(a)), f.at((rr + 0.009) * cos(b), y1, (rr + 0.009) * sin(b)), 0.0025, HEMP * 0.75, k.rope_batch, 4, 1.0, ends=False)


def horns(r, f):
    """The horns of an ox on a shield of wood."""
    k = r.k
    shape = [(-0.075, 0.07), (0.075, 0.07), (0.085, 0.0), (0.05, -0.09), (0.0, -0.13), (-0.05, -0.09), (-0.085, 0.0)]
    k.tint(k.gawood, DARK * 1.4, 0.04)
    k.gawood.face([f.at(x, y, 0.024) for x, y in shape], f.z, [(x, -y) for x, y in shape])
    for (a, b), (c, d) in zip(shape, shape[1:] + shape[:1]):
        k.gawood.face([f.at(a, b, 0), f.at(c, d, 0), f.at(c, d, 0.024), f.at(a, b, 0.024)], f.way(a + c, b + d, 0), [(0, 0), (0, 0.1), (0.02, 0.1), (0.02, 0)])
    k.tint(k.leather, vec(0.16, 0.075, 0.04), 0.05)
    k.lathe(k.leather, f.on(0, 0.01, 0.02, pitch=90), [(0.070, 0), (0.066, 0.022), (0.045, 0.040), (0, 0.046)], 12)
    for s in (-1, 1):
        pts = [f.at(s * x, y, z) for x, y, z in ((0.03, 0.02, 0.045), (0.11, 0.03, 0.065), (0.20, 0.035, 0.10), (0.285, 0.075, 0.13), (0.335, 0.15, 0.135), (0.345, 0.235, 0.115), (0.335, 0.285, 0.10))]
        ts = [vec(0.30, 0.23, 0.14), vec(0.36, 0.29, 0.18), vec(0.36, 0.29, 0.18), vec(0.28, 0.21, 0.13), vec(0.13, 0.09, 0.06), vec(0.04, 0.03, 0.024), vec(0.03, 0.022, 0.018)]
        rings = []
        for j, p in enumerate(pts):
            way = unit(pts[min(j + 1, 6)] - pts[max(j - 1, 0)])
            x = unit(np.cross(way, f.z))
            y = np.cross(x, way)
            a = (0.034, 0.033, 0.030, 0.026, 0.019, 0.011, 0.003)[j]
            rings.append([p + x * a * cos(t) + y * a * sin(t) for t in round_about(9)])
        k.tint(k.glaze, vec(1, 1, 1), 0.02)
        skin(k.glaze, rings, (False, True), ts)


def slate_board(r, w, x, y, wide=0.62, high=0.44):
    """The scores of the long board: strokes in fives under marks for those who play. No word and no number."""
    k, q = r.k, r.r
    f = w.f.on(x, y, 0.055, pitch=-4)
    k.tint(k.slate, vec(0.052, 0.055, 0.062), 0.02)
    k.slate.face([f.at(a, b, 0.012) for a, b in ((-wide / 2, 0), (wide / 2, 0), (wide / 2, high), (-wide / 2, high))], f.z, [(-wide / 2, 0), (wide / 2, 0), (wide / 2, -high), (-wide / 2, -high)])
    for a, b in (((-wide / 2 - 0.045, 0), (wide / 2 + 0.03, 0)), ((-wide / 2 - 0.03, high), (wide / 2 + 0.05, high)), ((-wide / 2, -0.02), (-wide / 2, high + 0.02)), ((wide / 2, -0.03), (wide / 2, high + 0.02))):
        k.beam(f.at(*a, 0.010), f.at(*b, 0.010), 0.042, 0.028, HONEY_ * 0.62, up=f.z, m=k.gawood, chip=0.005)
    k.pole(f.at(-wide * 0.3, high, 0.01), f.at(0, high + 0.13, -0.03), 0.003, HEMP * 0.6, k.rope_batch, 4, 1.0, ends=False)
    k.pole(f.at(wide * 0.3, high, 0.01), f.at(0, high + 0.13, -0.03), 0.003, HEMP * 0.6, k.rope_batch, 4, 1.0, ends=False)
    k.pole(w.f.at(x, y + high + 0.13, 0.0), w.f.at(x, y + high + 0.14, 0.045), 0.005, IRON, k.iron, 5, 1.0)
    g = f.on(0, 0, 0.0125, pitch=90)
    # Its X goes along, and its Z down.
    signs = [[(0, 0, 0.03, 0.05), (0.03, 0, 0, 0.05)], [(0.015, 0, 0.015, 0.05), (0, 0.015, 0.03, 0.015)], [(0, 0.05, 0.015, 0), (0.015, 0, 0.03, 0.05), (0, 0.05, 0.03, 0.05)], [(0, 0, 0.03, 0), (0.03, 0, 0.03, 0.04), (0.03, 0.04, 0, 0.04), (0, 0.04, 0, 0)], [(0, 0.025, 0.035, 0.025), (0.018, 0.005, 0.018, 0.045)]]
    for n, (sign, count) in enumerate(zip(signs, (13, 8, 17, 4, 11))):
        z = -high + 0.035 + n * 0.078
        strokes(k, g, [(-wide / 2 + 0.045 + a + q.normal(0, 0.002), z + b, -wide / 2 + 0.045 + c + q.normal(0, 0.002), z + d) for a, b, c, d in sign], 0.0045, CHALK * 0.8)
        fives(k, g, -wide / 2 + 0.13, z, count, 0.013, 0.046, CHALK * 0.75)
    strokes(k, g, [(-wide / 2 + 0.105, -high + 0.02, -wide / 2 + 0.11, -0.03)], 0.004, CHALK * 0.6)
    k.pole(f.at(wide * 0.38, 0.0, 0.02), f.at(wide * 0.38 + 0.01, -0.22, 0.03), 0.0018, HEMP * 0.7, k.rope_batch, 4, 1.0, ends=False)
    k.pole(f.at(wide * 0.38 + 0.01, -0.22, 0.03), f.at(wide * 0.38 + 0.012, -0.265, 0.03), 0.0065, CHALK, k.clay, 6, 0.8)


def shelf(k, w, x, y, deep=0.22, base=None, wear=None):
    """A board on two brackets that are not quite alike."""
    base = HONEY_ * 0.7 if base is None else base
    plank(k, w, x, (0.0, deep), y, 0.030, base, wear, cut=0.4)
    for a in (x[0] + 0.13, x[1] - 0.15):
        k.beam(w.at(a, y - 0.03, 0.02), w.at(a, y - 0.235, 0.02), 0.042, 0.036, base * 0.75, up=w.x, m=k.gawood, chip=0.005)
        k.knee(w.at(a, y - 0.20, 0.03), w.at(a, y - 0.035, deep * 0.80), on_oak(base * 0.75), 0.034, 0.036, bow=0.12, parts=3)


def peg(k, w, x, y, long=0.11):
    k.pole(w.at(x, y, 0.01), w.at(x + k.r.uniform(-0.004, 0.004), y + 0.03, long), 0.0125, HONEY_ * k.r.uniform(0.6, 1.0), k.gawood, 7, 0.9)
    return w.on(x, y + 0.022, long * 0.62)


def peg_rail(k, w, x, y):
    k.beam(w.at(x[0], y, 0.014), w.at(x[1], y, 0.014), 0.026, 0.095, HONEY_ * 0.5, m=k.gawood, chip=0.006, cut=0.6)


def rag(k, f, base=vec(0.34, 0.29, 0.20), wide=0.30, long=0.42, over=0.16, m=None):
    """A cloth over an edge, which is the X of the frame: some of it lies on the board behind, and the rest hangs."""
    m = m or k.weave
    k.tint(m, base, 0.05)
    seed = int(k.r.integers(1 << 20))
    g = []
    for i in range(12):
        s = -(long - over) + long * i / 11
        row = []
        for j in range(10):
            t = j / 9 - 0.5
            fold = sin(2 * pi * 2.2 * t + 1.3 * s * 8 + seed % 7)
            x = wide * t * (1 - 0.12 * smooth(s / 0.1)) + 0.03 * wave(s * 6, t * 3, seed)
            if s < 0:
                p = (x, 0.006 + 0.009 * (1 + fold) * smooth(-s / 0.05 + 0.3) + 0.012 * max(0.0, wave(s * 9, t * 9, seed + 1)), s)
            else:
                p = (x, 0.006 - s + 0.004 * (1 + fold) * (1 - smooth(s / 0.05)), 0.006 + 0.013 * (1 + fold) * smooth(s / 0.06))
            row.append(f.at(*p))
        g.append(row)
    sheet(m, g, f.y + f.z, back=0.003)


def spindle_cask(r, f):
    pass


# ------------------------------------------------------------------------------------------------- where what goes
def nook(r):
    """Under the window: the merels, with a shutter that folds against the wall, for not all that goes on here is for the street."""
    k = r.k
    w = r.w["west"]
    merels_table(r, place(MERELS[0], 0, MERELS[1]))
    stool(k, place(0.98, 0, 10.52), 0.46, 0.165, HONEY_)
    stool(k, place(1.02, 0, 11.96, 12), 0.48, 0.16, RED_ELM, 4, "square")
    pan_lamp(r, place(MERELS[0] + 0.10, 0, MERELS[1] - 0.02, 35))
    x = w.at(10.95)
    for s in (-1,):
        h = w.f.on(x + s * 0.50, 0, 0.05)
        for j in range(3):
            a, b = sorted((s * (0.01 + 0.125 * j), s * (0.01 + 0.125 * (j + 1))))
            k.plain(k.gawood, h, (a + 0.001, b - 0.001), (1.50 - 0.006 * (j == 1), 2.56), (0.0, 0.028), blend(DEEP * 1.25, vec(0.12, 0.065, 0.03), 0.25 + 0.2 * j), skip="b")
        for y in (1.68, 2.38):
            k.plain(k.black, h, sorted((s * -0.03, s * 0.34)), (y - 0.016, y + 0.016), (0.028, 0.034), FE * 1.3, skip="b")
    spill = w.f.on(x, 1.546, -0.16)
    beaker(k, spill.on(-0.20, 0, 0.02, turn=80), base=vec(0.16, 0.11, 0.06), full=0.0)
    dish(k, spill.on(0.16, 0, 0.0), 0.05, FE)
    k.tint(k.wax, vec(0.62, 0.52, 0.33), 0.05)
    k.lathe(k.wax, spill.on(0.16, 0.005, 0), [(0.026, 0), (0.019, 0.012), (0.014, 0.020), (0.012, 0.030), (0.0, 0.027)], 9)
    r.spot("sit", 1.43, 10.50, 180 + 180, (0.98, 10.52), 0.46)
    r.spot("sit", 1.48, 11.98, 180, (1.02, 11.96), 0.48)


def north_side(r):
    """The bench for those who watch, and the cask that Bertran fills every second day."""
    k, q = r.k, r.r
    w = r.w["front"]
    f = w.f
    b = f.on(w.at(3.12), 0, 0.235)
    bench(k, b, 2.05, 0.455, 0.34, wear=(-0.72, -0.1, 0.62))
    pelt(k, b.on(-0.62, 0.455, 0.02), 0.72, 0.46, 0.10)
    cushion(k, b.on(0.30, 0.455, 0.0, turn=8), 0.38, 0.33, 0.07, vec(0.24, 0.16, 0.055), k.weave)
    for u, high in ((2.50, 0.48), (3.12, 0.455), (3.80, 0.455)):
        r.spot("sit", u, 10.72, 0, (u, 10.235), high)
    peg_rail(k, f, (w.at(2.20), w.at(4.45)), 1.80)
    pegs = {u: peg(k, f, w.at(u), 1.80) for u in (2.34, 2.72, 3.10, 3.48, 3.86, 4.24)}
    cloak(k, pegs[2.34], 1.06, 0.42, vec(0.060, 0.066, 0.085))
    cloak(k, pegs[2.72], 0.90, 0.38, vec(0.135, 0.075, 0.038), k.wool, hood=False)
    hat(k, pegs[2.72].on(0.0, 0.01, 0.075, pitch=72, roll=7), 0.155, vec(0.045, 0.040, 0.036), vec(0.14, 0.07, 0.03))
    cloak(k, pegs[3.48], 1.12, 0.45, vec(0.115, 0.105, 0.085))
    hat(k, pegs[3.86].on(0.0, 0.01, 0.03, pitch=78, roll=-9), 0.175, vec(0.36, 0.25, 0.105), vec(0.045, 0.025, 0.016), k.plait, crown=0.10)
    # A bag with a long strap, and a scarf.
    g = pegs[4.24]
    k.rope([g.at(-0.01, 0, 0), g.at(-0.085, -0.34, 0.0)], 0.006, vec(0.35, 0.18, 0.09))
    k.rope([g.at(0.01, 0, 0), g.at(0.085, -0.34, 0.0)], 0.006, vec(0.35, 0.18, 0.09))
    bag(k, g.on(0, -0.36, 0.005))
    # The cask on its cradle.
    u, v = CASKS
    c = place(u, 0, v)
    for s in (-1, 1):
        k.beam(c.at(-0.36, 0.30, s * 0.0 - 0.22 + 0.44 * (s > 0)), c.at(0.36, 0.30, -0.22 + 0.44 * (s > 0)), 0.09, 0.12, DARK * 1.3, m=k.gawood, chip=0.010)
        for z in (-0.22, 0.22):
            k.beam(c.at(s * 0.31, 0, z), c.at(s * 0.30, 0.26, z), 0.09, 0.08, DARK * 1.2, up=c.x, m=k.gawood, chip=0.010, ends=False)
            k.knee(c.at(s * 0.34, 0.34, z), c.at(s * 0.25, 0.44, z), on_oak(DARK * 1.3), 0.08, 0.06, bow=0.02, parts=2)
    body = c.on(0, 0.655, -0.33, pitch=90)
    cask(k, body, 0.30, 0.68, HONEY_ * 0.72, 20, solid=False)
    # Its tap of pear wood in the head, a plug, and the towel round it.
    k.pole(c.at(0, 0.475, 0.33), c.at(0, 0.465, 0.47), 0.018, HONEY_ * 1.3, k.gawood, 9, 0.8)
    k.pole(c.at(0, 0.462, 0.43), c.at(0, 0.415, 0.432), 0.012, HONEY_ * 1.2, k.gawood, 8, 0.85)
    k.pole(c.at(0, 0.47, 0.43), c.at(0, 0.525, 0.43), 0.010, HONEY_ * 1.1, k.gawood, 7, 1.0)
    k.beam(c.at(-0.035, 0.53, 0.43), c.at(0.035, 0.53, 0.43), 0.014, 0.016, HONEY_ * 1.1, m=k.gawood, chip=0.003)
    k.solid(c, (-0.38, 0.38), (-0.36, 0.36), (0, 0.95))
    # The bucket under it, half full of what missed the jug.
    tub(k, c.on(0.01, 0, 0.475), 0.15, 0.21, HONEY_ * 0.8, vec(0.05, 0.026, 0.010))
    # On the cask: two jugs and the funnel. Beside it a small board on the wall with mugs on it and under it.
    for x, z, rr, h, tone, over in ((-0.16, -0.05, 0.085, 0.25, CLAY * 1.0, vec(0.055, 0.085, 0.035)), (0.13, -0.08, 0.070, 0.20, vec(0.26, 0.20, 0.125), None)):
        pass
    s0, s1 = w.at(5.55), w.at(7.60)
    shelf(k, f, (s0, s1), 1.50, 0.20)
    kinds = ("tankard", "clay", "pewter", "clay", "crock", "clay", "tankard", "gap", "crock", "pewter", "clay", "tankard", "clay")
    x = s0 + 0.09
    for n, kind in enumerate(kinds):
        g = f.on(x, 1.50, 0.10 + q.uniform(-0.02, 0.02), turn=q.uniform(-70, 70) + (180 if n % 3 == 0 else 0))
        if kind == "tankard":
            tankard(k, g, 0.045, q.uniform(0.11, 0.14), HONEY_ * q.uniform(0.6, 1.1), 0.0)
        elif kind == "clay":
            beaker(k, g, q.uniform(0.037, 0.045), q.uniform(0.09, 0.12), [CLAY * 0.9, vec(0.24, 0.17, 0.095), vec(0.085, 0.10, 0.05)][n % 3], 0.0)
        elif kind == "pewter":
            beaker(k, g, 0.040, 0.105, TIN * q.uniform(0.6, 1.0), 0.0, m=k.pewter)
        elif kind == "crock":
            crock(k, g, 0.078, q.uniform(0.21, 0.25), CLAY * q.uniform(0.8, 1.1), glazed=[vec(0.060, 0.085, 0.035), vec(0.20, 0.095, 0.03)][n % 2])
            x += 0.05
        x += 0.145
        if x > s1 - 0.06:
            break
    # Under the shelf hang four more on their pegs.
    for n, u in enumerate((5.95, 6.13, 7.02, 7.20)):
        p = f.on(w.at(u), 1.395, 0.10)
        k.pole(p.at(0, 0.03, -0.1), p.at(0, 0.05, 0.02), 0.008, HONEY_ * 0.7, k.gawood, 6, 1.0)
        g = p.on(0.0, 0.040, 0.0, roll=-90 + 8 * (n % 2), turn=90)
        if n % 2:
            beaker(k, p.on(0.062, -0.075, 0.0, turn=180, roll=14), 0.040, 0.105, [CLAY, vec(0.09, 0.105, 0.05)][n // 2], 0.0)
        else:
            beaker(k, p.on(0.062, -0.075, 0.0, turn=180, roll=14), 0.039, 0.10, TIN * 0.8, 0.0, m=k.pewter)
    # A lath with a towel, and the crate of a small table with the jug that goes round.
    t = place(5.60, 0, 10.34)
    for z in (-0.1, 0.1):
        plank(k, t, (-0.24, 0.24), sorted((z - 0.099, z + 0.099)), 0.62, 0.030, HONEY_ * 0.8, lambda x, z: 0.8 + 0.4 * wave(x * 6, z * 6, 95))
    for x in (-0.19, 0.19):
        for z in (-0.15, 0.15):
            k.beam(t.at(x, 0, z), t.at(x, 0.59, z), 0.040, 0.040, HONEY_ * 0.6, up=t.z, m=k.gawood, chip=0.005, ends=False)
        k.beam(t.at(x, 0.2, -0.15), t.at(x, 0.2, 0.15), 0.025, 0.04, HONEY_ * 0.55, m=k.gawood, chip=0.004)
    k.solid(t, (-0.24, 0.24), (-0.2, 0.2), (0, 0.62))
    crock(k, t.on(-0.08, 0.62, -0.05, turn=200), 0.10, 0.29, CLAY * 0.95, 16, vec(0.065, 0.090, 0.038))
    loaf(k, t.on(0.11, 0.62, 0.03, turn=25))
    rag(k, t.on(-0.06, 0.62, 0.2), vec(0.36, 0.31, 0.215), 0.20, 0.34, 0.20)


def loaf(k, f):
    """Half a loaf and the knife that it was cut with."""
    k.tint(k.food, vec(0.27, 0.135, 0.050), 0.04)
    rings = [[f.at(a * cos(t), max(0.0, 0.040 + b * sin(t)), z) for t in round_about(10)] for z, a, b in ((-0.085, 0.020, 0.018), (-0.075, 0.045, 0.034), (-0.04, 0.064, 0.046), (0.0, 0.070, 0.052))]
    skin(k.food, rings, (True, False))
    k.tint(k.food, vec(0.50, 0.38, 0.22), 0.03)
    k.food.face(rings[-1], f.z, [(0.07 * cos(t), 0.05 * sin(t)) for t in round_about(10)])
    k.plain(k.pewter, f.on(0.02, 0.001, 0.07, turn=70), (-0.10, 0.04), (0.0, 0.002), (-0.011, 0.011), TIN * 0.8)
    k.beam(f.on(0.02, 0.001, 0.07, turn=70).at(0.04, 0.008, 0), f.on(0.02, 0.001, 0.07, turn=70).at(0.135, 0.008, 0), 0.020, 0.015, DARK, m=k.gawood, chip=0.004)
    for _ in range(9):
        g = f.on(k.r.uniform(-0.1, 0.1), 0.0, k.r.uniform(0.0, 0.13))
        k.tint(k.clay, vec(0.42, 0.30, 0.16), 0.2)
        k.lathe(k.clay, g, [(0.004, 0), (0.003, 0.003), (0, 0.004)], 4)


def tub(k, f, r, high, base, full=None):
    """A pail of staves with a rope for its handle."""
    m, n = k.gawood, 13
    at = lambda s, t, y: f.at(s * cos(t), y, s * sin(t))
    for j in range(n):
        a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
        k.tint(m, base, 0.22)
        o, p = f.way(cos(a), 0, sin(a)), f.way(cos(b), 0, sin(b))
        up = high + (0.05 if j in (0, 1, 6, 7) else 0)
        g = 0.015
        m.face([at(r * 0.86, a + g, 0), at(r * 0.86, b - g, 0), at(r, b - g, up), at(r, a + g, up)], o + p, [(0, 0), (0.07, 0), (0.07, -up), (0, -up)], [o, p, p, o], [0.6, 0.6, 1.05, 1.05])
        m.face([at(r, a + g, up), at(r, b - g, up), at(r - 0.016, b - g, up), at(r - 0.016, a + g, up)], f.y, [(0, 0), (0.07, 0), (0.07, 0.02), (0, 0.02)])
        m.face([at(r - 0.016, a, up), at(r - 0.016, b, up), at(r * 0.84 - 0.01, b, 0.03), at(r * 0.84 - 0.01, a, 0.03)], -o - p, [(0, 0), (0.07, 0), (0.07, high), (0, high)], tones=[0.75, 0.75, 0.4, 0.4])
    for t in (0.18, 0.74):
        k.tint(k.black, FE * 1.3, 0.1)
        s = r * (0.86 + 0.14 * t) + 0.002
        k.lathe(k.black, f, [(s, high * t - 0.012), (s + 0.004, high * t), (s + 0.002, high * t + 0.012)], n)
    ale(k, f, r * 0.9, high * 0.42, vec(0.05, 0.03, 0.02) if full is None else full)
    k.rope([at(r * 1.0, 2 * pi / n, high + 0.03), at(r * 0.9, 1.3, high - 0.045), at(r * 1.02, pi * 0.98, high - 0.02)], 0.007, HEMP * 0.7)


def bag(k, f):
    """A bag of leather that closes with a flap."""
    k.tint(k.leather, vec(0.125, 0.066, 0.034), 0.05)
    rings = [[f.at(a * cos(t), y, 0.045 + b * sin(t)) for t in round_about(12)] for y, a, b in ((-0.02, 0.10, 0.016), (-0.07, 0.115, 0.030), (-0.14, 0.125, 0.040), (-0.20, 0.118, 0.038), (-0.235, 0.085, 0.020))]
    skin(k.leather, [[p + f.x * 0.0 for p in ring] for ring in rings])
    k.tint(k.leather, vec(0.105, 0.052, 0.027), 0.04)
    grid = [[f.at(x * (1 - 0.15 * t * t), -0.012 - 0.135 * t, 0.060 + 0.030 * sin(min(1, t * 1.5) * pi / 2) + 0.004 * (1 - (x / 0.1) ** 2)) for x in np.linspace(-0.108, 0.108, 7)] for t in np.linspace(0, 1, 6)]
    sheet(k.leather, grid, f.z, back=0.004)
    k.plain(k.pewter, f, (-0.012, 0.012), (-0.155, -0.125), (0.092, 0.098), BRASS * 0.8)


def east_side(r):
    """Between the door and Ede: cloaks, what hangs there as a pledge, and the strongbox on its chain."""
    k, q = r.k, r.r
    w = r.w["east"]
    f = w.f
    peg_rail(k, f, (w.at(11.52), w.at(13.55)), 1.84)
    ps = {v: peg(k, f, w.at(v), 1.84) for v in (11.66, 12.02, 12.38, 12.74, 13.10, 13.44)}
    cloak(k, ps[11.66], 1.18, 0.44, vec(0.085, 0.040, 0.030))
    cloak(k, ps[12.02], 1.02, 0.40, vec(0.052, 0.050, 0.046), k.wool)
    cloak(k, ps[12.74], 1.10, 0.43, vec(0.135, 0.115, 0.080), hood=True)
    hat(k, ps[13.10].on(0, 0.01, 0.03, pitch=76, roll=12), 0.16, vec(0.10, 0.060, 0.036))
    # A scarf over the last one.
    g = ps[13.44]
    k.tint(k.wool, vec(0.23, 0.045, 0.03), 0.05)
    for s, long in ((-1, 0.58), (1, 0.42)):
        grid = [[g.at(s * (0.022 + 0.006 * sin(5 * t)) + x * (1 - 0.3 * (1 - t)), 0.014 * cos(x * 20) - long * t, 0.012 + 0.012 * s + 0.010 * sin(x * 70 + 4 * t)) for x in np.linspace(-0.045, 0.045, 6)] for t in np.linspace(0, 1, 7)]
        sheet(k.wool, grid, f.z, back=0.004)
    # A low bench to pull one's boots off, with a pair under it.
    b = f.on(w.at(12.55), 0, 0.19)
    bench(k, b, 1.35, 0.40, 0.27, HONEY_ * 0.75, (-0.3, 0.35))
    boot(k, b.on(-0.32, 0, 0.02, turn=12), 0.33, lean=0.5)
    boot(k, b.on(-0.19, 0, 0.0, turn=-4), 0.33, lean=-0.7)
    for s in (0.26, 0.37):
        clog(k, b.on(s, 0, 0.03, turn=q.uniform(-14, 14)))


def clog(k, f, size=1.0, base=None):
    """A wooden shoe with its toe along Z."""
    base = PALE * 0.7 if base is None else base
    k.tint(k.gawood, base, 0.08)
    rings = []
    for z, a, y0, h in ((-0.125, 0.018, 0.022, 0.045), (-0.115, 0.034, 0.010, 0.060), (-0.06, 0.042, 0.016, 0.062), (0.0, 0.043, 0.020, 0.070), (0.03, 0.046, 0.010, 0.088), (0.07, 0.046, 0.006, 0.080), (0.11, 0.034, 0.010, 0.060), (0.135, 0.016, 0.022, 0.058), (0.145, 0.005, 0.036, 0.060)):
        rings.append([f.at(size * a * cos(t), size * (y0 + (h - y0) * (0.5 + 0.5 * sin(t))), size * z) for t in round_about(10, pi / 10)])
    skin(k.gawood, rings)
    k.tint(k.clay, SOOT * 0.6, 0.05)
    k.clay.face([f.at(size * 0.033 * cos(t), size * (0.068 + 0.014 * max(0.0, sin(t))), size * (-0.045 + 0.062 * sin(t))) for t in round_about(12)], f.y, [(0, 0)] * 12)


def ede(r):
    """The corner where she sits, two hands above the others, with the pledges at her back."""
    k, q = r.k, r.r
    u0, u1, v0, v1 = r.spec.box
    # The dais, with a corner cut off towards the room.
    a, h = 1.42, 0.19
    o = place(u1, 0, v1, 180)  # X to the west, Z to the north.
    n = 6
    for j in range(n):
        z0, z1 = a * j / n + 0.0015, a * (j + 1) / n - 0.0015
        far = lambda z: min(a, 2 * a - 0.52 - z)
        k.tint(k.gawood, HONEY_ * 0.72, 0.16)
        wear = lambda x, z: 0.65 + 0.8 * np.exp(-(((x - 0.95) / 0.35) ** 2 + ((z - 0.95) / 0.35) ** 2)) + 0.15 * wave(x * 3, z * 3, 61)
        cuts = [z0, z1] if not z0 < a - 0.52 < z1 else [z0, a - 0.52, z1]
        for c0, c1 in zip(cuts, cuts[1:]):
            ts = np.linspace(0, 1, 5)
            for s, t in zip(ts, ts[1:]):
                p = [(s * far(c0), c0), (t * far(c0), c0), (t * far(c1), c1), (s * far(c1), c1)]
                k.gawood.face([o.at(x, h, z) for x, z in p], UP, [(z + j * 0.2, -x) for x, z in p], tones=[wear(x, z) for x, z in p])
    edge = [(a, 0.0), (a, a - 0.52), (a - 0.52, a), (0.0, a)]
    for (x0, z0), (x1, z1) in zip(edge, edge[1:]):
        k.beam(o.at(x0 - 0.02, h / 2 - 0.018, z0 - 0.02), o.at(x1 - 0.02, h / 2 - 0.018, z1 - 0.02), 0.04, h - 0.03, DEEP * 1.6, m=k.gawood, chip=0.006, cut=0.4)
    k.solid(o, (0, a), (0, a - 0.52), (0, h))
    k.solid(o, (0, a - 0.52), (0, a), (0, h))
    chair = place(EDE[0], h, EDE[1], 225)
    high_chair(r, chair)
    r.spot("sit", 7.20, 15.16, 225, EDE, h + 0.80)
    # A rag rug that somebody gave her, and a footstool for the winter with a pan of coals.
    # A hanging behind her, against the draught.
    w = r.w["end"]
    hang(r, w.f.on(w.at(8.30), 0, 0), 1.02, 2.28, 0.24)
    # The strongbox by the eastern wall, on the dais, within reach.
    e = r.w["east"]
    box = strongbox(r, e.f.on(e.at(14.30), 0.0, 0.05))
    chain(k, [box.at(0.70, 0.20, 0.20), box.at(0.78, -0.05, 0.16), box.at(0.80, -0.06, 0.05), box.at(0.77, 0.30, -0.02)])
    # Over it her shelf: what belongs to the tables, and the light that she counts by.
    f = e.f
    x0 = e.at(13.86)
    shelf(k, f, (x0, x0 + 1.36), 1.33, 0.25, HONEY_ * 0.75)
    top = 1.33
    for n, (x, z) in enumerate(((0.08, 0.10), (0.175, 0.14), (0.10, 0.19))):
        cup(k, f.on(x0 + x, top, z, turn=40 * n), base=[vec(0.13, 0.06, 0.03), vec(0.075, 0.038, 0.022), vec(0.17, 0.095, 0.05)][n])
    scales(r, f.on(x0 + 0.43, top, 0.12, turn=8))
    dish(k, f.on(x0 + 0.72, top, 0.12), 0.055, BRASS * 0.5)
    lit_candle(r, f.on(x0 + 0.72, top + 0.005, 0.12), LUMENS["ede"], 0.13, 0.018)
    # A box without its lid, full of dice and men.
    g = f.on(x0 + 0.97, top, 0.125, turn=-6)
    k.plain(k.gawood, g, (-0.10, 0.10), (0, 0.012), (-0.07, 0.07), RED_ELM * 0.6)
    for x, z in (((-0.10, 0.10), (0.062, 0.070)), ((-0.10, 0.10), (-0.070, -0.062)), ((-0.10, -0.092), (-0.062, 0.062)), ((0.092, 0.10), (-0.062, 0.062)), ((-0.004, 0.004), (-0.062, 0.062))):
        k.plain(k.gawood, g, x, (0, 0.055), z, RED_ELM * 0.9)
    for _ in range(11):
        die(k, g.on(q.uniform(-0.080, -0.018), 0.012 + q.uniform(0, 0.018), q.uniform(-0.05, 0.05), turn=q.uniform(0, 90), pitch=q.uniform(-25, 25)), 0.0155, int(q.integers(1, 7)), q.uniform(0.75, 1.0))
    for j in range(13):
        k.tint(k.clay, vec(0.46, 0.38, 0.24) if j % 2 else vec(0.03, 0.02, 0.015), 0.15)
        k.lathe(k.clay, g.on(q.uniform(0.02, 0.080), 0.012 + 0.006 * (j % 4), q.uniform(-0.05, 0.05), pitch=q.uniform(-16, 16), roll=q.uniform(-16, 16)), [(0.014, 0), (0.0145, 0.005), (0.012, 0.008), (0, 0.0075)], 9)
    purse(k, f.on(x0 + 1.20, top, 0.12, turn=20), 0.048)
    # A file, a knife and a marked man that she has taken out of the game.
    k.pole(f.at(x0 + 0.30, top + 0.006, 0.20), f.at(x0 + 0.56, top + 0.005, 0.225), 0.005, FE * 2, k.black, 5, 0.8)
    # The tallies, in bundles on their nails under the shelf and above it.
    for n, x in enumerate((0.16, 0.34, 0.52, 0.70, 0.88, 1.06, 1.22)):
        bundle(k, f.on(x0 + x, 1.98 - 0.02 * (n % 2), 0.0), int(q.integers(5, 10)), q.uniform(0.15, 0.20))
    k.beam(f.at(x0 + 0.05, 2.0, 0.010), f.at(x0 + 1.33, 2.0, 0.010), 0.018, 0.055, HONEY_ * 0.55, m=k.gawood, chip=0.004, cut=0.6)
    keys(k, f.on(x0 + 1.30, 1.27, 0.20))


def bundle(k, f, count, long):
    """Tallies on a string, as they hang from a nail. It is the record of what was lost here, and who has the other half."""
    q = k.r
    k.pole(f.at(0, 0.02, 0.0), f.at(0, 0.03, 0.045), 0.003, IRON, k.iron, 5, 1.0)
    for j in range(count):
        g = f.on((j - count / 2) * 0.006 + q.normal(0, 0.002), 0.0, 0.022 + 0.011 * (j % 3), roll=-90 + q.normal(0, 7), pitch=q.normal(0, 4))
        tally(k, g.on(0.03, 0, 0), long * q.uniform(0.7, 1.1), PALE * q.uniform(0.5, 1.1), int(q.integers(2, 9)))
        k.pole(f.at(0, 0.025, 0.03), g.at(0.045, 0, 0), 0.0012, HEMP * 0.6, k.rope_batch, 3, 1.0, ends=False)


def keys(k, f):
    k.pole(f.at(0, 0, -0.03), f.at(0, 0.006, 0.02), 0.004, IRON, k.iron, 5, 1.0)
    ring = [f.at(0.032 * cos(t), -0.030 + 0.032 * sin(t), 0.008) for t in round_about(12)]
    for a, b in zip(ring, ring[1:] + ring[:1]):
        k.pole(a, b, 0.0028, FE * 2, k.black, 4, 1.0, ends=False)
    for turn, long in ((-14, 0.11), (2, 0.085), (15, 0.095)):
        g = f.on(0.03 * sin(turn * pi / 180), -0.060, 0.010 + 0.0003 * turn, roll=turn)
        k.pole(g.at(0, -0.012, 0), g.at(0, -long, 0), 0.0035, FE * 2, k.black, 5, 1.0)
        o = [g.at(0.012 * cos(t), 0.0 + 0.012 * sin(t), 0) for t in round_about(8)]
        for a, b in zip(o, o[1:] + o[:1]):
            k.pole(a, b, 0.0025, FE * 2, k.black, 4, 1.0, ends=False)
        k.plain(k.black, g, (0, 0.018), (-long, -long + 0.016), (-0.0015, 0.0015), FE * 2)


def hang(r, f, wide, top, foot):
    """A hanging of old red wool behind Ede, against the draught. It was round somebody's bed once, and has faded where its folds were."""
    k = r.k
    m = k.wool
    k.tint(m, vec(1, 1, 1), 0.01)
    cols, rows = 44, 8
    steps = np.cumsum([0.0] + [1 + 0.8 * wave(0.45 * i, 2.0, 971) for i in range(cols)])
    steps = steps / steps[-1]
    red, pale = vec(0.115, 0.026, 0.022), vec(0.215, 0.085, 0.060)
    g, tone = [], []
    for i in range(rows + 1):
        t = i / rows
        g.append([])
        tone.append([])
        for j in range(cols + 1):
            s = j / cols
            turn = 2 * pi * 5.2 * steps[j] + 0.6 * wave(3 * s, 1.5 * t, 972)
            deep = (0.010 + 0.028 * min(1.0, t / 0.3)) * (0.75 + 0.5 * wave(s * 5, 3, 973))
            fold = sin(turn)
            low = 0.05 * wave(s * 3, 7, 974) + 0.05 * s
            drop = 0.022 * sin(pi * ((s * 6) % 1)) if i == 0 else 0.0
            g[-1].append(f.at((s - 0.5) * wide * (1 - 0.05 * t) + 0.010 * cos(turn) * t, top - drop + (foot + low - top) * t, 0.050 + deep * fold))
            old = smooth(0.55 + 0.6 * fold + 0.5 * wave(s * 7, t * 3, 975)) * (0.75 - 0.35 * t)
            dirt = 1 - 0.40 * smooth((t - 0.75) / 0.25) * (0.6 + 0.4 * wave(s * 9, 3, 976))
            tone[-1].append(blend(red, pale, old) * (0.78 + 0.30 * fold) * dirt)
    sheet(m, g, f.z, tone)
    k.pole(f.at(-wide / 2 - 0.05, top + 0.022, 0.050), f.at(wide / 2 + 0.03, top + 0.014, 0.050), 0.012, HONEY_ * 0.5, k.gawood, 7, 0.95)
    for j in range(7):
        k.tint(k.black, FE * 1.6, 0.05)
        k.lathe(k.black, f.on((j / 6 - 0.5) * wide * 0.985, top + 0.014, 0.050, roll=90), [(0.016, -0.003), (0.020, 0.0), (0.016, 0.003)], 9)


def pledges(r):
    """What somebody had with them when they had nothing else: each with the half of a tally that hangs from it."""
    k, q = r.k, r.r
    w = r.w["end"]
    f = w.f
    side = lambda u: w.at(u)
    a, b = side(7.50), side(5.02)
    peg_rail(k, f, (a, b), 2.10)
    at = {u: peg(k, f, side(u), 2.10) for u in (7.34, 6.98, 6.60, 6.20, 5.78, 5.40, 5.14)}
    fiddle(r, at[7.34].on(0, -0.245, -0.045))
    k.rope([at[7.34].at(-0.012, 0.0, 0), at[7.34].at(0, -0.03, -0.015)], 0.002, HEMP * 0.6)
    tag(k, at[7.34].at(0.05, -0.02, 0.03), f.z)
    # A pan of copper.
    g = at[6.98]
    k.tint(k.pewter, vec(0.33, 0.135, 0.062), 0.05)
    k.lathe(k.pewter, g.on(0.0, -0.27, -0.055, pitch=90), [(0.0, 0.0), (0.112, 0.004), (0.128, 0.020), (0.135, 0.062), (0.141, 0.064), (0.139, 0.068), (0.128, 0.060), (0.118, 0.018), (0.0, 0.012)], 20)
    k.beam(g.at(0, -0.145, -0.03), g.at(0, 0.012, -0.02), 0.022, 0.008, FE * 1.5, up=f.z, m=k.black, chip=0.002)
    tag(k, g.at(0.02, -0.03, 0.0), f.z)
    # A belt with its purse and a knife in its sheath.
    g = at[6.60]
    for s, x in ((-1, -0.035), (1, 0.035)):
        pts = [g.at(0.0, 0.016, 0.0), g.at(x * 0.6, -0.06, 0.004), g.at(x, -0.30, 0.004), g.at(x * (1.0 if s < 0 else 0.8), -0.52 if s < 0 else -0.40, 0.004)]
        for c, d in zip(pts, pts[1:]):
            k.beam(c, d, 0.006, 0.030, vec(0.10, 0.045, 0.022), up=f.z if False else UP * 0 + f.x, m=k.leather, chip=0.001, ends=False)
    k.plain(k.pewter, g.on(-0.035, -0.53, 0.004), (-0.020, 0.020), (-0.024, 0.012), (-0.003, 0.005), BRASS)
    purse(k, g.on(0.030, -0.55, 0.010), 0.050, vec(0.19, 0.105, 0.05))
    k.pole(g.at(0.03, -0.40, 0.006), g.at(0.03, -0.465, 0.01), 0.004, HEMP * 0.5, k.rope_batch, 4, 1.0, ends=False)
    tag(k, g.at(0.03, -0.06, 0.02), f.z)
    # A cloak that is too good for its owner, lined with grey fur.
    cloak(k, at[6.20], 1.00, 0.42, vec(0.040, 0.055, 0.125), k.wool, hood=True)
    tag(k, at[6.20].at(0.07, -0.16, 0.16), f.z)
    drum_(r, at[5.78].on(0.0, -0.20, -0.05, pitch=82), 0.125, 0.12)
    k.rope([at[5.78].at(0, 0.012, 0), at[5.78].at(-0.06, -0.09, 0.03)], 0.003, HEMP * 0.6)
    k.rope([at[5.78].at(0, 0.012, 0), at[5.78].at(0.06, -0.09, 0.03)], 0.003, HEMP * 0.6)
    tag(k, at[5.78].at(-0.03, -0.05, 0.06), f.z)
    # A lantern with no horn in it, and a coil of good line.
    g = at[5.40]
    for j in range(5):
        rr = 0.135 + 0.008 * (j % 3)
        ring = [g.at(rr * 0.80 * sin(t) + 0.004 * j, 0.010 - rr * 1.25 * (1 - cos(t)), 0.012 * (j - 2)) for t in np.linspace(0, 2 * pi, 15)]
        for c, d in zip(ring, ring[1:]):
            k.pole(c, d, 0.0085, HEMP * 0.62, k.rope_batch, 5, 1.0, ends=False, spread=0.04)
    tag(k, g.at(0.05, -0.03, 0.05), f.z)
    # On the floor under them: an oar and a boat hook in the corner of the post, a pair of boots, a small anchor, a saw.
    x = side(5.02)
    oar(k, f.on(x - 0.02, 0, 0.26), f.on(x + 0.10, 0, 0.055), 2.52)
    k.pole(f.at(x + 0.13, 0.0, 0.30), f.at(x + 0.16, 2.45, 0.10), 0.017, HONEY_ * 0.7, k.gawood, 7, 0.85)
    tube(k, k.black, [f.at(x + 0.16, 2.43, 0.10), f.at(x + 0.161, 2.52, 0.095), f.at(x + 0.163, 2.56, 0.09)], [0.015, 0.010, 0.004], FE * 1.4, 6)
    tube(k, k.black, [f.at(x + 0.16, 2.47, 0.10), f.at(x + 0.15, 2.475, 0.145), f.at(x + 0.148, 2.445, 0.175), f.at(x + 0.149, 2.415, 0.18)], [0.009, 0.008, 0.007, 0.003], FE * 1.4, 6)
    # A chest with a flat lid bears what is small.
    c = f.on(side(7.02), 0, 0.02)
    k.block(c, (0, 1.16), (0.05, 0.40), (0, 0.42), on_oak(vec(0.042, 0.085, 0.078)), 0.010, m=k.oak, worn=0.1)
    plank(k, c, (-0.02, 1.18), (-0.01, 0.215), 0.436, 0.032, vec(1, 1, 1), lambda u, z: blend(vec(0.045, 0.095, 0.082), vec(0.17, 0.095, 0.045), 0.35 + 0.6 * wave(u * 4, z * 6, 99)))
    plank(k, c, (-0.02, 1.18), (0.219, 0.445), 0.436, 0.032, vec(1, 1, 1), lambda u, z: blend(vec(0.045, 0.095, 0.082), vec(0.17, 0.095, 0.045), 0.55 + 0.6 * wave(u * 4, z * 6, 99)))
    for x in (0.16, 1.0):
        k.plain(k.black, c, (x - 0.02, x + 0.02), (0.05, 0.405), (0.42, 0.426), FE * 1.3, skip="b")
        k.plain(k.black, c, (x - 0.02, x + 0.02), (0.436, 0.442), (0.0, 0.447), FE * 1.3, skip="d")
    k.plain(k.black, c, (0.53, 0.63), (0.28, 0.40), (0.42, 0.428), FE * 1.5, skip="b")
    k.solid(c, (0, 1.16), (0, 0.44), (0, 0.44))
    boot(k, c.on(0.20, 0.442, 0.18, turn=24), 0.36, vec(0.16, 0.085, 0.040), lean=-0.5)
    boot(k, c.on(0.35, 0.442, 0.16, turn=8), 0.36, vec(0.16, 0.085, 0.040), lean=0.9)
    tag(k, c.at(0.24, 0.80, 0.24), f.z)
    k.block(c, (0.56, 0.80), (0.438, 0.55), (0.10, 0.27), RED_ELM, 0.006, m=k.gawood)
    strap(k, c, (0.67, 0.69), (0.095, 0.275), 0.551, 0.554, BRASS)
    glove(k, c.on(0.97, 0.438, 0.20, turn=30))
    glove(k, c.on(1.05, 0.452, 0.22, turn=62), side=-1)
    anchor(k, c.on(0.36, 0, 0.56, turn=20))


def oar(k, foot, head, long):
    """An oar on its handle, with its blade up under the joists."""
    a, b = foot.at(0, 0, 0), head.at(0, long, 0)
    way = unit(b - a)
    p = lambda t: a + (b - a) * t
    tube(k, k.gawood, [p(0), p(0.05), p(0.06), p(0.45), p(0.72)], [0.018, 0.018, 0.026, 0.026, 0.022], PALE * 0.75, 8)
    x = head.x
    z = np.cross(x, way)
    rows = [(0.70, 0.022, 0.020), (0.76, 0.040, 0.014), (0.82, 0.066, 0.011), (0.94, 0.074, 0.009), (1.0, 0.070, 0.008)]
    k.tint(k.gawood, PALE * 0.7, 0.03)
    skin(k.gawood, [[p(t) + x * w * cos(q) + z * h * sin(q) for q in round_about(8)] for t, w, h in rows])
    for t in (0.35, 0.37, 0.39):
        k.pole(p(t), p(t + 0.012), 0.031, vec(0.13, 0.06, 0.03), k.leather, 8, 1.0, ends=False)


def anchor(k, f):
    """The grapnel of a small boat, on the floor."""
    tube(k, k.black, [f.at(-0.14, 0.035, 0), f.at(0.12, 0.045, 0)], [0.011, 0.014], RUST * 1.3, 7)
    for t in round_about(4, 0.35):
        c, s = cos(t), sin(t)
        pts = [f.at(0.11, 0.045, 0), f.at(0.155, 0.055 + 0.05 * c, 0.05 * s), f.at(0.145, max(0.012, 0.06 + 0.11 * c), 0.11 * s), f.at(0.09, max(0.010, 0.065 + 0.14 * c), 0.14 * s)]
        tube(k, k.black, pts, [0.012, 0.011, 0.010, 0.004], RUST * 1.3, 6)
    ring = [f.at(-0.165 + 0.028 * cos(t), 0.035 + 0.028 * sin(t) * 0.7, 0.02 * sin(t)) for t in round_about(10)]
    for a, b in zip(ring, ring[1:] + ring[:1]):
        k.pole(a, b, 0.005, RUST * 1.3, k.black, 5, 1.0, ends=False)


def south_side(r):
    """The long board, the bench behind it, and the slate."""
    k, q = r.k, r.r
    f = place(BOARD[0], 0, BOARD[1])
    long_board(r, f)
    yoke_lamp(r, place(BOARD[0] - 0.25, 0, BOARD[1]))
    w = r.w["end"]
    b = w.f.on(w.at(2.75), 0, 0.20)
    bench(k, b, 3.3, 0.45, 0.30, HONEY_ * 0.8, (-1.2, -0.45, 0.3, 1.15), split=True)
    pelt(k, b.on(0.95, 0.45, 0.0), 0.66, 0.42, 0.09, vec(0.30, 0.215, 0.135))
    hat(k, b.on(-0.84, 0.452, -0.02, turn=30), 0.165, vec(0.052, 0.050, 0.046), vec(0.10, 0.05, 0.02))
    beaker(k, b.on(-0.08, 0.45, 0.05, turn=140), base=CLAY * 0.85, full=0.3)
    slate_board(r, w, w.at(3.55), 1.46)
    for u in (1.60, 2.45, 3.20):
        r.spot("sit", 4.95, 16.12, 180, (u, 16.60), 0.45)
    r.spot("stand", BOARD[0] + 2.32, BOARD[1], 270)
    r.spot("stand", 3.65, 14.92, 0)
    r.spot("stand", 1.75, 14.92, 0)


def round_the_dice(r):
    """The stools stand as people pushed them back."""
    k = r.k
    u, v = DICE
    f = place(u, 0, v)
    dice_table(r, f)
    for a, s, high, rr, base, legs, kind, mended in ((8, 1.03, 0.50, 0.170, HONEY_ * 0.9, 3, "round", False), (82, 1.10, 0.47, 0.155, PALE * 0.72, 3, "round", True), (150, 1.00, 0.52, 0.160, RED_ELM, 4, "square", False), (215, 1.16, 0.48, 0.175, DARK * 1.7, 3, "round", False), (292, 1.02, 0.50, 0.160, HONEY_ * 1.15, 4, "round", False)):
        t = np.radians(a)
        x, z = s * cos(t), s * sin(t)
        stool(k, f.on(x, 0, z, turn=k.r.uniform(-30, 30)), high, rr, base, legs, kind, mended)
        out = (s + 0.45)
        r.spot("sit", u + out * cos(t), v + out * sin(t), (270 - a) % 360, (u + x, v + z), high)
    return f


def beside_the_cloth(r):
    k = r.k
    w = r.w["west"]
    hanging_cloth(r, w, w.at(FORTUNE), 2.43, 1.52, 1.52)
    f = place(1.06, 0, FORTUNE)
    tables_cask(r, f)
    stool(k, place(1.10, 0, FORTUNE - 0.74), 0.47, 0.16, HONEY_ * 0.8)
    stool(k, place(1.16, 0, FORTUNE + 0.76, 20), 0.46, 0.17, PALE * 0.62, 3, "round")
    r.spot("sit", 1.58, FORTUNE - 0.78, 0, (1.10, FORTUNE - 0.74), 0.47)
    r.spot("sit", 1.64, FORTUNE + 0.80, 180, (1.16, FORTUNE + 0.76), 0.46)


def by_the_fire(r):
    k, q = r.k, r.r
    f = place(BRAZIER[0], 0, BRAZIER[1])
    brazier(r, f)
    # Charcoal in a basket, and a low stool with a pair of gloves to dry.
    b = place(3.62, 0, 12.78)
    k.tint(k.plait, vec(0.19, 0.115, 0.05), 0.05)
    k.lathe(k.plait, b, [(0.145, 0), (0.17, 0.10), (0.185, 0.20), (0.195, 0.215), (0.185, 0.235), (0.17, 0.21), (0.155, 0.12)], 15)
    for j in range(46):
        a, s = q.uniform(0, 2 * pi), 0.155 * q.random() ** 0.5
        g = b.on(s * cos(a), 0.13 + 0.06 * (1 - s / 0.16) + q.uniform(0, 0.03), s * sin(a), turn=q.uniform(0, 180), pitch=q.uniform(40, 120))
        k.pole(g.at(0, -0.035, 0), g.at(0, 0.035, 0), q.uniform(0.010, 0.019), vec(0.014, 0.013, 0.013) * q.uniform(0.7, 1.8), k.clay, 6, 0.9)
    k.drum(b, 0.19, (0, 0.30))
    s = place(2.47, 0, 13.22, 35)
    stool(k, s, 0.33, 0.15, HONEY_ * 0.7)
    glove(k, s.on(-0.04, 0.33, 0.0, turn=15))
    glove(k, s.on(0.055, 0.335, -0.01, turn=-20), side=-1)


def litter(r):
    """What falls and is swept on Saturdays: rushes, shells of nuts, a die that nobody has found."""
    k, q = r.k, r.r
    u0, u1, v0, v1 = r.spec.box
    for _ in range(520):
        side = q.random()
        if side < 0.72:
            # Along the walls and under the tables they lie, and where people walk they do not.
            for _ in range(12):
                u, v = q.uniform(u0 + 0.05, u1 - 0.05), q.uniform(v0 + 0.05, v1 - 0.05)
                if q.random() > traffic(u, v) * 1.25:
                    break
        else:
            c = [(1.0, 13.7), (3.0, 15.6), (6.45, 13.6), (2.8, 16.5), (1.0, 11.2), (6.45, 10.9)][int(q.integers(6))]
            u, v = c[0] + q.normal(0, 0.4), c[1] + q.normal(0, 0.25)
            if not (u0 + 0.05 < u < u1 - 0.05 and v0 + 0.05 < v < v1 - 0.05):
                continue
        a, long = q.uniform(0, pi), q.uniform(0.05, 0.28)
        k.straw.brush = vec(0.20, 0.145, 0.068) * q.uniform(0.35, 1.15)
        d, w = vec(cos(a), 0, sin(a)) * long / 2, vec(-sin(a), 0, cos(a)) * q.uniform(0.0014, 0.003)
        u, v = min(max(u, u0 + long / 2 + 0.01), u1 - long / 2 - 0.01), min(max(v, v0 + long / 2 + 0.01), v1 - long / 2 - 0.01)
        p, h = vec(u, 0.0035 + q.uniform(0, 0.006), v), q.uniform(-0.002, 0.006)
        k.straw.face([HOUSE.at(*e) for e in (p - d - w, p - d + w, p + d + w * 0.5 + UP * h, p + d - w * 0.5 + UP * h)], UP, [(0, 0)] * 4)
    for c, n in (((2.2, 16.35), 26), ((6.0, 14.6), 16), ((1.5, 14.1), 12), ((3.4, 10.55), 14), ((4.9, 15.9), 12)):
        for _ in range(n):
            g = place(c[0] + q.normal(0, 0.22), 0.002, c[1] + q.normal(0, 0.12), q.uniform(0, 360)).on(pitch=q.uniform(-40, 40))
            k.tint(k.clay, vec(0.17, 0.095, 0.045), 0.3)
            s = q.uniform(0.006, 0.010)
            k.lathe(k.clay, g, [(s, 0.002), (s * 0.8, s * 0.6), (0, s * 0.9)], 5)
    die(k, place(4.28, 0.0, 16.42, 25), 0.0155, 1, 0.6)
    penny(k, place(7.72, 0.0, 12.72), face=1, base=vec(0.5, 0.42, 0.32))


def make(r):
    k = r.k
    for name, (where, metres) in PARTS.items():
        k.batches[name] = Patch(k, where, metres)
    floor(r)
    r.joists(base=TIMBER * 0.85, step=0.74, wide=0.15)
    for side in r.w:
        r.hem(side)
        wainscot(r, side)
        limewash(r, side)
    r.doorways()
    r.windows(TIMBER * 0.7)
    post = timbers(r)
    f = round_the_dice(r)
    cross_lamp(r, f.on(0.02, 0, 0.0), post)
    nook(r)
    beside_the_cloth(r)
    by_the_fire(r)
    south_side(r)
    north_side(r)
    east_side(r)
    ede(r)
    pledges(r)
    horns(r, post.on(0.112, 2.02 - 0.06, 0.0, turn=90))
    litter(r)
    w = r.w["front"]
    lantern(r, w.f, w.at(5.02), 2.36, LUMENS["wall"], 0.12, 0.24)


# Where the eye is, where it looks, and the angle from top to bottom: U, height over the floor, V.
VIEWS = dict(
    dice=((7.55, 1.62, 12.55), (6.15, 0.75, 13.9), 60), board=((5.55, 1.60, 15.05), (1.9, 0.75, 15.8), 62), merels=((2.05, 1.55, 11.9), (0.85, 0.85, 11.05), 62),
    wheel=((3.0, 1.55, 14.3), (0.5, 1.45, 13.7), 62), ede=((5.9, 1.60, 14.55), (8.45, 1.05, 15.95), 66), casks=((6.1, 1.58, 12.3), (6.45, 1.0, 10.0), 66),
    east=((6.2, 1.60, 12.0), (8.86, 1.1, 13.6), 66), fire=((4.35, 1.55, 14.45), (2.9, 0.5, 13.1), 62), pledge=((6.0, 1.58, 14.9), (6.2, 1.15, 16.8), 68))
