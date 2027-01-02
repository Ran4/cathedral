"""The cupboard of the Hungry Ox, where old Nan keeps what the beds upstairs need, and lets nobody else put anything back.

Shelves for the linen go across the end to the north, each pile tied with a tape in the colour of the door that it belongs to. Along the
west wall hang the candles, over the pots for the night and the pails. The brooms stand by the door, the straw for the beds lies behind
it, and in between is a chair with three legs. It has no window: a horn lantern hangs from a joist for as long as anybody is up.
"""
from math import ceil, cos, hypot, pi, sin

import numpy as np

import drape
import pictures
from shell import *  # noqa: F403
from shell import Grain

for name, metres in (("clolin", 0.25), ("clofold", 1.0), ("clocrum", 1.0), ("clostr", 0.45), ("clopot", 0.30), ("clolim", 1.15)):
    pictures.add(name, metres)
# The same picture of eight woods for what the house is built of, which the lantern would make too red, and for all else of wood.
pictures.KINDS.update(oak=("board", (1.305, 1.673, 2.52)), clowood=("board", None))
pictures.TILES["clowood"] = 1.0
CLEFT, SAWN, GREY, PINE, SMOKED, SILVER, ASHEN, ELM = range(8)

# Where the lantern hangs, and where the one who has come in has the eyes: a glaze shines by these two.
LAMP = (9.86, 1.80, 19.20)
STRONG = 360_000
EYE = HOUSE.at(10.45, 1.60, 19.35)
SHEET, FINE_LINEN, ECRU, TOW = vec(0.715, 0.692, 0.630), vec(0.790, 0.782, 0.745), vec(0.60, 0.53, 0.41), vec(0.40, 0.325, 0.215)
WOOL, MADDER, WOAD, WELD = vec(0.33, 0.27, 0.20), vec(0.25, 0.085, 0.055), vec(0.065, 0.115, 0.20), vec(0.50, 0.33, 0.07)
UMBER = vec(0.17, 0.085, 0.045)
ASH, OLD_ASH = vec(0.36, 0.235, 0.13), vec(0.20, 0.125, 0.07)
STRAW, IRON_, BRASS = vec(0.365, 0.285, 0.150), vec(0.030, 0.026, 0.024), vec(0.40, 0.24, 0.065)
TALLOW_, BEES = vec(0.70, 0.62, 0.46), vec(0.50, 0.335, 0.115)


# ------------------------------------------------------------------------------------------------- the tools of this room
def of(m, kind):
    """The wood `m`, and from now on of this kind."""
    m.kind = kind
    return m


def sheen(m, first, much=0.5, power=26):
    """The light of the lantern on something glazed, in the corners made since `first`, as it is for whoever stands in the room."""
    lamp = HOUSE.at(*LAMP)
    for j in range(first, len(m.p)):
        h = unit(unit(lamp - m.p[j]) + unit(EYE - m.p[j]))
        m.c[j] = m.c[j] + vec(1.0, 0.93, 0.80) * much * max(0.0, float(m.n[j] @ h)) ** power


def surface(k, m, p, uv, wrap=False, side=None, tones=None, split=False):
    """A net of places p[i][j], smooth, that looks the way of (along j) x (along i) times `side`, or towards
    `side` where that is a direction. What goes round looks outwards."""
    p = np.asarray(p, float)
    a, b = p.shape[:2]
    di = np.empty_like(p)
    di[1:-1], di[0], di[-1] = p[2:] - p[:-2], p[1] - p[0], p[-1] - p[-2]
    if wrap:
        # The last column is the first.
        q = p[:, :-1]
        dj = np.roll(q, -1, 1) - np.roll(q, 1, 1)
        dj = np.concatenate([dj, dj[:, :1]], 1)
    else:
        dj = np.empty_like(p)
        dj[:, 1:-1], dj[:, 0], dj[:, -1] = p[:, 2:] - p[:, :-2], p[:, 1] - p[:, 0], p[:, -1] - p[:, -2]
    n = np.cross(dj, di)
    if side is None:
        side = 1 if not wrap or (n[:, :-1] * (p[:, :-1] - p[:, :-1].mean(1, keepdims=True))).sum() > 0 else -1
    if np.ndim(side):
        side = 1 if (n @ np.asarray(side)).sum() > 0 else -1
    n *= side
    for i in range(a - 1):
        for j in range(b - 1):
            c = ((i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j))
            way = sum(n[e] for e in c)
            if np.linalg.norm(way) < 1e-12:
                continue
            normals = [n[e] if np.linalg.norm(n[e]) > 1e-10 else way for e in c]
            # Two nets that lie back to back have to be cut along the same line, or they come through each other.
            for part in ((0, 1, 2), (0, 2, 3)) if split else ((0, 1, 2, 3),):
                m.face([p[c[e]] for e in part], way, [uv[c[e][0]][c[e][1]] for e in part], [normals[e] for e in part], None if tones is None else [tones[c[e][0]][c[e][1]] for e in part])


def plank(k, a, b, wide, thick, base, m=None, sag=0.0, up=UP, worn=0.5, parts=None, seed=None, pale=1.0):
    """A board that has hung for eighty years: it sags, its front edge is round where hands have gone, and dark with them, and it is not quite even.
    `a` and `b` are the middle of its top. Its front is to the right of whoever looks from a to b with `up` over the head."""
    m = m or k.oak
    a, b = np.asarray(a, float), np.asarray(b, float)
    way, long = unit(b - a), float(np.linalg.norm(b - a))
    front, over = unit(np.cross(way, up)), up
    k.tint(m, base, 0.10)
    seed = int(k.r.integers(1 << 30)) if seed is None else seed
    n = parts or max(1, ceil(long / 0.17))
    w = wide / 2
    c = min(0.006, thick / 4)
    ring = [(-w, 0), (w * 0.45, 0), (w - c * 1.3, 0), (w - c * 0.3, -c * 0.6), (w, -thick * 0.5), (w - c * 0.4, -thick + c * 0.5), (w - c, -thick), (-w, -thick)]
    dark = (0.70, 1.02, 1.50 * pale, 1.45 * pale, 0.88, 0.66, 0.74, 0.70)
    run = np.concatenate([[0], np.cumsum([hypot(q[0] - p[0], q[1] - p[1]) for p, q in zip(ring, ring[1:])])])
    rows, tones = [], []
    for j in range(n + 1):
        t = j / n
        at = a + way * long * t - over * sag * 4 * t * (1 - t)
        bite = worn * (0.007 * float(noise([(t * long * 3.1, 0.4, 0.2)], seed)[0]) + 0.004 * float(noise([(t * long * 9.0, 0.9, 0.2)], seed + 3)[0]))
        rows.append([at + front * (x + (bite if x > w * 0.5 else 0)) + over * (y + 0.0015 * float(noise([(t * long * 2, x * 5, y * 9)], seed + 1)[0])) for x, y in ring])
        hand = float(noise([(t * long * 2.3, 0.1, 0.7)], seed + 2)[0])
        tones.append([vec(1, 1, 1) * (1 + (d - 1) * (1 + 0.8 * hand)) for d in dark])
    uv = [[(run[e], -long * j / n) for e in range(len(ring))] for j in range(n + 1)]
    corner, under = unit(over + front), unit(front - over)
    flat = ((over, over), (over, over), (over, corner), (front, front), (front, front), (under, under), (-over, -over))
    for j in range(n):
        for e in range(len(ring) - 1):
            p_, q_ = flat[e]
            out = p_ + q_
            m.face([rows[j][e], rows[j][e + 1], rows[j + 1][e + 1], rows[j + 1][e]], out, [uv[j][e], uv[j][e + 1], uv[j + 1][e + 1], uv[j + 1][e]], [p_, q_, q_, p_], [tones[j][e], tones[j][e + 1], tones[j + 1][e + 1], tones[j + 1][e]])
    old, m.brush = m.brush, m.brush * 0.85
    for row, out in ((rows[0], -way), (rows[-1], way)):
        m.face(row, out, [(x, y) for x, y in ring])
    m.brush = old


def tube(k, m, points, radius, base, n=6, spread=0.1, grain=True, cap=True):
    """Something round along a line of places. `radius` is a number or one for each place."""
    p = np.asarray(points, float)
    r = np.broadcast_to(np.asarray(radius, float), len(p))
    k.tint(m, base, spread)
    way = np.gradient(p, axis=0)
    way /= np.maximum(np.linalg.norm(way, axis=1, keepdims=True), 1e-9)
    x = unit(np.cross(way[0], UP if abs(way[0][1]) < 0.9 else vec(1, 0, 0)))
    rows, uv, run = [], [], 0.0
    for j in range(len(p)):
        x = unit(x - way[j] * (x @ way[j]))
        z = np.cross(way[j], x)
        run += np.linalg.norm(p[j] - p[j - 1]) if j else 0
        rows.append([p[j] + (x * cos(a) + z * sin(a)) * r[j] for a in np.linspace(0, 2 * pi, n + 1)])
        wide = 2 * pi * r.max() / n
        uv.append([(wide * e, -run) if grain else (run, wide * e) for e in range(n + 1)])
    surface(k, m, rows, uv, wrap=True)
    if cap:
        for j, s in ((0, -1), (-1, 1)):
            if r[j] > 1e-4:
                m.face(rows[j][:-1], way[j] * s, [(r[j] * cos(a), r[j] * sin(a)) for a in np.linspace(0, 2 * pi, n + 1)[:-1]])


def strip(k, m, points, side, wide, base, spread=0.05, double=False, toward=None):
    """A tape along a line of places. `side` is across it, and it looks `toward` something."""
    k.tint(m, base, spread)
    p = np.asarray(points, float)
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    side = np.broadcast_to(np.asarray(side, float), p.shape)
    wide = np.broadcast_to(np.asarray(wide, float), len(p))
    for j in range(len(p) - 1):
        q = [p[j] - side[j] * wide[j] / 2, p[j] + side[j] * wide[j] / 2, p[j + 1] + side[j + 1] * wide[j + 1] / 2, p[j + 1] - side[j + 1] * wide[j + 1] / 2]
        out = np.cross(q[1] - q[0], q[3] - q[0])
        if toward is not None and out @ toward < 0:
            out = -out
        uv = [(0, -run[j]), (wide[j], -run[j]), (wide[j], -run[j + 1]), (0, -run[j + 1])]
        m.face(q, out, uv)
        if double:
            m.face([e - unit(out) * 0.003 for e in q], -out, uv)


def fold(k, f, wide, deep, high, tone, plies=2, top=True, bands=(), patch=None, m=None, soft=1.0, front=6, base=0.0, seed=None, tie=None, raw=False):
    """A piece of linen folded and laid down, its middle at the foot of the frame and its folds towards Z. `plies` is how many round folds
    one sees on its front, and no two are as thick. `bands` are stripes woven into it, as (from, to, colour) along X from the middle. `base`
    is how high it lies in its pile, and `seed` is that of the pile: what is soft sinks at the edges, and the next one sinks with it.
    `tie` is where along X the twine goes that is drawn tight round the pile. Of a `raw` one it is the edges that lie in front, and not the folds."""
    m = m or k.clolin
    r = k.r
    k.tint(m, tone, 0.05)
    brush, own = m.brush, int(r.integers(1 << 30))
    seed = own if seed is None else seed
    hw, hd = wide / 2, deep / 2
    c, c2 = (min(r.uniform(0.016, 0.038), wide * 0.12) for _ in "ab")
    xs = {*np.linspace(-hw + c, hw - c2, front), *(x for a, b, _ in bands for x in (a, b))}
    if tie is not None:
        xs = {x for x in xs if abs(x - tie) > 0.022} | {tie - 0.030, tie - 0.011, tie, tie + 0.011, tie + 0.030}
    xs = sorted(xs)
    way = [(-hw, -hd, -1, 0), (-hw, hd * 0.2, -1, 0), (-hw, hd - c * 1.3, -1, 0), (-hw + c * 0.12, hd - c * 0.5, -0.9, 0.4), (-hw + c * 0.5, hd - c * 0.12, -0.4, 0.9)]
    way += [(x, hd, 0, 1) for x in xs]
    way += [(hw - c2 * 0.5, hd - c2 * 0.12, 0.4, 0.9), (hw - c2 * 0.12, hd - c2 * 0.5, 0.9, 0.4), (hw, hd - c2 * 1.3, 1, 0), (hw, hd * 0.2, 1, 0), (hw, -hd, 1, 0)]
    way = np.array(way, float)
    run = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(way[:, :2], axis=0).T))])
    bite = lambda x: 0 * x if tie is None else np.exp(-((x - tie) / 0.024) ** 2)

    def sink(x, z, h, tied=1.0):
        """How much lower it lies than a pile of boards would."""
        y = (base + h) / 0.30
        edge = np.clip(np.abs(x) / hw, 0, 1) ** 4 * 0.019 + np.clip(z / hd, 0, 1) ** 3 * 0.015
        # The corner has less in it than the middle, so it hangs.
        edge = edge + np.clip(np.abs(x) / hw, 0, 1) ** 3 * np.clip(z / hd, 0, 1) ** 3 * 0.010
        return soft * (np.minimum(y, 1.2) * (0.014 * noise(np.stack([x * 5, z * 5, 0 * x + base * 2], 1), seed) - edge) + 0.0010 * noise(np.stack([x * 11, z * 11, 0 * x + (base + np.mean(h)) * 60], 1), seed + 9) - np.minimum(y, 1.0) * 0.020 * bite(x) * tied * np.clip((z / hd + 0.95) / 0.6, 0, 1))

    # The folds themselves are in the picture `clofold`. The mesh has how the whole piece swells, and what it looks like against the dark.
    at = np.stack([way[:, 0] * 5, way[:, 1] * 5, 0 * way[:, 0]], 1)
    out = soft * (0.0085 * noise(at, own) + 0.0035 * noise(at * 3.1, own + 1)) - (0.010 if raw else 0.006) * r.random() * soft - 0.030 * bite(way[:, 0]) * (way[:, 3] > 0.5)
    ragged = 0.55 + 0.75 * np.clip(0.5 + noise(np.stack([way[:, 0] * 9, way[:, 1] * 9, 0 * way[:, 0] + base * 7], 1), own + 5), 0, 1.3)
    round_ = ((0.0, 1.0, -0.7), (0.5, 0.0, 0.0), (1.0, 1.0, 0.8)) if high < 0.018 else ((0.0, 1.0, -0.7), (0.24, 0.16, -0.3), (0.76, 0.16, 0.3), (1.0, 1.0, 0.8)) if high < 0.032 else ((0.0, 1.0, -0.7), (0.12, 0.38, -0.4), (0.5, 0.0, 0.0), (0.86, 0.36, 0.4), (1.0, 1.0, 0.8))
    rows, lift = [], []
    for y, inset, up in round_:
        h, away = high * y, out - inset * min(high * 0.34, 0.0105) * ragged
        x, z = way[:, 0] + way[:, 2] * away, way[:, 1] + way[:, 3] * away
        rows.append(np.stack([x, h + sink(way[:, 0], way[:, 1], h), z], 1))
        lift.append(up)
    lift[-1] *= 2.0  # Over the last fold it goes on into what lies on top, without an edge.
    world = np.array([[f.at(*q) for q in row] for row in rows])
    along = np.gradient(world, axis=1)
    e_, off, turned_ = k.clofold, r.uniform(0, 1), r.choice((-1, 1)) / 0.55
    e_.shift, kind = np.zeros(2), min(plies, 4) - 1
    # On the last of a pile nothing lies that would throw a shadow on its edge.
    low_, high_ = 0.02, 0.90 if top is True else 0.985
    for i in range(len(rows) - 1):
        for s in range(len(way) - 1):
            mid = (way[s][0] + way[s + 1][0]) / 2
            e_.brush = brush * 0.80
            if way[s][3] == 1 and way[s + 1][3] == 1:
                for a, b, colour in bands:
                    if a < mid < b:
                        e_.brush = np.asarray(colour, float) * 0.85
            aside = raw or abs(way[s][2] + way[s + 1][2]) > 1.5
            strip_ = (3 if raw else kind) + (4 if aside else 0)
            c4 = ((0, s), (0, s + 1), (1, s + 1), (1, s))
            n = []
            for o, e in c4:
                level = unit(np.cross(f.y, along[i + o][e]))
                level = level if level @ f.way(way[e][2], 0, way[e][3]) > 0 else -level
                n.append(level + f.y * lift[i + o])
            e_.face([world[i + o][e] for o, e in c4], sum(n), [(off + run[e] * turned_, (strip_ + 1 - low_ - (high_ - low_) * round_[i + o][0]) / 8) for o, e in c4], n)
    m.brush = brush * 1.22  # What one sees of it from above is the cloth without the dark between the folds.
    if top:
        last = rows[-1]
        back = np.array([(x, 0, -hd) for x in np.linspace(hw, -hw, 5)[1:-1]])
        back[:, 1] = high + sink(back[:, 0], back[:, 2], high)
        loop = np.concatenate([last, back])
        rings = [loop]
        for share in (0.93, 0.72, 0.42, 0.14) if top is True else (0.86,):
            x, z = loop[:, 0] * share, loop[:, 2] * (1 - (1 - share) * min(1.0, wide / deep))
            puff = 0.005 * soft * (1 - share ** 3)
            rings.append(np.stack([x, high + sink(x, z, high, max(0.0, 1 - (1 - share) * 6)) + puff, z], 1))
        grid = [[f.at(*q) for q in [*ring, ring[0]]] for ring in rings]
        uv = [[(q[0] + 0.21, -q[2]) for q in [*ring, ring[0]]] for ring in rings]
        surface(k, m, grid, uv, wrap=True, side=1)
        if top is True:
            m.face(grid[-1][:-1], f.y, uv[-1][:-1])
    fold.over = lambda x, z: float(high + sink(np.array([x]), np.array([z]), high, max(0.0, 1 - (1 - min(1.0, abs(z) / hd)) * 6))[0]) + 0.005 * soft * (1 - min(1.0, max(abs(x) / hw, abs(z) / hd)) ** 3)
    if patch is not None:
        # Sewn on with big stitches, over the place that one's heels go through.
        x0, x1, z0, tone_ = patch
        lie_ = lambda x, z: f.at(x, fold.over(x, z) + 0.0030, z)
        xs_, zs_ = np.linspace(x0, x1, 5), np.linspace(z0, z0 + (x1 - x0) * 0.85, 5)
        k.tint(m, tone_, 0.02)
        surface(k, m, [[lie_(x, z) for x in xs_] for z in zs_], [[(z, x) for x in xs_] for z in zs_], side=f.y)
        k.tint(k.clay, vec(0.20, 0.17, 0.13), 0.1)
        for t in np.arange(0.04, 1, 0.085):
            for (x, z), (dx, dz) in (((x0 + (x1 - x0) * t, zs_[0]), (0, 1)), ((x0 + (x1 - x0) * t, zs_[-1]), (0, 1)), ((x0, z0 + (zs_[-1] - z0) * t), (1, 0)), ((x1, z0 + (zs_[-1] - z0) * t), (1, 0))):
                p, q, w = lie_(x - dx * 0.004, z - dz * 0.004) + f.y * 0.0012, lie_(x + dx * 0.004, z + dz * 0.004) + f.y * 0.0012, f.way(dz, 0, dx) * 0.0007
                k.clay.face([p - w, p + w, q + w, q - w], f.y, [(0, 0)] * 4)
    return high


def bow(k, f, tone, rag=None, loops=1):
    """Twine in a knot, with an end or two that were never cut, and a thread or two of wool in it, in the colour of the door that the linen
    belongs to."""
    r, m = k.r, k.rope_batch
    for j in range(3):
        a = r.uniform(0, pi)
        tube(k, m, [f.at(0.0045 * cos(a + e), 0.0045 * sin(a + e) + 0.002 * (j - 1), 0.002 + 0.0035 * j * 0.5) for e in np.linspace(0, 2 * pi, 6)], 0.0021, tone, n=3, cap=False)
    for j, s in enumerate((-1, 1, 1)[: loops * 1 + 1] if loops else ()):
        size = r.uniform(0.020, 0.032)
        tip = vec(s * size, -size * r.uniform(0.1, 0.9), 0.010)
        side = vec(-tip[1], tip[0], 0) / size * 0.0075
        tube(k, m, [f.at(*q) for q in (vec(0, 0, 0.004), tip * 0.5 + side, tip * 0.92 + side * 0.7, tip * 1.02, tip * 0.85 - side * 0.8, tip * 0.45 - side * 0.6, vec(0, 0, 0.004))], 0.0018, tone, n=3, cap=False)
    for s in (-1, 1):
        long, drift = r.uniform(0.025, 0.060), r.uniform(0.1, 0.9)
        tube(k, m, [f.at(s * long * drift * t + 0.004 * sin(6 * t + s), -long * t ** 1.4, 0.004 + 0.007 * sin(3 * t)) for t in np.linspace(0, 1, 5)], [0.0019] * 4 + [0.0030], tone, n=3)
    if rag is not None:
        for j in range(3):
            s, long, drift = (-1, 1, 1)[j], r.uniform(0.030, 0.062), r.uniform(0.05, 0.6)
            tube(k, k.clay, [f.at(s * long * drift * t + 0.003 * sin(5 * t + j), -long * t ** 1.3 + 0.004 * (1 - t), 0.0065 + 0.007 * sin(2.8 * t)) for t in np.linspace(0, 1, 4)], [0.0015, 0.0015, 0.0015, 0.0022], rag * r.uniform(0.85, 1.15), n=3)
        tube(k, k.clay, [f.at(0.0055 * cos(e), 0.0055 * sin(e), 0.0055) for e in np.linspace(0, 2 * pi, 6)], 0.0018, rag, n=3, cap=False)


