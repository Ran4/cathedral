"""The four coverings of the city, cut for the one skull every covered head takes above the brow."""

import numpy as np

from clothes import trunk
from field import Head, capsule, cast, curve, ellipsoid, gradient, smoothstep, union
from surface import AXIS_F, CORE, Mesh, face_normals, grid, orient

# The hatter's block: the broadest faces of the town under the shared skull, and their hair.
WIDEST = [Head(k, covered=True) for k in (7, 14, 18)]


def block(P, out=0.0):
    d = np.min([h.plain(P) for h in WIDEST], axis=0)
    return d - (1.4 + 3.2 * smoothstep(38, 22, P[:, 1]) * smoothstep(40, 0, P[:, 2])) - out


def hollows(mesh, reach=26.0):
    """How much of its sky the cloth itself takes from each vertex: the shade in folds and under edges."""
    dark = np.zeros(len(mesh.P))
    a, b, c = mesh.P[mesh.T[:, 0]], mesh.P[mesh.T[:, 1]], mesh.P[mesh.T[:, 2]]
    centre, size = (a + b + c) / 3, np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2
    for k in range(0, len(mesh.P), 256):
        way = centre[None] - mesh.P[k : k + 256, None]
        far = np.maximum(np.linalg.norm(way, axis=2), 2.5)
        up = np.einsum("ijk,ik->ij", way, mesh.N[k : k + 256]) / far
        dark[k : k + 256] = (np.maximum(up - 0.08, 0) * size * smoothstep(reach, reach * 0.5, far) / far**2).sum(1)
    return np.clip(dark * 0.42, 0, 0.6)


def simpler(mesh, triangles):
    """The same hat for those who stand far off, by Blender's own hand."""
    import bpy

    P, back = np.unique(np.round(mesh.P, 2), axis=0, return_inverse=True)
    T = back.reshape(-1)[mesh.T]
    T = T[(T[:, 0] != T[:, 1]) & (T[:, 1] != T[:, 2]) & (T[:, 2] != T[:, 0])]
    data = bpy.data.meshes.new("hat")
    data.from_pydata(P.tolist(), [], T.tolist())
    thing = bpy.data.objects.new("hat", data)
    bpy.context.scene.collection.objects.link(thing)
    less = thing.modifiers.new("less", "DECIMATE")
    less.ratio = triangles / len(T)
    less.use_collapse_triangulate = True
    done = thing.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
    V = np.array([v.co for v in done.vertices])
    F = np.array([p.vertices for p in done.polygons])
    bpy.data.objects.remove(thing)
    # Everything else a corner has comes from the nearest of the old ones that faces the same way.
    n = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]])
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
    corner = V[F].reshape(-1, 3)
    apart = np.linalg.norm(corner[:, None] - mesh.P[None], axis=2) + 9.0 * (1 - np.repeat(n, 3, 0) @ mesh.N.T)
    source = np.argmin(apart, axis=1)
    keys, first, at = np.unique(np.column_stack([F.reshape(-1), source]), axis=0, return_index=True, return_inverse=True)
    old = source[first]
    return Mesh(corner[first] + mesh.N[old] * 1.2, at.reshape(-1, 3), mesh.N[old], mesh.uv[old], mesh.move[old])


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
        # Sewn on inside the edge, a little over its lowest point.
        mid = np.stack([s * (66 - 9 * k + 3 * np.sin(k * 5)), -46 - 84 * k, 4 + 16 * k - 9 * k * k], 1)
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


def folds(across, up, lines):
    """Folds lying along lines in the unrolled cloth, millimetres round and up: each a rounded ridge
    with a hollow on one side, rising and dying out along its way."""
    out = np.zeros(np.broadcast(across, up).shape)
    for line, wide, high in lines:
        line = np.asarray(line, float)
        steps = np.diff(line, axis=0)
        long = np.linalg.norm(steps, axis=1)
        start = np.concatenate([[0], np.cumsum(long)])
        best, side, along = np.full(out.shape, 1e9), np.zeros(out.shape), np.zeros(out.shape)
        for a, d, l, s in zip(line, steps, long, start):
            t = np.clip(((across - a[0]) * d[0] + (up - a[1]) * d[1]) / l**2, 0, 1)
            x, y = across - a[0] - t * d[0], up - a[1] - t * d[1]
            r = np.hypot(x, y)
            near = r < best
            best = np.where(near, r, best)
            side = np.where(near, np.sign(d[0] * y - d[1] * x), side)
            along = np.where(near, (s + t * l) / start[-1], along)
        q = best * side / wide
        out += high * np.sin(np.pi * np.clip(along, 0.02, 0.98)) ** 0.6 * (np.exp(-(q**2)) - 0.6 * np.exp(-((q - 1.8) ** 2)))
    return out


