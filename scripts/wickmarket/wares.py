"""The wares of the Wickmarket in groups, so that the game draws each group as it is or in a simple form by
how far off it stands, and the houses one by one, so that it leaves out those behind one's back. And fewer
corners, for all of the square. Plain numpy, as works.py.
"""
import numpy as np

# How far it is at most from the middle of a group to the end of its wares, in metres.
WIDE = 4.0
# What moves in the city that climbs, by the plan and up to a height, as `MOVED` in wickmarket.rs. No group
# is half in it.
PLACE = (-17.5, 248.5)
MOVED = (((-14.2, 224.2), (-6.9, 229.6), 3.6), ((-22.2, 274.2), (-20.6, 277.68), 1.75), ((-12.38, 276.1), (-10.22, 277.78), 3.6))
# The pound-house, the two houses of the row, the gate, the dipping house and the houses in the east.
HOUSES = ((-4.2, 235.3), (-29.5, 240.6), (-32.8, 253.5), (-17.5, 281.1), (-25.5, 271.4), (-4.0, 262.6))
# These have no picture on them.
PLAIN = ("wax", "iron", "glow", "pane", "lit")
# Where edges are broken or round.
SOFT = ("oak", "stone", "wax", "iron", "rope", "wicker", "glow")


def moves(p):
    """Which of the moved places a point is in, or 0."""
    x, z = p[..., 0] + PLACE[0], p[..., 2] + PLACE[1]
    out = np.zeros(p.shape[:-1], int)
    for k, (low, high, top) in reversed(list(enumerate(MOVED, 1))):
        out[(x >= low[0]) & (x <= high[0]) & (z >= low[1]) & (z <= high[1]) & (p[..., 1] < top)] = k
    return out


def houses(a):
    """The nearest house to each face. All triangles of one have the same first corner."""
    p = a["p"][a["i"][:, 0]][:, [0, 2]] + np.array(PLACE)
    return np.linalg.norm(p[:, None] - np.array(HOUSES), axis=2).argmin(1)


def groups(meshes):
    """The group of each piece of ware, from 0, and the middle and the reach of each group."""
    count = max(int(a["w"].max(initial=0)) for a in meshes.values()) + 1
    low, high = np.full((count, 3), np.inf), np.full((count, 3), -np.inf)
    for a in meshes.values():
        used = np.unique(a["i"])
        np.minimum.at(low, a["w"][used], a["p"][used])
        np.maximum.at(high, a["w"][used], a["p"][used])
    pieces = np.flatnonzero(np.isfinite(low[:, 0]) & (np.arange(count) > 0))
    middle = (low + high) / 2
    # First what lies within the same metre, then always the two that make the smallest group.
    key = np.concatenate([np.floor(middle[pieces]).astype(int), moves(middle[pieces])[:, None]], 1)
    _, own = np.unique(key, axis=0, return_inverse=True)
    own = own.reshape(-1)
    n = own.max() + 1
    lo, hi, kind = np.full((n, 3), np.inf), np.full((n, 3), -np.inf), np.zeros(n, int)
    np.minimum.at(lo, own, low[pieces])
    np.maximum.at(hi, own, high[pieces])
    kind[own] = key[:, 3]
    alive = np.ones(n, bool)
    reach = lambda k: np.where(alive & (kind == kind[k]) & (np.arange(n) != k), np.linalg.norm(np.maximum(hi, hi[k]) - np.minimum(lo, lo[k]), axis=1) / 2, np.inf)
    best = np.array([reach(k) for k in range(n)])
    while True:
        a, b = np.unravel_index(best.argmin(), best.shape)
        if best[a, b] > WIDE:
            break
        lo[a], hi[a] = np.minimum(lo[a], lo[b]), np.maximum(hi[a], hi[b])
        own[own == b], alive[b] = a, False
        best[b], best[:, b] = np.inf, np.inf
        best[a] = reach(a)
        best[:, a] = best[a]
    names, own = np.unique(own, return_inverse=True)
    group = np.full(count, -1)
    group[pieces] = own.reshape(-1)
    return group, (lo[names] + hi[names]) / 2, np.linalg.norm(hi[names] - lo[names], axis=1) / 2


def soften(a):
    """A broken edge takes its light from the broad faces beside it, and what is round is lit all round. Then the
    faces share their corners."""
    p, i = a["p"].astype(float), a["i"]
    area = np.linalg.norm(np.cross(p[i[:, 1]] - p[i[:, 0]], p[i[:, 2]] - p[i[:, 0]]), axis=1)
    # A face is a fan from its first corner, which no other face has. Each corner weighs as much as all of it.
    weight = np.zeros(len(p))
    weight[i] = np.bincount(i[:, 0], area, len(p))[i[:, 0]][:, None]
    key = np.concatenate([np.round(a["p"] * 5000), np.round(a["uv"] * 2000), np.round(a["c"][:, :3] * 200)], 1).astype(np.int64)
    _, spot = np.unique(key, axis=0, return_inverse=True)
    order = np.lexsort((-weight, spot.reshape(-1)))
    spot, n = spot.reshape(-1)[order], a["n"].astype(float)
    ends = np.flatnonzero(np.diff(spot, append=-1)) + 1
    start = 0
    for end in ends:
        left = list(order[start:end])
        start = end
        while len(left) > 1:
            first = left[0]
            near = [k for k in left if n[k] @ n[first] > 0.64]  # Less than fifty degrees.
            broad = [k for k in near if weight[k] * 3 >= weight[first]]
            way = sum(n[k] * weight[k] for k in broad)
            long = np.linalg.norm(way)
            if long > 0:
                a["n"][near] = way / long
            left = [k for k in left if k not in near]
    return a


def part(a, faces):
    """Only these faces, with the corners that they use."""
    used, back = np.unique(a["i"][faces], return_inverse=True)
    return {k: v[used] for k, v in a.items() if k != "i"} | {"i": back.reshape(-1, 3).astype(np.uint32)}


def weld(name, a):
    """Corners that are the same in all that the game reads become one."""
    if name in PLAIN:
        a["uv"] = np.zeros_like(a["uv"])
    a["p"] = np.round(a["p"].astype(float), 4).astype(np.float32)
    key = np.concatenate([np.round(a["p"].astype(float) * 1e4), np.round(a["n"] * 127), np.round(a["uv"].astype(float) * 4000), np.round(a["c"] / 4 * 255)], 1).astype(np.int64)
    _, first, back = np.unique(key, axis=0, return_index=True, return_inverse=True)
    # In the order that the faces come to them, so that the graphics card has each at hand when it is wanted again.
    i = back.reshape(-1)[a["i"]]
    i = i[(i[:, 0] != i[:, 1]) & (i[:, 1] != i[:, 2]) & (i[:, 2] != i[:, 0])]
    seen, at = np.unique(i, return_index=True)
    turn = seen[np.argsort(at)]
    new = np.zeros(len(first), np.int64)
    new[turn] = np.arange(len(turn))
    return {k: v[first[turn]] for k, v in a.items() if k != "i"} | {"i": new[i].astype(np.uint32)}
