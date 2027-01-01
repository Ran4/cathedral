"""What each side of the wall has that no other has. The lore behind it is in features/implemented/vertikalitet/M14_stadsmuren.md.

0  from the north-west corner to the Stone Gate   leases along the wall, with pears trained against it, and the breach that Coswald held
1  the north                                      where the muster drills, and three spearheads that nobody has missed aloud
2  the corner by the militia                      the walk has a roof, and the hoardings are stored under it
3  the east, past the Harne Gate                  the arch that the Cut left the city through, filled when the river was turned
4  from the Reed Postern to the River Gate        lines of old floods, in salt and silt
5  from the River Gate west                       the shell of the first Stone House, that the hail took
6  the west, past the Wool Gate                   nothing: houses will lean on it, and it is smooth where their beams come

Each trait gives the holes that it needs in the stone, and what it adds. Everything lies in the face of the wall, or higher than a
head, so nothing here stops a body.
"""
from math import cos, pi, sin

import numpy as np

import wall_parts as w
import wall_plan
import wall_way
from wall_parts import CUT, OAK, RUBBLE, RUST, UP, WALL, Side, noise, parts, soiled, stains, unit, vec
from wall_plan import THICK, WALK

GOLD = vec(3.2, 2.1, 0.5)
LIME = vec(0.98, 0.95, 0.85)
# The same lime in the plaster of the city, whose picture is ochre.
WASH = vec(1.24, 1.26, 1.42)


def patch(k, m, s, points, base, d, flat=None, tones=None):
    m.brush, m.shift = np.asarray(base, float), np.zeros(2)
    m.face([s.at(u, y, d) for u, y in points], s.out, flat or [(u, -y) for u, y in points], tones=tones)


def flake(k, m, s, us, ys, coat, tone, d=0.011, seed=5):
    """A coat that has let go in places: it lies where `coat` of a place is over nought, and is thin where it ends."""
    U, Y = np.meshgrid(us, ys, indexing="ij")
    c = np.vectorize(coat)(U, Y)
    rough = np.random.default_rng(seed).uniform(-0.24, 0.24, (2, *U.shape)) * (us[1] - us[0]) * (c < 0.35)
    at = np.stack([U + rough[0], Y + rough[1]], -1)
    m.shift = np.zeros(2)

    def laid(points, thick):
        middle = np.mean(points, 0)
        m.brush = np.asarray(tone(*middle), float)
        m.face([s.at(*p, d) for p in points], s.out, [(p[0], -p[1]) for p in points], tones=[0.55 + 0.45 * min(max(t, 0) / 0.35, 1) for t in thick])

    for j in range(len(ys) - 1):
        for i in range(len(us) - 1):
            corners = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            points, thick = [], []
            for a, b in zip(corners, corners[1:] + corners[:1]):
                if c[a] > 0:
                    points.append(at[a])
                    thick.append(c[a])
                if (c[a] > 0) != (c[b] > 0):
                    points.append(at[a] + (at[b] - at[a]) * c[a] / (c[a] - c[b]))
                    thick.append(0.0)
            if len(points) > 2:
                laid(points, thick)


def scratch(k, s, p, q, wide, base, d=0.012):
    """A line cut or drawn on a stone."""
    p, q = np.array(p, float), np.array(q, float)
    way = q - p
    off = np.array((-way[1], way[0])) / max(np.hypot(*way), 1e-6) * wide / 2
    patch(k, k.cut, s, [p + off, p - off, q - off * 0.6, q + off * 0.6], base, d)


# 0. "The breach-stones carry true masons' marks; the lodge disputes two."

BREACH = 191.0


def open_at(y):
    """Half as wide as the breach was at this height: the engines struck the crown, and it fell inwards."""
    return 1.5 + 0.40 * max(y, 0.0) + 0.45 * noise([(y * 0.9, 0.0, 3.0)], 61)[0]


