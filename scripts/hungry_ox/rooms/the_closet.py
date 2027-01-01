"""The cupboard of the Hungry Ox, where old Nan keeps what the beds upstairs need, and lets nobody else put anything back.

Shelves for the linen go across the end to the north, each pile tied with a tape in the colour of the door that it belongs to. Along the
west wall hang the candles, over the pots for the night and the pails. The brooms stand by the door, the straw for the beds lies behind
it, and in between is a chair with three legs. It has no window: a horn lantern hangs from a joist for as long as anybody is up.
"""
from math import atan2, ceil, cos, degrees, hypot, pi, sin

import numpy as np

import pictures
from loft import clogs
from shell import *  # noqa: F403

for name, metres in (("clolin", 0.36), ("clostr", 0.45), ("cloash", 0.45), ("clooak", 0.62), ("clolim", 1.15)):
    pictures.add(name, metres)

# Where the lantern hangs, and where the one who has come in has the eyes: a glaze shines by these two.
LAMP = (9.64, 1.80, 19.20)
EYE = HOUSE.at(10.45, 1.60, 19.35)
SHEET, FINE_LINEN, ECRU, TOW = vec(0.71, 0.67, 0.58), vec(0.78, 0.755, 0.69), vec(0.60, 0.53, 0.41), vec(0.40, 0.325, 0.215)
WOOL, MADDER, WOAD, WELD, MOSS = vec(0.33, 0.27, 0.20), vec(0.25, 0.085, 0.055), vec(0.065, 0.115, 0.20), vec(0.50, 0.33, 0.07), vec(0.13, 0.17, 0.075)
LILAC, ORANGE, UMBER = vec(0.27, 0.15, 0.36), vec(0.58, 0.20, 0.035), vec(0.17, 0.085, 0.045)
ASH, OLD_ASH = vec(0.36, 0.235, 0.13), vec(0.20, 0.125, 0.07)
STRAW, IRON_, BRASS = vec(0.40, 0.27, 0.095), vec(0.030, 0.026, 0.024), vec(0.40, 0.24, 0.065)
TALLOW_, BEES = vec(0.62, 0.53, 0.35), vec(0.50, 0.335, 0.115)
CHALK = vec(0.62, 0.60, 0.55)


# ------------------------------------------------------------------------------------------------- the tools of this room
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


def plank(k, a, b, wide, thick, base, m=None, sag=0.0, up=UP, worn=0.5, parts=None, seed=None):
    """A board that has hung for eighty years: it sags, its front edge is round where hands have gone, and it is not quite even.
    `a` and `b` are the middle of its top. Its front is to the right of whoever looks from a to b with `up` over the head."""
    m = m or k.oak
    a, b = np.asarray(a, float), np.asarray(b, float)
    way, long = unit(b - a), float(np.linalg.norm(b - a))
    front, over = unit(np.cross(way, up)), up
    k.tint(m, base, 0.10)
    seed = int(k.r.integers(1 << 30)) if seed is None else seed
    n = parts or max(1, ceil(long / 0.22))
    w = wide / 2
    c = min(0.009, thick / 3)
    ring = [(-w, 0), (w - c * 1.3, 0), (w - c * 0.3, -c * 0.6), (w, -thick * 0.5), (w - c * 0.4, -thick + c * 0.5), (w - c, -thick), (-w, -thick)]
    run = np.concatenate([[0], np.cumsum([hypot(q[0] - p[0], q[1] - p[1]) for p, q in zip(ring, ring[1:])])])
    rows = []
    for j in range(n + 1):
        t = j / n
        at = a + way * long * t - over * sag * 4 * t * (1 - t)
        bite = worn * 0.006 * float(noise([(t * long * 3.1, 0.4, 0.2)], seed)[0])
        rows.append([at + front * (x + (bite if x > 0 else 0)) + over * (y + 0.0015 * float(noise([(t * long * 2, x * 5, y * 9)], seed + 1)[0])) for x, y in ring])
    uv = [[(run[e], -long * j / n) for e in range(len(ring))] for j in range(n + 1)]
    ways = [over, over, unit(over + front), front, unit(front - over), -over, -over]
    for j in range(n):
        for e in range(len(ring) - 1):
            out = ways[e] + ways[e + 1]
            m.face([rows[j][e], rows[j][e + 1], rows[j + 1][e + 1], rows[j + 1][e]], out, [uv[j][e], uv[j][e + 1], uv[j + 1][e + 1], uv[j + 1][e]], [ways[e], ways[e + 1], ways[e + 1], ways[e]])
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


def fold(k, f, wide, deep, high, tone, plies=2, top=True, bands=(), patch=None, m=None, soft=1.0, front=6, base=0.0, seed=None, tie=None):
    """A piece of linen folded and laid down, its middle at the foot of the frame and its folds towards Z. `plies` is how many round folds
    one sees on its front, and no two are as thick. `bands` are stripes woven into it, as (from, to, colour) along X from the middle. `base`
    is how high it lies in its pile, and `seed` is that of the pile: what is soft sinks at the edges, and the next one sinks with it.
    `tie` is where along X the twine goes that is drawn tight round the pile."""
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
    share = r.dirichlet([5.0] * plies)
    lie = np.concatenate([[0], np.cumsum(share)]) * high
    bite = lambda x: 0 * x if tie is None else np.exp(-((x - tie) / 0.016) ** 2)

    def sink(x, z, h):
        """How much lower it lies than a pile of boards would."""
        y = (base + h) / 0.30
        edge = np.clip(np.abs(x) / hw, 0, 1) ** 4 * 0.019 + np.clip(z / hd, 0, 1) ** 3 * 0.015
        # The corner has less in it than the middle, so it hangs.
        edge = edge + np.clip(np.abs(x) / hw, 0, 1) ** 3 * np.clip(z / hd, 0, 1) ** 3 * 0.010
        return soft * (min(y, 1.2) * (0.014 * noise(np.stack([x * 5, z * 5, 0 * x + base * 2], 1), seed) - edge) + 0.0035 * noise(np.stack([x * 11, z * 11, 0 * x + (base + h) * 60], 1), seed + 9) - min(y, 1.0) * 0.009 * bite(x))

    rows, lift, last_of = [], [], set()
    for j in range(plies):
        t, last = lie[j + 1] - lie[j], j == plies - 1
        at = np.stack([way[:, 0] * 5 + 7.3 * j, way[:, 1] * 5, 0 * way[:, 0] + 3.1 * j], 1)
        out = soft * (0.0085 * noise(at, own) + 0.0035 * noise(at * 3.1, own + 1)) - 0.008 * r.random() * soft - 0.010 * bite(way[:, 0]) * (way[:, 3] > 0.5)
        # A thin fold has as round an edge from fewer faces.
        round_ = ((0.0, 1.0, -0.85), (0.25, 0.15, -0.4), (0.75, 0.15, 0.4), (1.0, 1.0, 0.85)) if t < 0.021 else ((0.0, 1.0, -0.85), (0.14, 0.36, -0.55), (0.48, 0.0, 0.0), (0.82, 0.32, 0.5), (1.0, 1.0, 0.85))
        last_of.add(len(rows) + len(round_) - 1)
        for y, inset, up in round_:
            # Within a piece the cloth goes on from one fold to the next, and between two pieces one can put a finger in.
            much = min(t * 0.5, 0.011) * (1.0 if (j == 0 and y == 0) or (last and y == 1) else 0.38)
            h = lie[j] + y * t
            away = out - inset * much
            x, z = way[:, 0] + way[:, 2] * away, way[:, 1] + way[:, 3] * away
            rows.append(np.stack([x, h + sink(way[:, 0], way[:, 1], h), z], 1))
            lift.append(up)
    world = np.array([[f.at(*q) for q in row] for row in rows])
    along = np.gradient(world, axis=1)
    for i in range(len(rows) - 1):
        if i in last_of:
            continue
        for s in range(len(way) - 1):
            mid = (way[s][0] + way[s + 1][0]) / 2
            m.brush = brush
            if way[s][3] == 1 and way[s + 1][3] == 1:
                for a, b, colour in bands:
                    if a < mid < b:
                        m.brush = np.asarray(colour, float)
            c4 = ((0, s), (0, s + 1), (1, s + 1), (1, s))
            n = []
            for o, e in c4:
                level = unit(np.cross(f.y, along[i + o][e]))
                level = level if level @ f.way(way[e][2], 0, way[e][3]) > 0 else -level
                n.append(level + f.y * lift[i + o])
            m.face([world[i + o][e] for o, e in c4], sum(n), [(run[e], -rows[i + o][0][1]) for o, e in c4], n)
    m.brush = brush
    if top:
        last = rows[-1]
        back = np.array([(x, 0, -hd) for x in np.linspace(hw, -hw, 5)[1:-1]])
        back[:, 1] = high + sink(back[:, 0], back[:, 2], high)
        loop = np.concatenate([last, back])
        rings = [loop]
        for share in (0.93, 0.72, 0.42, 0.14) if top is True else (0.93, 0.80):
            x, z = loop[:, 0] * share, loop[:, 2] * (1 - (1 - share) * min(1.0, wide / deep))
            puff = 0.005 * soft * (1 - share ** 3)
            rings.append(np.stack([x, high + sink(x, z, high) + puff, z], 1))
        grid = [[f.at(*q) for q in [*ring, ring[0]]] for ring in rings]
        uv = [[(q[0] + 0.21, -q[2]) for q in [*ring, ring[0]]] for ring in rings]
        surface(k, m, grid, uv, wrap=True, side=1)
        if top is True:
            m.face(grid[-1][:-1], f.y, uv[-1][:-1])
    if patch is not None:
        # Sewn on with big stitches, over the place that one's heels go through.
        x0, x1, z0, tone_ = patch
        lie_ = lambda x, z: f.at(x, high + float(sink(np.array([x]), np.array([z]), high)[0]) + 0.0085, z)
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
    """Twine in a knot, with an end or two that were never cut, and a `rag` in it in the colour of the door that the linen belongs to."""
    r, m = k.r, k.rope_batch
    for j in range(3):
        a = r.uniform(0, pi)
        tube(k, m, [f.at(0.0045 * cos(a + e), 0.0045 * sin(a + e) + 0.002 * (j - 1), 0.002 + 0.0035 * j * 0.5) for e in np.linspace(0, 2 * pi, 7)], 0.0021, tone, n=4, cap=False)
    for j, s in enumerate((-1, 1, 1)[: loops * 1 + 1] if loops else ()):
        size = r.uniform(0.020, 0.032)
        tip = vec(s * size, -size * r.uniform(0.1, 0.9), 0.010)
        side = vec(-tip[1], tip[0], 0) / size * 0.0075
        tube(k, m, [f.at(*q) for q in (vec(0, 0, 0.004), tip * 0.5 + side, tip * 0.92 + side * 0.7, tip * 1.02, tip * 0.85 - side * 0.8, tip * 0.45 - side * 0.6, vec(0, 0, 0.004))], 0.0018, tone, n=4, cap=False)
    for s in (-1, 1):
        long, drift = r.uniform(0.025, 0.060), r.uniform(0.1, 0.9)
        tube(k, m, [f.at(s * long * drift * t + 0.004 * sin(6 * t + s), -long * t ** 1.4, 0.004 + 0.007 * sin(3 * t)) for t in np.linspace(0, 1, 6)], [0.0019] * 5 + [0.0030], tone, n=4)
    if rag is not None:
        for s in (-1, 1):
            long, bend = r.uniform(0.05, 0.085), r.uniform(0.3, 1.1)
            line = [f.at(s * (0.004 + long * bend * t * 0.6), -long * t ** 1.2 + 0.006 * (1 - t), 0.006 + 0.008 * sin(2.6 * t) + 0.003 * sin(7 * t + s)) for t in np.linspace(0, 1, 6)]
            twist = [unit(f.way(1, 0.35 * s, 0.35 * sin(4 * t + s))) for t in np.linspace(0, 1, 6)]
            strip(k, k.clay, line, twist, [0.007, 0.014, 0.019, 0.021, 0.020, 0.018], rag * r.uniform(0.9, 1.15), toward=f.z)


def pile(k, f, wide, deep, pieces, tie=None, lean=0.0, rag=None, loops=1):
    """Linen on linen. `pieces` are dicts for `fold`, from the bottom. `tie` is the colour of the twine round them, and `rag` that of what is
    knotted into it. Gives how high they are."""
    r, y, x, edge = k.r, 0.0, 0.0, []
    seed = int(r.integers(1 << 30))
    at = r.uniform(-0.07, 0.07) if tie is not None else None
    for j, piece in enumerate(pieces):
        piece = dict(piece)
        w, d = piece.pop("wide", wide) * r.uniform(0.88, 1.03), piece.pop("deep", deep) * r.uniform(0.94, 1.01)
        x += r.normal(0, 0.005) + lean * 0.012
        out = (deep - d) / 2 + r.uniform(-0.020, 0.008)
        turn = r.normal(0, 1.9)
        g = f.on(x, y, out, turn=turn)
        last = j == len(pieces) - 1
        h = fold(k, g, w, d, piece.pop("high"), piece.pop("tone"), top=last or "rim", base=y, seed=seed, tie=None if at is None else at - x, **piece)
        edge.append((y, y + h, out + d / 2 + sin(radians(-turn)) * (at - x if at is not None else 0) * 1.0))
        y += h * 0.93
    if tie is not None:
        drop = min(y / 0.30, 1.0) * 0.022
        line = [f.at(at, -0.004, edge[0][2] - 0.02), f.at(at, 0.004, edge[0][2] - 0.008)]
        for a, b, z in edge:
            line += [f.at(at + r.uniform(-0.002, 0.002), (a + b) / 2 - drop * 0.6 * (a / max(y, 0.01)), z - 0.0045)]
        line += [f.at(at, y - drop + 0.004, edge[-1][2] - 0.010), f.at(at, y - drop * 0.8 + 0.006, edge[-1][2] - 0.05), f.at(at, y - drop * 0.25 + 0.006, edge[-1][2] - 0.13), f.at(at, y - drop * 0.1 + 0.006, -deep * 0.1)]
        tube(k, k.rope_batch, line, 0.0024, tie, n=5, cap=False)
        bow(k, f.on(at, y * r.uniform(0.45, 0.85), edge[-1][2] - 0.002, roll=r.uniform(-25, 25)), tie, rag, loops)
    return y


