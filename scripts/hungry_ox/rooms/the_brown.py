"""The brown room of the Hungry Ox, the best that the house has. A skipper's widow rents it by the month when the Serle is high and stands in
her own house outside the wall, and she has taken with her what the water must not have.

The bed has the hangings of 1480: a tester on cords under the joists, and the curtain at its corner tied up in a bag. Her husband's pole
hangs over the door, as it does with the boat-families. His boots stand where they stood at home.

Cloth is let fall here over what bears it (`settle`), thread by thread, so that it lies as cloth does. That takes some seconds, and is
kept in the temporary directory until something of it changes.
"""
import hashlib
import tempfile
from math import cos, hypot, pi, sin
from pathlib import Path

import numpy as np

from loft import clogs, flame
from paint_brown import CELLS, GUTTER, SIDE
from shell import *  # noqa: F403

# ------------------------------------------------------------------------------------------------- what things are made of
for name, metres in dict(brwood=1.5, brlime=2.5, brcloth=1.0, brthing=1.0).items():
    pictures.add(name, metres)
own = lambda cell: pictures.picture(CELLS[cell][0])[CELLS[cell][2] + GUTTER:CELLS[cell][2] + CELLS[cell][4] - GUTTER, CELLS[cell][1] + GUTTER:CELLS[cell][1] + CELLS[cell][3] - GUTTER].mean((0, 1))
# The material, its small picture, and the tint: what a brush of one gives back on the whole. None is the picture as it is.
PATCHES = dict(
    rope=("cord", pictures.LINEN), cloth=("wool", pictures.CANVAS), clay=("clay", (1, 1, 1)), straw=("straw", (1, 1, 1)), wax=("rind", (0.8, 0.8, 0.8)), iron=("iron", (0.020, 0.0165, 0.0145)),
    wicker=("withy", None), wool=("wool", (1, 1, 1)), linen=("linen", (1, 1, 1)), hide=("hide", (1, 1, 1)), glaze=("glaze", (1, 1, 1)), pewter=("pewter", (1, 1, 1)), crust=("crust", None),
    brass=("brass", None), brocade=("brocade", None), cover=("cover", None), fleece=("fleece", None), towel=("towel", None), cushion=("cushion", None), hanging=("hanging", None),
    runner=("runner", None), tick=("tick", None), mat=("mat", None), ash=("ash", None), leaf=("leaf", (1, 1, 1)), saint=("saint", None))
FIXED = {"towel", "cushion", "hanging", "saint", "runner"}
for name, (cell, tint) in PATCHES.items():
    pictures.KINDS[name] = (CELLS[cell][0], np.ones(3) if tint is None else np.asarray(tint, float) / own(cell))
    pictures.TILES[name] = 1.0
pictures.KINDS["oak"] = pictures.KINDS["deck"] = ("brwood", vec(0.319, 0.247, 0.180) / pictures.even("brwood"))
pictures.KINDS["plaster"] = ("brlime", vec(0.390, 0.330, 0.244) / pictures.even("brlime"))
pictures.TILES.update(oak=1.5, deck=1.5, plaster=2.5)
# It is the best room in the house and has the light of the south, so one may see what there is.
TONE = dict(day=42.0, even=0.055, evening=2.2)
# What the walls throw about: less than elsewhere, so that the corners far from the window are dim.
FILL = [((u, 1.3, v), 25_000) for u in (10.5, 13.4) for v in (22.8, 26.0)]
# The longest side of a triangle when the light is worked out.
FINE = dict(oak=0.60, deck=0.15, plaster=0.32)

W = on_oak  # A colour on wood, as a share of the light.
BROWN, TAWNY, RUSSET, PALE = vec(0.105, 0.052, 0.026), vec(0.235, 0.122, 0.055), vec(0.20, 0.070, 0.035), vec(0.60, 0.545, 0.43)
WAINSCOT, FLOOR, WALNUT, BEAM = vec(0.235, 0.142, 0.078), vec(0.40, 0.290, 0.185), vec(0.155, 0.086, 0.045), vec(0.165, 0.110, 0.068)
SALT, LEAD, WOAD, MADDER = vec(0.30, 0.165, 0.085), vec(0.30, 0.295, 0.275), vec(0.085, 0.13, 0.19), vec(0.26, 0.055, 0.032)
LATTEN = vec(0.80, 0.90, 1.12)
P = HOUSE.at


class Patch(Marked):
    """A material with a small picture on a sheet with others. A face that goes over the edge of its picture is cut there, and goes on
    from the other side."""

    # Something that shines has a light spot where the window would be seen in it by one who stands in the middle of the room.
    PANE, EYE = P(12.05, 1.3, 27.6), P(12.4, 1.6, 24.0)

    def __init__(self, kit, cell, fixed, gleam=0.0, loose=False):
        super().__init__(1.0, kit)
        self.gleam, self.loose = gleam, loose
        _, x, y, w, h, *self.metres = CELLS[cell]
        self.low, self.size, self.fixed = np.array([x + GUTTER, y + GUTTER]) / SIDE, np.array([w - 2 * GUTTER, h - 2 * GUTTER]) / SIDE, fixed

    def face(self, points, normal, uv, normals=None, tones=None):
        uv = np.asarray(uv, float).reshape(-1, 2) / self.metres
        n = len(points)
        if self.gleam:
            p = np.asarray(points, float)
            ways = np.repeat(unit(np.asarray(normal, float))[None], n, 0) if normals is None else np.array([unit(e) for e in normals])
            half_ = [unit(unit(self.PANE - e) + unit(self.EYE - e)) for e in p]
            shine = np.array([max(0.0, a @ b) ** 14 for a, b in zip(ways, half_)])
            tones = (np.ones(n) if tones is None else np.asarray(tones, float)) * (1 - 0.22 * self.gleam + 1.5 * self.gleam * shine)
        shift, self.shift = self.shift, np.zeros(2)
        if self.fixed:
            super().face(points, normal, self.low + np.clip(uv, 0, 1) * self.size, normals, tones)
            self.shift = shift
            return
        uv = uv + shift
        uv -= np.floor(uv.min(0) + 1e-7)
        if self.loose:
            # In a plain stuff nobody sees that a piece of it has moved a little, and it need not be cut where the picture ends.
            over = np.maximum(uv.max(0) - 1, 0)
            uv -= np.where(uv.max(0) - uv.min(0) <= 1, over, 0)
        if (uv.max(0) <= 1 + 1e-6).all():
            super().face(points, normal, self.low + np.clip(uv, 0, 1) * self.size, normals, tones)
            self.shift = shift
            return
        points = np.asarray(points, float)
        ways = np.repeat(np.asarray(normal, float)[None], n, 0) if normals is None else np.asarray(normals, float)
        row = np.concatenate([uv, points, ways, np.ones((n, 1)) if tones is None else np.asarray(tones, float).reshape(-1, 1)], 1)
        pieces = [row]
        for axis in (0, 1):
            out = []
            for q in pieces:
                lo, hi = int(np.floor(q[:, axis].min() + 1e-7)), int(np.ceil(q[:, axis].max() - 1e-7))
                for cell in range(lo, max(hi, lo + 1)):
                    s = q
                    for line, sign in ((cell, 1), (cell + 1, -1)):
                        side = (s[:, axis] - line) * sign
                        if (side >= -1e-9).all():
                            continue
                        new = []
                        for a, b, da, db in zip(s, np.roll(s, -1, 0), side, np.roll(side, -1)):
                            if da >= 0:
                                new.append(a)
                            if da * db < 0:
                                new.append(a + (b - a) * (da / (da - db)))
                        s = np.array(new) if len(new) > 2 else np.zeros((0, 9))
                        if not len(s):
                            break
                    if len(s):
                        out.append((s - np.eye(9)[axis] * cell))
            pieces = out
        for q in pieces:
            super().face(list(q[:, 2:5]), normal, self.low + np.clip(q[:, :2], 0, 1) * self.size, list(q[:, 5:8]) if normals is not None else None, list(q[:, 8]) if tones is not None else None)
        self.shift = shift


LOOSE = {"wool", "linen", "hide", "fleece", "clay", "ash", "iron", "brass", "pewter", "glaze", "rope", "leaf", "wax", "straw", "crust"}


def dress(k):
    whole = k.pole

    def pole(a, b, r, base, m=None, n=6, *rest, **more):
        return whole(a, b, r, base, m, min(n, 3 if r < 0.0036 else 4 if r < 0.0062 else 5 if r < 0.0095 else 6 if r < 0.014 else 8), *rest, **more)

    k.pole = pole
    for name, (cell, _) in PATCHES.items():
        k.batches[name] = Patch(k, cell, name in FIXED, dict(brass=1.0, pewter=0.9, glaze=0.6).get(name, 0.0), name in LOOSE)