def breach(k, s, inner):
    from stone import GLYPHS  # noqa: F401

    r = np.random.default_rng(1100 + inner)
    y, row, places = -0.5, 0, []
    bend = lambda u, v: -0.72 * max(v, 0) / 10 * min(max(13.7 - v, 0) / 3.4, 1) * (1 - min(abs(u - BREACH) / open_at(v), 1) ** 2)
    while y < 13.62:
        high = min(r.uniform(0.28, 0.54), 13.68 - y)
        half = open_at(y)
        u = BREACH - half + r.uniform(-0.3, 0.3)
        while u < BREACH + half:
            long = r.uniform(0.42, 1.25) * (0.7 + high)
            end = u + long
            q = [(u + 0.012, y + 0.012), (end - 0.012, y + 0.012), (end - 0.012, y + high - 0.012), (u + 0.012, y + high - 0.012)]
            lies = [(a, b + bend(a, b)) for a, b in q]
            d = 0.030 + r.uniform(-0.012, 0.03)
            kind = r.random()
            # Whatever was at hand: broken stones of the old wall, boulders from the fields, a grave slab.
            tone = CUT * r.uniform(0.62, 1.02) * vec(1.0, r.uniform(0.94, 0.99), r.uniform(0.82, 0.95))
            if kind > 0.86:
                tone = CUT * r.uniform(0.85, 1.1) * (vec(0.66, 0.52, 0.42) if kind < 0.94 else vec(0.50, 0.52, 0.53))
            k.cut.brush, k.cut.shift = tone, r.uniform(0, 1, 2)
            p = [s.at(*e, d) for e in lies]
            k.cut.face(p, s.out, [(a, -b) for a, b in q], tones=list(soiled(stains(p, WALK, 0.0, 5))))
            if 0.8 < y < 5.5 and long > 0.55:
                places.append((u + long / 2, y + high / 2 + bend(u + long / 2, y), high))
            u = end
        y, row = y + high, row + 1
    # What the stones lie in.
    ys = np.linspace(-0.5, 13.5, 18)
    for a, b in zip(ys, ys[1:]):
        patch(k, k.cut, s, [(BREACH - open_at(a) + 0.25, a), (BREACH + open_at(a) - 0.05, a), (BREACH + open_at(b) - 0.05, b), (BREACH - open_at(b) + 0.25, b)], CUT * 0.40, 0.008)
    order = r.permutation(len(places))[:16]
    for n, i in enumerate(order):
        u, v, high = places[i]
        size = min(high * 0.6, 0.2)
        for a, b, c, d in GLYPHS[n % len(GLYPHS)]:
            scratch(k, s, (u + (a - 0.5) * size, v + (b - 0.5) * size), (u + (c - 0.5) * size, v + (d - 0.5) * size), 0.022, CUT * 0.28, 0.066)
    if inner:
        # "Coswald's wage, the coin a mason sets in the first course." Many hands have rubbed the stone round it.
        n, at = 10, (BREACH - 0.35, 0.92)
        patch(k, k.cut, s, [(at[0] + 0.11 * cos(2 * pi * i / n), at[1] + 0.09 * sin(2 * pi * i / n)) for i in range(n)], CUT * 0.62, 0.064)
        patch(k, k.cut, s, [(at[0] + 0.030 * cos(2 * pi * i / n), at[1] + 0.030 * sin(2 * pi * i / n)) for i in range(n)], GOLD, 0.068)


# 1. "Find three missing muster spearheads."

DRILL = 262.0


def drill(k, s, inner):
    if not inner:
        return
    r = np.random.default_rng(1200)
    for i, (c, y, size) in enumerate(((DRILL - 6.2, 1.62, 0.62), (DRILL, 1.70, 0.86), (DRILL + 6.0, 1.58, 0.62))):
        # Three rounds of lime on the wall, that long poles are thrust at. They have worn hollows in the middle.
        for a, b, tone in ((0.0, 0.30, 0.50), (0.30, 0.52, 0.82), (0.52, 0.80, 0.60), (0.80, 1.0, 0.88)):
            n = 20
            for j in range(n):
                t0, t1 = 2 * pi * j / n, 2 * pi * (j + 1) / n
                # Rain and poles have taken some of every round.
                if a and noise([(c + 1.6 * cos(t0), y + 1.6 * sin(t0), 5.0 * b)], 71)[0] > (0.02 if tone > 0.8 else 0.26):
                    continue
                q = [(c + size * e * cos(t), y + size * e * sin(t)) for e, t in ((a, t0), (b, t0), (b, t1), (a, t1))]
                patch(k, k.cut, s, q if a else q[1:], CUT * vec(0.70, 0.52, 0.41) * r.uniform(0.9, 1.08) if tone < 0.8 else LIME * tone * r.uniform(0.86, 1.04), 0.012)
        for _ in range(34):
            t, e = r.uniform(0, 2 * pi), size * 1.25 * r.random()
            u, v, h, n = c + e * cos(t), y + e * sin(t) * 0.85, r.uniform(0.012, 0.034), 5
            patch(k, k.cut, s, [(u + h * r.uniform(0.6, 1.2) * cos(2 * pi * j / n), v + h * r.uniform(0.6, 1.2) * sin(2 * pi * j / n)) for j in range(n)], CUT * r.choice([0.24, 0.32, 0.95]), 0.018)
    # And the three that somebody threw instead, far too high.
    for u, y, lean, long in ((DRILL - 2.4, 6.35, 0.35, 0.26), (DRILL + 1.1, 7.6, -0.2, 0.10), (DRILL + 3.3, 5.7, 0.55, 0.42)):
        spear(k, s, r, u, y, lean, long)


STEEL = vec(0.50, 0.41, 0.35)


