"""The store of the Hungry Ox: what the house eats, drinks and burns, and what the boatmen have left when they could not pay.

Its walls are field stone in courses, limed as high as somebody could reach, and its floor is of flags that were laid by whoever had a
barrow. Most of what lies here takes its colours from one picture, `ox_store.ktx2`, which `paint_store.py` makes: a band for rope, one for
malt, one for dried fish and so on.
"""
from contextlib import contextmanager
from functools import cache, wraps
from math import cos, hypot, sin

from mathutils import Vector
from mathutils.geometry import delaunay_2d_cdt

import drape
import shell
from grain import ACROSS, BROAD, Grain
from grain import HIGH as TALL
from loft import candle
from paint_store import BANDS, CELLS, HIGH, MORE
from paint_store import N as POINTS
from shell import *  # noqa: F403

pictures.add("store", 1.0)
# The same pictures, for what the light has to be finer on: the stones of the walls, and the flags that something stands on. `struck` is
# where the bars of a window or the posts of the shelves throw hard shadows, and what is between the stones can do with less.
pictures.KINDS.update(rubble=("store", None), struck=("store", None), pointing=("store", None), flag=pictures.KINDS["stone"])
pictures.TILES.update(rubble=1.0, struck=1.0, pointing=1.0, flag=1.6)
# Two small windows by day and two lanterns in the evening for so large a room: the eye gets used to it, and the corners stay dark. Near a flame it is
# much lighter than between them, so little is taken off at the top.
TONE = dict(always=8.6, day=900.0, evening=10.5, even=0.0, glare=3.4, about=1.25)
# No light but what comes from somewhere.
FILL = []
# A flag has to take the shadow of what stands on it.
# The little that one bounce of the day may bring here, where the windows are two and small.
BOUNCE = 0.020
# The shadow of a post on a wall falls on stones that have no corner where it ends.
SOFT = dict(rubble=0.12, struck=0.12, pointing=0.12)
FINE = dict(stone=0.20, flag=0.13, rubble=0.43, struck=0.19, pointing=1.00, store=0.80, oak=0.80)

on_stone = lambda c: np.asarray(c, float) / vec(0.32, 0.285, 0.23)
PALE, DRY = vec(0.345, 0.265, 0.175), vec(0.215, 0.165, 0.115)
SOOTY = vec(0.060, 0.043, 0.030)
JUTE, MEALY = vec(0.30, 0.225, 0.135), vec(0.44, 0.375, 0.27)
MUD = vec(0.195, 0.145, 0.092)
HAZEL = vec(0.185, 0.130, 0.080)
IRONED = vec(0.060, 0.045, 0.036)
MID, PROPS = 16.25, (3.75, 7.45)  # The girder, and the posts under it.
# The kinds of wood in `ox_board`, as `grain.py` counts them.
CLEFT, SAWN, GREY, PINE, SMOKED, SILVER, ASH, ELM = range(8)


# ------------------------------------------------------------------------------------------------- wood
class Wood(Grain):
    """`k.oak` in this room. What is made here knows of what tree it is, and what is drawn through a grid of places lies on its board at
    once. `among` says which trees there are to choose between, and what is tinted at once is of one of them."""
    among = tuple(range(8))
    straight = 0.55  # So small a picture of a tree has too many waves for its length. It is drawn out along the grain.

    def __init__(self, tile, kit):
        self.known = {}
        super().__init__(tile, kit)

    @property
    def kind(self):
        return self.among[int(self.shift[0] * 7919.0 % 1 * len(self.among))]

    @kind.setter
    def kind(self, one):
        if one is not None:
            self.among = (one,)

    def even(self):
        """Half of what makes one kind darker than the rest is taken away again: the tone of a thing says the other half."""
        n = pictures.picture("board").shape[1] // 8
        return shades(self.kind, n)

    def face(self, points, normal, uv, normals=None, tones=None):
        was, self.brush = self.brush, self.brush * self.even()
        super().face(points, normal, uv, normals, tones)
        self.brush = was

    def lay(self, uv):
        """Places in metres, across the grain and along it, as places in the picture."""
        uv, room = np.asarray(uv, float) * (2.0 / self.tile) * (1, self.straight), BROAD - 0.016
        x, y = uv[:, 0], uv[:, 1]
        lo, wide = x.min(), np.ptp(x)
        part = (self.shift[0] * 31.7 + lo * 2.3) % 1
        x = x - lo + part * (room - wide) if wide <= room else np.abs((x / room + part) % 2 - 1) * room
        return np.stack([(self.kind * BROAD + 0.008 + x) / ACROSS, y / TALL + self.shift[1] + lo * 0.37], 1)

    def put(self, first, uv):
        self.known.update(zip(range(first, first + len(uv)), self.lay(uv)))
        self.shifts.append(np.array(self.shift, float))
        self.kinds.append(self.kind)
        self.faces += 1
        self.own += [len(self.shifts) - 1] * len(uv)
        self.side += [self.faces] * len(uv)

    def cut(self, corners_, faces):
        super().cut(corners_, faces)
        self.known = {i: v for i, v in self.known.items() if i < corners_}

    def arrays(self):
        out = Marked.arrays(self)
        mine = np.array(sorted(self.known), int)
        rest = np.setdiff1d(np.arange(len(self.p)), mine)
        uv = np.zeros((len(self.p), 2))
        uv[mine] = [self.known[i] for i in mine]
        own, side = self.own, self.side
        self.own, self.side = [own[i] for i in rest], [side[i] for i in rest]
        uv[rest] = self.laid(np.array(self.p, float)[rest], np.array(self.uv, float)[rest])
        self.own, self.side = own, side
        return dict(out, uv=uv.astype(np.float32))


@cache
def shades(kind, n):
    c = pictures.picture("board")
    return (c.mean((0, 1)) / c[:, kind * n:(kind + 1) * n].mean((0, 1))) ** 0.5


@contextmanager
def of(k, *kinds):
    """What is made meanwhile is of one of these trees."""
    was, k.oak.among = k.oak.among, kinds
    yield
    k.oak.among = was


def made_of(*kinds):
    """Each of these things is of one tree, and which goes round."""
    def outer(make):
        made = [0]

        @wraps(make)
        def inner(k, *a, **more):
            made[0] += 1
            with of(k, kinds[made[0] * 5 % 7 * made[0] % len(kinds)]):
                return make(k, *a, **more)

        return inner

    return outer


def timber(k, tone, spread=0.07):
    """The brush for a piece of wood that gives back `tone`."""
    k.tint(k.oak, on_oak(tone), spread)
    return k.oak.brush.copy()


# ------------------------------------------------------------------------------------------------- how a thing gets its skin
def ink(name, colour=None):
    """The brush for a band of the picture: as it is painted, or so that it gives back `colour` on the whole."""
    c, whole = pictures.picture("store"), pictures.even("store")
    a, b = BANDS[name]
    return whole if colour is None else np.asarray(colour, float) * whole / c[a:b].mean((0, 1))


def cell(name, colour=None):
    """The same for one of the pieces beside each other. Gives the brush, and where x and y from -1 to 1 lie."""
    c, whole = pictures.picture("store"), pictures.even("store")
    row, them = ("cells", CELLS) if name in CELLS else ("more", MORE)
    (a, b), k, n = BANDS[row], them.index(name), POINTS // 8
    brush = whole if colour is None else np.asarray(colour, float) * whole / c[a:b, k * n:(k + 1) * n].mean((0, 1))
    return brush, lambda x, y: np.stack(np.broadcast_arrays((k + 0.5 + 0.47 * np.asarray(x)) / 8, (a + (0.5 - 0.47 * np.asarray(y)) * n) / HIGH), -1)


def strip(name, u, v):
    """A place in a band: `u` runs along it and repeats with every 1, and `v` goes across it and back, and across again."""
    a, b = BANDS[name]
    v = np.abs((np.asarray(v, float) + 1) % 2 - 1)
    return np.stack(np.broadcast_arrays(np.asarray(u, float), (a + 1.5 + (b - a - 3) * v) / HIGH), -1)


# The walls are of one stone from one field, and among the flags lie some of a darker one from the river.
STONES = (("stone", vec(1, 1, 1)), ("hard", vec(0.84, 0.86, 0.85)))


def of_stone(by):
    """Which stone it is, for a number from 0 to 1: its band, how high that is in metres, and what makes it as light as the first."""
    name, hue = STONES[int(by > 0.72)]
    a, b = BANDS[name]
    return name, (b - a) / POINTS * 1.6, hue * ink(name, vec(1, 1, 1)) / ink("stone", vec(1, 1, 1))


def put(m, p, n, uv, c, i):
    """Corners and faces as they are."""
    first = len(m.p)
    m.p += list(p)
    m.n += list(n)
    m.uv += list(m.shift + np.asarray(uv, float) / m.tile)
    if isinstance(m, Wood):
        m.put(first, uv)
        c = c * m.even()
    m.c += list(np.broadcast_to(c, np.shape(p)))
    m.w += [m.kit.piece] * len(p)
    m.i += [(first + a, first + b, first + d) for a, b, d in i]


def corners(rows, cols):
    a = np.arange(rows * cols).reshape(rows, cols)
    a, b, c, d = (x.ravel() for x in (a[:-1, :-1], a[1:, :-1], a[1:, 1:], a[:-1, 1:]))
    return np.concatenate([np.stack([a, b, c], 1), np.stack([a, c, d], 1)])


def sheet(m, p, uv, colour=None, out=None, loop=False, known=False):
    """A soft surface through a grid of places. It looks away from its own middle, or towards `out`, or with `known` as its rows and its
    columns turn. With `loop` the last column lies on the first. `colour` is one for all, or one for each place."""
    p = np.asarray(p, float)
    rows, cols = p.shape[:2]
    if loop:
        q = np.concatenate([p[:, -2:-1], p, p[:, 1:2]], 1)
        across = q[:, 2:] - q[:, :-2]
    else:
        across = np.gradient(p, axis=1)
    n = np.cross(np.gradient(p, axis=0), across)
    long = np.linalg.norm(n, axis=2, keepdims=True)
    side = 1 if known else ((p - p.mean((0, 1))) * n).sum() if out is None else (n @ out).sum()
    turn = -1 if side < 0 else 1
    bad = long[..., 0] <= 1e-12
    n = n / np.maximum(long, 1e-12) * turn
    if bad.any():
        # The tip of a round thing has no way of its own: it looks as those about it do.
        for r, c in zip(*np.nonzero(bad)):
            near = n[1 if r == 0 else max(0, r - 1)].mean(0)
            n[r, c] = near / max(np.linalg.norm(near), 1e-9)
    i = corners(rows, cols)
    c = m.brush if colour is None else np.asarray(colour, float)
    put(m, p.reshape(-1, 3), n.reshape(-1, 3), np.broadcast_to(uv, (rows, cols, 2)).reshape(-1, 2), c if c.ndim == 1 else np.broadcast_to(c, p.shape).reshape(-1, 3), i if turn > 0 else i[:, ::-1])


def turned(k, m, f, line_, n=14, colour=None, skin=None, oval=1.0, rough=0.0, arc=(0.0, 2 * pi), seed=None):
    """What a wheel makes, from places (radius, height) that go up on its outside, over its rim and down within. `skin(u, t, run)` gives
    where it lies in the picture, with u from 0 to 1 round it, t from 0 to 1 along the line and `run` the same in metres. `rough` makes it
    out of true."""
    line_ = np.asarray(line_, float)
    run = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(line_, axis=0).T))])
    u = np.linspace(0, 1, n + 1)
    a = arc[0] + (arc[1] - arc[0]) * u
    r, y = line_[:, :1], line_[:, 1:]
    whole = abs(arc[1] - arc[0] - 2 * pi) < 1e-6
    if rough:
        seed = int(k.r.integers(1 << 20)) if seed is None else seed
        q = np.stack(np.broadcast_arrays(np.cos(a)[None] * 1.3, y / max(r.max(), 1e-6) * 1.1, np.sin(a)[None] * 1.3), -1)
        r = r * (1 + rough * noise(q.reshape(-1, 3), seed).reshape(len(line_), -1))
    p = f.o + (r * np.cos(a))[..., None] * f.x + (y + 0 * a)[..., None] * f.y + (r * np.sin(a) * oval)[..., None] * f.z
    wide = float(line_[:, 0].max()) * (arc[1] - arc[0])
    t = run / max(run[-1], 1e-9)
    uv = np.stack(np.broadcast_arrays(u[None] * wide, -run[:, None]), -1) if skin is None else skin(u[None], t[:, None], run[:, None])
    if colour is not None:
        colour = np.asarray(colour, float)
        if colour.ndim == 2:
            colour = np.broadcast_to(colour[:, None], p.shape)
    sheet(m, p, uv, colour, loop=whole, known=True)


def tube(k, m, points, r, colour=None, n=5, skin=None, ends=True, flat=1.0, up=UP):
    """A round thing along a line, as thick as `r` says for each place."""
    p = np.asarray(points, float)
    r = np.broadcast_to(np.asarray(r, float), len(p))
    way = np.gradient(p, axis=0)
    way /= np.maximum(np.linalg.norm(way, axis=1, keepdims=True), 1e-9)
    x = np.cross(way[0], up)
    x = unit(x if np.linalg.norm(x) > 1e-2 else np.cross(way[0], vec(1, 0, 0)))
    xs = []
    for w in way:
        x = unit(x - w * (x @ w))
        xs.append(x)
    xs = np.array(xs)
    ys = np.cross(way, xs)
    u = np.linspace(0, 1, n + 1)
    a = 2 * pi * u
    out = np.cos(a)[None, :, None] * xs[:, None] + flat * np.sin(a)[None, :, None] * ys[:, None]
    q = p[:, None] + r[:, None, None] * out
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])[:, None]
    uv = np.stack(np.broadcast_arrays(u[None] * 2 * pi * r.max(), -run), -1) if skin is None else skin(u[None], run)
    uv = np.broadcast_to(uv, (len(p), n + 1, 2))
    grid(m, q, out, uv, colour)
    c = m.brush if colour is None else np.asarray(colour, float)
    for e, s in ((0, -1), (-1, 1)) if ends else ():
        if r[e] > 0.004:
            put(m, q[e, :-1], np.broadcast_to(way[e] * s, (n, 3)), uv[e, :-1], c * 0.85, [(0, j + 1, j) if s < 0 else (0, j, j + 1) for j in range(1, n - 1)])


def grid(m, p, n, uv, colour=None):
    """A surface whose normals are known. It turns the way they point."""
    rows, cols = p.shape[:2]
    n = n / np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
    i = corners(rows, cols)
    q, o = p.reshape(-1, 3), n.reshape(-1, 3)
    wrong = (np.cross(q[i[:, 1]] - q[i[:, 0]], q[i[:, 2]] - q[i[:, 0]]) * o[i].sum(1)).sum(1) < 0
    i[wrong] = i[wrong][:, ::-1]
    c = m.brush if colour is None else np.asarray(colour, float)
    put(m, q, o, np.broadcast_to(uv, (rows, cols, 2)).reshape(-1, 2), c if c.ndim == 1 else np.broadcast_to(c, p.shape).reshape(-1, 3), i)


def line(k, points, r=0.008, n=4, colour=None, ends=False):
    """Rope or cord through some places."""
    n = 3 if r < 0.0118 else min(n, 4)
    k.store.shift = vec(k.r.uniform(), 0)
    tube(k, k.store, points, r, ink("rope", colour) * k.r.uniform(0.8, 1.1), n, lambda u, run: strip("rope", run / max(r * 130, 0.5), u), ends)


def iron(k, points, r=0.006, n=3, ends=True):
    k.store.shift = vec(k.r.uniform(), 0)
    tube(k, k.store, points, r, ink("iron"), n, lambda u, run: strip("iron", run * 0.5, u * 0.4 + 0.1), ends)


def rod(k, a, b, r0, r1=None, tone=DRY, n=7, **more):
    """A stick that somebody has cut and shaved."""
    k.tint(k.oak, on_oak(tone), 0.1)
    tube(k, k.oak, [a, b], [r0, r0 if r1 is None else r1], n=n, **more)


def bar(k, m, points, wide, high, colour, skin, up=UP, chip=0.006, ends=True, rough=0.0, blotch=0.10, swell=None):
    """A piece of timber in one length through some places. Its grain runs the whole way. `skin(run, s)` lays the picture on it, with
    how far along it a corner is and how far round."""
    p = np.asarray(points, float)
    axis = unit(p[-1] - p[0])
    across = np.cross(axis, up)
    across = unit(across if np.linalg.norm(across) > 1e-3 else np.cross(axis, vec(0, 0, 1)))
    over = np.cross(across, axis)
    w, h, c = wide / 2, high / 2, 0 if max(wide, high) < 0.05 or min(wide, high) < 0.036 else min(chip, wide / 5, high / 5)
    ring = [(-w, -h), (w, -h), (w, h), (-w, h)] if c <= 0 else [(-w + c, -h), (w - c, -h), (w, -h + c), (w, h - c), (w - c, h), (-w + c, h), (-w, h - c), (-w, -h + c)]
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    seed, n, s = int(k.r.integers(1 << 20)), len(ring), 0.0
    spots = np.array([[q + across * x + over * y for x, y in ring] for q in p])
    flat = np.stack(np.broadcast_arrays(run[:, None] * 2.1, np.arange(n)[None] * 0.37, 0.5), -1).reshape(-1, 3)
    if swell is not None:
        spots = p[:, None] + (spots - p[:, None]) * np.asarray(swell, float)[:, None, None]
    if rough:
        spots = spots + ((spots - p[:, None]) / np.linalg.norm(spots - p[:, None], axis=2, keepdims=True)) * (rough * noise(flat * (1.7, 1, 1), seed).reshape(len(p), n, 1))
    shade = (1 + blotch * 1.6 * noise(flat, seed + 1)).reshape(len(p), n)
    for a in range(n):
        b = (a + 1) % n
        (x0, y0), (x1, y1) = ring[a], ring[b]
        side = hypot(x1 - x0, y1 - y0)
        way = across * (x0 + x1) + over * (y0 + y1)
        if c > 0 and a % 2 == 0:
            way = across * round((x0 + x1) / (2 * w)) + over * round((y0 + y1) / (2 * h))
        grid(m, spots[:, (a, b)], np.broadcast_to(way, (len(p), 2, 3)), skin(run[:, None], np.array([[s, s + side]])), (colour * shade[:, (a, b)][..., None]))
        s += side
    for e, sign in ((0, -1), (-1, 1)) if ends else ():
        # The end of the grain, a piece of the rings of the tree.
        brush, spot = cell("log")
        k.store.shift, x, y = np.zeros(2), k.r.uniform(-0.2, 0.2), k.r.uniform(0.1, 0.4)
        k.store.brush = brush * 0.5
        k.store.face(list(spots[e]), axis * sign, [spot(x + a / 0.40, y + b / 0.40) for a, b in ring])


def board(k, points, wide, thick, tone, up=UP, chip=0.005, ends=True, **more):
    """A sawn board in one length."""
    c = timber(k, tone)
    bar(k, k.oak, points, wide, thick, c, lambda run, s: np.stack(np.broadcast_arrays(s, -run), -1), up, chip, ends, **more)


