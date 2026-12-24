"""Bellfoot Passage: the porch under the stair of the watch, after `bellfoot_passage_001.png`. One comes in from Bell
Way at the mouth and goes out to the square by an arch in the wall of edicts. On the other side the low wall is open
between two posts of the stair.

The stair itself, the mouth and the ties under the boards are the game's own (`src/city/walking_levels`). Nothing
lower than 2.5 m stands where the walls of the plan were not, but for what the people there have always walked round.
"""
from math import cos, pi, sin

import numpy as np

from mason import UP, Frame, arch, noise, vec
from tower import OAK, PALE, STONE
from watch import RUBBLE

# The two walls as the streets were baked round them: from X to X, how high, and both from Z to Z.
SOUTH, NORTH = (34.45, 35.15, 3.95), (39.95, 40.65, 2.45)
BACK, MOUTH = -176.5, -163.5
# The arch to the square: its middle, half its breadth, where it springs and how much it rises.
MID, HALF, SPRING, RISE = -167.0, 2.1, 1.85, 1.0
ARCH = arch(HALF, SPRING, RISE, 18)
# Where the low wall is open, between the bents of the stair at Z -171.40 and -167.72.
GATE = (-171.26, -167.86)
BENTS = (-171.40, -167.72)
# The table with baskets.
TABLE = (35.15, 35.49, -172.30, -169.95)
WALL = np.array(RUBBLE) * 0.92
FLAG = np.array((0.62, 0.55, 0.47))
LIME = np.array((1.16, 1.00, 0.96))
WICKER = np.array((1.45, 1.16, 0.80))
# The dressed stones have a face each, without the joints that the picture of the tower has.
DRESSED = np.array((1.02, 0.86, 0.67))
# Little sky comes in under the boards, and the shade in the corners is reckoned from that alone. This is for what
# the walls and the paving outside throw back.
INDOORS = 1.70

# The frames of the four faces. Along the first and the third X is Z + 170, along the others the other way.
SQUARE = Frame(34.40, -170.0, -90)
# Chalk is drawn 6 mm before the solid of a wall, so this one lies behind that with its plaster.
INNER = Frame(35.128, -170.0, 90)
SHADE = Frame(39.94, -170.0, -90)
YARD = Frame(40.66, -170.0, 90)


def along(f, z):
    return (z + 170.0) * f.x[2]


def whole(field, cell, least=0.45, hole=0.30):
    """Without the scraps and the pinholes, which look like cut paper: they are smaller than so many square metres."""
    out = field.copy()
    for sign, size in ((1, least), (-1, hole)):
        seen = np.zeros(out.shape, bool)
        for start in zip(*np.nonzero(out * sign > 0)):
            if seen[start]:
                continue
            seen[start] = True
            part, rim = [start], False
            for i, j in part:
                for a, b in ((i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)):
                    if not (0 <= a < out.shape[0] and 0 <= b < out.shape[1]):
                        rim = True
                    elif not seen[a, b] and out[a, b] * sign > 0:
                        seen[a, b] = True
                        part.append((a, b))
            if len(part) * cell * cell < size and (sign > 0 or not rim):
                i, j = np.array(part).T
                out[i, j] = -sign * 0.03
    return out


def flaked(k, f, u, v, keep, base, seed, cell=0.085, thick=0.020):
    """What is left of the plaster on a wall: a ragged edge that stands a finger's breadth proud, and is paler where it
    broke. `keep(u, v)` is how sure it is to be there, about -1 to 1."""
    nu, nv = max(1, round((u[1] - u[0]) / cell)), max(1, round((v[1] - v[0]) / cell))
    us, vs = np.linspace(*u, nu + 1), np.linspace(*v, nv + 1)
    a, b = np.meshgrid(us, vs, indexing="ij")
    p = np.stack([a.ravel() * 0.62, b.ravel() * 0.75, np.full(a.size, 3.1 * seed)], 1)
    field = noise(p * 1.25, seed) * 0.62 + noise(p * 3.3, seed + 1) * 0.42 + noise(p * 8.0, seed + 2) * 0.24 + noise(p * 19.0, seed + 3) * 0.20
    # The foot of a wall has lost it to the damp, all of it and not in scraps.
    field = (field + keep(a.ravel(), b.ravel()) - 2.4 * np.clip(0.95 + 0.25 * noise(p * 1.7, seed + 8) - b.ravel(), 0, 1)).reshape(a.shape)
    field = whole(field, cell)
    k.lime.brush = np.asarray(base, float)
    shift = f.o @ f.x
    # The tone of each corner: damp and smoke, and the pale rim.
    at = f.o + a.reshape(-1, 1) * f.x + b.reshape(-1, 1) * f.y + f.z * thick
    q = np.stack([shift + a.ravel(), b.ravel(), np.full(a.size, float(seed))], 1)
    tone = k.weather(at, np.repeat(f.z[None], len(at), 0), 0.6).mean(1)
    tone = tone * (0.86 + 0.24 * noise(q * (0.9, 0.7, 1), seed + 5) + 0.12 * noise(q * (3.1, 2.3, 1), seed + 6)) * (1 + 0.34 * np.exp(-np.clip(field.ravel(), 0, None) / 0.10))
    tone = tone.reshape(a.shape)
    # Far from an edge one large piece does for nine.
    done = np.zeros((nu, nv), bool)
    for i in range(0, nu - 2, 3):
        for j in range(0, nv - 2, 3):
            if field[i:i + 4, j:j + 4].min() > 0.12:
                done[i:i + 3, j:j + 3] = True
                ring = [(i, j), (i + 3, j), (i + 3, j + 3), (i, j + 3)]
                k.lime.face([f.at(us[r], vs[s], thick) for r, s in ring], f.z, [(shift + us[r], -vs[s]) for r, s in ring], tones=[tone[r] for r in ring])
    for i in range(nu):
        for j in range(nv):
            if done[i, j]:
                continue
            ring = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            h = [field[r] for r in ring]
            if max(h) <= 0:
                continue
            out, tones, cut = [], [], []
            for n in range(4):
                r, r1, s, t = ring[n], ring[(n + 1) % 4], h[n], h[(n + 1) % 4]
                here, there = np.array((us[r[0]], vs[r[1]])), np.array((us[r1[0]], vs[r1[1]]))
                if s > 0:
                    out.append(here)
                    tones.append(tone[r])
                if (s > 0) != (t > 0):
                    w = s / (s - t)
                    out.append(here + (there - here) * w)
                    tones.append(tone[r] * (1 - w) + tone[r1] * w)
                    cut.append((out[-1], s > 0))
            k.lime.face([f.at(x, y, thick) for x, y in out], f.z, [(shift + x, -y) for x, y in out], tones=tones)
            if len(cut) == 2:
                (p0, leaves), (p1, _) = cut
                q = [f.at(*p0, thick), f.at(*p1, thick), f.at(*p1, -0.01), f.at(*p0, -0.01)]
                way = np.cross(q[1] - q[0], f.z) * (1 if leaves else -1)
                k.lime.face(q, way, [(0, 0), (0.2, 0), (0.2, 0.03), (0, 0.03)], tones=[tones[0] * 1.05] * 4)


