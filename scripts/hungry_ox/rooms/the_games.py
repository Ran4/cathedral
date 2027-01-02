"""Ede Rook's room of the Hungry Ox: the table for dice, the long board for coins, the merels, and she herself who sees it all.

Sea green, as the one who paints this house had it left over, and then thirty years of tallow and charcoal. The table for
dice is the capstan of a barge, and the lamp over the long board is an ox yoke. What people could not pay with hangs on
the wall behind Ede, each with its tally, until they come for it.
"""
from functools import wraps
from math import ceil, cos, hypot, pi, sin

import drape as gravity
import grain
import numpy as np
import pictures
from paint_games import GAP, PLACES, WIDE
from shell import *  # noqa: F403

pictures.add("gaboard", 1.0)
pictures.add("galime", 2.3)
pictures.add("games", 1.0)
# The things that lie in the one picture, and how many metres each of them covers there.
PARTS = dict(fortune=("wheel", 1.0), baize=("baize", 1.0), bone=("bone", 0.1), glaze=("glaze", 0.42), pewter=("pewter", 0.36), leather=("leather", 0.46), weave=("weave", 0.26),
             black=("black", 0.36), wool=("wool", 0.44), fleece=("fleece", 0.40), plait=("plait", 0.26), hemp=("hemp", 0.14), slate=("slate", 0.7), food=("food", 0.26))
pictures.KINDS.update({name: ("games", None) for name in PARTS})
# The wood of this room lies in the one picture that all the rooms have (`grain.py`), but its brush is the colour that the thing has.
pictures.KINDS.update(oak=("board", None), gawood=("board", None))
pictures.TILES["gawood"] = 1.0
CLEFT, SAWN, GREYED, PINE, SMOKED, SILVER, ASH, ELM = range(8)
# What was made to stand in a room like this is of cleft oak more often than not, and seldom of a board with a great flame in it.
grain.THINGS = np.array((6, 1, 3, 1, 4, 4, 1, 2))
TOUCHES = []
# The floor without what lies along its walls.
SPACE = (0.62, 8.68, 10.18, 16.62)
FINE = dict(gawood=0.34, gaboard=0.30, fortune=0.30, baize=0.10, wool=0.25, weave=0.25, leather=0.25, black=0.30)

# What a thing gives back of the light. The green is the colour that the room is known for.
DEEP, WASH, TRIM = vec(0.034, 0.080, 0.071), vec(0.088, 0.148, 0.130) * 0.86, vec(0.34, 0.27, 0.15)
PALE, HONEY_, DARK, RED_ELM = vec(0.31, 0.205, 0.114), vec(0.190, 0.105, 0.050), vec(0.078, 0.046, 0.026), vec(0.165, 0.073, 0.036)
GREY, TARRED = vec(0.215, 0.172, 0.122), vec(0.050, 0.031, 0.019)
FE, RUST, BRASS, TIN = vec(0.034, 0.032, 0.032), vec(0.075, 0.042, 0.027), vec(0.190, 0.122, 0.046), vec(0.155, 0.150, 0.140)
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


def of(kind):
    """What a function makes is of one kind of wood. The first thing that it is given is the room or its tools."""

    def one(make):
        @wraps(make)
        def made(r, *a, **more):
            m = getattr(r, "k", r).gawood
            was, m.kind = m.kind, kind
            out = make(r, *a, **more)
            m.kind = was
            return out

        return made

    return one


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
    each = tones is not None and isinstance(tones[0], list)
    tone = lambda i, j=None: 1.0 if tones is None else tones[i] if not each else np.mean(tones[i], 0) if j is None else tones[i][j % n]
    for i in range(rows - 1):
        for j in range(n):
            k = (j + 1) % n
            m.face([g[i, j], g[i, k], g[i + 1, k], g[i + 1, j]], way[i, j] + way[i, k] + way[i + 1, j] + way[i + 1, k],
                   [(over[j], -down[i]), (over[j + 1], -down[i]), (over[j + 1], -down[i + 1]), (over[j], -down[i + 1])], [way[i, j], way[i, k], way[i + 1, k], way[i + 1, j]], [tone(i, j), tone(i, k), tone(i + 1, k), tone(i + 1, j)])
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


def plank(k, f, x, z, top, thick, base, wear=None, m=None, chip=0.007, cut=0.30, rough=0.004, spread=0.14, ends=True, skip_under=False):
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


def disc(k, m, f, r, high, thick, base, n=16, dish=0.0, wear=(1.0, 1.0), chip=0.008, under=True, wobble=0.0, spread=0.12):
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


def wet_rings(k, f, spots, base=vec(0.088, 0.052, 0.029)):
    """Where a mug has stood with ale on its foot: a ring that is not whole, and here and there two of them."""
    for x, z, r in spots:
        a, far, n = k.r.uniform(0, 6), k.r.uniform(2.2, 4.6), 12
        k.tint(k.clay, base * k.r.uniform(0.8, 1.3), 0.05)
        for j in range(n):
            t0, t1 = a + far * j / n, a + far * (j + 1) / n
            w0, w1 = (0.0006 + 0.0019 * sin(pi * t) ** 0.6 * (1 + 0.5 * sin(9 * t + a)) for t in (j / n, (j + 1) / n))
            k.clay.face([f.at(x + (r + s) * cos(t), 0.0009, z + (r + s) * sin(t)) for t, s in ((t0, -w0), (t0, w0), (t1, w1), (t1, -w1))], f.y, [(0, 0)] * 4)


def tallow(k, f, spots):
    """Drops that fell from the lamp over it, and set as they lay."""
    for x, z, r in spots:
        k.tint(k.wax, vec(0.56, 0.46, 0.28), 0.1)
        turn = k.r.uniform(0, 6)
        k.lathe(k.wax, f.on(x, -0.0005, z, turn=np.degrees(turn)), [(r, 0.0), (r * 0.72, r * 0.20 + 0.0006), (0, r * 0.26 + 0.0008)], 7)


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
    pts = [f.at(r - 0.004 + out * sin(pi * t) ** 0.7, y0 + (y1 - y0) * t, 0) for t in np.linspace(0, 1, 6)]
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
        k.tint(m, base, 0.09)
        way = f.way(cos((a + b) / 2), 0.05, sin((a + b) / 2))
        g = 0.012
        m.face([at(r * 1.10, a + g, 0), at(r * 1.10, b - g, 0), at(r * 0.94, b - g, high), at(r * 0.94, a + g, high)], way, [(0, 0), (0.03, 0), (0.03, -high), (0, -high)], tones=[0.7, 0.7, 1.1, 1.1])
        m.face([at(r * 0.94, a, high), at(r * 0.94, b, high), at(r * 0.80, b, high), at(r * 0.80, a, high)], f.y, [(0, 0), (0.03, 0), (0.03, 0.01), (0, 0.01)], tones=[1.2] * 4)
        # Within, no deeper than one sees: what lies under the ale is taken out when the light is made, and then there is a hole.
        low = high * (0.3 + 0.62 * full) - 0.003 if full else high * 0.3
        m.face([at(r * 0.80, a, high), at(r * 0.80, b, high), at(r * 0.82, b, low), at(r * 0.82, a, low)], -way, [(0, 0), (0.03, 0), (0.03, high), (0, high)], tones=[0.8, 0.8, 0.45, 0.45])
    for t in (0.16, 0.72):
        s = r * (1.10 - 0.16 * t) + 0.0015
        k.tint(k.gawood, PALE * 0.75, 0.1)
        k.lathe(k.gawood, f, [(s, high * t - 0.008), (s + 0.0028, high * t - 0.005), (s + 0.0028, high * t + 0.005), (s, high * t + 0.008)], n)
    if full:
        ale(k, f, r * 0.82, high * (0.3 + 0.62 * full), foam=full > 0.9)
    k.beam(f.at(r * 1.02, high * 0.80, 0), f.at(r * 1.95, high * 0.74, 0), 0.018, 0.016, base * 0.9, m=m, chip=0.003)
    k.beam(f.at(r * 1.06, high * 0.24, 0), f.at(r * 1.85, high * 0.34, 0), 0.018, 0.016, base * 0.9, m=m, chip=0.003)
    k.beam(f.at(r * 1.84, high * 0.28, 0), f.at(r * 1.90, high * 0.84, 0), 0.018, 0.016, base * 0.9, up=f.x, m=m, chip=0.003)


def beaker(k, f, r=0.040, high=0.105, base=CLAY, full=0.6, ear=True, m=None, n=11):
    """A mug of clay or of pewter with a belly, glazed as far as the potter could hold it."""
    m = m or k.glaze
    base = base * k.r.uniform(0.50, 0.78)
    k.tint(m, base, 0.06)
    skin(m, [[f.at(s * r * cos(t), y * high, s * r * sin(t)) for t in round_about(n)] for s, y in ((0.80, 0), (1.04, 0.24), (1.08, 0.42), (0.97, 0.74), (0.99, 1.0))], (False, False), [0.72, 0.95, 1.05, 1.0, 1.08])
    k.lathe(m, f, [(r * 0.99, high), (r * 0.90, high), (r * 0.90, high * (0.45 + 0.45 * full if full else 0.9) - 0.003)], n)
    if not full:
        k.tint(k.clay, base * 0.10, 0.1)
        k.clay.face([f.at(0.91 * r * cos(t), high * 0.90, 0.91 * r * sin(t)) for t in round_about(n)], f.y, [(0, 0)] * n)
    if full:
        ale(k, f, r * 0.9, high * (0.45 + 0.45 * full))
    if ear:
        handle(k, m, f, r * 0.98, high * 0.24, high * 0.84, r * 0.62, r * 0.13, base)


def crock(k, f, r=0.085, high=0.25, base=CLAY, n=18, glazed=None, ear=True):
    """A jug with a broad belly. The potter held it by its foot when he dipped it, and the glaze has run down from there."""
    m, q = k.glaze, k.r
    glazed = base if glazed is None else glazed
    rows = [(0.66, 0), (0.72, 0.03), (0.84, 0.11), (0.94, 0.19), (0.99, 0.27), (1.01, 0.35), (1.0, 0.43), (0.94, 0.53), (0.82, 0.64), (0.62, 0.76), (0.55, 0.83), (0.57, 0.92), (0.66, 1.0), (0.58, 0.99), (0.47, 0.80), (0.3, 0.6)]
    # No two potters make one shape: round, tall with its belly high up, or squat.
    kind = int(q.integers(3))
    if kind == 1:
        rows = [(a * (0.86 if y < 0.9 else 0.95) * (1 + 0.14 * sin(pi * min(1, y * 1.25))), y) for a, y in rows]
        r, high = r * 0.93, high * 1.10
    elif kind == 2:
        rows = [(a * (1.0 + 0.10 * sin(pi * y)), y) for a, y in rows]
        r, high = r * 1.06, high * 0.86
    turn = q.uniform(0, 6)
    runs = [0.33 + 0.07 * sin(a + turn) + (q.uniform(-0.20, -0.08) if q.random() < 0.3 else q.uniform(-0.03, 0.05)) for a in round_about(n)]
    runs = [min(0.41, max(0.205, e)) for e in runs]
    runs = [(runs[j - 1] + 2 * runs[j] + runs[(j + 1) % n]) / 4 for j in range(n)]
    wob = [1 + 0.014 * sin(2 * a + turn) for a in round_about(n)]
    k.tint(m, vec(1, 1, 1), 0.03)
    # Two rows of corners follow the line where it ended, close to each other.
    up = lambda i, j, y: runs[j] + (0.008 if i == 5 else -0.008) if i in (4, 5) else y
    rings = [[f.at(r * a * e * cos(t), high * up(i, j, y), r * a * e * sin(t)) for j, (t, e) in enumerate(zip(round_about(n), wob))] for i, (a, y) in enumerate(rows)]
    tones = [[(base * (0.9 + 0.2 * (i == 0)) if i < 5 else glazed * (0.80 + 0.55 * (i == 5))) * (0.45 if i > 13 else 1.0) for j in range(n)] for i, (a, y) in enumerate(rows)]
    skin(m, rings, (False, True), tones)
    if ear:
        handle(k, m, f, r * 0.58, high * 0.46, high * 0.90, r * 0.78, r * 0.13, glazed, 6)
    # The lip that it pours with.
    k.tint(m, glazed, 0.05)
    a, b = r * 0.60, high
    m.face([f.at(-a * 0.8, b, a * 0.55), f.at(-a * 0.8, b, -a * 0.55), f.at(-a * 1.42, b + 0.003, 0)], f.y, [(0, 0), (0.03, 0), (0.015, 0.03)])
    for s in (-1, 1):
        m.face([f.at(-a * 0.8, b, s * a * 0.55), f.at(-a * 1.42, b + 0.003, 0), f.at(-a * 0.85, b * 0.90, 0)], f.way(-0.3, -0.5, s), [(0, 0), (0.03, 0), (0.015, 0.03)])


def penny(k, f, r=0.0138, face=0, base=None, top=True):
    """A worn penny, or a spark as they say here. Most are of bad silver, and a few of copper."""
    m, n, h = k.bone, 10 if top else 8, 0.0024
    m.brush = (vec(0.31, 0.295, 0.27) if k.r.random() < 0.68 else vec(0.31, 0.165, 0.092)) * k.r.uniform(0.55, 1.15) if base is None else base
    ring = [(cos(t), sin(t)) for t in round_about(n, k.r.uniform(0, 1))]
    y = (288 + 48 * face + 24) / 400
    if top:
        m.lay([f.at(r * a, h, r * b) for a, b in ring], f.y, [(0.5 + 0.40 * a, y + 0.0575 * b) for a, b in ring])
    for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]):
        m.lay([f.at(r * a, 0, r * b), f.at(r * c, 0, r * d), f.at(r * c, h, r * d), f.at(r * a, h, r * b)], f.way(a + c, 0, b + d), [(0.1, y)] * 4, tones=[0.7] * 4)


def pennies(k, f, count, face=0):
    """A pile that somebody has straightened with two fingers."""
    for j in range(count):
        penny(k, f.on(k.r.normal(0, 0.0012), 0.0024 * j, k.r.normal(0, 0.0012)), 0.0138 * k.r.uniform(0.92, 1.05), face, top=j == count - 1)


def die(k, f, size=0.0175, up=6, tone=1.0):
    """A die of bone. Opposite faces make seven, for Ede looks at them every night."""
    m, s = k.bone, size / 2
    m.brush = vec(0.74, 0.68, 0.55) * tone * k.r.uniform(0.85, 1.05)
    side = {1: 2, 2: 3, 3: 1, 4: 5, 5: 4, 6: 3}[up]
    other = ({1, 2, 3, 4, 5, 6} - {up, 7 - up, side, 7 - side})
    front = min(other)
    c = s * 0.89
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
                m.lay([o + v * p * s + w * q * c - u * c, o + v * p * s + w * q * c + u * c, o + v * p * c + w * q * s + u * c, o + v * p * c + w * q * s - u * c], v * p + w * q, [(0.3, 0.985)] * 4, tones=[0.80] * 4)
    for p in (-1, 1):
        for q in (-1, 1):
            for t in (-1, 1):
                m.lay([o + axes[0] * p * s + axes[1] * q * c + axes[2] * t * c, o + axes[0] * p * c + axes[1] * q * s + axes[2] * t * c, o + axes[0] * p * c + axes[1] * q * c + axes[2] * t * s], axes[0] * p + axes[1] * q + axes[2] * t, [(0.3, 0.985)] * 3, tones=[0.66] * 3)


def cup(k, f, r=0.038, high=0.095, base=vec(0.13, 0.062, 0.030)):
    """A cup of boiled leather for the dice, sewn down one side."""
    m = k.leather
    k.tint(m, base, 0.12)
    k.lathe(m, f, [(r * 0.86, 0), (r * 0.9, high * 0.06), (r * 0.96, high * 0.5), (r * 1.06, high * 0.95), (r * 1.06, high), (r * 0.98, high), (r * 0.88, high * 0.5)], 12)
    k.tint(m, base * 0.4, 0.05)
    k.clay.brush = base * 0.14
    k.clay.face([f.at(0.95 * r * cos(t), high * 0.84, 0.95 * r * sin(t)) for t in round_about(12)], f.y, [(0, 0)] * 12)
    k.tint(k.clay, vec(0.30, 0.22, 0.12), 0.05)
    for j in range(6):
        y = high * (0.12 + 0.14 * j)
        s = r * (0.92 + 0.13 * y / high) + 0.001
        k.clay.face([f.at(s, y, -0.004), f.at(s, y + 0.002, 0.004), f.at(s, y + 0.005, 0.004), f.at(s, y + 0.003, -0.004)], f.x, [(0, 0)] * 4)


# ------------------------------------------------------------------------------------------------- what one sits on
def stool(k, f, high=0.47, r=0.165, base=None, legs=3, kind="round", mended=False, up=True):
    """Three legs wedged into a slab. No two of them came from the same hand."""
    base = HONEY_ if base is None else base
    q = k.r
    if kind == "round":
        disc(k, k.gawood, f, r, high, q.uniform(0.034, 0.05), base, 22, 0.008, (1.22, 0.92), wobble=0.007)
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
        tube(k, k.gawood, [foot, foot + (head - foot) * 0.2, mid, head], [0.013, 0.017, 0.020, 0.015], base * 0.72 * q.uniform(0.85, 1.1), 6)
        # Where the leg comes up through the seat, with its wedge.
        if kind == "round":
            g = f.on(r * 0.56 * cos(a), high - 0.0030, r * 0.56 * sin(a))
            k.tint(k.gawood, base * 0.55, 0.1)
            k.gawood.face([g.at(0.014 * cos(t), 0, 0.014 * sin(t)) for t in round_about(8)], f.y, [(0.014 * cos(t), 0.002 * sin(t)) for t in round_about(8)])
        feet.append(mid - (head - foot) * 0.14)
    if legs == 4 or q.random() < 0.5:
        for a, b in zip(feet, feet[1:] + feet[:1]):
            k.pole(a, b, 0.0095, base * 0.62, k.gawood, 5, 1.0, ends=False)
    if mended:
        a = 2 * pi / legs + turn
        foot, head = f.at(r * 1.14 * cos(a), 0, r * 1.14 * sin(a)), f.at(r * 0.60 * cos(a), high - 0.03, r * 0.60 * sin(a))
        way = head - foot
        k.pole(foot + way * 0.30 + f.way(0.02, 0, 0.012), foot + way * 0.62 + f.way(0.016, 0, 0.01), 0.011, PALE, k.gawood, 5, 1.0)
        for t in (0.34, 0.37, 0.40, 0.53, 0.56, 0.59):
            k.pole(foot + way * t, foot + way * (t + 0.024), 0.031, HEMP * 0.55, k.rope_batch, 7, 1.0, ends=False)
    if up:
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
def furrows(q, count, thin=0.030, broad=0.075):
    """How cloth falls: a few folds, each with a place, a width and a height of its own where it begins. Between them it is slack."""
    them = [((j + q.uniform(0.1, 0.9)) / count, q.uniform(thin, broad), q.uniform(0.0, 0.40) if j % 3 else 0.0, q.normal(0, 0.05), q.uniform(0.55, 1.3)) for j in range(count)]
    return lambda s, t: sum(a * np.exp(-(((s - c - lean * t) / w) ** 2)) * smooth((t - t0) / 0.28) for c, w, t0, lean, a in them)


def fallen(m, f, p, base, size=(10, 26), mud=0.13, seed=0, all_=False):
    """What `drape` has worked out, smooth, with the dirt of the street in its hem and the dark that gathers in its folds."""
    q = gravity.finer(p, *size)
    z = q[..., 2]
    low, high = z.min(1, keepdims=True), z.max(1, keepdims=True)
    up = (z - low) / np.maximum(high - low, 0.02)
    tone = [[(0.52 + 0.55 * up[i, j]) * (1 + 0.14 * wave(4 * s, 5 * t, seed)) * (1 - 0.5 * max(0.0, smooth((t - 1 + mud + 0.07 * wave(7 * s, 1, seed + 1)) / (0.7 * mud + 1e-3)))) for j, s in enumerate(np.linspace(0, 1, size[1]))] for i, t in enumerate(np.linspace(0, 1, size[0]))]
    g = np.array([[f.at(*e) for e in row] for row in q])
    n = np.cross(np.gradient(g, axis=0), np.gradient(g, axis=1))
    n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
    n = -n if (n @ f.z).sum() < 0 else n
    down = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(g, axis=0), axis=2).mean(1))])
    over = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(g, axis=1), axis=2).max(0))])
    for side, dark in ((1, 1.0), (-1, 0.62)):
        # The one side and the other, but not what looks at the wall alone.
        for i in range(size[0] - 1):
            for j in range(size[1] - 1):
                e = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
                way = sum(n[c] for c in e) * side
                if way @ f.z > -0.55 * np.linalg.norm(way) or all_:
                    m.face([g[c] + n[c] * 0.002 * side for c in e], way, [(over[b], -down[a]) for a, b in e], [n[c] * side for c in e], [tone[a][b] * dark for a, b in e])


def cloak(k, f, long=1.1, wide=0.44, base=vec(0.06, 0.055, 0.06), m=None, hood=True, hem=None, seed=None, loose=True, fine=None):
    """A cloak that hangs by its neck from a peg. It fell as it does (`drape.py`), and its hem has been through the mud."""
    m = m or k.weave
    q = k.r
    seed = int(round(long * 100 + wide * 1000)) if seed is None else seed
    up = f.o[1] - HOUSE.o[1]
    k.tint(m, base, 0.06)
    how = dict(long=long, out=0.0, back=-0.068, rail=(-3.0, round(1.178 - up, 3), 0.078))
    if fine:
        p = gravity.cloak(seed, hem=2.0, neck=0.50, rows=30, across=56, thick=0.017, bend=0.08, slant=0.0, loop=11, **how)
        fallen(m, f, p, base, fine, seed=seed)
    elif loose:
        p = gravity.cloak(seed, hem=hem or wide * 5.2, neck=0.46, rows=34, across=56, thick=0.017, bend=0.10, slant=0.0, loop=9, **how)
        fallen(m, f, p, base, (11, 41), seed=seed)
    else:
        p = gravity.cloak(seed, hem=hem or wide * 2.9, neck=0.32, rows=26, across=44, thick=0.026, bend=0.3, slant=0.09 if seed % 2 else -0.07, **how)
        fallen(m, f, p, base, seed=seed)
    if hood:
        # The hood lies as it fell, with its point down and its mouth to one side.
        k.tint(m, base * 1.05, 0.05)
        g, tone, side, size = [], [], q.uniform(-0.09, 0.09), q.uniform(0.75, 1.10)
        fold = furrows(q, 4, 0.05, 0.10)
        for i in range(9):
            t = i / 8
            g.append([])
            tone.append([])
            for j in range(19):
                s = j / 18 * 2 - 1
                half = (0.030 + 0.100 * sin(pi * min(1.0, 0.15 + 0.60 * t)) * (1 - 0.35 * t)) * size
                up = fold(j / 18, 0.3 + t)
                y = 0.016 - (0.27 - 0.16 * abs(s - 3 * side) ** 1.3) * t * size + 0.02 * wave(2 * s, 3 * t, seed + 5)
                z = 0.030 + (0.060 + 0.075 * sin(pi * min(1, 0.2 + 0.65 * t))) * max(0.0, 1 - s * s) ** 0.6 + 0.022 * up * min(1, 2 * t)
                g[-1].append(f.at(s * half + side * t, y, z))
                tone[-1].append((0.78 + 0.30 * up) * (0.7 if i == 8 else 1))
        sheet(m, g, f.z, tone)


def coat(k, f, long=0.74, wide=0.36, base=vec(0.10, 0.06, 0.035), m=None):
    """A coat that hangs by the loop in its neck. Its shoulders have sunk, and its sleeves lie empty along its sides."""
    m = m or k.wool
    q = k.r
    cloak(k, f, long, wide, base, m, hood=False, hem=wide * 2.35, loose=False)
    for s in (-1, 1):
        slack, seed = q.uniform(-0.015, 0.02), int(q.integers(1 << 20))
        # It begins inside the coat, so that nobody sees where one ends and the other begins.
        line = [(0.018, -0.030, 0.000), (0.050, -0.085, 0.022), (0.074, -0.17, 0.040), (0.086 + slack, -0.26, 0.052), (0.092 + slack, -0.35, 0.058), (0.106 + 2 * slack, -0.43, 0.064), (0.110 + slack, -0.51, 0.066), (0.124 + 2 * slack, -0.60 - 0.05 * (s > 0), 0.064)]
        rings, tones = [], []
        for n, ((x, y, z), r) in enumerate(zip(line, (0.036, 0.050, 0.054, 0.050, 0.046, 0.044, 0.040, 0.046))):
            # An empty sleeve is flat, and doubles over itself along its length.
            dent = [1 + 0.16 * wave(n * 0.8, 2 * cos(a), seed) + 0.16 * sin(3 * a + n * 0.9 + seed % 6) for a in round_about(14)]
            flat = 0.48 + 0.08 * sin(n * 2.1 + seed)
            rings.append([f.at(s * x + r * e * cos(a), y + 0.012 * sin(a + n), z + r * flat * e * sin(a)) for a, e in zip(round_about(14), dent)])
            tones.append([(0.35 + 0.62 * e) * (1.0 if n < 7 else 0.8) * (0.7 + 0.3 * smooth(0.5 + sin(a))) for a, e in zip(round_about(14), dent)])
        k.tint(m, base, 0.0)
        skin(m, rings, (False, False), tones)
        k.tint(k.clay, base * 0.2, 0)
        k.clay.face(rings[-1], -f.y, [(0, 0)] * 14)
    # Down its front the two edges, and what is left of its buttons, which are knots of the same cloth.
    k.tint(k.clay, base * 0.16, 0.0)
    # The collar stands up by itself, with grease in it.
    k.tint(m, base * 0.70, 0.0)
    grid = [[f.at(0.046 * sin(a) * (1 + 0.25 * t), -0.060 + 0.055 * t - 0.03 * abs(sin(a)), 0.040 + 0.040 * cos(a) * (1 + 0.15 * t)) for a in np.linspace(-1.9, 1.9, 9)] for t in (0.0, 0.6, 1.0)]
    sheet(m, grid, f.z, back=0.005)


def apron(k, f):
    """An apron of linen on the next peg, by one of its strings."""
    base = vec(0.185, 0.155, 0.110)
    k.tint(k.weave, base, 0.03)
    fallen(k.weave, f, gravity.cloak(177, long=0.66, hem=0.78, neck=0.16, out=0.0, back=-0.068, rail=(-3.0, -0.63, 0.078), rows=22, across=30, thick=0.016, bend=0.2, slant=0.10), base, (10, 22), 0.30, 177)
    k.rope([f.at(0.0, 0.0, 0.01), f.at(0.05, -0.30, 0.06), f.at(0.03, -0.66, 0.05)], 0.0035, vec(0.34, 0.29, 0.2))


def hat(k, f, r=0.17, base=vec(0.075, 0.055, 0.04), band=None, m=None, crown=0.11, sag=0.03, torn=0.0):
    """A hat of felt or straw, with its crown along Y."""
    m = m or k.wool
    k.tint(m, base, 0.06)
    turn, n = k.r.uniform(0, 6), 18
    c = r * 0.50
    def brim(t, s):
        y = -sag * ((s - c) / (r - c)) * (0.55 + 0.75 * sin(2 * t + turn) + 0.35 * sin(3 * t - turn)) if s > c else 0.0
        e = s if s < r - 1e-6 or not torn else s * (1 - torn * smooth(sin(t) * 2.4))
        return f.at(e * cos(t), y, e * sin(t) * 0.94)
    at = round_about(n)
    rings = [[brim(t, r) for t in at], [brim(t, r * 0.78) for t in at], [brim(t, c * 1.05) for t in at], [f.at(c * 0.98 * cos(t), crown * 0.45, c * 0.93 * sin(t)) for t in at],
             [f.at(c * 0.88 * cos(t) + 0.10 * c, crown * (0.80 + 0.12 * sin(t + turn)), c * 0.80 * sin(t)) for t in at], [f.at(c * 0.50 * cos(t) + 0.16 * c, crown * (0.84 - 0.26 * abs(cos(t)) * (1 if cos(t) > 0 else 0.5)), c * 0.40 * sin(t)) for t in at]]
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


