"""The places along the foot of the wall in the north and the east (features/implemented/vertikalitet/M15_vid_murens_fot.md), from the
Stone Gate round to the Old Sluice. Each belongs to somebody who lives across the lane. The parts are in `wallfoot.py`.
"""
from math import cos, pi, radians, sin

import numpy as np

import far
from approach import HEMP as HEMP_
from kit import UP, Side, noise, unit, vec
from wallfoot import (
    BARK, CUT, GREY, SPLIT, STONE, UNDER_PAINT, around, beds, buttress, casks, cordwood, faggots, fence, filled, leaning, line, lumber, many, on_map, place, plain_roof, shed, shore, stair, stop, tuft, weeds,
)

CLAY = vec(0.0569, 0.0513, 0.0408)
# Limewash and paint, by the colour that they are to have, and the plaster that limewash is drawn with.
LIMED, PLASTER = vec(0.55, 0.52, 0.45), vec(0.378, 0.306, 0.182)
RED, BLUE, YELLOW, GREEN, ORANGE = vec(0.38, 0.045, 0.030), vec(0.050, 0.100, 0.23), vec(0.50, 0.33, 0.045), vec(0.055, 0.19, 0.065), vec(0.42, 0.130, 0.030)

def painted(colour, most=3.6, old=True):
    """The brush for oak with a coat of paint. A corner can have no colour over 4 (`pack.py`), and a paint that is lighter keeps its hue."""
    # Out of doors it fades, all but white: a third of it has gone to grey, and it is darker.
    brush = (0.75 * (2 * colour + colour @ vec(0.21, 0.72, 0.07)) / 3 if old else colour) / UNDER_PAINT
    return brush * min(1.0, most / float(brush.max()))


def worn(colour):
    """A coat that has stood in the sun and the rain for years, on what is hacked at every week. White lime keeps its light."""
    grey = float(colour @ vec(0.21, 0.72, 0.07))
    if grey > 0.4:
        return painted(colour)
    return (0.42 * colour + 0.33 * grey + 0.25 * vec(0.150, 0.118, 0.088)) * 0.66 / UNDER_PAINT


# The broken moulds. "The mould is broken, and a recast bell keeps its name" (lore/core_lore/candor_and_churches.md).

# The outside of a bell from its lip to its crown, by the radius of its mouth: how high, how far from the middle.
BELL = ((0.0, 1.0), (0.09, 0.965), (0.28, 0.86), (0.52, 0.735), (0.82, 0.645), (1.12, 0.590), (1.34, 0.555), (1.46, 0.500), (1.53, 0.380), (1.56, 0.200))


def girth(y):
    return float(np.interp(y, *zip(*BELL)))


def bow(cx, cy, rx, ry, a0, a1, n=6):
    """A part of a round letter, as strokes."""
    t = np.linspace(radians(a0), radians(a1), n + 1)
    p = [(cx + rx * cos(a), cy + ry * sin(a)) for a in t]
    return [(*a, *b, 0.15) for a, b in zip(p, p[1:])]


# The letters that bells have: how broad each is, and its strokes from place to place with how thick they are.
LETTERS = dict(
    I=(0.20, [(0.10, 0, 0.10, 1, 0.17)]),
    C=(0.78, bow(0.42, 0.5, 0.40, 0.48, 48, 312, 9)),
    S=(0.62, bow(0.30, 0.735, 0.27, 0.245, 25, 270, 6) + bow(0.30, 0.255, 0.29, 0.245, 90, -155, 6)),
    A=(0.80, [(0.02, 0, 0.40, 1, 0.10), (0.40, 1, 0.78, 0, 0.17), (0.17, 0.34, 0.63, 0.34, 0.09)]),
    T=(0.74, [(0.02, 0.95, 0.72, 0.95, 0.11), (0.37, 0.95, 0.37, 0, 0.17)]),
    R=(0.70, [(0.10, 0, 0.10, 1, 0.17), *bow(0.12, 0.745, 0.46, 0.235, 90, -90, 6), (0.30, 0.50, 0.68, 0.0, 0.16)]),
    P=(0.64, [(0.10, 0, 0.10, 1, 0.17), *bow(0.12, 0.72, 0.48, 0.26, 90, -90, 6)]),
    N=(0.80, [(0.09, 0, 0.09, 1, 0.10), (0.09, 1, 0.71, 0, 0.17), (0.71, 0, 0.71, 1, 0.10)]),
    V=(0.78, [(0.02, 1, 0.39, 0, 0.17), (0.39, 0, 0.76, 1, 0.10)]),
    U=(0.76, [(0.10, 1, 0.10, 0.34, 0.17), *bow(0.38, 0.32, 0.28, 0.30, 180, 360, 6), (0.66, 0.34, 0.66, 1, 0.10)]),
    O=(0.86, bow(0.43, 0.5, 0.39, 0.47, 0, 360, 12)),
    D=(0.80, [(0.10, 0, 0.10, 1, 0.17), *bow(0.12, 0.5, 0.60, 0.47, 90, -90, 8)]),
    M=(0.98, [(0.03, 0, 0.14, 1, 0.09), (0.14, 1, 0.49, 0.12, 0.17), (0.49, 0.12, 0.84, 1, 0.09), (0.84, 1, 0.95, 0, 0.17)]),
    E=(0.62, [(0.10, 0, 0.10, 1, 0.17), (0.10, 0.95, 0.58, 0.95, 0.10), (0.10, 0.50, 0.50, 0.50, 0.09), (0.10, 0.05, 0.60, 0.05, 0.10)]),
)
LETTERS[" "] = (0.42, [])


def cope(k, foot, u, d, size, span, turn, r, text="", old=0.0, lean=0.0, sunk=0.05, tall=1.0, letter=0.19, seed=1):
    """A piece of the mantle of a bell: a thick shell of baked clay that has the bell on its inside, turned about. What stands on the bell
    reads backwards here. `size` is the radius of the mouth, `span` how much is left of the round, in degrees, and it opens towards the lane, turned
    by `turn`. `old` goes from the red of this year to grey with moss."""
    s = foot.side(u, d, turn)
    f = s.frame(0, foot.ground(u, d) - sunk, 0).on(pitch=lean)
    dice = np.random.default_rng(700 + seed)
    n, m, half = (4, 3, radians(span) / 2) if foot.afar else (max(7, round(span / 13)), 9, radians(span) / 2)
    top, thick = size * 1.50 * tall, 0.11 + 0.05 * size
    jag = lambda: 0.0 if foot.afar else dice.uniform(-0.13, 0.13)
    left, right = [-half + jag() for _ in range(m + 1)], [half + jag() for _ in range(m + 1)]
    # It broke lower at its ends.
    crest = [top * (1.0 - 0.30 * abs(2 * i / n - 1) ** 2.2) + (0.0 if foot.afar else dice.uniform(-0.10, 0.07) * size) for i in range(n + 1)]
    crest = [min(c, size * 1.55) for c in crest]
    angle = lambda i, j: left[j] + (right[j] - left[j]) * i / n
    level = lambda i, j: crest[i] * j / m
    at = lambda a, y, out: f.at((size * girth(y / size) + out) * sin(a), y, -(size * girth(y / size) + out) * cos(a))
    red, grey = vec(0.200, 0.088, 0.046), vec(0.135, 0.118, 0.088)
    outer = (red * (1 - old) + grey * old) / CLAY
    inner = (vec(0.060, 0.050, 0.044) * (1 - old) + vec(0.082, 0.076, 0.064) * old) / CLAY
    rough = lambda i, j: thick * (1.0 + 0.30 * float(noise([(i * 1.3, j * 1.1, seed * 3.0)], 81)[0]))
    m_ = k.clay
    for i in range(n):
        for j in range(m):
            c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            for side in (0, 1):
                p = [at(angle(*e), level(*e), rough(*e) if side else 0.0) for e in c]
                mid = [angle(*e) for e in c]
                way = [f.way(sin(a), 0.25, -cos(a)) * (1 if side else -1) for a in mid]
                if side:
                    tones = [0.80 + 0.35 * float(noise([(e[0] * 0.9, e[1] * 0.8, 9.0 + seed)], 82)[0]) for e in c]
                    moss = old > 0.5 and float(noise([(i * 0.7, j * 0.6, 3.0 + seed)], 83)[0]) > 0.12
                    m_.brush = outer * (vec(0.68, 0.84, 0.58) if moss else 1.0)
                else:
                    # Soot, and paler where the metal took the skin off.
                    tones = [0.95 + 0.45 * float(noise([(e[0] * 0.8, e[1] * 0.9, 5.0 + seed)], 84)[0]) for e in c]
                    m_.brush = inner
                m_.shift = np.zeros(2)
                m_.face(p, sum(way), [(a * size * 0.8, -level(*e)) for a, e in zip(mid, c)], way, tones)
    # The broken edge, where one sees how it was built up: fine clay, then coarse with straw.
    edges = [[(0, j) for j in range(m + 1)], [(n, j) for j in range(m + 1)], [(i, m) for i in range(n + 1)]]
    for number, edge in enumerate(edges):
        for a, b in zip(edge, edge[1:]):
            q = [at(angle(*a), level(*a), 0.0), at(angle(*b), level(*b), 0.0), at(angle(*b), level(*b), rough(*b)), at(angle(*a), level(*a), rough(*a))]
            t = angle(*a)
            way = f.way(-cos(t), 0, -sin(t)) if number == 0 else f.way(cos(t), 0, sin(t)) if number == 1 else f.y
            m_.brush, m_.shift = (red * 1.04 * (1 - 0.6 * old) + grey * 0.6 * old) / CLAY * dice.uniform(0.75, 1.08), dice.uniform(0, 1, 2)
            m_.face(q, way, [(0, 0), (0.3, 0), (0.3, 0.15), (0, 0.15)])
    # The bands that the bell has over and under its motto, and the motto, pale with the ash that kept the metal off the clay.
    ash = vec(0.300, 0.262, 0.190) * (1.0 - 0.25 * old)
    y0 = size * 0.80
    right_ = 1.0 if f.x @ np.cross(-f.z, UP) > 0 else -1.0
    inside = lambda a, y: abs(a) < half - 0.16 and y < min(crest) * 0.97 + 0.12
    strips = ((y0 - letter * 0.42, 0.022), (y0 + letter * 1.42, 0.022), (size * 0.20, 0.030), (size * 1.30, 0.018)) if text or size > 0.55 else ((size * 0.75, 0.020), (size * 0.20, 0.024))
    pale = k.dark if foot.afar else k.cut
    for y, wide in strips:
        steps = np.linspace(-half + 0.18, half - 0.18, 5 if foot.afar else max(8, n * 2))
        for a, b in zip(steps, steps[1:]):
            if inside(a, y) and inside(b, y) or foot.afar and y < size:
                pale.brush, pale.shift = ash * 0.75 / (far.DARK if foot.afar else vec(0.353, 0.308, 0.2325)), np.zeros(2)
                pale.quad(at(a, y - wide / 2, -0.007), at(b, y - wide / 2, -0.007), at(b, y + wide / 2, -0.007), at(a, y + wide / 2, -0.007), normal=f.way(-sin(a), 0, cos(a)))
    if text and foot.afar:
        long = sum(LETTERS[c][0] + 0.17 for c in text) * letter * 0.92
        t = min(long / 2 / (size * girth(0.9)), half - 0.2)
        k.dark.brush = ash * 0.42 / far.DARK
        for a, b in ((-t, 0.0), (0.0, t)):
            k.dark.quad(at(a, y0, -0.006), at(b, y0, -0.006), at(b, y0 + letter, -0.006), at(a, y0 + letter, -0.006), normal=f.way(-sin(a), 0, cos(a)))
    elif text:
        x = -sum(LETTERS[c][0] + 0.17 for c in text) / 2 * 0.92
        for c in text:
            wide, strokes = LETTERS[c]
            for x0, v0, x1, v1, thick_ in strokes:
                a, b = np.array(((x + x0 * 0.92), v0)), np.array(((x + x1 * 0.92), v1))
                way = (b - a) / max(np.hypot(*(b - a)), 1e-6)
                off = np.array((-way[1], way[0])) * thick_ / 2
                a, b = a - way * 0.03, b + way * 0.03
                ring = []
                for q in (a + off, b + off, b - off, a - off):
                    y = y0 + q[1] * letter
                    # Backwards: what is on the right of a word is on the left of one who looks into the mould.
                    ring.append((-right_ * q[0] * letter / (size * girth(y / size)), y))
                if all(inside(*q) for q in ring):
                    k.cut.brush, k.cut.shift = ash * dice.uniform(0.85, 1.1) / vec(0.353, 0.308, 0.2325), np.zeros(2)
                    k.cut.face([at(*q, -0.010) for q in ring], f.way(-sin(ring[0][0]), 0, cos(ring[0][0])), [(q[0] * 0.3, -q[1]) for q in ring])
            x += (wide + 0.17) * 0.92
    if foot.afar:
        return
    # What stops a body goes from end to end: nobody creeps into a mould.
    edge = [at(angle(i, j) * 1.02, level(i, j), e) for i in range(n + 1) for j in range(m + 1) for e in (0.0, rough(i, j) + 0.03)]
    ring = on_map(foot, *hull(edge))
    stop(k, foot, ring, f.o[1] - 0.3, f.o[1] + max(crest) + 0.05)


