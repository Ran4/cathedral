"""Nets over the forms: the skin from its field, and hair, leather and horn along lines on it.

Everything is made for the right half and mirrored, except what hangs on one side only.
"""
import numpy as np

from shapes import smoothstep, slope


class Mesh:
    """Corners, triangles, normals, a place on the picture (chart, along, around) and joint weights.

    `around` may run past 1, where a leg closes behind. The picture has room for that strip."""

    def __init__(self, P, T, N=None, chart="", uv=None, w=None, shade=None):
        self.P, self.T = np.asarray(P, float), np.asarray(T, int)
        self.N = face_normals(self.P, self.T) if N is None else np.asarray(N, float)
        self.chart = np.full(len(self.P), chart, dtype="U10") if isinstance(chart, str) else chart
        self.uv = np.zeros((len(self.P), 2)) if uv is None else np.asarray(uv, float)
        self.w = w
        self.shade = np.ones(len(self.P)) if shade is None else shade

    @staticmethod
    def join(parts):
        base = np.cumsum([0] + [len(p.P) for p in parts])
        all_ = lambda key: np.concatenate([getattr(p, key) for p in parts])
        return Mesh(all_("P"), np.concatenate([p.T + b for p, b in zip(parts, base)]), all_("N"), all_("chart"), all_("uv"), all_("w"), all_("shade"))

    def mirrored(self, swap):
        """The other side. `swap` is the order of the joints there."""
        return Mesh(self.P * [-1, 1, 1], self.T[:, ::-1], self.N * [-1, 1, 1], self.chart, self.uv, self.w[:, swap], self.shade)

    def weld(self, close=1e-5):
        """Make one corner of those that lie together and look alike, as along the middle."""
        key = np.round(np.column_stack([self.P / close, self.N * 50, self.uv * 5000]))
        names, chart = np.unique(self.chart, return_inverse=True)
        _, first, back = np.unique(np.column_stack([key, chart]), axis=0, return_index=True, return_inverse=True)
        T = back.reshape(-1)[self.T]
        T = T[(T[:, 0] != T[:, 1]) & (T[:, 1] != T[:, 2]) & (T[:, 0] != T[:, 2])]
        return Mesh(self.P[first], T, self.N[first], self.chart[first], self.uv[first], self.w[first], self.shade[first])


def face_normals(P, T):
    n = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    N = np.zeros_like(P)
    for k in range(3):
        np.add.at(N, T[:, k], n)
    return N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-12)


