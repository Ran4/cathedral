"""What the houses have that stand across the street from the places by the city wall.

Each of them has one thing that one remembers, and it goes with what stands by the wall there or with who lives in the
house (features/vertikalitet/M15C_mitt_emot_muren.md). `Street.across` says which house has what:

    {"omb_i0358": ("tiled",)}

All of it hangs `CLEAR` over the street or lies on the front itself, so nothing here stops a body.
"""
from math import cos, pi, sin

import numpy as np

import far
import yard
from frame import OLD
from kit import UP, Side, unit, vec
from square import SACKING, bundle

HEMP = vec(0.30, 0.22, 0.145)
# Tiles that went wrong in the kiln, by firing: pale and soft, orange, red, burnt purple, and brown.
FIRED = [vec(0.330, 0.225, 0.135), vec(0.290, 0.130, 0.062), vec(0.215, 0.085, 0.048), vec(0.085, 0.056, 0.056), vec(0.180, 0.105, 0.070)]
# How much of the wall one row of tiles covers, and how broad a tile is.
COURSE, TILE = 0.29, 0.34
# Shutters that once belonged to other houses.
ODD = [vec(0.105, 0.118, 0.085), vec(0.225, 0.165, 0.088), vec(0.180, 0.078, 0.056), vec(0.160, 0.152, 0.138), vec(0.205, 0.160, 0.112)]
LEAF = [vec(0.052, 0.074, 0.026), vec(0.070, 0.088, 0.034), vec(0.040, 0.060, 0.024), vec(0.095, 0.092, 0.036)]
# Bark ground for the tanners.
BARK = vec(0.190, 0.092, 0.050)
WHITE = [vec(0.36, 0.345, 0.30), vec(0.33, 0.31, 0.26), vec(0.38, 0.365, 0.33)]
CHALK = vec(0.42, 0.41, 0.38)


def plain(albedo):
    """A colour as one for the plain material."""
    return np.minimum(np.asarray(albedo, float) / far.DARK, far.BRIGHT)


def kind(h):
    return h.street.across.get(h.id, (None,))[0]


def windows_of(p, foot, high, sill, apart=4.2, wide=0.74):
    """Windows in twos, as (middle, foot, breadth, height, kind)."""
    count = max(1, round(p.wide / apart))
    return [(p.a + p.wide * (i + 0.5) / count + way * (wide + 0.17) / 2, foot + sill, wide, high, "lattice") for i in range(count) for way in (-1, 1)]


def storey(k, wood, h, p, y, n, out, r):
    """A storey made in its own way, or None where the house has it like all others. Gives what the knees over it have to
    keep clear of."""
    what = kind(h)
    if what == "tiled":
        return tiled(k, wood, h, p, y, n, out, r)
    if what == "odd":
        return odd(k, wood, h, p, y, n, out, r)
    if what == "stuffed" and n == h.levels - 1 and p is h.parts[0]:
        return stuffed(k, wood, h, p, y, n, out, r)
    return None


def framed(wood, h, p, y, n, out, windows, r):
    face = h.side.moved(out)
    wood.studs = []
    wood.framed(face, (p.a, p.b), y, windows, 1.3, joined=True, mid=None, braces=[], base=p.oak, lime=p.lime, seed=int(r.integers(90)))
    p.timbers[n] = (list(wood.studs), [], None)
    h.panes += [(u, f, w, t, out - 0.065, out - 0.065 - 0.15) for u, f, w, t, kind in windows if kind == "lattice"]
    return face, [(u - w / 2, u + w / 2, f, f + t) for u, f, w, t, _ in windows]


