"""What some houses have on the streets inside the western wall, for the ones who live there.

Six houses of three streets have one thing each that one remembers (`features/implemented/vertikalitet/M10C_vastra_gatorna.md`). `Street.across` says which
house has what, as for those of `opposite.py`, and two hang in the hoist (`Street.arms`):

    {"omb_f0220": ("oven",)}

All of it hangs `CLEAR` over the street or lies on the wall, so nothing here stops a body. What it looks like from far away is put on `h.simple`, and
`opposite.afar` draws it.
"""
from math import cos, pi, sin

import numpy as np

import far
import yard
from frame import OLD
from kit import UP, unit, vec
from opposite import CHALK, HEMP, HUNG, WHITE, plain, pole_of

COPPER = vec(0.330, 0.128, 0.052)
# Horn and pale wood: the ear of the merchant.
HORN = vec(0.300, 0.205, 0.098)
# Laths fresh from the saw, against the old oak of the house.
LATH = vec(0.400, 0.300, 0.178)
# What his father dyes.
WOAD = vec(0.050, 0.098, 0.190)
CANVAS = vec(0.355, 0.300, 0.215)
WAX = vec(0.300, 0.030, 0.020)
IRON = vec(0.022, 0.021, 0.020)


def sweep(m, points, radii, tones, n=8, caps=(False, False), up=UP, flat=None):
    """A round piece along a line, as thick at each point as it says there. The corners go from ring to ring without turning."""
    points = [np.asarray(p, float) for p in points]
    ways = [unit(b - a) for a, b in zip(points, points[1:])]
    ways = [ways[0], *(unit(a + b) for a, b in zip(ways, ways[1:])), ways[-1]]
    x = unit(np.cross(ways[0], up if abs(ways[0] @ up) < 0.9 else vec(1, 0, 0)))
    rings = []
    for p, way, rad in zip(points, ways, radii):
        x = unit(x - way * (x @ way))
        z = np.cross(way, x)
        a, b = (rad, rad) if np.isscalar(rad) else rad
        rings.append([(p + x * cos(2 * pi * k / n) * a + z * sin(2 * pi * k / n) * b, x * cos(2 * pi * k / n) + z * sin(2 * pi * k / n)) for k in range(n)])
    run = 0.0
    for j, (one, two) in enumerate(zip(rings, rings[1:])):
        long = float(np.linalg.norm(points[j + 1] - points[j]))
        m.brush = np.asarray(tones[j], float)
        # Where it flares the light falls otherwise than where it is straight.
        for k in range(n):
            q = [one[k], one[(k + 1) % n], two[(k + 1) % n], two[k]]
            face = unit(np.cross(q[2][0] - q[0][0], q[3][0] - q[1][0]))
            side = sum(w for _, w in q)
            face = face if face @ side >= 0 else -face
            wide = 2 * pi * (radii[j] if np.isscalar(radii[j]) else max(radii[j])) / n
            m.face([p for p, _ in q], face, [(k * wide, -run), (k * wide + wide, -run), (k * wide + wide, -run - long), (k * wide, -run - long)], [w + 1.5 * face for _, w in q])
        run += long
    for ring, way, wanted in ((rings[0], -ways[0], caps[0]), (rings[-1], ways[-1], caps[1])):
        if wanted:
            m.face([p for p, _ in ring], way, [(0, 0)] * n)
    return rings


def panel(m, ring, way, tone, off=0.30):
    """A flat piece that takes its shade from a little way out, and not from what lies behind it."""
    m.brush = np.asarray(tone, float)
    m.face(ring, way, [(0, 0)] * len(ring), probes=[np.asarray(p) + unit(np.asarray(way, float)) * off for p in ring])


# Clemence Rud makes wicks, and candles are what others make of them.


def wicks(k, h, p, y, out, posts, r):
    """An open storey full of wicks: white cotton in thousands, doubled over rods and hung to dry. The wind comes in from one side and takes them all the
    same way, so from the street it looks as if it rained in there. The last rod is nearly empty: that one she is making now."""
    s, (foot, head) = h.side, y
    top = head - 0.27
    long = min(1.42, top - foot - 1.16)
    empty = len(posts) - 2
    seen = []
    # Behind them it is dark, but for the two windows of the wall (`lane.gallery`), which are lit when she sits up late.
    low, high = foot + 0.70, foot + 0.80 + min(1.15, head - foot - 1.0)
    holes = [p.a + p.wide * e for e in (0.2, 0.8)]
    edges = [p.a + 0.05, holes[0] - 0.45, holes[0] + 0.45, holes[1] - 0.45, holes[1] + 0.45, p.b - 0.05]
    dark = [(edges[0], edges[-1], foot + 0.05, low), (edges[0], edges[-1], high, head - 0.05)] + [(edges[n], edges[n + 1], low, high) for n in (0, 2, 4)]
    for a, b, y0, y1 in dark:
        panel(k.dark, [s.at(a, y0, 0.24), s.at(b, y0, 0.24), s.at(b, y1, 0.24), s.at(a, y1, 0.24)], s.out, plain((0.034, 0.028, 0.023)))
    for i, (a, b) in enumerate(zip(posts, posts[1:])):
        for row, (d, more, share) in enumerate(((out - 0.16, 0.0, 1.0), (out - 0.52, 0.10, 0.52))):
            line = lambda t, a=a, b=b, d=d: s.at(a + 0.02 + (b - a - 0.04) * t, top - 0.02 * sin(pi * t), d)
            k.pole(line(0), line(1), 0.024, OLD * 0.85, n=5, thin=1.0, ends=False)
            # What is left on the last rod is at one end of it.
            stop = 0.30 if i == empty and row == 0 else 1.0
            wide = b - a - 0.22
            count = int(wide / 0.068)
            for n in range(count):
                t = (n + 0.5) / count
                if t > stop or r.random() < 0.05:
                    continue
                c = a + 0.11 + wide * t + r.uniform(-0.016, 0.016)
                half, deep = r.uniform(0.011, 0.018), long + more + r.uniform(-0.10, 0.06)
                # Bent, and the more the lower down: a gust goes along the storey.
                gust = 0.17 + 0.10 * sin(2.1 * c + 1.4 * row) + r.uniform(-0.025, 0.025)
                sway = 0.05 + 0.06 * sin(1.7 * c + 2.0)
                at = lambda x, e, d=d, c=c, deep=deep, gust=gust, sway=sway: s.at(min(c + x + gust * e ** 1.7, b - 0.05), top + 0.03 - deep * e, d + 0.03 + sway * e ** 1.7)
                tone = plain(WHITE[2] * r.uniform(0.94, 1.10) * share)
                for e0, e1, light in ((0.0, 0.5, 0.86), (0.5, 1.0, 1.06)):
                    ring = [at(-half, e0), at(half, e0), at(half * 0.9, e1), at(-half * 0.9, e1)]
                    k.dark.brush = tone * light
                    k.dark.face(ring, s.out, [(0, 0)] * 4, probes=[q + s.out * 0.35 for q in ring])
        seen.append((a + 0.11, b - 0.11, top - long, top, 0.30 if i == empty else 1.0))

    def simple(k):
        """From far away: the dark of the storey, and before it each bay of them as one pale field, askew."""
        far.flat(k.dark, s, (posts[0], posts[-1]), (foot + 0.30, head - 0.18), out - 0.07, plain((0.040, 0.032, 0.026)))
        for a, b, low, high, stop in seen:
            for t in range(4):
                if (t + 0.5) / 4 < max(stop, 0.2):
                    x0, x1 = (a + (b - a) * e / 4 + f for e, f in ((t, 0.03), (t + 1, -0.05)))
                    ring = [s.at(x0 + 0.12, low, out - 0.03), s.at(min(x1 + 0.12, b), low, out - 0.03), s.at(x1, high, out - 0.03), s.at(x0, high, out - 0.03)]
                    k.dark.brush = plain(WHITE[1] * 0.46)
                    k.dark.face(ring, s.out, [(0, 0)] * 4, probes=far.probes(ring, s.out))
        for u in posts[1:-1]:
            far.flat(k.oak, s, (u - 0.09, u + 0.09), (foot + 0.30, head - 0.18), out + 0.0, OLD * 0.7)
        far.flat(k.oak, s, (posts[0], posts[-1]), (foot + 0.30, foot + 0.98), out + 0.01, OLD * 0.72)

    keep(h, simple)


