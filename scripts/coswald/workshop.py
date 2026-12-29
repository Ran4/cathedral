"""The great open workshop: two floors of oak under a tiled roof, with the scaffolds behind it.

Its frame has the near corner of the yard at (0, 0, 0). X runs along the gable, away from the
tracing floor, and Z comes out of the gable, so the long side goes back to z = -LONG.
"""
from math import cos, hypot, pi, sin

import numpy as np

from kit import UP, noise, unit, vec

WIDE, LONG = 13.5, 18.0
POSTS_X = (0.18, 4.5, 9.25, 13.32)
POSTS_Z = (-0.18, -4.5, -9.0, -13.5, -17.82)
FLOOR = 3.55
PLATE = 7.45
RIDGE = 12.7
SLOPE = 0.755
EAVES, VERGE = 1.15, 0.85
GALLERY = 1.25
# The room of stone at the back of the ground floor. It is shut.
STORE = ((4.35, 13.4), (-17.9, -9.0))

OAK = vec(0.98, 0.95, 0.90)
OLD = vec(0.90, 0.87, 0.82)
DARK = vec(0.62, 0.56, 0.50)
# Boards that the sun and the rain have had for forty years.
SILVER = vec(3.10, 2.92, 2.62)
PALE = vec(0.74, 0.71, 0.655)
SOOTY = vec(0.44, 0.42, 0.39)
# Hemp that has hung in the weather. It lies on the pale linen of the city, so it is much darker than it looks.
HEMP = vec(0.27, 0.205, 0.14)
HOLE = vec(0.05, 0.045, 0.04)


def roof(x):
    """The height of the tiles at a distance along the gable, before the ridge sags."""
    return RIDGE - SLOPE * abs(x - WIDE / 2)


def build(k, f):
    ground_floor(k, f)
    loft(k, f)
    gable(k, f)
    tiles(k, f)
    work_below(k, f)
    work_above(k, f)
    scaffolds(k, f)
    trial_window(k, f)


def ground_floor(k, f):
    r = k.r
    for i, x in enumerate(POSTS_X):
        for j, z in enumerate(POSTS_Z):
            if 1 <= i <= 2 and j >= 3 or (i == 3 and j >= 3) or (i >= 1 and j == 4):
                continue
            inner = 0 < i < 3 and 0 < j < 4
            w = 0.36 if not inner else 0.33
            k.block(f, (x - 0.33, x + 0.33), (-0.4, 0.27 + r.uniform(-0.04, 0.05)), (z - 0.33, z + 0.33), PALE * 0.8, 0.03)
            k.post(f, x, z, (0.24, 2.95), w, OLD, lean=0.03, chip=0.03, cut=1.4)
            k.solid(f, (x - 0.24, x + 0.24), (z - 0.24, z + 0.24), (-0.4, 3.0))
            # Knees up to the beams, above whatever passes under them.
            for dx, dz in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if not (-0.1 < x + dx * 0.7 < WIDE + 0.1 and -LONG < z + dz * 0.7 < 0.8):
                    continue
                k.beam(f.at(x + dx * 0.12, 2.18, z + dz * 0.12), f.at(x + dx * 0.80, 2.98, z + dz * 0.80), 0.15, 0.17, OLD, chip=0.012)
    # The great beams across, then those along, that carry the gallery too.
    for z in POSTS_Z:
        k.beam(f.at(-0.75, 3.05, z), f.at(WIDE + 0.55, 3.05 + r.uniform(-0.02, 0.02), z), 0.34, 0.34, OLD, chip=0.03, cut=1.5)
    for x in np.arange(0.18, WIDE, 1.095):
        big = min(abs(x - p) for p in POSTS_X) < 0.2
        end = GALLERY + r.uniform(0.02, 0.22)
        k.beam(f.at(x, 3.35, -17.9), f.at(x, 3.35, end), 0.24 if big else 0.15, 0.26 if big else 0.2, OLD, chip=0.015, cut=1.6)
    for x in (*POSTS_X[:2], *POSTS_X[2:]):
        k.beam(f.at(x, 2.05, 0.02), f.at(x, 3.22, GALLERY - 0.12), 0.17, 0.18, OLD, chip=0.015)
    # The floor. Its boards run out over the gallery, no two of them equally far.
    x = -0.5
    while x < WIDE + 0.55:
        w = min(r.uniform(0.2, 0.31), WIDE + 0.55 - x + 0.01)
        out = GALLERY + r.uniform(-0.05, 0.12)
        k.tint(k.oak, OLD * 0.95, 0.16)
        cuts = [-17.95, *np.arange(-16.5, out - 0.4, 1.5), out]
        for a, b in zip(cuts, cuts[1:]):
            # Below they meet. Through the gaps one saw the sky from the yard, as rows of white dots that flickered.
            for y, way, gap in ((FLOOR, UP, 0.005), (FLOOR - 0.05, -UP, -0.001)):
                k.oak.quad(f.at(x + gap, y, a), f.at(x + w - gap, y, a), f.at(x + w - gap, y, b), f.at(x + gap, y, b), normal=way)
        k.oak.quad(f.at(x + 0.005, FLOOR - 0.05, out), f.at(x + w - 0.005, FLOOR - 0.05, out), f.at(x + w - 0.005, FLOOR, out), f.at(x + 0.005, FLOOR, out), normal=f.z)
        x += w
    for x, way in ((-0.5, -1), (WIDE + 0.55, 1)):
        k.beam(f.at(x, FLOOR - 0.08, -17.95), f.at(x, FLOOR - 0.08, GALLERY), 0.07, 0.2, OLD, chip=0.01, cut=1.6)
    k.solid(f, (-0.5, WIDE + 0.55), (-17.95, GALLERY + 0.05), (2.88, FLOOR))
    store(k, f)


def store(k, f):
    """Walls of old stone. What is worth anything is locked in here."""
    (x0, x1), (z0, z1) = STORE
    r = k.r
    k.solid(f, STORE[0], STORE[1], (-0.4, 2.9))
    runs = (
        (f.on(x0, 0, z0, turn=-90), z1 - z0, (5.6, 6.7)),
        (f.on(x0, 0, z1), x1 - x0, (1.1, 2.3)),
        (f.on(x1, 0, z1, turn=90), z1 - z0, None),
        (f.on(x1, 0, z0, turn=180), x1 - x0, None),
    )
    for w, long, door in runs:
        y, odd = -0.35, False
        while y < 2.86:
            high = min(r.uniform(0.26, 0.40), 2.92 - y)
            if 2.92 - y - high < 0.12:
                high = 2.92 - y
            a = -r.uniform(0, 0.5)
            while a < long:
                b = a + r.uniform(0.42, 0.95)
                lo, hi = max(a, 0), min(b, long)
                if long - hi < 0.2:
                    hi = b = long
                a = b
                if hi - lo < 0.04:
                    continue
                spans = [(lo, hi)]
                if door and y + high > 0 and y < 2.1:
                    spans = [s for s in ((lo, min(hi, door[0])), (max(lo, door[1]), hi)) if s[1] - s[0] > 0.05]
                out = r.uniform(-0.012, 0.022)
                shade = SOOTY * (1.15 if y > 1.6 else 1.0)
                for s in spans:
                    k.tint(k.stone, shade, 0.2)
                    c = 0.012
                    k.stone.quad(w.at(s[0] + c, y + c, out), w.at(s[1] - c, y + c, out), w.at(s[1] - c, y + high - c, out), w.at(s[0] + c, y + high - c, out), normal=w.z)
            y += high
        k.tint(k.stone, SOOTY * 0.45, 0.0)
        for a in np.arange(0, long - 0.1, 1.5):
            for b in (-0.4, 1.25):
                k.stone.quad(w.at(a, b, -0.03), w.at(min(a + 1.5, long), b, -0.03), w.at(min(a + 1.5, long), b + 1.68, -0.03), w.at(a, b + 1.68, -0.03), normal=w.z)
        if door:
            a, b = door
            n = 5
            for i in range(n):
                s, t = a + (b - a) * i / n, a + (b - a) * (i + 1) / n
                k.plain(k.oak, w, (s + 0.006, t - 0.006), (0.02, 2.05), (-0.02, 0.0), OLD * 0.8, "db")
            for y in (0.4, 1.65):
                k.plain(k.iron, w, (a + 0.04, b - 0.2), (y, y + 0.05), (0.0, 0.012), (1.4, 1.1, 1.0), "b")
            for s in (a, b):
                k.beam(w.at(s, 0, 0.03), w.at(s, 2.12, 0.03), 0.16, 0.14, OLD, up=w.z, chip=0.012)
            k.beam(w.at(a - 0.2, 2.17, 0.03), w.at(b + 0.2, 2.17, 0.03), 0.16, 0.2, OLD, chip=0.012)


def loft(k, f):
    r = k.r
    for i, x in enumerate(POSTS_X):
        for j, z in enumerate(POSTS_Z):
            if 0 < i < 3 and 0 < j < 4 and j != 2:
                continue
            k.post(f, x, z, (FLOOR - 0.2, PLATE - 0.3), 0.29, OLD, lean=0.03, chip=0.022, cut=1.4)
            for dx, dz in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if -0.1 < x + dx * 0.9 < WIDE + 0.1 and -LONG < z + dz * 0.9 < 0.1:
                    k.beam(f.at(x + dx * 0.1, 6.12, z + dz * 0.1), f.at(x + dx * 0.95, 7.12, z + dz * 0.95), 0.14, 0.16, OLD, chip=0.01)
    for z in POSTS_Z:
        k.beam(f.at(-0.45, 7.28, z), f.at(WIDE + 0.45, 7.28, z), 0.28, 0.34, OLD, chip=0.022, cut=1.5)
    for x in (POSTS_X[0], POSTS_X[3]):
        k.beam(f.at(x, PLATE + 0.02, -18.3), f.at(x, PLATE + 0.02, 0.5), 0.28, 0.26, OLD, chip=0.02, cut=1.5)
    rail(k, f)
    shut_sides(k, f)
    # Trusses: rafters, a collar and a king post over every beam but the first, which has the boards.
    for z in POSTS_Z[1:]:
        for side in (0, 1):
            x = lambda u: u if side == 0 else WIDE - u
            k.beam(f.at(x(0.2), roof(0.2) - 0.28, z), f.at(x(WIDE / 2), RIDGE - 0.3, z), 0.18, 0.24, OLD, chip=0.012, cut=1.6)
        k.beam(f.at(2.9, 9.55, z), f.at(WIDE - 2.9, 9.55, z), 0.17, 0.2, OLD, chip=0.012)
        k.beam(f.at(WIDE / 2, 7.4, z), f.at(WIDE / 2, RIDGE - 0.4, z), 0.2, 0.2, OLD, up=f.z, chip=0.012)


