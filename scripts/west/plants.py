"""What grows on the plots: a pear tree that came up by itself, and what people eat."""
from math import cos, pi, sin

import numpy as np

from kit import UP, unit, vec
from wares import colour

BARK = vec(0.36, 0.33, 0.29)
PEAR = [vec(0.060, 0.082, 0.026), vec(0.078, 0.100, 0.030), vec(0.045, 0.064, 0.022), vec(0.110, 0.108, 0.032)]
SOIL = vec(0.030, 0.021, 0.014)


def blade(k, a, b, side, tone, fold=0.25, both=True):
    """A leaf from `a` to `b`, folded along its middle, and `side` from there to its edge."""
    m = k.leaf
    m.shift = np.zeros(2)
    middle = a + (b - a) * 0.45
    up = unit(np.cross(b - a, side))
    up = up if up[1] >= 0 else -up
    l, r = middle - side + up * fold * np.linalg.norm(side), middle + side + up * fold * np.linalg.norm(side)
    for face in (1, -1) if both else (1,):
        m.brush = colour(tone * (1.0 if face > 0 else 0.62))
        for e, way in ((l, -1), (r, 1)):
            n = (up - unit(side) * way * fold) * face
            m.face([a, e, b], n, [(0, 0)] * 3, tones=[0.62, 1.0, 0.95])


def limb(k, points, radii, sides, tone):
    """A stem through some places, round and with its bark."""
    m = k.oak
    k.tint(m, tone, 0.06)
    points = [np.asarray(p, float) for p in points]
    rings, run, front = [], 0.0, vec(0, 0, 1)
    for i, (p, r) in enumerate(zip(points, radii)):
        axis = unit(points[min(i + 1, len(points) - 1)] - points[max(i - 1, 0)])
        across = np.cross(axis, front)
        across = unit(across if np.linalg.norm(across) > 1e-3 else np.cross(axis, vec(1, 0, 0)))
        front = np.cross(across, axis)
        run += np.linalg.norm(p - points[i - 1]) if i else 0.0
        ways = [front * cos(a) + across * sin(a) for a in np.linspace(0, 2 * pi, sides + 1)]
        rings.append([(p + w * r * (1 + 0.10 * sin(3 * j + 1.7 * i)), w, (2 * pi * max(radii[0], 0.03) * j / sides, -run)) for j, w in enumerate(ways)])
    for a, b in zip(rings, rings[1:]):
        for j in range(sides):
            q = [a[j], a[j + 1], b[j + 1], b[j]]
            m.face([c[0] for c in q], q[0][1] + q[1][1], [c[2] for c in q], [c[1] for c in q], tones=[0.82 + 0.25 * sin(5 * j) ** 2 for _ in q])


def pear_tree(k, f, r, leaves=1450):
    """A pear tree of some twenty years. It was somebody's core once, so nobody has pruned it, and it leans towards the
    light, away from the stack beside it."""
    lean = vec(-0.35, 0, 0.12)
    at = lambda x, y, z: f.at(x, y, z)
    trunk = [at(0, -0.2, 0), at(-0.03, 0.35, 0.02), at(-0.14, 1.0, 0.0), at(-0.16, 1.7, 0.08), at(-0.30, 2.35, 0.10)]
    limb(k, trunk, [0.21, 0.155, 0.13, 0.12, 0.115], 9, BARK)
    fork, twigs = trunk[-1], []
    for n in range(7):
        a = 2 * pi * (n + r.uniform(-0.25, 0.25)) / 7
        rise, wide = r.uniform(1.5, 2.6), r.uniform(0.9, 1.7)
        way = lambda t: fork + f.way(cos(a) * wide * t + lean[0] * t, rise * (0.35 * t + 0.65 * t * t) + 0.12 * t, sin(a) * wide * t + lean[2] * t)
        path = [way(t) for t in (0.0, 0.35, 0.7, 1.0)]
        limb(k, path, [0.085, 0.062, 0.042, 0.018], 6, BARK * 1.05)
        for i, t in enumerate((0.34, 0.46, 0.58, 0.70, 0.82, 0.93)):
            # Now to one side and now to the other, so that the crown is full.
            b = a + (1 if i % 2 else -1) * r.uniform(0.5, 1.6)
            root = way(t)
            tip = root + f.way(cos(b) * r.uniform(0.55, 1.05), r.uniform(0.05, 0.70), sin(b) * r.uniform(0.55, 1.05))
            limb(k, [root, (root + tip) / 2 + UP * 0.05, tip], [0.028, 0.018, 0.007], 4, BARK * 1.1)
            twigs.append((root, tip))
        twigs.append((path[-2], path[-1]))
    # A leaf begins close to its twig, or it hangs in the air.
    for n in range(leaves):
        a, b = twigs[int(r.integers(len(twigs)))]
        d = unit(r.normal(size=3)) * r.uniform(0.02, 0.12)
        p = a + (b - a) * r.uniform(0.25, 1.0) + d
        out = unit(d + UP * r.uniform(-0.5, 0.3))
        long = r.uniform(0.19, 0.29)
        side = unit(np.cross(out, unit(r.normal(size=3)))) * long * 0.34
        deep = 0.55 + 0.45 * min(1.0, np.linalg.norm(p - (fork + UP * 1.3)) / 1.6)
        blade(k, p, p + out * long - UP * long * 0.35, side, PEAR[int(r.integers(4))] * r.uniform(0.8, 1.2) * deep)
    for n in range(16):
        a, b = twigs[int(r.integers(len(twigs)))]
        g = f.on()
        g.o = a + (b - a) * r.uniform(0.4, 1.0) - UP * 0.085
        k.leaf.brush, k.leaf.shift = colour(vec(0.205, 0.175, 0.045) * r.uniform(0.8, 1.15)), np.zeros(2)
        k.lathe(k.leaf, g, [(0.0, -0.045), (0.038, -0.02), (0.034, 0.02), (0.012, 0.06), (0.0, 0.065)], 6)
    # Those that have fallen.
    for n in range(7):
        g = f.on(r.uniform(-1.6, 0.8), 0.03, r.uniform(-1.4, 1.4), pitch=70, turn=r.uniform(0, 360))
        k.leaf.brush = colour(vec(0.170, 0.120, 0.035) * r.uniform(0.6, 1.1))
        k.lathe(k.leaf, g, [(0.0, -0.045), (0.038, -0.02), (0.034, 0.02), (0.0, 0.065)], 5)


