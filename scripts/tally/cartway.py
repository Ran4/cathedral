"""River Cartway, which every load from the river comes up by, and the yard behind the bonded warehouse.

What they who live there have at their houses: the lodgers air their beds, the rope-walker hangs new rope out to
dry, and the meat seller has a side of beef in the beam. The warden of the watch has a lame knee, and a rope along
the wall to hold on to. Behind the warehouse two casks of the merchant stand by themselves under a
sail, two in ten, and the boots and the oar of the laundress's husband are where he left them two winters ago.
"""
from math import cos, pi, radians, sin

import numpy as np

import glaziers
import yard
from frame import OLD
from kit import UP, vec
from square import SACKING, bundle

HEMP = vec(0.62, 0.47, 0.30)
WOOL = [vec(0.165, 0.150, 0.125), vec(0.120, 0.085, 0.050), vec(0.095, 0.110, 0.120), vec(0.230, 0.205, 0.160)]
TICKING = vec(0.330, 0.290, 0.215)
IRON = (0.030, 0.029, 0.028)
SAIL = vec(0.265, 0.225, 0.165)


def dull(albedo):
    """A colour for the plain material."""
    return glaziers.colour(albedo)


# What stands and hangs in the open galleries (`lane.gallery`).


def beds(k, h, p, y, out, posts, r):
    """The lodgers' beds, out in the air over the rail, with a blanket here and there and a coat on a post. Its
    left cuff has a red patch."""
    s, (foot, _) = h.side, y
    face, turn = s.moved(out), 0
    for a, b in zip(posts, posts[1:]):
        u, wide = (a + b) / 2 + r.uniform(-0.10, 0.10), min(0.82, b - a - 0.42)
        if turn % 3 == 2:
            from lane import sheet

            line = lambda t, u=u, wide=wide: face.at(u - wide / 2 + wide * t, foot + 1.06, 0.13)
            sheet(k, line, (0, 1), r.uniform(0.70, 0.95), WOOL[int(r.integers(4))], r)
        else:
            mattress(k, face, u, wide, foot + 1.05, r.uniform(0.62, 0.82), r)
        turn += 1
    coat(k, s.frame(posts[2], foot + 2.02, out + 0.17), WOOL[2] * 0.62, r)


def coat(k, f, dye, r):
    """A coat on a stick that hangs from the front of a post: the body, and a sleeve on each side of it."""
    k.pole(f.at(0, 0.12, -0.05), f.at(0, 0.02, 0.0), 0.012, OLD * 0.4, k.oak, 4, 1.0)
    k.pole(f.at(-0.30, -0.02, 0), f.at(0.30, -0.02, 0), 0.016, OLD * 0.5, k.oak, 4, 1.0)
    red = vec(0.300, 0.045, 0.032)
    # Half its breadth at the shoulders, the waist and the hem, how low, and how far it stands out.
    body = [(0.22, 0.0, 0.02), (0.20, -0.42, 0.05), (0.29, -0.98, 0.07)]
    folds = np.linspace(-1, 1, 7)
    for face in (1, -1):
        for (w0, y0, d0), (w1, y1, d1) in zip(body, body[1:]):
            for a, b in zip(folds, folds[1:]):
                wave = lambda t, d: face * (d + 0.018 * sin(5.5 * t + 1.0) * (1 if d > 0.03 else 0))
                k.cloth.brush, k.cloth.shift = dye * (0.90 + 0.20 * (folds.tolist().index(a) % 2)) / yard.CANVAS, np.zeros(2)
                k.cloth.face([f.at(w0 * a, y0, wave(a, d0)), f.at(w0 * b, y0, wave(b, d0)), f.at(w1 * b, y1, wave(b, d1)), f.at(w1 * a, y1, wave(a, d1))], f.z * face, [(w0 * a, -y0), (w0 * b, -y0), (w1 * b, -y1), (w1 * a, -y1)])
    for way in (-1, 1):
        sleeve = [f.at(way * 0.20, -0.04, 0.03), f.at(way * 0.33, -0.30, 0.06), f.at(way * 0.36, -0.62, 0.05)]
        k.pole(sleeve[0], sleeve[1], 0.075, dye, k.cloth, 6, 0.90, ends=False)
        k.pole(sleeve[1], sleeve[2], 0.068, dye * 0.95, k.cloth, 6, 0.92, ends=False)
        if way == 1:
            # The cuff on his left, as he wears it.
            k.pole(f.at(0.352, -0.52, 0.053), f.at(0.361, -0.645, 0.049), 0.074, red, k.cloth, 6, 1.0, ends=False, spread=0.02)