def rail(k, f):
    """The breast rail along the yard, with stones on its ledge and cloths hung over it to dry."""
    r = k.r
    x = POSTS_X[0]
    for j, (z0, z1) in enumerate(zip(POSTS_Z[1:], POSTS_Z)):
        a, b = z0 + 0.14, z1 - 0.14
        if j == 3:
            # Shut with boards but for a hatch.
            z = a
            while z < b - 0.02:
                w = min(r.uniform(0.2, 0.3), b - z)
                spans = [(FLOOR, 7.15)] if not a + 1.5 < z + w / 2 < a + 2.7 else [(FLOOR, 4.6), (6.0, 7.15)]
                for lo, hi in spans:
                    k.plain(k.oak, f, (x - 0.02, x + 0.02 + r.uniform(0, 0.012)), (lo, hi), (z + 0.004, z + w - 0.004), OLD, "du")
                z += w
            k.beam(f.at(x - 0.05, 4.58, a + 1.4), f.at(x - 0.05, 4.58, a + 2.8), 0.12, 0.1, OLD, chip=0.01)
            k.beam(f.at(x - 0.05, 6.03, a + 1.4), f.at(x - 0.05, 6.03, a + 2.8), 0.12, 0.1, OLD, chip=0.01)
            continue
        y = FLOOR + 0.06
        while y < 4.42:
            h = r.uniform(0.2, 0.27)
            k.plain(k.oak, f, (x - 0.05, x - 0.015), (y, y + h - r.uniform(0.012, 0.05)), (a - 0.1, b + 0.1), OLD, "")
            y += h
        k.beam(f.at(x, 4.56, a), f.at(x, 4.56, b), 0.24, 0.09, OLD, chip=0.012, cut=1.3)
        for z in np.linspace(a, b, 4)[1:-1]:
            k.beam(f.at(x, FLOOR, z), f.at(x, 4.5, z), 0.09, 0.09, OLD, up=f.z, chip=0.008)
    # The ledge outside it, on brackets.
    k.beam(f.at(-0.3, FLOOR + 0.03, -13.4), f.at(-0.3, FLOOR + 0.03, GALLERY), 0.5, 0.06, OLD, chip=0.01, cut=1.5)
    for z, n in ((-3.4, 3), (-7.6, 2), (-11.3, 4)):
        at = z
        for _ in range(n):
            w = r.uniform(0.28, 0.46)
            k.block(f.on(-0.28, FLOOR + 0.06, at, turn=r.uniform(-8, 8)), (-0.16, 0.16), (0, r.uniform(0.2, 0.34)), (0, w), PALE, 0.012)
            at -= w + r.uniform(0.04, 0.2)
    for z, wide, long, tone in ((-1.5, 0.9, 0.75, (0.62, 0.55, 0.44)), (-6.3, 1.2, 0.62, (0.42, 0.38, 0.36)), (-10.4, 0.8, 0.85, (0.70, 0.62, 0.50))):
        cloth(k, f, (x - 0.13, 4.62, z), (0, 0, 1), wide, long, tone)


def cloth(k, f, at, along, wide, long, tone, n=6, rows=4):
    """A cloth over a rail, down on the outside."""
    k.tint(k.cloth, tone, 0.08)
    a = vec(*along)
    across = np.cross(a, UP)
    across = across if across @ vec(1, 0, 0) <= 0 else -across
    p = {}
    for i in range(n + 1):
        for j in range(rows + 1):
            t = j / rows
            fold = 0.05 * sin(i * 2.1 + at[2]) * t + 0.02 * sin(i * 4.3 + j)
            drop = long * t * (1 + 0.10 * sin(i * 1.3 + at[2] * 3))
            p[i, j] = vec(*at) + a * (i / n - 0.5) * wide * (1 - 0.06 * t) + across * (0.02 + fold * 0.8) - UP * drop
    for i in range(n):
        for j in range(rows):
            k.cloth.quad(*(f.at(*p[c]) for c in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))))


def shut_sides(k, f):
    """The far side and the back are boarded, with a few small lights."""
    r = k.r
    x = POSTS_X[3]
    lights = ((-7.4, -6.5), (-11.9, -11.0), (-16.0, -15.1))
    z = -17.7
    while z < -4.6:
        w = min(r.uniform(0.2, 0.31), -4.5 - z)
        hole = any(a < z + w / 2 < b for a, b in lights)
        for lo, hi in ((FLOOR, 4.9), (6.0, 7.2)) if hole else ((FLOOR, 7.2),):
            k.plain(k.oak, f, (x - 0.03, x + 0.03 + r.uniform(0, 0.015)), (lo, hi), (z + 0.004, z + w - 0.004), OLD, "du")
        z += w
    for a, b in lights:
        for y in (4.87, 6.03):
            k.beam(f.at(x + 0.03, y, a - 0.1), f.at(x + 0.03, y, b + 0.1), 0.13, 0.1, OLD, chip=0.01)
        k.beam(f.at(x, 4.9, (a + b) / 2), f.at(x, 6.0, (a + b) / 2), 0.05, 0.05, OLD, up=f.z, chip=0)
    # A rail across the open bay in front, where the scaffold is fed.
    for y in (4.05, 4.55):
        k.beam(f.at(x, y, -4.4), f.at(x, y, -0.3), 0.07, 0.12, OLD, chip=0.01, cut=1.4)
    z = POSTS_Z[4]
    x = 0.3
    while x < WIDE - 0.2:
        w = min(r.uniform(0.2, 0.32), WIDE - 0.15 - x)
        top = roof(x + w / 2) - 0.32
        hole = 6.0 < x + w / 2 < 7.5
        # They go down past the edge of the floor, or there is a line of sky under them.
        for lo, hi in ((FLOOR - 0.12, 8.6), (10.2, top)) if hole else ((FLOOR - 0.12, top),):
            k.plain(k.oak, f, (x + 0.004, x + w - 0.004), (lo, hi), (z - 0.18 - r.uniform(0, 0.015), z - 0.14), OLD, "du")
        x += w
    for y in (8.57, 10.2):
        k.beam(f.at(5.8, y, z - 0.2), f.at(7.7, y, z - 0.2), 0.12, 0.14, OLD, chip=0.01)


def gable(k, f):
    """Boards upright from the beam to the tiles, two pairs of lights, and a hatch under a hood."""
    r = k.r
    z = 0.10
    lights = [(5.35, 6.35, 9.75, 11.0), (7.15, 8.15, 9.75, 11.0)]
    bay = (4.75, 8.75, 7.62, 9.0)
    x = -0.35
    while x < WIDE + 0.35:
        w = min(r.uniform(0.20, 0.31), WIDE + 0.36 - x)
        mid = x + w / 2
        spans = [(7.18 + r.uniform(-0.09, 0.03), roof(mid) - 0.16)]
        for a, b, lo, hi in (*lights, bay):
            if a < mid < b:
                spans = [q for s in spans for q in ((s[0], min(s[1], lo)), (max(s[0], hi), s[1])) if q[1] - q[0] > 0.05]
        out = z + r.uniform(0, 0.018)
        for lo, hi in spans:
            tone = SILVER * r.uniform(0.82, 1.1)
            k.tint(k.oak, tone, 0.08)
            cuts = np.linspace(lo, hi, max(1, round((hi - lo) / 1.5)) + 1)
            for y0, y1 in zip(cuts, cuts[1:]):
                top = lambda q, y: min(y, roof(q) - 0.14) if y == hi else y
                k.oak.quad(f.at(x + 0.005, y0, out), f.at(x + w - 0.005, y0, out), f.at(x + w - 0.005, top(x + w, y1), out), f.at(x + 0.005, top(x, y1), out), normal=f.z)
                k.oak.quad(f.at(x + 0.005, y0, out - 0.05), f.at(x + w - 0.005, y0, out - 0.05), f.at(x + w - 0.005, y1, out - 0.05), f.at(x + 0.005, y1, out - 0.05), normal=-f.z)
            for e, way in ((x + 0.005, -1), (x + w - 0.005, 1)):
                k.oak.quad(f.at(e, lo, out - 0.05), f.at(e, lo, out), f.at(e, hi, out), f.at(e, hi, out - 0.05), normal=f.x * way)
            # A cover strip on the joint.
            if hi - lo > 0.6:
                k.beam(f.at(x, lo + 0.02, out + 0.012), f.at(x, min(hi, roof(x) - 0.2), out + 0.012), 0.055, 0.03, tone * 0.92, up=f.z, chip=0, ends=False)
        x += w
    # The frame that the boards hang on shows between them.
    for y in (7.30, 9.35):
        half = WIDE / 2 if y < 8 else (RIDGE - y) / SLOPE - 0.15
        k.beam(f.at(WIDE / 2 - half - (0.35 if y < 8 else 0), y, z + 0.07), f.at(WIDE / 2 + half + (0.35 if y < 8 else 0), y, z + 0.07), 0.14, 0.26 if y < 8 else 0.17, OLD, chip=0.018, cut=1.5)
    for x in (2.55, WIDE - 2.55):
        k.beam(f.at(x, 7.4, z + 0.06), f.at(x, roof(x) - 0.2, z + 0.06), 0.18, 0.10, OLD, up=f.z, chip=0.014)
    for s in (0, 1):
        q = lambda u: u if s == 0 else WIDE - u
        k.beam(f.at(q(2.6), 7.45, z + 0.05), f.at(q(4.55), 9.25, z + 0.05), 0.16, 0.09, OLD, up=f.z, chip=0.014)
    for a, b, lo, hi in lights:
        for (x0, y0), (x1, y1) in (((a, lo), (b, lo)), ((a, hi), (b, hi)), ((a, lo), (a, hi)), ((b, lo), (b, hi))):
            k.beam(f.at(x0, y0, z + 0.05), f.at(x1, y1, z + 0.05), 0.12, 0.13, OLD, up=f.z, chip=0.012)
        k.beam(f.at((a + b) / 2, lo, z + 0.02), f.at((a + b) / 2, hi, z + 0.02), 0.07, 0.07, OLD, up=f.z, chip=0.006)
        for y in (lo + 0.42, lo + 0.84):
            k.beam(f.at(a, y, z), f.at(b, y, z), 0.03, 0.035, OLD, chip=0)
        k.tint(k.oak, HOLE * 1.6, 0.0)
        k.oak.quad(f.at(a, lo, z - 0.06), f.at(b, lo, z - 0.06), f.at(b, hi, z - 0.06), f.at(a, hi, z - 0.06), normal=f.z)
    hood(k, f, bay, z)
    # The verge: a board under the tiles and the ends of the purlins.
    for s in (0, 1):
        q = lambda u: u if s == 0 else WIDE - u
        for at in (VERGE - 0.05, -18.75):
            k.beam(f.at(q(-EAVES), roof(-EAVES) - 0.13, at), f.at(q(WIDE / 2), RIDGE - 0.15, at), 0.05, 0.27, OLD, up=f.way(SLOPE if s else -SLOPE, 1, 0), chip=0.008, cut=1.5)
        for u in (0.25, 2.5, 4.7):
            k.beam(f.at(q(u), roof(u) - 0.30, -18.8), f.at(q(u), roof(u) - 0.30, VERGE + 0.12), 0.2, 0.2, OLD, up=f.way(SLOPE if s else -SLOPE, 1, 0), chip=0.014, cut=1.8)
    k.beam(f.at(WIDE / 2, RIDGE - 0.34, -18.8), f.at(WIDE / 2, RIDGE - 0.34, VERGE + 0.5), 0.2, 0.26, OLD, chip=0.014, cut=1.8)
    # A wheel under the end of the ridge beam, and its rope down to the gallery.
    k.pulley(f.on(WIDE / 2, RIDGE - 0.55, VERGE + 0.38, turn=90), 0.17)
    top = f.at(WIDE / 2, RIDGE - 0.8, VERGE + 0.38)
    k.rope([top + f.z * 0.14, f.at(WIDE / 2, 4.9, VERGE + 0.52)], 0.016)
    k.rope([top - f.z * 0.14, f.at(WIDE / 2 + 0.05, 5.6, VERGE + 0.24), f.at(POSTS_X[2] - 0.1, FLOOR + 1.1, 0.1)], 0.016)
    k.pole(f.at(WIDE / 2, 4.92, VERGE + 0.52), f.at(WIDE / 2, 4.66, VERGE + 0.52), 0.02, (1.5, 1.3, 1.1), k.iron, 6)


