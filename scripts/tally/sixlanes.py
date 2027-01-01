"""What the houses have in the last six lanes that had bare walls (`SIXLANES` in `streets.py`).

Ten of them have a thing that only the one who lives there would have, and the table in features/vertikalitet/M17_sex_grander.md says who that
is. `Street.across` says which house has what, as for the houses across from the city wall: this module puts its things into `opposite.HUNG`.

They are large and have colour, for from one end of a lane to the other one sees shapes and not details. All of it hangs `CLEAR` over the street or
lies flat on the wall, so nothing here stops a body. What the simple form shows of it is put on `h.simple`.
"""
from math import cos, hypot, pi, radians, sin

import numpy as np

import far
import yard
from backlanes import BRASS, part_at
from frame import OLD, Carpenter
from kit import UP, Mason, Side, unit, vec
from opposite import CHALK, HEMP, HUNG, WHITE, pole_of
from westside import keep, panel, sweep

# What the oak has for a mean in the game, its picture times its colour, so that a colour can be asked for as it will be seen.
GRAIN = vec(0.146, 0.111, 0.084)
MADDER, WELD, WOAD = vec(0.270, 0.070, 0.045), vec(0.360, 0.235, 0.055), vec(0.060, 0.110, 0.200)
LINEN, IRON, INK, GOLD = vec(0.390, 0.365, 0.300), vec(0.036, 0.034, 0.034), vec(0.030, 0.027, 0.025), vec(0.420, 0.275, 0.070)
# How thick what people walk past can be.
FLAT = 0.155


def plain(albedo):
    """A colour as one for the plain material. One that is lighter than a corner can hold keeps its hue, else gold turns green."""
    brush = np.asarray(albedo, float) / far.DARK
    return brush * min(1.0, far.BRIGHT / float(brush.max()))


def paint(k, s, ring, d, colour, lit=0.30, tones=None):
    """A flat picture, as `backlanes.paint` has it."""
    k.dark.brush = plain(colour)
    k.dark.face([s.at(*q, d) for q in ring], s.out, [(0, 0)] * len(ring), tones=tones, probes=[s.at(*q, d + lit) for q in ring])


def grain(k, albedo, spread=0.06):
    """Wood in this colour, with the grain of the oak."""
    k.tint(k.oak, np.asarray(albedo, float) / GRAIN, spread)
    return k.oak


def dye(k, tone):
    k.dark.brush, k.dark.shift = plain(tone), np.zeros(2)
    return k.dark


def one(h):
    """The gable of a house that has one: its middle, half its breadth, its foot, its top, and how far out its wall is."""
    p = h.parts[0]
    return p.mid, p.wide / 2, h.eave, p.roof[2], p.front


# Noll Fitch digs the graves of Saint Maren's.


def graves(k, h, clear, r):
    """Boards from graves that nobody can read any more. The sexton takes them home when the new stone comes, and clads his gable with them as others do
    with tiles, the round end down, so that no name hangs the right way up over the street. The one at the top is new and blank. That is his own."""
    s, (mid, half, eave, peak, out) = h.side, one(h)
    slope = (peak - eave) / half
    line = lambda u: peak - slope * abs(u - mid)
    u0, f, w, t = next((q[0], q[1], q[2], q[3]) for q in h.panes if q[1] > eave)
    hole = (u0 - w / 2 - 0.16, u0 + w / 2 + 0.16, f - 0.16, f + t + 0.15)
    tones = [vec(0.190, 0.172, 0.150), vec(0.140, 0.108, 0.080), vec(0.225, 0.205, 0.172), vec(0.105, 0.086, 0.070), vec(0.205, 0.165, 0.112), vec(0.165, 0.160, 0.150)]
    old_paint = [vec(0.095, 0.120, 0.140), vec(0.190, 0.085, 0.060), vec(0.290, 0.270, 0.225), vec(0.100, 0.115, 0.075)]
    wide, row, tall = 0.40, 0.47, 0.90
    y, n, last = eave + 0.17, 0, -1
    while y < peak - 1.05:
        count = int(half / wide) + 2
        for i in range(-count, count + 1):
            u = mid + (i + 0.5 * (n % 2)) * wide + r.uniform(-0.012, 0.012)
            a = wide / 2 - 0.008
            top = min(y + tall, line(u - a) - 0.05, line(u + a) - 0.05)
            foot = y + r.uniform(-0.03, 0.03)
            if top - foot < 0.30 or u + a > hole[0] and u - a < hole[1] and top > hole[2] and foot < hole[3]:
                continue
            kind = int(r.integers(len(tones) - 1))
            kind += kind >= last
            last = kind
            painted = r.random() < 0.22
            tone = (old_paint[int(r.integers(len(old_paint)))] if painted else tones[kind]) * r.uniform(0.9, 1.12)
            # It leans out on the one below it, so that its round end stands free and throws a shadow.
            far_out = lambda v: out + 0.085 - 0.065 * (v - foot) / tall
            bend = [(-a, foot + a * 0.95), (-a * 0.80, foot + a * 0.42), (-a * 0.42, foot + a * 0.10), (a * 0.42, foot + a * 0.10), (a * 0.80, foot + a * 0.42), (a, foot + a * 0.95)]
            ring = [(-a, top), *bend, (a, top)]
            m = grain(k, tone, 0.04)
            m.face([s.at(u + x, v, far_out(v)) for x, v in ring], s.out, [(x, -v) for x, v in ring], probes=[s.at(u + x, max(v, foot + 0.2), far_out(v) + 0.25) for x, v in ring])
            m.brush = m.brush * 0.42
            for (x0, v0), (x1, v1) in zip(bend, bend[1:]):
                way = s.way(v1 - v0, -(x1 - x0), 0)
                way = way if way[1] < 0 or abs(way[1]) < 1e-6 else -way
                m.quad(s.at(u + x0, v0, far_out(v0) - 0.05), s.at(u + x1, v1, far_out(v1) - 0.05), s.at(u + x1, v1, far_out(v1)), s.at(u + x0, v0, far_out(v0)), normal=way)
            # A cross and two lines of writing, upside down, in what is left of the paint.
            ink = (CHALK if sum(tone) < 0.50 else INK) * r.uniform(0.55, 0.95)
            put = lambda x, v, e, g: paint(k, s, [(u + p, q) for p, q in ((x - e, v - g), (x + e, v - g), (x + e, v + g), (x - e, v + g))], far_out(v) + 0.008, ink)
            if r.random() < 0.55:
                put(0.0, foot + 0.24, 0.016, 0.115)
                put(0.0, foot + 0.195, 0.065, 0.016)
            elif r.random() < 0.6:
                for v, e in ((0.17, 0.085), (0.25, 0.105), (0.33, 0.07)):
                    put(r.uniform(-0.02, 0.02), foot + v, e, 0.013)
        y, n = y + row, n + 1
    # His own, of new oak, and the right way up.
    a, low, high = 0.27, peak - 1.50, peak - 0.52
    d = out + 0.125
    turn = np.linspace(0, pi, 7)
    ring = [(mid - a, low), (mid + a, low), *((mid + a * cos(e), high - a + a * sin(e)) for e in turn)]
    m = grain(k, vec(0.400, 0.290, 0.170), 0.02)
    m.face([s.at(*q, d) for q in ring], s.out, [(x, -v) for x, v in ring], probes=[s.at(*q, d + 0.3) for q in ring])
    m.brush = m.brush * 0.5
    for p, q in zip(ring, [*ring[1:], ring[0]]):
        way = s.way((p[0] + q[0]) / 2 - mid, (p[1] + q[1]) / 2 - (low + high) / 2, 0)
        m.quad(s.at(*p, d - 0.07), s.at(*q, d - 0.07), s.at(*q, d), s.at(*p, d), normal=way)
    for v in (low + 0.12, high - a):
        k.pole(s.at(mid, v, d - 0.02), s.at(mid, v, d + 0.03), 0.022, plain(IRON), k.dark, 5, 1.0, spread=0)

    def simple(k):
        rows = np.linspace(eave + 0.1, peak - 0.9, 5)
        for i, (lo, hi) in enumerate(zip(rows, rows[1:])):
            a, b = half - (lo - eave) / slope - 0.1, half - (hi - eave) / slope - 0.1
            for way in (-1, 1):
                # On either side of the window.
                inner = (hole[1] - hole[0]) / 2 if hi > hole[2] and lo < hole[3] else 0.0
                if b > inner:
                    ring = [s.at(mid + way * x, v, out + 0.03) for x, v in ((inner, lo), (a, lo), (b, hi), (inner, hi))]
                    panel(k.dark, ring, s.out, plain((vec(0.150, 0.130, 0.106) if (i + (way > 0)) % 2 else vec(0.118, 0.100, 0.082))), 0.5)
        far.flat(k.dark, s, (mid - a, mid + a), (low, high - 0.1), out + 0.10, plain(vec(0.330, 0.240, 0.140)))

    keep(h, simple)
    return True


# Jos Rasp came to the lane from elsewhere, and hires himself out by the day.

LATITUDE, TILT = radians(48.0), radians(23.44)


def sun(hour):
    """Where the sun of the game stands (`solar_direction` in src/weather/render.rs)."""
    turn = (hour / 24 - 0.5) * 2 * pi
    up = sin(LATITUDE) * sin(TILT) + cos(LATITUDE) * cos(TILT) * cos(turn)
    return unit(vec(-cos(TILT) * sin(turn), up, (sin(LATITUDE) * up - sin(TILT)) / cos(LATITUDE)))