def tiled(k, wood, h, p, y, n, out, r):
    """A wall hung with tiles that nobody could sell. Each firing went wrong in a way of its own, and they were nailed
    up as they came, so that the colours lie in patches."""
    foot, head = y
    face = h.side.moved(out)
    # The windows begin and end with a row of tiles.
    windows = windows_of(p, foot, 4 * COURSE, 3 * COURSE)
    if foot + 7 * COURSE > head - 0.2:
        windows = [(u, foot + 2 * COURSE, w, 3 * COURSE, what) for u, _, w, _, what in windows]
    holes = [(u - w / 2 - 0.10, u + w / 2 + 0.10, f, f + t) for u, f, w, t, _ in windows]
    h.panes += [(u, f, w, t, out - 0.065, out - 0.065 - 0.15) for u, f, w, t, _ in windows]
    middles = [(r.uniform(p.a, p.b), r.uniform(foot, head), FIRED[i % len(FIRED)]) for i in range(max(5, round(p.wide * 1.1)))]
    rows = int(np.ceil((head - foot + 0.1) / COURSE))
    for j in range(rows):
        low, high = foot - 0.06 + COURSE * j, min(foot - 0.06 + COURSE * (j + 1), head + 0.04)
        gone = sorted((a, b) for a, b, lo, hi in holes if lo - 0.01 < (low + high) / 2 + 0.06 < hi)
        ends, at = [], p.a
        for a, b in gone:
            if a > at:
                ends.append((at, a))
            at = max(at, b)
        ends.append((at, p.b))
        for a, b in ends:
            wood.dark(face, (a, b), (low, high), -0.05)
            count = max(1, round((b - a) / TILE))
            shift = 0.5 * (j % 2)
            cuts = [a, *(a + (b - a) * (i + shift) / count for i in range(count + 1) if 0.02 < (i + shift) / count < 0.98), b]
            for x, to in zip(cuts, cuts[1:]):
                mid = (x + to) / 2 + r.uniform(-0.3, 0.3), low + r.uniform(-0.2, 0.4)
                tone = min(middles, key=lambda q: (q[0] - mid[0]) ** 2 + 1.6 * (q[1] - mid[1]) ** 2)[2] * r.uniform(0.80, 1.18)
                # One in twenty is so bent that it stands out from the rest.
                bent = r.uniform(0.02, 0.05) if r.random() < 0.05 else 0.0
                lean = r.uniform(-0.012, 0.012)
                q = [face.at(x + 0.004, low + lean, 0.030 + bent), face.at(to - 0.004, low - lean, 0.030), face.at(to - 0.004, high + 0.02, -0.02), face.at(x + 0.004, high + 0.02, -0.02)]
                k.dark.brush = plain(tone)
                k.dark.face(q, h.side.out + UP * 0.15, [(0, 0)] * 4)
                k.dark.brush = plain(tone * 0.42)
                k.dark.quad(q[0], q[1], face.at(to - 0.004, low - lean, -0.03), face.at(x + 0.004, low + lean, -0.03), normal=-UP)
    for u, f, w, t, what in windows:
        wood.window(face, u, f, w, t, what, p.oak)
    for u in sorted({round(v, 3) for a, b, *_ in holes for v in (a + 0.05, b - 0.05)}):
        wood.stud(face, u, (windows[0][1] - 0.06, windows[0][1] + windows[0][3] + 0.06), 0.11, 0.12, p.oak * 1.1, 0.02)
    for a, b in zip(holes[::2], holes[1::2]):
        for v, high in ((a[2] - 0.05, 0.12), (a[3] + 0.05, 0.13)):
            wood.rail(face, (a[0] - 0.05, b[1] + 0.05), v, high, 0.15, p.oak * 1.2, 0.03)
    p.clad = getattr(p, "clad", {}) | {n: sum(q[2] for q in middles) / len(middles) * 0.9}
    return [(a, b, lo, hi) for a, b, lo, hi in holes]


def odd(k, wood, h, p, y, n, out, r):
    """Shut for good, with whatever shutters could be had: none is the size of its window, and boards make up the rest."""
    foot, head = y
    count = max(1, round(p.wide / 3.0))
    windows = []
    for i in range(count):
        w = r.uniform(0.85, 1.35)
        high = min(r.uniform(1.1, 1.5), head - foot - 1.0)
        windows.append((p.a + p.wide * (i + 0.5) / count + r.uniform(-0.15, 0.15), foot + r.uniform(0.5, 0.72), w, high, "open"))
    face, holes = framed(wood, h, p, y, n, out, windows, r)
    order = r.permutation(len(ODD))
    for i, (u, f, w, t, _) in enumerate(windows):
        way = 1 if r.random() < 0.5 else -1
        # The first leaf is too small, too tall, or hangs askew.
        wide, tall = w * r.uniform(0.66, 1.0), t * r.uniform(0.94, 1.20)
        tilt = r.uniform(-4.0, 4.0)
        g = face.frame(u - way * (w - wide) / 2, f + r.uniform(-0.05, 0.02), 0.055).on(roll=tilt)
        dye = ODD[order[(i + n) % len(ODD)]]
        boards = max(2, round(wide / 0.24))
        for b in range(boards):
            k.dark.brush = plain(dye * r.uniform(0.80, 1.15))
            x0, x1 = -wide / 2 + wide * b / boards + 0.004, -wide / 2 + wide * (b + 1) / boards - 0.004
            k.dark.face([g.at(x, v, 0.0) for x, v in ((x0, 0), (x1, 0), (x1, tall), (x0, tall))], h.side.out, [(0, 0)] * 4)
        for v in (0.18, 0.78):
            k.plain(k.dark, g, (-wide / 2 + 0.03, wide / 2 - 0.03), (tall * v, tall * v + 0.09), (0.0, 0.03), plain(dye * 0.75), skip="b", spread=0)
        # And raw boards over what it leaves open.
        rest = w - wide
        if rest > 0.12:
            a = u + way * (w / 2 - rest) - 0.04 * way
            b = u + way * (w / 2 + 0.10)
            for v in np.arange(f - 0.04, f + t, 0.235):
                k.tint(k.oak, OLD * r.uniform(0.62, 0.95), 0.12)
                lean = r.uniform(-0.03, 0.03)
                q = sorted((a, b))
                ring = [(q[0], v - lean), (q[1], v + lean), (q[1], v + lean + 0.20), (q[0], v - lean + 0.20)]
                k.oak.face([face.at(*e, 0.085) for e in ring], h.side.out, [(e[1], e[0]) for e in ring])
    return holes