def hood(k, f, bay, z):
    """The hatch where work goes in and out: a bay on brackets, under a roof of its own."""
    a, b, lo, hi = bay
    out = z + 0.62
    r = k.r
    k.beam(f.at(a - 0.15, lo, out), f.at(b + 0.15, lo, out), 0.18, 0.2, OLD, chip=0.014, cut=1.4)
    k.beam(f.at(a - 0.15, hi - 0.08, out), f.at(b + 0.15, hi - 0.08, out), 0.16, 0.16, OLD, chip=0.014, cut=1.4)
    marks = np.linspace(a, b, 5)
    for x in marks:
        k.beam(f.at(x, lo, out), f.at(x, hi, out), 0.13, 0.13, OLD, up=f.z, chip=0.012)
        k.beam(f.at(x, 6.95, z + 0.1), f.at(x, lo - 0.02, out - 0.03), 0.12, 0.14, OLD, chip=0.01)
    for x in (a, b):
        k.plain(k.oak, f, (x - 0.03, x + 0.03), (lo, hi), (z, out), OLD, "")
    k.plain(k.oak, f, (a, b), (lo - 0.05, lo + 0.02), (z - 0.05, out), OLD, "")
    for x0, x1 in zip(marks, marks[1:]):
        k.plain(k.oak, f, (x0, x1), (lo + 0.1, lo + 0.42), (out - 0.03, out), OLD * r.uniform(0.85, 1.05), "")
    k.tint(k.oak, HOLE, 0.0)
    k.oak.quad(f.at(a, lo, z - 0.04), f.at(b, lo, z - 0.04), f.at(b, hi, z - 0.04), f.at(a, hi, z - 0.04), normal=f.z)
    # Its tiles, five courses.
    y0, y1, z0, z1 = hi + 0.42, hi - 0.08, z + 0.05, out + 0.42
    slab(k, f, (a - 0.35, b + 0.35), (y0, z0), (y1, z1), 5, base=(0.95, 0.93, 0.9))
    for x in np.linspace(a - 0.2, b + 0.2, 6):
        k.beam(f.at(x, y0 - 0.12, z0), f.at(x, y1 - 0.10, z1 - 0.05), 0.09, 0.1, OLD, chip=0)
    for x in (a + 0.1, b - 0.1):
        k.beam(f.at(x, lo + 0.75, out), f.at(x, y1 - 0.02, z1 - 0.12), 0.09, 0.1, OLD, chip=0)


def slab(k, f, x, top, foot, rows, base=(0.78, 0.86, 0.84), sag=0.0, wide=0.65, seed=3, m=None, under=True):
    """Courses of tiles on a slope from `top` to `foot`, both (y, z). Each lies over the next one down."""
    m = m or k.tile
    r = k.r
    n = max(2, round((x[1] - x[0]) / wide))
    us = np.linspace(x[0], x[1], n + 1)
    (y0, z0), (y1, z1) = top, foot
    run = hypot(y1 - y0, z1 - z0)
    down = (y1 - y0) / run, (z1 - z0) / run
    up = (abs(z1 - z0) / run, -(y1 - y0) / run * np.sign(z1 - z0))
    lift = 0.05
    for i in range(rows):
        s0, s1 = run * i / rows - (0.05 if i else 0), run * (i + 1) / rows
        m.shift = np.array([r.uniform(0, 1), 0.0])
        old = r.integers(0, 4) / 4
        jit = r.uniform(-0.013, 0.013, n + 1)
        hang = r.uniform(-0.02, 0.02, n + 1)
        for j in range(n):
            shade = 1 + 0.16 * float(noise([(us[j] / 1.4, i / 2.6, seed)], seed)[0]) + r.uniform(-0.05, 0.05)
            m.brush = np.asarray(base, float) * shade
            q = []
            for u, d, e in ((j, s0, 0), (j + 1, s0, 0), (j + 1, s1, 1), (j, s1, 1)):
                t = us[u]
                dip = sag * sin(pi * (t - x[0]) / (x[1] - x[0])) * (1 - 0.6 * d / run)
                high = (lift + jit[u]) if e else 0.005
                d = d + (hang[u] if e else 0)
                q.append(f.at(t, y0 + down[0] * d + up[0] * high - dip, z0 + down[1] * d + up[1] * high))
            uv = [(us[j], old * m.tile), (us[j + 1], old * m.tile), (us[j + 1], old * m.tile + run / rows), (us[j], old * m.tile + run / rows)]
            m.face(q, f.way(0, up[0], up[1]), uv)
            drop = f.way(0, up[0], up[1]) * lift
            m.brush = m.brush * 0.55
            m.face([q[3], q[2], q[2] - drop, q[3] - drop], f.way(0, down[0], down[1]), [uv[3], uv[2], (uv[2][0], uv[2][1] + 0.05), (uv[3][0], uv[3][1] + 0.05)])
    if under:
        k.tint(k.oak, DARK, 0.0)
        hung = lambda u, share: sag * sin(pi * (u - x[0]) / (x[1] - x[0])) * (1 - 0.6 * share)
        for a, b in zip(us[::2], [*us[2::2], us[-1]]):
            for i in range(4 if sag else 1):
                s, t = (i / 4, (i + 1) / 4) if sag else (0, 1)
                at = lambda u, share: f.at(u, y0 + (y1 - y0) * share - 0.04 - hung(u, share), z0 + (z1 - z0) * share)
                if b > a:
                    k.oak.quad(at(a, s), at(b, s), at(b, t), at(a, t), normal=f.way(0, -up[0], -up[1]))


def tiles(k, f):
    r = k.r
    for s in (0, 1):
        # A frame whose Z goes down the slope away from the ridge.
        g = f.on(WIDE / 2, 0, 0, turn=-90 if s == 0 else 90)
        a, b = (-18.85, VERGE) if s == 0 else (-VERGE, 18.85)
        low = WIDE / 2 + EAVES
        slab(k, g, (a, b), (RIDGE, 0.0), (RIDGE - SLOPE * low, low), 30, sag=0.13, seed=11 + s)
        for z in np.arange(-18.6, 0.75, 0.62):
            q = z if s == 0 else -z
            k.beam(g.at(q, roof(0.9) - 0.13, WIDE / 2 - 0.9), g.at(q, roof(-EAVES) - 0.10, low - 0.06), 0.1, 0.13, OLD, chip=0)
        # Tiles that have slipped.
        for _ in range(16):
            q, d = r.uniform(a + 0.6, b - 0.6), r.uniform(1.0, low - 0.6)
            t = g.on(q, RIDGE - SLOPE * d + 0.075 - 0.13 * sin(pi * (q - a) / (b - a)) * (1 - 0.6 * d / low), d, turn=r.uniform(-18, 18), pitch=37 + r.uniform(-3, 5))
            k.plain(k.tile, t, (-0.10, 0.10), (-0.01, 0.014), (-0.17, 0.17), vec(0.95, 0.9, 0.86), "d", 0.25)
    # Ridge tiles, half round.
    z = VERGE
    while z > -18.8:
        q = max(z - r.uniform(0.38, 0.44), -18.85)
        dip = lambda w: 0.13 * sin(pi * (VERGE - w) / 19.7)
        k.tint(k.tile, vec(0.92, 0.88, 0.84), 0.16)
        c = [f.at(WIDE / 2 + 0.17 * cos(a), RIDGE - 0.07 - dip(z) + 0.15 * sin(a), z) for a in np.linspace(0.05, pi - 0.05, 6)]
        d = [f.at(WIDE / 2 + 0.145 * cos(a), RIDGE - 0.07 - dip(q) + 0.13 * sin(a), q - 0.03) for a in np.linspace(0.05, pi - 0.05, 6)]
        for i in range(5):
            k.tile.quad(c[i], c[i + 1], d[i + 1], d[i], normal=(c[i] + c[i + 1]) / 2 - f.at(WIDE / 2, RIDGE - 0.12, z))
        z = q


