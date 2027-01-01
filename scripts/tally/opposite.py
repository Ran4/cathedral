"""What the houses have that stand across the street from the places by the city wall.

Each of them has one thing that one remembers, and it goes with what stands by the wall there or with who lives in the
house (features/implemented/vertikalitet/M15C_mitt_emot_muren.md). `Street.across` says which house has what:

    {"omb_i0358": ("tiled",)}

All of it hangs `CLEAR` over the street or lies on the front itself, so nothing here stops a body.
"""
from math import cos, pi, sin

import numpy as np

import far
import yard
from approach import hook
from frame import OLD, Carpenter
from kit import UP, Side, unit, vec
from square import SACKING, bundle

HEMP = vec(0.30, 0.22, 0.145)
# Tiles that went wrong in the kiln, by firing: pale and soft, orange, red, burnt purple, and brown.
FIRED = [vec(0.330, 0.225, 0.135), vec(0.290, 0.130, 0.062), vec(0.215, 0.085, 0.048), vec(0.085, 0.056, 0.056), vec(0.180, 0.105, 0.070)]
# How much of the wall one row of tiles covers, and how broad a tile is.
COURSE, TILE = 0.29, 0.34
# Shutters that once belonged to other houses, each with the paint it had there: ochre, limewash, woad, bare oak, silver with age and tarred. No red
# and no green, for the boat in the south has those (`wallfoot_south.py`).
ODD = [vec(0.330, 0.215, 0.075), vec(0.380, 0.355, 0.300), vec(0.110, 0.155, 0.200), vec(0.235, 0.165, 0.100), vec(0.205, 0.200, 0.190), vec(0.085, 0.064, 0.050)]
LEAF = [vec(0.052, 0.074, 0.026), vec(0.070, 0.088, 0.034), vec(0.040, 0.060, 0.024), vec(0.095, 0.092, 0.036)]
# Bark ground for the tanners.
BARK = vec(0.255, 0.072, 0.033)
# Cloth full of it is duller.
DUSTY = vec(0.195, 0.067, 0.037)
WHITE = [vec(0.36, 0.345, 0.30), vec(0.33, 0.31, 0.26), vec(0.38, 0.365, 0.33)]
CHALK = vec(0.42, 0.41, 0.38)
# Red ochre in oil, on the boards of the freight broker's bay.
RED_BAY = vec(0.255, 0.100, 0.065)


def plain(albedo):
    """A colour as one for the plain material."""
    return np.minimum(np.asarray(albedo, float) / far.DARK, far.BRIGHT)


# What hangs in the hoist, from far away: its colour there, measured against the near form, and how much of its box it fills.
LOADS = dict(sacks=(plain((0.182, 0.115, 0.060)), 1.0), bark=(plain((0.150, 0.058, 0.040)), 1.0), buckets=(plain((0.088, 0.076, 0.062)), 0.66))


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
    return OWN_STOREYS[what](k, wood, h, p, y, n, out, r) if what in OWN_STOREYS else None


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
    behind = []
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
            under = next((q for q in behind if q[:2] == [a, b] and abs(q[3] - low) < 0.001), None)
            if under:
                under[3] = high
            else:
                behind.append([a, b, low, high])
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
    # What shows between the tiles is one black sheet. The game takes a strip as high as a joist for the boards over the shops, and gives it their brown.
    for a, b, low, high in behind:
        parts = 2 if 0.18 < high - low < 0.32 else 1
        for i in range(parts):
            wood.dark(face, (a, b), (low + (high - low) * i / parts, low + (high - low) * (i + 1) / parts), -0.05)
    for u, f, w, t, what in windows:
        wood.window(face, u, f, w, t, what, p.oak)
    for u in sorted({round(v, 3) for a, b, *_ in holes for v in (a + 0.05, b - 0.05)}):
        wood.stud(face, u, (windows[0][1] - 0.06, windows[0][1] + windows[0][3] + 0.06), 0.11, 0.12, p.oak * 1.1, 0.02)
    for a, b in zip(holes[::2], holes[1::2]):
        for v, high in ((a[2] - 0.05, 0.12), (a[3] + 0.05, 0.13)):
            wood.rail(face, (a[0] - 0.05, b[1] + 0.05), v, high, 0.15, p.oak * 1.2, 0.03)
    # From far away the patches of a firing are still there, but not the rows.
    patches, count, high = [], max(4, round(p.wide / 1.25)), (head - foot) / 3
    for j in range(3):
        for i in range(count):
            a, b, low = p.a + p.wide * i / count, p.a + p.wide * (i + 1) / count, foot + high * j
            tone = min(middles, key=lambda q: (q[0] - (a + b) / 2) ** 2 + 1.6 * (q[1] - low - high / 2) ** 2)[2] * 0.56
            if patches and patches[-1][2] == low and np.array_equal(patches[-1][4], tone):
                patches[-1][1] = b
            else:
                patches.append([a, b, low, low + high, tone])
    p.clad = getattr(p, "clad", {}) | {n: patches}
    return [(a, b, lo, hi) for a, b, lo, hi in holes]


