"""Hair in locks: they break the outline of a bare head, and the edge where the hair begins.

The head has the body of its hair already (`Head.hair` in field.py), and the picture has the strands.
The locks lie on that. They follow the way the hair is combed and end past the hairline: on the
brow, over the ears and down the nape. How it is combed and how unruly it is belongs to the sitter.
"""

import numpy as np

from field import cast, gradient, smoothstep

CORE = np.array([0.0, -18.0, 0.0])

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
        v = np.column_stack([0.15 * x / 70, 0.35 * front - 0.9 * smoothstep(40, -10, y), -1.0 * np.ones(len(P))])
    elif way in ("knot", "wreath", "plaits"):
        to = np.array([0.0, 6.0, h.back(np.array([0.0]))[0]]) - P
        v = unit(to) + np.column_stack([np.sign(x) * 0.9 * smoothstep(30, 0, np.abs(x)) * smoothstep(60, 90, y), np.zeros(len(P)), np.zeros(len(P))])
    else:
        # Out from a whorl at the back of the crown, and down.
        v = unit(P - [9.0, h.top - 6, -38.0]) + [0, -0.55, 0]
        if way == "side":
            v = v + np.column_stack([1.5 * front, 0 * x, 0.2 * front])
        if way == "forward":
            v = v + np.column_stack([0.35 * front, 0 * x, 0.5 * front])
    return unit(v)


def strips(h, roots, way, long, lift, curl, wide, rows, rng, tip=0.10):
    """Locks from these places along the way they are combed."""
    n = len(roots)
    P, N, _ = scalp(h, unit(roots - CORE))
    lines, outs = [P], [N]
    aside = rng.normal(0, 0.22, n)
    for k in range(1, rows):
        d = flow(h, way, P)
        d = unit(d - N * (d * N).sum(1, keepdims=True))
        d = unit(d + np.cross(N, d) * aside[:, None])
        Q = P + d * (long / (rows - 1))[:, None]
        # Over the scalp it follows the skull. Past the edge of the hair it hangs from it.
        on, out, _ = scalp(h, unit(Q - CORE))
        P, N = on, out
        lines.append(P)
        outs.append(N)
    L, O = np.stack(lines, 1), np.stack(outs, 1)
    s = np.linspace(0, 1, rows)
    along = unit(np.gradient(L, axis=1))
    side = unit(np.cross(O, along))
    phase, hand = rng.uniform(0, 6.28, n)[:, None], np.sign(rng.normal(0, 1, n))[:, None]
    wave = curl * np.sin(phase + s[None] * 5.0) * s[None] * hand
    L = L + side * (wave * long[:, None] * 0.16)[..., None]
    rise = 0.6 + lift[:, None] * s[None] ** 1.6 + curl * 1.6 * (1 - np.cos(s[None] * 4.4 + phase * 0.3)) * s[None]
    L = L + O * rise[..., None]
    shape = np.interp(s, [0, 0.25, 0.6, 0.85, 1], [0.55, 1.0, 0.92, 0.55, tip])
    w = wide[:, None] * shape[None] / 2
    left, right = L - side * w[..., None] - O * 1.6, L + side * w[..., None] - O * 1.6
    mid = L + O * (0.10 * wide[:, None] * shape[None])[..., None]
    V = np.stack([left, mid, right], 2)  # lock, row, across
    NV = unit(np.stack([O - side * 0.75, O, O + side * 0.75], 2))
    band, start = rng.uniform(0.05, 0.85, n), rng.uniform(0.0, 0.55, n)
    U = np.stack(np.broadcast_arrays(start[:, None, None] + 0.42 * s[None, :, None], band[:, None, None] + np.array([0, 0.05, 0.10])[None, None]), -1)
    i = np.arange(n * rows * 3).reshape(n, rows, 3)
    a, b, c, d = i[:, :-1, :-1], i[:, :-1, 1:], i[:, 1:, :-1], i[:, 1:, 1:]
    T = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([b, d, c], -1).reshape(-1, 3)])
    return V.reshape(-1, 3), T, NV.reshape(-1, 3), U.reshape(-1, 2)


def plait(line, out, thick, rows, rng, taper=True):
    """Three strands laid over each other along a line. `out` is the way it faces."""
    s = np.linspace(0, 1, rows)
    keep = np.linspace(0, len(line) - 1, rows)
    P = np.column_stack([np.interp(keep, np.arange(len(line)), line[:, k]) for k in range(3)])
    O = unit(np.column_stack([np.interp(keep, np.arange(len(out)), out[:, k]) for k in range(3)]))
    along = unit(np.gradient(P, axis=0))
    side = unit(np.cross(O, along))
    O = np.cross(along, side)
    cols = 8
    A = np.linspace(0, 2 * np.pi, cols + 1)
    length = np.linalg.norm(np.diff(P, axis=0), axis=1).sum()
    turns = length / (thick * 1.5)
    fat = thick / 2 * (np.interp(s, [0, 0.85, 1], [1.0, 0.72, 0.25]) if taper else np.ones(rows))
    # The strands swell on the left and on the right by turns.
    swell = 1 + 0.26 * np.cos(2 * np.pi * turns * s[:, None] + np.sign(np.cos(A))[None] * np.pi / 2) * np.abs(np.cos(A))[None]
    V = P[:, None] + side[:, None] * (np.cos(A)[None] * fat[:, None] * swell)[..., None] * 1.15 + O[:, None] * (np.sin(A)[None] * fat[:, None])[..., None] * 0.85
    N = unit(side[:, None] * np.cos(A)[None, :, None] + O[:, None] * np.sin(A)[None, :, None])
    i = np.arange(rows * (cols + 1)).reshape(rows, cols + 1)
    a, b, c, d = i[:-1, :-1], i[:-1, 1:], i[1:, :-1], i[1:, 1:]
    T = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([b, d, c], -1).reshape(-1, 3)])
    U = np.stack(np.broadcast_arrays((s[:, None] * turns * 0.23) % 1.0 * 0.0 + s[:, None], np.linspace(0, 1, cols + 1)[None]), -1)
    return V.reshape(-1, 3), T, N.reshape(-1, 3), U.reshape(-1, 2)