def boot(k, f, high=0.30, base=vec(0.050, 0.031, 0.020), lean=0.0, cuff=True):
    """A boot that has been worn through three winters, soft in the shaft, with its top turned down. Its toe is along Z."""
    m = k.leather
    k.tint(m, base, 0.05)
    seed = int(k.r.integers(1 << 20))
    rings, tones = [], []
    for t, a, b, z in ((0.10, 0.037, 0.056, -0.028), (0.24, 0.035, 0.050, -0.030), (0.31, 0.0385, 0.0525, -0.034), (0.38, 0.0365, 0.050, -0.033), (0.52, 0.041, 0.053, -0.036), (0.70, 0.047, 0.058, -0.039), (0.86, 0.052, 0.062, -0.040), (1.0, 0.057, 0.066, -0.038)):
        side = lean * smooth((t - 0.30) / 0.7) * 0.055 * (high / 0.30)
        ring = round_about(14)
        rings.append([f.at(side + a * cos(q) * (1 + 0.05 * wave(cos(q) * 2, t * 7, seed)), high * t - lean * 0.030 * cos(q) * smooth((t - 0.3) / 0.7) + 0.007 * wave(2 * cos(q), 2 * sin(q) + t * 5, seed), z + b * sin(q)) for q in ring])
        tones.append(1.08 if int(t * 100) == 31 else 0.82 if t < 0.5 else 0.95)
    skin(m, rings, (False, False), tones)
    top = rings[-1]
    if cuff:
        o = sum(top) / len(top)
        k.tint(m, base * 1.10, 0.04)
        skin(m, [[p + (p - o) * 0.02 for p in top], [p + (p - o) * 0.07 + f.y * 0.003 for p in top], [p + (p - o) * 0.10 - f.y * 0.05 for p in top], [p + (p - o) * 0.05 - f.y * (0.062 + 0.012 * sin(3 * j)) for j, p in enumerate(top)]], (False, False), [1.0, 1.15, 0.9, 0.6])
    k.tint(k.clay, SOOT * 0.8, 0.05)
    k.clay.face([p + f.y * 0.001 for p in top], f.y, [(0, 0)] * 14)
    k.tint(m, base * 0.9, 0.03)
    foot = []
    for z, a, h in ((-0.095, 0.020, 0.045), (-0.085, 0.034, 0.075), (-0.03, 0.038, 0.110), (0.02, 0.039, 0.098), (0.06, 0.043, 0.070), (0.11, 0.043, 0.055), (0.15, 0.034, 0.046), (0.18, 0.018, 0.036), (0.190, 0.006, 0.026)):
        foot.append([f.at(a * cos(q), max(0.004, h * 0.48 + h * 0.52 * sin(q)), z) for q in round_about(12, 0.3)])
    skin(m, foot, tones=[0.9, 0.9, 1.0, 1.1, 0.85, 1.1, 1.0, 0.9, 0.8])
    ring = [(0.024, -0.102), (0.041, -0.083), (0.044, -0.02), (0.049, 0.07), (0.048, 0.12), (0.036, 0.168), (0.0, 0.202)]
    ring = ring + [(-x, z) for x, z in ring[-2::-1]]
    k.tint(m, base * 0.8, 0.03)
    m.face([f.at(x, 0.009, z) for x, z in ring], f.y, ring, tones=[0.7] * len(ring))
    for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]):
        m.face([f.at(a, 0, b), f.at(c, 0, d), f.at(c, 0.009, d), f.at(a, 0.009, b)], f.way(a + c, 0, b + d - 0.07), [(0, 0), (0.03, 0), (0.03, 0.01), (0, 0.01)], tones=[0.8] * 4)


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
            o, p, o_, p_ = (f.way(cos(c), 4 * r * belly * (2 * y - 1) / high, sin(c)) for y in (s, t) for c in (a, b))
            g = 0.0035
            q = [f.at(wide(y) * cos(c), high * y, wide(y) * sin(c)) for y, c in ((s, a + g), (s, b - g), (t, b - g), (t, a + g))]
            m.face(q, o + p, [(0, -s * high), (2 * pi * r / n, -s * high), (2 * pi * r / n, -t * high), (0, -t * high)], [o, p, p_, o_], [0.8 if y in (0, 1) else 1.0 for y in (s, s, t, t)])
        for y, s in ((0, -1), (1, 1)):
            m.face([f.at(c * cos(e), high * y, c * sin(e)) for c, e in ((wide(y), a), (wide(y), b), (wide(y) - 0.022, b), (wide(y) - 0.022, a))], f.y * s, [(0, 0), (0.1, 0), (0.1, 0.02), (0, 0.02)], tones=[1.1] * 4)
            m.face([f.at((wide(y) - 0.022) * cos(e), high * y - s * d, (wide(y) - 0.022) * sin(e)) for d, e in ((0, a), (0, b), (sunk, b), (sunk, a))], f.way(-cos((a + b) / 2), 0, -sin((a + b) / 2)), [(0, 0), (0.1, 0), (0.1, 0.03), (0, 0.03)], tones=[0.8] * 4)
    k.tint(k.clay, SOOT * 0.3, 0.0)
    k.lathe(k.clay, f, [(wide(t) - 0.010, high * t) for t in (0.02, 0.35, 0.65, 0.98)], 12)
    for t in hoops:
        s = wide(t) + 0.002
        k.tint(k.black, FE * k.r.uniform(0.9, 1.5), 0.1)
        k.lathe(k.black, f, [(wide(t - 0.02) + 0.001, high * t - 0.018), (wide(t - 0.02) + 0.005, high * t - 0.016), (wide(t + 0.02) + 0.005, high * t + 0.016), (wide(t + 0.02) + 0.001, high * t + 0.018)], n)
    if head:
        for y, s in ((0, -1), (1, 1)):
            planks(k, f.on(0, high * y - s * sunk, 0), wide(y) - 0.008, base * 0.95, s)
    if solid:
        k.drum(f, r, (0, high))


def planks(k, f, r, base, side=1, count=5, m=None, tone=1.0):
    """A round of boards, as in the head of a cask."""
    m = m or k.gawood
    for j in range(count):
        a, b = -r + 2 * r * j / count, -r + 2 * r * (j + 1) / count
        k.tint(m, base, 0.16)
        edge = [(x + (0.0012 if x == a else -0.0012 if x == b else 0), (max(0.0, r * r - x * x)) ** 0.5) for x in np.linspace(a, b, 5 if j in (0, count - 1) else 3)]
        ring = edge + [(x, -z) for x, z in edge[::-1]]
        ring = [p for n, p in enumerate(ring) if n == 0 or hypot(p[0] - ring[n - 1][0], p[1] - ring[n - 1][1]) > 1e-4]
        m.face([f.at(x, 0, z) for x, z in ring], f.y * side, ring, tones=[tone] * len(ring))


def bolt(k, f, r=0.008, base=FE):
    """The head of a nail or a rivet, along Y."""
    k.tint(k.iron, IRON * 1.6, 0.2)
    k.lathe(k.iron, f, [(r, 0), (0, r * 0.6)], 4)


def buckle(k, f, a=0.021, b=0.018):
    """A frame of brass with a tongue, flat against what lies behind it, which is at Z = 0."""
    for p, q in (((-a, -b), (a, -b)), ((-a, b), (a, b)), ((-a, -b), (-a, b)), ((a, -b), (a, b)), ((0.0, b), (0.002, -b - 0.003))):
        k.beam(f.at(*p, 0.004), f.at(*q, 0.004), 0.0055, 0.005, BRASS * 0.62, up=f.z, m=k.pewter, chip=0.001, ends=False)


def strap(k, f, x, z, y0, y1, base=FE):
    """A flat piece of iron that lies on something: from x to x and z to z, between two heights over it."""
    k.plain(k.black, f, x, (y0, y1), z, base * 0.6, skip="d")


def dish(k, f, r=0.05, base=FE):
    k.tint(k.black, base, 0.1)
    k.lathe(k.black, f, [(r * 0.6, 0.0), (r, 0.012), (r * 1.02, 0.017), (r * 0.6, 0.005), (0.0, 0.005)], 11)


def flame(k, f, strong, high=0.05, soft=0.015):
    """A flame of tallow is a drop: blue at its root, white in its belly, orange where it ends, and nothing at its edges. The draught
    draws each of them out its own way."""
    lean, turn = k.r.normal(0, 0.16), k.r.uniform(0, pi)
    m = k.batches["flame"]
    m.brush, m.shift = vec(1, 1, 1), np.zeros(2)
    high *= 1.15
    half = lambda t: 0.0074 * min(1.0, (t + 0.02) / 0.26) ** 0.55 * max(0.0, 1 - max(0.0, (t - 0.26) / 0.74) ** 1.5) + 0.0004

    def look(s, t):
        body = (1 - s * s) ** 1.2
        warm = vec(2.5, 0.62 + 0.95 * body * (1 - t) ** 0.5, 0.08 + 0.62 * body ** 2 * (1 - t) ** 0.8)
        return (warm * smooth((t - 0.06) / 0.20) * (1 - 0.55 * t) + vec(0.06, 0.13, 0.42) * (1 - smooth(t / 0.18))) * body * 0.80

    across, up = (-1.0, -0.6, 0.0, 0.6, 1.0), (0.0, 0.09, 0.20, 0.36, 0.54, 0.72, 0.88, 1.0)
    for way in (turn, turn + pi / 2):
        x = f.way(cos(way), 0, sin(way))
        at = lambda s, t: f.at(0, high * t - 0.003, 0) + x * s * half(t) + f.way(cos(turn), 0, sin(turn)) * lean * high * t * t
        for s0, s1 in zip(across, across[1:]):
            for t0, t1 in zip(up, up[1:]):
                m.face([at(s0, t0), at(s1, t0), at(s1, t1), at(s0, t1)], np.cross(x, UP), [(0, 0)] * 4, tones=[look(s0, t0), look(s1, t0), look(s1, t1), look(s0, t1)])
    k.light(f.at(0, high * 0.40 + 0.6 * (soft - 0.015), 0), soft, strong, True)


def lit_candle(r, f, strong, high=0.09, thick=0.014, n=8, runs=3, soft=0.015):
    """A tallow candle with what has run down it. Somebody lights it at dusk."""
    k = r.k
    k.tint(k.wax, vec(0.44, 0.325, 0.165), 0.06)
    lean = k.r.normal(0, 0.05, 2) * high
    low = min(0.014, high * 0.4)
    rings = [[f.at(thick * e * cos(t) + lean[0] * (y / high) ** 2, y, thick * e * sin(t) + lean[1] * (y / high) ** 2) for t in round_about(n)] for e, y in ((2.3, 0.0), (1.6, low * 0.4), (1.04, low), (1.0, high * 0.6), (0.97, high * 0.92), (0.80, high), (0.50, high - 0.004))]
    skin(k.wax, rings, (False, True), [0.55, 0.65, 0.8, 0.95, 1.35, 1.9, 1.5])
    f = f.on(lean[0], 0, lean[1])
    for _ in range(runs):
        a, long = k.r.uniform(0, 2 * pi), high * k.r.uniform(0.25, 0.8)
        p = f.at(thick * cos(a), high * 0.98, thick * sin(a))
        k.pole(p, p - f.y * long, thick * 0.24, vec(0.50, 0.38, 0.20), k.wax, 5, 1.35, spread=0.04)
    k.tint(k.clay, SOOT * 0.5, 0.0)
    k.pole(f.at(0, high - 0.008, 0), f.at(0.002, high + 0.012, 0), 0.0016, SOOT * 0.6, k.clay, 4, 1.0)
    flame(r.evening, f.on(0, high + 0.004, 0), strong, k.r.uniform(0.034, 0.050), soft)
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
DICE, BOARD, BRAZIER, FORTUNE, MERELS = (6.42, 13.56), (2.80, 15.50), (3.10, 13.52), 13.72, (0.98, 11.22)
EDE = (8.02, 15.98)
CASKS = (6.45, 10.37)


def traffic(u, v):
    """Where the floor is worn bare by feet, from 0 to 1."""
    near = lambda a, b, r: np.exp(-(((u - a) ** 2 + (v - b) ** 2) / r**2))
    path = max(np.exp(-((v - 11.55 - 0.05 * sin(u * 2)) / 0.55) ** 2) * (1 if u > 1.6 else 0.6), np.exp(-((u - 5.05) / 0.45) ** 2) * (1 if 11.3 < v < 16 else 0), 0.9 * near(5.35, 15.5, 0.55), 0.8 * np.exp(-((v - 14.85) / 0.4) ** 2) * (1 if u < 7.3 else 0), 0.9 * near(8.3, 10.8, 0.9), 0.85 * np.exp(-((u - 3.55) / 0.22) ** 2) * (1 if 13.9 < v < 17.2 else 0))
    ring = np.exp(-((hypot(u - DICE[0], v - DICE[1]) - 1.2) / 0.28) ** 2) * 0.75
    return min(1.0, max(path, ring))


def floor(r):
    """Broad boards from wall to wall, black with dirt along the walls and worn pale where people go."""
    k, q = r.k, r.r
    m = k.gaboard
    own = pictures.even("gaboard")
    u0, u1, v0, v1 = r.spec.box
    dirty, bare, wet, burnt = own * vec(0.235, 0.222, 0.208), own * vec(0.88, 0.85, 0.80), own * vec(0.17, 0.14, 0.11), own * 0.07
    pools = [(CASKS[0] - 0.35, 10.75, 0.55), (CASKS[0] + 0.5, 10.95, 0.28), (7.4, 14.55, 0.17), (2.0, 14.9, 0.22), (5.45, 12.35, 0.26), (1.75, 12.2, 0.18), (5.55, 14.75, 0.20)]
    v, j = v0, 0
    while v < v1 - 0.01:
        wide = min(q.choice((0.15, 0.18, 0.21, 0.24, 0.27)) + q.uniform(-0.012, 0.012), v1 - v)
        if v1 - v - wide < 0.12:
            wide = v1 - v
        cuts = [u0]
        while cuts[-1] < u1 - 0.9:
            cuts.append(min(u1, u0 + 0.62 * round((cuts[-1] - u0 + q.uniform(1.7, 3.6)) / 0.62)))
        cuts[-1] = u1
        for a, b in zip(cuts, cuts[1:]):
            # One board in seven is newer than the others.
            row, off, way = (3 if q.random() < 0.13 else int(q.integers(3))), q.uniform(0, 1), q.choice((-1, 1))
            turned = q.random() < 0.5
            m.brush, m.shift = vec(1, 1, 1) * q.uniform(0.72, 1.18) * (0.74 if row == 3 else 1.0), np.zeros(2)
            y, tip, g = -q.uniform(0, 0.005), q.uniform(-0.0030, 0.0030), q.uniform(0.0012, 0.0036)
            n = max(1, ceil((b - a) / 0.30))
            def tone(u, w):
                t = traffic(u, w) * (0.80 + 0.35 * wave(u * 1.7, w * 1.7, 5)) + 0.07 * wave(u * 3, w * 3, 6)
                c = blend(dirty, bare, t + 0.10)
                for a_, b_, s in pools:
                    c = blend(c, wet, 1.15 * smooth(1.6 - hypot(u - a_, w - b_) / s * (1 + 0.35 * wave(u * 6, w * 6, 9))))
                d = hypot(u - BRAZIER[0], w - BRAZIER[1])
                for a_, b_, s in ((DICE[0], DICE[1], 0.75), (BOARD[0], BOARD[1] + 0.8, 0.42), (BOARD[0], BOARD[1] - 0.6, 0.42), (1.06, FORTUNE, 0.55), (MERELS[0], MERELS[1], 0.5)):
                    c = blend(c, own * vec(0.105, 0.085, 0.066), 0.36 * smooth(1.5 - hypot(u - a_, w - b_) / s + 0.3 * wave(u * 5, w * 5, 13)))
                c = blend(c, burnt, 0.70 * smooth(1.55 - d / 0.48 + 0.4 * wave(u * 7, w * 7, 11)))
                return blend(c, own * vec(0.50, 0.48, 0.45), 0.55 * smooth(1.5 - abs(d - 0.74) / 0.20 + 1.3 * wave(u * 4, w * 4, 15)))
            us = np.linspace(a + g, b - g, n + 1)
            for s, t in zip(us, us[1:]):
                c = [(s, v + g), (t, v + g), (t, v + wide - g), (s, v + wide - g)]
                over = lambda w: (row + 0.012 + 0.976 * (1 - (w - v) / wide if turned else (w - v) / wide)) / 8
                m.face([HOUSE.at(x, y + (tip if w > v + 0.05 else -tip), w) for x, w in c], UP, [(off + way * (x - a) / 2.3, over(w)) for x, w in c], tones=[tone(x, w) for x, w in c])
            for x in (a + 0.030, b - 0.030):
                for e in (0.22, 0.78):
                    s, x_, z_ = q.uniform(0.0040, 0.0055), x + q.normal(0, 0.005), v + wide * e + q.normal(0, 0.008)
                    k.clay.brush = vec(0.016, 0.014, 0.013) * q.uniform(0.7, 2.2)
                    k.clay.face([HOUSE.at(x_ + s * i_, y + 0.0035, z_ + s * j_) for i_, j_ in ((-1, -0.7), (0.8, -1), (1, 0.8), (-0.8, 1))], UP, [(0, 0)] * 4)
            # Where it was sawn off the dirt lies too.
            k.tint(k.clay, SOOT * 0.35, 0.0)
            k.clay.face([HOUSE.at(x, y + 0.0032, w) for x, w in ((b - 0.0035, v + 0.004), (b + 0.0035, v + 0.004), (b + 0.0035, v + wide - 0.004), (b - 0.0035, v + wide - 0.004))], UP, [(0, 0)] * 4)
        v += wide
        j += 1
    r.under(u0, u1, v0, v1)


def soot(u, v):
    """How black it is over each flame."""
    return min(1.0, sum(a * np.exp(-(((u - x) ** 2 + (v - y) ** 2) / s**2)) for x, y, a, s in ((DICE[0], DICE[1], 1.0, 0.95), (BOARD[0] - 0.25, BOARD[1], 0.95, 0.65), (BRAZIER[0], BRAZIER[1], 1.5, 1.15), (MERELS[0] + 0.1, MERELS[1], 0.9, 0.45), (1.3, 13.9, 0.7, 0.4), (8.4, 14.6, 0.7, 0.45), (5.02, 10.4, 0.8, 0.5))))


def joist(k, u0, u1, high, v, wide, deep, base):
    """A joist as it came from the wood: it sags, no two metres of it are as broad, and here and there it still has the round of the tree."""
    q = k.r
    n = max(3, round((u1 - u0) / 0.75))
    us = np.linspace(u0, u1, n + 1)
    low, seed = q.uniform(0.004, 0.022), int(q.integers(1 << 20))
    rows = []
    for j, u in enumerate(us):
        w, d = wide / 2 * q.uniform(0.90, 1.12), deep * q.uniform(0.94, 1.03) + low * sin(pi * j / n)
        bark = [0.012 + 0.040 * smooth(1.6 * wave(u * 0.8, e, seed) - 0.1) for e in (0, 3)]
        side = q.normal(0, 0.006)
        rows.append([(high, v + side - w), (high - d + bark[0], v + side - w * 0.98), (high - d, v + side - w + bark[0]), (high - d, v + side + w - bark[1]), (high - d + bark[1], v + side + w * 0.98), (high, v + side + w)])
    k.tint(k.gawood, base * vec(1, 1, 1), 0.12)
    over = q.uniform(0, 2)
    tone = [0.62, 1.0, 1.15, 1.15, 1.0, 0.62]
    for j in range(n):
        for i in range(5):
            p = [HOUSE.at(us[j], *rows[j][i]), HOUSE.at(us[j + 1], *rows[j + 1][i]), HOUSE.at(us[j + 1], *rows[j + 1][i + 1]), HOUSE.at(us[j], *rows[j][i + 1])]
            way = np.cross(p[2] - p[0], p[3] - p[1])
            way = way if way @ (sum(p) / 4 - HOUSE.at((us[j] + us[j + 1]) / 2, high - deep * 0.45, v)) > 0 else -way
            c = i * 0.07 + over
            k.gawood.face(p, way, [(c, us[j]), (c, us[j + 1]), (c + 0.07, us[j + 1]), (c + 0.07, us[j])], tones=[tone[i], tone[i], tone[i + 1], tone[i + 1]])


def bough(k, foot, head, out, wide, thick, base, bow=0.07, n=6):
    """A brace sawn from a crooked bough: broad at its foot and thinner above, with a knee that it grew itself and two pegs in each end.
    `out` is the way in which it bends, and it is flat to both sides of that."""
    q = k.r
    a, b = np.asarray(foot, float), np.asarray(head, float)
    along = unit(b - a)
    out = unit(np.asarray(out, float) - along * (np.asarray(out, float) @ along))
    flat = np.cross(along, out)
    kink = q.uniform(0.32, 0.45)
    rings = []
    for j in range(n + 1):
        t = j / n
        bend = bow * (t / kink if t < kink else (1 - t) / (1 - kink)) ** 0.8 + q.normal(0, 0.005) * (0 < j < n)
        w = (wide[0] + (wide[1] - wide[0]) * t ** 0.7) * (1 + 0.16 * np.exp(-(((t - kink) / 0.14) ** 2))) * q.uniform(0.95, 1.05) / 2
        o = a + (b - a) * t + out * bend
        c, h = min(w, thick) * 0.20, thick / 2
        rings.append([o + out * x + flat * z for x, z in ((w, -h + c), (w, h - c), (w - c, h), (-w + c, h), (-w, h - c), (-w, -h + c), (-w + c, -h), (w - c, -h))])
    k.tint(k.gawood, base, 0.05)
    at = [0.0]
    for p, e in zip(rings, rings[1:]):
        at.append(at[-1] + np.linalg.norm(e[0] - p[0]))
    for j in range(n):
        middle = (sum(rings[j]) + sum(rings[j + 1])) / 16
        for i in range(8):
            e = (i + 1) % 8
            p = [rings[j][i], rings[j][e], rings[j + 1][e], rings[j + 1][i]]
            way = np.cross(p[2] - p[0], p[3] - p[1])
            way = way if way @ (sum(p) / 4 - middle) > 0 else -way
            # On its flat sides the grain runs along it, and it is darker towards the ends.
            x = [(r_ - middle) @ out + (r_ - middle) @ flat * 0.6 for r_ in p]
            k.gawood.face(p, way, [(x[0], at[j]), (x[1], at[j]), (x[2], at[j + 1]), (x[3], at[j + 1])], tones=[1.15 if i % 2 else 0.95] * 4)
    for t in (0.10, 0.90):
        for s in (-1, 1):
            o = a + (b - a) * t + out * (bow * 0.25) + flat * s * (thick / 2)
            k.pole(o - flat * s * 0.004, o + flat * s * 0.010, 0.012, base * 1.6, k.gawood, 7, 0.85)


def overhead(r):
    """Joists, and boards on them that were limewashed once. Since then they have been smoked like a ham."""
    k, q = r.k, r.r
    u0, u1, v0, v1 = r.spec.box
    high, wide, deep = r.high, 0.15, 0.18
    n = max(1, round((v1 - v0) / 0.74))
    at = [v0 + (v1 - v0) * (j + 0.5) / n for j in range(n)]
    for v in at:
        joist(k, u0 - 0.02, u1 + 0.02, high, v, wide, deep, vec(0.0200, 0.0142, 0.0098) * q.uniform(0.75, 1.3))
    # Only what is seen between two joists: what lies over one of them has no light, and would pull a shadow after it.
    bays = [(a, b) for a, b in zip([v0, *(v + wide / 2 - 0.013 for v in at)], [*(v - wide / 2 + 0.013 for v in at), v1])]
    lime, ham, black = vec(0.034, 0.027, 0.018), vec(0.0130, 0.0092, 0.0060), vec(0.006, 0.005, 0.004)
    u = u0
    while u < u1 - 0.01:
        broad = min(q.uniform(0.18, 0.30), u1 - u)
        if u1 - u - broad < 0.1:
            broad = u1 - u
        own, shift, seed = q.uniform(0.78, 1.18), q.uniform(0, 3), int(q.integers(1 << 20))
        k.tint(k.gawood, vec(1, 1, 1), 0.04)
        def tone(x, y):
            t = 0.52 + 0.55 * wave(x * 1.1, y * 1.1, 17) + 0.25 * wave(x * 6, y * 2, seed)
            return blend(blend(lime, ham, t) * own, black, soot(x, y) * 0.92)
        for a, b in bays:
            ys = np.linspace(a, b, 3)
            for c, d in zip(ys, ys[1:]):
                p = [(u + 0.003, c), (u + broad - 0.003, c), (u + broad - 0.003, d), (u + 0.003, d)]
                k.gawood.face([HOUSE.at(x, high, y) for x, y in p], -UP, [(x - u + shift, -y) for x, y in p], tones=[tone(x, y) for x, y in p])
        u += broad
    k.tint(k.clay, SOOT, 0.0)
    k.clay.face([HOUSE.at(*e) for e in ((u0 - 0.05, high + 0.02, v0 - 0.05), (u1 + 0.05, high + 0.02, v0 - 0.05), (u1 + 0.05, high + 0.02, v1 + 0.05), (u0 - 0.05, high + 0.02, v1 + 0.05))], -UP, [(0, 0)] * 4)


def wainscot(r, side, high=1.14):
    """Boards on end, painted the green of the room over an older red, with a rail on top. The paint is gone where backs and boots
    have been: each board is one of four in the picture, from almost whole to almost bare, and begins wherever it likes."""
    k, w, q = r.k, r.w[side], r.r
    m = k.gaboard
    own = pictures.even("gaboard")
    backs = dict(front=(1.55, 2.3, 3.0, 3.6, 8.05), end=(4.5, 5.2, 6.0, 6.9, 7.4), west=(2.2, 3.8), east=(1.15, 3.2, 3.9)).get(side, ())
    for a, b in r.clear(side, 0.02, high + 0.02):
        x = a
        while x < b - 0.01:
            wide = min(q.choice((0.115, 0.15, 0.19, 0.24, 0.29)) * q.uniform(0.9, 1.1), b - x)
            if b - x - wide < 0.07:
                wide = b - x
            z = 0.022 + q.uniform(-0.007, 0.006)
            worn = 0.02 + 0.62 * sum(np.exp(-((x + wide / 2 - c) / 0.24) ** 2) for c in backs) + q.normal(0.30, 0.24)
            one = min(3, max(0, int(3.9 * worn)))
            plain = q.random() < 0.055  # Put in when the old one was kicked through, and never painted.
            up, turned, fade, start = q.random() < 0.5, q.random() < 0.5, q.uniform(0.86, 1.22), q.uniform(0, 1)
            m.brush, m.shift, g = vec(1, 1, 1), np.zeros(2), q.choice((0.0012, 0.0018, 0.0035))
            # Somebody who had another green, or what was left of the brown.
            other = vec(1, 1, 1) if q.random() > 0.10 else vec(1.45, 1.12, 1.15) if q.random() < 0.5 else vec(0.72, 0.80, 0.86)
            grime = lambda u, y: other * (vec(0.036, 0.032, 0.026) if plain else own * vec(1, 0.98, 0.95)) * fade * (1 - 0.34 * np.exp(-(((y - 0.74 - 0.05 * wave(u * 3, 2, 35)) / 0.16) ** 2)) * smooth(1.4 * sum(np.exp(-((u - c) / 0.5) ** 2) for c in backs))) * (1 - 0.74 * smooth((0.30 + 0.06 * wave(u * 5, 1, 31) - y) / 0.30)) * (1 - 0.22 * smooth(wave(u * 1.6, y * 2.2, 33) * 1.6)) * (1 - 0.25 * smooth((y - 0.98) / 0.16))
            put = lambda u, y: (start + (y if up else -y) / 2.3, ((one if plain else 4 + one) + 0.014 + 0.972 * (1 - (u - x) / wide if turned else (u - x) / wide)) / 8)
            ys = (0.0, 0.14, 0.34, 0.60, 0.86, high)
            for s, t in zip(ys, ys[1:]):
                c = [(x + g, s), (x + wide - g, s), (x + wide - g, t), (x + g, t)]
                # Boots have been at it low down, and it is black where the damp stands in it.
                kick = lambda u, y: blend(vec(1, 1, 1), vec(1.55, 1.02, 0.80), 0.75 * smooth(1.5 - abs(y - 0.20) / 0.13 + 0.8 * wave(u * 3, 5, 39)) * (not plain))
                m.face([w.f.at(*p, z) for p in c], w.f.z, [put(*p) for p in c], tones=[grime(*p) * kick(*p) for p in c])
            # Two nails below and two above, by somebody in a hurry.
            for y in (0.17, 1.075):
                for e in (0.25, 0.75) if wide > 0.13 else (0.5,):
                    u, v, s = x + wide * e + q.normal(0, 0.012), y + q.normal(0, 0.010), q.uniform(0.0035, 0.005)
                    k.clay.brush = vec(0.020, 0.017, 0.015) * q.uniform(0.6, 1.8)
                    if y > 1 or e < 0.6:
                        k.clay.face([w.f.at(u + s * i, v + s * j, z + 0.0012) for i, j in ((-1, -0.7), (0.8, -1), (1, 0.8), (-0.8, 1))], w.f.z, [(0, 0)] * 4)
            x += wide
        k.tint(k.clay, SOOT * 0.5, 0.0)
        k.clay.face([w.f.at(x, y, 0.012) for x, y in ((a, 0), (b, 0), (b, high), (a, high))], w.f.z, [(0, 0)] * 4)
        parts = max(1, round((b - a) / 2.3))
        ends = [a, *(a + (b - a) * (j + q.uniform(-0.16, 0.16)) / parts for j in range(1, parts)), b]
        for j, (c, d) in enumerate(zip(ends, ends[1:])):
            new = parts > 1 and q.random() < 0.2
            paint = lambda u, z: GREY * 0.26 if new else blend(vec(0.030, 0.062, 0.051), vec(0.062, 0.039, 0.024), 0.18 + 1.0 * max(0.0, wave(u * 2.2, 3, 37)) + 0.45 * sum(np.exp(-((u - e) / 0.35) ** 2) for e in backs) + (0.12 if z > 0.05 else 0))
            plank(k, w.f, (c + 0.002 * (j > 0), d - 0.002 * (j < parts - 1)), (0.0, 0.075), high + 0.032 + q.uniform(-0.0015, 0.0015), 0.034, vec(1, 1, 1), paint, spread=0.05, cut=0.4, ends=True)
        k.batten(w.f, (a, 0.055), (b, 0.055), 0.12, TIMBER * 0.42, z=0.02, thick=0.045, cut=1.3)


def limewash(r, side, foot=1.12):
    """Green wash over lime, brown under the joists with what the candles gave off, paler where something was taken down."""
    k, w, q = r.k, r.w[side], r.r
    m = k.galime
    k.tint(m, vec(1, 1, 1), 0.02)
    m.shift = np.zeros(2)
    gaps = [(a, b, max(c, foot), d) for a, b, c, d in w.gaps if d > foot]
    high, long = r.high + LAP, w.long
    fill = lambda s, step: sorted({round(float(v), 5) for a, b in zip(sorted(s), sorted(s)[1:]) for v in np.linspace(a, b, max(1, ceil((b - a) / step)) + 1)})
    size, begin = m.tile, q.uniform(0, 2)
    xs = fill({0.0, long, *(e for g in gaps for e in g[:2])}, 0.25)
    # Close over the rail it is dark. That is to end there, and not a hand above it.
    ys = fill({foot, foot + 0.028, high, *((1.595,) if side == "end" else ()), r.high - 0.327, *(e for g in gaps for e in g[2:])}, 0.24)
    brown = vec(0.085, 0.066, 0.040)
    fans = dict(front=((w.at(7.60) - 0.10, 1.60, 0.62), (w.at(5.02), 2.25, 0.45)), east=((w.at(13.86) + 0.72, 1.50, 0.62),), end=(), west=())[side]
    for x in [x + d for x, _, _ in fans for d in (-0.12, 0.0, 0.12)] + ([w.at(3.02), w.at(2.90)] if side == "end" else []):
        if min(abs(x - e) for e in xs) > 0.03:
            xs = sorted([*xs, x])
    # A line of corners just within the edge of each post, so that no piece of the wall is half hidden.
    lines = [x + s * 0.078 for x in POSTS[side] for s in (-1, 1) if 0 < x + s * 0.078 < long]
    xs = sorted([x for x in xs if min(abs(x - e) for e in lines) > 0.03 or x in (0.0, long) or any(abs(x - e) < 1e-4 for g in gaps for e in g[:2])] + lines)
    seed = dict(front=51, east=52, end=53, west=54)[side]
    def tone(x, y):
        t = smooth((y - 1.60) / 1.0) * 0.95 + 0.20 * wave(x * 1.1, y * 1.3, seed) + 0.45 * smooth((0.75 - min(x, long - x)) / 0.75)
        c = blend(WASH * (1 + 0.16 * wave(x * 2.1, y * 2.1, seed + 9)), brown, t + 0.14)
        for x_, y_, much in fans:
            if y > y_:
                c = blend(c, vec(0.024, 0.019, 0.013), much * np.exp(-(((x - x_) / (0.10 + 0.20 * (y - y_))) ** 2)) * smooth((y - y_) / 0.25) * (1.15 - 0.25 * (y - y_)))
        for a, b, lo, hi in gaps:
            if hi < 2.3 and a - 0.4 < x < b + 0.4:
                c = c * (1 - 0.22 * smooth(1 - abs(y - lo) / 0.5))
        return c * 0.95
    for x0, x1 in zip(xs, xs[1:]):
        for y0, y1 in zip(ys, ys[1:]):
            if any(a < (x0 + x1) / 2 < b and c < (y0 + y1) / 2 < d for a, b, c, d in gaps):
                continue
            p = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
            m.face([w.f.at(x, y, 0) for x, y in p], w.f.z, [(x + begin * size, -y) for x, y in p], tones=[tone(*e) for e in p])
    # Behind it all a skin of clay, in pieces so large that the bake leaves them be (it takes out what nobody sees).
    k.tint(k.clay, WASH * 0.55, 0.0)
    xs, ys = sorted({0.0, long, *(e for g in gaps for e in g[:2])}), sorted({foot, high, *(e for g in gaps for e in g[2:])})
    for x0, x1 in zip(xs, xs[1:]):
        for y0, y1 in zip(ys, ys[1:]):
            if not any(a < (x0 + x1) / 2 < b and c < (y0 + y1) / 2 < d for a, b, c, d in gaps):
                parts = max(1, round((x1 - x0) / 1.2))
                for a, b in zip(np.linspace(x0, x1, parts + 1), np.linspace(x0, x1, parts + 1)[1:]):
                    k.clay.face([w.f.at(a, y0, -0.005), w.f.at(b, y0, -0.005), w.f.at(b, y1, -0.005), w.f.at(a, y1, -0.005)], w.f.z, [(0, 0)] * 4)
    # Cracks in the lime, from the corners of what is nailed there. And where it came off, somebody has nailed a bit of board over the hole.
    for x, y, way in dict(front=((4.45, 1.62, 0.5), (7.15, 1.95, 2.7)), end=((6.20, 1.45, 2.4), (1.72, 1.85, 0.2)), west=((2.33, 2.05, 0.4), (5.3, 1.50, 2.2)), east=((3.50, 1.95, 2.6),))[side]:
        crack(k, w.f, x, y, way)
    for x, y, wide, tall, turn, base in dict(front=((3.62, 1.36, 0.36, 0.17, 3, GREY * 0.55),), end=((5.62, 1.34, 0.30, 0.15, -4, HONEY_ * 0.45),), west=(), east=())[side]:
        g = w.f.on(x, y, 0.001, roll=turn)
        for s in (-1, 1):
            a, b = sorted((s * 0.002, s * tall / 2))
            d = q.uniform(-0.02, 0.02)
            k.beam(g.at(-wide / 2 + d, (a + b) / 2, 0.009), g.at(wide / 2 + d, (a + b) / 2, 0.009), b - a, 0.016, base * q.uniform(0.85, 1.15), up=g.z, m=k.gawood, chip=0.004, cut=0.3)
            for e in (-1, 1):
                bolt(k, g.on(e * (wide / 2 - 0.03) + d, (a + b) / 2 + q.normal(0, 0.008), 0.0172, pitch=90), 0.006)