def odd(k, wood, h, p, y, n, out, r):
    """Shut for good, with whatever shutters could be had. None is made for its window: one hangs over the wall on both sides, one is too short,
    and raw boards make up the rest. They hang before the frame, so that one sees their paint from across the street."""
    foot, head = y
    count = max(1, round(p.wide / 3.0))
    windows = []
    for i in range(count):
        w = r.uniform(0.95, 1.30)
        high = min(r.uniform(1.1, 1.4), head - foot - 1.05)
        windows.append((p.a + p.wide * (i + 0.5) / count + r.uniform(-0.15, 0.15), foot + r.uniform(0.55, 0.72), w, high, "open"))
    face, holes = framed(wood, h, p, y, n, out, windows, r)
    order = r.permutation(len(ODD))
    h.shut = getattr(h, "shut", [])
    for i, (u, f, w, t, _) in enumerate(windows):
        way = 1 if r.random() < 0.5 else -1
        dye = ODD[order[(i + 2 * n) % len(ODD)]]
        # Every third is broader than its window, and the others leave a part of it to the boards.
        broad = (i + n) % 3 == 0
        wide = w * r.uniform(1.25, 1.45) if broad else w * r.uniform(0.70, 0.86)
        tall = min(t * (r.uniform(1.0, 1.12) if broad else r.uniform(1.12, 1.32)), head - f - 0.22)
        c = u if broad else u - way * (w - wide) / 2
        # It hangs askew, but no corner of it comes over the beams.
        g = face.frame(c, f - 0.06, 0.135).on(roll=r.uniform(-3.5, 3.5))
        near = lambda q: [e + h.side.out * 0.30 for e in q]
        h.shut.append((c, wide, f - 0.06, tall, out + 0.135, dye))
        # What is behind it is dark, also where the boards do not meet.
        k.dark.brush = plain((0.020, 0.017, 0.014))
        k.dark.quad(*(face.at(a, v, 0.02) for a, v in ((u - w / 2, f), (u + w / 2, f), (u + w / 2, f + t), (u - w / 2, f + t))), normal=h.side.out)
        boards = max(3, round(wide / 0.24))
        for b in range(boards):
            x0, x1 = -wide / 2 + wide * b / boards + 0.005, -wide / 2 + wide * (b + 1) / boards - 0.005
            low, top = r.uniform(-0.03, 0.02), tall + r.uniform(-0.03, 0.03)
            # The paint has gone where the rain runs.
            tones = [r.uniform(0.62, 0.80)] * 2 + [r.uniform(0.95, 1.12)] * 2
            k.dark.brush = np.minimum(plain(dye * r.uniform(0.86, 1.10)), 3.55)
            q = [g.at(x, v, 0.0) for x, v in ((x0, low), (x1, low), (x1, top), (x0, top))]
            k.dark.face(q, h.side.out, [(0, 0)] * 4, tones=tones, probes=near(q))
        # Its edges, for it stands out from the wall.
        k.dark.brush = plain(dye * 0.45)
        for (x0, v0), (x1, v1), to in (((-1, 0), (-1, 1), (-1, 0)), ((1, 0), (1, 1), (1, 0)), ((-1, 1), (1, 1), (0, 1)), ((-1, 0), (1, 0), (0, -1))):
            a, b = (x0 * wide / 2, v0 * tall), (x1 * wide / 2, v1 * tall)
            k.dark.quad(g.at(*a, 0.0), g.at(*b, 0.0), g.at(*b, -0.09), g.at(*a, -0.09), normal=g.at(*to, 0) - g.o)
        for v in (0.16, 0.76):
            q = [g.at(x, tall * v + e, 0.035) for x, e in ((-wide / 2 + 0.03, 0), (wide / 2 - 0.03, 0), (wide / 2 - 0.03, 0.12), (-wide / 2 + 0.03, 0.12))]
            k.dark.brush = plain(dye * 0.62)
            k.dark.face(q, h.side.out, [(0, 0)] * 4, probes=near(q))
            k.dark.brush = plain(dye * 0.25)
            k.dark.quad(q[0], q[1], g.at(wide / 2 - 0.03, tall * v, 0.0), g.at(-wide / 2 + 0.03, tall * v, 0.0), normal=-UP)
        # And raw boards over what it leaves open.
        if not broad:
            a, b = sorted((c + way * wide / 2 - way * 0.05, u + way * (w / 2 + 0.16)))
            for v in np.arange(f - 0.02, f + t, 0.265):
                k.tint(k.oak, OLD * r.uniform(0.85, 1.25), 0.10)
                lean = r.uniform(-0.035, 0.035)
                q = [face.at(x, e, 0.105) for x, e in ((a, v - lean), (b, v + lean), (b, v + lean + 0.21), (a, v - lean + 0.21))]
                k.oak.face(q, h.side.out, [(v, 0), (v, b - a), (v + 0.21, b - a), (v + 0.21, 0)], probes=near(q))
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
    g = face.frame(c - w / 2 + 0.03 + across * 2.5, floor + up * 1.5, 0.34).on(pitch=-90)
    k.tint(k.oak, OLD * 1.05, 0.05)
    k.lathe(k.oak, g, [(0.0, -0.02), (0.21, -0.02), (0.26, 0.0), (0.30, 0.3), (0.30, 0.6)], n=10)
    for v, lean in ((0.36, 0.05), (0.70, -0.06)):
        at = lambda t: face.at(c - w / 2 - 0.12 + (w + 0.24) * t, foot + sill + high * v + lean * (2 * t - 1), 0.06 + 0.60 * sin(pi * t) ** 0.4)
        k.rope([at(t) for t in np.linspace(0, 1, 8)], 0.026, base=HEMP, n=4)
    h.full = (c, w, foot + sill, high, out)
    return holes


