"""The long white room of the Hungry Ox: nine beds for those who sat too long in the public room.

Nothing in it was bought for it. The beds came from four other rooms and a boat, the curtains were sails, and Nan keeps it
white with lime and a hard brush. So no two beds are made alike, and each has a mark on a board over it, for not everybody reads: that is
what one says to her in the morning.

What is soft here is laid, not drawn: `settle` lets a cloth fall on what is under it, and pulls it about as whoever slept there did. That
takes a minute, so the cloths are kept in a directory of the machine (`CLOTHS`) until something about them changes.

Who lies down in one of the beds looks towards its foot (`looks` of the spot), and the spot is the middle of the bed.
"""
import hashlib
import multiprocessing
import os
import pickle
import re
import tempfile
from functools import partial, wraps
from math import atan2, ceil, cos, degrees, hypot, pi, radians, sin, sqrt

import drape
from shell import *  # noqa: F403
from kit import Batch  # noqa: E402
from loft import candle  # noqa: E402
from loft import flat as painted  # noqa: E402

pictures.add("dormclo", 1.0)
pictures.add("dormlim", 2.4)
CLOTHS = Path(os.environ.get("OX_CLOTHS", Path(tempfile.gettempdir()) / "ox_cloths"))

# ------------------------------------------------------------------------------------------------- what things are made of
SQUARES = ("linen", "hemp", "blanket", "felt", "ticking", "check", "quilt", "sail", "straw", "rushes", "leather", "fleece", "wicker", "glaze", "rust", "rope")
# How many metres one of the squares of ox_dormclo.ktx2 covers.
METRES = dict(linen=0.30, hemp=0.36, blanket=0.34, felt=0.42, ticking=0.46, check=0.44, quilt=0.44, sail=0.60, straw=0.34, rushes=0.34, leather=0.22, fleece=0.30, wicker=0.22, glaze=0.24, rust=0.30, rope=0.10)
WHITE, CREAM, GREIGE = vec(0.66, 0.62, 0.52), vec(0.58, 0.52, 0.40), vec(0.42, 0.37, 0.285)
BROWN_WOOL, GREY_WOOL, MADDER, WOAD, MOSS, WELD = vec(0.145, 0.088, 0.052), vec(0.215, 0.195, 0.165), vec(0.29, 0.060, 0.038), vec(0.060, 0.098, 0.165), vec(0.090, 0.105, 0.048), vec(0.40, 0.27, 0.070)
CHALK = vec(0.72, 0.68, 0.585)
ROPE = vec(0.33, 0.24, 0.135)


