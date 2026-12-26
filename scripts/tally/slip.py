"""Maren's Slip, the way up from the Reed Postern. Its houses show who lives in them: the smoke loft and the eels of
Averil Skell, the drying loft of Gile Tarn the tanner, and the cart that Warin Underbridge means to have of his own.
A house at the turn sells the long poles that the boatmen push their boats with.
"""
from math import cos, pi, radians, sin

import numpy as np

import glaziers
from frame import OLD
from kit import UP, Side, vec
from yard import CANVAS

SOOT = vec(0.50, 0.46, 0.42)
# Smoke makes an eel brown, and nearly black when it has hung long. Along the back the fat shines through the skin.
EEL = [vec(0.078, 0.050, 0.030), vec(0.058, 0.038, 0.024), vec(0.041, 0.028, 0.019)]
SHEEN = vec(2.1, 2.25, 2.5)
HIDE = [vec(0.400, 0.255, 0.140), vec(0.310, 0.180, 0.095), vec(0.470, 0.360, 0.240)]
# The outline of a hide by its hind legs, half as broad as 1 and as long as 1.
OUTLINE = [(-0.95, 0.0), (-0.55, -0.10), (0.0, -0.05), (0.55, -0.10), (0.95, 0.0), (0.86, -0.22), (0.72, -0.45), (0.80, -0.68), (1.0, -0.86), (0.72, -0.86), (0.35, -0.90), (0.0, -1.0), (-0.35, -0.90), (-0.72, -0.86), (-1.0, -0.86), (-0.80, -0.68), (-0.72, -0.45), (-0.86, -0.22)]
HEMP = vec(0.34, 0.27, 0.19)


def eels(k, a, b, long, r, way, gap=0.112):
    """A rod from one place to another, and the eels that hang from it by their heads. One sees them from `way`."""
    side = np.cross(UP, way)
    k.pole(a, b, 0.017, OLD * 0.36, k.oak, 5, 1.0, ends=False)
    n = max(2, int(np.linalg.norm(b - a) / gap))
    for t in (np.arange(n) + 0.5) / n:
        if r.random() < 0.10:
            continue
        top = a + (b - a) * (t + r.uniform(-0.1, 0.1) / n)
        # It is thickest behind the head, and it bends as it dries. Every fourth hangs askew.
        deep, thick, tone = long * r.uniform(0.74, 1.0), r.uniform(0.023, 0.031), EEL[int(r.integers(3))] * r.uniform(0.85, 1.15)
        lean, bend = r.uniform(-0.035, 0.035) + (r.random() < 0.25) * r.choice((-1, 1)) * r.uniform(0.05, 0.09), r.uniform(-0.030, 0.030)
        spine = [(0.03, 0.0, 0.55), (-0.10, 0.0, 1.0), (-deep * 0.58, lean * 0.45 + bend, 0.92), (-deep, lean, 0.16)]
        for (y0, x0, s0), (y1, x1, s1) in zip(spine, spine[1:]):
            p0, p1 = top + UP * y0 + side * x0, top + UP * y1 + side * x1
            for turn0, turn1, shine in ((-105, -22, False), (-22, 24, True), (24, 105, False)):
                q = [p + thick * s * (side * sin(radians(t)) + way * cos(radians(t))) for p, s, t in ((p0, s0, turn0), (p0, s0, turn1), (p1, s1, turn1), (p1, s1, turn0))]
                k.dark.brush, k.dark.shift = glaziers.colour(tone * SHEEN if shine and s0 > 0.6 else tone), np.zeros(2)
                k.dark.quad(*q, normal=side * sin(radians((turn0 + turn1) / 2)) + way * cos(radians((turn0 + turn1) / 2)))


def rack(k, f, r):
    """Three rods of eels on the wall. It is no deeper than a hand."""
    half, tone = 0.92, OLD * 0.34
    for x in (-half, half):
        k.plain(k.oak, f, (x - 0.045, x + 0.045), (0.0, 2.22), (0.0, 0.06), tone, skip="bd", spread=0.2)
    for y in (0.86, 1.50, 2.14):
        for x in (-half, half):
            k.plain(k.oak, f, (x - 0.03, x + 0.03), (y - 0.05, y + 0.03), (0.06, 0.125), tone, skip="b", spread=0.2)
        eels(k, f.at(-half - 0.06, y, 0.10), f.at(half + 0.06, y, 0.10), 0.52, r, f.z)