def blind_bay(k, wood, face, c, half, deep, foot, head, p, h, r):
    """A bay with boards in front and a window in each cheek: from it one sees along the street, both ways, and is not seen. It is painted, for those
    who come to rent a bay by the wall are told to ask at the red one."""
    low, top = foot + 0.05, head - 0.50
    wood.jetty(face, (c - half, c + half), low - 0.16, deep, 0.9, base=p.oak, high=0.16, knees=False)
    box = face.moved(deep)
    out = float((box.o - h.side.o) @ h.side.out)
    h.bay.append((c, half, deep, low - 0.16, head, out - deep, p.lime, p.oak, p.tiles * 0.9))
    wood.boards(box, (c - half, c + half), (low - 0.12, top), [], RED_BAY * 3.4)
    h.shut = getattr(h, "shut", []) + [(c, 2 * half, low - 0.12, top - low + 0.12, out + 0.04, RED_BAY * vec(0.50, 0.37, 0.30))]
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
        k.dark.brush = plain((0.085, 0.058, 0.036))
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
                k.dark.brush = plain((vec(0.290, 0.190, 0.105) if r.random() < 0.7 else vec(0.200, 0.150, 0.110)) * r.uniform(0.70, 1.15))
                far_out = d + r.uniform(-0.03, 0.03)
                k.dark.face([s.at(c + x, v + z, far_out) for x, z in ring], s.out, [(0, 0)] * 4)
    h.wood = getattr(h, "wood", []) + [(posts, foot + 0.30, head - 0.18, out - 0.07)]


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
    """Three quilted coats with a pole through their sleeves, before the wall that looks at the muster across the street, as if three men stood there
    in a row. The bright colours are on the posts of the muster: these are the white of old linen, brown and grey."""
    s, big, apart = h.side, 1.18, 1.24
    u, y, d = pole_of(h, where, 2.02)
    d += 0.46
    if y - 1.1 < clear:
        return False
    k.pole(s.at(u - 1.5 * apart - 0.22, y - 0.03, d), s.at(u + 1.5 * apart + 0.22, y + 0.04, d), 0.032, OLD * 0.55, n=5)
    for way in (-1, 1):
        k.pole(s.at(u + way * 1.5 * apart, y - 0.16, d - 0.62), s.at(u + way * 1.5 * apart, y - 0.03, d + 0.10), 0.036, OLD * 0.5, n=5)
    for i, dye in enumerate((vec(0.470, 0.420, 0.310), vec(0.235, 0.135, 0.062), vec(0.135, 0.120, 0.100))):
        f = s.frame(u + (i - 1) * apart, y + 0.02 * i, d).on(turn=r.uniform(-7, 7))
        n, rows = 14, [tuple(e * big for e in row) for row in ((0.13, 0.17, 0.09), (0.05, 0.25, 0.12), (-0.38, 0.240, 0.110), (-0.90, 0.32, 0.078))]
        at = lambda a, row: f.at(row[1] * cos(2 * pi * a / n), row[0], row[2] * sin(2 * pi * a / n))
        for a in range(n):
            way = f.at(cos(2 * pi * (a + 0.5) / n), 0, sin(2 * pi * (a + 0.5) / n)) - f.o
            for one, two in zip(rows[1:], rows):
                # Every second seam is a fold in the shade.
                tone = dye * (0.66 if a % 2 else 1.08)
                if i == 1 and 2 <= a <= 4 and one[0] < -0.5:
                    # A patch out of another coat.
                    tone = vec(0.420, 0.370, 0.270) * (0.75 if a % 2 else 1.0)
                k.cloth.brush, k.cloth.shift = tone / yard.CANVAS, np.zeros(2)
                k.cloth.face([at(a, one), at(a + 1, one), at(a + 1, two), at(a, two)], way, [(0.1 * a, 0), (0.1 * a + 0.1, 0), (0.1 * a + 0.1, 0.4), (0.1 * a, 0.4)])
        for row, way in ((rows[-1], -UP), (rows[0], UP)):
            k.dark.brush = plain((0.022, 0.020, 0.018))
            k.dark.face([at(a, row) for a in range(n)], way, [(0, 0)] * n)
        for way in (-1, 1):
            k.pole(f.at(way * 0.20 * big, 0.0, 0), f.at(way * 0.485 * big, 0.0, 0), 0.098 * big, dye * 0.95 / yard.CANVAS, k.cloth, 7, 0.86)
        h.shut = getattr(h, "shut", []) + [(u + (i - 1) * apart, 0.62, y - 1.05, 1.18, d, dye)]
    return True


