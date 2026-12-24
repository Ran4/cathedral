"""Hair in locks: they break the outline of a bare head, and the edge where the hair begins.

The head has the body of its hair already (`Head.hair` in field.py), and the picture has the strands,
drawn the way `flow` combs them. On that lie narrow locks along the same way, in the very colours that
are under them, so that only their backs show in the light. Others end past the hairline: on the brow,
over the ears and down the nape. How it is combed and how unruly it is belongs to the sitter.
"""

import numpy as np

from field import cast, gradient, smoothstep

CORE = np.array([0.0, -18.0, 0.0])
REACH = 94.0  # a doorpost and a hat count with no more to either side

# The way it lies, how long a lock is at the brow, over the crown, at the sides and down the nape
# (mm), how far the ends stand off, and how much they curl.
MEN = {
    0: ("side", 22, 34, 26, 26, 3.0, 0.3), 1: ("forward", 20, 30, 20, 20, 5.0, 0.4), 3: ("forward", 9, 14, 9, 9, 1.5, 0.1),
    5: ("curls", 13, 16, 13, 14, 4.0, 1.0), 6: ("wisps", 0, 26, 24, 22, 3.0, 0.4), 8: ("page", 26, 42, 58, 52, 3.5, 0.3),
    10: ("curls", 15, 18, 16, 20, 5.0, 1.2), 11: ("wisps", 0, 20, 26, 26, 4.0, 0.7), 13: ("forward", 24, 38, 28, 26, 2.5, 0.1),
    14: ("side", 26, 36, 24, 22, 3.0, 0.2), 16: ("back", 24, 44, 40, 46, 4.0, 0.5), 18: ("curls", 17, 20, 18, 22, 5.0, 1.1),
    20: ("page", 28, 44, 50, 44, 2.5, 0.1), 22: ("back", 18, 30, 24, 30, 3.5, 0.4), 23: ("forward", 24, 34, 24, 22, 6.0, 0.5),
    26: ("curls", 18, 20, 18, 18, 6.0, 1.0), 27: ("page", 28, 40, 40, 32, 3.0, 0.2), 30: ("forward", 20, 32, 22, 22, 7.0, 0.6),
    31: ("side", 26, 36, 26, 24, 4.5, 0.4), 34: ("forward", 28, 40, 34, 28, 3.0, 0.1),
}
# A woman's is drawn back to the knot, or lies plaited round the head. What has come loose shows.
WOMEN = {
    2: ("knot", 0.6), 4: ("knot", 1.0), 7: ("wreath", 0.7), 9: ("wreath", 0.9), 12: ("knot", 0.8), 15: ("wreath", 0.6),
    17: ("knot", 1.2), 19: ("knot", 0.9), 21: ("knot", 0.6), 24: ("plaits", 1.0), 25: ("knot", 1.3), 28: ("plaits", 1.2),
    29: ("wreath", 1.1), 32: ("plaits", 0.9), 33: ("plaits", 1.3), 35: ("knot", 0.8), 36: ("wreath", 1.0), 37: ("knot", 1.0),
}


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


def scalp(h, D):
    """Where the hair itself lies in these directions from the core, and which way is out."""
    P = CORE + D * cast(h.field, np.tile(CORE, (len(D), 1)), D)[:, None]
    N = gradient(h.field, P, 1.5)
    return P + N * h.hair(P)[:, None], N, P


def even(count, seed):
    """Directions over the whole head, evenly spread and a little shaken."""
    k = np.arange(count) + 0.5
    y = 1 - 2 * k / count
    a = np.pi * (1 + 5**0.5) * k
    D = np.column_stack([np.sqrt(1 - y * y) * np.cos(a), y, np.sqrt(1 - y * y) * np.sin(a)])
    return unit(D + np.random.default_rng(seed).normal(0, 0.35 / count**0.5, D.shape))


