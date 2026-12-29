"""What lies and hangs on Maren's Green: eels and split fish in the smoke, herring on the boards, baskets,
crates, nets and a laden cart. A frame has its zero on the ground, X along the thing and Z out of it."""
from math import cos, pi, sin

import numpy as np

import far
from kit import UP, Frame, unit, vec
from square import OLD

# Fish have no picture. They lie in the plain dark material, with their colour in the corners.
SMOKED = [vec(0.190, 0.072, 0.020), vec(0.215, 0.115, 0.036), vec(0.130, 0.044, 0.016), vec(0.150, 0.110, 0.062), vec(0.105, 0.062, 0.030)]
EEL = [vec(0.080, 0.040, 0.017), vec(0.052, 0.031, 0.018), vec(0.115, 0.058, 0.022)]
SILVER, BACK = vec(0.150, 0.155, 0.145), vec(0.030, 0.040, 0.046)
HEAP = vec(0.060, 0.064, 0.062)
WITHY = vec(0.92, 0.72, 0.48)
IRON = vec(0.016, 0.016, 0.017)
SOOT = vec(0.16, 0.14, 0.12)
FLESH = vec(0.300, 0.150, 0.105)


def colour(albedo):
    """A colour as one for the plain material."""
    return np.minimum(np.asarray(albedo, float) / far.DARK, far.BRIGHT)


def split(k, f, long, wide, tone, m=None, paint=None, look=None, eel=False):
    """A fish split down its belly and spread flat, or an eel, hung by the tail from the top of its frame.
    It has a crease down its middle. `paint` gives the colour of a corner where no light of the game comes, and
    with `look` it has only the side that looks that way."""
    m = m or k.dark
    m.shift, m.brush = np.zeros(2), vec(1, 1, 1)
    shape = ((0.0, 0.18), (0.24, 0.92), (1.0, 0.62))
    curl, dirt = k.r.uniform(-0.05, 0.05), k.r.uniform(0.55, 1.0)
    if eel and look is None:
        # Round, with three sides, and its head hangs down in a point.
        ways = [f.way(cos(a), 0, sin(a)) for a in (pi / 2, pi * 7 / 6, pi * 11 / 6)]
        ring = lambda t, fat: [f.at(curl * t * t, -long * t, 0) + n * wide * 0.5 * fat for n in ways]
        rings = [(ring(0.0, 0.45), 0.8), (ring(0.62, 1.0), 1.15), (ring(1.0, 0.0), 0.7)]
        for (p, a), (q, b) in zip(rings, rings[1:]):
            for i in range(3):
                j = (i + 1) % 3
                corners = [(p[i], i, a), (p[j], j, a), (q[j], j, b)] + ([(q[i], i, b)] if b > 0.7 else [])
                m.face([c for c, _, _ in corners], ways[i] + ways[j], [(0, 0)] * len(corners), [ways[e] for _, e, _ in corners], [colour(tone * t * (1.0 if e else 0.8)) for _, e, t in corners])
        return
    at = lambda t, side: f.at(side * wide / 2 * np.interp(t, *zip(*shape)) + curl * t * t, -long * t, (0.030 if side else -0.012) * (1 - abs(t - 0.5)))
    colours = lambda t, side: tone * (0.55 if side else 1.20) * (1.0 - (1 - dirt) * abs(2 * t - 0.9))
    for (t0, _), (t1, _) in zip(shape, shape[1:]):
        for side in (-1, 1):
            ring = [(t0, 0), (t0, side), (t1, side), (t1, 0)]
            p = [at(*q) for q in ring]
            for way in (1, -1):
                if look is not None and f.z @ look * way < 0:
                    continue
                n = f.way(-side * 0.35 * way, 0, way)
                c = [paint(q, n) * colours(*e) if paint else colour(colours(*e) * (1.0 if way == 1 else 0.75)) for q, e in zip(p, ring)]
                m.face([q + n * 0.002 for q in p], n, [(0, 0)] * 4, tones=c)