def fall(k, f, x, y, a, b):
    """Where the plaster has fallen: the laths, the clay that is still between them, and the broken edge."""
    q = k.r
    n, seed = 38, int(q.integers(1 << 20))
    far = [1 + 0.34 * wave(1.3 * cos(t), 1.3 * sin(t), seed) + 0.22 * wave(3.4 * cos(t), 3.4 * sin(t), seed + 1) + 0.07 * wave(7 * cos(t), 7 * sin(t), seed + 2) + 0.07 * wave(19 * cos(t), 19 * sin(t), seed + 9) + 0.04 * q.uniform(-1, 1) for t in round_about(n)]
    ring = lambda s, z: [f.at(x + a * e * s * cos(t), y + b * e * s * sin(t), z) for t, e in zip(round_about(n), far)]
    k.tint(k.galime, vec(0.022, 0.017, 0.012), 0.0)
    k.galime.face(ring(1.0, 0.0008), f.z, [((p - f.o) @ f.x, (p - f.o) @ f.y) for p in ring(1.0, 0)])
    # The thickness of it shows at the lower edge, as broken clay and hair with a skin of lime, and the upper one lies in its own shadow.
    thin = [1.010 + 0.085 * max(0.0, 0.25 - sin(t)) * max(0.0, 0.35 + 1.5 * wave(4 * cos(t), 4 * sin(t), seed + 4)) for t in round_about(n)]
    outer = [f.at(x + a * e * s * cos(t), y + b * e * s * sin(t), 0.0016) for t, e, s in zip(round_about(n), far, thin)]
    inner = ring(1.0, 0.0012)
    for j in range(n):
        i, t = (j + 1) % n, 2 * pi * (j + 0.5) / n
        p = [inner[j], inner[i], outer[i], outer[j]]
        k.tint(k.galime, vec(0.150, 0.140, 0.105) * (0.35 + 0.75 * smooth(0.45 - sin(t)) + 0.5 * wave(3 * cos(t), 3 * sin(t), seed + 3)), 0.2)
        k.galime.face(p, f.z, [((e - f.o) @ f.x, (e - f.o) @ f.y) for e in p])
    for _ in range(3):
        t = q.uniform(0, 2 * pi)
        crack(k, f, x + a * 1.0 * cos(t), y + b * 1.0 * sin(t), t, 5, 0.0018)
    k.tint(k.galime, vec(0.16, 0.16, 0.13), 0.2)
    for _ in range(3):
        # Crumbs of it on the rail.
        s = q.uniform(0.004, 0.011)
        k.lathe(k.galime, f.on(x + q.normal(0, a * 0.6), 1.147, q.uniform(0.018, 0.055), turn=q.uniform(0, 90)), [(s, 0), (s * 0.8, s * 0.7), (0, s * 0.8)], 5)
    h = y - b * 0.80
    while h < y + b * 0.85:
        # A lath goes in behind the plaster on both sides, and some are broken.
        rim = [(x + a * e * cos(t), y + b * e * sin(t)) for t, e in zip(round_about(n), far)]
        cross = [[u0 + (u1 - u0) * (l - v0) / (v1 - v0) for (u0, v0), (u1, v1) in zip(rim, rim[1:] + rim[:1]) if (v0 - l) * (v1 - l) < 0] for l in (h - 0.009, h + 0.009)]
        if all(cross) and min(max(c) - min(c) for c in cross) > 0.04:
            lo, hi, tip = max(map(min, cross)) + 0.001, min(map(max, cross)) - 0.001, 0.0
            if q.random() < 0.10:
                lo = lo + (hi - lo) * q.uniform(0.2, 0.5)
            k.tint(k.gawood, GREY * q.uniform(0.38, 0.60), 0.07)
            four = [(lo, h - 0.009 - tip), (hi, h - 0.008 + tip), (hi, h + 0.009 + tip), (lo, h + 0.008 - tip)]
            k.gawood.face([f.at(u, v, 0.0030) for u, v in four], f.z, [(v, u) for u, v in four], tones=[e * (1 - 0.72 * smooth((h - y) / b * 1.3 - 0.05)) for e in (0.8, 1.0, 1.1, 0.9)])
        h += 0.030


def crack(k, f, x, y, way, n=7, thick=0.0020):
    """A crack in the wash, in strokes that get thinner. Now and then it forks."""
    q = k.r
    k.tint(k.clay, vec(0.052, 0.070, 0.056), 0.0)
    p, wild, far = vec(x, y), q.uniform(0.10, 0.50), q.uniform(0.7, 1.8)
    for j in range(n):
        way += q.normal(0, wild)
        o = p + vec(cos(way), sin(way)) * q.uniform(0.020, 0.070) * far
        s = vec(-sin(way), cos(way))
        if o[1] < 1.19:
            break
        k.clay.face([f.at(*(p + s * thick), 0.0012), f.at(*(o + s * thick * 0.75), 0.0012), f.at(*(o - s * thick * 0.75), 0.0012), f.at(*(p - s * thick), 0.0012)], f.z, [(0, 0)] * 4)
        if n > 4 and j in (1, 3) and q.random() < 0.7:
            crack(k, f, *o, way + q.choice((-1, 1)) * 0.9, 3, thick * 0.6)
        p, thick = o, thick * 0.75


# Where posts stand in the walls.
POSTS = dict(front=(0.09, 1.95, 4.27, 7.30), end=(0.09, 1.55, 4.14, 6.35, 8.32), west=(0.09, 2.18, 4.05, 6.71), east=(1.38, 3.66, 6.71))


def timbers(r):
    """What bears the house: posts in the walls, a plate under the joists, a girder down the middle with a post under it."""
    k = r.k
    for side, xs in POSTS.items():
        w = r.w[side]
        for a, b in [(0.0, w.long)]:
            k.batten(w.f, (a, r.high - 0.25), (b, r.high - 0.25), 0.17, TIMBER * 0.28, thick=0.11, cut=1.2)
            k.batten(w.f, (a, r.high - 0.075), (b, r.high - 0.075), 0.19, TIMBER * 0.34, thick=0.078, cut=1.2)
        for x in xs:
            if w.free(x, 0.09):
                k.batten(w.f, (x, 1.17), (x, r.high - 0.32), 0.17, TIMBER * r.r.uniform(0.6, 0.85), thick=0.085, cut=0.6)
    low = r.high - 0.18
    u0, u1, v0, v1 = r.spec.box
    k.beam(HOUSE.at(GIRDER, low - 0.12, v0 - 0.02), HOUSE.at(GIRDER, low - 0.12, v1 + 0.02), 0.25, 0.25, TIMBER * 0.36, chip=0.026, cut=0.7, ends=False)
    # The post was the mast of something. Hands and shoulders have blackened it, and cut in it how tall a child was.
    f = place(*[POST[0], 0, POST[1]])
    k.tint(k.gawood, vec(1, 1, 1), 0.03)
    tone = lambda y: blend(vec(0.060, 0.032, 0.016), vec(0.20, 0.10, 0.042), 1 - abs(y - 1.15) / 0.75)
    rings = [(0.118, 0.10), (0.122, 0.30), (0.118, 0.62), (0.112, 0.95), (0.110, 1.28), (0.110, 1.62), (0.112, 1.92), (0.118, low - 0.50)]
    skin(k.gawood, [oval(f, a, a, 14, y) for a, y in rings], (False, False), [tone(y) for _, y in rings])
    k.block(f, (-0.17, 0.17), (0.0, 0.11), (-0.17, 0.17), on_oak(DARK * 0.9), 0.016, m=k.oak)
    k.beam(f.at(0, low - 0.33, -0.55), f.at(0, low - 0.33, 0.55), 0.22, 0.17, TIMBER * 0.55, chip=0.02)
    for s in (-1, 1):
        bough(k, f.at(0, 1.70 + 0.06 * s, s * 0.07), f.at(0, low - 0.34, s * (0.50 + 0.04 * s)), f.at(0, 0, s) - f.o - UP, (0.15, 0.105), 0.095, vec(0.052, 0.034, 0.022), 0.045)
    k.drum(f, 0.13, (0, 2.4))
    for side, x in (("front", r.w["front"].at(GIRDER)), ("end", r.w["end"].at(GIRDER))):
        w = r.w[side]
        bough(k, w.f.at(x, 1.50, 0.05), w.f.at(x, low - 0.20, 0.66), w.f.z - UP, (0.22, 0.15), 0.12, vec(0.046, 0.031, 0.021), 0.07)
    return f


# ------------------------------------------------------------------------------------------------- the table for dice
@of(SILVER)
def dice_table(r, f):
    """Planks on two trestles, with a board nailed on edge along each side, so that no die is lost. A horse blanket is tacked over the
    planks, to make the dice lie still and hold their tongue."""
    k, q = r.k, r.r
    w = k.gawood
    a, b, bed, rim = 0.84, 0.46, 0.735, 0.828
    # The blanket. It has crept, and in one corner its tacks are gone and it lies in folds.
    m = k.baize
    m.brush = vec(1, 1, 1)
    nx, nz = 34, 21
    def lie(x, z):
        u, v = x / a, z / b
        pull = 0.0035 * wave(x * 5, z * 5, 3) + 0.004 * max(0.0, sin(9 * x + 5 * z + 2 * wave(x * 2, z * 2, 4))) * smooth(1.6 * abs(v) - 0.5)
        loose = smooth(1 - hypot(u - 0.92, v - 0.90) / 0.55)
        crease = loose * 0.020 * (0.6 + sin(26 * (x * 0.75 - z * 0.66) + 1.0))
        # Where sleeves have shoved it, it stands in ridges.
        for x_, z_, turn, high_, wide_, far_ in ((-0.30, -0.16, 0.45, 0.014, 0.018, 0.26), (0.36, 0.20, -0.55, 0.016, 0.016, 0.22), (-0.66, 0.30, 1.1, 0.012, 0.015, 0.16), (0.10, -0.38, 0.12, 0.011, 0.016, 0.24)):
            along, across = (x - x_) * cos(turn) + (z - z_) * sin(turn), (z - z_) * cos(turn) - (x - x_) * sin(turn)
            pull += high_ * np.exp(-((across - 0.05 * (along / far_) ** 2) / wide_) ** 2) * smooth(1.2 - abs(along) / far_)
        edge = 0.016 * smooth((max(abs(u), abs(v)) - 0.955) / 0.045)
        return bed + 0.003 + pull + max(0.0, crease) + edge
    stands = [(x, z * 0.86, s) for x, z, s in ((-0.68, 0.14, 0.060), (0.02, -0.42, 0.055), (0.72, -0.10, 0.052), (-0.30, -0.40, 0.075), (0.62, 0.16, 0.050), (-0.20, 0.27, 0.060))]
    def lies(x, z):
        c = 1.12 - 0.50 * smooth((max(abs(x) - a + 0.14, abs(z) - b + 0.14)) / 0.14) + 0.20 * np.exp(-((x / 0.42) ** 2 + (z / 0.24) ** 2))
        return c * min(1 - 0.55 * np.exp(-((hypot(x - u, z - v) / r_) ** 4)) for u, v, r_ in stands)
    xs, zs = np.linspace(-a, a, nx + 1), np.linspace(-b, b, nz + 1)
    g = np.array([[f.at(x, lie(x, z), z) for x in xs] for z in zs])
    o = np.cross(np.gradient(g, axis=1), np.gradient(g, axis=0))
    o /= np.linalg.norm(o, axis=2, keepdims=True)
    o = -o if o.mean((0, 1)) @ f.y < 0 else o
    for i in range(nz):
        for j in range(nx):
            e = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            m.lay([g[p] for p in e], f.y, [(0.5 + xs[p[1]] / a * 0.49, 0.5 + zs[p[0]] / b * 0.49) for p in e], [o[p] for p in e], [lies(xs[p[1]], zs[p[0]]) for p in e])
    for j in range(26):
        t = j / 26 * 2 * (a + b)
        x, z = (-a + t * 2, -b) if t < a else (a, -b + (t - a) * 2) if t < a + b else (a - (t - a - b) * 2, b) if t < 2 * a + b else (-a, b - (t - 2 * a - b) * 2)
        x, z = x * 0.965 + q.normal(0, 0.008), z * 0.945
        if x > 0.5 * a and z > 0.4 * b:
            continue
        bolt(k, f.on(x, lie(x, z) + 0.001, z), 0.0065)
    # Four boards on edge. No two are of one wood or of one height, and at the corners one runs past the other.
    t = 0.030
    shine = lambda long: (lambda x, y: 0.80 + 0.55 * smooth(0.5 + 0.8 * wave(x * 2.2, long, 87)) * (1 if y > 0.01 else 0.5))
    sides = ((f.on(0, 0, -b - t / 2), -a - 0.075, a + 0.030, RED_ELM * 0.66, 0.000), (f.on(0, 0, b + t / 2), -a - 0.030, a + 0.065, DARK * 1.5, -0.010),
             (f.on(-a - t / 2, 0, 0, turn=90), -b - 0.002, b + 0.002, DARK * 1.3, 0.008), (f.on(a + t / 2, 0, 0, turn=90), -b - 0.002, b + 0.002, RED_ELM * 0.58, -0.004))
    for n, (e, x0, x1, base, up) in enumerate(sides):
        k.beam(e.at(x0, (bed - 0.085 + rim + up) / 2, 0), e.at(x1, (bed - 0.085 + rim + up) / 2, 0), t, rim + up - bed + 0.085, base, m=w, chip=0.007, cut=0.28, spread=0.10)
        # Where the sleeves go, its upper edge is bright.
        plank(k, e, (x0 + 0.02, x1 - 0.02), (-t / 2 + 0.004, t / 2 - 0.004), rim + up + 0.0025, 0.005, base * 1.35, shine(n), chip=0.002, cut=0.2, rough=0.001, ends=False)
        for x in np.arange(x0 + 0.06, x1, 0.19):
            for s in (-1, 1):
                bolt(k, e.on(x + q.normal(0, 0.012), bed - 0.028 + q.normal(0, 0.006), s * t / 2, pitch=90 * s), 0.0065)
    # A lath over a crack in the board by the door, and a strap where it was broken.
    e = sides[0][0]
    k.beam(e.at(-0.32, bed + 0.005, -t / 2 - 0.006), e.at(0.06, bed - 0.002, -t / 2 - 0.006), 0.012, 0.045, PALE * 0.8, m=w, chip=0.003)
    strap(k, sides[1][0], (0.30, 0.335), (-t / 2 - 0.003, t / 2 + 0.003), bed - 0.06, rim - 0.008, FE * 1.4)
    # The planks seen from under, and the trestles: legs of ash in a beam of oak, and a rail through both with a wedge in its end.
    for j in range(4):
        z0, z1 = -b + 2 * b * j / 4, -b + 2 * b * (j + 1) / 4
        k.plain(w, f, (-a, a), (bed - 0.045, bed), (z0 + 0.002, z1 - 0.002), HONEY_ * 0.55, skip="u", grain=0)
    for s in (-1, 1):
        g_ = f.on(s * 0.56, 0, 0)
        k.beam(g_.at(0, bed - 0.095, -b + 0.06), g_.at(0, bed - 0.095, b - 0.06), 0.105, 0.10, HONEY_ * 0.55, m=w, chip=0.014)
        for z in (-1, 1):
            for x in (-1, 1):
                k.pole(g_.at(x * 0.105, 0.0, z * 0.37), g_.at(x * 0.020, bed - 0.12, z * 0.27), 0.030, HONEY_ * 0.62 * q.uniform(0.85, 1.15), w, 8, 0.86)
            k.beam(g_.at(-0.085, 0.20, z * 0.342), g_.at(0.085, 0.20, z * 0.342), 0.028, 0.045, HONEY_ * 0.5, m=w, chip=0.005)
        k.beam(g_.at(0, 0.245, -0.355), g_.at(0, 0.245, 0.355), 0.035, 0.075, HONEY_ * 0.55, m=w, chip=0.007)
    k.beam(f.at(-0.70, 0.30, 0), f.at(0.70, 0.30, 0), 0.032, 0.085, HONEY_ * 0.58, m=w, chip=0.007, cut=0.5)
    for s in (-1, 1):
        k.beam(f.at(s * 0.625, 0.22, 0), f.at(s * 0.630, 0.395, 0), 0.030, 0.022, PALE * 0.7, up=f.x, m=w, chip=0.004)
    k.solid(f, (-a - 0.03, a + 0.03), (-b - 0.03, b + 0.03), (0, rim))
    # What lies on it just now.
    tallow(k, f.on(0, bed + 0.0095, 0), ((0.47, 0.06, 0.010), (0.44, 0.09, 0.006), (-0.47, -0.07, 0.009), (-0.08, 0.43 * 0.9, 0.008), (-0.06, 0.36, 0.005)))
    on = lambda x, z, turn=0.0, up=0.0: f.on(x, lie(x, z * 0.86) + 0.002 + up, z * 0.86, turn=turn)
    def foot(x, z, near, far, n=10, dark=0.28):
        ring = [[(x + s * cos(t), z + s * sin(t)) for t in round_about(n)] for s in (near, (near + far) / 2, far)]
        for (i, c), (o, d) in (((0, dark), (1, 0.72)), ((1, 0.72), (2, 1.0))):
            for e in range(n):
                p = [ring[i][e], ring[i][(e + 1) % n], ring[o][(e + 1) % n], ring[o][e]]
                if all(abs(u) < a - 0.02 and abs(v) < b - 0.02 for u, v in p):
                    m.lay([f.at(u, lie(u, v) + 0.0011, v) for u, v in p], f.y, [(0.5 + u / a * 0.49, 0.5 + v / b * 0.49) for u, v in p], tones=[lies(u, v) * t_ for (u, v), t_ in zip(p, (c, c, d, d))])
    for x, z, near, far in ((-0.68, 0.14, 0.040, 0.085), (0.02, -0.42, 0.032, 0.072), (0.72, -0.10, 0.030, 0.068), (-0.30, -0.40, 0.040, 0.085), (0.62, 0.16, 0.030, 0.068)):
        foot(x, z, near, far)
    for x, z in ((0.02, 0.05), (0.085, 0.005), (-0.035, -0.02)):
        foot(x, z, 0.006, 0.020, 6)
    for x, z, turn, up, tone in ((0.02, 0.05, 24, 6, 1.0), (0.085, 0.005, 61, 5, 0.94), (-0.035, -0.02, 10, 3, 0.9)):
        die(k, on(x, z, turn), up=up, tone=tone)
    cup(k, on(-0.20, 0.27, 40, 0.036).on(roll=97))
    cup(k, on(0.62, 0.16, 200), 0.036, 0.09, vec(0.085, 0.04, 0.022))
    for x, z, count, face in ((0.36, -0.40, 11, 0), (0.395, -0.385, 6, 1), (0.365, -0.362, 2, 0), (-0.70, -0.12, 9, 0), (-0.668, -0.14, 4, 0), (0.13, 0.42, 8, 1), (0.165, 0.43, 5, 0), (0.15, 0.39, 1, 1)):
        pennies(k, on(x, z), count, face)
    for _ in range(5):
        t_, s = q.uniform(0, 2 * pi), q.uniform(0.25, 0.48)
        x, z = s * cos(t_) * 1.2 - 0.05, s * sin(t_) * 0.75
        penny(k, on(x, z, q.uniform(0, 90)), face=int(q.integers(2)))
    knife(k, on(0.50, -0.20, 200, 0.004))
    for x, z, count, face in ((0.745, 0.05, 10, 0), (0.750, 0.085, 4, 1), (0.715, 0.065, 1, 0), (-0.42, 0.41, 7, 0), (-0.39, 0.425, 3, 1)):
        pennies(k, on(x, z), count, face)
    # The score, in chalk on the outside of the boards, before each that plays.
    for e, x, s, count in ((sides[0][0], 0.42, -1, 4), (sides[1][0], -0.45, 1, 3), (sides[1][0], 0.62, 1, 4), (sides[0][0], -0.60, -1, 3)):
        fives(k, e.on(x, rim - 0.018, s * (t / 2 + 0.0006), turn=180 if s < 0 else 0).on(pitch=90), -0.05, -0.0, count, 0.010, 0.030, colour=vec(0.020, 0.010, 0.006), wide=0.0026)
    tankard(k, on(-0.68, 0.14, 130), full=0.5)
    beaker(k, on(0.02, -0.42, 250), base=CLAY * 0.9, full=0.5, n=18)
    beaker(k, on(0.72, -0.10, -30), 0.037, 0.10, TIN * 0.62, 0.3, m=k.pewter, n=18)
    dish(k, on(-0.30, -0.40), 0.062, vec(0.16, 0.085, 0.04))
    for _ in range(9):
        nut(k, on(-0.30 + q.normal(0, 0.022), -0.40 + q.normal(0, 0.022), q.uniform(0, 360), 0.010))


def nut(k, f):
    k.tint(k.clay, vec(0.20, 0.105, 0.045), 0.25)
    s = k.r.uniform(0.007, 0.0095)
    k.lathe(k.clay, f, [(s * 0.7, -s * 0.6), (s, 0), (0, s * 1.1)], 5)


# ------------------------------------------------------------------------------------------------- the long board
@of(CLEFT)
def long_board(r, f, long=3.95):
    """A board for shoving coins: two planks of elm that are waxed every week, with lines across its far end and a gutter all round. Who
    plays stands at its +X."""
    k, q = r.k, r.r
    high, wide = 0.865, 0.46
    waxed = lambda x, z: blend(vec(0.215, 0.124, 0.058), vec(0.43, 0.268, 0.128), 0.55 + 0.45 * np.exp(-((z / 0.15) ** 2)) + 0.12 * wave(x * 1.3, z * 4, 71)) * (1 - 0.25 * smooth((x - long / 2 + 0.35) / 0.35))
    for a, b in ((-wide / 2, -0.012), (-0.010, wide / 2)):
        plank(k, f, (-long / 2 + 0.11, long / 2 - 0.03), (a, b), high, 0.055, vec(1, 1, 1), waxed, rough=0.0, spread=0.05, chip=0.0016, cut=0.30)
    # The gutter and its rail, with the corner that somebody has mended.
    for s in (-1, 1):
        z = s * (wide / 2 + 0.062)
        plank(k, f, (-long / 2, long / 2), sorted((s * (wide / 2 - 0.02), s * (wide / 2 + 0.085))), high - 0.050, 0.025, DARK * 1.2, cut=0.6)
        rail = lambda x, z: 0.8 + 0.5 * smooth((x - long / 2 + 1.1) / 0.8) + 0.25 * wave(x * 2, s * 3, 73)
        plank(k, f, (-long / 2, long / 2), sorted((s * (wide / 2 + 0.082), s * (wide / 2 + 0.112))), high + 0.012, 0.088, HONEY_ * 0.82, rail, chip=0.010, cut=0.45)
    for x in (-long / 2 + 0.014, long / 2 + 0.004):
        k.beam(f.at(x, high - 0.030, -wide / 2 - 0.112), f.at(x, high - 0.030, wide / 2 + 0.112), 0.030, 0.080, HONEY_ * 0.85, m=k.gawood, chip=0.009)
    plank(k, f, (-long / 2 + 0.031, -long / 2 + 0.107), (-wide / 2 + 0.02, wide / 2 - 0.02), high - 0.049, 0.025, DARK * 1.1, cut=0.12)
    strap(k, f, (long / 2 - 0.05, long / 2 + 0.022), (wide / 2 + 0.078, wide / 2 + 0.118), high - 0.02, high + 0.016, FE * 1.4)
    # Lines cut across, full of wax and dirt: nine beds at the far end, and one to shove from.
    cut = vec(0.030, 0.014, 0.007)
    for j in range(10):
        x = -long / 2 + 0.24 + 0.125 * j
        strokes(k, f.on(0, high, 0), [(x, -wide / 2 + 0.012, x + q.uniform(-0.002, 0.002), wide / 2 - 0.012)], 0.0045, cut, 0.0014)
    strokes(k, f.on(0, high, 0), [(long / 2 - 0.42, -wide / 2 + 0.012, long / 2 - 0.42, wide / 2 - 0.012), (-long / 2 + 0.24, 0.0, -long / 2 + 0.24 + 1.125, 0.0)], 0.0045, cut, 0.0016)
    strokes(k, f.on(0, high, 0), [(-long / 2 + 0.115, -0.011, 0.0, -0.011), (0.0, -0.011, long / 2 - 0.035, -0.011)], 0.0052, vec(0.050, 0.025, 0.012), 0.0013)
    # Three trestles of ship's oak, braced with one long rail.
    for x in (-long / 2 + 0.42, 0.06, long / 2 - 0.46):
        g = f.on(x, 0, 0)
        k.beam(g.at(0, high - 0.11, -0.30), g.at(0, high - 0.11, 0.30), 0.10, 0.10, DARK * 1.25, m=k.gawood, chip=0.012)
        for s in (-1, 1):
            k.beam(g.at(0, 0.05, s * 0.27), g.at(0, high - 0.15, s * 0.13), 0.085, 0.075, DARK * 1.2, up=f.x, m=k.gawood, chip=0.010, ends=False)
            k.beam(g.at(-0.10, 0.03, s * 0.28), g.at(0.10, 0.03, s * 0.28), 0.09, 0.06, DARK, m=k.gawood, chip=0.012)
        k.beam(g.at(0, 0.30, -0.176), g.at(0, 0.30, 0.176), 0.05, 0.09, HONEY_ * 0.8, m=k.gawood, chip=0.008)
    k.beam(f.at(-long / 2 + 0.30, 0.36, 0), f.at(long / 2 - 0.34, 0.36, 0), 0.05, 0.10, HONEY_ * 0.75, m=k.gawood, chip=0.008, cut=0.9)
    k.solid(f, (-long / 2, long / 2), (-wide / 2 - 0.11, wide / 2 + 0.11), (0, high))
    top = high + 0.0012
    for x, z, face in ((-1.66, 0.05, 0), (-1.60, 0.11, 1), (-1.42, -0.11, 1), (-1.36, -0.02, 0), (-1.30, 0.13, 0), (-1.13, 0.02, 0), (-1.07, -0.14, 1), (-0.94, -0.06, 1), (-0.62, 0.12, 1), (-0.15, -0.03, 0)):
        penny(k, f.on(x, top, z, turn=q.uniform(0, 90)), 0.0175, face, vec(0.62, 0.60, 0.55) * q.uniform(0.8, 1.1) if face else vec(0.48, 0.25, 0.14) * q.uniform(0.8, 1.1))
    for x, z in ((-1.2, wide / 2 + 0.045), (-1.86, -0.08), (-0.4, -wide / 2 - 0.05)):
        penny(k, f.on(x, high - 0.049, z), 0.0155, 1)
    pennies(k, f.on(long / 2 - 0.16, top, -0.15), 4, 1)
    penny(k, f.on(long / 2 - 0.13, top, -0.11), 0.0155)
    wet_rings(k, f.on(0, top, 0), ((1.72, 0.16, 0.040), (1.66, 0.13, 0.040), (1.38, -0.17, 0.038), (0.84, 0.17, 0.040), (0.20, -0.17, 0.038), (-0.72, 0.17, 0.041), (-0.69, 0.14, 0.041)))
    tallow(k, f.on(0, top, 0), ((-0.9, 0.12, 0.009), (-0.88, 0.14, 0.006), (0.45, -0.10, 0.008), (0.47, -0.13, 0.005), (-0.23, 0.05, 0.007)))
    # Fine sand in a bowl, to make it glide, and some of it on the board.
    e = f.on(long / 2 - 0.20, top, 0.12)
    k.tint(k.gawood, HONEY_ * 0.8, 0.05)
    k.lathe(k.gawood, e, [(0.045, 0), (0.070, 0.030), (0.074, 0.045), (0.067, 0.045), (0.060, 0.030)], 14)
    k.tint(k.clay, vec(0.42, 0.36, 0.26), 0.05)
    k.lathe(k.clay, e, [(0.061, 0.031), (0.030, 0.038), (0.0, 0.040)], 10)
    # Chalk on the rail, and the lump of beeswax in its rag.
    fives(k, f.on(long / 2 - 0.9, high + 0.0125, wide / 2 + 0.085), 0, 0.003, 8, 0.011, 0.018, colour=vec(0.020, 0.010, 0.006), wide=0.0026)
    fives(k, f.on(long / 2 - 0.9, high + 0.0125, -wide / 2 - 0.109), 0, 0.003, 6, 0.011, 0.018, colour=vec(0.020, 0.010, 0.006), wide=0.0026)


