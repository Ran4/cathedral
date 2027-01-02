"""The brown room of the Hungry Ox, the best that the house has. A skipper's widow rents it by the month when the Serle is high and stands in
her own house outside the wall, and she has taken with her what the water must not have.

The bed has the hangings of 1480: a tester on cords under the joists, and the curtain at its corner tied up in a bag. Her husband's pole
hangs over the door, as it does with the boat-families. His boots stand where they stood at home.

Cloth is let fall here over what bears it (`settle`), thread by thread, so that it lies as cloth does. That takes some seconds, and is
kept in the temporary directory until something of it changes.
"""
import hashlib
import tempfile
from contextlib import contextmanager
from math import cos, exp, hypot, pi, sin
from pathlib import Path

import numpy as np

import drape
from grain import ACROSS, HIGH
from grain import BROAD as STRIP
from loft import flame
from paint_brown import CELLS, GUTTER, SIDE, reflected
from shell import *  # noqa: F403

# ------------------------------------------------------------------------------------------------- what things are made of
for name, metres in dict(brlime=2.5, brcloth=1.0, brthing=1.0, brwood=1.0).items():
    pictures.add(name, metres)
own = lambda cell: pictures.picture(CELLS[cell][0])[CELLS[cell][2] + GUTTER:CELLS[cell][2] + CELLS[cell][4] - GUTTER, CELLS[cell][1] + GUTTER:CELLS[cell][1] + CELLS[cell][3] - GUTTER].mean((0, 1))
# The material, its small picture, and the tint: what a brush of one gives back on the whole. None is the picture as it is.
PATCHES = dict(
    rope=("cord", pictures.LINEN), cloth=("wool", pictures.CANVAS), clay=("clay", (1, 1, 1)), straw=("straw", (1, 1, 1)), wax=("rind", (0.8, 0.8, 0.8)), iron=("iron", (0.020, 0.0165, 0.0145)),
    wicker=("withy", None), wool=("wool", (1, 1, 1)), linen=("linen", (1, 1, 1)), holland=("linen", (1, 1, 1)), hide=("hide", (1, 1, 1)), glaze=("glaze", (1, 1, 1)), pewter=("room", (1, 1, 1)), crust=("crust", None), crumb=("crumb", None), curd=("curd", None),
    brass=("room", (0.50, 0.285, 0.085)), coal=("coal", None), mirror=("mirror", None), brocade=("brocade", None), cover=("cover", None), fleece=("fleece", None), towel=("towel", None), cushion=("cushion", None), hanging=("hanging", None),
    runner=("runner", None), tick=("tick", None), mat=("mat", None), ash=("ash", None), leaf=("leaf", (1, 1, 1)), saint=("saint", None), yarn=("yarn", (1, 1, 1)))
# `holland` is linen by another name: what is called that the bake takes for thin, and there it loses a piece of an edge now and then.
FIXED = {"towel", "cushion", "hanging", "saint", "runner", "coal", "mirror", "yarn"}
for name, (cell, tint) in PATCHES.items():
    pictures.KINDS[name] = (CELLS[cell][0], np.ones(3) if tint is None else np.asarray(tint, float) / own(cell))
    pictures.TILES[name] = 1.0
# All wood is of one picture with eight kinds side by side, as the one that the house has. `rail`, `river` and the rest are wood as well, and only the
# light in their corners is asked more or less closely. Each has the kinds that it is mostly of.
CLEFT, SAWN, GREY, PINE, SMOKED, SILVER, ASH, ELM = range(8)
# What things lie on is called as plaster is, `river` the floor and `daub` the table, for the bake looks there for every
# splinter that shows beside a foot, and else takes it away.
WOODS = dict(oak=(CLEFT, SILVER, CLEFT, SAWN), rail=(CLEFT,), river=(SAWN, SAWN, CLEFT, SAWN, PINE), walnut=(CLEFT,), top=(SAWN,), daub=(SAWN,))
for name in WOODS:
    pictures.KINDS[name] = ("brwood", vec(0.319, 0.247, 0.180) / pictures.even("brwood"))
# A kind is as light or dark as it is, but not by so much that a colour says nothing.
ALIKE = [(pictures.even("brwood") / half_.mean((0, 1))) ** 0.55 for half_ in np.split(pictures.picture("brwood"), 8, 1)]
pictures.KINDS["plaster"] = ("brlime", vec(0.390, 0.330, 0.244) / pictures.even("brlime"))
pictures.TILES.update({name: 1.0 for name in WOODS}, plaster=2.5)
# It is the best room in the house and has the light of the south, so one may see what there is.
# Little of what nobody sees where it comes from, and much near a flame: so there are pools of light, and things throw shadows.
TONE = dict(always=1.5, day=185.0, evening=2.3, glare=4.6, even=0.016, about=0.27)
# What the walls throw about: less than elsewhere, so that the corners far from the window are dim.
FILL = [((u, 1.3, v), 1_700) for u in (10.5, 13.4) for v in (22.8, 26.0)] + [((9.85, 1.45, 21.95), 1_050)]
# The longest side of a triangle when the light is worked out.
FINE = dict(oak=1.05, rail=0.55, walnut=1.25, river=0.34, top=0.20, daub=0.075, plaster=0.33)

# How much more than it was made for a cloth may differ from its true form.
COARSE = 1.8
W = on_oak  # A colour on wood, as a share of the light.
BROWN, TAWNY, RUSSET, PALE = vec(0.105, 0.052, 0.026), vec(0.235, 0.122, 0.055), vec(0.20, 0.070, 0.035), vec(0.60, 0.545, 0.43)
WAINSCOT, FLOOR, WALNUT, BEAM = vec(0.262, 0.190, 0.126), vec(0.39, 0.292, 0.196), vec(0.155, 0.086, 0.045), vec(0.172, 0.128, 0.092)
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
        self.gleam, self.loose, self.metal = gleam, loose, cell == "room" and not fixed
        _, x, y, w, h, *self.metres = CELLS[cell]
        self.low, self.size, self.fixed = np.array([x + GUTTER, y + GUTTER]) / SIDE, np.array([w - 2 * GUTTER, h - 2 * GUTTER]) / SIDE, fixed

    def face(self, points, normal, uv, normals=None, tones=None):
        uv = np.asarray(uv, float).reshape(-1, 2) / self.metres
        n = len(points)
        if self.metal:
            # One sees the room in it, as from the middle of the floor, and where it has been scoured least it is dull.
            p = np.stack(within(np.asarray(points, float)), 1)
            ways = np.repeat(unit(np.asarray(normal, float))[None], n, 0) if normals is None else np.array([unit(e) for e in normals])
            to = reflected(p, ways @ np.stack([HOUSE.x, HOUSE.y, HOUSE.z], 1), np.array((12.4, 1.55, 24.6)))
            worn = 0.80 + 0.40 * noise(np.asarray(points, float) * 31, 77)
            tones = (np.ones((n, 1)) if tones is None else np.asarray(tones, float).reshape(n, -1)) * worn[:, None] * np.ones((1, 3))
            super().face(points, normal, self.low + np.clip(to, 0, 1) * self.size, normals, tones)
            self.shift = np.zeros(2)
            return
        if self.gleam:
            p = np.asarray(points, float)
            ways = np.repeat(unit(np.asarray(normal, float))[None], n, 0) if normals is None else np.array([unit(e) for e in normals])
            half_ = [unit(unit(self.PANE - e) + unit(self.EYE - e)) for e in p]
            shine = np.array([max(0.0, a @ b) ** 26 for a, b in zip(ways, half_)])
            tones = (np.ones((n, 1)) if tones is None else np.asarray(tones, float).reshape(n, -1)) * (1 - 0.40 * self.gleam + 3.0 * self.gleam * shine)[:, None] * np.ones((1, 3))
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
        row = np.concatenate([uv, points, ways, np.ones((n, 3)) if tones is None else np.asarray(tones, float).reshape(n, -1) * np.ones((1, 3))], 1)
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
                        s = np.array(new) if len(new) > 2 else np.zeros((0, 11))
                        if not len(s):
                            break
                    if len(s):
                        out.append((s - np.eye(11)[axis] * cell))
            pieces = out
        for q in pieces:
            super().face(list(q[:, 2:5]), normal, self.low + np.clip(q[:, :2], 0, 1) * self.size, list(q[:, 5:8]) if normals is not None else None, list(q[:, 8:]) if tones is not None else None)
        self.shift = shift


class Plank(Marked):
    """Wood of the picture that the house has. It goes on for ever along the grain, and across it a board is laid where there is room in the
    strip of its kind. What is tinted at once is one piece."""

    def __init__(self, kit, usual):
        super().__init__(1.0, kit)
        self.usual = usual

    def face(self, points, normal, uv, normals=None, tones=None):
        uv = np.asarray(uv, float).reshape(-1, 2)
        shift, self.shift = self.shift, np.zeros(2)
        kind = self.usual[int(shift[0] * 997 % 1 * len(self.usual))]
        x, room_ = uv[:, 0] + shift[0], STRIP - 0.016
        lo, wide = x.min(), x.max() - x.min()
        x = (x - lo) * room_ / wide if wide > room_ else x - lo + min(lo % room_, room_ - wide)
        y = uv[:, 1] / HIGH + shift[1]
        tones = (np.ones((len(points), 1)) if tones is None else np.asarray(tones, float).reshape(len(points), -1)) * ALIKE[kind]
        super().face(points, normal, np.stack([(kind * STRIP + 0.008 + x) / ACROSS, y - np.floor(y.min())], 1), normals, tones)
        self.shift = shift


def joined(k, a, b, wide, high, base, up=UP, chip=0.014, m=None, spread=0.14, ends=True, cut=0.0):
    """A squared timber. Its edges are worn and paler, in its ends one sees across the years, and a long and heavy one was hewn by eye."""
    plain, m = super(type(k), k).beam, m or k.oak
    if not isinstance(m, Plank):
        return plain(a, b, wide, high, base, up=up, chip=chip, m=m, spread=spread, ends=ends, cut=cut)
    a, b = np.asarray(a, float), np.asarray(b, float)
    long = float(np.linalg.norm(b - a))
    if long < 1e-6:
        return
    hewn, first = m is k.oak and long > 1.2 and min(wide, high) > 0.07, len(m.p)
    plain(a, b, wide, high, base, up=up, chip=chip, m=m, spread=spread, ends=False, cut=min(cut or 0.95, 0.95) if hewn else cut)
    axis = (b - a) / long
    across = np.cross(axis, up)
    across = unit(across if np.linalg.norm(across) > 1e-3 else np.cross(axis, vec(0, 0, 1)))
    over = np.cross(across, axis)
    for i in range(first, len(m.p)):
        if abs(m.n[i] @ across) > 0.3 and abs(m.n[i] @ over) > 0.3:
            m.c[i] = m.c[i] * 1.20
    if ends:
        w, h, c = wide / 2, high / 2, min(chip, wide / 5, high / 5)
        ring = [(-w + c, -h), (w - c, -h), (w, -h + c), (w, h - c), (w - c, h), (-w + c, h), (-w, h - c), (-w, -h + c)] if c > 0 else [(-w, -h), (w, -h), (w, h), (-w, h)]
        brush, m.brush = m.brush, m.brush * 0.72
        for e, way in ((a, -axis), (b, axis)):
            m.face([e + across * x + over * y for x, y in ring], way, [(x, y * 0.12) for x, y in ring])
        m.brush = brush
    if hewn:
        p = np.array(m.p[first:])
        off = np.stack([noise(p * 1.9 + 31.7 * j, 41 + j) for j in range(3)], 1) * 0.0075
        m.p[first:] = list(p + off - (off @ axis)[:, None] * axis)


LOOSE = {"wool", "linen", "holland", "hide", "fleece", "clay", "ash", "iron", "glaze", "rope", "leaf", "wax", "straw", "crust", "crumb", "curd"}


@contextmanager
def made_of(k, *kinds):
    """What is made in here is of this wood, whatever it is made with."""
    was = {name: k.batches[name].usual for name in WOODS}
    for name in WOODS:
        k.batches[name].usual = kinds
    yield
    for name, usual in was.items():
        k.batches[name].usual = usual


def dress(k):
    whole = k.pole

    def pole(a, b, r, base, m=None, n=6, *rest, **more):
        return whole(a, b, r, base, m, min(n, 3 if r < 0.0036 else 4 if r < 0.0062 else 5 if r < 0.0095 else 6 if r < 0.014 else 8), *rest, **more)

    k.pole = pole
    k.beam = lambda *a, **more: joined(k, *a, **more)
    for name, usual in WOODS.items():
        k.batches[name] = Plank(k, usual)
    for name, (cell, _) in PATCHES.items():
        k.batches[name] = Patch(k, cell, name in FIXED, dict(glaze=0.6).get(name, 0.0), name in LOOSE)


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


def lay(m, f, p, uv, side=1, off=0.0, wrap=False, tones=None, only=None, skip=(1, 1), tol=0.0036):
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
        tol = tol * COARSE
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


def pressed(m, f, p, uv, side, off, at, radius, times):
    """The same cloth once more under what stands on it, in small pieces, so that its shadow begins at its foot and nothing is missing there."""
    n = ways_of(p) * side
    for i in range(p.shape[0] - 1):
        for j in range(p.shape[1] - 1):
            c = (p[i, j] + p[i + 1, j + 1]) / 2
            if hypot(c[0] - at[0], c[2] - at[1]) > radius:
                continue
            mixed = lambda g, a, b: (g[i, j] * (1 - a) + g[i + 1, j] * a) * (1 - b) + (g[i, j + 1] * (1 - a) + g[i + 1, j + 1] * a) * b
            for a in range(times):
                for b in range(times):
                    q = [((a + x) / times, (b + y) / times) for x, y in ((0, 0), (1, 0), (1, 1), (0, 1))]
                    ways = [f.way(*mixed(n, *e)) for e in q]
                    m.face([f.at(*(mixed(p, *e) + mixed(n, *e) * off)) for e in q], ways[0], [uv(i + e[0], j + e[1]) for e in q], ways)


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
    I, J = np.mgrid[0:n, 0:l]
    rim = np.minimum(np.minimum(I, n - 1 - I) / (n - 1), np.minimum(J, l - 1 - J) / (l - 1))
    soft_ = 1 - 0.30 * np.exp(-(rim / 0.05) ** 2) + 0.10 * np.sin(5.1 * I + 2.3 * J + 1) * np.exp(-((rim - 0.12) / 0.09) ** 2)
    small = np.array([[float(noise([(i * 0.55, 0.3, j * 0.33)], 46)[0]) + 0.6 * float(noise([(i * 0.9 + j * 0.45, 1.3, j * 0.8 - i * 0.5)], 47)[0]) for j in range(l)] for i in range(n)])
    front = front + ways_of(front) * way * (0.008 * small * np.minimum(1, rim / 0.1))[..., None]
    lay(m, f, front, uv, way, tol=0, tones=soft_ * grooves(front, way, 2, 9.0) * (0.80 + 0.26 * small))
    lay(other or m, f, back, uv if not fixed else (lambda i, j: (j / (l - 1) * size[1], i / (n - 1) * size[0])), 1 if (ways_of(back) * (back - front)).sum() > 0 else -1, tol=0)
    if piping is not None:
        edge = [front[i, 0] for i in range(n)] + [front[-1, j] for j in range(1, l)] + [front[i, -1] for i in range(n - 2, -1, -1)] + [front[0, j] for j in range(l - 2, -1, -1)]
        edge = [f.at(*q) for q in edge]
        edge = edge[::2] if len(edge) % 2 else [*edge[::2], edge[-1]]
        for a, b in zip(edge, edge[1:]):
            k.pole(a, b, 0.0045, piping, k.wool, 3, 1.0, ends=False, spread=0.02)


def patch_on(k, m, f, p, rows, cols, side, off, tone, uv):
    """A piece of something else, sewn on over a hole with stitches that one sees."""
    a, b = rows
    c, d = cols
    part = p[a:b + 1, c:d + 1]
    k.tint(m, tone, 0.0)
    lay(m, f, part, lambda i, j: uv(a + i, c + j), side, off, tol=0.0015)
    n = ways_of(p)[a:b + 1, c:d + 1] * side
    q = part + n * (off + 0.0012)
    to = np.stack([f.x, f.y, f.z])
    edge = [(0, j) for j in range(d - c)] + [(i, d - c) for i in range(b - a)] + [(b - a, j) for j in range(d - c, 0, -1)] + [(i, 0) for i in range(b - a, 0, -1)]
    k.tint(k.holland, PALE * 0.9, 0.0)
    for (i, j), (i1, j1) in zip(edge, edge[1:] + edge[:1]):
        for s in (0.25, 0.75):
            at, up = q[i, j] * (1 - s) + q[i1, j1] * s, unit(n[i, j])
            way = unit(q[i1, j1] - q[i, j])
            out = unit(np.cross(way, up) + way * 0.5)
            k.holland.face([f.o + e @ to for e in (at - out * 0.0052 - way * 0.0011, at + out * 0.0040 - way * 0.0011, at + out * 0.0040 + way * 0.0011, at - out * 0.0052 + way * 0.0011)], up @ to, [(0, 0), (0.01, 0), (0.01, 0.002), (0, 0.002)])


def tassel(k, p, way, tone, long=0.06):
    way = unit(np.asarray(way, float))
    k.pole(p, p + way * 0.014, 0.008, tone, k.wool, 6, 1.0)
    for j in range(4):
        a = 2 * pi * j / 4
        out = vec(cos(a), 0, sin(a)) * 0.006
        k.pole(p + way * 0.012 + out * 0.6, p + way * long + out * 1.3, 0.0038, tone * k.r.uniform(0.8, 1.15), k.wool, 3, 0.9, ends=False)