def mattress(k, face, u, wide, y, deep, r):
    """A sack of straw, folded over the rail. It is thick, and striped."""
    thick, back = 0.075, 0.30
    side = [(-0.10, -back), (-0.10 - thick * 0.2, 0.0), (0.02, thick), (0.13 + thick, 0.02), (0.13 + thick * 1.25, -deep * 0.55), (0.13 + thick * 0.75, -deep), (0.12, -deep)]
    n = 6
    for i in range(n):
        x0, x1 = u - wide / 2 + wide * i / n, u - wide / 2 + wide * (i + 1) / n
        k.cloth.brush, k.cloth.shift = (TICKING if i % 2 else TICKING * vec(0.55, 0.60, 0.72)) * r.uniform(0.92, 1.05) / yard.CANVAS, np.zeros(2)
        run = 0.0
        for (d0, y0), (d1, y1) in zip(side, side[1:]):
            long = float(np.hypot(d1 - d0, y1 - y0))
            q = [(x0, d0, y0, run), (x1, d0, y0, run), (x1, d1, y1, run + long), (x0, d1, y1, run + long)]
            way = face.out * (y0 - y1) + UP * (d1 - d0)
            k.cloth.face([face.at(a, y + c, b) for a, b, c, _ in q], way, [(a, e) for a, _, _, e in q])
            run += long
    for e, way in ((u - wide / 2, -1), (u + wide / 2, 1)):
        k.cloth.brush = TICKING * 0.8 / yard.CANVAS
        front = side[3:6]
        inner = [(0.12, 0.02), (0.12, -deep * 0.55), (0.12, -deep)]
        for i in range(2):
            q = [front[i], front[i + 1], inner[i + 1], inner[i]]
            k.cloth.face([face.at(e, y + c, b) for b, c in q], face.along * way, [(b, -c) for b, c in q])


def goods(k, h, p, y, out, posts, r):
    """What a merchant has up there, out of the wet: bales in heaps that show over the rail, casks on their ends in
    two layers, and a cloth of the south to look at, over the rail."""
    s, (foot, head) = h.side, y
    turn = int(r.integers(2))
    for a, b in zip(posts, posts[1:]):
        u = (a + b) / 2
        if a < p.mid < b:
            # Before the door there is only the way out to it.
            continue
        if turn % 2:
            # The upper ones stand on a plank, so that one sees them from below.
            k.beam(s.at(a + 0.16, foot + 0.86, out - 0.32), s.at(b - 0.16, foot + 0.86, out - 0.32), 0.42, 0.06, OLD * 0.7, chip=0)
            for across, up in ((-0.27, 0.03), (0.27, 0.03), (-0.31, 0.90), (0.24, 0.90)):
                keg(k, s.frame(u + across, foot + up, out - 0.32), r)
        else:
            wide = min(1.0, b - a - 0.40)
            for n in range(4 if head - foot > 2.5 else 3):
                f = s.frame(u + r.uniform(-0.06, 0.06), foot + 0.03 + 0.42 * n, out - 0.36 + r.uniform(-0.03, 0.03))
                bundle(k, f, (wide * (1 - 0.04 * n), 0.42, 0.52), SACKING * r.uniform(1.25, 1.9), int(r.integers(900)), cords=(1, 1), n=2, soft=0.09)
        turn += 1
    if h.parts.index(p):
        return
    from lane import sheet

    a, b = posts[-2], posts[-1]
    cloth = lambda t: s.moved(out).at(a + 0.25 + (b - a - 0.5) * t, foot + 1.06, 0.13)
    sheet(k, cloth, (0, 1), 0.72, vec(0.120, 0.044, 0.034), r)