def keep(h, form):
    h.simple = getattr(h, "simple", []) + [form]


# Gile Bram has a cookshop, and has carried buckets at a fire.


def oven(k, h, clear, r):
    """A hearth with a stone round it, out of the house altogether: a drum of stone on corbels before the first storey, with a roof of slabs of its own, and its pipe
    goes up between the two gables. He tells the whole ward that a covered hearth is sense."""
    s = h.side
    u = h.parts[0].b if len(h.parts) > 1 else 0.0
    first = min(h.parts[0].feet)
    foot = max(p.feet[first] for p in h.parts)
    out = max(p.outs[first] for p in h.parts)
    front = max(p.front for p in h.parts)
    # The pipe stands half in the wall of the storeys, and that goes farther out than the first.
    pipe = min(front + 0.06, out + 0.62)
    ridge = h.eave + min((h.rise if len(h.parts) == 1 else min(p.wide / 2 * 1.12, h.rise - 0.3)) for p in h.parts)
    top = ridge - 0.25
    y0 = max(clear + 0.10, foot - 0.10)
    turns = np.linspace(-0.62 * pi, 0.62 * pi, 14)
    ring = lambda y, wide, deep, d: [s.at(u + wide * sin(t), y, d + deep * cos(t)) for t in turns]
    looks_to = lambda t: s.along * sin(t) + s.out * cos(t)

    def course(low, high, wide, deep, d, tone, shift, stones, wide2=None, deep2=None):
        """One course: the dark of the joints, and before it the stones, each a little out of line."""
        w2, d2 = wide2 or wide, deep2 or deep
        a, b = ring(low, wide, deep, d), ring(high, w2, d2, d)
        k.dark.brush = plain((0.052, 0.046, 0.040))
        for i in range(len(turns) - 1):
            k.dark.face([a[i], a[i + 1], b[i + 1], b[i]], looks_to((turns[i] + turns[i + 1]) / 2), [(0, 0)] * 4)
        cuts = np.clip(np.linspace(turns[0], turns[-1], stones + 1) + shift * (turns[-1] - turns[0]) / stones, turns[0], turns[-1])
        for t0, t1 in zip(cuts, cuts[1:]):
            if t1 - t0 < 0.08:
                continue
            gap, proud = 0.013 / wide, r.uniform(0.014, 0.040)
            t0, t1 = t0 + gap, t1 - gap
            at = lambda t, v, g=proud: s.at(u + (wide + (w2 - wide) * v + g) * sin(t), low + 0.012 + (high - low - 0.024) * v, d + (deep + (d2 - deep) * v + g) * cos(t))
            k.cut.brush, k.cut.shift = tone * r.uniform(0.70, 1.16) * vec(1, r.uniform(0.96, 1.02), r.uniform(0.90, 1.04)), r.uniform(0, 1, 2)
            middle = (t0 + t1) / 2
            for x0, x1 in ((t0, middle), (middle, t1)):
                q = [at(x0, 0), at(x1, 0), at(x1, 1), at(x0, 1)]
                way = unit(looks_to((x0 + x1) / 2) + UP * 0.6 * ((wide - w2) / (high - low)))
                size = float(np.linalg.norm(q[1] - q[0]))
                k.cut.face(q, way, [(0, 0), (size, 0), (size, low - high), (0, low - high)], [unit(way + looks_to(x) * 0.8) for x in (x0, x1, x1, x0)])
            for v, way in ((0, -UP), (1, UP)):
                k.cut.quad(at(t0, v), at(t1, v), at(t1, v, 0.0), at(t0, v, 0.0), normal=way)

    stone = vec(0.72, 0.66, 0.58)
    # Three courses go out over each other, then the drum.
    y, wide, deep = y0, 0.62, 0.52
    k.cut.brush, k.cut.shift = stone * 0.5, np.zeros(2)
    under = ring(y0, wide, deep, out)
    k.cut.face(under, -UP, [(float((q - s.o) @ s.along), float((q - s.o) @ s.out)) for q in under])
    for i, (more, high) in enumerate(((0.0, 0.19), (0.24, 0.19), (0.44, 0.21))):
        if i:
            a, b = ring(y, wide, deep, out), ring(y, 0.62 + more, 0.52 + more, out)
            k.cut.brush = stone * 0.55
            for j in range(len(turns) - 1):
                k.cut.quad(a[j], a[j + 1], b[j + 1], b[j], normal=-UP)
        wide, deep = 0.62 + more, 0.52 + more
        course(y, y + high, wide, deep, out, stone * 0.92, 0.25 * (-1) ** i, 5 + i)
        y += high
    drum = (y, wide, deep)
    # As high as a man reaches in, in four courses.
    for i in range(4):
        high = 0.31 * r.uniform(0.86, 1.14)
        course(y, y + high, wide, deep, out, stone, 0.25 * (-1) ** i + r.uniform(-0.12, 0.12), 6)
        y += high
    shoulder = y
    # Its roof: slabs in four rows, each over the one below, from the eaves to the pipe.
    eaves, rows = (y - 0.06, wide + 0.17, deep + 0.17), 5
    slab = lambda t: (eaves[0] + 1.02 * t, eaves[1] + (0.40 - eaves[1]) * t, eaves[2] + (0.36 - eaves[2]) * t, out + (pipe - out) * t)
    a = ring(*eaves, out)
    k.dark.brush = plain((0.030, 0.026, 0.022))
    k.dark.face(a, -UP, [(0, 0)] * len(a))
    for i in range(rows):
        one, two = slab(i / rows), slab((i + 1.25) / rows)
        lift = 0.030
        count = max(4, round(11 * (1 - 0.6 * i / rows)))
        cuts = np.linspace(turns[0], turns[-1], count + 1) + 0.25 * (-1) ** i * (turns[-1] - turns[0]) / count
        cuts = np.clip(cuts, turns[0], turns[-1])
        for t0, t1 in zip(cuts, cuts[1:]):
            if t1 - t0 < 0.05:
                continue
            drop = r.uniform(-0.02, 0.03)
            at = lambda t, e, up: s.at(u + e[1] * sin(t), e[0] + up, e[3] + e[2] * cos(t))
            q = [at(t0 + 0.012, one, lift - drop), at(t1 - 0.012, one, lift - drop), at(t1 - 0.012, two, 0.0), at(t0 + 0.012, two, 0.0)]
            way = unit(looks_to((t0 + t1) / 2) + UP * 0.9)
            k.cut.brush, k.cut.shift = vec(0.50, 0.47, 0.45) * r.uniform(0.70, 1.18), r.uniform(0, 1, 2)
            k.cut.quad(*q, normal=way)
            k.cut.brush = vec(0.32, 0.30, 0.28)
            k.cut.quad(q[0], q[1], q[1] - UP * 0.045, q[0] - UP * 0.045, normal=looks_to((t0 + t1) / 2))
    # The pipe, four stones round, and black with soot towards the top.
    y, n = slab(0.90)[0], 0
    while y < top - 0.42 - 0.05:
        high = min(0.27 * r.uniform(0.9, 1.1), top - 0.42 - y)
        soot = 1.0 - 0.50 * max(0.0, (y - (top - 1.9)) / 1.9)
        course(y, y + high, 0.355, 0.33, pipe, stone * 0.94 * soot, 0.25 * (-1) ** n, 3)
        y += high
        n += 1
    stem = y
    # It is made fast to the house with two bands of iron, and one goes round the drum.
    for v, wide_, deep_, d in ((drum[0] + 0.66, wide + 0.045, deep + 0.045, out), (max(h.eave - 0.55, slab(1)[0] + 0.3), 0.402, 0.377, pipe), (top - 1.15, 0.402, 0.377, pipe)):
        a, b = ring(v - 0.035, wide_, deep_, d), ring(v + 0.035, wide_, deep_, d)
        k.dark.brush = plain(IRON * 1.6)
        for i in range(len(turns) - 1):
            k.dark.face([a[i], a[i + 1], b[i + 1], b[i]], looks_to((turns[i] + turns[i + 1]) / 2), [(0, 0)] * 4)
    # The hatch where he takes out the ashes, in a frame of iron. It is shut.
    f = s.frame(u, drum[0] + 0.10, out + deep + 0.01)
    for (x, v, z), tone in ((((-0.24, 0.24), (-0.04, 0.46), (-0.10, 0.045)), IRON * 2.4), (((-0.18, 0.18), (0.02, 0.40), (0.0, 0.065)), IRON * 1.1)):
        k.plain(k.dark, f, x, v, z, plain(tone), skip="b", spread=0)
    # The cap: a slab on four short posts, and black between them.
    rad, g = 0.44, s.frame(u, stem, pipe)
    k.plain(k.cut, g, (-rad, rad), (0.0, 0.09), (-rad, rad), vec(0.58, 0.54, 0.49), skip="")
    for x in (-1, 1):
        for z in (-1, 1):
            k.plain(k.cut, g, sorted((x * 0.37, x * 0.24)), (0.09, 0.32), sorted((z * 0.37, z * 0.24)), vec(0.44, 0.41, 0.38), skip="ud")
    k.plain(k.dark, g, (-0.22, 0.22), (0.09, 0.32), (-0.22, 0.22), plain((0.012, 0.011, 0.010)), skip="ud", spread=0)
    k.plain(k.cut, g, (-rad - 0.03, rad + 0.03), (0.32, 0.42), (-rad - 0.03, rad + 0.03), vec(0.54, 0.51, 0.46), skip="")

    def simple(k):
        tone = lambda c: far.plain("cut", np.asarray(c, float))
        few = np.linspace(turns[0], turns[-1], 6)
        some = lambda y, wide, deep, d: [s.at(u + wide * sin(t), y, d + deep * cos(t)) for t in few]
        rings = [some(y0, 0.62, 0.52, out), some(drum[0], wide, deep, out), some(shoulder, wide, deep, out), some(*eaves, out), some(*slab(1.0))]
        for a, b, colour in ((rings[0], rings[1], stone * 0.62), (rings[1], rings[2], stone * 0.80), (rings[3], rings[4], vec(0.44, 0.42, 0.40))):
            for i in range(5):
                look = looks_to((few[i] + few[i + 1]) / 2) + UP * (0.8 if a is rings[3] else 0.0)
                q = [a[i], a[i + 1], b[i + 1], b[i]]
                k.dark.brush = tone(colour)
                k.dark.face(q, look, [(0, 0)] * 4, probes=far.probes(q, unit(look)))
        k.dark.brush = tone(stone * 0.3)
        k.dark.face(rings[0], -UP, [(0, 0)] * 6)
        k.plain(k.dark, s.frame(u, slab(0.9)[0], pipe), (-0.35, 0.35), (0.0, stem - slab(0.9)[0]), (-0.30, 0.33), tone(stone * 0.68), skip="udb", spread=0)
        k.plain(k.dark, g, (-rad, rad), (0.0, 0.42), (-rad, rad), tone(vec(0.44, 0.41, 0.38)), skip="d", spread=0)

    keep(h, simple)
    return y0 >= clear and stem > slab(1.0)[0]