def spear(k, s, r, u, y, lean, long):
    """A head like a leaf, with its point in a joint. It hangs a little, and of the shaft there is a stump that broke."""
    way = unit(s.way(lean * 0.4, -0.10, 1.0))
    at = s.at(u, y, -0.05)
    # Its edges, half up and half along the wall, so that one sees the blade both from below and from the side.
    edge = unit(np.cross(way, unit(s.way(0.75, 1.0, 0.0))))
    ridge = unit(np.cross(edge, way))
    # In the light picture of the stone: that of the iron is so dark that one sees nothing of it against the sky.
    k.cut.brush, k.cut.shift = STEEL, np.zeros(2)
    form = [(0.0, 0.020), (0.10, 0.058), (0.18, 0.066), (0.28, 0.040), (0.35, 0.018)]
    for (t0, w0), (t1, w1) in zip(form, form[1:]):
        for side in (-1, 1):
            for up in (-1, 1):
                p, q = at + way * t0, at + way * t1
                k.cut.quad(p + edge * w0 * side, q + edge * w1 * side, q + ridge * 0.010 * up, p + ridge * 0.010 * up, normal=ridge * up + edge * 0.25 * side)
    k.pole(at + way * 0.34, at + way * 0.47, 0.017, STEEL * 0.85, k.cut, n=6, thin=1.35, ends=False)
    k.pole(at + way * 0.45, at + way * (0.47 + long), 0.021, OAK * 2.4, n=6, thin=0.95)
    # The splinters where it broke.
    for i in range(3):
        t = 2 * pi * i / 3 + lean
        p = at + way * (0.46 + long) + (edge * cos(t) + ridge * sin(t)) * 0.010
        k.pole(p, p + way * r.uniform(0.03, 0.09), 0.007, OAK * 2.3, n=3, thin=0.2, ends=False)
    # The stone that it chipped, and what the rain has brought down from it.
    for _ in range(3):
        e, f = r.uniform(-0.07, 0.07, 2)
        patch(k, k.cut, s, [(u + e - 0.05, y + f), (u + e, y + f - 0.04), (u + e + 0.05, y + f), (u + e, y + f + 0.045)], CUT * 1.15, 0.014)
    for i in range(3):
        a, b, down = u + r.uniform(-0.035, 0.035), r.uniform(0.006, 0.014), r.uniform(0.16, 0.48)
        k.cut.brush, k.cut.shift = CUT * vec(0.98, 0.82, 0.68), np.zeros(2)
        q = [(a - b, y - 0.03), (a + b, y - 0.03), (a + b * 0.5 + 0.01 * i, y - 0.03 - down), (a - b * 0.5 + 0.01 * i, y - 0.03 - down * 0.9)]
        k.cut.face([s.at(*c, 0.016 + 0.002 * i) for c in q], s.out, [(c, -d) for c, d in q], tones=[0.86, 0.86, 1.05, 1.05])


# 2. "Wall walks roofed in exposed stretches, and timber hoardings stored rather than permanently mounted."