def washed(seed, least=1.0):
    """Lime that still clings to the bare stones, higher than `least`, as a tone for `Mason.wall`."""
    def tone(p):
        q = np.stack([p[:, 0] + p[:, 2], p[:, 1], np.full(len(p), float(seed))], 1)
        return 1 + 0.75 * np.clip(noise(q * (0.8, 0.9, 1), seed) + 0.5 * noise(q * (2.9, 2.6, 1), seed + 1) + 0.25, 0, 0.9) * np.clip((p[:, 1] - least) * 2, 0, 1)
    return tone


def by_the_arch(f, u, v, room):
    """How far a place on a wall is from the stones round the arch, below zero upon them."""
    x = np.abs(u - along(f, MID)) / (HALF + room)
    y = np.clip(v - SPRING, 0, None) / (RISE + room)
    return (np.hypot(x, y) - 1) * HALF


def wedge(k, f, inner, outer, z, base, gap=0.007, chip=0.016):
    """One stone of an arch, from the near face to the far one, with broken edges. `inner` and `outer` have two points
    each, along the arch."""
    a, b, c, d = (np.asarray(q, float) for q in (inner[0], inner[1], outer[1], outer[0]))
    mid = (a + b + c + d) / 4
    pull = lambda q, by: q + (mid - q) / np.linalg.norm(mid - q) * by
    ring = [pull(q, gap * 1.4) for q in (a, b, c, d)]
    face = [pull(q, gap * 1.4 + chip * k.r.uniform(1.0, 2.0)) for q in (a, b, c, d)]
    k.tint(k.fine, base, 0.13)
    shift = k.r.uniform(0, 1, 2)
    at = lambda q, depth: f.at(q[0], q[1], depth)
    flat = lambda q: [(shift[0] + x, shift[1] - y) for x, y in q]
    for near, s in ((z[1], 1), (z[0], -1)):
        k.fine.face([at(q, near) for q in face], f.z * s, flat(face))
        for n in range(4):
            p, q, u, v = ring[n], ring[(n + 1) % 4], face[(n + 1) % 4], face[n]
            out = (p + q) / 2 - mid
            k.fine.face([at(p, near - s * chip), at(q, near - s * chip), at(u, near), at(v, near)], f.way(out[0], out[1], 0) / np.linalg.norm(out) + f.z * s, flat([p, q, u, v]))
    # What one sees from below.
    p, q = ring[0], ring[1]
    k.fine.face([at(p, z[0] + chip), at(q, z[0] + chip), at(q, z[1] - chip), at(p, z[1] - chip)], f.way(mid[0] - (p + q)[0] / 2, mid[1] - (p + q)[1] / 2, 0) * -1,
                [(shift[0], shift[1]), (shift[0] + 0.33, shift[1]), (shift[0] + 0.33, shift[1] + z[1] - z[0]), (shift[0], shift[1] + z[1] - z[0])])