def spar(k, a, b, wide, high, tone, up=UP, chip=0.006, ends=True, spread=0.0, cut=0.0):
    """A leg, a rail or a batten."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    long = np.linalg.norm(b - a)
    n = max(3 if long > 0.26 else 2, round(long / 0.6) + 1)
    board(k, [a + (b - a) * t for t in np.linspace(0, 1, n)], wide, high, tone, up, chip, ends)


def tree(k, points, wide, high, base, up=UP, chip=0.02, ends=False, rough=0.008):
    """A timber of oak, hewn, for the house itself and for what bears the casks."""
    k.tint(k.oak, base, 0.08)
    bar(k, k.oak, points, wide, high, k.oak.brush.copy(), lambda run, s: np.stack(np.broadcast_arrays(s, -run), -1), up, chip, ends, rough, 0.14)


def hoopline(f, r, a=0.0, b=2 * pi, n=14, rise=0.0):
    """Places on a ring about the Y of a frame."""
    return [f.at(r * cos(t), rise * j / n, r * sin(t)) for j, t in enumerate(np.linspace(a, b, n + 1))]


def hook(k, p, drop=0.10, r=0.0045):
    """An iron hook that hangs at `p`. Gives where a thing hangs on it."""
    f = HOUSE.on(turn=k.r.uniform(0, 360))
    f.o = np.asarray(p, float)
    iron(k, [f.at(0, 0, 0), f.at(0, -drop, 0), *[f.at(0.018 - 0.018 * cos(t), -drop - 0.018 * sin(t), 0) for t in np.linspace(0.5, pi * 1.1, 4)]], r, 4)
    return f.at(0.018, -drop - 0.018, 0)


# ------------------------------------------------------------------------------------------------- stones
def courses(r, long, high, tall, wide, wobble, gaps=(), split=0.25, slant=0.12):
    """Rings of corners for stones in rough courses. At the edges of the gaps the courses are straight."""
    fixed = [0.0]
    for y in sorted({high, *(y for g in gaps for y in g[2:4] if 0.05 < y < high - 0.05)}):
        if y - fixed[-1] > 0.035:
            fixed.append(y)
    ys = [(0.0, ())]
    for a, b in zip(fixed, fixed[1:]):
        n = max(1, round((b - a) / (sum(tall) / 2)))
        cut = np.cumsum(r.uniform(*tall, n))
        ys += [(a + (b - a) * c / cut[-1], None if j < n - 1 else tuple(g[:2] for g in gaps if min(abs(g[2] - b), abs(g[3] - b)) < 0.036)) for j, c in enumerate(cut)]
    seed = int(r.integers(1 << 20))

    @cache
    def edge(j, x):
        y, spans = ys[j]
        if y <= 0 or y >= high:
            return y
        # Near what has made a course straight it is straight, and farther off it goes as it likes.
        much = 1.0 if spans is None else min([1.0, *(max(a - x, x - b, 0.0) / 0.5 for a, b in spans)])
        return y + much * wobble * (float(noise([(x * 1.1, j * 7.3, 0.5)], seed)[0]) + 0.3 * float(noise([(x * 4, j * 3.1, 2.5)], seed)[0]))

    out = []
    for j in range(len(ys) - 1):
        mid, h = (ys[j][0] + ys[j + 1][0]) / 2, ys[j + 1][0] - ys[j][0]
        runs, x = [], 0.0
        for a, b, lo, hi in sorted(g for g in gaps if g[2] < mid < g[3]):
            runs.append((x, a))
            x = max(x, b)
        for a, b in [*runs, (x, long)]:
            if b - a < 0.04:
                continue
            at = [a]
            while at[-1] < b - wide[0] * 0.8:
                at.append(at[-1] + r.uniform(*wide) * (0.75 + 0.5 * h / tall[1]))
            at[-1] = b
            if len(at) < 2:
                at = [a, b]
            lean = [0.0, *r.uniform(-slant, slant, max(0, len(at) - 2)), 0.0]
            for q in range(len(at) - 1):
                x0, x1, l0, l1 = at[q], at[q + 1], lean[q] * h, lean[min(q + 1, len(lean) - 1)] * h
                if x1 - x0 < 0.012:
                    continue
                left = lambda y, x0=x0, l0=l0, mid=mid, h=h: x0 + l0 * ((y - mid) / h)
                right = lambda y, x1=x1, l1=l1, mid=mid, h=h: x1 + l1 * ((y - mid) / h)
                low, top = (lambda x, j=j: edge(j, x)), (lambda x, j=j: edge(j + 1, x))
                if h > tall[0] * 1.35 and r.random() < split:
                    cut, tilt = mid + r.uniform(-0.18, 0.18) * h, r.uniform(-0.06, 0.06)
                    middle = lambda x, cut=cut, tilt=tilt, x0=x0: cut + tilt * (x - x0)
                    out += [(left, right, low, middle), (left, right, middle, top)]
                else:
                    out.append((left, right, low, top))
    rings = []
    for left, right, low, top in out:
        x0, x1 = left((low(left(0)) + top(left(0))) / 2), right((low(right(0)) + top(right(0))) / 2)
        y0, y1 = low((x0 + x1) / 2), top((x0 + x1) / 2)
        if x1 - x0 > 0.03 and y1 - y0 > 0.012:
            ring = [(left(y0), low(left(y0))), (right(y0), low(right(y0))), (right(y1), top(right(y1))), (left(y1), top(left(y1)))]
            rings.append(np.array(ring))
    return rings


def cut_off(r, ring, joint, chips, often=0.72):
    """What is left of a stone inside its joints, with some of its corners knocked off. Gives the places, and whose corner each is."""
    size = np.ptp(ring, axis=0).min()
    g = np.minimum(r.uniform(*joint, 4), 0.22 * size) if np.ndim(joint[0]) == 0 else np.asarray([r.uniform(*j) for j in joint])
    inner, owner = [], []
    for k in range(4):
        # Its place inside the two joints that meet there.
        p, before, after = ring[k], ring[k - 1], ring[(k + 1) % 4]
        u, v = (after - p) / max(np.linalg.norm(after - p), 1e-6), (before - p) / max(np.linalg.norm(before - p), 1e-6)
        q = p + u * g[k - 1] + v * g[k]
        cut = min(r.uniform(*chips) * (1.4 if r.random() < 0.15 else 1.0), 0.22 * size)
        if r.random() < often:
            inner += [q + v * cut * r.uniform(0.5, 1.3), q + u * cut * r.uniform(0.7, 1.5)]
            owner += [k, k]
        else:
            inner.append(q)
            owner.append(k)
        long = np.linalg.norm(after - p)
        if long > 0.30 and often > 0.5:
            # Between two corners its edge goes as it was broken.
            e = r.uniform(0.35, 0.65)
            far = g[k] * (1 - e) + g[k] * e + r.uniform(0.001, max(0.002, 0.055 * size))
            inner.append(p + (after - p) * e + v * 0 + np.array([-u[1], u[0]]) * far)
            owner.append(k)
    return np.array(inner), owner


def meshed(ring, size):
    """A ring of corners with places inside it, as far from each other as `size`, and the triangles between them all. A hard shadow needs
    triangles that are about as long as they are wide."""
    low, high = ring.min(0), ring.max(0)
    nx, ny = (max(1, round(e / size)) for e in high - low)
    xs, ys = np.meshgrid(low[0] + (high[0] - low[0]) * np.arange(1, nx) / nx, low[1] + (high[1] - low[1]) * np.arange(1, ny) / ny)
    if nx > 1 and ny == 1:
        xs, ys = (low[0] + (high[0] - low[0]) * np.arange(1, nx) / nx)[None], np.full((1, nx - 1), (low[1] + high[1]) / 2)
    spots = np.stack([xs.ravel(), ys.ravel()], 1) if nx > 1 else np.zeros((0, 2))
    a, b = ring, np.roll(ring, -1, 0)
    side = b - a
    far = ((spots[:, None] - a) * np.stack([-side[:, 1], side[:, 0]], 1)).sum(2) / np.linalg.norm(side, axis=1)
    spots = spots[(far > size * 0.3).all(1)] if len(spots) else spots
    n = len(ring)
    if not len(spots):
        return ring, []
    got, _, faces, _, _, _ = delaunay_2d_cdt([Vector(e) for e in np.concatenate([ring, spots])], [], [list(range(n))], 1, 1e-6)
    p = np.array([tuple(e) for e in got])
    if len(p) != n + len(spots):
        return ring, []  # Its own corners cross each other.
    left = lambda f: np.cross(np.append(p[f[1]] - p[f[0]], 0), np.append(p[f[2]] - p[f[0]], 0))[2] > 0
    return p, [tuple(f) if left(f) else tuple(f[::-1]) for f in faces]


def bedded(k_, r, f, ring, rise, joint, tones, bed=0.0, tilt=(0, 0), chips=(0.010, 0.050), often=0.6, kind="rubble", within=(-9, 9), beside=()):
    """A stone of a wall in its mortar, which is lowest in the middle of a joint and comes up to the edge of the stone. Both have their
    places in the picture: 1.6 m of stone by as much as `of_stone` says and 1.6 by 0.15 of mortar, which runs along the joint. `tones(xy, mortar)` gives the colours."""
    m, inner, owner = getattr(k_, kind), *cut_off(r, ring, joint, chips, often)
    n, mid = len(inner), inner.mean(0)
    lift = np.maximum(rise + (inner - mid) @ np.asarray(tilt), bed + 0.003)
    d = inner - mid
    d /= np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-6)
    axes, old = np.stack([f.x, f.y, f.z]), m.shift
    flip, at = r.choice([-1, 1], 2), r.uniform(0, 1, 2)
    low, high = ring.min(0), np.ptp(ring, axis=0)
    name, tall, hue = of_stone(0 if bed > -0.01 else at[0] * 61.7 % 1)
    whole = max(tall, high[1])
    share = (ring[:, 1].max() - inner[:, 1]) / whole if flip[1] > 0 else (inner[:, 1] - low[1]) / whole
    m.shift = np.zeros(2)
    # From its left end to its right one, for a fan from one corner would draw the light out into spikes.
    i, a, b = [], 0, n - 1
    while a + 1 < b:
        i.append((a, a + 1, b))
        a += 1
        if a + 1 < b:
            i.append((a, b - 1, b))
            b -= 1
    way = np.concatenate([d * (0.22 if kind == "struck" or rise == 0.0060 else 0.42), np.ones((n, 1))], 1)
    full, faces = meshed(inner, FINE["struck"] if kind == "struck" else 0.30)
    if len(full) > n:
        # It is round at its edges and flat in the middle.
        inner, i = full, faces
        lift = np.concatenate([lift, np.maximum(rise + (inner[n:] - mid) @ np.asarray(tilt), bed + 0.003)])
        share = (ring[:, 1].max() - inner[:, 1]) / whole if flip[1] > 0 else (inner[:, 1] - low[1]) / whole
        way = np.concatenate([way, np.tile([0.0, 0.0, 1.0], (len(inner) - n, 1))])
    c = tones(inner, False) * hue
    if often > 0.5:
        # Whoever pointed it was no mason: the lime lies out over the edges of the stones, here more and there less.
        much = np.zeros((len(inner), 1))
        much[:n, 0] = (0.84 if bed > 0 else 0.50) * np.clip(0.55 + 1.0 * noise(np.column_stack([inner[:n] * 2.6, np.full(n, at[0] * 0.3)]), 61) + r.uniform(-0.13, 0.13, n), 0, 1)
        much[n:, 0] = 0.22 * r.random(len(inner) - n) ** 2
        c = c * (1 - much) + tones(inner, "lime") * much
    put(m, f.o + np.column_stack([inner, lift]) @ axes, (way / np.linalg.norm(way, axis=1, keepdims=True)) @ axes, strip(name, flip[0] * inner[:, 0] / 1.6 + at[0], share + at[1] * max(0, 1 - high[1] / tall)), c, i)
    ways = [(ring[(k + 1) % 4] - ring[k]) / max(np.linalg.norm(ring[(k + 1) % 4] - ring[k]), 1e-6) for k in range(4)]
    into = [vec(-u[1], u[0]) for u in ways]
    # It goes a little way in under that of the next stone, so that no crack is left between them.
    lap = np.array([0.006, 0.006] if often < 0.5 else [0.034, 0.064])
    outer, low_ = [ring[k] - (into[k] + into[k - 1]) * lap for k in range(4)], bed - lap[1] * 0.08
    outer, lows = [vec(e[0], min(max(e[1], within[0]), within[1])) for e in outer], [low_] * 4
    for x0, x1, y0, y1 in beside:
        for j, (x, y) in enumerate(outer):
            if x0 < x < x1 and y0 < y < y1:
                # Dressed stones stand out there, and it stops at their edge.
                outer[j] = min((x - x0, vec(x0 - 0.001, y)), (x1 - x, vec(x1 + 0.001, y)), (y - y0, vec(x, y0 - 0.001)), (y1 - y, vec(x, y1 + 0.001)), key=lambda e: e[0])[1]
                lows[j] = 0.0028
    for k in range(4):
        mine, next_ = [j for j in range(n) if owner[j] == k], [j for j in range(n) if owner[j] == (k + 1) % 4]
        spots = [(outer[k], lows[k]), (outer[(k + 1) % 4], lows[(k + 1) % 4]), *((inner[j], lift[j] - 0.0005) for j in (next_[0], *mine[::-1]))]
        i = [(0, 1, 2), *((0, j, j + 1) for j in range(2, len(spots) - 1))]
        xy = np.array([s[0] for s in spots])
        along, across = (xy - ring[k]) @ ways[k], (xy - ring[k]) @ into[k]
        lean = np.array([0.0, 0.0] + [0.30] * (len(spots) - 2))[:, None]
        way = np.concatenate([-into[k] * lean, np.ones((len(spots), 1))], 1)
        c = tones(xy, True) * np.array([0.78, 0.78] + [1.0] * (len(spots) - 2))[:, None]
        put(k_.pointing, f.o + np.column_stack([xy, [s[1] for s in spots]]) @ axes, (way / np.linalg.norm(way, axis=1, keepdims=True)) @ axes, strip("mortar", along / 1.6 + at[1] + 0.27 * k, np.clip(0.46 + across / 0.15, 0.03, 0.97)), c, i)
    m.shift = old


def stone(m, r, f, ring, rise, joint, tones, bed=0.0, tilt=(0, 0), chips=(0.010, 0.050)):
    """One stone in the plane z = 0 of a frame. `ring` are its corners in the middle of the joints, where the mortar lies at the height `bed`.
    Some of its own corners have been knocked off. `tones(xy, mortar)` gives the colours."""
    size = np.ptp(ring, axis=0).min()
    mid, g = ring.mean(0), np.minimum(r.uniform(*joint, 4), 0.22 * size)
    inner, owner = [], []
    for k in range(4):
        # Its place inside the two joints that meet there.
        p, before, after = ring[k], ring[k - 1], ring[(k + 1) % 4]
        u, v = (after - p) / max(np.linalg.norm(after - p), 1e-6), (before - p) / max(np.linalg.norm(before - p), 1e-6)
        q = p + u * g[k - 1] + v * g[k]
        cut = min(r.uniform(*chips) * (1.8 if r.random() < 0.2 else 1.0), 0.32 * size)
        if r.random() < 0.72:
            inner += [q + v * cut * r.uniform(0.6, 1.2), q + u * cut]
            owner += [k, k]
        else:
            inner.append(q)
            owner.append(k)
    inner, n = np.array(inner), len(inner)
    xy = np.concatenate([ring, inner])
    z = np.concatenate([np.full(4, bed), np.maximum(rise + (inner - mid) @ np.asarray(tilt), bed + 0.003)])
    d = xy - mid
    d = d / np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-6)
    lean = np.concatenate([np.full(4, 0.25), np.full(n, 0.07)])[:, None]
    way = np.concatenate([d * lean, np.ones((len(xy), 1))], 1)
    way /= np.linalg.norm(way, axis=1, keepdims=True)
    axes, i = np.stack([f.x, f.y, f.z]), []
    for a in range(n):
        b = (a + 1) % n
        if owner[a] == owner[b]:
            i.append((owner[a], 4 + b, 4 + a))
        else:
            i += [(owner[a], owner[b], 4 + b), (owner[a], 4 + b, 4 + a)]
    a, b = 0, n - 1
    while a + 1 < b:
        i.append((4 + a, 4 + a + 1, 4 + b))
        a += 1
        if a + 1 < b:
            i.append((4 + a, 4 + b - 1, 4 + b))
            b -= 1
    old, m.shift = m.shift, r.uniform(0, 1, 2)
    put(m, f.o + np.concatenate([xy, z[:, None]], 1) @ axes, way @ axes, np.stack([xy[:, 0], -xy[:, 1]], 1), tones(xy, np.concatenate([np.ones(4), np.zeros(n)])), i)
    m.shift = old


TONES = (vec(0.293, 0.270, 0.233), vec(0.336, 0.288, 0.222), vec(0.222, 0.205, 0.182), vec(0.390, 0.363, 0.310), vec(0.283, 0.230, 0.177), vec(0.258, 0.262, 0.248))


def weathered(seed, high):
    """What a hundred years have done to a wall, for its places X and Y: whitewash as high as an arm goes, which has come off where things
    are dragged along it, the damp of the Cut a foot and a half high, with salt over that, and the smoke of the lanterns under the joists."""

    def over(xy, base, chalk=vec(0.47, 0.435, 0.365)):
        x, y = xy[:, 0], xy[:, 1]
        big = noise(np.stack([x * 0.55 + seed, y * 0.75, 0 * x + 1.5], 1), 41)
        small = noise(np.stack([x * 3.1 + seed, y * 3.1, 0 * x + 3.5], 1), 42)
        white = np.clip(0.30 + 0.9 * big + 0.55 * small, 0, 1) * np.clip((y - 0.65) / 0.5, 0, 1) * np.clip((2.35 - y) / 0.35 + 0.5 * big, 0, 1) * 0.58
        wet = np.clip(1.2 - y / (0.50 + 0.22 * big), 0, 1)
        salt = np.clip(1 - np.abs(y - 0.70 - 0.25 * big) / 0.17, 0, 1) * np.clip(small * 1.8, 0, 1) * 0.55
        rubbed = np.clip(1 - np.abs(y - 1.15) / 0.45, 0, 1) * np.clip(0.3 + big, 0, 1) * 0.22
        smoke = np.clip((y - high + 0.60) / 0.60, 0, 1)
        white, wet, salt, smoke, rubbed = (e[:, None] for e in (white, wet, salt, smoke, rubbed))
        c = base * (1 - white) + chalk * white
        c = c * (1 - wet) + c * vec(0.42, 0.47, 0.36) * wet
        c = c * (1 - salt) + salt * vec(0.56, 0.54, 0.49)
        grime = np.clip(0.10 + 1.1 * noise(np.stack([x * 0.9 + seed, y * 1.3, 0 * x + 5.5], 1), 43) + 0.7 * noise(np.stack([x * 4.1 + seed, y * 4.6, 0 * x + 7.5], 1), 44), 0, 1)[:, None]
        return c * (1 - rubbed) * (1 - 0.42 * smoke) * (1 - vec(0.34, 0.42, 0.53) * grime)

    return over


LIME_ = vec(0.300, 0.276, 0.230)


def jambs(w, r):
    """Squared stones about the doors and the windows, long and short, as (from, to, lower, upper)."""
    out = []
    for key, a, b, lo, hi, _ in w.holes:
        pane = key == "window"
        e = 0.0 if pane else 0.125
        a, b, lo, hi = max(0.0, a - e), min(w.long, b + e), lo - (0.0 if pane else 0.05), hi + (0.10 if pane else 0.14)
        n = max(2, round((hi - lo) / 0.30))
        ys = lo + (hi - lo) * np.concatenate([[0], np.cumsum(r.uniform(0.85, 1.2, n))])
        ys = lo + (ys - lo) * (hi - lo) / (ys[-1] - lo)
        for j, (y0, y1) in enumerate(zip(ys, ys[1:])):
            for side, x in ((-1, a), (1, b)):
                long = (0.20, 0.36)[(j + (side > 0)) % 2] * r.uniform(0.85, 1.15)
                x0, x1 = (max(0.0, x - long), x) if side < 0 else (x, min(w.long, x + long))
                if x1 - x0 > 0.07:
                    out.append((x0, x1, max(0.0, y0), y1))
    return out


def masonry(room, side, seed, taken=()):
    """Field stone in lime, as it was carted from the fields: laid in courses as far as it let itself be."""
    k, w, r = room.k, room.w[side], np.random.default_rng(seed)
    high = room.high + LAP
    over = weathered(seed, high)
    gaps = [tuple(g) for g in w.gaps]
    framed = [(max(0.0, a - (0.0 if key == "window" else 0.125)), min(w.long, b + (0.0 if key == "window" else 0.125)), lo if lo > 0.1 else 0, hi + (0.10 if key == "window" else 0.14)) for key, a, b, lo, hi, _ in w.holes]
    k.rubble.shift = np.zeros(2)
    chosen = lambda base: lambda xy, lies: ink("mortar", vec(0.80, 0.80, 0.82)) * over(xy, LIME_ * 1.65 * r.uniform(0.90, 1.08)) if lies is True else ink("stone", vec(1, 1, 1)) * over(xy, LIME_ * 1.18 if lies else base)
    squared = jambs(w, r)
    for x0, x1, y0, y1 in squared:
        bedded(k, r, w.f, np.array([(x0, y0), (x1, y0), (x1, y1), (x0, y1)]), r.uniform(0.014, 0.022), (0.004, 0.009), chosen(vec(0.35, 0.315, 0.25) * r.uniform(0.85, 1.12)), 0.001, chips=(0.008, 0.02), often=0.4)
    for ring in courses(r, w.long, high, (0.180, 0.372), (0.235, 0.82), 0.060, [*framed, *squared, *taken], split=0.16, slant=0.30):
        ring[:, 0] = np.clip(ring[:, 0], 0.036, w.long - 0.036)
        small, spot_ = np.ptp(ring, axis=0).min(), w.f.at(*ring.mean(0), 0) - HOUSE.o
        u, v = spot_ @ HOUSE.x, spot_ @ HOUSE.z
        raked = side in ("front", "end") or (side == "west" and v < 4.9)
        struck = (side == "front" and u > 12.65 and spot_[1] > 1.1) or (side == "west" and v < 4.9) or (side == "end" and u < 17.2 and spot_[1] > 1.9)
        rise = min(0.034, r.uniform(0.006, 0.024) + 0.010 * (small > 0.16))
        if raked:
            # The light goes along these, and every edge that stands out would throw a shadow as long as itself.
            rise = 0.0060
        bedded(k, r, w.f, ring, rise, (0.009, 0.030), chosen((TONES[int(r.integers(len(TONES)))] * 0.9 + np.mean(TONES, 0) * 0.1) * r.uniform(0.74, 1.16)), 0.001, r.uniform(-0.016, 0.016, 2) * (0.0 if raked else 0.55), (0.010, 0.050), 0.62, "struck" if struck else "rubble", (-0.02, high + 0.02), taken)
    # What one sees in the cracks.
    xs = np.unique(np.concatenate([[0, w.long], *[g[:2] for g in gaps]]))
    ys = np.unique(np.concatenate([[0, high], *[np.minimum(g[2:], high) for g in gaps]]))
    k.clay.brush = LIME_ * 1.3
    for x0, x1 in zip(xs, xs[1:]):
        for y0, y1 in zip(ys, ys[1:]):
            mx, my = (x0 + x1) / 2, (y0 + y1) / 2
            if x1 - x0 > 1e-4 and y1 - y0 > 1e-4 and not any(a < mx < b and c < my < d for a, b, c, d in gaps):
                k.clay.face([w.f.at(x, y, -0.006) for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))], w.f.z, [(0, 0)] * 4)


def quoins(room, seed):
    """The stones of the corner by the foot of the stair, long and short: (lower, upper, along the wall of the stair, along the other)."""
    r, y, out = np.random.default_rng(seed), 0.0, []
    while y < room.high + LAP - 0.02:
        h = min(r.uniform(0.21, 0.31), room.high + LAP - y)
        a, b = r.uniform(0.38, 0.52), r.uniform(0.20, 0.27)
        out.append((y, y + h, *((a, b) if len(out) % 2 else (b, a))))
        y += h
    return out


def corner(room, them, seed):
    """Dressed, and bound round the corner. Shoulders and casks have taken their edge."""
    k, r = room.k, np.random.default_rng(seed)
    over, z, j = weathered(seed, room.high), 0.010, 0.008
    u, v = room.u0, room.spec.more[3]
    k.struck.shift = np.zeros(2)
    for y0, y1, a, b in them:
        e = r.uniform(0.018, 0.027) if 0.4 < (y0 + y1) / 2 < 1.6 else r.uniform(0.008, 0.016)
        # Once round it, as far as from one joint to the other: the place, and how far it is along.
        path = [(u - a, v - z * 0.3), (u - a + j, v - z), (u - a / 2, v - z), (u + z - e, v - z), (u + z, v - z + e), (u + z, v + b / 2), (u + z, v + b - j), (u + z * 0.3, v + b)]
        run = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(path, axis=0).T))])
        base, s0, v0 = vec(0.36, 0.325, 0.26) * r.uniform(0.85, 1.1), r.uniform(), r.uniform(0, 1 - (y1 - y0) / 0.70)
        for q in range(7):
            (p0, t0), (p1, t1) = ((path[q + e_], run[q + e_]) for e_ in (0, 1))
            way = unit(vec(p1[1] - p0[1], 0, p0[0] - p1[0]))
            edge = q in (0, 6)
            for ya, yb, lies in ((y0, y0 + j, True), (y0 + j, y1 - j, edge), (y1 - j, y1, True)):
                back = lambda p_, y: vec(p_[0], y, p_[1]) - (way * z * 0.6 if y in (y0, y1) and not edge else 0)
                spots = [back(p0, ya), back(p1, ya), back(p1, yb), back(p0, yb)]
                xy = np.array([(t0 + 3.0, ya), (t1 + 3.0, ya), (t1 + 3.0, yb), (t0 + 3.0, yb)])
                c = ink("mortar", vec(1, 1, 1)) * over(xy, LIME_) if lies else ink("stone", vec(1, 1, 1)) * over(xy, base)
                along, across = (xy[:, 1], xy[:, 0] - xy[0, 0]) if edge else (xy[:, 0], xy[:, 1] - ya)
                uv = strip("mortar", along / 1.6 + s0, 0.45 + across * 2.2 / 0.15) if lies else strip("stone", xy[:, 0] / 1.6 + s0, v0 + (y1 - xy[:, 1]) / 0.45)
                turn = np.array([[0, 1], [3, 2]])
                grid(k.struck, np.array([HOUSE.at(*s_) for s_ in spots])[turn], np.broadcast_to(HOUSE.way(*way), (2, 2, 3)), uv[turn], c[turn])


def reveal(k, w, hole, deep=0.5, base=None, m=None, sill=False):
    """The sides of a hole in a wall, in place of the plaster that the other rooms have there: squared stones to the depth of the wall."""
    a, b, lo, hi = hole
    r, lo = k.r, lo - (0 if sill else 0.03)
    over = weathered(3.3, 9.0)
    for at, x, y, z, long, high in ((w.at(a - 0.002, lo, 0), -w.z, w.y, w.x, deep, hi - lo), (w.at(b + 0.002, lo, -deep), w.z, w.y, -w.x, deep, hi - lo), (w.at(a, hi + 0.002, -deep), w.x, w.z, -w.y, b - a, deep), *([(w.at(a, lo - 0.002, 0), w.x, -w.z, w.y, b - a, deep)] if sill else [])):
        g = w.on()
        g.o, g.x, g.y, g.z = at, x, y, z
        for ring in courses(r, long, high, (0.20, 0.32), (0.22, 0.50), 0.012, slant=0.08):
            c, y0 = vec(0.36, 0.325, 0.26) * r.uniform(0.85, 1.15), lo if y[1] > 0.5 else 1.5
            tones = lambda xy, lies: (ink("mortar", vec(1, 1, 1)) * over(xy + (0, y0), LIME_) if lies else ink("stone", vec(1, 1, 1)) * over(xy + (0, y0), c))
            bedded(k, r, g, ring, 0.0, (0.004, 0.010), tones, -0.008, chips=(0.006, 0.02))


def panes(room):
    """The windows: a deep hole with a worn board in it, iron bars let into the stone, and a shutter of planks that has been thrown back."""
    k, r = room.k, room.k.r
    for w in room.w.values():
        for key, a, b, lo, hi, _ in w.holes:
            if key != "window":
                continue
            reveal(k, w.f, (a, b, lo, hi), 0.43)
            board(k, [w.f.at(x, lo - 0.018, -0.18) for x in np.linspace(a - 0.05, b + 0.05, 3)], 0.50, 0.045, vec(0.25, 0.195, 0.135), chip=0.012)
            # A head of oak over the hole, longer than it is wide.
            tree(k, [w.f.at(x, hi + 0.060, 0.0) for x in np.linspace(a - 0.20, b + 0.20, 3)], 0.10, 0.115, TIMBER * 1.1, chip=0.014, ends=True)
            for x in np.linspace(a, b, 5)[1:-1]:
                bar(k, k.store, [w.f.at(x + r.uniform(-0.006, 0.006), y, -0.24) for y in np.linspace(lo - 0.04, hi + 0.06, 4)], 0.021, 0.021, ink("iron", vec(0.085, 0.062, 0.050)), lambda run, s: strip("iron", run * 0.13, s * 2), up=w.f.z + w.f.x, chip=0.0, ends=False, rough=0.003)
            for y in (lo + (hi - lo) * 0.36, lo + (hi - lo) * 0.70):
                bar(k, k.store, [w.f.at(x, y, -0.262) for x in (a - 0.19, (a + b) / 2, b + 0.19)], 0.026, 0.010, ink("iron", vec(0.085, 0.062, 0.050)), lambda run, s: strip("iron", run * 0.13, s * 2), up=w.f.z, chip=0.0, ends=False)
            # Where they go into the stone the mason has poured lead about them.
                for s, x in ((1, a + 0.004), (-1, b - 0.004)):
                    k.clay.brush = vec(0.085, 0.086, 0.088) * r.uniform(0.8, 1.2)
                    k.clay.face([w.f.at(x, y + (0.030 + 0.006 * sin(3 * t)) * cos(t), -0.262 + 0.027 * sin(t)) for t in (round_about(7, y))], w.f.x * s, [(0, 0)] * 7)
            # The shutter, on strap hinges, flat against the wall.
            side = -1 if key and a > w.long - b else 1
            edge, wide, tone = (a - 0.09 if side < 0 else b + 0.09), b - a + 0.02, vec(0.215, 0.160, 0.110)
            x = edge
            for cut in (0.34, 0.31, 0.35):
                q = wide * cut
                board(k, [w.f.at(x + side * q / 2, y, 0.060) for y in np.linspace(lo - 0.03, hi + 0.02 + r.uniform(-0.01, 0.01), 3)], q - 0.006, 0.026, tone * r.uniform(0.8, 1.2), up=w.f.z)
                x += side * q
            for y in (lo + 0.17, hi - 0.17):
                spar(k, w.f.at(edge + side * 0.03, y, 0.087), w.f.at(edge + side * (wide - 0.04), y, 0.087), 0.028, 0.085, tone * 0.9)
                iron(k, [w.f.at(edge - side * 0.05, y, 0.070), w.f.at(edge + side * 0.02, y, 0.106), w.f.at(edge + side * wide * 0.7, y, 0.106)], [0.010, 0.010, 0.005], 5)
            line(k, [w.f.at(edge + side * (wide - 0.09), lo + 0.52, 0.075), w.f.at(edge + side * (wide - 0.085), lo + 0.44, 0.105), w.f.at(edge + side * (wide - 0.10), lo + 0.30, 0.095)], 0.005, 4)


def horn_lantern(room, p, turn, strong, lit, sides=7, r=0.085, high=0.21):
    """A lantern of sheet iron with panes of horn that hangs at `p`. `lit` is what it burns with: `room.always`, or `room.evening` if somebody lights it at dusk. `turn`
    is where the room is, so that the light comes from both of its cheeks and its post has some too."""
    k = room.k
    f = HOUSE.on(turn=turn)
    f.o = np.asarray(p, float) - UP * (high + 0.155)
    skin, tin = lambda u, t, run: strip("iron", 0.5 * u, 0.1 + 0.8 * t), ink("iron", vec(0.105, 0.080, 0.064))
    k.store.shift = np.zeros(2)
    turned(k, k.store, f, [(0.0, -0.002), (r * 1.10, 0.0), (r * 1.13, 0.012), (r * 1.02, 0.020), (r * 0.9, 0.022), (0, 0.022)], 14, tin, skin)
    turned(k, k.store, f, [(r * 1.02, high), (r * 1.15, high + 0.006), (r * 1.12, high + 0.016), (r * 0.72, high + 0.060), (r * 0.40, high + 0.088), (r * 0.42, high + 0.100), (r * 0.16, high + 0.120), (0, high + 0.124)], 14, tin * np.array([1, 1, 1, 0.9, 0.5, 0.9, 0.7, 0.7])[:, None], skin, rough=0.03)
    # Holes for the smoke.
    k.clay.brush = SOOTY * 0.25
    for t in round_about(7, 0.2):
        g = f.on(r * 0.90 * cos(t), high + 0.040, r * 0.90 * sin(t), turn=90 - np.degrees(t), pitch=-48)
        k.clay.face([g.at(0.007 * cos(e), 0.007 * sin(e), 0.002) for e in round_about(6)], g.z, [(0, 0)] * 6)
    brush, spot = cell("horn")
    ring = round_about(sides, 0.2)
    for a, b in zip(ring, [*ring[1:], ring[0] + 2 * pi]):
        iron(k, [f.at(r * cos(a), 0.016, r * sin(a)), f.at(r * cos(a), high + 0.006, r * sin(a))], 0.0048, 4, False)
        # Five places across and eight up, for the small flame that one sees as a blot behind the horn, and for its light in the horn round about.
        for fine in (False, True):
            t, y = np.linspace(0.05, 0.95, 5 if fine else 2)[None], np.linspace(0.024, high - 0.002, 8 if fine else 3)[:, None]
            x, z = (r * (fn(a) * (1 - t) + fn(b) * t) * 0.985 for fn in (np.cos, np.sin))
            q = f.o + (x + 0 * y)[..., None] * f.x + (y + 0 * t)[..., None] * f.y + (z + 0 * y)[..., None] * f.z
            if not fine:
                k.store.shift = np.zeros(2)
                grid(k.store, q, np.broadcast_to(f.way(cos((a + b) / 2), 0, sin((a + b) / 2)), q.shape), spot(t * 1.9 - 0.95, (y / high) * 1.8 - 0.9) + 0 * q[..., :2], np.broadcast_to(brush * k.r.uniform(0.85, 1.1), q.shape))
        x, y = t * 2 - 1, y / high
        halo = np.exp(-((x / 0.95) ** 2) - ((y - 0.40) / np.where(y > 0.40, 0.34, 0.24)) ** 2)[..., None]
        core = (np.clip(1 - np.abs(x) / 0.42, 0, 1) ** 1.3 * np.clip((y - 0.20) / 0.10, 0, 1) * np.clip((0.66 - y) / 0.26, 0, 1))[..., None]
        out = f.way(cos((a + b) / 2), 0, sin((a + b) / 2))
        grid(lit.batches["flame"], q + out * 0.0012, np.broadcast_to(out, q.shape), q[..., :2] * 0, vec(0.050, 0.018, 0.004) + vec(0.62, 0.250, 0.060) * halo + vec(1.75, 1.15, 0.46) * core)
    iron(k, [f.at(r * 0.40 * cos(t), high + 0.150 + r * 0.40 * sin(t), 0) for t in np.linspace(-0.5 * pi, 1.5 * pi, 11)], 0.004, 4, False)
    for s in (-1, 1):
        # The light, outside the horn, since nothing here lets any through.
        lit.light(f.at(s * r * 1.05, high * 0.42, r * 1.25), 0.030, strong / 2, True)


# Where something small stands on the floor, and how far it reaches.
STOOD = ((16.05, 7.98, 0.1), (16.50, 7.98, 0.1), (16.05, 9.10, 0.1), (16.50, 9.10, 0.1), (16.85, 6.97, 0.35), (16.70, 4.55, 0.25), (16.25, 4.90, 0.25), (16.25, 6.34, 0.25), (18.45, 5.72, 0.2), (15.62, 7.42, 0.2), (17.55, 9.86, 0.2), (18.20, 8.1, 0.7), (15.35, 4.42, 0.2), (15.9, 3.1, 0.4), (16.8, 3.2, 0.4), (17.62, 2.35, 0.1), (15.42, 0.84, 0.1), (16.75, 9.75, 0.3), (15.5, 9.9, 0.4), (12.3, 0.9, 0.4), (17.5, 1.7, 0.6))


def ground(room, seed):
    """Flags in rows that run with the house, broken and mended, with earth trodden into the joints. The way from door to door is worn and
    the corners are not."""
    k, r = room.k, np.random.default_rng(seed)
    a, _, _, b = room.spec.more
    way = [(11.3, 1.8), (13.3, 2.2), (14.0, 4.5), (13.9, 10.6)]
    wet = ((16.2, 1.95, 0.55), (17.5, 2.0, 0.45), (18.1, 3.1, 0.5), (15.9, 3.0, 0.6), (18.6, 1.4, 0.5))

    def walked(u, v):
        best = np.full(u.shape, 9.0)
        for (p, q), (s, t) in zip(way, way[1:]):
            d = np.array([s - p, t - q])
            e = np.clip(((u - p) * d[0] + (v - q) * d[1]) / (d @ d), 0, 1)
            best = np.minimum(best, np.hypot(u - p - e * d[0], v - q - e * d[1]))
        return np.clip(1.25 - best / 0.95, 0, 1)

    for u0, v0, long, deep in ((a, room.v0, room.u1 - a, b - room.v0), (room.u0, b, room.u1 - room.u0, room.v1 - b)):
        g = place(u0, 0, v0 + deep)
        g.y, g.z = -g.z, UP

        def tones(xy, base):
            u, v = u0 + xy[:, 0], v0 + deep - xy[:, 1]
            on = walked(u, v)[:, None]
            dirt = (0.5 + 0.5 * noise(np.stack([u * 1.3, v * 1.3, 0 * u], 1), 51))[:, None]
            edge = np.clip(np.minimum.reduce([room.u1 - u, v - room.v0, room.v1 - v]) / 0.7, 0, 1)[:, None]
            c = base * (0.36 + 0.16 * edge + 0.92 * on) * (1 - 0.55 * dirt * (1 - on)) * (vec(1, 1, 1) - vec(0.0, 0.04, 0.10) * (1 - on))
            for p, q, s in wet:
                c = c * (1 - 0.62 * np.clip(1.6 - 1.6 * np.hypot(u - p, v - q)[:, None] / s + 0.5 * (dirt - 0.5), 0, 1))
            # Beer rings where casks have stood, brine about the trough, meal by the sacks, tallow before the shelves.
            fine = noise(np.stack([u * 7, v * 7, 0 * u], 1), 53)[:, None]
            for p, q, s, tint_ in ((16.15, 8.95, 0.75, vec(0.46, 0.44, 0.39)), (17.75, 8.1, 0.55, vec(0.44, 0.37, 0.25)), (17.5, 9.1, 0.5, vec(0.44, 0.37, 0.25)), (14.0, 1.25, 0.5, vec(0.40, 0.37, 0.29)), (14.15, 6.0, 0.6, vec(0.105, 0.085, 0.060)), (13.35, 7.7, 0.5, vec(0.115, 0.090, 0.062)), (12.2, 1.6, 0.5, vec(0.10, 0.082, 0.060))):
                much = np.clip(1.15 - np.hypot(u - p, v - q)[:, None] / s + 0.55 * fine, 0, 1) * 0.42
                c = c * (1 - much) + tint_ * much
            return c

        for ring in courses(r, long, deep, (0.29, 0.62), (0.32, 1.00), 0.036, split=0.20, slant=0.24):
            base = (vec(0.245, 0.228, 0.198) if r.random() < 0.7 else vec(0.255, 0.220, 0.175)) * r.uniform(0.70, 1.22)
            earth = vec(0.190, 0.148, 0.104) * r.uniform(0.8, 1.2)
            u, v = u0 + ring[:, 0].mean(), v0 + deep - ring[:, 1].mean()
            near = min(np.hypot(u - p, v - q) - s for p, q, s in STOOD) < 0.22
            trod = float(walked(np.array([u]), np.array([v]))[0])

            def laid(xy, lies, base=base, earth=earth):
                return ink("mortar", vec(1, 1, 1)) * tones(xy, 0 * xy[:, :1] + earth * 0.95) if lies is True else ink("stone", vec(1, 1, 1)) * tones(xy, 0 * xy[:, :1] + (earth * 1.9 if lies else base))

            bedded(k, r, g, ring, -r.uniform(0.0, 0.004) - 0.005 * trod, (0.004, 0.015), laid, -0.021, r.uniform(-0.009, 0.009, 2), (0.012, 0.070), 0.66, "struck" if near else "rubble", (-0.02, deep + 0.02))
        # Earth and old malt in the joints.
        k.clay.brush = vec(0.085, 0.067, 0.048)
        k.clay.face([g.at(x, y, -0.0245) for x, y in ((0, 0), (long, 0), (long, deep), (0, deep))], UP, [(0, 0)] * 4)
    room.under(a, room.u1, room.v0, b, -0.05, vec(0.02, 0.016, 0.012))
    room.under(room.u0, room.u1, b, room.v1, -0.05, vec(0.02, 0.016, 0.012))


# ------------------------------------------------------------------------------------------------- what the cooper made
def coopered(k, f, at, long, staves=18, tone=DRY, rows=5, spread=0.16, ends=(True, False), inside=0.030, sunk=0.035, heads=None):
    """Staves round the Y of a frame, `at(y)` from it, each with a shade of its own. Where `ends` says so there is a rim with a head in it."""
    r, m = k.r, k.oak
    edge = np.concatenate([[0], np.cumsum(r.uniform(0.75, 1.3, staves))])
    edge = edge / edge[-1] * 2 * pi
    ys = np.linspace(0, long, rows)
    rs = np.array([at(y) for y in ys])
    dark = (1 - 0.25 * np.exp(-np.minimum(ys, long - ys) / 0.05))[:, None, None]
    wet = r.uniform(0, 1e3)
    for a, b in zip(edge, edge[1:]):
        m.shift, m.brush = r.uniform(0, 1, 2), on_oak(tone) * r.uniform(1 - spread, 1 + spread) * vec(1, r.uniform(0.97, 1.03), r.uniform(0.94, 1.06))
        out = rs * (1 + r.uniform(-0.006, 0.006))
        c, half = (a + b) / 2, (b - a) / 2 - 0.0011 / rs.max()
        q = np.array([[f.at(s * cos(t) * o, y, s * sin(t) * o) for t, o in ((c - half, 1.0), (c, 0.994 / cos(half)), (c + half, 1.0))] for s, y in zip(out, ys)])
        way = np.array([[f.way(cos(t), 0, sin(t)) for t in (c - half * 1.15, c, c + half * 1.15)]] * rows)
        grid(m, q, way, np.stack(np.broadcast_arrays(np.array([[-1, 0, 1]]) * half * rs.max(), -ys[:, None]), -1), m.brush * dark * (1 - 0.45 * np.clip(noise(np.stack([0 * ys + 1.7 * cos(c), ys * 2.2, 0 * ys + 1.7 * sin(c) + wet], 1), 17) * 1.6 - 0.1, 0, 1))[:, None, None])
    # Nothing shows between two staves but the dark.
    k.clay.brush = SOOTY * 0.5
    turned(k, k.clay, f, [(at(y) * 0.975, y) for y in np.linspace(0, long, 3)], 10)
    for e, there in enumerate(ends):
        if not there:
            continue
        y0, s = (0.0, 1) if e == 0 else (long, -1)
        rim = at(y0)
        rim_ = timber(k, tone * 0.85, 0.0)
        edge_ = [(rim, y0), (rim - inside * 0.9, y0 + s * 0.004), (rim - inside, y0 + s * (sunk + 0.01))]
        turned(k, m, f, edge_ if e else edge_[::-1], staves + 4, rim_)
        head(k, f, rim - inside + 0.004, y0 + s * sunk, -s, heads if heads is not None else tone * 1.05)


def head(k, f, radius, y, side, tone, boards=None, turn=None):
    """The round end of a cask, of four or five boards."""
    r = k.r
    n = boards or int(r.integers(4, 6))
    turn = r.uniform(-0.35, 0.35) if turn is None else turn
    cut = np.cumsum(r.uniform(0.8, 1.25, n))
    cut = -radius + 2 * radius * np.concatenate([[0], cut]) / cut[-1]
    c, s = cos(turn), sin(turn)
    for a, b in zip(cut, cut[1:]):
        xs = np.linspace(a + 0.0008, b - 0.0008, 7 if a < -radius + 1e-6 or b > radius - 1e-6 else 4)
        top = [(x, np.sqrt(max(radius**2 - x * x, 0))) for x in xs]
        q = top + [(x, -z) for x, z in top[::-1]]
        timber(k, tone, 0.16)
        k.oak.face([f.at(c * x - s * z, y, s * x + c * z) for x, z in q], f.y * side, q)
    k.clay.brush = SOOTY * 0.4
    k.clay.face([f.at(radius * cos(t), y - side * 0.004, radius * sin(t)) for t in round_about(12)], f.y * side, [(0, 0)] * 12)


def hoops(k, f, at, spots, wide=0.030, kind="iron", n=20):
    """Hoops at these heights. Of iron they are flat with a rivet, and of hazel they are half round, split, and tied with withy."""
    r = k.r
    for y in spots:
        y, h = y + r.uniform(-0.004, 0.004), wide / 2
        R = lambda e: at(max(y + e, 0)) / cos(pi / (n if kind == "iron" else 25 if at(y) > 0.24 else 16)) + 0.002
        if kind == "iron":
            k.store.shift = vec(r.uniform(), 0)
            tone = ink("iron") * r.uniform(0.7, 1.1)
            turned(k, k.store, f, [(R(-h) + 0.001, y - h - 0.001), (R(-h) + 0.0045, y - h * 0.86), (R(h) + 0.001, y + h + 0.001)], n, tone, lambda u, t, run: strip("iron", 0.8 * u, 0.2 + 0.5 * t))
            a = r.uniform(0, 2 * pi)
            k.clay.brush = IRONED * 1.5
            for d in (-0.03, 0.03):
                q, t = R(0) + 0.0060, a + d / R(0)
                out, side = f.way(cos(t), 0, sin(t)), f.way(-sin(t), 0, cos(t))
                k.clay.face([f.at(q * cos(t), y, q * sin(t)) + (side * cos(e) + f.y * sin(e)) * 0.0055 for e in round_about(5)], out, [(0, 0)] * 5)
        else:
            # Three in one, as they are painted.
            h, a, n = wide * 1.5, r.uniform(), 25 if at(y) > 0.24 else 16
            tone = ink("withy", HAZEL * r.choice([0.8, 1.0, 1.0, 1.25]) * r.uniform(0.9, 1.1))
            k.store.shift = np.zeros(2)
            turned(k, k.store, f, [(R(-h) + 0.003, y - h), (R(0) + 0.0105, y), (R(h) + 0.003, y + h)], n, tone, lambda u, t, run: strip("withy", u * 2 * pi * R(0) / 1.5 + a, np.array([0.0, 0.5, 1.0])[:, None] + 0 * u))


@made_of(CLEFT, SILVER, SAWN)
def cask(k, f, r, long, hoop="wood", tone=DRY, staves=18, ends=(True, False), heads=None, belly=0.16, rows=5):
    """A cask from its front head (y = 0) to the one at the back."""
    at = lambda y: r * (1 - belly * (2 * min(max(y / long, 0), 1) - 1) ** 2)
    coopered(k, f, at, long, staves, tone, rows, ends=ends, heads=heads)
    if hoop == "iron":
        spots = [0.022, long * 0.155, long * 0.33]
        hoops(k, f, at, [*spots, *(long - s for s in spots)], 0.034 if r > 0.25 else 0.026, "iron", staves)
    else:
        w = 0.026 if r > 0.25 else 0.019
        spots = [0.010 + w * 1.5, 0.014 + w * 4.5]
        hoops(k, f, at, [*spots, *(long - s for s in spots)], w, "wood", staves)
    return at


def strokes(k, f, x, y, count, high=0.07, z=0.0015, colour=vec(0.62, 0.60, 0.54)):
    """Chalk: strokes side by side, every fifth across the other four, in the plane X and Y of a frame."""
    r = k.r
    for j in range(count):
        a = x + (j - j // 5) * 0.017 + (j // 5) * 0.030
        p, q = ((a - 0.075, y - high * 0.30), (a - 0.008, y + high * 0.36)) if j % 5 == 4 else ((a + r.uniform(-0.004, 0.004), y - high / 2 * r.uniform(0.8, 1.1)), (a + r.uniform(-0.004, 0.004), y + high / 2 * r.uniform(0.8, 1.1)))
        chalk(k, f, p, q, r.uniform(0.0022, 0.0038), z, colour * r.uniform(0.55, 1.0))


def chalk(k, f, p, q, half, z, colour):
    d = unit(vec(q[0] - p[0], q[1] - p[1]))
    s = vec(-d[1], d[0]) * half
    k.store.shift, k.store.brush = vec(k.r.uniform(), 0), ink("mortar", colour * 0.72)
    k.store.face([f.at(*e, z) for e in ((p[0] - s[0], p[1] - s[1]), (p[0] + s[0], p[1] + s[1]), (q[0] + s[0] * 0.6, q[1] + s[1] * 0.6), (q[0] - s[0] * 0.6, q[1] - s[1] * 0.6))], f.z, strip("mortar", np.array([0, 0, 0.05, 0.05]), np.array([0.30, 0.42, 0.42, 0.30])))


def mark(k, f, x, y, r, kind, z=0.0015, colour=vec(0.50, 0.48, 0.42)):
    """What a cooper or a carter draws on a head: a ring, a cross, or the foot of a crow. It is no letter."""
    lines = dict(ring=[[(r * cos(t), r * sin(t)) for t in np.linspace(0.2, 2 * pi + 0.1, 13)]], cross=[[(-r, -r * 0.9), (r, r)], [(-r * 0.9, r), (r, -r)]], foot=[[(0, -r), (0.1 * r, r)], [(0, -r), (-r * 0.75, r * 0.6)], [(0, -r), (r * 0.8, r * 0.7)]])[kind]
    for them in lines:
        for (a, b), (c, d) in zip(them, them[1:]):
            chalk(k, f, (x + a, y + b), (x + c, y + d), 0.0035, z, colour)


@made_of(ELM, ASH)
def spigot(k, f):
    """A wooden tap in a head, with its key. Z comes out of the cask."""
    c = vec(0.30, 0.20, 0.11)
    k.tint(k.oak, on_oak(c), 0.1)
    tube(k, k.oak, [f.at(0, 0, -0.02), f.at(0, 0, 0.05), f.at(0, -0.002, 0.06), f.at(0, -0.008, 0.16)], [0.021, 0.019, 0.015, 0.013], n=8)
    tube(k, k.oak, [f.at(0, -0.035, 0.112), f.at(0, 0.055, 0.112)], [0.010, 0.012], n=7)
    k.plain(k.oak, f, (-0.030, 0.030), (0.052, 0.068), (0.105, 0.119), on_oak(c * 0.9))


@made_of(ASH)
def bung(k, f, r=0.017, out=0.02):
    """A plug in a head. Z comes out of the cask."""
    rod(k, f.at(0, 0, -0.01), f.at(0, 0, out), r * 1.1, r, PALE)


@made_of(PINE, ASH, SAWN, GREY)
def tub(k, f, r0, r1, high, hoop="wood", tone=DRY, staves=14, full=None, level=0.86, ears=0.0):
    """An open vessel, wider at its rim or at its foot. `full` is a function that draws what is in it, from a frame and a radius."""
    at = lambda y: r0 + (r1 - r0) * min(max(y / high, 0), 1)
    coopered(k, f, at, high, staves, tone, 3, ends=(False, False))
    k.tint(k.oak, on_oak(tone * 0.8), 0.06)
    t = 0.022
    turned(k, k.oak, f, [(r1, high), (r1 - t * 0.5, high + 0.003), (r1 - t, high - 0.004), (at(0.03) - t, 0.03)], staves)
    for s in (1, -1) if ears else ():
        spar(k, f.at(s * (r1 - 0.01), high - 0.02, 0), f.at(s * (r1 + 0.004), high + ears, 0), 0.085, 0.026, tone, up=f.x, chip=0.006)
    hoops(k, f, at, (high * 0.20, high * 0.76) if hoop == "wood" else (high * 0.16, high * 0.78), 0.017 if hoop == "wood" else 0.028, hoop, staves + 2)
    if full is None:
        k.tint(k.oak, on_oak(tone * 0.5), 0.06)
        turned(k, k.oak, f, [(at(0.03) - t, 0.03), (0.001, 0.03)], staves)
    else:
        full(f.on(0, high * level, 0), at(high * level) - t + 0.003)


def grains(name, t, a, r, rings, size=0.0011):
    """How a round heap lies in a band of grains, which are as large as they are: a point of the picture is `size` metres."""
    a_, b_ = BANDS[name]
    folds = max(1, round(r / (b_ - a_) / size / rings)) if rings < 50 else 1
    return strip(name, a / (2 * pi) * max(1, round(2 * pi * r * 0.6 / (size * POINTS))), t * rings * folds)


def mound(k, f, r, high, name, colour=None, rough=0.012, n=16, rings=5, hollow=0.0):
    """What is poured into something round or on to the floor: malt, sand, salt or meal."""
    seed = int(k.r.integers(1 << 20))
    t, a = np.linspace(0, 1, rings + 1)[:, None], np.linspace(0, 2 * pi, n + 1)[None]
    rx, rz = r if np.ndim(r) else (r, r)
    x, z = rx * t * np.cos(a), rz * t * np.sin(a)
    bump = noise(np.stack([x * 9, z * 9, 0 * x + 1], -1).reshape(-1, 3), seed).reshape(x.shape)
    bump[:, -1] = bump[:, 0]
    y = high * (1 - t) ** 1.15 + rough * bump * (1 - t**6) - hollow * np.exp(-((x - 0.3 * rx) ** 2 + z**2) / (0.32 * rx) ** 2)
    p = f.o + x[..., None] * f.x + y[..., None] * f.y + z[..., None] * f.z
    k.store.shift = vec(k.r.uniform(), 0)
    sheet(k.store, p, grains(name, t, a, (rx + rz) / 2, rings), ink(name, colour) * (0.84 + 0.22 * np.clip(bump, -1, 1))[..., None], out=f.y)


# ------------------------------------------------------------------------------------------------- sacks
def curled(t, p):
    """The cosine and the sine of a ring with corners: the higher `p`, the squarer."""
    c, s = np.cos(t), np.sin(t)
    m = (np.abs(c) ** p + np.abs(s) ** p) ** (-1 / p)
    return c * m, s * m


def stained(p, seed, c, much=0.35, dust=None):
    """A cloth that has been carried, set down in the wet, and had meal in it."""
    q = p.reshape(-1, 3)
    stain = np.clip(noise(q * 3.1, seed + 5).reshape(p.shape[:2]) * 1.5 - 0.2, 0, 1)[..., None]
    c = c * (1 - much * stain)
    if dust is not None:
        d = np.clip(noise(q * 5, seed + 6).reshape(p.shape[:2]) * 1.3 + 0.1, 0, 0.65)[..., None]
        c = c * (1 - d) + np.asarray(dust) * d
    c[:, -1] = c[:, 0]
    return c


# How much finer the weave of a sack is than the picture of it.
WEAVE = 1.8


def sack(k, f, wide=0.44, deep=0.34, high=0.78, tone=JUTE, lean=0.0, open_=None, dust=None, n=20, mend=None):
    """A sack that stands, tied at its neck, or rolled down over what is in it: `open_` is a band of the picture and its colour."""
    r = k.r
    seed, ph = int(r.integers(1 << 20)), r.uniform(0, 6, 4)
    a = np.linspace(0, 2 * pi, n + 1)
    if open_ is None:
        form = [(1.02, 0.0), (1.13, 0.040), (1.19, 0.13), (1.16, 0.28), (1.06, 0.44), (0.92, 0.58), (0.70, 0.70), (0.42, 0.785), (0.17, 0.845), (0.25, 0.870), (0.32, 0.905), (0.34, 0.945), (0.13, 0.930)]
    else:
        form = [(1.12, 0.0), (1.20, 0.035), (1.24, 0.12), (1.19, 0.30), (1.10, 0.52), (1.04, 0.72), (1.05, 0.80), (1.12, 0.79), (1.19, 0.83), (1.19, 0.90), (1.13, 0.955), (1.05, 0.965), (0.98, 0.93), (0.94, 0.80)]
    rows, creases = [], []
    for s, y in form:
        neck = np.clip((y - 0.52) / 0.30, 0, 1) if open_ is None else 0.0
        cx, cz = curled(a, 3.6 - 1.6 * min(1, y * 1.4))
        q = np.stack([cx * 1.6, 0 * cx + y * 2.6, cz * 1.6], 1)
        bump = (noise(q, seed) * 0.060 + noise(q * 2.3, seed + 1) * 0.050) * (1 + 1.1 * np.exp(-y / 0.16))
        # It is drawn together in creases that run out from the cord, and what is over the cord stands as it likes.
        crease = 0.6 * np.cos(6 * a + ph[0] + 0.5 * np.sin(a + ph[1])) + 0.4 * np.cos(9 * a + ph[1])
        fold = neck * (0.15 if y < 0.84 else 0.20) * crease
        rolled = (0.045 * np.cos(3 * a + ph[1]) + 0.022 * np.cos(7 * a + ph[3])) * (y > 0.7) * (open_ is not None)
        creases.append(1 + 0.30 * np.clip((y - 0.40) / 0.3, 0, 1) * (crease - 0.3) * (open_ is None))
        sag = 0.045 * np.cos(a - ph[2]) * np.sin(min(1, y / 0.7) * pi)
        m = s * (1 + bump * (1 - 0.6 * neck) + fold + sag + rolled)
        h = y * high + ((0.016 * np.cos(2 * a + ph[3]) + 0.012 * np.cos(5 * a + ph[0]) - 0.030 * (1 + np.cos(a - ph[2]))) * (y - 0.85) / 0.07 if y > 0.86 and open_ is None else 0) + 0.25 * rolled * high * (y > 0.8) + 0.12 * bump * (0.1 < y < 0.8)
        over_ = max(0.0, y - 0.85) * 0.60 * high if open_ is None else 0.0  # What is over the cord has fallen to one side.
        rows.append(f.o + np.outer(cx * m * wide / 2 + lean * y * y + over_ * np.cos(ph[2]), f.x) + np.outer(h + 0 * a, f.y) + np.outer(cz * m * deep / 2 + over_ * np.sin(ph[2]), f.z))
    p = np.array(rows)
    p[:, -1] = p[:, 0]
    k.tint(k.sacking, tone, 0.10)
    ys = np.array([y for _, y in form])
    shade = 1 - 0.38 * np.exp(-ys / 0.07) - 0.45 * np.exp(-(((ys - 0.845) / 0.018) ** 2)) * (open_ is None)
    c = stained(p, seed, k.sacking.brush * (shade[:, None] * np.array(creases))[..., None], 0.12, dust)
    sheet(k.sacking, p, np.stack(np.broadcast_arrays(a[None] * (wide + deep) / 4, -ys[:, None] * high * 1.1), -1) * WEAVE, c, loop=True, known=True)
    if mend is not None:
        # A hole that a mouse made, with a piece over it.
        q = p[2:5, mend:mend + 4] + (p[2:5, mend:mend + 4] - p[2:5].mean((0, 1))) * vec(0.022, 0, 0.022)
        brush, spot = cell("patch", vec(0.215, 0.165, 0.105))
        k.store.shift = np.zeros(2)
        sheet(k.store, q, spot(np.linspace(-0.97, 0.97, 4)[None] + 0 * q[..., 0], np.linspace(-0.97, 0.97, 3)[:, None] + 0 * q[..., 0]), brush, out=q.mean((0, 1)) - p.mean((0, 1)))
    if open_ is None:
        ring = p[8] + (p[8] - p[8].mean(0)) * 0.10
        line(k, [*ring, ring[1]], 0.006)
        line(k, [ring[3], ring[3] + f.way(0.03, -0.03, 0.02), ring[3] + f.way(0.05, -0.10, 0.03)], 0.0045)
    else:
        mound(k, f.on(0, high * 0.80, 0), (wide / 2 * 0.95, deep / 2 * 0.95), high * 0.11, *open_, n=n, hollow=0.05)


def lying(k, f, long=0.82, wide=0.48, high=0.22, tone=JUTE, tied=True, dust=None, n=12, bend=0.0):
    """A full sack on its side, along X, flat where it lies. Its mouth is at the far end of X and its seam at the near one."""
    seed = int(k.r.integers(1 << 20))
    xs = np.array([-1.0, -0.96, -0.80, -0.45, 0.0, 0.40, 0.66, 0.82, 0.93] + ([0.975, 1.02, 1.09, 1.075] if tied else [0.985, 1.0]))
    a = np.linspace(0, 2 * pi, n + 1)
    rows, shade = [], []
    for x in xs:
        if tied and x > 0.6:
            t = np.clip((x - 0.6) / 0.37, 0, 1)
            w, h = (1 - t) ** 0.7 * 0.95 + 0.12 + 0.18 * (x > 1.0), (1 - t) ** 0.6 * 0.92 + 0.13 + 0.12 * (x > 1.0)
            fold = t * (0.18 * np.cos(8 * a + seed) + 0.08 * np.cos(13 * a))
        else:
            e = min(1.0, abs(x))
            w, h, fold = 0.88 + 0.12 * (1 - e**4), (1 - e**7) ** 0.5 * 0.97 + 0.03, 0 * a
        if tied and x == 1.075:
            w, h, fold = 0.02, 0.02, 0 * a
        cx, cy = curled(a, 3.5)
        q = np.stack([0 * a + x * 1.7, cy * 1.1, cx * 1.3], 1)
        # Creases run out from its corners, and the grain in it has settled where it lay last.
        pull = 0.085 * np.cos(7 * a + seed + 2.5 * x) * np.clip((abs(x) - 0.30) / 0.5, 0, 1) * (1 - 0.6 * (abs(x) > 0.97))
        bump = 1 + 0.13 * noise(q, seed) + 0.07 * noise(q * 2.1, seed + 1) + fold + pull
        y = np.minimum(np.maximum(cy * h * bump, -0.80), 0.90 + 0.10 * noise(q * 1.4, seed + 2)) * high / 2 + high * 0.40 + bend * x * x - 0.018 * x * x
        z = cx * w * bump * wide / 2
        ear = 0.035 * (abs(x) > 0.95 and not (tied and x > 0)) * np.abs(cx) ** 6 * np.sign(x)
        rows.append(f.o + np.outer(x * long / 2 + ear, f.x) + np.outer(y, f.y) + np.outer(z, f.z))
        shade.append(0.72 + 0.28 * np.clip((y / high) * 1.6 + 0.2, 0, 1))
    p = np.array(rows)
    p[:, -1] = p[:, 0]
    k.tint(k.sacking, tone, 0.12)
    c = stained(p, seed, k.sacking.brush * np.array(shade)[..., None], 0.20, dust)
    sheet(k.sacking, p, np.stack(np.broadcast_arrays(a[None] * (wide + high) / 4, -xs[:, None] * long / 2), -1) * WEAVE, c, loop=True)
    if tied:
        line(k, p[9] + (p[9] - p[9].mean(0)) * 0.12, 0.006)
    # The thread of its bottom seam.
    line(k, [e - f.x * 0.004 for e in p[0][: n // 2 + 1]], 0.0032, 3, vec(0.42, 0.34, 0.22))


# ------------------------------------------------------------------------------------------------- what is eaten
def cheese(k, f, r, high, kind, cut=None, n=18):
    """A round that ripens: `young` from yesterday, bound in `cloth`, or with `mould` on it. It has sunk a little to one side. `cut` is from
    where to where a piece has been taken out of it, in radians."""
    brush, spot = cell(kind)
    q = k.r
    c, s0, turn = q.uniform(0.80, 1.12) * brush * vec(1, q.uniform(0.94, 1.03), q.uniform(0.86, 1.04)), q.uniform(0, 1), q.uniform(0, 2 * pi)
    a = (0, 2 * pi) if cut is None else (cut[1], cut[0] + 2 * pi)
    n = n if cut is None else max(6, round(n * (a[1] - a[0]) / (2 * pi)))
    folds, s0 = n / 6, int(s0 * 6) / 6
    seed = int(q.integers(1 << 20))
    k.store.shift = np.zeros(2)
    sunk = high * q.uniform(0.0, 0.05)
    side = [(r * 0.97, 0.0), (r * 1.045, high * 0.24), (r * 1.02, high * 0.68), (r * 0.965, high * 0.92), (r * 0.90, high)]
    turned(k, k.store, f, side, n, c * np.array([0.60, 0.95, 1.0, 1.05, 1.06])[:, None], lambda u, t, run: spot(1 - 2 * np.abs((u * folds + s0) % 2 - 1), t * 1.4 - 0.7), rough=0.03, arc=a, seed=seed)
    flat = lambda u, t, run: spot(np.cos(turn + a[0] + (a[1] - a[0]) * u) * (1 - t) * 0.95, np.sin(turn + a[0] + (a[1] - a[0]) * u) * (1 - t) * 0.95)
    turned(k, k.store, f, [(r * 0.90, high), (0.0, high - sunk)], n, c * np.array([1.06, 0.94])[:, None], flat, rough=0.03, arc=a, seed=seed)
    if cut is not None:
        brush, spot = cell("cheese")
        for e, s in ((a[0], -1), (a[1], 1)):
            q_ = [(0.0, 0.0), (r * 0.97, 0.0), (r * 1.045, high * 0.24), (r * 0.965, high * 0.92), (r * 0.90, high), (0.0, high - sunk)]
            k.store.brush = brush * vec(0.84, 0.80, 0.72)
            k.store.face([f.at(x * cos(e), y, x * sin(e)) for x, y in q_], f.way(-sin(e) * s, 0, cos(e) * s), [spot(x / r * 1.9 - 0.95, y / high * 1.7 - 0.85) for x, y in q_])


def ham(k, p, long=0.62, r=0.145, turn=0.0, age=0.5, n=14, cloth=False):
    """A ham that hangs by its shank from `p`. Its cut side looks along Z: dark lean with a border of fat, and pepper or mould on it."""
    f = HOUSE.on(turn=turn)
    f.o = np.asarray(p, float)
    drop = 0.07
    line(k, [f.at(0, 0.01, 0), f.at(0.012, -drop * 0.6, 0), f.at(0.026, -drop, 0.0), f.at(0.0, -drop - 0.022, 0.032), f.at(-0.026, -drop - 0.006, 0), f.at(-0.006, -drop * 0.5, -0.012), f.at(0, 0.01, 0)], 0.005, 3)
    t = np.array([0.0, 0.05, 0.16, 0.28, 0.43, 0.60, 0.78, 0.91, 0.975, 1.0])
    s = np.array([0.15, 0.24, 0.20, 0.27, 0.52, 0.86, 1.0, 0.86, 0.50, 0.02])
    a = np.linspace(0, 2 * pi, n + 1)
    side, out = k.r.choice([-1, 1]), k.r.uniform(0.10, 0.24)
    bend = side * (0.055 * np.sin(t * pi) - 0.045 * t) + 0.02 * np.exp(-((t - 0.30) / 0.06) ** 2) * side
    seed = int(k.r.integers(1 << 20))
    c, d = np.cos(a), np.sin(a)
    wob = 1 + side * out * c[None] * np.clip((t[:, None] - 0.35) * 3, 0, 1) + 0.09 * noise(np.stack([np.tile(c, len(t)) * 1.5, np.repeat(t, n + 1) * 4, np.tile(d, len(t)) * 1.5], 1), seed).reshape(len(t), -1)
    x, z = s[:, None] * r * c * wob, s[:, None] * r * np.where(d > 0, np.minimum(0.36, d * 1.1), d * 0.80) * wob
    p = f.o + (x + bend[:, None])[..., None] * f.x - (drop + 0.03 + t[:, None] * long + 0 * x)[..., None] * f.y + z[..., None] * f.z
    p[:, -1] = p[:, 0]
    q = p.reshape(-1, 3)
    if cloth:
        k.tint(k.sacking, MEALY * vec(0.95, 0.9, 0.8), 0.08)
        grease = np.clip(noise(q * 7, seed).reshape(p.shape[:2]) * 1.5 - 0.1, 0, 0.8)[..., None]
        sheet(k.sacking, p, np.stack(np.broadcast_arrays(a * r, -t[:, None] * long), -1) * 2.2, k.sacking.brush * (1 - grease) + grease * vec(0.30, 0.19, 0.09), loop=True)
        for y in (3, 5, 7):
            line(k, p[y] + (p[y] - p[y].mean(0)) * 0.03, 0.004, 3)
        for e in (0, n // 2):
            line(k, [p[y, e] + (p[y, e] - p[y].mean(0)) * 0.05 for y in range(1, 8)], 0.004, 3)
        return
    # Before, the side where it was cut from the pig, which is flat and painted, and behind, the skin.
    k.store.shift = np.zeros(2)
    half = n // 2 + 1
    brush, spot = cell("ham")
    smoke = (1.05 - 0.55 * age) * (1 + 0.16 * noise(q * 6, seed + 2).reshape(p.shape[:2]))[..., None] * vec(1, 1 - 0.08 * age, 1 - 0.14 * age)
    sheet(k.store, p[:, :half], spot(np.clip(c[None, :half] * (0.25 + 0.75 * s[:, None]) * 1.02, -1, 1), 1 - 2 * t[:, None]), (brush * smoke)[:, :half], out=f.z)
    brush, spot = cell("meat", vec(0.172, 0.100, 0.054))
    sheet(k.store, p[:, half - 1:], spot(2 * np.abs(((a / pi * 1.5) % 2) - 1) - 1, 1 - 2 * t[:, None])[:, half - 1:], (brush * smoke)[:, half - 1:], out=-f.z)


def meat(k, p, a, t, col):
    """Smoked or salted, with the colour that is given for each place."""
    brush, spot = cell("meat", vec(1, 1, 1))
    k.store.shift = np.zeros(2)
    sheet(k.store, p, spot(1 - 2 * np.abs((a / pi * 1.0) % 2 - 1), 1 - 2 * t), col * brush, loop=True)


def flitch(k, p, turn=0.0, long=0.80, wide=0.32, thick=0.062):
    """A side of bacon on two cords: skin behind, and in front fat and lean in bands along it. Nobody cut it square."""
    f = HOUSE.on(turn=turn)
    f.o = np.asarray(p, float)
    r, flip = k.r, k.r.choice([-1, 1])
    seed = int(r.integers(1 << 20))
    t = np.array([0.0, 0.006, 0.03, 0.14, 0.28, 0.42, 0.57, 0.72, 0.86, 0.97, 0.994, 1.0])[:, None]
    s = np.array([-1.0, -0.985, -0.92, -0.5, 0.0, 0.5, 0.92, 0.985, 1.0])[None]
    left, right = (1 + 0.16 * noise(np.stack([t[:, 0] * 6, 0 * t[:, 0] + e, 0 * t[:, 0]], 1), seed)[:, None] for e in (0.0, 5.0))
    x = s * wide / 2 * np.where(s < 0, left, right) * (0.80 + 0.24 * np.sin(0.35 + t * 2.3))
    y = -0.06 - t * long * (1 + 0.05 * s * flip) + 0.03 * np.abs(s) ** 2 * (1 - 2 * t)
    curl = 0.022 * s**2 + 0.020 * np.sin(t * 4 + 1) + 0.014 * s * np.sin(t * 5)
    edge = np.interp(np.abs(s), [0, 0.92, 0.985, 1], [1, 0.93, 0.70, 0]) * np.interp(np.abs(2 * t - 1), [0, 0.94, 0.988, 1], [1, 0.95, 0.72, 0])
    k.store.shift = np.zeros(2)
    (a, b), whole = BANDS["cells"], pictures.even("store")
    for side in (1, -1):
        z = curl + side * thick / 2 * edge * (1 + 0.18 * noise(np.stack([x * 14, y * 9, 0 * x], -1).reshape(-1, 3), seed + 1).reshape(x.shape))
        q = f.o + x[..., None] * f.x + y[..., None] * f.y + z[..., None] * f.z
        if side > 0:
            # Its picture is as long as two of the others.
            uv = np.stack([(7 + 0.96 * (2 * t - 1) * flip + 0 * s) / 8, (a + (0.5 - 0.48 * (s + 0 * t)) * (b - a)) / HIGH], -1)
            sheet(k.store, q, uv, whole * r.uniform(0.74, 0.92) * (0.66 + 0.34 * edge)[..., None], out=f.z)
        else:
            brush, spot = cell("meat", vec(0.150, 0.092, 0.055))
            rim = np.maximum(np.abs(s), np.abs(2 * t - 1))[..., None]
            c = (0.85 + 0.3 * noise((q * 7).reshape(-1, 3), seed + 2).reshape(x.shape))[..., None] * brush
            sheet(k.store, q, spot(0.96 * s * flip + 0 * t, 0.96 * (1 - 2 * t) + 0 * s), np.where(rim > 0.95, c * vec(1.9, 1.9, 1.8), c), out=-f.z)
    for e in (-0.6, 0.6):
        line(k, [f.at(e * wide * 0.25, 0.0, 0.0), f.at(e * wide * 0.36, -0.10, 0.045), f.at(e * wide * 0.36, -0.10, -0.03), f.at(e * wide * 0.25, 0.0, 0.0)], 0.0045, 3)


def cod(k, f, long=0.62, wide=0.11, curl=0.06):
    """A cod without its head, gutted and dried whole on a rack by the sea until it was as hard as a log. X runs from its neck to its tail."""
    r, m = k.r, k.store
    t = np.array([0.055, 0.0, 0.06, 0.20, 0.38, 0.56, 0.73, 0.86, 0.93, 1.0])
    high = np.array([0.30, 0.74, 0.92, 1.0, 0.86, 0.60, 0.34, 0.16, 0.30, 0.74]) * wide * 0.64
    deep = np.array([0.22, 0.46, 0.50, 0.44, 0.36, 0.28, 0.20, 0.12, 0.04, 0.015]) * wide * 0.62
    n, ph, seed = 9, r.uniform(0, 6, 3), int(r.integers(1 << 20))
    a = np.linspace(0, 2 * pi, n + 1)
    # Its belly is open as far as the knife went, and the flaps have drawn apart. It dried twisted.
    gape = np.clip(1.25 - t / 0.42, 0, 1)[:, None]
    near = np.exp(-(np.minimum(a, 2 * pi - a) / 0.35) ** 2)[None]
    lips = np.exp(-((np.minimum(a, 2 * pi - a) - 0.85) / 0.35) ** 2)[None]
    wob = 1 + 0.16 * noise(np.stack(np.broadcast_arrays(np.cos(a)[None] * 1.4, t[:, None] * 5, np.sin(a)[None] * 1.4), -1).reshape(-1, 3), seed).reshape(len(t), -1)
    s = wob * (1 - 0.80 * near * gape) * (1 + 0.20 * lips * gape)
    y, z = -np.cos(a)[None] * high[:, None] * s, np.sin(a)[None] * deep[:, None] * s * (1 + 0.5 * lips * gape)
    turn = (0.42 * np.sin(t * 1.9 + ph[0]) + 0.12 * np.sin(t * 5 + ph[1]))[:, None]
    y, z = y * np.cos(turn) - z * np.sin(turn), y * np.sin(turn) + z * np.cos(turn)
    y = y + (0.030 * np.sin(t * 3.0 + ph[1]) * (1 - t))[:, None]
    z = z + (0.022 * np.sin(t * 4.0 + ph[2]) * (1 - t))[:, None]
    x = (t[:, None] + 0.03 * np.sin(a * 2 + ph[2])[None] * (t < 0.03)[:, None]) * long
    q = f.o + x[..., None] * f.x + y[..., None] * f.y + z[..., None] * f.z
    q[:, -1] = q[:, 0]
    m.shift = np.zeros(2)
    tone = ink("fish") * r.uniform(0.80, 1.35) * vec(1, r.uniform(0.91, 1.0), r.uniform(0.74, 1.0))
    shade = (1 - 0.72 * near * gape) * np.array([0.12, 0.62, 0.95, 1, 1, 1, 0.95, 0.9, 0.8, 0.7])[:, None] * (1 - 0.18 * np.clip(-noise(q.reshape(-1, 3) * 14, 5).reshape(s.shape), 0, 1))
    u = 0.506 + np.interp(t, [0, 0.93, 1.0], [0.0, 0.44, 0.488])
    sheet(m, q, strip("fish", u[:, None] + 0 * a, 0.02 + 0.96 * a[None] / (2 * pi) + 0 * u[:, None]), tone * shade[..., None], loop=True)
    # What is left of the fins on its back and under it.
    for t0, t1, s_, out in ((0.16, 0.34, 1, 0.034), (0.40, 0.58, 1, 0.030), (0.62, 0.78, 1, 0.022), (0.50, 0.68, -1, 0.028)):
        i0 = [np.interp(e, t[1:], np.arange(1, len(t))) for e in (t0, t1)]
        row = [q[int(e)] * (1 - e % 1) + q[min(int(e) + 1, len(t) - 1)] * (e % 1) for e in i0]
        j = n // 2 if s_ > 0 else 0
        p0, p1 = ((e[j] + e[j + 1]) / 2 if s_ > 0 else e[0] for e in row)
        way = unit(p0 - row[0][:-1].mean(0))
        k.clay.brush = vec(0.20, 0.150, 0.085) * r.uniform(0.7, 1.1)
        k.clay.face([p0 - way * 0.004, p1 - way * 0.004, p1 + way * out * 0.3 + f.x * 0.012, (p0 + p1) / 2 + way * out, p0 + way * out * 0.7], f.z, [(0, 0)] * 5)


def onion(k, g, s, tone, tip=1.16):
    k.store.shift = vec(k.r.uniform(), 0)
    turned(k, k.store, g, [(0.004, -0.92 * s), (0.72 * s, -0.58 * s), (0.99 * s, 0.0), (0.72 * s, 0.58 * s), (0.10 * s, tip * s)], 7, ink("onion", tone), lambda u, t, run: strip("onion", 0.28 * u, 0.98 - 0.96 * t))


def onions(k, p, count=15, tone=vec(0.50, 0.22, 0.07), size=0.040):
    """Onions tied to a cord by their own dry tops, the largest at the foot."""
    r = k.r
    f = HOUSE.on(turn=r.uniform(0, 360))
    f.o = np.asarray(p, float)
    y = top = -0.10
    for j in range(count):
        a = j * 2.4 + r.uniform(-0.3, 0.3)
        s = size * (0.78 + 0.42 * j / count) * r.uniform(0.85, 1.12)
        y -= 0.59 * s
        g = f.on(s * 0.95 * cos(a), y, s * 0.95 * sin(a), turn=r.uniform(0, 360), pitch=r.uniform(-35, 35), roll=r.uniform(-35, 35))
        onion(k, g, s, tone * r.uniform(0.7, 1.2) * vec(1, r.uniform(0.85, 1.1), 1))
    k.store.shift = np.zeros(2)
    tube(k, k.store, [f.at(0, 0, 0), f.at(0.006, top, 0), f.at(-0.005, (y + top) / 2, 0.004), f.at(0, y, 0)], [0.007, 0.017, 0.015, 0.010], ink("rope", vec(0.40, 0.29, 0.14)), 5, lambda u, run: strip("rope", run * 0.9, u))


def herbs(k, p, tone=vec(0.16, 0.17, 0.075), long=0.38, n=20):
    """A bundle hung head down to dry. Thin stalks with leaves that have rolled up."""
    r, m = k.r, k.straw
    f = HOUSE.on(turn=r.uniform(0, 360))
    f.o = np.asarray(p, float)
    line(k, [f.at(0, 0, 0), f.at(0, -0.05, 0)], 0.003, 3)
    for j in range(n):
        a, out = r.uniform(0, 2 * pi), r.uniform(0.2, 1.0)
        end = vec(0.085 * out * cos(a), -long * r.uniform(0.75, 1.05), 0.085 * out * sin(a))
        m.brush = tone * r.uniform(0.6, 1.3)
        side, foot = vec(-sin(a), 0, cos(a)) * 0.0022, vec(0, -0.05, 0)
        m.face([f.at(*(foot - side)), f.at(*(foot + side)), f.at(*end)], f.way(cos(a), 0, sin(a)), [(0, 0)] * 3)
        for q in range(4):
            t = 0.45 + 0.15 * q + r.uniform(-0.03, 0.03)
            c = end * t + foot * (1 - t)
            d = vec(cos(a + q * 2.2), -0.9, sin(a + q * 2.2)) * r.uniform(0.022, 0.045)
            w = unit(np.cross(d, vec(0.3, 1, 0.2))) * r.uniform(0.006, 0.011)
            m.brush = tone * r.uniform(0.55, 1.5)
            m.face([f.at(*e) for e in (c, c + d * 0.5 + w, c + d, c + d * 0.5 - w)], f.way(cos(a), 0.1, sin(a)), [(0, 0)] * 4)
    line(k, hoopline(f.on(0, -0.055, 0), 0.012, n=6), 0.003, 3)


ROOTS = dict(
    carrot=([(0.002, 0.0), (0.008, 0.05), (0.014, 0.11), (0.018, 0.155), (0.015, 0.172), (0.006, 0.176)], (vec(0.40, 0.285, 0.125), vec(0.150, 0.060, 0.070), vec(0.43, 0.355, 0.215))),
    parsnip=([(0.002, 0.0), (0.009, 0.06), (0.018, 0.13), (0.028, 0.19), (0.026, 0.215), (0.012, 0.208)], (vec(0.45, 0.375, 0.250), vec(0.40, 0.325, 0.205))),
    turnip=([(0.002, -0.05), (0.009, -0.015), (0.036, 0.006), (0.055, 0.035), (0.050, 0.062), (0.030, 0.080), (0.010, 0.084)], (vec(0.50, 0.43, 0.32), vec(0.44, 0.38, 0.28))),
    beet=([(0.002, -0.05), (0.010, -0.015), (0.034, 0.008), (0.043, 0.038), (0.034, 0.066), (0.014, 0.076)], (vec(0.120, 0.046, 0.044), vec(0.150, 0.062, 0.052))))


def rootlet(k, f, kind, size=1.0):
    """A root whose Y runs from its tip to its crown."""
    r = k.r
    form, tones = ROOTS[kind]
    c = np.broadcast_to(tones[int(r.integers(len(tones)))] * r.uniform(0.75, 1.1), (len(form), 3)).copy()
    s = size * r.uniform(0.74, 1.30)
    line_ = [(a * s, b * s) for a, b in form]
    k.store.shift = vec(r.uniform(), 0)
    if kind == "turnip":
        c[4], c[5:] = c[2] * 0.75 + vec(0.24, 0.155, 0.145) * 0.25, vec(0.24, 0.155, 0.140) * r.uniform(0.8, 1.3)
        turned(k, k.store, f, line_, 11, c * ink("root", vec(1, 1, 1)) * np.array([0.3, 0.36, 0.55, 0.85, 0.95, 0.85, 0.45])[:, None] * 0.9, lambda u, t, run: strip("root", run * 1.1 + u * 0.05, 0.05 + 1.7 * u), rough=0.06)
    else:
        turned(k, k.store, f, line_, 6, c * ink("root", vec(1, 1, 1)) * (0.72 + 0.28 * np.linspace(0, 1, len(form)))[:, None], lambda u, t, run: strip("root", run * 0.9, 0.1 + 0.8 * u), rough=0.018)
    top = form[-1][1] * s
    for j in range(2):
        # What is left of its green.
        a = pi * j + 0.4
        k.straw.brush = vec(0.24, 0.23, 0.08) * r.uniform(0.6, 1.2)
        b, e = f.at(0.005 * cos(a), top - 0.004, 0.005 * sin(a)), f.at(0.016 * cos(a), top + r.uniform(0.010, 0.035), 0.016 * sin(a))
        w = f.way(-sin(a), 0, cos(a)) * 0.004
        k.straw.face([b - w, b + w, e + w * 0.5, e - w * 0.5], f.way(cos(a), 0.2, sin(a)), [(0, 0)] * 4)


def cabbage(k, f, r=0.10):
    """A head with its outer leaves on."""
    q = k.r
    brush, spot = cell("cabbage", vec(0.190, 0.205, 0.105))
    old, _ = cell("leaf", vec(0.27, 0.235, 0.105))
    _, wilted = cell("leaf")
    c0 = brush * q.uniform(0.75, 1.05)
    k.store.shift = np.zeros(2)
    turned(k, k.store, f, [(0.03, 0.01), (r * 0.72, r * 0.16), (r * 0.96, r * 0.70), (r * 0.86, r * 1.25), (r * 0.5, r * 1.62), (0.0, r * 1.74)], 12, c0 * vec(1.15, 1.12, 1.1), lambda u, t, run: spot(1 - 2 * np.abs((u * 4) % 2 - 1), t * 1.8 - 0.9), rough=0.05)
    s, t = np.linspace(-1, 1, 5)[None], np.linspace(0, 1, 4)[:, None]
    for j in range(5):
        g = f.on(0, 0, 0, turn=np.degrees(j * 2.39 + q.uniform(-0.2, 0.2)))
        high, out = r * (q.uniform(1.3, 1.75) if j < 3 else q.uniform(0.5, 1.0)), q.uniform(1.04, 1.22) if j < 3 else q.uniform(1.25, 1.5)
        ang = s * 0.95 * np.sin((0.25 + 0.75 * t) * pi * 0.62)
        rad = r * out * (0.35 + 0.72 * np.sin(np.clip(t * 1.05, 0, 1) * pi * 0.72)) + 0.010 * np.cos(s * 9 + j) * t + 0.05 * t**4 * (j % 2)
        x, z, y = rad * np.sin(ang), rad * np.cos(ang), high * (t * (1 - 0.14 * s**2 * t))
        p = g.o + x[..., None] * g.x + y[..., None] * g.y + z[..., None] * g.z
        gone = j > 2
        uv, col = (wilted if gone else spot)(s * 0.95 + 0 * t, t * 1.9 - 0.95 + 0 * s), (old if gone else c0) * q.uniform(0.75, 1.05)
        sheet(k.store, p, uv, col, out=g.z)
        sheet(k.store, p - g.z * 0.004, uv, col * 0.7, out=-g.z)


def apple(k, f, s=0.030, tone=vec(0.30, 0.19, 0.07)):
    """Small and russet, redder on the side that had the sun."""
    q = k.r
    n, form = 8, np.array([(0.25, 0.06), (0.86, 0.42), (1.0, 1.0), (0.62, 1.60), (0.02, 1.48)]) * s
    a = np.linspace(0, 2 * pi, n + 1)[None]
    sun = np.clip(0.5 + 0.7 * np.cos(a - q.uniform(0, 6)), 0, 1)[..., None]
    c = ink("root", vec(1, 1, 1)) * (np.asarray(tone) * (1 - 0.7 * sun) + vec(0.27, 0.075, 0.040) * 0.7 * sun) * q.uniform(0.75, 1.2)
    c = np.broadcast_to(c, (len(form), n + 1, 3)) * np.array([0.7, 0.9, 1, 0.9, 0.4])[:, None, None]
    k.store.shift = vec(q.uniform(), 0)
    turned(k, k.store, f, form, n, c, lambda u, t, run: strip("root", 0.05 * t, 0.1 + 0.8 * u), rough=0.06)
    b = f.at(0, form[-1][1], 0)
    k.clay.brush = SOOTY * 1.4
    w = f.x * 0.0011
    k.clay.face([b - w, b + w, b + f.y * 0.018 + f.z * 0.004 + w, b + f.y * 0.018 + f.z * 0.004 - w], f.z, [(0, 0)] * 4)


# ------------------------------------------------------------------------------------------------- pots, baskets, cloth
POTS = dict(
    jar=[(0.68, 0.0), (0.92, 0.25), (1.0, 0.50), (0.94, 0.71), (0.66, 0.91), (0.74, 0.97), (0.74, 1.0)],
    tall=[(0.76, 0.0), (0.92, 0.22), (0.98, 0.50), (0.94, 0.75), (0.72, 0.93), (0.80, 0.97), (0.80, 1.0)],
    squat=[(0.72, 0.0), (0.97, 0.30), (1.0, 0.52), (0.93, 0.75), (0.80, 0.93), (0.89, 0.97), (0.89, 1.0)],
    pan=[(0.62, 0.0), (0.68, 0.06), (0.82, 0.45), (0.95, 0.85), (1.02, 0.94), (1.03, 1.0)])


def crock(k, f, r=0.12, high=0.28, kind="jar", cover="cloth", glaze=None, raw=None, n=13):
    """A pot of one of the four kinds in the picture: green over buff, brown over red, honey all over, or only smoked. What is painted goes
    half of the way round it and back again. Something may be tied over its mouth."""
    q = k.r
    which = int(q.choice([0, 1, 1, 2, 3, 3])) if glaze is None else glaze
    form = [(a * r, b * high) for a, b in POTS[kind]]
    lip = form[-1][0]
    form = np.array(form + [(lip * 0.90, high), (lip * 0.84, high * 0.80)])
    u = np.linspace(0, 1, n + 1)
    a, s0, way = 2 * pi * u, q.uniform(), q.choice([-1, 1])
    hs = np.concatenate([form[:-2, 1] / high, [0.995, 0.92]])[:, None]
    fold = np.abs((u * 2 + s0) % 2 - 1)[None]
    seed = int(q.integers(1 << 20))
    c = ink("glaze") * q.uniform(0.82, 1.12) * vec(1, q.uniform(0.94, 1.04), q.uniform(0.9, 1.08)) * (0.72 + 0.28 * np.clip(hs * 9, 0, 1) + 0 * fold)[..., None]
    c[-2:] *= np.array([0.9, 0.35])[:, None, None]
    lean = 1 + 0.018 * np.cos(2 * a + q.uniform(0, 6))[None] + 0.010 * noise(np.stack(np.broadcast_arrays(np.cos(a)[None] * 1.5, hs * 2.5, np.sin(a)[None] * 1.5), -1).reshape(-1, 3), seed).reshape(len(form), -1)
    rr = form[:, :1] * lean
    p = f.o + (rr * np.cos(a))[..., None] * f.x + (form[:, 1:] + 0.006 * r / 0.1 * np.sin(a + 1) * hs)[..., None] * f.y + (rr * np.sin(a))[..., None] * f.z
    p[:, -1] = p[:, 0]
    (y0, y1), k.store.shift = BANDS["glaze"], np.zeros(2)
    uv = np.stack(np.broadcast_arrays((which + 0.02 + 0.96 * (fold if way > 0 else 1 - fold)) / 4, (y0 + 2 + (y1 - y0 - 4) * (1 - hs)) / HIGH), -1)
    sheet(k.store, p, uv, c, loop=True, known=True)
    k.clay.brush = SOOTY * 0.4
    k.clay.face([f.at(lip * 0.85 * cos(e), high * 0.80, lip * 0.85 * sin(e)) for e in round_about(8)], f.y, [(0, 0)] * 8)
    g = f.on(0, high, 0, turn=q.uniform(0, 360))
    if cover in ("cloth", "hide"):
        cap(k, g, lip, MEALY * q.uniform(0.7, 1.1), cover == "hide")
    elif cover == "lid":
        lid(k, g, lip * 1.08)
    elif cover == "stone":
        lid(k, g.on(0, -0.02, 0), lip * 0.86)
        pebble(k, g.on(0.01, 0.0, 0.0), lip * 0.55)
    return which


@made_of(ELM, ASH)
def bowl(k, f, r, high, base, full=None):
    """Turned from a piece of elm, or thrown."""
    k.tint(k.clay, base, 0.1)
    turned(k, k.clay, f, [(r * 0.45, 0), (r * 0.72, high * 0.25), (r * 0.94, high * 0.68), (r, high), (r * 0.94, high), (r * 0.6, high * 0.35), (0, high * 0.25)], 20, k.clay.brush * np.array([0.7, 0.85, 1, 1.1, 1.05, 0.85, 0.75])[:, None])
    if full is not None:
        turned(k, k.clay, f, [(r * 0.88, high * 0.74), (0, high * 0.75)], 16, full)


def mug(k, f, r, high, base):
    """Staves, hooped, as a small cask."""
    k.tint(k.clay, base, 0.1)
    turned(k, k.clay, f, [(r, 0), (r * 1.02, high * 0.12), (r * 0.94, high * 0.5), (r * 0.88, high), (r * 0.78, high), (r * 0.78, high * 0.3), (0, high * 0.3)], 12, k.clay.brush * np.array([0.7, 1, 1, 1.15, 0.9, 0.5, 0.4])[:, None])


def jug(k, f, r, high, glaze=None):
    """A jug of the house: thrown, pinched at its foot, and glazed as far as the potter held it."""
    which = crock(k, f, r, high, k.r.choice(["jar", "jar", "tall"]), "none", glaze)
    pts = [f.at(r * (0.74 + 0.54 * cos(a)), high * (0.66 + 0.25 * sin(a)), 0) for a in np.linspace(-pi / 2, pi / 2, 6)]
    (y0, y1), k.store.shift = BANDS["glaze"], np.zeros(2)
    tube(k, k.store, pts, [0.015, 0.012, 0.012, 0.012, 0.012, 0.015], ink("glaze") * 0.95, 5, lambda u, run: np.stack(np.broadcast_arrays((which + 0.4 + 0.1 * np.cos(2 * pi * u)) / 4, (y0 + (y1 - y0) * (0.45 - 1.2 * run)) / HIGH), -1), flat=0.65, ends=False)


def cap(k, f, r, tone=MEALY, hide=False, n=16):
    """Cloth or bladder over a mouth, tied under the lip, with its edge sticking out in pleats."""
    a = np.linspace(0, 2 * pi, n + 1)
    ph = k.r.uniform(0, 6)
    pleat = 0.8 * np.cos(np.arange(n + 1) * 2 * pi / 3 + ph)
    rows = [(0.0, 0.006, 0), (0.98, 0.006, 0), (1.05, -0.008, 0.01), (1.00, -0.030, 0.015), (1.20, -0.056, 0.09)]
    s, y, w = (np.array(e)[:, None] for e in zip(*rows))
    x, z = r * (s + w * pleat) * np.cos(a), r * (s + w * pleat) * np.sin(a)
    p = f.o + x[..., None] * f.x + (y + 0.006 * np.cos(3 * a + ph) * (s > 1.08))[..., None] * f.y + z[..., None] * f.z
    p[:, -1] = p[:, 0]
    shade = np.array([0.95, 1.05, 0.95, 0.55, 1.0])[:, None] * (1 - 0.3 * np.clip(noise((p * 9).reshape(-1, 3), 77).reshape(p.shape[:2]), 0, 1))
    if hide:
        k.store.shift = np.zeros(2)
        sheet(k.store, p, strip("hide", x * 0.6, 0.5 + z * 4), ink("hide", vec(0.33, 0.215, 0.11) * k.r.uniform(0.7, 1.1)) * shade[..., None], out=f.y, loop=True)
    else:
        k.tint(k.sacking, tone, 0.1)
        sheet(k.sacking, p, np.stack([x, z], -1) * 2.4, k.sacking.brush * shade[..., None], out=f.y, loop=True)
    line(k, hoopline(f.on(0, -0.030, 0), 1.05 * r, n=12), 0.0035, 3)


@made_of(PINE, GREY)
def lid(k, f, r, tone=DRY):
    """Two boards on a mouth, with a batten across for a handle."""
    for s in (-1, 1):
        q = [(r * cos(e), s * (0.002 + r * sin(e))) for e in np.linspace(0, pi, 7)]
        k.tint(k.oak, on_oak(tone), 0.2)
        k.oak.face([f.at(x, 0.018, z) for x, z in q], f.y, [(z, -x) for x, z in q])
        for (x0, z0), (x1, z1) in zip(q, q[1:]):
            k.oak.face([f.at(x0, 0.0, z0), f.at(x1, 0.0, z1), f.at(x1, 0.018, z1), f.at(x0, 0.018, z0)], f.way(x0 + x1, 0, z0 + z1), [(0, 0), (0.05, 0), (0.05, 0.02), (0, 0.02)])
    spar(k, f.at(0, 0.030, -r * 0.72), f.at(0, 0.030, r * 0.72), 0.035, 0.024, tone * 0.8, chip=0.005)


def pebble(k, f, r):
    """A stone from the river that holds something down."""
    q = k.r
    k.stone.shift = q.uniform(0, 1, 2)
    turned(k, k.stone, f, [(r * 0.55, 0.0), (r * 0.95, r * 0.22), (r, r * 0.5), (r * 0.75, r * 0.88), (r * 0.3, r * 1.05), (0.0, r * 1.07)], 10, on_stone(TONES[int(q.integers(len(TONES)))] * q.uniform(0.8, 1.2)), rough=0.16, oval=0.8)


def basket(k, f, r, high, full=None, handles=True, tone=None, n=14, flare=0.80):
    """Willow. The band goes once round it and once up. `full` draws what is in it from a frame near its rim and a radius."""
    k.store.shift = vec(k.r.uniform(), 0)
    c = ink("wicker", vec(0.215, 0.145, 0.078) if tone is None else tone) * k.r.uniform(0.85, 1.15)
    seed = int(k.r.integers(1 << 20))
    turned(k, k.store, f, [(r * flare, 0.0), (r * (flare + 0.13), high * 0.45), (r, high)], n, c * np.array([0.7, 1.0, 1.0])[:, None], lambda u, t, run: strip("wicker", u, 1 - t), rough=0.03, seed=seed)
    turned(k, k.store, f, [(r * 0.95, high), (r * (flare - 0.02), high * 0.3), (0, high * 0.22)], n, c * np.array([0.75, 0.5, 0.4])[:, None], lambda u, t, run: strip("wicker", u, t), rough=0.03, seed=seed)
    line(k, [f.at(r * 0.99 * cos(t), high + 0.006 + 0.004 * sin(6 * t), r * 0.99 * sin(t)) for t in np.linspace(0, 2 * pi, n + 1)], min(0.014, r * 0.085), 3, vec(0.25, 0.155, 0.075))
    for s in (0, pi) if handles else ():
        line(k, [f.at(r * cos(s + t), high + 0.075 * sin((t + 0.35) / 0.7 * pi), r * sin(s + t)) for t in np.linspace(-0.35, 0.35, 6)], 0.011, 3, vec(0.25, 0.155, 0.075))
    if full is not None:
        full(f.on(0, high * 0.62, 0), r * 0.90)


def coil(k, f, r, turns=5, thick=0.014, tone=None):
    """A line laid down in rings, not quite one on the other."""
    pts, n = [], 11
    for j in range(turns * n + 1):
        t = j / n
        a = 2 * pi * t
        rr = r * (1 + 0.05 * sin(4.6 * t) + 0.03 * sin(a * 2 + t)) - thick * 1.7 * (int(t) % 3)
        pts.append(f.at(rr * cos(a), thick + thick * 1.5 * (t / 3 + 0.25 * sin(a * 3 + t)), rr * sin(a)))
    line(k, pts, thick, 4, tone, True)


def hung(k, w, x, y, r=0.17, turns=6, thick=0.012, tone=None, out=0.06):
    """A coil on a peg, drawn long by its own weight, with a few turns round its middle."""
    pts, n = [], 10
    for j in range(turns * n + 1):
        t = j / n
        a = 2 * pi * t
        s = 1 + 0.07 * sin(2.7 * t) + 0.04 * sin(1.1 * t + 2)
        pts.append(w.at(x + r * 0.62 * s * sin(a) + 0.012 * sin(5 * t), y - r * 0.96 * s * (1 - cos(a)), out + thick * (t - turns / 2) + 0.01 * sin(a * 2)))
    line(k, pts, thick, 4, tone, True)
    for j in range(3):
        g = w.on(x, y - 0.07 - 0.022 * j, out)
        line(k, [g.at((0.040 + r * 0.16) * cos(t), 0.006 * sin(t), (0.030 + thick * turns * 0.55) * sin(t)) for t in np.linspace(0, 2 * pi, 9)], thick * 0.9, 4, tone)


@made_of(PINE, ASH)
def tally(k, p, tone=PALE, long=0.11):
    """A split stick with notches on a cord: whose it is and how much is owed on it."""
    f = HOUSE.on(turn=k.r.uniform(0, 360), roll=k.r.uniform(-12, 12))
    f.o = np.asarray(p, float)
    line(k, [f.at(0, 0, 0), f.at(0.004, -0.05, 0.002), f.at(0, -0.10, 0)], 0.0022, 3)
    k.plain(k.oak, f, (-0.010, 0.010), (-0.10 - long, -0.09), (-0.004, 0.004), on_oak(tone), spread=0.12)
    k.clay.brush = SOOTY * 0.6
    for j in range(int(k.r.integers(3, 8))):
        y = -0.112 - j * 0.011
        for z in (0.0046, -0.0046):
            k.clay.face([f.at(a, b, z) for a, b in ((0.002, y), (0.0101, y - 0.002), (0.0101, y + 0.002))], f.z * np.sign(z), [(0, 0)] * 3)


# ------------------------------------------------------------------------------------------------- over the head and under the foot
def litter(k, u, v, spread, count, tone=vec(0.32, 0.245, 0.125), long=(0.015, 0.13)):
    """Straw and chaff that came in with the casks, broken by feet. It is swept aside, and so it lies by walls and under things."""
    r = k.r
    for _ in range(round(count * 0.26)):
        a, d = r.uniform(0, 2 * pi), r.normal(0, 1, 2) * spread
        half = r.uniform(0.003, 0.009) if r.random() < 0.45 else r.uniform(*long) * r.uniform(0.3, 1.0) / 2
        p = vec(min(max(u + d[0], 11.20), 19.48), 0.002 + r.uniform(0, 0.006), min(max(v + d[1], 0.52), 10.84))
        if p[0] < 12.72 and p[2] > 3.03:
            continue
        e, s = vec(cos(a), 0, sin(a)) * half, vec(-sin(a), 0, cos(a)) * r.uniform(0.0009, 0.0022)
        k.straw.brush = tone * r.uniform(0.35, 1.25) * vec(1, r.uniform(0.9, 1.02), r.uniform(0.8, 1.2))
        k.straw.face([HOUSE.at(*q) for q in (p - e - s, p - e + s, p + e + s + UP * 0.004, p + e - s + UP * 0.004)], UP, [(0, 0)] * 4)


def strewn(k, u, v, spread, count, tone, size=(0.0016, 0.0032)):
    """Single grains, where a heap thins out."""
    r = k.r
    for _ in range(count):
        d, a = r.normal(0, 1, 2) * spread, r.uniform(0, 2 * pi)
        h, e = HOUSE.on(u + d[0], 0.001, v + d[1], turn=np.degrees(a)), r.uniform(*size)
        k.straw.brush = np.asarray(tone) * r.uniform(0.5, 1.25)
        k.straw.face([h.at(-e, 0.0, -2 * e), h.at(e, e, -2 * e), h.at(e * 0.8, e * 1.2, 2 * e), h.at(-e * 0.8, 0.0, 2 * e)], UP, [(0, 0)] * 4)


def straw_bed(k, f, a, b, count, tone=vec(0.42, 0.32, 0.16)):
    """Loose straw in a box or a basket, in the frame of its middle."""
    r = k.r
    for _ in range(count):
        t, half = r.uniform(0, pi), r.uniform(0.05, 0.14) / 2
        half = min(half, a * 0.9, b * 0.9)
        d, s = vec(cos(t) * half, r.uniform(-0.01, 0.014), sin(t) * half), vec(-sin(t), 0, cos(t)) * r.uniform(0.0012, 0.0026)
        p = vec(r.uniform(-a + half, a - half), r.uniform(0, 0.016), r.uniform(-b + half, b - half))
        k.straw.brush = tone * r.uniform(0.5, 1.2)
        k.straw.face([f.at(*q) for q in (p - d - s, p - d + s, p + d + s, p + d - s)], f.y, [(0, 0)] * 4)


def spill(k, u, v, r, name, colour=None, n=18, high=0.016, seed=1):
    """A thin scatter on the floor. Its edge lies under the flags, so it ends where they rise."""
    f = place(u, 0.0, v, k.r.uniform(0, 360))
    t, a = np.linspace(0, 1, 6)[:, None], np.linspace(0, 2 * pi, n + 1)[None]
    w = 1 + 0.35 * noise(np.stack([np.cos(a) * 1.6, np.sin(a) * 1.6, 0 * a + seed], -1).reshape(-1, 3), seed).reshape(1, -1)
    w[:, -1] = w[:, 0]
    x, z = r * t * w * np.cos(a), r * 0.75 * t * w * np.sin(a)
    b = noise(np.stack([x * 11, z * 11, 0 * x], -1).reshape(-1, 3), seed + 3).reshape(x.shape)
    b[:, -1] = b[:, 0]
    y = high * (1 - t**1.5) * (0.75 + 0.6 * b) - 0.016 * t**3
    sheet(k.store, f.o + x[..., None] * f.x + y[..., None] * f.y + z[..., None] * f.z, grains(name, t, a, r, 5), ink(name, colour), out=UP)


def plank(k, a, b, wide, thick, tone, sag=0.0, parts=2, up=UP):
    """A board, that may have given way a little in the middle."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    n = parts + 1 if sag or parts > 2 else max(2, round(np.linalg.norm(b - a) / 0.5) + 1)
    board(k, [a + (b - a) * t - UP * sag * 4 * t * (1 - t) for t in np.linspace(0, 1, n)], wide, thick, tone, up, min(0.005, thick / 4))