def flow(h, way, P):
    """The way the hair is combed over each place."""
    x, y, f = P.T
    front = smoothstep(10, 60, f) * smoothstep(20, 60, y)
    if way == "back":
        v = np.column_stack([0.15 * x / 70, 0.35 * front - 0.9 * np.maximum(smoothstep(40, -10, y), smoothstep(-20, -80, f)), -1.0 * np.ones(len(P))])
    elif way in ("knot", "wreath", "plaits"):
        to = np.array([0.0, 6.0, h.back(np.array([0.0]))[0]]) - P
        if way == "plaits":  # to each side, and parted all the way down
            to = np.column_stack([np.where(x < 0, -1, 1) * 58.0, np.full(len(P), -33.0), np.full(len(P), -80.0)]) - P
        v = unit(to) + np.column_stack([np.sign(x) * 0.9 * smoothstep(30, 0, np.abs(x)) * smoothstep(60, 90, y), np.zeros(len(P)), np.zeros(len(P))])
    else:
        # Out from a whorl at the back of the crown, and down.
        v = unit(P - [9.0, h.top - 6, -38.0]) + [0, -0.55, 0]
        if way == "side":
            v = v + np.column_stack([1.5 * front, 0 * x, 0.2 * front])
        if way == "forward":
            v = v + np.column_stack([0.35 * front, 0 * x, 0.5 * front])
    return unit(v)


def follow(h, roots, way, step, rows, aside=0.0, hold=False):
    """Lines over the hair along the way it is combed, or against it if the step is negative: the places
    on the hair, which way is out, and the places on the skin beneath."""
    P, N, skin = scalp(h, unit(roots - CORE))
    thick = np.linalg.norm(P - skin, axis=1)
    lines = [(P, N, skin)]
    for _ in range(1, rows):
        d = flow(h, way, P)
        d = unit(d - N * (d * N).sum(1, keepdims=True))
        d = unit(d + np.cross(N, d) * np.broadcast_to(aside, len(P))[:, None])
        P, N, skin = scalp(h, unit(P + d * step[:, None] - CORE))
        if hold:  # Where the hair ends the lock does not fall in under its edge, but goes on over it.
            thick = np.maximum(np.linalg.norm(P - skin, axis=1), thick - 0.13 * np.abs(step))
            P = skin + N * thick[:, None]
        lines.append((P, N, skin))
    return tuple(np.stack(a, 1) for a in zip(*lines))


def ribbon(i, j):
    """The triangles between two lines of vertices, lock by lock."""
    return np.concatenate([np.stack([i[:, :-1], j[:, :-1], i[:, 1:]], -1).reshape(-1, 3), np.stack([j[:, :-1], j[:, 1:], i[:, 1:]], -1).reshape(-1, 3)])


def right_side_out(V, T, N, place, lock):
    """Without the few locks that have twisted themselves inside out."""
    of, n = lock[T[:, 1]], lock.max() + 1
    X = V[T] - (np.stack([np.bincount(of, V[T][:, :, k].mean(1), minlength=n) for k in range(3)], 1) / np.maximum(np.bincount(of, minlength=n), 1)[:, None])[of][:, None]
    holds = np.bincount(of, (X[:, 0] * np.cross(X[:, 1], X[:, 2])).sum(1) / 6, minlength=n)
    size = np.bincount(of, np.linalg.norm(np.cross(X[:, 1] - X[:, 0], X[:, 2] - X[:, 0]), axis=1) / 2, minlength=n)
    T = T[(holds > -0.002 * size**1.5)[of]]
    used, T = np.unique(T, return_inverse=True)
    return V[used], T.reshape(-1, 3), N[used], place[used]


def laid(h, roots, way, long, wide, rows, rng):
    """Locks that lie in the hair: narrow bands, pointed at both ends, that are rounded in the light alone."""
    L, O, skin = follow(h, roots, way, long / (rows - 1), rows, rng.normal(0, 0.07, len(roots)))
    # Those that would come out on the skin are left out.
    stays = h.hair_depth(skin.reshape(-1, 3)).reshape(-1, rows).min(1) > 3
    L, O, skin, wide = L[stays], O[stays], skin[stays], wide[stays]
    n = len(L)
    s = np.linspace(0, 1, rows)
    side = unit(np.cross(O, unit(np.gradient(L, axis=1))))
    swell = np.sin(np.pi * np.clip(s, 0.02, 0.98)) ** 0.6
    # Over the flat triangles of the head, and in under them at the ends.
    L = L + O * np.interp(s, [0, 0.2, 0.8, 1], [-0.5, 0.55, 0.55, -0.5])[None, :, None]
    half = 0.5 * wide[:, None] * swell[None]
    across = side * half[..., None]
    V, place = (np.stack([a - across, a + across], 2).reshape(-1, 3) for a in (L, skin))
    tilt = side * (0.34 * swell)[None, :, None]
    N = unit(np.stack([O - tilt, O + tilt], 2)).reshape(-1, 3)
    i = np.arange(n * rows * 2).reshape(n, rows, 2)
    V[:, 0] = np.clip(V[:, 0], -REACH, REACH)
    T = turned_right(V, ribbon(i[..., 0], i[..., 1]), N)
    return right_side_out(V, T, N, place, np.repeat(np.arange(n), rows * 2))


