"""The dancing floor of the Hungry Ox.

In the late summer, at Marenstide, the Dry Race was danced in here, and the bets were settled. That is why the poles of the
boat hang on the wall with ribbons on them, and why the garlands are brown: nobody has taken them down. The tables that
stood here lean in the corner. In the middle the boards are pale where the ring goes round.

Its pictures are its own (`paint_dance.py`): sawn boards, hewn oak, old lime, and one with the painted cloth and a small
ground for everything else.
"""
from contextlib import contextmanager
from math import atan2, ceil, cos, degrees, hypot, pi, sin

import numpy as np

import drape
import grain
import pictures
from loft import candle
from room import reveal, spans
from shell import *  # noqa: F403
from works import Batch, Marked

for name_, metres_ in (("daboard", 2.0), ("dalime", 3.0)):
    pictures.add(name_, metres_)
# What is hewn and what is limed has pictures of its own here, in the colours that the brushes of the kit stand for.
OAK = vec(0.300, 0.246, 0.192)
pictures.KINDS["oak"] = ("board", OAK / pictures.even("board"))
pictures.KINDS["strip"] = ("daboard", None)
pictures.KINDS["hewn"] = ("oak", OAK / pictures.even("oak"))
pictures.KINDS["plaster"] = ("dalime", vec(0.390, 0.330, 0.244) / pictures.even("dalime"))
pictures.FILES["dastuff"] = "ox_dastuff"
# The grounds in the lower half of that picture, each so many metres wide. Those with a name of `ox_bake.THIN` are
# seen from both sides.
CELLS = dict(cloth=(0, 0.30), linen=(1, 0.28), clay=(2, 0.40), turned=(3, 0.42), skin=(4, 0.32), iron=(5, 0.30), straw=(6, 0.16), rope=(1, 0.10), wax=(7, 0.20))
GREY = 0.30  # What they give back themselves.
OLD = {name: pictures.KINDS[name][1] for name in ("iron", "rope", "cloth", "wax") if name in pictures.KINDS}
for name_ in CELLS:
    pictures.KINDS[name_] = ("dastuff", np.asarray(OLD.get(name_, (1, 1, 1)), float) / GREY)
pictures.KINDS["cloth"] = ("dastuff", np.ones(3) / GREY)
pictures.KINDS["sacking"] = ("dastuff", (1, 1, 1))  # The painted cloth.

# The middle of the ring.
MID = (4.45, 22.55)
GIRDERS = (18.34, 21.42, 24.52)
LOW = 2.60  # The underside of a girder.
STAGE = (1.25, 5.85, 17.0, 18.66, 0.24)

WASH, EARTH = vec(0.60, 0.495, 0.345), vec(0.30, 0.100, 0.055)
MADDER, WELD, WOAD, FLAX, MOSS = vec(0.30, 0.088, 0.062), vec(0.43, 0.31, 0.115), vec(0.095, 0.140, 0.205), vec(0.46, 0.40, 0.30), vec(0.13, 0.15, 0.075)
RIBBONS = (MADDER, WELD, WOAD, FLAX, MOSS)
TIMBER = TIMBER * vec(0.90, 0.95, 1.04)  # Smoked grey.
DARK = TIMBER * 0.85
WORN = WORN * vec(0.86, 0.98, 1.16)  # What hands and wet have greyed, and not the orange of new wood.
# No pine, ash or elm in what stands here, but where it is asked for: their broad figure looks like paper on a small thing.
grain.THINGS = np.array((3, 4, 2, 0, 2, 2, 0, 0))
IRON = vec(2.7, 2.4, 2.2)  # Brown from the hands and the damp, and not black.
CLAY, GREYWARE = vec(0.205, 0.118, 0.074), vec(0.175, 0.150, 0.118)
WAX_ = vec(0.72, 0.62, 0.42)