def nets(field, box, step):
    """The right half of the skin as small squares cut in two (surface nets). The middle plane runs
    through the first cells, so that their corners lie on it."""
    lo, hi = (np.array(v, float) for v in box)
    lo[0] = -step / 2
    n = np.ceil((hi - lo) / step).astype(int) + 1
    axes = [lo[k] + step * np.arange(n[k]) for k in range(3)]
    # Only what lies near the skin is worked out in full.
    c = 5
    m = (n + c - 1) // c + 1
    coarse = np.stack(np.meshgrid(*[lo[k] + step * c * np.arange(m[k]) for k in range(3)], indexing="ij"), -1)
    D = field(coarse.reshape(-1, 3)).reshape(m)
    near = np.abs(D) < step * c * 2.0
    wide = np.zeros_like(near)
    for i in (0, 1):
        for j in (0, 1):
            for k in (0, 1):
                a = near[i:, j:, k:]
                wide[: a.shape[0], : a.shape[1], : a.shape[2]] |= a
                b = near[: m[0] - i, : m[1] - j, : m[2] - k]
                wide[i:, j:, k:] |= b
    cell = np.stack(np.meshgrid(*[np.arange(v) // c for v in n], indexing="ij"), 0)
    mask = wide[cell[0], cell[1], cell[2]]
    V = D[cell[0], cell[1], cell[2]].astype(float)
    at = np.argwhere(mask)
    P = lo + at * step
    V[mask] = np.concatenate([field(P[k : k + 200000]) for k in range(0, len(P), 200000)])
    inside = V < 0
    # One corner in each cell that the skin goes through, in the middle of where it cuts the edges.
    corner = lambda i, j, k: V[i : n[0] - 1 + i, j : n[1] - 1 + j, k : n[2] - 1 + k]
    count = np.zeros(n - 1, int)
    where = np.zeros((*(n - 1), 3))
    for axis in range(3):
        for a in (0, 1):
            for b in (0, 1):
                s = [a, b]
                s.insert(axis, 0)
                e = [a, b]
                e.insert(axis, 1)
                p, q = corner(*s), corner(*e)
                cut = (p < 0) != (q < 0)
                t = np.where(cut, p / np.where(cut, p - q, 1), 0)
                count += cut
                for k in range(3):
                    where[..., k] += np.where(cut, s[k] + (t if k == axis else 0), 0)
    used = count > 0
    ids = np.full(n - 1, -1)
    ids[used] = np.arange(used.sum())
    points = lo + (np.argwhere(used) + where[used] / count[used][:, None]) * step
    faces = []
    for axis in range(3):
        u, v = [k for k in range(3) if k != axis]
        a = np.moveaxis(inside, axis, 0)
        cut = a[:-1] != a[1:]
        flip = a[:-1]
        i, j, k = np.nonzero(cut[:, 1:-1, 1:-1])
        j, k = j + 1, k + 1
        g = np.moveaxis(ids, axis, 0)
        quad = np.stack([g[i, j - 1, k - 1], g[i, j, k - 1], g[i, j, k], g[i, j - 1, k]], 1)
        turned = flip[i, j, k] ^ (axis == 1)
        quad[~turned] = quad[~turned][:, ::-1]
        faces.append(quad)
    Q = np.concatenate(faces)
    Q = Q[(Q >= 0).all(1)]
    T = np.concatenate([Q[:, [0, 1, 2]], Q[:, [0, 2, 3]]])
    points[np.abs(points[:, 0]) < 1e-6, 0] = 0
    return points, T


def onto(field, P, off=0.0, rounds=6):
    """The nearest places on the skin, or as far out from it."""
    P = np.array(P, float)
    for _ in range(rounds):
        P -= (field(P) - off)[:, None] * slope(field, P)
    return P


def cast(field, O, D, far=0.9, steps=120):
    """Where lines from inside first come out through the skin."""
    O, D = np.broadcast_arrays(np.asarray(O, float), np.asarray(D, float))
    t = np.zeros(len(O))
    out = np.zeros(len(O), bool)
    for _ in range(steps):
        d = field(O + D * t[:, None])
        out |= d > 0
        t += np.where(out, 0, np.maximum(-d * 0.8, 0.0008))
        if out.all() or t.max() > far:
            break
    return O + D * t[:, None]


def sheet(P, closed=False):
    """Triangles over a grid of points (rows, columns, 3)."""
    rows, cols = P.shape[:2]
    i = np.arange(rows * cols).reshape(rows, cols)
    j = np.roll(i, -1, 1) if closed else i[:, 1:]
    i = i if closed else i[:, :-1]
    a, b, c, d = i[:-1], j[:-1], i[1:], j[1:]
    return np.concatenate([np.stack([a, c, b], -1).reshape(-1, 3), np.stack([b, c, d], -1).reshape(-1, 3)])


def outward(P, T, way):
    """Turn the triangles so that they look the way that is given for their corners."""
    n = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    wrong = (n * way[T].sum(1)).sum(1) < 0
    T = T.copy()
    T[wrong] = T[wrong][:, ::-1]
    return T


def turn_out(P, T, N):
    """Turn each triangle the way its corners' normals point."""
    n = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    T = T.copy()
    back = (n * N[T].sum(1)).sum(1) < 0
    T[back] = T[back][:, ::-1]
    return T


def along(P):
    """How far it is along a line of points."""
    return np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])


def frames(line, up=None):
    """Directions along a line of points, out of it and across, the same way all along."""
    t = np.gradient(line, axis=0)
    t /= np.maximum(np.linalg.norm(t, axis=1, keepdims=True), 1e-9)
    if up is None:
        up = np.zeros_like(t)
        first = np.array([0, 1.0, 0]) if abs(t[0, 1]) < 0.9 else np.array([0, 0, 1.0])
        for k in range(len(t)):
            first = first - t[k] * (first @ t[k])
            first /= np.linalg.norm(first)
            up[k] = first
    else:
        up = up - t * (up * t).sum(1, keepdims=True)
        up /= np.maximum(np.linalg.norm(up, axis=1, keepdims=True), 1e-9)
    return t, up, np.cross(t, up)


def tube(line, wide, high, sides=8, up=None, caps=True, chart="", box=(0, 0, 1, 1), long=None, wave=None):
    """A round body along a line, `wide` across and `high` along `up`. `box` is its place on the chart."""
    line = np.asarray(line, float)
    n = len(line)
    wide, high = np.broadcast_to(wide, n), np.broadcast_to(high, n)
    _, up, side = frames(line, up)
    a = np.linspace(0, 2 * np.pi, sides + 1)
    r = np.ones((n, sides + 1)) if wave is None else wave(np.linspace(0, 1, n)[:, None], a[None])
    P = line[:, None] + (np.cos(a)[None, :, None] * side[:, None] * wide[:, None, None] + np.sin(a)[None, :, None] * up[:, None] * high[:, None, None]) * r[..., None]
    way = P - line[:, None]
    s = along(line)
    s = s / (long or s[-1])
    uv = np.stack(np.broadcast_arrays(box[0] + (box[2] - box[0]) * s[:, None], box[1] + (box[3] - box[1]) * (a / (2 * np.pi))[None]), -1)
    P2, way2, uv2 = P.reshape(-1, 3), way.reshape(-1, 3), uv.reshape(-1, 2)
    T = outward(P2, sheet(P), way2)
    N = face_normals(P2, T).reshape(n, sides + 1, 3)
    N[:, 0] = N[:, -1] = N[:, 0] + N[:, -1]
    N = N.reshape(-1, 3)
    N /= np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)
    out = [(P2, T, N, uv2)]
    if caps:
        for row, sign in ((0, -1), (n - 1, 1)):
            t = (line[-1] - line[-2] if sign > 0 else line[0] - line[1])
            t = t / np.linalg.norm(t)
            ring = P[row][:-1]
            Q = np.concatenate([[line[row]], ring])
            k = np.arange(sides)
            F = outward(Q, np.stack([np.zeros(sides, int), 1 + k, 1 + (k + 1) % sides], 1), np.tile(t, (len(Q), 1)))
            out.append((Q, F, np.tile(t, (len(Q), 1)), np.tile(uv[row, 0], (len(Q), 1))))
    base = np.cumsum([0] + [len(o[0]) for o in out])
    return Mesh(np.concatenate([o[0] for o in out]), np.concatenate([o[1] + b for o, b in zip(out, base)]), np.concatenate([o[2] for o in out]), chart, np.concatenate([o[3] for o in out]))