def pole_of_fish(k, a, b, r, kind="fish", step=0.15, paint=None, m=None, long=(0.50, 0.82), look=None):
    """A pole, and what hangs on it from end to end."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    way, far_ = unit(b - a), float(np.linalg.norm(b - a))
    if paint is None:
        k.pole(a, b, 0.026, OLD * 0.32, n=5)
    x = 0.12 + r.uniform(0, 0.1)
    while x < far_ - 0.12:
        f, turn = Frame(), r.uniform(-0.5, 0.5)
        f.o, f.y = a + way * x - UP * 0.015, UP
        f.x = unit(way * cos(turn) + np.cross(way, UP) * sin(turn))
        f.z = np.cross(f.x, UP)
        if kind == "eel" or kind == "both" and r.random() < 0.42:
            split(k, f, r.uniform(0.60, 0.95), r.uniform(0.045, 0.062), EEL[int(r.integers(3))] * r.uniform(0.7, 1.3), m, paint, look, eel=True)
            x += step * r.uniform(0.55, 0.85)
        else:
            split(k, f, r.uniform(*long), r.uniform(0.10, 0.155), SMOKED[int(r.integers(5))] * r.uniform(0.65, 1.2), m, paint, look)
            x += step * r.uniform(0.85, 1.35)


def embers(k, f, half, r, stones=True):
    """A long low fire of alder that smokes and hardly burns, between stones."""
    if stones:
        n = max(3, round(half[0] / 0.24))
        for side in (-1, 1):
            for i in range(n):
                x = -half[0] + 2 * half[0] * (i + 0.5) / n
                g = f.on(x + r.uniform(-0.02, 0.02), 0, side * half[1], turn=r.uniform(-9, 9))
                w = half[0] / n * r.uniform(0.80, 0.97)
                k.plain(k.cut, g, (-w, w), (-0.05, r.uniform(0.13, 0.20)), (-0.085, 0.085), vec(0.42, 0.37, 0.31) * r.uniform(0.7, 1.1), skip="d")
        for side in (-1, 1):
            k.plain(k.cut, f, sorted((side * half[0], side * (half[0] + 0.16))), (-0.05, 0.16), (-half[1] - 0.05, half[1] + 0.05), vec(0.42, 0.37, 0.31) * 0.8, skip="d")
    k.dark.brush, k.dark.shift = colour((0.020, 0.018, 0.017)), np.zeros(2)
    k.dark.quad(f.at(-half[0], 0.055, -half[1]), f.at(half[0], 0.055, -half[1]), f.at(half[0], 0.055, half[1]), f.at(-half[0], 0.055, half[1]), normal=f.y)
    for _ in range(int(half[0] * 7)):
        heat, size = r.uniform(0.25, 1.1), r.uniform(0.03, 0.065)
        g = f.on(r.uniform(-0.88, 0.88) * half[0], 0.06, r.uniform(-0.7, 0.7) * half[1], turn=r.uniform(0, 90), pitch=r.uniform(-20, 20))
        k.plain(k.glow, g, (-size, size), (-0.02, size * 0.7), (-size, size), (heat, 0.17 * heat * heat, 0.012 * heat), skip="d", spread=0)
    for _ in range(int(half[0] * 3)):
        x, turn = r.uniform(-0.7, 0.7) * half[0], r.uniform(-30, 30)
        g = f.on(x, 0.10, 0, turn=turn)
        k.pole(g.at(-0.24, 0, 0), g.at(0.24, 0.03, 0), 0.036, OLD * 0.13, n=5, thin=0.9)


def rack(k, f, r, half=1.95, high=2.75, cover=True, kind="both", rows=2, smoke=0.6, close=0.15):
    """A rack where fish hang in the smoke: posts and rails of alder, black from years of it, with poles of
    fish at two heights and a low fire under them. With `cover` it has a roof of boards."""
    tone, deep = OLD * 0.17, 0.62
    for x in (-half, half):
        for z in (-deep, deep):
            k.beam(f.at(x, -0.1, z), f.at(x + r.uniform(-0.03, 0.03), high - (0.0 if z < 0 else 0.35) * cover, z * 0.93), 0.12, 0.12, tone, up=f.z, chip=0, ends=False)
        for y in (1.38, 2.14):
            k.beam(f.at(x, y, -deep - 0.08), f.at(x, y, deep + 0.08), 0.07, 0.09, tone * 1.2, chip=0)
        k.beam(f.at(x, 0.35, -deep), f.at(x, 1.30, deep), 0.06, 0.08, tone, chip=0, ends=False)
    for z in np.linspace(-deep * 0.72, deep * 0.72, rows):
        pole_of_fish(k, f.at(-half - 0.10, 2.20, z), f.at(half + 0.10, 2.20, z), r, kind, close)
    for z in (0.0,):
        if smoke:
            pole_of_fish(k, f.at(-half - 0.06, 1.44, z), f.at(half + 0.06, 1.44, z), r, "eel" if kind == "both" else kind, step=close + 0.02, long=(0.42, 0.56))
    if cover:
        planks(k, f, (-half - 0.35, half + 0.35), (-deep - 0.42, high + 0.12), (deep + 0.55, high - 0.42), r)
    embers(k, f, (half * 0.72, 0.26), r)
    if smoke:
        k.told.append(("smoke", *f.at(0, 0.9, 0), smoke))
    k.solid(f, (-half - 0.1, half + 0.1), (-deep - 0.1, deep + 0.1), (-0.3, 2.4))


def planks(k, f, x, back, front, r, tone=None):
    """A roof of split boards that lap over each other, grey, with moss in the joints. It falls from `back`
    to `front`, as (z, y)."""
    tone = OLD * vec(0.30, 0.30, 0.25) if tone is None else tone
    (z0, y0), (z1, y1) = back, front
    n = 4
    for i in range(n):
        a, b = i / n, (i + 1.16) / n
        lift = 0.028 * (n - i) / n
        at = x[0]
        while at < x[1] - 0.02:
            to = min(at + r.uniform(0.20, 0.34), x[1])
            to = x[1] if x[1] - to < 0.1 else to
            out = r.uniform(-0.03, 0.05)
            k.tint(k.oak, tone * r.choice((0.75, 0.9, 1.0, 1.2)), 0.12)
            p = [f.at(u, y0 + (y1 - y0) * (t + e) + lift + r.uniform(0, 0.008), z0 + (z1 - z0) * (t + e)) for u, t, e in ((at + 0.005, a, 0), (to - 0.005, a, 0), (to - 0.005, b, out / 2), (at + 0.005, b, out / 2))]
            up = np.cross(p[1] - p[0], p[3] - p[0])
            up = unit(up if up[1] > 0 else -up)
            k.oak.quad(*p, normal=up)
            k.oak.quad(p[2], p[3], p[3] - UP * 0.025, p[2] - UP * 0.025, normal=f.z, long=0)
            at = to
    k.tint(k.oak, tone * 0.4, 0.05)
    k.oak.quad(f.at(x[0], y0 - 0.01, z0), f.at(x[1], y0 - 0.01, z0), f.at(x[1], y1 - 0.01, z1), f.at(x[0], y1 - 0.01, z1), normal=-UP)
    for e in x:
        k.beam(f.at(e, y0 - 0.05, z0), f.at(e, y1 - 0.05, z1), 0.05, 0.12, tone * 0.7, chip=0)


def herring(k, p, way, long, r, tone=1.0, fine=False):
    """A whole fish that lies on its side, silver under a dark back: one piece from its snout to the tips of its
    tail. With `fine` it is rounder, for those that one looks down on."""
    way = unit(np.asarray(way, float))
    side = unit(np.cross(UP, way))
    up = np.cross(way, side)
    m = k.dark
    m.shift, m.brush = np.zeros(2), vec(1, 1, 1)
    rings = ((0.0, 0.0), (0.13, 0.66), (0.40, 1.0), (0.86, 0.24)) if fine else ((0.0, 0.0), (0.33, 1.0), (0.86, 0.24))
    turn = (0.0, pi / 2, pi)
    at = lambda t, fat, a: p + way * long * (t - 0.5) + side * long * 0.135 * fat * cos(a) + up * long * (0.012 + 0.088 * fat * sin(a))
    shade = lambda a: (SILVER if cos(a) < -0.2 else SILVER * 0.55 if cos(a) < 0.55 else BACK) * tone
    for (t0, f0), (t1, f1) in zip(rings, rings[1:]):
        for a, b in zip(turn, turn[1:]):
            # The side it lies on is not seen.
            ring = [(t0, f0, a), (t0, f0, b), (t1, f1, b), (t1, f1, a)] if f0 else [(t0, f0, (a + b) / 2), (t1, f1, b), (t1, f1, a)]
            nn = [side * cos(e) + up * (sin(e) + 0.25) for _, _, e in ring]
            m.face([at(*q) for q in ring], sum(nn), [(0, 0)] * len(ring), nn, [colour(shade(e)) for _, _, e in ring])
    # The tail goes on from the body, and is forked.
    (t, fat) = rings[-1]
    back, ridge, belly = (at(t, fat, a) for a in turn)
    tips = [p + way * long * 0.56 + side * long * 0.120 * e + up * long * 0.020 for e in (1, -1)]
    fork = p + way * long * 0.455 + up * long * 0.022
    dye = {0: BACK * 1.3, 1: SILVER * 0.55, 2: SILVER * 0.9, 3: SILVER * 0.42}
    if not fine:
        # Among many others one does not see that it is forked.
        m.face([back, tips[0], tips[1], belly], up, [(0, 0)] * 4, tones=[colour(dye[c] * tone) for c in (0, 3, 3, 2)])
        return
    for q in (((ridge, 1), (back, 0), (tips[0], 3)), ((ridge, 1), (tips[0], 3), (fork, 3)), ((ridge, 1), (fork, 3), (tips[1], 3)), ((ridge, 1), (tips[1], 3), (belly, 2))):
        m.face([e for e, _ in q], up, [(0, 0)] * 3, tones=[colour(dye[c] * tone) for _, c in q])


def slab(k, f, r, half=1.05, deep=0.42, high=0.84, what="herring"):
    """A board on trestles with fish on it in rows, wet and never clean."""
    tone = OLD * 0.27
    n = 3
    for i in range(n):
        z = -deep + 2 * deep * (i + 0.5) / n
        k.beam(f.at(-half + r.uniform(-0.04, 0.04), high, z), f.at(half + r.uniform(-0.04, 0.04), high, z), 2 * deep / n - 0.01, 0.055, tone, chip=0, spread=0.2)
    for x in (-half * 0.72, half * 0.72):
        k.beam(f.at(x, high - 0.06, -deep * 0.95), f.at(x, high - 0.06, deep * 0.95), 0.09, 0.08, tone * 0.8, chip=0)
        for z in (-1, 1):
            k.beam(f.at(x, -0.05, z * deep), f.at(x, high - 0.09, z * deep * 0.6), 0.075, 0.075, tone * 0.8, chip=0, ends=False)
    top = high + 0.028
    if what == "herring":
        for z in np.linspace(-deep * 0.62, deep * 0.62, 3):
            x = -half + 0.14
            while x < half - 0.12:
                herring(k, f.at(x, top, z + r.uniform(-0.03, 0.03)), f.way(r.uniform(-0.25, 0.25), 0, -1), r.uniform(0.25, 0.32), r, r.uniform(0.75, 1.1))
                x += r.uniform(0.085, 0.12)
    elif what == "split":
        for x in np.arange(-half + 0.2, half - 0.1, 0.27):
            for z in (deep * 0.05,):
                g = f.on(x + r.uniform(-0.03, 0.03), top + 0.02, z - 0.34, turn=r.uniform(-8, 8), pitch=-90)
                split(k, g, r.uniform(0.60, 0.72), r.uniform(0.2, 0.26), (FLESH if r.random() < 0.6 else SMOKED[1]) * r.uniform(0.8, 1.1))
    else:
        for i in range(5):
            herring(k, f.at(-half * 0.6 + i * half * 0.30, top, r.uniform(-0.1, 0.1)), f.way(1, 0, r.uniform(-0.5, 0.5)), r.uniform(0.55, 0.72), r, 0.7)
    k.solid(f, (-half, half), (-deep, deep), (-0.3, high + 0.1))


def basket(k, f, r, wide=0.34, high=0.40, full="fish"):
    """A round basket of withies, with a rim."""
    n, rows = 10, 4
    m = k.oak
    for i in range(rows):
        a, b = i / rows, (i + 1) / rows
        k.tint(m, WITHY * r.uniform(0.24, 0.36) * (0.86 if i % 2 else 1.12), 0.08)
        out = 0.012 if i % 2 else 0.0
        k.lathe(m, f, [(wide * (0.74 + 0.24 * a) + out, high * a), (wide * (0.74 + 0.24 * b) + out, high * b)], n)
    k.tint(m, WITHY * 0.42, 0.08)
    k.lathe(m, f, [(wide * 0.99, high - 0.015), (wide * 1.05, high + 0.022), (wide * 0.90, high)], n)
    # Full to the brim, and those on top one by one.
    k.dark.brush, k.dark.shift = colour(HEAP * 1.6 if full == "fish" else (0.030, 0.026, 0.022)), np.zeros(2)
    k.lathe(k.dark, f, [(wide * 0.93, high * 0.89), (0.0, high * 1.06)] if full == "fish" else [(wide * 0.93, high * 0.92), (0.0, high * 0.74)], n)
    if full == "fish":
        # A ring of them round the heap, each half over the edge of the next, and a few across the top.
        lot = [(r.uniform(0, 2 * pi), r.random(), r.uniform(0.26, 0.34), r.uniform(0.7, 1.05)) for _ in range(int(wide * 24))]
        lies = lambda t: high * float(np.interp(t / wide, (0.0, 0.45, 0.93), (1.08, 1.04, 0.90)))
        for i, (_, a, long, tone) in enumerate(lot):
            turn = 2 * pi * (i + 0.5 * a) / len(lot)
            t, lean = wide * 0.52, 0.35 + 0.5 * a
            fall = (lies(t + 0.03) - lies(t - 0.03)) / 0.06
            tangent, away = f.way(-sin(turn), 0, cos(turn)), f.way(cos(turn), fall, sin(turn))
            herring(k, f.at(t * cos(turn), lies(t) + 0.004, t * sin(turn)), tangent * cos(lean) + away * sin(lean), min(long, wide * 0.86), r, tone)
        for i, (a, _, long, tone) in enumerate(lot[:2]):
            herring(k, f.at((i - 0.5) * wide * 0.24, high * 1.08 + 0.010 * i, 0.03 * (i - 0.5)), f.way(cos(a * 0.3 + 1.2), 0, sin(a * 0.3 + 1.2)) * (-1) ** i, min(long, wide * 0.86), r, tone, True)
    elif full == "roots":
        for _ in range(9):
            a, t = r.uniform(0, 2 * pi), wide * 0.6 * r.random() ** 0.5
            g = f.on(t * cos(a), high * 0.86, t * sin(a), turn=r.uniform(0, 90), pitch=r.uniform(-30, 30))
            s = r.uniform(0.05, 0.085)
            k.dark.brush = colour(vec(0.12, 0.078, 0.042) * r.uniform(0.7, 1.3))
            k.lathe(k.dark, g, [(s, 0.0), (s * 0.9, s * 0.9), (0.0, s * 1.2)], 6)
    elif full == "net":
        # As many dice as before, so that all else on the square lies where it lay.
        r.uniform(size=54)
        netting(k, f.on(0, high * 0.80, 0), (wide * 0.93, wide * 0.93), 0.17, int(1000 * wide), rings=3, n=14, gap=0.12)


def crate(k, f, size, r, full="fish"):
    """A crate of slats with fish in it, or with its lid on."""
    (w, h, d), tone = size, OLD * r.uniform(0.22, 0.34)
    for sx in (-1, 1):
        for sz in (-1, 1):
            k.plain(k.oak, f, sorted((sx * w / 2, sx * (w / 2 - 0.05))), (0, h), sorted((sz * d / 2, sz * (d / 2 - 0.05))), tone, skip="d")
    rows = max(2, round(h / 0.17))
    for i in range(rows):
        y = h * (i + 0.10) / rows, h * (i + 0.84) / rows
        for sz in (-1, 1):
            k.plain(k.oak, f, (-w / 2 - 0.015, w / 2 + 0.015), y, sorted((sz * d / 2, sz * (d / 2 + 0.02))), tone, grain=0, spread=0.2, skip="lrbd" if sz > 0 else "lrfd")
        for sx in (-1, 1):
            k.plain(k.oak, f, sorted((sx * w / 2, sx * (w / 2 + 0.02))), y, (-d / 2, d / 2), tone, spread=0.2, skip="ld" if sx > 0 else "rd")
    # Under those that one sees lie others, not a hole.
    if full == "fish":
        k.tint(k.dark, colour(HEAP * 1.7), 0.1)
        us, vs = np.linspace(-w / 2 + 0.02, w / 2 - 0.02, 4), np.linspace(-d / 2 + 0.02, d / 2 - 0.02, 3)
        for a, b in zip(us, us[1:]):
            for c, e in zip(vs, vs[1:]):
                k.dark.quad(f.at(a, h * 0.68, c), f.at(b, h * 0.68, c), f.at(b, h * 0.68, e), f.at(a, h * 0.68, e), normal=f.y)
    else:
        k.plain(k.dark, f, (-w / 2 + 0.02, w / 2 - 0.02), (0.02, h * 0.68), (-d / 2 + 0.02, d / 2 - 0.02), SOOT * 0.5, skip="dlrbf")
    if full == "fish":
        # Side by side in two rows, head to tail, and a few that were thrown in on top.
        lot = [(r.uniform(-0.38, 0.38), r.uniform(-0.32, 0.32), r.uniform(0.27, 0.36), r.uniform(0.7, 1.05)) for _ in range(int(w * d * 22))]
        n = int((w - 0.10) / 0.092)
        for i in range(2 * n):
            u, v, _, tone = lot[i % len(lot)]
            x, z = -w / 2 + 0.05 + (w - 0.10) * (i % n + 0.5) / n, d * (0.245 if i < n else -0.245)
            herring(k, f.at(x + 0.02 * u, h * 0.70 + 0.012 * abs(v), z + 0.05 * v), f.way(0.5 * v, 0, 1 if (i + i // n) % 2 else -1), d * 0.49, r, tone)
        for i, (u, v, long, tone) in enumerate(lot[:2]):
            herring(k, f.at((i - 0.5) * w * 0.52 + 0.1 * u, h * 0.70 + 0.030, 0.5 * v * d), f.way(cos(2.1 * i + u), 0, sin(2.1 * i + u)), min(long, 0.30), r, tone, True)
    elif full == "lid":
        for i in range(4):
            k.plain(k.oak, f, (-w / 2 - 0.02, w / 2 + 0.02), (h, h + 0.025), (-d / 2 + d * i / 4 + 0.004, -d / 2 + d * (i + 1) / 4 - 0.004), tone, grain=0, spread=0.2, skip="d")


def cask(k, f, r, wide=0.30, high=0.78, lid=True):
    k.tint(k.oak, OLD * r.uniform(0.22, 0.34), 0.1)
    rings = [(wide * 0.82, 0.0), (wide * 0.985, high * 0.36), (wide * 0.985, high * 0.64), (wide * 0.84, high), (wide * 0.76, high)]
    k.lathe(k.oak, f, rings + ([(wide * 0.76, high - 0.05), (0.0, high - 0.05)] if lid else [(wide * 0.74, high * 0.7)]), n=8)
    if not lid:
        k.dark.brush, k.dark.shift = colour((0.055, 0.060, 0.058)), np.zeros(2)
        k.lathe(k.dark, f, [(wide * 0.9, high * 0.80), (0.0, high * 0.80)], n=8)
    for y, a in ((0.12, 0.885), (0.34, 0.99), (0.80, 0.94)):
        k.dark.brush = colour(IRON)
        k.lathe(k.dark, f, [(wide * a + 0.006, high * y - 0.02), (wide * a + 0.008, high * y + 0.02)], n=8)


def wheel(k, f, big, tone, n=14, spokes=8):
    ring = [(big * cos(2 * pi * i / n), big * sin(2 * pi * i / n)) for i in range(n + 1)]
    for a, b in zip(ring, ring[1:]):
        k.beam(f.at(*a, 0), f.at(*b, 0), 0.07, 0.085, tone, up=f.z, chip=0, ends=False, spread=0.06)
    for i in range(spokes):
        t = 2 * pi * (i + 0.3) / spokes
        k.beam(f.at(0, 0, 0), f.at((big - 0.03) * cos(t), (big - 0.03) * sin(t), 0), 0.045, 0.045, tone * 1.2, up=f.z, chip=0, ends=False)
    k.pole(f.at(0, 0, -0.11), f.at(0, 0, 0.11), 0.085, tone, n=8, thin=1.0)


def wagon(k, f, r):
    """The laden cart of a broker: four wheels, a bed with slatted sides, crates and baskets as high as a man
    and a rope over it all. The shaft lies on the ground, for the horse is in its stable."""
    tone = OLD * 0.25
    for x, big in ((-1.15, 0.52), (1.15, 0.44)):
        for z in (-0.86, 0.86):
            wheel(k, f.on(x, big, z), big, tone, 12, 7)
        k.beam(f.at(x, big, -0.92), f.at(x, big, 0.92), 0.10, 0.10, tone, chip=0)
        k.beam(f.at(x, 0.72, -0.6), f.at(x, 0.72, 0.6), 0.16, 0.16, tone * 0.9, chip=0)
    for z in (-0.5, 0.5):
        k.beam(f.at(-1.75, 0.84, z), f.at(1.75, 0.84, z), 0.10, 0.12, tone, chip=0)
    for i in range(6):
        z = -0.70 + 1.40 * (i + 0.5) / 6
        k.beam(f.at(-1.72, 0.92, z), f.at(1.72, 0.92, z), 0.225, 0.04, tone * 1.1, chip=0, spread=0.2)
    for z in (-0.72, 0.72):
        for x in np.linspace(-1.66, 1.66, 5):
            k.beam(f.at(x, 0.90, z), f.at(x, 1.62, z * 1.10), 0.06, 0.06, tone, chip=0)
        for y, e in ((1.08, 0.02), (1.32, 0.05), (1.56, 0.08)):
            k.plain(k.oak, f, (-1.74, 1.74), (y - 0.07, y + 0.07), sorted((np.sign(z) * (0.70 + e), np.sign(z) * (0.725 + e))), tone * 1.1, grain=0, spread=0.2)
    for x in (-1.72, 1.72):
        k.plain(k.oak, f, (x - 0.02, x + 0.02), (0.92, 1.45), (-0.70, 0.70), tone, spread=0.2)
    y = 0.95
    for i, (x, z, w, h, d) in enumerate(((-1.12, 0.0, 1.0, 0.55, 1.28), (-0.05, 0.02, 1.0, 0.52, 1.26), (1.05, 0.0, 1.0, 0.56, 1.28))):
        crate(k, f.on(x, y, z, turn=r.uniform(-3, 3)), (w, h, d), r, "lid")
    for x, z, what in ((-1.1, 0.0, "crate"), (0.0, 0.05, "net"), (0.95, -0.25, "basket"), (1.0, 0.36, "basket")):
        g = f.on(x, y + 0.58, z, turn=r.uniform(-14, 14))
        if what == "crate":
            crate(k, g, (0.95, 0.46, 1.0), r, "lid")
        elif what == "net":
            basket(k, g, r, 0.42, 0.42, "net")
        else:
            basket(k, g, r, 0.31, 0.40, "fish")
    for x in (-1.1, 0.5):
        k.rope([f.at(x, 1.30, -0.80), f.at(x, 2.00, -0.45), f.at(x + 0.05, 2.03, 0.45), f.at(x, 1.30, 0.80)], 0.016, base=(0.30, 0.22, 0.145), n=4, slack=0.03, parts=3)
    k.beam(f.at(1.75, 0.62, 0), f.at(4.1, 0.10, 0.15), 0.09, 0.09, tone, chip=0)
    k.solid(f, (-1.8, 1.8), (-0.95, 0.95), (-0.3, 1.9))


def handcart(k, f, r):
    """A barrow with two wheels, down on its shafts, with baskets of eels."""
    tone = OLD * 0.28
    for z in (-1, 1):
        k.beam(f.at(-0.80, 0.55, z * 0.34), f.at(1.45, 0.16, z * 0.29), 0.07, 0.08, tone, chip=0)
        k.plain(k.oak, f, (-0.78, 0.55), (0.52, 0.72), sorted((z * 0.40, z * 0.375)), tone, spread=0.2, grain=0)
        wheel(k, f.on(-0.05, 0.40, z * 0.52), 0.40, tone, 12, 7)
    k.plain(k.oak, f, (-0.78, 0.55), (0.49, 0.53), (-0.38, 0.38), tone * 0.9, spread=0.15)
    k.beam(f.at(-0.05, 0.40, -0.56), f.at(-0.05, 0.40, 0.56), 0.07, 0.07, tone, chip=0)
    basket(k, f.on(-0.42, 0.54, 0.0), r, 0.30, 0.36, "fish")
    basket(k, f.on(0.20, 0.54, 0.02), r, 0.28, 0.34, "net")
    k.solid(f, (-0.85, 1.45), (-0.60, 0.60), (-0.3, 1.0))


def net(k, a, b, r, drop=1.3, n=9, rows=5):
    """A net hung up to dry between two pegs, in cords."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    out = unit(np.cross(b - a, UP))
    at = lambda i, j: a + (b - a) * i / n - UP * (0.30 * sin(pi * i / n) + drop * j / rows * (0.75 + 0.25 * sin(1.9 * i + 0.5))) + out * 0.05 * sin(i * 1.3 + j)
    cord = (0.24, 0.185, 0.115)
    for i in range(n + 1):
        for j in range(rows):
            for e in (-1, 1):
                if 0 <= i + e * (1 if j % 2 else 1) <= n and (i + j) % 2 == 0:
                    k.pole(at(i, j), at(i + e, j + 1), 0.006, cord, k.rope_batch, 3, 1.0, ends=False, spread=0.1)
    k.rope([at(i, 0) for i in range(n + 1)], 0.014, base=cord, n=4)


