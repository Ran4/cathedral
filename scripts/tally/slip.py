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
EEL = [vec(0.250, 0.145, 0.055), vec(0.190, 0.105, 0.042), vec(0.135, 0.080, 0.038)]
HIDE = [vec(0.255, 0.150, 0.075), vec(0.190, 0.105, 0.055), vec(0.330, 0.235, 0.150)]
HEMP = vec(0.34, 0.27, 0.19)


def eels(k, a, b, long, r, gap=0.105):
    """A rod from one place to another, and the eels that hang from it by their heads."""
    k.pole(a, b, 0.017, OLD * 0.36, k.oak, 5, 1.0, ends=False)
    n = max(2, int(np.linalg.norm(b - a) / gap))
    for t in (np.arange(n) + 0.5) / n:
        if r.random() < 0.10:
            continue
        top = a + (b - a) * (t + r.uniform(-0.1, 0.1) / n)
        k.pole(top + UP * 0.03, top - UP * long * r.uniform(0.80, 1.0), r.uniform(0.019, 0.026), EEL[int(r.integers(3))] * r.uniform(0.8, 1.2), k.oak, 4, 0.45, ends=False)


def rack(k, f, r):
    """Three rods of eels on the wall. It is no deeper than a hand."""
    half, tone = 0.92, OLD * 0.34
    for x in (-half, half):
        k.plain(k.oak, f, (x - 0.045, x + 0.045), (0.0, 2.22), (0.0, 0.06), tone, skip="bd", spread=0.2)
    for y in (0.86, 1.50, 2.14):
        for x in (-half, half):
            k.plain(k.oak, f, (x - 0.03, x + 0.03), (y - 0.05, y + 0.03), (0.06, 0.125), tone, skip="b", spread=0.2)
        eels(k, f.at(-half - 0.06, y, 0.10), f.at(half + 0.06, y, 0.10), 0.52, r)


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
        eels(k, face.at(-a, y, d), face.at(a, y, d), 0.74, r, 0.115)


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
            rod = lambda t, a=a, b=b: s.at(a + (b - a) * t, high - 0.02, out - 0.46)
            k.pole(rod(0), rod(1), 0.022, OLD * 0.4, k.oak, 5, 1.0, ends=False)
            for t in (0.28, 0.73):
                hide(k, s, a + (b - a) * (t + r.uniform(-0.04, 0.04)), high - 0.04, out - 0.46, min(0.44, step * 1.6), high - low - r.uniform(0.35, 0.8), r)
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
    ring = [(-0.95, 0.0), (-0.55, -0.10), (0.0, -0.05), (0.55, -0.10), (0.95, 0.0), (0.86, -0.22), (0.72, -0.45), (0.80, -0.68), (1.0, -0.86), (0.72, -0.86), (0.35, -0.90), (0.0, -1.0), (-0.35, -0.90), (-0.72, -0.86), (-1.0, -0.86), (-0.80, -0.68), (-0.72, -0.45), (-0.86, -0.22)]
    tone, phase = HIDE[int(r.integers(3))] * r.uniform(0.85, 1.15), r.uniform(0, 6)
    place = lambda x, y: s.at(u + x * half, top + y * deep, d + 0.035 * sin(3 * x + phase) * -y)
    middle = place(0, -0.5)
    for a, b in zip(ring, ring[1:] + ring[:1]):
        for way in (1, -1):
            k.cloth.brush, k.cloth.shift = tone / CANVAS * (1.0 if way > 0 else 0.7), np.zeros(2)
            k.cloth.face([q + s.out * 0.004 * way for q in (middle, place(*a), place(*b))], s.out * way, [(0, 0.5 * deep), (a[0] * half, -a[1] * deep), (b[0] * half, -b[1] * deep)], tones=[1.05, 0.85, 0.85])


def poles(k, wood, h, r):
    """The boatmen's poles, on hooks along the first storey, with iron on their feet."""
    s = h.side
    p = h.parts[0]
    foot, out = p.feet[1], p.outs[1]
    pegs = [p.a + p.wide * t for t in (0.12, 0.5, 0.88)]
    for u in pegs:
        k.plain(k.oak, s.frame(u, foot, out), (-0.05, 0.05), (0.02, 0.62), (0.0, 0.07), p.oak * 0.8, skip="bd")
        for y in (0.08, 0.28, 0.48):
            k.beam(s.at(u, foot + y, out + 0.03), s.at(u, foot + y + 0.06, out + 0.30), 0.06, 0.07, p.oak * 0.8, chip=0)
    for row, y in enumerate((0.08, 0.28, 0.48)):
        for n, d in enumerate((0.115, 0.185, 0.255)):
            if r.random() < 0.14:
                continue
            a, b = p.a + 0.10 + r.uniform(0, 0.55), p.b - 0.10 - r.uniform(0, 0.75)
            a, b = (a, b) if r.random() < 0.6 else (b, a)
            high = foot + y + 0.085 + 0.02 * n
            q0, q1 = s.at(a, high, out + d), s.at(b, high, out + d)
            k.pole(q0, q1, 0.030, OLD * vec(1.05, 0.95, 0.78) * r.uniform(0.55, 0.85), k.oak, 6, 0.8)
            k.pole(q0, q0 + (q1 - q0) * 0.035, 0.036, (1.3, 1.1, 0.95), k.iron, 6, 0.95)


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