def beside(P, edge):
    """How far each point lies from an edge, a closed curve through points."""
    k = np.linspace(0, 1, 5)[:-1, None]
    dense = np.concatenate([a + (b - a) * k for a, b in zip(edge, np.roll(edge, -1, 0))])
    return np.min(np.linalg.norm(P[:, None] - dense[None], axis=2), axis=1)


def knotted():
    """A woman's linen tied at the nape: a band folded back over the brow, and folds that run in to the knot."""
    knot = np.array([0, -60.0, -104.0])
    way = (knot - CORE) / np.linalg.norm(knot - CORE)
    r = np.random.default_rng(11)
    # Each fold: which way it leaves the knot (0 is up over the crown), how far it reaches, width and height.
    turns = np.array([-2.35, -2.0, -1.62, -1.3, -0.98, -0.62, -0.25, 0.12, 0.5, 0.86, 1.22, 1.55, 1.9, 2.3])
    pleats = [(a + r.uniform(-0.08, 0.08), r.uniform(1.3, 2.2), r.uniform(6, 9), r.uniform(5.0, 8.0)) for a in turns]

    def plain(P):
        d = union(block(P, 4.0), ellipsoid(P, (0, 2, -68), (58, 56, 48)), 28)
        # Drawn close under the ears, where the broadest cheeks would hold it off a lean one.
        x, y, f = P.T
        return d + 13.0 * smoothstep(16, -30, y) * smoothstep(-74, -24, f)

    def field(P):
        u = (P - CORE) / np.maximum(np.linalg.norm(P - CORE, axis=1, keepdims=True), 1e-9)
        far = np.arccos(np.clip(u @ way, -1, 1))
        side = np.arctan2(u[:, 0], u[:, 1] - (u @ way) * way[1])
        lift = np.zeros(len(P))
        for turn, reach, wide, high in pleats:
            q = np.sin(np.minimum(far, 1.6)) * ((side - turn + np.pi) % (2 * np.pi) - np.pi) * 100 / wide
            lift += high * smoothstep(reach + 0.35, reach - 0.35, far) * smoothstep(0.05, 0.3, far) * (np.exp(-(q**2)) - 0.55 * np.exp(-((q - 1.7) ** 2)))
        lift *= 1 - 0.85 * smoothstep(20, -24, P[:, 1]) * smoothstep(-74, -30, P[:, 2])
        # It is drawn in just before the knot.
        return plain(P) - lift - 5 * np.exp(-((far / 0.22) ** 2))

    n = 60
    edge = loop([(0, 58, 97), (30, 55, 92), (54, 45, 68), (70, 22, 40), (76, -6, 10), (73, -32, -16), (58, -56, -48), (32, -70, -76), (0, -76, -90)], n)
    pole = np.array([0, 0.90, -0.10])
    a = edge - CORE
    a /= np.linalg.norm(a, axis=1, keepdims=True)
    b = pole / np.linalg.norm(pole)
    angle = np.arccos(np.clip(a @ b, -1, 1))
    band = smoothstep(-40, -5, edge[:, 2])
    P = []
    for t in (0, 0.02, 0.15, 0.18, 0.26, 0.36, 0.47, 0.59, 0.71, 0.83, 0.93):
        D = (np.sin((1 - t) * angle)[:, None] * a + np.sin(t * angle)[:, None] * b) / np.sin(angle)[:, None]
        Q = CORE + D * cast(field, np.tile(CORE, (n, 1)), D, 230, 5, 80)[:, None]
        P.append(Q)
    from_edge = beside(np.concatenate(P), P[0]).reshape(len(P), n)
    P = [Q + 3.8 * (smoothstep(24, 19, d) * band)[:, None] * gradient(field, Q, 0.6) for Q, d in zip(P, from_edge)]
    V = np.concatenate(P + [(P[-1].mean(0) + b * 0.8)[None]])
    m = len(P)
    T = np.concatenate([grid(m, n, wrap=True), [[(m - 1) * n + i, m * n, (m - 1) * n + (i + 1) % n] for i in range(n)]])
    H, HT = hem(V, n, field, 9.0)
    parts = [finish(V, T), finish(H, HT)]

    knot = CORE + way * (cast(field, CORE[None], way[None], 230, 5, 80)[0] + 5)

    # The knot itself, two turns of cloth across each other, and the ends.
    def lump(at, size, tilt):
        A, B = np.meshgrid(np.linspace(0, 2 * np.pi, 13), np.linspace(0, np.pi, 7))
        r = 1 + 0.10 * np.sin(A * 3 + B * 2)
        Q = np.stack([np.cos(B), np.sin(B) * np.cos(A) * r, np.sin(B) * np.sin(A) * r], -1) * size
        c, s = np.cos(tilt), np.sin(tilt)
        Q = np.stack([c * Q[..., 0] - s * Q[..., 1], s * Q[..., 0] + c * Q[..., 1], Q[..., 2]], -1) + at
        V = Q.reshape(-1, 3)
        T = grid(7, 13)
        N = face_normals(V, T)
        if (N * (V - at)).sum() < 0:
            T, N = T[:, ::-1], -N
        return Mesh(V, T, N, V[:, :2] / 350)

    parts += [lump(knot, (21, 11, 10), 0.35), lump(knot + [1, -3, -3], (10, 15, 10), 0.2)]
    for side, long in ((1, 104), (-1, 78)):
        k = np.linspace(0, 1, 7)
        mid = knot + np.stack([side * (5 + 25 * k**0.8), -4 - long * k, 5 - 9 * np.sin(k * 2.6) + 10 * k], 1)
        c = np.linspace(-1, 1, 5)
        half = (8 + 15 * k)[:, None]
        Q = mid[:, None] + np.stack([half * c, 5 * k[:, None] * c * side, -7 * (1 - 0.5 * k[:, None]) * np.cos(c * 4.2)], -1)
        Q[-1, :, 1] -= 9 * c * side
        V, T = Q.reshape(-1, 3), grid(7, 5)
        N = face_normals(V, T)
        if N[:, 2].sum() > 0:
            T, N = T[:, ::-1], -N
        uv = np.column_stack([np.tile(c * 0.03, 7), np.repeat(k * 0.3, 5)])
        parts += [Mesh(V, T, N, uv), Mesh(V - N * 1.2, T[:, ::-1], -N, uv)]
    return Mesh.join(parts)