def smoke_gable(k, wood, h, p, face, half, top, r):
    """The gable of a loft where eels hang in the smoke: sooty boards with an open hatch, and slats above it that
    let the smoke out."""
    s, eave, base = h.side, h.eave, p.oak * SOOT
    line = lambda u: eave + top * max(0.0, 1 - abs(u) / half)
    across = lambda y: half * (1 - (y - eave) / top)
    a, foot, head = min(1.05, half * 0.36), eave + 0.16, eave + 1.30
    k.dark.brush, k.dark.shift = vec(0.05, 0.045, 0.04), np.zeros(2)
    k.dark.face([face.at(-half, eave, -0.42), face.at(half, eave, -0.42), face.at(0, eave + top, -0.42)], s.out, [(0, 0)] * 3)
    # Boards on both sides of the hatch, and under it.
    for lo, hi in ((-half, -a), (-a, a), (a, half)):
        n = max(1, round((hi - lo) / 0.27))
        cuts = np.linspace(lo, hi, n + 1)
        cuts[1:-1] += r.uniform(-0.035, 0.035, n - 1)
        for x, to in zip(cuts, cuts[1:]):
            tops = (foot, foot) if lo == -a else (min(head, line(x)), min(head, line(to)))
            if max(tops) - eave < 0.03:
                continue
            k.tint(k.oak, base, 0.22)
            d = r.uniform(-0.03, 0.0)
            q = [(x + 0.005, eave), (to - 0.005, eave), (to - 0.005, max(eave, tops[1])), (x + 0.005, max(eave, tops[0]))]
            k.oak.face([face.at(*e, d) for e in q], s.out, [(e[0], -e[1]) for e in q], probes=[face.at(e[0] * 0.9, eave + (e[1] - eave) * 0.6 + 0.12, d) for e in q])
    y = head + 0.10
    while across(y + 0.16) > 0.16:
        w, w2 = across(y) - 0.10, across(y + 0.17) - 0.10
        k.tint(k.oak, base * 1.05, 0.18)
        low, high = (face.at(-w, y, 0.02), face.at(w, y, 0.02)), (face.at(-w2, y + 0.17, -0.14), face.at(w2, y + 0.17, -0.14))
        for way in (s.out + UP, -s.out - UP):
            k.oak.quad(low[0], low[1], high[1], high[0], normal=way, long=0)
        k.oak.quad(face.at(-w, y - 0.03, 0.02), face.at(w, y - 0.03, 0.02), low[1], low[0], normal=s.out, long=0)
        y += 0.24
    for v in (-a - 0.06, a + 0.06):
        wood.stud(face, v, (foot - 0.1, head + 0.02), 0.14, 0.12, base * 1.2, 0.02)
    wood.rail(face, (-across(head) + 0.05, across(head) - 0.05), head + 0.02, 0.15, 0.13, base * 1.3, 0.025)
    wood.rail(face, (-a - 0.18, a + 0.18), foot - 0.05, 0.13, 0.16, base * 1.3, 0.03)
    wood.stud(face, 0.0, (head, eave + top - 0.12), 0.14, 0.12, base * 1.2, 0.0)
    for d, y in ((-0.05, head - 0.10), (-0.24, head - 0.18)):
        eels(k, face.at(-a, y, d), face.at(a, y, d), 0.74, r, s.out, 0.115)


