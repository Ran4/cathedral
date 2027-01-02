"""What the last houses in the east have that only those who live there would hang out (features/implemented/vertikalitet/M5D_ostra_muren.md).

They stand on the way down from the small church and on both ends of the road along the wall. These forms are large and few, for what one
sees from down the street is an outline and a colour. `Street.across` says which house has what, as for the houses of `opposite.py`:

    {"omb_f0404": ("sundial",)}

All of it hangs `CLEAR` over the street or lies on the wall, so nothing here stops a body. What the simple form shows is in `h.shut` and
`h.flown`, which `opposite.afar` draws, or in `h.own_far`. What goes from house to house (`Street.spanned`) is in `opposite.SPANS`.
"""
from math import cos, pi, radians, sin

import numpy as np

import far
from frame import OLD
from kit import UP, unit, vec
from northside import IRON, MADDER, SOOT, STRAW, UNDYED, WALNUT, WELD, WOAD, cloth, dye, loft, pole, quiet, shut
from opposite import HEMP, HUNG, OWN_STOREYS, SPANS, framed, plain, pole_of
from westside import sweep

LIMEWASH = vec(0.400, 0.380, 0.325)
BRASS = vec(0.320, 0.200, 0.066)
WHITE = vec(0.420, 0.400, 0.350)
CHESTNUT = vec(0.165, 0.072, 0.036)
WICKER = vec(0.215, 0.150, 0.080)


def patch(k, s, ring, d, tone, lit=0.30, way=None):
    """Something painted, with any outline that bends outwards alone. It takes its shade from the air before it."""
    dye(k, tone)
    q = [s.at(u, y, d) for u, y in ring]
    way = s.out if way is None else way
    k.dark.face(q, way, [(0, 0)] * len(ring), probes=[p + way * lit for p in q])


def box(a, b, c, e):
    return [(a, c), (b, c), (b, e), (a, e)]


def disc(u, y, a, b=None, n=12):
    return [(u + a * cos(2 * pi * i / n), y + (b or a) * sin(2 * pi * i / n)) for i in range(n)]


def gable_of(h, where=0.0):
    """The gable nearest to this place along the house, as its part, how high its ridge is and how steep it is."""
    p = min(h.parts, key=lambda q: abs(q.mid - where * h.wide))
    return (p, *p.roof[2:4]) if p.roof[0] == "gable" else (None, 0, 0)


# The way down from the small church.


# As the sky of the game has it (`solar_direction` in `src/weather/render.rs`): the sun comes up from +X and stands over +Z at noon.
LATITUDE, DECLINATION = radians(48.0), radians(23.44)


def sun(hour):
    turn = (hour / 24 - 0.5) * 2 * pi
    up = sin(LATITUDE) * sin(DECLINATION) + cos(LATITUDE) * cos(DECLINATION) * cos(turn)
    return vec(-cos(DECLINATION) * sin(turn), up, (sin(LATITUDE) * up - sin(DECLINATION)) / cos(LATITUDE))


# Half as thick as the rod: its shadow is to show on both sides of the stroke that it falls on, and at 24 mm it was a mere line.
ROD = 0.038