# ------------------------------------------------------------------------------------------------- cloth
def weave(index, wide, long, bend=0.10, shear=0.30, wrap=False):
    """The threads of a cloth whose corners are `index` (n by m): pairs that want to stay as far apart as they are, in groups where
    nobody is in two pairs. `wide` is the length of a step along the first way, `long` along the other: numbers, or one for each row."""
    out = []
    n, m = index.shape

    def add(a, b, rest, stiff, parity):
        rest = np.broadcast_to(rest, a.shape)
        for e in (0, 1):
            keep = parity == e
            if keep.any():
                out.append((a[keep], b[keep], rest[keep], stiff))

    I, J = np.mgrid[0:n, 0:m]
    wide, long = np.broadcast_to(np.asarray(wide, float), (n, m)), np.broadcast_to(np.asarray(long, float), (n, m))
    for step, stiff in ((1, 1.0), (2, bend)):
        if stiff:
            add(index[:-step], index[step:], wide[:-step] * step, stiff, (I[:-step] // step) % 2)
            add(index[:, :-step], index[:, step:], long[:, :-step] * step, stiff, (J[:, :-step] // step) % 2)
    if wrap:
        add(index[-1:], index[:1], wide[:1], 1.0, I[:1] * 0)
    if shear:
        d = np.hypot(wide, long)[:-1, :-1]
        add(index[:-1, :-1], index[1:, 1:], d, shear, I[:-1, :-1] % 2)
        add(index[1:, :-1], index[:-1, 1:], d, shear, I[:-1, :-1] % 2)
    return out


def box(lo, hi, round_=0.02):
    """Something with six sides and round edges, for cloth to lie on."""
    lo, hi = np.asarray(lo, float), np.asarray(hi, float)
    c, h = (lo + hi) / 2, (hi - lo) / 2 - round_

    def near(q):
        s = np.sign(q - c)
        u = np.abs(q - c) - h
        out = np.maximum(u, 0)
        far = np.linalg.norm(out, axis=1)
        inside = far < 1e-9
        way = np.where(inside[:, None], np.eye(3)[u.argmax(1)], out / np.maximum(far, 1e-9)[:, None]) * s
        return np.where(inside, u.max(1), far) - round_, way

    return near


def rod(a, b, r):
    a, b = np.asarray(a, float), np.asarray(b, float)

    def near(q):
        t = np.clip((q - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
        d = q - a - t[:, None] * (b - a)
        far = np.maximum(np.linalg.norm(d, axis=1), 1e-9)
        return far - r, d / far[:, None]

    return near


def half(point, way):
    """All that lies behind a plane."""
    point, way = np.asarray(point, float), unit(np.asarray(way, float))
    return lambda q: ((q - point) @ way, np.repeat(way[None], len(q), 0))


def relief(p, step=0.03, more=0.0):
    """What lies on a cloth that has come to rest: how high it is at each place, seen from above."""
    q = p.reshape(-1, 3)
    lo = q[:, (0, 2)].min(0) - 0.1
    size = np.ceil((q[:, (0, 2)].max(0) + 0.1 - lo) / step).astype(int) + 1
    gx, gz = np.meshgrid(*(lo[e] + step * np.arange(size[e]) for e in (0, 1)), indexing="ij")
    d = (gx[..., None] - q[:, 0]) ** 2 + (gz[..., None] - q[:, 2]) ** 2
    near4 = np.argpartition(d, 4, axis=2)[..., :4]
    high = np.where(np.take_along_axis(d, near4, 2).min(2) < 0.07**2, q[near4, 1].max(2), -9.0)

    def near(x):
        i = np.clip(np.round((x[:, (0, 2)] - lo) / step).astype(int), 0, size - 1)
        out = (x[:, (0, 2)] < lo).any(1) | (x[:, (0, 2)] > lo + step * (size - 1)).any(1)
        far = x[:, 1] - high[i[:, 0], i[:, 1]] - more
        return np.where(out | (far < -0.12), 9.0, far), np.repeat(vec(0, 1, 0)[None], len(x), 0)

    return near


def settle(name, p, groups, bodies, held=(), steps=170, rounds=9, rub=0.55, thick=0.004, puff=None, damp=0.97, sweep=None):
    """Let cloth fall and lie still. `p` are its corners, `bodies` what it lies on, `held` the corners that somebody holds, `puff` a
    function that blows it up from within, and `thick` how far each corner stays off what it lies on."""
    p = np.asarray(p, float)
    shape = p.shape
    p = p.reshape(-1, 3)
    key = hashlib.sha1(b"".join([name.encode(), p.round(5).tobytes(), np.asarray(held, int).tobytes(), repr((steps, rounds, rub, damp)).encode(), np.asarray(thick).tobytes(), *(np.asarray(g[2]).tobytes() + repr(g[3]).encode() for g in groups),
                                 *(np.round(b(p)[0], 5).tobytes() for b in bodies), *([np.round(puff(p), 6).tobytes()] if puff else [])])).hexdigest()[:20]
    kept = Path(tempfile.gettempdir()) / "ox_brown_cloth" / f"{key}.npy"
    if kept.exists():
        return np.load(kept).reshape(shape)
    free = np.ones(len(p))
    free[np.asarray(held, int)] = 0
    pairs = []
    for a, b, rest, stiff in groups:
        wa, wb = free[a], free[b]
        both = np.maximum(wa + wb, 1e-9)
        pairs.append((a, b, rest, stiff * wa / both, stiff * wb / both))
    v, dt = np.zeros_like(p), 1 / 60
    loose = free[:, None]
    for step in range(steps):
        v[:, 1] -= 9.8 * dt
        if puff:
            v += puff(p) * dt
        q = p + v * dt * loose
        for turn in range(rounds):
            for a, b, rest, wa, wb in pairs:
                d = q[b] - q[a]
                long = np.sqrt((d * d).sum(1))
                e = d * ((long - rest) / np.maximum(long, 1e-9))[:, None]
                q[a] += e * wa[:, None]
                q[b] -= e * wb[:, None]
            for near in bodies:
                far, way = near(q)
                deep = np.maximum(thick - far, 0) * free
                q += way * deep[:, None]
                if turn == rounds - 1:
                    touch = deep > 0
                    move = q - p
                    along = move - way * (move * way).sum(1)[:, None]
                    q -= along * (rub * touch * free)[:, None]
        v = (q - p) / dt * damp
        fast = np.linalg.norm(v, axis=1, keepdims=True)
        v *= np.minimum(1, 2.5 / np.maximum(fast, 1e-9))
        p = q
    kept.parent.mkdir(exist_ok=True)
    np.save(kept, p)
    return p.reshape(shape)


def ways_of(p, wrap=False):
    """Which way a grid of corners looks, at each of them."""
    if wrap:
        a = np.roll(p, -1, 0) - np.roll(p, 1, 0)
    else:
        a = np.gradient(p, axis=0)
    n = np.cross(a, np.gradient(p, axis=1))
    return n / np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)


def outward(p):
    """Which side of a tube is its outer one: 1 or -1."""
    return 1 if (ways_of(p, True) * (p - p.mean(0))).sum() > 0 else -1


def grooves(p, side, far=3, much=14.0, wrap=False, axis=0):
    """How dark a cloth is in its folds: what lies lower than what is a little to both sides gets less of everything."""
    if wrap:
        beside = (np.roll(p, far, axis) + np.roll(p, -far, axis)) / 2
    else:
        q = np.pad(p, [(far, far) if e == axis else (0, 0) for e in range(3)], mode="edge")
        beside = (q.take(range(0, p.shape[axis]), axis) + q.take(range(2 * far, 2 * far + p.shape[axis]), axis)) / 2
    return np.clip(0.97 + much * ((p - beside) * ways_of(p, wrap)).sum(2) * side, 0.50, 1.12)


def enough(p, tones, tol, wrap):
    """Which rows of a grid one needs: a row that lies on the straight line between its neighbours, to within `tol`, is left out."""
    n = p.shape[0]
    last = n if wrap else n - 1
    at = lambda i: p[i % n]
    kept = [0]
    while kept[-1] < last:
        a = kept[-1]
        b = a + 1
        while b < last and b - a < 6:
            c = b + 1
            good = True
            for e in range(a + 1, c):
                s = (e - a) / (c - a)
                if np.linalg.norm(at(a) * (1 - s) + at(c) * s - at(e), axis=1).max() > tol or (tones is not None and np.abs(tones[a] * (1 - s) + tones[c % n] * s - tones[e % n]).max() > 0.13):
                    good = False
                    break
            if not good:
                break
            b = c
        kept.append(b)
    return kept


def lay(m, f, p, uv, side=1, off=0.0, wrap=False, tones=None, only=None, skip=(1, 1), tol=0.0022):
    """Draw a grid of corners in a frame. `side` is which of its two sides, and `off` how far out from the middle of the cloth. Of the
    corners only each so many is drawn as `skip` says, for a cloth has to fall with more of them than one sees."""
    n = ways_of(p, wrap) * side
    q = p + n * off
    to = np.stack([f.x, f.y, f.z])
    hand = np.sign(np.linalg.det(to))
    q, n = f.o + q @ to, n @ to
    rows, cols = p.shape[:2]
    I = list(range(0, rows + (1 if wrap else 0), skip[0]))
    J = list(range(0, cols, skip[1]))
    if skip == (1, 1) and only is None and tol:
        I = enough(p, tones, tol, wrap)
        J = enough(p.transpose(1, 0, 2), None if tones is None else tones.T, tol, False)
    I, J = (I if I[-1] == rows - (0 if wrap else 1) else I + [rows - (0 if wrap else 1)]), (J if J[-1] == cols - 1 else J + [cols - 1])
    for i, i1 in zip(I, I[1:]):
        for j, j1 in zip(J, J[1:]):
            if only is not None and not only(i, j):
                continue
            c = [(i, j), (i1, j), (i1, j1), (i, j1)]
            a = [q[x % rows, y] for x, y in c]
            way = np.cross(a[2] - a[0], a[3] - a[1]) * side * hand
            b = [n[x % rows, y] for x, y in c]
            b = [e if e @ way > 0 else unit(way) for e in b]
            m.face(a, way, [uv(x, y) for x, y in c], b, None if tones is None else [tones[x % rows, y] for x, y in c])


def hem(m, f, p, edge, off, uv):
    """The edge of a thick cloth, between its two sides. `edge` is a list of corners (i, j) along it."""
    n = ways_of(p)
    to = np.stack([f.x, f.y, f.z])
    for (a, b), (c, d) in zip(edge, edge[1:]):
        q = [p[a, b] + n[a, b] * off, p[c, d] + n[c, d] * off, p[c, d] - n[c, d] * off, p[a, b] - n[a, b] * off]
        way = np.cross(q[1] - q[0], q[3] - q[0])
        middle = p[max(0, min(a, p.shape[0] - 1)), b]
        inner = p[p.shape[0] // 2, p.shape[1] // 2]
        way = way if way @ (middle - inner) > 0 else -way
        m.face([f.o + e @ to for e in q], way @ to, [uv(a, b), uv(c, d), uv(c, d), uv(a, b)])


def cushion_of(name, wide, long, full, bodies, start, turn, n=13, seed=1, steps=150, rounds=8, bend=0.06, sag=None):
    """A bag of feathers, sewn from two pieces. `start` is where its middle is let go and `turn` a 3 by 3 of its own ways. Gives
    its front and its back."""
    m = max(5, round(n * long / wide))
    front = np.arange(n * m).reshape(n, m)
    back = front.copy()
    back[1:-1, 1:-1] = n * m + np.arange((n - 2) * (m - 2)).reshape(n - 2, m - 2)
    a, b = np.meshgrid(np.linspace(-wide / 2, wide / 2, n), np.linspace(-long / 2, long / 2, m), indexing="ij")
    # A seam is never square in its corners.
    s, e = a / (wide / 2), b / (long / 2)
    a, b = a * (1 - 0.13 * np.abs(s) ** 3 * np.abs(e) ** (3 * long / wide)), b * (1 - 0.13 * wide / long * np.abs(e) ** 3 * np.abs(s) ** 3)
    flat = np.stack([a, b], 2).reshape(-1, 2)
    r = np.random.default_rng(seed)
    lift = 0.035 * np.sin(np.linspace(0, pi, n))[:, None] * np.sin(np.linspace(0, pi, m))[None]
    p = np.zeros((n * m + (n - 2) * (m - 2), 3))
    p[back.ravel()] = np.stack([a, -lift, b], 2).reshape(-1, 3)
    p[front.ravel()] = np.stack([a, lift, b], 2).reshape(-1, 3)
    p += r.normal(0, 0.0015, p.shape)
    p = np.asarray(start, float) + p @ np.asarray(turn, float)
    du, dv = wide / (n - 1), long / (m - 1)
    hand = np.sign(np.linalg.det(np.asarray(turn, float)))
    flat_ = np.zeros((len(p), 2))
    flat_[back.ravel()] = flat
    flat_[front.ravel()] = flat
    groups = [(i, j, np.linalg.norm(flat_[i] - flat_[j], axis=1), stiff) for i, j, _, stiff in weave(front, du, dv, bend, 0.25) + weave(back, du, dv, bend, 0.25)]

    def puff(q):
        out = np.zeros_like(q)
        volume = 0.0
        for index, s in ((front, 1), (back, -1)):
            g = q[index]
            way = np.cross(np.gradient(g, axis=1), np.gradient(g, axis=0)) * s
            volume += (way * (g - start)).sum() / 3
            np.add.at(out, index.ravel(), way.reshape(-1, 3))
        press = np.clip(full / max(volume * hand, full * 0.2) - 1, -0.5, 3.0)
        return out / (du * dv) * 170.0 * press * hand

    q = settle(name, p, groups, bodies, steps=steps, rounds=rounds, rub=0.35, thick=0.005, puff=puff, damp=0.93)
    return q[front], q[back]


def bag(k, m, f, them, metres=1.0, piping=None, other=None, fixed=False):
    """Draw a cushion."""
    front, back = them
    n, l = front.shape[:2]
    size = (np.linalg.norm(np.diff(front, axis=0), axis=2).sum(0).mean(), np.linalg.norm(np.diff(front, axis=1), axis=2).sum(1).mean())
    uv = (lambda i, j: (j / (l - 1), i / (n - 1))) if fixed else (lambda i, j: (j / (l - 1) * size[1] * metres, i / (n - 1) * size[0] * metres))
    way = 1 if (ways_of(front) * (front - back)).sum() > 0 else -1
    lay(m, f, front, uv, way, tol=0)
    lay(other or m, f, back, uv if not fixed else (lambda i, j: (j / (l - 1) * size[1], i / (n - 1) * size[0])), 1 if (ways_of(back) * (back - front)).sum() > 0 else -1, tol=0)
    if piping is not None:
        edge = [front[i, 0] for i in range(n)] + [front[-1, j] for j in range(1, l)] + [front[i, -1] for i in range(n - 2, -1, -1)] + [front[0, j] for j in range(l - 2, -1, -1)]
        edge = [f.at(*q) for q in edge]
        edge = edge[::2] if len(edge) % 2 else [*edge[::2], edge[-1]]
        for a, b in zip(edge, edge[1:]):
            k.pole(a, b, 0.0045, piping, k.wool, 3, 1.0, ends=False, spread=0.02)


def tassel(k, p, way, tone, long=0.06):
    way = unit(np.asarray(way, float))
    k.pole(p, p + way * 0.014, 0.008, tone, k.wool, 6, 1.0)
    for j in range(4):
        a = 2 * pi * j / 4
        out = vec(cos(a), 0, sin(a)) * 0.006
        k.pole(p + way * 0.012 + out * 0.6, p + way * long + out * 1.3, 0.0038, tone * k.r.uniform(0.8, 1.15), k.wool, 3, 0.9, ends=False)


def drapes(m, f, x, top, foot, folds, colour, k, seed=0, amp=0.045, rows=6, per=9, flare=0.0, z=0.0, tol=0.003):
    """A curtain on its rings, from `x[0]` to `x[1]`. Above it has many small folds, and below fewer and deeper ones, and no two are alike."""
    r = np.random.default_rng(900 + seed)
    n = folds * per + 1
    s = np.linspace(0, 1, n)

    def waves(count):
        wander = np.cumsum(np.r_[0, r.uniform(0.5, 1.5, count)])
        at = np.linspace(0, 1, count + 1)
        return np.interp(s, at, wander / wander[-1] * count) * 2 * pi, np.interp(s, at, r.uniform(0.55, 1.30, count + 1))

    (small, a0), (large, a1) = waves(folds), waves(max(1, round(folds * 0.62)))
    drift = r.uniform(0, 6, 4)
    bite = lambda v: np.sign(v) * np.abs(v) ** 0.75
    p, shade = np.zeros((n, rows, 3)), np.ones((n, rows))
    for j, t in enumerate(np.linspace(0, 1, rows)):
        b = min(1.0, t * 1.5) ** 1.3
        ph = large + 0.35 * np.sin(2.2 * t + drift[1] + 3 * s) * t
        deep = 0.60 * (1 - b) * a0 * bite(np.sin(small)) + (0.15 + 0.95 * b) * a1 * bite(np.sin(ph)) * min(1, 0.3 + 1.5 * t)
        middle = (x[0] + x[1]) / 2
        u = middle + (x[0] + (x[1] - x[0]) * s - middle) * (1 + flare * t) + 0.32 * amp * b * a1 * np.sin(2 * ph)
        shade[:, j] = np.clip(0.80 + 0.30 * deep, 0.50, 1.12)
        p[:, j] = np.stack([u + 0.012 * np.sin(5 * t + drift[2]) * t, top + (foot - top) * t + 0.003 * np.sin(ph) * t, z + amp * deep + 0.012 * np.sin(4 * t + drift[2]) * t], 1)
    step = np.r_[0, np.cumsum(np.linalg.norm(np.diff(p[:, rows // 2], axis=0), axis=1))]
    uv = lambda i, j: (step[i], -(foot - top) * j / (rows - 1))
    # In the bottom of a fold it is darker than the light knows of.
    k.tint(m, colour, 0.03)
    lay(m, f, p, uv, -1, 0.004, tones=shade, tol=tol)
    k.tint(m, colour * 0.92, 0.03)
    lay(m, f, p, uv, 1, 0.004, tones=1.60 - shade, tol=tol)
    return p


def over_rail(k, m, f, x, y, back, front, uv, tone, r=0.021, n=10, wave=0.011, seed=0, thin=0.0035):
    """A cloth hung over a rail along X at the height `y`, so far down behind and so far down before."""
    q = np.random.default_rng(700 + seed)
    way = [(-r, -back * e) for e in (1, 0.66, 0.33)] + [(r * -cos(a), r * sin(a)) for a in np.linspace(0, pi, 6)] + [(r, -front * e) for e in (0.15, 0.35, 0.6, 0.8, 1)]
    run = np.r_[0, np.cumsum([np.hypot(b[0] - a[0], b[1] - a[1]) for a, b in zip(way, way[1:])])]
    p = np.zeros((n, len(way), 3))
    a, b, c = q.uniform(0, 6, 3)
    for i, s in enumerate(np.linspace(0, 1, n)):
        for j, (z, h) in enumerate(way):
            down = min(1.0, max(0.0, -h) / 0.5)
            p[i, j] = (x[0] + (x[1] - x[0]) * (0.5 + (s - 0.5) * (1 - 0.06 * down)) + 0.01 * down * sin(a), y + h + 0.010 * (s - 0.5) * sin(b) * (1 if z > 0 else -1), z + np.sign(z) * (wave * down * (1 + sin(2 * pi * 2.3 * s + c) + 0.5 * sin(2 * pi * 5.1 * s + a))))
    k.tint(m, tone, 0.0)
    for side in (1, -1):
        sense = 1 if ways_of(p)[n // 2, -2][2] * side > 0 else -1
        lay(m, f, p, lambda i, j: uv(i / (n - 1), run[j] / run[-1]), side, thin, tones=grooves(p, side, 1, 8.0) if sense > 0 else None)
    return p


# ------------------------------------------------------------------------------------------------- joinery
def slab(k, f, x, y, z, colour, m=None, chip=0.005, skip="", grain=None, spread=0.08):
    """A planed board with its edges broken."""
    k.beam_ = None
    size = vec(x[1] - x[0], y[1] - y[0], z[1] - z[0])
    axis = int(size.argmax()) if grain is None else grain
    c = vec((x[0] + x[1]) / 2, (y[0] + y[1]) / 2, (z[0] + z[1]) / 2)
    a, b = c.copy(), c.copy()
    a[axis] -= size[axis] / 2
    b[axis] += size[axis] / 2
    up = f.y if axis != 1 else f.z
    other = {0: (size[2], size[1]), 1: (size[0], size[2]), 2: (size[0], size[1])}[axis]
    k.beam(f.at(*a), f.at(*b), *other, colour, up=up, chip=chip, m=m, spread=spread)


def turned(k, f, rings, colour, n=10, m=None):
    k.tint(m or k.oak, colour, 0.08)
    k.lathe(m or k.oak, f, rings, n)


def linenfold(k, f, wide, high, colour, folds=3):
    """A panel carved as if linen were hung before it, with its folds. It stands on Y = 0, and its face is at Z = 0."""
    m = k.oak
    shape = [(0.0, 0.0), (0.10, 0.9), (0.22, 1.0), (0.34, 0.55), (0.42, 0.25), (0.5, 0.15), (0.58, 0.25), (0.66, 0.55), (0.78, 1.0), (0.90, 0.9), (1.0, 0.0)]
    deep = 0.014
    k.tint(m, colour, 0.06)
    xs = [(j + s, d) for j in range(folds) for s, d in (shape if j == folds - 1 else shape[:-1])]
    edge = 0.030
    for (a, da), (b, db) in zip(xs, xs[1:]):
        x0, x1 = (-wide / 2 + 0.012 + (wide - 0.024) * v / folds for v in (a, b))
        cut = lambda d: edge * (0.25 + 0.75 * (1 - d))
        slope = f.way(-(db - da) * deep / max(x1 - x0, 1e-6), 0, 1)
        q = [f.at(x0, cut(da), da * deep), f.at(x1, cut(db), db * deep), f.at(x1, high - cut(db), db * deep), f.at(x0, high - cut(da), da * deep)]
        m.face(q, slope, [(x0, -cut(da)), (x1, -cut(db)), (x1, -high + cut(db)), (x0, -high + cut(da))])
        for y, s in ((0.0, -1), (high, 1)):
            e = [(x0, da), (x1, db)]
            m.face([f.at(x0, y - s * cut(da), da * deep), f.at(x1, y - s * cut(db), db * deep), f.at(x1, y, 0), f.at(x0, y, 0)], f.way(0, s, 1.2), [(x0, 0), (x1, 0), (x1, 0.03), (x0, 0.03)], tones=[1, 1, 0.75, 0.75])
    m.face([f.at(x, y, 0.0) for x, y in ((-wide / 2, 0), (wide / 2, 0), (wide / 2, high), (-wide / 2, high))], f.z, [(x, -y) for x, y in ((0, 0), (wide, 0), (wide, high), (0, high))], tones=[0.8] * 4)


def panels(k, f, x, y, count, colour, rail=0.065, thick=0.030, fold=True, folds=3, back=0.012):
    """A frame with panels in it, on the face Z = 0 of a frame: rails above and below, and stiles between."""
    wide = (x[1] - x[0] - rail * (count + 1)) / count
    for h in (y[0] + rail / 2, y[1] - rail / 2):
        slab(k, f, (x[0], x[1]), (h - rail / 2, h + rail / 2), (-thick, 0.0), colour, chip=0.004, grain=0)
    for j in range(count + 1):
        a = x[0] + (wide + rail) * j
        slab(k, f, (a, a + rail), (y[0] + rail, y[1] - rail), (-thick, -0.0015), colour, chip=0.004, grain=1)
    for j in range(count):
        a = x[0] + rail + (wide + rail) * j
        g = f.on(a + wide / 2, y[0] + rail, -thick * 0.5 - back * 0.3)
        if fold:
            linenfold(k, g, wide, y[1] - y[0] - 2 * rail, colour * 0.95, folds)
        else:
            k.plain(k.oak, g, (-wide / 2, wide / 2), (0, y[1] - y[0] - 2 * rail), (-0.01, 0.0), colour * 0.95, skip="lrudb")


def wainscot(r, side, top=1.16):
    """Boards of different breadth, stood on end and planed to lap, under a moulded rail. Somebody rubs them with oil and brick dust
    at Candlemas. Behind and above is the old wall with its lime."""
    k, w, q = r.k, r.w[side], r.k.r
    f = w.f
    k.panel(f, w.long, r.high + LAP, [(a, b, max(c, top), d) for a, b, c, d in w.gaps if d > top], on_lime(vec(0.70, 0.625, 0.49)), z=0.0, step=0.5, grime=1.0, foot=top)
    for a, b in r.clear(side, 0.0, top):
        k.tint(k.clay, SOOT * 0.7, 0.0)
        k.clay.face([f.at(x, y, 0.004) for x, y in ((a, -0.02), (b, -0.02), (b, top), (a, top))], f.z, [(0, 0)] * 4)
    for a, b, c, d in w.gaps:
        if 0.1 < c < top:
            k.tint(k.clay, SOOT * 0.7, 0.0)
            k.clay.face([f.at(x, y, 0.004) for x, y in ((a, -0.02), (b, -0.02), (b, c), (a, c))], f.z, [(0, 0)] * 4)
    cuts = [0.0]
    edges = sorted({e for a, b, *_ in w.gaps for e in (a, b)} | {w.long})
    for e in edges:
        while e - cuts[-1] > 0.34:
            cuts.append(cuts[-1] + q.uniform(0.17, 0.30))
        if e - cuts[-1] < 0.08 and len(cuts) > 1 and cuts[-1] not in edges:
            cuts.pop()
        cuts.append(e)
    for a, b in zip(cuts, cuts[1:]):
        here = [g for g in w.gaps if g[0] - 0.01 < (a + b) / 2 < g[1] + 0.01]
        y1 = top
        if here:
            if here[0][2] < 0.1:
                continue
            y1 = here[0][2] - 0.035
        z = 0.022 + q.uniform(0, 0.005)
        g, e = 0.002, 0.007
        tone = WAINSCOT * q.uniform(0.80, 1.15)
        k.tint(k.oak, W(tone), 0.08)
        worn = lambda y: 0.78 + 0.27 * min(1, y / 0.5) - 0.06 * max(0, y - 0.9)
        ys = [0.10, 0.45, 0.80, y1] if y1 > 0.9 else [0.10, 0.36, y1]
        for c, d in zip(ys, ys[1:]):
            for x0, x1, z0, z1, way in ((a + g, a + g + e, z - 0.006, z, (-0.7, 0, 1)), (a + g + e, b - g - e, z, z, (0, 0, 1)), (b - g - e, b - g, z, z - 0.006, (0.7, 0, 1))):
                k.oak.face([f.at(x0, c, z0), f.at(x1, c, z1), f.at(x1, d, z1), f.at(x0, d, z0)], f.way(*way), [(x0, -c), (x1, -c), (x1, -d), (x0, -d)], tones=[worn(c), worn(c), worn(d), worn(d)])
        # A peg or two in each, and now and then one is gone.
        for y in (0.22, y1 - 0.09):
            if q.random() < 0.75:
                k.tint(k.oak, W(tone * 0.45), 0.1)
                x = (a + b) / 2 + q.uniform(-0.02, 0.02)
                k.oak.face([f.at(x + 0.008 * cos(t), y + 0.008 * sin(t), z + 0.0012) for t in np.linspace(0, 2 * pi, 7)[:-1]], f.z, [(0, 0)] * 6)
    for a, b in r.clear(side, top - 0.02, top + 0.08):
        slab(k, f, (a, b), (top - 0.012, top + 0.050), (0.0, 0.050), W(WAINSCOT * 0.85), chip=0.010, grain=0)
        slab(k, f, (a, b), (top + 0.050, top + 0.064), (0.0, 0.066), W(WAINSCOT * 0.75), chip=0.003, grain=0)
    for a, b in r.clear(side, 0.0, 0.12):
        slab(k, f, (a, b), (-0.03, 0.115), (0.0, 0.040), W(WAINSCOT * 0.60), chip=0.009, grain=0)
    k.batten(f, (0, r.high - 0.245), (w.long, r.high - 0.245), 0.15, W(BEAM * 1.05), thick=0.07, cut=1.4)
    # A line that the painter drew over the boards with a full brush and a loose hand, and then a thin one.
    y0 = top + 0.14
    lime = vec(0.70, 0.625, 0.49)
    for a, b in r.clear(side, y0 - 0.03, y0 + 0.08):
        n = max(1, round((b - a) / 0.13))
        wob = lambda x: 0.005 * sin(3.1 * x) + 0.003 * sin(9 * x + 1)
        for c, d, paint, dry in ((0.0, 0.034, vec(0.25, 0.085, 0.042), 0.30), (0.052, 0.059, vec(0.15, 0.095, 0.055), 0.45)):
            left = [min(1.0, max(0.0, 1.55 * abs(float(noise([((w.long * 7 + a + (b - a) * j / n) * 1.1, c * 90, len(side) * 3.0)], 31)[0])) ** 0.5 + 0.55 - dry)) for j in range(n + 1)]
            for j in range(n):
                x0, x1 = (a + (b - a) * (j + e) / n for e in (0, 1))
                full = (left[j] + left[j + 1]) / 2
                if full < 0.22:
                    continue
                k.tint(k.clay, lime * (1 - full) * 0.95 + paint * full, 0.03)
                thin = [0.5 + 0.5 * min(1, left[j + e] * 1.3) for e in (0, 1)]
                k.clay.face([f.at(x0, y0 + c + wob(x0), 0.0015), f.at(x1, y0 + c + wob(x1), 0.0015), f.at(x1, y0 + c + (d - c) * thin[1] + wob(x1) * 1.5, 0.0015), f.at(x0, y0 + c + (d - c) * thin[0] + wob(x0) * 1.5, 0.0015)], f.z, [(x0, c), (x1, c), (x1, d), (x0, d)])


# Where she goes from day to day: from the door to the table, to the chest, and round the bed.
PATHS = (((13.1, 21.3), (12.7, 23.6), (12.9, 25.6), (12.0, 26.8)), ((12.7, 23.6), (13.9, 23.4)), ((12.7, 23.0), (11.7, 24.6), (10.6, 24.9)), ((12.8, 22.0), (10.8, 22.0)), ((12.9, 25.6), (13.6, 26.2)))


def trodden(u, v):
    """How light the floor is: palest where one goes and where it is scoured, dark and greasy along the walls."""
    near = 9.0
    for path in PATHS:
        for (a, b), (c, d) in zip(path, path[1:]):
            s = min(1.0, max(0.0, ((u - a) * (c - a) + (v - b) * (d - b)) / ((c - a) ** 2 + (d - b) ** 2)))
            near = min(near, hypot(u - a - s * (c - a), v - b - s * (d - b)))
    wall = min(u - 9.1, 14.8 - u, v - 21.2, 27.55 - v)
    return 0.80 + 0.28 * max(0.0, 1 - near / 0.75) ** 0.7 + 0.10 * min(1.0, wall / 0.5)


def deck(r):
    """Floor boards as broad as the tree was. They are scoured with sand, and darkest where nobody gets at them."""
    k, q = r.k, r.k.r
    u0, u1, v0, v1 = r.spec.box
    m, a = k.deck, u0
    while a < u1 - 0.01:
        b = a + q.uniform(0.21, 0.36)
        b = u1 if u1 - b < 0.16 else b
        cuts = [v0]
        while cuts[-1] < v1 - 1.2:
            cuts.append(min(v1, cuts[-1] + q.uniform(1.9, 3.6)))
        cuts[-1] = v1
        for c, d in zip(cuts, cuts[1:]):
            tone = FLOOR * q.uniform(0.84, 1.14)
            k.tint(m, W(tone), 0.06)
            y, g, e = -q.uniform(0.0, 0.004), 0.0025, 0.006
            tilt = q.uniform(-0.0015, 0.0015)
            n = max(1, round((d - c) / 0.55))
            shift = q.uniform(0, 1, 2)
            for j in range(n):
                v2, v3 = (c + g + (d - c - 2 * g) * (j + s) / n for s in (0, 1))
                t2, t3 = trodden((a + b) / 2, v2), trodden((a + b) / 2, v3)
                for x0, x1, h0, h1, way in ((a + g, a + g + e, y - 0.006, y, (-0.6, 1, 0)), (a + g + e, b - g - e, y - tilt, y + tilt, (0, 1, 0)), (b - g - e, b - g, y, y - 0.006, (0.6, 1, 0))):
                    m.shift = shift
                    m.face([P(x0, h0, v2), P(x1, h1, v2), P(x1, h1, v3), P(x0, h0, v3)], HOUSE.way(*way), [(x0, -v2), (x1, -v2), (x1, -v3), (x0, -v3)], tones=[t2, t2, t3, t3])
            for v in (c + 0.06, d - 0.06):
                for u in (a + 0.05, b - 0.05):
                    k.tint(k.iron, IRON * 2.2, 0.2)
                    k.iron.face([P(u + 0.005 * cos(t), y + 0.0012, v + 0.005 * sin(t)) for t in np.linspace(0, 2 * pi, 5)[:-1]], UP, [(0, 0)] * 4)
        a = b
    r.under(u0, u1, v0, v1)


# ------------------------------------------------------------------------------------------------- the bed
BED = (9.13, 22.50)
LONG, BROAD, LIE = 2.20, 1.78, 0.70


def the_bed(r):
    k, q = r.k, r.k.r
    f = place(BED[0], 0, BED[1])
    wood = W(WALNUT * 1.15)
    # The stock: four posts, and rails with a moulding.
    for z in (0.045, BROAD - 0.045):
        slab(k, f, (0.0, 0.09), (0.0, 1.22), (z - 0.045, z + 0.045), wood, chip=0.010)
        turned(k, f.on(0.045, 1.22, z), [(0.040, 0.0), (0.050, 0.012), (0.030, 0.030), (0.044, 0.060), (0.030, 0.090), (0.0, 0.10)], wood * 0.95, 10)
        slab(k, f, (LONG - 0.09, LONG), (0.0, 0.84), (z - 0.045, z + 0.045), wood, chip=0.010)
        turned(k, f.on(LONG - 0.045, 0.84, z), [(0.040, 0.0), (0.052, 0.014), (0.030, 0.032), (0.046, 0.066), (0.030, 0.098), (0.0, 0.108)], wood * 0.95, 10)
        s = 0.012 if z < 1 else BROAD - 0.012
        slab(k, f, (0.09, LONG - 0.09), (0.20, 0.44), (min(s, s + (0.045 if z < 1 else -0.045)), max(s, s + (0.045 if z < 1 else -0.045))), wood * 0.95, chip=0.008, grain=0)
    # Its two ends are panelled, the head higher.
    panels(k, f.on(0.065, 0, 0.09, turn=90).on(0, 0, 0), (-(BROAD - 0.18), 0.0), (0.45, 1.20), 4, wood, folds=2)
    panels(k, f.on(LONG - 0.02, 0, 0.09, turn=90), (-(BROAD - 0.18), 0.0), (0.18, 0.82), 4, wood, folds=2)
    panels(k, f.on(LONG - 0.07, 0, 0.09, turn=-90), (0.0, BROAD - 0.18), (0.55, 0.82), 4, wood, fold=False)
    slab(k, f, (LONG - 0.085, LONG - 0.005), (0.815, 0.850), (0.07, BROAD - 0.07), wood * 1.1, chip=0.010, grain=2)
    slab(k, f, (0.0, 0.10), (1.195, 1.235), (0.07, BROAD - 0.07), wood * 1.1, chip=0.010, grain=2)
    k.solid(f, (0, LONG), (0, BROAD), (0, 0.85))

    # Straw below, feathers above. What lies over them is let fall on this.
    hump = lambda x, z: 0.012 * np.sin(3.1 * x + 0.6) * np.sin(4.3 * z + 1.0) + 0.014 * np.sin(6.3 * x) * np.sin(2.2 * z) - 0.040 * np.exp(-(((x - 1.0) / 0.55) ** 2 + ((z - 1.05) / 0.30) ** 2)) - 0.03 * np.exp(-((x - 0.0) / 0.25) ** 2)
    core = box((0.10, 0.10, 0.045), (LONG - 0.10, LIE, BROAD - 0.045), 0.085)

    def feathers(p):
        far, way = core(p)
        return far - hump(p[:, 0], p[:, 2]) * np.clip((p[:, 1] - LIE + 0.2) / 0.15, 0, 1), way

    frame_ = [box((0.0, 0.0, -0.0), (LONG, 0.44, 0.06), 0.012), box((0.0, 0.0, BROAD - 0.06), (LONG, 0.44, BROAD), 0.012), box((LONG - 0.095, 0.0, 0.0), (LONG, 0.85, 0.09), 0.01), box((LONG - 0.095, 0.0, BROAD - 0.09), (LONG, 0.85, BROAD), 0.01)]
    # The under sheet, drawn tight over the feathers and tucked in.
    n, m = 20, 18
    p = np.zeros((n, m, 3))
    for i, s in enumerate(np.linspace(0.10, 2.105, n)):
        for j, t in enumerate(np.linspace(-1, 1, m)):
            a = np.clip(abs(t) * 1.12, 0, 1.12)
            z = BROAD / 2 + np.sign(t) * (BROAD / 2 - 0.035) * min(1.0, a) ** 0.92
            drop = 0.115 * max(0, abs(t) - 0.80) / 0.20
            e = (max(0, abs(t) - 0.72) / 0.28) ** 2.4
            y = LIE + float(hump(s, z)) - 0.085 * e - drop * e * 1.6
            p[i, j] = (s, y + 0.007 * float(noise([(s * 9, 0.3, z * 7)], 5)[0]) + 0.005 * sin(31 * s + 14 * z + 2 * sin(7 * z)), z)
    k.tint(k.linen, PALE * 1.02, 0.02)
    lay(k.linen, f, p, lambda i, j: (j * 0.11, i * 0.105), -1, tones=grooves(p, -1, 1, 16.0))

    # The coverlet with its blanket: she got up on the side of the table, and threw it back.
    n, m = 37, 53
    du, dz = 1.66 / (n - 1), 2.62 / (m - 1)
    x, z = np.meshgrid(0.44 + du * np.arange(n), BROAD / 2 + dz * (np.arange(m) - (m - 1) / 2), indexing="ij")
    p = np.stack([x, np.full_like(x, LIE + 0.07), z], 2)
    thick = np.full(x.shape, 0.014)
    # The corner is folded over along a line.
    o, d = vec(0.44, 0, 0.98), unit(vec(0.62, 0, 0.78))
    across = vec(-d[2], 0, d[0])
    far = (p - o) @ across
    turned_ = far > 0
    p[turned_] -= 2 * (far[turned_])[:, None] * across
    p[turned_, 1] += 0.07
    thick[turned_] = 0.040
    # It is tucked in at the foot, and by the wall.
    held = [(n - 1) * m + j for j in range(m) if abs(z[-1, j] - BROAD / 2) < 0.76]
    p[-1, [e - (n - 1) * m for e in held], 1] = LIE - 0.02
    q_ = settle("coverlet", p, weave(np.arange(n * m).reshape(n, m), du, dz, 0.035, 0.12), [feathers, *frame_, half((0, 0.012, 0), (0, 1, 0)), half((LONG - 0.10, 0, 0), (-1, 0, 0))], held=held, thick=thick.ravel(), steps=170, rounds=10, rub=0.45)
    # Nobody has pushed the one layer through the other.
    fine = lambda g: np.array([[g[i, j] * (1 - a) * (1 - b) + g[i + 1, j] * a * (1 - b) + g[i, j + 1] * (1 - a) * b + g[i + 1, j + 1] * a * b for a in (0, 0.5) for b in (0, 0.5)] for i in range(n - 1) for j in range(m - 1) if not turned_[i:i + 2, j:j + 2].any()]).reshape(-1, 3)
    below, its = fine(q_), fine(-ways_of(q_))
    its /= np.linalg.norm(its, axis=1, keepdims=True)
    for turn in range(3):
        for i, j in zip(*np.nonzero(turned_)):
            d = np.linalg.norm(below - q_[i, j], axis=1)
            near_ = np.argsort(d)[:10]
            if d[near_[0]] < 0.07:
                way = unit(its[near_].mean(0))
                over = ((below[near_] - q_[i, j]) @ way).max() + 0.023
                if over > 0:
                    q_[i, j] += way * over
    uv = lambda i, j: (j * dz, i * du)
    some = lambda i, j: turned_[i:i + 2, j:j + 2].mean()
    band = 6
    shade = np.minimum(grooves(q_, -1, much=7.0), grooves(q_, -1, much=7.0, axis=1))
    k.tint(k.cover, vec(1.25, 1.2, 1.15), 0.0)
    lay(k.cover, f, q_, uv, -1, 0.004, tones=shade, only=lambda i, j: some(i, j) < 1 and (i >= band or some(i, j) > 0))
    # The upper sheet lies between it and whoever sleeps there, and is turned down over its edge: so that is what one sees of the other side.
    k.tint(k.linen, PALE * 1.08, 0.0)
    lay(k.linen, f, q_, uv, -1, 0.007, tones=shade, only=lambda i, j: some(i, j) == 0 and i < band)
    lay(k.linen, f, q_, uv, 1, 0.004, tones=grooves(q_, 1, much=9.0), only=lambda i, j: some(i, j) > 0 or i < 2 or j > m - 4)
    roll_ = lambda a, b: k.pole(f.at(*(q_[a, b - 1] - ways_of(q_)[a, b - 1] * 0.001)), f.at(*(q_[a, b] - ways_of(q_)[a, b] * 0.001)), 0.008, PALE * 1.05, k.linen, 5, 1.0, ends=False, spread=0.0)
    for j in range(1, m):
        if not turned_[0, j]:
            roll_(0, j)
    above = relief(q_)

    # A sheepskin over the foot, for the draught from the window.
    n, m = 17, 20
    a, b = np.meshgrid(np.linspace(-0.32, 0.32, n), np.linspace(-0.50, 0.50, m), indexing="ij")
    p = np.stack([1.72 + a * 0.97 + b * 0.24, np.full_like(a, LIE + 0.12), 0.52 - a * 0.24 + b * 0.97], 2)
    # Legs and neck: a skin is not a square.
    ragged = 1 - 0.16 * np.abs(np.sin(np.arctan2(b, a) * 2)) ** 0.7 + 0.05 * np.sin(np.arctan2(b, a) * 9)
    c = p.mean((0, 1))
    p = c + (p - c) * np.stack([ragged, np.ones_like(a), ragged], 2)
    groups = weave(np.arange(n * m).reshape(n, m), 1.0, 1.0, 0.35, 0.4)
    flat_ = p.reshape(-1, 3)
    groups = [(i, j, np.linalg.norm(flat_[i] - flat_[j], axis=1), s) for i, j, _, s in groups]
    skin = settle("skin", p, groups, [feathers, *frame_, above], thick=0.012, steps=120, rounds=9)
    rim = np.minimum(np.minimum(np.arange(n), np.arange(n)[::-1])[:, None], np.minimum(np.arange(m), np.arange(m)[::-1])[None])
    lump = (0.030 * np.minimum(1, rim / 2.0) ** 0.6 + 0.007 * np.random.default_rng(5).normal(size=(n, m)) * np.minimum(1, rim))[..., None]
    k.tint(k.fleece, vec(0.92, 0.88, 0.82), 0.0)
    lay(k.fleece, f, skin - ways_of(skin) * lump, lambda i, j: (i * 0.04, j * 0.053), -1)
    k.tint(k.hide, vec(0.42, 0.33, 0.22), 0.0)
    lay(k.hide, f, skin, lambda i, j: (i * 0.04, j * 0.053), 1, 0.001, only=lambda i, j: rim[i, j] < 2 or rim[i + 1, j + 1] < 2)

    # A bolster as long as the bed is broad, and two pillows. One has still the head in it.
    top = half((0, LIE + 0.0, 0), (0, 1, 0))
    board = half((0.085, 0, 0), (1, 0, 0))
    lay_ = lambda pitch, yaw=0.0: np.array([[cos(pitch) * cos(yaw), sin(pitch), cos(pitch) * sin(yaw)], [-sin(pitch) * cos(yaw), cos(pitch), -sin(pitch) * sin(yaw)], [-sin(yaw), 0, cos(yaw)]])
    bolster = cushion_of("bolster", 0.34, 1.60, 0.046, [feathers, board], (0.27, LIE + 0.12, BROAD / 2), lay_(0.0), n=8, seed=3)
    k.tint(k.linen, PALE * 0.95, 0.0)
    bag(k, k.linen, f, bolster)
    roll = rod((0.235, LIE + 0.065, 0.1), (0.235, LIE + 0.065, BROAD - 0.1), 0.095)
    for j, (z, yaw, full, pitch, s) in enumerate(((0.50, 0.10, 0.033, -0.62, 1), (1.24, -0.16, 0.030, -0.42, 1))):
        them = cushion_of("pillow", 0.48, 0.66, full, [feathers, board, roll, above], (0.34 + 0.04 * j, LIE + 0.27, z), lay_(pitch, yaw), n=13, seed=11 + j, steps=190)
        if j:
            # Where the head lay.
            a, b = np.meshgrid(np.linspace(-1, 1, them[0].shape[0]), np.linspace(-1, 1, them[0].shape[1]), indexing="ij")
            them[0][:] -= ways_of(them[0]) * np.sign((ways_of(them[0]) * (them[0] - them[1])).sum()) * (0.062 * np.exp(-((a + 0.05) / 0.42) ** 2 - ((b - 0.12) / 0.36) ** 2))[..., None]
        k.tint(k.linen, PALE * (1.12 if j == 0 else 1.05), 0.0)
        bag(k, k.linen, f, them)

    # The tester: a frame on cords under the joists, with a cloth in it that has sunk.
    hang, lo = 2.095, 0.03
    x0, x1, z0, z1 = 0.0, LONG + 0.02, -0.02, BROAD + 0.02
    for a, b in (((x0, z0), (x1, z0)), ((x1, z0), (x1, z1)), ((x1, z1), (x0, z1)), ((x0, z1), (x0, z0))):
        k.beam(f.at(a[0], hang, a[1]), f.at(b[0], hang, b[1]), 0.045, 0.045, wood, chip=0.004)
    n, m = 11, 10
    p = np.zeros((n, m, 3))
    for i, s in enumerate(np.linspace(0, 1, n)):
        for j, t in enumerate(np.linspace(0, 1, m)):
            p[i, j] = (x0 + (x1 - x0) * s, hang + 0.02 - 0.085 * (sin(pi * s) * sin(pi * t)) ** 0.8 - 0.012 * sin(9 * s + 2) * sin(pi * t) * sin(pi * s), z0 + (z1 - z0) * t)
    k.tint(k.brocade, vec(1.5, 1.45, 1.4), 0.0)
    lay(k.brocade, f, p, lambda i, j: (j * 0.2, i * 0.22), 1)
    k.tint(k.wool, BROWN, 0.0)
    lay(k.wool, f, p, lambda i, j: (j * 0.2, i * 0.22), -1, 0.006)
    joists = [r.v0 + (r.v1 - r.v0) * (j + 0.5) / 9 - BED[1] for j in range(9)]
    for x, z in ((0.12, z0), (x1 - 0.10, z0), (0.12, z1), (x1 - 0.10, z1)):
        near_ = min(joists, key=lambda v: abs(v - z))
        a, b = f.at(x, hang + 0.015, z), f.at(x + 0.03, r.high - 0.17, near_ - 0.06 * np.sign(near_ - z))
        k.pole(a, b, 0.0055, HEMP * 0.7, k.rope_batch, 5, 1.0, ends=False)
        for s in (-0.012, 0.0, 0.012):
            c = f.at(x + s, hang, z)
            for e in range(5):
                u, v = (2 * pi * (e + w) / 5 for w in (0, 1))
                k.pole(c + f.way(0, 0.031 * cos(u), 0.031 * sin(u)), c + f.way(0, 0.031 * cos(v), 0.031 * sin(v)), 0.005, HEMP * 0.7, k.rope_batch, 4, 1.0, ends=False)
    # A short curtain round its edge, with a fringe.
    wool = TAWNY
    for g, long in ((f.on(x0, 0, z1 + 0.046), x1 - x0 + 0.045), (f.on(x1 + 0.046, 0, z1 + 0.045, turn=90), z1 - z0 + 0.09), (f.on(x1 + 0.045, 0, z0 - 0.046, turn=180), x1 - x0 + 0.045)):
        p = drapes(k.wool, g, (0.0, long), hang + 0.027, hang - 0.20, max(3, round(long / 0.17)), wool * 1.06, k, seed=int(long * 100), amp=0.012, rows=2, per=5, tol=0)
        for i in range(len(p) - 1):
            # The fringe is knotted in bunches, two colours by turns.
            a, b = p[i, -1], p[i + 1, -1]
            k.tint(k.wool, (vec(0.40, 0.27, 0.13), RUSSET * 1.1)[i % 2], 0.1)
            long_ = k.r.uniform(0.034, 0.042)
            for s in (1, -1):
                k.wool.face([g.at(a[0], a[1] + 0.006, a[2] + 0.004 * s), g.at(b[0], b[1] + 0.006, b[2] + 0.004 * s), g.at(b[0] * 0.75 + a[0] * 0.25, b[1] - long_, b[2] + 0.004 * s), g.at(a[0] * 0.75 + b[0] * 0.25, a[1] - long_, a[2] + 0.004 * s)], g.z * s, [(0, 0), (0.04, 0), (0.03, 0.04), (0.01, 0.04)])
    # The cloth behind the head.
    back = f.on(0.030, 0, BROAD - 0.02, turn=90)
    n, m = 20, 7
    p = np.zeros((n, m, 3))
    for i, s in enumerate(np.linspace(0, 1, n)):
        for j, t in enumerate(np.linspace(0, 1, m)):
            p[i, j] = ((BROAD - 0.04) * s, hang - 0.01 - 1.0 * t, 0.012 + 0.010 * sin(17 * s + 1.2 * t) * (0.4 + 0.6 * t) + 0.006 * sin(31 * s + 2))
    k.tint(k.brocade, vec(1.55, 1.5, 1.4), 0.0)
    lay(k.brocade, back, p, lambda i, j: (i * 1.74 / 19, j / 6.0), -1)
    # The curtains. Towards the door it is half drawn, by the table it is pushed back, and the third is tied up in a bag.
    for z in (z0, z1):
        k.pole(f.at(x0 + 0.05, hang - 0.045, z), f.at(x1 - 0.03, hang - 0.045, z), 0.007, IRON, k.iron, 6, 1.0)
    k.pole(f.at(x1, hang - 0.045, z0 + 0.03), f.at(x1, hang - 0.045, z1 - 0.03), 0.007, IRON, k.iron, 6, 1.0)
    low = 0.13
    for g, span, folds, seed in ((f.on(0, 0, z0), (0.06, 0.66), 8, 1), (f.on(0, 0, z1), (0.06, 0.42), 6, 2)):
        drapes(k.wool, g, span, hang - 0.065, low, folds, wool, k, seed=seed, amp=0.050, rows=6, per=6, flare=0.10)
        for j in range(folds + 1):
            a = g.at(span[0] + (span[1] - span[0]) * (j + 0.2) / (folds + 0.4), hang - 0.045, 0)
            ring_of(k, a - g.y * 0.006, g.y, g.z, 0.017, 0.0024, IRON * 1.5, k.iron, 6, 3)
    sack_curtain(k, f.on(x1 - 0.03, 0, z0 + 0.03), hang - 0.05, wool)


def sack_curtain(k, f, top, colour):
    """The curtain at the corner. By day it is gathered in the hand, folded up into itself and tied, and hangs there like a pear in a stocking."""
    def tube(long, size, folds, n, rows, start, seed, deep):
        p, shade = np.zeros((n, rows, 3)), np.ones((n, rows))
        for j, t in enumerate(np.linspace(0, 1, rows)):
            rad = np.interp(t, *zip(*size))
            for i in range(n):
                a = 2 * pi * i / n
                b = a + 0.5 * t + seed
                v = sin(folds * b + 1.1 * sin(2 * b) + 0.9 * sin(3 * t))
                fold = deep * (np.sign(v) * abs(v) ** 0.7 + 0.45 * sin((folds * 2 - 3) * b + 4 * t))
                shade[i, j] = np.clip(0.84 + 1.0 * fold, 0.42, 1.14)
                p[i, j] = (rad * (1 + fold) * cos(a) + 0.014 * sin(2.4 * (start + long * t)), top - start - long * t - 0.016 * sin(2 * a + seed) * (1 if 0 < t < 1 else 0), rad * (1 + fold) * sin(a) + 0.010 * sin(3 * (start + long * t)))
        k.tint(k.wool, colour * 1.04, 0.0)
        lay(k.wool, f, p, lambda i, j: (i * 0.03, start + long * j / (rows - 1)), outward(p), wrap=True, tones=shade)

    tube(0.47, [(0.0, 0.088), (0.10, 0.070), (0.45, 0.052), (0.85, 0.040), (1.0, 0.036)], 6, 36, 6, 0.0, 0.3, 0.30)
    # Over the cord it bulges out, and goes round under itself.
    tube(0.40, [(0.0, 0.030), (0.05, 0.062), (0.16, 0.088), (0.40, 0.118), (0.64, 0.132), (0.82, 0.118), (0.93, 0.080), (1.0, 0.0)], 6, 36, 10, 0.43, 1.7, 0.24)
    for y in (0.425, 0.437):
        ring_of(k, f.at(0.012, top - y, 0.008), f.x, f.z, 0.043, 0.0055, vec(0.40, 0.27, 0.13), k.rope_batch, 12, 5)
    a, b = f.at(0.05, top - 0.43, 0.03), f.at(0.085, top - 0.56, 0.055)
    k.pole(a, b, 0.004, vec(0.40, 0.27, 0.13), k.rope_batch, 4, 1.0, ends=False)
    tassel(k, b, -UP, vec(0.40, 0.27, 0.13), 0.07)
    for j in range(7):
        ring_of(k, f.at(-0.02 - 0.030 * j, top + 0.005, 0.0), f.y, f.z, 0.016, 0.0022, IRON * 1.5, k.iron, 6, 3)


# ------------------------------------------------------------------------------------------------- small things
def ring_of(k, c, x, y, r, thick, colour, m, n=10, sides=4):
    for e in range(n):
        a, b = 2 * pi * e / n, 2 * pi * (e + 1) / n
        k.pole(c + x * r * cos(a) + y * r * sin(a), c + x * r * cos(b) + y * r * sin(b), thick, colour, m, sides, 1.0, ends=False, spread=0.02)


def handle(k, f, r, low, high, out, thick, colour, m):
    """The ear of a jug."""
    old = None
    for j in range(7):
        a = -pi / 2 + pi * j / 6
        p = f.at(r + out * cos(a) * 1.0, (low + high) / 2 + (high - low) / 2 * sin(a), 0)
        if old is not None:
            k.pole(old, p, thick, colour, m, 5, 1.0, ends=False, spread=0.02)
        old = p


def jug_of(k, f, size=1.0, colour=SALT, m=None, n=14):
    """A bellied jug of stoneware with a crimped foot."""
    m = m or k.glaze
    k.tint(m, colour, 0.06)
    s = size
    k.lathe(m, f, [(a * s, b * s) for a, b in ((0.0, 0.0), (0.052, 0.0), (0.056, 0.010), (0.046, 0.022), (0.066, 0.060), (0.082, 0.105), (0.078, 0.150), (0.056, 0.190), (0.041, 0.215), (0.039, 0.255), (0.044, 0.262), (0.038, 0.262), (0.034, 0.225), (0.0, 0.18))], n)
    handle(k, f, 0.040 * s, 0.135 * s, 0.245 * s, 0.050 * s, 0.0085 * s, colour * 0.9, m)


def beaker(k, f, s=1.0, colour=LEAD, m=None, full=None):
    m = m or k.pewter
    k.tint(m, colour, 0.05)
    k.lathe(m, f, [(a * s, b * s) for a, b in ((0.0, 0.0), (0.036, 0.0), (0.037, 0.006), (0.031, 0.012), (0.034, 0.05), (0.041, 0.102), (0.0375, 0.102), (0.031, 0.04), (0.0, 0.035))], 12)
    if full is not None:
        k.tint(k.wax, full, 0.0)
        k.lathe(k.wax, f, [(0.036 * s, 0.072 * s), (0.0, 0.072 * s)], 12)


def plate(k, f, r, colour=LEAD, m=None, n=20):
    m = m or k.pewter
    k.tint(m, colour, 0.05)
    k.lathe(m, f, [(0.0, 0.0), (r * 0.60, 0.0), (r * 0.68, 0.010), (r, 0.018), (r * 0.985, 0.023), (r * 0.67, 0.014), (r * 0.58, 0.005), (0.0, 0.004)], n)


def stick(zone, f, strong, high=0.15, lit=True, s=1.0, burnt=0.0):
    """A candlestick of latten with its candle."""
    k = zone.always
    k.tint(k.brass, LATTEN, 0.06)
    k.lathe(k.brass, f, [(a * s, b * s) for a, b in ((0.0, 0.0), (0.062, 0.0), (0.064, 0.008), (0.050, 0.016), (0.022, 0.026), (0.012, 0.042), (0.019, 0.056), (0.011, 0.070), (0.016, 0.092), (0.010, 0.108), (0.014, 0.122), (0.037, 0.130), (0.038, 0.136), (0.016, 0.138), (0.016, 0.152), (0.0, 0.152))], 13)
    y = 0.150 * s
    tone = vec(0.80, 0.70, 0.48)
    k.tint(k.wax, tone, 0.03)
    k.lathe(k.wax, f.on(0, y, 0), [(0.0125, 0.0), (0.0115, high * 0.6), (0.0118, high - 0.004), (0.0095, high), (0.0, high - 0.006)], 9)
    for j in range(3):
        a = k.r.uniform(0, 2 * pi)
        d = k.r.uniform(0.03, 0.08)
        k.pole(f.at(0.0105 * cos(a), y + high - 0.004, 0.0105 * sin(a)), f.at(0.0120 * cos(a), y + high - d, 0.0120 * sin(a)), 0.0026, tone, k.wax, 4, 1.5, spread=0.02)
    k.pole(f.at(0, y + high - 0.006, 0), f.at(0.002, y + high + 0.010, 0), 0.0016, vec(0.3, 0.3, 0.3), k.iron, 4, 1.0)
    if lit:
        flame(zone.evening, f.on(0, y + high + 0.004, 0), strong)


def tripod(k, f, high, r=0.155, colour=WALNUT):
    """A stool on three legs."""
    wood = W(colour * 1.25)
    turned(k, f, [(0.0, high - 0.040), (r * 0.94, high - 0.040), (r, high - 0.022), (r * 0.985, high - 0.004), (r * 0.95, high)], wood, 16)
    k.tint(k.oak, wood, 0.06)
    edge = [(0.95 * r * cos(a), 0.95 * r * sin(a)) for a in np.linspace(0, 2 * pi, 17)[:-1]]
    k.oak.face([f.at(x, high, z) for x, z in edge], f.y, edge)
    for j in range(3):
        a = 2 * pi * j / 3 + 0.5
        k.pole(f.at(r * 1.10 * cos(a), 0, r * 1.10 * sin(a)), f.at(r * 0.60 * cos(a), high - 0.03, r * 0.60 * sin(a)), 0.016, W(colour), n=7, thin=1.15, ends=False)
    k.drum(f, r, (0, high))


def hamper(k, f, x, z, high, colour=vec(1, 1, 1), lid=True):
    """A travelling basket with a lid and two withy handles."""
    m = k.wicker
    for (a, b, turn, long) in ((0, z / 2, 0, x), (x / 2, 0, 90, z), (0, -z / 2, 180, x), (-x / 2, 0, -90, z)):
        g = f.on(a, 0, b, turn=turn)
        k.tint(m, colour, 0.05)
        n = 5
        for j in range(n):
            x0, x1 = (-long / 2 + long * (j + e) / n for e in (0, 1))
            for y0, y1 in ((0.0, high * 0.5), (high * 0.5, high)):
                bulge = lambda u, y: 0.014 * (1 - (2 * u / long) ** 2) * sin(pi * y / high)
                m.face([g.at(x0, y0, bulge(x0, y0)), g.at(x1, y0, bulge(x1, y0)), g.at(x1, y1, bulge(x1, y1)), g.at(x0, y1, bulge(x0, y1))], g.z, [(x0, -y0), (x1, -y0), (x1, -y1), (x0, -y1)])
        for y, t in ((high + 0.006, 0.014), (0.014, 0.014)):
            k.pole(g.at(-long / 2 - 0.006, y, 0.006), g.at(long / 2 + 0.006, y, 0.006), t, colour * vec(0.9, 0.85, 0.8), m, 6, 1.0)
    if lid:
        k.tint(m, colour * 1.06, 0.03)
        y = high + 0.018
        n = 4
        for i in range(n):
            for j in range(n):
                q = [(x * ((i + a) / n - 0.5) * 1.02, z * ((j + b) / n - 0.5) * 1.02) for a, b in ((0, 0), (1, 0), (1, 1), (0, 1))]
                up = lambda u, v: y + 0.028 * (1 - (2 * u / x) ** 2) * (1 - (2 * v / z) ** 2)
                m.face([f.at(u, up(u, v), v) for u, v in q], f.y, [(u, v) for u, v in q])
        for s in (-1, 1):
            k.pole(f.at(-x / 2 * 1.02, y, s * z / 2 * 1.02), f.at(x / 2 * 1.02, y, s * z / 2 * 1.02), 0.013, colour, m, 6, 1.0)
            k.pole(f.at(s * x / 2 * 1.02, y, -z / 2 * 1.02), f.at(s * x / 2 * 1.02, y, z / 2 * 1.02), 0.013, colour, m, 6, 1.0)
    k.solid(f, (-x / 2, x / 2), (-z / 2, z / 2), (0, high))


def round_basket(k, f, r, high, colour=vec(1, 1, 1), ear=False):
    m = k.wicker
    k.tint(m, colour, 0.06)
    k.lathe(m, f, [(0.0, 0.004), (r * 0.74, 0.0), (r * 0.92, high * 0.4), (r, high * 0.92)], 16)
    k.lathe(m, f, [(r * 0.94, high * 0.92), (r * 0.86, high * 0.4), (r * 0.68, 0.014), (0.0, 0.014)], 16)
    ring_of(k, f.at(0, high * 0.96, 0), f.x, f.z, r * 0.985, 0.013, colour * vec(0.95, 0.9, 0.85), m, 16, 5)
    if ear:
        old = None
        for j in range(11):
            a = pi * j / 10
            p = f.at(r * 0.97 * cos(a), high * 0.95 + r * 1.15 * sin(a), 0)
            if old is not None:
                k.pole(old, p, 0.010, colour, m, 6, 1.0, ends=False)
            old = p


def boot(k, f, s=1.0, colour=vec(0.075, 0.045, 0.026), fall=0.0, seed=0, high=0.46):
    """A river boot of greased leather, sunk in folds round the ankle. The toe is along Z."""
    r = np.random.default_rng(40 + seed)
    n = 10
    # The foot, from the toe to the heel, and then up the leg.
    path = [(0.0, 0.030, 0.155, 0.010, 0.010), (0.0, 0.034, 0.150, 0.030, 0.026), (0.0, 0.040, 0.115, 0.043, 0.036), (0.0, 0.046, 0.065, 0.047, 0.046), (0.0, 0.062, 0.015, 0.045, 0.064), (0.0, 0.090, -0.030, 0.045, 0.078)]
    rows = []
    for x, y, z, a, b in path:
        rows.append([(x + a * cos(t), max(0.012, y + b * sin(t)), z) for t in np.linspace(0, 2 * pi, n + 1)[:-1]])
    lean = 0.0
    for j, y in enumerate(np.linspace(0.13, high, 8)):
        squash = 0.006 * sin(j * 2.3 + seed) + 0.005 * r.normal()
        wide = 0.050 + 0.022 * min(1, (y - 0.1) / 0.25) + squash
        lean += r.uniform(-0.006, 0.010)
        tilt = 0.35 if j == 0 else 0.15 if j == 1 else 0.0
        rows.append([(lean + wide * cos(t), y + tilt * -0.06 * sin(t) + 0.008 * sin(t + j), -0.040 + lean * 0.5 + (wide * 1.12) * sin(t)) for t in np.linspace(0, 2 * pi, n + 1)[:-1]])
    p = np.array(rows).transpose(1, 0, 2) * s
    g = f.on(0, 0, 0)
    if fall:
        g = f.on(0, 0.055 * s, 0, roll=fall)
    k.tint(k.hide, colour, 0.05)
    side = outward(p)
    lay(k.hide, g, p, lambda i, j: (i * 0.03, j * 0.05), side, wrap=True)
    k.tint(k.hide, colour * 0.45, 0.05)
    lay(k.hide, g, p[:, -4:], lambda i, j: (i * 0.03, j * 0.05), -side, 0.004, wrap=True)
    # The sole.
    k.tint(k.hide, colour * 0.6, 0.05)
    sole = [(0.0, 0.165), (0.032, 0.145), (0.048, 0.10), (0.046, 0.04), (0.038, -0.02), (0.040, -0.075), (0.0, -0.095), (-0.040, -0.075), (-0.038, -0.02), (-0.046, 0.04), (-0.048, 0.10), (-0.032, 0.145)]
    for (a, b), (c, d) in zip(sole, sole[1:] + sole[:1]):
        k.hide.face([g.at(a * s, 0, b * s), g.at(c * s, 0, d * s), g.at(c * s, 0.020 * s, d * s), g.at(a * s, 0.020 * s, b * s)], g.way((a + c), 0, (b + d) - 0.05), [(0, 0), (0.05, 0), (0.05, 0.02), (0, 0.02)])


def shutter(k, f, wide, high, colour):
    """A leaf of boards on two battens with a strap, hung inside the window. X goes away from its hinge and Z to the side that looks out when it is shut."""
    n = 3
    for j in range(n):
        slab(k, f, (wide * j / n + 0.002, wide * (j + 1) / n - 0.002), (0, high), (-0.011, 0.011), colour * k.r.uniform(0.88, 1.1), chip=0.004, grain=1)
    for y in (0.16, high - 0.16):
        slab(k, f, (0.02, wide - 0.02), (y - 0.045, y + 0.045), (0.011, 0.032), colour * 0.92, chip=0.006, grain=0)
        slab(k, f, (-0.01, wide * 0.8), (y - 0.014, y + 0.014), (-0.016, -0.011), IRON, m=k.iron, chip=0, grain=0)
        for x in (0.05, wide * 0.4, wide * 0.72):
            turned(k, f.on(x, y, -0.016, pitch=-90), [(0.008, 0.0), (0.005, 0.004), (0.0, 0.005)], IRON * 1.3, 6, k.iron)
        k.pole(f.at(-0.012, y - 0.03, -0.012), f.at(-0.012, y + 0.03, -0.012), 0.009, IRON, k.iron, 6, 1.0)
    ring_of(k, f.at(wide - 0.05, high * 0.48, -0.016), f.x, f.y, 0.022, 0.003, IRON * 1.2, k.iron, 8, 4)


# ------------------------------------------------------------------------------------------------- where she sits
TABLE = (10.52, 11.28, 26.02, 27.42)
TOP = 0.745


def by_the_window(r):
    k, q = r.k, r.k.r
    u0, u1, v0, v1 = TABLE
    f = place(u0, 0, v0)
    wide, long = u1 - u0, v1 - v0
    wood = W(WALNUT * 1.5)
    for j in range(3):
        a, b = wide * j / 3, wide * (j + 1) / 3
        slab(k, f, (a + 0.0015, b - 0.0015), (TOP - 0.038, TOP - q.uniform(0, 0.0015)), (-q.uniform(0.0, 0.012), long + q.uniform(0.0, 0.010)), wood * q.uniform(0.9, 1.12), chip=0.007, grain=2)
    # Turned legs, rails between them, and a foot-board that is hollow with heels.
    leg = [(0.030, 0.0), (0.036, 0.015), (0.030, 0.05), (0.026, 0.10)]
    for x in (0.085, wide - 0.085):
        for z in (0.11, long - 0.11):
            slab(k, f, (x - 0.032, x + 0.032), (0.0, 0.20), (z - 0.032, z + 0.032), wood * 0.72, chip=0.005)
            turned(k, f.on(x, 0.20, z), [(0.030, 0.0), (0.020, 0.018), (0.031, 0.045), (0.026, 0.16), (0.019, 0.27), (0.029, 0.30), (0.020, 0.325), (0.031, 0.345)], wood * 0.72, 10)
            slab(k, f, (x - 0.032, x + 0.032), (0.545, TOP - 0.038), (z - 0.032, z + 0.032), wood * 0.72, chip=0.005)
    for z in (0.11, long - 0.11):
        slab(k, f, (0.085, wide - 0.085), (TOP - 0.145, TOP - 0.038), (z - 0.014, z + 0.014), wood * 0.68, chip=0.004, grain=0)
        slab(k, f, (0.085, wide - 0.085), (0.09, 0.145), (z - 0.020, z + 0.020), wood * 0.66, chip=0.006, grain=0)
    for x in (0.085, wide - 0.085):
        slab(k, f, (x - 0.014, x + 0.014), (TOP - 0.145, TOP - 0.038), (0.11, long - 0.11), wood * 0.68, chip=0.004, grain=2)
    slab(k, f, (wide / 2 - 0.03, wide / 2 + 0.03), (0.095, 0.14), (0.11, long - 0.11), wood * 0.66, chip=0.007, grain=2)
    k.solid(f, (0, wide), (0, long), (0, TOP))

    # A cloth over the far end, where she eats.
    n, m = 15, 40
    du, dz = 0.46 / (n - 1), 1.30 / (m - 1)
    board_ = box((0, TOP - 0.06, -0.01), (wide, TOP, long + 0.01), 0.016)
    a, b = np.meshgrid(1.04 + du * (np.arange(n) - (n - 1) / 2), wide / 2 - 0.05 + dz * (np.arange(m) - (m - 1) / 2), indexing="ij")
    p = np.stack([b + 0.06 * (a - 1.02), TOP + 0.02 + 0.006 * np.sin(11 * b + 9 * a), 1.04 + (a - 1.04) * (1 - 0.05 * np.clip(np.abs(b - wide / 2) - wide / 2, 0, 0.1) * 10)], 2)
    cloth = settle("runner", p, weave(np.arange(n * m).reshape(n, m), du, dz, 0.03, 0.10), [board_], thick=0.0065, steps=130)
    k.tint(k.runner, vec(1.12, 1.08, 1.0), 0.0)
    uv = lambda i, j: (i / (n - 1), j / (m - 1))
    side = 1 if ways_of(cloth)[n // 2, m // 2][1] > 0 else -1
    lay(k.runner, f, cloth, uv, side, 0.001, skip=(2, 1), tones=grooves(cloth, side, 1, 9.0))
    lay(k.runner, f, cloth, uv, -side, 0.001, skip=(3, 3), only=lambda i, j: j < 9 or j > m - 10)

    # What is on it. Her supper: bread, the end of a cheese, an onion, a beaker of small ale.
    t = f.on(0, TOP, 0)
    cloth_y = 0.005
    g = t.on(0.40, cloth_y, 0.98, turn=24)
    slab(k, g, (-0.115, 0.115), (0.0, 0.016), (-0.085, 0.085), W(vec(0.42, 0.30, 0.18)), chip=0.004)
    loaf(k, g.on(-0.035, 0.016, 0.0))
    cheese(k, g.on(0.060, 0.016, -0.035, turn=40))
    knife(k, g.on(0.055, 0.018, 0.045, turn=70))
    for x, z in ((0.10, 1.10), (0.16, 1.16)):
        onion(k, t.on(x, cloth_y, z, turn=50 * x * 10), 0.030)
    beaker(k, t.on(0.24, cloth_y, 0.82), 1.0, LEAD, full=vec(0.20, 0.10, 0.03))
    jug_of(k, t.on(0.60, cloth_y, 1.19, turn=130), 1.0)
    for j in range(9):
        a, d = q.uniform(0, 2 * pi), q.uniform(0.11, 0.19)
        k.tint(k.crust, vec(1.3, 1.2, 1.1), 0.1)
        s = q.uniform(0.002, 0.005)
        k.lathe(k.crust, g.on(d * cos(a), 0.001, d * sin(a)), [(s, 0.0), (s * 0.8, s), (0, s * 1.3)], 5)

    # Her work: a shirt that she mends, her basket, and a pair of glasses on the linen.
    stick(r, t.on(0.59, 0.0, 0.64), 330_000, 0.135)
    stick(r, t.on(0.64, 0.0, 0.10), 250_000, 0.065)
    # The sheet that she turns sides to middle hangs over the edge to where her lap was.
    n, m, du = 17, 26, 0.0425
    a, b = np.meshgrid(du * (np.arange(n) - (n - 1) / 2), du * np.arange(m), indexing="ij")
    c_, s_ = cos(0.22), sin(0.22)
    a_ = a * 0.90
    p = np.stack([0.46 - b * c_ - a_ * s_, TOP + 0.030 + 0.020 * np.sin(2 * pi * (a / 0.21 + 0.25 * np.sin(4 * b))), 0.36 + a_ * c_ - b * s_], 2)
    held = [(n // 2 + e) * m + 2 for e in (-4, 0, 5)]
    round_board = box((-0.016, TOP - 0.08, -0.034), (wide + 0.016, TOP + 0.002, long + 0.02), 0.034)
    p.reshape(-1, 3)[held, 1] = TOP + 0.010
    sheet = settle("mending", p, weave(np.arange(n * m).reshape(n, m), du, du, 0.03, 0.12), held=held, bodies=[round_board, half((0, 0.20, 0), (0, 1, 0))], thick=0.006, steps=120, rub=0.6)
    k.tint(k.linen, PALE * 1.05, 0.0)
    uv = lambda i, j: (i * du, j * du)
    side = 1 if ways_of(sheet)[n // 2, 4][1] > 0 else -1
    lay(k.linen, f, sheet, uv, side, 0.004, tones=grooves(sheet, side, 2, 10.0), tol=0)
    lay(k.linen, f, sheet, uv, -side, 0.004, tol=0)
    for e in ([(0, j) for j in range(m)], [(n - 1, j) for j in range(m)], [(i, 0) for i in range(n)], [(i, m - 1) for i in range(n)]):
        hem(k.linen, f, sheet, e, 0.004, uv)
    round_basket(k, t.on(0.61, 0.0, 0.33), 0.10, 0.075, vec(1.1, 1.05, 0.95))
    for j, tone in enumerate((RUSSET * 1.4, PALE, WOAD * 1.3, TAWNY, PALE * 0.8, MADDER)):
        a = 2 * pi * j / 6 + 0.3
        skein(k, t.on(0.61 + 0.050 * cos(a), 0.052 + 0.010 * (j % 2), 0.33 + 0.050 * sin(a), turn=40 * j), tone)
    shears(k, t.on(0.50, 0.004, 0.14, turn=150))
    glasses(k, t.on(0.47, 0.003, 0.60, turn=-25))
    tallies(k, t.on(0.67, 0.0, 0.51, turn=80))

    # Her chair, with arms, and a cushion that has taken her form.
    chair(r, place(10.08, 0, 26.58, 82))


def loaf(k, f):
    """Half a round loaf with its cut side out, and a slice."""
    m = k.crust
    k.tint(m, vec(1.25, 1.2, 1.1), 0.0)
    n, r = 14, 0.082
    ring = [(r, 0.004), (r * 1.06, 0.022), (r * 0.96, 0.048), (r * 0.68, 0.068), (r * 0.3, 0.077), (0.0, 0.078)]
    way = np.linspace(pi * 0.5, pi * 1.5, n)
    for (a, y), (b, z) in zip(ring, ring[1:]):
        for s, t in zip(way, way[1:]):
            q = [f.at(a * cos(s), y, a * sin(s)), f.at(a * cos(t), y, a * sin(t)), f.at(b * cos(t), z, b * sin(t)), f.at(b * cos(s), z, b * sin(s))]
            nn = [f.way(cos(e) * 0.9, 0.3 + 12 * h, sin(e) * 0.9) for e, h in ((s, y), (t, y), (t, z), (s, z))]
            m.face(q, sum(nn), [(s * r, -a), (t * r, -a), (t * r, -b), (s * r, -b)], nn)
    k.tint(k.wax, vec(0.60, 0.46, 0.27), 0.0)
    for g, s in ((f.on(0, 0, 0), 1.0), (f.on(0.045, 0.010, 0.012, turn=14, roll=-80), 0.95)):
        edge = [(-r * s, 0.004), (r * s, 0.004), (r * 1.04 * s, 0.022), (r * 0.94 * s, 0.047), (r * 0.66 * s, 0.067), (0, 0.076), (-r * 0.66 * s, 0.067), (-r * 0.94 * s, 0.047), (-r * 1.04 * s, 0.022)]
        k.wax.face([g.at(0.001, y, z) for z, y in edge], g.x, [(z, y) for z, y in edge])
        if s < 1:
            k.wax.face([g.at(-0.011, y, z) for z, y in edge], -g.x, [(z, y) for z, y in edge])
            k.tint(m, vec(1.1, 1.05, 1.0), 0.0)
            for (a, b), (c, d) in zip(edge, edge[1:] + edge[:1]):
                m.face([g.at(0.001, b, a), g.at(0.001, d, c), g.at(-0.011, d, c), g.at(-0.011, b, a)], g.way(0, (b + d) / 2 - 0.03, (a + c) / 2), [(0, 0), (0.03, 0), (0.03, 0.012), (0, 0.012)])


def cheese(k, f):
    """A wedge with its rind."""
    a, h, r = 0.62, 0.045, 0.085
    k.tint(k.wax, vec(0.66, 0.47, 0.17), 0.0)
    for y, way in ((h, f.y),):
        k.wax.face([f.at(0, y, 0), *[f.at(r * cos(t), y, r * sin(t)) for t in np.linspace(0, a, 5)]], way, [(0, 0), *[(r * cos(t), r * sin(t)) for t in np.linspace(0, a, 5)]])
    for t, s in ((0.0, -1), (a, 1)):
        k.wax.face([f.at(0, 0, 0), f.at(r * cos(t), 0, r * sin(t)), f.at(r * cos(t), h, r * sin(t)), f.at(0, h, 0)], f.way(-s * sin(t), 0, s * cos(t)), [(0, 0), (r, 0), (r, h), (0, h)])
    k.tint(k.crust, vec(0.85, 0.75, 0.6), 0.0)
    for s, t in zip(np.linspace(0, a, 5), np.linspace(0, a, 5)[1:]):
        k.crust.face([f.at(r * cos(s), 0, r * sin(s)), f.at(r * cos(t), 0, r * sin(t)), f.at(r * cos(t), h, r * sin(t)), f.at(r * cos(s), h, r * sin(s))], f.way(cos(s), 0, sin(s)), [(s * r, 0), (t * r, 0), (t * r, h), (s * r, h)])


def knife(k, f):
    k.tint(k.pewter, LEAD * 0.95, 0.0)
    k.pewter.face([f.at(x, 0.003, z) for x, z in ((0.0, -0.009), (0.095, -0.008), (0.118, 0.006), (0.0, 0.008))], f.y, [(0, 0), (0.1, 0), (0.12, 0.01), (0, 0.016)])
    k.beam(f.at(-0.085, 0.006, 0), f.at(0.0, 0.006, 0), 0.016, 0.012, W(vec(0.10, 0.055, 0.03)), chip=0.003)
    for x in (-0.06, -0.02):
        turned(k, f.on(x, 0.012, 0), [(0.0025, 0), (0, 0.001)], vec(1, 1, 1), 5, k.brass)


def onion(k, f, r):
    k.tint(k.glaze, vec(0.42, 0.22, 0.09), 0.1)
    k.lathe(k.glaze, f, [(0.0, 0.0), (r * 0.5, r * 0.10), (r, r * 0.75), (r * 0.9, r * 1.15), (r * 0.35, r * 1.55), (r * 0.10, r * 2.0), (0.0, r * 2.3)], 10)


def skein(k, f, tone, s=1.0):
    """A ball of yarn: one sees how it was wound."""
    k.tint(k.rope_batch, tone, 0.05)
    r = 0.0235 * s
    k.lathe(k.rope_batch, f.on(0, 0, 0, pitch=68), [(r * sin(a), -r * cos(a)) for a in np.linspace(0, pi, 7)], 10, 0.45)


def shears(k, f):
    """Two blades on one bow."""
    for s in (-1, 1):
        g = f.on(0, 0.002 * (s + 1), 0, turn=s * 5)
        k.tint(k.iron, IRON * 3.2, 0.05)
        k.iron.face([g.at(x, 0.003, z) for x, z in ((0.0, -0.008 * s), (0.11, 0.0), (0.0, 0.008 * s))], f.y, [(0, 0), (0.1, 0), (0, 0.02)])
        k.pole(g.at(0.004, 0.004, 0), g.at(-0.075, 0.004, 0.010 * s), 0.0035, IRON * 2.2, k.iron, 5, 1.0, ends=False)
    c = f.at(-0.085, 0.004, 0)
    for e in range(7):
        a, b = (0.5 * pi + pi * 1.0 * (e + w) / 7 for w in (0, 1))
        k.pole(c + f.way(0.020 * cos(a), 0, 0.018 * sin(a)), c + f.way(0.020 * cos(b), 0, 0.018 * sin(b)), 0.0038, IRON * 2.2, k.iron, 5, 1.0, ends=False)


def glasses(k, f):
    """Two rounds of horn on a rivet, which one holds before the eyes."""
    for s in (-1, 1):
        c = f.at(s * 0.024, 0.006, 0.0)
        ring_of(k, c, f.x, f.z, 0.0175, 0.0026, vec(0.13, 0.065, 0.03), k.hide, 12, 4)
        k.pole(f.at(s * 0.014, 0.007, 0.015), f.at(0, 0.009, 0.040), 0.0028, vec(0.13, 0.065, 0.03), k.hide, 5, 1.0)


def tallies(k, f):
    """Sticks with notches, tied together: what is owed to her."""
    for j in range(5):
        z, y = (j % 3 - 1) * 0.011, 0.006 + 0.010 * (j // 3)
        g = f.on(0, y, z, turn=k.r.uniform(-5, 5))
        long = k.r.uniform(0.075, 0.10)
        k.beam(g.at(-long, 0, 0), g.at(long, 0, 0), 0.009, 0.009, W(vec(0.42, 0.29, 0.17) * k.r.uniform(0.8, 1.15)), chip=0.001)
        for x in np.arange(-long * 0.6, long * 0.85, 0.016):
            k.tint(k.clay, SOOT * 2, 0.0)
            k.clay.face([g.at(x - 0.0015, 0.0049, -0.005), g.at(x + 0.0015, 0.0049, -0.005), g.at(x + 0.0015, 0.0049, 0.005), g.at(x - 0.0015, 0.0049, 0.005)], g.y, [(0, 0)] * 4)
    ring_of(k, f.at(-0.03, 0.010, 0), f.y * 0.7, f.z, 0.019, 0.002, HEMP * 0.8, k.rope_batch, 8, 4)


def chair(r, f):
    """An armchair with a panelled back: turned legs in front, and a seat of boards. Z is the way one looks who sits in it."""
    k = r.k
    wood = W(WALNUT * 1.25)
    w, d, seat = 0.29, 0.25, 0.45
    for s in (-1, 1):
        slab(k, f, (s * w - 0.026, s * w + 0.026), (0.0, 1.10), (-d - 0.026, -d + 0.026), wood, chip=0.006)
        turned(k, f.on(s * w, 1.10, -d), [(0.020, 0.0), (0.027, 0.012), (0.014, 0.024), (0.024, 0.048), (0.0, 0.066)], wood, 9)
        slab(k, f, (s * w - 0.024, s * w + 0.024), (0.0, 0.16), (d - 0.024, d + 0.024), wood, chip=0.005)
        turned(k, f.on(s * w, 0.16, d), [(0.022, 0.0), (0.014, 0.016), (0.024, 0.04), (0.020, 0.14), (0.014, 0.20), (0.024, 0.225)], wood, 9)
        slab(k, f, (s * w - 0.024, s * w + 0.024), (0.385, 0.47), (d - 0.024, d + 0.024), wood, chip=0.005)
        turned(k, f.on(s * w, 0.47, d), [(0.022, 0.0), (0.013, 0.014), (0.022, 0.05), (0.013, 0.13), (0.021, 0.175)], wood, 9)
        slab(k, f, (s * w - 0.030, s * w + 0.030), (0.645, 0.680), (-d, d + 0.055), wood * 1.15, chip=0.011, grain=2)
        slab(k, f, (s * w - 0.014, s * w + 0.014), (0.37, 0.44), (-d, d), wood * 0.9, chip=0.004, grain=2)
        slab(k, f, (s * w - 0.014, s * w + 0.014), (0.09, 0.135), (-d, d), wood * 0.9, chip=0.005, grain=2)
    for z, y in ((d, (0.37, 0.44)), (d, (0.07, 0.115)), (-d, (0.37, 0.44)), (-d, (0.10, 0.145))):
        slab(k, f, (-w, w), y, (z - 0.014, z + 0.014), wood * 0.92, chip=0.005, grain=0)
    slab(k, f, (-w - 0.01, w + 0.01), (seat - 0.022, seat), (-d, d + 0.035), wood * 1.1, chip=0.006, grain=0)
    panels(k, f.on(0, 0, -d + 0.016), (-w + 0.024, w - 0.024), (0.60, 1.06), 2, wood, rail=0.055, thick=0.026, folds=2)
    for x in (-w * 0.5, w * 0.5):
        k.plain(k.oak, f.on(x, 0, -d), (-0.13, 0.13), (0.62, 1.04), (-0.010, 0.0), wood * 0.8, skip="lrudf")
    them = cushion_of("seat", 0.44, 0.46, 0.0105, [half((0, seat, 0), (0, 1, 0)), half((0, 0, -d + 0.03), (0, 0, 1)), lambda p: (np.linalg.norm((p - vec(0.0, seat + 0.37, 0.02)), axis=1) - 0.305, (p - vec(0.0, seat + 0.37, 0.02)) / np.maximum(np.linalg.norm(p - vec(0.0, seat + 0.37, 0.02), axis=1), 1e-9)[:, None])], (0.0, seat + 0.09, 0.01), np.eye(3), n=10, seed=21)
    k.tint(k.wool, RUSSET * 1.15, 0.0)
    bag(k, k.wool, f, them, piping=TAWNY * 1.5)
    k.solid(f, (-w - 0.03, w + 0.03), (-d - 0.03, d + 0.03), (0, 1.1))


def window_things(r):
    """Shutters, a pot with gillyflowers and one with rosemary, a linnet in its cage, and how high the water stood."""
    k, q = r.k, r.k.r
    w = r.w["end"]
    (a, b, lo, hi), f = w.gaps[0], w.f
    wood = W(WAINSCOT * 1.1)
    half_ = (b - a) / 2 + 0.03
    shutter(k, f.on(a - 0.055, lo - 0.01, 0.062, turn=-168), half_, hi - lo + 0.03, wood)
    shutter(k, f.on(b + 0.055, lo - 0.01, 0.062, turn=0).on(0, 0, 0, turn=-20), half_, hi - lo + 0.03, wood * 1.06)
    pot(k, f.on(a + 0.24, lo + 0.003, -0.20, turn=20), 0.085, 0.13, CLAY * 1.3)
    gillyflower(k, f.on(a + 0.24, lo + 0.12, -0.20))
    pot(k, f.on(b - 0.22, lo + 0.003, -0.24), 0.075, 0.115, CLAY * 1.15)
    rosemary(k, f.on(b - 0.22, lo + 0.10, -0.24))
    # Notches in the post of the window, one for each year that the river came in at home.
    for j, y in enumerate((0.70, 0.735, 0.79, 0.815, 0.93, 0.955, 1.01)):
        k.tint(k.clay, vec(0.30, 0.20, 0.12), 0.1)
        x = b + 0.05
        long = (0.022, 0.030, 0.022, 0.040, 0.022, 0.026, 0.034)[j]
        k.clay.face([f.at(x - long, y - 0.002, 0.0462), f.at(x + long * 0.6, y - 0.001, 0.0462), f.at(x + long * 0.6, y + 0.003, 0.0462), f.at(x - long, y + 0.002, 0.0462)], f.z, [(0, 0)] * 4)
    cage(k, P(13.05, r.high - 0.18, 27.197), 0.26)


def pot(k, f, r, high, colour):
    k.tint(k.glaze, colour, 0.05)
    k.lathe(k.glaze, f, [(0.0, 0.0), (r * 0.62, 0.0), (r * 0.66, high * 0.06), (r * 0.98, high * 0.40), (r * 1.04, high * 0.58), (r * 0.90, high * 0.84), (r * 0.98, high * 0.97), (r * 0.95, high), (r * 0.84, high * 0.92), (0.0, high * 0.86)], 16)
    for e in (0, 180):
        handle(k, f.on(0, 0, 0, turn=e), r * 0.86, high * 0.48, high * 0.90, r * 0.34, 0.0055, colour * 0.95, k.glaze)
    k.tint(k.ash, vec(0.25, 0.18, 0.12), 0.0)
    k.lathe(k.ash, f, [(r * 0.90, high * 0.865), (0.0, high * 0.90)], 10)


def needle(k, p, way, side, long, wide, colour):
    way, side = unit(way), unit(side - way * (side @ way))
    up = np.cross(way, side)
    k.leaf.brush = colour
    for s in (1, -1):
        e = up * 0.0005 * s
        k.leaf.face([p + side * wide + e, p + way * long + e, p - side * wide + e], up * s, [(wide, 0), (0, long), (-wide, 0)])


def blade(k, p, way, side, long, wide, colour, m=None):
    """A leaf with a bend in it, seen from both sides."""
    m = m or k.leaf
    way, side = unit(way), unit(side - way * (side @ way))
    up = np.cross(way, side)
    a, b, c = p, p + way * long * 0.5 + up * long * 0.06, p + way * long - up * long * 0.08
    m.brush = colour
    for s in (1, -1):
        e = up * 0.0006 * s
        m.face([a + e, b + side * wide + e, c + e, b - side * wide + e], up * s, [(0, 0), (wide, long / 2), (0, long), (-wide, long / 2)])


def gillyflower(k, f):
    """Clove pinks tied up to three canes."""
    r = np.random.default_rng(71)
    for j in range(3):
        a = 2 * pi * j / 3 + 0.3
        k.pole(f.at(0.05 * cos(a), -0.02, 0.05 * sin(a)), f.at(0.065 * cos(a), 0.34, 0.065 * sin(a)), 0.0035, W(vec(0.42, 0.30, 0.16)), n=5)
    for y in (0.12, 0.25):
        ring_of(k, f.at(0, y, 0), f.x, f.z, 0.060, 0.0022, W(vec(0.42, 0.30, 0.16)), k.oak, 9, 3)
    green = vec(0.20, 0.25, 0.15)
    for j in range(15):
        a, d = r.uniform(0, 2 * pi), r.uniform(0.01, 0.055)
        p = f.at(d * cos(a), 0.0, d * sin(a))
        h = r.uniform(0.15, 0.40)
        tip = f.at((d + h * 0.22) * cos(a + 0.3), h, (d + h * 0.22) * sin(a + 0.3))
        mid = (p + tip) / 2 + f.way(0.012 * cos(a), 0.01, 0.012 * sin(a))
        for s, t in ((p, mid), (mid, tip)):
            k.pole(s, t, 0.0017, green * 0.9, k.leaf, 3, 1.0, ends=False)
        for e in range(6):
            s = p + (mid - p) * (e / 6) if e < 3 else mid + (tip - mid) * ((e - 3) / 4)
            b = r.uniform(0, 2 * pi)
            needle(k, s, vec(cos(b), 0.9, sin(b)), vec(-sin(b), 0, cos(b)), r.uniform(0.045, 0.08), 0.0036, green * r.uniform(0.8, 1.3))
        if j < 9:
            tone = (vec(0.55, 0.10, 0.09), vec(0.62, 0.30, 0.28), vec(0.48, 0.06, 0.06))[j % 3]
            k.pole(tip, tip + UP * 0.012, 0.0045, green, k.leaf, 5, 1.2)
            c = tip + UP * 0.014
            for e in range(7):
                b = 2 * pi * e / 7 + r.uniform(-0.2, 0.2)
                blade(k, c, vec(cos(b), r.uniform(0.2, 1.4), sin(b)), vec(-sin(b), 0, cos(b)), 0.019, 0.0075, tone * r.uniform(0.8, 1.2), k.wool)


def rosemary(k, f):
    r = np.random.default_rng(72)
    for j in range(13):
        a, h = r.uniform(0, 2 * pi), r.uniform(0.13, 0.27)
        lean = r.uniform(0.05, 0.45)
        p = f.at(0.03 * cos(a), 0, 0.03 * sin(a))
        way = unit(vec(cos(a) * lean, 1, sin(a) * lean))
        k.pole(p, p + way * h, 0.0025, W(vec(0.16, 0.11, 0.07)), n=3, thin=0.5)
        for e in range(14):
            t = 0.15 + 0.85 * e / 14
            b = e * 2.4
            out = unit(vec(cos(b), 0.9, sin(b)))
            needle(k, p + way * h * t, out, np.cross(out, UP), 0.026 * (1.2 - 0.5 * t), 0.0021, vec(0.13, 0.17, 0.10) * r.uniform(0.8, 1.4))


def cage(k, top, high):
    """Withies bent over two hoops. The linnet sits still when people come in."""
    f = HOUSE.on(0, 0, 0, turn=20)
    f.o = np.asarray(top, float) - UP * (high + 0.17)
    rr, tone = 0.115, vec(1.1, 1.0, 0.85)
    k.pole(f.at(0, high, 0), np.asarray(top, float), 0.0035, HEMP * 0.8, k.rope_batch, 4, 1.0, ends=False)
    turned(k, f, [(0.0, 0.0), (rr * 1.04, 0.0), (rr * 1.05, 0.012), (0.0, 0.012)], W(vec(0.26, 0.17, 0.10)), 16)
    for y, s in ((0.014, 1.0), (high * 0.52, 1.0)):
        ring_of(k, f.at(0, y, 0), f.x, f.z, rr * s, 0.0042, tone, k.wicker, 16, 3)
    for j in range(14):
        a = 2 * pi * j / 14
        old = f.at(rr * cos(a), 0.01, rr * sin(a))
        for d, y in ((rr, high * 0.58), (rr * 0.80, high * 0.80), (rr * 0.42, high * 0.95), (0.008, high)):
            new = f.at(d * cos(a), y, d * sin(a))
            k.pole(old, new, 0.0020, tone, k.wicker, 3, 1.0, ends=False, spread=0.05)
            old = new
    k.pole(f.at(-rr * 0.95, 0.075, 0), f.at(rr * 0.95, 0.075, 0), 0.004, W(vec(0.3, 0.2, 0.12)), n=5)
    # The bird, puffed up: its breast still has a little red.
    g = f.on(0.015, 0.080, 0, turn=70)
    k.tint(k.wool, vec(0.20, 0.125, 0.07), 0.0)
    k.lathe(k.wool, g.on(0, 0.020, 0, pitch=62), [(0.0, -0.030), (0.014, -0.022), (0.020, -0.004), (0.016, 0.014), (0.009, 0.024), (0.0, 0.028)], 10)
    k.tint(k.wool, vec(0.24, 0.16, 0.10), 0.0)
    k.lathe(k.wool, g.on(0, 0.042, 0.016), [(0.0, -0.012), (0.011, -0.004), (0.011, 0.004), (0.0, 0.012)], 9)
    k.tint(k.wool, vec(0.36, 0.11, 0.07), 0.0)
    k.lathe(k.wool, g.on(0, 0.022, 0.012), [(0.0, -0.014), (0.0125, 0.0), (0.0, 0.012)], 8)
    k.pole(g.at(0, 0.042, 0.026), g.at(0, 0.041, 0.035), 0.0026, vec(0.2, 0.16, 0.12), k.clay, 5, 0.2)
    k.beam(g.at(0, 0.012, -0.022), g.at(0, -0.008, -0.062), 0.012, 0.004, vec(0.09, 0.06, 0.04), m=k.wool, chip=0)


# ------------------------------------------------------------------------------------------------- the fire
BRAZIER = (12.20, 25.10)


def brazier(r):
    """Charcoal in an iron pan on three feet, on a tray of sand so that it does not burn the floor. She has it lit from All Saints on."""
    k, q = r.k, r.k.r
    f = place(BRAZIER[0], 0, BRAZIER[1], 25)
    # The tray.
    slab(k, f, (-0.36, 0.36), (0.0, 0.022), (-0.30, 0.30), W(WALNUT * 0.9), chip=0.006)
    for a, b in (((-0.36, -0.30), (0.36, -0.30)), ((-0.36, 0.30), (0.36, 0.30)), ((-0.36, -0.30), (-0.36, 0.30)), ((0.36, -0.30), (0.36, 0.30))):
        k.beam(f.at(a[0], 0.032, a[1]), f.at(b[0], 0.032, b[1]), 0.022, 0.05, W(WALNUT), chip=0.005)
    k.tint(k.ash, vec(0.95, 0.85, 0.70), 0.0)
    n = 8
    sand = lambda x, z: 0.027 + 0.010 * float(noise([(x * 7, 0.2, z * 7)], 9)[0])
    for i in range(n):
        for j in range(n):
            c = [(-0.35 + 0.70 * (i + a) / n, -0.29 + 0.58 * (j + b) / n) for a, b in ((0, 0), (1, 0), (1, 1), (0, 1))]
            k.ash.face([f.at(x, sand(x, z), z) for x, z in c], f.y, c)
    # Three feet that end in paws, the pan, and two rings.
    dish, rim = 0.30, 0.215
    for j in range(3):
        a = 2 * pi * j / 3 + 0.3
        way = lambda d, y: f.at(d * cos(a), y, d * sin(a))
        pts = [way(0.235, 0.040), way(0.190, 0.075), way(0.155, 0.16), way(0.175, 0.25), way(0.205, 0.30)]
        for s, t in zip(pts, pts[1:]):
            k.pole(s, t, 0.013, IRON * 1.1, k.iron, 6, 1.0)
        k.pole(way(0.215, 0.036), way(0.262, 0.032), 0.016, IRON * 1.1, k.iron, 6, 0.6)
    ring_of(k, f.at(0, 0.155, 0), f.x, f.z, 0.153, 0.007, IRON, k.iron, 14, 5)
    k.tint(k.iron, IRON, 0.0)
    k.lathe(k.iron, f.on(0, 0.285, 0), [(0.0, -0.030), (0.10, -0.026), (0.165, 0.0), (rim, 0.062), (rim + 0.022, 0.066), (rim + 0.022, 0.074), (rim - 0.004, 0.072), (0.16, 0.010), (0.0, -0.012)], 20)
    for s in (-1, 1):
        ring_of(k, f.at(s * (rim + 0.030), 0.325, 0), f.z, f.y, 0.034, 0.005, IRON * 1.2, k.iron, 10, 5)
    # Ash round about, and in the middle the coals: they are grey and black on top, and red is what one sees between them.
    k.tint(k.ash, vec(1.05, 1.02, 1.0), 0.0)
    k.lathe(k.ash, f.on(0, 0.300, 0), [(0.198, 0.022), (0.175, 0.034), (0.145, 0.040), (0.115, 0.030)], 18)
    ring = [(0.128, 0.030), (0.098, 0.037), (0.068, 0.041), (0.036, 0.043), (0.0, 0.044)]
    for (a, ya), (b, yb) in zip(ring, ring[1:]):
        for e in range(14):
            s, u = 2 * pi * e / 14, 2 * pi * (e + 1) / 14
            heat = min(1.0, max(0.0, (1 - ((a + b) / 2 / 0.125) ** 1.4) * q.uniform(0.35, 1.5)))
            k.glow.brush = vec(0.030, 0.006, 0.003) + vec(0.85, 0.20, 0.035) * heat ** 1.5 + vec(0.05, 0.10, 0.03) * heat ** 4
            k.glow.face([f.at(a * cos(s), 0.300 + ya, a * sin(s)), f.at(a * cos(u), 0.300 + ya, a * sin(u)), f.at(b * cos(u), 0.300 + yb, b * sin(u)), f.at(b * cos(s), 0.300 + yb, b * sin(s))], f.y, [(0, 0)] * 4)
    for j in range(50):
        a, d = 2.4 * j + q.uniform(-0.4, 0.4), 0.142 * ((j + 0.5) / 50) ** 0.5
        g = f.on(d * cos(a), 0.348 + 0.016 * (1 - d / 0.15) + q.uniform(-0.003, 0.010), d * sin(a), turn=q.uniform(0, 180), pitch=q.uniform(-25, 25), roll=q.uniform(-40, 40))
        coal(k, g, q.uniform(0.010, 0.017), max(0.0, 1 - d / 0.13))
    k.drum(f, 0.27, (0, 0.38))
    k.solid(f, (-0.36, 0.36), (-0.30, 0.30), (0, 0.05))
    k.light(f.at(0, 0.44, 0), 0.10, 210_000, True)
    # The tongs lie on the tray, and there is ash beside it that nobody has swept up.
    g = f.on(0.10, 0.045, 0.235, turn=8)
    for s in (-1, 1):
        k.pole(g.at(-0.28, 0.0, s * 0.004), g.at(0.20, 0.0, s * 0.020), 0.0045, IRON * 1.5, k.iron, 5, 1.0)
        k.pole(g.at(0.20, 0.0, s * 0.020), g.at(0.245, 0.0, s * 0.006), 0.0060, IRON * 1.5, k.iron, 5, 0.8)
    turned(k, g.on(-0.285, 0, 0, pitch=90), [(0.0, -0.010), (0.010, -0.006), (0.010, 0.006), (0.0, 0.010)], IRON * 1.5, 7, k.iron)
    for j in range(16):
        a, d = q.uniform(0, 2 * pi), q.uniform(0.40, 0.62)
        s = q.uniform(0.006, 0.020)
        c = f.at(d * cos(a), 0.0016, d * sin(a) * 0.85)
        k.tint(k.ash, vec(0.55, 0.52, 0.48) if j % 3 else vec(0.10, 0.09, 0.085), 0.2)
        k.ash.face([c + HOUSE.way(s * cos(e) * q.uniform(0.6, 1.2), 0, s * sin(e) * q.uniform(0.6, 1.2)) for e in np.linspace(0, 2 * pi, 7)[:-1]], UP, [(0.01 * cos(e), 0.01 * sin(e)) for e in np.linspace(0, 2 * pi, 7)[:-1]])
    basket_ = place(BRAZIER[0] + 0.56, 0, BRAZIER[1] + 0.22)
    round_basket(k, basket_, 0.155, 0.17, vec(0.8, 0.75, 0.7))
    for j in range(20):
        a, d = q.uniform(0, 2 * pi), 0.118 * q.random() ** 0.5
        coal(k, basket_.on(d * cos(a), 0.125 + 0.04 * (1 - d / 0.12) + q.uniform(0, 0.02), d * sin(a), turn=q.uniform(0, 180), pitch=q.uniform(-60, 60)), q.uniform(0.012, 0.022), None)
    k.drum(basket_, 0.15, (0, 0.2))


def coal(k, f, s, hot):
    """A piece of charred branch, broken off anyhow. In the fire it has a skin of ash, and `hot` is how much of it has turned grey; None is for
    what has not burnt yet."""
    q = k.r
    n = 5 if s > 0.0145 else 4
    long = s * q.uniform(0.8, 1.7)
    size = [q.uniform(0.75, 1.15) for _ in range(n)]
    ring = [[f.at(s * e * size[j] * cos(2 * pi * j / n), s * e * size[j] * sin(2 * pi * j / n), z + s * 0.35 * sin(j * 2.1 + z * 90)) for j in range(n)] for z, e in ((-long, 0.90), (long, 0.80))]
    a, b = ring
    for j in range(n):
        c = [a[j], a[(j + 1) % n], b[(j + 1) % n], b[j]]
        way = sum(c) / 4 - f.o
        grey_ = 0.0 if hot is None else min(1.0, max(0.0, 0.35 + hot * 0.9 + q.uniform(-0.45, 0.35))) * (1.0 if way[1] > 0 else 0.3)
        k.tint(k.ash, vec(0.085, 0.078, 0.074) * (1 - grey_) + vec(0.50, 0.485, 0.47) * grey_, 0.15)
        k.ash.face(c, way, [(0, 0), (0.02, 0), (0.02, 0.03), (0, 0.03)])
    for c, s_ in ((a, -1), (b, 1)):
        k.tint(k.ash, vec(0.13, 0.12, 0.115), 0.3)
        k.ash.face(c, f.z * s_, [(0.01 * cos(e), 0.01 * sin(e)) for e in np.linspace(0, 2 * pi, n + 1)[:-1]])


# ------------------------------------------------------------------------------------------------- along the eastern wall
CHEST = (14.26, 22.62, 24.16)


def cushioned_chest(r):
    """A long chest that one sits on, with linenfold on its front, and the painted cloth over it."""
    k = r.k
    f = place(CHEST[0], 0, CHEST[1], -90)  # X runs south, Z out into the room.
    f = place(14.79, 0, CHEST[1], -90)
    long, deep, high = CHEST[2] - CHEST[1], 14.79 - CHEST[0], 0.47
    wood = W(WALNUT * 1.2)
    panels(k, f.on(0, 0, deep), (0.0, long), (0.07, high - 0.035), 5, wood, rail=0.06, folds=2)
    for x, s in ((0.0, -90), (long, 90)):
        panels(k, f.on(x, 0, 0 if s > 0 else 0, turn=s), *(((-deep, 0.0), (0.07, high - 0.035)) if s > 0 else ((0.0, deep), (0.07, high - 0.035))), 1, wood, rail=0.06, folds=3)
    slab(k, f, (-0.02, long + 0.02), (0.0, 0.085), (0.0, deep + 0.018), wood * 0.7, chip=0.012, grain=0)
    for a, b in ((0.0, 0.5), (0.5, 1.0)):
        slab(k, f, (-0.025, long + 0.025), (high - 0.035, high), ((deep + 0.035) * a + 0.001, (deep + 0.035) * b - 0.001), wood * 1.05, chip=0.007, grain=0)
    # Its lock, with a hasp.
    lock = f.on(long / 2, high - 0.045, deep + 0.002)
    for a, t in ((0.050, 1.0),):
        k.tint(k.iron, IRON * 1.2, 0.0)
        k.iron.face([lock.at(x, y, 0.004) for x, y in ((-a, 0.0), (a, 0.0), (a * 1.2, -0.05), (a * 0.7, -0.105), (0.0, -0.125), (-a * 0.7, -0.105), (-a * 1.2, -0.05))][::-1], f.z, [(x, y) for x, y in ((-a, 0.0), (a, 0.0), (a * 1.2, -0.05), (a * 0.7, -0.105), (0.0, -0.125), (-a * 0.7, -0.105), (-a * 1.2, -0.05))][::-1])
        slab(k, lock, (-0.011, 0.011), (-0.070, 0.045), (0.004, 0.012), IRON * 1.6, m=k.iron, chip=0.002)
        for x, y in ((-0.040, -0.012), (0.040, -0.012), (-0.045, -0.055), (0.045, -0.055), (0.0, -0.110)):
            turned(k, lock.on(x, y, 0.004, pitch=90), [(0.005, 0.0), (0.003, 0.003), (0.0, 0.004)], IRON * 1.8, 6, k.iron)
    k.solid(f, (-0.02, long + 0.02), (0, deep + 0.03), (0, high + 0.06))
    seat = half((0, high, 0), (0, 1, 0))
    wall_ = half((0, 0, 0.032), (0, 0, 1))
    them = cushion_of("squab", 0.47, 1.46, 0.064, [seat, wall_], (long / 2, high + 0.07, deep / 2 + 0.03), np.array([[0, 0, 1.0], [0, 1, 0], [1, 0, 0]]), n=9, seed=31, steps=140, bend=0.12)
    k.tint(k.wool, BROWN * 1.9, 0.0)
    bag(k, k.wool, f, them, piping=vec(0.40, 0.27, 0.12))
    top = half((0, high + 0.075, 0), (0, 1, 0))
    lean = lambda a, yaw=0.0: np.array([[cos(yaw), 0, sin(yaw)], [sin(yaw) * sin(a), cos(a), -sin(a) * cos(yaw)], [-sin(yaw) * cos(a), sin(a), cos(a) * cos(yaw)]])
    under = None
    for j, (x, kind, yaw, size) in enumerate(((0.40, "cushion", 0.10, 0.44), (0.70, "brocade", -0.30, 0.41))):
        # One lies flat, and the other has slid half over it.
        a = radians_(0 if j == 0 else 16)
        turn = np.array([[cos(yaw), 0, -sin(yaw)], [0, 1, 0], [sin(yaw), 0, cos(yaw)]])
        base = np.array([[cos(a), -sin(a), 0], [sin(a), cos(a), 0], [0, 0, 1.0]])
        them = cushion_of("cushion%d" % j, size, size, 0.0135, [top, half((0, 0, 0.112), (0, 0, 1)), *([under] if under else [])], (x, high + 0.20 + 0.10 * j, 0.325), base @ turn, n=12, seed=41 + j, steps=170)
        under = relief(them[0])
        m = getattr(k, kind)
        k.tint(m, vec(1.6, 1.55, 1.5) if kind == "brocade" else vec(1.7, 1.65, 1.6), 0.0)
        k.tint(k.wool, RUSSET, 0.0)
        bag(k, m, f, (them[0][::-1], them[1][::-1]) if kind == "cushion" else them, piping=vec(0.42, 0.28, 0.13), other=k.wool, fixed=kind == "cushion")
        front = them[0]
        for c in (front[0, 0], front[-1, 0], front[0, -1], front[-1, -1]):
            tassel(k, f.at(*c), vec(0, -1, 0) + f.z * 0.25, vec(0.40, 0.27, 0.12))


def radians_(a):
    return a * pi / 180


def painted_cloth(r):
    """The river, on linen. It hangs by loops from a rod, and has done so in four houses."""
    k = r.k
    f = place(14.79, 0, 22.36, -90)
    wide, high, top = 2.10, 2.10 * 496 / 752, 2.085
    k.pole(f.at(-0.07, top + 0.018, 0.085), f.at(wide + 0.07, top + 0.018, 0.085), 0.011, W(WALNUT), n=8)
    for x in (0.02, wide - 0.02):
        k.pole(f.at(x, top + 0.005, 0.0), f.at(x, top + 0.005, 0.10), 0.006, IRON, k.iron, 5, 1.0)
        k.pole(f.at(x, top + 0.003, 0.10), f.at(x, top + 0.030, 0.10), 0.006, IRON, k.iron, 5, 1.0)
    n, m = 37, 9
    p = np.zeros((n, m, 3))
    for i, s in enumerate(np.linspace(0, 1, n)):
        for j, t in enumerate(np.linspace(0, 1, m)):
            hang = abs(sin(pi * s * 9)) ** 0.7
            wave = 0.012 * sin(2 * pi * (s * 4.3 + 0.10 * sin(3 * t))) + 0.007 * sin(2 * pi * (s * 9.5 + 0.2 * t) + 1)
            p[i, j] = (wide * s + 0.004 * sin(6 * t + 9 * s), top - high * t - 0.012 * (1 - hang) * (1 - t) - 0.006 * sin(2 * pi * s * 1.4) * t, 0.078 + wave * (0.35 + 0.75 * t) + 0.012 * t * t)
    k.tint(k.hanging, vec(1.55, 1.5, 1.42), 0.0)
    k.hanging.brush = vec(1.55, 1.5, 1.42)
    lay(k.hanging, f, p, lambda i, j: (i / (n - 1), j / (m - 1)), -1)
    for j in range(10):
        x = wide * (j / 9) * 0.985 + 0.015
        for s in (-1, 1):
            k.tint(k.linen, vec(0.30, 0.19, 0.11), 0.05)
            k.linen.face([f.at(x - 0.022, top - 0.03, 0.085 + 0.015 * s), f.at(x + 0.022, top - 0.03, 0.085 + 0.015 * s), f.at(x + 0.019, top + 0.028, 0.085 + 0.015 * s), f.at(x - 0.019, top + 0.028, 0.085 + 0.015 * s)], f.z * s, [(0, 0), (0.028, 0), (0.028, 0.05), (0, 0.05)])
        k.linen.face([f.at(x - 0.014, top + 0.029, 0.072), f.at(x + 0.014, top + 0.029, 0.072), f.at(x + 0.014, top + 0.029, 0.098), f.at(x - 0.014, top + 0.029, 0.098)], UP, [(0, 0)] * 4)


def his_things(r):
    """What was his: the sea-chest, the boots, the hat, the line with the lead, the lantern of the boat, and a boat that he cut himself."""
    k, q = r.k, r.k.r
    f = place(14.78, 0, 24.95, -90)
    long, deep, high = 0.86, 0.44, 0.42
    wood = W(vec(0.10, 0.082, 0.062))
    # Its sides lean in, so that it does not roll over at sea.
    lean = 0.030
    for y0, y1, t in ((0.02, 0.145, 1.0), (0.149, 0.265, 0.9), (0.269, high - 0.04, 1.08)):
        d0, d1 = lean * y0 / high, lean * y1 / high
        k.tint(k.oak, wood * t, 0.06)
        ring = lambda y, d: [f.at(d, y, 0.005), f.at(d, y, deep - d), f.at(long - d, y, deep - d), f.at(long - d, y, 0.005)]
        a, b = ring(y0, d0), ring(y1, d1)
        for j, (way, l) in enumerate(((-f.x, deep), (f.z, long), (f.x, deep))):
            k.oak.face([a[j], a[j + 1], b[j + 1], b[j]], way, [(0, 0), (0, l), (y1 - y0, l), (y1 - y0, 0)])
    k.tint(k.oak, wood * 0.3, 0)
    k.oak.face([f.at(x, 0.02, z) for x, z in ((0, 0), (long, 0), (long, deep), (0, deep))], f.z, [(0, 0), (long, 0), (long, deep), (0, deep)])
    slab(k, f, (-0.005, long + 0.005), (high - 0.038, high), (0.0, deep + 0.012), wood * 1.15, chip=0.010, grain=0)
    for x in (0.16, long - 0.16):
        slab(k, f, (x - 0.018, x + 0.018), (high, high + 0.004), (0.0, deep + 0.014), IRON, m=k.iron, chip=0, grain=2)
        slab(k, f, (x - 0.018, x + 0.018), (high - 0.16, high), (deep - 0.012, deep + 0.016), IRON, m=k.iron, chip=0, grain=1)
    for x, s in ((0.0, -1), (long, 1)):
        # Beckets of rope on cleats.
        slab(k, f, tuple(sorted((x + s * -0.015, x + s * 0.022))), (0.255, 0.300), (0.10, deep - 0.10), wood * 0.9, chip=0.005, grain=2)
        old = None
        for j in range(9):
            a = pi * j / 8
            p = f.at(x + s * (0.030 + 0.030 * sin(a)), 0.285 - 0.085 * sin(a), deep / 2 + 0.085 * cos(a))
            if old is not None:
                k.pole(old, p, 0.011, HEMP * 0.75, k.rope_batch, 5, 1.0, ends=False, spread=0.02)
            old = p
        for z in (-0.085, 0.085):
            turned(k, f.on(x + s * 0.030, 0.285, deep / 2 + z, pitch=90), [(0.0, -0.016), (0.018, -0.012), (0.020, 0.0), (0.018, 0.012), (0.0, 0.016)], HEMP * 0.8, 8, k.rope_batch)
    k.solid(f, (0, long), (0, deep), (0, high))
    # On it the lantern of the boat, with panes of horn, and the lead with its line.
    horn_lantern(r, f.on(0.20, high, 0.21, turn=30))
    c = f.on(0.60, high, 0.22)
    old = None
    for j in range(56):
        a = 2 * pi * j / 13
        rr = 0.105 + 0.010 * sin(j * 1.9) - 0.016 * (j // 13 % 2)
        p = c.at(rr * cos(a), 0.008 + 0.0115 * (j / 13), rr * sin(a) * 0.9)
        if old is not None:
            k.pole(old, p, 0.0058, HEMP * 0.85, k.rope_batch, 4, 1.0, ends=False, spread=0.02)
        old = p
    for s, t in ((old, c.at(0.02, 0.060, 0.02)), (c.at(0.02, 0.060, 0.02), c.at(-0.03, 0.035, -0.02))):
        k.pole(s, t, 0.0058, HEMP * 0.85, k.rope_batch, 5, 1.0, ends=False)
    turned(k, c.on(-0.02, 0.030, 0.0, turn=35, pitch=82), [(0.0, -0.070), (0.020, -0.068), (0.023, -0.04), (0.017, 0.045), (0.011, 0.060), (0.0, 0.062)], LEAD * 0.5, 9, k.pewter)
    # The boots, beside each other until somebody knocked one over.
    boot(k, place(14.05, 0, 25.28, -68), 1.0, seed=1)
    boot(k, place(14.00, 0, 25.52, -95), 1.0, seed=2, fall=84)
    # The rail for clothes, and what hangs on it.
    w = place(14.80, 0, 24.86, -90)
    slab(k, w, (0.0, 1.32), (1.685, 1.765), (0.0, 0.024), W(WAINSCOT * 0.8), chip=0.005, grain=0)
    for x in (0.10, 0.38, 0.66, 0.94, 1.22):
        k.pole(w.at(x, 1.72, 0.02), w.at(x, 1.75, 0.115), 0.010, W(WAINSCOT * 1.1), n=7, thin=1.15)
    hat(k, w.on(1.22, 1.70, 0.075))
    garment(k, w.on(0.38, 1.755, 0.07), RUSSET * 1.15, 1.24, 0.235, 21, sleeve=0.62, collar=PALE)
    garment(k, w.on(0.94, 1.755, 0.07), vec(0.135, 0.090, 0.060), 0.88, 0.190, 22, sleeve=0.56, collar=vec(0.30, 0.235, 0.16), shoulder=1.08)
    purse(k, w.on(0.665, 1.735, 0.085))
    # Her veil, folded once and hung up by the middle.
    garment(k, w.on(0.10, 1.755, 0.07), PALE * 1.05, 0.56, 0.085, 23, shoulder=0.42, m=k.linen)


def horn_lantern(r, f):
    k = r.k
    for y in (0.0, 0.20):
        turned(k, f.on(0, y, 0), [(0.0, 0.0), (0.066, 0.0), (0.068, 0.014), (0.0, 0.016)], IRON * 1.1, 12, k.iron)
    for j in range(6):
        a = 2 * pi * j / 6
        k.pole(f.at(0.062 * cos(a), 0.01, 0.062 * sin(a)), f.at(0.062 * cos(a), 0.205, 0.062 * sin(a)), 0.004, IRON, k.iron, 4, 1.0, ends=False)
    k.tint(k.wax, vec(0.50, 0.33, 0.14), 0.05)
    k.lathe(k.wax, f, [(0.058, 0.014), (0.058, 0.202)], 12)
    turned(k, f.on(0, 0.215, 0), [(0.066, 0.0), (0.050, 0.030), (0.020, 0.062), (0.020, 0.076), (0.0, 0.080)], IRON, 12, k.iron)
    ring_of(k, f.at(0, 0.318, 0), f.x, f.y, 0.028, 0.004, IRON, k.iron, 10, 4)


def hat(k, f):
    """A felt hat, wide in the brim. It has kept the form of his head."""
    n, tone = 20, vec(0.095, 0.066, 0.045)
    rows = [(0.0, 0.150), (0.055, 0.142), (0.085, 0.112), (0.092, 0.060), (0.096, 0.022), (0.125, 0.010), (0.170, 0.006)]
    p = np.zeros((n, len(rows), 3))
    for i in range(n):
        a = 2 * pi * i / n
        for j, (d, h) in enumerate(rows):
            p[i, j] = (d * cos(a) * 0.94, d * sin(a) * 1.06 - 0.085, h * 0.9 + (0.030 * cos(2 * a) + 0.012 * sin(3 * a)) * max(0, d - 0.09) / 0.08)
    k.tint(k.wool, tone, 0.0)
    for s in (1, -1):
        lay(k.wool, f, p, lambda i, j: (i * 0.04, j * 0.04), s, 0.003, wrap=True, tones=np.where(np.arange(len(rows)) == 4, 0.45, 1.0)[None].repeat(n, 0))
    for i in range(0):
        a, b = 2 * pi * i / n, 2 * pi * (i + 1) / n
        k.pole(f.at(0.094 * cos(a), 0.100 * sin(a) - 0.085, 0.032), f.at(0.094 * cos(b), 0.100 * sin(b) - 0.085, 0.032), 0.006, tone * 2.2, k.wool, 4, 1.0, ends=False, spread=0)


def garment(k, f, colour, long, hem_, seed, sleeve=0.0, collar=None, shoulder=1.0, m=None):
    """What one wears, hung up by its collar on a peg. All its folds begin there: it is narrow above, sinks from the shoulders, and is heavy and deep
    below. The peg is the origin, and the wall lies at Z = -0.07. Nobody sees its back."""
    m = m or k.wool
    r = np.random.default_rng(seed)
    n, ts = 39, (0.0, 0.03, 0.08, 0.16, 0.30, 0.48, 0.66, 0.84, 1.0)
    at = lambda t, *them: np.interp(t, *zip(*them))
    s = np.linspace(0, 1, n)
    bite = lambda v: np.sign(v) * np.abs(v) ** 0.7
    ways_ = []
    for folds in (9, 6):
        wander = np.cumsum(np.r_[0, r.uniform(0.5, 1.5, folds)])
        ways_.append((np.interp(s, np.linspace(0, 1, folds + 1), wander / wander[-1] * folds) * 2 * pi, np.interp(s, np.linspace(0, 1, folds + 1), r.uniform(0.5, 1.3, folds + 1))))
    (ph0, a0), (ph1, a1) = ways_
    p = np.zeros((n, len(ts), 3))
    lean = r.uniform(-0.02, 0.02)
    for j, t in enumerate(ts):
        wide = at(t, (0, 0.030), (0.03, 0.055), (0.08, 0.105 * shoulder), (0.16, 0.140 * shoulder), (0.30, 0.150 * shoulder), (0.48, 0.5 * (0.150 * shoulder + hem_)), (1.0, hem_))
        deep = at(t, (0, 0.045), (0.08, 0.062), (0.3, 0.072), (1.0, 0.105))
        b = min(1.0, max(0.0, (t - 0.12) / 0.5))
        fold = 0.011 * min(1, t * 8) * (1 - b) * a0 * bite(np.sin(ph0)) + (0.032 * b) * a1 * bite(np.sin(ph1 + 0.5 * np.sin(4 * t + seed)))
        a = pi * (1 - s)
        x = wide * (0.55 * np.cos(a) + 0.45 * (2 * s - 1)) + 0.30 * fold * np.cos(ph1)
        z = -0.066 + deep * np.sin(a) ** 0.55 + fold * np.sin(a) ** 0.35
        y = -long * t - 0.045 * np.abs(2 * s - 1) ** 1.5 * min(1, t * 10) * (1 - b) * shoulder - 0.006 * np.cos(ph1) * b
        p[:, j] = np.stack([x + lean * t, y, np.maximum(z, -0.066)], 1)
    step = lambda i, j: (i * 0.022, long * ts[j])
    side = 1 if ways_of(p)[n // 2, 5][2] > 0 else -1
    k.tint(m, colour, 0.0)
    lay(m, f, p, step, side, 0.0, tones=grooves(p, side, 2, 17.0))
    # Its lower edge is turned in.
    for i in range(n - 1):
        a, b = p[i, -1], p[i + 1, -1]
        k.tint(m, colour * 0.5, 0.0)
        m.face([f.at(*a), f.at(*b), f.at(b[0], b[1] + 0.002, b[2] - 0.022), f.at(a[0], a[1] + 0.002, a[2] - 0.022)], -UP, [(0, 0), (0.02, 0), (0.02, 0.02), (0, 0.02)])
    if sleeve:
        for e in (-1, 1):
            n_, rows = 10, 9
            q = np.zeros((n_, rows, 3))
            bend = r.uniform(0.0, 0.03)
            for j, t in enumerate(np.linspace(0, 1, rows)):
                c = vec(e * (0.088 + 0.088 * min(1, t * 3.2) ** 0.8 - 0.030 * max(0, t - 0.55)) * shoulder + lean * t, -0.050 - sleeve * t, -0.028 + 0.050 * min(1, t * 2.5) + bend * sin(pi * t))
                wide = at(t, (0, 0.030), (0.15, 0.058), (0.5, 0.050), (0.9, 0.044), (1, 0.052))
                deep = 0.026 * (1 + 0.5 * sin(9 * t + seed)) * (0.6 if t < 0.1 else 1)
                for i in range(n_):
                    a = 2 * pi * i / n_
                    q[i, j] = c + vec(wide * cos(a) * (1 + 0.10 * sin(17 * t + 2 * a + seed)), 0.014 * cos(a) * e * sin(8 * t), deep * sin(a))
            k.tint(m, colour * 1.04, 0.0)
            out = outward(q)
            lay(m, f, q, lambda i, j: (i * 0.03, j * sleeve / 8), out, wrap=True, tones=np.clip(grooves(q, out, 1, 9.0, False, 1) * grooves(q, out, 1, 5.0, True), 0.55, 1.1))
            k.tint(m, colour * 0.16, 0.0)
            m.face([f.at(*(q[i, -1] + vec(0, 0.004, 0))) for i in range(n_)], -UP, [(0, 0)] * n_)
    if collar is not None:
        top = p[:, 1]
        k.tint(k.linen, collar, 0.0)
        for a, b in zip(top, top[1:]):
            c = vec(0, 0.036, 0.004)
            k.linen.face([f.at(*(a + vec(0, -0.004, 0.004))), f.at(*(b + vec(0, -0.004, 0.004))), f.at(*(b + c)), f.at(*(a + c))], f.way(a[0], 0.3, 0.05), [(0, 0), (0.01, 0), (0.01, 0.03), (0, 0.03)])


def purse(k, f):
    """A belt with a bag and the keys of a house that stands in water."""
    belt = vec(0.085, 0.045, 0.024)
    old = None
    for j in range(13):
        a = 2 * pi * j / 12
        p = f.at(0.040 * sin(a), -0.21 - 0.21 * -cos(a), 0.010 + 0.006 * cos(a))
        if old is not None:
            k.beam(old, p, 0.005, 0.022, belt, up=f.x if abs((p - old) @ f.y) > abs((p - old) @ f.x) else f.z, m=k.hide, chip=0, ends=False)
        old = p
    k.tint(k.hide, belt * 1.4, 0.0)
    g = f.on(0.005, -0.60, 0.022)
    k.lathe(k.hide, g, [(0.0, 0.0), (0.045, 0.012), (0.056, 0.05), (0.046, 0.10), (0.020, 0.135), (0.026, 0.155), (0.0, 0.150)], 12)
    ring_of(k, g.at(0, 0.134, 0), g.x, g.z, 0.021, 0.0035, HEMP * 0.5, k.rope_batch, 9, 4)
    ring_of(k, f.at(-0.045, -0.455, 0.02), f.x, f.y, 0.022, 0.0028, IRON * 1.5, k.iron, 10, 4)
    for j, (x, long) in enumerate(((-0.060, 0.11), (-0.045, 0.085), (-0.032, 0.10))):
        g = f.on(x, -0.476, 0.022 + 0.004 * j, roll=(x + 0.045) * 420)
        ring_of(k, g.at(0, -0.010, 0), g.x, g.y, 0.011, 0.0026, IRON * 1.7, k.iron, 8, 4)
        k.pole(g.at(0, -0.021, 0), g.at(0, -long, 0), 0.0032, IRON * 1.7, k.iron, 5, 1.0)
        slab(k, g, (0.0, 0.022), (-long, -long + 0.020), (-0.002, 0.002), IRON * 1.7, m=k.iron, chip=0)


def little_boat(k, f, s=1.0):
    """A river boat as long as an arm, cut from one piece and rigged with thread. It hangs there for him to come home."""
    n, rows = 9, 15
    p = np.zeros((rows, n, 3))
    for i, t in enumerate(np.linspace(-1, 1, rows)):
        wide = 0.085 * (1 - abs(t) ** 2.6) + 0.006
        keel, rise = -0.085 * (1 - 0.45 * abs(t) ** 3), 0.050 * abs(t) ** 2.4
        for j, e in enumerate(np.linspace(-1, 1, n)):
            a = e * pi / 2
            p[i, j] = (0.36 * t, rise + keel * cos(a) ** 0.65, wide * np.sign(e) * abs(sin(a)) ** 0.8)
    p *= s
    wood = W(vec(0.20, 0.118, 0.062))
    side = 1 if ways_of(p)[rows // 2, n // 2][1] < 0 else -1
    k.tint(k.oak, wood, 0.0)
    lay(k.oak, f, p, lambda i, j: (j * 0.02, i * 0.05), side)
    k.tint(k.oak, wood * 0.55, 0.0)
    lay(k.oak, f, p * vec(0.985, 1, 0.90) + vec(0, 0.006, 0), lambda i, j: (j * 0.02, i * 0.05), -side)
    for j in (0, n - 1):
        for i in range(rows - 1):
            k.beam(f.at(*p[i, j]), f.at(*p[i + 1, j]), 0.008, 0.010, W(RUSSET * 1.3), chip=0, ends=False, spread=0.02)
    for x in (-0.20, 0.0, 0.18):
        half_ = 0.085 * (1 - abs(x / 0.36) ** 2.6) * s
        k.beam(f.at(x, -0.010, -half_), f.at(x, -0.010, half_), 0.022, 0.006, wood * 1.2, chip=0)
    mast = f.at(0.06, 0.30 * s, 0)
    k.pole(f.at(0.06, -0.07, 0), mast, 0.006, wood * 1.2, n=6)
    yard = [f.at(-0.02, 0.255, -0.15), f.at(0.14, 0.255, 0.15)]
    k.pole(*yard, 0.004, wood * 1.2, n=5)
    k.tint(k.linen, PALE * 0.75, 0.02)
    for j in range(7):
        t0, t1 = j / 7, (j + 1) / 7
        a, b = yard[0] + (yard[1] - yard[0]) * t0, yard[0] + (yard[1] - yard[0]) * t1
        k.pole(a - UP * 0.010, b - UP * 0.010, 0.011 * (0.9 + 0.3 * sin(j * 2.1)), PALE * 0.75, k.linen, 7, 1.0, ends=j in (0, 6))
    for q in (p[0, n // 2], p[-1, n // 2], p[4, 0], p[4, -1], p[10, 0], p[10, -1]):
        k.pole(f.at(*(q + vec(0, 0.004, 0))) if abs(q[0]) < 0.3 else f.at(q[0], q[1] + 0.05, q[2]), mast, 0.0012, HEMP * 0.6, k.rope_batch, 3, 1.0, ends=False)


# ------------------------------------------------------------------------------------------------- along the northern wall
def dresser(r):
    """A cupboard with a shelf over it: the pewter that was her mother's, and what one washes with."""
    k, q = r.k, r.k.r
    f = place(10.18, 0, 21.21)
    wide, deep, high = 1.18, 0.43, 0.92
    wood = W(WALNUT * 1.3)
    for x in (0.0, wide - 0.055):
        for z in (0.0, deep - 0.055):
            slab(k, f, (x, x + 0.055), (0.0, high - 0.03), (z, z + 0.055), wood, chip=0.006)
    panels(k, f.on(0, 0, deep), (0.055, wide - 0.055), (0.34, high - 0.03), 3, wood, rail=0.05, folds=2)
    for x, s in ((0.0, -90), (wide, 90)):
        panels(k, f.on(x, 0, 0, turn=s), *(((-deep + 0.055, -0.055), (0.34, high - 0.03)) if s > 0 else ((0.055, deep - 0.055), (0.34, high - 0.03))), 1, wood, rail=0.045, folds=3)
    for a, b in ((0.0, 0.5), (0.5, 1.0)):
        slab(k, f, (-0.03, wide + 0.03), (high - 0.03, high), ((deep + 0.03) * a, (deep + 0.03) * b - 0.002), wood * 1.1, chip=0.007, grain=0)
        slab(k, f, (0.02, wide - 0.02), (0.115, 0.145), (deep * a + 0.01, deep * b - 0.01), wood * 0.85, chip=0.005, grain=0)
    k.plain(k.oak, f, (0.02, wide - 0.02), (0.33, 0.345), (0.01, deep - 0.02), wood * 0.5, skip="ulrbf")
    k.plain(k.oak, f, (0.04, wide - 0.04), (0.0, 0.36), (0.004, 0.02), wood * 0.5, skip="ulrbd")
    # Two doors among the three panels: hinges, and a latch.
    for x in (0.13, wide - 0.13):
        for y in (0.44, high - 0.15):
            slab(k, f, (x - 0.06, x + 0.06), (y - 0.011, y + 0.011), (deep - 0.002, deep + 0.004), IRON * 1.2, m=k.iron, chip=0, grain=0)
    ring_of(k, f.at(wide * 0.36, 0.62, deep + 0.008), f.x, f.y, 0.020, 0.0035, IRON * 1.4, k.iron, 9, 4)
    ring_of(k, f.at(wide * 0.64, 0.62, deep + 0.008), f.x, f.y, 0.020, 0.0035, IRON * 1.4, k.iron, 9, 4)
    k.solid(f, (0, wide), (0, deep), (0, high))
    # Below stand a kettle, a crock and a pail; on top the basin with its ewer.
    copper_kettle(k, f.on(0.30, 0.145, 0.22, turn=30))
    crock(k, f.on(0.66, 0.145, 0.21), 0.088, 0.155, SALT * 0.75)
    crock(k, f.on(0.92, 0.145, 0.23), 0.075, 0.125, CLAY * 1.3)
    t = f.on(0, high, 0)
    k.tint(k.brass, LATTEN, 0.0)
    k.lathe(k.brass, t.on(0.80, 0.0, 0.245), [(0.0, 0.003), (0.10, 0.0), (0.135, 0.040), (0.170, 0.058), (0.172, 0.063), (0.134, 0.047), (0.098, 0.008), (0.0, 0.006)], 20)
    k.tint(k.pewter, vec(0.14, 0.165, 0.165), 0.0)
    k.lathe(k.pewter, t.on(0.80, 0.0, 0.245), [(0.116, 0.026), (0.0, 0.026)], 16)
    ewer(k, t.on(0.53, 0.0, 0.18, turn=40))
    folded(k, t.on(0.20, 0.0, 0.25, turn=6), 0.30, 0.23, 4, (PALE * 1.05, PALE * 0.92))
    # A comb of box with teeth on both sides, and a mirror of tin no larger than a hand.
    g = t.on(1.02, 0.0, 0.33, turn=-28)
    wood2 = W(vec(0.46, 0.33, 0.17))
    slab(k, g, (-0.048, 0.048), (0.0, 0.007), (-0.007, 0.007), wood2, chip=0.001)
    for x in np.linspace(-0.045, 0.045, 15):
        for s in (-1, 1):
            k.tint(k.oak, wood2, 0.05)
            k.oak.face([g.at(x - 0.0019, 0.005, s * 0.006), g.at(x + 0.0019, 0.005, s * 0.006), g.at(x + 0.0008, 0.004, s * 0.030), g.at(x - 0.0008, 0.004, s * 0.030)], g.y, [(0, 0), (0.004, 0), (0.004, 0.02), (0, 0.02)])
    g = t.on(1.05, 0.088, 0.07, pitch=78)
    turned(k, g, [(0.0, -0.010), (0.086, -0.010), (0.090, 0.0), (0.084, 0.008), (0.066, 0.004)], W(vec(0.17, 0.085, 0.04)), 20)
    k.tint(k.pewter, vec(0.42, 0.42, 0.40), 0.0)
    k.lathe(k.pewter, g, [(0.067, 0.003), (0.045, 0.011), (0.022, 0.015), (0.0, 0.016)], 20)
    # Two shelves on the wall with a rail before the plates.
    for y, n in ((1.33, 4), (1.70, 0)):
        slab(k, f, (-0.02, wide + 0.02), (y - 0.022, y), (0.0, 0.175), wood * 0.95, chip=0.005, grain=0)
        for x in (0.02, wide - 0.02):
            slab(k, f, (x - 0.012, x + 0.012), (y - 0.19, y - 0.022), (0.0, 0.13), wood * 0.85, chip=0.004, grain=1)
    k.beam(f.at(0.0, 1.42, 0.160), f.at(wide, 1.42, 0.160), 0.010, 0.014, wood, chip=0.002)
    for x, rr, m, tone in ((0.17, 0.125, None, LEAD * 1.15), (0.455, 0.135, None, LEAD), (0.74, 0.115, k.glaze, vec(0.45, 0.33, 0.17)), (1.00, 0.110, None, LEAD * 1.1)):
        plate(k, f.on(x, 1.332 + rr * 0.985, 0.060, pitch=77), rr, tone, m)
    for x, kind in ((0.10, "jug"), (0.29, "beaker"), (0.38, "beaker"), (0.60, "box"), (0.86, "crock"), (1.06, "jug2")):
        g = f.on(x, 1.70, 0.09, turn=q.uniform(-40, 40))
        if kind == "beaker":
            beaker(k, g, 0.95, LEAD * q.uniform(0.8, 1.0))
        elif kind == "crock":
            crock(k, g, 0.070, 0.13, vec(0.36, 0.27, 0.15))
        elif kind == "box":
            turned(k, g, [(0.0, 0.0), (0.082, 0.0), (0.082, 0.062), (0.088, 0.063), (0.088, 0.088), (0.0, 0.090)], W(vec(0.34, 0.22, 0.12)), 18)
        else:
            jug_of(k, g, 0.72 if kind == "jug" else 0.82, SALT * (0.9 if kind == "jug" else 1.15), n=10)
    # A towel on a roller at its side.
    w = place(11.50, 0, 21.24)
    k.pole(w.at(0.0, 1.38, 0.10), w.at(0.50, 1.38, 0.10), 0.020, W(WAINSCOT * 1.2), n=9, thin=1.0)
    for x in (0.0, 0.50):
        slab(k, w, (x - 0.012, x + 0.012), (1.33, 1.43), (-0.01, 0.13), W(WAINSCOT), chip=0.004)
    over_rail(k, k.towel, w.on(0, 0, 0.10), (0.05, 0.43), 1.38, 0.55, 0.72, lambda s, t: (s * 0.5, t * 0.5), vec(1.1, 1.06, 0.98), seed=1)


def copper_kettle(k, f):
    k.tint(k.brass, vec(0.62, 0.38, 0.30), 0.0)
    k.lathe(k.brass, f, [(0.0, 0.0), (0.085, 0.004), (0.118, 0.04), (0.120, 0.085), (0.095, 0.118), (0.102, 0.124), (0.088, 0.120), (0.0, 0.07)], 16)
    for s in (-1, 1):
        k.pole(f.at(s * 0.098, 0.115, 0), f.at(s * 0.108, 0.150, 0), 0.005, IRON, k.iron, 5, 1.0)
    old = None
    for j in range(9):
        a = pi * j / 8
        p = f.at(0.106 * cos(a), 0.148 - 0.01 * sin(a), 0.105 * sin(a))
        if old is not None:
            k.pole(old, p, 0.0045, IRON * 1.3, k.iron, 5, 1.0, ends=False)
        old = p


def bead(k, p, r, tone):
    """A bead of wood."""
    k.tint(k.clay, tone, 0.08)
    tip = [p + vec(*(r if e == j else 0 for e in range(3))) * s for j in range(3) for s in (1, -1)]
    for a in tip[:2]:
        for b in tip[2:4]:
            for c in tip[4:]:
                k.clay.face([a, b, c], a + b + c - 3 * p, [(0, 0)] * 3)


def crock(k, f, r, high, colour):
    k.tint(k.glaze, colour, 0.06)
    k.lathe(k.glaze, f, [(0.0, 0.0), (r * 0.70, 0.0), (r * 0.98, high * 0.42), (r, high * 0.62), (r * 0.80, high * 0.90), (r * 0.86, high), (r * 0.76, high), (r * 0.72, high * 0.85), (0.0, high * 0.7)], 14)


def ewer(k, f):
    k.tint(k.brass, LATTEN * 0.95, 0.0)
    k.lathe(k.brass, f, [(0.0, 0.0), (0.050, 0.0), (0.052, 0.010), (0.024, 0.032), (0.026, 0.045), (0.062, 0.085), (0.070, 0.120), (0.052, 0.165), (0.026, 0.195), (0.025, 0.225), (0.036, 0.245), (0.030, 0.246), (0.0, 0.21)], 14)
    handle(k, f.on(0, 0, 0, turn=180), 0.030, 0.105, 0.235, 0.060, 0.0065, LATTEN * 0.9, k.brass)
    old = f.at(0.058, 0.095, 0)
    for x, y in ((0.095, 0.115), (0.108, 0.160), (0.120, 0.205), (0.140, 0.222)):
        new = f.at(x, y, 0)
        k.pole(old, new, 0.0095, LATTEN * 0.9, k.brass, 7, 0.85, ends=x > 0.13)
        old = new


def folded(k, f, x, z, count, tones, m=None, thick=0.021):
    """Linen in a pile, each piece folded a little otherwise."""
    m = m or k.linen
    y = 0.0
    for j in range(count):
        a, b = x * k.r.uniform(0.92, 1.0) / 2, z * k.r.uniform(0.92, 1.0) / 2
        g = f.on(k.r.uniform(-0.008, 0.008), y, k.r.uniform(-0.008, 0.008), turn=k.r.uniform(-4, 4))
        h = thick * k.r.uniform(0.85, 1.2)
        k.tint(m, tones[j % len(tones)], 0.04)
        ring = [(0.0, 0.0), (0.5, 0.09), (0.82, 0.30), (0.5, 0.5), (0.82, 0.72), (0.5, 0.93), (0.0, 1.0)]
        corner = [(-a, -b), (a, -b), (a, b), (-a, b)]
        for s in range(4):
            (x0, z0), (x1, z1) = corner[s], corner[(s + 1) % 4]
            out = unit(vec((x0 + x1) / 2 / a, 0, (z0 + z1) / 2 / b))
            for (o0, h0), (o1, h1) in zip(ring, ring[1:]):
                c = lambda px, pz, o, e: g.at(px + np.sign(px) * 0.010 * (o - 0.8), h * e, pz + np.sign(pz) * 0.010 * (o - 0.8))
                m.face([c(x0, z0, o0, h0), c(x1, z1, o0, h0), c(x1, z1, o1, h1), c(x0, z0, o1, h1)], g.way(*(out + vec(0, h0 + h1 - 1, 0))), [(0, h0 * h), (0.25, h0 * h), (0.25, h1 * h), (0, h1 * h)])
        n = 4
        up = lambda s, t: h * (1.0 + 0.10 * sin(7 * s + j) * sin(6 * t + j))
        for p in range(n):
            for e in range(n):
                c = [((p + u) / n, (e + v) / n) for u, v in ((0, 0), (1, 0), (1, 1), (0, 1))]
                m.face([g.at((2 * s - 1) * (a - 0.008), up(s, t), (2 * t - 1) * (b - 0.008)) for s, t in c], g.y, [(s * x, t * z) for s, t in c])
        y += h * 0.97


def by_the_bed(r):
    """Between the bed and the northern wall: a shelf with Saint Maren and the light that burns before her all night, a stool, the pot."""
    k = r.k
    w = r.w["west"]
    x = w.at(21.86)
    f = w.f.on(x, 1.40, 0.0)
    wood = W(WALNUT * 1.3)
    slab(k, f, (-0.22, 0.22), (-0.024, 0.0), (0.0, 0.20), wood, chip=0.005, grain=0)
    for s in (-0.15, 0.15):
        slab(k, f, (s - 0.011, s + 0.011), (-0.16, -0.024), (0.0, 0.13), wood * 0.9, chip=0.004, grain=1)
    g = f.on(0.0, 0.0, 0.065, pitch=-6)
    k.plain(k.oak, g, (-0.125, 0.125), (0.0, 0.25), (-0.012, 0.0), wood, skip="f")
    k.saint.brush = vec(1.6, 1.55, 1.5)
    k.saint.face([g.at(x_, y_, 0.0015) for x_, y_ in ((-0.110, 0.015), (0.110, 0.015), (0.110, 0.235), (-0.110, 0.235))], g.z, [(0, 1), (1, 1), (1, 0), (0, 0)])
    for a, b in (((-0.118, 0.008), (0.118, 0.008)), ((-0.118, 0.242), (0.118, 0.242)), ((-0.118, 0.0), (-0.118, 0.25)), ((0.118, 0.0), (0.118, 0.25))):
        k.beam(g.at(*a, 0.006), g.at(*b, 0.006), 0.016, 0.018, W(vec(0.42, 0.27, 0.08)), up=g.z, chip=0.003)
    # A short thick candle in a bowl of water, behind a screen of pierced clay, as one has where there is straw.
    l = f.on(0.155, 0.0, 0.125)
    k.tint(k.glaze, CLAY * 1.5, 0.0)
    k.lathe(k.glaze, l, [(0.0, 0.0), (0.040, 0.0), (0.050, 0.022), (0.052, 0.030), (0.044, 0.030), (0.0, 0.014)], 12)
    k.tint(k.wax, vec(0.85, 0.70, 0.42), 0.0)
    k.lathe(k.wax, l, [(0.021, 0.012), (0.020, 0.052), (0.014, 0.050), (0.0, 0.046)], 9)
    flame(r.evening, l.on(0, 0.056, 0), 80_000)
    # Her beads, on a nail below.
    c = f.at(-0.10, -0.030, 0.145)
    old = None
    for j in range(20):
        a = 2 * pi * j / 20
        p = c + f.way(0.030 * sin(a) + 0.006 * sin(3 * a), -0.088 + 0.088 * cos(a), 0.0)
        bead(k, p, 0.0062 if j % 5 else 0.0085, vec(0.16, 0.055, 0.032) if j % 5 else vec(0.42, 0.30, 0.15))
    tassel(k, c - UP * 0.178, -UP, vec(0.30, 0.07, 0.045), 0.05)
    # Dry willow behind her, from Palm Sunday.
    for j in range(5):
        a = l.at(-0.30 + 0.012 * j, 0.0, -0.075)
        b = a + f.way(-0.05 - 0.02 * j + 0.05 * (j % 2), 0.26 + 0.03 * (j % 3), 0.01 * j)
        k.pole(a, b, 0.0022, W(vec(0.16, 0.10, 0.055)), n=4, thin=0.6)
        for e in range(5):
            p = a + (b - a) * (0.35 + 0.13 * e)
            k.pole(p, p + f.way(0.006 * (-1) ** e, 0.011, 0.004), 0.0038, vec(0.42, 0.38, 0.29), k.wool, 5, 0.5)
    # A low stool with a cup and a beaker, and what one needs in the night below the bed.
    g = place(9.50, 0, 22.17, 10)
    tripod(k, g, 0.47, 0.145)
    beaker(k, g.on(0.05, 0.47, -0.02), 0.85, LEAD * 0.9)
    stick(r, g.on(-0.055, 0.47, 0.03), 170_000, 0.05, s=0.8)
    f = place(9.98, 0, 24.22)
    k.tint(k.glaze, vec(0.34, 0.235, 0.12), 0.0)
    k.lathe(k.glaze, f, [(0.0, 0.0), (0.075, 0.0), (0.108, 0.05), (0.105, 0.11), (0.125, 0.135), (0.122, 0.142), (0.096, 0.115), (0.0, 0.02)], 18)
    handle(k, f.on(0, 0, 0, turn=-60), 0.100, 0.035, 0.115, 0.035, 0.008, vec(0.34, 0.235, 0.12), k.glaze)


def the_pole(r):
    """His pole, over the door. That is where it hangs in a house of boat people when he who had it is dead."""
    k = r.k
    a, b = P(10.0, 2.165, 21.345), P(14.45, 2.175, 21.335)
    k.pole(a, b, 0.023, W(vec(0.30, 0.215, 0.135)), n=9, thin=0.86)
    way = unit(b - a)
    k.pole(b - way * 0.01, b + way * 0.10, 0.021, IRON, k.iron, 8, 0.45)
    k.pole(b - way * 0.14, b + way * 0.0, 0.0225, IRON, k.iron, 8, 1.0)
    k.pole(b + way * 0.02, b + way * 0.06 + UP * 0.045, 0.008, IRON, k.iron, 6, 0.6)
    turned_ = (b - a) @ way
    for t in (0.14, 0.52, 0.86):
        p = a + (b - a) * t
        for s in (-0.008, 0.008):
            old = None
            for j in range(9):
                e = 2 * pi * j / 8
                q = p + way * s + HOUSE.way(0, 0.028 * cos(e), 0.028 * sin(e))
                if old is not None:
                    k.pole(old, q, 0.0045, HEMP * 0.6, k.rope_batch, 4, 1.0, ends=False)
                old = q
        k.pole(p + UP * 0.028, p + UP * 0.05 + HOUSE.way(0, 0, -0.07), 0.0045, HEMP * 0.6, k.rope_batch, 4, 1.0, ends=False)
        k.pole(p + UP * 0.045 + HOUSE.way(0, 0, -0.13), p + UP * 0.055 + HOUSE.way(0, 0, -0.05), 0.007, IRON, k.iron, 5, 1.0)


# ------------------------------------------------------------------------------------------------- the corners by the window
def spinning(r):
    """A great wheel would not go up the stair. This is the small one, with its distaff, and wool in a basket."""
    k, q = r.k, r.k.r
    f = place(14.02, 0, 26.72, -72)
    wood = W(vec(0.20, 0.118, 0.060))
    # The bench on three legs, higher at the wheel.
    a, b = f.at(-0.36, 0.34, 0), f.at(0.38, 0.46, 0)
    k.beam(a, b, 0.15, 0.040, wood, chip=0.008)
    for s, t, z in ((-0.30, -0.42, 0.0), (0.28, 0.40, -0.17), (0.28, 0.40, 0.17)):
        y = 0.34 + 0.12 * (s + 0.36) / 0.74
        k.pole(f.at(t, 0, z), f.at(s, y, z * 0.3), 0.017, wood * 0.9, n=7, thin=1.1, ends=False)
    hub = f.at(0.20, 0.80, 0.0)
    for z in (-0.055, 0.055):
        k.pole(f.at(0.22, 0.42, z), f.at(0.20, 0.83, z), 0.014, wood, n=7, thin=0.9)
    rr, n = 0.29, 26
    for j in range(n):
        u, v = 2 * pi * j / n, 2 * pi * (j + 1) / n
        k.beam(hub + f.way(rr * cos(u), rr * sin(u), 0), hub + f.way(rr * cos(v), rr * sin(v), 0), 0.040, 0.026, wood * 1.1, up=f.way(cos((u + v) / 2), sin((u + v) / 2), 0), chip=0.004, ends=False, spread=0.04)
    for j in range(10):
        u = 2 * pi * j / 10 + 0.1
        k.pole(hub + f.way(0.03 * cos(u), 0.03 * sin(u), 0), hub + f.way(0.277 * cos(u), 0.277 * sin(u), 0), 0.0065, wood, n=6, thin=1.0, ends=False)
    k.pole(hub - f.z * 0.075, hub + f.z * 0.075, 0.010, IRON, k.iron, 6, 1.0)
    turned(k, f.on(0.20, 0.80, 0, pitch=90), [(0.0, -0.032), (0.030, -0.030), (0.038, 0.0), (0.030, 0.030), (0.0, 0.032)], wood, 10)
    # The spindle with its flyer, the band, and the distaff with flax on it.
    for z in (-0.07, 0.07):
        k.pole(f.at(-0.27, 0.36, z), f.at(-0.27, 0.62, z), 0.011, wood, n=7, thin=0.8)
    k.pole(f.at(-0.27, 0.56, -0.13), f.at(-0.27, 0.56, 0.11), 0.005, IRON * 1.3, k.iron, 5, 1.0)
    turned(k, f.on(-0.27, 0.56, 0, pitch=90), [(0.0, -0.050), (0.022, -0.048), (0.012, -0.040), (0.020, 0.0), (0.012, 0.040), (0.022, 0.048), (0.0, 0.050)], PALE * 0.8, 10, k.linen)
    for s in (-1, 1):
        k.pole(f.at(-0.27, 0.56 + s * 0.281 * 0.10, 0.06), hub + f.way(0.04, s * 0.303, 0.0), 0.0022, HEMP, k.rope_batch, 3, 1.0, ends=False)
    d = f.at(-0.34, 0.36, 0.04)
    top = f.at(-0.42, 1.06, 0.10)
    k.pole(d, top, 0.010, wood, n=7, thin=0.8)
    way = unit(top - d)
    g = HOUSE.on()
    g.o, g.y = top - way * 0.25, way
    g.x = unit(np.cross(way, vec(0, 0, 1)))
    g.z = np.cross(g.x, way)
    k.tint(k.straw, vec(0.36, 0.285, 0.175), 0.0)
    n = 14
    p = np.zeros((n, 9, 3))
    for i in range(n):
        a = 2 * pi * i / n
        for j, (d_, h) in enumerate(((0.014, 0.0), (0.036, 0.02), (0.050, 0.06), (0.054, 0.11), (0.049, 0.16), (0.040, 0.205), (0.026, 0.24), (0.014, 0.268), (0.003, 0.285))):
            e = d_ * (1 + 0.13 * sin(5 * a + 9 * h) + 0.10 * sin(3 * a - 20 * h + 1))
            p[i, j] = (e * cos(a), h + 0.006 * sin(4 * a), e * sin(a))
    lay(k.straw, g, p, lambda i, j: (i * 0.03, j * 0.035), outward(p), wrap=True)
    for y in (0.07, 0.15):
        ring_of(k, g.at(0, y, 0), g.x, g.z, 0.051, 0.0035, MADDER, k.wool, 10, 4)
    k.pole(g.at(0.03, 0.03, 0.02), f.at(-0.27, 0.56, 0.11), 0.0015, PALE, k.linen, 3, 1.0, ends=False)
    k.solid(f, (-0.42, 0.50), (-0.17, 0.17), (0, 1.0))
    # Where she sits at it, and the basket.
    tripod(k, place(13.42, 0, 26.35), 0.44, 0.16)
    b = place(14.52, 0, 26.02)
    round_basket(k, b, 0.19, 0.22, vec(1.0, 0.95, 0.85))
    for j in range(13):
        a_, d_ = q.uniform(0, 2 * pi), 0.13 * q.random() ** 0.5
        tone = (vec(0.50, 0.43, 0.32), vec(0.30, 0.20, 0.12), vec(0.44, 0.36, 0.26))[j % 3]
        k.tint(k.wool, tone, 0.1)
        s = q.uniform(0.045, 0.065)
        k.lathe(k.wool, b.on(d_ * cos(a_), 0.15 + 0.05 * (1 - d_ / 0.13) + 0.02 * (j % 3), d_ * sin(a_), pitch=q.uniform(-50, 50), roll=q.uniform(-50, 50)), [(0.0, -s * 0.8), (s * 0.75, -s * 0.5), (s, 0.0), (s * 0.75, s * 0.5), (0.0, s * 0.8)], 9)
    k.drum(b, 0.18, (0, 0.24))


def from_home(r):
    """What stands in the corner until the water goes down: a hamper, a chest with a bundle on it, a rolled bed, a pan, a cradle."""
    k, q = r.k, r.k.r
    f = place(9.58, 0, 27.12, 4)
    hamper(k, f, 0.74, 0.48, 0.42, vec(0.95, 0.9, 0.82))
    for s in (-0.20, 0.20):
        for a, b in (((s, 0.0, 0.258), (s, 0.445, 0.262)), ((s, 0.463, 0.262), (s, 0.475, -0.20))):
            k.beam(f.at(*a), f.at(*b), 0.022, 0.004, vec(0.10, 0.055, 0.03), up=f.x if False else (f.z if a[1] < 0.1 else f.y), m=k.hide, chip=0, ends=False)
    # A bundle knotted in a cloth.
    b = f.on(-0.10, 0.455, -0.02)
    n, rows = 20, 10
    p = np.zeros((n, rows, 3))
    for i in range(n):
        a = 2 * pi * i / n
        for j in range(rows):
            t = j / (rows - 1)
            e = np.interp(t, (0, 0.08, 0.25, 0.5, 0.72, 0.86, 1.0), (0.08, 0.19, 0.235, 0.215, 0.12, 0.040, 0.030))
            fold = 1 + 0.10 * sin(5 * a + 2 * t) * min(1, t * 2) + 0.16 * sin(9 * a) * max(0, t - 0.5)
            p[i, j] = (e * 1.15 * fold * cos(a), 0.27 * t ** 0.85 + 0.01 * sin(3 * a), e * 0.85 * fold * sin(a))
    k.tint(k.linen, vec(0.34, 0.27, 0.18), 0.0)
    lay(k.linen, b, p, lambda i, j: (i * 0.06, j * 0.04), outward(p), wrap=True, tones=grooves(p, outward(p), 1, 12.0, True))
    for j in range(4):
        a = 2 * pi * j / 4 + 0.5
        tip = b.at(0.13 * cos(a), 0.315 + 0.03 * sin(3 * a), 0.11 * sin(a))
        s = b.at(0.02 * cos(a), 0.265, 0.02 * sin(a))
        w_ = b.way(-sin(a), 0, cos(a)) * 0.045
        for e in (1, -1):
            k.tint(k.linen, vec(0.34, 0.27, 0.18), 0.03)
            k.linen.face([s, s + (tip - s) * 0.55 + w_ + UP * 0.012, tip, s + (tip - s) * 0.55 - w_ + UP * 0.012], UP * e, [(0, 0), (0.05, 0.06), (0, 0.13), (-0.05, 0.06)])
    # A feather bed, rolled and tied, stood on end in the corner.
    g = place(9.30, 0, 26.55, 30)
    n, rows = 20, 9
    p = np.zeros((n, rows, 3))
    for i in range(n):
        a = 2 * pi * i / n
        for j in range(rows):
            t = j / (rows - 1)
            e = 0.155 * (1 - 0.14 * (np.exp(-((t - 0.25) / 0.05) ** 2) + np.exp(-((t - 0.75) / 0.05) ** 2))) * (1 + 0.03 * sin(3 * a + 6 * t)) * min(1, 0.72 + 4 * t * (1 - t) * 1.2)
            p[i, j] = (e * cos(a) + 0.02 * t, 0.92 * t + 0.008 * sin(2 * a), e * sin(a))
    k.tint(k.linen, vec(0.50, 0.42, 0.30), 0.0)
    lay(k.tick, g, p, lambda i, j: (i * 0.05, j * 0.11), outward(p), wrap=True)
    # Its end, rolled like a snail.
    old = None
    for j in range(44):
        a = 2 * pi * j / 13
        d = 0.112 * (1 - j / 46)
        new = g.at(d * cos(a) + 0.02, 0.918 + 0.012 * (1 - d / 0.11), d * sin(a))
        if old is not None:
            k.pole(old, new, 0.017, vec(0.95, 0.92, 0.86), k.tick, 4, 1.0, ends=False, spread=0.02)
        old = new
    for y in (0.23, 0.69):
        ring_of(k, g.at(0.02 * y, y, 0), g.x, g.z, 0.139, 0.006, HEMP * 0.75, k.rope_batch, 16, 4)
    k.drum(g, 0.16, (0, 0.92))


def washing(r):
    """A rail on two feet by the fire, with what she has washed out in the basin: two stockings, a coif, and a cloth."""
    k = r.k
    f = place(12.30, 0, 24.36, 8)
    wood = W(vec(0.27, 0.18, 0.105))
    wide = 0.36
    for s in (-1, 1):
        k.pole(f.at(s * wide, 0.02, 0), f.at(s * wide, 0.96, 0), 0.014, wood, n=7, thin=0.92)
        slab(k, f, (s * wide - 0.022, s * wide + 0.022), (0.0, 0.040), (-0.16, 0.16), wood * 0.9, chip=0.006, grain=2)
        k.pole(f.at(s * wide, 0.20, 0), f.at(s * wide, 0.04, 0.12), 0.008, wood, n=5)
        k.pole(f.at(s * wide, 0.20, 0), f.at(s * wide, 0.04, -0.12), 0.008, wood, n=5)
    for y in (0.93, 0.52):
        k.pole(f.at(-wide - 0.03, y, 0), f.at(wide + 0.03, y, 0), 0.011, wood, n=7, thin=1.0)
    over_rail(k, k.linen, f, (-0.10, 0.30), 0.93, 0.26, 0.36, lambda s, t: (s * 0.40, t * 0.62), PALE * 1.05, r=0.013, n=9, wave=0.012, seed=3)
    for x, seed in ((-0.285, 4), (-0.185, 5)):
        stocking(k, f.on(x, 0.945, 0.0), vec(0.27, 0.215, 0.15) if seed == 4 else vec(0.25, 0.195, 0.135), seed)
    k.solid(f, (-wide - 0.03, wide + 0.03), (-0.10, 0.10), (0, 0.95))


def stocking(k, f, tone, seed):
    """Sewn of cloth and as long as the knee. It hangs over the rail by its top, with the foot down."""
    n, rows = 9, 12
    q = np.zeros((n, rows, 3))
    path = [(-0.10, -0.017, 0.046, 0.007), (0.000, -0.015, 0.046, 0.007), (0.018, 0.000, 0.046, 0.007), (0.0, 0.016, 0.046, 0.008), (-0.09, 0.019, 0.054, 0.013), (-0.19, 0.020, 0.050, 0.017), (-0.28, 0.021, 0.036, 0.016), (-0.345, 0.022, 0.029, 0.016), (-0.395, 0.028, 0.031, 0.022), (-0.430, 0.060, 0.031, 0.020), (-0.455, 0.105, 0.030, 0.017), (-0.470, 0.140, 0.013, 0.008)]
    line = np.array([(y, z) for y, z, _, _ in path])
    way = np.gradient(line, axis=0)
    way /= np.linalg.norm(way, axis=1, keepdims=True)
    for j, (y, z, a, b) in enumerate(path):
        for i in range(n):
            w = 2 * pi * i / n
            s = b * sin(w) + 0.003 * sin(3 * w + j)
            q[i, j] = (cos(w) * a * (1 + 0.06 * sin(9 * j + seed)) + 0.010 * sin(0.9 * j + seed * 2), y + way[j, 1] * s, z - way[j, 0] * s)
    k.tint(k.wool, tone, 0.0)
    out = outward(q)
    lay(k.wool, f, q, lambda i, j: (i * 0.02, j * 0.06), out, wrap=True, tones=grooves(q, out, 1, 12.0, True))


def sweeping(r):
    """Behind the door a besom of birch, and by the dresser the pail that she carries up full and down dirty."""
    k, q = r.k, r.k.r
    a, b = P(14.52, 0.42, 21.52), P(14.68, 1.42, 21.30)
    k.pole(a, b, 0.012, W(vec(0.34, 0.24, 0.145)), n=7, thin=0.9)
    way = unit(a - b)
    for j in range(15):
        e, d = 2 * pi * j / 15 * 2.4, 0.016 + 0.014 * (j % 3) / 2
        out = HOUSE.way(cos(e), 0, sin(e))
        s = a - way * 0.10 + out * d * 0.8
        foot = a + way * q.uniform(0.34, 0.42) + out * (d * 3.2)
        foot[1] = max(foot[1], 0.006)
        k.pole(s, foot, 0.0062, W(vec(0.135, 0.085, 0.050) * q.uniform(0.8, 1.3)), n=4, thin=0.35, ends=False)
    x, y = HOUSE.x, unit(np.cross(way, HOUSE.x))
    for t in (-0.06, 0.0, 0.07):
        ring_of(k, a + way * t, x, y, 0.036, 0.004, HEMP * 0.6, k.rope_batch, 9, 4)
    f = place(11.74, 0, 21.52)
    wood = W(vec(0.33, 0.235, 0.14))
    turned(k, f, [(0.0, 0.0), (0.105, 0.0), (0.128, 0.235), (0.116, 0.235), (0.098, 0.03), (0.0, 0.03)], wood, 16)
    for y_ in (0.055, 0.18):
        rr = 0.105 + 0.023 * y_ / 0.235
        turned(k, f, [(rr + 0.001, y_ - 0.012), (rr + 0.005, y_ - 0.010), (rr + 0.0065, y_ + 0.012), (rr + 0.002, y_ + 0.014)], W(vec(0.20, 0.135, 0.08)), 16)
    k.tint(k.clay, vec(0.11, 0.115, 0.10), 0.0)
    k.lathe(k.clay, f, [(0.112, 0.14), (0.0, 0.14)], 12)
    old = None
    for j in range(9):
        e = pi * j / 8
        p = f.at(0.126 * cos(e), 0.232 + 0.11 * sin(e), 0.02 + 0.05 * sin(e))
        if old is not None:
            k.pole(old, p, 0.006, HEMP * 0.7, k.rope_batch, 5, 1.0, ends=False)
        old = p
    k.drum(f, 0.12, (0, 0.24))
    # The frame with oiled linen that she sets in the window when it blows from the south.
    g = place(13.16, 0.0, 27.36, 180).on(0, 0, 0, pitch=-11)
    w, h = 0.98, 0.66
    for a_, b_, c, d in ((0, w, 0.0, 0.045), (0, w, h - 0.045, h), (0, 0.045, 0.045, h - 0.045), (w - 0.045, w, 0.045, h - 0.045)):
        slab(k, g, (a_, b_), (c, d), (-0.012, 0.012), W(vec(0.25, 0.165, 0.095)), chip=0.004)
    slab(k, g, (w / 2 - 0.014, w / 2 + 0.014), (0.045, h - 0.045), (-0.012, 0.006), W(vec(0.25, 0.165, 0.095)), chip=0.003)
    k.tint(k.linen, vec(0.50, 0.385, 0.215), 0.0)
    for s in (1, -1):
        k.linen.face([g.at(x_, y_, 0.007 * (s > 0) - 0.002) for x_, y_ in ((0.03, 0.03), (w - 0.03, 0.03), (w - 0.03, h - 0.03), (0.03, h - 0.03))], g.z * s, [(0, 0), (w, 0), (w, h), (0, h)])


def underfoot(r):
    """A mat of rushes by the bed, where one puts one's feet, and her shoes on it."""
    k = r.k
    f = place(10.42, 0, 24.86, 2)
    wide, deep = 1.55, 0.78
    n, m = 14, 7
    up = lambda x, z: 0.011 + 0.006 * max(0.0, float(noise([(x * 2.2, 0.0, z * 2.2)], 14)[0])) + 0.030 * max(0.0, (x - 0.55) / 0.25) ** 2 * max(0.0, (z - 0.15) / 0.25)
    for i in range(n):
        for j in range(m):
            k.mat.brush = vec(1.05, 1.0, 0.92)
            c = [(-wide / 2 + wide * (i + a) / n, -deep / 2 + deep * (j + b) / m) for a, b in ((0, 0), (1, 0), (1, 1), (0, 1))]
            k.mat.face([f.at(x, up(x, z), z) for x, z in c], f.y, [(z, x) for x, z in c])
    edge = [(-wide / 2, -deep / 2), (wide / 2, -deep / 2), (wide / 2, deep / 2), (-wide / 2, deep / 2)]
    for (a, b), (c, d) in zip(edge, edge[1:] + edge[:1]):
        for e in range(8):
            s, t = ((a + (c - a) * (e + w) / 8, b + (d - b) * (e + w) / 8) for w in (0, 1))
            k.pole(f.at(s[0], up(*s) - 0.003, s[1]), f.at(t[0], up(*t) - 0.003, t[1]), 0.009, vec(1.0, 0.92, 0.8), k.mat, 4, 1.0, ends=False)
    clogs(k, place(10.55, 0.014, 24.72, 168), 0.96, paint=vec(0.22, 0.13, 0.065))


# ------------------------------------------------------------------------------------------------- the room
def make(r):
    dress(r.always)
    dress(r.evening)
    k = r.k
    deck(r)
    r.joists(base=W(BEAM), boards=BEAM * 0.95)
    for side in r.w:
        r.hem(side)
        wainscot(r, side)
        r.posts(side, 2.1, W(BEAM * 1.1), wide=0.16, thick=0.10)
    r.doorways(W(BEAM))
    r.windows(W(BEAM * 1.2))
    the_bed(r)
    by_the_bed(r)
    by_the_window(r)
    window_things(r)
    brazier(r)
    cushioned_chest(r)
    painted_cloth(r)
    his_things(r)
    dresser(r)
    the_pole(r)
    spinning(r)
    from_home(r)
    underfoot(r)
    washing(r)
    sweeping(r)
    boat = place(13.62, 1.87, 25.72, 24)
    little_boat(k, boat)
    for x in (-0.27, 0.27):
        k.pole(boat.at(x, 0.03, 0), boat.at(x * 0.4, r.high - 0.17 - 1.87, 0), 0.002, HEMP * 0.7, k.rope_batch, 3, 1.0, ends=False)
    # Where people are: in the bed, in her chair, on the chest, at the wheel, by the window, before the dresser and by the fire.
    r.spot("lie", 10.95, 24.72, 180, (10.25, 23.35), 0.72)
    r.spot("sit", 10.55, 25.70, 90, (10.10, 26.58), 0.47)
    r.spot("sit", 13.95, 23.40, -90, (14.50, 23.40), 0.53)
    r.spot("work", 13.10, 26.50, 90, (13.42, 26.35), 0.44)
    r.spot("stand", 12.25, 26.95, 0)
    r.spot("stand", 10.80, 21.98, 180)
    r.spot("stand", 13.15, 24.75, -75)


# Where the eye is, where it looks, and the angle from top to bottom: U, height over the floor, V.
VIEWS = dict(
    bed=((12.70, 1.55, 24.90), (9.9, 0.85, 23.2), 62),
    pillow=((11.05, 1.50, 24.75), (9.5, 0.85, 23.3), 58),
    table=((12.10, 1.55, 25.75), (10.75, 0.72, 26.9), 55),
    work=((11.50, 1.35, 26.20), (10.85, 0.74, 26.45), 50),
    window=((12.15, 1.55, 25.7), (12.15, 1.0, 27.8), 62),
    chest=((12.75, 1.55, 23.2), (14.8, 1.0, 23.5), 70),
    his=((12.95, 1.5, 24.9), (14.7, 0.95, 25.5), 62),
    dresser=((10.9, 1.55, 22.5), (10.75, 1.0, 21.2), 75),
    fire=((12.9, 1.35, 24.25), (12.2, 0.25, 25.1), 50),
    wheel=((12.6, 1.5, 25.9), (14.3, 0.6, 26.9), 62),
    corner=((11.0, 1.55, 25.6), (9.4, 0.5, 27.0), 62),
    shelf=((10.35, 1.55, 21.95), (9.1, 1.35, 21.9), 60),
    lying=((9.75, 0.98, 23.4), (12.6, 1.35, 24.6), 75),
)