def overhead(room):
    """Joists that are trees with two sides hewn, no two alike, boards on them, and a girder of ship's timber under them on two posts."""
    k, r, high = room.k, room.k.r, room.high
    for u0, u1, v0, v1 in room.floors:
        n = round((v1 - v0) / 0.62)
        for j in range(n):
            v = v0 + (v1 - v0) * (j + 0.5) / n + r.uniform(-0.05, 0.05)
            wide, deep, bow, c = r.uniform(0.12, 0.19), r.uniform(0.15, 0.185), r.uniform(-0.03, 0.03), r.uniform(0.75, 1.15)
            parts = max(2, round((u1 - u0) / 1.1))
            tree(k, [HOUSE.at(u0 - 0.02 + (u1 - u0 + 0.04) * t, high - deep / 2, v + bow * sin(t * pi)) for t in np.linspace(0, 1, parts + 1)], wide, deep, TIMBER * c, chip=r.uniform(0.012, 0.035), rough=0.007)
        cuts = np.concatenate([[0], np.cumsum(r.uniform(0.7, 1.3, round((u1 - u0) / 0.27)))])
        cuts = u0 + (u1 - u0) * cuts / cuts[-1]
        for a, b in zip(cuts, cuts[1:]):
            k.tint(k.oak, TIMBER * 1.45, 0.22)
            y = high + r.uniform(0, 0.006)
            k.oak.face([HOUSE.at(x, y, z) for x, z in ((a + 0.003, v0), (b - 0.003, v0), (b - 0.003, v1), (a + 0.003, v1))], -UP, [(a, -v0), (b, -v0), (b, -v1), (a, -v1)])
        k.tint(k.clay, SOOT, 0.0)
        k.clay.face([HOUSE.at(x, high + 0.02, z) for x, z in ((u0 - 0.05, v0 - 0.05), (u1 + 0.05, v0 - 0.05), (u1 + 0.05, v1 + 0.05), (u0 - 0.05, v1 + 0.05))], -UP, [(0, 0)] * 4)
    low = high - 0.17
    tree(k, [HOUSE.at(MID + 0.012 * sin(v), low - 0.14, v) for v in np.linspace(room.v0 - 0.02, room.v1 + 0.02, 11)], 0.27, 0.28, TIMBER * 0.95, chip=0.030, rough=0.010)
    k.solid(HOUSE, (MID - 0.14, MID + 0.14), (room.v0, room.v1), (low - 0.28, high))
    for j, v in enumerate(PROPS):
        f = place(MID, 0, v)
        k.block(f, (-0.21, 0.21), (-0.045, 0.15), (-0.20, 0.20), on_stone(vec(0.205, 0.180, 0.145)), 0.016)
        tree(k, [f.at(0.015 * t, 0.14 + (low - 0.41) * t, 0.01 * sin(t * 3)) for t in np.linspace(0, 1, 6)], 0.22, 0.21, TIMBER * (1.15 if j else 1.0), up=f.z, chip=0.030, rough=0.008)
        tree(k, [f.at(0, low - 0.335, z) for z in (-0.48, -0.2, 0.2, 0.48)], 0.22, 0.12, TIMBER * 0.95, chip=0.03, ends=True)
        for s in (-1, 1):
            # Knees that grew so.
            a, b = f.at(0, 1.86, s * 0.07), f.at(0, low - 0.38, s * 0.62)
            sag = unit(np.cross(np.cross(b - a, UP), b - a)) * 0.09
            tree(k, [a + (b - a) * t - sag * 4 * t * (1 - t) for t in np.linspace(-0.04, 1.04, 6)], 0.13, 0.13, TIMBER * 0.95, up=f.x, chip=0.022)
        k.solid(f, (-0.13, 0.13), (-0.13, 0.13), (0, 2.4))
        # It split once, and the smith put two bands round it.
        for y in (1.18, 1.31) if j == 0 else (0.92,):
            for turn, half in ((0, 0.110), (90, 0.105), (180, 0.110), (270, 0.105)):
                g = f.on(0.012, y, 0.01 * sin(y), turn=turn)
                out_ = (0.105 if turn % 180 == 0 else 0.110) + 0.005
                bar(k, k.store, [g.at(-half - 0.010, 0, out_), g.at(half + 0.010, 0, out_)], 0.007, 0.042, ink("iron"), lambda run, s: strip("iron", run + turn * 0.01, 0.2 + s * 6), chip=0.0, ends=False)
                for x in (-0.06, 0.055):
                    turned(k, k.clay, g.on(x, 0.004, out_ + 0.0035, pitch=90), [(0.009, 0.0), (0.006, 0.005), (0, 0.006)], 6, IRONED)


