"""Wings of real feathers, in the millimetres of body.py. Only numpy.

The tips of the great feathers stand where they stood on the first statues, so that the outline over
the roofs is the one the city knows. Between them lie shorter ones, and over them the coverts, in
rows that lie on each other like slates, on the front and on the back.
"""

import numpy as np

from field import curve, smoothstep


def unit(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v, axis=-1, keepdims=True)


def join(parts):
    base = np.cumsum([0] + [len(v) for v, _ in parts])
    return np.concatenate([v for v, _ in parts]), np.concatenate([t + b for (_, t), b in zip(parts, base)])


def skin(P):
    """Closes rings of points into a tube with two ends. Outwards if the rings turn that way."""
    rows, n = P.shape[:2]
    i = np.arange(rows * n).reshape(rows, n)
    j = np.roll(i, -1, 1)
    a, b, c, d = i[:-1], j[:-1], i[1:], j[1:]
    T = [np.stack([a, b, c], -1).reshape(-1, 3), np.stack([b, d, c], -1).reshape(-1, 3)]
    V = np.concatenate([P.reshape(-1, 3), P[0].mean(0)[None], P[-1].mean(0)[None]])
    k = rows * n
    T += [np.column_stack([np.full(n, k), j[0], i[0]]), np.column_stack([np.full(n, k + 1), i[-1], j[-1]])]
    T = np.concatenate(T)
    v = V[T]
    if np.einsum("ij,ij->i", v[:, 0], np.cross(v[:, 1], v[:, 2])).sum() < 0:
        T = T[:, ::-1]
    return V, T


BROAD = curve([0, 0.06, 0.20, 0.42, 0.68, 0.84, 0.93, 0.98, 1.0], [0.16, 0.26, 0.72, 1.0, 0.96, 0.78, 0.52, 0.24, 0.02])
SHORT = curve([0, 0.10, 0.30, 0.55, 0.75, 0.90, 0.97, 1.0], [0.35, 0.66, 0.97, 1.0, 0.92, 0.62, 0.30, 0.02])


def feather(root, tip, width, up, rows=13, across=7, thick=5.0, bow=0.05, curl=0.05, roll=0.0, lead=1, notches=0, seed=0, short=False):
    """One feather: a shaft with a vane on each side, bowed in its plane and curled out of it.

    `up` is the way its face looks; `lead` is the side of the narrow vane."""
    root, tip = np.asarray(root, float), np.asarray(tip, float)
    along = tip - root
    long = np.linalg.norm(along)
    y = along / long
    z = unit(np.asarray(up, float) - y * (y @ np.asarray(up, float)))
    x = np.cross(y, z)
    c, s = np.cos(np.radians(roll)), np.sin(np.radians(roll))
    x, z = x * c + z * s, z * c - x * s
    t = 1 - (1 - np.linspace(0, 1, rows)) ** 1.25
    q = np.linspace(-1, 1, across)
    r = np.random.default_rng(seed)
    half = (SHORT if short else BROAD)(t) * width / 2
    left, right = half * (0.72 if lead < 0 else 1.18), half * (1.18 if lead < 0 else 0.72)
    if notches:  # where the vane has parted
        for _ in range(notches):
            at, side = r.uniform(0.45, 0.88), r.random() < 0.7
            cut = 1 - r.uniform(0.12, 0.30) * np.exp(-(((t - at) / 0.022) ** 2))
            if side:
                left = left * cut
            else:
                right = right * cut
    out = np.where(q[None] < 0, q[None] * left[:, None], q[None] * right[:, None])
    shaft = 0.055 * width * (1 - 0.75 * t)
    lift = shaft[:, None] * np.exp(-((q / 0.16) ** 2))[None] - 0.09 * width * (np.abs(q) ** 1.8)[None] * smoothstep(0, 0.4, t)[:, None]
    body = thick * (1 - 0.72 * np.abs(q) ** 1.5)[None] * (1 - 0.55 * t)[:, None] / 2
    line = root + along * t[:, None] + x * (lead * bow * long * np.sin(np.pi * np.clip(t, 0, 1)) )[:, None] + z * (curl * long * t**2)[:, None]
    face = line[:, None] + x * out[..., None] + z * (lift + body)[..., None]
    back = line[:, None] + x * out[..., None] + z * (lift * np.where(np.abs(q) < 0.3, -0.7, 1.0) - body)[..., None]
    return skin(np.concatenate([face, back[:, ::-1][:, 1:-1]], 1))