def linen(k, at, ends, deep, dye, r):
    """A sheet over a pole. The picture of canvas is of coarse stuff with seams two metres apart: here it is a third as large and goes to and fro
    between two of them, so that it looks like linen and not like plaster (`wallfoot_north.washing`)."""
    way = at(ends[1]) - at(ends[0])
    wide = float(np.linalg.norm(way))
    way = way / wide
    out = np.cross(way, UP)
    m, rows, phase, swing = max(4, round(wide / 0.17)), max(3, round(deep / 0.5)), r.uniform(0, 6), r.uniform(0.02, 0.09)
    wave = lambda i, j: (0.012 + 0.050 * j / rows) * sin(8.5 * wide * i / m + phase + 0.5 * j / rows)
    point = lambda i, j: at(ends[0] + (ends[1] - ends[0]) * i / m) - UP * (deep * j / rows * (1 + 0.02 * sin(2.1 * i + phase))) + out * (wave(i, j) + swing * (j / rows) ** 2)
    grid = [[point(i, j) for j in range(rows + 1)] for i in range(m + 1)]
    weave = lambda i, j: (wide * i / m * 2.0 / 0.7, 2.0 * (0.39, 0.82)[j % 2])
    for i in range(m):
        for j in range(rows):
            quad = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            for face in (1, -1):
                k.cloth.brush, k.cloth.shift = dye / yard.CANVAS, np.zeros(2)
                # Little light gets into a fold.
                tones = [0.92 + 0.15 * face * sin(8.5 * wide * a / m + phase) * (0.4 + 0.6 * b / rows) for a, b in quad]
                k.cloth.face([grid[a][b] + out * 0.003 * face for a, b in quad], out * face, [weave(*q) for q in quad], tones=tones)


def sheets(k, h, clear, r, *poles):
    """Sheets on poles straight out of the windows. Each pole is where along the house, and from which storey."""
    s, h.flown = h.side, []
    for where, n, long in poles:
        u, y, d = pole_of(h, where, 2.05, n)
        k.pole(s.at(u, y - 0.05, d - 0.1), s.at(u, y + 0.16, d + long + 0.35), 0.030, OLD * 0.55, n=5)
        line = lambda t: s.at(u, y - 0.02 + 0.14 * t, d + 0.18 + long * t)
        t = 0.0
        while t < 0.9:
            wide = min(r.uniform(1.25, 1.75) / long, 1.0 - t)
            # A load has to come by under it.
            deep = min(r.uniform(1.55, 1.95), y - max(clear + 0.06, h.under["street"] + h.street.load + 0.10)) / 1.02
            if wide * long > 0.5 and deep > 0.8:
                linen(k, line, (t, t + wide), deep, WHITE[int(r.integers(3))] * r.uniform(0.92, 1.05), r)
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
    u, y, d = pole_of(h, where, 1.66)
    root, tip = s.at(u, y, d - 0.1), s.at(u, y + 0.80, d + 3.1)
    k.pole(root, tip, 0.070, OLD * 0.5, n=6, thin=0.7)
    k.rope([s.at(u, y + 1.15, d + 0.04), root + (tip - root) * 0.7], 0.015, base=HEMP, n=4)
    # The lantern of the house hangs under the pole, between the wall and the bush.
    hook(k, root + (tip - root) * 0.42 - UP * 0.08, s.out)
    middle = root + (tip - root) * 0.94 - UP * 0.98
    for _ in range(150):
        way = unit(r.normal(size=3))
        ring = leaf(k, middle + way * vec(0.86, 0.94, 0.86) * r.uniform(0.6, 1.0), way, r.uniform(0.34, 0.50), r)
        for e in (1, -1):
            k.dark.face(ring, way * e, [(0, 0)] * 4)
    k.pole(middle + UP * 0.72, middle + UP * 1.02, 0.040, HEMP, k.rope_batch, 5, 1.0)
    h.flown = [(u, middle[1] - s.o[1] - 0.88, middle[1] - s.o[1] + 0.88, d + 2.03, d + 3.77, LEAF[1] * vec(0.85, 0.66, 0.95))]
    return True


