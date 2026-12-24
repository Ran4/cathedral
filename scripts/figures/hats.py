"""The four coverings of the city, cut for the one skull every covered head takes above the brow."""

import numpy as np

from field import Head, cast, curve, ellipsoid, gradient, smoothstep, union
from surface import AXIS_F, CORE, Mesh, face_normals, grid, orient

# The hatter's block: the broadest faces of the town under the shared skull, and their hair.
WIDEST = [Head(k, covered=True) for k in (7, 14, 18)]


def block(P, out=0.0):
    d = np.min([h.plain(P) for h in WIDEST], axis=0)
    return d - (1.4 + 3.2 * smoothstep(38, 22, P[:, 1]) * smoothstep(40, 0, P[:, 2])) - out


def loop(points, n):
    """A closed, mirrored curve through points given from the middle of the front to the middle of the back."""
    p = np.array(points, float)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    c = [curve(s, p[:, k]) for k in range(3)]
    t = np.linspace(0, s[-1], n // 2 + 1)
    half = np.stack([f(t) for f in c], 1)
    return np.concatenate([half, half[-2:0:-1] * [-1, 1, 1]])


def cap(field, edge, pole, rows, ease=1.0):
    """Cloth from an edge up to a pole, laid on the field as seen from the core."""
    a = edge - CORE
    a /= np.linalg.norm(a, axis=1, keepdims=True)
    b = np.asarray(pole, float)
    b /= np.linalg.norm(b)
    angle = np.arccos(np.clip(a @ b, -1, 1))
    P = []
    for k in range(rows):
        t = (k / rows) ** ease
        d = (np.sin((1 - t) * angle)[:, None] * a + np.sin(t * angle)[:, None] * b) / np.sin(angle)[:, None]
        P.append(CORE + d * cast(field, np.tile(CORE, (len(d), 1)), d, 230, 5, 80)[:, None])
    tip = P[-1].mean(0) + b * 0.8
    n = len(edge)
    V = np.concatenate(P + [tip[None]])
    T = grid(rows, n, wrap=True)
    last = (rows - 1) * n
    T = np.concatenate([T, [[last + i, rows * n, last + (i + 1) % n] for i in range(n)]])
    return V, T


def finish(V, T, tile=0.35):
    # A sheet is turned as a whole: piece by piece its folds would come out inside out.
    n = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
    if (n * (V[T].mean(1) - CORE)).sum() < 0:
        T = T[:, ::-1]
    N = face_normals(V, T)
    # The weave runs round and up, in metres, like all other cloth.
    around = np.arctan2(V[:, 0], V[:, 2])
    uv = np.column_stack([around * 0.09 / tile, -V[:, 1] / 1000 / tile])
    return Mesh(V, T, N, uv)


def hem(V, n, field, turn=2.2):
    """Fold the edge in under itself, so that cloth has a thickness."""
    N = gradient(field, V[:n], 0.6)
    inner = V[:n] - N * turn + (V[n : 2 * n] - V[:n]) * 0.12
    return np.concatenate([V[:n], inner]), grid(2, n, wrap=True)


def outward(V, T):
    """One sheet from the under side over the edge to the crown: turn it as a whole, not in pieces."""
    crown = V[T].mean(1)[:, 1] > np.percentile(V[:, 1], 80)
    n = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
    return T if n[crown][:, 1].sum() > 0 else T[:, ::-1]


def coif():
    """Linen, close to the head and over the ears, with its strings hanging loose."""
    def field(P):
        x, y, f = P.T
        a = np.arctan2(np.abs(x), f)
        ears = 4.5 * np.exp(-(((a - 1.75) / 0.42) ** 2) - ((y + 22) / 34) ** 2)
        tuck = 0.8 * np.sin(np.arctan2(x, y - 20) * 17) * smoothstep(20, -60, f) * smoothstep(-70, 20, y)
        seam = 0.9 * np.exp(-((x / 3.0) ** 2)) * smoothstep(70, 95, y)
        return block(P, 4.2 + 3.0 * smoothstep(60, 95, y)) - ears - tuck - seam

    edge = loop([(0, 56, 95), (30, 54, 90), (54, 44, 66), (68, 22, 38), (73, -12, 20), (70, -46, 10), (60, -72, 2),
                 (56, -80, -22), (40, -82, -52), (0, -82, -66)], 36)
    V, T = cap(field, edge, (0, 0.92, -0.45), 7, 0.9)
    H, HT = hem(V, len(edge), field)
    parts = [finish(V, T), finish(H, HT)]
    for s in (-1, 1):
        k = np.linspace(0, 1, 7)
        mid = np.stack([s * (61 - 5 * k + 3 * np.sin(k * 5)), -70 - 62 * k, 6 + 16 * k - 9 * k * k], 1)
        wide = np.stack([0 * k, 0 * k + 1.5, 0 * k + 4.5 - k], 1)
        ribbon = np.concatenate([mid - wide, mid + wide])
        Tn = grid(2, 7)
        N = np.tile([s * 1.0, 0, 0.35], (14, 1))
        m = Mesh(ribbon, orient(ribbon, Tn, N), N / np.linalg.norm(N[0]), np.column_stack([np.repeat([0, 0.03], 7), np.tile(k * 0.2, 2)]))
        parts.append(m)
    return Mesh.join(parts)


def hood():
    """A wool hood drawn round the face, slack behind, its folds lying round the neck."""
    def field(P):
        x, y, f = P.T
        d = union(block(P, 9.0), ellipsoid(P, (0, 6, -58), (62, 72, 62)), 30)
        d = union(d, ellipsoid(P, (0, 78, -70), (28, 26, 42)), 34)  # the slack point
        # Two soft folds where it gathers round the neck.
        a = np.arctan2(x, f + 15)
        for level, thick in ((-122, 9), (-146, 13)):
            lie = level - 6 * smoothstep(-40, 50, f) + 3 * np.sin(a * 3 + level)
            d = d - thick * np.exp(-(((y - lie) / 11) ** 2))
        turn = np.arctan2(x, y + 30)
        slack = smoothstep(50, -30, f)
        return d - (1.8 * np.sin(turn * 8 + f * 0.05) + 1.2 * np.sin(turn * 5 - f * 0.09)) * slack

    # Row by row from the collar up; each runs from one side of the face round to the other.
    rows = [(-160, 0), (-150, 0), (-140, 0), (-130, 0), (-122, 0.30), (-110, 0.62), (-90, 0.90), (-65, 1.04), (-38, 1.12),
            (-10, 1.12), (18, 1.05), (40, 0.92), (58, 0.70), (70, 0.40), (77, 0.0)]
    n = 27
    t = np.linspace(0, 1, n)
    P = []
    for y, gap in rows:
        a = gap + t * (2 * np.pi - 2 * gap)
        D = np.column_stack([np.sin(a), np.zeros(n), np.cos(a)])
        O = np.column_stack([np.zeros(n), np.full(n, float(y)), np.full(n, AXIS_F - 10.0 * float(smoothstep(-60, -140, y)))])
        P.append(O + D * cast(field, O, D, 200, 5, 80)[:, None])
    a = t * 2 * np.pi
    for lift in (0.76, 0.95, 1.18, 1.40):
        D = np.column_stack([np.cos(lift) * np.sin(a), np.full(n, np.sin(lift)), np.cos(lift) * np.cos(a)])
        O = np.tile([0, 20.0, AXIS_F], (n, 1))
        P.append(O + D * cast(field, O, D, 200, 5, 80)[:, None])
    tip = P[-1].mean(0) + [0, 0.8, 0]
    V = np.concatenate(P + [tip[None]])
    m = len(P)
    T = np.concatenate([grid(m, n), [[(m - 1) * n + i, m * n, (m - 1) * n + i + 1] for i in range(n - 1)]])
    parts = [finish(V, T)]
    # The rolled edge round the face.
    open_rows = [k for k, (_, gap) in enumerate(rows) if gap > 0]
    ids = [open_rows[0] * n - n] + [k * n for k in open_rows] + [(open_rows[-1] + 1) * n]
    ids += [k * n + n - 1 for k in reversed(open_rows)]
    edge = V[ids]
    N = gradient(field, edge, 0.6)
    inner = edge - N * 7 + np.array([0, 0, -3.0])
    k = len(ids)
    parts.append(finish(np.concatenate([edge, inner]), grid(2, k, wrap=True)))
    parts[-1].N = np.concatenate([N, N]) * 0.5 + [0, 0, 0.8]
    parts[-1].N /= np.linalg.norm(parts[-1].N, axis=1, keepdims=True)
    return Mesh.join(parts)


def brimmed():
    """Felt, pulled down and worn soft: a low crown and a brim that no longer lies flat."""
    turn = np.linspace(0, 2 * np.pi, 37)[:-1]
    low = 58.0
    ring = np.stack([np.sin(turn), 0 * turn, np.cos(turn)], 1)
    base = lambda P: block(P, 5.0)
    O = np.tile([0, low, -4.0], (36, 1))
    r = cast(base, O, ring, 150, 20, 60)
    rows = [(1.0, 0), (1.01, 8), (0.99, 22), (0.93, 38), (0.80, 51), (0.58, 59), (0.30, 61)]
    crown = [O + ring * (r * k)[:, None] + np.column_stack([0 * turn, h - 5 * (k < 0.7) * np.cos(turn) ** 2, 0 * turn]) for k, h in rows]
    wide = 62 + 8 * np.sin(turn) ** 2 - 6 * np.cos(turn)
    drop = 3 * np.cos(turn * 2 + 0.6) + 2.5 * np.sin(turn * 3 + 1) - 4
    brim = [O + ring * (r + wide * k)[:, None] + np.column_stack([0 * turn, drop * k**1.5 - 5 * np.sin(k * np.pi) + 4 * k**6, 0 * turn]) for k in (1.0, 0.97, 0.66, 0.33, 0.06)]
    under = [O + ring * (r + wide * k)[:, None] + np.column_stack([0 * turn, drop * k**1.5 - 5 * np.sin(k * np.pi) + 4 * k**6 - 3.4, 0 * turn]) for k in (0.0, 0.4, 0.75, 0.97)]
    V = np.concatenate(under + brim + crown + [[[0, low + 58, -4.0]]])
    n = len(under) + len(brim) + len(crown)
    T = grid(n, 36, wrap=True)
    last = (n - 1) * 36
    T = np.concatenate([T, [[last + i, n * 36, last + (i + 1) % 36] for i in range(36)]])
    T = outward(V, T)
    tilt = np.radians(-5)
    c, s = np.cos(tilt), np.sin(tilt)
    y, f = V[:, 1] - low, V[:, 2] + 4
    V = np.column_stack([V[:, 0], low + c * y + s * f, -4 - s * y + c * f])
    return Mesh(V, T, face_normals(V, T), np.column_stack([np.append(np.tile(turn, n), 0) * 0.3, np.append(np.repeat(np.arange(n), 36), n) * 0.08]))


def kettle():
    """The watch's iron hat: a beaten bowl with a ridge, and a brim to shed blows and rain."""
    turn = np.linspace(0, 2 * np.pi, 33)[:-1]
    ring = np.stack([np.sin(turn), 0 * turn, np.cos(turn)], 1)
    a = np.array([85.0, 1, 104.0])
    bowl = [(1.0, 0), (1.0, 14), (0.95, 36), (0.83, 56), (0.62, 72), (0.33, 81)]
    low = np.array([0, 48.0, -4])
    ridge = 4.0 * np.exp(-((np.sin(turn) / 0.16) ** 2))
    rows = [low + ring * a * [k, 0, k] + np.column_stack([0 * turn, h + ridge * (h > 5), 0 * turn]) for k, h in bowl]
    slope = lambda k: low + ring * (a + [46 * k, 0, 42 * k]) * [1, 0, 1] + np.array([0, -20 * k - 3 * np.sin(np.pi * k), 0])
    brim = [slope(1.0), slope(0.95) + [0, 1.6, 0], slope(0.5) + [0, 1.6, 0], slope(0.08) + [0, 1.6, 0]]
    under = [slope(0.0) - [0, 1, 0], slope(0.5) - [0, 1, 0], slope(0.97) - [0, 1.2, 0]]
    V = np.concatenate(under + brim + rows + [[[0, 48 + 87, -4.0]]])
    n = len(under) + len(brim) + len(rows)
    T = grid(n, 32, wrap=True)
    last = (n - 1) * 32
    T = np.concatenate([T, [[last + i, n * 32, last + (i + 1) % 32] for i in range(32)]])
    T = outward(V, T)
    return Mesh(V, T, face_normals(V, T), np.column_stack([np.append(np.tile(turn, n), 0) * 0.3, np.append(np.repeat(np.arange(n), 32), n) * 0.08]))


def kerchief():
    """A woman's linen: a square laid over the head, crossed under the chin and thrown back over the shoulders."""
    n = 35
    levels = np.arange(-184.0, 78.0, 4.0)
    turn = np.linspace(0, 2 * np.pi, 73)[:-1]
    D = np.column_stack([np.sin(turn), 0 * turn, np.cos(turn)])
    # How far out the broadest heads and their hair stand, level by level.
    solid = np.array([
        cast(lambda P: union(block(P, 4.5), ellipsoid(P, (0, -4, -64), (50, 54, 44)), 26), np.tile([0, y, AXIS_F - 6.0], (72, 1)), D, 200, 5, 60)
        for y in levels
    ])
    # Linen bridges what is hollow: from every point that holds it, it falls inwards only slowly.
    gap = levels[:, None] - levels[None]  # how far the row lies over each other row
    droop = np.where(gap <= 0, 0.36 * -gap, 1.6 * gap)
    cloth = np.max(solid[None] - droop[..., None], axis=1)
    k = np.exp(-0.5 * (gap / 7.0) ** 2)
    cloth = (k / k.sum(1, keepdims=True)) @ cloth
    wide = np.exp(-0.5 * (np.arange(-6, 7) / 1.6) ** 2)
    cloth = sum(w * np.roll(cloth, s, 1) for w, s in zip(wide / wide.sum(), range(-6, 7)))

    def reach(a, y):
        """The cloth in a direction and at a height, folds and all."""
        side = np.abs((a + np.pi) % (2 * np.pi) - np.pi)
        j = np.interp(y, levels, np.arange(len(levels)))
        j0 = np.minimum(j.astype(int), len(levels) - 2)
        q = (a % (2 * np.pi)) / (2 * np.pi) * 72
        q0 = q.astype(int) % 72
        row = lambda r: cloth[r, q0] * (1 - q % 1) + cloth[r, (q0 + 1) % 72] * (q % 1)
        r = row(j0) * (1 - (j - j0)) + row(j0 + 1) * (j - j0)
        # Folds run from the temples down to where the ends cross, then lie round the neck.
        drawn = np.sin(side * 6.5 - y * 0.05 + 0.6 * np.sin(y * 0.028)) + 0.5 * np.sin(side * 12 - y * 0.034 + 1.2)
        r = r + 2.6 * drawn * smoothstep(0.80, 1.6, side) * smoothstep(48, -30, y) * smoothstep(-128, -96, y)
        s = (a + np.pi) % (2 * np.pi) - np.pi
        for level, thick, slant in ((-117, 6.0, 9), (-137, 9.0, -7), (-158, 8.0, 5)):
            lie = level + slant * np.sin(s + 0.4) + 5 * np.sin(s * 2 + level) - 8 * np.cos(s / 2) ** 2
            r = r + thick * np.exp(-(((y - lie) / 8.5) ** 2))
        # Below them it spreads over the shoulders.
        return r + smoothstep(-128, -184, y) * (16 + 3.0 * np.sin(s * 8 + 1.0) + 2 * np.sin(s * 13))

    rows = [(-182, 0), (-173, 0), (-165, 0), (-157, 0), (-149, 0), (-141, 0), (-133, 0), (-125, 0), (-117, 0.34), (-107, 0.62), (-92, 0.82),
            (-70, 0.95), (-46, 1.01), (-20, 1.03), (6, 1.00), (28, 0.90), (46, 0.72), (59, 0.48), (66, 0.26), (69, 0.0)]
    t = np.linspace(0, 1, n)
    P = []
    for y, open_ in rows:
        a = open_ + t * (2 * np.pi - 2 * open_)
        level = np.full(n, float(y))
        r = reach(a, level)
        level = level - 20 * float(smoothstep(-150, -182, y)) * ((1 - np.cos(a)) / 2) ** 3  # a corner behind
        P.append(np.column_stack([r * np.sin(a), level, AXIS_F - 6.0 + r * np.cos(a)]))

    def crown(P):
        x, y, f = P.T
        return block(P, 5.2) - 0.7 * np.exp(-((x / 2.6) ** 2)) * smoothstep(66, 92, y)

    a = t * 2 * np.pi
    for lift in (0.70, 0.88, 1.08, 1.30, 1.45):
        D = np.column_stack([np.cos(lift) * np.sin(a), np.full(n, np.sin(lift)), np.cos(lift) * np.cos(a)])
        P.append(np.array([0, 20.0, AXIS_F]) + D * cast(crown, np.tile([0, 20.0, AXIS_F], (n, 1)), D, 200, 5, 80)[:, None])
    tip = P[-1].mean(0) + [0, 0.5, 0]
    V = np.concatenate(P + [tip[None]])
    m = len(P)
    T = np.concatenate([grid(m, n), [[(m - 1) * n + i, m * n, (m - 1) * n + i + 1] for i in range(n - 1)]])
    parts = [finish(V, T)]
    # The first and the last column are one seam under the chin: shade them as one.
    N = parts[0].N[: m * n].reshape(m, n, 3)
    shut = [k for k, (_, open_) in enumerate(rows) if open_ == 0] + list(range(len(rows), m))
    N[shut, 0] = N[shut, -1] = (N[shut, 0] + N[shut, -1]) / np.linalg.norm(N[shut, 0] + N[shut, -1], axis=1, keepdims=True)
    # The edge turned in, round the face and along the hem.
    open_rows = [k for k, (_, open_) in enumerate(rows) if open_ > 0]
    face = [open_rows[0] * n - n] + [k * n for k in open_rows] + [(open_rows[-1] + 1) * n] + [k * n + n - 1 for k in reversed(open_rows)]
    for ids, turned, up in ((face, 9.0, 0.0), (list(range(n - 1)), 5.0, 5.0)):
        edge = V[ids]
        inner = edge.copy()
        out = np.hypot(edge[:, 0], edge[:, 2] - AXIS_F)
        inner[:, [0, 2]] = [0, AXIS_F] + (edge[:, [0, 2]] - [0, AXIS_F]) * (1 - turned / out)[:, None]
        inner[:, 1] += up
        parts.append(finish(np.concatenate([edge, inner]), grid(2, len(ids), wrap=True)))
    return Mesh.join(parts)


HATS = dict(hood=hood, coif=coif, brim=brimmed, kettle=kettle, kerchief=kerchief)