def strap(line, out, wide, thick, chart="leather", closed=False, repeat=0.5, row=(0.0, 1.0)):
    """A flat band that lies on something. Its under side is never seen and is left out."""
    line, out = np.asarray(line, float), np.asarray(out, float)
    if closed:
        line, out = np.concatenate([line, line[:1]]), np.concatenate([out, out[:1]])
    t = np.gradient(line, axis=0)
    if closed:
        t[0] = t[-1] = t[0] + t[-1]
    t /= np.linalg.norm(t, axis=1, keepdims=True)
    side = np.cross(t, out)
    side /= np.linalg.norm(side, axis=1, keepdims=True)
    out = np.cross(side, t)
    w, h = np.broadcast_to(wide, len(line))[:, None] / 2, np.broadcast_to(thick, len(line))[:, None]
    low = 0.35
    rows = [line - side * w - out * h * low, line - side * w + out * h * 0.8, line - side * w * 0.8 + out * h, line + side * w * 0.8 + out * h, line + side * w + out * h * 0.8, line + side * w - out * h * low]
    P = np.stack(rows, 1)
    s = along(line) / repeat
    # To and fro along the picture, for it does not repeat.
    u = np.abs((s + 1) % 2 - 1)
    v = row[0] + (row[1] - row[0]) * np.array([0.02, 0.06, 0.12, 0.88, 0.94, 0.98])
    uv = np.stack(np.broadcast_arrays(u[:, None], v[None]), -1)
    way = np.stack([-side - out * 0.2, -side + out, out, out, side + out, side - out * 0.2], 1)
    P2, way2 = P.reshape(-1, 3), way.reshape(-1, 3)
    T = outward(P2, sheet(P), way2)
    N = way2 / np.linalg.norm(way2, axis=1, keepdims=True)
    return Mesh(P2, T, N, chart, uv.reshape(-1, 2))


def spread(knots, n):
    """A smooth line through a few places, with even steps."""
    knots = np.asarray(knots, float)
    s = along(knots)
    from shapes import curve

    q = np.linspace(0, s[-1], 200)
    fine = np.stack([curve(s, knots[:, k])(q) for k in range(3)], 1)
    f = along(fine)
    return np.stack([np.interp(np.linspace(0, f[-1], n), f, fine[:, k]) for k in range(3)], 1)


def dice(cell, seed):
    """Numbers from 0 to 1 that go with a cell of a grid."""
    h = np.full(len(cell), (seed * 7919 + 13) & 0x7FFFFFFF, np.int64)
    for d in range(cell.shape[1]):
        h = (h * 1103515245 + cell[:, d] * (374761393, 668265263, 2147483647)[d % 3] + 12345) & 0x7FFFFFFF
        h ^= h >> 13
        h = (h * 1274126177) & 0x7FFFFFFF
        h ^= h >> 11
    return (h & 0xFFFF) / 65535