def dial(k, h, clear, r, hours):
    """A sundial as large as a cart wheel, in a lane that the sun gets into for three hours a day. The hired hand who painted it has put in those and no
    others: on the rest of the dial it is night. The rod points at the pole of the sky and the lines are where its shadow falls in the game."""
    s, (mid, half, eave, peak, out) = h.side, one(h)
    slope = (peak - eave) / half
    big = min(1.62, (peak - eave - 0.55) / (1 + hypot(1, slope)))
    y, d = eave + 0.34 + big, out + 0.10
    n = 28
    disc = lambda rad, q=n: [(mid + rad * cos(2 * pi * (i + 0.5) / q), y + rad * sin(2 * pi * (i + 0.5) / q)) for i in range(q)]
    # A round of boards, with a gilt rim.
    for rad, near, far_out, tone in ((big, d - 0.06, d, WOAD * 0.42), (big, d, d + 0.05, GOLD * 0.9)):
        ring = disc(rad)
        for p, q in zip(ring, [*ring[1:], ring[0]]):
            way = s.way((p[0] + q[0]) / 2 - mid, (p[1] + q[1]) / 2 - y, 0)
            dye(k, tone * 0.8).quad(s.at(*p, near), s.at(*q, near), s.at(*q, far_out), s.at(*p, far_out), normal=way)
    outer, inner = disc(big), disc(big * 0.90)
    for i in range(n):
        j = (i + 1) % n
        paint(k, s, [outer[i], outer[j], inner[j], inner[i]], d + 0.05, GOLD * (1.0 if i % 2 else 0.86))
    paint(k, s, disc(big * 0.905), d + 0.012, WOAD * 0.62)
    # The foot of the rod, and where its shadow falls.
    c, deep = (mid, y + big * 0.46), 0.05
    rod = vec(0, -sin(LATITUDE), cos(LATITUDE))
    lean = float(rod @ s.out)
    if lean < 0.08:
        print("the wall looks the wrong way for a dial", lean)
        return False

    def falls(hour):
        at = sun(hour)
        way = rod - at * (lean / float(at @ s.out))
        way = np.array((float(way @ s.along), float(way @ UP)))
        return way / np.hypot(*way)

    def rim(way, rad=big * 0.885):
        """As far as the rim of the dial, from the foot of the rod."""
        x, v = c[0] - mid, c[1] - y
        b = x * way[0] + v * way[1]
        return -b + (b * b - x * x - v * v + rad * rad) ** 0.5

    at = lambda way, long: (c[0] + way[0] * long, c[1] + way[1] * long)
    # The hours that there are, in white and gold by turns.
    lines = [falls(hour) for hour in hours]
    for i, (a, b) in enumerate(zip(hours, hours[1:])):
        fan = [falls(e) for e in np.linspace(a, b, 5)]
        paint(k, s, [c, *(at(w, rim(w)) for w in fan)], d + 0.020, (LINEN * 1.05, GOLD * 1.05)[i % 2])
    for hour, w in zip(hours, lines):
        side = np.array((-w[1], w[0])) * 0.014
        a, b = at(w, 0.30), at(w, rim(w))
        paint(k, s, [(a[0] - side[0], a[1] - side[1]), (b[0] - side[0], b[1] - side[1]), (b[0] + side[0], b[1] + side[1]), (a[0] + side[0], a[1] + side[1])], d + 0.028, MADDER)
    # The figures stand on the rim. The one who looks from the street has `u` to the left.
    strokes = {"I": [((0, 0), (0, 1))], "X": [((-0.34, 0), (0.34, 1)), ((0.34, 0), (-0.34, 1))], "V": [((-0.34, 1), (0, 0)), ((0, 0), (0.34, 1))]}
    for hour, w in zip(hours, lines):
        text, tall = {9: "IX", 10: "X", 11: "XI", 12: "XII"}[round(hour)], 0.15
        u, v = at(w, rim(w) + big * 0.065)
        long = [0.16 if q == "I" else 0.155 for q in text]
        x = -sum(long) / 2
        for q, wide in zip(text, long):
            for (x0, y0), (x1, y1) in strokes[q]:
                p0, p1 = np.array((u - (x + wide / 2 + x0 * 0.13), v - tall / 2 + y0 * tall)), np.array((u - (x + wide / 2 + x1 * 0.13), v - tall / 2 + y1 * tall))
                e = unit(vec(*(p1 - p0), 0))[:2]
                side = np.array((-e[1], e[0])) * 0.013
                paint(k, s, [tuple(p0 - side), tuple(p1 - side), tuple(p1 + side), tuple(p0 + side)], d + 0.060, INK)
            x += wide
    # A half moon and stars on the rest: it is night there. The moon is away from the hours.
    away = -np.sign(sum(w[0] for w in lines)) or 1.0
    moon, rad = (mid + away * big * 0.44, y - big * 0.16), big * 0.30
    # Its horns are at the two ends of both arcs: the outer one is half a circle, and the inner one is flatter.
    arc = np.linspace(-pi / 2, pi / 2, 11)
    edge = [[(moon[0] + away * rad * deep * cos(t) * cos(0.45) + rad * sin(t) * sin(0.45) * away, moon[1] + rad * sin(t) * cos(0.45) - rad * deep * cos(t) * sin(0.45)) for t in arc] for deep in (1.0, 0.38)]
    for p, q, e, g in zip(edge[0], edge[0][1:], edge[1][1:], edge[1]):
        paint(k, s, [p, q, e, g], d + 0.020, LINEN * 1.05)
    for x, v, e in ((0.66, 0.30, 0.090), (0.34, 0.26, 0.060), (0.20, -0.66, 0.075), (0.54, -0.60, 0.055), (0.46, 0.60, 0.065)):
        u, v = mid + away * big * x, y + big * v
        ring = [(u + e * (0.28 if q % 2 else 1.0) * cos(pi * q / 4), v + e * (0.28 if q % 2 else 1.0) * sin(pi * q / 4)) for q in range(8)]
        for a, b in zip(ring, [*ring[1:], ring[0]]):
            paint(k, s, [(u, v), a, b], d + 0.020, LINEN)
    # The sun round the foot of the rod, with one eye open, the one towards the hours.
    face = [(c[0] + 0.20 * cos(2 * pi * i / 12), c[1] + 0.20 * sin(2 * pi * i / 12)) for i in range(12)]
    for i in range(12):
        t = 2 * pi * (i + 0.5) / 12
        long = 0.40 if i % 2 else 0.33
        paint(k, s, [face[i], (c[0] + long * cos(t), c[1] + long * sin(t)), face[(i + 1) % 12]], d + 0.034, GOLD * (1.1 if i % 2 else 0.85))
    paint(k, s, face, d + 0.040, GOLD * 1.15)
    for way in (-1, 1):
        u, v = c[0] + way * 0.075, c[1] + 0.035
        if way == -away:
            paint(k, s, [(u + 0.040 * cos(t), v + 0.030 * sin(t)) for t in np.linspace(0, 2 * pi, 8, endpoint=False)], d + 0.046, LINEN)
            paint(k, s, [(u - 0.016, v - 0.02), (u + 0.016, v - 0.02), (u + 0.016, v + 0.02), (u - 0.016, v + 0.02)], d + 0.052, INK)
        else:
            paint(k, s, [(u - 0.042, v - 0.004), (u + 0.042, v - 0.004), (u + 0.042, v + 0.010), (u - 0.042, v + 0.010)], d + 0.046, INK)
    paint(k, s, [(c[0] - 0.07, c[1] - 0.085), (c[0] + 0.07, c[1] - 0.085), (c[0] + 0.045, c[1] - 0.110), (c[0] - 0.045, c[1] - 0.110)], d + 0.046, MADDER)
    # The rod, and a stay under it.
    foot, long = s.at(c[0], c[1], d + 0.03), 1.20
    k.pole(foot, foot + rod * long, 0.022, plain(IRON * 1.3), k.dark, 6, 0.8, spread=0)
    if foot[1] - sin(LATITUDE) * long < clear:
        return False
    k.pole(foot + rod * long * 0.72, s.at(c[0], c[1] - 1.02, d + 0.012), 0.012, plain(IRON * 1.3), k.dark, 4, 1.0, ends=False, spread=0)

    def simple(k):
        ring = [(mid + big * cos(2 * pi * (i + 0.5) / 12), y + big * sin(2 * pi * (i + 0.5) / 12)) for i in range(12)]
        panel(k.dark, [s.at(*q, d + 0.02) for q in ring], s.out, plain(GOLD * 0.75), 0.4)
        panel(k.dark, [s.at(mid + (a - mid) * 0.89, y + (b - y) * 0.89, d + 0.05) for a, b in ring], s.out, plain(WOAD * 0.55), 0.4)
        panel(k.dark, [s.at(*q, d + 0.08) for q in (c, at(lines[0], rim(lines[0]) * 0.97), at(falls(sum(hours[-2:]) / 2), rim(falls(sum(hours[-2:]) / 2)) * 0.97), at(lines[-1], rim(lines[-1]) * 0.97))], s.out, plain(LINEN * 0.9), 0.4)

    keep(h, simple)
    return True


# Bertran Rook looks at people's hands and not at their faces.


