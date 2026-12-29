"""The last stretch towards the Bellstand: the house where edicts are copied before they are cried, with the
written leaves hung up to dry under its eaves and the wall where they are posted, and the dovecote of the
woman who sells fowl.
"""
from math import cos, pi, sin

import numpy as np

import yard
from kit import UP, vec

# Rag paper and parchment. Any lighter, and they shine in the shade and at night (`lane.py`).
LEAF = [vec(0.400, 0.350, 0.250), vec(0.355, 0.305, 0.210), vec(0.310, 0.272, 0.196)]
# What is written is only seen as grey lines, and nobody can read it.
INK = vec(0.105, 0.088, 0.066)


def leaf(k, at, wide, high, tone, r, lines=4, bend=0.03, back=True):
    """A written leaf that hangs from `at(0, 0)`: `at(u, y, d)` is a place along it, over it and out from it. Its foot
    curls, and the lines are on the side that is out."""
    k.cloth.brush, k.cloth.shift = tone / yard.CANVAS, r.uniform(0, 1, 2)
    curl, lean = r.uniform(-bend, bend), r.uniform(-0.012, 0.012)
    out = np.asarray(at(0, 0, 1), float) - np.asarray(at(0, 0, 0), float)
    rows = ((0.0, 0.0), (0.62, curl * 0.25), (1.0, curl))
    place = lambda u, t, d, e=0.0: at(u + lean * t, -high * t, d + e)
    for (t0, d0), (t1, d1) in zip(rows, rows[1:]):
        for way in (1, -1) if back else (1,):
            corners = ((-wide / 2, t0, d0), (wide / 2, t0, d0), (wide / 2, t1, d1), (-wide / 2, t1, d1))
            k.cloth.face([place(*q, 0.0015 * way) for q in corners], out * way, [(q[0], q[1] * high) for q in corners])
    k.dark.brush, k.dark.shift = INK / vec(0.08, 0.07, 0.06), np.zeros(2)
    for i in range(lines):
        t = 0.16 + 0.60 * i / max(1, lines - 1)
        d = curl * 0.25 * min(1.0, t / 0.62) + (curl * 0.75 * (t - 0.62) / 0.38 if t > 0.62 else 0.0) + 0.004
        a, b, thick = -wide * 0.38, wide * (0.38 if i + 1 < lines else r.uniform(-0.1, 0.25)), 0.011 / high
        k.dark.face([place(a, t, d), place(b, t, d), place(b, t + thick, d), place(a, t + thick, d)], out, [(0, 0)] * 4)