def stuffed(k, wood, h, p, y, n, out, r):
    """The house that is too full: a hatch that nobody can shut, with bales that swell out of it and a rope to hold them."""
    foot, head = y
    c, w, sill, high = p.mid, 2.1, 0.32, min(1.95, head - foot - 0.55)
    windows = [(c, foot + sill, w, high, "open")]
    for u in (p.a + 0.95, p.b - 0.95):
        if abs(u - c) > w / 2 + 0.75:
            windows.append((u, foot + 0.8, 0.72, min(1.15, high - 0.5), "lattice"))
    face, holes = framed(wood, h, p, y, n, out, windows, r)
    floor, across, up = foot + sill + 0.02, (w - 0.06) / 3, high / 3.05
    for j in range(3):
        for i in range(3):
            if (i, j) == (2, 1):
                continue
            size = (across * r.uniform(1.02, 1.12), up * r.uniform(1.04, 1.14), 0.72)
            g = face.frame(c - w / 2 + 0.03 + across * (i + 0.5), floor + up * j, r.uniform(-0.06, 0.20)).on(turn=r.uniform(-7, 7), roll=r.uniform(-4, 4))
            bundle(k, g, size, SACKING * r.uniform(0.7, 1.75), int(r.integers(900)), cords=(1, 1), n=2, soft=0.16)
    # A keg has found a place on its side, with its end to the street.
    g = face.frame(c - w / 2 + 0.03 + across * 2.5, floor + up * 1.5, 0.30).on(pitch=90)
    k.tint(k.oak, OLD * 1.05, 0.05)
    k.lathe(k.oak, g, [(0.0, -0.02), (0.21, -0.02), (0.26, 0.0), (0.30, 0.3), (0.30, 0.6)], n=10)
    for v, lean in ((0.36, 0.05), (0.70, -0.06)):
        at = lambda t: face.at(c - w / 2 - 0.12 + (w + 0.24) * t, foot + sill + high * v + lean * (2 * t - 1), 0.06 + 0.60 * sin(pi * t) ** 0.4)
        k.rope([at(t) for t in np.linspace(0, 1, 8)], 0.026, base=HEMP, n=4)
    h.full = (c, w, foot + sill, high, out)
    return holes