def tube(path, radii, sides=8, squash=1.0, flat=(0, 0, 1)):
    path, radii = np.asarray(path, float), np.asarray(radii, float)
    way = unit(np.gradient(path, axis=0))
    a = np.linspace(0, 2 * np.pi, sides, endpoint=False)
    rings = []
    z = np.asarray(flat, float)
    for p, w, r in zip(path, way, radii):
        z = z - w * (z @ w)
        z = z / max(np.linalg.norm(z), 1e-9) if np.linalg.norm(z) > 1e-3 else unit(np.cross(w, [0.3, 1, 0.2]))
        x = np.cross(w, z)
        rings.append(p + np.cos(a)[:, None] * x * r + np.sin(a)[:, None] * z * r * squash)
    return skin(np.array(rings))


def mix(points, n):
    """Even steps along a broken line."""
    p = np.asarray(points, float)
    t = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    q = np.linspace(0, t[-1], n)
    return np.column_stack([np.interp(q, t, p[:, k]) for k in range(p.shape[1])])


def wing(arm, tips, width, cup=0.00036, seed=0, between=1, fine=1.0, turned=0.0):
    """A left wing. `arm` runs from the shoulder over the elbow and the wrist to the end of the hand,
    `tips` from the feather beyond the hand to the one next to the body, both in x and y; `arm`
    has its depth as well."""
    arm = np.asarray(arm, float)
    root = arm[0]
    r = np.random.default_rng(seed)

    def deep(P):  # the wing is cupped, away from the front
        far = np.linalg.norm(P[..., :2] - root[:2], axis=-1)
        return root[2] - cup * far**2 + turned * (P[..., 0] - root[0])

    great = []
    for k, tip in enumerate(tips):
        great.append((tip, 1.0))
        if k + 1 < len(tips):
            for j in range(between):
                q = (j + 1) / (between + 1)
                a, b = np.asarray(tip, float), np.asarray(tips[k + 1], float)
                m = a * (1 - q) + b * q
                great.append((root[:2] + (m - root[:2]) * 1.0, 0.0))
    n = len(great)
    base = mix(arm[::-1], 60)
    # The great feathers spring from the hand and the forearm, close at the hand.
    where = np.linspace(0, 1, n) ** 1.25 * 0.86
    origin = base[(where * 59).astype(int)]
    parts, ends = [], []
    rows, across = int(round(15 * fine)), 7 if fine > 0.8 else 5
    for k, ((tip, full), at) in enumerate(zip(great, origin)):
        end = np.array([tip[0], tip[1], 0.0])
        end[2] = deep(end) - 2.0 * k
        start = at + [0, 0, -1.6 * k]
        ends.append(end)
        parts.append(feather(start, end, width * (1.0 if full else 0.94), (0, 0.0, 1), rows, across, 6.5, 0.035, -0.05, 9, 1, 2 if fine > 0.8 else 0, seed * 97 + k))
    ends = np.array(ends)

    def row(count, share, broad, off, long_seed, scatter, turn, start=0.0, stop=0.95, thick=4.5):
        for face in (1, -1):
            q = np.linspace(start, stop, count)
            for k, v in enumerate(q):
                a = base[int(v * 59)]
                e = np.array([np.interp(v / 0.95 * (n - 1), np.arange(n), ends[:, j]) for j in range(3)])
                go = (e - a) * share * r.uniform(1 - scatter, 1 + scatter)
                lay = np.array([0, 0, face * off])
                tip = a + go + lay * 0.55
                tip[2] += (deep(tip) - deep(a)) * 0.6
                parts.append(feather(a + lay, tip, broad * r.uniform(0.94, 1.06), (0, 0, face), max(5, int(round(9 * fine))), 5, thick, 0.03 * face, -0.03, 8 * face, face, 0, long_seed + k, True))

    count = int(round(1.25 * n))
    row(count, 0.50, width * 0.76, 9.0, seed + 1000, 0.05, 0, 0.10, 0.97)
    row(count + 1, 0.30, width * 0.66, 14.0, seed + 2000, 0.07, 0, 0.07, 0.98)
    if fine > 0.6:
        row(count + 3, 0.165, width * 0.52, 18.0, seed + 3000, 0.09, 0, 0.04, 1.0)
    # The arm itself, with scales of small feathers over it.
    steps = 16
    line = mix(arm, steps)
    s = np.linspace(0, 1, steps)
    parts.append(tube(line, ARM(s), 10, 0.85))
    if fine > 0.7:
        for ring in range(steps - 2):
            p, w = line[ring + 1], unit(line[min(ring + 2, steps - 1)] - line[ring])
            thick = ARM(s[ring + 1])
            for j in range(7):
                a = 2 * np.pi * (j + 0.5 * (ring % 2)) / 7
                x = unit(np.cross(w, [0, 0, 1.0]))
                z = np.cross(x, w)
                o = x * np.cos(a) + z * np.sin(a) * 0.85
                down = unit(w * 0.30 + unit(ends[n // 2] - p) * 0.9)
                go = unit(down - o * (down @ o) * 0.8)
                parts.append(feather(p + o * thick * 0.96 - go * thick * 0.4, p + o * thick * 0.80 + go * thick * 1.9, thick * 1.35, o, 6, 5, 3.0, 0, 0.0, 0, 1, 0, ring * 7 + j, True))
    # The long feathers of the shoulder, over the place where the wing leaves the back.
    inner = ends[-1]
    for face in (1, -1):
        for k in range(5):
            q = k / 4
            a = line[1] * (1 - q) + line[4] * q + [0, 0, face * 30]
            go = unit(inner * (1 - 0.35 * q) + ends[n // 2] * 0.35 * q - a)
            tip = a + go * (150 - 20 * abs(k - 2)) + [0, 0, -face * 14]
            parts.append(feather(a, tip, width * 0.78, (0, 0, face), max(6, int(10 * fine)), 5, 5.0, 0.02 * face, -0.03, 6 * face, face, 0, seed + 4000 + k, True))
    return join(parts)


ARM = curve([0, 0.12, 0.3, 0.5, 0.65, 0.85, 1.0], [46, 43, 34, 27, 24, 17, 7])


def mirrored(mesh):
    V, T = mesh
    return V * [-1, 1, 1], T[:, ::-1]


def spots(points):
    """The first statues' places over the street, in metres, as x and y of a left wing."""
    return [(x / 0.012, (y - 3.0) / 0.012) for x, y in points]


def dawn(fine=1.0):
    tips = spots([(2.5, 27.0), (3.55, 26.0), (4.35, 24.65), (4.80, 22.9), (4.52, 21.0), (3.9, 19.5)])
    w = wing([(52, 1420, -78), (112, 1500, -112), (166, 1668, -104), (188, 1776, -96)], tips, 84, seed=3, fine=fine)
    return [w, mirrored(w)]


def seraph(fine=1.0):
    upper = spots([(1.72, 29.8), (2.45, 29.2), (3.1, 28.35), (3.65, 27.2), (3.9, 25.9)])
    middle = spots([(4.15, 25.3), (4.72, 24.2), (4.95, 22.85), (4.78, 21.45), (4.35, 20.2)])
    lower = spots([(2.9, 8.3), (3.6, 10.15), (4.05, 12.2), (4.3, 14.4), (4.25, 16.4)])
    parts = [
        wing([(44, 1470, -84), (100, 1580, -104), (126, 1780, -98), (138, 1930, -92)], upper, 86, seed=11, fine=fine, cup=0.00016),
        wing([(54, 1400, -74), (130, 1430, -98), (214, 1560, -92), (262, 1660, -86)], middle, 84, seed=12, fine=fine, cup=0.00026),
        wing([(56, 1345, -72), (112, 1250, -98), (164, 1040, -92), (186, 890, -84)], lower, 88, seed=13, fine=fine, cup=0.00010),
    ]
    return parts + [mirrored(p) for p in parts]
