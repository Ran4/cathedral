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
    """Puts meshes together: points, triangles, and for feathers what `feather` says of each point."""
    base = np.cumsum([0] + [len(p[0]) for p in parts])
    out = [np.concatenate([p[0] for p in parts]), np.concatenate([p[1] + b for p, b in zip(parts, base)])]
    return (*out, *(np.concatenate([p[k] for p in parts]) for k in range(2, len(parts[0]))))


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


BROAD = curve([0, 0.06, 0.20, 0.42, 0.68, 0.82, 0.90, 0.955, 0.985, 1.0], [0.20, 0.30, 0.74, 1.0, 0.97, 0.86, 0.70, 0.49, 0.28, 0.0])
SHORT = curve([0, 0.10, 0.30, 0.55, 0.75, 0.88, 0.95, 0.985, 1.0], [0.45, 0.72, 0.97, 1.0, 0.94, 0.75, 0.52, 0.29, 0.0])
VANE = {7: [-1, -0.56, -0.13, 0, 0.13, 0.56, 1], 5: [-1, -0.16, 0, 0.16, 1], 4: [-1, -0.33, 0.33, 1], 3: [-1, 0, 1]}


def feather(root, tip, width, up, rows=12, across=7, thick=5.0, bow=0.05, curl=0.05, roll=0.0, lead=1, notches=0, seed=0, short=False, shell=False):
    """One feather: a raised shaft with a vane on each side, bowed in its plane and curled out of it.

    `up` is the way its face looks; `lead` is the side of the narrow vane. A shell has no back, for
    feathers that lie on others. With each point goes how far it is across and along the feather,
    in millimetres, and which feather it is."""
    root, tip = np.asarray(root, float), np.asarray(tip, float)
    along = tip - root
    long = np.linalg.norm(along)
    y = along / long
    z = unit(np.asarray(up, float) - y * (y @ np.asarray(up, float)))
    x = np.cross(y, z)
    c, s = np.cos(np.radians(roll)), np.sin(np.radians(roll))
    x, z = x * c + z * s, z * c - x * s
    end = [0.88, 0.94, 0.975, 0.993, 1.0] if rows > 8 else [0.90, 0.97, 1.0] if rows > 5 else [0.93, 1.0]
    t = np.concatenate([np.linspace(0, 0.80 if rows > 8 else 0.76, rows - len(end)), end])
    q = np.array(VANE[across], float)
    r = np.random.default_rng(seed)
    half = (SHORT if short else BROAD)(t) * width / 2
    left, right = half * (0.74 if lead < 0 else 1.16), half * (1.16 if lead < 0 else 0.74)
    for _ in range(notches):  # where the vane has parted
        k, side = r.integers(rows // 2 - 1, rows - 4), r.random() < 0.7
        (left if side else right)[k] *= 1 - r.uniform(0.14, 0.30)
    out = np.where(q[None] < 0, q[None] * left[:, None], q[None] * right[:, None])
    shaft = 0.078 * width * (1 - 0.72 * t)
    lift = shaft[:, None] * (np.abs(q) < 0.05)[None] - 0.10 * width * (np.abs(q) ** 1.8)[None] * smoothstep(0, 0.4, t)[:, None]
    body = thick * (1 - 0.80 * np.abs(q) ** 1.5)[None] * (1 - 0.65 * t)[:, None] / 2
    line = root + along * t[:, None] + x * (lead * bow * long * np.sin(np.pi * t))[:, None] + z * (curl * long * t**2)[:, None]
    face = line[:, None] + x * out[..., None] + z * (lift + body)[..., None]
    n = len(q)
    if shell:
        i = np.arange(rows * n).reshape(rows, n)
        a, b, d, e = i[:-1, :-1].ravel(), i[:-1, 1:].ravel(), i[1:, :-1].ravel(), i[1:, 1:].ravel()
        T = np.concatenate([np.column_stack([a, b, d]), np.column_stack([b, e, d])])
        V, wide = face.reshape(-1, 3), out
    else:
        back = line[:, None] + x * out[..., None] + z * (np.where(np.abs(q) < 0.05, -shaft[:, None] * 0.8, lift) - body)[..., None]
        V, T = skin(np.concatenate([face, back[:, ::-1][:, 1:-1]], 1))
        wide = np.concatenate([out, out[:, ::-1][:, 1:-1]], 1)
    L = np.column_stack([wide.ravel(), np.repeat(t * long, wide.shape[1]), np.full(wide.size, float(seed))])
    if not shell:
        L = np.concatenate([L, [[0, 0, seed], [0, long, seed]]])
    return V, T, L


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


def limb(line, radii, sides, seed):
    V, T = tube(line, radii, sides, 0.92)
    step = np.repeat(np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]), sides)
    L = np.column_stack([np.tile(np.arange(sides) * 12.0, len(line)), step, np.full(len(step), float(seed))])
    return V, T, np.concatenate([L, [[0, 0, seed], [0, step[-1], seed]]])