def banker(k, f, stone, high=0.72, size=(1.0, 0.8), solid=True, top=0.0):
    """A mason's bench: a slab on two trestles of stone, and what lies on it, or `top` metres of
    something else."""
    w, d = size[0] / 2, size[1] / 2
    for s in (-1, 1):
        k.block(f, (s * w * 0.62 - 0.12, s * w * 0.62 + 0.12), (-0.05, high - 0.13), (-d * 0.85, d * 0.85), PALE * 0.72, 0.03)
    k.beam(f.at(-w, high - 0.065, 0), f.at(w, high - 0.065, 0), size[1], 0.13, OLD, chip=0.02)
    if stone:
        x, y, z = stone
        k.block(f, (-x / 2, x / 2), (high, high + y), (-z / 2, z / 2), PALE, 0.012)
    if solid:
        k.solid(f, (-w, w), (-d, d), (0, high + (stone[1] if stone else top)))


def stack(k, f, x, z, high, course=(0.28, 0.42), long=(0.5, 1.0), base=PALE, solid=True, loose=2, proud=0.02):
    """Squared stones in courses, as they are laid by until somebody sends for them."""
    r = k.r
    y = 0.0
    while y < high - 0.05:
        h = min(r.uniform(*course), high - y)
        if high - y - h < 0.14:
            h = high - y
        rows = max(1, round((z[1] - z[0]) / 0.62))
        for i in range(rows):
            a0, a1 = z[0] + (z[1] - z[0]) * i / rows, z[0] + (z[1] - z[0]) * (i + 1) / rows
            a = x[0]
            while a < x[1] - 0.05:
                b = a + r.uniform(*long)
                if x[1] - b < long[0] * 0.7:
                    b = x[1]
                e = r.uniform(-proud, proud, 4)
                k.block(f, (a + 0.006 + (e[0] if a == x[0] else 0), b - 0.006 + (e[1] if b == x[1] else 0)), (y + 0.004, y + h - 0.004),
                        (a0 + 0.005 + (e[2] if i == 0 else 0), a1 - 0.005 + (e[3] if i == rows - 1 else 0)), np.asarray(base) * r.uniform(0.86, 1.06), 0.014)
                a = b
        y += h
    for _ in range(loose):
        w, d, h = r.uniform(0.35, 0.6), r.uniform(0.3, 0.45), r.uniform(0.16, 0.3)
        k.block(f.on(r.uniform(x[0] + 0.4, x[1] - 0.4), y, r.uniform(z[0] + 0.3, z[1] - 0.3), turn=r.uniform(-30, 30)), (-w / 2, w / 2), (0.003, h), (-d / 2, d / 2), PALE, 0.014)
    if solid:
        k.solid(f, x, z, (0, high + (0.2 if loose else 0)))


def timber_pile(k, f, long, wide, rows, thick=0.24, base=OAK):
    r = k.r
    for a in (-long * 0.36, long * 0.36):
        k.beam(f.at(a, 0.06, -wide / 2 - 0.1), f.at(a, 0.06, wide / 2 + 0.1), 0.16, 0.14, OLD, chip=0.01)
    y = 0.13
    for i in range(rows):
        n = max(1, round(wide / thick) - i)
        for j in range(n):
            z = (j - (n - 1) / 2) * thick * 1.03 + r.uniform(-0.015, 0.015)
            a, b = -long / 2 + r.uniform(-0.25, 0.35), long / 2 + r.uniform(-0.45, 0.25)
            seen = thick > 0.15 and (i == rows - 1 or j in (0, n - 1))
            k.beam(f.at(a, y + thick / 2, z), f.at(b, y + thick / 2, z + r.uniform(-0.03, 0.03)), thick * 0.96, thick * 0.95, base * r.uniform(0.85, 1.1), chip=0.02 if seen else 0, cut=2.0 if seen else 0)
        y += thick * 0.97
    k.solid(f, (-long / 2 - 0.2, long / 2 + 0.25), (-wide / 2 - 0.05, wide / 2 + 0.05), (0, y))


def work_below(k, f):
    """The ground floor. Whoever comes in at the middle of the gable can go out at the far side."""
    r = k.r
    # Before the near bay: ashlar waiting under the gallery, a stone in work, and an awning of boards
    # on struts, for people pass just outside it.
    stack(k, f.on(1.85, 0, 0.45), (-1.3, 1.2), (-0.42, 0.42), 0.98, loose=0)
    capital(k, f.on(1.15, 0.98, 0.45, turn=12), 0.62)
    k.block(f.on(2.35, 0.98, 0.42, turn=-7), (-0.42, 0.42), (0, 0.38), (-0.28, 0.28), PALE, 0.016)
    k.solid(f.on(1.85, 0, 0.45), (-1.0, 0.95), (-0.35, 0.35), (0.9, 1.62))
    y0, y1, z0, z1 = 3.02, 2.66, 1.35, 2.6
    for x in (0.35, 3.95):
        k.beam(f.at(x + (0.13 if x > 1 else -0.13), 2.02, 0.05), f.at(x, 2.68, 2.4), 0.09, 0.11, OLD, chip=0.008)
        k.solid(f, (x - 0.08, x + 0.08), (0.05, 2.4), (2.0, 2.7))
        k.beam(f.at(x, y0 - 0.06, z0), f.at(x, y1 - 0.06, z1), 0.09, 0.1, OLD, chip=0.008)
    k.beam(f.at(0.1, 2.70, 2.42), f.at(4.2, 2.70, 2.42), 0.09, 0.1, OLD, chip=0.01, cut=1.4)
    x = 0.0
    while x < 4.25:
        w = r.uniform(0.2, 0.3)
        k.beam(f.at(x + w / 2, y0, z0 - 0.05), f.at(x + w / 2, y1, z1 + r.uniform(-0.05, 0.12)), w - 0.01, 0.03, OAK * 0.95, chip=0)
        x += w
    # Bankers in the near bay and the one behind it, away from the way through.
    banker(k, f.on(2.3, 0, -2.6, turn=6), (0.7, 0.5, 0.55))
    banker(k, f.on(2.1, 0, -6.6, turn=-5), None, top=0.6)
    capital(k, f.on(2.1, 0.72, -6.6, turn=20), 0.6)
    k.barrel(f.on(3.55, 0, -7.9), 0.33, 0.74, OLD, full=(0.45, 0.42, 0.36))
    banker(k, f.on(6.4, 0, -6.4, turn=3), (0.62, 0.42, 0.6))
    stack(k, f.on(9.9, 0, -8.35), (-1.1, 3.1), (-0.5, 0.45), 1.15, base=PALE * 0.9, loose=2)
    grindstone(k, f.on(11.2, 0, -6.5, turn=20))
    timber_pile(k, f.on(2.45, 0, -13.6, turn=90), 7.0, 1.5, 3)
    # What leans against the store.
    for i in range(6):
        x = 8.0 + 0.19 * i + r.uniform(-0.03, 0.03)
        k.beam(f.at(x, 0, -8.55 + 0.07 * (i % 2)), f.at(x + r.uniform(-0.1, 0.1), 2.5 + r.uniform(-0.3, 0.3), -8.93), 0.16, 0.03, OAK, chip=0)
    k.solid(f, (7.85, 9.1), (-9.0, -8.5), (0, 2.5))
    # Ladders: outside at the gable, and inside by the long side.
    k.ladder(f.at(11.6, 0, GALLERY + 0.95), f.at(11.6, FLOOR + 1.0, GALLERY + 0.06), 0.46, OAK)
    k.solid(f, (11.33, 11.87), (GALLERY + 0.1, GALLERY + 1.0), (0, 2.9))
    # Flagstones on edge and offcuts lean by the right bay, with a tub and a sledge of planks.
    for i in range(5):
        g = f.on(9.7 + 0.14 * i, 0, 0.42 + 0.02 * i, turn=88 + r.uniform(-4, 4), roll=0, pitch=0)
        k.block(g.on(0, 0, 0, roll=0, pitch=11), (-0.42, 0.40), (0, r.uniform(0.62, 0.9)), (-0.045, 0.045), PALE * 0.9, 0.012)
    k.solid(f, (9.6, 10.45), (0.0, 0.88), (0, 0.9))
    k.barrel(f.on(10.85, 0, 0.75), 0.3, 0.62, OLD, full=(0.45, 0.42, 0.36))
    for i in range(7):
        k.beam(f.at(12.55 + 0.1 * i, 0.03, 1.55 - 0.1 * i), f.at(12.65 + 0.09 * i, 2.9 + r.uniform(-0.25, 0.5), 0.35 + 0.02 * i), 0.2, 0.03, OAK * r.uniform(0.85, 1.1), chip=0)
    k.solid(f, (12.4, 13.35), (0.3, 1.6), (0, 2.9))
    k.ladder(f.at(-0.95, 0, -10.6), f.at(-0.5, FLOOR + 0.95, -10.6), 0.44, OAK)
    k.solid(f, (-1.0, -0.45), (-10.86, -10.34), (0, 2.9))
    # Rough stones along the long side, half in the light.
    stack(k, f.on(-0.55, 0, -6.75, turn=90), (-1.6, 1.6), (-0.5, 0.4), 0.72, loose=2)
    for x, z in ((3.95, -0.7), (0.62, -8.3)):
        k.lantern(f.on(x, 2.86, z))