def portal(k):
    """The arch in the wall of edicts, of stones that go through it, with mortar behind their joints."""
    f = SQUARE
    middle = along(f, MID)
    front, back = 0.05, -0.752
    p = [np.array((middle + x, y)) for x, y in ARCH]
    normal = []
    for n in range(len(p)):
        t = p[min(n + 1, len(p) - 1)] - p[max(n - 1, 0)]
        normal.append(np.array((-t[1], t[0])) / np.linalg.norm(t))
    split = (front + back) / 2
    for n in range(len(p) - 1):
        for z, tone in (((split + 0.006, front), 0.94), ((back, split - 0.006), 0.80 * INDOORS)):
            deep = k.r.uniform(0.30, 0.365)
            wedge(k, f, (p[n], p[n + 1]), (p[n] + normal[n] * deep, p[n + 1] + normal[n + 1] * deep), z, DRESSED * tone)
    # The mortar.
    k.tint(k.rubble, WALL * 0.62, 0)
    for n in range(len(p) - 1):
        a, b = p[n] + normal[n] * 0.03, p[n + 1] + normal[n + 1] * 0.03
        out = normal[n] + normal[n + 1]
        k.rubble.face([f.at(a[0], a[1], back + 0.02), f.at(b[0], b[1], back + 0.02), f.at(b[0], b[1], front - 0.02), f.at(a[0], a[1], front - 0.02)], f.way(-out[0], -out[1], 0), [(0, 0), (0.3, 0), (0.3, 0.8), (0, 0.8)])
        for z, s in ((front - 0.022, 1), (back + 0.022, -1)):
            c, d = p[n + 1] + normal[n + 1] * 0.29, p[n] + normal[n] * 0.29
            k.rubble.face([f.at(*q, z) for q in (a, b, c, d)], f.z * s, [(q[0], -q[1]) for q in (a, b, c, d)])
    # Its sides, long and short by turns.
    for s in (-1, 1):
        edge = middle + s * HALF
        k.plain(k.rubble, f, tuple(sorted((edge + s * 0.03, edge + s * 0.25))), (-0.15, SPRING), (back + 0.02, front - 0.022), WALL * 0.62, skip="ud", spread=0)
        y, n = -0.12, 0
        while y < SPRING - 0.01:
            high = min(SPRING, y + k.r.uniform(0.27, 0.44))
            high = SPRING if SPRING - high < 0.18 else high
            for z, tone in (((split + 0.006, front), 0.94), ((back, split - 0.006), 0.80 * INDOORS)):
                reach = k.r.uniform(0.46, 0.60) if (n + (tone > 1)) % 2 else k.r.uniform(0.28, 0.36)
                k.block(f, tuple(sorted((edge + s * 0.004, edge + s * reach))), (y + 0.006, high - 0.006), z, DRESSED * tone * k.r.uniform(0.80, 1.08), chip=0.02, worn=0.14, m=k.fine)
            y, n = high, n + 1


def walls(k):
    k.ledges += [(NORTH[2], 0.8)]
    span = lambda f, z0, z1: tuple(sorted((along(f, z0), along(f, z1))))
    # To the porch the wall of edicts is rough, with old plaster.
    f = INNER
    k.wall(k.rubble, f, span(f, BACK, MOUTH), (-0.3, 3.16), WALL * 0.9 * INDOORS, hole=(along(f, MID), ARCH, -0.3), step=0.3, wet=0.6, tone=washed(3))
    flaked(k, f, span(f, BACK, MOUTH), (0.45, 3.14), lambda u, v: np.minimum(0.16 + 0.10 * (v - 1.6), by_the_arch(f, u, v, 0.40) * 2.2), LIME * INDOORS * 0.9, 4)
    # The low wall, to the porch and to the yard, and its worn top.
    for f, tone, seed in ((SHADE, 0.88 * INDOORS, 7), (YARD, 1.22, 9)):
        for z0, z1 in ((BACK, GATE[0] - 0.30), (GATE[1] + 0.30, MOUTH)):
            u = span(f, z0, z1)
            k.wall(k.rubble, f, u, (-0.3, NORTH[2] - 0.12), WALL * tone, step=0.3, tone=washed(seed))
            # None of it on the large stones at the opening.
            edge = along(f, GATE[0] if z0 == BACK else GATE[1])
            flaked(k, f, u, (0.4, NORTH[2] - 0.14), lambda u, v: np.minimum(0.10 + 0.16 * (v - 1.3), (np.abs(u - edge) - 0.66) * 3), LIME * tone, seed)
    for z0, z1 in ((BACK, GATE[0]), (GATE[1], MOUTH)):
        z = z0
        while z < z1 - 0.01:
            end = min(z1, z + k.r.uniform(0.5, 0.95))
            end = z1 if z1 - end < 0.3 else end
            k.block(Frame(), (NORTH[0] - 0.05, NORTH[1] + 0.05), (NORTH[2] - 0.13, NORTH[2] + k.r.uniform(-0.012, 0.0)), (z + 0.006, end - 0.006),
                    DRESSED * k.r.uniform(0.72, 0.98), chip=0.03, worn=0.2, m=k.fine, skip="d")
            z = end
    # Its end at the mouth, and the ends that the opening left, in larger stones between the posts and the wall.
    for z, s in ((GATE[0], -1), (GATE[1], 1)):
        # Mortar behind them, so that no light comes through a joint.
        k.plain(k.rubble, Frame(), (NORTH[0] + 0.015, NORTH[1] - 0.015), (-0.1, NORTH[2] - 0.12), tuple(sorted((z + s * 0.16, z + s * 0.44))), WALL * 0.55, skip="ud", spread=0)
        y = -0.1
        while y < NORTH[2] - 0.14:
            high = min(NORTH[2] - 0.13, y + k.r.uniform(0.28, 0.42))
            a, b = sorted((z + s * 0.02, z + s * k.r.uniform(0.42, 0.62)))
            for x0, x1 in ((NORTH[0] - 0.035, 40.15), (40.45, NORTH[1] + 0.035)):
                k.block(Frame(), (x0, x1), (y + 0.006, high - 0.006), (a, b), DRESSED * k.r.uniform(0.66, 0.92), chip=0.024, worn=0.16, m=k.fine)
            y = high
    k.wall(k.rubble, Frame(40.3, MOUTH - 0.01, 0), (-0.35, 0.35), (-0.3, NORTH[2] - 0.12), WALL, step=0.5)
    k.wall(k.rubble, Frame(34.8, MOUTH - 0.01, 0), (-0.40, 0.36), (-0.3, SOUTH[2]), WALL, step=0.5)