def bow_net(k, f, r, long=1.25, wide=0.24):
    """An eel trap of withies: a long bottle with hoops."""
    for t in np.linspace(0, 1, 4):
        k.tint(k.oak, WITHY * 0.36, 0.1)
        s = wide * (0.35 + 0.65 * sin(pi * (0.12 + 0.62 * t)))
        ring = [f.at(s * cos(2 * pi * i / 7), s + s * sin(2 * pi * i / 7), long * (t - 0.5)) for i in range(8)]
        for a, b in zip(ring, ring[1:]):
            k.pole(a, b, 0.012, WITHY * 0.34, n=3, ends=False, thin=1.0)
    for i in range(7):
        a = 2 * pi * i / 7
        p = [f.at(wide * (0.35 + 0.65 * sin(pi * (0.12 + 0.62 * t))) * cos(a), wide * (0.35 + 0.65 * sin(pi * (0.12 + 0.62 * t))) * (1 + sin(a)), long * (t - 0.5)) for t in (0, 0.33, 0.66, 1)]
        for q, s in zip(p, p[1:]):
            k.pole(q, s, 0.008, WITHY * 0.36, n=3, ends=False, thin=1.0)


def booth(k, f, half, deep, r, back=2.95, front=2.35):
    """A roof of boards on four posts, with braces. One walks in under it from any side."""
    tone = OLD * 0.24
    for x in (-half, half):
        for z, y in ((-deep, back), (deep, front)):
            k.beam(f.at(x, -0.1, z), f.at(x + r.uniform(-0.03, 0.03), y, z), 0.13, 0.13, tone, up=f.z, chip=0, ends=False)
            k.beam(f.at(x * 0.99, y - 0.75, z), f.at(x - np.sign(x) * 0.70, y - 0.04, z), 0.08, 0.10, tone, up=f.z, chip=0, ends=False)
            k.solid(f, (x - 0.08, x + 0.08), (z - 0.08, z + 0.08), (-0.3, y))
        k.beam(f.at(x, back, -deep - 0.2), f.at(x, front, deep + 0.2), 0.10, 0.13, tone * 1.1, chip=0)
    for z, y in ((-deep, back), (deep, front)):
        k.beam(f.at(-half - 0.25, y - 0.02, z), f.at(half + 0.25, y - 0.02, z), 0.11, 0.14, tone * 1.1, chip=0)
    planks(k, f, (-half - 0.4, half + 0.4), (-deep - 0.35, back + 0.19), (deep + 0.45, front + 0.07), r)