def capital(k, f, size):
    """A block that is half a capital by now."""
    s = size
    k.block(f, (-s * 0.5, s * 0.5), (s * 0.78, s), (-s * 0.5, s * 0.5), PALE, 0.012)
    k.tint(k.stone, PALE, 0.04)
    k.lathe(k.stone, f, [(s * 0.34, 0), (s * 0.35, 0.05), (s * 0.29, 0.09), (s * 0.28, s * 0.3), (s * 0.33, s * 0.5), (s * 0.44, s * 0.7), (s * 0.48, s * 0.79)], 14)
    for i in range(8):
        a = 2 * pi * (i + 0.5) / 8
        g = f.on(s * 0.37 * cos(a), s * 0.56, s * 0.37 * sin(a), turn=-a * 180 / pi + 90, pitch=-24)
        k.block(g, (-s * 0.09, s * 0.09), (-s * 0.17, s * 0.15), (-0.03, s * 0.09), PALE, 0.02)


def grindstone(k, f):
    for s in (-1, 1):
        for z in (-0.34, 0.34):
            k.beam(f.at(s * 0.45, 0, z), f.at(s * 0.3, 0.72, z), 0.09, 0.08, OLD, chip=0.008)
    for z in (-0.34, 0.34):
        k.beam(f.at(-0.55, 0.68, z), f.at(0.55, 0.68, z), 0.09, 0.1, OLD, chip=0.008)
    k.tint(k.stone, SOOTY * 1.4, 0.05)
    g = f.on(0, 0.76, 0, pitch=90)
    k.lathe(k.stone, g, [(0, -0.07), (0.36, -0.07), (0.38, -0.05), (0.38, 0.05), (0.36, 0.07), (0, 0.07)], 18)
    k.pole(f.at(0, 0.76, -0.45), f.at(0, 0.76, 0.52), 0.022, (1.5, 1.2, 1), k.iron, 6, 1)
    k.solid(f, (-0.55, 0.55), (-0.4, 0.4), (0, 1.12))


def work_above(k, f):
    """The places on the loft. Nobody is up there now, and all of it lies as they left it."""
    r = k.r
    up = f.on(0, FLOOR, 0)
    # At the front of the gallery: a table with a model of a pinnacle, under a lamp.
    table(k, up.on(3.0, 0, 0.55), 1.9, 0.72)
    pinnacle(k, up.on(3.35, 0.82, 0.52), 0.95)
    k.block(up.on(2.5, 0.82, 0.6, turn=14), (-0.17, 0.17), (0, 0.2), (-0.13, 0.13), PALE, 0.01)
    table(k, up.on(1.35, 0, -3.0, turn=90), 1.8, 0.7)
    tracery_model(k, up.on(1.3, 0.83, -3.2, turn=-90, pitch=-20), 0.5)
    banker(k, up.on(1.5, 0, -6.6, turn=4), (0.55, 0.42, 0.5), solid=False)
    banker(k, up.on(1.6, 0, -11.0, turn=-6), (0.6, 0.5, 0.5), solid=False)
    k.barrel(up.on(5.35, 0, 0.35), 0.27, 0.62, OLD, solid=False)
    # Chests and boards by the right half of the gallery, behind a rail.
    for x0, x1 in ((9.2, 13.1),):
        for y in (0.45, 0.95):
            k.beam(up.at(x0, y, GALLERY - 0.05), up.at(x1, y, GALLERY - 0.05), 0.06, 0.11, OLD, chip=0.008, cut=1.4)
        for x in np.linspace(x0, x1, 4):
            k.beam(up.at(x, -0.1, GALLERY - 0.05), up.at(x, 1.02, GALLERY - 0.05), 0.09, 0.09, OLD, up=f.z, chip=0.008)
    for x in np.linspace(0.0, 1.5, 3):
        k.beam(up.at(x, -0.1, GALLERY - 0.05), up.at(x, 1.02, GALLERY - 0.05), 0.09, 0.09, OLD, up=f.z, chip=0.008)
    k.beam(up.at(-0.45, 0.97, GALLERY - 0.05), up.at(1.55, 0.97, GALLERY - 0.05), 0.07, 0.11, OLD, chip=0.008)
    chest(k, up.on(7.0, 0, -0.35, turn=2), 1.25, 0.6, 0.62)
    chest(k, up.on(9.9, 0, 0.4, turn=-4), 1.1, 0.5, 0.55)
    stack(k, up.on(12.0, 0, 0.35), (-0.7, 0.7), (-0.35, 0.35), 0.62, solid=False, loose=1)
    # Racks across the loft, with thin moulds of wood that hang from the ties.
    for z in (-4.5, -9.0):
        for i in range(9):
            x = 0.9 + i * 0.42 + r.uniform(-0.06, 0.06)
            mould(k, f.on(x, 7.08, z + 0.2, turn=r.uniform(-14, 14)), r.uniform(0.5, 1.0), i)
    for x, z in ((0.75, -2.2), (3.1, -0.5), (0.75, -6.9), (6.9, -1.2), (11.6, -0.6), (0.8, -11.4)):
        k.lantern(f.on(x, 6.55, z))
        k.rope([f.at(x, 7.15, z), f.at(x, 6.55, z)], 0.008)
    # Poles and boards up on the ties.
    for i in range(7):
        k.pole(f.at(4.7 + i * 0.14, 7.52 + 0.05 * (i % 2), -9.4), f.at(4.75 + i * 0.13, 7.52 + 0.05 * (i % 3), 0.0), 0.055, OAK * r.uniform(0.8, 1.1), n=6)
    # A dark wall half way in, so that the loft has an end.
    for a in np.arange(5.0, 13.2, 1.4):
        k.plain(k.oak, f, (a, min(a + 1.4, 13.2)), (FLOOR, 7.1), (-9.06, -9.0), DARK * 0.8, "dulr")


def table(k, f, long, wide):
    for x in (-long / 2 + 0.15, long / 2 - 0.15):
        for z in (-wide / 2 + 0.1, wide / 2 - 0.1):
            k.beam(f.at(x, 0, z), f.at(x, 0.76, z), 0.09, 0.09, OLD, up=f.z, chip=0.008)
    for i in range(3):
        z = -wide / 2 + wide * (i + 0.5) / 3
        k.beam(f.at(-long / 2, 0.79, z), f.at(long / 2 + k.r.uniform(-0.04, 0.04), 0.79, z), wide / 3 - 0.008, 0.06, OAK * 0.95, chip=0.008)


def chest(k, f, long, wide, high):
    k.plain(k.oak, f, (-long / 2, long / 2), (0.05, high), (-wide / 2, wide / 2), OLD * 0.9, "d", grain=0)
    k.plain(k.oak, f, (-long / 2 - 0.03, long / 2 + 0.03), (high, high + 0.05), (-wide / 2 - 0.03, wide / 2 + 0.03), OLD, "", grain=0)
    for x in (-long * 0.3, long * 0.3):
        k.plain(k.iron, f, (x - 0.025, x + 0.025), (0.05, high), (wide / 2, wide / 2 + 0.008), (1.5, 1.2, 1.0), "b")


def pinnacle(k, f, high):
    """A small spire of pale stone, the model for a large one."""
    s = high * 0.13
    k.block(f, (-s * 1.25, s * 1.25), (0, high * 0.12), (-s * 1.25, s * 1.25), PALE, 0.008)
    k.block(f, (-s, s), (high * 0.12, high * 0.42), (-s, s), PALE, 0.008)
    for turn in (0, 90, 180, 270):
        g = f.on(0, high * 0.42, 0, turn=turn)
        k.tint(k.stone, PALE, 0.03)
        k.stone.face([g.at(-s * 1.05, 0, s * 1.05), g.at(s * 1.05, 0, s * 1.05), g.at(0, high * 0.16, s * 0.8)], g.z, [(0, 0), (s * 2, 0), (s, -high * 0.16)])
        a, b, c = (-s * 0.75, 0, s * 0.75), (s * 0.75, 0, s * 0.75), (0, high * 0.56, 0)
        k.stone.face([g.at(*a), g.at(*b), g.at(*c)], g.way(0, 0.2, 1), [(0, 0), (s * 1.5, 0), (s * 0.75, -high * 0.55)])
        for t in (0.3, 0.52, 0.72):
            w = 0.75 * s * (1 - t)
            k.block(g.on(w, high * 0.56 * t, w, turn=45), (-0.02, 0.02), (-0.015, 0.03), (-0.01, 0.035), PALE, 0.006)
    k.lathe(k.stone, f.on(0, high * 0.94, 0), [(0.012, 0), (0.04, 0.03), (0.02, 0.06), (0, 0.08)], 8)


def foil(u, v, n, ring, r):
    """How far a point is inside the nearest of `n` round lobes, set `ring` from the middle."""
    a = np.arange(n) * 2 * pi / n + pi / 2
    return max(r - hypot(u - ring * cos(t), v - ring * sin(t)) for t in a)


def rosette(size):
    """The edge and the height of a carved round: a moulded rim, six lobes cut deep with a leaf in
    each, points between them, and a flower in the middle."""
    s = size / 2

    def high(u, v):
        d, a = hypot(u, v) / s, np.arctan2(v, u)
        h = 0.055
        h += 0.014 * max(0.0, 1 - ((d - 0.90) / 0.055) ** 2) - 0.012 * max(0.0, 1 - ((d - 0.81) / 0.03) ** 2)
        lobe = foil(u / s, v / s, 6, 0.50, 0.262)
        if lobe > 0:
            h -= 0.050 * min(1.0, lobe / 0.045)
            # A leaf lies on the ground of the lobe.
            t = (a - pi / 2) % (pi / 3)
            t = min(t, pi / 3 - t) * d
            leaf = 1 - ((d - 0.52) / 0.15) ** 2 - (t / 0.085) ** 2
            if leaf > 0:
                h += 0.030 * leaf**0.5 - 0.008 * max(0.0, 1 - t / 0.018)
        else:
            h += 0.012 * max(0.0, 1 - ((lobe + 0.028) / 0.028) ** 2)
        if d < 0.20:
            h += 0.020 * (1 - (d / 0.20) ** 2) * (0.6 + 0.4 * cos(6 * a)) + 0.004
        return h

    return lambda a: s, high