# ------------------------------------------------------------------------------------------------- drink
def stillage(k, f, long, high=0.24, deep=(0.18, 0.72)):
    """Two timbers on blocks. Casks lie across them. X is along, and Z goes in under the casks."""
    for z in deep:
        tree(k, [f.at(x, high - 0.07, z) for x in np.linspace(-long / 2, long / 2, 4)], 0.13, 0.14, TIMBER * 0.9, chip=0.02, ends=True)
    for x in np.linspace(-long / 2 + 0.25, long / 2 - 0.25, max(2, round(long / 1.3))):
        tree(k, [f.at(x, (high - 0.14) / 2, deep[0] - 0.10), f.at(x, (high - 0.14) / 2, deep[1] + 0.10)], 0.16, high - 0.14, TIMBER * 0.7, chip=0.02, ends=True)


@made_of(PINE)
def wedge(k, f, side, size=0.10):
    """A piece of wood driven in beside a cask."""
    k.tint(k.oak, on_oak(PALE * 0.9), 0.15)
    s, h = side * size, size * 0.62
    for z in (-0.03, 0.03):
        k.oak.face([f.at(a, b, z) for a, b in ((0, 0), (s, 0), (s, h))], f.z * z, [(0, 0), (s, 0), (s, -h)])
    k.oak.face([f.at(*q) for q in ((0, 0, -0.03), (0, 0, 0.03), (s, h, 0.03), (s, h, -0.03))], f.way(-side * 0.5, 1, 0), [(0, 0), (0.06, 0), (0.06, 0.1), (0, 0.1)])
    k.oak.face([f.at(*q) for q in ((s, 0, -0.03), (s, 0, 0.03), (s, h, 0.03), (s, h, -0.03))], f.x * side, [(0, 0), (0.06, 0), (0.06, 0.06), (0, 0.06)])


def cellar(room):
    """The casks: ale for the week along the front, and along the side what is paid for and what is not."""
    k, r = room.k, room.k.r
    # Three hogsheads with their heads to the room, and two barrels in the hollows between them.
    f = place(17.15, 0, 1.52, 180)
    stillage(k, f, 3.15, 0.27, (0.20, 0.78))
    tones = (vec(0.21, 0.135, 0.075), vec(0.165, 0.108, 0.064), vec(0.245, 0.165, 0.095))
    for j, (x, rr, long) in enumerate(((-1.03, 0.43, 1.00), (-0.02, 0.45, 1.02), (1.02, 0.42, 0.98))):
        y = 0.27 + rr * 0.945
        cask(k, f.on(x, y, 0.0, pitch=90), rr, long, "iron" if j == 1 else "wood", tones[j], 20 if j < 2 else 27, heads=tones[j] * 1.15)
        face = place(17.15 - x, y, 1.52 - 0.0345)
        if j == 2:
            bung(k, face.on(0, -rr * 0.58, 0))
        else:
            spigot(k, face.on(0, -rr * 0.60, 0))
            # What has run down from it.
            k.clay.brush = tones[j] * 0.35
            for e, wide, long in ((0.0, 0.020, 0.14), (-0.017, 0.007, 0.09), (0.021, 0.009, 0.11)):
                k.clay.face([face.at(e + s * wide * q, -rr * 0.60 - d, 0.0012) for s, q, d in ((-1, 0.6, 0.0), (1, 0.6, 0.0), (0.7, 1.0, long * 0.7), (0.2, 0.6, long), (-0.5, 0.8, long * 0.9))], face.z, [(0, 0)] * 5)
        strokes(k, face, -0.16, rr * 0.33, (11, 4, 7)[j])
        mark(k, face, 0.14, rr * 0.05, 0.05, ("ring", "foot", "cross")[j])
        for s in (-1, 1):
            for z in (0.20, 0.78):
                wedge(k, f.on(x + s * rr * 0.36, 0.27, z), s)
        # The peg that lets the air in.
        b = f.at(x, y + rr, long / 2)
        rod(k, b - UP * 0.02, b + UP * 0.035, 0.016, 0.019, PALE)
    k.solid(f, (-1.52, 1.50), (-0.02, 1.05), (0, 1.14))
    for x, rr, long, h, tone in ((-0.52, 0.31, 0.78, "wood", vec(0.25, 0.175, 0.105)), (0.50, 0.29, 0.74, "iron", vec(0.19, 0.125, 0.075))):
        y = 0.27 + 0.44 * 0.945 + np.sqrt((0.44 + rr) ** 2 - 0.510**2) - 0.004
        cask(k, f.on(x, y, 0.07, pitch=90), rr, long, h, tone, 17, heads=tone * 1.1)
        face = place(17.15 - x, y, 1.45 - 0.0345)
        strokes(k, face, -0.09, 0.02, 3 if h == "iron" else 8)
        bung(k, face.on(0.02, -rr * 0.56, 0), 0.015)
    k.solid(f, (-0.85, 0.82), (0.06, 0.90), (1.1, 1.75))
    # What drips is caught, and drunk.
    for x, rr, hoop in ((-1.03, 0.43, "wood"), (-0.02, 0.45, "iron")):
        tub(k, place(17.15 - x, 0, 1.69, r.uniform(0, 90)), 0.155, 0.17, 0.19, hoop, vec(0.155, 0.10, 0.06), 12, full=lambda g, s: turned(k, k.clay, g, [(s, 0), (0, 0.001)], 12, vec(0.050, 0.026, 0.010)), level=0.45)
    # Along the side, four of them with their heads to the room.
    f = place(18.62, 0, 3.22, 90)
    stillage(k, f, 2.72, 0.24, (0.16, 0.62))
    tones = (vec(0.20, 0.145, 0.095), vec(0.28, 0.185, 0.10), vec(0.17, 0.115, 0.07), vec(0.235, 0.165, 0.10))
    for j, (x, rr, hoop) in enumerate(((1.02, 0.325, "wood"), (0.34, 0.33, "iron"), (-0.35, 0.34, "wood"), (-1.03, 0.315, "wood"))):
        g = f.on(x, 0.24 + rr * 0.95, r.uniform(-0.02, 0.02), pitch=90)
        cask(k, g, rr, 0.84, hoop, tones[j], 17, heads=tones[j] * 1.1)
        face = place(0, 0, 0, -90)
        face.o = g.at(0, 0.0345, 0)
        strokes(k, face, -0.10, rr * 0.30, (6, 5, 13, 2)[j])
        if j % 2 == 0:
            mark(k, face, 0.11, -rr * 0.2, 0.045, ("cross", "", "foot")[j])
        bung(k, face.on(0, -rr * 0.58, 0))
        for s in (-1, 1):
            wedge(k, f.on(x + s * rr * 0.36, 0.24, 0.16), s, 0.09)
    k.solid(f, (-1.38, 1.38), (-0.03, 0.9), (0, 1.0))
    # A plank on top of them with what is small: kegs of vinegar and of verjuice, and crocks.
    plank(k, f.at(-1.0, 0.905, 0.42), f.at(1.1, 0.912, 0.42), 0.30, 0.035, PALE * 0.8)
    top = 0.926
    for x, rr, long, hoop in ((0.72, 0.135, 0.36, "iron"), (0.33, 0.15, 0.38, "wood")):
        cask(k, f.on(x, top + rr, 0.24, pitch=90), rr, long, hoop, vec(0.22, 0.145, 0.085), 12, rows=4)
        for s in (-1, 1):
            wedge(k, f.on(x + s * rr * 0.36, top, 0.34), s, 0.06)
    crock(k, f.on(-0.12, top, 0.43), 0.105, 0.27, "tall", "hide")
    crock(k, f.on(-0.40, top, 0.40), 0.085, 0.20, "jar", "cloth")
    # A mallet.
    g = f.on(-0.78, top, 0.42, turn=25)
    spar(k, g.at(-0.085, 0.055, 0), g.at(0.085, 0.055, 0), 0.10, 0.11, PALE * 0.9, chip=0.014)
    rod(k, g.at(0, 0.05, 0.04), g.at(0.02, 0.018, 0.34), 0.014, 0.017, PALE)
    k.solid(f, (-1.0, 1.1), (0.24, 0.66), (0.9, 1.3))
    # In the corner one stands on its end, with what the tapster needs.
    g = place(19.05, 0, 0.98, 20)
    cask(k, g, 0.33, 0.86, "wood", vec(0.19, 0.13, 0.08), 18, ends=(False, True))
    k.drum(g, 0.34, (0, 0.9))
    crock(k, g.on(-0.10, 0.827, -0.08), 0.09, 0.22, "jar", "none")
    for j in range(5):
        h = g.on(0.10 + 0.015 * j, 0.835, 0.08, turn=j * 70 + 10, pitch=86)
        rod(k, h.at(0, 0, 0), h.at(0, 0.10, 0), 0.006, 0.012, PALE, 6)