class Skin(Marked):
    """One of the grounds of `dastuff`. It goes to and fro over its square, so that no piece meets an edge."""

    def __init__(self, cell, metres, kit):
        super().__init__(metres, kit)
        self.corner = (cell % 4 / 4, 0.5 + cell // 4 / 4)

    def face(self, points, normal, uv, normals=None, tones=None):
        q = self.shift * 7 + np.asarray(uv, float) / self.tile
        q = 1 - np.abs(q % 2 - 1)
        q = np.asarray(self.corner) + (0.02 + 0.96 * q) / 4
        shift, tile, self.shift, self.tile = self.shift, self.tile, np.zeros(2), 1.0
        super().face(points, normal, q, normals, tones)
        self.shift, self.tile = shift, tile


class Strip(Marked):
    """`k.strip`, what people walk and sit on: one of the seven boards of `daboard`. Its middle lies where the X of the picture is nothing."""

    wide = 0.28

    def face(self, points, normal, uv, normals=None, tones=None):
        q = np.asarray(uv, float)
        most = np.abs(q[:, 0]).max()
        by = min(1.0, 0.094 / max(most, 1e-6))
        strip = int(self.shift[0] * 7) % 7
        shift, tile = self.shift, self.tile
        q = np.stack([(strip + 0.5) / 7 + q[:, 0] * by / 1.9, shift[1] + q[:, 1] / 1.9], 1)
        self.shift, self.tile = np.zeros(2), 1.0
        super().face(points, normal, q, normals, tones)
        self.shift, self.tile = shift, tile


class Sawn:
    """`k.sawn`: boards and planks. They are of the same eight kinds of wood as `k.oak` and lie in its mesh, and their brush is what they
    give back."""

    def __init__(self, oak):
        self.__dict__["oak"] = oak

    def __getattr__(self, name):
        return self.oak.brush * OAK if name == "brush" else getattr(self.oak, name)

    def __setattr__(self, name, value):
        setattr(self.oak, name, np.asarray(value, float) / OAK if name == "brush" else value)


class Whole(Marked):
    """What is laid on a picture as it is told."""

    def face(self, points, normal, uv, normals=None, tones=None):
        self.shift, self.brush = np.zeros(2), np.ones(3)
        super().face(points, normal, uv, normals, tones)


@contextmanager
def hewn(k):
    """In here `k.oak` is the timber that somebody squared with an axe: dark, split and full of knots, with the picture `ox_oak`."""
    own = k.batches["oak"]
    k.batches["oak"] = k.batches["hewn"]
    try:
        yield
    finally:
        k.batches["oak"] = own


def skins(k):
    for name, (cell, metres) in CELLS.items():
        k.batches[name] = Skin(cell, metres, k)
    k.batches["sacking"] = Whole(1.0, k)
    k.batches["strip"], k.batches["hewn"] = Strip(2.0, k), Marked(k.oak.tile, k)
    k.sawn = Sawn(k.oak)


# ------------------------------------------------------------------------------------------------------------ the tools
def sheet(m, g, uv, tones=None, towards=None):
    """A soft piece by its points in rows, with the light going round its folds."""
    g = np.asarray(g, float)
    di, dj = np.gradient(g, axis=0), np.gradient(g, axis=1)
    n = np.cross(di, dj)
    n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
    if towards is not None and (n.reshape(-1, 3) @ np.asarray(towards, float)).sum() < 0:
        n = -n
    for i in range(g.shape[0] - 1):
        for j in range(g.shape[1] - 1):
            c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            m.face([g[q] for q in c], sum(n[q] for q in c), [uv(*q) for q in c], [n[q] for q in c], None if tones is None else [tones(*q) for q in c])


def ribbon(k, p, long, wide, colour, turn=None, n=6, blow=0.05, m=None):
    """A strip of cloth that hangs by its end, limp, with a crease along it and its end torn."""
    r = k.r
    turn = r.uniform(0, 2 * pi) if turn is None else turn
    a, twist, phase = vec(cos(turn), 0, sin(turn)), r.choice((-1, 1)) * r.uniform(1.8, 6.5), r.uniform(0, 6)
    blow = blow * 1.15  # There is no wind in here.
    out = vec(-sin(turn), 0, cos(turn))
    m = m or k.linen
    grey = r.uniform(0.25, 0.60)  # Smoke, sun and last year's rain.
    k.tint(m, (colour * (1 - grey) + vec(0.17, 0.14, 0.10) * grey) * r.uniform(0.7, 1.05), 0.10)
    long = long * r.uniform(0.6, 1.25)
    wide = wide * r.uniform(0.55, 0.95)
    crease, torn = r.uniform(0.25, 0.75), r.uniform(-0.25, 0.25)
    rows = []
    for j in range(n + 1):
        t = j / n
        q = np.asarray(p, float) - UP * long * t + out * blow * sin(phase + 4 * t) * t ** 0.5 * (1 - 0.5 * t) + a * blow * 0.5 * sin(phase * 2 + 3 * t) * t
        b, c = a * cos(twist * t) + out * sin(twist * t), out * cos(twist * t) - a * sin(twist * t)
        half = wide / 2 * (0.62 + 0.38 * min(1.0, t * 3)) * (1 + 0.10 * sin(7 * t + phase))
        deep = half * (1.1 - 0.5 * t) * sin(phase + 2.2 * t)
        cut_ = UP * wide * torn if j == n else 0
        rows.append([q - b * half * 0.8, q + b * half * (crease - 0.5) + c * deep, q + b * half * 0.8 + cut_])
    sheet(m, rows, lambda i, j: (j * wide / 2, i * long / n), lambda i, j: (1.08 - 0.30 * i / n) * (0.84 if j == 1 else 1.0))


def bow(k, p, colour, size=0.07, turn=0.0, tails=(0.3, 0.22), wide=0.026):
    """Two loops, a knot and the ends."""
    x, z = vec(cos(turn), 0, sin(turn)), vec(-sin(turn), 0, cos(turn))
    m = k.linen
    for s in (-1, 1):
        k.tint(m, colour, 0.10)
        rows = []
        for j in range(7):
            a = 2 * pi * j / 6
            q = np.asarray(p, float) + x * s * size * (0.5 - 0.5 * cos(a)) * 1.05 + UP * size * (0.34 * sin(a) - 0.16 * (1 - cos(a))) + z * 0.012
            rows.append([q - z * wide / 2, q + z * wide / 2])
        sheet(m, rows, lambda i, j: (j * wide, i * 0.03))
    for s, long in zip((-1, 1), tails):
        ribbon(k, np.asarray(p, float) + x * s * 0.008, long, wide, colour, turn + 0.25 * s, 6, 0.03)
    k.tint(m, colour * 0.8, 0.05)
    f = HOUSE.on()
    f.o = np.asarray(p, float) - UP * 0.013
    k.lathe(m, f, [(0.006, -0.008), (0.015, 0.006), (0.014, 0.020), (0.004, 0.030)], 6)


def leaf_at(k, p, way, long, wide, colour, fold=0.25, lobes=False):
    """A dry leaf on its stalk, folded along its middle."""
    m, r = k.straw, k.r
    way = unit(way)
    side = np.cross(way, UP if abs(way[1]) < 0.9 else vec(1, 0, 0))
    side = unit(side * cos(r.uniform(-0.9, 0.9)) + np.cross(side, way) * r.uniform(-0.9, 0.9))
    up = np.cross(side, way)
    up = up if up[1] > 0 else -up
    m.brush, m.shift = colour, r.uniform(0, 1, 2)
    p = np.asarray(p, float)
    tip, curl = p + way * long - up * long * r.uniform(-0.1, 0.35), up * wide * fold
    belly = p + way * long * r.uniform(0.36, 0.56)
    for s in (-1, 1):
        e = belly + side * s * wide / 2 + curl
        if lobes:  # Near the eye it has its three points.
            e, n_ = p + way * long * 0.30 + side * s * wide / 2 + curl, p + way * long * 0.50 + side * s * wide * 0.20 + curl * 0.5
            m.face([p, e, n_], up, [(0, 0), (long * 0.3, s * wide / 2), (long * 0.5, 0)], [up - side * s * 0.5] * 3, [0.75, 1.0, 0.85])
            m.face([p, n_, tip], up, [(0, 0), (long * 0.5, s * wide / 2), (long, 0)], [up - side * s * 0.3] * 3, [0.75, 0.95, 0.85])
            continue
        m.face([p, e, tip], up, [(0, 0), (long * 0.45, s * wide / 2), (long, 0)], [up - side * s * 0.5] * 3, [0.75, 1.0, 0.85])


IVY = (vec(0.125, 0.130, 0.060), vec(0.155, 0.148, 0.066), vec(0.105, 0.118, 0.058), vec(0.190, 0.160, 0.074))
DRY = (vec(0.245, 0.162, 0.080), vec(0.30, 0.188, 0.095), vec(0.195, 0.138, 0.076), vec(0.34, 0.215, 0.115), vec(0.150, 0.112, 0.064))
PETALS = (vec(0.215, 0.105, 0.075), vec(0.33, 0.235, 0.105), vec(0.36, 0.30, 0.205), vec(0.165, 0.095, 0.095))


def flower(k, p, way, size, colour):
    m = k.straw
    k.tint(m, colour, 0.18)
    f = frame_to(p, way)
    k.lathe(m, f, [(size * 0.25, -size * 0.5), (size, size * 0.1), (0.0, size * 0.32)], 5)


def frame_to(p, way):
    """A frame at a place, with its Y along `way`."""
    f = HOUSE.on()
    y = unit(np.asarray(way, float))
    x = unit(np.cross(y, vec(0.31, 0.2, 0.93) if abs(y[1]) > 0.8 else UP))
    f.o, f.x, f.y, f.z = np.asarray(p, float), x, y, np.cross(x, y)
    return f


def hang(a, b, drop, n):
    """A line that hangs between two places."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    return [a + (b - a) * t - UP * drop * 4 * t * (1 - t) for t in np.linspace(0, 1, n + 1)]


def bay(k, p, way, face, long, wide, colour):
    """A bay leaf gone dry: long and round, folded a little along its rib, with its tip bent. It turns its `face` outwards."""
    m, r = k.straw, k.r
    way = unit(way)
    side = unit(np.cross(way, face) + 1e-6)
    face = np.cross(side, way)
    roll = r.uniform(-0.55, 0.55)
    side, face = side * cos(roll) + face * sin(roll), face * cos(roll) - side * sin(roll)
    m.brush, m.shift = colour, r.uniform(0, 1, 2)
    p, bend, fold = np.asarray(p, float), long * r.uniform(-0.05, 0.30), wide * r.uniform(0.05, 0.30)
    tip = p + way * long - face * bend
    for s in (-1, 1):
        a, b = p + way * long * 0.27 + side * s * wide * 0.46 + face * fold, p + way * long * 0.66 + side * s * wide * 0.43 + face * (fold - bend * 0.4)
        n = face - side * s * 0.45
        for q, uv, t in (((p, a, b), ((0, 0), (0.27, 0.46 * s), (0.66, 0.43 * s)), (0.66, 0.95, 1.05)), ((p, b, tip), ((0, 0), (0.66, 0.43 * s), (1, 0)), (0.66, 1.05, 0.90))):
            m.face(list(q), n, [(x * long, y * wide) for x, y in uv], [n] * 3, list(t))


def garland(k, points, dense=30, leaf=0.055, flowers=0.07, bare=0.22, twigs=0.018, lobes=True):
    """Sprigs of bay and box, laid along a cord one over the foot of the next and bound with straw, half a year old. Here and there
    it has dropped its leaves, and the stalks are left."""
    r = k.r
    long, phase = [0.0], r.uniform(0, 6)
    for a, b in zip(points, points[1:]):
        long.append(long[-1] + float(np.linalg.norm(b - a)))
        k.pole(a, b, 0.005, HEMP * 0.55, k.rope_batch, 3, 1.0, ends=False)

    def spot(s):
        j = min(max(int(np.searchsorted(long, s)) - 1, 0), len(points) - 2)
        return points[j] + (points[j + 1] - points[j]) * ((s - long[j]) / (long[j + 1] - long[j])), unit(points[j + 1] - points[j])

    gap = [(c, c + r.uniform(0.07, 0.26)) for c in r.uniform(0, long[-1], int(round(long[-1] * bare * 2.6)))]
    full = lambda s: (0.16 if any(c < s < d for c, d in gap) else 1.0) * (0.62 + 0.38 * sin(s * 9 + phase) * sin(s * 3.7 + 2 * phase))
    cuts = np.linspace(0.01, long[-1] - 0.01, max(2, int(long[-1] / 0.16)))
    for a, b in zip(cuts, cuts[1:]):  # The stalks of them all, in the shade under the leaves.
        ra, rb = (0.006 + twigs * 0.42 * full(e) * r.uniform(0.8, 1.2) for e in (a, b))
        green = min(1.0, full((a + b) / 2) * 1.4)
        k.pole(spot(a)[0], spot(b)[0], ra, (IVY[2] * vec(1.0, 0.86, 0.80) * green + DRY[4] * (1 - green)) * r.uniform(0.30, 0.55), k.straw, 4, rb / ra, ends=False, spread=0.2)
    s, turn = 0.015, r.uniform(0, 6)
    while s < long[-1] - 0.03:
        p, along = spot(s)
        side = unit(np.cross(along, UP) + 1e-6)
        over = np.cross(side, along)
        some = full(s)
        turn += 2.4 + r.uniform(-0.5, 0.5)
        out = side * cos(turn) + over * sin(turn)
        step = 1.60 / dense
        if r.random() < some * 1.25:
            # One sprig dried as one: its leaves have a tone together.
            old = r.random()
            tone = (IVY[int(r.integers(4))] * 1.12 if old < 0.70 else DRY[int(r.integers(5))] * 0.95) * r.uniform(0.70, 1.25)
            reach = leaf * r.uniform(1.5, 2.6)
            way = unit(along * 0.95 + out * r.uniform(0.25, 0.60) - UP * r.uniform(0.0, 0.35))
            wing = unit(np.cross(way, out))
            count = int(r.integers(4, 6))
            for j in range(count):
                t = (j + 0.6) / count
                last = j == count - 1
                e = 0 if last else (1 if j % 2 else -1)
                foot_ = p + out * 0.006 + way * reach * t * 0.72 - UP * reach * 0.12 * t * t
                size = leaf * r.uniform(1.00, 1.55) * (1.05 - 0.25 * t)
                if r.random() < 0.10:
                    continue
                bay(k, foot_, way * (1.0 if last else 0.72) + wing * e * r.uniform(0.45, 0.85) + out * r.uniform(-0.10, 0.30) - UP * r.uniform(0.0, 0.35), out + UP * 0.25, size, size * r.uniform(0.36, 0.50), tone * r.uniform(0.80, 1.22))
            if r.random() < 0.35:
                k.pole(p, p + way * reach * 0.9, 0.0018, DRY[4] * r.uniform(0.6, 1.1), k.straw, 3, 0.5, ends=False)
        elif r.random() < 0.5:  # A bare twig.
            k.pole(p, p + unit(along * 0.9 + out * 0.6 - UP * 0.2) * r.uniform(0.04, 0.10), 0.0020, DRY[int(r.integers(5))] * r.uniform(0.5, 1.2), k.straw, 3, 0.4, ends=False)
        if r.random() < flowers * 0.8 and some > 0.3:
            out_ = unit(out - UP * 0.4)
            flower(k, p + out_ * 0.036, out_, r.uniform(0.014, 0.024), PETALS[int(r.integers(4))] * r.uniform(0.6, 1.1))
        s += step * r.uniform(0.75, 1.25)


def nail(k, p, size=0.008, colour=IRON * 1.1):
    """The head of a nail in the floor."""
    a = k.r.uniform(0, pi)
    k.iron.brush, k.iron.shift = colour * k.r.uniform(0.5, 1.7), k.r.uniform(0, 1, 2)
    k.iron.face([p + vec(cos(a + e), 0, sin(a + e)) * size * k.r.uniform(0.8, 1.2) for e in (0, pi / 2, pi, 3 * pi / 2)], UP, [(0, 0), (0.01, 0), (0.01, 0.01), (0, 0.01)])


def mug(k, f, r=0.042, high=0.115, kind="staves", handle=True, tone=None):
    """What one drinks from: a mug of staves with withies, one of clay, or one turned from a block."""
    if kind == "clay":
        k.tint(k.clay, CLAY * 1.2 if tone is None else tone, 0.15)
        k.lathe(k.clay, f, [(r * 0.78, 0), (r * 1.06, high * 0.35), (r * 0.94, high * 0.8), (r, high), (r * 0.88, high * 0.985), (r * 0.82, high * 0.6), (0, high * 0.5)], 9)
        m, base = k.clay, CLAY * 1.1 if tone is None else tone
    else:
        base = vec(0.30, 0.185, 0.095) if tone is None else tone
        k.tint(k.turned, base, 0.18)
        k.lathe(k.turned, f, [(r * 1.04, 0), (r * 0.95, high), (r * 0.82, high * 0.985), (r * 0.80, high * 0.45), (0, high * 0.4)], 9)
        m = k.turned
        if kind == "staves":
            for y in (0.16, 0.74):
                k.tint(k.turned, base * 0.55, 0.1)
                rr = r * (1.04 - 0.09 * y) + 0.003
                k.lathe(k.turned, f, [(rr, high * y - 0.006), (rr, high * y + 0.006)], 8)
    if handle:
        p = [f.at(r * 0.92 + r * 0.72 * sin(pi * t), high * (0.80 - 0.58 * t), 0) for t in np.linspace(0, 1, 5)]
        for a, b in zip(p, p[1:]):
            k.pole(a, b, r * 0.15, base * 0.9, m, 3, 1.0, ends=False, spread=0.02)


# The woods, as what they give back: what was cheap, what was good, what was at hand.
PINE, ELM, ASH, BEECH, OLD, TAR = vec(0.345, 0.265, 0.170), vec(0.225, 0.172, 0.122), vec(0.370, 0.300, 0.205), vec(0.300, 0.195, 0.120), vec(0.125, 0.082, 0.052), vec(0.088, 0.073, 0.060)


def plank(k, f, x, z, y, thick=0.045, wood=ELM, wane=0.0, parts=6, worn=(), dirty=0.35, m=None):
    """A plank that lies, with its edges worn round and, if it is `wane`, the edge of the tree at its front. `worn` are
    places along it where many have sat. Towards its edges and ends it is darker by `dirty`."""
    m, r = k.sawn if m is None else m, k.r
    k.tint(m, wood, 0.10)
    seed = int(r.integers(1 << 20))
    xs = np.linspace(x[0], x[1], parts + 1)
    if x[1] - x[0] > 0.5 and dirty:
        xs = np.array([x[0], x[0] + 0.07, *xs[1:-1], x[1] - 0.07, x[1]])
    mine = [q for q in ((HOUSE.at(c_, h_, d_) - f.o) for c_, d_, _, _, h_, _ in FEET) if abs(q @ f.y - y) < 0.04]
    mine = [q @ f.x for q in mine if z[0] - 0.1 < q @ f.z < z[1] + 0.1 and x[0] < q @ f.x < x[1]]
    if mine:
        xs = np.array(sorted({*xs, *(float(np.clip(q + e, x[0], x[1])) for q in mine for e in (-0.10, 0.0, 0.10))}))
    shut = (lambda a, g: under_foot((f.at(a, 0, g) - HOUSE.o) @ HOUSE.x, (f.at(a, 0, g) - HOUSE.o) @ HOUSE.z, (f.at(a, y, g) - HOUSE.o) @ HOUSE.y)) if mine else (lambda a, g: 1.0)
    edge = lambda a: z[1] + (wane * float(noise([(a * 2.2, 0, 0)], seed)[0]) if wane else 0)
    sat = lambda a: sum(np.exp(-(((a - w) / 0.20) ** 2)) for w in worn)
    dip = lambda a: -0.006 * sum(np.exp(-(((a - w) / 0.16) ** 2)) for w in worn)
    end = lambda a: 1 - dirty * (1 if dirty and min(a - x[0], x[1] - a) < 0.03 else 0)
    cloudy = lambda a: 1 + 0.20 * float(noise([(a * 1.9, 0.4, 0.2)], seed + 1)[0])
    c, mid = min(0.012, thick / 3), (z[0] + z[1]) / 2
    for a, b in zip(xs, xs[1:]):
        rows = lambda q: [(z[0], y - thick), (z[0], y - c + dip(q)), (z[0] + c, y + dip(q)), ((z[0] + edge(q)) / 2, y + dip(q) * 1.6), (edge(q) - c, y + dip(q)), (edge(q), y - c * 1.4 + dip(q)), (edge(q) - wane * 0.3, y - thick)]
        ra, rb = rows(a), rows(b)
        for j in range(len(ra)):
            k0, k1 = j, (j + 1) % len(ra)
            p, q = ra[k0], ra[k1]
            way = [(-1, 0), (-1, 1), (0, 1), (0, 1), (1, 1), (1, 0), (0, -1)][j]
            # The flat is pale in its middle where it is used, dark along its edges; the front is rubbed by legs.
            tone = lambda i, e: cloudy(e) * end(e) * ((1 + 0.10 * (not worn) + 0.62 * sat(e)) if i == 3 else (1 - dirty * 0.7 + 0.35 * sat(e)) if i in (2, 4) else (0.62 + 0.25 * sat(e)) if i in (1, 5) else 0.45)
            over = lambda g: (g[0] - mid) + (0.0 if way[1] else (y - g[1]) * (1 if g[0] < mid else -1))
            m.face([f.at(a, p[1], p[0]), f.at(a, q[1], q[0]), f.at(b, rb[k1][1], rb[k1][0]), f.at(b, rb[k0][1], rb[k0][0])], f.way(0, way[1], way[0]),
                   [(over(p), -a), (over(q), -a), (over(q), -b), (over(p), -b)], tones=[tone(k0, a) * shut(a, p[0]), tone(k1, a) * shut(a, q[0]), tone(k1, b) * shut(b, q[0]), tone(k0, b) * shut(b, p[0])])
    for a, s in ((x[0], -1), (x[1], 1)):  # The ends, where the saw went across.
        k.tint(k.oak, wood / OAK * 0.52, 0.05)
        ring = rows(a)
        k.oak.face([f.at(a, q[1], q[0]) for q in ring], f.x * s, [(q[1] * 3, q[0] * 0.5) for q in ring])


def seats(r, f, xs, high, out=0.50):
    """Somebody can sit at each of these places along a bench."""
    for x in xs:
        p, q = (HOUSE_AT(f.at(x, 0, z)) for z in (0.0, out))
        looks = degrees(atan2(f.z @ HOUSE.x, f.z @ HOUSE.z))
        r.spot("sit", q[0], q[1], looks, seat=p, high=high)


HOUSE_AT = lambda p: (float((p - HOUSE.o) @ HOUSE.x), float((p - HOUSE.o) @ HOUSE.z))


# ------------------------------------------------------------------------------------------------------------ the shell
# Everything that stands on boards: from where to where, and how thick. Dirt gathers round it and the light does not come in under it.
FEET = []


def foot(p, size, q=None):
    a, b = (np.asarray(e, float) - HOUSE.o for e in (p, p if q is None else q))
    FEET.append((a @ HOUSE.x, a @ HOUSE.z, b @ HOUSE.x, b @ HOUSE.z, a @ HOUSE.y, size))


def near_feet(u, v, y=0.0):
    """How far it is from a place on the boards to the nearest foot."""
    best = 9.0
    for a, b, c, d, h, size in FEET:
        if abs(h - y) < 0.04:
            long = (c - a) ** 2 + (d - b) ** 2
            t = min(1.0, max(0.0, ((u - a) * (c - a) + (v - b) * (d - b)) / long)) if long else 0.0
            best = min(best, hypot(u - a - (c - a) * t, v - b - (d - b) * t) - size)
    return best


def under_foot(u, v, y=0.0):
    d = near_feet(u, v, y)
    return 1 - 0.90 * float(np.exp(-((max(d, 0.0) / 0.085) ** 1.2))) if d < 0.4 else 1.0


def worn(u, v):
    """How much a place on the floor has been danced on, 0 to 1: a path as wide as two people where the ring goes, and the ways in."""
    d, a = hypot(u - MID[0], v - MID[1]), atan2(v - MID[1], u - MID[0])
    d -= 0.10 * sin(2 * a + 0.8) + 0.05 * sin(5 * a)  # Nobody dances in a circle that is quite round.
    ring = (0.62 + 0.38 * np.exp(-((abs(d - 1.85) / 0.60) ** 2))) / (1 + np.exp((d - 2.60) / 0.16))
    way = lambda v0: 0.85 * np.exp(-(((u - 8.5) / 1.3) ** 4) - (abs(v - v0) / 0.75) ** 3)
    return float(min(1.0, max(ring, way(19.9), way(26.0))))


# The windows, and which way one looks from them.
LIT = ((0.45, 22.58, 1, 0), (7.55, 27.55, 0, -1), (3.67, 27.55, 0, -1))


def boards(r):
    k, rng = r.k, r.r
    u0, u1, v0, v1 = r.spec.box
    m, n, seed = k.daboard, 29, 77
    dirt, pale, tread = vec(0.078, 0.056, 0.040), vec(0.330, 0.282, 0.224), vec(0.225, 0.174, 0.127)
    spilt = [(rng.uniform(u0 + 0.6, u1 - 0.5), rng.uniform(19.0, v1 - 0.5), rng.uniform(0.08, 0.20), rng.uniform(0.25, 0.5)) for _ in range(16)]
    spilt = [q for q in spilt if hypot(q[0] - MID[0], q[1] - MID[1]) > 2.5]
    let_in = {13: (24.72, 25.36), 20: (20.66, 21.40)}  # Short pieces where a board was rotten.
    k.tint(m, vec(1, 1, 1), 0.0)
    nails = []
    share = np.cumsum([0.0, *np.random.default_rng(12).choice((0.62, 0.78, 0.95, 1.05, 1.2, 1.34), n)])
    for j in range(n):
        a, b = (u0 + (u1 - u0) * share[j + e] / share[-1] for e in (0, 1))
        cuts = [v0]
        while cuts[-1] < v1 - 1.5:
            cuts.append(min(v1, v0 + 0.3 + 0.72 * round((cuts[-1] - v0 - 0.3 + rng.uniform(1.9, 4.4)) / 0.72)))
        cuts[-1] = v1
        if j in let_in:
            cuts = sorted({*(q for q in cuts if not let_in[j][0] - 0.5 < q < let_in[j][1] + 0.5), *let_in[j]})
        for c, d in zip(cuts, cuts[1:]):
            strip, flip, own, hard = int(rng.integers(7)), rng.random() < 0.5, rng.uniform(0.82, 1.14), rng.uniform(0.80, 1.12)
            new = j == 9 and c < 24.6 < d or j == 21 and c < 20.3 < d or c == let_in.get(j, (0,))[0]  # One that broke under them was made good last autumn.
            own = 1.0 if new else own
            warm = vec(1 + rng.uniform(-0.02, 0.02), 1, 1 + rng.uniform(-0.03, 0.03))
            y, g, off = -rng.uniform(0, 0.005), 0.0022, rng.uniform(0, 1)
            s0, s1 = ((strip + e) / 7 for e in ((0.985, 0.015) if flip else (0.015, 0.985)))
            way, slip = 1 if rng.random() < 0.5 else -1, rng.normal(0, 0.16)
            parts = max(1, round((d - c) / 0.27))

            def tone(u, v):
                w = hard * worn(u, MID[1] + (v - MID[1]) * (1 + slip * 0.4)) * (0.95 + 0.30 * float(noise([(j * 5.3, 0.2, v * 1.1)], seed)[0])) + 0.08 * float(noise([(j * 4.1, 0.9, v * 1.9)], seed + 2)[0])
                near = min(u - u0, u1 - u, v - v0, v1 - v)
                base = tread + (pale - tread) * np.clip(w, 0, 1)
                base = base + (dirt - base) * 0.75 * max(0.0, 1 - near / 0.95)
                for u2, v2, du, dv in LIT:  # Before the windows a hundred summers have bleached it.
                    far, off_ = (u - u2) * du + (v - v2) * dv, (u - u2) * dv - (v - v2) * du
                    base = base + (vec(0.440, 0.395, 0.325) - base) * 0.30 * np.exp(-(((far - 1.05) / 0.60) ** 2) - (off_ / (0.42 + 0.16 * max(0.0, far))) ** 2)
                # What was spilt and trodden in goes over the boards as it will, and least where they dance.
                grime = 0.46 * float(noise([(u * 2.0, 0.3, v * 0.9)], seed + 5)[0]) + 0.50 * float(noise([(u * 4.6, 0.8, v * 2.1)], seed + 6)[0])
                base = base + (dirt * 1.25 - base) * min(0.72, max(0.0, grime * 2.1 - 0.06)) * (1 - 0.66 * min(1.0, max(0.0, w)))
                for u2, v2, s2, much in spilt:
                    base = base * (1 - much * np.exp(-((hypot(u - u2, (v - v2) * 0.8) / s2) ** 4)))
                if new:
                    base = vec(0.262, 0.213, 0.158) * (1 - 0.35 * max(0.0, 1 - near / 0.75)) * (1 - 0.5 * max(0.0, grime))
                return under_foot(u, v) * base * own * warm * (1 + 0.08 * float(noise([(u * 0.9, 0.7, v * 0.9)], seed + 1)[0]))

            for i in range(parts):
                p, q = (c + g + (d - c - 2 * g) * (i + e) / parts for e in (0, 1))
                f = lambda v: off + way * (v - c) / 1.9
                keep = m.shift
                m.shift, m.tile = np.zeros(2), 1.0
                dark = np.array([[under_foot(u, v) for v in np.linspace(p, q, 5)] for u in np.linspace(a, b, 5)]) if near_feet((a + b) / 2, (p + q) / 2) < 0.28 else np.ones((5, 5))
                split = [1 if bend < 0.10 else 2 if bend < 0.25 else 4 for bend in (float(np.ptp(dark, axis=e).max()) for e in (0, 1))]
                us, vs = np.linspace(a + g, b - g, split[0] + 1), np.linspace(p, q, split[1] + 1)
                to = lambda u: s0 + (s1 - s0) * (u - a - g) / (b - a - 2 * g)
                for ua, ub in zip(us, us[1:]):
                    for va, vb in zip(vs, vs[1:]):
                        m.shift, m.tile = np.zeros(2), 1.0
                        m.face([HOUSE.at(ua, y, va), HOUSE.at(ub, y, va), HOUSE.at(ub, y, vb), HOUSE.at(ua, y, vb)], UP, [(to(ua), f(va)), (to(ub), f(va)), (to(ub), f(vb)), (to(ua), f(vb))], tones=[tone(ua, va), tone(ub, va), tone(ub, vb), tone(ua, vb)])
                m.shift = keep
            nails += [(a + (b - a) * e, y, v) for v in np.arange(v0 + 0.3, v1, 0.72) for e in ((0.16, 0.84) if b - a > 0.29 else (0.5,)) if c + 0.03 < v < d - 0.03]
            nails += [(a + (b - a) * e, y, v) for v in (c + 0.03, d - 0.03) for e in ((0.2, 0.8) if b - a > 0.2 else (0.5,))]
    for u, y, v in nails:
        if not (STAGE[0] < u < STAGE[1] and v < STAGE[3]):
            k.tint(k.iron, IRON, 0.0)
            nail(k, HOUSE.at(u + rng.uniform(-0.012, 0.012), y + 0.0012, v + rng.uniform(-0.01, 0.01)), rng.uniform(0.0075, 0.0105), IRON * (0.8 + 1.4 * worn(u, v)))
    r.under(u0, u1, v0, v1)


def brace(k, w, x, drop=0.58, out=0.60):
    """A squared piece from the post to the girder, a little crooked as it grew, with its shoulders let in and two pegs at each end."""
    r = k.r
    wide, deep = r.uniform(0.095, 0.115), r.uniform(0.115, 0.135)
    a, b = vec(LOW - drop - 0.115, 0.03), vec(LOW + 0.085, out + 0.055)
    d = (b - a) / np.linalg.norm(b - a)
    n = vec(-d[1], d[0])  # Towards the corner.
    n = n if n[0] > 0 else -n
    crook = r.uniform(0.022, 0.038)
    tone = TIMBER * r.uniform(0.78, 1.0)
    at = lambda t, s, e: w.f.at(x + s * wide / 2, *(a + (b - a) * t + n * (crook * sin(pi * t) + e * deep / 2)))
    k.tint(k.oak, tone, 0.05)
    parts, c = 6, 0.014
    for i in range(parts):
        s, t = i / parts, (i + 1) / parts
        for (p0, p1), way, long in ((((-1, -1), (1, -1)), -1, wide), (((-1, 1), (1, 1)), 1, wide), (((-1, -1), (-1, 1)), 0, deep), (((1, -1), (1, 1)), 0, deep)):
            dull_ = lambda e: 0.80 if e in (0, 1) else 1.0
            side = w.f.way(0, *(n * way)) if way else w.f.x * p0[0]
            run = float(np.linalg.norm(b - a))
            k.oak.face([at(s, *p0), at(s, *p1), at(t, *p1), at(t, *p0)], side, [(0, -s * run), (long, -s * run), (long, -t * run), (0, -t * run)], tones=[dull_(s), dull_(s), dull_(t), dull_(t)])
    for t, e in ((0.20, 0.2), (0.255, -0.25), (0.80, 0.2), (0.86, -0.25)):
        p = a + (b - a) * t + n * (crook * sin(pi * t) + e * deep / 2)
        k.pole(w.f.at(x - wide / 2 - 0.012, *p), w.f.at(x + wide / 2 + 0.012, *p), 0.011, vec(0.75, 0.62, 0.45), n=6, thin=1.0)


def girder(k, v, u0, u1, low, top, wide):
    """One tree from wall to wall, hewn on four sides. It hangs a little in its middle, its edges were taken off by eye, and its
    grain goes on from end to end."""
    r = k.r
    k.tint(k.oak, TIMBER * 0.92, 0.05)
    seed, n = int(r.integers(1 << 20)), 11
    us = np.linspace(u0, u1, n + 1)
    some = lambda u, e: float(noise([(u * 1.3, e * 3.1, 0.5)], seed)[0])

    def ring(u):
        t = (u - u0) / (u1 - u0)
        y0, h, c = low - 0.022 * sin(pi * t) + 0.006 * some(u, 1), wide / 2 * (1 + 0.05 * some(u, 2)), 0.030 * (1 + 0.8 * some(u, 3))
        d = 0.012 * some(u, 4)
        return [(v - h + d, top), (v - h + d, y0 + c), (v - h + d + c, y0), (v + h + d - c * 0.8, y0), (v + h + d, y0 + c * 0.9), (v + h + d, top)]

    for a, b in zip(us, us[1:]):
        ra, rb, across = ring(a), ring(b), 0.0
        for j, way in enumerate(((-1, 0), (-0.7, -0.7), (0, -1), (0.7, -0.7), (1, 0))):
            p, q = ra[j], ra[j + 1]
            long = hypot(q[0] - p[0], q[1] - p[1])
            edge = 1.18 if j in (1, 3) else 1.0  # Hands, heads and poles have rubbed the edges.
            k.oak.face([HOUSE.at(a, p[1], p[0]), HOUSE.at(a, q[1], q[0]), HOUSE.at(b, rb[j + 1][1], rb[j + 1][0]), HOUSE.at(b, rb[j][1], rb[j][0])], HOUSE.way(0, way[1], way[0]),
                       [(across, -a), (across + long, -a), (across + long, -b), (across, -b)], tones=[edge * (1 + 0.12 * some(a, 5))] * 2 + [edge * (1 + 0.12 * some(b, 5))] * 2)
            across += long
    # What has split in the drying, and what is left of the house it stood in before this one.
    for j, way in ((0, -1), (5, 1)):
        z = lambda u: float(np.interp(u, us, [ring(q)[j][0] for q in us])) + way * 0.0022
        for _ in range(3):
            a, long = r.uniform(u0 + 0.4, u1 - 2.2), r.uniform(0.6, 1.9)
            y, wide_, rise = low + r.uniform(0.07, 0.28), r.uniform(0.0035, 0.0075), r.uniform(-0.016, 0.016)
            line = [(a + long * t, y + rise * t + 0.006 * sin(9 * t + y * 40), wide_ * sin(pi * min(1, t * 1.15 + 0.02)) ** 0.7 + 0.0004) for t in np.linspace(0, 0.85, 6)]
            k.tint(k.clay, SOOT * 0.9, 0.0)
            for (ua, ya, ha), (ub, yb, hb) in zip(line, line[1:]):
                k.clay.face([HOUSE.at(ua, ya - ha / 2, z(ua)), HOUSE.at(ub, yb - hb / 2, z(ub)), HOUSE.at(ub, yb + hb / 2, z(ub)), HOUSE.at(ua, ya + ha / 2, z(ua))], HOUSE.z * way, [(0, 0)] * 4)
        a, y, l = r.uniform(u0 + 1.2, u1 - 1.4), low + 0.15, r.uniform(0.12, 0.17)
        k.tint(k.clay, SOOT * 0.7, 0.0)
        k.clay.face([HOUSE.at(q, h, z(q)) for q, h in ((a, y), (a + l, y + 0.002), (a + l, y + 0.048), (a, y + 0.045))], HOUSE.z * way, [(0, 0)] * 4)
        k.tint(k.oak, TIMBER * 1.5, 0.0)  # The lower lip of the hole takes the light.
        k.oak.face([HOUSE.at(q, h, z(q) + way * 0.0006) for q, h in ((a, y), (a + l, y + 0.002), (a + l, y + 0.010), (a, y + 0.008))], HOUSE.z * way, [(0, 0), (0, l), (0.01, l), (0.01, 0)])
        k.pole(HOUSE.at(a + l + 0.07, y + 0.03, z(a) - way * 0.01), HOUSE.at(a + l + 0.07, y + 0.03, z(a) + way * 0.006), 0.011, TIMBER * 2.0, n=6, thin=1.0)


def strap(k, v, u, low, wide):
    """A band of iron about a girder that had begun to open."""
    h, e = wide / 2 + 0.016, 0.024
    p = [(v - h, low + 0.25), (v - h, low + 0.012), (v - h + 0.03, low - 0.030), (v + h - 0.03, low - 0.030), (v + h, low + 0.012), (v + h, low + 0.25)]
    k.tint(k.iron, IRON * 1.25, 0.04)
    for (za, ya), (zb, yb) in zip(p, p[1:]):
        way = HOUSE.way(0, za - zb, yb - ya) * -1
        way = way if way @ HOUSE.way(0, (ya + yb) / 2 - low - 0.15, (za + zb) / 2 - v) > 0 else way * -1
        k.iron.face([HOUSE.at(u - e, ya, za), HOUSE.at(u + e, ya, za), HOUSE.at(u + e, yb, zb), HOUSE.at(u - e, yb, zb)], way, [(0, ya + za), (0.048, ya + za), (0.048, yb + zb), (0, yb + zb)])
    for s in (-1, 1):
        for y in (0.07, 0.20):
            g = frame_to(HOUSE.at(u, low + y, v + s * h), HOUSE.z * s)
            k.iron.brush = IRON * 0.8
            k.lathe(k.iron, g, [(0.011, 0.0), (0.008, 0.005), (0.0, 0.007)], 6)


def overhead(r):
    """Three girders on posts with knees, joists on them, and the boards of the long white room."""
    k, rng = r.k, r.r
    u0, u1, v0, v1 = r.spec.box
    high, deep = r.high, 0.16
    stops = [v0 - 0.02, *GIRDERS, v1 + 0.02]
    for a, b in zip(stops, stops[1:]):
        n = 13
        for j in range(n):
            u = u0 + (u1 - u0) * (j + 0.5) / n + rng.uniform(-0.085, 0.085)
            k.oak.kind = int(rng.choice((0, 1, 4)))
            k.beam(HOUSE.at(u, high - deep / 2, a), HOUSE.at(u + rng.uniform(-0.03, 0.03), high - deep / 2, b), rng.uniform(0.090, 0.165), deep, TIMBER * rng.uniform(0.78, 1.18), chip=0.016, ends=False, spread=0.18)
            k.oak.kind = None
    count = 43
    for j in range(count):
        a, b = (v0 + (v1 - v0) * (j + e) / count for e in (0, 1))
        k.tint(k.sawn, vec(0.215, 0.158, 0.108), 0.22)
        q = [(u0, a + 0.002), (u1, a + 0.002), (u1, b - 0.002), (u0, b - 0.002)]
        y = high - rng.uniform(0, 0.004)
        if rng.random() < 0.55:
            cutat = rng.uniform(u0 + 2, u1 - 2)
            q = [[(s, a + 0.002), (t, a + 0.002), (t, b - 0.002), (s, b - 0.002)] for s, t in ((u0, cutat - 0.002), (cutat + 0.002, u1))]
        else:
            q = [q]
        for piece in q:
            k.oak.kind = int(rng.choice((1, 0, 4), p=(0.60, 0.28, 0.12)))
            k.tint(k.sawn, vec(0.155, 0.118, 0.085), 0.15)
            k.sawn.face([HOUSE.at(x, y, z) for x, z in piece], -UP, [(z - (a + b) / 2, -x) for x, z in piece])
    k.beam(HOUSE.at(2.92, high - 0.088, GIRDERS[1]), HOUSE.at(2.96, high - 0.088, GIRDERS[2]), 0.095, 0.145, PINE * 0.50, chip=0.010, cut=0.8, ends=False)  # A new one beside one that had begun to give.
    k.oak.kind = None
    k.tint(k.clay, SOOT * 0.05, 0.0)
    k.clay.face([HOUSE.at(*q) for q in ((u0 - 0.05, high + 0.02, v0 - 0.05), (u1 + 0.05, high + 0.02, v0 - 0.05), (u1 + 0.05, high + 0.02, v1 + 0.05), (u0 - 0.05, high + 0.02, v1 + 0.05))], -UP, [(0, 0)] * 4)
    for n, v in enumerate(GIRDERS):
        with hewn(k):
            girder(k, v, u0 - 0.02, u1 + 0.02, LOW, high - deep + 0.015, 0.27)
        for s in (-1, 1):
            k.oak.kind = 4
            k.tint(k.oak, TIMBER * 0.55, 0.1)
            for a, b in zip(np.linspace(u0, u1, 9), np.linspace(u0, u1, 9)[1:]):
                k.oak.face([HOUSE.at(u, y, v + s * 0.055) for u, y in ((a, high - deep), (b, high - deep), (b, high + 0.01), (a, high + 0.01))], HOUSE.z * s, [(0, -a), (0, -b), (deep, -b), (deep, -a)], tones=[1.0, 1.0, 0.7, 0.7])
            k.oak.kind = None
        if n == 1:
            strap(k, v, 2.72, LOW, 0.27)
            strap(k, v, 3.30, LOW, 0.27)
        for side, s in (("west", 1), ("east", -1)):
            w = r.w[side]
            x = w.at(v)
            with hewn(k):
                k.batten(w.f, (x, 0), (x, LOW + 0.02), 0.235, TIMBER * rng.uniform(1.00, 1.25), thick=0.15, cut=0.7)
                brace(k, w, x)


# Where flames burn against the walls, by the side of the room.
FLAMES = dict(front=((1.45, 1.95), (5.28, 1.66)), west=((6.95, 1.70), (3.80, 1.70)), end=((5.85, 1.66), (2.45, 1.66)), east=())


LIME = {}  # How each wall is limed, for those who lay a shade on it.


def shade(r, side, rows):
    """The soft shade that a thing throws on the lime close behind it. `rows` are rows of (x, y, how much light is left).
    It is the same lime, in the same place of the picture, so that nothing of its edge is seen."""
    k, w = r.k, r.w[side]
    stops, limed, pieces, here, tone = LIME[side]
    m = k.plaster
    k.tint(m, on_lime(WASH), 0.0)
    flat = [q for row in rows for q in row]
    j = int(np.searchsorted(stops, sum(q[0] for q in flat) / len(flat)))
    lo, hi = (stops[j - 1] + 0.08 if j else 0.0), (stops[j] - 0.08 if j < len(stops) else w.long)
    rows = [[(min(hi, max(lo, x)), y, t) for x, y, t in row] for row in rows]
    here[0], m.shift = limed[j], np.asarray(pieces[j])
    for one, two in zip(rows, rows[1:]):
        for a, b, c, d in zip(one, one[1:], two[1:], two):
            q = (a, b, c, d)
            m.face([w.f.at(x, y, 0.0026) for x, y, t in q], w.f.z, [(x, -y) for x, y, t in q], tones=[tone(x, y) * t for x, y, t in q])


def marks(r):
    return {(n, b): len(r_.batches[b].p) for n, r_ in (("k", r.k), ("always", r.always)) for b in r_.batches}


def shade_of(r, side, before, size=0.10, dark=0.50, soft=0.055, along=False, off=(0.010, -0.022), near=0.28, only=None):
    """The shade of all that has been made since `before`, by the outline that it has against the wall."""
    w = r.w[side]
    p = np.array([q for (n, b), first in marks(r).items() for q in (r.k if n == "k" else r.always).batches[b].p[before.get((n, b), 0):first]]) - w.f.o
    p = np.stack([p @ w.f.x, p @ w.f.y, p @ w.f.z], 1)
    p = p[(p[:, 2] < near) & (p[:, 2] > 0.004)][:, :2]
    p = (p[only(p[:, 0], p[:, 1])] if only else p) + np.asarray(off)
    p = p[:, ::-1] if along else p
    lo, hi = p[:, 1].min(), p[:, 1].max()
    if not along:  # A rag that hangs out under it throws none to speak of.
        wide = lambda y: float(np.ptp(p[np.abs(p[:, 1] - y) < 0.03][:, 0])) if (np.abs(p[:, 1] - y) < 0.03).any() else 0.0
        levels = np.arange(lo, hi, 0.02)
        widths = [wide(y) for y in levels]
        lo = next(y for y, q in zip(levels, widths) if q > 0.45 * max(widths))
    n = max(3, ceil((hi - lo) / size))
    at = np.linspace(lo, hi, n + 1)
    a, b = np.full(n + 1, np.nan), np.full(n + 1, np.nan)
    for j, y in enumerate(at):
        close = p[np.abs(p[:, 1] - y) < (hi - lo) / n * 0.75][:, 0]
        if len(close):
            a[j], b[j] = close.min(), close.max()
    good = ~np.isnan(a)
    a, b = np.interp(at, at[good], a[good]), np.interp(at, at[good], b[good])
    if along:  # From one garment to the next it does not leap.
        a, b = (np.convolve(np.pad(q, 1, mode="edge"), (0.25, 0.5, 0.25), mode="valid") for q in (a, b))
    row = lambda y, c, d, t: [(c - soft, y, 1.0), (c, y, t), (d, y, t), (d + soft, y, 1.0)]
    rows = [row(lo - soft, a[0], b[0], 1.0), *(row(y, c, d, dark) for y, c, d in zip(at, a, b)), row(hi + soft * 0.5, a[-1], b[-1], 1.0)]
    shade(r, side, [[(y, x, t) for x, y, t in q] for q in rows] if along else rows)


def lime_wall(r, side, dado=(), frieze=True):
    """Lime with a wash of yellow earth on it, smoked, mended and rubbed, between the timbers of the house. `dado` is from
    where to where boards stand against it, behind the benches."""
    k, rng, w = r.k, r.r, r.w[side]
    high, long = r.high, w.long
    m, seed = k.plaster, int(rng.integers(1 << 20))
    k.tint(m, on_lime(WASH), 0.0)
    xs, ys = {0.0, long}, {0.0, 1.06, high - 0.20, high - 0.17, high + LAP}
    for a, b, c, d in w.gaps:
        xs |= {a, b}
        ys |= {c, d}
    at = [w.at(v) for v in GIRDERS] if side in ("east", "west") else []
    stops = sorted({0.09, long - 0.09, *at, *({"front": (1.45, 5.02), "end": (1.9, 3.55, 6.1)}.get(side, ()))})
    xs |= set(stops)
    pieces = rng.uniform(0, 1, (len(stops) + 1, 2))
    fill = lambda s, step: [v for a, b in zip(sorted(s), sorted(s)[1:]) for v in np.linspace(a, b, max(1, ceil((b - a) / step - 1e-9)) + 1)[:-1]] + [max(s)]
    xs, ys = fill(xs, 0.28), fill(ys, 0.28)
    limed = [vec(1, 1, 1) * q * vec(1 + w_, 1, 1 - 1.6 * w_) for q, w_ in zip(rng.choice((0.80, 0.90, 1.0, 1.0, 1.10, 1.17), len(stops) + 1), rng.uniform(-0.025, 0.045, len(stops) + 1))]
    bare = [(rng.uniform(0, long), rng.uniform(0.5, 2.3), rng.uniform(0.25, 0.6)) for _ in range(int(long / 2.2))]

    here = [vec(1, 1, 1)]

    def tone(x, y):
        if y > high - 0.18:  # Between the joists no brush has come for thirty years.
            return here[0] * vec(0.30, 0.27, 0.23)
        t = 1 - (0.44 + 0.24 * float(noise([(x * 2.3, 0.7, 0.2)], seed + 6)[0])) * max(0, 1 - y / 0.95) - 0.40 * max(0, 1 - (high - y) / 0.85) - (0.50 if any(a - 0.1 < x < b + 0.1 for a, b in dado) else 0.14) * (1 + 0.9 * float(noise([(x * 1.7, 0.4, 0.1)], seed + 4)[0])) * np.exp(-(((y - 1.25) / 0.21) ** 2))
        c = np.full(3, t * (1 + 0.13 * float(noise([(x * 0.9, y * 0.9, 0.3)], seed)[0]) + 0.075 * float(noise([(x * 2.9, y * 2.9, 0.7)], seed + 1)[0]))) * here[0]
        for a, b, lo, hi in w.gaps:  # About a window it is whiter: what the brush had left over from its sides.
            if lo > 1:
                c *= 1 + 0.42 * np.exp(-((hypot(max(a - x, x - b, 0), max(lo - y, y - hi, 0)) / 0.55) ** 2))
            if a - 0.12 < x < b + 0.12 and lo - 1.0 < y <= lo + 0.01 and lo > 1:
                c *= 1 - 0.10 * (1 - (lo - y) / 1.0)
        for x0, y0 in FLAMES.get(side, ()):  # Soot goes up from every flame, and out as it goes.
            if y > y0:
                c *= 1 - 0.80 * np.exp(-(((x - x0) / (0.055 + 0.17 * (y - y0))) ** 2)) * np.exp(-(y - y0) / 0.9)
        for a, b, lo, hi in w.gaps:  # By the ways in, hands and shoulders and what they carried.
            if lo < 0.1:
                c *= 1 - 0.36 * np.exp(-((min(abs(x - a), abs(x - b)) / 0.32) ** 2) - (((y - 1.15) / 0.45) ** 2))
        damp = 0.34 + 0.26 * float(noise([(x * 1.4, 0.2, 0.9)], seed + 2)[0])  # The wet climbs from the ground.
        if y < damp:
            c *= vec(0.74, 0.73, 0.67)
        for x0, y0, s in PATCHES.get(side, ()):  # Made good with new lime, smeared out with the hand.
            c *= 1 + (vec(1.24, 1.29, 1.38) - 1) / (1 + np.exp((hypot((x - x0) / 1.3, y - y0) - s) / 0.035))
        for x0, y0, s in bare:  # The yellow has gone, and the white under it shows.
            c *= 1 + np.exp(-(((x - x0) / s) ** 2) - ((y - y0) / s) ** 2) * (vec(1.05, 1.08, 1.15) - 1)
        return c

    for x0, x1 in zip(xs, xs[1:]):
        for y0, y1 in zip(ys, ys[1:]):
            if x1 - x0 < 1e-6 or y1 - y0 < 1e-6 or any(a < (x0 + x1) / 2 < b and c < (y0 + y1) / 2 < d for a, b, c, d in w.gaps):
                continue
            q = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
            here[0] = limed[int(np.searchsorted(stops, (x0 + x1) / 2))]
            m.shift = np.asarray(pieces[int(np.searchsorted(stops, (x0 + x1) / 2))])
            m.face([w.f.at(x, y, 0) for x, y in q], w.f.z, [(x, -y) for x, y in q], tones=[tone(x, y) for x, y in q])
    LIME[side] = (stops, limed, pieces, here, tone)
    k.tint(k.clay, WASH * 0.75, 0.0)
    edges = sorted({0.0, long, *(q for g in w.gaps for q in g[:2])})
    for x0, x1 in zip(edges, edges[1:]):  # A dark back, where the boards and the lime do not quite meet.
        for lo, hi in spans(high + 0.06, [g[2:4] for g in w.gaps if g[0] < (x0 + x1) / 2 < g[1]]):
            lo = -0.06 if lo <= 0 else lo
            k.clay.face([w.f.at(x, y, -0.008) for x, y in ((x0, lo), (x1, lo), (x1, hi), (x0, hi))], w.f.z, [(0, 0)] * 4)
    for a, b in r.clear(side, 0.0, 0.16):
        k.batten(w.f, (a, 0.075), (b, 0.075), 0.19, vec(0.46, 0.43, 0.39), thick=0.055, cut=0.9)
    with hewn(k):
        k.batten(w.f, (0, high - 0.26), (long, high - 0.26), 0.19, DARK * 0.85, thick=0.085, cut=1.2)
    for a, b in dado:
        wainscot(r, w, a, b, posts=[(x, 0.095 if x in at else 0.066) for x in stops], **(dict(wood=vec(0.150, 0.108, 0.077)) if side == "west" else dict(wood=ELM * 0.75, paint=vec(0.097, 0.104, 0.083) if side == "east" else vec(0.33, 0.30, 0.245))))
    for x in stops:
        half = 0.085
        if x not in at and w.free(x, 0.09):
            half = rng.uniform(0.075, 0.0925)
            with hewn(k):
                k.batten(w.f, (x, 0), (x, high - 0.18), half * 2, TIMBER * rng.uniform(0.95, 1.30), thick=0.07, cut=0.7)
        elif x not in at:
            continue
        # Where the lime has shrunk from the post there is a dark gap, wider here and nothing there.
        for s_ in (-1, 1):
            e, ys_ = x + s_ * (half - 0.004), np.linspace(0.22, high - 0.3, 6)
            gaps = [max(0.0015, 0.001 + 0.011 * float(noise([(x * 3.0, y * 1.7, s_)], seed + 3)[0]) + 0.002) for y in ys_]
            if not all(w.free(e + s_ * 0.02, 0.02) for _ in (0,)):
                continue
            k.tint(k.clay, SOOT * 1.3, 0.0)
            for (y0, g0), (y1, g1) in zip(zip(ys_, gaps), zip(ys_[1:], gaps[1:])):
                k.clay.face([w.f.at(e, y0, 0.002), w.f.at(e + s_ * (0.004 + g0), y0, 0.002), w.f.at(e + s_ * (0.004 + g1), y1, 0.002), w.f.at(e, y1, 0.002)], w.f.z, [(0, 0)] * 4)
    mended(r, side, tone)
    cracks(r, side, tone)
    if frieze:
        scroll(r, w, stops)


# Where the lime has been made good, and where it has sprung off and nobody has: along the wall, up it, and how large.
PATCHES = dict(front=((6.15, 2.00, 0.24), (7.45, 0.75, 0.30)), west=((8.10, 1.86, 0.24), (1.35, 2.02, 0.28)), east=((5.5, 1.46, 0.26), (10.2, 1.8, 0.25)), end=((6.45, 2.02, 0.28),))
FLAKES = dict(front=((5.34, 0.66, 0.17),), west=((8.30, 0.55, 0.13),))


def windows(r):
    """The sides of each window as far as the glass. They are limed every spring, so that they throw the light in."""
    k = r.k
    for w in r.w.values():
        for key, a, b, lo, hi, _ in w.holes:
            if key != "window":
                continue
            reveal(k, w.f, (a, b, lo, hi), deep=0.43, base=on_lime(LIMED) * vec(1.45, 1.47, 1.50))
            k.beam(w.f.at(a - 0.06, lo - 0.02, -0.195), w.f.at(b + 0.06, lo - 0.02, -0.195), 0.47, 0.045, WORN * vec(1.35, 1.32, 1.28), chip=0.008, cut=0.5)
            for x in (a - 0.05, b + 0.05):
                k.beam(w.f.at(x, lo, 0.0), w.f.at(x, hi + 0.1, 0.0), 0.10, 0.09, TIMBER, up=w.f.z, chip=0.008, cut=0.7)
            k.beam(w.f.at(a - 0.14, hi + 0.055, 0.005), w.f.at(b + 0.14, hi + 0.055, 0.005), 0.11, 0.11, TIMBER, chip=0.008, cut=0.7)


def cracks(r, side, tone):
    """The lime has cracked where the house has moved: out from the corners of its holes and from under the plate."""
    k, rng, w = r.k, r.r, r.w[side]
    starts = []
    for a, b, lo, hi in w.gaps:
        starts += [(a - 0.10, lo - 0.06, -2.3), (b + 0.10, lo - 0.06, -0.8)] if lo > 1 else [(a - 0.13, hi + 0.10, 2.2)] if a > 0.6 else []
    starts += [(rng.uniform(0.6, w.long - 0.6), r.high - 0.36, -1.57 + rng.normal(0, 0.3)) for _ in range(2)]

    def go(x, y, home, long, wide):
        a, p = home, [(x, y)]
        while long > 0:
            a = home + rng.normal(0, 0.42) + 0.35 * sin(len(p) * 0.9 + x * 9)
            step = rng.uniform(0.018, 0.060)
            x, y, long = x + step * cos(a), y + step * sin(a), long - step
            if not (0.1 < x < w.long - 0.1 and 0.25 < y < r.high - 0.3) or any(c - 0.05 < x < d + 0.05 and e - 0.05 < y < f + 0.05 for c, d, e, f in w.gaps):
                break
            p.append((x, y))
        n = len(p) - 1
        for j in range(n):
            (x0, y0), (x1, y1) = p[j], p[j + 1]
            d = hypot(x1 - x0, y1 - y0)
            nx, ny = -(y1 - y0) / d, (x1 - x0) / d
            ha, hb = (wide * (1 - (j + e) / n) ** 0.6 * 0.5 + 0.0004 for e in (0, 1))
            k.tint(k.clay, WASH * 0.50 * float(np.mean(tone((x0 + x1) / 2, (y0 + y1) / 2))), 0.05)
            k.clay.face([w.f.at(x0 - nx * ha, y0 - ny * ha, 0.0022), w.f.at(x1 - nx * hb, y1 - ny * hb, 0.0022), w.f.at(x1 + nx * hb, y1 + ny * hb, 0.0022), w.f.at(x0 + nx * ha, y0 + ny * ha, 0.0022)], w.f.z, [(0, 0)] * 4)
            # Its lower lip stands out a little and takes the light.
            k.tint(k.clay, WASH * 1.12 * float(np.mean(tone((x0 + x1) / 2, (y0 + y1) / 2))), 0.03)
            s = -1 if ny > 0 else 1
            k.clay.face([w.f.at(x0 + s * nx * ha, y0 + s * ny * ha, 0.0024), w.f.at(x1 + s * nx * hb, y1 + s * ny * hb, 0.0024), w.f.at(x1 + s * nx * (hb + 0.003), y1 + s * ny * (hb + 0.003), 0.0024), w.f.at(x0 + s * nx * (ha + 0.003), y0 + s * ny * (ha + 0.003), 0.0024)], w.f.z, [(0, 0)] * 4)
            if j and rng.random() < 0.13 and wide > 0.003:
                go(x1, y1, home + rng.choice((-1, 1)) * rng.uniform(0.6, 1.1), rng.uniform(0.08, 0.25), wide * 0.6)

    for x, y, home in starts:
        if rng.random() < 0.8:
            go(x, y, home + rng.normal(0, 0.15), rng.uniform(0.30, 0.80), rng.uniform(0.0018, 0.0036))


def doorways(r):
    """The sides of the two ways in, greasy where a hundred years of shoulders have gone by, and the frame about each."""
    k, rng, w = r.k, r.r, r.w["east"]
    for key, a, b, lo, hi, door in w.holes:
        if key == "window":
            continue
        deep = (door.line[2] - door.line[1]) / 2
        k.tint(k.plaster, on_lime(LIMED * 0.52), 0.0)
        for x, way in ((a - 0.002, w.f.x), (b + 0.002, -w.f.x)):
            ys = [-0.03, 0.18, 0.55, 0.90, 1.20, 1.55, 1.95, hi + 0.002]
            for y0, y1 in zip(ys, ys[1:]):
                for z0, z1 in zip((-deep, -deep / 2), (-deep / 2, 0.0)):
                    dirt = lambda y, z: vec(1, 1, 1) * (1 - 0.55 * np.exp(-(((y - 1.15) / 0.36) ** 2)) * (0.55 + 0.45 * (z > -0.01)) - 0.45 * max(0.0, 1 - y / 0.5)) * (1 + 0.16 * float(noise([(y * 2.1, z * 5, x)], 91)[0])) * vec(1, 0.985, 0.95)
                    q = [(y0, z0), (y0, z1), (y1, z1), (y1, z0)]
                    k.plaster.face([w.f.at(x, y, z) for y, z in q], way, [(z, -y) for y, z in q], tones=[dirt(y, z) for y, z in q])
        k.plaster.face([w.f.at(x, hi + 0.002, z) for x, z in ((a, -deep), (b, -deep), (b, 0), (a, 0))], -UP, [(a, 0), (b, 0), (b, deep), (a, deep)])
        wide = min(0.14, a - 0.005, w.long - b - 0.005)
        for x in (a - wide / 2, b + wide / 2):
            k.beam(w.f.at(x, lo - 0.03, 0.0), w.f.at(x, hi + wide, 0.0), wide, 0.15, TIMBER * rng.uniform(0.9, 1.1), up=w.f.z, chip=0.014, cut=0.9)
        top = min(0.16, r.high - hi - 0.02)
        k.beam(w.f.at(a - wide * 1.3, hi + top / 2, 0.008), w.f.at(b + wide * 1.3, hi + top / 2, 0.008), 0.17, top, TIMBER * 0.95, chip=0.014, cut=0.9)


def mended(r, side, tone):
    k, rng, w = r.k, r.r, r.w[side]

    def ring(x, y, size, n, rough):
        a = np.linspace(0, 2 * pi, n + 1)[:-1]
        wob = [1 + rough * (0.75 * sin(2 * q + x * 7) + 0.55 * sin(3 * q + y * 9) + 0.30 * sin(7 * q + x * 3) + rng.uniform(-0.22, 0.22)) for q in a]
        return [(x + size * 1.25 * e * cos(q), y + size * 0.85 * e * sin(q)) for q, e in zip(a, wob)]

    for x, y, size in FLAKES.get(side, ()):
        c = float(np.mean(tone(x, y)))
        n = 30
        p = [(a + rng.normal(0, 0.05) * size, b + rng.normal(0, 0.05) * size) for a, b in ring(x, y, size, n, 0.33)]
        near = lambda e, dy=0.0: [(x + (a - x) * e, y + (b - y) * e + dy) for a, b in p]
        lip, hole = [(x + (a - x) * e_, y + (b - y) * e_) for (a, b), e_ in zip(p, 1.005 + 0.07 * rng.random(n) ** 2.5)], [(x + (a - x) * e_, y + (b - y) * e_ - 0.002) for (a, b), e_ in zip(p, rng.uniform(0.84, 0.965, n))]
        daub = vec(0.195, 0.145, 0.095) * c
        k.tint(k.clay, daub, 0.05)
        fan(k.clay, [w.f.at(a, b, 0.0032) for a, b in hole], w.f.z, hole, w.f.at(x, y, 0.0032), (x, y), tone=1.0)
        for (a, b), (d, e) in zip(hole, hole[1:] + hole[:1]):  # The shade of the lime that still hangs over it, that thins out downwards.
            if (b + e) / 2 > y + 0.05 * size:
                k.tint(k.clay, daub, 0.0)
                deep = lambda q: (0.34 + 0.10 * sin(q * 47)) * size * min(1.0, max(0.1, (b - y) / size * 1.6))
                k.clay.face([w.f.at(a, b, 0.0046), w.f.at(d, e, 0.0046), w.f.at(d, e - deep(d), 0.0040), w.f.at(a, b - deep(a), 0.0040)], w.f.z, [(0, 0)] * 4, tones=[0.16, 0.16, 0.92, 0.92])
        for _ in range(16):  # What came down lies under it.
            u_, z_, s_ = x + rng.normal(0, size * 0.7), 0.05 + 0.16 * rng.random(), rng.uniform(0.006, 0.020)
            k.tint(k.clay, (WASH * 0.55, daub)[int(rng.integers(2))], 0.1)
            k.clay.face([w.f.at(u_ + s_ * cos(q) * rng.uniform(0.6, 1.2), 0.004, z_ + s_ * sin(q) * rng.uniform(0.6, 1.2)) for q in (0.3, 1.7, 2.9, 4.4, 5.5)][::-1], w.f.y, [(0, 0)] * 5)
        for (a, b), (d, e), (f_, g), (h, i) in zip(lip, lip[1:] + lip[:1], hole[1:] + hole[:1], hole):
            # The broken edge of the lime: in the shade above, and below it takes the light.
            up_ = ((b + e) / 2 - y) / size
            k.tint(k.clay, (WASH * 0.92 if up_ < 0.1 else WASH * 0.50) * c, 0.16)
            k.clay.face([w.f.at(a, b, 0.0028), w.f.at(d, e, 0.0028), w.f.at(f_, g, 0.0036), w.f.at(h, i, 0.0036)], w.f.z, [(a, b), (d, e), (f_, g), (h, i)])
        for dy in np.arange(-0.62, 0.7, 0.036 / size):  # And the laths in the daub.
            inside = [a for a, b in hole if abs(b - y - dy * size) < size * 0.22]
            if len(inside) > 1 and size > 0.065 and rng.random() < 0.85:
                a, b = min(inside) + 0.006, max(inside) - 0.006
                if b - a > 0.05:
                    k.tint(k.sawn, vec(0.30, 0.225, 0.14) * c, 0.10)
                    t, tilt = rng.uniform(0.0075, 0.0135), rng.normal(0, 0.006)
                    if rng.random() < 0.3:  # Broken off.
                        a, b = (a, a + (b - a) * rng.uniform(0.3, 0.8)) if rng.random() < 0.5 else (b - (b - a) * rng.uniform(0.3, 0.8), b)
                    k.sawn.face([w.f.at(a, y + dy * size - t, 0.0043), w.f.at(b, y + dy * size - t * 0.8 + tilt, 0.0043), w.f.at(b - 0.004, y + dy * size + t + tilt, 0.0043), w.f.at(a + 0.003, y + dy * size + t * 0.9, 0.0043)], w.f.z, [(-t, a), (-t, b), (t, b), (t, a)], tones=[0.6, 0.6, 1.15, 1.15] if dy < 0.25 else [0.35, 0.35, 0.55, 0.55])


def wainscot(r, w, a, b, top=1.05, wood=OLD, paint=None, posts=()):
    """Upright boards behind a bench, polished by backs, with a rail over them."""
    k, rng, each = r.k, r.r, np.random.default_rng(int(a * 1000) + int(b * 77))
    x = a

    def clear(c, d):
        """What is not behind a post: a strip that only half shows would be left out of the picture."""
        out = [(c, d)]
        for q, half in posts:
            out = [(e, f_) for lo, hi in out for e, f_ in ((lo, min(hi, q - half)), (max(lo, q + half), hi)) if f_ - e > 0.004]
        return out

    k.tint(k.clay, SOOT * 0.7, 0.0)
    k.clay.face([w.f.at(*q, 0.012) for q in ((a, 0.1), (b, 0.1), (b, top), (a, top))], w.f.z, [(0, 0)] * 4)
    while x < b - 0.02:
        wide = min(rng.uniform(0.15, 0.27), b - x)
        if b - x - wide < 0.08:
            wide = b - x
        z, foot, lean = 0.034 + rng.uniform(-0.005, 0.006), 0.16 + rng.uniform(0, 0.014), rng.uniform(-0.004, 0.004)
        k.oak.kind = int(each.choice((1, 0), p=(0.25, 0.75)))
        k.tint(k.sawn, wood * rng.uniform(0.82, 1.2), 0.10)
        bare = (paint if paint is not None else wood) / wood
        back = wood * 1.5 / wood if paint is not None else vec(1.45, 1.4, 1.35)
        # Backs are wider than a board and do not lean at one height, so the worn place wanders from board to board and has no edge.
        rub = 0.50 + 0.62 * float(np.clip(0.5 + 0.9 * float(noise([((x + wide / 2) * 1.9, 0.3, a * 3.1)], 77)[0]), 0, 1)) + each.uniform(-0.08, 0.08)
        mid, own = 0.715 + 0.07 * float(noise([((x + wide / 2) * 1.3, 4.3, a)], 78)[0]) + each.uniform(-0.025, 0.025), each.uniform(0.95, 1.05)
        tone_at = lambda y: own * (bare * (0.55 + 0.45 * min(1.0, max(0.0, (y - 0.14) / 0.30))) * (1 - 0.22 * max(0.0, (y - 0.90) / 0.15)) + (back - bare) * rub * float(np.exp(-((y - mid) / 0.135) ** 2)))
        cuts = sorted({foot, *(mid + e + each.uniform(-0.012, 0.012) for e in (-0.30, -0.14, 0.0, 0.16))})
        rows = [(y, tone_at(y)) for y in cuts if foot <= y < top - 0.05] + [(top - each.uniform(0.0, 0.012), tone_at(top))]
        g = 0.003
        off = lambda c, y: lean * (y - foot) / (top - foot) if c in (x + g, x + wide - g) else 0.0
        for (y0, s), (y1, t) in zip(rows, rows[1:]):
            for c, d in clear(x + g, x + wide - g):
                q = [(c, y0), (d, y0), (d, y1), (c, y1)]
                k.sawn.face([w.f.at(e + off(e, y), y, z) for e, y in q], w.f.z, [(e - x - wide / 2, -y) for e, y in q], tones=[s, s, t, t])
        for y in (0.24, 0.96):
            for e in (0.25, 0.75):
                k.iron.brush, k.iron.shift = IRON * rng.uniform(0.6, 1.6), rng.uniform(0, 1, 2)
                p = [(x + wide * e + 0.006 * cos(q), y + 0.006 * sin(q)) for q in (0.4, 2.0, 3.5, 5.1)]
                k.iron.face([w.f.at(u, v, z + 0.0015) for u, v in p], w.f.z, [(0, 0), (0.01, 0), (0.01, 0.01), (0, 0.01)])
        x += wide
    k.oak.kind = None
    k.beam(w.f.at(a - 0.01, top + 0.012, 0.045), w.f.at(b + 0.01, top + 0.012, 0.045), 0.10, 0.045, WORN * 0.72, chip=0.010, cut=0.7)
    for x in (a + 0.018, b - 0.018):
        k.beam(w.f.at(x, 0.15, 0.030), w.f.at(x, top, 0.030), 0.050, 0.046, WORN * 0.60, up=w.f.z, chip=0.005, ends=False)


def scroll(r, w, stops, y=2.33, high=0.085):
    """A branch in red earth under the plate, drawn from the shoulder by somebody on a bench: no bend of it is like the next, and in
    places the wall has thrown it off."""
    k, rng = r.k, r.r
    seed = int(rng.integers(1 << 20))
    back = WASH * 0.62
    y0_, high0_, left, span = y, high, 1.0, [0.0, 1.0]

    def dab(points, colour, x, lift=0.003):
        fade = np.clip(0.50 + 1.00 * float(noise([(x * 1.5, 0.1, 0.5)], seed)[0]), 0.0, 0.66) * rng.uniform(0.75, 1.0) * left * float(np.clip(min(x - span[0], span[1] - x) / 0.40 + 0.18, 0, 1))
        if fade < 0.06:
            return
        k.clay.brush, k.clay.shift = back * (1 - fade) + colour * fade, rng.uniform(0, 1, 2)
        k.clay.face([w.f.at(a, b, lift) for a, b in points], w.f.z, [(a, b) for a, b in points])

    def stroke(p, wide, colour):
        """A brush that is set down, pressed and lifted."""
        for j, ((x0, y0), (x1, y1)) in enumerate(zip(p, p[1:])):
            e0, e1 = (wide * (0.35 + 0.65 * sin(pi * min(1.0, 0.12 + 0.95 * (j + e) / (len(p) - 1)))) for e in (0, 1))
            d = vec(x1 - x0, y1 - y0)
            n = vec(-d[1], d[0]) / max(float(np.hypot(*d)), 1e-6)
            dab([(x0 - n[0] * e0, y0 - n[1] * e0), (x1 - n[0] * e1, y1 - n[1] * e1), (x1 + n[0] * e1, y1 + n[1] * e1), (x0 + n[0] * e0, y0 + n[1] * e0)], colour, x0)

    def leaf(x, y_, a, size, colour):
        """Three or five strokes from one point, or a stalk with berries."""
        kind = rng.random()
        if kind < 0.68:
            n = 3 if kind < 0.38 else 5
            for q in np.linspace(-0.95, 0.95, n) * rng.uniform(0.8, 1.15):
                long = size * (1 - 0.28 * abs(q)) * rng.uniform(0.85, 1.15)
                c, d, bend = cos(a + q), sin(a + q), rng.uniform(-0.15, 0.15)
                wide = long * rng.uniform(0.13, 0.19)
                at = lambda t, e: (x + long * t * c - d * (e * wide + bend * long * t * t), y_ + long * t * d + c * (e * wide + bend * long * t * t))
                dab([at(0.05, 0), at(0.40, -0.85), at(0.70, -0.75), at(1, 0), at(0.62, 0.9), at(0.35, 0.8)], colour, x)
        else:
            for q, t in ((-0.6, 0.75), (0.0, 1.0), (0.55, 0.7), (0.25, 0.45)):
                cx, cy, e = x + size * t * cos(a + q), y_ + size * t * sin(a + q), size * rng.uniform(0.10, 0.15)
                stroke([(x, y_), ((x + cx) / 2, (y_ + cy) / 2 + 0.004), (cx, cy)], 0.0022, colour)
                dab([(cx + e * cos(u), cy + e * sin(u)) for u in np.linspace(0, 2 * pi, 7)[:-1]], colour, x)

    for a, b in zip(stops, stops[1:]):
        a, b = a + 0.085, b - 0.085
        y, high, left = y0_ + rng.uniform(-0.045, 0.035), high0_ * rng.uniform(0.7, 1.35), float(rng.choice((1.0, 1.0, 0.75, 0.38)))
        for s, t in spans(w.long, [h for h in w.gaps if h[3] > y - 0.25]):
            lo, hi = max(a, s + 0.16), min(b, t - 0.16)
            if hi - lo < 0.5:
                continue
            span[:] = lo, hi
            x, side, knots = lo, 1 if rng.random() < 0.5 else -1, [(lo, y + rng.uniform(-0.03, 0.03))]
            while x < hi - 0.16:
                x = min(hi, x + rng.uniform(0.19, 0.34))
                knots.append((x, y + side * high * rng.uniform(0.65, 1.2)))
                side = -side
            p = []  # A soft line through them.
            for j in range(len(knots) - 1):
                (x0, y0), (x1, y1) = knots[j], knots[j + 1]
                p += [(x0 + (x1 - x0) * e, y0 + (y1 - y0) * (0.5 - 0.5 * cos(pi * e))) for e in np.arange(7) / 7]
            p.append(knots[-1])
            for j in range(0, len(p) - 1, 10):  # He had to fill his brush now and then.
                stroke(p[max(0, j - 1):j + 11], 0.0062 * rng.uniform(0.8, 1.25), EARTH)
            for (x0, y0) in knots[1:-1]:
                up = 1 if y0 < y else -1
                leaf(x0 + rng.uniform(-0.02, 0.02), y0 + up * 0.012, up * pi / 2 + rng.uniform(-0.5, 0.5), high * rng.uniform(0.95, 1.35), EARTH * vec(1.0, 1.15, 1.1) * rng.uniform(0.85, 1.2))
                if rng.random() < 0.4:
                    leaf(x0 + rng.uniform(0.02, 0.05), y0 - up * 0.008, -up * pi / 2 + rng.uniform(-0.4, 0.4), high * rng.uniform(0.35, 0.55), vec(0.21, 0.17, 0.085))
            for yy in (y - 0.168, y + 0.160):
                x = lo + rng.uniform(-0.02, 0.05)
                while x < hi - 0.1:  # A line by the eye, from one arm's reach to the next.
                    to = min(hi, x + rng.uniform(0.55, 0.95))
                    y0, y1 = yy + rng.normal(0, 0.005), yy + rng.normal(0, 0.005)
                    stroke([(x + (to - x) * e, y0 + (y1 - y0) * e + 0.005 * sin(pi * e)) for e in np.linspace(0, 1, 5)], 0.0060 * rng.uniform(0.7, 1.3), EARTH * 0.9)
                    x = to - rng.uniform(-0.03, 0.03)


# ------------------------------------------------------------------------------------------------------------ the light
def chain_to(k, p, drop, links=3):
    for j in range(links):
        k.pole(p - UP * drop * j / links, p - UP * drop * (j + 0.85) / links, 0.005, IRON, k.iron, 4, 1.0, ends=False)


def horn(k, lamps, corner, across, up, normal, rows=6, cols=4, tone=1.0, low=0.30):
    """A pane of horn, yellow and cloudy, brown towards its edges and sooty at its top. In the evening the flame shows through it
    as a soft spot low down, which is laid on top of it as the flames are."""
    flat = lambda a, b: corner + across * a + up * b
    m, glow = k.wax, lamps.batches["flame"] if lamps else None
    seed = k.r.uniform(0, 9)
    old = lambda a, b: vec(0.22, 0.135, 0.052) * (0.42 if glow else 1.0) * tone * (1 - 0.55 * max(abs(2 * a - 1), abs(2 * b - 1)) ** 4) * (1 - 0.5 * max(0.0, b - 0.6) / 0.4) * (0.86 + 0.14 * sin(7 * a + 9 * b + seed))

    def light(a, b):
        d, e = (a - 0.5) * float(np.linalg.norm(across)), (b - low) * float(np.linalg.norm(up))
        near = np.exp(-((d / 0.019) ** 2) - ((e / 0.036) ** 2)) * 1.25
        wide = np.exp(-((d / 0.032) ** 2) - ((e / 0.052) ** 2))
        rim = np.clip(8 * min(a, 1 - a, b, 1 - b), 0, 1)
        return (vec(0.95, 0.52, 0.17) * near + vec(0.50, 0.215, 0.050) * wide + vec(0.010, 0.0035, 0.0007)) * tone * (0.35 + 0.65 * rim)

    xs, ys = (0, 0.18, 0.36, 0.5, 0.64, 0.82, 1) if cols > 2 else (0, 1), (0, 0.10, 0.20, 0.30, 0.42, 0.56, 0.76, 1)
    for a0, a1 in zip(xs, xs[1:]):
        for b0, b1 in zip(ys, ys[1:]):
            q = [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]
            m.brush = np.ones(3)
            m.face([flat(a, b) for a, b in q], normal, [(a * 0.1, b * 0.1) for a, b in q], tones=[old(a, b) for a, b in q])
            if glow:
                glow.brush = np.ones(3)
                glow.face([flat(a, b) + normal * 0.0015 for a, b in q], normal, [(0, 0)] * 4, tones=[light(a, b) for a, b in q])


def wooden_lantern(r, p, strong, half=0.085, high=0.24, chain=0.10, turn=0.0, lit=True, base=WORN * 0.6, gone=None):
    """A box of four sticks between two boards, with horn in its sides and a roof of tin. Somebody made it at a kitchen table."""
    k, rng = r.always, r.r
    chain_to(k, p, chain)
    f = HOUSE.on(turn=turn)
    f.o = np.asarray(p, float) - UP * (chain + 0.03)
    ring = [f.at(0.030 * sin(a), 0.005 + 0.030 * cos(a), 0) for a in np.linspace(0, 2 * pi, 9)]
    for a, b in zip(ring, ring[1:]):
        k.pole(a, b, 0.0045, IRON, k.iron, 4, 1.0, ends=False)
    h = half
    tin = IRON * 2.6
    peak, eave = f.at(0.004, -0.022, 0.003), -0.022 - h * 0.62
    c = [f.at(s * h * 1.16, eave + 0.004 * s * t, t * h * 1.16) for s, t in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    for a, b in zip(c, c[1:] + c[:1]):
        k.tint(k.iron, tin, 0.14)
        k.iron.face([a, b, peak], (a + b) / 2 - f.at(0, eave - h, 0), [(0, 0), (0.18, 0), (0.09, 0.14)], tones=[1.0, 1.0, 0.45])
    for s, t in ((0.5, 0.0), (-0.5, 0.0), (0.0, 0.5), (0.0, -0.5)):  # The smoke goes out here.
        k.pole(f.at(s * h, eave + h * 0.33, t * h), f.at(s * h * 1.25, eave + h * 0.36, t * h * 1.25), 0.009, SOOT * 20, k.iron, 6, 1.0)
    top, foot = eave - 0.004, eave - high
    k.plain(k.oak, f, (-h * 1.06, h * 1.06), (top - 0.016, top), (-h * 1.06, h * 1.06), base * 0.7)
    k.plain(k.oak, f, (-h * 1.12, h * 1.14), (foot - 0.020, foot), (-h * 1.13, h * 1.12), base)
    for s in (-1, 1):
        for t in (-1, 1):
            k.beam(f.at(s * h * 0.94, foot, t * h * 0.94), f.at(s * h * 0.94, top - 0.01, t * h * 0.94), 0.017, 0.017, base * rng.uniform(0.8, 1.15), up=f.z, chip=0.002, ends=False)
    for j, (way, across) in enumerate(((f.z, f.x), (f.x, -f.z), (-f.z, -f.x), (-f.x, f.z))):
        if j == gone:
            continue
        o = f.at(0, foot, 0)
        horn(k, r.evening if lit else None, o + way * h * 0.90 - across * h * 0.90, across * h * 1.8, UP * (high - 0.02), way, tone=rng.uniform(0.8, 1.1))
        # A stick across, where two pieces of horn meet.
        y = foot + (high - 0.02) * (0.62 + 0.03 * j)
        k.beam(o * 1 + UP * (y - foot) + way * h * 0.95 - across * h * 0.86, o + UP * (y - foot) + way * h * 0.95 + across * h * 0.86, 0.009, 0.009, base * 0.9, chip=0, ends=False)
    if lit:
        r.evening.light(f.at(0, foot - 0.14, 0), 0.05, strong, True)
    else:
        k.pole(f.at(0.005, foot, 0), f.at(0.008, foot + 0.035, 0.003), 0.013, WAX_ * 0.6, k.wax, 7, 0.9)
    return f


def tin_lantern(r, p, strong, radius=0.082, high=0.25, chain=0.10, turn=0.0):
    """A drum of thin sheet with two doors of horn in it. It has fallen down more than once."""
    k, rng = r.always, r.r
    chain_to(k, p, chain)
    f = HOUSE.on(turn=turn, roll=2.5)
    f.o = np.asarray(p, float) - UP * (chain + 0.03)
    ring = [f.at(0, 0.005 + 0.032 * cos(a), 0.032 * sin(a)) for a in np.linspace(0, 2 * pi, 9)]
    for a, b in zip(ring, ring[1:]):
        k.pole(a, b, 0.0045, IRON, k.iron, 4, 1.0, ends=False)
    tin, n, dent = IRON * 2.3, 16, rng.uniform(0, 6)
    eave, foot = -0.11, -0.11 - high
    R = lambda a, y: radius * (1 + 0.045 * sin(2 * a + dent) + 0.05 * np.exp(-(((a - 2.2) / 0.5) ** 2) - ((y + 0.22) / 0.05) ** 2) * -1)
    at = lambda a, y, out=1.0: f.at(R(a, y) * out * cos(a), y, R(a, y) * out * sin(a))
    angles = np.linspace(0, 2 * pi, n + 1)
    for (y0, o0), (y1, o1), t in (((-0.022, 0.16), (-0.050, 0.34), 0.6), ((-0.050, 0.34), (eave, 1.10), 0.9), ((eave, 1.10), (eave - 0.016, 1.10), 1.2), ((foot, 1.05), (foot - 0.018, 1.08), 1.1)):
        for a, b in zip(angles, angles[1:]):
            k.tint(k.iron, tin * t, 0.08)
            m_ = (a + b) / 2
            k.iron.face([at(a, y0, o0), at(b, y0, o0), at(b, y1, o1), at(a, y1, o1)], f.way(cos(m_), 0.6 if y0 > eave else 0, sin(m_)), [(a * 0.1, y0), (b * 0.1, y0), (b * 0.1, y1), (a * 0.1, y1)])
    k.tint(k.iron, tin * 0.7, 0.0)
    k.iron.face([at(a, foot - 0.018, 1.06) for a in angles[:-1]], -f.y, [(cos(a) * 0.08, sin(a) * 0.08) for a in angles[:-1]])
    for i, (a, b) in enumerate(zip(angles, angles[1:])):
        m_ = (a + b) / 2
        way = f.way(cos(m_), 0, sin(m_))
        if i % 8 in (0, 1, 2, 3, 4):  # The horn, in one bent piece.
            c = i % 8
            ys = [foot + (eave - 0.016 - foot) * e for e in (0, 0.10, 0.20, 0.30, 0.42, 0.56, 0.76, 1)]
            for y0, y1 in zip(ys, ys[1:]):
                around = lambda e: ((c + e) / 5 - 0.5) * 2
                old = lambda e, y: vec(0.21, 0.125, 0.048) * (1 - 0.5 * abs(around(e)) ** 4) * (1 - 0.55 * max(0.0, (y - foot) / high - 0.55) / 0.45)
                q = [(0, a, y0), (1, b, y0), (1, b, y1), (0, a, y1)]
                k.wax.brush = np.ones(3)
                k.wax.face([at(w_, y, 0.97) for _, w_, y in q], way, [(e * 0.05, y) for e, _, y in q], tones=[old(e, y) for e, _, y in q])
                up_ = lambda y: (y - foot) / high - 0.30
                glow = lambda e, y: vec(0.95, 0.52, 0.17) * np.exp(-((around(e) / 0.30) ** 2) - ((up_(y) / 0.14) ** 2)) + vec(0.60, 0.27, 0.068) * np.exp(-((around(e) / 0.50) ** 2) - ((up_(y) / 0.22) ** 2)) + vec(0.045, 0.016, 0.003)
                m2 = r.evening.batches["flame"]
                m2.brush = np.ones(3)
                m2.face([at(w_, y, 0.99) for _, w_, y in q], way, [(0, 0)] * 4, tones=[glow(e, y) for e, _, y in q])
        else:
            k.tint(k.iron, tin, 0.06)
            k.iron.face([at(a, foot), at(b, foot), at(b, eave), at(a, eave)], way, [(a * 0.1, 0), (b * 0.1, 0), (b * 0.1, 0.25), (a * 0.1, 0.25)])
        if i % 8 in (0, 5):
            k.pole(at(a, foot), at(a, eave), 0.006, tin * 0.9, k.iron, 5, 1.0, ends=False)
    r.evening.light(f.at(0, foot - 0.14, 0), 0.05, strong, True)
    return f


def arm(r, w, x, y, out=0.34):
    """A forged arm with a strut, and a hook at its end. Gives the place of the hook."""
    k = r.always
    k.plain(k.iron, w.f, (x - 0.018, x + 0.018), (y - 0.24, y + 0.06), (0.0, 0.010), IRON, skip="b")
    k.beam(w.f.at(x, y, 0.0), w.f.at(x, y + 0.02, out), 0.014, 0.020, IRON, m=k.iron, chip=0)
    p = [w.f.at(x, y - 0.20 + 0.19 * t, 0.012 + (out * 0.72) * t ** 1.8) for t in np.linspace(0, 1, 7)]
    for a, b in zip(p, p[1:]):
        k.beam(a, b, 0.011, 0.012, IRON, m=k.iron, chip=0, ends=False)
    q = [w.f.at(x, y + 0.02 + 0.022 * sin(t) - 0.010, out + 0.014 * (1 - cos(t))) for t in np.linspace(0, pi * 1.2, 6)]
    for a, b in zip(q, q[1:]):
        k.pole(a, b, 0.006, IRON, k.iron, 5, 1.0, ends=False)
    return w.f.at(x, y + 0.012, out - 0.012)


def tallow(r, f, high, thick=0.0165, strong=0, n=8):
    """A tallow candle that has burnt before: a hollow head, and runs down its side."""
    k, rng = r.always, r.r
    base = WAX_ * vec(1, 0.96, 0.86) * rng.uniform(0.58, 0.95)
    k.tint(k.wax, base, 0.04)
    k.lathe(k.wax, f, [(thick * 1.25, 0), (thick * 1.06, 0.010), (thick * 0.97, high * 0.7), (thick * 1.03, high), (thick * 0.72, high + 0.001), (0, high - 0.006)], n)
    for _ in range(3):
        a, y = rng.uniform(0, 2 * pi), rng.uniform(0.10, 0.8) * high
        k.pole(f.at(thick * 0.96 * cos(a), high, thick * 0.96 * sin(a)), f.at(thick * 1.02 * cos(a), y, thick * 1.02 * sin(a)), 0.0036, base * rng.uniform(0.85, 1.15), k.wax, 3, 1.5, spread=0.03)
    k.pole(f.at(0, high - 0.008, 0), f.at(0.002, high + 0.014, 0.001), 0.0014, vec(1.2, 1.2, 1.2), k.iron, 4, 1.0)
    if strong:
        from loft import flame

        flame(r.evening, f.on(0, high + 0.006, 0, roll=rng.uniform(-9, 9)), strong, rng.uniform(0.036, 0.066))


def hoop(r):
    """The ring of candles: the hoop of a brewing tub on four cords, that goes up and down on a rope over two blocks."""
    k, rng = r.always, r.r
    f = HOUSE.on(MID[0], 2.14, MID[1], turn=11)
    R, n = 0.60, 48
    for j in range(n):  # Eight felloes from a broken wheel, each with its own grain, held by straps of iron.
        a, b = (2 * pi * (j + e) / n for e in (0, 1))
        if j % 6 == 0:
            k.oak.kind = 2 if j % 12 else 0
            k.tint(k.oak, vec(0.46, 0.42, 0.36) * rng.uniform(0.7, 1.15), 0.04)
        r0, r1, low, top_ = R - 0.045, R + 0.006, 0.004 * sin(j * 0.65), 0.060
        at = lambda rr, y, q: f.at(rr * cos(q), y, rr * sin(q))
        m_ = (a + b) / 2
        arc = R * (b - a)
        for (ra, ya), (rb, yb), way, wide_ in (((r0, low), (r1, low), (0, -1), 0.05), ((r1, low), (r1, top_), (1, 0), 0.06), ((r1, top_), (r0, top_), (0, 1), 0.05), ((r0, top_), (r0, low), (-1, 0), 0.06)):
            k.oak.face([at(ra, ya, a), at(rb, yb, a), at(rb, yb, b), at(ra, ya, b)], f.way(way[0] * cos(m_), way[1], way[0] * sin(m_)), [(0, -j * arc), (wide_, -j * arc), (wide_, -(j + 1) * arc), (0, -(j + 1) * arc)])
        if j % 6 == 0:
            g = Frame_at(f.at(R - 0.020, 0.030, 0) * 0 + f.at((R - 0.020) * cos(a), 0.030, (R - 0.020) * sin(a)), 0)
            out, side = f.way(cos(a), 0, sin(a)), f.way(-sin(a), 0, cos(a))
            g.x, g.y, g.z = side, UP, out
            k.plain(k.iron, g, (-0.016, 0.016), (-0.036, 0.034), (-0.030, 0.030), IRON * 1.1)
    k.oak.kind = None
    # A cross of laths within it, to keep it round.
    for a in (0.15, 0.15 + pi / 2):
        k.beam(f.at(-R * cos(a), 0.018, -R * sin(a)), f.at(R * cos(a), 0.018, R * sin(a)), 0.034, 0.016, WORN * 0.55, chip=0.003)
    top = f.at(0, 0.52, 0)
    for j in range(4):
        a = pi / 4 + j * pi / 2
        p = f.at((R - 0.006) * cos(a), 0.07, (R - 0.006) * sin(a))
        k.pole(p, top, 0.0055, HEMP * 0.62, k.rope_batch, 5, 1.0, ends=False)
        k.pole(p - UP * 0.085, p, 0.0075, HEMP * 0.58, k.rope_batch, 5, 1.0)
    k.lathe(k.rope_batch, f.on(0, 0.50, 0), [(0.006, -0.03), (0.017, -0.01), (0.019, 0.015), (0.012, 0.04), (0.007, 0.05)], 7)
    strong = 320_000
    for j in range(12):
        a = 2 * pi * (j + 0.5) / 12 + rng.uniform(-0.05, 0.05)
        g = f.on((R - 0.008) * cos(a), 0.072, (R - 0.008) * sin(a), turn=degrees(-a), roll=rng.uniform(-6, 6), pitch=rng.uniform(-4, 4))
        k.tint(k.iron, IRON * 1.1, 0.1)
        k.lathe(k.iron, g, [(0.010, -0.002), (0.040, 0.004), (0.046, 0.013), (0.040, 0.009), (0.0, 0.006)], 8)
        high = (0.128, 0.060, 0.101, 0.045, 0.0, 0.145, 0.071, 0.050, 0.112, 0.0, 0.085, 0.045)[j] * rng.uniform(0.94, 1.06)  # Whoever lights them takes a new one where the old has run out.
        # Two of them are burnt out, and nobody has put new ones in.
        if j in (4, 9):
            k.tint(k.wax, WAX_ * 0.7, 0.1)
            k.lathe(k.wax, g, [(0.034, 0.010), (0.022, 0.016), (0.012, 0.026), (0.0, 0.020)], 8)
        else:
            tallow(r, g.on(0, 0.007, 0), high, 0.0155, strong, 7)
        for _ in range(int(rng.integers(1, 4))):  # What ran over has set as it ran, down the side of the wood.
            b, drop = rng.uniform(-0.9, 0.9), rng.uniform(0.025, 0.075)
            p = g.at(0.030 + 0.012 * cos(b), 0.008, 0.041 * sin(b))
            q = g.at(0.018 + 0.002 * rng.random(), -drop, 0.041 * sin(b) * 1.05)
            k.pole(p, q, rng.uniform(0.005, 0.009), WAX_ * 0.9, k.wax, 4, 0.5)
            k.pole(q, q - UP * 0.008, 0.0045, WAX_ * 0.9, k.wax, 4, 0.3)
    for a, colour, long in ((0.0, MADDER, 0.34), (2 * pi * 3 / 12, WELD, 0.24), (2 * pi * 5 / 12, WOAD, 0.38), (2 * pi * 8 / 12, FLAX, 0.22), (2 * pi * 9 / 12, MADDER, 0.28)):
        p = f.at((R + 0.006) * cos(a), 0.0, (R + 0.006) * sin(a))
        for e in (-0.012, 0.016):
            ribbon(k, p + f.way(-sin(a), 0, cos(a)) * e, long * rng.uniform(0.75, 1.1), 0.024, colour, a + pi / 2 + degrees(f.x[0]) * 0, 7, 0.035)
    # The rope: up to a block on a joist, along under the boards to another by the west wall, and down to its cleat.
    wall = r.w["west"]
    over, side = HOUSE.at(MID[0], 2.83, MID[1]), HOUSE.at(0.72, 2.80, MID[1] - 0.72)
    cleat = wall.f.at(wall.at(MID[1] - 0.72), 1.34, 0.075)
    k.rope([top, over], 0.0085, HEMP * 0.66, 6)
    k.rope([over + UP * 0.03, side + UP * 0.03], 0.0085, HEMP * 0.66, 6, slack=0.035, parts=6)
    k.rope([side + vec(-0.03, 0, 0), cleat], 0.0085, HEMP * 0.66, 6, slack=0.01, parts=3)
    for p, way in ((over, side - over), (side, over - side)):
        block(k, p, way)
    k.beam(wall.f.at(wall.at(MID[1] - 0.72), 1.34, 0.03), cleat + wall.f.z * 0.01, 0.05, 0.05, WORN * 0.6, chip=0.005)
    x = wall.at(MID[1] - 0.72)
    k.pole(wall.f.at(x, 1.25, 0.075), wall.f.at(x, 1.45, 0.085), 0.016, WORN * 0.8, n=7, thin=0.8)
    for j in range(5):  # Turns about the cleat, and the coil that hangs on it.
        y = 1.30 + 0.018 * j
        q = [wall.f.at(x + 0.026 * cos(e), y + 0.018 * sin(e + j), 0.078 + 0.024 * sin(e)) for e in np.linspace(0, 2 * pi, 8)]
        for a, b in zip(q, q[1:]):
            k.pole(a, b, 0.008, HEMP * 0.66, k.rope_batch, 4, 1.0, ends=False)
    for j in range(5):
        wide, drop, lean = 0.075 + 0.010 * ((j * 2) % 5), 0.33 + 0.030 * ((j * 3) % 5), 0.012 * ((j * 2) % 3 - 1)
        q = [wall.f.at(x + lean * (1 - cos(e)) + wide * sin(e) * (0.55 + 0.45 * (0.5 - 0.5 * cos(e)) ** 0.5), 1.335 - drop * (0.5 - 0.5 * cos(e)), 0.066 + 0.011 * j + 0.008 * sin(3 * e + j)) for e in np.linspace(0, 2 * pi, 16)]
        for a, b in zip(q, q[1:]):
            k.pole(a, b, 0.0078, HEMP * (0.62 + 0.02 * j), k.rope_batch, 4, 1.0, ends=False, spread=0.02)


def block(k, p, way):
    """A wooden block with its wheel under a joist."""
    a = degrees(atan2(-way[2], way[0]))
    f = HOUSE.on()
    c = Frame_at(p, a)
    for z in (-0.019, 0.019):
        q = [(0.042 * cos(e) * (1.0 if sin(e) < 0 else 0.9), 0.062 * sin(e) + 0.012) for e in np.linspace(0, 2 * pi, 11)[:-1]]
        for s in (-1, 1):
            k.tint(k.turned, WORN * vec(0.42, 0.36, 0.30), 0.05)
            k.turned.face([c.at(x, y, z + s * 0.007) for x, y in q], c.z * s, [(y, x) for x, y in q])
        for (x0, y0), (x1, y1) in zip(q, q[1:] + q[:1]):
            k.turned.face([c.at(x0, y0, z - 0.007), c.at(x1, y1, z - 0.007), c.at(x1, y1, z + 0.007), c.at(x0, y0, z + 0.007)], c.way(x0 + x1, y0 + y1, 0), [(0, 0), (0.02, 0), (0.02, 0.01), (0, 0.01)])
    k.pole(c.at(0, 0, -0.011), c.at(0, 0, 0.011), 0.032, WORN * vec(0.30, 0.26, 0.22), k.turned, 12, 1.0)
    k.pole(c.at(0, 0, -0.030), c.at(0, 0, 0.030), 0.006, IRON, k.iron, 5, 1.0)
    k.pole(c.at(0, 0.06, 0), c.at(0, 0.11, 0), 0.007, IRON, k.iron, 5, 1.0, ends=False)


def Frame_at(p, turn):
    f = HOUSE.on()
    from math import radians

    a = radians(turn)
    f.x, f.y, f.z, f.o = vec(cos(a), 0, -sin(a)), UP, vec(sin(a), 0, cos(a)), np.asarray(p, float)
    return f


def sconce(r, w, x, y, strong, high=0.10, kind="board"):
    """What holds a candle by a wall. They have come here one by one: a bracket with a board behind it, black over the flame; an iron
    arm with a spike; a bit of a beam with a dish of clay on it; and a board whose bracket has broken off."""
    k, rng = r.always, r.r
    if kind in ("board", "broken"):
        lean = (lambda a, b: w.f.at(x + a * cos(0.16) - b * sin(0.16), y + b * cos(0.16) + a * sin(0.16), 0.0)) if kind == "broken" else None
        if lean:
            k.tint(k.oak, WORN * 0.5, 0.05)
            g = w.f.on(x, y, 0.0, roll=-9)
            k.plain(k.oak, g, (-0.06, 0.06), (-0.12, 0.22), (0.0, 0.018), WORN * 0.55, skip="b")
            k.plain(k.oak, g, (-0.045, 0.045), (-0.030, 0.0), (0.018, 0.030), WORN * 0.95)
            k.pole(g.at(0.0, 0.17, 0.0), g.at(0.0, 0.172, 0.03), 0.006, IRON, k.iron, 5, 1.0)
            k.tint(k.clay, SOOT, 0.0)
            k.clay.face([g.at(a, b, 0.0192) for a, b in ((-0.014, 0.06), (0.018, 0.06), (0.032, 0.13), (0.010, 0.205), (-0.012, 0.20), (-0.030, 0.13))], w.f.z, [(0, 0)] * 6)
            return
        k.plain(k.oak, w.f, (x - 0.065, x + 0.065), (y - 0.10, y + 0.24), (0.0, 0.020), WORN * 0.55, skip="b")
        k.tint(k.clay, SOOT, 0.0)
        k.tint(k.sawn, SOOT * 2.2, 0.0)  # Charred, most where the flame licks it.
        for (ya, yb), (ta, tb) in zip(((0.03, 0.12), (0.12, 0.239)), ((1.9, 0.55), (0.55, 0.95))):
            for xa, xb, l_, r_ in ((-0.064, 0.0, 1.9, 0.7), (0.0, 0.064, 0.7, 1.9)):
                k.sawn.face([w.f.at(x + xa, y + ya, 0.0212), w.f.at(x + xb, y + ya, 0.0212), w.f.at(x + xb, y + yb, 0.0212), w.f.at(x + xa, y + yb, 0.0212)], w.f.z, [(xa, ya), (xb, ya), (xb, yb), (xa, yb)], tones=[ta * l_, ta * r_, tb * r_, tb * l_])
        k.beam(w.f.at(x, y - 0.012, 0.015), w.f.at(x, y - 0.012, 0.15), 0.10, 0.022, WORN * 0.66, chip=0.004)
        k.beam(w.f.at(x, y - 0.095, 0.02), w.f.at(x, y - 0.024, 0.105), 0.026, 0.026, WORN * 0.5, up=w.f.z, chip=0, ends=False)
        dish = IRON * 1.3
    elif kind == "iron":
        k.pole(w.f.at(x, y - 0.03, -0.01), w.f.at(x, y - 0.020, 0.13), 0.0085, IRON * 1.1, k.iron, 6, 0.9)
        p = [w.f.at(x, y - 0.13 + 0.105 * t ** 0.6, 0.004 + 0.085 * t) for t in np.linspace(0, 1, 5)]
        for a, b in zip(p, p[1:]):
            k.pole(a, b, 0.0055, IRON, k.iron, 5, 1.0, ends=False)
        k.plain(k.oak, w.f, (x - 0.060, x + 0.055), (y - 0.20, y + 0.06), (0.0, 0.022), WORN * 0.42, skip="b")
        k.plain(k.iron, w.f, (x - 0.015, x + 0.015), (y - 0.17, y + 0.02), (0.020, 0.027), IRON, skip="b")
        k.pole(w.f.at(x, y - 0.022, 0.095), w.f.at(x, y + 0.004, 0.095), 0.007, IRON, k.iron, 6, 1.0)
        dish = IRON * 1.0
    else:
        k.beam(w.f.at(x, y - 0.045, 0.0), w.f.at(x, y - 0.045, 0.17), 0.125, 0.085, WORN * 0.50, chip=0.012, cut=0.3)
        dish = None
    g = w.f.on(x, y if kind != "clay" else y - 0.002, 0.095)
    if dish is None:
        k.tint(k.clay, CLAY * 1.1, 0.08)
        k.lathe(k.clay, g, [(0.032, 0.0), (0.056, 0.020), (0.053, 0.023), (0.028, 0.008), (0.0, 0.007)], 11)
    else:
        k.tint(k.iron, dish, 0.1)
        k.lathe(k.iron, g, [(0.030, 0.0), (0.050, 0.010), (0.046, 0.012), (0.0, 0.004)], 10)
    k.tint(k.wax, WAX_ * 0.9, 0.05)
    k.lathe(k.wax, g, [(0.036, 0.009), (0.020, 0.014), (0.0, 0.015)], 8)
    tallow(r, g.on(0, 0.006, 0), high, 0.017, strong)


# ------------------------------------------------------------------------------------------------------------ the things
def thresholds(r):
    """The boards in the two ways in are the most trodden in the house: grey, hollow in their middle, and dark along the posts."""
    k, w = r.always, r.w["east"]
    for key, a, b, lo, hi, door in w.holes:
        if key == "window":
            continue
        deep = (door.line[2] - door.line[1]) / 2
        cut_ = [-deep - 0.01, -deep * 0.52, 0.055]
        for j, (z0, z1) in enumerate(zip(cut_, cut_[1:])):
            plank(k, w.f, (a + 0.002, b - 0.002), (z0 + 0.002, z1 - 0.002), 0.0165 - 0.001 * j, 0.012, vec(0.30, 0.245, 0.18) * (1.0, 0.86)[j % 2], parts=9, worn=((a + b) / 2 - 0.25, (a + b) / 2 + 0.3), dirty=0.55)
            for x in (a + 0.10, (a + b) / 2, b - 0.11):
                for e in (0.3, 0.7):
                    nail(k, w.f.at(x, 0.0175 - 0.001 * j, z0 + (z1 - z0) * e), 0.0075, IRON * 1.6)


def stage(r):
    """Old planks on three baulks: a doorstep high, so that the four who play are seen over the heads."""
    k, rng = r.k, r.r
    u0, u1, v0, v1, top = STAGE
    f = place(u0, 0, v0)
    wide, deep = u1 - u0, v1 - v0
    # The four of the band: fiddle, pipe and tabor, lute and voice, in a bow, each on what there was. `high` is that of the boards under them.
    for u, v, looks in ((2.06, 18.42, 24), (2.92, 17.96, 8), (3.72, 18.08, -4), (4.80, 18.40, -22)):
        r.spot("work", u, v, looks, seat=(u, v), high=top)
    g = place(0, top, 0)
    stool(k, g.on(1.60, 0, 18.20, turn=15), 0.45, 0.17, 3)
    chopping_block(k, g.on(2.78, 0, 17.52, turn=20))  # The one with the tabor sits on a block.
    k.tint(k.cloth, vec(0.190, 0.120, 0.060), 0.04)  # With a cushion on it.
    k.lathe(k.cloth, g.on(2.79, 0.425, 17.53, turn=10), [(0.140, 0.0), (0.178, 0.018), (0.160, 0.040), (0.085, 0.050), (0.0, 0.041)], 11)
    cask_chair(k, g.on(3.70, 0, 17.58, turn=-10))
    boarded_stool(k, g.on(5.24, 0, 18.14, turn=-52), 0.47)
    # What is not in use has been pushed back against the wall.
    box(k, g.on(5.40, 0, 17.19, turn=7))
    foot(g.at(5.30, 0, 17.19), 0.09, g.at(5.50, 0, 17.19))
    mug(k, g.on(2.10, 0, 17.92, turn=30), kind="staves")
    foot(g.at(2.10, 0, 17.92), 0.04)
    mug(k, g.on(3.20, 0, 17.66, turn=200), 0.040, 0.10, "clay")
    k.jug(g.on(3.20, 0, 17.30, turn=120), 0.088, 0.25, CLAY * 1.05, n=12)
    foot(g.at(3.20, 0, 17.30), 0.06)
    # The pipe lies where its player sat.
    k.pole(g.at(2.60, 0.476, 17.50), g.at(2.90, 0.479, 17.60), 0.009, vec(0.27, 0.16, 0.08), k.turned, 7, 1.25)
    for x in (0.16, wide / 2 + 0.1, wide - 0.2):
        k.beam(f.at(x, 0.092, 0.01), f.at(x, 0.092, deep - 0.05), 0.20, 0.184, TIMBER * 0.85, chip=0.016, cut=0.8)
    n = 6
    for j in range(n):
        a, b = (0.005 + (deep - 0.005) * (j + e) / n for e in (0, 1))
        x0, x1 = -rng.uniform(0.0, 0.05), wide + rng.uniform(0.0, 0.06)
        joint = [x0, x1] if j % 3 else [x0, wide * 0.53, x1]
        for c, d in zip(joint, joint[1:]):
            feet = [q for q in (0.85, 1.85, 2.85, 3.80) if c < q < d] if 2 <= j <= 4 else []
            y = top - rng.uniform(0, 0.005)
            plank(k, f, (c + 0.003, d - 0.003), (a + 0.003, b - 0.003 if j < n - 1 else b + 0.0), y, 0.052, PINE * vec(1.0, 1.02, 1.04) * rng.uniform(0.84, 1.10), parts=max(3, round((d - c) / 0.5)), worn=feet, dirty=0.34, m=k.strip)
            for x in (0.16, wide / 2 + 0.1, wide - 0.2):
                if c < x < d:
                    for e in (0.25, 0.75):
                        nail(k, f.at(x + rng.uniform(-0.03, 0.03), y + 0.001, a + (b - a) * e), 0.008)
    # Boards before the baulks, scuffed by every toe, and back under the edge. One has sunk, one is two narrow ones, and one is gone.
    for a, b, lo, h, drop, wood in ((0.03, 1.72, 0.010, 0.158, 0.012, PINE * 0.40), (2.72, 3.66, 0.008, 0.088, -0.010, ELM * 0.55), (2.66, 3.60, 0.094, 0.166, 0.006, PINE * 0.34), (3.68, wide - 0.02, 0.012, 0.170, 0.0, PINE * 0.46)):
        k.tint(k.strip, wood, 0.06)
        for x0, x1 in zip(np.linspace(a, b, 5), np.linspace(a, b, 5)[1:]):
            d0, d1 = (-drop * (x - a) / (b - a) for x in (x0, x1))
            k.strip.face([f.at(x0, max(0.004, lo + d0), deep - 0.085), f.at(x1, max(0.004, lo + d1), deep - 0.085), f.at(x1, h + d1, deep - 0.090), f.at(x0, h + d0, deep - 0.090)], f.z, [(-h / 2, -x0), (-h / 2, -x1), (h / 2, -x1), (h / 2, -x0)], tones=[0.50, 0.50, 0.85, 0.85])
        for x in (a + 0.07, b - 0.07):
            for y in (lo + 0.03, h - 0.03):
                g_ = frame_to(f.at(x, y, deep - 0.084), f.z)
                k.iron.brush = IRON
                k.lathe(k.iron, g_, [(0.008, 0.0), (0.0, 0.003)], 5)
    k.tint(k.strip, ELM * 0.5, 0.05)
    for x, s in ((0.03, -1), (wide - 0.04, 1)):
        for z0, z1 in zip(np.linspace(0.02, deep - 0.04, 5), np.linspace(0.02, deep - 0.04, 5)[1:]):
            k.strip.face([f.at(x, 0.006, z0), f.at(x, 0.006, z1), f.at(x, 0.168, z1), f.at(x, 0.168, z0)], f.x * s, [(-0.08, -z0), (-0.08, -z1), (0.08, -z1), (0.08, -z0)], tones=[0.55, 0.55, 1.1, 1.1])
    k.solid(f, (-0.02, wide + 0.03), (0, deep), (0, top))
    foot(f.at(0.03, 0, deep - 0.06), 0.03, f.at(wide - 0.03, 0, deep - 0.06))
    foot(f.at(wide - 0.07, 0, 0.0), 0.03, f.at(wide - 0.07, 0, deep - 0.06))
    r.stairs.append(k.solids[-1])
    k.tint(k.clay, SOOT * 0.5, 0.0)
    k.clay.face([f.at(*q) for q in ((0, 0.004, 0), (wide, 0.004, 0), (wide, 0.004, deep - 0.3), (0, 0.004, deep - 0.3))], UP, [(0, 0)] * 4)


def stool(k, f, high=0.46, r=0.17, legs=3, tint=vec(1, 1, 1)):
    """Three legs wedged through a round of wood, and hollowed by those who sat on it."""
    rng = k.r
    k.tint(k.turned, vec(0.255, 0.165, 0.095) * tint, 0.12)
    k.lathe(k.turned, f, [(0.0, high - 0.045), (r * 0.93, high - 0.045), (r, high - 0.030), (r * 1.005, high - 0.010), (r * 0.95, high)], 16)
    k.tint(k.sawn, vec(0.255, 0.165, 0.095) * tint, 0.06)
    wide = 0.13 / r
    for r0, r1, y0, y1, a_, b_ in ((0.0, 0.5, -0.009, -0.006, 1.25, 1.15), (0.5, 0.95, -0.006, 0.0, 1.15, 0.72)):
        for j in range(16):
            q = [(rr, y, e) for rr, y, e in ((r0, y0, j), (r0, y0, j + 1), (r1, y1, j + 1), (r1, y1, j)) if rr or e == j]
            p = [(rr * r * cos(2 * pi * e / 16), high + y, rr * r * sin(2 * pi * e / 16)) for rr, y, e in q]
            keep = k.sawn.shift, k.sawn.tile
            k.sawn.face([f.at(*c) for c in p], f.y, [(c[0] * wide, c[2]) for c in p], tones=[a_ if rr == r0 else b_ for rr, y, e in q])
            k.sawn.shift, k.sawn.tile = keep
    for j in range(legs):
        a = 2 * pi * j / legs + 0.4 + rng.uniform(-0.08, 0.08)
        c, s = cos(a), sin(a)
        k.pole(f.at(r * 1.20 * c, 0, r * 1.20 * s), f.at(r * 0.56 * c, high - 0.035, r * 0.56 * s), 0.019, vec(0.20, 0.13, 0.075) * tint, k.turned, 7, 1.12, ends=False)
        k.tint(k.turned, vec(0.12, 0.08, 0.05), 0.1)
        q = [f.at(r * 0.53 * c + 0.016 * cos(e), high - 0.0045, r * 0.53 * s + 0.016 * sin(e)) for e in np.linspace(0, 2 * pi, 8)[:-1]]
        k.turned.face(q, f.y, [(0.01 * i, 0) for i in range(7)])
    k.drum(f, r, (0, high))
    for j in range(legs):
        a = 2 * pi * j / legs + 0.4
        foot(f.at(r * 1.2 * cos(a), 0, r * 1.2 * sin(a)), 0.018)


def tub(k, f, r, high, solid=True, full=None, base=WORN * 0.66, hoops=(0.14, 0.80)):
    """Staves and hoops, turned upside down if nothing is in it."""
    foot(f.o, r)
    n = 18
    for j in range(n):
        a, b = (2 * pi * (j + e) / n for e in (0.02, 0.98))
        k.tint(k.oak, base, 0.16)
        rows = [(r, 0.0), (r * 0.94, high)]
        q = [f.at(rr * cos(e), y, rr * sin(e)) for (rr, y), e in ((rows[0], a), (rows[0], b), (rows[1], b), (rows[1], a))]
        o = [f.way(cos(e), 0.06, sin(e)) for e in (a, b, b, a)]
        k.oak.face(q, o[0] + o[1], [(r * a, 0), (r * b, 0), (r * b, -high), (r * a, -high)], o)
    if full is None:
        for j in range(4):
            z0, z1 = (r * 0.93 * (-1 + 2 * (j + e) / 4) for e in (0.01, 0.99))
            x0, x1 = (((r * 0.93) ** 2 - min(z * z, (r * 0.93) ** 2)) ** 0.5 for z in (z0, z1))
            k.tint(k.oak, base * 1.15, 0.12)
            c = [(-x0, z0), (x0, z0), (x1, z1), (-x1, z1)]
            k.oak.face([f.at(x, high - 0.012, z) for x, z in c], f.y, [(z, -x) for x, z in c])
        k.tint(k.oak, base * 0.9, 0.05)
        k.lathe(k.oak, f, [(r * 0.94, high), (r * 0.86, high), (r * 0.86, high - 0.014)], n)
    else:
        k.tint(k.oak, base * 0.8, 0.05)
        k.lathe(k.oak, f, [(r * 0.94, high), (r * 0.865, high), (r * 0.875, high * 0.70)], n)
        k.tint(k.straw if full is SAND else k.wax, full, 0.03)
        k.lathe(k.straw if full is SAND else k.wax, f, [(r * 0.875, high * 0.74), (r * 0.5, high * 0.78), (0, high * 0.80)], n)
    for y in hoops:
        rr = r * (1 - 0.06 * y) + 0.003
        k.tint(k.turned, vec(0.17, 0.115, 0.065), 0.1)
        k.lathe(k.turned, f, [(rr + 0.003, high * y - 0.016), (rr + 0.003, high * y + 0.016), (rr - 0.003, high * y + 0.019)], n)
    if solid:
        k.drum(f, r, (0, high))


SAND = vec(0.40, 0.31, 0.19)


def chopping_block(k, f):
    """A length of a trunk from the yard, with the marks of the axe in it. One can sit on it."""
    r, n = k.r, 15
    rim = lambda a: 0.172 * (1 + 0.055 * sin(2 * a + 1) + 0.03 * sin(5 * a))
    foot(f.o, 0.18)
    for j in range(n):
        a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
        k.tint(k.skin, vec(0.14, 0.10, 0.068), 0.10)
        rows = [(1.10, 0.0), (1.0, 0.10), (0.98, 0.30), (1.0, 0.42)]
        for (q0, y0), (q1, y1) in zip(rows, rows[1:]):
            o = [f.way(cos(e), 0.0, sin(e)) for e in (a, b, b, a)]
            k.skin.face([f.at(rim(a) * q0 * cos(a), y0, rim(a) * q0 * sin(a)), f.at(rim(b) * q0 * cos(b), y0, rim(b) * q0 * sin(b)), f.at(rim(b) * q1 * cos(b), y1, rim(b) * q1 * sin(b)), f.at(rim(a) * q1 * cos(a), y1, rim(a) * q1 * sin(a))], o[0] + o[1], [(a * 0.17, y0), (b * 0.17, y0), (b * 0.17, y1), (a * 0.17, y1)], o, [0.6 if y0 == 0 else 1.0] * 2 + [1.0, 1.0])
        k.tint(k.oak, ASH / OAK * 0.50, 0.03)
        k.oak.face([f.at(rim(a) * cos(a), 0.42, rim(a) * sin(a)), f.at(rim(b) * cos(b), 0.42, rim(b) * sin(b)), f.at(0.0, 0.424, 0.0)], f.y, [(rim(a) * cos(a), rim(a) * sin(a) * 0.3), (rim(b) * cos(b), rim(b) * sin(b) * 0.3), (0, 0)], tones=[0.7, 0.7, 1.15])
    for _ in range(9):
        x, z, a, l = r.uniform(-0.09, 0.09), r.uniform(-0.09, 0.09), r.uniform(-0.5, 0.5), r.uniform(0.03, 0.07)
        d, e = vec(cos(a), 0, sin(a)) * l, vec(-sin(a), 0, cos(a)) * 0.0022
        c = vec(x, 0.4255, z)
        k.tint(k.clay, SOOT * 0.8, 0.0)
        k.clay.face([f.at(*(c - d)), f.at(*(c + e)), f.at(*(c + d)), f.at(*(c - e))], f.y, [(0, 0)] * 4)
    k.drum(f, 0.18, (0, 0.42))


def boarded_stool(k, f, high=0.46, wide=0.40, deep=0.25):
    """A seat of five boards, as a joiner makes them for nobody in particular: two ends with a notch for feet, a rail on each side."""
    wood = ELM * k.r.uniform(0.85, 1.05)
    plank(k, f, (-wide / 2, wide / 2), (-deep / 2, deep / 2), high, 0.028, wood * 1.15, parts=4, worn=(0.0,))
    for s in (-1, 1):
        x0, x1 = s * (wide / 2 - 0.035), s * (wide / 2 - 0.065)  # At the floor, and under the seat.
        half = deep / 2 - 0.018
        edge = [(-half - 0.008, 0.0), (-0.050, 0.0), (0.0, 0.10), (0.050, 0.0), (half + 0.008, 0.0), (half, high - 0.028), (-half, high - 0.028)]
        for t, way in ((0.011, 1), (-0.011, -1)):
            k.tint(k.sawn, wood * 0.72, 0.05)
            at = lambda z, y: f.at(x0 + (x1 - x0) * y / high + t, y, z)
            for part in ((0, 1, 2, 6), (2, 3, 4, 5), (2, 5, 6)):
                q = [edge[i] for i in part]
                k.sawn.shift = np.zeros(2)
                k.sawn.face([at(*e) for e in q], f.x * way, [(z, -y) for z, y in q], tones=[0.55 if y == 0 else 1.0 for z, y in q])
        for z, y0 in ((-half - 0.008, 0.0), (half + 0.008, 0.0)):
            a = np.sign(z)
            k.tint(k.sawn, wood * 0.6, 0.05)
            k.sawn.face([f.at(x0 - 0.011, 0, z), f.at(x0 + 0.011, 0, z), f.at(x1 + 0.011, high - 0.028, a * half), f.at(x1 - 0.011, high - 0.028, a * half)], f.z * a, [(-0.01, 0), (0.01, 0), (0.01, -high), (-0.01, -high)])
        foot(f.at(x0, 0, -half), 0.012, f.at(x0, 0, half))
    for s in (-1, 1):
        k.beam(f.at(-wide / 2 + 0.05, high - 0.068, s * (deep / 2 - 0.018)), f.at(wide / 2 - 0.05, high - 0.068, s * (deep / 2 - 0.018)), 0.016, 0.075, wood / ELM * WORN * 0.62, chip=0.003)
    k.solid(f, (-wide / 2, wide / 2), (-deep / 2, deep / 2), (0, high))


def box(k, f):
    """A small box for strings and rosin, with its lid askew."""
    base = WORN * 0.78
    k.plain(k.oak, f, (-0.17, 0.17), (0.0, 0.13), (-0.10, 0.10), base, skip="ud")
    k.plain(k.oak, f, (-0.155, 0.155), (0.02, 0.05), (-0.085, 0.085), base * 0.4, skip="d")
    g = f.on(-0.02, 0.132, -0.045, turn=9, pitch=-6)
    k.plain(k.oak, g, (-0.18, 0.18), (0.0, 0.014), (-0.105, 0.105), base * 1.15)
    for x in (-0.10, 0.02, 0.09):
        k.coil(f.on(x, 0.052, 0.045), 0.030, 2, 0.0018, vec(0.9, 0.75, 0.5))


def settle(r, v0, v1):
    """The old seat by the door: a back, two carved ends, and a box under the seat that no longer locks."""
    k, w = r.k, r.w["west"]
    long = v1 - v0
    f = w.f.on(w.at(v1), 0, 0.05)
    base, seat = WORN * vec(0.50, 0.50, 0.50), vec(0.138, 0.100, 0.070)
    n = 5
    for j in range(n):
        y0, y1 = (0.462 + 0.758 * (j + e) / n for e in (0, 1))
        k.tint(k.strip, seat * k.r.uniform(0.75, 1.42) if j != 3 else PINE * 0.60, 0.10)
        half = (y1 - y0) / 2
        for a, b in zip(np.linspace(0, long, 9), np.linspace(0, long, 9)[1:]):
            sit = [(0.85 + 0.75 * abs(sin(pi * x / long * 4)) * (1 if 0.6 < y0 < 1.0 else 0.35)) for x in (a, b)]
            k.strip.face([f.at(a, y0 + 0.003, 0.05 - 0.05 * y0), f.at(b, y0 + 0.003, 0.05 - 0.05 * y0), f.at(b, y1 - 0.003, 0.05 - 0.05 * y1), f.at(a, y1 - 0.003, 0.05 - 0.05 * y1)], f.z, [(-half, -a), (-half, -b), (half, -b), (half, -a)], tones=[sit[0], sit[1], sit[1], sit[0]])
    k.tint(k.clay, SOOT, 0.0)
    k.clay.face([f.at(a, y, -0.012) for a, y in ((0, 0.45), (long, 0.45), (long, 1.24), (0, 1.24))], f.z, [(0, 0)] * 4)
    k.beam(f.at(-0.02, 1.245, 0.015), f.at(long + 0.02, 1.245, 0.015), 0.085, 0.06, base * 1.1, chip=0.012, cut=0.6)
    plank(k, f, (0.03, long - 0.03), (0.03, 0.44), 0.47, 0.035, seat * 1.7, parts=8, worn=[long * (j + 0.5) / 4 for j in range(4)], m=k.strip)
    for j in range(5):
        a, b = (0.03 + (long - 0.06) * (j + e) / 5 for e in (0, 1))
        k.tint(k.strip, seat * k.r.uniform(0.85, 1.2), 0.10)
        half = (b - a) / 2
        k.strip.face([f.at(a + 0.003, 0.05, 0.405), f.at(b - 0.003, 0.05, 0.405), f.at(b - 0.003, 0.435, 0.405), f.at(a + 0.003, 0.435, 0.405)], f.z, [(-half, 0), (half, 0), (half, -0.4), (-half, -0.4)], tones=[0.5, 0.5, 1.15, 1.15])
    k.beam(f.at(0.0, 0.05, 0.41), f.at(long, 0.05, 0.41), 0.05, 0.09, base * 0.7, chip=0.008, cut=0.6)
    # Ends cut from one plank, with a shoulder and an arm.
    edge = [(0.0, 0.0), (0.46, 0.0), (0.46, 0.64), (0.445, 0.685), (0.40, 0.70), (0.20, 0.715), (0.155, 0.75), (0.14, 0.82), (0.13, 1.27), (0.11, 1.30), (0.0, 1.30)]
    for x0, x1 in ((-0.045, 0.0), (long, long + 0.045)):
        for x, s in ((x0, -1), (x1, 1)):
            k.tint(k.oak, base * 2.5, 0.05)
            fan(k.oak, [f.at(x, y, z) for z, y in edge], f.x * s, [(z, -y) for z, y in edge], f.at(x, 0.35, 0.2), (0.2, -0.35))
        for (za, ya), (zb, yb) in zip(edge[1:], edge[2:]):
            k.tint(k.oak, base * 1.25, 0.03)
            k.oak.face([f.at(x0, ya, za), f.at(x1, ya, za), f.at(x1, yb, zb), f.at(x0, yb, zb)], f.way(0, zb - za if abs(zb - za) > 1e-6 else 0, 0) * -1 + f.z * (yb - ya), [(0, -ya), (0.045, -ya), (0.045, -yb), (0, -yb)])
    k.solid(f, (-0.05, long + 0.05), (-0.05, 0.45), (0, 1.3))
    foot(f.at(-0.03, 0, 0.40), 0.06, f.at(long + 0.03, 0, 0.40))
    seats(r, f.on(0, 0, 0.24), [long * (j + 0.5) / 4 for j in range(4)], 0.47, 0.56)
    return f


def fan(m, points, normal, uv, middle, at, tone=1.0):
    """A flat piece with bays in its edge, about a place from which all of it is seen."""
    n = len(points)
    for j in range(n):
        i = (j + 1) % n
        m.face([middle, points[j], points[i]], normal, [at, uv[j], uv[i]], tones=[tone] * 3)


def log_bench(r, v0, v1):
    """A plank with the bark still on its edge, on three lengths of a trunk."""
    k, w = r.k, r.w["west"]
    f, long = w.f.on(w.at(v1), 0, 0), v1 - v0
    x = [long * (j + 0.5) / 5 for j in range(5)]
    plank(k, f, (0, long), (0.10, 0.44), 0.47, 0.062, vec(0.285, 0.205, 0.132), wane=0.022, parts=12, worn=x)
    for z in (0.16, 0.35):  # A strap where it had begun to crack.
        for a in (1.90, 2.06, 2.22):
            nail(k, f.at(a, 0.4775, z), 0.0095, IRON * 1.2)
        k.beam(f.at(1.85, 0.4745, z), f.at(2.27, 0.4745, z), 0.046, 0.011, vec(1.55, 1.25, 0.92), chip=0.004, cut=0.2)
    for a, rr in ((0.32, 0.15), (long * 0.52, 0.135), (long - 0.36, 0.16)):
        g = f.on(a, 0, 0.27, turn=k.r.uniform(0, 90))
        k.tint(k.skin, vec(0.13, 0.095, 0.065), 0.1)
        foot(g.o, rr * 1.06)
        k.lathe(k.skin, g, [(rr * 1.06, 0), (rr * 0.98, 0.12), (rr, 0.28), (rr * 0.97, 0.396)], 11)
    k.solid(f, (0, long), (0.10, 0.45), (0, 0.47))
    seats(r, f.on(0, 0, 0.27), x, 0.47)
    return f


def trestle_bench(r, v0, v1):
    """The long bench under the poles, with splayed legs and a rail between them. One leg is new."""
    k, w = r.k, r.w["east"]
    f, long = w.f.on(w.at(v0), 0, 0.04), v1 - v0
    x = [long * (j + 0.5) / 5 for j in range(5)]
    base = WORN * 0.95
    plank(k, f, (0, long), (0.07, 0.36), 0.465, 0.05, ASH * 0.78, parts=12, worn=x)
    for j, a in enumerate((0.28, long / 2 + 0.05, long - 0.3)):
        for s in (-1, 1):
            new = (j, s) == (1, 1)
            foot(f.at(a + 0.04 * (j - 1), 0, 0.215 + s * 0.19), 0.028)
            k.beam(f.at(a + 0.04 * (j - 1), 0, 0.215 + s * 0.19), f.at(a, 0.42, 0.215 + s * 0.085), 0.062, 0.05, vec(1.15, 0.86, 0.55) if new else base * 0.75, up=f.x, chip=0.006, ends=False)
        k.beam(f.at(a, 0.39, 0.06), f.at(a, 0.39, 0.37), 0.07, 0.06, base * 0.8, chip=0.006)
    k.beam(f.at(0.28, 0.16, 0.215), f.at(long - 0.3, 0.16, 0.215), 0.035, 0.07, base * 0.7, chip=0.006, cut=0.9)
    # A leg that split has a splint, and cord round both.
    a, b = f.at(long - 0.3 + 0.04, 0, 0.405), f.at(long - 0.3, 0.42, 0.30)
    k.beam(a + (b - a) * 0.10 + f.z * 0.042, a + (b - a) * 0.80 + f.z * 0.040, 0.034, 0.022, vec(1.0, 0.74, 0.46), up=f.x, chip=0.003)
    for e in (0.24, 0.29, 0.34, 0.60, 0.65, 0.70):
        c, d = a + (b - a) * e + f.z * 0.012, unit(b - a)
        side, out_ = f.x, np.cross(f.x, d)
        q = [c + side * 0.040 * sx + out_ * 0.046 * sz for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1), (-1, -1))]
        for s0, s1 in zip(q, q[1:]):
            k.pole(s0, s1, 0.0065, HEMP * 0.8, k.rope_batch, 4, 1.0, ends=False)
    k.solid(f, (0, long), (0.05, 0.38), (0, 0.465))
    seats(r, f.on(0, 0, 0.215), x, 0.465)
    return f


def boat_bench(r, u0, u1):
    """A strake of a boat that is no more, over two half casks. The holes of its nails go along both edges."""
    k, w = r.k, r.w["end"]
    f, long = w.f.on(w.at(u1), 0, 0.03), u1 - u0
    x = [long * (j + 0.5) / 4 for j in range(4)]
    plank(k, f, (0, long), (0.06, 0.42), 0.475, 0.042, TAR * 1.25, parts=10, worn=x)
    for a in np.arange(0.07, long - 0.04, 0.155):
        for z in (0.085, 0.392):
            nail(k, f.at(a + k.r.uniform(-0.012, 0.012), 0.4762, z), 0.0075, IRON * 0.6)
    for a in (0.42, long - 0.45):
        tub(k, f.on(a, 0, 0.245), 0.205, 0.432, solid=False, base=WORN * 0.55)
    k.solid(f, (0, long), (0.05, 0.44), (0, 0.475))
    seats(r, f.on(0, 0, 0.24), x, 0.475)
    return f


def tables(r):
    """Three table tops that lean against the wall, with their trestles in a heap before them, out of the way of the dance."""
    k, rng, w = r.k, r.r, r.w["front"]
    x = w.at(6.42)
    for j, (long, deep, off) in enumerate(((1.86, 0.86, 0.02), (1.66, 0.80, 0.20), (1.52, 0.70, -0.02))):
        z = 0.05 + 0.085 * j
        lean = 9.0 + 2.5 * j
        g = w.f.on(x + off, 0.0, z + 0.16, pitch=-lean)
        f = HOUSE.on()  # It lies in the plane of the table: X along, Z up the boards, Y out into the room.
        f.o, f.x, f.y, f.z = g.at(long, 0, 0), -g.x, g.z, g.y
        edge = [0.0, deep * rng.uniform(0.30, 0.36), deep * rng.uniform(0.62, 0.68), deep]
        for a, b in zip(edge, edge[1:]):
            plank(k, f, (rng.uniform(0, 0.012), long - rng.uniform(0, 0.012)), (a + 0.002, b - 0.002), 0.022, 0.040, BEECH * rng.uniform(0.72, 1.0) * (0.72 if j == 2 else 1.0), parts=4)
        # The front one shows its underside, with the battens that hold it together and a mark of ale that came through.
        if j == 2:
            for a in (0.24, long - 0.31):
                k.beam(f.at(a, 0.035, 0.04), f.at(a + 0.01, 0.035, deep - 0.05), 0.080, 0.030, WORN * 0.52, up=f.y, chip=0.005)
                for e in (0.14, 0.36, 0.58):
                    nail(k, f.at(a + 0.01, 0.0508, e), 0.008)
    for u, v, turn, long in ((6.70, 17.95, 3, 1.02), (6.84, 18.39, -3, 0.98)):
        trestle(k, place(u, 0, v, turn), long)
    k.solid(w.f, (x - 0.05, x + 1.85), (0, 0.42), (0, 0.9))
    k.solid(place(0, 0, 0), (6.62, 7.95), (17.70, 18.64), (0, 0.74))
    stool(k, place(8.08, 0, 18.42, 25), 0.44, 0.165)


def trestle(k, f, long, high=0.70):
    """A horse for a table: a bar with four legs let into it, and a stretcher at each end."""
    r = k.r
    k.oak.kind = 1
    base = vec(0.47, 0.42, 0.345) * r.uniform(0.75, 1.0)
    k.beam(f.at(0, high - 0.045, 0), f.at(long, high - 0.045, 0), 0.085, 0.09, base, chip=0.017, cut=0.24)
    for a, s in ((0.14, -1), (long - 0.14, 1)):
        for t in (-1, 1):
            foot(f.at(a + s * 0.07, 0, t * 0.20), 0.025)
            k.beam(f.at(a + s * 0.07, 0, t * 0.20), f.at(a, high - 0.06, t * 0.035), 0.050, 0.055, base * r.uniform(0.75, 1.1), up=f.x, chip=0.011)
        k.beam(f.at(a + s * 0.050, 0.20, -0.165), f.at(a + s * 0.050, 0.20, 0.165), 0.030, 0.050, base * 0.8, up=f.y, chip=0.004)
    k.oak.kind = None


def river_poles(r):
    """The poles of the boat that won the Dry Race, on two iron hooks, with the wreath and the ribbons of the day."""
    k, rng, w = r.always, r.r, r.w["east"]
    a, b, deep = w.at(21.56), w.at(24.38), 0.095
    for j, (x0, x1, y, paint) in enumerate(((a + 0.02, b - 0.03, 1.83, MADDER * 0.8), (a + 0.13, b - 0.10, 1.955, WOAD))):
        p, q = w.f.at(x0, y, deep), w.f.at(x1, y + 0.006 - (0.20 if j == 0 else 0), deep)  # The peg of the lower one has broken, and it hangs in a cord.
        bands = [0.0, 0.10, 0.17, 0.24, 0.31, 1.0]
        for i, (s, t) in enumerate(zip(bands, bands[1:])):
            colour = vec(0.30, 0.20, 0.115) if i == 4 or i == 0 else paint if i % 2 else BONE * 0.8
            for e, g in zip(np.linspace(s, t, 5 if i == 4 else 1, endpoint=False), [*np.linspace(s, t, 5 if i == 4 else 1, endpoint=False)[1:], t]):
                k.pole(p + (q - p) * e, p + (q - p) * g, 0.021 - 0.003 * e, colour, k.turned, 9, (0.021 - 0.003 * g) / (0.021 - 0.003 * e), ends=False, spread=0.05)
        # A shoe of iron with two prongs, for the mud.
        way = unit(p - q)
        k.pole(p + way * -0.10, p + way * 0.05, 0.0235, IRON * 1.2, k.iron, 9, 0.8)
        for s in (-1, 1):
            k.pole(p + way * 0.04, p + way * 0.15 + UP * s * 0.030, 0.008, IRON * 1.2, k.iron, 5, 0.5)
        k.tint(k.turned, vec(0.30, 0.20, 0.115), 0.05)
        k.lathe(k.turned, frame_to(q, -way), [(0.018, -0.004), (0.014, 0.008), (0.0, 0.010)], 9)
    for x in (a + 0.46, b - 0.40):
        k.plain(k.oak, w.f, (x - 0.045, x + 0.045), (1.72, 2.02), (0.0, 0.028), WORN * 0.55, skip="b")
        for y in (1.79, 1.915):
            if x > (a + b) / 2 and y < 1.8:
                k.pole(w.f.at(x, y + 0.004, 0.02), w.f.at(x + 0.001, y + 0.008, 0.045), 0.013, WORN * 1.3, k.turned, 7, 0.7)
                for s in (-0.012, 0.014):
                    k.pole(w.f.at(x + s, 1.945, 0.085), w.f.at(x + s * 1.3, 1.628, 0.070 + 0.052 * (s > 0)), 0.0070, HEMP * 1.0, k.rope_batch, 5, 1.0, ends=False)
                continue
            k.pole(w.f.at(x, y + 0.004, 0.02), w.f.at(x + 0.004, y + 0.026, 0.145), 0.014, WORN * 0.8, k.turned, 7, 0.85)
    for y0, y1, x0, x1 in ((1.83, 1.63, a + 0.02, b - 0.03), (1.955, 1.961, a + 0.13, b - 0.10)):
        line = [(x, y0 + (y1 - y0) * (x - x0) / (x1 - x0) - 0.045) for x in np.linspace(x0, x1, 13)]
        shade(r, "east", [[(x, y + 0.035, 1.0) for x, y in line], [(x, y, 0.60) for x, y in line], [(x, y - 0.045, 1.0) for x, y in line]])
    wreath(k, w.f.on(a + 0.92, 1.725, 0.135, roll=11), 0.255)
    for x, colour, long in ((a + 0.60, MADDER, 0.38), (a + 1.36, FLAX, 0.31), (a + 1.44, WOAD, 0.52), (b - 0.72, WELD, 0.47), (b - 0.28, MADDER * 0.7, 0.26)):
        y = 1.83 - 0.20 * (x - a) / (b - a) if rng.random() < 0.6 else 1.955
        k.tint(k.linen, colour, 0.05)
        k.lathe(k.linen, frame_to(w.f.at(x - 0.02, y, deep), w.f.x), [(0.0235, 0.0), (0.0245, 0.02), (0.0235, 0.042)], 9)
        ribbon(k, w.f.at(x, y - 0.018, 0.117), long, 0.036, colour, atan2(w.f.x[2], w.f.x[0]), 8, 0.03)


def wreath(k, f, size, ears=34, leaves=130):
    """Willow bound round with wheat, leaves and flowers that have lost their colour. It lies in the plane of the frame."""
    r = k.r
    p = [f.at(size * cos(a), size * sin(a), 0) for a in np.linspace(0, 2 * pi, 19)]
    for a, b in zip(p, p[1:]):
        k.pole(a, b, 0.026, vec(0.20, 0.15, 0.07), k.straw, 6, 1.0, ends=False, spread=0.2)
    for j in range(leaves):
        a = 2 * pi * (j + r.uniform(0, 1)) / leaves
        q = r.uniform(-1.3, 1.3)
        out = f.way(cos(a) * sin(q), sin(a) * sin(q), cos(q))
        base = f.at(size * cos(a), size * sin(a), 0) + out * 0.022
        s = r.uniform(0.045, 0.085)
        leaf_at(k, base, f.way(-sin(a), cos(a), 0) * 0.9 + out * r.uniform(0.35, 0.9), s, s * 0.55, (IVY[int(r.integers(4))] if r.random() < 0.6 else DRY[int(r.integers(5))]) * r.uniform(0.7, 1.4), lobes=True)
    for j in range(ears):
        a = 2 * pi * (j + r.uniform(0, 1)) / ears
        q = r.uniform(-1.2, 1.2)
        out = f.way(cos(a) * sin(q), sin(a) * sin(q), cos(q))
        ear(k, f.at(size * cos(a), size * sin(a), 0) + out * 0.03, f.way(-sin(a), cos(a), 0) + out * r.uniform(0.02, 0.24), r.uniform(0.045, 0.07))
    for j in range(15):
        a, q = r.uniform(0, 2 * pi), r.uniform(-0.9, 0.9)
        out = f.way(cos(a) * sin(q), sin(a) * sin(q), cos(q))
        flower(k, f.at(size * cos(a), size * sin(a), 0) + out * 0.045, out, r.uniform(0.018, 0.030), PETALS[int(r.integers(4))])
    bow(k, f.at(0, -size - 0.02, 0.045), MADDER * 0.9, 0.11, atan2(f.x[2], f.x[0]), (0.42, 0.34), 0.040)


def ear(k, p, way, long):
    """An ear of wheat."""
    f = frame_to(p, way)
    k.tint(k.straw, vec(0.46, 0.34, 0.15), 0.2)
    k.lathe(k.straw, f, [(0.0015, -long * 0.4), (0.0075, long * 0.25), (0.0, long)], 3)


def painted_cloth(r):
    """What a poor house has for a tapestry: linen with a picture on it. It hangs by loops from a rod over those who play."""
    k, rng, w = r.always, r.r, r.w["front"]
    wide, high = 2.90, 1.45
    x0, top = w.at(3.55) - wide / 2, 2.43
    n, rows = 40, 9
    loops = 7
    deep = [rng.uniform(0.018, 0.050) for _ in range(loops)]
    sag = lambda s: deep[min(loops - 1, int(s * loops))] * abs(sin(pi * s * loops)) ** 1.3 + (0.085 * max(0.0, 1 - s * loops) ** 1.2)  # The first loop has torn.
    wave = lambda s: sin(2 * pi * s * 5.5 + 0.7 + 1.1 * sin(7 * s)) * (0.55 + 0.45 * sin(5 * s + 1))
    bend = lambda s, t: 0.050 + 0.030 * wave(s) * (0.45 + 0.7 * t) + 0.016 * sin(2 * pi * s * 2.3 + 2) * t + 0.022 * t ** 2 + 0.009 * sin(2 * pi * s * loops + 0.5) * (1 - t) ** 2
    lift = lambda s: 0.016 * sin(s * 9) + 0.008 * sin(s * 31) + 0.10 * max(0.0, (s - 0.93) / 0.07) ** 1.5
    g = [[w.f.at(x0 + wide * s, top - sag(s) * (1 - t) - high * t + lift(s) * t, bend(s, t)) for t in np.linspace(0, 1, rows + 1)] for s in np.linspace(0, 1, n + 1)]
    sheet(k.sacking, g, lambda i, j: (0.004 + 0.992 * i / n, 0.498 * j / rows + 0.001), lambda i, j: (1.0 + 0.24 * wave(i / n) * (0.5 + 0.5 * j / rows)) * (0.70 if j == 0 else 0.92 if j == 1 else 1.0), towards=w.f.z)
    k.pole(w.f.at(x0 - 0.10, top + 0.048, 0.035), w.f.at(x0 + wide + 0.12, top + 0.036, 0.035), 0.017, WORN * vec(0.36, 0.3, 0.25), k.turned, 8, 0.9)
    for j in range(loops + 1):
        x = x0 + wide * j / loops + (0.014 if j == 0 else -0.014 if j == loops else 0)
        k.tint(k.linen, FLAX * 0.75, 0.1)
        k.lathe(k.linen, frame_to(w.f.at(x - 0.027, top + 0.042, 0.035), w.f.x), [(0.0195, 0.0), (0.0205, 0.027), (0.0195, 0.054)], 8)
        k.plain(k.linen, w.f, (x - 0.027, x + 0.027), (top - 0.040, top + 0.040), (0.052, 0.055), FLAX * 0.62, skip="ud")
    for x in (x0 - 0.05, x0 + wide / 2, x0 + wide + 0.06):
        k.pole(w.f.at(x, top + 0.03, 0.0), w.f.at(x, top + 0.022, 0.05), 0.007, IRON, k.iron, 5, 1.0)
        k.pole(w.f.at(x, top + 0.022, 0.05), w.f.at(x, top + 0.055, 0.055), 0.007, IRON, k.iron, 5, 1.0)


def tabor(k, f, r=0.17, deep=0.15, base=vec(0.27, 0.15, 0.07)):
    """An old drum: a shell of bent ash, two skins and a cord that goes to and fro between them. Y is its axis."""
    k.tint(k.turned, base, 0.05)
    k.lathe(k.turned, f, [(r, 0.012), (r, deep - 0.012)], 20)
    for y, s in ((0.0, -1), (deep, 1)):
        k.tint(k.turned, base * 0.62, 0.05)
        k.lathe(k.turned, f, [(r, y - s * 0.030), (r + 0.011, y - s * 0.026), (r + 0.011, y), (r - 0.002, y + s * 0.002)], 20)
        k.tint(k.skin, vec(0.55, 0.46, 0.31), 0.06)
        ring = [(r * q, y - s * 0.004) for q in (1.0, 0.45, 0.0)]
        k.lathe(k.skin, f, ring if s > 0 else ring, 20)
    n = 9
    for j in range(n):
        a, b, c = (2 * pi * (j + e) / n for e in (0, 0.5, 1))
        spot = lambda q, y: f.at((r + 0.006) * cos(q), y, (r + 0.006) * sin(q))
        k.pole(spot(a, 0.022), spot(b, deep - 0.022), 0.0035, HEMP * 0.8, k.rope_batch, 4, 1.0, ends=False)
        k.pole(spot(b, deep - 0.022), spot(c, 0.022), 0.0035, HEMP * 0.8, k.rope_batch, 4, 1.0, ends=False)


def fiddle(k, f):
    """A fiddle of the sort they have here, long and nearly oval, with a flat head like a leaf. It waits for strings that somebody can
    pay for. Y is its length, Z comes out."""
    edge = [(0.0, 0.0), (0.046, 0.005), (0.080, 0.036), (0.093, 0.085), (0.095, 0.135), (0.0945, 0.170), (0.093, 0.210), (0.086, 0.260), (0.066, 0.312), (0.034, 0.342), (0.0, 0.350)]
    ring = edge + [(-x, y) for x, y in edge[-2:0:-1]]
    fine = lambda q: [(x * 2.2, y * 1.2) for x, y in q]
    for z, s, tone in ((0.050, 1, vec(0.235, 0.150, 0.082)), (0.0, -1, vec(0.14, 0.085, 0.05))):
        k.tint(k.turned, tone, 0.03)
        fan(k.turned, [f.at(x, y, z) for x, y in ring], f.z * s, fine(ring), f.at(0, 0.17, z + s * 0.007), (0, 0.2))
    for (x0, y0), (x1, y1) in zip(ring, ring[1:] + ring[:1]):
        k.tint(k.turned, vec(0.130, 0.080, 0.046), 0.02)
        k.turned.face([f.at(x0, y0, 0), f.at(x1, y1, 0), f.at(x1, y1, 0.052), f.at(x0, y0, 0.052)], f.way(y1 - y0, x0 - x1, 0), [(0, 0), (0, 0.03), (0.055, 0.03), (0.055, 0)])
    neck = vec(0.55, 0.45, 0.33)
    k.beam(f.at(0, 0.32, 0.040), f.at(0, 0.525, 0.036), 0.034, 0.026, neck, up=f.z, chip=0.005)
    k.beam(f.at(0, 0.18, 0.058), f.at(0, 0.50, 0.053), 0.032, 0.005, neck * 0.42, up=f.z, chip=0)
    k.beam(f.at(0, 0.006, 0.060), f.at(0, 0.085, 0.060), 0.026, 0.006, neck * 0.42, up=f.z, chip=0)
    head = [(0.016, 0.515), (0.034, 0.545), (0.040, 0.580), (0.028, 0.618), (0.0, 0.640), (-0.028, 0.618), (-0.040, 0.580), (-0.034, 0.545), (-0.016, 0.515)]
    for z, s in ((0.046, 1), (0.026, -1)):
        k.tint(k.turned, vec(0.150, 0.095, 0.055), 0.02)
        k.turned.face([f.at(x, y, z) for x, y in head], f.z * s, fine(head))
    for (x0, y0), (x1, y1) in zip(head, head[1:] + head[:1]):
        k.turned.face([f.at(x0, y0, 0.026), f.at(x1, y1, 0.026), f.at(x1, y1, 0.046), f.at(x0, y0, 0.046)], f.way(y0 - y1, x1 - x0, 0) * -1, [(0, 0), (0, 0.03), (0.02, 0.03), (0.02, 0)])
    for x, y in ((-0.018, 0.555), (0.018, 0.560), (-0.020, 0.592), (0.019, 0.595), (0.0, 0.615)):
        k.pole(f.at(x, y, 0.040), f.at(x, y, 0.072), 0.0036, vec(0.06, 0.042, 0.03), k.turned, 5, 1.3)
    for s in (-1, 1):  # Two half moons for the sound.
        k.tint(k.clay, SOOT * 0.7, 0.0)
        k.clay.face([f.at(s * (0.036 + 0.011 * cos(q) * (1.0 if j < 7 else 0.45)), 0.172 + 0.027 * sin(q), 0.0565) for j, q in enumerate((*np.linspace(-pi / 2, pi / 2, 7), *np.linspace(pi / 2, -pi / 2, 7)[1:-1]))], f.z, [(0, 0)] * 12)
    for x in (-0.009, 0.0, 0.009):  # Three strings are left of five.
        k.pole(f.at(x, 0.070, 0.070), f.at(x * 0.8, 0.525, 0.058), 0.0011, vec(0.75, 0.62, 0.42), k.linen, 3, 1.0, ends=False)
    k.beam(f.at(-0.028, 0.095, 0.062), f.at(0.028, 0.095, 0.062), 0.006, 0.022, neck * 1.1, up=f.z, chip=0)
    # Its bow hangs beside it, bent as they are, with the hair slack.
    q = [f.at(0.135 + 0.050 * sin(pi * t) + 0.02 * t, 0.66 - 0.60 * t, 0.012) for t in np.linspace(0, 1, 9)]
    for a, b in zip(q, q[1:]):
        k.pole(a, b, 0.0048, vec(0.27, 0.165, 0.09), k.turned, 5, 1.0, ends=False)
    k.pole(q[0], q[-1], 0.0022, vec(0.55, 0.47, 0.33), k.linen, 3, 1.0, ends=False)
    k.pole(f.at(0.13, 0.665, -0.02), f.at(0.137, 0.672, 0.03), 0.005, IRON, k.iron, 5, 1.0)
    peg = f.at(0.002, 0.70, 0.045)
    k.pole(f.at(0.002, 0.690, -0.02), peg + f.z * 0.03, 0.012, vec(0.33, 0.225, 0.13), k.turned, 7, 1.15)
    for x in (-0.018, 0.018):
        k.pole(peg - f.z * 0.012, f.at(x, 0.535, 0.045), 0.0032, HEMP * 0.9, k.rope_batch, 4, 1.0, ends=False)


def boat(r):
    """A small boat under the joists: the one they raced, by the hand of somebody who rowed in it."""
    k, rng = r.always, r.r
    f = HOUSE.on(1.95, 2.10, 25.75, turn=-28, roll=2)
    long, wide, n = 1.02, 0.135, 16
    half = lambda t: wide * (4 * t * (1 - t)) ** 0.62
    keel = lambda t: 0.085 * abs(2 * t - 1) ** 2.6
    rim = lambda t: 0.140 + 0.085 * abs(2 * t - 1) ** 2.0
    ts = np.linspace(0, 1, n + 1)
    spot = lambda t, y, s, out=0.0: f.at((t - 0.5) * long * (1 + 0.05 * y * (2 * t - 1) ** 2), keel(t) + (rim(t) - keel(t)) * y, s * (half(t) * (1 - (1 - y) ** 1.9) ** 0.62 + out))
    planks = 4
    for s in (-1, 1):
        for b in range(planks):  # Strakes that lap over each other, as on the boats of the river.
            y0, y1 = b / planks, (b + 1) / planks
            g = [[spot(t, y0, s, 0.006 * (b > 0) * (0 < t < 1)), spot(t, (y0 + y1) / 2, s, 0.003 * (0 < t < 1)), spot(t, y1, s)] for t in ts]
            k.tint(k.turned, MADDER * 0.62 if b == planks - 1 else vec(0.115, 0.082, 0.056) * (1.0 + 0.16 * (b % 2)), 0.05)
            sheet(k.turned, g, lambda i, j: (j * 0.03, i * long / n), lambda i, j: (0.62, 1.0, 1.05)[j], towards=f.z * s - f.y * 0.3)
        k.tint(k.turned, vec(0.20, 0.135, 0.08), 0.02)
        inner = [[spot(t, y, s) - f.z * s * 0.007 + f.y * 0.003 for y in (0.05, 0.4, 0.99)] for t in ts]
        sheet(k.turned, inner, lambda i, j: (j * 0.06, i * long / n), lambda i, j: (0.6, 0.9, 1.1)[j], towards=-f.z * s + f.y * 0.6)
        for a, b in zip(ts, ts[1:]):
            k.beam(spot(a, 1.0, s), spot(b, 1.0, s), 0.014, 0.010, vec(0.75, 0.55, 0.36), chip=0, ends=False)
    for t in (0.24, 0.42, 0.60, 0.77):
        k.plain(k.turned, f, ((t - 0.5) * long - 0.016, (t - 0.5) * long + 0.016), (rim(t) - 0.035, rim(t) - 0.026), (-half(t) * 0.92, half(t) * 0.92), vec(0.30, 0.20, 0.11))
    for t in (0.0, 1.0):
        k.pole(f.at((t - 0.5) * long * 0.99, keel(t) - 0.015, 0), f.at((t - 0.5) * long * 1.06, rim(t) + 0.035, 0), 0.010, vec(0.20, 0.12, 0.06), k.turned, 6, 0.8)
    for t in (0.17, 0.83):
        top = HOUSE.at(*HOUSE_UV(f.at((t - 0.5) * long, 0, 0), 2.94))
        for s in (-1, 1):
            k.pole(f.at((t - 0.5) * long, rim(t), s * half(t)), f.at((t - 0.5) * long, rim(t) + 0.20, 0), 0.0045, HEMP * 0.6, k.rope_batch, 4, 1.0, ends=False)
        k.pole(f.at((t - 0.5) * long, rim(t) + 0.20, 0), top, 0.0055, HEMP * 0.6, k.rope_batch, 4, 1.0, ends=False)
    bow(k, f.at(0.53 * long, rim(1) + 0.02, 0.0), WELD, 0.05, 0.4, (0.20, 0.15), 0.018)
    x, head = -0.06, 0.66
    k.pole(f.at(x, 0.02, 0), f.at(x + 0.01, head, 0), 0.0085, vec(0.27, 0.185, 0.11), k.turned, 7, 0.6)
    yard = [f.at(x + 0.018, 0.585, -0.20), f.at(x + 0.018, 0.600, 0.20)]
    k.pole(*yard, 0.0055, vec(0.25, 0.17, 0.10), k.turned, 5, 0.9)
    n = 9
    torn = [rng.uniform(0.62, 1.0) for _ in range(n + 1)]
    g = [[f.at(x + 0.022 + 0.045 * sin(pi * t) * (1 - 0.5 * abs(2 * s - 1)) + 0.008 * sin(9 * s + 5 * t), 0.585 + 0.015 * s - 0.33 * t * torn[i] , (-0.185 + 0.37 * s) * (1 + 0.05 * t)) for t in (0.0, 0.25, 0.5, 0.75, 1.0)] for i, s in enumerate(np.linspace(0, 1, n + 1))]
    k.tint(k.linen, FLAX * 0.62, 0.05)
    sheet(k.linen, g, lambda i, j: (i * 0.04, j * 0.08), lambda i, j: (1.0, 0.95, 0.85, 0.8, 0.7)[j], towards=f.x)
    for a, b in ((f.at(x, head - 0.02, 0), f.at(-0.47 * long, rim(0.03) + 0.01, 0)), (f.at(x, head - 0.02, 0), f.at(0.49 * long, rim(0.98) + 0.01, 0)), *((f.at(x, head - 0.05, 0), f.at(x + 0.07 * e, rim(0.46), s * half(0.46))) for s in (-1, 1) for e in (-1, 1))):
        k.pole(a, b, 0.0020, HEMP * 0.5, k.rope_batch, 3, 1.0, ends=False)


def HOUSE_UV(p, y):
    u, v = HOUSE_AT(p)
    return u, y, v


def festoons(r):
    """The garlands of Marenstide, from girder to girder and out from the ring. One has come down at one end."""
    k, rng = r.always, r.r
    at = HOUSE.at
    front = GIRDERS[0] + 0.15
    for a, b, drop, bare in (((0.62, 2.66), (2.55, 2.70), 0.44, 0.20), ((2.55, 2.70), (4.95, 2.70), 0.27, 0.62), ((4.95, 2.70), (6.55, 2.69), 0.40, 0.16), ((6.55, 2.69), (8.30, 2.58), 0.20, 0.45)):
        garland(k, hang(at(a[0], a[1], front), at(b[0], b[1], front), drop, 10), 40, 0.053, bare=bare)
    for u, colour in ((2.55, MADDER), (4.95, WELD), (6.55, WOAD)):
        bow(k, at(u, 2.685, front + 0.025), colour, 0.085, 0.0, (0.40, 0.30), 0.034)
        k.pole(at(u, 2.70, front - 0.02), at(u, 2.71, front + 0.03), 0.005, IRON, k.iron, 4, 1.0)
    # From the block in the middle out to the four posts.
    hub = (MID[0], 2.90, MID[1])
    for j, ((u, v), drop) in enumerate((((0.66, GIRDERS[1] + 0.12), 0.34), ((8.24, GIRDERS[1] + 0.12), 0.20), ((8.24, GIRDERS[2] - 0.12), 0.46))):
        line = hang(at(hub[0] + 0.12 * (1 if u > 4 else -1), hub[1], hub[2] + 0.10 * (1 if v > MID[1] else -1)), at(u, 2.52, v), drop, 14)
        garland(k, line, 36, 0.052)
        for e, colour in ((5, RIBBONS[j]), (9, RIBBONS[(j + 2) % 5])):
            bow(k, line[e] - UP * 0.02, colour, 0.06, rng.uniform(0, 3), (0.26, 0.19), 0.026)
    # The fourth hangs by the nail in the girder alone, and its end lies on the bench.
    end = at(0.98, 2.57, GIRDERS[2] - 0.15)
    line = hang(at(hub[0] - 0.12, hub[1], hub[2] + 0.10), end, 0.42, 12)
    garland(k, line, 36, 0.052)
    k.pole(end + UP * 0.03, end + UP * 0.02 - HOUSE.z * 0.05, 0.006, IRON, k.iron, 4, 1.0)
    bow(k, line[7] - UP * 0.02, WELD, 0.06, 1.0, (0.28, 0.2), 0.026)
    v = GIRDERS[2] - 0.17
    loose = [end, at(0.945, 2.36, v + 0.01), at(0.925, 2.12, v + 0.02), at(0.93, 1.90, v + 0.015), at(0.915, 1.70, v), at(0.94, 1.55, v - 0.02), at(0.97, 1.47, v - 0.05), at(0.985, 1.475, v - 0.085)]
    garland(k, loose, 46, 0.046, bare=0.34, twigs=0.004, lobes=True)
    for _ in range(26):  # And what it has dropped, on the bench and before it.
        u, d = 0.62 + 0.62 * rng.random() ** 0.8, rng.normal(0, 0.22)
        a = rng.uniform(0, 2 * pi)
        leaf_at(k, at(u, 0.478 if u < 0.86 else 0.005, v + d), vec(cos(a), 0.10, sin(a)), rng.uniform(0.035, 0.07), rng.uniform(0.016, 0.03), DRY[int(rng.integers(5))] * rng.uniform(0.7, 1.4), 0.4)
    before = marks(r)
    sheaf(k, r.w["west"].f.on(r.w["west"].at(19.42), 1.86, 0.028))
    shade_of(r, "west", before, 0.09, 0.45, 0.050, off=(0.030, -0.026))


def sheaf(k, f):
    """The last sheaf of the harvest, hung up by its stalks."""
    r = k.r
    k.pole(f.at(0.004, -0.040, -0.03), f.at(0.006, -0.028, 0.050), 0.0045, IRON, k.iron, 5, 0.8)
    for j in range(52):
        a, q = r.uniform(0, pi), r.uniform(0, 1) ** 0.5
        top = f.at(0.055 * q * cos(a) * 1.3, 0.10 + r.uniform(-0.05, 0.07), 0.035 * q * sin(a) * 1.2)
        neck = f.at(0.026 * q * cos(a), -0.06, 0.014 + 0.022 * q * sin(a))
        low = f.at(0.15 * q * cos(a) + r.normal(0, 0.008), -0.40 - r.uniform(-0.06, 0.07), 0.012 + 0.085 * q * sin(a))
        tone = vec(0.40, 0.30, 0.145) * r.uniform(0.6, 1.2)
        k.pole(top, neck, 0.0022, tone, k.straw, 3, 1.0, ends=False, spread=0.05)
        k.pole(neck, low, 0.0022, tone, k.straw, 3, 1.0, ends=False, spread=0.05)
        ear(k, low, low - neck + vec(0, -0.06, 0), r.uniform(0.065, 0.09))
    # A strip of cloth wound twice about the neck, and a limp knot.
    for y, lean, tone in ((-0.052, 0.10, 0.62), (-0.067, -0.07, 0.74)):
        k.tint(k.linen, MADDER * tone + vec(0.02, 0.015, 0.01), 0.05)
        k.lathe(k.linen, f.on(0, y, 0.014, roll=degrees(lean)), [(0.027, -0.009), (0.031, 0.0), (0.027, 0.009)], 9)
    bow(k, f.at(0.008, -0.064, 0.050), MADDER * 0.72 + vec(0.02, 0.015, 0.01), 0.052, atan2(f.x[2], f.x[0]), (0.17, 0.26), 0.022)


def shutter(r, w, x0, x1, y0, y1, hinge, lost=False):
    """A leaf of two boards that shuts a window from within, and now stands open against the wall."""
    k, rng = r.always, r.r
    f = w.f.on(0, 0, 0.012)
    mid = (x0 + x1) / 2 + rng.uniform(-0.03, 0.03)
    for a, b in ((x0, mid - 0.002), (mid + 0.002, x1)):
        if lost and a == x0:
            continue
        k.tint(k.sawn, ELM * rng.uniform(0.72, 0.95), 0.08)
        half = (b - a) / 2
        top = y1 - rng.uniform(0, 0.012)
        k.sawn.face([f.at(a, y0, 0.030), f.at(b, y0, 0.030), f.at(b, top, 0.030), f.at(a, top, 0.030)], f.z, [(-half, -y0), (half, -y0), (half, -top), (-half, -top)], tones=[0.72, 0.72, 1.0, 1.0])
        for p, q, way in (((a, y0), (a, top), -f.x), ((b, y0), (b, top), f.x), ((a, top), (b, top), f.y), ((a, y0), (b, y0), -f.y)):
            k.oak.face([f.at(*p, 0.0), f.at(*q, 0.0), f.at(*q, 0.030), f.at(*p, 0.030)], way, [(0, 0), (0, 0.9), (0.03, 0.9), (0.03, 0)], tones=[0.5] * 4)
    for y in (y0 + 0.13, y1 - 0.16):
        k.beam(f.at(x0 + 0.02, y, 0.040), f.at(x1 - 0.02, y + 0.004, 0.040), 0.022, 0.060, vec(0.62, 0.52, 0.42), chip=0.004)
        a = x0 if hinge < 0 else x1
        k.plain(k.iron, f, (min(a, a - hinge * 0.24), max(a, a - hinge * 0.24)), (y - 0.011, y + 0.011), (0.050, 0.056), IRON, skip="b")
        for t in (0.05, 0.13, 0.21):
            k.pole(f.at(a - hinge * t, y, 0.056), f.at(a - hinge * t, y, 0.060), 0.0075, IRON * 1.3, k.iron, 6, 0.7)


def curtain(r, w, x0, x1, top, foot, colour, folds=7):
    """A heavy curtain on rings, drawn aside from the way in and bound about its waist."""
    k, rng = r.always, r.r
    n, rows = folds * 7, 11
    share = np.cumsum([0.0, *(rng.uniform(0.22, 1.0) ** 1.5 * 2.6 + 0.12 for _ in range(folds))])  # No two folds are as wide.
    at_ = np.interp(np.linspace(0, folds, n + 1), np.arange(folds + 1), share / share[-1])
    of = lambda s: float(np.interp(s, share / share[-1], np.arange(folds + 1)))
    size, phase, tie = rng.uniform(0.15, 2.5, folds + 2), rng.uniform(0, 6), 0.60
    waist = lambda t: 1 - 0.36 * np.exp(-(((t - tie) / 0.045) ** 2)) - 0.16 * np.exp(-(((t - tie + 0.06) / 0.22) ** 2)) + 0.10 * max(0.0, t - tie)
    ridge = lambda q: abs(cos(pi * q)) ** 1.15 * 2 - 0.95

    def spot(i, j):
        s, t = at_[i], j / rows
        q = of(s) + (0.12 * sin(4 * t + phase) + 0.20 * sin(2.2 * t + 9 * s)) * (t > 0.02)
        much = size[min(int(q + 0.5), folds + 1)]
        # It bags over the cord, and drags on the floor at one side.
        bag = 0.030 * np.exp(-(((t - tie + 0.085) / 0.055) ** 2)) * (1 - (2 * s - 1) ** 2)
        x = x0 + (x1 - x0) * (0.5 + (s - 0.5) * waist(t) + 0.06 * sin(3 * t + phase) * t)
        z = 0.155 + (0.012 + 0.034 * t) * much * max(0.5, waist(t)) * ridge(q) + bag + 0.016 * sin(6 * t + s * 7) + 0.010 * sin(11 * t + 23 * s + phase) * t
        y = top + (foot - top) * t - 0.022 * abs(sin(pi * of(s))) * (1 - t) ** 3 + 0.025 * (s - 0.5) * t + 0.010 * sin(i * 1.3) * (j == rows)
        return w.f.at(x, y, max(z, 0.10))

    k.tint(k.cloth, colour, 0.03)
    g = [[spot(i, j) for j in range(rows + 1)] for i in range(n + 1)]
    light = lambda i, j: (0.80 + 0.26 * ridge(of(at_[i]))) * (1 - 0.45 * max(0.0, j / rows - 0.86) / 0.14) * (1.0 + 0.10 * sin(i * 0.8 + j))
    # The hem has gone grey from the floor, and the edge that hands take hold of is greasy.
    # It was a blanket, and has been let out with a piece of another.
    dyed = lambda i, j: vec(0.78, 0.86, 0.98) if i >= n - 7 and 3 <= j <= 7 else vec(1, 1, 1)
    sheet(k.cloth, g, lambda i, j: (at_[i] * 1.5, j * (top - foot) / rows), lambda i, j: light(i, j) * dyed(i, j), towards=w.f.z)
    y = top + (foot - top) * tie
    mid = (x0 + x1) / 2
    half = (x1 - x0) / 2 * (waist(tie) + 0.06)
    q = [w.f.at(mid + half * cos(e), y + 0.012 * sin(e * 2) + 0.02 * cos(e), 0.155 + 0.058 * sin(e)) for e in np.linspace(0, 2 * pi, 17)]
    for a, b in zip(q, q[1:]):
        k.pole(a, b, 0.0115, HEMP * 0.95, k.rope_batch, 6, 1.0, ends=False, spread=0.03)
        k.pole(a - UP * 0.021, b - UP * 0.019, 0.0110, HEMP * 0.85, k.rope_batch, 6, 1.0, ends=False, spread=0.03)
    k.rope([q[4], w.f.at(mid + 0.02, y - 0.16, 0.225), w.f.at(mid + 0.035, y - 0.34, 0.22)], 0.009, HEMP * 0.9, 6)
    for i in range(0, n + 1, 6):  # Rings of horn and of iron, as they came to hand.
        p = g[i][0]
        ring = [p + UP * (0.030 + 0.026 * sin(e)) + w.f.z * 0.026 * cos(e) for e in np.linspace(0, 2 * pi, 9)]
        for a, b in zip(ring, ring[1:]):
            k.pole(a, b, 0.0035, IRON * (1 if i % 2 else 2.0), k.iron, 4, 1.0, ends=False)
    return g


def pegs(r):
    """What those who dance have hung from them: three cloaks, a hood and a hat, on the wall beside the way in."""
    k, w = r.always, r.w["east"]
    y = 1.80
    k.beam(w.f.at(0.16, y, 0.018), w.f.at(1.10, y, 0.018), 0.036, 0.115, WORN * 0.55, chip=0.008, cut=0.5)
    for x in (0.25, 0.44, 0.63, 0.99):
        k.pole(w.f.at(x, y, 0.02), w.f.at(x, y + 0.03, 0.125), 0.012, WORN * 0.85, n=6)
    before = marks(r)
    mantle(k, w.f.on(0.27, y, 0.0), 1.02, vec(0.135, 0.098, 0.066), 3)
    mantle(k, w.f.on(0.63, y, 0.0), 0.74, vec(0.115, 0.130, 0.090), 8, 0.02, 0.140, hood=False)
    for side, long in ((-1, 0.47), (1, 0.43)):  # A gown, with its sleeves hanging.
        g = []
        for e in np.linspace(-1, 1, 6):
            g.append([(side * (0.050 + 0.062 * sin(pi * min(1.0, 1.25 * t) / 2)) + e * (0.052 - 0.014 * t) + 0.007 * sin(8 * t + side), -0.050 - long * t - 0.012 * e * side, 0.098 + 0.030 * (1 - abs(e) ** 2.5) - 0.018 * t + 0.007 * sin(11 * t + 2 * e)) for t in np.linspace(0, 1, 10)])
        worn_cloth(k, w.f.on(0.63, y, 0.0), np.array(g), (0.02, 0.05), vec(0.115, 0.130, 0.090) * 1.06, w.f.z)
    # A hood with its cape, hung by the face of it, and its long tail down beside it.
    red = vec(0.150, 0.062, 0.044)
    worn_cloth(k, w.f.on(0.99, y, 0.0), hung(0.40, 0.105, 21, -0.02, 0.050, 20, 6), (0.025, 0.06), red, w.f.z)
    worn_cloth(k, w.f.on(1.00, y + 0.005, 0.0), hung(0.20, 0.060, 23, 0.02, 0.085, 14, 4), (0.025, 0.05), red * 1.15, w.f.z)
    tail = [w.f.at(1.035 + 0.012 * sin(5 * t), y - 0.03 - 0.55 * t, 0.115 - 0.05 * t) for t in np.linspace(0, 1, 8)]
    for a, b, q in zip(tail, tail[1:], np.linspace(1, 0.5, 7)):
        k.pole(a, b, 0.016 * q, red * 1.05, k.linen, 6, 0.93, ends=False)
    shade_of(r, "east", before, 0.095, 0.42, 0.12, along=True, off=(-0.015, -0.01))  # One for them all: where two lay over each other there was a pale edge.


def draped(wide, deep, over, seed, n=20, m=13):
    """A garment that somebody took off in the heat and dropped on a bench: it lies in folds, and they go on over the edge."""
    r = np.random.default_rng(seed)
    s, t = np.meshgrid(np.linspace(-0.5, 0.5, n + 1), np.linspace(0, 1, m + 1), indexing="ij")
    a = r.uniform(0, 2 * pi, 8)
    z0 = -deep * 0.86 + 0.045 * np.sin(5.5 * s + a[0]) + 0.02 * np.sin(13 * s + a[1])
    hem = over * (1 + 0.34 * s * (1 if a[2] > pi else -1) + 0.07 * np.sin(8 * s + a[3]))
    along = z0 + t * (hem - z0)  # How far the cloth has come from the edge of the seat, over it if more than nothing.
    R = 0.030
    q = np.clip((along + R) / (R * pi / 2), 0, 1) * pi / 2
    z = np.where(along < -R, along, -R + R * np.sin(q))
    y = np.where(along < -R, 0.0, -R + R * np.cos(q)) - np.maximum(0, along + R - R * pi / 2)
    x = s * wide * (1 + 0.10 * np.sin(4 * along + a[4])) + 0.10 * (along - z0) * np.sin(a[5])
    h = 0.003 * (1 + np.sin(17 * x + 23 * along + a[6]))
    for j in range(8):  # The folds, some with the others and some across.
        c = (r.uniform(-0.46, 0.46)) * wide + r.normal(0, 0.55) * (along + 0.1) + 0.025 * np.sin(r.uniform(6, 11) * along + a[j])
        much = r.uniform(0.012, 0.038) * np.clip(1.15 - np.abs(t - r.uniform(0.25, 0.85)) * r.uniform(0.3, 1.6), 0.1, 1)
        h = np.maximum(h, 0.3 * h + much * np.exp(-np.abs((x - c) / r.uniform(0.022, 0.046)) ** 1.6))
    h *= np.clip(np.minimum(t, 0.5) * 12, 0.25, 1)
    x = x + np.sign(s) * np.abs(2 * s) ** 3 * (0.018 * np.sin(9 * along + a[7]) + 0.007 * np.sin(21 * along + a[2]))  # Its sides are no straight lines.
    return np.stack([x, y + 0.007 + h * np.cos(q), z + h * np.sin(q) + 0.007], -1)


def hung(long, low, seed, lean=0.0, off=0.045, n=32, m=8):
    """Wool on a peg: gathered where it hangs, and from there in deep folds to the hem."""
    r = np.random.default_rng(seed)
    s, t = np.meshgrid(np.linspace(-1, 1, n + 1), np.linspace(0, 1, m + 1) ** 1.25, indexing="ij")
    a = r.uniform(0, 2 * pi, 6)
    wide = 0.055 + low * (1 - np.exp(-long * t / 0.15)) * (0.86 + 0.14 * t)
    q = 3.1 * (s + 0.13 * np.sin(3.3 * s + a[0]) + 0.03 * np.sin(4 * t + a[1]))
    size = np.interp(q, np.arange(-5, 6), r.uniform(0.45, 1.25, 11))
    ridge = np.abs(np.cos(pi * q / 2 * 1.0 + a[2])) ** 0.75
    deep = 0.016 + 0.082 * np.clip(t * 2.4, 0, 1) * (1 - 0.25 * t)
    z = off + deep * size * ridge * (1 - 0.45 * s ** 2) + 0.030 * (1 - s ** 2) * np.clip(1 - t, 0.3, 1)
    x = s * wide + lean * t + 0.010 * np.sin(pi * q + a[3]) * np.clip(t * 3, 0, 1)
    y = 0.012 - long * t - 0.13 * np.abs(s) ** 1.5 * (1 - 0.55 * t) + 0.030 * np.sin(1.3 * q + a[4]) * t + 0.014 * np.sin(3.1 * q + a[5]) * t
    return np.stack([x, y, z], -1)


def towel(wide, back, down, seed, n=14):
    """Linen laid over an edge: flat where it lies, and in a few soft folds where it hangs."""
    r = np.random.default_rng(seed)
    a, c = r.uniform(0, 6, 4), r.uniform(-0.03, 0.03)
    g = []
    for i in range(n + 1):
        s = i / n - 0.5
        fold = lambda t: (0.5 + 0.5 * sin(2 * pi * (2.6 * s + 0.25 * sin(4 * s + a[0])) + a[1])) ** 1.5
        x = lambda t: s * wide * (1 - 0.10 * t) + 0.012 * sin(5 * t + a[2]) * t
        row = [(x(0) + 0.006 * sin(9 * z + a[3]), 0.004 + 0.004 * fold(0) * (1 + z / back), z + c * s) for z in (-back, -back * 0.55, -0.035)]
        row += [(x(0), 0.003 + 0.003 * fold(0), -0.006), (x(0), -0.010, 0.007 + 0.004 * fold(0))]
        for t in (0.15, 0.35, 0.6, 0.82, 1.0):
            row.append((x(t), -0.010 - (down * (1 + 0.16 * s) + 0.008 * sin(7 * s + a[2])) * t, 0.008 + 0.034 * t ** 0.7 * fold(t) + 0.004 * sin(6 * t + a[3])))
        g.append(row)
    return np.array(g)


def worn_cloth(k, f, g, size, base, towards):
    """Cloth that has fallen, as threads of wool: darker in its hollows, paler where it has been rubbed along the folds and the hem."""
    lie = np.asarray(g)
    hollow = lie - (np.roll(lie, 2, 0) + np.roll(lie, -2, 0)) / 2
    bend = (hollow @ np.array([0.0, 0.5, 0.9])) / 0.020
    bend[:2], bend[-2:] = 0, 0
    k.tint(k.cloth, base, 0.03)
    sheet(k.cloth, [[f.at(*q) for q in row] for row in lie], lambda i, j: (i * size[0], j * size[1]), lambda i, j: float(np.clip(0.95 + 0.25 * bend[i, j], 0.60, 1.30)) * (0.74 if j == lie.shape[1] - 1 else 1.0) * (0.80 if i in (0, lie.shape[0] - 1) else 1.0), towards=towards)


def fell(rows, down, across):
    """What `drape` has worked out, with so many places down and across it, in the order that `worn_cloth` takes."""
    return np.swapaxes(drape.finer(rows, down, across), 0, 1)


def over_edge(seed, wide, front, back, down=13, across=24, flat=0.75, slant=0.0, most=9.0, **more):
    """A cloth that hangs over an edge: `front` of it in the air, and `back` of it on the board behind."""
    p = drape.over(seed, wide, front, back, rows=30, across=32, **more)
    top = int(np.argmax(p[:, :, 1].mean(1)))
    lie = p[:top + 1].copy()
    p[:top + 1, :, 1], p[:top + 1, :, 2] = 0.006 + np.maximum(0.0, -lie[..., 2]) * flat, lie[..., 1] * (1 + slant * np.linspace(-1, 1, lie.shape[1]))
    p[:top + 1, :, 2] = np.maximum(p[:top + 1, :, 2], -most)
    p[:top + 1, :, 0] += lie[..., 1] * slant * 0.7 + 0.018 * np.sin(lie[..., 1] * 23 + seed)
    p[top + 1:, :, 2] = np.maximum(p[top + 1:, :, 2], 0.006)
    return fell(p, down, across)


def mantle(k, f, long, base, seed, lean=0.0, low=0.155, hood=True):
    """A cloak on its peg, with its hood turned out over it."""
    worn_cloth(k, f, hung(long, low * 0.84, seed, lean, n=26, m=12), (0.025, long / 12), base, f.z)
    if hood:
        worn_cloth(k, f, hung(0.27, 0.085, seed + 1, lean * 0.3, 0.085, 16, 4), (0.025, 0.06), base * 0.92, f.z)
    for x in (-0.02, 0.02):
        k.pole(f.at(x, 0.012, 0.075), f.at(0.0, 0.040, 0.10), 0.004, base * 1.2, k.linen, 4, 1.0, ends=False)


def hat(k, f, base):
    """A felt hat with a soft brim."""
    n = 16
    rings = [(0.155, 0.006), (0.150, 0.016), (0.090, 0.012), (0.084, 0.030), (0.078, 0.085), (0.055, 0.110), (0.0, 0.118)]
    k.tint(k.cloth, base, 0.05)
    for (r0, y0), (r1, y1) in zip(rings, rings[1:]):
        for j in range(n):
            a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
            sag = lambda q, rr: -0.022 * sin(2 * q + 0.7) * max(0.0, rr - 0.085) / 0.07
            p = [f.at(rr * cos(q), y + sag(q, rr), rr * sin(q)) for (rr, y), q in (((r0, y0), a), ((r0, y0), b), ((r1, y1), b), ((r1, y1), a))]
            way = np.cross(p[1] - p[0], p[3] - p[0]) if r0 > 0 else f.y
            way = way if way @ (f.y + f.way(cos(a), 0, sin(a)) * 0.3) > 0 else -way
            k.cloth.face(p, way, [(a * 0.1, r0), (b * 0.1, r0), (b * 0.1, r1 + y1), (a * 0.1, r1 + y1)])
    k.tint(k.linen, MADDER * 0.6, 0.05)
    k.lathe(k.linen, f, [(0.087, 0.020), (0.085, 0.042)], n)


def serving(r):
    """In the corner: a small cask on its stand with a spigot, a shelf with what one drinks from, and a board with jugs."""
    k, rng, w = r.always, r.r, r.w["end"]
    f = place(0.0, 0, 0)
    # The stand: two cradles on legs.
    u, v = 1.02, 27.16
    for d in (-0.24, 0.24):
        k.beam(f.at(u + d, 0.50, v - 0.25), f.at(u + d, 0.50, v + 0.25), 0.08, 0.10, DARK, chip=0.010)
        for s in (-1, 1):
            k.beam(f.at(u + d * 1.1, 0, v + s * 0.27), f.at(u + d, 0.46, v + s * 0.19), 0.07, 0.07, DARK * 0.9, up=f.x, chip=0.008, ends=False)
            k.beam(f.at(u + d, 0.58, v + s * 0.20), f.at(u + d, 0.66, v + s * 0.235), 0.07, 0.05, DARK * 1.1, up=f.x, chip=0.004)
    cask(k, place(u - 0.37, 0.785, v).on(0, 0, 0, roll=-90), 0.235, 0.74)
    k.solid(f, (u - 0.42, u + 0.42), (v - 0.28, v + 0.30), (0, 1.0))
    # Its spigot looks into the room over the end, with a bowl for the drops.
    head = f.at(u + 0.37, 0.64, v)
    k.pole(head - f.x * 0.03, head + f.x * 0.10, 0.016, vec(0.33, 0.21, 0.11), k.turned, 8, 0.8)
    k.pole(head + f.x * 0.055 - UP * 0.02, head + f.x * 0.055 + UP * 0.055, 0.009, vec(0.25, 0.16, 0.08), k.turned, 6, 1.0)
    tub(k, place(u + 0.52, 0, v, 20), 0.155, 0.22, solid=True, full=vec(0.10, 0.055, 0.02), hoops=(0.2, 0.75))
    shelf = lambda y: w.f.on(w.at(2.05), y, 0)
    for y, long in ((1.42, 1.50), (1.78, 1.50)):
        g = shelf(y)
        plank(k, g, (0, long), (0.0, 0.19), 0.0, 0.028, PINE * 0.55, parts=4)
        for a in (0.16, long - 0.18):
            k.beam(g.at(a, -0.03, 0.14), g.at(a, -0.19, 0.0), 0.035, 0.045, WORN * 0.5, up=g.z, chip=0.004, ends=False)
    for y in (1.42, 1.78):  # Under each shelf, and over it behind what stands there.
        xs_ = w.at(2.05) + np.array([-0.07, 0.03, 0.4, 0.8, 1.2, 1.47, 1.56])
        ends = np.array([1, 0, 0, 0, 0, 0, 1])
        shade(r, "end", [[(x, y_, max(t, float(e))) for x, e in zip(xs_, ends)] for y_, t in ((y - 0.24, 1.0), (y - 0.045, 0.52), (y + 0.03, 0.62), (y + 0.15, 1.0))])
    low, up = shelf(1.42), shelf(1.78)
    x = 0.10
    for j, kind in enumerate(("staves", "clay", "staves", "", "turned", "clay", "", "staves", "staves")):
        if not kind:  # Some are gone from their places.
            x += rng.uniform(0.10, 0.22)
            continue
        high = dict(staves=0.125, clay=0.105, turned=0.085)[kind] * rng.uniform(0.9, 1.1)
        down = j in (2, 7)
        mug(k, low.on(x, high if down else 0, 0.095 + rng.uniform(-0.03, 0.035), turn=rng.uniform(-70, 250), roll=180 if down else 0), rng.uniform(0.033, 0.050), high * rng.uniform(0.85, 1.25), kind, kind != "turned", None if kind == "clay" else vec(0.30, 0.185, 0.095) * vec(*rng.uniform(0.55, 1.25, 1).repeat(3)))
        x += rng.choice((0.088, 0.092, 0.10, 0.20))
    k.jug(up.on(0.16, 0, 0.10, turn=200), 0.078, 0.23, CLAY * 0.95, n=12)
    k.jug(up.on(0.33, 0, 0.085, turn=-30), 0.062, 0.17, GREYWARE, n=12)
    for j in range(5):
        k.bowl(up.on(0.74, 0.020 * j, 0.10, turn=40 * j), 0.088 - 0.002 * j, 0.045, vec(0.27, 0.17, 0.09) * rng.uniform(0.8, 1.15))
    k.jug(up.on(0.91, 0, 0.11, turn=75), 0.070, 0.20, vec(0.25, 0.19, 0.13), handle=False, n=12)
    basket = up.on(1.32, 0, 0.10)
    k.tint(k.turned, vec(0.30, 0.20, 0.10), 0.05)
    k.lathe(k.turned, basket, [(0.065, 0), (0.088, 0.07), (0.090, 0.085), (0.080, 0.075), (0.06, 0.02), (0, 0.018)], 12)


def cask(k, f, r, high, base=WORN * 0.60):
    """A cask of staves, with a belly, along the Y of its frame."""
    with hewn(k):
        if f.y @ UP > 0.9:
            foot(f.o, r * 0.84)
        n, rows = 20, 5
        belly = lambda t: r * (0.84 + 0.16 * sin(pi * t) ** 0.8)
        for j in range(n):
            a, b = (2 * pi * (j + e) / n for e in (0.015, 0.985))
            k.tint(k.oak, base, 0.16)
            for i in range(rows):
                s, t = i / rows, (i + 1) / rows
                slope = (belly(t) - belly(s)) / (high / rows)
                o = [f.way(cos(q), -slope, sin(q)) for q in (a, b, b, a)]
                k.oak.face([f.at(belly(e) * cos(q), high * e, belly(e) * sin(q)) for e, q in ((s, a), (s, b), (t, b), (t, a))], o[0] + o[1], [(r * a, -high * s), (r * b, -high * s), (r * b, -high * t), (r * a, -high * t)], o)
        for y, s in ((0.03, -1), (high - 0.03, 1)):
            rr = belly(0.03)
            for j in range(5):
                z0, z1 = (rr * (-1 + 2 * (j + e) / 5) for e in (0.01, 0.99))
                x0, x1 = (max(rr * rr - z * z, 0.0) ** 0.5 for z in (z0, z1))
                k.tint(k.oak, base * 1.1, 0.12)
                k.oak.face([f.at(x, y, z) for x, z in ((-x0, z0), (x0, z0), (x1, z1), (-x1, z1))], f.y * s, [(z0, x0), (z0, -x0), (z1, -x1), (z1, x1)])
            k.tint(k.oak, base * 0.8, 0.03)
            k.lathe(k.oak, f, [(rr, y + s * 0.03), (rr * 0.93, y + s * 0.03), (rr * 0.95, y)], n)
        for t in (0.07, 0.24, 0.76, 0.93):
            k.tint(k.iron, IRON * 1.1, 0.1)
            slope = belly(t + 0.03) - belly(t - 0.03)
            k.lathe(k.iron, f, [(belly(t) + 0.004 - slope / 2, high * t - 0.019), (belly(t) + 0.004 + slope / 2, high * t + 0.019)], n)


def round_table(r):
    """A cask on its end between two benches, with what was drunk last night."""
    k = r.always
    u, v = 0.90, 21.72
    f = place(u, 0, v)
    cask(k, f, 0.27, 0.74)
    k.drum(f, 0.27, (0, 0.74))
    top = f.on(0, 0.71, 0)
    mug(k, top.on(-0.10, 0, 0.05, turn=70), kind="staves")
    mug(k, top.on(0.11, 0.035, -0.06, turn=10, roll=86), 0.040, 0.10, "clay")
    k.tint(k.wax, vec(0.10, 0.05, 0.02), 0.0)
    k.wax.face([top.at(0.02 + 0.07 * cos(a) * (1 + 0.3 * sin(3 * a)), 0.002, -0.06 + 0.05 * sin(a) * (1 + 0.3 * cos(2 * a))) for a in np.linspace(0, 2 * pi, 12)[:-1]], UP, [(0.01 * j, 0) for j in range(11)])
    k.tint(k.iron, IRON, 0.05)
    k.lathe(k.iron, top.on(0.04, 0, 0.13), [(0.05, 0.0), (0.058, 0.012), (0.052, 0.012), (0, 0.004)], 10)
    tallow(r, top.on(0.04, 0.004, 0.13), 0.085, 0.017, 110_000)


def corner(r):
    """Where the broom stands: a tub of sand for the floor, a basket with what was left of the garlands, a lost boot."""
    k, rng = r.always, r.r
    tub(k, place(0.84, 0, 18.22), 0.205, 0.30, full=SAND)
    k.pole(HOUSE.at(0.80, 0.24, 18.16), HOUSE.at(0.98, 0.46, 18.36), 0.011, WORN * 0.34, k.turned, 6, 0.9)
    g = place(0.83, 0, 17.45)
    k.tint(k.turned, vec(0.24, 0.155, 0.08), 0.06)
    for j in range(7):
        y = 0.048 * j
        s = 0.20 + 0.055 * (j / 6) ** 0.8
        k.tint(k.turned, vec(0.26, 0.17, 0.085) * (0.75 if j % 2 else 1.05), 0.08)
        k.lathe(k.turned, g, [(s, y), (s + 0.010, y + 0.024), (s, y + 0.048)], 18)
    k.lathe(k.turned, g, [(0.262, 0.335), (0.268, 0.350), (0.250, 0.360), (0.240, 0.34), (0.22, 0.15)], 18)
    k.tint(k.straw, DRY[1] * 0.6, 0.0)
    k.lathe(k.straw, g, [(0.24, 0.27), (0.12, 0.33), (0, 0.34)], 12)
    for _ in range(130):
        a, q = rng.uniform(0, 2 * pi), 0.27 * rng.uniform(0, 1) ** 0.5
        s = rng.uniform(0.05, 0.09)
        leaf_at(k, g.at(q * cos(a), 0.30 + 0.075 * (1 - q / 0.27) + rng.uniform(0, 0.03), q * sin(a)), vec(rng.normal(), rng.uniform(-0.1, 0.9), rng.normal()), s, s * 0.45, DRY[int(rng.integers(5))] * rng.uniform(0.7, 1.4))
    for a in (0.4, 2.9, 4.4):
        ribbon(k, g.at(0.262 * cos(a), 0.37, 0.262 * sin(a)), 0.22, 0.028, RIBBONS[int(a) % 5], a + pi / 2, 5, 0.02)
    k.drum(g, 0.265, (0, 0.38))


def broom(k, foot, head):
    """Birch twigs on a stick."""
    r = k.r
    way = unit(head - foot)
    f = frame_to(foot, way)
    k.pole(f.at(0, 0.34, 0), head, 0.0125, WORN * vec(0.40, 0.32, 0.24), k.turned, 7, 0.9)
    for j in range(46):
        a, q = r.uniform(0, 2 * pi), r.uniform(0, 1) ** 0.5
        k.pole(f.at(0.026 * q * cos(a), 0.46, 0.026 * q * sin(a)), f.at(0.085 * q * cos(a), r.uniform(0.0, 0.07), 0.075 * q * sin(a)), 0.0032, vec(0.14, 0.085, 0.05) * r.uniform(0.7, 1.4), k.straw, 3, 0.6, ends=False)
    for y in (0.36, 0.42):
        k.tint(k.turned, vec(0.24, 0.17, 0.09), 0.05)
        k.lathe(k.turned, f, [(0.035, y - 0.012), (0.039, y), (0.035, y + 0.012)], 9)


def thrown(k, f, wide, deep, over, base, seed, sleeve=None):
    """A garment on a bench. Y nothing is the top of the bench, and Z nothing its edge."""
    worn_cloth(k, f, over_edge(seed, wide * 1.15, over, deep * 0.9, gather=0.72, edge=0.008, askew=0.28, sag=0.0, slant=0.42 if seed % 2 == 0 else -0.35, most=deep), (wide / 20, (deep + over) / 13), base, f.y + f.z)
    if sleeve:  # An arm of it has slid down.
        x0, down = sleeve
        g = []
        for s in np.linspace(-1, 1, 7):
            row = []
            for t in np.linspace(0, 1, 11):
                way = -0.15 + t * (0.15 + down)
                half = 0.058 - 0.018 * t
                arch = 0.024 * (1 - abs(s) ** 2.5) + 0.006 * sin(9 * t + 2 * s)
                u = x0 + s * half + 0.05 * t * t + 0.008 * sin(8 * t)
                row.append((u, 0.036 + arch, way) if way < -0.012 else (u, 0.030 - way * 0.6, 0.012 + arch * 0.6) if way < 0.03 else (u, -way + 0.03, 0.040 + arch))
            g.append(row)
        worn_cloth(k, f, g, (0.02, 0.05), base * 0.95, f.y + f.z)


def turnshoe(k, f, base, fallen=False):
    """A shoe of one thickness of leather, sewn inside out, trodden down at the heel. Its toe looks along Z."""
    f = f.on(0, 0.045, 0, roll=82) if fallen else f
    parts = ((0.0, 0.020, 0.042, 0.0), (0.018, 0.032, 0.060, 0.0), (0.06, 0.035, 0.072, 0.0), (0.105, 0.037, 0.062, 0.003), (0.15, 0.042, 0.040, 0.006), (0.195, 0.039, 0.029, 0.010), (0.235, 0.024, 0.022, 0.014), (0.258, 0.007, 0.012, 0.016))
    n = 9
    rings = [[f.at(c + a * cos(q) * (1.0 if sin(q) < 0 else 0.86), max(0.002, h * 0.5 + h * 0.52 * sin(q)), z) for q in np.linspace(0, 2 * pi, n + 1)[:-1]] for z, a, h, c in parts]
    k.tint(k.skin, base, 0.04)
    loft_of(k.skin, rings, lambda i, j: (j * 0.025, parts[min(i, 7)][0]), tones=lambda i, j: 0.55 if 3 <= j <= 5 and False else 1.0 - 0.25 * (sin(j / n * 2 * pi) < -0.3))
    k.tint(k.clay, SOOT * 0.8, 0.0)  # Where the foot goes in.
    mouth = [(0.027 * cos(q) * (1.0 if sin(q) < 0.3 else 0.72), 0.0705 - 0.006 * abs(sin(q)), 0.062 + 0.058 * sin(q)) for q in np.linspace(0, 2 * pi, 13)[:-1]]
    k.clay.face([f.at(*q) for q in mouth], f.y, [(0, 0)] * 12)
    for (a, b, c), (d, e, g) in zip(mouth, mouth[1:] + mouth[:1]):  # The edge of it, rubbed pale.
        k.pole(f.at(a, b, c), f.at(d, e, g), 0.0032, base * 1.7, k.skin, 3, 1.0, ends=False)
    for z in (0.105, 0.118):  # The strap over the instep.
        k.pole(f.at(-0.036, 0.040, z), f.at(0.0, 0.0655, z), 0.0035, base * 0.6, k.skin, 4, 1.0, ends=False)
        k.pole(f.at(0.0, 0.0655, z), f.at(0.036, 0.040, z), 0.0035, base * 0.6, k.skin, 4, 1.0, ends=False)


def cask_chair(k, f):
    """A cask that leaked: sawn off at the height of a seat before and left standing behind. Whoever has the fiddle gets it."""
    n, r = 22, 0.285
    foot(f.o, r)
    bulge = lambda y: r * (0.90 + 0.10 * sin(pi * min(1.0, (y + 0.06) / 0.92)))
    top = lambda a: 0.43 + (0.0 if abs(a) > 1.95 else 0.17 + 0.21 * max(0.0, cos(min(pi / 2, abs(a) * 1.05))) ** 0.8)  # A back, and two arms.
    for j in range(n):
        a, b = (-pi + 2 * pi * (j + e) / n for e in (0.015, 0.985))
        high = top((a + b) / 2) + k.r.uniform(-0.007, 0.007)
        at = lambda e, y, inn=0.0: f.at((bulge(y) - inn) * sin(e), y, -(bulge(y) - inn) * cos(e))
        way = lambda e, s=1: f.way(s * sin(e), 0, -s * cos(e))
        k.tint(k.oak, WORN * vec(0.62, 0.55, 0.47), 0.16)
        ys = [0.0, 0.43] + ([high] if high > 0.47 else [])
        for y0, y1 in zip(ys, ys[1:]):
            k.oak.face([at(a, y0), at(b, y0), at(b, y1), at(a, y1)], way(a) + way(b), [(r * a, -y0), (r * b, -y0), (r * b, -y1), (r * a, -y1)], [way(a), way(b), way(b), way(a)])
        k.oak.face([at(a, high), at(b, high), at(b, high, 0.02), at(a, high, 0.02)], f.y, [(0, 0), (0.07, 0), (0.07, 0.02), (0, 0.02)], tones=[1.5] * 4)
        if high > 0.47:
            k.oak.face([at(a, 0.42, 0.02), at(b, 0.42, 0.02), at(b, high, 0.02), at(a, high, 0.02)], way(a, -1) + way(b, -1), [(r * a, -0.42), (r * b, -0.42), (r * b, -high), (r * a, -high)], tones=[0.55, 0.55, 1.15, 1.15])
    for j in range(4):  # The seat is its old bottom.
        z0, z1 = ((r - 0.02) * (-1 + 2 * (j + e) / 4) for e in (0.01, 0.99))
        x0, x1 = (max(0.0, (r - 0.02) ** 2 - z * z) ** 0.5 for z in (z0, z1))
        k.tint(k.oak, WORN * 0.85, 0.12)
        k.oak.face([f.at(x, 0.437, z) for x, z in ((-x0, z0), (x0, z0), (x1, z1), (-x1, z1))], f.y, [(z, -x) for x, z in ((-x0, z0), (x0, z0), (x1, z1), (-x1, z1))], tones=[0.8 if j == 0 else 1.1] * 4)
    for y, far in ((0.07, pi), (0.34, pi), (0.545, 1.72)):
        k.tint(k.turned, vec(0.17, 0.115, 0.065), 0.1)
        m = 22 if far == pi else 12
        for a, b in zip(np.linspace(-far, far, m + 1), np.linspace(-far, far, m + 1)[1:]):
            o = bulge(y) + 0.005
            k.turned.face([f.at(o * sin(e), h, -o * cos(e)) for e, h in ((a, y - 0.014), (b, y - 0.014), (b, y + 0.014), (a, y + 0.014))], f.way(sin((a + b) / 2), 0, -cos((a + b) / 2)), [(0, 0), (0, 0.08), (0.028, 0.08), (0.028, 0)])


def litter(r):
    """What lies on a floor where nobody sweeps but before a feast."""
    k, rng = r.always, r.r
    u0, u1, v0, v1 = r.spec.box
    taken = lambda u, v: STAGE[0] - 0.1 < u < STAGE[1] + 0.1 and v < STAGE[3] + 0.02
    for _ in range(64):  # Right under the garlands nobody has swept since the feast.
        u, v = rng.uniform(0.6, 8.2), GIRDERS[0] + 0.15 + rng.normal(0, 0.16)
        on = STAGE[0] < u < STAGE[1] and v < STAGE[3] - 0.03
        a, size = rng.uniform(0, 2 * pi), rng.uniform(0.028, 0.055)
        leaf_at(k, HOUSE.at(u, (STAGE[4] if on else 0.0) + 0.005, v), vec(cos(a), 0.10, sin(a)), size, size * 0.5, DRY[int(rng.integers(5))] * rng.uniform(0.7, 1.3), 0.6)
    done = 0
    while done < 120:
        if rng.random() < 0.55:  # Along the walls, where the skirts have swept them.
            side = int(rng.integers(4))
            d = 0.06 + 0.5 * rng.random() ** 2
            u, v = [(u0 + d, rng.uniform(v0, v1)), (u1 - d, rng.uniform(v0, v1)), (rng.uniform(u0, u1), v1 - d), (rng.uniform(u0, u1), 18.75 + d * 0.7)][side]
        else:
            u, v = rng.uniform(u0 + 0.1, u1 - 0.1), rng.uniform(18.8, v1 - 0.1)
            if worn(u, v) > rng.uniform(0.1, 1.1):
                continue
        if taken(u, v):
            continue
        a, s = rng.uniform(0, 2 * pi), rng.uniform(0.03, 0.065)
        leaf_at(k, HOUSE.at(u, 0.004, v), vec(cos(a), 0.10, sin(a)), s, s * 0.45, DRY[int(rng.integers(5))] * rng.uniform(0.7, 1.5), 0.3)
        done += 1
    for _ in range(34):  # What the candles have dropped, trodden flat.
        a, rr, s = rng.uniform(0, 2 * pi), 0.60 + rng.normal(0, 0.05), rng.uniform(0.004, 0.013)
        k.tint(k.wax, WAX_ * rng.uniform(0.35, 0.75), 0.05)
        k.wax.face([HOUSE.at(MID[0] + rr * cos(a) + s * rng.uniform(0.7, 1.2) * cos(q), 0.0022, MID[1] + rr * sin(a) + s * rng.uniform(0.7, 1.2) * sin(q)) for q in np.linspace(0, 2 * pi, 7)[:-1]], UP, [(0.01 * cos(q), 0.01 * sin(q)) for q in np.linspace(0, 2 * pi, 7)[:-1]])
    m = k.straw
    for _ in range(190):
        side = rng.random()
        u, v = (rng.uniform(0.5, 1.2), rng.uniform(18.9, 27.3)) if side < 0.4 else (rng.uniform(7.7, 8.4), rng.uniform(18.0, 27.3)) if side < 0.7 else (rng.uniform(0.6, 8.3), rng.uniform(26.8, 27.5))
        a, long = rng.uniform(0, pi), rng.uniform(0.07, 0.26)
        m.brush, m.shift = vec(0.36, 0.27, 0.13) * rng.uniform(0.35, 1.2), rng.uniform(0, 1, 2)
        d, e = vec(cos(a), 0, sin(a)) * long / 2, vec(-sin(a), 0, cos(a)) * rng.uniform(0.0015, 0.003)
        u, v = min(max(u, u0 + 0.01 + abs(d[0])), u1 - 0.01 - abs(d[0])), min(max(v, v0 + 0.01 + abs(d[2])), v1 - 0.01 - abs(d[2]))
        c = HOUSE.at(u, rng.uniform(0.002, 0.0045), v)
        m.face([c - d - e, c - d + e, c + d + UP * rng.uniform(0, 0.003)], UP, [(0, 0), (0, 0.01), (long, 0)])
    # Tallow under the ring.
    for j in range(36):
        a, d = rng.uniform(0, 2 * pi), 0.60 + rng.normal(0, 0.05)
        s = rng.uniform(0.005, 0.016)
        k.tint(k.wax, WAX_ * rng.uniform(0.55, 0.95), 0.05)
        k.lathe(k.wax, place(MID[0] + d * cos(a), -0.003, MID[1] + d * sin(a)), [(s, 0.0), (0, 0.0060)], 6)
    # Shells of nuts under the benches.
    for _ in range(20):
        west = rng.random() < 0.55
        u, v = (rng.uniform(0.95, 1.35), rng.uniform(22.0, 25.0)) if west else (rng.uniform(7.45, 7.95), rng.uniform(21.4, 23.0))
        k.tint(k.turned, vec(0.24, 0.13, 0.06), 0.25)
        k.lathe(k.turned, place(u, 0.0, v).on(0, 0.004, 0, pitch=rng.uniform(-60, 60), turn=rng.uniform(0, 360)), [(0.0, -0.004), (0.0095, 0.005), (0, 0.001)], 6)
    # A mug that somebody let fall, under the long bench.
    g = place(8.20, 0, 22.42)
    for j, (x, z, a) in enumerate(((0, 0, 0.0), (0.10, 0.05, 1.1), (-0.07, 0.10, 2.3), (0.03, -0.11, 3.9), (-0.12, -0.03, 5.0))):
        k.tint(k.clay, CLAY * 1.3, 0.05)
        h = g.on(x, 0.008, z, turn=degrees(a), pitch=70 + 15 * (j % 3))
        sheet(k.clay, [[h.at(0.045 * sin(q), t * 0.05 * (1 + 0.3 * ((j + i) % 2)), 0.045 * cos(q) - 0.045) for i, t in enumerate((0, 1))] for q in np.linspace(-0.6, 0.6, 4)], lambda i, e: (i * 0.02, e * 0.05), towards=UP)
    ribbon_on_floor(k, [(1.10, 25.62), (1.17, 25.55), (1.21, 25.45), (1.29, 25.41), (1.33, 25.47), (1.27, 25.53), (1.31, 25.60), (1.42, 25.63), (1.50, 25.58), (1.53, 25.49)], MADDER)


def sweepings(k, u, v, turn):
    """Somebody swept after the dance, as far as the post: a heap of leaves, straw, dust and torn ribbon that nobody took out."""
    r, m = k.r, k.straw
    f = place(u, 0, v, turn)
    foot(f.o, 0.16)
    rise = lambda x, z: 0.062 * np.exp(-((x / 0.17) ** 2) - ((z / 0.12) ** 2))
    n = 11  # Dust, which is most of it, with an edge that is nowhere the same.
    k.tint(k.clay, vec(0.098, 0.076, 0.054), 0.04)
    wide = [r.uniform(0.8, 1.25) for _ in range(n)]
    ring = lambda j, e: (lambda a, w: (0.21 * e * w * cos(a), 0.15 * e * w * sin(a)))(2 * pi * j / n, wide[j % n])
    spot = lambda q: f.at(q[0], 0.0015 + max(0.0, rise(*q) - 0.008), q[1])
    for j in range(n):
        for a, b in ((1.0, 0.55), (0.55, 0.0)):
            k.clay.face([spot(ring(j, a)), spot(ring(j + 1, a)), spot(ring(j + 1, b)), spot(ring(j, b))], UP, [(0, 0)] * 4, tones=[1.0, 1.0, 1.25, 1.25])
    for j in range(165):
        x, z = r.normal(0, 0.115), r.normal(0, 0.085)
        if j % 6 == 0:
            x, z = x * 2.6, z * 2.4
        p, a = f.at(x, 0.004 + rise(x, z) * r.uniform(0.85, 1.12), z), r.uniform(0, 2 * pi)
        if r.random() < 0.58:
            leaf_at(k, p, vec(cos(a), r.uniform(-0.15, 0.30), sin(a)), q_ := r.uniform(0.032, 0.066), q_ * 0.45, DRY[int(r.integers(5))] * r.uniform(0.45, 1.10), 0.5)
        else:
            long = r.uniform(0.05, 0.17)
            m.brush, m.shift = vec(0.34, 0.255, 0.125) * r.uniform(0.35, 1.0), r.uniform(0, 1, 2)
            d, e = vec(cos(a), 0, sin(a)) * long / 2, vec(-sin(a), 0, cos(a)) * 0.0021
            m.face([p - d - e, p - d + e, p + d + UP * 0.004], UP, [(0, 0), (0, 0.01), (long, 0)])
    broom(k, HOUSE.at(7.90, 0.0, 24.66), HOUSE.at(8.285, 1.45, 24.50))


def belt(k, u, v, turn):
    """A girdle that burst in the dance, with its buckle."""
    f, m = place(u, 0, v, turn), k.skin
    way = [(-0.34, 0.05), (-0.22, -0.02), (-0.10, 0.02), (-0.02, 0.12), (0.10, 0.13), (0.15, 0.02), (0.08, -0.07), (-0.02, -0.05), (0.02, 0.05), (0.17, 0.09), (0.31, 0.03), (0.42, 0.06)]
    way = drape.finer(np.array(way)[:, None].repeat(2, 1), 25, 2)[:, 0]
    p = [f.at(x, 0.006 + (0.007 if 13 <= j <= 18 else 0.0), z) for j, (x, z) in enumerate(way)]
    rows = []
    for j, q in enumerate(p):
        d = unit((p[min(j + 1, len(p) - 1)] - p[max(j - 1, 0)]) * vec(1, 0, 1))
        e = np.cross(UP, d) * 0.0125
        rows.append([q - e, q + e + UP * 0.007 * (0.5 + 0.5 * sin(j * 0.7))])
    k.tint(m, vec(0.150, 0.080, 0.042), 0.04)
    sheet(m, rows, lambda i, j: (i * 0.03, j * 0.025), towards=UP)
    b = [p[0] + f.way(0.030 * cos(a) - 0.022, 0, 0.022 * sin(a)) + UP * 0.002 for a in np.linspace(0, 2 * pi, 9)]
    for c, d in zip(b, b[1:]):
        k.pole(c, d, 0.0032, vec(0.30, 0.20, 0.08), k.iron, 4, 1.0, ends=False)


def ribbon_on_floor(k, way, colour, wide=0.026):
    """A ribbon that was danced off."""
    rows = []
    way = drape.finer(np.array(way)[:, None].repeat(2, 1), 31, 2)[:, 0]
    p = [HOUSE.at(u, 0.005 + 0.007 * (0.5 + 0.5 * sin(j * 0.8)), v) for j, (u, v) in enumerate(way)]
    for j, q in enumerate(p):
        d = unit((p[min(j + 1, len(p) - 1)] - p[max(j - 1, 0)]) * vec(1, 0, 1))
        s = np.cross(UP, d) * wide / 2 * (0.62 + 0.38 * cos(j * 0.45))
        rows.append([q - s, q + s + UP * 0.006 * (0.5 + 0.5 * sin(j * 0.45))])
    k.tint(k.linen, colour * 0.42 + vec(0.05, 0.045, 0.038), 0.05)
    sheet(k.linen, rows, lambda i, j: (j * wide, i * 0.1), towards=UP)


def left_behind(r, old, log, long, strake):
    """What stands on benches and sills: a mug here, a hat there."""
    k, rng = r.always, r.r
    mug(k, old.on(0.84, 0.474, 0.27, turn=160), kind="staves")
    mug(k, log.on(1.62, 0.47, 0.20, turn=20), 0.040, 0.10, "clay")
    k.jug(log.on(1.38, 0.47, 0.24, turn=-50), 0.075, 0.21, GREYWARE * 1.1, n=14)
    hat(k, strake.on(1.90, 0.478, 0.23, turn=30), vec(0.16, 0.10, 0.055))
    mug(k, long.on(2.72, 0.465, 0.20, turn=240), kind="turned", handle=False, r=0.05, high=0.075)
    mug(k, long.on(0.35, 0.0, 0.50, turn=100), kind="staves")
    # A gown over the long bench, a pair of clogs that somebody danced without, and a stool that was pulled out.
    thrown(k, long.on(1.16, 0.463, 0.362), 0.62, 0.27, 0.27, vec(0.085, 0.105, 0.120), 5, sleeve=(-0.10, 0.37))
    turnshoe(k, place(1.30, 0.0, 20.34, 78), vec(0.205, 0.122, 0.070))
    turnshoe(k, place(1.37, 0.0, 20.56, 118), vec(0.195, 0.116, 0.066))
    tub(k, place(6.62, 0, 19.18, 50), 0.185, 0.40, solid=True)
    # A shawl, where somebody sat.
    thrown(k, old.on(0.46, 0.468, 0.442), 0.52, 0.34, 0.22, vec(0.160, 0.066, 0.050), 12)
    # On the sills.
    south, west = r.w["end"], r.w["west"]
    sill = lambda w, v, x, **more: w.f.on(w.at(v) + x, 1.545, -0.10, **more)
    k.jug(sill(west, 22.58, 0.18, turn=60), 0.055, 0.15, vec(0.24, 0.18, 0.12), handle=False, n=12)
    for j in range(7):  # The flowers in it are as old as the garlands.
        a = rng.uniform(0, 2 * pi)
        p = sill(west, 22.58, 0.18).at(0.01 * cos(a), 0.13, 0.01 * sin(a))
        q = p + vec(0.07 * cos(a), rng.uniform(0.10, 0.19), 0.07 * sin(a))
        k.pole(p, q, 0.0018, DRY[1], k.straw, 3, 1.0, ends=False)
        flower(k, q, q - p, rng.uniform(0.012, 0.020), PETALS[j % 4] * 0.45 + DRY[j % 5] * 0.5)
        leaf_at(k, (p + q) / 2, vec(cos(a + 1), 0.1, sin(a + 1)), 0.05, 0.018, DRY[j % 5])
    for v, x in ((3.67, -0.16), (7.55, 0.14)):
        g = sill(south, v, x)
        k.tint(k.wax, WAX_ * 0.8, 0.1)
        k.lathe(k.wax, g, [(0.045, 0.0), (0.032, 0.006), (0.018, 0.010), (0.016, 0.030), (0.0, 0.026)], 9)
    mug(k, sill(south, 3.67, 0.15, turn=50), kind="turned", handle=False, r=0.045, high=0.07)


def loft_of(m, rings, uv, tones=None):
    """A skin about a row of rings, with its light side out."""
    a, b, c = np.asarray(rings[1]), np.asarray(rings[2]), np.asarray(rings[1]).mean(0)
    out = np.cross(b[0] - a[0], a[1] - a[0]) @ (a[0] - c) > 0
    sheet(m, [[*ring, ring[0]] if out else [*ring, ring[0]][::-1] for ring in rings], uv, tones)


def hobby_ox(r):
    """The ox that runs among them at Marenstide: a head of wood and hide on a pole, and the cloth that hides whoever bears it."""
    k, rng, w = r.always, r.r, r.w["front"]
    f = w.f.on(w.at(7.28), 1.98, 0.17, pitch=14, roll=-9, turn=6)
    big = f.on(0, 0.02, 0)
    big.x, big.y, big.z = f.x * 1.10, f.y * 1.08, f.z * 1.08
    hide = vec(0.145, 0.072, 0.036)
    n = 14
    # From the poll down to the muzzle: how far along, how wide, how deep, how far forward.
    parts = ((-0.03, 0.050, 0.040, 0.00), (0.0, 0.098, 0.082, 0.00), (0.05, 0.118, 0.105, 0.010), (0.13, 0.112, 0.105, 0.022), (0.21, 0.090, 0.088, 0.026), (0.29, 0.073, 0.072, 0.022), (0.36, 0.074, 0.066, 0.018), (0.41, 0.082, 0.066, 0.018), (0.45, 0.070, 0.052, 0.014), (0.465, 0.03, 0.02, 0.012))
    rings = [[big.at(a * cos(q), 0.20 - y, z + b * sin(q)) for q in np.linspace(0, 2 * pi, n + 1)[:-1]] for y, a, b, z in parts]
    blaze = lambda i, j: 1.0 + 1.9 * np.exp(-(((j / n * 2 * pi - pi / 2) / 0.34) ** 2)) * (1.0 if 2 <= i <= 6 else 0.3) if i < 7 else 0.55
    k.tint(k.skin, hide, 0.02)
    loft_of(k.skin, rings, lambda i, j: (j * 0.05, parts[min(i, 9)][0]), tones=blaze)
    # Its jaw hangs by a strap, and clacks when somebody pulls the cord.
    jaw = [[big.at(a * cos(q), y, z + b * sin(q)) for q in np.linspace(0, 2 * pi, 9)[:-1]] for y, a, b, z in ((-0.03, 0.05, 0.03, -0.055), (-0.14, 0.060, 0.030, -0.050), (-0.25, 0.066, 0.026, -0.035), (-0.285, 0.03, 0.01, -0.028))]
    k.tint(k.skin, hide * 0.8, 0.02)
    loft_of(k.skin, jaw, lambda i, j: (j * 0.03, i * 0.1))
    for s in (-1, 1):
        # Horns from a real ox, one of them cracked and bound with cord.
        p = [big.at(s * x, y, z) for x, y, z in ((0.070, 0.185, 0.0), (0.135, 0.205, 0.0), (0.205, 0.215, 0.012), (0.262, 0.245, 0.030), (0.292, 0.300, 0.046), (0.296, 0.358, 0.052))]
        size = (0.034, 0.031, 0.027, 0.021, 0.013, 0.002)
        for (a, b), (c, d), t in zip(zip(p, p[1:]), zip(size, size[1:]), (0.42, 0.50, 0.55, 0.50, 0.30)):
            k.pole(a, b, c, vec(0.52, 0.43, 0.29) * t, k.clay, 9, d / c, ends=False, spread=0.04)
        if s > 0:
            k.tint(k.rope_batch, HEMP * 0.7, 0.05)
            k.lathe(k.rope_batch, frame_to(p[2], p[3] - p[2]), [(0.027, 0.0), (0.031, 0.006), (0.030, 0.02), (0.029, 0.034), (0.025, 0.040)], 8)
        k.tint(k.skin, hide * 1.15, 0.05)
        e = [(0.095, 0.130, 0.0), (0.155, 0.150, 0.014), (0.215, 0.115, 0.018), (0.235, 0.072, 0.012), (0.185, 0.082, 0.004), (0.120, 0.098, 0.0)]
        fan(k.skin, [big.at(s * x, y, z) for x, y, z in e], f.z, [(x, y) for x, y, z in e], big.at(s * 0.165, 0.112, 0.026), (0.165, 0.112))
        # For eyes it has two nails with broad heads, each in a ring of soot.
        g = frame_to(big.at(s * 0.091, 0.088, 0.083), f.way(s * 0.72, 0.1, 0.75))
        k.tint(k.clay, SOOT * 1.5, 0.02)
        k.lathe(k.clay, g, [(0.024, -0.004), (0.022, 0.003), (0.012, 0.005), (0.0, 0.005)], 10)
        k.tint(k.iron, IRON * 1.1, 0.0)
        k.lathe(k.iron, g, [(0.012, 0.004), (0.009, 0.009), (0.0, 0.011)], 8)
        g = frame_to(big.at(s * 0.034, -0.212, 0.072), f.way(s * 0.35, -0.3, 0.9))
        k.tint(k.iron, IRON * 0.5, 0.0)
        k.lathe(k.iron, g, [(0.013, 0.001), (0.010, 0.003), (0.0, 0.002)], 7)
    for x in (-0.05, 0.05):  # It hangs by a thong over an iron hook.
        k.pole(f.at(x, 0.20, 0.0), w.f.on(w.at(7.28), 1.98, 0).at(0, 0.335, 0.05), 0.0045, HEMP * 0.5, k.rope_batch, 4, 1.0, ends=False)
    k.pole(w.f.on(w.at(7.28), 1.98, 0).at(0, 0.32, -0.01), w.f.on(w.at(7.28), 1.98, 0).at(0, 0.335, 0.07), 0.0075, IRON, k.iron, 6, 0.8)
    tuft = big.at(0, 0.22, 0.03)
    for j in range(44):
        a = rng.uniform(0, 2 * pi)
        k.pole(tuft + f.way(0.04 * cos(a), 0, 0.03 * sin(a)), tuft + f.way(0.065 * cos(a), -rng.uniform(0.05, 0.13), 0.035 + 0.055 * sin(a) * (sin(a) > 0)), 0.0032, hide * rng.uniform(0.4, 1.0), k.straw, 3, 0.4, ends=False)
    # The cloth: sacking with strips of all that was left over sewn on.
    wide, long, rows, cols = 0.50, 0.98, 9, 26
    phase = rng.uniform(0, 6)

    def spot(i, j):
        q, t = i / cols - 0.5, j / rows
        a = pi * 1.02 * q
        fold = (0.006 + 0.030 * t ** 0.6) * sin(2 * pi * i / 4.3 + phase + sin(3 * t))
        x = wide * (0.25 + 0.80 * t ** 0.5) * sin(a) * 0.62
        return w.f.on(w.at(7.28), 1.98, 0).at(x + 0.02 * sin(3 * t + phase), 0.17 - long * t * (1 + 0.05 * sin(q * 7 + 1)) + 0.02 * sin(i * 1.1) * (j == rows), 0.045 + (0.055 + 0.055 * t ** 0.5 + fold) * cos(a))

    k.tint(k.cloth, vec(0.20, 0.145, 0.085), 0.03)
    g = [[spot(i, j) for j in range(rows + 1)] for i in range(cols + 1)]
    sheet(k.cloth, g, lambda i, j: (i * 0.03, j * 0.11), lambda i, j: 0.78 + 0.30 * sin(2 * pi * i / 4.3 + phase + sin(3 * j / rows)), towards=w.f.z)
    for j in range(3, rows):
        for i in range(1 + j % 2, cols, 2):
            if rng.random() < 0.12:
                continue
            p = (g[i][j] + g[i][j - 1]) / 2 + w.f.z * 0.012
            colour = (MADDER, WELD, vec(0.10, 0.09, 0.075), WOAD, FLAX * 0.8, MOSS, MADDER * 0.6)[int(rng.integers(7))] * rng.uniform(0.6, 1.0)
            ribbon(k, p, rng.uniform(0.11, 0.30), rng.uniform(0.022, 0.060), colour, atan2(w.f.x[2], w.f.x[0]) + rng.uniform(-0.8, 0.8), 4, 0.05)


def staves(r):
    """What they dance with when there is no ox: eight staves in the corner, each with a rag at its end."""
    k, rng = r.always, r.r
    for j in range(8):
        u, v = 8.22 - 0.045 * (j % 4) - 0.02 * (j // 4), 27.22 - 0.05 * (j // 2) + 0.02 * (j % 2)
        foot, head = HOUSE.at(u - 0.10 - 0.02 * (j % 3), 0.0, v - 0.10), HOUSE.at(8.40 - 0.012 * (j % 3), rng.uniform(1.05, 1.32), 27.50 - 0.05 * (j % 4) - 0.03 * (j // 4))
        k.pole(foot, head, rng.uniform(0.011, 0.014), vec(0.34, 0.235, 0.135) * rng.uniform(0.6, 1.1), k.turned, 7, 0.95)
        if j % 2 == 0:
            for _ in range(2):
                ribbon(k, head + (foot - head) * 0.03, rng.uniform(0.12, 0.2), 0.022, RIBBONS[j // 2 % 5], None, 4, 0.02)


def coffer(r, f, long=1.12, deep=0.44, high=0.43):
    """A chest of boards that serves as a seat. Its lid does not shut, for there is a blanket in the way."""
    k, rng = r.always, r.r
    base = WORN * 0.62
    k.oak.kind = 1
    for x0, x1 in ((0.0, 0.04), (long - 0.04, long)):
        k.block(f, (x0, x1), (0.0, high - 0.04), (0.0, deep), base * 0.85, 0.006, k.oak)
    for y0, y1, s in ((0.07, 0.235, 0.85), (0.24, high - 0.045, 1.05)):
        k.block(f, (0.03, long - 0.03), (y0, y1), (deep - 0.035, deep - 0.008), base * s, 0.006, k.oak)
    g = f.on(0, high - 0.035, 0.0, pitch=-3.5)
    plank(k, g, (-0.02, long + 0.03), (-0.0, deep + 0.03), 0.035, 0.032, BEECH * 0.75, parts=6, worn=(0.55,))
    for x in (0.20, long - 0.22):
        k.plain(k.iron, g, (x - 0.017, x + 0.017), (0.030, 0.0385), (0.01, 0.34), IRON, skip="d")
        for z in (0.05, 0.18, 0.30):
            nail(k, g.at(x, 0.040, z), 0.008)
    k.plain(k.iron, f, (long / 2 - 0.05, long / 2 + 0.05), (0.25, 0.36), (deep - 0.008, deep - 0.002), IRON, skip="b")
    worn_cloth(k, f.on(0.34, high - 0.018, deep + 0.034), over_edge(41, 0.42, 0.25, 0.06, gather=0.74, edge=0.010, askew=0.30), (0.02, 0.03), vec(0.215, 0.180, 0.135), f.z)
    k.oak.kind = None
    k.solid(f, (0, long), (0, deep + 0.03), (0, high))
    seats(r, f.on(0, 0, deep / 2), [long / 2], high, 0.52)


def credence(r):
    """A narrow board by the cask, where they wash the mugs, with its spoons and sieves over it."""
    k, rng, w = r.always, r.r, r.w["west"]
    long, deep, high = 1.25, 0.40, 0.84
    f = w.f.on(w.at(26.78), 0, 0.02)
    plank(k, f, (0, long), (0.0, 0.20), high, 0.032, PINE * 0.80, parts=5)
    plank(k, f, (-0.02, long + 0.01), (0.205, deep), high - 0.002, 0.032, PINE * 0.92, parts=5)
    for x in (0.10, long - 0.11):
        for z in (0.05, deep - 0.05):
            k.beam(f.at(x, 0, z), f.at(x, high - 0.03, z), 0.058, 0.055, WORN * 0.55, up=f.x, chip=0.005, ends=False)
        k.beam(f.at(x, high - 0.075, 0.05), f.at(x, high - 0.075, deep - 0.05), 0.045, 0.07, WORN * 0.5, chip=0.005)
        k.beam(f.at(x, 0.19, 0.05), f.at(x, 0.19, deep - 0.05), 0.040, 0.05, WORN * 0.5, chip=0.005)
    plank(k, f, (0.03, long - 0.04), (0.06, deep - 0.04), 0.235, 0.024, PINE * 0.45, parts=3)
    k.solid(f, (0, long), (0, deep), (0, high))
    top = f.on(0, high, 0)
    # A basin with grey water, mugs on their heads to dry, a heap of bowls, a loaf board without a loaf.
    b = top.on(0.30, 0, 0.20)
    k.tint(k.turned, vec(0.25, 0.165, 0.095), 0.05)
    k.lathe(k.turned, b, [(0.13, 0.0), (0.185, 0.07), (0.195, 0.085), (0.18, 0.083), (0.155, 0.055)], 18)
    k.tint(k.wax, vec(0.085, 0.075, 0.058), 0.02)
    k.lathe(k.wax, b, [(0.160, 0.058), (0.0, 0.0585)], 16)
    for x, z, kind in ((0.60, 0.10, "staves"), (0.71, 0.13, "turned"), (0.63, 0.24, "staves"), (0.755, 0.27, "clay")):
        high_ = dict(staves=0.12, clay=0.10, turned=0.085)[kind]
        mug(k, top.on(x + rng.uniform(-0.01, 0.01), high_, z, roll=180, turn=rng.uniform(0, 360)), 0.041, high_, kind, kind != "turned")
    for j in range(4):
        k.bowl(top.on(0.97 + 0.004 * j, 0.022 * j, 0.15, turn=70 * j), 0.100 - 0.003 * j, 0.05, vec(0.27, 0.175, 0.10) * rng.uniform(0.75, 1.1))
    worn_cloth(k, f.on(1.04, high + 0.004, deep), over_edge(21, 0.40, 0.34, 0.15, gather=0.88, edge=0.006, askew=0.20, thick=0.007, bend=0.03, sag=0.0), (0.024, 0.04), vec(0.330, 0.290, 0.220), f.y + f.z)
    k.jug(f.on(0.34, 0.235, 0.21, turn=100), 0.11, 0.30, CLAY * 0.95, n=14)
    tub(k, f.on(0.72, 0.235, 0.20), 0.13, 0.17, solid=False, full=vec(0.05, 0.045, 0.038))
    k.jug(f.on(1.0, 0.235, 0.21, turn=-60), 0.085, 0.24, GREYWARE * 0.85, n=12)
    # The rail with what hangs on it.
    k.beam(w.f.at(w.at(26.72), 1.62, 0.014), w.f.at(w.at(25.62), 1.625, 0.014), 0.028, 0.065, WORN * 0.5, chip=0.005)
    rail = w.f.on(w.at(26.72), 1.62, 0.03)
    for x in (0.10, 0.27, 0.46, 0.70, 0.90, 1.02):
        k.pole(rail.at(x, 0, -0.01), rail.at(x, 0.012, 0.045), 0.006, WORN * 0.8, k.turned, 5, 0.9)
    wood = vec(0.29, 0.19, 0.105)
    k.pole(rail.at(0.10, 0.03, 0.035), rail.at(0.105, -0.27, 0.030), 0.008, wood, k.turned, 6, 0.9)
    k.bowl(rail.on(0.106, -0.33, 0.035, pitch=78), 0.048, 0.04, wood * 0.8)
    k.pole(rail.at(0.27, 0.03, 0.035), rail.at(0.262, -0.24, 0.028), 0.007, wood * 0.7, k.turned, 6, 1.1)
    k.plain(k.turned, rail.on(0.262, -0.30, 0.02), (-0.030, 0.030), (-0.055, 0.065), (0.0, 0.010), wood * 0.8)
    # A sieve of horsehair in its ring.
    g = frame_to(rail.at(0.48, -0.14, 0.01), rail.z)
    k.tint(k.turned, wood * 0.9, 0.05)
    k.lathe(k.turned, g, [(0.130, 0.0), (0.131, 0.07), (0.125, 0.07), (0.125, 0.012)], 20)
    k.tint(k.linen, vec(0.11, 0.095, 0.075), 0.02)
    k.lathe(k.linen, g, [(0.126, 0.012), (0.0, 0.009)], 20)
    k.coil(rail.on(0.72, -0.12, 0.016, pitch=88), 0.075, 4, 0.0055, HEMP * 0.6)
    k.pole(rail.at(0.90, 0.03, 0.035), rail.at(0.905, -0.10, 0.030), 0.0045, IRON * 1.3, k.iron, 5, 1.0)
    k.tint(k.iron, IRON * 1.6, 0.05)
    k.lathe(k.iron, rail.on(0.905, -0.19, 0.035, pitch=6), [(0.012, 0.0), (0.020, 0.03), (0.055, 0.09), (0.052, 0.09), (0.016, 0.03)], 12)
    mug(k, rail.on(1.02, -0.11, 0.055, roll=8), 0.038, 0.10, "staves")
    xs_ = [w.at(26.72) + e for e in (-0.05, 0.02, 0.3, 0.6, 0.85, 1.08, 1.15)]
    left = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]
    shade(r, "west", [[(x, 1.62 + 0.02, 1.0) for x in xs_], [(x, 1.62 - 0.05, max(e, 0.58)) for x, e in zip(xs_, left)], [(x, 1.62 - 0.19, 1.0) for x in xs_]])


def candle_box(r, w, x, y):
    """Where the tallow candles are kept from the mice, with its lid that slides."""
    k = r.always
    f = w.f.on(x, y, 0.0)
    base = WORN * 0.66
    k.plain(k.oak, f, (-0.085, 0.085), (0.0, 0.34), (0.0, 0.012), base * 0.9, skip="b")
    k.plain(k.oak, f, (-0.085, -0.073), (0.0, 0.26), (0.012, 0.10), base)
    k.plain(k.oak, f, (0.073, 0.085), (0.0, 0.26), (0.012, 0.10), base)
    k.plain(k.oak, f, (-0.085, 0.085), (-0.012, 0.004), (0.0, 0.108), base)
    k.plain(k.oak, f, (-0.073, 0.073), (0.0, 0.17), (0.090, 0.100), base * 1.2)
    for j in range(7):
        a = -0.055 + 0.018 * j
        k.pole(f.at(a, 0.01, 0.05 + 0.012 * (j % 2)), f.at(a + 0.006 * ((j * 3) % 5 - 2), 0.225 + 0.012 * (j % 3), 0.045 + 0.02 * (j % 2)), 0.0105, WAX_ * 0.85, k.wax, 6, 0.9)
    k.pole(f.at(0, 0.305, 0.01), f.at(0, 0.308, 0.03), 0.006, IRON, k.iron, 5, 1.2)


def make(r):
    for k in (r.always, r.evening):
        skins(k)
    k = r.k
    FEET.clear()
    overhead(r)
    for side in r.w:
        r.hem(side)
    west, east, south, north = (r.w[s] for s in ("west", "east", "end", "front"))
    lime_wall(r, "front", frieze=False)
    lime_wall(r, "east", [(east.at(21.12), east.at(24.90))])
    lime_wall(r, "end", [(south.at(7.05), south.at(2.35))])
    lime_wall(r, "west", [(west.at(25.55), west.at(21.95))])
    doorways(r)
    windows(r)
    thresholds(r)
    stage(r)
    painted_cloth(r)
    old = settle(r, 18.95, 21.15)
    log = log_bench(r, 22.15, 25.25)
    long = trestle_bench(r, 21.32, 24.72)
    strake = boat_bench(r, 4.20, 6.75)
    tables(r)
    river_poles(r)
    festoons(r)
    hoop(r)
    boat(r)
    pegs(r)
    serving(r)
    round_table(r)
    corner(r)
    litter(r)
    sweepings(r.always, 7.66, 24.70, 20)
    belt(r.always, 2.55, 20.35, 35)
    left_behind(r, old, log, long, strake)
    # The drum lies on the box, with its stick on it, and the strap it is carried with hangs down.
    g = place(5.41, STAGE[4] + 0.158, 17.22)
    tabor(k, g, 0.150, 0.125)
    k.pole(g.at(-0.10, 0.137, 0.06), g.at(0.19, 0.136, -0.04), 0.0065, vec(0.42, 0.29, 0.16), k.turned, 6, 1.35)
    k.rope([g.at(0.11, 0.07, 0.115), g.at(0.13, 0.01, 0.16), g.at(0.10, -0.150, 0.17), g.at(0.22, -0.153, 0.24), g.at(0.31, -0.153, 0.18)], 0.006, vec(0.30, 0.19, 0.11), 5)
    before = marks(r)
    fiddle(k, north.f.on(5.74, 1.24, 0.02, roll=3))
    shade_of(r, "front", before, 0.060, 0.40, 0.040, off=(0.032, -0.030), only=lambda x, y: np.abs(x - 5.74 + 0.05 * (y - 1.24)) < np.where(y > 1.36, 0.045, 0.125))
    curtain(r, east, 3.98, 4.34, 2.50, 0.05, vec(0.175, 0.118, 0.076), folds=5)
    k.pole(east.f.at(1.72, 2.545, 0.155), east.f.at(4.42, 2.54, 0.155), 0.013, IRON, k.iron, 7, 1.0)
    before = marks(r)
    hobby_ox(r)
    shade_of(r, "front", before, 0.085, 0.33, 0.060, off=(0.060, -0.045), near=0.40, only=lambda x, y: (y < 2.20) & (np.abs(x - north.at(7.28)) < 0.26 + 0.2 * (y < 1.9)))
    staves(r)
    coffer(r, south.f.on(south.at(3.98), 0, 0.03))
    credence(r)
    candle_box(r, north, 1.12, 1.22)
    shutter(r, south, 1.41, 1.78, 1.52, 2.57, -1)
    shutter(r, south, 3.93, 4.28, 1.53, 2.56, 1, lost=True)
    shutter(r, south, 5.28, 5.66, 1.52, 2.57, -1)
    shutter(r, west, 4.07, 4.46, 1.52, 2.57, 1)
    # Three lanterns that are not alike, lit at dusk with the candles: nobody burns tallow by day in here. A fourth has lost a pane and has no candle in it.
    wooden_lantern(r, arm(r, north, 1.45, 2.36, 0.34), 115_000, 0.074, 0.21, 0.06, turn=12)
    for p, make_, more in (((1.40, GIRDERS[1]), tin_lantern, dict(turn=40)), ((7.55, GIRDERS[2]), wooden_lantern, dict(turn=-20, half=0.066, high=0.235, base=WORN * 0.42))):
        q = HOUSE.at(p[0], LOW - 0.02, p[1])
        k.pole(q + UP * 0.03, q - UP * 0.012, 0.006, IRON, k.iron, 5, 1.0)
        make_(r, q, 105_000, chain=0.10, **more)
    wooden_lantern(r, arm(r, south, 3.55, 2.30, 0.28), 0, 0.080, 0.22, 0.05, turn=-35, lit=False, gone=0)
    sconce(r, south, 3.18, 1.76, 0, kind="broken")
    kinds = ["iron", "board", "clay", "iron", "board"]
    for w, (side, fires) in zip((north, west, south, east), (("front", FLAMES["front"][1:]), ("west", FLAMES["west"]), ("end", FLAMES["end"]), ("east", FLAMES["east"]))):
        for x, y in fires:
            sconce(r, w, x, y - 0.10, 80_000, r.r.uniform(0.06, 0.13), kinds.pop(0))
    boards(r)
    # Where the ring goes, hand in hand.
    for j in range(10):
        a = 2 * pi * (j + 0.5) / 10
        r.spot("stand", MID[0] + 1.9 * cos(a), MID[1] + 1.9 * sin(a), degrees(atan2(-cos(a), -sin(a))))


# The windows are few and small, and by day the eye gets used to it.
BOUNCE = 0.004
TONE = dict(day=420.0, even=0.055, evening=2.35, glare=3.4)
# What the walls and bodies throw about: less than elsewhere, for here it is to be dark between the flames.
FILL = [((1.45 + 2.0 * i * 1.5, 1.4, 18.2 + 2.9 * j), 320) for i in range(3) for j in range(4)]
FINE = dict(daboard=0.26, strip=0.30, hewn=0.40, sacking=0.25, plaster=0.215, oak=0.42)
VIEWS = dict(
    stage=((4.6, 1.6, 22.4), (3.5, 1.2, 17.2), 62), poles=((3.2, 1.6, 23.0), (8.4, 1.25, 23.0), 62), ring=((1.6, 1.6, 26.4), (4.9, 1.9, 21.0), 70), settle=((3.0, 1.55, 21.3), (0.5, 0.9, 20.2), 60),
    serving=((2.9, 1.6, 25.1), (0.9, 1.0, 27.4), 60), tables=((5.9, 1.6, 20.4), (7.6, 0.8, 17.3), 62), south=((4.4, 1.6, 22.6), (4.6, 1.3, 27.5), 66), west=((5.2, 1.6, 24.4), (0.5, 1.15, 23.2), 62),
    floor=((4.4, 1.6, 20.2), (4.4, 0.0, 22.2), 60), mask=((7.0, 1.6, 19.6), (7.25, 1.5, 17.0), 55), credence=((2.9, 1.6, 26.3), (0.4, 1.0, 26.0), 55), boat=((3.4, 1.6, 24.4), (1.9, 2.2, 25.8), 45), cloth=((3.6, 1.6, 19.4), (3.55, 1.8, 17.0), 55), up=((6.6, 1.6, 25.8), (4.3, 2.5, 22.4), 62))