def hands(k, h, clear, r, *places):
    """Two arms of oak come up out of the wall, as thick as a man, and hold the storey over the lane with their palms. He who carved them goes where
    there is work and has few words for anybody. People who know him see whose hands they are: the left one has lost the tip of a finger."""
    s = h.side
    flesh = vec(0.215, 0.140, 0.082)
    for place, way in zip(places, (1, -1)):
        u, foot, d = pole_of(h, place, 0.0)
        # The arm: a sleeve rolled up, and then flat on the wall as far up as somebody can walk into it.
        tone = lambda share: flesh * share / GRAIN
        low, wrist = h.under["reach"] + 0.95, clear + 0.02
        u0 = u - way * 0.10
        line = [(u0 - way * 0.16, low + 0.20, 0.035), (u0 - way * 0.12, low + 0.55, 0.040), (u0 - way * 0.05, (low + wrist) / 2 + 0.2, 0.040), (u0, wrist - 0.02, 0.040)]
        sweep(k.oak, [s.at(*q) for q in line], [(0.335, 0.112), (0.350, 0.115), (0.285, 0.112), (0.205, 0.112)], [tone(0.92), tone(1.0), tone(1.0)], n=10, up=s.out)
        # From the wrist out under the joists.
        palm = min(0.20, (foot - clear) / 2)
        level = foot - 0.02 - palm
        sweep(k.oak, [s.at(u0, wrist - 0.02, 0.040), s.at(u + way * 0.02, max(level - 0.02, clear + palm * 0.9), 0.20), s.at(u, level + 0.01, d * 0.55), s.at(u, level + 0.02, d + 0.03)],
              [(0.205, 0.112), (0.235, palm * 0.88), (0.410, palm * 0.95), (0.440, palm * 0.90)], [tone(0.95), tone(1.02), tone(1.05)], n=10, up=UP, caps=(False, True))
        sleeve = WOAD * 1.0
        for e, (v, wide) in enumerate(((low - 0.02, 0.395), (low + 0.15, 0.415))):
            sweep(k.dark, [s.at(u0 - way * 0.17, v, 0.030), s.at(u0 - way * 0.165, v + 0.08, 0.034), s.at(u0 - way * 0.155, v + 0.17, 0.030)], [(wide - 0.05, 0.095), (wide, 0.118), (wide - 0.05, 0.095)],
                  [plain(sleeve * (1.0 if e else 0.8)), plain(sleeve * (0.9 if e else 0.7))], n=10, caps=(True, True), up=s.out)
        # Four fingers over the edge of the storey, each of three joints, and a thumb beside them.
        for i, (x, tall, thick) in enumerate(((-0.315, 0.60, 0.088), (-0.105, 0.72, 0.097), (0.108, 0.67, 0.095), (0.312, 0.50, 0.082))):
            stump = way < 0 and i == 1
            x, shade = u + way * x, r.uniform(0.94, 1.08)
            points = [s.at(x, level + 0.04, d - 0.05), s.at(x, level + 0.06, d + 0.20), s.at(x + way * 0.01, foot + 0.08, d + 0.235), s.at(x + way * 0.015, foot + tall * 0.56, d + 0.215), s.at(x + way * 0.01, foot + tall * 0.94, d + 0.150)]
            radii = [thick * 0.95, thick * 1.06, thick, thick * 0.94, thick * 0.72]
            if stump:
                points, radii = points[:4], radii[:4]
            sweep(k.oak, points, radii, [tone(1.0 * shade), tone(1.05 * shade), tone(1.02 * shade), tone(1.08 * shade)], n=8, caps=(False, True), up=s.along)
            if not stump:
                # The nail.
                v = foot + tall * 0.80
                dye(k, flesh * 1.75)
                k.dark.face([s.at(x + e, v + g, d + 0.150 + 0.065 * (1 - g / tall) + thick * 0.82) for e, g in ((-0.040, -0.07), (0.040, -0.07), (0.045, 0.03), (0.0, 0.065), (-0.045, 0.03))], s.out + UP * 0.35, [(0, 0)] * 5)
        x = u - way * 0.47
        points = [s.at(u - way * 0.30, level, d * 0.62), s.at(x, level + 0.03, d + 0.02), s.at(x - way * 0.07, foot + 0.02, d + 0.19), s.at(x - way * 0.06, foot + 0.30, d + 0.175), s.at(x - way * 0.03, foot + 0.45, d + 0.13)]
        sweep(k.oak, points, [0.125, 0.125, 0.110, 0.100, 0.075], [tone(1.0), tone(1.04), tone(1.0), tone(1.05)], n=8, caps=(False, True), up=s.along)

        def simple(k, u=u, u0=u0, foot=foot, d=d, low=low, wrist=wrist, level=level, palm=palm):
            far.flat(k.dark, s, (u0 - 0.27, u0 + 0.27), (low + 0.25, wrist), 0.13, plain(flesh * 0.9))
            far.flat(k.dark, s, (u0 - 0.37, u0 + 0.37), (low, low + 0.30), 0.14, plain(sleeve * 0.85))
            k.plain(k.dark, s.frame(u, level, 0), (-0.42, 0.42), (-palm * 0.8, palm), (0.2, d + 0.05), plain(flesh * 0.8), skip="bu", spread=0)
            for e in (-0.31, -0.10, 0.11, 0.31):
                far.flat(k.dark, s, (u + e - 0.085, u + e + 0.085), (foot - 0.1, foot + 0.60), d + 0.30, plain(flesh * 1.0))

        keep(h, simple)
    return True


# Bertran Rusk carries for others, and has a basket lined with striped cloth.


def basket(k, h, clear, r, place, half=1.45):
    """The bay of the porter is a basket as large as his room, and the house carries it on its back with two straps, as he does. It is lined with the same
    striped cloth as the one that he goes about with. One sees it from far down the lane, since the lane ends there."""
    s = h.side
    u, foot, d = pole_of(h, place, 0.0)
    p = part_at(h, u)
    eaves = p.roof[0] == "pent"
    low, top, deep = max(foot + 0.02, clear + 0.02), h.eave - (1.02 if eaves else 0.62), 0.92
    rows, count = 9, 14
    wide = lambda t: half * (0.80 + 0.20 * t ** 0.8) * (1 + 0.02 * sin(pi * t))
    out_ = lambda t: deep * (0.80 + 0.20 * t ** 0.8)
    turn = np.linspace(0, pi, count + 1)
    at = lambda a, t, more=0.0: s.at(u + (wide(t) + more) * cos(a), low + (top - low) * t, d + (out_(t) + more) * sin(a))
    way = lambda a: unit(s.way(cos(a) / half, 0.0, sin(a) / deep))
    wicker = [vec(0.235, 0.158, 0.076), vec(0.155, 0.098, 0.048)]
    for j in range(rows):
        t0, t1 = j / rows, (j + 1) / rows
        for i in range(count):
            a, b = turn[i], turn[i + 1]
            # Over one stake and under the next, and the other way round in the row above it.
            over = 0.030 if (i + j) % 2 else 0.0
            m = grain(k, wicker[(i + j) % 2] * r.uniform(0.9, 1.1), 0.0)
            q = [at(a, t0, over * 0.4), at(b, t0, over * 0.4), at(b, t1, over), at(a, t1, over)]
            m.quad(*q, normal=way((a + b) / 2), normals=[way(a), way(b), way(b) + UP * 0.25, way(a) + UP * 0.25], long=0)
    grain(k, wicker[1] * 0.5, 0.0).face([at(a, 0.0) for a in turn], -UP, [(0, 0)] * len(turn))
    # A plaited foot, and the rim under the cloth.
    for t, thick, tone in ((0.02, 0.065, 0.9), (0.99, 0.075, 1.1)):
        sweep(k.oak, [at(a, t, 0.02) for a in np.linspace(0, pi, 11)], [thick] * 11, [wicker[i % 2] * tone / GRAIN for i in range(10)], n=6, caps=(True, True))
    # The lining, folded down over the rim: red, white and blue, with its points to the street.
    stripes, n = [MADDER * 1.05, LINEN, WOAD * 1.15, LINEN], 24
    ring = np.linspace(0, pi, n + 1)
    hang = lambda i: 0.44 + 0.075 * (i % 2) + 0.03 * sin(1.7 * i)
    for i in range(n):
        a, b = ring[i], ring[i + 1]
        tone, lift = stripes[i % 4], (top - low)
        high, lo0, lo1 = 1.0 + 0.085 / lift, 1.0 - hang(i) / lift, 1.0 - hang(i + 1) / lift
        dye(k, tone).quad(at(a, lo0, 0.085), at(b, lo1, 0.085), at(b, high, 0.055), at(a, high, 0.055), normal=way((a + b) / 2), normals=[way(a), way(b), way(b) + UP * 0.5, way(a) + UP * 0.5])
        dye(k, tone * 0.62).quad(at(a, high, 0.055), at(b, high, 0.055), at(b, 1.0, -0.10), at(a, 1.0, -0.10), normal=UP)
    # What he carried last, under a cloth: it is round at the top, and nobody has asked.
    k.cloth.shift = np.zeros(2)
    dome = [(0.0, 0.93, 0.0), (0.42, 0.86, 0.17), (0.72, 0.62, 0.30), (0.98, 0.0, 0.38)]
    for (_, big0, y0), (_, big1, y1) in zip(dome, dome[1:]):
        for a, b in zip(turn[::2], turn[2::2]):
            q = [s.at(u + wide(1) * big * cos(e), top + 0.02 + y, d + deep * big * sin(e)) for big, y, e in ((big0, y0, a), (big0, y0, b), (big1, y1, b), (big1, y1, a))]
            k.cloth.brush = np.minimum(LINEN * (0.92 if y0 else 0.72) / yard.CANVAS, far.BRIGHT)
            k.cloth.face(q, way((a + b) / 2) + UP * (0.4 + big0), [(0, 0), (0.4, 0), (0.4, 0.4), (0, 0.4)])
    # A window in the middle of it, in a frame of its own, and the lattice before the dark.
    wood, face = Carpenter(k, Mason(k)), s.moved(d + deep * 0.97)
    w, t, f = 0.86, 0.82, low + (top - low) * 0.20
    dye(k, vec(0.014, 0.014, 0.017)).quad(*(face.at(u + x, v, 0.030) for x, v in ((-w / 2, f), (w / 2, f), (w / 2, f + t), (-w / 2, f + t))), normal=s.out)
    for i in range(1, 4):
        k.beam(face.at(u - w / 2 + w * i / 4, f, 0.045), face.at(u - w / 2 + w * i / 4, f + t, 0.045), 0.022, 0.022, plain(IRON), m=k.dark, chip=0, up=s.out, ends=False, spread=0)
    for i in range(1, 3):
        k.beam(face.at(u - w / 2, f + t * i / 3, 0.045), face.at(u + w / 2, f + t * i / 3, 0.045), 0.022, 0.022, plain(IRON), m=k.dark, chip=0, ends=False, spread=0)
    for e in (-1, 1):
        wood.stud(face, u + e * (w / 2 + 0.055), (f - 0.10, f + t + 0.10), 0.13, 0.13, OLD * 0.62, 0.02)
        wood.rail(face, (u - w / 2 - 0.16, u + w / 2 + 0.16), f + t / 2 + e * (t / 2 + 0.06), 0.13, 0.15, OLD * 0.66, 0.03)
    # The straps, from the bottom of the basket up to the head of the wall, each with a buckle.
    for e in (-1, 1):
        x = u + e * half * 0.66
        a = float(np.arccos(np.clip((x - u) / wide(0.5), -1, 1)))
        points = [at(a, 0.02, 0.09), at(a, 0.45, 0.09), at(a, 0.98, 0.15), s.at(x, h.eave - 0.40, p.top + 0.30), s.at(x, h.eave - 0.12, p.top + 0.02)] if eaves else [at(a, 0.02, 0.09), at(a, 0.45, 0.09), at(a, 0.98, 0.15), s.at(x, h.eave - 0.25, p.front + 0.20), s.at(x, h.eave + 0.30, p.front + 0.16)]
        side = s.along * 0.085
        for q0, q1, light in zip(points, points[1:], (0.85, 1.0, 1.1, 1.0)):
            normal = np.cross(s.along, q1 - q0)
            normal = normal if normal @ s.out > 0 or normal[1] > 0.5 else -normal
            for turn_ in (1, -1):
                dye(k, vec(0.150, 0.072, 0.036) * light * (1.0 if turn_ > 0 else 0.6))
                k.dark.quad(*(q + unit(normal) * 0.012 * turn_ for q in (q0 - side, q0 + side, q1 + side, q1 - side)), normal=normal * turn_)
        v = (points[2] + points[3]) / 2
        k.plain(k.dark, s.frame(float((v - s.o) @ s.along), float(v[1]), float((v - s.o) @ s.out)), (-0.12, 0.12), (-0.09, 0.09), (-0.02, 0.05), plain(BRASS * 0.9), skip="b", spread=0)
        k.pole(points[-1] - s.out * 0.1, points[-1] + s.out * 0.06, 0.045, plain(IRON), k.dark, 6, 1.0, spread=0)

    def simple(k):
        mids = np.linspace(0, pi, 5)
        for lo, hi, tones, more in ((0.0, 0.5, (wicker[0] * 0.78, wicker[1]), 0.02), (0.5, 0.80, (wicker[1], wicker[0] * 0.78), 0.02), (0.72, 1.05, (MADDER * 0.95, LINEN * 0.95), 0.09)):
            cuts = mids if more < 0.05 else np.linspace(0, pi, 9)
            for i, (a, b) in enumerate(zip(cuts, cuts[1:])):
                ring = [at(a, lo, more), at(b, lo, more), at(b, hi, more), at(a, hi, more)]
                panel(k.dark, ring, way((a + b) / 2), plain(tones[i % 2]), 0.3)
        dye(k, wicker[1] * 0.5).face([at(a, 0.0) for a in mids], -UP, [(0, 0)] * 5)
        dye(k, LINEN * 0.75).face([at(a, 1.02) for a in mids], UP, [(0, 0)] * 5)
        far.flat(k.dark, s, (u - w / 2, u + w / 2), (f, f + t), d + deep + 0.08, plain(vec(0.022, 0.022, 0.026)))

    keep(h, simple)
    return True