# ------------------------------------------------------------------------------------------------- cheese, and what stands on the shelves
def tools(room):
    """Over the barrels, on a board with pegs, what one needs who taps and sifts and carries."""
    k, r = room.k, room.k.r
    f = place(19.55, 0, 2.85, -90)  # X along the wall to the south, Z into the room.
    plank(k, f.at(-1.32, 1.90, 0.045), f.at(1.20, 1.885, 0.045), 0.030, 0.12, vec(0.18, 0.122, 0.074))
    xs = (-1.12, -0.66, -0.25, 0.22, 0.62, 1.02)
    for x in xs:
        peg(k, f, x, 1.895)
    # A riddle for the malt: a hoop of split ash, and the net of withies in it.
    g = f.on(xs[0], 1.665, 0.085, pitch=84, roll=6)
    turned(k, k.oak, g, [(0.215, -0.045), (0.222, -0.045), (0.222, 0.045), (0.215, 0.045), (0.213, -0.045)], 18, timber(k, vec(0.30, 0.215, 0.125)), lambda u, t, run: np.stack(np.broadcast_arrays(run, u * 1.4), -1))
    grid_ = np.linspace(-0.19, 0.19, 9)
    for e in grid_:
        h = np.sqrt(0.212**2 - e * e)
        twines(k, [[g.at(e, -0.030, -h), g.at(e, -0.030, h)], [g.at(-h, -0.032, e), g.at(h, -0.032, e)]], 0.0042, f.z, vec(0.31, 0.215, 0.12))
    line(k, [g.at(-0.03, 0.02, -0.222), f.at(xs[0], 1.915, 0.10), g.at(0.03, 0.02, -0.222)], 0.004, 3)
    # A funnel turned from one piece, black from wine, and the strainer that lies in it.
    g = f.on(xs[1], 1.66, 0.115, pitch=10, roll=-7)
    k.tint(k.oak, on_oak(vec(0.135, 0.080, 0.050)), 0.08)
    turned(k, k.oak, g, [(0.011, -0.150), (0.017, -0.150), (0.022, -0.040), (0.050, -0.020), (0.112, 0.070), (0.114, 0.084), (0.104, 0.084), (0.045, 0.000), (0.0, -0.010)], 14, rough=0.02)
    line(k, [g.at(0.0, 0.08, -0.108), f.at(xs[1], 1.915, 0.10), g.at(0.03, 0.08, -0.105)], 0.0045, 3)
    # Taps on a thong, for those who know which one leaks.
    for j, (dx, dy, t) in enumerate(((-0.05, -0.20, 12), (0.01, -0.27, -8), (0.06, -0.19, 20))):
        g = f.on(xs[2] + dx, 1.90 + dy, 0.075 + 0.02 * j, turn=t * 3, pitch=82, roll=t)
        spigot(k, g)
        line(k, [f.at(xs[2], 1.912, 0.10), g.at(0, 0.0, 0.05)], 0.0035, 3, vec(0.12, 0.075, 0.045))
    # A yoke for two pails, with its cords.
    w = [f.at(xs[3] - 0.12 + 0.78 * t, 1.80 + 0.040 * sin(pi * t) - 0.055 * t, 0.085) for t in np.linspace(0, 1, 9)]
    k.tint(k.oak, on_oak(vec(0.245, 0.170, 0.098)), 0.08)
    tube(k, k.oak, w, [0.014, 0.022, 0.030, 0.042, 0.044, 0.042, 0.030, 0.022, 0.014], n=8, flat=0.55, up=f.z)
    for x in (xs[3], xs[4]):
        line(k, [f.at(x - 0.02, 1.83, 0.055), f.at(x, 1.915, 0.10), f.at(x + 0.02, 1.83, 0.12)], 0.0045, 3)
    for e, s in ((w[0], 1), (w[-1], -1)):
        q = e + f.x * 0.03 * s
        line(k, [q + UP * 0.02, q - UP * 0.14 + f.x * 0.008, q - UP * 0.30], 0.006, 4)
        iron(k, [q - UP * 0.30, q - UP * 0.345 + f.x * 0.012 * s, q - UP * 0.365 + f.x * 0.035 * s, q - UP * 0.345 + f.x * 0.055 * s], 0.005)
    # And a pail of leather, sewn, that the rain has made stiff.
    g = f.on(xs[5], 1.50, 0.135, pitch=5, roll=5)
    tone = vec(0.125, 0.074, 0.044)
    turned(k, k.store, g, [(0.0, 0.0), (0.082, 0.0), (0.092, 0.012), (0.104, 0.13), (0.115, 0.235), (0.109, 0.237), (0.096, 0.12), (0.080, 0.02)], 13, ink("hide", tone) * np.array([0.5, 0.6, 1, 1, 1.15, 0.9, 0.5, 0.3])[:, None], lambda u, t, run: strip("hide", u * 0.7, run * 2.4), rough=0.06, oval=0.9)
    line(k, [g.at(-0.112, 0.215, 0), g.at(-0.07, 0.33, 0.0), f.at(xs[5], 1.912, 0.10), g.at(0.07, 0.33, 0.0), g.at(0.112, 0.215, 0)], 0.007, 4, vec(0.105, 0.064, 0.040))
    # The shovel for the malt, of one piece of beech, against the wall by the sacks.
    a, b = HOUSE.at(19.02, 0.30, 6.72), HOUSE.at(19.47, 1.42, 6.77)
    rod(k, a, b, 0.017, 0.015, vec(0.27, 0.19, 0.11), 7)
    way, side = unit(b - a), HOUSE.z
    out = unit(np.cross(side, way))
    out = out if out @ HOUSE.x < 0 else -out
    rows = np.array([[a + way * y + side * x * wide + out * (0.030 * x * x - lift) for x in np.linspace(-1, 1, 5)] for y, wide, lift in ((0.05, 0.030, -0.012), (0.01, 0.105, 0.0), (-0.12, 0.125, 0.006), (-0.31, 0.115, 0.0))])
    for s in (1, -1):
        k.tint(k.oak, on_oak(vec(0.28, 0.20, 0.12)), 0.04)
        sheet(k.oak, rows + out * 0.005 * s, np.stack(np.broadcast_arrays(np.linspace(-1, 1, 5)[None] * 0.12, np.array([0.05, 0.01, -0.12, -0.31])[:, None]), -1), out=out * s)


def rack(room):
    """The cheeses, on slatted boards so that the air comes at them from below. Those at the top are the youngest."""
    k, r = room.k, room.k.r
    f = place(13.02, 0, 0.50)
    long, deep, tone = 2.10, 0.46, vec(0.250, 0.212, 0.160)
    for x in (0.03, long / 2, long - 0.03):
        for z in (0.03, deep - 0.03):
            spar(k, f.at(x, 0, z), f.at(x + r.uniform(-0.01, 0.01), 2.06, z), 0.055, 0.05, tone * 0.85, up=f.z, chip=0.007, cut=0.9)
    ys = (0.24, 0.70, 1.14, 1.56, 1.94)
    for y in ys:
        for x in (0.03, long / 2, long - 0.03):
            spar(k, f.at(x, y - 0.045, 0.0), f.at(x, y - 0.045, deep), 0.04, 0.05, tone * 0.8, chip=0.005)
        for z in np.linspace(0.055, deep - 0.055, 4):
            plank(k, f.at(-0.05 - r.uniform(0, 0.03), y - 0.010, z), f.at(long + 0.05 + r.uniform(0, 0.03), y - 0.010, z), 0.085, 0.020, tone * r.uniform(0.9, 1.35), parts=6)
    young, old, grey, red = "young", "cloth", "mould", "mould"
    lay = lambda x, y, rr, h, c, cut=None, z=0.0: cheese(k, f.on(x, y, deep / 2 + z + r.uniform(-0.012, 0.012), turn=r.uniform(0, 360) if cut is None else 0), rr, h, c, cut)
    for x, rr, h, c in ((0.25, 0.205, 0.13, old), (0.73, 0.19, 0.115, grey), (1.31, 0.21, 0.14, grey), (1.79, 0.18, 0.12, old)):
        lay(x, ys[0], rr, h, c)
    lay(0.28, ys[0] + 0.132, 0.185, 0.12, grey)
    lay(0.24, ys[1], 0.20, 0.13, grey)
    lay(0.25, ys[1] + 0.130, 0.17, 0.10, old)
    lay(0.76, ys[1], 0.195, 0.14, old, cut=(0.55, 1.75), z=0.01)
    lay(1.30, ys[1], 0.165, 0.11, grey)
    lay(1.33, ys[0] + 0.142, 0.17, 0.11, old, z=-0.02)
    lay(1.76, ys[1] + 0.131, 0.155, 0.10, grey, z=0.02)
    lay(1.77, ys[1], 0.20, 0.13, old)
    for x, rr, h, c in ((0.19, 0.14, 0.09, old), (0.50, 0.125, 0.085, young), (0.80, 0.14, 0.095, grey), (1.62, 0.145, 0.10, old), (1.92, 0.115, 0.08, young)):
        lay(x, ys[2], rr, h, c)
    lay(0.52, ys[2] + 0.083, 0.115, 0.075, young)
    # Where one was taken this morning there are crumbs, and the ring that it has left.
    for _ in range(26):
        k.clay.brush = vec(0.50, 0.42, 0.28) * r.uniform(0.6, 1.1)
        g = f.on(1.28 + r.normal() * 0.09, ys[2] + 0.003, 0.20 + r.normal() * 0.07, turn=r.uniform(0, 360))
        e = r.uniform(0.0015, 0.005)
        k.clay.face([g.at(-e, 0, -e), g.at(e, e * 0.6, -e), g.at(0, e, e)], UP, [(0, 0)] * 3)
    for j, x in enumerate((0.13, 0.35, 0.79)):
        lay(x, ys[3], r.uniform(0.085, 0.10), r.uniform(0.07, 0.09), young, z=(-0.09, 0.07, 0.03)[j])
    for j, x in enumerate((1.24, 1.47, 1.90)):
        # Curd in small baskets, still dripping.
        basket(k, f.on(x, ys[3], deep / 2 + (0.05, -0.08, 0.04)[j]), 0.10, 0.10, handles=False, n=12, flare=0.88, full=lambda h, s: turned(k, k.clay, h, [(s, 0.03), (s * 0.7, 0.042), (0, 0.044)], 12, vec(0.60, 0.55, 0.42)))
    crock(k, f.on(0.24, ys[4], deep / 2), 0.135, 0.20, "pan", "none", glaze=2)
    crock(k, f.on(0.24, ys[4] + 0.03, deep / 2), 0.125, 0.20, "pan", "none", glaze=3)
    basket(k, f.on(0.75, ys[4], deep / 2), 0.19, 0.17)
    folded(k, f.on(1.45, ys[4], deep / 2), 0.5, 0.36)
    k.solid(f, (-0.06, long + 0.06), (0, deep + 0.02), (0, 2.1))
    # Under it stands what the whey runs into.
    tub(k, f.on(1.33, 0, 0.24), 0.165, 0.185, 0.135, "wood", vec(0.16, 0.125, 0.09), 12)
    # Whoever was turning them left the cloth there.
    thrown(k, f.on(1.02, ys[3] + 0.002, deep + 0.004), 0.36, 0.40, MEALY * vec(1.15, 1.22, 1.32), 23)


def thrown(k, f, wide, long, tone=MEALY * vec(1.1, 1.12, 1.15), seed=21):
    """A cloth over the edge of a board: a little of it lies there, and the rest hangs as it fell. The origin is on the edge."""
    rows = drape.over(seed, wide, long, 0.13, askew=0.3, gather=0.70, edge=0.006, rows=26, across=24, thick=0.009, bend=0.05, sag=0.003)
    # What is behind the edge lies on the board.
    back = (np.arange(len(rows)) < int(np.argmin(np.abs(np.linspace(-0.13, long, len(rows))))))[:, None]
    rows[..., 2] = np.where(back, rows[..., 2], np.maximum(rows[..., 2], 0.002))
    lies = rows.copy()
    lies[..., 2] = np.where(back, np.minimum(rows[..., 1], 0) * 0.95, rows[..., 2])
    lies[..., 1] = np.where(back, 0.004 + 0.010 * np.abs(np.sin(rows[..., 0] * 55 + seed)) * np.clip(-rows[..., 1] * 18, 0, 1), rows[..., 1])
    down = np.clip(-lies[..., 1] * 5, 0, 1)
    lies[..., 2] += np.where(back, 0, down * (0.019 + 0.019 * np.sin(rows[..., 0] * 62 + seed + 1.5 * np.sin(lies[..., 1] * 9 + seed))))
    lies[..., 1] += np.where(back, 0, 0.05 * down * np.abs(rows[..., 0]) / wide * (1 if seed % 2 else -1))
    fell(k, f, lies, tone, None, (9, 20), seed, tile=2.6)


def folded(k, f, wide, deep, tone=MEALY, count=5):
    """Cloths in a pile, none quite on the other."""
    r, y = k.r, 0.0
    for j in range(count):
        h, a, b = r.uniform(0.022, 0.034), wide / 2 * r.uniform(0.8, 1.0), deep / 2 * r.uniform(0.8, 1.0)
        g = f.on(r.uniform(-0.015, 0.015), y, r.uniform(-0.015, 0.015), turn=r.uniform(-5, 5))
        k.tint(k.sacking, tone * r.uniform(0.8, 1.15) * vec(1, 1, r.uniform(0.9, 1.1)), 0.05)
        form = [(-a, 0.0)] + [(a - h / 2 + h / 2 * cos(e), h / 2 + h / 2 * sin(e)) for e in np.linspace(-pi / 2, pi / 2, 5)] + [(-a, h)]
        zs = np.linspace(-b, b, 4)
        p = np.array([[g.at(x, yy + 0.003 * sin(9 * z + j), z + 0.006 * sin(7 * x + j)) for z in zs] for x, yy in form])
        sheet(k.sacking, p, np.array([[(z, x + yy) for z in zs] for x, yy in form]))
        k.sacking.brush = k.sacking.brush * 0.95
        for z in (-b, b):
            q = [(-a, 0), (a - h / 2, 0), (a, h / 2), (a - h / 2, h), (-a, h)]
            k.sacking.face([g.at(x, yy, z) for x, yy in q], g.z * np.sign(z), q)
        y += h * 0.96


def eggs(k, f, r, count=15):
    q = k.r
    mound(k, f.on(0, -0.02, 0), r, 0.02, "malt", vec(0.16, 0.12, 0.055), n=12, rings=3, rough=0.01)
    straw_bed(k, f, r * 0.7, r * 0.7, 24)
    for j in range(count):
        d = r * 0.74 * np.sqrt((j + 0.5) / count)
        g = f.on(d * cos(j * 2.4), 0.012 + 0.012 * q.random(), d * sin(j * 2.4), turn=q.uniform(0, 360), pitch=q.uniform(50, 90))
        turned(k, k.clay, g, [(0.0, 0.0), (0.0175, 0.010), (0.0195, 0.026), (0.0, 0.052)], 7, vec(0.62, 0.47, 0.32) * q.uniform(0.75, 1.1))


@made_of(PINE, GREY)
def tray(k, f, long, deep, high, tone=vec(0.235, 0.17, 0.105)):
    """A shallow box of thin boards. X is its length and Z goes out from the wall."""
    for z in (0.008, deep - 0.008):
        plank(k, f.at(0, high / 2, z), f.at(long, high / 2, z), 0.016, high, tone * k.r.uniform(0.85, 1.15))
    for x in (0.008, long - 0.008):
        plank(k, f.at(x, high / 2, 0.016), f.at(x, high / 2, deep - 0.016), 0.016, high, tone * k.r.uniform(0.85, 1.15))
    k.plain(k.oak, f, (0.01, long - 0.01), (0.002, 0.014), (0.01, deep - 0.01), on_oak(tone * 0.7), skip="dlrbf", grain=0)