def noise(x, seed=0):
    """Smooth noise without squares in it, in one to three dimensions, from -1 to 1."""
    x = np.atleast_2d(np.asarray(x, float))
    dims = x.shape[1]
    base = np.floor(x).astype(np.int64)
    f = x - base
    g = f * f * f * (f * (f * 6 - 15) + 10)
    total = np.zeros(len(x))
    for corner in range(2**dims):
        bits = np.array([(corner >> d) & 1 for d in range(dims)])
        cell = base + bits
        weight = np.prod(np.where(bits, g, 1 - g), axis=1)
        a = 2 * np.pi * dice(cell, seed)
        way = f - bits
        if dims == 1:
            slope_ = np.cos(a) * way[:, 0] * 1.5
        elif dims == 2:
            slope_ = np.cos(a) * way[:, 0] + np.sin(a) * way[:, 1]
        else:
            up = 2 * dice(cell, seed + 101) - 1
            out = np.sqrt(1 - up * up)
            slope_ = out * np.cos(a) * way[:, 0] + up * way[:, 1] + out * np.sin(a) * way[:, 2]
        total += weight * slope_
    return np.clip(total * (1.45 if dims < 3 else 1.6), -1, 1)


def spots(x, seed=0):
    """How far it is to the middle of the nearest of many scattered spots, about 0 to 1."""
    base = np.floor(x).astype(np.int64)
    best = np.full(len(x), 9.0)
    for i in (-1, 0, 1):
        for j in (-1, 0, 1):
            for k in (-1, 0, 1):
                cell = base + [i, j, k]
                at = cell + 0.15 + 0.7 * np.stack([dice(cell, seed + s) for s in (1, 2, 3)], 1)
                best = np.minimum(best, np.linalg.norm(x - at, axis=1))
    return best


def agree(T, chart, rounds=8):
    """A triangle with two neighbours on another chart goes over to it, so that no scraps are left."""
    edge = np.sort(np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]), 1)
    names, first = np.unique(edge, axis=0, return_inverse=True)
    first = first.reshape(-1)
    owner = np.tile(np.arange(len(T)), 3)
    order = np.argsort(first, kind="stable")
    pairs = [(owner[order[k]], owner[order[k + 1]]) for k in range(len(order) - 1) if first[order[k]] == first[order[k + 1]]]
    beside = [[] for _ in T]
    for a, b in pairs:
        beside[a].append(b)
        beside[b].append(a)
    chart = chart.copy()
    for _ in range(rounds):
        old = chart.copy()
        for t, near in enumerate(beside):
            other = [old[n] for n in near if old[n] != old[t]]
            if len(other) >= 2 and len(set(other)) == 1:
                chart[t] = other[0]
        if (old == chart).all():
            break
    return chart


def cut_up(animal, P, T):
    """The right half of a skin, cut up over the charts of the animal."""
    N = slope(animal.field, P, 0.0025)
    chart = animal.charts(P, T, N)
    uv = animal.places(P)
    corners = []
    out_P, out_uv, out_c = [], [], []
    for name in np.unique(chart):
        mine = T[chart == name]
        at = uv[name][mine]
        if name.endswith("leg"):
            # A triangle that crosses the seam lies between the last of the skin and the edge of its box.
            over = at[:, :, 1].max(1) - at[:, :, 1].min(1) > 0.5
            at[over] += np.where(at[over][:, :, 1:] < 0.5, [0, 1.0], [0, 0.0])
        at = np.clip(at, 0, 1)
        flat = np.column_stack([mine.reshape(-1), np.round(at.reshape(-1, 2) * 1e5)])
        _, first, back = np.unique(flat, axis=0, return_index=True, return_inverse=True)
        base = sum(len(p) for p in out_P)
        out_P.append(mine.reshape(-1)[first])
        out_uv.append(at.reshape(-1, 2)[first])
        out_c.append(np.full(len(first), name, dtype="U10"))
        corners.append(base + back.reshape(-1, 3))
    pick = np.concatenate(out_P)
    return Mesh(P[pick], np.concatenate(corners), N[pick], np.concatenate(out_c), np.concatenate(out_uv), animal.weights(P[pick]))