def blind_bay(k, wood, face, c, half, deep, foot, head, p, h, r):
    """A bay with boards in front and a window in each cheek: from it one sees along the street, both ways, and is not seen."""
    low, top = foot + 0.05, head - 0.50
    wood.jetty(face, (c - half, c + half), low - 0.16, deep, 0.9, base=p.oak, high=0.16, knees=False)
    box = face.moved(deep)
    out = float((box.o - h.side.o) @ h.side.out)
    h.bay.append((c, half, deep, low - 0.16, head, out - deep, p.lime, p.oak, p.tiles * 0.9))
    wood.boards(box, (c - half, c + half), (low - 0.12, top), [], p.oak * 1.25)
    for u in (c - half + 0.07, c + half - 0.07):
        wood.stud(box, u, (low - 0.1, top), 0.14, 0.14, p.oak, 0.02)
    for v in (low - 0.02, top - 0.06):
        wood.rail(box, (c - half, c + half), v, 0.16, 0.16, p.oak, 0.03)
    wide, sill, high = 0.62, low + 0.62, max(0.7, top - low - 0.95)
    for e, way in ((c - half, -1), (c + half, 1)):
        end = Side(face.at(e, 0, 0), face.out, face.along * way)
        wood.framed(end, (0, deep), (low, top), [(deep / 2, sill, wide, high, "lattice")], 1.2, base=p.oak, lime=p.lime, seed=int(r.integers(90)))
        # The game glazes what looks to the street alone, so these have a dull pane of their own.
        wood.dark(end, (deep / 2 - wide / 2, deep / 2 + wide / 2), (sill, sill + high), -0.05, vec(0.05, 0.05, 0.052) / vec(0.08, 0.07, 0.06))
    e = half + 0.2
    wood.slope(face.at(c - e, top - 0.06, deep + 0.26), face.at(c + e, top - 0.06, deep + 0.26), face.at(c + e, top + 0.5, 0), face.at(c - e, top + 0.5, 0), sag=0.02, step=2.0, rolls=h.street.rolls, base=p.tiles, seed=int(r.integers(90)), verge="lr")


def firewood(k, h, p, y, out, posts, r):
    """Split wood from the rail to the beam, dry for the next firing. One has begun to take of it at one end."""
    s, (foot, head) = h.side, y
    d, low, step, up = out - 0.17, foot + 0.24, 0.215, 0.185
    begun = len(posts) - 3
    for i, (a, b) in enumerate(zip(posts, posts[1:])):
        full = head - 0.30
        k.dark.brush = plain((0.030, 0.022, 0.016))
        k.dark.quad(s.at(a, low, d - 0.05), s.at(b, low, d - 0.05), s.at(b, full, d - 0.05), s.at(a, full, d - 0.05), normal=s.out)
        for j in range(int((full - low) / up)):
            n = int((b - a - 0.06) / step)
            for q in range(n):
                t = (q + 0.5) / n
                if i == begun and low + up * j > low + (full - low) * (0.12 + 0.75 * t):
                    continue
                c, v = a + 0.03 + (b - a - 0.06) * t + (0.5 - j % 2) * step * 0.4, low + up * (j + 0.5)
                size, turn = r.uniform(0.088, 0.112), r.uniform(0, 2 * pi)
                if v < foot + 0.80 and r.random() < 0.55:
                    # Behind the boards of the rail one sees no more than a few.
                    continue
                # A log split in four has a round back and two flat sides.
                ring = [(cos(turn + e) * size * m, sin(turn + e) * size * m) for e, m in ((0.0, 1.0), (1.1, 1.05), (2.2, 1.0), (4.2, 0.92))]
                k.dark.brush = plain(vec(0.345, 0.255, 0.155) * r.uniform(0.60, 1.15))
                far_out = d + r.uniform(-0.03, 0.03)
                k.dark.face([s.at(c + x, v + z, far_out) for x, z in ring], s.out, [(0, 0)] * 4)
    h.wood = getattr(h, "wood", []) + [(p.a, p.b, foot + 0.95, head - 0.30, d)]