def louvres(k, wood, h, p, y, out, r):
    """An upper storey where hides dry: tall boards on pins from post to post, each row open as the wind asks for,
    and what hangs behind them."""
    s, (foot, head) = h.side, y
    face, base = s.moved(out), p.oak * 0.92
    wood.dark(s.moved(0.14), (p.a, p.b), (foot, head), 0.0)
    for level, way in ((foot + 0.03, UP), (head - 0.02, -UP)):
        k.tint(k.oak, base * 0.6, 0.1)
        cuts = np.linspace(p.a, p.b, 4)
        for a, b in zip(cuts, cuts[1:]):
            k.oak.quad(s.at(a, level, 0.0), s.at(b, level, 0.0), s.at(b, level, out), s.at(a, level, out), normal=way)
    for e, way in ((p.a, -1), (p.b, 1)):
        wood.boards(Side(s.at(e, 0, 0), s.out, s.along * way), (0.0, out), (foot - 0.1, head), [], base * 0.9)
        # And from within, or one would see past the boards into the house.
        wood.dark(Side(s.at(e, 0, 0), s.out, -s.along * way), (0.0, out), (foot, head), 0.004)
    wood.rail(face, (p.a, p.b), foot + 0.11, 0.24, 0.20, base, 0.03)
    wood.rail(face, (p.a, p.b), head - 0.10, 0.22, 0.20, base, 0.03)
    bays = max(2, round(p.wide / 2.0))
    posts = np.linspace(p.a + 0.10, p.b - 0.10, bays + 1)
    turns = [(8, 62, 30, 78, 14)[(n + int(r.integers(2))) % 5] for n in range(bays)]
    turns[int(r.integers(bays))] = 74
    for u in posts:
        wood.stud(face, u, (foot + 0.2, head - 0.16), 0.19, 0.18, base, 0.02)
    low, high = foot + 0.26, head - 0.24
    for (a, b), turn in zip(zip(posts, posts[1:]), turns):
        n = max(3, round((b - a - 0.2) / 0.29))
        step = (b - a - 0.2) / n
        # Behind the open rows hang the hides, on a rod.
        if turn > 25:
            rod = lambda t, a=a, b=b: s.at(a + (b - a) * t, high - 0.02, out - 0.34)
            k.pole(rod(0), rod(1), 0.022, OLD * 0.4, k.oak, 5, 1.0, ends=False)
            for t in (0.28, 0.73):
                hide(k, s, a + (b - a) * (t + r.uniform(-0.04, 0.04)), high - 0.04, out - 0.34, min(0.46, step * 1.7), high - low - r.uniform(0.35, 0.8), r)
        for i in range(n):
            u, angle = a + 0.1 + step * (i + 0.5), radians(turn + r.uniform(-5, 5))
            way = s.along * cos(angle) + s.out * sin(angle)
            side = np.cross(way, UP)
            side = side if side @ s.out > 0 else -side
            w, mid = step * 0.5 - 0.004, s.at(u, 0, out - 0.03)
            k.tint(k.oak, base * 0.95, 0.24)
            ends = [(-w, low), (w, low), (w, high), (-w, high)]
            for normal, d in ((side, 0.012), (-side, -0.012)):
                k.oak.face([mid + way * e + UP * v + side * d for e, v in ends], normal, [(e, -v) for e, v in ends])
        # The bar that turns all the boards of a row at once.
        wood.rail(face, (a + 0.12, b - 0.12), (low + high) / 2 - 0.35, 0.05, 0.05, base * 1.2, 0.02 + 0.14 * sin(radians(turn)))


def hide(k, s, u, top, d, half, deep, r):
    """A hide by its hind legs, as broad as twice `half`."""
    ring = OUTLINE
    tone, phase = HIDE[int(r.integers(3))] * r.uniform(0.85, 1.15), r.uniform(0, 6)
    place = lambda x, y: s.at(u + x * half, top + y * deep, d + 0.035 * sin(3 * x + phase) * -y)
    middle = place(0, -0.5)
    for a, b in zip(ring, ring[1:] + ring[:1]):
        for way in (1, -1):
            k.cloth.brush, k.cloth.shift = tone / CANVAS * (1.0 if way > 0 else 0.7), np.zeros(2)
            k.cloth.face([q + s.out * 0.004 * way for q in (middle, place(*a), place(*b))], s.out * way, [(0, 0.5 * deep), (a[0] * half, -a[1] * deep), (b[0] * half, -b[1] * deep)], tones=[1.05, 0.85, 0.85])


def stretched(k, f, r):
    """A hide laced into a frame of poles on the wall, to dry flat. It is no deeper than a hand."""
    half, low, tall, tone = 0.92, 0.42, 2.0, OLD * 0.46
    for x in (-half, half):
        k.pole(f.at(x, low - 0.12, 0.075), f.at(x * r.uniform(0.97, 1.0), low + tall + 0.14, 0.075), 0.036, tone, k.oak, 5, 0.9)
    for y in (low, low + tall):
        k.pole(f.at(-half - 0.14, y, 0.105), f.at(half + 0.12, y + r.uniform(-0.02, 0.02), 0.105), 0.034, tone, k.oak, 5, 0.9)
    colour = HIDE[int(r.integers(3))] * r.uniform(0.95, 1.15)
    wide, deep = half * 0.76, tall * 0.80
    place = lambda x, y: (x * wide, low + tall * 0.90 + y * deep)
    k.cloth.brush, k.cloth.shift = colour / CANVAS, r.uniform(0, 1, 2)
    # Dark along the back, and pale where it was cut. The wall behind takes no light from it.
    tone_at = lambda x, y, share: 0.74 + 0.20 * min(1.0, abs(x) * 1.6) + 0.14 * share
    within = lambda x, y, share: (x * share, -0.5 + (y + 0.5) * share)
    for a, b in zip(OUTLINE, OUTLINE[1:] + OUTLINE[:1]):
        for inner, outer in ((0.0, 0.45), (0.45, 0.8), (0.8, 1.0)):
            ring = [(within(*q, share), share) for q, share in ((a, inner), (a, outer), (b, outer), (b, inner))]
            ring = ring if inner else ring[:3]
            at = [place(*q) for q, _ in ring]
            k.cloth.face([f.at(*q, 0.080) for q in at], f.z, [(q[0], -q[1]) for q in at], tones=[tone_at(*q, share) for q, share in ring], probes=[f.at(q[0] * 0.8, q[1], 0.35) for q in at])
    for x, y in OUTLINE[::2]:
        u, v = place(x, y)
        # To the nearest pole.
        side, up = np.sign(x) * half, low + tall if y > -0.5 else low
        end = (side, v) if abs(side - u) < abs(up - v) and x else (u, up)
        k.pole(f.at(u, v, 0.085), f.at(*end, 0.095), 0.008, HEMP, k.batches["rope"], 4, 1.0, ends=False)