def bent(k, points, wide, deep, base, side):
    """One grown piece of oak along a bend, with the grain running on. `side` lies across the bend."""
    p, side = [np.asarray(q, float) for q in points], np.asarray(side, float)
    way = [p[min(n + 1, len(p) - 1)] - p[max(n - 1, 0)] for n in range(len(p))]
    out = [np.cross(side, w / np.linalg.norm(w)) for w in way]
    run = np.cumsum([0] + [np.linalg.norm(b - a) for a, b in zip(p, p[1:])])
    k.tint(k.oak, base, 0.05)
    c = lambda n, a, b: p[n] + side * a * wide / 2 + out[n] * b * deep / 2
    for n in range(len(p) - 1):
        for (a0, b0), (a1, b1) in zip(((-1, -1), (1, -1), (1, 1), (-1, 1)), ((1, -1), (1, 1), (-1, 1), (-1, -1))):
            q = [c(n, a0, b0), c(n, a1, b1), c(n + 1, a1, b1), c(n + 1, a0, b0)]
            normal = lambda m: side * (a0 + a1) + out[m] * (b0 + b1)
            v = 0.0 if b0 == b1 else 0.3
            across = wide if b0 == b1 else deep
            k.oak.face(q, normal(n) + normal(n + 1), [(v, -run[n]), (v + across, -run[n]), (v + across, -run[n + 1]), (v, -run[n + 1])], [normal(n), normal(n), normal(n + 1), normal(n + 1)])


def gate(k):
    """The posts of the stair go on to the ground and carry a beam, so the wall between them could come down."""
    oak = np.array(OAK) * 0.88
    for z in BENTS:
        k.block(Frame(), (40.07, 40.53), (-0.1, 0.16), (z - 0.21, z + 0.21), DRESSED * 0.85, chip=0.03, m=k.fine, skip="d")
        k.beam(vec(40.3, 0.14, z), vec(40.3, 2.47, z), 0.28, 0.28, oak * k.r.uniform(1.35, 1.5), up=vec(0, 0, 1), chip=0.02)
    k.beam(vec(40.3, 2.60, BENTS[0] - 0.42), vec(40.3, 2.60, BENTS[1] + 0.42), 0.32, 0.27, oak, chip=0.022, cut=1.2)
    for z, s in ((BENTS[0], 1), (BENTS[1], -1)):
        # A knee in one bent piece, as the picture has under its arch, with its pegs.
        turn = [pi / 2 * n / 9 for n in range(10)]
        bent(k, [vec(40.3, 1.42 + 1.10 * sin(a), z + s * (0.17 + 0.98 * (1 - cos(a)))) for a in turn], 0.17, 0.18, oak * 0.95, vec(1, 0, 0))
        for y, d in ((1.60, 0.06), (1.78, 0.07), (2.55, 0.86), (2.55, 1.02)):
            for x in (40.3 - 0.145, 40.3 + 0.145):
                k.pole(vec(x - 0.012, y, z + s * d), vec(x + 0.012, y, z + s * d), 0.016, oak * 0.6, n=6, thin=1.0)
    # The two ties end over the low wall, on a stub each.
    for z in (-166.60, -171.40):
        k.beam(vec(40.03, NORTH[2] - 0.03, z), vec(40.03, 2.89, z), 0.17, 0.24, oak * 0.95, up=vec(0, 0, 1), chip=0.012)


def ceiling(k):
    """Brown boards on their joists, with a crack here and there, and the long plate that they end on."""
    oak = np.array((0.86, 0.72, 0.58)) * INDOORS
    x0, x1 = SOUTH[1] - 0.05, 38.47
    count = 15
    for i in range(count):
        a, b = x0 + (x1 - x0) * i / count, x0 + (x1 - x0) * (i + 1) / count
        z = BACK
        while z < MOUTH - 0.05:
            end = min(MOUTH, z + k.r.uniform(2.6, 4.6))
            y = 3.150 + k.r.uniform(0, 0.012)
            k.slab(k.oak, (a + 0.004, y, z + 0.004), (b - 0.004, y, z + 0.004), (b - 0.004, y, end - 0.004), (a + 0.004, y, end - 0.004), -UP, oak * k.r.uniform(0.72, 1.18), 1.3, None)
            z = end
    k.slab(k.oak, (x0, 3.19, BACK), (x0, 3.19, MOUTH), (x1, 3.19, MOUTH), (x1, 3.19, BACK), -UP, oak * 0.15, 6, None)
    k.slab(k.oak, (x0, 3.24, BACK), (x1, 3.24, BACK), (x1, 3.24, MOUTH), (x0, 3.24, MOUTH), UP, oak * 0.9, 1.6, None)
    for i in range(1, 8):
        z = BACK + (MOUTH - BACK) * i / 8
        k.beam(vec(x0 - 0.02, 3.08, z), vec(38.52, 3.08, z), 0.13, 0.14, oak * k.r.uniform(0.95, 1.2), chip=0.01, cut=1.2)
    k.beam(vec(38.585, 3.29, BACK), vec(38.585, 3.29, MOUTH), 0.27, 0.40, oak * 1.15, chip=0.02, cut=1.6)