def drying(k, wood, h, p, y, out, r):
    """An open storey under the eaves where the ink dries. Behind it is the wall of the writing rooms with their windows,
    and the leaves hang in rows under the beam, pinned by their upper corners."""
    s, (foot, head) = h.side, y
    face, back = s.moved(out), s.moved(0.14)
    count = max(3, round(p.wide / 1.9))
    step = p.wide / count
    windows = [(p.a + step * (i + 0.5), foot + 0.70, 0.92, min(1.30, head - foot - 0.95), "lattice") for i in range(count)]
    wood.framed(back, (p.a, p.b), (foot, head), windows, 1.4, base=p.oak * 0.8, lime=p.lime * 0.80, seed=int(r.integers(90)))
    h.panes += [(u, f, a, b, 0.14 - 0.065, 1.5) for u, f, a, b, _ in windows]
    k.tint(k.oak, p.oak * 0.8, 0.1)
    cuts = np.linspace(p.a, p.b, 6)
    for level, way in ((foot + 0.03, UP), (head - 0.02, -UP)):
        for a, b in zip(cuts, cuts[1:]):
            k.oak.quad(s.at(a, level, 0.0), s.at(b, level, 0.0), s.at(b, level, out), s.at(a, level, out), normal=way)
    wood.rail(face, (p.a, p.b), foot + 0.11, 0.24, 0.22, p.oak, 0.015)
    wood.rail(face, (p.a, p.b), head - 0.10, 0.22, 0.20, p.oak, 0.01)
    posts = np.linspace(p.a + 0.11, p.b - 0.11, count + 1)
    for u in posts:
        wood.stud(face, u, (foot + 0.2, head - 0.16), 0.19, 0.19, p.oak)
        for way in (-1, 1):
            if p.a < u + way * 0.3 < p.b:
                wood.brace(face, (u + way * 0.04, head - 0.62), (u + way * 0.46, head - 0.18), 0.12, 0.11, p.oak, -0.01)
    # A rail to lean on, with two bars under it. One sees the leaves over it and through it.
    for level, high in ((foot + 0.94, 0.12), (foot + 0.66, 0.06), (foot + 0.42, 0.06)):
        wood.rail(face, (p.a, p.b), level, high, 0.10 if high < 0.1 else 0.16, p.oak * 1.05, 0.02 if high > 0.1 else 0.0)
    # The cords: one behind the beam and one farther in.
    for d, share in ((-0.13, 0.86), (-0.62, 0.62)):
        for a, b in zip(posts, posts[1:]):
            level = head - 0.36
            k.pole(face.at(a + 0.1, level, d), face.at(b - 0.1, level, d), 0.010, vec(0.34, 0.27, 0.19), k.batches["rope"] if "rope" in k.batches else k.rope_batch(), 4, 1.0, ends=False)
            u = a + 0.30
            while u < b - 0.30:
                wide = r.uniform(0.36, 0.46)
                if r.random() < share:
                    high = wide * r.uniform(1.35, 1.60)
                    leaf(k, lambda x, y_, e, u=u, d=d, level=level: face.at(u + x, level + 0.01 + y_, d + e), wide, high, LEAF[int(r.integers(3))] * r.uniform(0.92, 1.05), r, lines=4 if d > -0.3 else 0, bend=0.06)
                u += wide + r.uniform(0.03, 0.09)


def posted(k, h, u, city, r):
    """The wall where the edicts are posted: boards from the ground up in a frame, flat on the wall, with the leaves in
    rows. The old ones are torn, and new ones lie over them. `u` is from where to where along the wall."""
    s, (a, b) = h.side, u
    ground = [h.foot(e, city) for e in np.linspace(a, b, 5)]
    low, top = max(ground) + 0.34, max(ground) + 2.24
    f = s.frame((a + b) / 2, 0, 0)
    half = (b - a) / 2
    oak = vec(0.62, 0.56, 0.48)
    k.dark.brush = vec(0.16, 0.14, 0.12) * 0.5
    k.dark.quad(f.at(-half, low, 0.02), f.at(half, low, 0.02), f.at(half, top, 0.02), f.at(-half, top, 0.02), normal=s.out)
    y = low
    while y < top - 0.02:
        to = min(y + r.uniform(0.19, 0.27), top)
        k.tint(k.oak, oak * r.uniform(0.62, 0.82), 0.1)
        ring = [(-half, y + 0.004), (half, y + 0.004), (half, to - 0.004), (-half, to - 0.004)]
        k.oak.face([f.at(*q, 0.05) for q in ring], s.out, [(q[1], -q[0]) for q in ring], probes=[f.at(q[0] * 0.9, q[1], 0.18) for q in ring])
        y = to
    for way in (-1, 1):
        k.plain(k.oak, f, sorted((way * half, way * (half + 0.14))), (min(ground) - 0.3, top + 0.08), (0, 0.13), oak * 0.66, skip="bd")
    k.plain(k.oak, f, (-half - 0.22, half + 0.22), (top, top + 0.14), (0, 0.155), oak * 0.72, skip="b", grain=0)
    k.plain(k.oak, f, (-half, half), (low - 0.10, low), (0, 0.12), oak * 0.66, skip="b", grain=0)
    x, n = -half + 0.24, 0
    while x < half - 0.16:
        wide = r.uniform(0.26, 0.40)
        for level in (top - 0.12, top - 0.72, top - 1.30):
            if r.random() < 0.80:
                high = min(wide * r.uniform(1.25, 1.5), 0.55)
                depth = 0.056 + 0.004 * (n % 3)
                leaf(k, lambda q, y_, e, x=x, level=level + r.uniform(-0.05, 0.03), depth=depth: f.at(x + q, level + y_, depth + abs(e)), wide, high, LEAF[int(r.integers(3))] * r.uniform(0.72, 1.0), r, lines=5, bend=0.03, back=False)
                n += 1
        x += wide + r.uniform(0.03, 0.12)
    # The course of stone ends a quarter of a metre inside this, behind the posts (`COURSE_IN_M` in `fronts.rs`).
    # Nor is it as high as a gate, which that file knows by its height.
    h.covered.append((a - 0.32, b + 0.32, min(ground) - 0.1, top + 0.14))