class Scrap(Batch):
    """One square of the picture as a material of the kit. Whatever is made in it has its place in the picture counted from the corner
    of the square, and goes on at the other side when that is full."""

    def __init__(self, k, name):
        super().__init__(METRES[name])
        self.to, n = k.batches["dormclo"], SQUARES.index(name)
        self.corner = np.array([n % 4, n // 4], float)

    def spot(self, uv):
        return (self.corner + 0.020 + 0.960 * np.clip(uv, 0, 1)) / 4  # So far in that nothing of the square beside it comes along at a distance.

    def face(self, points, normal, uv, normals=None, tones=None):
        uv = self.shift + np.asarray(uv, float) / self.tile
        uv = uv - np.floor(uv.min(0) + 1e-6)
        uv = uv / np.maximum(uv.max(0), 1)
        to = self.to
        to.brush, to.shift = self.brush, np.zeros(2)
        to.face(points, normal, self.spot(uv) * to.tile, normals, tones)


class Ours(Batch):
    """A picture of this room in the place of the one that the tools of the house draw with. `of` is what those take the colour of a thing by."""

    def __init__(self, k, name, of, along=(1, 1), grey=0.0):
        super().__init__(pictures.TILES.get(name, 2.0))
        self.to, self.of, self.along, self.grey = k.batches[name], of, along, grey
        self.p, self.n, self.uv, self.c, self.i = (getattr(self.to, e) for e in ("p", "n", "uv", "c", "i"))  # For who looks at what was made.

    def face(self, points, normal, uv, normals=None, tones=None):
        brush = self.brush / self.of
        if self.grey and brush[0] > brush[2] * 1.5:
            # New wood is brown, and nothing here is new.
            brush = (1 - self.grey) * brush + self.grey * (brush @ vec(0.35, 0.55, 0.10)) * vec(1.05, 1.0, 0.90)
        self.to.brush, self.to.shift = brush, self.shift * self.along
        self.to.face(points, normal, uv, normals, tones)


class Wood(Ours):
    """The eight kinds of wood of the house (`paint_board.py`). What one asks for is the colour that it has got since, and of its own each
    kind keeps a part. A maker says of which it is `made_of`."""

    def __init__(self, k):
        super().__init__(k, "oak", on_oak(vec(1, 1, 1)), grey=0.38)
        board = pictures.picture("board")
        part = board.shape[1] // 8
        kinds = np.array([board[:, j * part:(j + 1) * part].mean((0, 1)) for j in range(8)])
        self.each = [on_oak(vec(1, 1, 1)) * pictures.tint("oak") * mean**0.72 * kinds.mean(0) ** 0.28 for mean in kinds]
        self.kind = 5

    def face(self, *a, **more):
        self.to.kind, self.of = self.kind, self.each[self.kind]
        super().face(*a, **more)


CLEFT, SAWN, GREY_OAK, PINE, SMOKED, SILVER, ASH, ELM = range(8)


def made_of(kind):
    """Whatever this maker makes of wood is of one kind, or of that which `kind` picks by what the maker is given."""
    def of(make):
        @wraps(make)
        def made(r, *a, **more):
            k = getattr(r, "k", r)
            old = k.oak.kind
            k.oak.kind = kind(*a, **more) if callable(kind) else kind
            out = make(r, *a, **more)
            k.oak.kind = old
            return out
        return made
    return of


def stuff(k):
    for name in SQUARES:
        setattr(k, "m_" + name, Scrap(k, name))
    k.plaster = Ours(k, "dormlim", on_lime(vec(1, 1, 1)), (1, 0))  # The picture is as high as the room is.
    k.oak = Wood(k)


# ------------------------------------------------------------------------------------------------- cloth that falls
def grid(n, m, alive=None, around=False, sewn=(), stiff=1.0, bend=0.12, shear=0.6):
    """What holds a cloth of n by m corners together, in groups of which no two share a corner: (one, other, where they lie in the grid,
    how hard)."""
    at = np.arange(n * m).reshape(n, m)
    groups = []

    def add(a, b, da, db, hard, split):
        for part in split:
            one, two = a[part].ravel(), b[part].ravel()
            if alive is not None:
                keep = alive.ravel()[one] & alive.ravel()[two]
                one, two = one[keep], two[keep]
            if len(one):
                groups.append((one, two, hypot(da, db), (da, db), hard))

    even = lambda size, step: [[k for k in range(size) if k // step % 2 == e] for e in (0, 1)]
    u = np.roll(at, -1, 0) if around else at[1:]
    a = at if around else at[:-1]
    add(a, u, 1, 0, stiff, [(s,) for s in even(len(a), 1)])
    add(at[:, :-1], at[:, 1:], 0, 1, stiff, [(slice(None), s) for s in even(m - 1, 1)])
    add(a[:, :-1], u[:, 1:], 1, 1, shear, [(s,) for s in even(len(a), 1)])
    add(a[:, 1:], u[:, :-1], 1, 1, shear, [(s,) for s in even(len(a), 1)])
    u, a = (np.roll(at, -2, 0), at) if around else (at[2:], at[:-2])
    add(a, u, 2, 0, bend, [(s,) for s in even(len(a), 2)])
    add(at[:, :-2], at[:, 2:], 0, 2, bend, [(slice(None), s) for s in even(m - 2, 2)])
    for one, two in sewn:
        groups.append((np.asarray(one), np.asarray(two), 0.0, (0, 0), 1.0))
    return groups


def box(p, lo, hi, r=0.02):
    """How far a point is from a box with round edges, and the way out of it."""
    lo, hi = np.asarray(lo, float), np.asarray(hi, float)
    c, b = (lo + hi) / 2, (hi - lo) / 2 - r
    d = p - c
    s, q = np.where(d < 0, -1.0, 1.0), np.abs(d) - b
    out = np.maximum(q, 0)
    long = np.linalg.norm(out, axis=1)
    deep_ = np.minimum(q.max(1), 0)
    way = np.where((long > 1e-9)[:, None], out / np.maximum(long, 1e-9)[:, None], np.eye(3)[q.argmax(1)]) * s
    return long + deep_ - r, way


def ball(p, c, r):
    d = p - np.asarray(c, float)
    long = np.maximum(np.linalg.norm(d, axis=1), 1e-9)
    return long - r, d / long[:, None]


def rod(p, a, b, r):
    a, b = np.asarray(a, float), np.asarray(b, float)
    t = np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
    d = p - a - t[:, None] * (b - a)
    long = np.maximum(np.linalg.norm(d, axis=1), 1e-9)
    return long - r, d / long[:, None]


def plane(p, o, n):
    n = np.asarray(n, float)
    return (p - np.asarray(o, float)) @ n, np.broadcast_to(n, p.shape)


def settle(x, rest, pins=(), things=(), pulls=(), steps=130, thick=0.010, apart=None, rub=0.6, alive=None, around=False, sewn=(), stiff=1.0, bend=0.12, shear=0.6, puff=0.0, rounds=9, seed=1, damp=0.965, heavy=1.0, gust=0.0, flare=None):
    """Let a cloth fall. `x` is where its corners begin, (n, m, 3), and `rest` how far apart they want to be, along and across. `pins` are (corners,
    where) that stay. `things` are (function, arguments…) as `box` above. `pulls` are (corners, when, until, way): a hand takes those and
    moves them so far. `puff` blows a sack up. With `flare`, one number for each of the m, the cloth is cut wider there. All of it in metres, Y up."""
    n, m, _ = x.shape
    x = x.reshape(-1, 3).astype(float).copy()
    r = np.random.default_rng(seed)
    x += r.normal(0, 0.0012, x.shape)
    cut = np.ones(m) if flare is None else np.asarray(flare, float)
    groups = [(a, b, (np.hypot(d[0] * rest[0] * (cut[a % m] + cut[b % m]) / 2, d[1] * rest[1]) if long else 0.0), hard) for a, b, long, d, hard in grid(n, m, alive, around, sewn, stiff, bend, shear)]
    live = np.ones(n * m, bool) if alive is None else alive.ravel()
    who = np.flatnonzero(live)
    i, j = np.divmod(who, m)
    near = (np.abs(i[:, None] - i[None]) + np.abs(j[:, None] - j[None]) <= 2)
    if around:
        near |= (n - np.abs(i[:, None] - i[None]) + np.abs(j[:, None] - j[None]) <= 2)
    if sewn:
        edge = (j < 2) | (j > m - 3)
        near |= edge[:, None] & edge[None]
    apart = min(rest) * 0.55 if apart is None else apart
    old, dt = x.copy(), 1 / 45
    free = np.ones(len(x))
    fast = 0.05
    for step in range(steps):
        v = np.clip((x - old) * (damp if step < steps - 25 else 0.80), -fast, fast)
        old = x.copy()
        x = x + v
        x[:, 1] -= 9.8 * heavy * dt * dt
        if puff:
            g = x.reshape(n, m, 3)
            du = np.roll(g, -1, 0) - np.roll(g, 1, 0) if around else np.gradient(g, axis=0) * 2
            dv = np.gradient(g, axis=1) * 2
            way = np.cross(dv, du)
            x += (way / np.maximum(np.linalg.norm(way, axis=2, keepdims=True), 1e-9)).reshape(-1, 3) * puff * min(1, step / 30)
        if gust:
            x[:, 2] += gust * sin(step * 0.21) * dt * dt
        held = [(np.asarray(a), np.asarray(b, float)) for a, b in pins]
        for them, t0, t1, way in pulls:
            if t0 <= step < t1:
                them = np.asarray(them)
                held.append((them, old[them] + np.asarray(way, float) / (t1 - t0)))
        for _ in range(rounds):
            for a, b, long, hard in groups:
                d = x[b] - x[a]
                e = np.linalg.norm(d, axis=1)
                s = (0.5 * hard * (e - long) / np.maximum(e, 1e-9))[:, None] * d
                x[a] += s
                x[b] -= s
            for them, where in held:
                x[them] = where
        # Two layers of one cloth lie on each other and not in each other.
        if apart and (step % 2 == 0 or step > steps - 20):
            p = x[who]
            d2 = ((p * p).sum(1)[:, None] + (p * p).sum(1)[None] - 2 * p @ p.T)
            a, b = np.nonzero((d2 < apart**2) & ~near)
            a, b = a[a < b], b[a < b]
            if len(a):
                d = p[b] - p[a]
                e = np.maximum(np.linalg.norm(d, axis=1), 1e-6)[:, None]
                s = d / e * (apart - e) * 0.28
                move, many = np.zeros_like(p), np.zeros(len(p))
                np.add.at(move, a, -s)
                np.add.at(move, b, s)
                np.add.at(many, a, 1)
                np.add.at(many, b, 1)
                x[who] += move / np.maximum(many, 1)[:, None] * 1.6
        for what, *more in things:
            d, way = what(x, *more)
            deep_ = thick - d
            hit = deep_ > 0
            if hit.any():
                x[hit] += way[hit] * np.minimum(deep_[hit], 0.06)[:, None]
                slip = x[hit] - old[hit]
                slip -= (slip * way[hit]).sum(1)[:, None] * way[hit]
                x[hit] -= slip * rub
        for them, where in held:
            x[them] = where
    return x.reshape(n, m, 3)


def filled(p, alive):
    """Corners where there is no cloth go on in the way that the cloth beside them points, so that its rim knows which way it is turned."""
    p, done = p.copy(), alive.copy()
    n, m = alive.shape
    while not done.all():
        more = []
        for i, j in np.argwhere(~done):
            got = []
            for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                x, y, u, v = i + a, j + b, i + 2 * a, j + 2 * b
                if 0 <= x < n and 0 <= y < m and done[x, y]:
                    got.append(2 * p[x, y] - p[u, v] if 0 <= u < n and 0 <= v < m and done[u, v] else p[x, y] * 1.0)
            if got:
                more.append((i, j, sum(got) / len(got)))
        for i, j, q in more:
            p[i, j], done[i, j] = q, True
    return p


def ways_of(p, around=False):
    """The way out of a cloth in each of its corners."""
    du = np.roll(p, -1, 0) - np.roll(p, 1, 0) if around else np.gradient(p, axis=0)
    dv = np.gradient(p, axis=1)
    n = np.cross(dv, du)
    return n / np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)


def smooth(p, around=False, much=0.5):
    """Halfway to the mean of the neighbours."""
    q = p.copy()
    if around:
        q = (1 - much) * p + much * (np.roll(p, 1, 0) + np.roll(p, -1, 0)) / 2
    else:
        q[1:-1] = (1 - much) * p[1:-1] + much * (p[2:] + p[:-2]) / 2
    o = q.copy()
    o[:, 1:-1] = (1 - much) * q[:, 1:-1] + much * (q[:, 2:] + q[:, :-2]) / 2
    return o


def softened(p, times=4, around=False):
    """Without what is smaller than the cells can show, and as large as before. Its hems run even."""
    for _ in range(times):
        p = smooth(smooth(p, around, 0.62), around, -0.50)
    p = smooth(p, around, 0.45)
    for _ in range(3):
        for edge in (p[:, 0], p[:, -1]) if around else (p[0], p[-1], p[:, 0], p[:, -1]):
            edge[1:-1] = 0.5 * edge[1:-1] + 0.25 * (edge[2:] + edge[:-2])
    return p


def finer(p, around=False):
    """Twice as many corners, on the curve through those that are there."""
    def along(a):
        b = np.concatenate([2 * a[:1] - a[1:2], a, 2 * a[-1:] - a[-2:-1]])
        mid = (-b[:-3] + 9 * b[1:-2] + 9 * b[2:-1] - b[3:]) / 16
        out = np.empty((2 * len(a) - 1, *a.shape[1:]))
        out[::2], out[1::2] = a, mid
        return out
    if around:
        b = np.concatenate([p[-2:], p, p[:3]])
        mid = (-b[1:-4] + 9 * b[2:-3] + 9 * b[3:-2] - b[4:-1]) / 16
        out = np.empty((2 * len(p), *p.shape[1:]))
        out[::2], out[1::2] = p, mid
    else:
        out = along(p)
    return along(out.swapaxes(0, 1)).swapaxes(0, 1)


def lay(k, name, f, p, colour, per=(8, 8), both=True, thick=0.005, alive=None, around=False, tone=None, turn=False, folds=0.35, flat=0.0050):
    """Draw a cloth that has fallen, in the frame `f`. `colour` is one for all of it or a function of the cell, `per` how many cells one square of
    the picture covers along and across, and `tone` one number a corner. What lies deep in a fold is darker. Where four or sixteen cells lie as
    `flat` as that, they are drawn as one."""
    m = Scrap(k, name)
    n, w = p.shape[:2]
    way = ways_of(p, around)
    N = n if around else n - 1
    left = np.ones((N, w - 1), bool)
    at = lambda q: (np.roll(q, -1, 0), q) if around else (q[1:], q[:-1])
    if alive is not None:
        (b_, a_) = at(alive)
        left &= a_[:, :-1] & b_[:, :-1] & a_[:, 1:] & b_[:, 1:]
    cells = []  # (i, j, how many along, how many across)
    same = lambda i, j, a, b: not callable(colour) or all(np.allclose(colour(i, j), colour(i + x, j + y)) for x in range(a) for y in range(b) if x or y)
    turned = lambda s, t: way[s] @ way[t] < 0.84
    seam, steep = np.zeros((N, w - 1), bool), np.zeros((N, w - 1), bool)
    if tone is not None and alive is not None:
        t_ = np.broadcast_to(tone, (n, w))
        t_ = np.stack([e[:, :-1] for e in at(t_)] + [e[:, 1:] for e in at(t_)])
        steep = t_.max(0) - t_.min(0) > 0.15
    if callable(colour):
        hue = np.array([[np.asarray(colour(i, j), float) for j in range(w - 1)] for i in range(N)])
        d = np.abs(np.diff(hue, axis=1)).sum(2) > 0.02
        seam[:, 1:] |= d
        seam[:, :-1] |= d
    bent = lambda i, j, e, g, a, b: (a > 1 and (turned((i, j), (e, j)) or turned((i, g), (e, g)))) or (b > 1 and (turned((i, j), (i, g)) or turned((e, j), (e, g))))
    for a, b in ((4, 8), (8, 4), (4, 4), (2, 8), (8, 2), (4, 2), (2, 4), (2, 2), (1, 8), (8, 1), (4, 1), (1, 4), (2, 1), (1, 2)) if flat else ():
        for i in range(0, N - a + 1):
            if i % per[0] % a or i % per[0] + a > per[0]:
                continue
            for j in range(0, w - b):
                if j % per[1] % b or j % per[1] + b > per[1] or not left[i:i + a, j:j + b].all() or (a > 2 and seam[i:i + a, j:j + b].any()) or steep[i:i + a, j:j + b].any():
                    continue
                e, g = (i + a) % n, j + b
                x, y = np.meshgrid(np.arange(a + 1) / a, np.arange(b + 1) / b, indexing="ij")
                x, y = x[..., None], y[..., None]
                q = p[np.ix_([(i + t) % n for t in range(a + 1)], range(j, g + 1))]
                off = (q - (1 - x) * (1 - y) * p[i, j] - x * (1 - y) * p[e, j] - x * y * p[e, g] - (1 - x) * y * p[i, g])
                if np.linalg.norm(off, axis=2).max() > flat * (1 + 0.5 * (a + b > 4)) * (0.32 if seam[i:i + a, j:j + b].any() else 1) or bent(i, j, e, g, a, b) or not same(i, j, a, b):
                    continue
                left[i:i + a, j:j + b] = False
                cells.append((i, j, a, b))
    # What lies on the side of such a piece is laid on its line, so that there is no slit beside it.
    p, way, shade = p.copy(), way.copy(), np.ones((n, w)) if tone is None else np.array(np.broadcast_to(tone, (n, w)), float)
    large = [(i, j, a, b) for i, j, a, b in cells if a > 1 or b > 1]
    for _ in range(6 if large else 0):
        for i, j, a, b in large:
            e, g = (i + a) % n, j + b
            for t in range(1, a):
                for q in (j, g):
                    for them in (p, way, shade):
                        them[(i + t) % n, q] = them[i, q] * (1 - t / a) + them[e, q] * (t / a)
            for t in range(1, b):
                for q in (i, e):
                    for them in (p, way, shade):
                        them[q, j + t] = them[q, j] * (1 - t / b) + them[q, g] * (t / b)
    cells += [(i, j, 1, 1) for i, j in np.argwhere(left).tolist()]
    if not cells:
        return
    c = np.array(cells)
    i, j, da, db = c.T
    corner = np.stack([np.stack([i, j], 1), np.stack([(i + da) % n, j], 1), np.stack([(i + da) % n, j + db], 1), np.stack([i, j + db], 1)], 1)
    # How much a corner lies under the middle of those about it.
    mean = np.zeros_like(p)
    mean[1:-1, 1:-1] = (p[2:, 1:-1] + p[:-2, 1:-1] + p[1:-1, 2:] + p[1:-1, :-2]) / 4 - p[1:-1, 1:-1]
    size = max(np.linalg.norm(p[1, 0] - p[0, 0]), 1e-4)
    bow = np.clip((mean * way).sum(2) / size, -0.5, 0.5)
    a, b = (i % per[0]) / per[0], (j % per[1]) / per[1]
    u, v = np.stack([a, a + da / per[0], a + da / per[0], a], 1), np.stack([b, b, b + db / per[1], b + db / per[1]], 1)
    if name in ("linen", "blanket", "felt", "hemp"):
        # Each square of the picture is laid this way or that, so that no crease in it comes back in a row.
        h = (i // per[0]) * 7 + (j // per[1]) * 11 + (i // per[0]) * (j // per[1]) * 5
        fu, fv = h % 2 == 0, ((h // 2) % 2 == 0) if name != "blanket" else h % 2 == 0
        u, v = np.where(fu[:, None], 1 - u, u), np.where(fv[:, None], 1 - v, v)
    uv = m.spot(np.stack([v, u] if turn else [u, v], 2)) * 1.0
    many = np.array([np.asarray(colour(e[0], e[1]) if callable(colour) else colour, float) for e in cells]) if callable(colour) else np.broadcast_to(np.asarray(colour, float), (len(cells), 3))
    to = m.to
    O, B = f.o, np.stack([f.x, f.y, f.z])
    for side in ((1, -1) if both else (1,)):
        q = p[corner[..., 0], corner[..., 1]] + side * way[corner[..., 0], corner[..., 1]] * thick / 2
        nn = side * way[corner[..., 0], corner[..., 1]]
        s = np.clip(shade * (1 - side * folds * bow), 0.45, 1.35)[corner[..., 0], corner[..., 1]]
        first = len(to.p)
        to.p += list((O + q @ B).reshape(-1, 3))
        to.n += list((nn @ B).reshape(-1, 3))
        to.uv += list(uv.reshape(-1, 2))
        to.c += list((many[:, None] * s[..., None]).reshape(-1, 3))
        # Along the shorter of the two ways across, so that a fold is not broken.
        short = np.linalg.norm(q[:, 0] - q[:, 2], axis=1) <= np.linalg.norm(q[:, 1] - q[:, 3], axis=1)
        base = first + 4 * np.arange(len(cells))
        t = np.where(short[:, None], [[0, 1, 2, 0, 2, 3]], [[0, 1, 3, 1, 2, 3]]) + base[:, None]
        t = t.reshape(-1, 3)
        if side > 0:
            t = t[:, ::-1]
        to.i += [tuple(e) for e in t.tolist()]
    if both and thick > 0.0045:
        # Its edge, and the hem along it.
        seen = {}
        for e, (x, y, a, b) in enumerate(cells):
            ring = [(x, y), ((x + a) % n, y), ((x + a) % n, y + b), (x, y + b)]
            for s, t in zip(ring, ring[1:] + ring[:1]):
                seen.setdefault(frozenset((s, t)), []).append((e, s, t, ring))
        m.shift = np.zeros(2)
        for them in seen.values():
            if len(them) != 1:
                continue
            e, s, t, ring = them[0]
            rim = (s[1] == t[1] and s[1] in (0, w - 1)) or (not around and s[0] == t[0] and s[0] in (0, n - 1)) or alive is not None
            if not rim:
                continue
            mid = sum(p[q] for q in ring) / 4
            edge = (p[s] + p[t]) / 2 - mid
            m.brush = many[e] * 0.85
            q = [f.at(*(p[a_] + g * way[a_] * thick / 2)) for a_, g in ((s, 1), (t, 1), (t, -1), (s, -1))]
            m.face(q, f.way(*edge), [(0, 0), (0.04, 0), (0.04, 0.01), (0, 0.01)])
    to.w += [0] * (len(to.p) - len(to.w))


# ------------------------------------------------------------------------------------------------- the beds
class Bed:
    """One of the nine: where the corner at its head is, how it is turned, and what it is made of. `high` is where the straw lies on, and
    `deep` how thick that is."""

    def __init__(self, name, u, v, turn, long=1.88, wide=0.88, high=0.31, deep=0.17, **more):
        self.name, self.long, self.wide, self.high, self.deep = name, long, wide, high, deep
        self.u, self.v, self.turn = u, v, turn
        self.seed = int(hashlib.md5(name.encode()).hexdigest()[:6], 16)
        self.__dict__.update(dict(sag=0.046, kind="posts", wood=WORN, sleep="slept", pillow=(0.34, 0.66), reach=1.62, drape=0.30, foot=0.0, side=1, lumps=1.0, turned=0.0, back=(0.86, 20)), **more)

    def frame(self):
        return place(self.u, 0, self.v, self.turn)

    @property
    def top(self):
        return self.high + self.deep

    def swell(self, x, z):
        """How much the straw rises or sinks at a place: lumps, and the hollow of all who lay there."""
        s, w = self.seed % 97, self.wide
        q = np.stack([x * 3.1, z * 4.2, 0 * x + 0.3], -1)
        up = 0.032 * self.lumps * noise(q.reshape(-1, 3), s).reshape(x.shape) + 0.008 * self.lumps * noise(q.reshape(-1, 3) * 2.7, s + 1).reshape(x.shape)
        lie = np.exp(-(((z - w / 2 - 0.03 * np.sin(s)) / 0.21) ** 2)) * np.clip(np.sin(pi * np.clip((x - 0.25) / 1.45, 0, 1)), 0, 1) ** 0.6
        return up - self.sag * lie

    def straw(self, p):
        d, way = box(p, (0.05, self.high, 0.035), (self.long - 0.05, self.top, self.wide - 0.035), 0.062)
        return d - self.swell(p[:, 0], p[:, 2]) * np.clip(way[:, 1], 0, 1), way

    def things(self, rails=True):
        out = [(self.straw,), (plane, (0, 0.0, 0), (0, 1, 0))]
        if rails and self.kind != "pallet":
            out.append((box, (0.0, self.high - 0.13, 0.0), (self.long, self.high + 0.045, self.wide), 0.015))
        if self.kind in ("posts", "painted"):
            out.append((box, (-0.02, 0.0, 0.0), (0.045, 0.92, self.wide), 0.015))
        if self.foot:
            out.append((box, (self.long - 0.05, 0.0, 0.0), (self.long + 0.02, self.foot, self.wide), 0.015))
        return out


def sheet_of(b):
    """The sheet, a little too large, so that it wrinkles."""
    cell = 0.052
    long, wide = b.long - 0.06, b.wide + 0.16
    n, m = round(long / cell) + 1, round(wide / cell) + 1
    X, Z = np.meshgrid(np.linspace(0.05, b.long - 0.03, n), np.linspace(-0.05, b.wide + 0.05, m), indexing="ij")
    r = np.random.default_rng(b.seed + 3)
    Y = b.top + 0.035 + 0.02 * noise(np.stack([X * 5, Z * 5, 0 * X], -1).reshape(-1, 3), b.seed % 91).reshape(X.shape)
    x = np.stack([X, Y, Z], -1)
    c = long / (n - 1)
    at = np.arange(n * m).reshape(n, m)
    a, z = int(r.integers(6, 12)), b.wide / 2
    pulls = []
    if b.sleep != "made":
        # Whoever lay there has turned over, and taken some of it along.
        pulls = [(at[a:a + 10, 2:5].ravel(), 20, 45, (0.03, 0.02, 0.13)), (at[a + 8:a + 16, m - 6:m - 3].ravel(), 25, 50, (-0.06, 0.02, -0.12)), (at[a - 4:a, m // 2 - 2:m // 2 + 3].ravel(), 30, 52, (0.10, 0.02, 0.03))]
    much = 1.035 if b.sleep == "made" else 1.058
    return settle(x, (c * much, wide / (m - 1) * 1.03), things=b.things(), pulls=pulls, steps=110, thick=0.005, apart=0.016, rub=0.5, bend=0.03, seed=b.seed)


def onto(p, low, cell, high):
    """What lies on a bed, as heights on a grid of its own frame."""
    q = (p[:, (0, 2)] - low) / cell
    i = np.round(q).astype(int)
    inside = ((i >= 0) & (i < high.shape)).all(1)
    i = np.clip(i, 0, np.array(high.shape) - 1)
    d = np.where(inside, p[:, 1] - high[i[:, 0], i[:, 1]], 9.0)
    return np.where(d < -0.07, 9.0, d), np.broadcast_to((0.0, 1.0, 0.0), p.shape)


def heights(p, cell=0.03):
    """`onto` of a cloth that lies already."""
    q = finer(p).reshape(-1, 3)
    low = q[:, (0, 2)].min(0)
    i = np.round((q[:, (0, 2)] - low) / cell).astype(int)
    high = np.full(i.max(0) + 1, -9.0)
    np.maximum.at(high, (i[:, 0], i[:, 1]), q[:, 1])
    e = np.pad(high, 1, constant_values=-9.0)
    high = np.max([e[1 + a:e.shape[0] - 1 + a, 1 + c:e.shape[1] - 1 + c] for a in (-1, 0, 1) for c in (-1, 0, 1)], 0)
    return onto, low, cell, high


def below(p, over, b, gap=0.011):
    """Push a cloth on a bed under another where that lies over it. Where the other is folded back its wrong side is up, so what is out is told by
    the bed."""
    way = ways_of(over)
    side = np.clip((over[:, :, 2] - b.wide / 2) / (b.wide / 2), -1, 1)
    out = way[:, :, 1] + way[:, :, 2] * side**3 * 1.2 + way[:, :, 0] * (over[:, :, 0] > b.long - 0.02)
    way = way * np.where(out < 0, -1, 1)[..., None]
    c, w = over.reshape(-1, 3), way.reshape(-1, 3)
    q = p.reshape(-1, 3).copy()
    k = ((q[:, None] - c[None]) ** 2).sum(2).argmin(1)
    d = ((q - c[k]) * w[k]).sum(1)
    aside = np.linalg.norm(q - c[k] - d[:, None] * w[k], axis=1)
    under = (aside < 0.05) & (np.abs(d) < 0.14)
    top = (q[:, 2] > 0.06) & (q[:, 2] < b.wide - 0.06) & (q[:, 0] < b.long - 0.04)
    plain = np.where(top, w[k][:, 1] > 0.55, np.abs(w[k][:, 1]) < 0.75)
    push = under & plain & (d > -gap)
    q[push] -= (np.minimum(d + gap, 0.030)[:, None] * w[k])[push]
    return q.reshape(p.shape)


def tucked(p, b):
    """A sheet whose sides go down between the straw and the boards of the bed."""
    q, rim = p.copy(), b.high + dict(box=0.078, posts=0.025, painted=0.025).get(b.kind, 0.010)
    t = np.clip((rim + 0.060 - p[:, :, 1]) / 0.050, 0, 1)
    q[:, :, 2] = np.clip(p[:, :, 2], 0.052 * t - 0.2 * (1 - t), b.wide - 0.052 * t + 0.2 * (1 - t))
    q[:, :, 0] = np.clip(p[:, :, 0], 0.056, b.long - 0.058)
    if b.kind == "trestle":
        q[:, :, 0] = np.clip(q[:, :, 0], 0.056, b.long - 0.16)
        q[:, :, 1] = np.maximum(q[:, :, 1], b.high + 0.018)
    return q


def hidden_by(p, over):
    """Where a sheet lies under a blanket it is pressed down by it, and what nobody can look in at is not there at all. Gives the sheet and which of
    its corners there are."""
    c, q = finer(over).reshape(-1, 3), p.reshape(-1, 3).copy()
    low = np.full(len(q), np.inf)
    for j in range(0, len(q), 200):
        near = ((q[j:j + 200, None, (0, 2)] - c[None, :, (0, 2)]) ** 2).sum(2) < 0.040**2
        low[j:j + 200] = np.where(near, c[None, :, 1], np.inf).min(1)
    under = (low < np.inf) & (q[:, 1] < low + 0.10) & (q[:, 1] > low - 0.20)
    q[:, 1] = np.where(under, np.minimum(q[:, 1], low - 0.022), q[:, 1])
    u = np.pad((under & (q[:, 1] > low - 0.06)).reshape(p.shape[:2]), 3, constant_values=False)
    deep_ = np.ones(p.shape[:2], bool)
    for x in range(-3, 4):
        for z in range(-3, 4):
            deep_ &= u[3 + x:u.shape[0] - 3 + x, 3 + z:u.shape[1] - 3 + z]
    return q.reshape(p.shape), ~deep_


def blanket_of(b):
    cell = 0.044
    long, wide = b.reach, b.wide + 2 * b.drape
    n, m = round(long / cell) + 1, round(wide / cell) + 1
    x0 = b.long + (0.02 if b.foot else 0.22) - long
    X, Z = np.meshgrid(x0 + np.linspace(0, long, n), b.wide / 2 + np.linspace(-wide / 2, wide / 2, m) * 0.99 + 0.03 * sin(b.seed), indexing="ij")
    Y = b.top + 0.07 + 0.03 * noise(np.stack([X * 4, Z * 4, 0 * X + 2], -1).reshape(-1, 3), b.seed % 83).reshape(X.shape)
    if b.foot:
        # Its end is tucked in behind the board at the foot.
        Y -= 0.10 * np.clip((X - b.long + 0.20) / 0.2, 0, 1)
        X = np.minimum(X, b.long - 0.06)
    at, s = np.arange(n * m).reshape(n, m), b.side
    if b.sleep == "slept":
        # Thrown back by whoever got up: it lies double along a slanting line, and the fold is as round as the wool is thick.
        tilt, r_ = s * radians(b.back[1]), 0.034
        nx, nz = cos(tilt), -sin(tilt)
        d = (X - b.back[0]) * nx + (Z - b.wide / 2) * nz + 0.016 * np.sin(Z * 6.5 + b.seed % 7)
        over = np.maximum(-d, 0)
        a = np.minimum(over / r_, pi)
        goes = np.where(d < 0, -r_ * np.sin(a) + np.maximum(over - pi * r_, 0), d)
        X, Z, Y = X + (goes - d) * nx, Z + (goes - d) * nz, Y + r_ * (1 - np.cos(a)) + 0.05 * (over > pi * r_)
    near = lambda a: at[:, a] if s > 0 else at[:, m - 1 - a]  # Counted from the side where they got out.
    edge = lambda i, a: np.concatenate([near(q)[i[0]:i[1]] for q in range(*a)])
    pulls = dict(
        made=[],
        slept=[(edge((1, 4), (m - 9, m - 5)), 60, 84, (0.08, 0.02, -0.05 * s)), (edge((n - 9, n - 5), (5, 9)), 50, 76, (-0.07, 0.03, 0.05 * s))],
        thrown=[(edge((0, 3), (4, m - 4)), 34, 52, (0.30, 0.34, 0.0)), (edge((0, 3), (4, m - 4)), 52, 78, (0.62, 0.02, 0.10 * s)), (edge((3, 7), (2, 7)), 60, 80, (0.15, 0.10, 0.12 * s))],
        aside=[(edge((0, n * 3 // 4), (1, 5)), 34, 54, (0.02, 0.32, 0.22 * s)), (edge((0, n * 3 // 4), (1, 5)), 54, 80, (0.06, 0.0, 0.52 * s)), (edge((0, 4), (4, m - 3)), 62, 84, (0.26, 0.10, 0.06 * s))],
        slid=[(edge((2, n - 3), (m - 5, m - 2)), 34, 84, (-0.03, -0.26, 0.42 * s)), (edge((0, 3), (3, m - 6)), 50, 80, (0.25, 0.16, 0.14 * s))],
    )[b.sleep]
    return settle(np.stack([X, Y, Z], -1), (long / (n - 1) * (1.01 if b.sleep in ("made", "slept") else 1.025), wide / (m - 1) * (1.01 if b.sleep in ("made", "slept") else 1.018)), things=[*b.things(), heights(sheet_of(b))], pulls=pulls, steps=180, thick=0.016, apart=0.040, rub=0.55, bend=0.55 if b.sleep in ("made", "slept") else 0.40, seed=b.seed + 1, heavy=1.3)


def sack_of(b, size=None, at=None, puff=0.0100, head=True):
    """A pillow: a sack of feathers, sewn at both ends, on the straw at the head, with the hollow of a head in it."""
    deep_, wide = size or b.pillow
    n, m = 20, max(8, round(wide / 0.050)) + 1
    a = 2 * pi * np.arange(n) / n
    u = np.linspace(-0.5, 0.5, m)
    c = at or (0.07 + deep_ / 2 + 0.02, b.top + 0.07, b.wide / 2 + 0.04 * sin(b.seed * 1.7))
    thin = np.clip(1 - np.abs(2 * u) ** 6, 0.12, 1)
    P = np.stack([c[0] - deep_ * 0.46 * np.cos(a)[:, None] * np.ones(m), c[1] + 0.068 * np.sin(a)[:, None] * thin, c[2] + wide * 0.94 * np.broadcast_to(u, (n, m))], -1)
    ids = np.arange(n * m).reshape(n, m)
    half = np.arange(1, n // 2)
    sewn = [(ids[half, e], ids[(n - half) % n, e]) for e in (0, m - 1)]
    things = b.things(False)
    if head:
        things.append((ball, (c[0] + 0.02, b.top + 0.185, c[2] + 0.03), 0.10))
    return settle(P, (2 * deep_ / n, wide / (m - 1)), things=things, steps=130, thick=0.010, apart=0.012, around=True, sewn=sewn, bend=0.05, puff=puff, seed=b.seed + 2, rub=0.7, stiff=1.0, heavy=0.35)


def coat(long=1.0, hem=0.24, sleeve=0.56, seed=1, shoulder=0.165, folds=8, tilt=3.0):
    """A coat or a gown on a peg by the loop at its neck: the back of the collar is up at the peg, the front has sunk so that one looks in at the neck,
    the shoulders have slumped, and the rest falls in folds that widen on their way down. X along the wall, Z out of it, and Y is 0 at the peg."""
    r = np.random.default_rng(seed)
    n, m = 40, round(long / 0.055) + 1
    a, t = (2 * pi * np.arange(n) / n - pi)[:, None], np.linspace(0, 1, m)[None]
    s = t * long
    w = np.interp(s, (0, 0.04, 0.10, 0.18, 0.38, long), (0.040, 0.050, shoulder * 0.48, shoulder * 0.66, shoulder * 0.82, hem))
    d = np.interp(s, (0, 0.05, 0.14, 0.4, long), (0.030, 0.034, 0.044, 0.052, 0.080))
    front = (1 + np.cos(a)) / 2
    top = -0.135 * front**1.4 - 0.030 * np.abs(np.sin(a))
    y = top * (1 - t) - s * (1 + 0.030 * np.sin(2 * a + seed) + 0.016 * np.sin(5 * a + 2 * seed) + 0.03 * front)
    turn = folds * a + seed + 0.9 * np.sin(a * 2 + seed) + 1.6 * s * np.sin(a + 2 * seed)
    f = (1.6 * np.abs(np.sin(turn / 2)) ** 0.8 - 0.9) * (0.75 + 0.25 * np.sin(3 * a + seed))
    much = np.interp(s, (0, 0.10, 0.20, 0.45, long), (0.0, 0.007, 0.022, 0.046, 0.062)) * np.where(np.cos(a) < 0, 0.3, 1.0)
    y = y - 0.020 * f * t**3
    x = w * np.sign(np.sin(a)) * np.abs(np.sin(a)) ** 0.85 + 0.60 * much * f * np.sin(a)
    z = 0.012 + d + d * np.cos(a) + much * f * np.cos(a)
    # Where it is drawn from the neck to the shoulders, and where one edge of the front lies over the other.
    z = z + 0.005 * np.sin(38 * (y + 0.9 * np.abs(x)) + seed) * np.clip(1 - s / 0.45, 0, 1) * front * np.clip(s / 0.06, 0, 1)
    z = z + 0.007 * ((a > 0.05) & (a < 0.45)) * (1 - a / 0.45) * np.clip(t * 9, 0, 1)
    body = np.stack([x, np.broadcast_to(y, x.shape), np.maximum(z, 0.008)], -1)
    out = [body]
    for side in (-1, 1):
        n2, m2 = 14, round(sleeve / 0.045) + 1
        b, u = (2 * pi * np.arange(n2) / n2)[:, None], np.linspace(0, 1, m2)[None]
        in_, on, bend = r.uniform(-0.01, 0.055), r.uniform(0.010, 0.040), r.uniform(0.01, 0.035)
        wide = np.interp(u, (0, 0.06, 0.16, 0.45, 0.55, 1), (0.014, 0.030, 0.046, 0.041, 0.050, 0.043))
        deep_ = np.interp(u, (0, 0.06, 0.16, 0.45, 0.55, 1), (0.018, 0.036, 0.038, 0.028, 0.034, 0.027))
        pleat = 0.006 * np.sin(u * 40 + 2 * np.sin(b) + seed + side) * np.exp(-(((u - 0.52) / 0.16) ** 2)) + 0.007 * np.cos(2 * b + seed + 3 * u) * np.clip(u * 3, 0, 1)
        cx = side * (shoulder * (0.34 + 0.42 * np.clip(u / 0.24, 0, 1) ** 0.8) + 0.018 * np.sin(u * pi) - bend * np.sin(u * pi) ** 2 - in_ * u**1.5)
        cz = 0.055 + on * np.clip(u / 0.3, 0, 1) + 0.020 * u
        cy = -0.085 - 0.070 * np.clip(u / 0.16, 0, 1) - u * sleeve
        out.append(np.stack([cx + (wide + pleat) * np.cos(b), cy - side * 0.012 * np.cos(b) * u, np.maximum(cz + (deep_ + pleat) * np.sin(b), 0.006)], -1))
    e = radians(tilt)
    return [p @ np.array([[cos(e), sin(e), 0], [-sin(e), cos(e), 0], [0, 0, 1.0]]) for p in out]


def shirt(half=0.235, arm=0.46, long=0.98, seed=1):
    """A shirt that somebody threw over the line at its arms: the neck hangs down behind, the skirt before in folds that widen on their way, and the
    sleeves beside it. X along the line, and Y is 0 on it. Gives the body of it, and its sleeves."""
    r = np.random.default_rng(seed)
    X = np.linspace(-half, half, 29)
    back, rows = 0.24, 17
    s = np.concatenate([np.linspace(-back, -0.02, 6), [0.0], np.linspace(0.025, long - back * 0.45, rows)])
    X, S = np.meshgrid(X, s, indexing="ij")
    down, way = np.abs(S), np.where(S < 0, -1.0, 1.0)
    p = r.uniform(0, 6, 5)
    # The neck is cut out of the edge behind.
    down = down * np.where(S < 0, 1 - 0.34 * np.exp(-((X / 0.075) ** 4)), 1 + 0.030 * np.sin(X * 8 + p[4]))
    t = np.clip(down / long, 0, 1)
    lean = 0.05 * np.sin(p[3] * 3)
    fall = X / (0.62 + 0.38 * t)
    folds = np.sin(fall * 26 + p[0] + 1.3 * np.sin(down * 2.6 + p[3])) + 0.6 * np.sin(fall * 47 + p[1] - 2 * down) + 0.35 * np.sin(fall * 13 + p[2])
    much = np.interp(down, (0, 0.03, 0.12, 0.45, 1), (0.0, 0.004, 0.011, 0.022, 0.032))
    x = X * (0.86 + 0.42 * t) + lean * down + 0.30 * much * np.cos(fall * 26 + p[0])
    z = way * np.interp(down, (0, 0.012, 0.05, 0.4, 1), (0.0, 0.007, 0.014, 0.024, 0.030)) + much * folds
    y = 0.007 - down - 0.012 * np.abs(folds) * t
    body = np.stack([x, y, z], -1)
    out = []
    for side in (-1, 1):
        n, m = 12, round(arm / 0.045) + 2
        b, u = (2 * pi * np.arange(n) / n)[:, None], np.linspace(0, 1, m)[None]
        wide = np.interp(u, (0, 0.05, 0.15, 0.55, 0.9, 1), (0.070, 0.066, 0.058, 0.050, 0.046, 0.052))
        deep = np.interp(u, (0, 0.05, 0.15, 0.55, 1), (0.003, 0.011, 0.020, 0.022, 0.018))
        bend, off = r.uniform(-0.03, 0.05), r.uniform(0.0, 0.035)
        pleat = 0.006 * np.sin(3 * b + 9 * u + seed + side) + 0.004 * np.sin(u * 31 + 2 * np.sin(b) + seed)
        cx = side * (half * 0.86 + 0.030 + 0.05 * u + bend * np.sin(u * 2.6)) + lean * u * arm
        cy = 0.007 - u * arm - 0.008 * np.cos(b) * side
        cz = 0.006 + 0.026 * np.clip(u / 0.12, 0, 1) + off * u
        out.append(np.stack([cx + (wide + pleat * np.clip(6 * u, 0, 1)) * np.cos(b), np.broadcast_to(cy, (n, m)), cz + (deep + pleat * np.clip(6 * u, 0, 1)) * np.sin(b)], -1))
    return body, out


def cloak(wide=2.0, long=1.1, neck=0.50, seed=1, low=None, folds=5, broad=(0.050, 0.085, 0.165, 0.215)):
    """A cloak on a peg: cut round, so that it is four times as wide at the hem as at the neck, and falls in deep folds."""
    n, m = round(wide / 0.062) + 1, round(long / 0.060) + 1
    u, t = np.linspace(-1, 1, n)[:, None], np.linspace(0, long, m)[None]
    w = np.interp(t, (0, 0.06, 0.2, long), broad)
    deep_ = np.interp(t, (0, 0.2, long), (0.012, 0.035, 0.062))
    X = w * np.sin(u * pi * 0.56) * (1 + 0.04 * np.cos(u * 3 + seed))
    Z = 0.012 + deep_ + 0.045 * np.cos(u * pi * 0.5) + deep_ * np.sin(u * pi * folds + seed)
    Y = -np.repeat(t, n, 0) - 0.45 * np.maximum(np.abs(X) - 0.045, 0) * np.clip(1 - t / 0.5, 0, 1)
    x = np.stack([X, Y, Z], -1)
    ids = np.arange(n * m).reshape(n, m)
    cut = np.interp(t[0], (0, 0.10, long), (neck, neck * 1.5, wide)) / (n - 1)
    things = [(plane, (0, 0, 0.008), (0, 0, 1))]
    if low is not None:
        things.append((plane, (0, low, 0), (0, 1, 0)))
    return [settle(x, (1.0, long / (m - 1)), pins=[(ids[:, 0], x[:, 0])], things=things, steps=130, thick=0.008, apart=0.024, bend=0.12, seed=seed, flare=cut, rub=0.3)]


def hung(seed, long=1.05, hem=2.0, slant=0.0, rows=24, across=50):
    """A cloak on its peg by the loop in its neck."""
    return [np.swapaxes(drape.cloak(seed, long, hem, neck=0.42, rows=rows, across=across, slant=slant, bend=0.12, thick=0.024), 0, 1)]


def thrown(**words):
    """A wet sheet over its line."""
    return np.swapaxes(drape.over(**words), 0, 1)


def drawn(wide, high, rings, seed=1, cell=0.06, tie=None, gap=0.0):
    """A curtain on rings. `rings` is where along the rod they have come to hang, X, and Y is 0 at the rod. With `tie` (x, y) it is gathered
    there with a cord."""
    n, m = round(wide / cell) + 1, round(high / cell) + 1
    at = np.linspace(0, n - 1, len(rings)).round().astype(int)
    X = np.interp(np.arange(n), at, rings)
    free = wide / (n - 1)
    step = np.diff(X)
    slack = np.sqrt(np.maximum(free**2 - np.append(step, step[-1]) ** 2, 0)).mean()
    Z = np.sin(np.arange(n) * pi / max(1, (at[1] - at[0]) / 2)) * min(0.09, slack * 1.1)
    r = np.random.default_rng(seed)
    t = np.linspace(0, 1, m)
    x = np.stack([np.repeat(X[:, None], m, 1), np.repeat(-t[None] * high * 0.99, n, 0), Z[:, None] * (0.25 + 0.75 * np.clip(t * 4, 0, 1)) + 0.01 * r.normal(size=(n, 1)) * t], -1)
    ids = np.arange(n * m).reshape(n, m)
    pins = [(ids[at, 0], np.stack([np.asarray(rings, float), 0 * np.asarray(rings, float) - 0.018, 0 * np.asarray(rings, float)], -1))]
    pulls = []
    if tie:
        j = int(-tie[1] / high * (m - 1))
        a = 2 * pi * np.arange(n) / 9.0
        to = np.stack([tie[0] + 0.035 * np.cos(a) * np.linspace(0.6, 1.2, n), np.full(n, tie[1]), 0.045 * np.sin(a) * np.linspace(0.6, 1.2, n)], -1)
        start = x[:, j]
        way = to - start
        pulls = [(ids[i:i + 1, j], 5, 60, way[i]) for i in range(n)] + [(ids[:, j], 60, 999, (0, 0, 0))]
    return settle(x, (free, high / (m - 1)), pins=pins, pulls=pulls, steps=150, thick=0.01, apart=0.03, rub=0.4, bend=0.10, shear=0.5, seed=seed, heavy=1.0, things=[(plane, (0, -high - 9, 0), (0, 1, 0))] if not gap else [(plane, (0, -gap, 0), (0, 1, 0))])


def over_rail(wide, long, back=0.4, seed=1, r=0.018, cell=0.05, askew=0.0, floor=None, wall=None, gather=0.97, cut=None, neck=0.0, arms=None):
    """A towel over a rail: X along the rail, and so much of its length behind it. What is sewn has a `cut`: (how far down it, 0 to 1, how wide it
    is there, and how far to the side its middle is). `neck` is how wide the hole for the head is, where it goes over."""
    n, m = round(wide / cell) + 1, round(long / cell) + 1
    s = np.linspace(-back * long, (1 - back) * long, m)
    X, S = np.meshgrid(np.linspace(-wide / 2, wide / 2, n) * gather, s, indexing="ij")
    if cut:
        t = np.linspace(0, 1, m)
        broad = np.interp(t, cut[0], cut[1])
        X = X * broad + np.interp(t, cut[0], cut[2])
    S = S + askew * X
    bend = pi * (r + 0.01)
    a = np.clip(S / bend, -0.5, 0.5) * pi
    x = np.stack([X, (r + 0.012) * np.cos(a) - np.maximum(np.abs(S) - bend / 2, 0), (r + 0.014) * np.sin(a) + (0.010 + 1.15 * sqrt(max(0.0, 4 * (1 / gather - 1))) / 23) * np.sin(np.linspace(-wide / 2, wide / 2, n)[:, None] * gather * 23 * (1 + 0.15 * np.sin(seed)) + seed) * np.clip(np.abs(S) * 4, 0, 1)], -1)
    things = [(rod, (-2, 0, 0), (2, 0, 0), r)]
    if floor is not None:
        things.append((plane, (0, floor, 0), (0, 1, 0)))
    if wall is not None:
        things.append((plane, (0, 0, wall), (0, 0, 1)))
    ids, mid = np.arange(n * m).reshape(n, m), int(np.argmin(np.abs(s)))
    alive, held = None, ids[:, mid]
    if neck:
        across, along = np.linspace(-wide / 2, wide / 2, n)[:, None], (s - s[mid])[None]
        alive = ~((np.abs(across) < neck / 2) & (along > -0.5 * cell) & (along < neck * 0.45))
        held = held[np.abs(across[:, 0]) > neck / 2 + 0.5 * cell]
    if arms:
        # Cut like a shirt: `arms` is half the width of its body, and between which rows, 0 to 1 from its back end, the sleeves are.
        across, t = np.abs(np.linspace(-wide / 2, wide / 2, n))[:, None], np.linspace(0, 1, m)[None]
        alive = (across < arms[0]) | ((t > arms[1]) & (t < arms[2]))
        held = held[alive[:, mid]]
    p = settle(x, (wide / (n - 1), long / (m - 1)), pins=[(held, x.reshape(-1, 3)[held])], things=things, steps=110, thick=0.008, apart=0.02, rub=0.85, bend=0.08, seed=seed, alive=alive, flare=broad if cut else None)
    return p if alive is None else (filled(p, alive), alive)


def heaped(size, seed, things, rest=0.05, at=(0, 0.5, 0), crush=0.55, steps=150, lift=0.0, thick=0.014, bend=0.07):
    """A cloth that somebody let fall on the floor or into a basket."""
    n, m = (round(s / rest) + 1 for s in size)
    X, Z = np.meshgrid(np.linspace(-0.5, 0.5, n) * size[0] * crush, np.linspace(-0.5, 0.5, m) * size[1] * crush, indexing="ij")
    q = np.stack([X * 6, Z * 6, 0 * X], -1).reshape(-1, 3)
    Y = at[1] + 0.16 * noise(q, seed).reshape(n, m) + 0.10 * noise(q * 2.3, seed + 1).reshape(n, m) + lift * (1 - (2 * X / size[0]) ** 2)
    return settle(np.stack([X + at[0], Y, Z + at[2]], -1), (size[0] / (n - 1), size[1] / (m - 1)), things=things, steps=steps, thick=thick, apart=rest * 0.62, bend=bend, rub=0.6, seed=seed, heavy=1.2)


def _make(job):
    fn, args = job
    return fn(**args) if isinstance(args, dict) else fn(*args)


def let_fall(jobs):
    """All the cloths: what has been laid before is read, and the rest is laid now, four at a time."""
    CLOTHS.mkdir(parents=True, exist_ok=True)
    out, todo = {}, {}
    code = lambda fn: fn.__code__.co_code + repr(fn.__code__.co_consts).encode() if hasattr(fn, "__code__") else b""
    plain = lambda s: re.sub(rb" at 0x[0-9a-f]+", b"", s)
    for key, (fn, args) in jobs.items():
        what = [v.__dict__ if isinstance(v, Bed) else v for v in (args if isinstance(args, tuple) else args.values())]
        names = list(args) if isinstance(args, dict) else []
        mark = hashlib.md5(plain(code(fn)) + plain(code(settle)) + plain(code(grid)) + plain(code(Bed.swell)) + plain(code(Bed.things)) + plain(repr((names, what)).encode())).hexdigest()
        path = CLOTHS / f"{mark}.pickle"
        if path.exists():
            out[key] = pickle.loads(path.read_bytes())
        else:
            todo[key] = (fn, args), path
    if todo:
        with multiprocessing.get_context("fork").Pool(4) as pool:
            for (key, (_, path)), got in zip(todo.items(), pool.imap(_make, [job for job, _ in todo.values()])):
                out[key] = got
                path.write_bytes(pickle.dumps(got))
        print("laid", *todo, flush=True)
    return out


# ------------------------------------------------------------------------------------------------- wood, clay and leather
def timber(k, a, b, wide, high, base, up=UP, seg=0.42, bow=0.010, rough=0.006, edge=0.022, bare=None, ends=False, seed=None, splits=0, hands=0.0, hem=()):
    """A timber as the axe left it: it winds a little, its edges are broken unevenly, and the lime on it has worn off along them. With a
    `bare` it is one of those that are limed each spring with the walls: the grain still stands out under the coats, and where they have come off it is bare. It has `splits` as it dried, and `hands` have darkened a post.
    At `hem`, metres from its foot, it has corners of its own: there what hangs before it ends, and the dark behind that."""
    limed = bare is not None
    m, r, was = k.oak, k.r, k.oak.kind
    if limed:
        k.oak.kind = SILVER
    a, b = np.asarray(a, float), np.asarray(b, float)
    long = float(np.linalg.norm(b - a))
    axis = (b - a) / long
    across = unit(np.cross(axis, up))
    over = np.cross(across, axis)
    n = max(1, round(long / seg / 1.55))
    seed = int(r.integers(1 << 20)) if seed is None else seed
    k.tint(m, vec(1, 1, 1), 0.05)
    base = np.asarray(base, float)
    bare = base * 0.62 if bare is None else np.asarray(bare, float)
    t = np.linspace(0, 1, n + 1)
    if hem:
        t = np.array(sorted([x for x in t if x in (0, 1) or min(abs(x * long - y) for y in hem) > 0.25] + [y / long for y in hem]))
        n = len(t) - 1
    w, h = wide / 2, high / 2
    rings, tones = [], []
    for j, s in enumerate(t):
        g = lambda q, size=1.7: float(noise([(s * long * size, q * 3.1, seed % 89)], seed)[0])
        mid = a + (b - a) * s + across * bow * sin(pi * s) * g(0, 0.3) * 2 + over * bow * sin(pi * s) * g(1, 0.3) * 2
        c = [min(edge * (1 + 0.8 * g(4 + q, 2.3)), w * 0.6, h * 0.6) for q in range(4)]
        ww, hh = [w + rough * g(8 + q, 3.1) for q in range(2)], [h + rough * g(10 + q, 3.1) for q in range(2)]
        ring = [(-ww[0] + c[0], -hh[0]), (ww[1] - c[1], -hh[0]), (ww[1], -hh[0] + c[1]), (ww[1], hh[1] - c[2]), (ww[1] - c[2], hh[1]), (-ww[0] + c[3], hh[1]), (-ww[0], hh[1] - c[3]), (-ww[0], -hh[0] + c[0])]
        rings.append([mid + across * x + over * y for x, y in ring])
        about = 1 - hands * max(exp_((mid[1] - HOUSE.o[1] - 1.18) / 0.42, 0), 0.8 * exp_((mid[1] - HOUSE.o[1]) / 0.30, 0)) if hands else 1.0
        tones.append([(1 + 0.16 * g(20 + q, 1.1)) * (about * vec(1, 1, 1) + (1 - about) * vec(0.10, 0.05, 0.0)) for q in range(8)])
    run = 0.0
    ways = [-over, across - over, across, across + over, over, over - across, -across, -across - over]
    for q in range(8):
        p = (q + 1) % 8
        side = float(np.linalg.norm(rings[0][p] - rings[0][q]))
        m.brush = vec(1, 1, 1)
        if limed:
            run = min(0.11 * q % 0.2, max(0.0, 0.35 - side))
        # Along an edge it has come off for a stretch, and on the face beside it now and then a little.
        worn = np.clip([(0.62 if q % 2 else -0.24) + 1.5 * float(noise([(e * long * 1.9, (q // 2) * 2.3, 7.0)], seed)[0]) for e in t], 0, 1 if q % 2 else 0.55)[:, None]
        hue = base * (1 - worn) + bare * worn
        for j in range(n):
            m.face([rings[j][q], rings[j][p], rings[j + 1][p], rings[j + 1][q]], ways[q], [(run, -t[j] * long), (run + side, -t[j] * long), (run + side, -t[j + 1] * long), (run, -t[j + 1] * long)],
                   tones=[hue[j] * tones[j][q], hue[j] * tones[j][p], hue[j + 1] * tones[j + 1][p], hue[j + 1] * tones[j + 1][q]])
        run += side
    for e in range(splits):
        g = np.random.default_rng(seed + e)
        q, u, c = (2, 6, 0, 4)[(e + seed) % (4 if hands else 3)], g.uniform(0.04, 0.45), g.uniform(0.28, 0.72)
        far, old = u + min(0.5, g.uniform(0.5, 1.5) / long), None
        k.tint(k.clay, vec(0.15, 0.12, 0.09), 0.05)
        for d in np.linspace(u, far, max(3, round((far - u) * long / 0.21))):
            j = min(n - 1, int(d * n))
            x = d * n - j
            one, two = (rings[j][e_] * (1 - x) + rings[j + 1][e_] * x for e_ in (q, (q + 1) % 8))
            c += g.normal(0, 0.016)
            half = 0.0026 * (1 - abs(2 * (d - u) / (far - u) - 1) ** 2) / np.linalg.norm(two - one) + 1e-4
            new = [one + (two - one) * (c + y) + ways[q] * 0.0012 for y in (-half, half)]
            if old is not None:
                k.clay.face([old[0], old[1], new[1], new[0]], ways[q], [(0, 0)] * 4)
            old = new
    if ends:
        m.brush = bare * 0.9
        for ring, way in ((rings[0], -axis), (rings[-1], axis)):
            m.face(ring, way, [(p @ across, p @ over) for p in ring])
    k.oak.kind = was


def plank(k, f, x, y, z, base, chip=0.006, seg=0.0, warp=0.0, seed=0):
    """A board by its box in a frame, along the longest of its sides, with broken edges. `warp` lifts its corners."""
    size = (x[1] - x[0], y[1] - y[0], z[1] - z[0])
    along = int(np.argmax(size))
    mid = [sum(e) / 2 for e in (x, y, z)]
    a, b = list(mid), list(mid)
    a[along], b[along] = (x, y, z)[along]
    a, b = f.at(*a), f.at(*b)
    if along == 1:
        k.beam(a, b, size[0], size[2], base, up=f.z, chip=chip, cut=seg)
    elif along == 0:
        k.beam(a + UP * warp * k.r.uniform(-1, 1), b + UP * warp * k.r.uniform(-1, 1), size[2], size[1], base, chip=chip, cut=seg)
    else:
        k.beam(a + UP * warp * k.r.uniform(-1, 1), b + UP * warp * k.r.uniform(-1, 1), size[0], size[1], base, chip=chip, cut=seg)


def round_(k, m, f, rings, n=16, wobble=0.0, squash=1.0, seed=0, tones=None, board=False):
    """Something thrown or turned, which need not be quite round. `m` is a Scrap or a mesh. What is cut out of a `board` has the grain of that."""
    a = 2 * pi * np.arange(n + 1) / n
    way = np.stack([np.cos(a), np.sin(a) * squash], 1)
    wob = 1 + wobble * np.sin(a * 2 + seed) + wobble * 0.5 * np.sin(a * 3 + seed * 2)
    run = 0.0
    for j, ((r0, y0), (r1, y1)) in enumerate(zip(rings, rings[1:])):
        step = hypot(r1 - r0, y1 - y0)
        if step < 1e-6:
            continue
        rise = (y1 - y0) / step, -(r1 - r0) / step
        for i in range(n):
            c0, c1 = way[i] * wob[i], way[i + 1] * wob[i + 1]
            q = [f.at(r0 * c0[0], y0, r0 * c0[1]), f.at(r0 * c1[0], y0, r0 * c1[1]), f.at(r1 * c1[0], y1, r1 * c1[1]), f.at(r1 * c0[0], y1, r1 * c0[1])]
            nn = [f.way(c[0] * rise[0], rise[1], c[1] * rise[0]) for c in (way[i], way[i + 1], way[i + 1], way[i])]
            wide = 2 * pi * max(r0, r1) / n
            uv = [(i * wide, -run), (i * wide + wide, -run), (i * wide + wide, -run - step), (i * wide, -run - step)]
            if board:
                uv = [((e - f.o) @ f.x + 0.5 * ((e - f.o) @ f.y), (e - f.o) @ f.z) for e in q]
            m.face(q, sum(nn), uv, nn, None if tones is None else [tones[j], tones[j], tones[j + 1], tones[j + 1]])
        run += step


def handle(k, m, f, a, b, out, r=0.009, flat_=1.0, n=6, sides=5):
    """A strap of clay or iron from one height of a pot to another: a and b are (radius, height)."""
    t = np.linspace(0, 1, n + 1)
    c = np.stack([a[0] + (b[0] - a[0]) * t + out * np.sin(pi * t) ** 0.8, a[1] + (b[1] - a[1]) * t + out * 0.35 * np.sin(pi * t)], 1)
    along = np.gradient(c, axis=0)
    along /= np.linalg.norm(along, axis=1, keepdims=True)
    q = 2 * pi * np.arange(sides) / sides
    ring = lambda e, g: (c[e][0] + r * 0.85 * cos(g) * along[e][1], c[e][1] - r * 0.85 * cos(g) * along[e][0], r * 1.25 * flat_ * sin(g))
    for e in range(n):
        for g, h in zip(q, np.roll(q, -1)):
            mid = (g + h) / 2 + pi * (h < g)
            m.face([f.at(*ring(e, g)), f.at(*ring(e, h)), f.at(*ring(e + 1, h)), f.at(*ring(e + 1, g))], f.way(cos(mid) * along[e][1], -cos(mid) * along[e][0], sin(mid)), [(0, e * 0.02), (0.01, e * 0.02), (0.01, e * 0.02 + 0.02), (0, e * 0.02 + 0.02)], tones=[1.0 + 0.10 * cos(mid)] * 4)


PANES = ((0.45, 1.35, 22.50), (4.35, 1.35, 27.55), (7.85, 1.35, 27.55))


def glint(k, f, first, much=0.5):
    """What is glazed gives back the window, at the same place by day and the flame by night, near enough."""
    to, here = k.m_glaze.to, f.at(0, 0.1, 0)
    pane = min((HOUSE.at(*p) for p in PANES), key=lambda p: np.linalg.norm(p - here))
    half = unit(unit(pane - here) + unit(HOUSE.at(4.8, 1.6, 22.0) - here) * 0.8)
    for j in range(first, len(to.p)):
        shine = max(0.0, float(np.dot(to.n[j], half)))
        to.c[j] = np.asarray(to.c[j]) * (1 + 0.5 * shine**3) + vec(0.62, 0.62, 0.58) * much * shine**26


def pot(k, f, kind, colour, size=1.0, full=None):
    """The crockery of the house: basin, ewer, jug, mug, cup, pot (for the night), crock."""
    first = len(k.m_glaze.to.p)
    m = k.m_glaze
    k.tint(m, colour, 0.08)
    s, seed = size, k.r.uniform(0, 6)
    forms = dict(
        basin=[(0.085, 0), (0.095, 0.008), (0.16, 0.055), (0.185, 0.085), (0.205, 0.092), (0.203, 0.100), (0.180, 0.092), (0.150, 0.055), (0.09, 0.020), (0, 0.016)],
        ewer=[(0.052, 0), (0.060, 0.006), (0.052, 0.02), (0.095, 0.085), (0.102, 0.130), (0.078, 0.195), (0.045, 0.235), (0.048, 0.285), (0.058, 0.300), (0.050, 0.298), (0.038, 0.26), (0.036, 0.235), (0, 0.20)],
        jug=[(0.055, 0), (0.062, 0.006), (0.088, 0.06), (0.090, 0.095), (0.062, 0.150), (0.056, 0.185), (0.063, 0.200), (0.054, 0.198), (0.048, 0.17), (0, 0.12)],
        mug=[(0.036, 0), (0.041, 0.006), (0.036, 0.014), (0.050, 0.046), (0.050, 0.072), (0.038, 0.100), (0.041, 0.122), (0.036, 0.121), (0.034, 0.10), (0, 0.06)],
        cup=[(0.026, 0), (0.030, 0.005), (0.040, 0.035), (0.044, 0.062), (0.039, 0.062), (0.033, 0.035), (0, 0.022)],
        pot=[(0.070, 0), (0.078, 0.006), (0.108, 0.05), (0.112, 0.085), (0.098, 0.125), (0.100, 0.138), (0.122, 0.146), (0.120, 0.153), (0.092, 0.142), (0.095, 0.10), (0, 0.06)],
        crock=[(0.075, 0), (0.085, 0.01), (0.105, 0.09), (0.100, 0.17), (0.082, 0.205), (0.092, 0.222), (0.080, 0.222), (0.072, 0.20), (0, 0.15)],
    )[kind]
    rings = [(a * s, b * s) for a, b in forms]
    out = len([1 for a, b in zip(forms, forms[1:]) if b[1] > a[1]])
    tones = [1.0] * len(rings)
    top = max(range(len(rings)), key=lambda j: rings[j][1])
    for j in range(top + 1, len(rings)):
        tones[j] = 0.72
    for j in range(2):
        tones[j] = 0.6
    round_(k, m, f, rings, 16 if kind in ("basin", "pot") else 12, 0.012, seed=seed, tones=tones)
    hold = dict(ewer=((0.050, 0.28), (0.088, 0.13), 0.055), jug=((0.056, 0.185), (0.085, 0.08), 0.045), mug=((0.038, 0.105), (0.048, 0.045), 0.030), pot=((0.106, 0.125), (0.104, 0.045), 0.045)).get(kind)
    if hold:
        k.tint(m, colour, 0.02)
        handle(k, m, f, tuple(v * s for v in hold[0]), tuple(v * s for v in hold[1]), hold[2] * s, 0.0085 * s + 0.002)
    glint(k, f, first, 0.22 if kind == "crock" else 0.85)
    if full is not None:
        at = dict(basin=(0.155, 0.060), ewer=(0.038, 0.262), jug=(0.046, 0.165), mug=(0.038, 0.085), cup=(0.036, 0.045), pot=(0.093, 0.10), crock=(0.076, 0.19))[kind]
        if kind == "basin":
            pool(k, f, at[0] * s, at[1] * s, full, seed)
            return
        k.tint(k.clay, full, 0.02)
        k.lathe(k.clay, f, [(at[0] * s, at[1] * s), (0, at[1] * s + 0.0005)], 16)


@made_of(CLEFT)
def pail(k, f, r=0.14, high=0.26, base=WORN * 0.9, full=None, bail=True, down=True):
    """Staves and two hoops, and a bail of iron."""
    k.tint(k.oak, base, 0.08)
    n = 15
    for j in range(n):
        a, b = 2 * pi * j / n + 0.012, 2 * pi * (j + 1) / n - 0.012
        t = k.r.uniform(0.82, 1.12)
        rim = high + k.r.uniform(-0.004, 0.004)
        for (r0, y0), (r1, y1), s in (((r * 0.88, 0), (r, rim), 1), ((r - 0.014, rim), (r * 0.88 - 0.014, 0.03), -1)):
            q = [f.at(r0 * cos(a), y0, r0 * sin(a)), f.at(r0 * cos(b), y0, r0 * sin(b)), f.at(r1 * cos(b), y1, r1 * sin(b)), f.at(r1 * cos(a), y1, r1 * sin(a))]
            k.oak.face(q, f.way(cos((a + b) / 2) * s, 0, sin((a + b) / 2) * s), [(j * 0.06, 0), (j * 0.06 + 0.05, 0), (j * 0.06 + 0.05, -high), (j * 0.06, -high)], tones=[t * 0.7, t * 0.7, t, t])
        q = [f.at(r * cos(a), rim, r * sin(a)), f.at(r * cos(b), rim, r * sin(b)), f.at((r - 0.014) * cos(b), rim, (r - 0.014) * sin(b)), f.at((r - 0.014) * cos(a), rim, (r - 0.014) * sin(a))]
        k.oak.face(q, f.y, [(0, 0), (0.05, 0), (0.05, 0.014), (0, 0.014)], tones=[t] * 4)
    k.tint(k.clay, SOOT * 0.7, 0)
    k.lathe(k.clay, f, [(r, 0.004), (0, 0.004)], 15)
    k.lathe(k.clay, f, [(r * 0.87, 0.032), (0, 0.033)], 15)
    for y in (0.18, 0.72):
        rr = r * (0.88 + 0.12 * y) + 0.003
        k.tint(k.m_rust, vec(0.06, 0.055, 0.052), 0.1)
        k.lathe(k.m_rust, f, [(rr, high * y - 0.013), (rr + 0.002, high * y), (rr + 0.001, high * y + 0.013)], 20)
    if full is not None:
        pool(k, f, r * 0.95 - 0.014, high * 0.66, full, r * 50)
    if bail:
        k.tint(k.m_rust, vec(0.055, 0.05, 0.048), 0.05)
        old = None
        for j in range(11):
            a = pi * j / 10
            out = -0.25 if down else 1.0
            p = f.at(r * 1.03 * cos(a), high * 0.9 + (r * 0.9 * sin(a) if not down else -0.05 * sin(a)), 0.0 if not down else (r * 1.05) * sin(a))
            if old is not None:
                k.pole(old, p, 0.005, k.m_rust.brush, k.m_rust, 5, 1.0, ends=False, spread=0)
            old = p


def boot(k, f, high=0.30, size=1.0, colour=vec(0.085, 0.050, 0.030), slump=0.0, lean=0.0, side=1, cuff=None, wear=1.0, seed=1, n=10):
    """A turned boot, toes along Z: one skin from the top of the shaft round the heel out to the toe, with the creases of whoever walks in it, and its
    thin sole."""
    r = np.random.default_rng(seed)
    s = size
    rows = []  # (y, z) of the middle, the half width, how far it goes to the heel and to the toe, and how the ring leans.
    shaft = [1.0, 0.80, 0.60, 0.42, 0.24, 0.07] if high > 0.27 else [1.0, 0.70, 0.38, 0.07]
    ankle = 0.095 * s
    for t in shaft:
        y = ankle + (high - ankle) * t
        sag = slump * sin(t * pi * 0.8) * 0.032
        wide = (0.040 + 0.020 * t ** 1.5) * s
        crease = 1 + (0.03 + 0.045 * slump) * sin(t * 13 + seed) * (1 - t * 0.5)
        drop = -slump * 0.10 * t * high
        rows.append(((y + drop, -0.035 * s - sag + lean * 0.10 * t + 0.012 * slump * sin(t * 9 + seed)), wide * crease, 0.0))
    top = []
    for (y, z), w, _ in rows:
        ring = []
        for j in range(n):
            a = 2 * pi * j / n
            w_ = w * (1 + 0.022 * slump * sin(2 * a + 23 * y / high + seed))
            ring.append((side * w_ * cos(a) * 0.92 + 0.5 * lean * 0.05 * (y / high), y + 0.006 * sin(a * 2 + seed) * (y > high * 0.8), z + w * 1.12 * sin(a)))
        top.append(ring)
    # The foot: rings that lean over, from the ankle to the toe.
    foot = []
    for t, high_, wide, z in ((0.0, 0.098, 0.036, -0.030), (0.18, 0.090, 0.037, 0.010), (0.38, 0.075, 0.040, 0.045), (0.62, 0.058, 0.044, 0.090), (0.88, 0.040, 0.037, 0.137), (1.0, 0.026, 0.016, 0.163)):
        foot.append((t, high_ * s, wide * s, z * s))
    bend = lambda z: side * 0.010 * s * sin(np.clip((z / s + 0.07) / 0.24, 0, 1) * pi)  # The foot is a right or a left one.
    low = []
    last = top[-1]
    heel = -0.088 * s
    for t, hh, ww, z in foot:
        ring = []
        for j in range(n):
            a = 2 * pi * j / n
            x = side * ww * cos(a)
            up = 0.5 + 0.5 * sin(a)
            # Above, the ring lies over the instep. Below, it goes along the sole, from the heel on.
            zz = z * (up) + (heel + (0.155 * s - heel) * min(1, t * 0.9 + 0.1)) * (1 - up)
            lift = 0.010 * s * max(0, t - 0.7) / 0.3
            y = 0.006 + lift + (hh - lift) * up ** (0.72 if t < 0.95 else 1.0) * (1 + 0.05 * sin(t * 24 + seed) * (0.3 < t < 0.8))
            ring.append((x * (1.0 if up > 0.1 else 0.92) + bend(zz), y, zz))
        low.append(ring)
    # The heel closes under the shaft.
    back = [[(side * 0.036 * s * cos(2 * pi * j / n) * (0.95 - 0.1 * q), ankle * (1 - q * 0.0), 0) for j in range(n)] for q in (0,)]
    p = np.array(top[:-1])
    m = k.m_leather
    sheets = np.array(top)
    tone = np.array([[0.75 + 0.35 * (i / len(top)) for _ in range(n)] for i in range(len(top))])
    # Its point is shut.
    low.append([tuple(np.mean(low[-1], 0) + (0, -0.002, 0.005 * s))] * n)
    join_ = np.array(low)
    # The ring where both meet: its back goes down to the heel.
    grid_ = np.concatenate([sheets, join_[:1] * 0 + np.array([[(x, y if sin(2 * pi * j / n) > -0.2 else max(0.045 * s, y * 0.5), z if sin(2 * pi * j / n) > -0.2 else heel * 0.98) for j, (x, y, z) in enumerate(top[-1])]]), join_])
    q = np.swapaxes(grid_, 0, 1)
    shade = np.ones(q.shape[:2])
    shade *= 1 + 0.07 * noise(q.reshape(-1, 3) * 22, seed).reshape(shade.shape)
    dust = np.clip(1 - q[:, :, 1] / (0.07 * s), 0, 1) * 0.8 * wear
    col = np.asarray(colour)
    mud = vec(0.20, 0.155, 0.10)
    mean = lambda i, j: (dust[i, j] + dust[i, j + 1]) / 2
    if side > 0:
        q = q[::-1]
        dust, shade = dust[::-1], shade[::-1]
    lay(k, "leather", f, q, lambda i, j: cuff if cuff is not None and j < 1 else col * (1 - mean(i, j)) + mud * mean(i, j), per=(8, 6), both=False, around=True, tone=shade, folds=0.8, flat=0)
    # What one sees into from above.
    c, rim = (q[:, 1].mean(0) + q[:, 2].mean(0)) / 2, q[:, 0]
    c = c * 0.3 + rim.mean(0) * 0.7
    c[1] = rim[:, 1].min() - 0.030
    k.tint(m, (cuff if cuff is not None else col) * 0.30, 0)
    rim = rim + ways_of(q, True)[:, 0] * 0.0025  # where `lay` has drawn its edge, so that nothing shines through between them
    within = rim + (rim.mean(0) - rim) * 0.15 - (0, 0.0015, 0)
    for one, two, a_, b_ in zip(rim, np.roll(rim, -1, 0), within, np.roll(within, -1, 0)):
        k.tint(m, (cuff if cuff is not None else col) * 0.72, 0)
        m.face([f.at(*one), f.at(*two), f.at(*b_), f.at(*a_)], f.y, [(0.02, 0.02), (0.07, 0.02), (0.07, 0.026), (0.02, 0.026)])
        k.tint(m, (cuff if cuff is not None else col) * 0.36, 0)
        m.face([f.at(*a_), f.at(*b_), f.at(*c)], f.y, [(0.02, 0.03), (0.07, 0.03), (0.04, 0.09)], tones=[1.0, 1.0, 0.2])
    # The seam down its inner side, where the one piece of the upper is closed.
    col_ = min(range(n), key=lambda j: side * q[j, 2, 0])
    k.m_leather.brush = col * 0.35
    for j in range(0, 7):
        one, two = q[col_, j], q[col_, j + 1]
        k.m_leather.face([f.at(*(e + (-side * 0.0016, 0, t))) for e, t in ((one, -0.0022), (one, 0.0022), (two, 0.0022), (two, -0.0022))], f.x * -side, [(0, 0), (0.004, 0), (0.004, 0.04), (0, 0.04)])
    if high < 0.30:
        # Laced down the outside with a thong.
        out = max(range(n), key=lambda j: side * q[j, 1, 0] + 0.5 * q[j, 1, 2])
        k.m_leather.brush = col * 0.30
        mid = q[:, 1].mean(0)
        for j in range(0, 4):
            one, two = q[(out - 1) % n, j] * 0.45 + q[out, j] * 0.55, q[(out + 1) % n, j + 1] * 0.45 + q[out, j + 1] * 0.55
            if j % 2:
                one, two = q[(out + 1) % n, j] * 0.45 + q[out, j] * 0.55, q[(out - 1) % n, j + 1] * 0.45 + q[out, j + 1] * 0.55
            way = (one + two) / 2 - mid
            way = way / np.linalg.norm(way) * 0.0022
            k.m_leather.face([f.at(*(e + way + (0, t, 0))) for e, t in ((one, -0.0022), (one, 0.0022), (two, 0.0022), (two, -0.0022))], f.way(*way), [(0, 0), (0.004, 0), (0.004, 0.04), (0, 0.04)])
    else:
        # A strap about the ankle, and the knob of leather that it goes over.
        band = [(c + (p_ - c) * (1.05, 1, 1.05)) for c, p_ in (((q[:, 3] * 0.55 + q[:, 4] * 0.45).mean(0), q[:, 3] * 0.55 + q[:, 4] * 0.45), ((q[:, 3] * 0.25 + q[:, 4] * 0.75).mean(0), q[:, 3] * 0.25 + q[:, 4] * 0.75))]
        k.tint(m, col * 0.45, 0.05)
        mid = (band[0].mean(0) + band[1].mean(0)) / 2
        for j in range(n):
            i = (j + 1) % n
            m.face([f.at(*band[0][j]), f.at(*band[0][i]), f.at(*band[1][i]), f.at(*band[1][j])], f.way(*((band[0][j] + band[1][i]) / 2 - mid)), [(0, 0), (0.02, 0), (0.02, 0.02), (0, 0.02)])
        out = max(range(n), key=lambda j: side * band[0][j][0] + 0.4 * band[0][j][2])
        k.ball(k.clay, f.at(*((band[0][out] + band[1][out]) / 2)), 0.008) if hasattr(k, "ball") else k.pole(f.at(*((band[0][out] + band[1][out]) / 2)), f.at(*((band[0][out] + band[1][out]) / 2 + ((band[0][out] - mid) * (0.2, 0, 0.2)))), 0.008, col * 0.5, k.m_leather, 6, 0.8)
    # The sole.
    line = [(-0.088, 0.0), (-0.080, 0.022), (-0.045, 0.031), (0.0, 0.030), (0.06, 0.040), (0.105, 0.043), (0.145, 0.032), (0.166, 0.010), (0.166, -0.008), (0.145, -0.028), (0.105, -0.038), (0.06, -0.036), (0.0, -0.028), (-0.045, -0.029), (-0.080, -0.021)]
    ring = [((x * side + bend(z * s) / s) * s, z * s) for z, x in line]
    ring = [(x * 1.02, z * 1.0) for x, z in ring]
    k.tint(m, col * 0.35 + vec(0.060, 0.045, 0.030), 0.1)
    lift = lambda z: 0.012 * s * float(np.clip((z / s - 0.085) / 0.08, 0, 1))
    for (x0, z0), (x1, z1) in zip(ring, ring[1:] + ring[:1]):
        m.face([f.at(x0, lift(z0) * 0.6, z0), f.at(x1, lift(z1) * 0.6, z1), f.at(x1, 0.007 + lift(z1), z1), f.at(x0, 0.007 + lift(z0), z0)], f.way((x0 + x1) / 2, 0, (z0 + z1) / 2 - 0.03 * s), [(0, 0), (0.04, 0), (0.04, 0.009), (0, 0.009)])
    m.face([f.at(x, 0.007 + lift(z), z) for x, z in ring], f.y, [(x, z) for x, z in ring])


def clog(k, f, side=1, colour=vec(0.30, 0.215, 0.135), seed=1):
    """A shoe cut out of one piece of alder: hollow, with a raised point, a thick sole and the marks of the knife."""
    n, z = 16, np.array([-0.118, -0.112, -0.085, -0.045, 0.0, 0.032, 0.040, 0.075, 0.110, 0.140, 0.158, 0.163])
    wide = np.interp(z, (-0.118, -0.112, -0.085, -0.03, 0.03, 0.08, 0.12, 0.15, 0.163), (0.010, 0.026, 0.038, 0.039, 0.045, 0.050, 0.040, 0.020, 0.004))
    high = np.interp(z, (-0.118, -0.09, -0.03, 0.03, 0.06, 0.12, 0.163), (0.050, 0.062, 0.056, 0.072, 0.076, 0.062, 0.060))
    low = np.interp(z, (-0.118, -0.10, 0.06, 0.12, 0.163), (0.010, 0.0, 0.0, 0.010, 0.046))
    a = 2 * pi * np.arange(n) / n + pi / n
    c, up = np.cos(a)[:, None], np.sin(a)[:, None]
    y = (low + high) / 2 + (high - low) / 2 * np.sign(up) * np.abs(up) ** 0.75
    x = wide * np.sign(c) * np.abs(c) ** 0.8 * np.where(up < 0, 0.86, 1)
    # Where the foot goes in.
    in_ = (up > 0.45) & (z > -0.10) & (z < 0.036)
    y, x = np.where(in_, 0.022, y), np.where(in_, x * 0.92, x)
    p = np.stack([side * (x + 0.012 * np.sin(np.clip((z + 0.1) / 0.26, 0, 1) * pi)), y, np.broadcast_to(z, (n, len(z)))], -1)
    p = p + 0.0014 * noise(p.reshape(-1, 3) * 70, seed).reshape(n, -1)[..., None] * ~in_[..., None]
    lay(k, "leather", f, p[::-side], lambda i, j: colour, per=(8, 6), both=False, around=True, tone=np.where(in_, 0.45, 1.0 + 0.06 * np.sin(z * 90))[::-side], folds=0.3, flat=0)


def hat(k, f, colour, r=0.085, high=0.11, brim=0.055, droop=0.02, seed=1, dent=0.0):
    """Felt, and not new. It hangs by its crown, so the frame looks out of the wall."""
    n = 23
    a = 2 * pi * np.arange(n) / n
    rows = [(r + brim * 0.80, 0.030 - droop), (r + brim * 0.62, 0.008 - droop * 0.4), (r + 0.008, 0.0), (r, 0.012), (r * 0.99, high * 0.45), (r * 0.90, high * 0.78), (r * 0.62, high * 0.98), (r * 0.006, high * 1.04)]
    p = np.array([[(rr * cos(q) * (1 + 0.05 * sin(2 * q + seed)), y + (0.016 * sin(2 * q + seed * 3) + 0.008 * sin(3 * q + seed)) * (rr > r), rr * sin(q)) for rr, y in rows] for q in a])
    p[:, :, 1] -= dent * np.exp(-((p[:, :, 0] - 0.02) ** 2 + p[:, :, 2] ** 2) / 0.0016) * (p[:, :, 1] > high * 0.7)
    lay(k, "felt", f, p, colour, per=(5, 6), both=True, thick=0.004, around=True, folds=0.6)


def lump(k, name, f, rings, colour, n=16, wobble=0.10, seed=1, per=(8, 6), squash=(1, 1), both=False, pleats=(0, 0.0, 0.5), lean=(0.0, 0.0)):
    """Something soft and full: a bundle, a sack."""
    a = 2 * pi * np.arange(n) / n
    p = np.array([[(rr * cos(q) * squash[0], y, rr * sin(q) * squash[1]) for rr, y in rings] for q in a])
    out = noise(p.reshape(-1, 3) * 7.0, seed).reshape(p.shape[:2]) * wobble + noise(p.reshape(-1, 3) * 16.0, seed + 1).reshape(p.shape[:2]) * wobble * 0.5
    up = np.array([y for _, y in rings]) / max(y for _, y in rings)
    if pleats[0]:
        out = out + pleats[1] * np.cos(a * pleats[0] + 0.8 * np.sin(a * 2 + seed))[:, None] * np.clip((up - pleats[2]) / (1 - pleats[2]), 0, 1) ** 0.7
    p[:, :, 0] *= 1 + out
    p[:, :, 2] *= 1 + out
    p[:, 1:-1, 1] *= 1 + out[:, 1:-1] * 0.4
    p[:, :, 0] += lean[0] * up**2
    p[:, :, 2] += lean[1] * up**2
    p[:, :, 1] *= 1 - 0.5 * hypot(*lean) * np.cos(a - atan2(lean[1], lean[0]))[:, None] * up
    lay(k, name, f, p, colour, per=per, both=both, around=True, folds=0.9)
    return p


def rolled(k, name, f, wide, r, colour, turns=2.5, per=(6, 6), seed=1):
    """A mattress or a mat rolled up, along X, tied twice with cord."""
    n = 21
    t = np.linspace(0, 1, n)
    a = -pi / 2 + 2 * pi * turns * (1 - t)
    rr = r * (0.20 + 0.80 * (1 - t) * 1.0)
    m = 5
    X = np.linspace(-wide / 2, wide / 2, m)
    p = np.zeros((n, m, 3))
    for j, x in enumerate(X):
        w = 1 + 0.05 * noise(np.stack([a * 1.3, a * 0 + x * 4, a * 0], 1), seed)
        tied = 1 - 0.10 * (abs(abs(x) - wide * 0.27) < wide * 0.07)
        p[:, j] = np.stack([x + 0.02 * np.sin(a * 0.7 + seed), r + rr * w * tied * np.sin(a) * 0.94, rr * w * tied * np.cos(a)], 1)
    lay(k, name, f, p[::-1], colour, per=per, both=True, thick=0.022, folds=0.3)
    for s in (-1, 1):
        ring = [f.at(s * wide * 0.27 + 0.006 * sin(q * 2), r + r * 0.96 * sin(q), r * 0.985 * cos(q)) for q in np.linspace(0, 2 * pi, 15)]
        for u, v in zip(ring, ring[1:]):
            k.pole(u, v, 0.005, ROPE, k.m_rope, 5, 1.0, ends=False, spread=0.03)


def folded(k, name, f, wide, deep, high, colour, layers=3, per=(6, 6), seed=1, turn=False):
    """A blanket laid together. Its folds look out towards Z."""
    r = np.random.default_rng(seed)
    prof, side = [(-deep / 2, 0.0)], 1
    h = high / layers
    for j in range(layers):
        y0 = j * h
        reach = deep / 2 - r.uniform(0, 0.02)
        prof += [(reach - h * 0.5, y0 + 0.002)] + [(reach - h * 0.5 + h * 0.55 * cos(a), y0 + h / 2 + h / 2 * sin(a)) for a in np.linspace(-pi / 2 * 0.75, pi / 2 * 0.75, 3)] + ([(reach - h * 0.6, y0 + h * 0.97)] if j < layers - 1 else [])
    prof += [(0.0, high * 1.02), (-deep / 2, high)]
    n = 5
    X = np.linspace(-wide / 2, wide / 2, n)
    p = np.zeros((n, len(prof), 3))
    for i, x in enumerate(X):
        for j, (z, y) in enumerate(prof):
            g = noise([(x * 7, j * 0.9, 1.0)], seed)[0]
            e = noise([(x * 11, j * 1.7, 4.0)], seed + 1)[0]
            sink = 1 - 0.13 * abs(2 * x / wide) ** 5 - 0.06 * np.clip((z / deep + 0.5), 0, 1) ** 3
            c = abs(2 * x / wide) ** 5 * abs(2 * z / deep) ** 5
            p[i, j] = (x * (1 + 0.035 * sin(j * 1.7 + seed) - 0.04 * c) + 0.008 * e * (abs(2 * x / wide) > 0.9), y * sink * (1 - 0.04 * c) + (0.010 * g + 0.005 * e) * (y > 0.01), z * (1 - 0.04 * c) + 0.016 * g + 0.006 * e)
    lay(k, name, f, p[::-1], colour, per=per, both=False, folds=0.5, turn=turn)
    # Its ends, where one sees the layers.
    m = Scrap(k, name)
    for i, s in ((0, -1), (n - 1, 1)):
        for j in range(layers):
            y0, y1 = j * h * 0.92, (j + 1) * h * 0.92
            x = s * (wide / 2 - 0.004 - 0.012 * r.random())
            c = np.asarray(colour(0, 2) if callable(colour) else colour)
            k.tint(m, c * 0.85, 0.06)
            zs = (-deep / 2, deep / 2 - h * 0.35)
            for a, b in zip(zs, zs[1:]):
                m.face([f.at(x, y0 + 0.004, a), f.at(x, y0 + 0.004, b), f.at(x + s * 0.008, (y0 + y1) / 2, b), f.at(x + s * 0.008, (y0 + y1) / 2, a)], f.way(s, -0.5, 0), [(0, 0), (0.1, 0), (0.1, 0.03), (0, 0.03)])
                m.face([f.at(x + s * 0.008, (y0 + y1) / 2, a), f.at(x + s * 0.008, (y0 + y1) / 2, b), f.at(x, y1 - 0.002, b), f.at(x, y1 - 0.002, a)], f.way(s, 0.5, 0), [(0, 0), (0.1, 0), (0.1, 0.03), (0, 0.03)])


def basket(k, f, r=0.20, high=0.24, colour=vec(0.30, 0.20, 0.10), flare=1.15, grips=True):
    m = k.m_wicker
    k.tint(m, colour, 0.08)
    round_(k, m, f, [(r * 0.86, 0), (r * 0.95, high * 0.3), (r * flare * 0.97, high * 0.75), (r * flare, high), (r * flare - 0.018, high), (r * flare * 0.9, high * 0.7), (r * 0.8, 0.02), (0, 0.02)], 18, 0.02, tones=[0.7, 1, 1, 1, 0.9, 0.6, 0.4, 0.4])
    ring = [f.at((r * flare - 0.006) * cos(a) * (1 + 0.02 * sin(2 * a)), high + 0.004, (r * flare - 0.006) * sin(a)) for a in np.linspace(0, 2 * pi, 19)]
    for a, b in zip(ring, ring[1:]):
        k.pole(a, b, 0.012, colour * 1.1, k.m_rope, 6, 1.0, ends=False, spread=0.06)
    if grips:
        for s in (-1, 1):
            old = None
            for j in range(8):
                a = pi * j / 7
                p = f.at(s * (r * flare + 0.004), high + 0.055 * sin(a), 0.07 * cos(a))
                if old is not None:
                    k.pole(old, p, 0.010, colour, k.m_rope, 5, 1.0, ends=False, spread=0.05)
                old = p


def strap(k, f, points, wide, colour, way, thick=0.004):
    """A belt or a strap of leather through points, flat towards `way`."""
    m = k.m_leather
    k.tint(m, colour, 0.05)
    run = 0.0
    way = np.asarray(way, float)
    pts = [np.asarray(p, float) for p in points]
    for a, b in zip(pts, pts[1:]):
        d = unit(b - a)
        out = unit(way - d * (way @ d))
        s = np.cross(d, out) * wide / 2
        long = np.linalg.norm(b - a)
        for g in (1, -1):
            m.face([f.at(*(a - s + out * g * thick / 2)), f.at(*(a + s + out * g * thick / 2)), f.at(*(b + s + out * g * thick / 2)), f.at(*(b - s + out * g * thick / 2))], f.way(*(out * g)), [(0, run), (wide, run), (wide, run + long), (0, run + long)])
        for g in (1, -1):
            m.face([f.at(*(a + s * g - out * thick / 2)), f.at(*(b + s * g - out * thick / 2)), f.at(*(b + s * g + out * thick / 2)), f.at(*(a + s * g + out * thick / 2))], f.way(*(s * g)), [(0, 0), (long, 0), (long, 0.004), (0, 0.004)])
        run += long


def sack(k, w, x, y, colour, seed=1):
    """What one carries one's things in: a sack, tied at the neck, by its cord on a peg."""
    f = w.on(x, y - 0.40, 0.115)
    lump(k, "hemp", f, [(0.02, 0.0), (0.095, 0.008), (0.130, 0.07), (0.122, 0.16), (0.080, 0.245), (0.030, 0.300), (0.024, 0.315), (0.048, 0.345), (0.060, 0.375)], colour, 18, 0.12, seed, per=(4, 4), squash=(1.10, 0.72), both=True, pleats=(7, 0.16, 0.45))
    for s in (-1, 1):
        k.pole(f.at(0.024 * s, 0.308, 0.0), w.at(x + 0.008 * s, y + 0.024, 0.075), 0.004, ROPE * 0.7, k.m_rope, 4, 1.0, ends=False)
    k.pole(f.at(0, 0.298, 0), f.at(0, 0.318, 0), 0.028, ROPE * 0.7, k.m_rope, 9, 1.0)


@made_of(lambda f, b: dict(west_1=SILVER, west_2=PINE, west_3=ELM, corner=GREY_OAK, window=SMOKED, east_4=SAWN, east_3=ASH, east_2=CLEFT, east_1=CLEFT)[b.name])
def bedstead(k, f, b):
    r, L, W, h = k.r, b.long, b.wide, b.high
    wood = np.asarray(b.wood, float)
    if b.kind in ("posts", "painted"):
        tall, low = (0.94, 0.60) if b.kind == "posts" else (0.80, 0.46)
        for x, y in ((0.035, tall), (L - 0.035, low)):
            for z in (0.035, W - 0.035):
                timber(k, f.at(x, -0.01, z), f.at(x + r.uniform(-0.006, 0.006), y - 0.05 - (b.kind == "painted") * r.uniform(0, 0.07), z), 0.072, 0.072, wood * 0.85, up=f.x, seg=0.3, bow=0.004, rough=0.002, edge=0.012, ends=b.kind == "painted")
                g = f.on(x, y - 0.055, z)
                k.tint(k.oak, wood * 0.8, 0.05)
                if b.kind != "painted":
                    k.lathe(k.oak, g, [(0.040, 0), (0.036, 0.022), (0.018, 0.040), (0, 0.044)], 8)
        for j, (y0, y1) in enumerate(((h + 0.10, h + 0.30), (h + 0.31, tall - 0.10))[:2 if b.kind == "posts" else 1]):
            plank(k, f, (0.022, 0.046), (y0, y1), (0.06, W - 0.06), wood * r.uniform(0.85, 1.05), 0.006)
        for z in (0.03, W - 0.03):
            timber(k, f.at(0.05, h - 0.055, z), f.at(L - 0.05, h - 0.055 + r.uniform(-0.008, 0.008), z), 0.042, 0.15, wood, seg=0.45, bow=0.006, rough=0.003, edge=0.010)
            for x in (0.035, L - 0.035):
                s = 1 if z > W / 2 else -1
                for y in (h - 0.02, h - 0.09):
                    k.pole(f.at(x, y, z), f.at(x, y, z + s * 0.018), 0.009, wood * 0.6, n=6)
        plank(k, f, (L - 0.05, L - 0.02), (h - 0.13, b.foot - 0.05 if b.foot else h + 0.02), (0.05, W - 0.05), wood * 0.95, 0.008, warp=0.004)
        plank(k, f, (0.02, 0.05), (h - 0.13, h + 0.04), (0.05, W - 0.05), wood * 0.8, 0.008)
    elif b.kind == "box":
        # A bunk out of a boat: wide planks, lapped, with a strake cut down for whoever gets in.
        for z, out in ((0.0, -1), (W, 1)):
            for j in range(2):
                y0, y1 = 0.05 + j * 0.155, 0.05 + (j + 1) * 0.155 + 0.018
                zz = z + out * (0.004 + 0.012 * (1 - j)) - out * 0.02
                timber(k, f.at(0.0, (y0 + y1) / 2, zz), f.at(L, (y0 + y1) / 2 + r.uniform(-0.004, 0.004), zz), 0.026, y1 - y0, wood * r.uniform(0.85, 1.1), seg=0.5, bow=0.004, rough=0.002, edge=0.008)
                for x in np.linspace(0.12, L - 0.12, 7):
                    k.pole(f.at(x, y0 + 0.02, zz + out * 0.012), f.at(x, y0 + 0.02, zz + out * 0.017), 0.008, vec(0.07, 0.05, 0.04), k.m_rust, 6, 0.7, spread=0.05)
        k.tint(k.m_ticking, vec(0.40, 0.34, 0.25), 0.05)
        for z, s in ((0.0, 1), (W, -1)):
            xs = np.linspace(0.02, L - 0.02, 9)
            for a, c in zip(xs, xs[1:]):
                k.m_ticking.face([f.at(a, 0.350, z + s * 0.02), f.at(c, 0.350, z + s * 0.02), f.at(c, 0.395, z + s * 0.13), f.at(a, 0.395, z + s * 0.13)], f.y, [(a, 0), (c, 0), (c, 0.12), (a, 0.12)], tones=[0.7, 0.7, 1.0, 1.0])
        for x, tall in ((0.0, 0.74), (L, b.foot)):
            for j in range(3 if x == 0 else 2):
                y0 = 0.04 + j * 0.225
                y1 = min(y0 + 0.22, tall)
                plank(k, f, (x - 0.014, x + 0.014), (y0, y1), (0.0, W), wood * r.uniform(0.8, 1.05), 0.007, warp=0.003)
        for x in (0.03, L - 0.03):
            for z in (0.03, W - 0.03):
                k.beam(f.at(x, 0, z), f.at(x, 0.70 if x < 1 else b.foot - 0.02, z), 0.05, 0.05, wood * 0.7, up=f.x, chip=0.006)
    elif b.kind == "trestle":
        for x in (0.28, L - 0.30):
            timber(k, f.at(x, h - 0.055, -0.05), f.at(x, h - 0.055, W + 0.05), 0.08, 0.075, wood * 0.7, seg=0.4, bow=0.003, edge=0.012)
            for z, s in ((0.06, -1), (W - 0.06, 1)):
                for d in (-1, 1):
                    k.beam(f.at(x + d * 0.11, 0, z + s * 0.05), f.at(x + d * 0.015, h - 0.07, z), 0.042, 0.042, wood * 0.6, up=f.x, chip=0.005, ends=True)
        n = 4
        for j in range(n):
            z0, z1 = W * j / n, W * (j + 1) / n
            a, c = r.uniform(-0.035, 0.02), L - 0.085 + r.uniform(-0.02, 0.02)
            plank(k, f, (max(a, 0.0), c), (h - 0.018, h + 0.010), (z0 + 0.004, z1 - 0.004), wood * r.uniform(0.8, 1.15), 0.005, warp=0.003, seg=0.6)
        # One leg has split, and has been bound with a lath beside it.
        a, c = f.at(L - 0.41, 0, 0.01), f.at(L - 0.315, h - 0.07, 0.06)
        k.beam(a + (c - a) * 0.15 - f.z * 0.027, a + (c - a) * 0.85 - f.z * 0.027, 0.030, 0.014, vec(0.62, 0.48, 0.33), up=f.x, chip=0.003, ends=True)
        for t in (0.30, 0.66):
            k.pole(a + (c - a) * (t - 0.055) - f.z * 0.006, a + (c - a) * (t + 0.055) - f.z * 0.006, 0.031, ROPE * 0.8, k.m_rope, 8, 1.0, ends=False, spread=0.1)
        # A board against the wall keeps the pillow in.
        plank(k, f, (-0.005, 0.020), (h + 0.01, h + 0.30), (-0.03, W - 0.05), wood * 0.9, 0.007, warp=0.012)
    elif b.kind == "cord":
        # Four posts and ropes: one sees them go over the rails.
        for x in (0.04, L - 0.04):
            for z in (0.04, W - 0.04):
                y = b.posts[0] if x < 1 else b.posts[1]
                k.tint(k.oak, wood * 0.8, 0.08)
                k.lathe(k.oak, f.on(x, 0, z), [(0.034, 0), (0.040, 0.10), (0.042, h + 0.03), *([(0.036, h + 0.20), (0.033, y - 0.012), (0.024, y), (0, y + 0.002)] if y > h + 0.2 else [(0.034, h + 0.045), (0, h + 0.05)])], 9)
        for z in (0.04, W - 0.04):
            k.pole(f.at(0.05, h - 0.03, z), f.at(L - 0.05, h - 0.03, z), 0.032, wood, n=10, thin=0.96, ends=False)
            for x in np.arange(0.15, L - 0.1, 0.115):
                a = np.linspace(-pi * 0.55, pi * 0.95, 6) * (1 if z > W / 2 else -1)
                old = None
                for q in a:
                    p = f.at(x + 0.008 * q, h - 0.03 + 0.038 * cos(q), z + 0.038 * sin(q))
                    if old is not None:
                        k.pole(old, p, 0.006, ROPE * 0.9, k.m_rope, 5, 1.0, ends=False, spread=0.05)
                    old = p
        for x in (0.04, L - 0.04):
            k.pole(f.at(x, h - 0.03, 0.05), f.at(x, h - 0.03, W - 0.05), 0.032, wood * 0.9, n=10, thin=0.96, ends=False)
        plank(k, f, (0.026, 0.050), (h + 0.16, h + 0.34), (0.04, W - 0.04), wood * 0.95, 0.008)
        k.pole(f.at(0.04, b.posts[0] - 0.10, 0.05), f.at(0.04, b.posts[0] - 0.10, W - 0.05), 0.017, wood * 0.9, n=8, thin=1.0, ends=False)
    if b.kind != "trestle":
        # What one sees below: the boards or the cords under the straw.
        k.tint(k.oak, wood * 0.35, 0.05)
        k.oak.face([f.at(x, h - 0.03, z) for x, z in ((0.03, 0.03), (L - 0.03, 0.03), (L - 0.03, W - 0.03), (0.03, W - 0.03))], -f.y, [(0, 0), (0, L), (W, L), (W, 0)])
    k.solid(f, (0, L), (0, W), (0, h + 0.20))


def mattress(k, f, b, over, name="ticking", colour=vec(0.47, 0.41, 0.31)):
    """Straw sewn in hemp, with the corners that a sack has."""
    n, m = 22, 26
    hy, hz, hx = b.deep / 2, (b.wide - 0.07) / 2, (b.long - 0.10) / 2
    power = lambda v, e: np.sign(v) * np.abs(v) ** e
    a = 2 * pi * (np.arange(n) + 0.5) / n
    # More rows where it bends.
    phi = pi * (0.5 - 0.5 * np.cos(pi * np.linspace(0, 1, m))) * 0.6 + pi * np.linspace(0, 1, m) * 0.4
    X = b.long / 2 - hx * power(np.cos(phi), 0.30)
    e = np.clip(power(np.sin(phi), 0.30), 0.0, 1)
    e[0] = e[-1] = 0.55
    Y = b.high + hy + hy * power(np.sin(a), 0.42)[:, None] * (0.25 + 0.75 * e)
    Z = b.wide / 2 + hz * power(np.cos(a), 0.30)[:, None] * (0.72 + 0.28 * e)
    p = np.stack([np.broadcast_to(X, (n, m)), Y, Z], -1)
    up = np.clip(np.sin(a), 0, 1)[:, None] ** 0.5
    p[:, :, 1] += b.swell(p[:, :, 0], p[:, :, 2]) * up
    side = np.abs(np.cos(a))[:, None]
    lumps = noise(p.reshape(-1, 3) * 7, b.seed % 79).reshape(n, m)
    p[:, :, 2] += np.sign(np.cos(a))[:, None] * lumps * 0.012 * side
    tone = 1 + 0.10 * lumps - 0.22 * (np.sin(a) < 0)[:, None]
    for q in over:
        p = below(p, q, b, 0.016)
    if over:
        # No lump of it comes through between the corners.
        c = over[0].reshape(-1, 3)
        near = ((p[:, :, None, ::2] - c[None, None, :, ::2]) ** 2).sum(3) < 0.078**2
        low = np.where(near, c[None, None, :, 1], 9.0).min(2)
        p[:, :, 1] = np.where(np.sin(a)[:, None] > 0.2, np.minimum(p[:, :, 1], low - 0.010), p[:, :, 1])
    lay(k, name, f, p, colour, per=(4, 6), both=False, around=True, tone=tone, folds=0.5)
    # The ends of the sack.
    for j, way in ((0, -1), (-1, 1)):
        q = p[:, j]
        mm = Scrap(k, name)
        k.tint(mm, np.asarray(colour) * 0.8, 0.03)
        c = q.mean(0) + (way * 0.012, 0, 0)
        for i in range(n):
            s, t = q[i], q[(i + 1) % n]
            mm.face([f.at(*s), f.at(*t), f.at(*c)], f.x * way, [(s[2], s[1]), (t[2], t[1]), (c[2], c[1])])


def striped(base, *bands):
    """A blanket with bands across it: each is (from, to, colour), counted in cells from the head."""
    def colour(i, j):
        for a, b, c in bands:
            if a <= i < b:
                return c
        return base
    return colour


def patched(colour, patches, seed=1):
    """With pieces of other cloths sewn on: (i0, i1, j0, j1, colour)."""
    def out(i, j):
        for i0, i1, j0, j1, c in patches:
            if i0 <= i < i1 and j0 <= j < j1:
                return c
        return colour(i, j) if callable(colour) else colour
    out.patches = patches
    return out


def sewn_on(k, f, p, patches, thick, seed=1):
    """The thread that holds a patch: one sees each stitch, and none of them is as long as the next."""
    g, way = np.random.default_rng(seed), ways_of(p)
    m = k.m_rope
    for i0, i1, j0, j1, c in patches:
        line = [(i, j0) for i in np.arange(i0, i1, 0.34)] + [(i1, j) for j in np.arange(j0, j1, 0.34)] + [(i, j1) for i in np.arange(i1, i0, -0.34)] + [(i0, j) for j in np.arange(j1, j0, -0.34)]
        k.tint(m, vec(0.46, 0.39, 0.27) if np.mean(c) < 0.22 else vec(0.10, 0.075, 0.05), 0.1)
        mid = vec((i0 + i1) / 2, (j0 + j1) / 2)

        def on(i, j):
            i, j = min(max(i, 0), p.shape[0] - 1.001), min(max(j, 0), p.shape[1] - 1.001)
            a, b = int(i), int(j)
            x, y = i - a, j - b
            take = lambda q: (q[a, b] * (1 - x) + q[a + 1, b] * x) * (1 - y) + (q[a, b + 1] * (1 - x) + q[a + 1, b + 1] * x) * y
            return take(p) + take(way) * (thick / 2 + 0.0035), take(way)
        for i, j in line:
            out_ = unit(vec(*(vec(i, j) - mid), 0))[:2] + g.normal(0, 0.25, 2)
            long = g.uniform(0.15, 0.27)
            (a, n_), (b, _) = on(i - out_[0] * long, j - out_[1] * long), on(i + out_[0] * long, j + out_[1] * long)
            s = unit(np.cross(b - a, n_)) * 0.0027
            m.face([f.at(*q) for q in (a - s, b - s, b + s, a + s)], f.way(*n_), [(0, 0), (0.01, 0), (0.01, 0.004), (0, 0.004)])


def beside(p, over, much=0.40, far=0.055):
    """How dark a sheet is along the edge of the blanket that lies on it."""
    c, q = finer(over).reshape(-1, 3), p.reshape(-1, 3)
    d = np.empty(len(q))
    for j in range(0, len(q), 200):
        e = ((q[j:j + 200, None, (0, 2)] - c[None, :, (0, 2)]) ** 2).sum(2)
        d[j:j + 200] = np.where(c[None, :, 1] > q[j:j + 200, None, 1] - 0.05, e, 9.0).min(1)
    return (1 - much * np.exp(-d / far ** 2)).reshape(p.shape[:2])


def soil(p, b, much=0.16):
    """Where a body lies and hands take hold the linen is greyer."""
    lie = np.exp(-(((p[:, :, 2] - b.wide / 2) / 0.24) ** 2)) * np.clip((1.6 - p[:, :, 0]) / 1.2, 0, 1)
    low = np.clip((0.25 - p[:, :, 1]) / 0.25, 0, 1)
    return (1 - much * lie - 0.25 * low) * (1 + 0.03 * noise(p.reshape(-1, 3) * 3.3, b.seed % 71).reshape(p.shape[:2]))


MARKS = ("fish", "moon", "key", "pear", "wheel", "star", "cup", "apple", "goose")


@made_of(SMOKED)
def mark(k, w, x, y, what, colour, tilt=0.0, ground=vec(0.24, 0.185, 0.125)):
    """A small board over a bed with the picture that it goes by."""
    f = w.on(x, y, 0.0, roll=tilt)
    s, t = dict(fish=(0.115, 0.066), moon=(0.088, 0.095), key=(0.115, 0.060), pear=(0.074, 0.095), wheel=(0.098, 0.090), star=(0.085, 0.085), cup=(0.078, 0.095), apple=(0.086, 0.088), goose=(0.112, 0.092)).get(what, (0.1, 0.09))
    big = min(s / 1.05, t / 0.92 if what not in ("fish", "key") else 1)
    k.beam(f.at(-s, 0, 0.013), f.at(s, k.r.uniform(-0.004, 0.004), 0.013), 0.018, 2 * t, on_oak(ground), up=f.y, chip=0.007, cut=0.08, ends=True)
    z, c = 0.0240, np.asarray(colour)
    k.pole(f.at(0, t - 0.018, 0.02), f.at(0, t - 0.018, 0.030), 0.005, IRON * 0.02, k.m_rust, 6, 1.0)
    g = np.random.default_rng(len(what) * 7 + ord(what[0]))

    def P(pts, col=c, e=0.0):
        """The paint is thin in places, and no line of it is straight."""
        k.tint(k.clay, col, 0.05)
        q = [(a * big * 0.90 + g.normal(0, 0.0015), h * big * 0.90 + g.normal(0, 0.0015)) for a, h in pts]
        mid = np.mean(q, 0)
        for a, h in zip(q, q[1:] + q[:1]):
            k.clay.face([f.at(*a, z + e), f.at(*h, z + e), f.at(*mid, z + e)], f.z, [(0, 0)] * 3, tones=list(g.uniform(0.62, 1.1, 3)))

    disc = lambda a, q, r, n=14, sy=1.0, t0=0.0: [(a + r * cos(u), q + r * sy * sin(u)) for u in np.linspace(t0, t0 + 2 * pi, n + 1)[:-1]]
    if what == "fish":
        P([(-0.85, 0.0), (-0.55, 0.26), (-0.10, 0.36), (0.35, 0.22), (0.62, 0.02), (0.35, -0.20), (-0.10, -0.32), (-0.55, -0.24)])
        P([(0.55, 0.03), (1.0, 0.36), (0.88, 0.0), (1.0, -0.34)], c * 0.9)
        P(disc(-0.58, 0.07, 0.055, 7), ground, 0.001)
        for a in (-0.25, 0.0, 0.25):
            P([(a, 0.2), (a + 0.04, 0.2), (a + 0.10, 0.0), (a + 0.04, -0.2), (a, -0.2), (a + 0.06, 0.0)], c * 1.7, 0.001)
    elif what == "moon":
        outer = [(0.62 * cos(u), 0.72 * sin(u)) for u in np.linspace(0.35 * pi, 1.65 * pi, 12)]
        inner = [(0.20 + 0.52 * cos(u), 0.60 * sin(u)) for u in np.linspace(1.60 * pi, 0.40 * pi, 12)]
        for j in range(11):
            P([outer[j], outer[j + 1], inner[10 - j], inner[11 - j]])
        P(disc(0.62, 0.45, 0.09, 5), c, 0)
    elif what == "key":
        ring, hole = disc(-0.55, 0, 0.34, 12), disc(-0.55, 0, 0.17, 12)
        for j in range(12):
            P([ring[j], ring[(j + 1) % 12], hole[(j + 1) % 12], hole[j]])
        P([(-0.24, 0.07), (0.85, 0.07), (0.85, -0.07), (-0.24, -0.07)])
        P([(0.48, -0.05), (0.60, -0.05), (0.60, -0.38), (0.48, -0.38)])
        P([(0.72, -0.05), (0.85, -0.05), (0.85, -0.42), (0.72, -0.42)])
    elif what == "pear":
        P([(0, 0.55), (0.16, 0.35), (0.24, 0.05), (0.42, -0.25), (0.36, -0.60), (0.0, -0.74), (-0.36, -0.60), (-0.42, -0.25), (-0.24, 0.05), (-0.16, 0.35)])
        P([(-0.03, 0.5), (0.03, 0.5), (0.10, 0.85), (0.04, 0.87)], vec(0.12, 0.08, 0.05), 0.001)
        P([(0.06, 0.66), (0.30, 0.90), (0.56, 0.80), (0.34, 0.62)], GREEN * 1.2, 0.001)
    elif what == "wheel":
        ring, hole = disc(0, 0, 0.78, 16), disc(0, 0, 0.60, 16)
        for j in range(16):
            P([ring[j], ring[(j + 1) % 16], hole[(j + 1) % 16], hole[j]])
        for u in np.arange(6) * pi / 3 + 0.2:
            d, e = (cos(u), sin(u)), (-sin(u) * 0.05, cos(u) * 0.05)
            P([(0 - e[0], 0 - e[1]), (0.63 * d[0] - e[0], 0.63 * d[1] - e[1]), (0.63 * d[0] + e[0], 0.63 * d[1] + e[1]), (e[0], e[1])])
        P(disc(0, 0, 0.17, 9), c, 0.001)
    elif what == "star":
        for j in range(6):
            u = j * pi / 3 + 0.5
            P([(0, 0), (0.24 * cos(u - 0.5), 0.24 * sin(u - 0.5)), (0.85 * cos(u), 0.85 * sin(u)), (0.24 * cos(u + 0.5), 0.24 * sin(u + 0.5))])
    elif what == "cup":
        P([(-0.48, 0.62), (0.48, 0.62), (0.34, 0.05), (0.09, -0.10), (-0.09, -0.10), (-0.34, 0.05)])
        P([(-0.07, -0.08), (0.07, -0.08), (0.08, -0.45), (0.38, -0.66), (-0.38, -0.66), (-0.08, -0.45)])
    elif what == "apple":
        P([(0.0, 0.34), (0.30, 0.46), (0.62, 0.34), (0.74, 0.02), (0.62, -0.38), (0.34, -0.68), (0.05, -0.66), (-0.30, -0.70), (-0.60, -0.40), (-0.74, 0.0), (-0.60, 0.36), (-0.28, 0.46)])
        P([(-0.03, 0.34), (0.04, 0.34), (0.12, 0.74), (0.05, 0.78)], vec(0.12, 0.08, 0.05), 0.001)
        P([(0.08, 0.56), (0.28, 0.82), (0.58, 0.84), (0.40, 0.58)], GREEN * 1.2, 0.001)
    elif what == "goose":
        P([(-0.75, 0.15), (-0.35, 0.10), (0.15, 0.10), (0.35, -0.10), (0.20, -0.38), (-0.25, -0.42), (-0.60, -0.15)])
        P([(0.10, 0.05), (0.33, -0.10), (0.48, 0.45), (0.62, 0.66), (0.46, 0.80), (0.32, 0.66), (0.28, 0.35)])
        P([(0.55, 0.72), (0.58, 0.58), (0.86, 0.58)], OCHRE, 0.001)
        for a in (-0.10, 0.06):
            P([(a, -0.38), (a + 0.05, -0.38), (a + 0.05, -0.74), (a - 0.06, -0.74)], OCHRE, 0.0)
    for _ in range(9):
        a, h, size = g.uniform(-0.7, 0.7), g.uniform(-0.6, 0.6), g.uniform(0.03, 0.09)
        P(disc(a, h, size, 6, g.uniform(0.4, 1.0), g.uniform(0, 3)), np.asarray(ground) * 0.8, 0.0016)


# ------------------------------------------------------------------------------------------------- the nine
def nine():
    lime = on_oak(vec(0.47, 0.43, 0.345))
    bare = vec(0.90, 0.72, 0.52)
    dark = vec(0.50, 0.38, 0.27)
    E, H = 8.885, 27.525
    return [
        # Along the wall to the west, from the door: heads to the wall.
        Bed("west_1", 0.50, 18.55, 0, 1.86, 0.84, kind="posts", wood=on_oak(vec(0.245, 0.195, 0.140)), sleep="made", foot=0.56, reach=1.50),
        Bed("west_2", 0.49, 20.42, 0, 1.90, 0.92, high=0.30, kind="trestle", wood=bare, sleep="slept", side=-1, reach=1.50, drape=0.24, lumps=1.7),
        Bed("west_3", 0.50, 23.72, 0, 1.84, 0.86, high=0.32, kind="cord", wood=dark * 1.2, posts=(0.92, 0.38), sleep="slid", side=1, reach=1.58),
        # In the corner, with its head to the yard.
        Bed("corner", 0.60, H, 90, 1.92, 0.94, high=0.30, kind="box", wood=vec(0.46, 0.45, 0.40), sleep="slept", side=1, foot=0.42, reach=1.55, drape=0.20, deep=0.15),
        # Along the wall to the east, from the yard to the door.
        Bed("window", E, H - 0.01, 180, 1.90, 0.90, high=0.33, kind="painted", wood=on_oak(vec(0.185, 0.130, 0.085)), sleep="aside", side=1, foot=0.44, reach=1.52, drape=0.27),
        Bed("east_4", E, 25.72, 180, 1.84, 0.84, high=0.30, kind="posts", wood=lime * vec(0.9, 0.9, 0.9), sleep="bare", foot=0.55),
        Bed("east_3", E, 23.86, 180, 1.88, 0.90, high=0.31, kind="cord", wood=bare * 0.9, posts=(0.86, 0.38), sleep="slid", side=-1, reach=1.60, drape=0.32),
        Bed("east_2", E, 21.96, 180, 1.86, 0.86, high=0.29, kind="trestle", wood=dark * 1.35, sleep="slid", side=1, reach=1.62, drape=0.30),
        Bed("east_1", E, 20.12, 180, 1.88, 0.88, high=0.32, kind="box", wood=on_oak(vec(0.30, 0.255, 0.19)), sleep="thrown", side=-1, foot=0.40, reach=1.56, drape=0.24),
    ]


def jobs_of(beds):
    out = {}
    for b in beds:
        if b.sleep != "bare":
            out[b.name, "sheet"] = sheet_of, (b,)
            out[b.name, "blanket"] = blanket_of, (b,)
        out[b.name, "pillow"] = sack_of, (b,)
    return out


BROWN, DUN = vec(0.165, 0.105, 0.064), vec(0.30, 0.235, 0.155)
RUSTY, FADED = vec(0.215, 0.085, 0.058), vec(0.120, 0.150, 0.190)  # Madder and woad that have been washed for twenty years.
COVERS = dict(
    west_1=("blanket", striped(GREY_WOOL * 1.15, (3, 5, RUSTY), (7, 8, RUSTY), (21, 23, RUSTY), (25, 26, RUSTY)), (8, 8)),
    west_2=("blanket", patched(striped(vec(0.265, 0.205, 0.135), (2, 3, BROWN), (4, 5, BROWN), (31, 32, BROWN), (33, 34, BROWN)), ((14, 18, 8, 12, GREY_WOOL * 1.1),)), (8, 8)),
    west_3=("blanket", patched(striped(FADED * 0.95, (2, 4, CREAM * 0.8), (28, 30, CREAM * 0.8)), ((10, 15, 18, 23, GREY_WOOL), (19, 23, 8, 12, BROWN))), (8, 8)),
    corner=("felt", patched(BROWN * 1.1, ((6, 11, 7, 12, DUN), (17, 20, 15, 20, WOAD * 1.3))), (10, 10)),
    window=("blanket", patched(striped(vec(0.40, 0.335, 0.225), (2, 4, BROWN * 1.3), (29, 31, BROWN * 1.3)), ((8, 13, 6, 11, vec(0.30, 0.20, 0.12)), (19, 23, 14, 18, GREY_WOOL * 1.1))), (8, 8)),
    east_3=("blanket", striped(CREAM * 0.78, (4, 6, FADED), (8, 9, FADED), (22, 25, FADED)), (8, 8)),
    east_2=("blanket", patched(striped(MOSS * 1.15 + 0.01, (2, 4, CREAM * 0.55), (28, 30, CREAM * 0.55)), ((12, 17, 9, 14, DUN), (3, 6, 20, 24, BROWN))), (8, 8)),
    east_1=("blanket", patched(vec(0.235, 0.090, 0.058), ((13, 18, 9, 14, vec(0.19, 0.115, 0.07)),)), (8, 8)),
)


def clear_of(p, b):
    """A blanket that hangs beside its bed and not in the wood of it: what the smoothing drew in comes out the shortest way."""
    off = 0.044 if b.kind in ("box", "trestle") else 0.028
    x, y, z = p[:, :, 0], p[:, :, 1], p[:, :, 2]
    over = b.foot < b.top
    inside = (y < np.where(x > b.long - 0.09, max(b.high, b.foot * over) + 0.018, b.high + 0.03)) & (x < b.long + off) & (z > -off) & (z < b.wide + off)
    ways = np.stack([z + off, b.wide + off - z, b.long + off - x if over else 9 + 0 * x], -1)
    k, d = ways.argmin(-1), ways.min(-1) * inside
    return p + np.stack([d * (k == 2), 0 * d, d * (k == 1) - d * (k == 0)], -1)


def pleated(p, b):
    """What hangs over the side of a bed hangs in folds, and the more so the lower it comes."""
    x, y, z = p[:, :, 0], p[:, :, 1], p[:, :, 2]
    down = np.clip((b.top - 0.04 - y) / 0.30, 0, 1)
    s = b.seed % 13
    wave = lambda t, a: (0.5 + 0.5 * np.sin(t * 15 + a + 1.3 * np.sin(t * 5 + a))) ** 1.2
    near, far_, end = z < 0.05, z > b.wide - 0.05, (x > b.long - 0.03) & (b.foot < b.top)
    much = (0.040 if b.name == "west_1" else 0.060) * down
    return p + np.stack([end * much * wave(z, s + 2), 0 * y, (far_ * wave(x, s + 1) - near * wave(x, s)) * much], -1)


def make_bed(k, b, cloths):
    f = b.frame()
    bedstead(k, f, b)
    bare = b.sleep == "bare"
    tick = dict(west_2=("hemp", DUN * 1.1), corner=("sail", vec(0.40, 0.35, 0.26)), east_2=("hemp", vec(0.36, 0.29, 0.19))).get(b.name, ("ticking", vec(0.50, 0.44, 0.335)))
    if not bare:
        cover = softened(cloths[b.name, "blanket"], 8 if b.sleep == "made" else 7 if b.name == "east_2" else 3)
        if b.name == "east_2":
            # One corner at its foot had fallen back over the bed and lay half in what was under it. It hangs down like the rest.
            i, j = np.arange(29, len(cover)), np.arange(13)
            part = np.stack([np.broadcast_to(cover[i, 13][:, None, e], (len(i), 13)) for e in range(3)], -1).copy()
            part[..., 2] = cover[28, j, 2]
            part[..., 0] += 0.016 * np.sin(part[..., 2] * 17) * np.linspace(0, 1, len(i))[:, None]
            much = (np.clip((13 - j) / 5, 0, 1)[None] * np.clip((i - 28) / 2, 0, 1)[:, None])[..., None]
            cover[29:, :13] = cover[29:, :13] * (1 - much) + part * much
        if b.sleep == "made":
            # Somebody has drawn it straight: no row of it runs over the next.
            row = cover[:, :, 0].mean(1, keepdims=True)
            cover[:, :, 0] = row + 0.25 * (cover[:, :, 0] - row)
            flat_ = np.clip((np.minimum(cover[:, :, 2], b.wide - cover[:, :, 2]) - 0.02) / 0.08, 0, 1) * np.clip((b.long - 0.16 - cover[:, :, 0]) / 0.08, 0, 1)
            still = softened(cover, 40)
            cover[:, :, 1] += 0.90 * flat_ * (still[:, :, 1] - cover[:, :, 1])
            cover[:, :, 2] += 0.90 * flat_ * (still[:, :, 2] - cover[:, :, 2])
        if b.name == "west_1":
            n, m = cover.shape[:2]
            wide_ = float(np.median(np.linalg.norm(np.diff(cover, axis=1), axis=2).sum(1)))
            s, hang, bend_ = np.linspace(0, wide_, m), (wide_ - b.wide) / 2, 0.035
            # Down over the edge in a quarter of a round.
            over = lambda d: (bend_ * np.sin(np.clip(d / bend_, 0, pi / 2)) + 0 * d, bend_ * (1 - np.cos(np.clip(d / bend_, 0, pi / 2))) + np.maximum(d - bend_ * pi / 2, 0))
            out, low = over(np.maximum(np.maximum(hang + bend_ - s, s - (wide_ - hang - bend_)), 0))
            z_ = np.where(s < hang + bend_, bend_ - out, np.where(s > wide_ - hang - bend_, b.wide - bend_ + out, s - hang))
            x_ = cover[:, m // 4:-(m // 4), 0].mean(1)
            X, Z = np.broadcast_to(x_[:, None], (n, m)), np.broadcast_to(z_[None], (n, m))
            soft_ = noise(np.stack([X * 3.1, Z * 3.1, 0 * X], -1).reshape(-1, 3), 3).reshape(n, m) * 0.011 + noise(np.stack([X * 7, Z * 11, 0 * X], -1).reshape(-1, 3), 4).reshape(n, m) * 0.004
            cover = np.stack([X + 0.02 * np.sin(Z * 4), np.broadcast_to(b.top + 0.022 - low[None], (n, m)) + soft_ + 0.016 * np.exp(-((Z - b.wide / 2) / 0.30) ** 2), Z], -1)
        cover = pleated(clear_of(cover, b), b)
        if b.foot > b.top:
            # It goes down between the straw and the board at the foot.
            t = np.clip((cover[:, :, 0] - b.long + 0.125) / 0.065, 0, 1)
            cover = cover - np.stack([0 * t, 0.13 * t * t * (3 - 2 * t) * ((cover[:, :, 2] > 0) & (cover[:, :, 2] < b.wide)), 0 * t], -1)
        p = below(cloths[b.name, "sheet"], cover, b)
        p = tucked(p, b)
        if b.foot > b.top:
            t = np.clip((p[:, :, 0] - b.long + 0.15) / 0.06, 0, 1)
            p = p - np.stack([0 * t, 0.15 * t, 0 * t], -1)
        p, there = hidden_by(p, cover)
        linen = b.name != "west_2"  # Who sleeps there has the straw and the wool, and no more.
        mattress(k, f, b, [p, p] if linen else [cover, cover], *tick)
        white = [WHITE * 0.86, CREAM * 0.98, GREIGE * 1.30][b.seed % 3]
        if linen:
            lay(k, "linen", f, p, white, per=(6, 6), both=True, thick=0.003, tone=soil(p, b) * beside(p, cover), folds=0.55, flat=0.0230, alive=there)
        name, colour, per = COVERS[b.name]
        p, way = cover.copy(), ways_of(cover)
        on = (p[:, :, 1] > b.top - 0.02) & (p[:, :, 2] > 0) & (p[:, :, 2] < b.wide)
        p[:, :, 1] += on * np.interp(np.arange(p.shape[1]), (0, 2, 5), (0.010, 0.008, 0.0))[None] if b.sleep != "made" else 0.004 * on
        if b.name == "west_1":
            p[:, :, 1] += 0.007 * on
        if b.name == "window":
            p = softened(p, 2)
        for (i, di), (q, dq) in ((e, g) for e in ((0, 1), (-1, -1)) for g in ((0, 1), (-1, -1))):
            # A corner is sewn round.
            p[i, q] = p[i + di, q + dq] + (p[i, q] - p[i + di, q + dq]) * 0.45
        for j, (i0, i1, j0, j1, _) in enumerate(getattr(colour, "patches", ())):
            i, q = np.meshgrid(np.arange(i0, min(i1 + 1, len(p))), np.arange(j0, min(j1 + 1, p.shape[1])), indexing="ij")
            rim = (i == i0) | (i == i1) | (q == j0) | (q == j1)
            p[i, q] += way[i, q] * np.where(rim, 0.003 + 0.006 * ((i + q) % 2), 0.009)[..., None]
        lay(k, name, f, p, colour, per=per, both=True, thick=0.017, tone=1 + 0.035 * noise(p.reshape(-1, 3) * 3, b.seed % 61).reshape(p.shape[:2]), folds=0.65, flat=0.0085 if b.name == "west_1" else 0.0270)
        sewn_on(k, f, p, getattr(colour, "patches", ()), 0.017, b.seed % 100)
    p = cloths[b.name, "pillow"]
    top = p[:, :, 1] > (p[:, :, 1].max() + p[:, :, 1].min()) / 2
    g = np.random.default_rng(b.seed * 7 + 3)
    mid, (big, far, deep_) = p.reshape(-1, 3).mean(0) + (g.uniform(-0.05, 0.05), 0, g.uniform(-0.15, 0.15)), (g.uniform(0.10, 0.17), g.uniform(0.12, 0.24), g.uniform(0.018, 0.052))
    p = p - np.stack([0 * top, top * deep_ * np.exp(-((p[:, :, 0] - mid[0]) / big) ** 2 - ((p[:, :, 2] - mid[2]) / far) ** 2), 0 * top], -1) * {"west_2": 0.8, "east_3": 1.0, "corner": 0.35}.get(b.name, 0.0)
    colour = dict(west_2=GREIGE * 1.15, corner=CREAM * 0.9, east_2=CREAM * 0.9, window=GREIGE * 1.3).get(b.name, WHITE * 0.88)
    way = np.clip(1 - 0.25 * np.exp(-((p[:, :, 2] - p[:, :, 2].mean()) ** 2) / 0.012), 0, 1)
    if not bare:
        lay(k, "linen", f, p, colour, per=(5, 6), both=False, around=True, tone=way, folds=0.7)


# ------------------------------------------------------------------------------------------------- the room itself
SUMMER = 5.73  # The great beam goes from the door to the yard here, on two posts.
POSTS = (20.55, 24.35)
FLOOR = vec(0.40, 0.325, 0.235)
LIMEWASH = vec(0.80, 0.775, 0.695)
WASHED = vec(0.66, 0.605, 0.50)  # Lime on wood, of which some has come off.


FLAMES = ((5.53, 20.55), (5.53, 24.35), (6.0, 17.65), (3.5, 21.5), (0.68, 22.2), (8.55, 17.65), (8.66, 26.38))  # Where something burns, U and V.


def ceiling(r):
    """Joists from wall to wall over the great beam, all of it limed over and over, and worn and smoked since."""
    k, (u0, u1, v0, v1), high = r.k, r.spec.box, r.high
    wash = on_oak(WASHED)
    n = 15
    for j in range(n):
        v = v0 + (v1 - v0) * (j + 0.5) / n + k.r.uniform(-0.07, 0.07)
        tone = k.r.uniform(0.78, 1.05) * (0.85 if j < 2 else 1)
        timber(k, HOUSE.at(u0 - 0.02, high - 0.075, v), HOUSE.at(u1 + 0.02, high - 0.075 + k.r.uniform(-0.008, 0.004), v + k.r.uniform(-0.05, 0.05)), k.r.uniform(0.105, 0.160), 0.15, wash * tone, seg=0.92, bow=0.034, rough=0.010, edge=k.r.uniform(0.016, 0.030), bare=on_oak(vec(0.33, 0.26, 0.18)), splits=1)
    sooty = lambda u, v: 1 - 0.62 * max(exp_((u - a) / 0.30, (v - b) / 0.38) for a, b in FLAMES)
    count = 29
    for j in range(count):
        a, c = (u0 + (u1 - u0) * (j + e) / count for e in (0, 1))
        k.oak.kind = (SILVER, SILVER, CLEFT, SILVER)[int(k.r.integers(4))]
        k.tint(k.oak, on_oak(WASHED) * 0.95, 0.12)
        vs = np.linspace(v0, v1, 9)
        for p, q in zip(vs, vs[1:]):
            t = [1 - 0.14 * max(0.0, 1 - min(v - v0, v1 - v) / 0.8) for v in (p, p, q, q)]
            t = [e * sooty(u, v) for e, (u, v) in zip(t, ((a, p), (c, p), (c, q), (a, q)))]
            k.oak.face([HOUSE.at(a + 0.003, high, p), HOUSE.at(c - 0.003, high, p), HOUSE.at(c - 0.003, high, q), HOUSE.at(a + 0.003, high, q)], -UP, [(0.0, -p), (c - a, -p), (c - a, -q), (0.0, -q)], tones=t)
    k.tint(k.clay, SOOT, 0.0)
    k.clay.face([HOUSE.at(*q) for q in ((u0 - 0.05, high + 0.02, v0 - 0.05), (u1 + 0.05, high + 0.02, v0 - 0.05), (u1 + 0.05, high + 0.02, v1 + 0.05), (u0 - 0.05, high + 0.02, v1 + 0.05))], -UP, [(0, 0)] * 4)
    # The great beam, its posts and their braces.
    low = high - 0.15
    timber(k, HOUSE.at(SUMMER, low - 0.115, v0 - 0.03), HOUSE.at(SUMMER + 0.02, low - 0.115, v1 + 0.03), 0.25, 0.23, wash * 0.78, seg=0.6, bow=0.02, rough=0.008, edge=0.035, bare=on_oak(vec(0.26, 0.20, 0.14)), splits=5)
    for v in (v0 + 0.04, v1 - 0.04):
        timber(k, HOUSE.at(SUMMER, -0.02, v), HOUSE.at(SUMMER, low - 0.215, v), 0.17, 0.10, wash * 0.85, up=HOUSE.x, seg=0.5, bow=0.0, rough=0.006, edge=0.022, ends=True, bare=on_oak(vec(0.24, 0.17, 0.11)))
    for v in POSTS:
        timber(k, HOUSE.at(SUMMER, -0.02, v), HOUSE.at(SUMMER + 0.01, low - 0.22, v + 0.01), 0.19, 0.19, wash * 0.85, up=HOUSE.x, seg=0.4, bow=0.014, rough=0.008, edge=0.030, bare=on_oak(vec(0.24, 0.17, 0.11)), splits=3, hands=0.34)
        k.solid(HOUSE, (SUMMER - 0.10, SUMMER + 0.10), (v - 0.10, v + 0.10), (0, high))
        for s in (-1, 1):
            a, b = HOUSE.at(SUMMER, 1.46, v + s * 0.06), HOUSE.at(SUMMER, low - 0.20, v + s * 0.60)
            mid = (a + b) / 2 + UP * 0.05 - HOUSE.z * s * 0.05
            for p, q in ((a, mid), (mid, b)):
                timber(k, p - unit(q - p) * 0.03, q + unit(q - p) * 0.03, 0.085, 0.13, wash * 0.8, seg=0.4, bow=0.0, rough=0.004, edge=0.018, bare=on_oak(vec(0.24, 0.17, 0.11)))
            # The pegs that hold it.
            for e, d in ((a + (b - a) * 0.07, 0.05), (b - (b - a) * 0.09, 0.05)):
                k.pole(e - HOUSE.x * d, e + HOUSE.x * d, 0.011, vec(0.34, 0.27, 0.19), n=6, spread=0.1)


def shaded(k, f, box, y0, high=0.45, cell=0.02, tight=0.022, wide=0.085, much=0.50, also=(), cast=None):
    """How dark it is on a flat place about what stands there: a tight line where a thing meets it, and a soft shade below and beside. The light that
    the corners of a board take is too coarse for that. It comes from all that has been made so far. `box` is (x0, x1, z0, z1) in the frame."""
    u0, u1, v0, v1 = box
    shape = round((u1 - u0) / cell) + 1, round((v1 - v0) / cell) + 1
    touch, near, sun = np.zeros(shape), np.zeros(shape), np.zeros(shape)
    g = np.random.default_rng(3)
    for name, b in k.batches.items():
        if name in ("dormlim", "flame", "glow", "straw") or not b.i:
            continue
        t = np.array(b.p, float)[np.array(b.i)] - f.o
        x, y, z = t @ f.x, t @ f.y - y0, t @ f.z
        here = (y.min(1) < high) & (y.max(1) > 0.001) & (x.max(1) > u0) & (x.min(1) < u1) & (z.max(1) > v0) & (z.min(1) < v1)
        t = np.stack([x, y, z], 2)[here]
        if not len(t):
            continue
        area = np.linalg.norm(np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]), axis=1) / 2
        q = np.repeat(t, np.clip(area / cell**2, 6, 600).astype(int), 0)
        q = (q * g.dirichlet((0.7, 0.7, 0.7), len(q))[..., None]).sum(1)
        i, j, y = np.round((q[:, 0] - u0) / cell).astype(int), np.round((q[:, 2] - v0) / cell).astype(int), q[:, 1]
        if cast:
            a, c = np.round((q[:, 0] + cast[0] * y - u0) / cell).astype(int), np.round((q[:, 2] + cast[1] * y - v0) / cell).astype(int)
            ok = (a >= 0) & (c >= 0) & (a < shape[0]) & (c < shape[1]) & (y > 0.001) & (y < high)
            np.maximum.at(sun, (a[ok], c[ok]), 1 - 0.5 * y[ok] / high)
        ok = (i >= 0) & (j >= 0) & (i < shape[0]) & (j < shape[1]) & (y > 0.001) & (y < high)
        i, j, y = i[ok], j[ok], y[ok]
        low = y < min(0.045, high / 6)
        touch[i[low], j[low]] = 1
        np.maximum.at(near, (i, j), np.clip(1 - y / high, 0, 1) ** 1.5)

    for a, b, c, d in also:
        i, j = (slice(max(0, round((lo - o) / cell)), round((hi - o) / cell) + 1) for lo, hi, o in ((a, b, u0), (c, d, v0)))
        touch[i, j] = near[i, j] = 1

    def soft(a, size):
        x = np.arange(-3 * size, 3 * size + cell / 2, cell)
        w = np.exp(-(x / size) ** 2 / 2)
        w /= w.sum()
        a = np.apply_along_axis(np.convolve, 0, a, w, "same")
        return np.apply_along_axis(np.convolve, 1, a, w, "same")

    dark = (1 - 0.62 * np.clip(soft(touch, tight) * 2.2, 0, 1)) * (1 - much * np.clip(soft(near, wide) * 1.5, 0, 1))
    if cast:
        dark = dark * (1 - 0.66 * np.clip(soft(sun, 0.012) * 1.2, 0, 1))

    def at(u, v):
        x, y = np.clip((u - u0) / cell, 0, shape[0] - 1.001), np.clip((v - v0) / cell, 0, shape[1] - 1.001)
        i, j = int(x), int(y)
        x, y = x - i, y - j
        return dark[i, j] * (1 - x) * (1 - y) + dark[i + 1, j] * x * (1 - y) + dark[i, j + 1] * (1 - x) * y + dark[i + 1, j + 1] * x * y

    def differs(a, b, c, d):
        i, j = (slice(max(0, int((lo - o) / cell)), int((hi - o) / cell) + 2) for lo, hi, o in ((a, b, u0), (c, d, v0)))
        q = dark[i, j]
        return float(q.max() - q.min())

    return at, differs


def in_parts(differs, a, b, c, d, least=0.28, much=0.42):
    """A piece of a board, in so many as its shadows ask for."""
    if max(b - a, d - c) < least or differs(a, b, c, d) < much:
        return [(a, b, c, d)]
    if b - a > d - c:
        return in_parts(differs, a, (a + b) / 2, c, d, least, much) + in_parts(differs, (a + b) / 2, b, c, d, least, much)
    return in_parts(differs, a, b, c, (c + d) / 2, least, much) + in_parts(differs, a, b, (c + d) / 2, d, least, much)


def worktop(k, f, x, zs, y, base, seed=1, least=0.042, much=0.15, cast=None):
    """The top of a table along X, with the shadows of what stands on it, and the rings and stains of what stood there."""
    g = np.random.default_rng(seed)
    dark, differs = shaded(k, f, (x[0], x[1], zs[0], zs[-1]), y, 0.22, 0.01, 0.010, 0.030, cast=cast)
    stains = [(g.uniform(*x), g.uniform(zs[0], zs[-1]), g.uniform(0.04, 0.11), g.uniform(0.10, 0.24)) for _ in range(5)]
    for j, (a, b) in enumerate(zip(zs, zs[1:])):
        k.tint(k.oak, np.asarray(base[j]), 0.0)
        for c in np.linspace(x[0], x[1], 6)[:-1]:
            for p, q, s, t in in_parts(differs, c, c + (x[1] - x[0]) / 5, a + 0.004, b - 0.004, least, much):
                z = [(p, s), (q, s), (q, t), (p, t)]
                tone = [dark(e, h) * (1 + 0.07 * float(noise([(e * 5, h * 9, j)], seed)[0])) * (1 - sum(m * exp_((e - u) / w, (h - v) / w) for u, v, w, m in stains)) for e, h in z]
                k.oak.face([f.at(e, y, h) for e, h in z], f.y, [(h, -e) for e, h in z], tones=tone)


def exp_(a, b):
    return float(np.exp(-a * a - b * b))


def boarded(r, paths):
    """The floor: broad boards, scrubbed pale where people walk, and grey with dust where nobody has for years."""
    k, g = r.k, r.k.r
    u0, u1, v0, v1 = r.spec.box
    dark, differs = shaded(k, HOUSE, (u0, u1, v0, v1), 0.0, tight=0.026, also=[(SUMMER - 0.10, SUMMER + 0.10, v - 0.10, v + 0.10) for v in POSTS])

    # How it is worn, once for every eight centimetres.
    cell = 0.08
    U, V = np.meshgrid(np.arange(u0, u1 + 2 * cell, cell), np.arange(v0, v1 + 2 * cell, cell), indexing="ij")
    best = np.min([_to(U, V, a, b) for a, b in paths], 0)
    edge = np.maximum(np.minimum(np.minimum(U - u0, u1 - U), np.minimum(V - v0, v1 - V)), 0)
    spot = lambda size, seed: noise(np.stack([U * size, V * size, 0 * U], -1).reshape(-1, 3), seed).reshape(U.shape)
    wear = (0.58 + 0.84 * np.exp(-((best / 0.33) ** 2)) - 0.20 * np.exp(-edge / 0.20)) * (1 + 0.05 * spot(1.3, 5) + 0.05 * spot(4, 6))

    # Wet under the basins and round the pail, mud where the boots come off, wax and grease at the table.
    for a, b, du, dv, much in ((7.0, 17.95, 0.34, 0.20, 0.42), (7.9, 17.85, 0.24, 0.16, 0.36), (5.34, 20.80, 0.22, 0.26, 0.34), (2.3, 17.95, 1.35, 0.24, 0.34), (3.6, 18.25, 0.30, 0.34, 0.36), (3.5, 21.6, 0.55, 0.9, 0.20), (4.75, 17.6, 0.5, 0.35, 0.22), (1.0, 24.6, 0.2, 0.3, 0.2), (4.75, 18.1, 0.7, 0.55, 0.24)):
        wear = wear * (1 - 0.7 * much * np.exp(-(((U - a) / du) ** 2 + ((V - b) / dv) ** 2) ** 1.5) * (1 + 0.5 * spot(5, 9)))

    for a, b, du, dv in ((1.15, 22.5, 0.95, 0.55), (4.35, 26.75, 0.55, 0.85), (7.85, 26.75, 0.50, 0.6)):
        wear = wear * (1 + 0.34 * np.exp(-(((U - a) / du) ** 2 + ((V - b) / dv) ** 2) ** 1.5))

    def worn(u, v):
        x, y = (u - u0) / cell, (v - v0) / cell
        i, j = int(x), int(y)
        x, y = x - i, y - j
        return (wear[i, j] * (1 - x) * (1 - y) + wear[i + 1, j] * x * (1 - y) + wear[i, j + 1] * (1 - x) * y + wear[i + 1, j + 1] * x * y) * dark(u, v)

    n = 27
    cut = np.cumsum(np.concatenate([[0], g.uniform(0.7, 1.35, n)]))
    cut = u0 + (u1 - u0) * cut / cut[-1]
    joists, last = [v0 + 2.45, v0 + 5.02, v0 + 7.58], (1,)
    for a, b in zip(cut, cut[1:]):
        # They end where a joist is, and never two beside each other at the same.
        last = [e for e in ((), (1,), (2,), (), (0,)) if not e or not set(e) & set(last)]
        last = last[int(g.integers(len(last)))]
        ends = [v0, *(joists[e] for e in last), v1]
        for c, d in zip(ends, ends[1:]):
            hue = vec(1.0, 1.0, 1.0) + g.uniform(-1, 1) * vec(-0.03, 0.01, 0.06)
            k.oak.kind = (SILVER, SILVER, SAWN, CLEFT, SILVER, SILVER, SILVER)[int(g.integers(7))]
            k.tint(k.oak, on_oak(FLOOR) * hue, 0.09)
            y, tip = -g.uniform(0, 0.005), g.uniform(-0.003, 0.003)
            a_, b_, c_, d_ = a + 0.0004 + 0.0065 * g.random() ** 2.4, b - 0.0004 - 0.0065 * g.random() ** 2.4, c + 0.0006 + 0.004 * g.random() ** 2, d - 0.0006 - 0.004 * g.random() ** 2
            m = max(1, ceil((d_ - c_) / 0.44))
            vs = np.linspace(c_, d_, m + 1)
            vs = np.unique(np.concatenate([vs, [e for e in (v0 + 0.055, v1 - 0.055) if c_ < e < d_]]))
            us = sorted({a_, b_, *(e for e in (u0 + 0.055, u1 - 0.055) if a_ < e < b_)})
            level = lambda u: y + tip * (2 * (u - a) / (b - a) - 1)
            for p, q in zip(vs, vs[1:]):
                for e, f, s, t in [w_ for x_, y_ in zip(us, us[1:]) for w_ in in_parts(differs, x_, y_, p, q, 0.18, 0.60)]:
                    z = [(e, s), (f, s), (f, t), (e, t)]
                    k.oak.face([HOUSE.at(u, level(u), v) for u, v in z], UP, [((u - a) * 0.95, -0.85 * v) for u, v in z], tones=[worn(u, v) for u, v in z])
            # The edge of a board that stands a little proud shows.
            for u, way in ((b_, HOUSE.x), (a_, -HOUSE.x)):
                k.oak.face([HOUSE.at(u, level(u), c_), HOUSE.at(u, level(u), d_), HOUSE.at(u, -0.02, d_), HOUSE.at(u, -0.02, c_)], way, [(0, -0.85 * c_), (0, -0.85 * d_), (0.02, -0.85 * d_), (0.02, -0.85 * c_)], tones=[0.62, 0.62, 0.40, 0.40])
            # Two nails in each joist.
            for v in [c_ + 0.035, *(e for e in (v0 + 0.95, *joists, v1 - 0.95) if c_ + 0.2 < e < d_ - 0.2), d_ - 0.035]:
                for u in (a_ + 0.05, b_ - 0.05):
                    k.tint(k.clay, vec(0.05, 0.042, 0.036), 0.2)
                    k.clay.face([HOUSE.at(u + 0.0065 * cos(e), level(u) + 0.0012, v + 0.0065 * sin(e)) for e in np.arange(4) * pi / 2], UP, [(0, 0)] * 4)
    r.under(u0, u1, v0, v1, -0.009, vec(0.125, 0.100, 0.072))


def _to(u, v, a, b):
    """How far places are from a line between two."""
    x, y = b[0] - a[0], b[1] - a[1]
    t = np.clip(((u - a[0]) * x + (v - a[1]) * y) / max(x * x + y * y, 1e-9), 0, 1)
    return np.hypot(u - a[0] - t * x, v - a[1] - t * y)


def white(r, side, stains=(), posts=(), gone=(), signs=(), hangs=()):
    """Lime over clay and laths, as it is after eighty winters: grey and greasy where heads have leant on it, streaked where it has been wet.
    `stains` are (place along the wall, height, how wide, how high, how dark, colour). `gone` are (x, y, size) where the plaster came down."""
    k, w = r.k, r.w[side]
    m = k.batches["dormlim"]
    first = len(m.p)
    wide = lambda s: (0.34 * s, 0.24 * s)
    holes = [(x - wide(s)[0], x + wide(s)[0], y - wide(s)[1], y + wide(s)[1]) for x, y, s in gone]
    k.panel(w.f, w.long, r.high + LAP, w.gaps + holes, LIMEWASH * 0.9, m=k.clay, z=-0.002, step=2.0)  # Behind it, for a corner that the bake takes to be hidden.
    first = len(m.p)
    # Lines of corners where the sill, the plate and the posts cover them, so that none that one sees belongs to what one does not: the bake takes away
    # a piece of which an eye sees next to nothing, and it would leave a hole. In a strip between a post and a window one goes down the middle.
    lines = [x + s * 0.052 for x in posts for s in (-1, 1)]
    for a, b, *_ in w.gaps:
        for e, s in ((a, -1), (b, 1)):
            for x in posts:
                if 0.20 < (x - e) * s < 0.50:
                    lines.append((e + s * 0.10 + x - s * 0.085) / 2)
    # What hangs against the wall: the dark behind it ends where it does.
    for x, half in hangs:
        lines += [x + s * e for s in (-1, 1) for e in (half - 0.05, half + 0.055)]
    lines = [x for j, x in enumerate(lines) if all(abs(x - e) > 0.035 for e in lines[:j])]
    below = [lo - 0.14 for key, _, _, lo, _, _ in w.holes if key == "window"][:1]
    lines = [(x, x, 0.0, 0.0) for x in lines if 0.03 < x < w.long - 0.03] + [(0.0, 0.0, y, y) for y in below] + [(0.0, 0.0, y, y) for y in (0.125, 0.365, r.high - 0.285, r.high - 0.139)]
    k.panel(w.f, w.long, r.high + LAP, w.gaps + holes + lines, on_lime(LIMEWASH), z=0.0, step=0.335, grime=0.42)
    end = len(m.p)
    # The corners next to a sign move to its edges. One that lay behind it would be dark, and so would the wall for a hand's breadth about it.
    at = np.array([[(q - w.f.o) @ w.f.x, q[1] - w.f.o[1]] for q in m.p[first:end]])
    to = at.copy()
    fixed = [0.0, w.long, *(e for h in w.gaps + holes + lines for e in h[:2])], [0.0, r.high + LAP, *(e for h in w.gaps + holes + lines for e in h[2:])]
    for axis, size in ((0, 0.128), (1, 0.109)):
        lines = np.unique(at[:, axis].round(4))
        for s in {0: [s[0] for s in signs], 1: [s[1] for s in signs][:1]}[axis]:
            i = int(np.argmin(np.abs(lines[:-1] + lines[1:] - 2 * s)))
            for line, x in ((lines[i], s - size), (lines[i + 1], s + size)):
                if min(abs(line - e) for e in fixed[axis]) > 1e-3:
                    to[np.abs(at[:, axis] - line) < 1e-3, axis] = x
    for j, (p, q) in enumerate(zip(at, to), first):
        m.p[j] = m.p[j] + w.f.x * (q[0] - p[0]) + w.f.y * (q[1] - p[1])
        m.uv[j] = m.uv[j] + np.array([q[0] - p[0], p[1] - q[1]]) / m.tile
    # Between two posts the picture begins at a place of its own, and every other time it is turned round.
    edges = sorted(posts)
    for j in range(first, len(m.p), 4):
        mid = (sum(m.p[j:j + 4]) / 4 - w.f.o) @ w.f.x
        bay = sum(mid > e for e in edges)
        for q in range(j, j + 4):
            if bay * 7 % 3 == 1:
                m.uv[q] = m.uv[q] * (-1, 1)
            m.uv[q] = m.uv[q] + (bay * 0.381 + 0.13 * len(side), 0)
    for j in range(first, len(m.p)):
        q = m.p[j] - w.f.o
        x, y = q @ w.f.x, q[1]
        c = m.c[j] * vec(1, 1, 1)
        for a, h, dx, dy, much, tone in stains:
            t = min(1, 1.25 * much) * np.exp(-((x - a) / dx) ** 2 - ((y - h) / dy) ** 2)
            c = c * (1 - t + t * np.asarray(tone))
        if y > r.high - 0.155:
            c = c * vec(0.95, 0.86, 0.70)
        m.c[j] = c
    hue = as_there(m, w.f, first, end)
    goes = {}
    for j in range(first, end, 4):
        q = [((p - w.f.o) @ w.f.x, p[1] - w.f.o[1]) for p in m.p[j:j + 4]]
        bay = sum(sum(x for x, _ in q) / 4 > e for e in edges)
        if bay not in goes:
            s = (m.uv[j + 1][0] - m.uv[j][0]) / (q[1][0] - q[0][0])
            goes[bay] = s, m.uv[j][0] - s * q[0][0], m.uv[j][1] + q[0][1] / m.tile
    hue.picture = lambda x, y, at: (lambda g: ((g[0] * x + g[1]) * m.tile, g[2] * m.tile - y))(goes[sum(at > e for e in edges)])
    for x, y, s in gone:
        lath(k, w.f, x, y, *wide(s), hue, seed=int(x * 100))
    # The wood in it is limed over too.
    wash = on_oak(WASHED * 0.9)
    bare = on_oak(vec(0.25, 0.185, 0.125))
    lapped = lambda a, b, wide_, **more: timber(k, a, b, wide_, 0.07, wash * k.r.uniform(0.8, 1.0), up=w.f.z, seg=0.5, bow=0.010, rough=0.006, edge=0.018, bare=bare, splits=1, **more)
    lapped(w.f.at(-0.02, r.high - 0.220, 0.015), w.f.at(w.long + 0.02, r.high - 0.220, 0.015), 0.15)  # the joists lie on it
    for a, b in r.clear(side, 0.0, 0.14):
        # The sill that the house stands on, limed with the rest, and kicked bare again.
        timber(k, w.f.at(a - 0.01, 0.055, 0.012), w.f.at(b + 0.01, 0.062, 0.012), 0.17, 0.075, wash * 0.62, up=w.f.z, seg=0.27, bow=0.003, rough=0.0035, edge=0.016, bare=bare * 1.1)
    for x in posts:
        lapped(w.f.at(x, 0.0, 0.015), w.f.at(x + k.r.uniform(-0.03, 0.03), r.high - 0.27, 0.015), k.r.uniform(0.14, 0.19), hem=(0.47, 0.62) if any(abs(x - q) < 0.1 for q, _ in hangs) else ())
    return hue


@made_of(GREY_OAK)
def shutters(r):
    """What is shut before the windows when it blows: two leaves of board, that stand open in the thickness of the wall."""
    k = r.k
    for side, w in r.w.items():
        for key, a, b, lo, hi, _ in w.holes:
            if key != "window":
                continue
            for s, x in ((1, a), (-1, b)):
                hue = vec(0.50, 0.39, 0.28) * k.r.uniform(0.85, 1.05)
                k.tint(k.oak, hue * 0.8, 0)
                k.oak.face([w.f.at(x + s * 0.004, lo, 0.0), w.f.at(x + s * 0.004, hi, 0.0), w.f.at(x + s * 0.004, hi, -0.062), w.f.at(x + s * 0.004, lo, -0.062)], w.f.x * s, [(0, 0), (0, 1.1), (0.06, 1.1), (0.06, 0)])
                for j in range(2):
                    z0, z1 = -0.055 - 0.165 * j, -0.055 - 0.165 * (j + 1)
                    y0, y1 = lo + 0.012 + k.r.uniform(0, 0.008), hi - 0.02 - k.r.uniform(0, 0.01)
                    k.beam(w.f.at(x + s * (0.022 + 0.004 * j), y0, (z0 + z1) / 2), w.f.at(x + s * (0.026 + 0.004 * j), y1, (z0 + z1) / 2), 0.158, 0.020, hue * (1 - 0.1 * j), up=w.f.x, chip=0.004, ends=True)
                for y in (lo + 0.16, hi - 0.17):
                    k.beam(w.f.at(x + s * 0.042, y, -0.045), w.f.at(x + s * 0.042, y + 0.004, -0.375), 0.050, 0.018, hue * 0.72, up=w.f.x, chip=0.003, ends=True)
                    k.beam(w.f.at(x + s * 0.053, y, -0.035), w.f.at(x + s * 0.053, y, -0.17), 0.016, 0.004, vec(0.06, 0.052, 0.046), up=w.f.x, chip=0, ends=True)


def leant(r):
    """The shadows of what stands and hangs at the walls, when everything is in its place."""
    m = r.k.batches["dormlim"]
    p, n = np.array(m.p, float), np.array(m.n, float)
    for side in r.w:
        f = r.w[side].f.on(0, 0, 0, pitch=90)
        dark, _ = shaded(r.k, f, (0.0, r.w[side].long, -r.high - LAP, 0.0), 0.0, 0.22, 0.02, 0.030, 0.060, 0.16)
        q = p - f.o
        x, y, z = q @ f.x, q @ f.y, q @ f.z
        for j in np.flatnonzero((np.abs(y) < 0.03) & (n @ f.y > 0.7) & (x > -0.05) & (x < r.w[side].long + 0.05)):
            m.c[j] = m.c[j] * dark(x[j], z[j])


def as_there(m, w, first, end):
    """What colour the wall has at a place, from the corners that it has been given. A piece that is put into it takes after that."""
    p = np.array(m.p[first:end], float) - w.o
    p, c = np.stack([p @ w.x, p @ w.y], 1), np.array(m.c[first:end], float)

    def at(x, y):
        d = ((p - (x, y)) ** 2).sum(1)
        near = np.argpartition(d, 12)[:12]
        t = 1 / (d[near] + 0.003)
        return (c[near] * t[:, None]).sum(0) / t.sum()

    return at


@made_of(CLEFT)
def lath(k, w, x, y, a, b, hue, seed=1):
    """Where the lime has come down one sees the laths, and the clay that was pressed through them."""
    r = np.random.default_rng(seed)
    k.tint(k.clay, vec(0.27, 0.205, 0.135), 0.05)
    k.oak.kind = SILVER
    back = [[w.at(x + a * e * cos(u), y + b * e * sin(u), -0.017) for u in np.arange(10) * pi / 5] for e in (0.0, 0.34, 0.60, 1.02)]
    for one, two in zip(back, back[1:]):
        for j in range(10):
            i = (j + 1) % 10
            k.clay.face([one[j], two[j], two[i], one[i]], w.z, [(0, 0)] * 4, tones=[0.50 + 0.35 * min(1, max(0, (y + 0.7 * b - e[1] + w.o[1]) / b)) for e in (one[j], two[j], two[i], one[i])])
    h = y - b + 0.01
    while h < y + b:
        # They were split, not sawn, and some have gone the same way as the clay.
        row, c_ = round((h - y + b) / 0.045), on_oak(vec(0.44, 0.365, 0.27)) * r.uniform(0.75, 1.1)
        tip, high_ = r.uniform(-0.011, 0.011), r.uniform(0.018, 0.032)
        for s, t in ((-1, -0.25), (0.30, 1)) if row == 3 else ((-1, 0.35),) if row == 1 else ((-1, 1),):
            e0, e1 = x + s * (a + 0.02), x + t * (a + 0.02)
            k.tint(k.oak, c_, 0.10)
            us = np.linspace(e0, e1, max(3, round((e1 - e0) / 0.055)))
            mid_ = lambda u: h + tip * (u - x) / a
            for u, v in zip(us, us[1:]):
                for (y0, z0), (y1, z1), up_ in (((-high_ / 2, -0.005), (high_ / 2, -0.003), 0.0), ((high_ / 2, -0.003), (high_ / 2, -0.015), 1.0), ((-high_ / 2, -0.005), (-high_ / 2, -0.015), -1.0)):
                    k.oak.face([w.at(u, mid_(u) + y0, z0), w.at(v, mid_(v) + y0, z0), w.at(v, mid_(v) + y1, z1), w.at(u, mid_(u) + y1, z1)], w.way(0, up_, 1 - abs(up_)), [(y0, -u), (y0, -v), (y1, -v), (y1, -u)], tones=[e * (0.55 + 0.45 * min(1, max(0, (y + b * 0.75 - h) / (1.1 * b)))) for e in [1 - 0.5 * abs(up_)] * 2 + [1 - 0.6 * abs(up_)] * 2])
        for _ in range(3):
            u = x + r.uniform(-a, a)
            k.tint(k.clay, vec(0.33, 0.26, 0.18) * r.uniform(0.7, 1.1), 0.05)
            s = r.uniform(0.012, 0.03)
            k.clay.face([w.at(u - s, h + 0.016, -0.012), w.at(u + s, h + 0.015, -0.012), w.at(u + s * 0.7, h + 0.034, -0.007), w.at(u - s * 0.8, h + 0.033, -0.007)], w.z, [(0, 0)] * 4)
        h += r.uniform(0.040, 0.050)
    for _ in range(12):
        u, v, d = x + r.uniform(-a, a) * 0.8, y + r.uniform(-b, b) * 0.8, r.uniform(-1, 1)
        k.pole(w.at(u, v, -0.006), w.at(u + 0.05 * cos(d), v + 0.05 * sin(d) - 0.015, -0.002), 0.0013, vec(0.44, 0.34, 0.17) * r.uniform(0.6, 1.1), k.straw, 3, 0.7, ends=False)
    # The edge that is left, which comes in over the straight one of the hole.
    edge, inner = [], []
    wave = r.uniform(0, 2 * pi, 5)
    per = 9
    for j in range(4 * per):
        t = 2 * (j % per) / per - 1
        g = [(t, -1), (1, t), (-t, 1), (-1, -t)][j // per]
        edge.append((x + a * g[0], y + b * g[1]))
        u = atan2(g[1], g[0])
        q = 0.70 + 0.10 * sin(2 * u + wave[0]) + 0.10 * sin(3 * u + wave[1]) + 0.055 * sin(5 * u + wave[2]) + 0.045 * sin(8 * u + wave[3]) + r.choice((-0.055, -0.01, 0.015, 0.045))
        inner.append((x + a * cos(u) * q, y + b * sin(u) * q))
    n = len(edge)
    k.tint(k.clay, vec(0.47, 0.405, 0.305), 0.06)
    rest = [(x + (p - x) * g, y + (q - y) * g) for (p, q), g in zip(inner, 0.88 + 0.09 * np.sin(np.arange(n) * 0.9 + wave[0]) * np.sin(np.arange(n) * 2.3 + wave[1]) - 0.05 * r.random(n))]
    for j in range(n):
        i = (j + 1) % n
        k.clay.face([w.at(*inner[j], -0.004), w.at(*inner[i], -0.004), w.at(*rest[i], -0.005), w.at(*rest[j], -0.005)], w.z, [(0, 0)] * 4, tones=[0.9, 0.9, 1.12, 1.12])
        k.clay.face([w.at(*rest[j], -0.005), w.at(*rest[i], -0.005), w.at(*rest[i], -0.016), w.at(*rest[j], -0.016)], w.way(x - rest[j][0], y - rest[j][1], 0), [(0, 0)] * 4, tones=[0.7, 0.7, 0.45, 0.45])
    m = k.plaster
    k.tint(m, on_lime(vec(1, 1, 1)), 0.0)
    m = m.to if isinstance(m, Ours) else m
    m.brush, m.shift = vec(1, 1, 1), np.zeros(2)
    near = [(p + (x_ - p) * 0.22, q + (y_ - q) * 0.22) for (p, q), (x_, y_) in zip(inner, edge)]  # What the light does at the rim stays there.
    for j in range(n):
        i = (j + 1) % n
        for (one, a_), (two, b_) in (((edge, 0), (near, 0)), ((near, 0), (inner, 0.002))):
            m.face([w.at(*one[j], a_), w.at(*one[i], a_), w.at(*two[i], b_), w.at(*two[j], b_)], w.z, [hue.picture(*p, x) for p in (one[j], one[i], two[i], two[j])], tones=[hue(*p) for p in (one[j], one[i], two[i], two[j])])
        m.face([w.at(*inner[j], 0.002), w.at(*inner[i], 0.002), w.at(*inner[i], -0.014), w.at(*inner[j], -0.014)], w.way(x - inner[j][0], y - inner[j][1], 0), [(0, 0), (0.05, 0), (0.05, 0.02), (0, 0.02)], tones=[hue(*inner[j]) * e for e in (0.85, 0.85, 0.55, 0.55)])


def crack(k, w, x, y, way, long, seed=1, wide=0.004):
    """Where the clay has drawn apart. It forks."""
    r = np.random.default_rng(seed)
    k.tint(k.clay, vec(0.33, 0.28, 0.215), 0.05)
    a, left, p = radians(way), long, np.array([x, y], float)
    while left > 0:
        step = r.uniform(0.03, 0.08)
        q = p + step * np.array([cos(a), sin(a)])
        t0, t1 = (wide * (0.25 + 0.75 * max(0, e) / long) for e in (left, left - step))
        n = np.array([-sin(a), cos(a)]) / 2
        k.clay.face([w.at(*(p - n * t0), 0.0012), w.at(*(q - n * t1), 0.0012), w.at(*(q + n * t1), 0.0012), w.at(*(p + n * t0), 0.0012)], w.z, [(0, 0)] * 4)
        if r.random() < 0.12 and left > 0.15:
            crack(k, w, *q, degrees(a) + r.choice((-50, 50)), left * 0.4, seed + 7, wide * 0.6)
            k.tint(k.clay, vec(0.33, 0.28, 0.215), 0.05)
        a += r.normal(0, 0.38)
        a += 0.25 * (radians(way) - a)
        p, left = q, left - step


# ------------------------------------------------------------------------------------------------- what stands about
@made_of(lambda f, long, *a, **more: (CLEFT, ELM, SAWN, PINE)[round(long * 50) % 4])
def coffer(k, f, long, deep, high, colour, lid=0.0, feet=True, straps=2, grips=False, worn=0.10):
    """A chest of six boards. X is its length, it opens towards Z, and `lid` is how far it gapes in degrees."""
    base, t = np.asarray(colour, float), 0.024
    foot = 0.07 if feet else 0.0
    for x in (0.0, long - t):
        plank(k, f, (x, x + t), (0.0, high - 0.03), (0.01, deep - 0.01), base * k.r.uniform(0.85, 1.0), 0.005)
    n = 1
    for j in range(n):
        y0, y1 = foot + (high - 0.03 - foot) * j / n, foot + (high - 0.03 - foot) * (j + 1) / n - 0.002
        for z in (0.0, deep - t):
            plank(k, f, (t * 0.2, long - t * 0.2), (y0, y1), (z, z + t), base * k.r.uniform(0.9, 1.08), 0.005, seg=0.4)
    k.tint(k.clay, SOOT, 0)
    k.clay.face([f.at(x, high - 0.10, z) for x, z in ((0.01, 0.01), (long - 0.01, 0.01), (long - 0.01, deep - 0.01), (0.01, deep - 0.01))], f.y, [(0, 0)] * 4)
    g = f.on(0, high - 0.03, 0.0, pitch=-lid)
    zs = np.linspace(-0.012, deep + 0.018, 3)
    for a, b in zip(zs, zs[1:]):
        plank(k, g, (-0.018, long + 0.018), (0.0, 0.028), (a, b - 0.002), base * k.r.uniform(0.85, 1.05), 0.007, seg=0.4)
    iron = vec(0.060, 0.055, 0.052)
    for j in range(straps):
        x = long * (j + 0.5) / straps if straps > 1 else long / 2
        x += (0.5 - (j + 0.5) / straps) * long * 0.25
        k.plain(k.m_rust, f, (x - 0.016, x + 0.016), (foot + 0.02, high - 0.031), (deep, deep + 0.004), iron, skip="b")
        k.plain(k.m_rust, g, (x - 0.016, x + 0.016), (-0.003, 0.032), (deep + 0.0165, deep + 0.0215), iron, skip="b")
        k.plain(k.m_rust, g, (x - 0.016, x + 0.016), (0.0285, 0.032), (0.0, deep + 0.022), iron, skip="d")
        for y in (foot + 0.06, high - 0.10):
            k.pole(f.at(x, y, deep + 0.002), f.at(x, y, deep + 0.009), 0.007, iron * 1.2, k.m_rust, 6, 0.6)
    k.plain(k.m_rust, f, (long / 2 - 0.035, long / 2 + 0.035), (high - 0.135, high - 0.045), (deep, deep + 0.006), iron * 1.1, skip="b")
    k.plain(k.clay, f, (long / 2 - 0.004, long / 2 + 0.004), (high - 0.105, high - 0.085), (deep + 0.0055, deep + 0.0068), SOOT * 0.2, skip="b")
    if grips:
        for x, s in ((0.0, -1), (long, 1)):
            old = None
            for a in np.linspace(0, pi, 7):
                p = f.at(x + s * (0.012 + 0.03 * sin(a)), high * 0.62 - 0.055 * sin(a), deep / 2 + 0.07 * cos(a))
                if old is not None:
                    k.pole(old, p, 0.009, ROPE, k.m_rope, 6, 1.0, ends=False, spread=0.04)
                old = p
    k.solid(f, (0, long), (0, deep), (0, high))


@made_of(lambda f, high=0.42, *a, **more: (ASH, ELM, SAWN)[round(high * 100) % 3])
def milk_stool(k, f, high=0.42, r=0.16, base=WORN, legs=3, solid=True):
    k.tint(k.oak, np.asarray(base), 0.10)
    round_(k, k.oak, f, [(0.0, high - 0.042), (r * 0.94, high - 0.040), (r, high - 0.022), (r * 0.97, high - 0.003), (r * 0.6, high - 0.004), (0, high - 0.008)], 15, 0.028, seed=k.r.uniform(0, 6), board=True)
    for j in range(legs):
        a = 2 * pi * j / legs + k.r.uniform(-0.1, 0.1)
        k.pole(f.at(r * 1.20 * cos(a), 0, r * 1.20 * sin(a)), f.at(r * 0.58 * cos(a), high - 0.03, r * 0.58 * sin(a)), 0.017, np.asarray(base) * 0.75, n=8, thin=1.15, ends=not solid)
    if solid:
        k.drum(f, r, (0, high))


@made_of(SAWN)
def form(k, f, long, high=0.44, deep=0.27, base=WORN):
    """A bench: a thick board, hollowed by those who sat on it, on two splayed boards."""
    timber(k, f.at(-long / 2, high - 0.025, 0), f.at(long / 2, high - 0.025, 0), deep, 0.050, np.asarray(base) * 1.05, seg=0.35, bow=0.004, rough=0.005, edge=0.014, ends=True)
    for x, s in ((-long / 2 + 0.24, -1), (long / 2 - 0.24, 1)):
        k.beam(f.at(x + s * 0.07, 0, 0), f.at(x, high - 0.045, 0), deep * 0.88, 0.040, np.asarray(base) * 0.7, up=f.x, chip=0.006)
    k.beam(f.at(-long / 2 + 0.24, high * 0.42, 0), f.at(long / 2 - 0.24, high * 0.42, 0), 0.03, 0.06, np.asarray(base) * 0.6, chip=0.005)
    k.solid(f, (-long / 2, long / 2), (-deep / 2, deep / 2), (0, high))


def rushmat(k, f, long, wide, seed=1, colour=vec(0.36, 0.28, 0.15)):
    """A mat of rushes, curled up at a corner."""
    n, m = round(long / 0.11) + 1, round(wide / 0.11) + 1
    X, Z = np.meshgrid(np.linspace(0, long, n), np.linspace(0, wide, m), indexing="ij")
    q = np.stack([X * 2.2, Z * 2.2, 0 * X], -1).reshape(-1, 3)
    Y = 0.010 + 0.006 * (1 + noise(q, seed).reshape(X.shape)) + 0.05 * np.exp(-((X - long) ** 2 + (Z - wide) ** 2) / 0.03)
    X = X + 0.015 * noise(q * 2, seed + 1).reshape(X.shape)
    Z = Z + 0.015 * noise(q * 2, seed + 2).reshape(X.shape)
    lay(k, "rushes", f, np.stack([X, Y, Z], -1), colour, per=(2, 2), both=True, thick=0.010, tone=1 + 0.18 * noise(q * 0.9, seed + 3).reshape(X.shape), folds=0.3)


def litter(k, count, where, seed=5):
    """Straw that came out of the beds."""
    r = np.random.default_rng(seed)
    m = k.straw
    for _ in range(count):
        u, v = where(r)
        a, long, w = r.uniform(0, pi), r.uniform(0.03, 0.17), r.uniform(0.0012, 0.0022)
        m.brush = vec(0.42, 0.32, 0.15) * r.uniform(0.5, 1.15)
        d, s = vec(cos(a), 0, sin(a)) * long / 2, vec(-sin(a), 0, cos(a)) * w
        y = r.uniform(0.002, 0.008)
        c = vec(u, y, v)
        bend = vec(-sin(a), 0, cos(a)) * r.uniform(-0.15, 0.15) * long
        m.face([HOUSE.at(*q) for q in (c - d - s, c + bend - s, c + bend + s, c - d + s)], UP, [(0, 0)] * 4)
        m.face([HOUSE.at(*q) for q in (c + bend - s, c + d - s * 0.5, c + d + s * 0.5, c + bend + s)], UP, [(0, 0)] * 4)


def herbs(k, p, colour, long=0.34, seed=1):
    """Wormwood and tansy against the fleas, hung by its stalks."""
    r = np.random.default_rng(seed)
    k.pole(p, p - UP * 0.07, 0.003, ROPE, k.m_rope, 4, 1.0, ends=False)
    top = p - UP * 0.07
    for _ in range(11):
        a, o = r.uniform(0, 2 * pi), r.uniform(0.15, 1) * 0.085
        l = long * r.uniform(0.6, 1.05)
        e = top + vec(o * cos(a), -l, o * sin(a))
        mid = top + vec(o * 0.35 * cos(a), -l * 0.45, o * 0.35 * sin(a))
        k.pole(top + UP * r.uniform(0, 0.05), mid, 0.0022, colour * 0.8, k.straw, 3, 1.0, ends=False)
        k.pole(mid, e, 0.0022, colour * 0.9, k.straw, 3, 0.8, ends=False)
        for _ in range(3):
            t = r.uniform(0.1, 1.0)
            c = mid + (e - mid) * t
            d = vec(r.normal(), r.normal() * 0.6 - 0.5, r.normal())
            d = unit(d) * r.uniform(0.022, 0.042)
            s = unit(np.cross(d, vec(r.normal(), r.normal(), r.normal()))) * 0.0075
            k.straw.brush = colour * r.uniform(0.55, 1.35)
            for g in (1, -1):
                k.straw.face([c, c + d * 0.6 + s, c + d, c + d * 0.6 - s], np.cross(d, s) * g, [(0, 0)] * 4)
    k.pole(top - UP * 0.012, top + UP * 0.012, 0.016, ROPE, k.m_rope, 7, 1.0)


def peg(k, w, x, y, base=WORN * 0.7):
    k.pole(w.at(x, y, 0.0), w.at(x, y + 0.03, 0.125), 0.012, base, n=7, thin=0.9)


@made_of(ELM)
def rail(k, w, x, y, count, base=None):
    timber(k, w.at(x[0], y, 0.016), w.at(x[1], y + 0.006, 0.016), 0.032, 0.095, on_oak(WASHED * 0.8) if base is None else base, seg=0.5, bow=0.004, rough=0.003, edge=0.010, ends=True, bare=on_oak(vec(0.25, 0.185, 0.125)) if base is None else None)
    out = []
    for j in range(count):
        a = x[0] + (x[1] - x[0]) * (j + 0.5) / count + k.r.uniform(-0.02, 0.02)
        peg(k, w.on(0, 0, 0.025), a, y)
        out.append(a)
    return out


def creased(p, much=14, least=0.55, most=1.15):
    """How dark it is deep in the folds of what hangs as [across][down], on the side that one sees, and how light on their backs."""
    n = len(p)
    way = ways_of(p)
    deep = ((p - np.mean([p[np.clip(np.arange(n) + s, 0, n - 1)] for s in range(-3, 4)], 0)) * way).sum(2)
    return np.clip(1 + much * deep * np.where(way[:, :, 2] > 0, 1, -1), least, most)


def garment(k, name, w, x, y, them, colour, per=(8, 8), thick=0.006, z=0.02, trim=None, buttons=0, lining=None):
    """What hangs on a peg, which goes through its loop. Its hem is paler with the dust of the road. `trim` is the colour of its edges, `lining` of
    what one sees at its neck, and down the front it has so many `buttons`."""
    f = w.on(x, y + 0.02, z)
    for e, p in enumerate(them):
        about = len(them) > 1
        q = softened(p, 2, about)
        p = np.concatenate([p[:, :1], q[:, 1:]], 1)
        m, long = p.shape[1], -p[:, :, 1].min()
        tone = (1 + 0.05 * noise(p.reshape(-1, 3) * 5, int(x * 50)).reshape(p.shape[:2])) * (1 - 0.15 * np.clip((-p[:, :, 1] - long * 0.75) / (long * 0.25), 0, 1))
        if not about:
            tone = tone * creased(p, 17, 0.42, 1.28)
        if about:
            # Deep in a fold it is dark, and on the back of one the nap has worn pale.
            deep = ((p - np.mean([np.roll(p, s, 0) for s in range(-3, 4)], 0)) * ways_of(p, True)).sum(2)
            tone = tone * np.clip(1 + 16 * deep, 0.55, 1.25)
        edge = lambda i, j, m=m, e=e, n=len(p): (lining if lining is not None and e == 0 and j < 2 and not n // 5 <= i < n - n // 5 else trim if trim is not None and (j >= m - (2 if e else 1) or (e == 0 and j < 1)) else colour)
        lay(k, name, f, p, edge if trim is not None or lining is not None else colour, per=per, both=True, thick=thick, folds=0.95, tone=tone, around=about, flat=0.0160 if about else 0.0120)
        if not about:
            k.tint(k.clay, np.asarray(colour) * 0.62, 0)
            heights = np.linspace(-0.30 * long, -0.96 * long, 4)
            ends = []
            for h in heights:
                row = p[np.abs(p[:, :, 1] - h) < 0.06]
                ends.append((np.quantile(row[:, 0], 0.12), np.quantile(row[:, 0], 0.88), np.quantile(row[:, 2], 0.15)))
            for (a0, b0, z0), (a1, b1, z1), h0, h1 in zip(ends, ends[1:], heights, heights[1:]):
                k.clay.face([f.at(a0, h0, z0), f.at(b0, h0, z0), f.at(b1, h1, z1), f.at(a1, h1, z1)], f.z, [(0, 0)] * 4)
        if buttons and e == 0:
            front = len(p) // 2
            line = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p[front], axis=0), axis=1))])
            for j in range(buttons):
                s = 0.07 + 0.062 * j
                c = vec(*(np.interp(s, line, p[front, :, a]) for a in range(3))) + (0, 0, thick)
                k.tint(k.clay, vec(0.30, 0.235, 0.135), 0.1)
                k.lathe(k.clay, f.on(*c, pitch=90), [(0.0105, 0.0), (0.0095, 0.006), (0, 0.009)], 7)
    k.m_rope.brush = ROPE * 0.6
    k.pole(f.at(-0.022, -0.005, 0.05), f.at(0.0, 0.022, 0.075), 0.004, ROPE * 0.6, k.m_rope, 4, 1.0, ends=False)
    k.pole(f.at(0.022, -0.005, 0.05), f.at(0.0, 0.022, 0.075), 0.004, ROPE * 0.6, k.m_rope, 4, 1.0, ends=False)


def broom(k, a, b, seed=1):
    """A birch broom from its tip at `a` to the end of its stick at `b`."""
    r = np.random.default_rng(seed)
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = unit(b - a)
    k.pole(a + d * 0.35, b, 0.013, vec(0.80, 0.62, 0.42), n=7)
    x = unit(np.cross(d, vec(0.3, 0.1, 1)))
    z = np.cross(d, x)
    for _ in range(46):
        t, o = r.uniform(0, 2 * pi), sqrt(r.uniform(0, 1))
        s = x * cos(t) + z * sin(t) * 0.7
        k.pole(a + d * 0.52 + s * 0.014 * o, a + d * r.uniform(-0.02, 0.10) + s * 0.140 * o, 0.0034, vec(0.13, 0.085, 0.055) * r.uniform(0.7, 1.4), k.straw, 3, 0.6, ends=False)
    for t in (0.36, 0.44):
        k.pole(a + d * (t - 0.012), a + d * (t + 0.012), 0.030, ROPE * 0.8, k.m_rope, 9, 1.0)


@made_of(CLEFT)
def press(k, f, long, deep, high, levels):
    """A rack for the bedding: two ladders of ash poles against the wall, and boards of all kinds on their rungs."""
    for x in (0.06, long - 0.06):
        for z in (0.035, deep - 0.02):
            k.pole(f.at(x + k.r.uniform(-0.01, 0.01), 0, z + 0.02 * (z > 0.1)), f.at(x + k.r.uniform(-0.012, 0.012), high + k.r.uniform(-0.03, 0.12), z), 0.024, WORN * k.r.uniform(0.85, 1.1), n=8, thin=0.86)
        for y in levels:
            k.pole(f.at(x, y - 0.045, -0.01), f.at(x, y - 0.045, deep + 0.03), 0.014, WORN * 0.8, n=6, thin=0.95)
    for j, y in enumerate(levels):
        cut = (0.0, *sorted(deep * (0.5 + k.r.uniform(-0.08, 0.08)) for _ in range(1)), deep)
        for a, b in zip(cut, cut[1:]):
            plank(k, f, (k.r.uniform(-0.05, 0.02), long + k.r.uniform(-0.03, 0.06)), (y - 0.030, y), (a + 0.004, b - 0.004), vec(0.62, 0.49, 0.36) * k.r.uniform(0.75, 1.2), 0.008, seg=0.5, warp=0.004)
    k.solid(f, (0, long), (0, deep), (0, high))
    return levels


CLOAKS = dict(
    a=(hung, dict(seed=5, long=1.04, hem=1.9)), b=(hung, dict(seed=8, long=0.92, hem=1.7, slant=-0.02)),
    e=(hung, dict(seed=12, long=1.16, hem=2.2, slant=0.03)), g=(coat, dict(long=0.60, hem=0.185, sleeve=0.50, seed=35, folds=6, shoulder=0.150, tilt=4.0)), f=(hung, dict(seed=21, long=0.98, hem=2.0)),
)


def more_jobs():
    out = {("cloak", key): job for key, job in CLOAKS.items()}
    out["curtain", "east"] = drawn, dict(wide=2.5, high=1.52, rings=tuple(np.round(np.array([0.10, 0.22, 0.37, 0.46, 0.64, 0.80, 0.90, 1.10, 1.22, 1.46]), 3)), seed=4)
    out["curtain", "yard"] = drawn, dict(wide=2.1, high=1.48, rings=(0.05, 0.10, 0.17, 0.22, 0.30, 0.36, 0.45, 0.50), seed=9, tie=(0.10, -0.92))
    out["curtain", "corner"] = drawn, dict(wide=2.5, high=1.62, rings=(0.08, 0.20, 0.30, 0.52, 0.66, 0.90, 1.16, 1.28, 1.52), seed=12)
    out["curtain", "west"] = drawn, dict(wide=1.9, high=1.40, rings=(0.06, 0.13, 0.24, 0.31, 0.47, 0.55, 0.68, 0.76), seed=17)
    for j, (w, l, b, s, a) in enumerate(((0.42, 0.80, 0.42, 2, 0.06), (0.34, 0.74, 0.38, 5, -0.10), (0.46, 0.86, 0.46, 7, 0.0))):
        out["towel", j] = over_rail, dict(wide=w, long=l, back=b, seed=s, askew=a, r=0.025, wall=-0.085, gather=0.76 + 0.05 * j, cell=0.042)
    for key, w, l, b, s, a in (("wet", 0.68, 0.90, 0.48, 31, 0.03), ("sheet", 0.66, 0.84, 0.52, 34, -0.02), ("cloth", 0.44, 0.80, 0.40, 37, 0.09)):
        out["horse", key] = over_rail, dict(wide=w, long=l, back=b, seed=s, askew=a, r=0.013, gather=0.88, cell=0.055, floor=-1.14 if key != "cloth" else -0.66)
    line = out.__setitem__
    line(("line", 0), (shirt, dict(half=0.240, arm=0.46, long=1.00, seed=5)))
    line(("line", 1), (thrown, dict(seed=44, wide=1.62, front=0.86, back=0.66, askew=-0.09, sag=0.030, gather=0.66, rows=24, across=40, bend=0.05, thick=0.012)))
    line(("line", 2), (shirt, dict(half=0.200, arm=0.36, long=0.76, seed=9)))
    out["foot", "shirt"] = over_rail, dict(wide=0.44, long=0.80, back=0.30, seed=76, askew=0.16, r=0.022, gather=0.80, cell=0.046, wall=-0.035)
    deep = (plane, (0, -0.43, 0), (0, 1, 0))
    out["skin"] = heaped, dict(size=(1.06, 0.62), seed=4, things=[deep, (box, (-0.60, -0.5, -0.04), (0.73, 0.008, 0.470), 0.016), (plane, (0, 0, 0.0), (0, 0, 1))], at=(0.02, 0.09, 0.27), crush=0.90, bend=0.22, rest=0.05)
    floor_ = (plane, (0, 0, 0), (0, 1, 0))
    out["heap", "chest"] = heaped, dict(size=(0.92, 0.62), seed=9, things=[deep, (box, (-0.36, -0.5, -0.24), (0.36, 0.0, 0.21), 0.012), (plane, (0, 0, -0.22), (0, 0, 1))], at=(0.02, 0.16, 0.0), crush=0.70, rest=0.045, bend=0.20)
    out["heap", "bench"] = heaped, dict(size=(0.95, 0.60), seed=11, things=[(plane, (0, -0.44, 0), (0, 1, 0)), (box, (-1.1, -0.10, -0.135), (1.1, 0.0, 0.135), 0.012)], at=(0.0, 0.14, 0.05), crush=0.72, rest=0.045)
    return out


def curtain_at(k, f, p, name, colour, rings, rod_long, per=(6, 6), hang=None):
    """The rod, its rings and the cloth. In the frame X is along the rod and Y is 0 at it."""
    k.pole(f.at(-0.02, 0, 0), f.at(rod_long, 0.012, 0), 0.013, WORN * 0.8, n=7, thin=0.95)
    for x in rings:
        ring = [f.at(x + 0.004 * sin(a), 0.002 + 0.021 * cos(a), 0.021 * sin(a)) for a in np.linspace(0, 2 * pi, 8)]
        for a, b in zip(ring, ring[1:]):
            k.pole(a, b, 0.0032, vec(0.30, 0.22, 0.12), k.m_rust, 3, 1.0, ends=False, spread=0.02)
    # Its own weight draws the folds straight, and a cord in its hem keeps it up between the rings.
    p = p.copy()
    for j in range(6):
        p[:, j, 1] += (-0.018 - p[:, 0, 1]) * 0.66 * (1 - j / 6)
    for _ in range(5):
        p[:, 2:-1] = 0.4 * p[:, 2:-1] + 0.3 * (p[:, 1:-2] + p[:, 3:])
    lay(k, name, f, p, colour, per=per, both=True, thick=0.004, folds=0.8, tone=1 - 0.22 * np.clip((-p[:, :, 1] - 1.15) / 0.4, 0, 1), flat=0.0235)
    if hang:
        for x, y in hang:
            k.beam(f.at(x, -0.05, -0.022), f.at(x, y + 0.02, -0.022), 0.040, 0.022, WORN * 0.75, up=f.z, chip=0.004, ends=True)
            for g in (-0.014, 0.0, 0.014):
                old = None
                for a in np.linspace(0, 2 * pi, 7):
                    p = f.at(x + g + 0.004 * sin(a), 0.018 * cos(a) * 1.1, -0.010 + 0.030 * sin(a))
                    if old is not None:
                        k.pole(old, p, 0.005, ROPE, k.m_rope, 3, 1.0, ends=False)
                    old = p


def make(r):
    k = r.k
    stuff(k)
    u0, u1, v0, v1 = r.spec.box
    beds = nine()
    got = let_fall({**jobs_of(beds), **more_jobs()})
    ceiling(r)
    aisle = [((4.75, 17.5), (4.6, 20.0)), ((4.6, 20.0), (3.9, 26.9)), ((4.75, 18.2), (6.5, 18.6)), ((6.5, 18.6), (6.45, 26.0)), ((6.5, 18.6), (8.6, 18.3)), ((4.6, 18.4), (1.0, 18.1)), ((4.2, 22.4), (1.2, 22.4)),
             ((3.0, 19.9), (1.0, 19.9)), ((6.5, 20.6), (8.6, 20.6)), ((6.5, 24.4), (8.6, 24.4)), ((6.5, 26.1), (8.3, 26.1)), ((3.6, 25.2), (1.9, 25.1))]
    for side in r.w:
        r.hem(side)
    greasy, damp, smoke = vec(0.55, 0.42, 0.28), vec(0.62, 0.55, 0.42), vec(0.30, 0.25, 0.20)
    heads = {}
    for b in beds:
        f = b.frame()
        m = f.at(0, 0, b.wide / 2) - HOUSE.o
        u, v = m @ HOUSE.x, m @ HOUSE.z
        side = {0: "west", 180: "east", 90: "end"}[b.turn]
        w = r.w[side]
        x = w.at(u if side in ("front", "end") else v)
        heads[b.name] = side, x
    dirt = {side: [(x, 0.72, 0.36, 0.26, 0.62, greasy) for s, x, *_ in heads.values() if s == side] for side in r.w}
    W = r.w
    dirt["front"] += [(W["front"].at(u), 0.95, 0.5, 0.35, 0.55, damp) for u in (6.9, 8.1)] + [(W["front"].at(6.0), 2.08, 0.17, 0.30, 0.85, smoke), (W["front"].at(8.56), 1.45, 0.13, 0.45, 0.75, smoke), *((W["front"].at(u), 1.55, 0.16, 0.22, 0.35, greasy) for u in (0.9, 1.7, 2.9, 3.6)), (W["front"].at(4.0), 1.15, 0.22, 0.30, 0.6, greasy), (W["front"].at(5.5), 1.15, 0.16, 0.30, 0.5, greasy), (W["front"].at(2.2), 0.20, 1.6, 0.16, 0.6, damp)]
    dirt["west"] += [(W["west"].at(22.49), 0.35, 0.45, 0.30, 0.45, damp), (W["west"].at(17.5), 1.9, 0.7, 0.8, 0.45, damp), (W["west"].at(22.0), 1.9, 0.25, 0.4, 0.3, smoke)]
    dirt["east"] += [(W["east"].at(26.15), 1.35, 0.14, 0.50, 0.55, smoke), (W["east"].at(27.4), 2.1, 0.8, 0.5, 0.5, damp)]
    dirt["end"] += [(W["end"].at(4.29), 0.35, 0.45, 0.30, 0.45, damp), (W["end"].at(6.0), 0.8, 0.9, 0.9, 0.25, damp)]
    hung = {}
    for j, b in enumerate(beds):
        side, x = heads[b.name]
        hung.setdefault(side, []).append((x + [0.04, -0.06, 0.02, 0.0, 0.0, 0.05, -0.03, 0.03, -0.02][j], dict(west=1.34, end=1.36, east=1.33)[side]))
        heads[b.name] = side, *hung[side][-1]
    at, bare = lambda side, *places: tuple(W[side].at(p) for p in places), {}
    bare["front"] = white(r, "front", dirt["front"], at("front", 0.56, 3.98, 8.80), [(W["front"].at(2.9), 1.98, 0.6)] and [], signs=hung.get("front", ()), hangs=[(W["front"].at(0.78) + (W["front"].at(3.72) - W["front"].at(0.78)) * (j + 0.5) / 8, e) for j, e in ((0, 0.17), (3, 0.10), (4, 0.08), (5, 0.10), (7, 0.19))])
    bare["west"] = white(r, "west", dirt["west"], at("west", 17.52, 19.95, 21.72, 23.28, 25.15, 27.44), [(W["west"].at(20.62), 1.66, 0.62)], signs=hung.get("west", ()), hangs=[(W["west"].at(19.95), 0.17), (W["west"].at(21.50), 0.15)])
    bare["east"] = white(r, "east", dirt["east"], at("east", 17.52, 20.62, 22.45, 24.36, 26.2, 27.44), [(W["east"].at(23.3), 0.98, 0.5)] and [], signs=hung.get("east", ()), hangs=[(W["east"].at(24.36), 0.19)])
    bare["end"] = white(r, "end", dirt["end"], at("end", 0.56, 1.72, 3.45, 5.06, 6.98, 8.78), [], signs=hung.get("end", ()))
    k.oak.kind = CLEFT
    r.doorways()
    r.windows()
    k.oak.kind = SILVER
    shutters(r)
    f = {side: W[side].f for side in W}
    for side, p, y, way, long, seed in (("west", 20.45, 1.72, 150, 0.55, 2), ("west", 20.60, 1.50, -95, 0.45, 9), ("end", 3.72, 0.56, -120, 0.30, 17)):
        crack(k, f[side], W[side].at(p), y, way, long, seed)
    for b in beds:
        make_bed(k, b, got)
        f = b.frame()
        mid = f.at(b.long * 0.52, 0, b.wide / 2) - HOUSE.o
        out = f.at(b.long * 0.55, 0, b.wide + 0.33 if b.side > 0 else -0.33) - HOUSE.o
        r.spot("lie", out @ HOUSE.x, out @ HOUSE.z, {0: 90, 180: -90, 90: 180}[b.turn], seat=(mid @ HOUSE.x, mid @ HOUSE.z), high=round(b.top - b.sag + 0.01, 3))
    rust, straw_, lime = vec(0.36, 0.105, 0.060), vec(0.50, 0.36, 0.14), CHALK * 0.78
    hues = dict(west_1=lime, west_2=straw_, west_3=lime * 0.9, corner=vec(0.33, 0.36, 0.17), window=vec(0.42, 0.31, 0.13), east_4=lime, east_3=straw_ * 0.9, east_2=rust * 1.1, east_1=lime * 0.95)
    for j, (b, what) in enumerate(zip(beds, MARKS)):
        side, x, y = heads[b.name]
        mark(k, W[side].f, x, y + 0.006 * (-1) ** j, what, hues[b.name], tilt=[1.5, -3, 0.8, 2.2, -1.0, 7.0, -2, 1, -1.5][j], ground=vec(0.25, 0.19, 0.13) * [1.0, 0.8, 1.15][j % 3])
    stripped(r, beds[5], got)
    by_the_door(r, got)
    washing(r, got)
    by_the_beds(r, beds, got)
    in_the_middle(r, got)
    at_table(r, got)
    horse(r, got)
    left_behind(r, beds, got)
    under(r, beds, got)
    own_things(r, beds, got)
    leant(r)
    boarded(r, aisle)
    strewn(r, beds)
    # It is tallow that they burn here, and that is yellow.
    wax = k.batches["wax"]
    wax.c[:] = [c * vec(0.74, 0.62, 0.42) for c in wax.c]


def stripped(r, b, got):
    """The bed that nobody has had this week: its straw is rolled up, and the blanket lies on it."""
    k, f = r.k, b.frame()
    wood = np.asarray(b.wood)
    for j in range(6):
        x0, x1 = 0.06 + (b.long - 0.12) * j / 6, 0.06 + (b.long - 0.12) * (j + 1) / 6
        plank(k, f, (x0 + 0.004, x1 - 0.008 - 0.02 * (j == 3)), (b.high - 0.022, b.high + 0.004), (0.045, b.wide - 0.045), vec(0.66, 0.50, 0.35) * k.r.uniform(0.8, 1.15), 0.005, warp=0.003)
    rolled(k, "ticking", f.on(0.40, b.high + 0.012, b.wide / 2, turn=90), 0.72, 0.185, vec(0.48, 0.42, 0.32), 2.6, seed=4)
    folded(k, "blanket", f.on(1.06, b.high + 0.004, b.wide / 2 + 0.03, turn=80), 0.56, 0.44, 0.13, GREY_WOOL * 1.3, 3, per=(5, 5), seed=3)
    p = got[b.name, "pillow"] - (0.25, b.top + 0.07, b.wide / 2)
    lay(k, "ticking", f.on(1.08, b.high + 0.185, b.wide / 2 + 0.02, turn=14), p * (0.95, 1, 0.9), vec(0.50, 0.45, 0.35), per=(5, 6), both=False, around=True, folds=0.7)


@made_of(SAWN)
def by_the_door(r, got):
    """Where one leaves what is wet: pegs with cloaks, and the boots in a row, each pair as its owner left it."""
    k, w = r.k, r.w["front"]
    f = w.f
    spots = rail(k, f, (w.at(0.78), w.at(3.72)), 1.66, 8)
    garment(k, "felt", f, spots[0], 1.66, got["cloak", "a"], vec(0.215, 0.140, 0.085), z=0.0)
    hat(k, f.on(spots[3], 1.645, 0.072, pitch=80, roll=8), vec(0.105, 0.078, 0.060), 0.088, 0.150, 0.06, 0.006, 3, 0.02)
    for s in (-1, 1):
        hose(k, f.on(spots[4] + s * 0.026, 1.672, 0.060 + 0.018 * s, turn=s * 20, roll=s * 2), RUSTY * (1.15 - 0.08 * s), 23 + s, 0.78, flap=False)
    sack(k, f, spots[5], 1.66, vec(0.33, 0.255, 0.155), 41)
    garment(k, "felt", f, spots[7], 1.66, got["cloak", "e"], GREY_WOOL * 1.15, z=0.0)
    # The board for the boots lies on three ends of a beam.
    x0, x1, z = w.at(1.15), w.at(3.78), 0.19
    timber(k, f.at(x0, 0.085, z + 0.014), f.at(x1, 0.085, z + 0.014), 0.305, 0.034, vec(0.52, 0.40, 0.29), seg=0.45, bow=0.006, rough=0.004, edge=0.010, ends=True)
    for x in (x0 + 0.22, (x0 + x1) / 2 + 0.1, x1 - 0.25):
        k.beam(f.at(x, 0.030, 0.06), f.at(x, 0.030, 0.34), 0.08, 0.076, WORN * 0.55, chip=0.010, ends=True)
    k.solid(f, (x0, x1), (0.05, 0.36), (0, 0.42))
    top = 0.103
    brown, black, tan, red = vec(0.300, 0.180, 0.105), vec(0.165, 0.135, 0.112), vec(0.400, 0.270, 0.165), vec(0.330, 0.150, 0.095)
    for x, high, size, c, slump, turn, lean, cuff, seed in (
        (0.16, 0.20, 1.02, brown, 1.0, 16, 0.3, None, 1), (0.50, 0.29, 1.06, black, 1.5, 9, -0.30, None, 13), 
        (1.36, 0.13, 0.84, red, 0.4, 31, 0.0, None, 22), (1.92, 0.19, 1.0, tan * 0.8, 1.1, -13, 0.4, None, 31)):
        for s in (-1, 1):
            g = f.on(x0 + x + s * 0.064 * size, top, z - 0.020 + k.r.uniform(-0.030, 0.022), turn=turn + s * 4 + k.r.uniform(-13, 13))
            boot(k, g, high * size, size, c * k.r.uniform(0.85, 1.08), slump * k.r.uniform(0.5, 1.5), lean * k.r.uniform(0.6, 1.3) + 0.15 * s, s, cuff, 1.0, seed + (s > 0), n=16)
    # The tall ones of whoever came last are where they came off: one stands, and the other leans on it.
    boot(k, f.on(x0 + 2.62, 0, 0.50, turn=38), 0.36, 1.05, brown * 0.9, 0.9, 0.4, -1, tan * 0.8, 1.0, 44, n=12)
    boot(k, f.on(x0 + 2.22, 0.062, 0.74, turn=-25, roll=88), 0.36, 1.05, brown * 0.85, 0.25, 0.2, 1, tan * 0.8, 1.0, 46, n=12)
    # Somebody has wooden ones.
    for s in (-1, 1):
        clog(k, f.on(x0 + 0.84 + s * 0.066, top, z + 0.01 * s, turn=7 - 6 * s), s, vec(0.31, 0.225, 0.145), 5 + s)
    # In the corner behind them the tub that serves for all at night, with its lid, and the broom.
    g = HOUSE.on(0.80, 0, 17.74)
    round_(k, k.oak, g, [(0.155, 0), (0.17, 0.02), (0.185, 0.20), (0.18, 0.38), (0.165, 0.38), (0.16, 0.30)], 16, 0.01, tones=[0.6, 0.8, 1, 1, 0.8, 0.6])
    for y in (0.07, 0.31):
        k.tint(k.m_rust, vec(0.06, 0.055, 0.05), 0.1)
        k.lathe(k.m_rust, g, [(0.187 - 0.1 * (y < 0.1) * 0.1, y - 0.014), (0.189, y + 0.014)], 20)
    k.tint(k.oak, WORN * 1.1, 0.05)
    round_(k, k.oak, g.on(0.008, 0.385, 0.004, roll=2), [(0.198, 0), (0.198, 0.022), (0, 0.024)], 16, board=True)
    k.beam(g.at(-0.07, 0.425, 0.0), g.at(0.07, 0.43, 0.0), 0.03, 0.035, WORN * 0.8, chip=0.006)
    k.drum(g, 0.20, (0, 0.42))
    broom(k, HOUSE.at(0.62, 0.0, 18.18), HOUSE.at(0.53, 1.36, 18.30), 3)
    # Somebody always burns a light here, so that whoever comes up late finds the door and the tub.
    horn(r, f, w.at(6.0), 1.97, 110_000)


def horn(r, w, x, y, lumens):
    """A lantern of wood and tin, with leaves of horn in the place of glass: one sees the light in them, and not the flame."""
    k = r.always
    k.beam(w.at(x, y, 0.0), w.at(x, y + 0.012, 0.25), 0.035, 0.040, WORN * 0.7, chip=0.004, ends=True)
    k.beam(w.at(x, y - 0.20, 0.0), w.at(x, y - 0.015, 0.17), 0.026, 0.028, WORN * 0.6, chip=0.003)
    f = w.on(x, y - 0.40, 0.20, turn=17, roll=1.5)
    s, high = 0.056, 0.185
    tin = vec(0.085, 0.078, 0.070)
    for y0, y1, e in ((0.0, 0.016, 0.068), (high + 0.016, high + 0.030, 0.066)):
        plank(k, f, (-e, e), (y0, y1), (-e, e), WORN * 0.55, 0.004)
    for a in (-1, 1):
        for b in (-1, 1):
            k.beam(f.at(a * s, 0.01, b * s), f.at(a * s, high + 0.02, b * s), 0.013, 0.013, WORN * 0.55, up=f.x, chip=0.002)
    for j, (ax, az) in enumerate(((f.z, f.x), (-f.z, f.x), (f.x, f.z), (-f.x, f.z))):
        # Two of its sides are boards, and two have a leaf of horn: thin, clouded, patched together of two, and smoked at the top.
        o = f.at(0, 0, 0) + ax * s
        if j in (1, 2):
            k.beam(o + f.y * 0.012, o + f.y * (high + 0.018), 2 * s, 0.010, WORN * 0.60, up=ax, chip=0.002)
            continue
        for x0, x1, c_ in ((-1.0, 1.0, 1.0),):
            for y0, y1, c0, c1 in ((0.016, 0.070, 0.070, 0.135), (0.070, 0.130, 0.135, 0.075), (0.130, high + 0.016, 0.075, 0.018)):
                k.tint(k.glow, vec(1, 1, 1), 0.0)
                k.glow.face([o + az * s * x0 + f.y * y0, o + az * s * x1 + f.y * y0, o + az * s * x1 + f.y * y1, o + az * s * x0 + f.y * y1], ax, [(0, 0)] * 4, tones=[c0 * c_ * (1 - 0.35 * (x0 < -0.5)), c0 * c_ * (1 - 0.35 * (x1 > 0.5)), c1 * c_ * (1 - 0.35 * (x1 > 0.5)), c1 * c_ * (1 - 0.35 * (x0 < -0.5))])
        for y_ in (0.024, high + 0.004):
            k.beam(o - az * s + f.y * y_, o + az * s + f.y * y_, 0.022, 0.012, WORN * 0.55, up=ax, chip=0.002)
    k.tint(k.m_rust, tin, 0.05)
    round_(k, k.m_rust, f, [(0.064, high + 0.030), (0.030, high + 0.075), (0.012, high + 0.090), (0, high + 0.092)], 10)
    old = None
    for a in np.linspace(0, 2 * pi, 9):
        p = f.at(0.028 * sin(a), high + 0.118 - 0.028 * cos(a), 0.0)
        if old is not None:
            k.pole(old, p, 0.0035, tin, k.m_rust, 4, 1.0, ends=False, spread=0)
        old = p
    k.pole(f.at(0, high + 0.140, 0), w.at(x, y - 0.01, 0.20), 0.004, ROPE * 0.6, k.m_rope, 4, 1.0, ends=False)
    k.light(f.at(0, 0.09, 0), 0.05, lumens, True)


def pool(k, f, r, y, colour=vec(0.10, 0.105, 0.098), seed=1):
    """Still water: on one side it gives back the light wall behind it, and on the other one sees down to the bottom."""
    n = 14
    for a, b in ((1.0, 0.60), (0.60, 0.0)):
        for j in range(n):
            t0, t1 = 2 * pi * j / n, 2 * pi * (j + 1) / n
            c = [(a, t0), (a, t1), (b, t1), (b, t0)] if b else [(a, t0), (a, t1), (0, 0)]
            k.tint(k.clay, colour, 0)
            pale = lambda q, t: 1.25 + 1.1 * np.clip(q * cos(t + seed) * 1.3, -0.35, 1) + 0.2 * sin(q * 9 + seed)
            k.clay.face([f.at(r * q * cos(t), y, r * q * sin(t)) for q, t in c], f.y, [(0, 0)] * len(c), tones=[pale(q, t) for q, t in c])
    # The light of a window lies in it, and the edge of that is soft.
    a, n = seed * 2.1, 8
    mid = vec(0.30 * cos(a), 0.30 * sin(a))
    at = lambda e, j: mid + vec(0.34 * cos(a), 0.34 * sin(a)) * e * cos(2 * pi * j / n) + vec(-0.56 * sin(a), 0.56 * cos(a)) * e * sin(2 * pi * j / n)
    of = lambda q: float(pale(np.hypot(*q), atan2(q[1], q[0])))
    k.tint(k.clay, colour, 0)
    for j in range(n):
        for (p0, p1), light in ((((0.42, 1.0), (0.42, 1.0)), (2.9, 0)), (((0.0, 0.42), (0.0, 0.42)), (3.5, 2.9))):
            c = [at(p0, j), at(p1, j), at(p1, j + 1), at(p0, j + 1)] if p0 else [at(p1, j), at(p1, j + 1), at(0, 0)]
            e = [light[0], light[1], light[1], light[0]] if p0 else [light[1], light[1], light[0]]
            k.clay.face([f.at(r * x, y + 0.0008, r * z) for x, z in c], f.y, [(0, 0)] * len(c), tones=[of(q) + t for q, t in zip(c, e)])


@made_of(ASH)
def washing(r, got):
    """A shelf for basins as long as three people are wide, towels over a rail, and what it drips on."""
    k, w = r.k, r.w["front"]
    f = w.f
    x0, x1, y, deep = w.at(6.30), w.at(8.72), 0.80, 0.43
    for j in range(2):
        timber(k, f.at(x0, y - 0.021, deep * (j + 0.5) / 2 + 0.03), f.at(x1, y - 0.021, deep * (j + 0.5) / 2 + 0.03), deep / 2 - 0.004, 0.042, vec(0.60, 0.49, 0.38) * (1 - 0.12 * j), seg=0.35, bow=0.004, rough=0.004, edge=0.012, ends=True)
    for x in (x0 + 0.12, (x0 + x1) / 2 - 0.08, x1 - 0.14):
        k.beam(f.at(x, -0.01, deep - 0.02), f.at(x + 0.01, y - 0.04, deep - 0.05), 0.065, 0.065, WORN * 0.6, up=f.x, chip=0.008)
        k.beam(f.at(x, y - 0.075, 0.02), f.at(x, y - 0.075, deep - 0.02), 0.05, 0.06, WORN * 0.55, chip=0.006)
    k.solid(f, (x0, x1), (0, deep + 0.05), (0, y + 0.05))
    water = vec(0.175, 0.170, 0.145)
    grey, red, green = vec(0.34, 0.31, 0.26), vec(0.24, 0.105, 0.055), vec(0.11, 0.13, 0.062)
    pot(k, f.on(x0 + 0.36, y, 0.26), "basin", grey, 1.0, water)
    pot(k, f.on(x0 + 0.98, y, 0.24), "basin", red, 0.92)
    # One of them is of wood, turned, and one stands on its edge against the wall to dry.
    k.tint(k.oak, WORN * 1.1, 0.03)
    round_(k, k.oak, f.on(x0 + 1.58, y, 0.27), [(0.10, 0), (0.165, 0.05), (0.19, 0.095), (0.176, 0.095), (0.15, 0.05), (0.09, 0.02), (0, 0.018)], 20, 0.015, tones=[0.7, 0.9, 1, 1, 0.8, 0.7, 0.7], board=True)
    pool(k, f.on(x0 + 1.58, y, 0.27), 0.158, 0.064, seed=2)
    pot(k, f.on(x0 + 2.14, y + 0.198, 0.072, pitch=77), "basin", green, 0.95)
    pot(k, f.on(x0 + 0.66, y, 0.13, turn=40), "ewer", grey * 0.9, 1.0)
    pot(k, f.on(x0 + 1.28, y, 0.12, turn=130), "ewer", red * 1.05, 0.88)
    pot(k, f.on(x0 + 1.92, y, 0.33, turn=-50), "jug", vec(0.16, 0.085, 0.045), 0.9)
    for _ in range(11):
        x, z, s = x0 + k.r.uniform(0.1, 1.9), k.r.uniform(0.32, 0.43), k.r.uniform(0.008, 0.034)
        k.tint(k.clay, vec(0.135, 0.115, 0.095), 0.1)
        k.clay.face([f.at(x + s * 1.4 * cos(a) * (1 + 0.2 * sin(3 * a)), y + 0.0035, min(z + s * sin(a), 0.425)) for a in np.arange(9) * 2 * pi / 9], f.y, [(0, 0)] * 9, tones=[1.6 if 1 < j < 5 else 0.9 for j in range(9)])
    # Soap, in a shell of wood, a comb of horn, and a rag.
    k.tint(k.oak, WORN * 0.9, 0.05)
    k.lathe(k.oak, f.on(x0 + 0.68, y, 0.36), [(0.03, 0), (0.055, 0.014), (0.050, 0.014), (0, 0.006)], 12)
    lump(k, "felt", f.on(x0 + 0.68, y + 0.006, 0.36), [(0.002, 0), (0.030, 0.004), (0.034, 0.014), (0.026, 0.026), (0.002, 0.029)], vec(0.52, 0.45, 0.30), 10, 0.10, 4, squash=(1.2, 0.8))
    c = f.on(x0 + 1.25, y + 0.003, 0.37, turn=24)
    k.plain(k.clay, c, (-0.055, 0.055), (0, 0.004), (-0.008, 0.006), vec(0.26, 0.19, 0.10))
    for j in range(17):
        a = -0.052 + 0.104 * j / 16
        k.plain(k.clay, c, (a - 0.0016, a + 0.0016), (0.0005, 0.0035), (0.006, 0.030), vec(0.28, 0.21, 0.11), skip="db")
    # The towels.
    yy, zz = 1.40, 0.10
    ends_ = [0.05]
    for j, x in enumerate((0.48, 1.13, 1.64)):
        half = got["towel", j][:, got["towel", j].shape[1] // 2, 0]
        ends_ += [x + half.min() + 0.03, x + half.max() - 0.03]
    ends_ += [x1 - 0.10 - x0]
    for a, b in zip(ends_[::2], ends_[1::2]):
        k.pole(f.at(x0 + a, yy + 0.004 * a, zz), f.at(x0 + b, yy + 0.004 * b, zz), 0.011, WORN * 0.9, n=8, thin=0.98)
    for x in (x0 + 0.12, x0 + 0.86, x1 - 0.2):
        k.beam(f.at(x, yy - 0.02, 0.0), f.at(x, yy - 0.02, zz + 0.03), 0.03, 0.045, WORN * 0.6, chip=0.005)
    for j, (x, c, name) in enumerate(((0.48, WHITE * 1.02, "linen"), (1.13, vec(0.40, 0.33, 0.235), "hemp"), (1.64, vec(0.36, 0.37, 0.36), "linen"))):
        p = limp(got["towel", j], j * 2, 0.35) + (0, 0.013, 0)
        ends = np.minimum(np.arange(p.shape[1]), p.shape[1] - 1 - np.arange(p.shape[1]))
        lay(k, name, f.on(x0 + x, yy, zz), p, lambda i, q, e=ends, c=c, j=j: [BROWN * 1.5, GREIGE, FADED * 1.2][j] if e[q] == (3, 99, 2)[j] else c, per=(6, 6), both=True, thick=0.003, folds=0.7, flat=0.0045, tone=1 - 0.2 * np.clip((-p[:, :, 1] - 0.3) / 0.3, 0, 1))
    pail(k, f.on(x0 + 0.52, 0, 0.27, turn=30), 0.145, 0.27, WORN * 0.95, full=water)
    pail(k, f.on(x0 + 1.02, 0, 0.30, turn=-50), 0.135, 0.25, WORN * 0.75)
    g = f.on(x0 + 1.72, 0, 0.27)
    k.tint(k.oak, WORN * 0.7, 0.05)
    round_(k, k.oak, g, [(0.20, 0), (0.225, 0.20), (0.208, 0.20), (0.19, 0.05)], 20, 0.01, tones=[0.7, 1, 0.9, 0.5])
    for y_ in (0.05, 0.15):
        k.tint(k.m_rust, vec(0.06, 0.055, 0.05), 0.1)
        k.lathe(k.m_rust, g, [(0.2035 + 0.125 * (y_ - 0.014), y_ - 0.014), (0.2045 + 0.125 * (y_ + 0.014), y_ + 0.014)], 20)
    pool(k, g, 0.20, 0.13, vec(0.13, 0.125, 0.105), 4)
    candle(r, f.on(x1 - 0.14, y, 0.17), 150_000, 0.10, 0.0125)
    worktop(k, f, (x0 + 0.01, x1 - 0.01), (0.045, 0.03 + deep / 2, 0.015 + deep), y + 0.0050, [vec(0.60, 0.49, 0.38) * c for c in (1.0, 0.88)], 9, 0.06, 0.20)


@made_of(PINE)
def by_the_beds(r, beds, got):
    """Chests, stools, and what those who sleep here have about them."""
    k, W = r.k, r.w
    lime, dark, red = on_oak(vec(0.36, 0.33, 0.26)), vec(0.42, 0.31, 0.21), on_oak(vec(0.155, 0.072, 0.050))
    # Between the two beds by the door: a chest, and a cloak over it on a peg.
    coffer(k, place(0.50, 0, 20.24, 90), 0.72, 0.42, 0.40, dark)
    candlestick(k, place(0.72, 0.398, 19.72))
    peg(k, W["west"].f.on(0, 0, 0.03), W["west"].at(19.95), 1.60)
    garment(k, "blanket", W["west"].f, W["west"].at(19.95), 1.60, got["cloak", "b"], DUN * 0.85, z=0.02)
    # A table at the window, where there is light to sew by.
    f = place(0.575, -0.055, 22.96, 90)
    for j in range(2):
        plank(k, f, (0, 0.94), (0.655, 0.69), (0.28 * j + 0.002, 0.28 * (j + 1) - 0.002), vec(0.70, 0.52, 0.36) * k.r.uniform(0.9, 1.05), 0.007, seg=0.4)
    for x in (0.06, 0.88):
        for z in (0.06, 0.50):
            k.beam(f.at(x, 0, z), f.at(x, 0.66, z), 0.05, 0.05, WORN * 0.65, up=f.x, chip=0.006)
        k.beam(f.at(x, 0.60, 0.06), f.at(x, 0.60, 0.50), 0.03, 0.07, WORN * 0.6, chip=0.004)
        k.beam(f.at(x, 0.14, 0.06), f.at(x, 0.14, 0.50), 0.03, 0.05, WORN * 0.55, chip=0.004)
    k.beam(f.at(0.06, 0.14, 0.28), f.at(0.88, 0.14, 0.28), 0.04, 0.05, WORN * 0.55, chip=0.004)
    k.solid(f, (0, 0.94), (0, 0.56), (0, 0.69))
    candle(r, f.on(0.76, 0.69, 0.16), 330_000, 0.07, 0.0135)
    drips(k, f.on(0.76, 0.69, 0.16), 9, 0.095, 5)
    pot(k, f.on(0.20, 0.69, 0.17, turn=200), "jug", vec(0.22, 0.10, 0.05), 1.05, vec(0.05, 0.03, 0.015))
    pot(k, f.on(0.38, 0.69, 0.36, turn=70), "mug", vec(0.30, 0.27, 0.21), 0.95, vec(0.055, 0.032, 0.016))
    worktop(k, f, (0.01, 0.93), (0.012, 0.28, 0.548), 0.6945, [vec(0.70, 0.52, 0.36)] * 2, 6, 0.034, 0.13, cast=(-0.35, 1.15))
    milk_stool(k, place(1.42, 0, 22.40), 0.43, 0.165, WORN * 1.05)
    r.spot("sit", 1.96, 22.44, -90, seat=(1.42, 22.40), high=0.43)
    # A chest with somebody's sleeve out of it.
    coffer(k, place(0.50, 0, 25.44, 90), 0.70, 0.45, 0.43, lime, lid=0.0, grips=True)
    lay(k, "linen", place(0.74, 0.445, 25.08, 90), softened(got["heap", "chest"], 2), vec(0.27, 0.215, 0.14), per=(6, 6), both=True, thick=0.004, folds=0.7)
    # To the east: a stool with a cup, a basket, and two more chests.
    f = place(8.56, 0, 20.62)
    milk_stool(k, f, 0.46, 0.15, WORN * 0.85)
    pot(k, f.on(0.02, 0.455, 0.02, turn=20), "cup", vec(0.26, 0.21, 0.14), 1.1, vec(0.06, 0.055, 0.05))
    coffer(k, place(8.88, 0, 24.02, -90), 0.72, 0.43, 0.42, red, straps=2)
    peg(k, W["east"].f.on(0, 0, 0.04), W["east"].at(24.36), 1.64)
    garment(k, "felt", W["east"].f, W["east"].at(24.36), 1.64, got["cloak", "f"], MOSS * 1.25, z=0.015)
    hat(k, W["east"].f.on(W["east"].at(23.98), 1.50, 0.045, pitch=84, roll=-10), vec(0.20, 0.15, 0.085), 0.090, 0.09, 0.085, 0.030, 5)
    coffer(k, place(8.88, 0, 25.82, -90), 0.70, 0.40, 0.36, dark * 1.2, straps=1)
    candle(r, place(8.66, 0.36, 26.38), 160_000, 0.09, 0.0125)
    # The curtains.
    f = HOUSE.on(8.84, 1.94, 22.47, turn=180)
    curtain_at(k, f, got["curtain", "east"], "sail", vec(0.47, 0.41, 0.30), (0.10, 0.22, 0.37, 0.46, 0.64, 0.80, 0.90, 1.10, 1.22, 1.46), 2.0, per=(8, 8), hang=((1.96, 0.35),))
    f = HOUSE.on(8.84, 1.90, 26.08, turn=180)
    curtain_at(k, f, got["curtain", "yard"], "sail", vec(0.36, 0.165, 0.110), (0.05, 0.10, 0.17, 0.22, 0.30, 0.36, 0.45, 0.50), 1.85, per=(8, 8), hang=((1.80, 0.40),))
    f = HOUSE.on(1.78, 1.97, 27.50, turn=90)
    curtain_at(k, f, got["curtain", "corner"], "sail", vec(0.215, 0.205, 0.150), (0.08, 0.20, 0.30, 0.52, 0.66, 0.90, 1.16, 1.28, 1.52), 2.10, per=(8, 8), hang=((2.05, 0.35),))
    f = HOUSE.on(0.52, 1.88, 23.46, turn=0)
    curtain_at(k, f, got["curtain", "west"], "sail", vec(0.185, 0.205, 0.220), (0.06, 0.13, 0.24, 0.31, 0.47, 0.55, 0.68, 0.76), 1.9, per=(8, 8), hang=((1.86, 0.42),))


def candlestick(k, f):
    """A spike of iron on three feet, with a stump that nobody has lit for long."""
    c = vec(0.07, 0.062, 0.056)
    for j in range(3):
        a = 2 * pi * j / 3
        k.pole(f.at(0.05 * cos(a), 0.004, 0.05 * sin(a)), f.at(0, 0.035, 0), 0.004, c, k.m_rust, 5, 1.0, ends=False)
    k.tint(k.m_rust, c, 0.05)
    k.lathe(k.m_rust, f, [(0.004, 0.03), (0.005, 0.10), (0.032, 0.105), (0.034, 0.112), (0.006, 0.108)], 12)
    k.candle(f.on(0, 0.108, 0), 0.014, 0.035, lit=False, base=vec(0.66, 0.56, 0.38), n=8)


def in_the_middle(r, got):
    k, W = r.k, r.w
    # The bench between the two posts, where one pulls one's boots off.
    f = HOUSE.on(SUMMER, 0, 22.42, turn=90)
    form(k, f, 2.3, 0.44, 0.28, vec(0.74, 0.56, 0.39))
    lay(k, "blanket", f.on(0.62, 0.445, 0), softened(got["heap", "bench"], 2), RUSTY * 0.9, per=(6, 6), both=True, thick=0.006, folds=0.8)
    for s in (-1, 1):
        boot(k, f.on(-0.55 + s * 0.08, 0, 0.30 + 0.05 * s, turn=s * 14 + 10), 0.14, 0.97, vec(0.17, 0.085, 0.045), 0.0, 0.0, s, None, 1.0, 71 + s, n=9)
    for v, x in ((21.7, 1), (23.1, -1)):
        r.spot("sit", SUMMER + 0.45 * x, v, 90 * x, seat=(SUMMER, v), high=0.44)
    # A light on each post, and a few pegs.
    for v, s, lumens in ((POSTS[0], 1, 190_000), (POSTS[1], -1, 120_000)):
        w = HOUSE.on(SUMMER - 0.10, 0, v, turn=-90)
        k.beam(w.at(0, 1.40, 0.0), w.at(0, 1.40, 0.16), 0.12, 0.024, WORN * 0.7, chip=0.004)
        k.beam(w.at(0, 1.28, 0.0), w.at(0, 1.385, 0.11), 0.03, 0.03, WORN * 0.55, up=w.z, chip=0.003)
        candle(r, w.on(0, 1.412, 0.095), lumens, 0.10, 0.0125)
    w = HOUSE.on(SUMMER + 0.10, 0, POSTS[0], turn=90)
    peg(k, w, 0.0, 1.62)
    hat(k, w.on(0.01, 1.62, 0.04, pitch=82, roll=5), vec(0.13, 0.045, 0.032), 0.085, 0.10, 0.045, 0.012, 9)
    w = HOUSE.on(SUMMER, 0, POSTS[1] + 0.10)
    peg(k, w, 0.0, 1.58)
    strap(k, w, [(-0.035, 1.05, 0.03), (-0.03, 1.45, 0.05), (-0.012, 1.60, 0.07), (0.012, 1.60, 0.07), (0.03, 1.42, 0.05), (0.045, 0.92, 0.03)], 0.030, vec(0.10, 0.055, 0.030), (0, 0.1, 1))
    k.plain(k.m_rust, w, (-0.058, -0.012), (1.02, 1.065), (0.030, 0.038), vec(0.16, 0.12, 0.065))
    # The rack with the bedding, between the windows to the yard.
    f = HOUSE.on(6.58, 0, 27.50, turn=180)
    levels = press(k, f, 1.50, 0.44, 1.62, (0.14, 0.60, 1.02, 1.42))
    g = np.random.default_rng(12)
    stacks = [
        (0.14, 0.38, [("blanket", GREY_WOOL * 1.2, 0.12), ("blanket", BROWN * 1.1, 0.13), ("felt", MOSS, 0.10)]), (0.14, 1.08, [("check", DUN, 0.13), ("blanket", FADED * 1.0, 0.12)]),
        (0.60, 0.33, [("linen", WHITE, 0.06), ("linen", CREAM, 0.055), ("linen", WHITE * 0.95, 0.06), ("linen", CREAM * 1.1, 0.05), ("linen", WHITE, 0.06)]), (0.60, 1.05, [("linen", CREAM, 0.06), ("hemp", GREIGE * 1.2, 0.07), ("linen", WHITE * 0.9, 0.055)]),
        (1.02, 0.42, [("hemp", GREIGE * 1.1, 0.07), ("linen", WHITE, 0.055)]),
    ]
    for y, x, them in stacks:
        for name, c, h in them:
            folded(k, name, f.on(x + g.uniform(-0.02, 0.05), y, 0.225 + g.uniform(-0.02, 0.025), turn=g.uniform(-7, 7)), g.uniform(0.38, 0.52), g.uniform(0.30, 0.41), h * g.uniform(0.8, 1.2), c, 2 if h < 0.08 else 3, per=(5, 5), seed=int(g.integers(999)))
            y += h * 0.97
    pot(k, f.on(1.12, 1.02, 0.20, turn=100), "crock", vec(0.20, 0.125, 0.07), 1.1)
    basket(k, f.on(0.42, 1.42, 0.22), 0.17, 0.17, vec(0.26, 0.175, 0.09), 1.1)
    for j in range(7):
        k.candle(f.on(0.98 + 0.035 * j, 1.434, 0.20 + 0.02 * (j % 2), pitch=88, turn=g.uniform(-6, 6)), 0.011, 0.22, lit=False, base=vec(0.62, 0.54, 0.38), n=7)
    # Under the window a low chest to sit on, with a fleece.
    f = place(4.93, 0, 27.50, 180)
    coffer(k, f, 1.24, 0.42, 0.44, vec(0.55, 0.42, 0.30), straps=3)
    lay(k, "blanket", f.on(0.56, 0.448, 0), softened(got["skin"], 2), striped(vec(0.30, 0.245, 0.165), (3, 5, RUSTY), (17, 19, RUSTY)), per=(8, 8), both=True, thick=0.014, folds=0.8, flat=0.006)
    r.spot("sit", 4.35, 26.70, 180, seat=(4.35, 27.25), high=0.46)
    # A line with washing, from a post to the wall.
    a, b = HOUSE.at(SUMMER - 0.10, 1.93, POSTS[1] + 0.02), HOUSE.at(0.60, 1.95, 25.16)
    n = 14
    line = [a + (b - a) * t - UP * 0.30 * 4 * t * (1 - t) for t in np.linspace(0, 1, n + 1)]
    for p, q in zip(line, line[1:]):
        k.pole(p, q, 0.0045, ROPE, k.m_rope, 5, 1.0, ends=False, spread=0.02)
    for t, j, name, c, turn in ((0.235, 0, "linen", WHITE * 1.16, 0), (0.495, 1, "linen", CREAM, 0), (0.742, 2, "linen", GREIGE * 1.30, 1)):
        p = a + (b - a) * t - UP * 0.30 * 4 * t * (1 - t)
        f = HOUSE.on()
        f.o = p - UP * 0.004
        d = unit((b - a) * vec(1, 0, 1)) * (-1 if turn else 1)
        f.x, f.z = d, np.cross(d, UP)
        q, arms = got["line", j] if isinstance(got["line", j], tuple) else (got["line", j], None)
        high = q[:, :, 1].max() + 0.003
        if arms is None:
            q = q + (0, high - q[:, :, 1].max(), 0)
        # It goes with the line, which hangs.
        far = np.linalg.norm(b - a)
        sag = lambda q: q + np.stack([0 * q[:, :, 0], ((b - a)[1] / far - 0.30 * 4 * (1 - 2 * t) / far) * (-1 if turn else 1) * q[:, :, 0] + 0.30 * 4 / far**2 * q[:, :, 0] ** 2, 0 * q[:, :, 0]], -1)
        q = sag(q)
        ends = np.minimum(np.arange(q.shape[1]), q.shape[1] - 1 - np.arange(q.shape[1]))
        lay(k, name, f, q, lambda i, j_, e=ends, c=c: c * (0.94 if e[j_] == 1 else 1), per=(8, 8), both=True, thick=0.004, flat=0.0165 if arms is None else 0.0150, folds=0.9, tone=creased(q) if arms is None else 1 - 0.10 * np.clip((-q[:, :, 1] - 0.5) / 0.4, 0, 1))
        for p in arms or ():
            p = sag(p)[::-1]
            lay(k, name, f, p, lambda i, j_, m=p.shape[1], c=c: c * (0.84 if j_ >= m - 2 else 1), per=(6, 6), both=False, around=True, folds=0.9, flat=0.0125)
    k.solid(HOUSE, (2.3, 5.4), (24.40, 24.90), (0.95, 1.9))
    # The roof lets in a drop here when it rains from the west.
    pail(k, HOUSE.on(5.28, 0, 20.72, turn=70), 0.15, 0.24, WORN * 0.85, full=vec(0.075, 0.075, 0.065))
    k.drum(HOUSE.on(5.28, 0, 20.72), 0.16, (0, 0.36))
    for (u, v), s in (((3.2, 19.55), 1), ((3.62, 19.6), 2)):
        herbs(k, HOUSE.at(u, r.high - 0.14, v), [vec(0.16, 0.17, 0.085), vec(0.21, 0.18, 0.075), vec(0.15, 0.16, 0.09)][s - 1], 0.34, s)


def drips(k, f, count=7, wide=0.05, seed=1, colour=vec(0.50, 0.44, 0.31)):
    """Tallow that has run down and gone hard about a candle. The frame stands where the candle does."""
    g = np.random.default_rng(seed)
    for _ in range(count):
        a, o, r_ = g.uniform(0, 2 * pi), g.uniform(0.35, 1.0) * wide, g.uniform(0.0025, 0.0075)
        c = f.at(o * cos(a), 0.0026, o * sin(a))
        k.tint(k.clay, colour * g.uniform(0.85, 1.1), 0)
        ring = [c + (f.x * cos(e) + f.z * sin(e)) * r_ * g.uniform(0.8, 1.2) for e in np.arange(6) * pi / 3]
        k.clay.face(ring[::-1], f.y, [(0, 0)] * 6)


@made_of(ASH)
def spoon(k, f, long=0.17, base=WORN * 0.9):
    """Of wood. It lies along X."""
    k.pole(f.at(0.026, 0.019, 0), f.at(long, 0.012, 0), 0.0055, base, n=6, thin=0.85)
    k.tint(k.oak, base, 0.05)
    a = 2 * pi * np.arange(9) / 8
    for p, q in zip(a, a[1:]):
        k.oak.face([f.at(0, 0.010, 0), f.at(0.032 * cos(p), 0.021, 0.022 * sin(p)), f.at(0.032 * cos(q), 0.021, 0.022 * sin(q))], f.y, [(0, 0), (0.02, 0), (0.02, 0.02)], tones=[0.55, 1, 1])
        k.oak.face([f.at(0.016 * cos(p), 0.003, 0.010 * sin(p)), f.at(0.016 * cos(q), 0.003, 0.010 * sin(q)), f.at(0.033 * cos(q), 0.021, 0.023 * sin(q)), f.at(0.033 * cos(p), 0.021, 0.023 * sin(p))], f.way(cos(p), -0.3, sin(p)), [(0, 0), (0.02, 0), (0.02, 0.02), (0, 0.02)])


@made_of(ASH)
def dish(k, f, r=0.085, high=0.05, base=WORN, full=None):
    """A bowl turned out of a lump of ash, a little oval since."""
    k.tint(k.oak, np.asarray(base), 0.06)
    round_(k, k.oak, f, [(r * 0.5, 0), (r * 0.82, high * 0.4), (r, high), (r * 0.93, high), (r * 0.72, high * 0.45), (0, high * 0.2)], 14, 0.022, seed=k.r.uniform(0, 6), tones=[0.6, 0.9, 1.05, 1.05, 0.75, 0.65], board=True)
    if full is not None:
        k.tint(k.clay, full, 0.02)
        # It has a skin, a darker edge where it has dried to the wood, and the place that the spoon came out of.
        qs, n = (1.0, 0.90, 0.62, 0.30), 14
        rise = lambda q, a: high * 0.68 + 0.007 * (1 - q * q) - 0.010 * exp_((q * cos(a) - 0.35) / 0.24, (q * sin(a) - 0.15) / 0.42) + 0.0015 * sin(3 * a + 4 * q)
        ring = [[f.at(r * q * cos(a) * 0.88, rise(q, a), r * q * sin(a) * 0.88) for a in np.arange(n) * 2 * pi / n] for q in qs]
        hue = lambda e, j: (0.62, 0.92, 1.0, 1.04)[e] * (1 - 0.20 * exp_((qs[e] * cos(2 * pi * j / n) - 0.25) / 0.2, (qs[e] * sin(2 * pi * j / n) - 0.12) / 0.36))
        for e, (one, two) in enumerate(zip(ring, ring[1:])):
            for j in range(n):
                i = (j + 1) % n
                k.clay.face([one[j], one[i], two[i], two[j]], f.y, [(0, 0)] * 4, tones=[hue(e, j), hue(e, i), hue(e + 1, i), hue(e + 1, j)])
        k.clay.face(ring[-1], f.y, [(0, 0)] * n, tones=[hue(3, j) for j in range(n)])


@made_of(SAWN)
def at_table(r, got):
    """One long table on trestles, where they eat their porridge in the morning and mend what they tore the night before."""
    k = r.k
    f = place(3.20, 0, 22.55, 90)  # X goes to the door, and Z from the west to the east.
    long, wide, high = 1.95, 0.70, 0.72
    top = [0.0, 0.25, 0.47, 0.70]
    for j, (a, b) in enumerate(zip(top, top[1:])):
        timber(k, f.at(-0.03 + 0.05 * (j == 1), high - 0.019, (a + b) / 2), f.at(long + 0.04 * (j == 2), high - 0.019 + 0.002 * (j - 1), (a + b) / 2), b - a - 0.006, 0.038, vec(0.78, 0.62, 0.45) * (0.92, 1.05, 0.97)[j], seg=0.4, bow=0.003, rough=0.003, edge=0.008, ends=True)
    for x in (0.30, long - 0.34):
        k.beam(f.at(x, high - 0.07, 0.06), f.at(x, high - 0.07, wide - 0.06), 0.075, 0.06, WORN * 0.7, chip=0.006, ends=True)
        for z, s in ((0.14, -1), (wide - 0.14, 1)):
            for d in (-1, 1):
                k.beam(f.at(x + d * 0.17, 0, z + s * 0.10), f.at(x + d * 0.02, high - 0.08, z), 0.040, 0.046, WORN * 0.6, up=f.x, chip=0.005, ends=True)
        k.beam(f.at(x - 0.11, 0.27, 0.11), f.at(x + 0.11, 0.27, wide - 0.11), 0.022, 0.05, WORN * 0.5, chip=0.004)
    k.solid(f, (0, long), (0, wide), (0, high))
    y = high
    # The pot with what is left of the porridge, and a pile of bowls.
    g = f.on(1.20, y, 0.33, turn=25)
    pot(k, g, "crock", vec(0.115, 0.075, 0.048), 1.15, vec(0.36, 0.29, 0.18))
    k.pole(g.at(-0.02, 0.17, 0.01), g.at(0.10, 0.40, 0.05), 0.008, WORN, n=6)
    for j in range(3):
        dish(k, f.on(1.50 + 0.004 * j, y + 0.0235 * j, 0.20 - 0.003 * j, turn=40 * j, roll=0.8 * j), 0.090, 0.05, WORN * (0.9 + 0.1 * j))
    dish(k, f.on(0.92, y, 0.56, turn=10), 0.088, 0.05, WORN * 1.1, vec(0.34, 0.27, 0.165))
    spoon(k, f.on(0.77, y, 0.50, turn=-28), 0.17)
    spoon(k, f.on(1.62, y, 0.44, turn=65), 0.16, WORN * 0.7)
    # A loaf on its board, cut from one end, with the crumbs.
    g = f.on(0.56, y, 0.24, turn=12)
    plank(k, g, (-0.20, 0.17), (0, 0.018), (-0.11, 0.11), WORN * 1.1, 0.006)
    ring = [(-0.115, 0.004, 0.55), (-0.11, 0.05, 0.92), (-0.05, 0.085, 1.0), (0.01, 0.092, 1.02), (0.05, 0.088, 1.0), (0.052, 0.0, 1.0)]
    n, m = 9, 11
    X = np.linspace(-0.13, 0.055, n)
    w = 0.078 * np.sqrt(np.clip(1 - ((X - 0.03) / 0.163) ** 2, 0.02, 1))
    a = np.linspace(0, pi, m)
    p = np.stack([np.repeat(X[:, None], m, 1), 0.018 + 1.05 * w[:, None] * np.sin(a) ** 0.8, w[:, None] * 1.1 * np.cos(a)], -1)
    p += 0.004 * noise(p.reshape(-1, 3) * 20, 3).reshape(n, m)[..., None]
    lay(k, "fleece", g, p[:, ::-1], vec(0.30, 0.165, 0.075), per=(8, 10), both=False, folds=0.9, flat=0)
    k.tint(k.m_fleece, vec(0.50, 0.40, 0.25), 0.02)
    k.m_fleece.face([g.at(*q) for q in p[-1]], g.x, [(q[2], q[1]) for q in p[-1]])
    for _ in range(16):
        c = g.at(0.06 + abs(k.r.normal(0, 0.05)), 0.021 if k.r.random() < 0.6 else 0.003, k.r.uniform(-0.10, 0.12))
        k.straw.brush = vec(0.44, 0.34, 0.20) * k.r.uniform(0.7, 1.1)
        d = k.r.uniform(0.002, 0.005)
        k.straw.face([c + (d, 0, 0), c + (0, 0, d), c - (d, 0, 0), c - (0, 0, d)], UP, [(0, 0)] * 4)
    k.beam(g.at(0.02, 0.026, 0.135), g.at(0.13, 0.026, 0.145), 0.020, 0.016, vec(0.20, 0.13, 0.08), chip=0.003, ends=True)
    k.plain(k.m_rust, g.on(0.02, 0.026, 0.135, turn=-5), (-0.155, 0.0), (-0.001, 0.001), (-0.012, 0.010), vec(0.20, 0.19, 0.18))
    # What they drank, a candle, and a stocking that is being darned.
    pot(k, f.on(0.24, y, 0.50, turn=60), "jug", vec(0.13, 0.15, 0.07), 1.1, vec(0.05, 0.03, 0.015))
    pot(k, f.on(1.78, y, 0.55, turn=200), "mug", vec(0.28, 0.255, 0.20), 0.95)
    pot(k, f.on(0.33, y + 0.040, 0.30 - 0.04, turn=100, roll=90), "mug", vec(0.20, 0.105, 0.055), 0.9)
    pot(k, f.on(1.05, y, 0.14, turn=300), "cup", vec(0.24, 0.20, 0.13), 1.15, vec(0.06, 0.03, 0.015))
    candle(r, f.on(0.84, y, 0.30), 270_000, 0.06, 0.014)
    drips(k, f.on(0.84, y, 0.30), 11, 0.085, 3)
    for a, t in ((24, 3), (47, -4)):
        k.pole(f.on(1.40, y + 0.030, 0.55, turn=a, roll=t).at(-0.10, 0, 0), f.on(1.40, y + 0.030, 0.55, turn=a, roll=t).at(0.11, 0, 0), 0.0028, vec(0.60, 0.48, 0.33), n=5)
    lump(k, "fleece", f.on(1.40, y, 0.55), [(0.004, 0.0), (0.024, 0.006), (0.034, 0.030), (0.024, 0.054), (0.004, 0.060)], vec(0.24, 0.20, 0.145), 10, 0.05, 3, per=(5, 3))
    worktop(k, f, (0.0, long), (0.012, 0.25, 0.47, wide - 0.012), high + 0.0050, [vec(0.78, 0.62, 0.45) * c for c in (0.92, 1.05, 0.97)], 4)
    # What they sit on.
    for j, (u, v, base, s) in enumerate(((2.86, 21.95, 0.95, 1), (4.28, 21.30, 1.15, -1), (4.20, 22.20, 0.85, -1))):
        if True:
            milk_stool(k, place(u, 0, v, 40 * j), 0.45, 0.17, WORN * base)
            r.spot("sit", u - s * 0.42, v + 0.05, 90 * s, seat=(u, v), high=0.45)


def limp(q, seed=0, much=1.0):
    """What hangs wet over a rail: creases that run down it, and corners that are lower than the middle."""
    down, x = np.clip(-q[:, :, 1], 0, 1), q[:, :, 0]
    wide = np.abs(x).max()
    side = np.sign(np.arange(q.shape[1]) - q[:, :, 1].mean(0).argmax())[None] * np.ones_like(x)
    wave = np.sin(x * 19 + 3 * down + side + seed) + 0.6 * np.sin(x * 34 - 2.5 * down + 2 * side + seed)
    return q + np.stack([-0.20 * x * down, -0.07 * (x / wide) ** 2 * down - 0.05 * np.sin(x * 11 + seed) * down, much * (0.006 + 0.034 * down) * wave + side * 0.022 * np.clip(down * 5, 0, 1)], -1)


def horse(r, got):
    """A frame of laths to dry clothes on, in two halves that fold together. It stands where the sun comes in."""
    k = r.k
    halves = []
    # What hangs on which rail, and how far it reaches along it.
    wash = {key: limp(got["horse", key], len(key), 1.5 if key == "wet" else 0.9) + (0, 0.012, 0) for key in ("wet", "sheet", "cloth")}
    reach = lambda key, x: (x + wash[key][:, :, 0].min() + 0.02, x + wash[key][:, :, 0].max() - 0.02)
    under = {(14, 1.16): reach("wet", 0.44), (118, 1.16): reach("sheet", 0.40), (14, 0.68): reach("cloth", 0.30)}
    for turn, long in ((14, 0.86), (118, 0.80)):
        f = place(3.30, 0, 25.80, turn)
        for x in (0.0, long):
            timber(k, f.at(x, 0, 0), f.at(x, 1.24 - 0.02 * (x > 0), 0), 0.034, 0.030, WORN * 0.85, up=f.z, seg=0.45, bow=0.006, rough=0.002, edge=0.006, ends=True)
        for y in (0.20, 0.68, 1.16):
            # In pieces, with corners where the light comes to them: between the uprights and the cloth.
            at = [-0.03, 0.022, 0.060, long - 0.060, long - 0.022, long + 0.03]
            hid = under.get((turn, y))
            if hid:
                at = sorted({*(x for x in at if not hid[0] - 0.02 < x < hid[1] + 0.02), *np.clip(hid, 0.03, long - 0.03)})
            for x0, x1 in zip(at, at[1:]):
                # Thin and a little lower under the cloth, which is too coarse to go round it.
                slim = hid and x0 >= hid[0] - 0.001 and x1 <= hid[1] + 0.001
                low = 0.055 if slim else 0
                k.pole(f.at(x0, y - low + 0.008 * x0 / long, 0), f.at(x1, y - low + 0.008 * x1 / long, 0), 0.004 if slim else 0.013, WORN * 0.95, n=4 if slim else 7, thin=1.0, ends=x0 < 0 or x1 > long, spread=0)
        halves.append((f, long))
    k.tint(k.m_leather, vec(0.12, 0.07, 0.04), 0.1)
    for y in (0.40, 1.0):
        k.pole(place(3.30, 0, 25.80).at(0, y - 0.03, 0), place(3.30, 0, 25.80).at(0, y + 0.03, 0), 0.028, vec(0.12, 0.07, 0.04), k.m_leather, 8, 1.0)
    (f, a), (g, b) = halves
    ends = lambda p: np.minimum(np.arange(p.shape[1]), p.shape[1] - 1 - np.arange(p.shape[1]))
    for key, h, x, y, name, colour, trim in (("wet", f, 0.44, 1.163, "blanket", vec(0.190, 0.140, 0.095), vec(0.34, 0.285, 0.20)), ("sheet", g, 0.40, 1.163, "linen", CREAM * 1.1, WHITE), ("cloth", f, 0.30, 0.683, "check", DUN * 1.2, DUN * 1.2)):
        p = wash[key]
        lay(k, name, h.on(x, y, 0), p, lambda i, j, e=ends(p), c=colour, t=trim: t if e[j] in (1, 2) else c, per=(6, 6), both=True, thick=0.005, flat=0.0115, folds=0.8, tone=1 - 0.15 * np.clip((-p[:, :, 1] - 0.4) / 0.4, 0, 1))
    for h, long in halves:
        k.solid(h, (0, long), (-0.12, 0.12), (0, 1.25))


def pack(k, f):
    """What a pedlar carries on the back: a tall basket with straps, a rolled blanket on the top, and a pan on a string."""
    m = k.m_wicker
    k.tint(m, vec(0.27, 0.18, 0.09), 0.06)
    p = lambda r0, y: [(r0 * 1.15 * np.sign(cos(a)) * abs(cos(a)) ** 0.6, y, r0 * 0.78 * np.sign(sin(a)) * abs(sin(a)) ** 0.6) for a in 2 * pi * np.arange(16) / 16]
    rows = [(0.155, 0.0), (0.165, 0.10), (0.18, 0.28), (0.195, 0.46), (0.20, 0.50), (0.185, 0.50), (0.175, 0.40)]
    lay(k, "wicker", f, np.array([p(*q) for q in rows]).swapaxes(0, 1), vec(0.27, 0.18, 0.09), per=(4, 3), both=False, around=True, flat=0, tone=np.broadcast_to([0.7, 0.9, 1, 1, 1.05, 0.9, 0.35], (16, 7)))
    k.tint(k.m_hemp, vec(0.26, 0.20, 0.12), 0)
    q = np.array(p(0.178, 0.42))
    c = vec(0, 0.50, 0)
    for a, b in zip(q, np.roll(q, -1, 0)):
        k.m_hemp.face([f.at(*a), f.at(*b), f.at(*c)], f.y, [(a[0], a[2]), (b[0], b[2]), (0, 0)], tones=[0.6, 0.6, 1.05])
    rolled(k, "blanket", f.on(0, 0.485, 0.0, turn=3), 0.52, 0.085, vec(0.20, 0.075, 0.045), 2.3, per=(6, 6), seed=7)
    for s in (-1, 1):
        strap(k, f, [(s * 0.10, 0.47, 0.155), (s * 0.115, 0.36, 0.225), (s * 0.12, 0.20, 0.215), (s * 0.13, 0.06, 0.135)], 0.034, vec(0.13, 0.075, 0.040), (0, 0.1, 1))
    k.solid(f, (-0.22, 0.24), (-0.16, 0.20), (0, 0.62))


def left_behind(r, beds, got):
    """What those who sleep here have with them, and what hangs on the walls."""
    k, W = r.k, r.w
    by = {b.name: b.frame() for b in beds}
    pack(k, place(5.60, 0, 17.68, 4))
    # Two staves and a crutch, against the post where the hat hangs.
    k.pole(HOUSE.at(5.98, 0, 20.34), HOUSE.at(5.835, 1.52, 20.47), 0.014, vec(0.62, 0.46, 0.30), n=7, thin=0.85)
    k.pole(HOUSE.at(6.05, 0, 20.62), HOUSE.at(5.83, 1.28, 20.60), 0.015, vec(0.42, 0.30, 0.20), n=7, thin=0.9)
    k.pole(HOUSE.at(5.80, 1.285, 20.60), HOUSE.at(5.865, 1.288, 20.60), 0.016, vec(0.42, 0.30, 0.20), n=7)
    # A sack of fresh straw for the next one who is sick in a bed, with its mouth open.
    g = place(0.88, 0, 21.72, 20)
    lump(k, "hemp", g, [(0.02, 0.0), (0.20, 0.01), (0.25, 0.12), (0.245, 0.30), (0.215, 0.46), (0.178, 0.555), (0.182, 0.585), (0.202, 0.592), (0.218, 0.570), (0.220, 0.515)], vec(0.33, 0.255, 0.155), 19, 0.13, 12, per=(4, 4), squash=(1.08, 0.92), both=True, pleats=(7, 0.030, 0.25), lean=(0.07, 0.05))
    k.drum(g, 0.27, (0, 0.62))
    lump(k, "straw", g.on(0.055, 0.36, 0.035), [(0.19, 0.0), (0.175, 0.10), (0.12, 0.155), (0.05, 0.18), (0.004, 0.185)], vec(0.40, 0.31, 0.15), 14, 0.22, 8, per=(7, 4))
    for _ in range(52):
        a, o = k.r.uniform(0, 2 * pi), sqrt(k.r.random())
        d = unit(vec(k.r.normal() * 1.1, abs(k.r.normal()) * 0.45 + 0.08, k.r.normal() * 1.1))
        c = g.at(0.055 + 0.13 * o * cos(a), 0.55 + 0.05 * (1 - o), 0.04 + 0.12 * o * sin(a))
        k.pole(c, c + d * k.r.uniform(0.06, 0.17), 0.0022, vec(0.46, 0.36, 0.17) * k.r.uniform(0.6, 1.15), k.straw, 3, 0.8, ends=False)
    # A shelf over the chest with somebody's treasures, and a bunch of garlic.
    w = W["west"].f
    x = W["west"].at(25.10)
    plank(k, w, (x - 0.34, x + 0.34), (1.405, 1.43), (0.0, 0.17), WORN * 0.95, 0.006, seg=0.3)
    for s in (-1, 1):
        k.beam(w.at(x + s * 0.25, 1.27, 0.01), w.at(x + s * 0.25, 1.40, 0.13), 0.025, 0.025, WORN * 0.6, up=w.z, chip=0.003)
    pot(k, w.on(x - 0.20, 1.43, 0.085, turn=40), "jug", vec(0.30, 0.26, 0.19), 0.75)
    for j in range(3):
        k.tint(k.oak, vec(0.55, 0.38, 0.24) * (1 - 0.1 * j), 0.05)
        round_(k, k.oak, w.on(x + 0.0 + 0.078 * j, 1.43, 0.08 - 0.01 * j), [(0.026 - 0.004 * j, 0), (0.028 - 0.004 * j, 0.03), (0.014, 0.060 - 0.008 * j), (0.019 - 0.002 * j, 0.072 - 0.008 * j), (0.017 - 0.002 * j, 0.090 - 0.010 * j), (0, 0.100 - 0.010 * j)], 9)
    k.candle(w.on(x + 0.26, 1.43, 0.09), 0.016, 0.045, lit=False, base=vec(0.64, 0.54, 0.37), n=8)
    for side, v, y, long in (("east", 21.05, 1.72, 0.42), ("end", 1.72, 1.66, 0.36)):
        f = W[side].f
        x = W[side].at(v)
        peg(k, f, x, y)
        braid(k, f.on(x, y, 0.085), long, int(v * 10))
    # By the third bed a belt with a purse and a knife hangs on its peg, and by the second a bag.
    f = W["west"].f
    peg(k, f, W["west"].at(21.50), 1.52)
    garment(k, "blanket", f, W["west"].at(21.50), 1.52, got["cloak", "g"], GREY_WOOL * 1.2, lining=vec(0.14, 0.12, 0.10), z=0.03)
    f, x = W["east"].f, W["east"].at(22.72)
    peg(k, f, x, 1.50)
    strap(k, f, [(x - 0.05, 0.98, 0.045), (x - 0.045, 1.36, 0.06), (x - 0.014, 1.535, 0.08), (x + 0.014, 1.535, 0.08), (x + 0.045, 1.34, 0.06), (x + 0.06, 0.86, 0.045)], 0.030, vec(0.11, 0.06, 0.032), (0, 0.1, 1))
    k.plain(k.m_rust, f, (x - 0.072, x - 0.026), (0.945, 0.99), (0.045, 0.053), vec(0.18, 0.13, 0.065))
    k.beam(f.at(x - 0.052, 1.16, 0.075), f.at(x - 0.062, 1.335, 0.075), 0.030, 0.012, vec(0.075, 0.042, 0.025), up=f.z, chip=0.002, ends=True)
    k.pole(f.at(x - 0.062, 1.335, 0.075), f.at(x - 0.068, 1.43, 0.077), 0.011, vec(0.30, 0.19, 0.10), n=6, thin=0.8)
    lump(k, "leather", f.on(x + 0.062, 1.02, 0.085), [(0.003, 0.0), (0.045, 0.01), (0.058, 0.05), (0.045, 0.10), (0.022, 0.125), (0.034, 0.145)], vec(0.19, 0.115, 0.06), 12, 0.08, 5, squash=(1.0, 0.55))


def braid(k, f, long, seed=1):
    """Garlic, by its own leaves."""
    g = np.random.default_rng(seed)
    k.pole(f.at(0, 0.03, 0.0), f.at(0.01, -long * 0.4, 0.0), 0.012, vec(0.42, 0.35, 0.20), k.m_rope, 5, 1.0, ends=False)
    count = round(long / 0.045)
    for j in range(count):
        for s in (-1, 1):
            y = -0.10 - (long - 0.10) * (j + 0.25 * s) / count
            q = f.on(s * 0.026 + g.normal(0, 0.004), y, 0.010 + g.normal(0, 0.006), roll=s * 70 + g.uniform(-20, 20))
            k.tint(k.clay, vec(0.62, 0.55, 0.45) * g.uniform(0.85, 1.05), 0.03)
            k.lathe(k.clay, q, [(0.004, -0.018), (0.025, -0.006), (0.019, 0.014), (0.003, 0.040)], 6)


def hose(k, f, colour, seed=1, long=0.72, flap=True):
    """One leg of a pair, over the line by its top: flat, for nobody is in it, out of shape at the knee, and with a foot that hangs."""
    n, rows = 12, 20
    t = np.linspace(0, 1, rows)
    w = np.interp(t, (0, 0.25, 0.42, 0.56, 0.78, 0.84, 0.92, 0.98, 1), (0.088, 0.072, 0.056, 0.062, 0.036, 0.046, 0.040, 0.030, 0.006))
    deep_ = w * np.interp(t, (0, 0.05, 0.4, 0.8, 1), (0.08, 0.15, 0.28, 0.34, 0.40))
    # The middle of it: down to the heel, and from there out to the toe.
    out = np.interp(t, (0, 0.40, 0.55, 0.80, 0.86, 1), (0, 0.012, -0.008, 0.0, 0.03, 0.115)) + 0.007 * np.sin(t * 11 + seed)
    down = np.interp(t, (0, 0.80, 0.88, 1), (0, 0.84, 0.91, 1.0)) * long
    d = np.gradient(np.stack([out, -down], 1), axis=0)
    d /= np.linalg.norm(d, axis=1, keepdims=True)
    a = 2 * pi * np.arange(n) / n
    swing = 0.012 * np.sin(t * 5 + seed * 2)
    p = np.stack([out + w * np.cos(a)[:, None] * d[:, 1], -down - w * np.cos(a)[:, None] * d[:, 0], swing + deep_ * np.sin(a)[:, None]], -1)
    crease = noise((p * (9, 30, 9)).reshape(-1, 3), seed).reshape(n, rows)
    p[:, :, 2] += 0.010 * crease * np.clip(t * 4, 0, 1)
    p[:, :, 0] += 0.004 * crease
    lay(k, "blanket", f, p, colour, per=(6, 5), both=False, around=True, folds=1.1, flat=0.0045, tone=1 + 0.10 * crease)
    # The edge that is folded over the line.
    k.tint(k.m_blanket, np.asarray(colour) * 0.9, 0)
    for s in (-1, 1) if flap else ():
        k.m_blanket.face([f.at(-0.086, 0.005, s * 0.006), f.at(0.086, 0.005, s * 0.006), f.at(0.080, -0.055, s * 0.016), f.at(-0.080, -0.050, s * 0.016)], f.way(0, 0.3, s), [(0, 0), (0.17, 0), (0.17, 0.05), (0, 0.05)])



def beads(k, f, points, count, r, colour, every=10):
    """A string of beads: every tenth of them is larger."""
    p = np.array(points, float)
    d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    for j in range(count):
        t = d[-1] * j / count
        c = f.at(*(np.interp(t, d, p[:, a]) for a in range(3)))
        size = r * (1.55 if j % every == 0 else 1)
        k.tint(k.clay, np.asarray(colour) * (0.6 if j % every == 0 else 1), 0.15)
        x, y, z = f.x * size, f.y * size, f.z * size
        for a in (x, -x):
            for b, e in ((y, z), (z, -y), (-y, -z), (-z, y)):
                k.clay.face([c + a, c + b, c + e], a + b + e, [(0, 0)] * 3)


def web(k, c, u, v, size, seed=1):
    """Cobweb in a corner: `c` is that, and `u` and `v` go along the two walls of it."""
    g = np.random.default_rng(seed)
    for _ in range(11):
        a, b = size * g.uniform(0.15, 1), size * g.uniform(0.15, 1)
        p, q = c + u * a - UP * g.uniform(0, 0.10), c + v * b - UP * g.uniform(0, 0.10)
        m = (p + q) / 2 - UP * g.uniform(0.01, 0.06)
        for s, t in ((p, m), (m, q)):
            k.pole(s, t, 0.0011, vec(0.40, 0.38, 0.34) * g.uniform(0.7, 1.1), k.straw, 3, 1.0, ends=False, spread=0.05)


def straws(k, f, x, y, z, count, way, seed=1):
    """Straw that comes out of a seam between two places along a bed."""
    g = np.random.default_rng(seed)
    for _ in range(count):
        p = vec(g.uniform(*x), y + g.normal(0, 0.008), z)
        d = unit(vec(g.normal(0, 0.8), g.normal(-0.35, 0.35), way * g.uniform(0.4, 1.2)))
        q = p + d * g.uniform(0.03, 0.10)
        k.pole(f.at(*p), f.at(*q), 0.0019, vec(0.46, 0.36, 0.17) * g.uniform(0.6, 1.15), k.straw, 3, 0.8, ends=False)


def own_things(r, beds, got):
    """What makes nine beds nine people's: a shirt over the end of one, beads on the post of another, dice, a knife, a bundle tied for the road."""
    k, W = r.k, r.w
    by = {b.name: (b, b.frame()) for b in beds}
    b, f = by["west_1"]
    cloth = limp(softened(got["foot", "shirt"], 2), 5, 0.5)
    front = (np.arange(cloth.shape[1]) > cloth[:, :, 1].mean(0).argmax())[None] & (cloth[..., 1] < 0.03)
    cloth[..., 2] = np.where(front, np.maximum(cloth[..., 2], 0.034), cloth[..., 2])  # no fold of it goes into the board
    lay(k, "linen", f.on(b.long - 0.014, b.foot + 0.004, 0.44, turn=90), cloth, striped(GREIGE * 1.15, (2, 3, BROWN * 1.4), (4, 5, BROWN * 1.4)), per=(8, 8), both=True, thick=0.004, folds=0.9, flat=0.004)
    b, f = by["west_3"]
    y = b.posts[0] - 0.05
    beads(k, f.on(0.04, y, b.wide - 0.04), [(0.0, 0.0, 0.042), (0.036, -0.004, 0.02), (0.05, -0.09, 0.022), (0.052, -0.19, 0.03), (0.050, -0.235, 0.040), (0.048, -0.18, 0.050), (0.040, -0.08, 0.048), (0.0, 0.0, 0.046)], 42, 0.0062, vec(0.20, 0.10, 0.05))
    straws(k, f, (0.75, 1.25), b.high + 0.03, b.wide - 0.02, 16, 1, 3)
    b, f = by["east_4"]
    straws(k, f.on(0.40, b.high + 0.012, b.wide / 2, turn=90), (-0.30, 0.30), 0.16, 0.20, 18, 1, 5)
    b, f = by["west_2"]
    straws(k, f, (0.62, 0.95), b.high + 0.09, 0.015, 18, -1, 9)
    b, f = by["east_2"]
    straws(k, f, (0.10, 0.50), b.high + 0.04, 0.02, 12, -1, 7)
    # Three dice and the nutshells that they played for, on the bench.
    f = HOUSE.on(SUMMER, 0.442, 22.10, turn=90)
    for j, (x, z, a) in enumerate(((0, 0.03, 20), (0.055, -0.02, 50), (0.03, 0.075, 75))):
        g = f.on(x, 0, z, turn=a)
        k.plain(k.clay, g, (-0.0075, 0.0075), (0, 0.015), (-0.0075, 0.0075), vec(0.56, 0.50, 0.38))
        for px, pz in ((-0.003, -0.003), (0.003, 0.003), (0, 0))[:j + 1]:
            k.plain(k.clay, g, (px - 0.0013, px + 0.0013), (0.015, 0.0154), (pz - 0.0013, pz + 0.0013), vec(0.05, 0.04, 0.03))
    for j in range(7):
        k.tint(k.clay, vec(0.27, 0.17, 0.09), 0.15)
        k.lathe(k.clay, f.on(-0.10 + k.r.uniform(-0.04, 0.04), 0, 0.02 + k.r.uniform(-0.05, 0.05), turn=k.r.uniform(0, 180)), [(0.008, 0), (0.014, 0.007), (0.011, 0.014), (0, 0.017)], 6)
    # A bundle that somebody means to leave with before it is light.
    b, f = by["window"]
    g = f.on(b.long - 0.42, b.top + 0.045, b.wide * 0.34, turn=35)
    lump(k, "hemp", g, [(0.02, 0.0), (0.12, 0.01), (0.15, 0.06), (0.13, 0.12), (0.05, 0.165), (0.022, 0.178), (0.05, 0.205), (0.07, 0.235), (0.01, 0.222)], vec(0.36, 0.28, 0.18), 18, 0.12, 21, squash=(1.25, 0.95))
    k.pole(g.at(0, 0.168, 0), g.at(0, 0.186, 0), 0.029, ROPE * 0.8, k.m_rope, 9, 1.0)
    # Nobody has swept under the beams since the summer.
    for side, x, along, seed in (("west", W["west"].at(17.43), -1, 2), ("east", W["east"].at(27.52), -1, 4), ("end", W["end"].at(0.48), -1, 6)):
        f = W[side].f
        ends = x if x > 0.5 else 0.0
        k_ = -1 if x > W[side].long / 2 else 1
        web(k, f.at(ends, r.high - 0.03, 0.005), f.x * k_, f.z, 0.34, seed)


def under(r, beds, got):
    """What has been pushed under the beds and left on the floor."""
    k = r.k
    by = {b.name: b.frame() for b in beds}
    pot(k, by["west_2"].on(0.46, 0, 1.06, turn=40), "pot", vec(0.25, 0.17, 0.085), 1.0, vec(0.10, 0.085, 0.045))
    pot(k, by["east_3"].on(0.60, 0, -0.46, turn=-60), "pot", vec(0.13, 0.14, 0.07), 1.05)
    for s in (-1, 1):
        boot(k, by["east_1"].on(1.42 + s * 0.07, 0, 0.98 + 0.03 * s, turn=s * 9 + 170), 0.15, 0.94, vec(0.085, 0.05, 0.032), 0.0, 0, s, None, 1.0, 81 + s, n=8)
        boot(k, by["west_3"].on(0.92 + s * 0.11, 0, 0.99 + 0.10 * s, turn=s * 40 + 30), 0.30, 1.0, vec(0.14, 0.085, 0.05), 1.1, 0, s, vec(0.22, 0.15, 0.09), 1.0, 91 + s, n=8)
    f = place(6.62, 0, 25.36)
    basket(k, f, 0.20, 0.24, vec(0.30, 0.205, 0.105))
    lump(k, "linen", f.on(0.01, 0.13, 0), [(0.17, 0.0), (0.185, 0.07), (0.175, 0.125), (0.125, 0.175), (0.06, 0.20), (0.004, 0.205)], WHITE * 0.92, 20, 0.16, 5, per=(4, 4))
    k.drum(f, 0.25, (0, 0.35))


def strewn(r, beds):
    """What lies on the boards so thin that it has no shadow: mats, and straw."""
    k = r.k
    by = {b.name: b.frame() for b in beds}
    rushmat(k, place(4.15, 0, 17.62, 0), 1.25, 0.95, 3)
    rushmat(k, by["west_2"].on(0.66, 0, 1.13, turn=-3), 1.15, 0.50, 8, vec(0.33, 0.27, 0.16))
    rushmat(k, by["east_2"].on(0.30, 0, 1.12, turn=3), 1.15, 0.46, 11, vec(0.38, 0.29, 0.15))

    def where(g):
        b = beds[int(g.integers(len(beds)))]
        f = b.frame()
        x, z = g.uniform(0.1, b.long + 0.3), (b.wide + abs(g.normal(0, 0.22)) - 0.1) if g.random() < 0.7 else -abs(g.normal(0, 0.2)) + 0.1
        q = f.at(x, 0, z) - HOUSE.o
        u, v = q @ HOUSE.x, q @ HOUSE.z
        return float(np.clip(u, 0.55, 8.8)), float(np.clip(v, 17.5, 27.45))

    f = place(3.72, 0, 21.55, 35)
    k.tint(k.clay, vec(0.115, 0.088, 0.060), 0.05)
    a = np.arange(20) * 2 * pi / 20
    ring = [(0.115 + 0.105 * cos(e) * (1 + 0.10 * sin(2 * e + 1)), 0.010 + 0.072 * sin(e) * (1 + 0.14 * sin(3 * e) + 0.10 * cos(2 * e))) for e in a]
    k.clay.face([f.at(x, 0.0022, z) for x, z in ring], UP, [(0, 0)] * 20, tones=[1.05 + 0.35 * cos(e) for e in a])
    pot(k, f.on(-0.05, 0.043, 0.0, roll=-88), "mug", vec(0.30, 0.25, 0.18), 0.95)
    f = by["east_2"].on(1.15, 0.004, 1.14, turn=20)
    strap(k, f, [(0.0, 0.004, 0.0), (0.10, 0.004, 0.055), (0.24, 0.004, 0.045), (0.34, 0.004, -0.02), (0.33, 0.006, -0.11), (0.22, 0.008, -0.13), (0.15, 0.010, -0.05), (0.19, 0.008, 0.06), (0.30, 0.006, 0.15)], 0.028, vec(0.11, 0.060, 0.033), (0, 1, 0.05))
    litter(k, 95, where)
    g = np.random.default_rng(12)
    for j in range(84):
        u, v, s = g.uniform(1.1, 4.2), 17.62 + abs(g.normal(0, 0.45)), g.uniform(0.005, 0.016)
        if j > 45:
            # What was left on the soles comes off on the way to the beds.
            u, v, s = 4.75 + g.normal(0, 0.26), 17.6 + 3.6 * g.random() ** 1.7, g.uniform(0.004, 0.011)
        k.tint(k.clay, vec(0.185, 0.145, 0.100), 0.2)
        way, size = g.uniform(0, pi), g.uniform(0.35, 1.15, 6)
        ring = [HOUSE.at(u + s * e * (1.7 * cos(a) * cos(way) - 0.7 * sin(a) * sin(way)), 0.0038, v + s * e * (1.7 * cos(a) * sin(way) + 0.7 * sin(a) * cos(way))) for a, e in zip(g.uniform(0, 1.2) + np.arange(6) * 2 * pi / 6, size)]
        k.clay.face(ring, UP, [(0, 0)] * 6, tones=[1.0, 1.12, 0.95, 1.05, 0.9, 1.0])


# Where the eye is, where it looks, and the angle from top to bottom: U, height over the floor, V.
VIEWS = dict(
    aisle=((4.75, 1.6, 18.3), (4.6, 0.95, 24.0), 70),
    back=((4.2, 1.6, 26.6), (5.2, 0.9, 20.0), 70),
    east=((6.0, 1.55, 19.6), (8.9, 0.55, 22.4), 62),
    west=((3.6, 1.55, 19.2), (0.6, 0.55, 22.0), 62),
    nook=((2.75, 1.5, 25.25), (0.9, 0.55, 26.9), 66),
    wash=((6.6, 1.55, 19.7), (7.6, 0.75, 17.4), 62),
    boots=((2.7, 1.5, 19.3), (2.3, 0.6, 17.4), 62),
    bed=((7.3, 1.45, 24.45), (8.3, 0.45, 23.3), 55),
    table=((2.3, 1.45, 23.1), (0.7, 0.65, 22.4), 55),
    rack=((5.0, 1.5, 25.3), (6.0, 0.8, 27.5), 62),
    foot=((3.9, 1.5, 19.3), (1.9, 0.45, 18.8), 50),
    washing=((3.0, 1.5, 22.4), (3.6, 1.15, 25.4), 62),
    shoes=((2.75, 0.80, 18.45), (2.55, 0.14, 17.62), 52),
    horse=((2.6, 1.45, 25.15), (3.75, 0.70, 26.1), 64),
    meal=((4.65, 1.50, 20.9), (3.45, 0.72, 21.75), 52),
    hat=((2.4, 1.75, 18.2), (2.07, 1.64, 17.45), 45),
)
FINE = dict(dormclo=0.3, oak=2.0, dormlim=2.0)
# The daylight falls off from the windows, and little comes back from the corners.
TONE = dict(always=6.0, day=105.0, even=0.006, evening=2.1, glare=7.0, about=0.30)
FILL = [((u, 1.32, v), 9_500 if u < 2 and v < 19 else 2_800 if v < 19 or (u < 2 and v < 22) else 750) for u in (1.85, 4.67, 7.49) for v in (18.7, 21.2, 23.7, 26.2)]