def strips(h, roots, way, long, lift, curl, wide, rows, rng):
    """Locks from these places along the way they are combed. A lock grows out of the hair and ends in a
    point that stands off. It takes its colours from the hair that it grows from."""
    n = len(roots)
    L, O, _ = follow(h, roots, way, long / (rows - 1), rows, rng.normal(0, 0.20, n), hold=True)
    s = np.linspace(0, 1, rows)
    along = unit(np.gradient(L, axis=1))
    side = unit(np.cross(O, along))
    phase, hand = rng.uniform(0, 6.28, n)[:, None], np.sign(rng.normal(0, 1, n))[:, None]
    wave = curl * np.sin(phase + s[None] * 5.0) * s[None] * hand
    L = L + side * (wave * long[:, None] * 0.16)[..., None]
    high = 0.10 * wide[:, None]
    rooted = np.interp(s, [0, 0.30, 1], [-1.0, 0.25, 0.25])[None] * high
    stands = rooted + lift[:, None] * s[None] ** 1.6 + curl * 1.6 * (1 - np.cos(s[None] * 4.4 + phase * 0.3)) * s[None]
    L = L + O * stands[..., None]
    # Narrow at the root, but for the few rows of a lock far off, which would be a lozenge.
    w = wide[:, None] * np.interp(s, [0, 0.3, 0.6, 0.85, 1], [0.3 if rows > 3 else 0.9, 1.0, 0.88, 0.52, 0.06])[None]
    low = 0.5 * high * np.interp(s, [0, 0.7, 1], [1, 0.8, 0])[None]
    left, right = (L + side * (sign * w / 2)[..., None] - O * low[..., None] for sign in (-1, 1))
    mid = L + O * (high * np.interp(s, [0, 0.6, 1], [1, 0.8, 0.1])[None])[..., None]
    V = np.stack([left, mid, right], 2)  # lock, row, across
    # Soft, so that it is hair and not feathers: the strands in the picture do the rest.
    NV = unit(np.stack([O - side * 0.36, O, O + side * 0.36], 2))
    # The picture beyond the hairline is skin. So the lock has the strands behind it, in from the edge.
    P, _, skin = scalp(h, unit(roots - CORE))
    inside, _, _ = follow(h, P, way, -np.clip(11.0 - h.hair_depth(skin), 0.1, 11.0), 2)
    _, up, place = follow(h, inside[:, 1], way, -long / (rows - 1), rows)
    beside = unit(np.cross(up, unit(-np.gradient(place, axis=1)))) * w[..., None] / 2
    place = np.stack([place - beside, place, place + beside], 2)
    i = np.arange(n * rows * 3).reshape(n, rows, 3)
    V, NV, place = (a.reshape(-1, 3) for a in (V, NV, place))
    # Where that is skin as well, for some comb it back from the brow, the nearest place well inside will do.
    _, _, deep = scalp(h, even(900, 5))
    deep = deep[h.hair_depth(deep) > 11]
    out = np.where(h.hair_depth(place) < 7)[0]
    place[out] = deep[np.linalg.norm(place[out, None] - deep[None], axis=2).argmin(1)]
    T = np.concatenate([ribbon(i[..., 0], i[..., 1]), ribbon(i[..., 1], i[..., 2])])
    # They are seen from below as well, and some light comes through them.
    edges = i[..., [0, 2]]
    j = len(V) + np.arange(edges.size).reshape(edges.shape)
    NV = np.concatenate([NV, np.repeat(unit(0.7 * along - 0.5 * O), 2, 1).reshape(-1, 3)])
    V, place = (np.concatenate([a, a[edges.ravel()]]) for a in (V, place))
    j[:, -1, 0] = edges[:, -1, 0]  # held at the tip, so that a lock is one thing
    T = np.concatenate([T, ribbon(j[..., 0], j[..., 1])])
    V[:, 0] = np.clip(V[:, 0], -REACH, REACH)
    # A child's nose is short, and still nothing goes before it.
    ahead = np.array([0.0, 0.0, 1.0])[None]
    nose = cast(h.field, np.array([[h.nose_x, h.tip[1], 0.0]]), ahead, 130, 2, 65)[0]
    V[:, 2] = np.minimum(V[:, 2], nose - 6.0)
    # A lock over the brow may have grown on the other side, or lower down. It keeps to its own part of the picture.
    over = V[:, 2] > 0
    place[:, 0] = np.where(over & (V[:, 0] * place[:, 0] < 0), -place[:, 0], place[:, 0])
    place[:, 1] = np.where(over, np.maximum(place[:, 1], V[:, 1] - 4), place[:, 1])
    lock = np.concatenate([np.repeat(np.arange(n), rows * 3), np.repeat(np.arange(n), rows * 2)])
    return right_side_out(V, turned_right(V, T, NV), NV, place, lock)