def dovecote(k, wood, h, p, y, out, r):
    """A storey of limed boards with holes for doves in rows, each row with a ledge that they land on. There is one small
    window, for her who gathers the eggs."""
    s, (foot, head) = h.side, y
    face = s.moved(out)
    # The window is at the end that is nearer to the middle of the house.
    way = 1 if abs(p.b) < abs(p.a) else -1
    u, w, low, tall = (p.b if way > 0 else p.a) - way * 0.72, 0.62, foot + 0.62, 0.95
    for a, b, lo, hi in ((p.a, u - w / 2, foot - 0.02, head + 0.02), (u + w / 2, p.b, foot - 0.02, head + 0.02), (u - w / 2, u + w / 2, foot - 0.02, low), (u - w / 2, u + w / 2, low + tall, head + 0.02)):
        wood.dark(face, (a, b), (lo, hi), -0.045)
    # Limed every year: far lighter than any other wood on the street.
    lime = vec(1.75, 1.66, 1.48)
    x = p.a
    while x < p.b - 0.02:
        to = min(x + r.uniform(0.22, 0.31), p.b)
        k.tint(k.oak, lime * r.uniform(0.86, 1.04), 0.06)
        d = r.uniform(-0.022, 0.0)
        beside = to < u - w / 2 + 0.02 or x > u + w / 2 - 0.02
        for lo, hi in ((foot, head),) if beside else ((foot, low), (low + tall, head)):
            ring = [(x + 0.004, lo), (to - 0.004, lo), (to - 0.004, hi), (x + 0.004, hi)]
            # Their ends go in behind the beams, where it is black.
            k.oak.face([face.at(*q, d) for q in ring], s.out, [(q[0], -q[1]) for q in ring], probes=[face.at(q[0], lo + (hi - lo) * (0.35 if q[1] == lo else 0.72), 0.24) for q in ring])
        x = to
    wood.rail(face, (p.a, p.b), foot + 0.10, 0.22, 0.20, p.oak, 0.012)
    wood.rail(face, (p.a, p.b), head - 0.10, 0.20, 0.18, p.oak, 0.012)
    for e in (p.a + 0.10, p.b - 0.10):
        wood.stud(face, e, (foot + 0.2, head - 0.18), 0.20, 0.18, p.oak, 0.012)
    k.dark.brush, k.dark.shift = vec(0.05, 0.045, 0.04), np.zeros(2)
    for v in (u - w / 2 - 0.07, u + w / 2 + 0.07):
        wood.stud(face, v, (low - 0.1, low + tall + 0.1), 0.14, 0.10, p.oak * 1.1, 0.02)
    for v in (low - 0.07, low + tall + 0.07):
        wood.rail(face, (u - w / 2 - 0.16, u + w / 2 + 0.16), v, 0.14, 0.13, p.oak * 1.3, 0.025)
    wood.window(face, u, low, w, tall, "lattice", p.oak)
    h.panes.append((u, low, w, tall, out - 0.065, out - 0.065 - 0.15))
    a, b = (p.a + 0.32, u - w / 2 - 0.30) if way > 0 else (u + w / 2 + 0.30, p.b - 0.32)
    level, row = foot + 0.46, 0
    while level + 0.36 < head - 0.2:
        count = max(2, int((b - a) / 0.52))
        # One stands under them, and a broad ledge would hide the holes.
        k.plain(k.oak, face.frame((a + b) / 2, level - 0.040, 0), (-(b - a) / 2, (b - a) / 2), (0.0, 0.040), (0.0, 0.115), p.oak * 0.9, skip="b", grain=0)
        for i in range(count):
            v = a + (b - a) * (i + 0.5) / count
            k.dark.brush = vec(0.05, 0.045, 0.04)
            hole = ((-0.105, 0.02), (0.105, 0.02), (0.105, 0.19), (0.062, 0.265), (-0.062, 0.265), (-0.105, 0.19))
            k.dark.face([face.at(v + e, level + f, 0.006) for e, f in hole], s.out, [(0, 0)] * 6)
            if (i * 5 + row * 3) % 7 == 1:
                dove(k, face.frame(v + (b - a) / count * 0.5, level, 0.055), 1 if (i + row) % 2 else -1, r)
        level, row = level + 0.62, row + 1