# From a hat's coordinates to those of the body it is worn on, at rest: a woman's (body.rs).
WOMAN = np.array([0.97 / 0.94, 1.0, 0.97 / 0.94])


def on_body(P):
    return P * WOMAN + [0, 689.0, 3.0 * WOMAN[2]]


def wrapped():
    """The same linen drawn loosely under the chin, one end thrown over the shoulder and down the back.

    What lies on the shoulders stays there when the head turns: `move` says how much of the way.
    """
    def field(P):
        x, y, f = P.T
        head = union(block(P, 9.0), ellipsoid(P, (0, -34, -20), (88, 92, 80)), 30)
        head = union(head, ellipsoid(P, (0, -6, -62), (62, 62, 54)), 30)
        throat = capsule(P, (0, -100, -12), (0, -175, -14), 74, 84)
        S = on_body(np.column_stack([np.abs(x), y, f]))
        chest = trunk(S, False)
        chest = union(chest, capsule(S, (143, 455, 0), (150, 300, 0), 50, 58), 40)
        # Clear of the short cape that some of them wear.
        return union(union(head, throat, 34), chest - 26 - 7 * smoothstep(-40, -90, f), 50)

    r = np.random.default_rng(5)
    lines = []
    for side in (1, -1):
        for line, wide, high in (
            ([(88, 62), (112, 5), (104, -70), (52, -135)], 9, 5.0),
            ([(118, 78), (146, 10), (140, -80), (84, -158)], 10, 6.5),
            ([(150, 70), (182, 0), (184, -85), (140, -170)], 11, 6.5),
            ([(196, 60), (222, -30), (226, -110), (196, -190)], 11, 6.0),
            ([(240, 30), (252, -50), (250, -150)], 10, 5.0),
            ([(120, -62), (96, -112), (40, -150)], 7, 4.5),
            ([(170, -70), (150, -130), (96, -180)], 8, 4.5),
        ):
            line = np.array(line, float) + r.normal(0, 5, (len(line), 2))
            lines.append((line * [side, 1], wide, high * r.uniform(1.1, 1.6)))

    def relief(P):
        a = np.arctan2(P[:, 0], P[:, 2] - AXIS_F)
        lie = smoothstep(-150, -215, P[:, 1])
        loose = 4.5 * np.sin(a * 7 + 0.8 * np.sin(a * 3 + 1)) + 3.0 * np.sin(a * 12 + 2)
        return folds(a * 85, P[:, 1], lines) * (1 - 0.6 * lie) + loose * lie

    n = 43
    # From the edge round to the edge, closer together where the band is folded back.
    t = np.concatenate([[0, 0.006, 0.034, 0.042], np.linspace(0.07, 0.93, n - 8), [0.958, 0.966, 0.994, 1]])
    rows = [(98, 0.0), (92.5, 0.0), (88, 0.0), (73, 0.0), (70.5, 0.20), (64, 0.45), (52, 0.70), (36, 0.86), (14, 0.96), (-12, 1.00), (-40, 0.98), (-66, 0.92), (-88, 0.80), (-105, 0.62), (-116, 0.36), (-121, 0.0),
            (-129, 0), (-138, 0), (-148, 0)]
    dome, open_rows = [], [k for k, (_, gap) in enumerate(rows) if gap > 0]
    turn = t * 2 * np.pi
    for lift in (1.46, 1.30, 1.12):
        D = np.column_stack([np.cos(lift) * np.sin(turn), np.full(n, np.sin(lift)), np.cos(lift) * np.cos(turn)])
        O = np.tile([0, 20.0, AXIS_F], (n, 1))
        dome.append(O + D * cast(field, O, D, 230, 5, 80)[:, None])
    P = list(dome)
    for y, gap in rows:
        a = gap + t * (2 * np.pi - 2 * gap)
        D = np.column_stack([np.sin(a), np.zeros(n), np.cos(a)])
        O = np.tile([0, float(y), AXIS_F], (n, 1))
        P.append(O + D * cast(field, O, D, 230, 5, 80)[:, None])
    # Over the shoulders, seen from the middle of the chest.
    low = np.array([0, -359.0, AXIS_F])
    s, c = np.sin(turn), np.cos(turn)
    first = np.arctan2(P[-1][:, 1] - low[1], np.hypot(P[-1][:, 0], P[-1][:, 2] - low[2]))
    end = np.radians(41 + 7 * np.abs(s) ** 3 - 9 * smoothstep(0, -1, c) - 12 * np.exp(-(((turn - np.pi - 0.5) / 0.45) ** 2)))
    for k in (0.14, 0.30, 0.48, 0.66, 0.84, 1.0):
        e = first + (end - first) * k
        D = np.column_stack([np.cos(e) * s, np.sin(e), np.cos(e) * c])
        P.append(low + D * cast(field, np.tile(low, (n, 1)), D, 330, 20, 80)[:, None])
    m, at = len(P), len(dome)
    P = np.array(P)
    flat = P.reshape(-1, 3)
    N = gradient(field, flat, 0.8)
    flat = flat + N * relief(flat)[:, None]
    P = flat.reshape(m, n, 3)
    face = [(at + open_rows[0] - 1, 0)] + [(at + k, 0) for k in open_rows] + [(at + open_rows[-1] + 1, 0)] + [(at + k, n - 1) for k in reversed(open_rows)]
    rim = np.array([P[i] for i in face])
    # The edge stands a little off the cheeks, and is folded back on itself.
    d = beside(P.reshape(-1, 3), rim).reshape(m, n)
    upper = smoothstep(-112, -80, P[..., 1])
    P = P + N.reshape(m, n, 3) * ((3.8 * smoothstep(23, 18, d) + 3.5 * np.exp(-((d / 14) ** 2))) * upper)[..., None]
    shut = [k for k in range(m) if not (at <= k < at + len(rows) and rows[k - at][1] > 0)]
    P[shut, 0] = P[shut, -1] = (P[shut, 0] + P[shut, -1]) / 2
    V = np.concatenate([P.reshape(-1, 3), (P[0].mean(0) + [0, 0.5, 0])[None]])
    T = np.concatenate([grid(m, n), [[i + 1, m * n, i] for i in range(n - 1)]])
    sheet = finish(V, T)
    S = sheet.N[: m * n].reshape(m, n, 3)
    both = S[shut, 0] + S[shut, -1]
    S[shut, 0] = S[shut, -1] = both / np.linalg.norm(both, axis=1, keepdims=True)
    parts = [sheet]

    # The inside, as far in as anyone sees: past the edge, then back along the head.
    rim = np.array([P[i] for i in face])
    a, y = np.arctan2(rim[:, 0], rim[:, 2] - AXIS_F), rim[:, 1]
    away = np.column_stack([a * 85, y + 25])
    away /= np.linalg.norm(away, axis=1, keepdims=True)
    inside = [rim]
    for back, thin in ((3, 3.5), (13, 7), (30, None)):
        b, h = a + away[:, 0] * back / 85, y + away[:, 1] * back
        D = np.column_stack([np.sin(b), 0 * b, np.cos(b)])
        O = np.column_stack([0 * h, h, np.full(len(h), AXIS_F)])
        skin = cast(lambda Q: union(block(Q, 2.0), capsule(Q, (0, -100, -12), (0, -175, -14), 58, 66), 20), O, D, 230, 5, 80)
        cloth = cast(field, O, D, 230, 5, 80)
        reach = skin if thin is None else np.maximum(cloth - thin, skin)
        inside.append(O + D * np.minimum(reach, cloth - 2.5)[:, None])
    lining = np.concatenate(inside)
    LT = grid(4, len(rim), wrap=True)
    LN = face_normals(lining, LT)
    centre = np.column_stack([0 * lining[:, 0], lining[:, 1], np.full(len(lining), AXIS_F)])
    if (LN * (lining - centre)).sum() > 0:
        LT, LN = LT[:, ::-1], -LN
    parts.append(Mesh(lining, LT, LN, np.column_stack([lining[:, 0], lining[:, 1]]) / 350))
    # The hem, turned under.
    N = gradient(field, P[-1], 0.8)
    under = [P[-1] - N * 4, P[-1] + (P[-2] - P[-1]) * 0.7 - N * 9]
    HT = grid(3, n)[:, ::-1]
    V = np.concatenate([P[-1], *under])
    parts.append(Mesh(V, HT, face_normals(V, HT), V[:, :2] / 350))

    # The end of it: from under the right jaw across the throat, over the left shoulder and down the back.
    way = np.array([(-74, -104, 28), (-52, -126, 62), (-12, -144, 86), (36, -156, 82), (78, -170, 48), (100, -186, 2), (100, -212, -46), (86, -256, -88), (74, -316, -108), (68, -376, -108), (66, -432, -98)], float)
    q = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(way, axis=0), axis=1))])
    long = np.linspace(0, q[-1], 17)
    mid = np.stack([curve(q, way[:, k])(long) for k in range(3)], 1)
    u = long / q[-1]

    def settle(Q, off):
        for _ in range(10):
            Q = Q - gradient(field, Q, 0.8) * (field(Q) - off)[:, None] * 0.8
        return Q

    mid = settle(mid, 0)
    ahead = np.gradient(mid, axis=0)
    out = gradient(field, mid, 0.8)
    across = np.cross(out, ahead)
    across /= np.linalg.norm(across, axis=1, keepdims=True)
    c = np.array([-1, -0.90, -0.62, -0.34, -0.06, 0.22, 0.5, 0.76, 0.94, 1])
    half = np.interp(u, [0, 0.2, 0.5, 0.8, 1], [15, 26, 34, 36, 40])
    Q = mid[:, None] + across[:, None] * (half[:, None] * c)[..., None]
    pleat = 3.6 * np.cos(c * 9.5 + 1.5 * np.sin(u[:, None] * 5)) * smoothstep(0, 0.15, u)[:, None] * smoothstep(1.0, 0.8, np.abs(c))
    high = (6.5 + 3 * smoothstep(0, 0.2, u)[:, None]) * smoothstep(1.0, 0.86, np.abs(c)) + pleat - 14 * smoothstep(0.08, 0.0, u)[:, None]
    Q = settle(Q.reshape(-1, 3), high.reshape(-1))
    Q[-len(c):, 1] -= 14 * c  # cut on the slant
    T = grid(len(u), len(c))
    N = face_normals(Q, T)
    if (N * np.repeat(out, len(c), 0)).sum() < 0:
        T, N = T[:, ::-1], -N
    parts.append(Mesh(Q, T, N, np.column_stack([np.tile(c * 0.09, len(u)), np.repeat(long / 350, len(c))])))
    whole = Mesh.join(parts)
    whole.move[:, 2] = smoothstep(-98, -172, whole.P[:, 1])
    return whole


HATS = dict(hood=hood, coif=coif, brim=brimmed, kettle=kettle, knotted=knotted, wrapped=wrapped)