# ------------------------------------------------------------------------------------------------- the merels and the tables
@of(ASH)
def merels_table(r, f):
    """A small table under the window. Three squares are cut into its top, and years of thumbs have darkened the crossings."""
    k, q = r.k, r.r
    high, a, b = 0.735, 0.90, 0.78
    dark = lambda x, z: blend(vec(0.255, 0.190, 0.125), vec(0.105, 0.068, 0.040), 0.15 + 1.3 * smooth((max(abs(x) / a, abs(z) / b) - 0.40) / 0.14) * 0.6 + 0.35 * wave(x * 4, z * 4, 81))
    for j in range(3):
        z0, z1 = -b / 2 + b * j / 3, -b / 2 + b * (j + 1) / 3
        plank(k, f, (-a / 2 + q.uniform(-0.012, 0.012), a / 2 + q.uniform(-0.012, 0.012)), (z0 + 0.0015, z1 - 0.0015), high + q.uniform(-0.0015, 0.0015), 0.045, vec(1, 1, 1), dark, spread=0.07, cut=0.15, rough=0.002)
    for x in (-a / 2 + 0.07, a / 2 - 0.07):
        k.beam(f.at(x, high - 0.070, -b / 2 + 0.05), f.at(x, high - 0.070, b / 2 - 0.05), 0.045, 0.06, DARK * 1.3, m=k.gawood, chip=0.006)
        for s in (-1, 1):
            g = f.on(x, 0, s * (b / 2 - 0.09))
            k.pole(f.at(x * 1.13, 0, s * (b / 2 - 0.045)), f.at(x, high - 0.045, s * (b / 2 - 0.10)), 0.027, DARK * 1.7 * q.uniform(0.8, 1.2), k.gawood, 8, 1.22)
        k.beam(f.at(x, 0.12, -b / 2 + 0.10), f.at(x, 0.12, b / 2 - 0.10), 0.035, 0.045, HONEY_ * 0.6, m=k.gawood, chip=0.006)
    k.beam(f.at(-a / 2 + 0.07, 0.12, 0), f.at(a / 2 - 0.07, 0.12, 0), 0.035, 0.045, HONEY_ * 0.6, m=k.gawood, chip=0.006)
    for s in (-1, 1):
        k.beam(f.at(-a / 2 + 0.09, high - 0.085, s * (b / 2 - 0.09)), f.at(a / 2 - 0.09, high - 0.085, s * (b / 2 - 0.09)), 0.025, 0.08, HONEY_ * 0.65, m=k.gawood, chip=0.004)
    k.solid(f, (-a / 2, a / 2), (-b / 2, b / 2), (0, high))
    strokes(k, f.on(0, high, 0), [(-a / 2 + 0.008, s * b / 6, a / 2 - 0.008, s * b / 6) for s in (-1, 1)], 0.0115, vec(0.045, 0.029, 0.018), 0.0019)
    g, cut = f.on(0.02, high, 0.0), vec(0.050, 0.029, 0.017)
    step = 0.073
    lines = []
    for n in (1, 2, 3):
        s = n * step
        lines += [(-s, -s, s, -s), (s, -s, s, s), (s, s, -s, s), (-s, s, -s, -s)]
    lines += [(step, 0, 3 * step, 0), (-3 * step, 0, -step, 0), (0, step, 0, 3 * step), (0, -3 * step, 0, -step)]
    for x0, z0, x1, z1 in lines:
        # Cut with a knife along a lath, in two or three goes, deeper here than there.
        o, e = vec(x0, z0) + q.normal(0, 0.0016, 2), vec(x1, z1) + q.normal(0, 0.0016, 2)
        way = (e - o) / np.linalg.norm(e - o)
        o, e = o - way * q.uniform(0, 0.007), e + way * q.uniform(0, 0.007)
        ts = np.linspace(0, 1, 5)
        bow = [vec(-way[1], way[0]) * q.normal(0, 0.0008) for _ in ts]
        for a_, b_, u, v in zip(ts, ts[1:], bow, bow[1:]):
            strokes(k, g, [(*(o + (e - o) * a_ + u), *(o + (e - o) * b_ + v))], 0.0048 * q.uniform(0.75, 1.1), cut * q.uniform(0.8, 1.45), 0.0022)
    points = [(n * step * x, n * step * z) for n in (1, 2, 3) for x in (-1, 0, 1) for z in (-1, 0, 1) if (x, z) != (0, 0)]
    k.tint(k.clay, cut, 0.1)
    for x, z in points:
        k.clay.face([g.at(x + 0.0075 * cos(t), 0.0024, z + 0.0075 * sin(t)) for t in round_about(8)], f.y, [(0, 0)] * 8)
    # A game that is half done: nine of bog oak, and nine that were sawn from a cow's leg. Ede has put a button for the one that was marked.
    order = q.permutation(len(points))
    def man(at, pale):
        k.tint(k.clay, vec(0.50, 0.42, 0.27) if pale else vec(0.022, 0.017, 0.014), 0.18)
        s, h = q.uniform(0.0125, 0.0165), q.uniform(0.006, 0.012)
        k.lathe(k.clay, at, [(s * 0.98, 0), (s, h * 0.5), (s * q.uniform(0.7, 0.9), h), (0, h * q.uniform(0.85, 1.1))], int(q.integers(11, 14)))
    for n, j in enumerate(order[:13]):
        x, z = points[j]
        man(g.on(x + q.normal(0, 0.002), 0.0022, z + q.normal(0, 0.002)), n % 2 == 0)
    for n, (x, z) in enumerate(((0.34, 0.20), (0.375, 0.225), (0.345, 0.25), (-0.36, -0.22))):
        man(f.on(x, high + 0.001, z), n == 3)
    disc(k, k.pewter, f.on(0.315, high + 0.004, 0.222), 0.011, 0.0, 0.003, BRASS, 9, under=False, chip=0.001)
    beaker(k, f.on(-0.33, high, 0.25, turn=70), base=vec(0.10, 0.12, 0.055), full=0.4)
    wet_rings(k, f.on(0, high + 0.0008, 0), ((-0.37, 0.14, 0.036), (-0.33, 0.12, 0.036), (0.36, -0.13, 0.040), (0.33, 0.06, 0.038)))
    tallow(k, f.on(0, high + 0.0008, 0), ((0.16, -0.31, 0.008), (0.175, -0.29, 0.005), (-0.05, 0.32, 0.007), (0.33, -0.05, 0.006), (-0.34, -0.10, 0.009)))
    tankard(k, f.on(0.34, high, -0.24, turn=-60), 0.043, 0.12, RED_ELM, 0.75)


@of(SILVER)
def tables_cask(r, f):
    """A hogshead on end, with a round top nailed to it, and on that a board for tables in its open box."""
    k, q = r.k, r.r
    cask(k, f, 0.365, 0.715, vec(0.074, 0.062, 0.048), 20, head=False, belly=0.10)
    high = 0.752
    wear = lambda x, z: 0.85 + 0.5 * smooth(1 - hypot(x, z) / 0.5) + 0.2 * wave(x * 5, z * 5, 83)
    rr = 0.475
    for j in range(5):
        a, b = -rr + 2 * rr * j / 5, -rr + 2 * rr * (j + 1) / 5
        k.tint(k.gawood, HONEY_, 0.18)
        zs = np.linspace(a + 0.0015, b - 0.0015, 8)
        edge = [(z, (max(0.0, rr * rr - z * z)) ** 0.5) for z in zs]
        ring = [(x, z) for z, x in edge] + [(-x, z) for z, x in edge[::-1]]
        ring = [p for n, p in enumerate(ring) if hypot(p[0] - ring[n - 1][0], p[1] - ring[n - 1][1]) > 1e-3]
        half = lambda z: (max(0.0, rr * rr - z * z)) ** 0.5
        zz, parts = np.linspace(a + 0.0015, b - 0.0015, 8 if j in (0, 4) else 4), 12
        for z0, z1 in zip(zz, zz[1:]):
            for i in range(parts):
                s, t = 2 * i / parts - 1, 2 * (i + 1) / parts - 1
                four = [(s * half(z0), z0), (t * half(z0), z0), (t * half(z1), z1), (s * half(z1), z1)]
                four = [p for n, p in enumerate(four) if hypot(p[0] - four[n - 1][0], p[1] - four[n - 1][1]) > 1e-3]
                if len(four) > 2:
                    k.gawood.face([f.at(x, high, z) for x, z in four], f.y, [(z, -x) for x, z in four], tones=[wear(*p) * 0.9 for p in four])
        k.gawood.face([f.at(x, high - 0.034, z) for x, z in ring], -f.y, [(z, -x) for x, z in ring], tones=[0.4] * len(ring))
        for (x0, z0), (x1, z1) in zip(ring, ring[1:] + ring[:1]):
            if abs(hypot(x0, z0) - rr) < 0.01 and abs(hypot(x1, z1) - rr) < 0.01 and (x0 * x1 > 0 or abs(z0 + z1) > 1.9 * rr):
                k.gawood.face([f.at(x0, high, z0), f.at(x1, high, z1), f.at(x1, high - 0.034, z1), f.at(x0, high - 0.034, z0)], f.way(x0 + x1, 0, z0 + z1 if x0 * x1 > 0 else 9 * (z0 + z1)), [(0, 0), (0, -0.1), (0.03, -0.1), (0.03, 0)], tones=[1.2, 1.2, 0.7, 0.7])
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
            k.lathe(k.clay, at, [(0.0165, 0), (0.0160, 0.0066), (0, 0.0070)], 9)
    for x, z, up, turn in ((0.10, 0.015, 3, 20), (0.145, -0.02, 5, 70)):
        die(k, g.on(x, 0.0132, z, turn=turn), 0.013, up)
    beaker(k, f.on(0.02, high, 0.385, turn=100), 0.038, 0.10, TIN * 0.9, 0.5, m=k.pewter)
    beaker(k, f.on(0.13, high, -0.36, turn=10), 0.040, 0.10, CLAY * 1.1, 0.0)
    dish(k, f.on(0.345, high, 0.20), 0.055, FE * 1.2)
    wet_rings(k, f.on(0, high, 0), ((-0.05, 0.37, 0.037), (0.06, 0.345, 0.037), (-0.34, 0.14, 0.041), (-0.31, 0.20, 0.041), (0.23, -0.31, 0.040), (-0.28, -0.25, 0.038)))
    tallow(k, f.on(0, high, 0), ((0.28, 0.25, 0.008), (0.265, 0.24, 0.005), (0.40, 0.12, 0.007)))
    lit_candle(r, f.on(0.345, high + 0.005, 0.20), LUMENS["cask"], 0.075, 0.016)


# ------------------------------------------------------------------------------------------------- what burns
LUMENS = dict(north=95_000, dice=1_060_000, pole=680_000, pan=530_000, cask=380_000, ede=220_000, wall=62_000, post=210_000, coals=4_300_000)
TONE = dict(always=2.0, day=11000.0, evening=2.85, glare=6.0, even=0.215, about=0.27)
FILL = [((u, 1.1, v), 28) for u in (1.6, 3.8, 6.0, 7.9) for v in (11.2, 13.4, 15.6)] + [((u, 2.0, v), 16) for u in (2.6, 6.6) for v in (12.0, 15.2)]


def smoke(r):
    """What hangs under the joists of an evening: the breath, the tallow and the coals of a dozen people. It shows where a flame
    shines on it, and is drawn as the flames are: it only makes lighter what is behind it. All its edges are nothing."""
    m = r.evening.batches["flame"]
    m.brush, m.shift = vec(1, 1, 1), np.zeros(2)
    warm = vec(0.92, 0.57, 0.29)
    lamps = np.array([l[:3] for l in r.evening.lights] + [l[:3] for l in r.always.lights])
    for p in lamps:
        # A glow round each flame, on four upright discs through it.
        for t in round_about(6)[:3]:
            a = vec(cos(t + 0.2), 0, sin(t + 0.2))
            way = np.cross(a, UP)
            old = None
            for s in (0.0, 0.018, 0.042, 0.085, 0.20, 0.58):
                much = 0.13 * np.exp(-((s / 0.030) ** 2)) + 0.050 * np.exp(-((s / 0.090) ** 2)) + 0.018 * np.exp(-((s / 0.25) ** 2))
                new = [p + a * s * cos(e) + UP * s * sin(e) for e in round_about(10)], warm * (much if s < 0.5 else 0)
                if old is not None:
                    for j in range(10):
                        i = (j + 1) % 10
                        m.face([old[0][j], new[0][j], new[0][i], old[0][i]][1 if old[2] == 0 else 0:], way, [(0, 0)] * (3 if old[2] == 0 else 4), tones=[old[1], new[1], new[1], old[1]][1 if old[2] == 0 else 0:])
                old = (*new, s)
    u0, u1, v0, v1 = r.spec.box
    us, vs = np.linspace(u0, u1, 10), np.linspace(v0, v1, 9)
    for n, y in enumerate((1.80, 1.93, 2.06, 2.19, 2.32, 2.45)):
        def thick(u, v):
            edge = smooth(min(u - u0, u1 - u, v - v0, v1 - v) / 0.7)
            p = HOUSE.at(u, y, v)
            near = sum(1 / (0.35 + float((p - l) @ (p - l))) for l in lamps)
            return warm * (0.013, 0.023, 0.033, 0.041, 0.047, 0.051)[n] * edge * min(2.5, 0.085 * near ** 1.7) * max(0.2, 0.75 + 1.3 * wave(u * 0.9, v * 0.9, 90 + n))
        for a, b in zip(us, us[1:]):
            for c, d in zip(vs, vs[1:]):
                four = [(a, c), (b, c), (b, d), (a, d)]
                m.face([HOUSE.at(u, y + 0.05 * wave(u, v, 95 + n), v) for u, v in four], -UP, [(0, 0)] * 4, tones=[thick(*e) for e in four])


def gleam(r):
    """What is glazed, scoured or greasy throws the nearest flames back. The light of the room lies in the corners and knows nothing of
    who looks, so the glint is where somebody in the middle of the floor has it."""
    k = r.k
    lamps = np.array([l[:3] for kit in (r.always, r.evening) for l in kit.lights])
    eye = HOUSE.at(4.7, 1.6, 13.3)
    for name, much, tight, cold in (("glaze", 1.9, 70, 0.30), ("pewter", 2.0, 40, 0.18), ("black", 1.0, 30, 0.02), ("leather", 0.7, 16, 0.02), ("bone", 0.35, 18, 0.03)):
        m = k.batches[name]
        if not m.p:
            continue
        p, n, c = np.array(m.p), np.array(m.n), np.array(m.c)
        to = eye - p
        to /= np.linalg.norm(to, axis=1, keepdims=True)
        shine = np.zeros(len(p))
        for l in lamps:
            d = l - p
            far = np.linalg.norm(d, axis=1, keepdims=True)
            half = d / far + to
            half /= np.maximum(np.linalg.norm(half, axis=1, keepdims=True), 1e-9)
            shine += np.clip((n * half).sum(1), 0, 1) ** tight * np.clip(1.6 / far[:, 0], 0, 1.4) ** 1.5
        shine = np.minimum(shine, 1.15)[:, None]
        m.c = list(c * (1 + much * shine) + cold * 0.35 * shine * vec(1, 0.9, 0.75) * pictures.even("games") / 0.2)
    # A streak of the lamps along what is waxed, and on seats and rims.
    m = k.gawood
    p, n, c = np.array(m.p), np.array(m.n), np.array(m.c)
    h = p[:, 1] - HOUSE.o[1]
    flat = (n[:, 1] > 0.9) & (h > 0.40) & (h < 1.10)
    b = HOUSE.at(*[BOARD[0], 0.865, BOARD[1]])
    waxed = flat & (np.abs(p[:, 0] - b[0]) < 0.26) & (np.abs(p[:, 2] - b[2]) < 2.0) & (np.abs(h - 0.865) < 0.01)
    shine = np.zeros(len(p))
    to = eye - p
    to /= np.linalg.norm(to, axis=1, keepdims=True)
    for l in np.array([l[:3] for l in r.evening.lights]):
        d = l - p
        far = np.linalg.norm(d, axis=1, keepdims=True)
        half = d / far + to
        half /= np.maximum(np.linalg.norm(half, axis=1, keepdims=True), 1e-9)
        shine += np.clip((n * half).sum(1), 0, 1) ** 22 * np.clip(1.3 / far[:, 0], 0, 1.3) ** 1.5
    c *= (1 + np.minimum(shine, 1.2) * np.where(waxed, 0.75, np.where(flat, 0.55, 0.0)))[:, None]
    m.c = list(c)


def rubbed(m):
    """Hands, sleeves and hips have taken the dirt off every edge that they reach, and left it in the corners."""
    n, y = np.abs(np.array(m.n)[:, 1]), np.array(m.p)[:, 1] - HOUSE.o[1]
    edge = (n > 0.3) & (n < 0.93) & (y > 0.25) & (y < 1.25)
    c = np.array(m.c)
    c[edge] *= 1.7 * vec(1.0, 0.95, 0.88)
    m.c = list(np.minimum(c, 0.55))


def one_wood(r):
    """The lime of the house is made in the picture of this room, so that it costs no meshes of its own. And the brush of its oak is
    here the colour that the thing has."""
    k = r.k
    old, new = k.plaster, k.galime
    first = len(new.p)
    new.p += old.p
    new.n += old.n
    new.uv += [q * vec(1, 1) * old.tile / new.tile * 0.8 for q in old.uv]
    new.c += [c * vec(0.39, 0.33, 0.24) for c in old.c]
    new.w += old.w
    new.i += [tuple(j + first for j in t) for t in old.i]
    old.cut(0, 0)
    k.oak.c = [c * vec(0.128, 0.100, 0.076) for c in k.oak.c]
    # Smoke and hands make every wood greyer than it was when it was sawn.
    for m in (k.oak, k.gawood):
        c = np.array(m.c)
        m.c = list(c * 0.76 + c.mean(1, keepdims=True) * vec(1.10, 1.0, 0.86) * 0.24)


def cross_lamp(r, f, post):
    """Two laths across each other with a candle on each end, let down over the table on a line that goes to the post, so low that those
    who sit there see each other over the flames."""
    k = r.k
    y = 1.50
    left = iter((0.055, 0.125, 0.085, 0.040))
    for turn, d in ((8, 0.0), (98, 0.018)):
        g = f.on(0, y + d, 0, turn=turn)
        k.beam(g.at(-0.50, 0, 0), g.at(0.50, 0, 0), 0.030, 0.026, HONEY_ * 0.55, m=k.gawood, chip=0.005)
        for s in (-1, 1):
            e = g.on(s * 0.47, 0.013, 0)
            dish(k, e, 0.040, FE * 1.1)
            k.pole(e.at(0, 0, 0), e.at(0, 0.02, 0), 0.016, FE, k.black, 7, 1.0)
            lit_candle(r, e.on(0.012 * s, 0.006, 0), LUMENS["dice"], next(left), 0.0112, soft=0.075)
            # Tallow hangs under the dish.
            for _ in range(2):
                a = k.r.uniform(0, 2 * pi)
                p = e.at(0.036 * cos(a), 0.010, 0.036 * sin(a))
                k.pole(p, p - UP * k.r.uniform(0.012, 0.030), 0.0042, vec(0.30, 0.225, 0.120), k.wax, 5, 0.55, spread=0.04)
    top = r.high - 0.20
    hook = f.at(0, y + 0.52, 0)
    for turn in (8, 98, 188, 278):
        g = f.on(0, y, 0, turn=turn)
        k.pole(g.at(0.38, 0.02, 0), hook, 0.004, HEMP * 0.5, k.rope_batch, 4, 1.0, ends=False)
    knot(k, hook, 0.016)
    k.pole(hook, f.at(0, top - 0.06, 0), 0.007, HEMP * 0.55, k.rope_batch, 5, 1.0, ends=False)
    # Over a wheel under the joist, along to the girder, over another, and down to a cleat.
    g = f.on(0, top + 0.02, 0, turn=0)
    for z in (-0.022, 0.022):
        k.plain(k.gawood, g, (-0.035, 0.035), (-0.12, 0.02), (z - 0.006, z + 0.006), HONEY_ * 0.5)
    k.pole(g.at(0, -0.075, -0.028), g.at(0, -0.075, 0.028), 0.028, HONEY_ * 0.8, k.gawood, 10, 1.0)
    a, b = f.at(0, top - 0.05, 0), post.at(0.15, top - 0.30, 0.10)
    cleat = post.at(0.118, 1.22, 0.03)
    # The second wheel, of iron, in a strap that is nailed to the timber over it.
    across = unit(np.cross(b - a, UP))
    k.pole(b - across * 0.008 - UP * 0.020, b + across * 0.008 - UP * 0.020, 0.021, FE * 1.3, k.black, 10, 1.0)
    for s in (-1, 1):
        k.pole(b + across * 0.013 * s - UP * 0.026, b + across * 0.010 * s + UP * 0.085, 0.0045, FE, k.black, 4, 1.0)
    k.rope([a, b], 0.0065, HEMP * 0.55, 5, slack=0.02, parts=6)
    k.rope([b, (b + cleat) / 2 + post.z * 0.03 + post.x * 0.012, cleat], 0.0085, HEMP * 0.75, 6)
    k.beam(post.at(0.122, 1.12, 0.03), post.at(0.122, 1.32, 0.03), 0.022, 0.022, HONEY_ * 0.5, up=post.z, m=k.gawood, chip=0.005)
    for j in range(5):
        for s in (-1, 1):
            k.pole(post.at(0.136 + 0.004 * j, 1.22 - s * 0.075, 0.03 - 0.016), post.at(0.136 + 0.004 * j, 1.22 + s * 0.075, 0.03 + 0.016), 0.006, HEMP * 0.52, k.rope_batch, 4, 1.0, ends=False)
    k.rope([post.at(0.14, 1.18, 0.05), post.at(0.16, 0.98, 0.07), post.at(0.155, 0.80, 0.05), post.at(0.15, 0.96, 0.02), post.at(0.14, 1.2, 0.02)], 0.006, HEMP * 0.52)


def pole_lamp(r, f):
    """A piece of a cart's pole hangs over the long board in two chains, with three irons driven into it for candles."""
    k = r.k
    y = 1.76
    k.beam(f.at(-0.80, y - 0.008, 0.0), f.at(0.84, y + 0.010, 0.0), 0.078, 0.088, GREY * 0.50, m=k.gawood, chip=0.016, cut=0.21, spread=0.16)
    # The holes that it had when it was a pole, and one with its peg still in it.
    for x, h in ((-0.33, 0.048), (0.27, 0.048), (0.62, 0.020)):
        for s in (-1, 1):
            k.tint(k.clay, SOOT * 0.4, 0.0)
            k.clay.face([f.at(x + p * 0.017, y + e * h / 2, s * 0.0398) for p, e in ((-1, -1), (1, -1), (1, 1), (-1, 1))], f.z * s, [(0, 0)] * 4)
    k.pole(f.at(0.62, y, -0.075), f.at(0.62, y + 0.004, 0.082), 0.011, HONEY_ * 0.6, k.gawood, 7, 0.9)
    for x, high in ((-0.50, 0.105), (0.02, 0.040), (0.47, 0.075)):
        e = f.on(x, y + 0.072, k.r.uniform(-0.008, 0.008))
        k.pole(e.at(0, -0.045, 0), e.at(0, 0.02, 0), 0.006, FE, k.black, 6, 1.0)
        dish(k, e, 0.046, FE * 0.9)
        lit_candle(r, e.on(0, 0.006, 0), LUMENS["pole"], high, 0.0118, soft=0.06)
        for _ in range(3):
            a = k.r.uniform(0, 2 * pi)
            p = e.at(0.042 * cos(a), 0.010, 0.042 * sin(a))
            k.pole(p, p - UP * k.r.uniform(0.02, 0.06), 0.005, vec(0.50, 0.40, 0.23), k.wax, 5, 0.4, spread=0.04)
    for s in (-1, 1):
        p = f.at(s * 0.68, y + 0.055, 0)
        top = f.at(s * 0.66, r.high - 0.17, 0)
        links = 15
        for j in range(links):
            a, b = p + (top - p) * (j / links), p + (top - p) * ((j + 1.25) / links)
            side = f.z * 0.011 if j % 2 else f.x * 0.011
            for e in (-1, 1):
                k.pole(a + side * e, b + side * e, 0.0035, IRON, k.iron, 4, 1.0, ends=False)
        # A band of iron round the wood, with an eye.
        for z0, z1, y0, y1 in ((-0.0465, 0.0465, 0.046, 0.051), (-0.0465, 0.0465, -0.056, -0.051), (-0.0465, -0.0405, -0.053, 0.048), (0.0405, 0.0465, -0.053, 0.048)):
            k.plain(k.black, f, (s * 0.68 - 0.014, s * 0.68 + 0.014), (y + y0, y + y1), (z0, z1), FE * 0.8)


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
    k.pole(f.at(0.055, y + 0.016, 0), f.at(0.098, y + 0.030, 0), 0.0035, vec(0.10, 0.08, 0.06), k.clay, 5, 0.8)
    flame(r.evening, f.on(0.100, y + 0.031, 0), LUMENS["pan"], 0.034)


def embers(k, f, r):
    """A bed that glows in its cracks, and on it charcoal: black, or grey with ash on the side that has been up for a while."""
    q = k.r
    hot = lambda x, z: smooth(0.62 + 0.9 * wave(x * 16, z * 16, 41) + 0.35 * (1 - hypot(x, z) / r))
    low, mid, top = vec(0.060, 0.012, 0.004), vec(2.0, 0.48, 0.050), vec(4.4, 2.05, 0.42)
    colour = lambda t: blend(low, mid, t / 0.8) if t < 0.8 else blend(mid, top, (t - 0.8) * 5)
    rise = lambda s: 0.055 * (1 - (s / r) ** 2)
    k.glow.brush = vec(1, 1, 1)
    rings, n = (0.0, 0.04, 0.08, 0.12, 0.16, r), 18
    lumps = []
    for j in range(58):
        for _ in range(8):
            # They lie beside each other before they lie on each other.
            a, s = q.uniform(0, 2 * pi), (r - 0.018) * q.random() ** 0.5
            x, z = s * cos(a), s * sin(a)
            if all(hypot(x - u, z - v) > 0.026 for u, v, _ in lumps[-40:]):
                break
        lumps.append((x, z, 0.014 + 0.023 * q.random() ** 1.6))
    near = lambda x, z: min(hypot(x - u, z - v) - s * 0.8 for u, v, s in lumps[:44])
    for a, b in zip(rings, rings[1:]):
        for j in range(n):
            t0, t1 = 2 * pi * j / n, 2 * pi * (j + 1) / n
            p = [(a * cos(t0), a * sin(t0)), (b * cos(t0), b * sin(t0)), (b * cos(t1), b * sin(t1)), (a * cos(t1), a * sin(t1))][1 if a == 0 else 0:]
            k.glow.face([f.at(x, rise(hypot(x, z)), z) for x, z in p], UP, [(0, 0)] * len(p), tones=[colour(hot(x, z) * smooth(0.35 + near(x, z) / 0.012)) * (1 - 0.75 * smooth((hypot(x, z) - 0.12) / 0.08)) for x, z in p])
    plain = np.array(pictures.SHINING["glow"])
    for j, (x, z, size) in enumerate(lumps):
        # Broken edges, and a face that was split from the next piece. What lies deep glows, and the top of it has a skin of ash.
        s = hypot(x, z)
        g = f.on(x, rise(s) + size * 0.45 + (0.020 if j > 43 else 0), z, turn=q.uniform(0, 360), pitch=q.uniform(-35, 35), roll=q.uniform(-35, 35))
        sides = int(q.integers(4, 7))
        cuts = q.uniform(0.70, 1.20, (3, sides))
        rows = [[g.at(size * e * c * cos(t), y * size, size * e * c * 0.85 * sin(t)) for t, c in zip(round_about(sides), cuts[i])] for i, (e, y) in enumerate(((0.80, -0.75), (1.0, 0.10), (0.72, 0.62)))]
        fire = (0.5 + 1.5 * q.random() ** 1.5) * smooth(1.35 - s / r) * (0.45 if j > 43 else 1.0)
        ash = q.random() ** 1.6
        under, side, top_ = vec(1.05, 0.17, 0.018) * fire, vec(0.34, 0.045, 0.006) * fire, vec(0.030, 0.008, 0.004) * fire
        skin_ = blend(vec(0.0045, 0.0042, 0.0042), vec(0.062, 0.055, 0.050), ash)
        light = lambda c: c / plain * 2.0
        k.glow.brush = vec(1, 1, 1)
        for i, (c0, c1) in enumerate(((under, side + skin_ * 0.35), (side + skin_ * 0.35, top_ + skin_))):
            for e in range(sides):
                o = (e + 1) % sides
                own = q.uniform(0.55, 1.35)
                way = (rows[i][e] + rows[i][o] + rows[i + 1][e] + rows[i + 1][o]) / 4 - g.o
                k.glow.face([rows[i][e], rows[i][o], rows[i + 1][o], rows[i + 1][e]], way, [(0, 0)] * 4, tones=[light(c0 * own), light(c0 * own), light(c1 * own), light(c1 * own)])
        k.glow.face(rows[2], g.y if g.y @ UP > 0 else UP, [(0, 0)] * sides, tones=[light((top_ + skin_) * q.uniform(0.8, 1.5))] * sides)