def drapes(m, f, x, top, foot, folds, colour, k, seed=0, amp=0.045, rows=6, per=9, flare=0.0, z=0.0, tol=0.0042):
    """A curtain on its rings, from `x[0]` to `x[1]`. Above it has many small folds, and below fewer and deeper ones, and no two are alike."""
    r = np.random.default_rng(900 + seed)
    n = folds * per + 1
    s = np.linspace(0, 1, n)

    def waves(count):
        wander = np.cumsum(np.r_[0, r.uniform(0.35, 1.65, count)])
        at = np.linspace(0, 1, count + 1)
        return np.interp(s, at, wander / wander[-1] * count) * 2 * pi, np.interp(s, at, r.uniform(0.30, 1.50, count + 1))

    (small, a0), (large, a1) = waves(folds), waves(max(1, round(folds * 0.62)))
    drift = r.uniform(0, 6, 4)
    bite = lambda v: np.sign(v) * np.abs(v) ** 0.95
    p, shade = np.zeros((n, rows, 3)), np.ones((n, rows))
    for j, t in enumerate(np.linspace(0, 1, rows)):
        b = min(1.0, t * 1.5) ** 1.3
        ph = large + 0.35 * np.sin(2.2 * t + drift[1] + 3 * s) * t
        deep = 0.60 * (1 - b) * a0 * bite(np.sin(small)) + (0.15 + 0.95 * b) * a1 * bite(np.sin(ph)) * min(1, 0.3 + 1.5 * t)
        middle = (x[0] + x[1]) / 2
        u = middle + (x[0] + (x[1] - x[0]) * s - middle) * (1 + flare * t) + 0.13 * amp * b * a1 * np.sin(2 * ph)
        shade[:, j] = np.clip(0.80 + 0.30 * deep, 0.50, 1.12)
        p[:, j] = np.stack([u + 0.012 * np.sin(5 * t + drift[2]) * t, top + (foot - top) * t + 0.003 * np.sin(ph) * t, z + amp * deep + 0.012 * np.sin(4 * t + drift[2]) * t], 1)
    step = np.r_[0, np.cumsum(np.linalg.norm(np.diff(p[:, rows // 2], axis=0), axis=1))]
    uv = lambda i, j: (step[i], -(foot - top) * j / (rows - 1))
    # In the bottom of a fold it is darker than the light knows of.
    k.tint(m, colour, 0.03)
    lay(m, f, p, uv, -1, 0.006, tones=shade, tol=tol)
    k.tint(m, colour * 0.92, 0.03)
    lay(m, f, p, uv, 1, 0.006, tones=1.60 - shade, tol=tol * 2)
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
            p[i, j] = (x[0] + (x[1] - x[0]) * (0.5 + (s - 0.5) * (1 - 0.06 * down)) + 0.01 * down * sin(a), y + h + 0.010 * (s - 0.5) * sin(b) * (1 if z > 0 else -1), z + np.sign(z) * (wave * down * (1 + sin(2 * pi * 1.7 * s + c) + 0.35 * sin(2 * pi * 3.4 * s + a))))
    for i in range(n):
        for j, (z, h) in enumerate(way):
            if h < 0:
                p[i, j, 2] += np.sign(z) * 0.020 * min(1.0, -h / 0.15) * min(1.0, 0.5 * min(i, n - 1 - i)) * float(noise([(i * 0.45 + seed, h * 5, 0.4 * (z > 0))], 45)[0])
    k.tint(m, tone, 0.0)
    for side in (1, -1):
        sense = 1 if ways_of(p)[n // 2, -2][2] * side > 0 else -1
        lay(m, f, p, lambda i, j: uv(i / (n - 1), run[j] / run[-1]), side, thin, tones=grooves(p, side, 1, 16.0) if sense > 0 else None)
    return p


# ------------------------------------------------------------------------------------------------- joinery
def slab(k, f, x, y, z, colour, m=None, chip=0.005, grain=None, spread=0.08):
    """A planed board with its edges broken."""
    size = vec(x[1] - x[0], y[1] - y[0], z[1] - z[0])
    axis = int(size.argmax()) if grain is None else grain
    c = vec((x[0] + x[1]) / 2, (y[0] + y[1]) / 2, (z[0] + z[1]) / 2)
    a, b = c.copy(), c.copy()
    a[axis] -= size[axis] / 2
    b[axis] += size[axis] / 2
    up = f.y if axis != 1 else f.z
    other = {0: (size[2], size[1]), 1: (size[0], size[2]), 2: (size[0], size[1])}[axis]
    k.beam(f.at(*a), f.at(*b), *other, colour, up=up, chip=chip, m=m or k.walnut, spread=spread)


def finer(batch, most, where):
    """Halve the long sides of its triangles until none is over `most`, where the light has small shadows to show."""
    while True:
        i, p = np.asarray(batch.i, int).reshape(-1, 3), np.asarray(batch.p, float)
        t = p[i]
        long = np.linalg.norm(t - np.roll(t, -1, 1), axis=2)
        cut = (long.max(1) > most) & where(t.mean(1), np.asarray(batch.n, float)[i[:, 0]])
        if not cut.any():
            return
        left = [list(x) for x in i[~cut]]
        for (a, b, c), s in zip(i[cut], long[cut].argmax(1)):
            a, b, c = ((a, b, c), (b, c, a), (c, a, b))[s]
            new = len(batch.p)
            for name in ("p", "n", "uv", "c"):
                them = getattr(batch, name)
                them.append((np.asarray(them[a], float) + np.asarray(them[b], float)) / 2)
            left += [[a, new, c], [new, b, c]]
        batch.i[:] = left


def fitting(batch, size, where):
    """As `finer`, but how fine depends on the place, and no corner is left on the middle of a neighbour's side: a shadow would break there."""
    while True:
        i, p = np.asarray(batch.i, int).reshape(-1, 3), np.asarray(batch.p, float)
        t = p[i]
        these = where(t.mean(1), np.asarray(batch.n, float)[i[:, 0]])
        long = np.linalg.norm(t - np.roll(t, -1, 1), axis=2)
        there = {tuple(x) for x in np.round(p[np.unique(i[these])] * 500).astype(int).tolist()}
        halves = np.round((t + np.roll(t, -1, 1)) * 250).astype(int)
        cut = long.max(1) > size(t.mean(1))
        cut |= np.array([any(tuple(x) in there for x in h) for h in halves.tolist()]) & (long.max(1) > 0.05)
        cut &= these
        if not cut.any():
            return
        left = [list(x) for x in i[~cut]]
        for (a, b, c), s in zip(i[cut], long[cut].argmax(1)):
            a, b, c = ((a, b, c), (b, c, a), (c, a, b))[s]
            new = len(batch.p)
            for name in ("p", "n", "uv", "c"):
                them = getattr(batch, name)
                them.append((np.asarray(them[a], float) + np.asarray(them[b], float)) / 2)
            left += [[a, new, c], [new, b, c]]
        batch.i[:] = left


def within(p):
    """Where points lie in the house: U, the height, and V."""
    q = np.asarray(p, float) - HOUSE.o
    return q @ HOUSE.x, q @ HOUSE.y, q @ HOUSE.z


def evenly(batch, most, flames, shadows=()):
    """As fine as the light of the `flames` asks, with no corner left on the middle of a neighbour's side: there the light would break along
    a hard line. It is what `divide` in the bake would have asked for, so that it finds nothing to halve there and nothing to join.
    `shadows` are places where a small thing throws one: where, how far about, and how fine."""
    flames = np.asarray(flames, float)

    def near(p):
        size = np.clip(0.37 * np.min([np.linalg.norm(p - f, axis=-1) for f in flames], axis=0), 0.078, most * 0.98)
        for where, about, fine in shadows:
            size = np.minimum(size, fine + np.maximum(0.0, np.linalg.norm(p - where, axis=-1) - about))
        return size

    while True:
        i, p = np.asarray(batch.i, int).reshape(-1, 3), np.asarray(batch.p, float)
        t = p[i]
        long = np.linalg.norm(t - np.roll(t, -1, 1), axis=2)
        there = {tuple(x) for x in np.round(p * 500).astype(int).tolist()}
        halves = np.round((t + np.roll(t, -1, 1)) * 250).astype(int)
        high = np.linalg.norm(np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]), axis=1) / np.maximum(long.max(1), 1e-9)
        size = near(t.mean(1))
        cut = long.max(1) > np.where(high < 0.07, 2.5 * size, size)
        cut |= np.array([any(tuple(x) in there for x in h) for h in halves.tolist()]) & (long.max(1) > 0.06)
        if not cut.any():
            return
        left = [list(x) for x in i[~cut]]
        for (a, b, c), s in zip(i[cut], long[cut].argmax(1)):
            a, b, c = ((a, b, c), (b, c, a), (c, a, b))[s]
            new = len(batch.p)
            for name in ("p", "n", "uv", "c"):
                them = getattr(batch, name)
                them.append((np.asarray(them[a], float) + np.asarray(them[b], float)) / 2)
            left += [[a, new, c], [new, b, c]]
        batch.i[:] = left


def smudge(batch, most, much, where):
    """Darkens a surface that is there already. `much(p)` is how dark each place gets, 0 to 1."""
    if most:
        finer(batch, most, where)
    for j, p in enumerate(np.asarray(batch.p, float)):
        if where(p[None], np.asarray(batch.n[j], float)[None])[0]:
            batch.c[j] = np.asarray(batch.c[j], float) * np.array([*[1 - float(much(p))] * 3, *[1.0] * (len(batch.c[j]) - 3)])


def turned(k, f, rings, colour, n=10, m=None):
    k.tint(m or k.walnut, colour, 0.08)
    k.lathe(m or k.walnut, f, rings, n)


def linenfold(k, f, wide, high, colour, folds=3):
    """A panel carved as if linen were hung before it, with its folds. It stands on Y = 0, and its face is at Z = 0."""
    m = k.walnut
    shape = [(0.0, 0.42), (0.10, 0.62), (0.22, 1.0), (0.34, 0.80), (0.5, 0.42), (0.66, 0.80), (0.78, 1.0), (0.90, 0.62), (1.0, 0.42)]
    deep = 0.016
    k.tint(m, colour, 0.06)
    xs = [(0.0, 0.0), *[(j + s, d) for j in range(folds) for s, d in (shape[1 if not j else 0:] if j == folds - 1 else shape[1 if not j else 0:-1])]]
    xs = [*xs[:-1], (folds, 0.0)]
    edge = 0.045
    for (a, da), (b, db) in zip(xs, xs[1:]):
        x0, x1 = (-wide / 2 + 0.012 + (wide - 0.024) * v / folds for v in (a, b))
        cut = lambda d: edge * (0.45 + 0.9 * (1 - d))
        slope = f.way(-(db - da) * deep / max(x1 - x0, 1e-6), 0, 1)
        q = [f.at(x0, cut(da), da * deep), f.at(x1, cut(db), db * deep), f.at(x1, high - cut(db), db * deep), f.at(x0, high - cut(da), da * deep)]
        m.face(q, slope, [(x0, -cut(da)), (x1, -cut(db)), (x1, -high + cut(db)), (x0, -high + cut(da))])
        for y, s in ((0.0, -1), (high, 1)):
            e = [(x0, da), (x1, db)]
            m.face([f.at(x0, y - s * cut(da), da * deep), f.at(x1, y - s * cut(db), db * deep), f.at(x1, y - s * cut(db) * 0.55, 0), f.at(x0, y - s * cut(da) * 0.55, 0)], f.way(0, s, 1.2), [(x0, 0), (x1, 0), (x1, 0.03), (x0, 0.03)], tones=[1, 1, 0.8, 0.8])
    m.face([f.at(x, y, 0.0) for x, y in ((-wide / 2, 0), (wide / 2, 0), (wide / 2, high), (-wide / 2, high))], f.z, [(x, -y) for x, y in ((0, 0), (wide, 0), (wide, high), (0, high))], tones=[0.92] * 4)


def pegs(k, f, them, tone, r=0.0075):
    """The ends of the pins that hold a joint, a little proud of the wood and darker than it."""
    for x, y in them:
        k.tint(k.walnut, tone * k.r.uniform(0.45, 0.75), 0.0)
        a0 = k.r.uniform(0, 1)
        k.walnut.face([f.at(x + r * cos(t), y + r * sin(t), 0.0016) for t in np.linspace(a0, a0 + 2 * pi, 7)[:-1]], f.z, [(0, 0)] * 6)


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
            k.plain(k.walnut, g, (-wide / 2, wide / 2), (0, y[1] - y[0] - 2 * rail), (-0.01, 0.0), colour * 0.95, skip="lrudb")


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
            if q.random() < 0.40:
                k.tint(k.oak, W(tone * 0.6), 0.1)
                x = (a + b) / 2 + q.uniform(-0.02, 0.02)
                k.oak.face([f.at(x + 0.008 * cos(t), y + 0.008 * sin(t), z + 0.0012) for t in np.linspace(0, 2 * pi, 5)[:-1]], f.z, [(0, 0)] * 4)
    for a, b in r.clear(side, top - 0.02, top + 0.08):
        slab(k, f, (a, b), (top - 0.012, top + 0.050), (0.0, 0.040), W(WAINSCOT * 0.85), chip=0.010, grain=0, m=k.rail)
        slab(k, f, (a, b), (top + 0.050, top + 0.064), (0.0, 0.051), W(WAINSCOT * 0.75), chip=0, grain=0, m=k.rail)
    for a, b in r.clear(side, 0.0, 0.12):
        slab(k, f, (a, b), (-0.03, 0.115), (0.0, 0.040), W(WAINSCOT * 0.74), chip=0, grain=0, m=k.rail)
    k.batten(f, (0, r.high - 0.245), (w.long, r.high - 0.245), 0.15, W(BEAM * 1.05), thick=0.07, cut=1.4)
    # A line that the painter drew over the boards with a full brush and a loose hand, and then a thin one.
    y0 = top + 0.14
    lime = vec(0.70, 0.625, 0.49)
    for a, b in r.clear(side, y0 - 0.03, y0 + 0.08):
        n = max(1, round((b - a) / 0.20))
        wob = lambda x: 0.005 * sin(3.1 * x) + 0.003 * sin(9 * x + 1)
        for c, d, paint, dry in ((0.0, 0.034, vec(0.25, 0.085, 0.042), 0.46), (0.052, 0.059, vec(0.15, 0.095, 0.055), 0.45)):
            left = [min(1.0, max(0.0, 1.55 * abs(float(noise([((w.long * 7 + a + (b - a) * j / n) * 1.1, c * 90, len(side) * 3.0)], 31)[0])) ** 0.5 + 0.55 - dry)) for j in range(n + 1)]
            k.tint(k.clay, vec(1, 1, 1), 0.0)
            for j in range(n):
                x0, x1 = (a + (b - a) * (j + e) / n for e in (0, 1))
                thin, tone = [min(1, 0.25 + left[j + e] * 1.3) for e in (0, 1)], [lime * 0.9 * (1 - min(1, 0.35 + left[j + e])) + paint * min(1, 0.35 + left[j + e]) for e in (0, 1)]
                k.clay.face([f.at(x0, y0 + c + wob(x0), 0.0015), f.at(x1, y0 + c + wob(x1), 0.0015), f.at(x1, y0 + c + (d - c) * thin[1] + wob(x1) * 1.5, 0.0015), f.at(x0, y0 + c + (d - c) * thin[0] + wob(x0) * 1.5, 0.0015)], f.z, [(x0, c), (x1, c), (x1, d), (x0, d)], tones=[tone[0], tone[1], tone[1], tone[0]])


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
    s = max(0.0, 1 - near / 1.05)
    return 0.66 + 0.36 * s * s * (3 - 2 * s) + 0.16 * min(1.0, wall / 0.6)


def deck(r):
    """Floor boards as broad as the tree was. They are scoured with sand, and darkest where nobody gets at them."""
    k, q = r.k, r.k.r
    u0, u1, v0, v1 = r.spec.box
    m, a, slant = k.river, u0, 0.0
    bent = np.random.default_rng(88)
    while a < u1 - 0.01:
        b = a + q.uniform(0.21, 0.36)
        b = u1 if u1 - b < 0.16 else b
        slant_b = 0.0 if b == u1 else bent.uniform(-0.009, 0.009)
        at_ = lambda x, v, a=a, b=b, s0=slant, s1=slant_b: x + (s0 + (s1 - s0) * (x - a) / (b - a)) * (v - 24.4)
        cuts = [v0]
        while cuts[-1] < v1 - 1.2:
            cuts.append(min(v1, cuts[-1] + q.uniform(1.9, 3.6)))
        cuts[-1] = v1
        for c, d in zip(cuts, cuts[1:]):
            # One board is new.
            tone = FLOOR * q.uniform(0.82, 1.16) if not (a < 12.1 < b and c > 23.5) else vec(0.50, 0.375, 0.235)
            k.tint(m, W(tone), 0.06)
            y, g, e = -q.uniform(0.0, 0.005), q.uniform(0.0008, 0.0042), q.uniform(0.004, 0.009)
            tilt = q.uniform(-0.0025, 0.0025)
            n = max(1, round((d - c) / 0.55))
            shift = q.uniform(0, 1, 2)
            for j in range(n):
                v2, v3 = (c + g + (d - c - 2 * g) * (j + s) / n for s in (0, 1))
                t2, t3 = trodden((a + b) / 2, v2), trodden((a + b) / 2, v3)
                for x0, x1, h0, h1, way, w0, w1 in ((a + g, a + g + e, y - 0.005, y, (-0.6, 1, 0), 0.50, 0.80), (a + g + e, b - g - e, y - tilt, y + tilt, (0, 1, 0), 1, 1), (b - g - e, b - g, y, y - 0.005, (0.6, 1, 0), 0.80, 0.50)):
                    m.shift = shift
                    m.face([P(at_(x0, v2), h0, v2), P(at_(x1, v2), h1, v2), P(at_(x1, v3), h1, v3), P(at_(x0, v3), h0, v3)], HOUSE.way(*way), [(x0, -v2), (x1, -v2), (x1, -v3), (x0, -v3)], tones=[t2 * w0, t2 * w1, t3 * w1, t3 * w0])
            for v in (c + 0.06, d - 0.06):
                for u in (a + 0.05, b - 0.05):
                    if q.random() < 0.06:
                        continue
                    k.tint(k.iron, IRON * 2.2, 0.2)
                    k.iron.face([P(at_(u, v) + 0.0062 * cos(t), y + 0.0012, v + 0.0062 * sin(t)) for t in np.linspace(0, 2 * pi, 4)[:-1] + 7 * u], UP, [(0, 0)] * 3)
        a, slant = b, slant_b
    r.under(u0, u1, v0, v1, y=-0.010, colour=vec(0.060, 0.045, 0.032))
    # Where anything stands the light is asked for more often, so that its shadow begins at its foot.
    stand = [(place(BRAZIER[0], 0, BRAZIER[1], 25), 0.36, 0.30), (place(BRAZIER[0] + 0.56, 0, BRAZIER[1] + 0.22), 0.13, 0.13), (place(13.42, 0, 26.35), 0.16, 0.16)]
    stand += [(place((TABLE[0] + TABLE[1]) / 2, 0, v), (TABLE[1] - TABLE[0]) / 2 - 0.01, 0.045) for v in (TABLE[2] + 0.24, TABLE[3] - 0.24)]
    stand += [(place(12.30 + 0.36 * s * cos(0.14), 0, 24.36 - 0.36 * s * sin(0.14), 8), 0.022, 0.16) for s in (-1, 1)]
    stand += [(place((CHEST[0] + 14.80) / 2, 0, (CHEST[1] + CHEST[2]) / 2), (14.80 - CHEST[0]) / 2, (CHEST[2] - CHEST[1]) / 2), (place(BED[0] + LONG - 0.045, 0, BED[1] + 0.045), 0.045, 0.045), (place(BED[0] + LONG - 0.045, 0, BED[1] + BROAD - 0.045), 0.045, 0.045)]

    stand += [(place(BRAZIER[0] - 0.02, 0, BRAZIER[1] + 0.60, 158).on(0.19, 0, 0), 0.17, 0.07)]
    stand += [(place(14.56, 0, 25.38), 0.22, 0.43), (place(14.55, 0, 26.09), 0.15, 0.15)]

    def far(p):
        least = np.full(len(p), 9.0)
        for g, a, b in stand:
            x, z = np.abs((p - g.o) @ g.x) - a, np.abs((p - g.o) @ g.z) - b
            least = np.minimum(least, np.where((x < 0) & (z < 0), np.maximum(x, z), np.hypot(np.maximum(x, 0), np.maximum(z, 0))))
        return least

    fitting(k.river, lambda p: np.where(far(p) < -0.06, 0.42, 0.18 + 0.55 * np.maximum(0.0, far(p))).clip(0.18, 0.42), lambda p, n: n[:, 1] > 0.985)
    coals = P(BRAZIER[0] + 0.58, 0, BRAZIER[1] + 0.12)
    finer(k.river, 0.10, lambda p, n: (np.hypot(*(p - coals)[:, (0, 2)].T) < 0.31) & (n[:, 1] > 0.9))
    # No light gets in under the edge of a thing, and no broom either.
    smudge(k.river, 0, lambda p: 0.74 * exp(-max(0.0, float(far(p[None])[0])) / 0.060), lambda p, n: np.ones(len(p), bool))


# ------------------------------------------------------------------------------------------------- the bed
BED = (9.13, 22.50)
# The middle of her towel on the wall by the dresser.
TOWEL = (11.74, 1.40, 21.20)
LONG, BROAD, LIE = 2.20, 1.78, 0.70


def the_bed(r):
    k, q = r.k, r.k.r
    f = place(BED[0], 0, BED[1])
    wood = W(vec(0.196, 0.090, 0.043))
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
    core = box((0.10, 0.10, 0.045), (LONG - 0.10, LIE, BROAD - 0.045), 0.135)

    def feathers(p):
        far, way = core(p)
        return far - hump(p[:, 0], p[:, 2]) * np.clip((p[:, 1] - LIE + 0.2) / 0.15, 0, 1), way

    frame_ = [box((0.0, 0.0, -0.0), (LONG, 0.44, 0.06), 0.012), box((0.0, 0.0, BROAD - 0.06), (LONG, 0.44, BROAD), 0.012), box((LONG - 0.095, 0.0, 0.0), (LONG, 0.85, 0.09), 0.01), box((LONG - 0.095, 0.0, BROAD - 0.09), (LONG, 0.85, BROAD), 0.01)]
    # The under sheet, drawn tight over the feathers and tucked in.
    n, m = 11, 22
    p = np.zeros((n, m, 3))
    for i, s in enumerate(np.linspace(0.10, 1.15, n)):
        for j, t in enumerate(np.linspace(-1, 1, m)):
            # Flat on top, then round the edge of the bed and down its side.
            half_, r_, far = BROAD / 2 - 0.047, 0.135, abs(t) * 1.06
            e = max(0.0, far - (half_ - r_))
            a = min(pi / 2, e / r_)
            z = BROAD / 2 + np.sign(t) * (min(far, half_ - r_) + r_ * sin(a))
            y = LIE + float(hump(s, z)) * (1 - a / (pi / 2)) - r_ * (1 - cos(a)) - max(0.0, e - r_ * pi / 2)
            p[i, j] = (s, y + 0.011 * float(noise([(s * 9, 0.3, z * 7)], 5)[0]) + 0.007 * sin(27 * s + 16 * z + 2 * sin(7 * z)), z)
    k.tint(k.holland, PALE * 1.02, 0.02)
    lay(k.holland, f, p, lambda i, j: (j * 0.10, i * 0.105), -1, tones=grooves(p, -1, 1, 24.0), tol=0.0034)

    # The coverlet with the upper sheet turned down over it. She got up on the side of the table, and there more of it is turned back.
    n, m = 37, 53
    du, dz = 1.66 / (n - 1), 2.62 / (m - 1)
    i_, j_ = np.meshgrid(np.arange(n), np.linspace(-1, 1, m), indexing="ij")
    # Its corners are round, as they are where a cloth is tucked in, and its edge was never drawn with a ruler.
    wide = 1.31 - 0.26 * (1 - np.sqrt(1 - np.clip((i_ - (n - 8)) / 7, 0, 1) ** 2))
    z = BROAD / 2 + j_ * wide
    left = 1 - i_ / (n - 1)
    x = 0.44 + du * i_ + (0.014 * np.sin(2 * pi * (z / 0.9 + 0.2)) + 0.007 * np.sin(2 * pi * z / 0.37)) * left
    flat_ = np.stack([x, np.zeros_like(x), z], 2).reshape(-1, 3)
    its_uv = np.stack([z, x], 2)
    p = np.stack([x, np.full_like(x, LIE + 0.07), z], 2)
    # It is tucked in at the foot, and by the wall.
    held = [(n - 1) * m + j for j in range(m) if abs(z[-1, j] - BROAD / 2) < 0.76]
    p[-1, [e - (n - 1) * m for e in held], 1] = LIE - 0.02
    groups = [(a, b, np.linalg.norm(flat_[a] - flat_[b], axis=1), s) for a, b, _, s in weave(np.arange(n * m).reshape(n, m), du, dz, 0.035, 0.12)]
    q_ = settle("coverlet", p, groups, [feathers, *frame_, half((0, 0.012, 0), (0, 1, 0)), half((LONG - 0.10, 0, 0), (-1, 0, 0))], held=held, thick=0.014, steps=150, rounds=10, rub=0.45)
    # Where it hangs free it goes in and out, and more so the farther down.
    hangs = np.clip((LIE - 0.06 - q_[..., 1]) / 0.36, 0, 1)
    fold_ = 0.6 * np.sin(2 * pi * q_[..., 0] / 0.31 + 0.8) + 0.4 * np.sin(2 * pi * q_[..., 0] / 0.53 + 2.1) + 0.5
    q_[..., 2] += np.sign(j_) * 0.030 * hangs * fold_ * np.clip((LONG - 0.12 - q_[..., 0]) / 0.12, 0, 1)
    over_ = -ways_of(q_)

    def upon(g, i, j):
        i = min(max(i, 0), n - 1)
        a = min(int(i), n - 2)
        return g[a, j] * (1 - i + a) + g[a + 1, j] * (i - a)

    # Where the fold goes, and how broad the sheet lies.
    far_ = its_uv[6, :, 0]
    s_ = np.clip((far_ - 0.50) / 1.15, 0, 1)
    s_ = s_ * s_ * (3 - 2 * s_)
    line = (0.065 + 0.15 * s_ + 0.010 * np.sin(6 * far_) + 0.004 * np.sin(21 * far_ + 1)) / du
    broad = (0.27 + 0.05 * s_ + 0.014 * np.sin(4.3 * far_ + 2) + 0.003 * np.sin(17 * far_)) / du
    A, r_ = 33, 0.0085
    blanket, its = np.zeros((A, m, 3)), np.zeros((A, m, 2))
    for j in range(m):
        for a in range(A):
            i = line[j] + (n - 1 - line[j]) * a / (A - 1)
            blanket[a, j], its[a, j] = upon(q_, i, j), upon(its_uv, i, j)
    uv = lambda i, j: tuple(its[i, j])
    shade = np.minimum(grooves(blanket, -1, much=7.0), grooves(blanket, -1, much=7.0, axis=1))
    k.tint(k.cover, vec(1.25, 1.2, 1.15), 0.0)
    lay(k.cover, f, blanket, uv, -1, 0.004, tones=shade, tol=0.0031)
    k.tint(k.holland, PALE * 0.9, 0.0)
    lay(k.holland, f, blanket, uv, 1, 0.004, only=lambda i, j: (j < 3 or j > m - 5) and i < A - 9)
    B = 11
    turned_, tu = np.zeros((B + 5, m + 2, 3)), np.zeros((B + 5, m + 2, 2))
    for c in range(m + 2):
        j = min(max(c - 1, 0), m - 1)
        edge_ = c in (0, m + 1)
        e, up = upon(q_, line[j], j), unit(upon(over_, line[j], j))
        to_ = unit(upon(q_, line[j] + 0.5, j) - e)
        for a in range(B + 5):
            if a < 4:
                w = (-90, -40, 10, 55)[a] * pi / 180
                turned_[a, c] = e + up * r_ * (1 + sin(w)) - to_ * r_ * cos(w)
                tu[a, c] = (far_[j], -0.012 * (4 - a))
                continue
            s = min(1.0, (a - 4) / (B - 1))
            i = line[j] + broad[j] * s + (0.10 if a == B + 4 else 0)
            x_ = (far_[j], s * broad[j] * du)
            high = r_ * 2 * (1 - 0.35 * s) + 0.012 * s * float(noise([(x_[1] * 5 + 2.5 * x_[0], 0.4, x_[0] * 7)], 21)[0]) + 0.0135 * sin(pi * min(1, s * 1.25)) * float(noise([(x_[1] * 9 + 5 * x_[0], 1.4, x_[0] * 19)], 22)[0])
            high = 0.003 if a == B + 4 or edge_ else max(0.007, high)
            turned_[a, c], tu[a, c] = upon(q_, i, j) + unit(upon(over_, i, j)) * high, x_
    # Where it hangs down it ends as it will, longer on the one side, and it waves.
    for a in range(B + 5):
        for side_ in (1, -1):
            row = turned_[a][::side_]
            tail = row[:8].copy()
            by = np.linspace(1, 0, 8) ** 1.5 * (0.095 + 0.030 * sin(0.42 * a + 1.5 * side_) + 0.012 * sin(1.3 * a))
            for c in range(7):
                way_ = tail[c + 1] - tail[c] if c else tail[2] - tail[1]
                row[c] = tail[c] + unit(way_) * by[c] + vec(0, 0, -side_ * 0.010 * sin(0.9 * a + c * 0.3) * (1 - c / 7))
    shade = np.minimum(grooves(turned_, -1, much=13.0), grooves(turned_, -1, much=13.0, axis=1))
    shade[-3] *= 0.86
    k.tint(k.holland, PALE * 1.08, 0.0)
    lay(k.holland, f, turned_, lambda i, j: tuple(tu[i, j]), -1, 0.0, tones=shade, tol=0.0042)
    # The blanket has been patched.
    uv = lambda i, j: tuple(its_uv[i, j])
    patch_on(k, k.wool, f, q_, (23, 27), (34, 39), -1, 0.008, vec(0.150, 0.125, 0.085), uv)
    patch_on(k, k.wool, f, q_, (19, 22), (20, 23), -1, 0.008, RUSSET * 1.25, uv)
    above, above2 = relief(blanket), relief(turned_[4:-1, 1:-1])

    # Her shawl, thrown down over the foot as she came in. It is broader than the place it lies on, and so it lies in folds.
    n, m = 23, 29
    a, b = np.meshgrid(np.linspace(-0.5, 0.5, n), np.linspace(-0.5, 0.5, m), indexing="ij")
    flat_ = np.stack([a * 0.84, b * 1.16], 2).reshape(-1, 2)
    wave_ = np.sin(2 * pi * (3.1 * a + 0.9 * b) + 0.7) * 0.040 + np.sin(2 * pi * (1.3 * b - 2.0 * a) + 2.0) * 0.030
    near_, far_2 = a * (0.60 + 0.16 * b) + 0.05 * np.sin(5 * b), b * 0.98
    p = np.stack([1.50 + near_ * 0.90 + far_2 * 0.42, LIE + 0.13 + wave_, 0.62 - near_ * 0.42 + far_2 * 0.90], 2)
    groups = [(i, j, np.linalg.norm(flat_[i] - flat_[j], axis=1), s) for i, j, _, s in weave(np.arange(n * m).reshape(n, m), 1.0, 1.0, 0.045, 0.12)]
    shawl = settle("shawl", p, groups, [feathers, *frame_, above, above2, half((LONG - 0.12, 0, 0), (-1, 0, 0))], thick=0.010, steps=150, rounds=10, rub=0.6)
    # The folds that stayed up in it: ridges that run slanting over it and die away, and creases between them.
    u, v = a * 0.84, b * 1.16
    for at_, lean, where, long_, high_ in ((-0.25, 0.30, -0.28, 0.34, 0.024), (-0.10, 0.12, 0.10, 0.50, 0.022), (0.08, 0.34, -0.05, 0.42, 0.027), (0.20, -0.10, 0.30, 0.30, 0.022), (0.30, 0.22, -0.30, 0.28, 0.018)):
        shawl[..., 1] += high_ * np.exp(-(((u - at_ - lean * v - 0.03 * np.sin(7 * v + 9 * at_)) / 0.046) ** 2)) * np.exp(-(((v - where) / long_) ** 2))
    shawl[..., 1] += 0.008 * np.array([noise(np.stack([row_u * 9, row_v * 7, 0 * row_u + 0.4], 1), 63) for row_u, row_v in zip(u, v)]) + 0.004
    tone = vec(0.118, 0.128, 0.142)
    shade = np.minimum(grooves(shawl, -1, 1, 9.0), grooves(shawl, -1, 1, 9.0, axis=1))
    for side_, much in ((-1, 1.0), (1, 0.8)):
        # Two stripes near each end, as it came from the loom.
        for lo, hi, by in ((0, 2, 1.0), (2, 3, 2.1), (3, 4, 1.0), (4, 5, 2.1), (5, m - 6, 1.0), (m - 6, m - 5, 2.1), (m - 5, m - 4, 1.0), (m - 4, m - 3, 2.1), (m - 3, m - 1, 1.0)):
            k.tint(k.wool, tone * by * (1.0 if by == 1.0 else vec(1.25, 1.05, 0.80)), 0.0)
            lay(k.wool, f, shawl[:, lo:hi + 1], lambda i, j, lo=lo: (i * 0.038, (j + lo) * 0.041), side_, 0.0025, tones=shade[:, lo:hi + 1] * much, tol=0.0015)
    r_ = np.random.default_rng(9)
    k.tint(k.wool, tone * 1.15, 0.0)
    for j, way_ in ((0, shawl[:, 0] - shawl[:, 1]), (m - 1, shawl[:, -1] - shawl[:, -2])):
        for i in range(n - 1):
            for e in (0.17, 0.50, 0.83):
                a, to_ = shawl[i, j] * (1 - e) + shawl[i + 1, j] * e, unit(way_[i])
                c = a + to_ * r_.uniform(0.024, 0.036) + vec(r_.uniform(-0.011, 0.011), -0.004, r_.uniform(-0.011, 0.011))
                w_ = unit(shawl[i + 1, j] - shawl[i, j]) * 0.0030
                k.wool.face([f.at(*(a - w_)), f.at(*(a + w_)), f.at(*c)], f.y, [(0, 0), (0.008, 0), (0.004, 0.04)])

    # A bolster as long as the bed is broad, and two pillows. One has still the head in it.
    top = half((0, LIE + 0.0, 0), (0, 1, 0))
    board = half((0.085, 0, 0), (1, 0, 0))
    lay_ = lambda pitch, yaw=0.0: np.array([[cos(pitch) * cos(yaw), sin(pitch), cos(pitch) * sin(yaw)], [-sin(pitch) * cos(yaw), cos(pitch), -sin(pitch) * sin(yaw)], [-sin(yaw), 0, cos(yaw)]])
    # The bolster is a sack as long as the bed is broad, with its ends gathered, and dented where the pillows lie.
    n, rows = 14, 18
    p = np.zeros((n, rows, 3))
    for j, t in enumerate(np.r_[-0.03, 0.0, 0.015, np.linspace(0.05, 0.95, rows - 6), 0.985, 1.0, 1.03]):
        e = np.interp(t, (-0.03, 0.0, 0.015, 0.05, 0.10, 0.90, 0.95, 0.985, 1.0, 1.03), (0.030, 0.022, 0.060, 0.088, 0.102, 0.102, 0.090, 0.060, 0.022, 0.032))
        for i in range(n):
            a = 2 * pi * i / n
            s = e * (1 + 0.035 * sin(3 * a + 5 * t) + 0.05 * sin(7 * a + 2) * (abs(t - 0.5) > 0.42) + 0.03 * sin(31 * t + 2 * a))
            p[i, j] = (0.235 + s * 1.12 * cos(a), LIE - 0.012 + e * 0.80 + s * 0.86 * sin(a) - 0.012 * np.exp(-((t - 0.30) / 0.12) ** 2), 0.085 + (BROAD - 0.17) * t)
    k.tint(k.holland, PALE * 0.95, 0.0)
    lay(k.holland, f, p, lambda i, j: (i * 0.045, j * 0.085), outward(p), wrap=True, tones=grooves(p, outward(p), 1, 12.0, True, 1))
    roll = rod((0.235, LIE + 0.065, 0.1), (0.235, LIE + 0.065, BROAD - 0.1), 0.095)
    for j, (z, yaw, full, pitch, s) in enumerate(((0.50, 0.10, 0.044, -0.62, 1), (1.24, -0.16, 0.038, -0.42, 1))):
        them = cushion_of("pillow", 0.48, 0.66, full, [feathers, board, roll, above, above2], (0.34 + 0.04 * j, LIE + 0.27, z), lay_(pitch, yaw), n=13, seed=11 + j, steps=190)
        if j:
            # Where the head lay.
            a, b = np.meshgrid(np.linspace(-1, 1, them[0].shape[0]), np.linspace(-1, 1, them[0].shape[1]), indexing="ij")
            them[0][:] -= ways_of(them[0]) * np.sign((ways_of(them[0]) * (them[0] - them[1])).sum()) * (0.045 * np.exp(-((a + 0.05) / 0.42) ** 2 - ((b - 0.12) / 0.36) ** 2))[..., None]
        k.tint(k.holland, PALE * (1.12 if j == 0 else 1.05), 0.0)
        bag(k, k.holland, f, them)

    # The tester: a frame on cords under the joists, with a cloth in it that has sunk.
    hang, lo = 2.095, 0.03
    for z in (0.045, BROAD - 0.045):
        pegs(k, f.on(LONG, 0, z, turn=90), ((-0.012, 0.79), (0.014, 0.765), (-0.014, 0.245), (0.012, 0.215)), wood)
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
        k.pole(a, b, 0.0085, HEMP * 1.15, k.rope_batch, 5, 1.0, ends=False)
        for s in (-0.007, 0.007):
            c = f.at(x + s, hang, z)
            for e in range(5):
                u, v = (2 * pi * (e + w) / 5 for w in (0, 1))
                k.pole(c + f.way(0, 0.031 * cos(u), 0.031 * sin(u)), c + f.way(0, 0.031 * cos(v), 0.031 * sin(v)), 0.005, HEMP * 0.7, k.rope_batch, 3, 1.0, ends=False)
    # A short curtain round its edge, with a fringe.
    wool = TAWNY
    o, c_ = 0.062, 0.028
    way = [(x0, z1 + o, 0, 1)]
    way += [(x0 + (x1 + o - c_ - x0) * s, z1 + o, 0, 1) for s in np.linspace(0, 1, 45)[1:]]
    way += [(x1 + o - c_ + c_ * sin(a), z1 + o - c_ + c_ * cos(a), sin(a), cos(a)) for a in (pi / 6, pi / 3, pi / 2)]
    way += [(x1 + o, z1 + o - c_ + (z0 - z1 - 2 * o + 2 * c_) * s, 1, 0) for s in np.linspace(0, 1, 37)[1:]]
    way += [(x1 + o - c_ + c_ * cos(a), z0 - o + c_ - c_ * sin(a), cos(a), -sin(a)) for a in (pi / 6, pi / 3, pi / 2)]
    way += [(x1 + o - c_ + (x0 - x1 - o + c_) * s, z0 - o, 0, -1) for s in np.linspace(0, 1, 45)[1:]]
    way = np.array(way)
    run = np.r_[0, np.cumsum(np.hypot(*np.diff(way[:, :2], axis=0).T))]
    r_ = np.random.default_rng(77)
    # Wide and lazy folds: it is thick stuff, and there is not much of it.
    beat = np.interp(run, np.linspace(0, run[-1], 21), np.cumsum(np.r_[0, r_.uniform(0.45, 1.55, 20)])) * 2 * pi
    size_ = np.interp(run, np.linspace(0, run[-1], 21), r_.uniform(0.25, 1.35, 21))
    for at_ in (LONG + 0.02, LONG + 0.02 + BROAD + 0.1):
        size_ = size_ * (1 - 0.5 * np.exp(-((run - at_) / 0.06) ** 2))
    p = np.zeros((len(way), 4, 3))
    for j, t in enumerate((0.0, 0.5, 0.86, 1.0)):
        out = 0.006 + 0.034 * (0.20 + 0.80 * t) * size_ * np.sin(beat + 0.4 * t)
        out = np.maximum(out, -0.018)
        p[:, j] = np.stack([way[:, 0] + way[:, 2] * out, hang + 0.029 - 0.011 * np.abs(np.sin(pi * run / 0.43)) * (1 - 0.4 * t) - (0.222 + 0.008 * np.sin(run * 1.7) + 0.006 * np.sin(run * 4.1 + 1)) * t, way[:, 1] + way[:, 3] * out], 1)
    band = p[:, 2:] + np.array([[0, 0.008, 0], [0, 0, 0]])
    side = 1 if ways_of(p)[25, 1][2] > 0 else -1
    shade = np.repeat(np.clip(0.84 + 0.27 * size_ * np.sin(beat + 0.3), 0.55, 1.1)[:, None], 4, 1)
    for s, tones in ((side, shade), (-side, 1.5 - shade)):
        k.tint(k.wool, wool * 1.06, 0.0)
        lay(k.wool, f, p[:, :3], lambda i, j: (run[i], 0.225 * (0.0, 0.5, 0.86)[j]), s, 0.004, tones=tones[:, :3], tol=0.0042 if s == side else 0.016)
        # Along the lower edge a band of the red stuff that her sleeves were once.
        k.tint(k.wool, RUSSET * 1.5, 0.0)
        lay(k.wool, f, band, lambda i, j: (run[i], 0.04 * j), s, 0.0085, tones=tones[:, 2:], tol=0.0042 if s == side else 0.016)
    # The cloth behind the head.
    back = f.on(0.030, 0, BROAD + 0.052, turn=90)
    n, m = 20, 7
    p = np.zeros((n, m, 3))
    for i, s in enumerate(np.linspace(0, 1, n)):
        for j, t in enumerate(np.linspace(0, 1, m)):
            p[i, j] = ((BROAD + 0.104) * s, hang - 0.01 - 0.868 * t, 0.027 + 0.008 * sin(17 * s + 1.2 * t) * (0.4 + 0.6 * t) + 0.004 * sin(31 * s + 2))
    k.tint(k.brocade, vec(1.55, 1.5, 1.4), 0.0)
    lay(k.brocade, back, p, lambda i, j: (i * 1.74 / 19, 0.868 * j / 6.0), -1)
    # The curtains. Towards the door it is half drawn, by the table it is pushed back, and the third is tied up in a bag.
    for z, from_ in ((z0, 0.68), (z1, 0.44)):
        k.pole(f.at(from_, hang - 0.045, z), f.at(x1 - 0.03, hang - 0.045, z), 0.007, IRON, k.iron, 6, 1.0)
    k.pole(f.at(x1, hang - 0.045, z0 + 0.03), f.at(x1, hang - 0.045, z1 - 0.03), 0.007, IRON, k.iron, 6, 1.0)
    low = 0.13
    for g, span, folds, seed in ((f.on(0, 0, z0), (0.07, 0.66), 7, 1), (f.on(0, 0, z1), (0.07, 0.42), 5, 2)):
        drapes(k.wool, g, span, hang - 0.021, low, folds, wool, k, seed=seed, amp=0.031, rows=5, per=6, tol=0.0055, flare=0.08, z=-0.004 if seed == 1 else 0.004)
    gathered(k, f.on(x1 - 0.28, 0, z0 - 0.030), hang - 0.05, wool)


def gathered(k, f, top, colour):
    """The curtain that she opens in the morning: pushed to the corner, and taken together with a cord, so that the fire does not get at it.
    Wool as thick as this falls in few folds, and none of them like another."""
    n, r = 46, np.random.default_rng(63)
    ts = np.array((0.0, 0.05, 0.14, 0.26, 0.37, 0.44, 0.475, 0.51, 0.58, 0.68, 0.80, 0.91, 1.0))
    long = 1.60
    turn = np.linspace(0, 2 * pi, n + 1)[:-1]
    beat = np.interp(turn, np.linspace(0, 2 * pi, 10), np.r_[np.cumsum(np.r_[0, r.uniform(0.5, 1.5, 9)])])
    beat *= 2 * pi * 8 / (beat[-1] + (2 * pi - turn[-1]) / (2 * pi) * 9)
    size = 0.45 + 0.75 * np.abs(np.sin(1.5 * turn + 0.7)) * (0.7 + 0.3 * np.sin(4 * turn))
    p, shade = np.zeros((n, len(ts), 3)), np.ones((n, len(ts)))
    for j, t in enumerate(ts):
        wide = np.interp(t, (0, 0.14, 0.37, 0.475, 0.58, 0.8, 1.0), (0.235, 0.190, 0.100, 0.052, 0.088, 0.125, 0.145))
        deep = np.interp(t, (0, 0.14, 0.37, 0.475, 0.58, 0.8, 1.0), (0.030, 0.046, 0.060, 0.045, 0.066, 0.078, 0.085))
        v = np.sin(beat + 0.9 * np.sin(2.1 * t + 1) * (1 if t < 0.475 else 1.4))
        fold = size * np.interp(t, (0, 0.1, 0.42, 0.475, 0.55, 1.0), (0.45, 0.42, 0.28, 0.12, 0.26, 0.38)) * (np.sign(v) * np.abs(v) ** 0.75)
        shade[:, j] = np.clip(0.88 + 0.75 * fold, 0.38, 1.12)
        p[:, j] = np.stack([wide * (1 + 0.55 * fold) * np.cos(turn) + 0.012 * sin(3 * t), top - long * t - 0.018 * np.sin(turn * 2 + 1) * (t > 0.9), deep * (1 + 0.9 * fold) * np.sin(turn) - 0.012 * sin(4 * t)], 1)
    k.tint(k.wool, colour * 1.04, 0.0)
    lay(k.wool, f, p, lambda i, j: (i * 0.03, long * ts[j]), outward(p), wrap=True, tones=shade, tol=0.0045)
    k.tint(k.wool, colour * 0.25, 0.0)
    k.wool.face([f.at(*(e + vec(0, 0.02, 0))) for e in p[:, -1]], -UP, [(0, 0)] * n)
    for y in (0.468, 0.482):
        ring_of(k, f.at(0.012, top - long * y, -0.010), f.x * 1.12, f.z * 0.98, 0.056, 0.006, vec(0.40, 0.27, 0.13), k.rope_batch, 12, 4)
    a, b = f.at(0.03, top - long * 0.475, -0.060), f.at(0.045, top - long * 0.475 - 0.16, -0.085)
    k.pole(a, b, 0.0045, vec(0.40, 0.27, 0.13), k.rope_batch, 4, 1.0, ends=False)
    tassel(k, b, -UP, vec(0.40, 0.27, 0.13), 0.075)
    for j in range(8):
        ring_of(k, f.at(-0.21 + 0.060 * j, top + 0.005, 0.030), f.y, f.z, 0.016, 0.0024, IRON * 1.5, k.iron, 5, 3)


# ------------------------------------------------------------------------------------------------- small things
def ring_of(k, c, x, y, r, thick, colour, m, n=10, sides=4):
    for e in range(n):
        a, b = (c + x * r * cos(t) + y * r * sin(t) for t in (2 * pi * e / n, 2 * pi * (e + 1) / n))
        # Each goes a little into the next, so that no light comes between them.
        more = unit(b - a) * thick * 0.45
        k.pole(a - more, b + more, thick, colour, m, sides, 1.0, ends=False, spread=0.02)


def handle(k, f, r, low, high, out, thick, colour, m):
    """The ear of a jug."""
    old = None
    for j in range(10):
        a = -pi / 2 + pi * j / 9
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
    k.lathe(m, f, [(a * s, b * s) for a, b in ((0.0, 0.0), (0.036, 0.0), (0.037, 0.006), (0.031, 0.012), (0.034, 0.05), (0.041, 0.102), (0.0375, 0.102), (0.031, 0.04), (0.0, 0.035))], 16)
    if full is not None:
        k.tint(k.wax, full, 0.0)
        k.lathe(k.wax, f, [(0.036 * s, 0.072 * s), (0.0, 0.072 * s)], 12)


def plate(k, f, r, colour=LEAD, m=None, n=20):
    m = m or k.pewter
    k.tint(m, colour, 0.05)
    k.lathe(m, f, [(0.0, 0.0), (r * 0.60, 0.0), (r * 0.68, 0.010), (r, 0.018), (r * 0.985, 0.023), (r * 0.67, 0.014), (r * 0.58, 0.005), (0.0, 0.004)][2:], n)


def stick(zone, f, strong, high=0.15, lit=True, s=1.0, burnt=0.0, fine=False):
    """A candlestick of latten with its candle."""
    k = zone.always
    k.tint(k.brass, LATTEN, 0.0)
    for shape, n in ((((0.063, 0.0), (0.0650, 0.004), (0.0635, 0.0075), (0.054, 0.0105), (0.041, 0.014), (0.029, 0.020), (0.022, 0.0265), (0.019, 0.032)) if fine else ((0.063, 0.0), (0.0645, 0.007), (0.042, 0.016), (0.019, 0.030)), 20 if fine else 16),
                     (((0.019, 0.030), (0.0115, 0.046), (0.0115, 0.060), (0.0185, 0.068), (0.0205, 0.076), (0.0185, 0.084), (0.0115, 0.092), (0.0115, 0.118)), 16 if fine else 10),
                     (((0.0115, 0.118), (0.0375, 0.130), (0.0380, 0.135), (0.0165, 0.136)), 18 if fine else 14),
                     (((0.0165, 0.136), (0.0165, 0.152), (0.0, 0.152)), 12 if fine else 8)):
        k.lathe(k.brass, f, [(a * s, b * s) for a, b in shape], n)
    y = 0.150 * s
    tone = vec(0.80, 0.70, 0.48)
    # It is round, a little crooked, and has run on the side where the draught takes the flame. The run is part of it, and ends in a drop.
    n, seed = 14 if fine else 8, k.r.uniform(0, 6)
    ys = [e for e in ((0.0, 0.025, 0.06, 0.10) if fine else (0.0,)) if e < high - 0.034] + [high - 0.030, high - 0.016, high - 0.005, high]
    p = np.zeros((n, len(ys) + 2, 3))
    for i in range(n):
        a = 2 * pi * i / n
        for j, e in enumerate(ys):
            r_ = 0.0118 - 0.0008 * e / high + 0.0004 * sin(3 * a + 40 * e + seed)
            for way, low, much in ((0.9, 0.35 * high, 0.0040), (2.5, 0.62 * high, 0.0030), (4.6, 0.78 * high, 0.0026)):
                near = max(0.0, cos(a - way - seed)) ** 14
                r_ += near * much * (0.0 if e < low - 0.012 else 1.25 if e < low + 0.010 else 0.85)
            p[i, j] = (r_ * cos(a), e, r_ * sin(a))
        p[i, -2] = (0.0086 * cos(a), high - 0.0015, 0.0086 * sin(a))
        p[i, -1] = (0.0012 * cos(a), high - 0.0055, 0.0012 * sin(a))
    shade = np.array([1.30 + 2.6 * exp(-(high - e) / 0.040) for e in ys] + [3.9, 2.4]) if lit else np.array([1.0] * (len(ys) + 1) + [0.55])
    k.tint(k.wax, tone, 0.03)
    lay(k.wax, f.on(0, y, 0), p, lambda i, j: (i * 0.005, (list(ys) + [high, high])[j]), outward(p), wrap=True, tones=np.tile(shade, (n, 1)), tol=0)
    k.pole(f.at(0, y + high - 0.006, 0), f.at(0.0012, y + high + 0.004, 0.001), 0.0013, vec(0.3, 0.3, 0.3), k.iron, 4, 1.0)
    k.pole(f.at(0.0012, y + high + 0.004, 0.001), f.at(0.0045, y + high + 0.009, 0.002), 0.0011, vec(0.3, 0.3, 0.3), k.iron, 4, 1.0)
    if lit:
        flame(zone.evening, f.on(0, y + high + 0.004, 0), strong)


def tripod(k, f, high, r=0.155, colour=WALNUT):
    """A stool on three legs."""
    wood = W(colour * 1.25)
    turned(k, f, [(0.0, high - 0.040), (r * 0.94, high - 0.040), (r, high - 0.022), (r * 0.985, high - 0.004), (r * 0.95, high)], wood, 26)
    k.tint(k.walnut, wood, 0.0)
    edge = [(0.95 * r * cos(a), 0.95 * r * sin(a)) for a in np.linspace(0, 2 * pi, 27)[:-1]]
    k.walnut.face([f.at(x, high, z) for x, z in edge], f.y, edge)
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


def round_basket(k, f, r, high, colour=vec(1, 1, 1), ear=False, n=20):
    m = k.wicker
    k.tint(m, colour, 0.06)
    k.lathe(m, f, [(0.0, 0.004), (r * 0.74, 0.0), (r * 0.92, high * 0.4), (r, high * 0.92)], 16)
    k.lathe(m, f, [(r * 0.94, high * 0.92), (r * 0.86, high * 0.4), (r * 0.68, 0.014), (0.0, 0.014)], 16)
    k.tint(m, colour * vec(0.98, 0.93, 0.88), 0.0)
    k.lathe(m, f, [(r * 0.99, high * 0.87), (r * 1.05, high * 0.91), (r * 1.065, high * 0.96), (r * 1.02, high * 1.01), (r * 0.965, high * 1.01), (r * 0.925, high * 0.94)], n)
    if ear:
        old = None
        for j in range(11):
            a = pi * j / 10
            p = f.at(r * 0.97 * cos(a), high * 0.95 + r * 1.15 * sin(a), 0)
            if old is not None:
                k.pole(old, p, 0.010, colour, m, 6, 1.0, ends=False)
            old = p


def boot(k, f, s=1.0, colour=vec(0.150, 0.085, 0.044), fall=0.0, seed=0, low=False):
    """A turned shoe with a shaft over the ankle: one thin sole, a toe that runs out to a point, and a lace round it. The toe is along Z."""
    r = np.random.default_rng(40 + seed)
    n = 13
    # From the toe back along the foot, round the heel, and up. How far along, how high, how it leans, half its height and half its breadth.
    path = [(0.166, 0.014, 0, 0.006, 0.010), (0.150, 0.020, 0, 0.015, 0.027), (0.118, 0.028, 0, 0.025, 0.040), (0.078, 0.034, 3, 0.033, 0.045), (0.036, 0.044, 14, 0.044, 0.041), (0.002, 0.058, 32, 0.062, 0.037), (-0.022, 0.071, 50, 0.076, 0.036), (-0.032, 0.097, 68, 0.064, 0.038), (-0.036, 0.128, 82, 0.056, 0.042), (-0.038, 0.156, 88, 0.060, 0.049), (-0.038, 0.186, 90, 0.057, 0.048), (-0.040, 0.222, 90, 0.062, 0.054), (-0.042, 0.262, 92, 0.064, 0.057),
            # Over the edge, and down inside.
            (-0.042, 0.2665, 92, 0.0625, 0.0555), (-0.042, 0.264, 92, 0.060, 0.053), (-0.040, 0.215, 90, 0.056, 0.048), (-0.038, 0.140, 88, 0.050, 0.040)]
    if low:
        # A slipper: the opening goes from above the heel to over the instep.
        path = [*path[:5], (0.006, 0.050, 40, 0.056, 0.035), (-0.018, 0.058, 62, 0.066, 0.034), (-0.030, 0.070, 74, 0.060, 0.035)]
    rows = []
    for j, (z, y, a, high, wide) in enumerate(path):
        a = a * pi / 180
        loose = 0.0 if j < 7 else 0.05
        rows.append([(wide * cos(t) * (1 + loose * sin(2 * t + j)) + (0.005 * sin(min(j, 12) * 1.3 + seed) + 0.016 * ((min(j, 12) - 7) / 6) ** 2 * (-1) ** seed * (1.0 if j < 15 else 0.6 if j < 16 else 0.1) if j > 7 else 0), max(0.009, y + high * sin(t) * cos(a) + loose * 0.12 * sin(t * 2 + j * 1.7)), z + high * sin(t) * sin(a)) for t in np.linspace(0, 2 * pi, n + 1)[:-1]])
    p = np.array(rows).transpose(1, 0, 2) * s
    g = f.on(0, 0, 0)
    if fall:
        g = f.on(0, 0.046 * s, 0, roll=fall)
    side = outward(p)
    crease = np.array([1.05, 1.08, 1.05, 1.0, 0.85, 1.05, 1.0, 0.92, 0.80, 1.10, 0.76, 1.08, 1.0, 1.35, 0.80, 0.55, 0.35])[:p.shape[1]]
    k.tint(k.hide, colour, 0.0)
    lay(k.hide, g, p, lambda i, j: (i * 0.03, j * 0.025), side, wrap=True, tones=np.repeat(crease[None], n, 0) * (1 + 0.25 * np.sin(np.linspace(0, 2 * pi, n + 1)[:-1]))[:, None], tol=0)
    k.tint(k.hide, colour * 0.40, 0.0)
    if low:
        lay(k.hide, g, p[:, -4:], lambda i, j: (i * 0.03, j * 0.05), -side, 0.0032, wrap=True, tol=0)
    # The sole, a seam over the instep, and the lace with its knot.
    half_ = [(0.0, 0.178), (0.018, 0.158), (0.036, 0.120), (0.043, 0.080), (0.037, 0.035), (0.031, -0.010), (0.033, -0.055), (0.026, -0.082), (0.0, -0.092)]
    sole = half_ + [(-a, b) for a, b in half_[-2:0:-1]]
    k.tint(k.hide, colour * 0.75, 0.0)
    k.hide.face([g.at(a * s, 0.003, b * s) for a, b in sole], -g.y, [(a, b) for a, b in sole])
    for (a, b), (c, d) in zip(sole, sole[1:] + sole[:1]):
        k.hide.face([g.at(a * s * 1.04, 0.003, b * s), g.at(c * s * 1.04, 0.003, d * s), g.at(c * s * 0.96, 0.019 * s, d * s * 0.97), g.at(a * s * 0.96, 0.019 * s, b * s * 0.97)], g.way((a + c), 0, (b + d) - 0.05), [(0, 0), (0.05, 0), (0.05, 0.02), (0, 0.02)])
    if low:
        return
    for j in (8, 10):
        ring = [g.at(*(p[i % n, j] * vec(1.05, 1, 1) + vec(0, 0, 0.0030 * (1 if p[i % n, j, 2] > -0.04 else -1)))) for i in range(0, n + 1)]
        for a, b in zip(ring[:-1:2], [*ring[2::2], ring[0]]):
            k.pole(a, b, 0.0028, colour * 1.9, k.rope_batch, 3, 1.0, ends=False, spread=0.02)
    knot = p[1, 8] * vec(1.08, 1, 1)
    for dx, dz in ((0.012, 0.020), (0.022, -0.012)):
        k.pole(g.at(*knot), g.at(knot[0] + dx, knot[1] - 0.055 * (0.5 if fall else 1), knot[2] + dz), 0.0025, colour * 1.9, k.rope_batch, 4, 0.8)


def shutter(k, f, wide, high, colour):
    """A leaf of boards on two battens with a strap, hung inside the window. X goes away from its hinge and Z to the side that looks out when it is shut."""
    n = 3
    for j in range(n):
        slab(k, f, (wide * j / n + 0.002, wide * (j + 1) / n - 0.002), (0, high), (-0.011, 0.011), colour * k.r.uniform(0.88, 1.1), chip=0.004, grain=1)
    for y in (0.16, high - 0.16):
        slab(k, f, (0.02, wide - 0.02), (y - 0.045, y + 0.045), (0.011, 0.032), colour * 0.92, chip=0.006, grain=0)
        slab(k, f, (-0.01, wide * 0.8), (y - 0.014, y + 0.014), (-0.016, -0.011), IRON, m=k.iron, chip=0, grain=0)
        slab(k, f, (-0.01, wide * 0.8), (y - 0.014, y + 0.014), (0.032, 0.036), IRON, m=k.iron, chip=0, grain=0)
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
    wood = W(vec(0.225, 0.118, 0.056))
    for j in range(3):
        a, b = wide * j / 3, wide * (j + 1) / 3
        slab(k, f, (a + 0.0015, b - 0.0015), (TOP - 0.038, TOP - q.uniform(0, 0.0015)), (-q.uniform(0.0, 0.012), long + q.uniform(0.0, 0.010)), wood * q.uniform(0.9, 1.12), chip=0.007, grain=2, m=k.daub)
    finer(k.daub, 0.050, lambda p, n: (n[:, 1] > 0.9) & ((p - f.o) @ f.z < 0.92) & ((p - f.o) @ f.x > 0.30 - 0.2 * ((p - f.o) @ f.z > 0.60)))
    # They lie on two trestles, which a long bar holds together with a wedge through each end. It is hollow with heels.
    low = TOP - 0.038
    for z, s in ((0.24, -1), (long - 0.24, 1)):
        slab(k, f, (0.05, wide - 0.05), (low - 0.075, low), (z - 0.036, z + 0.036), wood * 0.72, chip=0.009, grain=0)
        slab(k, f, (0.01, wide - 0.01), (0.0, 0.065), (z - 0.045, z + 0.045), wood * 0.66, chip=0.014, grain=0)
        for x, e in ((0.17, -1), (wide - 0.17, 1)):
            # One of them is new, and it was oak that there was.
            leg_ = W(vec(0.215, 0.145, 0.085)) if e > 0 and s < 0 else wood * 0.74
            k.beam(f.at(x + 0.085 * e, 0.060, z), f.at(x, low - 0.070, z), 0.056, 0.058, leg_, up=f.z, chip=0.007, m=k.walnut, ends=False)
            g = f.on(0, 0, z + 0.029 * s, turn=0 if s > 0 else 180)
            pegs(k, g, (((x - 0.008) * s, low - 0.036), ((x + 0.014) * s, low - 0.050), ((x + 0.080 * e) * s, 0.040)), wood)
        slab(k, f, (0.13, wide - 0.13), (0.275, 0.365), (z - 0.018, z + 0.018), wood * 0.70, chip=0, grain=0)
        # The wedge.
        k.beam(f.at(wide / 2 - 0.020, 0.245, z + 0.036 * s), f.at(wide / 2 + 0.012, 0.420, z + 0.030 * s), 0.020, 0.034, W(vec(0.25, 0.165, 0.095)), up=f.z, chip=0.004, m=k.walnut)
    slab(k, f, (wide / 2 - 0.045, wide / 2 + 0.045), (0.300, 0.342), (0.14, long - 0.14), wood * 0.68, chip=0, grain=2)
    # A strap of iron where the new leg was split by a nail.
    slab(k, f, (wide - 0.155, wide - 0.088), (0.455, 0.485), (0.24 - 0.033, 0.24 + 0.033), IRON * 1.2, m=k.iron, chip=0.002, grain=0)
    k.solid(f, (0, wide), (0, long), (0, TOP))

    # A cloth over the far end, where she eats.
    n, m = 15, 40
    du, dz = 0.46 / (n - 1), 1.30 / (m - 1)
    board_ = box((-0.020, TOP - 0.07, -0.026), (wide + 0.020, TOP + 0.001, long + 0.026), 0.024)
    a, b = np.meshgrid(1.04 + du * (np.arange(n) - (n - 1) / 2), wide / 2 - 0.05 + dz * (np.arange(m) - (m - 1) / 2), indexing="ij")
    p = np.stack([b + 0.02 * (a - 1.02), TOP + 0.02 + 0.006 * np.sin(11 * b + 9 * a), 1.04 + (a - 1.04) * (1 - 0.05 * np.clip(np.abs(b - wide / 2) - wide / 2, 0, 0.1) * 10)], 2)
    cloth = settle("runner", p, weave(np.arange(n * m).reshape(n, m), du, dz, 0.03, 0.10), [board_], thick=0.0065, steps=130)
    hangs = np.clip((TOP - 0.02 - cloth[..., 1]) / 0.20, 0, 1)
    cloth[..., 0] += np.where(cloth[..., 0] < wide / 2, -1, 1) * 0.020 * hangs * (1 + np.sin(np.linspace(0, 9.5, n) + 0.8))[:, None]
    cloth[..., 2] += 0.010 * hangs * np.sin(np.linspace(0, 9.5, n) * 1.3)[:, None]
    k.tint(k.runner, vec(1.12, 1.08, 1.0), 0.0)
    uv = lambda i, j: (i / (n - 1), j / (m - 1))
    side = 1 if ways_of(cloth)[n // 2, m // 2][1] > 0 else -1
    lay(k.runner, f, cloth, uv, side, 0.001, skip=(2, 1), tones=grooves(cloth, side, 1, 9.0))
    for at_, radius, times in (((0.60, 1.19), 0.090, 2), ((0.19, 0.915), 0.066, 2), ((0.40, 0.98), 0.165, 1)):
        pressed(k.runner, f, cloth, uv, side, 0.0027, at_, radius, times)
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
    beaker(k, t.on(0.19, cloth_y + 0.0045, 0.915), 1.0, LEAD, full=vec(0.20, 0.10, 0.03))
    jug_of(k, t.on(0.60, cloth_y + 0.0045, 1.19, turn=130), 1.0)
    for j in range(9):
        a, d = q.uniform(0, 2 * pi), q.uniform(0.11, 0.19)
        k.tint(k.crust, vec(1.3, 1.2, 1.1), 0.1)
        s = q.uniform(0.002, 0.005)
        k.lathe(k.crust, g.on(d * cos(a), 0.001, d * sin(a)), [(s, 0.0), (s * 0.8, s), (0, s * 1.3)], 5)

    # Her work: a shirt that she mends, her basket, and a pair of glasses on the linen.
    stick(r, t.on(0.59, 0.0, 0.64), 560_000, 0.135, fine=True)
    # She has blown out the other. One is enough to sit by, and candles are dear.
    stick(r, t.on(0.64, 0.0, 0.10), 0, 0.065, lit=False, fine=True)
    # The sheet that she turns sides to middle hangs over the edge to where her lap was.
    n, m, du = 22, 31, 0.035
    a, b = np.meshgrid(du * (np.arange(n) - (n - 1) / 2), du * np.arange(m), indexing="ij")
    c_, s_ = cos(0.13), sin(0.13)
    # It was put down as it came, and not laid out: it has gone together in folds that run towards where she sat.
    a_ = a * (0.80 - 0.10 * b / 1.05) + 0.02 * np.sin(5 * b)
    p = np.stack([0.455 - b * c_ - a_ * s_ + 0.014 * np.sin(9 * a), TOP + 0.030 + 0.021 * np.sin(2 * pi * (a / 0.24 + 0.35 * np.sin(3.3 * b))) * (0.6 + 0.4 * np.sin(7 * a + 1)), 0.455 + a_ * c_ - b * s_ + 0.010 * np.sin(11 * b)], 2)
    round_board = box((-0.034, TOP - 0.10, -0.034), (wide + 0.004, TOP + 0.001, long + 0.006), 0.020)
    sheet = settle("mending", p, weave(np.arange(n * m).reshape(n, m), du, du, 0.04, 0.10), bodies=[round_board, half((0, 0.012, 0), (0, 1, 0))], thick=0.0060, steps=110, rub=0.75)
    k.tint(k.holland, PALE * 1.05, 0.0)
    uv = lambda i, j: (i * du, j * du)
    side = 1 if ways_of(sheet)[n // 2, 4][1] > 0 else -1
    # Linen that has been handled is full of small creases.
    small = np.array([[float(noise([(i * 0.46, 0.3, j * 0.30)], 41)[0]) + 0.7 * float(noise([(i * 0.8 + j * 0.5, 1.3, j * 0.8 - i * 0.5)], 42)[0]) for j in range(m)] for i in range(n)])
    sheet = sheet + ways_of(sheet) * side * (0.0085 * small)[..., None]
    # None of them goes down into the table.
    on_it = (sheet[..., 0] > 0) & (sheet[..., 0] < wide) & (sheet[..., 2] > 0) & (sheet[..., 2] < long) & (sheet[..., 1] > TOP - 0.02)
    sheet[..., 1] = np.where(on_it, np.maximum(sheet[..., 1], TOP + 0.006), sheet[..., 1])
    lay(k.holland, f, sheet, uv, side, 0.0030, tones=grooves(sheet, side, 2, 12.0) * (0.76 + 0.32 * small), tol=0.0030)
    lay(k.holland, f, sheet, uv, -side, 0.0085, only=lambda i, j: min(i, n - 2 - i) < 2 or j < 2 or j > 11, skip=(2, 1))
    patch_on(k, k.holland, f, sheet, (6, 10), (3, 7), side, 0.0062, PALE * vec(0.80, 0.84, 0.90), uv)
    # The needle stands in it, and the thread goes from it in a loop.
    e, n_ = sheet[10, 6] + ways_of(sheet)[10, 6] * side * 0.011, ways_of(sheet)[10, 6] * side
    k.pole(f.at(*(e - vec(0.012, 0, 0.004))), f.at(*(e + vec(0.022, 0.006, 0.012))), 0.0011, vec(0.55, 0.53, 0.50), k.pewter, 4, 0.5)
    old, up_ = e - vec(0.012, 0, 0.004), ways_of(sheet) * side

    def on_it(g, i, j):
        a, b = int(i), int(j)
        return (g[a, b] * (1 - i + a) + g[a + 1, b] * (i - a)) * (1 - j + b) + (g[a, b + 1] * (1 - i + a) + g[a + 1, b + 1] * (i - a)) * (j - b)

    for c in range(22):
        s = (c + 1) / 22
        i, j = 10 + 2.6 * s + 0.9 * sin(8.5 * s), 6 - 1.2 * s + 1.1 * (1 - cos(8.5 * s)) * (0.5 + 0.5 * s)
        new = on_it(sheet, i, j) + on_it(up_, i, j) * 0.0068
        k.pole(f.at(*old), f.at(*new), 0.0008, RUSSET * 1.6, k.rope_batch, 3, 1.0, ends=False)
        old = new
    for e in ([(0, j) for j in range(m)], [(n - 1, j) for j in range(m)], [(i, 0) for i in range(n)], [(i, m - 1) for i in range(n)]):
        hem(k.holland, f, sheet, e, 0.0034, uv)
    round_basket(k, t.on(0.61, 0.0, 0.33), 0.10, 0.075, vec(1.1, 1.05, 0.95), n=28)
    for j, (tone, x, y, z, s) in enumerate(((RUSSET * 1.4, -0.036, 0.046, -0.032, 1.15), (PALE, 0.034, 0.048, -0.038, 1.05), (WOAD * 1.3, 0.047, 0.050, 0.022, 1.15), (TAWNY, 0.004, 0.045, 0.050, 1.0), (PALE * 0.8, -0.048, 0.049, 0.020, 1.1), (MADDER, 0.002, 0.074, -0.002, 1.1))):
        skein(k, t.on(0.61 + x, y, 0.33 + z, turn=67 * j), tone, s)
    shears(k, t.on(0.50, 0.004, 0.14, turn=150))
    c = t.on(0.685, 0.0, 0.205)
    k.tint(k.wool, MADDER * 1.1, 0.0)
    k.lathe(k.wool, c, [(0.016, 0.0), (0.025, 0.007), (0.026, 0.015), (0.018, 0.024), (0.0, 0.027)], 11)
    for j in range(7):
        a, d = 2.4 * j, 0.006 + 0.0022 * j
        g, to = c.at(d * cos(a), 0.022 - 0.25 * d, d * sin(a)), c.at(1.5 * d * cos(a), 0.038 + 0.004 * sin(3 * j), 1.5 * d * sin(a))
        k.pole(g, to, 0.0008, LATTEN, k.brass, 3, 1.0, ends=False)
        k.tint(k.brass, LATTEN * 1.2, 0.0)
        k.lathe(k.brass, c.on(1.5 * d * cos(a), 0.037 + 0.004 * sin(3 * j), 1.5 * d * sin(a)), [(0.0016, 0.0), (0.0, 0.0022)], 4)
    glasses(k, t.on(0.47, 0.003, 0.60, turn=-25))
    tallies(k, t.on(0.67, 0.0, 0.51, turn=80))

    for j, tone in enumerate((RUSSET * 1.5, PALE * 1.1, WOAD * 1.5, PALE, MADDER * 1.2)):
        at, a = vec(0.50 + 0.10 * cos(2.4 * j), 0.0016, 0.20 + 0.10 * sin(2.4 * j) + 0.07), 1.7 * j
        k.tint(k.rope_batch, tone, 0.0)
        for e in range(5):
            b = a + 0.9 * sin(3.1 * e + j)
            to = at + vec(0.016 * cos(b), 0, 0.016 * sin(b))
            s = vec(-sin(b), 0, cos(b)) * 0.0011
            k.rope_batch.face([t.at(*(at - s)), t.at(*(to - s)), t.at(*(to + s)), t.at(*(at + s))], t.y, [(0, 0), (0.016, 0), (0.016, 0.002), (0, 0.002)])
            at, a = to, b
    for x, z, s in ((0.655, 0.655, 0.0062), (0.53, 0.70, 0.0045), (0.545, 0.595, 0.0035), (0.705, 0.145, 0.0060), (0.565, 0.065, 0.0042), (0.69, 0.03, 0.003)):
        k.tint(k.wax, vec(0.80, 0.70, 0.48), 0.0)
        k.lathe(k.wax, t.on(x, 0, z), [(s, 0.0), (s * 0.85, s * 0.35), (0.0, s * 0.45)], 8)
    for x, z, s, seed in ((0.30, 0.745, 0.030, 1), (0.12, 0.56, 0.034, 2)):
        # Somebody has set down a wet beaker, more than once.
        k.tint(k.daub, wood, 0.0)
        for e in range(16):
            a, b = 2 * pi * e / 16, 2 * pi * (e + 1) / 16
            for d0, d1, t0, t1 in ((s * 0.80, s, 1.0, 0.45), (s, s * 1.15, 0.45, 1.0)):
                k.daub.face([t.at(x + d * cos(c), 0.0006, z + d * sin(c)) for d, c in ((d0, a), (d1, a), (d1, b), (d0, b))], t.y, [(d * cos(c), d * sin(c)) for d, c in ((d0, a), (d1, a), (d1, b), (d0, b))], tones=[t0, t1, t1, t0])
    # Her chair, with arms, and a cushion that has taken her form.
    with made_of(k, SILVER):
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
    k.tint(k.crumb, vec(1.05, 1.0, 0.95), 0.0)
    for g, s in ((f.on(0, 0, 0), 1.0), (f.on(0.045, 0.0135, 0.012, turn=14, roll=-80), 0.95)):
        edge = [(-r * s, 0.004), (r * s, 0.004), (r * 1.04 * s, 0.022), (r * 0.94 * s, 0.047), (r * 0.66 * s, 0.067), (0, 0.076), (-r * 0.66 * s, 0.067), (-r * 0.94 * s, 0.047), (-r * 1.04 * s, 0.022)]
        k.crumb.face([g.at(0.001, y, z) for z, y in edge], g.x, [(z, y) for z, y in edge])
        if s < 1:
            k.crumb.face([g.at(-0.011, y, z) for z, y in edge], -g.x, [(z, y) for z, y in edge])
            k.tint(m, vec(1.1, 1.05, 1.0), 0.0)
            for (a, b), (c, d) in zip(edge, edge[1:] + edge[:1]):
                m.face([g.at(0.001, b, a), g.at(0.001, d, c), g.at(-0.011, d, c), g.at(-0.011, b, a)], g.way(0, (b + d) / 2 - 0.03, (a + c) / 2), [(a, 0), (c, 0), (c, 0.012), (a, 0.012)], [unit(g.way(h, y - 0.03, z)) for h, y, z in ((0.02, b, a), (0.02, d, c), (-0.01, d, c), (-0.01, b, a))])


def cheese(k, f):
    """A wedge with its rind, and nothing about it is sharp after a week."""
    a, h, r = 0.70, 0.047, 0.098
    ts = np.linspace(0, a, 6)
    soft_ = 0.005
    k.tint(k.curd, vec(0.98, 1.12, 1.45), 0.0)
    inner = [f.at(0.020, h, 0.007), *[f.at((r - soft_) * cos(t), h, (r - soft_) * sin(t)) for t in np.linspace(0.07, a - 0.07, 6)]]
    k.curd.face(inner, f.y, [(0, 0), *[(r * cos(t), r * sin(t)) for t in ts]])
    for t, s in ((0.0, -1), (a, 1)):
        way = f.way(-s * sin(t), 0, s * cos(t))
        t_ = 0.07 if s < 0 else a - 0.07
        k.curd.face([f.at(0.004, 0, 0.001), f.at(r * cos(t), 0, r * sin(t)), f.at(r * cos(t), h - soft_, r * sin(t)), f.at(0.004, h - soft_, 0.001)], way, [(0, 0), (r, 0), (r, h), (0, h)], tones=[0.9, 0.9, 1, 1])
        k.curd.face([f.at(0.004, h - soft_, 0.001), f.at(r * cos(t), h - soft_, r * sin(t)), f.at((r - soft_) * cos(t_), h, (r - soft_) * sin(t_)), f.at(0.020, h, 0.007)], way + f.y, [(0, 0), (r, 0), (r, 0.01), (0, 0.01)], tones=[1, 1, 1.08, 1.08])
    k.tint(k.curd, vec(0.60, 0.56, 0.60), 0.0)
    for s, t, s_, t2 in zip(ts, ts[1:], np.linspace(0.07, a - 0.07, 6), np.linspace(0.07, a - 0.07, 6)[1:]):
        for d0, y0, d1, y1, n_ in ((r - 0.004, 0.0, r, 0.008, 0), (r, 0.008, r, h - soft_, 0), (r, h - soft_, r - soft_, h, 1)):
            e0, e1 = (s, t), ((s_, t2) if n_ else (s, t))
            k.curd.face([f.at(d0 * cos(e0[0]), y0, d0 * sin(e0[0])), f.at(d0 * cos(e0[1]), y0, d0 * sin(e0[1])), f.at(d1 * cos(e1[1]), y1, d1 * sin(e1[1])), f.at(d1 * cos(e1[0]), y1, d1 * sin(e1[0]))], f.way(cos(s), n_, sin(s)), [(s * r, y0), (t * r, y0), (t * r, y1), (s * r, y1)], [unit(f.way(cos(x), 0.7 * n_, sin(x))) for x in (s, t, t, s)])


def knife(k, f):
    k.tint(k.pewter, LEAD * 0.95, 0.0)
    k.pewter.face([f.at(x, 0.003, z) for x, z in ((0.0, -0.009), (0.095, -0.008), (0.118, 0.006), (0.0, 0.008))], f.y, [(0, 0), (0.1, 0), (0.12, 0.01), (0, 0.016)])
    k.beam(f.at(-0.085, 0.006, 0), f.at(0.0, 0.006, 0), 0.016, 0.012, W(vec(0.10, 0.055, 0.03)), chip=0.003)
    for x in (-0.06, -0.02):
        turned(k, f.on(x, 0.012, 0), [(0.0025, 0), (0, 0.001)], vec(1, 1, 1), 5, k.brass)


def onion(k, f, r):
    k.tint(k.glaze, vec(0.47, 0.245, 0.10), 0.1)
    k.lathe(k.glaze, f, [(0.0, 0.0), (r * 0.45, r * 0.06), (r * 0.86, r * 0.38), (r, r * 0.80), (r * 0.88, r * 1.20), (r * 0.52, r * 1.50), (r * 0.20, r * 1.66), (r * 0.10, r * 2.0), (r * 0.13, r * 2.5), (0.0, r * 2.55)], 13)


def skein(k, f, tone, s=1.0):
    """A ball of yarn: one sees how it was wound."""
    r, n, m = 0.0245 * s, 10, 6
    p = np.array([[(r * sin(a) * cos(b) * 1.04, r * cos(a) * 0.94, r * sin(a) * sin(b)) for a in np.linspace(0.02, pi - 0.02, m)] for b in np.linspace(0, 2 * pi, n + 1)])
    k.tint(k.yarn, tone * 1.25, 0.05)
    lay(k.yarn, f.on(0, 0, 0, pitch=68), p, lambda i, j: (i / n, j / (m - 1)), outward(p[:-1]), tol=0)


def letter(k, f):
    """What came from him, three in all, each folded small and bound together with a thread. She has had them open so often that the folds are soft."""
    for j, (wide, deep, y, turn, tone) in enumerate(((0.118, 0.058, 0.000, 0, 0.86), (0.108, 0.062, 0.0125, 4, 1.0), (0.112, 0.055, 0.0250, -5, 0.94))):
        g = f.on(0, y, 0, turn=turn)
        x, z = wide / 2, deep / 2
        for e, (lo, hi, d, s) in enumerate(((0.000, 0.0034, 0.0, 0.92), (0.0042, 0.0074, 0.003, 1.0), (0.0082, 0.0115, 0.006, 1.05))):
            # Folded in three: the edges do not lie over each other, and the back is round.
            k.tint(k.holland, vec(0.47, 0.375, 0.225) * tone * s, 0.0)
            lift = 0.0035 * (e == 2) * (j == 2)
            c = [(-x + d, -z), (x - d * 0.5, -z), (x - d * 0.5, z - d), (-x + d, z - d)]
            top = [hi + (lift if v > 0 else 0) for _, v in c]
            k.holland.face([g.at(u, h, v) for (u, v), h in zip(c, top)], g.y, [(u, v) for u, v in c], tones=[0.84, 0.90, 1.05, 1.0])
            for a in range(4):
                b = (a + 1) % 4
                k.holland.face([g.at(c[a][0], lo, c[a][1]), g.at(c[b][0], lo, c[b][1]), g.at(c[b][0], top[b], c[b][1]), g.at(c[a][0], top[a], c[a][1])], g.way(c[a][1] + c[b][1], 0, 0) * 0 + g.way((c[a][0] + c[b][0]) / 2 / x, 0, (c[a][1] + c[b][1]) / 2 / z), [(0, 0), (0.05, 0), (0.05, 0.004), (0, 0.004)], tones=[0.55, 0.55, 0.9, 0.9])
    # The thread, and half of a seal that has stayed on the edge.
    for a, b in (((-0.006, 0.0005, -0.033), (-0.005, 0.0385, -0.028)), ((-0.005, 0.0385, -0.028), (-0.003, 0.0420, 0.024)), ((-0.003, 0.0420, 0.024), (-0.006, 0.0005, 0.033)), ((-0.057, 0.0390, 0.004), (0.054, 0.0400, -0.006)), ((-0.004, 0.0410, -0.002), (0.022, 0.0400, 0.030)), ((-0.004, 0.0410, -0.002), (-0.030, 0.0395, 0.022))):
        k.pole(f.at(*a), f.at(*b), 0.0014, MADDER * 1.1, k.rope_batch, 3, 1.0, ends=False)
    k.tint(k.wax, vec(0.20, 0.026, 0.018), 0.0)
    k.lathe(k.wax, f.on(0.034, 0.0395, 0.012, turn=20, pitch=4), [(0.0105, 0.0), (0.0095, 0.0030), (0.0060, 0.0034), (0.0, 0.0026)], 9)


def shears(k, f):
    """Made of one rod: a bow that is a spring, and two blades that go past each other."""
    for s in (-1, 1):
        k.tint(k.iron, IRON * 3.4, 0.0)
        y = 0.0045 + 0.002 * s
        k.iron.face([f.at(x, y, z * s) for x, z in ((-0.004, -0.0125), (0.02, -0.0130), (0.115, 0.001), (0.02, 0.0025), (-0.004, -0.004))], f.y, [(0, 0)] * 5)
    way = [(0.0, -0.0085), (-0.035, -0.0105), (-0.070, -0.0150), (-0.086, -0.0185), (-0.100, -0.0150), (-0.108, -0.006), (-0.108, 0.006), (-0.100, 0.0150), (-0.086, 0.0185), (-0.070, 0.0150), (-0.035, 0.0105), (0.0, 0.0085)]
    for a, b in zip(way, way[1:]):
        k.pole(f.at(a[0], 0.0045, a[1]), f.at(b[0], 0.0045, b[1]), 0.0034, IRON * 2.6, k.iron, 4, 1.0, ends=False, spread=0.02)


def glasses(k, f):
    """Two rounds of horn on a rivet, which one holds before the eyes."""
    for s in (-1, 1):
        c = f.at(s * 0.024, 0.0075, 0.0)
        ring_of(k, c, f.x, f.z, 0.0180, 0.0036, vec(0.20, 0.105, 0.045), k.hide, 15, 5)
        k.pole(f.at(s * 0.016, 0.0085, 0.015), f.at(0, 0.0105, 0.043), 0.0038, vec(0.20, 0.105, 0.045), k.hide, 6, 0.8)
    turned(k, f.on(0, 0.008, 0.043), [(0.0055, 0.0), (0.0055, 0.006), (0.003, 0.0085), (0.0, 0.009)], LATTEN * 0.8, 9, k.brass)


def tallies(k, f):
    """Sticks with notches, tied together: what is owed to her."""
    for j in range(5):
        z, y = (j % 3 - 1) * 0.011, 0.006 + 0.010 * (j // 3)
        g = f.on(0, y, z, turn=k.r.uniform(-5, 5))
        long = k.r.uniform(0.075, 0.10)
        k.beam(g.at(-long, 0, 0), g.at(long, 0, 0), 0.0095, 0.009, W(vec(0.42, 0.29, 0.17) * k.r.uniform(0.8, 1.15)), chip=0.001)
        for x in np.arange(-long * 0.6, long * 0.85, 0.016):
            k.tint(k.clay, vec(0.13, 0.080, 0.045), 0.0)
            k.clay.face([g.at(x - 0.0008, 0.0049, -0.0040), g.at(x + 0.0008, 0.0049, -0.0040), g.at(x + 0.0022, 0.0049, 0.0040), g.at(x - 0.0022, 0.0049, 0.0040)], g.y, [(0, 0)] * 4)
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
        slab(k, f, (s * w - 0.014, s * w + 0.014), (0.37, 0.44), (-d, d), wood * 0.9, chip=0, grain=2)
        slab(k, f, (s * w - 0.014, s * w + 0.014), (0.09, 0.135), (-d, d), wood * 0.9, chip=0, grain=2)
    for z, y in ((d, (0.37, 0.44)), (d, (0.07, 0.115)), (-d, (0.37, 0.44)), (-d, (0.10, 0.145))):
        slab(k, f, (-w, w), y, (z - 0.014, z + 0.014), wood * 0.92, chip=0, grain=0)
    slab(k, f, (-w - 0.01, w + 0.01), (seat - 0.022, seat), (-d, d + 0.035), wood * 1.1, chip=0.006, grain=0)
    panels(k, f.on(0, 0, -d + 0.016), (-w + 0.024, w - 0.024), (0.60, 1.06), 2, wood, rail=0.055, thick=0.026, folds=2)
    for x in (-w * 0.5, w * 0.5):
        k.plain(k.oak, f.on(x, 0, -d), (-0.13, 0.13), (0.62, 1.04), (-0.010, 0.0), wood * 0.8, skip="lrudf")
    them = cushion_of("seat", 0.44, 0.46, 0.0105, [half((0, seat, 0), (0, 1, 0)), half((0, 0, -d + 0.03), (0, 0, 1)), lambda p: (np.linalg.norm((p - vec(0.0, seat + 0.37, 0.02)), axis=1) - 0.305, (p - vec(0.0, seat + 0.37, 0.02)) / np.maximum(np.linalg.norm(p - vec(0.0, seat + 0.37, 0.02), axis=1), 1e-9)[:, None])], (0.0, seat + 0.09, 0.01), np.eye(3), n=10, seed=21)
    k.tint(k.wool, RUSSET * 1.15, 0.0)
    bag(k, k.wool, f, them, piping=TAWNY * 1.5)
    k.solid(f, (-w - 0.03, w + 0.03), (-d - 0.03, d + 0.03), (0, 1.1))
    # Her black shawl, thrown over the back.
    over_rail(k, k.wool, f.on(0, 0, -d + 0.002), (-0.235, 0.10), 1.062, 0.30, 0.24, lambda s, t: (s * 0.5, t * 0.62), vec(0.088, 0.074, 0.076), r=0.024, n=9, wave=0.017, seed=8, thin=0.005)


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
        e = up * 0.0012 * s
        k.leaf.face([p + side * wide + e, p + way * long + e, p - side * wide + e], up * s, [(wide, 0), (0, long), (-wide, 0)])


def blade(k, p, way, side, long, wide, colour, m=None):
    """A leaf with a bend in it, seen from both sides."""
    m = m or k.leaf
    way, side = unit(way), unit(side - way * (side @ way))
    up = np.cross(way, side)
    a, b, c = p, p + way * long * 0.5 + up * long * 0.06, p + way * long - up * long * 0.08
    m.brush = colour
    for s in (1, -1):
        e = up * 0.0014 * s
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
        for e in range(4):
            s = p + (mid - p) * (e / 5) if e < 2 else mid + (tip - mid) * ((e - 2) / 3)
            b = r.uniform(0, 2 * pi)
            needle(k, s, vec(cos(b), 0.9, sin(b)), vec(-sin(b), 0, cos(b)), r.uniform(0.05, 0.09), 0.0046, green * r.uniform(0.9, 1.5))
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
            needle(k, p + way * h * t, out, np.cross(out, UP), 0.030 * (1.2 - 0.5 * t), 0.0034, vec(0.15, 0.20, 0.12) * r.uniform(0.8, 1.6))


def cage(k, top, high):
    """Withies bent over two hoops. The linnet sits still when people come in."""
    f = HOUSE.on(0, 0, 0, turn=20)
    f.o = np.asarray(top, float) - UP * (high + 0.17)
    rr, tone = 0.115, vec(1.1, 1.0, 0.85)
    k.pole(f.at(0, high, 0), np.asarray(top, float), 0.0035, HEMP * 0.8, k.rope_batch, 4, 1.0, ends=False)
    turned(k, f, [(0.0, 0.0), (rr * 1.04, 0.0), (rr * 1.05, 0.012), (0.0, 0.012)], W(vec(0.26, 0.17, 0.10)), 16)
    for y, s in ((0.014, 1.0), (high * 0.52, 1.0)):
        ring_of(k, f.at(0, y, 0), f.x, f.z, rr * s, 0.0042, tone, k.wicker, 16, 3)
    for j in range(10):
        a = 2 * pi * j / 10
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
    n = 7
    sand = lambda x, z: max(0.0255, 0.027 + 0.010 * float(noise([(x * 7, 0.2, z * 7)], 9)[0]))
    for i in range(n):
        for j in range(n):
            c = [(-0.35 + 0.70 * (i + a) / n, -0.29 + 0.58 * (j + b) / n) for a, b in ((0, 0), (1, 0), (1, 1), (0, 1))]
            k.ash.face([f.at(x, sand(x, z), z) for x, z in c], f.y, c, tones=[(1 - 0.50 * exp(-((x / 0.24) ** 2 + (z / 0.21) ** 2)) * (0.5 + float(noise([(x * 9, 3.2, z * 9)], 12)[0]))) * (0.72 + 0.5 * float(noise([(x * 14, 1.2, z * 14)], 11)[0])) for x, z in c])
    # Three feet that end in paws, the pan, and two rings.
    dish, rim = 0.30, 0.215
    for j in range(3):
        a = 2 * pi * j / 3 + 0.3
        way = lambda d, y: f.at(d * cos(a), y, d * sin(a))
        pts = [way(0.235, 0.040), way(0.190, 0.075), way(0.155, 0.16), way(0.175, 0.25), way(0.205, 0.30)]
        for s, t in zip(pts, pts[1:]):
            k.pole(s, t, 0.013, IRON * 1.1, k.iron, 5, 1.0)
        k.pole(way(0.215, 0.036), way(0.262, 0.032), 0.016, IRON * 1.1, k.iron, 6, 0.6)
    ring_of(k, f.at(0, 0.155, 0), f.x, f.z, 0.153, 0.007, IRON, k.iron, 14, 3)
    k.tint(k.iron, IRON, 0.0)
    k.lathe(k.iron, f.on(0, 0.285, 0), [(0.0, -0.030), (0.10, -0.026), (0.165, 0.0), (rim, 0.062), (rim + 0.022, 0.066), (rim + 0.022, 0.074), (rim - 0.004, 0.072), (0.185, 0.030)], 24)
    for s in (-1, 1):
        ring_of(k, f.at(s * (rim + 0.030), 0.325, 0), f.z, f.y, 0.034, 0.005, IRON * 1.2, k.iron, 10, 5)
    # Ash round about, heaped as it fell, and in the middle the coals: they are grey and black on top, and red is what one sees between them.
    n = 22
    rough = lambda d, a: float(noise([(d * cos(a) * 42, 0.7, d * sin(a) * 42)], 33)[0])
    heap = lambda d, a: 0.322 + 0.018 * max(0.0, 1 - ((d - 0.115) / 0.08) ** 2) + 0.006 * rough(d, a)
    ring = (0.200, 0.178, 0.152, 0.124, 0.092)
    k.tint(k.ash, vec(0.56, 0.53, 0.50), 0.0)
    for a0, b0 in zip(ring, ring[1:]):
        for e in range(n):
            c = [(a0, e), (a0, e + 1), (b0, e + 1), (b0, e)]
            c = [(d, 2 * pi * s / n) for d, s in c]
            # Nearest the fire it is white, and outside grey with black crumbs.
            k.ash.face([f.at(d * cos(s), heap(d, s), d * sin(s)) for d, s in c], f.y, [(d * cos(s), d * sin(s)) for d, s in c], tones=[(0.50 + 0.55 * (d < 0.15)) * (0.55 + 0.85 * rough(d + 3, s)) * (vec(1, 1, 1) + vec(1.5, 0.28, -0.12) * max(0.0, 1 - (d - 0.09) / 0.07) * (d < 0.16)) for d, s in c])
    hot_ = lambda d, a: max(0.0, 1 - (d / (0.082 + 0.060 * rough(0.11, a + 2))) ** 2.0) * (0.45 + 1.25 * rough(d * 2.0 + 1, a))
    colour_ = lambda h: vec(0.026, 0.006, 0.004) + vec(0.80, 0.135, 0.016) * min(1.0, max(0.0, h)) ** 1.7 + vec(0.45, 0.32, 0.07) * max(0.0, min(1.1, h) - 0.55) ** 1.5
    ring = (0.136, 0.110, 0.084, 0.058, 0.030, 0.0)
    for a0, b0 in zip(ring, ring[1:]):
        for e in range(18):
            c = [(d, 2 * pi * s / 18) for d, s in ((a0, e), (a0, e + 1), (b0, e + 1), (b0, e))]
            k.glow.brush = vec(1, 1, 1)
            k.glow.face([f.at(d * cos(s), 0.330 + 0.016 * (1 - (d / 0.14) ** 2) + 0.004 * rough(d, s), d * sin(s)) for d, s in c], f.y, [(0, 0)] * 4, tones=[colour_(hot_(d, s)) for d, s in c])
    for j in range(32):
        a, d = 2.4 * j + q.uniform(-0.4, 0.4), 0.146 * ((j + 0.5) / 32) ** 0.50
        g = f.on(d * cos(a), 0.341 + 0.034 * (1 - d / 0.15) + q.uniform(-0.004, 0.008), d * sin(a), turn=q.uniform(0, 360), pitch=q.uniform(-24, 24))
        coal(k, g, 0.0125 + 0.0125 * q.random() ** 1.3, max(0.10, 1.05 - d / 0.135))
    posset(k, f.on(-0.085, 0.345, 0.075, turn=150))
    bellows(k, place(BRAZIER[0] - 0.02, 0, BRAZIER[1] + 0.60, 158))
    k.drum(f, 0.27, (0, 0.38))
    k.solid(f, (-0.36, 0.36), (-0.30, 0.30), (0, 0.05))
    k.light(f.at(0, 0.385, 0), 0.08, 210_000, True)
    r.evening.light(f.at(0.03, 0.43, -0.02), 0.08, 150_000, True)
    # The tongs lie on the tray, and there is ash beside it that nobody has swept up.
    g = f.on(0.10, 0.045, 0.235, turn=8)
    for s in (-1, 1):
        k.pole(g.at(-0.28, 0.0, s * 0.004), g.at(0.20, 0.0, s * 0.020), 0.0045, IRON * 1.5, k.iron, 5, 1.0)
        k.pole(g.at(0.20, 0.0, s * 0.020), g.at(0.245, 0.0, s * 0.006), 0.0060, IRON * 1.5, k.iron, 5, 0.8)
    turned(k, g.on(-0.285, 0, 0, pitch=90), [(0.0, -0.010), (0.010, -0.006), (0.010, 0.006), (0.0, 0.010)], IRON * 1.5, 7, k.iron)
    for j in range(8):
        a, d = q.uniform(0, 2 * pi), q.uniform(0.40, 0.62)
        s = q.uniform(0.004, 0.011)
        c = f.at(d * cos(a), 0.0016, d * sin(a) * 0.85)
        k.tint(k.ash, vec(0.55, 0.52, 0.48) if j % 3 else vec(0.10, 0.09, 0.085), 0.2)
        k.ash.face([c + HOUSE.way(s * cos(e) * q.uniform(0.6, 1.2), 0, s * sin(e) * q.uniform(0.6, 1.2)) for e in np.linspace(0, 2 * pi, 7)[:-1]], UP, [(0.01 * cos(e), 0.01 * sin(e)) for e in np.linspace(0, 2 * pi, 7)[:-1]])
    basket_ = place(BRAZIER[0] + 0.56, 0, BRAZIER[1] + 0.22)
    round_basket(k, basket_, 0.155, 0.17, vec(0.8, 0.75, 0.7))
    k.tint(k.ash, vec(0.115, 0.108, 0.102), 0.0)
    k.lathe(k.ash, basket_, [(0.1435, 0.161), (0.138, 0.128), (0.07, 0.142), (0.0, 0.146)], 20)
    for j in range(18):
        a, d = 2.4 * j, 0.122 * ((j + 0.3) / 18) ** 0.5
        coal(k, basket_.on(d * cos(a), 0.140 + 0.022 * (1 - d / 0.12) + q.uniform(0, 0.012), d * sin(a), turn=q.uniform(0, 360), pitch=q.uniform(-35, 35)), q.uniform(0.021, 0.031), None)
    k.drum(basket_, 0.15, (0, 0.2))
    scoop(k, basket_.on(0.055, 0.085, -0.035, turn=35, pitch=-24))


def posset(k, f):
    """A little pot on three feet, pushed in among the coals: milk, ale and an egg, for the night. It has boiled over more than once."""
    k.tint(k.glaze, SALT * 1.1, 0.0)
    for j in range(3):
        a = 2 * pi * j / 3 + 0.5
        k.pole(f.at(0.042 * cos(a), 0.022, 0.042 * sin(a)), f.at(0.056 * cos(a), -0.018, 0.056 * sin(a)), 0.009, SALT * 0.45, k.glaze, 5, 0.7)
    shape = [(0.0, 0.010), (0.040, 0.014), (0.062, 0.034), (0.070, 0.060), (0.063, 0.084), (0.052, 0.098), (0.055, 0.108), (0.061, 0.112), (0.058, 0.115)]
    n = 15
    sooty = lambda y: vec(1, 1, 1) * (0.22 + 0.78 * min(1.0, max(0.0, (y - 0.035) / 0.045)))
    for (r0, y0), (r1, y1) in zip(shape, shape[1:]):
        for e in range(n):
            a, b = 2 * pi * e / n, 2 * pi * (e + 1) / n
            s = unit(vec(y1 - y0, r0 - r1, 0))
            ways = [f.way(s[0] * cos(c), s[1], s[0] * sin(c)) for c in (a, b, b, a)]
            k.glaze.face([f.at(r0 * cos(a), y0, r0 * sin(a)), f.at(r0 * cos(b), y0, r0 * sin(b)), f.at(r1 * cos(b), y1, r1 * sin(b)), f.at(r1 * cos(a), y1, r1 * sin(a))], sum(ways), [(e / n, y0 * 4), ((e + 1) / n, y0 * 4), ((e + 1) / n, y1 * 4), (e / n, y1 * 4)], ways, [sooty(y0), sooty(y0), sooty(y1), sooty(y1)])
    k.tint(k.glaze, SALT * 0.8, 0.0)
    k.lathe(k.glaze, f, [(0.058, 0.115), (0.050, 0.106), (0.049, 0.092)], n)
    k.tint(k.wax, vec(0.62, 0.50, 0.30), 0.0)
    k.lathe(k.wax, f, [(0.050, 0.093), (0.030, 0.095), (0.0, 0.094)], n)
    handle(k, f, 0.056, 0.036, 0.104, 0.030, 0.0075, SALT * 0.9, k.glaze)
    k.pole(f.at(0.0, 0.094, 0.012), f.at(-0.075, 0.190, 0.030), 0.0045, W(vec(0.36, 0.25, 0.15)), n=5, thin=0.8)


def bellows(k, f):
    """Two boards of elm with leather between, nailed round the edge, and a nose of iron."""
    edge = [(0.000, 0.030), (0.060, 0.055), (0.130, 0.078), (0.205, 0.088), (0.275, 0.074), (0.320, 0.040), (0.335, 0.018), (0.440, 0.016), (0.452, 0.0)]
    edge = edge + [(x, -z) for x, z in edge[-2::-1]]
    wood = W(vec(0.27, 0.175, 0.10))
    lift = lambda x, up: 0.012 + up * (0.014 + 0.060 * max(0.0, min(1.0, x / 0.30)))
    for up, y in ((0, 0.010), (1, 0.012)):
        k.tint(k.walnut, wood * (1.0 if up else 0.8), 0.0)
        ring = [(x, lift(x, up), z) for x, z in edge]
        k.walnut.face([f.at(x, y0 + y, z) for x, y0, z in ring], f.y, [(z, x) for x, _, z in ring])
        k.walnut.face([f.at(x, y0 - (0.012 if not up else 0.0), z) for x, y0, z in ring], -f.y, [(z, x) for x, _, z in ring])
        for a, b in zip(ring, ring[1:] + ring[:1]):
            k.walnut.face([f.at(a[0], a[1] - 0.001, a[2]), f.at(b[0], b[1] - 0.001, b[2]), f.at(b[0], b[1] + y, b[2]), f.at(a[0], a[1] + y, a[2])], f.way(a[2] - b[2], 0, b[0] - a[0]) * -1, [(0, a[0]), (0, b[0]), (0.012, b[0]), (0.012, a[0])])
    body = [e for e in edge if e[0] < 0.33]
    k.tint(k.hide, vec(0.115, 0.066, 0.036), 0.0)
    for a, b in zip(body, body[1:]):
        if a[0] > 0.31 and b[0] > 0.31 and a[1] * b[1] < 0:
            continue
        way = f.way(a[1] - b[1], 0, b[0] - a[0]) * -1
        mid = lambda e, s: f.at(e[0], (lift(e[0], 0) + lift(e[0], 1)) / 2 + 0.006, e[1] * s)
        la, lb, ha, hb = (f.at(e[0], lift(e[0], u_) + 0.010 * (1 - u_), e[1] * 0.985) for e, u_ in ((a, 0), (b, 0), (a, 1), (b, 1)))
        for c, tone in (([la, lb, mid(b, 0.84), mid(a, 0.84)], 0.7), ([mid(a, 0.84), mid(b, 0.84), hb, ha], 1.1)):
            k.hide.face(c, way, [(0, a[0]), (0, b[0]), (0.03, b[0]), (0.03, a[0])], tones=[tone] * 4)
    along = f.on(0.004, 0.022, 0)
    along.x, along.y = f.y, -f.x
    turned(k, along, [(0.022, 0.0), (0.024, 0.030), (0.014, 0.045), (0.009, 0.150), (0.006, 0.150)], IRON * 1.3, 8, k.iron)


def scoop(k, f):
    """The small shovel for the coals, stuck down in the basket."""
    slab(k, f, (-0.045, 0.045), (0.0, 0.085), (-0.0025, 0.0025), IRON * 1.1, m=k.iron, chip=0, grain=1)
    for s in (-1, 1):
        slab(k, f, tuple(sorted((0.045 * s, 0.041 * s))), (0.0, 0.080), (0.0, 0.020), IRON * 1.1, m=k.iron, chip=0, grain=1)
    k.beam(f.at(0, 0.080, 0), f.at(0, 0.300, 0.006), 0.012, 0.005, IRON * 1.1, up=f.z, chip=0, m=k.iron, ends=False)
    k.pole(f.at(0, 0.290, 0.006), f.at(0, 0.390, 0.009), 0.0115, W(vec(0.23, 0.135, 0.075)), n=6, thin=0.85)


def coal(k, f, s, hot):
    """A lump of charcoal: a piece of branch, broken off short, with its edges burnt round. In the fire it has a skin of ash above and is red
    below. `hot` is how long it has lain there, and None is for what has not burnt yet."""
    q = k.r
    n, long, turn, start = q.choice((5, 6)), s * q.uniform(0.85, 1.6), q.uniform(0, 2), q.uniform(0, 0.6)
    angles = [turn + 2 * pi * (e + q.uniform(-0.22, 0.22)) / n for e in range(n)]
    size = [q.uniform(0.80, 1.18) for _ in range(n)]
    lean = q.uniform(-0.25, 0.25, 2) * s
    rings = [[f.at(0, 0, z * long * (1 + q.uniform(-0.15, 0.15))) + f.way(cos(a), sin(a), 0) * s * d * e + f.way(*lean, 0) * z for a, e in zip(angles, size)] for z, d in ((-1.0, 0.62), (q.uniform(-0.25, 0.25), 1.06), (1.0, q.uniform(0.45, 0.72)))]
    up = lambda p: 0.5 + 0.5 * unit(p - f.o)[1]
    share = 0.0 if hot is None else q.uniform(-0.12, 0.10)
    m = k.batches["coal"]
    k.tint(m, vec(1, 1, 1) * (q.uniform(0.22, 0.42) if hot is not None else 0.95), 0.0)
    across = lambda e, p: (0.03 + 0.44 * abs(2 * e / n - 1)) if hot is None else 0.51 + 0.47 * min(1.0, max(0.0, 1.35 * up(p) - 0.36 + share + 0.45 * (1 - hot)))
    # Where it is red it gives light of its own.
    burns = lambda c: None if hot is None else [1 + 3.2 * max(0.0, 1 - (across(0, p) - 0.51) / 0.28) for p in c]
    for j, (a, b) in enumerate(zip(rings, rings[1:])):
        for e in range(n):
            e1 = (e + 1) % n
            c = [a[e], a[e1], b[e1], b[e]]
            m.face(c, sum(c) / 4 - f.o, [(across(i_, p), start + 0.17 * y) for i_, p, y in ((e, c[0], j), (e + 1, c[1], j), (e + 1, c[2], j + 1), (e, c[3], j + 1))], [unit(p - f.o) for p in c], tones=burns(c))
    for c, way in ((rings[0], -f.z), (rings[-1], f.z)):
        m.face(c, way, [(across(e, p), start + 0.05 * cos(a)) for (e, p), a in zip(enumerate(c), angles)], [unit(unit(p - f.o) + way) for p in c], tones=burns(c))


# ------------------------------------------------------------------------------------------------- along the eastern wall
CHEST = (14.26, 22.62, 24.16)


def cushioned_chest(r):
    """A long chest that one sits on, with linenfold on its front, and the painted cloth over it."""
    k = r.k
    f = place(CHEST[0], 0, CHEST[1], -90)  # X runs south, Z out into the room.
    f = place(14.79, 0, CHEST[1], -90)
    long, deep, high = CHEST[2] - CHEST[1], 14.79 - CHEST[0], 0.47
    wood = W(vec(0.135, 0.088, 0.054))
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
            k.tint(k.holland, vec(0.30, 0.19, 0.11), 0.05)
            k.holland.face([f.at(x - 0.022, top - 0.03, 0.085 + 0.015 * s), f.at(x + 0.022, top - 0.03, 0.085 + 0.015 * s), f.at(x + 0.019, top + 0.028, 0.085 + 0.015 * s), f.at(x - 0.019, top + 0.028, 0.085 + 0.015 * s)], f.z * s, [(0, 0), (0.028, 0), (0.028, 0.05), (0, 0.05)])
        k.holland.face([f.at(x - 0.014, top + 0.029, 0.072), f.at(x + 0.014, top + 0.029, 0.072), f.at(x + 0.014, top + 0.029, 0.098), f.at(x - 0.014, top + 0.029, 0.098)], UP, [(0, 0)] * 4)


def his_things(r):
    """What was his: the sea-chest, the boots, the hat, the line with the lead, the lantern of the boat, and a boat that he cut himself."""
    k, q = r.k, r.k.r
    f = place(14.78, 0, 24.95, -90)
    long, deep, high = 0.86, 0.44, 0.42
    wood = W(vec(0.150, 0.128, 0.100))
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
    slab(k, f, (-0.005, long + 0.005), (high - 0.038, high), (0.0, deep + 0.012), wood * 1.15, chip=0.010, grain=0, m=k.top)
    for x in (0.16, long - 0.16):
        slab(k, f, (x - 0.018, x + 0.018), (high, high + 0.004), (0.0, deep + 0.014), IRON, m=k.iron, chip=0, grain=2)
        slab(k, f, (x - 0.018, x + 0.018), (high - 0.16, high), (deep - 0.012, deep + 0.016), IRON, m=k.iron, chip=0, grain=1)
    for x, s in ((0.0, -1), (long, 1)):
        # Beckets of rope on cleats.
        slab(k, f, tuple(sorted((x + s * -0.015, x + s * 0.022))), (0.255, 0.300), (0.10, deep - 0.10), wood * 0.9, chip=0.005, grain=2)
        old = None
        for j in range(7):
            a = pi * j / 6
            p = f.at(x + s * (0.030 + 0.030 * sin(a)), 0.285 - 0.085 * sin(a), deep / 2 + 0.085 * cos(a))
            if old is not None:
                k.pole(old, p, 0.011, HEMP * 0.75, k.rope_batch, 4, 1.0, ends=False, spread=0.02)
            old = p
        for z in (-0.085, 0.085):
            turned(k, f.on(x + s * 0.030, 0.285, deep / 2 + z, pitch=90), [(0.0, -0.016), (0.020, -0.009), (0.020, 0.009), (0.0, 0.016)], HEMP * 0.8, 7, k.rope_batch)
    k.solid(f, (0, long), (0, deep), (0, high))
    # On it the lantern of the boat, with panes of horn, and the lead with its line.
    horn_lantern(r, f.on(0.20, high, 0.21, turn=30))
    letter(k, f.on(0.375, high + 0.002, 0.30, turn=-14))
    c = f.on(0.60, high, 0.22)
    old = None
    for j in range(40):
        a = 2 * pi * j / 10.0
        rr = 0.105 + 0.010 * sin(j * 1.9) - 0.016 * (j // 11 % 2)
        p = c.at(rr * cos(a), 0.008 + 0.0115 * (j / 11.3), rr * sin(a) * 0.9)
        if old is not None:
            k.pole(old, p, 0.0058, HEMP * 0.85, k.rope_batch, 3, 1.0, ends=False, spread=0.02)
        old = p
    for s, t in ((old, c.at(0.02, 0.060, 0.02)), (c.at(0.02, 0.060, 0.02), c.at(-0.03, 0.035, -0.02))):
        k.pole(s, t, 0.0058, HEMP * 0.85, k.rope_batch, 5, 1.0, ends=False)
    turned(k, c.on(-0.02, 0.030, 0.0, turn=35, pitch=82), [(0.0, -0.070), (0.020, -0.068), (0.023, -0.04), (0.017, 0.045), (0.011, 0.060), (0.0, 0.062)], LEAD * 0.5, 9, k.pewter)
    # The boots, as he took them off.
    boot(k, place(14.05, 0, 25.28, -68), 1.0, seed=1)
    boot(k, place(14.02, 0, 25.47, -84), 1.0, seed=2)
    # The rail for clothes, and what hangs on it.
    w = place(14.80, 0, 24.86, -90)
    for a, b in ((0.0, 0.456), (0.624, 1.46)):
        slab(k, w, (a, b), (1.685, 1.765), (0.0, 0.024), W(WAINSCOT * 0.8), chip=0.005, grain=0)
    for x in (0.10, 0.38, 0.66, 0.94, 1.22):
        far_ = 0.155 if x < 1.2 else 0.085
        k.pole(w.at(x, 1.72, 0.02), w.at(x, 1.72 + 0.26 * (far_ - 0.02), far_), 0.010, W(WAINSCOT * 1.1), n=7, thin=1.15)
    hat(k, w.on(1.24, 1.655, 0.052, pitch=-14))
    coat(k, w.on(0.24, 1.752, 0.0))
    # Her veil, by the middle of its edge, and a cloak by the loop in its neck.
    fell(k.holland, w.on(0.66, 1.749, 0), veil(), PALE * 0.98, 0.64, 0.80, k, tol=0.0016, used=0.016)
    fell(k.wool, w.on(0.94, 1.749, 0), drape.cloak(12, long=0.98, hem=1.55, neck=0.42, out=0.115, back=0.032, rail=CAP, rows=30, across=52), vec(0.135, 0.090, 0.060), 0.98, 1.2, k, mud=0.5, used=0.018)
    purse(k, w.on(0.945, 1.752, 0.139))


# The moulding on the wainscot as one meets it who hangs on the wall: its foot, its head and how far it stands out.
CAP = (-0.60, -0.50, 0.044)


def veil():
    return drape.cloak(8, long=0.64, hem=0.95, neck=0.62, out=0.115, back=0.032, rail=CAP, rows=22, across=34, bend=0.16, thick=0.016)


def fell(m, f, rows, colour, long, wide, k, mud=0.0, tol=0.0020, worn=None, fine=None, used=0.0):
    """A cloth that `drape` has let fall: darker down in its folds, and at its hem what the street gave it. `used` is how far it stands out
    in the creases that it got from being sat in and lain on."""
    if fine is None:
        # What it was worked out with is coarser than a cloth, and zigzags where it is tight.
        rows = rows.copy()
        for _ in range(2):
            rows[1:-1] = rows[1:-1] * 0.5 + (rows[:-2] + rows[2:]) * 0.25
            rows[:, 1:-1] = rows[:, 1:-1] * 0.5 + (rows[:, :-2] + rows[:, 2:]) * 0.25
    p = drape.finer(rows, *fine) if fine else rows
    if used:
        n, c = p.shape[:2]
        # Creases are narrow ridges with broad hollows between them, and mostly lie across the folds.
        sharp = lambda e: np.clip(1 - 2.4 * np.abs(np.array([noise(row, 61) for row in e])), 0, 1) ** 1.5
        run = np.broadcast_to(np.linspace(0, wide, c)[None], (n, c))
        down = np.broadcast_to(np.linspace(0, long, n)[:, None], (n, c))
        crease = 0.65 * sharp(np.stack([run * 5 + down * 4, down * 7 - run * 2, 0 * run + 0.7], 2)) + 0.35 * sharp(np.stack([run * 11 - down * 5, down * 13 + run * 3, 0 * run + 7.3], 2))
        free = np.clip((down / long - 0.06) / 0.22, 0, 1)
        p = p.copy()
        p[..., 2] += used * crease * free
        p[..., 1] += 0.35 * used * crease * free * np.clip(down / long * 2 - 1, 0, 1)
    soft = p[..., 2].copy()
    for _ in range(3):
        soft = (np.roll(soft, 1, 1) + soft + np.roll(soft, -1, 1)) / 3
    n, c = p.shape[:2]
    t, s = np.linspace(0, 1, n)[:, None], np.linspace(-1, 1, c)[None]
    shade = (1 + np.clip((p[..., 2] - soft) * 10, -0.30, 0.14)) * (1 - mud * 0.65 * np.clip((t - 0.88 + 0.035 * np.sin(9 * s) + 0.02 * np.sin(23 * s)) / 0.10, 0, 1))
    if worn is not None:
        shade = shade * worn(s, t)
    p, shade = p.transpose(1, 0, 2), shade.T
    k.tint(m, colour, 0.0)
    uv = lambda i, j: (wide * i / (c - 1), long * j / (n - 1))
    for side in (1, -1):
        lay(m, f, p, uv, side, 0.0012, tones=shade, tol=tol if side > 0 else 3 * tol)
    return p


@drape.kept
def by_the_shoulders(seed, long, hem_, across=0.47, apart=0.28, lower=0.0, back=0.004, thick=0.016, bend=0.09, rows=30, cols=53, rail=None):
    """How a coat hangs from two pegs: a tube of cloth, flat, that is open at the back where nobody sees it. Its first row is the seam of the
    shoulders and the round of the neck. The second peg is `lower` than the first."""
    neck = 2 * across + 0.05
    turn = (hem_ - neck) / long
    inner = neck / turn
    t, s = np.linspace(0, 1, rows), np.linspace(-0.5, 0.5, cols)
    a, far = s[None] * turn, inner + long * t[:, None]
    flat = np.stack([far * np.sin(a), -far * np.cos(a)], -1)
    half_ = across / 2 * (1 + 0.28 * t[:, None])
    q = np.abs(s)
    x = np.where(q < 0.25, 4 * q, 2 - 4 * q) * np.sign(s)
    out = np.where(q < 0.25, 0.066, 0.022)
    start = np.zeros((rows, cols, 3))
    start[..., 0] = half_ * x[None] + 0.010 * np.sin(5 * t[:, None] + seed)
    start[..., 1] = -long * t[:, None] - 0.10 * np.maximum(0, np.abs(x[None]) - apart / across) - (0.06 * (1 - (x * across / apart) ** 2) * (np.abs(x) < apart / across))[None] * (1 - t[:, None])
    start[..., 2] = back + out[None] + 0.016 * np.sin(x[None] * 9 + 3 * t[:, None] + seed) * np.minimum(1, 3 * t[:, None])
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
        low = np.where((p[:, 1] > rail[0]) & (p[:, 1] < rail[1]), low + rail[2], low)
        touch = p[:, 2] < low
        p[:, 2] = np.maximum(p[:, 2], low)
        return p, touch

    p = drape.fall(flat, start, pins, bounds, bend=bend, thick=thick, steps=420)
    for i in range(8):
        for j in range(cols):
            e = abs(p[i, j, 0]) / (apart / 2)
            if abs(s[j]) < 0.25 and e < 1:  # In front it hangs in a bow, and one sees in to its back.
                p[i, j, 1] -= 0.062 * (1 - e * e) ** 1.3 * (1 - i / 8)
                p[i, j, 2] += 0.014 * (1 - e * e) * (1 - i / 8)
            if e > 1:
                g = min(1.0, (e - 1) / 0.5)
                p[i, j, 1] -= 0.045 * g * g * (3 - 2 * g) * (1 - i / 8)
    return p


def arms(k, m, f, body, colour, lining, them):
    """The two sleeves of what hangs `by_the_shoulders`. Each goes out from the hole for the arm and falls, flat and a little turned, with
    creases where the elbow was. `them` are two times (seed, length, lean, half its breadth at the shoulder, at the cuff)."""
    smooth = lambda e: min(1.0, max(0.0, e)) ** 2 * (3 - 2 * min(1.0, max(0.0, e)))
    wave = lambda a, b, seed: float(noise([(a, b, 0.37 * seed)], int(seed))[0])
    for side, (seed, long, lean, top, cuff) in zip((-1, 1), them):
        row = body[0]
        o = row[row[:, 0].argmin() if side < 0 else row[:, 0].argmax()].copy()  # The point of the shoulder.
        o[1] = row[np.abs(row[:, 0] - o[0]) < 0.045][:, 1].max()
        high, c = (0.0, 0.05, 0.12, 0.21, 0.32, 0.42, 0.51, 0.60, 0.70, 0.775, 0.825, 0.870, 0.885, 0.935, 1.0), 12
        p, shade = np.zeros((c, len(high), 3)), np.ones((c, len(high)))
        before = 0.0
        for i, t in enumerate(high):
            free = smooth(t / 0.30)
            x = o[0] + side * 0.016 * free + lean * t * t - side * 0.034 * (1 - free) + 0.007 * sin(7 * t + seed) * free
            y = o[1] + 0.006 - top * (1 - free) - (long * t + 0.030) * (0.35 + 0.65 * free) * min(1.0, t * 30 + 0.2)
            wide = top + (cuff - top) * t**0.7
            # It hangs before the body, and so lies on whatever of that stands out there.
            near = (np.abs(body[..., 0] - x) < wide * 0.9) & (np.abs(body[..., 1] - y) < 0.05)
            front = float(body[..., 2][near].max()) if near.any() else 0.05
            before = max(front, before * 0.97) if i else front
            z = (o[2] + 0.004) * (1 - free) + free * (before + 0.17 * wide + 0.003)
            turn_ = (0.22 + 0.20 * sin(2.3 * t + seed)) * free
            way1 = vec(0.10 * side, 1, 0) * (1 - free) + vec(side * cos(turn_), 0.30 * (1 - free), sin(turn_)) * free
            way1 = way1 / np.linalg.norm(way1)
            way2 = vec(0, 0, 1) * (1 - free) + vec(-side * sin(turn_), 0, cos(turn_)) * free
            for j in range(c):
                a = 2 * pi * j / c
                elbow = exp(-(((t - 0.52) / 0.12) ** 2))
                fold = 0.22 * wave(a * 1.1 + 2.0, t * 5.5, seed) + 0.30 * elbow * sin(26 * t + 2.2 * sin(a + seed)) + 0.12 * sin(3 * a + 4 * t + seed) * free
                q = vec(x, y, z) + way1 * wide * cos(a) * (1 + 0.5 * fold * free) + way2 * 0.18 * wide * sin(a) * (1 + 1.5 * fold)
                # No two ends of a sleeve hang level.
                q[1] += min(1.0, max(0.0, t - 0.72) / 0.15) * (0.005 * cos(a) * side - 0.013 * sin(a) + 0.005 * sin(2 * a + seed))
                q[2] = max(q[2], 0.036)
                p[j, i] = q
                shade[j, i] = (1 + 0.45 * fold) * (0.72 if i == 0 else 1.0) * (0.50 if t == 0.87 else 1.0)
        uv = lambda i, j: (2 * top * i / c, long * high[j])
        turned_ = outward(p[:, 2:])
        k.tint(m, colour, 0.0)
        lay(m, f, p[:, :12], uv, turned_, wrap=True, tones=shade[:, :12], tol=0)
        k.tint(m, lining, 0.0)
        lay(m, f, p[:, 11:], lambda i, j: uv(i, j + 11), turned_, wrap=True, tones=shade[:, 11:], tol=0)
        k.tint(m, lining * 0.45, 0.0)
        m.face([f.at(*p[i, -1]) for i in range(c)], -f.y, [(0.02 * i, 0) for i in range(c)])


def coat(k, f):
    """Her best coat, over two pegs so that it keeps its shape. It is laced down to the waist, and turned out at the neck and at the cuffs."""
    colour, lining = RUSSET * 1.15, vec(0.225, 0.155, 0.098)
    rows = by_the_shoulders(7, 1.10, 1.62, 0.45, 0.28, 0.006, 0.034, 0.018, 0.10, rail=CAP)
    used = lambda s, t: 1 + 0.10 * np.sin(5 * s + 2) * np.sin(7 * t + 1) + 0.14 * np.clip(1 - t / 0.2, 0, 1)
    p = fell(k.wool, f, rows, colour, 1.10, 1.3, k, mud=0.6, worn=used, fine=(25, 41), used=0.026).transpose(1, 0, 2)
    c = p.shape[1]
    ring = p[0][round(c * 0.315): round(c * 0.69)] + vec(0, 0.006, 0.004)
    tube = np.array([[ring[j] + 0.0135 * vec(0, cos(a), sin(a)) for j in range(len(ring))] for a in np.linspace(0, 2 * pi, 7)[:-1]])
    k.tint(k.wool, lining, 0.0)
    lay(k.wool, f, tube, lambda i, j: (i * 0.014, j * 0.02), outward(tube), wrap=True, tol=0)
    mid = c // 2
    k.tint(k.wool, colour * 0.16, 0.0)
    for i in range(12):
        (a, b), (d, e) = ((f.at(*(p[q, mid] + vec(x * 0.0035 * (1 + 2.2 * (1 - q / 12) ** 3), 0, 0.0042))) for x in (-1, 1)) for q in (i, i + 1))
        k.wool.face([a, b, e, d], f.z, [(0, 0), (0.01, 0), (0.01, 0.05), (0, 0.05)])
    for i in range(1, 11):
        a, b = p[i, mid] + vec(-0.011, 0.005, 0.0035), p[i, mid] + vec(0.011, -0.003, 0.0035)
        k.pole(f.at(*a), f.at(*b), 0.0016, PALE * 0.45, k.rope_batch, 3, 1.0, ends=False)
    arms(k, k.wool, f, p, colour * 1.06, lining, ((52, 0.56, 0.035, 0.067, 0.056), (53, 0.58, -0.050, 0.066, 0.054)))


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
    """A felt hat with a high crown, hung up by it. The brim has given way where he always took hold of it, and there is a greasy cord round it."""
    n, tone = 22, vec(0.118, 0.082, 0.056)
    rows = [(0.0, 0.168), (0.030, 0.166), (0.052, 0.150), (0.066, 0.110), (0.082, 0.060), (0.094, 0.020), (0.108, 0.006), (0.140, 0.000), (0.178, -0.002)]
    p = np.zeros((n, len(rows), 3))
    for i in range(n):
        a = 2 * pi * i / n
        for j, (d, h) in enumerate(rows):
            brim = max(0.0, d - 0.10) / 0.078
            dent = 0.016 * np.exp(-((a - 1.35) / 0.55) ** 2) * max(0.0, 1 - abs(h - 0.12) / 0.07)
            p[i, j] = ((d - dent) * cos(a) * 0.95, (d - dent) * sin(a) * 1.05, h + brim * (0.034 * cos(2 * a + 0.5) + 0.030 * sin(a) + 0.010 * sin(5 * a)) + 0.004 * sin(3 * a + 9 * d))
    k.tint(k.wool, tone, 0.0)
    shade = np.array([1.06, 1.04, 1.0, 0.94, 0.98, 0.72, 0.92, 1.04, 1.16])[None].repeat(n, 0) * (1 + 0.10 * np.sin(3 * np.linspace(0, 2 * pi, n + 1)[:-1] + 1))[:, None]
    out = outward(p)
    lay(k.wool, f, p, lambda i, j: (i * 0.04, j * 0.04), out, 0.003, wrap=True, tones=shade, tol=0.002)
    lay(k.wool, f, p[:, 4:], lambda i, j: (i * 0.04, j * 0.04), -out, 0.003, wrap=True, tones=shade[:, 4:] * 0.8, tol=0.002)
    ring = [f.at(*(p[i % n, 5] * vec(1.045, 1.045, 1) + vec(0, 0, 0.004))) for i in range(n + 1)]
    for a, b in zip(ring[::2], ring[2::2]):
        k.pole(a, b, 0.0045, tone * 2.4, k.rope_batch, 4, 1.0, ends=False, spread=0)


def purse(k, f):
    """A belt with a bag and the keys of a house that stands in water."""
    belt = vec(0.085, 0.045, 0.024)
    # Doubled over the peg: two lengths that lie nearly on each other, the one in front turning a little, and its tongue beyond the buckle.
    for front, points in ((0, ((0.000, 0.004, -0.004), (-0.012, -0.020, -0.006), (-0.019, -0.13, -0.002), (-0.015, -0.27, 0.002), (-0.004, -0.38, 0.010), (0.004, -0.45, 0.016))),
                          (1, ((0.000, 0.004, 0.004), (0.011, -0.022, 0.006), (0.015, -0.11, 0.010), (0.010, -0.22, 0.016), (0.012, -0.34, 0.017), (0.006, -0.45, 0.020))),
                          (2, ((0.012, -0.235, 0.022), (0.021, -0.30, 0.026), (0.024, -0.38, 0.021), (0.020, -0.455, 0.027)))):
        old = None
        for j, c in enumerate(points):
            p = f.at(*c)
            if old is not None:
                k.beam(old, p, 0.0036, 0.021 if front < 2 else 0.018, belt * (0.8, 1.0, 1.25)[front], up=unit(f.x + f.z * (0.0, 0.35, -0.3)[front] * sin(1.3 * j)), m=k.hide, chip=0, ends=j == len(points) - 1)
            old = p
    ring_of(k, f.at(0.011, -0.228, 0.022), f.x, f.y, 0.017, 0.0026, LATTEN * 0.5, k.brass, 8, 4)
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
    k.tint(k.walnut, wood, 0.0)
    lay(k.walnut, f, p, lambda i, j: (j * 0.02, i * 0.05), side)
    k.tint(k.walnut, wood * 0.55, 0.0)
    lay(k.walnut, f, p * vec(0.985, 1, 0.90) + vec(0, 0.006, 0), lambda i, j: (j * 0.02, i * 0.05), -side)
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
    k.tint(k.holland, vec(0.235, 0.118, 0.062), 0.0)
    sail = np.zeros((6, 5, 3))
    for i, e in enumerate(np.linspace(0.02, 0.98, 6)):
        for j, h in enumerate(np.linspace(0, 1, 5)):
            top = vec(-0.02, 0.252, -0.15) * (1 - e) + vec(0.14, 0.252, 0.15) * e
            sail[i, j] = top + vec(0.055 * sin(pi * h * 0.8) * (0.5 + 0.5 * sin(pi * e)), -0.205 * h + 0.012 * sin(pi * e) * h, -0.022 * sin(pi * h * 0.8))
    for side_ in (1, -1):
        lay(k.holland, f, sail, lambda i, j: (i * 0.06, j * 0.05), side_, 0.002, tones=np.repeat(np.array([[0.86, 1.05, 1.1, 0.92, 0.80]]), 6, 0) if side_ > 0 else None, tol=0.002)
    for q in (p[0, n // 2], p[-1, n // 2], p[4, 0], p[4, -1], p[10, 0], p[10, -1]):
        k.pole(f.at(*(q + vec(0, 0.004, 0))) if abs(q[0]) < 0.3 else f.at(q[0], q[1] + 0.05, q[2]), mast, 0.0012, HEMP * 0.6, k.rope_batch, 3, 1.0, ends=False)


# ------------------------------------------------------------------------------------------------- along the northern wall
def dresser(r):
    """A cupboard with a shelf over it: the pewter that was her mother's, and what one washes with."""
    k, q = r.k, r.k.r
    f = place(10.18, 0, 21.21)
    wide, deep, high = 1.18, 0.43, 0.92
    wood = W(vec(0.300, 0.186, 0.086))
    for x in (0.0, wide - 0.055):
        for z in (0.0, deep - 0.055):
            slab(k, f, (x, x + 0.055), (0.0, high - 0.03), (z, z + 0.055), wood, chip=0.006)
    for y in ((0.325, 0.365), (high - 0.075, high - 0.03)):
        slab(k, f, (0.05, wide - 0.05), y, (deep - 0.030, deep - 0.004), wood * 0.95, chip=0.004, grain=0)
    slab(k, f, (wide / 2 - 0.030, wide / 2 + 0.030), (0.36, high - 0.07), (deep - 0.030, deep - 0.005), wood, chip=0.004, grain=1)
    for x, s in ((0.0, -90), (wide, 90)):
        panels(k, f.on(x, 0, 0, turn=s), *(((-deep + 0.055, -0.055), (0.34, high - 0.03)) if s > 0 else ((0.055, deep - 0.055), (0.34, high - 0.03))), 1, wood, rail=0.045, fold=False)
    for a, b in ((0.0, 0.5), (0.5, 1.0)):
        slab(k, f, (-0.03, wide + 0.03), (high - 0.03, high), ((deep + 0.03) * a, (deep + 0.03) * b - 0.002), wood * 1.1, chip=0.007, grain=0, m=k.top)
        slab(k, f, (0.02, wide - 0.02), (0.115, 0.145), (deep * a + 0.01, deep * b - 0.01), wood * 0.85, chip=0.005, grain=0)
    k.plain(k.oak, f, (0.02, wide - 0.02), (0.33, 0.345), (0.01, deep - 0.02), wood * 0.5, skip="ulrbf")
    k.plain(k.oak, f, (0.04, wide - 0.04), (0.0, 0.36), (0.004, 0.02), wood * 0.5, skip="ulrbd")
    # Two doors, each of three boards on long straps of iron, and the button between them that keeps both shut.
    for side_, far_ in ((1, 0.058), (-1, wide - 0.058)):
        x, y0, y1 = far_, 0.368, high - 0.078
        for share in (q.uniform(0.28, 0.34), q.uniform(0.34, 0.40), None):
            to = x + side_ * (share * 0.50 if share else 0) if share else far_ + side_ * 0.499
            k.tint(k.walnut, wood * q.uniform(0.94, 1.06), 0.02)
            a, b = sorted((x, to))
            slab(k, f, (a + 0.0012, b - 0.0012), (y0 + q.uniform(0, 0.003), y1 - q.uniform(0, 0.003)), (deep - 0.024, deep - 0.008 + q.uniform(0, 0.003)), wood * q.uniform(0.94, 1.06), chip=0.003, grain=1, spread=0.03)
            x = to
        for y in (y0 + 0.085, y1 - 0.085):
            run = [(0.0, 0.015), (0.10, 0.013), (0.30, 0.0085), (0.345, 0.010), (0.365, 0.0), ]
            pts = [(far_ + side_ * (d - 0.035), y + h) for d, h in run] + [(far_ + side_ * (d - 0.035), y - h) for d, h in run[-2::-1]]
            k.tint(k.iron, IRON * 1.15, 0.1)
            z = deep - 0.0015
            k.iron.face([f.at(u, v, z) for u, v in pts], f.z, pts)
            for (u, v), (u1, v1) in zip(pts, pts[1:]):
                k.iron.face([f.at(u, v, z), f.at(u1, v1, z), f.at(u1, v1, z - 0.005), f.at(u, v, z - 0.005)], f.way(0, 1 if v + v1 > 2 * y else -1, 0), [(u, 0), (u1, 0), (u1, 0.005), (u, 0.005)], tones=[1.5, 1.5, 0.7, 0.7])
            for d in (0.02, 0.13, 0.25):
                turned(k, f.on(far_ + side_ * d, y, z, pitch=90), [(0.0055, 0.0), (0.0035, 0.0030), (0.0, 0.0035)], IRON * 1.9, 5, k.iron)
    slab(k, f.on(wide / 2, 0.64, deep - 0.005, roll=-12), (-0.052, 0.052), (-0.012, 0.012), (0.0, 0.014), wood * 0.72, chip=0.004, grain=0)
    turned(k, f.on(wide / 2, 0.64, deep + 0.009, pitch=90), [(0.006, 0.0), (0.0, 0.003)], IRON * 2, 6, k.iron)
    k.solid(f, (0, wide), (0, deep), (0, high))
    # Below stand a kettle, a crock and a pail; on top the basin with its ewer.
    copper_kettle(k, f.on(0.30, 0.145, 0.22, turn=30))
    crock(k, f.on(0.66, 0.145, 0.21), 0.088, 0.155, SALT * 0.75)
    t = f.on(0, high, 0)
    # The basin is beaten latten, and there is a little water left in it.
    k.tint(k.glaze, vec(0.52, 0.335, 0.125), 0.0)
    k.lathe(k.glaze, t.on(0.80, 0.0, 0.245), [(0.0, 0.003), (0.10, 0.0), (0.135, 0.040), (0.170, 0.058), (0.172, 0.063), (0.134, 0.047), (0.108, 0.020)], 24)
    k.tint(k.glaze, vec(0.27, 0.200, 0.095), 0.0)
    k.lathe(k.glaze, t.on(0.80, 0.0, 0.245), [(0.110, 0.0215), (0.07, 0.0212), (0.0, 0.0212)], 24)
    ewer(k, t.on(0.53, 0.0, 0.18, turn=40))
    folded(k, t.on(0.20, 0.0, 0.25, turn=6), 0.30, 0.23, 4, (PALE * 1.05, PALE * 0.88, vec(0.42, 0.34, 0.23), PALE), thick=0.034)
    # A comb of box with teeth on both sides, and a mirror of tin no larger than a hand.
    g = t.on(1.02, 0.0, 0.33, turn=-28)
    wood2 = W(vec(0.46, 0.33, 0.17))
    slab(k, g, (-0.048, 0.048), (0.0, 0.007), (-0.007, 0.007), wood2, chip=0.001)
    for x in np.linspace(-0.045, 0.045, 15):
        for s in (-1, 1):
            k.tint(k.walnut, wood2, 0.05)
            k.walnut.face([g.at(x - 0.0019, 0.005, s * 0.006), g.at(x + 0.0019, 0.005, s * 0.006), g.at(x + 0.0008, 0.004, s * 0.030), g.at(x - 0.0008, 0.004, s * 0.030)], g.y, [(0, 0), (0.004, 0), (0.004, 0.02), (0, 0.02)])
    g = t.on(1.05, 0.088, 0.07, pitch=78)
    turned(k, g, [(0.0, -0.010), (0.086, -0.010), (0.090, 0.0), (0.084, 0.008), (0.066, 0.004)], W(vec(0.17, 0.085, 0.04)), 20)
    # It is round as a lid, and the whole room is in it, with the window in the middle.
    gl, n = ((0.068, 0.003, 0.49), (0.046, 0.0115, 0.30), (0.0, 0.0165, 0.0)), 20
    k.tint(k.mirror, vec(1, 1, 1) * 1.9, 0.0)
    for (d0, y0, s0), (d1, y1, s1) in zip(gl, gl[1:]):
        for e in range(n):
            a, b = 2 * pi * e / n, 2 * pi * (e + 1) / n
            k.mirror.face([g.at(d * cos(t), y, d * sin(t)) for d, y, t in ((d0, y0, a), (d0, y0, b), (d1, y1, b), (d1, y1, a))], g.y, [(0.5 + c * cos(t), 0.5 + c * sin(t)) for c, t in ((s0, a), (s0, b), (s1, b), (s1, a))])
    # Two shelves on the wall with a rail before the plates.
    for y, n in ((1.33, 4), (1.70, 0)):
        slab(k, f, (-0.02, wide + 0.02), (y - 0.022, y), (0.0, 0.175), wood * 0.95, chip=0.005, grain=0, m=k.top)
        for x in (0.10, wide - 0.10):
            bracket(k, f.on(x, y - 0.022, 0), wood * 0.85, high=0.19 if n == 0 else 0.15)
    # The plates stand behind a lath that is let into the two ends.
    k.beam(f.at(-0.012, 1.42, 0.160), f.at(wide + 0.012, 1.42, 0.160), 0.012, 0.016, wood, chip=0.002)
    for x in (-0.022, wide + 0.022):
        slab(k, f, (x - 0.011, x + 0.011), (1.285, 1.50), (0.0, 0.178), wood * 0.9, chip=0.006, grain=1)
    for x, rr, m, tone in ((0.17, 0.125, None, LEAD * 1.15), (0.455, 0.135, None, LEAD), (0.74, 0.115, k.glaze, vec(0.45, 0.33, 0.17)), (1.00, 0.110, None, LEAD * 1.1)):
        plate(k, f.on(x, 1.332 + rr * 0.985, 0.060, pitch=77), rr, tone, m)
    for x, kind in ((0.10, "jug"), (0.29, "beaker"), (0.38, "beaker"), (0.60, "box"), (0.86, "crock"), (1.06, "jug2")):
        g = f.on(x, 1.70, 0.09, turn=q.uniform(-40, 40))
        if kind == "beaker":
            beaker(k, g, 0.92, CLAY * q.uniform(0.75, 1.1), k.glaze)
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
        slab(k, w, (x - 0.012, x + 0.012), (1.35, 1.41), (0.016, 0.13), W(WAINSCOT), chip=0.004)
    over_rail(k, k.towel, w.on(0, 0, 0.10), (0.05, 0.43), 1.383, 0.55, 0.72, lambda s, t: (s * 0.5, t * 0.5), vec(1.1, 1.06, 0.98), r=0.028, seed=1)


def bracket(k, f, wood, deep=0.145, high=0.19, thick=0.022):
    """What carries a shelf: a foot on the wall, an arm, and a strut between them."""
    half_ = thick / 2
    slab(k, f, (-half_, half_), (-high, 0.0), (0.0, 0.018), wood, chip=0.002, grain=1)
    slab(k, f, (-half_, half_), (-0.020, 0.0), (0.018, deep), wood, chip=0.002, grain=2)
    k.beam(f.at(0, -high + 0.030, 0.012), f.at(0, -0.014, deep - 0.030), thick * 0.8, 0.018, wood * 0.92, chip=0.0, ends=False)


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
    k.lathe(k.clay, HOUSE.on(*within(p)), [(0.0, -r), (r * 0.90, -r * 0.48), (r * 0.90, r * 0.48), (0.0, r)], 6)


def crock(k, f, r, high, colour):
    k.tint(k.glaze, colour, 0.06)
    k.lathe(k.glaze, f, [(0.0, 0.0), (r * 0.70, 0.0), (r * 0.98, high * 0.42), (r, high * 0.62), (r * 0.80, high * 0.90), (r * 0.86, high), (r * 0.76, high), (r * 0.72, high * 0.85), (0.0, high * 0.7)], 14)


def ewer(k, f):
    k.tint(k.brass, LATTEN * 0.95, 0.0)
    k.lathe(k.brass, f, [(0.0, 0.0), (0.050, 0.0), (0.052, 0.010), (0.024, 0.032), (0.026, 0.045), (0.062, 0.085), (0.070, 0.120), (0.052, 0.165), (0.026, 0.195), (0.025, 0.225), (0.036, 0.245), (0.030, 0.246), (0.0, 0.21)], 22)
    handle(k, f.on(0, 0, 0, turn=180), 0.030, 0.105, 0.235, 0.060, 0.0065, LATTEN * 0.9, k.brass)
    old = f.at(0.058, 0.095, 0)
    for x, y in ((0.095, 0.115), (0.108, 0.160), (0.120, 0.205), (0.140, 0.222)):
        new = f.at(x, y, 0)
        k.pole(old, new, 0.0095, LATTEN * 0.9, k.brass, 7, 0.85, ends=x > 0.13)
        old = new


def folded(k, f, x, z, count, tones, m=None, thick=0.030):
    """Linen in a pile. In front one sees the round folds, at the sides the layers, and each piece has sunk in its own way."""
    m = m or k.holland
    q, y, n = k.r, 0.0, 7
    low = np.zeros(n)
    for j in range(count):
        a, b = x * q.uniform(0.84, 1.0) / 2, z * q.uniform(0.86, 1.0) / 2
        g = f.on(q.uniform(-0.012, 0.012), 0, q.uniform(-0.010, 0.010), turn=q.uniform(-7, 7))
        h = thick * q.uniform(0.75, 1.30)
        s = np.linspace(-1, 1, n)
        # Its top sinks towards the ends, where there is less below it.
        top = low.mean() * 0.35 + low * 0.65 + h * (1 - 0.30 * np.abs(s) ** 3) + 0.0035 * np.sin(3.1 * s + 2.2 * j) * (j + 1) ** 0.5
        pro = ((-1.0, 0.10, 0.70), (-1.0, 0.85, 0.9), (-0.86, 1.0, 1.0), (0.25, 1.05, 1.03), (0.78, 1.0, 1.0), (0.95, 0.84, 1.0), (1.03, 0.50, 0.92), (0.96, 0.17, 0.70), (0.80, 0.02, 0.40))
        p = np.array([[((a - 0.007 * abs(e) ** 6) * e, low[i] + (top[i] - low[i]) * h_, b * d + 0.0030 * sin(4.3 * e + j * 2) * (d > 0.5)) for d, h_, _ in pro] for i, e in enumerate(s)])
        k.tint(m, tones[j % len(tones)], 0.03)
        side = 1 if ways_of(p)[n // 2, 3][1] > 0 else -1
        lay(m, g, p, lambda i, c: (i * 0.045, c * 0.05), side, 0.0, tones=np.array([[c for *_, c in pro]] * n), tol=0.0008)
        # The ends: how often it was folded.
        for i, e in ((0, -1), (n - 1, 1)):
            for h0, h1, t0, t1 in ((0.03, 0.27, 0.5, 1.0), (0.27, 0.33, 0.45, 0.45), (0.33, 0.60, 1.0, 0.95), (0.60, 0.66, 0.45, 0.45), (0.66, 1.0, 1.0, 1.0)):
                at = lambda d, h_: g.at(a * e, low[i] + (top[i] - low[i]) * h_, b * d)
                m.face([at(-0.97, h0), at(0.97 - 0.20 * (abs(h0 - 0.5) * 2) ** 2.5, h0), at(0.97 - 0.20 * (abs(h1 - 0.5) * 2) ** 2.5, h1), at(-0.97, h1)], g.x * e, [(0, h0 * h), (2 * b, h0 * h), (2 * b, h1 * h), (0, h1 * h)], tones=[t0, t0, t1, t1])
        low = top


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
    # It leans on the wall, so that nobody sees in behind it.
    g = f.on(0.0, 0.0, 0.055, pitch=-9)
    k.plain(k.oak, g, (-0.125, 0.125), (0.0, 0.25), (-0.012, 0.0), wood, skip="f")
    k.saint.brush = vec(1.6, 1.55, 1.5)
    k.saint.face([g.at(x_, y_, 0.0015) for x_, y_ in ((-0.110, 0.015), (0.110, 0.015), (0.110, 0.235), (-0.110, 0.235))], g.z, [(0, 1), (1, 1), (1, 0), (0, 0)])
    for a, b in (((-0.118, 0.008), (0.118, 0.008)), ((-0.118, 0.242), (0.118, 0.242)), ((-0.118, 0.0), (-0.118, 0.25)), ((0.118, 0.0), (0.118, 0.25))):
        k.beam(g.at(*a, 0.006), g.at(*b, 0.006), 0.016, 0.018, W(vec(0.42, 0.27, 0.08)), up=g.z, chip=0.003)
    # A short thick candle in a bowl of water, behind a screen of pierced clay, as one has where there is straw.
    l = f.on(0.158, 0.0, 0.092)
    k.tint(k.glaze, CLAY * 1.5, 0.0)
    k.lathe(k.glaze, l, [(0.0, 0.0), (0.040, 0.0), (0.050, 0.022), (0.052, 0.030), (0.044, 0.030), (0.0, 0.014)], 12)
    k.tint(k.wax, vec(0.66, 0.56, 0.40), 0.0)
    k.lathe(k.wax, l, [(0.025, 0.012), (0.019, 0.022), (0.0175, 0.046), (0.0150, 0.052), (0.011, 0.049), (0.0, 0.046)], 12)
    k.pole(l.at(0, 0.045, 0), l.at(0.001, 0.060, 0), 0.0014, vec(0.05, 0.045, 0.04), k.iron, 4, 1.0)
    flame(r.evening, l.on(0, 0.056, 0), 95_000)
    # It has burnt there for years, and the lime above it is brown with its smoke.
    to = w.f
    here = lambda p: ((p - to.o) @ to.x - x - 0.155, (p - to.o) @ to.y - 1.40, (p - to.o) @ to.z)

    def plume(p, n):
        a, b, c = here(p)
        return (np.abs(a) < 0.24) & (b > 0.12) & (b < 0.80) & (np.abs(c) < 0.03)

    def soot(p):
        a, b, _ = here(p)
        wide_ = 0.045 + 0.10 * b
        return 0.07 * np.exp(-((a + 0.02 * sin(9 * b)) / wide_) ** 2) * np.clip((b - 0.12) / 0.12, 0, 1) * np.clip(1 - b / 0.80, 0, 1) ** 0.6

    evenly(k.plaster, FINE["plaster"], [x[:3] for x in r.evening.lights])
    finer(k.oak, 0.22, lambda p, n: (np.linalg.norm(p - l.o, axis=1) < 0.85) & (p[:, 1] > 1.10) & (p[:, 1] < 2.15))
    smudge(k.plaster, 0, soot, plume)
    # Her beads, on a nail below.
    c = f.at(-0.10, -0.030, 0.145)
    old = None
    for j in range(20):
        a = 2 * pi * j / 20
        p = c + f.way(0.030 * sin(a) + 0.006 * sin(3 * a), -0.088 + 0.088 * cos(a), 0.0)
        if old is not None:
            k.pole(old, p, 0.0020, HEMP * 0.8, k.rope_batch, 3, 1.0, ends=False)
        old = p
        bead(k, p, 0.0086 if j % 5 else 0.0108, vec(0.16, 0.055, 0.032) if j % 5 else vec(0.42, 0.30, 0.15))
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
    stick(r, g.on(-0.055, 0.47, 0.03), 95_000, 0.05, s=0.8)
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
            for j in range(7):
                e = 2 * pi * j / 6
                q = p + way * s + HOUSE.way(0, 0.028 * cos(e), 0.028 * sin(e))
                if old is not None:
                    k.pole(old, q, 0.0050, HEMP * 0.6, k.rope_batch, 3, 1.0, ends=False)
                old = q
        k.pole(p + UP * 0.028, p + UP * 0.05 + HOUSE.way(0, 0, -0.07), 0.0045, HEMP * 0.6, k.rope_batch, 4, 1.0, ends=False)
        k.pole(p + UP * 0.045 + HOUSE.way(0, 0, -0.13), p + UP * 0.055 + HOUSE.way(0, 0, -0.05), 0.007, IRON, k.iron, 5, 1.0)


# ------------------------------------------------------------------------------------------------- the corners by the window
def tuft(k, f, s, tone, seed):
    """Wool that has been teased and not yet spun."""
    r = np.random.default_rng(300 + seed)
    n, rows = 10, 6
    p = np.zeros((n, rows, 3))
    for j, t in enumerate(np.linspace(0.08, 1, rows)):
        for i in range(n):
            a = 2 * pi * i / n
            e = s * sin(pi * min(t, 0.97)) ** 0.6 * (1 + 0.16 * sin(2 * a + seed) + r.uniform(-0.13, 0.13))
            p[i, j] = (e * cos(a), -s * 0.62 * cos(pi * t) + r.uniform(-0.07, 0.07) * s, e * sin(a))
    k.tint(k.fleece, tone, 0.05)
    lay(k.fleece, f, p, lambda i, j: (i * 0.04, j * 0.04), outward(p), wrap=True, tol=0.004)


def spinning(r):
    """A great wheel would not go up the stair. This is the small one, with its distaff, and wool in a basket."""
    k, q = r.k, r.k.r
    f = place(14.02, 0, 26.72, -72)
    wood = W(vec(0.275, 0.182, 0.100))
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
        k.beam(hub + f.way(rr * cos(u), rr * sin(u), 0), hub + f.way(rr * cos(v), rr * sin(v), 0), 0.040, 0.026, wood * 1.1, up=f.way(cos((u + v) / 2), sin((u + v) / 2), 0), chip=0, ends=False, spread=0.04)
    for j in range(10):
        u = 2 * pi * j / 10 + 0.1
        k.pole(hub + f.way(0.03 * cos(u), 0.03 * sin(u), 0), hub + f.way(0.277 * cos(u), 0.277 * sin(u), 0), 0.0065, wood, n=6, thin=1.0, ends=False)
    k.pole(hub - f.z * 0.075, hub + f.z * 0.075, 0.010, IRON, k.iron, 6, 1.0)
    turned(k, f.on(0.20, 0.80, 0, pitch=90), [(0.0, -0.032), (0.030, -0.030), (0.038, 0.0), (0.030, 0.030), (0.0, 0.032)], wood, 10)
    # The spindle with its flyer, the band, and the distaff with flax on it.
    for z in (-0.07, 0.07):
        k.pole(f.at(-0.27, 0.36, z), f.at(-0.27, 0.62, z), 0.011, wood, n=7, thin=0.8)
    k.pole(f.at(-0.27, 0.56, -0.13), f.at(-0.27, 0.56, 0.11), 0.005, IRON * 1.3, k.iron, 5, 1.0)
    turned(k, f.on(-0.27, 0.56, 0, pitch=90), [(0.0, -0.050), (0.022, -0.048), (0.012, -0.040), (0.020, 0.0), (0.012, 0.040), (0.022, 0.048), (0.0, 0.050)], PALE * 0.8, 10, k.holland)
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
    # Flax, combed and wound about the stick, soft and grey-blond, with a ribbon round it.
    k.tint(k.straw, vec(0.40, 0.325, 0.215), 0.0)
    n = 15
    p = np.zeros((n, 10, 3))
    for i in range(n):
        a = 2 * pi * i / n
        for j, (d_, h) in enumerate(((0.012, -0.030), (0.030, 0.0), (0.050, 0.035), (0.060, 0.080), (0.058, 0.125), (0.050, 0.165), (0.040, 0.205), (0.027, 0.240), (0.015, 0.268), (0.003, 0.285))):
            e = d_ * (1 + 0.05 * sin(5 * a + 3 * h) + 0.04 * sin(2 * a + 1)) * (0.90 if j in (4, 6) else 1)
            p[i, j] = (e * cos(a), h + (0.012 * sin(7 * a) if j == 0 else 0), e * sin(a))
    lay(k.straw, g, p, lambda i, j: (j * 0.035, i * 0.022), outward(p), wrap=True, tones=np.tile(np.array([0.5, 0.75, 0.95, 1, 0.80, 1, 0.82, 1, 1, 1]), (n, 1)))
    for y, rr_ in ((0.125, 0.0545), (0.205, 0.0375)):
        ring_of(k, g.at(0, y, 0), g.x, g.z, rr_, 0.0042, MADDER * 1.2, k.wool, 13, 4)
    k.pole(g.at(0.03, 0.03, 0.02), f.at(-0.27, 0.56, 0.11), 0.0015, PALE, k.holland, 3, 1.0, ends=False)
    k.solid(f, (-0.42, 0.50), (-0.17, 0.17), (0, 1.0))
    # Where she sits at it, and the basket.
    s_ = place(13.42, 0, 26.35)
    tripod(k, s_, 0.44, 0.16)
    # On it the two cards with which she teases the wool, and what was between them.
    for g, tone in ((s_.on(-0.035, 0.4465, 0.035, turn=28), 1.0), (s_.on(0.045, 0.467, -0.020, turn=-35, pitch=9), 0.85)):
        slab(k, g, (-0.095, 0.095), (0.0, 0.010), (-0.055, 0.055), W(vec(0.33, 0.235, 0.135)) * tone, chip=0.002, grain=0)
        slab(k, g, (-0.088, 0.088), (-0.006, 0.0), (-0.048, 0.048), IRON * 1.6, m=k.iron, chip=0, grain=0)
        k.pole(g.at(0, 0.005, 0.045), g.at(0, 0.012, 0.165), 0.0095, W(vec(0.30, 0.205, 0.115)) * tone, n=6, thin=0.85)
    tuft(k, s_.on(0.01, 0.468, 0.055, turn=20), 0.040, vec(0.80, 0.74, 0.63), 21)
    b = place(14.55, 0, 26.09)
    round_basket(k, b, 0.19, 0.22, vec(1.0, 0.95, 0.85), n=16)
    for j in range(9):
        a_, d_ = 2.4 * j, 0.125 * ((j + 0.3) / 9) ** 0.5
        tuft(k, b.on(d_ * cos(a_), 0.185 + 0.045 * (1 - d_ / 0.13), d_ * sin(a_), turn=q.uniform(0, 90)), q.uniform(0.062, 0.078), (vec(0.84, 0.79, 0.69), vec(0.70, 0.64, 0.54), vec(0.78, 0.71, 0.59))[j % 3], j)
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
    k.tint(k.holland, vec(0.34, 0.27, 0.18), 0.0)
    lay(k.holland, b, p, lambda i, j: (i * 0.06, j * 0.04), outward(p), wrap=True, tones=grooves(p, outward(p), 1, 12.0, True))
    for j in range(4):
        a = 2 * pi * j / 4 + 0.5
        tip = b.at(0.13 * cos(a), 0.315 + 0.03 * sin(3 * a), 0.11 * sin(a))
        s = b.at(0.02 * cos(a), 0.265, 0.02 * sin(a))
        w_ = b.way(-sin(a), 0, cos(a)) * 0.045
        for e in (1, -1):
            k.tint(k.holland, vec(0.34, 0.27, 0.18), 0.03)
            k.holland.face([s, s + (tip - s) * 0.55 + w_ + UP * 0.012, tip, s + (tip - s) * 0.55 - w_ + UP * 0.012], UP * e, [(0, 0), (0.05, 0.06), (0, 0.13), (-0.05, 0.06)])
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
    k.tint(k.holland, vec(0.50, 0.42, 0.30), 0.0)
    lay(k.tick, g, p, lambda i, j: (i * 0.05, j * 0.11), outward(p), wrap=True)
    # Its end, rolled like a snail.
    old = None
    for j in range(27):
        a = 2 * pi * j / 10
        d = 0.112 * (1 - j / 29)
        new = g.at(d * cos(a) + 0.02, 0.918 + 0.012 * (1 - d / 0.11), d * sin(a))
        if old is not None:
            k.pole(old, new, 0.017, vec(0.95, 0.92, 0.86), k.tick, 4, 1.0, ends=False, spread=0.02)
        old = new
    for y in (0.23, 0.69):
        ring_of(k, g.at(0.02 * y, y, 0), g.x, g.z, 0.139, 0.006, HEMP * 0.75, k.rope_batch, 16, 4)
    k.drum(g, 0.16, (0, 0.92))


def under_the_bed(r):
    """A long box of thin boards that she pulls out by a loop of cord. It has no lid, and what is in it is black: she wears it on his day."""
    k = r.k
    f = place(10.36, 0, 24.37, 3)
    wood, high = W(vec(0.26, 0.175, 0.10)), 0.150
    for z in (0.0, 0.40):
        slab(k, f, (0.0, 0.62), (0.006, high), (z - 0.007, z + 0.007), wood * (1.0 if z else 0.8), chip=0.003, grain=0)
    for x in (0.0, 0.62):
        slab(k, f, (x - 0.008, x + 0.008), (0.006, high), (0.0, 0.40), wood * 0.92, chip=0.003, grain=2)
    folded(k, f.on(0.31, 0.050, 0.205), 0.55, 0.35, 2, (vec(0.060, 0.052, 0.054), vec(0.105, 0.088, 0.086)), m=k.wool, thick=0.042)
    for x in (0.03, 0.59):
        for y in (0.045, 0.110):
            k.tint(k.iron, IRON * 1.6, 0.1)
            k.iron.face([f.at(x + 0.0045 * cos(a), y + 0.0045 * sin(a), 0.4082) for a in np.linspace(0, 2 * pi, 6)[:-1]], f.z, [(0, 0)] * 5)
    old = None
    for j in range(8):
        a = pi * j / 7
        p = f.at(0.31 + 0.055 * cos(a), 0.095 - 0.055 * sin(a), 0.411 + 0.006 * sin(a))
        if old is not None:
            k.pole(old, p, 0.0045, HEMP * 0.8, k.rope_batch, 4, 1.0, ends=False, spread=0.02)
        old = p


def washing(r):
    """A rail on two feet by the fire, with what she has washed out in the basin: a kerchief and a cloth."""
    k = r.k
    f = place(12.30, 0, 24.36, 8)
    wood = W(vec(0.32, 0.225, 0.135))
    wide = 0.36
    for s in (-1, 1):
        k.pole(f.at(s * wide, 0.02, 0), f.at(s * wide, 0.95, 0), 0.014, wood, n=9, thin=0.92, ends=False)
        turned(k, f.on(s * wide, 0.95, 0), [(0.0130, 0.0), (0.0165, 0.008), (0.0165, 0.016), (0.0100, 0.026), (0.0, 0.029)], wood, 13)
        slab(k, f, (s * wide - 0.022, s * wide + 0.022), (0.0, 0.040), (-0.16, 0.16), wood * 0.9, chip=0.006, grain=2)
        k.pole(f.at(s * wide, 0.20, 0), f.at(s * wide, 0.04, 0.12), 0.008, wood, n=5)
        k.pole(f.at(s * wide, 0.20, 0), f.at(s * wide, 0.04, -0.12), 0.008, wood, n=5)
    for y in (0.93, 0.52):
        k.pole(f.at(-wide - 0.03, y, 0), f.at(wide + 0.03, y, 0), 0.0105, wood, n=9, thin=1.0)
    over_rail(k, k.holland, f, (-0.10, 0.30), 0.93, 0.26, 0.36, lambda s, t: (s * 0.40, t * 0.62), PALE * 1.05, r=0.012, n=16, wave=0.013, seed=3)
    # The kerchief that she has about her neck in the wind.
    fell(k.wool, f.on(-0.20, 0.930, 0), drape.over(31, 0.34, 0.50, 0.33, askew=0.12, edge=0.0105, gather=0.80, rows=24, across=20, bend=0.06, thick=0.012), vec(0.27, 0.212, 0.147), 0.83, 0.34, k, tol=0.0019)
    k.solid(f, (-wide - 0.03, wide + 0.03), (-0.10, 0.10), (0, 0.95))


def stores(r):
    """Tallow candles by the pound, hung by their wicks where no mouse gets at them, and what the rain has done to the wall."""
    k, q = r.k, r.k.r
    f = place(9.10, 1.66, 25.62, 90)
    k.pole(f.at(0, 0, 0), f.at(0, 0.012, 0.050), 0.0045, IRON, k.iron, 4, 1.0)
    for j in range(6):
        a = (j - 2.5) * 0.15
        top = f.at(0.002 * (j - 2.5), 0.006, 0.030)
        x, z = 0.105 * sin(a) + 0.004 * (j % 2), 0.016 + 0.015 * (j % 2)
        x *= 0.62
        k.pole(top, f.at(x * 0.95, -0.070, z), 0.0010, HEMP * 1.4, k.rope_batch, 3, 1.0, ends=False)
        k.pole(f.at(x * 0.95, -0.066, z), f.at(x * 1.08, -0.066 - q.uniform(0.185, 0.205), z), 0.0085, vec(0.78, 0.69, 0.48) * q.uniform(0.9, 1.05), k.wax, 7, 1.18)
    # Water has come in under the eaves more than one winter. A stain is darkest along its edge.
    def wet(p):
        u, y = (p - P(13.10, 0, 27.5))[0], p[1]
        low = 1.78 + 0.16 * abs(sin(4.1 * u + 0.6)) + 0.9 * u * u
        d = y - low
        return 0.0 if d < -0.05 else 0.36 * exp(-((d - 0.03) / 0.055) ** 2) + 0.15 * min(1.0, max(0.0, d / 0.05))
    inside = lambda p, n: (np.abs((p - P(13.10, 0, 27.5))[:, 0]) < 0.62) & (np.abs((p - P(13.10, 0, 27.5))[:, 2]) < 0.20) & (p[:, 1] > 1.5) & (p[:, 1] < 2.45)
    k.tint(k.clay, SOOT, 0.0)
    k.clay.face([P(u, y, 27.556) for u, y in ((12.7, 1.3), (13.9, 1.3), (13.9, 2.46), (12.7, 2.46))], -HOUSE.z, [(0, 0)] * 4)
    smudge(k.plaster, 0.115, wet, inside)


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
    k.tint(k.clay, vec(0.23, 0.225, 0.19), 0.0)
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
    g = place(13.10, 0.0, 27.27, 180).on(0, 0, 0, pitch=-15)
    w, h = 0.94, 0.60
    for a_, b_, c, d in ((0, w, 0.0, 0.045), (0, w, h - 0.045, h), (0, 0.045, 0.045, h - 0.045), (w - 0.045, w, 0.045, h - 0.045)):
        slab(k, g, (a_, b_), (c, d), (-0.012, 0.012), W(vec(0.25, 0.165, 0.095)), chip=0.004)
    slab(k, g, (w / 2 - 0.014, w / 2 + 0.014), (0.045, h - 0.045), (-0.012, 0.006), W(vec(0.25, 0.165, 0.095)), chip=0.003)
    sag = lambda x_, y_: -0.006 * sin(pi * min(1, max(0, (x_ % (w / 2)) / (w / 2)))) * sin(pi * y_ / h)
    k.tint(k.wool, vec(0.50, 0.37, 0.20), 0.0)
    for a_ in range(6):
        for b_ in range(3):
            c = [(0.03 + (w - 0.06) * (a_ + e) / 6, 0.03 + (h - 0.06) * (b_ + d) / 3) for e, d in ((0, 0), (1, 0), (1, 1), (0, 1))]
            # It is darker where the oil has run together, along the bars and below.
            k.wool.face([g.at(x_, y_, 0.0065 + sag(x_, y_)) for x_, y_ in c], g.z, c, tones=[0.80 + 0.22 * min(1, y_ / h * 1.6) - 0.10 * (a_ % 3 == 1) * sin(pi * y_ / h) for _, y_ in c])
    for x_ in np.linspace(0.05, w - 0.05, 9):
        for y_ in (0.034, h - 0.034):
            k.tint(k.iron, IRON * 1.6, 0.1)
            k.iron.face([g.at(x_ + 0.0035 * cos(t), y_ + 0.0035 * sin(t), 0.0140) for t in np.linspace(0, 2 * pi, 6)[:-1]], g.z, [(0, 0)] * 5)


def rush_mat(k, f, wide, deep, worn, curl, n, m, seed=14):
    """Plaits of rushes sewn together. Trodden grey and flat at `worn`, still a little green along the edges, and one corner stands up."""
    up = lambda x, z: 0.011 + 0.006 * max(0.0, float(noise([(x * 2.2, seed, z * 2.2)], 14)[0])) + 0.030 * max(0.0, (x * curl[0] - wide / 2 + 0.25) / 0.25) ** 2 * max(0.0, (z * curl[1] - deep / 2 + 0.25) / 0.25)
    grow = lambda x, z: (x + 0.010 * sin(9 * z + seed), z + 0.012 * sin(5 * x + seed))
    k.mat.brush = vec(1.02, 0.90, 0.78)
    for i in range(n):
        for j in range(m):
            c = [(-wide / 2 + wide * (i + a) / n, -deep / 2 + deep * (j + b) / m) for a, b in ((0, 0), (1, 0), (1, 1), (0, 1))]
            k.mat.brush = vec(1.02, 0.90, 0.78)
            k.mat.face([f.at(*(lambda x, z: (x, up(*e), z))(*grow(*e))) for e in c], f.y, [(z, x) for x, z in c],
                       tones=[0.78 + 0.34 * np.exp(-((x - worn[0]) / 0.42) ** 2 - ((z - worn[1]) / 0.24) ** 2) + 0.16 * float(noise([(x * 4, 1.0 + seed, z * 4)], 31)[0]) for x, z in c])
    edge = [(-wide / 2, -deep / 2), (wide / 2, -deep / 2), (wide / 2, deep / 2), (-wide / 2, deep / 2)]
    for (a, b), (c, d) in zip(edge, edge[1:] + edge[:1]):
        for e in range(5):
            s, t = ((a + (c - a) * (e + w) / 5, b + (d - b) * (e + w) / 5) for w in (0, 1))
            s_, t_ = grow(*s), grow(*t)
            k.pole(f.at(s_[0], up(*s) - 0.003, s_[1]), f.at(t_[0], up(*t) - 0.003, t_[1]), 0.009, vec(1.0, 0.92, 0.8), k.mat, 3, 1.0, ends=False)


def patten(k, f, seed):
    """A sole of alder on two blocks, with a strap of hide over the foot: one stands in the mud on it, and the shoe stays dry."""
    half_ = [(0.0, 0.150), (0.026, 0.128), (0.043, 0.085), (0.042, 0.040), (0.030, -0.010), (0.032, -0.060), (0.027, -0.098), (0.0, -0.112)]
    sole = half_ + [(-a, b) for a, b in half_[-2:0:-1]]
    wood = W(vec(0.27, 0.205, 0.135) * (1 + 0.06 * seed))
    k.tint(k.walnut, wood, 0.0)
    lift = lambda z: 0.046 + 0.020 * max(0.0, z / 0.15) ** 2
    k.walnut.face([f.at(a, lift(b) + 0.016, b) for a, b in sole], f.y, [(a, b) for a, b in sole], tones=[0.72 if b > 0.03 or b < -0.07 else 1.0 for _, b in sole])
    for (a, b), (c, d) in zip(sole, sole[1:] + sole[:1]):
        k.walnut.face([f.at(a, lift(b), b), f.at(c, lift(d), d), f.at(c, lift(d) + 0.016, d), f.at(a, lift(b) + 0.016, b)], f.way((a + c), 0, (b + d) * 0.35), [(0, b), (0, d), (0.016, d), (0.016, b)], tones=[0.55, 0.55, 1.0, 1.0])
    for z, wide in ((0.070, 0.036), (-0.065, 0.027)):
        slab(k, f, (-wide, wide), (0.0, lift(z) + 0.002), (z - 0.016, z + 0.016), wood * 0.55, chip=0, grain=0)
    arch = [(0.045 * cos(t), 0.046 + 0.058 * sin(t) ** 0.8) for t in np.linspace(0, pi, 8)]
    for s in (1, -1):
        k.tint(k.hide, vec(0.105, 0.062, 0.034) * (1 if s > 0 else 0.5), 0.0)
        for (a, b), (c, d) in zip(arch, arch[1:]):
            n_ = f.way(a + c, (b + d) - 0.092, 0) * s
            k.hide.face([f.at(a * (1 if s > 0 else 0.95), b, 0.030), f.at(c * (1 if s > 0 else 0.95), d, 0.030), f.at(c * (1 if s > 0 else 0.95), d - 0.004, 0.088), f.at(a * (1 if s > 0 else 0.95), b - 0.004, 0.088)], n_, [(b, 0), (d, 0), (d, 0.058), (b, 0.058)])


def underfoot(r):
    """Mats of rushes by the bed and before the chest, and her shoes: the soft ones where she gets up, and what she has under them in the street."""
    k = r.k
    rush_mat(k, place(10.42, 0, 24.86, 2), 1.55, 0.78, (0.15, -0.12), (1, 1), 14, 7)
    rush_mat(k, place(13.78, 0, 23.42, 93), 1.42, 0.72, (-0.10, 0.05), (1, -1), 9, 5, seed=5)
    patten(k, place(12.36, 0, 21.50, 172), 1)
    patten(k, place(12.26, 0, 21.53, 188), -1)
    boot(k, place(11.16, 0.014, 24.60, 160), 0.90, vec(0.17, 0.085, 0.045), seed=3, low=True)
    boot(k, place(11.29, 0.014, 24.55, 181), 0.90, vec(0.17, 0.085, 0.045), seed=4, low=True)


def make(r):
    dress(r.always)
    dress(r.evening)
    k = r.k
    deck(r)
    with made_of(k, SAWN, GREY, SAWN):
        r.joists(base=W(BEAM), boards=BEAM * 0.95)
    for side in r.w:
        r.hem(side)
        wainscot(r, side)
        high, r.high = r.high, 2.19
        with made_of(k, GREY, CLEFT):
            r.posts(side, 2.1, W(BEAM * 1.1), wide=0.16, thick=0.105)
        r.high = high
    # No two fields of a wall have yellowed alike.
    finer(k.plaster, 0.55, lambda p, n: np.ones(len(p), bool))
    smudge(k.plaster, 0, lambda p: 0.34 * min(1.0, max(0.0, 1.7 * float(noise([p * 1.15], 51)[0]) - 0.35)), lambda p, n: np.ones(len(p), bool))
    r.doorways(W(BEAM))
    r.windows(W(BEAM * 1.2))
    # What was made by different hands, in different years, is of different trees.
    for kinds, them in (((ELM,), (the_bed,)), ((CLEFT,), (by_the_bed, brazier, stores, cushioned_chest)), ((SAWN,), (by_the_window, from_home)), ((GREY, PINE), (window_things,)), ((PINE,), (dresser, under_the_bed)),
                        ((GREY,), (his_things,)), ((ASH,), (painted_cloth, the_pole, spinning, underfoot, washing, sweeping))):
        with made_of(k, *kinds):
            for make_ in them:
                make_(r)
    # Where a small shadow falls, or a long board goes from behind one thing to behind the next, the light needs more places than its two ends.
    span = lambda a, lo, hi: (a > lo) & (a < hi)
    finer(k.river, 0.18, lambda p, n: span(within(p)[0], 9.1, 9.95) & span(within(p)[2], 24.95, 25.95) & (n[:, 1] > 0.9))
    finer(k.walnut, 0.42, lambda p, n: (within(p)[2] < 21.95) & span(within(p)[0], 10.1, 11.6) & (n @ HOUSE.z > 0.3) & span(p[:, 1], 0.25, 0.85))
    faced = lambda p, n: (within(p)[0] > 14.6) & (p[:, 1] > 1.0) & ((n @ HOUSE.x < -0.97) | (n[:, 1] > 0.97))
    finer(k.rail, 0.80, faced)
    finer(k.rail, 0.27, lambda p, n: faced(p, n) & span(within(p)[2], 24.20, 25.45))
    # Behind the dresser, by the head of the bed, and under the window.
    finer(k.oak, 0.085, lambda p, n: (n @ HOUSE.z > 0.9) & span(within(p)[0], 9.7, 10.75) & (within(p)[2] < 21.3) & span(p[:, 1], 0.35, 0.80))
    # Between the bed and the wall it is dark, and evenly so.
    smudge(k.oak, 0, lambda p: 0.72 * min(1.0, max(0.0, (0.86 - p[1]) / 0.20)), lambda p, n: (n @ HOUSE.z > 0.9) & span(within(p)[0], 9.7, 10.75) & (within(p)[2] < 21.3) & span(p[:, 1], 0.2, 0.90))
    finer(k.oak, 0.14, lambda p, n: (n @ HOUSE.z < -0.9) & span(within(p)[0], 12.6, 13.65) & (within(p)[2] > 27.4) & span(p[:, 1], 0.55, 0.95))
    finer(k.walnut, 0.26, lambda p, n: (n @ HOUSE.x > 0.5) & span(within(p)[0], 9.1, 9.35) & span(p[:, 1], 0.7, 1.2))
    for batch in (k.oak, k.walnut):
        finer(batch, 0.52, lambda p, n: ((n[:, 1] > 0.97) | (n @ HOUSE.z > 0.97)) & span(within(p)[0], 9.2, 11.25) & span(within(p)[2], BED[1] + BROAD - 0.075, BED[1] + BROAD + 0.01) & span(p[:, 1], 0.30, 0.46))
    smudge(k.plaster, 0, lambda p: 0.55 * min(1.0, max(0.0, (p[1] - r.high + 0.26) / 0.08)), lambda p, n: p[:, 1] > r.high - 0.26)
    for (u, v), wide, much in (((TABLE[0] + 0.59, TABLE[2] + 0.64), 0.42, 0.55), (BRAZIER, 0.60, 0.40)):
        over = lambda p, u=u, v=v: np.hypot(within(p)[0] - u, within(p)[2] - v)
        finer(k.oak, 0.34, lambda p, n: (p[:, 1] > 1.95) & (over(p) < wide))
        smudge(k.oak, 0, lambda p: much * exp(-((float(over(p[None])[0]) / (wide * 0.6)) ** 2)), lambda p, n: p[:, 1] > 1.95)
    shadows = [(P(9.14, 1.72, 21.92), 0.17, 0.085), (P(14.80, 1.34, 24.62), 0.20, 0.13), (P(14.80, 1.62, 24.76), 0.12, 0.13), *((P(TOWEL[0] + e, TOWEL[1], TOWEL[2]), 0.05, 0.038) for e in (-0.15, -0.05, 0.05, 0.15))]
    evenly(k.plaster, FINE["plaster"], [x[:3] for zone in (r.always, r.evening) for x in zone.lights], shadows)
    # Under the pots in the window the board is dark, and it is so near the light that this has to be said.
    (a, b, lo, hi), w = r.w["end"].gaps[0], r.w["end"].f
    for batch in (k.oak, k.walnut, k.rail):
        finer(batch, 0.20, lambda p, n: (np.abs((p - w.o) @ w.y - lo) < 0.012) & span((p - w.o) @ w.x, a - 0.1, b + 0.1) & span((p - w.o) @ w.z, -0.5, 0.2) & (n[:, 1] > 0.9))
        for at_, foot_ in ((w.at(a + 0.24, lo, -0.20), 0.056), (w.at(b - 0.22, lo, -0.24), 0.050)):
            off = lambda p, at_=at_: np.hypot((p - at_)[:, 0], (p - at_)[:, 2])
            on_it_ = lambda p, n: (np.abs(p[:, 1] - at_[1]) < 0.012) & (off(p) < 0.15) & (n[:, 1] > 0.9)
            finer(batch, 0.045, on_it_)
            smudge(batch, 0, lambda p: 0.62 * exp(-max(0.0, float(off(p[None])[0]) - foot_) / 0.028), on_it_)
    boat = place(13.62, 1.87, 25.72, 24)
    with made_of(k, PINE):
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
    dresser=((11.62, 1.60, 22.35), (10.72, 1.02, 21.2), 72),
    fire=((13.02, 1.42, 24.72), (12.1, 0.28, 25.12), 54),
    wheel=((12.6, 1.5, 25.9), (14.3, 0.6, 26.9), 62),
    corner=((11.0, 1.55, 25.6), (9.4, 0.5, 27.0), 62),
    shelf=((10.35, 1.55, 21.95), (9.1, 1.35, 21.9), 60),
    boots=((13.25, 1.25, 25.15), (14.10, 0.12, 25.38), 42),
    linen=((12.55, 1.50, 24.10), (11.55, 0.75, 25.25), 50),
    desk=((11.62, 1.28, 26.25), (10.90, 0.76, 26.70), 48),
    lying=((9.75, 0.98, 23.4), (12.6, 1.35, 24.6), 75),
)