def floor(k):
    """Small stones, trodden hollow and packed with dry earth, and larger ones where one goes in and out. No water lies
    under a roof."""
    x0, x1 = SOUTH[1] - 0.06, NORTH[0] + 0.06
    nu, nv = 17, 44
    xs, zs = np.linspace(x0, x1, nu + 1), np.linspace(BACK, MOUTH - 0.42, nv + 1)
    a, b = np.meshgrid(xs, zs, indexing="ij")
    p = np.stack([a.ravel(), np.zeros(a.size), b.ravel()], 1)
    worn = np.exp(-((a.ravel() - 37.4) ** 2) / 1.5)
    wall = np.minimum(a.ravel() - x0, x1 - a.ravel())
    # Never under the street of the level city, which goes on beneath.
    p[:, 1] = 0.050 + 0.012 * noise(p * (0.9, 1, 0.9), 31) + 0.005 * noise(p * (2.3, 1, 2.3), 32) - 0.008 * worn + 0.02 * np.exp(-wall / 0.25)
    # Dirt along the walls and in the corners.
    tone = (0.80 + 0.30 * worn + 0.14 * noise(p * (0.7, 1, 0.7), 33)) * (1 - 0.34 * np.exp(-wall / 0.30))
    earth = np.array((0.80, 0.84, 0.86))
    first = len(k.rubble.p)
    k.rubble.p += list(p)
    k.rubble.n += list(np.repeat(UP[None], len(p), 0))
    k.rubble.uv += list(np.stack([p[:, 0], p[:, 2]], 1) / k.rubble.tile * 1.25)
    k.rubble.c += list(WALL * earth * 1.12 * tone[:, None])
    at = np.arange(a.size).reshape(a.shape)
    for i in range(nu):
        for j in range(nv):
            q = first + at[i, j], first + at[i, j + 1], first + at[i + 1, j + 1], first + at[i + 1, j]
            k.rubble.i += [(q[0], q[1], q[2]), (q[0], q[2], q[3])]
    k.plain(k.stone, Frame(), (34.42, SOUTH[1]), (-0.2, -0.012), (MID - HALF, MID + HALF), np.array(STONE) * 0.24, skip="dr", spread=0)
    k.plain(k.stone, Frame(), (NORTH[0], 40.64), (-0.2, -0.012), GATE, np.array(STONE) * 0.24, skip="dl", spread=0)
    k.plain(k.stone, Frame(), (SOUTH[1], NORTH[0]), (-0.2, -0.012), (MOUTH - 0.46, MOUTH), np.array(STONE) * 0.24, skip="d", spread=0)

    def sills(x, z, long):
        """A row or two of worn slabs along X or Z."""
        a, end = x if long else z
        while a < end - 0.01:
            b = min(end, a + k.r.uniform(0.42, 0.95))
            b = end if end - b < 0.25 else b
            u, v = ((a + 0.006, b - 0.006), z) if long else (x, (a + 0.006, b - 0.006))
            k.block(Frame(), u, (-0.1, 0.030 + k.r.uniform(-0.010, 0.010)), v, FLAG * k.r.uniform(0.78, 1.15), chip=0.026, worn=0.35, m=k.fine, skip="d")
            a = b

    sills((34.43, 34.80), (MID - HALF, MID + HALF), False)
    sills((34.812, 35.22), (MID - HALF, MID + HALF), False)
    sills((39.86, 40.24), GATE, False)
    sills((40.252, 40.63), GATE, False)
    sills((SOUTH[1], NORTH[0]), (MOUTH - 0.46, MOUTH - 0.01), True)


def straw(k, x, z, many, long=(0.10, 0.34), y=0.045, base=(1.35, 1.05, 0.55)):
    for _ in range(many):
        a, l = k.r.uniform(0, 2 * pi), k.r.uniform(*long)
        p = vec(k.r.uniform(*x), y + k.r.uniform(0, 0.03), k.r.uniform(*z))
        d, s = vec(cos(a), k.r.uniform(-0.05, 0.05), sin(a)) * l, vec(-sin(a), 0, cos(a)) * 0.006
        k.tint(k.oak, np.array(base) * k.r.uniform(0.6, 1.1), 0.05)
        k.oak.face([p - s, p + d - s, p + d + s, p + s], UP, [(0, 0), (0, 0.2), (0.01, 0.2), (0.01, 0)])