def buckets(k, f, r):
    """The pails of the masons on one rope, empty and grey with old lime."""
    for i in range(9):
        a, y = 2.4 * i, 0.06 + 0.46 * (i // 3)
        at = f.on(0.34 * cos(a), y, 0.34 * sin(a), turn=r.uniform(0, 360), pitch=r.uniform(-16, 16), roll=r.uniform(-16, 16))
        limed = r.random() < 0.6
        k.dark.brush = plain(vec(0.30, 0.285, 0.25) * r.uniform(0.7, 1.0) if limed else vec(0.120, 0.085, 0.052) * r.uniform(0.8, 1.2))
        k.lathe(k.dark, at, [(0.0, 0.0), (0.135, 0.0), (0.192, 0.37), (0.170, 0.37), (0.13, 0.06)], n=9)
        k.dark.brush = plain((0.030, 0.029, 0.028))
        k.lathe(k.dark, at, [(0.174, 0.22), (0.182, 0.27)], n=9)
        k.rope([at.at(-0.18, 0.36, 0), f.at(0, y + 0.64, 0), at.at(0.18, 0.36, 0)], 0.010, base=HEMP, n=3)


def sacks(k, f, tone, r):
    """Two sacks tied together by their necks."""
    for way in (-1, 1):
        g = f.on(way * 0.24, 0.02, 0, turn=r.uniform(-20, 20), roll=way * 9)
        k.sack.brush, k.sack.shift = tone * r.uniform(0.9, 1.1), r.uniform(0, 1, 2)
        k.lathe(k.sack, g, [(0.0, 0.0), (0.18, 0.02), (0.26, 0.20), (0.25, 0.48), (0.15, 0.72), (0.05, 0.80), (0.09, 0.90), (0.0, 0.88)], n=9)


def pole_of(h, where, up, n=None):
    """The storey that a pole goes out from: where along the house, how high and from how far out."""
    u = where * h.wide
    p = next((p for p in h.parts if p.a <= u <= p.b), h.parts[0])
    n = n or min(p.feet)
    return u, p.feet[n] + up, p.outs[n]


def coats(k, h, clear, r, where):
    """Three quilted coats with a pole through their sleeves, as if three men stood there in a row."""
    s = h.side
    u, y, d = pole_of(h, where, 1.95)
    if y - 1.0 < clear:
        return False
    k.pole(s.at(u, y - 0.04, d - 0.1), s.at(u, y + 0.10, d + 3.35), 0.030, OLD * 0.55, n=5)
    for i, dye in enumerate((vec(0.215, 0.185, 0.130), vec(0.120, 0.128, 0.120), vec(0.185, 0.140, 0.085))):
        f = s.frame(u, y + 0.03 * i, d + 0.66 + 1.03 * i).on(turn=90 + r.uniform(-4, 4))
        n, rows = 16, ((0.13, 0.17, 0.09), (0.05, 0.25, 0.12), (-0.38, 0.235, 0.125), (-0.90, 0.30, 0.155))
        at = lambda a, row: f.at(row[1] * cos(2 * pi * a / n), row[0], row[2] * sin(2 * pi * a / n))
        for a in range(n):
            way = f.at(cos(2 * pi * (a + 0.5) / n), 0, sin(2 * pi * (a + 0.5) / n)) - f.o
            for one, two in zip(rows[1:], rows):
                # Every second seam is a fold in the shade.
                tone = dye * (0.72 if a % 2 else 1.06)
                if i == 1 and 2 <= a <= 5 and one[0] < -0.5:
                    tone = vec(0.190, 0.085, 0.055) * (0.8 if a % 2 else 1.0)
                k.cloth.brush, k.cloth.shift = tone / yard.CANVAS, np.zeros(2)
                k.cloth.face([at(a, one), at(a + 1, one), at(a + 1, two), at(a, two)], way, [(0.1 * a, 0), (0.1 * a + 0.1, 0), (0.1 * a + 0.1, 0.4), (0.1 * a, 0.4)])
        for row, way in ((rows[-1], -UP), (rows[0], UP)):
            k.dark.brush = plain((0.022, 0.020, 0.018))
            k.dark.face([at(a, row) for a in range(n)], way, [(0, 0)] * n)
        for way in (-1, 1):
            k.pole(f.at(way * 0.20, 0.0, 0), f.at(way * 0.485, 0.0, 0), 0.098, dye * 0.95 / yard.CANVAS, k.cloth, 7, 0.86)
    h.flown = [(u, y - 0.95, y + 0.12, d + 0.4, d + 3.0, vec(0.17, 0.15, 0.11))]
    return True


def sheets(k, h, clear, r, *poles):
    """Sheets on poles straight out of the windows. Each pole is where along the house, and from which storey."""
    from lane import sheet

    s, h.flown = h.side, []
    for where, n, long in poles:
        u, y, d = pole_of(h, where, 2.05, n)
        k.pole(s.at(u, y - 0.05, d - 0.1), s.at(u, y + 0.16, d + long + 0.35), 0.030, OLD * 0.55, n=5)
        line = lambda t: s.at(u, y - 0.02 + 0.14 * t, d + 0.18 + long * t)
        t = 0.0
        while t < 0.9:
            wide = min(r.uniform(1.25, 1.75) / long, 1.0 - t)
            deep = min(r.uniform(1.55, 1.95), y - clear - 0.06)
            if wide * long > 0.5 and deep > 0.8:
                sheet(k, line, (t, t + wide), deep, WHITE[int(r.integers(3))] * r.uniform(0.92, 1.05), r)
                h.flown.append((u, y - deep, y, d + 0.18 + long * t, d + 0.18 + long * (t + wide), WHITE[1]))
            t += wide + r.uniform(0.08, 0.16) / long
    return bool(h.flown)


def leaf(k, p, way, size, r):
    x = unit(np.cross(way, UP + way * 0.1 + vec(*r.uniform(-0.6, 0.6, 3)))) * size * 0.5
    y = unit(np.cross(x, way) + way * r.uniform(-0.35, 0.35)) * size * 0.62
    k.dark.brush = plain(LEAF[int(r.integers(len(LEAF)))] * r.uniform(0.65, 1.25))
    return [p - y, p + x - y * 0.1, p + y, p - x - y * 0.1]


def bush(k, h, clear, r, where):
    """The bush of a house that sells ale, on a pole so long that one sees it from both ends of the street."""
    s = h.side
    u, y, d = pole_of(h, where, 1.15)
    root, tip = s.at(u, y, d - 0.1), s.at(u, y + 0.75, d + 3.1)
    k.pole(root, tip, 0.060, OLD * 0.5, n=6, thin=0.7)
    k.rope([s.at(u, y + 1.45, d + 0.04), root + (tip - root) * 0.7], 0.015, base=HEMP, n=4)
    middle = root + (tip - root) * 0.94 - UP * 0.62
    for _ in range(120):
        way = unit(r.normal(size=3))
        ring = leaf(k, middle + way * vec(0.42, 0.50, 0.42) * r.uniform(0.6, 1.0), way, r.uniform(0.17, 0.26), r)
        for e in (1, -1):
            k.dark.face(ring, way * e, [(0, 0)] * 4)
    k.pole(middle + UP * 0.35, middle + UP * 0.66, 0.030, HEMP, k.rope_batch, 5, 1.0)
    h.flown = [(u, middle[1] - s.o[1] - 0.45, middle[1] - s.o[1] + 0.45, d + 2.45, d + 3.35, LEAF[1])]
    return True


def green(k, h, r, end):
    """Bines on strings from the first beam up to the gable, as if the garden across the street had come over. They are
    thickest at one end of the house and leave its windows free."""
    s, h.leaves = h.side, []
    for p in h.parts:
        first = min(p.feet)
        out, low = p.outs[first] + 0.05, p.feet[first] + 0.05
        count = int(p.wide / 0.42)
        for i in range(count):
            u = p.a + 0.2 + (p.wide - 0.4) * (i + 0.5) / count
            near = 1 - abs(u - end * h.half) / (2 * h.half)
            top = h.eave - 0.05 + (h.rise * max(0.0, 1 - abs(u - p.mid) / (p.wide / 2)) * 0.8 if not h.across else -0.3)
            top = low + (top - low) * min(1.0, near * 1.25) * r.uniform(0.75, 1.0)
            k.pole(s.at(u, low, out), s.at(u + r.uniform(-0.1, 0.1), top, out + 0.03), 0.009, HEMP * 0.8, k.dark, 3, 1.0, ends=False)
            y = low
            while y < top:
                y += r.uniform(0.10, 0.17) / max(0.35, near)
                x = u + r.normal() * 0.13
                if any(abs(x - c) < w / 2 + 0.04 and f - 0.04 < y < f + t + 0.02 for c, f, w, t, *_ in h.panes):
                    continue
                # Over the eaves they lie on the gable, which stands a little farther out.
                away = max(out, p.front + 0.05) if y > h.eave - 0.2 and not h.across else out
                way = unit(s.out + s.along * r.uniform(-0.6, 0.6) + UP * r.uniform(-0.2, 0.7))
                k.dark.face(leaf(k, s.at(x, y, away + r.uniform(0.02, 0.13)), way, r.uniform(0.20, 0.32), r), way, [(0, 0)] * 4)
            if near > 0.35:
                h.leaves.append((u, low, top, out))


# The great window as ten children have it: rings, and how many spokes. And the last one has drawn a cat.
def drawings(k, h, clear, r):
    s, p = h.side, max(h.parts, key=lambda p: p.wide)
    first = min(p.feet)
    d, top = p.outs[first] + 0.16, p.feet[first] + 0.30
    size = min(0.68, top - clear - 0.05)
    if size < 0.45:
        return False
    count = min(10, int((p.wide - 0.3) / (size + 0.10)))
    start = p.mid - (count - 1) / 2 * (size + 0.10)
    k.pole(s.at(start - size * 0.7, top, d), s.at(start + (count - 1) * (size + 0.10) + size * 0.7, top, d), 0.028, OLD * 0.5, n=5)
    for u in (start - size * 0.6, start + (count - 1) * (size + 0.10) + size * 0.6):
        k.beam(s.at(u, top - 0.02, d - 0.18), s.at(u, top - 0.02, d + 0.05), 0.07, 0.07, OLD * 0.45, chip=0)
    for i in range(count):
        f = s.frame(start + i * (size + 0.10), top - 0.05, d).on(roll=r.uniform(-3, 3), turn=r.uniform(-4, 4))
        w = size / 2
        k.plain(k.oak, f, (-w, w), (-size, 0), (-0.022, 0.0), OLD * r.uniform(0.20, 0.30), spread=0.05)
        for way in (-1, 1):
            k.rope([f.at(way * w * 0.7, -0.02, 0), f.at(way * w * 0.7, 0.07, 0)], 0.008, base=HEMP, n=3)
        k.dark.brush = plain(CHALK * r.uniform(0.75, 1.0))

        def stroke(a, b, thick=0.022):
            a, b = np.array(a, float), np.array(b, float)
            across = np.array((-(b - a)[1], (b - a)[0])) / max(1e-6, np.hypot(*(b - a))) * thick / 2
            k.dark.face([f.at(*(q * size), 0.006) for q in (a - across, b - across, b + across, a + across)], s.out, [(0, 0)] * 4)

        def loop(c, wide, high, n=12, wobble=0.0):
            ring = [(c[0] + wide * cos(2 * pi * e / n) * (1 + r.uniform(-wobble, wobble)), c[1] + high * sin(2 * pi * e / n) * (1 + r.uniform(-wobble, wobble))) for e in range(n)]
            for a, b in zip(ring, ring[1:] + ring[:1]):
                stroke(a, b, 0.045)

        if i == count - 1:
            loop((-0.04, -0.60), 0.24, 0.17, 10)
            loop((0.22, -0.36), 0.13, 0.12, 8)
            for a, b in (((0.12, -0.28), (0.13, -0.15)), ((0.13, -0.15), (0.22, -0.25)), ((0.24, -0.25), (0.33, -0.15)), ((0.33, -0.15), (0.33, -0.29)), ((-0.26, -0.55), (-0.38, -0.36)), ((-0.38, -0.36), (-0.32, -0.24)), ((-0.16, -0.75), (-0.17, -0.90)), ((0.08, -0.76), (0.09, -0.90))):
                stroke(a, b, 0.045)
            continue
        c, wobble = (r.uniform(-0.05, 0.05), -0.5 + r.uniform(-0.04, 0.04)), r.uniform(0.01, 0.10)
        wide = r.uniform(0.32, 0.41)
        loop(c, wide, wide * r.uniform(0.88, 1.05), 12, wobble)
        loop(c, wide * 0.36, wide * 0.36, 8, wobble)
        spokes = int(r.integers(6, 11))
        for e in range(spokes):
            a = 2 * pi * e / spokes + r.uniform(-0.12, 0.12)
            stroke((c[0] + wide * 0.36 * cos(a), c[1] + wide * 0.36 * sin(a)), (c[0] + wide * cos(a), c[1] + wide * sin(a)), 0.040)
    h.drawn = (start - size / 2, start + (count - 1) * (size + 0.10) + size / 2, top - size, top - 0.05, d)
    return True


def trap(k, h, clear, r, where):
    """A trapdoor in the floor over the street, with a full sack halfway through it. And a ledge of stone under the storey,
    that no rat gets past."""
    s = h.side
    u, foot, out = pole_of(h, where, 0.0)
    p = next((p for p in h.parts if p.a <= u <= p.b), h.parts[0])
    ledge = foot - 0.30
    for a, b in ((p.a, u - 0.62), (u + 0.62, p.b)):
        if b - a > 0.3:
            k.plain(k.cut, s.frame(0, ledge, 0), (a, b), (-0.10, 0.05), (0.0, 0.15), vec(0.86, 0.72, 0.55) * 0.8, skip="b")
    half, near, off = 0.48, max(0.16, out / 2 - 0.42), min(out - 0.10, out / 2 + 0.46)
    mid = (near + off) / 2
    k.dark.brush = plain((0.012, 0.010, 0.009))
    k.dark.quad(s.at(u - half, foot - 0.012, near), s.at(u + half, foot - 0.012, near), s.at(u + half, foot - 0.012, off), s.at(u - half, foot - 0.012, off), normal=-UP)
    for a, b in (((u - half, near), (u + half, near)), ((u - half, off), (u + half, off)), ((u - half, near), (u - half, off)), ((u + half, near), (u + half, off))):
        k.beam(s.at(a[0], foot - 0.03, a[1]), s.at(b[0], foot - 0.03, b[1]), 0.09, 0.09, OLD * 0.6, chip=0)
    # The leaf hangs down against the wall side of the hole.
    down = min(0.42, foot - clear - 0.08)
    k.plain(k.oak, s.frame(u, foot - 0.05, near), (-half + 0.03, half - 0.03), (-down, 0.0), (-0.05, -0.01), OLD * 0.55, skip="")
    low = max(clear + 0.03, foot - 0.46)
    g = s.frame(u, low, mid)
    k.sack.brush, k.sack.shift = SACKING * 1.55, r.uniform(0, 1, 2)
    k.lathe(k.sack, g, [(0.0, 0.0), (0.22, 0.02), (0.31, 0.18), (0.32, max(0.3, foot - low + 0.06))], n=11)
    h.trap = (u, low, foot, mid)
    return foot - low > 0.2


def stain(k, h, r):
    """The dust of the bark mill has dyed the front. It is deepest low down and where it has run from the sills, and beside
    a window the wall is pale where the shutter always stands open."""
    s = h.side
    for name, share in (("plaster", 1.0), ("oak", 0.30)):
        b = k.batches[name]
        for i, (point, colour) in enumerate(zip(b.p, b.c)):
            v = point - s.o
            u, y, d = float(v @ s.along), float(v[1]), float(v @ s.out)
            if y > h.eave + 0.1:
                continue
            foot = min(p.feet[min(p.feet)] for p in h.parts)
            deep = 0.38 + 0.50 * max(0.0, min(1.0, 1 - (y - foot) / (h.eave - foot))) + 0.10 * sin(2.1 * u) * sin(1.3 * u + 1.0)
            if any(abs(u - c) < w / 2 + 0.25 and y < f + 0.1 for c, f, w, *_ in h.panes):
                deep += 0.22
            share_ = min(0.95, max(0.0, deep)) * share
            mean = vec(0.378, 0.306, 0.182) if name == "plaster" else vec(0.26, 0.19, 0.12)
            b.c[i] = np.asarray(colour, float)[:3] * (1 - share_) + BARK / mean * share_
    h.stained = True


def hang(k, h, clear, r):
    """What goes on when the front is made. Gives whether there was room for it."""
    what, *more = h.street.across[h.id]
    if what in HUNG:
        return HUNG[what](k, h, clear, r, *more)
    if what == "stained":
        stain(k, h, r)
    return True


def tavern(k, h, clear, r, where=None, end=1):
    green(k, h, r, end)
    return where is None or bush(k, h, clear, r, where)


HUNG = dict(coats=coats, sheets=sheets, tavern=tavern, drawings=drawings, trap=trap)


def afar(k, h):
    """The same from far away, on the simple front."""
    s = h.side
    for a, b, low, high, d in getattr(h, "wood", ()):
        far.flat(k.dark, s, (a, b), (low, high), d, plain((0.190, 0.140, 0.085)))
    for u, low, high, near, off, dye in getattr(h, "flown", ()):
        k.dark.brush = plain(dye * 0.85)
        ring = [s.at(u, low, near), s.at(u, low, off), s.at(u, high, off), s.at(u, high, near)]
        for way in (1, -1):
            k.dark.quad(*ring, normal=s.along * way)
    leaves = getattr(h, "leaves", ())
    for u, low, high, out in leaves[::2]:
        far.flat(k.dark, s, (u - 0.36, u + 0.36), (low, high), out + 0.05, plain(LEAF[0] * 0.95))
    if hasattr(h, "full"):
        c, w, foot, high, out = h.full
        k.plain(k.dark, s.frame(c, foot, out), (-w / 2, w / 2), (0, high), (-0.05, 0.35), plain((0.200, 0.160, 0.105)), skip="b", spread=0)
    if hasattr(h, "drawn"):
        a, b, low, high, d = h.drawn
        far.flat(k.dark, s, (a, b), (low, high), d, plain((0.105, 0.095, 0.080)))
    if hasattr(h, "trap"):
        u, low, foot, d = h.trap
        k.plain(k.dark, s.frame(u, low, d), (-0.3, 0.3), (0, foot - low), (-0.3, 0.3), plain((0.260, 0.215, 0.145)), skip="u", spread=0)
    if hasattr(h, "stained"):
        for name in ("plaster",):
            b = k.batches[name]
            b.c = [np.asarray(c, float)[:3] * 0.35 + BARK / vec(0.378, 0.306, 0.182) * 0.62 for c in b.c]