def green(k, h, r, end):
    """Bines from the first beam up to the gable, as if the garden across the street had come over. They are a thick coat at one end of the house, with
    its windows cut out of it, and end in a ragged line a little past the middle."""
    s, h.leaves, step = h.side, [], 0.38
    # The gable as `fronts.gable` has it. They stay under its boards, and do not come up through the roof.
    rise = lambda p: h.rise if len(h.parts) == 1 else min(p.wide / 2 * 1.12, h.rise - 0.3)
    over = lambda p, u: rise(p) * max(0.0, 1 - abs(u - p.mid) / (p.wide / 2)) - 0.14 if not h.across else -0.25
    wave = lambda v, seed: 0.5 * sin(1.9 * v + seed) + 0.3 * sin(4.3 * v + 2.1 * seed)
    for q, p in enumerate(h.parts):
        first = min(p.feet)
        out, low, count = p.outs[first] + 0.05, p.feet[first] - 0.10, max(3, round((p.wide - 0.1) / step))
        wide = (p.wide - 0.1) / count
        for i in range(count):
            u = p.a + 0.05 + wide * (i + 0.5)
            # One at the end where they have their roots, and nothing at the other.
            near = 1 - abs(u - end * h.half) / (2 * h.half)
            full = min(1.0, max(0.0, (near - 0.34 + 0.10 * wave(u, q)) / 0.26))
            if full < 0.12:
                continue
            top = low + (h.eave + over(p, u) - low) * full
            y = low + 0.10 * wave(3 * u, 1.0)
            roof = lambda x: h.eave + over(p, x)
            h.leaves.append((u, wide, low, top, out, max(out, p.front + 0.05) if not h.across else out, [(c - w / 2, c + w / 2, f, f + t) for c, f, w, t, *_ in h.panes if abs(c - u) < w / 2 + wide / 2]))
            while y < top:
                # Over the eaves they lie on the gable, which stands a little farther out.
                away = max(out, p.front + 0.05) if y > h.eave - 0.2 and not h.across else out
                open_ = any(u + wide / 2 > c - w / 2 - 0.02 and u - wide / 2 < c + w / 2 + 0.02 and y + step > f - 0.02 and y < f + t + 0.02 for c, f, w, t, *_ in h.panes)
                if not open_:
                    # The shade between the leaves.
                    lean = 0.05 * wave(y + u, 2.0)
                    ring = [(u - wide * 0.56, y - 0.04 + lean), (u + wide * 0.56, y - 0.04 - lean), (u + wide * 0.56, y + step + 0.02 + lean), (u - wide * 0.56, y + step + 0.02 - lean)]
                    ring = [(x, min(v, max(roof(x), y - 0.10))) for x, v in ring]
                    k.dark.brush = plain(LEAF[2] * r.uniform(0.42, 0.62))
                    k.dark.face([s.at(*e, away + 0.03) for e in ring], s.out, [(0, 0)] * 4, probes=[s.at(*e, away + 0.40) for e in ring])
                for _ in range(2 if open_ else 5):
                    x, v = u + r.uniform(-0.55, 0.55) * wide, y + r.uniform(0, step)
                    if v > roof(x) - 0.16 or any(abs(x - c) < w / 2 + 0.05 and f - 0.05 < v < f + t + 0.03 for c, f, w, t, *_ in h.panes):
                        continue
                    way = unit(s.out + s.along * r.uniform(-0.5, 0.5) + UP * r.uniform(0.0, 0.8))
                    ring = leaf(k, s.at(x, v, away + r.uniform(0.07, 0.17)), way, r.uniform(0.27, 0.42), r)
                    k.dark.face(ring, way, [(0, 0)] * 4, probes=[e + s.out * 0.30 for e in ring])
                y += step


def drawings(k, h, clear, r):
    """The great window as ten children have it: rings, and how many spokes. And the last one has drawn a cat. They hang under the storey, as many
    under each half of the house as there is room for."""
    s, h.drawn, rows = h.side, [], []
    for p in h.parts:
        first = min(p.feet)
        d, top = p.outs[first] + 0.16, p.feet[first] + 0.30
        size = min(0.74, top - clear - 0.05)
        if size >= 0.45:
            rows.append((p, d, top, size, int((p.wide - 0.3) / (size + 0.10))))
    left = min(10, sum(row[-1] for row in rows))
    if left < 5:
        return False
    for p, d, top, size, room in rows:
        count = min(room, left)
        left -= count
        if not count:
            continue
        apart = size + 0.10
        start = p.mid - (count - 1) / 2 * apart
        ends = start - size * 0.6, start + (count - 1) * apart + size * 0.6
        k.pole(s.at(ends[0] - 0.05, top, d), s.at(ends[1] + 0.05, top, d), 0.028, OLD * 0.5, n=5)
        for u in ends:
            k.beam(s.at(u, top - 0.02, d - 0.18), s.at(u, top - 0.02, d + 0.05), 0.07, 0.07, OLD * 0.45, chip=0)
        for i in range(count):
            f = s.frame(start + i * apart, top - 0.05, d).on(roll=r.uniform(-3, 3), turn=r.uniform(-4, 4))
            slate(k, f, s.out, size, left == 0 and i == count - 1, r)
        h.drawn.append((start - size / 2, start + (count - 1) * apart + size / 2, top - size, top - 0.05, d))
    return True