def basket(k, x, z, r, high, y=0.04, base=WICKER, full=None, stakes=22, cloth=None):
    """Willow woven in rows, in and out between the stakes, with a plaited rim."""
    f = Frame(x, z, k.r.uniform(0, 90), y)
    rows = max(5, round(high / 0.036))
    belly = lambda s: r * (0.80 + 0.20 * sin(pi * min(1, 0.25 + 0.55 * s)))
    a = [2 * pi * n / stakes for n in range(stakes + 1)]
    for i in range(rows):
        t, u = i / rows, (i + 1) / rows
        k.tint(k.oak, base * k.r.uniform(0.72, 1.02), 0)
        for n in range(stakes):
            wave = 0.011 * (1 if (i + n) % 2 else -0.4)
            wave1 = 0.011 * (1 if (i + n + 1) % 2 else -0.4)
            c, d = (cos(a[n]), sin(a[n])), (cos(a[n + 1]), sin(a[n + 1]))
            q = [f.at((belly(t) + wave) * c[0], high * t, (belly(t) + wave) * c[1]), f.at((belly(t) + wave1) * d[0], high * t, (belly(t) + wave1) * d[1]),
                 f.at((belly(u) + wave1) * d[0], high * u, (belly(u) + wave1) * d[1]), f.at((belly(u) + wave) * c[0], high * u, (belly(u) + wave) * c[1])]
            m = f.way(cos((a[n] + a[n + 1]) / 2), 0, sin((a[n] + a[n + 1]) / 2))
            # A rod is round: dark where it goes under the next.
            k.oak.face(q, m, [(0, 0), (0, 0.1), (0.03, 0.1), (0.03, 0)], tones=[1.10, 1.02, 1.12, 1.18] if (i + n) % 2 else [0.62, 0.70, 0.74, 0.66])
    top = belly(1.0)
    k.tint(k.oak, base * 0.95, 0)
    k.lathe(k.oak, f, [(top + 0.004, high - 0.03), (top + 0.026, high - 0.005), (top + 0.014, high + 0.020), (top - 0.014, high + 0.010), (top - 0.03, high - 0.05)], stakes)
    if full is None:
        k.tint(k.oak, base * 0.28, 0)
        k.lathe(k.oak, f, [(top - 0.02, high - 0.02), (top - 0.05, high * 0.35), (0.0, high * 0.30)], stakes)
    else:
        # Cloth or roots, heaped.
        for j in range(9):
            b, d = j * 2.4, (0.0 if j == 0 else top * 0.52)
            s = top * k.r.uniform(0.34, 0.46)
            g = f.on(x=d * cos(b), y=high - 0.03, z=d * sin(b))
            k.tint(k.paper, np.array(full) * k.r.uniform(0.75, 1.15), 0.03)
            k.lathe(k.paper, g, [(s, -0.05), (s * 0.92, s * 0.32), (s * 0.55, s * 0.62), (0.0, s * 0.72)], 8)
    if cloth is not None:
        # It lies over the rim and hangs down outside.
        k.tint(k.paper, cloth, 0)
        n, way = 8, [(top * 0.55, high + 0.015), (top - 0.01, high + 0.035), (top + 0.040, high + 0.012), (top + 0.045, high - 0.08), (top + 0.050, high - 0.17)]
        for i in range(n):
            b0, b1 = 0.4 + 1.9 * i / n, 0.4 + 1.9 * (i + 1) / n
            fold = lambda b, m: 0.014 * sin(b * 9) * m / 4
            for m, ((r0, y0), (r1, y1)) in enumerate(zip(way, way[1:])):
                q = [f.at((rr + fold(b, mm)) * cos(b), yy + (0.03 * sin(b * 5) if mm == 4 else 0), (rr + fold(b, mm)) * sin(b)) for b, rr, yy, mm in ((b0, r0, y0, m), (b1, r0, y0, m), (b1, r1, y1, m + 1), (b0, r1, y1, m + 1))]
                k.paper.face(q, f.way(cos(b0) * (y0 - y1 + 0.01), r1 - r0 + 0.01, sin(b0) * (y0 - y1 + 0.01)), [(0, 0), (0.1, 0), (0.1, 0.1), (0, 0.1)], tones=[1 + 0.25 * sin(b0 * 9), 1 + 0.25 * sin(b1 * 9), 1 + 0.25 * sin(b1 * 9), 1 + 0.25 * sin(b0 * 9)])


def crate(k, f, x, y, z, base):
    """Split boards on four corner posts, open between them."""
    for a in (x[0] + 0.03, x[1] - 0.03):
        for b in (z[0] + 0.03, z[1] - 0.03):
            k.plain(k.oak, f, (a - 0.028, a + 0.028), y, (b - 0.028, b + 0.028), base * 0.8)
    rows = max(2, round((y[1] - y[0]) / 0.16))
    for i in range(rows):
        lo = y[0] + (y[1] - y[0]) * i / rows
        hi = lo + (y[1] - y[0]) / rows - 0.022
        for b in (z[0], z[1] - 0.018):
            k.plain(k.oak, f, (x[0] - 0.004, x[1] + 0.004), (lo, hi), (b, b + 0.018), base * k.r.uniform(0.75, 1.1))
        for a in (x[0], x[1] - 0.018):
            k.plain(k.oak, f, (a, a + 0.018), (lo, hi), z, base * k.r.uniform(0.75, 1.1))
    k.plain(k.oak, f, (x[0] + 0.02, x[1] - 0.02), (y[0] + 0.02, y[0] + 0.05), (z[0] + 0.02, z[1] - 0.02), base * 0.3)