def horn_lantern(r, w, x, y, out=0.26):
    """Horn bent round in a frame of tin, on an iron arm. By day it is dull and yellow, and at dusk it has a flame in it."""
    k = r.k
    k.beam(w.at(x, y, 0.0), w.at(x, y, out + 0.05), 0.020, 0.020, IRON, m=k.iron, chip=0)
    k.beam(w.at(x, y - 0.20, 0.0), w.at(x, y - 0.01, out * 0.75), 0.014, 0.014, IRON, m=k.iron, chip=0, ends=False)
    f = w.on(x, y - 0.44, out, turn=14)
    n, rr, high = 12, 0.080, 0.200
    k.tint(k.black, FE * 1.8, 0.05)
    k.lathe(k.black, f, [(0.0, -0.022), (rr * 1.15, -0.022), (rr * 1.18, -0.010), (rr * 1.12, 0.004), (0.0, 0.004)], n)
    k.lathe(k.black, f, [(rr * 1.02, high - 0.012), (rr * 1.10, high - 0.012), (rr * 1.12, high + 0.004), (rr * 0.98, high + 0.030), (rr * 0.60, high + 0.105), (rr * 0.30, high + 0.135), (0, high + 0.142)], n)
    # The smoke goes out by holes that were punched in its hood from within.
    k.tint(k.clay, SOOT * 0.25, 0.0)
    for j in range(8):
        for y, s in ((high + 0.050, 0.885), (high + 0.085, 0.705)):
            t = 2 * pi * (j + 0.5 * (y > high + 0.06)) / 8
            g = f.at((s * rr + 0.0012) * cos(t), y, (s * rr + 0.0012) * sin(t))
            o, e = f.way(-sin(t), 0, cos(t)), unit(f.way(-0.45 * cos(t), 1, -0.45 * sin(t)))
            k.clay.face([g + o * 0.005 * cos(i) + e * 0.007 * sin(i) for i in round_about(6)], f.way(cos(t), 0.4, sin(t)), [(0, 0)] * 6)
    ring = [f.at(0.022 * cos(t), high + 0.145 + 0.022 * sin(t), 0) for t in round_about(10)]
    for a, b in zip(ring, ring[1:] + ring[:1]):
        k.pole(a, b, 0.0035, IRON, k.iron, 4, 1.0, ends=False)
    k.pole(f.at(0, high + 0.160, 0), w.at(x, y, out), 0.003, IRON, k.iron, 4, 1.0, ends=False)
    lit = r.evening.batches["flame"]
    for j in range(n):
        t0, t1 = 2 * pi * j / n, 2 * pi * (j + 1) / n
        a, b = (rr * cos(t0), rr * sin(t0)), (rr * cos(t1), rr * sin(t1))
        if j % 3 == 0:
            k.beam(f.at(a[0], 0, a[1]), f.at(a[0], high, a[1]), 0.014, 0.012, FE * 1.8, up=f.way(a[0], 0, a[1]), m=k.black, chip=0.001)
        way = f.way(a[0] + b[0], 0, a[1] + b[1])
        rows = (0.0, 0.26, 0.42, 0.68, 1.0)
        k.tint(k.wax, vec(0.36, 0.25, 0.10) * k.r.uniform(0.8, 1.1), 0.0)
        glows = tuple(e * k.r.uniform(0.75, 1.15) for e in (0.16, 1.15, 0.85, 0.26, 0.05))
        lit.brush = vec(1, 1, 1)
        for y0, y1, g0, g1 in zip(rows, rows[1:], glows, glows[1:]):
            p = [f.at(a[0], high * y0, a[1]), f.at(b[0], high * y0, b[1]), f.at(b[0], high * y1, b[1]), f.at(a[0], high * y1, a[1])]
            k.wax.face(p, way, [(0, 0)] * 4, tones=[0.9, 0.9, 1.0, 1.0] if y0 < 0.5 else [1.0, 1.0, 0.45, 0.45])
            mid = [(p[0] + p[1]) / 2, (p[2] + p[3]) / 2]
            warm = vec(1.00, 0.43, 0.095)
            for left, right, s0, s1 in ((p[0], mid[0], 0.30, 1.0), (mid[0], p[1], 1.0, 0.30)):
                top0, top1 = (p[3], mid[1]) if s0 < s1 else (mid[1], p[2])
                lit.face([e + way * 0.02 for e in (left, right, top1, top0)], way, [(0, 0)] * 4, tones=[warm * g0 * s0, warm * g0 * s1, warm * g1 * s1, warm * g1 * s0])
    r.evening.light(f.at(0, 0.09, 0), 0.05, LUMENS["wall"], True)


def brazier(r, f):
    """A basket of iron on three feet, with charcoal in it that glows as long as the house is open. It stands in a tray of sand, for the boards
    round it have been alight."""
    k, q = r.k, r.r
    n = 20
    # Flags from some older floor on a bed of clay, in a frame of charred oak: the boards about it have been alight.
    k.tint(k.clay, vec(0.050, 0.040, 0.030), 0.0)
    k.clay.face([f.at(x, 0.022, z) for x, z in ((-0.46, -0.45), (0.46, -0.45), (0.46, 0.45), (-0.46, 0.45))], f.y, [(0, 0)] * 4)
    for a, b in (((-0.49, -0.455), (0.49, -0.455)), ((0.49, 0.455), (-0.49, 0.455)), ((-0.465, 0.43), (-0.465, -0.43)), ((0.465, -0.43), (0.465, 0.43))):
        k.beam(f.at(a[0], 0.026, a[1]), f.at(b[0], 0.026, b[1]), 0.050, 0.052, vec(0.040, 0.028, 0.020), m=k.gawood, chip=0.010, cut=0.18)
    ash = lambda x, z: (0.45 + 1.5 * np.exp(-((hypot(x, z) / 0.24) ** 2)) + 0.5 * wave(x * 7, z * 7, 43)) * (1 - 0.3 * smooth((hypot(x, z) - 0.34) / 0.15))
    for z0, z1, xs in ((-0.425, -0.13, (-0.435, -0.06, 0.435)), (-0.13, 0.15, (-0.435, -0.20, 0.21, 0.435)), (0.15, 0.425, (-0.435, 0.07, 0.435))):
        for x0, x1 in zip(xs, xs[1:]):
            y, e = q.uniform(0.040, 0.050), 0.005
            lean = q.normal(0, 0.012, 2)
            c = [[vec(x0 + e + q.uniform(0, 0.007), z0 + e + q.uniform(0, 0.007)), vec(x1 - e - q.uniform(0, 0.007), z0 + e + q.uniform(0, 0.007))], [vec(x0 + e + q.uniform(0, 0.007), z1 - e - q.uniform(0, 0.007)), vec(x1 - e - q.uniform(0, 0.007), z1 - e - q.uniform(0, 0.007))]]
            at = lambda s, t, d=0.0: (c[0][0] * (1 - s) + c[0][1] * s) * (1 - t) + (c[1][0] * (1 - s) + c[1][1] * s) * t
            k.tint(k.black, vec(0.100, 0.076, 0.057) * q.uniform(0.75, 1.25), 0.03)
            spot = lambda p: f.at(p[0], y + lean @ (p - at(0.5, 0.5)), p[1])
            for i in range(3):
                for j in range(2):
                    four = [at(a * 0.94 + 0.03, b * 0.94 + 0.03) for a, b in ((i / 3, j / 2), ((i + 1) / 3, j / 2), ((i + 1) / 3, (j + 1) / 2), (i / 3, (j + 1) / 2))]
                    k.black.face([spot(p) for p in four], f.y, [tuple(p * 0.36 + 0.18) for p in four], tones=[ash(*p) for p in four])
            for (a, b), (d, g) in zip(((0, 0), (1, 0), (1, 1), (0, 1)), ((1, 0), (1, 1), (0, 1), (0, 0))):
                p0, p1, t0, t1 = at(a, b), at(d, g), at(a * 0.94 + 0.03, b * 0.94 + 0.03), at(d * 0.94 + 0.03, g * 0.94 + 0.03)
                m_ = (p0 + p1) / 2 - at(0.5, 0.5)
                k.black.face([f.at(p0[0], 0.020, p0[1]), f.at(p1[0], 0.020, p1[1]), spot(t1), spot(t0)], f.way(m_[0], 0.05, m_[1]), [tuple(p * 0.36 + 0.18) for p in (p0, p1, t1, t0)], tones=[0.35, 0.35, 0.95, 0.95])
    for _ in range(17):
        # What has fallen through the bars.
        t, s = q.uniform(0, 2 * pi), 0.42 * q.random() ** 0.7
        size = q.uniform(0.004, 0.011)
        k.tint(k.clay, blend(vec(0.010, 0.009, 0.009), vec(0.085, 0.078, 0.070), q.random() ** 2), 0.1)
        k.lathe(k.clay, f.on(s * cos(t), 0.050, s * sin(t), turn=q.uniform(0, 90), pitch=q.uniform(-25, 25)), [(size, 0), (size * 0.8, size * 0.8), (0, size)], 4)
    for j in range(3):
        a = 2 * pi * j / 3 + 0.5
        tube(k, k.black, [f.at(0.335 * cos(a), 0.035, 0.335 * sin(a)), f.at(0.27 * cos(a), 0.18, 0.27 * sin(a)), f.at(0.232 * cos(a), 0.36, 0.232 * sin(a)), f.at(0.262 * cos(a), 0.56, 0.262 * sin(a)), f.at(0.30 * cos(a), 0.635, 0.30 * sin(a))], [0.012, 0.012, 0.012, 0.011, 0.008], FE, 6)
        # Each foot ends in a curl.
        disc(k, k.black, f.on(0.345 * cos(a), 0.046, 0.345 * sin(a), pitch=90, turn=-np.degrees(a)), 0.018, 0.006, 0.012, FE, 9)
    k.tint(k.black, FE * 1.2, 0.05)
    k.lathe(k.black, f, [(0.10, 0.305), (0.19, 0.325), (0.238, 0.385), (0.252, 0.455), (0.262, 0.46), (0.258, 0.475)], n)
    k.black.brush = vec(0.017, 0.010, 0.007)
    k.lathe(k.black, f, [(0.258, 0.475), (0.244, 0.47), (0.226, 0.39), (0.17, 0.345), (0.0, 0.335)], n)
    # A plate under it for the ash. Each of its faces goes from the middle to the rim, where one sees it, so that none is taken out as
    # hidden when the light is made: then the coals would shine through on the flags.
    for a, b in zip(round_about(20), [*round_about(20)[1:], round_about(20)[0]]):
        k.tint(k.black, FE * 0.9, 0.1)
        k.black.face([f.at(0, 0.285, 0), f.at(0.262 * cos(a), 0.296, 0.262 * sin(a)), f.at(0.262 * cos(b), 0.296, 0.262 * sin(b))], f.y, [(0, 0), (0.28, 0), (0.28, 0.09)], tones=[0.3, 1.2, 1.2])
        k.black.face([f.at(0.262 * cos(a), 0.296, 0.262 * sin(a)), f.at(0.262 * cos(b), 0.296, 0.262 * sin(b)), f.at(0.263 * cos(b), 0.278, 0.263 * sin(b)), f.at(0.263 * cos(a), 0.278, 0.263 * sin(a))], f.way(cos(a) + cos(b), 0, sin(a) + sin(b)), [(0, 0), (0.09, 0), (0.09, 0.02), (0, 0.02)])
    for y, s in ((0.515, 0.258), (0.575, 0.272)):
        ring = [f.at(s * cos(t), y, s * sin(t)) for t in round_about(18)]
        for a, b in zip(ring, ring[1:] + ring[:1]):
            k.pole(a, b, 0.0065, FE, k.black, 5, 1.0, ends=False)
    for j in range(15):
        a = 2 * pi * (j + 0.3) / 15
        k.pole(f.at(0.250 * cos(a), 0.46, 0.250 * sin(a)), f.at(0.272 * cos(a), 0.58, 0.272 * sin(a)), 0.005, FE, k.black, 4, 1.0, ends=False)
    embers(k, f.on(0, 0.395, 0), 0.215)
    k.fires.append((f.at(0, 0.445, 0), 0.13, 0.15))
    k.blaze(*k.fires[-1])
    k.light(f.at(0, 0.66, 0), 0.12, LUMENS["coals"], True)
    k.drum(f, 0.40, (0, 0.62), 10)
    # Tongs, and the scuttle with what is to go on it.
    for s in (-1, 1):
        k.pole(f.at(0.304 + 0.022 * s, 0.05, 0.304 - 0.022 * s), f.at(0.150 - 0.016 * s, 0.775, 0.150 + 0.016 * s), 0.006, FE, k.black, 5, 0.9)
    bolt(k, f.on(0.206, 0.512, 0.206), 0.011)


def hanging_cloth(r, w, x, top, wide, tall):
    """The painted cloth, from a pole on two hooks. It is not flat, and its lower edge has curled."""
    k = r.k
    m = k.fortune
    m.brush = vec(0.76, 0.74, 0.72)
    f = w.f
    cols, rows = 22, 16
    deep = lambda s, t: 0.088 + 0.020 * sin(pi * min(1.0, t * 1.1)) + (0.010 + 0.026 * t) * sin(2 * pi * (2.15 * s + 0.16 * t) + 0.6) + 0.012 * t * sin(2 * pi * 4.7 * s + 1.1 + 2 * t) + 0.045 * smooth((t - 0.90) / 0.10) ** 2 * (0.6 + 0.4 * sin(7 * s))
    sag = lambda s, t: 0.032 * sin(pi * ((s * 5) % 1)) * (1 - t) ** 3
    spot = lambda s, t: f.at(x + (s - 0.5) * wide * (1 - 0.02 * sin(pi * t)), top - sag(s, t) - tall * t * (1 + 0.012 * sin(5 * s + 1)), max(deep(s, t), 0.060 + 0.028 * smooth((t - 0.5) / 0.2)))
    g = [[spot(j / cols, i / rows) for j in range(cols + 1)] for i in range(rows + 1)]
    a, b = np.gradient(np.array(g), axis=0), np.gradient(np.array(g), axis=1)
    n = np.cross(a, b)
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    if n.mean((0, 1)) @ f.z < 0:
        n = -n
    for i in range(rows):
        for j in range(cols):
            e = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            m.lay([g[p][q] for p, q in e], f.z, [(q / cols, p / rows) for p, q in e], [n[p, q] for p, q in e], [1 - 0.42 * smooth(1 - p / rows * 3.2) for p, q in e])
            if i == rows - 1:
                m.lay([g[p][q] - n[p, q] * 0.022 for p, q in e], -f.z, [(0.5, 0.3)] * 4, tones=[0.35] * 4)
    for j in range(cols):
        # A frayed hem.
        for _ in range(2):
            s = (j + k.r.random()) / cols
            p = spot(s, 1.0)
            k.tint(k.clay, vec(0.30, 0.22, 0.12), 0.2)
            long = k.r.uniform(0.008, 0.03)
            k.clay.face([p, p + f.x * 0.002, p - UP * long + f.x * k.r.uniform(-0.01, 0.01)], f.z, [(0, 0)] * 3)
    k.pole(f.at(x - wide / 2 - 0.08, top + 0.012, 0.088), f.at(x + wide / 2 + 0.07, top + 0.016, 0.088), 0.014, HONEY_ * 0.5, k.gawood, 8, 0.95)
    for j in range(6):
        e = x - wide / 2 + wide * j / 5 * 0.98 + 0.01 * wide
        k.tint(k.clay, vec(0.34, 0.26, 0.15), 0.08)
        g_ = f.on(e, top + 0.012, 0.088, roll=90)
        k.lathe(k.clay, g_, [(0.0175, -0.012), (0.019, 0.0), (0.0175, 0.012)], 8)
    for s in (-1, 1):
        e = x + s * (wide / 2 + 0.035)
        k.beam(f.at(e, top - 0.004, 0.0), f.at(e, top - 0.004, 0.104), 0.012, 0.010, IRON, m=k.iron, chip=0)
        k.beam(f.at(e, top - 0.008, 0.106), f.at(e, top + 0.030, 0.106), 0.012, 0.008, IRON, up=f.x, m=k.iron, chip=0)


# ------------------------------------------------------------------------------------------------- Ede, and what she keeps
@of(SILVER)
def high_chair(r, f):
    """It came out of a church that fell down: a seat so high that she sees over the heads of all who stand. X goes to her left."""
    k = r.k
    w = k.gawood
    oak = vec(0.095, 0.048, 0.024)
    seat, a, b = 0.72, 0.64, 0.50
    for x in (-a / 2, a / 2):
        k.beam(f.at(x, 0, -b / 2), f.at(x, 1.50, -b / 2 - 0.05), 0.085, 0.080, oak, up=f.z, m=w, chip=0.009, cut=0.5)
        k.beam(f.at(x, 0, b / 2), f.at(x, 0.99, b / 2), 0.085, 0.080, oak, up=f.z, m=w, chip=0.009, cut=0.5)
        # Arms, bright where her hands lie, and a knob on each.
        plank(k, f.on(x, 0, 0, turn=90), (-b / 2 - 0.06, b / 2 + 0.02), (-0.055, 0.055), 1.020, 0.040, HONEY_ * 0.75, lambda u, z: 0.8 + 0.8 * smooth(1 - (u + b / 2) / 0.3))
        k.tint(w, HONEY_ * 1.2, 0.05)
        k.lathe(w, f.on(x, 1.50, -b / 2 - 0.05), [(0.030, 0), (0.018, 0.015), (0.036, 0.045), (0.034, 0.075), (0.0, 0.098)], 10)
        for y in (0.16, seat - 0.05):
            k.beam(f.at(x, y, -b / 2), f.at(x, y, b / 2), 0.035, 0.06, oak * 0.9, m=w, chip=0.006)
        k.plain(w, f, (x - 0.012, x + 0.012), (seat, 0.985), (-b / 2 + 0.02, b / 2 - 0.02), oak * 0.8)
        # Boards below the seat too, one of them from a green door.
        for j in range(3):
            z0, z1 = -b / 2 + 0.04 + (b - 0.08) * j / 3, -b / 2 + 0.04 + (b - 0.08) * (j + 1) / 3
            k.plain(w, f, (x - 0.010, x + 0.010), (0.19, seat - 0.085), (z0 + 0.002, z1 - 0.002), DEEP * 1.1 if (j == 1) == (x > 0) else oak * k.r.uniform(0.9, 1.4))
    for c, d, own in ((-0.278, -0.086, 1.15), (-0.083, 0.102, 0.85), (0.105, 0.278, 1.0)):
        k.beam(f.at((c + d) / 2, 0.19, b / 2 - 0.036), f.at((c + d) / 2, seat - 0.032, b / 2 - 0.036), d - c, 0.018, oak * own, up=f.z, m=w, chip=0.003, cut=0.14, ends=False)
    for y, z in ((seat - 0.05, -b / 2), (seat - 0.05, b / 2), (0.16, -b / 2)):
        # It ends where the posts begin, for a corner that lies within one has no light.
        k.beam(f.at(-a / 2 + 0.043, y, z), f.at(a / 2 - 0.043, y, z), 0.035, 0.07, oak * 0.9, m=w, chip=0.006, cut=0.15, ends=False)
    plank(k, f, (-a / 2 - 0.02, a / 2 + 0.02), (-b / 2 - 0.02, b / 2 + 0.045), seat, 0.030, HONEY_ * 0.8)
    # Where she has her feet: two boards, hollow in the middle.
    plank(k, f, (-a / 2 - 0.03, a / 2 + 0.03), (b / 2 - 0.01, b / 2 + 0.20), 0.30, 0.035, HONEY_ * 0.75, lambda x, z: 0.75 + 0.9 * np.exp(-((abs(x) - 0.11) / 0.09) ** 2))
    for s in (-1, 1):
        k.beam(f.at(s * (a / 2 - 0.02), 0.0, b / 2 + 0.17), f.at(s * (a / 2 - 0.02), 0.27, b / 2 + 0.14), 0.045, 0.045, oak, up=f.z, m=w, chip=0.006)
    # Its back: three long boards with a pointed arch and a five of holes, as on a die.
    g = f.on(0, 0, -b / 2 - 0.02, pitch=-3)
    for c, d, own in ((-0.290, -0.112, 1.05), (-0.109, 0.090, 0.82), (0.093, 0.290, 1.22)):
        k.beam(g.at((c + d) / 2, seat, 0), g.at((c + d) / 2, 1.37, 0), d - c, 0.024, oak * own, up=f.z, m=w, chip=0.003, cut=0.12, ends=False)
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
    cushion(k, f.on(0, seat, -0.02), 0.47, 0.40, 0.055, vec(0.105, 0.030, 0.024), stripes=vec(0.125, 0.090, 0.045), dent=0.62)
    # A fleece over it, which hangs down before the seat.
    pelt(k, f.on(0.02, seat + 0.050, 0.055), 0.60, 0.72, 0.20, vec(0.165, 0.138, 0.098), 0.012, (11, 11))
    cushion(k, f.on(-0.10, seat + 0.215, -b / 2 + 0.115, pitch=70, roll=13), 0.36, 0.27, 0.075, vec(0.062, 0.052, 0.034), k.weave, dent=0.75)
    # A strap where a post was split, a cord round the other, and a fleece over the arm.
    for y in (0.56, 0.64):
        k.plain(k.black, f, (a / 2 - 0.046, a / 2 + 0.046), (y - 0.014, y + 0.014), (b / 2 - 0.044, b / 2 + 0.044), FE * 0.55)
    k.tint(k.rope_batch, HEMP * 0.24, 0.1)
    k.lathe(k.rope_batch, f.on(-a / 2, 0.50, b / 2), [(0.0545 + 0.0065 * (j % 2), 0.0065 * j) for j in range(19)], 9)
    rag(k, f.on(a / 2 + 0.055, 1.022, -0.02, turn=90), vec(0.30, 0.25, 0.175), 0.34, 0.46, 0.34, m=k.fleece)
    # A bracket under her left arm for her mug, a cup for dice, the cudgel that she has never used, and a tally with the knife in it.
    g = f.on(a / 2 + 0.145, 0.90, b / 2 - 0.10)
    plank(k, g, (-0.10, 0.085), (-0.09, 0.09), 0.0, 0.022, GREY * 0.6)
    k.beam(g.at(-0.095, -0.13, 0), g.at(0.05, -0.022, 0), 0.026, 0.026, oak, up=f.z, m=w, chip=0.003)
    tankard(k, g.on(0.005, 0.0, 0.005, turn=35), 0.043, 0.12, RED_ELM * 0.6, 0.6, lid=True)
    cup(k, f.on(-a / 2, 1.0415, b / 2 - 0.13), 0.034, 0.085, vec(0.050, 0.028, 0.017))
    top, foot = f.at(-a / 2 - 0.075, 0.96, b / 2 - 0.03), f.at(-a / 2 - 0.13, 0.0, b / 2 + 0.07)
    tube(k, w, [foot, foot + (top - foot) * 0.14, foot + (top - foot) * 0.5, foot + (top - foot) * 0.94, top], [0.027, 0.031, 0.023, 0.014, 0.017], DARK * 1.5, 8)
    # An iron arm on the post by her right shoulder, for she wants to see whose hand it was.
    e = f.on(-a / 2 - 0.13, 1.36, -b / 2 + 0.02)
    k.pole(f.at(-a / 2 - 0.03, 1.27, -b / 2 - 0.03), e.at(0, -0.005, 0), 0.007, FE, k.black, 6, 1.0)
    dish(k, e, 0.050, FE)
    lit_candle(r, e.on(0, 0.005, 0), LUMENS["ede"], 0.085, 0.015)
    k.solid(f, (-a / 2 - 0.04, a / 2 + 0.04), (-b / 2 - 0.08, b / 2 + 0.2), (0, 1.5))


@of(GREYED)
def strongbox(r, f):
    """Oak as thick as a hand with iron all over it, two locks, and a chain to the post of the house. X is its length, and it opens to Z."""
    k = r.k
    a, b, h = 0.76, 0.43, 0.48
    for z in (0.06, b - 0.06):
        k.beam(f.at(0.03, 0.045, z), f.at(a - 0.03, 0.045, z), 0.08, 0.09, DARK, m=k.gawood, chip=0.01)
    o = f.on(0, 0.09, 0)
    for j in range(3):
        k.plain(k.gawood, o, (0, a), (h * 0.7 * j / 3 + 0.001, h * 0.7 * (j + 1) / 3 - 0.001), (0, b), TARRED * 1.1 * k.r.uniform(0.85, 1.2), skip="ud", grain=0)
    low, over = h * 0.7 + 0.004, h * 0.7 + 0.062
    arch = [(-0.010, low), (-0.010, over), (b / 3, over + 0.004), (b * 2 / 3, over + 0.003), (b + 0.010, over), (b + 0.010, low)]
    for j, ((z0, y0), (z1, y1)) in enumerate(zip(arch, arch[1:])):
        k.tint(k.gawood, TARRED * 1.5, 0.12)
        way = f.way(0, z1 - z0, -(y1 - y0))
        k.gawood.face([o.at(-0.005, y0, z0), o.at(a + 0.005, y0, z0), o.at(a + 0.005, y1, z1), o.at(-0.005, y1, z1)], way, [(0, 0), (0, -a), (0.07, -a), (0.07, 0)])
    for x, s in ((-0.005, -1), (a + 0.005, 1)):
        k.tint(k.gawood, TARRED * 1.2, 0.05)
        k.gawood.face([o.at(x, y, z) for z, y in arch], f.x * s, [(y, z) for z, y in arch])
    for x in (0.045, 0.17, a / 2, a - 0.17, a - 0.045):
        k.plain(k.black, o, (x - 0.021, x + 0.021), (0.0, h * 0.7), (b, b + 0.005), FE * 0.8, skip="bd")
        k.plain(k.black, o, (x - 0.021, x + 0.021), (0.0, h * 0.7), (-0.005, 0), FE * 1.25, skip="fd")
        for (z0, y0), (z1, y1) in zip(arch, arch[1:]):
            k.tint(k.black, FE * 0.8, 0.05)
            way = unit(vec(0, z1 - z0, -(y1 - y0))) * 0.005
            k.black.face([o.at(x - 0.021, y0 + way[1], z0 + way[2]), o.at(x + 0.021, y0 + way[1], z0 + way[2]), o.at(x + 0.021, y1 + way[1], z1 + way[2]), o.at(x - 0.021, y1 + way[1], z1 + way[2])], f.way(*way), [(0, 0), (0.04, 0), (0.04, 0.07), (0, 0.07)])
        for y in (0.04, 0.14, 0.235):
            bolt(k, o.on(x, y, b + 0.005, pitch=90), 0.0085)
        for (z0, y0), (z1, y1) in list(zip(arch, arch[1:]))[1:4]:
            bolt(k, o.on(x, (y0 + y1) / 2 + 0.005, (z0 + z1) / 2 + 0.002), 0.0085)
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
        skin(k.black, [[g.at(1.4 * p * s, 1.4 * q_ * s, 1.2 * z) for p, q_ in shape] for z, s in ((-0.012, 0.9), (-0.006, 1.0), (0.006, 1.0), (0.012, 0.88))])
        tube(k, k.black, [g.at(0.024 * cos(t), 0.034 + 0.034 * sin(t), 0) for t in np.linspace(0, pi, 7)], 0.0045, FE * 1.8, 5)
        k.tint(k.clay, SOOT * 0.2, 0)
        k.clay.face([g.at(1.4 * p, 1.4 * q_, 0.0150) for p, q_ in ((-0.003, -0.018), (0.003, -0.018), (0.002, 0.002), (-0.002, 0.002))], f.z, [(0, 0)] * 4)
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
        ring = [mid + way * h * c + x * w * s for c, s in ((1, 0), (0.55, 1), (-0.55, 1), (-1, 0), (-0.55, -1), (0.55, -1))]
        for c, d in zip(ring, ring[1:] + ring[:1]):
            k.pole(c, d, thick, base, k.black, 3, 1.0, ends=False)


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
            k.pole(top, g.at(0.036 * cos(t), 0.010, 0.036 * sin(t)), 0.0015, HEMP * 0.8, k.rope_batch, 3, 1.0, ends=False)
        k.tint(k.pewter, BRASS, 0.05)
        k.lathe(k.pewter, g, [(0.010, -0.004), (0.030, 0.001), (0.039, 0.011), (0.036, 0.011), (0.028, 0.004), (0, 0.0)], 11)
    die(k, f.on(-0.113, 0.076 - tip, 0, turn=30), 0.015, 4)


@of(PINE)
def fiddle(r, f):
    """A gittern of five strings that has two. It hangs by its neck, along Y, with its belly to Z."""
    k = r.k
    half = lambda t: 0.094 * max(0.0, 1 - ((0.36 - t) / 0.36) ** 2) ** 0.5 if t < 0.36 else 0.020 + 0.074 * (0.5 + 0.5 * cos(pi * (t - 0.36) / 0.64))
    ts = [0.0, 0.02, 0.06, 0.13, 0.22, 0.32, 0.41, 0.5, 0.59, 0.68, 0.78, 0.87, 0.94, 0.98, 1.0]
    long = 0.36
    edge = [(half(t), -long * (1 - t)) for t in ts]
    ring = edge + [(-x, y) for x, y in edge[-2:0:-1]]
    m = k.gawood
    for z, s, tone in ((0.046, 1, vec(0.150, 0.066, 0.028)), (0.0, -1, HONEY_ * 0.7)):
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
    # The rose: a ring of bone about a hole with a star in it.
    for z, rr, c in ((0.0468, 0.032, vec(0.20, 0.155, 0.095)), (0.0474, 0.027, vec(0.040, 0.020, 0.010)), (0.0480, 0.023, SOOT * 0.3)):
        k.tint(k.clay, c, 0.02)
        k.clay.face([f.at(rr * cos(t), -0.150 + rr * sin(t), z) for t in round_about(14)], f.z, [(0, 0)] * 14)
    for j in range(3):
        t = pi * j / 3
        k.pole(f.at(0.023 * cos(t), -0.150 + 0.023 * sin(t), 0.0475), f.at(-0.023 * cos(t), -0.150 - 0.023 * sin(t), 0.0475), 0.0018, vec(0.110, 0.050, 0.022), m, 4, 1.0, ends=False)
    k.plain(m, f, (-0.034, 0.034), (-0.262, -0.254), (0.046, 0.058), vec(0.050, 0.028, 0.016))
    for x in (-0.012, 0.004):
        k.pole(f.at(x, -0.262, 0.050), f.at(x, -0.255, 0.0585), 0.0008, TALLOW * 0.8, k.wax, 3, 1.0, ends=False)
        k.pole(f.at(x, -0.255, 0.0585), f.at(x, 0.19, 0.050), 0.0008, TALLOW * 0.8, k.wax, 3, 1.0, ends=False)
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
        # It is brown where the stick falls, and dark along the hoop where hands hold it.
        k.tint(k.food, vec(1, 1, 1), 0.03)
        at = lambda a, t: f.at(rr * a * cos(t), y + s * 0.006, rr * a * sin(t))
        skin_ = lambda a, t: blend(blend(vec(0.215, 0.165, 0.100), vec(0.115, 0.075, 0.042), smooth(1.4 - a / 0.30)), vec(0.120, 0.080, 0.046), smooth((a - 0.70) / 0.28)) * (1 + 0.35 * wave(3 * a * cos(t), 3 * a * sin(t), 23))
        for a, b in zip((0.0, 0.24, 0.55, 0.80), (0.24, 0.55, 0.80, 0.975)):
            for t0, t1 in zip(round_about(16), [*round_about(16)[1:], 2 * pi]):
                four = [(a, t0), (b, t0), (b, t1), (a, t1)][1 if a == 0 else 0:]
                four = [(0.0, t0), (b, t0), (b, t1)] if a == 0 else four
                k.food.face([at(*e) for e in four], f.y * s, [(0.12 * c * cos(t), 0.12 * c * sin(t)) for c, t in four], tones=[skin_(*e) for e in four])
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