def roll(k, f, long, rad, tone, stripes=(), turns=3.5, ties=(), m=None, n=16, flat=0.86):
    """A blanket rolled up. Its axis is Z of the frame, its foot at Y = 0, and one sees the end at Z = long / 2. `stripes` are (from, to, colour) along it."""
    m = m or k.clolin
    r = k.r
    seed = int(r.integers(1 << 30))
    k.tint(m, tone, 0.04)
    brush = m.brush
    start = r.uniform(0, 2 * pi)
    zs = sorted({*np.linspace(-long / 2, long / 2, 7), *(z for a, b, _ in stripes for z in (a, b)), *(t + e for t in ties for e in (-0.03, 0.0, 0.03))})
    lap = rad / turns * 0.55

    def rim(a, z):
        """How far out the cloth is. It lies over its own end, and it has sunk on to what it lies on."""
        pinch = 1 - sum(0.16 * np.exp(-((z - t) / 0.022) ** 2) for t in ties)
        wave = 0.045 * float(noise([(2.2 * cos(a), 2.2 * sin(a), z * 7)], seed)[0]) + 0.05 * float(noise([(0.9 * cos(a), 0.9 * sin(a), 0.4)], seed + 1)[0])
        return rad * pinch * (1 + wave) + lap * (max(0.0, 1 - ((a - start) % (2 * pi)) / 1.1) - 0.35)

    at = lambda a, q, z: f.at(q * cos(a), max(0.0, rad * flat * 0.93 + q * sin(a) * flat), z)
    angles = np.linspace(0, 2 * pi, n + 1)[:-1] + start
    angles = np.append(angles, angles[0] + 2 * pi)
    ring = lambda z: [*(rim(a + 1e-6, z) for a in angles[:-1]), rim(angles[0] + 1e-6, z)]
    rows = [[at(a, q, z) for a, q in zip(angles, ring(z))] for z in zs]
    # The step where the cloth ends lies between the last place and the first.
    uv = [[(a * rad, -z) for a in angles] for z in zs]
    for j in range(len(zs) - 1):
        m.brush = brush
        for a, b, colour in stripes:
            if a <= (zs[j] + zs[j + 1]) / 2 <= b:
                m.brush = np.asarray(colour, float)
        surface(k, m, rows[j:j + 2], uv[j:j + 2], wrap=True)
    # The end: one long edge that winds inwards, each turn a soft ridge.
    m.brush = brush * 0.98
    for a, b, colour in stripes:
        if b >= long / 2 - 0.005:
            m.brush = np.asarray(colour, float)
    edge = ring(long / 2)
    share = lambda a: max(0.0, 1 - a / (2 * pi * turns))
    count = int(turns * n)
    wob = lambda j: 1 + 0.05 * float(noise([(j * 0.7, 0.3, 0.1)], seed + 5)[0])
    for j in range(count):
        a, b = (2 * pi * e / n for e in (j, j + 1))
        first = j < n
        for (s, hs), (t, ht) in (((0.0, 0.0 if first else -0.009), (0.22, 0.004)), ((0.22, 0.004), (0.74, 0.003)), ((0.74, 0.003), (1.0, -0.009))):
            q = []
            for e, c, h in ((a, s, hs), (b, s, hs), (b, t, ht), (a, t, ht)):
                i = round(e / (2 * pi) * n)
                inner = share(e + 2 * pi * c) * (wob(i + c * n) if e + 2 * pi * c > 2 * pi else 1.0) if not (first and c == 0) else 1.0
                q.append((e, edge[i % n] * inner, h))
            slope = 0.7 if ht > hs + 0.004 else -0.7 if hs > ht + 0.004 else 0.0
            pts = [at(e + start, c, long / 2 + h) for e, c, h in q]
            shade = [vec(1, 1, 1) * (0.55 if h < -0.005 else 1.0) for _, _, h in q]
            m.face(pts, f.z, [(c * cos(e), -c * sin(e)) for e, c, _ in q], [f.z + slope * (f.x * cos(e + start) + f.y * sin(e + start)) for e, _, _ in q], shade)
    for t in ties:
        band = [at(a, rim(a, t) + 0.004, t + 0.004 * sin(3 * a)) for a in np.linspace(0, 2 * pi, 17)]
        tube(k, k.rope_batch, band, 0.0050, HEMP * 0.9, n=5, cap=False)
        tube(k, k.rope_batch, [at(pi * 0.42, rad * 0.9 + 0.006, t), at(pi * 0.36, rad * 0.95 + 0.014, t + 0.02), at(pi * 0.30, rad + 0.010, t + 0.05), at(pi * 0.22, rad + 0.006, t + 0.065)], 0.0042, HEMP * 0.95, n=4)


def pillow(k, f, wide, deep, much, tone, floor=None, lid=9.0, stripes=None, seed=None, at=(0, 0, 0)):
    """A sack of feathers, filled by `stuffed`. Gives how high it lies, for the next one that is laid on it."""
    m = k.clolin
    top, low = stuffed(wide, deep, much, floor or (lambda x, z: 0 * x), lid, seed=int(k.r.integers(1 << 30)) if seed is None else seed, at=at)
    k.tint(m, tone, 0.03)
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
                    m.face([mix(p, *q) for q in c4], sum(ways), [((j + q[1]) * wide / (b - 1) + off, q[0] * deep / (a - 1)) for q in c4], ways)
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


def sheet(k, p, rest, tone, m=None, thick=0.0024, tones=None):
    """Cloth as `cloth` left it, with both its sides."""
    m = m or k.clolin
    k.tint(m, tone, 0.04)
    a, b = p.shape[:2]
    uv = [[(j * rest[1], i * rest[0]) for j in range(b)] for i in range(a)]
    di, dj = np.gradient(p, axis=0), np.gradient(p, axis=1)
    n = np.cross(dj, di)
    # Where it is folded double the two sides must not change places.
    for _ in range(4):
        n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
        wide = np.pad(n, ((1, 1), (1, 1), (0, 0)), "edge")
        n = n + wide[2:, 1:-1] + wide[:-2, 1:-1] + wide[1:-1, 2:] + wide[1:-1, :-2]
    n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
    surface(k, m, p + n * thick / 2, uv, side=1, tones=tones, split=True)
    surface(k, m, p - n * thick / 2, uv, side=-1, tones=tones, split=True)
    # The edges, which have a hem.
    for line, other in ((p[0], n[0]), (p[-1], n[-1]), (p[:, 0], n[:, 0]), (p[:, -1], n[:, -1])):
        for j in range(len(line) - 1):
            q = [line[j] + other[j] * thick / 2, line[j + 1] + other[j + 1] * thick / 2, line[j + 1] - other[j + 1] * thick / 2, line[j] - other[j] * thick / 2]
            m.face(q, np.cross(q[1] - q[0], q[3] - q[0]), [(0, 0), (0.03, 0), (0.03, 0.004), (0, 0.004)])


def thrown(k, f, rings, tone, n=20, gloss=0.35, m=None, uv=1.0, power=26, bare=None, oval=0.0):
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
    tones, clay = None, vec(0.36, 0.20, 0.105) / tone
    if bare is not None:
        peak = int(np.argmax([y for _, y in rings]))
        line = [bare * (1 + 0.9 * float(noise([(2.4 * cos(a), 2.4 * sin(a), 0.2)], seed)[0]) - 1.1 * max(0.0, float(noise([(6 * cos(a), 6 * sin(a), 0.7)], seed + 1)[0])) ** 2) for a in angles]
        tones = [[(clay if i <= peak and y < line[j] else vec(1, 1, 1)) * (1 + 0.10 * float(noise([(2 * cos(a), 2 * sin(a), y * 9)], seed + 2)[0])) for j, a in enumerate(angles)] for i, (_, y) in enumerate(rings)]
    surface(k, m, [[f.at(q * wide(a) * cos(a), y, q * wide(a) * sin(a)) for a in angles] for q, y in rings], [[(a * most * uv, -run[i]) for a in angles] for i in range(len(rings))], wrap=True, side=-1, tones=tones)  # Out on the way up, and in on the way down.
    if gloss:
        sheen(m, first, gloss, power)


def within(p):
    """A place, or the nearest to it that is in the room."""
    o = p - HOUSE.o
    return HOUSE.at(min(11.035, max(9.115, o @ HOUSE.x)), max(0.002, p[1]), min(20.985, max(17.415, o @ HOUSE.z)))


def turned(k, f, rings, tone, n=18, m=None):
    """Something from the lathe of a turner: the marks of the iron go round it."""
    m = m or k.cloash
    k.tint(m, tone, 0.06)
    run = np.concatenate([[0], np.cumsum([hypot(b[0] - a[0], b[1] - a[1]) for a, b in zip(rings, rings[1:])])])
    angles = np.linspace(0, 2 * pi, n + 1)
    for (a, s), (b, t) in zip(zip(rings, run), zip(rings[1:], run[1:])):
        rise, out = b[0] - a[0], b[1] - a[1]
        for e, g in zip(angles, angles[1:]):
            ways = [f.way(cos(q) * out, -rise, sin(q) * out) for q in (e, g, g, e)]
            at = [f.at(q * cos(w), y, q * sin(w)) for (q, y), w in ((a, e), (a, g), (b, g), (b, e))]
            m.face(at, sum(ways), [(s, 0.11 * e), (s, 0.11 * g), (t, 0.11 * g), (t, 0.11 * e)], ways)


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