# Cobb is fourteen and sleeps where there is room.


def chamber(k, h, clear, r, where):
    """A chamber that a boy has made for himself, of the laths that the cloth is stretched on: as large as he is, hung out under the gable by two beams and
    a rope, and askew. One gets there by a ladder of rope, and that is pulled up."""
    s = h.side
    u, foot, out = pole_of(h, where, 0.0)
    half, deep, tall = 0.92, 1.16, 1.70
    # A load has to go by under all that is so far out.
    floor = max(foot + 0.62, clear + 0.45, h.under["street"] + h.street.load + 0.42)
    top = floor + tall
    if top > h.eave - 0.10:
        floor, top = h.eave - 0.10 - tall, h.eave - 0.10
    f = s.frame(u, floor, out + 0.03).on(roll=-3.4)
    # Two beams under it, too thick for it: the only thing that his uncle lent a hand with. They go in at the wall.
    for x in (-0.55, 0.52):
        k.beam(f.at(x, -0.09, -0.35), f.at(x, -0.09, deep + 0.22), 0.13, 0.15, OLD * 0.60, chip=0.012)
        k.beam(f.at(x, -0.62, 0.0), f.at(x, -0.10, deep * 0.72), 0.09, 0.10, OLD * 0.55, chip=0, ends=False)
    k.dark.brush = plain((0.050, 0.038, 0.027))
    ring = [f.at(-half, 0.0, 0.0), f.at(half, 0.0, 0.0), f.at(half, 0.0, deep), f.at(-half, 0.0, deep)]
    k.dark.face(ring, -UP, [(0, 0)] * 4)
    # The dark within, seen between the laths.
    for a, b, way in (((-half, deep), (half, deep), f.z), ((-half, 0.0), (-half, deep), -f.x), ((half, 0.0), (half, deep), f.x)):
        back = lambda q, v: f.at(q[0] * 0.965, v, q[1] * 0.965)
        high = lambda q: tall - 0.34 * q[1] / deep - 0.03
        panel(k.dark, [back(a, 0.0), back(b, 0.0), back(b, high(b)), back(a, high(a))], way, plain((0.022, 0.018, 0.014)), 0.02)
    window = (-0.36, 0.20, 0.62, 1.08)

    def lath(q0, q1, low, high, way, tone):
        """One lath from place to place, with its two edges."""
        k.oak.brush, k.oak.shift = tone, r.uniform(0, 1, 2)
        ring = [f.at(q0[0], low[0], q0[1]), f.at(q1[0], low[1], q1[1]), f.at(q1[0], high[1], q1[1]), f.at(q0[0], high[0], q0[1])]
        k.oak.face([p + way * 0.020 for p in ring], way, [(low[0], 0.0), (low[1], 0.09), (high[1], 0.09), (high[0], 0.0)], probes=[p + way * 0.30 for p in ring])
        k.oak.brush = tone * 0.45
        for a, b in ((ring[1], ring[2]), (ring[0], ring[3])):
            k.oak.face([a, a + way * 0.020, b + way * 0.020, b], unit(a - (ring[0] + ring[1]) / 2 + 1e-9), [(0, 0), (0.02, 0), (0.02, 1), (0, 1)])

    # Laths stand all round, no two as long as each other, and one board that was a door.
    for a, b, way in (((-half, deep), (half, deep), f.z), ((-half, 0.0), (-half, deep), -f.x), ((half, 0.0), (half, deep), f.x)):
        long = float(np.hypot(b[0] - a[0], b[1] - a[1]))
        t = 0.0
        while t < long - 0.03:
            wide = min(r.uniform(0.062, 0.105), long - t)
            q0, q1 = ([a[i] + (b[i] - a[i]) * e / long for i in (0, 1)] for e in (t, t + wide))
            tone = LATH / vec(0.26, 0.19, 0.12) * r.uniform(0.62, 1.18) * vec(1, r.uniform(0.94, 1.03), r.uniform(0.86, 1.06))
            roof = [tall - 0.34 * q[1] / deep for q in (q0, q1)]
            low = -0.10 + r.uniform(-0.09, 0.05)
            spans = [([low, low], [roof[0], roof[1]])]
            if way is f.z and q1[0] > window[0] and q0[0] < window[1]:
                spans = [([low, low], [window[2]] * 2), ([window[3]] * 2, roof)]
            for lo, hi in spans:
                lath(q0, q1, lo, hi, way, tone)
            t += wide + r.uniform(0.008, 0.030)
    # Three rails hold them, tied and not nailed.
    for v in (0.16, 0.56, 1.13):
        for a, b, way in (((-half - 0.04, deep), (half + 0.04, deep), f.z), ((-half, 0.0), (-half, deep + 0.03), -f.x), ((half, 0.0), (half, deep + 0.03), f.x)):
            lean = r.uniform(-0.02, 0.02)
            if v > tall - 0.34 * a[1] / deep - 0.05:
                continue
            k.beam(f.at(a[0], v - lean, a[1]) + way * 0.035, f.at(b[0], v + lean, b[1]) + way * 0.035, 0.05, 0.075, OLD * r.uniform(0.62, 0.85), chip=0)
    # A shutter as large as a hand's work goes, propped open on a stick, and it is dark within.
    a, b, lo, hi = window
    panel(k.dark, [f.at(x, v, deep + 0.004) for x, v in ((a, lo), (b, lo), (b, hi), (a, hi))], f.z, plain((0.010, 0.009, 0.008)), 0.02)
    g = f.on((a + b) / 2, hi + 0.04, deep + 0.05, pitch=-52)
    k.plain(k.oak, g, (-(b - a) / 2 - 0.05, (b - a) / 2 + 0.05), (-0.50, 0.0), (0.0, 0.022), LATH / vec(0.26, 0.19, 0.12) * 0.95, skip="")
    k.pole(f.at(b - 0.05, lo + 0.02, deep + 0.03), g.at((b - a) / 2 - 0.05, -0.44, 0.0), 0.011, OLD * 0.7, n=4)
    # A strip of his father's blue hangs out over the sill, the only thing in the street that has it.
    k.dark.shift = np.zeros(2)
    drape = lambda i, j: f.at(a + 0.05 + (b - a - 0.10) * i / 4, lo + 0.03 - 0.60 * j / 2, deep + 0.075 + 0.018 * cos(2.6 * i + j) + 0.02 * (j > 0))
    for i in range(4):
        for j in range(2):
            q = [drape(i, j), drape(i + 1, j), drape(i + 1, j + 1), drape(i, j + 1)]
            k.dark.brush = plain(WOAD * (1.12 if i % 2 else 0.80))
            k.dark.face(q, f.z, [(0, 0)] * 4, probes=[e + f.z * 0.3 for e in q])
    # The roof: old boards over the laths, a piece of cloth over the boards, and stones on that.
    low, high = tall - 0.40, tall + 0.06
    for i in range(5):
        x0, x1 = -half - 0.10 + (2 * half + 0.20) * i / 5, -half - 0.10 + (2 * half + 0.20) * (i + 1) / 5 - 0.012
        e, d = deep + r.uniform(0.10, 0.22), r.uniform(-0.01, 0.02)
        q = [f.at(x0, low + d, e), f.at(x1, low + d, e), f.at(x1, high + d, 0.0), f.at(x0, high + d, 0.0)]
        k.tint(k.oak, OLD * r.uniform(0.70, 1.15), 0.05)
        k.oak.quad(*q, normal=UP + f.z * 0.3)
        k.oak.brush = OLD * 0.35
        k.oak.quad(*(p - UP * 0.035 for p in q), normal=-UP)
        k.oak.quad(q[0], q[1], q[1] - UP * 0.035, q[0] - UP * 0.035, normal=f.z, long=0)
    slope = (high - low) / deep
    cloth = lambda x, z: f.at(x, high - slope * z + 0.045, z)
    k.dark.brush = plain(vec(0.120, 0.140, 0.165))
    for i in range(3):
        x0, x1 = -0.40 + 0.36 * i, -0.40 + 0.36 * (i + 1)
        tones = [0.9 + 0.12 * (i % 2)] * 4
        k.dark.face([cloth(x0, deep + 0.10), cloth(x1, deep + 0.10), cloth(x1, 0.05), cloth(x0, 0.05)], UP + f.z * 0.3, [(0, 0)] * 4, tones=tones)
        edge = [cloth(x0, deep + 0.10), cloth(x1, deep + 0.10)]
        drop = [0.10 + 0.07 * ((i + e) % 2) for e in (0, 1)]
        k.dark.face([edge[0], edge[1], edge[1] + f.z * 0.10 - UP * drop[1], edge[0] + f.z * 0.10 - UP * drop[0]], f.z, [(0, 0)] * 4)
    for x, z in ((-0.30, 0.75), (0.48, 0.90), (0.10, 0.25)):
        k.plain(k.cut, _on(f, x, high - slope * z + 0.05, z, r), (-0.09, 0.09), (0.0, 0.10), (-0.07, 0.07), vec(0.62, 0.58, 0.52), skip="d")
    # Two ropes go up to the beam of the gable.
    for x in (-half + 0.03, half - 0.03):
        k.rope([f.at(x, low + 0.05, deep), s.at(u + x * 0.92, h.eave + 0.12, out + 0.10)], 0.017, base=HEMP, n=4)
    # And the ladder is rolled up and hangs by the sill, for whoever has a door of his own can shut it.
    c = f.at(0.42, -0.20, deep + 0.10)
    if c[1] - s.o[1] - 0.17 > clear:
        for i in range(9):
            a = 2.0 * i
            rad = 0.045 + 0.012 * i
            p = c + f.y * rad * cos(a) + f.z * rad * sin(a)
            k.pole(p - f.x * 0.21, p + f.x * 0.21, 0.017, LATH / vec(0.26, 0.19, 0.12) * r.uniform(0.7, 1.05), n=5, thin=1.0)
        for way in (-0.15, 0.15):
            k.rope([c + f.x * way + f.y * 0.15 * cos(t) + f.z * 0.15 * sin(t) for t in np.linspace(0, 2 * pi, 8)], 0.016, base=HEMP, n=4)
            k.rope([c + f.x * way + f.y * 0.14, f.at(0.42 + way, 0.05, deep + 0.05)], 0.014, base=HEMP, n=4)

    def simple(k):
        wood = plain(LATH * 0.62)
        for a, b, way in (((-half, deep), (half, deep), f.z), ((-half, 0.0), (-half, deep), -f.x), ((half, 0.0), (half, deep), f.x)):
            q = [f.at(a[0], -0.12, a[1]), f.at(b[0], -0.12, b[1]), f.at(b[0], tall - 0.34 * b[1] / deep, b[1]), f.at(a[0], tall - 0.34 * a[1] / deep, a[1])]
            k.dark.brush = wood * (1.0 if way is f.z else 0.8)
            k.dark.face(q, way, [(0, 0)] * 4, probes=far.probes(q, way))
        k.dark.brush = plain((0.05, 0.04, 0.03))
        k.dark.face([f.at(x, -0.12, z) for x, z in ((-half, 0), (half, 0), (half, deep), (-half, deep))], -UP, [(0, 0)] * 4)
        q = [f.at(x, v, deep + 0.02) for x, v in ((window[0], window[2]), (window[1], window[2]), (window[1], window[3]), (window[0], window[3]))]
        k.dark.brush = plain((0.012, 0.011, 0.010))
        k.dark.face(q, f.z, [(0, 0)] * 4, probes=far.probes(q, f.z))
        q = [f.at(x, v, deep + 0.05) for x, v in ((window[0], 0.05), (window[1], 0.05), (window[1], window[2]), (window[0], window[2]))]
        k.dark.brush = plain(WOAD)
        k.dark.face(q, f.z, [(0, 0)] * 4, probes=far.probes(q, f.z))
        q = [f.at(-half - 0.1, low, deep + 0.18), f.at(half + 0.1, low, deep + 0.18), f.at(half + 0.1, high, 0), f.at(-half - 0.1, high, 0)]
        k.dark.brush = plain(vec(0.150, 0.140, 0.130))
        k.dark.face(q, UP + f.z * 0.3, [(0, 0)] * 4, probes=far.probes(q, UP))

    keep(h, simple)
    return floor - 0.62 >= clear