def goods(k):
    """The two baskets and the crate stand where they always did, for whoever waits for the rain walks round them
    (`src/city/bellfoot_wait.rs`). The rest is along the walls, no further out than a body comes."""
    basket(k, 35.70, -170.0, 0.32, 0.42, base=WICKER * 1.35, full=(0.72, 0.60, 0.42), cloth=(0.30, 0.33, 0.40))
    basket(k, 35.65, -171.1, 0.29, 0.36, base=WICKER * 1.45)
    oak = np.array(OAK) * 0.72 * INDOORS
    crate(k, Frame(35.55, -172.65), (-0.35, 0.35), (0.0, 0.64), (-0.25, 0.25), oak * 1.2)
    # A table along the wall with the papers, no deeper than the strip where nobody walks. Whoever waits for the rain
    # keeps away from the baskets and the crate, and those stand before it.
    x0, x1, z0, z1 = TABLE
    f = Frame((x0 + x1) / 2, (z0 + z1) / 2, 0)
    half = (z1 - z0) / 2
    for n, x in enumerate((-0.088, 0.088)):
        k.beam(f.at(x, 0.742, -half + 0.02 * n), f.at(x + 0.002, 0.745, half - 0.03 * n), 0.166, 0.045, oak * (2.0, 1.7)[n], chip=0.010, cut=1.2)
    k.plain(k.oak, f, (-0.02, 0.02), (0.60, 0.655), (-0.75, 0.66), oak * 1.3)
    for z in (-0.72, 0.56):
        k.plain(k.oak, f, (-0.150, 0.150), (0.655, 0.718), (z - 0.035, z + 0.035), oak * 1.5)
        for s in (-1, 1):
            k.beam(f.at(s * 0.155, 0.04, z), f.at(s * 0.05, 0.66, z), 0.055, 0.055, oak * k.r.uniform(1.4, 1.7), up=f.z, chip=0.006)
        k.plain(k.oak, f, (-0.125, 0.125), (0.20, 0.245), (z - 0.018, z + 0.018), oak * 1.25)
    for z, r, high, full, cloth in ((-0.96, 0.150, 0.21, (0.72, 0.60, 0.42), None), (-0.56, 0.140, 0.17, (0.34, 0.42, 0.52), (0.30, 0.33, 0.40)),
                                    (-0.14, 0.150, 0.24, None, None), (0.52, 0.150, 0.19, (0.90, 0.78, 0.55), None), (0.93, 0.135, 0.22, (0.50, 0.34, 0.24), None)):
        basket(k, f.o[0], f.o[2] + z, r, high, y=0.768, base=WICKER * k.r.uniform(1.3, 1.7), full=None if full is None else np.array(full) * 1.5, stakes=14, cloth=None if cloth is None else np.array(cloth) * 1.6)
    # Folded cloth between them.
    for n in range(3):
        k.plain(k.paper, f, (-0.12, 0.13 - 0.01 * n), (0.768 + 0.028 * n, 0.794 + 0.028 * n), (0.09 + 0.01 * n, 0.31), ((0.34, 0.24, 0.20), (0.56, 0.49, 0.38), (0.27, 0.31, 0.37))[n])
    k.solids.append(([vec(x0, z0), vec(x1, z0), vec(x1, z1), vec(x0, z1)], 0.0, 0.77))
    # Planks and poles that lean in the corner by the tower.
    for i in range(7):
        x = 38.55 + 0.17 * i + k.r.uniform(-0.03, 0.03)
        k.beam(vec(x, 0.03, -176.31 + 0.02 * (i % 2)), vec(x + k.r.uniform(-0.12, 0.12), k.r.uniform(1.9, 2.75), -176.46), 0.15, 0.035, oak * k.r.uniform(0.7, 1.25), up=vec(0, 0, 1), chip=0.006)
    k.solids.append(([vec(38.45, -176.5), vec(39.75, -176.5), vec(39.75, -176.27), vec(38.45, -176.27)], 0.0, 2.3))
    # Rope on a peg, by the crate.
    for j in range(4):
        r = 0.17 + 0.012 * j
        ring = [vec(35.24 + 0.012 * (j % 2), 1.52 - 0.22 + r * 1.25 * sin(a), -173.75 + r * cos(a)) for a in np.linspace(0, 2 * pi, 15)]
        k.rope(ring, 0.014)
    k.beam(vec(35.14, 1.53, -173.75), vec(35.36, 1.57, -173.75), 0.045, 0.045, oak, chip=0.004)
    # On the wall to the yard, as in the picture: a rail with an iron wheel and slack rope.
    f, z = YARD, -174.15
    k.beam(f.at(along(f, z - 0.75), 1.92, 0.055), f.at(along(f, z + 0.75), 1.92, 0.055), 0.06, 0.13, np.array(OAK) * 0.42, chip=0.01)
    g = Frame(40.66 + 0.10, z + 0.35, 90, 1.74)
    k.pole(g.at(0, 0, -0.03), g.at(0, 0, 0.03), 0.105, (1.6, 1.3, 1.1), k.iron, 14, 1.0)
    k.pole(g.at(0, 0, -0.045), g.at(0, 0, 0.045), 0.03, (1.2, 1.0, 0.9), k.iron, 8, 1.0)
    k.rope([vec(40.76, 1.84, z + 0.35), vec(40.735, 1.86, z - 0.55)], 0.011, slack=0.16, parts=9)
    k.rope([vec(40.76, 1.66, z + 0.36), vec(40.72, 1.05, z + 0.42)], 0.011)
    straw(k, (35.2, 36.3), (-173.4, -169.5), 60)
    straw(k, (39.2, 39.9), (-175.6, -171.9), 25)
    straw(k, (35.2, 39.8), (-176.4, -175.6), 40)


def bed(k):
    """Where Gile of Harne sleeps, under the stair and against the low wall by the mouth."""
    straw(k, (39.18, 39.90), (-167.2, -164.5), 230, (0.14, 0.42), 0.045)
    k.tint(k.paper, (0.42, 0.36, 0.30), 0)
    n, m = 7, 4
    g = lambda i, j: vec(39.24 + 0.62 * j / m + 0.03 * sin(i * 1.7), 0.095 + 0.030 * sin(i * 2.1 + j) * sin(j * 1.9), -166.75 + 1.5 * i / n + 0.04 * sin(j * 2.3))
    for i in range(n):
        for j in range(m):
            q = [g(i, j), g(i + 1, j), g(i + 1, j + 1), g(i, j + 1)]
            k.paper.face(q, UP, [(0, 0)] * 4, tones=[0.9 + 0.25 * sin(a * 2.1 + b) for a, b in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))])
    # His bundle.
    k.tint(k.paper, (0.62, 0.52, 0.40), 0)
    k.lathe(k.paper, Frame(39.62, -164.85, 0, 0.04), [(0.17, 0.0), (0.20, 0.08), (0.15, 0.17), (0.05, 0.22), (0.06, 0.27), (0.0, 0.27)], 10)