@of(PINE)
def score_board(r, w, x, y):
    """The scores of the long board, in chalk on two planks that were the side of a cart: strokes in fives under marks for those who
    play. No word and no number. Older scores have been wiped off with a sleeve, and are still there."""
    k, q = r.k, r.r
    wide, high = 0.84, 0.47
    f = w.f.on(x, y, 0.030, roll=-1.5)
    for (y0, y1), (x0, x1), base in (((0.0, 0.232), (-wide / 2, wide / 2), vec(0.040, 0.036, 0.032)), ((0.2325, high), (-wide / 2 + 0.03, wide / 2 + 0.05), vec(0.034, 0.031, 0.028))):
        # The chalk that was wiped off is in the picture of the slate. Round its edge the wood is wood.
        k.plain(k.gawood, f, (x0, x1), (y0, y1), (-0.012, 0.014), base * 1.5, skip="b", grain=0)
        k.tint(k.slate, base, 0.03)
        cols = np.linspace(x0 + 0.012, x1 - 0.012, 5)
        for a, b in zip(cols, cols[1:]):
            k.slate.face([f.at(u, v, 0.0146) for u, v in ((a, y0 + 0.008), (b, y0 + 0.008), (b, y1 - 0.008), (a, y1 - 0.008))], f.z, [(u + 0.5, -v) for u, v in ((a, y0), (b, y0), (b, y1), (a, y1))], tones=[q.uniform(0.8, 1.15) for _ in range(4)])
    for s in (-0.30, 0.31):
        k.plain(k.gawood, f, (s - 0.022, s + 0.022), (-0.03, high + 0.04), (-0.030, -0.010), HONEY_ * 0.5, skip="b")
        for v in (0.06, 0.17, 0.30, 0.42):
            bolt(k, f.on(s + q.normal(0, 0.006), v, 0.0150, pitch=90), 0.006)
    g = f.on(0, 0, 0.0152, pitch=90)
    def chalk(x0, z0, x1, z1, thick=0.0075, tone=0.5):
        """One stroke, thicker where the hand began, and with its grain showing."""
        d = vec(x1 - x0, z1 - z0)
        o = vec(-d[1], d[0]) / np.linalg.norm(d)
        k.clay.brush = CHALK * tone * q.uniform(0.20, 0.62)
        a, b = vec(x0, z0), vec(x1, z1)
        mid = (a + b) / 2 + o * q.normal(0, 0.0015)
        for p0, p1, t0, t1, c0, c1 in ((a, mid, thick * 0.55, thick * 0.5, 1.0, 0.8), (mid, b, thick * 0.5, thick * 0.28, 0.8, 0.5)):
            k.clay.face([g.at(e[0], 0, e[1]) for e in (p0 - o * t0, p0 + o * t0, p1 + o * t1, p1 - o * t1)], g.y, [(0, 0)] * 4, tones=[c0, c0, c1, c1])
    signs = [[(-0.002, 0.034, 0.052, 0.034), (-0.002, 0.034, 0.010, 0.050), (0.010, 0.050, 0.042, 0.050), (0.042, 0.050, 0.052, 0.034), (0.023, 0.034, 0.023, -0.006), (0.024, -0.004, 0.046, 0.026), (0.046, 0.026, 0.024, 0.028),
              (-0.004, 0.060, 0.008, 0.058), (0.018, 0.060, 0.030, 0.058), (0.040, 0.060, 0.054, 0.058)],  # a boat
             [(-0.008, 0.028, 0.012, 0.010), (0.012, 0.010, 0.036, 0.022), (0.036, 0.022, 0.058, 0.042), (-0.008, 0.028, 0.012, 0.046), (0.012, 0.046, 0.036, 0.034), (0.036, 0.034, 0.058, 0.014), (0.058, 0.014, 0.057, 0.042)],  # a fish
             [(0.025, 0.054, 0.025, 0.0), (0.025, 0.002, 0.012, 0.016), (0.025, 0.002, 0.038, 0.016), (0.025, 0.013, 0.007, 0.030), (0.025, 0.013, 0.043, 0.030), (0.025, 0.025, 0.002, 0.045), (0.025, 0.025, 0.048, 0.045)],  # a fir
             [(0.025, 0.002, 0.025, 0.052), (0.003, 0.014, 0.047, 0.040), (0.003, 0.040, 0.047, 0.014)]]  # a star
    for n, (sign, count) in enumerate(zip(signs, (13, 8, 17, 4))):
        z = (-high + 0.040, -high + 0.135, -0.205, -0.095)[n]
        left = -wide / 2 + 0.06 + q.uniform(0, 0.02)
        for a, b, c, d in sign:
            chalk(left + a + q.normal(0, 0.003), z + b + q.normal(0, 0.003), left + c + q.normal(0, 0.002), z + d + q.normal(0, 0.002), 0.0065, 0.85)
        u = left + 0.10
        for j in range(count):
            if j % 5 == 4:
                chalk(u - 0.085 + q.normal(0, 0.004), z + 0.045, u - 0.004, z + 0.008, 0.008, 0.5)
                u += 0.022
            else:
                chalk(u + q.normal(0, 0.003), z + q.normal(0, 0.004), u + q.normal(0, 0.004), z + 0.054 + q.normal(0, 0.005), 0.0075, 0.5)
                u += 0.020
    # Its chalk lies on the rail below, with the dust.
    k.pole(w.f.at(x + 0.25, 1.177, 0.045), w.f.at(x + 0.30, 1.177, 0.050), 0.007, CHALK, k.clay, 6, 0.85)
    k.pole(w.f.at(x - 0.12, 1.177, 0.035), w.f.at(x - 0.10, 1.177, 0.048), 0.007, CHALK * 0.9, k.clay, 6, 0.9)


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
    """A cloth over an edge, which is the X of the frame: some of it lies on the board behind, and the rest hangs. It breaks over the edge
    in folds, its corners hang lower than its middle, and its hem has frayed."""
    m = m or k.weave
    k.tint(m, base, 0.05)
    q = k.r
    seed = int(q.integers(1 << 20))
    fold = furrows(q, 5, 0.035, 0.085)
    cols, back, front = 20, 4, 9
    g, tone = [], []
    for i in range(back + front + 1):
        s = -(long - over) * (1 - i / back) if i < back else over * (i - back) / front
        g.append([])
        tone.append([])
        for j in range(cols + 1):
            e = j / cols
            t = e - 0.5
            up = fold(e, 0.25 + 0.7 * max(0.0, s) / over)
            corner = (2 * abs(t)) ** 3
            x = wide * t * (1 - 0.16 * smooth(s / 0.12)) + 0.018 * wave(s * 5, t * 3, seed)
            if s <= 0:
                p = (x, 0.006 + 0.016 * up * smooth(1 + s / 0.1) + 0.010 * max(0.0, wave(s * 9, t * 9, seed + 1)), s)
            else:
                down = s * (1 + 0.16 * corner * np.sign(t) + 0.05 * wave(t * 5, 1, seed + 3))
                p = (x, 0.008 + 0.014 * up * (1 - smooth(s / 0.05)) - down, 0.008 + 0.034 * up * smooth(s / 0.07) + 0.006 * wave(s * 12, t * 8, seed + 4))
            g[-1].append(f.at(*p))
            tone[-1].append((0.62 + 0.5 * min(1.1, up)) * (1 - 0.3 * smooth(wave(t * 6, s * 7, seed + 5) * 1.8 - 0.1)))
    sheet(m, g, f.y + f.z, tone)
    for j in range(26):
        e = q.uniform(0, cols - 0.01)
        a, b = g[-1][int(e)], g[-1][int(e) + 1]
        p = a + (b - a) * (e % 1)
        d = f.x * 0.0012
        o = p - f.y * q.uniform(0.006, 0.020) + f.x * q.normal(0, 0.004)
        k.straw.brush = np.asarray(base) * q.uniform(0.6, 1.1)
        k.straw.face([p - d, p + d, o + d * 0.4, o - d * 0.4], f.z, [(0, 0)] * 4)


def standing_cask(r, f):
    """By the post a small cask on end, for those who have no seat: mugs, nuts in a bowl, a candle stuck in its own tallow."""
    k, q = r.k, r.r
    cask(k, f, 0.215, 0.70, GREY * 0.5, 16, belly=0.11, sunk=0.0)
    y = 0.702
    tankard(k, f.on(-0.07, y, 0.08, turn=200), 0.044, 0.125, HONEY_ * 0.8, 0.6)
    beaker(k, f.on(0.10, y, 0.07, turn=-40), base=vec(0.24, 0.17, 0.095), full=0.0)
    dish(k, f.on(-0.03, y, -0.10), 0.062, vec(0.15, 0.08, 0.04))
    for _ in range(8):
        nut(k, f.on(-0.03 + q.normal(0, 0.02), y, -0.10 + q.normal(0, 0.02), q.uniform(0, 360)).on(0, 0.012, 0))
    k.tint(k.wax, vec(0.64, 0.54, 0.34), 0.05)
    k.lathe(k.wax, f.on(0.105, y, -0.07), [(0.036, 0), (0.030, 0.004), (0.018, 0.010), (0.0, 0.012)], 9)
    lit_candle(r, f.on(0.105, y + 0.006, -0.07), LUMENS["post"], 0.055, 0.016)
    k.drum(f, 0.23, (0, 0.72), 10)


def dropped(r):
    """What lies on the floor just now, and nobody has missed yet."""
    k, q = r.k, r.r
    tankard(k, place(5.50, 0.046, 14.62, 30).on(pitch=90), 0.045, 0.13, HONEY_ * 0.7, 0.0)
    # A jug that did not survive the evening, swept as far as the wall.
    for _ in range(9):
        a = q.uniform(0, 2 * pi)
        g = place(7.72 + q.normal(0, 0.07), 0.004, 10.22 + q.normal(0, 0.05), np.degrees(a)).on(pitch=q.uniform(-22, 22), roll=q.uniform(-16, 16))
        k.tint(k.glaze, vec(0.055, 0.085, 0.035) if q.random() < 0.6 else CLAY * 0.9, 0.1)
        s = q.uniform(0.02, 0.05)
        ring = [g.at(s * c * cos(t), 0.004 + 0.006 * cos(t), s * c * sin(t)) for t, c in zip(round_about(5), q.uniform(0.5, 1.2, 5))]
        k.glaze.face(ring, g.y, [(0.05 * cos(t), 0.05 * sin(t)) for t in round_about(5)])
    # A sack of charcoal against the back of the settle, and the mat of rushes inside the door.
    sack(k, place(3.52, 0, 11.60, 12))
    m = place(8.28, 0.003, 10.62, 3)
    k.tint(k.plait, vec(0.155, 0.105, 0.050), 0.05)
    n, turns = 22, 7
    for j in range(turns):
        for i in range(n):
            t0, t1 = 2 * pi * i / n, 2 * pi * (i + 1) / n
            worn = wave(2.2 * cos(t0) * j / turns, 2.2 * sin(t0) * j / turns, 47)
            if j == turns - 1 and worn > 0.30:
                continue
            s0, s1 = j / turns, (j + 1.0) / turns
            p = [(s, t) for s, t in ((s0, t0), (s1, t0), (s1, t1), (s0, t1))]
            k.plait.face([m.at(0.47 * s * cos(t), 0.006 + 0.007 * (s == s0) , 0.34 * s * sin(t)) for s, t in p][1 if j == 0 else 0:], UP, [(t * 0.30 * max(j, 1) / turns, s * 0.25) for s, t in p][1 if j == 0 else 0:], tones=[(0.95 if s == s0 else 0.45) * (0.7 + 0.5 * s + 0.35 * wave(3 * s * cos(t), 3 * s * sin(t), 45)) for s, t in p][1 if j == 0 else 0:])

def left_about(r):
    """Mugs on every ledge, the stubs of candles, a crust, and what they play for."""
    k, q = r.k, r.r
    rail = 1.172
    def on(side, u, out=0.038, turn=None):
        w = r.w[side]
        return w.f.on(w.at(u), rail, out, turn=q.uniform(0, 360) if turn is None else turn)
    beaker(k, on("west", 12.62), 0.036, 0.095, CLAY * 0.9, 0.0)
    beaker(k, on("west", 15.02), 0.037, 0.10, vec(0.24, 0.17, 0.095), 0.3)
    tankard(k, on("west", 14.90), 0.038, 0.11, HONEY_ * 0.9, 0.0)
    beaker(k, on("west", 12.52, 0.034), 0.034, 0.085, vec(0.085, 0.10, 0.05), 0.0)
    beaker(k, on("end", 1.72), 0.036, 0.09, TIN, 0.0, m=k.pewter)
    beaker(k, on("end", 1.60), 0.037, 0.105, vec(0.15, 0.085, 0.04), 0.0)
    tankard(k, on("end", 1.49), 0.038, 0.115, HONEY_ * 0.7, 0.0)
    beaker(k, on("end", 4.45), 0.037, 0.10, CLAY * 1.05, 0.0)
    beaker(k, on("front", 2.90), 0.036, 0.095, vec(0.085, 0.10, 0.05), 0.2)
    tankard(k, on("front", 4.62), 0.038, 0.115, RED_ELM, 0.0)
    for side, u, high in (("west", 12.95, 0.028), ("west", 15.10, 0.018), ("end", 2.05, 0.022), ("front", 5.40, 0.030), ("front", 4.05, 0.016)):
        # A stub in its own tallow, which has run over the edge.
        g = on(side, u, 0.040, 0)
        k.tint(k.wax, vec(0.34, 0.25, 0.125), 0.06)
        k.lathe(k.wax, g, [(0.022, 0.0), (0.019, 0.003), (0.0135, 0.007), (0.0115, high), (0.007, high - 0.003), (0.0, high - 0.005)], 9)
        k.pole(g.at(0, high - 0.006, 0), g.at(0.002, high + 0.005, 0.001), 0.0014, SOOT * 0.5, k.clay, 4, 1.0)
        k.pole(g.at(0.004, 0.003, 0.028), g.at(0.006, -q.uniform(0.008, 0.020), 0.038), 0.0044, vec(0.30, 0.22, 0.11), k.wax, 5, 0.8)
    # On the long board and its bench: what they play for, a crust, a bowl that was licked clean, a pair of dice.
    f = place(BOARD[0], 0.866, BOARD[1])
    for x, z, n, face in ((1.55, 0.12, 5, 0), (1.62, 0.15, 3, 1), (1.20, -0.16, 4, 0), (0.55, 0.17, 2, 0), (0.95, 0.02, 1, 1)):
        pennies(k, f.on(x, 0, z), n, face)
    for x, z, face in ((0.70, -0.08, 0), (0.28, 0.10, 1), (-0.35, -0.14, 0), (-0.50, 0.03, 0), (-1.52, -0.04, 1)):
        penny(k, f.on(x, 0.0, z, turn=q.uniform(0, 90)), 0.0155, face)
    bench_ = place(1.55, 0.451, 16.55)
    dish(k, bench_.on(0.0, 0, 0.0), 0.075, vec(0.16, 0.10, 0.055))
    loaf(k, bench_.on(0.42, 0, 0.03, turn=70))
    tankard(k, place(3.15, 0.451, 16.52, 40), 0.044, 0.13, HONEY_ * 0.8, 0.5)
    # On the bench by the wall.
    beaker(k, place(3.95, 0.456, 10.20, 200), 0.040, 0.10, CLAY * 0.9, 0.4)
    # Under the tap the floor has never been dry: a cloth, and the ring of the bucket where it used to stand.
    c = place(CASKS[0] + 0.42, 0.004, CASKS[1] + 0.42, 20)
    k.tint(k.weave, vec(0.10, 0.082, 0.055), 0.05)
    seed = 871
    g = [[c.at(0.15 * (a + 0.2 * wave(a * 2, b * 2, seed)), 0.006 + 0.022 * max(0.0, wave(a * 3, b * 3, seed + 1)) + 0.010 * max(0.0, wave(a * 7, b * 7, seed + 2)), 0.11 * (b + 0.25 * wave(a * 2, b * 2, seed + 3))) for a in np.linspace(-1, 1, 12)] for b in np.linspace(-1, 1, 10)]
    sheet(k.weave, g, UP, [[0.6 + 0.9 * max(0.0, wave(a * 3, b * 3, seed + 1)) for a in np.linspace(-1, 1, 12)] for b in np.linspace(-1, 1, 10)])


def knife(k, f, long=0.20):
    """An eating knife: a blade that was ground until it is thin, and a grip of horn with two rivets."""
    k.tint(k.pewter, TIN * 0.45, 0.05)
    a = long * 0.56
    k.pewter.face([f.at(x, 0.003, z) for x, z in ((0, -0.006), (a * 0.8, -0.007), (a, 0.004), (a * 0.5, 0.007), (0, 0.007))], f.y, [(0, 0), (0.1, 0), (0.12, 0.01), (0.06, 0.014), (0, 0.014)])
    k.beam(f.at(-long * 0.44, 0.007, 0), f.at(0.004, 0.006, 0), 0.016, 0.011, vec(0.070, 0.045, 0.030), m=k.gawood, chip=0.002)


def shield(k, w, x, y, high=0.80, wide=0.56):
    """The shield of a man-at-arms, in quarters of madder and of ochre that have both gone brown. He said that he would be back for it."""
    half, rows, cols = wide / 2, 10, 5
    side = lambda t: half * (1.0 if t < 0.42 else max(0.0, 1 - ((t - 0.42) / 0.58) ** 2.1) ** 0.62)
    at = lambda s, t, d=0.0: w.at(x + s * side(t) + 0.03 * (0.5 - t), y - high * t + 0.02 * abs(s) * (t < 0.01), 0.030 + 0.030 * t + 0.055 * (1 - (s * side(t) / half) ** 2) + d)
    red, pale, bare = vec(0.120, 0.034, 0.022), vec(0.250, 0.175, 0.075), vec(0.090, 0.066, 0.044)
    for i in range(rows):
        t0, t1 = 0.999 * i / rows, 0.999 * (i + 1) / rows
        for j in range(-cols, cols):
            s0, s1 = j / cols, (j + 1) / cols
            own = red if (j < 0) == (i < 4) else pale
            p = [(s0, t0), (s1, t0), (s1, t1), (s0, t1)]
            worn = lambda s, t: smooth(1.5 * wave(s * 2.6, t * 5, 611) + 0.7 * abs(s) ** 6 + 0.5 * smooth((t - 0.8) / 0.2) - 0.25)
            k.tint(k.gaboard, vec(1, 1, 1), 0.0)
            k.gawood.brush = vec(1, 1, 1)
            k.gawood.face([at(*e) for e in p], w.z + w.x * (s0 + s1) * 0.25, [(s * half, t * high) for s, t in p], tones=[blend(own, bare, worn(s, t)) * (1.08 - 0.45 * smooth((t - 0.25) / 0.75) * 0.6) for s, t in p])
    # Its rim of raw hide, a boss of iron, and the cuts of somebody else's sword.
    rim = [at(s, 0.0) for s in np.linspace(-1, 1, 7)] + [at(1, t) for t in np.linspace(0.08, 0.995, 11)] + [at(-1, t) for t in np.linspace(0.995, 0.08, 11)]
    for a, b in zip(rim, rim[1:] + rim[:1]):
        if np.linalg.norm(a - b) > 1e-3:
            k.pole(a, b, 0.0085, vec(0.120, 0.085, 0.052), k.leather, 5, 1.0, ends=False)
    k.tint(k.black, FE * 0.9, 0.05)
    k.lathe(k.black, w.on(x + 0.005, y - 0.335, 0.092, pitch=90), [(0.070, -0.006), (0.066, 0.002), (0.046, 0.006), (0.040, 0.022), (0.022, 0.038), (0.0, 0.043)], 14)
    for s, t, turn, long in ((-0.45, 0.22, 0.9, 0.13), (0.30, 0.60, -0.5, 0.10), (0.55, 0.18, 1.2, 0.07), (-0.25, 0.70, 0.3, 0.06)):
        g = at(s, t, 0.0022)
        d, e = w.way(cos(turn), sin(turn), 0) * long / 2, w.way(-sin(turn), cos(turn), 0) * 0.0025
        k.tint(k.clay, vec(0.150, 0.110, 0.070), 0.1)
        k.clay.face([g - d, g + e, g + d, g - e], w.z, [(0, 0)] * 4)
    k.pole(w.at(x + 0.01, y + 0.07, 0.005), w.at(x + 0.01, y + 0.075, 0.06), 0.009, FE, k.iron, 6, 1.0)
    for s in (-0.5, 0.5):
        k.pole(w.at(x + 0.01, y + 0.072, 0.045), at(s, 0.02), 0.006, vec(0.07, 0.04, 0.024), k.leather, 5, 1.0, ends=False)
    tag(k, w.at(x + 0.035, y + 0.06, 0.10), w.z)


def bunch(k, f, long, base, stems=14):
    """Wormwood or hops, tied by the stalks and hung up to dry with its head down."""
    q = k.r
    k.pole(f.at(0, 0.10, 0), f.at(0, -0.02, 0), 0.0022, HEMP * 0.45, k.rope_batch, 4, 1.0, ends=False)
    k.lathe(k.rope_batch, f.on(0, -0.045, 0), [(0.016, 0), (0.019, 0.010), (0.016, 0.022)], 7)
    for j in range(stems):
        t, far = q.uniform(0, 2 * pi), q.uniform(0.02, 0.105)
        a, b = f.at(0.010 * cos(t), -0.02, 0.010 * sin(t)), f.at(far * cos(t), -long * q.uniform(0.7, 1.1), far * sin(t))
        k.pole(a, b, 0.0026, base * 0.7, k.clay, 3, 0.7, ends=False)
        for s in np.linspace(0.34, 1.0, 5):
            p = a + (b - a) * s
            w = unit(vec(q.normal(), q.normal() - 0.6, q.normal())) * q.uniform(0.026, 0.050)
            o = unit(np.cross(w, vec(q.normal(), q.normal(), q.normal()))) * 0.0085
            k.tint(k.clay, base * q.uniform(0.35, 0.95), 0.1)
            k.clay.face([p, p + w * 0.5 + o, p + w, p + w * 0.5 - o], np.cross(w, o), [(0, 0)] * 4)


def up_there(r):
    """What is kept under the joists, for there nobody trips over it."""
    k = r.k
    low = r.high - 0.20
    u0, u1, v0, v1 = r.spec.box
    n = max(1, round((v1 - v0) / 0.74))
    at = [v0 + (v1 - v0) * (j + 0.5) / n for j in range(n)]
    near = lambda v: min(at, key=lambda e: abs(e - v))
    for u, v, long, base in ((3.95, 11.5, 0.40, vec(0.050, 0.052, 0.026)), (4.16, 11.5, 0.24, vec(0.085, 0.070, 0.032)), (1.9, 12.3, 0.32, vec(0.066, 0.058, 0.032))):
        bunch(k, place(u, low - 0.10, near(v), k.r.uniform(0, 90)), long, base, 34)
    # Two fishing rods, a lath and the mast of a toy, in loops of cord from joist to joist.
    a, b = at[1], at[3]
    for j, (u, base, rr) in enumerate(((3.50, HONEY_ * 0.5, 0.012), (3.56, GREY * 0.5, 0.015), (3.45, RED_ELM * 0.5, 0.010))):
        k.pole(HOUSE.at(u, low - 0.055 + 0.016 * (j == 1), a - 0.38 + 0.11 * j), HOUSE.at(u + 0.05 - 0.04 * j, low - 0.060 + 0.010 * (j == 2), b + 0.42 + 0.17 * j), rr, base, k.gawood, 6, 0.6)
    for v in (a, b):
        pts = [HOUSE.at(3.50 + 0.085 * sin(t), low - 0.030 - 0.055 * (1 - cos(t)) / 2 * 1.25, v) for t in np.linspace(-pi, pi, 13)]
        for c, d in zip(pts, pts[1:]):
            k.pole(c, d, 0.0045, HEMP * 0.4, k.rope_batch, 4, 1.0, ends=False)


def fallen_plaster(r):
    for side, u, y, a, b in (("front", 4.63, 1.58, 0.15, 0.24), ("west", 12.52, 2.02, 0.13, 0.10), ("front", 7.30, 1.92, 0.20, 0.15)):
        w = r.w[side]
        fall(r.k, w.f, w.at(u), y, a, b)


def lies_about(r):
    """A stool that somebody knocked over when they got up, a crate for the empty jugs, and what was put down and forgotten."""
    k, q = r.k, r.r
    stool(k, place(7.30, 0.158, 12.10, 130).on(pitch=97).on(0, -0.20, 0), 0.47, 0.155, HONEY_ * 0.62, up=False)
    c = place(7.30, 0, 10.37, 6)
    k.tint(k.plait, vec(0.105, 0.078, 0.046), 0.05)
    n = 18
    oval_ = lambda e, y, d=0.0: [c.at((0.270 * e + d) * cos(t), y + 0.006 * sin(3 * t + 9 * y), (0.185 * e + d) * sin(t)) for t in round_about(n)]
    skin(k.plait, [oval_(0.86, 0.0), oval_(0.96, 0.10), oval_(1.02, 0.22), oval_(1.03, 0.235, 0.012), oval_(1.02, 0.262, 0.012), oval_(1.0, 0.265, -0.006), oval_(0.98, 0.20, -0.012), oval_(0.86, 0.03, -0.010)], (False, True), [0.55, 0.85, 1.0, 1.2, 1.25, 0.9, 0.55, 0.30])
    for s in (-1, 1):
        # Its ears, of withies bound round.
        ring = [c.at(s * (0.272 + 0.030 * sin(t)), 0.245 + 0.062 * sin(t), 0.075 * cos(t)) for t in np.linspace(0, pi, 8)]
        for a, b in zip(ring, ring[1:]):
            k.pole(a, b, 0.0095, vec(0.085, 0.062, 0.036), k.plait, 5, 1.0, ends=False)
    k.solid(c, (-0.28, 0.28), (-0.18, 0.18), (0, 0.33))
    crock(k, c.on(-0.13, 0.05, 0.02, turn=40), 0.088, 0.27, CLAY * 0.8, 14, vec(0.055, 0.080, 0.034))
    crock(k, c.on(0.09, 0.14, 0.00, turn=200, roll=68), 0.082, 0.24, CLAY * 0.95, 14, vec(0.17, 0.085, 0.030))
    keg = place(5.28, 0, 14.30, 25)
    cask(k, keg, 0.160, 0.43, GREY * 0.55, 13, hoops=(0.12, 0.30, 0.72, 0.90))
    r.spot("sit", 4.92, 14.66, 135, (5.28, 14.30), 0.43)
    t = place(5.42, 0, 11.86, 20)
    disc(k, k.gawood, t, 0.27, 0.56, 0.036, GREY * 0.50, 18, 0.004, (1.1, 0.85), wobble=0.012)
    for j in range(3):
        a = 2 * pi * j / 3 + 0.5
        k.pole(t.at(0.27 * cos(a), 0, 0.27 * sin(a)), t.at(0.13 * cos(a), 0.54, 0.13 * sin(a)), 0.020, DARK * 1.5 * q.uniform(0.8, 1.3), k.gawood, 7, 1.15)
    k.drum(t, 0.27, (0, 0.56))
    tankard(k, t.on(-0.12, 0.56, 0.05, turn=50), 0.045, 0.125, RED_ELM * 0.8, 0.3)
    beaker(k, t.on(0.10, 0.56, -0.11, turn=200), 0.040, 0.105, CLAY * 0.75, 0.0)
    beaker(k, t.on(0.06, 0.60, 0.12, turn=20).on(roll=90), 0.038, 0.10, TIN * 0.8, 0.0, m=k.pewter)
    dish(k, t.on(0.01, 0.56, -0.02), 0.075, vec(0.085, 0.048, 0.026))
    for _ in range(6):
        nut(k, t.on(0.01 + q.normal(0, 0.03), 0.566, -0.02 + q.normal(0, 0.03), q.uniform(0, 360), 0.010))
    wet_rings(k, t.on(0, 0.5602, 0), ((-0.05, 0.13, 0.042), (0.15, 0.03, 0.040), (-0.02, -0.17, 0.041)))
    stool(k, place(5.72, 0, 11.44, 50), 0.45, 0.155, RED_ELM * 0.5)
    r.spot("sit", 5.55, 11.10, 20, (5.72, 11.44), 0.45)
    w = r.w["end"]
    # Somebody's blanket for the night, rolled up and tied. He sleeps on the bench when the gate is shut.
    b = w.f.on(w.at(3.98), 0.454, 0.18, turn=9)
    base, rr = vec(0.185, 0.150, 0.108), 0.072
    shape = lambda x, t: rr * (1 + 0.05 * wave(x * 7, 2 * cos(t), 5) - 0.16 * sum(np.exp(-(((x - c) / 0.018) ** 2)) for c in (-0.13, 0.12)))
    xs = (-0.225, -0.215, -0.17, -0.145, -0.13, -0.115, -0.06, 0.0, 0.06, 0.105, 0.12, 0.135, 0.17, 0.205, 0.215)
    stripe = lambda x: vec(0.44, 0.24, 0.20) if min(abs(x + 0.17), abs(x - 0.17)) < 0.01 else vec(1, 1, 1)
    k.tint(k.wool, base, 0.03)
    skin(k.wool, [[b.at(x, rr * 0.93 + shape(x, t) * sin(t) * 0.93 * (0.80 if e in (0, 14) else 1), shape(x, t) * cos(t) * 1.04 * (0.80 if e in (0, 14) else 1)) for t in round_about(14)] for e, x in enumerate(xs)], (False, False), [stripe(x) for x in xs])
    for x, s in ((-0.222, -1), (0.212, 1)):
        # One sees how it was rolled.
        ends = [(0.0, 0.0), *((rr * 0.84 * (j + 1) / 30, j * 2 * pi / 10) for j in range(30))]
        k.tint(k.wool, base * 0.62, 0.02)
        k.wool.face([b.at(x, rr * 0.93 + rr * 0.84 * sin(t), rr * 0.84 * cos(t)) for t in round_about(14)], b.x * s, [(rr * cos(t), rr * sin(t)) for t in round_about(14)])
        for (p, t0), (q_, t1) in zip(ends[4:], ends[5:]):
            k.pole(b.at(x + 0.002 * s, rr * 0.93 + p * sin(t0), p * cos(t0)), b.at(x + 0.002 * s, rr * 0.93 + q_ * sin(t1), q_ * cos(t1)), 0.0034, base * 1.05, k.wool, 3, 1.0, ends=False)
    for x in (-0.13, 0.12):
        ring = [b.at(x + 0.004 * sin(3 * t), rr * 0.93 + rr * 0.845 * sin(t), rr * 0.90 * cos(t)) for t in round_about(12)]
        for p, q_ in zip(ring, ring[1:] + ring[:1]):
            k.pole(p, q_, 0.0042, HEMP * 0.55, k.rope_batch, 4, 1.0, ends=False)
    d = place(DICE[0] - 0.42, 0.742, DICE[1] + 0.02, 30)
    purse(k, d.on(0, 0.018, 0, pitch=80), 0.034, vec(0.16, 0.085, 0.04))
    for x, z, n_, face in ((0.02, 0.085, 1, 0), (0.05, 0.07, 1, 1), (-0.03, 0.10, 2, 0), (0.075, 0.10, 1, 0), (0.01, 0.13, 1, 1)):
        pennies(k, d.on(x, 0.002, z), n_, face)
    stool(k, place(4.55, 0, 14.80, 15), 0.48, 0.16, RED_ELM * 0.45)
    r.spot("sit", 4.40, 14.36, 180, (4.55, 14.80), 0.48)
    stool(k, place(2.70, 0, 14.88, 70), 0.44, 0.165, DARK * 1.3, 4, "square")
    r.spot("sit", 2.70, 14.44, 180, (2.70, 14.88), 0.44)
    w = r.w["west"]
    shield(k, w.f, w.at(15.78), 2.10)
    # Behind the settle: two tubs, one in the other, and a stool with a leg gone, which Bertran will see to one of these days.
    t = place(2.72, 0, 11.47, 20)
    tub(k, t, 0.215, 0.33, GREY * 0.65)
    tub(k, t.on(0.012, 0.16, 0.0, roll=3, turn=40), 0.195, 0.32, HONEY_ * 0.55)
    stool(k, place(2.20, 0.445, 11.50, 75).on(pitch=180), 0.44, 0.165, RED_ELM * 0.8, 3, up=False)
    k.solid(place(2.46, 0, 11.48), (-0.48, 0.48), (-0.22, 0.22), (0, 0.5))
    f = place(BOARD[0], 0.866, BOARD[1])
    knife(k, f.on(1.02, 0, 0.19, turn=24))