def sundial(k, h, clear, r):
    """A young guard of the wall has been promised a cart, and it is late. So that nobody can say that it is not, there is a sundial in the gable, and it
    goes right: the rod lies along the axis of the sky, and each line is where its shadow falls at that hour in the light of the game. At
    High Wick a candle is painted that has just been lit, and at the Waning one that has burned half down. By the line of ten there is a wheel, for
    that is when the cart was to come, and on the board under it one stroke for every day since then."""
    s = h.side
    p, peak, slope = gable_of(h)
    if p is None:
        return False
    half, low, high = 1.26, h.eave + 0.30, h.eave + 1.98
    d = p.front + 0.17
    if (peak - high) / slope < half - 0.25:
        return False
    u = p.mid
    f = s.frame(u, 0, 0)
    k.plain(k.oak, f, (-half, half), (low, high), (d - 0.10, d - 0.006), OLD * 0.42, skip="bf")
    patch(k, s, box(u - half, u + half, low, high), d, LIMEWASH)
    for a, b, c, e in ((-half - 0.05, half + 0.05, low - 0.05, low + 0.05), (-half - 0.05, half + 0.05, high - 0.05, high + 0.05), (-half - 0.05, -half + 0.05, low, high), (half - 0.05, half + 0.05, low, high)):
        k.plain(k.oak, f, (a, b), (c, e), (d - 0.02, d + 0.035), OLD * 0.46, skip="b", grain=0 if b - a > 1 else 1)
    # A red border inside the frame.
    edge, band = 0.13, 0.045
    for a, b, c, e in ((-half + edge, half - edge, low + edge, low + edge + band), (-half + edge, half - edge, high - edge - band, high - edge), (-half + edge, -half + edge + band, low + edge, high - edge), (half - edge - band, half - edge, low + edge, high - edge)):
        patch(k, s, box(u + a, u + b, c, e), d + 0.004, MADDER * 1.05)
    root = (u, high - 0.36)
    inner = (u - half + 0.24, u + half - 0.24, low + 0.24)
    axis = vec(0, -sin(LATITUDE), cos(LATITUDE))
    lines = {}
    for hour in range(8, 18):
        to = sun(hour)
        # Before ten and after four the sun goes along the wall, and the board lies in the shade of its own gable.
        if to @ s.out < 0.15:
            continue
        # The shadow of the rod from its root, in the plane of the board.
        way = axis - to * (axis @ s.out) / (to @ s.out)
        x, y = way @ s.along, way[1]
        if y > -0.02:
            continue
        ends = [(inner[0] - root[0]) / x if x < 0 else (inner[1] - root[0]) / x if x > 0 else 9e9, (inner[2] - root[1]) / y]
        t = min(ends)
        lines[hour] = (unit(vec(x, y)), float(np.hypot(x, y)) * t)
    for hour, (way, long) in lines.items():
        bell = hour in (12, 15)
        wide, start, tone = (0.030, 0.30, MADDER * 1.05) if bell else (0.016, 0.34, SOOT * 1.4)
        across = vec(-way[1], way[0]) * wide
        a, b = vec(*root) + way * start, vec(*root) + way * (long - (0.26 if bell or hour == 10 else 0.02))
        if (b - a) @ way > 0.05:
            patch(k, s, [tuple(a - across), tuple(a + across), tuple(b + across), tuple(b - across)], d + 0.005, tone)
        c = vec(*root) + way * (long - 0.12)
        if bell:
            # A candle that is whole, and one that is half as long and has run.
            tall = 0.25 if hour == 12 else 0.11
            x, y = c[0], inner[2] + 0.02
            patch(k, s, box(x - 0.045, x + 0.045, y, y + tall), d + 0.010, WELD * 1.15)
            if hour == 15:
                patch(k, s, box(x - 0.085, x + 0.085, y, y + 0.035), d + 0.011, WELD * 1.0)
            patch(k, s, [(x, y + tall + 0.015), (x + 0.040, y + tall + 0.065), (x, y + tall + 0.155), (x - 0.040, y + tall + 0.065)], d + 0.011, vec(0.400, 0.140, 0.040))
        elif hour == 10:
            for a_, tone in ((0.120, WOAD * 1.1), (0.082, LIMEWASH)):
                patch(k, s, disc(c[0], c[1], a_), d + (0.010 if a_ > 0.1 else 0.013), tone)
            for i in range(3):
                t = pi * i / 3 + 0.3
                x, y = cos(t), sin(t)
                patch(k, s, [(c[0] + 0.10 * x * e - 0.012 * y * g, c[1] + 0.10 * y * e + 0.012 * x * g) for e, g in ((-1, -1), (1, -1), (1, 1), (-1, 1))], d + 0.016, WOAD * 1.1)
    # A sun with a face round the root of the rod.
    for i in range(12):
        t = 2 * pi * i / 12
        patch(k, s, [(root[0] + a * cos(t + e), root[1] + a * sin(t + e)) for a, e in ((0.13, -0.16), (0.13, 0.16), (0.26 if i % 2 else 0.21, 0.0))], d + 0.008, WELD * (1.25 if i % 2 else 1.05))
    patch(k, s, disc(*root, 0.15), d + 0.012, WELD * 1.3)
    for x in (-0.055, 0.055):
        patch(k, s, disc(root[0] + x, root[1] + 0.035, 0.017, n=6), d + 0.015, SOOT)
    patch(k, s, [(root[0] - 0.07, root[1] - 0.045), (root[0] + 0.07, root[1] - 0.045), (root[0] + 0.035, root[1] - 0.085), (root[0] - 0.035, root[1] - 0.085)], d + 0.015, MADDER)
    # The rod, a ball at its tip, and two stays that hold it where it is.
    # They are of wood: what is small and dark throws no shadow in the game (`fronts.rs`), and this is there for its shadow.
    tip, foot = s.at(*root, d) + axis * 0.60, s.at(*root, d - 0.02)
    k.pole(foot, tip, ROD, OLD * 0.16, k.oak, 6, 1.0, ends=False)
    g = s.frame(0, 0, 0)
    g.o = tip
    k.oak.brush = vec(1.5, 0.95, 0.30)
    k.lathe(k.oak, g, [(0.0, -0.075), (0.056, -0.044), (0.075, 0.0), (0.056, 0.044), (0.0, 0.075)], 8)
    for way in (-1, 1):
        k.pole(s.at(root[0] + 0.30 * way, root[1] - 0.02, d), foot + (tip - foot) * 0.55, 0.008, plain(IRON), k.dark, 3, 1.0, ends=False)
    # And the days, in chalk on a board of their own, tied in fives.
    x0, y0 = u - 0.60, low - 0.30
    k.plain(k.oak, f, (-0.74, 0.74), (y0 - 0.04, y0 + 0.20), (d - 0.05, d + 0.01), OLD * 0.30, skip="b", grain=0)
    for i in range(13):
        x = x0 + 0.075 * i + 0.06 * (i // 5)
        if i % 5 == 4:
            patch(k, s, [(x - 0.33, y0 + 0.010), (x - 0.31, y0), (x + 0.005, y0 + 0.145), (x - 0.015, y0 + 0.160)], d + 0.017, WHITE)
        else:
            patch(k, s, [(x - 0.011, y0 + 0.01), (x + 0.011, y0), (x + 0.016, y0 + 0.155), (x - 0.006, y0 + 0.16)], d + 0.014, WHITE)
    shut(h, u, 2 * half, low, high - low, d, LIMEWASH * 0.92)
    shut(h, u, 0.30, root[1] - 0.15, 0.30, d + 0.02, WELD * 1.2)
    for x in (-half, half):
        shut(h, u + x, 0.09, low, high - low, d + 0.03, MADDER * 0.6)
    shut(h, u, 2 * half, low - 0.05, 0.09, d + 0.03, MADDER * 0.6)
    return True


def hand(k, f, big, dyes, fingers):
    """A hand of wool as high as a child, stuffed with straw: Y goes up from the cuff. `fingers` or a mitten. Gives how high it is."""
    main, other = dyes
    g = f.on()
    g.x, g.y, g.z = g.x * big, g.y * big, g.z * big
    rings = [(0.150, 0.100, 0.00), (0.165, 0.110, 0.05), (0.145, 0.100, 0.10), (0.165, 0.110, 0.15), (0.150, 0.100, 0.20), (0.215, 0.120, 0.32), (0.245, 0.122, 0.46), (0.240, 0.112, 0.58)]
    for i, (a, b) in enumerate(zip(rings, rings[1:])):
        # The cuff is in ribs of the other colour, and so is a band over the knuckles.
        dye(k, other if i in (0, 2, 5) else main)
        loft(k, g, [(a[0], a[1], a[2], 0, 0), (b[0], b[1], b[2], 0, 0)], 10)
    dye(k, SOOT)
    k.dark.face([g.at(0.150 * cos(2 * pi * i / 10), 0.004, 0.100 * sin(2 * pi * i / 10)) for i in range(10)], -g.y, [(0, 0)] * 10)
    tones = [plain(main), plain(main), plain(other if not fingers else main * 1.06)]
    if fingers:
        for x, lean, long in ((-0.178, -0.10, 0.30), (-0.060, -0.03, 0.40), (0.060, 0.03, 0.42), (0.178, 0.11, 0.34)):
            points = [g.at(x, 0.54, 0), g.at(x + lean * 0.35, 0.58 + long * 0.45, 0.01), g.at(x + lean * 0.8, 0.58 + long * 0.85, 0.02), g.at(x + lean, 0.58 + long, 0.02)]
            sweep(k.dark, points, [e * big for e in (0.072, 0.068, 0.060, 0.026)], tones, 7, (False, True), up=g.z)
        # It has been darned at the end of one of them, with what there was.
        sweep(k.dark, [g.at(0.084, 0.90, 0.015), g.at(0.092, 1.005, 0.02)], [0.068 * big, 0.034 * big], [plain(other)], 7, (False, True), up=g.z)
    else:
        loft(k, g, [(0.240, 0.112, 0.58, 0, 0), (0.222, 0.108, 0.74, 0, 0)], 10)
        dye(k, other)
        loft(k, g, [(0.222, 0.108, 0.74, 0, 0), (0.178, 0.094, 0.88, 0, 0)], 10)
        dye(k, main)
        loft(k, g, [(0.178, 0.094, 0.88, 0, 0), (0.085, 0.060, 0.97, 0, 0), (0.01, 0.01, 0.985, 0, 0)], 10)
    points = [g.at(0.14, 0.24, 0), g.at(0.285, 0.38, 0.02), g.at(0.355, 0.52, 0.03), g.at(0.370, 0.60, 0.03)]
    sweep(k.dark, points, [e * big for e in (0.085, 0.086, 0.072, 0.030)], tones, 7, (False, True), up=g.z)
    return (1.0 if fingers else 0.98) * big


def gloves(k, h, clear, r):
    """Where there is a fair, a glove of wool as large as a child hangs on a pole over the gate, and as long as it hangs there nobody is taken or fined. Corin Quern
    has hung out a pair at home, and no two of Corin's gloves match: a red mitten and a blue glove with a darned finger. Seen from the street the
    whole house holds up its hands."""
    s = h.side
    first, big = min(h.parts[0].feet), 1.50
    for way, dyes, fingers in ((-1, (MADDER * 1.15, UNDYED * 1.05), False), (1, (WOAD * 1.25, WELD * 0.95), True)):
        p = h.parts[0] if way < 0 else h.parts[-1]
        u, y, d = way * 0.27 * h.wide, p.feet[first] + 2.05, p.outs[first]
        u = quiet(h, u / h.wide, 0.12, (y - 0.3, y + 0.3)) or u
        root, tip = s.at(u, y, d - 0.12), s.at(u + way * 0.34, y + 0.62, d + 1.28)
        k.pole(root, tip, 0.050, OLD * 0.5, n=6)
        k.pole(s.at(u, y - 0.75, d + 0.02), root + (tip - root) * 0.55, 0.034, OLD * 0.45, n=5)
        f = s.frame(0, 0, 0)
        f.o = tip - UP * 0.10
        # The thumbs are turned towards each other, as on two hands.
        g = f.on(turn=-way * 24, roll=-way * 7)
        if way > 0:
            g.x = -g.x
        high = hand(k, g, big, dyes, fingers)
        v = float((tip - s.o) @ s.along)
        out, low = float((tip - s.o) @ s.out), float((tip - s.o)[1]) - 0.10

        def simple(m, v=v, out=out, low=low, high=high, dyes=dyes, g=g, way=way):
            for a, b, wide, tone in ((0.0, 0.32, 0.30, dyes[1]), (0.32, 0.60, 0.48, dyes[0]), (0.60, 1.0, 0.40, dyes[0])):
                m.dark.brush = plain(tone * 0.80)
                ring = [g.at(x * big, y * high, 0) for x, y in ((-wide / 2, a), (wide / 2, a), (wide / 2, b), (-wide / 2, b))]
                for side in (1, -1):
                    m.dark.quad(*(q + g.z * 0.10 * side for q in ring), normal=g.z * side, probes=far.probes(ring, g.z * side))
                m.dark.quad(*(s.at(v, low + y * high, out + x) for x, y in ((-0.17, a), (0.17, a), (0.17, b), (-0.17, b))), normal=s.along * way)

        h.own_far.append(simple)
    return True


def goose(k, h, clear, r, where, way=1):
    """A hen has gone astray and nobody knows whose she is, and the house of the one who asks is the one with a goose over the street: of white
    wood, larger than life, flying along it with her neck stretched out, as if she had just left the window."""
    s, big = h.side, 1.32
    u, y, d = pole_of(h, where, 2.15)
    u = quiet(h, where, 0.15, (y - 0.2, y + 0.3)) or u
    line = pole(k, h, u, y, d, 1.72, 0.20, 0.046)
    middle = line(0.70)
    f = s.frame(0, 0, 0)
    f.o = middle - UP * 0.92
    if f.o[1] - 0.25 < max(clear, h.under["street"] + h.street.load):
        return False
    f = f.on(turn=-14 * way, roll=8 * way)
    f.x = f.x * way
    at = lambda x, v, z: f.at(x * big, v * big, z * big)
    white, grey = plain(WHITE), plain(vec(0.235, 0.215, 0.180))
    body = [(-0.64, 0.10, 0.030), (-0.44, 0.05, 0.095), (-0.18, 0.00, 0.170), (0.10, 0.00, 0.180), (0.32, 0.05, 0.120), (0.50, 0.10, 0.062), (0.72, 0.145, 0.045), (0.94, 0.170, 0.042), (1.02, 0.180, 0.060), (1.11, 0.175, 0.045)]
    sweep(k.dark, [at(x, v, 0) for x, v, _ in body], [e * big for *_, e in body], [white * e for e in (0.70, 0.85, 0.95, 1.0, 1.0, 0.95, 0.95, 1.0, 1.0)], 8, (True, True))
    sweep(k.dark, [at(1.10, 0.172, 0), at(1.24, 0.150, 0)], [0.042 * big, 0.014 * big], [plain(vec(0.320, 0.140, 0.034))], 6, (False, True))
    for z in (-1, 1):
        k.dark.brush = plain(SOOT)
        k.dark.face([at(1.040 + 0.014 * cos(t), 0.205 + 0.014 * sin(t), z * 0.058) for t in np.linspace(0, 2 * pi, 6)[:-1]], f.z * z, [(0, 0)] * 5)
    # The tail is a fan of three.
    for z in (-1, 0, 1):
        ring = [at(-0.55, 0.08, z * 0.04 - 0.03), at(-0.55, 0.08, z * 0.04 + 0.03), at(-0.90, 0.16, z * 0.15 + 0.055), at(-0.90, 0.16, z * 0.15 - 0.055)]
        for side in (1, -1):
            k.dark.brush = white * (0.9 if z else 1.0)
            k.dark.face([q + f.y * 0.005 * side for q in ring], f.y * side, [(0, 0)] * 4)
    for z in (-1, 1):
        # Up from the shoulder, level from the elbow, and five feathers that are dark at their ends.
        wing = lambda x, t, z=z: at(x, 0.09 + 0.42 * t - 0.20 * t * t, z * (0.13 + 1.02 * t))
        front = lambda t: 0.26 - 0.06 * t - 0.16 * t * t
        back = lambda t: -0.26 + 0.05 * t
        cuts = np.linspace(0, 0.78, 6)
        for a, b in zip(cuts, cuts[1:]):
            tone = white * (1.0 if round(a / 0.156) % 2 else 0.90)
            ring = [wing(front(a), a), wing(front(b), b), wing(back(b) + 0.02, b), wing(back(a) - 0.05, a)]
            for side in (1, -1):
                k.dark.brush = tone * (1.0 if side > 0 else 0.86)
                k.dark.face([q + f.y * 0.010 * side for q in ring], f.y * side, [(0, 0)] * 4)
        k.pole(wing(front(0) - 0.01, 0.0), wing(front(0.78), 0.78), 0.026 * big, white * 0.95, k.dark, 5, 0.8)
        for i in range(5):
            x0, x1 = front(0.78) - 0.088 * i, front(0.78) - 0.088 * (i + 1) + 0.012
            end, drop = 1.10 - 0.055 * i, -0.07 * i - 0.02
            for a, b, tone in ((0.0, 0.52, white * 0.95), (0.52, 1.0, grey * 0.75)):
                t0, t1 = 0.78 + (end - 0.78) * a, 0.78 + (end - 0.78) * b
                ring = [wing(x0 + drop * a, t0), wing(x0 + drop * b - 0.016 * b, t1), wing(x1 + drop * b + 0.016 * b, t1), wing(x1 + drop * a, t0)]
                for side in (1, -1):
                    k.dark.brush = tone * (1.0 if side > 0 else 0.86)
                    k.dark.face([q + f.y * 0.010 * side for q in ring], f.y * side, [(0, 0)] * 4)
    # Two ropes, from a peg in her back and one before her tail.
    for x, v, t in ((0.16, 0.17, 0.80), (-0.34, 0.11, 0.62)):
        k.rope([at(x, v, 0), line(t)], 0.012, base=HEMP, n=3)

    def simple(m):
        ring = lambda *q: [at(x, v, z) for x, v, z in q]
        for side in (1, -1):
            for z in (-1, 1):
                m.dark.brush = plain(WHITE * 0.80)
                q = ring((0.24, 0.12, z * 0.1), (0.05, 0.36, z * 1.1), (-0.30, 0.34, z * 1.05), (-0.28, 0.12, z * 0.1))
                m.dark.quad(*(e + f.y * 0.02 * side for e in q), normal=f.y * side)
            m.dark.brush = plain(WHITE * 0.85)
            q = ring((-0.60, 0.0, 0), (0.45, -0.08, 0), (0.45, 0.20, 0), (-0.60, 0.20, 0))
            m.dark.quad(*(e + f.z * 0.03 * side for e in q), normal=f.z * side)
            q = ring((0.45, 0.05, 0), (1.15, 0.12, 0), (1.10, 0.25, 0), (0.45, 0.19, 0))
            m.dark.quad(*(e + f.z * 0.03 * side for e in q), normal=f.z * side)

    h.own_far.append(simple)
    return True


def net(k, h, clear, r, where):
    """A child of seven has to carry a small bundle without dropping it. Under the window somebody has hung out a net of the fishermen, as broad as a room, and what he has
    dropped so far lies in it: three bundles, a shoe, a cap and a ball."""
    s = h.side
    n = max(h.parts[0].feet)
    u, foot, d = pole_of(h, where, 0.16, n)
    wide, long, deep = min(3.3, h.wide - 1.4), 1.62, 0.66
    if foot - deep - 0.35 < clear:
        return False
    for way in (-1, 1):
        x = u + way * wide / 2
        k.pole(s.at(x, foot, d - 0.1), s.at(x, foot + 0.34, d + long + 0.16), 0.040, OLD * 0.5, n=5)
        k.pole(s.at(x, foot + 1.25, d + 0.03), s.at(x, foot + 0.24, d + long * 0.72), 0.012, HEMP, k.rope_batch, 3, 1.0, ends=False)
    k.pole(s.at(u - wide / 2 - 0.1, foot + 0.32, d + long + 0.03), s.at(u + wide / 2 + 0.1, foot + 0.32, d + long + 0.03), 0.028, OLD * 0.55, n=5)
    cols, rows = 12, 6
    sag = lambda a, b: deep * (sin(pi * a) * sin(pi * b)) ** 0.75
    at = lambda a, b: s.at(u + wide * (a - 0.5), foot + 0.02 + 0.30 * b - sag(a, b), d + 0.05 + (long - 0.02) * b)
    tone = plain(vec(0.205, 0.160, 0.095))
    for i in range(cols + 1):
        for j in range(rows):
            if 0 < i < cols:
                k.pole(at(i / cols, j / rows), at(i / cols, (j + 1) / rows), 0.0085, tone, k.dark, 3, 1.0, ends=False)
    for j in range(rows + 1):
        for i in range(0, cols):
            k.pole(at(i / cols, j / rows), at((i + 1) / cols, j / rows), 0.0085 if 0 < j < rows else 0.014, tone, k.dark, 3, 1.0, ends=False)
    lies = lambda a, b, up: _at(s, at(a, b) + UP * up)
    # The bundles are cloths with their corners tied over what is in them.
    for a, b, size, tone in ((0.47, 0.50, 0.25, MADDER * 1.15), (0.30, 0.42, 0.19, WOAD * 1.15), (0.66, 0.62, 0.17, UNDYED)):
        g = lies(a, b, 0.0).on(turn=r.uniform(0, 90), roll=r.uniform(-16, 16))
        dye(k, tone)
        loft(k, g, [(size * 0.55, size * 0.55, 0.0, 0, 0), (size, size, size * 0.45, 0, 0), (size * 0.92, size * 0.92, size * 0.95, 0, 0), (size * 0.32, size * 0.32, size * 1.45, 0, 0), (size * 0.16, size * 0.16, size * 1.60, 0, 0)], 9)
        k.dark.face([g.at(size * 0.55 * cos(2 * pi * i / 9), 0, size * 0.55 * sin(2 * pi * i / 9)) for i in range(9)], -UP, [(0, 0)] * 9)
        for t in (0.3, 1.9, 3.4, 5.0):
            k.dark.brush = plain(tone * 0.9)
            ring = [g.at(0, size * 1.55, 0), g.at(size * 0.75 * cos(t), size * 1.95, size * 0.75 * sin(t)), g.at(size * 0.60 * cos(t + 0.5), size * 1.70, size * 0.60 * sin(t + 0.5))]
            for side in (1, -1):
                k.dark.face([q + UP * 0.004 * side for q in ring], UP * side, [(0, 0)] * 3)
    g = lies(0.20, 0.64, 0.05)
    dye(k, WELD * 1.15)
    k.lathe(k.dark, g, [(0.0, 0.0), (0.085, 0.035), (0.115, 0.115), (0.085, 0.195), (0.0, 0.23)], 9)
    g = lies(0.80, 0.40, 0.02).on(turn=40, roll=25)
    dye(k, vec(0.085, 0.100, 0.055))
    loft(k, g, [(0.16, 0.17, 0.0, 0, 0), (0.155, 0.165, 0.08, 0, 0), (0.10, 0.11, 0.18, 0.02, 0), (0.02, 0.02, 0.24, 0.07, 0)], 8)
    import trades

    trades.shoe(k, lies(0.57, 0.22, 0.02).on(turn=70, roll=-30), 0.10, vec(0.150, 0.078, 0.040))

    def simple(m):
        for way in (-1, 1):
            m.plain(m.dark, s.frame(u + way * wide / 2, foot + 0.1, 0), (-0.035, 0.035), (0.0, 0.07), (d, d + long + 0.1), plain(vec(0.090, 0.070, 0.050)), spread=0, skip="b")
        for a, b, size, tone in ((0.47, 0.50, 0.25, MADDER), (0.30, 0.42, 0.19, WOAD)):
            g = lies(a, b, 0.0)
            m.plain(m.dark, g, (-size, size), (0, size * 1.4), (-size, size), plain(tone * 0.85), spread=0)
        # What one sees of the net itself is a shade over the street.
        ring = [at(0.0, 0.0), at(1.0, 0.0), at(0.8, 0.5) - UP * 0.05, at(0.2, 0.5) - UP * 0.05]
        for side in (1, -1):
            m.dark.brush = plain(vec(0.110, 0.085, 0.055))
            for q in ([at(0.06, 0.06), at(0.94, 0.06), at(0.80, 0.50), at(0.20, 0.50)],):
                m.dark.quad(*(e + UP * 0.01 * side for e in q), normal=UP * side)

    h.own_far.append(simple)
    return True


def _at(s, place):
    f = s.frame(0, 0, 0)
    f.o = np.asarray(place, float)
    return f


# The road along the wall, from the stable child to the market baskets.


def hayloft(k, wood, h, p, y, n, out, r):
    """Half the uppermost storey is full of hay, behind a rack like that of a manger. A child of the stables lives here, and in the middle of the hay is a hole that is
    just as large as that child, with a lamp before it that has no oil."""
    if n != h.levels - 1 or p is not max(h.parts, key=lambda q: q.wide):
        return None
    foot, head = y
    face, _ = framed(wood, h, p, y, n, out, [], r)
    s = h.side
    a, b, low, high = p.a + 0.16, p.b - 0.16, foot + 0.34, head - 0.20
    # The plain material holds no red over 0.32: with more of it hay turns green.
    gold, pale = vec(0.308, 0.176, 0.058), vec(0.320, 0.208, 0.090)
    seed = r.uniform(0, 6, 6)
    wave = lambda u, v: 0.5 + 0.28 * sin(2.3 * u + seed[0]) * sin(3.1 * v + seed[1]) + 0.22 * sin(5.7 * u + seed[2] + 2.0 * v)
    hole = (p.a + p.wide * 0.60, (low + high) / 2 - 0.06, 0.50, 0.42)
    cols, rows = max(8, round((b - a) / 0.34)), 7
    spot = lambda i, j: (a + (b - a) * i / cols, low + (high - low) * j / rows)
    # It leans out below and lies back above, and where it goes out most it is lightest.
    deep = lambda u, v: 0.12 + 0.13 * wave(u, v) * (1 - 0.55 * (v - low) / (high - low))
    k.dark.brush = plain(SOOT * 0.8)
    k.dark.quad(*(face.at(u, v, 0.105) for u, v in box(a, b, low, high)), normal=s.out)
    for i in range(cols):
        for j in range(rows):
            ring = [spot(i, j), spot(i + 1, j), spot(i + 1, j + 1), spot(i, j + 1)]
            c = sum(vec(*q) for q in ring) / 4
            if ((c[0] - hole[0]) / (hole[2] + 0.10)) ** 2 + ((c[1] - hole[1]) / (hole[3] + 0.10)) ** 2 < 1:
                continue
            dye(k, gold)
            q = [face.at(*e, deep(*e)) for e in ring]
            way = np.cross(q[1] - q[0], q[3] - q[0])
            k.dark.face(q, way if way @ s.out > 0 else -way, [(0, 0)] * 4, tones=[0.42 + 0.70 * wave(*e) for e in ring], probes=[e + s.out * 0.3 for e in q])
    # The hole has a rim, as a nest has.
    rim = [face.at(hole[0] + (hole[2] + 0.07) * cos(t), hole[1] + (hole[3] + 0.07) * sin(t), 0.20) for t in np.linspace(0, 2 * pi, 15)]
    for i, (c, e) in enumerate(zip(rim, rim[1:])):
        k.pole(c, e, 0.135, plain(gold * (0.92, 0.66, 1.03)[i % 3]), k.dark, 6, 1.0, ends=False)
    # Straws, each way, and a beard of them over the beam below.
    for i in range(420):
        u, v = r.uniform(a + 0.1, b - 0.1), low + (high - low) * (r.random() ** 1.4) * 0.97
        if ((u - hole[0]) / hole[2]) ** 2 + ((v - hole[1]) / hole[3]) ** 2 < 1:
            continue
        beard = i < 90
        v = low + r.uniform(0.0, 0.25) if beard else v
        root = face.at(u, v, deep(u, v) + 0.035)
        turn = r.uniform(-0.5, 0.5) if beard else r.uniform(-1.9, 1.9)
        long = r.uniform(0.30, 0.55) if beard else r.uniform(0.22, 0.48)
        end = root + s.along * long * sin(turn) - UP * long * cos(turn) + s.out * (r.uniform(0.10, 0.24) if beard else r.uniform(0.01, 0.07))
        side = unit(np.cross(end - root, s.out)) * r.uniform(0.010, 0.024)
        dye(k, gold * r.uniform(0.34, 0.66) if i % 5 < 2 else pale * r.uniform(0.80, 1.0))
        k.dark.face([root - side, root + side, end], s.out, [(0, 0)] * 3, probes=[root + s.out * 0.3] * 3)
    tone = p.oak * 1.35
    count = max(6, round((b - a) / 0.42))
    for i in range(count + 1):
        u = a + (b - a) * i / count
        if abs(u - hole[0]) < hole[2] + 0.06:
            continue
        x = face.frame(u, 0, 0)
        k.plain(k.dark, x, (-0.030, 0.030), (low - 0.04, high + 0.02), (0.36, 0.41), plain(vec(0.215, 0.150, 0.095) * r.uniform(0.8, 1.15)), spread=0, skip="bdu")
    for v in (low - 0.03, high - 0.02):
        k.plain(k.oak, face.frame(0, v, 0), (a - 0.05, b + 0.05), (-0.055, 0.055), (0.10, 0.43), tone, skip="b", grain=0)
    # The lamp hangs on a nail in the rack.
    g = face.frame(hole[0] + 0.30, hole[1] + 0.02, 0.50)
    k.lantern(g, 0.10)
    k.pole(g.at(0, 0.16, 0), face.at(hole[0] + 0.30, high - 0.02, 0.43), 0.008, HEMP, k.rope_batch, 3, 1.0, ends=False)
    third = (b - a) / 3
    for i in range(3):
        shut(h, a + third * (i + 0.5), third, low, high - low, out + 0.24, gold * (0.84, 0.95, 0.78)[i])
    shut(h, hole[0], hole[2] * 1.6, hole[1] - hole[3] * 0.8, hole[3] * 1.6, out + 0.27, SOOT)
    return [(a, b, low, high)]


HEAD = (
    # A horse that looks to the right, in pieces that bend outwards alone: the neck, the head and the ear.
    [(0.0, -0.50), (0.28, -0.32), (0.44, -0.02), (0.48, 0.36), (0.30, 0.42), (0.10, 0.34), (0.0, 0.18)],
    [(0.44, -0.02), (0.62, -0.17), (0.80, -0.34), (0.92, -0.34), (0.98, -0.21), (0.82, 0.08), (0.64, 0.32), (0.48, 0.36)],
    [(0.46, 0.34), (0.60, 0.32), (0.57, 0.56)],
)
RIM = [(0.0, -0.50), (0.28, -0.32), (0.44, -0.02), (0.62, -0.17), (0.80, -0.34), (0.92, -0.34), (0.98, -0.21), (0.82, 0.08), (0.64, 0.32), (0.57, 0.56), (0.46, 0.38), (0.30, 0.42), (0.10, 0.34), (0.0, 0.18)]


def horses(k, h, clear, r):
    """And at either end of the eaves a horse looks out over the street, cut out of a plank as thick as a hand and painted: the white one and the brown one that the child looks
    after. Their bridles are red, like the patch on the cuff."""
    s, big = h.side, 1.28
    for way, tone, mane in ((-1, WHITE * 0.95, vec(0.215, 0.195, 0.160)), (1, CHESTNUT * 1.1, SOOT * 1.3)):
        p = h.parts[0] if way < 0 else h.parts[-1]
        u, y, d = (h.parts[0].a + 0.10 if way < 0 else h.parts[-1].b - 0.10), h.eave - 0.98, p.top + 0.02
        at = lambda x, v, off, u=u, y=y, d=d: s.at(u + off, y + v * big, d + x * big)
        for side in (-1, 1):
            put = lambda ring, hue, off: (dye(k, hue), k.dark.face([at(x, v, side * off) for x, v in ring], s.along * side, [(0, 0)] * len(ring), probes=[at(x, v, side * (off + 0.25)) for x, v in ring]))
            for ring in HEAD:
                put(ring, tone, 0.065)
            for i in range(5):
                # The mane, in five locks down the neck.
                x, v = 0.34 - 0.075 * i, 0.38 - 0.13 * i
                put([(x - 0.02, v + 0.06), (x + 0.10, v + 0.02), (x - 0.02, v - 0.22)], mane, 0.072)
            put([(0.56, -0.10), (0.63, -0.16), (0.80, 0.11), (0.74, 0.19)], MADDER * 1.15, 0.074)
            put([(0.50, 0.14), (0.52, 0.20), (0.75, 0.14), (0.72, 0.08)], MADDER * 1.15, 0.074)
            put(disc(0.66, 0.145, 0.032, n=6), SOOT, 0.079)
            put(disc(0.90, -0.245, 0.022, n=5), SOOT, 0.074)
        ring = RIM + RIM[:1]
        for (x0, v0), (x1, v1) in zip(ring, ring[1:]):
            if x0 == x1 == 0.0:
                continue
            dye(k, tone * 0.62)
            a, b = (x1 - x0), (v1 - v0)
            out = s.out * b - UP * a
            k.dark.face([at(x0, v0, -0.065), at(x0, v0, 0.065), at(x1, v1, 0.065), at(x1, v1, -0.065)], out, [(0, 0)] * 4, probes=[q + unit(out) * 0.1 for q in (at(x0, v0, 0), at(x0, v0, 0), at(x1, v1, 0), at(x1, v1, 0))])

        def simple(m, at=at, tone=tone):
            for side in (-1, 1):
                for ring in ([(0.0, -0.45), (0.42, -0.05), (0.48, 0.36), (0.0, 0.25)], [(0.42, -0.05), (0.88, -0.34), (0.96, -0.20), (0.50, 0.40)]):
                    m.dark.brush = plain(tone * 0.85)
                    m.dark.quad(*(at(x, v, side * 0.065) for x, v in ring), normal=s.along * side)

        h.own_far.append(simple)
    return True


def ledger(k, h, clear, r):
    """The sergeant who writes down what people say at the Tallage, in their words and not in his, keeps the book there. But the shutters of his own gable are two
    leaves of one, as high as a child: when they stand open the house reads aloud, line under line, with a red letter first and the price of it in the margin.
    The last line on the right is not finished."""
    s = h.side
    p, peak, slope = gable_of(h)
    if p is None:
        return False
    wide, high, low = 1.16, 1.62, h.eave + 0.34
    near = p.front + 0.06
    gap = 0.50
    for way in (-1, 1):
        turn = radians(26)
        along, out = s.along * way * cos(turn) + s.out * sin(turn), s.out * cos(turn) - s.along * way * sin(turn)
        at = lambda x, v, off=0.0, way=way, along=along, out=out: s.at(p.mid + way * gap, low + v, near) + along * x + out * off
        put = lambda ring, tone, off, face=1: (dye(k, tone), k.dark.face([at(x, v, off) for x, v in ring], out * face, [(0, 0)] * len(ring), probes=[at(x, v, off + 0.30 * face) for x, v in ring]))
        # The boards of the cover, in red leather, and the page on them.
        put(box(0.0, wide + 0.06, -0.06, high + 0.06), MADDER * 0.75, -0.045, -1)
        for a, b in (((0.0, -0.06), (wide + 0.06, -0.06)), ((wide + 0.06, -0.06), (wide + 0.06, high + 0.06)), ((wide + 0.06, high + 0.06), (0.0, high + 0.06))):
            look = along * (b[1] - a[1]) - UP * (b[0] - a[0])
            dye(k, MADDER * 0.9)
            k.dark.face([at(*a, -0.045), at(*b, -0.045), at(*b, 0.0), at(*a, 0.0)], look, [(0, 0)] * 4)
        put(box(0.0, wide + 0.06, -0.06, high + 0.06), MADDER * 0.9, 0.0)
        put(box(0.01, wide, 0.0, high), vec(0.430, 0.395, 0.300), 0.008)
        # The page bends down into the back of the book.
        put(box(0.01, 0.10, 0.0, high), vec(0.255, 0.230, 0.170), 0.012)
        # From the left to the right as one reads it: on the left leaf the margin is at the outer edge.
        reads = s.along @ np.cross(UP, s.out) > 0
        left = (way < 0) == reads
        pos = (lambda t: wide - 0.06 - t * (wide - 0.20)) if left else (lambda t: 0.14 + t * (wide - 0.20))
        for t in (0.13, 0.80):
            x = pos(t)
            put(box(x - 0.006, x + 0.006, 0.05, high - 0.05), MADDER * 1.2, 0.013)
        rows = 10
        for j in range(rows):
            v = high - 0.16 - (high - 0.26) * j / (rows - 1)
            if j == 0:
                a, b = sorted((pos(0.15), pos(0.27)))
                put(box(a, b, v - 0.11, v + 0.085), MADDER * 1.3, 0.014)
            t = 0.16 if j > 1 else 0.31
            stop = 0.42 if not left and j == rows - 1 else r.uniform(0.66, 0.76)
            while t < stop:
                long = min(r.uniform(0.06, 0.17), stop - t)
                if long > 0.025:
                    a, b = sorted((pos(t), pos(t + long)))
                    put(box(a, b, v - 0.024, v + 0.026), SOOT * 1.6, 0.013)
                t += long + 0.035
            if not (not left and j == rows - 1):
                for i in range(int(r.integers(1, 5))):
                    a, b = sorted((pos(0.84 + 0.040 * i), pos(0.858 + 0.040 * i)))
                    put(box(a, b, v - 0.032, v + 0.036), WOAD * 0.9, 0.013)
        # Two hinges of iron.
        for v in (0.24, high - 0.24):
            put(box(-0.16, 0.10, v - 0.035, v + 0.035), IRON, 0.018)

        def simple(m, at=at, out=out):
            for face, tone, off in ((1, vec(0.300, 0.272, 0.205), 0.0), (-1, MADDER * 0.7, -0.05)):
                m.dark.brush = plain(tone)
                q = [at(x, v, off) for x, v in box(0.0, wide, 0.0, high)]
                m.dark.quad(*q, normal=out * face, probes=far.probes(q, out * face))

        h.own_far.append(simple)
    return True


def wicker(k, g, wide, high, tone, r, n=18):
    """A market basket: a foot, eight rows of osier, a rim and a handle over it."""
    rings = [(wide * (0.72 + 0.28 * (i / 8) ** 0.55), high * 0.90 * i / 8) for i in range(9)]
    for i, (a, b) in enumerate(zip(rings, rings[1:])):
        for e in range(n):
            t0, t1 = 2 * pi * e / n, 2 * pi * (e + 1) / n
            # Over one and under the next.
            dye(k, tone * (1.12 if (i + e) % 2 else 0.80) * (0.72 if i == 5 else 1.0) * r.uniform(0.92, 1.08))
            ring = [g.at(a[0] * cos(t0), a[1], a[0] * sin(t0)), g.at(a[0] * cos(t1), a[1], a[0] * sin(t1)), g.at(b[0] * cos(t1), b[1], b[0] * sin(t1)), g.at(b[0] * cos(t0), b[1], b[0] * sin(t0))]
            k.dark.face(ring, g.way(cos((t0 + t1) / 2), -0.1, sin((t0 + t1) / 2)), [(0, 0)] * 4)
    dye(k, tone * 0.5)
    k.dark.face([g.at(wide * 0.74 * cos(2 * pi * e / n), 0.0, wide * 0.74 * sin(2 * pi * e / n)) for e in range(n)], -g.y, [(0, 0)] * n)
    hoop = [g.at(wide * 1.02 * cos(2 * pi * e / n), high * 0.95, wide * 1.02 * sin(2 * pi * e / n)) for e in range(n + 1)]
    for a, b in zip(hoop, hoop[1:]):
        k.pole(a, b, 0.032, plain(tone * 1.1), k.dark, 5, 1.0, ends=False)
    bow = [g.at(wide * cos(t), high * 0.92 + wide * 1.05 * sin(t), 0) for t in np.linspace(0, pi, 9)]
    for a, b in zip(bow, bow[1:]):
        k.pole(a, b, 0.026, plain(tone * 1.05), k.dark, 5, 1.0, ends=False)
    return high * 0.92 + wide * 1.05


def baskets(k, h, clear, r):
    """Two men of this street are looking for their market baskets, and neither knows who moved them. They hang here, in the hoist of a store between their two houses, and anybody can see
    them but the two, who look for them on the ground."""
    s = h.side
    p, peak, slope = gable_of(h)
    if p is None:
        return False
    u, d = p.mid, p.front
    root, tip = s.at(u, h.eave + 0.72, d - 0.4), s.at(u, h.eave + 1.42, d + 2.02)
    k.beam(root, tip, 0.20, 0.25, OLD * 0.34, chip=0.02, cut=1.5)
    for v, t in ((1.35, 0.72), (0.66, 0.36)):
        k.beam(s.at(u, h.eave + 0.72 - v, (d if h.eave + 0.72 - v > h.eave else p.top) + 0.03), root + (tip - root) * (0.18 + 0.82 * t) - UP * 0.1, 0.13, 0.15, OLD * 0.32, chip=0.012)
    end = root + (tip - root) * 0.93
    rope = lambda a, b, thick=0.022: k.rope([a, b], thick, base=HEMP * 0.9, n=4)
    low = max(h.under["street"] + h.street.load + 0.25, h.eave - 3.15)
    first = _at(s, vec(end[0], s.o[1] + low, end[2])).on(turn=28, roll=-9)
    second = _at(s, vec(end[0], s.o[1] + low + 1.50, end[2])).on(turn=-20, roll=12)
    top1, top2 = wicker(k, first, 0.52, 0.52, WICKER * 1.15, r), wicker(k, second, 0.42, 0.44, vec(0.300, 0.225, 0.115), r)
    # One has a cloth in it with red squares, and the other a loaf that was for yesterday.
    dye(k, UNDYED * 1.1)
    loft(k, first, [(0.50, 0.50, 0.46, 0, 0), (0.40, 0.42, 0.60, 0.03, 0), (0.16, 0.18, 0.66, 0.05, 0), (0.01, 0.01, 0.66, 0.05, 0)], 10)
    for t in range(0, 10, 2):
        a, b = 2 * pi * t / 10, 2 * pi * (t + 1) / 10
        dye(k, MADDER * 1.2)
        ring = [(0.505 * sin(a), 0.465, 0.505 * cos(a)), (0.505 * sin(b), 0.465, 0.505 * cos(b)), (0.415 * sin(b) + 0.03, 0.605, 0.435 * cos(b)), (0.415 * sin(a) + 0.03, 0.605, 0.435 * cos(a))]
        k.dark.face([first.at(*q) for q in ring], first.way(sin((a + b) / 2), 1.2, cos((a + b) / 2)), [(0, 0)] * 4)
    ring = [first.at(0.50 * cos(t), 0.47, 0.50 * sin(t)) for t in (0.5, 1.1)] + [first.at(0.60 * cos(0.95), 0.05, 0.60 * sin(0.95)), first.at(0.60 * cos(0.6), 0.10, 0.60 * sin(0.6))]
    for side in (1, -1):
        look = first.way(cos(0.8), 0, sin(0.8)) * side
        dye(k, MADDER * 1.1)
        k.dark.face([q + look * 0.004 for q in ring], look, [(0, 0)] * 4)
    dye(k, vec(0.245, 0.145, 0.060))
    loft(k, second.on(0.02, 0.0, 0.0), [(0.36, 0.28, 0.36, 0, 0), (0.33, 0.26, 0.50, 0, 0), (0.18, 0.14, 0.58, 0, 0), (0.01, 0.01, 0.585, 0, 0)], 9)
    dye(k, SOOT)
    k.dark.face([second.at(0.37 * cos(2 * pi * e / 10), 0.37, 0.37 * sin(2 * pi * e / 10)) for e in range(10)], UP, [(0, 0)] * 10)
    rope(first.at(0, top1, 0), second.at(0, 0.0, 0))
    rope(second.at(0, top2, 0), end - UP * 0.10)
    k.pulley(s.frame(u, float((end - s.o)[1]) - 0.16, float((end - s.o) @ s.out)), 0.15, OLD * 0.4)

    def simple(m):
        for g, wide, high, tone in ((first, 0.52, 0.55, WICKER), (second, 0.42, 0.46, vec(0.235, 0.170, 0.085))):
            m.plain(m.dark, g, (-wide * 0.85, wide * 0.85), (0, high), (-wide * 0.85, wide * 0.85), plain(tone * 0.85), spread=0)
            for x in (-1, 1):
                m.plain(m.dark, g, (x * wide * 0.8 - 0.04, x * wide * 0.8 + 0.04), (high, high + wide * 0.6), (-0.04, 0.04), plain(tone * 0.9), spread=0, skip="du")
        m.plain(m.dark, first, (-0.40, 0.40), (0.52, 0.62), (-0.40, 0.40), plain(UNDYED * 0.8), spread=0, skip="d")
        m.beam(root, tip, 0.20, 0.25, OLD * 0.30, chip=0, ends=False)

    h.own_far.append(simple)
    return True


# The lower end of the road, down to the wall.


def button(k, h, clear, r):
    """The usher of the court has a button of brass where the clasp was, at the neck. So has the house: two collars of white linen go down along the eaves of the gable, and meet
    under a button that is as large as the lid of a barrel, sewn on with red thread."""
    s = h.side
    p, peak, slope = gable_of(h)
    if p is None:
        return False
    d, rad = p.front + 0.14, 0.60
    y = peak - 1.55 - 0.10
    for way in (-1, 1):
        # A flap of the collar: along the roof, out to a point and back to the button.
        edge = lambda t, off: (p.mid + way * t, peak - slope * t - off)
        flap = [edge(0.0, 0.34), edge(1.52, 0.30), (p.mid + way * 1.66, peak - slope * 1.52 - 1.02), (p.mid + way * 0.30, y + 0.12)]
        patch(k, s, [(a, b - 0.035) for a, b in flap], d - 0.030, vec(0.120, 0.105, 0.085))
        patch(k, s, flap, d - 0.015, WHITE * 1.02)
        # A seam along its edge.
        for a, b in zip(flap[1:3], flap[2:4]):
            a, b, mid = vec(*a), vec(*b), sum(vec(*q) for q in flap) / 4
            a, b = a + (mid - a) * 0.10, b + (mid - b) * 0.10
            across = unit(vec(-(b - a)[1], (b - a)[0])) * 0.012
            patch(k, s, [tuple(a - across), tuple(a + across), tuple(b + across), tuple(b - across)], d - 0.008, MADDER * 0.9)
    f = s.frame(p.mid, y, d - 0.02).on(pitch=90)
    n = 20
    for a, b, tone in (((rad, 0.0), (rad * 1.01, 0.05), 0.55), ((rad * 1.01, 0.05), (rad * 0.90, 0.115), 1.15), ((rad * 0.90, 0.115), (rad * 0.80, 0.060), 0.62), ((rad * 0.80, 0.060), (0.0, 0.085), 0.95)):
        dye(k, BRASS * tone)
        k.lathe(k.dark, f, [a, b], n)
    g = lambda x, v, off: s.at(p.mid + x, y + v, d + off)
    for x in (-0.15, 0.15):
        for v in (-0.15, 0.15):
            patch(k, s, disc(p.mid + x, y + v, 0.062, n=8), d + 0.068, SOOT)
    for way in (-1, 1):
        for off in (-0.022, 0.022):
            k.pole(g(-0.15, -0.15 * way + off, 0.075), g(0.15, 0.15 * way + off, 0.075), 0.015, plain(MADDER * 1.3), k.dark, 4, 1.0)

    def simple(m):
        for way in (-1, 1):
            q = [s.at(a, b, d) for a, b in ((p.mid, peak - 0.38), (p.mid + way * 1.52, peak - slope * 1.52 - 0.30), (p.mid + way * 1.66, peak - slope * 1.52 - 1.02), (p.mid + way * 0.30, y + 0.12))]
            m.dark.brush = plain(WHITE * 0.85)
            m.dark.quad(*q, normal=s.out, probes=[e + s.out * 0.2 for e in q])
        m.dark.brush = plain(BRASS * 0.85)
        q = [s.at(a, b, d + 0.08) for a, b in disc(p.mid, y, rad, n=8)]
        m.dark.face(q, s.out, [(0, 0)] * 8, probes=[e + s.out * 0.2 for e in q])

    h.own_far.append(simple)
    return True


def kite(k, h, clear, r, where=0.14):
    """An old man of the militia has two children of seven and nine, and their kite has come down on the roof. It is as large as they are, red and yellow, and its tail lies over the
    gable and down before the wall, just so high that neither of them gets hold of it."""
    s = h.side
    p, peak, slope = gable_of(h)
    if p is None:
        return False
    d, wide, tall = p.front + 0.52, 0.86, 1.22
    c = (p.mid + where * h.wide, h.eave + 1.42)
    g = s.frame(*c, d).on(roll=-31, pitch=-9)
    at = lambda x, v, off=0.0: g.at(x, v, off)
    top, foot, left, right, mid = (0, tall * 0.72), (0, -tall), (-wide, 0.06), (wide, 0.06), (0, 0.06)
    for ring, tone in (((mid, right, top), MADDER * 1.3), ((mid, top, left), WELD * 1.25), ((mid, left, foot), MADDER * 1.3), ((mid, foot, right), WELD * 1.25)):
        for side in (1, -1):
            dye(k, tone * (1.0 if side > 0 else 0.7))
            q = [at(x, v, 0.006 * side) for x, v in ring]
            k.dark.face(q, g.z * side, [(0, 0)] * 3, probes=[e + g.z * 0.2 * side for e in q])
    for a, b in ((top, foot), (left, right)):
        k.pole(at(*a, 0.014), at(*b, 0.014), 0.013, plain(OLD * 0.09), k.dark, 4, 1.0)
    # Its tail, with a knot of cloth for every hand of string.
    low = max(clear + 0.12, 2.75)
    path = [at(*foot)]
    ground = [(c[0] - 0.52, h.eave + 0.06, p.front + 0.46), (c[0] - 0.95, h.eave - 0.10, p.front + 0.30), (c[0] - 1.25, h.eave - 0.42, p.front + 0.22), (c[0] - 1.18, max(low, h.eave - 0.80), p.front + 0.20)]
    path += [s.at(*q) for q in ground]
    for a, b in zip(path, path[1:]):
        k.pole(a, b, 0.009, HEMP * 0.9, k.rope_batch, 3, 1.0, ends=False)
    spots = []
    for a, b in zip(path, path[1:]):
        m = max(1, round(np.linalg.norm(b - a) / 0.26))
        spots += [(a + (b - a) * (i + 0.7) / m, unit(b - a)) for i in range(m)]
    for i, (q, way) in enumerate(spots):
        across = unit(np.cross(way, s.out))
        for e in (-1, 1):
            size = 0.155 * r.uniform(0.9, 1.1)
            ring = [q, q + across * e * size + way * 0.07 + s.out * 0.03, q + across * e * size - way * 0.07 - s.out * 0.01]
            for side in (1, -1):
                dye(k, (WOAD * 1.3, WHITE, MADDER * 1.2)[i % 3] * (1.0 if side > 0 else 0.75))
                k.dark.face([x + s.out * 0.004 * side for x in ring], s.out * side, [(0, 0)] * 3, probes=[x + s.out * 0.2 * side for x in ring])

    def simple(m):
        for ring, tone in ([(top, right, mid, left), (MADDER + WELD) * 0.60], [(left, mid, right, foot), (MADDER + WELD) * 0.60]):
            for side in (1, -1):
                m.dark.brush = plain(tone)
                q = [at(x, v, 0.02 * side) for x, v in ring]
                m.dark.quad(*q, normal=g.z * side, probes=[e + g.z * 0.25 * side for e in q])
        a, b = path[1], path[-1]
        across = s.along * 0.07
        m.dark.brush = plain(vec(0.235, 0.190, 0.180))
        m.dark.quad(a - across, b - across, b + across, a + across, normal=s.out)

    h.own_far.append(simple)
    return True


def alarm(k, h, clear, r, where):
    """The oldest of the guards of the wall lives at its foot. Out of his window goes a beam with a board of beech in two chains, as long as a boat, red at both its ends and worn white in
    the middle, where it is struck. Two mallets hang by it, one for each hand."""
    s = h.side
    u, y, d = pole_of(h, where, 2.18)
    u = quiet(h, where, 0.18, (y - 0.3, y + 0.3)) or u
    line = pole(k, h, u, y, d, 2.52, 0.10, 0.060)
    low = y - 0.92
    long, near = 2.24, d + 0.20
    if low - 0.24 < max(clear, h.under["street"] + h.street.load):
        return False
    half = lambda t: 0.235 if 0.14 < t < 0.86 else 0.235 * (0.55 + 0.45 * min(t, 1 - t) / 0.14)
    cuts = (0.0, 0.05, 0.14, 0.24, 0.40, 0.60, 0.76, 0.86, 0.95, 1.0)
    beech = vec(0.300, 0.205, 0.115)
    for a, b in zip(cuts, cuts[1:]):
        m = (a + b) / 2
        tone = MADDER * 1.25 if m < 0.14 or m > 0.86 else WHITE * 0.92 if 0.40 < m < 0.60 else beech
        x0, x1 = near + long * a, near + long * b
        for side in (-1, 1):
            dye(k, tone)
            q = [s.at(u + 0.055 * side, low + v, x) for x, v in ((x0, -half(a)), (x1, -half(b)), (x1, half(b)), (x0, half(a)))]
            k.dark.face(q, s.along * side, [(0, 0)] * 4)
        for up in (-1, 1):
            dye(k, tone * (1.0 if up > 0 else 0.6))
            q = [s.at(u + e, low + up * v, x) for e, x, v in ((-0.055, x0, half(a)), (0.055, x0, half(a)), (0.055, x1, half(b)), (-0.055, x1, half(b)))]
            k.dark.face(q, UP * up, [(0, 0)] * 4)
    for x, t, way in ((near, 0.0, -1), (near + long, 1.0, 1)):
        dye(k, MADDER * 0.9)
        k.dark.quad(*(s.at(u + e, low + v, x) for e, v in box(-0.055, 0.055, -half(t), half(t))), normal=s.out * way)
    for t in (0.20, 0.80):
        x = near + long * t
        # A hole with a ring of iron, and the chain.
        for side in (-1, 1):
            dye(k, IRON * 1.2)
            k.dark.face([s.at(u + 0.060 * side, low + 0.13 + 0.050 * sin(a), x + 0.050 * cos(a)) for a in np.linspace(0, 2 * pi, 9)[:-1]], s.along * side, [(0, 0)] * 8)
        top = y + 0.10 * (x - d) / 2.52 - 0.04
        links = 6
        for i in range(links):
            a, b = low + 0.13 + (top - low - 0.13) * i / links, low + 0.13 + (top - low - 0.13) * (i + 1.25) / links
            across = s.along if i % 2 else s.out
            for e in (-0.022, 0.022):
                k.pole(s.at(u, a, x) + across * e, s.at(u, min(b, top), x) + across * e, 0.011, plain(IRON * 1.1), k.dark, 3, 1.0, ends=False)
    for t, turn in ((0.43, 7), (0.57, -5)):
        # The mallets hang before the worn place, by their handles.
        x = near + long * t
        g = s.frame(u + 0.20, low - 0.08, x).on(roll=turn)
        k.pole(g.at(0, 0.0, 0), g.at(0, 0.64, 0), 0.020, OLD * 0.75, n=5, thin=1.0)
        k.pole(g.at(0, -0.02, -0.13), g.at(0, -0.02, 0.13), 0.070, OLD * 0.42, n=8, thin=1.0)
        k.pole(g.at(0, 0.64, 0), line((x - d + 0.12) / 2.64), 0.008, HEMP, k.rope_batch, 3, 1.0, ends=False)
    h.flown = getattr(h, "flown", []) + [(u, low - 0.20, low + 0.20, near + long * a, near + long * b, tone) for a, b, tone in ((0.0, 0.14, MADDER * 1.2), (0.14, 0.40, beech), (0.40, 0.60, WHITE * 0.9), (0.60, 0.86, beech), (0.86, 1.0, MADDER * 1.2))]
    return True


# Houses where nobody lives who has anything to hang out. They have their colours.


def lozenges(k, h, clear, r, one, two, ground):
    """A house with its plaster painted between the posts: one lozenge beside the other, in two colours, from corner to corner, in a band
    under the windows of each storey and from the floor to the roof where there is no window."""
    s, tones = h.side, {"madder": MADDER * 1.10, "woad": WOAD * 1.15, "weld": WELD * 1.0, "lime": LIMEWASH * 0.95}
    made = 0

    def fill(p, n, x0, x1, low, high):
        out = p.outs[n] - 0.040
        patch(k, s, box(x0, x1, low, high), out, tones[ground])
        wide, tall = x1 - x0, high - low
        cols, rows = (max(1, round(wide / tall / 1.05)), 1) if wide > tall else (1, max(1, round(tall / wide / 1.15)))
        for i in range(cols):
            for j in range(rows):
                c, y = x0 + wide * (i + 0.5) / cols, low + tall * (j + 0.5) / rows
                for size, tone, off in ((1.0, one, 0.006), (0.56, ground, 0.012), (0.30, two, 0.018)):
                    x, v = wide / cols / 2 * 0.94 * size, tall / rows / 2 * 0.94 * size
                    patch(k, s, [(c, y - v), (c + x, y), (c, y + v), (c - x, y)], out + off, tones[tone])
        shut(h, (x0 + x1) / 2, wide, low, tall, p.outs[n] + 0.02, tones[one] * 0.36 + tones[ground] * 0.56 + tones[two] * 0.08)

    for p in h.parts:
        for n, (studs, braces, mid) in p.timbers.items():
            foot, head = p.feet[n] + 0.30, (p.feet[n + 1] if n + 1 in p.feet else h.eave - 0.2) - 0.20
            lights = [(c, w, f, t) for c, f, w, t, *_ in [*h.panes, *h.lofts] if foot - 0.4 < f < head and p.a < c < p.b]
            posts = sorted(u for u, lo, hi in studs if lo < foot + 0.2)
            for a, b in zip(posts, posts[1:]):
                # Under a window only as high as its sill, and nowhere over a brace.
                top = min([f - 0.13 for c, w, f, _ in lights if a < c + w / 2 and c - w / 2 < b], default=head)
                top = min(top, mid - 0.09) if mid is not None and top > mid > foot + 0.2 else top
                if b - a < 0.36 or top - foot < 0.24 or any(max(a, min(e, g)) < min(b, max(e, g)) - 0.05 and min(f, t) < top for e, f, g, t in braces) or not h.free((a, b), (foot, top), 0.05):
                    continue
                fill(p, n, a + 0.085, b - 0.085, foot, top)
                made += 1
    return made > 1


# And what goes from house to house.


def street_sail(k, first, second, place, city, r, simple=False):
    """Two houses of traders stand across from each other, and share a sail over the street between them: seven lengths of cloth in red, yellow and white, sewn together, with ropes from
    its corners. The sun comes through it and lies on the stones in the same colours."""
    more = 0.0 if city == 1 else second.under["lift"] - first.under["lift"]
    ends = []
    for h, up in ((first, 0.0), (second, more)):
        u = h.along(place)
        p = min(h.parts, key=lambda q: 0 if q.a <= u <= q.b else 1)
        # Under the eaves of a house of two storeys, and under the uppermost of one of three.
        n = max(p.outs)
        foot = h.eave - 0.42 if h.levels == 2 else p.feet[n] + 0.16
        ends.append([(u + e, foot, p.outs[n if h.levels > 2 else n]) for e in (-1.95, 1.95)])
        for v, y, d in ends[-1]:
            if not simple:
                k.pole(h.side.at(v, y + up, d - 0.05), h.side.at(v, y + up + 0.02, d + 0.20), 0.030, plain(IRON), k.dark, 5, 1.0)
    a = [first.side.at(v, y, d + 0.18) for v, y, d in ends[0]]
    b = [second.side.at(v, y + more, d + 0.18) for v, y, d in ends[1]]
    if np.linalg.norm(a[0] - b[0]) > np.linalg.norm(a[0] - b[1]):
        b = b[::-1]
    # The corners of the cloth, a step in from the hooks.
    pull = lambda p, q: p + unit(q - p) * 0.55
    c = [pull(a[0], b[0]), pull(a[1], b[1]), pull(b[1], a[1]), pull(b[0], a[0])]
    for p, q in zip((a[0], a[1], b[1], b[0]), c):
        if not simple:
            k.pole(p, q, 0.014, HEMP, k.rope_batch, 4, 1.0, ends=False)
    cols, rows = (7, 2) if simple else (14, 6)
    phase = r.uniform(0, 6)

    def at(i, j):
        x, t = i / cols, j / rows
        p = (c[0] * (1 - x) + c[1] * x) * (1 - t) + (c[3] * (1 - x) + c[2] * x) * t
        # Its edges bend inwards, and it hangs down in the middle.
        mid = (c[0] + c[1] + c[2] + c[3]) / 4
        bend = 0.13 * 4 * t * (1 - t) * abs(2 * x - 1) ** 2 + 0.10 * 4 * x * (1 - x) * abs(2 * t - 1) ** 2
        p = p + (mid - p) * vec(1, 0, 1) * bend
        return p - UP * (0.30 * 4 * t * (1 - t) * (0.55 + 0.45 * 4 * x * (1 - x)) + 0.018 * sin(4.4 * x * 7 + phase) * (0 if simple else 1))

    dyes = (MADDER * 1.25, WELD * 1.2, UNDYED * 1.1, MADDER * 1.25, UNDYED * 1.1, WELD * 1.2, MADDER * 1.25)
    for i in range(cols):
        tone = dyes[i * 7 // cols]
        for j in range(rows):
            q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]
            way = np.cross(q[1] - q[0], q[3] - q[0])
            way = way if way[1] > 0 else -way
            for side in (1, -1):
                if simple:
                    k.dark.brush = plain(tone * (0.95 if side > 0 else 0.55))
                    k.dark.face([p + UP * 0.01 * side for p in q], way * side, [(0, 0)] * 4)
                else:
                    cloth(k, tone * (1.0 if side > 0 else 0.92))
                    k.cloth.face([p + UP * 0.004 * side for p in q], way * side, [(0.28 * e, 0.8 * f) for e, f in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))], tones=[1.0 + 0.10 * sin(4.4 * e / cols * 7 + phase) for e in (i, i + 1, i + 1, i)])


HUNG.update(sundial=sundial, gloves=gloves, goose=goose, net=net, hayloft=horses, ledger=ledger, baskets=baskets, button=button, kite=kite, alarm=alarm, lozenges=lozenges)
OWN_STOREYS.update(hayloft=hayloft)
SPANS.update(sail=street_sail)