def herbs(k, f, r, half=0.95):
    """The bench of the woman who sells simples: bundles laid out, bundles hung up, pots with lids."""
    slab(k, f, r, half, 0.32, 0.78, "none")
    green = [vec(0.040, 0.060, 0.022), vec(0.070, 0.078, 0.034), vec(0.105, 0.092, 0.046), vec(0.075, 0.050, 0.070)]
    k.dark.shift = np.zeros(2)
    for i in range(9):
        g = f.on(-half * 0.85 + i * half * 0.21, 0.82, r.uniform(-0.12, 0.12), turn=r.uniform(-25, 25))
        tone = green[int(r.integers(4))] * r.uniform(0.7, 1.3)
        for j in range(5):
            a = r.uniform(-0.35, 0.35)
            k.dark.brush = colour(tone * r.uniform(0.7, 1.3))
            tip = g.at(sin(a) * 0.17, 0.05 + 0.02 * j, 0.19)
            k.dark.quad(g.at(-0.02, 0.02, -0.12), g.at(0.02, 0.02, -0.12), tip + g.x * 0.05, tip - g.x * 0.05, normal=UP)
    for x in (-half * 0.6, half * 0.75, half * 0.95):
        k.dark.brush = colour(vec(0.16, 0.085, 0.045) * r.uniform(0.7, 1.1))
        k.lathe(k.dark, f.on(x, 0.81, -0.2), [(0.055, 0), (0.085, 0.08), (0.06, 0.17), (0.07, 0.19), (0.0, 0.20)], 8)