def cord(P, O, r, cols, u0=0.0, v0=0.0, broad=0.33):
    """A round cord along a line."""
    rows = len(P)
    along = unit(np.gradient(P, axis=0))
    side = unit(np.cross(O, along))
    O = np.cross(along, side)
    A = np.linspace(0, 2 * np.pi, cols + 1)
    N = side[:, None] * np.cos(A)[None, :, None] + O[:, None] * np.sin(A)[None, :, None]
    V = P[:, None] + N * np.broadcast_to(r, rows)[:, None, None]
    i = np.arange(rows * (cols + 1)).reshape(rows, cols + 1)
    a, b, c, d = i[:-1, :-1], i[:-1, 1:], i[1:, :-1], i[1:, 1:]
    T = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([b, d, c], -1).reshape(-1, 3)])
    s = np.linspace(0, 1, rows)
    U = np.stack(np.broadcast_arrays(np.abs((u0 + 3.0 * s[:, None]) % 2 - 1), v0 + broad * A[None] / (2 * np.pi)), -1)
    V, N = V.reshape(-1, 3), N.reshape(-1, 3)
    V[:, 0] = np.clip(V[:, 0], -REACH, REACH)
    return V, turned_right(V, T, N), N, U.reshape(-1, 2)


def plait(line, out, thick, near, closed=False):
    """Three strands laid over each other along a line. `out` is the way it faces."""
    step = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))])
    long = step[-1]
    if closed:  # whole turns, so that the ends meet
        turns = max(2, round(long / (thick * 2.6)))
    else:
        turns = long / (thick * 2.6)
    rows = int(turns * (6 if near else 3)) + 1
    s = np.linspace(0, 1, rows)
    at = lambda M: np.column_stack([np.interp(s * long, step, M[:, k]) for k in range(3)])
    P, O = at(line), unit(at(out))
    along = unit(np.gradient(P, axis=0))
    if closed:
        along[0] = along[-1] = unit(along[0] + along[-1])
    side = unit(np.cross(O, along))
    fat = thick * (np.ones(rows) if closed else np.interp(s, [0, 0.75, 1], [1.0, 0.8, 0.45]))
    if not near:  # from ten metres it is a cord with knots
        swell = 0.43 * fat * (1 + 0.16 * np.cos(2 * np.pi * np.arange(rows) / 3))
        return cord(P, O, swell, 5)
    parts = []
    for k in range(3):
        t = 2 * np.pi * (turns * s + k / 3)
        Q = P + side * (0.30 * fat * np.sin(t))[:, None] + O * (0.17 * fat * np.sin(2 * t))[:, None]
        parts.append(cord(Q, O, 0.27 * fat, 5, u0=0.3 * k, v0=0.33 * k))
    base = np.cumsum([0] + [len(p[0]) for p in parts])
    return tuple(np.concatenate([p[j] + (base[i] if j == 1 else 0) for i, p in enumerate(parts)]) for j in range(4))


def turned_right(P, T, N):
    n = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    T = T.copy()
    back = (n * N[T].mean(1)).sum(1) < 0
    T[back] = T[back][:, ::-1]
    return T


def has_knot(h):
    return not h.male and WOMEN[h.index][0] == "knot"


def few(pick, order, most):
    """No more than so many of those picked, the ones first in order."""
    rank = np.where(pick, order, np.inf)
    return pick & (rank <= np.sort(rank)[min(most, len(rank)) - 1])


def combed(h):
    """The way this sitter's hair is combed, by its name in `flow`."""
    return (MEN if h.male else WOMEN)[h.index][0]