def hull(points):
    """The corners of the smallest ring round some places, seen from above."""
    p = sorted(((float(q[0]), float(q[2])) for q in points))
    turn = lambda o, a, b: (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    out = []
    for row in (p, p[::-1]):
        part = []
        for q in row:
            while len(part) > 1 and turn(part[-2], part[-1], q) <= 0:
                part.pop()
            part.append(q)
        out += part[:-1]
    return [vec(x, 0, z) for x, z in out]


def core(k, foot, u, d, size, tall, r, old=0.0):
    """What stood within the bell: a stump of brick and clay, black where the metal was."""
    f = foot.side(u, d).frame(0, foot.ground(u, d) - 0.05, 0)
    n, rows = (6, 3) if foot.afar else (12, 7)
    y = np.linspace(0, size * 1.45 * tall, rows + 1)
    rings = [(size * girth(v / size) * (0.90 + (0.0 if foot.afar else r.uniform(-0.02, 0.02))), v) for v in y]
    for i, (a, b) in enumerate(zip(rings, rings[1:])):
        k.clay.brush, k.clay.shift = (vec(0.058, 0.044, 0.038) if i % 2 else vec(0.085, 0.052, 0.038)) * (1 + 0.5 * old) / CLAY, np.zeros(2)
        k.lathe(k.clay, f, [a, b], n)
        if not foot.afar:
            k.lathe(k.clay, f, [b, (b[0] - 0.012, b[1])], n)
    k.clay.brush = vec(0.150, 0.070, 0.042) / CLAY
    k.lathe(k.clay, f, [rings[-1], (rings[-1][0] * 0.35, y[-1] + 0.02), (0.0, y[-1] - 0.06)], n)
    if not foot.afar:
        stop(k, foot, around(*foot.xz(u, d), size * 0.98), f.o[1] - 0.3, f.o[1] + y[-1] + 0.05)


def crumbled(m, first, r):
    """What was drawn in `m` since `first` with four corners to each piece gets the light of lumps, not that of cloth."""
    for i in range(first, len(m.p) - 3, 4):
        way = np.cross(m.p[i + 2] - m.p[i], m.p[i + 3] - m.p[i + 1])
        way = unit(way if way @ m.n[i] > 0 else -way)
        tone = r.uniform(0.78, 1.22)
        for j in range(i, i + 4):
            m.n[j], m.c[j] = way, m.c[j] * tone


def shards(k, foot, u, d, wide, high, r, old=0.0, count=50):
    """A heap of broken clay."""
    f = foot.side(u, d).frame(0, foot.ground(u, d) - 0.04, 0)
    red, grey = vec(0.175, 0.080, 0.046), vec(0.120, 0.106, 0.078)
    tone = red * (1 - old) + grey * old
    k.heap(k.clay, f, wide, high, tone * 0.62 / CLAY, n=7 if foot.afar else 12, rings=2 if foot.afar else 4, rough=0.2, seed=int(u))
    if foot.afar:
        return
    for _ in range(count):
        a, t = r.uniform(0, 2 * pi), r.random() ** 0.6
        p = f.at(wide[0] * t * cos(a), high * (1 - t ** 1.7) + 0.03, wide[1] * t * sin(a))
        x = unit(r.normal(size=3) * vec(1, 0.5, 1))
        z = unit(np.cross(x, unit(UP + r.normal(size=3) * 0.55)))
        size = r.uniform(0.09, 0.26)
        up = unit(np.cross(z, x))
        up = up if up[1] > 0 else -up
        black = r.random() < 0.4
        k.clay.brush, k.clay.shift = (vec(0.058, 0.048, 0.042) if black else tone * r.uniform(0.8, 1.35)) / CLAY, np.zeros(2)
        ring = [p - x * size + up * 0.02, p - z * size * 0.7, p + x * size * 0.8 + up * 0.03, p + z * size * r.uniform(0.4, 0.9)]
        k.clay.face(ring, up, [(0, 0), (0.1, 0), (0.1, 0.1), (0, 0.1)])
        k.clay.brush = tone * 0.6 / CLAY
        for q, w in zip(ring, ring[1:] + ring[:1]):
            k.clay.quad(q, w, w - up * 0.05, q - up * 0.05, normal=np.cross(w - q, up) if np.cross(w - q, up) @ ((q + w) / 2 - p) > 0 else -np.cross(w - q, up))
    foot.stops(k, foot.side(u, d), (-wide[0] * 0.98, wide[0] * 0.98), (-wide[1] * 0.98, wide[1] * 0.98), high * 1.25 + 0.15)


@place("wall_moulds", 3)
def moulds(k, foot, r):
    """Where the founders by the wall throw the moulds when a bell has come out of them. The oldest are too heavy to cart away, so they
    are the wall of the yard, with their insides to the lane. Two of them have the mottos of bells that ring in the Lanthorn, and one
    the name of the bell of Saint Maren's. Within lies what has come out of the pit in the last years. Only one of those is still red, for large
    bells are seldom cast (lore/places/03_new_places_and_infrastructure.md)."""
    cope(k, foot, 75.6, 20.0, 1.24, 208, -24, r, "SICCA TRANSIVI", old=0.88, letter=0.205, sunk=0.12, seed=1)
    cope(k, foot, 79.9, 20.4, 1.00, 172, -14, r, "PONDUS", old=0.60, letter=0.215, sunk=0.10, lean=-4, seed=2)
    cope(k, foot, 82.9, 20.5, 1.00, 168, -8, r, "IUSTUM", old=0.55, letter=0.215, sunk=0.16, lean=-3, seed=3)
    # The oldest of them, and no larger than the bell that hangs there.
    cope(k, foot, 91.6, 20.6, 0.60, 182, -20, r, "MAREN", old=0.95, letter=0.15, sunk=0.05, seed=4)
    fence(k, foot, [(71.4, 0.5), (71.4, 19.6), (74.2, 20.1)], "stones", 0.95, r=r)
    fence(k, foot, [(77.1, 20.4), (78.8, 20.5)], "stones", 0.95, r=r)
    fence(k, foot, [(84.1, 20.6), (85.9, 20.7)], "stones", 0.95, r=r)
    fence(k, foot, [(88.9, 20.8), (90.9, 20.8)], "stones", 0.95, r=r)
    fence(k, foot, [(92.35, 20.7), (96.0, 20.5), (96.0, 5.0)], "stones", 0.95, r=r)
    # The smaller ones, and what stood within the bells.
    cope(k, foot, 86.4, 8.4, 0.78, 200, -34, r, old=0.38, seed=5)
    cope(k, foot, 90.6, 3.0, 0.62, 165, -40, r, old=0.32, lean=-10, seed=6)
    cope(k, foot, 92.8, 4.6, 0.46, 190, -20, r, old=0.0, seed=8)
    core(k, foot, 83.6, 5.4, 0.72, 0.9, r, old=0.4)
    core(k, foot, 83.2, 11.0, 0.46, 1.0, r)
    shards(k, foot, 86.0, 2.2, (2.6, 1.7), 1.55, r, old=0.40, count=82)
    shards(k, foot, 89.6, 10.6, (2.1, 1.4), 0.80, r, old=0.20, count=54)
    shards(k, foot, 76.4, 14.4, (1.7, 1.1), 0.45, r, old=0.75, count=26)
    # Clay, straw and dung for the next.
    # Clemence Quern begins her day beside it, and waits for her money (p0091).
    shed(k, foot, 76.32, 5.05, 3.2, back=3.9, front=2.4, roof="thatch", sides=("boards", "low"), within=many(filled("hay", share=0.5, up=0.7), filled("casks", start=0.55, share=0.45)), r=r)
    weeds(k, foot, (72.0, 82.0), (16.2, 19.2), 50, r)
    weeds(k, foot, (71.7, 73.0), (3.4, 18.8), 40, r)
    weeds(k, foot, (74.4, 84.4), (21.3, 22.1), 26, r)


# The muster: "Find three missing muster spearheads" (lore/characters/militia_and_soldier/p00a4_rohese_bram.json).


def spearhead(k, at, way, side, size=1.0, tone=vec(0.150, 0.147, 0.142)):
    """A leaf of iron with its socket, from the open end of that at `at` on towards its point. `side` is the way it is broad."""
    out = np.cross(way, side)
    k.pole(at, at + way * 0.13 * size, 0.021 * size, tone * 0.6 / far.DARK, k.dark, n=5, thin=0.7)
    a, b, c = at + way * 0.11 * size, at + way * 0.20 * size, at + way * 0.44 * size
    for turn in (1, -1):
        for e in (1, -1):
            k.dark.brush, k.dark.shift = tone * (1.25 if e > 0 else 0.75) / far.DARK, np.zeros(2)
            k.dark.face([a, b + side * e * 0.045 * size, c, b + out * turn * 0.012 * size], out * turn + side * e * 0.4, [(0, 0)] * 4)


def rack(k, foot, u, r):
    """The rack of the muster under its roof: fifteen shafts, five to a file, and over them the board where the heads hang, for those are
    counted. The wall behind them is limewashed. Three pegs are empty, and somebody has drawn round what hung there, in black."""
    s, wide, deep = foot.side(), 11.0, 2.30
    _, g = shed(k, foot, u, wide, deep, back=3.95, front=2.75, roof="shakes", sides=("boards", "boards"), r=r, reach=0.55, bay=3.6)
    # The boards stand clear of the wall, for one of its piers is behind them.
    face, tone = s.moved(0.56), GREY * 1.35
    places = [u + 1.0 + 0.58 * i + 0.55 * (i // 5) for i in range(15)]
    # The heads that are gone: two beside each other in the second file, and one in the third.
    gone = (6, 7, 11)
    if foot.afar:
        far.flat(k.oak, face, (u + 0.12, u + wide - 0.12), (g + 0.05, g + 2.95), 0.02, painted(LIMED * 0.72, old=False), 0)
        for p in places:
            far.flat(k.oak, face, (p - 0.04, p + 0.04), (g + 0.1, g + 1.72), 0.10, SPLIT * 0.75)
        return
    # The boards behind, and the one with the pegs. They are limewashed, and the iron is dark: under the roof one has to see from the lane that
    # the row has gaps.
    k.oak.brush, k.oak.shift = GREY * 0.25, np.zeros(2)
    k.oak.quad(face.at(u + 0.12, g, -0.035), face.at(u + wide - 0.12, g, -0.035), face.at(u + wide - 0.12, g + 2.95, -0.035), face.at(u + 0.12, g + 2.95, -0.035), normal=s.out)
    a = u + 0.12
    while a < u + wide - 0.14:
        b = min(a + r.uniform(0.18, 0.28), u + wide - 0.12)
        k.plain(k.plaster, face.frame(0, g, 0), (a + 0.003, b - 0.003), (0.05, 2.95), (-0.03, 0.0), LIMED * r.uniform(1.00, 1.16) / PLASTER, skip="blrd")
        a = b
    k.beam(face.at(u + 0.15, g + 2.42, 0.03), face.at(u + wide - 0.15, g + 2.42, 0.03), 0.05, 0.24, LIMED * 1.02 / PLASTER, up=UP, chip=0.012, cut=2.5, m=k.plaster)
    for y, d in ((1.32, 0.17), (0.16, 0.42)):
        k.beam(face.at(u + 0.15, g + y, d - 0.04), face.at(u + wide - 0.15, g + y, d - 0.04), 0.09, 0.09, tone, chip=0.01, cut=2.5)
    for i, p in enumerate(places):
        # The shaft in its notch, with a tapered end that waits for its head.
        lean = r.uniform(-0.03, 0.03)
        k.pole(face.at(p, g + 0.04, 0.50), face.at(p + lean, g + 1.58, 0.155), 0.0185, SPLIT * r.uniform(1.0, 1.35), n=6, thin=0.80)
        k.beam(face.at(p + 0.05, g + 1.32, 0.13), face.at(p + 0.05, g + 1.32, 0.24), 0.02, 0.05, tone * 0.9, chip=0, ends=True)
        # Its peg.
        k.pole(face.at(p + 0.02, g + 2.46, 0.04), face.at(p + 0.02, g + 2.50, 0.17), 0.013, SPLIT * 0.6, n=5)
        if i in gone:
            # What is left of it: its outline in black, from the peg down, on the board and on the wall under it.
            c = [(0.0, 0.03), (0.026, 0.02), (0.024, -0.13), (0.062, -0.25), (0.0, -0.54), (-0.062, -0.25), (-0.024, -0.13), (-0.026, 0.02)]
            k.dark.brush, k.dark.shift = vec(0.012, 0.011, 0.010) / far.DARK, np.zeros(2)
            for (x0, y0), (x1, y1) in zip(c, c[1:] + c[:1]):
                (x0, y0), (x1, y1) = (np.array(e) * 1.12 for e in ((x0, y0), (x1, y1)))
                way = np.array((x1 - x0, y1 - y0)) / np.hypot(x1 - x0, y1 - y0) * 0.011
                q = [(x0 - way[0] - way[1], y0 - way[1] + way[0]), (x1 + way[0] - way[1], y1 + way[1] + way[0]), (x1 + way[0] + way[1], y1 + way[1] - way[0]), (x0 - way[0] + way[1], y0 - way[1] - way[0])]
                k.dark.face([face.at(p + 0.02 + x, g + 2.44 + y, 0.060 if (y0 + y1) / 2 > -0.14 else 0.005) for x, y in q], s.out, [(0, 0)] * 4)
            # A stroke of charcoal under it for every muster that it was not there.
            for j in range(7 if i != 11 else 4):
                x = p - 0.07 + 0.030 * j
                k.dark.quad(face.at(x, g + 1.66, 0.004), face.at(x + 0.011, g + 1.66, 0.004), face.at(x + 0.018, g + 1.76, 0.004), face.at(x + 0.007, g + 1.76, 0.004), normal=s.out)
        else:
            spearhead(k, face.at(p + 0.02, g + 2.47, 0.115), unit(s.way(r.uniform(-0.05, 0.05), -1, -0.10)), s.along, 1.30, vec(0.040, 0.041, 0.043) * r.uniform(0.8, 1.2))
    # The roll of the files: a board with a row of notches for each, and a stool for whoever counts.
    f = face.frame(u + wide - 1.05, g + 1.35, 0.03).on(roll=2)
    k.plain(k.oak, f, (-0.30, 0.30), (0.0, 0.62), (0.0, 0.03), SPLIT * 0.85, skip="b")
    for j in range(3):
        for i in range(5):
            k.dark.brush = vec(0.35, 0.27, 0.2)
            k.dark.quad(*(f.at(-0.21 + 0.085 * i + x, 0.12 + 0.17 * j + y, 0.032) for x, y in ((0, 0), (0.016, 0), (0.016, 0.10), (0, 0.10))), normal=f.z)
    q = s.frame(u + wide - 1.5, foot.under_side(s, u + wide - 1.5, 1.35) - 0.01, 1.35)
    k.plain(k.oak, q, (-0.17, 0.17), (0.40, 0.45), (-0.15, 0.15), GREY * 1.4)
    for x in (-0.12, 0.12):
        for z in (-0.10, 0.10):
            k.pole(q.at(x * 1.25, 0, z * 1.25), q.at(x, 0.41, z), 0.02, GREY * 1.2, n=4)


def pell(k, foot, u, d, r, paint, hat=False):
    """A post that one learns to thrust at. It is wrapped in straw rope, and hewn thin at the height of a breast. From there up it has the
    colour of those who drill at it."""
    f = foot.side(u, d, r.uniform(-20, 20) if not foot.afar else 0).frame(0, foot.ground(u, d), 0)
    if foot.afar:
        k.beam(f.at(0, -0.2, 0), f.at(0, 0.85, 0), 0.24, 0.24, BARK * 1.6, up=f.z, chip=0, ends=False)
        k.beam(f.at(0, 0.85, 0), f.at(0, 1.85, 0), 0.24, 0.24, (worn(paint) * 0.6 + vec(0.150, 0.118, 0.088) / UNDER_PAINT * 0.4) * 0.85, up=f.z, chip=0)
        return
    foot.stops(k, foot.side(u, d), (-0.25, 0.25), (-0.25, 0.25), 2.15)
    lean = r.uniform(-0.05, 0.05)
    k.tint(k.oak, BARK * 1.7, 0.1)
    k.lathe(k.oak, f, [(0.15, -0.3), (0.145, 0.85)], 8)
    # The coat is thin and years old. It is gone where the blows land and the rain stands, and on the edges, and what is left has dulled.
    dice, coat, bare = np.random.default_rng(int(u * 10)), worn(paint), vec(0.150, 0.118, 0.088) / UNDER_PAINT
    rings = [(0.146, 0.85), (0.127, 0.97), (0.108, 1.10), (0.105, 1.21), (0.104, 1.32), (0.122, 1.42), (0.140, 1.52), (0.139, 1.68), (0.138, 1.84 + lean), (0.0, 1.88)]
    gone = (0.35, 0.45, 0.60, 0.75, 0.70, 0.45, 0.20, 0.30, 0.65)
    for (e0, y0), (e1, y1), share in zip(rings, rings[1:], gone):
        for i in range(8):
            a, b = 2 * pi * i / 8, 2 * pi * (i + 1) / 8
            q = [f.at(e0 * cos(a), y0, e0 * sin(a)), f.at(e0 * cos(b), y0, e0 * sin(b)), f.at(e1 * cos(b), y1, e1 * sin(b)), f.at(e1 * cos(a), y1, e1 * sin(a))]
            left = float(np.clip(1.15 - share * dice.uniform(0.2, 1.5), 0.12, 1.0))
            k.oak.brush, k.oak.shift = (coat * left + bare * (1 - left)) * dice.uniform(0.86, 1.10), vec(0.13 * i, 0.0)
            lift = (e0 - e1) / max(y1 - y0, 0.02)
            k.oak.face(q, f.way(cos((a + b) / 2), lift, sin((a + b) / 2)), [(0.11 * i, -y0), (0.11 * i + 0.11, -y0), (0.11 * i + 0.11, -y1), (0.11 * i, -y1)], [f.way(cos(c), lift, sin(c)) for c in (a, b, b, a)])
    for y in np.arange(0.52, 0.84, 0.045):
        k.lashing(f.at(0, y, 0), f.y, 0.162, 0.040, vec(0.42, 0.33, 0.19) * r.uniform(0.8, 1.1))
    for _ in range(9):
        a, y = r.uniform(0, 2 * pi), r.uniform(1.0, 1.5)
        out = f.way(cos(a), 0, sin(a))
        x = f.way(-sin(a), 0, cos(a))
        p = f.at(0, y, 0) + out * 0.130
        k.tint(k.oak, SPLIT * 1.1, 0.1)
        k.oak.face([p - x * 0.02, p + x * 0.02 + UP * 0.02, p + x * 0.015 + UP * 0.10 + out * 0.02, p - x * 0.015 + UP * 0.09], out, [(0, 0), (0.04, 0), (0.04, 0.1), (0, 0.1)])
    if hat:
        # Somebody has given this one an old iron hat, with a dent for each year.
        k.tint(k.iron, vec(2.3, 2.0, 1.7), 0.05)
        k.lathe(k.iron, f.on(0.01, 1.80, 0, roll=7), [(0.225, 0.0), (0.235, 0.015), (0.150, 0.055), (0.140, 0.13), (0.09, 0.20), (0.0, 0.225)], 10)


@place("wall_muster", 1)
def muster(k, foot, r):
    """Where the muster drills, before the rounds of lime that the masons of the wall have painted for it. Those who have it for a trade
    live in this quarter, and the files of the other wards come here."""
    rack(k, foot, 270.4, r)
    # A post for each ward that comes: Wick, Cloth, Cinder, Weigh, Reed, and Bell-and-Sluice.
    paints = (YELLOW, BLUE, RED, LIMED, GREEN, ORANGE)
    for i, (u, d) in enumerate(((253.4, 9.6), (257.6, 9.2), (261.8, 9.7), (253.0, 13.6), (257.4, 13.9), (261.6, 13.5))):
        pell(k, foot, u, d, r, paints[i], hat=i == 4)
    # A bank of turf at the end, so that nothing thrown goes on into the house behind.
    s, g = foot.side(283.3, 0.0), foot.spans(foot.side(), (282.0, 284.5), (3.0, 13.0))
    ds = np.linspace(3.0, 13.0, 3 if foot.afar else 8)
    prof = [(-1.05, -0.05), (-0.45, 0.95), (0.15, 1.12), (0.75, 0.75), (1.10, -0.05)]
    for a, b in zip(ds, ds[1:]):
        for (x0, y0), (x1, y1) in zip(prof, prof[1:]):
            q = [s.at(x, foot.under_side(s, x, d) + y * (1.0 if foot.afar else 1 + 0.10 * float(noise([(d * 0.8, x, 2.0)], 91)[0])), d) for x, y, d in ((x0, y0, a), (x1, y1, a), (x1, y1, b), (x0, y0, b))]
            way = np.cross(q[1] - q[0], q[3] - q[0])
            k.dark.brush, k.dark.shift = (vec(0.044, 0.050, 0.022) if y0 > 0 else vec(0.056, 0.044, 0.027)) / far.DARK * (1 if foot.afar else r.uniform(0.85, 1.15)), np.zeros(2)
            k.dark.face(q, way if way[1] > 0 else -way, [(0, 0)] * 4)
    for e, way in ((ds[0], -1), (ds[-1], 1)):
        k.dark.brush = vec(0.054, 0.043, 0.027) / far.DARK
        k.dark.face([s.at(x, foot.under_side(s, x, e) + y, e) for x, y in prof], s.out * way, [(0, 0)] * len(prof))
    foot.stops(k, s, (-0.98, 1.02), (2.95, 13.05), 1.35)
    weeds(k, foot, (282.6, 283.9), (3.2, 12.8), 34, r, tall=(0.9, 1.35))
    # A log by the lane, where one waits for his file and others look on.
    a, b = foot.p(266.2, 17.8, 0.21), foot.p(271.8, 17.5, 0.23)
    k.pole(a, b, 0.22, BARK * 1.5, n=5 if foot.afar else 9, thin=0.88)
    foot.stops(k, foot.side(), (266.1, 271.9), (17.25, 18.08), 0.55)
    fence(k, foot, [(249.0, 0.5), (249.0, 15.6), (252.6, 16.2)], "rails", 1.2, r=r)
    fence(k, foot, [(276.0, 16.6), (281.6, 16.6)], "rails", 1.2, r=r)
    weeds(k, foot, (249.2, 250.4), (1.0, 15.0), 46, r)
    weeds(k, foot, (251.0, 269.0), (0.55, 1.1), 40, r)
    # The watch goes up here.
    stair(k, foot, 228.6, r, under="door")
    buttress(k, foot, 205.2, r, time="old", high=9.0)


# The gates of the river. The machinery of the Old Sluice was taken out when the Cut was filled (lore/places/02_canonical_gazetteer.md).


def paddle(k, foot, u, r, wide=4.7, high=6.3, lean=2.05, turn=0.0, slip=0.0, seed=1, worn=False):
    """A sluice gate of oak that leans on the wall: planks as thick as a hand between two posts, three ribs and a brace, straps of iron, and
    the marks of the water that stood against it. In one post is a ring. Returns where a line can be made fast in that, as (u, d, how high over the ground)."""
    g = foot.ground(u, lean)
    tilt = np.degrees(np.arctan2(lean - 0.25, high))
    f = foot.side(u, lean + 0.1, turn).frame(0, g - 0.06, 0).on(pitch=-tilt, roll=slip)
    # The pitch of a frame can go either way round: the head has to lie at the wall.
    if (f.at(0, high, 0) - f.o) @ foot.side().out > 0:
        f = foot.side(u, lean + 0.1, turn).frame(0, g - 0.06, 0).on(pitch=tilt, roll=slip)
    dice, half = np.random.default_rng(800 + seed), wide / 2
    front = f.z if f.z @ foot.side().out > 0 else -f.z
    at = lambda x, y, z: f.at(x, y, 0) + front * z
    # Green and black where the river stood, a pale line of silt at each height that it kept, and silver above.
    def stain(y, x=0.0):
        t = y / high + 0.03 * float(noise([(x * 0.7, y * 0.6, seed)], 95)[0])
        return vec(0.50, 0.62, 0.40) * 0.62 if t < 0.24 else vec(0.62, 0.66, 0.50) * 0.80 if t < 0.52 else vec(1.0, 1.0, 0.98) * 1.10
    base = GREY * 1.10
    foot.stops(k, foot.side(u, 0.0, turn), (-half - 0.35, half + 0.35), (0.0, lean + 0.62), high * 0.93)
    # The ring is in the post where `u` is less.
    post_ = min((-half + 0.14, half - 0.14), key=lambda x: float(at(x, 3.9, 0) @ foot.side().along))
    held = at(post_, 3.9, 0.27)
    end = held - UP * 0.17
    fast = (*foot_of(foot, end[0] + foot.middle[0], end[2] + foot.middle[1]), float(end[1] - foot.under(end)))
    if foot.afar:
        for y0, y1 in ((0, high * 0.24), (high * 0.24, high * 0.52), (high * 0.52, high)):
            k.oak.brush, k.oak.shift = base * stain((y0 + y1) / 2) * 0.80, np.zeros(2)
            k.oak.quad(at(-half, y0, 0.06), at(half, y0, 0.06), at(half, y1, 0.06), at(-half, y1, 0.06), normal=front, long=0)
        for x in (-half + 0.15, half - 0.15):
            k.oak.brush = base * 0.9
            k.oak.quad(at(x - 0.15, 0, 0.22), at(x + 0.15, 0, 0.22), at(x + 0.15, high, 0.22), at(x - 0.15, high, 0.22), normal=front)
        for y in (0.45, high * 0.36, high * 0.67, high - 0.35):
            k.oak.quad(at(-half, y - 0.14, 0.24), at(half, y - 0.14, 0.24), at(half, y + 0.14, 0.24), at(-half, y + 0.14, 0.24), normal=front, long=0)
        for x in (-half, half):
            k.oak.quad(at(x, 0, -0.1), at(x, 0, 0.22), at(x, high, 0.22), at(x, high, -0.1), normal=f.x * np.sign(x))
        return fast
    k.pole(at(post_, 3.9, 0.20), at(post_, 3.9, 0.30), 0.022, vec(2.2, 1.35, 0.85), k.iron, n=5)
    turns = [held + (f.x * cos(t) - UP * (1 + sin(t))) * 0.085 for t in np.linspace(0, 2 * pi, 10)]
    for p, q in zip(turns, turns[1:]):
        k.pole(p, q, 0.012, vec(2.2, 1.35, 0.85), k.iron, n=4, thin=1.0, ends=False)
    y = 0.02
    while y < high - 0.04:
        e = min(y + dice.uniform(0.26, 0.40), high)
        e = high if high - e < 0.12 else e
        gap = 0.012 if dice.random() > 0.12 else 0.035
        parts = np.linspace(-half + 0.06, half - 0.06, 7)
        shift, tone = dice.uniform(0, 1, 2), dice.uniform(0.80, 1.18)
        for a, b in zip(parts, parts[1:]):
            k.oak.brush, k.oak.shift = base * stain((y + e) / 2, a) * tone, shift
            z = 0.06 + dice.uniform(-0.006, 0.006)
            q = [(a, y + gap / 2), (b, y + gap / 2), (b, e - gap / 2), (a, e - gap / 2)]
            k.oak.face([at(*c, 0.06) for c in q], front, [(c[1], -c[0]) for c in q], tones=[0.85, 0.85, 1.0, 1.0])
        k.oak.brush = base * 0.35
        k.oak.quad(at(-half + 0.06, e - gap / 2, 0.06), at(half - 0.06, e - gap / 2, 0.06), at(half - 0.06, e - gap / 2, -0.02), at(-half + 0.06, e - gap / 2, -0.02), normal=f.y)
        y = e
    # Behind the joints it is dark, and its back lies in the shade of the wall.
    k.oak.brush = base * 0.22
    k.oak.quad(at(-half, 0, -0.03), at(half, 0, -0.03), at(half, high, -0.03), at(-half, high, -0.03), normal=front)
    k.oak.quad(at(-half, 0, -0.05), at(half, 0, -0.05), at(half, high, -0.05), at(-half, high, -0.05), normal=-front)
    def bar(p, q, w, t, z, tone):
        n = max(2, round(float(np.hypot(q[0] - p[0], q[1] - p[1])) / 1.0))
        for i in range(n):
            a, b = (np.array(p) + (np.array(q) - np.array(p)) * (i + e) / n for e in (0, 1))
            k.beam(at(*a, z), at(*b, z), w, t, base * stain((a[1] + b[1]) / 2, a[0]) * tone, up=front, chip=0.022, spread=0.03, ends=i in (0, n - 1))
    for x in (-half + 0.14, half - 0.14):
        bar((x, -0.05), (x, high + 0.35), 0.30, 0.26, 0.11, 1.0)
    for y in (0.45, high * 0.36, high * 0.67, high - 0.32):
        bar((-half - 0.02, y), (half + 0.02, y), 0.28, 0.20, 0.20, 0.95)
    bar((-half + 0.35, 0.70), (half - 0.35, high * 0.64), 0.20, 0.12, 0.15, 0.9)
    # Iron: straps round the ribs, the rack by which it was lifted, and a ring that a line can go to.
    for y in (0.45, high * 0.36, high * 0.67, high - 0.32):
        for x in (-half + 0.14, half - 0.14):
            k.plain(k.iron, Side(at(x, y, 0.31), f.x, front).frame(), (-0.20, 0.20), (-0.05, 0.05), (0.0, 0.018), vec(2.2, 1.35, 0.85), skip="b")
            for e in (-0.13, 0.13):
                k.plain(k.iron, Side(at(x + e, y, 0.325), f.x, front).frame(), (-0.025, 0.025), (-0.025, 0.025), (0.0, 0.025), vec(2.4, 1.5, 0.95), skip="b")
    k.beam(at(0, high * 0.52, 0.13), at(0, high + 0.95, 0.13), 0.16, 0.09, vec(2.1, 1.3, 0.85), up=front, chip=0, m=k.iron)
    for y in np.arange(high * 0.70, high + 0.9, 0.16):
        k.plain(k.iron, Side(at(0.08, y, 0.13), f.x, front).frame(), (0.0, 0.07), (-0.035, 0.035), (-0.045, 0.045), vec(2.0, 1.25, 0.8), skip="l")
    # Lines of silt.
    for t in (0.24, 0.40, 0.52):
        xs = np.linspace(-half + 0.32, half - 0.32, 9)
        for a, b in zip(xs, xs[1:]):
            y0, y1 = (high * t + 0.05 * float(noise([(x * 1.4, t * 9, seed)], 96)[0]) for x in (a, b))
            k.dark.brush, k.dark.shift = vec(0.200, 0.180, 0.135) / far.DARK * 0.62, np.zeros(2)
            k.dark.quad(at(a, y0 - 0.02, 0.071), at(b, y1 - 0.02, 0.071), at(b, y1 + 0.02, 0.071), at(a, y0 + 0.02, 0.071), normal=front)
    if worn:
        # Children slide down it, and have since their grandmothers were small.
        x, w = half - 0.95, 0.24
        for y0, y1 in zip(np.linspace(0.62, high * 0.35, 7), np.linspace(0.62, high * 0.35, 7)[1:]):
            k.oak.brush, k.oak.shift = SPLIT * 0.62, np.zeros(2)
            k.oak.quad(at(x - w, y0, 0.073), at(x + w, y0, 0.073), at(x + w, y1, 0.073), at(x - w, y1, 0.073), normal=front)
    return fast


def windlass(k, foot, u, d, r, size=1.05):
    """The iron wheel that lifted them."""
    s, g = foot.side(u, d, -32), foot.ground(u, d)
    f = s.frame(0, g + size * 0.94, 0).on(pitch=-13, roll=9)
    n, rust = 10 if foot.afar else 20, vec(2.2, 1.35, 0.85)
    ring = lambda e, z: [f.at(e * cos(2 * pi * i / n), e * sin(2 * pi * i / n), z) for i in range(n)]
    a, b, c, e = ring(size, 0.05), ring(size, -0.05), ring(size * 0.88, 0.05), ring(size * 0.88, -0.05)
    for i in range(n):
        j, way = (i + 1) % n, f.way(cos(2 * pi * (i + 0.5) / n), sin(2 * pi * (i + 0.5) / n), 0)
        k.iron.brush, k.iron.shift = rust * (1 if foot.afar else r.uniform(0.85, 1.15)), np.zeros(2)
        k.iron.quad(a[i], a[j], b[j], b[i], normal=way)
        k.iron.quad(c[i], c[j], e[j], e[i], normal=-way)
        k.iron.quad(a[i], a[j], c[j], c[i], normal=f.z)
        k.iron.quad(b[i], b[j], e[j], e[i], normal=-f.z)
    for i in range(6):
        t = 2 * pi * i / 6
        k.beam(f.at(0, 0, 0), f.at(size * 0.9 * cos(t), size * 0.9 * sin(t), 0), 0.07, 0.05, rust, up=f.z, chip=0, m=k.iron, ends=False)
    if not foot.afar:
        k.pole(f.at(0, 0, -0.14), f.at(0, 0, 0.22), 0.11, rust * 0.9, k.iron, n=8, thin=1.0)
        foot.stops(k, s, (-size - 0.05, size + 0.05), (-0.42, 0.42), size * 2.05)


def washing(k, foot, places, r, seed, share=0.85, big=1.0):
    """Lines from post to post, or to an iron ring: `places` are (u, d, how high over the ground). Sheets and shirts, that almost reach the grass."""
    from approach import CANVAS, HEMP, MADDER, UNDYED, WOAD

    dice = np.random.default_rng(seed)
    dyes = [UNDYED * 1.25, UNDYED * 1.10, UNDYED * 1.3, UNDYED * 0.95, WOAD * 1.1, MADDER, UNDYED * 1.2]
    for (u0, d0, h0), (u1, d1, h1) in zip(places, places[1:]):
        a, b = foot.p(u0, d0, h0), foot.p(u1, d1, h1)
        s, long = foot.plane(*on_map(foot, a, b))
        sag = 0.030 * long
        at = lambda t: a + (b - a) * t - UP * sag * 4 * t * (1 - t)
        if not foot.afar:
            k.rope([at(t) for t in np.linspace(0, 1, 9)], 0.011, HEMP * 1.2, n=4)
        t = 0.05
        while t < 0.95:
            wide = dice.uniform(0.6, 1.9) * big
            down = min(dice.uniform(1.3, 2.2), at(t)[1] - foot.under(at(t)) - 0.25)
            dye, skip = dyes[int(dice.integers(len(dyes)))], dice.random() > share
            e = t + wide / long
            if e > 0.96:
                break
            if not skip:
                phase = dice.uniform(0, 6)
                m, rows = (1, 1) if foot.afar else (max(3, round(wide / 0.26)), max(3, round(down / 0.315)))
                # The picture of canvas is of coarse stuff with seams: here it is a third as large, and goes to and fro between two of them.
                weave = lambda x, y: (x * wide * 2.0 / 0.7, 2.0 * (0.39, 0.82)[round(y * rows) % 2])
                spot = lambda x, y, way: at(t + (e - t) * x) - UP * (down * y + 0.01) + s.out * (0.07 * y * sin(7.0 * wide * x + phase) + 0.16 * y * y + 0.003 * way if not foot.afar else 0.05 * y + 0.003 * way)
                for ix in range(m):
                    for iy in range(rows):
                        c = [(ix / m, iy / rows), ((ix + 1) / m, iy / rows), ((ix + 1) / m, (iy + 1) / rows), (ix / m, (iy + 1) / rows)]
                        for way in (1, -1):
                            for tri in (c[:3], [c[0], *c[2:]]):
                                k.cloth.brush, k.cloth.shift = dye / CANVAS, np.zeros(2)
                                k.cloth.face([spot(*q, way) for q in tri], s.out * way, [weave(*q) for q in tri], tones=[0.92 + 0.14 * sin(7.0 * wide * q[0] + phase) * way for q in tri])
            t = e + dice.uniform(0.05, 0.35) / long


def post(k, foot, u, d, high, r, thick=0.10, arm=True):
    """A post for the lines, with a bar across its head."""
    f = foot.side(u, d, 25).frame(0, foot.ground(u, d), 0)
    k.pole(f.at(0, -0.4, 0), f.at(0, high, 0), thick, GREY * 1.15, n=4 if foot.afar else 8, thin=0.8)
    if arm:
        k.beam(f.at(-0.6, high - 0.12, 0), f.at(0.6, high - 0.12, 0), 0.09, 0.10, GREY * 1.1, chip=0 if foot.afar else 0.012)
    foot.stops(k, foot.side(u, d), (-0.14, 0.14), (-0.14, 0.14), high)


@place("wall_river_gates", 3)
def river_gates(k, foot, r):
    """The two gates that shut the river out of the Cut, till there was no river to shut out. Nobody would pay to have them carted away.
    Now a laundress has her lines from the rings in them."""
    # One on each side of a pier of the wall.
    # The nearer one stands steeper, for Renn Rusk begins his day before it, with mud on his coat (p004d).
    ring = paddle(k, foot, 403.2, r, lean=1.57, seed=1, worn=True)
    paddle(k, foot, 411.0, r, wide=4.6, high=6.0, lean=2.5, turn=5, slip=-3.5, seed=2)
    windlass(k, foot, 396.6, 3.7, r)
    # No line goes along the lane: it would hide the gates from whoever comes there.
    for u, d, high in ((376.0, 4.2, 3.10), (387.0, 8.6, 3.34)):
        post(k, foot, u, d, high, r)
    # The line hangs over the heads of all. A sheet stops nobody.
    washing(k, foot, [(376.0, 4.2, 2.98), (387.0, 8.6, 3.18), ring], r, 5)
    # Her copper, under a roof of boards, with a tub and wood.
    def boil(k, foot, s, u, d, high, r):
        c, b = u[0] + 1.0, d[1] - 0.95
        f = s.frame(c, foot.under_side(s, c, b), b)
        k.tint(k.stone, STONE * 0.8, 0.05)
        k.lathe(k.stone, f, [(0.66, -0.1), (0.60, 0.72), (0.50, 0.74)], 6 if foot.afar else 12)
        k.tint(k.clay, vec(0.200, 0.100, 0.050) / CLAY, 0.04)
        k.lathe(k.clay, f, [(0.56, 0.72), (0.57, 0.84), (0.50, 0.85), (0.46, 0.62), (0.0, 0.60)], 6 if foot.afar else 14)
        if not foot.afar:
            k.dark.brush = vec(0.12, 0.10, 0.09)
            k.dark.quad(f.at(-0.17, 0.02, 0.655), f.at(0.17, 0.02, 0.655), f.at(0.17, 0.32, 0.635), f.at(-0.17, 0.32, 0.635), normal=f.z)
            k.barrel(s.frame(u[1] - 0.75, foot.under_side(s, u[1] - 0.75, d[1] - 0.5), d[1] - 0.5), 0.42, 0.52, GREY * 1.5, full=vec(0.10, 0.11, 0.11), n=12, solid=False)
    shed(k, foot, 379.6, 4.6, 3.0, back=3.5, front=2.3, roof="boards", sides=("boards", "low"), within=boil, r=r)
    cordwood(k, foot, (385.0, 387.6), (0.6, 1.6), 1.2, r)
    buttress(k, foot, 368.4, r, time="rains", high=7.8, wide=2.0, toothed=True)
    weeds(k, foot, (400.4, 413.6), (2.3, 3.2), 64, r, tall=(0.15, 0.5))
    weeds(k, foot, (375.0, 398.0), (0.6, 14.0), 120, r, tall=(0.06, 0.20))


# What the masons of the wall have in hand.


def centring(k, foot, u0, u1, spring, deep, r, laid=7, stones=13):
    """An arch between two piers, on its centring of new timber. The stones have come up on one side and stop there."""
    s, g = foot.side(), foot.spans(foot.side(), (u0, u1), (0.0, deep))[1]
    c, half, y0 = (u0 + u1) / 2, (u1 - u0) / 2, g + spring
    at = lambda t, e, d: s.at(c - (half + e) * cos(t), y0 + (half + e) * 0.86 * sin(t), d)
    foot.stops(k, s, (u0 - 0.50, u1 + 0.50), (0.0, deep + 0.06), spring + half + 0.6)
    turn = np.linspace(0, pi, 6 if foot.afar else 14)
    for d in (0.25, deep - 0.18):
        for a, b in zip(turn, turn[1:]):
            k.beam(at(a, -0.16, d), at(b, -0.16, d), 0.10, 0.22, SPLIT * 0.95, up=s.out, chip=0, ends=False)
        k.beam(s.at(u0 - 0.02, y0 - 0.10, d), s.at(u1 + 0.02, y0 - 0.10, d), 0.12, 0.20, SPLIT * 0.9, chip=0)
        k.beam(s.at(c, y0, d), at(pi / 2, -0.2, d), 0.12, 0.12, SPLIT * 0.85, up=s.out, chip=0, ends=False)
        for e in (-1, 1):
            k.beam(s.at(c + e * 0.10, y0 + 0.05, d), at(pi / 2 + e * 0.75, -0.2, d), 0.10, 0.11, SPLIT * 0.85, up=s.out, chip=0, ends=False)
            # And what carries it: a post on wedges at each pier.
            k.beam(s.at(c + e * (half - 0.16), foot.under_side(s, c + e * (half - 0.16), d), d), s.at(c + e * (half - 0.16), y0 - 0.2, d), 0.17, 0.17, SPLIT * 0.8, up=s.out, chip=0 if foot.afar else 0.015, ends=False)
    if not foot.afar:
        for t in np.linspace(0.04, pi - 0.04, 24):
            k.beam(at(t, -0.03, 0.08), at(t, -0.03, deep - 0.02), 0.13, 0.045, SPLIT * r.uniform(0.8, 1.15), up=at(t, 1, 0) - at(t, 0, 0), chip=0)
    order = [*range(laid - 2), stones - 1, stones - 2]
    for i in order:
        a, b = pi * i / stones + 0.006, pi * (i + 1) / stones - 0.006
        k.tint(k.cut, CUT * 1.12, 0.10)
        tall = 0.46 if foot.afar else r.uniform(0.42, 0.50)
        ring = [at(a, 0.0, 0), at(b, 0.0, 0), at(b, tall, 0), at(a, tall, 0)]
        front = [q + s.out * (deep + 0.02) for q in ring]
        k.cut.face(front, s.out, [((q - s.o) @ s.along, -q[1]) for q in front])
        for (p, q), way in (((3, 2), at((a + b) / 2, 1, 0) - at((a + b) / 2, 0, 0)), ((1, 2), at(b, 0, 0) - at(a, 0, 0)), ((0, 3), at(a, 0, 0) - at(b, 0, 0))):
            k.cut.quad(front[p], front[q], ring[q], ring[p], normal=way)


def sheers(k, foot, u, d, r, high=6.2):
    """Three legs with a rope and a block of stone in the air."""
    f = foot.side(u, d).frame(0, foot.ground(u, d), 0)
    head = f.at(0, high, 0)
    for x, z in ((-1.9, 0.9), (1.9, 0.9), (0.0, -2.0)):
        a = f.at(x, 0, z)
        a[1] = foot.under(a) - 0.1
        k.pole(a, head + unit(head - a) * 0.35, 0.095, SPLIT * 0.62, n=4 if foot.afar else 8, thin=0.75)
        foot.stops(k, foot.side(*((u + x, d + z) if f.x @ foot.side().along > 0 else (u - x, d + z))), (-0.62, 0.62), (-0.45, 0.45), 2.7)
    foot.stops(k, foot.side(u, d), (-0.62, 0.62), (-0.62, 0.62), 3.2)
    y = 1.35
    g = f.on(0, y, 0, turn=24)
    if foot.afar:
        k.plain(k.cut, g, (-0.45, 0.45), (0, 0.55), (-0.30, 0.30), CUT * 1.0)
        return
    k.lashing(head, UP, 0.17, 0.32, vec(0.45, 0.35, 0.22))
    k.block(g, (-0.45, 0.45), (0, 0.55), (-0.30, 0.30), CUT * 1.1, 0.025)
    top = f.at(0, y + 1.35, 0)
    for x in (-0.3, 0.3):
        k.rope([g.at(x, 0.56, 0), top], 0.016)
    k.pulley(f.on(0, y + 1.50, 0), 0.13)
    k.pulley(f.on(0, high - 0.45, 0), 0.13)
    for e in (-0.05, 0.05):
        k.rope([f.at(e, y + 1.55, 0), f.at(e, high - 0.45, 0)], 0.014)
    end = foot.p(u + 1.7, d + 2.5, 0.35)
    foot.stops(k, foot.side(u + 1.7, d + 2.5), (-0.12, 0.12), (-0.12, 0.12), 0.7)
    k.rope([f.at(0.10, high - 0.45, 0), end], 0.014)
    k.pole(end - UP * 0.6, end + UP * 0.25, 0.06, GREY, n=6)


def sorted_stones(k, foot, u, d, size, n, lift, r):
    """Blocks of one size for the wall, laid out in two rows with room for a hand between them, as they came off the cart: none lies quite as the
    next, and none is as high. Returns where along the wall they end."""
    s, end, long, deep = foot.side(), u, size * 1.35, size * 0.90
    for j, m in enumerate((n - n // 2, n // 2)):
        b, x, most = d + j * (deep + 0.62), u + j * (long + 0.30) / 2, 0.0
        for i in range(m):
            c, top = x + long / 2, 0.0
            stack = 1 + int(r.integers(lift)) if not foot.afar else 1 + (i + j) % lift
            for y in range(stack):
                high, turn = size * r.uniform(0.60, 1.0), r.uniform(5, 20) * r.choice((-1, 1))
                w = 1.0 if y == 0 else r.uniform(0.78, 0.95)
                f = s.frame(c, foot.under_side(s, c, b) - 0.035 + top, b).on(turn=turn)
                box = ((-long * w / 2, long * w / 2), (0, high), (-deep * w / 2, deep * w / 2), CUT * (0.95 if foot.afar else r.uniform(0.76, 1.16)))
                if foot.afar:
                    k.plain(k.cut, f, *box, skip="bd")
                else:
                    k.block(f, *box, 0.022, skip="d")
                top += high - 0.012
            most, x = max(most, top), x + long + 0.30
        foot.stops(k, s, (u + j * (long + 0.30) / 2 - 0.16, x - 0.14), (b - size * 0.68, b + size * 0.68), most + 0.12)
        end = max(end, x - 0.30)
    return end


@place("wall_masons", 0)
def masons(k, foot, r):
    """Where the wall is being mended. The arch waits for its stones. Beside it is a stretch that was laid in a hurry long ago, and there the
    ground is bare: no one puts anything down before it, and no one has written why."""
    buttress(k, foot, 177.2, r, time="old", high=7.4, wide=2.0, out=1.9)
    buttress(k, foot, 182.0, r, time="rains", high=4.9, wide=1.7, out=1.7)
    centring(k, foot, 178.25, 181.15, 2.55, 1.35, r)
    # The stones for it lie by the lane, each size by itself, with a way between them for the barrow.
    end = 161.0
    for size, n, lift in ((0.72, 5, 1), (0.52, 7, 2), (0.36, 9, 3)):
        end = sorted_stones(k, foot, end + 2.0, 9.4, size, n, lift, r)
    sheers(k, foot, 201.6, 6.8, r)
    shed(k, foot, 199.6, 6.4, 3.3, back=3.8, front=2.35, roof="boards", sides=("boards", "boards"), within=many(filled("tools", share=0.5), filled("casks", start=0.5, share=0.5)), r=r)
    # Timber that has come in by the Stone Gate.
    lumber(k, foot, (144.0, 150.4), (4.9, 6.4), 1.25, r)
    lumber(k, foot, (151.8, 156.6), (4.7, 6.0), 0.85, r, tone=0.85)
    leaning(k, foot, (151.6, 155.9), 7, 7.6, r)
    shed(k, foot, 143.6, 7.0, 3.2, back=3.9, front=2.5, roof="shakes", sides=("boards", "low"), within=filled("wood", up=0.85), r=r)
    fence(k, foot, [(142.0, 0.5), (142.0, 11.2), (150.0, 11.0)], "pales", 1.25, r=r)
    fence(k, foot, [(152.6, 11.0), (157.0, 10.9), (157.0, 7.6)], "pales", 1.25, r=r)
    weeds(k, foot, (158.0, 176.0), (0.6, 1.2), 24, r)
    weeds(k, foot, (142.3, 143.2), (3.6, 11.0), 26, r)


# The wheelwright. She begins her day here (lore/characters/cartwright_and_wheelwright/p007g_lise_tarn.json).


def leaned(k, foot, u, size, r, d=0.42, tone=1.0, spokes=10, paint=None):
    """A wheel that leans on the wall. One that has been painted is ready to be fetched."""
    wood = GREY * 1.35 * tone if paint is None else painted(paint, 2.5)
    f = foot.side(u, d + size * 0.10, 0 if foot.afar else r.uniform(-5, 5)).frame(0, foot.ground(u, d), 0)
    f = f.on(0, size * 0.985, 0, pitch=-11 if f.on(pitch=-11).y @ foot.side().out < 0 else 11)
    if foot.afar:
        ring = [f.at(size * cos(2 * pi * i / 8), size * sin(2 * pi * i / 8), 0.04) for i in range(8)]
        small = [f.at(size * 0.82 * cos(2 * pi * i / 8), size * 0.82 * sin(2 * pi * i / 8), 0.04) for i in range(8)]
        for i in range(8):
            j = (i + 1) % 8
            k.oak.brush, k.oak.shift = wood * 0.95, np.zeros(2)
            k.oak.quad(ring[i], ring[j], small[j], small[i], normal=f.z if f.z @ foot.side().out > 0 else -f.z)
        for t in (0, pi / 3, 2 * pi / 3):
            k.beam(f.at(-size * 0.85 * cos(t), -size * 0.85 * sin(t), 0.02), f.at(size * 0.85 * cos(t), size * 0.85 * sin(t), 0.02), 0.09, 0.07, wood * 0.9, up=f.z, chip=0, ends=False)
        return
    k.wheel(f, size, wood, spokes=spokes, thick=0.075)
    foot.stops(k, foot.side(), (u - size - 0.06, u + size + 0.06), (0.0, d + size * 0.10 + 0.30), size * 2 + 0.12)


def on_blocks(k, foot, u, d, turn, r):
    """A cart with one wheel off, up on blocks."""
    s, g = foot.side(u, d, turn), foot.ground(u, d)
    f = s.frame(0, g, 0)
    foot.stops(k, s, (-1.15, 1.15), (-1.6, 1.5), 1.6)
    foot.stops(k, s, (-0.60, 0.60), (1.4, 3.40), 1.05)
    tone = GREY * 1.2
    chip = 0 if foot.afar else 0.012
    for x in (-0.50, 0.50):
        k.beam(f.at(x, 0.86, -1.5), f.at(x, 0.86, 3.3), 0.10, 0.13, tone, chip=chip)
    if foot.afar:
        k.plain(k.oak, f, (-0.62, 0.62), (0.92, 1.45), (-1.45, 1.35), tone)
    else:
        for i in range(8):
            k.plain(k.oak, f, (-0.62, 0.62), (0.92, 0.955), (-1.45 + 0.35 * i + 0.006, -1.45 + 0.35 * (i + 1) - 0.006), tone * r.uniform(0.8, 1.3), skip="")
        for x in (-0.63, 0.63):
            for y in (1.10, 1.36):
                k.beam(f.at(x, y, -1.45), f.at(x, y, 1.35), 0.035, 0.17, tone * r.uniform(0.9, 1.2), chip=0)
            for z in (-1.35, -0.45, 0.45, 1.25):
                k.beam(f.at(x * 1.05, 0.80, z), f.at(x * 1.12, 1.50, z), 0.06, 0.06, tone * 0.9, up=f.z, chip=0)
    # The axle, bare on one side, on a stump with a wedge, and the wheel that is still on.
    k.beam(f.at(-1.02, 0.66, 0), f.at(1.02, 0.66, 0), 0.13, 0.15, tone * 0.85, chip=chip)
    k.plain(k.iron, f, (0.80, 1.06), (0.60, 0.72), (-0.05, 0.05), (2.4, 2.1, 1.9))
    k.pole(f.at(0.55, -0.05, 0), f.at(0.55, 0.585, 0), 0.19, BARK * 1.6, n=5 if foot.afar else 9, thin=0.96)
    g_ = f.on(-0.88, 0.66, 0, turn=90)
    if foot.afar:
        for e in (0, pi / 3, 2 * pi / 3):
            k.beam(g_.at(-0.64 * cos(e), -0.64 * sin(e), 0), g_.at(0.64 * cos(e), 0.64 * sin(e), 0), 0.12, 0.07, tone, up=g_.z, chip=0)
    else:
        k.wheel(g_, 0.66, tone * 1.1, spokes=10, thick=0.075)
    k.beam(f.at(0, 0.0, 3.15), f.at(0, 0.80, 3.15), 0.10, 0.10, tone * 0.8, up=f.z, chip=0, ends=False)


@place("wall_wheels", 1)
def wheels(k, foot, r):
    """The wheels of the carriers of the Stone Gate, by their size, and a cart that waits for one of them."""
    # They stand first, where one who comes from the gate sees them all, on both sides of a pier of the wall. The largest is for a wagon of stone.
    x, tones = 120.65, (1.0, 1.2, None, 0.85, None, 0.9, 1.15, 1.0)
    for i, size in enumerate((1.05, 0.90, 0.80, 0.70, 0.61, 0.53, 0.46, 0.40)):
        x = max(x, 127.15) if i == 2 else x
        leaned(k, foot, x + size, size, r, tone=tones[i] or 1.0, spokes=12 if size > 0.75 else 10 if size > 0.5 else 8, paint={2: RED, 4: BLUE}.get(i))
        x += 2 * size + 0.10
    on_blocks(k, foot, 138.0, 9.4, 62, r)
    # The plate where the hot tyres are put on, with a ring that is waiting, and the fire's black round.
    s, (u, d) = foot.side(127.6, 7.4), (127.6, 7.4)
    f = s.frame(0, foot.ground(u, d), 0)
    n = 8 if foot.afar else 20
    k.tint(k.cut, CUT * 0.72, 0.04)
    k.lathe(k.cut, f, [(1.02, -0.1), (1.0, 0.20), (0.16, 0.21), (0.15, 0.05)], n)
    k.lathe(k.iron, f, [(0.80, 0.215), (0.80, 0.285), (0.765, 0.285), (0.765, 0.215)], n)
    foot.stops(k, s, (-1.03, 1.03), (-1.03, 1.03), 0.33)
    foot.stops(k, foot.side(), (125.2, 127.0), (0.0, 1.35), 1.55)
    if not foot.afar:
        for i, size in enumerate((0.70, 0.62, 0.55)):
            # They lean on the pier.
            q = foot.side(126.0 + 0.12 * i, 0.86 + 0.07 * i, 0).frame(0, foot.ground(126.0, 0.9) + size * 0.98, 0)
            q = q.on(pitch=-14 if q.on(pitch=-14).y @ foot.side().out < 0 else 14)
            k.lathe(k.iron, q.on(pitch=90), [(size, -0.035), (size, 0.035), (size - 0.014, 0.035), (size - 0.014, -0.035), (size, -0.035)], 18)
        for _ in range(26):
            a, e = r.uniform(0, 2 * pi), r.uniform(1.15, 1.9)
            p = foot.p(u + e * cos(a), d + e * sin(a), 0.010)
            w = vec(cos(a * 3), 0, sin(a * 3)) * r.uniform(0.05, 0.13)
            k.dark.brush, k.dark.shift = vec(0.25, 0.23, 0.22) * r.uniform(0.7, 1.4), np.zeros(2)
            k.dark.quad(p - w, p + vec(w[2], 0, -w[0]) * 0.5, p + w, p - vec(w[2], 0, -w[0]) * 0.5, normal=UP)

    def bench(k, foot, s, u, d, high, r):
        # A wheel half made: the nave with its spokes, on a stool, and no rim.
        c, b = u[0] + 2.0, d[1] - 1.0
        f = s.frame(c, foot.under_side(s, c, b), b)
        if foot.afar:
            return
        for x, z in ((-0.4, -0.35), (0.4, -0.35), (0, 0.45)):
            k.pole(f.at(x, -0.06, z), f.at(x * 0.5, 0.57, z * 0.5), 0.04, GREY * 1.1, n=5)
        k.lathe(k.oak, f, [(0.0, 0.565), (0.31, 0.565), (0.31, 0.605), (0.0, 0.605)], 9)
        k.lathe(k.oak, f, [(0.11, 0.60), (0.15, 0.68), (0.15, 0.80), (0.10, 0.90), (0.0, 0.90)], 10)
        for i in range(10):
            t = 2 * pi * i / 10
            k.beam(f.at(0.12 * cos(t), 0.74, 0.12 * sin(t)), f.at(0.60 * cos(t), 0.74, 0.60 * sin(t)), 0.05, 0.035, SPLIT * r.uniform(0.9, 1.2), chip=0)
        # Spokes in bundles, and slabs of elm for the rims.
        for i in range(5):
            a = u[1] - 0.35 - 0.36 * i
            for j in range(4):
                k.pole(s.at(a, foot.under_side(s, a, d[0]) + 0.05 + 0.125 * j, d[0] + 0.05), s.at(a + 0.02, foot.under_side(s, a, d[0] + 0.85) + 0.05 + 0.125 * j, d[0] + 0.85), 0.062, SPLIT * r.uniform(0.6, 1.0), n=5)
    shed(k, foot, 134.9, 6.9, 4.0, back=4.2, front=2.5, roof="shakes", sides=("boards", "low"), within=bench, r=r, bay=2.8)
    fence(k, foot, [(120.4, 0.5), (120.4, 13.6), (127.6, 14.2)], "rails", 1.15, r=r)
    fence(k, foot, [(132.0, 14.5), (141.4, 14.9)], "rails", 1.15, r=r)
    for i, (u, d) in enumerate(((121.6, 10.6), (122.1, 11.4), (121.2, 11.7))):
        a, b = foot.p(u, d, 0.24), foot.p(u + 2.6, d + 0.5, 0.24)
        k.pole(a, b, 0.25, BARK * 1.4, n=5 if foot.afar else 9, thin=0.9)
    foot.stops(k, foot.side(), (121.0, 124.9), (10.3, 12.5), 0.6)
    weeds(k, foot, (120.7, 121.7), (4.4, 14.0), 26, r)


# The potters: a kiln that four of them share (lore/characters/potter/p0078_havise_skell.json).

# The brick of the kiln under its coat of clay, burnt and dusty.
DAUB = vec(0.165, 0.096, 0.060)
BRICK, POT, SLIP = vec(0.190, 0.083, 0.045), vec(0.215, 0.105, 0.055), vec(0.170, 0.140, 0.095)


def pot(k, f, size, r, tone, kind):
    k.clay.brush, k.clay.shift = tone * r.uniform(0.75, 1.02) / CLAY, np.zeros(2)
    if kind == "jug":
        k.lathe(k.clay, f, [(0.06 * size, 0), (0.13 * size, 0.10 * size), (0.13 * size, 0.18 * size), (0.065 * size, 0.29 * size), (0.075 * size, 0.34 * size), (0.055 * size, 0.33 * size)], 6)
    elif kind == "bowl":
        k.lathe(k.clay, f, [(0.06 * size, 0), (0.16 * size, 0.11 * size), (0.17 * size, 0.13 * size), (0.145 * size, 0.12 * size), (0.0, 0.03 * size)], 7)
    else:
        k.lathe(k.clay, f, [(0.10 * size, 0), (0.16 * size, 0.14 * size), (0.15 * size, 0.26 * size), (0.11 * size, 0.30 * size), (0.125 * size, 0.33 * size), (0.09 * size, 0.31 * size)], 7)


def kiln(k, foot, u, d, turn, r, size=2.25):
    """A round kiln of brick with two mouths for the fire. It has cracked and been mended, and it is black over the mouths."""
    s = foot.side(u, d, turn)
    g = foot.spans(s, (-size, size), (-size, size))
    f = s.frame(0, g[0], 0)
    n, prof = 10 if foot.afar else 24, [(1.04, -0.15), (1.04, 0.85), (0.985, 0.90), (0.975, 1.7), (0.93, 2.35), (0.82, 2.95), (0.66, 3.42), (0.47, 3.70), (0.41, 3.72), (0.40, 4.05), (0.33, 4.05), (0.33, 3.5)]
    foot.stops(k, s, (-size * 0.76, size * 0.76), (-size * 1.04, size * 1.04), 4.0)
    foot.stops(k, s, (-size * 1.04, size * 1.04), (-size * 0.76, size * 0.76), 4.0)
    mouths = (90.0, 205.0)
    near = lambda a: min(abs((np.degrees(a) - m + 180) % 360 - 180) for m in mouths)
    rows = [(r0, y0) for r0, y0 in prof]
    # Course by course, so that its colour changes as it goes.
    line = []
    for (r0, y0), (r1, y1) in zip(rows, rows[1:]):
        m = 1 if foot.afar else max(1, round(abs(y1 - y0) / 0.24))
        line += [(r0 + (r1 - r0) * i / m, y0 + (y1 - y0) * i / m) for i in range(m)]
    line.append(rows[-1])
    # It has settled, and no course of it is quite round.
    skin = lambda e, c, h: e * size + (0.0 if foot.afar or h < 0.95 or h > 3.6 else 0.028 * float(noise([(3 * cos(c), h * 1.3, 3 * sin(c))], 102)[0]))
    for (r0, y0), (r1, y1) in zip(line, line[1:]):
        for i in range(n):
            a, b = 2 * pi * i / n, 2 * pi * (i + 1) / n
            t, y = near((a + b) / 2), (y0 + y1) / 2
            if t < 11 and y < 0.95 and not foot.afar:
                continue
            q = [f.at(skin(e, c, h) * cos(c), h, skin(e, c, h) * sin(c)) for e, c, h in ((r0, a, y0), (r0, b, y0), (r1, b, y1), (r1, a, y1))]
            soot = 1.0 - 0.72 * np.exp(-((t / 25) ** 2)) * np.clip(1.35 - abs(y - 1.7) / 1.5, 0, 1) - 0.45 * np.clip((y - 3.3) / 0.6, 0, 1)
            # What the rain has brought down from the vent.
            soot *= 1.0 - (0.42 * np.clip(0.25 + float(noise([(5 * cos((a + b) / 2), 0.0, 5 * sin((a + b) / 2))], 103)[0]), 0, 1) * np.clip((y - 1.2) / 1.6, 0, 1) if not foot.afar else 0.10)
            old = y < 0.9
            tone = (vec(0.128, 0.104, 0.074) if old else DAUB) * (0.90 + 0.35 * float(noise([(i * 0.6, y * 1.5, 4.0)], 101)[0]) + (0 if foot.afar else r.uniform(-0.04, 0.04))) * soot
            k.clay.brush, k.clay.shift = tone / CLAY, np.zeros(2)
            k.clay.face(q, f.way(cos((a + b) / 2), (r0 - r1) * size / max(y1 - y0, 0.05) * 0.5, sin((a + b) / 2)), [(a * size, -y0), (b * size, -y0), (b * size, -y1), (a * size, -y1)])
    for m in mouths:
        w = radians(m)
        t = Side(f.at(0, 0, 0), f.way(-sin(w), 0, cos(w)), f.way(cos(w), 0, sin(w)))
        d0 = size * 1.05
        if foot.afar:
            far.flat(k.dark, t, (-0.40, 0.40), (0.0, 0.95), d0, (0.35, 0.28, 0.22))
            continue
        # A mouth that stands out: two cheeks, a lintel and the dark, with embers of yesterday.
        for e in (-1, 1):
            k.block(t.frame(0, 0, 0), sorted((e * 0.42, e * 0.74)), (-0.1, 0.92), (d0 - 0.45, d0 + 0.52), CUT * vec(0.70, 0.60, 0.52), 0.03, skip="d")
        k.block(t.frame(0, 0, 0), (-0.80, 0.80), (0.92, 1.18), (d0 - 0.45, d0 + 0.50), CUT * vec(0.55, 0.47, 0.42), 0.03)
        k.dark.brush, k.dark.shift = vec(0.16, 0.13, 0.12), np.zeros(2)
        k.dark.quad(t.at(-0.45, -0.05, d0 - 0.55), t.at(0.45, -0.05, d0 - 0.55), t.at(0.45, 0.95, d0 - 0.55), t.at(-0.45, 0.95, d0 - 0.55), normal=t.out)
        k.heap(k.dark, t.frame(0, 0.0, d0 + 0.25), (0.40, 0.55), 0.13, vec(1.5, 1.4, 1.3), n=9, rings=2, seed=4)
        foot.stops(k, t, (-0.84, 0.84), (d0 - 0.6, d0 + 0.58), 1.35)
    if foot.afar:
        return
    # The door that it is filled by, walled up with raw bricks for each firing, and bands of iron that hold it together.
    w = radians(150)
    t = Side(f.at(0, 0, 0), f.way(-sin(w), 0, cos(w)), f.way(cos(w), 0, sin(w)))
    for j in range(8):
        for i in range(4):
            x = -0.46 + 0.24 * i + (0.10 if j % 2 else 0.0)
            out = lambda e: (size * 0.985) * cos(e / size) + 0.03
            k.tint(k.clay, SLIP * r.uniform(0.85, 1.2) / CLAY, 0.05)
            a, b, y = max(x, -0.46), min(x + 0.225, 0.50), 0.92 + 0.155 * j
            k.clay.quad(t.at(a, y, out(a)), t.at(b, y, out(b)), t.at(b, y + 0.14, out(b)), t.at(a, y + 0.14, out(a)), normal=t.out)
    for y in (1.32, 2.30):
        e = size * float(np.interp(y, [q[1] for q in prof[:7]], [q[0] for q in prof[:7]])) + 0.030
        k.iron.brush = vec(2.0, 1.4, 1.0)
        k.lathe(k.iron, f, [(e, y - 0.03), (e + 0.004, y + 0.03)], n)


@place("wall_kiln", 1)
def potters(k, foot, r):
    """The kiln of the potters, at the wall because of the fire. What cracks in it is thrown behind."""
    kiln(k, foot, 166.2, 6.3, -20, r)

    def drying(k, foot, s, u, d, high, r):
        if foot.afar:
            for y in (0.55, 1.15, 1.75):
                far.flat(k.dark, s, u, (foot.under_side(s, u[0], 1.0) + y, foot.under_side(s, u[0], 1.0) + y + 0.28), 1.0, POT * 0.55 / far.DARK)
            return
        g = max(foot.under_side(s, e, 1.2) for e in u)
        for j, y in enumerate((0.55, 1.15, 1.75)):
            deep = 1.75 - 0.42 * j
            for z in (deep - 0.42, deep - 0.12):
                k.beam(s.at(u[0], g + y - 0.03, z), s.at(u[1], g + y - 0.03, z), 0.26, 0.035, GREY * r.uniform(1.0, 1.5), chip=0, cut=2.6)
            x = u[0] + 0.2
            while x < u[1] - 0.15:
                if j == 0 and x > (u[0] + u[1]) / 2:
                    # Roof tiles on edge, a dozen at a time.
                    k.clay.brush, k.clay.shift = POT * r.uniform(0.75, 1.1) / CLAY, np.zeros(2)
                    for i in range(5):
                        k.plain(k.clay, s.frame(x + 0.063 * i, g + y, deep - 0.28).on(roll=8), (0, 0.030), (0, 0.27), (-0.10, 0.10), POT * r.uniform(0.68, 0.92) / CLAY, skip="d")
                    x += 0.46
                    continue
                if r.random() > 0.10:
                    raw = r.random() < 0.55
                    pot(k, s.frame(x, g + y - 0.012, deep - 0.27 + r.uniform(-0.05, 0.05)), r.uniform(0.85, 1.12), r, SLIP if raw else POT, ("jug", "bowl", "jar")[int(r.integers(3))])
                x += r.uniform(0.35, 0.45)
        for x in np.linspace(u[0], u[1], 5):
            for z in (0.62, 1.72):
                k.beam(s.at(x, foot.under_side(s, x, z), z), s.at(x, g + (1.8 if z < 1 else 0.55), z), 0.07, 0.07, GREY, up=s.out, chip=0, ends=False)
    shed(k, foot, 171.4, 10.2, 3.6, back=4.0, front=2.45, roof="shakes", sides=("low", "low"), within=drying, r=r, bay=3.4, tone=0.95)
    # What cracked, thrown to the wall for forty years, so that one sees it from the lane over the stones, with some that nearly came out right on top.
    for u, wide, high, old in ((157.6, (2.3, 1.9), 2.2, 0.75), (160.8, (1.9, 1.6), 1.6, 0.35)):
        heap_of_pots(k, foot, u, 1.7, wide, high, r, old)
    # The clay under its boards, and wood that is as dry as anyone here can get it.
    s, g = foot.side(174.6, 11.4), foot.ground(174.6, 11.4)
    f = s.frame(0, g, 0)
    for x, z, a, b in ((0, -1.05, 1.85, 0.1), (0, 1.05, 1.85, 0.1), (-1.75, 0, 0.1, 1.1), (1.75, 0, 0.1, 1.1)):
        k.plain(k.oak, f, (x - a, x + a), (-0.1, 0.34), (z - b, z + b), GREY * 1.05)
    k.dark.brush, k.dark.shift = SLIP * 0.62 / far.DARK, np.zeros(2)
    k.dark.quad(f.at(-1.7, 0.16, -1), f.at(1.7, 0.16, -1), f.at(1.7, 0.20, 1), f.at(-1.7, 0.20, 1), normal=UP)
    for i in range(3 if foot.afar else 7):
        x = -1.6 + (0.30 if not foot.afar else 0.6) * i
        k.plain(k.oak, f.on(x, 0.345, 0, turn=0 if foot.afar else r.uniform(-4, 4)), (0, 0.27 if not foot.afar else 0.56), (0, 0.04), (-1.25, 1.22), GREY * (1.3 if foot.afar else r.uniform(1.0, 1.6)))
    foot.stops(k, s, (-1.85, 1.85), (-1.3, 1.3), 0.45)
    cordwood(k, foot, (178.6, 182.0), (9.4, 10.4), 1.35, r)
    fence(k, foot, [(154.4, 0.5), (154.4, 14.8), (161.4, 15.2)], "stones", 1.0, r=r)
    fence(k, foot, [(170.4, 15.7), (184.0, 16.4), (184.0, 0.5)], "stones", 1.0, r=r)
    weeds(k, foot, (154.8, 157.0), (3.4, 14.4), 30, r)


def mound(k, m, f, wide, high, base, n=14, rings=5, rough=0.12, seed=1, bow=2.6, lumps=None):
    """A heap that is whole at its top, where `Kit.heap` has a crack as soon as it is high. The larger `bow`, the rounder it is. With the dice
    in `lumps` it gets the light of lumps, not that of cloth."""
    k.tint(m, base, 0.05)
    at, up = {}, {}
    for i in range(rings + 1):
        t = 1 - (i / rings) ** 1.25
        for j in range(n):
            a = 2 * pi * j / n
            e = t * (1 + rough * t * float(noise([(cos(a) * 1.7, t * 2, sin(a) * 1.7)], seed)[0]))
            y = high * (1 - t ** bow) * (1 + rough * t * float(noise([(cos(a) * 2.9, t * 3, sin(a) * 2.9)], seed + 1)[0]))
            fall = high * bow * t ** (bow - 1)
            at[i, j] = f.at(wide[0] * e * cos(a), y - (0.03 if i == 0 else 0), wide[1] * e * sin(a))
            up[i, j] = f.way(*unit(vec(fall * cos(a) / wide[0], 1.0, fall * sin(a) / wide[1])))
    for i in range(rings):
        for j in range(n):
            q = [(i, j), (i, (j + 1) % n), (i + 1, (j + 1) % n), (i + 1, j)][: 3 if i == rings - 1 else 4]
            p, way = [at[e] for e in q], sum(up[e] for e in q)
            if lumps is not None:
                way = np.cross(p[2] - p[0], p[-1] - p[1]) if len(p) == 4 else np.cross(p[1] - p[0], p[2] - p[0])
                way = way if way[1] > 0 else -way
            m.face(p, way, [((c - f.o) @ f.x, (c - f.o) @ f.z) for c in p], [up[e] for e in q] if lumps is None else None, tones=None if lumps is None else [lumps.uniform(0.78, 1.22)] * len(p))


def tipped(k, m, f, wide, high, tone, dice, n, rings, bow, seed, straw=False):
    """What has been tipped off barrows, one load on another: its foot goes in and out, its side has humps where a load came to lie, and no
    face has just the light of the next. `straw` lays the grain of the picture every which way, and it looks matted. Returns its faces."""
    at, first = {}, len(m.i)
    for i in range(rings + 1):
        t = 1 - (i / rings) ** 1.15
        for j in range(n):
            a = 2 * pi * (j + 0.5 * (i % 2)) / n
            side = 0.17 * float(noise([(cos(a) * 1.5, 0.3, sin(a) * 1.5)], seed)[0]) + 0.07 * float(noise([(cos(a) * 4.1, 0.7, sin(a) * 4.1)], seed + 1)[0])
            e = t * (1 + t * min(side, 0.13))
            x, z = wide[0] * e * cos(a), wide[1] * e * sin(a)
            hump = 0.11 * float(noise([(x * 2.3, 0.0, z * 2.3)], seed + 2)[0]) + 0.045 * float(noise([(x * 6.1, 0.0, z * 6.1)], seed + 3)[0])
            at[i, j] = f.at(x, high * (1 - t ** bow) + hump * min(1.0, 4 * (1 - t)) * high - (0.04 if i == 0 else 0), z)
    for i in range(rings):
        for j in range(n):
            k0, k1 = (j + 1) % n, j
            a, b, c, d = at[i, k1], at[i, k0], at[i + 1, k0], at[i + 1, k1]
            for q in ([(a, b, d), (b, c, d)] if i % 2 == 0 else [(a, b, c), (a, c, d)]):
                if np.linalg.norm(np.cross(q[1] - q[0], q[2] - q[0])) < 1e-7:
                    continue
                way = np.cross(q[1] - q[0], q[2] - q[0])
                way = way if way[1] > 0 else -way
                w = dice.uniform(0, 2 * pi) if straw else 0.35 * j
                lie = [((p - f.o) @ f.x, (p - f.o) @ f.z) for p in q]
                m.brush, m.shift = tone * dice.uniform(0.88, 1.14), dice.uniform(0, 1, 2) if straw else np.zeros(2)
                m.face(q, unit(way) + f.way(*(unit(q[0] + q[1] + q[2] - 3 * f.o) * 0.35)), [(1.8 * (x * cos(w) - z * sin(w)), 1.8 * (x * sin(w) + z * cos(w))) for x, z in lie])
    return [[m.p[e] for e in t] for t in m.i[first:]]


def dropped(p, faces):
    """Where something comes to lie that falls down at `p`, and which way is up there. Nothing, where it falls beside them."""
    best, lies = p[1] - 9.0, UP
    for a, b, c in faces:
        m = np.array([[b[0] - a[0], c[0] - a[0]], [b[2] - a[2], c[2] - a[2]]])
        if abs(np.linalg.det(m)) < 1e-6:
            continue
        s, t = np.linalg.solve(m, (p[0] - a[0], p[2] - a[2]))
        if s > -1e-6 and t > -1e-6 and s + t < 1 + 1e-6 and a[1] + s * (b[1] - a[1]) + t * (c[1] - a[1]) > best:
            best, way = a[1] + s * (b[1] - a[1]) + t * (c[1] - a[1]), unit(np.cross(b - a, c - a))
            lies = way if way[1] > 0 else -way
    return (vec(p[0], best, p[2]), lies) if best > p[1] - 9.0 else None


def heap_of_pots(k, foot, u, d, wide, high, r, old):
    f = foot.side(u, d).frame(0, foot.ground(u, d) - 0.04, 0)
    tone = POT * (1 - 0.45 * old)
    under = len(k.clay.i)
    # It is all of broken pieces, and none of it is as smooth as clay.
    mound(k, k.clay, f, wide, high, tone * (0.50 if foot.afar else 0.50) / CLAY, n=7 if foot.afar else 14, rings=2 if foot.afar else 6, rough=0.2, seed=int(u), bow=1.7, lumps=None if foot.afar else r)
    foot.stops(k, foot.side(u, d), (-wide[0] * 1.12, wide[0] * 1.12), (-wide[1] * 1.12, wide[1] * 1.12), high * 1.25 + 0.40)
    if foot.afar:
        return
    faces = [[k.clay.p[n] for n in t] for t in k.clay.i[under:]]
    for i in range(165):
        a, t = r.uniform(0, 2 * pi), r.random() ** 0.55
        p = f.at(wide[0] * t * cos(a), high * (1 - t ** 1.7) + 0.02, wide[1] * t * sin(a))
        if i < 6:
            # Whole, but for a crack or a side that has sunk.
            g = f.on(*((p - f.o) @ np.stack([f.x, f.y, f.z], 1)), turn=r.uniform(0, 90), pitch=r.uniform(-70, 70), roll=r.uniform(-60, 60))
            pot(k, g, r.uniform(0.9, 1.2), r, tone, ("jug", "bowl", "jar")[i % 3])
            continue
        # Each lies on the slope that is there, or a third of it would be in the earth.
        p, lies = dropped(p, faces) or (p, UP)
        up = unit(lies + r.normal(size=3) * 0.35)
        x = unit(np.cross(up, r.normal(size=3)))
        z = np.cross(x, up)
        p = p + lies * 0.03
        size = r.uniform(0.14, 0.32)
        # In the plain material, for it can be lighter than the picture of clay.
        k.dark.brush, k.dark.shift = (SLIP if r.random() < 0.25 else tone) * r.uniform(0.75, 1.45) / far.DARK, np.zeros(2)
        k.dark.face([p - x * size + up * 0.02, p - z * size * 0.7, p + x * size * 0.8 + up * 0.02, p + z * size * r.uniform(0.4, 0.9)], up, [(0, 0)] * 4)


# The wall by the Stone Gate, and where the watch lets one lie.


@place("wall_stone_gate", 1)
def by_the_gate(k, foot, r):
    """The first stair, and behind it a garden within pales, whose shed has straw on its roof and straw in it."""
    stair(k, foot, 45.8, r, under="door", climb=True)
    shed(k, foot, 72.2, 6.0, 3.1, back=3.7, front=2.25, roof="thatch", sides=("wattle", "wattle"), before="low", within=filled("hay", up=0.85), r=r)
    fence(k, foot, [(70.6, 0.5), (70.6, 11.9), (82.0, 11.9), (82.0, 0.5)], "pales", 1.2, gate=(26.6, 1.4, 92), r=r)
    beds(k, foot, 71.8, (4.6, 10.9), ("cabbage", "kale", "beans", "leek", "cabbage", "bare", "leek"), r)
    weeds(k, foot, (70.8, 81.8), (11.2, 11.7), 34, r)
    if not foot.afar:
        k.barrel(foot.side(79.4, 2.3).frame(0, foot.ground(79.4, 2.3), 0), 0.34, 0.95, GREY * 1.4, full=vec(0.09, 0.10, 0.10), n=12, solid=False)
        foot.stops(k, foot.side(79.4, 2.3), (-0.38, 0.38), (-0.38, 0.38), 1.0)
    buttress(k, foot, 94.0, r, time="hammering", high=7.6, wide=2.5)


@place("wall_sleeper", 1)
def where_one_may_lie(k, foot, r):
    """A stair of the watch, and under it a place that is always empty by day and always swept. The guards look the other way."""
    def bed(k, foot, s, u, d, high, r):
        g = max(foot.under_side(s, e, d[1]) for e in u)
        f = s.frame((u[0] + u[1]) / 2, g + 0.02, d[1])
        # Somebody limewashes it each spring, and so one sees from the lane that it is swept and empty.
        half = (u[1] - u[0]) / 2 + 0.07
        for q, way in (([(-half, -0.45), (half, -0.45)], f.z), ([(-half, -0.45), (-half, 0.02)], f.x), ([(half, -0.45), (half, 0.02)], -f.x)):
            k.plaster.brush, k.plaster.shift = LIMED * vec(0.64, 0.55, 0.42) / PLASTER, np.zeros(2)
            p = [f.at(x, y, z) for (x, z), y in ((q[0], -0.2), (q[1], -0.2), (q[1], 1.98 if q[0][1] != q[1][1] else 2.42), (q[0], 1.98 if q[0][1] != q[1][1] else 2.42))]
            # What light there is comes in from the lane.
            k.plaster.face(p, way, [(x + z, -y) for (x, z), y in ((q[0], 0), (q[1], 0), (q[1], 2), (q[0], 2))], tones=[0.90, 0.90, 0.50, 0.50], probes=[e + f.z * 0.9 for e in p])
        k.heap(k.oak, f.on(0, 0, -0.18), (0.55, 0.26), 0.09, vec(2.3, 2.6, 1.9), n=9, rings=2, seed=3)
        # A blanket, rolled, a pot with a mended handle, and a string of nutshells on a nail.
        k.pole(f.at(-0.38, 0.17, -0.20), f.at(0.18, 0.17, -0.22), 0.085, vec(0.115, 0.100, 0.085) / vec(0.332, 0.301, 0.257), k.sack, n=8, thin=1.0)
        pot(k, f.on(0.36, 0, -0.10), 0.9, r, POT * 0.7, "jug")
        # The string goes from nail to nail over the wall behind.
        hung = lambda t: f.at(0.06 + 0.62 * t, 1.46 - 0.17 * 4 * t * (1 - t), -0.41)
        k.rope([hung(t) for t in np.linspace(0, 1, 9)], 0.006, vec(0.55, 0.42, 0.26), n=4)
        for t in (0.0, 1.0):
            k.pole(hung(t) - f.z * 0.05, hung(t) + f.z * 0.03, 0.010, vec(2.0, 1.5, 1.2), k.iron, n=5, thin=1.0)
        for i in range(7):
            p = hung(0.12 + 0.76 * i / 6) - UP * 0.028
            k.clay.brush, k.clay.shift = vec(0.13, 0.080, 0.045) / CLAY, np.zeros(2)
            k.lathe(k.clay, f.on(*((p - f.o) @ np.stack([f.x, f.y, f.z], 1))), [(0.0, -0.026), (0.024, 0.0), (0.0, 0.026)], 6)
    stair(k, foot, 391.0, r, under=bed, climb=True)
    if not foot.afar:
        # Three stones round a hearth that is cold.
        g = foot.ground(396.4, 3.6)
        for a in (0.4, 2.5, 4.6):
            p = foot.side(396.4 + 0.26 * cos(a), 3.6 + 0.26 * sin(a), 40 * a).frame(0, g, 0)
            k.block(p, (-0.13, 0.13), (-0.04, 0.17), (-0.09, 0.09), STONE * 0.16, 0.03, skip="d")
        k.heap(k.dark, foot.side(396.4, 3.6).frame(0, g, 0), (0.20, 0.20), 0.05, vec(1.9, 1.85, 1.8), n=8, rings=2)
        foot.stops(k, foot.side(396.4, 3.6), (-0.42, 0.42), (-0.42, 0.42), 0.2)
    cordwood(k, foot, (386.6, 389.4), (0.6, 1.6), 1.5, r)
    weeds(k, foot, (383.0, 412.0), (0.55, 1.3), 70, r)


# The hooks and ladders. They are in lore/places/03_new_places_and_infrastructure.md. The ward hand seals what is kept for a fire
# (lore/core_lore/ward_politics.md), and so the cask has a seal here.


@place("wall_fire", 2)
def hooks_and_ladders(k, foot, r):
    """An open roof in the wide place in the north east, with all that one pulls a burning house down with. The ground before it is kept
    clear."""
    # It stands by itself, with its back to the south.
    s, long = foot.plane((254.2, -420.2), (264.6, -421.5), -1)
    if s.out @ vec(0, 0, -1) < 0:
        s, long = foot.plane((264.6, -421.5), (254.2, -420.2), -1)
    wide = 9.4
    deep = 2.0

    def gear(k, foot, s, u, d, high, r):
        g = max(foot.under_side(s, e, 1.0) for e in u)
        t = s.moved(0.30)
        for y, size in ((0.75, 0.24), (1.35, 0.22)):
            if foot.afar:
                far.flat(k.oak, t, (u[0] + 0.1, u[1] - 0.1), (g + y - 0.2, g + y + 0.2), 0.35, SPLIT * 0.80, 0)
                continue
            # A ladder that lies on its side in brackets.
            for e in (-size, size):
                k.pole(t.at(u[0] + 0.1, g + y + e, 0.42 - 0.12 * (y > 1)), t.at(u[1] - 0.15, g + y + e * 0.9, 0.42 - 0.12 * (y > 1)), 0.036, SPLIT * 1.55, n=6)
            for x in np.arange(u[0] + 0.35, u[1] - 0.2, 0.33):
                k.pole(t.at(x, g + y - size, 0.42 - 0.12 * (y > 1)), t.at(x, g + y + size, 0.42 - 0.12 * (y > 1)), 0.020, SPLIT * 1.75, n=4, ends=False)
        if foot.afar:
            return
        for i, y in enumerate((1.80, 1.95, 2.10)):
            # Poles with a hook that takes hold of a roof tree.
            a, b = t.at(u[0] + 0.3 + 0.2 * i, g + y, 0.30), t.at(u[1] - 0.9 - 0.25 * i, g + y + 0.01, 0.30)
            k.pole(a, b, 0.030, SPLIT * r.uniform(1.3, 1.8), n=6)
            e = t.at(u[1] - 0.45 - 0.25 * i, g + y, 0.30)
            k.pole(b - s.along * 0.1, e, 0.022, vec(2.2, 1.7, 1.4), k.iron, n=5, thin=0.7)
            k.pole(e - s.along * 0.12, e - s.along * 0.24 - UP * 0.22, 0.018, vec(2.2, 1.7, 1.4), k.iron, n=4, thin=0.5)
        for x in np.linspace(u[0] + 0.6, u[1] - 0.6, 4):
            for y in (0.48, 1.10, 1.72):
                k.beam(t.at(x, g + y, 0), t.at(x, g + y + 0.03, 0.55), 0.06, 0.07, GREY * 1.1, chip=0)
        # Buckets of leather on the pegs of a rail.
        k.beam(s.at(u[0] - 0.1, g + 2.20, d[1] + 0.03), s.at(u[1] + 0.1, g + 2.20, d[1] + 0.03), 0.05, 0.10, GREY * 1.2, chip=0, cut=2.6)
        for i in range(11):
            x = u[0] + 0.45 + 0.80 * i
            k.pole(s.at(x, g + 2.165, d[1] + 0.03), s.at(x, g + 2.195, d[1] + 0.21), 0.014, SPLIT * 0.7, n=5)
            f = s.frame(x, g + 1.725 + r.uniform(-0.004, 0.004), d[1] + 0.14).on(turn=r.uniform(-20, 20))
            k.dark.brush, k.dark.shift = vec(0.098, 0.056, 0.029) * r.uniform(0.75, 1.25) / far.DARK, np.zeros(2)
            k.lathe(k.dark, f, [(0.0, -0.01), (0.105, 0.0), (0.135, 0.30), (0.118, 0.30), (0.095, 0.05), (0.0, 0.05)], 9)
            for a, b in zip(np.linspace(0, pi, 6), np.linspace(0, pi, 6)[1:]):
                k.pole(f.at(0.128 * cos(a), 0.29 + 0.17 * sin(a), 0), f.at(0.128 * cos(b), 0.29 + 0.17 * sin(b), 0), 0.009, HEMP_, k.rope_batch, n=4, thin=1.0, ends=False)
        # The cask with its seal, and the bin of sand that children have been at.
        f = s.frame(u[1] - 0.35, foot.under_side(s, u[1] - 0.35, 1.2), 1.2)
        k.barrel(f, 0.36, 1.0, GREY * 1.6, n=12, solid=False)
        k.lathe(k.oak, f, [(0.33, 1.0), (0.0, 1.01)], 12)
        k.clay.brush = vec(0.20, 0.055, 0.040) / CLAY
        k.lathe(k.clay, f.on(0.05, 1.015, 0.08), [(0.055, 0.0), (0.045, 0.022), (0.0, 0.024)], 8)

    a, g = 0.5, foot.spans(s, (0.5, 0.5 + wide), (0.0, deep))[1]
    shed(k, foot, a, wide, deep, back=3.35, front=2.70, roof="shakes", sides=("boards", "boards"), within=gear, r=r, s=s, bay=4.6, reach=0.55)
    # Its back, which the wall is for the others.
    behind = Side(s.at(0, 0, 0.02), s.along, -s.out)
    if foot.afar:
        far.flat(k.oak, behind, (a, a + wide), (g - 0.4, g + 3.2), 0.0, GREY * 0.8)
        far.flat(k.oak, s, (a, a + wide), (g - 0.4, g + 3.2), 0.05, GREY * 0.5)
    else:
        from wallfoot import screen
        screen(k, foot, behind, (a, a + wide), lambda x: g + 3.22, r, GREY * 1.8, "boards")
        # The sand, in a bin before the end of it, with a hole that a hand made.
        f = s.frame(a + 1.2, foot.under_side(s, a + 1.2, deep + 0.75), deep + 0.75)
        for x, z, e, w in ((0, -0.42, 0.75, 0.03), (0, 0.42, 0.75, 0.03), (-0.72, 0, 0.03, 0.42), (0.72, 0, 0.03, 0.42)):
            k.plain(k.oak, f, (x - e, x + e), (-0.05, 0.55), (z - w, z + w), GREY * 1.25)
        k.heap(k.dark, f.on(0, 0.38, 0), (0.70, 0.39), 0.12, vec(0.26, 0.21, 0.13) / far.DARK, n=10, rings=3, seed=6)
        foot.stops(k, s, (a + 0.4, a + 2.0), (deep + 0.3, deep + 1.2), 0.6)
    line(k, foot, (252.9, -437.25), foot_of(foot, 251.4, -424.6), r, hung="wash", seed=12)


def foot_of(foot, x, z):
    """A place on the map as (u, d)."""
    q = np.array((x, z)) - foot.corner
    return float(q @ foot.way), float(q @ foot.into) - 1.6


# The rakers of the gutters and their yard, and a byre (lore/families/family_rud.md; the byre is ours).


@place("wall_rakers", 3)
def rakers(k, foot, r):
    """Three bays where what comes off the streets is kept apart: straw and dung for the gardens, ash for the trades, black silt for whoever
    will have it. And a byre, whose people sell the milk across the lane."""
    s = foot.side()
    # Warin Tarn, who is one of them, begins his day at the wall, by the forks (p008e).
    for u in (154.6, 158.5, 162.4, 166.3):
        fence(k, foot, [(u, 0.5), (u, 4.9)], "stones", 1.15, r=r, inside=-1)
    for u, tone, high, what in ((156.55, vec(0.048, 0.034, 0.021), 0.90, "dung"), (160.45, vec(0.118, 0.110, 0.099), 0.85, "ash"), (164.35, vec(0.038, 0.034, 0.028), 1.05, "silt")):
        # Heaped against the wall, with the last barrows before it.
        f = foot.side(u, 1.95).frame(0, foot.ground(u, 1.95), 0)
        foot.stops(k, foot.side(u, 2.1), (-1.95, 1.95), (-2.1, 2.45), high * 1.3 + 0.15)
        # Dung lies round, and the others come to a point.
        bow = 2.3 if what == "dung" else 1.55
        if foot.afar:
            if what == "dung":
                mound(k, k.dark, f, (1.66, 1.9), high, tone / far.DARK, n=9, rings=3, rough=0.14, seed=int(u), bow=2.6)
            else:
                k.heap(k.dark, f, (1.66, 1.9), high, tone / far.DARK, n=7, rings=2, rough=0.14, seed=int(u))
            continue
        dice = np.random.default_rng(int(u))
        # Straw in the one, and dust with a grain in it in the others.
        m, paint = (k.oak, tone * 1.15 / UNDER_PAINT) if what == "dung" else (k.plaster, tone / PLASTER)
        lie = tipped(k, m, f, (1.66, 1.9), high, paint, dice, 22, 8, bow, int(u), what == "dung")
        for a, b, e, turn in ((-0.80, 3.35, 0.92, 24), (0.62, 3.50, 0.80, -40), (0.98, 2.85, 0.78, 75)):
            g = foot.side(u + a, b).frame(0, foot.ground(u + a, b), 0).on(turn=turn)
            lie += tipped(k, m, g, (e, e * dice.uniform(0.62, 0.78)), high * dice.uniform(0.30, 0.42), paint * dice.uniform(0.85, 1.12), dice, 13, 4, bow * 0.85, int(u * 3 + b), what == "dung")
        def spot():
            while True:
                a, t = dice.uniform(0, 2 * pi), dice.random() ** 0.5
                if there := dropped(f.at(1.75 * t * cos(a), 2.5, 0.55 + 2.35 * t * sin(a)), lie):
                    return there
        if what == "dung":
            # Long straw that the forks brought along. It lies on the heap and in it, and a few ends stand out.
            for i in range(230):
                p, up = spot()
                w = unit(np.cross(up, dice.normal(size=3)))
                x, long = np.cross(w, up) * dice.uniform(0.007, 0.013), dice.uniform(0.14, 0.36)
                k.tint(k.oak, vec(2.5, 2.05, 1.15) * dice.uniform(0.35, 1.0), 0.05)
                q = p + w * long + up * (dice.uniform(0.08, 0.2) if i % 9 == 0 else 0.012)
                k.oak.face([p - x + up * 0.012, p + x + up * 0.012, q], up, [(0, 0), (0.02, 0), (0.01, -0.2)], probes=[p + up * 0.2] * 3)
        else:
            # Cinders in the ash, and shards and small stones in the silt. Most have the colour of what they lie in.
            for i in range(120):
                p, up = spot()
                e = dice.uniform(0.012, 0.034) * (1.6 if i % 11 == 0 else 1.0)
                x = unit(np.cross(up, dice.normal(size=3)))
                z = np.cross(x, up)
                k.dark.brush, k.dark.shift = tone * (dice.uniform(0.25, 0.5) if i % 3 == 0 and what == "ash" else dice.uniform(0.75, 1.5)) / far.DARK, np.zeros(2)
                tip = p + up * e * 0.7
                ring = [p + x * e, p + z * e * 0.8, p - x * e * 0.8, p - z * e]
                for q, v in zip(ring, ring[1:] + ring[:1]):
                    k.dark.face([q, v, tip], (q + v) / 2 - p + up * e, [(0, 0)] * 3, probes=[p + up * 0.15] * 3)
    # The cart, tipped on its shafts, with what is left in it, and a post where the days of the crew are cut.
    on_its_shafts(k, foot, 165.4, 9.0, -38, r)
    if not foot.afar:
        f = foot.side(148.9, 6.0).frame(0, foot.ground(148.9, 6.0), 0)
        k.beam(f.at(0, -0.3, 0), f.at(0, 1.65, 0), 0.17, 0.17, GREY * 1.2, up=f.z)
        for i in range(17):
            if i % 6 != 5:
                k.dark.brush = vec(0.3, 0.24, 0.18)
                k.dark.quad(f.at(-0.075, 0.55 + 0.055 * i, 0.087), f.at(0.02, 0.55 + 0.055 * i, 0.087), f.at(0.02, 0.565 + 0.055 * i, 0.087), f.at(-0.075, 0.565 + 0.055 * i, 0.087), normal=f.z)
        for i, x in enumerate((150.3, 150.8, 151.4)):
            a, b = foot.p(x, 1.25, 0.02), s.at(x + 0.1, foot.ground(x, 0.2) + 1.62, 0.20)
            k.pole(a, b, 0.020, SPLIT * 0.75, n=5)
            f = foot.side(x, 1.25).frame(0, foot.ground(x, 1.25), 0)
            for e in (-0.09, 0.0, 0.09):
                k.pole(f.at(e, 0.34, -0.22), f.at(e * 1.3, 0.0, 0.02), 0.010, (1.8, 1.5, 1.2), k.iron, n=4, thin=0.4)
    foot.stops(k, foot.side(148.9, 6.0), (-0.12, 0.12), (-0.12, 0.12), 1.7)
    foot.stops(k, foot.side(), (149.9, 151.70), (0.0, 1.45), 1.8)
    # One sees over the pales by the lane, into the bays.
    fence(k, foot, [(147.8, 0.5), (147.8, 17.8)], "pales", 1.2, r=r, tone=0.9)
    fence(k, foot, [(147.8, 17.9), (155.0, 18.0)], "pales", 0.8, r=r, tone=0.9)
    fence(k, foot, [(161.6, 17.8), (170.5, 17.3)], "pales", 0.8, r=r, tone=0.9)
    fence(k, foot, [(170.6, 17.2), (170.6, 0.5)], "pales", 1.2, r=r, tone=0.9)
    # The byre.
    shed(k, foot, 120.2, 8.6, 4.2, back=4.4, front=2.5, roof="thatch", sides=("boards", "boards"), before="doors", r=r)
    fence(k, foot, [(118.8, 0.5), (118.8, 16.0), (134.0, 16.4), (134.0, 0.5)], "rails", 1.25, gate=(25.0, 2.6, 78), r=r)
    if not foot.afar:
        # Pails upside down on a rail.
        for x in (129.9, 132.7):
            k.pole(foot.p(x, 2.2, -0.2), foot.p(x, 2.2, 0.95), 0.05, GREY * 1.2, n=6)
        k.pole(foot.p(129.7, 2.2, 0.95), foot.p(132.9, 2.2, 0.95), 0.040, GREY * 1.4, n=6)
        for i, x in enumerate((130.3, 130.9, 131.6, 132.2)):
            f = foot.side(x, 2.2).frame(0, foot.ground(x, 2.2) + 0.93, 0)
            k.tint(k.oak, SPLIT * r.uniform(0.75, 1.05), 0.05)
            k.lathe(k.oak, f, [(0.17, 0.0), (0.135, 0.30), (0.0, 0.31)], 10)
        k.plain(k.oak, foot.side(131.4, 9.0, 12).frame(0, foot.ground(131.4, 9.0), 0), (-0.8, 0.8), (0.0, 0.42), (-0.28, 0.28), GREY * 1.1)
    foot.stops(k, foot.side(131.3, 2.2), (-1.7, 1.7), (-0.2, 0.2), 1.25)
    foot.stops(k, foot.side(131.4, 9.0, 12), (-0.8, 0.8), (-0.28, 0.28), 0.42)
    weeds(k, foot, (119.0, 133.8), (12.0, 16.0), 60, r)
    weeds(k, foot, (170.8, 172.0), (0.6, 18.0), 30, r)


def on_its_shafts(k, foot, u, d, turn, r):
    """A cart with two wheels, that has been emptied and left."""
    s = foot.side(u, d, turn)
    f = s.frame(0, foot.ground(u, d) + 0.66, 0).on(pitch=17)
    if f.at(0, 0, 2.9)[1] > f.at(0, 0, -1)[1]:
        f = s.frame(0, foot.ground(u, d) + 0.66, 0).on(pitch=-17)
    foot.stops(k, s, (-1.0, 1.0), (-1.35, 1.35), 2.1)
    foot.stops(k, s, (-0.55, 0.55), (1.3, 2.85), 1.1)
    tone = GREY * vec(0.95, 0.90, 0.80)
    if foot.afar:
        k.plain(k.oak, f, (-0.60, 0.60), (0.08, 0.72), (-1.05, 1.05), tone)
    else:
        for x in (-0.62, 0.62):
            for y in (0.18, 0.40, 0.62):
                k.plain(k.oak, f, (x - 0.018, x + 0.018), (y - 0.10, y + 0.105), (-1.05, 1.05), tone * r.uniform(0.8, 1.2), grain=0)
        for i in range(6):
            k.plain(k.oak, f, (-0.60, 0.60), (0.06, 0.09), (-1.05 + 0.35 * i + 0.004, -0.704 + 0.35 * i), tone * r.uniform(0.7, 1.0), grain=0)
        for y in (0.18, 0.40):
            k.plain(k.oak, f, (-0.60, 0.60), (y - 0.10, y + 0.105), (1.03, 1.06), tone * r.uniform(0.8, 1.2), grain=0)
        k.heap(k.dark, f.on(0, 0.09, 0.35), (0.50, 0.55), 0.16, vec(0.95, 0.72, 0.42), n=9, rings=2)
    for x in (-0.44, 0.44):
        k.beam(f.at(x, 0.0, -1.05), f.at(x * 0.9, 0.0, 2.72), 0.08, 0.10, tone, chip=0)
    k.beam(f.at(-0.92, -0.02, 0), f.at(0.92, -0.02, 0), 0.10, 0.10, tone * 0.8, chip=0)
    for x in (-0.80, 0.80):
        g = f.on(x, -0.02, 0, turn=90)
        if foot.afar:
            for e in (0, pi / 3, 2 * pi / 3):
                k.beam(g.at(-0.62 * cos(e), -0.62 * sin(e), 0), g.at(0.62 * cos(e), 0.62 * sin(e), 0), 0.12, 0.07, tone, up=g.z, chip=0)
        else:
            k.wheel(g, 0.64, tone * 1.15, spokes=8, thick=0.07)


# What the ovens burn.


@place("wall_bakers", 3)
def bakers(k, foot, r):
    """The brushwood of three bakers, by the Harne Gate, where it comes in. Each has his own way to stack it."""
    faggots(k, foot, (254.0, 261.2), (0.6, 2.1), 3, r)
    faggots(k, foot, (254.6, 260.6), (3.05, 4.45), 2, r, tone=1.2)
    shed(k, foot, 263.0, 6.6, 3.2, back=4.0, front=2.5, roof="boards", sides=("low", "low"), within=filled("brush", up=0.95), r=r, bay=3.3)
    cordwood(k, foot, (271.0, 276.8), (0.7, 1.8), 1.9, r)
    faggots(k, foot, (272.0, 276.2), (3.4, 4.8), 1, r, tone=0.85)
    fence(k, foot, [(253.0, 9.6), (253.0, 12.4), (262.0, 12.8)], "wattle", 1.15, r=r, thick=0.28)
    fence(k, foot, [(268.0, 13.0), (279.0, 13.2), (279.0, 0.5)], "wattle", 1.15, r=r)
    buttress(k, foot, 282.6, r, time="old", high=8.8, wide=2.3)
    line(k, foot, (-45.9, -436.45), (279.0, 12.4), r, hung="cloths", seed=21)


# Four narrow leases, one below the other, and a sty in the corner of the tower (lore/places/00_city_plan.md, "narrow leases").


def sow(k, foot, u, d, turn, r, size=1.0, tone=vec(0.215, 0.135, 0.105)):
    """A sow asleep on her side."""
    if foot.afar:
        return
    f = foot.side(u, d, turn).frame(0, foot.ground(u, d) + 0.02, 0)
    m = k.dark
    rings = [(-0.62, 0.10, 0.15), (-0.52, 0.20, 0.18), (-0.25, 0.26, 0.20), (0.10, 0.27, 0.20), (0.36, 0.22, 0.18), (0.52, 0.15, 0.14), (0.68, 0.085, 0.09), (0.76, 0.055, 0.07), (0.77, 0.0, 0.07)]
    n = 9
    spot = lambda x, e, y, a: f.at(size * x, size * (y + e * 0.85 * sin(a)), size * e * cos(a))
    for (x0, e0, y0), (x1, e1, y1) in zip(rings, rings[1:]):
        for i in range(n):
            a, b = 2 * pi * i / n, 2 * pi * (i + 1) / n
            q = [spot(x0, e0, y0, a), spot(x0, e0, y0, b)] + ([spot(x1, e1, y1, b), spot(x1, e1, y1, a)] if e1 else [spot(x1, 0, y1, 0)])
            c = (a + b) / 2
            dirt = 0.55 + 0.45 * np.clip(sin(c) + 0.6, 0, 1)
            m.brush, m.shift = tone * dirt * r.uniform(0.92, 1.05) / far.DARK, np.zeros(2)
            m.face(q, f.way((e0 - e1) * 0.6, sin(c), cos(c)), [(0, 0)] * len(q), [f.way(0.1, sin(t), cos(t)) for t in ((a, b, b, a) if e1 else (a, b, c))])
    for z in (-0.07, 0.07):
        # Ears over the eyes, and four short legs that stick out.
        p = f.at(0.50 * size, 0.26 * size, z * size)
        q = [p + f.way(0, 0, -0.05 * size), p + f.way(0, 0, 0.05 * size), p + f.way(0.13 * size, -0.05 * size, z * 0.6 * size)]
        for way in (1, -1):
            m.brush = tone * 0.85 / far.DARK
            m.face(q, f.way(0.4, way, 0), [(0, 0)] * 3)
    for x in (-0.40, -0.30, 0.28, 0.38):
        k.pole(f.at(x * size, 0.09 * size, 0.18 * size), f.at((x + 0.05) * size, 0.05 * size, 0.46 * size), 0.035 * size, tone * 0.75 / far.DARK, m, n=5, thin=0.7)


def butt(k, foot, u, d, r):
    """A cask that the rain fills."""
    foot.stops(k, foot.side(u, d), (-0.38, 0.38), (-0.38, 0.38), 1.0)
    f = foot.side(u, d).frame(0, foot.ground(u, d), 0)
    if foot.afar:
        k.plain(k.oak, f, (-0.28, 0.28), (0, 0.9), (-0.28, 0.28), GREY)
    else:
        k.barrel(f, 0.33, 0.92, GREY * r.uniform(1.2, 1.6), full=vec(0.09, 0.10, 0.10), n=11, solid=False)


@place("wall_leases", 3)
def leases(k, foot, r):
    """The two upper ones of four gardens as wide as four steps, each with a fence of its own kind, down the hill from the Harne Gate. Where the
    tower meets the wall there is a sty."""
    # 1. Wattle, and all of it in rows.
    fence(k, foot, [(290.8, 0.5), (290.8, 13.4), (300.4, 13.4)], "wattle", 1.15, gate=(20.6, 1.4, 94), r=r)
    beds(k, foot, 291.6, (1.4, 12.2), ("cabbage", "leek", "beans", "cabbage", "kale", "leek"), r)
    butt(k, foot, 299.6, 1.0, r)
    # 2. Whatever there was: doors, a shutter, the end of a bed. She is seventy-one, and grows most of all.
    fence(k, foot, [(300.8, 0.5), (300.8, 13.9), (310.6, 13.9), (310.6, 0.5)], "doors", 1.15, gate=(21.4, 1.4, 88), r=r)
    beds(k, foot, 301.7, (3.8, 12.6), ("beans", "cabbage", "kale", "beans", "leek", "cabbage"), r)
    shed(k, foot, 301.6, 2.9, 2.3, back=2.9, front=2.0, roof="boards", sides=("boards", "boards"), before="doors", r=r)
    butt(k, foot, 305.4, 1.0, r)
    # The sty: two low walls, a roof of turf, a trough, and two that sleep.
    fence(k, foot, [(312.4, 0.5), (312.4, 7.4), (321.0, 8.2)], "stones", 0.95, gate=(12.2, 1.1, 0), r=r)
    a, b = 313.0, 316.0
    hut = foot.side()
    for u in (a, b):
        fence(k, foot, [(u, 0.5), (u, 2.6)], "stones", 1.0, r=r, inside=-1)
    g = foot.spans(hut, (a, b), (0.4, 2.6))[1]
    ring = [hut.at(a - 0.35, g + 1.18, 2.95), hut.at(b + 0.35, g + 1.18, 2.95), hut.at(b + 0.35, g + 1.75, 0.35), hut.at(a - 0.35, g + 1.75, 0.35)]
    n = 1 if foot.afar else 6
    turf = lambda i, j: ring[0] + (ring[1] - ring[0]) * i / n + (ring[3] - ring[0]) * j / n + UP * (0.20 + (0 if foot.afar else 0.10 * float(noise([(i * 0.9, j * 0.8, 7.0)], 111)[0])))
    for i in range(n):
        for j in range(n):
            q = [turf(i, j), turf(i + 1, j), turf(i + 1, j + 1), turf(i, j + 1)]
            # Green where it stays wet, and dry and brown where the sun has it.
            dry = 0.6 if foot.afar else float(np.clip(0.6 + 2.2 * noise([(i * 0.55, j * 0.55, 3.0)], 112)[0], 0, 1))
            k.dark.brush, k.dark.shift = (vec(0.058, 0.055, 0.027) * (1 - dry) + vec(0.092, 0.070, 0.038) * dry) * (1 if foot.afar else r.uniform(0.75, 1.25)) / far.DARK, np.zeros(2)
            k.dark.face(q, UP + hut.out * 0.2, [(0, 0)] * 4)
    for p, q in zip(ring, ring[1:] + ring[:1]):
        mid = (p + q) / 2 - sum(ring) / 4
        k.dark.brush = vec(0.060, 0.044, 0.028) / far.DARK
        k.dark.quad(p - UP * 0.05, q - UP * 0.05, q + UP * 0.21, p + UP * 0.21, normal=mid * vec(1, 0, 1))
    k.oak.brush, k.oak.shift = GREY * 0.4, np.zeros(2)
    k.oak.quad(*(q - UP * 0.05 for q in ring), normal=-UP)
    k.dark.brush = vec(0.22, 0.18, 0.14)
    k.dark.quad(hut.at(a, g - 0.2, 0.5), hut.at(b, g - 0.2, 0.5), hut.at(b, g + 1.2, 0.5), hut.at(a, g + 1.2, 0.5), normal=hut.out)
    foot.stops(k, hut, (a - 0.38, b + 0.38), (0.0, 3.0), 2.35)
    foot.dry(hut, (a - 0.35, b + 0.35), (0.35, 2.95), g + 1.65)
    if not foot.afar:
        for _ in range(64):
            i, j = r.uniform(0.1, n - 0.1), r.uniform(0.1, n - 0.1)
            p = turf(i, j)
            for _ in range(4):
                w = r.uniform(0, 2 * pi)
                x = vec(-sin(w), 0, cos(w)) * 0.012
                k.plaster.brush, k.plaster.shift = vec(0.098, 0.102, 0.042) * r.uniform(0.7, 1.3) / vec(0.378, 0.306, 0.182), np.zeros(2)
                k.plaster.face([p - x, p + x, p + vec(cos(w), 0, sin(w)) * 0.07 + UP * r.uniform(0.10, 0.24)], UP + vec(cos(w), 0, sin(w)), [(0, 0), (0.02, 0), (0.01, -0.2)], probes=[p + UP * 0.4] * 3)
        # A gutter stone that broke, for a trough.
        f = foot.side(318.0, 6.0, 12).frame(0, foot.ground(318.0, 6.0), 0)
        for x, z, e, w in ((0, -0.20, 0.72, 0.07), (0, 0.20, 0.72, 0.07), (-0.66, 0, 0.07, 0.20), (0.66, 0, 0.07, 0.20)):
            k.block(f, (x - e, x + e), (-0.05, 0.30), (z - w, z + w), CUT * 0.85, 0.02, skip="d")
        k.dark.brush = vec(0.95, 0.78, 0.50)
        k.dark.quad(f.at(-0.6, 0.17, -0.14), f.at(0.6, 0.17, -0.14), f.at(0.6, 0.17, 0.14), f.at(-0.6, 0.17, 0.14), normal=UP)
    foot.stops(k, foot.side(318.0, 6.0, 12), (-0.74, 0.74), (-0.28, 0.28), 0.3)
    sow(k, foot, 317.6, 2.1, 24, r, 1.12)
    sow(k, foot, 317.2, 3.7, -160, r, 0.86, vec(0.170, 0.125, 0.105))
    foot.stops(k, foot.side(317.5, 2.9), (-0.8, 0.8), (-1.2, 1.2), 0.5)
    line(k, foot, (-86.7, -436.3), (311.4, 13.9), r, hung="yarn", seed=33)


def tall_nettle(k, foot, u, d, tall, r):
    """A nettle that has had a garden to itself, with leaves so large that one sees them from the street."""
    from parish import NETTLE, PLASTER

    p = foot.p(u, d, -0.03)
    top = p + UP * tall + vec(r.uniform(-0.14, 0.14), 0, r.uniform(-0.14, 0.14))
    k.plaster.brush, k.plaster.shift = NETTLE * vec(1.5, 1.1, 0.9) / PLASTER, np.zeros(2)
    for e in (vec(0.012, 0, 0), vec(0, 0, 0.012)):
        k.plaster.face([p - e, p + e, top], unit(vec(e[2], 0, e[0])), [(0, 0), (0.02, 0), (0.01, -tall)], probes=[p + UP * 0.6] * 3)
    turn = r.uniform(0, pi)
    for i in range(6):
        t = 0.24 + 0.74 * i / 5
        q, size = p + (top - p) * t, 1.12 - 0.62 * max(0.0, t - 0.35)
        for e in (0, pi):
            a = turn + i * pi / 2 + e + r.uniform(-0.25, 0.25)
            out, side = vec(cos(a), r.uniform(-0.45, 0.15), sin(a)), vec(-sin(a), 0, cos(a)) * 0.085 * size
            k.plaster.brush = NETTLE * r.uniform(0.7, 1.45) / PLASTER
            tip = q + out * 0.34 * size
            k.plaster.face([q, q + (tip - q) * 0.45 - side + UP * 0.02, tip, q + (tip - q) * 0.45 + side + UP * 0.02], UP + out * 0.4, [(0, 0), (0.05, 0.03), (0.1, 0), (0.05, -0.03)], tones=[0.65, 1.0, 1.1, 1.0], probes=[q + UP * 0.5 + out * 0.2] * 4)


@place("wall_low_leases", 3)
def low_leases(k, foot, r):
    """The two below the tower. The last has gone to nettles since its tenant did not come back."""
    # 3. Pales, with a row of beans against the sun.
    fence(k, foot, [(336.8, 0.5), (336.8, 13.2), (346.6, 13.2)], "pales", 1.2, gate=(20.6, 1.4, 90), r=r)
    beds(k, foot, 337.6, (3.4, 12.0), ("leek", "cabbage", "bare", "beans", "kale", "cabbage"), r)
    shed(k, foot, 341.4, 4.2, 2.6, back=3.2, front=2.1, roof="thatch", sides=("wattle", "low"), within=filled("tools"), r=r)
    butt(k, foot, 340.4, 1.0, r)
    # 4. Nobody's now.
    fence(k, foot, [(347.0, 0.5), (347.0, 12.9), (356.6, 12.7), (356.6, 0.5)], "rails", 1.1, gate=(20.0, 1.6, 95), r=r, tone=0.85)
    beds(k, foot, 348.0, (1.6, 11.6), ("fallow", None, "fallow", None, "fallow", None), r)
    if not foot.afar:
        # They stand in thickets, thickest by the rails, where nobody has set foot since. Only before the gate is there a way in.
        for _ in range(110):
            u, d = r.uniform(347.35, 356.25), 12.2 - 9.8 * r.random() ** 1.7
            if abs(u - 354.6) < 0.7 and d > 10.6:
                u += 1.4 * (1 if u > 354.6 else -1)
            tall_nettle(k, foot, u, d, r.uniform(1.0, 1.6), r)