def keg(k, f, r):
    """A small cask on its end. One sees it from below, over a rail."""
    k.tint(k.oak, OLD * r.uniform(0.85, 1.15), 0.1)
    k.lathe(k.oak, f, [(0.205, 0.0), (0.25, 0.31), (0.21, 0.62), (0.0, 0.60)], n=9)
    for y, wide in ((0.13, 0.226), (0.48, 0.229)):
        k.dark.brush = dull((0.016, 0.015, 0.014))
        k.lathe(k.dark, f, [(wide + 0.012, y - 0.02), (wide + 0.012, y + 0.02)], n=9)


def hanks(k, h, r):
    """New rope in hanks along the whole front, to dry in the wind."""
    s = h.side
    for p in h.parts:
        foot, out = p.feet[1], p.outs[1]
        y, d = foot + 0.42, out + 0.17
        k.pole(s.at(p.a + 0.10, y, d), s.at(p.b - 0.10, y, d), 0.030, OLD * 0.5, k.oak, 6, 1.0)
        for t in (0.04, 0.5, 0.96):
            u = p.a + p.wide * t
            k.beam(s.at(u, y - 0.03, out), s.at(u, y - 0.03, d + 0.05), 0.06, 0.07, p.oak * 0.8, chip=0)
        u = p.a + 0.34
        while u < p.b - 0.30:
            hank(k, s.frame(u, y + 0.03, d), r.uniform(0.56, 0.74), HEMP * r.uniform(0.75, 1.12), r)
            u += r.uniform(0.27, 0.36) if r.random() < 0.88 else r.uniform(0.6, 0.9)


def hank(k, f, long, tone, r):
    """Rope that is wound up, hung by its middle and tied round its waist: many turns that lie close together."""
    wide = r.uniform(0.070, 0.085)
    thick = 0.040
    for side in (-1, 1):
        k.pole(f.at(side * 0.022, 0.02, 0.0), f.at(side * wide * 0.55, -long * 0.34, 0.01), thick * 0.95, tone * r.uniform(0.9, 1.1), k.sack, 5, 1.0, ends=False, spread=0.06)
        k.pole(f.at(side * wide * 0.50, -long * 0.34, 0.01), f.at(side * wide, -long * 0.80, 0.01), thick, tone * r.uniform(0.9, 1.1), k.sack, 5, 1.0, ends=False, spread=0.06)
        k.pole(f.at(side * wide, -long * 0.79, 0.01), f.at(side * 0.018, -long * 0.97, 0.01), thick, tone * 0.92, k.sack, 5, 0.95, ends=False, spread=0.06)
    k.pole(f.at(0, -long * 0.30, 0.03), f.at(0, -long * 0.90, 0.03), thick * 0.9, tone * 0.82, k.sack, 5, 1.0, ends=False, spread=0.06)
    # The turn round it.
    k.plain(k.sack, f, (-wide - 0.012, wide + 0.012), (-long * 0.42, -long * 0.31), (-0.045, 0.072), tone * 0.72, skip="")


def beef(k, f, size):
    """A side of beef, by its shank."""
    long, wide = size[1], size[0] / 2
    flesh, fat = vec(0.098, 0.030, 0.023), vec(0.270, 0.195, 0.120)
    ring = [(0.0, 0.0), (0.42, 0.03), (0.80, 0.16), (0.98, 0.34), (0.78, 0.52), (0.94, 0.70), (0.62, 0.84), (0.26, 0.93), (0.17, 1.0), (0.0, 1.0)]
    k.dark.shift = np.zeros(2)
    k.dark.brush = dull(flesh)
    k.lathe(k.dark, f, [(wide * a, long * b) for a, b in ring], n=9)
    # The fat along its back, and the ribs.
    k.dark.brush = dull(fat)
    for t in (-0.32, 0.0, 0.32):
        at = lambda a, b: f.at(wide * a * sin(t) * 1.03, long * b, wide * a * cos(t) * 1.03)
        for (a0, b0), (a1, b1) in zip(ring[2:7], ring[3:8]):
            k.pole(at(a0, b0), at(a1, b1), 0.030, dull(fat), k.dark, 4, 1.0, ends=False, spread=0.05)
    for i in range(5):
        b = 0.24 + 0.075 * i
        a = float(np.interp(b, [e for _, e in ring[1:]], [e for e, _ in ring[1:]]))
        turn = np.linspace(pi * 0.62, pi * 1.38, 5)
        path = [f.at(wide * a * sin(t) * 1.02, long * (b + 0.02 * cos(t * 2)), wide * a * cos(t) * 1.02) for t in turn]
        for q0, q1 in zip(path, path[1:]):
            k.pole(q0, q1, 0.013, dull(fat * 0.85), k.dark, 4, 1.0, ends=False, spread=0.05)