def slate(k, f, out, size, cat, r):
    """One board with what a child has drawn on it in chalk."""
    w = size / 2
    k.plain(k.oak, f, (-w, w), (-size, 0), (-0.022, 0.0), OLD * r.uniform(0.20, 0.30), spread=0.05)
    for way in (-1, 1):
        k.rope([f.at(way * w * 0.7, -0.02, 0), f.at(way * w * 0.7, 0.07, 0)], 0.008, base=HEMP, n=3)
    k.dark.brush = plain(CHALK * r.uniform(0.75, 1.0))

    def stroke(a, b, thick=0.022):
        a, b = np.array(a, float), np.array(b, float)
        across = np.array((-(b - a)[1], (b - a)[0])) / max(1e-6, np.hypot(*(b - a))) * thick / 2
        k.dark.face([f.at(*(q * size), 0.006) for q in (a - across, b - across, b + across, a + across)], out, [(0, 0)] * 4)

    def loop(c, wide, high, n=12, wobble=0.0):
        ring = [(c[0] + wide * cos(2 * pi * e / n) * (1 + r.uniform(-wobble, wobble)), c[1] + high * sin(2 * pi * e / n) * (1 + r.uniform(-wobble, wobble))) for e in range(n)]
        for a, b in zip(ring, ring[1:] + ring[:1]):
            stroke(a, b, 0.045)

    if cat:
        loop((-0.04, -0.60), 0.24, 0.17, 10)
        loop((0.22, -0.36), 0.13, 0.12, 8)
        for a, b in (((0.12, -0.28), (0.13, -0.15)), ((0.13, -0.15), (0.22, -0.25)), ((0.24, -0.25), (0.33, -0.15)), ((0.33, -0.15), (0.33, -0.29)), ((-0.26, -0.55), (-0.38, -0.36)), ((-0.38, -0.36), (-0.32, -0.24)), ((-0.16, -0.75), (-0.17, -0.90)), ((0.08, -0.76), (0.09, -0.90))):
            stroke(a, b, 0.045)
        return
    c, wobble = (r.uniform(-0.05, 0.05), -0.5 + r.uniform(-0.04, 0.04)), r.uniform(0.01, 0.10)
    wide = r.uniform(0.32, 0.41)
    loop(c, wide, wide * r.uniform(0.88, 1.05), 12, wobble)
    loop(c, wide * 0.36, wide * 0.36, 8, wobble)
    spokes = int(r.integers(6, 11))
    for e in range(spokes):
        a = 2 * pi * e / spokes + r.uniform(-0.12, 0.12)
        stroke((c[0] + wide * 0.36 * cos(a), c[1] + wide * 0.36 * sin(a)), (c[0] + wide * cos(a), c[1] + wide * sin(a)), 0.040)


def ledge(k, h, gap=None):
    """A ledge of limewashed stone round the house, right under the storey, that no rat gets past. It is broad, and white against the dark wall."""
    s, low = h.side, min(p.feet[min(p.feet)] for p in h.parts) - 0.36
    # The one by the gable goes on round the corner.
    ends = [(-h.half, h.half + 0.27)] if gap is None else [(-h.half, gap[0]), (gap[1], h.half)]
    h.shut = getattr(h, "shut", []) + [((a + b) / 2, b - a, low, 0.19, 0.28, vec(0.40, 0.38, 0.33)) for a, b in ends]
    for a, b in ends:
        if b - a > 0.3:
            k.plain(k.cut, s.frame(0, low, 0), (a, b), (0.0, 0.19), (0.0, 0.27), vec(1.10, 1.05, 0.95), skip="b")
    return True


def trap(k, h, clear, r, where):
    """A trapdoor in the floor over the street, with a full sack halfway through it."""
    s = h.side
    u, foot, out = pole_of(h, where, 0.0)
    ledge(k, h, (u - 0.68, u + 0.68))
    half, near, off = 0.54, max(0.16, out / 2 - 0.46), min(out - 0.10, out / 2 + 0.50)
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
    k.sack.brush, k.sack.shift = SACKING * 1.95, r.uniform(0, 1, 2)
    k.lathe(k.sack, g, [(0.0, 0.0), (0.28, 0.02), (0.38, 0.18), (0.39, max(0.3, foot - low + 0.06))], n=11)
    h.trap = (u, low, foot, mid)
    return foot - low > 0.2