def fall(field, centre, up, side, start, length, seed, lift, chart, edge=0.10):
    """A coat of hair from a crest down one side: rows of places on the skin, lifted and in locks.

    `centre`, `up` and `side` are given for each step along the crest."""
    n = len(centre)
    angles = np.linspace(start, 1.9, 34)
    way = np.cos(angles)[None, :, None] * up[:, None] + np.sin(angles)[None, :, None] * side[:, None]
    skin_ = cast(field, np.repeat(centre, 34, 0), way.reshape(-1, 3)).reshape(n, 34, 3)
    rows = 10
    q = np.linspace(0, 1, rows)
    P = np.empty((n, rows, 3))
    for i in range(n):
        s = along(skin_[i])
        long = min(length[i], s[-1])
        P[i] = np.stack([np.interp(q * long, s, skin_[i][:, k]) for k in range(3)], 1)
    step = np.arange(n) / n
    I, Q = np.meshgrid(step, q, indexing="ij")
    lock = noise(np.column_stack([(I * n / 4.5 + Q * 0.7).ravel(), Q.ravel() * 1.1]), seed).reshape(n, rows)
    small = noise(np.column_stack([(I * n / 2.0 + Q * 1.1).ravel(), Q.ravel() * 1.6]), seed + 5).reshape(n, rows)
    high = lift * np.interp(q, [0, edge, 0.35, 0.8, 0.97, 1], [-0.3, 0.75, 1.1, 0.9, 0.45, -0.25])[None] * (1 + 0.30 * lock + 0.16 * small)
    ends = np.minimum(np.arange(n), np.arange(n)[::-1]) / 2.0
    high *= np.clip(ends + 0.15, 0, 1)[:, None]
    flat = P.reshape(-1, 3)
    out = slope(field, flat, 0.012)
    flat = flat + out * high.reshape(-1, 1)
    T = outward(flat, sheet(P), out)
    uv = np.stack([I, Q], -1).reshape(-1, 2)
    return Mesh(flat, T, face_normals(flat, T), chart, uv)


def leaf(root, e, f, long, spread_, cup, chart="ear", bow=0.010):
    """An ear: `e` is the way it stands, `f` the way it opens, `spread_` its half breadths from the root to
    the tip and `cup` how far round it closes at the root, in the middle and at the tip."""
    rows, cols = 9, 9
    e, f = np.asarray(e, float), np.asarray(f, float)
    e /= np.linalg.norm(e)
    f -= e * (f @ e)
    f /= np.linalg.norm(f)
    side = np.cross(e, f)
    s = np.linspace(0, 1, rows)
    r = np.interp(s, [0, 0.15, 0.38, 0.65, 0.85, 1], spread_)
    a = np.linspace(-1, 1, cols) * np.interp(s, [0, 0.3, 1], cup)[:, None]
    middle = np.asarray(root) - e * 0.030 + e * (long * s)[:, None] + f * (bow * np.sin(np.pi * s) + 0.006 * s**2)[:, None]
    P = middle[:, None] - f * (r[:, None] * np.cos(a))[..., None] + side * (r[:, None] * np.sin(a))[..., None]
    out = P - middle[:, None]
    out /= np.maximum(np.linalg.norm(out, axis=2, keepdims=True), 1e-9)
    inner = P - out * np.interp(s, [0, 0.8, 1], [0.007, 0.005, 0.0005])[:, None, None]
    parts = []
    for grid, way, u0 in ((P, out, 0.0), (inner, -out, 0.52)):
        Q, W = grid.reshape(-1, 3), way.reshape(-1, 3)
        uv = np.stack(np.broadcast_arrays(s[:, None], u0 + 0.46 * (np.linspace(0, 1, cols))[None]), -1).reshape(-1, 2)
        T = outward(Q, sheet(grid), W)
        parts.append(Mesh(Q, T, face_normals(Q, T), chart, uv))
    # The edge between outside and inside.
    rim_out = np.concatenate([P[:, 0], P[::-1, -1]])
    rim_in = np.concatenate([inner[:, 0], inner[::-1, -1]])
    band = np.stack([rim_out, rim_in], 1)
    way = np.repeat((rim_out - np.concatenate([middle, middle[::-1]]) + f * 0.04)[:, None], 2, 1)
    Q = band.reshape(-1, 3)
    T = outward(Q, sheet(band), way.reshape(-1, 3))
    parts.append(Mesh(Q, T, way.reshape(-1, 3) / np.linalg.norm(way.reshape(-1, 3), axis=1, keepdims=True), chart, np.tile([0.5, 0.49], (len(Q), 1))))
    for m in parts:
        m.up = np.clip((m.P - np.asarray(root)) @ e / 0.03, 0, 1)
    return parts


__all__ = ["Mesh", "nets", "onto", "cast", "sheet", "outward", "along", "frames", "tube", "strap", "spread", "noise", "spots", "face_normals", "smoothstep", "agree", "cut_up", "fall", "leaf"]