# What stands on the ground or lies on the wall (`glaziers.stand`). `f` is at the wall, and its z goes out.


def tuns(k, f, r):
    """Two casks with a sail over them, so that nobody has to ask."""
    for z in (-0.335, 0.335):
        k.barrel(f.on(r.uniform(-0.02, 0.02), 0, z), 0.30, 0.92, OLD * 0.42, n=12, solid=False)
    n, rows = 20, [(0.0, 0.985), (0.62, 0.975), (0.97, 0.94), (1.08, 0.70), (1.14, 0.44)]
    edge = lambda t, share: np.array((0.42 * np.sign(cos(t)) * abs(cos(t)) ** 0.50, 0.77 * np.sign(sin(t)) * abs(sin(t)) ** 0.50)) * share
    waves = r.uniform(0, 6, 2)

    def point(i, j):
        t, (share, y) = 2 * pi * i / n, rows[j]
        fold = 0.030 * sin(5 * t + waves[0]) * (j >= 3) * (j - 2)
        x, z = edge(t, share + fold)
        low = 0.10 * sin(3 * t + waves[1]) * (j == 4) + 0.02 * sin(7 * t) * (j == 1)
        return f.at(x, y + low, z)

    for i in range(n):
        for j in range(len(rows) - 1):
            q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            q = q if j else [q[0], q[2], q[3]]
            at = [point(*e) for e in q]
            t = 2 * pi * (i + 0.5) / n
            way = f.way(cos(t), 1.6 if j < 2 else 0.15, sin(t))
            # Both sides are cut along the same line, or the dark one would come out through the other.
            for part in ((0, 1, 2), (0, 2, 3)) if len(q) == 4 else ((0, 1, 2),):
                for face in (1, -1) if j == 3 else (1,):
                    k.cloth.brush, k.cloth.shift = SAIL / yard.CANVAS * (1.0 if face > 0 else 0.45), np.zeros(2)
                    k.cloth.face([at[e] + way * 0.004 * face for e in part], way * face, [(0.32 * q[e][0], 0.45 * q[e][1]) for e in part], tones=[0.86 + 0.16 * sin(5 * 2 * pi * q[e][0] / n + waves[0]) * (q[e][1] >= 2) for e in part])
    # A rope round both.
    ring = [f.at(*(lambda e: (e[0], 0.62, e[1]))(edge(2 * pi * i / n, 1.12))) for i in range(n + 1)]
    for a, b in zip(ring, ring[1:]):
        k.pole(a, b, 0.012, HEMP * 0.6, k.sack, 4, 1.0, ends=False)


def boots(k, f, r):
    """A pair of high boots on a shelf by the door, with their toes to one side. Nobody has worn them for long."""
    k.plain(k.oak, f, (-0.30, 0.30), (0.30, 0.33), (0.0, 0.145), OLD * 0.42, skip="b", grain=0)
    for x in (-0.22, 0.20):
        k.plain(k.oak, f, (x - 0.02, x + 0.02), (0.18, 0.30), (0.0, 0.10), OLD * 0.36, skip="b")
    for x, z in ((-0.10, 0.045), (0.12, 0.10)):
        g = f.on(x, 0.33, z)
        k.dark.shift = np.zeros(2)
        tone = dull(vec(0.036, 0.026, 0.019) * r.uniform(0.85, 1.15))
        k.dark.brush = tone
        k.lathe(k.dark, g, [(0.040, 0.0), (0.043, 0.10), (0.040, 0.24), (0.050, 0.40), (0.040, 0.40), (0.0, 0.32)], n=7)
        k.plain(k.dark, g, (-0.17, 0.02), (0.0, 0.075), (-0.036, 0.036), tone, skip="d", spread=0.05)