def sack(k, f):
    """A sack of charcoal, open at its neck."""
    k.tint(k.weave, vec(0.085, 0.070, 0.050), 0.05)
    rows = ((0.02, 0.155, 0.12), (0.07, 0.185, 0.145), (0.18, 0.19, 0.15), (0.30, 0.175, 0.14), (0.40, 0.155, 0.12), (0.46, 0.165, 0.125), (0.485, 0.16, 0.12))
    skin(k.weave, [[f.at(a * cos(t) * (1 + 0.10 * wave(2 * cos(t), 6 * y + 2 * sin(t), 47)), y + 0.012 * sin(3 * t) * (y > 0.35), b * sin(t) * (1 + 0.12 * wave(2 * sin(t), 6 * y + 2 * cos(t), 48))) for t in round_about(16)] for y, a, b in rows], (False, False), [0.5, 0.8, 1.0, 0.95, 0.8, 1.15, 1.2])
    k.tint(k.clay, SOOT * 0.5, 0.0)
    k.clay.face([f.at(0.15 * cos(t), 0.425, 0.115 * sin(t)) for t in round_about(12)], f.y, [(0, 0)] * 12)
    for _ in range(16):
        a, s = k.r.uniform(0, 2 * pi), 0.10 * k.r.random() ** 0.5
        g = f.on(s * cos(a) * 1.15, 0.435 + 0.02 * k.r.random(), s * sin(a) * 0.9, turn=k.r.uniform(0, 180), pitch=k.r.uniform(40, 120))
        k.pole(g.at(0, -0.03, 0), g.at(0, 0.03, 0), k.r.uniform(0.010, 0.018), vec(0.014, 0.013, 0.013) * k.r.uniform(0.7, 1.8), k.clay, 6, 0.9)
    k.drum(f, 0.19, (0, 0.48))


def drape(k, f, r, high, base, m=None, long=0.34, n=30, seed=None):
    """Somebody's coat, thrown over a stool. It falls in folds from the edge, longer on one side."""
    m = m or k.weave
    q = k.r
    seed = int(q.integers(1 << 20))
    k.tint(m, base, 0.05)
    folds = int(q.integers(6, 9))
    turn = q.uniform(0, 6)
    rings = [r * 0.35, r * 0.8, r * 1.03, 0.06, 0.13, 0.20, 0.27, 1.0]
    g, tone = [], []
    for i, s in enumerate(rings):
        g.append([])
        tone.append([])
        for j in range(n + 1):
            a = 2 * pi * (j % n) / n
            reach = long * (0.70 + 0.42 * sin(a + turn) + 0.22 * wave(2 * cos(a), 2 * sin(a), seed))
            fold = sin(folds * a + turn + 0.8 * sin(2 * a))
            if i < 3:
                bump = 0.012 + 0.016 * max(0.0, wave(5 * s * cos(a) / r, 5 * s * sin(a) / r, seed + 1)) + 0.004 * fold * (i == 2)
                p = (s * cos(a), high + bump - 0.006 * (i == 2), s * sin(a))
            else:
                d = reach * (s if s == 1.0 else s / 0.33)
                out = r * 1.06 + (0.008 + 0.050 * min(1.0, d / 0.16)) * (0.5 + 0.5 * fold) + 0.06 * d
                p = (out * cos(a), high - d + 0.01, out * sin(a))
            g[-1].append(f.at(*p))
            tone[-1].append((0.82 + 0.34 * fold * (i > 2)) * (1 if i < 7 else 0.75))
    sheet(m, g[2:], f.y * 0.001 + f.y, tone[2:]) if False else None
    for i in range(len(g) - 1):
        for j in range(n):
            e = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            mid = 2 * pi * (j + 0.5) / n
            way = []
            for a, b in e:
                p0, p1 = g[a][(b - 1) % n], g[a][(b + 1) % n]
                q0, q1 = g[max(a - 1, 0)][b], g[min(a + 1, len(g) - 1)][b]
                o = np.cross(p1 - p0, q1 - q0)
                o = o if o @ (f.way(cos(mid), 0.6, sin(mid))) > 0 else -o
                way.append(unit(o))
            m.face([g[a][b] for a, b in e], sum(way), [(b * 0.05, -a * 0.06) for a, b in e], way, [tone[a][b] for a, b in e])
    top = g[0][:n]
    m.face(top, f.y, [((p - f.o) @ f.x, (p - f.o) @ f.z) for p in top], tones=[0.95] * n)


def ninepin(k, f, size=1.0, base=None):
    """A club that somebody cut with a knife from a branch of maple. No two are of one shape."""
    q = k.r
    k.tint(k.gawood, PALE * 0.8 if base is None else base, 0.14)
    fat, neck = q.uniform(0.82, 1.12), q.uniform(0.88, 1.12)
    rows = [(0.040, 0.0), (0.046, 0.008), (0.047 * fat, 0.050), (0.045 * fat, 0.100), (0.039, 0.145), (0.031 * neck, 0.180), (0.029 * neck, 0.200), (0.032 * neck, 0.222), (0.028 * neck, 0.240), (0.014, 0.249)]
    cut = q.uniform(0.86, 1.10, 7)[None] * q.uniform(0.93, 1.05, (len(rows), 7))
    skin(k.gawood, [[f.at(size * rr * c * cos(t), y * size, size * rr * c * sin(t)) for t, c in zip(round_about(7), cs)] for (rr, y), cs in zip(rows, cut)], (True, True), [0.55, 0.9, 1.0, 1.1, 1.0, 0.85, 0.85, 1.10, 1.05, 1.0])


def ball(k, f, r, base):
    k.tint(k.gawood, base, 0.05)
    k.lathe(k.gawood, f.on(0, r, 0), [(r * cos(t), r * sin(t)) for t in np.linspace(-pi / 2, pi / 2, 7)], 12)


def checkers(k, f, size=0.40):
    """A board of squares in dark and light wood that is not in use tonight. It hangs on the wall, with its face to Z."""
    k.plain(k.gawood, f, (-size / 2 - 0.022, size / 2 + 0.022), (-size - 0.022, 0.022), (0, 0.020), HONEY_ * 0.55, skip="b", grain=0)
    n, step = 8, size / 8
    k.tint(k.clay, vec(1, 1, 1), 0)
    for i in range(n):
        for j in range(n):
            x, y = -size / 2 + i * step, -size + j * step
            t = smooth(0.5 + 0.9 * wave(i * 0.6, j * 0.6, 67)) * 0.5
            c = blend(vec(0.040, 0.024, 0.015) if (i + j) % 2 else vec(0.235, 0.175, 0.100), vec(0.090, 0.055, 0.032), t) * k.r.uniform(0.82, 1.1)
            k.clay.face([f.at(a, b, 0.0212) for a, b in ((x, y), (x + step, y), (x + step, y + step), (x, y + step))], f.z, [(0, 0)] * 4, tones=[c * k.r.uniform(0.85, 1.1) for _ in range(4)])
    for a, b, c, d in ((-size / 2 - 0.016, 0.012, size / 2 + 0.016, 0.012), (-size / 2 - 0.016, -size - 0.012, size / 2 + 0.016, -size - 0.012), (-size / 2 - 0.012, -size, -size / 2 - 0.012, 0), (size / 2 + 0.012, -size, size / 2 + 0.012, 0)):
        k.beam(f.at(a, b, 0.020), f.at(c, d, 0.020), 0.018, 0.016, HONEY_ * 0.8, up=f.z, m=k.gawood, chip=0.003)
    for s in (-1, 1):
        k.pole(f.at(s * 0.10, 0.018, 0.016), f.at(0, 0.10, 0.012), 0.0025, HEMP * 0.6, k.rope_batch, 4, 1.0, ends=False)
    bolt(k, f.on(0, 0.10, 0.012, pitch=90), 0.007)


def saddle(k, f):
    """A saddle on a pole along the wall, which lies at -X. Whoever left it walks now."""
    k.pole(f.at(0, -0.05, -0.03), f.at(0, -0.05, 0.66), 0.032, HONEY_ * 0.6, k.gawood, 9, 0.97)
    for z in (0.0, 0.63):
        k.beam(f.at(-0.235, -0.085, z), f.at(0.05, -0.085, z), 0.045, 0.05, HONEY_ * 0.55, m=k.gawood, chip=0.006)
        k.beam(f.at(-0.155, -0.36, z), f.at(-0.02, -0.11, z), 0.040, 0.04, HONEY_ * 0.5, up=f.z, m=k.gawood, chip=0.006)
    def cover(m, base, wide, drop, z0, z1, lift, round_, wear=0.0, n=11):
        """Something that lies over its back: how broad it is there, how far it hangs, and how round its lower edge is."""
        k.tint(m, base, 0.03)
        g, tone = [], []
        for i in range(n):
            t = i / (n - 1)
            seat = 0.050 * (2 * t - 1) ** 2 + 0.055 * smooth((t - 0.72) / 0.28)
            g.append([])
            tone.append([])
            for j in range(17):
                s = j / 16 * 2 - 1
                a = abs(s)
                if a < 0.42:
                    x, y = wide * sin(a / 0.42 * pi / 2), 0.02 + seat - 0.10 * (1 - cos(a / 0.42 * pi / 2))
                else:
                    d = (a - 0.42) / 0.58
                    x, y = wide + 0.034 * sin(pi * d * 0.8) + 0.008 * d, (0.02 + seat) * (1 - d) - 0.10 - drop * (1 - round_ * abs(2 * t - 1) ** 2.2) * d
                g[-1].append(f.at((1 if s > 0 else -1) * (x + lift), y + lift + 0.06, z0 + (z1 - z0) * t))
                edge = 0.62 if i in (0, n - 1) or j in (0, 16) else 1.0
                tone[-1].append((0.80 + wear * np.exp(-((a / 0.34) ** 2)) * np.exp(-(((t - 0.45) / 0.28) ** 2)) + 0.16 * wave(4 * s, 4 * t, 69)) * edge)
        shell_of(m, g, f, tone)
    # A pad of felt, the skirts, and then the seat and the flaps, which are paler where knees have been.
    cover(k.fleece, vec(0.22, 0.185, 0.13), 0.150, 0.34, 0.04, 0.60, 0.0, 0.10)
    cover(k.leather, vec(0.052, 0.026, 0.017), 0.155, 0.30, 0.08, 0.56, 0.014, 0.35)
    cover(k.leather, vec(0.100, 0.050, 0.028), 0.150, 0.21, 0.16, 0.46, 0.030, 0.55, 0.8)
    for t, h, w, lean in ((0.115, 0.11, 0.10, -0.03), (0.525, 0.16, 0.145, 0.05)):
        pts = [f.at(w * 1.1 * cos(a), 0.055 + h * sin(a) ** 0.8, t + lean * sin(a)) for a in np.linspace(-0.25, pi + 0.25, 11)] if False else [f.at(w * 1.1 * cos(a), 0.055 + h * max(0.0, sin(a)) ** 0.8, t + lean * sin(a)) for a in np.linspace(0.02, pi - 0.02, 11)]
        tube(k, k.leather, pts, [0.016, 0.022, 0.026, 0.027, 0.027, 0.027, 0.027, 0.027, 0.026, 0.022, 0.016], vec(0.064, 0.031, 0.019), 8, flat=1.25)
        for d, dark in ((0.020, 0.9), (-0.020, 0.7)):
            k.tint(k.leather, vec(0.064, 0.031, 0.019) * dark, 0.0)
            k.leather.face([p + f.z * d for p in pts], f.z * np.sign(d), [((p - f.o) @ f.x, (p - f.o) @ f.y) for p in pts])
        for a in np.linspace(0.35, pi - 0.35, 7):
            bolt(k, f.on(w * 1.1 * cos(a) + 0.026 * cos(a), 0.055 + h * sin(a) ** 0.8 + 0.026 * sin(a), t + lean * sin(a), roll=np.degrees(a) - 90), 0.006)
    # A stirrup of ash on its strap, before the flap, and the girth that hangs from under it.
    k.beam(f.at(0.222, -0.02, 0.27), f.at(0.240, -0.47, 0.28), 0.026, 0.006, vec(0.060, 0.030, 0.018), up=f.x, m=k.leather, chip=0.001)
    buckle(k, f.on(0.242, -0.30, 0.276, turn=90))
    pts = [f.at(0.240, -0.475 - 0.085 * (1 - cos(a)) * 0.5 - 0.03 * sin(a / 2), 0.28 + 0.060 * sin(a)) for a in np.linspace(0, 2 * pi, 13)]
    for a, b in zip(pts, pts[1:]):
        k.pole(a, b, 0.0085, HONEY_ * 0.9, k.gawood, 6, 1.0, ends=False)
    k.beam(f.at(0.242, -0.585, 0.235), f.at(0.242, -0.585, 0.325), 0.05, 0.014, HONEY_ * 0.8, m=k.gawood, chip=0.003)
    k.beam(f.at(0.150, -0.34, 0.34), f.at(0.165, -0.66, 0.36), 0.060, 0.005, vec(0.23, 0.17, 0.10), up=f.x, m=k.weave, chip=0.001)