def _on(f, x, y, z, r):
    return f.on(x, y, z, turn=float(r.uniform(-30, 30)), pitch=20)


# Sibbe Rusk nurses a child, and keeps shop under the room where it sleeps.


def horn(k, h, clear, r, way=1):
    """An ear for the house: a horn as long as two people, with its mouth at the window of the nursery. It goes down over the front and in to the wall, and ends in a
    small funnel at the height of an ear beside the counter, so that whoever stands there hears the child."""
    s = h.side
    first = min(h.parts[0].feet)
    p = max(h.parts, key=lambda p: p.wide)
    foot, out = p.feet[first], p.outs[first]
    panes = sorted((q for q in h.panes if p.a < q[0] < p.b and foot < q[1] < h.eave), key=lambda q: way * q[0])
    if not panes:
        return False
    # The window farthest that way, and of a pair the side of it that is free.
    c, sill, w, high = panes[-1][:4]
    while any(abs(q[0] + way * (w / 2 + q[2] / 2) - c) < 0.35 and q[0] != c for q in panes):
        c = next(q[0] for q in panes if abs(q[0] + way * (w / 2 + q[2] / 2) - c) < 0.35 and q[0] != c)
    mouth = c - way * (w / 2 + 0.16)
    y, d = sill + high * 0.55, out + 0.40
    end = max(-h.half + 0.45, min(h.half - 0.45, mouth - way * 3.1))
    line = [
        (0.0, 0.0, 0.0, 0.40), (0.10, -0.005, 0.0, 0.315), (0.24, -0.02, 0.0, 0.225), (0.46, -0.06, -0.02, 0.160), (0.80, -0.15, -0.06, 0.120), (1.40, -0.38, -0.12, 0.098),
    ]
    points = [s.at(mouth - way * a, y + b, d + e) for a, b, e, _ in line]
    radii = [q[3] for q in line]
    low = foot + 0.10
    for t, rad in ((0.55, 0.088), (1.0, 0.080)):
        a = mouth - way * 1.40
        points.append(s.at(a + (end + way * 0.18 - a) * t, y - 0.38 + (low + 0.16 - y + 0.38) * t, d - 0.12))
        radii.append(rad)
    # Round the corner, down past the joists, and in to the wall.
    points += [s.at(end, low - 0.03, d - 0.13), s.at(end, foot - 0.20, d - 0.16)]
    radii += [0.076, 0.074]
    joint = max(clear + 0.10, foot - 0.44)
    points += [s.at(end, joint, 0.42 * (d - 0.16)), s.at(end, clear + 0.04, 0.088)]
    radii += [0.070, 0.066]
    floor = max(h.under["reach"], h.street.bank)
    points += [s.at(end, floor + 1.95, 0.088), s.at(end, floor + 1.72, 0.088)]
    radii += [0.062, 0.060]
    # It is of horn by the mouth, and of elder wood from there on.
    tones = [plain(HORN * (1.0 if i < 5 else 0.62) * r.uniform(0.88, 1.10)) for i, _ in enumerate(points)]
    # The mouth is lighter, where the horn is thin.
    tones[0], tones[1] = plain(HORN * 1.12), plain(HORN * 1.05)
    k.dark.shift = np.zeros(2)
    sweep(k.dark, points, radii, tones, n=10)
    along = s.along * way
    # Into the mouth one sees a little way, and then it is dark.
    ring = lambda rad, back, n=12: [s.at(mouth - way * back, y, d) + UP * rad * cos(2 * pi * i / n) + s.out * rad * sin(2 * pi * i / n) for i in range(n)]
    for one, two, tone in ((ring(0.40, 0.0), ring(0.24, 0.17), HORN * 0.62), (ring(0.24, 0.17), ring(0.13, 0.40), HORN * 0.22)):
        for i in range(12):
            j = (i + 1) % 12
            k.dark.brush = plain(tone)
            k.dark.face([one[i], one[j], two[j], two[i]], along * 0.6 + (s.at(mouth, y, d) - (one[i] + one[j]) / 2) * 2, [(0, 0)] * 4)
    k.dark.brush = plain((0.012, 0.010, 0.008))
    k.dark.face(ring(0.13, 0.40), along, [(0, 0)] * 12)
    lip = ring(0.415, -0.004)
    for i in range(12):
        k.pole(lip[i], lip[(i + 1) % 12], 0.018, plain(HORN * 0.55), k.dark, 4, 1.0, ends=False, spread=0.02)
    # Bands of iron where the pieces go into each other, and three hooks that hold it.
    for i in (3, 5, 7, 9):
        a, b = points[i], points[i + 1]
        t = unit(b - a)
        k.pole(a - t * 0.03, a + t * 0.03, radii[i] + 0.012, plain(IRON * 1.8), k.dark, 8, 1.0, spread=0.02)
    for i in (3, 5, 7):
        a = points[i]
        k.pole(a - UP * (radii[i] + 0.01), a - UP * (radii[i] + 0.02) - s.out * (float((a - s.o) @ s.out) - out + 0.03), 0.018, plain(IRON * 1.8), k.dark, 4, 1.0, spread=0.02)
    # The small funnel at the ear.
    f = s.frame(end, floor + 1.60, 0.088)
    k.dark.brush = plain(HORN * 1.05)
    k.lathe(k.dark, f, [(0.074, 0.0), (0.066, 0.05), (0.056, 0.13)], n=8)
    k.dark.brush = plain((0.012, 0.010, 0.008))
    k.dark.face([f.at(0.070 * cos(2 * pi * i / 8), 0.004, 0.070 * sin(2 * pi * i / 8)) for i in range(8)], -UP, [(0, 0)] * 8)

    def simple(k):
        some = (0, 2, 4, 7, 9)
        sweep(k.dark, [points[i] for i in some], [radii[i] for i in some], [plain(HORN * 0.80)] * 5, n=5)
        k.dark.brush = plain(HORN * 0.25)
        k.dark.face(ring(0.36, -0.01, 6), along, [(0, 0)] * 6)

    keep(h, simple)
    return True