def oar(k, f, r):
    """An oar that stands on its handle by the door, in a loop of rope on a nail."""
    lean = lambda y: 0.035 * (y / 2.9)
    k.pole(f.at(lean(0.02), 0.02, 0.085), f.at(lean(2.15), 2.15, 0.070), 0.027, OLD * 0.72, k.oak, 6, 1.0)
    k.plain(k.oak, f.on(lean(2.1), 2.1, 0.066, roll=-0.7), (-0.080, 0.080), (0.0, 0.82), (-0.014, 0.014), OLD * 0.70, skip="", grain=1)
    for a, b in (((-0.05, 0.02), (-0.045, 0.125)), ((-0.045, 0.125), (0.085, 0.125)), ((0.085, 0.125), (0.09, 0.02))):
        k.pole(f.at(a[0], 1.52, a[1]), f.at(b[0], 1.52, b[1]), 0.011, HEMP * 0.6, k.sack, 4, 1.0, ends=False)


def millstone(k, f, r):
    """A stone that has ground its last corn, against the miller's wall."""
    g = f.on(0, 0.50, 0.062, pitch=-4.5).on(pitch=90)
    wide, tone = 0.49, vec(0.62, 0.55, 0.46)
    k.tint(k.cut, tone, 0.04)
    k.lathe(k.cut, g, [(wide, -0.052), (wide, 0.048), (wide * 0.97, 0.056), (0.085, 0.056)], n=22)
    k.dark.brush = dull((0.012, 0.011, 0.010))
    k.lathe(k.dark, g, [(0.085, 0.056), (0.0, 0.010)], n=10)
    # The furrows go out from its eye.
    for i in range(10):
        t = 2 * pi * i / 10
        a, b = (cos(t) * 0.10, sin(t) * 0.10), (cos(t + 0.34) * wide * 0.93, sin(t + 0.34) * wide * 0.93)
        q0, q1 = g.at(a[0], 0.0575, a[1]), g.at(b[0], 0.0575, b[1])
        side = np.cross(q1 - q0, g.y)
        side = side / np.linalg.norm(side) * 0.011
        k.cut.brush, k.cut.shift = tone * 0.42, np.zeros(2)
        k.cut.quad(q0 - side, q1 - side, q1 + side, q0 + side, normal=g.y)


def halberds(k, f, r):
    """The arms of the watch, upright in a rack on the wall."""
    tone = OLD * 0.34
    for y in (0.42, 1.52):
        k.plain(k.oak, f, (-0.66, 0.66), (y, y + 0.10), (0.0, 0.075), tone, skip="b", grain=0)
    steel = dull((0.085, 0.085, 0.083))
    for i, x in enumerate((-0.48, -0.16, 0.16, 0.48)):
        if i == 2:
            # One of them is out.
            continue
        top = 2.18 + r.uniform(-0.03, 0.03)
        k.pole(f.at(x, 0.06, 0.105), f.at(x, top, 0.105), 0.017, OLD * 0.62, k.oak, 5, 1.0)
        k.pole(f.at(x, top, 0.105), f.at(x, top + 0.30, 0.105), 0.020, steel, k.dark, 4, 0.1)
        blade = [(0.02, -0.10), (0.17, -0.15), (0.20, 0.02), (0.15, 0.13), (0.02, 0.06)]
        k.dark.brush, k.dark.shift = steel, np.zeros(2)
        for z, way in ((0.111, 1), (0.099, -1)):
            k.dark.face([f.at(x + a, top - 0.02 + b, z) for a, b in blade], f.z * way, blade)
        hook = [(-0.02, 0.02), (-0.15, -0.05), (-0.02, -0.05)]
        k.dark.face([f.at(x + a, top + b, 0.111) for a, b in hook], f.z, hook)


def hand_rope(k, f, r):
    """A thick rope through iron rings along the wall, at the height of a hand, from the door to the corner."""
    iron = dull(IRON)
    xs = np.linspace(-1.75, 1.75, 5)
    for a, b in zip(xs, xs[1:]):
        path = [f.at(a + (b - a) * t, 1.00 - 0.10 * 4 * t * (1 - t), 0.095) for t in np.linspace(0, 1, 5)]
        for q0, q1 in zip(path, path[1:]):
            k.pole(q0, q1, 0.024, HEMP * 0.62, k.sack, 5, 1.0, ends=False, spread=0.05)
    for x in xs:
        k.pole(f.at(x, 1.03, 0.0), f.at(x, 1.03, 0.11), 0.014, iron, k.dark, 4, 1.0)
        for t in range(6):
            a, b = 2 * pi * t / 6, 2 * pi * (t + 1) / 6
            k.pole(f.at(x, 1.0 + 0.045 * cos(a), 0.095 + 0.045 * sin(a)), f.at(x, 1.0 + 0.045 * cos(b), 0.095 + 0.045 * sin(b)), 0.009, iron, k.dark, 4, 1.0, ends=False)