def sack(k, f, size, base, r, n=11, m=5, under=False):
    """A bale of sacking, drawn in by the cord round its middle. `under` closes its foot, where one sees it from below."""
    (w, h, d), grid = size, {}
    k.tint(k.sack, base, 0.08)
    # One die more than there are corners to the larger ones, so that all else on the square lies where it lay.
    lumps = r.uniform(-1, 1, (m + 1, n + (n > 9)))[:, :n] * 0.045
    lumps[[0, m]] = 0
    for i in range(m + 1):
        t = i / m
        fat = sin(pi * min(max(t, 0.02), 0.98)) ** 0.36 * (0.93 if i in (2, 3) else 1.0)
        for j in range(n):
            a = 2 * pi * j / n
            c, s = cos(a), sin(a)
            out = max(abs(c), abs(s)) ** -0.66 * fat * (1 + lumps[i, j])
            grid[i, j] = f.at(w / 2 * c * out, h * (0.5 - 0.5 * cos(pi * t)), d / 2 * s * out)
    mid = f.at(0, h / 2, 0)
    # It is shut at the top, for one looks down on most of them.
    for i, way, tone in ((m, 1, 0.94), (0, -1, 0.5)) if under else ((m, 1, 0.94),):
        k.sack.face([grid[i, j] for j in range(n)], f.y * way, [(0.1 * cos(2 * pi * j / n), 0.1 * sin(2 * pi * j / n)) for j in range(n)], tones=[tone] * n)
    for i in range(m):
        for j in range(n):
            at = [(i, j), (i, (j + 1) % n), (i + 1, (j + 1) % n), (i + 1, j)]
            q = [grid[e] for e in at]
            long = [(0.24 * (j + e), -0.17 * (i + g)) for e, g in ((0, 0), (1, 0), (1, 1), (0, 1))]
            k.sack.face(q, sum(q) / 4 - mid, long, [p - mid for p in q], [0.62 + 0.38 * min(1.0, e / 2) - (0.16 if e in (2, 3) else 0.0) for e, _ in at])