def tracery_model(k, f, size):
    edge, high = rosette(size)
    k.carved_round(f, edge, high, 14, 48, 0.03, PALE)


def mould(k, f, long, i):
    """A thin board cut to a profile, on a nail."""
    k.tint(k.oak, vec(1.25, 1.15, 0.98), 0.12)
    edge = [(0.10 + 0.035 * sin(t * (5 + i % 4) + i) + 0.02 * sin(t * 13), -long * t) for t in np.linspace(0, 1, 9)]
    for (x0, y0), (x1, y1) in zip(edge, edge[1:]):
        for z in (-0.006, 0.006):
            k.oak.quad(f.at(0, y0, z), f.at(x0, y0, z), f.at(x1, y1, z), f.at(0, y1, z), normal=f.z * np.sign(z))


def scaffolds(k, f):
    """Poles, ledgers and lashings along the far side and behind, higher than the ridge."""
    far = [-0.25, -1.9, -5.35, -7.45, -9.6, -11.7, -13.8, -15.9, -17.9]
    tops = [13.4, 14.9, 15.8, 15.2, 16.1, 14.6, 15.4, 13.6, 12.2]
    lattice(k, f, "z", far, (14.35, 16.05), tops, seed=4, planks=((1, 4.35), (2, 4.35), (4, 8.3), (3, 8.3), (2, 12.2), (3, 12.2), (5, 6.3), (6, 6.3)))
    back = [0.6, 2.7, 4.8, 6.9, 9.0, 11.1, 13.2]
    tops = [14.2, 15.9, 16.6, 16.9, 16.3, 15.4, 13.8]
    lattice(k, f, "x", back, (-18.6, -19.85), tops, seed=9, planks=((0, 6.3), (1, 6.3), (4, 8.3), (2, 14.2), (3, 14.2), (1, 10.3), (5, 10.3)))


def lattice(k, f, axis, marks, rows, tops, seed, planks):
    r = np.random.default_rng(seed)
    at = (lambda m, d, y: f.at(d, y, m)) if axis == "z" else (lambda m, d, y: f.at(m, y, d))
    levels = np.arange(2.75, 17.0, 2.0)
    tone = OAK * 0.95
    lean = {}
    for i, m in enumerate(marks):
        for d in rows:
            tip = r.uniform(-0.12, 0.12, 2)
            top = tops[i] + r.uniform(-0.6, 0.5)
            lean[i, d] = tip / top, top
            seam = r.uniform(6.2, 8.4)
            p = lambda y: at(m + tip[0] * y / top, d + tip[1] * y / top, y)
            k.pole(p(-0.35), p(seam), 0.075, tone, n=7)
            k.pole(p(seam - 1.1) + f.x * 0.07, p(top) + f.x * 0.05, 0.062, tone, n=7)
            for y in (seam - 0.85, seam - 0.25):
                k.lashing(p(y), UP, 0.115, 0.16)
            q = p(0)[[0, 2]]
            ring = [q + vec(a, b) for a, b in ((-0.09, -0.09), (0.09, -0.09), (0.09, 0.09), (-0.09, 0.09))]
            k.solids.append((ring, -0.35, 3.0))
    place = lambda i, d, y: at(marks[i] + lean[i, d][0][0] * y, d + lean[i, d][0][1] * y, y)
    for y in levels:
        for d in rows:
            out = 0.09 * (1 if d == rows[1] else -1) * (1 if axis == "z" else -1)
            run = []
            for i in range(len(marks)):
                if lean[i, d][1] > y + 0.3:
                    run.append(i)
            side = f.x * out if axis == "z" else f.z * out
            for i, j in zip(run, run[1:]):
                if j - i > 1 or r.random() < 0.06:
                    continue
                a, b = place(i, d, y) + side, place(j, d, y + r.uniform(-0.05, 0.05)) + side
                ext = unit(b - a) * r.uniform(0.2, 0.6)
                k.pole(a - ext, b + ext * r.uniform(0.6, 1.2), 0.05, tone, n=6)
            for i in run:
                k.lashing(place(i, d, y), UP, 0.098, 0.13)
        for i in range(len(marks)):
            if min(lean[i, d][1] for d in rows) > y + 0.3:
                a, b = place(i, rows[0], y + 0.1), place(i, rows[1], y + 0.1)
                ext = unit(b - a)
                # Some of the cross poles go on into the house, and carry the inner planks.
                k.pole(a - ext * r.uniform(0.2, 0.55), b + ext * r.uniform(0.25, 0.8), 0.045, tone, n=6)
    for i in range(len(marks) - 1):
        if i % 2 == 0 or r.random() < 0.3:
            lo = 2.75 + 2.0 * r.integers(0, 3)
            j, h = (i, i + 1) if r.random() < 0.5 else (i + 1, i), lo + 4.0
            d = rows[1]
            if min(lean[j[0], d][1], lean[j[1], d][1]) > h:
                k.pole(place(j[0], d, lo) + (f.x if axis == "z" else -f.z) * 0.14, place(j[1], d, h) + (f.x if axis == "z" else -f.z) * 0.14, 0.045, tone, n=6)
    for i, y in planks:
        y = levels[np.argmin(abs(levels - y))] + 0.17
        for s in range(4):
            d = rows[0] + (rows[1] - rows[0]) * (s + 0.6) / 4.2
            a, b = at(marks[i] , d, y), at(marks[i + 1], d, y)
            ext = unit(b - a)
            k.beam(a - ext * r.uniform(0.15, 0.5), b + ext * r.uniform(0.15, 0.5), 0.3, 0.045, OAK * r.uniform(0.85, 1.1), chip=0, m=k.oak)
    # One long rope swings from the head of the tallest pole.
    i = int(np.argmax([lean[i, rows[1]][1] for i in range(len(marks))]))
    top = place(i, rows[1], lean[i, rows[1]][1] - 0.2)
    far = place(max(i - 2, 0), rows[1], 5.5)
    k.rope([top, far], 0.016, slack=0.5, parts=8)


def saint(k, f):
    """Coswald the Wall-Wright, as the lodge tells it: he held the green wall with his back, and in the morning the
    mortar had set about him. The masons try the figure in the wall under the window. He leans back on
    it with his hands behind him, and the courses have come as high as his belt."""
    own, k.r = k.r, np.random.default_rng(5)
    low = 0.22
    # The body in cells of 2.5 cm, and the head and the hand that one sees in finer ones.
    head, hand = ((-0.200, 0.200), (1.60, 2.05)), ((0.550, 0.775), (0.950, 1.200))
    carve(k, f, low, (-0.775, 0.775), (1.000, 1.750), 0.025, (head, hand))
    carve(k, f, low, *head, 0.010, ())
    carve(k, f, low, *hand, 0.0125, ())
    # The wall swells out round him. It stands farthest out before his belt, and at the sides it is the old wall
    # again. By his right hand it has risen a course higher, and has that already.
    courses = [((0.0, 0.325), (-1.02, -0.55, 0.02, 0.50, 1.00)), ((0.325, 0.655), (-0.99, -0.80, -0.27, 0.24, 0.78, 0.98)),
               ((0.655, 0.975), (-1.01, -0.52, 0.01, 0.47, 0.90)), ((0.975, 1.280), (-0.97, -0.71, -0.24, 0.22, 0.50)),
               ((1.280, 1.560), (-1.00, -0.545))]
    laid = []
    for (y0, y1), joints in courses:
        row = []
        for a, b in zip(joints, joints[1:]):
            out = 0.050 + 0.088 * np.exp(-(((a + b) / 2 / 0.62) ** 2)) + k.r.uniform(-0.008, 0.008)
            k.block(f, (a + 0.007, b - 0.007), (y0 + 0.006, y1 - k.r.uniform(0.008, 0.020)), (-0.05, out), PALE * k.r.uniform(0.90, 1.07), 0.014, worn=0.05)
            row.append((a, b, out))
        laid.append((y0, y1, row))
    # Mortar in the joints, a finger behind the stone that lies deepest of those it is between.
    k.tint(k.fine, PALE * 1.12, 0.0)
    joint = lambda x, y, z: k.fine.quad(f.at(x[0], y[0], z), f.at(x[1], y[0], z), f.at(x[1], y[1], z), f.at(x[0], y[1], z), normal=f.z)
    for i, (y0, y1, row) in enumerate(laid):
        for (_, a, out), (_, _, other) in zip(row, row[1:]):
            joint((a - 0.022, a + 0.022), (y0 + 0.004, y1 - 0.024), min(out, other) - 0.009)
        for a, b, out in row if i else ():
            under = [o for c, d, o in laid[i - 1][2] if c < b - 0.02 and d > a + 0.02]
            joint((a + 0.012, b - 0.012), (y0 - 0.030, y0 + 0.022), min([out, *under]) - 0.009)
    k.r = own