def pile(k, f, wide, deep, pieces, tie=None, lean=0.0, rag=None, loops=1):
    """Linen on linen. `pieces` are dicts for `fold`, from the bottom. `tie` is the colour of the twine round them, and `rag` that of what is
    knotted into it. Gives how high they are."""
    r, y, x, edge = k.r, 0.0, 0.0, []
    seed = int(r.integers(1 << 30))
    at = r.uniform(-0.07, 0.07) if tie is not None else None
    sizes = [(piece.get("wide", wide) * r.uniform(0.88, 1.03), piece.get("deep", deep) * r.uniform(0.94, 1.01)) for piece in pieces]
    for j, piece in enumerate(pieces):
        piece = {key: e for key, e in piece.items() if key not in ("wide", "deep")}
        w, d = sizes[j]
        bare = j + 1 < len(pieces) and (sizes[j + 1][0] < w * 0.94 or sizes[j + 1][1] < d * 0.95)  # One sees the top of it beside the next.
        x += r.normal(0, 0.008) + lean * 0.012
        out = (deep - d) / 2 + r.uniform(-0.020, 0.008)
        turn = r.normal(0, 2.6)
        g = f.on(x, y, out, turn=turn)
        last = j == len(pieces) - 1
        h = fold(k, g, w, d, piece.pop("high"), piece.pop("tone"), top=last or bare or "rim", base=y, seed=seed, tie=None if at is None else at - x, **piece)
        edge.append((y, y + h, out + d / 2 + sin(radians(-turn)) * (at - x if at is not None else 0) * 1.0))
        last_ = (y, x, out, h)
        y += h * 0.835
    if tie is not None:
        drop = min(y / 0.30, 1.0) * 0.022
        line = [f.at(at, -0.004, edge[0][2] - 0.02), f.at(at, 0.004, edge[0][2] - 0.008)]
        for a, b, z in edge:
            line += [f.at(at + r.uniform(-0.002, 0.002), (a + b) / 2 - drop * 0.6 * (a / max(y, 0.01)), z - 0.0095)]
        y_, x_, out_, _ = last_
        line += [f.at(at, y_ + fold.over(at - x_, z - out_) + 0.0032, z) for z in (edge[-1][2] - 0.012, edge[-1][2] - 0.030, edge[-1][2] - 0.055, edge[-1][2] - 0.10, edge[-1][2] - 0.17, 0.0, -deep * 0.25, -deep * 0.40)]
        tube(k, k.rope_batch, line, 0.0024, tie, n=5, cap=False)
        bow(k, f.on(at, y * r.uniform(0.45, 0.85), edge[-1][2] - 0.002, roll=r.uniform(-25, 25)), tie, rag, loops)
    return y


# Where each loose cloth has its own piece of the picture `clocrum`, of 1024 by 1024: its creases were cast by the very shape that the mesh
# has, only finer. SEWN keeps those shapes for `paint_closet.py`, with where the lantern is.
CELLS = dict(one=(0, 0, 512, 352), two=(512, 0, 512, 352), heap=(0, 352, 640, 640), flung=(640, 352, 384, 384), plain=(640, 736, 384, 288))
SEWN = {}


def piece_of(cell, s, t):
    x, y, w, h = CELLS[cell]
    return (x + 3 + s * (w - 6)) / 1024, (y + 3 + t * (h - 6)) / 1024


def spread(net, every):
    """Every so many places of a fine net, after what is finer than that has gone out of it."""
    q = net.copy()
    for _ in range(every):
        q[1:-1] = q[1:-1] * 0.5 + (q[2:] + q[:-2]) * 0.25
        q[:, 1:-1] = q[:, 1:-1] * 0.5 + (q[:, 2:] + q[:, :-2]) * 0.25
    return q[::every, ::every]


def finer_net(net, many):
    """A net with so many places for each, along a soft line through those that it has."""
    for _ in (0, 1):
        n = len(net)
        t = np.arange((n - 1) * many + 1) / many
        i = np.minimum(t.astype(int), n - 2)
        w = (t - i)[:, None, None]
        q = np.concatenate([2 * net[:1] - net[1:2], net, 2 * net[-1:] - net[-2:-1]])
        a, b, c, d = q[i], q[i + 1], q[i + 2], q[i + 3]
        net = (b + 0.5 * w * (c - a + w * (2 * a - 5 * b + 4 * c - d + w * (3 * (b - c) + d - a)))).swapaxes(0, 1)
    return net


def puckers(wide, deep, rows, across, seed):
    """How far the cover of a pillow stands out from the feathers, in metres: small folds that go in from the seam, longer ones from the
    corners, and some that lie where a head has been."""
    r = np.random.default_rng(seed)
    z, x = np.meshgrid(np.linspace(0, deep, rows), np.linspace(0, wide, across), indexing="ij")
    out = np.zeros((rows, across))
    for along, away, long in ((x, z, wide), (x, deep - z, wide), (z, x, deep), (z, wide - x, deep)):
        at = 0.02
        while at < long - 0.02:
            reach, thin = r.uniform(0.025, 0.095), r.uniform(0.0055, 0.0095)
            lean = r.normal(0, 0.25)
            off = (along - at - away * lean) / (thin * (1 + away / 0.07))
            out += r.uniform(0.0015, 0.0045) * np.exp(-off**2) * np.exp(-((away / reach) ** 2)) * np.minimum(1, away / 0.006)
            at += r.uniform(0.016, 0.042)
    for cx, cz in ((0, 0), (wide, 0), (0, deep), (wide, deep)):
        far, turn = np.hypot(x - cx, z - cz), np.arctan2(np.abs(z - cz), np.abs(x - cx))
        for way in r.uniform(0.25, 1.32, 4):
            reach = r.uniform(0.08, 0.20)
            off = (turn - way - 0.6 * (far / 0.3) ** 2 * r.normal()) * far / (0.006 + far * 0.055)
            out += r.uniform(0.003, 0.006) * np.exp(-off**2) * np.exp(-((far / reach) ** 2)) * np.minimum(1, far / 0.02)
    for _ in range(9):
        cx, cz, way, long, thin = r.uniform(0.1, wide - 0.1), r.uniform(0.07, deep - 0.07), r.normal(0.2, 0.7), r.uniform(0.05, 0.12), r.uniform(0.006, 0.012)
        a, b = ((x - cx) * cos(way) + (z - cz) * sin(way)) / long, ((z - cz) * cos(way) - (x - cx) * sin(way)) / thin
        out += r.uniform(0.0015, 0.0040) * np.exp(-((b + a * a * r.normal(0, 2)) ** 2) - a * a) * r.choice((-1, 1, 1))
    inner = np.minimum(np.minimum(x, wide - x), np.minimum(z, deep - z))
    return out + 0.007 * noise(np.stack([x * 8, z * 8, 0 * x + seed], 2).reshape(-1, 3), seed).reshape(rows, across) * np.minimum(1, inner / 0.05)


def crushed(size, n, seed):
    """What a hand and a pile have pressed into a square of linen, in metres: short creases that run into one another."""
    r = np.random.default_rng(seed)
    z, x = np.meshgrid(np.linspace(0, size, n), np.linspace(0, size, n), indexing="ij")
    out = np.zeros((n, n))
    for _ in range(26):
        cx, cz, way, long, thin = r.uniform(0, size), r.uniform(0, size), r.uniform(0, pi), r.uniform(0.03, 0.10), r.uniform(0.0045, 0.010)
        a, b = ((x - cx) * cos(way) + (z - cz) * sin(way)) / long, ((z - cz) * cos(way) - (x - cx) * sin(way)) / thin
        out += r.uniform(0.0008, 0.0026) * np.exp(-((b + a * a * r.normal(0, 2)) ** 2) - a * a) * r.choice((-1, 1))
    return out


def flung(k, f, tone, tall, front, edge, size=0.35, n=25, seed=9, turn=28, off=(0.0, 0.050)):
    """A cloth that was thrown on a pile so `tall`, whose front is at Z `front`, and that hangs askew over that and over the edge of the
    shelf, at Z `edge`. The frame is on the shelf, and `off` is where the middle of the cloth is from the front of the pile."""
    u, v = np.meshgrid(np.linspace(-size / 2, size / 2, n), np.linspace(-size / 2, size / 2, n))
    spot = np.stack([u * 9, v * 9, 0 * u], 2).reshape(-1, 3)
    swell = np.abs(noise(spot, seed) + 0.6 * noise(spot * 2.1, seed + 1)).reshape(n, n) * 0.045
    # It was not laid there but dropped, and so there is less room for it than it has cloth.
    x, z = u * cos(radians(turn)) - v * sin(radians(turn)), u * sin(radians(turn)) + v * cos(radians(turn)) + off[1]
    wave = 0.022 * np.sin(2 * pi * 7.0 * x + 0.8) * np.clip(z / 0.1, 0, 1)
    p = np.stack([off[0] + x * 0.80, np.where(z < 0, tall + 0.010 + swell, tall - z), np.where(z < 0, front + z, front + 0.040 + wave)], 2)
    held = np.zeros((n, n), bool)
    inside = np.argwhere(z < -0.06)
    for i, j in inside[np.random.default_rng(seed).permutation(len(inside))[:9]]:
        held[i, j], p[i, j, 1] = True, tall + 0.008

    def push(q):
        over = (q[:, 1] < tall + 0.004) & (q[:, 2] < front + 0.006)
        up, out = tall + 0.004 - q[:, 1], front + 0.006 - q[:, 2]
        first = over & (up < out)
        q[first, 1] = tall + 0.004
        q[over & ~first, 2] = front + 0.006
        low = (q[:, 1] < 0.005) & (q[:, 2] < edge + 0.006)
        up, out = 0.005 - q[:, 1], edge + 0.006 - q[:, 2]
        first = low & (up < out)
        q[first, 1] = 0.005
        q[low & ~first, 2] = edge + 0.006
        return q

    q = cloth(p, (size / (n - 1),) * 2, held, push, steps=260, rounds=8, bend=0.10, grip=0.7)
    more = finer_net(q, 3)
    way = np.cross(np.gradient(more, axis=0), np.gradient(more, axis=1))
    way /= np.maximum(np.linalg.norm(way, axis=2, keepdims=True), 1e-9)
    more = more + way * crushed(size, len(more), 21)[..., None]
    SEWN["flung"] = np.array([[f.at(*e) for e in row] for row in more]), f.y * 0.4 + f.z
    m = k.clocrum
    k.tint(m, tone, 0.02)
    m.shift = np.zeros(2)
    hem = [[vec(1, 1, 1) * (0.82 if i in (0, n - 1) or j in (0, n - 1) else 1) for j in range(n)] for i in range(n)]
    surface(k, m, [[f.at(*e) for e in row] for row in q], [[piece_of("flung", a, b) for a in np.linspace(0, 1, n)] for b in np.linspace(0, 1, n)], side=f.y * 0.4 + f.z, tones=hem)
    surface(k, m, [[f.at(*(e - vec(0, 0.001, 0.0025))) for e in row] for row in q], [[piece_of("flung", a, b) for a in np.linspace(0, 1, n)] for b in np.linspace(0, 1, n)], side=-(f.y * 0.4 + f.z), tones=hem)


def pillow(k, f, wide, deep, much, tone, floor=None, lid=9.0, stripes=None, seed=None, at=(0, 0, 0), cell="one", keep=False):
    """A sack of feathers, filled by `stuffed`. Gives how high it lies, for the next one that is laid on it."""
    m = k.clocrum
    top, low = stuffed(wide, deep, much, floor or (lambda x, z: 0 * x), lid, seed=int(k.r.integers(1 << 30)) if seed is None else seed, at=at, a=15, b=21)
    # What the seam and the corners draw together is smaller than its threads. The mesh has some of it, and the picture all.
    pucker = puckers(wide, deep, len(top) * 3 - 2, len(top[0]) * 3 - 2, seed=11 if cell == "one" else 12)
    top, low = (finer_net(net, 3) for net in (top, low))
    for net, way in ((top, 1), (low, -1)):
        n = np.cross(np.gradient(net, axis=0), np.gradient(net, axis=1))
        n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
        net += n * way * pucker[..., None]
    if keep:
        SEWN[cell] = np.array([[f.at(*q) for q in row] for row in top]), f.y + f.z
    top, low = spread(top, 3), spread(low, 3)
    low[0], low[-1], low[:, 0], low[:, -1] = top[0], top[-1], top[:, 0], top[:, -1]
    k.tint(m, tone, 0.03)
    m.shift = np.zeros(2)  # Its piece of the picture lies where it lies.
    plain = m.brush
    a, b = top.shape[:2]
    middle = f.at(*((top.mean((0, 1)) + low.mean((0, 1))) / 2))
    for net, side, off in ((top, -1, 0.0), (low, 1, 0.3)):
        p = np.array([[f.at(*q) for q in row] for row in net])
        di, dj = np.gradient(p, axis=0), np.gradient(p, axis=1)
        n = np.cross(dj, di)
        n *= 1 if (n * (p - middle)).sum() > 0 else -1
        # Along the seam both sides look outwards.
        for i in range(a - 1):
            for j in range(b - 1):
                cuts = (0, 1) if not stripes or j % stripes[0] else (0, 0.14, 0.40, 0.55, 0.68, 1)
                for e, (s, t) in enumerate(zip(cuts, cuts[1:])):
                    m.brush = stripes[1] if len(cuts) > 2 and e in (1, 3) else plain
                    mix = lambda w, row, u: w[row, j] * (1 - u) + w[row, j + 1] * u
                    c4 = ((i, s), (i, t), (i + 1, t), (i + 1, s))
                    ways = [mix(n, *q) for q in c4]
                    m.face([mix(p, *q) for q in c4], sum(ways), [piece_of(cell, (j + q[1]) / (b - 1), q[0] / (a - 1)) for q in c4], ways)
    m.brush = plain
    # Its seam: a thin roll of cloth round the edge.
    edge = [*top[0], *top[1:, -1], *top[-1, -2::-1], *top[-2:0:-1, 0]]
    edge = [f.at(*q) for q in [*edge, edge[0]]]
    tube(k, k.clay, edge, 0.0028, tone * 0.80, n=4, cap=False)
    place_, height = top.reshape(-1, 3)[:, (0, 2)].copy(), top.reshape(-1, 3)[:, 1].copy()

    def over(x, z):
        d = (x[:, None] - place_[None, :, 0]) ** 2 + (z[:, None] - place_[None, :, 1]) ** 2
        near = np.argpartition(d, 4, 1)[:, :4]
        w = 1 / (np.take_along_axis(d, near, 1) + 1e-5)
        return np.where(d.min(1) < 0.0025, (w * height[near]).sum(1) / w.sum(1), 0.0) + 0.002

    return over