def poles(k, h, r):
    """The long poles that the boatmen push their boats with, in loops of rope under the first storey. Each has a shoe
    of iron."""
    s, p = h.side, h.parts[0]
    foot, low = p.feet[1], h.under["reach"] + 2.73
    for u in (p.a + p.wide * t for t in (0.13, 0.5, 0.87)):
        k.beam(s.at(u, foot + 0.02, 0.10), s.at(u, foot + 0.02, 0.92), 0.10, 0.09, p.oak * 0.9, chip=0)
        k.rope([s.at(u, foot, 0.24), s.at(u, low - 0.02, 0.29), s.at(u, low - 0.055, 0.50), s.at(u, low - 0.02, 0.73), s.at(u, foot, 0.78)], 0.018, base=HEMP, n=4)
    for y, row in ((0.0, (0.33, 0.42, 0.51, 0.60, 0.69)), (0.078, (0.375, 0.465, 0.555, 0.645)), (0.156, (0.42, 0.51, 0.60))):
        for d in row:
            a, b = p.a + 0.08 + r.uniform(0, 0.9), p.b - 0.08 - r.uniform(0, 1.1)
            a, b = (a, b) if r.random() < 0.6 else (b, a)
            q0, q1 = s.at(a, low + y, d), s.at(b, low + y + r.uniform(-0.01, 0.02), d)
            k.pole(q0, q1, 0.039, OLD * vec(1.05, 0.96, 0.80) * r.uniform(0.62, 0.95), k.oak, 6, 0.80)
            k.pole(q0 - (q1 - q0) * 0.004, q0 + (q1 - q0) * 0.035, 0.045, (1.3, 1.1, 0.95), k.iron, 6, 0.95)


def cart_bed(k, f, r):
    """The bed of a cart that has no wheels yet, on its end against the wall."""
    g = f.on(0, 0.0, 0.10, pitch=0.0)
    tone, half, tall = OLD * 0.62, 0.52, 1.95
    lean = lambda y: 0.30 * (1 - y / tall)
    for i in range(5):
        x0, x1 = -half + 2 * half * i / 5 + 0.006, -half + 2 * half * (i + 1) / 5 - 0.006
        k.tint(k.oak, tone, 0.2)
        k.oak.quad(g.at(x0, 0.02, lean(0) - 0.02), g.at(x1, 0.02, lean(0) - 0.02), g.at(x1, tall, lean(tall) - 0.02), g.at(x0, tall, lean(tall) - 0.02), normal=g.z)
    for x in (-half, half):
        k.beam(g.at(x, 0.0, lean(0)), g.at(x, tall + 0.55, lean(tall + 0.55)), 0.08, 0.09, tone * 0.85, up=g.z, chip=0.008)
        for y in (0.25, 0.85, 1.45):
            k.beam(g.at(x, y, lean(y)), g.at(x * 1.05, y + 0.06, lean(y) + 0.34), 0.05, 0.05, tone * 0.9, chip=0)
        k.beam(g.at(x * 1.05, 0.12, lean(0.12) + 0.33), g.at(x * 1.05, 1.70, lean(1.7) + 0.33), 0.05, 0.06, tone, up=g.z, chip=0)
    for y in (0.10, 0.95, 1.80):
        k.beam(g.at(-half, y, lean(y) + 0.02), g.at(half, y, lean(y) + 0.02), 0.09, 0.05, tone * 0.8, up=g.z, chip=0)


def cartwheel(k, f, r, wide=0.52):
    """A wheel that leans against the wall."""
    glaziers.wheel(k, f.on(0, wide + 0.02, 0.0, pitch=-9.0), wide, OLD * 0.52, n=16, spokes=10)