def roll(k, f, r):
    """The roll of the watch: a board with a peg for each man, and a tally of wood on it when he is on his round."""
    k.plain(k.oak, f, (-0.42, 0.42), (1.18, 1.98), (0.0, 0.035), OLD * 0.40, skip="b")
    k.plain(k.oak, f, (-0.50, 0.50), (1.98, 2.05), (0.0, 0.13), OLD * 0.36, skip="b", grain=0)
    for j in range(3):
        for i in range(5):
            x, y = -0.32 + 0.16 * i, 1.84 - 0.24 * j
            k.pole(f.at(x, y, 0.035), f.at(x, y + 0.01, 0.085), 0.009, OLD * 0.6, k.oak, 4, 1.0)
            if r.random() < 0.6:
                k.plain(k.oak, f.on(x, y - 0.02, 0.055, roll=r.uniform(-7, 7)), (-0.032, 0.032), (-0.13, 0.015), (-0.008, 0.008), OLD * r.uniform(0.75, 1.0), skip="")


def last_apple(k, f, r):
    """A stool with a basket, and one apple in it."""
    tone = OLD * 0.44
    k.plain(k.oak, f, (-0.24, 0.24), (0.42, 0.46), (-0.16, 0.16), tone, skip="", grain=0)
    for x, z in ((-0.19, -0.11), (0.19, -0.11), (-0.19, 0.11), (0.19, 0.11)):
        k.pole(f.at(x * 1.15, 0, z * 1.15), f.at(x, 0.42, z), 0.020, tone, k.oak, 5, 1.0, ends=False)
    basket(k, f.on(0, 0.46, 0), 0.185, 0.13)
    k.dark.brush = dull((0.150, 0.045, 0.026))
    k.lathe(k.dark, f.on(0.05, 0.485, 0.03), [(0.0, 0.0), (0.034, 0.010), (0.042, 0.038), (0.026, 0.064), (0.0, 0.058)], n=8)


def basket(k, g, wide, high, base=0.72, tone=None):
    """A basket of withies, that one can look into. They go round it, over and under."""
    tone = vec(0.40, 0.29, 0.17) if tone is None else tone
    rows = max(3, round(high / 0.075))
    at = lambda i: wide * (base + (1 - base) * i / rows)
    for i in range(rows):
        k.tint(k.sack, tone * (1.0 if i % 2 else 0.95), 0.05)
        y0, y1 = high * i / rows, high * (i + 1) / rows
        k.lathe(k.sack, g, [(at(i) - 0.001, y0), (at(i + 0.5) + 0.005, (y0 + y1) / 2), (at(i + 1) - 0.001, y1)], n=9)
    k.tint(k.sack, tone * 1.15, 0.05)
    k.lathe(k.sack, g, [(wide - 0.004, high - 0.012), (wide + 0.016, high), (wide - 0.012, high + 0.012)], n=9)
    k.tint(k.sack, tone * 0.45, 0.05)
    k.lathe(k.sack, g, [(wide * 0.95, high), (wide * base * 0.95, high * 0.12), (0.0, high * 0.10)], n=9)


def creels(k, f, r):
    """The baskets that a fishwife carried on her back for sixty years: three of them, one in the other."""
    for x, z, turn, tilt in ((0.0, 0.0, 10, 0), (0.40, 0.03, 60, 0)):
        g = f.on(x, 0, z, turn=turn, roll=tilt)
        basket(k, g, 0.20, 0.50, 0.80, vec(0.36, 0.27, 0.17) * r.uniform(0.85, 1.1))
        for way in (-1, 1):
            path = [g.at(way * 0.07, 0.46, 0.205), g.at(way * 0.09, 0.30, 0.250), g.at(way * 0.06, 0.12, 0.185)]
            for a, b in zip(path, path[1:]):
                k.pole(a, b, 0.011, HEMP * 0.5, k.sack, 4, 1.0, ends=False)
    basket(k, f.on(0.02, 0.20, 0.0, turn=40), 0.18, 0.50, 0.80, vec(0.33, 0.24, 0.15))