def freight(k, f, r):
    """Goods that wait for a cart: bales and crates under a cloth that somebody has drawn half over them."""
    from square import SACKING

    for x, z, h, w, d in ((-1.05, 0.0, 0.62, 1.0, 0.85), (0.05, 0.05, 0.62, 1.05, 0.85), (1.15, -0.05, 0.55, 1.0, 0.8), (-0.45, 0.02, 0.58, 1.0, 0.8)):
        y = 0.62 if x == -0.45 else 0.0
        sack(k, f.on(x, y, z, turn=r.uniform(-6, 6)), (w, h, d), SACKING * r.uniform(0.5, 0.85), r)
    crate(k, f.on(1.1, 0.55, 0.0, turn=8), (0.9, 0.42, 0.62), r, "lid")
    k.solid(f, (-1.6, 1.7), (-0.5, 0.5), (-0.3, 1.2))


def coil(k, f, r, big=0.34, turns=4):
    """Rope laid up in a round, one turn on the other."""
    k.rope_batch.shift = np.zeros(2)
    for i in range(turns):
        k.tint(k.rope_batch, vec(0.30, 0.22, 0.145) * r.uniform(0.75, 1.15), 0.05)
        out, y = big * (1 - 0.05 * i) + r.uniform(-0.015, 0.015), 0.055 * i
        k.lathe(k.rope_batch, f.on(r.uniform(-0.02, 0.02), y, r.uniform(-0.02, 0.02)), [(out, 0.0), (out + 0.028, 0.03), (out, 0.06), (out - 0.05, 0.055)], 12)