# What hangs in the hoist. Jos Mere is a carrier, and his papers are in better order than his loads. Nan of Salorge has a pot, and no kitchen.


def parcel(k, f, r):
    """A load as his papers have it: sewn into clean canvas with straight seams, corded and sealed and with its contents written on a board. And out of a corner of it slides a
    cask, and below, where nobody looks, there are two legs of a chair."""
    x, y, z = 0.62, 0.92, 0.46
    k.dark.shift = np.zeros(2)
    canvas, n = CANVAS / yard.CANVAS, 6
    for way, a, b in ((f.z, (-x, z), (x, z)), (-f.z, (-x, -z), (x, -z)), (f.x, (x, -z), (x, z)), (-f.x, (-x, -z), (-x, z))):
        # It is full, so it swells between the cords, and a hem goes round it.
        swell = lambda t, v: 0.055 * abs(sin(2 * pi * t)) ** 0.7 * sin(pi * min(1.0, max(0.0, v / y))) ** 0.5
        p = lambda t, v: f.at(a[0] + (b[0] - a[0]) * t, v, a[1] + (b[1] - a[1]) * t) + way * swell(t, v)
        levels = [0.0, 0.10, 0.46, 0.82, y]
        for i in range(n):
            t0, t1 = i / n, (i + 1) / n
            for j, (v0, v1) in enumerate(zip(levels, levels[1:])):
                q = [p(t0, v0), p(t1, v0), p(t1, v1), p(t0, v1)]
                flat = unit(np.cross(q[1] - q[0], q[3] - q[0]))
                flat = flat if flat @ way > 0 else -flat
                k.cloth.brush, k.cloth.shift = canvas * (0.84 if j in (0, 3) else 1.0) * r.uniform(0.96, 1.04), np.zeros(2)
                wide = 2 * x if abs(way @ f.z) > 0.5 else 2 * z
                k.cloth.face(q, flat, [(t * wide, v) for t, v in ((t0, v0), (t1, v0), (t1, v1), (t0, v1))], probes=[e + way * 0.30 for e in q])
    k.cloth.brush = canvas
    k.cloth.face([f.at(a, y, b) for a, b in ((-x, -z), (x, -z), (x, z), (-x, z))], UP, [(a, b) for a, b in ((-x, -z), (x, -z), (x, z), (-x, z))])
    # Below, the canvas is not sewn: one sees in.
    k.dark.brush = plain((0.030, 0.024, 0.018))
    k.dark.face([f.at(a, 0.05, b) for a, b in ((-x, -z), (x, -z), (x, z), (-x, z))], -UP, [(0, 0)] * 4)
    for a, b, way in (((-x, z), (x, z), f.z), ((x, -z), (x, z), f.x), ((-x, -z), (-x, z), -f.x), ((-x, -z), (x, -z), -f.z)):
        k.dark.brush = plain(CANVAS * 0.42)
        k.dark.face([f.at(a[0], 0.0, a[1]), f.at(b[0], 0.0, b[1]), f.at(b[0], 0.055, b[1]) - way * 0.02, f.at(a[0], 0.055, a[1]) - way * 0.02], -way, [(0, 0)] * 4)
    # The cords, each where it should be.
    cord = HEMP * 0.75
    for t in (-0.5, 0.0, 0.5):
        for way in (1, -1):
            if t:
                k.rope([f.at(x * t, 0.0, way * (z + 0.062)), f.at(x * t, y + 0.01, way * (z + 0.062))], 0.017, base=cord, n=4)
        k.rope([f.at(x * t, y + 0.012, -z - 0.05), f.at(x * t, y + 0.012, z + 0.05)], 0.017, base=cord, n=4)
    for way in (1, -1):
        k.rope([f.at(-x - 0.01, 0.30, way * (z + 0.066)), f.at(x + 0.01, 0.30, way * (z + 0.066))], 0.017, base=cord, n=4)
    k.rope([f.at(-(x + 0.060), 0.30, -z), f.at(-(x + 0.060), 0.30, z)], 0.017, base=cord, n=4)
    for way in (1, -1):
        # A label on each long side, as white as a sheet of paper, with four lines on it, and the seal under it.
        g = z + 0.078
        for (a, b, c, d), tone, e in (((-0.21, 0.21, 0.48, 0.82), CHALK * 0.92, 0.0),) + tuple(((-0.16, 0.16 - 0.05 * (i == 3), 0.755 - 0.066 * i, 0.775 - 0.066 * i), CHALK * 0.15, 0.004) for i in range(4)):
            k.dark.brush = np.minimum(plain(tone), far.BRIGHT)
            ring = [f.at(p, q, way * (g + e)) for p, q in ((a, c), (b, c), (b, d), (a, d))]
            k.dark.face(ring, f.z * way, [(0, 0)] * 4, probes=[q + f.z * way * 0.3 for q in ring])
        for e in (-0.035, 0.035):
            k.dark.brush = plain(WAX * 0.7)
            k.dark.face([f.at(e + p, q, way * (g + 0.003)) for p, q in ((-0.024, 0.08), (0.024, 0.11), (0.024, 0.30), (-0.024, 0.30))], f.z * way, [(0, 0)] * 4)
        k.dark.brush = plain(WAX)
        k.dark.face([f.at(0.10 * cos(2 * pi * i / 10) * (1 + 0.12 * (i % 2)), 0.30 + 0.10 * sin(2 * pi * i / 10) * (1 + 0.12 * (i % 2)), way * (g + 0.02)) for i in range(10)], f.z * way, [(0, 0)] * 10)
    # What it is: a cask lies in it, and slides out of the lower corner.
    g = f.on(x - 0.34, 0.40, 0.09, turn=-10, roll=-104)
    rim, head = [(0.300, -0.05), (0.318, 0.30), (0.300, 0.58), (0.262, 0.90), (0.236, 0.905), (0.232, 0.865)], 0.865
    for i in range(14):
        # One stave after the other, so that one knows it for a cask.
        k.tint(k.oak, OLD * r.uniform(0.85, 1.20), 0.05)
        way = [(cos(2 * pi * e / 14), sin(2 * pi * e / 14)) for e in (i + 0.03, i + 0.97)]
        for (r0, y0), (r1, y1) in zip(rim, rim[1:]):
            q = [g.at(c * rad, v, e * rad) for (c, e), rad, v in ((way[0], r0, y0), (way[1], r0, y0), (way[1], r1, y1), (way[0], r1, y1))]
            flat = unit(np.cross(q[1] - q[0], q[2] - q[0]))
            look = g.x * (way[0][0] + way[1][0]) + g.z * (way[0][1] + way[1][1]) if abs(y1 - y0) > 0.06 else g.y if r1 < r0 and y1 > 0.9 else -(g.x * way[0][0] + g.z * way[0][1])
            k.oak.face(q, flat if flat @ look > 0 else -flat, [(y0, 0), (y0, 0.12), (y1, 0.12), (y1, 0)], probes=[e + unit(look) * 0.12 for e in q])
    k.oak.brush = OLD * 1.25
    for a, b in ((-0.232, -0.08), (-0.075, 0.075), (0.08, 0.232)):
        half = lambda v: float(np.sqrt(max(0.0, 0.234 ** 2 - v * v)))
        q = [g.at(a, head, -half(a) if a > -0.23 else -0.03), g.at(b, head, -half(b) if b < 0.23 else -0.03), g.at(b, head, half(b) if b < 0.23 else 0.03), g.at(a, head, half(a) if a > -0.23 else 0.03)]
        k.oak.face(q, g.y, [(0, a), (0, b), (0.46, b), (0.46, a)], probes=[e + g.y * 0.35 for e in q])
    for v, rad in ((0.40, 0.322), (0.62, 0.302), (0.80, 0.280)):
        k.dark.brush = plain(IRON * 2.2)
        k.lathe(k.dark, g, [(rad, v), (rad - 0.004, v + 0.055)], n=14)
    # The canvas is torn round it, and hangs down in flaps.
    for i in range(6):
        a = 2 * pi * i / 6 + r.uniform(-0.2, 0.2)
        near = [g.at(0.335 * cos(e), 0.33, 0.335 * sin(e)) for e in (a - 0.50, a + 0.50)]
        tip = (near[0] + near[1]) / 2 + g.y * r.uniform(0.10, 0.16) + (g.x * cos(a) + g.z * sin(a)) * 0.07 - UP * r.uniform(0.10, 0.18)
        way = unit(g.y + (g.x * cos(a) + g.z * sin(a)) * 0.4)
        for e in (1, -1):
            k.dark.brush = plain(CANVAS * r.uniform(0.50, 0.72))
            k.dark.face([q + way * 0.004 * e for q in (*near, tip)], way * e, [(0, 0)] * 3)
    for a, c, lean in ((-0.36, 0.14, 0.10), (-0.10, -0.18, -0.06)):
        k.pole(f.at(a, 0.10, c), f.at(a + lean, -0.30, c + 0.04), 0.030, OLD * 1.15, n=6, thin=0.75)