def block(k, f, r):
    """Where the meat is cut up: a piece of a trunk with a cleaver in it, and the basket with the broken handle."""
    k.tint(k.oak, OLD * 0.50, 0.08)
    k.lathe(k.oak, f, [(0.29, 0.0), (0.27, 0.10), (0.265, 0.66), (0.25, 0.70)], n=11)
    ring = [(0.25 * cos(2 * pi * i / 11), 0.25 * sin(2 * pi * i / 11)) for i in range(11)]
    k.tint(k.oak, OLD * vec(0.78, 0.55, 0.42), 0.05)
    k.oak.face([f.at(a, 0.70, b) for a, b in ring], UP, ring)
    g = f.on(0.05, 0.69, 0.02, turn=35, roll=-14)
    k.plain(k.dark, g, (-0.10, 0.12), (0.0, 0.13), (-0.005, 0.005), dull((0.080, 0.079, 0.076)), skip="")
    k.pole(g.at(0.12, 0.10, 0), g.at(0.28, 0.12, 0), 0.014, OLD * 0.5, k.oak, 5, 1.0)
    h = f.on(0.56, 0, 0.04, turn=20)
    basket(k, h, 0.21, 0.24)
    # What is left of the handle.
    path = [h.at(0.20 * cos(t), 0.23 + 0.20 * sin(t), 0) for t in np.linspace(0, pi * 0.40, 4)]
    for a, b in zip(path, path[1:]):
        k.pole(a, b, 0.012, OLD * 0.55, k.oak, 4, 1.0, ends=False)


def rope_wheel(k, f, r):
    """The wheel that twists the yarn. One turns it, and another walks backwards up the road with the hemp."""
    tone = OLD * 0.46
    for z in (-0.15, 0.15):
        k.beam(f.at(-0.42, 0.0, z), f.at(0.0, 0.98, z), 0.07, 0.07, tone, up=f.z, chip=0, ends=False)
        k.beam(f.at(0.42, 0.0, z), f.at(0.0, 0.98, z), 0.07, 0.07, tone, up=f.z, chip=0, ends=False)
    k.beam(f.at(-0.36, 0.10, -0.2), f.at(-0.36, 0.10, 0.2), 0.06, 0.06, tone, chip=0)
    k.beam(f.at(0.36, 0.10, -0.2), f.at(0.36, 0.10, 0.2), 0.06, 0.06, tone, chip=0)
    glaziers.wheel(k, f.on(0, 0.92, 0), 0.44, OLD * 0.60, n=14, spokes=6)
    k.pole(f.at(0, 0.92, 0.09), f.at(0, 0.92, 0.27), 0.022, dull(IRON), k.dark, 5, 1.0)
    k.pole(f.at(0, 0.92, 0.26), f.at(0.14, 0.76, 0.26), 0.016, dull(IRON), k.dark, 4, 1.0)
    k.pole(f.at(0.14, 0.76, 0.25), f.at(0.14, 0.76, 0.37), 0.019, OLD * 0.7, k.oak, 5, 1.0)
    # The post with the hooks that it drives.
    k.beam(f.at(-0.62, 0.0, 0), f.at(-0.62, 1.42, 0), 0.10, 0.10, tone, chip=0)
    k.plain(k.oak, f, (-0.66, -0.58), (1.16, 1.40), (-0.22, 0.22), tone, skip="")
    for z in (-0.14, 0.0, 0.14):
        k.pole(f.at(-0.66, 1.28, z), f.at(-0.76, 1.28, z), 0.010, dull(IRON), k.dark, 4, 1.0)


# These lie as flat on the wall as its timbers.
FLAT = {"boots", "oar", "millstone", "halberds", "hand rope", "roll"}
THINGS = {
    "tuns": tuns, "boots": boots, "oar": oar, "millstone": millstone, "halberds": halberds, "hand rope": hand_rope, "roll": roll,
    "last apple": last_apple, "creels": creels, "block": block, "rope wheel": rope_wheel,
}