def roofed(k, piece, s_in):
    """A roof of boards over the walk, on posts, and under it what is hung out over the country when somebody comes. It ends in the walls of
    the towers on both sides. What stops a body there goes to `k.solids`, as (from, to) along the wall and across it, and how high over the walk."""
    r = np.random.default_rng(1300 + piece.first)
    long = wall_plan.side(piece.edge)[2]
    # No post stands by the doors of the towers, and no roof hangs in their rooms.
    free, lo, hi = lambda u, far: far < u < long - far, max(piece.u0, wall_way.ROOFED), min(piece.u1, long - wall_way.ROOFED)
    y0, eave, ridge, wide = WALK + w.FLOOR, WALK + w.FLOOR + 2.35, WALK + w.FLOOR + 4.0, 2.42
    mid = Side(s_in.o - s_in.out * THICK / 2, s_in.along, s_in.out)
    n = piece.count * 3
    for i in range(n + 1):
        u = piece.u0 + (piece.u1 - piece.u0) * i / n
        if (i < n or piece.u1 > 90) and free(u, wall_way.FRONT + 0.3):
            for way in (-1, 1):
                k.solids.append(((u - 0.1, u + 0.1), (way * 1.95 - 0.1, way * 1.95 + 0.1), 2.5))
                k.beam(mid.at(u, y0, way * 1.95), mid.at(u, eave + 0.1, way * 1.95), 0.17, 0.17, OAK * 1.15, up=mid.out, chip=0, spread=0.2)
                k.beam(mid.at(u, eave - 0.7, way * 1.95), mid.at(u, eave + 0.32, way * 1.0), 0.11, 0.12, OAK, chip=0, ends=False)
                k.beam(mid.at(u, eave - 0.06, way * (wide + 0.1)), mid.at(u, ridge - 0.06, 0), 0.12, 0.14, OAK * 0.9, chip=0, ends=False)
            k.beam(mid.at(u, eave + 0.12, -2.1), mid.at(u, eave + 0.12, 2.1), 0.15, 0.17, OAK, chip=0)
    for way in (-1, 1):
        k.beam(mid.at(lo, eave + 0.02, way * 1.95), mid.at(hi, eave + 0.02, way * 1.95), 0.16, 0.18, OAK, chip=0, cut=4.0)
        # Boards from the ridge to the eaves, silver of weather. Some are new, and some stick out farther at the eaves. They
        # all meet, and all reach the ridge: a gap of a finger is narrower than a point of the picture from the street, and glitters when one walks under it. The
        # light comes in where a whole board has gone, half-way between two rafters, or one of them would leave such a gap beside it.
        u, gone = piece.u0, piece.u0 + (piece.u1 - piece.u0) * (int(r.integers(2, n - 2)) + 0.5) / n
        while u < piece.u1 - 0.05:
            e = min(u + r.uniform(0.26, 0.42), piece.u1)
            slip, lift = (r.uniform(0.04, 0.12) if r.random() < 0.06 else 0.0), r.uniform(0.0, 0.03)
            if u <= gone < e or not free((u + e) / 2, wall_way.ROOFED):
                u = e
                continue
            tone = OAK * vec(1.5, 1.55, 1.65) * r.uniform(0.75, 1.25) if r.random() > 0.07 else OAK * vec(2.3, 1.9, 1.4)
            k.oak.brush, k.oak.shift = tone, r.uniform(0, 1, 2)
            # However long it is, it lies in one plane with the others.
            low, high = (wide + 0.28 + slip, eave - 0.20 - slip * (ridge - eave + 0.20) / (wide + 0.28) + lift), (0.0, ridge + lift)
            q = [mid.at(a, y, way * d) for a, (d, y) in ((u - 0.004, low), (e + 0.004, low), (e + 0.004, high), (u - 0.004, high))]
            k.oak.quad(*q, normal=mid.way(0, wide, way * (ridge - eave)))
            k.oak.brush = OAK * 0.55
            # All in one plane, or one sees the sky between two that do not lie alike.
            k.oak.quad(*(p - UP * (0.035 + lift) for p in q), normal=-mid.way(0, wide, way * (ridge - eave)))
            u = e
    k.beam(mid.at(lo, ridge + 0.02, 0), mid.at(hi, ridge + 0.02, 0), 0.26, 0.10, OAK * 1.2, chip=0, cut=4.0)
    # The hoardings: panels of boards on edge, and the timbers that carry them.
    for c in np.arange(piece.u0 + 3.0, piece.u1 - 3.0, 5.4):
        d, high = -1.05 + r.uniform(-0.1, 0.1), y0
        if not free(c, wall_way.FRONT + 2.6):
            continue
        if r.random() < 0.55:
            count = int(r.integers(3, 6))
            k.solids.append(((c - 2.1, c + 2.1), (d - 0.03, d + 0.10 * count), 1.6))
            for j in range(count):
                a = d + 0.10 * j
                x0, x1 = c - 1.9 + r.uniform(-0.2, 0.2), c + 1.9 + r.uniform(-0.2, 0.2)
                k.plain(k.oak, mid.frame(), (x0, x1), (y0 + 0.02, y0 + 1.55 + r.uniform(-0.08, 0.08)), (a, a + 0.05), OAK * r.uniform(0.8, 1.5), skip="d", grain=0)
        else:
            k.solids.append(((c - 2.4, c + 2.4), (d - 0.33, d + 0.70), 0.72))
            for layer in range(4):
                for j in range(4 - layer // 2):
                    a = d - 0.3 + 0.24 * j + 0.05 * layer
                    k.plain(k.oak, mid.frame(), (c - 2.1 + r.uniform(-0.3, 0.2), c + 2.1 + r.uniform(-0.2, 0.3)), (high + 0.17 * layer, high + 0.17 * layer + 0.155), (a, a + 0.2), OAK * r.uniform(0.9, 1.7), skip="d", grain=0)


# 3. The Cut ran out through the wall here until the river was turned, F.363 to 369.

ARCH, HALF = 451.6, 5.4


def sunk(u, y):
    """The ground of an old channel settles, and the wall with it."""
    return 0.20 * np.exp(-(((u - 445.0) / 9.0) ** 2)) * max(1 - y / WALK, 0)


def water(k, s, inner):
    r = np.random.default_rng(1400 + inner)
    arch = parts.Segment(2.15, HALF, 2.3)
    c = Side(s.o + s.along * ARCH, s.along, s.out)
    n = 23
    parts.ring(k, c, arch, (0.0, 0.62), (-0.05, 0.055), n, CUT * 0.92, soffit=False, lip=True)
    parts.ring(k, c, arch, (0.62, 0.80), (0.0, 0.12), n // 2 | 1, CUT * 0.80, soffit=False, uneven=0.008)
    # The legs, with the grooves that the hatch went up and down in. Ropes and ice have worn them.
    for way in (-1, 1):
        y, i = -0.6, 0
        while y < 2.10:
            h = min(r.uniform(0.34, 0.50), 2.14 - y)
            far = 0.86 if i % 2 else 0.56
            x = sorted((way * HALF, way * (HALF + far)))
            k.tint(k.cut, CUT * 0.80, 0.12)
            k.cut.quad(c.at(x[0], y + 0.006, 0.05), c.at(x[1], y + 0.006, 0.05), c.at(x[1], y + h - 0.006, 0.05), c.at(x[0], y + h - 0.006, 0.05), normal=c.out)
            y, i = y + h, i + 1
        for e, wide in ((0.16, 0.11), (0.38, 0.05)):
            x = way * (HALF + e)
            patch(k, k.cut, c, [(x - wide / 2, -0.5), (x + wide / 2, -0.5), (x + wide * 0.4, 2.5), (x - wide * 0.4, 2.5)], CUT * 0.22, 0.056)
    # What it was filled with, in the hurry of six summers, and a drain at the bottom that still weeps.
    xs = np.linspace(-HALF, HALF, 13)
    for a, b in zip(xs, xs[1:]):
        ys = np.linspace(-0.6, 1.0, 5)
        for t0, t1 in zip(ys, ys[1:]):
            lo = lambda x, t: -0.6 + (arch.high(x, 0.02) + 0.6) * (t + 0.6) / 1.6
            q = [(a, lo(a, t0)), (b, lo(b, t0)), (b, lo(b, t1)), (a, lo(a, t1))]
            p = [c.at(*e, 0.012) for e in q]
            k.stone.brush, k.stone.shift = RUBBLE * vec(0.92, 0.94, 0.98), vec(0.13, 0.4)
            k.stone.face(p, c.out, [(x, -y) for x, y in q], tones=list(soiled(stains(p, arch.y + arch.b, 0.2, 8))))
    patch(k, k.dark, c, [(-0.42, 0.10), (0.02, 0.10), (0.02, 0.46), (-0.2, 0.56), (-0.42, 0.46)], vec(0.05, 0.045, 0.04), 0.018)
    k.plain(k.cut, c.frame(-0.2, 0.0, 0), (-0.42, 0.42), (0.0, 0.10), (0.0, 0.14), CUT * 0.5, skip="b")
    for i in range(5):
        x = -0.2 + r.uniform(-0.2, 0.2)
        patch(k, k.cut, c, [(x - 0.05, -0.3), (x + 0.06, -0.3), (x + 0.02, 0.04), (x - 0.02, 0.04)], vec(0.34, 0.36, 0.22), 0.150)


# 4. Flood history belongs below waist height.

# Where the water stood long enough to leave its salt: how high, how broad and how light.
FLOODS = ((0.36, 0.050, 0.80), (0.93, 0.055, 1.02), (1.36, 0.070, 1.12))


def silt(u, y):
    """What the river has made of the colour of a place: black and green at its foot, and less and less up to the highest water."""
    deep = np.clip((1.95 + 0.35 * noise([(u * 0.12, 0.0, 1.0)], 81)[0] - y) / 1.75, 0, 1)
    return 1 - deep * vec(0.60, 0.52, 0.66)


def floods(k, s, piece, inner):
    """Three floods left a line of salt each, the highest at the breast of a grown person. It has worn away here and there."""
    step = 0.55
    us = np.arange(piece.u0, piece.u1 + 0.01, step)
    for n, (y, high, tone) in enumerate(FLOODS):
        side = float(n) + 10 * inner
        line = [y + 0.07 * a + 0.025 * b for a, b in zip(noise([(u * 0.16, side, 0.0) for u in us], 83), noise([(u * 1.1, side, 0.0) for u in us], 84))]
        kept = noise([(u * 0.21, side, 2.0) for u in us], 82) + 0.35 * noise([(u * 1.3, side, 5.0) for u in us], 85) + 0.52
        for i in range(len(us) - 1):
            a, b = max(kept[i], 0), max(kept[i + 1], 0)
            if a + b <= 0:
                continue
            d = 0.158 if y < 0.60 else 0.013
            t0, t1 = high * min(a * 1.6, 1) + 0.004, high * min(b * 1.6, 1) + 0.004
            patch(k, k.cut, s, [(us[i], line[i] - t0 * 0.35), (us[i + 1], line[i + 1] - t1 * 0.35), (us[i + 1], line[i + 1] + t1), (us[i], line[i] + t0)], CUT * vec(1.0, 1.0, 0.98) * tone * 0.92, d)


# 5. "The old shell still stands by the water."

GAOL, WIDE, STOREY = 47.0, 15.0, 3.05


def gaol_holes():
    out = [(GAOL + x - 0.40, GAOL + x + 0.40, 1.55, 2.35) for x in (-4.6, 0.2)]
    for y in (STOREY, 2 * STOREY):
        out += [(GAOL + x - 0.12, GAOL + x + 0.12, y - 0.13, y + 0.13) for x in np.arange(-WIDE / 2 + 0.7, WIDE / 2, 0.86)]
    return out


def gaol(k, s):
    """What the house left on the wall it leant against: its lime, the holes of its floors, the line of its roof, two windows walled up."""
    r = np.random.default_rng(1600)
    left, right, top = GAOL - WIDE / 2, GAOL + WIDE / 2, 7.4
    roof = lambda u: top + 3.1 * (1 - abs(u - GAOL) / (WIDE / 2))
    holes = gaol_holes()
    # Its lime, room by room. The lower one was blacker, for they had a fire there.
    def coat(u, y):
        wear = noise([(u * 0.30, y * 0.36, 4.0)], 91)[0] + 0.55 * noise([(u * 0.95, y * 0.95, 2.0)], 92)[0] + 0.30 * noise([(u * 2.6, y * 2.6, 7.0)], 93)[0]
        # Where the fire was, down by the floor, the heat has taken all of it.
        level = (0.02 if y < STOREY else 0.16 if y < 2 * STOREY else -0.10) - 1.6 * np.exp(-(((u - GAOL - 5.0) / 2.2) ** 2) - (max(y, 0) / 1.3) ** 2)
        edge = min(roof(u) - 0.12 - y, u - left, right - u, abs(y - round(y / STOREY) * STOREY) - 0.20 if y > 1.5 else y - 0.1)
        for h in holes[:2]:
            edge = min(edge, max(h[0] - 0.36 - u, u - h[1] - 0.36, h[2] - 0.24 - y, y - h[3] - 0.32))
        return min(wear + level, edge * 2.5)

    def tone(u, y):
        smoke = np.exp(-(((u - GAOL - 5.0) / 1.7) ** 2)) * (0.78 if y < STOREY else 0.55)
        return WASH * (0.42 if y < STOREY else 0.66 if y < 2 * STOREY else 0.58) * (1 - smoke) * (1 + 0.12 * noise([(u * 0.5, y * 0.5, 1.0)], 94)[0])

    flake(k, k.plaster, s, np.arange(left, right + 0.01, 0.30), np.arange(0.1, roof(GAOL) + 0.3, 0.30), coat, tone)
    for h in holes[2:]:
        w.recess(k, s, h, 0.22, WALL * 0.5)
        if r.random() < 0.2:
            k.plain(k.oak, s.frame(), (h[0] + 0.03, h[1] - 0.03), (h[2] + 0.02, h[3] - 0.03), (-0.2, r.uniform(0.02, 0.12)), OAK * 0.4, skip="b")
    # The windows of the ward. Behind the stones in them are the bars.
    for u0, u1, y0, y1 in holes[:2]:
        patch(k, k.stone, s, [(u0, y0), (u1, y0), (u1, y1), (u0, y1)], RUBBLE * 0.8, -0.07)
        w.recess(k, s, (u0, u1, y0, y1), 0.07, WALL * 0.6)
        for i in range(4):
            x = u0 + 0.16 * (i + 1)
            k.plain(k.iron, s.frame(x, 0, 0), (-0.016, 0.016), (y0, y1), (-0.045, -0.015), RUST * 1.6, skip="bud")
        for x in ((u0 - 0.22, u0), (u1, u1 + 0.22)):
            k.plain(k.cut, s.frame(), x, (y0 - 0.02, y1 + 0.02), (0.0, 0.03), CUT * 0.85, skip="b")
        k.plain(k.cut, s.frame(), (u0 - 0.34, u1 + 0.34), (y1 + 0.02, y1 + 0.27), (0.0, 0.05), CUT * 0.90, skip="b")
        k.plain(k.cut, s.frame(), (u0 - 0.30, u1 + 0.30), (y0 - 0.18, y0 - 0.02), (0.0, 0.08), CUT * 0.78, skip="b")
    # Days, by somebody who had many.
    for row in range(5):
        for i in range(r.integers(14, 27)):
            x, y = GAOL + 1.3 + 0.062 * i + 0.05 * (i // 5), 1.98 - 0.17 * row
            if i % 5 == 4:
                scratch(k, s, (x - 0.27, y - 0.01), (x - 0.02, y + 0.10), 0.013, CUT * 0.30, 0.014)
            else:
                scratch(k, s, (x, y), (x + r.uniform(-0.01, 0.01), y + 0.10), 0.013, CUT * 0.30, 0.014)
    # The line of its roof: the stones that kept the rain out of the joint.
    for way in (-1, 1):
        us = np.linspace(GAOL, GAOL + way * (WIDE / 2 + 0.5), 13)
        for a, b in zip(us, us[1:]):
            if r.random() < 0.14:
                continue
            ya, yb = roof(a), roof(b)
            k.tint(k.cut, CUT * 0.72, 0.12)
            q = [(a, ya), (b, yb), (b, yb + 0.17), (a, ya + 0.17)]
            k.cut.quad(*(s.at(*e, 0.10) for e in q), normal=s.out)
            k.cut.quad(s.at(a, ya + 0.17, 0), s.at(b, yb + 0.17, 0), s.at(b, yb + 0.17, 0.10), s.at(a, ya + 0.17, 0.10), normal=s.way(way * 0.4, 1, 0))
            k.cut.quad(s.at(a, ya, 0), s.at(b, yb, 0), s.at(b, yb, 0.10), s.at(a, ya, 0.10), normal=s.way(-way * 0.4, -1, 0))
    # "The ward hands closed the passage beside it."
    c = Side(s.o + s.along * (right + 2.1), s.along, s.out)
    arch = parts.Segment(1.95, 0.85, 0.62)
    parts.ring(k, c, arch, (0.0, 0.30), (0.0, 0.05), 9, CUT * 0.88, soffit=False)
    for way in (-1, 1):
        for i in range(5):
            x = sorted((way * 0.85, way * (1.27 if i % 2 else 1.10)))
            k.plain(k.cut, c.frame(), x, (0.39 * i + 0.005, 0.39 * i + 0.385), (0.0, 0.05), CUT * 0.82, skip="b", spread=0.14)
    xs = np.linspace(-0.85, 0.85, 6)
    for a, b in zip(xs, xs[1:]):
        patch(k, k.stone, c, [(a, -0.4), (b, -0.4), (b, arch.high(b, 0.02)), (a, arch.high(a, 0.02))], RUBBLE * 0.85, 0.013)


# 0 again. "Small productive gardens survive along the inner wall. They are narrow leases." The sun is on this side from noon,
# and never on the inside of the west. These are the middles of the rows, each within a lease.

LEASES = (40.4, 64.8, 95.9, 120.2)
# Where beams will go from the west wall to the houses over the lane.
BEAMS = (472.0, 516.0)
# What the picture of plaster has to be multiplied by to be a leaf, and a pear.
LEAF, PEAR = vec(0.150, 0.245, 0.105), vec(1.30, 1.34, 0.56)


def trees(c):
    """The stems on a lease: two pears, trained flat against the stone."""
    return c + 0.05, c + 4.05


def espaliers(k, s, piece):
    """Fruit against a wall that is warm till the evening: laths, two pear trees to a lease, and the pears on them."""
    r = np.random.default_rng(1700 + piece.first)
    for c in (c for c in LEASES if piece.u0 < c < piece.u1):
        a, b = c - 2.05, c + 6.1
        # Whose it is, burnt into a board.
        k.plain(k.oak, s.frame(), (c + 1.70, c + 2.40), (3.02, 3.22), (0.05, 0.085), OAK * 1.6, skip="b")
        for i in range(4):
            scratch(k, s, (c + 1.81 + 0.14 * i, 3.07), (c + 1.85 + 0.14 * i + r.uniform(-0.05, 0.05), 3.18), 0.018, CUT * 0.12, 0.088)
        for y in (0.75, 1.30, 1.85, 2.40, 2.95):
            k.plain(k.oak, s.frame(), (a, b), (y - 0.018, y + 0.018), (0.05, 0.075), OAK * 1.3, skip="bd", spread=0.25)
        for u in np.linspace(a + 0.1, b - 0.1, 9):
            k.plain(k.oak, s.frame(u, 0, 0), (-0.02, 0.02), (0.55, 3.10), (0.025, 0.05), OAK * 1.2, skip="bd", spread=0.25)
        for foot in trees(c):
            k.pole(s.at(foot, 0.0, 0.12), s.at(foot, 2.9, 0.09), 0.045, OAK * vec(0.9, 0.85, 0.8), n=5, thin=0.35, ends=False)
            for y in (0.75, 1.30, 1.85, 2.40):
                for way in (-1, 1):
                    end = foot + way * (1.90 - 0.22 * (y - 0.7)) * r.uniform(0.88, 1.02)
                    k.pole(s.at(foot, y - 0.10, 0.10), s.at(foot + way * 0.35, y + 0.02, 0.09), 0.024, OAK * 0.8, n=4, ends=False)
                    k.pole(s.at(foot + way * 0.35, y + 0.02, 0.09), s.at(end, y + 0.04, 0.09), 0.020, OAK * 0.8, n=4, thin=0.4, ends=False)
                    for t in np.linspace(0.10, 1.02, 36):
                        leaf(k, s, r, foot + (end - foot) * t + r.uniform(-0.04, 0.04), y + 0.04 + r.uniform(-0.09, 0.15), r.uniform(0.058, 0.094))
                    for t in r.uniform(0.25, 0.95, 1 + int(r.random() < 0.5)):
                        pear(k, s.at(foot + (end - foot) * t, y - 0.10, 0.115), r)
            for y in np.arange(2.42, 3.08, 0.035):
                leaf(k, s, r, foot + r.uniform(-0.15, 0.15), y, r.uniform(0.058, 0.094))


def leaf(k, s, r, u, y, size):
    """One leaf, twice `size` long and pointed at both ends. It hangs a little out from the wall, and some have begun to turn."""
    old = r.random() < 0.08
    k.plaster.brush, k.plaster.shift = LEAF * r.uniform(0.60, 1.40) * (vec(3.0, 1.5, 0.9) if old else vec(r.uniform(0.85, 1.25), 1, 1)), r.uniform(0, 1, 2)
    # Most of them hang down.
    turn = -pi / 2 + r.normal(0, 0.9)
    along, over = (cos(turn), sin(turn)), (-sin(turn), cos(turn))
    tilt, wide = r.uniform(-0.5, 0.5, 2), r.uniform(0.40, 0.56)
    ring = [(size * (p * along[0] + q * wide * over[0]), size * (p * along[1] + q * wide * over[1])) for p, q in ((-1, 0), (-0.05, -1), (1, 0), (-0.05, 1))]
    # Out of the wall, and never behind the branch.
    k.plaster.face([s.at(u + a, y + b, 0.125 + 0.3 * (a * tilt[0] + b * tilt[1])) for a, b in ring], s.way(-0.3 * tilt[0], 0.35 - 0.3 * tilt[1], 1), ring)


def pear(k, at, r):
    k.plaster.brush, k.plaster.shift = PEAR * r.uniform(0.75, 1.15) * vec(r.uniform(0.95, 1.25), 1, 1), r.uniform(0, 1, 2)
    k.lathe(k.plaster, parts.Frame(at[0], at[2], 0.0, at[1]), [(0.006, 0.0), (0.047, 0.034), (0.040, 0.070), (0.012, 0.122)], 6)


def far_espaliers(k, s, piece):
    """What is left of them from afar: green along the branches."""
    for c in (c for c in LEASES if piece.u0 < c < piece.u1):
        for foot in trees(c):
            k.plaster.brush, k.plaster.shift = LEAF * 0.85, np.zeros(2)
            for y in (0.75, 1.30, 1.85, 2.40):
                half = 1.85 - 0.22 * (y - 0.7)
                k.plaster.quad(*(s.at(foot + a, y + b, 0.12) for a, b in ((-half, 0.0), (half, 0.0), (half, 0.13), (-half, 0.13))), normal=s.out)


# How the wall asks for them.


def chosen(edge, u0, u1, inner):
    """Gaps that belong to a trait: by the passage that the wards closed, and over the arch, where the wall sank."""
    r = np.random.default_rng(1800 + edge)
    own = [(5, GAOL + 7.9, 4.4, 2.9, 5), (5, GAOL - 11.6, 3.4, 4.9, 5), (3, ARCH - 1.0, 3.6, 5.3, 6), (3, ARCH - 5.6, 2.6, 7.4, 4)] if inner else []
    return [w.gap(r, u, wide, y, count) for e, u, wide, y, count in own if e == edge and u0 < u and u + wide + 0.8 < u1]


def of(edge, u0, u1, inner):
    """For a side of a piece: the holes in it, how it has sunk, where nothing else stands out, what is added, and what water has made of
    its colour."""
    holes, bare, more, sag, wash = [], [], [], None, None
    here = lambda a, b: a < u1 and b > u0
    if edge == 0 and here(BREACH - 7.5, BREACH + 7.5):
        bare.append((BREACH - 7.0, BREACH + 7.0))
        more.append(lambda k, s, p: breach(k, s, inner))
    if edge == 1 and inner and here(DRILL - 8, DRILL + 8):
        bare.append((DRILL - 8, DRILL + 8))
        more.append(lambda k, s, p: drill(k, s, inner))
    if edge == 3 and here(ARCH - 25, ARCH + 25):
        sag = sunk
        if here(ARCH - 7, ARCH + 7):
            bare.append((ARCH - 6.8, ARCH + 6.8))
            more.append(lambda k, s, p: water(k, s, inner))
    if edge == 4:
        wash = silt
        more.append(lambda k, s, p: floods(k, s, p, inner))
    if edge == 5 and inner and here(GAOL - 8, GAOL + 11):
        holes += [h for h in gaol_holes() if here(*h[:2])]
        bare.append((GAOL - 8.3, GAOL + 11.5))
        more.append(lambda k, s, p: gaol(k, s))
    if edge == 0 and inner and any(here(c - 3, c + 7) for c in LEASES):
        bare += [(c - 3.0, c + 7.0) for c in LEASES]
        more.append(espaliers)
    if edge == 6 and inner:
        bare.append(BEAMS)
    return holes, bare, more, sag, wash