# Renn Rud feeds a furnace, and has the sleeves rolled to different heights.


def blinds(k, h, p, y, out, posts, r):
    """Blinds of dyed cloth before an open storey, each rolled up as far as he needed that day and never the same. He says that he rolls them down when he
    gets cold. He feeds a furnace: he has not been cold yet."""
    s, (foot, head) = h.side, y
    top, rail = head - 0.20, foot + 1.02
    dyes, down = (MADDER * 1.1, WELD * 1.05, WOAD * 1.15, LINEN * 0.95), (0.30, 1.0, 0.62, 0.14)
    d, hung = out - 0.13, []
    for i, (a, b) in enumerate(zip(posts, posts[1:])):
        a, b, share, tone = a + 0.11, b - 0.11, down[i % 4], dyes[i % 4]
        low = top - 0.16 - (top - 0.16 - (rail - 0.62)) * share
        # One that is down hangs before the rail of the gallery, and the others behind it.
        off = lambda t: d + 0.02 + 0.03 * sin(pi * t)
        steps = max(2, round((top - low) / 0.45))
        cols = 4
        for j in range(steps):
            y0, y1 = top - (top - low) * j / steps, top - (top - low) * (j + 1) / steps
            for c in range(cols):
                x0, x1 = a + (b - a) * c / cols, a + (b - a) * (c + 1) / cols
                fold = lambda x, v: off((top - v) / (top - low)) + (0.13 if share > 0.9 else 0.0) * min(1.0, (top - v) / 0.5) + 0.012 * sin(11 * x)
                ring = [s.at(x, v, fold(x, v)) for x, v in ((x0, y1), (x1, y1), (x1, y0), (x0, y0))]
                for turn in (1, -1):
                    dye(k, tone * ((0.94 if c % 2 else 1.02) if turn > 0 else 0.55)).face([q + s.out * 0.004 * turn for q in ring], s.out * turn, [(0, 0)] * 4, probes=[q + s.out * 0.25 * turn for q in ring])
        # What is rolled up, the thicker the more there is of it, on a pole that goes out past it, and the two cords.
        big = 0.055 + 0.085 * (1 - share)
        e = off(1.0) + (0.13 if share > 0.9 else 0.0)
        k.pole(s.at(a - 0.02, low, e), s.at(b + 0.02, low, e), big, plain(tone * 0.92), k.dark, 9, 1.0, spread=0)
        k.pole(s.at(a - 0.07, low, e), s.at(b + 0.07, low, e), 0.022, OLD * 0.7, n=5, thin=1.0)
        for x in (a + 0.16, b - 0.16):
            k.pole(s.at(x, top, e + big + 0.012), s.at(x, low - 0.02, e + big + 0.012), 0.012, plain(HEMP), k.dark, 4, 1.0, ends=False, spread=0)
        k.pole(s.at(a - 0.04, top, d + 0.02), s.at(b + 0.04, top, d + 0.02), 0.030, OLD * 0.6, n=5, thin=1.0)
        hung.append((a, b, low - big, tone, e + 0.06))

    def simple(k):
        far.flat(k.dark, s, (posts[0], posts[-1]), (foot + 0.30, head - 0.18), out - 0.07, plain((0.040, 0.032, 0.026)))
        for a, b, low, tone, d in hung:
            far.flat(k.dark, s, (a, b), (low, head - 0.18), max(d, out - 0.04), plain(tone * 0.80))
        for u in posts[1:-1]:
            far.flat(k.oak, s, (u - 0.09, u + 0.09), (foot + 0.30, head - 0.18), out + 0.0, OLD * 0.7)
        far.flat(k.oak, s, (posts[0], posts[-1]), (foot + 0.30, foot + 0.98), out + 0.01, OLD * 0.72)

    keep(h, simple)


# The tavern by the Old Sluice.