def locks(h, detail):
    """The locks on a bare head, as (places, triangles, normals, places on the head whose picture they take)."""
    if detail == "far":
        return []
    rng = np.random.default_rng(4000 + h.index)
    near = detail == "near"
    rows, much, most = (4, 1.0, 165) if near else (3, 1.8, 44)
    D = even(2200 if near else 800, 77 + h.index)
    P, N, skin = scalp(h, D)
    depth = h.hair_depth(skin)
    x, y, f = P.T
    zone = np.where((y > 35) & (f > 25), 0, np.where(y > 45, 1, np.where(f < -45, 3, 2)))  # brow, crown, side, nape
    chance = rng.uniform(0, 1, len(D))
    parts = []
    if near and combed(h) not in ("curls", "wisps"):
        # Ten metres off nobody sees them, for they have the colours of the hair under them.
        n = 180 if h.male else 210
        lie = np.where(depth > 7)[0]
        lie = lie[np.argsort(rng.uniform(0, 1, len(lie)))[:n]]
        n = len(lie)
        long = rng.uniform(30, 52, n) if h.male else rng.uniform(48, 84, n)
        parts.append(laid(h, P[lie], combed(h), long, rng.uniform(2.6, 5.2, n), 5 if h.male else 6, rng))
    if h.male:
        way, brow, crown, side, nape, stands, curl = MEN[h.index]
        long = np.array([brow, crown, side, nape], float)[zone]
        # Those along the edge are the most. Over the rest a few stand off.
        edge = smoothstep(1.35 * long + 1, 0.5 * long, depth)
        share = 0.005 * stands * (1 - edge) + 0.80 * edge
        if way == "wisps":
            share = np.where(zone < 2, 0, 0.85 * smoothstep(34, 8, depth))
        if way == "curls":
            share = 0.50 + 0.30 * edge
        # Down the nape and at the ears they begin where the hair is thick, and hang over its edge.
        begins = np.where(zone == 3, 6.5, 4.0)
        if way == "back":  # it does not hang down the neck
            share = np.where(zone == 3, 0, share)
        curly = way == "curls"
        order = chance if curly else 0.5 * chance + np.clip(depth, 0, 60) / 60
        pick = few((depth > begins) & (long > 0) & (chance < share), order, most + 45 * (near and curly))
        long = long + np.where(zone == 0, 3.0, 0.0)
        long = (long * rng.uniform(0.55, 1.30, len(D)))[pick]
        fringe = zone[pick] == 0
        wide = np.clip(long * np.where(fringe, 0.36, 0.28), np.where(fringe, 4.6, 3.4), 7.0) * rng.uniform(0.6, 1.3, len(long)) * much
        # Nobody has it in the eyes.
        ahead = smoothstep(5, 35, f[pick])
        long = long * (1 - ahead) + np.minimum(long, np.maximum(1.05 * (y[pick] - 20), 7)) * ahead
        lift = stands * rng.gamma(1.6, 0.6, len(long)) * np.where(zone[pick] == 1, 0.4, 0.35 if way == "back" else 1.0)
        parts.append(strips(h, P[pick], way, long, lift, curl, wide, rows, rng))
        return parts
    # A few thin ones have come loose at the nape. On the face they would look like cracks in it.
    loose = WOMEN[h.index][1]
    stray = few((depth > 3) & (depth < 12) & (f < -25) & (chance < 0.30 * loose), chance, 14)
    n = int(stray.sum())
    if n and near:
        parts.append(strips(h, P[stray], "forward", rng.uniform(16, 34, n), loose * rng.gamma(1.5, 0.8, n), 0.8, rng.uniform(1.2, 2.4, n), 5, rng))
    return parts


def plaits(h, detail):
    """What is plaited, as (places, triangles, normals, picture) in the box of the hair."""
    if detail == "far" or h.male:
        return []
    near, how, parts = detail == "near", combed(h), []
    if how == "wreath":
        # A plait from behind the ears up over the crown, all the way round.
        a = np.linspace(0, 2 * np.pi, 90)
        L, O, _ = scalp(h, unit(np.column_stack([np.sin(a), 0.62 + 0.50 * np.cos(a), -0.25 + 0.75 * np.cos(a)])))
        parts.append(plait(L + O * 3.5, O, 20.0, near, closed=True))
    if how == "plaits":
        for sign in (-1, 1):
            a = np.linspace(0, 1, 40)
            L, O, _ = scalp(h, unit(np.array([[sign * 0.62, -0.16, -0.66]])))
            top = L[0] - O[0] * 4
            fall = np.column_stack([top[0] + sign * 7 * np.sin(np.pi * a) - sign * 6 * a, top[1] + 6 - 92 * a, top[2] - 5 * np.sin(np.pi * a) + 10 * a])
            parts.append(plait(fall, np.tile(unit(np.array([sign * 0.8, 0, -0.6])), (40, 1)), 17.0, near))
    return parts