def shell_of(m, g, f, tone):
    """A sheet that lies over something: it looks away from the line along Z that it lies on."""
    g = np.asarray(g, float)
    a, b = np.gradient(g, axis=0), np.gradient(g, axis=1)
    n = np.cross(a, b)
    n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
    if n[len(g) // 2, g.shape[1] // 2] @ f.y < 0:
        n = -n
    for i in range(g.shape[0] - 1):
        for j in range(g.shape[1] - 1):
            e = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            m.face([g[p] for p in e], sum(n[p] for p in e), [(q * 0.06, -p * 0.055) for p, q in e], [n[p] for p in e], [tone[p][q] for p, q in e])
            if j in (0, 1, g.shape[1] - 2, g.shape[1] - 3) or i in (0, g.shape[0] - 2):
                m.face([g[p] - n[p] * 0.006 for p in e], -sum(n[p] for p in e), [(q * 0.06, -p * 0.055) for p, q in e], [-n[p] for p in e], [tone[p][q] * 0.5 for p, q in e])


@of(GREYED)
def cartwheel(k, f, r=0.46):
    """The wheel of a cart. It stands along X and Y, with its nave to Z and its foot at Y = 0."""
    o = f.on(0, r, 0)
    m, n = k.gawood, 40
    k.tint(m, HONEY_, 0.18)
    for a in range(5):
        k.tint(m, HONEY_ * 0.6, 0.18)
        for j in range(8):
            # Two spokes stand in each, and none in the middle of a face: what it hides is taken out when the light is made.
            t0, t1 = 0.15 + 2 * pi * (a * 8 + j + 2 + (0.09 if j == 0 else 0)) / n, 0.15 + 2 * pi * (a * 8 + j + 3) / n
            at = lambda s, t, z: o.at(s * cos(t), s * sin(t), z)
            i, e = r - 0.075, r - 0.008
            way = o.way(cos((t0 + t1) / 2), sin((t0 + t1) / 2), 0)
            for z, s in ((0.028, 1),):
                m.face([at(i, t0, z), at(e, t0, z), at(e, t1, z), at(i, t1, z)], o.z * s, [(0, 0), (0.07, 0), (0.07, -0.12), (0, -0.12)])
            m.face([at(i, t0, -0.028), at(i, t1, -0.028), at(i, t1, 0.028), at(i, t0, 0.028)], -way, [(0, 0), (0, -0.12), (0.05, -0.12), (0.05, 0)], tones=[0.7] * 4)
    k.tint(k.black, RUST * 1.5, 0.08)
    for j in range(n):
        t0, t1 = 2 * pi * j / n, 2 * pi * (j + 1) / n
        at = lambda s, t, z: o.at(s * cos(t), s * sin(t), z)
        way = o.way(cos((t0 + t1) / 2), sin((t0 + t1) / 2), 0)
        k.black.face([at(r, t0, -0.03), at(r, t1, -0.03), at(r, t1, 0.03), at(r, t0, 0.03)], way, [(0, 0), (0.12, 0), (0.12, 0.06), (0, 0.06)])
        for z, s in ((0.03, 1),):
            k.black.face([at(r - 0.009, t0, z), at(r, t0, z), at(r, t1, z), at(r - 0.009, t1, z)], o.z * s, [(0, 0), (0.01, 0), (0.01, 0.12), (0, 0.12)])
    for j in range(10):
        if j == 7:
            continue  # One is gone, and that is why it is here.
        t = 2 * pi * j / 10 + 0.15
        k.pole(o.at(0.06 * cos(t), 0.06 * sin(t), 0.012), o.at((r - 0.065) * cos(t), (r - 0.065) * sin(t), 0), 0.019, HONEY_ * 0.62 * k.r.uniform(0.8, 1.2), m, 7, 0.8)
    k.tint(m, HONEY_ * 0.5, 0.05)
    k.lathe(m, o.on(0, 0, -0.09, pitch=90), [(0.045, 0), (0.060, 0.02), (0.078, 0.075), (0.078, 0.115), (0.055, 0.17), (0.046, 0.20), (0.022, 0.20), (0.022, 0.15), (0, 0.15)], 12)
    for y in (0.045, 0.165):
        k.tint(k.black, FE * 1.4, 0.05)
        k.lathe(k.black, o.on(0, 0, -0.09 + y, pitch=90), [(0.066, -0.01), (0.072, -0.008), (0.072, 0.008), (0.062, 0.01)], 12)


def cage(k, f, r=0.14, high=0.30):
    """A cage of withies for a bird that was sold. It hangs by the ring over it, and its door stands open."""
    n = 18
    for j in range(n):
        t = 2 * pi * j / n
        if j in (3, 4):
            continue
        c, s = cos(t), sin(t)
        pts = [f.at(r * c, 0.02, r * s), f.at(r * 1.02 * c, high * 0.66, r * 1.02 * s), f.at(r * 0.76 * c, high * 0.88, r * 0.76 * s), f.at(r * 0.30 * c, high, r * 0.30 * s), f.at(0, high * 1.03, 0)]
        for a, b in zip(pts, pts[1:]):
            k.pole(a, b, 0.0022, PALE * 0.6, k.gawood, 3, 1.0, ends=False)
    for y, s in ((high * 0.33, 1.0), (high * 0.66, 1.02)):
        ring = [f.at(r * s * cos(t), y, r * s * sin(t)) for t in round_about(n)]
        for a, b in zip(ring, ring[1:] + ring[:1]):
            k.pole(a, b, 0.003, PALE * 0.5, k.gawood, 4, 1.0, ends=False)
    k.tint(k.gawood, HONEY_ * 0.6, 0.05)
    k.lathe(k.gawood, f, [(0, 0.0), (r * 1.05, 0.0), (r * 1.07, 0.012), (r * 1.05, 0.026), (r * 0.9, 0.026), (0, 0.022)], n)
    k.pole(f.at(-r * 0.9, high * 0.40, 0), f.at(r * 0.9, high * 0.38, 0), 0.005, HONEY_, k.gawood, 5, 1.0)


@of(ASH)
def broom(k, foot, head):
    """Birch twigs on a stick. It stands on its twigs."""
    a, b = np.asarray(foot, float), np.asarray(head, float)
    way = unit(b - a)
    x = unit(np.cross(way, vec(0.3, 0, 1)))
    z = np.cross(x, way)
    k.pole(a + way * 0.30, b, 0.014, HONEY_ * 0.8, k.gawood, 7, 0.85)
    for j in range(40):
        t, s = k.r.uniform(0, 2 * pi), k.r.random() ** 0.5
        side = x * cos(t) + z * sin(t) * 0.55
        k.pole(a + way * 0.46 + side * 0.022 * s, a + way * k.r.uniform(0.0, 0.05) + side * 0.105 * s, 0.0042, vec(0.10, 0.060, 0.035) * k.r.uniform(0.6, 1.4), k.gawood, 3, 0.5, ends=False)
    for t in (0.34, 0.41):
        k.pole(a + way * t, a + way * (t + 0.016), 0.034, HEMP * 0.6, k.rope_batch, 8, 1.0, ends=False)


def dips(k, a, b, count):
    """Tallow candles that hang by their wicks over a rod, two and two, as they came from the chandler."""
    k.pole(a, b, 0.010, HONEY_ * 0.6, k.gawood, 6, 1.0)
    way = unit(b - a)
    side = unit(np.cross(way, UP))
    for j in range(count):
        # They hang in two bunches, and some have been taken.
        p = a + (b - a) * ((0.10 + 0.045 * j if j < count * 0.6 else 0.52 + 0.05 * j) + k.r.uniform(-0.008, 0.008))
        for s in (-1, 1):
            long = k.r.uniform(0.11, 0.20)
            e = p + side * s * 0.014
            k.pole(p + UP * 0.011, e - UP * 0.045, 0.0011, HEMP, k.rope_batch, 3, 1.0, ends=False)
            k.pole(e - UP * 0.04, e - UP * (0.04 + long) + side * s * 0.003, 0.0062, vec(0.36, 0.27, 0.145) * k.r.uniform(0.8, 1.1), k.wax, 6, 1.9)


def more(r):
    """What gives the room its shape from afar: pins on their shelf, a saddle, a wheel, a cage."""
    k, q = r.k, r.r
    w = r.w["end"]
    f = w.f
    # Over the bench of the long board, the nine pins and their ball.
    a, b = w.at(2.95), w.at(1.12)
    shelf(k, f, (a, b), 1.66, 0.20, HONEY_ * 0.6)
    x = a + 0.10
    for j in range(8):
        ninepin(k, f.on(x, 1.66, 0.10 + q.uniform(-0.035, 0.035), turn=q.uniform(0, 90)), q.uniform(0.88, 1.10), [GREY * 0.85, HONEY_ * 0.8, PALE * 0.45][j % 3])
        x += q.uniform(0.095, 0.15) + (0.12 if j == 4 else 0)
    ninepin(k, f.on(x - 0.02, 1.702, 0.07, turn=12).on(roll=-88), 1.0, PALE * 0.7)
    ball(k, f.on(b - 0.13, 1.66, 0.11), 0.062, RED_ELM * 0.8)
    # The pledges that are too big for a peg.
    g = f.on(w.at(5.36), 1.30, 0.235).on(turn=-90)
    saddle(k, g)
    tag(k, g.at(0.20, -0.02, 0.50), f.z)
    k.solid(g, (-0.235, 0.22), (-0.02, 0.66), (-0.45, 0.25))
    c = f.on(w.at(5.42), 0, 0.175, pitch=-8)
    k.solid(c, (-0.42, 0.42), (-0.16, 0.07), (0, 0.9))
    cartwheel(k, c)
    tag(k, c.at(0.02, 0.60, 0.05), f.z)
    e = place(5.66, 2.03, 16.20)
    cage(k, e)
    k.pole(e.at(0, 0.305, 0), e.at(0, r.high - 0.20 - 2.03, 0), 0.0035, HEMP * 0.5, k.rope_batch, 4, 1.0, ends=False)
    tag(k, e.at(0.08, 0.02, -0.10), -f.z * -1)
    # A board of squares by the window, for those who know how the pieces go.
    v = r.w["west"]
    checkers(k, v.f.on(v.at(12.36), 1.80, 0.012, roll=-2.5), 0.38)
    # By the door: the broom. Over the shelf of mugs: candles for the week.
    d = r.w["east"]
    broom(k, d.f.at(d.at(11.36), 0.0, 0.20), d.f.at(d.at(11.30), 1.46, 0.045))
    n = r.w["front"]
    for u in (5.72, 6.72):
        k.pole(n.f.at(n.at(u), 2.27, 0.0), n.f.at(n.at(u), 2.29, 0.17), 0.011, HONEY_ * 0.5, k.gawood, 6, 1.0)
    dips(k, n.f.at(n.at(5.66), 2.305, 0.14), n.f.at(n.at(6.78), 2.305, 0.14), 9)


# ------------------------------------------------------------------------------------------------- where what goes
def nook(r):
    """Under the window: the merels, with a shutter that folds against the wall, for not all that goes on here is for the street."""
    k = r.k
    w = r.w["west"]
    merels_table(r, place(MERELS[0], 0, MERELS[1]))
    stool(k, place(0.98, 0, 10.52), 0.46, 0.165, DARK * 1.5)
    stool(k, place(1.02, 0, 11.96, 12), 0.48, 0.16, RED_ELM * 0.62, 4, "square")
    pan_lamp(r, place(MERELS[0] + 0.10, 0, MERELS[1] - 0.02, 35))
    x = w.at(10.95)
    for s in (-1,):
        h = w.f.on(x + s * 0.50, 0, 0.05)
        for j in range(3):
            a, b = sorted((s * (0.01 + 0.125 * j), s * (0.01 + 0.125 * (j + 1))))
            k.plain(k.gawood, h, (a + 0.001, b - 0.001), (1.50 - 0.006 * (j == 1), 2.56), (0.0, 0.028), blend(DEEP * 1.25, vec(0.12, 0.065, 0.03), 0.25 + 0.2 * j), skip="b")
        for y in (1.68, 2.38):
            k.plain(k.black, h, sorted((s * -0.03, s * 0.34)), (y - 0.016, y + 0.016), (0.028, 0.034), FE * 0.55, skip="b")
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
    bench(k, b, 2.05, 0.455, 0.34, GREY * 0.8, wear=(-0.72, -0.1, 0.62))
    pelt(k, b.on(-0.62, 0.455, 0.02), 0.72, 0.46, 0.10, vec(0.215, 0.180, 0.125))
    cushion(k, b.on(0.30, 0.455, 0.0, turn=8), 0.38, 0.33, 0.07, vec(0.135, 0.092, 0.040), k.weave)
    for u, high in ((2.50, 0.48), (3.12, 0.455), (3.80, 0.455)):
        r.spot("sit", u, 10.72, 0, (u, 10.235), high)
    peg_rail(k, f, (w.at(2.20), w.at(4.45)), 1.80)
    pegs = {u: peg(k, f, w.at(u), 1.80) for u in (2.34, 2.72, 3.10, 3.48, 3.86, 4.24)}
    coat(k, pegs[2.72], 0.80, 0.37, vec(0.125, 0.080, 0.046))
    cloak(k, pegs[3.48], 1.02, 0.44, vec(0.062, 0.088, 0.076), k.wool, hood=True, seed=35)
    hat(k, pegs[3.86].on(0.0, 0.01, 0.03, pitch=78, roll=-9), 0.205, vec(0.25, 0.175, 0.078), vec(0.045, 0.025, 0.016), k.plait, crown=0.09, sag=0.05)
    # A bag with a long strap, and a scarf.
    g = pegs[4.24]
    k.rope([g.at(-0.01, 0, 0), g.at(-0.080, -0.41, 0.012)], 0.006, vec(0.35, 0.18, 0.09))
    k.rope([g.at(0.01, 0, 0), g.at(0.080, -0.41, 0.012)], 0.006, vec(0.35, 0.18, 0.09))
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
    cask(k, body, 0.30, 0.68, vec(0.080, 0.068, 0.054), 26, solid=False)
    # Its tap of pear wood in the head, a plug, and the towel round it.
    k.pole(c.at(0, 0.476, 0.300), c.at(0, 0.465, 0.47), 0.018, HONEY_ * 1.3, k.gawood, 9, 0.8)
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
    kinds = ("tankard", "clay", "crock", "gap", "crock", "pewter", "clay")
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
            crock(k, g, [0.088, 0.066][n % 2], [0.20, 0.30][n % 2], [CLAY * 0.7, vec(0.20, 0.155, 0.10)][n % 2], glazed=[vec(0.050, 0.070, 0.030), vec(0.105, 0.052, 0.020)][n % 2])
            x += 0.05
        x += (0.095, 0.15, 0.17, 0.42, 0.17, 0.090, 0.12)[n]
        if x > s1 - 0.24:
            break
    dish(k, f.on(s1 - 0.10, 1.50, 0.10), 0.05, FE * 1.2)
    lit_candle(r, f.on(s1 - 0.10, 1.505, 0.10), LUMENS["north"], 0.06, 0.016)
    # Under the shelf hang four more on their pegs.
    for n, (u, high, rr, base) in enumerate(((6.30, 0.105, 0.040, CLAY), (6.49, 0.10, 0.039, TIN), (7.05, 0.11, 0.041, vec(0.09, 0.105, 0.05)))):
        # An iron hook under the board, and the ear of the mug in it.
        p = f.on(w.at(u), 1.47, 0.115)
        pts = [p.at(0, 0, 0), p.at(0, -0.045, 0), p.at(0, -0.062, 0.010), p.at(0, -0.058, 0.024), p.at(0, -0.046, 0.028)]
        for a, b in zip(pts, pts[1:]):
            k.pole(a, b, 0.0030, IRON, k.iron, 5, 1.0, ends=False)
        g = p.on(0, -0.056, 0.012, turn=q.uniform(-16, 16)).on(roll=66 + q.uniform(-6, 6)).on(-1.50 * rr, -0.56 * high, 0)
        beaker(k, g, rr, high, base, 0.0, m=k.pewter if n == 1 else None)
        # One sees what it stands on.
        k.clay.brush = base * 0.42
        k.clay.face([g.at(0.81 * rr * cos(t), 0.0, 0.81 * rr * sin(t)) for t in round_about(11)], -g.y, [(0, 0)] * 11)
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
    rings = [[f.at(a * cos(t), max(0.0, 0.040 + b * sin(t)), z) for t in round_about(16)] for z, a, b in ((-0.108, 0.018, 0.016), (-0.100, 0.042, 0.032), (-0.078, 0.066, 0.049), (-0.04, 0.083, 0.061), (0.0, 0.088, 0.066))]
    skin(k.food, rings, (True, False), tones=[[0.70 + 0.5 * smooth(0.5 + 0.9 * wave(i * 1.3, 3 * cos(t) + 2, 77)) for t in round_about(16)] for i in range(5)])
    k.tint(k.food, vec(0.50, 0.38, 0.22), 0.03)
    # The crumb, and about it the crust that it was baked in.
    crumb = [f.at(0.90 * p, 0.040 + 0.88 * (h - 0.040), 0.001) for p, h in (((c - f.o) @ f.x, (c - f.o) @ f.y) for c in rings[-1])]
    k.food.face(crumb, f.z, [(0.08 * cos(t), 0.06 * sin(t)) for t in round_about(16)])
    k.tint(k.food, vec(0.20, 0.095, 0.036), 0.04)
    for i in range(16):
        o = (i + 1) % 16
        k.food.face([rings[-1][i], rings[-1][o], crumb[o], crumb[i]], f.z, [(0, 0)] * 4)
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
        g = 0.005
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
    coat(k, ps[11.66], 1.14, 0.45, vec(0.070, 0.034, 0.027))
    coat(k, ps[12.74], 0.94, 0.41, vec(0.088, 0.066, 0.042))
    # A shirt that was washed and hung up by its shoulders on a stick, and a scarf with it.
    g = ps[12.38].on(0, -0.07, 0.03)
    k.pole(g.at(-0.24, -0.014, 0), g.at(0.25, 0.010, 0), 0.010, GREY * 0.6, k.gawood, 7, 0.9)
    k.rope([g.at(-0.03, 0.01, 0), g.at(0.0, 0.085, -0.02), g.at(0.03, 0.01, 0)], 0.003, HEMP * 0.5)
    linen = vec(0.150, 0.128, 0.094)
    k.tint(k.weave, linen, 0.04)
    fallen(k.weave, g.on(0, 0.008, 0), gravity.over(38, 0.62, 0.60, 0.52, askew=0.10, gather=0.74, sag=0.010, edge=0.011, thick=0.012, bend=0.07, wall=-0.085), linen, (18, 26), 0.06, 38, True)
    hat(k, ps[13.10].on(0, 0.0, 0.062, pitch=74, roll=12), 0.16, vec(0.10, 0.060, 0.036))
    # A scarf over the last one.
    g = ps[13.44]
    k.tint(k.wool, vec(0.098, 0.036, 0.026), 0.05)
    for s, long in ((-1, 0.58), (1, 0.42)):
        grid = [[g.at(s * (0.022 + 0.006 * sin(5 * t)) + x * (1 - 0.3 * (1 - t)), 0.014 * cos(x * 20) - long * t, 0.016 + 0.012 * s + 0.016 * sin(x * 95 + 5 * t) * (0.4 + 0.6 * t) + x * 0.9 * sin(2.6 * t + s)) for x in np.linspace(-0.045, 0.045, 9)] for t in np.linspace(0, 1, 9)]
        sheet(k.wool, grid, f.z, back=0.004)
    # A low bench to pull one's boots off, with a pair under it.
    b = f.on(w.at(12.55), 0, 0.19)
    bench(k, b, 1.35, 0.40, 0.27, GREY * 0.62, (-0.3, 0.35))
    boot(k, b.on(-0.32, 0, 0.02, turn=12), 0.28, lean=0.5)
    boot(k, b.on(-0.19, 0, 0.0, turn=-4), 0.28, lean=-0.7)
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
        k.beam(o.at(x0 - 0.02, h / 2 - 0.018, z0 - 0.02), o.at(x1 - 0.02, h / 2 - 0.018, z1 - 0.02), 0.04, h - 0.03, vec(0.030, 0.043, 0.034), m=k.gawood, chip=0.012, cut=0.16, spread=0.34)
    k.solid(o, (0, a), (0, a - 0.52), (0, h))
    k.solid(o, (0, a - 0.52), (0, a), (0, h))
    chair = place(EDE[0], h, EDE[1], 225)
    high_chair(r, chair)
    r.spot("sit", 7.20, 15.16, 225, EDE, h + 0.80)
    # A rag rug that somebody gave her, and a footstool for the winter with a pan of coals.
    # A hanging behind her, against the draught.
    hang(r, place(u1 - 0.42, 0, v1 - 0.42, 225), 1.12, 2.28, 0.25)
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
    lit_candle(r, f.on(x0 + 0.72, top + 0.005, 0.12), LUMENS["ede"] * 0.8, 0.13, 0.018)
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
        bundle(k, f.on(x0 + x, 1.98 - 0.02 * (n % 2), 0.0), int(q.integers(4, 9)), q.uniform(0.15, 0.20))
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
    fold = furrows(r.r, 9, 0.016, 0.050)
    red, pale = vec(0.098, 0.027, 0.020), vec(0.150, 0.062, 0.043)
    g, tone = [], []
    for i in range(rows + 1):
        t = i / rows
        g.append([])
        tone.append([])
        for j in range(cols + 1):
            s = j / cols
            up = fold(s, 0.15 + t)
            low = 0.06 * wave(s * 3, 7, 974) + 0.07 * s
            hooks = (s * 6) % 1
            drop = (0.045 if int(s * 6) == 4 else 0.022) * sin(pi * hooks) * (1 - t) ** 6
            g[-1].append(f.at((s - 0.5) * wide * (1 - 0.06 * t) + 0.02 * wave(s * 2, t * 2, 978) * t, top - drop + (foot + low - top) * t, 0.040 + 0.075 * smooth(t / 0.45) + 0.055 * up + 0.012 * wave(s * 8, t * 6, 973)))
            old = smooth(0.10 + 0.65 * up + 0.5 * wave(s * 5, t * 3, 975)) * (0.80 - 0.35 * t)
            dirt = 1 - 0.45 * smooth((t - 0.70) / 0.30) * (0.6 + 0.4 * wave(s * 9, 3, 976))
            tone[-1].append(blend(red, pale, old) * (0.70 + 0.28 * up) * dirt)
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
    for tone, rows in ((vec(0.085, 0.043, 0.026) * 0.8, [(0.0, 0.0), (0.112, 0.004), (0.128, 0.020), (0.135, 0.062), (0.141, 0.064), (0.139, 0.068), (0.128, 0.060), (0.118, 0.018), (0.098, 0.0165)]), (vec(0.098, 0.042, 0.022) * 0.66, [(0.098, 0.0165), (0.070, 0.015)]), (vec(0.150, 0.074, 0.043) * 0.8, [(0.070, 0.015), (0.0, 0.012)])):
        k.tint(k.pewter, tone, 0.05)
        k.lathe(k.pewter, g.on(0.0, -0.27, -0.055, pitch=90), rows, 20)
    k.beam(g.at(0, -0.145, -0.03), g.at(0, 0.012, -0.02), 0.022, 0.008, FE * 1.5, up=f.z, m=k.black, chip=0.002)
    tag(k, g.at(0.02, -0.03, 0.0), f.z)
    # A belt with its purse and a knife in its sheath.
    g = at[6.60]
    for s, x in ((-1, -0.035), (1, 0.035)):
        pts = [g.at(0.0, 0.016, 0.0), g.at(x * 0.6, -0.06, 0.004), g.at(x, -0.30, 0.004), g.at(x * (1.0 if s < 0 else 0.8), -0.52 if s < 0 else -0.40, 0.004)]
        for c, d in zip(pts, pts[1:]):
            k.beam(c, d, 0.006, 0.030, vec(0.046, 0.027, 0.017), up=f.x, m=k.leather, chip=0.001, ends=False)
    buckle(k, g.on(-0.035, -0.53, 0.004))
    purse(k, g.on(0.030, -0.55, 0.010), 0.050, vec(0.085, 0.048, 0.026))
    k.pole(g.at(0.03, -0.40, 0.006), g.at(0.03, -0.465, 0.01), 0.004, HEMP * 0.5, k.rope_batch, 4, 1.0, ends=False)
    tag(k, g.at(0.03, -0.06, 0.02), f.z)
    # A cloak that is too good for its owner, lined with grey fur.
    blue = vec(0.040, 0.050, 0.068)
    cloak(k, at[6.20], 0.96, 0.44, blue, k.wool, hood=False, seed=8, fine=(18, 46))
    tag(k, at[6.20].at(0.030, -0.030, 0.105), f.z)
    drum_(r, at[5.78].on(0.0, -0.20, -0.05, pitch=82), 0.125, 0.12)
    k.rope([at[5.78].at(0, 0.012, 0), at[5.78].at(-0.06, -0.09, 0.03)], 0.003, HEMP * 0.6)
    k.rope([at[5.78].at(0, 0.012, 0), at[5.78].at(0.06, -0.09, 0.03)], 0.003, HEMP * 0.6)
    tag(k, at[5.78].at(-0.03, -0.05, 0.06), f.z)
    # A lantern with no horn in it, and a coil of good line.
    g = at[5.40]
    for j in range(4):
        rr = 0.135 + 0.008 * (j % 3)
        ring = [g.at(rr * 0.80 * sin(t) + 0.004 * j, 0.010 - rr * 1.25 * (1 - cos(t)), 0.012 * (j - 2)) for t in np.linspace(0, 2 * pi, 21)]
        for c, d in zip(ring, ring[1:]):
            k.pole(c, d, 0.0090, HEMP * 0.62, k.rope_batch, 4, 1.0, ends=False, spread=0.04)
    tag(k, g.at(0.05, -0.03, 0.05), f.z)
    # On the floor under them: an oar and a boat hook in the corner of the post, a pair of boots, a small anchor, a saw.
    x = side(5.02)
    oar(k, f.on(x - 0.02, 0, 0.26), f.on(x + 0.10, 0, 0.055), 2.52)
    k.pole(f.at(x + 0.13, 0.0, 0.30), f.at(x + 0.16, 2.45, 0.10), 0.017, HONEY_ * 0.7, k.gawood, 7, 0.85)
    tube(k, k.black, [f.at(x + 0.16, 2.43, 0.10), f.at(x + 0.161, 2.52, 0.095), f.at(x + 0.163, 2.56, 0.09)], [0.015, 0.010, 0.004], FE * 1.4, 6)
    tube(k, k.black, [f.at(x + 0.16, 2.47, 0.10), f.at(x + 0.15, 2.475, 0.145), f.at(x + 0.148, 2.445, 0.175), f.at(x + 0.149, 2.415, 0.18)], [0.009, 0.008, 0.007, 0.003], FE * 1.4, 6)
    # A chest with a flat lid bears what is small.
    c = f.on(side(7.08), 0, 0.02)
    for j, (y0, y1) in enumerate(((0.05, 0.222), (0.226, 0.402))):
        k.beam(c.at(0, (y0 + y1) / 2, 0.21), c.at(1.16, (y0 + y1) / 2, 0.21), 0.42 - 0.006 * j, y1 - y0, vec(0.042, 0.066, 0.055) * (1.0 - 0.18 * j), m=k.gawood, chip=0.006, cut=0.3, spread=0.05)
    plank(k, c, (-0.02, 1.18), (-0.01, 0.215), 0.436, 0.032, vec(1, 1, 1), lambda u, z: blend(vec(0.045, 0.095, 0.082), vec(0.17, 0.095, 0.045), 0.35 + 0.6 * wave(u * 4, z * 6, 99)))
    plank(k, c, (-0.02, 1.18), (0.219, 0.445), 0.436, 0.032, vec(1, 1, 1), lambda u, z: blend(vec(0.045, 0.095, 0.082), vec(0.17, 0.095, 0.045), 0.55 + 0.6 * wave(u * 4, z * 6, 99)))
    for x in (0.16, 1.0):
        k.plain(k.black, c, (x - 0.02, x + 0.02), (0.05, 0.405), (0.42, 0.426), FE * 1.3, skip="b")
        k.plain(k.black, c, (x - 0.02, x + 0.02), (0.436, 0.442), (0.0, 0.447), FE * 1.3, skip="d")
    k.plain(k.black, c, (0.53, 0.63), (0.28, 0.40), (0.42, 0.428), FE * 1.5, skip="b")
    k.solid(c, (0, 1.16), (0, 0.44), (0, 0.44))
    boot(k, c.on(0.19, 0.442, 0.17, turn=24), 0.32, vec(0.046, 0.028, 0.018), lean=-0.5)
    boot(k, c.on(0.27, 0.492, 0.17, turn=14).on(roll=-84), 0.32, vec(0.046, 0.028, 0.018), lean=0.4)
    tag(k, c.at(0.20, 0.70, 0.24), f.z)
    k.block(c, (0.66, 0.88), (0.438, 0.545), (0.10, 0.27), RED_ELM * 0.55, 0.006, m=k.gawood)
    strap(k, c, (0.76, 0.78), (0.095, 0.275), 0.546, 0.549, BRASS)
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
    pole_lamp(r, place(BOARD[0] - 0.25, 0, BOARD[1]))
    w = r.w["end"]
    b = w.f.on(w.at(2.60), 0, 0.20)
    bench(k, b, 3.3, 0.45, 0.30, HONEY_ * 0.55, (-1.2, -0.45, 0.3, 1.15), split=True)
    pelt(k, b.on(0.95, 0.45, 0.0), 0.66, 0.42, 0.09, vec(0.30, 0.215, 0.135))
    hat(k, b.on(-0.84, 0.452, -0.02, turn=30), 0.150, vec(0.060, 0.050, 0.040), crown=0.085, sag=0.05)
    beaker(k, b.on(-0.08, 0.45, 0.05, turn=140), base=CLAY * 0.85, full=0.3)
    score_board(r, w, w.at(3.55), 1.42)
    for u in (1.60, 2.45, 3.20):
        r.spot("sit", 4.74, 16.13, 180, (u - 0.15, 16.60), 0.45)
    r.spot("stand", BOARD[0] + 2.34, BOARD[1], 270)
    r.spot("stand", 3.65, 14.92, 0)
    r.spot("stand", 1.75, 14.92, 0)


def round_the_dice(r):
    """The stools stand as people pushed them back."""
    k = r.k
    u, v = DICE
    f = place(u, 0, v)
    dice_table(r, f)
    for x, z, high, rr, base, legs, kind, mended in ((1.20, 0.10, 0.50, 0.170, HONEY_ * 0.55, 3, "round", False), (0.47, 0.81, 0.47, 0.155, GREY * 0.70, 3, "round", True), (-0.40, 0.77, 0.52, 0.160, RED_ELM * 0.70, 4, "square", False), (-1.24, -0.12, 0.48, 0.175, DARK * 1.7, 3, "round", False)):
        stool(k, f.on(x, 0, z, turn=k.r.uniform(-30, 30)), high, rr, base, legs, kind, mended)
        if x == -1.24:
            drape(k, f.on(x, 0, z), rr, high, vec(0.085, 0.095, 0.115), k.wool)
        t = np.arctan2(z * 1.5, x)
        r.spot("sit", u + x + 0.45 * cos(t), v + z + 0.45 * sin(t), (270 - np.degrees(t)) % 360, (u + x, v + z), high)
    # On the side of the door a short bench, pulled out askew by the last who rose from it.
    b = f.on(0.02, 0, -0.85, turn=-6)
    bench(k, b, 1.22, 0.46, 0.27, GREY * 0.75, (-0.3, 0.3))
    for x in (-0.28, 0.32):
        r.spot("sit", u + x, v - 1.32, 0, (u + x, v - 0.85), 0.46)
    return f


def beside_the_cloth(r):
    k = r.k
    w = r.w["west"]
    hanging_cloth(r, w, w.at(FORTUNE) - 0.02, 2.43, 1.66, 1.60)
    f = place(1.06, 0, FORTUNE)
    tables_cask(r, f)
    stool(k, place(1.10, 0, FORTUNE - 0.74), 0.47, 0.16, RED_ELM * 0.55)
    stool(k, place(1.16, 0, FORTUNE + 0.76, 20), 0.46, 0.17, GREY * 0.62, 3, "round")
    r.spot("sit", 1.58, FORTUNE - 0.78, 0, (1.10, FORTUNE - 0.74), 0.47)
    r.spot("sit", 1.64, FORTUNE + 0.80, 180, (1.16, FORTUNE + 0.76), 0.46)


def by_the_fire(r):
    k, q = r.k, r.r
    f = place(BRAZIER[0], 0, BRAZIER[1])
    brazier(r, f)
    settle(r, place(3.05, 0, 12.02))
    hide(k, place(3.00, 0, 12.66, 4), 1.45, 0.72)
    for u in (2.70, 3.42):
        r.spot("sit", u, 12.60, 0, (u, 12.06), 0.46)
    # Charcoal in a basket, and a low stool with what is left of a supper.
    b = place(3.84, 0, 13.16)
    k.tint(k.plait, vec(0.19, 0.115, 0.05), 0.05)
    k.lathe(k.plait, b, [(0.145, 0), (0.17, 0.10), (0.185, 0.20), (0.195, 0.215), (0.185, 0.235), (0.17, 0.21), (0.155, 0.12)], 20)
    for j in range(50):
        a, s = q.uniform(0, 2 * pi), 0.128 * q.random() ** 0.5
        g = b.on(s * cos(a), 0.160 + 0.06 * (1 - s / 0.16) + q.uniform(0, 0.03), s * sin(a), turn=q.uniform(0, 180), pitch=q.uniform(30, 130))
        k.tint(k.clay, blend(vec(0.011, 0.010, 0.010), vec(0.060, 0.055, 0.050), q.random() ** 3), 0.25)
        long, e, n = q.uniform(0.016, 0.050), q.uniform(0.008, 0.023), int(q.integers(4, 7))
        cuts = q.uniform(0.65, 1.2, (2, n))
        skin(k.clay, [[g.at(e * c * cos(t), y + e * 0.5 * sin(t + j), e * c * sin(t)) for t, c in zip(round_about(n), row)] for y, row in zip((-long, long), cuts)], tones=[0.8, 1.1])
    k.drum(b, 0.19, (0, 0.30))
    s = place(2.28, 0, 13.62, 35)
    stool(k, s, 0.33, 0.15, DARK * 1.4)
    dish(k, s.on(-0.045, 0.33, -0.02), 0.062, vec(0.16, 0.10, 0.055))
    k.pole(s.at(-0.09, 0.345, -0.05), s.at(0.05, 0.352, 0.03), 0.0045, PALE * 0.9, k.gawood, 6, 0.8)
    beaker(k, s.on(0.075, 0.33, 0.045, turn=70), 0.036, 0.09, CLAY * 0.8, 0.4)


@of(CLEFT)
def settle(r, f, long=1.55):
    """A bench with a back as high as a child, so that the draught from the door goes over those who sit by the coals. X is its length."""
    k, q = r.k, r.r
    w = k.gawood
    dark = TARRED * 1.25
    for s in (-1, 1):
        x = s * long / 2
        # Each end is one board, with an arm that hands have rounded.
        ring = [(0.0, -0.24), (0.0, 0.22), (0.44, 0.22), (0.62, 0.245), (0.685, 0.20), (0.70, 0.02), (0.78, -0.10), (1.02, -0.16), (1.16, -0.20), (1.16, -0.25)]
        for e, d in ((0.021, 1), (-0.021, -1)):
            k.tint(w, dark, 0.06)
            ys = [(0.0, 0.22), (0.44, 0.22), (0.62, 0.245), (0.685, 0.20), (0.70, 0.02), (0.78, -0.10), (1.02, -0.16), (1.16, -0.20)]
            # Within it ends at the boards of the back. What lies behind them has no light.
            o = -0.25 if d * s > 0 else -0.212
            for (y0, z0), (y1, z1) in zip(ys, ys[1:]):
                z0, z1 = max(z0, o + 0.004), max(z1, o + 0.004)
                w.face([f.at(x + e, y0, o), f.at(x + e, y0, z0), f.at(x + e, y1, z1), f.at(x + e, y1, o)], f.x * d, [(o, -y0), (z0, -y0), (z1, -y1), (o, -y1)], tones=[0.8, 1.5 if y0 > 0.6 else 0.9, 1.5 if y1 > 0.6 else 0.9, 0.8])
        for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]):
            way = f.way(0, b - d, c - a) if (c - a) or (b - d) else f.y
            way = f.way(0, -(d - b), (c - a))
            way = way if way @ f.way(0, (a + c) / 2 - 0.5, (b + d) / 2 + 0.24) > 0 else -way
            w.face([f.at(x - 0.021, a, b), f.at(x + 0.021, a, b), f.at(x + 0.021, c, d), f.at(x - 0.021, c, d)], way, [(0, 0), (0.042, 0), (0.042, -0.2), (0, -0.2)], tones=[1.5 if a > 0.6 else 0.8] * 4)
    plank(k, f, (-long / 2 + 0.02, long / 2 - 0.02), (-0.22, 0.005), 0.45, 0.032, TARRED * 1.5, lambda x, z: 0.8 + 1.2 * np.exp(-((abs(x) - 0.36) / 0.2) ** 2))
    plank(k, f, (-long / 2 + 0.02, long / 2 - 0.02), (0.009, 0.225), 0.452, 0.032, TARRED * 1.6, lambda x, z: 0.8 + 1.5 * np.exp(-((abs(x) - 0.36) / 0.2) ** 2))
    n = 7
    for j in range(n):
        a, b = -long / 2 + 0.02 + (long - 0.04) * j / n, -long / 2 + 0.02 + (long - 0.04) * (j + 1) / n
        k.plain(w, f.on(0, 0, -0.235, pitch=0), (a + 0.0015, b - 0.0015), (0.06 + 0.012 * (j % 3), 1.10 + 0.02 * q.uniform(-1, 1)), (-0.010, 0.012), (DEEP * 0.95 if j != 2 else GREY * 0.30) * q.uniform(0.75, 1.15))
    k.beam(f.at(-long / 2 - 0.03, 1.13, -0.232), f.at(long / 2 + 0.03, 1.13, -0.232), 0.075, 0.05, TARRED * 1.8, m=w, chip=0.010, cut=0.5)
    k.beam(f.at(-long / 2, 0.30, 0.17), f.at(long / 2, 0.30, 0.17), 0.030, 0.16, dark, m=w, chip=0.006, cut=0.6)
    for y in (0.52, 0.98):
        k.beam(f.at(-long / 2, y, -0.212), f.at(long / 2, y, -0.212), 0.03, 0.07, dark, m=w, chip=0.005, cut=0.6)
    k.solid(f, (-long / 2 - 0.02, long / 2 + 0.02), (-0.25, 0.24), (0, 0.47))
    k.solid(f, (-long / 2 - 0.02, long / 2 + 0.02), (-0.26, -0.20), (0, 1.16))
    # What is over its back to dry, and what makes it softer.
    k.tint(k.wool, vec(0.098, 0.050, 0.036), 0.05)
    fallen(k.wool, f.on(0.40, 1.140, -0.229), gravity.over(5, 0.52, 0.50, 0.24, askew=0.20, gather=0.80, sag=0.004, edge=0.030, thick=0.012, bend=0.10), None, (17, 20), 0.0, 5, True)
    pelt(k, f.on(-0.34, 0.458, 0.0), 0.56, 0.42, 0.06, vec(0.235, 0.195, 0.135))


def hide(k, f, a=1.5, b=0.95):
    """The skin of a red and white ox on the floor, its hair along the back and worn off where feet are. Its edge has dried and curls."""
    seed = 913
    m = k.wool
    k.tint(m, vec(1, 1, 1), 0.0)
    rings, n = (0.0, 0.22, 0.40, 0.56, 0.70, 0.82, 0.92, 0.98, 1.0), 52
    def edge(t):
        # A neck, a tail, and four legs.
        legs = sum(0.27 * np.exp(-(((t - at + pi) % (2 * pi) - pi) / 0.25) ** 2) for at in (0.62, 2 * pi - 0.62, pi - 0.58, pi + 0.58))
        return 0.74 + legs + 0.20 * np.exp(-((t % (2 * pi) - pi) / 0.22) ** 2) + 0.16 * np.exp(-(min(t, 2 * pi - t) / 0.16) ** 2) + 0.03 * sin(5 * t + 1) + 0.035 * wave(5 * cos(t), 5 * sin(t), seed + 5) + 0.022 * wave(13 * cos(t), 13 * sin(t), seed + 8)
    def spot(s, t):
        e = edge(t) * s
        curl = smooth((s - 0.72) / 0.28) ** 2 * 0.011 * smooth(0.4 + 1.2 * wave(2.2 * cos(t), 2.2 * sin(t), seed + 6))
        return e * a / 2 * cos(t) * (1 - 0.3 * curl), 0.0045 + 0.006 * wave(5 * e * cos(t), 5 * e * sin(t), seed + 7) * (1 - s) + curl, e * b / 2 * sin(t) * 1.15 * (1 - 0.3 * curl)
    def tone(x, z, s):
        mark = smooth((wave(x * 2.3, z * 2.3, seed) + 0.25 * wave(x * 9, z * 9, seed + 1) + 0.10) * 7 + 0.5)
        c = blend(vec(0.175, 0.145, 0.103), vec(0.070, 0.031, 0.018), mark)
        c = blend(c, vec(0.13, 0.092, 0.058), 0.75 * smooth(wave(x * 3, z * 3, seed + 2) * 2 - 0.1) * (1 - s))
        return c * (0.92 + 0.28 * wave(x * 5, z * 4, seed + 3)) * (1.25 if s == 1.0 else 1.0)
    for s0, s1 in zip(rings, rings[1:]):
        for j in range(n):
            t0, t1 = 2 * pi * j / n, 2 * pi * (j + 1) / n
            four = [(s0, t0), (s1, t0), (s1, t1), (s0, t1)][1 if s0 == 0 else 0:]
            p = [spot(*e) for e in four]
            # The hair lies from the spine outward and back.
            m.face([f.at(*e) for e in p], f.y, [(z * 1.5 + 0.3 * x, x * 0.9) for x, _, z in p], tones=[tone(x, z, s) for (x, _, z), (s, _) in zip(p, four)])
    # Its flesh side, where the edge has curled up.
    k.tint(k.clay, vec(0.20, 0.145, 0.085), 0.05)
    for j in range(n):
        t0, t1 = 2 * pi * j / n, 2 * pi * (j + 1) / n
        p, q = spot(1.0, t0), spot(1.0, t1)
        if max(p[1], q[1]) > 0.016:
            k.clay.face([f.at(*p), f.at(*q), f.at(q[0] * 0.99, 0.002, q[2] * 0.99), f.at(p[0] * 0.99, 0.002, p[2] * 0.99)], f.way(p[0], 0, p[2]), [(0, 0)] * 4, tones=[1.0, 1.0, 0.35, 0.35])


def touches(k):
    """Where a foot stands on the floor, the light is worked out in small steps, so that it has a shadow."""
    feet = []
    for m in (k.gawood, k.black, k.oak, k.leather, k.plait):
        p = np.array(m.p)
        low = p[:, 1] - HOUSE.o[1]
        uv = np.stack([(p - HOUSE.o) @ HOUSE.x, (p - HOUSE.o) @ HOUSE.z], 1)
        u0, u1, v0, v1 = SPACE
        for q in uv[(low > -0.002) & (low < 0.035) & (uv[:, 0] > u0) & (uv[:, 0] < u1) & (uv[:, 1] > v0) & (uv[:, 1] < v1)]:
            if all(hypot(*(q - e)) > 0.18 for e in feet):
                feet.append(q)
    TOUCHES[:] = [(HOUSE.at(u, 0, v), 0.045, 0.085, "gaboard") for u, v in feet]


def litter(r):
    """What falls and is swept on Saturdays: rushes, shells of nuts, a die that nobody has found."""
    k, q = r.k, r.r
    u0, u1, v0, v1 = r.spec.box
    for _ in range(430):
        side = q.random()
        if side < 0.38:
            # Along the walls and under the tables they lie, and where people walk they do not.
            for _ in range(12):
                u, v = q.uniform(u0 + 0.05, u1 - 0.05), q.uniform(v0 + 0.05, v1 - 0.05)
                if q.random() > traffic(u, v) * 1.25:
                    break
        else:
            c = [(1.0, 13.7), (3.0, 15.6), (6.45, 13.6), (2.8, 16.5), (1.0, 11.2), (6.45, 10.9)][int(q.integers(6))]
            u, v = c[0] + q.normal(0, 0.24), c[1] + q.normal(0, 0.13)
            if not (u0 + 0.05 < u < u1 - 0.05 and v0 + 0.05 < v < v1 - 0.05):
                continue
        a, long = q.uniform(0, pi), q.uniform(0.04, 0.15)
        k.straw.brush = vec(0.110, 0.086, 0.052) * q.uniform(0.20, 0.75)
        d, w = vec(cos(a), 0, sin(a)) * long / 2, vec(-sin(a), 0, cos(a)) * q.uniform(0.0016, 0.0042)
        u, v = min(max(u, u0 + long / 2 + 0.01), u1 - long / 2 - 0.01), min(max(v, v0 + long / 2 + 0.01), v1 - long / 2 - 0.01)
        p, h = vec(u, 0.0030 + q.uniform(0, 0.002), v), 0.0
        k.straw.face([HOUSE.at(*e) for e in (p - d - w, p - d + w, p + d + w * 0.5 + UP * h, p + d - w * 0.5 + UP * h)], UP, [(0, 0)] * 4)
    for c, n in (((2.2, 16.35), 16), ((6.0, 14.6), 10), ((1.5, 14.1), 9), ((3.4, 10.55), 8), ((4.9, 15.9), 7)):
        for _ in range(n):
            g = place(c[0] + q.normal(0, 0.22), 0.002, c[1] + q.normal(0, 0.12), q.uniform(0, 360)).on(pitch=q.uniform(-40, 40))
            k.tint(k.clay, vec(0.17, 0.095, 0.045), 0.3)
            s = q.uniform(0.006, 0.010)
            k.lathe(k.clay, g, [(s, 0.002), (s * 0.8, s * 0.6), (0, s * 0.9)], 4)
    die(k, place(4.28, 0.0, 16.42, 25), 0.0155, 1, 0.6)
    penny(k, place(7.72, 0.0, 12.72), face=1, base=vec(0.5, 0.42, 0.32))


def make(r):
    k = r.k
    for name, (where, metres) in PARTS.items():
        k.batches[name] = Patch(k, where, metres)
    k.batches["gawood"] = Grain(1.0, k)
    floor(r)
    overhead(r)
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
    more(r)
    horns(r, post.on(0.112, 2.02 - 0.06, 0.0, turn=90))
    standing_cask(r, place(4.74, 0, 12.84, 20))
    dropped(r)
    left_about(r)
    lies_about(r)
    up_there(r)
    fallen_plaster(r)
    litter(r)
    w = r.w["front"]
    horn_lantern(r, w.f, w.at(5.02), 2.40)
    gleam(r)
    touches(k)
    one_wood(r)
    rubbed(k.gawood)
    smoke(r)


# Where the eye is, where it looks, and the angle from top to bottom: U, height over the floor, V.
VIEWS = dict(
    seat=((7.80, 1.72, 15.76), (4.2, 0.55, 13.0), 72),
    dice=((7.55, 1.62, 12.55), (6.15, 0.75, 13.9), 60), board=((5.55, 1.60, 15.05), (1.9, 0.75, 15.8), 62), merels=((2.05, 1.55, 11.9), (0.85, 0.85, 11.05), 62),
    wheel=((3.0, 1.55, 14.3), (0.5, 1.45, 13.7), 62), ede=((5.9, 1.60, 14.55), (8.45, 1.05, 15.95), 66), casks=((6.1, 1.58, 12.3), (6.45, 1.0, 10.0), 66),
    east=((6.2, 1.60, 12.0), (8.86, 1.1, 13.6), 66), fire=((4.35, 1.55, 14.45), (2.9, 0.5, 13.1), 62), pledge=((6.0, 1.58, 14.9), (6.2, 1.15, 16.8), 68))