def pike(k, h, clear, r, way=1):
    """The pike that was taken in the Old Sluice, in wood and as long as it was. It was made longer twice, when somebody had told of it again, and each time by a
    joiner who did not have the old paint. There are two rows of its teeth left that nobody has counted."""
    s, p = h.side, h.parts[0]
    n = min(p.feet)
    foot, d = p.feet[n], p.outs[n] + 0.075
    long = p.wide - 1.1
    y0 = max(foot + 0.40, clear + 0.52)
    at = lambda x, v, e=0.0: s.at(p.mid - way * (x - long / 2), y0 + v, d + e)
    # From the tip of its snout to the tail: how far along, its back, its belly, and how far it stands out. What came later lies between the joints.
    joints = (0.36, 0.52, 0.69)
    back = [(0.00, 0.03, -0.02, 0.05), (0.05, 0.09, -0.03, 0.09), (0.10, 0.17, -0.10, 0.14), (0.15, 0.26, -0.26, 0.20), (0.20, 0.32, -0.36, 0.24), (0.27, 0.37, -0.42, 0.27), (joints[0], 0.40, -0.44, 0.28), (0.44, 0.41, -0.45, 0.28),
            (joints[1], 0.41, -0.45, 0.28), (0.60, 0.39, -0.43, 0.27), (joints[2], 0.37, -0.39, 0.26), (0.77, 0.32, -0.31, 0.22), (0.84, 0.23, -0.20, 0.16), (0.90, 0.15, -0.13, 0.11), (0.935, 0.14, -0.12, 0.08)]
    paints = lambda x: 0 if x < joints[0] else 1 if x < joints[1] else 2 if x < joints[2] else 0
    flank = (vec(0.105, 0.120, 0.050), vec(0.150, 0.190, 0.070), vec(0.080, 0.140, 0.130))
    ridge = (vec(0.050, 0.062, 0.030), vec(0.072, 0.100, 0.038), vec(0.036, 0.072, 0.072))
    belly = (vec(0.330, 0.300, 0.190), vec(0.400, 0.380, 0.280), vec(0.370, 0.365, 0.310))
    levels = ((1.0, 0.0), (0.62, 0.80), (0.05, 1.0), (-0.55, 0.82), (-1.0, 0.0))
    point = lambda row, e: at(row[0] * long, (row[1] if e[0] > 0 else -row[2]) * e[0], row[3] * e[1])
    for a, b in zip(back, back[1:]):
        which = paints((a[0] + b[0]) / 2)
        for (e, g), tones in zip(zip(levels, levels[1:]), (ridge, flank, flank, belly)):
            q = [point(a, e), point(b, e), point(b, g), point(a, g)]
            normal = s.out * 0.9 + UP * (e[0] + g[0]) * 0.5
            lit = lambda e: s.out * (0.35 + e[1]) + UP * e[0]
            dye(k, tones[which] * r.uniform(0.95, 1.05)).face(q, normal, [(0, 0)] * 4, normals=[lit(e), lit(e), lit(g), lit(g)], probes=[c + s.out * 0.22 for c in q])
    here = lambda x: [np.interp(x, [q[0] for q in back], [q[i] for q in back]) for i in (1, 2, 3)]
    on = lambda x, v: at(x * long, v, here(x)[2] * (1 - 0.55 * (v / (here(x)[0] if v > 0 else here(x)[1])) ** 2) + 0.012)
    # Pale spots in rows, as a pike has them. He of the second joint made stripes.
    for i, x in enumerate(np.arange(0.20, 0.88, 0.033)):
        which, (up, low, _) = paints(x), here(x)
        if min(abs(x - e) for e in joints) < 0.014:
            continue
        for v in ((0.45, 0.02, -0.36) if i % 2 else (0.24, -0.18)):
            v = v * (up if v > 0 else -low)
            e, g = (0.0060, 0.055) if which == 2 else (0.0105, 0.030)
            dye(k, belly[which] * 0.95).face([on(x - e, v), on(x, v - g), on(x + e, v), on(x, v + g)], s.out, [(0, 0)] * 4, probes=[on(x, v) + s.out * 0.25] * 4)
    # Bands of iron where the pieces meet.
    for x in joints:
        up, low, deep = here(x)
        for e, g in zip(levels, levels[1:]):
            c = lambda e, side: at(x * long + side, ((up if e[0] > 0 else -low) * e[0]) * 1.03, deep * e[1] + 0.018)
            dye(k, IRON * 1.6).quad(c(e, -0.045), c(e, 0.045), c(g, 0.045), c(g, -0.045), normal=s.out + UP * (e[0] + g[0]) * 0.4)
    # The mouth is open, with its teeth, and the eye is as large as a plate.
    dye(k, vec(0.150, 0.035, 0.028)).face([at(0.010 * long, 0.015, 0.145), at(0.135 * long, -0.085, 0.215), at(0.135 * long, -0.025, 0.222), at(0.015 * long, 0.040, 0.145)], s.out, [(0, 0)] * 4)
    for i in range(9):
        x = 0.020 + 0.0115 * i
        mid_ = 0.028 - 0.0095 * i
        for e in (-1, 1):
            dye(k, LINEN * 1.1).face([at((x - 0.0040) * long, mid_ + e * 0.040, 0.170 + 0.006 * i), at((x + 0.0040) * long, mid_ + e * 0.038, 0.170 + 0.006 * i), at(x * long, mid_ - e * 0.030, 0.178 + 0.006 * i)], s.out, [(0, 0)] * 3)
    for rad, tone, lift in ((0.095, GOLD * 1.1, 0.0), (0.052, INK, 0.008)):
        up, _, deep = here(0.155)
        dye(k, tone).face([at(0.155 * long + rad * cos(t), up * 0.42 + rad * sin(t), deep * 0.97 + 0.02 + lift) for t in np.linspace(0, 2 * pi, 10, endpoint=False)], s.out, [(0, 0)] * 10)
    # The gill, the fins and the tail, with rays in them.
    for a, b in (((0.215, 0.26), (0.232, 0.02)), ((0.232, 0.02), (0.212, -0.30))):
        q = [on(a[0] - 0.003, a[1]), on(a[0] + 0.003, a[1]), on(b[0] + 0.003, b[1]), on(b[0] - 0.003, b[1])]
        dye(k, ridge[0] * 0.5).face([c + s.out * 0.006 for c in q], s.out, [(0, 0)] * 4)
    red = vec(0.235, 0.095, 0.045)
    fins = (
        [(0.245, -0.25), (0.262, -0.16), (0.325, -0.40), (0.290, -0.44)], [(0.60, -0.36), (0.645, -0.36), (0.680, -0.60), (0.635, -0.60)], [(0.79, -0.24), (0.86, -0.16), (0.872, -0.44), (0.835, -0.50)],
        [(0.76, 0.28), (0.85, 0.18), (0.870, 0.47), (0.815, 0.55)], [(0.925, 0.0), (0.930, 0.14), (1.0, 0.46), (0.985, 0.10), (0.970, 0.0)], [(0.925, 0.0), (0.930, -0.12), (1.0, -0.46), (0.985, -0.10), (0.970, 0.0)],
    )
    for i, fin in enumerate(fins):
        lift = 0.27 if i == 0 else 0.06
        ring = [at(x * long, v, lift + (0.02 if i == 0 else 0.0)) for x, v in fin]
        for turn in (1, -1):
            dye(k, red * (1.0 if turn > 0 else 0.6)).face([q + s.out * 0.012 * turn for q in ring], s.out * turn, [(0, 0)] * len(ring), probes=[q + s.out * 0.2 * turn for q in ring])
        a, b = np.array(fin[:2]), np.array(fin[-1:-3:-1]) if len(fin) == 4 else np.array((fin[2], fin[3]))
        for t in (0.2, 0.5, 0.8):
            e, g = a[0] + (a[1] - a[0]) * t, b[0] + (b[1] - b[0]) * t if len(fin) == 4 else b[1] + (b[0] - b[1]) * t
            dye(k, red * 0.45).face([at(e[0] * long - 0.012, e[1], lift + 0.036), at(e[0] * long + 0.012, e[1], lift + 0.036), at(g[0] * long + 0.010, g[1], lift + 0.036), at(g[0] * long - 0.010, g[1], lift + 0.036)], s.out, [(0, 0)] * 4)
    low = min(float((q - s.o) @ UP) for q in (at(0.3 * long, -0.44), at(0.65 * long, -0.60), at(long, -0.46)))

    def simple(k):
        cuts = (0.0, 0.10, 0.20, joints[0], joints[1], joints[2], 0.84, 0.935)
        for a, b in zip(cuts, cuts[1:]):
            (u0, l0, e0), (u1, l1, e1) = here(a), here(b)
            which = paints((a + b) / 2)
            panel(k.dark, [at(a * long, l0, e0), at(b * long, l1, e1), at(b * long, u1, e1), at(a * long, u0, e0)], s.out, plain(flank[which] * 0.95), 0.4)
            panel(k.dark, [at(a * long, l0, e0 + 0.02), at(b * long, l1, e1 + 0.02), at(b * long, l1 * 0.45, e1 + 0.02), at(a * long, l0 * 0.45, e0 + 0.02)], s.out, plain(belly[which] * 0.85), 0.4)
        for fin in fins[3:]:
            panel(k.dark, [at(x * long, v, 0.08) for x, v in fin], s.out, plain(red), 0.4)

    keep(h, simple)
    return low >= clear - 0.01


# Lise Kern measures cloth all day.

ELL = 1.14