def carve(k, f, low, across, upright, cell, but):
    """A part of the saint in cells of a size, less the parts `but` that are cut finer. The outermost
    corners are drawn in to his outline, or it would have steps."""
    us, vs = (np.linspace(a, b, round((b - a) / cell) + 1) for a, b in (across, upright))
    pad = 6
    more = lambda a: np.concatenate([a[0] - cell * np.arange(pad, 0, -1), a, a[-1] + cell * np.arange(1, pad + 1)])
    u, v = np.meshgrid(more(us), more(vs), indexing="ij")
    h = saint_height(u, v)
    e = 0.004
    du = (saint_height(u + e, v) - saint_height(u - e, v)) / (2 * e)
    dv = (saint_height(u, v + e) - saint_height(u, v - e)) / (2 * e)
    # Dust lies in the folds, and it is darkest where the stone goes in to the wall.
    flat, wide = np.clip(h, -0.03, None), max(1, round(0.022 / cell))
    mean = np.mean([np.roll(flat, (i, j), (0, 1)) for i in range(-wide, wide + 1) for j in range(-wide, wide + 1)], 0)
    dust = np.clip(0.88 + 22 * (flat - mean), 0.30, 1.14) * np.clip(0.62 + h / 0.09, 0.55, 1)
    stone = h > 0
    x, y, z = u.copy(), v.copy(), np.maximum(h, 0)
    fine = lambda i, j: any(a[0] - 1e-6 < u[i, j] < a[1] + 1e-6 and b[0] - 1e-6 < v[i, j] < b[1] + 1e-6 for a, b in but)
    rim = lambda i, j: i in (pad, pad + len(us) - 1) or j in (pad, pad + len(vs) - 1)
    for i in range(pad, pad + len(us)):
        for j in range(pad, pad + len(vs)):
            # Where two parts meet, both keep to the line between them.
            if stone[i, j] or fine(i, j) or rim(i, j):
                continue
            met = []
            for a, b in ((-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (-1, 1), (1, -1), (1, 1)):
                if stone[i + a, j + b]:
                    t, s = 0.0, 1.0
                    for _ in range(9):
                        m = (t + s) / 2
                        t, s = (t, m) if saint_height(np.array([[u[i, j] + a * m * cell]]), np.array([[v[i, j] + b * m * cell]]))[0, 0] > 0 else (m, s)
                    met.append((s * np.hypot(a, b), u[i, j] + a * s * cell, v[i, j] + b * s * cell))
            if met:
                _, x[i, j], y[i, j] = min(met)
    steep = np.minimum(1, 2.2 / np.maximum(np.hypot(du, dv), 1e-6))
    du, dv = du * steep, dv * steep
    full = stone[:-1, :-1] | stone[1:, :-1] | stone[1:, 1:] | stone[:-1, 1:]
    inside = lambda a, b: any(p[0] < a < p[1] and q[0] < b < q[1] for p, q in but)
    here = lambda i, j: pad <= i < pad + len(us) - 1 and pad <= j < pad + len(vs) - 1 and full[i, j]
    m = k.fine
    k.tint(m, PALE * 1.12, 0.0)
    for i in range(pad, pad + len(us) - 1):
        for j in range(pad, pad + len(vs) - 1):
            if not here(i, j) or inside(u[i, j] + cell / 2, v[i, j] + cell / 2):
                continue
            c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            m.face([f.at(x[q], low + y[q], z[q]) for q in c], f.z, [(x[q], -y[q]) for q in c],
                   [f.way(-du[q], -dv[q], 1) for q in c], [dust[q] for q in c])
            for (p, q), (a, b), way in (((0, 1), (0, -1), -f.y), ((1, 2), (1, 0), f.x), ((2, 3), (0, 1), f.y), ((3, 0), (-1, 0), -f.x)):
                if full[i + a, j + b]:
                    continue
                p, q = c[p], c[q]
                side = [f.at(x[q], low + y[q], z[q]), f.at(x[p], low + y[p], z[p]), f.at(x[p], low + y[p], -0.02), f.at(x[q], low + y[q], -0.02)]
                if np.linalg.norm(side[0] - side[1]) > 1e-4:
                    m.quad(*side, normal=way)


def saint_height(u, v):
    """How far he stands out from the wall, `u` across from the middle of him and `v` up from the ground he stood on.
    What is lower than his belt is behind the stones."""
    parts = []

    def limb(a, b, r0, r1, l0, l1=None, flat=1.0):
        """A round piece from a to b, half sunk in the wall: `l0` and `l1` say how far its ends are out."""
        a, b = np.array(a, float), np.array(b, float)
        t = np.clip(((u - a[0]) * (b - a)[0] + (v - a[1]) * (b - a)[1]) / max((b - a) @ (b - a), 1e-9), 0, 1)
        r, lift = r0 + (r1 - r0) * t, l0 + ((l0 if l1 is None else l1) - l0) * t
        d = np.hypot(u - a[0] - (b - a)[0] * t, v - a[1] - (b - a)[1] * t)
        parts.append(np.where(d < r, lift + flat * np.sqrt(np.clip(r * r - d * d, 0, None)), lift - (d - r) * 4))

    def cloth(low, high, wide, deep, lift=-0.02):
        """A gown or a breast: half as broad and as deep as the lists say, from its lower edge to its upper."""
        marks = np.linspace(low, high, len(wide))
        w, d = np.interp(v, marks, wide), np.interp(v, marks, deep)
        off = np.maximum(np.maximum(np.abs(u) - w, low - v), v - high)
        parts.append(np.where(off < 0, lift + d * np.clip(1 - np.abs(u / w) ** 2.4, 0, None) ** 0.5, lift - 4 * off))

    s = np.abs(u)
    cloth(0.80, 1.15, [0.215, 0.210, 0.20], [0.105, 0.110, 0.115])
    # He has filled his lungs, and his shoulders are drawn back.
    cloth(1.10, 1.62, [0.190, 0.222, 0.240, 0.205], [0.115, 0.142, 0.140, 0.085])
    limb((-0.19, 1.555), (0.19, 1.555), 0.086, 0.086, -0.012)
    limb((0, 1.73), (0, 1.61), 0.068, 0.088, 0.03, 0.01)
    for w in (-1, 1):
        # The arms go down and back, and the hands lie flat on the stones beside him.
        limb((w * 0.215, 1.545), (w * 0.405, 1.285), 0.088, 0.068, -0.006, -0.006)
        limb((w * 0.405, 1.285), (w * 0.575, 1.120), 0.064, 0.043, -0.004, 0.002)
        limb((w * 0.585, 1.108), (w * 0.625, 1.070), 0.045, 0.050, 0.004, 0.0, 0.62)
        for i, (x, y) in enumerate(((0.728, 1.102), (0.742, 1.058), (0.728, 1.012), (0.694, 0.978))):
            limb((w * (0.652 - 0.011 * i), 1.088 - 0.019 * i), (w * x, y), 0.0170, 0.0125, 0.010, 0.004)
        limb((w * 0.600, 1.125), (w * 0.648, 1.168), 0.0185, 0.0140, 0.010, 0.006)
        # The wide sleeve ends in a hem over the wrist, and hangs from the elbow.
        limb((w * 0.420, 1.270), (w * 0.490, 1.200), 0.078, 0.076, 0.004, 0.012, 0.95)
        limb((w * 0.405, 1.225), (w * 0.440, 1.110), 0.082, 0.040, -0.030, -0.016, 0.80)
    # His head is sunk to one side with the weight of it. All of the face goes by its own axes.
    lean = 0.17
    x, y = u + 0.004, v - 1.700
    hu, hv = x * cos(lean) + y * sin(lean), 1.722 + y * cos(lean) - x * sin(lean)
    hs = np.abs(hu)

    def lock(a, b, r0, r1, lift, flat):
        a, b = np.array(a, float), np.array(b, float)
        t = np.clip(((hu - a[0]) * (b - a)[0] + (hv - a[1]) * (b - a)[1]) / ((b - a) @ (b - a)), 0, 1)
        r, d = r0 + (r1 - r0) * t, np.hypot(hu - a[0] - (b - a)[0] * t, hv - a[1] - (b - a)[1] * t)
        parts.append(np.where(d < r, lift + flat * np.sqrt(np.clip(r * r - d * d, 0, None)), lift - (d - r) * 4))

    skull = np.hypot(hu / 0.108, (hv - 1.878) / 0.152)
    parts.append(np.where(skull < 1, 0.045 + 0.112 * np.sqrt(np.clip(1 - skull * skull, 0, None)), 0.045 - (skull - 1) * 0.45))
    for w in (-1, 1):
        lock((w * 0.082, 1.90), (w * 0.104, 1.69), 0.040, 0.030, 0.045, 0.9)
    body = np.max(parts, 0)
    # The pieces run together, as in a stone that has been rubbed down.
    soft = np.log(np.sum(np.exp(np.clip(np.array(parts), -0.06, 1) * 90), 0)) / 90
    face = np.where(body > 0.0, np.minimum(soft, body + 0.010), body)
    on = body > 0.005

    bell = lambda x, y, a, b: np.exp(-((hs - x) / a) ** 2 - ((hv - y) / b) ** 2)
    ease = lambda t: np.clip(t, 0, 1) ** 2 * (3 - 2 * np.clip(t, 0, 1))
    oval = np.hypot(hu / 0.078, (hv - 1.868) / 0.112)
    # The face lies deeper than the hair, which is parted and combed down in locks.
    locks = np.sin((hs + 0.10 * np.clip(hv - 1.90, 0, 1) - 0.12 * np.clip(1.90 - hv, 0, 1)) * 330 + 0.8 * np.sin(hv * 45))
    hair = ease((oval - 0.96) / 0.12) * (hv > 1.66) * on * (hs < 0.145)
    face += hair * (0.012 + 0.0045 * locks) - 0.010 * np.exp(-((hu / 0.004) ** 2)) * (hv > 1.975) * on
    inner = 1 - ease((oval - 0.90) / 0.14)
    # The brows are drawn together, and the eyes are shut.
    eye, brow = 1.888, 1.9085 + 0.16 * (hs - 0.030) - 7.0 * (hs - 0.036) ** 2
    face += inner * (0.012 * np.exp(-(((hv - brow) / 0.0080) ** 2)) * ease((hs - 0.004) / 0.01) * (1 - ease((hs - 0.066) / 0.012)) - 0.020 * bell(0.036, eye, 0.023, 0.015))
    face -= inner * 0.006 * np.exp(-(((hs - 0.0065) / 0.0026) ** 2)) * ease((hv - 1.905) / 0.006) * (1 - ease((hv - 1.930) / 0.010))
    lid = np.clip(1 - ((hs - 0.037) / 0.0215) ** 2 - ((hv - eye + 0.002) / 0.0115) ** 2, 0, None)
    face += 0.0150 * np.sqrt(lid) - 0.007 * np.exp(-(((hv - eye + 0.0065 - 5.0 * (hs - 0.037) ** 2) / 0.0026) ** 2)) * (np.abs(hs - 0.037) < 0.022)
    face += inner * (0.008 * bell(0.050, 1.850, 0.020, 0.017) - 0.007 * bell(0.036, 1.826, 0.014, 0.018))
    # The nose is a long wedge that ends sharply.
    t = np.clip((1.915 - hv) / 0.082, 0, 1)
    broad = 0.0085 + 0.0115 * t ** 2
    face += (0.007 + 0.028 * t ** 1.3) * np.sqrt(np.clip(1 - (hs / broad) ** 2, 0, None)) * ease((hv - 1.829) / 0.005) * (hv < 1.925)
    # A moustache, the mouth under it, and a beard in two points.
    lip = 1.822 - 0.42 * hs
    whisker = np.clip(1 - ((hv - lip) / 0.0095) ** 2, 0, None) * ease((hs - 0.001) / 0.006) * (1 - ease((hs - 0.040) / 0.012))
    face += 0.010 * np.sqrt(whisker) - 0.011 * np.exp(-(((hv - 1.8065 + 5.0 * hs ** 2) / 0.0036) ** 2)) * (hs < 0.021) + 0.006 * bell(0, 1.7985, 0.015, 0.005)
    edge = 1.794 + 0.022 * np.clip(hs / 0.07, 0, 1) ** 2
    foot = 1.635 + 1.6 * np.abs(hs - 0.026) + 0.4 * np.clip(hs - 0.04, 0, 1)
    beard = ease((edge - hv) / (0.010 + 0.30 * hs)) * ease((hv - foot) / 0.012) * (hs < 0.090)
    curl = np.sin(hu * 300 + 2.4 * np.sin(hv * 58) * np.sign(hu))
    face += beard * (0.030 * ease((hv - 1.62) / 0.05) + 0.0050 * curl)
    # Folds across the breast, drawn towards the shoulders, in the sleeves, and the belt.
    skirt = np.clip((1.10 - v) / 0.04, 0, 1) * on * (s < 0.27)
    face += skirt * (0.022 * np.abs(np.sin(u * 34)) ** 0.55 - 0.012)
    chest = np.clip((v - 1.14) / 0.05, 0, 1) * np.clip((1.54 - v) / 0.05, 0, 1) * (s < 0.23) * (1 - beard)
    face += chest * 0.019 * (np.abs(np.sin((v - 0.75 * s) * 20)) ** 0.7 - 0.5)
    # The neck of the gown is open, with a hem.
    slit = v - 1.490 - 1.25 * s
    neck = (s < 0.125) * (1 - beard) * np.clip((1.66 - v) / 0.02, 0, 1)
    face += neck * (0.011 * np.exp(-((slit / 0.011) ** 2)) - 0.012 * ease((slit - 0.012) / 0.012))
    along = (s - 0.215) * 0.59 + (1.545 - v) * 0.81
    sleeve = on * ease((s - 0.21) / 0.05) * (1 - ease((s - 0.53) / 0.03)) * (v < 1.60)
    face += sleeve * 0.017 * (np.abs(np.sin(along * 31 + 5 * (s - 0.3))) ** 0.7 - 0.5)
    face += on * 0.010 * np.exp(-(((along - 0.545) / 0.012) ** 2)) * (s > 0.40) * (v > 1.09)
    face += 0.018 * np.clip(1 - ((v - 1.125) / 0.024) ** 2, 0, None) ** 0.5 * (s < 0.200)
    # The mortar has risen about him over the last course, and set.
    rough = noise(np.stack([u * 14, v * 14, u * 0], -1).reshape(-1, 3), 11).reshape(u.shape)
    risen = 1.078 + 0.016 * rough - 1.1 * np.clip(s - 0.21, 0, 1)
    face = np.where(v < risen, np.maximum(face, np.minimum(0.112 + 0.010 * rough, (risen - v) * 3)), face)
    return face + 0.0012 * noise(np.stack([u * 45, v * 45, u * 0], -1).reshape(-1, 3), 9).reshape(u.shape)


def trial_window(k, f):
    """Behind the house a window is put together on trial, before its stones go to the north tower."""
    r = k.r
    g = f.on(WIDE / 2 + 0.15, 0, -19.27, turn=180)
    half, sill, spring, thick = 2.6, 2.7, 7.4, 0.62
    w = 4.4
    apex = spring + half * 1.55
    radius = (half * half + (apex - spring) ** 2) / (2 * half)

    def inside(x, y):
        """Is it in the hole of the window?"""
        x = abs(x)
        if y < sill or x > half:
            return False
        return y < spring or hypot(x + radius - half, y - spring) < radius

    top = lambda x: 14.4 - 0.9 * max(0, x) - (1.6 if x < -2.6 else 0)
    y = -0.4
    while y < 14.4:
        h = r.uniform(0.40, 0.52)
        x = -w + (0 if r.random() < 0.5 else -0.35)
        while x < w - 0.02:
            q = min(x + r.uniform(0.6, 1.1), w)
            if w - q < 0.3:
                q = w
            lo, hi = max(x, -w), q
            x = q
            if y + h > top((lo + hi) / 2):
                continue
            marks = np.linspace(lo, hi, 13)
            free = [not (inside(m, y + h * 0.5)) for m in (marks[1:] + marks[:-1]) / 2]
            a = None
            for n, ok in enumerate([*free, False]):
                if ok and a is None:
                    a = marks[n]
                if not ok and a is not None:
                    b = marks[n]
                    if b - a > 0.06:
                        k.block(g, (a + 0.004, b - 0.004), (y + 0.004, y + h - 0.004), (-thick / 2, thick / 2), PALE * r.uniform(0.9, 1.08), 0.012, worn=0.02)
                    a = None
        y += h
    # The jambs and the arch have a moulding, and so have the two shafts between the lights.
    path = [(half, y) for y in np.linspace(sill, spring, 6)]
    path += [(half - radius + radius * cos(t), spring + radius * sin(t)) for t in np.linspace(0, np.arcsin(min(1, (apex - spring) / radius)), 9)[1:]]
    for s in (-1, 1):
        for (x0, y0), (x1, y1) in zip(path, path[1:]):
            for z in (-thick / 2, thick / 2):
                k.beam(g.at(s * x0, y0, z), g.at(s * x1, y1, z), 0.24, 0.20, PALE * 1.02, up=g.z, chip=0.05, m=k.stone, spread=0.06, ends=False)
    k.block(g, (-half - 0.3, half + 0.3), (sill - 0.2, sill), (-thick / 2 - 0.12, thick / 2 + 0.12), PALE, 0.02)
    third = half * 2 / 3
    for x in (-third / 2, third / 2):
        k.beam(g.at(x, sill, 0), g.at(x, spring + 0.3, 0), 0.17, 0.26, PALE * 1.03, up=g.z, chip=0.05, m=k.stone, spread=0.05, cut=1.2)
    for c in (-third, 0, third):
        arc = [(c + third / 2 * s, spring - 0.1 + third * 0.75 * t) for s, t in ((-1, 0), (-0.86, 0.45), (-0.5, 0.82), (0, 1.12), (0.5, 0.82), (0.86, 0.45), (1, 0))]
        for (x0, y0), (x1, y1) in zip(arc, arc[1:]):
            k.beam(g.at(x0, y0, 0), g.at(x1, y1, 0), 0.13, 0.2, PALE * 1.03, up=g.z, chip=0.035, m=k.stone, spread=0.05, ends=False)
    n = 16
    for i in range(n):
        a, b = 2 * pi * i / n, 2 * pi * (i + 1) / n
        k.beam(g.at(0.98 * cos(a), spring + 2.15 + 0.98 * sin(a), 0), g.at(0.98 * cos(b), spring + 2.15 + 0.98 * sin(b), 0), 0.14, 0.2, PALE * 1.03, up=g.z, chip=0.035, m=k.stone, spread=0.04, ends=False)
    for i in range(6):
        a = 2 * pi * i / 6 + pi / 6
        k.beam(g.at(0, spring + 2.15, 0), g.at(0.95 * cos(a), spring + 2.15 + 0.95 * sin(a), 0), 0.09, 0.15, PALE * 1.03, up=g.z, chip=0.025, m=k.stone, spread=0.04, ends=False)
    # The centring stays in until the lime is hard.
    for z in (-0.22, 0.22):
        k.beam(g.at(-half, spring - 0.35, z * 2.2), g.at(half, spring - 0.35, z * 2.2), 0.12, 0.2, OAK, chip=0.01, cut=1.5)
        k.beam(g.at(-half + 0.1, sill, z * 2.2), g.at(-half + 0.1, spring - 0.4, z * 2.2), 0.13, 0.13, OAK, up=g.z, chip=0.01, cut=1.5)
        k.beam(g.at(half - 0.1, sill, z * 2.2), g.at(half - 0.1, spring - 0.4, z * 2.2), 0.13, 0.13, OAK, up=g.z, chip=0.01, cut=1.5)
        k.beam(g.at(-half + 0.2, spring - 0.3, z * 2.2), g.at(0, apex - 0.6, z * 2.2), 0.1, 0.16, OAK, chip=0.01, cut=1.5)
        k.beam(g.at(half - 0.2, spring - 0.3, z * 2.2), g.at(0, apex - 0.6, z * 2.2), 0.1, 0.16, OAK, chip=0.01, cut=1.5)
    saint(k, g.on(-1.05, 0, thick / 2))
    k.solid(g, (-w, w), (-thick / 2, thick / 2), (-0.4, sill))
    # Between it and the house there is only room for boards.
    k.solid(f, (WIDE / 2 - w, WIDE / 2 + w), (-18.98, -17.9), (-0.4, 2.2))
    for i in range(16):
        x = 2.5 + i * 0.55 + r.uniform(-0.1, 0.1)
        k.beam(f.at(x, 0, -18.55 + 0.12 * (i % 3)), f.at(x + r.uniform(-0.12, 0.12), 2.2 + r.uniform(-0.5, 0.4), -18.05), 0.24, 0.035, OLD, chip=0)
    for s in (-1, 1):
        k.solid(g, tuple(sorted((s * half, s * w))), (-thick / 2, thick / 2), (-0.4, 13.0))