def door(k):
    """The cellar of the watch, which is barred. Everybody can see it, and it hides nothing."""
    f = Frame(36.825, BACK, 0)
    oak = np.array(OAK) * 0.55 * INDOORS
    k.plain(k.oak, f, (-0.62, 0.62), (0.03, 2.14), (0.0, 0.025), oak * 0.2, skip="bd", spread=0)
    for i in range(6):
        k.plain(k.oak, f, (-0.60 + 0.2 * i + 0.006, -0.40 + 0.2 * i - 0.006), (0.05, 2.12), (0.02, 0.075), oak * k.r.uniform(0.75, 1.15), skip="b")
    for y in (0.45, 1.70):
        k.plain(k.iron, f, (-0.58, 0.52), (y, y + 0.07), (0.075, 0.088), (1.5, 1.2, 1.0), skip="b")
    k.beam(f.at(-0.78, 1.10, 0.13), f.at(0.78, 1.10, 0.13), 0.13, 0.12, oak * 1.35, up=f.z, chip=0.01)
    for s in (-1, 1):
        k.plain(k.iron, f, (s * 0.70 - 0.03, s * 0.70 + 0.03), (0.98, 1.24), (0.0, 0.215), (1.4, 1.15, 1.0), skip="b")
        y = 0.0
        while y < 2.12:
            high = min(2.15, y + k.r.uniform(0.3, 0.5))
            a, b = sorted((s * 0.63, s * k.r.uniform(0.84, 1.02)))
            k.brick(f, (a, b), (y + 0.005, high - 0.005), (-0.02, 0.06), np.array(PALE) * k.r.uniform(0.55, 0.75))
            y = high
    k.brick(f, (-1.0, 1.0), (2.155, 2.50), (-0.02, 0.08), np.array(PALE) * 0.68)


def lamps(k):
    # The lights are where they always hung (`build_bellfoot_passage`).
    for z in (-166.86, -172.2):
        k.lantern(Frame(36.825, z).on(y=3.09), 0.17)
    k.beam(vec(35.13, 2.96, -164.7), vec(35.80, 2.96, -164.7), 0.035, 0.05, (1.5, 1.2, 1.0), chip=0, m=k.iron)
    k.beam(vec(35.14, 2.66, -164.7), vec(35.52, 2.94, -164.7), 0.028, 0.03, (1.5, 1.2, 1.0), chip=0, m=k.iron)
    k.lantern(Frame(35.72, -164.7).on(y=2.95), 0.17)


def papers(k, sheet):
    """What came off the wall to the square, and what was here. They are half the size of those out there, and browner."""
    # Beside the mouth stays free: the ward chalks its sign there.
    for f, heaps in ((INNER, ((-169.95, 1.80, 9, 0.28), (-172.0, 1.85, 20, 0.80), (-174.7, 1.75, 24, 1.0))), (SHADE, ((-172.9, 1.62, 13, 0.75), (-175.1, 1.62, 13, 0.7), (-166.4, 1.6, 9, 0.5))), (YARD, ((-172.9, 1.55, 14, 0.55), (-175.4, 1.45, 11, 0.6), (-166.0, 1.5, 12, 0.7)))):
        top = 2.95 if f is INNER else 2.27
        light = 1.25 if f is YARD else INDOORS * 1.15
        for z, up, many, wide in heaps:
            for i in range(many):
                w, h = k.r.uniform(0.19, 0.32), k.r.uniform(0.28, 0.46)
                x, y = along(f, z + np.clip(k.r.normal(0, 0.55), -1, 1) * wide), up + np.clip(k.r.normal(0, 0.24), -0.5, 0.5)
                y = min(y, top - h / 2)
                if f is YARD and abs(z + 174.15) < 1.4 and y + h / 2 > 1.70:
                    y = 1.68 - h / 2
                first = len(k.paper.c)
                sheet(k, f, x, y, w, h, k.r.uniform(-0.12, 0.12), 0.024 + 0.0035 * i, small=True)
                old = np.array((0.80, 0.66, 0.52)) if k.r.random() < 0.25 else np.array((0.86, 0.80, 0.74))
                k.paper.c[first:] = [c * light * old for c in k.paper.c[first:]]


def solids(k):
    def box(x, z, y0, y1):
        k.solids.append(([vec(x[0], z[0]), vec(x[1], z[0]), vec(x[1], z[1]), vec(x[0], z[1])], y0, y1))

    x = SOUTH[:2]
    box(x, (BACK, MID - HALF), 0.0, SOUTH[2])
    box(x, (MID + HALF, MOUTH), 0.0, SOUTH[2])
    cuts = [HALF * s for s in (0, 0.45, 0.7, 0.85, 0.95, 1)]
    for a, b in zip(cuts, cuts[1:]):
        under = SPRING + RISE * max(0.0, 1 - (b / HALF) ** 2) ** 0.5
        for s in (-1, 1):
            box(x, tuple(sorted((MID + s * a, MID + s * b))), under, SOUTH[2])
    x = NORTH[:2]
    box(x, (BACK, GATE[0]), 0.0, NORTH[2])
    box(x, (GATE[1], MOUTH), 0.0, NORTH[2])
    box((40.14, 40.46), (GATE[0], GATE[1]), 2.46, 2.74)
    # The knees.
    for z, s in ((GATE[0], 1), (GATE[1], -1)):
        for reach, low in ((0.13, 1.45), (0.42, 2.10)):
            box((40.21, 40.39), tuple(sorted((z, z + s * reach))), low, 2.46)


def build(k, sheet):
    for part in (walls, portal, gate, ceiling, floor, goods, bed, door, lamps, solids):
        part(k)
    papers(k, sheet)