def ell(k, h, clear, r, where, way=1):
    """An ell as others have it, but seven of them on one stick, up the whole front of the house, and a length of cloth beside it from the ridge down. She
    measures cloth for others. The red mark is where the merchant said that this one would reach."""
    s, p = h.side, part_at(h, where * h.wide)
    first, d = min(p.feet), max(p.front, p.top) + 0.34
    u, wide = where * h.wide, 1.06
    top, low = h.eave + 0.10, max(p.feet[first] + 0.10, clear + 0.05)
    x = u + way * (wide / 2 + 0.26)
    # The stick, red and white by the half ell, on three irons.
    n = int((top + 0.35 - low) / (ELL / 2))
    for i in range(n):
        y0, y1 = low + ELL / 2 * i, low + ELL / 2 * (i + 1)
        k.plain(k.dark, s.frame(x, 0, d), (-0.115, 0.115), (y0, y1), (-0.035, 0.035), plain(MADDER * 1.15 if i % 2 else LINEN), skip="b" + ("" if i in (0, n - 1) else "ud"), spread=0.03)
        for j in (1, 2, 3):
            v = y0 + ELL / 8 * j
            paint(k, s, [(x - way * 0.115, v - 0.010), (x - way * (0.01 if j == 2 else 0.05), v - 0.010), (x - way * (0.01 if j == 2 else 0.05), v + 0.010), (x - way * 0.115, v + 0.010)], d + 0.040, INK)
    end = low + ELL / 2 * n
    k.plain(k.dark, s.frame(x, 0, d), (-0.135, 0.135), (end, end + 0.06), (-0.05, 0.05), plain(BRASS), skip="", spread=0)
    k.plain(k.dark, s.frame(x, 0, d), (-0.135, 0.135), (low - 0.06, low), (-0.05, 0.05), plain(BRASS), skip="", spread=0)
    for y in (low + 0.9, h.eave - 1.2):
        k.beam(s.at(x, y, part_at(h, x).outs[first] - 0.05), s.at(x, y, d - 0.03), 0.05, 0.05, plain(IRON), m=k.dark, chip=0, spread=0)
    # The cloth, over a roller under the eaves on two arms.
    hem, over = low + 0.62, top + 0.02
    k.pole(s.at(u - wide / 2 - 0.16, over, d), s.at(u + wide / 2 + 0.16, over, d), 0.055, OLD * 0.62, n=7, thin=1.0)
    for e in (-1, 1):
        k.beam(s.at(u + e * (wide / 2 + 0.07), over - 0.03, p.top - 0.1), s.at(u + e * (wide / 2 + 0.07), over - 0.03, d + 0.10), 0.09, 0.11, OLD * 0.55, chip=0)
    cols, rows = 6, max(8, round((over - hem) / 0.42))
    phase = r.uniform(0, 6)
    ground, band = vec(0.070, 0.135, 0.075), LINEN * 0.95
    point = lambda i, j: s.at(u - wide / 2 + wide * i / cols, over + 0.05 - (over + 0.05 - hem) * j / rows, d + 0.065 + 0.035 * sin(1.15 * i + phase) * min(1.0, j / 4) + 0.045 * sin(0.9 * j + phase) * j / rows)
    for j in range(rows):
        y = over - (over - hem) * (j + 0.5) / rows
        for i in range(cols):
            q = [point(i, j), point(i + 1, j), point(i + 1, j + 1), point(i, j + 1)]
            tone = band if i == cols - 2 or i == 1 else ground
            for turn in (1, -1):
                light = (0.93 + 0.16 * sin(1.15 * i + 0.6 + phase)) * (1.0 if turn > 0 else 0.6)
                k.cloth.brush, k.cloth.shift = np.minimum(tone * light / yard.CANVAS, far.BRIGHT), np.zeros(2)
                k.cloth.face([c + s.out * 0.004 * turn for c in q], s.out * turn, [(0.2 * i, 0.4 * j), (0.2 * i + 0.2, 0.4 * j), (0.2 * i + 0.2, 0.4 * j + 0.4), (0.2 * i, 0.4 * j + 0.4)])
    # Where it should have reached: a red mark on the stick, with a line of thread over to where the cloth is not.
    v = low + 0.10
    k.plain(k.dark, s.frame(x, 0, d), (-0.16, 0.16), (v - 0.035, v + 0.035), (0.03, 0.07), plain(vec(0.420, 0.040, 0.030)), skip="b", spread=0)
    k.pole(s.at(x, v, d + 0.05), s.at(u - way * wide / 2, v, d + 0.05), 0.016, plain(vec(0.420, 0.040, 0.030)), k.dark, 4, 1.0, ends=False, spread=0)
    k.plain(k.dark, s.frame(u - way * wide / 2, 0, d + 0.05), (-0.06, 0.06), (v - 0.10, v + 0.10), (-0.02, 0.02), plain(vec(0.420, 0.040, 0.030)), skip="", spread=0)
    k.pole(s.at(u - way * wide / 2, v, d + 0.05), s.at(u - way * wide / 2, v, p.outs[first] - 0.05), 0.014, plain(IRON), k.dark, 4, 1.0, ends=False, spread=0)

    def simple(k):
        cuts = np.linspace(hem, over, 3)
        for a, b in zip(cuts, cuts[1:]):
            far.flat(k.dark, s, (u - wide / 2, u + wide / 2), (a, b), d + 0.06, plain(ground * 0.85))
            far.flat(k.dark, s, (u - 0.36, u - 0.18), (a, b), d + 0.09, plain(band * 0.85))
            far.flat(k.dark, s, (u + 0.18, u + 0.36), (a, b), d + 0.09, plain(band * 0.85))
        for i in range(n):
            far.flat(k.dark, s, (x - 0.115, x + 0.115), (low + ELL / 2 * i, low + ELL / 2 * (i + 1)), d + 0.05, plain((MADDER * 1.1 if i % 2 else LINEN * 0.9)))
        for e, tone in ((u - wide / 2, ground * 0.7), (x, MADDER * 0.8)):
            h_ = Side(s.at(e, 0, 0), s.out, s.along * -1)
            for turn in (1, -1):
                panel(k.dark, [h_.at(d + a, v, 0.01 * turn) for a, v in ((-0.08, hem), (0.14, hem), (0.14, over), (-0.08, over))], h_.out * turn, plain(tone), 0.3)

    keep(h, simple)
    return True


# Gile Thorn carries hides and speaks softly.


def hide(k, h, clear, r, where=0.0):
    """The hide of a whole ox, laced into a frame of poles over the eaves: legs, neck and tail. He carried it home over his shoulders in the year that
    his wife died, and the one who was to have it has never asked."""
    s, p = h.side, h.parts[0]
    if p.roof[0] != "pent":
        print("no eaves to stand a frame on at", h.id)
        return False
    u, d, big = where * h.wide, p.top + 0.66, 1.66
    low, tall = max(h.eave + 0.16, clear + 0.45), 2.45
    at = lambda x, v, e=0.0: s.at(u + x * big, low + tall * v, d + 0.10 * (1 - v) + e)
    # Four poles, crossed at the corners and bound. Two go down past the eaves to the wall, and two stays back to the roof.
    poles = [((-1.05, -0.06), (-0.80, 1.10)), ((1.05, -0.06), (0.80, 1.10)), ((-1.18, 0.03), (1.18, 0.03)), ((-0.98, 1.0), (0.98, 1.0))]
    for i, (a, b) in enumerate(poles):
        k.pole(at(*a, -0.05 * (i % 2)), at(*b, -0.05 * (i % 2)), 0.050, OLD * r.uniform(0.62, 0.78), n=6, thin=0.85)
    for q in [(-1.035, 0.03), (1.035, 0.03), (0.825, 1.0), (-0.825, 1.0)]:
        k.lashing(at(*q, -0.01), UP + s.along * 0.3, 0.070, 0.12, base=HEMP * 1.4)
    steep, back = h.rise / (h.deep / 2), 1.9
    for way in (-1, 1):
        k.beam(at(way * 1.04, -0.03, -0.05), s.at(u + way * big * 1.04, max(h.eave - 0.55, clear + 0.02), p.top - 0.05), 0.09, 0.11, OLD * 0.52, chip=0)
        k.pole(at(way * 0.84, 0.90, -0.04), s.at(u + way * big * 0.84, h.eave + back * steep + 0.02, -back), 0.040, OLD * 0.5, n=5)
    # The hide has its neck up and the tail down. One half, and the other is its mirror.
    edge = [(0.0, 0.965), (0.17, 0.95), (0.22, 0.84), (0.42, 0.80), (0.74, 0.93), (0.84, 0.80), (0.60, 0.66), (0.62, 0.45), (0.66, 0.30), (0.95, 0.17), (0.88, 0.05), (0.52, 0.12), (0.26, 0.11), (0.06, 0.09), (0.0, 0.09)]
    white, brown = vec(0.400, 0.350, 0.265), vec(0.150, 0.066, 0.030)
    core = [(0.0, 0.84), (0.22, 0.80), (0.36, 0.64), (0.38, 0.45), (0.38, 0.28), (0.26, 0.20), (0.0, 0.20)]
    swell = lambda x, v: 0.02 + 0.07 * max(0.0, 1 - (abs(x) / 0.7) ** 2) * sin(pi * min(1.0, max(0.0, v)))
    spot = lambda q, way: at(q[0] * way, q[1], swell(*q))
    for way in (-1, 1):
        # The middle, and then the rim of it with the legs, in pieces that are flat enough.
        for a, b in zip(core, core[1:]):
            dye(k, white).face([at(0, 0.5, swell(0, 0.5)), spot(a, way), spot(b, way)], s.out, [(0, 0)] * 3)
        skirt = [((0.0, 0.965), (0.17, 0.95), (0.22, 0.84), (0.22, 0.80), (0.0, 0.84)), ((0.22, 0.84), (0.42, 0.80), (0.36, 0.64), (0.22, 0.80)), ((0.42, 0.80), (0.74, 0.93), (0.84, 0.80), (0.60, 0.66), (0.36, 0.64)),
                 ((0.60, 0.66), (0.62, 0.45), (0.38, 0.45), (0.36, 0.64)), ((0.62, 0.45), (0.66, 0.30), (0.38, 0.28), (0.38, 0.45)), ((0.66, 0.30), (0.95, 0.17), (0.88, 0.05), (0.52, 0.12), (0.38, 0.28)), ((0.52, 0.12), (0.26, 0.11), (0.26, 0.20), (0.38, 0.28)),
                 ((0.26, 0.11), (0.06, 0.09), (0.0, 0.09), (0.0, 0.20), (0.26, 0.20))]
        for i, ring in enumerate(skirt):
            dye(k, (brown if i in (0, 2, 5) else white) * (0.96 if i % 2 else 1.03)).face([spot(q, way) for q in ring], s.out, [(0, 0)] * len(ring))
    # Brown spots on the white, and the tail that hangs loose.
    for x, v, a, b, lean in ((-0.24, 0.62, 0.23, 0.13, 0.4), (0.30, 0.50, 0.17, 0.15, -0.3), (0.05, 0.33, 0.20, 0.075, 0.1), (-0.44, 0.36, 0.11, 0.09, 0.0), (0.10, 0.76, 0.13, 0.045, 0.3)):
        ring = [(x + a * cos(t) * (1 + 0.16 * sin(3 * t + x * 9)) + lean * b * sin(t), v + b * sin(t) * (1 + 0.16 * cos(2 * t + v * 7))) for t in np.linspace(0, 2 * pi, 11, endpoint=False)]
        dye(k, brown * r.uniform(0.95, 1.15)).face([at(*q, swell(*q) + 0.014) for q in ring], s.out, [(0, 0)] * 11)
    tail = [at(0.0, 0.13, 0.05), at(0.02, 0.02, 0.07), at(0.05, -0.06, 0.08)]
    sweep(k.dark, tail, [0.040, 0.030, 0.022], [plain(white * 0.95)] * 2, n=5)
    sweep(k.dark, [tail[-1], at(0.06, -0.12, 0.08), at(0.05, -0.17, 0.08)], [0.030, 0.055, 0.012], [plain(brown * 0.5)] * 2, n=5, caps=(False, True))
    # Laced to the poles all the way round.
    for way in (-1, 1):
        for q, e in (((0.17, 0.95), (0.30, 1.0)), ((0.74, 0.93), (0.845, 0.94)), ((0.74, 0.93), (0.72, 1.0)), ((0.84, 0.80), (0.870, 0.82)), ((0.61, 0.55), (0.930, 0.53)), ((0.66, 0.30), (0.985, 0.30)), ((0.95, 0.17), (1.010, 0.18)), ((0.88, 0.05), (0.90, 0.03)),
                     ((0.52, 0.12), (0.56, 0.03)), ((0.26, 0.11), (0.28, 0.03)), ((0.62, 0.45), (0.950, 0.42))):
            k.pole(spot(q, way), at(e[0] * way, e[1], 0.01), 0.014, plain(HEMP * 1.15), k.dark, 4, 1.0, ends=False, spread=0)

    def simple(k):
        for (x0, x1, v0, v1), tone in (((-0.58, 0.58, 0.22, 0.80), white * 0.9), ((-0.20, 0.20, 0.80, 0.96), brown), ((-0.86, -0.42, 0.66, 0.90), brown), ((0.42, 0.86, 0.66, 0.90), brown), ((-0.92, -0.40, 0.07, 0.26), brown), ((0.40, 0.92, 0.07, 0.26), brown), ((-0.45, 0.02, 0.50, 0.74), brown * 1.05)):
            far.flat(k.dark, s, (u + x0 * big, u + x1 * big), (low + tall * v0, low + tall * v1), d + 0.14 + (0.03 if tone is not None and x0 > -0.5 and v0 == 0.50 else 0.0), plain(tone))
        for a, b in poles:
            k.beam(at(*a), at(*b), 0.11, 0.05, OLD * 0.6, chip=0, ends=False)

    keep(h, simple)
    return float((tail[-1] - s.o) @ UP) - 0.30 > clear