def candles(k, f, count):
    """Dips by the dozen, tied, as the chandler sells them."""
    r = k.r
    for j in range(count):
        # Five beside each other, and the next five in the hollows between them.
        x, y, a = 0.022 * (j % 5 - 2) + 0.011 * (j // 5 % 2) + r.uniform(-0.001, 0.001), 0.011 + 0.0175 * (j // 5), r.uniform(-0.012, 0.012)
        k.wax.brush = vec(0.60, 0.50, 0.31) * r.uniform(0.72, 1.05)
        tube(k, k.wax, [f.at(x + r.uniform(-0.003, 0.003), y, 0.150 - a), f.at(x, y, -0.12 - a)], [0.0065, 0.0110], n=5)
        k.straw.brush = vec(0.35, 0.30, 0.20)
        k.straw.face([f.at(x - 0.0015, y, 0.150 - a), f.at(x + 0.0015, y, 0.150 - a), f.at(x + 0.004, y - 0.004, 0.19 - a)], UP, [(0, 0)] * 3)
    top, half = 0.012 + 0.0175 * ((count - 1) // 5) + 0.012, 0.022 * 2 + 0.013
    for z in (-0.05, 0.07):
        line(k, [f.at(x, y, z) for x, y in ((-half, 0.002), (-half - 0.002, top * 0.6), (-half * 0.7, top), (half * 0.8, top), (half + 0.011, top * 0.6), (half + 0.004, 0.002))], 0.003, 3)


def tallow(k, f, r):
    """Tallow set hard in its tub, with the hollow that a spoon has left."""
    a, t = np.linspace(0, 2 * pi, 15)[None], np.array([0.0, 0.25, 0.5, 0.78, 1.0])[:, None]
    x, z = r * t * np.cos(a), r * t * np.sin(a)
    y = -0.055 * np.exp(-((x - 0.25 * r) ** 2 + (z + 0.1 * r) ** 2) / (0.34 * r) ** 2) + 0.006 * np.sin(x * 60) * np.sin(z * 50 + 1)
    sheet(k.wax, f.o + x[..., None] * f.x + y[..., None] * f.y + z[..., None] * f.z, np.zeros((*x.shape, 2)), vec(0.70, 0.60, 0.42) * (1 + y * 5)[..., None], out=f.y)


def shelves(room):
    """Along the wall of the stair: what the kitchen fetches most stands nearest to its door."""
    k, r, w = room.k, room.k.r, room.w["west"]
    a, b, deep, tone = w.at(9.25), w.at(3.45), 0.44, vec(0.185, 0.150, 0.112)
    ups = np.linspace(a + 0.05, b - 0.05, 5)
    ys = (0.30, 0.82, 1.28, 1.72, 2.12)
    for x in ups:
        for z in (0.05, deep - 0.01):
            spar(k, w.f.at(x, 0, z), w.f.at(x + r.uniform(-0.012, 0.012), 2.42 if z < 0.1 else 2.30, z), 0.075, 0.05, tone * 0.9, up=w.f.z, chip=0.009, cut=0.8)
    for y in ys:
        for x in ups:
            spar(k, w.f.at(x + 0.05, y - 0.065, 0.0), w.f.at(x + 0.05, y - 0.065, deep + 0.03), 0.045, 0.055, tone * 0.8, chip=0.006)
        for x0, x1 in zip(ups[::2], ups[2::2]):
            for z in (0.125, 0.335):
                plank(k, w.f.at(x0 - 0.045, y - 0.018, z), w.f.at(x1 + 0.045, y - 0.018 + r.uniform(-0.004, 0.004), z), 0.20, 0.034, (tone * r.uniform(0.95, 1.45) if r.random() < 0.78 else (PALE * 0.95, vec(0.115, 0.075, 0.048))[int(r.integers(2))]), sag=0.010 if y > 0.5 else 0.0, parts=4)
    k.solid(w.f, (a, b), (0, deep + 0.03), (0, 2.4))
    # They were set down by somebody in a hurry, and not on a line.
    at = lambda x, y, z=0.27, turn=None: w.f.on(a + x + 0.016 * sin(x * 47 + y), ys[y], z + (0.030 * sin(x * 31 + y * 5) if z == 0.27 and y in (1, 2, 3) else 0), turn=r.uniform(0, 360) if turn is None else turn)
    # X grows away from the kitchen. First the bay by its door.
    tub(k, at(0.36, 0), 0.17, 0.19, 0.30, "wood", vec(0.23, 0.16, 0.10), 13, full=lambda g, s: mound(k, g, s, 0.03, "sand", vec(0.58, 0.55, 0.49), n=13, hollow=0.05))
    tub(k, at(0.86, 0), 0.155, 0.17, 0.33, "iron", vec(0.19, 0.13, 0.08), 12, full=lambda g, s: lid(k, g.on(0, 0.02, 0), s * 0.98))
    for x, rr, h, kind, cover in ((0.24, 0.125, 0.29, "jar", "cloth"), (0.53, 0.135, 0.25, "squat", "lid"), (0.86, 0.13, 0.31, "tall", "hide"), (1.17, 0.11, 0.24, "jar", "cloth")):
        crock(k, at(x, 1), rr, h, kind, cover)
    basket(k, at(0.30, 2), 0.17, 0.15, full=lambda g, s: eggs(k, g, s))
    crock(k, at(0.68, 2), 0.10, 0.21, "squat", "cloth")
    crock(k, at(0.93, 2, 0.16), 0.085, 0.19, "jar", "hide")
    crock(k, at(1.18, 2, 0.25), 0.10, 0.20, "pan", "none", glaze=0)
    for x, rr, h, kind, cover in ((0.20, 0.09, 0.18, "jar", "hide"), (0.57, 0.085, 0.16, "squat", "hide")):
        crock(k, at(x, 3), rr, h, kind, cover)
    for j in range(3):
        bowl(k, at(1.0, 3, 0.2).on(0, 0.028 * j, 0), 0.13, 0.06, vec(0.25, 0.165, 0.095) * (1 - 0.1 * j))
    # Behind them stands what nobody has asked for since the spring.
    for x, y, rr, h, kind in ((0.10, 1, 0.085, 0.30, "tall"), (0.39, 1, 0.08, 0.33, "tall"), (0.70, 1, 0.085, 0.27, "jar"), (1.02, 1, 0.08, 0.31, "tall"), (0.50, 2, 0.075, 0.25, "tall"), (0.80, 2, 0.07, 0.24, "jar"), (1.06, 2, 0.075, 0.26, "tall"), (0.39, 3, 0.07, 0.22, "tall"), (0.76, 3, 0.07, 0.19, "jar"), (3.26, 1, 0.08, 0.30, "tall"), (3.60, 1, 0.08, 0.32, "jar"), (3.92, 1, 0.075, 0.28, "tall"), (3.42, 2, 0.075, 0.28, "jar"), (3.68, 2, 0.08, 0.26, "tall"), (4.62, 1, 0.08, 0.30, "jar"), (4.90, 1, 0.085, 0.28, "tall"), (5.08, 1, 0.075, 0.31, "jar"), (4.68, 2, 0.07, 0.27, "tall"), (5.30, 2, 0.08, 0.22, "jar"), (4.86, 3, 0.07, 0.22, "tall"), (5.18, 3, 0.07, 0.24, "tall"), (3.05, 3, 0.07, 0.21, "jar"), (3.46, 3, 0.075, 0.24, "tall"), (3.94, 3, 0.065, 0.20, "squat"), (4.12, 3, 0.07, 0.25, "tall"),
                           (1.10, 3, 0.07, 0.23, "jar"), (1.28, 1, 0.07, 0.29, "tall"), (1.62, 4, 0.085, 0.24, "jar"), (1.82, 4, 0.07, 0.20, "tall"), (2.86, 4, 0.08, 0.25, "tall"), (3.70, 4, 0.085, 0.22, "squat"), (3.90, 4, 0.07, 0.26, "tall"), (4.84, 4, 0.08, 0.22, "jar"), (0.78, 4, 0.08, 0.25, "tall")):
        crock(k, at(x, y, 0.105), rr, h, kind, "none", n=8)
    for x, y, n in ((4.97, 1, 3), (5.06, 0, 4)):
        for j in range(n):
            bowl(k, at(x, y, 0.33 if y else 0.22).on(0, 0.026 * j, 0), 0.085 + 0.02 * (y == 0), 0.05, vec(0.24, 0.16, 0.095) * (1 - 0.08 * j))
    # A rag over the edge.
    thrown(k, w.f.on(a + 2.96, ys[2] + 0.002, deep + 0.020), 0.28, 0.30, MEALY * vec(0.70, 0.66, 0.62), 22)
    # The second bay: apples in straw, cabbages, and small sacks of pease.
    g = w.f.on(a + 1.62, ys[0], 0.03)
    tray(k, g, 1.12, 0.38, 0.11)
    for j in range(5):
        cabbage(k, g.on((0.13, 0.33, 0.52, 0.80, 1.00)[j], 0.02 + 0.02 * (j == 2), (0.24, 0.14, 0.26, 0.15, 0.25)[j], turn=r.uniform(0, 360), pitch=r.uniform(-14, 14), roll=r.uniform(-14, 14)), (0.092, 0.068, 0.085, 0.075, 0.096)[j])
    g = w.f.on(a + 1.58, ys[1], 0.03)
    tray(k, g, 1.12, 0.38, 0.11)
    straw_bed(k, g.on(0.56, 0.045, 0.19), 0.53, 0.16, 130)
    for j in range(33):
        # On straw, one by one, so that they do not touch. Some have been eaten.
        if j in (7, 15, 16, 24, 25, 26, 30):
            continue
        x, z = 0.055 + 0.0995 * (j % 11) + 0.045 * (j // 11 % 2), 0.065 + 0.084 * (j // 11)
        if x > 1.08:
            continue
        apple(k, g.on(x + r.uniform(-0.012, 0.012), 0.046, z + r.uniform(-0.010, 0.010), turn=r.uniform(0, 360), pitch=r.uniform(-40, 40)), r.uniform(0.026, 0.034), (vec(0.33, 0.235, 0.075), vec(0.27, 0.205, 0.065), vec(0.34, 0.20, 0.07), vec(0.24, 0.19, 0.075), vec(0.13, 0.075, 0.035))[min(4, int(r.integers(9)) % 5 if j != 20 else 4)])
    for j in range(15):
        x, z = 0.105 + 0.0995 * (j % 9) + 0.02 * (j // 9), 0.107 + 0.086 * (j // 9)
        if j not in (6, 7, 13):
            apple(k, g.on(x + r.uniform(-0.01, 0.01), 0.094, z + r.uniform(-0.008, 0.008), turn=r.uniform(0, 360), pitch=r.uniform(-50, 50)), r.uniform(0.026, 0.033), (vec(0.33, 0.235, 0.075), vec(0.27, 0.205, 0.065), vec(0.35, 0.17, 0.065), vec(0.24, 0.19, 0.075))[int(r.integers(4))])
    sack(k, at(1.78, 2, 0.22, 10), 0.26, 0.24, 0.36, MEALY * 0.9, dust=MEALY)
    sack(k, at(2.10, 2, 0.20, -15), 0.24, 0.24, 0.33, JUTE)
    sack(k, at(2.46, 2, 0.23, 5), 0.27, 0.26, 0.24, JUTE * 0.9, open_=("malt", vec(0.33, 0.34, 0.16)))
    for j in range(3):
        candles(k, at(1.74 + 0.33 * j, 3, 0.26 - 0.02 * (j % 2), (90, 70, 101)[j] + r.uniform(-4, 4)), (15, 9, 14)[j])
    # The third: lard, butter and tallow in tubs, pots under stones, and what lights the house.
    for x, rr, h in ((3.16, 0.20, 0.36), (3.64, 0.18, 0.33)):
        tub(k, at(x, 0), rr * 0.93, rr, h, "wood", vec(0.26, 0.185, 0.11), 14, full=lambda g, s: tallow(k, g, s))
    for x, rr, h, kind, cover in ((3.10, 0.13, 0.28, "tall", "stone"), (3.42, 0.135, 0.29, "tall", "stone"), (3.76, 0.12, 0.27, "squat", "cloth"), (4.06, 0.10, 0.25, "jar", "hide")):
        crock(k, at(x, 1), rr, h, kind, cover)
    for x, rr, h in ((3.06, 0.10, 0.30), (3.29, 0.095, 0.27), (3.52, 0.10, 0.31)):
        jug(k, at(x, 2), rr, h)
    basket(k, at(3.95, 2), 0.18, 0.17, full=lambda g, s: [onion(k, g.on(s * 0.66 * cos(j * 2.4) * np.sqrt(j / 11), 0.05 + 0.03 * (j < 4), s * 0.66 * sin(j * 2.4) * np.sqrt(j / 11), turn=j * 70, pitch=j * 31 % 100 - 50), r.uniform(0.032, 0.044), vec(0.42, 0.245, 0.11) * r.uniform(0.7, 1.2), 1.3) for j in range(11)])
    coil(k, at(3.2, 3), 0.15, 4, 0.013)
    k.pulley(at(3.72, 3, 0.2, 30).on(0, 0.075, 0, roll=80), 0.075, on_oak(vec(0.20, 0.13, 0.08)))
    # The last, by the corner: jugs for the room, pegs for the casks, and what nobody has missed.
    for x, rr, h in ((4.50, 0.11, 0.30), (4.74, 0.095, 0.25), (5.30, 0.115, 0.32)):
        jug(k, at(x, 1), rr, h)
    for j, (x, rr, h) in enumerate(((4.48, 0.085, 0.21), (4.90, 0.09, 0.17), (5.10, 0.08, 0.23))):
        jug(k, at(x, 2, 0.17 + 0.12 * (j % 2)), rr, h)

    def pegs(g, s):
        for j in range(12):
            h = g.on(s * 0.5 * cos(j * 2), 0.03, s * 0.5 * sin(j * 2), turn=j * 77, pitch=60)
            rod(k, h.at(0, -0.02, 0), h.at(0, 0.10, 0), 0.014, 0.019, PALE * r.uniform(0.6, 1.1))

    basket(k, at(4.72, 0), 0.20, 0.26, full=pegs)
    crock(k, at(5.28, 0), 0.15, 0.34, "jar", "none")
    basket(k, at(4.62, 3), 0.17, 0.20, handles=False)
    for x, rr, h, kind in ((5.00, 0.13, 0.11, "pan"), (5.32, 0.10, 0.20, "jar")):
        crock(k, at(x, 3), rr, h, kind, "none")
    # Dips hang along the front, out of reach of the mice, and there are more every Saturday in the winter.
    y = ys[4] - 0.085
    dips(k, w.f.at(ups[2] + 0.02, y, deep + 0.055), w.f.at(ups[3] - 0.02, y + 0.006, deep + 0.050), 11, 0.23)
    # On top: baskets, sacks for the mill, and a cheese vat that leaks.
    basket(k, at(0.45, 4), 0.21, 0.24)
    basket(k, at(1.1, 4, 0.2), 0.16, 0.19)
    lying(k, at(2.2, 4, 0.22, 3), 0.7, 0.38, 0.16, JUTE * 0.8, tied=False)
    tub(k, at(3.3, 4, 0.22), 0.20, 0.215, 0.20, "wood", vec(0.17, 0.12, 0.075), 13)
    basket(k, at(4.4, 4), 0.22, 0.16)
    # One in the other, and the last with its side stove in.
    for j in range(3):
        basket(k, at(5.14, 4).on(0, 0.045 * j, 0, pitch=2 * j, roll=-3 * j), 0.17 + 0.004 * j, 0.15, handles=j == 2, n=13)
    for j in range(4):
        crock(k, at(3.68, 4, 0.33).on(0, 0.030 * j, 0), 0.115 - 0.004 * j, 0.055, "pan", "none", n=12)


# ------------------------------------------------------------------------------------------------- the scale
def weight(k, f, r):
    """A field stone that somebody has knocked square, with an iron ring leaded into it: as heavy as it was once agreed."""
    q = k.r
    tone = TONES[(0, 2, 5)[int(q.integers(3))]] * q.uniform(0.75, 1.0) * vec(1, 0.99, 0.97)
    a = np.linspace(0, 2 * pi, 15)[None]
    line_ = np.array([(0.84, 0.0), (0.96, 0.10), (1.0, 0.34), (0.98, 0.74), (0.86, 1.00), (0.55, 1.10), (0.0, 1.13)])
    square = 1 / np.maximum(np.abs(np.cos(a)), np.abs(np.sin(a))) ** 0.72
    seed = int(q.integers(1 << 20))
    rr = line_[:, :1] * r * 0.86 * square
    rr = rr * (1 + 0.10 * noise(np.stack(np.broadcast_arrays(np.cos(a) * 1.6, line_[:, 1:] * 1.6, np.sin(a) * 1.6), -1).reshape(-1, 3), seed).reshape(len(line_), -1))
    p = f.o + (rr * np.cos(a))[..., None] * f.x + (line_[:, 1:] * r + 0.05 * r * np.sin(a * 2 + seed) * np.minimum(line_[:, 1:], 1))[..., None] * f.y + (rr * np.sin(a) * 0.86)[..., None] * f.z
    p[:, -1] = p[:, 0]
    worn = (0.72 + 0.34 * np.clip(line_[:, 1:], 0, 1) + 0 * a)[..., None]
    k.store.shift = np.zeros(2)
    sheet(k.store, p, strip("stone", (rr * np.cos(a) * 0.8 + rr * np.sin(a) * 0.6) / 1.5 + seed % 97 / 97, 0.4 + (line_[:, 1:] * r + 0.5 * rr * (0.6 * np.cos(a) - 0.8 * np.sin(a))) / 0.50), ink("stone", tone) * worn, loop=True, known=True)
    top = f.on(0, r * 1.12, 0, turn=q.uniform(0, 180))
    turned(k, k.clay, top, [(r * 0.16, -0.002), (r * 0.12, 0.004), (0, 0.005)], 8, vec(0.11, 0.11, 0.115))
    iron(k, [top.at(-0.012, 0, 0), top.at(-0.010, 0.020, 0), top.at(0.010, 0.020, 0), top.at(0.012, 0, 0)], 0.0055, 4)
    ring, lean = r * 0.34, q.uniform(0.5, 1.1)
    iron(k, [top.at(ring * cos(t), 0.016 + ring * (1 + sin(t)) * cos(lean), ring * (1 + sin(t)) * sin(lean)) for t in np.linspace(-pi / 2, 3 * pi / 2, 13)], 0.0055, 4, False)


def scale(room):
    """The beam where everything that comes in is weighed. It hangs from the girder by a chain, and the side with the sack is down."""
    k, r = room.k, room.k.r
    f = place(MID, 0, 5.62, -90)  # X runs along the girder, to the south.
    top, y = room.high - 0.45, room.high - 0.95
    for z in (-0.14, 0.14):
        k.beam(f.at(0, top - 0.01, z), f.at(0, top + 0.28, z), 0.05, 0.008, IRON * 2.6, up=f.z, chip=0, m=k.iron)
    k.beam(f.at(0, top - 0.006, -0.144), f.at(0, top - 0.006, 0.144), 0.05, 0.008, IRON * 2.6, chip=0, m=k.iron)
    for j in range(8):
        # Links, each across the other.
        g = f.on(0, top - 0.02 - 0.047 * j, 0, turn=90 * (j % 2))
        iron(k, [g.at(0.012 * cos(t), -0.018 + 0.030 * sin(t), 0) for t in np.linspace(0, 2 * pi, 9)], 0.0042, 4, False)
    b = f.on(0, y, 0, roll=5.5)
    if b.at(1, 0, 0)[1] > b.at(-1, 0, 0)[1]:
        b = f.on(0, y, 0, roll=-5.5)
    # Thickest in the middle, of ash, with irons at its ends.
    along = np.array([-0.69, -0.52, -0.30, -0.10, 0.10, 0.30, 0.52, 0.69])
    board(k, [b.at(x, 0.0, 0) for x in along], 0.052, 0.088, vec(0.245, 0.185, 0.125), chip=0.012, swell=1.0 - 0.50 * (np.abs(along) / 0.69) ** 1.6)
    for s in (-1, 1):
        iron(k, [b.at(s * 0.60, 0, 0), b.at(s * 0.72, 0.0, 0), b.at(s * 0.735, -0.03, 0), b.at(s * 0.70, -0.045, 0)], 0.010, 6)
    for z in (-0.034, 0.034):
        k.beam(f.at(0, y - 0.05, z), f.at(0, y + 0.14, z), 0.030, 0.010, IRON * 2.6, up=f.z, chip=0, m=k.iron)
    iron(k, [f.at(0, y + 0.13, -0.04), f.at(0, y + 0.13, 0.04)], 0.008, 6)
    iron(k, [b.at(0, 0.03, 0), b.at(0, 0.12, 0)], [0.008, 0.003], 5)
    # The two boards on their ropes.
    for s in (-1, 1):
        end = b.at(s * 0.715, -0.045, 0)
        foot = HOUSE.on(turn=-90 + s * 4)
        foot.o = end - UP * 1.38
        half = 0.245
        for z in (-0.125, 0.125):
            plank(k, foot.at(-half, 0, z), foot.at(half, 0, z), 0.235, 0.030, vec(0.215, 0.145, 0.085) * r.uniform(0.9, 1.2))
        for x in (-half + 0.06, half - 0.06):
            spar(k, foot.at(x, -0.028, -half), foot.at(x, -0.028, half), 0.045, 0.028, DRY, chip=0.005)
        ring = end - UP * 0.10
        line(k, [end + UP * 0.01, ring], 0.011, 5)
        for x in (-1, 1):
            for z in (-1, 1):
                p = foot.at(x * (half - 0.03), 0.016, z * (half - 0.03))
                line(k, [ring, ring + (p - ring) * 0.5 - UP * 0.004, p, p - UP * 0.06], 0.0075, 5)
                line(k, [p - UP * 0.048, p - UP * 0.068], 0.017, 5, None, True)
        if s > 0:
            sack(k, foot.on(0.0, 0.016, 0.0, turn=12), 0.38, 0.33, 0.62, JUTE * 1.05, lean=0.03, mend=7)
        else:
            for x, z, rr in ((-0.09, 0.05, 0.145), (0.13, -0.09, 0.100), (0.12, 0.13, 0.075)):
                weight(k, foot.on(x, 0.016, z), rr)
    k.solid(f, (-1.02, 1.05), (-0.27, 0.27), (0.3, 2.3))
    for u, v, s in ((16.72, 4.72, 0.13), (16.55, 4.45, 0.10), (16.83, 4.45, 0.095)):
        weight(k, place(u, -0.018, v, r.uniform(0, 360)), s)
        t = np.linspace(0, 2 * pi, 15)
        far = np.array([0.0, 0.9, 1.22])[:, None] * s * (1 + 0.16 * np.sin(3 * t + u * 9) + 0.10 * np.sin(5 * t + v * 7))
        q = place(u, 0.0015, v).o + far[..., None] * (np.cos(t)[:, None] * HOUSE.x + np.sin(t)[:, None] * HOUSE.z) + UP * np.array([0.004, 0.004, 0.0])[:, None, None]
        grid(k.clay, q, np.broadcast_to(UP, q.shape), 0 * q[..., :2], vec(0.030, 0.023, 0.016) * np.array([0.9, 1.1, 2.3])[:, None, None] + 0 * q)


# ------------------------------------------------------------------------------------------------- fish and salting
def herring(k, f, long=0.22):
    """It lies along Z, with its head first."""
    t = np.array([-0.5, -0.46, -0.36, -0.12, 0.14, 0.32, 0.41, 0.50])[:, None]
    w = np.array([0.12, 0.50, 0.88, 1.0, 0.78, 0.36, 0.18, 0.30])[:, None]
    h = np.array([0.14, 0.58, 0.95, 1.05, 0.78, 0.36, 0.20, 0.75])[:, None]
    a = np.linspace(0, 2 * pi, 7)[None]
    p = f.o + (w * np.cos(a) * 0.012 * np.where(t > 0.45, 0.2, 1))[..., None] * f.x + (h * np.sin(a) * 0.021)[..., None] * f.y + (t * long + 0 * a)[..., None] * f.z
    p[:, -1] = p[:, 0]
    k.store.shift = vec(k.r.integers(9) / 9, 0)
    sheet(k.store, p, strip("herring", (t + 0.5) * 0.998 / 9 + 0 * a, 0.5 - 0.48 * np.sin(a)), ink("herring", vec(0.27, 0.262, 0.225)) * k.r.uniform(0.70, 1.1), loop=True)


def packed(k, f, r):
    """Herring in a cask, one layer across the next, with brine between."""
    q = k.r
    mound(k, f.on(0, 0.008, 0), r, 0.003, "sand", vec(0.215, 0.205, 0.175), 0.012, 16, 4)
    for layer, count in ((0, 13), (1, 9)):
        g = f.on(0, 0.012 + 0.022 * layer, 0, turn=35 + layer * 62)
        for j in range(count):
            x = (j - (count - 1) / 2) * (1.72 * r / count)
            room = np.sqrt(max(r * r - x * x, 0)) - 0.012
            half = min(0.112, room)
            if half > 0.05:
                herring(k, g.on(x, 0, q.uniform(-1, 1) * (room - half), turn=180 * (j % 2) + q.uniform(-9, 9), roll=q.choice([-1, 1]) * q.uniform(62, 88)), 2 * half * q.uniform(0.92, 1.0))


def salt(k, f, a, b):
    """Coarse salt, grey from the last hams."""
    x, z = np.linspace(-a, a, 27)[None], np.linspace(-b, b, 11)[:, None]
    seed = int(k.r.integers(1 << 20))
    q = lambda s, n: noise(np.stack(np.broadcast_arrays(x * s, 0 * x * z, z * s), -1).reshape(-1, 3), seed + n).reshape(11, 27)
    y = 0.018 * q(5, 0) + 0.008 * q(13, 1)
    for u, v, r, h in ((-0.15, 0.03, 0.10, 0.070), (0.50, -0.05, 0.12, 0.085), (-0.56, 0.06, 0.10, 0.075), (0.30, 0.15, 0.09, 0.060), (-0.36, -0.15, 0.10, 0.060), (0.02, -0.15, 0.09, 0.055)):
        y = y + h * np.exp(-((x - u) ** 2 + (z - v) ** 2) / r**2)
    # The brine has run to the boards, and there the salt is wet and pink.
    wet = np.clip(1 - np.minimum(a - np.abs(x), b - np.abs(z)) / 0.045, 0, 1)[..., None]
    c = (0.88 + 2.0 * np.clip(y, -0.02, 0.06) + 0.10 * q(17, 2))[..., None] * ink("sand", vec(0.80, 0.81, 0.82))
    c = c * (1 - 0.55 * wet) + c * vec(0.62, 0.43, 0.38) * 0.55 * wet
    k.store.shift = np.zeros(2)
    sheet(k.store, f.o + (x + 0 * z)[..., None] * f.x + y[..., None] * f.y + (z + 0 * x)[..., None] * f.z, strip("sand", x * 1.6 + 0 * z, 1.0 * np.arange(len(z))[:, None] + 0 * x), c, out=f.y)


def salted(k, f, long, r):
    """A ham on its side in the salt."""
    t = np.array([0.0, 0.05, 0.16, 0.30, 0.46, 0.62, 0.78, 0.90, 0.97, 1.0])[:, None]
    s = np.array([0.15, 0.25, 0.22, 0.32, 0.62, 0.90, 1.0, 0.84, 0.5, 0.02])[:, None]
    a = np.linspace(0, 2 * pi, 15)[None]
    x, y, z = (t - 0.55) * long + 0 * a, s * r * np.sin(a) * 0.62, s * r * np.cos(a) + 0.05 * np.sin(t * 3)
    p = f.o + x[..., None] * f.x + y[..., None] * f.y + z[..., None] * f.z
    p[:, -1] = p[:, 0]
    face = np.clip(np.sin(a) * 1.6 - 0.3, 0, 1) * np.clip((t - 0.42) / 0.1, 0, 1) * np.clip((1 - t) / 0.08, 0, 1)
    rim = np.clip(1 - np.abs(face - 0.45) / 0.45, 0, 1)[..., None]
    col = vec(0.33, 0.215, 0.135) * (1 - face[..., None]) + vec(0.185, 0.090, 0.065) * face[..., None]
    col = col * (1 - 0.8 * rim) + vec(0.52, 0.40, 0.255) * rim * 0.8
    white = np.clip(noise((p * 11).reshape(-1, 3), 9).reshape(p.shape[:2]) * 1.9 + 0.06, 0, 0.88)[..., None]
    col = col * (1 - white) + vec(0.78, 0.78, 0.77) * white
    col[:, -1] = col[:, 0]
    meat(k, p, a, t, col)


def cleaver(k, f):
    """Left standing in the block."""
    b = f.on(0, 0, 0, roll=12)
    # Black from the fire, grey where it has been wiped, and bright along the edge that the stone goes over.
    for s in (1, -1):
        for y0, y1, x0, x1, z0, z1, tones in ((-0.032, -0.014, 0, 0, 0.0006, 0.0018, ((0.34, 0.34, 0.33), (0.20, 0.195, 0.19))), (-0.014, 0.030, 0, 0.002, 0.0018, 0.0028, ((0.115, 0.108, 0.102), (0.085, 0.079, 0.074))), (0.030, 0.080, 0.002, 0.005, 0.0028, 0.0035, ((0.085, 0.079, 0.074), (0.050, 0.044, 0.040)))):
            for a0, a1, dark in ((-0.110, -0.030, 0.85), (-0.030, 0.045, 1.05), (0.045, 0.102, 0.90)):
                p = np.array([[b.at(a + x, y + 0.004 * (a < 0) * (y > 0.05), s * z) for a in (a0, a1)] for y, x, z in ((y0, x0, z0), (y1, x1, z1))])
                grid(k.clay, p, np.broadcast_to(b.z * s, p.shape), np.zeros((2, 2, 2)), np.array([[tones[0]] * 2, [tones[1]] * 2]) * dark)
    k.clay.brush = vec(0.06, 0.053, 0.048)
    k.clay.face([b.at(*e) for e in ((-0.105, 0.084, -0.0035), (-0.105, 0.084, 0.0035), (0.107, 0.080, 0.0035), (0.107, 0.080, -0.0035))], b.y, [(0, 0)] * 4)
    k.tint(k.oak, on_oak(DRY), 0.1)
    tube(k, k.oak, [b.at(0.10, 0.055, 0), b.at(0.16, 0.055, 0), b.at(0.235, 0.050, 0)], [0.011, 0.015, 0.013], n=7, flat=0.8)


def discs(f, r, y, line_):
    """How a round slice of wood lies in its piece of the picture: for `turned`, with the share of the radius at each place of its line."""
    s = np.asarray(line_)[:, None]
    return lambda spot: lambda u, t, run: spot(np.cos(u * 2 * pi) * s * 0.97, np.sin(u * 2 * pi) * s * 0.97)


@made_of(ELM)
def block_(k, f):
    """The chopping block, hollow from eighty years of the cleaver."""
    was, k.oak.tile = k.oak.tile, 1.5
    for a in (0.5, 2.6, 4.7):
        spar(k, f.at(0.16 * cos(a), 0.42, 0.16 * sin(a)), f.at(0.27 * cos(a), 0, 0.27 * sin(a)), 0.075, 0.07, DRY * 0.7, chip=0.01)
    k.tint(k.oak, on_oak(vec(0.19, 0.125, 0.075)), 0.05)
    turned(k, k.oak, f, [(0.27, 0.36), (0.285, 0.38), (0.285, 0.66), (0.27, 0.685)], 24, skin=lambda u, t, run: np.stack(np.broadcast_arrays(u * 1.8, -run), -1), rough=0.03, seed=5)
    k.plain(k.oak, f, (-0.15, 0.15), (0.36, 0.365), (-0.15, 0.15), on_oak(SOOTY))
    brush, spot = cell("post")
    s = np.linspace(1, 0, 5)
    k.store.shift = np.zeros(2)
    turned(k, k.store, f, [(0.27 * e, 0.685 - 0.028 * (1 - e * e)) for e in s], 24, brush * 0.85 * np.array([0.95, 1.0, 0.9, 0.8, 0.75])[:, None], discs(f, 0.27, 0.685, s)(spot), rough=0.03, seed=5)
    k.drum(f, 0.29, (0, 0.8))
    k.oak.tile = was


def island(room):
    """Round the first post the fish, and round the second the salting."""
    k, r = room.k, room.k.r
    for u, v, rr, high, hoop, tone in ((15.62, 3.42, 0.285, 0.74, "wood", vec(0.25, 0.18, 0.11)), (16.83, 3.50, 0.29, 0.76, "wood", vec(0.20, 0.14, 0.09)), (16.72, 2.84, 0.27, 0.72, "iron", vec(0.23, 0.155, 0.09))):
        g = place(u, 0, v, r.uniform(0, 360))
        cask(k, g, rr, high, hoop, tone, 23, ends=(False, True))
        k.drum(g, rr + 0.01, (0, high + 0.05))
    # One of them is open.
    g = place(15.98, 0, 2.86, 15)
    at = lambda y: 0.285 * (1 - 0.13 * (2 * y / 0.74 - 1) ** 2)
    coopered(k, g, at, 0.74, 22, vec(0.19, 0.145, 0.100), 6, ends=(False, False))
    hoops(k, g, at, (0.048, 0.235, 0.51, 0.69), 0.024, "wood", 24)
    k.tint(k.oak, on_oak(vec(0.15, 0.105, 0.065)), 0.05)
    turned(k, k.oak, g, [(0.248, 0.74), (0.236, 0.742), (0.226, 0.735), (0.235, 0.55)], 24)
    packed(k, g.on(0, 0.625, 0), 0.232)
    k.drum(g, 0.29, (0, 0.78))
    # Its lid stands against it.
    h = place(15.63, 0.0, 2.62, -35).on(0, 0.235, 0, pitch=76)
    for y, s in ((0.0, 1), (-0.018, -1)):
        head(k, h, 0.235, y, s, vec(0.20, 0.145, 0.09), 4, 0.3)
    k.tint(k.oak, on_oak(vec(0.16, 0.11, 0.07)), 0.05)
    turned(k, k.oak, h, [(0.235, -0.018), (0.235, 0.0)], 16)
    crock(k, place(15.62, 0.74 - 0.033, 3.42), 0.12, 0.17, "squat", "cloth", 3, n=24)
    # The salting trough on its legs, with two hams under salt.
    f = place(MID + 0.02, 0, 8.55, 90)
    long, deep, y, tone = 1.40, 0.56, 0.66, vec(0.225, 0.185, 0.135)
    for s in (-1, 1):
        x = s * (long / 2 - 0.16)
        for z in (-1, 1):
            spar(k, f.at(x, 0, z * 0.25), f.at(x - 0.02 * s, y, z * 0.20), 0.075, 0.07, tone * 0.6, up=f.x, chip=0.01, cut=0.4)
        spar(k, f.at(x, 0.20, -0.24), f.at(x, 0.20, 0.24), 0.05, 0.07, tone * 0.6, chip=0.008)
        plank(k, f.at(-long / 2, y + 0.12, s * (deep / 2 - 0.02)), f.at(long / 2, y + 0.12, s * (deep / 2 - 0.02)), 0.25, 0.042, tone * r.uniform(1.0, 1.2), up=f.z)
        x = s * (long / 2 - 0.06)
        plank(k, f.at(x, y + 0.11, -deep / 2 + 0.04), f.at(x, y + 0.11, deep / 2 - 0.04), 0.23, 0.042, tone * 1.05, up=f.x)
    plank(k, f.at(-long / 2 + 0.02, y, 0), f.at(long / 2 - 0.02, y, 0), deep - 0.05, 0.035, tone * 0.8)
    salt(k, f.on(0, y + 0.10, 0), long / 2 - 0.085, deep / 2 - 0.045)
    for x, turn in ((-0.30, 20), (0.16, -152)):
        salted(k, f.on(x, y + 0.104, 0.0, turn=turn), 0.46, 0.13)
    g = place(MID + 0.02, 0, 8.72, 30)
    tub(k, g, 0.185, 0.21, 0.33, "wood", vec(0.21, 0.155, 0.10), 14, full=lambda h, s: mound(k, h, s, 0.06, "sand", vec(0.78, 0.79, 0.80), n=14, hollow=-0.0), ears=0.05)
    k.solid(f, (-long / 2, long / 2), (-deep / 2, deep / 2), (0, 0.9))
    for x, z, s in ((0.40, 0.13, 0.024), (0.56, 0.15, 0.018), (-0.44, -0.15, 0.022), (0.47, 0.17, 0.013), (-0.62, 0.12, 0.016)):
        g = f.on(x, y + 0.118, z, turn=r.uniform(0, 90), pitch=r.uniform(-20, 20))
        k.store.shift = np.zeros(2)
        turned(k, k.store, g, [(s, 0.0), (s * 1.05, s * 0.5), (s * 0.8, s * 1.1), (0, s * 1.15)], 6, ink("sand", vec(0.74, 0.73, 0.70)) * np.array([0.7, 1, 1.05, 1.1])[:, None], lambda u, t, run: strip("sand", u * 0.3, run * 9), rough=0.2)
    # A wooden scoop in the salt.
    g = f.on(0.50, y + 0.145, 0.02, turn=60, pitch=-12)
    k.tint(k.oak, on_oak(PALE), 0.1)
    tube(k, k.oak, [g.at(0, 0.02, -0.06), g.at(0, 0.03, -0.20)], [0.011, 0.014], n=7)
    turned(k, k.oak, g.on(0, 0.03, 0, pitch=90), [(0.030, -0.07), (0.045, -0.04), (0.050, 0.07), (0.043, 0.07), (0.038, -0.03)], 10, arc=(0, pi))
    g = place(15.62, 0, 7.42, 25)
    block_(k, g)
    cleaver(k, g.on(0.03, 0.70, -0.02, turn=30))


# ------------------------------------------------------------------------------------------------- malt, the count, and roots
def provender(room):
    """In the far corner the malt and the meal, off the floor on timbers."""
    k, r = room.k, room.k.r
    for v in (7.05, 7.65, 8.25, 8.85):
        tree(k, [HOUSE.at(18.58, 0.05, v), HOUSE.at(19.50, 0.05, v)], 0.12, 0.10, TIMBER * 0.8, chip=0.015, ends=True)
    for u in np.linspace(18.66, 19.42, 5):
        plank(k, HOUSE.at(u, 0.115, 6.88), HOUSE.at(u, 0.115, 9.02), 0.165, 0.028, vec(0.19, 0.135, 0.085) * r.uniform(0.85, 1.25))
    tones = (JUTE, JUTE * vec(0.9, 0.95, 1.05), MEALY * 0.85, JUTE * 0.8, JUTE * vec(1.12, 1.05, 0.95))
    for level, vs in enumerate(((7.12, 7.64, 8.16, 8.70), (7.16, 7.69, 8.21, 8.71), (7.42, 7.95, 8.50), (7.66, 8.22))):
        for v in vs:
            lying(k, place(19.05 + r.uniform(-0.03, 0.02) - 0.01 * level, 0.13 + 0.188 * level, v, 180 * (r.random() < 0.45) + r.uniform(-4, 4)), 0.90, 0.53, 0.225, tones[int(r.integers(len(tones)))], dust=MEALY * 0.9 if r.random() < 0.35 else None)
    k.solid(HOUSE, (18.55, 19.55), (6.86, 9.04), (0, 0.92))
    # In front of them one that is open, with the measure in it, and two that came today.
    for v in (7.20, 8.10, 8.90):
        spar(k, HOUSE.at(17.96, 0.025, v), HOUSE.at(18.46, 0.025, v + 0.01), 0.07, 0.05, TIMBER * 0.7, chip=0.01)
    for u in (18.03, 18.21, 18.39):
        plank(k, HOUSE.at(u, 0.062, 7.08 + r.uniform(-0.04, 0.02)), HOUSE.at(u + 0.01, 0.062, 9.00 + r.uniform(-0.03, 0.05)), 0.145, 0.024, vec(0.19, 0.135, 0.085) * r.uniform(0.8, 1.3))
    sack(k, place(18.22, 0.074, 7.50, 80), 0.46, 0.40, 0.66, JUTE * 1.05, open_=("malt", None))
    k.drum(place(18.22, 0, 7.50), 0.25, (0, 0.68))
    g = place(18.20, 0.66, 7.47, 40).on(0, 0, 0, pitch=35)
    k.tint(k.oak, on_oak(vec(0.28, 0.20, 0.12)), 0.1)
    turned(k, k.oak, g, [(0.055, 0.0), (0.06, 0.002), (0.064, 0.10), (0.056, 0.10), (0.052, 0.01)], 12)
    rod(k, g.at(0.06, 0.07, 0), g.at(0.19, 0.085, 0), 0.010, 0.012, vec(0.28, 0.20, 0.12), 6)
    sack(k, place(18.20, 0.074, 8.20, 95), 0.44, 0.34, 0.86, JUTE * vec(0.95, 0.98, 1.0), lean=0.05, mend=3)
    sack(k, place(18.16, 0.074, 8.72, 70), 0.40, 0.34, 0.80, MEALY * 0.9, lean=-0.04, dust=MEALY)
    for v in (8.20, 8.72):
        k.drum(place(18.18, 0, v), 0.24, (0, 0.8))
    spill(k, 18.03, 7.27, 0.27, "malt", vec(0.20, 0.125, 0.055), seed=3, high=0.030)
    strewn(k, 17.95, 7.25, 0.22, 230, vec(0.27, 0.175, 0.08))
    spill(k, 17.95, 8.80, 0.20, "sand", vec(0.42, 0.37, 0.285), high=0.014, seed=4)
    strewn(k, 17.88, 8.78, 0.17, 130, vec(0.46, 0.41, 0.32), (0.001, 0.0035))


@made_of(ASH, PINE)
def stick(k, f, long):
    """A tally, split down its length."""
    k.plain(k.oak, f, (-0.009, 0.009), (-0.006, 0.005), (-long / 2, long / 2), on_oak(PALE * k.r.uniform(0.75, 1.2)), grain=0)
    z = -long / 2 + 0.03
    k.clay.brush = SOOTY
    side, far = k.r.choice([-1, 1]), long * k.r.uniform(0.0, 0.5)
    while z < far:
        k.clay.face([f.at(side * 0.0092, 0.0054, z - 0.0022), f.at(side * 0.0092, 0.0054, z + 0.0022), f.at(side * -0.001, 0.0054, z)], f.y, [(0, 0)] * 3)
        z += k.r.uniform(0.011, 0.021)


@made_of(ELM)
def balance(k, f):
    """A small one for spice and coin, on a foot of wood with iron arms."""
    spar(k, f.at(-0.09, 0.012, 0), f.at(0.09, 0.012, 0), 0.11, 0.024, DRY, chip=0.005)
    k.tint(k.oak, on_oak(DRY), 0.05)
    turned(k, k.oak, f, [(0.022, 0.024), (0.014, 0.05), (0.010, 0.17), (0.015, 0.26), (0.007, 0.30), (0, 0.305)], 8)
    iron(k, [f.at(-0.15, 0.262, 0), f.at(0, 0.278, 0), f.at(0.15, 0.288, 0)], [0.003, 0.0055, 0.003])
    for x, y in ((-0.15, 0.262), (0.15, 0.288)):
        for t in round_about(3):
            line(k, [f.at(x, y, 0), f.at(x + 0.05 * cos(t), y - 0.17, 0.05 * sin(t))], 0.0012, 3)
        turned(k, k.clay, f.on(x, y - 0.17, 0), [(0.0, -0.012), (0.035, -0.008), (0.054, 0.002), (0.052, 0.003), (0.034, -0.005), (0, -0.009)], 12, vec(0.20, 0.13, 0.05))


@made_of(ELM)
def stool(k, f, high=0.47, r=0.165):
    """Three legs and a slice of a trunk."""
    k.tint(k.oak, on_oak(vec(0.10, 0.068, 0.042)), 0.1)
    turned(k, k.oak, f, [(r * 0.96, high - 0.045), (r, high - 0.035), (r * 0.99, high - 0.006), (r * 0.95, high)], 20, rough=0.03, seed=3)
    brush, spot = cell("log")
    s = np.array([1.0, 0.5, 0.0])
    k.store.shift = np.zeros(2)
    turned(k, k.store, f, [(r * 0.95 * e, high - 0.005 * (1 - e)) for e in s], 20, brush * 0.62, discs(f, r, high, s)(spot), rough=0.03, seed=3)
    for a in round_about(3, 0.5):
        rod(k, f.at(r * 1.15 * cos(a), 0, r * 1.15 * sin(a)), f.at(r * 0.5 * cos(a), high - 0.03, r * 0.5 * sin(a)), 0.021, 0.018, DRY * 0.9, 6, ends=False)
    k.drum(f, r, (0, high))


@made_of(SMOKED)
def strongbox(k, f, long=0.72, deep=0.38, high=0.40):
    """What has a lock on it: an old chest of six boards, bound with iron, for the spice and the better knives."""
    r, tone = k.r, vec(0.165, 0.105, 0.062)
    for s in (-1, 1):
        for y, wide in ((0.14, 0.19), (0.30, 0.15)):
            plank(k, f.at(-long / 2, y, s * (deep / 2 - 0.014)), f.at(long / 2, y, s * (deep / 2 - 0.014)), wide, 0.028, tone * r.uniform(0.85, 1.15), up=f.z)
        plank(k, f.at(s * (long / 2 - 0.02), 0.0, 0), f.at(s * (long / 2 - 0.02), high - 0.03, 0), deep - 0.03, 0.032, tone * 0.9, up=f.x)
    for z in (-0.10, 0.10):
        plank(k, f.at(-long / 2 - 0.025, high - 0.012, z), f.at(long / 2 + 0.025, high - 0.008, z), 0.20, 0.028, tone * r.uniform(1.0, 1.2))
    for x in (-long * 0.32, long * 0.32):
        # A strap over the lid and down before it, with the heads of its nails.
        run = [f.at(x, high + 0.006, -deep / 2), f.at(x, high + 0.007, deep / 2 + 0.006), f.at(x, high - 0.05, deep / 2 + 0.010), f.at(x, 0.10, deep / 2 + 0.004)]
        for a, b in zip(run, run[1:]):
            bar(k, k.store, [a, b], 0.032, 0.005, ink("iron"), lambda t, s: strip("iron", t / 2.0, s * 4 + 0.5), up=unit(np.cross(unit(b - a), f.x)), chip=0)
        for y in (0.13, 0.31):
            turned(k, k.clay, f.on(x, y, deep / 2 + 0.008, pitch=90), [(0.007, 0.0), (0.005, 0.005), (0, 0.006)], 6, IRONED)
    bar(k, k.store, [f.at(-0.055, 0.27, deep / 2 + 0.004), f.at(0.055, 0.27, deep / 2 + 0.004)], 0.115, 0.006, ink("iron"), lambda t, s: strip("iron", t / 3.0, s * 3 + 0.5), up=f.z, chip=0.004)
    iron(k, [f.at(0, high + 0.006, deep / 2 - 0.03), f.at(0, high + 0.004, deep / 2 + 0.012), f.at(0, 0.30, deep / 2 + 0.016)], 0.009, 4)
    k.clay.brush = SOOTY * 0.3
    k.clay.face([f.at(x, y, deep / 2 + 0.0085) for x, y in ((-0.005, 0.235), (0.005, 0.235), (0.007, 0.262), (0, 0.270), (-0.007, 0.262))], f.z, [(0, 0)] * 5)


@made_of(ASH, PINE)
def measure(k, f, r, high, tone=vec(0.27, 0.19, 0.11)):
    """One for grain: a board bent round and sewn, with an iron across its mouth so that it is struck off level."""
    k.tint(k.oak, on_oak(tone), 0.08)
    turned(k, k.oak, f, [(r, 0.0), (r * 1.005, high * 0.5), (r, high), (r - 0.010, high), (r - 0.012, 0.012), (0, 0.010)], 20, k.oak.brush * np.array([0.7, 1.0, 1.1, 0.9, 0.5, 0.55])[:, None], lambda u, t, run: np.stack(np.broadcast_arrays(run, u * 1.1), -1), rough=0.012, seed=int(k.r.integers(99)))
    for y in (0.018, high - 0.022):
        turned(k, k.oak, f, [(r + 0.002, y - 0.014), (r + 0.008, y - 0.010), (r + 0.008, y + 0.010), (r + 0.002, y + 0.014)], 20, k.oak.brush * 0.8, lambda u, t, run: np.stack(np.broadcast_arrays(run, u * 1.1), -1))
    iron(k, [f.at(-r, high - 0.004, 0), f.at(r, high - 0.004, 0)], 0.0045, 4)
    line(k, [f.at(-r, high - 0.006, 0), f.at(-r - 0.02, high - 0.03, 0.01), f.at(-r - 0.004, high - 0.06, 0)], 0.0035, 3)


def ringbread(k, f, r):
    """Rye, rolled out flat with a hole in it, and dried on the pole from one baking to the next."""
    q, brush, spot = k.r, *cell("bread")
    form = np.array([(0.26, 0.002), (0.40, -0.006), (0.80, -0.007), (1.0, 0.001), (0.93, 0.009), (0.36, 0.009), (0.26, 0.002)]) * (r, 1)
    k.store.shift = np.zeros(2)
    a = np.linspace(0, 2 * pi, 15)[None]
    wob = 1 + 0.06 * np.sin(a * 2 + q.uniform(0, 6)) + 0.03 * np.sin(a * 5 + q.uniform(0, 6))
    warp = q.uniform(0.004, 0.016) * np.sin(a * 2 + q.uniform(0, 6))
    x, z = form[:, :1] * wob * np.cos(a), form[:, :1] * wob * np.sin(a)
    p = f.o + x[..., None] * f.x + (form[:, 1:] + warp * form[:, :1] / r)[..., None] * f.y + z[..., None] * f.z
    p[:, -1] = p[:, 0]
    t0 = q.uniform(0, 6)
    sheet(k.store, p, spot((x * cos(t0) + z * sin(t0)) / r * 0.9 * q.choice([-1, 1]), -0.52 + 0.40 * (z * cos(t0) - x * sin(t0)) / r), brush * q.uniform(0.55, 0.95) * np.array([0.5, 0.7, 0.9, 1.1, 1, 0.8, 0.5])[:, None, None], loop=True, known=True)


def dips(k, a, b, pairs, long=0.25):
    """Candles as they came from the tallow: in pairs over a stick, by the wick that each two have in common."""
    r = k.r
    rod(k, a, b, 0.009, 0.008, PALE * 0.9, 6)
    run = b - a
    side = unit(np.cross(run, UP))
    for j in range(pairs):
        q = a + run * (0.07 + 0.86 * (j + r.uniform(-0.15, 0.15)) / max(1, pairs - 1))
        if r.random() < 0.12:
            continue
        for s in (-1, 1):
            o, m = q + side * s * 0.013, long * r.uniform(0.85, 1.0)
            lean = side * s * r.uniform(0.0, 0.010) + unit(run) * r.uniform(-0.006, 0.006)
            line(k, [q + UP * 0.010, o - UP * 0.005, o + lean * 0.2 - UP * 0.045], 0.0016, 3, vec(0.42, 0.36, 0.25))
            k.wax.brush = vec(0.60, 0.49, 0.30) * r.uniform(0.75, 1.05)
            tube(k, k.wax, [o + lean * 0.2 - UP * 0.040, o + lean * 0.3 - UP * 0.055, o + lean * 0.6 - UP * (0.04 + m * 0.6), o + lean - UP * (0.04 + m), o + lean - UP * (0.055 + m)], [0.0028, 0.0070, 0.0095, 0.0112, 0.0030], n=5)


@made_of(PINE)
def churn(k, f):
    """For the butter: narrow at the top, with its plunger in it."""
    at = lambda y: 0.145 - 0.040 * y / 0.62
    coopered(k, f, at, 0.62, 13, vec(0.27, 0.195, 0.12), 4, ends=(False, False))
    hoops(k, f, at, (0.06, 0.30, 0.55), 0.022, "wood", 15)
    k.tint(k.oak, on_oak(vec(0.25, 0.18, 0.11)), 0.1)
    lid_ = [(0.112, 0.605), (0.118, 0.622), (0.112, 0.640), (0.030, 0.648), (0.018, 0.640)]
    wide = np.array([e for e, _ in lid_])[:, None]
    turned(k, k.oak, f, lid_, 15, skin=lambda u, t, run: np.stack([wide * np.cos(u * 2 * pi), wide * np.sin(u * 2 * pi)], -1))
    rod(k, f.at(0.0, 0.62, 0), f.at(0.03, 1.02, 0.015), 0.013, 0.012, PALE * 0.9, 7)
    k.drum(f, 0.15, (0, 0.95))


def counter(room):
    """Under the window somebody keeps the count: sticks, a slate, a small balance, and what is left of a meal."""
    k, r = room.k, room.k.r
    f = place(19.55, 0, 5.82, -90)  # X along the wall to the south, Z into the room.
    long, deep, high, tone = 1.55, 0.60, 0.80, vec(0.27, 0.19, 0.115)
    for z in np.linspace(0.13, deep - 0.11, 3):
        plank(k, f.at(-long / 2 + r.uniform(-0.02, 0.02), high - 0.022, z), f.at(long / 2 + r.uniform(-0.02, 0.02), high - 0.022, z), 0.185, 0.044, tone * r.uniform(0.92, 1.22))
    for x in (-long / 2 + 0.16, long / 2 - 0.16):
        for z in (0.10, deep - 0.09):
            spar(k, f.at(x, 0, z + 0.03 * np.sign(z - 0.3)), f.at(x, high - 0.044, z), 0.07, 0.07, tone * 0.6, up=f.x, chip=0.01, cut=0.4)
        spar(k, f.at(x, high - 0.085, 0.06), f.at(x, high - 0.085, deep - 0.04), 0.06, 0.08, tone * 0.6, chip=0.008)
        spar(k, f.at(x, 0.17, 0.08), f.at(x, 0.17, deep - 0.06), 0.05, 0.06, tone * 0.6, chip=0.008)
    k.solid(f, (-long / 2, long / 2), (0, deep), (0, high))
    top = f.on(0, high, 0)
    for j in range(9):
        stick(k, top.on(-0.50 + 0.035 * (j % 3) + r.uniform(-0.01, 0.01), 0.008 + 0.012 * (j // 3), 0.33 + 0.02 * r.normal(), turn=r.uniform(-9, 9)), 0.24 * r.uniform(0.8, 1.1))
    for x, z, t in ((-0.28, 0.42, 40), (-0.22, 0.30, 100), (0.02, 0.50, 75)):
        stick(k, top.on(x, 0.007, z, turn=t), 0.20)
    balance(k, top.on(0.36, 0, 0.27, turn=-14))
    crock(k, top.on(0.02, 0, 0.16), 0.055, 0.10, "squat", "none")
    mug(k, top.on(-0.05, 0, 0.36), 0.040, 0.11, vec(0.13, 0.085, 0.05))
    bowl(k, top.on(0.63, 0, 0.42), 0.085, 0.045, vec(0.26, 0.18, 0.105))
    # Half a loaf of rye and bran, set down on its foot, and a slice of it.
    brush, spot = cell("bread")
    k.store.shift = np.zeros(2)
    form, seed = np.array([(0.100, 0.0), (0.122, 0.016), (0.124, 0.042), (0.106, 0.070), (0.066, 0.088), (0.0, 0.094)]), int(r.integers(1 << 20))
    edge = np.concatenate([form * (-1, 1), form[-2::-1]])
    edge[:, 0] *= 1 + 0.07 * noise(np.stack([edge[:, 0] * 11, edge[:, 1] * 9, 0 * edge[:, 0]], 1), seed)
    inner = (0, 0.040) + (edge - (0, 0.040)) * (0.93, 0.89)
    n_ = len(edge)
    for g, thick in ((top.on(0.15, 0.0, 0.40, turn=24), None), (top.on(0.265, 0.014, 0.545, turn=-38, pitch=-90), 0.014)):
        if thick is None:
            turned(k, k.store, g, form, 20, brush * np.linspace(0.80, 1.25, len(form))[:, None] * vec(0.95, 1.0, 1.10), lambda u, t, run: spot(np.cos(u * pi) * (1 - 0.8 * t) * 0.95, 0.06 + 0.9 * np.sin(u * pi) * (1 - 0.8 * t)), arc=(pi, 2 * pi), rough=0.07, seed=seed)
        else:
            for q, s in zip(edge, edge[1:]):
                k.clay.brush = vec(0.155, 0.090, 0.048)
                k.clay.face([g.at(*q, -thick), g.at(*s, -thick), g.at(*s, 0), g.at(*q, 0)], g.way(*(q + s - (0, 0.07)), 0), [(0, 0)] * 4)
        # The cut: the crust round it, and the crumb within, a little sunk since.
        put(k.store, [g.at(*e, 0.0) for e in edge] + [g.at(x_, max(y_, 0.004), -0.002) for x_, y_ in inner], np.broadcast_to(g.z, (2 * n_, 3)), spot(np.r_[edge[:, 0], inner[:, 0]] / 0.13, np.r_[np.full(n_, 0.5), np.full(n_, 0.35)]), brush * 0.75, [e for i in range(n_ - 1) for e in ((i, n_ + i + 1, i + 1), (i, n_ + i, n_ + i + 1))])
        put(k.store, [g.at(x_, max(y_, 0.004), -0.002) for x_, y_ in inner] + [g.at(0, 0.040, -0.004)], np.broadcast_to(g.z, (n_ + 1, 3)), spot(np.r_[inner[:, 0] / 0.13, 0], np.r_[-0.96 + 9.0 * inner[:, 1], -0.5]), brush, [((i + 1) % n_, i, n_) for i in range(n_)])
    for _ in range(22):
        k.clay.brush = vec(0.36, 0.26, 0.15) * r.uniform(0.5, 1.1)
        h, e = top.on(0.13 + r.normal() * 0.06, 0.002, 0.33 + r.normal() * 0.04, turn=r.uniform(0, 360)), r.uniform(0.001, 0.004)
        k.clay.face([h.at(-e, 0, -e), h.at(e, e * 0.6, -e), h.at(0, e, e)], UP, [(0, 0)] * 3)
    candle(room, top.on(-0.62, 0, 0.44), 60_000, high=0.075)
    stool(k, place(18.45, 0, 5.72, 30))
    strongbox(k, f.on(-0.22, 0, 0.30, turn=3))
    crock(k, f.on(0.42, 0, 0.27), 0.12, 0.26, "jar", "none")


def sand_boxes(room):
    """Roots laid down in sand along the far wall, each kind by itself, with boards in front that lift out."""
    k, r = room.k, room.k.r
    f = place(18.35, 0, 10.88, 180)  # X to the west, Z into the room.
    tone, deep, high = vec(0.170, 0.135, 0.100), 0.68, 0.50
    for n, (x, long, kinds, count) in enumerate(((0.0, 1.55, ("carrot", "parsnip"), 27), (1.68, 1.45, ("turnip", "carrot"), 24))):
        g = f.on(x, 0, 0)
        for a in (0.035, long - 0.035):
            for z in (0.04, deep - 0.035):
                spar(k, g.at(a, 0, z), g.at(a, high + 0.07, z), 0.07, 0.07, tone * 0.7, up=g.z, chip=0.008)
        rows = [(0.03 + (high - 0.03) * j / 3, 0.03 + (high - 0.03) * (j + 1) / 3) for j in range(3)]
        for a, b in rows:
            for z in (0.02, deep):
                plank(k, g.at(-0.02, (a + b) / 2, z), g.at(long + 0.02, (a + b) / 2 + r.uniform(-0.004, 0.004), z), 0.026, b - a - r.uniform(0.006, 0.014), tone * r.uniform(0.75, 1.35))
            for e in (0.01, long - 0.01):
                plank(k, g.at(e, (a + b) / 2, 0.03), g.at(e, (a + b) / 2, deep - 0.01), 0.026, b - a - 0.008, tone * r.uniform(0.75, 1.3))

        # The sand is highest at the back, and where somebody has dug it has slid.
        def top(a, b):
            q = np.stack(np.broadcast_arrays(a * 4.0, 0 * a * b, b * 4.0), -1)
            return 0.455 - 0.10 * b / deep + 0.016 * noise(q.reshape(-1, 3), 60 + n).reshape(q.shape[:-1]) + 0.005 * noise(q.reshape(-1, 3) * 3.1, 70 + n).reshape(q.shape[:-1]) + 0.007 * np.sin(a * 2 * pi / 0.105 + 1.5 * np.sin(b * 9)) - 0.14 * np.exp(-(((a - long * 0.72) / 0.22) ** 2 + ((b - deep * 0.66) / 0.18) ** 2))

        xs, zs = np.linspace(0.02, long - 0.02, 23)[None], np.linspace(0.03, deep - 0.015, 9)[:, None]
        y = top(xs, zs)
        k.store.shift = vec(r.uniform(), 0)
        sheet(k.store, g.o + (xs + 0 * zs)[..., None] * g.x + y[..., None] * g.y + (zs + 0 * xs)[..., None] * g.z, strip("sand", xs * 1.1 + 0.13 * n + 0 * zs, 1.0 * np.arange(len(zs))[:, None] + 0 * xs), ink("sand", vec(0.255, 0.212, 0.155)) * (0.92 + 2.6 * (y - 0.40))[..., None], out=UP)
        # They lie in the sand in layers. Of the uppermost one sees a shoulder here and there, and where somebody has dug they lie bare.
        for j in range(count):
            # Row by row, a hand between them, as they came from the field.
            b = (0.20, 0.36, 0.52)[j % 3] + r.uniform(-0.015, 0.015)
            a = 0.16 + 0.105 * (j // 3) * long / 1.45 + r.uniform(-0.012, 0.012)
            if r.random() < 0.40:
                a, b = long * 0.72 + r.normal() * 0.13, deep * 0.62 + r.normal() * 0.09
            a, b = min(max(a, 0.14), long - 0.14), min(max(b, 0.15), deep - 0.13)
            h = float(top(np.array([a]), np.array([b]))[0])
            kind = kinds[0] if a < long * 0.55 + 0.1 * r.normal() else kinds[1]
            bare = np.exp(-(((a - long * 0.72) / 0.22) ** 2 + ((b - deep * 0.64) / 0.16) ** 2))
            if kind in ("carrot", "parsnip"):
                q = g.on(a, h + 0.010 * bare + 0.005, b, turn=180 + r.normal() * (7 + 30 * bare), pitch=84 + r.normal() * 4)
                q = q.on(0, -0.10, 0)
            else:
                q = g.on(a + 0.02 * r.normal(), h - 0.066 + 0.040 * bare, b + 0.02 * r.normal(), turn=r.uniform(0, 360), pitch=r.uniform(-16, 16) * (1 + 3 * bare))
            rootlet(k, q, kind)
        k.solid(g, (-0.02, long + 0.02), (0, deep), (0, high + 0.05))
    # Some that were dug for today's pot, in a basket before them.
    g = place(17.55, 0, 9.86, 15)
    basket(k, g, 0.23, 0.25, full=lambda h, s: [rootlet(k, h.on(s * 0.6 * cos(j * 2.4) * np.sqrt(j / 11), 0.04 + 0.035 * (j < 5), s * 0.6 * sin(j * 2.4) * np.sqrt(j / 11), turn=j * 75, pitch=78 + r.uniform(-14, 14)), ("carrot", "parsnip", "turnip", "carrot")[j % 4]) for j in range(11)])
    k.drum(g, 0.24, (0, 0.3))
    spill(k, 17.1, 10.02, 0.30, "sand", None, seed=6)


# ------------------------------------------------------------------------------------------------- what the boatmen left
@made_of(ASH)
def oar(k, a, b, blade=0.62, tone=vec(0.25, 0.175, 0.105)):
    """From its handle to the tip of its blade. A band of leather is where it lies in the crutch."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    way, long = unit(b - a), np.linalg.norm(b - a)
    k.tint(k.oak, on_oak(tone), 0.1)
    c, stop = k.oak.brush.copy(), long - blade
    tube(k, k.oak, [a, a + way * 0.13, a + way * 0.15, a + way * 0.9, a + way * stop], [0.016, 0.017, 0.027, 0.029, 0.022], c, 8)
    side = unit(np.cross(way, UP if abs(way[1]) < 0.95 else vec(1, 0, 0)))
    out = np.cross(side, way)
    form = ((-0.05, 0.020, 0.020), (0.12, 0.032, 0.018), (0.3, 0.055, 0.013), (0.6, 0.066, 0.010), (0.9, 0.068, 0.007), (1.0, 0.058, 0.004))
    s = np.array([-1, -0.35, 0.0, 0.35, 1])
    shade = np.array([0.8, 0.9, 1, 1.1, 1.1, 0.95])[:, None, None]
    for e in (1, -1):
        p = np.array([[a + way * (stop + blade * t) + side * j * w + out * e * h * (1 - abs(j) ** 1.5 * 0.9) for j in s] for t, w, h in form])
        sheet(k.oak, p, np.stack(np.broadcast_arrays(s[None] * 0.06, -np.array([t for t, *_ in form])[:, None] * blade), -1), c * shade, out=out * e)
    at = a + way * 0.72
    k.store.shift = np.zeros(2)
    tube(k, k.store, [at, at + way * 0.20], 0.0315, ink("hide", vec(0.13, 0.075, 0.04)), 8, lambda u, run: strip("hide", run, u))
    return at


def peg(k, w, x, y, long=0.14):
    rod(k, w.at(x, y, -0.02), w.at(x, y + long * 0.16, long), 0.015, 0.011, DRY, 6)


def fell(k, f, rows, colour, inside=None, fine=(20, 30), seed=0, mud=0.0, tile=2.0, band=None):
    """A cloth that `drape` has let fall, seen from both sides."""
    q = drape.finer(rows, *fine)
    n = np.cross(np.gradient(q, axis=1), np.gradient(q, axis=0))
    n *= (1 if n[..., 2].sum() > 0 else -1) / np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
    s, t = np.meshgrid(np.linspace(0, 1, fine[1]), np.linspace(0, 1, fine[0]))
    across, down = np.linalg.norm(np.diff(q, axis=1), axis=2).sum(1).max(), np.linalg.norm(np.diff(q, axis=0), axis=2).sum(0).max()
    uv = np.stack([s * across, t * down], -1) * tile
    spots = lambda by, e: noise(np.stack([s * by, t * by, 0 * s + e], -1).reshape(-1, 3), 70 + seed).reshape(s.shape)
    worn = 1 + 0.16 * spots(4, 0.5) + 0.10 * spots(11, 2.5)
    dirt = np.clip((t - (1 - mud) + 0.10 * spots(5, 4.5) + 0.05 * spots(15, 6.5)) / max(mud, 1e-3) * 1.4, 0, 1)[..., None] * 0.7 if mud else 0.0
    for side, c in ((1, colour), (-1, colour if inside is None else inside)):
        k.tint(k.sacking, c, 0.03)
        c = k.sacking.brush * worn[..., None]
        if band is not None:
            edge = ((t > 0.93) & (t < 0.985))[..., None]
            c = np.where(edge, c * 0.5 + k.sacking.brush * band * 0.5, c)
        c = c + (MUD * np.mean(k.sacking.brush) / 0.12 - c) * dirt if mud else c
        p = q + n * 0.0016 * side
        sheet(k.sacking, f.o + p[..., :1] * f.x + p[..., 1:2] * f.y + p[..., 2:] * f.z, uv, c, out=f.z * side)


def coat(k, f, tone):
    """A mantle of frieze on a peg, held by the loop in its neck, with mud at its hem and a piece sewn on. `f` is on the wall itself, where
    the peg goes in, and the board of the pegs is behind it."""
    rows = drape.cloak(5, long=1.02, hem=1.7, neck=0.38, out=0.095, back=0.0, rail=(-0.10, 0.030, 0.062), thick=0.030, bend=0.40)
    fell(k, f, rows, tone, tone * vec(1.5, 1.45, 1.3), (18, 29), 5, 0.14)
    line(k, [f.at(-0.012, -0.004, 0.100), f.at(-0.004, 0.016, 0.098), f.at(0.008, 0.014, 0.098), f.at(0.014, -0.006, 0.100)], 0.004, 4, tone * 2)


def patch(k, spots, way, tone):
    """A piece sewn on, by its corners: lower left, lower right and the two upper."""
    brush, spot = cell("patch", tone)
    k.store.shift, k.store.brush = np.zeros(2), brush
    k.store.face(spots, way, [spot(x * 0.97, y * 0.97) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))])


def boots(k, f):
    """Turned shoes that reach up the calf, tied together by a thong over the peg. They have been wet and dried many times."""
    for e, drop in ((-1, 0.0), (1, 0.045)):
        g = f.on(e * 0.062, -0.13 - drop, 0.035, turn=e * 22, pitch=4, roll=-e * 5)
        line(k, [f.at(0, 0.022, 0.0), f.at(e * 0.022, -0.02, 0.012), g.at(0, 0.012, -0.045), g.at(0, -0.02, -0.056)], 0.0032, 3, vec(0.12, 0.075, 0.045))
        pts = [g.at(0, 0, 0), g.at(0.002, -0.035, 0.002), g.at(0, -0.075, 0), g.at(-0.003, -0.115, 0.002), g.at(0, -0.150, -0.002), g.at(0.002, -0.185, 0.002), g.at(0, -0.215, 0.0), g.at(0, -0.245, 0.006), g.at(0, -0.285, 0.026), g.at(0, -0.318, 0.062), g.at(0, -0.345, 0.105), g.at(0, -0.365, 0.145), g.at(0, -0.374, 0.166)]
        tone = vec(0.115, 0.070, 0.042)
        tube(k, k.store, pts, [0.059, 0.056, 0.060, 0.051, 0.056, 0.046, 0.050, 0.046, 0.047, 0.044, 0.041, 0.034, 0.012], ink("hide", tone) * np.array([1.1, 1, 1.05, 0.8, 1.05, 0.75, 1.0, 0.8, 0.95, 1, 1, 0.9, 0.8])[:, None, None], 12, lambda u, run: strip("hide", u * 0.20, run * 8), up=g.x, flat=0.82, ends=False)
        # The sole, and the dark that one looks into.
        tube(k, k.store, [g.at(0, -0.300, -0.030), g.at(0, -0.338, 0.012), g.at(0, -0.372, 0.066), g.at(0, -0.396, 0.120), g.at(0, -0.402, 0.158)], [0.020, 0.034, 0.033, 0.036, 0.018], ink("hide", tone * 0.55), 8, lambda u, run: strip("hide", run, u), up=g.y, flat=0.25)
        turned(k, k.clay, g, [(0.0, -0.07), (0.046, -0.05), (0.056, 0.0)], 12, SOOTY * 0.35, oval=0.82)


def trap(k, f, r, long):
    """A willow trap for eels, hung by its tail: rods from end to end that rows of osier hold apart, a mouth, and the funnel within, where
    they get in and not out."""
    line(k, [f.at(0, 0.10, 0), f.at(0.004, 0.02, 0), f.at(0, -0.03, 0)], 0.006, 4)
    q, seed = k.r, int(k.r.integers(1 << 20))
    t = np.array([0.0, 0.05, 0.22, 0.45, 0.66, 0.84, 0.93, 1.0])
    wide = np.interp(t, [0, 0.05, 0.22, 0.45, 0.66, 0.84, 0.93, 1.0], [0.020, 0.026, 0.060, 0.098, 0.115, 0.100, 0.082, 0.118]) * r / 0.115
    place_ = lambda a, j, e=0.0: f.at((wide[j] + e) * cos(a) * (1 + 0.05 * sin(2 * a + seed)), -long * t[j], (wide[j] + e) * sin(a) * 0.90)
    n = 18
    for i in range(n):
        a = 2 * pi * i / n + q.uniform(-0.05, 0.05)
        if i == 4:
            continue  # It is broken out.
        pts = [place_(a + 0.03 * sin(j * 1.7 + i), j) for j in range(len(t))]
        k.clay.brush = vec(0.30, 0.195, 0.105) * q.uniform(0.55, 1.25)
        front = sin(a) > -0.25
        for u, v in zip(pts, pts[1:]):
            d = np.cross(v - u, f.z)
            d = d / max(np.linalg.norm(d), 1e-9) * 0.0042
            # Half a rod is two faces that lean away from each other, and the far ones are seen from within.
            if front:
                ridge = f.way(cos(a), 0, sin(a)) * 0.0035
                k.clay.face([u - d, u + ridge, v + ridge, v - d], f.way(cos(a), 0, sin(a)) - d * 120, [(0, 0)] * 4)
                k.clay.face([u + ridge, u + d, v + d, v + ridge], f.way(cos(a), 0, sin(a)) + d * 120, [(0, 0)] * 4)
            else:
                k.clay.face([u - d, u + d, v + d, v - d], f.z, [(0, 0)] * 4)
    for j, rows in ((1, 2), (2, 2), (3, 3), (4, 3), (5, 2), (7, 3)):
        for e in range(rows):
            tone = vec(0.27, 0.175, 0.090) * q.uniform(0.7, 1.2)
            pts = [place_(2 * pi * i / 14 + 0.2 * e, j, 0.004 + 0.002 * (i % 2)) + UP * (0.0085 * e - 0.008) for i in range(15)]
            line(k, pts, 0.0052, 3, tone, False)
    # The funnel in its mouth.
    for i in range(10):
        a = 2 * pi * i / 10
        u, v = f.at(0.095 * cos(a), -long * 0.985, 0.088 * sin(a)), f.at(0.026 * cos(a), -long * 0.70, 0.024 * sin(a))
        twines(k, [[u, v]], 0.006, f.z, vec(0.17, 0.105, 0.055))


def sail(k, f, long):
    """A sail barked brown, rolled on its yard and lashed. X is along it."""
    n, r = 15, k.r
    ties = np.linspace(-long / 2 + 0.16, long / 2 - 0.16, 6)
    x = np.unique(np.concatenate([[-long / 2, long / 2, -long / 2 + 0.05, long / 2 - 0.05], ties, ties - 0.08, ties + 0.08, (ties[1:] + ties[:-1]) / 2]))[:, None]
    a, tied = np.linspace(0, 2 * pi, n + 1)[None], np.min([np.abs(x - t) for t in ties], axis=0)
    ease = np.clip(tied / 0.17, 0, 1) ** 0.6
    q = np.stack(np.broadcast_arrays(np.cos(a) * 1.5, x * 3.0, np.sin(a) * 1.5), -1).reshape(-1, 3)
    ruck = noise(q, 31).reshape(len(x), -1)
    ridge = np.cos(5 * a + 1.1 * np.sin(x * 2.3)) * 0.5 + np.cos(3 * a - 2.5 * x) * 0.5
    m = (0.078 + 0.045 * ease) * (1 + 0.16 * ruck + (0.05 + 0.07 * (1 - ease)) * ridge) * np.where(np.abs(x) > long / 2 - 0.02, 0.8, 1.0)
    y = m * np.sin(a) * 0.92 - 0.022 * ease
    p = f.o + (x + 0 * a)[..., None] * f.x + y[..., None] * f.y + (m * np.cos(a))[..., None] * f.z
    p[:, -1] = p[:, 0]
    k.tint(k.sacking, vec(0.205, 0.118, 0.072), 0.04)
    c = k.sacking.brush * (0.92 + 0.22 * ridge + 0.25 * ruck)[..., None]
    c[:, -1] = c[:, 0]
    sheet(k.sacking, p, np.stack(np.broadcast_arrays(a * 0.09, x * 0.7), -1), c, loop=True)
    rod(k, f.at(-long / 2 - 0.22, -0.01, 0), f.at(long / 2 + 0.20, -0.01, 0), 0.030, 0.026, DRY, 8)
    for t in ties:
        for d in (0.0,):
            line(k, [f.at(t + d + 0.012 * sin(e), 0.090 * sin(e), 0.094 * cos(e)) for e in np.linspace(0, 2 * pi, 11)], 0.011, 4, vec(0.34, 0.27, 0.17))


def twines(k, runs, wide, way, tone):
    """Twine as ribbons, which is enough for what is no thicker than a straw: for each run its places."""
    for run in runs:
        k.clay.brush = np.asarray(tone) * k.r.uniform(0.75, 1.2)
        for a, b in zip(run, run[1:]):
            d = np.cross(b - a, way)
            d = d / max(np.linalg.norm(d), 1e-9) * wide / 2
            k.clay.face([a - d, a + d, b + d, b - d], way, [(0, 0)] * 4)


def netting(k, f, high=1.16, wide=0.21, tone=vec(0.155, 0.095, 0.058)):
    """A net hung up by its head over a peg at the origin of `f`, so that it has closed like a curtain. One sees the wall through it. It has
    wooden floats, and a tear that somebody has mended with paler twine."""
    r, rows, cols, seed = k.r, 25, 10, int(k.r.integers(1 << 20))

    def spot(i, j):
        t, s = j / rows, (i + 0.5 * (j % 2)) / cols * 2 - 1 - 0.5 / cols
        b = noise([(s * 2.0, t * 3.5, 1.5), (s * 2.0 + 9, t * 3.5, 4.5)], seed)
        out = 0.022 + wide * min(1.0, t * 1.9) ** 0.62 * (1 - 0.10 * t)
        x = s * out + 0.020 * b[0] * min(1, 3 * t)
        z = 0.030 + 0.030 * t + (0.034 * np.sin(s * 8.5 + 1.2 * t) + 0.014 * b[1]) * min(1, 2.5 * t) + 0.03 * (1 - t)
        return f.at(x, 0.01 - high * t - 0.018 * (1 - s * s) * t * 3 * (0.4 + b[1] * 0.3), max(z, 0.012))

    for side in (0, 1):
        for i in range(cols + 1):
            run = [spot(i - (side if j % 2 else 0), j) for j in range(rows + 1)]
            mend = side == 1 and i in (6, 7)
            twines(k, [run[:14], run[13:18], run[17:]] if mend else [run], 0.0034, f.z, tone)
    twines(k, [[spot(6 + e, j) for j in range(12, 18)] for e in (0, 0.5, 1)], 0.0036, f.z, vec(0.42, 0.34, 0.22))
    line(k, [spot(i, 0) + f.z * 0.01 for i in range(0, cols + 1, 2)], 0.008, 4, tone * 1.3)
    line(k, [spot(0, j) for j in range(0, rows + 1, 2)], 0.0045, 4, tone * 1.6)
    for j in range(5, rows, 4):
        g = f.on()
        g.o = spot(0, j) + f.z * 0.008
        g = g.on(0, 0, 0, roll=r.uniform(-20, 20))
        k.tint(k.oak, on_oak(vec(0.27, 0.19, 0.12)), 0.15)
        turned(k, k.oak, g, [(0.0, -0.034), (0.015, -0.032), (0.021, -0.012), (0.021, 0.012), (0.015, 0.032), (0.0, 0.034)], 8)


def heap(k, f, tone=vec(0.085, 0.056, 0.036)):
    """The rest of the nets, as they were dropped, wet."""
    r = k.r
    mound(k, f, (0.36, 0.25), 0.17, "net", tone, rough=0.045, n=18, rings=5)
    for j in range(11):
        a, b = r.uniform(0, 2 * pi), r.uniform(0.9, 2.2)
        pts = []
        for t in np.linspace(-1, 1, 9):
            x, z = 0.33 * t * cos(a) + 0.10 * sin(b * t * 3 + j), 0.23 * t * sin(a) + 0.08 * cos(b * t * 4 + j)
            e = min(1.0, hypot(x / 0.36, z / 0.25))
            pts.append(f.at(x, max(0.17 * (1 - e) ** 1.15 + 0.020 + 0.012 * sin(9 * t + j), 0.006), z))
        line(k, pts, r.uniform(0.0035, 0.007), 3, tone * r.uniform(1.3, 2.6))
    for j in range(6):
        g = f.on(0.30 * cos(j * 2.1), 0.035 + 0.02 * (j % 3), 0.20 * sin(j * 2.1), turn=j * 50, pitch=90)
        k.tint(k.oak, on_oak(vec(0.27, 0.19, 0.12)), 0.15)
        turned(k, k.oak, g, [(0.0, -0.034), (0.015, -0.032), (0.021, -0.012), (0.021, 0.012), (0.015, 0.032), (0.0, 0.034)], 8)


def anchor(k, f):
    """A small one with four flukes, for holding a skiff, on its side."""
    g = f.on(0, 0.165, 0, pitch=78)
    iron(k, [g.at(0, 0, 0), g.at(0, 0.62, 0)], [0.020, 0.014], 7)
    iron(k, [g.at(0.04 * cos(t), 0.66 + 0.04 * sin(t), 0) for t in np.linspace(0, 2 * pi, 11)], 0.008, 5, False)
    for j in range(4):
        h = g.on(0, 0, 0, turn=90 * j + 45)
        iron(k, [h.at(0, 0.02, 0), h.at(0.10, -0.005, 0), h.at(0.17, 0.07, 0), h.at(0.20, 0.17, 0)], [0.016, 0.014, 0.012, 0.006], 6)
        k.store.shift, k.store.brush = np.zeros(2), ink("iron")
        for e in (1, -1):
            k.store.face([h.at(0.195, 0.185, 0.0), h.at(0.172, 0.09, -0.035), h.at(0.172 - e * 0.004, 0.085, 0), h.at(0.172, 0.09, 0.035)], h.x * e, strip("iron", [0.1, 0.2, 0.2, 0.3], [0.2, 0.8, 0.5, 0.2]))
    line(k, [g.at(0.02, 0.70, 0), g.at(0.06, 0.80, 0.06), g.at(0.16, 0.78, 0.12), g.at(0.24, 0.66, 0.14), g.at(0.2, 0.50, 0.15)], 0.012, 5)


def pledges(room):
    """What the boatmen have left until they can pay. Each has the stick of its owner tied to it."""
    k, w = room.k, room.w["end"]
    for a, b in (((19.34, 2.62, 10.72), (18.75, 0.02, 10.20)), ((19.38, 2.55, 10.55), (18.98, 0.02, 9.98)), ((19.42, 2.70, 10.35), (19.10, 0.02, 9.72))):
        tally(k, oar(k, HOUSE.at(*a), HOUSE.at(*b)))
    # And a boat hook.
    a, b = HOUSE.at(19.28, 2.86, 10.84), HOUSE.at(18.52, 0.0, 10.34)
    rod(k, b, a, 0.021, 0.018)
    way = unit(a - b)
    iron(k, [a - way * 0.10, a + way * 0.07], [0.021, 0.004], 6)
    iron(k, [a - way * 0.02, a + way * 0.02 - w.f.x * 0.045, a - way * 0.045 - w.f.x * 0.065], [0.010, 0.009, 0.004], 5)
    k.solid(HOUSE, (18.62, 19.55), (9.74, 10.90), (0, 2.6))
    # A board of pegs over the boxes.
    x0, x1 = w.at(18.2), w.at(15.0)
    plank(k, w.f.at(x0, 1.93, 0.045), w.f.at(x1, 1.93, 0.045), 0.030, 0.13, vec(0.17, 0.115, 0.07))
    xs = np.linspace(x0 + 0.16, x1 - 0.14, 8)
    for x in xs:
        peg(k, w.f, x, 1.94)
    hung(k, w.f, xs[0], 1.95, 0.17, 5, 0.014, out=0.095)
    tally(k, w.f.at(xs[0] + 0.09, 1.80, 0.15))
    coat(k, w.f.on(xs[1], 1.962, 0), vec(0.150, 0.112, 0.080))
    tally(k, w.f.at(xs[1] + 0.03, 1.93, 0.16))
    k.pulley(w.f.on(xs[2] + 0.06, 1.84, 0.10), 0.085, on_oak(vec(0.19, 0.125, 0.075)))
    line(k, [w.f.at(xs[2], 1.95, 0.10), w.f.at(xs[2] + 0.06, 1.84, 0.10)], 0.008)
    k.pulley(w.f.on(xs[3] - 0.04, 1.80, 0.10, turn=12), 0.070, on_oak(vec(0.15, 0.10, 0.06)))
    line(k, [w.f.at(xs[3], 1.95, 0.10), w.f.at(xs[3] - 0.04, 1.80, 0.10)], 0.008)
    netting(k, w.f.on(xs[4], 1.965, 0.045))
    trap(k, w.f.on(xs[5], 1.86, 0.17), 0.115, 0.66)
    boots(k, w.f.on(xs[6], 1.955, 0.075))
    tally(k, w.f.at(xs[6] + 0.02, 1.90, 0.17))
    hung(k, w.f, xs[7], 1.95, 0.16, 5, 0.014, vec(0.20, 0.145, 0.085), out=0.10)
    # Over them, on two brackets, a sail.
    for x in (x0 + 0.35, x1 - 0.35):
        spar(k, w.f.at(x, 2.30, 0.0), w.f.at(x, 2.33, 0.36), 0.06, 0.06, DRY * 0.8, chip=0.008)
        spar(k, w.f.at(x, 1.985, 0.012), w.f.at(x, 2.305, 0.262), 0.055, 0.055, DRY * 0.8, up=w.f.z, chip=0.006)
    sail(k, w.f.on((x0 + x1) / 2, 2.475, 0.20), x1 - x0 - 0.1)
    # What a boat is moored with, laid down on the floor.
    coil(k, place(16.75, 0, 9.77, 40), 0.25, 7, 0.021, vec(0.22, 0.155, 0.09))
    line(k, [HOUSE.at(16.55, 0.10, 9.62), HOUSE.at(16.42, 0.03, 9.50), HOUSE.at(16.33, 0.021, 9.36), HOUSE.at(16.38, 0.021, 9.22)], 0.020, 5, vec(0.22, 0.155, 0.09), True)
    heap(k, place(15.70, 0, 9.90, 12))
    anchor(k, place(15.10, 0, 9.98, 160))


# ------------------------------------------------------------------------------------------------- what hangs, and the rest
def aloft(room):
    """What hangs, out of the way of the rats: hams and bacon along the girder, fish on poles, onions by the door to the kitchen."""
    k, r, high = room.k, room.k.r, room.high
    low = high - 0.45
    for v, side, kind in ((2.25, -1, "ham"), (2.72, -1, "cloth"), (3.20, -1, "ham"), (2.45, 1, "flitch"), (4.35, -1, "ham"), (4.82, -1, "ham"), (4.55, 1, "cloth"), (6.55, -1, "flitch"), (6.95, 1, "ham"), (8.05, -1, "ham"), (8.45, -1, "cloth"), (8.95, -1, "ham"), (8.30, 1, "ham"), (8.85, 1, "flitch")):
        # Iron hooks driven into the side of the girder.
        g = place(MID + side * 0.135, low + 0.05 + r.uniform(0, 0.06), v, 90 * side)
        iron(k, [g.at(0, 0, -0.02), g.at(0, 0.0, 0.06), g.at(0, -0.022, 0.085), g.at(0, -0.018, 0.108), g.at(0, 0.012, 0.118)], 0.0065)
        p = g.at(0, -0.020, 0.094)
        if kind == "flitch":
            flitch(k, p, 90 * side + r.uniform(-25, 25) + 180 * (v > 8), r.uniform(0.66, 0.80), r.uniform(0.26, 0.33))
        else:
            ham(k, p, r.uniform(0.52, 0.66), r.uniform(0.112, 0.142), 90 * side + (r.uniform(-55, 55) if r.random() < 0.7 else r.uniform(70, 290)), r.uniform(0.25, 1.0), cloth=kind == "cloth")
    # Fish in pairs over two poles, by their tails.
    for v in (4.05, 4.62):
        a, b = HOUSE.at(13.55, high - 0.33, v), HOUSE.at(15.35, high - 0.35, v + 0.02)
        k.tint(k.oak, on_oak(DRY), 0.08)
        tube(k, k.oak, [a, (a + b) / 2 - UP * 0.012, b], 0.019, n=6)
        for e in (0.10, 0.90):
            q = a + (b - a) * e
            guard(k, q + UP * 0.13)
            line(k, [q + UP * 0.33, q + UP * 0.02 + HOUSE.z * 0.022, q - UP * 0.022, q + UP * 0.02 - HOUSE.z * 0.022, q + UP * 0.33], 0.006, 4)
        for j in range(7):
            q = a + (b - a) * (0.17 + 0.106 * j + r.uniform(-0.01, 0.01))
            if j == 5 and v > 4.3:
                continue
            for s in (-1, 1):
                # It is drawn from its neck up to its tail at the pole.
                long, h = r.uniform(0.42, 0.68), place(0, 0, 0)
                h.x = unit(UP - HOUSE.z * s * 0.10)
                h.z = unit(HOUSE.x * r.choice([-1, 1]) + HOUSE.z * r.uniform(-0.45, 0.45))
                h.z = unit(h.z - h.x * (h.z @ h.x))
                h.y = np.cross(h.z, h.x)
                h.o = q + HOUSE.z * s * (0.034 + 0.10 * long) - UP * (long - 0.035)
                cod(k, h, long, long * r.uniform(0.145, 0.215), r.uniform(0.03, 0.07))
            line(k, [q + HOUSE.z * 0.035 - UP * 0.03, q + UP * 0.022, q - HOUSE.z * 0.035 - UP * 0.03], 0.004, 3)
    # Onions, garlic and herbs on nails in the joists, where the cooks can reach them without a stool.
    skins = dict(onion=(vec(0.42, 0.245, 0.110), 0.048), red=(vec(0.165, 0.072, 0.062), 0.045), garlic=(vec(0.52, 0.45, 0.37), 0.034))
    for u, v, count, kind in ((15.05, 10.30, 11, "onion"), (14.95, 9.55, 10, "red"), (15.35, 9.75, 12, "onion"), (12.95, 9.55, 10, "garlic"), (13.0, 10.35, 8, "red"), (15.62, 10.15, 8, "garlic")):
        onions(k, hook(k, HOUSE.at(u, high - 0.14, v), 0.24), count, *skins[kind])
    for u, v, tone in ((13.45, 9.15, vec(0.15, 0.16, 0.075)), (13.75, 9.2, vec(0.20, 0.17, 0.09)), (14.6, 9.0, vec(0.13, 0.145, 0.085))):
        herbs(k, HOUSE.at(u, high - 0.14, v), tone, r.uniform(0.32, 0.44))
    # Bread for the winter on its pole.
    for v, count, gone in ((5.38, 15, (1, 4, 8, 10, 11, 13)), (5.95, 15, (1, 2, 3, 5, 8, 11, 12, 14))):
        a, b = HOUSE.at(13.95, high - 0.40, v), HOUSE.at(15.60, high - 0.385, v - 0.02)
        rod(k, a, b, 0.017, 0.015, PALE * 0.8, 7)
        for e in (0.05, 0.95):
            q = a + (b - a) * e
            guard(k, q + UP * 0.15)
            line(k, [q + UP * 0.36, q + UP * 0.02 + HOUSE.z * 0.020, q - UP * 0.019, q + UP * 0.02 - HOUSE.z * 0.020, q + UP * 0.36], 0.0055, 4)
        for j in range(count):
            if j in gone:
                continue
            rr = r.uniform(0.125, 0.150)
            # It hangs by the edge of its hole.
            ringbread(k, HOUSE.on(*(a + (b - a) * (0.10 + 0.80 * j / (count - 1) + r.uniform(-0.012, 0.012)) - UP * (0.26 * rr - 0.016)), turn=r.uniform(-9, 9), roll=90 + r.uniform(-7, 7)), rr)
    # What one reaches for with a pole: baskets, a spare tub, and a bundle of withies for the cooper.
    for u, v, rr, h, drop in ((14.35, 7.35, 0.19, 0.20, 0.30), (14.78, 7.62, 0.15, 0.17, 0.22), (18.35, 4.55, 0.20, 0.22, 0.26)):
        p = hook(k, HOUSE.at(u, high - 0.14, v), drop)
        g = HOUSE.on(*(p - UP * (h + 0.07)), turn=r.uniform(0, 360), pitch=r.uniform(-9, 9), roll=r.uniform(-9, 9))
        basket(k, g, rr, h, n=14)
        for s in (-1, 1):
            line(k, [p, g.at(s * rr, h + 0.06, 0)], 0.006, 4)
    a, b = HOUSE.at(17.55, high - 0.36, 4.30), HOUSE.at(19.05, high - 0.33, 4.42)
    for j in range(11):
        t_ = 2 * pi * j / 7
        o = vec(0, cos(t_), sin(t_)) * (0.030 if j < 7 else 0.008)
        rod(k, a + o + HOUSE.x * r.uniform(-0.1, 0.1), b + o * 1.5 + HOUSE.x * r.uniform(-0.12, 0.12), 0.011, 0.007, HAZEL * r.uniform(0.8, 1.3), 4)
    for e in (0.2, 0.8):
        q = a + (b - a) * e
        line(k, [q + UP * 0.34, q + UP * 0.045 + HOUSE.z * 0.045, q - UP * 0.050, q + UP * 0.045 - HOUSE.z * 0.045, q + UP * 0.34], 0.006, 4)
    # Smoked eels from the other side of the Green, by the salting.
    for v in (7.75, 7.35):
        p = hook(k, HOUSE.at(MID + 0.61, high - 0.14, v), 0.29)
        for j in range(5):
            t_, long = 2 * pi * j / 5 + r.uniform(-0.3, 0.3), r.uniform(0.44, 0.60)
            d = vec(cos(t_), 0, sin(t_))
            k.store.shift = vec(r.uniform(), 0)
            tube(k, k.store, [p + d * (0.006 + 0.045 * t + 0.008 * sin(5 * t + j)) - UP * long * t for t in np.linspace(0, 1, 7)], [0.009, 0.015, 0.018, 0.018, 0.015, 0.010, 0.004], ink("hide", vec(0.095, 0.045, 0.020) * r.uniform(0.7, 1.2)), 5, lambda u_, run: strip("hide", run, u_ * 2))


def empties(room):
    """The nook by the door to the passage, where what is empty waits for the brewer and what is broken for the cooper."""
    k, r = room.k, room.k.r
    grey = (vec(0.20, 0.155, 0.110), vec(0.165, 0.130, 0.095), vec(0.235, 0.175, 0.115), vec(0.150, 0.110, 0.075))
    # One without its head, in the corner, with its staves thrown into it.
    g = place(11.47, 0, 0.80, 40)
    rr, high = 0.275, 0.72
    at = lambda y: rr * (1 - 0.15 * (2 * y / high - 1) ** 2)
    coopered(k, g, at, high, 17, grey[0], 5, ends=(False, False))
    hoops(k, g, at, (0.045, 0.22, 0.50), 0.024, "wood", 17)
    k.tint(k.oak, on_oak(grey[0] * 0.5), 0.05)
    turned(k, k.oak, g, [(rr * 0.84, high), (rr * 0.84 - 0.02, high), (rr * 0.84 - 0.022, high * 0.9), (rr * 0.9, high * 0.5), (rr * 0.8, 0.04), (0.0, 0.04)], 16)
    for a, lean, long in ((0.4, 0.10, 0.98), (1.1, 0.16, 0.90), (2.4, 0.08, 1.02), (2.9, 0.14, 0.86)):
        # Each is bent, as a stave is.
        x, z, b = cos(a), sin(a), r.uniform(0.02, 0.04)
        board(k, [g.at((0.05 + lean * t + b * 4 * t * (1 - t)) * x, 0.06 + long * t, (0.05 + lean * t + b * 4 * t * (1 - t)) * z) for t in np.linspace(0, 1, 5)], 0.085, 0.016, grey[2] * r.uniform(0.8, 1.2), up=g.way(z, 0, -x))
    k.drum(g, rr + 0.01, (0, high + 0.02))
    # One that has rolled over against it. Its foremost hoop has slipped, and a billet keeps it where it is.
    g = place(12.02, 0.262, 0.79, 74).on(0, 0, 0, pitch=90)
    g = g.on(0, -0.36, 0)
    at = cask(k, g, 0.275, 0.74, "wood", grey[1], 17, ends=(True, True))
    k.drum(place(12.05, 0, 0.80), 0.36, (0, 0.54))
    for v, s in ((1.055, 1), (0.545, -1)):
        wedge(k, place(12.05, 0, v, -90 if s > 0 else 90), -1, 0.11)
    # By the stair two that stand, one a little on top of the other's foot, and a keg on them.
    g = place(11.49, 0, 2.80, 130)
    cask(k, g, 0.265, 0.72, "wood", grey[2], 17, ends=(False, True))
    k.drum(g, 0.275, (0, 0.74))
    g = place(12.13, 0.0, 2.76, 20).on(0, 0.0, 0, roll=0)
    cask(k, g, 0.28, 0.76, "iron", grey[3], 17, ends=(False, True))
    k.drum(g, 0.29, (0, 0.78))
    g = place(11.44, 0.70, 2.80, 70)
    cask(k, g, 0.155, 0.36, "wood", grey[0] * 1.1, 12, ends=(False, True), rows=4)
    k.drum(g, 0.16, (0.7, 1.08))
    # A bundle of staves and another of laths for hoops, laid across.
    for j in range(7):
        y, z = 0.744 + 0.019 * (j // 3), 2.70 + 0.088 * (j % 3) + r.uniform(-0.01, 0.01)
        t0, t1 = HOUSE.at(11.70 + r.uniform(-0.03, 0.03), y, z), HOUSE.at(12.60 + r.uniform(-0.04, 0.02), y + 0.006, z + r.uniform(-0.03, 0.03))
        board(k, [t0 + (t1 - t0) * t + UP * 0.018 * 4 * t * (1 - t) for t in (0, 0.33, 0.67, 1)], 0.080, 0.016, grey[j % 4] * 1.25)
    # Hoops on a peg, for the cooper, and some that did not stay there.
    w = room.w["stair"]
    peg(k, w.f, 0.42, 1.98, 0.20)
    for j in range(6):
        rr = 0.27 - 0.012 * (j % 3) - 0.01 * r.random()
        g = w.f.on(0.42 + r.uniform(-0.012, 0.012), 1.98 - rr + 0.02, 0.05 + 0.021 * j, roll=r.uniform(-5, 5), pitch=r.uniform(-2, 4))
        k.tint(k.oak, on_oak(HAZEL), 0.2)
        tube(k, k.oak, [g.at(rr * cos(t), rr * sin(t), 0.012 * t / 6) for t in np.linspace(0.1, 2 * pi + 0.25, 27)], 0.0085, n=3)
    g = place(12.62, 0, 0.79, 100)
    at = lambda y: 0.255 * (1 - 0.15 * (2 * y / 0.70 - 1) ** 2)
    coopered(k, g, at, 0.70, 17, grey[3] * 1.2, 5, ends=(False, False))
    hoops(k, g, at, (0.045, 0.20, 0.52), 0.024, "wood", 17)
    k.tint(k.oak, on_oak(grey[0] * 0.35), 0.05)
    turned(k, k.oak, g, [(0.255 * 0.85, 0.70), (0.255 * 0.85 - 0.02, 0.70), (0.255 * 0.84 - 0.022, 0.63), (0.255 * 0.9, 0.35), (0.255 * 0.8, 0.04), (0.0, 0.04)], 16)
    k.drum(g, 0.265, (0, 0.74))
    for j in range(5):
        rr = r.uniform(0.20, 0.27)
        g = place(12.62 + r.uniform(-0.04, 0.04), 0.712 + 0.016 * j, 0.80 + r.uniform(-0.04, 0.04) + 0.02 * j, 30 * j).on(0, 0, 0, pitch=90 + r.uniform(-3, 3), roll=0)
        k.tint(k.oak, on_oak(HAZEL), 0.25)
        tube(k, k.oak, [g.at(min(rr, 0.235) * cos(t), min(rr, 0.235) * sin(t), 0.012 * t / 6) for t in np.linspace(0.1, 2 * pi + 0.25, 17)], 0.0085, n=3)
    jug(k, place(12.36, 0, 1.16, 200), 0.10, 0.27, 3)
    # Staves that stand against the wall until there are enough of them, and a basket with no bottom.
    for j in range(7):
        u0 = 11.62 + 0.085 * j + r.uniform(-0.01, 0.01)
        t0, t1 = HOUSE.at(u0, 0.0, 3.03 - 0.06 * (j % 2)), HOUSE.at(u0 + r.uniform(-0.10, 0.10), r.uniform(0.80, 1.12), 3.085)
        if u0 > 11.76:
            board(k, [t0 + (t1 - t0) * t - HOUSE.z * 0.030 * 4 * t * (1 - t) for t in (0, 0.33, 0.67, 1)], 0.082, 0.016, grey[j % 4] * r.uniform(1.0, 1.5), up=HOUSE.z)
    basket(k, place(12.46, 0.965, 2.77, 30).on(0, 0, 0, pitch=7), 0.15, 0.20, handles=False, tone=vec(0.15, 0.115, 0.075))
    # Heads that are to go into something again, leaning on the wall, and a tub that came apart when it dried.
    for j, (u, lean) in enumerate(((11.86, 12), (11.98, 17))):
        rr = 0.19 - 0.02 * j
        g = place(u, rr * cos(lean * pi / 180), 0.475 + 0.055 * j + rr * sin(lean * pi / 180), 0).on(0, 0, 0, pitch=90 - lean)
        head(k, g, rr, 0.0, 1, grey[2 - j] * 1.3)
        head(k, g, rr, -0.016, -1, grey[2 - j])
    line(k, [HOUSE.at(12.53 + 0.02 * sin(t * 3), 0.006 + 0.9 * t, 0.60 + 0.05 * cos(t * 9)) for t in (0.0, 0.02)], 0.008, 4)
    g = place(12.36, 0.795, 2.78, 50)
    tub(k, g, 0.125, 0.145, 0.17, "wood", grey[0] * 1.15, 11)
    litter(k, 11.9, 2.70, 0.35, 110)
    litter(k, 11.9, 0.75, 0.30, 110)


def for_the_cat(room):
    """A basket that has lost its handles, with a sack in it that somebody has folded for her, a dish, and what she thinks that she owes."""
    k, r = room.k, room.k.r
    f = place(16.74, 0, 7.08, 20)
    basket(k, f, 0.25, 0.115, handles=False, n=20, flare=0.84)
    a, t = np.linspace(0, 2 * pi, 25)[None], np.array([0.0, 0.30, 0.56, 0.76, 0.88, 0.955, 0.985])[:, None]
    seed = 9
    hollow = np.array([0.050, 0.052, 0.060, 0.080, 0.098, 0.106, 0.090])[:, None]
    fold = 0.017 * np.sin(a * 3 + 1 + 2.5 * t) * (t > 0.2) + 0.013 * np.sin(a * 6 + 5 * t) * (t > 0.4) + 0.045 * np.clip(np.cos(a - 1.0), 0, 1) ** 3 * (t > 1.0) * -1
    out_ = 1 + 0 * a
    x, z = 0.225 * t * out_ * np.cos(a), 0.225 * t * out_ * np.sin(a)
    y = hollow + fold
    p = f.o + x[..., None] * f.x + y[..., None] * f.y + z[..., None] * f.z
    p[:, -1] = p[:, 0]
    k.tint(k.sacking, vec(0.205, 0.155, 0.105), 0.04)
    shade = np.array([0.42, 0.48, 0.66, 0.95, 1.10, 0.95, 0.50])[:, None] * (1 - 17 * np.clip(-fold, 0, 0.03))
    sheet(k.sacking, p, np.stack([x, z], -1) * WEAVE, k.sacking.brush * shade[..., None], out=UP, loop=True)
    bowl(k, place(17.10, 0, 7.30), 0.066, 0.038, vec(0.20, 0.120, 0.072))
    turned(k, k.clay, place(17.10, 0.0165, 7.30), [(0.042, 0), (0.034, 0.0006), (0, 0.0006)], 14, np.array([(0.16, 0.13, 0.10), (0.30, 0.275, 0.225), (0.33, 0.30, 0.25)]))
    # What she has left there of herself.
    for _ in range(40):
        t, d = r.uniform(0, 2 * pi), 0.72 * np.sqrt(r.random())
        h = f.on(0.21 * d * cos(t), 0.066 + 0.045 * max(0, d - 0.45) / 0.3, 0.21 * d * sin(t), turn=r.uniform(0, 360))
        k.straw.brush = (vec(0.34, 0.31, 0.27), vec(0.16, 0.13, 0.11), vec(0.27, 0.24, 0.20))[int(r.integers(3))]
        k.straw.face([h.at(-0.016, 0, 0), h.at(0.016, 0, 0), h.at(0.004, 0.003, 0.0009)], UP, [(0, 0)] * 3)
    # A mouse, laid out.
    g = place(17.10, 0, 6.92, 70)
    tube(k, k.clay, [g.at(0, 0.006, -0.036), g.at(0, 0.008, -0.026), g.at(0, 0.011, -0.010), g.at(0, 0.011, 0.010), g.at(0, 0.008, 0.026)], [0.002, 0.007, 0.011, 0.012, 0.005], vec(0.085, 0.066, 0.052), n=8)
    tube(k, k.clay, [g.at(0, 0.004, 0.027), g.at(0.010, 0.003, 0.05), g.at(0.006, 0.003, 0.078)], [0.0022, 0.0016, 0.0009], vec(0.17, 0.10, 0.08), n=3)


def cobweb(k, corner, a, b, c, tone=vec(0.30, 0.285, 0.26)):
    """One in a corner, from three places that it is made fast at. It is years old and hangs."""
    r, ways = k.r, [np.asarray(e, float) - corner for e in (a, b, c)]
    spokes = [ways[0], ways[0] * 0.55 + ways[1] * 0.55, ways[1], ways[1] * 0.5 + ways[2] * 0.5, ways[2]]
    way = unit(np.cross(ways[0], ways[1]) + np.cross(ways[1], ways[2]) + vec(1e-6, 0, 0))
    twines(k, [[corner + s * t - UP * 0.05 * t * (1 - t) for t in (0.0, 0.5, 1.0)] for s in spokes], 0.0016, way, tone)
    twines(k, [[corner + s * t * r.uniform(0.9, 1.1) - UP * 0.03 * t for s in spokes] for t in (0.3, 0.52, 0.75)], 0.0013, way, tone * 0.8)


@made_of(ELM)
def guard(k, p, r=0.085):
    """A disc of wood on the cord that something hangs by. No rat comes past it."""
    k.tint(k.oak, on_oak(vec(0.20, 0.155, 0.105)), 0.1)
    g = HOUSE.on(*p, pitch=k.r.uniform(-7, 7), roll=k.r.uniform(-7, 7))
    turned(k, k.oak, g, [(0.0, -0.007), (r, -0.006), (r, 0.006), (0.0, 0.007)], 12, skin=lambda u, t, run: np.stack([t * 0 + np.cos(u * 2 * pi) * (run + 0.01) * 0.9, np.sin(u * 2 * pi) * (run + 0.01) * 0.9 + 0 * t], -1))


def about(room):
    """What is left lying: a ladder for the hams, a broom, buckets, and straw."""
    k, r = room.k, room.k.r
    k.ladder(HOUSE.at(15.30, 0, 4.42), HOUSE.at(16.06, 2.66, 4.36), 0.40, on_oak(vec(0.215, 0.180, 0.135)))
    k.solid(place(15.42, 0, 4.4), (-0.16, 0.16), (-0.22, 0.22), (0, 1.0))
    for u, v, rr in ((17.62, 2.35, 0.14),):
        g = place(u, 0, v, r.uniform(0, 360))
        tub(k, g, rr * 0.82, rr, 0.27, "iron" if u > 16 else "wood", vec(0.20, 0.14, 0.085), 12, ears=0.055)
        line(k, [g.at(rr * cos(t), 0.30 - 0.02 * sin(t), 0.9 * rr * sin(t)) for t in np.linspace(0, pi, 7)], 0.008, 5)
    churn(k, place(13.02, 0, 3.02, 15))
    # Two poles with rungs of iron, for the casks: one rolls on them up from the cart, with the rope round it.
    for s in (-1, 1):
        spar(k, HOUSE.at(15.66 + s * 0.20, 0.0, 1.30), HOUSE.at(15.66 + s * 0.19, 2.06, 0.58), 0.095, 0.085, vec(0.20, 0.14, 0.088), up=HOUSE.z, chip=0.016)
    for e in (0.10, 0.50, 0.90):
        iron(k, [HOUSE.at(15.66 + s * 0.21, 2.06 * e, 1.30 - 0.72 * e) for s in (-1, 1)], 0.011, 5)
    k.solid(place(15.66, 0, 0.95), (-0.25, 0.25), (-0.45, 0.36), (0, 1.4))
    hung(k, place(15.66, 0, 1.00), -0.21, 1.62, 0.20, 5, 0.014)
    # What the malt and the meal are measured with.
    for (u, v, y), (rr, h) in zip(((17.60, 9.25, 0.0), (17.61, 9.24, 0.215), (17.30, 9.42, 0.0)), ((0.205, 0.21), (0.145, 0.15), (0.11, 0.125))):
        measure(k, place(u, y, v, r.uniform(0, 360)), rr, h, vec(0.27, 0.19, 0.11) * r.uniform(0.8, 1.15))
    k.drum(place(17.60, 0, 9.25), 0.20, (0, 0.3))
    # A broom of birch in the corner of the stair.
    a, b = HOUSE.at(12.92, 0.36, 3.26), HOUSE.at(12.72, 1.62, 3.20)
    rod(k, a, b, 0.014, 0.013, DRY, 6)
    for _ in range(90):
        t, d = r.uniform(0, 2 * pi), r.uniform(0.2, 1.0)
        e, p = a + vec(0.075 * d * cos(t) + 0.02, -0.35, 0.055 * d * sin(t) + 0.02), a + vec(0.022 * d * cos(t), 0.05, 0.022 * d * sin(t))
        s = vec(-sin(t), 0, cos(t)) * 0.0030
        k.straw.brush = vec(0.15, 0.098, 0.058) * r.uniform(0.6, 1.4)
        k.straw.face([p - s, p + s, e + s * 0.5, e - s * 0.5], vec(cos(t), 0, sin(t)), [(0, 0)] * 4)
    for y in (0.0, -0.05):
        line(k, [a + vec(0.026 * cos(t), y, 0.026 * sin(t)) for t in np.linspace(0, 2 * pi, 8)], 0.004, 3)
    # Nobody has dusted under the joists.
    high = room.high
    for u, v, x, y, z in ((19.53, 0.47, -1, -1, 1), (19.53, 10.88, -1, -1, -1), (12.67, 10.88, 1, -1, -1), (19.53, 5.1, -1, -1, 1), (12.69, 3.2, 1, -1, 1), (11.14, 0.47, 1, -1, 1), (16.10, 0.47, -1, -1, 1), (16.40, 10.88, 1, -1, -1), (16.12, 7.34, -1, -1, -1), (19.53, 8.9, -1, -1, 1)):
        e = r.uniform(0.28, 0.46)
        cobweb(k, HOUSE.at(u, high - 0.19, v), HOUSE.at(u + x * e, high - 0.18, v), HOUSE.at(u, high - 0.19 - e * 1.1, v), HOUSE.at(u, high - 0.18, v + z * e))
    for p, c, v, count in ((15.1, 0.66, 0.35, 120), (17.1, 1.95, 0.45, 150), (18.35, 3.3, 0.35, 120), (18.5, 7.9, 0.45, 170), (16.95, 6.95, 0.28, 110), (12.95, 6.6, 0.5, 60), (12.95, 8.6, 0.5, 50), (19.2, 4.85, 0.25, 70), (17.9, 10.0, 0.45, 110), (15.9, 8.9, 0.5, 80), (14.6, 5.0, 1.6, 70), (16.2, 3.1, 0.45, 90)):
        litter(k, p, c, v, count)


def caulk(room):
    """Mortar in the corners, where the last stones of two walls do not quite meet."""
    k, ends = room.k, [(w, x, s) for w in room.w.values() for x, s in ((0.0, 1), (w.long, -1))]
    k.rubble.shift = np.zeros(2)
    for n, (w, x, s) in enumerate(ends):
        for w2, x2, s2 in ends[n + 1:]:
            c = w.f.at(x, 0, 0)
            a, b = w.f.at(x + s * 0.040, 0, 0.002) - c, w2.f.at(x2 + s2 * 0.040, 0, 0.002) - c
            if np.linalg.norm(w2.f.at(x2, 0, 0) - c) > 0.02 or unit(a) @ w2.f.z < 0.5:
                continue
            ys = np.linspace(0, room.high + LAP, 17)
            thumb = 0.5 + 0.5 * noise(np.stack([0 * ys + n, ys * 4, 0 * ys], 1), 77)
            p = np.array([[c + a + UP * y, c + (a + b) * (0.16 + 0.22 * e) + UP * y, c + b + UP * y] for y, e in zip(ys, thumb)])
            sheet(k.rubble, p, strip("mortar", ys[:, None] / 1.6 + np.zeros(3), vec(0.15, 0.5, 0.8) + 0 * ys[:, None]), ink("mortar", LIME_ * 0.66) * (vec(0.62, 0.64, 0.58) + np.clip(ys / 1.2, 0, 1)[:, None] * 0.36 - np.clip((ys - 2.4) / 0.6, 0, 1)[:, None] * 0.3)[:, None] * (0.75 + 0.5 * thumb)[:, None, None], out=w.f.z + w2.f.z)


def make(r):
    # The corner, the holes and the windows are made here, of the same stone as the walls.
    r.quoins, r.windows, shell.reveal = lambda: None, lambda: panes(r), reveal
    r.k.batches["oak"] = Wood(r.k.oak.tile, r.k)
    r.k.oak.among = (GREY, CLEFT, GREY)
    r.shell(floor=None, over=None, wall=None)
    coarse, fine = r.k.oak.tile * 0.80, 0.85  # So many metres of a tree the picture shows on a timber, and on what a cooper has made.
    bound = quoins(r, 5)
    for n, side in enumerate(r.w):
        long = r.w[side].long
        masonry(r, side, 100 + 7 * n, [(0, a, y0, y1) if side == "stair" else (long - b, long, y0, y1) for y0, y1, a, b in bound] if side in ("stair", "west") else ())
    corner(r, bound, 5)
    caulk(r)
    ground(r, 11)
    for w in r.w.values():
        for key, a, b, lo, hi, _ in w.holes:
            if key != "window":
                # A step of stone in the door, worn hollow.
                r.k.stone.shift, r.k.stone.brush = r.r.uniform(0, 1, 2), on_stone(vec(0.20, 0.175, 0.14))
                r.k.stone.face([w.f.at(x, lo - 0.012, z) for x, z in ((a - 0.1, 0.01), (b + 0.1, 0.01), (b + 0.1, -0.22), (a - 0.1, -0.22))], UP, [(a, 0), (b, 0), (b, 0.23), (a, 0.23)])
    trees = {overhead: (CLEFT, GREY, CLEFT, SMOKED, SAWN), cellar: (CLEFT, GREY), tools: (ELM, ASH), rack: (SAWN, ASH, CLEFT), shelves: (CLEFT, GREY, SAWN, PINE, CLEFT), scale: (ELM,), island: (CLEFT,), counter: (SAWN, CLEFT, SMOKED),
             provender: (GREY, SAWN), sand_boxes: (GREY, SAWN, GREY), pledges: (CLEFT, SMOKED), aloft: (ASH, CLEFT), empties: (GREY,), for_the_cat: (ASH,), about: (ASH, PINE)}
    for part, r.k.oak.among in trees.items():
        r.k.oak.tile = coarse if part is overhead else fine
        before = sum(len(b.i) for b in r.k.batches.values())
        part(r)
        print(f"{part.__name__:12} {sum(len(b.i) for b in r.k.batches.values()) - before:6} triangles")
    r.k.oak.tile, r.k.oak.among = fine, (CLEFT, GREY)
    # A small light always burns by the door to the larder. At dusk somebody lights the lantern on the first post, and a candle on a keg in the nook.
    candle(r, place(11.44, 1.027, 2.80), 42_000, high=0.085)
    for p, turn, strong, foot, lit in ((HOUSE.at(MID - 0.30, 2.20, PROPS[0]), -90, 290_000, 0.19, r.evening), (HOUSE.at(MID + 0.30, 2.16, PROPS[1]), 90, 110_000, 0.19, r.evening), (r.w["end"].f.at(r.w["end"].at(14.95), 2.14, 0.24), 180, 130_000, 0.24, r.always)):
        g = HOUSE.on(turn=turn)
        g.o = p
        iron(r.k, [g.at(0, 0.10, -foot - 0.02), g.at(0, 0.085, -foot * 0.4), g.at(0, 0.055, 0), g.at(0, 0.0, 0.018), g.at(0, -0.008, 0.0), g.at(0, 0.006, -0.014)], [0.011, 0.009, 0.007, 0.006, 0.006, 0.003], 5)
        horn_lantern(r, p + UP * 0.005, turn, strong, lit)
    r.spot("work", 15.55, 5.62, 90)
    r.spot("work", 17.15, 2.45, 180)
    r.spot("work", 13.62, 6.4, -90)


# Where the eye is, where it looks, and the angle from top to bottom: U, height over the floor, V.
VIEWS = dict(
    aisle=((13.6, 1.6, 1.9), (15.2, 1.15, 8.5), 70),
    casks=((15.1, 1.6, 2.35), (18.3, 0.85, 1.9), 72),
    scale=((14.0, 1.6, 6.9), (17.2, 1.2, 5.2), 70),
    shelf=((14.9, 1.6, 7.7), (12.7, 1.1, 5.9), 70),
    cheese=((14.3, 1.6, 2.35), (13.9, 1.05, 0.5), 70),
    sacks=((16.9, 1.6, 6.3), (19.1, 0.7, 8.6), 70),
    roots=((16.4, 1.6, 9.35), (17.1, 0.75, 10.9), 70),
    nook=((13.5, 1.6, 2.6), (11.5, 0.8, 1.5), 70),
    corner=((14.0, 1.6, 2.0), (12.5, 1.3, 3.3), 60),
    hams=((15.2, 1.6, 5.0), (16.6, 1.9, 7.2), 60),
    beam=((14.6, 1.6, 5.9), (16.6, 1.15, 5.6), 65),
    cat=((17.75, 1.5, 6.25), (16.75, 0.0, 7.10), 46),
    herring=((15.1, 1.7, 2.2), (16.05, 0.6, 2.95), 50),
    count=((17.9, 1.5, 6.5), (19.1, 0.75, 5.7), 50),
    pledges=((16.0, 1.6, 8.9), (17.2, 1.6, 10.9), 70),
    salting=((15.1, 1.6, 9.4), (16.2, 0.6, 8.2), 60),
)