def cauldron(k, f, r):
    """A great pot of copper, scoured until it shines, by its handle in the hoist. All that is missing is a kitchen to put it in."""
    k.dark.shift = np.zeros(2)
    n, shape = 18, [(0.0, 0.0), (0.20, 0.015), (0.36, 0.08), (0.47, 0.19), (0.535, 0.34), (0.54, 0.48), (0.50, 0.61), (0.465, 0.69), (0.47, 0.73), (0.55, 0.79)]
    way = [(cos(2 * pi * i / n), sin(2 * pi * i / n)) for i in range(n + 1)]

    def shine(i, y):
        # The plain material does not shine, so the light is painted: a soft bright strip on two sides, dark beside it, and the sky on the shoulder.
        a = 4 * pi * i / n
        strip = max(0.0, cos(a - 0.9)) ** 5
        return (0.62 + 0.30 * cos(a - 0.9) + 0.75 * strip) * (0.42 + 0.58 * min(1.0, y / 0.42)) * (1.16 if y > 0.70 else 1.0)

    slopes = [(b[1] - a[1], a[0] - b[0]) for a, b in zip(shape, shape[1:])]
    slopes = [np.array(q) / np.hypot(*q) for q in slopes]
    lean = [slopes[0], *((a + b) / np.hypot(*(a + b)) for a, b in zip(slopes, slopes[1:])), slopes[-1]]
    k.dark.brush = plain(COPPER)
    for j, ((r0, y0), (r1, y1)) in enumerate(zip(shape, shape[1:])):
        for i in range(n):
            q = [f.at(r0 * way[i][0], y0, r0 * way[i][1]), f.at(r0 * way[i + 1][0], y0, r0 * way[i + 1][1]), f.at(r1 * way[i + 1][0], y1, r1 * way[i + 1][1]), f.at(r1 * way[i][0], y1, r1 * way[i][1])]
            nn = [f.way(c * m[0], m[1], e * m[0]) for (c, e), m in ((way[i], lean[j]), (way[i + 1], lean[j]), (way[i + 1], lean[j + 1]), (way[i], lean[j + 1]))]
            k.dark.face(q, sum(nn), [(0, 0)] * 4, nn, tones=[shine(i, y0), shine(i + 1, y0), shine(i + 1, y1), shine(i, y1)])
    # Within it is as bright, but in the shade.
    k.dark.brush = plain(COPPER * 0.45)
    k.lathe(k.dark, f, [(0.55, 0.795), (0.45, 0.70), (0.50, 0.45), (0.0, 0.10)], n=12)
    # A rolled lip, and rivets of iron where the ears are.
    k.dark.brush = plain(COPPER * 0.80)
    k.lathe(k.dark, f, [(0.545, 0.775), (0.575, 0.79), (0.560, 0.815), (0.535, 0.80)], n=n)
    for a in (-1, 1):
        k.plain(k.dark, f.on(a * 0.52, 0.64, 0), (-0.045, 0.045), (0.0, 0.25), (-0.09, 0.09), plain(IRON * 2.0), skip="", spread=0)
    bow = [f.at(0.52 * cos(t), 0.84 + 0.36 * sin(t), 0) for t in np.linspace(0, pi, 9)]
    for a, b in zip(bow, bow[1:]):
        k.pole(a, b, 0.024, plain(IRON * 2.0), k.dark, 5, 1.0, ends=False, spread=0.02)


LOADS = dict(parcel=parcel, cauldron=cauldron)
# How large they are, and what they look like in the hoist from far away: the colour, and how much of their box they fill.
SIZES = dict(parcel=(1.40, 0.94, 1.0), cauldron=(1.10, 1.20, 1.10))
AFAR = dict(parcel=(plain(CANVAS * 0.72), 0.92), cauldron=(plain(COPPER * 0.85), 0.80))
HUNG |= dict(oven=oven, chamber=chamber, horn=horn)
