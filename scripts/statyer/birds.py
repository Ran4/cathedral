"""What birds leave behind: thin white splashes and runs, laid on whatever they fell on. In Blender."""

import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree


def splashes(V, T, seed, spots, runs):
    """`spots` are places seen from above, x, z, how wide, how many and from which height. `runs` go
    down an upright side: x and z of the middle they hang round, the height they start at, how many
    metres they reach, how many there are and which turns they keep to."""
    r = np.random.default_rng(seed)
    tree = BVHTree.FromPolygons(V.tolist(), T.tolist())
    P, F = [], []

    def lay(rows):
        """Rows of points on the surface, some of them missing, into a strip."""
        base = len(P)
        n = len(rows[0])
        P.extend(q for row in rows for q in row)
        for i in range(len(rows) - 1):
            for j in range(n - 1):
                a, b, c, d = base + i * n + j, base + i * n + j + 1, base + (i + 1) * n + j, base + (i + 1) * n + j + 1
                F.extend([(a, c, b), (b, c, d)])

    def hit(o, d, far):
        p, n, _, _ = tree.ray_cast(Vector(o), Vector(d), far)
        if p is None:
            return None, None
        n = n if n.dot(Vector(d)) < 0 else -n
        return np.array(p + n * 0.010), np.array(n)

    for x, z, wide, count, top in spots:
        for _ in range(count):
            cx, cz = x + r.normal(0, wide * 0.5), z + r.normal(0, wide * 0.5)
            size, sides = r.uniform(0.030, 0.085), 9
            middle, n = hit((cx, top, cz), (0, -1, 0), 40)
            if middle is None or n[1] < 0.35:
                continue
            ring, whole = [], True
            for k in range(sides + 1):
                a = 2 * np.pi * (k % sides) / sides
                q = size * (0.75 + 0.45 * np.sin(k % sides * 2.4 + cx * 9) ** 2)
                p, _ = hit((cx + np.cos(a) * q, top, cz + np.sin(a) * q), (0, -1, 0), 40)
                whole &= p is not None and abs(p[1] - middle[1]) < size * 1.2
                ring.append(p)
            if whole:  # not over an edge
                lay([[middle] * (sides + 1), ring])
    for x, z, top, long, count, (first, last) in runs:
        for _ in range(count):
            a = r.uniform(first, last)
            way = np.array([np.cos(a), 0, np.sin(a)])
            side = np.array([-way[2], 0, way[0]])
            y, end, wide = top + r.uniform(-0.05, 0.10), long * r.uniform(0.3, 1.0), r.uniform(0.014, 0.034)
            rows, last_p = [], None
            for k in range(int(end / 0.07) + 2):
                t = k * 0.07 / end
                half = wide * (0.50 + 0.9 * np.exp(-(((t - 0.12) / 0.14) ** 2)) - 0.42 * t) * (0.75 + 0.45 * np.sin(k * 1.9 + a * 5)) * min(1, 0.25 + k * 0.5)
                shift = 0.012 * np.sin(k * 0.8 + a * 3)
                row = []
                for s in (-1, 0, 1):
                    o = np.array([x, y - k * 0.07, z]) + way * 9 + side * (shift + s * half)
                    p, _ = hit(o, -way, 9)
                    row.append(p)
                if any(p is None for p in row) or (last_p is not None and np.linalg.norm(row[1] - last_p) > 0.45):
                    break
                last_p = row[1]
                rows.append(row)
            if len(rows) > 2:
                lay(rows)
    return np.array(P), np.array(F)


def of(who, seed):
    """Where they sit on each statue."""
    r = np.random.default_rng(seed + 40)
    around = [(0, 0, 2.52, r.uniform(0.4, 1.2), 3, (a, a + 0.22)) for a in r.uniform(0, 2 * np.pi, 6)]
    ledge = [(np.cos(a) * 3.3, np.sin(a) * 3.0, 0.22, 3, 2.99) for a in r.uniform(0, 2 * np.pi, 9)]
    step = [(np.cos(a) * 4.25, np.sin(a) * 3.87, 0.16, 2, 0.95) for a in r.uniform(0, 2 * np.pi, 6)]
    full = (0, 2 * np.pi)
    if who == "dawn":
        spots = [(0.05, 0.1, 0.7, 12, 24.4), (-1.6, 0.0, 0.5, 6, 21.5), (1.4, 0.2, 0.3, 3, 21.5), (-2.8, -1.0, 0.45, 9, 18.6), (2.0, 1.2, 0.5, 5, 27.5), (-2.0, 1.2, 0.5, 5, 27.5)]
        runs = [(0.05, 0.1, 23.3, 1.1, 8, full), (-1.5, 0.1, 20.0, 1.3, 7, (0.6, 5.6)), (1.4, 0.1, 20.3, 1.0, 4, (0, 3.1)), (-2.8, -0.9, 16.6, 1.3, 6, full)]
    else:
        spots = [(0.0, 0.05, 0.75, 14, 24.6), (-1.6, 0.1, 0.4, 6, 20.6), (1.6, 0.1, 0.4, 6, 20.6)]
        runs = [(0.0, 0.05, 23.7, 1.6, 11, full), (-1.7, 0.1, 19.6, 1.2, 6, (1.6, 4.7)), (1.7, 0.1, 19.6, 1.2, 6, (-1.6, 1.6))]
    return spots + ledge + step, runs + around