def stain(k, h, r):
    """The dust of the bark mill has dyed the front, plaster and oak and all. Only where a shutter always stands open against the wall is there a pale
    field with sharp edges, and every other window has its leaf half shut before it, so that one sees what made the field."""
    s, wood = h.side, Carpenter(k, None)
    foot = min(p.feet[min(p.feet)] for p in h.parts)
    for name, share, mean in (("plaster", 1.0, vec(0.378, 0.306, 0.182)), ("oak", 0.55, vec(0.26, 0.19, 0.12))):
        b = k.batches[name]
        for i, (point, colour) in enumerate(zip(b.p, b.c)):
            v = point - s.o
            u, y = float(v @ s.along), float(v[1])
            if y > h.eave + 0.1:
                continue
            deep = 0.74 + 0.20 * max(0.0, min(1.0, 1 - (y - foot) / (h.eave - foot))) + 0.06 * sin(2.1 * u) * sin(1.3 * u + 1.0)
            b.c[i] = np.asarray(colour, float)[:3] * (1 - deep * share) + BARK / mean * deep * share
    h.shut, turn = getattr(h, "shut", []), 0
    for c, f, w, t, d, _ in list(h.panes):
        p = next(p for p in h.parts if p.a <= c <= p.b)
        out = d + 0.065
        studs = [u for u, *_ in p.timbers[min(p.feet)][0]]
        for way in (-1, 1):
            edge = c + way * w / 2
            if any(0 < way * (e - way * v / 2 - edge) < 0.35 for e, _, v, *_ in h.panes):
                continue
            wide = min([0.62, way * ((p.b if way > 0 else p.a) - edge) - 0.02] + [way * (e - way * v / 2 - edge) - 0.2 for e, _, v, *_ in h.panes if way * (e - c) > 0.1])
            if wide < 0.4:
                continue
            on = sorted(way * (u - edge) for u in studs if -0.02 < way * (u - edge) < wide)
            spans, at = [], 0.0
            for u in on:
                spans += [(at, u - 0.09, False), (max(u - 0.09, 0.005), min(u + 0.09, wide), True)]
                at = u + 0.09
            for a, b, oak in spans + [(at, wide, False)]:
                if b - a < 0.03:
                    continue
                m, far_out = (k.oak, out + 0.098) if oak else (k.plaster, out - 0.047)
                m.brush = OLD * 0.95 if oak else p.lime * 1.12
                ring = [(edge + way * a, f), (edge + way * b, f), (edge + way * b, f + t), (edge + way * a, f + t)]
                m.face([s.at(*e, far_out) for e in ring], s.out, [(e[1], e[0]) if oak else (e[0], -e[1]) for e in ring], probes=[s.at(*e, out + 0.30) for e in ring])
            turn += 1
            # From far away one sees as much of it as the posts and the shutters leave.
            seen = wide * (0.25 if turn % 2 else 0.62)
            h.shut.append((edge + way * (wide - seen / 2), seen, f, t, out + 0.03, vec(0.270, 0.235, 0.180)))
            if turn % 2:
                wood.shutter(s.moved(out), edge, f, wide * 0.92, t, way, r.uniform(48, 66), vec(1.25, 0.62, 0.46))
    h.stained = True


def dusty(colour):
    """An awning that has hung in the dust."""
    return colour * 0.16 + DUSTY * 0.8


def gussets(k, h):
    """Where the lean-to roof of one front meets the gable of the other at the corner, one could look in over the wall, under the tiles."""
    s, pents = h.side, [p.roof for p in h.parts if p.roof[0] == "pent"]
    if not pents:
        return
    # One roof goes over all its parts.
    _, _, _, low, top, back, out, hips = pents[0]
    roof = lambda d: low + (top - low) * (out - d) / (out - back) - 0.05
    first, last = min(h.parts, key=lambda p: p.a), max(h.parts, key=lambda p: p.b)
    for p, e, hip, way in ((first, first.a, hips[0], 1), (last, last.b, hips[1], -1)):
        y, d = h.eave - 0.35, p.top - 0.06
        if hip or roof(d) < y + 0.05:
            continue
        ring = [(-0.05, y), (d, y), (d, roof(d)), (-0.05, roof(-0.05))]
        k.plaster.brush = p.lime * 0.75
        k.plaster.face([s.at(e + way * 0.05, v, x) for x, v in ring], s.along * -way, [(x, -v) for x, v in ring], probes=[s.at(e - way * 0.12, min(v, y + 0.2), max(x, 0.1)) for x, v in ring])


def hang(k, h, clear, r):
    """What goes on when the front is made. Gives whether there was room for it."""
    gussets(k, h)
    what, *more = h.street.across[h.id]
    if what in HUNG:
        return HUNG[what](k, h, clear, r, *more)
    if what == "stained":
        stain(k, h, r)
    return True