def sheaf(k, f, long, rad, tone=STRAW, tie=-0.12, loose=110, rims=(60, 190), flat=0.9, n=15, fan=(1.20, 1.42), middle=False, ragged=(0.05, 0.13)):
    """Rye straw in a bundle along X of the frame, drawn tight by a twist of its own and open at both ends: `fan` is how much wider it is
    there than in the middle. No two stalks end at the same place. Its foot is at Y = 0, or its `middle` is at the frame."""
    m, r = k.clostr, k.r
    seed = int(r.integers(1 << 30))
    k.tint(m, tone, 0.05)
    lo, hi = -long / 2 + ragged[0], long / 2 - ragged[1]
    xs = sorted({*np.linspace(lo, hi, 9), *(tie + e for e in (-0.07, -0.025, 0.025, 0.07))})

    def wide(x):
        s = (x - tie) / (long / 2 - tie) if x > tie else (x - tie) / (-long / 2 - tie)
        much = fan[1] if x > tie else fan[0]
        return rad * (0.62 + 0.38 * (1 - np.exp(-abs(x - tie) / 0.085)) + (much - 1) * max(0.0, s) ** 1.5)

    def spot(x, a, e=1.0):
        q = wide(x) * e * (1 + 0.17 * float(noise([(1.9 * cos(a), 1.9 * sin(a), x * 2.0)], seed)[0]) + 0.10 * float(noise([(6 * cos(a), 6 * sin(a), x * 1.2)], seed + 1)[0]))
        return f.at(x, (0 if middle else rad * flat * 0.96) + q * sin(a) * flat, q * cos(a))

    angles = np.linspace(0, 2 * pi, n + 1)
    surface(k, m, [[within(spot(x, a)) for a in angles] for x in xs], [[(x, a * rad) for a in angles] for x in xs], wrap=True)
    shade = lambda: tone * r.uniform(0.50, 1.55) * vec(1, r.uniform(0.93, 1.05), r.uniform(0.70, 1.2))
    for s, x, count in ((-1, lo, rims[0]), (1, hi, rims[1])):
        old, m.brush = m.brush, m.brush * 0.22
        # Within, the stalks end a little further up than without, and none as high as the next.
        m.brush = old * 0.8
        peak = {0.0: 1.0, 0.04: 0.90, 0.085: 0.66, 0.11: 0.30, 0.115: 0.0} if s > 0 else {0.0: 1.0, 0.02: 0.6, 0.025: 0.0}
        surface(k, m, [[within(spot(x + s * (up + 0.030 * float(noise([(5 * cos(a), 5 * sin(a), up * 30)], seed + 4)[0]) * (0 < up < 0.11)), a, e)) for a in angles] for up, e in peak.items()], [[(x + s * up * 2, a * rad) for a in angles] for up in peak], wrap=True)
        m.brush = old
        for _ in range(count):
            a, e = r.uniform(0, 2 * pi), 1.03 if r.random() < 0.55 else r.uniform(0.15, 1.0)
            p = spot(x - s * r.uniform(0.02, 0.34) ** 1.0 * (e > 1), a, e)
            reach = (ragged[0] if s < 0 else ragged[1]) * r.uniform(0.25, 1.25) + 0.02 * r.random()
            end = x + s * reach + (0.10 * (1 - e) if e < 1 and s > 0 else 0)
            tip = spot(end, a + r.normal(0, 0.10), e * (1.0 + 0.9 * max(0.0, reach) * r.uniform(0.3, 1.9)))
            mid = (p + tip) / 2 + (tip - spot(end, a, 0)) * 0.02 * r.uniform(-1, 1)
            if r.random() < 0.10:
                # Broken, and it hangs.
                tip = mid + (tip - mid) * 0.5 - UP * r.uniform(0.02, 0.07) * (abs(f.x @ UP) > 0.5)
            side = f.way(0, cos(a) * flat, -sin(a))
            side = unit(side + r.normal(size=3) * 0.5)
            ribbon(k, within(p), within(mid), within(tip), r.uniform(0.0036, 0.0078), side, shade(), unit(f.way(0, sin(a) * flat, cos(a)) + f.x * s * 0.3))
    for lo_, hi_, count, wild in ((-0.44, 0.32, loose, 0.06), (-0.05, 0.40, loose // 2, 0.16)):
        # Those that lie on it, and those that stand out from it over the tie.
        stalks(k, lambda r: spot(r.uniform(long * lo_, long * hi_), r.uniform(0, 2 * pi), 1.025), lambda r: f.x + r.normal(size=3) * wild, count, (0.12, 0.42), (0.003, 0.0058), tone, axis=(spot(0.0, 0.0, 0.0), f.x))
    for e in (-0.013, 0.013):
        tube(k, k.clostr, [spot(tie + e + 0.006 * sin(4 * a), a, 1.04) for a in np.linspace(0, 2 * pi, 15)], 0.0105, tone * 1.05, n=5, grain=False, cap=False)
    tube(k, k.clostr, [spot(tie, 1.2, 1.05), spot(tie + 0.03, 1.0, 1.24), spot(tie + 0.07, 0.8, 1.20), spot(tie + 0.11, 0.7, 1.25)], [0.013, 0.011, 0.010, 0.006], tone * 1.1, n=5)
    for _ in range(9):
        ribbon(k, spot(tie + 0.10, 0.72, 1.2), spot(tie + 0.13, 0.7 + r.normal(0, 0.1), 1.25), within(spot(tie + r.uniform(0.15, 0.2), 0.7 + r.normal(0, 0.25), r.uniform(1.2, 1.45))), 0.004, f.z, shade(), f.y)


def pail(k, f, rad, high, tone=ASH, hoops=(0.16, 0.74), bail=None, n=16, full=None, ears=True, hoop=OLD_ASH):
    """A pail of staves. `bail` is the angle that its handle has fallen to, from upright, in degrees."""
    m, r = k.cloash, k.r
    low = 0.84
    wide = lambda t: rad * (low + (1 - low) * t)
    thick = 0.014
    for j in range(n):
        a, b = 2 * pi * j / n, 2 * pi * (j + 1) / n
        top = high + r.uniform(-0.0008, 0.0008) + (0.055 if ears and j in (0, n // 2) else 0)
        k.tint(m, tone, 0.10)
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
    k.tint(m, tone * 0.7, 0.05)
    m.face([f.at((wide(0.1) - thick) * cos(a), 0.025, (wide(0.1) - thick) * sin(a)) for a in round_about(n)], f.y, [(0.1 * cos(a), 0.1 * sin(a)) for a in round_about(n)])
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
        tube(k, k.cloash, arc, [0.006, 0.0075, *[0.0085] * 11, 0.0075, 0.006], hoop * 1.15, n=7)
        for e, s in ((p, -1), (q, 1)):
            k.pole(e - axis * 0.004 * -s, e + axis * 0.02 * s, 0.013, HEMP * 0.5, k.rope_batch, 6, 0.8)


def radians(a):
    return a * pi / 180


def chamber_pot(k, f, rad, tone, handle=0.0, chip=False, n=19):
    """A pot for the night: a round belly, a broad flat rim to sit on, and one handle."""
    s = rad / 0.115
    high = 0.155 * s
    outer = [(0.060, 0.0), (0.066, 0.006), (0.088, 0.030), (0.104, 0.062), (0.106, 0.090), (0.098, 0.118), (0.092, 0.132), (0.100, 0.142), (0.122, 0.148), (0.1235, 0.154), (0.119, 0.157), (0.093, 0.150), (0.086, 0.135), (0.094, 0.090), (0.080, 0.035), (0.0, 0.020)]
    thrown(k, f, [(a * s, b * s) for a, b in outer], tone, n, 0.45, bare=0.030 * s, oval=k.r.uniform(0.008, 0.028))
    g = f.on(turn=-handle)
    arc = [(0.096, 0.126), (0.128, 0.128), (0.152, 0.112), (0.156, 0.088), (0.140, 0.062), (0.106, 0.050)]
    first = len(k.earthen.p)
    p = np.array([g.at(x * s, y * s, 0) for x, y in arc])
    k.tint(k.earthen, tone * 0.95, 0.03)
    way = np.gradient(p, axis=0)
    rows = []
    for j in range(len(p)):
        out = unit(np.cross(way[j], g.z))
        w, t = (0.014 + 0.006 * (abs(j - 2.5) / 2.5)) * s, 0.0055 * s
        rows.append([p[j] + g.z * w * cos(a) + out * t * sin(a) for a in np.linspace(0, 2 * pi, 9)])
    surface(k, k.earthen, rows, [[(0.02 * j, 0.01 * e) for e in range(9)] for j in range(len(p))], wrap=True)
    sheen(k.earthen, first, 0.4)
    return high


def crock(k, f, rad, high, tone, cover=None, gloss=0.35, string=HEMP):
    """A tall pot, with a cloth tied over its mouth if it has a `cover`."""
    thrown(k, f, [(rad * 0.70, 0), (rad * 0.76, 0.006), (rad * 0.94, high * 0.30), (rad, high * 0.56), (rad * 0.90, high * 0.80), (rad * 0.74, high * 0.90), (rad * 0.80, high * 0.97), (rad * 0.80, high), (rad * 0.68, high * 0.995), (rad * 0.64, high * 0.88), (rad * 0.80, high * 0.6), (0, high * 0.5)], tone, 20, gloss, bare=high * 0.13, oval=0.012)
    if cover is None:
        return
    m, seed, n = k.clolin, int(k.r.integers(1 << 30)), 28
    k.tint(m, cover, 0.04)
    angles = np.linspace(0, 2 * pi, n + 1)
    lobe = lambda a: sin(a * 9 + 1.3 * sin(a * 2 + seed % 7)) + 0.4 * sin(a * 5 + seed % 5)
    rows, uv = [], []
    for q, y, wavy in ((0.0, 1.012, 0), (0.45, 1.010, 0), (0.78, 1.008, 0.2), (0.845, 0.985, 0.5), (0.80, 0.925, 0.7), (0.99, 0.87, 2.6), (1.10, 0.79, 4.4), (1.12, 0.72, 5.0)):
        rows.append([f.at((rad * q + 0.004 * wavy * lobe(a) * (q > 0)) * cos(a), high * y - 0.010 * wavy / 5 * sin(a * 4 + seed % 3), (rad * q + 0.004 * wavy * lobe(a) * (q > 0)) * sin(a)) for a in angles])
        uv.append([(rad * (q + 1 - y) * 1.1 * cos(a), rad * (q + 1 - y) * 1.1 * sin(a)) for a in angles])
    surface(k, m, rows, uv, wrap=True)
    for y in (0.915, 0.94):
        tube(k, k.rope_batch, [f.at((rad * 0.80 + 0.007) * cos(a), high * y + 0.002 * sin(a + y * 90), (rad * 0.80 + 0.007) * sin(a)) for a in np.linspace(0, 2 * pi, 17)], 0.0032, string, n=4, cap=False)
    tube(k, k.rope_batch, [f.at(rad * 0.82 * cos(a) + 0.01 * t, high * 0.92 - 0.045 * t, rad * 0.82 * sin(a) + 0.012) for t, a in ((0, 1.3), (0.5, 1.25), (1, 1.15))], 0.0028, string, n=4)


def dip(k, a, b, rad, tone, n=6, hung=False):
    """A tallow candle that lies or hangs: `a` is where its wick is and `b` its other end, where the last drop has set. It was dipped some
    thirty times, and so it is thickest low down and nowhere quite round."""
    m, r = k.wax, k.r
    a, b = np.asarray(a, float), np.asarray(b, float)
    long, way = np.linalg.norm(b - a), unit(b - a)
    first = len(m.p)
    x = unit(np.cross(way, UP if abs(way[1]) < 0.9 else vec(1, 0, 0)))
    z = np.cross(way, x)
    k.tint(m, tone, 0.06)
    bend = (x * r.uniform(-1, 1) + z * r.uniform(-1, 1)) * (0.0034 if hung else 0.0025)
    rings = ((0.0, 0.20), (0.016, 0.52), (0.06, 0.74), (0.40, 0.87), (0.78, 1.0), (0.955, 1.0), (0.988, 0.74), (1.002, 0.30), (1.004, 0.0)) if hung else ((0.0, 0.25), (0.035, 0.66), (0.5, 0.88), (0.96, 1.0), (1.0, 0.72), (1.006, 0.0))
    rows = []
    turn = r.uniform(0, 2 * pi)
    for t, q in rings:
        lump = r.uniform(0.94, 1.06) if hung and 0.1 < t < 0.9 else 1.0
        oval = 1 + 0.05 * r.uniform(-1, 1)
        rows.append([a + way * long * t + bend * sin(pi * t) + (x * cos(e) * oval + z * sin(e)) * rad * q * lump for e in np.linspace(0, 2 * pi, n + 1) + turn])
    surface(k, m, rows, [[(0, 0)] * (n + 1)] * len(rings), wrap=True)
    sheen(m, first, 0.16, 16)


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


def walls(r, wash=vec(0.66, 0.615, 0.52), timber=TIMBER * 1.1):
    """Lime on daub, as a hand and a wooden float have left it. It has blown and fallen here and there, it is brown where people take hold
    of it, and the damp of the floor has gone up into its foot."""
    k, rr = r.k, r.k.r
    m = k.clolim
    fine = (1.575, 3.125, 1.065, 1.880)  # Behind the candles, where each of them throws a shadow.
    for number, (side, w) in enumerate(r.w.items()):
        f, long, top, gaps = w.f, w.long, r.high + LAP, [g for g in w.gaps]
        edges_x, edges_y = [0, long, *(x for g in gaps for x in g[:2])], [0, top, *(y for g in gaps for y in g[2:4])]

        def high(x, y, seed=41 + number):
            x, y = np.broadcast_arrays(np.asarray(x, float), np.asarray(y, float))
            q = np.stack([x.ravel(), y.ravel(), 0 * x.ravel()], 1)
            out = 0.0105 * noise(q * 2.3, seed) + 0.0042 * noise(q * 6.5, seed + 7)
            near = np.minimum.reduce([np.abs(q[:, 0] - e) for e in edges_x] + [np.abs(q[:, 1] - e) for e in (0, top)])
            return (out * np.clip(near / 0.08, 0, 1)).reshape(x.shape)

        def tone(x, y, seed=91 + number):
            q = np.stack([x.ravel(), y.ravel(), 0 * x.ravel()], 1)
            t = 1 + 0.10 * noise(q * 1.4, seed) + 0.05 * noise(q * 4.0, seed + 3)
            damp = np.exp(-np.maximum(0, q[:, 1] - 0.10 - 0.10 * noise(q * 2.0, seed + 5)) / 0.16)
            smoke = np.exp(-(top - q[:, 1]) / 0.22)
            hand = np.zeros(len(q))
            for g in gaps:
                away = np.minimum(np.abs(q[:, 0] - g[0]), np.abs(q[:, 0] - g[1]))
                hand = np.maximum(hand, np.exp(-((q[:, 1] - 1.15) / 0.32) ** 2 - (away / 0.28) ** 2))
            c = t[:, None] * (1 - damp[:, None] * vec(0.34, 0.42, 0.52)) * (1 - smoke[:, None] * vec(0.20, 0.25, 0.31)) * (1 - hand[:, None] * vec(0.22, 0.30, 0.40))
            return c.reshape(*x.shape, 3)

        def net(x0, x1, y0, y1, step, skip=(), up=None):
            cuts = lambda a, b, edges, much=None: np.array(sorted({a, b, *(e for e in edges if a < e < b), *np.linspace(a, b, max(2, round((b - a) / (much or step)) + 1))}))
            xs, ys = cuts(x0, x1, [*edges_x, *(s[0] for s in skip), *(s[1] for s in skip)]), cuts(y0, y1, [*edges_y, *(s[2] for s in skip), *(s[3] for s in skip)], up)
            x, y = np.meshgrid(xs, ys)
            h, c, e = high(x, y), tone(x, y), 0.02
            nx, ny = (high(x + e, y) - high(x - e, y)) / (2 * e) * 1.5, (high(x, y + e) - high(x, y - e)) / (2 * e) * 1.5
            for i in range(len(ys) - 1):
                for j in range(len(xs) - 1):
                    mx, my = (xs[j] + xs[j + 1]) / 2, (ys[i] + ys[i + 1]) / 2
                    if any(g[0] < mx < g[1] and g[2] < my < g[3] for g in [*gaps, *skip]):
                        continue
                    c4 = ((i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j))
                    m.face([f.at(x[q], y[q], h[q]) for q in c4], f.z, [(x[q], -y[q]) for q in c4], [f.way(-nx[q], -ny[q], 1) for q in c4], [c[q] for q in c4])

        k.tint(m, wash, 0.03)
        net(0, long, 0, top, 0.135, [fine] if side == "west" else [])
        if side == "west":
            net(*fine, 0.0165, up=0.046)
        r.skirting(side, base=timber * 0.85)
        # Nobody is to see out where a shelf lies against what is not quite flat.
        k.tint(k.clay, wash * 0.4, 0.0)
        for a, b in r.clear(side, 0.0, top):
            k.clay.face([f.at(x, y, -0.02) for x, y in ((a, 0), (b, 0), (b, top), (a, top))], f.z, [(0, 0)] * 4)
        k.batten(f, (0, r.high - 0.24), (long, r.high - 0.24), 0.15, timber * 0.8, thick=0.07, cut=1.4)
        if side != "front":  # There the shelves go from wall to wall.
            r.posts(side, 2.2, timber)
        # Where it has blown and come down, and where it has only parted.
        for x, y, rad in dict(west=((0.52, 0.34, 0.15), (1.18, 1.62, 0.075)), east=((1.63, 0.78, 0.085),), end=((1.36, 1.22, 0.12), (0.10, 2.02, 0.09))).get(side, ()):
            flake(k, f, x, y, rad, high, wash * tone(np.array([[x]]), np.array([[y]]))[0, 0])
        for x, y, a, n in dict(west=((0.20, 1.95, -50, 20), (1.47, 1.30, 200, 16), (1.20, 1.69, 60, 9), (2.05, 1.84, -70, 14), (0.60, 0.48, 75, 18), (2.9, 1.2, 130, 8)), east=((0.22, 1.72, -60, 15), (1.95, 2.10, 215, 18), (1.66, 0.86, 80, 13), (3.0, 1.9, -50, 16)), end=((0.20, 1.50, -35, 16), (1.72, 1.55, 210, 14), (1.30, 1.34, 100, 10)), front=((1.3, 1.1, 40, 8),)).get(side, ()):
            crack(k, f, x, y, radians(a), n, high)


def flake(k, f, x, y, rad, high, wash, n=26):
    """A place where the lime is gone. Its edge stands off a little from the daub, which is clay with chopped straw in it."""
    m, r = k.clolim, k.r
    seed = int(r.integers(1 << 30))
    angles = np.linspace(0, 2 * pi, n + 1)
    far = [rad * (1 + 0.42 * float(noise([(1.3 * cos(a), 1.3 * sin(a), 0.3)], seed)[0]) + 0.30 * float(noise([(4 * cos(a), 4 * sin(a), 0.3)], seed + 1)[0])) for a in angles]
    far[-1] = far[0]

    def ring(e, up, rough=0.0):
        out = []
        for a, q in zip(angles, far):
            px, py = x + q * e * cos(a) * 1.15, y + q * e * sin(a)
            out.append(f.at(px, py, float(high(px, py)) + up + rough * float(noise([(px * 40, py * 40, 0.5)], seed + 2)[0])))
        out[-1] = out[0]
        return out

    flat = lambda e: [(q * e * cos(a), q * e * sin(a)) for a, q in zip(angles, far)]
    k.tint(m, wash, 0.0)
    surface(k, m, [ring(1.28, 0.0006), ring(1.10, 0.0058), ring(1.0, 0.0070)], [flat(1.28), flat(1.10), flat(1.0)], side=f.z)
    k.tint(m, wash * vec(1.05, 1.02, 0.95), 0.0)
    surface(k, m, [ring(1.0, 0.0070), ring(0.97, 0.0012)], [flat(1.0), flat(0.97)], side=f.z)
    k.tint(m, vec(0.315, 0.222, 0.135), 0.04)
    surface(k, m, [ring(0.975, 0.0012), ring(0.72, 0.0026, 0.002), ring(0.40, 0.0030, 0.003), ring(0.0, 0.0026)], [flat(0.975), flat(0.72), flat(0.40), flat(0.0)], side=f.z)
    stalks(k, lambda q: f.at(x + q.normal(0, rad * 0.45), y + q.normal(0, rad * 0.4), float(high(x, y)) + 0.005), lambda q: f.way(q.normal(), q.normal(), 0.05), int(16 * rad / 0.1), (0.02, 0.055), (0.0018, 0.0032), STRAW * 1.3)


def crack(k, f, x, y, a, n, high, wide=0.0021):
    """Where the lime has parted: a thin line that wavers, forks and ends in nothing."""
    r = k.r
    k.tint(k.clay, vec(0.135, 0.098, 0.062), 0.06)
    at = lambda q: f.at(q[0], q[1], float(high(*q)) + 0.0013)
    p, way = np.array([x, y]), a
    for j in range(n):
        way += r.normal(0, 0.42) - 0.25 * (way - a)
        step = r.uniform(0.018, 0.042)
        q = p + np.array([cos(way), sin(way)]) * step
        s, t = (wide * (1 - e / n) ** 0.7 * r.uniform(0.7, 1.15) + 0.0003 for e in (j, j + 1))
        side = np.array([-sin(way), cos(way)])
        k.clay.face([at(p - side * s / 2), at(p + side * s / 2), at(q + side * t / 2), at(q - side * t / 2)], f.z, [(0, 0)] * 4)
        if r.random() < 0.14 and n - j > 5:
            crack(k, f, *p, way + r.choice([-1, 1]) * r.uniform(0.6, 1.2), (n - j) // 2, high, wide * (1 - j / n) * 0.8)
            k.tint(k.clay, vec(0.135, 0.098, 0.062), 0.06)
        p = q


def splinter(k, at, way, rad, tone, n=9, long=0.05):
    """The end of a piece of wood that broke: pale, and in points of all lengths."""
    r, m = k.r, k.cloash
    way = unit(way)
    x = unit(np.cross(way, UP if abs(way[1]) < 0.9 else vec(1, 0, 0)))
    z = np.cross(way, x)
    for j in range(n):
        a, e = 2 * pi * j / n * 1.0 + r.uniform(-0.3, 0.3), 0.25 + 0.55 * (j % 2) + r.uniform(0, 0.15)
        p = at + (x * cos(a) + z * sin(a)) * rad * e
        l = long * r.uniform(0.35, 1.1) * (1.15 - 0.5 * (cos(a) > 0))
        tube(k, m, [p - way * 0.01, p + way * l * 0.45, p + way * l + (x * r.normal() + z * r.normal()) * 0.002], [rad * 0.42, rad * 0.30, rad * 0.04], tone, n=4, cap=False)


def stuffed(wide, deep, much, floor, lid=9.0, a=14, b=19, steps=110, seed=0, bend=0.10, at=(0, 0, 0)):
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
    rest = (deep / (a - 1), wide / (b - 1))
    bonds, seen = {}, set()
    for net in (top, low):
        for di, dj, strong in ((1, 0, 1.0), (0, 1, 1.0), (1, 1, 0.5), (1, -1, 0.5), (2, 0, bend), (0, 2, bend)):
            long = hypot(di * rest[0], dj * rest[1])
            for i in range(a - di):
                for j in range(max(0, -dj), b - max(0, dj)):
                    one, two = net[i, j], net[i + di, j + dj]
                    if (one, two) in seen:
                        continue
                    seen.add((one, two))
                    colour = ((i // di) % 2 if di else (j // dj) % 2, net is top)
                    bonds.setdefault((di, dj, strong, long, colour), []).append((one, two))
    bonds = [(np.array(v)[:, 0], np.array(v)[:, 1], key[2], key[3], key[0] + abs(key[1]) > 1 and key[0] * key[1] == 0) for key, v in bonds.items()]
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
    m = k.cloash
    cuts, u = [u0], u0
    while u1 - u > 0.36:
        u += rr.uniform(0.15, 0.30)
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
        return vec(1, 1, 1) * t * (0.80 + 0.34 * pale) * (1 - away * vec(0.42, 0.45, 0.49))

    for a, b in zip(cuts, cuts[1:]):
        ends = [v0, *([v0 + rr.uniform(0.25, 0.75) * (v1 - v0)] if rr.random() < 0.7 else []), v1]
        for c, d in zip(ends, ends[1:]):
            k.tint(m, vec(0.375, 0.300, 0.220) * (1 if rr.random() > 0.2 else 0.80), 0.10)
            g, h, lift = rr.uniform(0.001, 0.0035), rr.uniform(0.001, 0.003), rr.uniform(-0.0025, 0.0015)
            us = [a + g, a + g + 0.006, *np.linspace(a, b, max(2, round((b - a) / 0.08)) + 1)[1:-1], b - h - 0.006, b - h]
            vs = np.linspace(c + 0.0015, d - 0.0015, max(2, round((d - c) / 0.085)) + 1)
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
    r.under(u0, u1, v0, v1)


def drops(r):
    """Tallow that has fallen, on the board under the candles and on the floor before it."""
    k, rr, f = r.k, r.k.r, r.w["west"].f
    for j in range(26):
        on_board = j < 15
        x = rr.uniform(1.95, 3.02)
        z = rr.uniform(0.255, 0.335) if on_board else 0.36 + abs(rr.normal(0, 0.14))
        y = 1.073 if on_board else 0.001
        size = rr.uniform(0.003, 0.008) * (1 if on_board else 1.3)
        k.tint(k.wax, TALLOW_ * rr.uniform(0.75, 0.95), 0.05)
        a, oval = rr.uniform(0, pi), rr.uniform(0.7, 1.0)
        k.wax.face([f.at(x + size * cos(e + a) * oval, y + 0.0008, z + size * sin(e + a)) for e in round_about(7)], UP, [(0, 0)] * 7)


# ------------------------------------------------------------------------------------------------- what stands in it
def lantern(r, f, strong, size=0.070):
    """A lantern of horn by its ring, which hangs at the top of the frame. Three of its four panes are horn, scraped thin and brown with
    smoke. The fourth is its door, and that has come off: there one sees the candle."""
    k = r.always
    m, s, rr = k.clay, size, k.r
    tin = vec(0.080, 0.064, 0.048)
    tube(k, m, [f.at(0.028 * sin(a), -0.030 + 0.030 * cos(a), 0.004 * sin(a)) for a in np.linspace(0, 2 * pi, 13)], 0.0032, IRON_ * 1.6, n=5, cap=False)
    top, high, n = -0.055, 0.165, 20
    y1, y0 = top - 0.090, top - 0.090 - high
    k.tint(m, tin, 0.02)
    first = len(m.p)
    dent = lambda a, y: 1 + 0.045 * float(noise([(1.5 * cos(a), 1.5 * sin(a), y * 14)], 12)[0]) - 0.07 * float(np.exp(-(((a - 4.4 + pi) % (2 * pi) - pi) / 0.35) ** 2)) * (y > y1 - 0.01)
    rings = [(0.010, top), (0.020, top - 0.008), (0.024, top - 0.030), (s * 0.80, top - 0.062), (s * 1.16, top - 0.082), (s * 1.19, top - 0.090), (s * 1.03, top - 0.093), (0.0, top - 0.088)]
    angles = np.linspace(0, 2 * pi, n + 1)
    surface(k, m, [[f.at(q * dent(a, y) * cos(a), y + 0.003 * sin(2 * a + 1) * (q > s), q * dent(a, y) * sin(a)) for a in angles] for q, y in rings], [[(0, 0)] * (n + 1)] * len(rings), wrap=True)
    sheen(m, first, 0.06, 8)
    for a in np.linspace(0, 2 * pi, 8)[:-1]:
        d = lambda q, y, e: f.at(q * cos(a + e), y, q * sin(a + e))
        k.lit.brush = vec(0.20, 0.14, 0.09)
        k.lit.face([d(0.041, top - 0.0425, -0.09), d(0.041, top - 0.0425, 0.09), d(0.050, top - 0.052, 0.0)], f.way(cos(a), 1.2, sin(a)), [(0, 0)] * 3)
    k.tint(m, tin * 0.9, 0.02)
    k.lathe(m, f, [(0, y0 + 0.002), (s * 1.02, y0 + 0.002), (s * 1.06, y0 + 0.006), (s * 1.09, y0 + 0.004), (s * 1.10, y0 - 0.018), (s * 0.94, y0 - 0.024), (0, y0 - 0.022)], 18)
    posts = [0.62 + pi / 2 * j for j in range(4)]
    for a in posts:
        q = s * 1.03
        k.beam(f.at(q * cos(a), y0, q * sin(a)), f.at(q * dent(a, y1) * cos(a), y1, q * dent(a, y1) * sin(a)), 0.012, 0.005, tin, up=f.way(cos(a), 0, sin(a)), chip=0, m=m, ends=False)
    for y in (y0 + 0.007, y1 - 0.004):
        k.tint(m, tin, 0.02)
        k.lathe(m, f, [(s * 1.02, y - 0.005), (s * 1.04, y), (s * 1.02, y + 0.005)], 18)
    # The candle end on its spike, and the flame.
    low = y0 + 0.004
    stump = 0.042
    k.tint(k.wax, TALLOW_ * 1.1, 0.0)
    k.lathe(k.wax, f.on(0.002, 0, -0.001), [(0.024, low), (0.019, low + 0.004), (0.0135, low + 0.012), (0.0128, low + stump - 0.004), (0.0105, low + stump), (0.0, low + stump - 0.002)], 9)
    tube(k, m, [f.at(0.002, low + stump - 0.002, 0), f.at(0.003, low + stump + 0.010, 0.001)], 0.0013, IRON_, n=4)
    mid = low + stump + 0.020
    shape = ((0.0, 0.0015, 0.35), (0.006, 0.0062, 0.75), (0.014, 0.0078, 1.35), (0.024, 0.0058, 1.3), (0.036, 0.0026, 1.0), (0.046, 0.0, 0.7))
    k.lit.brush = vec(1, 1, 1)
    for (h0, q0, t0), (h1, q1, t1) in zip(shape, shape[1:]):
        for a, b in zip(np.linspace(0, 2 * pi, 8), np.linspace(0, 2 * pi, 8)[1:]):
            at = lambda q, h, e: f.at(0.003 + q * cos(e), low + stump + 0.006 + h, q * sin(e))
            k.lit.face([at(q0, h0, a), at(q0, h0, b), at(q1, h1, b), at(q1, h1, a)], f.way(cos(a), 0, sin(a)), [(0, 0)] * 4, tones=[vec(1, 0.92, 0.72) * t for t in (t0, t0, t1, t1)])
    # The horn. What is beside the flame is bright, and that is a small part of it.
    rows = np.linspace(y0 + 0.004, y1, 10)
    for start in posts[:3]:
        around = np.linspace(start + 0.05, start + pi / 2 - 0.05, 7)
        seam = start + rr.uniform(0.5, 1.1)
        bulge = lambda a, y: s * (0.985 + 0.030 * sin((a - start) * 2) * sin(pi * (y - y0) / high) + 0.012 * float(noise([(3 * cos(a), 3 * sin(a), y * 22)], 9)[0]))
        for i in range(len(rows) - 1):
            for j in range(len(around) - 1):
                q = [(around[j], rows[i]), (around[j + 1], rows[i]), (around[j + 1], rows[i + 1]), (around[j], rows[i + 1])]
                tone = []
                for a, y in q:
                    side = (a - start - pi / 4) / (pi / 4)
                    glow_ = float(np.exp(-((y - mid) / 0.030) ** 2 - (side / 0.62) ** 2))
                    wide = float(np.exp(-((y - mid) / 0.062) ** 2)) * (1 - 0.35 * side ** 2)
                    soot = min(1.0, max(0.0, (y - mid - 0.012) / 0.065))
                    streak = 1 + 0.38 * float(noise([(9 * cos(a), 9 * sin(a), 7 * y)], 5)[0]) + 0.20 * float(noise([(26 * cos(a), 26 * sin(a), 30 * y)], 6)[0])
                    lap = 1 - 0.5 * np.exp(-((a - seam) / 0.07) ** 2)
                    tone.append((vec(0.30, 0.215, 0.105) * wide + vec(0.05, 0.030, 0.012) + vec(0.62, 0.55, 0.40) * glow_) * max(0.3, streak) * lap * (1 - soot * vec(0.50, 0.62, 0.75)))
                k.lit.brush = vec(1, 1, 1)
                k.lit.face([f.at(bulge(a, y) * cos(a), y, bulge(a, y) * sin(a)) for a, y in q], f.way(cos(q[0][0]), 0, sin(q[0][0])), [(0, 0)] * 4, tones=tone)
    k.light(f.at(0.003, mid, 0), 0.022, strong, True)


def linen_shelves(r):
    """From wall to wall across the north end: five boards, three uprights, and two hundredweight of linen."""
    k, f, rr = r.k, r.w["front"].f, r.k.r
    deep, old = 0.46, TIMBER * 1.25
    left, mid, right = 0.035, 1.235, 1.915
    for x in (left, mid, right):
        plank(k, f.at(x - 0.018, 0.0, deep / 2), f.at(x - 0.018, 2.155, deep / 2), deep, 0.036, old * rr.uniform(0.9, 1.05), up=-f.x, worn=0.8)
    shelves = dict(a=(left, mid, 0.385), b=(left, mid, 0.80), c=(left, mid, 1.20), d=(left, mid, 1.575), e=(left, right, 1.935), g=(mid, right, 0.80), h=(mid, right, 1.245))
    for key, (x0, x1, y) in shelves.items():
        # Towards Z is the front, so it goes from the right to the left.
        new = key == "b"  # The one that broke.
        plank(k, f.at(x0, y, deep / 2), f.at(x1, y, deep / 2), deep, 0.030, ASH * 0.85 if new else old * rr.uniform(0.85, 1.2), m=k.cloash if new else None, sag=0.012 if x1 - x0 > 1 else 0.004, worn=1.0)
        for x in (x0 + 0.015, x1 - 0.025):
            k.beam(f.at(x, y - 0.045, 0.06), f.at(x, y - 0.045, deep - 0.03), 0.022, 0.03, old * 0.7, chip=0.003)
    k.solid(f, (0, 1.95), (0, deep), (0, 2.0))
    on = lambda key, x, sag=0.010: f.on(x, shelves[key][2] - sag, 0.005)
    piece = lambda high, tone, **more: dict(high=high, tone=tone, **more)
    some = lambda n, lo, hi, tones, **more: [piece(rr.uniform(lo, hi), tones[int(rr.integers(len(tones)))] * rr.uniform(0.9, 1.08), plies=int(rr.choice([1, 2, 2, 3, 3])), **more) for _ in range(n)]
    z = deep / 2
    # a: what is heavy. Blankets of wool, folded in four.
    pile(k, on("a", 0.27).on(0, 0, z - 0.005), 0.40, 0.42, [piece(0.085, WOOL * 1.1, plies=2, bands=((-0.14, -0.10, MADDER), (-0.085, -0.075, MADDER))), piece(0.075, vec(0.42, 0.36, 0.27), plies=1), piece(0.08, MOSS * 1.1, plies=2), piece(0.07, WOOL * 0.8, plies=1)])
    pile(k, on("a", 0.72).on(0, 0, z - 0.01), 0.42, 0.41, [piece(0.09, MADDER * 0.9, plies=2), piece(0.08, WOOL, plies=1, bands=((0.08, 0.12, BONE * 0.7), (0.135, 0.145, BONE * 0.7))), piece(0.085, WOAD * 1.3, plies=2)], lean=-0.6)
    crock(k, on("a", 1.085).on(0, 0, 0.27), 0.088, 0.25, vec(0.20, 0.13, 0.06), cover=ECRU)
    # b and c: sheets for the beds. A rag in the knot has the colour of the door that they belong to.
    twine = HEMP * 0.95
    for x, rag, n, lean in ((0.225, vec(0.15, 0.20, 0.27), 6, 0.2), (0.625, vec(0.19, 0.24, 0.13), 5, -0.3), (1.01, vec(0.46, 0.34, 0.14), 6, 0.4)):
        pieces = some(n, 0.030, 0.066, (SHEET, ECRU, FINE_LINEN, SHEET * vec(1.0, 0.95, 0.83)))
        if x == 0.625:
            pieces[-1]["patch"] = (-0.02, 0.085, 0.03, ECRU * 0.85)
        pile(k, on("b", x).on(0, 0, z - 0.008), 0.345, 0.40, pieces, tie=twine if rag is not None else None, rag=rag, lean=lean, loops=int(rr.integers(0, 3)))
    for x, rag, n, lean in ((0.225, vec(0.36, 0.15, 0.10), 5, -0.2), (0.60, None, 6, 0.5), (0.985, vec(0.30, 0.21, 0.31), 6, -0.4)):
        pieces = some(n, 0.026, 0.060, (SHEET, FINE_LINEN, FINE_LINEN, ECRU))
        if x == 0.60:
            pieces[2].update(wide=0.28), pieces[4].update(wide=0.30, deep=0.33)
            pieces[-1].update(wide=0.30, patch=(-0.10, -0.015, 0.055, SHEET * 0.72))
        pile(k, on("c", x).on(0, 0, z - 0.012), 0.34, 0.39, pieces, tie=twine * 0.9 if rag is not None else None, rag=rag, lean=lean, loops=int(rr.integers(0, 3)))
    # d: towels with blue woven into them, napkins, and a pile that somebody has taken from in a hurry.
    blue = lambda: [(-0.085, -0.070, WOAD), (-0.060, -0.054, WOAD), (-0.046, -0.022, WOAD), (-0.014, -0.008, WOAD)]
    pile(k, on("d", 0.19).on(0, 0, z), 0.25, 0.37, [piece(rr.uniform(0.024, 0.040), FINE_LINEN * rr.uniform(0.9, 1.02), plies=1 + int(rr.random() < 0.4), bands=blue(), front=9) for _ in range(6)], lean=0.5)
    pile(k, on("d", 0.475).on(0, 0, z + 0.02), 0.22, 0.32, [piece(rr.uniform(0.014, 0.026), FINE_LINEN * rr.uniform(0.84, 1.04), plies=1, front=7) for _ in range(10)], lean=-0.5)
    pile(k, on("d", 0.735).on(0, 0, z + 0.01), 0.22, 0.32, [piece(rr.uniform(0.015, 0.026), SHEET * rr.uniform(0.82, 1.04), plies=1, front=7) for _ in range(5)], lean=1.2)
    for x, y, rad, turn in ((0.920, 0.0, 0.044, 4), (1.012, 0.0, 0.037, -5), (1.108, 0.0, 0.046, 2), (0.968, 0.060, 0.039, -8), (1.066, 0.064, 0.042, 11)):
        roll(k, on("d", x).on(0, y, 0.25 + rr.uniform(-0.03, 0.02), turn=turn), 0.34 * rr.uniform(0.92, 1.04), rad, SHEET * rr.uniform(0.85, 1.12), turns=rr.uniform(2.2, 3.1), n=14, stripes=((0.10, 0.118, WOAD), (0.124, 0.13, WOAD)) if rr.random() < 0.6 else ())
    # e: blankets for the winter, as high as one reaches.
    tones = ((WOOL * 1.15, ((0.10, 0.135, MADDER), (0.145, 0.155, MADDER)), 0.104), (vec(0.44, 0.38, 0.29), ((0.08, 0.10, WOAD), (0.11, 0.15, WOAD)), 0.121), (MADDER * 1.05, (), 0.096), (WELD * 0.62, ((0.11, 0.14, UMBER),), 0.110), (WOOL * 0.75, ((0.12, 0.13, BONE * 0.7), (0.14, 0.15, BONE * 0.7)), 0.112))
    x = 0.11
    for tone, stripes, rad in tones:
        roll(k, on("e", x + rad - 0.03, 0.006).on(0, 0, 0.235 + rr.uniform(-0.03, 0.03), turn=rr.uniform(-6, 6)), 0.44, rad, tone, stripes=stripes, turns=rr.uniform(2.4, 3.6), ties=(0.04,) if rr.random() < 0.6 else (), n=17, flat=rr.uniform(0.78, 0.9))
        x += 2 * rad + 0.010
    pillow(k, f.on(1.60, shelves["e"][2] + 0.0, 0.24), 0.56, 0.38, 0.014, ECRU, at=(0, 0, 9))
    # h: the pillows, which are always too many for it. Those below have all the others on them.
    g, over = f.on(1.575, shelves["h"][2] - 0.004, 0.235), None
    for wide, deep_, much, tone, lid, at, stripes in ((0.60, 0.41, 0.0165, ECRU * 1.05, 0.115, (0.0, 0.0, 2), None), (0.58, 0.42, 0.0185, SHEET, 0.235, (0.012, 0.018, -4), (3, WOAD * 1.5)), (0.56, 0.38, 0.0150, FINE_LINEN * 0.96, 0.345, (-0.015, 0.0, 6), None), (0.59, 0.41, 0.0215, SHEET * 1.06, 0.60, (0.010, 0.030, -7), None)):
        over = pillow(k, g, wide, deep_, much, tone, over, lid, stripes, at=at)
    # g: soap, lye, and what the pots for washing are.
    crock(k, on("g", 1.37, 0.003).on(0, 0, 0.27), 0.095, 0.27, vec(0.34, 0.20, 0.075), cover=FINE_LINEN * 0.9)
    crock(k, on("g", 1.575, 0.003).on(0, 0, 0.20), 0.085, 0.30, vec(0.105, 0.12, 0.05), cover=None)
    g = on("g", 1.745, 0.003).on(0, 0, 0.30)
    for j in range(4):
        thrown(k, g.on(rr.uniform(-0.004, 0.004), 0.028 * j, rr.uniform(-0.004, 0.004)), [(0.05, 0), (0.055, 0.004), (0.098, 0.050), (0.116, 0.060), (0.118, 0.065), (0.114, 0.067), (0.096, 0.058), (0.05, 0.012), (0, 0.010)], (vec(0.36, 0.24, 0.10), vec(0.42, 0.33, 0.18))[j % 2] * rr.uniform(0.85, 1.1), 20, 0.3)
    # How many of each there are, in chalk on the upright: strokes, and a line through every five.
    for y, n in ((1.02, 6), (1.40, 9), (0.60, 4)):
        for j in range(n):
            a = 0.012 + 0.0
            x0, z0 = mid - 0.036 + 0.006, y - 0.012 * 0
        chalk_strokes(k, f.on(mid - 0.018, y, deep + 0.0035), n)
    return shelves


def chalk_strokes(k, f, n, size=0.045):
    r = k.r
    for j in range(n):
        x, y = (j % 5) * 0.0055 - 0.012, -(j // 5) * size * 1.35
        if j % 5 == 4:
            p, q = (-0.0155, y - size * 0.8), (0.010, y - size * 0.15)
        else:
            p, q = (x + r.uniform(-0.002, 0.001), y - size * r.uniform(0.8, 1.12)), (x + r.uniform(-0.001, 0.003), y + r.uniform(-0.005, 0.004))
        side = unit(vec(q[1] - p[1], p[0] - q[0], 0)) * r.uniform(0.0009, 0.0017)
        k.tint(k.clay, CHALK * 0.62, 0.22)
        k.clay.face([f.at(p[0] - side[0], p[1] - side[1], 0), f.at(p[0] + side[0], p[1] + side[1], 0), f.at(q[0] + side[0], q[1] + side[1], 0), f.at(q[0] - side[0], q[1] - side[1], 0)], f.z, [(0, 0)] * 4)


def candle_wall(r):
    """Along the west wall. Candles hang by their wicks from two rods, more lie in boxes and bundles under them, and below are the pots for
    the night and the pails."""
    k, f, rr = r.k, r.w["west"].f, r.k.r
    x0, x1, deep = 1.56, 3.14, 0.34
    old = TIMBER * 1.15
    for x in (x0, x1 - 0.01):
        plank(k, f.at(x - 0.016, 0, deep / 2), f.at(x - 0.016, 2.10, deep / 2), deep, 0.034, old, up=-f.x, worn=0.8)
    low, work, top = 0.60, 1.075, 1.90
    for y, d, sag in ((low, deep, 0.010), (work, deep + 0.02, 0.008), (top, deep - 0.02, 0.014)):
        plank(k, f.at(x0, y, d / 2), f.at(x1, y, d / 2), d, 0.032, old * rr.uniform(0.95, 1.2), sag=sag, worn=1.0)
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
        tube(k, k.cloash, [f.at(x0 + 0.02, y, z), f.at((x0 + x1) / 2, y - 0.008, z), f.at(x1 - 0.045, y, z)], [0.0095, 0.008, 0.0088], OLD_ASH * 1.3, n=7)
        for lo, hi in where:
            x, dipped = x0 + lo, TALLOW_ * rr.uniform(0.90, 1.05) * vec(1, rr.uniform(0.96, 1.0), rr.uniform(0.85, 1.0))
            size = rr.uniform(0.215, 0.255)
            while x < x0 + hi:
                # Each on a loop of its wick.
                long, rad = size * rr.uniform(0.93, 1.05), rr.uniform(0.0092, 0.0112)
                a = f.at(x + rr.uniform(-0.002, 0.002), y - rr.uniform(0.032, 0.046), z + rr.uniform(-0.003, 0.003))
                b = a - UP * long + f.x * rr.normal(0, 0.006) + f.z * rr.normal(0, 0.007)
                for s in (-1, 1):
                    line = [f.at(x, y + 0.0095, z), f.at(x + 0.001, y, z + s * 0.0095), f.at(x, y - 0.014, z + s * 0.005), a - UP * 0.004]
                    strip(k, k.clay, line, f.x, 0.0030, vec(0.60, 0.53, 0.39), 0.1)
                dip(k, a, b, rad, dipped, n=9 if z > 0.2 else 7, hung=True)
                x += rr.uniform(0.029, 0.041)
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
    for j, (x, y, tone) in enumerate([(0.60 + 0.083 * a + 0.041 * (b % 2), 0.068 * b, TALLOW_) for a, b in ((0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (0, 1), (1, 1), (2, 1))] + [(1.13 + 0.085 * a + 0.042 * b, 0.068 * b, BEES) for a, b in ((0, 0), (1, 0), (2, 0), (0, 1))]):
        bundle(k, f.on(x0 + x, work - 0.004 + y, 0.185 + rr.uniform(-0.015, 0.02), turn=rr.uniform(-3, 3), roll=rr.uniform(-20, 20) * 0), tone * rr.uniform(0.9, 1.05))
    candlestick(k, f.on(x0 + 1.43, work - 0.002, 0.20), IRON_ * 1.3, 0.17)
    candlestick(k, f.on(x0 + 1.48, work - 0.002, 0.09), BRASS * 0.8, 0.21)
    # The pots, mouth up and mouth down, as they came back from the pump.
    greens, browns, yellows = vec(0.085, 0.125, 0.040), vec(0.17, 0.085, 0.035), vec(0.42, 0.25, 0.07)
    y = low - 0.006
    for x, rad, tone, handle, more in ((0.15, 0.112, browns, 20, greens * 1.1), (0.43, 0.118, greens, 145, None), (0.71, 0.110, yellows, 75, browns * 1.2), (0.98, 0.117, browns * 1.25, -30, None), (1.25, 0.106, greens * 1.2, 100, yellows * 0.9), (1.475, 0.096, yellows * 0.85, 170, None)):
        g = f.on(x0 + x, y, 0.185 + rr.uniform(-0.02, 0.01))
        high = chamber_pot(k, g, rad, tone, handle)
        if more is not None:
            # One in the other, as far as the belly lets it.
            chamber_pot(k, g.on(0.004, high * 0.745, 0.003, pitch=rr.uniform(-3, 3), roll=rr.uniform(-4, 4)), rad * 0.94, more, handle + rr.choice([-1, 1]) * rr.uniform(70, 150))
    # On top: what is to be mended some day.
    return dict(x0=x0, x1=x1, deep=deep, low=low, work=work, top=top)


def box(k, f, wide, deep, high, tone=ASH * 0.95, thick=0.013):
    """A box of thin boards without a lid, its foot in the middle of the frame."""
    m = k.cloash
    k.beam(f.at(-wide / 2, thick / 2, 0), f.at(wide / 2, thick / 2, 0), deep, thick, tone * 0.8, m=m, chip=0.001)
    for z in (-1, 1):
        k.beam(f.at(-wide / 2, high / 2 + 0.006, z * (deep - thick) / 2), f.at(wide / 2, high / 2 + 0.006, z * (deep - thick) / 2), thick, high, tone, m=m, chip=0.002)
    for x in (-1, 1):
        k.beam(f.at(x * (wide - thick) / 2, high / 2 + 0.004, -deep / 2 + thick), f.at(x * (wide - thick) / 2, high / 2 + 0.004, deep / 2 - thick), thick, high - 0.004, tone * 0.93, m=m, chip=0.002)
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
        out = r.uniform(-0.006, 0.006)
        a, b = f.at(x * rad * 0.98, rad * (1 + y * 0.97), long / 2 + out), f.at(x * rad * 0.98, rad * (1 + y * 0.97), -long / 2 + out)
        wicks = r.random() < 0.5
        dip(k, *((a, b) if wicks else (b, a)), rad * r.uniform(0.94, 1.03), tone * r.uniform(0.92, 1.06), n=6)
        if wicks:
            wick(k, a, f.z, 0.022)
    hull = [(-3.1, 0.3), (-2.3, -0.95), (2.3, -0.95), (3.1, 0.3), (4.05, 1.5), (3.0, 3.9), (1.9, 6.0), (0.8, 6.3), (-0.8, 6.3), (-1.9, 6.0), (-3.0, 3.9), (-4.05, 1.5), (-3.1, 0.3)]
    for z in (long * 0.20,):
        tube(k, k.rope_batch, [f.at(x * rad * 0.985, rad * (1 + y * 0.97), z + 0.002 * sin(j)) for j, (x, y) in enumerate(hull)], 0.0024, HEMP * 0.95, n=4, cap=False)


def candlestick(k, f, tone, high):
    """Turned, with a broad foot and a pan for the drips."""
    first = len(k.clay.p)
    k.tint(k.clay, tone, 0.05)
    k.lathe(k.clay, f, [(0.058, 0.0), (0.060, 0.006), (0.044, 0.018), (0.016, 0.030), (0.010, high * 0.35), (0.019, high * 0.42), (0.010, high * 0.50), (0.009, high * 0.72), (0.034, high * 0.77), (0.036, high * 0.80), (0.013, high * 0.80), (0.014, high), (0.010, high), (0.010, high * 0.9), (0, high * 0.9)], 14)
    sheen(k.clay, first, 0.25, 22)


def brooms(r):
    """What sweeps, along the east wall: twigs, heather, a mop of old shirts, and a wing of a goose for the corners."""
    k, f, rr = r.k, r.w["east"].f, r.k.r
    # A board with pegs, and the brooms against it.
    y = 1.60
    plank(k, f.at(0.86, y + 0.05, 0.014), f.at(1.74, y + 0.05, 0.014), 0.10, 0.028, WORN * 0.55, up=-f.z * -1, worn=0.3)
    for x in (0.94, 1.12, 1.30, 1.48, 1.64):
        tube(k, k.cloash, [f.at(x, y, 0.02), f.at(x + 0.002, y + 0.014, 0.075), f.at(x + 0.002, y + 0.030, 0.105)], [0.011, 0.009, 0.0105], ASH * 0.8, n=7)
    besom(k, f.at(1.66, 0.012, 0.25), f.at(1.72, 1.50, 0.045), 0.56)
    besom(k, f.at(1.38, 0.012, 0.22), f.at(1.33, 1.36, 0.045), 0.42, tone=vec(0.27, 0.185, 0.075), rad=0.075, count=76, wood=OLD_ASH)
    mop(k, f.at(1.10, 0.0, 0.27), f.at(1.06, 1.56, 0.05))
    k.solid(f, (0.96, 1.84), (0, 0.30), (0, 1.5))


def besom(k, foot, head, long, tone=vec(0.13, 0.065, 0.038), rad=0.085, count=105, wood=ASH):
    """Birch twigs round an ash pole, held by three withies. `foot` is where the twigs meet the floor."""
    r = k.r
    way = unit(head - foot)
    x = unit(np.cross(way, UP + vec(0.1, 0, 0)))
    z = np.cross(way, x)
    neck = foot + way * long
    bend = x * 0.012 + z * 0.008
    full = np.linalg.norm(head - foot)
    ts = np.linspace(long - 0.18, full, 7)
    tube(k, k.cloash, [foot + way * t + bend * sin(pi * (t - long + 0.18) / (full - long + 0.18)) for t in ts], [0.0135, 0.014, 0.014, 0.0135, 0.0135, 0.013, 0.012], wood, n=8)
    m = k.clay
    for j in range(count):
        a, e = r.uniform(0, 2 * pi), r.random() ** 0.5
        q = x * cos(a) + z * sin(a)
        start = neck + way * r.uniform(-0.01, 0.05) + q * (0.016 + 0.018 * e)
        tip = foot + q * rad * (0.25 + 0.95 * e) + way * r.uniform(-0.005, 0.10) + x * r.normal(0, 0.008)
        mid = (start * 0.45 + tip * 0.55) + q * 0.010 * r.uniform(-0.3, 1.2)
        rr_ = r.uniform(0.0015, 0.0030)
        c = tone * r.uniform(0.55, 1.5)
        tube(k, m, [start, mid, tip], [rr_ * 1.2, rr_, rr_ * 0.35], c, n=3, cap=False)
        if r.random() < 0.55:
            side = unit(q * r.uniform(0.2, 1) + r.normal(size=3) * 0.5)
            tube(k, m, [mid, mid * 0.45 + tip * 0.55 + side * 0.018, tip + side * r.uniform(0.01, 0.035) + way * r.uniform(0.0, 0.05)], [rr_ * 0.6, rr_ * 0.5, rr_ * 0.25], c * 1.1, n=3, cap=False)
    for t, q in ((long - 0.015, 0.037), (long - 0.055, 0.040), (long - 0.12, 0.048)):
        c = foot + way * t
        for e in (0, 0.007):
            tube(k, k.cloash, [c + way * (e + 0.004 * sin(a)) + (x * cos(a) + z * sin(a)) * q for a in np.linspace(0, 2 * pi, 13)], 0.0042, vec(0.33, 0.21, 0.10), n=5, cap=False)


def mop(k, foot, head):
    """Strips of worn-out shirts nailed to a stick. It stands on its stick, for the strips have to dry."""
    r = k.r
    way = unit(head - foot)
    tube(k, k.cloash, [foot + (head - foot) * t for t in np.linspace(0, 1, 5)], [0.013, 0.014, 0.014, 0.013, 0.015], ASH * 0.8, n=8)
    tones = (vec(0.42, 0.375, 0.30), vec(0.37, 0.33, 0.26), vec(0.45, 0.41, 0.33), vec(0.35, 0.32, 0.27), vec(0.30, 0.31, 0.31))
    clumps = [(r.uniform(0, 2 * pi), r.uniform(0.24, 0.40), r.uniform(0, 6)) for _ in range(15)]
    for j in range(90):
        ring = j / 90
        a, long, phase = clumps[j % 15]
        a, phase = a + r.normal(0, 0.16), phase + r.normal(0, 0.4)
        out = vec(cos(a), 0, sin(a))
        across = np.cross(out, UP)
        long, wide = long * r.uniform(0.75, 1.08), r.uniform(0.006, 0.011)
        top = head + way * (0.004 + 0.016 * ring)
        full = 0.020 + 0.030 * ring
        curl, twist = r.uniform(0.005, 0.012), r.uniform(-2.0, 2.0)
        ts = np.linspace(0, 1, 7)
        line = [within(top + out * (0.004 + full * min(1.0, 2.6 * t) ** 0.7) - UP * (long * max(0.0, t - 0.08) - 0.010 * sin(pi * min(1, t / 0.16))) + (across * sin(7 * t + phase) + out * cos(5 * t + phase)) * curl * t) for t in ts]
        strip(k, k.clay, line, [unit(across * cos(twist * t) + out * sin(twist * t)) for t in ts], [wide * (1 + 0.25 * sin(9 * t + phase)) for t in ts], tones[int(r.integers(5))] * r.uniform(0.8, 1.1), 0.02, toward=out)
    for e in (0.0, 0.009):
        tube(k, k.rope_batch, [head + way * (0.008 + e) + (unit(np.cross(way, UP + vec(0.2, 0, 0))) * cos(a) + np.cross(way, unit(np.cross(way, UP + vec(0.2, 0, 0)))) * sin(a)) * 0.034 for a in np.linspace(0, 2 * pi, 13)], 0.0042, HEMP * 0.7, n=4, cap=False)


def straw(r):
    """Behind the door, for the beds: sheaves that lean where they were put down, and one that has burst."""
    k, rr = r.k, r.k.r
    f = r.w["end"].f
    for x, z, lean, tip, long, rad, tone, tie, fan in ((0.20, 0.10, -3, 8, 1.33, 0.118, 0.94, -0.16, (1.20, 1.50)), (0.52, 0.17, 9, 12, 1.12, 0.098, 1.08, -0.05, (1.35, 1.75)), (0.90, 0.11, -6, 9, 1.27, 0.132, 0.98, -0.20, (1.20, 1.42))):
        g = f.on(x, long / 2 * cos(radians(tip)), z + 0.20 - long / 2 * sin(radians(tip)) * 0.5, turn=rr.uniform(-20, 20))
        g = g.on(0, 0, 0, pitch=-tip, roll=lean).on(0, 0, 0, roll=90)
        sheaf(k, g, long, rad, tone=STRAW * tone, tie=tie, fan=fan, middle=True)
    # The one that lies has slipped out of its twist, and somebody has pulled an armful from it.
    sheaf(k, f.on(0.66, 0.0, 0.54, turn=-7), 1.02, 0.115, tie=-0.27, tone=STRAW * 0.93, rims=(70, 190), fan=(1.25, 1.75), ragged=(0.05, 0.26), flat=0.78)
    k.solid(f, (0.0, 1.28), (0, 0.66), (0, 0.72))
    heap = lambda q: f.at(min(1.30, max(0.05, 0.28 + q.normal(0, 0.20))), 0.012 + 0.05 * q.random() ** 2, max(0.25, 0.58 + q.normal(0, 0.09)))
    stalks(k, heap, lambda q: f.way(1.0, 0.10 * q.normal(), 0.55 * q.normal()), 150, (0.10, 0.34), (0.003, 0.0055), STRAW * 0.95, kink=0.5)
    # What has fallen on the floor, most of it near.
    spot = lambda q: HOUSE.at(min(10.93, max(9.5, 10.35 + q.normal(0, 0.42))), q.uniform(0.003, 0.012), min(20.3, 20.25 - abs(q.normal(0, 0.55))))
    stalks(k, spot, lambda q: vec(q.normal(), 0.02 * q.normal(), q.normal()), 150, (0.04, 0.26), (0.0022, 0.0042), STRAW * 0.95, kink=0.35)


def chair(r):
    """Three legs, and the fourth on the seat, with the glue and the cord that somebody fetched in the autumn."""
    k, rr = r.k, r.k.r
    f = place(9.50, 0.0, 19.93, 78)
    wood, torn = vec(0.33, 0.215, 0.120), vec(0.56, 0.42, 0.26)
    m = k.cloash
    w, d, seat = 0.215, 0.20, 0.44
    g = f.on(0, 0.0, 0.0, pitch=-7.0, roll=4.0)
    spindle = lambda a, b, rad, tone=wood, n=9: tube(k, m, [a + (b - a) * t for t in (0, 0.18, 0.20, 0.22, 0.5, 0.78, 0.80, 0.82, 1)], np.array([0.85, 1, 1.2, 1, 1.05, 1, 1.2, 1, 0.9]) * rad, tone, n=n)
    for x in (-1, 1):
        spindle(g.at(x * w, 0, -d), g.at(x * w * 0.98, 0.985, -d - 0.05), 0.019)
        tube(k, m, [g.at(x * w * 0.98, 0.985 + y, -d - 0.05) for y in (-0.012, 0.0, 0.012, 0.026, 0.036, 0.041)], [0.011, 0.011, 0.020, 0.021, 0.013, 0.003], wood, n=9)
    spindle(g.at(-w, 0, d), g.at(-w, seat + 0.03, d), 0.019)
    # Of the right one in front only the stump is left in its hole.
    tube(k, m, [g.at(w, seat - 0.055, d), g.at(w, seat - 0.01, d), g.at(w, seat + 0.03, d)], [0.016, 0.019, 0.018], wood, n=8)
    splinter(k, g.at(w, seat - 0.05, d), -g.y, 0.018, torn, 11, 0.055)
    for y in (0.15, 0.27):
        tube(k, m, [g.at(-w, y, -d), g.at(-w, y, d)], 0.010, wood * 1.1, n=7)
        tube(k, m, [g.at(-w, y + 0.03, -d), g.at(w, y + 0.03, -d)], 0.010, wood * 0.95, n=7)
    tube(k, m, [g.at(w, 0.15, -d), g.at(w + 0.006, 0.135, d * 0.9)], [0.010, 0.008], wood * 1.1, n=7)
    for a, b in (((-w, -d), (w, -d)), ((-w, d), (w, d)), ((-w, -d), (-w, d)), ((w, -d), (w, d))):
        tube(k, m, [g.at(a[0], seat, a[1]), g.at(b[0], seat, b[1])], 0.013, wood * 0.9, n=7)
    for y, high in ((0.62, 0.05), (0.76, 0.055), (0.90, 0.07)):
        rows = [[g.at(-w + 2 * w * t, y + h + 0.012 * sin(pi * t) * (h > 0), -d - 0.05 * (y - seat) / 0.56 - 0.018 * sin(pi * t) + z) for h, z in ((-high / 2, 0.006), (high / 2, 0.006), (high / 2, -0.006), (-high / 2, -0.006), (-high / 2, 0.006))] for t in np.linspace(0, 1, 6)]
        k.tint(m, wood * 1.05, 0.05)
        surface(k, m, rows, [[(q, -2 * w * t) for q in (0, high, high + 0.012, 2 * high, 2 * high + 0.01)] for t in np.linspace(0, 1, 6)], wrap=True)
    rush_seat(k, g.on(0, seat, 0), w, d)
    # The leg, where it was laid.
    h = g.on(-0.02, seat + 0.032, 0.01, turn=28)
    spindle(h.at(-0.20, 0, 0), h.at(0.17, 0.004, 0.01), 0.018, wood * 1.05)
    splinter(k, h.at(0.165, 0.004, 0.01), h.x, 0.017, torn, 11, 0.05)
    first = len(k.clay.p)
    pot = g.on(0.10, seat + 0.014, -0.11)
    thrown(k, pot, [(0.030, 0), (0.040, 0.02), (0.042, 0.045), (0.036, 0.06), (0.040, 0.066), (0.034, 0.064), (0.034, 0.045), (0, 0.043)], vec(0.15, 0.08, 0.04), 14, 0.3)
    tube(k, k.cloash, [pot.at(0.01, 0.045, 0), pot.at(-0.055, 0.15, 0.02)], [0.004, 0.005], ASH, n=5)
    for j in range(3):
        rr_ = 0.042 - 0.006 * (j % 2)
        c = g.on(-0.12, seat + 0.018 + 0.008 * j, -0.09)
        tube(k, k.rope_batch, [c.at(rr_ * cos(a), 0.002 * sin(2 * a), rr_ * 0.8 * sin(a)) for a in np.linspace(0, 2 * pi, 13)], 0.0045, HEMP * 0.95, n=5, cap=False)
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
    pail(k, f.on(1.80, 0.066, 0.212, turn=35, pitch=2, roll=-3), 0.140, 0.25, tone=vec(0.34, 0.25, 0.16), bail=-75)
    g, rad, high = f.on(2.16, 0.0, 0.19, turn=70), 0.155, 0.27
    pail(k, g, rad, high, tone=vec(0.42, 0.33, 0.225))
    pail(k, f.on(2.53, 0.0, 0.17, turn=20), 0.16, 0.33, tone=vec(0.27, 0.195, 0.13), ears=False, hoops=(0.13, 0.45, 0.86), n=18)
    # The cloth for the floor, over the brim of the second.

    def brim(q):
        o = q - g.o
        x, y, z = o @ g.x, o @ g.y, o @ g.z
        d = np.hypot(x, z)
        out = np.where((y < high + 0.007) & (d < rad + 0.012) & (d > rad - 0.022) & (y > high - 0.03), high + 0.007 - y, 0)
        side = np.where((y <= high - 0.005) & (d < rad + 0.012) & (d > rad - 0.008), (rad + 0.012) / np.maximum(d, 1e-6), 1.0)
        side = np.where((y <= high - 0.005) & (d < rad - 0.008) & (d > rad - 0.032), (rad - 0.032) / np.maximum(d, 1e-6), side)
        new = g.o + g.x * (x * side)[:, None] + g.z * (z * side)[:, None] + g.y * (y + out)[:, None]
        new[:, 1] = np.maximum(new[:, 1], 0.004)
        return new

    # It was wrung out and thrown there, so it lies in folds.
    a, b = 19, 19
    rest = (0.46 / (a - 1), 0.40 / (b - 1))
    w = f.on(2.16, 0, 0.19, turn=-8)
    over = 8
    wave = lambda i, j: 0.011 * sin(j * 1.15 + 0.35 * sin(i * 0.4)) + 0.004 * sin(j * 2.3 + 1)
    p = np.array([[w.at((j / (b - 1) - 0.5) * 0.185 + 0.006 * sin(i * 0.5), high + 0.030 + wave(i, j) * 0.9 - abs(i - over) * 0.006, rad * 1.0 + (i - over) * rest[0] * 0.95) for j in range(b)] for i in range(a)])
    held = np.zeros((a, b), bool)
    held[over] = True
    p[over] = brim(p[over])
    p[over] += vec(0, 1, 0) * np.array([[max(0.0, wave(over, j)) * 1.1 + 0.002] for j in range(b)])
    sheet(k, cloth(p, rest, held, brim, steps=130, bend=0.05, grip=0.9), rest, vec(0.33, 0.29, 0.235))


def basket(r):
    """The mending, in the wicker under the pillows."""
    k, rr = r.k, r.k.r
    f = place(10.66, 0.0, 17.78, 8)
    m, rad, high, n = k.wicker, 0.255, 0.36, 26
    k.tint(m, vec(2.1, 1.75, 1.30), 0.05)
    k.lathe(m, f, [(rad * 0.80, 0.0), (rad * 0.88, high * 0.3), (rad * 0.97, high * 0.7), (rad, high)], n)
    k.lathe(m, f, [(rad * 0.97, high), (rad * 0.90, high * 0.7), (rad * 0.8, high * 0.3)], n)
    # The brim is plaited: two that wind round each other.
    for phase in (0, pi):
        tube(k, k.cloash, [f.at((rad + 0.010 * cos(13 * a + phase)) * cos(a), high + 0.010 * sin(13 * a + phase), (rad + 0.010 * cos(13 * a + phase)) * sin(a)) for a in np.linspace(0, 2 * pi, 79)], 0.0085, vec(0.24, 0.145, 0.065), n=5, cap=False)
    k.drum(f, rad * 0.95, (0, high))

    def heap(q, over=0.0):
        """What lies in it already, and its brim."""
        o = q - f.o
        x, y, z = o @ f.x, o[:, 1], o @ f.z
        d = np.hypot(x, z)
        top = np.where(d < rad * 0.9, high - 0.05 + 0.13 * np.sqrt(np.clip(1 - (d / (rad * 0.95)) ** 2, 0, 1)) + 0.02 * np.sin(x * 23 + 1) * np.cos(z * 19), high + 0.03) + over
        under = (y < top) & (d < rad + 0.036 + over)
        side = under & (d > rad * 0.93) & (y < high + over - 0.01)
        lift = np.where(under & ~side, top, y)
        away = np.where(side, (rad + 0.036 + over) / np.maximum(d, 1e-6), 1.0)
        out = f.o + f.x * (x * away)[:, None] + f.z * (z * away)[:, None]
        out[:, 1] = np.maximum(lift, 0.006)
        return out

    for e, ((wide, long), at, turn, tone) in enumerate((((0.66, 0.56), (-0.02, 0.02), 20, SHEET * 0.95), ((0.40, 0.44), (0.09, 0.03), -35, WOAD * 1.7), ((0.24, 0.50), (-0.10, 0.08), 65, ECRU))):
        a, b = 20, 19
        rest = (long / (a - 1), wide / (b - 1))
        g = f.on(at[0], high + 0.20, at[1], turn=turn)
        x, y = np.meshgrid(np.linspace(-wide / 2, wide / 2, b), np.linspace(-long / 2, long / 2, a))
        crumple = 0.05 * noise(np.stack([x.ravel() * 9, y.ravel() * 9, 0 * x.ravel()], 1), int(rr.integers(1 << 30))).reshape(a, b)
        p = np.array([[g.at(x[i, j] * 0.72, crumple[i, j], y[i, j] * 0.72) for j in range(b)] for i in range(a)])
        sheet(k, cloth(p, rest, np.zeros((a, b), bool), lambda q, over=0.014 * e: heap(q, over), steps=190, bend=0.05), rest, tone)


def apron(r):
    k, f = r.k, r.w["east"].f
    hang(k, f.on(1.12, 1.632, 0.085), 0.74, 0.74, ECRU * 0.95, folds=4)


def hang(k, f, wide, long, tone, folds=4, held=0.055):
    """Something that hangs by its band from one peg, at the foot of the frame, with the wall behind it. All its width falls together into
    a few deep folds."""
    a, b = 21, 45
    rest = (long / (a - 1), wide / (b - 1))
    s = np.linspace(-1, 1, b)
    # As deep as it takes for the whole width to find room.
    deep = wide / (4 * folds) * 0.93
    zig = np.sin((s + 0.06 * np.sin(3 * s)) * pi * folds + 0.6) * (0.85 + 0.25 * np.cos(s * 5 + 1))
    band = np.stack([held * s * 1.1, -0.10 * np.abs(s) ** 0.9 - 0.022 * (s > 0) * s, 0.62 * deep * zig], 1)
    p = np.zeros((a, b, 3))
    for i in range(a):
        t = i / (a - 1)
        for j in range(b):
            p[i, j] = f.at(band[j, 0] * (1 + 1.9 * t), band[j, 1] - long * t * 0.985, band[j, 2] * (1 - 0.15 * t))
    pins = np.zeros((a, b), bool)
    pins[0] = True

    def push(q):
        z = (q - f.o) @ f.z
        return q + f.z * np.where(z < -0.066, -0.066 - z, 0)[:, None]

    p[:, :] = push(p.reshape(-1, 3)).reshape(p.shape)
    q = cloth(p, rest, pins, push, steps=150, bend=0.35)
    # The hem is not cut by a ruler, and its corners are round.
    drop = 0.018 * np.sin(s * 3.1 + 0.5) + 0.010 * np.sin(s * 11) + 0.11 * np.clip((np.abs(s) - 0.62) / 0.38, 0, 1) ** 2
    q[-8:] += UP * (drop[None, :, None] * (np.linspace(0.1, 1, 8) ** 1.5)[:, None, None])
    stain = np.array([[vec(1, 1, 1) * (1 - 0.10 * (i / a)) * (1 - vec(0.25, 0.33, 0.42) * float(np.exp(-((i / a - 0.48) / 0.17) ** 2 - ((t - 0.15) / 0.45) ** 2))) for t in s] for i in range(a)])
    sheet(k, q, rest, tone, tones=stain)
    strip(k, k.clay, [f.at(-0.050, -0.095, 0.010), f.at(-0.022, -0.030, 0.014), f.at(0.0, 0.010, 0.004), f.at(0.024, -0.032, 0.012), f.at(0.052, -0.11, 0.008)], f.way(0, 0.25, 1), 0.020, tone * 0.85)


def tick(r):
    """A bed-sack in blue and white, half filled, with the straw still hanging out of its mouth."""
    k, rr = r.k, r.k.r
    f = place(9.47, 0.0, 20.60, 25)
    m, n, rows, seed = k.clolin, 40, 15, 77
    k.tint(m, SHEET * 1.02, 0.01)
    angles = np.linspace(0, 2 * pi, n + 1)
    p, uv, tones = [], [], []
    shape = ((0.0, 0.205), (0.025, 0.235), (0.10, 0.262), (0.22, 0.268), (0.36, 0.248), (0.50, 0.240), (0.62, 0.222), (0.72, 0.185), (0.80, 0.160), (0.86, 0.172), (0.90, 0.190), (0.905, 0.182), (0.88, 0.160), (0.82, 0.142), (0.76, 0.130))
    for i, (y, rad) in enumerate(shape):
        row, flat, tone = [], [], []
        for j, a in enumerate(angles):
            a_ = a % (2 * pi) if j < n else 0.0
            lump = float(noise([(1.6 * cos(a_), 1.6 * sin(a_), y * 4)], seed)[0]) * 0.030 + float(noise([(4.5 * cos(a_), 4.5 * sin(a_), y * 7)], seed + 1)[0]) * 0.013
            # Above the straw the cloth falls in folds of its own, and it has sunk to one side.
            slack = min(1.0, max(0.0, (y - 0.5) / 0.25))
            fold_ = 0.017 * slack * (sin(7 * a_ + 2 * sin(a_)) + 0.5 * sin(12 * a_ + 1))
            q = rad + lump + fold_
            x, z, h = q * cos(a_) + 0.05 * y ** 2, q * sin(a_) * 0.95, y - 0.05 * slack * (1 + sin(a_ + 0.6)) / 2 * 1.6
            c = f.at(x, max(h, 0.004), z)
            o = c - HOUSE.o
            c = c + HOUSE.x * max(0.0, 9.125 - o @ HOUSE.x) - HOUSE.z * max(0.0, o @ HOUSE.z - 20.975)
            row.append(c)
            flat.append((a * 0.24, -y))
            stripe = j % 8
            tone.append(vec(1, 1, 1))
        p.append(row)
        uv.append(flat)
    plain, blue = m.brush, WOAD * 1.5
    p = np.array(p)
    dj = np.roll(p[:, :-1], -1, 1) - np.roll(p[:, :-1], 1, 1)
    di = np.gradient(p[:, :-1], axis=0)
    ways = np.cross(dj, di)
    if (ways[3] * (p[3, :-1] - p[3, :-1].mean(0))).sum() < 0:
        ways = -ways
    for i in range(len(p) - 1):
        for j in range(n):
            j1 = (j + 1) % n
            # Two threads of blue, a broad and a narrow one, in every fourth part of the sack.
            cuts = (0, 1) if j % 4 else (0, 0.18, 0.62, 0.74, 0.86, 1)
            for e, (s, t) in enumerate(zip(cuts, cuts[1:])):
                m.brush = blue if j % 4 == 0 and e in (1, 3) else plain
                mix = lambda row, u: p[row, j] * (1 - u) + p[row, j1] * u
                nn = lambda row, u: ways[row, j] * (1 - u) + ways[row, j1] * u
                u0, u1 = (uv[i][j][0] * (1 - u) + uv[i][j + 1][0] * u for u in (s, t))
                m.face([mix(i, s), mix(i, t), mix(i + 1, t), mix(i + 1, s)], ways[i, j] + ways[i + 1, j1], [(u0, uv[i][0][1]), (u1, uv[i][0][1]), (u1, uv[i + 1][0][1]), (u0, uv[i + 1][0][1])], [nn(i, s), nn(i, t), nn(i + 1, t), nn(i + 1, s)])
    m.brush = plain
    top = f.at(0.03, 0.74, 0)
    k.tint(k.clostr, STRAW * 0.8, 0.05)
    k.clostr.face([top + (HOUSE.x * cos(a) + HOUSE.z * sin(a)) * 0.15 for a in round_about(14)], UP, [(0.15 * cos(a), 0.15 * sin(a)) for a in round_about(14)])
    stalks(k, lambda q: top + vec(q.normal(0, 0.06), -0.02, q.normal(0, 0.06)), lambda q: vec(q.normal(0, 0.75), 1.0, q.normal(0, 0.75)), 130, (0.10, 0.30), (0.003, 0.0055), STRAW, kink=0.5)
    k.drum(f, 0.24, (0, 0.85))


def pegged(r):
    """Over the straw, on a board: cord for the beds, the key that tightens it, and the pan with embers that the red room asks for."""
    k, rr, f = r.k, r.k.r, r.w["end"].f
    y = 1.68
    k.beam(f.at(0.22, y, 0.014), f.at(1.72, y, 0.014), 0.028, 0.095, WORN * 0.55, chip=0.006, cut=0.3)
    for x in (0.34, 0.62, 0.92, 1.24, 1.56):
        tube(k, k.cloash, [f.at(x, y, 0.02), f.at(x, y + 0.012, 0.075), f.at(x, y + 0.030, 0.11)], [0.012, 0.010, 0.012], ASH * 0.75, n=7)
    for x, big, n, tone in ((0.92, 0.15, 6, HEMP * 0.85), (1.24, 0.115, 4, HEMP * 0.62)):
        for j in range(n):
            a_, b_, d, dy = big * rr.uniform(0.62, 0.8), big * rr.uniform(0.95, 1.2), 0.035 + 0.010 * (j % 4) + rr.uniform(0, 0.006), rr.uniform(0, 0.01)
            turn = rr.normal(0, 0.05)
            ring = [f.at(x + a_ * sin(a) * (1 - 0.25 * cos(a)) + turn * b_ * (1 - cos(a)), y + 0.020 - dy - b_ * (1 - cos(a)), d + 0.008 * sin(2 * a + j)) for a in np.linspace(0, 2 * pi, 19)]
            tube(k, k.rope_batch, ring, 0.0062, tone * rr.uniform(0.9, 1.1), n=4, cap=False)
        for j in range(4):
            tube(k, k.rope_batch, [f.at(x + big * 0.13 * cos(a), y - 0.055 - 0.011 * j + 0.004 * sin(a), 0.052 + 0.034 * sin(a)) for a in np.linspace(0, 2 * pi, 9)], 0.0060, tone, n=5, cap=False)
    # The warming pan, with its lid to the room.
    g = f.on(1.56, y + 0.012, 0.045)
    tube(k, k.cloash, [g.at(0.0, 0.03, 0), g.at(0.002, -0.35, 0.004), g.at(0.0, -0.68, 0.004)], [0.012, 0.014, 0.012], OLD_ASH * 1.1, n=8)
    pan = g.on(0.0, -0.83, 0.0, pitch=90)
    first = len(k.clay.p)
    k.tint(k.clay, vec(0.27, 0.145, 0.045), 0.02)
    k.lathe(k.clay, pan, [(0.0, -0.035), (0.11, -0.033), (0.138, -0.010), (0.140, 0.018), (0.145, 0.022), (0.143, 0.028), (0.128, 0.034), (0.110, 0.033), (0.096, 0.0365), (0.080, 0.039), (0.058, 0.041), (0.034, 0.0425), (0.0, 0.043)], 36)
    mirror(k.clay, first)
    k.beam(pan.at(0, 0.024, -0.13), pan.at(0, 0.014, -0.185), 0.030, 0.012, BRASS * 0.7, m=k.clay, chip=0.002)
    k.tint(k.clay, SOOT * 0.7, 0.0)
    for rad, n in ((0.022, 6), (0.050, 10), (0.100, 20)):
        for a in round_about(n, 0.2):
            c = pan.at(rad * cos(a), 0.0443 - 0.004 * (rad / 0.085) ** 2 - (0.0035 if rad > 0.09 else 0), rad * sin(a))
            k.clay.face([c + pan.x * 0.0036 * cos(e) + pan.z * 0.0036 * sin(e) for e in round_about(6)], pan.y, [(0, 0)] * 6)
    # The bed key: a slotted pin of beech with a cross bar.
    g = f.on(0.62, y + 0.010, 0.07)
    tube(k, k.cloash, [g.at(-0.10, -0.05, 0), g.at(0, -0.045, 0.003), g.at(0.10, -0.05, 0)], [0.011, 0.014, 0.011], ASH, n=7)
    turned(k, g.on(0, -0.24, 0), [(0.0, 0.0), (0.020, 0.0), (0.024, 0.03), (0.024, 0.09), (0.014, 0.11), (0.014, 0.19)], ASH, 9)
    tube(k, k.rope_batch, [g.at(0.008, 0.016, 0), g.at(0.020, -0.02, 0.010), g.at(0.004, -0.052, 0.016), g.at(-0.014, -0.02, 0.008), g.at(-0.006, 0.016, 0)], 0.003, HEMP * 0.8, n=4, cap=False)
    # A goose's wing.
    g = f.on(0.34, y - 0.02, 0.06)
    for j in range(13):
        t = j / 12
        a = -pi / 2 - 0.55 + 1.0 * t
        long = 0.30 - 0.11 * abs(t - 0.35) * 1.6
        d = vec(cos(a), sin(a), 0)
        line = [g.at(*(d * long * e + vec(0.02 * (t - 0.5), 0, 0.004 * j * 0.5 - 0.02 * e * e))) for e in (0.0, 0.3, 0.7, 0.93, 1.0)]
        strip(k, k.clay, line, g.way(-d[1], d[0], 0.25), [0.010, 0.036, 0.040, 0.026, 0.004], vec(0.58, 0.55, 0.49) * rr.uniform(0.75, 1.05) * (1 - 0.5 * (t > 0.75)))
    tube(k, k.rope_batch, [g.at(0.012 * cos(a), 0.0 + 0.004 * sin(3 * a), 0.010 + 0.012 * sin(a)) for a in np.linspace(0, 2 * pi, 8)], 0.006, HEMP * 0.6, n=5, cap=False)


def herbs(r):
    """Lavender and wormwood against the moth, from a joist."""
    k, rr = r.k, r.k.r
    for u, v, long, tone, head, n in ((10.66, 18.44, 0.34, vec(0.20, 0.20, 0.10), vec(0.145, 0.10, 0.20), 34), (10.84, 18.50, 0.40, vec(0.21, 0.19, 0.11), vec(0.24, 0.24, 0.15), 28), (10.42, 18.47, 0.29, vec(0.17, 0.15, 0.08), vec(0.15, 0.11, 0.19), 26)):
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
            mid = knot * 0.5 + tip * 0.5 + out * 0.010
            tube(k, k.clay, [start, knot, mid, tip], 0.0011, tone * rr.uniform(0.6, 1.3), n=3, cap=False)
            d = unit(tip - mid)
            tube(k, k.clay, [tip - d * 0.045, tip - d * 0.030, tip - d * 0.012, tip + d * 0.006], [0.0012, 0.0046, 0.0042, 0.0008], head * rr.uniform(0.6, 1.4), n=4, cap=False)
        for dy in (-0.004, 0.003):
            tube(k, k.rope_batch, [tie + UP * dy + vec(cos(a), 0.15 * sin(a), sin(a)) * 0.014 for a in np.linspace(0, 2 * pi, 9)], 0.0028, HEMP * 0.8, n=4, cap=False)


def over_the_candles(r):
    """On the top board of the west wall: what nobody has asked for since last winter."""
    k, rr, f = r.k, r.k.r, r.w["west"].f
    y = 1.893
    # Mats of rushes, rolled up.
    for x, dy, z, rad, tone in ((2.72, 0.0, 0.16, 0.062, vec(0.40, 0.29, 0.13)), (2.68, 0.0, 0.05 + 0.24, 0.055, vec(0.33, 0.25, 0.12)), (2.71, 0.100, 0.215, 0.052, vec(0.44, 0.33, 0.16))):
        roll(k, f.on(x, y + dy, z, turn=90), 0.72 * rr.uniform(0.95, 1.05), rad, tone, turns=4, ties=(-0.2, 0.19), m=k.clostr, n=12)
    bowl = lambda g, rad, tone: turned(k, g, [(rad * 0.45, 0), (rad * 0.5, 0.006), (rad * 0.86, rad * 0.30), (rad, rad * 0.52), (rad * 0.985, rad * 0.55), (rad * 0.94, rad * 0.52), (rad * 0.78, rad * 0.26), (0, rad * 0.10)], tone, 18)
    for j in range(5):
        bowl(f.on(1.80 + rr.uniform(-0.006, 0.006), y + 0.026 * j, 0.16, turn=rr.uniform(0, 90)), 0.118 - 0.002 * j, ASH * rr.uniform(0.6, 0.95))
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
    k, rr = r.k, r.k.r
    f = place(9.68, 0.0, 18.08, 20)
    high, rad = 0.40, 0.155
    turned(k, f, [(0.0, high - 0.035), (rad * 0.93, high - 0.035), (rad, high - 0.022), (rad, high - 0.008), (rad * 0.96, high), (0.06, high - 0.006), (0, high - 0.007)], ASH * 0.85, 22)
    for a in (0.5, 0.5 + 2 * pi / 3, 0.5 + 4 * pi / 3):
        tube(k, k.cloash, [f.at(rad * 1.16 * cos(a), 0.0, rad * 1.16 * sin(a)), f.at(rad * 0.85 * cos(a), high * 0.5, rad * 0.85 * sin(a)), f.at(rad * 0.55 * cos(a), high - 0.03, rad * 0.55 * sin(a))], [0.014, 0.018, 0.015], ASH * 0.62, n=8)
        # The peg of the leg comes through the seat.
        k.tint(k.cloash, ASH * 0.45, 0.05)
        k.cloash.face([f.at(rad * 0.50 * cos(a) + 0.014 * cos(e), high - 0.002, rad * 0.50 * sin(a) + 0.014 * sin(e)) for e in round_about(8)], f.y, [(0.01 * cos(e), 0.01 * sin(e)) for e in round_about(8)])
    k.drum(f, rad, (0, high))
    # A candle end in its dish, and a stocking with the needle in it.
    g = f.on(0.045, high - 0.004, 0.055)
    thrown(k, g, [(0.030, 0), (0.046, 0.010), (0.050, 0.016), (0.045, 0.016), (0.030, 0.007), (0, 0.006)], vec(0.20, 0.11, 0.05), 14, 0.3)
    k.candle(g.on(0, 0.006, 0), 0.0125, 0.032, n=8)
    k.tint(k.wax, TALLOW_ * 0.95, 0.03)
    k.lathe(k.wax, g, [(0.026, 0.0085), (0.018, 0.012), (0.0, 0.013)], 9)
    line = [f.at(-0.10, high + 0.004, 0.085), f.at(-0.075, high + 0.012, 0.02), f.at(-0.05, high + 0.014, -0.05), f.at(0.02, high + 0.012, -0.095), f.at(0.06, high + 0.008, -0.085)]
    k.tint(k.clolin, MADDER, 0.02)
    flat_tube(k, k.clolin, line, [0.030, 0.034, 0.036, 0.030, 0.012], 0.010, MADDER * 0.85)
    k.lathe(k.clolin, f.on(-0.02, high - 0.004, 0.105), [(0.0, 0.0), (0.020, 0.004), (0.027, 0.020), (0.020, 0.040), (0, 0.046)], 10)


def flat_tube(k, m, points, wide, thick, base):
    """A stocking that lies down."""
    p = np.asarray(points, float)
    way = np.gradient(p, axis=0)
    rows, uv, run = [], [], 0.0
    k.tint(m, base, 0.02)
    for j in range(len(p)):
        side = unit(np.cross(way[j], UP))
        run += np.linalg.norm(p[j] - p[j - 1]) if j else 0
        rows.append([p[j] + side * wide[j] * cos(a) + UP * max(-0.010, thick * sin(a) * (1 + 0.25 * sin(3 * a + j))) for a in np.linspace(0, 2 * pi, 11)])
        uv.append([(wide[j] * a * 0.5, run) for a in np.linspace(0, 2 * pi, 11)])
    surface(k, m, rows, uv, wrap=True)
    for row, s in ((rows[0], -1), (rows[-1], 1)):
        m.face(row[:-1], way[0 if s < 0 else -1] * s, [(0, 0)] * 10)


def small_things(r):
    """What one finds who looks along the floor."""
    k, rr = r.k, r.k.r
    # Clogs that somebody uses when the floor is wet.
    clogs(k, place(10.80, 0.0, 18.22, -75), 0.96, paint=vec(0.235, 0.15, 0.08))
    # Dust and threads in the corners that no broom comes to.
    for u, v, du, dv, n in ((9.16, 19.66, 0.05, 0.16, 26), (10.98, 18.50, 0.03, 0.4, 20), (9.3, 19.55, 0.2, 0.05, 14)):
        for _ in range(n):
            p = HOUSE.at(u + rr.uniform(-du, du), 0.003, v + rr.uniform(-dv, dv))
            a = rr.uniform(0, 2 * pi)
            line = [p + vec(cos(a), 0, sin(a)) * t * 0.05 + vec(rr.normal(0, 0.008), rr.uniform(0, 0.006), rr.normal(0, 0.008)) for t in (0, 0.5, 1)]
            tube(k, k.clay, line, 0.0011, vec(0.17, 0.145, 0.115) * rr.uniform(0.7, 1.3), n=3, cap=False)
    webs(r)


def webs(r):
    """The spiders have had the corners since the house was built."""
    k, rr = r.k, r.k.r
    for u, v, su, sv, size in ((9.14, 20.96, 1, -1, 0.34), (11.01, 17.90, -1, 1, 0.22), (9.14, 19.60, 1, 1, 0.20)):
        c = HOUSE.at(u, r.high - 0.03, v)
        ends = []
        for j in range(9):
            t = rr.uniform(0, 1)
            a = c + HOUSE.x * su * size * rr.uniform(0.3, 1) * (t < 0.6) - UP * size * rr.uniform(0.1, 1.1) * (t > 0.3)
            b = c + HOUSE.z * sv * size * rr.uniform(0.3, 1) * (t > 0.4) - UP * size * rr.uniform(0.1, 1.1) * (t < 0.7)
            line = [a + (b - a) * e - UP * 0.03 * size / 0.3 * 4 * e * (1 - e) for e in np.linspace(0, 1, 5)]
            tube(k, k.clay, line, 0.0006, vec(0.30, 0.27, 0.22), n=3, cap=False)
            ends.append(line)
        for _ in range(12):
            a, b = ends[int(rr.integers(9))][int(rr.integers(1, 5))], ends[int(rr.integers(9))][int(rr.integers(1, 5))]
            b = b + HOUSE.x * 0.01
            tube(k, k.clay, [a, (a + b) / 2 - UP * 0.008, b], 0.0005, vec(0.28, 0.25, 0.20), n=3, cap=False)


def make(r):
    floor(r)
    k = r.k
    r.joists()
    for side in r.w:
        r.hem(side)
    walls(r)
    r.doorways()
    k.beam(HOUSE.at(LAMP[0], r.high - 0.18, LAMP[2]), HOUSE.at(LAMP[0], r.high - 0.255, LAMP[2]), 0.007, 0.007, IRON_, m=k.clay, chip=0)
    tube(k, k.clay, [HOUSE.at(LAMP[0], r.high - 0.25 - 0.016 + 0.016 * cos(a), LAMP[2] + 0.016 * sin(a)) for a in np.linspace(0, 1.5 * pi, 8)], 0.0035, IRON_, n=5)
    lantern(r, place(LAMP[0], r.high - 0.275, LAMP[2], 20), 420_000)
    linen_shelves(r)
    candle_wall(r)
    brooms(r)
    pails(r)
    basket(r)
    apron(r)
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
    instead(k, "oak", "clooak", vec(0.325, 0.262, 0.200) * 1.05)
    instead(k, "plaster", "clolim", vec(0.390, 0.330, 0.244))


# The light lies in the corners, and everything here is close to the eye.
FINE = dict(clooak=0.21, clolim=0.20)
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
FILL = (((10.25, 1.10, 18.75), 76_000), ((10.25, 1.00, 20.10), 62_000), ((10.20, 0.45, 18.60), 30_000))
TONE = dict(glare=2.1)
