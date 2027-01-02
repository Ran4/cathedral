"""The lilac room of the Hungry Ox.

It has no window, and so the painter who paid for the loft with his brush gave it one: the shutters stand open on an evening
over a river, a cat sits in it, and somebody in the house has hung a real curtain by it. Whoever slept here last came for the
very dark of it. They dyed wool with lichen, in a lilac that daylight takes away, and hung it to dry along the wall. They have
gone, and some of the wool is still here, with a stain on everything that they touched.
"""
from contextlib import contextmanager
from math import atan2, ceil, cos, exp, hypot, pi, radians, sin
from types import SimpleNamespace

import drape
import pictures
from grain import Grain
from loft import LIMED, on_lime, on_oak, place
from paint_lilac import CELLS, HOLE, MEAN, METRES, SIDE, torn
from shell import HOUSE, SOOT, TIMBER, UP, WORN, Room, noise, np, unit, vec  # noqa: F401
from works import Marked

# ------------------------------------------------------------------------------------------------- what things are made of
pictures.add("lilwall", 2.1)
pictures.add("lilwool", 0.31)
pictures.add("lillin", 0.80)
pictures.add("lilart", 1.0)
# The walls that the shell makes get the lime of this room, with the colours that they had, and the wood is a little cooler than in the others.
pictures.KINDS["oak"] = ("board", vec(0.285, 0.236, 0.190) / pictures.even("board"))
# The timbers of the house, its floor and what is as old as they are have the older picture of oak: a pixel to the millimetre, for one stands close to them.
pictures.KINDS["beam"] = ("oak", vec(0.285, 0.236, 0.190) / pictures.even("oak"))
pictures.TILES["beam"] = 2.0
pictures.KINDS["plaster"] = ("lilwall", vec(0.390, 0.330, 0.244) / pictures.even("lilwall"))
pictures.KINDS["linen"] = ("lillin", (1, 1, 1) / pictures.even("lillin"))
pictures.TILES.update(plaster=2.1, linen=0.55)
# All small things lie on one picture, each kind in a square of its own.
SQUARES = dict(clay="paint", daub="crust", iron="iron", forged="iron", earthen="glaze", wicker="wicker", hide="leather", straw="rush", crust="crust", wax="paint", rope="cord", yarn="yarn", moss="moss", cheese="cheese", slip="slip")
for _kind, _cell in SQUARES.items():
    _tint = {"iron": vec(0.016, 0.0125, 0.010), "wax": vec(0.8, 0.8, 0.8), "rope": pictures.LINEN}.get(_kind, vec(1, 1, 1))
    pictures.KINDS[_kind] = ("lilart", _tint / MEAN if _cell not in ("slip", "cheese") else _tint)
    pictures.TILES.setdefault(_kind, 1.0)
pictures.KINDS["art"] = ("lilart", (1, 1, 1))
pictures.TILES["art"] = 1.0
FINE = dict(oak=0.17, beam=0.17, plaster=0.25)
# Two candles and a lantern: bright beside them, and dark where they do not reach.
TONE = dict(always=3.15, evening=0.98, glare=4.5, about=0.21)
# Where the light of a corner goes over into that of its neighbours: the walls, that have coarse pieces beside fine ones.
SOFT = dict(plaster=0.10)

LILAC, DEEP, PALE = vec(0.235, 0.135, 0.52), vec(0.135, 0.060, 0.33), vec(0.50, 0.42, 0.72)
LEAF, BARK = vec(0.115, 0.215, 0.10), vec(0.12, 0.08, 0.055)
SOOTED = vec(0.43, 0.395, 0.375)
WASH, DADO = vec(0.54, 0.495, 0.71), vec(0.250, 0.200, 0.425)
# What the lichen gives, from the first bath to the last.
DYES = (vec(0.62, 0.40, 0.66), vec(0.50, 0.25, 0.60), vec(0.38, 0.15, 0.52), vec(0.27, 0.085, 0.42), vec(0.17, 0.045, 0.30), vec(0.33, 0.21, 0.62))
# Lichen and not aniline: none of them is quite clean.
DYES = tuple(c * 0.74 + vec(1.0, 0.92, 0.90) * c.mean() * 0.24 for c in DYES)
STAIN = vec(0.16, 0.05, 0.24)
CREAM = vec(0.66, 0.58, 0.44)

# Where things stand. The bed, the small one that rolls out from under it, the chest, the table.
BED = (5.07, 6.39, 10.56, 12.58)
TRUCKLE = (5.20, 6.24, 13.22)
CHEST = (5.06, 5.53, 13.42, 14.44)
TABLE = (7.02, 8.50, 10.56, 11.18, 0.765)
LANTERN = (7.42, 13.907)
# What stands on the floor: its middle, and half its sides.
STANDING = ((5.295, 13.93, 0.22, 0.50), (5.90, 15.53, 0.19, 0.15), (6.72, 10.96, 0.15, 0.15), (8.56, 12.84, 0.16, 0.60), (5.73, 11.57, 0.64, 0.99), (5.72, 12.90, 0.50, 0.30), (8.50, 14.13, 0.12, 0.12), (8.12, 11.86, 0.10, 0.10), (5.86, 14.66, 0.15, 0.15), (7.40, 10.715, 0.10, 0.10))

# And what is round there, and how large its foot is.
ROUND = ((5.86, 14.66, 0.165), (7.40, 10.715, 0.125), (5.90, 15.53, 0.235), (6.72, 10.96, 0.200), (8.12, 11.86, 0.135), (8.60, 11.52, 0.130), (8.68, 11.90, 0.105), (8.50, 13.78, 0.115), (8.50, 14.13, 0.165), (5.22, 14.66, 0.100), (6.28, 15.50, 0.085), (6.41, 15.53, 0.085))


class Square(Marked):
    """Whatever lies on one of the squares of ox_lilart. Its picture is `METRES` wide, and a face that would go over the edge moves in
    from it. What comes without a picture gets one by the way it looks."""

    def __init__(self, kit, cell):
        super().__init__(1.0, kit)
        x, y, w, h = CELLS[cell]
        self.at, self.size = vec(x + 3, y + 3) / SIDE, vec(w - 6, h - 6) / SIDE
        self.scale = vec(w - 6, w - 6) / SIDE / METRES[cell]

    def lay(self, uv):
        """Faces as (n, corners, 2) in metres, to where they lie in the picture."""
        uv = np.asarray(uv, float) * self.scale + self.shift
        low, high = uv.min(1, keepdims=True), uv.max(1, keepdims=True)
        wide = np.maximum(high - low, 1e-9)
        fit = np.minimum(1.0, self.size / wide)
        start = low % self.size
        start = np.minimum(start, self.size - wide * fit)
        return self.at + np.maximum(start, 0) + (uv - low) * fit

    def face(self, points, normal, uv, normals=None, tones=None):
        points = np.asarray(points, float)
        uv = np.asarray(uv, float)
        if np.ptp(uv, 0).max() < 1e-9:
            # A place on it, from the side that it looks to most.
            a = np.abs(unit(np.asarray(normal, float)))
            uv = points[:, (0, 2)] if a[1] > 0.7 else np.stack([points @ unit(np.cross(UP, normal)), -points[:, 1]], 1)
        shift, self.shift = self.shift, self.shift
        q = self.lay(uv[None])[0]
        self.shift = np.zeros(2)
        super().face(points, normal, q, normals, tones)
        self.shift = shift


class Direct(Marked):
    """What the painter made, laid on by where it is in the picture, in pixels."""

    def face(self, points, normal, uv, normals=None, tones=None):
        self.shift = np.zeros(2)
        super().face(points, normal, np.asarray(uv, float) / SIDE, normals, tones)


# The kinds of wood in `ox_board`, by what they are.
CLEFT, SAWN, WEATHERED, PINE, SMOKED, SILVER, ASH, ELM = range(8)


class Skin:
    """A wall as it is, with its swellings: what is painted on it follows them, a few millimetres out."""

    def __init__(self, f, seed):
        self.f, self.seed, self.x, self.y, self.z = f, seed, f.x, f.y, f.z
        self.corners = []

    def at(self, x, y, z=0.0):
        p = self.f.at(x, y, 0)
        return p + self.z * (z + 0.0022 * float(noise([p * 1.3], self.seed)[0]))

    def beside(self, x, y):
        """As near as may be to a place, but not over a corner of the wall, which would be dark behind what hangs there, and the wall about it."""
        for e in (0, 0.02, -0.02, 0.04, -0.04, 0.06, -0.06):
            if all(hypot(x + e - a, y - b) > 0.034 for a, b in self.corners):
                return x + e, y
        return x, y

    def way_in(self, p, mid):
        """From a place on it towards another."""
        return unit(self.x * (mid[0] - p[0]) + self.y * (mid[1] - p[1]))


# ------------------------------------------------------------------------------------------------- forms
def contour(much, x, y, cell):
    """Polygons for all places where `much(x, y)`, for grids of them, is over nothing. What lies side by side in a row is one."""
    xs, ys = np.arange(x[0], x[1] + cell, cell), np.arange(y[0], y[1] + cell, cell)
    v = much(*np.meshgrid(xs, ys, indexing="ij"))
    full, rims = [], []
    for j in range(len(ys) - 1):
        start = None
        for i in range(len(xs)):
            q = [] if i == len(xs) - 1 else [v[i, j], v[i + 1, j], v[i + 1, j + 1], v[i, j + 1]]
            inside = bool(q) and min(q) > 0
            if inside and start is None:
                start = i
            if not inside:
                if start is not None:
                    full.append([(xs[start], ys[j]), (xs[i], ys[j]), (xs[i], ys[j + 1]), (xs[start], ys[j + 1])])
                    start = None
                if q and max(q) > 0:
                    p = [(xs[i], ys[j]), (xs[i + 1], ys[j]), (xs[i + 1], ys[j + 1]), (xs[i], ys[j + 1])]
                    ring, cut = [], []
                    for a in range(4):
                        b = (a + 1) % 4
                        if q[a] > 0:
                            ring.append(p[a])
                        if (q[a] > 0) != (q[b] > 0):
                            t = q[a] / (q[a] - q[b])
                            e = tuple(p[a][c] + (p[b][c] - p[a][c]) * t for c in (0, 1))
                            ring.append(e)
                            cut.append(e)
                    full.append(ring)
                    if len(cut) == 2:
                        rims.append((*cut, np.mean([p[a] for a in range(4) if q[a] > 0], 0)))
    return full, rims


def one_timber(m, corners):
    """Tells `grain` that so many corners, about to be laid down at once, are of the timber tinted last. Its own `face` does the same."""
    if not m.shifts or not np.array_equal(m.shifts[-1], m.shift) or m.kinds[-1] != m.kind:
        m.shifts.append(np.array(m.shift, float))
        m.kinds.append(m.kind)
    m.faces += 1
    m.own += [len(m.shifts) - 1] * corners
    m.side += [m.faces] * corners


def bulk(m, p, n, uv, c, faces):
    """Many corners at once: p, n, uv and c in rows, and faces of three or four of them that are turned as they should be."""
    p, n, uv, c = (np.asarray(a, float) for a in (p, n, uv, c))
    faces = np.asarray(faces, int)
    c = np.broadcast_to(c, p.shape)
    if isinstance(m, Square):
        # Each face has corners of its own here, for it may have moved on the picture.
        uv = m.lay(uv[faces]).reshape(-1, 2)
        p, n, c = p[faces].reshape(-1, 3), n[faces].reshape(-1, 3), c[faces].reshape(-1, 3)
        faces = np.arange(len(p)).reshape(faces.shape)
    else:
        if isinstance(m, Grain):
            # What is rounder than a board is broad has the same board back again, from its other edge.
            if np.ptp(uv[:, 0]) * getattr(m, "fine", 1.0) > 0.35:
                turn_ = 0.34 / getattr(m, "fine", 1.0)
                x = (uv[:, 0] - uv[:, 0].min()) % (2 * turn_)
                uv = np.stack([np.minimum(x, 2 * turn_ - x), uv[:, 1]], 1)
            one_timber(m, len(p))
            uv = uv * getattr(m, "fine", 1.0)
        uv = m.shift + uv / m.tile
    first = len(m.p)
    m.p += list(p)
    m.n += list(n)
    m.uv += list(uv)
    m.c += list(c)
    m.w += [m.kit.piece] * len(p)
    tri = faces if faces.shape[1] == 3 else np.concatenate([faces[:, :3], faces[:, (0, 2, 3)]])
    m.i += [tuple(t) for t in (tri + first).tolist()]


def grid_normals(g, around=False):
    a = np.roll(g, -1, 0) - np.roll(g, 1, 0) if around else np.gradient(g, axis=0)
    b = np.gradient(g, axis=1)
    n = np.cross(a, b)
    return n / np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-12)


def sheet(m, g, uv, colour, thick=0.004, around=False, both=True, flip=False, by_face=None):
    """Cloth, or any skin, from a grid of places. `colour` is one for each corner, or one for all. With `by_face` each face has a
    colour of its own, so that a stripe has an edge. It looks to the side of `cross(along, across)`, and with `both` also to the other."""
    a, b = g.shape[:2]
    n = grid_normals(g, around)
    if flip:
        n = -n
    rows = a if around else a - 1
    i, j = np.meshgrid(np.arange(rows), np.arange(b - 1), indexing="ij")
    at = lambda i, j: (i % a) * b + j
    q = np.stack([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], -1).reshape(-1, 4)
    # Turned about, a face keeps the fold that it has from corner to corner, or the two sides of a cloth would go through each other.
    if flip:
        q = q[:, (0, 3, 2, 1)]
    c = np.broadcast_to(np.asarray(colour, float), (a, b, 3)).reshape(-1, 3)
    flat = uv.reshape(-1, 2)
    for side in ((1, -1) if both else (1,)):
        p = (g + n * thick * (0.5 if both else 0.0) * side).reshape(-1, 3)
        f = q if side > 0 else q[:, (0, 3, 2, 1)]
        if by_face is None:
            bulk(m, p, n.reshape(-1, 3) * side, flat, c, f)
        else:
            k = f.ravel()
            bulk(m, p[k], (n.reshape(-1, 3) * side)[k], flat[k], c[k] * np.repeat(by_face.reshape(-1, 3), 4, 0), np.arange(len(k)).reshape(-1, 4))


def lengths(g):
    """How far along each corner of a grid lies, both ways, in metres of cloth: taken from its first row and its first line."""
    a = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(g, axis=0), axis=-1).mean(1))])
    b = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(g, axis=1), axis=-1).mean(0))])
    return np.stack(np.meshgrid(a, b, indexing="ij"), -1)


def tube(m, points, radius, n=6, flat=1.0, ends=True, tones=None, turn=0.0, up=None, twist=0.0):
    """Something round along a way. `radius` is one or one for each place, and `flat` how high it is for its breadth."""
    p = np.asarray(points, float)
    r = np.broadcast_to(np.asarray(radius, float), len(p))
    way = np.gradient(p, axis=0)
    way /= np.maximum(np.linalg.norm(way, axis=1, keepdims=True), 1e-9)
    x = np.cross(way[0], UP if up is None else up)
    if np.linalg.norm(x) < 0.1:
        x = np.cross(way[0], vec(1, 0, 0.3))
    frames = []
    for k, w in enumerate(way):
        x = unit(x - w * (x @ w))
        q = twist * k / max(1, len(p) - 1)
        y = np.cross(w, x)
        frames.append((x * cos(q) + y * sin(q), y * cos(q) - x * sin(q)))
    a = 2 * pi * np.arange(n) / n + turn
    g = np.array([[p[k] + (X * cos(t) + Y * sin(t) * flat) * r[k] for k, (X, Y) in enumerate(frames)] for t in a])
    c = m.brush if tones is None else m.brush * np.asarray(tones, float).reshape(1, len(p), -1)
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    wide = 2 * pi * float(r.mean())
    # The seam has two rows, or the picture would run back over the last face.
    g = np.concatenate([g, g[:1]])
    uv = np.stack(np.meshgrid(wide * np.arange(n + 1) / n, -run, indexing="ij"), -1)
    nn = np.cross(np.roll(g[:-1], -1, 0) - np.roll(g[:-1], 1, 0), np.gradient(g[:-1], axis=1))
    nn /= np.maximum(np.linalg.norm(nn, axis=-1, keepdims=True), 1e-12)
    nn = np.concatenate([nn, nn[:1]])
    if (nn[0, 0] @ (g[0, 0] - p[0])) < 0:
        nn = -nn
    b = len(p)
    i, j = np.meshgrid(np.arange(n), np.arange(b - 1), indexing="ij")
    q = np.stack([i * b + j, (i + 1) * b + j, (i + 1) * b + j + 1, i * b + j + 1], -1).reshape(-1, 4)
    flatg = g.reshape(-1, 3)
    t = np.cross(flatg[q[0, 1]] - flatg[q[0, 0]], flatg[q[0, 2]] - flatg[q[0, 0]]) @ nn.reshape(-1, 3)[q[0, 0]]
    if t < 0:
        q = q[:, ::-1]
    bulk(m, flatg, nn.reshape(-1, 3), uv.reshape(-1, 2), np.broadcast_to(c, (n + 1, b, 3)).reshape(-1, 3), q)
    if ends:
        for k, s in ((0, -1), (b - 1, 1)):
            m.face(list(g[:-1, k]), way[k] * s, [(cos(t) * r[k], sin(t) * r[k]) for t in a], tones=None if tones is None else [np.asarray(tones, float).reshape(b, -1)[k]] * n)


def gleam(p, n, sharp=26):
    """How much of the lantern stands in a smooth surface for one who is in the middle of the room."""
    lamp, eye = HOUSE.at(LANTERN[0], 2.0, LANTERN[1]), HOUSE.at(7.25, 1.55, 12.9)
    a, b = lamp - p, eye - p
    h = a / np.linalg.norm(a, axis=-1, keepdims=True) + b / np.linalg.norm(b, axis=-1, keepdims=True)
    h = h / np.maximum(np.linalg.norm(h, axis=-1, keepdims=True), 1e-9)
    return np.clip((h * n).sum(-1), 0, 1) ** sharp


def turned(m, f, rings, n=16, wobble=0.0, seed=0, tone=None, crease=0.75, uv=1.0, grain=False, shine=0.0, skin=None, first=0):
    """From the wheel or the lathe: rings of (radius, height) about Y, smooth where the line bends softly. `wobble` is how far it is
    from round, as a share. `tone(t, a, y)` gives the colour at a place, and with `grain` the fibres go straight over what is flat;
    less than 1 for what is broader than the board in the picture."""
    rings = np.array(rings, float)
    step = np.diff(rings, axis=0)
    long = np.hypot(*step.T)
    keep = long > 1e-6
    out = np.stack([step[:, 1], -step[:, 0]], 1) / np.maximum(long, 1e-9)[:, None]
    run, total = 0.0, max(long.sum(), 1e-9)
    a = 2 * pi * np.arange(n + 1) / n
    off = np.ones((len(rings), n + 1))
    if wobble:
        q = np.stack([np.cos(a), np.sin(a)], 1)
        for k in range(len(rings)):
            off[k] = 1 + wobble * noise(np.concatenate([q * 1.1, np.full((n + 1, 1), (k + first) * 0.35)], 1) + seed * 3.7, seed)
        off[:, -1] = off[:, 0]
    at = lambda k: np.array([f.at(rings[k, 0] * off[k, i] * cos(t), rings[k, 1], rings[k, 0] * off[k, i] * sin(t)) for i, t in enumerate(a)])
    for k in range(len(step)):
        if not keep[k]:
            continue
        n0 = out[k] + (out[k - 1] if k and keep[k - 1] and out[k] @ out[k - 1] > crease else 0)
        n1 = out[k] + (out[k + 1] if k + 1 < len(step) and keep[k + 1] and out[k] @ out[k + 1] > crease else 0)
        n0, n1 = n0 / np.linalg.norm(n0), n1 / np.linalg.norm(n1)
        g = np.stack([at(k), at(k + 1)], 1)
        nn = np.stack([np.array([f.way(w[0] * cos(t), w[1], w[0] * sin(t)) for t in a]) for w in (n0, n1)], 1)
        wide = max(rings[k, 0], rings[k + 1, 0])
        u = np.stack(np.meshgrid(wide * a * uv, [-run * uv, -(run + long[k]) * uv], indexing="ij"), -1)
        if grain and abs(out[k][1]) > 0.8:
            u = np.stack([np.array([(rings[q, 0] * cos(t) * grain, rings[q, 0] * sin(t)) for q in (k, k + 1)]) for t in a])
        if skin:
            # A picture of half of it, there and back again.
            x0, y0, w_, h_ = CELLS[skin]
            half = 1 - np.abs(2 * np.arange(n + 1) / n - 1)
            u = np.stack(np.meshgrid(x0 + 2 + (w_ - 4) * half, [y0 + 2 + (h_ - 4) * (1 - q / total) for q in (run, run + long[k])], indexing="ij"), -1) / SIDE
            m.shift = np.zeros(2)
        c = np.broadcast_to(m.brush, (n + 1, 2, 3))
        if tone:
            c = np.array([[m.brush * tone(t, q, y) for t, y in ((run / total, rings[k, 1]), ((run + long[k]) / total, rings[k + 1, 1]))] for q in a])
        if shine:
            # Nothing in the room mirrors, and so the light that stands in a glaze is laid on: where one half-way to the eye looks at the lantern.
            c = c + shine * gleam(g, nn)[..., None] * vec(1.0, 0.86, 0.70)
        i = np.arange(n)
        q = np.stack([i * 2, i * 2 + 1, i * 2 + 3, i * 2 + 2], 1)
        flat = g.reshape(-1, 3)
        big = q[:, :3] if rings[k + 1, 0] > 1e-6 else q[:, (0, 1, 3)]
        t = np.cross(flat[big[0, 1]] - flat[big[0, 0]], flat[big[0, 2]] - flat[big[0, 0]]) @ nn.reshape(-1, 3)[q[0, 0]]
        bulk(m, flat, nn.reshape(-1, 3), u.reshape(-1, 2), c.reshape(-1, 3), q if t > 0 else q[:, ::-1])
        run += long[k]


def hewn(k, a, b, wide, high, base, up=UP, wave=0.006, cut=0.3, chip=0.012, ends=True, m=None, spread=0.12, wear=None):
    """A timber that an axe has squared: its faces are not quite flat and its edges are broken, here more and there less. `wear(p)`
    makes a place of it lighter or darker."""
    m = m or k.oak
    a, b = np.asarray(a, float), np.asarray(b, float)
    long = float(np.linalg.norm(b - a))
    axis = (b - a) / long
    across = np.cross(axis, up)
    across = unit(across if np.linalg.norm(across) > 1e-3 else np.cross(axis, vec(0, 0, 1)))
    over = np.cross(across, axis)
    k.tint(m, base, spread)
    steps = max(1, ceil(long / cut))
    r = k.r
    w, h = wide / 2, high / 2
    c = r.uniform(0.5, 1.5, (steps + 1, 4)) * min(chip, wide / 4, high / 4)
    dx, dy = r.uniform(-wave, wave, (steps + 1, 4)), r.uniform(-wave, wave, (steps + 1, 4))
    corner = np.array([(-w, -h), (w, -h), (w, h), (-w, h)])
    rings = []
    for s in range(steps + 1):
        ring = []
        for q in range(4):
            x, y = corner[q] + (dx[s, q], dy[s, q])
            sx, sy = np.sign(corner[q])
            first, second = (x, y - sy * c[s, q]), (x - sx * c[s, q], y)
            ring += [first, second] if q in (0, 2) else [second, first]
        rings.append([a + axis * long * s / steps + across * x + over * y for x, y in ring])
    rings = np.array(rings)
    # The corners go 0: left low side, left low foot, right foot, right side ... so that broad faces lie between the odd and the even.
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(np.concatenate([rings[0], rings[0][:1]]), axis=0), axis=1))])
    for q in range(8):
        e = (q + 1) % 8
        # The axe went along it in long soft waves, and so the light goes over it without a step.
        lie = np.cross(rings[1:, q] - rings[:-1, q], rings[:-1, e] - rings[:-1, q])
        lie /= np.maximum(np.linalg.norm(lie, axis=1, keepdims=True), 1e-12)
        lie *= 1 if lie[0] @ ((rings[0, q] + rings[0, e]) / 2 - a) > 0 else -1
        lie = np.concatenate([lie[:1], lie[1:] + lie[:-1], lie[-1:]])
        lie /= np.maximum(np.linalg.norm(lie, axis=1, keepdims=True), 1e-12)
        for s in range(steps):
            p = [rings[s][q], rings[s][e], rings[s + 1][e], rings[s + 1][q]]
            mid = sum(p) / 4
            out = mid - (a + axis * ((mid - a) @ axis))
            v0, v1 = -long * s / steps, -long * (s + 1) / steps
            m.face(p, out, [(run[q], v0), (run[q + 1], v0), (run[q + 1], v1), (run[q], v1)], normals=[lie[s], lie[s], lie[s + 1], lie[s + 1]], tones=None if wear is None else [wear(x) for x in p])
    if ends:
        old = m.brush
        m.brush = old * 0.85
        for s, way in ((0, -axis), (steps, axis)):
            m.face(list(rings[s]), way, [((x - a) @ across, (x - a) @ over) for x in rings[s]])
        m.brush = old
    return rings


def splits(k, rings, out, g, many=2, wide=(0.0008, 0.0022)):
    """Where a timber has opened along its grain as it dried. `rings` are from `hewn`, and `out` tells which face."""
    m = k.clay
    n = len(rings)
    mid = rings.mean(1)
    q = max(range(8), key=lambda e: unit((rings[n // 2][e] + rings[n // 2][(e + 1) % 8]) / 2 - mid[n // 2]) @ out + 2 * np.linalg.norm(rings[n // 2][e] - rings[n // 2][(e + 1) % 8]))
    at = lambda s, t: (lambda i, a: (rings[i][q] * (1 - t) + rings[i][(q + 1) % 8] * t) * (1 - a) + (rings[i + 1][q] * (1 - t) + rings[i + 1][(q + 1) % 8] * t) * a)(min(n - 2, int(s * (n - 1))), s * (n - 1) - min(n - 2, int(s * (n - 1))))
    long = np.linalg.norm(mid[-1] - mid[0])
    across = unit(rings[0][(q + 1) % 8] - rings[0][q])
    for _ in range(many):
        l = min(0.85, g.uniform(0.25, 0.95) / long)
        s0, t = g.uniform(0.02, 0.98 - l), g.uniform(0.2, 0.8)
        steps_ = max(3, round(l * long / 0.11))
        ss = np.linspace(s0, s0 + l, steps_ + 1)
        ts = np.clip(t + np.cumsum(g.normal(0, 0.018, steps_ + 1)), 0.08, 0.92)
        ws = g.uniform(*wide) * np.sin(np.linspace(0.10, pi - 0.10, steps_ + 1)) ** 0.6 * g.uniform(0.6, 1.3, steps_ + 1)
        p = [at(a, b) + out * 0.0009 for a, b in zip(ss, ts)]
        k.tint(m, vec(0.040, 0.028, 0.022), 0.2)
        for a, b, c, d in zip(p, p[1:], ws, ws[1:]):
            m.face([a - across * c, a + across * c, b + across * d, b - across * d], out, [(0, 0)] * 4)


def board(k, f, x, y, z, base, grain=0, bow=0.0, edge=0.004, parts=3, wear=None, m=None, skip="", spread=0.10):
    """A plank with soft edges. `grain` is the axis that the fibres follow: 0 for X, 1 for Y and 2 for Z. It may have cast by `bow`."""
    m = m or k.oak
    k.tint(m, base, spread)
    lo, hi = vec(x[0], y[0], z[0]), vec(x[1], y[1], z[1])
    thin = int(np.argmin(hi - lo))
    broad = 3 - grain - thin if grain != thin else (thin + 1) % 3
    n = parts
    ts = np.linspace(0, 1, n + 1)
    e = min(edge, (hi - lo).min() / 3)

    def spot(t, a, b):
        """t along the grain, a across and b through: those two are 0, 1 or a hair inside."""
        p = np.zeros(3)
        p[grain] = lo[grain] + (hi[grain] - lo[grain]) * t
        p[broad] = lo[broad] + (hi[broad] - lo[broad]) * a
        p[thin] = lo[thin] + (hi[thin] - lo[thin]) * b + bow * 4 * t * (1 - t)
        return p

    ea, eb = e / (hi - lo)[broad], e / (hi - lo)[thin]
    ring = [(ea, 0), (1 - ea, 0), (1, eb), (1, 1 - eb), (1 - ea, 1), (ea, 1), (0, 1 - eb), (0, eb)]
    size = (hi - lo)[[broad, thin]]
    run = np.concatenate([[0], np.cumsum([hypot((q[0] - p[0]) * size[0], (q[1] - p[1]) * size[1]) for p, q in zip(ring, ring[1:] + ring[:1])])])
    long = (hi - lo)[grain]
    for j in range(8):
        p, q = ring[j], ring[(j + 1) % 8]
        way = np.zeros(3)
        way[broad], way[thin] = ((p[0] + q[0]) / 2 - 0.5) * size[0], ((p[1] + q[1]) / 2 - 0.5) * size[1]
        if j % 2 == 0:
            way[broad if j in (0, 4) else thin] = 0
        for s, t in zip(ts, ts[1:]):
            c = [spot(s, *p), spot(s, *q), spot(t, *q), spot(t, *p)]
            world = [f.at(*v) for v in c]
            m.face(world, f.way(*way), [(run[j], -s * long), (run[j + 1], -s * long), (run[j + 1], -t * long), (run[j], -t * long)], tones=None if wear is None else [wear(v) for v in world])
    for t, s in ((0, -1), (1, 1)):
        way = np.zeros(3)
        way[grain] = s
        m.face([f.at(*spot(t, *q)) for q in ring], f.way(*way), [(q[0] * size[0], q[1] * size[1]) for q in ring], tones=[0.8] * 8)


# ------------------------------------------------------------------------------------------------- cloth
def box(lo, hi, r=0.02, f=None):
    """How far a place is from a box with round edges, and which way is out."""
    lo, hi = np.asarray(lo, float), np.asarray(hi, float)
    c, half = (lo + hi) / 2, (hi - lo) / 2 - r

    def far(p):
        q = p - c if f is None else np.stack([(p - f.o) @ f.x, (p - f.o) @ f.y, (p - f.o) @ f.z], -1) - c
        a = np.abs(q) - half
        out = np.maximum(a, 0)
        long = np.linalg.norm(out, axis=-1)
        inner = a.max(-1)
        d = np.where(long > 1e-9, long, inner) - r
        way = np.where(long[..., None] > 1e-9, out / np.maximum(long, 1e-9)[..., None], np.eye(3)[a.argmax(-1)]) * np.where(q >= 0, 1, -1)
        return d, way if f is None else way[..., :1] * f.x + way[..., 1:2] * f.y + way[..., 2:] * f.z

    return far


def ball(c, radii):
    c, radii = np.asarray(c, float), np.asarray(radii, float)

    def far(p):
        q = (p - c) / radii
        long = np.maximum(np.linalg.norm(q, axis=-1), 1e-6)
        way = q / radii
        way /= np.maximum(np.linalg.norm(way, axis=-1, keepdims=True), 1e-9)
        return (long - 1) * radii.min(), way

    return far


def over(y):
    """The floor, or whatever lies flat at a height."""
    return lambda p: (p[..., 1] - y, np.broadcast_to(UP, p.shape))


def terrain(grids, cell=0.03):
    """What lies on the floor or on a bed, as heights: cloth stays on top of it."""
    p = []
    for g in grids:
        for a in (0, 1 / 3, 2 / 3):
            for b in (0, 1 / 3, 2 / 3):
                q = g[:-1] * (1 - a) + g[1:] * a
                p.append((q[:, :-1] * (1 - b) + q[:, 1:] * b).reshape(-1, 3))
    p = np.concatenate(p)
    low = p[:, (0, 2)].min(0) - 2 * cell
    size = np.ceil((p[:, (0, 2)].max(0) + 2 * cell - low) / cell).astype(int) + 1
    y = np.full(size, -9.0)
    i = np.round((p[:, (0, 2)] - low) / cell).astype(int)
    np.maximum.at(y, (i[:, 0], i[:, 1]), p[:, 1])

    def far(q):
        at = (q[..., (0, 2)] - low) / cell
        k = np.clip(np.floor(at).astype(int), 0, size - 2)
        t = np.clip(at - k, 0, 1)
        h = lambda a, b: y[k[..., 0] + a, k[..., 1] + b]
        v = np.stack([h(0, 0), h(1, 0), h(0, 1), h(1, 1)], -1)
        w = np.stack([(1 - t[..., 0]) * (1 - t[..., 1]), t[..., 0] * (1 - t[..., 1]), (1 - t[..., 0]) * t[..., 1], t[..., 0] * t[..., 1]], -1) * (v > -8)
        high = np.where(w.sum(-1) > 0.3, (v * w).sum(-1) / np.maximum(w.sum(-1), 1e-9), -9.0)
        inside = (at >= 0).all(-1) & (at <= size - 1).all(-1) & (q[..., 1] > high - 0.15)
        return np.where(inside, q[..., 1] - high, 9.0), np.broadcast_to(UP, q.shape)

    return far


def before(at, way):
    """A wall: nothing goes behind it."""
    at, way = np.asarray(at, float), np.asarray(way, float)
    return lambda p: ((p - at) @ way, np.broadcast_to(way, p.shape))


def hang(p, hit=(), pins=None, rest=None, steps=120, rounds=7, stiff=(1.0, 0.55, 0.12), thick=0.008, damp=0.975, rub=0.55, around=False, blow=None, move=None, heavy=1.0):
    """Let cloth fall. `p` is a grid of places, and `rest` the places that its threads had on the loom (or `p` itself). `hit` tells what it
    lies on, `pins` which corners are held, and `thick` how far over things it stays, one or one for each corner. `blow(p, n)` pushes it out from within.
    `move(t, p)` takes the held ones along, as t goes from 0 to 1."""
    p = np.array(p, float)
    a, b = p.shape[:2]
    rest = p.copy() if rest is None else np.asarray(rest, float)
    w = np.ones((a, b))
    if pins is not None:
        w[pins] = 0
    groups = []

    def add(ia, ja, ib, jb, much):
        ia, ja, ib, jb = (np.asarray(v) for v in (ia, ja, ib, jb))
        if ia.size == 0:
            return
        long = np.linalg.norm(rest[ia, ja] - rest[ib, jb], axis=-1)
        wa, wb = w[ia, ja], w[ib, jb]
        groups.append((ia, ja, ib, jb, long, (much * wa / np.maximum(wa + wb, 1e-9))[..., None], (much * wb / np.maximum(wa + wb, 1e-9))[..., None]))

    I, J = np.meshgrid(np.arange(a), np.arange(b), indexing="ij")
    for far, much in ((1, stiff[0]), (2, stiff[2])):
        for part in range(2):
            i = np.array([v for v in range(a if around else a - far) if (v // far) % 2 == part and (v + far < a or a % (2 * far) == 0 or part)])
            if len(i):
                add(I[i], J[i], (I[i] + far) % a, J[i], much)
            j = np.array([v for v in range(b - far) if (v // far) % 2 == part])
            if len(j):
                add(I[:, j], J[:, j], I[:, j], J[:, j] + far, much)
    for s in (1, -1):
        for part in range(2):
            i = np.array([v for v in range(a if around else a - 1) if v % 2 == part])
            j = np.arange(b - 1) if s > 0 else np.arange(1, b)
            if len(i):
                add(I[np.ix_(i, j)], J[np.ix_(i, j)], (I[np.ix_(i, j)] + 1) % a, J[np.ix_(i, j)] + s, stiff[1])
    old, g = p.copy(), -9.8 * heavy / 60**2
    held = p.copy()
    for step in range(steps):
        new = p + (p - old) * damp
        new[..., 1] += g * w
        if blow:
            new += blow(p, grid_normals(p, around)) * w[..., None]
        old = p
        p = new
        if pins is not None:
            p[pins] = held[pins] if move is None else move(step / max(1, steps - 1), held)[pins]
        for _ in range(rounds):
            for ia, ja, ib, jb, long, wa, wb in groups:
                d = p[ib, jb] - p[ia, ja]
                far = np.linalg.norm(d, axis=-1)
                d *= ((far - long) / np.maximum(far, 1e-9))[..., None]
                p[ia, ja] += d * wa
                p[ib, jb] -= d * wb
            for what in hit:
                d, way = what(p)
                deep = np.maximum(thick - d, 0) * w
                p += way * deep[..., None]
                touch = deep > 0
                if touch.any():
                    old[touch] += (p[touch] - old[touch]) * rub
    return p


def flat_grid(f, x, z, n, y=0.0):
    """A cloth as it lies on the loom, in a frame."""
    xs, zs = np.linspace(*x, n[0]), np.linspace(*z, n[1])
    return np.array([[f.at(a, y, b) for b in zs] for a in xs])


def cushion(m, f, long, wide, high, seed, dents=(), n=(34, 24), ears=0.06, low=0.5, stain=None, stripes=None, limp=1.0, blunt=0.085):
    """A bag of cloth with feathers or straw in it, sewn round its edge: full in the middle, and drawn in between its corners. `dents` are
    (x, z, breadth, depth). It lies on y = 0 of its frame, X along. Gives the grid of its upper side."""
    r = np.random.default_rng(seed).uniform(0, 20, 2)
    s, t = (np.sin(np.linspace(-pi / 2, pi / 2, q)) for q in n)
    prof = lambda v: (1 - np.abs(v) ** 2.7) ** 0.5
    S, T = np.meshgrid(s, t, indexing="ij")
    x = long / 2 * S * (1 - ears * (1 - T**2))
    z = wide / 2 * T * (1 - ears * long / wide * 0.8 * (1 - S**2))
    round_ = (S * T) ** 6
    x, z = x * (1 - blunt * round_), z * (1 - blunt * long / wide * round_)
    full = prof(S) * prof(T)
    nz = lambda a, b, c: noise(np.stack([a + r[0], np.full_like(a, c), b + r[1]], -1).reshape(-1, 3), seed).reshape(a.shape)
    # Creases run in from the seam, and the filling has gone to lumps.
    away = np.minimum(1 - np.abs(S), 1 - np.abs(T))
    pull = np.where(1 - np.abs(S) < 1 - np.abs(T), nz(S * 1.5, z * 26, 1.0), nz(x * 26, T * 1.5, 2.0))
    lump = nz(x * 7, z * 7, 3.0)
    crease = np.abs(nz(x * 9 + z * 5, z * 4, 4.0))
    y = high * full * (1 + 0.16 * limp * lump) + 0.012 * limp * pull * np.exp(-((away / 0.30) ** 2)) * np.minimum(1, away * 12) - 0.010 * limp * np.maximum(0, 0.22 - crease) / 0.22 * full
    for a, b, e, deep in dents:
        y = y - deep * np.exp(-(((x - a) ** 2 + (z - b) ** 2) / e**2)) * full**0.5
    seam = high * low * (0.5 + 0.10 * nz(x * 5, z * 5, 5.0))
    top, under = seam + y * (1 - low * 0.5), seam * (1 - full * 0.98)
    grids = [np.stack([x, v, z], -1) @ np.stack([f.x, f.y, f.z]) + f.o for v in (top, under)]
    uv = np.stack([x + seed, z], -1)
    c = m.brush * (1 - 0.10 * np.maximum(0, 0.22 - crease)[..., None] / 0.22)
    if stain is not None:
        c = c * stain(grids[0])
    for g, flip in zip(grids, (True, False)):
        sheet(m, g, uv, c, both=False, flip=flip, by_face=stripes)
    return grids[0]


def pillow(m, f, long, wide, full, seed, n, heads=(), drawn=0.86, flat=0.7, thick=0.05, tone=None):
    """A slip of linen with down in it. Its seam is drawn in between the corners, so that there is more cloth than it has room for, and what is over
    goes into creases by itself. It was shaken full, and then somebody lay on it: `heads` are (x, z, breadth, weight)."""
    g = np.random.default_rng(seed)
    x, z = np.linspace(-long / 2, long / 2, n[0]), np.linspace(-wide / 2, wide / 2, n[1])
    rest = np.array([[vec(a, 0, b) for b in z] for a in x])
    S, T = np.meshgrid(np.linspace(-1, 1, n[0]), np.linspace(-1, 1, n[1]), indexing="ij")
    p = rest.copy()
    p[..., 0] *= 1 - (1 - drawn) * (1 - 0.55 * T**4)
    p[..., 2] *= 1 - (1 - drawn) * (1 - 0.55 * S**4)
    edge = (np.abs(S) > 1 - 1e-9) | (np.abs(T) > 1 - 1e-9)
    p[..., 1] = np.where(edge, 0, 0.05 * np.maximum(0, (1 - S**2) * (1 - T**2)) ** 0.5 * (1 + g.normal(0, 0.10, n)))
    lumps = zip(g.uniform(-1, 1, (9, 2)) * (long * 0.42, wide * 0.40), g.uniform(-0.9, 0.9, 9))
    uneven = np.maximum(0, 1 + sum(w * np.exp(-((S * long / 2 - a) ** 2 + (T * wide / 2 - b) ** 2) / 0.07**2) for (a, b), w in lumps))
    cell = (x[1] - x[0]) * (z[1] - z[0])
    for much, steps, on in ((full, 60, ()), (full * flat, 120, heads)):
        def blow(p, nn):
            out = nn * np.sign(nn[..., 1].mean()) * (0.004 * np.clip(5 - 5 * p[..., 1].sum() * cell / (much * long * wide), 0, 1) * uneven)[..., None]
            for a, b, e, w in on:
                out[..., 1] -= 0.004 * w * np.exp(-((p[..., 0] - a) ** 2 + (p[..., 2] - b) ** 2) / e**2)
            return out

        p = hang(p, (over(0.0),), pins=edge, rest=rest, steps=steps, rounds=8, stiff=(1, 0.5, 0.0), damp=0.95, thick=0.0, rub=0.05, blow=blow, heavy=0.3)
    world = lambda q: q[..., :1] * f.x + q[..., 1:2] * f.y + q[..., 2:] * f.z + f.o
    top = world(p + (0, thick, 0))
    # Dark along its seam and where it is pressed in, and clean where it is full.
    c = 0.80 + 0.20 * np.clip(p[..., 1] / 0.05, 0, 1)[..., None]
    sheet(m, top, rest[..., (0, 2)] + seed * 0.37, m.brush * c * (1 if tone is None else tone(top)), both=False, flip=True)
    # Under it nothing is seen but the turn of its side.
    round_ = [(i, 0) for i in range(n[0] - 1)] + [(n[0] - 1, j) for j in range(n[1] - 1)] + [(i, n[1] - 1) for i in range(n[0] - 1, 0, -1)] + [(0, j) for j in range(n[1] - 1, -1, -1)]
    ring = np.array([p[q] for q in round_])
    low = np.stack([ring * (a, 0, a) + (0, thick * b, 0) for a, b in ((1, 1), (0.93, 0.42), (0.80, 0.0))], 1)
    low = world(low)
    sheet(m, low, lengths(low), m.brush * 0.62, both=False, flip=grid_normals(low)[3, 0] @ (low[3, 0] - low[:, 0].mean(0)) < 0)
    return top


# ------------------------------------------------------------------------------------------------- the room
class Beam(Marked):
    """Wood from a picture that is one kind all over, so that what is said of kinds means nothing here."""

    kind, fine = None, 1.0

    def __init__(self, tile, kit):
        super().__init__(tile, kit)
        self.own, self.side = [0], [0]


@contextmanager
def old_oak(k, metres=2.0):
    """What is made of oak meanwhile is as old as the house. `metres` is how large the picture lies, for no two things are of one tree."""
    new = k.batches["oak"]
    k.batches["oak"] = k.batches["beam"]
    k.batches["beam"].tile = metres
    yield
    k.batches["oak"] = new


def make(r):
    k = r.always
    for kind, cell in SQUARES.items():
        k.batches[kind] = Square(k, cell)
    k.batches["art"] = Direct(1.0, k)
    k.batches["beam"] = Beam(2.0, k)
    with old_oak(k):
        shell(r)
    window(r)
    # The grain of small things is finer than that of the beams.
    with_, k.oak.fine = k.oak.face, 1.0
    k.oak.face = lambda points, normal, uv, *a, **more: with_(points, normal, np.asarray(uv, float) * k.oak.fine, *a, **more)
    for made, metres in ((table, 0.85), (wash, 1.15), (truckle, 0.7)):
        with old_oak(k, metres):
            made(r)
    for made, kind, fine in ((bed, SILVER, 1.0), (chest_, SMOKED, 1.3), (line, None, 1.0)):
        k.oak.kind, k.oak.fine = kind, fine
        made(r)
    k.oak.fine = 1.4
    k.oak.kind = None
    corner(r)
    small(r)
    with old_oak(k, 1.15):
        shelf(r)
    clutter(r)
    drying(r)
    webs(r)
    rushes(r)
    fleece(r)
    loose(r)
    lights(r)
    r.spot("lie", 6.78, 12.30, 180, seat=(5.73, 11.60), high=0.60)
    r.spot("sit", 7.72, 12.10, 180, seat=(7.72, 11.66), high=0.46)
    r.spot("stand", 7.15, 13.60, 0)


def shell(r):
    """Lime over a painted dado, as in the other rooms of the loft, but all of it lilac, with the timbers left as they are."""
    k = r.k
    floor(r)
    ceiling(r)
    k.oak.kind = None
    r.skin = {}
    for side in r.w:
        r.hem(side)
        walls(r, side)
    r.doorways(TIMBER)
    branches(r)
    bough(r)


def floor(r):
    """Broad boards, worn pale where one walks: from the door to the bed and to the table. Under the wool they are lilac."""
    k, g = r.k, r.r
    u, paths = r.u0, (((6.9, 15.7), (7.2, 13.6)), ((7.2, 13.6), (6.75, 11.9)), ((7.2, 13.6), (7.75, 11.9)), ((7.2, 13.8), (8.2, 15.0)))

    def near(p, a, b):
        a, b, p = vec(*a), vec(*b), vec(*p)
        t = np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
        return np.linalg.norm(p - a - (b - a) * t)

    def tone(u, v):
        worn = max(np.exp(-((near((u, v), a, b) / 0.52) ** 2)) for a, b in paths)
        n = float(noise([(u * 2.3, v * 2.3, 0.5)], 11)[0])
        edge = min(u - r.u0, r.u1 - u, v - r.v0, r.v1 - v)
        c = vec(1, 1, 1) * (0.70 + vec(0.50, 0.53, 0.56) * worn + 0.14 * n - 0.28 * np.exp(-((edge / 0.16) ** 2)))
        # The drips from the wool have run into one.
        wet = np.exp(-(((u - 8.52) / 0.24) ** 2) - ((v - 12.75) / 0.95) ** 4) * (0.75 + 0.5 * n)
        spill = np.exp(-(((u - 8.22) / 0.16) ** 2) - ((v - 11.55) / 0.13) ** 2)
        for a, b, e, h in STANDING:
            c = c * (1 - 0.62 * np.exp(-((max(0, hypot(max(0, abs(u - a) - e), max(0, abs(v - b) - h))) / 0.085) ** 2)))
        c = c * (1 + 0.60 * np.exp(-(((u - LANTERN[0]) ** 2 + (v - LANTERN[1]) ** 2) / 0.50)))
        return c * (1 - np.clip(0.75 * wet + 0.8 * spill, 0, 0.9) * (1 - vec(0.52, 0.24, 1.05)))

    boards = []
    # Where the joists are under it.
    under = np.arange(r.v0 + 0.42, r.v1 - 0.2, 0.86)
    j = 0
    while u < r.u1 - 0.02:
        wide = g.uniform(0.19, 0.31)
        end = r.u1 if r.u1 - u - wide < 0.14 else u + wide
        cuts = [r.v0]
        while cuts[-1] < r.v1 - 1.5:
            end_ = cuts[-1] + g.uniform(2.3, 4.9)
            cuts.append(r.v1 if end_ > r.v1 - 0.9 else float(under[np.argmin(np.abs(under - end_))]))
        cuts[-1] = r.v1
        for c, d in zip(cuts, cuts[1:]):
            new = (len(cuts) == 2 and j == 9) or (j == 5 and c > r.v0 + 1)
            k.oak.kind = CLEFT if new else (WEATHERED, CLEFT, CLEFT, WEATHERED, CLEFT)[(3 * j + len(cuts)) % 5]
            k.tint(k.oak, vec(1.00, 0.98, 0.92) if new else vec(0.96, 0.915, 0.86) if k.oak.kind == WEATHERED else vec(0.84, 0.90, 0.97), 0.10)
            gap, y = g.uniform(0.0015, 0.0045), -g.uniform(0, 0.004)
            tip = g.uniform(-0.002, 0.002)
            us, vs = np.linspace(u + gap, end - gap, 3), np.linspace(c + 0.002, d - 0.002, max(2, ceil((d - c) / 0.17)) + 1)
            # No edge is straight: it was hewn so, and it has been chipped since.
            slack = lambda side, b: side * (0.0005 + 0.0055 * max(0, float(noise([(u * 3 + 5 * side, b * 3.1, j)], 21)[0])))
            grid = np.array([[HOUSE.at(a + slack(side, b), y + tip * (a - u) / wide, b) for b in vs] for a, side in zip(us, (1, 0, -1))])
            shade = np.array([[tone(a, b) for b in vs] for a in us])
            uv = np.stack(np.meshgrid(us - u, -vs, indexing="ij"), -1) * 1.25
            sheet(k.oak, grid, uv, k.oak.brush * shade, both=False, flip=True)
            boards.append((u, end, c, d, k.oak.brush, k.oak.shift, k.oak.own[-1], k.oak.side[-1]))
            # Two nails at each end, and some in the middle.
            for v in sorted({*(q for q in under if c + 0.1 < q < d - 0.1), c + 0.04, d - 0.04}):
                for s in (0.22, 0.78):
                    a, b, e = u + (end - u) * s + g.uniform(-0.01, 0.01), v + g.uniform(-0.012, 0.012), g.uniform(0.004, 0.0062)
                    k.tint(k.iron, vec(2.6, 2.1, 1.7), 0.3)
                    k.iron.face([HOUSE.at(a + e * cos(q), 0.0012, b + e * sin(q)) for q in np.linspace(0, 2 * pi, 6)[:-1]], UP, [(0, 0)] * 5)
        # Sixty years of dust in the joint, where no broom has got it out.
        v = r.v0
        while v < r.v1 - 0.1 and end < r.u1:
            long_ = g.uniform(0.10, 0.60)
            if g.random() < 0.55:
                deep_ = -g.uniform(0.0035, 0.009)
                k.tint(k.clay, vec(0.018, 0.017, 0.019), 0.25)
                k.clay.face([HOUSE.at(a, deep_, b) for a, b in ((end - 0.009, v), (end + 0.009, v), (end + 0.009, min(r.v1, v + long_)), (end - 0.009, min(r.v1, v + long_)))], UP, [(0, 0)] * 4)
            v += long_ * g.uniform(0.8, 1.6)
        u, j = end, j + 1
    r.under(r.u0, r.u1, r.v0, r.v1)

    def stained(ring, tones, high=0.0013):
        """What has soaked in: the very wood that lies there, in another colour. `ring` is places on the floor, and `tones` what is left of its light."""
        a, b = np.mean(ring, 0)
        on = next((q for q in boards if q[0] <= a < q[1] and q[2] <= b <= q[3]), None)
        if on is None:
            return
        u_, _, _, _, brush, shift, own, side_ = on
        m = k.oak
        kept_, m.shift, first = m.shift, shift, len(m.p)
        m.face([HOUSE.at(x, high, z) for x, z in ring], UP, [((x - u_) * 1.25, -z * 1.25) for x, z in ring], tones=[brush * tone(x, z) * t for (x, z), t in zip(ring, tones)])
        m.shift, m.own[first:], m.side[first:] = kept_, [own] * (len(m.p) - first), [side_] * (len(m.p) - first)

    # Somebody stepped in what ran out of the trough, and went to the bed without shoes. Each step has less on it.
    for q, (u, v, way_, side) in enumerate(((8.19, 13.02, 262, 1), (7.90, 12.85, 251, -1), (7.55, 12.93, 262, 1), (7.25, 12.72, 246, -1))):
        here = place(u, 0, v, way_)
        much = lambda x, z: np.clip((1 - q / 4.4) * (0.78 + 1.5 * float(noise([(u + x * 16, q, v + z * 16)], 61)[0]) + 1.1 * float(noise([(u + x * 60, q, v + z * 9)], 62)[0])), 0, 1)
        wood = lambda m: 1 - m * (1 - vec(0.56, 0.27, 0.86))
        floor_ = lambda x, z: ((p := here.at(x, 0, z)) @ HOUSE.x, p @ HOUSE.z)
        # From the heel along the outer side of the foot to the ball of it. It ends softly, and the fibres have drawn it out.
        rows = [(-0.134, -0.006, 0.010), (-0.124, -0.027, 0.029), (-0.098, -0.036, 0.035), (-0.068, -0.038, 0.032), (-0.030, -0.041, 0.022), (0.008, -0.046, 0.025), (0.034, -0.051, 0.040), (0.060, -0.052, 0.051), (0.080, -0.046, 0.051), (0.097, -0.026, 0.040), (0.104, -0.006, 0.030)]
        cols = ((-0.07, 0.0), (0.05, 1.0), (0.36, 0.9), (0.64, 0.8), (0.95, 1.0), (1.07, 0.0))
        place_ = [[(a + (b - a) * q_ , z, full * (i not in (0, len(rows) - 1))) for q_, full in cols] for i, (z, a, b) in enumerate(rows)]
        for one, two in zip(place_, place_[1:]):
            for e in range(5):
                pts = [one[e], one[e + 1], two[e + 1], two[e]]
                if sum(p[2] for p in pts) > 0:
                    stained([floor_(side * p[0], p[1]) for p in pts], [wood(much(p[0], p[1]) * p[2]) for p in pts])
        for i in range(5):
            x, z, e = (0.034, 0.009, -0.0095, -0.026, -0.040)[i], (0.114, 0.116, 0.110, 0.100, 0.087)[i], (0.0165, 0.0110, 0.0102, 0.0096, 0.0090)[i]
            m_ = much(x, z) * 0.9
            if m_ > 0.20:
                ring = [[(x + e * o * cos(t), z + e * o * 1.15 * sin(t)) for t in np.linspace(0, 2 * pi, 8)] for o in (0.72, 1.25)]
                stained([floor_(side * a, b) for a, b in ring[0][:-1]], [wood(m_)] * 7)
                for t in range(7):
                    stained([floor_(side * a, b) for a, b in (ring[0][t], ring[0][t + 1], ring[1][t + 1], ring[1][t])], [wood(m_)] * 2 + [wood(0)] * 2)
    # What ran off the paddle stands on the boards, and round it the wood has drunk.
    here = place(*TROUGH)
    out_ = 1 if here.z @ HOUSE.x < 0 else -1
    spot = lambda q_, e: ((p := here.at(0.25 + q_ * (0.185 + 0.04 * sin(2 * e + 1)) * cos(e) * (1 + 0.10 * sin(5 * e) + 0.05 * sin(11 * e)), 0, out_ * (0.262 + q_ * 0.088 * sin(e) * (1 + 0.20 * sin(3 * e) + 0.10 * sin(7 * e + 1))))) @ HOUSE.x, p @ HOUSE.z)
    ways_ = np.linspace(0, 2 * pi, 19)
    soak = ((0.0, 0.46, 1.10), (0.45, 0.54, 1.04), (0.80, 0.64, 0.96), (0.98, 0.72, 0.78), (1.06, 0.34, 0.92), (1.34, 0.0, 1.0))
    for (q0, m0, d0), (q1, m1, d1) in zip(soak, soak[1:]):
        for e0, e1 in zip(ways_, ways_[1:]):
            pts = [(q0, e0, m0, d0), (q0, e1, m0, d0), (q1, e1, m1, d1), (q1, e0, m1, d1)][0 if q0 else 1:]
            stained([spot(q_, e) for q_, e, _, _ in pts], [wood(m) * d for _, _, m, d in pts])
    # Close about what stands there it is darkest.
    for a, b, e in ROUND:
        ways_ = np.linspace(0, 2 * pi, 15)
        for (q0, d0), (q1, d1) in zip(((0.78, 0.22), (1.0, 0.34)) if e > 0.06 else ((0.30, 0.50), (0.9, 0.60)), ((1.0, 0.34), (1.36, 1.0)) if e > 0.06 else ((0.9, 0.60), (2.1, 1.0))):
            for e0, e1 in zip(ways_, ways_[1:]):
                ring = [(a + e * q * cos(t), b + e * q * sin(t)) for q, t in ((q0, e0), (q0, e1), (q1, e1), (q1, e0))]
                if all(r.u0 + 0.05 < x < r.u1 - 0.05 and r.v0 + 0.05 < z < r.v1 - 0.05 for x, z in ring):
                    stained(ring, [vec(1, 1, 1) * d for d in (d0, d0, d1, d1)], 0.0011)
    k.oak.kind = CLEFT
    patch = place(7.42, 0, 14.72, 97)
    board(k, patch, (-0.24, 0.24), (0.0, 0.016), (-0.085, 0.085), vec(1.02, 0.96, 0.86), 0, parts=4)
    for a, b in ((-0.21, -0.055), (-0.205, 0.060), (0.215, -0.050), (0.205, 0.062), (0.01, 0.066)):
        k.tint(k.iron, vec(2.2, 1.8, 1.5), 0.2)
        turned(k.iron, patch.on(a, 0.016, b), [(0.0075, 0), (0.0055, 0.0022), (0, 0.003)], 7)
    # Drops that have dried: many under the line, a few on the way to the door.
    spots = [(8.50 + g.normal(0, 0.15), g.uniform(11.7, 13.9), g.uniform(0.004, 0.017)) for _ in range(60)]
    spots += [(8.15 + g.normal(0, 0.18), 11.45 + g.normal(0, 0.22), g.uniform(0.005, 0.022)) for _ in range(22)]
    spots += [(7.6 + g.normal(0, 0.5), g.uniform(12.0, 15.4), g.uniform(0.004, 0.010)) for _ in range(18)]
    for a, b, e in spots:
        if a > r.u1 - 0.05 or b > r.v1 - 0.05:
            continue
        n = 7 if e < 0.012 else 9
        ring = [(a + e * (1 + 0.12 * g.normal()) * cos(q), b + e * (1 + 0.12 * g.normal()) * sin(q)) for q in np.linspace(0, 2 * pi, n + 1)[:-1]]
        stained(ring, [vec(0.52, 0.24, 0.70) * g.uniform(0.75, 1.25)] * n, 0.0014)


def ceiling(r):
    """Joists that an axe has squared, and over them boards that were washed in lilac once."""
    k, g = r.k, r.r
    n = 7
    for j in range(n):
        v = r.v0 + (r.v1 - r.v0) * (j + 0.5) / n
        deep = g.uniform(0.165, 0.19)
        a, b = (HOUSE.at(u, r.high - deep / 2 + 0.005, v + g.uniform(-0.02, 0.02)) for u in (r.u0 - 0.02, r.u1 + 0.02))
        soot = lambda p: 1 - 0.42 * np.exp(-(((p - HOUSE.at(LANTERN[0], 2.2, LANTERN[1])) @ (p - HOUSE.at(LANTERN[0], 2.2, LANTERN[1]))) / 0.09))
        k.oak.kind = CLEFT
        joist = hewn(k, a, b, g.uniform(0.13, 0.155), deep, SOOTED * vec(0.92, 0.88, 0.88), wave=0.008, cut=0.35, chip=0.016, ends=False, wear=soot)
        splits(k, joist, unit(HOUSE.z * (1 if j % 2 else -1)), np.random.default_rng(j + 90), 2)
    u, k.oak.kind = r.u0, SAWN
    while u < r.u1 - 0.02:
        wide = g.uniform(0.2, 0.3)
        end = r.u1 if r.u1 - u - wide < 0.14 else u + wide
        k.tint(k.oak, on_oak(PALE * 0.62), 0.08)
        us, vs = np.linspace(u + 0.002, end - 0.002, 2), np.linspace(r.v0, r.v1, 27)
        y = r.high + g.uniform(-0.004, 0.004)
        grid = np.array([[HOUSE.at(a, y, b) for b in vs] for a in us])

        def tone(a, b):
            m = float(noise([(a * 2.7, b * 1.6, 2.5)], 5)[0])
            bare = np.clip(m * 1.6 - 0.10, 0, 1)
            smoke = np.exp(-(((a - LANTERN[0]) ** 2 + (b - LANTERN[1]) ** 2) / 0.20))
            return (vec(1, 1, 1) * (1 - bare) + bare * TIMBER * 1.2 / on_oak(PALE * 0.62)) * vec(0.50, 0.49, 0.36) * (0.95 + 0.20 * m) * (1 - 0.6 * smoke)

        sheet(k.oak, grid, np.stack(np.meshgrid(us, -vs, indexing="ij"), -1), k.oak.brush * np.array([[tone(a, b) for b in vs] for a in us]), both=False)
        u = end
    k.tint(k.clay, SOOT, 0.0)
    k.clay.face([HOUSE.at(*q) for q in ((r.u0 - 0.059, r.high + 0.02, r.v0 - 0.059), (r.u1 + 0.059, r.high + 0.02, r.v0 - 0.059), (r.u1 + 0.059, r.high + 0.02, r.v1 + 0.059), (r.u0 - 0.059, r.high + 0.02, r.v1 + 0.059))], -UP, [(0, 0)] * 4)


RAIL = 1.02
POSTS = dict(front=(0.08, 1.72, 3.82), east=(0.09, 1.95, 3.72, 5.20), end=(0.09, 1.10, 3.80), west=(0.10, 1.95, 3.55, 5.21))


def walls(r, side):
    """Lime, a dado that the painter laid on, the line between them, and what eighty years have rubbed off."""
    k, w, g = r.k, r.w[side], r.r
    seed = 20 + list(r.w).index(side)
    wash, dado = on_lime(WASH), on_lime(DADO)
    skin = r.skin[side] = Skin(w.f, seed + 9)

    def tone(x, y):
        p = w.f.at(x, y, 0)
        low, mid, fine = (float(noise([p * s], seed + e)[0]) for e, s in ((0, 0.9), (1, 2.6), (2, 7.0)))
        c = vec(1, 1, 1) * (1 + 0.09 * low + 0.045 * mid + 0.03 * fine)
        # Smoke under the ceiling, and dirt at the floor and in the corners.
        c *= 1 - vec(0.44, 0.50, 0.57) * max(0.0, 1 - (r.high - y) / 0.85) ** 1.2 * (0.9 + 0.5 * mid)
        c *= 1 - vec(0.60, 0.62, 0.66) * max(0.0, 1 - y / 0.52) ** 1.3 * (0.9 + 1.2 * mid)
        c *= 1 - vec(0.13, 0.17, 0.23) * np.exp(-(((y - 1.16) / 0.24) ** 2)) * np.clip(0.75 + 1.3 * mid + 0.5 * low, 0, 1.6)
        c *= 1 - 0.46 * np.exp(-((min(x, w.long - x) / 0.34) ** 2))
        if side == "front":
            # What the candle by the bed has smoked.
            c *= 1 - vec(0.50, 0.54, 0.58) * np.exp(-(((x - 1.72) / (0.13 + 0.16 * max(0, y - 1.5))) ** 2)) * np.clip((y - 1.50) / 0.12, 0, 1) * (0.9 + 0.8 * mid)
        # Hands by the door and bodies by the bed have rubbed it down to older, yellow coats.
        rub = 0.0
        if side == "end":
            rub = 0.9 * np.exp(-(((x - 1.38) / 0.17) ** 2) - ((y - 1.13) / 0.34) ** 2)
        elif side == "west":
            rub = 0.9 * np.exp(-(((x - 3.9) / 0.80) ** 2) - ((y - 0.78) / 0.20) ** 2) + 0.6 * np.exp(-(((x - 1.75) / 0.5) ** 2) - ((y - 0.70) / 0.18) ** 2)
        elif side == "east":
            rub = 0.7 * np.exp(-(((x - 4.5) / 0.38) ** 2) - ((y - 0.86) / 0.18) ** 2) + 0.35 * np.exp(-(((x - 1.9) / 0.9) ** 2) - ((y - 0.55) / 0.22) ** 2)
        else:
            rub = 0.7 * np.exp(-(((x - 2.75) / 0.6) ** 2) - ((y - 0.70) / 0.14) ** 2)
        rub = np.clip(rub * (0.8 + 0.9 * mid) + np.clip(low * 1.5 - 0.72, 0, 0.30), 0, 1)
        under = vec(0.35, 0.295, 0.33) / WASH if y > RAIL else vec(0.235, 0.190, 0.245) / DADO
        c = c * (1 - rub + rub * under)
        # Damp has come through under the eaves, and the drips of the wool have been thrown up on the wall.
        if side == "west":
            edge = y - 1.72 - 0.16 * float(noise([(x * 2.1, 0, 3)], 41)[0]) + 0.5 * ((x - 0.75) / 0.9) ** 2
            c *= 1 - vec(0.22, 0.30, 0.42) * np.clip(edge * 5, 0, 1) * (1 - 0.45 * np.clip(edge * 4 - 0.5, 0, 1))
        for who, a, b, e, h, new in (("east", 0.98, 1.50, 0.30, 0.24, vec(1.12, 1.15, 1.05)), ("west", 4.55, 1.62, 0.34, 0.26, vec(1.10, 1.14, 1.02)), ("end", 1.95, 0.62, 0.24, 0.30, vec(1.24, 1.30, 1.12))):
            if who == side and (b > RAIL) == (y > RAIL):
                c *= 1 + (new - 1) * np.clip((1.25 - hypot((x - a) / e, (y - b) / h) + 0.5 * mid) * 3.0, 0, 1)
        if side == "front":
            c *= 1 - vec(0.34, 0.39, 0.44) * np.exp(-(((x - 1.72 - 0.05 * mid) / (0.17 + 0.18 * max(0, y - 1.6))) ** 2)) * np.clip((y - 1.50) * 1.6, 0, 1)
        if side == "east" and y < RAIL:
            c *= 1 - vec(0.35, 0.50, 0.25) * np.exp(-(((x - 2.25) / 1.0) ** 4) - (y / 0.30) ** 2) * (0.6 + 0.8 * mid)
        return c

    skin.tone = tone

    def panel(x0, x1, y0, y1, base):
        # No side of a triangle is longer than what the baking would cut in two, for a cut beside one that is whole shows as a step in the light.
        # The shadow of the table goes up on the dado there, and has a straight edge.
        sharp = side == "east" and y0 == 0.0
        each = 0.170 if y0 == 0.0 else 0.130
        xs = beside(x0, x1, [(x, 0.090, 0.100 if side == "front" and x == 1.72 else 0.054) for x in POSTS[side]], lambda p: 0.105 if sharp and p < 1.7 else each)
        ys = beside(y0, y1, [(0.062, 0.068), (r.high - 0.245, 0.077)], 0.110 if sharp else each)
        skin.corners += [(x, y) for x in xs for y in ys]
        grid = np.array([[skin.at(x, y) for y in ys] for x in xs])
        uv = np.stack(np.meshgrid(xs, -ys, indexing="ij"), -1)
        k.tint(k.plaster, base, 0.0)
        c = k.plaster.brush * np.array([[tone(x, y) for y in ys] for x in xs])
        here = [e for e in BREACHES[side] if x0 < e[0] < x1 and y0 < e[1] < y1]
        parts = [(0, len(xs) - 1, 0, len(ys) - 1)]
        for e in here:
            a, b, l, h = cells(e, xs, ys)
            parts = [(p, q, lo, hi) for i0, i1, j0, j1 in parts for p, q, lo, hi in (((i0, a, j0, j1), (b, i1, j0, j1), (a, b, j0, l), (a, b, h, j1)) if i0 <= a and b <= i1 else ((i0, i1, j0, j1),)) if q > p and hi > lo]
        for i0, i1, j0, j1 in parts:
            k.plaster.shift = np.zeros(2) + seed * 0.37
            a, b = slice(i0, i1 + 1), slice(j0, j1 + 1)
            if sharp:
                # Cut the other way, along the shadow and not across it.
                sheet(k.plaster, grid[a, b][::-1], uv[a, b][::-1], c[a, b][::-1], both=False, flip=True)
            else:
                sheet(k.plaster, grid[a, b], uv[a, b], c[a, b], both=False)
        for e in here:
            a, b, l, h = cells(e, xs, ys)
            breach(k, skin, e, tone, base, seed * 0.37, xs[a:b + 1], ys[l:h + 1])

    holes = w.gaps
    for lo, hi, base in ((0.0, RAIL, dado), (RAIL, r.high + 0.03, wash)):
        cuts = [0.0, *sorted(x for a, b, c, d in holes for x in (a, b) if c < hi and d > lo), w.long]
        for a, b in zip(cuts, cuts[1:]):
            hole = next((h for h in holes if h[0] < (a + b) / 2 < h[1] and h[2] < hi and h[3] > lo), None)
            if hole is None:
                panel(a, b, lo, hi, base)
            elif hole[3] < hi:
                panel(a, b, hole[3], hi, base)
    for x0, x1, y0, y1, each in FINER[side]:
        # Here the shadows of what hangs there have an edge.
        for lo, hi, base in ((y0, min(y1, RAIL), dado), (max(y0, RAIL), y1, wash)):
            if hi - lo > 0.05:
                xs, ys = np.linspace(x0, x1, round((x1 - x0) / each) + 1), np.linspace(lo, hi, round((hi - lo) / each) + 1)
                k.tint(k.plaster, base, 0.0)
                k.plaster.shift = np.zeros(2) + seed * 0.37
                sheet(k.plaster, np.array([[skin.at(x, y, 0.0011) for y in ys] for x in xs]), np.stack(np.meshgrid(xs, -ys, indexing="ij"), -1), k.plaster.brush * np.array([[tone(x, y) for y in ys] for x in xs]), both=False)
    for a, b in r.clear(side, RAIL - 0.05, RAIL + 0.05):
        # The line has a hand in it: now broader, now thinner, and it runs out to nothing where shoulders go.
        n = max(1, ceil((b - a) / 0.055))
        xs = np.linspace(a, b, n + 1)
        for lo, hi, paint, seed_, most in ((-0.022, 0.016, vec(0.57, 0.50, 0.39), 71, 0.26), (0.030, 0.0385, DEEP, 72, 0.16)):
            left = np.array([np.clip((most + 0.50 - 0.34 * (0.5 + 0.5 * cos(8.3 * x + 1.1 * sin(3 * x) + seed)) - 0.9 * float(noise([(x * 1.7 + seed, 0, 0)], seed_)[0]) - 0.5 * float(noise([(x * 9 + seed, 0, 0)], seed_ + 2)[0])) * 5.0, 0, 1) for x in xs])
            left = np.maximum(left, 0.14 if lo < 0 else 0) * np.array([np.clip(0.80 + 0.9 * float(noise([(x * 13 + seed, 4, 0)], seed_ + 5)[0]), 0.35, 1) for x in xs])
            e = np.array([[min(1, (hi - lo) / 0.030) * (0.0070 * float(noise([(x * 4, q, seed)], 75)[0]) + 0.0062 * float(noise([(x * 15, q, seed)], 76)[0])) for x in xs] for q in (1, 2)])
            mid = (lo + hi) / 2 + (hi - lo) * 0.10 * np.array([float(noise([(x * 5, 3, seed)], seed_)[0]) for x in xs])
            low_, top_ = (mid + (y + q - mid) for y, q in ((lo, e[0]), (hi, e[1])))
            k.tint(k.clay, vec(1, 1, 1), 0.0)
            for j in range(n):
                if left[j] + left[j + 1] < 0.02:
                    continue
                tones = [(paint * (0.35 + 0.65 * left[q]) + (WASH * 0.55 + DADO * 0.25) * 0.65 * (1 - left[q])) * (1 + 0.16 * float(noise([(xs[q] * 5, 9, seed)], seed_)[0])) for q in (j, j + 1, j + 1, j)]
                k.clay.face([skin.at(x, RAIL + y, 0.0026) for x, y in ((xs[j], low_[j]), (xs[j + 1], low_[j + 1]), (xs[j + 1], top_[j + 1]), (xs[j], top_[j]))], w.f.z, [(0, 0)] * 4, tones=tones)
    # Behind it all the dark of the next room's boards. The baking leaves out narrow pieces of the wall that stand half behind a post, and there one
    # looked out into the day.
    k.tint(k.clay, SOOT * 0.6, 0.0)
    cuts = [-0.059, *sorted(x for a, b, c, d in holes for x in (a, b)), w.long + 0.059]
    for a, b in zip(cuts, cuts[1:]):
        hole = next((h for h in holes if h[0] < (a + b) / 2 < h[1]), None)
        for lo, hi in ((-0.05, r.high + 0.05),) if hole is None else ((hole[3], r.high + 0.05),):
            k.clay.face([w.f.at(x, y, -0.0585) for x, y in ((a, lo), (b, lo), (b, hi), (a, hi))], w.f.z, [(0, 0)] * 4)
    for name, x, y in dict(front=(("hole1", 3.60, 0.44),), east=(), end=(("hole7", 2.53, 1.02),), west=(("hole9", 2.72, 0.26),))[side]:
        scar(k, skin, x, y, name)
    if side == "east":
        drops = np.random.default_rng(66)
        for _ in range(40):
            blob(k, skin, drops.normal(2.25, 0.45), 0.15 + abs(drops.normal(0, 0.16)), drops.uniform(0.0018, 0.0062) ** 1.0, STAIN * drops.uniform(0.7, 1.6), 0.0028, 5, flat=drops.uniform(0.5, 1.0), rough=0.25, turn=pi / 2)
    for x in POSTS[side]:
        seam(k, skin, x, r.high - 0.3, g)
    # The timbers. The skirting has been kicked.
    for a, b in r.clear(side, 0.0, 0.14):
        kicked = lambda p: 1 + 0.35 * max(0, float(noise([p * 4], 77)[0]))
        hewn(k, w.f.at(a, 0.062, 0.015), w.f.at(b, 0.062, 0.015), 0.045, 0.135, SOOTED * 1.5, wave=0.004, cut=0.35, chip=0.009, ends=False, wear=kicked)
    k.oak.kind = CLEFT
    beam = hewn(k, w.f.at(0, r.high - 0.245, 0.02), w.f.at(w.long, r.high - 0.245, 0.02), 0.10, 0.15, SOOTED * vec(0.86, 0.84, 0.86), wave=0.006, cut=0.24, chip=0.012, ends=False)
    splits(k, beam, w.f.z, np.random.default_rng(seed + 7), 4)
    for x in POSTS[side]:
        # Two pegs hold every joint.
        for a, b in ((-0.028, 0.018), (0.026, -0.022)):
            k.tint(k.oak, SOOTED * g.uniform(0.7, 1.7), 0.1)
            k.oak.face([w.f.at(x + a + 0.0125 * cos(q), r.high - 0.245 + b + 0.0125 * sin(q), 0.0835) for q in np.linspace(0, 2 * pi, 8)[:-1]], w.f.z, [(0.01 * cos(q), 0.01 * sin(q)) for q in np.linspace(0, 2 * pi, 8)[:-1]])
        lean = g.uniform(-0.012, 0.012)
        candle = w.f.at(1.72, 1.66, 0.1)
        greasy = lambda p: (1 - 0.75 * np.exp(-(((p[0] - candle[0]) ** 2 + (p[2] - candle[2]) ** 2) / 0.02) - ((p[1] - 1.80) / 0.20) ** 2)) * 1 + 0.30 * np.exp(-(((p[1] - 1.15) / 0.40) ** 2)) - 0.25 * max(0, 1 - p[1] / 0.3)
        k.oak.kind = CLEFT
        post = hewn(k, w.f.at(x, 0, 0.022), w.f.at(x + lean, r.high - 0.17, 0.022), g.uniform(0.15, 0.18), 0.115, SOOTED * g.uniform(0.95, 1.35), up=w.f.z, wave=0.007, cut=0.25, chip=0.014, ends=False, wear=greasy)
        if 0.2 < x < w.long - 0.2:
            splits(k, post, w.f.z, np.random.default_rng(int(x * 100) + seed), 3)


def scar(k, skin, x, y, name):
    """Where the coats have come off. What is in the hole is painted, with its depth and its shadows, and the edge is where the picture has it."""
    u, v, w, h = CELLS[name]
    field_ = torn(name)
    wide, high = w * HOLE, h * HOLE

    def deep(a, b):
        i, j = np.clip((a - x) / HOLE + w / 2, 0, w - 1.001), np.clip(h / 2 - (b - y) / HOLE, 0, h - 1.001)
        c, d = i.astype(int), j.astype(int)
        p, q = i - c, j - d
        return (field_[d, c] * (1 - p) + field_[d, c + 1] * p) * (1 - q) + (field_[d + 1, c] * (1 - p) + field_[d + 1, c + 1] * p) * q

    full, rims = contour(deep, (x - wide / 2, x + wide / 2), (max(0.135, y - high / 2), y + high / 2), 0.0125)
    k.art.brush = vec(1, 1, 1)
    for q in full:
        # Long rows are cut, for each corner has a light of its own.
        a, b = min(p[0] for p in q), max(p[0] for p in q)
        n = max(1, round((b - a) / 0.10)) if len(q) == 4 and b - a > 0.02 else 1
        for j in range(n):
            part = q if n == 1 else [(a + (b - a) * (j + e) / n, z) for e, z in ((0, q[0][1]), (1, q[1][1]), (1, q[2][1]), (0, q[3][1]))]
            k.art.face([skin.at(*p, 0.0016) for p in part], skin.z, [(u + w / 2 + (p[0] - x) / HOLE, v + h / 2 - (p[1] - y) / HOLE) for p in part], tones=[vec(1.22, 1.24, 1.42)] * len(part))
    # Cracks go out from it, and some of it still lies on the floor.
    g = np.random.default_rng(int(name[4:]))
    for _ in range(2):
        q = g.uniform(0, 2 * pi)
        crack(k, skin, x + wide * 0.34 * cos(q), y + high * 0.34 * sin(q), q, int(g.uniform(7, 15)), g)
    if y > 1.2:
        return
    crumbs(k, skin, x, wide, g, 40)


# Where the lime has fallen to the laths: x, y, breadth and height, and a seed.
FINER = dict(front=(), west=((0.78, 1.84, 0.90, 1.72, 0.047),), end=((2.60, 3.45, 0.38, 1.80, 0.053),), east=((1.14, 1.84, 1.25, 2.08, 0.058), (2.07, 2.74, 1.25, 2.08, 0.058), (2.92, 3.22, 0.16, 1.40, 0.034), (4.18, 4.72, 0.92, 1.46, 0.052)))
BREACHES = dict(front=(), east=((3.02, 1.70, 0.46, 0.50, 76),), end=(), west=())


def steps(a, b, each=0.105):
    return np.linspace(a, b, max(1, ceil((b - a) / each - 1e-6)) + 1)


def beside(a, b, timbers, each=0.105):
    """From `a` to `b` with corners just outside each of the `timbers` (middle, half its breadth) and others well in behind it: then what is dark
    behind the wood stays there. A third number says how far outside, where a flame stands close."""
    must = sorted({a, b} | {q for c, e, *o in timbers for o in (o[0] if o else 0.054,) for q in (c - e - o, c - e + 0.032, c + e - 0.032, c + e + o) if a + 0.075 < q < b - 0.075})
    return np.unique(np.concatenate([steps(p, q, each(p) if callable(each) else each) for p, q in zip(must, must[1:])]))


def cells(hole, xs, ys):
    """Which corners of a wall the hole lies between: from `xs[i0]` to `xs[i1]`, and from `ys[j0]` to `ys[j1]`."""
    x, y, wide, high, _ = hole
    return (*(int(np.clip(np.searchsorted(v, q) - e, 0, len(v) - 1)) for v, q, e in ((xs, x - wide / 2 - 0.03, 1), (xs, x + wide / 2 + 0.03, 0))), *(int(np.clip(np.searchsorted(v, q) - e, 0, len(v) - 1)) for v, q, e in ((ys, y - high / 2 - 0.03, 1), (ys, y + high / 2 + 0.03, 0))))


def breach(k, skin, hole, tone, base, shift, xs, ys):
    """A hole with the thickness of the lime round it, and in it the daub that holds on here and there, straw, and riven laths. `xs` and `ys`
    are the corners of the wall round it."""
    x, y, wide, high, seed = hole
    g = np.random.default_rng(seed)
    n = 48
    t = np.linspace(0, 2 * pi, n + 1)[:-1] + g.uniform(-0.05, 0.05, n)
    rough = lambda s, e: np.array([float(noise([(cos(q) * s, sin(q) * s, seed * 1.7)], e)[0]) for q in t])
    rad = np.clip(0.84 + 0.36 * rough(1.4, 1) + 0.20 * rough(3.6, 2) + 0.085 * rough(10.0, 3) + 0.06 * rough(23.0, 4), 0.34, 1.0)
    edge = np.stack([x + wide / 2 * rad * np.cos(t), y + high / 2 * rad * np.sin(t)], 1)
    # Halfway between two corners the wall gets one more, for the light.
    xs, ys = (np.sort(np.concatenate([v, (v[1:] + v[:-1]) / 2])) for v in (xs, ys))
    frame = [(a, b) for a in (xs[0], xs[-1]) for b in ys] + [(a, b) for b in (ys[0], ys[-1]) for a in xs[1:-1]]
    turn = lambda p: atan2((p[1] - y) / high, (p[0] - x) / wide) % (2 * pi)
    frame = sorted(frame, key=turn)
    round_ = np.array([atan2(sin(q), cos(q)) % (2 * pi) for q in t])
    order = np.argsort(round_)
    t, rad, edge, round_ = t[order], rad[order], edge[order], round_[order]
    lip = np.array([x, y]) + (edge - (x, y)) * (1 - 0.008 - 0.085 * g.uniform(0, 1, n) ** 2.0)[:, None]
    foot = np.array([x, y]) + (edge - (x, y)) * (1 + g.uniform(0.0, 0.05, n))[:, None]
    fall = np.array([float(noise([(a * 30, b * 30, 0)], 6)[0]) for a, b in edge])
    k.plaster.brush = vec(1, 1, 1)

    def rim(p):
        return vec(1.02, 0.99, 0.95) * (1 + 0.22 * float(noise([(p[0] * 14, p[1] * 14, 3)], 3)[0]))

    def lime(*them):
        k.plaster.shift = np.zeros(2) + shift
        k.plaster.face([skin.at(*p, 0.0016 if e else 0.0) for p, e in them], skin.z, [(p[0], -p[1]) for p, _ in them], tones=[base * tone(*p) * (rim(p) if e else 1.0) for p, e in them])

    i = j = 0
    while i < len(frame) or j < n:
        a, b = frame[i % len(frame)], edge[j % n]
        next_a = turn(frame[(i + 1) % len(frame)]) + 2 * pi * (i + 1 >= len(frame)) if i < len(frame) else 99
        next_b = round_[(j + 1) % n] + 2 * pi * (j + 1 >= n) if j < n else 99
        if next_a <= next_b:
            i += 1
            lime((a, 0), (frame[i % len(frame)], 0), (b, 1))
        else:
            j += 1
            lime((a, 0), (edge[j % n], 1), (b, 1))
    for i in range(n):
        j = (i + 1) % n
        mid = skin.way_in(edge[i], (x, y))
        # Coats of lime, one over the other, and under them the brown daub.
        for (p, zp), (o, zo), c in (((edge, 0.0016), (lip, -0.0095), (WASH * vec(0.86, 0.80, 0.62)) * (1 + 0.50 * fall[i])), ((lip, -0.0095), (foot, -0.036), vec(0.20, 0.155, 0.115) * (1 + 0.60 * fall[i]))):
            m = k.clay if zp > 0 else k.daub
            k.tint(m, c, 0.10)
            m.face([skin.at(*p[i], zp), skin.at(*p[j], zp), skin.at(*o[j], zo), skin.at(*o[i], zo)], mid + skin.z * 0.4, [(t[i], 0), (t[j], 0), (t[j], 0.02), (t[i], 0.02)])
    k.plaster.shift = np.zeros(2)
    # What the lime sat on. It has crumbled most in the middle, and there the laths come out.
    rows = (1.0, 0.78, 0.50, 0.20)
    grid = np.array([[(x, y) + (foot[i % n] - (x, y)) * q for q in rows] for i in range(n + 1)])
    deep = np.array([[np.interp(q, (0.2, 0.5, 0.78, 1.0), (-0.046, -0.043, -0.034, -0.024)) + 0.007 * float(noise([(p[0] * 9, p[1] * 9, seed)], 7)[0]) + 0.003 * float(noise([(p[0] * 41, p[1] * 41, seed)], 8)[0]) for p, q in zip(row, rows)] for row in grid])
    at = np.array([[skin.at(*p, z) for p, z in zip(a, b)] for a, b in zip(grid, deep)])
    c = np.array([[vec(0.30, 0.238, 0.178) * (1 + 0.30 * float(noise([(p[0] * 17, p[1] * 17, seed)], 9)[0])) * np.interp(z, (-0.048, -0.034, -0.016), (0.62, 0.84, 1.10)) for p, z in zip(a, b)] for a, b in zip(grid, deep)])
    dusk = lambda p: 0.42 + 0.44 * np.clip((y + high * 0.46 - p[1]) / (high * 0.45), 0, 1)
    c = c * np.array([[dusk(p) for p in row] for row in grid])[..., None]
    k.tint(k.daub, vec(1, 1, 1), 0)
    sheet(k.daub, at, grid * (1, -1), c, both=False, flip=grid_normals(at)[3, 2] @ skin.z < 0)
    k.tint(k.daub, vec(0.30, 0.22, 0.15) * 0.34, 0)
    k.daub.face([skin.at(*p, z) for p, z in zip(grid[:-1, -1], deep[:-1, -1])], skin.z, [(p[0], -p[1]) for p in grid[:-1, -1]])
    b = y - high / 2 + g.uniform(0.0, 0.03)
    while b < y + high / 2:
        if g.random() < 0.16:
            b += 0.040
            continue
        tilt = g.normal(0, 0.055)
        hit = [edge[i][0] + (edge[(i + 1) % n][0] - edge[i][0]) * (b - edge[i][1]) / (edge[(i + 1) % n][1] - edge[i][1]) for i in range(n) if (edge[i][1] - b) * (edge[(i + 1) % n][1] - b) < 0]
        if len(hit) > 1:
            x0, x1, wide_ = min(hit) - 0.02, max(hit) + 0.02, g.uniform(0.0135, 0.0215)
            m = max(2, round((x1 - x0) / 0.09))
            k.tint(k.oak, vec(0.82, 0.74, 0.62) * g.uniform(0.62, 1.12) * dusk((0, b)), 0.04)
            row = [(x0 + (x1 - x0) * i / m, b + tilt * (i / m - 0.5) * (x1 - x0) + g.normal(0, 0.0024), wide_ * g.uniform(0.8, 1.1)) for i in range(m + 1)]
            for (a0, b0, c0), (a1, b1, c1) in zip(row, row[1:]):
                front = [(a0, b0 - c0 / 2, -0.0215), (a1, b1 - c1 / 2, -0.0215), (a1, b1 + c1 / 2, -0.0205), (a0, b0 + c0 / 2, -0.0205)]
                k.oak.face([skin.at(*p) for p in front], skin.z, [(p[1], p[0]) for p in front])
                for s_, lo in ((1, front[2:]), (-1, front[:2])):
                    q = [*lo, *[(p[0], p[1], -0.038) for p in lo[::-1]]]
                    k.oak.face([skin.at(*p) for p in q], skin.y * s_, [(p[2], p[0]) for p in q])
        b += g.uniform(0.032, 0.046)
    # Clay that was pressed through between them still sits there in lumps, and hides an end here and a middle there.
    for _ in range(3):
        i, q, e = int(g.integers(n)), g.uniform(0.80, 1.0), g.uniform(0.040, 0.065)
        cx, cy = (x, y) + (edge[i] - (x, y)) * q
        ring = [(cx + e * g.uniform(0.75, 1.25) * cos(t_), cy + e * 0.62 * g.uniform(0.75, 1.25) * sin(t_)) for t_ in np.linspace(0, 2 * pi, 8)[:-1]]
        out = [(a, b_) for a, b_ in ring]
        k.tint(k.daub, vec(0.32, 0.256, 0.192) * dusk((cx, cy)) * g.uniform(0.75, 1.1), 0.05)
        for a, b_ in zip(out, out[1:] + out[:1]):
            k.daub.face([skin.at(*a, -0.036), skin.at(*b_, -0.036), skin.at(cx + (b_[0] - cx) * 0.55, cy + (b_[1] - cy) * 0.55, -0.0190), skin.at(cx + (a[0] - cx) * 0.55, cy + (a[1] - cy) * 0.55, -0.0190)], skin.x * ((a[0] + b_[0]) / 2 - cx) / e + skin.y * ((a[1] + b_[1]) / 2 - cy) / e + skin.z, [a, b_, b_, a])
        k.daub.face([skin.at(cx + (a - cx) * 0.55, cy + (b_ - cy) * 0.55, -0.0190) for a, b_ in out], skin.z, out)
    for _ in range(22):
        i, q = int(g.integers(n)), g.uniform(0.45, 1.02)
        p, a = (x, y) + (edge[i] - (x, y)) * q, g.normal(0, 0.7)
        e = np.array([cos(a), sin(a)]) * g.uniform(0.008, 0.024)
        k.tint(k.straw, vec(0.40, 0.31, 0.17), 0.2)
        tube(k.straw, [skin.at(*(p - e), -0.020), skin.at(*p, -0.0085), skin.at(*(p + e), g.uniform(-0.014, 0.003))], 0.0010, 3, ends=False)
    for _ in range(3):
        i = int(g.integers(n))
        crack(k, skin, *edge[i], t[i] + g.normal(0, 0.4), int(g.uniform(6, 14)), g)
    crumbs(k, skin, x, wide, g, 26)


def crumbs(k, skin, x, wide, g, many=34):
    """Some of it still lies on the floor."""
    for _ in range(many):
        a, d, e = x + g.normal(0, wide * 0.34), 0.047 + abs(g.normal(0, 0.045)), g.uniform(0.0025, 0.013) ** 1.0
        k.tint(k.daub, (vec(0.34, 0.25, 0.17) if g.random() < 0.55 else CREAM * 0.8 if g.random() < 0.6 else WASH * 0.7), 0.15)
        o = skin.f.at(a, e * 0.30, d)
        ring = [o + vec(e * cos(t) * g.uniform(0.6, 1.3), -e * 0.25, e * sin(t) * g.uniform(0.6, 1.3)) for t in np.linspace(0, 2 * pi, 6)[:-1]]
        tip = o + vec(g.uniform(-0.3, 0.3) * e, e * 0.45, g.uniform(-0.3, 0.3) * e)
        for a_, b_ in zip(ring, ring[1:] + ring[:1]):
            k.daub.face([a_, b_, tip], (a_ + b_) / 2 - o + UP * e * 0.6, [(0, 0)] * 3)


def crack(k, skin, x, y, turn, n, g, wide=0.0010):
    p = np.array([x, y])
    for j in range(n):
        turn += g.normal(0, 0.45)
        q = p + np.array([cos(turn), sin(turn)]) * g.uniform(0.014, 0.040)
        if not (0.15 < q[1] < 2.05):
            break
        e = np.array([-sin(turn), cos(turn)]) * wide * (1 - 0.7 * j / n)
        k.tint(k.clay, vec(0.115, 0.08, 0.09), 0.15)
        k.clay.face([skin.at(*v, 0.0026) for v in (p - e, q - e, q + e, p + e)], skin.z, [(0, 0)] * 4)
        p = q


def seam(k, skin, x, top, g):
    """Lime and oak never hold together for long: along every post there is a crack, here open and there shut, and some of it has crumbled."""
    for s in (-1, 1):
        y = g.uniform(0.2, 0.5)
        while y < top:
            long = g.uniform(0.10, 0.45)
            n = max(2, round(long / 0.06))
            ys = np.linspace(y, min(top, y + long), n + 1)
            xs = x + s * (0.084 + np.abs(g.normal(0, 0.006, n + 1)))
            wide = g.uniform(0.0006, 0.0018) * np.sin(np.linspace(0.12, pi - 0.12, n + 1)) * g.uniform(0.5, 1.4, n + 1)
            k.tint(k.clay, vec(0.16, 0.12, 0.15), 0.1)
            for a, b, c, d, e, h in zip(xs, xs[1:], ys, ys[1:], wide, wide[1:]):
                k.clay.face([skin.at(a - e, c, 0.0026), skin.at(a + e, c, 0.0026), skin.at(b + h, d, 0.0026), skin.at(b - h, d, 0.0026)], skin.z, [(0, 0)] * 4)
            y += long + g.uniform(0.05, 0.40)


def blob(k, w, x, y, r, colour, z=0.0030, n=9, flat=1.0, rough=0.10, turn=0.0):
    """A dab of paint."""
    k.tint(k.clay, colour, 0.10)
    g = k.r
    pts = []
    for t in np.linspace(0, 2 * pi, n + 1)[:-1]:
        e = r * (1 + g.uniform(-rough, rough))
        a, b = e * cos(t), e * sin(t) * flat
        pts.append((x + a * cos(turn) - b * sin(turn), y + a * sin(turn) + b * cos(turn)))
    k.clay.face([w.at(*p, z) for p in pts], w.z, [(0, 0)] * n)


def leaf(k, w, x, y, long, turn, colour, z=0.0030):
    """A leaf from the picture of leaves, cut out along its edge. The nearer its colour is to that of the wall, the more worn a one is taken."""
    g = k.r
    worn_ = np.clip((colour[2] - LEAF[2] * 1.3) / (WASH[2] * 0.8 - LEAF[2]), 0, 1)
    u0, v0, w_, h_ = CELLS[f"leaf{min(3, int(worn_ * 4 + g.uniform(-0.3, 0.6)) if worn_ > 0.1 else 0)}"]
    bend_, full, side_ = g.uniform(-0.16, 0.16), g.uniform(0.62, 1.12), g.choice((-1, 1))
    c, s = cos(turn), sin(turn)
    half = [(0, 0), (-0.03, 0.14), (0.06, 0.29), (0.22, 0.355), (0.42, 0.32), (0.64, 0.20), (0.84, 0.08), (1.0, 0.0)]
    ring = half + [(a, -b) for a, b in half[-2:0:-1]]
    k.art.brush = vec(1, 1, 1)
    out = [(a * g.uniform(0.96, 1.04), b * full * g.uniform(0.88, 1.10) + bend_ * a * a) for a, b in ring]
    light = float(np.clip(0.9 * colour.mean() / (LEAF.mean() * (1 - worn_) + WASH.mean() * worn_), 0.95, 1.45)) * vec(1.0, 1.0, 1.0)
    k.art.face([w.at(x + long * (a * c - b * s), y + long * (a * s + b * c), z) for a, b in out], w.z, [(u0 + 3 + (w_ - 6) * min(1, max(0, a)), v0 + h_ / 2 - side_ * b / 0.40 * (h_ / 2 - 3)) for a, b in ring], tones=[light * on_wall(w, x, y)] * len(ring))


def on_wall(w, x, y):
    """What the years have done to the wall there, for what is painted on it has had the same."""
    return w.tone(x, y) if hasattr(w, "tone") else vec(1, 1, 1)


def cluster(k, w, x, y, long, turn, which, light=1.0, z=0.0032):
    """A cluster of lilac from the picture, cut out a little outside its flowers."""
    u0, v0, w_, h_ = CELLS[f"spray{which}"]
    g, wide = k.r, long * w_ / h_
    c, s = cos(turn), sin(turn)
    flip = g.choice((-1, 1))
    ring = [(0.0, -0.06), (0.05, -0.20), (0.16, -0.40), (0.32, -0.49), (0.50, -0.43), (0.68, -0.33), (0.85, -0.21), (0.97, -0.09), (1.0, 0.0), (0.97, 0.09), (0.85, 0.21), (0.68, 0.33), (0.50, 0.43), (0.32, 0.49), (0.16, 0.40), (0.05, 0.20), (0.0, 0.06)]
    ring = [(a, b * g.uniform(0.90, 1.0)) for a, b in ring]
    k.art.brush = vec(1, 1, 1)
    k.art.face([w.at(x + long * a * c - wide * b * s, y + long * a * s + wide * b * c, z) for a, b in ring], w.z, [(u0 + w_ / 2 - flip * b * (w_ - 6), v0 + h_ - 3 - a * (h_ - 6)) for a, b in ring], tones=[light * on_wall(w, x + long * a * c - wide * b * s, y + long * a * s + wide * b * c) for a, b in ring])


def spray(k, w, x, y, long, wide, turn, z=0.0032, count=34, fade=None):
    """A cluster of lilac, dab by dab with the tip of the brush: the dark ones first. `fade` tells what the years have left of each."""
    g = k.r
    c, s = cos(turn), sin(turn)
    tones = (vec(0.15, 0.08, 0.33), vec(0.27, 0.16, 0.52), vec(0.45, 0.32, 0.72), vec(0.70, 0.60, 0.88))
    for j in range(count):
        t = g.uniform(0, 1) ** 0.85
        half = wide / 2 * sin(pi * min(1, t * 0.82 + 0.14)) ** 0.8 * (1 - 0.45 * t)
        a, b = t * long, g.normal(0, 0.52) * half
        p, q = x + a * c - b * s, y + a * s + b * c
        tone = tones[min(3, max(0, int(j / count * 4 + g.uniform(-0.5, 0.7))))]
        tone = tone if fade is None else fade(p, q, tone)
        if tone is not None:
            blob(k, w, p, q, g.uniform(0.0048, 0.0088), tone, z + 0.0003 * (j % 4), 5, flat=g.uniform(0.6, 1.0), rough=0.28, turn=g.uniform(0, 3))


def branches(r):
    """Lilac along the line, in the hand that painted the vine in the other rooms: a thin brush, and never much on it. It goes as far as the
    painter could be bothered, and where people have gone by it has worn off."""
    k, g = r.k, r.r
    for side, x0, x1, start in (("east", 2.10, 3.62, 0.4), ("end", 1.35 + 1.25, 3.68, 0.0)):
        w = r.skin[side]
        y0 = RAIL + 0.150
        way = lambda x: y0 + 0.055 * sin(x * 3.3 + start) + 0.022 * sin(x * 8.3 + start * 2) + 0.006 * sin(x * 23)
        worn = lambda x, y: float(noise([(x * 1.9, y * 3.0, start)], 61)[0]) * 1.1 + 0.35 * float(noise([(x * 9, y * 9, start)], 62)[0])
        old = lambda c, x, y: c * (1 - thin(x, y)) + WASH * vec(0.95, 0.92, 0.86) * thin(x, y)
        thin = lambda x, y: float(np.clip(0.27 + 0.75 * worn(x, y), 0.08, 0.80))
        n = ceil((x1 - x0) / 0.038)
        xs = np.linspace(x0, x1, n + 1)
        thick = [0.0042 * g.uniform(0.35, 1.25) for _ in xs]
        for a, b, p, q in zip(xs, xs[1:], thick, thick[1:]):
            if worn(a, way(a)) > 0.30 or g.random() < 0.04:
                continue
            k.tint(k.clay, old(BARK, a, way(a)), 0.05)
            k.clay.face([w.at(x, way(x) + e, 0.0027) for x, e in ((a, -p), (b, -q), (b, q), (a, p))], w.z, [(0, 0)] * 4)
        x, up = x0 + 0.04, 1
        while x < x1 - 0.05:
            y = way(x)
            if worn(x, y) < 0.34:
                kind = g.random()
                lean = up * g.uniform(0.45, 1.5)
                # Nobody paints pale on the dado: what would hang down over the line goes up instead.
                if kind >= 0.60 and y - 0.20 * abs(sin(lean)) < RAIL + 0.06:
                    lean = abs(lean)
                if kind < 0.60:
                    leaf(k, w, x, y, g.uniform(0.038, 0.085), lean, old(LEAF, x, y) * g.uniform(0.85, 1.2))
                    if g.random() < 0.4:
                        leaf(k, w, x + 0.012, way(x + 0.012), g.uniform(0.035, 0.06), -lean * g.uniform(0.5, 1.1), old(LEAF, x, y) * g.uniform(0.85, 1.2))
                elif kind < 0.92:
                    long = g.uniform(0.09, 0.19)
                    stem = (x + 0.035 * cos(lean), y + 0.035 * sin(lean))
                    k.tint(k.clay, old(BARK, x, y), 0.05)
                    d = vec(-sin(lean), cos(lean), 0) * 0.0016
                    k.clay.face([w.at(x - d[0], y - d[1], 0.0028), w.at(stem[0] - d[0], stem[1] - d[1], 0.0028), w.at(stem[0] + d[0], stem[1] + d[1], 0.0028), w.at(x + d[0], y + d[1], 0.0028)], w.z, [(0, 0)] * 4)
                    cluster(k, w, *stem, long, lean, 1)
            up = -up if g.random() < 0.75 else up
            x += g.uniform(0.03, 0.15)


def stroke(k, w, points, wide, colour, z=0.0027, gaps=0.0):
    """One pull of the brush along some places, which are (x, y) on a wall. `colour` is a colour, or tells it for each place."""
    p = np.asarray(points, float)
    t = np.gradient(p, axis=0)
    t /= np.maximum(np.linalg.norm(t, axis=1, keepdims=True), 1e-9)
    e = np.stack([-t[:, 1], t[:, 0]], 1) * np.broadcast_to(np.asarray(wide, float), len(p))[:, None] / 2
    k.tint(k.clay, vec(1, 1, 1), 0.0)
    tone = [colour(*q) if callable(colour) else colour for q in p]
    for j in range(len(p) - 1):
        if k.r.random() < gaps or tone[j] is None or tone[j + 1] is None:
            continue
        k.clay.face([w.at(*q, z) for q in (p[j] - e[j], p[j + 1] - e[j + 1], p[j + 1] + e[j + 1], p[j] + e[j])], w.z, [(0, 0)] * 4, tones=[tone[j], tone[j + 1], tone[j + 1], tone[j]])


def bough(r):
    """By the bed the painter began something larger: a whole branch of lilac that grows out of the dado. Two of its clusters were finished. The
    rest is there in charcoal, as it was drawn before the money was gone."""
    k, g, w = r.k, np.random.default_rng(77), r.skin["west"]
    thin = lambda x, y: float(np.clip(0.18 + 0.60 * float(noise([(x * 2.3, y * 2.3, 1.0)], 63)[0]) + 0.35 * float(noise([(x * 10, y * 10, 1.0)], 64)[0]), 0.04, 0.85))
    old = lambda c: lambda x, y: c * (1 - thin(x, y)) + WASH * vec(0.95, 0.92, 0.86) * thin(x, y)
    coal = lambda x, y: vec(0.13, 0.115, 0.13) * (1 - 1.2 * thin(x, y)) + WASH * vec(0.95, 0.92, 0.86) * min(1, 1.2 * thin(x, y)) if thin(x, y) < 0.62 else None
    trunk = bend([(2.36, RAIL + 0.03, 0), (2.40, 1.18, 0), (2.50, 1.32, 0), (2.57, 1.47, 0), (2.70, 1.60, 0), (2.83, 1.70, 0)], 4)[:, :2]
    n = len(trunk)
    stroke(k, w, trunk[:14], np.linspace(0.021, 0.012, 14), old(BARK * 1.5))
    stroke(k, w, trunk[1:14] + (0.004, 0.001), np.linspace(0.006, 0.003, 13), old(BARK * 2.8), 0.0031, 0.15)
    for d in (-0.0045, 0.0045):
        stroke(k, w, trunk[13:] + (-d, d), 0.0020, coal, gaps=0.08)
    arms = (((2.41, 1.20), (2.33, 1.30), (2.24, 1.36), True, 0.15, 2.35), ((2.51, 1.335), (2.63, 1.37), (2.73, 1.45), True, 0.19, 0.75), ((2.56, 1.45), (2.50, 1.56), (2.47, 1.66), False, 0.16, 1.75), ((2.70, 1.60), (2.83, 1.59), (2.95, 1.63), False, 0.17, 0.35), ((2.80, 1.68), (2.86, 1.78), (2.89, 1.86), False, 0.13, 1.25))
    for a, b, c, done, long, q in arms:
        way = bend([(*a, 0), (*b, 0), (*c, 0)], 5)[:, :2]
        if done:
            stroke(k, w, way, np.linspace(0.010, 0.005, len(way)), old(BARK * 1.5))
        else:
            stroke(k, w, way, 0.0022, coal, gaps=0.08)
        for j in (3, 6, 8):
            for side in (1, -1):
                turn = q + side * g.uniform(0.7, 1.3)
                size_ = g.uniform(0.055, 0.095)
                x, y = way[j]
                if done and g.random() < 0.85:
                    leaf(k, w, x, y, size_, turn, old(LEAF)(x, y) * g.uniform(0.8, 1.25))
                elif g.random() < 0.75:
                    # A leaf in four lines of charcoal.
                    half = [(0, 0), (0.02, 0.20), (0.18, 0.34), (0.42, 0.31), (0.72, 0.16), (1.0, 0.0)]
                    for e in (1, -1):
                        stroke(k, w, [(x + size_ * (u * cos(turn) - v * e * sin(turn)), y + size_ * (u * sin(turn) + v * e * cos(turn))) for u, v in half], 0.0019, coal, gaps=0.08)
        x, y = way[-1]
        if done:
            cluster(k, w, x, y, long, q, 0)
        else:
            # Where the flowers were to be there is an outline, drawn twice.
            for e in (1.0, 0.86):
                out = [(t, side * long * 0.27 * e * sin(pi * min(1, t * 0.82 + 0.14)) ** 0.8 * (1 - 0.35 * t) * (1 + 0.14 * sin(17 * t + 3 * side))) for side, ts in ((1, np.linspace(0, 1, 9)), (-1, np.linspace(1, 0, 9))) for t in ts]
                stroke(k, w, [(x + t * long * cos(q) - v * sin(q), y + t * long * sin(q) + v * cos(q)) for t, v in out], 0.0021, coal, gaps=0.10)


def window(r):
    """What the painter made of the wall to the north, and the curtain that hangs there for the sake of order."""
    k, w = r.k, r.w["front"]
    x0, x1, y0, y1 = 2.00, 3.52, 1.005, 2.065
    u0, v0, wide, high = CELLS["window"]
    m = k.art
    m.brush = vec(1, 1, 1)
    # The wash round it is left out: the shutters end where they end.
    xs, ys = [q / 640 for q in (4, 60, 119, 138, 200, 260, 320, 380, 440, 502, 521, 580, 636)], [1 - q / 448 for q in (443, 401, 350, 300, 250, 200, 150, 100, 50, 11)]
    there = lambda i, j: 0 <= i < len(xs) - 1 and 0 <= j < len(ys) - 1 and not (j == 0 and not 119 / 640 - 1e-6 < xs[i] < 521 / 640 - 1e-6)

    def rough_(q, e):
        """How far in from its edge the paint ends here: a brush went along there, and some of it has come off."""
        n = float(noise([(q * 9, e, 0)], 81)[0]), float(noise([(q * 38, e, 0)], 82)[0])
        return 0.0034 + 0.0007 * n[0] + 0.0010 * n[1]

    for i in range(len(xs) - 1):
        for j in range(len(ys) - 1):
            if not there(i, j):
                continue
            a, b, c, d = xs[i], xs[i + 1], ys[j], ys[j + 1]
            free = [not there(i, j - 1), not there(i + 1, j), not there(i, j + 1), not there(i - 1, j)]
            ring, corners = [], [(a, c), (b, c), (b, d), (a, d)]

            def moved(s, t):
                u, v = s, t
                if free[0] and abs(t - c) < 1e-9:
                    v += rough_(s, 1) * 640 / 448
                if free[2] and abs(t - d) < 1e-9:
                    v -= rough_(s, 2) * 640 / 448
                if free[3] and abs(s - a) < 1e-9:
                    u += rough_(t, 3)
                if free[1] and abs(s - b) < 1e-9:
                    u -= rough_(t, 4)
                return u, v

            # The ring starts in a corner that is not at the edge, and then no part of it is turned inside out.
            first = next((q for q in range(4) if not free[q] and not free[q - 1]), 0)
            for q in range(first, first + 4):
                p, e = corners[q % 4], corners[(q + 1) % 4]
                n = 7 if free[q % 4] else 1
                ring += [moved(p[0] + (e[0] - p[0]) * h / n, p[1] + (e[1] - p[1]) * h / n) for h in range(n)]
            m.face([r.skin["front"].at(x0 + (x1 - x0) * s, y0 + (y1 - y0) * t, 0.0030) for s, t in ring], w.f.z, [(u0 + 2 + (wide - 4) * s, v0 + 2 + (high - 4) * (1 - t)) for s, t in ring])
    # A cord from nail to nail, and the curtain pushed to the side of it.
    k.tint(k.rope_batch, vec(0.60, 0.50, 0.36), 0.04)
    tube(k.rope_batch, [w.f.at(x, 2.085 - 0.040 * (1 - ((x - 2.76) / 0.86) ** 2), 0.070) for x in np.linspace(1.90, 3.62, 15)], 0.0042, 5, ends=False)
    for x, e in ((1.90, -1), (3.62, 1)):
        k.tint(k.iron, vec(1.7, 1.4, 1.2), 0.05)
        tube(k.iron, [w.f.at(x, 2.080, 0.0), w.f.at(x, 2.092, 0.080), w.f.at(x, 2.098, 0.086)], [0.005, 0.0042, 0.006], 5)
        k.tint(k.rope_batch, vec(0.60, 0.50, 0.36), 0.04)
        for j in range(3):
            tube(k.rope_batch, [w.f.at(x + 0.008 * cos(t), 2.088 + 0.008 * sin(t), 0.058 + 0.007 * j) for t in np.linspace(0, 2 * pi, 8)], 0.0036, 4, ends=False)
        tube(k.rope_batch, [w.f.at(x, 2.080, 0.070), w.f.at(x + 0.010 * e, 2.03, 0.072), w.f.at(x + 0.004 * e, 1.965, 0.066)], 0.0034, 4)
    curtain(k, w, 3.17, 3.54, 2.085, 0.93, 0.075)


def curtain(k, w, x0, x1, top, foot, z):
    """An old sheet, sewn round a cord, and pushed aside so that one sees out of the window that is not there."""
    g = np.random.default_rng(51)
    n, rows = 33, 13
    s = np.linspace(0, 1, n)
    # Folds as they come: two broad ones, and some narrow.
    turn_ = 2 * pi * (4.0 * s + 0.55 * np.sin(5.2 * s + 0.4) + 0.14 * np.sin(13 * s))
    sway = lambda i, t: (0.046 + 0.016 * sin(7 * s[i] + 2)) * sin(turn_[i] + 0.5 * t) * (0.75 + 0.55 * t)
    sag = lambda x: top - 0.040 * (1 - ((x - 2.76) / 0.86) ** 2)
    p = np.array([[w.f.at(x0 + (x1 - x0) * a + 0.016 * sin(11 * a) + 0.05 * b * (a - 0.5), sag(x0 + (x1 - x0) * a) + (foot - top) * b, z + sway(i, b) + 0.012 * sin(7 * b + 9 * a) * b) for b in np.linspace(0, 1, rows)] for i, a in enumerate(s)])
    wide = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p[:, 0], axis=0), axis=1))])
    drop = (top - foot) * (1 + 0.030 * np.sin(wide * 4.1) + 0.012 * np.sin(wide * 13))
    rest = np.array([[vec(wide[i], drop[i] * b, 0) for b in np.linspace(0, 1, rows)] for i in range(n)])
    pins = np.zeros((n, rows), bool)
    pins[:, 0] = True
    p = hang(p, (before(w.f.at(0, 0, 0.012), w.f.z),), pins, rest, steps=75, rounds=6, stiff=(1, 0.30, 0.03))
    out_ = (p - w.f.at(0, 0, 0)) @ w.f.z
    fade = np.array([[1 - 0.16 * b + 0.16 * float(noise([(a * 5, b * 4, 1)], 3)[0]) - 0.20 * (b > 0.97) - 0.10 * (b < 0.08) for b in np.linspace(0, 1, rows)] for a in s])[..., None]
    # Little light comes into the folds.
    fade = fade * (0.52 + 0.55 * np.clip((out_ - 0.015) / 0.090, 0, 1))[..., None]
    k.tint(k.linen, vec(0.53, 0.475, 0.38), 0.0)
    band = np.ones((n - 1, rows - 1, 3))
    # Pieces have been let in, of other cloth.
    band[15:23, -6:-3] = vec(0.78, 0.86, 1.08)
    band[3:9, 3:6] = vec(1.18, 1.14, 1.06)
    sheet(k.linen, p, np.stack([rest[..., 0], -rest[..., 1]], -1), k.linen.brush * fade, 0.003, by_face=band)
    for i in range(0, n, 2):
        # The stitches round the cord, and the threads that hang from the hem.
        q = p[i, 0]
        k.tint(k.linen, vec(0.42, 0.37, 0.29), 0.1)
        tube(k.linen, [q - UP * 0.012 + w.f.z * 0.004, q + UP * 0.008 + w.f.z * 0.005, q + UP * 0.007 - w.f.z * 0.006], 0.0014, 3, ends=False)
        q = p[i, -1]
        tube(k.linen, [q, q - UP * g.uniform(0.005, 0.022) + w.f.x * g.uniform(-0.006, 0.006)], 0.0007, 3, ends=False)


STRAP = vec(0.34, 0.26, 0.17)


def bed(r):
    """A broad oak bed with ropes under straw. The sheet has been pulled up by somebody who was in a hurry to be gone."""
    k, g = r.k, r.r
    u0, u1, v0, v1 = BED
    oak = vec(0.90, 0.76, 0.58)
    wide, long, rail = u1 - u0, v1 - v0, 0.43
    f = place(u0, 0, v0)
    for x, z, high in ((0.05, 0.05, 1.22), (wide - 0.05, 0.05, 1.24), (0.05, long - 0.05, 0.66), (wide - 0.05, long - 0.05, 0.65)):
        hewn(k, f.at(x, 0, z), f.at(x, high, z), 0.088, 0.088, oak * 0.85, up=f.x, wave=0.003, cut=0.3, chip=0.012)
        # Its edges have been taken off, and hands have polished what was left.
        low_, top_ = ([f.at(x + e * cos(q), high + y, z + e * sin(q)) for q in np.linspace(0, 2 * pi, 9)[:-1] + pi / 8] for e, y in ((0.0455, -0.006), (0.033, 0.010)))
        k.tint(k.oak, oak * 1.0, 0.04)
        for a, b, c, d in zip(low_, low_[1:] + low_[:1], top_[1:] + top_[:1], top_):
            k.oak.face([a, b, c, d], unit((a + b) / 2 - f.at(x, high, z)) + UP * 0.7, [(0, 0), (0.035, 0), (0.030, 0.02), (0, 0.02)])
        k.tint(k.oak, oak * 0.92, 0.04)
        k.oak.face(top_, UP, [((p - top_[0]) @ f.x * 0.5, (p - top_[0]) @ f.z * 0.5) for p in top_])
    for x in (0.05, wide - 0.05):
        hewn(k, f.at(x, rail - 0.09, 0.08), f.at(x, rail - 0.09, long - 0.08), 0.045, 0.19, oak * 0.95, wave=0.003, cut=0.4, chip=0.008, ends=False)
    hewn(k, f.at(0.08, rail - 0.09, long - 0.05), f.at(wide - 0.08, rail - 0.09, long - 0.05), 0.045, 0.19, oak * 0.95, wave=0.003, cut=0.4, chip=0.008, ends=False)
    # The board at the foot, and the painted one at the head under a cap that is worn.
    board(k, f, (0.085, wide - 0.085), (0.405, 0.595), (long - 0.068, long - 0.032), oak, 0, parts=4)
    head, low = 1.06, 0.56
    u, v, w_, h_ = CELLS["head"]
    m = k.art
    m.brush = vec(1, 1, 1)
    board(k, f, (0.085, wide - 0.085), (low - 0.06, head), (0.030, 0.052), oak * 0.8, 0, parts=3)
    for j in range(8):
        a, b = j / 8, (j + 1) / 8
        for c in range(3):
            lo, hi = c / 3, (c + 1) / 3
            pts = [(a, lo), (b, lo), (b, hi), (a, hi)]
            m.face([f.at(0.10 + (wide - 0.20) * s, low + (head - low - 0.01) * t, 0.0535) for s, t in pts], f.z, [(u + 2 + (w_ - 4) * s, v + 2 + (h_ - 4) * (1 - t)) for s, t in pts])
    hewn(k, f.at(0.07, head + 0.025, 0.045), f.at(wide - 0.07, head + 0.025, 0.045), 0.06, 0.055, oak * 1.05, wave=0.003, cut=0.3, chip=0.012, ends=False)
    k.solid(f, (0, wide), (0, long), (0, 0.66))
    # Straw in ticking, and a sheet drawn over it.
    lo, hi = f.at(0.085, 0.36, 0.10), f.at(wide - 0.085, 0.575, long - 0.08)
    lie = [box(np.minimum(lo, hi), np.maximum(lo, hi), 0.075), ]
    n = (35, 46)
    xs, zs = np.linspace(0.06, wide - 0.06, n[0]), np.linspace(0.085, long - 0.075, n[1])

    def top(x, z):
        s, t = (x - 0.06) / (wide - 0.12), (z - 0.085) / (long - 0.16)
        edge = np.maximum(0, 1 - np.abs(2 * s - 1) ** 7) ** 0.45 * np.maximum(0, 1 - np.abs(2 * t - 1) ** 11) ** 0.45
        # Two have lain here, and the straw remembers.
        dip = 0.028 * np.exp(-(((s - 0.30) / 0.16) ** 2) - ((t - 0.50) / 0.30) ** 2) + 0.040 * np.exp(-(((s - 0.70) / 0.16) ** 2) - ((t - 0.48) / 0.32) ** 2)
        return 0.44 + 0.158 * edge - dip * 1.75 * edge

    k.tint(k.linen, vec(0.60, 0.55, 0.44), 0.0)
    # Under the blanket nobody sees it.
    plain = np.array([[f.at(x, float(top(x, z)), z) for z in np.linspace(0.84, zs[-1], 12)] for x in np.linspace(xs[0], xs[-1], 15)])
    sheet(k.linen, plain, lengths(plain), k.linen.brush, both=False, flip=True)
    # Where it is seen there is more of it than bed. It was tucked in all round in a hurry, and it has gone into creases.
    fine = np.linspace(xs[0], xs[-1], 400)
    run = np.concatenate([[0], np.cumsum(np.hypot(np.diff(fine), np.diff(top(fine, 0.5))))])
    ss, vs = np.linspace(0, run[-1], 42), np.linspace(zs[0], 0.86, 26)
    X, Z = np.meshgrid(np.interp(ss, run, fine), vs, indexing="ij")
    ruck, q = np.zeros(X.shape), np.random.default_rng(5)
    for _ in range(18):
        a, b, t, l, w = q.uniform(0.05, wide - 0.05), q.uniform(0.1, 0.85), q.uniform(0, pi), q.uniform(0.08, 0.30), q.uniform(0.018, 0.032)
        u = (X - a) * cos(t) + (Z - b) * sin(t)
        ruck = np.maximum(ruck, q.uniform(0.5, 1.3) * np.exp(-(((-(X - a) * sin(t) + (Z - b) * cos(t) + q.normal(0, 0.8) * u * u) / w) ** 2) - (u / l) ** 4))
    ruck[0] = ruck[-1] = 0
    held = np.zeros(X.shape, bool)
    held[0] = held[-1] = held[:, 0] = held[:, -1] = True
    tick = np.stack([X, top(X, Z) + 0.004 + 0.03 * ruck, Z], -1)
    loom = np.stack([*np.meshgrid(ss * 1.06, [0.0], (vs - vs[0]) * 1.10, indexing="ij")], -1)[:, 0]
    bolster = lambda p: (p[..., 1] - top(np.clip(p[..., 0], xs[0], xs[-1]), np.clip(p[..., 2], zs[0], zs[-1])), np.broadcast_to(UP, p.shape))
    tick = hang(tick, (bolster,), pins=held, rest=loom, steps=140, rounds=10, stiff=(1, 0.45, 0.01), damp=0.95, thick=0.002, rub=0.95)
    deep = np.array([[np.mean([tick[min(41, max(0, i + a)), min(25, max(0, j + b)), 1] for a in (-2, 0, 2) for b in (-2, 0, 2)]) - tick[i, j, 1] for j in range(26)] for i in range(42)])
    tick = tick[..., :1] * f.x + tick[..., 1:2] * f.y + tick[..., 2:] * f.z + f.o
    sheet(k.linen, tick, loom[..., (0, 2)], k.linen.brush * np.clip(1 - 7 * deep, 0.66, 1.10)[..., None], both=False, flip=True)
    lying = lambda p: (p[..., 1] - heights(p), np.broadcast_to(UP, p.shape))
    grid_y = np.array([[float(top(x, z)) for z in zs] for x in xs])

    def heights(p):
        x, z = np.clip((p - f.o) @ f.x, xs[0], xs[-1]), np.clip((p - f.o) @ f.z, zs[0], zs[-1])
        a, b = (x - xs[0]) / (xs[1] - xs[0]), (z - zs[0]) / (zs[1] - zs[0])
        i, j = np.minimum(a.astype(int), n[0] - 2), np.minimum(b.astype(int), n[1] - 2)
        a, b = a - i, b - j
        y = grid_y[i, j] * (1 - a) * (1 - b) + grid_y[i + 1, j] * a * (1 - b) + grid_y[i, j + 1] * (1 - a) * b + grid_y[i + 1, j + 1] * a * b
        inside = ((p - f.o) @ f.x > 0.03) & ((p - f.o) @ f.x < wide - 0.03) & ((p - f.o) @ f.z > 0.05) & ((p - f.o) @ f.z < long - 0.05)
        return np.where(inside, y, -9.0)

    # A bolster across, and on it a pillow with the dent of a head.
    k.tint(k.linen, vec(0.53, 0.495, 0.425), 0.0)
    pillow(k.linen, f.on(wide / 2, 0.545, 0.215, turn=1.2), wide - 0.02, 0.42, 0.125, 3, (38, 18), flat=0.8, thick=0.055)
    tilt = next(q for q in (17, -17) if f.on(0, 0, 0, pitch=q).at(0, 0, -1)[1] > f.o[1])
    k.tint(k.linen, vec(0.66, 0.630, 0.560), 0.0)
    rest_ = f.on(wide * 0.60, 0.650, 0.365, turn=-9, pitch=tilt)
    mark = rest_.at(-0.05, 0.10, 0.09)
    stain = lambda p: 1 - (1 - vec(0.72, 0.50, 1.02)) * np.exp(-(np.linalg.norm(p - mark, axis=-1) / 0.085) ** 2)[..., None] * 0.8
    cushion(k.linen, rest_, 0.64, 0.44, 0.130, 6, dents=((0.03, -0.01, 0.14, 0.062), (-0.19, 0.06, 0.08, 0.02)), n=(32, 24), ears=0.022, stain=stain, limp=1.9)
    blankets(k, f, wide, long, lying)


def blankets(k, f, wide, long, lying):
    """A woollen blanket with stripes, over a sheet that is turned down on it. It hangs to the floor on the side where one gets out."""
    rails = box(np.minimum(f.at(0.02, 0.0, 0.02), f.at(wide - 0.02, 0, long - 0.02)) + UP * 0.0, np.maximum(f.at(0.02, 0, 0.02), f.at(wide - 0.02, 0, long - 0.02)) + UP * 0.425, 0.012)
    foot = box(np.minimum(f.at(0.0, 0, long - 0.10), f.at(wide, 0, long)), np.maximum(f.at(0.0, 0, long - 0.10), f.at(wide, 0, long)) + UP * 0.67, 0.012)
    g = np.random.default_rng(23)
    nx, nz = 39, 40
    x = np.linspace(0.10, wide + 0.26, nx)
    z = np.linspace(0.66, long - 0.06, nz)
    lump = lambda a, b: 0.075 * float(noise([(a * 3.1, 1.0, b * 2.6)], 31)[0]) + 0.05 * float(noise([(a * 8, 1.0, b * 7)], 32)[0])
    # It was drawn up askew: there is more cloth than bed.
    p = np.array([[f.at(a + 0.05 * (b - 1.2) * 0.6, 0.72 + lump(a, b), b + 0.13 * (a / wide - 0.3) * (1 - (b - 0.66) / 1.4)) for b in z] for a in x])
    rest = np.array([[vec(a * 1.11, 0, b * 1.16) for b in z] for a in x])
    hit = (lying, rails, foot, over(0.0))
    p = hang(p, hit, rest=rest, steps=130, rounds=8, thick=0.010, stiff=(1.0, 0.5, 0.10), rub=0.35)
    # Over the side it goes down in folds, deeper the further they are from the bed.
    fall_ = np.clip((0.55 + f.o[1] - p[..., 1]) / 0.32, 0, 1) * np.clip(((p - f.o) @ f.x - wide * 0.8) / 0.1, 0, 1)
    wave_ = np.array([0.5 + 0.5 * sin(2 * pi * b / 0.40 + 2.3 * sin(2.6 * b + 0.9) + 0.6) * (0.55 + 0.45 * sin(3.7 * b + 1.0)) for b in z]) ** 1.2
    p = p + f.x * (0.052 * fall_ * wave_[None])[..., None] + f.z * (0.016 * fall_ * np.gradient(wave_)[None] * 3)[..., None]
    # Wool that has been sat on and pulled at lies in long soft creases.
    n_ = grid_normals(p)
    n_ = n_ * np.sign((n_ @ UP).mean())
    bent = np.array([[0.011 * max(0, 1 - abs(float(noise([(a * 2.6 + b * 1.9, 2.0, b * 1.5 - a * 0.7)], 77)[0])) / 0.20) + 0.007 * max(0, 1 - abs(float(noise([(a * 1.7 - b * 4.1, 7.0, b * 1.9 + a * 2.2)], 78)[0])) / 0.16) for b in z] for a in x])
    p = p + n_ * bent[..., None]
    # Within the boards at the foot, as far as it lies on the bed.
    over_ = np.maximum(0, (p - f.o) @ f.z - (long - 0.084)) * ((p - f.o) @ f.x < wide - 0.004) * (p[..., 1] - f.o[1] < 0.63)
    p = p - f.z * over_[..., None]
    k.tint(k.lilwool, vec(0.34, 0.25, 0.50), 0.0)
    ground, band, thin = vec(1, 1, 1), vec(1.62, 1.80, 1.02), vec(0.40, 0.33, 0.52)
    rows = []
    for j in range(nz - 1):
        t = nz - 2 - j
        rows.append(band if t % 14 in (3, 4, 5) else thin if t % 14 in (1, 7) else ground)
    faces = np.broadcast_to(np.array(rows)[None], (nx - 1, nz - 1, 3)).copy()
    # Two places where it has been darned with what there was.
    faces[31:33, 11:14] = faces[31:33, 11:14] * 0.5 + vec(1.45, 1.40, 1.00) * 0.5
    dirt = np.array([[(0.90 + 20 * bent[i, j]) * (1 + 0.16 * float(noise([(a * 3, 0, b * 3)], 6)[0]) + 0.10 * float(noise([(a * 9, 1, b * 9)], 7)[0]) - 0.22 * max(0, (a - wide) / 0.26) - 0.14 * max(0, 1 - (b - 0.66) / 0.10)) for j, b in enumerate(z)] for i, a in enumerate(x)])[..., None]
    sheet(k.lilwool, p, rest[..., (0, 2)], k.lilwool.brush * dirt, 0.010, by_face=faces, flip=True)
    up_ = grid_normals(p)
    up_ = up_ * np.sign((up_ @ UP).mean())
    bit = p[23:29, 22:28] + up_[23:29, 22:28] * 0.0045
    mid = bit.mean((0, 1))
    bit = bit + (bit - mid) * 0.05 * g.normal(0, 1, (6, 6, 1))
    k.tint(k.lilwool, vec(0.215, 0.165, 0.235), 0.0)
    worn_ = np.array([[1 + 0.12 * sin(7 * i + 3 * j) - 0.42 * (i in (0, 5) or j in (0, 5)) for j in range(6)] for i in range(6)])[..., None]
    sheet(k.lilwool, bit, rest[23:29, 22:28][..., (2, 0)] * 1.35, k.lilwool.brush * worn_, 0.005, flip=True)
    # Whoever sewed them on had thick thread and no patience.
    for i0, i1, j0, j1 in ((23, 28, 22, 27), (31, 33, 11, 14)):
        round_ = [(i, j0) for i in range(i0, i1)] + [(i1, j) for j in range(j0, j1)] + [(i, j1) for i in range(i1, i0, -1)] + [(i0, j) for j in range(j1, j0, -1)]
        mid = p[(i0 + i1) // 2, (j0 + j1) // 2]
        for q, (i, j) in enumerate(round_):
            i2, j2 = round_[(q + 1) % len(round_)]
            for t in (0.5,):
                e = p[i, j] + (p[i2, j2] - p[i, j]) * (t + g.uniform(-0.12, 0.12)) + up_[i, j] * 0.006
                d = unit(mid - e) * g.uniform(0.005, 0.010) + unit(p[i2, j2] - p[i, j]) * g.uniform(0.001, 0.005)
                k.tint(k.lilwool, vec(0.95, 0.86, 0.66), 0.10)
                tube(k.lilwool, [e - d * 1.3, e + up_[i, j] * 0.0035, e + d * 1.3], 0.0019, 3, ends=False)
    # The warp stands out as a fringe along the side that hangs.
    for j in range(nz):
        for h in (0.0,):
            q = p[-1, j] * (1 - h) + p[-1, min(nz - 1, j + 1)] * h
            way = unit(p[-1, j] - p[-2, j])
            k.tint(k.lilwool, vec(0.30, 0.24, 0.42) * g.uniform(0.7, 1.3), 0.05)
            tube(k.lilwool, [q, q + way * g.uniform(0.012, 0.026) + f.z * g.uniform(-0.006, 0.006)], 0.0017, 3, ends=False)
    # The sheet comes out over its edge, with a hem.
    n = 9
    top = p[:, :9]
    # Out from the wool as its skin turns, also where it goes down over the side.
    way = -grid_normals(p)[:, :9]
    way = way * np.sign((way @ UP).mean())
    lay = np.concatenate([top[:, :1] + (top[:, :1] - top[:, 1:2]) * 0.8 + way[:, :1] * 0.002, top + way * 0.011], 1)
    rest2 = np.concatenate([rest[:, :1] * (1, 1, 1) - (0, 0, 0.04), rest[:, :9]], 1)
    edge = np.array([0.35 * float(noise([(a * 2.2, 5.0, 0)], 9)[0]) for a in x])
    wave = np.array([[0.006 * float(noise([(a * 11, b * 1.2, 4)], 12)[0]) + 0.004 for b in range(10)] for a in x])
    lay = lay + np.concatenate([way[:, :1], way], 1) * wave[..., None]
    lay[:, -1] += (lay[:, -1] - lay[:, -2]) * edge[:, None]
    k.tint(k.linen, vec(0.60, 0.575, 0.51), 0.0)
    sheet(k.linen, lay, rest2[..., (0, 2)], k.linen.brush, 0.004, flip=True)


def truckle(r):
    """The low bed on wheels that goes under the big one. It has been pushed in with the foot, and stuck."""
    k, g = r.k, r.r
    u0, u1, v1 = TRUCKLE
    f = place(u0, 0, v1 - 1.2, 1.2)
    wide, long = u1 - u0, 1.2
    oak = vec(0.80, 0.68, 0.54)
    for x in (0.03, wide - 0.03):
        hewn(k, f.at(x, 0.165, 0.3), f.at(x, 0.165, long), 0.042, 0.11, oak, wave=0.003, cut=0.4, chip=0.007)
        k.tint(k.oak, oak * 0.8, 0.1)
        m = f.on(x, 0.055, long - 0.12)
        tube(k.oak, [m.at(-0.022, 0, 0), m.at(0.022, 0, 0)], 0.055, 12)
    hewn(k, f.at(0.0, 0.165, long - 0.022), f.at(wide, 0.165, long - 0.022), 0.042, 0.12, oak * 1.05, wave=0.003, cut=0.3, chip=0.008)
    # A loop of rope to draw it out by.
    k.tint(k.rope_batch, vec(0.80, 0.64, 0.42), 0.05)
    loop = [f.at(wide * 0.5 - 0.10, 0.17, long + 0.004), f.at(wide * 0.5 - 0.095, 0.12, long + 0.03), f.at(wide * 0.5 - 0.04, 0.045, long + 0.045), f.at(wide * 0.5 + 0.03, 0.03, long + 0.04), f.at(wide * 0.5 + 0.09, 0.10, long + 0.03), f.at(wide * 0.5 + 0.10, 0.17, long + 0.004)]
    tube(k.rope_batch, bend(loop, 4), 0.0085, 6)
    k.tint(k.linen, vec(0.64, 0.55, 0.38), 0.0)
    band = np.ones((23, 21, 3))
    band[:, [j for j in range(21) if j % 3 == 1]] = vec(0.50, 0.50, 0.80)
    p = cushion(k.linen, f.on(wide / 2, 0.175, 0.70, turn=90), 0.96, wide - 0.07, 0.150, 9, dents=((0.1, 0.1, 0.25, 0.04), (0.30, -0.25, 0.12, 0.02)), n=(24, 22), ears=0.02, low=0.8, stripes=band, blunt=0.0)
    top = float(p[..., 1].max())
    # A grey blanket, as whoever lay here kicked it off.
    nx, nz = 23, 18
    q = np.array([[f.at(0.44 + 0.60 * a + 0.07 * sin(5 * b), top + 0.09 + 0.10 * float(noise([(a * 4, 0, b * 3)], 15)[0]), 0.72 + 0.34 * b + 0.14 * a + 0.03 * sin(9 * a)) for b in np.linspace(0, 1, nz)] for a in np.linspace(0, 1, nx)])
    rest = np.array([[vec(0.96 * a, 0, 0.62 * b) for b in np.linspace(0, 1, nz)] for a in np.linspace(0, 1, nx)])
    bag = terrain([p], 0.03)
    frame_ = box(np.minimum(f.at(0, 0, 0.3), f.at(wide, 0, long)), np.maximum(f.at(0, 0, 0.3), f.at(wide, 0, long)) + UP * 0.225, 0.01)
    q = hang(q, (bag, frame_, over(0.0)), rest=rest, steps=95, rounds=7, thick=0.009, rub=0.45, stiff=(1, 0.45, 0.12))
    k.tint(k.lilwool, vec(0.40, 0.355, 0.31), 0.0)
    edge = np.ones((nx - 1, nz - 1, 3))
    edge[:, (2, 3, -4, -3)] = vec(0.48, 0.42, 0.52)
    sheet(k.lilwool, q, rest[..., (0, 2)], k.lilwool.brush, 0.007, by_face=edge, flip=True)
    k.solid(f, (0, wide), (0.3, long), (0, 0.36))


def bend(points, n=4):
    """A soft line through some places."""
    p = np.asarray(points, float)
    q = np.concatenate([[2 * p[0] - p[1]], p, [2 * p[-1] - p[-2]]])
    out = []
    for a, b, c, d in zip(q, q[1:], q[2:], q[3:]):
        for t in np.arange(n) / n:
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
    return np.array([*out, p[-1]])


def chest_(r):
    """A chest with two bunches of lilac on it. What lies on top of it the house has put there, and one thing the last guest left."""
    k, g = r.k, r.r
    u0, u1, v0, v1 = CHEST
    f = place(u0, 0, v1, 90)
    long, deep, high = v1 - v0, u1 - u0, 0.50
    oak = vec(0.60, 0.49, 0.40)
    for x in (0.02, long - 0.07):
        board(k, f, (x, x + 0.05), (0.0, high - 0.04), (0.02, deep - 0.02), oak * 0.8, 1, parts=2)
    board(k, f, (0.012, long - 0.012), (0.10, high - 0.045), (deep - 0.032, deep - 0.006), oak, 0, parts=4)
    # The front has been green once. The same hand has put a bough on it, where the knees do not go.
    n, rows = 16, 6
    left = lambda x, y: float(np.clip(1.05 - 0.9 * np.exp(-((y / 0.10) ** 2)) - 0.7 * np.exp(-(((0.36 - y) / 0.05) ** 2)) - 0.6 * np.exp(-((min(x, long - x) / 0.06) ** 2)) + 0.8 * float(noise([(x * 5, y * 9, 2)], 36)[0]), 0.0, 1.0))
    for i in range(n):
        for j in range(rows):
            x0, x1, y0, y1 = (0.024 + (long - 0.048) * i / n, 0.024 + (long - 0.048) * (i + 1) / n, 0.115 + 0.325 * j / rows, 0.115 + 0.325 * (j + 1) / rows)
            ring = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
            tones = [vec(0.105, 0.150, 0.115) * left(x, y - 0.1) + vec(0.150, 0.110, 0.075) * (1 - left(x, y - 0.1)) for x, y in ring]
            if sum(left(x, y - 0.1) for x, y in ring) > 0.5:
                k.tint(k.clay, vec(1, 1, 1), 0)
                k.clay.face([f.at(x, y, deep - 0.0045) for x, y in ring], f.z, [(0, 0)] * 4, tones=tones)
    class Front:
        z = f.z
        at = staticmethod(lambda x, y, z: f.at(x, y, deep - 0.0045 + z * 0.6))
    for way in (((0.10, 0.17), (0.22, 0.215), (0.33, 0.20), (0.42, 0.25)), ((0.92, 0.17), (0.80, 0.215), (0.69, 0.20), (0.60, 0.25))):
        pts = bend([(x, y, 0) for x, y in way], 4)[:, :2]
        stroke(k, Front, pts, np.linspace(0.008, 0.004, len(pts)), lambda x, y: BARK * 1.5 if left(x, y - 0.1) > 0.25 else None)
        e = 1 if way[0][0] < 0.5 else -1
        for j in (2, 4, 6, 8, 10):
            x, y = pts[j]
            if left(x, y - 0.1) > 0.35:
                leaf(k, Front, x, y, g.uniform(0.04, 0.065), (0.5 * pi if j % 4 else -0.5 * pi) - e * g.uniform(0.2, 0.7), LEAF * g.uniform(1.3, 2.0))
        for x, y, q in ((*pts[-1], 0.9 if e > 0 else pi - 0.9), (*pts[6], 1.5)):
            spray(k, Front, x, y, 0.085, 0.05, q, count=34, fade=lambda a, b, c: c * 0.85 if left(a, b - 0.1) > 0.45 else None)
    worn = lambda p: 1 + 0.35 * np.exp(-(((p - f.o) @ f.z - deep) / 0.06) ** 2)
    board(k, f, (-0.022, long + 0.022), (high - 0.042, high), (-0.004, deep * 0.52), oak * 1.0, 0, bow=0.002, parts=6, wear=worn)
    board(k, f, (-0.020, long + 0.024), (high - 0.042, high - 0.001), (deep * 0.525, deep + 0.022), oak * 1.1, 0, bow=0.003, parts=6, wear=worn)
    for x in (long * 0.19, long * 0.81):
        k.tint(k.iron, vec(1.9, 1.6, 1.35), 0.08)
        # Forged: broad by the hinge and narrow in front, where it goes over the edge and ends in a point with a nail in it.
        rust = lambda: vec(3.6, 2.5, 1.75) * g.uniform(0.6, 1.35)
        wide_ = lambda t: 0.023 - 0.008 * t
        way = [(0.0, high + 0.0035), (0.10, high + 0.0035), (0.20, high + 0.0035), (0.31, high + 0.0035), (deep + 0.018, high + 0.0035), (deep + 0.0255, high - 0.004), (deep + 0.0255, high - 0.045), (deep + 0.0255, high - 0.085)]
        for i, ((z0, y0), (z1, y1)) in enumerate(zip(way, way[1:])):
            a, b = wide_(i / 7), wide_((i + 1) / 7)
            k.tint(k.iron, rust(), 0.1)
            out = f.way(0, z1 - z0, -(y1 - y0))
            k.iron.face([f.at(x - a, y0, z0), f.at(x + a, y0, z0), f.at(x + b, y1, z1), f.at(x - b, y1, z1)], out, [(0, 0)] * 4)
            for e in (-1, 1):
                k.iron.face([f.at(x + e * a, y0, z0), f.at(x + e * b, y1, z1), f.at(x + e * b, y1, z1) - out * 0.0035, f.at(x + e * a, y0, z0) - out * 0.0035], f.x * e, [(0, 0)] * 4)
        k.tint(k.iron, rust(), 0.1)
        z, y = way[-1]
        k.iron.face([f.at(x + a, y + b, z) for a, b in ((-0.015, 0), (-0.020, -0.012), (-0.012, -0.028), (0, -0.040), (0.012, -0.028), (0.020, -0.012), (0.015, 0))], f.z, [(0, 0)] * 7)
        turned(k.iron, f.on(x, y - 0.014, z, pitch=90), [(0.0065, 0), (0.005, 0.003), (0, 0.004)], 7)
        for z in (0.06, deep * 0.5, deep - 0.05):
            k.tint(k.iron, vec(2.5, 2.1, 1.7), 0.1)
            turned(k.iron, f.on(x, high + 0.004, z), [(0.008, 0), (0.006, 0.003), (0, 0.0045)], 7)
    board(k, f, (long / 2 - 0.045, long / 2 + 0.045), (high - 0.19, high - 0.065), (deep - 0.004, deep + 0.004), vec(4.4, 3.2, 2.35), 1, edge=0.0015, parts=3, m=k.iron, spread=0.3)
    for a, b in ((-0.035, 0.113), (0.035, 0.113), (-0.035, 0.012), (0.036, 0.014)):
        k.tint(k.iron, vec(2.4, 1.9, 1.5), 0.2)
        turned(k.iron, f.on(long / 2 + a, high - 0.19 + b, deep + 0.004, pitch=90), [(0.0060, 0), (0.0045, 0.003), (0, 0.004)], 6)
    k.tint(k.clay, SOOT * 0.3, 0)
    k.clay.face([f.at(long / 2 + a, high - 0.135 + b, deep + 0.0046) for a, b in ((-0.004, -0.02), (0.004, -0.02), (0.003, 0.0), (0.006, 0.008), (0, 0.014), (-0.006, 0.008), (-0.003, 0.0))], f.z, [(0, 0)] * 7)
    k.solid(f, (0, long), (0, deep), (0, high))
    # A blanket that the house has folded, and on it clean sheets for whoever comes next.
    y = high + 0.002
    fold(k, k.lilwool, f.on(0.31, y, deep * 0.45, turn=4), 0.40, 0.31, 0.10, vec(0.17, 0.205, 0.215), 3)
    for x, z, e, turn_, c, n_ in ((0.315, deep * 0.45 + 0.055, 0.056, 5, vec(0.64, 0.61, 0.54), 1), (0.300, deep * 0.45 - 0.058, 0.050, 1, vec(0.57, 0.54, 0.47), 2)):
        rolled(k, f.on(x, y + 0.092 + e * 0.94, z, turn=turn_), 0.34, e, c, n_)



def fold(k, m, f, lx, lz, thick, colour, layers, loose=0.016):
    """Cloth folded to a parcel: its front shows the layers, one over the other, and none of it is straight."""
    g = k.r
    seed = int(g.integers(1000))
    step = thick / layers
    nx, nz = 10, 8
    for j in range(layers):
        y0 = step * j
        k.tint(m, colour * (1.0 if j == layers - 1 else g.uniform(0.82, 0.96)), 0.02)
        grow = g.uniform(-0.007, 0.007, 4)
        x = (-lx / 2 + grow[0], lx / 2 + grow[1])
        z = (-lz / 2 + grow[2], lz / 2 + grow[3])
        sag = lambda a, b: loose * (j + 1) / layers * float(noise([(a * 6, j * 0.05, b * 6)], seed)[0]) - 0.62 * thick * (j + 1) / layers * ((abs(a) * 2 / lx) ** 4 + (abs(b) * 2 / lz) ** 4) / 2
        # A round nose on every side: three rings from the foot to the top of the layer.
        ring = []
        for a, b in ((0.10, 0.0), (0.0, 0.22), (0.0, 0.70), (0.12, 0.97)):
            e = a * step * 3
            pts = [(x[0] + e + (x[1] - x[0] - 2 * e) * s, z[1] - e) for s in np.linspace(0, 1, nx + 1)[:-1]] + [(x[1] - e, z[1] - e - (z[1] - z[0] - 2 * e) * s) for s in np.linspace(0, 1, nz + 1)[:-1]]
            pts += [(x[1] - e - (x[1] - x[0] - 2 * e) * s, z[0] + e) for s in np.linspace(0, 1, nx + 1)[:-1]] + [(x[0] + e, z[0] + e + (z[1] - z[0] - 2 * e) * s) for s in np.linspace(0, 1, nz + 1)[:-1]]
            # Its corners are round, and no two layers lie quite over each other.
            turn_ = lambda p, q: 1 - 0.055 * (abs(p) * 2 / lx * abs(q) * 2 / lz) ** 7
            ring.append([f.at(p * turn_(p, q), y0 + b * step + sag(p, q), q * turn_(p, q) + 0.25 * loose * sin(p * 19 + j * 2.3)) for p, q in pts])
        gr = np.array(ring).transpose(1, 0, 2)
        sheet(m, np.concatenate([gr, gr[:1]]), lengths(np.concatenate([gr, gr[:1]])), m.brush, both=False, flip=False)
        if j == layers - 1:
            xs, zs = np.linspace(x[0] + 0.005, x[1] - 0.005, nx), np.linspace(z[0] + 0.005, z[1] - 0.005, nz)
            gr = np.array([[f.at(a * turn_(a, b), y0 + step * 0.97 + sag(a, b) + 0.003 * sin(pi * (a - x[0]) / lx) * sin(pi * (b - z[0]) / lz), b * turn_(a, b) + 0.25 * loose * sin(a * 19 + j * 2.3)) for b in zs] for a in xs])
            sheet(m, gr, lengths(gr), m.brush, both=False, flip=True)


def rolled(k, f, long, r, colour, seed):
    """Linen rolled up and tied about with a strip of itself. Its ends show how it was wound."""
    g = np.random.default_rng(seed + 70)
    h = g.uniform(0, 2 * pi, 4)
    n, rows = 16, 9
    k.tint(k.linen, colour, 0.0)
    squeeze = lambda t: 1 - 0.13 * np.exp(-(((t - 0.34) / 0.05) ** 2)) - 0.10 * np.exp(-(((t - 0.70) / 0.05) ** 2)) - 0.10 * abs(2 * t - 1) ** 8
    at = lambda a, t, q=1.0: f.at((t - 0.5) * long + 0.004 * sin(2 * a + h[0]) * (1 if t in (0, 1) else 0), r * 0.93 * q * squeeze(t) * sin(a) * (1 + 0.03 * sin(5 * t + h[1])), r * 1.06 * q * squeeze(t) * (1 + 0.035 * sin(3 * a + 6 * t + h[2])) * cos(a))
    angle, ts = np.linspace(0, 2 * pi, n + 1) + 0.9, (0, 0.08, 0.20, 0.34, 0.47, 0.58, 0.70, 0.90, 1)
    # The last of it ends in a hem, which stands up a little over the rest all along.
    lift = [1 + 0.045 * (1 - i / n) + 0.03 * (i == 0) for i in range(n + 1)]
    grid = np.array([[at(a, t, lift[i]) for t in ts] for i, a in enumerate(angle)])
    shade = np.array([[(1 - 0.30 * (i == n)) * (1 - 0.25 * np.exp(-(((t - 0.34) / 0.04) ** 2)) - 0.2 * np.exp(-(((t - 0.70) / 0.04) ** 2))) for t in ts] for i in range(n + 1)])[..., None]
    sheet(k.linen, grid, np.array([[(r * a, t * long) for t in ts] for a in angle]), k.linen.brush * shade, both=False, flip=grid_normals(grid)[4, 4] @ (grid[4, 4] - f.o) < 0)
    for end, way in ((0, -1), (1, 1)):
        k.linen.face([at(a, end, lift[i]) for i, a in enumerate(angle[:-1])], f.x * way, [(0.1 * cos(a), 0.1 * sin(a)) for a in angle[:-1]], tones=[0.34] * n)
        turns, many = 3.4, 34
        line_ = [(h[3] + 2 * pi * turns * q, 0.10 + 0.86 * q) for q in np.linspace(0, 1, many)]
        for (a0, q0), (a1, q1) in zip(line_, line_[1:]):
            e = 0.030
            pts = [at(a, end, q) + f.x * way * 0.0012 for a, q in ((a0, q0 - e), (a1, q1 - e), (a1, q1 + e), (a0, q0 + e))]
            k.linen.face(pts, f.x * way, [(0.0, 0.0), (0.01, 0.0), (0.01, 0.005), (0.0, 0.005)], tones=[0.95] * 4)
    k.tint(k.linen, colour * 0.85, 0.0)
    for t in (0.34, 0.70):
        tube(k.linen, [at(a, t, 1.05) for a in np.linspace(0, 2 * pi, 13)], 0.0042, 4, flat=0.45, ends=False, up=f.x)


# What stands on the table: where, how large at its foot, how it is turned and how far its shadow goes.
PRESSED = ((1.03, 0.27, 0.058, 0.058, 0, 0.045), (0.80, 0.345, 0.062, 0.062, 0, 0.060), (1.395, 0.345, 0.036, 0.036, 0, 0.032), (0.50, 0.105, 0.040, 0.040, 0, 0.045), (1.015, 0.470, 0.050, 0.050, 0, 0.036), (1.335, 0.150, 0.046, 0.068, -35, 0.034), (1.325, 0.330, 0.050, 0.026, 24, 0.028), (0.195, 0.165, 0.085, 0.062, 10, 0.040), (0.362, 0.436, 0.040, 0.030, 20, 0.026))


CANDLE = (1.015, 0.470)


def trimmed(p, lo, hi):
    """What is left of a polygon between two lines across."""
    for sign, line_ in ((1, lo), (-1, hi)):
        out = []
        for a, b in zip(p, p[1:] + p[:1]):
            da, db = sign * (a[1] - line_), sign * (b[1] - line_)
            if da >= 0:
                out.append(a)
            if da * db < 0:
                t = da / (da - db)
                out.append((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t))
        p = out
        if not p:
            break
    return p


def table(r):
    """Where the last one worked. Nobody has got the colour out of it since."""
    k, g = r.k, r.r
    u0, u1, v0, v1, high = TABLE
    f = place(u0, 0, v0)
    long, deep = u1 - u0, v1 - v0
    oak = vec(0.90, 0.85, 0.75)
    spots = [(1.02, 0.42, 0.13), (0.80, 0.50, 0.06), (1.20, 0.55, 0.05), (0.42, 0.34, 0.05)]

    def stain(p):
        x, z = (p - f.o) @ f.x, (p - f.o) @ f.z
        much = sum(np.exp(-(((x - a) ** 2 + (z - b) ** 2) / c**2)) for a, b, c in spots)
        return vec(1, 1, 1) * (1 + 0.1 * float(noise([(x * 7, 0, z * 7)], 2)[0])) * (1 - min(0.9, much) * (1 - vec(0.45, 0.20, 0.95)))

    things = [(hypot(cx - CANDLE[0], cz - CANDLE[1]), atan2(cz - CANDLE[1], cx - CANDLE[0]), (rx + rz) / 2) for cx, cz, rx, rz, _, _ in PRESSED if (cx, cz) != CANDLE]
    turns = [q for d, a, e in things for w_ in (np.arcsin(min(0.95, e / d)),) for q in (a - w_ - 0.05, a - w_ + 0.02, a, a + w_ - 0.02, a + w_ + 0.05)]
    turns = np.sort(np.mod(np.concatenate([turns, np.linspace(0, 2 * pi, 37)[:-1]]), 2 * pi))
    turns = turns[np.concatenate([[True], np.diff(turns) > 0.022])]
    turns = [*turns, turns[0] + 2 * pi]
    reach_ = np.array([0.045, 0.075, 0.11, 0.15, 0.20, 0.25, 0.31, 0.38, 0.46, 0.55, 0.65, 0.76, 0.88, 1.02, 1.20])
    spokes = [(a, b) for a in zip(turns, turns[1:]) for b in zip(reach_, reach_[1:])]
    shade = lambda a, b: 1.0
    z = 0.0
    for j, wide in enumerate((0.235, 0.20, 0.185)):
        m = k.oak
        k.tint(m, oak, 0.10)
        # The top in small squares, so that it can hold a stain.
        over_ = g.uniform(-0.012, 0.012, 2)
        x0, x1, z0, z1 = over_[0], long + over_[1], z + 0.002, z + wide - 0.002
        board(k, f, (x0, x1), (high - 0.045, high - 0.0005 * j), (z0, z1), oak, 0, parts=18, wear=stain)
        # Round the foot of what stands there the wood has corners enough to go dark.
        edge, soft_ = 0.004, hypot(0.004, 0.004)
        to_ = lambda x, v: ((z1 - z0 - 2 * edge) + 2 * soft_ + (0.045 - 0.0005 * j - 2 * edge) + (z1 - edge - v), -(x - x0))
        # The light comes from the candle that stands on it, and so what it is cut into goes out from there: along the sides of each shadow, and
        # before and behind each thing that throws one.
        for (a0, a1), (b0, b1) in spokes:
            far = [CANDLE[0] + q * cos(a) for q in (b0, b1) for a in (a0, a1)], [CANDLE[1] + q * sin(a) for q in (b0, b1) for a in (a0, a1)]
            if max(far[1]) < z0 or min(far[1]) > z1:
                continue
            p = trimmed([(CANDLE[0] + q * cos(a), CANDLE[1] + q * sin(a)) for a, q in ((a0, b0), (a1, b0), (a1, b1), (a0, b1))], z0 + edge, z1 - edge)
            p = [q[::-1] for q in trimmed([q[::-1] for q in p], x0 + edge, x1 - edge)]
            if len(p) > 2:
                here = [f.at(a, high - 0.0005 * j + 0.0003, b) for a, b in p]
                m.face(here, UP, [to_(a, b) for a, b in p], tones=[stain(v) * shade(a, b) for v, (a, b) in zip(here, p)])
        for cx, cz, rx, rz, turn_, grow in PRESSED:
            n_, c_, s_ = 15, cos(radians(turn_)), sin(radians(turn_))
            rings_ = [[(cx + (rx + e) * cos(q) * c_ - (rz + e) * sin(q) * s_, cz + (rx + e) * cos(q) * s_ + (rz + e) * sin(q) * c_) for q in np.linspace(0, 2 * pi, n_ + 1)] for e in (-0.008, 0.008, grow)]
            for inner, outer in zip(rings_, rings_[1:]):
                for q in range(n_):
                    p = trimmed([inner[q], inner[q + 1], outer[q + 1], outer[q]], z0 + edge, z1 - edge)
                    if len(p) > 2 and all(x0 + 0.01 < a < x1 - 0.01 for a, _ in p):
                        here = [f.at(a, high - 0.0005 * j + 0.0007, b) for a, b in p]
                        far = lambda a, b: hypot(((a - cx) * c_ + (b - cz) * s_) / rx, (-(a - cx) * s_ + (b - cz) * c_) / rz)
                        m.face(here, UP, [to_(a, b) for a, b in p], tones=[stain(v) * (1 if far(a, b) > 1 + 0.9 * grow / max(rx, rz) else 0.34) for v, (a, b) in zip(here, p)])
        z += wide
    for x in (0.16, long - 0.16):
        for s in (-1, 1):
            hewn(k, f.at(x + g.uniform(-0.01, 0.01), 0, deep / 2 + s * 0.27), f.at(x, high - 0.05, deep / 2 + s * 0.15), 0.055, 0.060, oak * 0.72, up=f.x, wave=0.003, cut=0.3, chip=0.008)
        hewn(k, f.at(x, high - 0.078, 0.03), f.at(x, high - 0.078, deep - 0.03), 0.065, 0.065, oak * 0.72, wave=0.003, chip=0.009)
        hewn(k, f.at(x, 0.20, deep / 2 - 0.24), f.at(x, 0.20, deep / 2 + 0.24), 0.035, 0.05, oak * 0.66, wave=0.003, chip=0.007)
    hewn(k, f.at(0.10, 0.235, deep / 2), f.at(long - 0.10, 0.235, deep / 2), 0.035, 0.055, oak * 0.66, wave=0.003, chip=0.007)
    k.solid(f, (0, long), (0, deep), (0, high))
    t = f.on(0, high, 0)
    for _ in range(26):
        x, z, q, l = g.uniform(0.25, long - 0.12), g.uniform(0.10, deep - 0.05), g.normal(0.9, 0.5), g.uniform(0.02, 0.13)
        d, e = vec(cos(q), 0, sin(q)) * l, vec(-sin(q), 0, cos(q)) * g.uniform(0.0004, 0.0009)
        k.tint(k.clay, vec(0.085, 0.060, 0.045) * g.uniform(0.7, 1.9), 0.1)
        o = t.at(x, 0.0008, z)
        if 0.05 < x + d[0] < long - 0.05 and 0.04 < z + d[2] < deep - 0.04:
            k.clay.face([o - e, o + d * 0.5 - e * 1.5, o + d, o + d * 0.5 + e * 1.5, o + e], UP, [(0, 0)] * 5)
    for x, z, q, c in ((0.60, 0.20, 0.040, vec(0.13, 0.085, 0.06)), (1.18, 0.47, 0.038, vec(0.16, 0.07, 0.17)), (0.28, 0.47, 0.043, vec(0.12, 0.085, 0.065))):
        for h in range(18):
            if (h * 7 + int(x * 100)) % 9 < 2:
                continue
            a0, a1 = 2 * pi * h / 18, 2 * pi * (h + 1) / 18
            k.tint(k.clay, c, 0.15)
            k.clay.face([t.at(x + e * cos(b_), 0.0007, z + e * sin(b_)) for e, b_ in ((q, a0), (q, a1), (q + 0.0028, a1), (q + 0.0028, a0))], UP, [(0, 0)] * 4)
    # A mortar of stone-hard clay, and its pestle, both past cleaning.
    dirty = lambda s, a, y: vec(1, 1, 1) * (1 - 0.8 * max(0, s - 0.45)) if s < 0.5 else vec(0.42, 0.20, 0.66)
    k.tint(k.earthen, vec(0.245, 0.235, 0.225), 0.05)
    mortar = t.on(1.03, 0, 0.27)
    turned(k.earthen, mortar, [(0.052, 0), (0.060, 0.008), (0.050, 0.022), (0.062, 0.045), (0.082, 0.095), (0.088, 0.108), (0.084, 0.114), (0.074, 0.110), (0.060, 0.060), (0.035, 0.032), (0, 0.027)], 20, 0.025, 3, dirty, shine=0.06)
    k.tint(k.oak, vec(0.55, 0.34, 0.42), 0.05)
    a, b = mortar.at(0.005, 0.045, 0.01), mortar.at(0.085, 0.190, -0.045)
    tube(k.oak, [a + (b - a) * s for s in (0, 0.15, 0.3, 0.8, 0.95, 1)], [0.020, 0.022, 0.014, 0.011, 0.015, 0.011], 9, tones=[vec(0.5, 0.3, 0.9)] * 2 + [vec(1, 1, 1)] * 4)
    # The bowl that it was mixed in, with what has dried in it, and a wooden spoon.
    k.tint(k.earthen, vec(0.43, 0.33, 0.24), 0.05)
    bowl = t.on(0.800, 0, 0.345)
    inside = lambda s, a, y: vec(1, 1, 1) if s < 0.60 else vec(0.30, 0.13, 0.50) * (0.66 + 0.16 * sin(3 * a + 40 * y) + 1.6 * max(0, 0.86 - s))
    turned(k.earthen, bowl, [(0.058, 0), (0.064, 0.006), (0.060, 0.012), (0.100, 0.046), (0.128, 0.075), (0.133, 0.080), (0.128, 0.084), (0.120, 0.078), (0.085, 0.040), (0.045, 0.022), (0, 0.018)], 24, 0.034, 6, inside, shine=0.45)
    k.tint(k.oak, vec(0.95, 0.70, 0.52), 0.05)
    spoon(k, bowl.at(-0.03, 0.040, 0.02), bowl.at(0.175, 0.115, 0.075), 0.024, vec(0.45, 0.22, 0.85))
    # Mussel shells with a little in each: what a painter or a dyer has for cups. Three are in a heap, and one is in use.
    for x, y, z, turn, tip, c in ((0.345, 0.0, 0.420, 20, 0, 0), (0.380, 0.007, 0.437, 75, 9, 2), (0.350, 0.013, 0.450, -50, -7, 3), (0.630, 0.0, 0.415, 140, 0, 4)):
        shell_(k, t.on(x, y, z, turn=turn, pitch=tip), DYES[c])
    # Offcuts of wool, one from each bath, where they were swept together with an arm, and one that has gone over the edge.
    top = box((0, -high, 0), (long, 0, deep), 0.004, t)
    for j, (x, z, turn, c, wide, long_, much) in enumerate(((0.145, 0.165, -22, 1, 0.046, 0.24, 0.62), (0.235, 0.200, 48, 3, 0.036, 0.22, 0.60), (0.190, 0.130, 84, 0, 0.050, 0.23, 0.66), (0.285, 0.145, -38, 4, 0.038, 0.24, 0.60), (0.345, 0.225, 15, 2, 0.030, 0.15, 0.85), (0.745, 0.585, 8, 5, 0.040, 0.26, 0.98))):
        strip(k, t.on(x, 0.007 * (j if j < 4 else 0), z, turn=turn), wide, long_, DYES[c] * 1.05, 60 + j, 0.30 + 0.70 * much, top if j > 3 else over(t.o[1] + 0.006 * j))
    s = t.on(0.185, 0.0015, 0.455, turn=-19)
    parchment(k, s, 0.19, 0.12)
    # Bread that was not worth taking, a rind, the knife, and a mug.
    loaf(k, t.on(1.300, 0.0, 0.175, turn=35))
    k.tint(k.cheese, vec(1, 1, 1), 0.02)
    wedge(k, t.on(1.275, 0.0, 0.305, turn=-24))
    knife(k, t.on(1.215, 0.006, 0.355, turn=38))
    mug(k, t.on(1.395, 0, 0.345), vec(0.30, 0.20, 0.13))
    # Crumbs of lichen by the mortar.
    for _ in range(26):
        a, d = g.uniform(0, 2 * pi), abs(g.normal(0, 0.055)) + 0.075
        crumb(k, t.at(1.03 + d * cos(a), 0.001, 0.27 + d * sin(a) * 0.9), g.uniform(0.004, 0.009))
    k.tint(k.iron, vec(1.9, 1.6, 1.4), 0.04)
    r.table = t
    stool(r, place(7.72, 0, 11.64, 20))


def spoon(k, a, b, r, dip):
    """From its bowl to the end of its handle."""
    m = k.oak
    way = unit(b - a)
    side = unit(np.cross(way, UP))
    up = np.cross(side, way)
    long = np.linalg.norm(b - a)
    p = [a + way * long * s + up * 0.010 * sin(pi * s) for s in np.linspace(0, 1, 7)]
    tube(m, p, [0.0052, 0.0050, 0.0048, 0.0050, 0.0056, 0.0062, 0.0058], 6, flat=0.8, tones=[dip, dip * 0.5 + 0.5, vec(1, 1, 1), vec(1, 1, 1), vec(1, 1, 1), vec(1, 1, 1), vec(1, 1, 1)])
    c = a - way * r * 0.9
    n = 12
    ring = lambda s, y: [c + way * r * 1.25 * s * cos(t) + side * r * s * sin(t) + up * y for t in np.linspace(0, 2 * pi, n + 1)]
    for (s0, y0), (s1, y1), out in (((0.3, -0.010), (0.85, -0.005), -1), ((0.85, -0.005), (1.0, 0.003), -1), ((1.0, 0.003), (0.85, 0.002), 1), ((0.85, 0.002), (0.0, -0.005), 1), ((0.0, -0.011), (0.3, -0.010), -1)):
        g = np.stack([ring(s0, y0), ring(s1, y1)], 1)
        for i in range(n):
            q = [g[i, 0], g[i + 1, 0], g[i + 1, 1], g[i, 1]]
            m.face(q, up * out, [((v - c) @ side, (v - c) @ way) for v in q], tones=[dip] * 4)


def shell_(k, f, colour):
    """Half a mussel, black without, and with dried colour within."""
    n, rows = 12, 4
    out = lambda t: 0.5 + 0.5 * cos(t)
    rim = [(0.034 * cos(t) * (1 if cos(t) > 0 else 1.25), 0.017 * sin(t) * (1.1 - 0.25 * cos(t))) for t in np.linspace(0, 2 * pi, n + 1)]
    for s, tone, lift in ((-1, vec(0.030, 0.034, 0.055), 0.0), (1, None, 0.0015)):
        g = np.array([[f.at(x * q, 0.014 * q**2.2 + lift, z * q) for q in np.linspace(0, 1, rows)] for x, z in rim])
        c = np.array([[tone if tone is not None else (colour * 0.55 if q < 0.4 else vec(0.20, 0.215, 0.27) if q < 0.9 else vec(0.10, 0.11, 0.15)) for q in np.linspace(0, 1, rows)] for _ in rim])
        k.tint(k.clay, vec(1, 1, 1), 0)
        nn = grid_normals(g)
        up = nn[2, 2] @ UP > 0
        sheet(k.clay, g, lengths(g), c, both=False, flip=up != (s > 0))


def strip(k, f, wide, long, colour, seed, squeeze=0.72, bed_=None):
    """An offcut of cloth, dropped and never smoothed. `bed_` is what it falls on."""
    g = np.random.default_rng(seed)
    nx, nz = max(4, round(wide / 0.02)), max(10, round(long / 0.011))
    s, t = np.linspace(-0.5, 0.5, nx), np.linspace(0, 1, nz)
    h, q = g.uniform(0, 6, 2)
    bow = g.uniform(-0.5, 0.5)
    p = np.array([[f.at(a * wide + bow * (b - 0.5) ** 2 * 0.12, 0.020 + 0.022 * abs(sin(b * 7 + h)) + 0.012 * a * sin(b * 9 + q), (b - 0.5) * long * squeeze + 0.012 * sin(b * 15 + q)) for b in t] for a in s])
    rest = np.array([[vec(a * wide * (1 + 0.05 * sin(b * 30 + h)), 0, b * long) for b in t] for a in s])
    p = hang(p, (bed_ or over(f.o[1]),), rest=rest, steps=46, rounds=6, thick=0.003, stiff=(1, 0.5, 0.45), rub=0.85)
    tone = np.array([[1 - 0.25 * (b < 0.03 or b > 0.97) + 0.14 * float(noise([(b * 6, a, seed)], 5)[0]) for b in t] for a in s])[..., None]
    k.tint(k.linen, colour, 0.03)
    sheet(k.linen, p, rest[..., (0, 2)], k.linen.brush * tone, 0.0026, flip=True)
    # It has frayed where it was torn off.
    for end in (0, -1):
        for a in range(nx):
            way = unit(p[a, end] - p[a, 1 if end == 0 else -2])
            for _ in range(1):
                e = p[a, end] + f.x * g.uniform(-0.003, 0.003)
                tube(k.linen, [e, e + way * g.uniform(0.006, 0.014) + f.x * g.uniform(-0.004, 0.004)], 0.0005, 3, ends=False)


def parchment(k, f, wide, long):
    g = np.random.default_rng(5)
    xs, zs = np.linspace(-wide / 2, wide / 2, 9), np.linspace(-long / 2, long / 2, 6)
    y = lambda x, z: 0.001 + 0.085 * max(0, x / wide * 2 - 0.45) ** 2 + 0.050 * max(0, -z / long * 2 - 0.5) ** 2 + 0.03 * max(0, -x / wide * 2 + z / long * 2 - 1.1) ** 2
    p = np.array([[f.at(x, y(x, z), z) for z in zs] for x in xs])
    k.tint(k.slip, vec(0.80, 0.82, 0.84), 0)
    sheet(k.slip, p, lengths(p), k.slip.brush, 0.0016, flip=True)
    for c, x, z, e in ((0, -0.36, -0.20, 0.010), (1, -0.20, -0.05, 0.013), (2, -0.05, -0.24, 0.008), (3, -0.28, 0.27, 0.014), (3, -0.13, 0.30, 0.007), (4, 0.06, 0.12, 0.012), (2, 0.20, -0.12, 0.009), (5, 0.17, 0.33, 0.006)):
        x, z = x * wide, z * long
        # The wet has gone out into the skin round each, and dried darkest at its rim.
        t, w = np.linspace(0, 2 * pi, 17)[:-1], g.uniform(0, 6, 4)
        out = 1 + 0.16 * np.sin(2 * t + w[0]) + 0.11 * np.sin(3 * t + w[1]) + 0.07 * np.sin(5 * t + w[2])
        ring = lambda q, up: [f.at(x + e * q * o * cos(a), y(x + e * q * o * cos(a), z + e * q * o * sin(a)) + up, z + e * q * o * sin(a)) for a, o in zip(t, out)]
        for q, up, tone in ((1.50, 0.0015, DYES[c] * 0.22 + vec(0.46, 0.39, 0.27) * 0.66), (1.12, 0.0018, DYES[c] * 0.62 + vec(0.03, 0.02, 0.02)), (0.90, 0.0021, DYES[c] * 0.70 + vec(0.045, 0.03, 0.03))):
            k.tint(k.clay, tone, 0.03)
            k.clay.face(ring(q, up), UP, [(0, 0)] * 16)


def loaf(k, f):
    """The heel of a dark loaf, with the crumb to the front."""
    n, rows = 14, 7
    k.tint(k.crust, vec(0.170, 0.088, 0.042), 0.03)
    half = lambda t: (0.072 * (1 - t**2.6) ** 0.5, 0.060 * (1 - t**2.4) ** 0.5)
    g = []
    for a in np.linspace(0, pi, n):
        row = []
        for t in np.linspace(0, 1, rows):
            w, h = half(t * 0.985)
            row.append(f.at(-0.005 + 0.085 * t, max(0.0, h * sin(a) * (1 + 0.06 * sin(5 * a))), w * cos(a)))
        g.append(row)
    g = np.array(g)
    sheet(k.crust, g, lengths(g), k.crust.brush, both=False, flip=grid_normals(g)[n // 2, 2] @ UP < 0)
    k.tint(k.crust, vec(0.36, 0.265, 0.170), 0.02)
    face = [f.at(-0.005 + 0.004 * sin(4 * a), 0.060 * sin(a) * 0.985 * (1 + 0.06 * sin(5 * a)), 0.071 * cos(a)) for a in np.linspace(0, pi, n)]
    k.crust.face(face, -f.x, [(0.071 * cos(a), -0.06 * sin(a)) for a in np.linspace(0, pi, n)], tones=[0.55] * n)
    # Inside the crust it is paler, and sour and close, with holes in it.
    g_ = np.random.default_rng(6)
    k.crust.face([p + (f.at(-0.005, 0.026, 0) - p) * 0.13 - f.x * 0.0012 for p in face], -f.x, [(0.060 * cos(a), -0.05 * sin(a)) for a in np.linspace(0, pi, n)], tones=[1.0 + 0.10 * sin(5 * a) for a in np.linspace(0, pi, n)])
    for _ in range(14):
        a, q, e = g_.uniform(0.1, pi - 0.1), g_.uniform(0.1, 0.78), g_.uniform(0.0012, 0.0034)
        o = f.at(-0.0086, 0.006 + 0.050 * q * sin(a), 0.060 * q * cos(a))
        k.crust.face([o + f.z * e * cos(t) * 1.4 + UP * e * sin(t) for t in np.linspace(0, 2 * pi, 6)[:-1]], -f.x, [(0, 0), (0.001, 0), (0.001, 0.001), (0, 0.001), (0, 0)], tones=[0.34] * 5)
    for _ in range(12):
        crumb(k, f.at(g_.uniform(-0.085, -0.015), 0.0008, g_.uniform(-0.075, 0.075)), g_.uniform(0.0018, 0.0045))


def wedge(k, f):
    a, b, h = 0.100, 0.062, 0.042
    p = [f.at(0, 0, 0), f.at(a, 0, -b / 2), f.at(a, 0, b / 2), f.at(0.004, h, 0), f.at(a, h * 0.97, -b / 2), f.at(a, h * 0.97, b / 2)]
    k.cheese.face([p[3], p[4], p[5]], UP, [(0, 0), (a, -b / 2), (a, b / 2)], tones=[0.95, 0.52, 0.52])
    k.cheese.face([p[0], p[1], p[4], p[3]], f.way(0, 0, -1), [(0, 0), (a, 0), (a, h), (0, h)])
    k.cheese.face([p[0], p[2], p[5], p[3]], f.way(0, 0, 1), [(0, 0), (a, 0), (a, h), (0, h)])
    k.tint(k.crust, vec(0.24, 0.155, 0.070), 0.02)
    k.crust.face([p[1], p[2], p[5], p[4]], f.x, [(0, 0), (b, 0), (b, h), (0, h)])


def knife(k, f):
    """A blade that has been whetted for years, in a handle of bone."""
    k.tint(k.iron, vec(13, 14, 16), 0.03)
    blade = [(0.0, -0.008), (0.07, -0.007), (0.105, 0.001), (0.065, 0.009), (0.0, 0.009)]
    k.iron.face([f.at(x, 0.0035, z) for x, z in blade], UP, [(x, z) for x, z in blade])
    k.tint(k.iron, vec(6, 6, 7), 0.03)
    for (a, b), (c, d) in zip(blade, blade[1:] + blade[:1]):
        k.iron.face([f.at(a, 0.0005, b), f.at(c, 0.0005, d), f.at(c, 0.0035, d), f.at(a, 0.0035, b)], f.way((b + d) * 0 + (d - b), 0, -(c - a)), [(a, 0), (c, 0), (c, 0.003), (a, 0.003)])
    k.tint(k.clay, vec(0.50, 0.42, 0.28), 0.03)
    tube(k.clay, [f.at(x, 0.003, 0) for x in (0.002, -0.02, -0.06, -0.088, -0.096)], [0.0075, 0.0085, 0.0080, 0.0098, 0.0070], 8, flat=0.75)


def mug(k, f, colour, r=0.041, high=0.105, turn=0.6):
    k.tint(k.earthen, colour, 0.04)
    within = lambda s, a, y: vec(1, 1, 1) if s < 0.56 else vec(0.35, 0.32, 0.30)
    turned(k.earthen, f, [(r * 0.86, 0), (r * 0.92, 0.006), (r * 0.98, high * 0.25), (r * 1.03, high * 0.45), (r * 0.90, high * 0.80), (r * 0.96, high * 0.98), (r * 0.93, high), (r * 0.86, high * 0.985), (r * 0.82, high * 0.8), (r * 0.9, high * 0.4), (0, high * 0.3)], 16, 0.02, 2, within)
    c, s = cos(turn), sin(turn)
    at = lambda q, y: f.at(q * c, y, q * s)
    tube(k.earthen, bend([at(r * 0.88, high * 0.86), at(r * 1.5, high * 0.84), at(r * 1.72, high * 0.58), at(r * 1.45, high * 0.30), at(r * 0.95, high * 0.20)], 3), 0.0065, 6, flat=0.7, ends=False)


def crumb(k, p, r):
    g = k.r
    k.tint(k.moss, vec(0.15, 0.155, 0.105), 0.25)
    a = [p + vec(r * cos(t) * g.uniform(0.6, 1.3), g.uniform(0, r * 0.25), r * sin(t) * g.uniform(0.6, 1.3)) for t in np.linspace(0, 2 * pi, 6)[:-1]]
    top = p + UP * r * g.uniform(0.4, 0.9)
    for i in range(5):
        q = [a[i], a[(i + 1) % 5], top]
        k.moss.face(q, sum(q) / 3 - p + UP * 0.002, [(0, 0), (r, 0), (0, r)])


def stool(r, f, high=0.455):
    """Three legs and a seat that has been sat hollow. Whoever worked here wiped a hand on it."""
    k = r.k
    k.oak.kind = CLEFT
    k.tint(k.oak, vec(0.86, 0.84, 0.78), 0.03)
    wipe = lambda s, a, y: vec(1, 1, 1) * (1.12 if s > 0.6 else 0.92) * (1 - 0.7 * np.exp(-(((a - 1.2) / 0.5) ** 2)) * (0.2 < s < 0.8) * (1 - vec(0.5, 0.25, 1.0)))
    turned(k.oak, f, [(0.0, high - 0.046), (0.155, high - 0.044), (0.172, high - 0.030), (0.174, high - 0.014), (0.166, high - 0.002), (0.15, high), (0.08, high - 0.008), (0, high - 0.012)], 20, 0.02, 4, wipe, grain=0.72)
    for j in range(3):
        a = 2 * pi * j / 3 + 0.5
        foot, head = f.at(0.205 * cos(a), 0, 0.205 * sin(a)), f.at(0.095 * cos(a), high - 0.035, 0.095 * sin(a))
        k.tint(k.oak, vec(1.20, 1.14, 1.04) if j == 1 else vec(0.66, 0.62, 0.56), 0.08)
        tube(k.oak, [foot + (head - foot) * t for t in (0, 0.02, 0.4, 0.75, 1)], [0.015, 0.0175, 0.021, 0.019, 0.015], 8)
    k.oak.kind = SILVER
    k.drum(f, 0.17, (0, high))


def skein(k, p, long, colour, seed, turn=0.0, over_=0.008):
    """A hank of spun wool over a line at `p`. It was wrung and hung up wet, and it has dried as it liked: one soft mass of threads with folds in it, narrow
    over the line and under its tie, and at the foot the loops, no two of one length."""
    g = np.random.default_rng(seed)
    x, z = vec(cos(turn), 0, -sin(turn)), vec(sin(turn), 0, cos(turn))
    lean, curl, q1, q2, q3 = *g.uniform(-0.05, 0.05, 2), *g.uniform(0, 6, 3)
    tie = g.uniform(0.22, 0.34)
    # One has more wool in it than another, and one was wrung harder.
    stout, wrung = np.random.default_rng(seed + 500).uniform((0.78, 0.0), (1.22, 1.6))
    way = lambda h: p - UP * long * h + z * (lean * long * h * h + 0.006 * sin(5 * h + q1)) + x * (curl * long * h * h * 0.6)
    n = 13
    hs = np.concatenate([[0, 0.022, 0.06], np.linspace(0.20, 0.90, 5), [0.960, 1.0]])
    rows = len(hs)
    angle = np.linspace(0, 2 * pi, n + 1)
    # How far down it goes, all the way round.
    foot = 1 + 0.022 * np.sin(2 * angle + q2) + 0.016 * np.sin(5 * angle + q3)

    def skin_(a, h):
        # Over the cord it is flat and spread, round at its shoulders, and it goes down on both sides.
        a = a + wrung * h
        full = stout * (0.60 + 0.55 * h**0.8) * (1 - 0.24 * np.exp(-h / 0.02)) * (1 - 0.30 * np.exp(-(((h - tie) / 0.055) ** 2))) * max(0.16, 1 - (max(0, h - 0.88) / 0.123) ** 2.6) ** 0.5
        fold_ = 1 + (0.10 + 0.22 * h) * sin(4 * a + q1 + 1.6 * h) + (0.05 + 0.13 * h) * sin(7 * a + q2 - 2.2 * h) + 0.06 * sin(11 * a + q3)
        # Over the line it is flat, and lies on both sides of it.
        return full * fold_ * (0.034 * sin(a)), full * fold_ * (0.015 + 0.006 * h) * cos(a) * (1 - 0.90 * np.exp(-h / 0.012))

    grid = np.array([[way(h * foot[i]) + z * skin_(a, h)[0] + x * skin_(a, h)[1] + UP * (over_ * 0.4 * (1 - h) ** 8 + 0.007 * cos(a) ** 2 * np.exp(-h / 0.02)) for h in hs] for i, a in enumerate(angle)])
    tone = np.array([[(1.13 - 0.34 * h) * (1 + 0.20 * float(noise([(cos(a) * 1.6, h * 4, sin(a) * 1.6 + seed)], 7)[0])) * (1 - 0.30 * max(0, -sin(4 * a + q1 + 1.6 * h)) * (0.3 + 0.7 * h)) for h in hs] for a in angle])[..., None]
    k.tint(k.yarn, colour, 0.06)
    lie = lengths(grid)
    sheet(k.yarn, grid, lie, k.yarn.brush * tone, both=False, flip=grid_normals(grid)[3, 6] @ (grid[3, 6] - way(hs[6])) < 0)
    # There the threads turn and go up again. A few were longer than the rest, and hang in bights below it.
    for j in range(4):
        a = g.uniform(0, 2 * pi)
        o, e = way(0.90) + z * 0.020 * sin(a) + x * 0.010 * cos(a), g.uniform(0.007, 0.019)
        drop, side = long * 0.10 + g.uniform(0.004, 0.040), z * cos(a * 3) + x * sin(a * 3) * 0.5
        k.tint(k.yarn, colour * 0.85, 0.15)
        tube(k.yarn, [o - side * e * 0.6, o - side * e - UP * drop * 0.55, o - side * e * 0.75 - UP * drop * 0.88, o - UP * drop, o + side * e * 0.75 - UP * drop * 0.86, o + side * e * 0.9 - UP * drop * 0.5, o + side * e * 0.5], g.uniform(0.0009, 0.0015), 3, ends=False)
    k.tint(k.yarn, vec(0.60, 0.54, 0.43), 0.05)
    for h in (tie, tie + 0.012):
        ring = [way(h) + z * 0.0260 * stout * sin(t) + x * 0.0135 * stout * cos(t) + UP * 0.006 * sin(t + seed) for t in np.linspace(0, 2 * pi, 9)]
        tube(k.yarn, ring, 0.0016, 3, ends=False)
    for _ in range(5):
        # Threads that have come loose: some hang free, and some stand out from the side.
        i, h = int(g.integers(0, n)), int(g.integers(3, rows - 2))
        o = grid[i, h]
        out = unit(o - way(hs[h]))
        e = g.uniform(0.015, 0.060)
        k.tint(k.yarn, colour, 0.18)
        tube(k.yarn, [o, o - UP * e * 0.5 + out * g.uniform(0.002, 0.012), o - UP * e + out * g.uniform(-0.004, 0.010)], 0.0007, 3, ends=False)


def line(r):
    """A cord from joist to joist along the wall to the east, and on it the wool that was not dry when its owner left."""
    k, g = r.k, r.r
    u = 8.50
    a, b = HOUSE.at(u, 2.20, 11.62), HOUSE.at(u + 0.02, 2.20, 13.92)
    # Wet wool is heavy: the cord goes down to each of them, and rises between.
    sag, load = 0.17, ((0.085, 0.024), (0.215, 0.010), (0.357, 0.030), (0.56, 0.010), (0.73, 0.012))
    at = lambda t: a + (b - a) * t - UP * (sag * 4 * t * (1 - t) + sum(m * max(0, 1 - abs(t - q) / 0.11) for q, m in load))
    k.tint(k.rope_batch, vec(0.72, 0.58, 0.40), 0.03)
    tube(k.rope_batch, [at(t) for t in np.linspace(0, 1, 37)], 0.0052, 5, ends=False)
    for p, s in ((a, 1), (b, -1)):
        k.tint(k.iron, vec(1.6, 1.3, 1.1), 0.05)
        tube(k.iron, [p + UP * 0.03, p - UP * 0.004, p + UP * 0.004 - HOUSE.z * s * 0.015, p + UP * 0.016 - HOUSE.z * s * 0.02], 0.0035, 5)
        k.tint(k.rope_batch, vec(0.72, 0.58, 0.40), 0.03)
        for j in range(3):
            tube(k.rope_batch, [p + HOUSE.z * s * (0.012 + 0.009 * j) + UP * (0.008 * cos(t) - 0.004 * j) + HOUSE.x * 0.008 * sin(t) for t in np.linspace(0, 2 * pi, 8)], 0.0035, 4, ends=False)
        tube(k.rope_batch, [p + HOUSE.z * s * 0.02, p + HOUSE.z * s * 0.03 - UP * 0.05 + HOUSE.x * 0.01, p + HOUSE.z * s * 0.02 - UP * 0.11 + HOUSE.x * 0.018], 0.0033, 4)
    turn = np.radians(5.0)
    for t, long, c, e in ((0.055, 0.50, 2, 0.1), (0.083, 0.46, 0, -0.35), (0.118, 0.55, 2, 0.3), (0.215, 0.42, 1, 0.2), (0.33, 0.52, 4, -0.1), (0.385, 0.56, 4, -0.25), (0.49, 0.45, 5, 0.1)):
        skein(k, at(t) + UP * 0.006, long, DYES[c] * (1.0 if c else 1.05), int(t * 1000), turn + e + pi / 2 * 0)
    # Two pieces of cloth that were dipped for somebody to see, and an empty place where more has hung.
    for t0, t1, drop, c, seed in ((0.585, 0.715, 0.41, 3, 4), (0.865, 0.925, 0.26, 1, 9)):
        hung(k, at, t0, t1, drop, DYES[c], seed)


def hung(k, at, t0, t1, drop, colour, seed, back=None):
    """A piece of thin cloth over the line. Where the cord takes it, it lies close, and below that it falls in folds that are its own."""
    g = np.random.default_rng(seed)
    a, b = at(t0), at(t1)
    wide = np.linalg.norm(b - a)
    out = -HOUSE.x
    nx = 24 if wide > 0.25 else 13
    back = back or drop * 0.62
    down = np.concatenate([-np.linspace(1, 0.07, 5), [-0.004, 0.004], np.linspace(0.05, 1, 10)])
    h = g.uniform(0, 2 * pi, 6)
    many = 2.3 if wide > 0.25 else 1.1
    soft = lambda q: np.clip(q, 0, 1) ** 2 * (3 - 2 * np.clip(q, 0, 1))
    grid, flat, tone = [], [], []
    for s in np.linspace(0, 1, nx):
        row, lie, c = [], [], []
        for t in down:
            side = 1 if t > 0 else -1
            far = abs(t) * ((drop if side > 0 else back) * (1 + side * 0.13 * (s - 0.5) + 0.020 * sin(5 * s + h[0]) + 0.012 * sin(13 * s + h[1])))
            deep = soft(far / 0.20) * (0.55 + 0.45 * soft(far / 0.40))
            q = 2 * pi * (many * s + 0.16 * sin(2 * pi * s + h[2])) + h[3] + side + 1.3 * far / 0.4
            fold = 0.62 * sin(q) + 0.25 * sin(1.9 * q + h[4] - 2.5 * far) + 0.13 * sin(3.7 * q + h[5])
            z = side * (0.0052 + (0.0235 * deep + 0.0015) * (1 + fold) + 0.004 * soft(far / 0.05))
            # Its edges roll in, and its hem is heavier than the rest.
            curl = soft(1 - min(s, 1 - s) / 0.07) * deep
            z += side * 0.014 * curl
            across = (s - 0.5) * (1 - 0.10 * deep + 0.02 * sin(7 * far / 0.1 + h[1]) * deep) + 0.030 * deep * sin(q + 1.2) / max(1, many)
            across -= np.sign(s - 0.5) * 0.012 * curl / wide
            p = at(t0 + (t1 - t0) * (0.5 + across))
            row.append(p + UP * (0.0062 if abs(t) < 0.01 else 0.003 - far * 0.985 - 0.002 * deep * fold) + out * (z if abs(t) > 0.01 else side * 0.0045))
            lie.append((s * wide * 1.3, t * (drop if side > 0 else back)))
            c.append((1 + 0.15 * float(noise([(s * 2.2, t * 3, seed)], 3)[0]) + 0.07 * float(noise([(s * 9, t * 2, seed)], 4)[0])) * (1 - 0.26 * soft((abs(t) - 0.72) / 0.28)) * (1 - 0.20 * (1 - fold) * deep))
        grid.append(row), flat.append(lie), tone.append(c)
    grid = np.array(grid)
    k.tint(k.linen, colour, 0.0)
    sheet(k.linen, grid, np.array(flat), k.linen.brush * np.array(tone)[..., None], 0.0026, flip=grid_normals(grid)[:, -4:].mean((0, 1)) @ out < 0)
    k.tint(k.linen, colour * 0.9, 0.05)
    for i in range(nx):
        for end, way in ((0, 1), (-1, -1)):
            e = grid[i, end]
            tube(k.linen, [e, e - UP * g.uniform(0.006, 0.020) + HOUSE.z * g.uniform(-0.005, 0.005)], 0.0008, 3, ends=False)


def draped(m, f, rows, colour, tone=None, thick=0.003):
    """What `drape` has worked out, seen from both sides. `tone(s, t)` is the colour at a place across it and down it."""
    g = np.array([[f.at(*q) for q in row] for row in np.asarray(rows, float)]).transpose(1, 0, 2)
    c = np.ones((*g.shape[:2], 3)) * colour if tone is None else np.array([[colour * tone(a, b) for b in np.linspace(0, 1, g.shape[1])] for a in np.linspace(-1, 1, g.shape[0])])
    m.brush = vec(1, 1, 1)
    sheet(m, g, lengths(g), c, thick, flip=grid_normals(g)[:, -3:].sum((0, 1)) @ f.z < 0)
    return g


def potted(k, f, rings, lip, n, wobble, seed, colour, tone=None, shine=0.3, within=vec(0.30, 0.27, 0.25)):
    """What a potter has thrown and dipped. Out to its `lip` it has the picture of a glaze that ran, in the tone of `colour`, and inside it is dark clay."""
    k.tint(k.art, 0.45 + 0.55 * colour / colour.mean(), 0.05)
    turned(k.art, f, rings[:lip + 1], n, wobble, seed, tone, shine=shine, skin="pot")
    k.tint(k.earthen, vec(0.34, 0.27, 0.19), 0.04)
    turned(k.earthen, f, rings[lip:], n, wobble, seed, lambda s_, a, y: within if s_ > 0.12 else vec(1, 1, 1), shine=shine * 0.3, first=lip)


def jug(k, f, r, high, colour, turn=0.0, seed=1, tone=None, shine=0.35):
    potted(k, f, [(r * 0.62, 0), (r * 0.66, high * 0.02), (r * 0.80, high * 0.12), (r * 0.97, high * 0.28), (r * 1.0, high * 0.42), (r * 0.90, high * 0.58), (r * 0.64, high * 0.74), (r * 0.56, high * 0.82), (r * 0.60, high * 0.92), (r * 0.66, high * 0.985), (r * 0.64, high), (r * 0.58, high * 0.985), (r * 0.48, high * 0.82), (r * 0.5, high * 0.7), (0, high * 0.6)], 10, 22, 0.050, seed, colour, tone, shine * 1.3)
    c, s = cos(turn), sin(turn)
    at = lambda q, y: f.at(q * c, y, q * s)
    k.tint(k.earthen, vec(0.185, 0.160, 0.070) * (0.45 + 0.55 * colour / colour.mean()), 0.04)
    tube(k.earthen, bend([at(r * 0.56, high * 0.93), at(r * 1.05, high * 0.95), at(r * 1.36, high * 0.78), at(r * 1.25, high * 0.56), at(r * 0.96, high * 0.44)], 4), np.linspace(0.0105, 0.0085, 17), 7, flat=0.65, ends=False)


def crock(k, f, r, high, colour, seed, cloth=None, run=True):
    """A jar of coarse clay with a cloth tied over it, or open, with what has run down its side."""
    drips = np.random.default_rng(seed).uniform(0, 2 * pi, 4)

    def tone(s, a, y):
        much = max(np.exp(-((((a - d + pi) % (2 * pi) - pi) / 0.16) ** 2)) * np.clip((y - high * (0.25 + 0.15 * j)) / (high * 0.3), 0, 1) for j, d in enumerate(drips)) if run else 0
        return 1 - 0.85 * much * (1 - vec(0.45, 0.22, 0.85))

    potted(k, f, [(r * 0.72, 0), (r * 0.76, high * 0.02), (r * 0.94, high * 0.25), (r, high * 0.5), (r * 0.95, high * 0.75), (r * 0.80, high * 0.90), (r * 0.80, high * 0.94), (r * 0.88, high * 0.985), (r * 0.86, high), (r * 0.76, high * 0.99), (r * 0.72, high * 0.9), (r * 0.9, high * 0.5), (0, high * 0.35)], 8, 18, 0.042, seed, colour, tone, 0.38, vec(0.50, 0.28, 0.78))
    if cloth is None:
        return
    # The cloth over its mouth, drawn in under the lip by a string, with its hem standing out.
    n, rows = 20, 9
    a = np.linspace(0, 2 * pi, n + 1)
    ruff = np.random.default_rng(seed + 1).uniform(0.7, 1.3, n + 1)
    ruff[-1] = ruff[0]
    prof = ((0.03, 1.006), (0.45, 1.006), (0.80, 1.008), (0.905, 1.000), (0.935, 0.965), (0.875, 0.918), (0.91, 0.880), (1.01, 0.80), (1.07, 0.70))
    g = []
    for i, t in enumerate(a):
        row = []
        for j, (q, y) in enumerate(prof):
            fold_ = 0.065 * (0.6 * sin(9 * t + 1.3 * sin(2 * t + seed)) + 0.5 * sin(14 * t + 0.8 * sin(3 * t))) * max(0, j - 4) / 4
            hem = (ruff[i] - 1) * 0.5 * max(0, j - 6) / 2
            row.append(f.at(r * (q + fold_ + hem * 0.3) * cos(t), high * (y - hem * 0.22 + 0.010 * float(noise([(q * 2 * cos(t), seed, q * 2 * sin(t))], seed)[0]) * (j < 4)), r * (q + fold_ + hem * 0.3) * sin(t)))
        g.append(row)
    g = np.array(g)
    k.tint(k.linen, cloth, 0.03)
    k.linen.face([g[i, 0] for i in range(n)], UP, [(0.03 * r * cos(t), 0.03 * r * sin(t)) for t in a[:-1]])
    n_ = grid_normals(g)
    spot = np.array([[1 - 0.7 * np.clip(float(noise([(cos(t) * 2 * q, seed, sin(t) * 2 * q)], seed)[0]) * 1.5, 0, 1) * (1 - vec(0.6, 0.35, 0.95)) for q, _ in prof] for t in a])
    sheet(k.linen, g, lengths(g), k.linen.brush * spot, 0.003, flip=n_[3, 3] @ UP < 0)
    k.tint(k.rope_batch, vec(0.80, 0.66, 0.46), 0.04)
    for e in (-0.003, 0.005):
        tube(k.rope_batch, [f.at(r * 0.925 * cos(t), high * 0.915 + e + 0.002 * sin(4 * t), r * 0.925 * sin(t)) for t in np.linspace(0, 2 * pi, 16)], 0.0040, 3, ends=False)
    q = f.at(r * 0.94 * cos(2.4), high * 0.915, r * 0.94 * sin(2.4))
    out = unit(f.way(cos(2.4), 0, sin(2.4)))
    for e in (-1, 1):
        tube(k.rope_batch, [q, q + out * 0.012 + UP * 0.006 + np.cross(UP, out) * 0.018 * e, q + out * 0.020 - UP * 0.020 + np.cross(UP, out) * 0.026 * e, q + out * 0.016 - UP * 0.055 + np.cross(UP, out) * 0.020 * e], 0.0032, 4)


# What stands on the stand with the basin: X, Z, how broad its foot is, and how far the dark about it goes.
FEET = ((0.27, 0.215, 0.094, 0.085), (0.60, 0.19, 0.074, 0.060), (0.47, 0.36, 0.030, 0.020))


def pressed(m, f, x, z, high, thick, feet, wear, edge=0.004):
    """Round what stands on a board laid down just now the wood goes dark, and the more the nearer. It is the very wood that lies there."""
    (x0, x1), (z0, z1), soft = x, z, hypot(edge, edge)
    to = lambda a, v: ((z1 - z0 - 2 * edge) + 2 * soft + (thick - 2 * edge) + (z1 - edge - v), -(a - x0))
    for cx, cz, foot, grow in feet:
        rings = [[(cx + e * cos(q), cz + e * sin(q)) for q in np.linspace(0, 2 * pi, 19)] for e in (foot - 0.010, foot + 0.006, foot + grow * 0.4, foot + grow)]
        for inner, outer in zip(rings, rings[1:]):
            for q in range(18):
                p = trimmed([inner[q], inner[q + 1], outer[q + 1], outer[q]], z0 + edge, z1 - edge)
                p = [v[::-1] for v in trimmed([v[::-1] for v in p], x0 + edge, x1 - edge)]
                if len(p) > 2:
                    here = [f.at(a, high + 0.0006, b) for a, b in p]
                    dark = [np.interp(hypot(a - cx, b - cz) - foot, (0.006, grow * 0.4, grow * 0.98), (0.30, 0.66, 1.0)) for a, b in p]
                    m.face(here, UP, [to(a, b) for a, b in p], tones=[wear(v) * d * vec(1, 1, 1) for v, d in zip(here, dark)])


def wash(r):
    """A stand with a basin and a jug by the wall to the east, and the towel that the last hands were dried on."""
    k, g = r.k, r.r
    u0, u1, v0, v1, high = 8.44, 8.87, 14.50, 15.28, 0.74
    f = place(u1, 0, v0, -90)  # X along the wall, and Z out into the room.
    long, deep = v1 - v0, u1 - u0
    oak = vec(1.24, 1.20, 1.06)
    worn = lambda p: 1 + 0.12 * float(noise([p * 8], 3)[0])
    board(k, f, (-0.01, long + 0.012), (high - 0.034, high), (0.006, deep * 0.54), oak, 0, parts=6, wear=worn)
    pressed(k.oak, f, (-0.01, long + 0.012), (0.006, deep * 0.54), high, 0.034, FEET, worn)
    board(k, f, (-0.014, long + 0.006), (high - 0.034, high - 0.002), (deep * 0.545, deep + 0.01), oak * 1.08, 0, parts=6, wear=worn)
    pressed(k.oak, f, (-0.014, long + 0.006), (deep * 0.545, deep + 0.01), high - 0.002, 0.032, FEET, worn)
    for x in (0.045, long - 0.045):
        for z in (0.05, deep - 0.05):
            hewn(k, f.at(x, 0, z), f.at(x, high - 0.035, z), 0.045, 0.045, oak * 0.8, up=f.x, wave=0.002, cut=0.35, chip=0.007)
        hewn(k, f.at(x, high - 0.07, 0.07), f.at(x, high - 0.07, deep - 0.07), 0.028, 0.065, oak * 0.75, wave=0.002, chip=0.006, ends=False)
        hewn(k, f.at(x, 0.17, 0.07), f.at(x, 0.17, deep - 0.07), 0.028, 0.045, oak * 0.75, wave=0.002, chip=0.006, ends=False)
    hewn(k, f.at(0.07, high - 0.07, deep - 0.05), f.at(long - 0.07, high - 0.07, deep - 0.05), 0.028, 0.065, oak * 0.78, wave=0.002, chip=0.006, ends=False)
    board(k, f, (0.0, long), (0.195, 0.217), (0.045, deep - 0.045), oak * 0.8, 0, parts=4)
    k.solid(f, (0, long), (0, deep), (0, high))
    k.tint(k.earthen, vec(0.60, 0.53, 0.42), 0.03)
    ring = lambda s, a, y: vec(1, 1, 1) if s < 0.52 else (vec(0.62, 0.45, 0.88) if 0.66 < s < 0.72 else vec(0.86, 0.80, 0.96) if s > 0.72 else vec(1, 1, 1))
    turned(k.earthen, f.on(0.27, high, 0.215), [(0.085, 0), (0.092, 0.006), (0.088, 0.014), (0.150, 0.060), (0.180, 0.088), (0.200, 0.094), (0.202, 0.100), (0.182, 0.098), (0.150, 0.066), (0.118, 0.036), (0.085, 0.020), (0, 0.016)], 28, 0.012, 2, ring, shine=0.60)
    jug(k, f.on(0.60, high, 0.19), 0.085, 0.235, vec(0.30, 0.33, 0.24), turn=0.9, seed=4, tone=lambda s, a, y: 1 - 0.75 * np.exp(-(((a - 0.3) / 0.35) ** 2) - ((y - 0.135) / 0.03) ** 2) * (1 - vec(0.55, 0.3, 1.1)))
    # A cake of grey soap in half a shell of wood, with a lilac edge.
    k.tint(k.wax, vec(0.55, 0.50, 0.50), 0.03)
    block(k, k.wax, f.on(0.47, high, 0.36, turn=18), 0.036, 0.022, 0.024)
    # Under it a pail.
    pail(k, f.on(0.50, 0.217, 0.215), 0.115, 0.20)
    clay = f.on(0.20, 0.217, 0.22)
    crock(k, clay, 0.085, 0.15, vec(0.38, 0.29, 0.22), 21, None, False)
    w = r.w["east"]
    x = w.at(14.98)
    rail(k, w.f, x - 0.34, x + 0.30, 1.46)


def block(k, m, f, a, h, b):
    n, e = 12, 3.2
    prof = ((0.86, 0), (1, 0.25), (1, 0.7), (0.86, 1.0), (0.0, 1.0))
    t = np.linspace(0, 2 * pi, 4 * n // 2 + 1)
    sup = lambda q: np.sign(q) * np.abs(q) ** (2 / e)
    g = np.array([[f.at(a * s * sup(cos(q)), h * y, b * s * sup(sin(q))) for s, y in prof] for q in t])
    sheet(m, g, lengths(g), m.brush, both=False, flip=grid_normals(g)[1, 1] @ (g[1, 1] - f.at(0, h / 2, 0)) < 0)


def pail(k, f, r, high):
    """Staves and two hoops of withy, and a bow to carry it by."""
    k.tint(k.oak, vec(0.70, 0.56, 0.42), 0.04)
    side = lambda t: r * (0.88 + 0.12 * t)
    turned(k.oak, f, [(side(0), 0), (side(0.5), high * 0.5), (side(1), high), (side(1) - 0.012, high), (side(0.2) - 0.012, high * 0.2), (0, high * 0.2)], 18, 0.004, 1, lambda s, a, y: vec(1, 1, 1) * (0.86 + 0.22 * ((int(a / (2 * pi) * 18) * 7) % 5) / 5) * (1 if s < 0.45 else 0.6))
    for t in (0.18, 0.80):
        k.tint(k.oak, vec(0.50, 0.38, 0.25), 0.05)
        tube(k.oak, [f.at((side(t) + 0.003) * cos(q), high * t, (side(t) + 0.004) * sin(q)) for q in np.linspace(0, 2 * pi, 21)], 0.0045, 5, flat=2.4, ends=False)
    k.tint(k.rope_batch, vec(0.7, 0.56, 0.38), 0.04)
    tube(k.rope_batch, bend([f.at(-side(1) + 0.004, high * 0.93, 0), f.at(-side(1) * 0.8, high * 1.18, 0.05), f.at(0, high * 1.10, 0.105), f.at(side(1) * 0.8, high * 1.15, 0.06), f.at(side(1) - 0.004, high * 0.93, 0)], 4), 0.006, 5)


def pegs(k, w, x0, x1, y, at):
    board(k, w.f, (x0, x1), (y - 0.045, y + 0.045), (0.006, 0.030), vec(0.60, 0.50, 0.40), 0, parts=4)
    for a in at:
        k.tint(k.oak, vec(1.15, 0.85, 0.55), 0.06)
        p, q = w.f.at(x0 + a, y, 0.028), w.f.at(x0 + a, y + 0.030, 0.115)
        tube(k.oak, [p, p + (q - p) * 0.6, p + (q - p) * 0.9, q], [0.0095, 0.0085, 0.0115, 0.0085], 8)


def rail(k, w, x0, x1, y):
    """A rod on two arms, and over it the towel that lilac hands were wiped on."""
    for x in (x0 + 0.03, x1 - 0.03):
        board(k, w, (x - 0.014, x + 0.014), (y - 0.055, y + 0.022), (0.004, 0.115), vec(1.00, 0.86, 0.66), 2, parts=2)
    k.tint(k.oak, vec(1.1, 0.82, 0.55), 0.04)
    tube(k.oak, [w.at(x0, y, 0.088), w.at((x0 + x1) / 2, y - 0.003, 0.089), w.at(x1, y + 0.002, 0.088)], 0.011, 8)
    long, front, back = 0.44, 0.56, 0.40
    g = k.r
    f = w.on((x0 + x1) / 2 - 0.02, y + 0.009, 0.088)
    rows = drape.over(31, long, front, back, askew=0.05, sag=0.0, edge=0.011, gather=0.86, rows=20, across=16, bend=0.05, thick=0.007, wall=-0.082)
    hands = [(-0.30, 0.66, 0.10), (0.36, 0.72, 0.08), (-0.10, 0.84, 0.09), (-0.70, 0.78, 0.05), (0.70, 0.88, 0.06)]
    def tone(s_, t):
        stain = min(0.85, sum(np.exp(-(((s_ - u) / 0.30) ** 2) - ((t - b) / e) ** 2) for u, b, e in hands) * (0.8 + 0.8 * float(noise([(s_ * 2.5, 0, t * 9)], 4)[0])))
        c = 1 - stain * (1 - vec(0.48, 0.25, 0.80))
        return c * (vec(0.46, 0.53, 0.80) if 0.905 < t < 0.925 or 0.94 < t < 0.965 or 0.03 < t < 0.06 else 1.0)
    grid = draped(k.linen, f, rows, vec(0.66, 0.595, 0.47), tone)
    for q in range(16):
        # Its fringe.
        for end in (-1, 0):
            e = grid[q, end]
            k.tint(k.linen, vec(0.62, 0.55, 0.43), 0.1)
            tube(k.linen, [e, e - UP * 0.014 + w.x * 0.002, e - UP * g.uniform(0.022, 0.034) + w.x * g.uniform(-0.005, 0.005)], 0.0016, 3, ends=False)


def corner(r):
    """Behind the door: a basket with what was left of the lichen, a broom, and on the pegs over the chest the apron of the one who is gone."""
    k, g = r.k, r.r
    f = place(6.72, 0, 10.96, 24)
    basket(k, f, 0.245, 0.36)
    k.drum(f, 0.24, (0, 0.38))
    sack(r, place(5.90, 0, 15.53, -8))
    broom(k, r)
    cloak(k, r.w["end"], 2.93, 1.74)
    pattens(k)
    wheel(k, place(5.35, 0, 15.09, 91.5))
    w = r.w["west"]
    x = 1.32
    pegs(k, w, x - 0.55, x + 0.49, 1.60, (0.12, 0.40, 0.72, 0.96))
    apron(k, w, x - 0.43 + 0.0, 1.615, 0.075)
    hat(k, w.f.on(x + 0.17, 1.615, 0.075))
    satchel(k, w, x + 0.41, 1.625)
    coil(k, w.f.on(x - 0.15, 1.605, 0.058))


def coil(k, f):
    """A line for washing, wound up by somebody's elbow and hung away."""
    g = np.random.default_rng(71)
    k.tint(k.rope_batch, vec(0.66, 0.52, 0.34), 0.05)
    for j in range(4):
        a, b, z = 0.058 + g.uniform(-0.010, 0.014), 0.165 + g.uniform(-0.02, 0.03), g.uniform(-0.012, 0.014)
        skew = g.uniform(-0.25, 0.25)
        tube(k.rope_batch, [f.at(a * sin(t) * (1 - 0.35 * cos(t)) + skew * 0.05 * (1 - cos(t)), 0.012 - b * (1 - cos(t)), z + 0.006 * sin(2 * t + j)) for t in np.linspace(0, 2 * pi, 17)], 0.0046, 3, ends=False)
    for y in (-0.075, -0.083, -0.091):
        tube(k.rope_batch, [f.at(0.046 * cos(t), y + 0.004 * sin(t), 0.022 * sin(t)) for t in np.linspace(0, 2 * pi, 9)], 0.0046, 4, ends=False)


def tansy(k, f):
    """Dried stalks with button heads, against fleas, hung upside down from a nail with a thread of the lilac wool."""
    g = np.random.default_rng(81)
    k.tint(k.iron, vec(1.6, 1.3, 1.1), 0.05)
    tube(k.iron, [f.at(0, 0, -0.02), f.at(0, 0.004, 0.03)], 0.0028, 5)
    k.tint(k.yarn, DYES[2], 0.02)
    tube(k.yarn, [f.at(0.0, 0.006, 0.022), f.at(0.012, -0.03, 0.022), f.at(0.0, -0.062, 0.026), f.at(-0.012, -0.03, 0.022), f.at(0.0, 0.006, 0.022)], 0.0015, 3, ends=False)
    for e in (0, 0.006):
        tube(k.yarn, [f.at(0.013 * cos(t), -0.060 - e, 0.026 + 0.011 * sin(t)) for t in np.linspace(0, 2 * pi, 9)], 0.0022, 3, ends=False)
    for j in range(12):
        a, far = g.uniform(0, 2 * pi), g.uniform(0.02, 0.095)
        long = g.uniform(0.20, 0.33)
        up = f.at(0.008 * cos(a) - 0.1 * far * cos(a), g.uniform(-0.035, -0.015), 0.026 + 0.006 * sin(a))
        mid = f.at(0.010 * cos(a), -0.063, 0.026 + 0.009 * sin(a))
        end = f.at(far * cos(a), -0.063 - long, max(0.018, 0.030 + far * 0.75 * sin(a)))
        k.tint(k.clay, vec(0.20, 0.17, 0.08), 0.15)
        tube(k.clay, [up, mid, mid * 0.45 + end * 0.55 + f.z * 0.004, end], [0.0016, 0.0018, 0.0014, 0.0011], 3, ends=False)
        for _ in range(4):
            p = end + vec(*g.normal(0, 0.011, 3)) + UP * g.uniform(-0.01, 0.03)
            k.tint(k.clay, vec(0.47, 0.30, 0.055), 0.2)
            e = g.uniform(0.0045, 0.0070)
            n = unit(vec(*g.normal(size=3)) * 0.5 + f.z * 0.8 - UP * 0.5)
            x = unit(np.cross(n, vec(0.2, 0.9, 0.3)))
            y = np.cross(n, x)
            ring = [p + (x * cos(t) + y * sin(t)) * e for t in np.linspace(0, 2 * pi, 6)[:-1]]
            for b, c in zip(ring, ring[1:] + ring[:1]):
                k.clay.face([b, c, p + n * e * 0.7], (b + c) / 2 - p + n * e * 0.6, [(0, 0)] * 3)
        for t in g.uniform(0.15, 0.8, 2):
            q = g.uniform(0, 2 * pi)
            dry_leaf(k, mid * (1 - t) + end * t, unit(f.x * cos(q) + f.z * abs(sin(q)) * 0.7 - UP * 0.8), g.uniform(0.028, 0.045), vec(0.19, 0.18, 0.085))


def basket(k, f, r, high):
    """A carrier's basket of willow with a rope to bear it by, not quite empty."""
    k.tint(k.wicker, vec(0.36, 0.24, 0.13), 0.03)
    shade = lambda s, a, y: vec(1, 1, 1) * (0.72 + 0.3 * min(1, y / 0.1)) if s < 0.5 else vec(0.55, 0.5, 0.45)
    turned(k.wicker, f, [(r * 0.74, 0), (r * 0.80, high * 0.06), (r * 0.90, high * 0.35), (r * 0.97, high * 0.7), (r, high), (r * 0.94, high), (r * 0.90, high * 0.7), (r * 0.84, high * 0.44), (0, high * 0.40)], 26, 0.022, 5, shade)
    # The stakes go up through the brim, which is a plait.
    for j in range(2):
        k.tint(k.wicker, vec(0.40, 0.27, 0.15) * (1 - 0.15 * j), 0.05)
        way = [f.at((r * 0.975 + 0.010 * cos(10 * t + pi * j)) * cos(t), high + 0.006 + 0.010 * sin(10 * t + pi * j), (r * 0.975 + 0.010 * cos(10 * t + pi * j)) * sin(t)) for t in np.linspace(0, 2 * pi, 41)]
        tube(k.wicker, way, 0.0108, 4, ends=False)
    g = k.r
    # Lichen: a heap of crumbs on a heap.
    n, rows = 18, 6
    ring = np.array([[f.at(r * 0.84 * (1 - t) * cos(a), high * 0.47 + 0.055 * (1 - (1 - t) ** 2) + 0.016 * float(noise([(cos(a) * 3 * (1 - t), 1, sin(a) * 3 * (1 - t))], 6)[0]), r * 0.84 * (1 - t) * sin(a)) for t in np.linspace(0, 1, rows)] for a in np.linspace(0, 2 * pi, n + 1)])
    k.tint(k.moss, vec(0.25, 0.28, 0.18), 0.02)
    sheet(k.moss, ring, lengths(ring), k.moss.brush, both=False, flip=grid_normals(ring)[2, 2] @ UP < 0)
    for _ in range(42):
        a, d = g.uniform(0, 2 * pi), r * 0.76 * g.random() ** 0.5
        crumb(k, f.at(d * cos(a), high * 0.47 + 0.055 * (1 - (d / (r * 0.84)) ** 2) - 0.002, d * sin(a)), g.uniform(0.010, 0.022))
    for _ in range(30):
        a, d = g.uniform(0, 2 * pi), r * 0.95 + abs(g.normal(0, 0.09))
        q = f.at(d * cos(a), 0.001, d * sin(a))
        if (q - HOUSE.o) @ HOUSE.x > 5.03:
            crumb(k, q, g.uniform(0.004, 0.010))
    k.tint(k.rope_batch, vec(0.72, 0.56, 0.36), 0.04)
    tube(k.rope_batch, bend([f.at(r * 0.99 * cos(q), high * y, r * 0.99 * sin(q)) + f.way(cos(1.1), 0, sin(1.1)) * o for q, y, o in ((0.75, 0.86, 0.0), (0.80, 0.70, 0.03), (0.95, 0.30, 0.045), (1.15, 0.10, 0.05), (1.40, 0.34, 0.04), (1.50, 0.72, 0.03), (1.52, 0.86, 0.0))], 4), 0.0085, 6)


def sack(r, f):
    """A sack of straw for the bed. It has sunk together against the wall, and its neck is tied with a cord."""
    k = r.k
    n, rows = 44, 24
    girth, tall, high, bag = 1.45, 0.70, 0.47, np.random.default_rng(3)
    a, t, R = np.linspace(0, 2 * pi, n + 1)[:-1], np.linspace(0, 1, rows), girth / (2 * pi)
    rest = np.array([[vec(R * cos(q), tall * s, R * sin(q)) for s in t] for q in a])
    wide, y = np.interp(t, (0, 0.06, 0.3, 0.7, 0.9, 1), (0.78, 1.0, 1.05, 0.95, 0.55, 0.13)), np.interp(t, (0, 0.06, 0.9, 1), (0.0, 0.02, 0.44, high))
    p = np.array([[vec(R * v * cos(q) * 1.12 + 0.05 * s * s, h, R * v * 0.88 * sin(q) - 0.03 * s * s) for v, h, s in zip(wide, y, t)] for q in a])
    p += bag.normal(0, 0.003, p.shape) * np.sin(t * pi)[None, :, None]
    neck = lambda q, e, h: vec(0.032 * e * (1 + 0.22 * sin(11 * q)) * cos(q) + 0.05, high + h, 0.030 * e * (1 + 0.22 * sin(11 * q)) * sin(q) - 0.03)
    for i, q in enumerate(a):
        p[i, 0], p[i, -1] = vec(0.205 * cos(q), 0, 0.160 * sin(q)), neck(q, 1, 0.006 * sin(3 * q))
    held = np.zeros((n, rows), bool)
    held[:, 0] = held[:, -1] = True
    lumps = [(vec(*bag.normal(0, 1, 3)), bag.uniform(0, 6)) for _ in range(7)]

    def blow(p, nn):
        # Straw presses out, most where there is most of it above, until the sack is as full as it was made.
        out = (p - p.mean(0, keepdims=True)) * (1, 0, 1)
        x, z = p[..., 0], p[..., 2]
        full = np.trapezoid(0.5 * abs((x * np.roll(z, -1, 0) - np.roll(x, -1, 0) * z).sum(0)), p[..., 1].mean(0))
        uneven = np.maximum(0.1, 1 + 0.22 * sum(np.sin(p @ (d * 9) + o) for d, o in lumps))
        return nn * np.sign((nn * out).sum(-1).mean()) * (0.0035 * np.clip(6 - 6 * full / 0.055, 0, 1) * np.clip(1 - p[..., 1] / 0.44, 0.02, 1) ** 0.8 * uneven)[..., None]

    p = hang(p, (over(0.0),), pins=held, rest=rest, steps=170, rounds=8, stiff=(1, 0.5, 0.0), damp=0.95, thick=0.002, rub=0.5, blow=blow, around=True, heavy=0.8)
    world = lambda q: q[..., :1] * f.x + q[..., 1:2] * f.y + q[..., 2:] * f.z + f.o
    g = world(np.concatenate([p, p[:1]]))
    k.tint(k.linen, vec(0.44, 0.345, 0.215), 0.0)
    round_ = np.linspace(0, 2 * pi, n + 1)
    dirt = np.array([[(1 - 0.34 * max(0, 1 - g[i, j, 1] / 0.12)) * (1 + 0.12 * float(noise([(cos(q) * 2, s * 4, sin(q) * 2)], 18)[0])) for j, s in enumerate(t)] for i, q in enumerate(round_)])[..., None]
    cloth_ = np.stack(np.meshgrid(np.linspace(0, girth, n + 1), t * tall, indexing="ij"), -1) * 0.5
    sheet(k.linen, g, cloth_, k.linen.brush * dirt, both=False, flip=grid_normals(g)[3, 8] @ (g[3, 8] - g[:, 8].mean(0)) < 0)
    # Over the cord the rest of it stands open, and leans.
    mouth = world(np.array([[neck(q, e, h + 0.008 * sin(4 * q + 1) * (e > 1.5)) + vec(0.5, 0, -0.2) * h * h * 3 for e, h in ((1, 0), (0.95, 0.012), (1.35, 0.040), (1.9, 0.078), (2.3, 0.105))] for q in round_]))
    k.tint(k.linen, vec(0.38, 0.295, 0.18), 0.0)
    sheet(k.linen, mouth, lengths(mouth) * 0.5, k.linen.brush, 0.003, flip=False)
    k.tint(k.rope_batch, vec(0.75, 0.6, 0.4), 0.04)
    for e in (-0.004, 0.006):
        tube(k.rope_batch, [f.at(*(neck(q, 1.16, e + 0.004))) for q in np.linspace(0, 2 * pi, 15)], 0.0042, 5, ends=False)
    k.tint(k.straw, vec(0.55, 0.42, 0.20), 0.1)
    c = mouth[:-1, -2].mean(0)
    for _ in range(12):
        q = k.r
        d = vec(q.normal(0, 0.04), q.uniform(0.02, 0.07), q.normal(0, 0.04))
        o = c + vec(q.normal(0, 0.020), -0.03, q.normal(0, 0.018))
        tube(k.straw, [o, o + d * 0.5, o + d + vec(0, -0.01, 0)], 0.0017, 3, ends=False)
    # Ends of straw have come out through the weave.
    k.tint(k.straw, vec(0.66, 0.52, 0.27), 0.15)
    ways = grid_normals(g)
    ways = ways * np.sign(np.sum(ways[:, 8] * (g[:, 8] - g[:-1, 8].mean(0)), -1).sum())
    q = np.random.default_rng(23)
    for _ in range(34):
        i, j = int(q.integers(n)), int(q.integers(2, 13))
        p, d = g[i, j], ways[i, j]
        tube(k.straw, [p - d * 0.004, p + d * q.uniform(0.006, 0.022) + vec(*q.normal(0, 0.009, 3))], 0.0009, 3, ends=False)
    k.solid(f, (-0.23, 0.28), (-0.22, 0.17), (0, 0.52))


def cloak(k, w, x, y):
    """A cloak of undyed wool, that has been out in all weathers, by the loop at its neck on a peg by the door."""
    f = w.f.on(x, y, 0.0)
    soft = lambda q: np.clip(q, 0, 1) ** 2 * (3 - 2 * np.clip(q, 0, 1))
    board(k, f, (-0.085, 0.085), (-0.040, 0.030), (0.0, 0.020), SOOTED * 1.3, 0, parts=1)
    k.tint(k.oak, SOOTED * 1.8, 0.05)
    tube(k.oak, [f.at(0, -0.006, 0.015), f.at(0, 0.010, 0.085)], [0.011, 0.009], 7)
    # It hangs in folds, round in front and narrow behind, no two of a size, and they drift together on their way down. The one shoulder has slid,
    # and the hem is crooked.
    nt, ns, long, wide, deep = 17, 37, 1.06, 0.40, 0.074
    ts, ss = np.linspace(0, 1, nt), np.linspace(0, 1, ns)
    # Some folds begin far down, and some have gone before the hem.
    g = np.random.default_rng(5)
    h, big, first = g.uniform(0, 2 * pi, 12), g.uniform(0.35, 1.45, 12), g.uniform(-0.1, 0.50, 12)
    gone = g.uniform(0, 0.75, 12) * (g.random(12) < 0.5)
    grid, lie = np.zeros((nt, ns, 3)), np.zeros((nt, ns))
    for i, t in enumerate(ts):
        for j, q in enumerate(ss):
            at = q + 0.055 * sin(2 * pi * q + h[0] + 0.8 * t) + 0.024 * sin(4 * pi * q + h[1] + 2.2 * t) + 0.06 * (t - 0.4) * sin(3 * pi * q + h[2])
            fold_ = 4.3 * at + 1.3 * t * sin(2 * pi * q + h[3]) / (2 * pi)
            no, fold_ = int(fold_ // 1) % 12, fold_ % 1
            out_, top = sin(pi * fold_) ** 0.85, exp(-t / 0.13)
            amp = deep * (0.25 + 0.75 * soft(t / 0.5)) * big[no] * (0.18 + 0.82 * soft((t - first[no]) / 0.30)) * (1 - gone[no] * soft((t - 0.55) / 0.45)) * (1 - 0.22 * soft((t - 0.7) / 0.3))
            broad = 0.050 + 0.15 * soft(t / 0.24) ** 0.9 + (wide - 0.20) * t**0.9
            drop = long * t + 0.24 * abs(q - 0.5) * (1 - 0.78 * t) * soft(t / 0.12) * (1.45 if q < 0.5 else 0.55)
            # It pulls aslant from the peg to the shoulder that has slid.
            pull = 0.016 * sin(2 * pi * (3.1 * t + 1.9 * q) + h[8]) * exp(-(((t - 0.28) / 0.16) ** 2)) * (1 - q)
            grid[i, j] = f.at(
                broad * (q - 0.5) - 0.020 * soft(t / 0.25) - 0.030 * t * t + amp * 0.32 * sin(2 * pi * fold_) * soft(t / 0.3) + 0.020 * sin(5 * t + h[7] + 3 * q) * t,
                0.020 - drop - 0.014 * sin(2.4 * pi * q + h[5]) * t**3 + 0.008 * (out_ - 0.5) * t**3,
                0.022 + 0.045 * top + 0.018 * t + amp * out_ * (1 - 0.6 * top) + 0.010 * (0.5 + 0.5 * sin(18 * pi * q + h[4])) * top + 0.014 * sin(7 * t + 4 * q + h[6]) * t + pull)
            lie[i, j] = min(1, amp / 0.07) * (out_ - 0.5) + 0.5
    tone = np.array([[(0.40 + 0.70 * lie[i, j]) * (1 + 0.24 * soft((t - 0.80) / 0.2) - 0.12 * (0.91 < t < 0.95) + 0.16 * float(noise([(q * 3, t * 4, 2)], 12)[0])) for j, q in enumerate(ss)] for i, t in enumerate(ts)])
    k.tint(k.lilwool, vec(0.205, 0.165, 0.125), 0.0)
    piece = np.ones((nt - 1, ns - 1, 3))
    piece[11:14, 8:13] = vec(1.25, 1.06, 1.15)
    sheet(k.lilwool, grid, lengths(grid), k.lilwool.brush * tone[..., None], 0.005, by_face=piece, flip=np.median((grid_normals(grid) @ f.z)[5:]) < 0)
    # Its hood hangs down in front, fallen together, with creases in it and its point to one side.
    h = np.random.default_rng(4).uniform(0, 2 * pi, 8)
    hood, shade_ = np.zeros((10, 17, 3)), np.zeros((10, 17))
    for i, t in enumerate(np.linspace(0, 1, 10)):
        for j, q in enumerate(np.linspace(0, 1, 17)):
            a = pi * (q - 0.5)
            crease = abs(sin(2.4 * a + h[0] + 2.2 * t)) ** 0.7 * sin(pi * min(1, t * 1.1 + 0.05))
            hood[i, j] = f.at(
                (0.030 + 0.062 * soft(t / 0.45)) * (1 - 0.42 * soft((t - 0.55) / 0.45)) * sin(a) + 0.050 * t * t - 0.010 * sin(3 * t),
                0.018 - 0.215 * t - 0.040 * q * t - 0.018 * (1 - cos(a)) * (1 - t) + 0.022 * abs(sin(a)) * t + 0.012 * sin(3 * a + h[1]) * t,
                0.074 + 0.034 * max(0, cos(a)) ** 0.7 * (0.45 + 0.75 * sin(pi * (0.05 + 0.75 * t))) - 0.013 * crease)
            shade_[i, j] = (1.02 - 0.26 * crease - 0.25 * abs(a / 1.57) ** 3) * (0.80 + 0.25 * t)
    k.tint(k.lilwool, vec(0.185, 0.148, 0.112), 0.0)
    sheet(k.lilwool, hood, lengths(hood), k.lilwool.brush * shade_[..., None], both=False, flip=grid_normals(hood)[3, 8] @ f.z < 0)
    # Its collar, folded down over the gathers.
    k.tint(k.lilwool, vec(0.165, 0.130, 0.100), 0.0)
    tube(k.lilwool, bend([f.at(-0.048, -0.020, 0.072), f.at(-0.030, 0.016, 0.098), f.at(0.0, 0.026, 0.104), f.at(0.032, 0.014, 0.098), f.at(0.050, -0.024, 0.070)], 2), 0.0150, 7, flat=0.8)


def pattens(k):
    """What one ties under one's shoes when the lane is deep: soles of wood on two blocks, with a strap."""
    for u, turn_, s in ((6.28, 8, 1), (6.41, -9, -1)):
        f = place(u, 0, 15.50 + 0.03 * s, turn_)
        k.oak.kind = CLEFT
        for z in (-0.070, 0.062):
            board(k, f, (-0.033, 0.033), (0.0, 0.030), (z - 0.016, z + 0.016), vec(0.55, 0.47, 0.38), 0, parts=1)
        k.tint(k.oak, vec(0.98, 0.84, 0.66), 0.05)
        half = lambda z: np.interp(z, (-0.125, -0.10, -0.03, 0.05, 0.10, 0.135), (0.020, 0.032, 0.029, 0.045, 0.036, 0.010))
        zs = (-0.125, -0.10, -0.03, 0.05, 0.10, 0.135)
        ring = [(half(z), z) for z in zs] + [(-half(z), z) for z in zs[::-1]]
        k.oak.face([f.at(a, 0.046, b) for a, b in ring], UP, ring)
        for (a0, b0), (a1, b1) in zip(ring, ring[1:] + ring[:1]):
            k.oak.face([f.at(a0, 0.030, b0), f.at(a1, 0.030, b1), f.at(a1, 0.046, b1), f.at(a0, 0.046, b0)], f.way(a0 + a1, 0, (b0 + b1) * 0.3), [(0.0, b0), (0.0, b1), (0.016, b1), (0.016, b0)], tones=[0.8] * 4)
        k.tint(k.hide, vec(0.13, 0.085, 0.055), 0.03)
        tube(k.hide, bend([f.at(-0.044, 0.040, 0.045), f.at(-0.036, 0.080, 0.050), f.at(0.0, 0.098 + 0.006 * s, 0.052), f.at(0.036, 0.078, 0.050), f.at(0.044, 0.040, 0.045)], 2), 0.0125, 4, flat=0.22, ends=False, up=f.z)
    k.oak.kind = None


def wheel(k, f):
    """A great wheel, as one stands at and spins on: a hoop of split ash on a low bench, and at the other end the spindle with what was being spun. It was too
    large to take along."""
    g = np.random.default_rng(12)
    oak = vec(0.92, 0.76, 0.58)
    k.oak.kind = CLEFT
    top, hub, r = 0.40, vec(0.14, 0.775, 0.0), 0.315
    board(k, f, (-0.47, 0.47), (top - 0.034, top), (-0.062, 0.062), oak, 0, parts=5, wear=None)
    for x, z, a, b in ((-0.40, 0.040, -0.05, 0.10), (-0.40, -0.040, -0.05, -0.10), (0.40, 0.0, 0.05, 0.0)):
        k.tint(k.oak, oak * 0.85, 0.08)
        tube(k.oak, [f.at(x + a, 0.0, z + b), f.at(x + a * 0.5, top * 0.5, z + b * 0.5), f.at(x, top - 0.02, z)], [0.0135, 0.0165, 0.0135], 7)
    # The post that bears it, and the axle.
    k.tint(k.oak, oak * 0.95, 0.05)
    tube(k.oak, [f.at(hub[0], top - 0.04, -0.045), f.at(hub[0], top + 0.10, -0.045), f.at(hub[0], hub[1] - 0.05, -0.045), f.at(hub[0], hub[1] + 0.045, -0.045)], [0.016, 0.022, 0.017, 0.020], 8)
    tube(k.oak, [f.at(hub[0], hub[1], -0.085), f.at(hub[0], hub[1], 0.045)], 0.0085, 7)
    turned(k.oak, f.on(hub[0], hub[1], -0.024, pitch=90), [(0.0, 0.0), (0.024, 0.0), (0.034, 0.012), (0.034, 0.036), (0.024, 0.048), (0, 0.048)], 10)
    # The hoop: thin and broad, and its two ends are lapped and sewn.
    n = 32
    k.tint(k.oak, oak * 1.10, 0.0)
    wob = lambda a: 0.004 * sin(2 * a + 1) + 0.002 * sin(5 * a)
    at = lambda a, q, z: f.at(hub[0] + (r + q + wob(a) * 0.5) * cos(a), hub[1] + (r + q + wob(a) * 0.5) * sin(a), z + wob(a))
    angle = np.linspace(0, 2 * pi, n + 1)
    hoop = np.array([[at(a, q, z) for q, z in ((0, -0.021), (0.0055, -0.021), (0.0055, 0.021), (0, 0.021), (0, -0.021))] for a in angle])
    for j, (a_, b_) in enumerate(((0, 1), (1, 2), (2, 3), (3, 4))):
        gr = hoop[:, [a_, b_]]
        mid = gr[3].mean(0) - f.at(*hub)
        out = (-f.z, None, f.z, None)[j]
        way = out if out is not None else mid * (1 if j == 1 else -1)
        sheet(k.oak, gr, np.array([[(0.02 * b, r * a) for b in (0, 1)] for a in angle]), k.oak.brush * (1.0 if j in (1, 3) else 0.85), both=False, flip=grid_normals(gr)[3, 0] @ way < 0)
    for i in range(10):
        a = 2 * pi * (i + 0.3) / 10
        k.tint(k.oak, oak, 0.10)
        tube(k.oak, [at(a, -r + 0.026, 0.0), at(a, -r * 0.45, 0.002), at(a, 0.001, 0.0)], [0.0078, 0.0062, 0.0050], 5, ends=False)
    # Two small posts with the spindle between them, on it its whorl and a cop of thread, and the band that goes round both.
    tip = vec(-0.36, 0.585, 0.0)
    for z in (-0.036, 0.036):
        k.tint(k.oak, oak * 0.95, 0.06)
        tube(k.oak, [f.at(tip[0], top - 0.03, z), f.at(tip[0], top + 0.07, z), f.at(tip[0], top + 0.15, z), f.at(tip[0], tip[1] + 0.045, z)], [0.0115, 0.0135, 0.0100, 0.0120], 7)
    k.tint(k.iron, vec(2.6, 2.2, 1.9), 0.03)
    tube(k.iron, [f.at(tip[0], tip[1], -0.060), f.at(tip[0], tip[1] + 0.002, 0.10), f.at(tip[0], tip[1] + 0.006, 0.205)], [0.0032, 0.0030, 0.0010], 5)
    turned(k.oak, f.on(tip[0], tip[1], -0.008, pitch=90), [(0, 0), (0.014, 0), (0.010, 0.008), (0.014, 0.016), (0, 0.016)], 8)
    k.tint(k.yarn, DYES[1], 0.0)
    turned(k.yarn, f.on(tip[0], tip[1] + 0.001, 0.045, pitch=90), [(0.004, 0), (0.021, 0.012), (0.025, 0.030), (0.016, 0.066), (0.0045, 0.100)], 11, 0.05, 4)
    k.tint(k.rope_batch, vec(0.70, 0.62, 0.48), 0.0)
    lean = atan2(hub[1] - tip[1], hub[0] - tip[0])
    far = np.linspace(lean - pi / 2 - 0.45, lean + pi / 2 + 0.45, 19)
    band = [at(a, 0.0068, 0.0) for a in far]
    tube(k.rope_batch, [f.at(tip[0] + 0.011 * cos(a), tip[1] + 0.011 * sin(a), 0.0) for a in (lean + pi / 2 + 0.4, lean + pi, lean + 3 * pi / 2 - 0.4)][::-1] + band + [f.at(tip[0] + 0.011 * cos(lean + pi / 2 + 0.4), tip[1] + 0.011 * sin(lean + pi / 2 + 0.4), 0.0)], 0.0016, 3, ends=False)
    # A thread that broke, and hangs from the tip.
    k.tint(k.yarn, DYES[1], 0.0)
    tube(k.yarn, bend([f.at(tip[0], tip[1] + 0.004, 0.17), f.at(tip[0] - 0.01, tip[1] - 0.06, 0.185), f.at(tip[0] + 0.004, tip[1] - 0.17, 0.180), f.at(tip[0] - 0.012, tip[1] - 0.27, 0.186)], 2), 0.0009, 3, ends=False)
    k.oak.kind = None
    k.solid(f, (-0.47, 0.47), (-0.14, 0.14), (0, 0.9))


def broom(k, r):
    """Birch twigs on a stick, in the corner."""
    g = k.r
    a, b = HOUSE.at(5.20, 0.30, 15.55), HOUSE.at(5.085, 1.42, 15.71)
    k.tint(k.oak, vec(1.0, 0.76, 0.52), 0.05)
    tube(k.oak, [a + (b - a) * t + HOUSE.x * 0.008 * sin(4 * t) for t in np.linspace(-0.05, 1, 7)], 0.0125, 7)
    way = unit(b - a)
    x = unit(np.cross(way, HOUSE.z))
    z = np.cross(way, x)
    for j in range(46):
        q, e = g.uniform(0, 2 * pi), g.uniform(0.2, 1)
        out = x * cos(q) + z * sin(q)
        p0 = a + way * 0.10 + out * 0.022 * e
        p1 = a - way * 0.06 + out * 0.032 * e
        p2 = a - way * g.uniform(0.23, 0.315) + out * (0.055 + 0.03 * g.random()) * e
        p2[1] = max(p2[1], 0.006)
        k.tint(k.clay, vec(0.13, 0.085, 0.05) * g.uniform(0.7, 1.5), 0.05)
        tube(k.clay, [p0, p1, p2], [0.0036, 0.0030, 0.0015], 3, ends=False)
    k.tint(k.wicker, vec(0.40, 0.28, 0.16), 0.05)
    for s in (0.02, 0.07):
        tube(k.wicker, [a + way * s + x * 0.030 * cos(t) + z * 0.030 * sin(t) for t in np.linspace(0, 2 * pi, 12)], 0.0045, 4, ends=False)


def apron(k, w, x, y, z):
    """Coarse linen that was cream once, gathered into a band, which is over the peg with its two long ends hanging. The front of it tells what its owner did."""
    f = w.f.on(x, y + 0.006, 0.0)
    g = np.random.default_rng(17)
    h = g.uniform(0, 2 * pi, 6)
    soft = lambda q: np.clip(q, 0, 1) ** 2 * (3 - 2 * np.clip(q, 0, 1))
    rows = []
    for t in np.linspace(0, 1, 16) ** 1.1:
        row = []
        for s in np.linspace(0, 1, 26):
            # Drawn together at the peg. Lower down the folds run into each other, two and two, and the cloth goes out.
            low = soft((t - 0.25) / 0.6)
            q = 2 * pi * (3.6 * s + 0.30 * sin(2 * pi * s + h[0]) + 0.10 * sin(4 * pi * s + 2.2 * t + h[1])) + h[1] + 1.6 * t
            half = 2 * pi * (1.55 * s + 0.20 * sin(2 * pi * s + h[3] + t)) + h[2] + 0.9 * t
            fold_ = (1 - 0.50 * low) * (0.75 * sin(q) + 0.2 * sin(2 * q + h[2])) + (0.25 + 1.0 * low) * sin(half)
            deep = 0.007 + 0.022 * soft(t / 0.45)
            wide = 0.026 + 0.245 * soft(t / 0.80) ** 0.75
            long = 0.74 * (1 - 0.10 * (1 - sin(pi * (0.10 + 0.8 * s))) * t) * (1 + 0.012 * sin(5 * s + h[4]) + 0.010 * sin(13 * s + h[5]))
            row.append((wide * (s - 0.5) + 0.013 * soft(t / 0.3) * ((1 - low) * cos(q) + 0.6 * low * cos(half)) + 0.034 * t * (s - 0.2), 0.004 - long * t, max(0.010, z - 0.052 + deep * (1.15 + fold_) + 0.030 * soft(1 - t / 0.16))))
        rows.append(row)
    drops = [(0.0, 0.42, 0.45, 0.17), (-0.40, 0.55, 0.30, 0.14), (0.45, 0.60, 0.28, 0.11), (0.10, 0.82, 0.50, 0.09), (-0.1, 0.25, 0.22, 0.06)]
    def tone(a, b):
        stain = min(0.92, sum(np.exp(-(((a - u) / e) ** 2) - ((b - v) / h) ** 2) for u, v, e, h in drops) * (0.75 + 0.9 * float(noise([(a * 4, 0, b * 9)], 14)[0])))
        return (1 - stain * (1 - vec(0.40, 0.20, 0.72))) * (0.86 if b < 0.05 or b > 0.97 else 1.0)
    grid = draped(k.linen, f, rows, vec(0.56, 0.49, 0.37), tone)
    k.tint(k.linen, vec(0.50, 0.44, 0.33), 0.0)
    tube(k.linen, grid[:, 0], 0.0085, 5, flat=0.45, ends=False)
    for i, e, l in ((0, -1, 0.46), (-1, 1, 0.38)):
        q = grid[i, 0]
        tube(k.linen, bend([q, q - UP * 0.08 + w.f.x * 0.010 * e + w.f.z * 0.012, q - UP * l * 0.6 + w.f.x * 0.004 * e + w.f.z * 0.020, q - UP * l + w.f.x * 0.018 * e + w.f.z * 0.014], 4), 0.0060, 4, flat=0.3)


def hat(k, f):
    """A straw hat for the road, with a broad brim, hung by its crown."""
    k.tint(k.straw, vec(0.62, 0.47, 0.24), 0.03)
    g = f.on(0.01, -0.075, 0.035, pitch=-76, roll=9)
    if (g.at(0, 1, 0) - g.at(0, 0, 0)) @ f.z < 0:
        g = f.on(0.01, -0.075, 0.035, pitch=76, roll=9)
    edge = lambda s, a, y: vec(1, 1, 1) * (0.95 + 0.08 * sin(3 * a))
    turned(k.straw, g, [(0.0, 0.088), (0.082, 0.045), (0.088, -0.002), (0.15, -0.006), (0.194, 0.002), (0.192, 0.006), (0.15, 0.0), (0.105, 0.004), (0.092, 0.012), (0.088, 0.05), (0.078, 0.08), (0.05, 0.095), (0.0, 0.098)], 28, 0.02, 8, edge, crease=0.6, uv=2.4)
    k.tint(k.lilwool, DYES[4] * 1.2, 0.02)
    ring = [g.at(0.0925 * cos(t), 0.020, 0.0925 * sin(t)) for t in np.linspace(0, 2 * pi, 25)]
    tube(k.lilwool, ring, 0.0035, 4, flat=3.0, ends=False, up=g.y)


def satchel(k, w, x, y):
    """A bag of leather with its strap over the peg."""
    f = w.f.on(x, y - 0.66, 0.062)
    k.tint(k.hide, vec(0.20, 0.115, 0.062), 0.03)
    a, b, d = 0.135, 0.11, 0.045
    t = np.linspace(0, 2 * pi, 29)
    sup = lambda q, e: np.sign(q) * np.abs(q) ** (2 / e)
    prof = np.linspace(-1, 1, 11)
    fat = lambda s: max(0.0, 1 - abs(s) ** 3.2) ** 0.5
    # Flat and full, like a cushion: rings from the back to the front.
    g = np.array([[f.at(a * fat(s * 0.985) * sup(cos(q), 3.4) * (0.95 + 0.05 * s), b * fat(s * 0.985) * sup(sin(q), 3.4) * (1 - 0.06 * (sin(q) < 0) * 0) - 0.006 * (sin(q) < 0), d * s) for s in prof] for q in t])
    flip = grid_normals(g)[3, 5] @ (g[3, 5] - f.o) < 0
    sheet(k.hide, g, lengths(g), k.hide.brush, both=False, flip=flip)
    # Its flap lies on it all the way, over the edge at the top and down to a round hem.
    def front(x, y):
        q = ((abs(x) / a) ** 3.4 + (abs(y) / b) ** 3.4) ** (1 / 3.4)
        return d * max(0.0, 1 - min(1, q) ** 2) ** (1 / 3.2) / 0.985

    xs, ys = np.linspace(-1, 1, 13), np.linspace(0, 1, 8)
    rows_ = []
    for s in xs:
        row = []
        high_ = b * 0.985 * (1 - abs(s) ** 3.4 * 0.72) ** (1 / 3.4)
        low_ = -0.030 * (1 - abs(s) ** 2.6) + 0.030 * abs(s) ** 2.6
        for q in ys:
            x_, y_ = a * 0.955 * s, high_ + (low_ - high_) * q
            row.append(f.at(x_, y_, front(x_, y_) + 0.0035 + 0.0025 * max(0, sin(4 * s + 1)) * q))
        rows_.append(row)
    p = np.array(rows_)
    k.tint(k.hide, vec(0.150, 0.090, 0.052), 0.0)
    worn_ = np.array([[1 + 0.35 * (q > 0.99) - 0.30 * (0.80 < q < 0.90) for q in ys] for _ in xs])[..., None]
    sheet(k.hide, p, lengths(p), k.hide.brush * worn_, 0.0035, flip=grid_normals(p)[6, 5] @ f.z < 0)
    k.tint(k.iron, vec(8, 6.2, 3.6), 0.04)
    turned(k.iron, f.on(0, -0.012, d + 0.0045, pitch=90), [(0.011, 0), (0.009, 0.004), (0, 0.006)], 9)
    k.tint(k.hide, vec(0.17, 0.095, 0.05), 0.03)
    hook = w.f.at(x, y + 0.012, 0.095)
    for s in (-1, 1):
        tube(k.hide, bend([f.at(s * a * 0.93, b * 0.55, 0.0), f.at(s * a * 0.86, b * 1.4, 0.006), f.at(s * a * 0.42, 0.42, 0.018), f.at(s * 0.018, 0.64, 0.032), hook + UP * 0.006], 4), 0.011, 5, flat=0.25, ends=False, up=w.f.x)


def small(r):
    """What makes it a room that people have been in."""
    k, g = r.k, r.r
    # Under the wool: jars, tied over, and a tray with an old sheet in it, to save the floor. It did not.
    crock(k, place(8.60, 0, 11.52, 10), 0.145, 0.33, vec(0.42, 0.315, 0.235), 31, vec(0.55, 0.47, 0.36))
    crock(k, place(8.68, 0, 11.90, 70), 0.115, 0.25, vec(0.37, 0.315, 0.255), 34, vec(0.60, 0.53, 0.42))
    crock(k, place(8.50, 0, 13.78, 200), 0.125, 0.22, vec(0.44, 0.325, 0.245), 37)
    for u, v, rad, high in ((8.60, 11.52, 0.145, 0.33), (8.68, 11.90, 0.115, 0.25), (8.50, 13.78, 0.125, 0.22)):
        k.drum(place(u, 0, v), rad, (0, high))
    tray(r)
    # By the foot of the bed a pair of shoes, stepped out of, and the pot for the night by the chest.
    for s, u, v, turn in ((0, 6.63, 12.80, 16), (1, 6.78, 12.90, -24)):
        shoe(k, place(u, 0, v, turn), 1 if s else -1)
    pot = place(5.22, 0, 14.66)
    k.tint(k.earthen, vec(0.50, 0.42, 0.28), 0.03)
    turned(k.earthen, pot, [(0.070, 0), (0.078, 0.006), (0.108, 0.060), (0.112, 0.100), (0.098, 0.145), (0.108, 0.165), (0.126, 0.170), (0.124, 0.176), (0.098, 0.172), (0.088, 0.145), (0.100, 0.09), (0, 0.04)], 22, 0.02, 9, lambda s, a, y: vec(1, 1, 1) if s < 0.55 else vec(0.42, 0.38, 0.32))
    tube(k.earthen, bend([pot.at(0.100, 0.152, 0), pot.at(0.150, 0.150, 0), pot.at(0.165, 0.115, 0), pot.at(0.145, 0.082, 0), pot.at(0.108, 0.075, 0)], 4), 0.0095, 6, flat=0.65, ends=False)
    k.drum(pot, 0.12, (0, 0.18))
    mat(k, place(7.12, 0, 12.17, 5.5))
    # The hand of the last one, on the lime by the door and over the bed, where the nights were counted with a finger.
    hand(k, r.skin["end"], 1.33, 1.34, 0.30)
    w = r.skin["west"]
    for j in range(11):
        x, y = 3.86 + 0.030 * (j % 6) + g.uniform(-0.004, 0.004), 1.335 - 0.050 * (j // 6) + g.uniform(-0.005, 0.005)
        blob(k, w, x, y, g.uniform(0.0065, 0.0085), vec(0.17, 0.055, 0.30) * g.uniform(0.8, 1.6), 0.0028, 9, 1.35, 0.14, g.uniform(-0.3, 0.3))
    nails(r)
    twigs(r)
    tansy(k, r.w["west"].f.on(4.62, 1.74, 0.0))


def clutter(r):
    """What gathers where wool is made into something: on the chest, by the basin, and along the walls."""
    k, g = r.k, np.random.default_rng(91)
    u0, u1, v0, v1 = CHEST
    top = place(u0, 0, v1, 90).on(0, 0.503, 0)
    carder(k, top.on(0.815, 0.0, 0.110, turn=78), g)
    carder(k, top.on(0.822, 0.037, 0.118, turn=97, roll=180), g)
    k.tint(k.lilwool, vec(0.66, 0.61, 0.50), 0.02)
    heap(k.lilwool, top.on(0.818, 0.008, 0.114, turn=78), 0.100, 0.052, 0.024, 5, 15, 5)
    stocking(k, top.on(0.655, 0.0, 0.258, turn=3))
    shears(k, top.on(0.585, 0.0, 0.345, turn=-38))
    fleeces(k, place(5.86, 0, 14.66, 30))
    keg(k, place(7.40, 0, 10.715, 10), 0.118, 0.315)
    # By the basin: a comb of horn with teeth gone, twigs of hazel for the mouth, and a rag for the floor.
    u0, u1, v0, v1, high = 8.44, 8.87, 14.50, 15.28, 0.74
    f = place(u1, 0, v0, -90).on(0, high, 0)
    strip(k, f.on(0.672, 0.0, u1 - u0 - 0.045, turn=-7), 0.155, 0.36, vec(0.43, 0.37, 0.36), 83, 0.92, box((-0.01, -high, 0), (v1 - v0 + 0.01, 0, u1 - u0 + 0.01), 0.004, f))
    c = f.on(0.085, 0.0, 0.385, turn=21)
    block(k, k.wax, c, 0.052, 0.0045, 0.0085)
    for j in range(24):
        if j in (4, 5, 15):
            continue
        x = -0.046 + 0.004 * j
        k.tint(k.wax, vec(0.42, 0.33, 0.20), 0.08)
        k.wax.face([c.at(x - 0.0012, 0.0030, 0.006), c.at(x - 0.0006, 0.0018, 0.029), c.at(x + 0.0006, 0.0018, 0.029), c.at(x + 0.0012, 0.0030, 0.006)], UP, [(0, 0)] * 4)
    c = f.on(0.715, 0.0, 0.085)
    k.tint(k.oak, vec(0.95, 0.72, 0.50), 0.05)
    turned(k.oak, c, [(0.026, 0), (0.029, 0.004), (0.030, 0.040), (0.033, 0.072), (0.030, 0.072), (0.026, 0.040), (0, 0.030)], 14, 0.02, 4, lambda s, a, y: vec(1, 1, 1) * (1 if s < 0.52 else 0.45))
    for j, (a, l) in enumerate(((0.3, 0.115), (1.9, 0.100), (3.6, 0.125), (4.9, 0.095))):
        k.tint(k.oak, vec(0.72, 0.52, 0.36), 0.2)
        tube(k.oak, [c.at(-0.016 * cos(a), 0.034, -0.016 * sin(a)), c.at(0.027 * cos(a), l, 0.027 * sin(a))], [0.0028, 0.0022], 4)
    # Poles that the wool was turned with in the bath, purple as far as they went in.
    for a, b, e in ((HOUSE.at(8.735, 0.012, 13.545), HOUSE.at(8.868, 1.24, 13.475), 0.0125), (HOUSE.at(8.715, 0.012, 13.600), HOUSE.at(8.866, 1.35, 13.690), 0.0140)):
        ts = (0, 0.10, 0.20, 0.27, 0.34, 0.6, 0.8, 1.0)
        k.tint(k.oak, vec(0.98, 0.78, 0.56), 0.05)
        tube(k.oak, [a + (b - a) * t + vec(0, 0, 0.006 * sin(5 * t)) for t in ts], [e * q for q in (0.9, 1.05, 1.0, 0.96, 1.0, 1.05, 1.0, 0.8)], 7, tones=[vec(0.36, 0.17, 0.52)] * 2 + [vec(0.40, 0.20, 0.58), vec(0.50, 0.28, 0.66), vec(0.86, 0.78, 0.92)] + [vec(1, 1, 1)] * 3)
    w = r.w["east"]
    samples(k, w.f.on(w.at(11.38), 1.475, 0.0, roll=-1.5))
    onions(k, r.w["end"].f.on(0.775, 1.455, 0.0))


def carder(k, f, g):
    """One of a pair of cards: a board with a handle, and a leather on it full of hooks of wire."""
    oak = vec(0.90, 0.70, 0.50)
    board(k, f, (-0.108, 0.108), (0.0, 0.010), (-0.052, 0.052), oak, 0, parts=2)
    k.tint(k.oak, oak * 0.95, 0.05)
    tube(k.oak, [f.at(0, 0.006, 0.040), f.at(0, 0.007, 0.095), f.at(0.002, 0.008, 0.150), f.at(0.003, 0.008, 0.180), f.at(0.003, 0.008, 0.188)], [0.0075, 0.0085, 0.0120, 0.0110, 0.0060], 7)
    k.tint(k.hide, vec(0.20, 0.135, 0.085), 0.05)
    k.hide.face([f.at(x, 0.0108, z) for x, z in ((-0.098, -0.043), (0.098, -0.043), (0.098, 0.043), (-0.098, 0.043))], f.y, [(0, 0), (0.196, 0), (0.196, 0.086), (0, 0.086)])
    for j in range(9):
        z = -0.038 + 0.0095 * j
        k.tint(k.iron, vec(5.0, 4.6, 4.2), 0.25)
        for e in (-1, 1):
            k.iron.face([f.at(-0.095, 0.0108, z), f.at(0.095, 0.0108, z), f.at(0.095, 0.0195, z + 0.003), f.at(-0.095, 0.0195, z + 0.003)][::e], f.z * e, [(0, 0)] * 4)


def heap(m, f, a, b, high, seed, n, rows, colour=1.0):
    """Wool as it comes: a soft heap, with lumps in it."""
    lump = lambda q, t: 1 + 0.30 * float(noise([(cos(q) * 1.7, t * 2.2 + seed, sin(q) * 1.7)], seed)[0]) + 0.16 * float(noise([(cos(q) * 4.5, t * 5 + seed, sin(q) * 4.5)], seed + 1)[0])
    angle = np.linspace(0, 2 * pi, n + 1)
    grid = np.array([[f.at(a * cos(t * pi / 2) ** 0.7 * cos(q) * lump(q, t * 0.6), high * sin(t * pi / 2) * lump(q * (1 - t), t), b * cos(t * pi / 2) ** 0.7 * sin(q) * lump(q, t * 0.6)) for t in np.linspace(0, 1, rows)] for q in angle])
    grid[-1] = grid[0]
    grid[:, -1] = grid[:, -1].mean(0)
    tone = np.array([[0.62 + 0.40 * t + 0.28 * (lump(q, t * 0.6) - 1) for t in np.linspace(0, 1, rows)] for q in angle])[..., None]
    turned_ = grid_normals(grid)[2, 1] @ (grid[2, 1] - f.o) < 0
    if m is not m.kit.art:
        sheet(m, grid, lengths(grid) * 0.6, m.brush * tone, both=False, flip=turned_)
        return
    # The picture of a fleece, laid over it from above.
    x0, y0, w_, h_ = CELLS["fleece"]
    flat = np.stack([(grid - f.o) @ f.x / 0.27, (grid - f.o) @ f.z / 0.27], -1).clip(-0.98, 0.98)
    u0 = np.random.default_rng(seed).uniform(0, w_ - h_ - 4)
    m.shift, m.brush = np.zeros(2), vec(1, 1, 1)
    sheet(m, grid, np.stack([x0 + 2 + u0 + h_ / 2 * (1 + flat[..., 0]), y0 + h_ / 2 * (1 + flat[..., 1])], -1) / SIDE, colour * (0.45 + 0.55 * tone), both=False, flip=turned_)


def fleeces(k, f):
    """A wide basket with a fleece in it, that is neither washed nor spun."""
    r, high = 0.205, 0.200
    g = np.random.default_rng(12)
    k.tint(k.wicker, vec(0.30, 0.215, 0.13), 0.03)
    turned(k.wicker, f, [(r * 0.72, 0), (r * 0.80, high * 0.08), (r * 0.94, high * 0.45), (r, high * 0.8), (r * 1.0, high), (r * 0.94, high), (r * 0.92, high * 0.7)], 26, 0.022, 9, lambda s, a, y: vec(1, 1, 1) * (0.70 + 0.32 * min(1, y / 0.10)) if s < 0.72 else vec(0.5, 0.46, 0.4))
    for j in range(2):
        k.tint(k.wicker, vec(0.35, 0.25, 0.15) * (1 - 0.15 * j), 0.05)
        q = lambda t: r * 0.975 + 0.008 * cos(9 * t + pi * j)
        tube(k.wicker, [f.at(q(t) * cos(t), high + 0.004 + 0.008 * sin(9 * t + pi * j), q(t) * sin(t)) for t in np.linspace(0, 2 * pi, 41)], 0.0088, 4, ends=False)
    for e in (-1, 1):
        tube(k.wicker, [f.at(r * 0.98 * e, high - 0.02, -0.05), f.at(r * 1.10 * e, high + 0.040, -0.030), f.at(r * 1.12 * e, high + 0.052, 0.0), f.at(r * 1.10 * e, high + 0.040, 0.030), f.at(r * 0.98 * e, high - 0.02, 0.05)], 0.0085, 5, ends=False)
    heap(k.art, f.on(0, high * 0.74, 0), r * 0.885, r * 0.885, 0.100, 21, 26, 11, vec(1.18, 1.36, 1.78))
    heap(k.art, f.on(0.055, high * 0.94, 0.050, roll=-9), 0.110, 0.095, 0.062, 23, 20, 8, vec(1.24, 1.42, 1.85))
    heap(k.art, f.on(-0.070, high * 0.94, -0.030, roll=8), 0.100, 0.095, 0.060, 25, 18, 7, vec(1.20, 1.38, 1.80))
    # Hairs stand out from it all over, and a few locks have gone over the brim.
    for j in range(46):
        a, q = g.uniform(0, 2 * pi), g.uniform(0.15, 0.90) ** 0.6
        o = f.at(r * 0.86 * q * cos(a), high * 0.74 + 0.088 * (1 - q**2) ** 0.5 + 0.012, r * 0.86 * q * sin(a))
        e = f.way(cos(a + g.normal(0, 0.8)), 0.5, sin(a + g.normal(0, 0.8))) * g.uniform(0.014, 0.034)
        k.tint(k.yarn, vec(0.58, 0.52, 0.42), 0.12)
        tube(k.yarn, [o - e * 0.5 - UP * 0.01, o + e * 0.35 + UP * 0.006, o + e - UP * g.uniform(-0.004, 0.012)], [0.0016, 0.0012, 0.0003], 3, ends=False)
    for j in range(5):
        a = g.uniform(0, 2 * pi)
        out, side = f.way(cos(a), 0, sin(a)), f.way(-sin(a), 0, cos(a))
        o = f.at(r * 0.97 * cos(a), high + 0.012, r * 0.97 * sin(a))
        for e in (-0.008, 0.0, 0.009):
            l = g.uniform(0.04, 0.09)
            k.tint(k.yarn, vec(0.55, 0.49, 0.38), 0.10)
            tube(k.yarn, [o - out * 0.045 - UP * 0.004, o + side * e, o + out * 0.014 - UP * l * 0.45 + side * e * 1.6, o + out * 0.012 - UP * l + side * e * 0.6], [0.0050, 0.0062, 0.0045, 0.0004], 4, ends=False)
    for _ in range(9):
        a, d = g.uniform(0, 2 * pi), r * g.uniform(1.15, 1.7)
        k.tint(k.lilwool, vec(0.52, 0.46, 0.36) * g.uniform(0.8, 1.1), 0.02)
        heap(k.lilwool, f.on(d * cos(a), 0.001, d * sin(a), turn=g.uniform(0, 180)), g.uniform(0.014, 0.030), g.uniform(0.008, 0.016), g.uniform(0.006, 0.013), int(g.integers(99)), 7, 3)
    k.drum(f, r, (0, 0.30))


def stocking(k, f):
    """One stocking, as far as it had come, on its needles, and the ball that it is made from."""
    g = np.random.default_rng(6)
    pts = bend([(0, 0, 0), (0.10, 0, 0.004), (0.20, 0, 0.0), (0.245, 0, 0.022), (0.262, 0, 0.070), (0.266, 0, 0.125)], 3)
    half = np.interp(np.linspace(0, 1, len(pts)), (0, 0.10, 0.45, 0.62, 0.72, 0.85, 1), (0.047, 0.045, 0.036, 0.037, 0.041, 0.036, 0.035))
    way = np.gradient(pts, axis=0)
    way /= np.linalg.norm(way, axis=1, keepdims=True)
    n = 14
    grid, tone = [], []
    for i in range(n + 1):
        a = 2 * pi * i / n
        row, shade = [], []
        for j, (p, w_, e) in enumerate(zip(pts, way, half)):
            x, z = p[0] - w_[2] * e * cos(a), p[2] + w_[0] * e * cos(a)
            crease = 0.0035 * float(noise([(j * 0.7, i * 0.4, 3)], 8)[0])
            row.append(f.at(x, 0.0095 + (0.0085 + crease) * sin(a) + 0.003 * (1 - abs(cos(a))), z))
            t = j / (len(pts) - 1)
            colour = vec(0.300, 0.255, 0.195) if t < 0.10 else DYES[2] * 0.62 if t < 0.17 else vec(0.425, 0.375, 0.290)
            shade.append(colour * (0.62 + 0.38 * max(0, sin(a)) ** 0.5) * (1 + (0.16 * (-1) ** i if t < 0.17 else 0.05 * (-1) ** i)))
        grid.append(row)
        tone.append(shade)
    grid = np.array(grid)
    sheet(k.lilwool, grid, lengths(grid) * 0.55, np.array(tone), both=False, flip=grid_normals(grid)[3, 4] @ UP < 0)
    k.tint(k.wax, vec(0.60, 0.53, 0.40), 0.03)
    o = f.at(0.266, 0.011, 0.126)
    for x, y, turn_ in ((0.0, 0.006, 8), (0.002, -0.004, -14), (-0.006, 0.002, 62), (0.012, 0.004, -66)):
        d = f.way(cos(radians(turn_)), 0.0, sin(radians(turn_))) * 0.085
        tube(k.wax, [o + f.way(x, y, 0) - d, o + f.way(x, y, 0) - d * 0.9, o + f.way(x, y, 0) + d * 0.9, o + f.way(x, y, 0) + d], [0.0006, 0.0019, 0.0019, 0.0006], 5)
    b = f.at(0.10, 0.043, 0.125)
    ball_(k, b, 0.041, vec(0.44, 0.385, 0.30), 41, 9, 13, 4)
    k.tint(k.yarn, vec(0.42, 0.365, 0.28), 0.03)
    tube(k.yarn, [f.at(x, 0.0025, z) for x, z in bend([(0.255, 0, 0.130), (0.215, 0, 0.155), (0.175, 0, 0.120), (0.150, 0, 0.165), (0.118, 0, 0.160)], 3)[:, (0, 2)]], 0.0018, 3, ends=False)


def shears(k, f):
    """Shears in one piece: two blades, and the bow between them that springs."""
    k.tint(k.iron, vec(3.4, 3.1, 2.9), 0.04)
    for s in (-1, 1):
        bow = [(0.0, -0.135), (0.016 * s, -0.130), (0.024 * s, -0.112), (0.020 * s, -0.080), (0.011 * s, -0.045), (0.010 * s, 0.0)]
        tube(k.iron, [f.at(x, 0.006, z) for x, z in bow], 0.0042, 5, flat=0.7, ends=False, up=f.y)
        blade = [(0.016 * s, -0.004), (0.003 * s, 0.0), (-0.002 * s, 0.105), (0.006 * s, 0.085), (0.017 * s, 0.020)]
        y = 0.0072 + 0.0022 * (s > 0)
        k.tint(k.iron, vec(6.5, 6.3, 6.2), 0.05)
        k.iron.face([f.at(x, y, z) for x, z in blade], UP, [(x, z) for x, z in blade])
        for (a, b), (c, d) in zip(blade, blade[1:] + blade[:1]):
            k.iron.face([f.at(a, y, b), f.at(c, y, d), f.at(c, y - 0.0025, d), f.at(a, y - 0.0025, b)], f.way((d - b) * s, 0, -(c - a) * s), [(0, 0)] * 4)


def keg(k, f, r, high):
    """A keg for vinegar or worse, with its bung, on the floor under the table."""
    k.tint(k.oak, vec(0.72, 0.58, 0.43), 0.04)
    side = lambda t: r * (1 + 0.30 * (t * (1 - t)))
    turned(k.oak, f, [(side(0) * 0.9, 0), (side(0), 0.004), *((side(t), high * t) for t in (0.2, 0.4, 0.6, 0.8)), (side(1), high), (side(1) - 0.012, high), (side(1) - 0.016, high - 0.018), (0, high - 0.018)], 20, 0.003, 7, lambda s, a, y: vec(1, 1, 1) * (0.84 + 0.26 * ((int(a / (2 * pi) * 20) * 7) % 5) / 5), grain=True)
    for t in (0.07, 0.24, 0.76, 0.93):
        k.tint(k.wicker, vec(0.34, 0.24, 0.15), 0.08)
        tube(k.wicker, [f.at((side(t) + 0.003) * cos(a), high * t + 0.002 * sin(3 * a), (side(t) + 0.003) * sin(a)) for a in np.linspace(0, 2 * pi, 21)], 0.0075, 4, flat=0.6, ends=False)
    k.tint(k.oak, vec(1.0, 0.78, 0.55), 0.04)
    turned(k.oak, f.on(0.030, high - 0.018, 0.040), [(0.016, 0), (0.018, 0.026), (0.014, 0.029), (0, 0.029)], 9)
    k.drum(f, r * 1.07, (0, high))


def samples(k, f):
    """A lath by the table with a lock from each bath, from the first and strongest to the last that hardly took."""
    board(k, f, (-0.275, 0.275), (-0.018, 0.018), (0.0, 0.012), vec(0.95, 0.80, 0.60), 0, parts=4)
    g = np.random.default_rng(8)
    for x in (-0.255, 0.258):
        k.tint(k.iron, vec(2.4, 1.9, 1.5), 0.2)
        turned(k.iron, f.on(x, 0.002, 0.012, pitch=90), [(0.0060, 0), (0.0045, 0.003), (0, 0.004)], 7)
    many = (DYES[4] * 0.9, DYES[3], DYES[2], vec(0.44, 0.13, 0.33), DYES[1], DYES[5], DYES[0], vec(0.66, 0.42, 0.50), vec(0.68, 0.56, 0.60))
    for j, c in enumerate(many):
        if j == 6:
            continue
        x, long = -0.212 + 0.053 * j, g.uniform(0.105, 0.155)
        lean = g.uniform(-0.010, 0.010)
        h = g.uniform(0, 6)
        k.tint(k.clay, SOOT * 0.5, 0)
        k.clay.face([f.at(x + 0.005 * cos(a), 0.005 * sin(a), 0.0124) for a in np.linspace(0, 2 * pi, 7)[:-1]], f.z, [(0, 0)] * 6)
        for e in (-1, 1):
            k.tint(k.yarn, c * (1.0 if e > 0 else 0.82), 0.05)
            ys = (0.002, -0.006, -0.018, -0.030, -0.3, -0.62, -0.9, -1.0)
            way = [f.at(x + (0.0045 * e + lean * abs(y)) * min(1, abs(y) * 30 / 30 + 0.35) + 0.002 * sin(9 * y + h), y * (1 if y > -0.1 else long * g.uniform(0.96, 1.05)), 0.0165 + 0.002 * e + 0.004 * sin(4 * y)) for y in ys]
            tube(k.yarn, way, [0.0035, 0.0055, 0.0060, 0.0045, 0.0088, 0.0100, 0.0085, 0.0030], 8, flat=0.75, tones=[1, 1, 0.9, 0.7, 0.95, 0.95, 0.85, 0.75], up=f.z, twist=1.2)
        k.tint(k.yarn, vec(0.62, 0.56, 0.44), 0.05)
        tube(k.yarn, [f.at(x + 0.0115 * cos(a), -0.030 + 0.002 * sin(a), 0.0165 + 0.0085 * sin(a)) for a in np.linspace(0, 2 * pi, 9)], 0.0016, 3, ends=False)


def onions(k, f):
    """A string of onions, and half of it already peeled for the brown that is in their skins."""
    g = np.random.default_rng(17)
    k.tint(k.iron, vec(1.8, 1.5, 1.3), 0.05)
    tube(k.iron, [f.at(0, 0.012, 0.0), f.at(0, 0.018, 0.030), f.at(0, 0.026, 0.034)], [0.0038, 0.0032, 0.0036], 5)
    for j in range(3):
        k.tint(k.straw, vec(0.48, 0.40, 0.25) * (0.85 + 0.12 * j), 0.05)
        ys = np.linspace(0.025, -0.47, 21)
        tube(k.straw, [f.at(0.0105 * sin(34 * y + 2 * pi * j / 3), y, 0.024 + 0.006 * cos(68 * y + 4 * pi * j / 3)) for y in ys], np.interp(ys, (-0.47, -0.36, 0.0, 0.025), (0.0015, 0.0045, 0.0062, 0.0035)), 5, flat=0.7, ends=False)
    for j in range(13):
        y = -0.105 - 0.0265 * j
        s = (-1, 1, 0)[j % 3]
        e = g.uniform(0.026, 0.035)
        o = f.on(0.036 * s + g.normal(0, 0.003), y - 0.012, 0.050 + 0.020 * (s == 0) + g.normal(0, 0.003), roll=-38 * s + g.normal(0, 8), pitch=24 if s == 0 else 8)
        c = vec(0.46, 0.215, 0.070) * g.uniform(0.75, 1.15) if j not in (4, 9) else vec(0.52, 0.42, 0.22)
        k.tint(k.clay, c, 0.02)
        turned(k.clay, o, [(0, -e * 0.90), (e * 0.50, -e * 0.82), (e * 0.95, -e * 0.34), (e, e * 0.05), (e * 0.78, e * 0.52), (e * 0.30, e * 0.92), (e * 0.11, e * 1.35), (e * 0.08, e * 1.9)], 11, 0.05, j, lambda s_, a, y_: vec(1, 1, 1) * (0.80 + 0.22 * sin(8 * a + 2 * y_ / e)) * (0.82 if s_ < 0.15 else 1), shine=0.30)
    for j in range(7):
        a = g.uniform(-0.3, 0.3)
        o = f.at(g.normal(0, 0.09), 0, g.uniform(0.05, 0.18))
        o = o - UP * ((o - HOUSE.o) @ UP - 0.002)
        k.tint(k.clay, vec(0.40, 0.19, 0.065) * g.uniform(0.7, 1.2), 0.1)
        dry_leaf(k, o + UP * 0.006, unit(vec(g.normal(), 0.05, g.normal())), g.uniform(0.022, 0.036), vec(0.40, 0.19, 0.065) * g.uniform(0.7, 1.2))


def shelf(r):
    """On the wall by the door what the house keeps for its guests, and under it what one spins and reels with."""
    k, g, w = r.k, r.r, r.w["end"].f
    x0, x1, y = 0.24, 1.06, 1.52
    oak = vec(0.74, 0.64, 0.52)
    board(k, w, (x0, x1), (y - 0.026, y), (0.006, 0.215), oak, 0, bow=-0.006, parts=6)
    for x in (x0 + 0.10, x1 - 0.10):
        board(k, w, (x - 0.016, x + 0.016), (y - 0.20, y - 0.028), (0.006, 0.036), oak * 0.8, 1, parts=2)
        hewn(k, w.at(x, y - 0.17, 0.034), w.at(x, y - 0.034, 0.170), 0.026, 0.028, oak * 0.8, up=w.z, wave=0.001, chip=0.005)
    # Two bowls in each other, a box of bark, a jar, and candles in a cloth.
    k.tint(k.oak, vec(0.85, 0.62, 0.42), 0.05)
    for j, (r_, h) in enumerate(((0.082, 0.052), (0.076, 0.049))):
        f = w.on(x0 + 0.13, y + 0.002 + 0.018 * j, 0.115, turn=30 * j, roll=2.5 * j)
        k.tint(k.oak, vec(0.95, 0.70, 0.47) * (1 - 0.15 * j), 0.05)
        turned(k.oak, f, [(r_ * 0.45, 0), (r_ * 0.50, 0.004), (r_ * 0.86, h * 0.55), (r_, h), (r_ * 0.93, h), (r_ * 0.78, h * 0.55), (r_ * 0.4, 0.012), (0, 0.010)], 20, 0.012, 3 + j, grain=True)
    f = w.on(x0 + 0.335, y, 0.110, turn=14)
    k.tint(k.hide, vec(0.42, 0.27, 0.145), 0.03)
    turned(k.hide, f, [(0.070, 0), (0.072, 0.082), (0.0765, 0.082), (0.0765, 0.108), (0.071, 0.112), (0, 0.112)], 22, 0.015, 9, lambda s, a, y: vec(1, 1, 1) * (0.9 + 0.12 * sin(2 * a)))
    k.tint(k.hide, vec(0.16, 0.10, 0.055), 0.03)
    for j in range(9):
        a = 0.95 + 0.0 * j
        tube(k.hide, [f.at(0.0735 * cos(a + 0.05 * s), 0.010 + 0.0075 * j + 0.006 * s, 0.0735 * sin(a + 0.05 * s)) for s in (-1, 1)], 0.0016, 3, ends=False)
    crock(k, w.on(x0 + 0.52, y, 0.105), 0.062, 0.125, vec(0.31, 0.25, 0.19), 41, vec(0.66, 0.60, 0.48), False)
    k.tint(k.wax, vec(0.74, 0.64, 0.45), 0.05)
    for j, (x, h, z) in enumerate(((0.0, 0, 0.100), (0.0, 0, 0.126), (0.002, 0, 0.152), (-0.004, 0.022, 0.113), (0.004, 0.022, 0.139))):
        a = w.at(x0 + 0.590 + x, y + 0.0125 + h, z)
        b = a + w.x * 0.19 + w.z * g.uniform(-0.008, 0.008)
        k.tint(k.wax, vec(0.74, 0.64, 0.45), 0.08)
        tube(k.wax, [a, a + (b - a) * 0.5, b], [0.0125, 0.0120, 0.0105], 8)
        k.tint(k.linen, vec(0.5, 0.45, 0.35), 0.05)
        tube(k.linen, [b, b + w.x * 0.014 - UP * 0.001, b + w.x * 0.024 - UP * 0.006], 0.0011, 3, ends=False)
    # Over it a narrow one: trenchers on edge, a jug for the ale, a pot with its lid.
    y2, x2, x3 = 1.865, 0.30, 0.98
    board(k, w, (x2, x3), (y2 - 0.022, y2), (0.006, 0.170), oak * 0.95, 0, bow=-0.004, parts=4)
    for x in (x2 + 0.09, x3 - 0.09):
        hewn(k, w.at(x, y2 - 0.13, 0.014), w.at(x, y2 - 0.024, 0.130), 0.022, 0.024, oak * 0.8, up=w.z, wave=0.001, chip=0.004)
    for j, (x, e, lean_) in enumerate(((x2 + 0.11, 0.092, 74), (x2 + 0.175, 0.086, 71))):
        k.tint(k.oak, vec(0.92, 0.70, 0.48) * (1 - 0.14 * j), 0.05)
        turned(k.oak, w.on(x, y2 + e * 0.97, 0.030 + 0.024 * j, pitch=lean_), [(0, 0.0), (e * 0.9, 0.0), (e, 0.007), (e * 0.96, 0.012), (e * 0.80, 0.006), (0, 0.006)], 18, 0.008, 5 + j, grain=True)
    jug(k, w.on(x2 + 0.34, y2, 0.088, turn=20), 0.060, 0.170, vec(0.36, 0.29, 0.20), turn=0.3, seed=12)
    potted(k, w.on(x2 + 0.51, y2, 0.085), [(0.036, 0), (0.040, 0.003), (0.052, 0.028), (0.054, 0.055), (0.046, 0.078), (0.050, 0.086), (0.046, 0.087), (0.040, 0.080), (0, 0.070)], 5, 14, 0.03, 15, vec(0.33, 0.27, 0.21))
    k.tint(k.oak, vec(0.80, 0.60, 0.42), 0.05)
    turned(k.oak, w.on(x2 + 0.51, y2 + 0.0855, 0.085, roll=4), [(0, 0), (0.055, 0), (0.056, 0.008), (0.012, 0.010), (0.014, 0.022), (0, 0.024)], 14, 0.01, 8, grain=True)
    # What gives brown and yellow is bought by the faggot: bark and broom, tied twice, and stood where there was room.
    for (u, v, turn_, long_, many, c) in ((8.21, 15.63, 8, 0.50, 21, vec(0.150, 0.108, 0.074)), (8.03, 15.66, -14, 0.37, 17, vec(0.225, 0.180, 0.085))):
        b_ = place(u, 0, v, turn_)
        q_ = np.random.default_rng(int(u * 100))
        for i_ in range(many):
            a_, d_ = 2.4 * i_, 0.047 * (i_ / many) ** 0.5
            lean_ = vec(0.10 * d_ / 0.05 * cos(a_) * 0.35, 0, 0.10 * d_ / 0.05 * sin(a_) * 0.35 + 0.13)
            l_ = long_ * q_.uniform(0.82, 1.08)
            k.tint(k.clay, c, 0.25)
            e_ = q_.uniform(0.0065, 0.0110)
            tube(k.clay, [b_.at(d_ * cos(a_) * 1.1, 0.001, d_ * sin(a_) * 1.1 - 0.05), b_.at(*(vec(d_ * cos(a_), l_ * 0.45, d_ * sin(a_) - 0.05) + lean_ * 0.45)), b_.at(*(vec(d_ * cos(a_) * 1.1, l_, d_ * sin(a_) * 1.1 - 0.05) + lean_ + vec(*q_.normal(0, 0.007, 3))))], [e_, e_ * 0.9, e_ * 0.7], 5)
        k.tint(k.rope_batch, vec(0.60, 0.48, 0.32), 0.05)
        for h_ in (0.10, long_ * 0.68):
            tube(k.rope_batch, [b_.at(0.056 * cos(t), h_ + 0.006 * sin(t + 1), 0.056 * sin(t) - 0.05 + 0.13 * h_ / long_) for t in np.linspace(0, 2 * pi, 12)], 0.0042, 4, ends=False)
    # A reel for yarn leans in the corner with a distaff: a stick with an arm at each end, across each other.
    a, b = w.at(0.36, 0.012, 0.300), w.at(0.235, 0.74, 0.130)
    way = unit(b - a)
    side = unit(np.cross(way, w.z))
    over_ = np.cross(side, way)
    k.tint(k.oak, vec(1.25, 0.98, 0.68), 0.05)
    tube(k.oak, [a, a + (b - a) * 0.5, b], [0.011, 0.0125, 0.011], 8)
    for p, d in ((a + way * 0.05, side), (b - way * 0.02, unit(side * 0.35 + over_))):
        tube(k.oak, [p - d * 0.135, p - d * 0.06 + way * 0.006, p + d * 0.06 + way * 0.006, p + d * 0.135], [0.008, 0.0105, 0.0105, 0.008], 7)
    a, b = w.at(0.52, 0.010, 0.285), w.at(0.415, 1.10, 0.018)
    k.tint(k.oak, vec(0.78, 0.55, 0.36), 0.05)
    tube(k.oak, [a + (b - a) * t for t in np.linspace(0, 1, 5)], [0.0095, 0.0105, 0.010, 0.009, 0.006], 7)
    # The wool on it is not dyed yet: a cloud, bound with a thread.
    n, rows = 18, 10
    way, q = unit(b - a), a + (b - a) * 0.70
    x, z = unit(np.cross(way, w.z)), None
    z = np.cross(way, x)
    cloud = np.array([[q + way * 0.30 * t + (x * cos(s) + z * sin(s)) * (0.012 + 0.058 * sin(pi * min(1, t * 0.9 + 0.08)) ** 0.8 * (1 - 0.5 * t) * (1 - 0.35 * np.exp(-(((t - 0.45) / 0.07) ** 2)))) * (1 + 0.16 * float(noise([(cos(s) * 2, t * 6, sin(s) * 2)], 44)[0])) for t in np.linspace(0, 1, rows)] for s in np.linspace(0, 2 * pi, n + 1)])
    k.tint(k.lilwool, vec(0.72, 0.66, 0.54), 0.02)
    sheet(k.lilwool, cloud, lengths(cloud), k.lilwool.brush, both=False, flip=grid_normals(cloud)[3, 4] @ (cloud[3, 4] - cloud[:, 4].mean(0)) < 0)
    k.tint(k.yarn, DYES[1], 0.03)
    for e in (0, 0.010, 0.019):
        p = q + way * (0.30 * 0.45 + e - 0.01)
        tube(k.yarn, [p + (x * cos(s) + z * sin(s)) * 0.046 for s in np.linspace(0, 2 * pi, 13)], 0.0024, 4, ends=False)


def webs(r):
    """Where no broom has been: threads from post to beam, and dust on them."""
    k, g = r.k, np.random.default_rng(91)
    k.tint(k.clay, vec(0.34, 0.31, 0.30), 0.1)
    for side, x, s in (("west", 0.20, 1), ("east", 5.05, -1), ("front", 3.68, -1), ("end", 0.20, 1)):
        f = r.w[side].f
        y = r.high - 0.335
        for j in range(7):
            a, b = g.uniform(0.02, 0.17), g.uniform(0.02, 0.17)
            p, q = f.at(x + s * 0.005, y - a, g.uniform(0.015, 0.06)), f.at(x + s * b, y, g.uniform(0.02, 0.06))
            tube(k.clay, [p, (p + q) / 2 - UP * (0.10 * np.linalg.norm(p - q)), q], g.uniform(0.0005, 0.0010), 3, ends=False)
        for _ in range(2):
            p = f.at(x + s * g.uniform(0.03, 0.14), y, 0.04)
            l = g.uniform(0.06, 0.16)
            tube(k.clay, [p, p - UP * l * 0.5 + f.x * 0.006, p - UP * l + f.x * g.uniform(-0.012, 0.012)], [0.0008, 0.0013, 0.0007], 3, ends=False)


def rushes(r):
    """What is left of the rushes that were strewn at midsummer: trodden to bits where one walks, and lying where no foot comes."""
    k, g = r.k, np.random.default_rng(303)
    furniture = [(BED[0], BED[1] + 0.05, BED[2], BED[3]), (TRUCKLE[0], TRUCKLE[1], BED[3], TRUCKLE[2] + 0.1), (TABLE[0], TABLE[1], TABLE[2], TABLE[3]), (CHEST[0], CHEST[1], CHEST[2], CHEST[3])]
    made = 0
    while made < 170:
        u, v = g.uniform(r.u0 + 0.05, r.u1 - 0.05), g.uniform(r.v0 + 0.05, r.v1 - 0.05)
        off = min(u - r.u0, r.u1 - u, v - r.v0, r.v1 - v, *(max(a - u, u - b, c - v, v - d, 0) for a, b, c, d in furniture))
        if g.random() > 0.05 + 0.95 * np.exp(-((off / 0.17) ** 2)):
            continue
        made += 1
        long, q, e = g.uniform(0.02, 0.05) if off > 0.3 else g.uniform(0.03, 0.17), g.uniform(0, 2 * pi), g.uniform(0.0010, 0.0024)
        x, z, bend_ = vec(cos(q), 0, sin(q)), vec(-sin(q), 0, cos(q)), g.normal(0, 0.10)
        o = HOUSE.at(u, g.uniform(0.002, 0.006), v)
        row = [o + x * long * t + z * bend_ * long * 4 * t * (1 - t) + UP * 0.004 * sin(3 * t + q) for t in (0, 0.5, 1)]
        k.tint(k.clay, lerp_(vec(0.30, 0.22, 0.115), vec(0.17, 0.135, 0.085), g.random()), 0.15)
        for a, b in zip(row, row[1:]):
            k.clay.face([a - z * e, b - z * e, b + z * e, a + z * e], UP, [(0, 0)] * 4)


lerp_ = lambda a, b, t: a + (b - a) * t


def drying(r):
    """What gives colour too, hung from the joists to dry: weld and madder in bundles, heads down, and nobody has come back for them."""
    k, g = r.k, np.random.default_rng(54)
    joist = lambda j: r.v0 + (r.v1 - r.v0) * (j + 0.5) / 7
    for u, j, long, colour, head, seed in ((5.98, 1, 0.44, vec(0.145, 0.135, 0.080), vec(0.27, 0.215, 0.105), 1), (6.22, 1, 0.36, vec(0.20, 0.135, 0.075), vec(0.27, 0.13, 0.075), 2), (8.05, 1, 0.38, vec(0.155, 0.130, 0.080), vec(0.255, 0.195, 0.100), 3), (5.66, 5, 0.40, vec(0.160, 0.150, 0.085), vec(0.300, 0.230, 0.090), 4), (5.88, 5, 0.34, vec(0.185, 0.125, 0.075), vec(0.235, 0.105, 0.070), 6)):
        side = -1 if seed % 2 else 1
        o = HOUSE.at(u, r.high - 0.155, joist(j) + 0.083 * side)
        k.tint(k.iron, vec(1.7, 1.4, 1.2), 0.05)
        tube(k.iron, [o - HOUSE.z * 0.02 * side, o + HOUSE.z * 0.014 * side + UP * 0.004], 0.0028, 4)
        q = o + HOUSE.z * 0.010 * side
        knot = q - UP * g.uniform(0.07, 0.11)
        k.tint(k.rope_batch, vec(0.50, 0.42, 0.30), 0.05)
        for e in (-1, 1):
            tube(k.rope_batch, [q, (q + knot) / 2 + HOUSE.x * 0.006 * e, knot], 0.0016, 3, ends=False)
        for e in (0, 0.007, 0.013):
            tube(k.rope_batch, [knot - UP * e + HOUSE.x * 0.015 * cos(t) + HOUSE.z * 0.013 * sin(t) for t in np.linspace(0, 2 * pi, 9)], 0.0026, 3, ends=False)
        for _ in range(9):
            a, far = g.uniform(0, 2 * pi), 0.105 * g.random() ** 0.7 + 0.012
            out = HOUSE.x * cos(a) + HOUSE.z * sin(a)
            l = long * g.uniform(0.65, 1.05)
            way = [knot + UP * g.uniform(0.025, 0.055) + out * 0.014, knot + out * 0.010, knot - UP * l * 0.30 + out * far * 0.30, knot - UP * l * 0.66 + out * far * 0.74, knot - UP * l + out * far]
            k.tint(k.clay, colour, 0.2)
            tube(k.clay, way, np.linspace(0.0021, 0.0010, len(way)), 3, ends=False)
            for t in g.uniform(0.30, 0.98, 3):
                i = min(len(way) - 2, int(t * (len(way) - 1)))
                p = way[i] * 0.5 + way[i + 1] * 0.5
                turn = a + g.normal(0, 0.9)
                dry_leaf(k, p, unit(HOUSE.x * cos(turn) * 0.5 + HOUSE.z * sin(turn) * 0.5 - UP * g.uniform(0.8, 1.8)), g.uniform(0.018, 0.036), colour * g.uniform(0.9, 1.6))
            # The head of it: a spike of seeds, shrunk and a little bent.
            on = unit(way[-1] - way[-2])
            l, e = g.uniform(0.045, 0.085), g.uniform(0.0034, 0.0052)
            tip = [way[-1] + on * (l * t - 0.014) + out * 0.012 * t * t + vec(*g.normal(0, 0.0007, 3)) for t in np.linspace(0, 1, 7)]
            k.tint(k.clay, head, 0.25)
            tube(k.clay, tip, [0.0011, e * 0.9, e * 0.66, e * 0.92, e * 0.55, e * 0.56, 0.0006], 5, ends=False, turn=g.uniform(0, 2))

def fleece(r):
    """A low basket by the stool, with what has been wound."""
    k, g = r.k, np.random.default_rng(55)
    f = place(8.12, 0, 11.86, 15)
    k.tint(k.wicker, vec(0.38, 0.27, 0.16), 0.03)
    e, high = 0.165, 0.115
    turned(k.wicker, f, [(e * 0.78, 0), (e * 0.90, high * 0.35), (e, high), (e * 0.94, high), (e * 0.82, high * 0.30), (0, high * 0.25)], 22, 0.02, 5, lambda s_, a, y: vec(1, 1, 1) * (0.70 + 0.35 * min(1, y / 0.08)) if s_ < 0.5 else vec(0.50, 0.46, 0.42))
    for j in range(2):
        k.tint(k.wicker, vec(0.42, 0.30, 0.18) * (1 - 0.15 * j), 0.05)
        tube(k.wicker, [f.at((e * 0.975 + 0.006 * cos(8 * t + pi * j)) * cos(t), high + 0.003 + 0.006 * sin(8 * t + pi * j), (e * 0.975 + 0.006 * cos(8 * t + pi * j)) * sin(t)) for t in np.linspace(0, 2 * pi, 33)], 0.0068, 3, ends=False)
    for j, (x, y, z, q, c) in enumerate(((-0.065, 0.075, 0.035, 0.047, 0), (0.045, 0.070, 0.060, 0.042, 2), (0.050, 0.078, -0.045, 0.050, 5), (-0.030, 0.082, -0.070, 0.040, 4), (0.005, 0.130, 0.005, 0.043, 3))):
        ball_(k, f.at(x, y, z), q, DYES[c], 30 + j, 5, 9, 3)
    k.drum(f, 0.165, (0, 0.16))


def loose(r):
    """What lies about: the kettle that Nan cannot get clean, straw from the beds, a comb, a ball of yarn that has rolled away."""
    k, g = r.k, r.r
    f = place(8.50, 0, 14.13, 35)
    k.tint(k.iron, vec(6.6, 5.7, 5.0), 0.04)
    foam = lambda s, a, y: vec(1, 1, 1) * np.interp(y, (0, 0.06, 0.13, 0.19, 0.225), (0.06, 0.07, 0.17, 0.55, 1.7)) * (0.9 + 0.2 * sin(3 * a + 20 * y)) if s < 0.54 else vec(0.50, 0.42, 0.95) * (0.75 if y < 0.13 else 1.0)
    turned(k.iron, f, [(0, 0.004), (0.10, 0.006), (0.160, 0.030), (0.188, 0.085), (0.186, 0.155), (0.176, 0.205), (0.190, 0.216), (0.194, 0.222), (0.186, 0.221), (0.170, 0.205), (0.178, 0.15), (0.170, 0.08), (0.10, 0.030), (0, 0.026)], 24, 0.010, 12, foam)
    k.tint(k.iron, vec(1.7, 1.45, 1.2), 0.04)
    for s in (-1, 1):
        turned(k.iron, f.on(s * 0.190, 0.185, 0, roll=-90 * s), [(0.019, 0), (0.017, 0.005), (0, 0.006)], 8)
    bow = [f.at(0.205 * cos(t), 0.190 + 0.215 * sin(t) * 0.90, -0.205 * sin(t) * 0.55) for t in np.linspace(0, pi, 15)]
    tube(k.iron, bow, 0.0056, 5, ends=False)
    k.drum(f, 0.19, (0, 0.24))
    # Straw, most of it by the small bed.
    for u, v, su, sv, n in ((5.85, 13.25, 0.35, 0.10, 34), (6.62, 11.6, 0.10, 0.5, 16), (5.95, 15.25, 0.2, 0.12, 22), (7.0, 13.9, 0.7, 0.7, 16)):
        for _ in range(n):
            a, b = u + g.normal(0, su), v + g.normal(0, sv)
            if not (r.u0 + 0.05 < a < r.u1 - 0.05 and r.v0 + 0.05 < b < r.v1 - 0.05):
                continue
            q, long = g.uniform(0, 2 * pi), g.uniform(0.03, 0.13)
            p = HOUSE.at(a, 0.0025, b)
            d = vec(cos(q), 0, sin(q)) * long
            k.tint(k.straw, vec(0.60, 0.46, 0.22), 0.15)
            tube(k.straw, [p, p + d * 0.5 + UP * g.uniform(0, 0.006) + vec(-d[2], 0, d[0]) * g.uniform(-0.1, 0.1), p + d], g.uniform(0.0013, 0.0021), 3, ends=False)
    ball_(k, HOUSE.at(7.28, 0.036, 11.42), 0.036, DYES[3], 3, 6, 12, 3)
    way = bend([HOUSE.at(*q) for q in ((7.28, 0.004, 11.40), (7.22, 0.003, 11.52), (7.33, 0.003, 11.66), (7.20, 0.003, 11.83), (7.36, 0.003, 12.02), (7.52, 0.003, 11.98))], 5)
    k.tint(k.yarn, DYES[3], 0.02)
    tube(k.yarn, way, 0.0015, 3, ends=False)
    # A comb of horn on the washstand, and the cake of soap beside it.
    f = place(8.60, 0.742, 15.10, 70)
    k.tint(k.clay, vec(0.36, 0.25, 0.13), 0.03)
    board(k, f, (-0.045, 0.045), (0, 0.004), (-0.008, 0.008), vec(0.36, 0.25, 0.13), 0, edge=0.001, parts=1, m=k.clay)
    for j in range(17):
        x = -0.042 + 0.00525 * j
        if j in (5, 11, 12):
            continue
        k.clay.face([f.at(x, 0.003, 0.007), f.at(x + 0.0032, 0.003, 0.007), f.at(x + 0.0022, 0.002, 0.036), f.at(x + 0.0010, 0.002, 0.036)], UP, [(0, 0)] * 4)


def ball_(k, p, r, colour, seed, turns=7, n=15, sides=4):
    """Yarn wound to a ball: the last turns lie over the others."""
    g = np.random.default_rng(seed)
    k.tint(k.yarn, colour * 0.72, 0.03)
    turned(k.yarn, HOUSE.on(*((p - HOUSE.o) @ np.stack([HOUSE.x, HOUSE.y, HOUSE.z], 1))), [(r * sin(t) * 0.97, -r * cos(t) * 0.97) for t in np.linspace(0, pi, 7)], 10)
    for j in range(turns):
        m = unit(g.normal(size=3))
        x = unit(np.cross(m, vec(0.3, 0.8, 0.5)))
        y = np.cross(m, x)
        k.tint(k.yarn, colour, 0.10)
        h = g.uniform(-0.45, 0.45) * r
        e = (r * r - h * h) ** 0.5
        tube(k.yarn, [p + m * h + (x * cos(t) + y * sin(t)) * (e + 0.0006) for t in np.linspace(0, 2 * pi, n)], r * 0.085, sides, ends=False)


def hand(k, w, x, y, turn):
    """A right hand, pressed on with what was on it, and slid a little. Where the palm is hollow it has not touched."""
    c, s = cos(turn), sin(turn)
    bones = [((-0.022, -0.030), (-0.020, 0.022), 0.0185), ((0.018, -0.032), (0.022, 0.020), 0.0180), ((-0.022, 0.024), (0.026, 0.020), 0.0135)]
    for a, b, lean, long in ((-0.027, 0.038, 0.20, 0.066), (-0.009, 0.044, 0.05, 0.075), (0.010, 0.042, -0.08, 0.069), (0.028, 0.034, -0.26, 0.052)):
        for t0, t1, e in ((0.0, 0.30, 0.0078), (0.42, 0.64, 0.0074), (0.76, 1.0, 0.0076)):
            bones.append(((a - lean * long * t0, b + long * t0), (a - lean * long * t1, b + long * t1), e))
    bones += [((-0.046, -0.012), (-0.058, 0.004), 0.0090), ((-0.066, 0.016), (-0.074, 0.028), 0.0088)]

    def much(X, Y):
        a, b = (X - x) * c + (Y - y) * s, -(X - x) * s + (Y - y) * c
        best = np.full(a.shape, -9.0)
        for (ax, ay), (bx, by), e in bones:
            t = np.clip(((a - ax) * (bx - ax) + (b - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2), 0, 1)
            best = np.maximum(best, e - np.hypot(a - ax - (bx - ax) * t, b - ay - (by - ay) * t))
        grit = noise(np.stack([a * 130, b * 130, a * 0], -1).reshape(-1, 3), 5).reshape(a.shape)
        dry = noise(np.stack([a * 40, b * 40, a * 0], -1).reshape(-1, 3), 6).reshape(a.shape)
        return best + 0.0030 * grit - np.maximum(0, dry - 0.15) * 0.020

    full, _ = contour(much, (x - 0.12, x + 0.12), (y - 0.08, y + 0.15), 0.0042)
    for q in full:
        k.tint(k.clay, vec(0.19, 0.085, 0.36), 0.0)
        k.clay.face([w.at(*p, 0.0028) for p in q], w.z, [(0, 0)] * len(q), tones=[1 + 0.5 * float(noise([(p[0] * 50, p[1] * 50, 0)], 8)[0]) for p in q])


# Where the trough stands, by the wall under the line.
TROUGH = (8.56, 0, 12.84, 91.5)


def tray(r):
    """A long low trough from the baker, with a rag in it."""
    k = r.k
    f = place(*TROUGH)
    oak = vec(0.84, 0.70, 0.52)
    lilac = lambda p: vec(0.40, 0.17, 0.60) * (0.62 + 0.9 * max(0, float(noise([p * 7], 7)[0])) + 0.25 * float(noise([p * 23], 8)[0]))
    long, deep, high = 1.24, 0.34, 0.150
    board(k, f, (-long / 2, long / 2), (0.004, 0.020), (-deep / 2 + 0.005, deep / 2 - 0.005), oak * 0.9, 0, parts=8, wear=lilac)
    # It has boiled over, been poured and been wiped, and that is to be seen on it.
    run_ = lambda p: 1 - np.clip(0.42 + 1.1 * float(noise([(p[0] * 7, 0.5, p[2] * 7)], 27)[0]), 0.10, 0.86) * (1 - vec(0.34, 0.17, 0.52))
    for s in (-1, 1):
        board(k, f, (-long / 2, long / 2), (0.0, high), (s * deep / 2 - 0.013, s * deep / 2 + 0.013), oak, 0, parts=9, wear=run_)
        board(k, f, (s * long / 2 - 0.012, s * long / 2 + 0.012), (0.0, high + 0.016), (-deep / 2 + 0.01, deep / 2 - 0.01), oak * 0.95, 2, parts=4, wear=run_)
    k.solid(f, (-long / 2, long / 2), (-deep / 2, deep / 2), (0, high))
    # It has been emptied. What stood in it has coloured the wood, up to an edge that is darkest, and two hanks were left in the last of it.
    g = np.random.default_rng(8)
    room_ = 1 if f.z @ HOUSE.x < 0 else -1
    k.tint(k.oak, oak, 0.0)
    for s in (-1, 1):
        xs = np.linspace(-long / 2 + 0.0125, long / 2 - 0.0125, 15)
        zed = s * (deep / 2 - 0.0136)
        tide = [0.108 + 0.010 * float(noise([(x * 5, s, 0)], 25)[0]) + 0.005 * float(noise([(x * 21, s, 0)], 26)[0]) for x in xs]
        for i in range(14):
            for (q0, d0), (q1, d1) in zip(((0.0, 0.30), (0.86, 0.50), (1.0, 0.24)), ((0.86, 0.50), (1.0, 0.24), (1.10, 1.0))):
                pts = [(xs[a], 0.0205 + (tide[a] - 0.0205) * q, d) for a, q, d in ((i, q0, d0), (i + 1, q0, d0), (i + 1, q1, d1), (i, q1, d1))]
                k.oak.face([f.at(x, y, zed) for x, y, _ in pts], -f.z * s, [(y, x) for x, y, _ in pts], tones=[(vec(0.62, 0.30, 0.95) if d < 1 else vec(1, 1, 1)) * d for _, _, d in pts])
    # A little of the dye is left in it, and the lantern stands in that.
    xs, zs = np.linspace(-long / 2 + 0.013, long / 2 - 0.013, 19), np.linspace(-deep / 2 + 0.014, deep / 2 - 0.014, 6)
    pool = np.array([[f.at(x, 0.040, z) for z in zs] for x in xs])
    k.tint(k.clay, vec(1, 1, 1), 0.0)
    film = np.array([[0.85 + 0.45 * float(noise([(x * 6, 3.0, z * 9)], 44)[0]) + 0.5 * max(0, abs(z) / (deep / 2) - 0.72) for z in zs] for x in xs])[..., None]
    sheet(k.clay, pool, lengths(pool), vec(0.105, 0.046, 0.135) * film + 0.34 * gleam(pool, np.broadcast_to(UP, pool.shape))[..., None] * vec(1.0, 0.80, 0.78), both=False, flip=grid_normals(pool)[2, 2] @ UP < 0)
    hank(k, f.on(-0.30, 0.020, -room_ * 0.035, turn=7), 0.50, DYES[3] * 0.60 + 0.045, 1)
    hank(k, f.on(-0.16, 0.020, room_ * 0.065, turn=-6), 0.46, DYES[4] * 1.25, 2)
    # What it was stirred with lies across it, blade in, to drip where it may.
    a, b = vec(0.36, 0.094, -room_ * 0.105), vec(0.17, high + 0.078, room_ * 0.40)
    way, long_ = unit(b - a), np.linalg.norm(b - a)
    k.oak.kind = CLEFT
    rows = ((-0.02, 0.022, 0.30), (0.0, 0.034, 0.26), (0.05, 0.040, 0.24), (0.13, 0.039, 0.25), (0.17, 0.026, 0.45), (0.20, 0.0150, 0.9), (0.30, 0.0135, 1.0), (0.42, 0.0140, 1.0), (long_ + 0.06, 0.0130, 1.0), (long_ + 0.075, 0.0095, 1.0))
    k.tint(k.oak, vec(0.74, 0.66, 0.54), 0.0)
    line_ = np.array([f.at(*(a + way * t)) for t, _, _ in rows])
    x_ = unit(np.cross(unit(line_[-1] - line_[0]), UP))
    y_ = np.cross(x_, unit(line_[-1] - line_[0]))
    y_ = y_ * np.sign(y_ @ UP)
    n_ = 10
    skin_g = np.array([[p + x_ * w_ * cos(t) + y_ * w_ * h_ * sin(t) for p, (_, w_, h_) in zip(line_, rows)] for t in np.linspace(0, 2 * pi, n_ + 1)])
    dyed = np.array([1 - (1 - vec(0.52, 0.27, 0.78)) * np.clip((0.235 + 0.02 * sin(9 * t) - t) / 0.03, 0, 1) for t, _, _ in rows])
    sheet(k.oak, skin_g, np.stack(np.meshgrid(np.linspace(0, 0.10, n_ + 1), [-t for t, _, _ in rows], indexing="ij"), -1), k.oak.brush * dyed[None], both=False, flip=grid_normals(skin_g)[2, 3] @ (skin_g[2, 3] - line_[3]) < 0)
    k.oak.kind = None
    # Lichen that was not strained off lies where it ran together.
    for _ in range(26):
        u_, v_ = g.uniform(0.10, long / 2 - 0.03), g.normal(0, deep * 0.20)
        if abs(v_) < deep / 2 - 0.03:
            crumb(k, f.at(u_, 0.0203, v_), g.uniform(0.003, 0.0085))


def hank(k, f, long, colour, seed):
    """Wool twisted up as one does when it has been wrung: two ropes of it about each other, and a loop at each end. It lies, and its own weight has made it flat."""
    g = np.random.default_rng(seed)
    h = g.uniform(0, 2 * pi, 3)
    ts = np.linspace(0, 1, 19)
    for s in (0, pi):
        line_, thick, tone = [], [], []
        for t in ts:
            q = 2.6 * 2 * pi * t + s + 0.5 * sin(5 * t + h[0])
            shut = sin(pi * np.clip(t, 0.0, 1.0)) ** 0.35
            e = 0.0185 * (0.45 + 0.55 * shut) * (1 + 0.10 * sin(11 * t + h[1]))
            line_.append(f.at((t - 0.5) * long, 0.0215 + 0.0135 * (1 + sin(q)) * (0.35 + 0.65 * shut) - 0.006 * (1 - shut), 0.0200 * cos(q) * (0.5 + 0.5 * shut) + 0.022 * sin(4 * t + h[2])))
            thick.append(e)
            tone.append((0.70 + 0.42 * (1 + sin(q)) / 2) * (1 + 0.14 * sin(23 * t + h[1])))
        k.tint(k.yarn, colour, 0.0)
        tube(k.yarn, line_, thick, 8, tones=np.array(tone)[:, None] * np.ones(3), twist=9.0)
    for s in (-1, 1):
        # Where it turns.
        o = f.at(s * (long / 2 - 0.012), 0.020, 0.022 * sin(4 * (0.5 + 0.5 * s) + h[2]))
        k.tint(k.yarn, colour * 0.9, 0.05)
        tube(k.yarn, bend([o - f.z * 0.012, o + f.x * s * 0.020 - f.z * 0.016, o + f.x * s * 0.036, o + f.x * s * 0.020 + f.z * 0.016, o + f.z * 0.012], 1), 0.0085, 6, flat=0.8, ends=False)


def shoe(k, f, side):
    """A turned shoe of soft leather, trodden down at the heel. Its toe is to Z."""
    n, rows = 16, 13
    t = np.linspace(0, 1, rows)
    half = np.interp(t, (0, 0.08, 0.25, 0.45, 0.68, 0.86, 0.96, 1), (0.010, 0.026, 0.031, 0.030, 0.041, 0.035, 0.020, 0.004))
    high = np.interp(t, (0, 0.08, 0.25, 0.45, 0.68, 0.86, 1), (0.046, 0.058, 0.062, 0.066, 0.046, 0.033, 0.018))
    mid = side * np.interp(t, (0, 0.4, 0.75, 1), (0, 0.004, -0.004, -0.014))
    long = 0.255
    k.tint(k.hide, vec(0.16, 0.090, 0.050), 0.04)
    g = np.array([[f.at(mid[j] + half[j] * np.sign(cos(a)) * abs(cos(a)) ** 0.8, max(0.0, high[j] * (0.5 + 0.5 * np.sign(sin(a)) * abs(sin(a)) ** 0.7)) + 0.001, (t[j] - 0.5) * long) for j in range(rows)] for a in np.linspace(-pi / 2, 3 * pi / 2, n + 1)])
    up = grid_normals(g)[n // 2, rows // 2] @ UP > 0
    sheet(k.hide, g, lengths(g), k.hide.brush, both=False, flip=not up)
    # Where the foot goes in, with a lip.
    hole = [(0.72 * np.interp(0.27 + 0.20 * cos(a), t, half) * sin(a) + np.interp(0.27 + 0.2 * cos(a), t, mid), 0.27 + 0.20 * cos(a)) for a in np.linspace(0, 2 * pi, 17)]
    y = lambda q: float(np.interp(q, t, high))
    k.tint(k.hide, SOOT * 1.2, 0)
    k.hide.face([f.at(x, y(q) + 0.0035, (q - 0.5) * long) for x, q in hole[:-1]], UP, [(0, 0)] * 16)
    k.tint(k.hide, vec(0.20, 0.115, 0.062), 0.03)
    tube(k.hide, [f.at(x * 1.08, y(q) + 0.003, (q - 0.5) * long) for x, q in hole], 0.0032, 4, ends=False)


def mat(k, f):
    """Rushes plaited in a broad band and sewn in rows, by the bed where bare feet come down."""
    nx, nz = 12, 22
    wide, long = 0.62, 1.15
    xs, zs = np.linspace(-0.5, 0.5, nx), np.linspace(-0.5, 0.5, nz)
    curl = lambda a, b: 0.022 * max(0, a * 2 - 0.55) ** 2 * max(0, b * 2) + 0.020 * max(0, -b * 2 - 0.7) ** 2 * 3
    nibbled = lambda q, e: 0.5 - 0.035 * max(0, float(noise([(q * 5, e, 0)], 18)[0]) + 0.1) - 0.012 * abs(float(noise([(q * 23, e, 0)], 19)[0]))
    warp = lambda a, b: (np.clip(a, -nibbled(b, 1), nibbled(b, 2)), np.clip(b, -nibbled(a, 3), nibbled(a, 4)))
    g = np.array([[f.at(warp(a, b)[0] * wide + 0.008 * float(noise([(b * 9, 0, 1)], 5)[0]), 0.011 + curl(a, b) + 0.003 * float(noise([(a * 7, 0, b * 11)], 6)[0]), warp(a, b)[1] * long + 0.008 * float(noise([(a * 8, 1, 0)], 7)[0])) for b in zs] for a in xs])
    k.tint(k.straw, vec(0.40, 0.33, 0.20), 0.02)
    c = np.array([[1 + 0.30 * float(noise([(a * 3, 2, b * 5)], 8)[0]) + 0.16 * float(noise([(a * 11, 2, b * 17)], 9)[0]) for b in zs] for a in xs])[..., None]
    sheet(k.straw, g, lengths(g) * 1.35, k.straw.brush * c, both=False, flip=True)
    rim = np.concatenate([g[:, 0], g[-1, 1:], g[::-1, -1][1:], g[0, ::-1][1:]])
    k.tint(k.straw, vec(0.40, 0.30, 0.15), 0.03)
    tube(k.straw, rim - UP * 0.004, 0.0075, 5, ends=False)
    r = k.r
    for _ in range(36):
        # Ends that have come loose.
        b, s = r.uniform(-0.5, 0.5), r.choice((-1, 1))
        p = f.at(r.uniform(-0.5, 0.5) * wide, 0.008, s * long / 2)
        k.tint(k.straw, vec(0.50, 0.39, 0.20), 0.2)
        tube(k.straw, [p, p + f.z * s * r.uniform(0.01, 0.03) + UP * 0.004, p + f.z * s * r.uniform(0.03, 0.07) + f.x * r.uniform(-0.02, 0.02) - UP * 0.005], 0.0014, 3, ends=False)


def nails(r):
    """What eighty years of guests have driven into the lime: nails, some with their rust under them, holes where there was one, and what is left of knocks and scrapes."""
    k, g = r.k, np.random.default_rng(91)
    for side, x, y, left in (("west", 4.28, 1.66, 2), ("west", 2.20, 1.72, 0), ("west", 1.72, 1.78, 1), ("front", 1.34, 1.71, 0), ("front", 1.49, 1.56, 1), ("east", 2.62, 1.50, 2), ("east", 2.34, 1.66, 0), ("east", 4.55, 1.82, 1), ("end", 3.40, 1.58, 0), ("end", 1.24, 1.72, 1)):
        w, f = r.skin[side], r.w[side].f
        if left:
            x, y = w.beside(x, y)
            if left > 1:
                stroke(k, w, [(x + 0.001, y), (x + g.uniform(-0.003, 0.003), y - 0.03), (x, y - g.uniform(0.07, 0.16))], (0.003, 0.0055, 0.0015), WASH * vec(0.62, 0.45, 0.28), 0.0027)
            k.tint(k.iron, vec(2.4, 1.8, 1.4), 0.2)
            o = f.at(x, y, 0)
            tip = o + f.z * 0.030 + UP * g.uniform(0.002, 0.010) + f.x * g.uniform(-0.004, 0.004)
            tube(k.iron, [o, tip], [0.0026, 0.0024], 4)
            k.iron.face([tip + f.x * 0.0058 * cos(q) + f.y * 0.0058 * sin(q) + f.z * 0.001 for q in np.linspace(0, 2 * pi, 7)[:-1]], f.z, [(0, 0)] * 6)
        else:
            blob(k, w, x, y, 0.0042, vec(0.06, 0.045, 0.045), 0.0028, 6, rough=0.3)
            blob(k, w, x + 0.006, y - 0.007, 0.008, CREAM * 0.8, 0.0026, 6, rough=0.45)
    # Where furniture, heels and hands have gone along the dado.
    for side, x, y, sx, sy, n in (("east", 4.5, 0.66, 0.35, 0.10, 10), ("east", 1.2, 0.45, 0.5, 0.18, 6), ("front", 2.8, 0.68, 0.5, 0.05, 10), ("west", 1.9, 0.50, 0.3, 0.14, 5), ("west", 3.3, 0.60, 0.4, 0.12, 5), ("end", 2.9, 0.40, 0.35, 0.16, 7)):
        for _ in range(n):
            a, b, q, l = x + g.normal(0, sx), np.clip(y + g.normal(0, sy), 0.16, 0.95), g.normal(0, 0.35), g.uniform(0.015, 0.11)
            if not (0.20 < a < r.w[side].long - 0.20):
                continue
            pale = DADO * 0.74 + CREAM * 0.26 if g.random() < 0.6 else DADO * 0.45
            stroke(k, r.skin[side], [(a, b), (a + l * 0.5 * cos(q), b + l * 0.5 * sin(q) + 0.002), (a + l * cos(q), b + l * sin(q))], (0.0006, g.uniform(0.0012, 0.0034), 0.0006), pale, 0.0027)
    # Beads on a string, for somebody's prayers, on the nail at the head of the bed.
    f = r.w["front"].f
    o = f.at(1.49, 1.566, 0.026)
    n = 24
    loop = []
    for t in np.linspace(0, 1, n + 1):
        h = 0.5 - 0.5 * cos(2 * pi * t)
        loop.append(o + f.x * (0.030 * sin(2 * pi * t) * (0.5 + 0.5 * h) + 0.004 * h) - UP * 0.215 * h - f.z * 0.012 * h)
    k.tint(k.rope_batch, vec(0.35, 0.28, 0.20), 0.05)
    tube(k.rope_batch, loop, 0.0010, 3, ends=False)
    for j, p in enumerate(loop[1:-1]):
        big = j in (5, 11, 17)
        k.tint(k.hide, vec(0.30, 0.17, 0.085) if not big else vec(0.55, 0.50, 0.42), 0.12)
        e = 0.0078 if big else 0.0054
        turned(k.hide, HOUSE.on(*((p - HOUSE.o) @ np.stack([HOUSE.x, HOUSE.y, HOUSE.z], 1))), [(0, -e), (e * 0.8, -e * 0.55), (e * 0.8, e * 0.55), (0, e)], 6)


def twigs(r):
    """Under the painted window there is a real jug with real twigs, dry since the spring."""
    k, g = r.k, r.r
    f = r.table.on(0.50, 0, 0.105)
    jug(k, f, 0.062, 0.165, vec(0.33, 0.25, 0.185), turn=2.4, seed=7, shine=0.10, tone=lambda s, a, y: 1 - 0.55 * np.clip((y - 0.085 - 0.018 * sin(2 * a + 1) - 0.010 * sin(5 * a)) * 60, 0, 1) * (1 - vec(0.62, 0.72, 0.62)))
    for j in range(6):
        a = 2 * pi * j / 6 + g.uniform(-0.4, 0.4)
        lean, high = g.uniform(0.05, 0.13), g.uniform(0.16, 0.30)
        foot = f.at(0.015 * cos(a), 0.10, 0.015 * sin(a))
        z = max(-0.055, lean * sin(a))
        way = bend([foot, f.at(0.025 * cos(a), 0.17, 0.02 * sin(a)), f.at(lean * 0.6 * cos(a), 0.17 + high * 0.5, 0.6 * z), f.at(lean * cos(a), 0.17 + high, z)], 3)
        k.tint(k.clay, vec(0.16, 0.11, 0.07), 0.1)
        tube(k.clay, way, np.linspace(0.0028, 0.0013, len(way)), 4, ends=False)
        tip = way[-1]
        for _ in range(21):
            t = g.random()
            p = tip + unit(way[-1] - way[-3]) * (0.075 * t - 0.03) + vec(*g.normal(0, 0.010 * (1.1 - t), 3))
            k.tint(k.clay, (vec(0.36, 0.25, 0.42) if g.random() < 0.6 else vec(0.36, 0.27, 0.20)) * g.uniform(0.6, 1.2), 0.05)
            e = g.uniform(0.0035, 0.006)
            n = unit(g.normal(size=3) + vec(0, 0.3, 0.6))
            x = unit(np.cross(n, vec(0.3, 1, 0.1))) * e
            y = np.cross(n, x)
            for s in (1, -1):
                k.clay.face([p + x, p + y, p - x, p - y], n * s, [(0, 0)] * 4)
        for _ in range(3):
            i = int(g.integers(3, len(way) - 1))
            q = g.uniform(0, 2 * pi)
            out = vec(cos(q), g.uniform(-0.9, 0.1), abs(sin(q)) * 0.6)
            dry_leaf(k, way[i], unit(out), g.uniform(0.030, 0.045), vec(0.30, 0.25, 0.11) * g.uniform(0.7, 1.3))
    for x, z in ((0.43, 0.20), (0.60, 0.21), (0.56, 0.145)):
        dry_leaf(k, r.table.at(x, 0.003, z), unit(vec(g.normal(), 0.02, g.normal())), 0.034, vec(0.32, 0.25, 0.11))


def dry_leaf(k, p, way, long, colour):
    side = unit(np.cross(way, UP + 0.01))
    up = np.cross(side, way)
    at = lambda a, b, c: p + way * long * a + side * long * b + up * long * c
    for s in (-1, 1):
        q = [at(0, 0, 0), at(0.25, 0.15 * s, 0.13), at(0.6, 0.12 * s, 0.10), at(1, 0.02 * s, -0.16), at(0.5, 0, 0.01)]
        for e in (1, -1):
            k.tint(k.clay, colour, 0.06)
            k.clay.face(q, up * e, [(0, 0)] * 5)


# ------------------------------------------------------------------------------------------------- the light
def lights(r):
    """One lantern burns here by day too, for there is no window. At dusk somebody lights a candle on the table and one by the bed."""
    k = r.always
    u, v = LANTERN
    p = HOUSE.at(u, 2.215, v)
    k.tint(k.iron, vec(1.5, 1.3, 1.1), 0.03)
    tube(k.iron, bend([p + UP * 0.02, p - UP * 0.02, p - UP * 0.045 + HOUSE.x * 0.012, p - UP * 0.062, p - UP * 0.050 - HOUSE.x * 0.013], 3), 0.0045, 5)
    lantern(k, place(u, 2.215 - 0.060, v, 20))
    candle_table = r.table.on(1.015, 0, 0.470)
    stick(r, candle_table, 0.145, 900_000)
    w = r.w["front"].f
    bracket(k, w, 1.72, 1.36)
    stick(r, w.on(1.72, 1.36, 0.205), 0.10, 400_000, 0.060)


def lantern(k, f):
    """Iron and horn. It hangs by a ring, and its light comes out all round and under it."""
    iron = vec(1.5, 1.3, 1.1)
    s, h, top = 0.066, 0.175, -0.125
    k.tint(k.iron, iron, 0.03)
    tube(k.iron, [f.at(0.020 * cos(t), -0.020 + 0.022 * sin(t), 0) for t in np.linspace(0, 2 * pi, 13)], 0.0032, 5, ends=False)
    turned(k.iron, f, [(s * 1.13, top - 0.016), (s * 1.16, top - 0.014), (s * 1.17, top + 0.004), (s * 1.10, top + 0.016), (s * 0.55, top + 0.082), (s * 0.20, top + 0.104), (s * 0.08, top + 0.108), (0, top + 0.109)], 16, 0.015, 3)
    turned(k.iron, f, [(0, top - 0.001), (s * 1.20, top - 0.022)], 16)
    turned(k.iron, f, [(0, top - h - 0.016), (s * 1.22, top - h - 0.016), (s * 1.24, top - h - 0.010), (s * 1.24, top - h + 0.020), (s * 1.10, top - h + 0.022), (s * 1.10, top - h), (0, top - h)], 16)
    for j in range(8):
        # The holes in its hat, through which the smoke goes.
        a = 2 * pi * j / 8
        k.tint(k.glow, vec(0.35, 0.20, 0.07), 0)
        o, n = f.at(s * 0.855 * cos(a), top + 0.0470, s * 0.855 * sin(a)), unit(f.way(cos(a), 0.55, sin(a)))
        x = unit(np.cross(UP, n))
        y = np.cross(n, x)
        k.glow.face([o + n * 0.003 + x * 0.005 * cos(t) + y * 0.0075 * sin(t) for t in np.linspace(0, 2 * pi, 7)[:-1]], n, [(0, 0)] * 6)
    # Straps of sheet iron, cut by hand, and the door among them with its hinges and its hook.
    for a, e in ((0.3, 0.0085), (1.62, 0.0075), (2.95, 0.0095), (4.15, 0.0070), (4.34, 0.0070), (5.35, 0.0070)):
        n, x = f.way(cos(a), 0, sin(a)), f.way(-sin(a), 0, cos(a))
        for lo, hi in ((0, 1 / 3), (1 / 3, 2 / 3), (2 / 3, 1)):
            k.tint(k.iron, iron * 0.9, 0.06)
            p0, p1 = (f.at(0, top - h + h * q, 0) + n * (s * 1.125 + 0.0012 * sin(9 * q + a)) for q in (lo, hi))
            for w in (n, -n):
                k.iron.face([p0 - x * e, p0 + x * e, p1 + x * e, p1 - x * e], w, [(0, 0)] * 4)
    for y in (0.20, 0.80):
        k.tint(k.iron, iron, 0.05)
        tube(k.iron, [f.at(s * 1.155 * cos(t), top - h + h * y, s * 1.155 * sin(t)) for t in (4.10, 4.25, 4.40)], 0.0045, 5)
    tube(k.iron, [f.at(s * 1.15 * cos(t), top - h * 0.48, s * 1.15 * sin(t)) for t in (5.16, 5.34, 5.50)], 0.0022, 4)
    # The horn: bright by the flame, and brown where smoke lies on it.
    m = k.glow
    n, rows = 20, 9
    for i in range(n):
        for j in range(rows):
            q, tone = [], []
            for a, b in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)):
                t, y = 2 * pi * a / n, b / rows
                q.append(f.at(s * 1.08 * cos(t), top - h + h * y, s * 1.08 * sin(t)))
                bright = 0.05 + 0.20 * np.exp(-(((y - 0.40) / 0.30) ** 2)) * (0.8 + 0.2 * sin(3 * t)) + 1.9 * np.exp(-(((y - 0.40) / 0.13) ** 2)) * cos(1.5 * t + 0.6) ** 6
                # Horn is never clear: it has clouds in it, and smoke has browned it from above.
                bright *= (0.80 + 0.45 * float(noise([(cos(t) * 2.2, y * 1.3, sin(t) * 2.2)], 44)[0])) * (1 - 0.45 * max(0, y - 0.55) / 0.45)
                tone.append(vec(1.0, 0.56 + 0.38 * min(1, bright), 0.20 + 0.55 * min(1, bright)) * bright * 1.75)
            m.brush = vec(1, 1, 1)
            mid = sum(q) / 4
            m.face(q, mid - f.at(0, (mid - f.o)[1], 0), [(0, 0)] * 4, tones=tone)
    k.light(f.at(0, top - h * 0.55, 0), 0.030, LAMP * 0.55, True)
    k.light(f.at(0, top - h - 0.030, 0), 0.045, LAMP * 0.45, True)


LAMP = 700_000
FILL = [((6.4, 1.6, 12.2), 3_000), ((7.9, 1.5, 12.2), 3_000), ((6.7, 1.3, 14.4), 500)]


def bracket(k, w, x, y):
    board(k, w, (x - 0.065, x + 0.065), (y - 0.022, y), (0.070, 0.285), vec(0.60, 0.49, 0.38), 2, parts=2)
    hewn(k, w.at(x, y - 0.16, 0.078), w.at(x, y - 0.030, 0.205), 0.028, 0.030, vec(0.75, 0.54, 0.36), up=w.z, wave=0.001, chip=0.005)


def stick(r, f, high, strong, dish=0.066):
    """A candle of tallow in an iron dish, with what has run down it."""
    k = r.always
    k.tint(k.iron, vec(1.9, 1.6, 1.4), 0.04)
    turned(k.iron, f, [(dish * 0.72, 0), (dish * 0.80, 0.003), (dish, 0.014), (dish * 1.03, 0.016), (dish * 0.97, 0.013), (dish * 0.74, 0.005), (0.0, 0.005)], 18, 0.01, 2)
    tube(k.iron, [f.at(dish * 0.98, 0.012, 0), f.at(dish * 1.30, 0.020, 0.012), f.at(dish * 1.42, 0.022, 0), f.at(dish * 1.30, 0.020, -0.012), f.at(dish * 0.98, 0.012, -0.002)], 0.0032, 5, ends=False)
    k.tint(k.wax, vec(0.80, 0.70, 0.50), 0.02)
    foot, rad = 0.0055, 0.0125
    lean = vec(0.004, 0, 0.003)
    g = np.random.default_rng(int(high * 1000))
    n, rows = 12, 8
    run = g.uniform(0, 1, n) ** 3
    high = high + 0.0025
    grid = np.array([[f.at(*(vec(0, foot + high * y, 0) + lean * y)) + f.way(cos(a), 0, sin(a)) * rad * (1 + 0.55 * run[i % n] * (0.2 < y < 0.96) + 0.10 * (y > 0.9) + (0.95 + 0.35 * sin(2 * a + 1) + 0.2 * sin(5 * a)) * (y == 0) + 0.34 * (y == 0.045)) for y in (0, 0.045, 0.13, 0.32, 0.55, 0.78, 0.92, 1)] for i, a in enumerate(np.linspace(0, 2 * pi, n + 1))])
    sheet(k.wax, grid, lengths(grid), k.wax.brush, both=False, flip=grid_normals(grid)[2, 3] @ (grid[2, 3] - f.at(0, foot + high * 0.5, 0)) < 0)
    c = f.at(*(vec(0, foot + high - 0.004, 0) + lean))
    rim = grid[:-1, -1]
    for a, b in zip(rim, np.roll(rim, -1, 0)):
        k.wax.face([a, b, c], UP, [(0, 0)] * 3)
    k.tint(k.iron, vec(0.6, 0.5, 0.5), 0)
    tube(k.iron, [c, c + UP * 0.012 + f.x * 0.001], 0.0014, 3, ends=False)
    from loft import flame

    flame(r.evening, f.on(lean[0], foot + high + 0.008, lean[2]), strong)


# Where the eye is, where it looks, and the angle from top to bottom: U, height over the floor, V.
VIEWS = dict(
    bed=((7.35, 1.60, 13.55), (5.55, 0.62, 11.35), 62),
    window=((7.55, 1.58, 12.95), (7.78, 1.20, 10.5), 62),
    table=((7.35, 1.42, 11.75), (7.95, 0.78, 10.80), 62),
    wool=((7.20, 1.58, 12.60), (8.75, 1.20, 12.85), 70),
    chest=((6.95, 1.55, 13.35), (5.05, 0.90, 14.25), 66),
    wash=((7.35, 1.55, 14.10), (8.80, 0.95, 15.10), 62),
    back=((7.30, 1.60, 11.60), (6.60, 1.05, 15.8), 70),
)