def netting(k, f, size, high, seed, rings=6, n=26, gap=0.095):
    """A heap of nets: dark folds that wind out from its middle, and over them the meshes, line by line. Gives the
    place on it of a point in the plan, with how it leans there."""
    dice = np.random.default_rng(seed)
    a0, a1, a2, a3 = dice.uniform(0, 2 * pi, 4)

    def lies(x, z):
        """The height at a place, from -1 to 1 both ways, how light the fold is there, and how far out it lies."""
        a, t = np.arctan2(z, x), np.hypot(x, z)
        t = t / (1 + 0.10 * sin(3 * a + a0) + 0.05 * sin(7 * a + a1))
        fold = 0.5 + 0.5 * sin(6 * a + 4.5 * t + a2 + sin(2 * a + a3))
        return high * max(0.0, 1 - t * t) ** 0.8 * (0.70 + 0.36 * fold * min(1.0, 3 * t)), fold, t

    def on(x, z):
        up = lambda u, v: lies(u, v)[0]
        e = 0.03
        way = f.way(-(up(x + e, z) - up(x - e, z)) / (2 * e * size[0]), 1.0, -(up(x, z + e) - up(x, z - e)) / (2 * e * size[1]))
        return f.at(size[0] * x, up(x, z), size[1] * z), unit(way)

    m = k.dark
    m.shift, m.brush = np.zeros(2), vec(1, 1, 1)
    out = np.linspace(0, 1, rings + 1) ** 0.85

    def corner(i, j):
        a = 2 * pi * j / n
        t = out[i] * (1 + 0.10 * sin(3 * a + a0) + 0.05 * sin(7 * a + a1))
        x, z = t * cos(a), t * sin(a)
        return *on(x, z), colour(vec(0.050, 0.039, 0.025) * (0.45 + 0.95 * lies(x, z)[1]))

    for i in range(rings):
        for j in range(n):
            q = [corner(i, j), corner(i + 1, j), corner(i + 1, j + 1)] + ([corner(i, j + 1)] if i else [])
            m.face([e[0] for e in q], sum(e[1] for e in q), [(0, 0)] * len(q), [e[1] for e in q], [e[2] for e in q])
    # The meshes. Each line goes straight over the plan, and up and down with the folds.
    for turn in (0.62, -0.62):
        way, across = np.array((cos(turn), sin(turn))), np.array((-sin(turn), cos(turn)))
        far_ = max(size) * 1.1
        for c in np.arange(-far_, far_, gap):
            last = None
            for v in np.arange(-far_, far_ + 0.01, 0.115):
                x, z = (way * v + across * (c + 0.012 * sin(9 * v + c * 20))) / size
                here = on(x, z) if lies(x, z)[2] < 1.0 else None
                if here and last:
                    (p, a), (q, b) = last, here
                    wide = unit(np.cross(q - p, a)) * 0.0048
                    dye = colour(vec(0.170, 0.125, 0.078) * (0.45 + 0.75 * lies(x, z)[1]))
                    m.face([p - wide + a * 0.007, p + wide + a * 0.007, q + wide + b * 0.007, q - wide + b * 0.007], a + b, [(0, 0)] * 4, [a, a, b, b], [dye] * 4)
                last = here
    return on