def turned_right(P, T, N):
    n = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    T = T.copy()
    back = (n * N[T].mean(1)).sum(1) < 0
    T[back] = T[back][:, ::-1]
    return T


def has_knot(h):
    return not h.male and WOMEN[h.index][0] == "knot"


def locks(h, detail):
    """Everything that lies on the hair of a bare head, as (places, triangles, normals, picture) in the
    box of the hair."""
    if detail == "far":
        return []
    rng = np.random.default_rng(4000 + h.index)
    near = detail == "near"
    rows = 5 if near else 3
    parts = []
    D = even(1500 if near else 420, 77 + h.index)
    P, N, skin = scalp(h, D)
    depth = h.hair_depth(skin)
    x, y, f = P.T
    zone = np.where((y > 35) & (f > 25), 0, np.where(y > 45, 1, np.where(f < -45, 3, 2)))  # brow, crown, side, nape
    if h.male:
        way, brow, crown, side, nape, stands, curl = MEN[h.index]
        long = np.array([brow, crown, side, nape], float)[zone]
        # Thick along the edge, thinner over the crown, where only the outline needs them.
        edge = smoothstep(26, 4, depth)
        share = np.where(zone == 1, 0.22, 0.10 + 0.75 * edge)
        if way == "wisps":
            share = np.where(zone == 0, 0, np.where(zone == 1, 0.05, 0.75 * smoothstep(34, 8, depth)))
        if way == "curls":
            share = np.where(zone == 1, 0.42, 0.30 + 0.45 * edge)
        pick = (depth > 1.5) & (long > 0) & (rng.uniform(0, 1, len(D)) < share)
        long = (long * rng.uniform(0.70, 1.25, len(D)))[pick]
        wide = np.clip(long * 0.42, 5.0, 11.0) * rng.uniform(0.75, 1.2, len(long)) * (1.0 if near else 1.7)
        lift = stands * rng.gamma(1.6, 0.6, len(long))
        parts.append(strips(h, P[pick], way, long, lift, curl, wide, rows, rng))
        return parts
    how, loose = WOMEN[h.index]
    # Broad smooth locks along the way it is drawn, and a few that have come loose at the edge.
    pick = (depth > 5) & (rng.uniform(0, 1, len(D)) < np.where(y > 30, 0.16, 0.24))
    n = int(pick.sum())
    parts.append(strips(h, P[pick], how, rng.uniform(26, 46, n), 0.5 * rng.gamma(1.5, 0.5, n), 0.05, rng.uniform(8, 13, n) * (1 if near else 1.6), rows, rng, tip=0.3))
    stray = (depth > 0.5) & (depth < 11) & (rng.uniform(0, 1, len(D)) < 0.16 * loose)
    n = int(stray.sum())
    if n:
        parts.append(strips(h, P[stray], "forward", rng.uniform(12, 30, n), loose * rng.gamma(1.5, 1.4, n), 0.8, rng.uniform(1.8, 3.6, n), rows, rng))
    if how == "wreath":
        # A plait from behind the one ear over the crown to the other, and one round the back.
        a = np.linspace(0, 2 * np.pi, 90)
        ring = unit(np.column_stack([np.sin(a), 0.86 + 0.26 * np.cos(a) * 0 + 0.10 * np.cos(a), 0.78 * np.cos(a) - 0.22]))
        L, O, _ = scalp(h, ring)
        parts.append(plait(L + O * 5.0, O, 17.0, 60 if near else 26, rng, taper=False))
    if how == "plaits":
        for sign in (-1, 1):
            a = np.linspace(0, 1, 40)
            start = unit(np.array([[sign * 0.80, -0.02, -0.62]]))
            L, O, _ = scalp(h, start)
            fall = np.column_stack([L[0, 0] + sign * (3 + 3 * a) - sign * 12 * smoothstep(0.35, 0.9, a), L[0, 1] - 118 * a, L[0, 2] + 4 + 12 * a**2])
            parts.append(plait(fall, np.tile(unit(np.array([sign * 0.75, 0, -0.65])), (40, 1)), 17.0, 30 if near else 14, rng))
    return parts


def mesh_parts(h, detail):
    out = []
    for P, T, N, U in locks(h, detail):
        out.append((P, turned_right(P, T, N), N, U))
    return out