def dove(k, f, way, r):
    """One that sits, with its head to the side that `way` says."""
    import trades

    white = trades.dull(vec(0.46, 0.45, 0.42) * r.uniform(0.75, 1.0))
    k.dark.brush = white
    # Its body lies along the ledge, and rises towards the breast.
    body = f.on(-0.17 * way, 0.055, 0, roll=-78 * way)
    k.lathe(k.dark, body, [(0.0, 0.0), (0.016, 0.01), (0.022, 0.10), (0.052, 0.17), (0.056, 0.23), (0.030, 0.285), (0.0, 0.30)], n=6)
    k.lathe(k.dark, f.on(0.105 * way, 0.125, 0), [(0.0, 0.0), (0.026, 0.012), (0.027, 0.036), (0.0, 0.056)], n=6)


def fowl(k, f, room, r):
    """What a poulterer has out: birds that are plucked and hung up by their feet, and two cages of wicker."""
    import trades

    for x in (-0.62, -0.44, 0.02, 0.20):
        long = min(room, 0.46) * r.uniform(0.86, 1.0)
        g = f.on(x, 0.0, 0, turn=r.uniform(0, 90), roll=r.uniform(-4, 4))
        k.dark.brush = trades.dull(vec(0.300, 0.215, 0.150) * r.uniform(0.85, 1.1))
        k.lathe(k.dark, g, [(0.0, -long), (0.018, -long * 0.94), (0.026, -long * 0.80), (0.080, -long * 0.62), (0.070, -long * 0.40), (0.022, -long * 0.24), (0.012, 0.0)], n=7)
    high = min(room - 0.14, 0.36)
    for x in (-0.21, 0.52):
        g = f.on(x, -0.10 - high, 0, turn=r.uniform(-20, 20))
        for i in range(9):
            a = 2 * pi * i / 9
            foot = g.at(0.15 * cos(a), 0, 0.15 * sin(a))
            k.pole(foot, g.at(0.15 * cos(a), high * 0.72, 0.15 * sin(a)), 0.008, vec(0.40, 0.31, 0.20), n=3, ends=False)
            k.pole(g.at(0.15 * cos(a), high * 0.72, 0.15 * sin(a)), g.at(0, high, 0), 0.008, vec(0.40, 0.31, 0.20), n=3, ends=False)
        k.tint(k.oak, vec(0.40, 0.31, 0.20), 0.05)
        k.lathe(k.oak, g, [(0.0, 0.0), (0.158, 0.0), (0.158, 0.035), (0.146, 0.035), (0.0, 0.030)], n=9)
        k.lathe(k.oak, g, [(0.156, high * 0.70), (0.160, high * 0.74), (0.146, high * 0.74)], n=9)
        # Somebody sits in it.
        k.dark.brush = trades.dull(vec(0.200, 0.150, 0.105) * r.uniform(0.8, 1.2))
        k.lathe(k.dark, g.on(0.01, 0.04, 0.01, roll=8), [(0.0, 0.0), (0.075, 0.03), (0.082, 0.085), (0.040, 0.13), (0.026, 0.17), (0.0, 0.195)], n=7)
        k.pole(f.at(x, 0, 0), g.at(0, high, 0), 0.007, vec(0.34, 0.27, 0.19), n=3, ends=False)