def nets(k, f, r, size=(0.85, 0.62), high=0.27):
    """Nets thrown in a heap to be mended, with the line of corks that winds over them."""
    # As many dice as before, so that all else on the square lies where it lay.
    r.uniform(size=90)
    k.r.uniform(size=36)
    keep, k.r = k.r, np.random.default_rng(6265)
    on = netting(k, f, size, high, 6264)
    path = lambda s: (lambda a, t: on(t * cos(a), t * sin(a)))(0.5 + 4.7 * s, 0.86 - 0.56 * s)
    line = [p + n * 0.022 for p, n in (path(s) for s in np.linspace(0, 1, 23))]
    for a, b in zip(line, line[1:]):
        k.pole(a, b, 0.010, (0.30, 0.22, 0.145), k.rope_batch, 4, 1.0, ends=False, spread=0.04)
    for i in range(9):
        s = 0.03 + 0.115 * i
        (p, up), (q, _) = path(s), path(s + 0.02)
        g = Frame()
        g.y = unit(q - p)
        g.x = unit(np.cross(g.y, up))
        g.z = np.cross(g.x, g.y)
        g.o = p + up * 0.034
        k.dark.brush, k.dark.shift = colour(vec(0.270, 0.170, 0.088) * k.r.uniform(0.75, 1.15)), np.zeros(2)
        k.lathe(k.dark, g, [(0.0, -0.036), (0.045, -0.020), (0.045, 0.020), (0.0, 0.036)], 8)
    k.r = keep