def tavern(k, h, clear, r, where=None, end=1):
    green(k, h, r, end)
    return where is None or bush(k, h, clear, r, where)


class Once(dict):
    """What is called by a name, where no name comes twice. Two streets that are made at the same time may each have a wheel, and the last of them
    would then hang on the houses of both, without a word."""

    def update(self, *things, **more):
        for name, thing in dict(*things, **more).items():
            if self.get(name, thing) is not thing:
                raise ValueError(f"{name} is the name of something else already, in {self[name].__module__}")
            self[name] = thing

    def __ior__(self, more):
        self.update(more)
        return self


HUNG = Once(ledge=lambda k, h, clear, r: ledge(k, h), coats=coats, sheets=sheets, tavern=tavern, drawings=drawings, trap=trap)
# A storey that another module has a way of its own to make. What hangs out goes into `HUNG`, and what draws it from far away into `h.own_far`.
OWN_STOREYS = Once()
# And what goes over the street from one house to another (`Street.spanned`).
SPANS = Once()


def afar(k, h):
    """The same from far away, on the simple front."""
    s = h.side
    for draw in h.own_far:
        draw(k)
    for posts, low, high, d in getattr(h, "wood", ()):
        # As dark as the wood lies in there, with the posts before it.
        far.flat(k.dark, s, (posts[0], posts[-1]), (low, high), d, plain((0.030, 0.019, 0.011)))
        for u in posts[1:-1]:
            far.flat(k.oak, s, (u - 0.09, u + 0.09), (low, high), d + 0.06, OLD * 0.7)
    for u, low, high, near, off, dye in getattr(h, "flown", ()):
        k.dark.brush = plain(dye * 0.85)
        ring = [s.at(u, low, near), s.at(u, low, off), s.at(u, high, off), s.at(u, high, near)]
        for way in (1, -1):
            k.dark.quad(*(p + s.along * 0.01 * way for p in ring), normal=s.along * way)
    for u, wide, low, high, out, gable, holes in getattr(h, "leaves", ()):
        # The windows are cut out of the coat here too.
        rows = sorted((f, t) for _, _, f, t in holes)
        for a, b in zip([low, *(t for _, t in rows)], [*(f for f, _ in rows), high]):
            b = min(b, high)
            # Over the eaves they lie on the gable, as near by.
            for low_, top, d in ((a, min(b, h.eave - 0.2), out), (max(a, h.eave - 0.2), b - 0.07, gable)):
                if top - low_ > 0.15 and d == out:
                    far.flat(k.dark, s, (u - wide / 2, u + wide / 2), (low_, top), d + 0.06, plain(LEAF[0] * 0.92))
                elif top - low_ > 0.15:
                    # Its corners are under the roof. It is as light as the middle of the gable.
                    p = min(h.parts, key=lambda p: abs(u - p.mid) - p.wide / 2)
                    k.dark.brush = plain(LEAF[0] * 0.92)
                    k.dark.quad(*(s.at(x, y, d + 0.06) for x, y in ((u - wide / 2, low_), (u + wide / 2, low_), (u + wide / 2, top), (u - wide / 2, top))), normal=s.out, probes=[s.at(u * 0.4 + p.mid * 0.6, low_ + (top - low_) * 0.4, d + 0.4)] * 4)
    for c, wide, foot, tall, d, dye in getattr(h, "shut", ()):
        far.flat(k.dark, s, (c - wide / 2, c + wide / 2), (foot, foot + tall), d, plain(dye * 0.88))
    if hasattr(h, "full"):
        c, w, foot, high, out = h.full
        k.plain(k.dark, s.frame(c, foot, out), (-w / 2, w / 2), (0, high), (-0.05, 0.35), plain((0.078, 0.047, 0.025)), skip="b", spread=0)
    for a, b, low, high, d in getattr(h, "drawn", ()):
        far.flat(k.dark, s, (a, b), (low, high), d, plain((0.105, 0.095, 0.080)))
    if hasattr(h, "trap"):
        u, low, foot, d = h.trap
        k.plain(k.dark, s.frame(u, low, d), (-0.3, 0.3), (0, foot - low), (-0.3, 0.3), plain((0.185, 0.128, 0.072)), skip="u", spread=0)
    if hasattr(h, "stained"):
        # The gables are as pale as near by. They have their corners at the eaves too, so it goes by the whole face.
        for name, share, mean in (("plaster", 0.82, vec(0.378, 0.306, 0.182)), ("oak", 0.45, vec(0.26, 0.19, 0.12))):
            b = k.batches[name]
            for p in {p for face in b.i if max(b.p[q][1] for q in face) < h.eave + 0.25 for p in face}:
                b.c[p] = np.asarray(b.c[p], float)[:3] * (1 - share) + BARK / mean * share
    # What the houses inside the western wall have (`westside.py`).
    for form in getattr(h, "simple", ()):
        form(k)