def bed(k, plot, x, z, r, high=0.13):
    """Dug earth, heaped a little, along Z."""
    m = k.leaf
    m.shift = np.zeros(2)
    n = max(2, round((z[1] - z[0]) / 0.55))
    zs = np.linspace(*z, n + 1)
    rows = [(x[0], -0.03), (x[0] + 0.12, high), ((x[0] + x[1]) / 2, high * 1.12), (x[1] - 0.12, high), (x[1], -0.03)]
    p = [[plot.at(u + r.uniform(-0.03, 0.03), y + (r.uniform(-0.02, 0.02) if y > 0 else 0), v) for u, y in rows] for v in zs]
    for a, b in zip(p, p[1:]):
        for i in range(len(rows) - 1):
            m.brush = colour(SOIL * r.uniform(0.8, 1.2))
            q = [a[i], a[i + 1], b[i + 1], b[i]]
            n_ = np.cross(q[1] - q[0], q[3] - q[0])
            m.face(q, n_ if n_[1] > 0 else -n_, [(0, 0)] * 4, tones=[1.0 if 0 < j < 4 else 0.7 for j in (i, i + 1, i + 1, i)])
    # Its two ends.
    for ring in (p[0], p[-1]):
        m.brush = colour(SOIL * 0.75)
        m.face(ring, plot.f.z * (-1 if ring is p[0] else 1), [(0, 0)] * len(ring))


def cabbage(k, f, r, wide=0.24):
    tone = vec(0.072, 0.098, 0.046) * r.uniform(0.85, 1.2)
    for n in range(7):
        a = 2 * pi * n / 7 + r.uniform(-0.2, 0.2)
        out = f.way(cos(a), 0, sin(a))
        side = np.cross(out, UP) * wide * 0.42
        blade(k, f.at(0, 0.03, 0), f.at(0, 0, 0) + out * wide * r.uniform(0.85, 1.1) + UP * r.uniform(0.07, 0.15), side, tone * r.uniform(0.8, 1.1), 0.5, both=False)
    k.leaf.brush = colour(tone * 1.35)
    k.lathe(k.leaf, f, [(wide * 0.42, 0.05), (wide * 0.44, 0.13), (wide * 0.26, 0.21), (0.0, 0.235)], 7)


def leek(k, f, r):
    tone = vec(0.088, 0.118, 0.052) * r.uniform(0.85, 1.2)
    a0 = r.uniform(0, pi)
    for n in range(4):
        a = a0 + (pi if n % 2 else 0) + r.uniform(-0.2, 0.2)
        out = f.way(cos(a), 0, sin(a))
        blade(k, f.at(0, 0.0, 0), f.at(0, 0.34 + 0.05 * n, 0) + out * (0.20 - 0.03 * n), np.cross(out, UP) * 0.034, tone, 0.4)


def beans(k, f, r, high=2.05, poles=5):
    """Beans up some poles that are tied together at the top."""
    top = f.at(0, high - 0.15, 0)
    for n in range(poles):
        a = 2 * pi * n / poles + 0.3
        foot = f.at(0.42 * cos(a), -0.1, 0.42 * sin(a))
        tip = top + (top - foot) * 0.12
        k.pole(foot, tip, 0.017, vec(0.62, 0.52, 0.40), n=4, ends=False)
        for t in np.arange(0.08, 0.95, 0.10):
            for _ in range(2):
                b = r.uniform(0, 2 * pi)
                out = f.way(cos(b), 0, sin(b))
                p = foot + (tip - foot) * t
                blade(k, p, p + out * r.uniform(0.15, 0.23) - UP * 0.06, np.cross(out, UP) * 0.080, vec(0.060, 0.092, 0.030) * r.uniform(0.75, 1.25), 0.3)
    k.lashing(top, UP, 0.045, 0.07)


def weeds(k, f, r, n=6, high=0.45):
    """Nettles by a wall."""
    for _ in range(n):
        g = f.on(r.uniform(-0.45, 0.45), 0, r.uniform(-0.10, 0.10))
        tall, a0 = high * r.uniform(0.6, 1.1), r.uniform(0, pi)
        for t in (0.35, 0.6, 0.85, 1.0):
            for way in (0, pi):
                a = a0 + way + t * 3
                out = g.way(cos(a), 0, sin(a))
                p = g.at(0, tall * t, 0)
                blade(k, p, p + out * 0.11 * (1.25 - t * 0.6) - UP * 0.03, np.cross(out, UP) * 0.032, vec(0.045, 0.070, 0.028) * r.uniform(0.8, 1.2), 0.3)