def cloth(p, rest, pins, push, steps=260, rounds=6, bend=0.25, drag=0.985, grip=0.6):
    """Let a piece of cloth fall until it hangs. `p` is a net of places, `rest` how far apart its threads lie (along i, along j), `pins` the
    places that are held, as a mask, and `push` moves places out of whatever is solid."""
    a, b = p.shape[:2]
    at = np.arange(a * b).reshape(a, b)
    bonds = []
    for di, dj, strong in ((1, 0, 1.0), (0, 1, 1.0), (1, 1, 0.35), (1, -1, 0.35), (2, 0, bend), (0, 2, bend)):
        one = at[: a - di, max(0, -dj): b - max(0, dj)]
        two = at[di:, max(0, dj): b - max(0, -dj) if dj < 0 else b] if dj >= 0 else at[di:, : b + dj]
        long = hypot(di * rest[0], dj * rest[1])
        i, j = np.indices(one.shape)
        turn = (i // di) % 2 if di else (j // dj) % 2
        bonds += [(one[turn == e], two[turn == e], long, strong, di + abs(dj) > 1 and di * dj == 0) for e in (0, 1)]
    q, held = p.reshape(-1, 3).copy(), np.asarray(pins).ravel()
    fixed, free, old = q[held].copy(), (~held).astype(float), q.copy()
    for _ in range(steps):
        new = q + (q - old) * drag + vec(0, -9.81, 0) / 3600
        old, q = q, new
        for _ in range(rounds):
            for one, two, long, strong, only_short in bonds:
                d = q[two] - q[one]
                l = np.maximum(np.linalg.norm(d, axis=1), 1e-9)
                off = (l - long) / l * strong
                if only_short:
                    off = np.where(l < long, off, 0)
                w1, w2 = free[one], free[two]
                share = np.where(w1 + w2 > 0, off / np.maximum(w1 + w2, 1e-9), 0)[:, None]
                q[one] += d * share * w1[:, None]
                q[two] -= d * share * w2[:, None]
            q[held] = fixed
        out = push(q.copy())
        touched = np.linalg.norm(out - q, axis=1) > 1e-7
        q = out
        old[touched] += (q - old)[touched] * grip
        q[held] = fixed
    # No thread turns as sharply as these places do, and where two of them would meet the cloth is drawn out.
    q = q.reshape(a, b, 3)
    for turn in range(16):
        soft = q.copy()
        soft[1:-1] += (q[2:] + q[:-2] - 2 * q[1:-1]) * 0.25
        soft[:, 1:-1] += (q[:, 2:] + q[:, :-2] - 2 * q[:, 1:-1]) * 0.25
        if turn < 2:
            q = soft
            continue
        n = np.cross(np.gradient(q, axis=1), np.gradient(q, axis=0))
        n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
        sharp = np.zeros((a, b), bool)
        for one, two in ((np.s_[1:], np.s_[:-1]), (np.s_[:, 1:], np.s_[:, :-1])):
            bad = (n[one] * n[two]).sum(2) < 0.05
            sharp[one] |= bad
            sharp[two] |= bad
        if not sharp.any():
            break
        q = np.where(sharp[:, :, None], soft, q)
    return q


def thrown(k, f, rings, tone, n=20, gloss=0.35, m=None, uv=1.0, power=26, bare=None, oval=0.0, inner=None):
    """Something that a potter made, never quite round. What is glazed has the lantern in it. `bare` is how high the glaze has run down to:
    under that one sees the clay."""
    m, r = m or k.earthen, k.r
    k.tint(m, tone, 0.08)
    first = len(m.p)
    seed, turn = int(r.integers(1 << 30)), r.uniform(0, pi)
    angles = np.linspace(0, 2 * pi, n + 1)
    wide = lambda a: 1 + oval * cos(2 * (a - turn)) + 0.4 * oval * cos(3 * a + 1)
    run = np.concatenate([[0], np.cumsum([hypot(b[0] - a[0], b[1] - a[1]) for a, b in zip(rings, rings[1:])])])
    most = max(q for q, _ in rings)
    along = lambda a: a * most * uv
    if m is k.earthen:
        # A strip of that picture is tallow, so it goes to and fro over the rest of it, and turns where there is a corner.
        m.shift = np.array([0.0, m.shift[1]])
        halves = 2 * max(1, round(2 * pi * most * uv / 0.45))
        along = lambda a: 0.30 * (0.24 + 0.74 * abs(1 - (a / (2 * pi) * halves + 1) % 2))
    tones, clay = None, vec(0.36, 0.20, 0.105) / tone
    if bare is not None:
        peak = int(np.argmax([y for _, y in rings]))
        line = [bare * (1 + 0.9 * float(noise([(2.4 * cos(a), 2.4 * sin(a), 0.2)], seed)[0]) - 1.1 * max(0.0, float(noise([(6 * cos(a), 6 * sin(a), 0.7)], seed + 1)[0])) ** 2) for a in angles]
        tones = [[(clay if i <= peak and y < line[j] else vec(1, 1, 1) if inner is None or i <= peak else inner / tone * (1 if i < len(rings) - 2 else 1.25)) * (1 + 0.10 * float(noise([(2 * cos(a), 2 * sin(a), y * 9)], seed + 2)[0])) for j, a in enumerate(angles)] for i, (_, y) in enumerate(rings)]
    surface(k, m, [[f.at(q * wide(a) * cos(a), y, q * wide(a) * sin(a)) for a in angles] for q, y in rings], [[(along(a), -run[i]) for a in angles] for i in range(len(rings))], wrap=True, side=-1, tones=tones)  # Out on the way up, and in on the way down.
    if gloss:
        glaze(m, first, gloss * 0.9)


def glaze(m, first, much):
    """The room in a glaze: the lantern, the lit wall round it, and the white things over against it, broken by what is uneven in it."""
    lamp = HOUSE.at(*LAMP)
    for j in range(first, len(m.p)):
        to = unit(EYE - m.p[j])
        back = unit(2 * (m.n[j] @ to) * m.n[j] - to)
        toward = max(0.0, float(back @ unit(lamp - m.p[j])))
        rough = np.clip(0.60 + 0.7 * float(noise([np.asarray(m.p[j]) * 15], 7)[0]), 0.2, 1.2)
        edge = (1 - max(0.0, float(m.n[j] @ to))) ** 3
        m.c[j] = m.c[j] + vec(1.0, 0.86, 0.62) * much * (6.0 * toward ** 11 * rough + (0.26 + 0.75 * edge) * max(0.0, 0.25 + back[1]) * rough)


def within(p):
    """A place, or the nearest to it that is in the room."""
    o = p - HOUSE.o
    return HOUSE.at(min(11.035, max(9.115, o @ HOUSE.x)), max(0.002, p[1]), min(20.985, max(17.415, o @ HOUSE.z)))


def turned(k, f, rings, tone, n=18, m=None):
    """Something from the lathe of a turner: the marks of the iron go round it."""
    m = m or k.clowood
    was = len(m.p)
    k.tint(m, tone, 0.06)
    run = np.concatenate([[0], np.cumsum([hypot(b[0] - a[0], b[1] - a[1]) for a, b in zip(rings, rings[1:])])])
    angles = np.linspace(0, 2 * pi, n + 1)
    for (a, s), (b, t) in zip(zip(rings, run), zip(rings[1:], run[1:])):
        rise, out = b[0] - a[0], b[1] - a[1]
        for e, g in zip(angles, angles[1:]):
            ways = [f.way(cos(q) * out, -rise, sin(q) * out) for q in (e, g, g, e)]
            at = [f.at(q * cos(w), y, q * sin(w)) for (q, y), w in ((a, e), (a, g), (b, g), (b, e))]
            m.face(at, sum(ways), [(s, 0.11 * e), (s, 0.11 * g), (t, 0.11 * g), (t, 0.11 * e)], ways)
    finer(k, m, was, 1.3)


def stalks(k, at, way, count, long, wide, tone=STRAW, kink=0.3, axis=None):
    """Loose straws: `at(r)` gives a place and `way(r)` a direction. They look up, or away from an `axis`: a place on it and its direction."""
    r = k.r
    for _ in range(count):
        p, d, l, w = at(r), unit(way(r)), r.uniform(*long), r.uniform(*wide)
        side = unit(np.cross(d, unit(r.normal(size=3))))
        mid = p + d * l * r.uniform(0.35, 0.65)
        end = mid + unit(d + r.normal(size=3) * kink * 0.4) * l * 0.5
        p, mid, end = (within(e) for e in (p, mid, end))
        toward = UP
        if axis is not None:
            toward = unit((mid - axis[0]) - axis[1] * ((mid - axis[0]) @ axis[1]))
        ribbon(k, p, mid, end, w, side, tone * r.uniform(0.55, 1.5) * vec(1, r.uniform(0.94, 1.05), r.uniform(0.7, 1.2)), toward)


def sheaf(k, f, long, rad, tone=STRAW, tie=-0.12, loose=66, rims=(26, 230), flat=0.9, n=15, fan=(1.20, 1.42), middle=False, ragged=(0.05, 0.13), slump=(0.0, 0.0)):
    """Rye straw in a bundle along X of the frame, drawn tight by a twist of its own and open at both ends: `fan` is how much wider it is
    there than in the middle. No two stalks end at the same place. Its foot is at Y = 0, or its `middle` is at the frame."""
    m, r = k.clostr, k.r
    seed = int(r.integers(1 << 30))
    k.tint(m, tone, 0.05)
    lo, hi = -long / 2 + ragged[0], long / 2 - ragged[1] - 0.05
    xs = sorted({*np.linspace(lo, hi, 9), *(tie + e for e in (-0.07, -0.025, 0.025, 0.07))})

    def wide(x):
        s = (x - tie) / (long / 2 - tie) if x > tie else (x - tie) / (-long / 2 - tie)
        much = fan[1] if x > tie else fan[0]
        return rad * (0.62 + 0.38 * (1 - np.exp(-abs(x - tie) / 0.085)) + (much - 1) * max(0.0, s) ** 1.5)

    def spot(x, a, e=1.0):
        q = wide(x) * e * (1 + 0.17 * float(noise([(1.9 * cos(a), 1.9 * sin(a), x * 2.0)], seed)[0]) + 0.10 * float(noise([(6 * cos(a), 6 * sin(a), x * 1.2)], seed + 1)[0]))
        over = max(0.0, x - tie) ** 2
        return f.at(x - 0.5 * (slump[0] ** 2 + slump[1] ** 2) * over * max(0.0, x - tie) * 1.3, (0 if middle else rad * flat * 0.96) + q * sin(a) * flat + slump[0] * over, q * cos(a) + slump[1] * over)

    angles = np.linspace(0, 2 * pi, n + 1)
# The stalks end where they end, so that there is no rim.
    jag = {e: np.append(q, q[0]) for e, q in ((e, r.uniform(-0.055 if e > 0 else -0.012, 0.045 if e > 0 else 0.012, n)) for e in (-1, 1))}
    tooth = np.array([(-1) ** j for j in range(n)] + [1]) * 0.015  # No stalk ends where the next one does.
    jag[1] = jag[1] + tooth
    ends = lambda x, j: x + (jag[1][j] if x == xs[-1] else jag[-1][j] if x == xs[0] else 0)
    surface(k, m, [[within(spot(ends(x, j), a)) for j, a in enumerate(angles)] for x in xs], [[(ends(x, j), a * rad) for j, a in enumerate(angles)] for x in xs], wrap=True,
            tones=[[vec(1, 1, 1) * (0.45 if x == xs[-1] else 0.50 if x == xs[0] else 1.0) for a in angles] for x in xs])
    shade = lambda: tone * r.uniform(0.50, 1.55) * vec(1, r.uniform(0.93, 1.05), r.uniform(0.70, 1.2))
    for s, x, count in ((-1, lo, rims[0]), (1, hi, rims[1])):
        old, m.brush = m.brush, m.brush * 0.22
        # Its end is the ends of all that are within: no hole and no lid, but lower and darker between them.
        m.brush = old * (1.15 if s > 0 else 0.45)
        peak = ((0.0, 1.0), (-0.012, 0.88), (-0.004, 0.62), (0.012, 0.30), (0.016, 0.0)) if s > 0 else ((0.0, 1.0), (0.02, 0.6), (0.025, 0.0))
        surface(k, m, [[within(spot(x + s * up + (jag[s][j] * e * e if s < 0 or i == 0 else jag[1][j] * e), a, e)) for j, a in enumerate(angles)] for i, (up, e) in enumerate(peak)], [[(x + s * up * 2, a * rad) for a in angles] for up, _ in peak], wrap=True)
        m.brush = old
        for _ in range(count):
            a, e = r.uniform(0, 2 * pi), r.uniform(1.0, 1.07) if r.random() < 0.72 else r.uniform(0.05, 1.0) ** 0.6
            p = spot(x - s * r.uniform(0.02, 0.20) * (e > 1), a, e)
            reach = (ragged[0] if s < 0 else ragged[1]) * (0.45 + 1.15 * r.random() ** 1.5) + (0.05 if s > 0 else 0.02) * r.random()
            end = x + s * reach + (0.10 * (1 - e) if e < 1 and s > 0 else 0)
            tip = spot(end, a + r.normal(0, 0.10), e * (1.0 + 0.9 * max(0.0, reach) * r.uniform(0.3, 1.9)))
            mid = (p + tip) / 2 + (tip - spot(end, a, 0)) * 0.02 * r.uniform(-1, 1)
            if r.random() < 0.10:
                # Broken, and it hangs.
                tip = mid + (tip - mid) * 0.5 - UP * r.uniform(0.02, 0.07) * (abs(f.x @ UP) > 0.5)
            side = f.way(0, cos(a) * flat, -sin(a))
            side = unit(side + r.normal(size=3) * 0.5)
            ribbon(k, within(p), within(mid), within(tip), r.uniform(0.0032, 0.0062), side, shade(), unit(f.way(0, sin(a) * flat, cos(a)) + f.x * s * 0.3))
    for lo_, hi_, count, wild in ((-0.44, 0.32, loose, 0.06), (-0.05, 0.36, loose // 2, 0.085)):
        # Those that lie on it, and those that stand out from it over the tie.
        stalks(k, lambda r: spot(r.uniform(long * lo_, long * hi_), r.uniform(0, 2 * pi), 1.025), lambda r: f.x + r.normal(size=3) * wild, count, (0.12, 0.42), (0.003, 0.0058), tone, axis=(spot(0.0, 0.0, 0.0), f.x))
    low = (tie + long / 2) / 2
    for _ in range(loose // 2):
        # Towards its foot they have come loose, and stand out from it or go in under each other.
        x, a, out = -long / 2 + 0.02 + r.uniform(0, low * 1.2), r.uniform(0, 2 * pi), r.uniform(1.02, 1.16)
        end = x + r.uniform(0.10, 0.24)
        p, tip = spot(x - r.uniform(0.0, 0.05), a, out), spot(min(end, tie - 0.01), a + r.normal(0, 0.16), 1.03)
        ribbon(k, within(p), within((p + tip) / 2 + (p - f.at(x, 0, 0)) * 0.03), within(tip), r.uniform(0.0036, 0.0062), unit(f.way(0, cos(a) * flat, -sin(a))), shade(), unit(f.way(0, sin(a) * flat, cos(a))))
    for e in (-0.013, 0.013):
        tube(k, k.clostr, [spot(tie + e + 0.006 * sin(4 * a), a, 1.04) for a in np.linspace(0, 2 * pi, 15)], 0.0105, tone * 1.05, n=5, grain=False, cap=False)
    tube(k, k.clostr, [spot(tie, 1.2, 1.05), spot(tie + 0.03, 1.0, 1.24), spot(tie + 0.07, 0.8, 1.20), spot(tie + 0.11, 0.7, 1.25)], [0.013, 0.011, 0.010, 0.006], tone * 1.1, n=5)
    for _ in range(9):
        ribbon(k, spot(tie + 0.10, 0.72, 1.2), spot(tie + 0.13, 0.7 + r.normal(0, 0.1), 1.25), within(spot(tie + r.uniform(0.15, 0.2), 0.7 + r.normal(0, 0.25), r.uniform(1.2, 1.45))), 0.004, f.z, shade(), f.y)


def pail(k, f, rad, high, tone=ASH, hoops=(0.16, 0.74), bail=None, n=19, full=None, ears=True, hoop=vec(0.30, 0.195, 0.10), kind=CLEFT):
    """A pail of staves. `bail` is the angle that its handle has fallen to, from upright, in degrees."""
    m, r = of(k.clowood, kind), k.r
    was = len(m.p)
    low = 0.84
    wide = lambda t: rad * (low + (1 - low) * t)
    thick = 0.014
    for j in range(n):
        a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
        top = high + r.uniform(-0.0008, 0.0008) + (0.055 if ears and j in (0, n // 2) else 0)
        k.tint(m, tone, 0.10)
        was = len(m.p)
        g, wet = 0.0035, vec(0.50, 0.47, 0.44) * r.uniform(0.8, 1.3)
        q = lambda e, y, inner=0.0: f.at((wide(y / high) - inner) * cos(e), y, (wide(y / high) - inner) * sin(e))
        n_ = lambda e, s=1: f.way(cos(e) * s, -0.1 * s, sin(e) * s)
        mid = (a + b) / 2
        e0, e1 = a + g, b - g
        k_, l_ = (2 * pi * rad / n), top
        out = [n_(a * 0.6 + mid * 0.4), n_(b * 0.6 + mid * 0.4)]
        m.face([q(e0, 0), q(e1, 0), q(e1, top), q(e0, top)], out[0] + out[1], [(0, 0), (k_, 0), (k_, -l_), (0, -l_)], [out[0], out[1], out[1], out[0]], [wet, wet, vec(1.05, 1.05, 1.05), vec(1.05, 1.05, 1.05)])
        m.face([q(e0, 0.02, thick), q(e1, 0.02, thick), q(e1, top, thick), q(e0, top, thick)], n_(mid, -1), [(0, 0), (k_, 0), (k_, -l_), (0, -l_)])
        m.face([q(e0, top), q(e1, top), q(e1, top, thick), q(e0, top, thick)], f.y, [(0, 0), (k_, 0), (k_, thick), (0, thick)])
        if ears and j in (0, n // 2):
            for e, s in ((e0, -1), (e1, 1)):
                m.face([q(e, high - 0.01), q(e, high - 0.01, thick), q(e, top, thick), q(e, top)], f.way(-sin(e) * s, 0, cos(e) * s), [(0, 0), (thick, 0), (thick, -0.06), (0, -0.06)])
        finer(k, m, was, 2.1)
    k.tint(m, tone * 0.7, 0.05)
    m.face([f.at((wide(0.1) - thick) * cos(a), 0.025, (wide(0.1) - thick) * sin(a)) for a in round_about(n)], f.y, [(0.1 * cos(a), 0.1 * sin(a)) for a in round_about(n)])
    of(m, ASHEN)
    for t in hoops:
        y = t * high
        k.tint(m, hoop, 0.1)
        rows = [[f.at((wide(t) + d) * cos(a), y + h, (wide(t) + d) * sin(a)) for a in np.linspace(0, 2 * pi, n + 1)] for h, d in ((-0.013, 0.0), (-0.010, 0.006), (0.010, 0.0065), (0.013, 0.0))]
        surface(k, m, rows, [[(h, a * rad) for a in np.linspace(0, 2 * pi, n + 1)] for h in (0, 0.006, 0.026, 0.03)], wrap=True)
    if full is not None:
        k.tint(k.clay, full, 0.02)
        y = high * 0.62
        k.clay.face([f.at((wide(0.62) - thick) * cos(a), y, (wide(0.62) - thick) * sin(a)) for a in round_about(n)], f.y, [(0, 0)] * n)
    if bail is not None:
        a0 = pi / n
        p, q = (f.at(wide(1.0) * cos(a), high + 0.032, wide(1.0) * sin(a)) for a in (a0, a0 + pi))
        axis, mid = unit(q - p), (p + q) / 2
        up = unit(np.cross(axis, f.z))
        up = up if up @ f.y > 0 else -up
        side = np.cross(axis, up)
        tip = radians(bail)
        d = up * cos(tip) + side * sin(tip)
        half = np.linalg.norm(q - p) / 2 + 0.008
        arc = [mid - axis * half * cos(t) + d * half * 0.95 * sin(t) for t in np.linspace(0, pi, 15)]
        tube(k, of(k.clowood, GREY), arc, [0.006, 0.0075, *[0.0085] * 11, 0.0075, 0.006], hoop * 1.15, n=7)
        for e, s in ((p, -1), (q, 1)):
            k.pole(e - axis * 0.004 * -s, e + axis * 0.02 * s, 0.013, HEMP * 0.5, k.rope_batch, 6, 0.8)


def radians(a):
    return a * pi / 180


def chamber_pot(k, f, rad, tone, handle=0.0, n=24, bare=0.030, inner=None, shape=(1.0, 1.0, 1.0)):
    """A pot for the night: a round belly, a broad flat rim to sit on, and one handle."""
    s = rad / 0.115
    tall, flare, belly = shape  # No two came from the same hand.
    high = 0.155 * s * tall
    outer = [(0.060, 0.0), (0.066, 0.006), (0.088, 0.030), (0.104, 0.062), (0.106, 0.090), (0.098, 0.118), (0.092, 0.132), (0.100, 0.142), (0.122, 0.148), (0.1235, 0.154), (0.119, 0.157), (0.093, 0.150), (0.086, 0.135), (0.094, 0.090), (0.080, 0.035), (0.0, 0.020)]
    outer = [(0.100 + (a - 0.100) * flare if b > 0.139 and a > 0.099 else a * (belly if 0.02 < b < 0.12 else 1), b * tall) for a, b in outer]
    thrown(k, f, [(a * s, b * s) for a, b in outer], tone, n, 0.30, bare=bare * s, oval=k.r.uniform(0.008, 0.028), inner=inner)
    g = f.on(turn=-handle)
    arc = [(0.096, 0.126), (0.118, 0.130), (0.137, 0.124), (0.150, 0.110), (0.154, 0.090), (0.146, 0.071), (0.130, 0.057), (0.106, 0.050)]
    first = len(k.earthen.p)
    p = np.array([g.at(x * s * (1 + 0.5 * (belly - 1)), y * s * tall, 0) for x, y in arc])
    k.tint(k.earthen, tone * 0.95, 0.03)
    k.earthen.shift = np.zeros(2)
    way = np.gradient(p, axis=0)
    rows = []
    for j in range(len(p)):
        out = unit(np.cross(way[j], g.z))
        w, t = (0.014 + 0.006 * (abs(j - 3.5) / 3.5)) * s, 0.0055 * s
        rows.append([p[j] + g.z * w * cos(a) + out * t * sin(a) for a in np.linspace(0, 2 * pi, 11)])
    surface(k, k.earthen, rows, [[(0.09 + 0.02 * j, 0.01 * e) for e in range(11)] for j in range(len(p))], wrap=True)
    sheen(k.earthen, first, 0.4)
    return high


def crock(k, f, rad, high, tone, cover=None, gloss=0.35, string=HEMP):
    """A tall pot, with a skin tied over its mouth if it has a `cover`: wetted, drawn tight, and dried as hard as a drum."""
    body = [(rad * 0.70, 0), (rad * 0.76, 0.006), (rad * 0.94, high * 0.30), (rad, high * 0.56), (rad * 0.90, high * 0.80), (rad * 0.74, high * 0.90), (rad * 0.80, high * 0.97), (rad * 0.80, high), (rad * 0.68, high * 0.995), (rad * 0.64, high * 0.88), (rad * 0.80, high * 0.6), (0, high * 0.5)]
    thrown(k, f, body, tone, 22, gloss, bare=high * 0.13, oval=0.012)
    shines(k, f, body[:6], 0.8, 1.1, high * 0.2)
    if cover is None:
        return
    m, seed, n = k.clolin, int(k.r.integers(1 << 30)), 30
    k.tint(m, cover * 1.25, 0.02)
    angles = np.linspace(0, 2 * pi, n + 1)
    lobe = lambda a: sin(a * 8 + 1.3 * sin(a * 2 + seed % 7)) + 0.6 * sin(a * 5 + seed % 5)
    rows, tones = [], []
    for q, y, wavy, t in ((0.0, 0.998, 0, 1.0), (0.45, 1.000, 0, 1.02), (0.76, 1.006, 0.1, 0.95), (0.825, 0.995, 0.3, 0.85), (0.815, 0.955, 0.5, 0.8), (0.775, 0.920, 0.4, 0.55), (0.84, 0.892, 1.0, 0.80), (0.90, 0.850, 1.5, 0.92), (0.93, 0.800, 2.0, 0.86)):
        rows.append([f.at((rad * q + 0.0026 * wavy * lobe(a) * (q > 0)) * cos(a), high * y - 0.0048 * (wavy / 2.4) * sin(a * 3 + seed % 3), (rad * q + 0.0026 * wavy * lobe(a) * (q > 0)) * sin(a)) for a in angles])
        tones.append([vec(1, 1, 1) * t * (1 + 0.16 * float(noise([(2 * q * cos(a), 2 * q * sin(a), y * 5)], seed)[0]) + 0.035 * wavy * lobe(a)) for a in angles])
    surface(k, m, rows, [[(rad * (q + 0.3 * max(0.0, 0.95 - y)) * cos(a), rad * (q + 0.3 * max(0.0, 0.95 - y)) * sin(a)) for a in angles] for q, y in ((0, 1), (0.45, 1), (0.76, 1), (0.825, 1), (0.9, 0.95), (1.0, 0.92), (1.1, 0.89), (1.3, 0.85), (1.5, 0.81))], wrap=True, tones=tones)
    for y in (0.915, 0.928):
        tube(k, k.rope_batch, [f.at((rad * 0.775 + 0.005) * cos(a), high * y + 0.002 * sin(a + y * 90), (rad * 0.775 + 0.005) * sin(a)) for a in np.linspace(0, 2 * pi, 21)], 0.0030, string, n=4, cap=False)
    tube(k, k.rope_batch, [f.at(rad * 0.84 * cos(a) + 0.01 * t, high * 0.92 - 0.045 * t, rad * 0.84 * sin(a) + 0.012) for t, a in ((0, 1.3), (0.5, 1.25), (1, 1.15))], 0.0028, string, n=4)


def dip(k, a, b, rad, tone, n=6, hung=False):
    """A tallow candle that lies or hangs: `a` is where its wick is and `b` its other end, where the last drop has set. It was dipped some
    thirty times, and so it is thickest low down and nowhere quite round."""
    # Not of `wax`, for the baking lets the light go through that, and each of these has a shadow.
    m, r = k.clopot, k.r
    a, b = np.asarray(a, float), np.asarray(b, float)
    long, way = np.linalg.norm(b - a), unit(b - a)
    first = len(m.p)
    x = unit(np.cross(way, UP if abs(way[1]) < 0.9 else vec(1, 0, 0)))
    z = np.cross(way, x)
    k.tint(m, tone * 0.84, 0.07)
    m.shift = np.zeros(2)  # A strip of the picture is of tallow, `paint_closet.py`.
    bend = (x * r.uniform(-1, 1) + z * r.uniform(-1, 1)) * ((0.0035 if r.random() < 0.75 else 0.0095) if hung else 0.0025)
    if hung:
        middle = ((0.13, 0.78), (0.34, 0.87), (0.58, 0.93), (0.80, 0.98)) if n > 8 else ((0.33, 0.80), (0.68, 0.95))
        rings = ((0.0, 0.18), (0.030, 0.62), *((t + r.uniform(-0.05, 0.05), q) for t, q in middle), (0.950, 1.03), (0.985, 0.80), (r.uniform(1.012, 1.030) if r.random() < 0.4 else 1.004, 0.07))
    else:
        rings = ((0.0, 0.15), (0.014, 0.50), (0.050, 0.78), (0.14, 0.88), (1.0, 1.02)) if n < 10 else ((0.0, 0.09), (0.030, 0.70), (0.985, 1.0), (1.0, 0.80))
    rows = []
    turn = r.uniform(0, 2 * pi)
    for t, q in rings:
        # Thicker where a drop has set on its way down, and never quite in the middle.
        lump = r.uniform(0.955, 1.045) if hung and 0.1 < t < 0.95 else 1.0
        oval, aside = 1 + 0.07 * r.uniform(-1, 1), (x * r.normal() + z * r.normal()) * (0.00045 if hung else 0.0002)
        rows.append([a + aside + way * long * t + bend * sin(pi * t) + (x * cos(e) * oval + z * sin(e)) * rad * q * lump for e in np.linspace(0, 2 * pi, n + 1) + turn])
    spot_, turned_ = r.uniform(0, 90), np.linspace(0, 2 * pi, n + 1)
    tones = [[vec(1, 1, 1) * (1.02 + 0.10 * (t > 0.98) - 0.10 * min(t, 1.0) + 0.30 * float(noise([(1.2 * cos(e), 1.2 * sin(e), spot_ + 5 * t)], 88)[0])) for e in turned_] for t, _ in rings]
    off = r.uniform(0, 1, 2)
    surface(k, m, rows, [[(0.30 * (0.025 + 0.17 * abs(1 - 2 * e / (2 * pi))), off[1] + long * t) for e in turned_] for t, _ in rings], wrap=True, tones=tones)
    if not hung:
        m.brush = m.brush * r.uniform(0.92, 1.16)
        m.face(rows[-1][:-1], unit(way + x * r.uniform(-0.3, 0.3) + z * r.uniform(-0.3, 0.3)), [(0.033 + rad * cos(e), off[1] + rad * sin(e)) for e in turned_[:-1]])  # Where a wire has cut it to its length.
    sheen(m, first, 0.26, 14)


def wick(k, a, way, long=0.03):
    k.tint(k.clay, vec(0.40, 0.34, 0.24), 0.1)
    side = unit(np.cross(way, vec(0.3, 0.2, 1)))
    tip = a + way * long * 0.6 + side * long * 0.35
    k.clay.face([a - side * 0.0012, a + side * 0.0012, tip], np.cross(side, way), [(0, 0)] * 3)


def instead(k, name, into, share):
    """What the shell has made in `name` gets the picture of this room, `into`, and keeps the colour that it had."""
    a, b = k.batches[name], k.batches[into]
    first = len(b.p)
    b.p += a.p
    b.n += a.n
    b.w += a.w
    b.uv += [q * a.tile / b.tile for q in a.uv]
    b.c += [np.asarray(c)[:3] * share for c in a.c]
    b.i += [tuple(e + first for e in t) for t in a.i]
    a.cut(0, 0)


def ticks(*parts, at=()):
    """From where to where, and how close: (from, step), (from, step), ..., to. What has to be there, `at`, takes the place of what is near it."""
    out, last = [], parts[-1]
    for (a, step), b in zip(parts[:-1], [*(p[0] for p in parts[1:-1]), last]):
        n = max(1, round((b - a) / step)) if b > a else 0
        out += [(a + (b - a) * j / n, (b - a) / n) for j in range(n)]
    keep = [e for e in at if parts[0][0] < e < last]
    return np.array(sorted({parts[0][0], last, *keep, *(x for x, step in out if all(abs(x - e) > 0.4 * step for e in keep) and last - x > 0.4 * step)}))


def walls(r, wash=vec(0.66, 0.615, 0.52), timber=TIMBER * 1.1):
    """Lime on daub, as a brush has left it. It is brown where people take hold of it, and the damp of the floor has gone up into its foot."""
    k, rr = r.k, r.k.r
    m = k.clolim
    fine = (1.575, 3.125, 1.065, 1.880)  # Behind the candles, where each of them throws a shadow.
    r.skin = {}
    for number, (side, w) in enumerate(r.w.items()):
        f, long, top, gaps = w.f, w.long, r.high + LAP, [g for g in w.gaps]
        edges_x, edges_y = [0, long, *(x for g in gaps for x in g[:2])], [0, top, *(y for g in gaps for y in g[2:4])]

        def high(x, y, seed=41 + number, edges_x=edges_x, top=top):
            x, y = np.broadcast_arrays(np.asarray(x, float), np.asarray(y, float))
            q = np.stack([x.ravel(), y.ravel(), 0 * x.ravel()], 1)
            out = 0.0105 * noise(q * 2.3, seed) + 0.0042 * noise(q * 6.5, seed + 7)
            near = np.minimum.reduce([np.abs(q[:, 0] - e) for e in edges_x] + [np.abs(q[:, 1] - e) for e in (0, top)])
            return (out * np.clip(near / 0.08, 0, 1)).reshape(x.shape)

        def tone(x, y, seed=91 + number, gaps=gaps, top=top):
            q = np.stack([x.ravel(), y.ravel(), 0 * x.ravel()], 1)
            t = 1 + 0.07 * noise(q * 1.4, seed) + 0.03 * noise(q * 4.0, seed + 3)
            damp = np.exp(-np.maximum(0, q[:, 1] - 0.10 - 0.10 * noise(q * 2.0, seed + 5)) / 0.16)
            smoke = np.exp(-(top - q[:, 1]) / 0.22)
            # Where it was mended the lime is new, and as high as brooms and pails reach it is rubbed.
            new = np.clip(noise(q * 1.25, seed + 21) * 5.5 - 1.1, 0, 1) * 0.15
            rubbed = np.exp(-((q[:, 1] - 0.42) / 0.30) ** 2) * np.clip(0.25 + noise(q * np.array([6.5, 2.2, 1]), seed + 22) * 1.6, 0, 1) * 0.36
            hand = np.zeros(len(q))
            for g in gaps:
                away = np.minimum(np.abs(q[:, 0] - g[0]), np.abs(q[:, 0] - g[1]))
                hand = np.maximum(hand, np.exp(-((q[:, 1] - 1.15) / 0.32) ** 2 - (away / 0.28) ** 2))
            c = (t + new)[:, None] * (1 - rubbed[:, None] * vec(0.8, 1.0, 1.2)) * (1 - damp[:, None] * vec(0.34, 0.42, 0.52)) * (1 - smoke[:, None] * vec(0.20, 0.25, 0.31)) * (1 - hand[:, None] * vec(0.22, 0.30, 0.40))
            return c.reshape(*x.shape, 3)

        r.skin[side] = (f, high, tone, wash, gaps, long)

        def net(xs, ys, skip=()):
            x, y = np.meshgrid(xs, ys)
            h, c, e = high(x, y), tone(x, y) * (vec(0.62, 0.585, 0.55) if side == "front" else 1), 0.02
            nx, ny = (high(x + e, y) - high(x - e, y)) / (2 * e), (high(x, y + e) - high(x, y - e)) / (2 * e)
            for i in range(len(ys) - 1):
                for j in range(len(xs) - 1):
                    mx, my = (xs[j] + xs[j + 1]) / 2, (ys[i] + ys[i + 1]) / 2
                    if any(g[0] < mx < g[1] and g[2] < my < g[3] for g in [*gaps, *skip]):
                        continue
                    c4 = ((i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j))
                    m.face([f.at(x[q], y[q], h[q]) for q in c4], f.z, [(x[q], -y[q]) for q in c4], [f.way(-nx[q], -ny[q], 1) for q in c4], [c[q] for q in c4])
            return xs, ys

        k.tint(m, wash, 0.03)
        own = m.brush.copy(), m.shift
        both = lambda at, half: [q for e in at for q in (e - half, e + half)]
        if side == "west":
            # The chair and the yoke, and the edge of the shadow of the shelves. Behind the post the other net begins.
            net(ticks((0, 0.10), (0.28, 0.052), (1.30, 0.023), (1.40, 0.055), 1.562, at=both((0.185,), 0.011)), ticks((0, 0.12), (0.36, 0.055), (0.56, 0.031), (0.98, 0.055), (1.74, 0.11), top))
            net(ticks((fine[0], 0.0165), fine[1]), ticks((fine[2], 0.041), fine[3]))
            net(ticks((1.562, 0.15), long, at=[*edges_x, *fine[:2], *both((3.114,), 0.018)]), ticks((0, 0.15), top, at=[*fine[2:], *both((0.600, 1.075, 1.900), 0.017)]), [fine])
        elif side == "east":
            # The bag, the apron, and the poles of the brooms.
            net(ticks((0, 0.15), (0.52, 0.042), (1.36, 0.0175), (1.80, 0.16), long, at=[*edges_x, 0.463, *both((0.185,), 0.011)]), ticks((0, 0.10), (0.14, 0.060), (1.62, 0.055), (top, 0.1), top, at=edges_y))
        elif side == "end":
            net(ticks((0, 0.09), (0.18, 0.068), (1.14, 0.060), (1.46, 0.024), (1.66, 0.09), long, at=both((0.185, 1.765), 0.011)), ticks((0, 0.14), (0.42, 0.090), (0.98, 0.068), (1.74, 0.13), top))
        else:
            # Where a board meets the wall there is a corner on each side of it, or the light of the one side would come through to the other.
            net(ticks((0, 0.11), long, at=both((0.017, 1.217, 1.897), 0.019)), ticks((0, 0.10), top, at=both((0.385, 0.800, 1.200, 1.245, 1.575, 1.935), 0.016)))
        r.skirting(side, base=timber * 1.75)
        # Nobody is to see out where a shelf lies against what is not quite flat.
        k.tint(k.clay, wash * 0.4, 0.0)
        for a, b in r.clear(side, 0.0, top):
            k.clay.face([f.at(x, y, -0.02) for x, y in ((a, 0), (b, 0), (b, top), (a, top))], f.z, [(0, 0)] * 4)
        k.batten(f, (0, r.high - 0.24), (long, r.high - 0.24), 0.15, timber * 0.8, thick=0.07, cut=1.4)
        if side != "front":  # There the shelves go from wall to wall.
            r.posts(side, 2.2, timber)
    # Lime has been pushed into the joints where the lantern shows them.
    for side, x, z, lo, hi, rad in (("west", 1.713, 0.004, 0.62, 1.88, 0.007), ("west", 1.887, 0.004, 0.62, 1.88, 0.007), ("front", 1.944, 0.462, 0.17, 2.16, 0.011)):
        ys = np.linspace(lo, hi, 15)
        tube(k, m, [r.w[side].f.at(x + rr.uniform(-0.002, 0.002), y, z) for y in ys], [rad * rr.uniform(0.75, 1.25) for _ in ys], wash * 0.86, n=5, cap=False)
    # The frame of the door does not quite reach the skirting, and behind it is nothing.
    k.tint(k.clay, timber * 0.5, 0.0)
    for v, way in ((19.4012, 1), (20.2488, -1)):
        k.clay.face([HOUSE.at(u, y, v) for u, y in ((10.995, 0), (11.085, 0), (11.085, 0.32), (10.995, 0.32))], HOUSE.z * way, [(0, 0)] * 4)
    for side, x, wide in (("west", 1.05, 0.16), ("east", 1.06, 0.20), ("end", 1.36, 0.14)):
        crumbs(r, side, x, 9, wide)


def splinter(k, at, way, rad, tone, n=9, long=0.05):
    """The end of a piece of wood that broke: pale, and in points of all lengths."""
    r, m = k.r, k.clowood
    way = unit(way)
    x = unit(np.cross(way, UP if abs(way[1]) < 0.9 else vec(1, 0, 0)))
    z = np.cross(way, x)
    for j in range(n):
        a, e = 2 * pi * j / n * 1.0 + r.uniform(-0.3, 0.3), 0.25 + 0.55 * (j % 2) + r.uniform(0, 0.15)
        p = at + (x * cos(a) + z * sin(a)) * rad * e
        l = long * r.uniform(0.35, 1.1) * (1.15 - 0.5 * (cos(a) > 0))
        tube(k, m, [p - way * 0.01, p + way * l * 0.45, p + way * l + (x * r.normal() + z * r.normal()) * 0.002], [rad * 0.42, rad * 0.30, rad * 0.04], tone, n=4, cap=False)


def stuffed(wide, deep, much, floor, lid=9.0, a=12, b=16, steps=110, seed=0, bend=0.10, at=(0, 0, 0)):
    """A sack of two cloths sewn together round their edge, filled with so many cubic metres of feathers and laid down on `floor(x, z)`.
    Gives the two sides as nets of places in its own frame, the upper and the lower."""
    top = np.arange(a * b).reshape(a, b)
    low = top.copy()
    low[1:-1, 1:-1] = a * b + np.arange((a - 2) * (b - 2)).reshape(a - 2, b - 2)
    z, x = np.meshgrid(np.linspace(-deep / 2, deep / 2, a), np.linspace(-wide / 2, wide / 2, b), indexing="ij")
    r = np.random.default_rng(seed)
    x, z = at[0] + x * cos(radians(at[2])) + z * sin(radians(at[2])), at[1] + z * cos(radians(at[2])) - x * sin(radians(at[2]))
    swell = np.sin(np.linspace(0, pi, a))[:, None] * np.sin(np.linspace(0, pi, b))[None] * 0.05
    q = np.zeros((low.max() + 1, 3))
    q[low] = np.stack([x, -swell, z], 2)
    q[top] = np.stack([x, swell, z], 2)
    q[:, 1] += r.normal(0, 0.002, len(q))
    q[:, 1] += floor(q[:, 0], q[:, 2]) + 0.06
    # Its corners were cut round, or they would stand out like ears.
    u, v = np.linspace(-1, 1, a)[:, None], np.linspace(-1, 1, b)[None]
    cut = (1 - 0.15 * (u * v) ** 4)[:, :, None] * np.stack([0 * u + v * wide / 2, u * deep / 2 + 0 * v], 2)
    flat = np.zeros((low.max() + 1, 2))
    flat[low] = flat[top] = cut
    bonds, seen = {}, set()
    for net in (top, low):
        for di, dj, strong in ((1, 0, 1.0), (0, 1, 1.0), (1, 1, 0.5), (1, -1, 0.5), (2, 0, bend), (0, 2, bend)):
            for i in range(a - di):
                for j in range(max(0, -dj), b - max(0, dj)):
                    one, two = net[i, j], net[i + di, j + dj]
                    if (one, two) in seen:
                        continue
                    seen.add((one, two))
                    colour = ((i // di) % 2 if di else (j // dj) % 2, net is top)
                    bonds.setdefault((di, dj, strong, colour), []).append((one, two))
    bonds = [(one, two, key[2], np.linalg.norm(flat[one] - flat[two], axis=1), key[0] + abs(key[1]) > 1 and key[0] * key[1] == 0) for key, (one, two) in ((key, np.array(v).T) for key, v in bonds.items())]
    tri = []
    for net, s in ((top, 1), (low, -1)):
        p, r_, s_, t = net[:-1, :-1].ravel(), net[:-1, 1:].ravel(), net[1:, 1:].ravel(), net[1:, :-1].ravel()
        tri += [np.stack([p, t, s_] if s > 0 else [p, s_, t], 1), np.stack([p, s_, r_] if s > 0 else [p, r_, s_], 1)]
    tri = np.concatenate(tri)
    old = q.copy()
    for step in range(steps):
        new = q + (q - old) * 0.95 + vec(0, -9.81, 0) / 3600
        old, q = q, new
        for _ in range(5):
            for one, two, strong, long, only_short in bonds:
                d = q[two] - q[one]
                l = np.maximum(np.linalg.norm(d, axis=1), 1e-9)
                off = (l - long) / l * strong
                if only_short:
                    off = np.where(l < long, off, 0)
                share = (off / 2)[:, None] * d
                q[one] += share
                q[two] -= share
            A, B, C = (q[tri[:, e]] for e in range(3))
            volume = (A * np.cross(B, C)).sum() / 6
            slope = np.zeros_like(q)
            for e, way in enumerate((np.cross(B, C), np.cross(C, A), np.cross(A, B))):
                np.add.at(slope, tri[:, e], way / 6)
            slope -= slope.mean(0)
            q -= slope * (volume - much * min(1.0, (step + 20) / 60)) / max((slope ** 2).sum(), 1e-9) * 0.5
            least = floor(q[:, 0], q[:, 2])
            hit = q[:, 1] < least
            q[hit, 1] = least[hit]
            old[hit] += (q - old)[hit] * 0.7
            high = q[:, 1] > lid
            q[high, 1] = lid + (q[high, 1] - lid) * 0.5
    return q[top], q[low]


def ribbon(k, a, mid, b, wide, side, tone, toward=UP):
    """One stalk, in two pieces, that looks `toward` something."""
    m = k.straw
    m.brush, m.shift = tone, np.zeros(2)
    for p, q, s, t in ((a, mid, 1, 1), (mid, b, 1, 0.55)):
        e = [p - side * wide / 2 * s, p + side * wide / 2 * s, q + side * wide / 2 * t, q - side * wide / 2 * t]
        out = unit(np.cross(e[1] - e[0], e[3] - e[0]))
        out = out if out @ toward > 0 else -out
        m.face(e, out, [(0, 0)] * 4, [out + toward * 0.6] * 4)


def mirror(m, first):
    """Metal that has been scoured: what it shows is the room, the lamp in it and the dark floor under it."""
    lamp = HOUSE.at(*LAMP)
    for j in range(first, len(m.p)):
        to = unit(EYE - m.p[j])
        back = unit(2 * (m.n[j] @ to) * m.n[j] - to)
        toward = max(0.0, float(back @ unit(lamp - m.p[j])))
        room = 0.34 + 0.52 * max(0.0, back[1]) ** 0.7 - 0.24 * max(0.0, -back[1]) + 0.16 * float(noise([back * 2.6], 3)[0])
        m.c[j] = m.c[j] * max(0.12, room) * 2.1 + vec(1.0, 0.78, 0.42) * (1.4 * toward ** 60 + 0.28 * toward ** 9)


def floor(r):
    """Boards that have been scrubbed with sand every Saturday: grey, of all widths, hollow where one stands, with the nails proud of them."""
    k, rr, (u0, u1, v0, v1) = r.k, r.k.r, r.spec.box
    m = k.oak
    cuts, u = [u0], u0
    while u1 - u > 0.40:
        u += rr.uniform(0.17, 0.35)
        cuts.append(u)
    cuts.append(u1)

    def high(u, v, seed=5):
        q = np.array([(u * 3, v * 3, 0.5)])
        tread = 0.008 * np.exp(-((u - 10.62) / 0.34) ** 2 - ((v - 19.80) / 0.42) ** 2) + 0.005 * np.exp(-((u - 10.30) / 0.30) ** 2 - ((v - 19.0) / 0.5) ** 2)
        return -float(tread) + 0.0014 * float(noise(q, seed)[0])

    def dirt(u, v):
        """Pale where feet and the broom go, and dark along the walls and under the shelves."""
        wall = min(u - 9.10, 11.05 - u, v - 17.40, 21.00 - v)
        away = np.exp(-max(0.0, wall) / 0.13)
        q = np.array([(u * 2.1, v * 2.1, 0.5)])
        t = 1 + 0.12 * float(noise(q, 21)[0]) + 0.07 * float(noise(q * 3.3, 22)[0])
        pale = np.exp(-((u - 10.45) / 0.42) ** 2 - ((v - 19.25) / 0.85) ** 2)
        mud = np.exp(-((u - 10.90) / 0.30) ** 2 - ((v - 19.80) / 0.38) ** 2) * (0.55 + 0.6 * float(noise(q * 5.1, 23)[0]))
        return vec(1, 1, 1) * t * (0.80 + 0.34 * pale) * (1 - away * vec(0.42, 0.45, 0.49)) * (1 - max(0.0, float(mud)) * vec(0.45, 0.48, 0.52))

    for a, b in zip(cuts, cuts[1:]):
        ends = [v0, *([v0 + rr.uniform(0.25, 0.75) * (v1 - v0)] if rr.random() < 0.22 else []), v1]
        for c, d in zip(ends, ends[1:]):
            k.tint(of(m, rr.choice((SILVER, SAWN, CLEFT, GREY), p=(0.5, 0.2, 0.15, 0.15))), vec(1.12, 1.10, 1.06) * (1 if rr.random() > 0.2 else 0.80), 0.10)
            g, h, lift = rr.uniform(0.001, 0.0035), rr.uniform(0.001, 0.003), rr.uniform(-0.0025, 0.0015)
            us = [a + g, a + g + 0.006, *np.linspace(a, b, max(2, round((b - a) / 0.08)) + 1)[1:-1], b - h - 0.006, b - h]
            vs = np.linspace(c + 0.0015, d - 0.0015, max(2, round((d - c) / 0.105)) + 1)
            w = (b - a) / 2
            # Each has cupped a little, and its edges are worn round.
            shape = lambda u, v: high(u, v) + lift + 0.0018 * ((u - (a + b) / 2) / w) ** 2 - (0.0035 if u in (us[0], us[-1]) else 0.0)
            tilt = lambda u: -0.55 if u == us[0] else 0.55 if u == us[-1] else 0.0
            net = [[(HOUSE.at(u, shape(u, v), v), dirt(u, v) * (0.62 if u in (us[0], us[-1]) else 1.0)) for u in us] for v in vs]
            for j in range(len(vs) - 1):
                for i in range(len(us) - 1):
                    c4 = ((j, i), (j, i + 1), (j + 1, i + 1), (j + 1, i))
                    m.face([net[p][q][0] for p, q in c4], UP, [(us[q], -vs[p]) for p, q in c4], [UP + HOUSE.x * tilt(us[q]) for p, q in c4], [net[p][q][1] for p, q in c4])
            for v in (17.76, 18.48, 19.20, 19.92, 20.64):
                for u in (a + 0.028, b - 0.032):
                    if c < v < d:
                        u_, v_ = u + rr.uniform(-0.006, 0.006), v + rr.uniform(-0.02, 0.02)
                        k.tint(k.clay, IRON_ * 1.5, 0.3)
                        k.clay.face([HOUSE.at(u_ + 0.0042 * cos(e), shape(u_, v_) + 0.0012, v_ + 0.0042 * sin(e)) for e in round_about(6)], UP, [(0, 0)] * 6)
    of(m, None)
    r.under(u0, u1, v0, v1)


def drops(r):
    """Tallow that has fallen, on the board under the candles and on the floor before it."""
    k, rr, f = r.k, r.k.r, r.w["west"].f
    for j in range(22):
        on_board = j < 15
        x = rr.uniform(1.95, 3.02)
        z = rr.uniform(0.255, 0.335) if on_board else 0.36 + abs(rr.normal(0, 0.14))
        y = 1.073 if on_board else 0.001
        size = rr.uniform(0.003, 0.008) * (1 if on_board else 1.3)
        k.tint(k.wax, TALLOW_ * (rr.uniform(0.75, 0.95) if on_board else rr.uniform(0.38, 0.55)), 0.05)
        a, oval = rr.uniform(0, pi), rr.uniform(0.7, 1.0)
        k.wax.face([f.at(x + size * cos(e + a) * oval, y + 0.0008, z + size * sin(e + a)) for e in round_about(7)], UP, [(0, 0)] * 7)


def finer(k, m, first, much=2.0):
    """The same picture for something small: its grain is finer, and no two pieces were cut from the same spot."""
    off = k.r.uniform(0, 1, 2)
    for j in range(first, len(m.uv)):
        m.uv[j] = np.asarray(m.uv[j]) * much + off


def glint(k, p, n, wide=0.0035, high=0.0075, much=1.0):
    """The lantern itself, as small as it is in a glaze: at `p`, on a face that looks along `n`."""
    n = unit(n)
    x = unit(np.cross(UP, n)) if abs(n[1]) < 0.95 else unit(np.cross(vec(0, 0, 1), n))
    y = np.cross(n, x)
    p = np.asarray(p, float) + n * 0.0009
    ring = lambda q: [p + x * wide * q * cos(a) + y * high * q * (sin(a) + 0.12 * cos(2 * a)) for a in np.linspace(0, 2 * pi, 9)]
    k.lit.brush = vec(1, 1, 1)
    a, b = ring(0.55), ring(1.0)
    hot, dim = vec(1.0, 0.74, 0.42) * 0.62 * much, vec(0.45, 0.28, 0.13) * 0.30 * much
    k.lit.face(a[:-1], n, [(0, 0)] * 8, tones=[hot] * 8)
    for j in range(8):
        k.lit.face([a[j], a[j + 1], b[j + 1], b[j]], n, [(0, 0)] * 4, tones=[hot, hot, dim, dim])


def shines(k, f, rings, much=1.0, size=1.0, low=0.0):
    """Look for the places on something round where whoever stands in the room sees the lantern, and put it there: one on the belly and one on the rim."""
    lamp = HOUSE.at(*LAMP)
    best = []
    for (q0, y0), (q1, y1) in zip(rings, rings[1:]):
        if y1 < y0:
            break
        if max(y0, y1) < low or q0 < 1e-4 and q1 < 1e-4:
            continue
        out = unit(vec(y1 - y0, q0 - q1, 0))
        for t in (0.25, 0.5, 0.75):
            q, y = q0 + (q1 - q0) * t, y0 + (y1 - y0) * t
            for a in np.linspace(0, 2 * pi, 49)[:-1]:
                n = f.way(out[0] * cos(a), out[1], out[0] * sin(a))
                p = f.at(q * cos(a), y, q * sin(a))
                h = unit(unit(lamp - p) + unit(EYE - p))
                best.append((float(n @ h), y, p, n))
    best.sort(key=lambda e: -e[0])
    if not best or best[0][0] < 0.93:
        return
    _, y, p, n = best[0]
    size = size * k.r.uniform(0.7, 1.25)
    glint(k, p, n, 0.0034 * size, 0.0062 * size, much * k.r.uniform(0.35, 0.7))
    other = next((e for e in best if abs(e[1] - y) > 0.035 and e[0] > 0.93), None)
    if other:
        glint(k, other[2], other[3], 0.0060 * size, 0.0022 * size, much * 0.8)


def crumbs(r, side, x, n=14, wide=0.10):
    """What has come down out of a hole in the wall, and lies where the broom did not take it."""
    k, rr, f = r.k, r.k.r, r.w[side].f
    for j in range(n):
        size = rr.uniform(0.003, 0.011) * (1.5 if j < 2 else 1)
        c = f.at(x + rr.normal(0, wide), size * 0.35, 0.055 + abs(rr.normal(0, 0.05)))
        q = [c + vec(size * cos(a) * rr.uniform(0.6, 1.1), 0, size * sin(a) * rr.uniform(0.6, 1.1)) for a in round_about(5)]
        k.tint(k.clay, (vec(0.52, 0.47, 0.38) if rr.random() < 0.6 else vec(0.30, 0.22, 0.14)) * 0.8, 0.15)
        top = c + UP * size * 0.45
        k.clay.face([p + UP * size * 0.2 for p in q], UP, [(0, 0)] * 5)
        for a, b in zip(q, q[1:] + q[:1]):
            k.clay.face([a - UP * size * 0.4, b - UP * size * 0.4, b + UP * size * 0.2, a + UP * size * 0.2], (a + b) / 2 - c, [(0, 0)] * 4)


def keys(k, f):
    """For the doors upstairs, on a ring of iron that hangs from a peg at the foot of the frame."""
    r = k.r
    ring = 0.034
    tube(k, k.clay, [f.at(ring * sin(a), -ring + ring * cos(a) + 0.006, 0.004 * sin(a)) for a in np.linspace(0, 2 * pi, 15)], 0.0028, IRON_ * 2.0, n=5, cap=False)
    for j, (a, long) in enumerate(((-0.55, 0.115), (-0.22, 0.095), (0.06, 0.13), (0.34, 0.088), (0.62, 0.105))):
        top = vec(ring * sin(a) * 0.9, -ring - ring * cos(a) + 0.006, 0.004 + 0.004 * j)
        d = unit(vec(0.30 * a, -1, 0.02 * (j - 2)))
        side = vec(-d[1], d[0], 0) * (-1) ** j
        tone = (IRON_ * 2.2, vec(0.085, 0.060, 0.042), IRON_ * 1.8)[j % 3]
        o = top + d * 0.014
        tube(k, k.clay, [f.at(*(o + (d * cos(e) + side * sin(e)) * 0.0135)) for e in np.linspace(0, 2 * pi, 11)], 0.0025, tone, n=5, cap=False)
        tube(k, k.clay, [f.at(*(o + d * t)) for t in (0.0135, 0.02, 0.024, 0.030, long)], [0.0035, 0.0052, 0.0052, 0.0036, 0.0036], tone, n=5)
        for t, w in ((long - 0.006, 0.020), (long - 0.019, 0.016)):
            p, q = o + d * t, o + d * t + side * w
            k.beam(f.at(*p), f.at(*q), 0.003, 0.009, tone, up=f.z, m=k.clay, chip=0)


def bag(k, f, tone=TOW * 1.35):
    """A bag of sacking with a cord in its hem, full of pegs for the washing, from a peg at the foot of the frame."""
    r, n = k.r, 30
    k.tint(k.clolin, tone, 0.03)
    angles = np.linspace(0, 2 * pi, n + 1)
    lobe = lambda a: sin(7 * a + 0.8) + 0.5 * sin(12 * a)
    lump = int(r.integers(1 << 30))
    rows, uv, run = [], [], 0.0
    for wide, flat, y, pleat in ((0.040, 0.6, -0.085, 0.35), (0.030, 0.7, -0.105, 0.35), (0.020, 0.9, -0.122, 0.25), (0.034, 0.9, -0.140, 0.25), (0.066, 0.75, -0.185, 0.12), (0.090, 0.62, -0.245, 0.05), (0.100, 0.56, -0.305, 0.0), (0.097, 0.56, -0.340, 0.0), (0.084, 0.56, -0.368, 0.0), (0.060, 0.55, -0.387, 0.0), (0.030, 0.55, -0.398, 0.0), (0.0, 0.5, -0.400, 0.0)):
        rows.append([f.at(wide * (1 + pleat * lobe(a) + 0.12 * (wide > 0.05) * float(noise([(3 * cos(a), 3 * sin(a), y * 14)], lump)[0])) * cos(a), y + 0.006 * sin(3 * a) * (pleat > 0.3), 0.064 + 0.012 * (0.1 - wide) / 0.1 + wide * flat * (1 + pleat * lobe(a)) * sin(a)) for a in angles])
        uv.append([(0.085 * a, -y) for a in angles])
    surface(k, k.clolin, rows, uv, wrap=True)
    cord = HEMP * 0.8
    tube(k, k.rope_batch, [f.at(0.024 * cos(a), -0.122 + 0.002 * sin(a), 0.072 + 0.022 * sin(a)) for a in np.linspace(0, 2 * pi, 13)], 0.0032, cord, n=5, cap=False)
    for s in (-1, 1):
        tube(k, k.rope_batch, [f.at(s * 0.020, -0.120, 0.072), f.at(s * 0.016, -0.06, 0.070), f.at(s * 0.006, 0.0, 0.064), f.at(0.0, 0.012, 0.056)], 0.0030, cord, n=4, cap=False)
    # One of them has worked its way out.
    first = len(k.clowood.p)
    for x, a in ((0.018, 24), (-0.022, -15)):
        g = f.on(x, -0.125, 0.070, roll=a)
        k.beam(g.at(0, 0, 0), g.at(0, 0.085, 0), 0.010, 0.012, ASH * 1.2, up=g.z, m=k.clowood, chip=0.001)
    finer(k, k.clowood, first, 2.5)


def yoke(k, f):
    """For two pails at once: a beam of willow that was hollowed for the neck, and a cord with a hook at each end. It lies on two pegs in the wall, at
    the foot of the frame."""
    r, m = k.r, of(k.clowood, CLEFT)
    first = len(m.p)
    k.tint(m, ASH * 0.90, 0.04)
    half, n, rows, uv, tones = 0.46, 14, [], [], []
    angles = np.linspace(0, 2 * pi, n + 1)
    for s in np.linspace(-1, 1, 15):
        wide = 0.020 + 0.034 * np.exp(-(s / 0.34) ** 2) + 0.008 * np.exp(-((abs(s) - 0.95) / 0.06) ** 2)
        thick = 0.018 + 0.006 * np.exp(-(s / 0.5) ** 2)
        drop = -0.045 * abs(s) ** 1.6 + 0.008
        hollow = 0.030 * np.exp(-(s / 0.17) ** 2)
        rows.append([f.at(half * s, drop + wide * sin(a) - (hollow if sin(a) < 0 else 0) * sin(a) * -1 * 0.9, 0.060 + thick * cos(a)) for a in angles])
        uv.append([(0.02 * a, -half * s) for a in angles])
        tones.append([vec(1, 1, 1) * (1.15 - 0.30 * np.exp(-(s / 0.25) ** 2) * (sin(a) < 0.2)) for a in angles])
    surface(k, m, rows, uv, wrap=True, tones=tones)
    for row, s in ((rows[0], -1), (rows[-1], 1)):
        m.face(row[:-1], f.x * s, [(0.03 * cos(a), 0.03 * sin(a)) for a in angles[:-1]])
    finer(k, m, first, 1.3)
    for s in (-1, 1):
        x, y = s * half * 0.94, -0.045 * 0.94 ** 1.6 + 0.008
        tube(k, k.rope_batch, [f.at(x + 0.006 * cos(a), y + 0.036 * sin(a), 0.060 + 0.030 * cos(a)) for a in np.linspace(0, 2 * pi, 11)], 0.0042, HEMP * 0.8, n=5, cap=False)
        long = 0.33 if s < 0 else 0.30
        tube(k, k.rope_batch, [f.at(x, y - 0.034, 0.060), f.at(x + 0.003, y - long * 0.5, 0.052), f.at(x, y - long, 0.050)], 0.0042, HEMP * 0.85, n=5, cap=False)
        tube(k, k.clay, [f.at(x + 0.010 * sin(a) - 0.0, y - long - 0.010 + 0.010 * cos(a), 0.050) for a in np.linspace(0, 2 * pi, 8)], 0.0026, IRON_ * 1.8, n=5, cap=False)
        tube(k, k.clay, [f.at(x, y - long - 0.020, 0.050), f.at(x, y - long - 0.045, 0.050), *(f.at(x + 0.020 - 0.020 * cos(a), y - long - 0.050 - 0.020 * sin(a), 0.050) for a in np.linspace(0, pi * 1.05, 8))], [0.0040] * 7 + [0.0036, 0.0030, 0.0014], IRON_ * 1.8, n=6)
    for s in (-0.52, 0.50):
        tube(k, m, [f.at(half * s, -0.036, 0.0), f.at(half * s, -0.030, 0.07), f.at(half * s, -0.012, 0.150)], [0.014, 0.0125, 0.0145], OLD_ASH * 0.9, n=8)


def soot(k, at, rad, much, names):
    """What a flame has done to all that is over it."""
    for name in names:
        m = k.batches[name]
        for j, q in enumerate(m.p):
            q = np.asarray(q)
            if q[1] > at[1] + 0.10:
                e = float(np.exp(-((q[0] - at[0]) ** 2 + (q[2] - at[2]) ** 2) / rad ** 2)) * much
                if e > 0.02:
                    m.c[j] = np.asarray(m.c[j])[:3] * (1 - e * vec(0.80, 0.84, 0.88))


# ------------------------------------------------------------------------------------------------- what stands in it
def lantern(r, f, strong, size=0.070):
    """A lantern of horn by its ring, which hangs at the top of the frame: two rounds of ash, eight staves between them, a hoop round the middle,
    and a hat of pierced iron. The horn is scraped thin and brown with smoke, and what was the door of it has come off: there one sees the candle."""
    k = r.always
    m, s, rr, wood = k.clay, size, k.r, of(k.clowood, SMOKED)
    tin, ash = vec(0.080, 0.064, 0.048), vec(0.150, 0.094, 0.052)
    tube(k, m, [f.at(0.026 * sin(a), -0.028 + 0.028 * cos(a), 0.004 * sin(a)) for a in np.linspace(0, 2 * pi, 15)], 0.0032, IRON_ * 1.6, n=5, cap=False)
    top, high, n = -0.052, 0.170, 26
    y1, y0 = top - 0.085, top - 0.085 - high
    k.tint(m, tin, 0.02)
    first = len(m.p)
    dent = lambda a, y: 1 + 0.05 * float(noise([(1.5 * cos(a), 1.5 * sin(a), y * 14)], 12)[0]) - 0.10 * float(np.exp(-(((a - 4.4 + pi) % (2 * pi) - pi) / 0.35) ** 2))
    rings = [(0.007, top), (0.016, top - 0.010), (s * 0.52, top - 0.042), (s * 0.93, top - 0.072), (s * 0.90, top - 0.074), (0.0, top - 0.070)]
    angles = np.linspace(0, 2 * pi, n + 1)
    surface(k, m, [[f.at(q * dent(a, y) * cos(a), y + 0.003 * sin(2 * a + 1) * (q > s), q * dent(a, y) * sin(a)) for a in angles] for q, y in rings], [[(0, 0)] * (n + 1)] * len(rings), wrap=True)
    sheen(m, first, 0.05, 8)
    # Three rows of holes, punched from within with a nail.
    for q, y, count, turn in ((0.030, top - 0.0295, 7, 0.2), (0.044, top - 0.0485, 10, 0.5), (0.056, top - 0.0615, 13, 0.1)):
        for a in round_about(count, turn):
            k.lit.brush = vec(0.30, 0.19, 0.10)
            k.lit.face([f.at(*(vec(q * 1.03 * cos(a), y + 0.0022, q * 1.03 * sin(a)) + vec(-sin(a), 0, cos(a)) * 0.0024 * cos(e) + vec(cos(a) * 0.6, -0.5, sin(a) * 0.6) * 0.0028 * sin(e))) for e in round_about(5)], f.way(cos(a), 1.0, sin(a)), [(0, 0)] * 5)
    was = len(wood.p)
    for lo, hi, q in ((y0 - 0.022, y0, 1.14), (y1, y1 + 0.015, 1.10)):
        turned(k, f, [(0.0, lo), (s * q * 0.96, lo), (s * q, lo + 0.003), (s * q * 1.005, (lo + hi) / 2), (s * q, hi - 0.003), (s * q * 0.96, hi), (0, hi)], ash, n)
    posts = [0.62 + pi / 4 * j for j in range(8)]
    lean = lambda a, y: 1 + 0.02 * sin(3 * a) * (y - y0) / high
    for a in posts:
        q = s * 1.02
        k.beam(f.at(q * cos(a), y0, q * sin(a)), f.at(q * lean(a, y1) * cos(a), y1, q * lean(a, y1) * sin(a)), 0.0095, 0.007, ash * rr.uniform(0.8, 1.2), up=f.way(cos(a), 0, sin(a)), chip=0, m=wood, ends=False)
    finer(k, wood, was, 1.8)
    half = (y0 + y1) / 2 + 0.006
    k.tint(m, tin, 0.02)
    k.lathe(m, f, [(s * 1.05, half - 0.005), (s * 1.085, half - 0.004), (s * 1.085, half + 0.004), (s * 1.05, half + 0.005)], n)
    # The candle end on its spike, and the flame.
    low = y0 + 0.002
    stump = 0.070
    k.tint(k.wax, TALLOW_ * 1.1, 0.0)
    k.lathe(k.wax, f.on(0.002, 0, -0.001), [(0.030, low), (0.022, low + 0.004), (0.0135, low + 0.012), (0.0128, low + stump - 0.004), (0.0105, low + stump), (0.0, low + stump - 0.002)], 12)
    tube(k, m, [f.at(0.002, low + stump - 0.002, 0), f.at(0.003, low + stump + 0.010, 0.001)], 0.0013, IRON_, n=4)
    mid = low + stump + 0.020
    shape = ((0.0, 0.0015, 0.35), (0.006, 0.0062, 0.75), (0.014, 0.0078, 1.35), (0.024, 0.0058, 1.3), (0.036, 0.0026, 1.0), (0.046, 0.0, 0.7))
    k.lit.brush = vec(1, 1, 1)
    for (h0, q0, t0), (h1, q1, t1) in zip(shape, shape[1:]):
        for a, b in zip(np.linspace(0, 2 * pi, 8), np.linspace(0, 2 * pi, 8)[1:]):
            at = lambda q, h, e: f.at(0.003 + q * cos(e), low + stump + 0.006 + h, q * sin(e))
            k.lit.face([at(q0, h0, a), at(q0, h0, b), at(q1, h1, b), at(q1, h1, a)], f.way(cos(a), 0, sin(a)), [(0, 0)] * 4, tones=[vec(1, 0.92, 0.72) * t for t in (t0, t0, t1, t1)])
    # The horn: six panes of it, no two as clear. What is beside the flame is bright, and that is a small part of it.
    rows = np.array(sorted({*np.linspace(y0, mid - 0.026, 4), mid - 0.014, mid - 0.004, mid + 0.007, mid + 0.019, mid + 0.031, mid + 0.044, y1 - 0.03, y1}))
    for j_, start in enumerate(posts[:6]):
        around = start + pi / 8 + np.array([-1, -0.66, -0.33, 0, 0.33, 0.66, 1]) * (pi / 8 - 0.06)
        clear = (1.0, 0.72, 0.9, 0.6, 0.85, 0.75)[j_]
        bulge = lambda a, y: s * (0.985 + 0.010 * float(noise([(3 * cos(a), 3 * sin(a), y * 22)], 9)[0]))
        for i in range(len(rows) - 1):
            for j in range(len(around) - 1):
                q = [(around[j], rows[i]), (around[j + 1], rows[i]), (around[j + 1], rows[i + 1]), (around[j], rows[i + 1])]
                tone = []
                for a, y in q:
                    side = (a - start - pi / 8) / (pi / 8)
                    up_ = (y - mid) / (0.034 if y > mid else 0.016)  # The flame itself, seen through the horn.
                    eye = np.array([(EYE - f.at(0, 0, 0)) @ e for e in (f.x, f.y, f.z)])
                    here = vec(bulge(a, y) * cos(a), y, bulge(a, y) * sin(a))
                    if here[0] * eye[0] + here[2] * eye[2] > 0:
                        t_ = -(here[0] * (here - eye)[0] + here[2] * (here - eye)[2]) / ((here - eye)[0] ** 2 + (here - eye)[2] ** 2)
                        past = here + (here - eye) * t_
                        up_ = (past[1] - mid) / (0.034 if past[1] > mid else 0.016)
                        glow_ = float(np.exp(-(up_ ** 2) * 1.2 - (hypot(past[0], past[2]) / 0.013) ** 2))
                    else:
                        glow_ = float(np.exp(-(up_ ** 2) * 1.2 - (side / max(0.16, 0.42 - 0.20 * max(0.0, up_))) ** 2))
                    wide = float(np.exp(-((y - mid) / 0.060) ** 2)) * (1 - 0.35 * side ** 2)
                    sooty = min(1.0, max(0.0, (y - mid - 0.012) / 0.065))
                    streak = 1 + 0.50 * float(noise([(9 * cos(a), 9 * sin(a), 9 * y)], 5)[0]) + 0.45 * float(noise([(26 * cos(a), 26 * sin(a), 34 * y)], 6)[0])
                    tone.append((vec(0.98, 0.64, 0.28) * wide + vec(0.110, 0.062, 0.022) + vec(1.55, 1.25, 0.74) * glow_) * max(0.25, streak) * clear * (1 - sooty * vec(0.55, 0.67, 0.80)))
                k.lit.brush = vec(1, 1, 1)
                k.lit.face([f.at(bulge(a, y) * cos(a), y, bulge(a, y) * sin(a)) for a, y in q], f.way(cos(q[0][0]), 0, sin(q[0][0])), [(0, 0)] * 4, tones=tone)
    k.light(f.at(0.003, mid, 0), 0.007, strong, True)


def linen_shelves(r):
    """From wall to wall across the north end: five boards, three uprights, and two hundredweight of linen."""
    k, f, rr = r.k, r.w["front"].f, r.k.r
    deep, old = 0.46, TIMBER * vec(1.20, 1.28, 1.42)
    left, mid, right = 0.035, 1.235, 1.915
    for x in (left, mid, right):
        of(k.oak, CLEFT)
        plank(k, f.at(x - 0.018, 0.0, deep / 2), f.at(x - 0.018, 2.155, deep / 2), deep, 0.036 if x < right else 0.075, old * rr.uniform(0.9, 1.05), up=-f.x, worn=0.8)
    shelves = dict(a=(left, mid, 0.385), b=(left, mid, 0.80), c=(left, mid, 1.20), d=(left, mid, 1.575), e=(left, right, 1.935), g=(mid, right, 0.80), h=(mid, right, 1.245))
    for key, (x0, x1, y) in shelves.items():
        # Towards Z is the front, so it goes from the right to the left.
        new = key == "b"  # The one that broke.
        plank(k, f.at(x0, y, deep / 2), f.at(x1, y, deep / 2), deep, 0.030, ASH * 1.0 if new else vec(0.205, 0.163, 0.122) if key in "cg" else old * rr.uniform(0.78, 1.42) * vec(1, rr.uniform(0.97, 1.05), rr.uniform(0.92, 1.14)), m=of(k.clowood, ASHEN) if new else of(k.clowood, ELM) if key in "cg" else of(k.oak, dict(a=GREY, d=PINE, e=CLEFT, h=SAWN)[key]), sag=0.012 if x1 - x0 > 1 else 0.004, worn=1.0)
        for x in (x0 + 0.015, x1 - 0.025):
            k.beam(f.at(x, y - 0.045, 0.06), f.at(x, y - 0.045, deep - 0.03), 0.022, 0.03, old * 0.7, chip=0.003)
    k.solid(f, (0, 1.95), (0, deep), (0, 2.0))
    # Each board stands in the uprights with a tenon, and two pegs hold it.
    for key, (x0, x1, y) in shelves.items():
        for x in (x0 - 0.018, x1 - 0.018 if x1 < right else None):
            if x is not None and key in "abcd":
                for dy in (-0.006, -0.026):
                    c, pale = f.at(x + rr.uniform(-0.006, 0.006), y + dy, deep + 0.0035), rr.uniform(0.6, 1.3)
                    k.tint(k.clowood, vec(0.30, 0.20, 0.11) * pale, 0.05)
                    k.clowood.face([c + f.x * 0.0052 * cos(a) + f.y * 0.0052 * sin(a) for a in round_about(7)], f.z, [(0.005 * cos(a), 0.005 * sin(a)) for a in round_about(7)])
    on = lambda key, x, sag=0.010: f.on(x, shelves[key][2] - sag, 0.005)
    piece = lambda high, tone, **more: dict(high=high, tone=tone, **more)
    some = lambda n, lo, hi, tones, **more: [piece(rr.uniform(lo, hi), tones[int(rr.integers(len(tones)))] * rr.uniform(0.9, 1.08), raw=bool(rr.random() < 0.12), **more) for _ in range(n)]
    for_ply = lambda p: p.update(plies=max(1, round(p["high"] / 0.021)))
    z = deep / 2
    # a: what is heavy. Blankets of wool, folded in four.
    pile(k, on("a", 0.27).on(0, 0, z - 0.005), 0.40, 0.42, [piece(0.085, WOOL * 1.1, plies=2, bands=((-0.14, -0.10, MADDER), (-0.085, -0.075, MADDER))), piece(0.075, vec(0.42, 0.36, 0.27), plies=1), piece(0.08, vec(0.145, 0.160, 0.095), plies=2), piece(0.07, WOOL * 0.8, plies=1)])
    pile(k, on("a", 0.72).on(0, 0, z - 0.01), 0.42, 0.41, [piece(0.09, vec(0.215, 0.100, 0.068), plies=2), piece(0.08, WOOL, plies=1, bands=((0.08, 0.12, BONE * 0.7), (0.135, 0.145, BONE * 0.7))), piece(0.085, vec(0.098, 0.138, 0.185), plies=2)], lean=-0.6)
    crock(k, on("a", 1.085).on(0, 0, 0.27), 0.088, 0.25, vec(0.20, 0.13, 0.06), cover=vec(0.36, 0.28, 0.18))
    # b and c: sheets for the beds. A rag in the knot has the colour of the door that they belong to.
    twine = HEMP * 0.95
    for x, rag, n, lean in ((0.215, vec(0.15, 0.20, 0.27), 6, 0.9), (0.625, vec(0.19, 0.24, 0.13), 5, -0.3), (1.01, vec(0.46, 0.34, 0.14), 6, 0.4)):
        pieces = some(n, 0.030, 0.066, (SHEET, ECRU, FINE_LINEN, SHEET * vec(1.0, 0.94, 0.80), SHEET * vec(0.80, 0.81, 0.82), ECRU * 0.85))
        [for_ply(p) for p in pieces]
        if x == 0.625:
            pieces[-1]["patch"] = (0.078, 0.146, 0.100, vec(0.40, 0.33, 0.24))
        pile(k, on("b", x).on(0, 0, z - 0.008 + (0.030 if x > 1 else 0), turn=-9 if x > 1 else rr.uniform(-3, 3)), 0.345, 0.40, pieces, tie=twine if rag is not None else None, rag=rag, lean=lean, loops=int(rr.integers(0, 3)))
    for x, rag, n, lean in ((0.225, vec(0.36, 0.15, 0.10), 5, -0.2), (0.60, None, 3, 0.5), (0.985, vec(0.30, 0.21, 0.31), 6, -0.4)):
        pieces = some(n, 0.026, 0.060, (SHEET, FINE_LINEN, FINE_LINEN, ECRU, SHEET * vec(0.97, 0.91, 0.76), SHEET * vec(0.82, 0.83, 0.85)))
        [for_ply(p) for p in pieces]
        if x == 0.60:
            pieces[-1].update(wide=0.31, patch=(-0.10, -0.015, 0.055, SHEET * 0.72))
        tall = pile(k, on("c", x).on(0, 0, z - 0.012, turn=7 if x < 0.3 else rr.uniform(-4, 4)), 0.34, 0.39, pieces, tie=twine * 0.9 if rag is not None else None, rag=rag, lean=lean, loops=int(rr.integers(0, 3)))
        if x == 0.60:
            # Somebody was in a hurry, and has thrown one back unfolded.
            flung(k, on("c", 0.630), FINE_LINEN * 0.95, tall + 0.028, z + 0.212, deep + 0.014)
    # d: towels with blue woven into them, napkins, and a pile that somebody has taken from in a hurry.
    blue = lambda: [(-0.085, -0.070, WOAD), (-0.060, -0.054, WOAD), (-0.046, -0.022, WOAD), (-0.014, -0.008, WOAD)]
    pile(k, on("d", 0.19).on(0, 0, z), 0.25, 0.37, [piece(rr.uniform(0.013, 0.021), FINE_LINEN * rr.uniform(0.86, 1.02) * vec(1, rr.uniform(0.95, 1), rr.uniform(0.84, 1)), plies=1, bands=blue(), front=7) for _ in range(9)], lean=0.5)
    pile(k, on("d", 0.475).on(0, 0, z + 0.02), 0.22, 0.32, [piece(rr.uniform(0.014, 0.024), FINE_LINEN * rr.uniform(0.84, 1.04), plies=1, front=7) for _ in range(8)], lean=-0.5)
    pile(k, on("d", 0.735).on(0, 0, z + 0.01), 0.22, 0.32, [piece(rr.uniform(0.015, 0.026), SHEET * rr.uniform(0.82, 1.04), plies=1, front=7) for _ in range(5)], lean=1.2)
    # The bowl for the eggs, which ought to be in the kitchen.
    g = on("d", 0.965, 0.006).on(0, 0, 0.315, turn=20)
    of(k.clowood, ASHEN)
    turned(k, g, [(0.045, 0), (0.050, 0.006), (0.085, 0.026), (0.102, 0.046), (0.101, 0.049), (0.095, 0.046), (0.075, 0.024), (0, 0.012)], ASH * 0.9, 20)
    # Somebody has been called away from their ale.
    thrown(k, on("d", 1.135, 0.006).on(0, 0, 0.37, turn=60), [(0.030, 0), (0.033, 0.004), (0.038, 0.030), (0.036, 0.062), (0.039, 0.088), (0.041, 0.092), (0.036, 0.090), (0.032, 0.060), (0, 0.050)], vec(0.245, 0.215, 0.170), 20, 0.10, oval=0.02)
    # e: blankets for the winter, as high as one reaches.
    pile(k, on("e", 0.285).on(0, 0, z, turn=-3), 0.42, 0.41, [piece(0.070, WELD * 0.60, plies=2), piece(0.062, WOOL * 0.8, plies=1, bands=((0.05, 0.09, UMBER), (0.10, 0.11, UMBER))), piece(0.066, MADDER * 1.0, plies=2), piece(0.050, vec(0.44, 0.38, 0.29), plies=1)], lean=0.8)
    pile(k, on("e", 0.655).on(0, 0, z - 0.03, turn=9), 0.28, 0.34, [piece(0.055, WOOL * 0.95, plies=1, bands=((0.06, 0.075, UMBER),)), piece(0.060, vec(0.40, 0.33, 0.24), plies=1)], lean=-0.9)
    pile(k, on("e", 0.985).on(0, 0, z - 0.01, turn=5), 0.40, 0.40, [piece(0.064, vec(0.44, 0.38, 0.29), plies=1, bands=((-0.12, -0.08, MADDER * 0.9), (-0.07, -0.06, MADDER * 0.9))), piece(0.072, WOOL * 0.75, plies=2), piece(0.058, WOOL * 1.1, plies=1)], lean=-0.7)
    pillow(k, f.on(1.60, shelves["e"][2] + 0.0, 0.24), 0.56, 0.38, 0.014, ECRU, at=(0, 0, 9))
    # h: the pillows, which are always too many for it. Those below have all the others on them.
    g, over = f.on(1.575, shelves["h"][2] - 0.004, 0.235), None
    for wide, deep_, much, tone, lid, at, cell, keep in ((0.60, 0.41, 0.0150, ECRU * 1.05, 0.105, (0.0, 0.0, 2), "one", False), (0.58, 0.42, 0.0185, SHEET, 0.225, (0.012, 0.018, -4), "one", True), (0.56, 0.38, 0.0125, FINE_LINEN * 0.96, 0.325, (-0.015, 0.0, 6), "two", False), (0.59, 0.41, 0.0190, SHEET * 1.06, 0.60, (0.010, 0.000, -7), "two", True)):
        over = pillow(k, g, wide, deep_, much, tone, over, lid, at=at, cell=cell, keep=keep)
    # g: soap, lye, and what the pots for washing are.
    crock(k, on("g", 1.37, 0.003).on(0, 0, 0.27), 0.095, 0.27, vec(0.34, 0.20, 0.075), cover=vec(0.40, 0.315, 0.205))
    crock(k, on("g", 1.575, 0.003).on(0, 0, 0.20), 0.085, 0.30, vec(0.105, 0.12, 0.05), cover=None)
    g = on("g", 1.745, 0.003).on(0, 0, 0.30)
    for j in range(4):
        thrown(k, g.on(rr.uniform(-0.004, 0.004), 0.028 * j, rr.uniform(-0.004, 0.004)), [(0.05, 0), (0.055, 0.004), (0.098, 0.050), (0.116, 0.060), (0.118, 0.065), (0.114, 0.067), (0.096, 0.058), (0.05, 0.012), (0, 0.010)], (vec(0.36, 0.24, 0.10), vec(0.42, 0.33, 0.18))[j % 2] * rr.uniform(0.85, 1.1), 20, 0.10)
    for y, n in ((1.06, 5), (1.45, 4), (0.66, 3)):
        notches(k, f.on(mid - 0.018, y, deep + 0.0035), n)
    return shelves


def notches(k, f, n):
    """One for each that there are, cut in the edge of the upright with a knife."""
    r = k.r
    for j in range(n):
        y, long = -0.0135 * j - 0.012 * (j // 3) + r.normal(0, 0.0024), r.uniform(0.009, 0.018)
        x, tilt = 0.017, r.normal(0, 0.0011)
        for lo, hi, tone in ((0.0, 0.0024, vec(0.030, 0.018, 0.010)), (-0.0016, 0.0, vec(0.34, 0.23, 0.13))):
            k.tint(k.clay, tone, 0.1)
            k.clay.face([f.at(x, y + lo, 0), f.at(x, y + hi, 0), f.at(x - long, y + tilt + hi * 0.3, 0), f.at(x - long, y + tilt + lo * 0.3, 0)], f.z, [(0, 0)] * 4)


def candle_wall(r):
    """Along the west wall. Candles hang by their wicks from two rods, more lie in boxes and bundles under them, and below are the pots for
    the night and the pails."""
    k, f, rr = r.k, r.w["west"].f, r.k.r
    x0, x1, deep = 1.56, 3.14, 0.34
    old = TIMBER * 1.15
    for x in (x0, x1 - 0.01):
        of(k.oak, SILVER)
        plank(k, f.at(x - 0.016, 0, deep / 2), f.at(x - 0.016, 2.10, deep / 2), deep, 0.034, old, up=-f.x, worn=0.8)
    low, work, top = 0.60, 1.075, 1.90
    grey = vec(0.215, 0.165, 0.120)  # The low board is of elm that has been wet for twenty years.
    for y, d, sag in ((low, deep, 0.010), (work, deep + 0.02, 0.008), (top, deep - 0.02, 0.014)):
        plank(k, f.at(x0, y, d / 2), f.at(x1, y, d / 2), d, 0.032, grey if y == low else vec(0.225, 0.178, 0.132) if y == work else old * rr.uniform(0.95, 1.2), m=of(k.clowood, GREY) if y == low else of(k.clowood, ELM) if y == work else of(k.oak, SAWN), sag=sag, worn=1.0, pale=0.72 if y == low else 1.0)
    k.solid(f, (x0 - 0.03, x1), (0, deep + 0.02), (0, 2.1))
    # The rods lie in notches of three arms under the top board.
    for x in (x0 + 0.04, (x0 + x1) / 2, x1 - 0.07):
        k.beam(f.at(x, top - 0.065, 0.02), f.at(x, top - 0.065, 0.315), 0.026, 0.035, old * 0.8, chip=0.004)
    for z, low_, where in ((0.120, 0.055, ((0.10, 0.52), (0.60, 0.76), (0.86, 1.46))), (0.262, 0.0, ((0.09, 0.44), (0.50, 0.74), (1.02, 1.30), (1.37, 1.47)))):
        y = top - 0.10 - low_
        if low_:
            # This one hangs in two loops under the arms.
            for x in (x0 + 0.055, x1 - 0.085):
                tube(k, k.rope_batch, [f.at(x, y - 0.011, z), f.at(x + 0.004, y + 0.03, z + 0.013), f.at(x + 0.002, top - 0.05, z + 0.006), f.at(x - 0.003, y + 0.03, z - 0.012), f.at(x, y - 0.011, z)], 0.003, HEMP * 0.8, n=4, cap=False)
        tube(k, of(k.clowood, SILVER), [f.at(x0 + 0.02, y, z), f.at((x0 + x1) / 2, y - 0.008, z), f.at(x1 - 0.045, y, z)], [0.0095, 0.008, 0.0088], vec(0.20, 0.158, 0.115), n=7)
        for lo, hi in where:
            x, dipped = x0 + lo, TALLOW_ * rr.uniform(0.90, 1.05) * vec(1, rr.uniform(0.96, 1.0), rr.uniform(0.85, 1.0))
            size = rr.uniform(0.215, 0.255)
            while x < x0 + hi:
                # Each on a loop of its wick.
                long, rad = size * rr.uniform(0.95, 1.10), rr.uniform(0.0078, 0.0092)
                a = f.at(x + rr.uniform(-0.002, 0.002), y - rr.uniform(0.032, 0.046), z + rr.uniform(-0.003, 0.003))
                b = a - UP * long + f.x * rr.normal(0, 0.0025) + f.z * rr.normal(0, 0.004)
                for s in (-1, 1):
                    line = [f.at(x, y + 0.0095, z), f.at(x + 0.001, y, z + s * 0.0095), f.at(x, y - 0.014, z + s * 0.005), a - UP * 0.004]
                    strip(k, k.clay, line, f.x, 0.0042, vec(0.43, 0.36, 0.25), 0.1, toward=f.z + UP * 0.4)
                dip(k, a, b, rad * (1.12 if rr.random() < 0.15 else 1), dipped * rr.uniform(0.88, 1.06), n=12 if z > 0.2 else 8, hung=True)
                # Two that touched while they were warm stay together, and here and there one has been taken.
                x += 0.0185 if rr.random() < 0.16 else 0.062 if rr.random() < 0.08 else rr.uniform(0.024, 0.040)
    # On the board: an open box with the gross that is in use, bundles by the dozen, and the best ones, of wax.
    g = f.on(x0 + 0.27, work - 0.006, 0.175, turn=3)
    box(k, g, 0.36, 0.25, 0.115)
    for layer in range(4):
        for j in range(13):
            if layer == 3 and j > 7:
                continue
            x = -0.157 + 0.0258 * j + (0.0125 if layer % 2 else 0) + rr.uniform(-0.002, 0.002)
            y, tone = 0.026 + 0.0215 * layer, TALLOW_ * rr.uniform(0.85, 1.08)
            turn = -1 if rr.random() < 0.5 else 1
            dip(k, g.at(x, y, -0.105 * turn), g.at(x + rr.uniform(-0.004, 0.004), y, 0.105 * turn), 0.0116, tone)
    for j, (x, y, tone) in enumerate([(0.575 + 0.093 * a + 0.0465 * (b % 2), 0.070 * b, TALLOW_) for a, b in ((0, 0), (1, 0), (2, 0), (3, 0), (0, 1), (1, 1))] + [(1.10 + 0.093 * a + 0.0465 * b, 0.068 * b, BEES) for a, b in ((0, 0), (1, 0), (2, 0), (0, 1))]):
        bundle(k, f.on(x0 + x, work - 0.004 + y, 0.185 + rr.uniform(-0.015, 0.02), turn=rr.uniform(-3, 3), roll=rr.uniform(-20, 20) * 0), tone * rr.uniform(0.9, 1.05))
    # A dozen of which the twine went, and two that broke when they fell.
    for x, z, turn, long in ((0.925, 0.19, 4, 0.235), (0.951, 0.215, 9, 0.23), (0.978, 0.18, 6, 0.235), (1.003, 0.23, 15, 0.24), (1.040, 0.20, 24, 0.235)):
        g, s_ = f.on(x0 + x, work - 0.003, z, turn=turn), 1 if rr.random() < 0.6 else -1
        dip(k, g.at(0, 0.0108, s_ * long / 2), g.at(0, 0.0108, -s_ * long / 2), 0.0108, TALLOW_ * rr.uniform(0.82, 1.05), n=9)
        if s_ > 0:
            wick(k, g.at(0, 0.0108, long / 2), g.z, 0.022)
    for x, z, turn, long in ((0.945, 0.338, 72, 0.085), (1.035, 0.335, 102, 0.060)):
        g = f.on(x0 + x, work - 0.003, z, turn=turn)
        dip(k, g.at(0, 0.0108, -long / 2), g.at(0, 0.0108, long / 2), 0.0108, TALLOW_ * 0.95, n=9)
    candlestick(k, f.on(x0 + 1.43, work - 0.002, 0.20), IRON_ * 1.3, 0.17)
    candlestick(k, f.on(x0 + 1.48, work - 0.002, 0.09), BRASS * 0.8, 0.21)
    # The pots, mouth up and mouth down, as they came back from the pump.
    greens, browns, yellows = vec(0.085, 0.125, 0.040), vec(0.17, 0.085, 0.035), vec(0.42, 0.25, 0.07)
    y = low - 0.006
    slip, raw = vec(0.50, 0.38, 0.19), vec(0.33, 0.185, 0.10)
    for x, rad, tone, handle, kind, more in ((0.15, 0.112, browns, 20, dict(shape=(0.92, 1.0, 1.06)), (greens * 1.1, dict(inner=greens * 1.5, shape=(1.05, 0.62, 1.0)))), (0.43, 0.118, greens, 145, dict(bare=0.065, shape=(0.80, 1.20, 1.12)), None), (0.71, 0.110, yellows, 75, dict(shape=(0.96, 1.05, 1.02)), (browns * 1.3, dict(inner=slip * 0.8))), (0.98, 0.117, raw, -30, dict(bare=0.10, inner=slip, shape=(1.08, 0.66, 1.07)), None), (1.25, 0.106, greens * 1.2, 100, dict(bare=0.05, shape=(0.95, 0.85, 1.05)), (raw * 1.2, dict(bare=0.125, inner=yellows, shape=(0.84, 1.15, 1.08))))  , (1.475, 0.096, yellows * 0.85, 170, dict(shape=(1.18, 0.45, 1.0)), None)):
        g = f.on(x0 + x + rr.uniform(-0.016, 0.016), y, 0.180 + rr.uniform(-0.055, 0.030))
        TOUCHES.append((g.o, 0.12, 0.05, "clowood"))
        high = chamber_pot(k, g, rad, tone, handle, **kind)
        if more is not None:
            # One in the other, as far as the belly lets it.
            chamber_pot(k, g.on(0.004, high * 0.745, 0.003, pitch=rr.uniform(-5, 5), roll=rr.uniform(-6, 6)), rad * 0.94, more[0], handle + rr.choice([-1, 1]) * rr.uniform(70, 150), **more[1])
    # On top: what is to be mended some day.
    return dict(x0=x0, x1=x1, deep=deep, low=low, work=work, top=top)


def box(k, f, wide, deep, high, tone=ASH * 0.95, thick=0.013, kind=SILVER):
    """A box of thin boards without a lid, its foot in the middle of the frame."""
    m = of(k.clowood, kind)
    was = len(m.p)
    k.beam(f.at(-wide / 2, thick / 2, 0), f.at(wide / 2, thick / 2, 0), deep, thick, tone * 0.8, m=m, chip=0.001)
    for z in (-1, 1):
        k.beam(f.at(-wide / 2, high / 2 + 0.006, z * (deep - thick) / 2), f.at(wide / 2, high / 2 + 0.006, z * (deep - thick) / 2), thick, high, tone, m=m, chip=0.002)
    for x in (-1, 1):
        k.beam(f.at(x * (wide - thick) / 2, high / 2 + 0.004, -deep / 2 + thick), f.at(x * (wide - thick) / 2, high / 2 + 0.004, deep / 2 - thick), thick, high - 0.004, tone * 0.93, m=m, chip=0.002)
    finer(k, m, was, 1.9)
    # Nails, and the rust that has run from them.
    for x in (-1, 1):
        for y in (0.25, 0.75):
            c = f.at(x * (wide / 2 - 0.010), high * y, deep / 2 + 0.0008)
            k.tint(k.clay, IRON_, 0.1)
            k.clay.face([c + f.x * 0.003 * cos(a) + f.y * 0.003 * sin(a) for a in round_about(6)], f.z, [(0, 0)] * 6)


def bundle(k, f, tone, long=0.235, rad=0.0108):
    """A dozen, tied with twine, their ends towards Z."""
    r = k.r
    spots = [(-1.5, 0), (-0.5, 0), (0.5, 0), (1.5, 0), (-1, 1), (0, 1), (1, 1), (-0.5, 2), (0.5, 2), (-1, -0.0)]
    spots = [(x * 2, 0) for x in (-1, 0, 1)] + [(x * 2, 1.732) for x in (-1.5, -0.5, 0.5, 1.5)] + [(x * 2, 3.464) for x in (-1, 0, 1)] + [(x * 2, 5.196) for x in (-0.5, 0.5)]
    for x, y in spots:
        out = r.uniform(-0.009, 0.009)
        a, b = f.at(x * rad * 0.98, rad * (1 + y * 0.97), long / 2 + out), f.at(x * rad * 0.98, rad * (1 + y * 0.97), -long / 2 + out)
        wicks = r.random() < 0.66
        dip(k, *((a, b) if wicks else (b, a)), rad * r.uniform(0.90, 1.04), tone * r.uniform(0.80, 1.10) * vec(1, r.uniform(0.96, 1.01), r.uniform(0.84, 1.04)), n=8 if wicks else 10)
        if wicks:
            wick(k, a, f.z, 0.022)
    hull = [(-3.1, 0.3), (-2.3, -0.95), (2.3, -0.95), (3.1, 0.3), (4.05, 1.5), (3.0, 3.9), (1.9, 6.0), (0.8, 6.3), (-0.8, 6.3), (-1.9, 6.0), (-3.0, 3.9), (-4.05, 1.5), (-3.1, 0.3)]
    for z in (long * 0.20,):
        tube(k, k.rope_batch, [f.at(x * rad * 0.985, rad * (1 + y * 0.97), z + 0.002 * sin(j)) for j, (x, y) in enumerate(hull)], 0.0024, HEMP * 0.95, n=4, cap=False)


def candlestick(k, f, tone, high):
    """Turned, with a broad foot and a pan for the drips."""
    first = len(k.clay.p)
    k.tint(k.clay, tone, 0.05)
    k.lathe(k.clay, f, [(0.060, 0.0), (0.063, 0.010), (0.056, 0.013), (0.020, 0.026), (0.0085, 0.040), (0.0080, high * 0.48), (0.0135, high * 0.515), (0.0080, high * 0.55), (0.0085, high * 0.76), (0.030, high * 0.775), (0.032, high * 0.80), (0.0135, high * 0.80), (0.0145, high), (0.0105, high), (0, high * 0.92)], 14)
    sheen(k.clay, first, 0.25, 22)


def brooms(r):
    """What sweeps, along the east wall: twigs and heather, and on the pegs over them a bag, an apron and the keys."""
    k, f, rr = r.k, r.w["east"].f, r.k.r
    # A board with pegs, and the brooms against it.
    y = 1.60
    plank(k, f.at(0.86, y + 0.05, 0.014), f.at(1.74, y + 0.05, 0.014), 0.10, 0.028, vec(0.185, 0.130, 0.085), m=of(k.clowood, SILVER), up=-f.z * -1, worn=0.3, pale=0.8)
    for x in (0.93, 1.18, 1.41, 1.54, 1.67):
        tube(k, k.clowood, [f.at(x, y, 0.02), f.at(x + 0.002, y + 0.014, 0.075), f.at(x + 0.002, y + 0.030, 0.105)], [0.011, 0.009, 0.0105], ASH * 0.8, n=7)
    besom(k, f.at(1.66, 0.012, 0.25), f.at(1.72, 1.50, 0.045), 0.60, rad=0.104, count=54)
    besom(k, f.at(1.44, 0.012, 0.22), f.at(1.49, 1.36, 0.045), 0.47, tone=vec(0.27, 0.185, 0.075), rad=0.092, count=44, wood=OLD_ASH)
    keys(k, f.on(1.54, y + 0.020, 0.088))
    bag(k, f.on(0.93, y + 0.008, 0.0))
    k.solid(f, (1.30, 1.84), (0, 0.30), (0, 1.5))


def besom(k, foot, head, long, tone=vec(0.13, 0.065, 0.038), rad=0.085, count=66, wood=ASH):
    """Birch twigs round an ash pole, held by three withies. `foot` is where the twigs meet the floor, and there they bend: the whole broom
    leans its weight on them."""
    r = k.r
    way = unit(head - foot)
    x = unit(np.cross(way, UP + vec(0.1, 0, 0)))
    z = np.cross(way, x)
    neck = foot + way * long
    bend = x * 0.022 + z * 0.012
    full = np.linalg.norm(head - foot)
    ts = np.linspace(long - 0.18, full, 7)
    first = len(k.clowood.p)
    tube(k, of(k.clowood, CLEFT), [foot + way * t + bend * sin(pi * (t - long + 0.18) / (full - long + 0.18)) for t in ts], [0.0135, 0.014, 0.014, 0.0135, 0.0135, 0.013, 0.012], wood, n=8)
    finer(k, k.clowood, first, 1.2)
    k.tint(k.clostr, tone * 0.62, 0.02)
    angles, seed = np.linspace(0, 2 * pi, 14), int(r.integers(1 << 30))
    rows, uv = [], []
    for t, q in ((long + 0.05, 0.012), (long + 0.035, 0.026), (long - 0.015, 0.030), (long - 0.035, 0.035), (long - 0.055, 0.033), (long - 0.088, 0.042), (long - 0.12, 0.040), (long * 0.5, 0.058), (0.13, rad * 0.78), (0.070, rad * 0.80), (0.075, 0.0)):
        jag = [1 + (0.16 if t < long - 0.13 else 0.07) * float(noise([(2.6 * cos(a), 2.6 * sin(a), t * 3)], seed)[0]) for a in angles]
        ends = [0.055 * float(noise([(4 * cos(a), 4 * sin(a), 0.3)], seed + 1)[0]) * (t == 0.070) for a in angles]
        rows.append([foot + way * (t + e) + (x * cos(a) + z * sin(a)) * q * j for a, j, e in zip(angles, jag, ends)])
        uv.append([(t, a * 0.05) for a in angles])
    surface(k, k.clostr, rows, uv, wrap=True)
    m = k.clay
    swept = unit(vec(r.normal(), 0, r.normal()))  # The way that it was last drawn, and the twigs have kept.
    for j in range(count):
        a, e = r.uniform(0, 2 * pi), r.random() ** 0.5
        q = x * cos(a) + z * sin(a)
        start = neck + way * r.uniform(-0.02, 0.05) + q * (0.020 + 0.012 * e)
        tip = foot + q * rad * (0.25 + 0.80 * e) + swept * 0.035 + way * r.uniform(-0.075, 0.07) + x * r.normal(0, 0.008)
        mid = (start * 0.45 + tip * 0.55) + q * 0.010 * r.uniform(-0.3, 1.2)
        rr_ = r.uniform(0.0015, 0.0030)
        c = tone * r.uniform(0.55, 1.5)
        over = 0.004 - tip[1]
        if over > 0:
            # It does not go through the floor, so it lies along it.
            out = unit(vec(*(q * 0.8 + swept * 0.9)) * vec(1, 0, 1))
            knee = tip * 0.72 + mid * 0.28
            knee = knee + UP * max(0.0, 0.010 - knee[1])
            tip = knee * vec(1, 0, 1) + out * (0.03 + over * 0.9) + UP * r.uniform(0.002, 0.006)
            tube(k, m, [start, mid, knee, tip], [rr_ * 1.2, rr_, rr_ * 0.7, rr_ * 0.35], c, n=3, cap=False)
        else:
            tube(k, m, [start, mid, tip], [rr_ * 1.2, rr_, rr_ * 0.35], c, n=3, cap=False)
        if r.random() < 0.38:
            side = unit(q * r.uniform(0.2, 1) + r.normal(size=3) * 0.5)
            end = tip + side * r.uniform(0.01, 0.035) + way * r.uniform(0.0, 0.05)
            end[1] = max(end[1], 0.003)
            tube(k, m, [mid, mid * 0.45 + tip * 0.55 + side * 0.018, end], [rr_ * 0.6, rr_ * 0.5, rr_ * 0.25], c * 1.1, n=3, cap=False)
    for t, q in ((long - 0.015, 0.034), (long - 0.055, 0.037), (long - 0.12, 0.044)):
        c = foot + way * t
        for e in (0, 0.007):
            tube(k, of(k.clowood, GREY), [c + way * (e + 0.004 * sin(a)) + (x * cos(a) + z * sin(a)) * q for a in np.linspace(0, 2 * pi, 13)], 0.0042, vec(0.33, 0.21, 0.10), n=5, cap=False)


def straw(r):
    """Behind the door, for the beds: sheaves that lean where they were put down, and one that has burst."""
    k, rr = r.k, r.k.r
    f = r.w["end"].f
    for x, z, lean, tip, long, rad, tone, tie, fan in ((0.20, 0.10, -3, 8, 1.33, 0.118, 0.94, -0.16, (1.20, 1.50)), (0.52, 0.17, 9, 12, 1.12, 0.098, 1.08, -0.05, (1.35, 1.75)), (0.90, 0.11, -6, 9, 1.27, 0.132, 0.98, -0.20, (1.20, 1.42))):
        g = f.on(x, long / 2 * cos(radians(tip)), z + 0.20 - long / 2 * sin(radians(tip)) * 0.5, turn=rr.uniform(-20, 20))
        g = g.on(0, 0, 0, pitch=-tip, roll=lean).on(0, 0, 0, roll=90)
        sheaf(k, g, long, rad, tone=STRAW * tone, tie=tie, fan=fan, middle=True, slump={0.20: (0.0, 0.0), 0.52: (0.34, 0.30), 0.90: (-0.18, 0.05)}[x])
    # The one that lies has slipped out of its twist, and somebody has pulled an armful from it.
    sheaf(k, f.on(0.66, 0.0, 0.54, turn=-7), 1.02, 0.115, tie=-0.27, tone=STRAW * 0.93, rims=(95, 170), fan=(1.25, 1.75), ragged=(0.05, 0.26), flat=0.78)
    k.solid(f, (0.0, 1.28), (0, 0.66), (0, 0.72))
    heap = lambda q: f.at(min(1.30, max(0.05, 0.28 + q.normal(0, 0.20))), 0.012 + 0.05 * q.random() ** 2, max(0.25, 0.58 + q.normal(0, 0.09)))
    stalks(k, heap, lambda q: f.way(1.0, 0.10 * q.normal(), 0.55 * q.normal()), 120, (0.10, 0.34), (0.003, 0.0055), STRAW * 0.95, kink=0.5)
    # What has fallen on the floor, most of it near.
    spot = lambda q: HOUSE.at(min(10.93, max(9.5, 10.35 + q.normal(0, 0.42))), q.uniform(0.003, 0.012), min(20.3, 20.25 - abs(q.normal(0, 0.55))))
    stalks(k, spot, lambda q: vec(q.normal(), 0.02 * q.normal(), q.normal()), 120, (0.04, 0.26), (0.0022, 0.0042), STRAW * 0.95, kink=0.35)


def chair(r):
    """Three legs, and the fourth on the seat, with the glue and the cord that somebody fetched in the autumn. A turner made it, all of round
    sticks, in the time of the landlord's grandfather."""
    k, rr = r.k, r.k.r
    f = place(9.50, 0.0, 19.93, 78)
    wood, torn = vec(0.235, 0.172, 0.115), vec(0.56, 0.42, 0.26)
    m = of(k.clowood, ELM)
    was = len(m.p)
    w, d, seat = 0.215, 0.20, 0.44
    g = f.on(0, 0.0, 0.0, pitch=-7.0, roll=4.0)
    groove = (0, 0.20, 0.208, 0.216, 0.5, 0.78, 0.788, 0.796, 1)
    spindle = lambda a, b, rad, tone=wood, n=10: tube(k, m, [a + (b - a) * t for t in groove], np.array([0.90, 1.03, 1.0, 1.04, 0.97, 1.05, 1.0, 1.02, 0.93]) * rad, tone, n=n)
    for x in (-1, 1):
        # Above they are only cut off, and round from hands.
        spindle(g.at(x * w, 0, -d), g.at(x * w * 0.98, 0.97, -d - 0.05), 0.0265)
        tube(k, m, [g.at(x * w * 0.98, 0.97 + y, -d - 0.05) for y in (-0.004, 0.008, 0.015, 0.017)], [0.0245, 0.0225, 0.014, 0.0], wood * 1.2, n=10)
    spindle(g.at(-w, 0, d), g.at(-w, seat + 0.03, d), 0.0255)
    # Of the right one in front only the stump is left in its hole.
    tube(k, m, [g.at(w, seat - 0.055, d), g.at(w, seat - 0.01, d), g.at(w, seat + 0.03, d)], [0.021, 0.025, 0.024], wood, n=9)
    splinter(k, g.at(w, seat - 0.05, d), -g.y, 0.024, torn, 11, 0.055)
    # Under the stump a billet from the woodpile, so that it stands until somebody has time.
    c = g.at(w - 0.012, seat - 0.10, d - 0.035)
    top, bark = c[1], vec(0.20, 0.155, 0.11)
    tube(k, of(k.clowood, GREY), [vec(c[0], e * top, c[2]) + vec(0.006 * sin(5 * e), 0, 0.004 * cos(4 * e)) for e in (0.0, 0.12, 0.5, 0.9, 1.0)], [0.055, 0.052, 0.049, 0.050, 0.049], bark, n=11, spread=0.02)
    k.tint(of(k.clowood, ASHEN), vec(0.47, 0.34, 0.20), 0.02)
    k.clowood.face([vec(c[0] + 0.049 * cos(a), top + 0.001, c[2] + 0.049 * sin(a)) for a in round_about(11)], UP, [(0.05 * cos(a), 0.05 * sin(a)) for a in round_about(11)])
    of(m, ELM)
    for y in (0.15, 0.27):
        tube(k, m, [g.at(-w, y, -d), g.at(-w, y, d)], 0.0145, wood * 1.1, n=8)
        tube(k, m, [g.at(-w, y + 0.03, -d), g.at(w, y + 0.03, -d)], 0.0145, wood * 0.95, n=8)
    tube(k, m, [g.at(w, 0.15, -d), g.at(w + 0.006, 0.135, d * 0.9)], [0.0145, 0.012], wood * 1.1, n=8)
    for a, b in (((-w, -d), (w, -d)), ((-w, d), (w, d)), ((-w, -d), (-w, d)), ((w, -d), (w, d))):
        tube(k, m, [g.at(a[0], seat, a[1]), g.at(b[0], seat, b[1])], 0.014, wood * 0.9, n=8)
    # Two boards across its back, let into the posts and pegged, and the lower one is from a barrel.
    back = lambda y: -d - 0.05 * y / 0.97
    for y, high, tone in ((0.655, 0.085, vec(0.35, 0.245, 0.145)), (0.865, 0.105, wood * 1.05)):
        of(m, CLEFT if y < 0.8 else ELM)
        k.beam(g.at(-w * 0.97, y, back(y)), g.at(w * 0.97, y + 0.006, back(y)), 0.017, high, tone, m=m, chip=0.006, cut=0.2)
        for x in (-1, 1):
            tube(k, m, [g.at(x * w * 0.985, y + 0.010, back(y) + 0.020), g.at(x * w * 0.985, y + 0.011, back(y) + 0.0305)], [0.0052, 0.0045], tone * 1.3, n=6)
    finer(k, of(m, ELM), was, 1.2)
    rush_seat(k, g.on(0, seat, 0), w, d)
    # The leg, where it was laid.
    h = g.on(-0.02, seat + 0.039, 0.01, turn=28)
    spindle(h.at(-0.20, 0, 0), h.at(0.17, 0.004, 0.01), 0.0245, wood * 1.75)
    splinter(k, h.at(0.165, 0.004, 0.01), h.x, 0.0235, torn, 11, 0.05)
    pot = g.on(0.10, seat + 0.014, -0.11)
    thrown(k, pot, [(0.030, 0), (0.040, 0.02), (0.042, 0.045), (0.036, 0.06), (0.040, 0.066), (0.034, 0.064), (0.034, 0.045), (0, 0.043)], vec(0.36, 0.20, 0.09), 18, 0.3)
    tube(k, k.clowood, [pot.at(0.01, 0.045, 0), pot.at(-0.055, 0.15, 0.02)], [0.004, 0.005], ASH, n=6)
    for j in range(3):
        rr_ = 0.042 - 0.006 * (j % 2)
        c = g.on(-0.12, seat + 0.018 + 0.008 * j, -0.09)
        tube(k, k.rope_batch, [c.at(rr_ * cos(a), 0.002 * sin(2 * a), rr_ * 0.8 * sin(a)) for a in np.linspace(0, 2 * pi, 15)], 0.0045, HEMP * 1.5, n=5, cap=False)
    k.solid(f, (-0.25, 0.25), (-0.28, 0.24), (0, 1.0))


def rush_seat(k, f, w, d, turns=13):
    """Rushes twisted and wound in from the four rails until they meet, and gone in one place."""
    m, r = k.clostr, k.r
    tone = vec(0.47, 0.345, 0.165)
    for j in range(turns):
        s, t = 1 - j / turns, 1 - (j + 1) / turns
        for c, e in (((-1, -1), (1, -1)), ((1, -1), (1, 1)), ((1, 1), (-1, 1)), ((-1, 1), (-1, -1))):
            n = 4
            k.tint(m, tone * (0.8 + 0.35 * s), 0.16)
            for i in range(n):
                a, b = ((np.array(c) * (1 - u) + np.array(e) * u) for u in (i / n, (i + 1) / n))
                hole = lambda q: float(np.hypot(q[0] * w - 0.06, q[1] * d - 0.05) < 0.055)
                mid = (a + b) / 2 * (s + t) / 2
                if hole(mid):
                    continue
                dip_ = lambda q: 0.020 - 0.030 * (1 - max(abs(q[0]), abs(q[1]))) ** 0.8 - 0.012 * np.exp(-((q[0] * w - 0.06) ** 2 + (q[1] * d - 0.05) ** 2) / 0.006)
                half = (s + t) / 2
                rows = [[f.at(q[0] * e_ * w, dip_(q * e_) + lift, q[1] * e_ * d) for q in (a, b)] for e_, lift in ((s, -0.003), (half, 0.004), (t, -0.003))]
                u0, u1 = i / n * 2 * w * s, (i + 1) / n * 2 * w * s
                surface(k, m, rows, [[(u0, 0.02 * v), (u1, 0.02 * v)] for v in range(3)], side=f.y)
    # Under it, where it is gone: the dark, and ends of rushes.
    stalks(k, lambda q: f.at(0.06 + q.normal(0, 0.05), 0.0, 0.05 + q.normal(0, 0.045)), lambda q: vec(q.normal(), -0.3, q.normal()), 22, (0.04, 0.09), (0.003, 0.005), tone)


def pails(r):
    k, f, rr = r.k, r.w["west"].f, r.k.r
    pail(k, f.on(1.80, 0.0, 0.21), 0.145, 0.25, tone=vec(0.40, 0.305, 0.20), bail=80)
    pail(k, f.on(1.80, 0.066, 0.212, turn=35, pitch=2, roll=-3), 0.140, 0.25, tone=vec(0.34, 0.25, 0.16), ears=False)
    g, rad, high = f.on(2.16, 0.0, 0.19, turn=70), 0.155, 0.27
    pail(k, g, rad, high, tone=vec(0.42, 0.33, 0.225), bail=68)
    # This one has been kicked over.
    pail(k, f.on(2.52, 0.141, 0.035, turn=-9, pitch=85.5), 0.16, 0.31, tone=vec(0.27, 0.195, 0.13), ears=False, hoops=(0.13, 0.45, 0.86), n=21)


def heap(k, f, rad, tone, size=0.72, n=61, seed=5, loose=0.60, off=(-0.05, 0.05), turn=33):
    """A sheet that somebody has dropped on what is in a basket already, with its middle near the frame, at the height of the brim: it lies
    in the folds that it fell in, and where it has gone over the brim it hangs."""
    r = np.random.default_rng(seed)
    t = np.linspace(-size / 2, size / 2, n)
    z, x = np.meshgrid(t, t, indexing="ij")
    # There is more cloth than room for it, and it has to go somewhere.
    flat = np.stack([x, 0 * x, z], 2).reshape(-1, 3)
    up = 0.085 * noise(flat * 7.5, seed) + 0.050 * noise(flat * 14, seed + 1)
    x1, z1 = (x * cos(radians(turn)) + z * sin(radians(turn))) * loose + off[0], (z * cos(radians(turn)) - x * sin(radians(turn))) * loose + off[1]
    p = np.stack([x1, 0.13 + up.reshape(n, n) + r.normal(0, 0.002, (n, n)), z1], 2)

    def under(x, z):
        far = np.hypot(x, z) / rad
        return 0.060 * np.clip(1 - far**2, 0, 1) + 0.030 * noise(np.stack([x * 9, z * 9, 0 * x], 1), seed + 2) * np.clip(1 - far, 0, 1)

    def push(q):
        far = np.maximum(np.hypot(q[:, 0], q[:, 2]), 1e-6)
        on = (far < rad + 0.026) & ((far < rad - 0.035) | (q[:, 1] > -0.02))
        q[on, 1] = np.maximum(q[on, 1], np.maximum(under(q[on, 0], q[on, 2]), 0.035 * (far[on] > rad - 0.035)))
        out = (q[:, 1] < 0.020) & ~on & (far < rad + 0.036)
        q[out] = q[out] * np.stack([(rad + 0.036) / far[out], 1 + 0 * far[out], (rad + 0.036) / far[out]], 1)
        return q

    # It is caught where it lies on what is under it, here and there.
    held = np.zeros((n, n), bool)
    inside = np.argwhere(np.hypot(p[:, :, 0], p[:, :, 2]) < rad * 0.78)
    for i, j in inside[r.permutation(len(inside))[:14]]:
        held[i, j] = True
        p[i, j, 1] = under(p[i, j, 0:1], p[i, j, 2:3])[0] + 0.004
    q = cloth(p, (size / (n - 1),) * 2, held, push, steps=240, rounds=12, bend=0.14, grip=0.9)
    SEWN["heap"] = np.array([[f.at(*e) for e in row] for row in q]), f.y
    q, n = spread(q, 2), (n + 1) // 2
    m = k.clocrum
    k.tint(m, tone, 0.02)
    m.shift = np.zeros(2)
    surface(k, m, [[f.at(*e) for e in row] for row in q], [[piece_of("heap", a, b) for a in np.linspace(0, 1, n)] for b in np.linspace(0, 1, n)], side=f.y)
    surface(k, m, [[f.at(*(e - vec(0, 0.002, 0))) for e in row] for row in q], [[piece_of("heap", a, b) for a in np.linspace(0, 1, n)] for b in np.linspace(0, 1, n)], side=-f.y)


def basket(r):
    """What is to be mended and ironed, as it was pressed down in the wicker under the pillows."""
    k, rr = r.k, r.k.r
    f = place(10.66, 0.0, 17.78, 8)
    m, rad, high, n = k.wicker, 0.255, 0.36, 30
    k.tint(m, vec(2.1, 1.75, 1.30), 0.05)
    k.lathe(m, f, [(rad * 0.80, 0.0), (rad * 0.88, high * 0.3), (rad * 0.97, high * 0.7), (rad, high)], n)
    k.lathe(m, f, [(rad * 0.97, high), (rad * 0.90, high * 0.7), (rad * 0.8, high * 0.3)], n)
    # The brim is plaited: two that wind round each other.
    for phase in (0, pi):
        tube(k, of(k.clowood, GREY), [f.at((rad + 0.010 * cos(13 * a + phase)) * cos(a), high + 0.010 * sin(13 * a + phase), (rad + 0.010 * cos(13 * a + phase)) * sin(a)) for a in np.linspace(0, 2 * pi, 79)], 0.0085, vec(0.24, 0.145, 0.065), n=5, cap=False)
    k.drum(f, rad * 0.95, (0, high))
    # What lies under it, and is as good as hidden.
    k.tint(k.clocrum, ECRU * 0.8, 0.02)
    k.clocrum.shift = np.zeros(2)
    k.clocrum.face([f.at(rad * 0.93 * cos(a), high - 0.03, rad * 0.93 * sin(a)) for a in round_about(18)], f.y, [piece_of("plain", 0.5 + 0.4 * cos(a), 0.5 + 0.4 * sin(a)) for a in round_about(18)])
    heap(k, f.on(0, high, 0), rad, SHEET)


def towel(r):
    """Of the one who does the lamps: over a cord between two pegs, pushed together by whoever wanted the other peg, with the grease of a winter
    on it."""
    k, f = r.k, r.w["east"].f.on(1.295, 1.632, 0.084)
    m, tone, wide, front, back = k.clolin, ECRU * 0.98, 0.36, 0.57, 0.13
    k.tint(m, tone, 0.01)
    rows, across = 34, 28
    hung = drape.over(14, wide, front, back, askew=0.10, sag=0.022, gather=0.66, rows=rows, across=across, bend=0.03, thick=0.008, wall=-0.074)
    down = np.linspace(-back, front, rows)
    # What hangs behind stays behind, and no fold lies so far over the next that one would look at the back of it.
    hung[..., 0] = np.maximum.accumulate(hung[..., 0] + np.linspace(0, 0.004, across)[None], axis=1)
    for i in np.flatnonzero(down < 0):
        hung[i, :, 2] = np.minimum(hung[i, :, 2], hung[np.argmin(np.abs(down + down[i])), :, 2] - 0.007)
    # The red thread that is woven into it, near the one hem and near the other.
    vs = np.unique(np.concatenate([np.linspace(-back, -0.02, 4), np.linspace(0, front, 11), *([e - 0.002, e, e + 0.010, e + 0.012] for e in (0.455, 0.477))]))
    p, uv, tones = [], [], []
    for v in vs:
        i = min(rows - 2, int(np.searchsorted(down, v, "right") - 1))
        t = (v - down[i]) / (down[i + 1] - down[i])
        row, tone_ = hung[i] * (1 - t) + hung[i + 1] * t, []
        for u in np.linspace(-1, 1, across):
            grease = float(np.exp(-((v - 0.24) / 0.17) ** 2 - ((u + 0.05) / 0.60) ** 2)) * (0.8 + 0.7 * float(noise([(u * 5, v * 11, 0.4)], 72)[0]))
            c = vec(1, 1, 1) * (1 - max(0.0, grease) * vec(0.26, 0.33, 0.42)) * (0.84 if abs(u) == 1 or v in (-back, front) else 1)
            red = any(e <= v <= e + 0.010 for e in (0.455, 0.477))
            tone_.append(c * (vec(0.30, 0.15, 0.085) / tone if red else 1))
        p.append([f.at(*q) for q in row]), uv.append([(wide / 2 * u, -v) for u in np.linspace(-1, 1, across)]), tones.append(tone_)
    surface(k, m, p, uv, side=f.z, tones=tones)
    surface(k, m, [[q - f.z * 0.0025 for q in row] for row in p], uv, side=-f.z, tones=tones)
    tube(k, k.rope_batch, [f.at(x, 0.004 - 0.022 * (1 - (x / 0.115) ** 2), 0.0) for x in np.linspace(-0.115, 0.115, 9)], 0.0035, HEMP, n=4, cap=False)


def tick(r):
    """A bed-sack of tow, half filled, with the straw still hanging out of its mouth."""
    k, rr = r.k, r.k.r
    f = place(9.47, 0.0, 20.60, 25)
    m, n, rows, seed = k.clolin, 40, 15, 77
    k.tint(m, vec(0.50, 0.405, 0.275), 0.01)
    angles = np.linspace(0, 2 * pi, n + 1)
    p, uv, tones = [], [], []
    shape = ((0.0, 0.245), (0.022, 0.268), (0.085, 0.272), (0.20, 0.262), (0.34, 0.240), (0.48, 0.226), (0.61, 0.206), (0.72, 0.185), (0.80, 0.160), (0.86, 0.172), (0.90, 0.190), (0.905, 0.180), (0.885, 0.150), (0.83, 0.112), (0.76, 0.085))
    for i, (y, rad) in enumerate(shape):
        row, flat, tone = [], [], []
        for j, a in enumerate(angles):
            a_ = a % (2 * pi) if j < n else 0.0
            lump = float(noise([(1.6 * cos(a_), 1.6 * sin(a_), y * 4)], seed)[0]) * 0.050 + float(noise([(4.0 * cos(a_), 4.0 * sin(a_), y * 8)], seed + 1)[0]) * 0.030
            # Above the straw the cloth falls in folds of its own, and it has sunk to one side.
            slack = min(1.0, max(0.0, (y - 0.5) / 0.25))
            fold_ = 0.017 * slack * (sin(7 * a_ + 2 * sin(a_)) + 0.5 * sin(12 * a_ + 1))
            q = rad + lump + fold_
            x, z, h = q * cos(a_) + 0.05 * y ** 2, q * sin(a_) * 0.95, y - 0.085 * slack * (1 + sin(a_ + 0.6)) / 2 * 1.6
            c = f.at(x, max(h, 0.004), z)
            o = c - HOUSE.o
            c = c + HOUSE.x * max(0.0, 9.125 - o @ HOUSE.x) - HOUSE.z * max(0.0, o @ HOUSE.z - 20.975)
            row.append(c)
            flat.append((a * 0.24 * 0.62, -y * 0.62))
            tone.append(vec(1, 1, 1) * (1 - np.exp(-y / 0.13) * vec(0.34, 0.42, 0.50)) * (1 - max(0.0, float(noise([(2.2 * cos(a_), 2.2 * sin(a_), y * 3.5)], seed + 4)[0]) - 0.10) * vec(0.42, 0.55, 0.70)))
        p.append(row)
        uv.append(flat)
        tones.append(tone)
    p = np.array(p)
    dj = np.roll(p[:, :-1], -1, 1) - np.roll(p[:, :-1], 1, 1)
    di = np.gradient(p[:, :-1], axis=0)
    ways = np.cross(dj, di)
    if (ways[3] * (p[3, :-1] - p[3, :-1].mean(0))).sum() < 0:
        ways = -ways
    for i in range(len(p) - 1):
        for j in range(n):
            j1 = (j + 1) % n
            cuts = (0, 1)
            for e, (s, t) in enumerate(zip(cuts, cuts[1:])):
                mix = lambda row, u: p[row, j] * (1 - u) + p[row, j1] * u
                nn = lambda row, u: ways[row, j] * (1 - u) + ways[row, j1] * u
                u0, u1 = (uv[i][j][0] * (1 - u) + uv[i][j + 1][0] * u for u in (s, t))
                m.face([mix(i, s), mix(i, t), mix(i + 1, t), mix(i + 1, s)], ways[i, j] + ways[i + 1, j1], [(u0, uv[i][0][1]), (u1, uv[i][0][1]), (u1, uv[i + 1][0][1]), (u0, uv[i + 1][0][1])], [nn(i, s), nn(i, t), nn(i + 1, t), nn(i + 1, s)], [tones[row][j] * (1 - u) + tones[row][j1] * u for row, u in ((i, s), (i, t), (i + 1, t), (i + 1, s))])
    top = f.at(0.03, 0.74, 0)
    k.tint(k.clostr, STRAW * 0.8, 0.05)
    k.clostr.face([top + (HOUSE.x * cos(a) + HOUSE.z * sin(a)) * 0.075 for a in round_about(14)], UP, [(0.15 * cos(a), 0.15 * sin(a)) for a in round_about(14)])
    stalks(k, lambda q: top + vec(q.normal(0, 0.036), 0.03, q.normal(0, 0.036)), lambda q: vec(q.normal(0, 0.26), 1.0, q.normal(0, 0.26)), 120, (0.08, 0.22), (0.003, 0.0055), STRAW, kink=0.5)
    k.drum(f, 0.24, (0, 0.85))


def pegged(r):
    """Over the straw, on a board: cord for the beds, the key that tightens it, and the pan with embers that the red room asks for."""
    k, rr, f = r.k, r.k.r, r.w["end"].f
    y = 1.68
    k.beam(f.at(0.22, y, 0.014), f.at(1.72, y, 0.014), 0.028, 0.095, vec(0.20, 0.120, 0.064), m=of(k.clowood, CLEFT), chip=0.006, cut=0.3)
    for x in (0.34, 0.62, 0.92, 1.24, 1.56):
        tube(k, k.clowood, [f.at(x, y, 0.02), f.at(x, y + 0.012, 0.075), f.at(x, y + 0.030, 0.11)], [0.012, 0.010, 0.012], ASH * 0.75, n=7)
    for x, big, n, tone in ((0.92, 0.15, 5, HEMP * 0.95), (1.24, 0.115, 3, HEMP * 0.80)):
        for j in range(n):
            a_, b_, d, dy = big * rr.uniform(0.62, 0.8), big * rr.uniform(0.95, 1.2), 0.035 + 0.010 * (j % 4) + rr.uniform(0, 0.006), rr.uniform(0, 0.01)
            turn = rr.normal(0, 0.05)
            ring = [f.at(x + a_ * sin(a) * (1 - 0.25 * cos(a)) + turn * b_ * (1 - cos(a)), y + 0.020 - dy - b_ * (1 - cos(a)), d + 0.008 * sin(2 * a + j)) for a in np.linspace(0, 2 * pi, 19)]
            tube(k, k.rope_batch, ring, 0.0088, tone * rr.uniform(1.0, 1.45), n=4, cap=False)
    # The warming pan, with its lid to the room.
    g = f.on(1.56, y + 0.012, 0.045)
    tube(k, k.clowood, [g.at(0.0, 0.03, 0), g.at(0.002, -0.35, 0.004), g.at(0.0, -0.68, 0.004)], [0.012, 0.014, 0.012], OLD_ASH * 1.1, n=8)
    pan = g.on(0.0, -0.83, 0.0, pitch=90)
    first = len(k.clay.p)
    k.tint(k.clay, vec(0.27, 0.145, 0.045), 0.02)
    k.lathe(k.clay, pan, [(0.0, -0.035), (0.11, -0.033), (0.138, -0.010), (0.140, 0.018), (0.145, 0.022), (0.143, 0.028), (0.128, 0.034), (0.110, 0.033), (0.096, 0.0365), (0.080, 0.039), (0.058, 0.041), (0.034, 0.0425), (0.0, 0.043)], 30)
    mirror(k.clay, first)
    k.beam(pan.at(0, 0.024, -0.13), pan.at(0, 0.014, -0.185), 0.030, 0.012, BRASS * 0.7, m=k.clay, chip=0.002)
    k.tint(k.clay, SOOT * 0.7, 0.0)
    for rad, n in ((0.022, 6), (0.050, 10), (0.100, 20)):
        for a in round_about(n, 0.2):
            c = pan.at(rad * cos(a), 0.0443 - 0.004 * (rad / 0.085) ** 2 - (0.0035 if rad > 0.09 else 0), rad * sin(a))
            k.clay.face([c + pan.x * 0.0036 * cos(e) + pan.z * 0.0036 * sin(e) for e in round_about(6)], pan.y, [(0, 0)] * 6)


def herbs(r):
    """Lavender and wormwood against the moth, from a joist."""
    k, rr = r.k, r.k.r
    for u, v, long, tone, head, n in ((10.66, 18.44, 0.34, vec(0.34, 0.34, 0.18), vec(0.260, 0.215, 0.270), 27), (10.84, 18.50, 0.40, vec(0.36, 0.33, 0.19), vec(0.40, 0.40, 0.26), 22), (10.42, 18.47, 0.29, vec(0.30, 0.27, 0.15), vec(0.270, 0.220, 0.260), 20)):
        top = HOUSE.at(u, r.high - 0.18, v)
        k.beam(top + UP * 0.01, top - UP * 0.03, 0.005, 0.005, IRON_, m=k.clay, chip=0)
        tie = top - UP * 0.10
        tube(k, k.rope_batch, [top - UP * 0.02, (top + tie) / 2 + vec(0.004, 0, 0), tie], 0.0022, HEMP * 0.8, n=4)
        for j in range(n):
            a, e = rr.uniform(0, 2 * pi), rr.random() ** 0.6
            out = vec(cos(a), 0, sin(a))
            start = tie + UP * rr.uniform(0.02, 0.07) + out * 0.014 * e
            knot = tie + out * 0.010 * e
            tip = tie - UP * long * rr.uniform(0.72, 1.0) + out * 0.075 * e * rr.uniform(0.7, 1.15)
            mid = knot * 0.5 + tip * 0.5 + out * 0.010 + vec(rr.normal(0, 0.007), 0, rr.normal(0, 0.007))
            for t in rr.uniform(0.12, 0.72, 3):
                # A narrow leaf or two, curled as they dried.
                q, way = knot * (1 - t) + tip * t, unit(vec(rr.normal(), rr.uniform(-1.6, 0.1), rr.normal()))
                side = unit(np.cross(way, vec(rr.normal(), rr.normal(), 0.3))) * rr.uniform(0.0018, 0.0034)
                reach = rr.uniform(0.016, 0.036)
                k.tint(k.wax, tone * rr.uniform(0.7, 1.5), 0.08)
                k.wax.face([q, q + way * reach * 0.5 + side, q + way * reach - UP * 0.005, q + way * reach * 0.5 - side], np.cross(way, side), [(0, 0)] * 4)
            tube(k, k.wax, [start, knot, mid, tip], 0.0011, tone * rr.uniform(0.6, 1.3), n=3, cap=False)
            d = unit(tip - mid)
            if u < 10.8:
                # Lavender flowers in rings round the stem, with a little of it bare between them.
                tube(k, k.wax, [tip - d * q for q in (0.046, 0.039, 0.033, 0.027, 0.020, 0.012, -0.006)], [0.0010, 0.0038 * rr.uniform(0.7, 1.2), 0.0017, 0.0046 * rr.uniform(0.8, 1.2), 0.0030, 0.0042, 0.0008], head * rr.uniform(0.6, 1.4), n=3, cap=False)
                continue
            for t in (0.0, 0.010, 0.019, 0.030, 0.042, 0.055):
                # And wormwood in tufts that have shrunk together.
                way = unit(d * 1.1 + vec(rr.normal(), rr.normal(), rr.normal()) * 0.55)
                side = unit(np.cross(way, vec(rr.normal(), 0.2, rr.normal()))) * rr.uniform(0.0025, 0.0045)
                q = tip - d * t
                k.tint(k.wax, head * rr.uniform(0.55, 1.35), 0.08)
                k.wax.face([q, q + way * 0.010 + side, q + way * rr.uniform(0.018, 0.028), q + way * 0.010 - side], np.cross(way, side), [(0, 0)] * 4)
        for dy in (-0.004, 0.003):
            tube(k, k.rope_batch, [tie + UP * dy + vec(cos(a), 0.15 * sin(a), sin(a)) * 0.014 for a in np.linspace(0, 2 * pi, 9)], 0.0028, HEMP * 0.8, n=4, cap=False)


def over_the_candles(r):
    """On the top board of the west wall: what nobody has asked for since last winter."""
    k, rr, f = r.k, r.k.r, r.w["west"].f
    y = 1.893
    # A chest of boards for the wedding linen, which nobody has lifted down since the last one. Its lid has warped.
    c = f.on(2.71, y, 0.165, turn=-3)
    box(k, c, 0.60, 0.235, 0.165, vec(0.235, 0.150, 0.083), 0.018)
    was = len(k.clowood.p)
    k.beam(c.at(-0.315, 0.186, 0.004), c.at(0.315, 0.181, -0.004), 0.262, 0.018, vec(0.255, 0.165, 0.092), m=of(k.clowood, ELM), chip=0.004, cut=0.15)
    for x in (-0.21, 0.21):
        k.beam(c.at(x, 0.201, -0.118), c.at(x, 0.199, 0.122), 0.040, 0.014, vec(0.20, 0.125, 0.068), m=k.clowood, chip=0.003)
    finer(k, k.clowood, was, 1.7)
    tube(k, k.rope_batch, [c.at(0.02 + 0.004 * sin(3 * e), *q) for e, q in enumerate(((0.0, 0.121), (0.10, 0.122), (0.178, 0.134), (0.199, 0.128), (0.198, 0.0), (0.197, -0.13)))], 0.0045, HEMP * 0.9, n=5, cap=False)
    # Platters for a wedding, flat and broad in the brim, and each warped in its own way.
    for j in range(6):
        rad = rr.uniform(0.118, 0.148)
        turned(k, f.on(1.80 + rr.uniform(-0.014, 0.014), y + 0.0165 * j, 0.165 + rr.uniform(-0.012, 0.010), turn=rr.uniform(0, 90), roll=rr.uniform(-1.0, 1.0)), [(rad * 0.56, 0), (rad * 0.76, 0.007), (rad * 0.99, 0.0160), (rad, 0.0195), (rad * 0.975, 0.0215), (rad * 0.74, 0.0140), (0, 0.009)], ASH * rr.uniform(0.55, 1.5) * vec(1, rr.uniform(0.95, 1.03), rr.uniform(0.85, 1.05)), 20)
    # A lantern without its horn, which waits for a pane.
    g = f.on(2.06, y, 0.17, turn=15)
    tin = vec(0.075, 0.060, 0.045)
    k.tint(k.clay, tin, 0.02)
    k.lathe(k.clay, g, [(0.085, 0.0), (0.088, 0.02), (0.078, 0.024), (0.0, 0.022)], 14)
    k.lathe(k.clay, g, [(0.082, 0.19), (0.094, 0.19), (0.094, 0.198), (0.030, 0.255), (0.012, 0.262), (0, 0.265)], 14)
    for a in round_about(4, 0.5):
        k.pole(g.at(0.077 * cos(a), 0.02, 0.077 * sin(a)), g.at(0.077 * cos(a), 0.194, 0.077 * sin(a)), 0.004, tin, k.clay, 4, 1.0, ends=False)
    tube(k, k.clay, [g.at(0.024 * sin(a), 0.280 - 0.024 * cos(a), 0.01 * sin(a)) for a in np.linspace(0, 2 * pi, 11)], 0.003, IRON_, n=4, cap=False)
    k.candle(g.on(0.006, 0.022, 0), 0.012, 0.035, n=7)


def stool(r):
    """To reach the top board from, and to sit on with the mending."""
    k = r.k
    f = place(9.68, 0.0, 18.08, 20)
    high, rad = 0.40, 0.155
    of(k.clowood, ELM)
    turned(k, f, [(0.0, high - 0.035), (rad * 0.93, high - 0.035), (rad, high - 0.022), (rad, high - 0.008), (rad * 0.97, high - 0.002)], vec(0.27, 0.205, 0.135), 30)
    was = len(k.clowood.p)
    k.clowood.face([f.at(rad * 0.97 * cos(a), high - 0.002, rad * 0.97 * sin(a)) for a in round_about(30)], f.y, [(rad * 0.97 * cos(a), rad * 0.97 * sin(a)) for a in round_about(30)])
    finer(k, k.clowood, was, 1.4)
    for a in (0.5, 0.5 + 2 * pi / 3, 0.5 + 4 * pi / 3):
        tube(k, of(k.clowood, ASHEN), [f.at(rad * 1.16 * cos(a), 0.0, rad * 1.16 * sin(a)), f.at(rad * 0.85 * cos(a), high * 0.5, rad * 0.85 * sin(a)), f.at(rad * 0.55 * cos(a), high - 0.03, rad * 0.55 * sin(a))], [0.014, 0.018, 0.015], ASH * 0.62, n=8)
        # The peg of the leg comes through the seat.
        k.tint(k.clowood, ASH * 0.45, 0.05)
        k.clowood.face([f.at(rad * 0.50 * cos(a) + 0.014 * cos(e), high - 0.002, rad * 0.50 * sin(a) + 0.014 * sin(e)) for e in round_about(8)], f.y, [(0.01 * cos(e), 0.01 * sin(e)) for e in round_about(8)])
    k.drum(f, rad, (0, high))
    # A candle end in a saucer.
    g = f.on(0.062, high - 0.004, 0.060)
    thrown(k, g, [(0.030, 0), (0.046, 0.010), (0.050, 0.016), (0.045, 0.016), (0.030, 0.007), (0, 0.006)], vec(0.46, 0.38, 0.25), 18, 0.3)
    k.candle(g.on(0, 0.006, 0), 0.0125, 0.032, n=10)
    k.tint(k.wax, TALLOW_ * 0.95, 0.03)
    k.lathe(k.wax, g, [(0.026, 0.0085), (0.018, 0.012), (0.0, 0.013)], 12)


def small_things(r):
    """What one finds who looks along the floor."""
    k, rr = r.k, r.k.r
    yoke(k, r.w["west"].f.on(0.76, 1.60, 0.0, roll=2))
    # Dust and threads in the corners that no broom comes to.
    for u, v, du, dv, n in ((9.16, 19.66, 0.05, 0.16, 14), (10.98, 18.50, 0.03, 0.4, 10), (9.3, 19.55, 0.2, 0.05, 7)):
        for _ in range(n):
            p = HOUSE.at(u + rr.uniform(-du, du), 0.003, v + rr.uniform(-dv, dv))
            a = rr.uniform(0, 2 * pi)
            line = [p + vec(cos(a), 0, sin(a)) * t * 0.05 + vec(rr.normal(0, 0.008), rr.uniform(0, 0.006), rr.normal(0, 0.008)) for t in (0, 0.5, 1)]
            tube(k, k.clay, line, 0.0011, vec(0.17, 0.145, 0.115) * rr.uniform(0.7, 1.3), n=3, cap=False)
    webs(r)


def webs(r):
    """The spiders have had the corners since the house was built."""
    k, rr = r.k, r.k.r
    for u, v, su, sv, size in ((9.14, 20.96, 1, -1, 0.34), (11.01, 17.90, -1, 1, 0.22)):
        c = HOUSE.at(u, r.high - 0.03, v)
        ends = []
        for j in range(7):
            t = rr.uniform(0, 1)
            a = c + HOUSE.x * su * size * rr.uniform(0.3, 1) * (t < 0.6) - UP * size * rr.uniform(0.1, 1.1) * (t > 0.3)
            b = c + HOUSE.z * sv * size * rr.uniform(0.3, 1) * (t > 0.4) - UP * size * rr.uniform(0.1, 1.1) * (t < 0.7)
            line = [a + (b - a) * e - UP * 0.03 * size / 0.3 * 4 * e * (1 - e) for e in np.linspace(0, 1, 4)]
            tube(k, k.clay, line, 0.0006, vec(0.30, 0.27, 0.22), n=3, cap=False)
            ends.append(line)
        for _ in range(8):
            a, b = ends[int(rr.integers(7))][int(rr.integers(1, 4))], ends[int(rr.integers(7))][int(rr.integers(1, 4))]
            b = b + HOUSE.x * 0.01
            tube(k, k.clay, [a, (a + b) / 2 - UP * 0.008, b], 0.0005, vec(0.28, 0.25, 0.20), n=3, cap=False)


# Where something stands, so that it gets a shadow at its foot: the place, how far about it, how small the triangles are there, and of what it is.
TOUCHES = []


def make(r):
    k = r.k
    for u, v, far in ((9.31, 19.20, 0.17), (9.29, 18.84, 0.18), (9.20, 18.48, 0.20), (9.68, 18.08, 0.20), (10.66, 17.78, 0.28), (9.47, 20.60, 0.30), (9.50, 19.93, 0.26)):
        TOUCHES.append((HOUSE.at(u, 0, v), far, 0.06, "oak"))
    k.batches["clowood"] = Grain(1.0, k)
    floor(r)
    r.joists()
    for side in r.w:
        r.hem(side)
    walls(r)
    r.doorways()
    k.beam(HOUSE.at(LAMP[0], r.high - 0.18, LAMP[2]), HOUSE.at(LAMP[0], r.high - 0.255, LAMP[2]), 0.007, 0.007, IRON_, m=k.clay, chip=0)
    tube(k, k.clay, [HOUSE.at(LAMP[0], r.high - 0.25 - 0.016 + 0.016 * cos(a), LAMP[2] + 0.016 * sin(a)) for a in np.linspace(0, 1.5 * pi, 8)], 0.0035, IRON_, n=5)
    lantern(r, place(LAMP[0], r.high - 0.275, LAMP[2], -54), STRONG)
    linen_shelves(r)
    candle_wall(r)
    brooms(r)
    pails(r)
    basket(r)
    towel(r)
    straw(r)
    chair(r)
    tick(r)
    pegged(r)
    herbs(r)
    over_the_candles(r)
    stool(r)
    drops(r)
    small_things(r)
    r.spot("stand", 10.30, 19.10, 180)
    # The timbers and the lime of the house, by this lantern and so near, have pictures of their own.
    at = HOUSE.at(LAMP[0], LAMP[1], LAMP[2])
    soot(k, at, 0.38, 0.85, ("oak", "plaster"))
    instead(k, "earthen", "clopot", vec(1, 1, 1))
    instead(k, "plaster", "clolim", vec(0.390, 0.330, 0.244))


# The light lies in the corners, and everything here is close to the eye.
FINE = dict(oak=0.24, clowood=0.50, clolim=0.15)
# Where the eye is, where it looks, and the angle from top to bottom: U, height over the floor, V.
VIEWS = dict(
    enter=((10.85, 1.62, 19.85), (9.75, 1.10, 18.2), 70),
    linen=((10.15, 1.60, 19.25), (10.05, 1.10, 17.4), 66),
    candles=((10.55, 1.55, 18.95), (9.10, 1.10, 18.65), 66),
    brooms=((9.85, 1.58, 19.30), (11.05, 0.85, 18.55), 66),
    straw=((10.15, 1.62, 18.85), (10.15, 0.45, 20.8), 66),
    chair=((10.60, 1.55, 19.30), (9.45, 0.45, 20.10), 60),
    pots=((10.20, 1.35, 18.85), (9.25, 0.66, 18.55), 52),
    near=((10.10, 1.50, 18.55), (9.95, 1.30, 17.60), 55),
)
# What the white walls and the linen throw back on all the rest.
FILL = (((10.25, 1.10, 18.75), 13_000), ((10.25, 1.00, 20.10), 12_000), ((10.10, 0.45, 18.75), 40_000))
TONE = dict(always=2.6, glare=4.0, about=0.5)