def wing(arm, tips, width, cup=0.00036, seed=0, level="near"):
    """A left wing. `arm` runs from the shoulder over the elbow and the wrist to the end of the hand,
    `tips` from the feather beyond the hand to the one next to the body, in x and y."""
    arm = np.asarray(arm, float)
    root = arm[0]
    r = np.random.default_rng(seed)
    near, mid = level == "near", level == "mid"

    def deep(P):  # the wing is cupped, away from the front
        return root[2] - cup * np.linalg.norm(P[..., :2] - root[:2], axis=-1) ** 2

    great = []
    for k, tip in enumerate(tips):
        great.append((np.asarray(tip, float), 1.0))
        if k + 1 < len(tips):
            m = (np.asarray(tip, float) + np.asarray(tips[k + 1], float)) / 2
            great.append((root[:2] + (m - root[:2]) * r.uniform(0.965, 1.03), 0.0))
    n = len(great)
    base = mix(arm[::-1], 60)
    # The great feathers spring from the hand and the forearm, close at the hand.
    where = np.linspace(0.10, 1, n) ** 1.2 * 0.88
    origin = base[(where * 59).astype(int)]
    parts, ends = [], []
    rows, across = (12, 7) if near else (8, 5) if mid else (5, 3)
    for k, ((tip, full), at) in enumerate(zip(great, origin)):
        end = np.array([tip[0], tip[1], 0.0])
        end[2] = deep(end) - 2.0 * k
        start = at + [0, 0, -1.6 * k]
        ends.append(end)
        broad = width * (1.0 if full else 0.93) * np.clip(np.linalg.norm(end - start) / 330, 0.62, 1.0)
        parts.append(feather(start, end, broad, (0, 0, 1), rows, across, 6.0, 0.035, -0.05, 9, 1, r.integers(0, 3) if near else 0, seed * 97 + k))
    ends = np.array(ends)

    def row(count, share, broad, off, first, scatter, start, stop):
        for face in (1, -1):
            for k, v in enumerate(np.linspace(start, stop, count)):
                a = base[int(v * 59)]
                e = np.array([np.interp(v / 0.95 * (n - 1), np.arange(n), ends[:, j]) for j in range(3)])
                go = (e - a) * share * r.uniform(1 - scatter, 1 + scatter)
                lay = np.array([0, 0, face * off])
                tip = a + go + lay * 0.55
                tip[2] += (deep(tip) - deep(a)) * 0.6
                parts.append(feather(a + lay, tip, broad * r.uniform(0.94, 1.06), (0, 0, face), 7 if near else 5, 5 if near else 3, 4.5, 0.03 * face, -0.03, 8 * face, face, 0, first + k + 500 * (face < 0), True, True))

    count = int(round(1.25 * n))
    if level != "far":
        row(count, 0.50, width * 0.80, 9.0, seed * 97 + 1000, 0.05, 0.10, 0.97)
        row(count + 1, 0.31, width * 0.70, 15.0, seed * 97 + 2000, 0.07, 0.07, 0.98)
    if near:
        row(count + 3, 0.17, width * 0.56, 20.0, seed * 97 + 3000, 0.09, 0.03, 1.0)
    # The arm itself, with small feathers over it like the scales of a fish.
    steps = 18 if near else 8
    line = mix(arm, steps)
    s = np.linspace(0, 1, steps)
    parts.append(limb(line, ARM(s) * (1.0 if near else 1.14), 10 if near else 7, seed * 97 + 90))
    if near:
        inner = ends[-1]
        for ring in range(steps - 1):
            p, w = line[ring], unit(line[ring + 1] - line[max(ring - 1, 0)])
            thick = ARM(s[ring])
            x = unit(np.cross(w, [0, 0, 1.0]))
            z = np.cross(x, w)
            sides = 8 if thick > 30 else 7
            for j in range(sides):
                a = 2 * np.pi * (j + 0.5 * (ring % 2)) / sides
                o = x * np.cos(a) + z * np.sin(a) * 0.92
                # Out along the wing near the hand, and down over the back near the body.
                q = s[ring]
                aim = unit(unit(ends[int((1 - q) * (n - 1))] - p) * 0.8 + w * 0.55 * q)
                go = unit(aim - unit(o) * (aim @ unit(o)))
                parts.append(feather(p + o * thick * 1.00 - go * 6, p + o * thick * 1.05 + go * max(thick * 1.75, 30), max(thick * 1.25, 22), o, 5, 4, 3.0, 0, -0.06, 0, 1, 0, seed * 97 + 4000 + ring * 9 + j, True, True))
        # The long feathers of the shoulder, over the place where the wing leaves the back.
        for face in (1, -1):
            for k in range(7):
                q = k / 6
                a = line[1] * (1 - q) + line[6] * q + [0, 0, face * ARM(s[3]) * 0.9]
                go = unit(inner * (1 - 0.35 * q) + ends[n // 2] * 0.35 * q - a)
                tip = a + go * (165 - 14 * abs(k - 2)) + [0, 0, -face * 20]
                parts.append(feather(a, tip, width * 0.80, (0, 0, face), 7, 5, 5.0, 0.02 * face, -0.03, 6 * face, face, 0, seed * 97 + 8000 + k + 20 * (face < 0), True, True))
    return join(parts)


ARM = curve([0, 0.10, 0.26, 0.46, 0.65, 0.85, 1.0], [58, 53, 39, 29, 24, 17, 8])


def mirrored(mesh):
    V, T, L = mesh
    return V * [-1, 1, 1], T[:, ::-1], L + [0, 0, 20000]


def spots(points):
    """The first statues' places over the street, in metres, as x and y of a left wing."""
    return [(x / 0.012, (y - 3.0) / 0.012) for x, y in points]


def dawn(level="near"):
    tips = spots([(2.5, 27.0), (3.55, 26.0), (4.35, 24.65), (4.80, 22.9), (4.52, 21.0), (3.9, 19.5)])
    w = wing([(52, 1420, -78), (112, 1500, -112), (166, 1668, -104), (188, 1776, -96)], tips, 84, seed=3, level=level)
    return [w, mirrored(w)]


def seraph(level="near"):
    upper = spots([(1.72, 29.8), (2.45, 29.2), (3.1, 28.35), (3.65, 27.2), (3.9, 25.9)])
    middle = spots([(4.15, 25.3), (4.72, 24.2), (4.95, 22.85), (4.78, 21.45), (4.35, 20.2)])
    lower = spots([(2.9, 8.3), (3.6, 10.15), (4.05, 12.2), (4.3, 14.4), (4.25, 16.4)])
    parts = [
        wing([(44, 1470, -84), (100, 1580, -104), (126, 1780, -98), (138, 1930, -92)], upper, 86, 0.00016, 11, level),
        wing([(54, 1400, -74), (130, 1430, -98), (214, 1560, -92), (262, 1660, -86)], middle, 84, 0.00026, 12, level),
        wing([(56, 1345, -72), (112, 1250, -98), (164, 1040, -92), (186, 890, -84)], lower, 88, 0.00010, 13, level),
    ]
    return parts + [mirrored(p) for p in parts]