# Rohese Pell sews, and has one arm that is good for little.


def wheel(k, h, clear, r, where=0.0):
    """A great painted wheel on the gable, with a basket in one end of the rope and a stone in the other that weighs as much. Whoever has the use of one arm
    alone can turn it with two fingers, and what she has sewn comes down to the street by itself."""
    s = h.side
    u, big = where * h.wide, 0.92
    p = h.parts[0]
    d = p.front + 0.42
    y = max(h.eave + 1.62, clear + 2.05)
    frame = s.frame(u, y, d)
    # Two arms of oak carry its axle, with a strut under each of them.
    for way in (-1, 1):
        k.beam(s.at(u + way * 0.16, y, p.front - 0.25), s.at(u + way * 0.16, y, d + 0.20), 0.11, 0.15, OLD * 0.60, chip=0)
    k.beam(s.at(u - 0.30, y - 0.17, d - 0.26), s.at(u + 0.30, y - 0.17, d - 0.26), 0.12, 0.14, OLD * 0.5, chip=0)
    k.pole(s.at(u, y, d - 0.36), s.at(u, y, d + 0.26), 0.055, plain(IRON * 1.4), k.dark, 7, 1.0, spread=0)
    n = 20
    turn = [2 * pi * i / n for i in range(n + 1)]
    at = lambda rad, t, e: frame.at(rad * cos(t), rad * sin(t), e)
    # The rim in red and white, with a groove for the rope, and eight spokes.
    for i, (a, b) in enumerate(zip(turn, turn[1:])):
        tone, mid = (MADDER * 1.15, LINEN)[i // 2 % 2], (a + b) / 2
        way = s.way(cos(mid), sin(mid), 0)
        for e, face in ((0.075, s.out), (-0.075, -s.out)):
            dye(k, tone * (1.0 if e > 0 else 0.7)).quad(at(big - 0.15, a, e), at(big - 0.15, b, e), at(big, b, e), at(big, a, e), normal=face)
        dye(k, tone * 0.72).quad(at(big, a, -0.075), at(big, b, -0.075), at(big, b, 0.075), at(big, a, 0.075), normal=way)
        dye(k, tone * 0.60).quad(at(big - 0.15, a, -0.075), at(big - 0.15, b, -0.075), at(big - 0.15, b, 0.075), at(big - 0.15, a, 0.075), normal=-way)
    for i in range(8):
        t = pi * i / 4 + 0.2
        k.beam(at(0.225, t, 0), at(big - 0.156, t, 0), 0.085, 0.075, plain(WELD * 1.15), m=k.dark, chip=0, up=s.out, ends=False, spread=0.04)
    k.lathe(dye(k, WOAD * 1.1), frame.on(0, 0, -0.10, pitch=90), [(0.0, 0.22), (0.15, 0.21), (0.17, 0.16), (0.17, 0.0), (0.0, 0.0)], n=10)
    # The rope goes over it, and down on both sides: the basket low, and the stone high.
    rope = [at(big + 0.02, t, 0) for t in np.linspace(pi, 0, 9)]
    low, high = clear + 0.06, y - 0.95
    left, right = s.at(u - big - 0.02, 0, d), s.at(u + big + 0.02, 0, d)
    k.rope([left + UP * (high + 0.62), *rope, right + UP * (low + 1.02)], 0.022, base=HEMP * 1.2, n=5)
    # The stone, with an iron ring.
    k.plain(k.cut, s.frame(u - big - 0.02, high, d), (-0.17, 0.17), (0.0, 0.44), (-0.15, 0.15), vec(0.62, 0.56, 0.48), skip="")
    for a, b in ((-0.10, 0.0), (0.10, 0.0)):
        k.pole(s.at(u - big - 0.02 + a, high + 0.42, d), s.at(u - big - 0.02, high + 0.62, d), 0.020, plain(IRON * 1.5), k.dark, 5, 1.0, ends=False, spread=0)
    # The basket, full of folded linen.
    f = s.frame(u + big + 0.02, low, d)
    for i, (r0, y0, r1, y1) in enumerate(((0.24, 0.0, 0.29, 0.13), (0.30, 0.13, 0.33, 0.26), (0.34, 0.26, 0.36, 0.38))):
        grain(k, vec(0.225, 0.150, 0.072) * (1.0 if i % 2 else 0.78))
        k.lathe(k.oak, f, [(r0, y0), (r1, y1)], 12)
    grain(k, vec(0.110, 0.072, 0.036)).face([f.at(0.24 * cos(t), 0.0, 0.24 * sin(t)) for t in np.linspace(0, 2 * pi, 12, endpoint=False)], -UP, [(0, 0)] * 12)
    for i, (tone, x, e) in enumerate(((LINEN, -0.12, 0.05), (MADDER * 1.1, 0.13, 0.0), (LINEN * 0.9, 0.0, -0.13), (WOAD * 1.2, 0.02, 0.15))):
        k.plain(k.dark, f.on(x, 0.30, e, turn=23 * i), (-0.15, 0.15), (0.0, 0.17 + 0.03 * (i % 2)), (-0.11, 0.11), plain(tone), skip="d", spread=0.03)
    for t in np.linspace(0, 2 * pi, 4, endpoint=False) + 0.6:
        k.pole(f.at(0.34 * cos(t), 0.37, 0.34 * sin(t)), f.at(0, 1.02, 0), 0.013, plain(HEMP), k.dark, 4, 1.0, ends=False, spread=0)

    def simple(k):
        ring = [(big * cos(2 * pi * i / 10), big * sin(2 * pi * i / 10)) for i in range(10)]
        for i, (a, b) in enumerate(zip(ring, [*ring[1:], ring[0]])):
            q = [s.at(u + a[0], y + a[1], d + 0.08), s.at(u + b[0], y + b[1], d + 0.08), s.at(u + b[0] * 0.80, y + b[1] * 0.80, d + 0.08), s.at(u + a[0] * 0.80, y + a[1] * 0.80, d + 0.08)]
            panel(k.dark, q, s.out, plain((MADDER if i % 2 else LINEN) * 0.95), 0.3)
        for t in (0.2, 0.2 + pi / 2):
            k.beam(s.at(u - big * 0.85 * cos(t), y - big * 0.85 * sin(t), d), s.at(u + big * 0.85 * cos(t), y + big * 0.85 * sin(t), d), 0.11, 0.08, plain(WELD * 0.9), m=k.dark, chip=0, up=s.out, ends=False, spread=0)
        k.plain(k.dark, s.frame(u - big, high, d), (-0.17, 0.17), (0.0, 0.44), (-0.15, 0.15), plain(vec(0.210, 0.175, 0.125)), skip="u", spread=0)
        k.plain(k.dark, s.frame(u + big, low, d), (-0.31, 0.31), (0.0, 0.46), (-0.31, 0.31), plain(vec(0.190, 0.135, 0.075)), skip="", spread=0)
        # From down the lane it is a thin thing that stands out from the wall.
        side = Side(s.at(u, 0, 0), s.out, s.along)
        for e in (1, -1):
            panel(k.dark, [side.at(a, v, 0.01 * e) for a, v in ((d - 0.09, y - big), (d + 0.09, y - big), (d + 0.09, y + big), (d - 0.09, y + big))], s.along * e, plain(MADDER * 0.8), 0.3)

    keep(h, simple)
    return low + 0.05 > clear


# A dealer in cloth, across from a store.

SHADES = [
    vec(0.400, 0.380, 0.325), vec(0.370, 0.300, 0.130), vec(0.360, 0.225, 0.050), vec(0.330, 0.125, 0.040), vec(0.265, 0.060, 0.040), vec(0.170, 0.036, 0.052), vec(0.115, 0.050, 0.100),
    vec(0.060, 0.068, 0.160), vec(0.055, 0.120, 0.215), vec(0.060, 0.150, 0.150), vec(0.080, 0.140, 0.060), vec(0.160, 0.165, 0.055), vec(0.165, 0.110, 0.062), vec(0.085, 0.058, 0.042), vec(0.028, 0.026, 0.028),
]


def shades(k, h, clear, r):
    """Every colour that one can have cloth in, from white to black, one in each field between the posts of the house. Whoever wants to order stands in the
    street and points."""
    s, fields = h.side, []
    for p in h.parts:
        for n in sorted(p.feet):
            if n not in p.timbers:
                continue
            studs, braces, mid = p.timbers[n]
            head = p.feet[n + 1] if n + 1 in p.feet else h.eave - 0.2
            foot, d = p.feet[n] + 0.26, p.outs[n] - 0.022
            tall = sorted(u for u, lo, hi in studs if hi - lo > 1.4)
            for a, b in zip(tall, tall[1:]):
                panes = [(f, f + t) for u, f, _, t, e, _ in h.panes if a < u < b and foot - 0.3 < f < head]
                # Under and over a window there is a field as well.
                for low, high in ((foot, min(f for f, _ in panes) - 0.17), (max(t for _, t in panes) + 0.17, head - 0.22)) if panes else ((foot, head - 0.22),):
                    if b - a > 0.34 and high - low > 0.26:
                        fields.append((a + 0.085, b - 0.085, low, high, d, [q for q in braces if min(q[0], q[2]) < b and max(q[0], q[2]) > a], mid))
    if len(fields) < 8:
        print("only", len(fields), "fields for the cloth")
        return False
    # In the order of the dyer, from one end of the wall to the other and storey by storey.
    for i, (a, b, low, high, d, _, _) in enumerate(fields):
        at = i * (len(SHADES) - 1) / max(1, len(fields) - 1)
        tone = SHADES[int(at)] + (SHADES[min(int(at) + 1, len(SHADES) - 1)] - SHADES[int(at)]) * (at % 1)
        cols = max(2, round((b - a) / 0.26))
        for c in range(cols):
            x0, x1 = a + (b - a) * c / cols, a + (b - a) * (c + 1) / cols
            hang = lambda e: low + 0.04 + 0.03 * sin(2.3 * e + i)
            ring = [(x0, hang(c)), (x1, hang(c + 1)), (x1, high), (x0, high)]
            # Every second strip lies in the fold.
            dye(k, tone * (0.84 if c % 2 else 1.04)).face([s.at(x, v, d + (0.0 if c % 2 == (e > 1) else 0.018)) for e, (x, v) in zip((0, 2, 2, 0), ring)], s.out, [(0, 0)] * 4, probes=[s.at(x, v, d + 0.30) for x, v in ring])
        h.shut = getattr(h, "shut", []) + [((a + b) / 2, b - a, low, high - low, d + 0.06, tone * 0.95)]
    return True


# Osanne Rasp is sixteen, and has a tooth.


def toothache(k, h, clear, r):
    """The house has a cloth round its head: from under the jaw up over the cheek and the eaves, and the knot on top with its two ears. She has had
    toothache since the autumn, and tied it on when her father was out. The swollen cheek is the bay, and that was there before."""
    s = h.side
    if not h.bay or h.parts[0].roof[0] != "pent":
        print("no cheek at", h.id)
        return False
    c, half, deep, low, head, wall, *_ = h.bay[0]
    _, _, _, eaves, high, back, out, _ = h.parts[0].roof
    wide, face = 0.98, wall + deep
    white = lambda share: np.minimum(LINEN * share / yard.CANVAS, far.BRIGHT)
    # Nobody looks out of the window under it.
    h.panes[:] = [q for q in h.panes if not (abs(q[0] - c) < wide / 2 + 0.05 and low < q[1] < head)]
    roof = lambda d: eaves + (high - eaves) * (out - d) / (out - back)
    knot = (0.62, roof(0.62) + 0.22)
    # Its line from the side, as (how far out, how high): under the jaw, up before the bay, over the small roof and the eaves, and down behind the knot.
    line = [(wall - 0.35, low - 0.035), (face - 0.12, low - 0.045), (face + 0.12, low + 0.06), (face + 0.19, low + 0.75), (face + 0.17, head - 0.62), (face + 0.32, head - 0.50),
            (max(out + 0.10, face * 0.5 + out * 0.5), (head + eaves) / 2 + 0.02), (out + 0.04, roof(out) + 0.11), knot, (back - 0.05, high + 0.13)]
    folds = ((-0.5, -0.17, 0.0, 0.045), (-0.17, 0.15, 0.045, 0.02), (0.15, 0.5, 0.02, 0.0))
    for j, ((d0, y0), (d1, y1)) in enumerate(zip(line, line[1:])):
        way = s.way(0, d0 - d1, y1 - y0) if y1 != y0 else -UP
        way = unit(way) if d1 < d0 or y1 > y0 else unit(-way)
        way = -UP if j == 0 else way
        # Drawn together towards the knot.
        w0, w1 = (wide * (0.42 if line[e] == knot else 0.75 if abs(e - 8) == 1 else 1.0) for e in (j, j + 1))
        for i, (a, b, la, lb) in enumerate(folds):
            q = [s.at(c + a * w0, y0, d0) + way * la, s.at(c + b * w0, y0, d0) + way * lb, s.at(c + b * w1, y1, d1) + way * lb, s.at(c + a * w1, y1, d1) + way * la]
            k.cloth.brush, k.cloth.shift = white((0.62 if j == 0 else 1.0) * (1.04, 0.86, 0.98)[i] * r.uniform(0.97, 1.03)), np.zeros(2)
            k.cloth.face(q, way, [(0, 0), (0.25, 0), (0.25, 0.5), (0, 0.5)], probes=[e + way * 0.25 for e in q])
        for e, side in ((-1, -0.5), (1, 0.5)):
            q = [s.at(c + side * w0, y0, d0), s.at(c + side * w1, y1, d1), s.at(c + side * w1, y1, d1) - way * 0.09, s.at(c + side * w0, y0, d0) - way * 0.09]
            k.cloth.brush = white(0.80)
            k.cloth.face(q, s.along * e, [(0, 0), (0.5, 0), (0.5, 0.1), (0, 0.1)], probes=[g + s.along * e * 0.2 for g in q])
    # The knot, and its two ears against the sky.
    top = s.at(c, knot[1] + 0.06, knot[0])
    sweep(k.cloth, [top - s.along * 0.30, top - s.along * 0.13 + UP * 0.05, top + s.along * 0.13 + UP * 0.05, top + s.along * 0.30], [(0.10, 0.10), (0.24, 0.22), (0.24, 0.22), (0.10, 0.10)], [white(0.92), white(1.04), white(0.96)], n=9, caps=(True, True))
    ears = []
    for way, lean, long in ((-1, 0.55, 1.25), (1, 1.05, 1.05)):
        side = unit(s.way(way * lean, 1.0, 0.18))
        across = unit(np.cross(side, s.out))
        bend = lambda t, side=side, way=way, long=long: top + UP * 0.05 + side * long * t + s.way(way, -0.7, 0.2) * 0.26 * t ** 2
        rows = [(0.0, 0.08), (0.30, 0.27), (0.68, 0.32), (1.0, 0.07)]
        ears.append((bend, across, rows))
        for turn in (1, -1):
            for (t0, w0), (t1, w1) in zip(rows, rows[1:]):
                for e in (-1, 1):
                    q = [bend(t0) + s.out * 0.06, bend(t1) + s.out * 0.06, bend(t1) + across * e * w1, bend(t0) + across * e * w0]
                    k.cloth.brush = white((1.05 if e < 0 else 0.86) * (1.0 if turn > 0 else 0.85))
                    k.cloth.face([g + s.out * 0.006 * turn for g in q], s.out * turn + across * e * 0.3, [(0, 0), (0, 0.4), (0.25, 0.4), (0.25, 0)], probes=[g + s.out * 0.2 * turn for g in q])

    def simple(k):
        for (d0, y0), (d1, y1) in ((line[2], line[4]), (line[5], line[7]), (line[7], line[8])):
            way = unit(s.way(0, d0 - d1, y1 - y0))
            way = way if way @ s.out > 0 else -way
            panel(k.dark, [s.at(c + x * wide / 2, y, d) + way * 0.04 for x, y, d in ((-1, y0, d0), (1, y0, d0), (1, y1, d1), (-1, y1, d1))], way, plain(LINEN * 0.92), 0.3)
        for bend, across, rows in ears:
            for turn in (1, -1):
                panel(k.dark, [bend(0.0), bend(0.6) + across * 0.28, bend(1.0), bend(0.6) - across * 0.28], s.out * turn, plain(LINEN * 0.95), 0.3)

    keep(h, simple)
    return low - 0.05 > clear


HUNG.update(graves=graves, dial=dial, hands=hands, basket=basket, pike=pike, ell=ell, hide=hide, wheel=wheel, shades=shades, toothache=toothache, blinds=lambda k, h, clear, r: True)
