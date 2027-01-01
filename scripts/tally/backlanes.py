"""What the houses have in the back streets of the south and the west (`BACK` in `streets.py`).

One or two in each street have a thing that only the one who lives there would have, and the table in
features/implemented/vertikalitet/M5B_sodra_gardar.md says who that is. `Street.across` says which house has what, as for the
houses across from the city wall: this module puts its things into `opposite.HUNG`.

All of it hangs `CLEAR` over the street or lies flat on the wall, so nothing here stops a body. From far away it is
made of what `opposite.afar` knows: `h.shut` are flat pieces along the wall, and `h.flown` are thin ones straight out
from it, for one who looks along the street.
"""
from math import cos, pi, sin

import numpy as np

import opposite
from frame import OLD, Carpenter
from kit import UP, Mason, Side, unit, vec
from opposite import CHALK, HEMP, plain, pole_of

FLAT = 0.155

STRAW = vec(0.330, 0.250, 0.115)
IRON = vec(0.042, 0.040, 0.040)
RUSTY = vec(0.120, 0.062, 0.036)
BRASS = vec(0.330, 0.215, 0.075)
WOAD = vec(0.085, 0.135, 0.205)
OCHRE = vec(0.340, 0.205, 0.070)
BONE = vec(0.400, 0.360, 0.280)
SOOT = vec(0.026, 0.023, 0.021)
CLAY = vec(0.300, 0.185, 0.120)
BRICK = [vec(0.235, 0.110, 0.070), vec(0.200, 0.092, 0.060), vec(0.265, 0.140, 0.085), vec(0.165, 0.085, 0.065)]


def out_of(h, n):
    """How far out the storey `n` is at its farthest."""
    return max(p.outs[n] for p in h.parts)


def part_at(h, u):
    return next((p for p in h.parts if p.a <= u <= p.b), h.parts[0])


def sheet(k, s, u, y, d, dye, lit=0.30, tones=None):
    """A flat painted piece along the wall."""
    ring = [(u[0], y[0]), (u[1], y[0]), (u[1], y[1]), (u[0], y[1])]
    paint(k, s, ring, d, dye, lit, tones)


def paint(k, s, ring, d, dye, lit=0.30, tones=None):
    """The same with any corners. Its shade is that of the air before it, for it lies close on something else."""
    k.dark.brush = plain(dye)
    k.dark.face([s.at(*q, d) for q in ring], s.out, [(0, 0)] * len(ring), tones=tones, probes=[s.at(*q, d + lit) for q in ring])


def box(k, s, u, y, d, dye, skip="b"):
    """A plain box before the wall, in a painted colour."""
    k.plain(k.dark, s.frame(), u, y, d, plain(dye), skip=skip, spread=0.05)


def seen(h, u, y, d, dye):
    """A box as one sees it from far away: its front, and one side of it that looks both ways."""
    h.shut = getattr(h, "shut", []) + [((u[0] + u[1]) / 2, u[1] - u[0], y[0], y[1] - y[0], d[1], np.asarray(dye, float))]
    h.flown = getattr(h, "flown", []) + [((u[0] + u[1]) / 2, y[0], y[1], d[0], d[1], np.asarray(dye, float) * 0.85)]


def arches(k, h, clear, r):
    """The guide of pilgrims has painted the Old Sluice between the posts of the upper storey, an arch in each field, for those who are too tired to go
    there. In one of them there is water, and a hat on it: that is the arch, and a hand points at it. One can see where the hand was before."""
    s, h.shut, fields = h.side, getattr(h, "shut", []), []
    for p in h.parts:
        n = min(p.feet)
        studs, braces, _ = p.timbers[n]
        tall = sorted(u for u, lo, hi in studs if hi - lo > 1.6)
        foot, head, d = p.feet[n] + 0.30, h.eave - 0.42, p.outs[n] - 0.040
        for a, b in zip(tall, tall[1:]):
            if b - a > 0.75 and not any(max(a, min(e, g)) < min(b, max(e, g)) - 0.1 for e, _, g, _ in braces) and not any(a < c < b for c, *_ in h.panes):
                fields.append((a + 0.10, b - 0.10, foot, head, d))
    if len(fields) < 5:
        print("only", len(fields), "fields for the arches")
        return False
    true = len(fields) // 2 + 1
    for i, (a, b, foot, head, d) in enumerate(fields):
        wide, mid = b - a, (a + b) / 2
        # The sky, the stones of the gate, and the dry bed before it.
        sheet(k, s, (a, b), (foot, head), d, vec(0.250, 0.270, 0.265))
        crown = head - 0.34
        sheet(k, s, (a, b), (foot, crown), d + 0.006, vec(0.265, 0.235, 0.180) * r.uniform(0.9, 1.08))
        for v in np.arange(foot + 0.42, crown - 0.1, 0.36):
            paint(k, s, [(a, v), (b, v + r.uniform(-0.03, 0.03)), (b, v + 0.035), (a, v + 0.03)], d + 0.012, vec(0.120, 0.100, 0.078))
        half, spring = min(wide / 2 - 0.13, 0.62), foot + (crown - foot) * 0.50
        ring = lambda more, low: [(mid - half - more, low), (mid + half + more, low)] + [(mid + (half + more) * cos(t), spring + (half * 1.05 + more) * sin(t)) for t in np.linspace(0, pi, 9)]
        paint(k, s, ring(0.10, foot), d + 0.018, vec(0.345, 0.315, 0.250))
        paint(k, s, ring(0.0, foot), d + 0.024, vec(0.045, 0.040, 0.040) if i != true else vec(0.060, 0.085, 0.115))
        if i == true:
            # Water, as he who never saw any in it thinks that it was.
            low = foot + (spring - foot) * 0.72
            sheet(k, s, (mid - half, mid + half), (foot, low), d + 0.030, WOAD * 1.25)
            for j in range(4):
                v = foot + (low - foot) * (0.18 + 0.24 * j)
                x = [mid - half + 0.06 + (2 * half - 0.12) * t for t in np.linspace(0, 1, 7)]
                for m, (e, g) in enumerate(zip(x, x[1:])):
                    one, two = (0.045 * ((m + j) % 2), 0.045 * ((m + j + 1) % 2))
                    paint(k, s, [(e, v + one), (g, v + two), (g, v + two + 0.035), (e, v + one + 0.035)], d + 0.036, CHALK * 0.9)
            paint(k, s, [(mid - 0.30, low - 0.02), (mid + 0.26, low + 0.03), (mid + 0.25, low + 0.075), (mid - 0.31, low + 0.03)], d + 0.042, vec(0.150, 0.085, 0.045))
            paint(k, s, [(mid - 0.16, low + 0.03), (mid + 0.13, low + 0.05), (mid + 0.09, low + 0.25), (mid - 0.10, low + 0.24)], d + 0.042, vec(0.125, 0.070, 0.038))
        else:
            sheet(k, s, (a, b), (foot, foot + 0.16), d + 0.030, vec(0.180, 0.140, 0.090))
        dye = (WOAD * 1.1 if i == true else vec(0.050, 0.045, 0.043))
        h.shut.append((mid, wide, foot, head - foot, d + 0.045, vec(0.255, 0.230, 0.180)))
        h.shut.append((mid, 2 * half, foot, spring + half * 0.7 - foot, d + 0.075, dye))
    # The hand is on the wall of the next arch, and is larger than that. The old one was limed over, two arches away.
    for i, way, dye, deep in ((true - 1, 1, OCHRE * 1.1, 0.032), (0 if true > 2 else len(fields) - 1, 1, vec(0.285, 0.250, 0.185), 0.029)):
        a, b, foot, head, d = fields[i]
        mid, y, big = (a + b) / 2, foot + (head - foot) * 0.33, min(1.0, (b - a) / 1.05)
        at = lambda x, v: (mid + way * x * big, y + v * big)
        for ring in (
            [(-0.46, -0.15), (-0.20, -0.17), (-0.20, 0.17), (-0.46, 0.15)], [(-0.20, -0.19), (0.12, -0.19), (0.12, 0.19), (-0.20, 0.19)],
            [(0.12, 0.05), (0.47, 0.09), (0.47, 0.17), (0.12, 0.19)], [(-0.10, 0.17), (0.04, 0.17), (0.10, 0.36), (0.01, 0.37)],
        ):
            paint(k, s, [at(*q) for q in ring], d + deep, dye)
        if way == 1 and deep > 0.03:
            for v in (-0.05, 0.05):
                paint(k, s, [at(-0.02, v - 0.012), at(0.13, v - 0.012), at(0.13, v + 0.012), at(-0.02, v + 0.012)], d + deep + 0.006, dye * 0.35)
            paint(k, s, [at(-0.52, -0.20), at(-0.42, -0.20), at(-0.42, 0.20), at(-0.52, 0.20)], d + deep + 0.006, WOAD)
    return True


def tun(k, h, clear, r, where=0.0):
    """The tavern at the crossing has the end of its greatest cask built into the wall, with a window in it. Those who sit there say that they are in the
    tun, and nobody believes them at home."""
    s = h.side
    u, foot, d = pole_of(h, where, 0.0)
    p, big, long = part_at(h, u), min(1.42, (h.eave - 0.35 - foot) / 2 - 0.10), 0.86
    y = foot + 0.22 + big
    f = s.frame(u, y, d + long).on(pitch=-90)
    n = 20
    # Staves by twos, light and dark, and four hoops.
    bulge = lambda t: big * (0.90 + 0.10 * sin(pi * min(1.0, 0.18 + 0.55 * t)))
    steps = [0.0, 0.22, 0.50, long + 0.05]
    for a in range(n):
        tone = OLD * (0.34 if a % 2 else 0.42) * r.uniform(0.92, 1.08)
        one, two = 2 * pi * a / n, 2 * pi * (a + 1) / n
        way = f.way(cos((one + two) / 2), 0, sin((one + two) / 2))
        k.oak.brush, k.oak.shift = tone, r.uniform(0, 1, 2)
        for t0, t1 in zip(steps, steps[1:]):
            r0, r1 = bulge(t0 / long), bulge(t1 / long)
            k.oak.face([f.at(r0 * cos(one), t0, r0 * sin(one)), f.at(r0 * cos(two), t0, r0 * sin(two)), f.at(r1 * cos(two), t1, r1 * sin(two)), f.at(r1 * cos(one), t1, r1 * sin(one))], way, [(0, -t0), (0.4, -t0), (0.4, -t1), (0, -t1)])
        # The rim that stands out round the head.
        r0 = bulge(0.0)
        k.oak.brush = tone * 1.15
        k.oak.face([f.at(r0 * cos(one), 0, r0 * sin(one)), f.at(r0 * cos(two), 0, r0 * sin(two)), f.at((r0 - 0.09) * cos(two), 0, (r0 - 0.09) * sin(two)), f.at((r0 - 0.09) * cos(one), 0, (r0 - 0.09) * sin(one))], s.out, [(0, 0), (0.4, 0), (0.4, 0.1), (0, 0.1)])
        k.oak.brush = tone * 0.6
        k.oak.face([f.at((r0 - 0.09) * cos(one), 0, (r0 - 0.09) * sin(one)), f.at((r0 - 0.09) * cos(two), 0, (r0 - 0.09) * sin(two)), f.at((r0 - 0.09) * cos(two), 0.10, (r0 - 0.09) * sin(two)), f.at((r0 - 0.09) * cos(one), 0.10, (r0 - 0.09) * sin(one))], -way, [(0, 0), (0.4, 0), (0.4, 0.1), (0, 0.1)])
    k.dark.brush = plain(IRON * 1.5)
    for t, wide in ((0.10, 0.09), (0.27, 0.09), (0.62, 0.10)):
        k.lathe(k.dark, f, [(bulge(t / long) + 0.022, t), (bulge((t + wide) / long) + 0.022, t + wide)], n=n)
    # The head is of upright boards, with a hole for the window.
    head, face = bulge(0.0) - 0.085, s.moved(d + long - 0.09)
    wood, w, t = Carpenter(k, Mason(k)), 0.98, 0.82
    low = y - 0.24
    edges = np.linspace(-head, head, 11)
    for a, b in zip(edges, edges[1:]):
        chord = lambda x: (max(0.0, head ** 2 - x ** 2)) ** 0.5
        spans = [(-1, 1)]
        k.tint(k.oak, OLD * 0.50, 0.12)
        cut = a + 0.02 > -w / 2 and b - 0.02 < w / 2
        for lower, upper in (((-1, low), (low + t, 1)) if cut else ((-1, 1),)):
            q = [(a + 0.006, y - chord(a) if lower == -1 else lower), (b - 0.006, y - chord(b) if lower == -1 else lower), (b - 0.006, y + chord(b) if upper == 1 else upper), (a + 0.006, y + chord(a) if upper == 1 else upper)]
            k.oak.face([face.at(u + x, v) for x, v in q], s.out, [(v, x) for x, v in q], probes=[face.at(u + x * 0.9, v, 0.25) for x, v in q])
    # As broad as the boards that are left out for it.
    e = edges[1] - edges[0]
    w = e * sum(1 for a, b in zip(edges, edges[1:]) if a + 0.02 > -0.49 and b - 0.02 < 0.49)
    # The dark behind the seams, beside the window.
    k.dark.brush = plain(SOOT)
    for x0, x1 in ((-head * 0.95, -w / 2 - 0.02), (w / 2 + 0.02, head * 0.95)):
        k.dark.quad(*(face.at(u + x, v, -0.03) for x, v in ((x0, y - 0.3), (x1, y - 0.3), (x1, y + 0.3), (x0, y + 0.3))), normal=s.out)
    wood.window(face, u, low, w, t, "lattice", p.oak)
    h.panes.append((u, low, w, t, d + long - 0.09 - 0.05, long - 0.2))
    for v in (y + head * 0.80, low - 0.24):
        half = (head ** 2 - (v - y) ** 2) ** 0.5 - 0.05
        k.plain(k.oak, face.frame(u, v, 0), (-half, half), (-0.07, 0.07), (0.0, 0.055), OLD * 0.36, skip="b")
    # The tap, as long as an arm, and its key.
    v = y - head * 0.72
    k.pole(face.at(u, v, 0), face.at(u, v, 0.46), 0.075, OLD * 0.62, n=8, thin=0.8)
    k.pole(face.at(u, v + 0.02, 0.32), face.at(u, v - 0.20, 0.32), 0.055, OLD * 0.55, n=6)
    k.beam(face.at(u - 0.17, v + 0.17, 0.32), face.at(u + 0.17, v + 0.17, 0.32), 0.06, 0.07, OLD * 0.62, chip=0)
    k.pole(face.at(u, v + 0.02, 0.32), face.at(u, v + 0.15, 0.32), 0.03, OLD * 0.5, n=5)
    # It lies on two great brackets.
    for way in (-1, 1):
        x = u + way * big * 0.62
        k.beam(s.at(x, foot + 0.12, d - 0.15), s.at(x, foot + 0.12, d + long + 0.02), 0.20, 0.24, p.oak * 0.95, chip=0)
        k.beam(s.at(x, foot + 0.24, d + long - 0.28), s.at(x - way * 0.16, foot + 0.42, d + long - 0.28), 0.16, 0.20, p.oak * 0.8, chip=0)
    seen(h, (u - big * 0.88, u + big * 0.88), (y - big * 0.88, y + big * 0.88), (d, d + long), vec(0.130, 0.090, 0.055))
    h.shut.append((u, w, low, t, d + long + 0.05, vec(0.020, 0.024, 0.032)))
    return True


def steps(k, h, clear, r, where=0.0):
    """A door in the uppermost storey that always stands open, and four steps that go up from it into the air. The fuller who lives there says that the
    rest of the stair will come when there is something to go to."""
    s, n = h.side, h.levels - 1
    u, foot, d = pole_of(h, where, 0.24, n)
    p, face, w, t = part_at(h, u), s.moved(d), 0.92, 2.0
    # The dark behind it, the frame, and the leaf, that is turned right out.
    sheet(k, s, (u - w / 2, u + w / 2), (foot, foot + t), d + 0.108, vec(0.016, 0.014, 0.013), lit=0.02)
    sheet(k, s, (u - w / 2 + 0.10, u - w / 2 + 0.30), (foot + 0.25, foot + 1.35), d + 0.113, vec(0.105, 0.060, 0.026), lit=0.02)
    for way in (-1, 1):
        k.plain(k.oak, face.frame(u + way * (w / 2 + 0.08), foot, 0), (-0.09, 0.09), (-0.1, t + 0.16), (0.0, 0.17), p.oak * 1.1, skip="b")
    k.plain(k.oak, face.frame(u, foot + t, 0), (-w / 2, w / 2), (0.0, 0.16), (0.0, 0.17), p.oak * 1.1, skip="b")
    end = Side(s.at(u + w / 2 + 0.03, 0, d + 0.15), s.out + s.along * 0.24, s.along * -1 + s.out * 0.24)
    for i in range(4):
        a, b = 0.02 + 0.225 * i, 0.02 + 0.225 * (i + 1) - 0.008
        k.plain(k.dark, end.frame(0, foot, 0), (a, b), (0.03, t - 0.03), (-0.025, 0.025), plain(OCHRE * r.uniform(0.85, 1.1)), skip="", spread=0.06)
    for v in (0.35, 1.55):
        for q in (0.026, -0.062):
            k.plain(k.dark, end.frame(0, foot + v, q), (0.04, 0.86), (0.0, 0.11), (0.0, 0.036), plain(OCHRE * 0.55), skip="", spread=0.05)
    # The steps, each on a wedge of its own that goes into the wall under the door.
    for way in (-1, 1):
        k.beam(s.at(u + way * 0.34, foot - 0.16, d - 0.1), s.at(u + way * 0.34, foot + 0.58, d + 1.52), 0.10, 0.20, p.oak * 0.8, chip=0)
        k.beam(s.at(u + way * 0.34, foot - 0.62, d + 0.02), s.at(u + way * 0.34, foot + 0.12, d + 0.80), 0.10, 0.12, p.oak * 0.75, chip=0)
    for i in range(4):
        y, a = foot + 0.02 + 0.19 * i, d + 0.14 + 0.37 * i
        k.plain(k.oak, s.frame(u, y, a), (-0.50, 0.50), (0.0, 0.055), (0.0, 0.34), OLD * r.uniform(0.62, 0.80), skip="")
    h.shut = getattr(h, "shut", []) + [(u, w, foot, t, d + 0.11, SOOT)]
    h.flown = getattr(h, "flown", []) + [(u + w / 2 + 0.05, foot, foot + t, d + 0.15, d + 1.05, OCHRE * 0.9), (u, foot, foot + 0.55, d + 0.5, d + 1.5, vec(0.105, 0.080, 0.055))]
    return True


def mug(k, f, size, dye, r):
    """A mug that hangs by its handle."""
    g = f.on(turn=r.uniform(0, 360), roll=r.uniform(68, 84))
    k.dark.brush = plain(dye)
    k.lathe(k.dark, g, [(0.0, 0.06 * size), (0.36 * size, 0.0), (0.46 * size, 0.22 * size), (0.40 * size, 1.0 * size), (0.33 * size, 1.0 * size), (0.30 * size, 0.30 * size)], n=7)
    k.dark.brush = plain(dye * 0.7)
    for a, b in (((0.42, 0.25), (0.72, 0.35)), ((0.72, 0.35), (0.72, 0.70)), ((0.72, 0.70), (0.40, 0.80))):
        k.pole(g.at(a[0] * size, a[1] * size, 0), g.at(b[0] * size, b[1] * size, 0), 0.055 * size, plain(dye * 0.7), k.dark, 4, 1.0, ends=False, spread=0)


def mugs(k, h, clear, r):
    """Each who comes every evening has a mug of his own, on a hook under the beam over the door. Nobody drinks out of that of another."""
    s = h.side
    dyes = [vec(0.235, 0.135, 0.070), vec(0.190, 0.185, 0.175), vec(0.300, 0.255, 0.180), vec(0.120, 0.075, 0.050), vec(0.095, 0.130, 0.165), vec(0.270, 0.165, 0.060)]
    h.shut = getattr(h, "shut", [])
    for p in h.parts:
        n = min(p.feet)
        y, d, count = p.feet[n] - 0.05, p.outs[n] - 0.10, int((p.wide - 0.7) / 0.36)
        if y - 0.34 < clear:
            return False
        k.beam(s.at(p.a + 0.2, y, d), s.at(p.b - 0.2, y, d), 0.07, 0.10, p.oak * 0.8, chip=0)
        for i in range(count):
            u, size = p.a + 0.35 + (p.wide - 0.7) * (i + 0.5) / count + r.uniform(-0.03, 0.03), r.uniform(0.17, 0.24)
            f = s.frame(u, y - 0.05, d)
            k.pole(f.o, f.at(0, -0.10, 0), 0.012, plain(IRON), k.dark, 4, 1.0, ends=False, spread=0)
            mug(k, s.frame(u, y - 0.12 - 0.10, d), size, dyes[int(r.integers(len(dyes)))] * r.uniform(0.8, 1.15), r)
        h.shut.append((p.mid, p.wide - 0.6, y - 0.30, 0.16, d + 0.08, vec(0.120, 0.085, 0.055)))
    return True


def pulpit(k, h, clear, r, where=0.0):
    """The crier practises at home, on a small pulpit before his window with a lid over it that throws the voice down into the street. He has asked the
    neighbours whether they mind, and they have asked him for the prices."""
    s, wood = h.side, Carpenter(k, Mason(k))
    u, foot, d = pole_of(h, where, 0.10)
    p, wide, deep, high = part_at(h, u), 0.95, 0.88, 1.02
    # Five sides of eight, from the wall and back to it.
    ring = [(-wide, 0.0), (-wide, 0.34), (-0.42, deep), (0.42, deep), (wide, 0.34), (wide, 0.0)]
    at = lambda q, y, big=1.0: s.at(u + q[0] * big, y, d + q[1] * big)
    top = foot + high
    for i, (a, b) in enumerate(zip(ring, ring[1:])):
        way = unit(vec(*np.cross(at(b, 0) - at(a, 0), UP)))
        way = way if way @ (at(a, 0) + at(b, 0) - 2 * s.at(u, 0, d)) > 0 else -way
        k.dark.brush = plain(WOAD * 1.05)
        k.dark.quad(at(a, foot), at(b, foot), at(b, top), at(a, top), normal=way)
        k.dark.brush = plain(WOAD * 0.5)
        k.dark.quad(*(q - way * 0.05 for q in (at(a, foot), at(b, foot), at(b, top), at(a, top))), normal=-way)
        # An arch in ochre on each, as on those in the churches.
        mid, side = (at(a, 0) + at(b, 0)) / 2, unit(at(b, 0) - at(a, 0))
        half = min(0.30, float(np.linalg.norm(at(b, 0) - at(a, 0))) / 2 - 0.10)
        if half > 0.12:
            e = lambda x, y: mid + side * x + UP * y + way * 0.012
            k.dark.brush = plain(OCHRE)
            k.dark.face([e(-half, foot + 0.20), e(half, foot + 0.20), *(e(half * cos(t), foot + 0.58 + half * sin(t)) for t in np.linspace(0, pi, 7))], way, [(0, 0)] * 9)
        k.beam(at(a, top + 0.03, 1.02), at(b, top + 0.03, 1.02), 0.13, 0.08, OLD * 0.62, chip=0)
        k.beam(at(a, foot + 0.02, 1.02), at(b, foot + 0.02, 1.02), 0.12, 0.13, OLD * 0.52, chip=0)
    for q in ring[1:-1]:
        k.beam(at(q, foot - 0.02), at(q, top), 0.08, 0.08, OLD * 0.58, chip=0)
    # What carries it: a funnel of boards that comes to a knob under it, as deep as there is room for.
    drop = min(0.55, foot - 0.05 - clear)
    k.dark.brush = plain((0.030, 0.024, 0.020))
    k.dark.face([at(q, foot - 0.04) for q in ring], -UP, [(0, 0)] * len(ring))
    if drop > 0.12:
        for a, b in zip(ring, ring[1:]):
            way = unit(vec(*np.cross(at(b, 0) - at(a, 0), UP)))
            way = way if way @ (at(a, 0) + at(b, 0) - 2 * s.at(u, 0, d)) > 0 else -way
            k.tint(k.oak, OLD * 0.45, 0.15)
            k.oak.quad(at(a, foot - 0.03), at(b, foot - 0.03), at(b, foot - drop, 0.32), at(a, foot - drop, 0.32), normal=way - UP * 0.8)
        k.oak.brush = OLD * 0.35
        k.oak.face([at(q, foot - drop, 0.32) for q in ring], -UP, [(0, 0)] * len(ring))
    # The lid, that leans a little forward, with a point on it, and two stays to the wall.
    y = min(foot + 2.42, h.eave - 0.62)
    lid = [(-1.12, -0.02), (-1.12, 0.42), (-0.50, 1.08), (0.50, 1.08), (1.12, 0.42), (1.12, -0.02)]
    lean = lambda q, v: at(q, y + v - 0.10 * q[1])
    k.dark.brush = plain(OCHRE * 0.75)
    k.dark.face([lean(q, 0.0) for q in lid], -UP, [(0, 0)] * len(lid), probes=[lean(q, -0.4) for q in lid])
    for a, b in zip(lid, lid[1:]):
        way = unit(vec(*np.cross(at(b, 0) - at(a, 0), UP)))
        way = way if way @ (at(a, 0) + at(b, 0) - 2 * s.at(u, 0, d)) > 0 else -way
        k.tint(k.oak, OLD * 0.60, 0.10)
        k.oak.quad(lean(a, 0.0), lean(b, 0.0), lean(b, 0.15), lean(a, 0.15), normal=way)
        k.dark.brush = plain(WOAD * r.uniform(0.75, 0.95))
        k.dark.face([lean(a, 0.15), lean(b, 0.15), s.at(u, y + 0.52, d + 0.16)], way + UP * 1.5, [(0, 0)] * 3)
    k.dark.brush = plain(OCHRE)
    k.lathe(k.dark, s.frame(u, y + 0.46, d + 0.18), [(0.05, 0.0), (0.09, 0.09), (0.0, 0.26)], n=6)
    for way in (-1, 1):
        k.pole(s.at(u + way * 0.95, y + 0.12, d + 0.60), s.at(u + way * 1.0, y + 0.72, d + 0.03), 0.018, plain(IRON * 1.2), k.dark, 4, 1.0, ends=False, spread=0)
    seen(h, (u - 0.85, u + 0.85), (foot - 0.2, top), (d, d + deep), WOAD * 0.55)
    seen(h, (u - 1.05, u + 1.05), (y, y + 0.32), (d, d + 1.05), OCHRE * 0.75)
    h.shut += [(u + x, 0.62, foot + 0.08, 0.72, d + deep + 0.05, OCHRE * 0.9) for x in (-0.38, 0.38)]
    return True


def rims(k, h, clear, r, where=0.0):
    """The wheelwright's apprentice bends the rims at home. They come wet and hot out of the steam, are forced round the pegs, one outside the other, and
    stay there until they have forgotten that they were straight. The inmost is black with age and the outermost was a tree this spring. One has let go."""
    s = h.side
    p = part_at(h, where * h.wide)
    n = min(p.feet)
    u, y, d = where * h.wide, p.feet[n] + 1.30, p.outs[n] + 0.05
    deep, thick, legs, count = 0.10, 0.098, 0.68, 6
    if y - legs - 0.2 < clear or y + 1.4 > h.eave:
        return False
    old, new, green = vec(0.075, 0.050, 0.034), vec(0.300, 0.180, 0.085), vec(0.440, 0.315, 0.175)
    # Two boards across the wall that the pegs are in.
    for v, wide in ((y - legs + 0.10, 1.30), (y - 0.04, 1.30)):
        k.beam(s.at(u - wide, v, d - 0.03), s.at(u + wide, v, d - 0.03), 0.13, 0.05, OLD * 0.34, chip=0)

    def lath(line, tone, last):
        """One rim along the points of a line in the plane of the wall, as (along, up, out from the wall)."""
        line = [np.asarray(q, float) for q in line]
        sides = []
        for a, b in zip([line[0], *line], [*line[1:], line[-1]]):
            way = (b - a)[:2] if np.hypot(*(b - a)[:2]) > 1e-6 else sides[-1][1]
            sides.append((a, way / np.hypot(*way)))
        ways = [w for _, w in sides[1:]]
        rows = []
        for q, one, two in zip(line, [ways[0], *ways], [*ways, ways[-1]][: len(line)]):
            w = one + two
            w = w / np.hypot(*w)
            out = np.array((w[1], -w[0])) * thick / 2
            rows.append([s.at(q[0] + e * out[0], q[1] + e * out[1], q[2] + f) for e, f in ((1, 0.0), (1, deep), (-1, deep), (-1, 0.0))])
        k.oak.brush, k.oak.shift = OLD * 0 + tone / vec(0.180, 0.120, 0.075), r.uniform(0, 1, 2)
        for a, b in zip(rows, rows[1:]):
            middle = sum(a + b) / 8
            for i, e in ((0, 1), (1, 2), (2, 3)):
                q = [a[i], a[e], b[e], b[i]]
                k.oak.quad(*q, normal=sum(q) / 4 - middle)
        for row, other in ((rows[0], rows[1]), (rows[-1], rows[-2])):
            k.oak.quad(*row, normal=sum(row) - sum(other))

    loose = count - 2
    for i in range(count):
        big, share = 0.27 + 0.195 * i, i / (count - 1)
        tone = (old + (new - old) * min(1, share * 1.5) if share < 0.67 else new + (green - new) * (share - 0.67) * 3) * r.uniform(0.93, 1.06)
        ring = [(u + big * cos(a), y + big * sin(a), d) for a in np.linspace(pi, 0, 9 + i)]
        left, right = (u - big, y - legs - r.uniform(0.0, 0.07), d), (u + big, y - legs - r.uniform(0.0, 0.07), d)
        if i == loose:
            # It has sprung from its pegs on the right, and that end stands out into the street.
            half = len(ring) // 2 + 1
            ring = ring[:half] + [(u + big * 0.62, y + big * 0.98, d + 0.10), (u + big * 1.02, y + big * 0.80, d + 0.26), (u + big * 1.42, y + big * 0.50, d + 0.46)]
            lath([left, *ring], tone, True)
        else:
            lath([left, *ring, right], tone, False)
        # The pegs on both sides of each leg.
        for way in (-1, 1):
            for v in (y - legs + 0.10, y - 0.04):
                x = u + way * (big + 0.092)
                k.pole(s.at(x, v, d - 0.02), s.at(x, v, d + deep + 0.05), 0.017, OLD * 0.42, n=4, thin=0.8)
    for way in (-1, 1):
        k.pole(s.at(u + way * 0.17, y - 0.04, d - 0.02), s.at(u + way * 0.17, y - 0.04, d + deep + 0.05), 0.017, OLD * 0.42, n=4, thin=0.8)
    # From far away it is half a disc in three colours, and the wall within it, in as few steps as look round.
    h.shut = getattr(h, "shut", [])
    for big, tone, lift in ((1.29, green * 0.80, 0.0), (1.02, new * 0.80, 0.04), (0.70, old, 0.08)):
        cuts = [0.0, 0.45, 0.75, 0.94]
        for low, high in zip(cuts, cuts[1:]):
            foot = y + big * low if low else y - legs
            h.shut.append((u, 2 * big * (1 - ((low + high) / 2) ** 2) ** 0.5, foot, y + big * high - foot, d + deep + lift, tone))
    return True


def bier(k, h, clear, r, where=0.0):
    """The one who digs the graves has the bier of the parish on his wall, for there is no room for it in the church. Over it hangs the pall to dry, and
    it has hung there on most days this winter."""
    s = h.side
    u, foot, d = pole_of(h, where, 0.0)
    p = part_at(h, u)
    # The bier: two long poles, slats between them, and four short legs that stand out to the street.
    y, half, high = foot + 1.02, 1.30, 0.66
    for v in (y, y + high):
        k.pole(s.at(u - half - 0.42, v, d + 0.20), s.at(u + half + 0.42, v + 0.02, d + 0.20), 0.042, OLD * 0.72, n=6, thin=0.95)
        for way in (-1, 1):
            k.beam(s.at(u + way * half * 0.80, v, d + 0.20), s.at(u + way * half * 0.80, v, d + 0.52), 0.07, 0.07, OLD * 0.66, chip=0)
            k.beam(s.at(u + way * half * 1.0, v - 0.07, d + 0.0), s.at(u + way * half * 1.0, v - 0.05, d + 0.30), 0.06, 0.05, plain(IRON), m=k.dark, chip=0, spread=0)
    for x in np.linspace(-half, half, 8):
        k.plain(k.oak, s.frame(u + x, y, d + 0.20), (-0.07, 0.07), (0.0, high), (-0.02, 0.02), OLD * r.uniform(0.60, 0.78), skip="ud")
    for way in (-1, 1):
        k.beam(s.at(u + way * half * 0.80, y, d + 0.49), s.at(u + way * half * 0.80, y + high, d + 0.49), 0.05, 0.05, OLD * 0.6, chip=0)
    # The pall, over a pole under the eaves, in folds.
    n = h.levels - 1
    _, over, off = pole_of(h, where, 0.0, n)
    top, low, wide = h.eave - 0.55, y + high + 0.42, 1.02
    off = off + 0.34
    k.pole(s.at(u - wide - 0.30, top + 0.03, off), s.at(u + wide + 0.30, top + 0.05, off), 0.036, OLD * 0.55, n=5)
    for way in (-1, 1):
        k.pole(s.at(u + way * (wide + 0.16), top - 0.10, off - 0.62), s.at(u + way * (wide + 0.16), top + 0.02, off + 0.10), 0.036, OLD * 0.5, n=5)
    cols, rows = 12, 6
    phase = r.uniform(0, 6)
    fold = lambda i, j: 0.075 * sin(2.15 * i + phase) * (0.25 + 0.75 * j / rows)
    hem = lambda i: low + 0.035 * sin(1.3 * i + phase)
    point = lambda i, j: s.at(u - wide + 2 * wide * i / cols, top + 0.05 + (hem(i) - top) * j / rows, off + 0.05 + fold(i, j))
    dark, pale = vec(0.040, 0.036, 0.050), vec(0.330, 0.305, 0.250)
    for i in range(cols):
        for j in range(rows):
            # A pale border along three sides.
            edge = i in (1, cols - 2) and j < rows - 1 or j == rows - 2 and 0 < i < cols - 1
            dye = pale if edge else dark
            quad = [(i, j + 1), (i + 1, j + 1), (i + 1, j), (i, j)]
            tones = [0.88 + 0.30 * cos(2.15 * a + phase) for a, _ in quad]
            for way in (1, -1):
                k.dark.brush = plain(dye * (1.0 if way > 0 else 0.6))
                k.dark.face([point(*q) + s.out * 0.004 * way for q in quad], s.out * way, [(0, 0)] * 4, tones=tones)
    h.shut = getattr(h, "shut", []) + [(u, 2 * wide, low, top - low, off + 0.08, vec(0.085, 0.078, 0.082)), (u, 2 * half + 0.8, y - 0.03, high + 0.06, d + 0.24, vec(0.105, 0.078, 0.052))]
    h.shut += [(u + way * wide * 0.78, wide * 0.17, low + 0.3, top - low - 0.3, off + 0.11, pale * 0.9) for way in (-1, 1)]
    return True


def pots(k, h, clear, r, where=0.36):
    """The boy who hates the water has got himself a stove, and it draws through nine crocks without bottoms that stand on each other before the eaves,
    since nobody would let him make a hole in the roof."""
    s = h.side
    u, foot, d = pole_of(h, where, 0.52)
    out = d + 0.55 + 0.46
    glazes = [vec(0.265, 0.150, 0.080), vec(0.165, 0.110, 0.070), vec(0.300, 0.230, 0.140), vec(0.125, 0.120, 0.080), vec(0.225, 0.115, 0.065), vec(0.090, 0.110, 0.125)]
    # From the wall and out, two that lie. Then up, and none stands quite over the one below it.
    k.dark.brush = plain(glazes[1])
    f = s.frame(u, foot, d - 0.05).on(pitch=78)
    k.lathe(k.dark, f, [(0.15, 0.0), (0.20, 0.16), (0.19, 0.44), (0.14, 0.58), (0.16, 0.62)], n=9)
    k.dark.brush = plain(glazes[2] * 0.85)
    k.lathe(k.dark, f.on(0.0, 0.55, 0.0, roll=3), [(0.14, 0.0), (0.21, 0.14), (0.19, 0.42), (0.13, 0.52)], n=9)
    x, y, z, lean = u, foot - 0.04, out, 0.0
    top = min(h.eave + h.rise - 0.5, h.eave + 2.05)
    marks, i = [], 0
    while y < top - 0.2:
        size, tall = r.uniform(0.86, 1.18), r.uniform(0.50, 0.66)
        lean = r.uniform(-9, 9)
        f = s.frame(x, y, z).on(roll=lean, pitch=r.uniform(-5, 5))
        # It gets blacker towards its mouth.
        dark = min(0.86, max(0.0, (y - foot) / (top - foot)) ** 1.5)
        dye = glazes[i % len(glazes)] * (1 - dark) + SOOT * dark
        k.dark.brush = plain(dye * r.uniform(0.9, 1.1))
        shape = [[(0.15, -0.05), (0.215, 0.18), (0.200, 0.62), (0.150, 0.86), (0.175, 1.0)], [(0.16, -0.05), (0.190, 0.10), (0.185, 0.82), (0.165, 1.0)], [(0.13, -0.05), (0.235, 0.40), (0.225, 0.60), (0.135, 0.90), (0.165, 1.0)]][i % 3]
        k.lathe(k.dark, f, [(a * size, b * tall) for a, b in shape], n=9)
        # Clay round the seam.
        k.dark.brush = plain(vec(0.180, 0.140, 0.095) * (1 - 0.7 * dark))
        k.lathe(k.dark, f, [(0.17 * size + 0.02, -0.055), (0.165 * size + 0.035, 0.0), (0.16 * size + 0.01, 0.055)], n=8)
        marks.append((x, y, dye))
        tip = f.at(0, tall, 0)
        x, y, z = float((tip - s.o) @ s.along), float(tip[1]), float((tip - s.o) @ s.out)
        x, z = x + (u - x) * 0.25, z + (out - z) * 0.4
        i += 1
    k.dark.brush = plain(SOOT * 0.6)
    k.dark.face([s.frame(x, y - 0.015, z).at(0.15 * cos(a), 0, 0.15 * sin(a)) for a in np.linspace(0, 2 * pi, 9)[:-1]], UP, [(0, 0)] * 8)
    # A flat stone on three pegs over the last one, against the rain.
    k.plain(k.cut, s.frame(x, y + 0.17, z).on(roll=5), (-0.30, 0.32), (0.0, 0.055), (-0.27, 0.29), vec(0.55, 0.52, 0.47), skip="")
    for a in (0.4, 2.5, 4.6):
        k.pole(s.frame(x, y - 0.02, z).at(0.14 * cos(a), 0, 0.14 * sin(a)), s.frame(x, y + 0.19, z).at(0.15 * cos(a), 0, 0.15 * sin(a)), 0.022, plain(IRON), k.dark, 4, 1.0, ends=False, spread=0)
    # What holds it: a shelf under the first, and two arms with a rope round.
    k.beam(s.at(u - 0.17, foot - 0.16, d - 0.2), s.at(u - 0.17, foot - 0.16, out + 0.26), 0.10, 0.14, OLD * 0.55, chip=0)
    k.beam(s.at(u + 0.17, foot - 0.16, d - 0.2), s.at(u + 0.17, foot - 0.16, out + 0.26), 0.10, 0.14, OLD * 0.55, chip=0)
    k.plain(k.oak, s.frame(u, foot - 0.09, out), (-0.32, 0.32), (0.0, 0.05), (-0.30, 0.28), OLD * 0.62)
    for way in (-1, 1):
        k.beam(s.at(u + way * 0.17, foot - 0.62, d + 0.0), s.at(u + way * 0.17, foot - 0.20, out - 0.25), 0.09, 0.10, OLD * 0.5, chip=0)
    if foot - 0.62 < clear:
        return False
    for t in (0.36,):
        v = foot + (top - foot) * t
        for way in (-1, 1):
            k.pole(s.at(u + way * 0.30, v, d - 0.1), s.at(u + way * 0.26, v + 0.03, out + 0.30), 0.032, OLD * 0.5, n=5)
        k.rope([s.at(u - 0.28, v + 0.03, out + 0.24), s.at(u, v + 0.02, out + 0.30), s.at(u + 0.28, v + 0.03, out + 0.24)], 0.02, base=HEMP, n=4)
    mean = np.mean([dye for *_, dye in marks[: len(marks) // 2]], 0)
    for low, high, dye in ((foot - 0.1, foot + (top - foot) * 0.55, mean), (foot + (top - foot) * 0.55, y + 0.2, mean * 0.35)):
        seen(h, (u - 0.19, u + 0.19), (low, high), (out - 0.19, out + 0.19), dye * 0.9)
    return True


def ribs(k, h, clear, r, *more):
    """The ribs of an old river barge, set between the houses to hold them apart. They are why the street has its name, or the other way about.
    `more` is, for each of them, where along the house and how high over its floor it leaves the wall."""
    s, wide = h.side, h.street.width
    n = 9
    h.flown = getattr(h, "flown", [])
    for u, y, rise in more:
        lean = r.uniform(-0.05, 0.05)
        # It starts and ends in the walls behind the fronts.
        at = lambda t: s.at(u + lean * t, y + rise * sin(pi * t) ** 0.8, -0.12 + (wide + 0.24) * t)
        t = np.linspace(0, 1, n)
        for a, b in zip(t, t[1:]):
            k.beam(at(a), at(b), 0.15 - 0.03 * abs(a + b - 1), 0.24, OLD * r.uniform(0.30, 0.38), chip=0, ends=False, spread=0.05)
        # The nails of the planks that were on it.
        for e in np.linspace(0.18, 0.82, 6):
            k.pole(at(e) + UP * 0.10, at(e) + UP * 0.19, 0.022, OLD * 0.62, n=4, ends=False)
        for a, b in ((0.0, 0.33), (0.33, 0.67), (0.67, 1.0)):
            v = y + rise * sin(pi * (a + b) / 2) ** 0.8
            h.flown.append((u, v - 0.13, v + 0.13, -0.1 + wide * a, -0.1 + wide * b + 0.05, vec(0.050, 0.038, 0.027)))
    return True


def horn(k, root, side, up, out, long, r):
    """One horn from the root: outwards, forwards and up at the tip."""
    way = lambda t: root + side * long * 0.62 * sin(1.35 * t) + up * long * (0.10 * t + 0.62 * t * t) + out * long * 0.34 * sin(2.1 * t)
    t = np.linspace(0, 1, 5)
    for i, (a, b) in enumerate(zip(t, t[1:])):
        thick = long * 0.085
        dye = (BONE, BONE * 0.82, vec(0.175, 0.140, 0.100), vec(0.050, 0.042, 0.038))[i]
        k.pole(way(a), way(b), thick * (1 - 0.86 * a), plain(dye), k.dark, 5, (1 - 0.86 * b) / (1 - 0.86 * a), ends=False, spread=0.05)


def horns(k, h, clear, r):
    """The master of the shambles has kept the horns of every ox that he was sorry to kill. The greatest pair was that of the first."""
    s = h.side
    h.shut = getattr(h, "shut", [])
    for p in h.parts:
        n = min(p.feet)
        y, d, count = p.feet[n] + 0.15, p.outs[n] + 0.10, int((p.wide - 0.4) / 1.02)
        for i in range(count):
            u, long = p.a + 0.2 + (p.wide - 0.4) * (i + 0.5) / count, r.uniform(0.42, 0.60)
            k.plain(k.oak, s.frame(u, y, d - 0.02), (-0.13, 0.13), (-0.09, 0.15), (-0.05, 0.03), OLD * 0.42, skip="b")
            for way in (-1, 1):
                horn(k, s.at(u + way * 0.07, y + 0.04, d), s.along * way, UP, s.out, long, r)
            h.shut.append((u, long * 1.25, y + 0.05, long * 0.55, d + 0.12, vec(0.185, 0.160, 0.120)))
        # The great one, under the point of the gable.
        if hasattr(p, "front") and not h.across:
            y, d = h.eave + min(h.rise, p.wide / 2) * 0.52, p.front + 0.10
            k.plain(k.dark, s.frame(p.mid, y, d), (-0.17, 0.17), (-0.40, 0.20), (-0.06, 0.05), plain(BONE * 0.9), skip="b", spread=0.03)
            paint(k, s, [(p.mid - 0.10, y - 0.40), (p.mid + 0.10, y - 0.40), (p.mid + 0.07, y - 0.72), (p.mid - 0.07, y - 0.72)], d + 0.04, BONE * 0.85)
            for way in (-1, 1):
                paint(k, s, [(p.mid + way * 0.06, y - 0.18), (p.mid + way * 0.14, y - 0.20), (p.mid + way * 0.13, y - 0.08), (p.mid + way * 0.07, y - 0.09)], d + 0.056, SOOT)
                horn(k, s.at(p.mid + way * 0.15, y + 0.08, d), s.along * way, UP, s.out * 0.8, 1.15, r)
            h.shut.append((p.mid, 0.34, y - 0.7, 0.9, d + 0.05, BONE * 0.8))
    return True


def henhouse(k, h, clear, r, u0, u1):
    """The old furnace hand has found a hen, and nobody will own to her. While they ask from door to door she has a house of her own on the wall, with a
    ladder that lies flat along it. `u0` is where the ladder begins and `u1` where she lives."""
    s = h.side
    way = 1 if u1 > u0 else -1
    low, y = 0.52, max(clear + 0.12, 2.74)
    f = Side(s.at(u1, y, 0), s.along * way, s.out)
    wide, high, deep = 0.92, 0.66, 0.58
    # The box, of three kinds of boards, and its door.
    for i in range(4):
        v0, v1 = high * i / 4, high * (i + 1) / 4 - 0.006
        k.plain(k.oak, f.frame(0, 0, 0), (0.0, wide), (v0, v1), (deep - 0.03, deep), OLD * r.uniform(0.60, 1.0), skip="b")
        for a, b, out in ((-0.002, 0.028, -1), (wide - 0.028, wide + 0.002, 1)):
            k.plain(k.oak, f.frame(0, 0, 0), (a, b), (v0, v1), (0.0, deep - 0.03), OLD * r.uniform(0.55, 0.9), skip="b")
    k.plain(k.oak, f.frame(0, 0, 0), (-0.03, wide + 0.03), (-0.035, 0.0), (0.0, deep + 0.03), OLD * 0.5, skip="b")
    paint(k, f, [(0.40 + 0.13 * cos(t), 0.27 + 0.16 * sin(t)) for t in np.linspace(0, 2 * pi, 11)[:-1]], deep + 0.006, SOOT, lit=0.05)
    k.plain(k.dark, f.frame(0, 0, 0), (0.62, 0.86), (0.10, 0.46), (deep + 0.002, deep + 0.022), plain(OCHRE * 0.9), skip="b")
    k.pole(f.at(0.40, 0.07, deep), f.at(0.40, 0.07, deep + 0.17), 0.016, OLD * 0.8, n=4)
    # Straw in the hole.
    for _ in range(9):
        q = f.at(0.40 + r.uniform(-0.09, 0.09), 0.14, deep)
        k.pole(q, q + s.out * r.uniform(0.05, 0.12) - UP * r.uniform(0.0, 0.10) + s.along * r.uniform(-0.05, 0.05), 0.006, plain(STRAW * 1.2), k.dark, 3, 1.0, ends=False, spread=0.1)
    # A roof of two slopes, with a thatch of the same straw.
    peak = high + 0.34
    for a, b in ((-0.10, wide / 2), (wide + 0.10, wide / 2)):
        q = [f.at(a, high - 0.06, 0.0), f.at(a, high - 0.06, deep + 0.10), f.at(b, peak, deep + 0.10), f.at(b, peak, 0.0)]
        side = -s.along * way if b > a else s.along * way
        k.dark.brush = plain(STRAW * r.uniform(0.62, 0.72))
        k.dark.quad(*(e + UP * 0.05 for e in q), normal=side + UP * 1.4)
        k.dark.brush = plain(STRAW * 0.30)
        k.dark.quad(*q, normal=-side - UP * 1.4)
        k.dark.brush = plain(STRAW * 0.85)
        k.dark.quad(q[1], q[1] + UP * 0.05, q[2] + UP * 0.05, q[2], normal=s.out)
        k.dark.quad(q[0], q[1], q[1] + UP * 0.05, q[0] + UP * 0.05, normal=side - UP * 0.3)
    k.oak.brush = OLD * 0.62
    k.oak.face([f.at(0, high - 0.03, deep - 0.01), f.at(wide, high - 0.03, deep - 0.01), f.at(wide / 2, peak, deep - 0.01)], s.out, [(0, 0), (0.9, 0), (0.45, 0.3)])
    for x in (0.10, wide - 0.10):
        k.beam(f.at(x, -0.06, 0.0), f.at(x, -0.06, deep), 0.06, 0.08, OLD * 0.45, chip=0)
    # The ladder: a board on edge along the wall, with cleats, that comes up to a perch beside the box.
    a, b = s.at(u0, low, FLAT / 2), s.at(u1 - way * 0.02, y + 0.02, FLAT / 2)
    run = b - a
    k.beam(a, b, FLAT - 0.02, 0.045, OLD * 0.72, chip=0)
    count = int(np.linalg.norm(run) / 0.24)
    for i in range(1, count):
        q = a + run * i / count
        k.beam(q + UP * 0.035 - s.out * (FLAT / 2 - 0.012), q + UP * 0.035 + s.out * (FLAT / 2 - 0.006), 0.035, 0.03, OLD * 0.9, chip=0)
    for t in (0.12, 0.5, 0.88):
        q = a + run * t
        k.beam(q - UP * 0.03 - s.out * 0.06, q - UP * 0.21 - s.out * 0.06, 0.05, 0.05, OLD * 0.5, chip=0, up=s.out)
    k.plain(k.oak, f.frame(0, 0, 0), (-0.02, 0.0), (-0.03, 0.03), (0.0, FLAT), OLD * 0.8)
    seen(h, tuple(sorted((u1, u1 + way * wide))), (y, y + peak), (0.0, deep), vec(0.170, 0.128, 0.075))
    return True


def scales(k, h, clear, r, where=0.0):
    """He who makes the beams of the Tallage shows what he can do: five beams that hang in each other from the point of his gable, and each is level,
    whatever wind there is. The least has a pan no larger than a thumb."""
    s = h.side
    u, _, _ = pole_of(h, where, 0.0)
    p = part_at(h, u)
    d, y = p.front + 0.62, h.eave + 1.15
    k.beam(s.at(u, y + 0.10, d - 1.4), s.at(u, y + 0.16, d + 0.16), 0.15, 0.18, OLD * 0.55, chip=0)
    h.shut = getattr(h, "shut", [])

    def line(a, b):
        k.pole(a, b, 0.011, plain(IRON * 1.8), k.dark, 3, 1.0, ends=False, spread=0)

    def pan(x, top, long, size, dye):
        """A round pan in three cords."""
        for e in range(3):
            q = 2 * pi * e / 3 + 0.5
            line(s.at(x, top, d), s.at(x + size * cos(q), top - long, d + size * sin(q)))
        k.dark.brush = plain(dye)
        f = s.frame(x, top - long, d)
        k.lathe(k.dark, f, [(0.0, -0.24 * size), (0.62 * size, -0.20 * size), (1.0 * size, 0.0)], n=10)
        k.dark.brush = plain(dye * 0.75)
        k.lathe(k.dark, f, [(1.0 * size, 0.012), (0.6 * size, -0.17 * size), (0.0, -0.20 * size)], n=10)
        h.shut.append((x, 2 * size, top - long - 0.2 * size, 0.24 * size + 0.04, d, dye * 0.8))

    def beam(x, top, half, left):
        """A beam that hangs by its middle. On one side is a pan, and on the other the next beam."""
        hang = 0.30 * half + 0.10
        line(s.at(x, top, d), s.at(x, top - hang, d))
        v, dye = top - hang, (BRASS if left % 2 else RUSTY * 1.5)
        for way in (-1, 1):
            for a, b, thick in ((0.0, 0.5, 0.060), (0.5, 1.0, 0.040)):
                bow = lambda t: 0.06 * half * (1 - t) ** 2
                size = max(0.022, thick * (0.55 + 0.45 * half))
                k.beam(s.at(x + way * half * a, v + bow(a), d), s.at(x + way * half * b, v + bow(b), d), size * 0.7, size, plain(dye), m=k.dark, chip=0, spread=0.04)
        k.dark.brush = plain(dye * 0.9)
        k.lathe(k.dark, s.frame(x, v + 0.02, d), [(0.0, 0.0), (0.05 * half + 0.02, 0.03), (0.016, 0.20 * half + 0.04), (0.0, 0.24 * half + 0.05)], n=6)
        k.plain(k.dark, s.frame(x, v, d), (-0.014, 0.014), (-0.26 * half - 0.05, 0.0), (-0.012, 0.012), plain(dye * 0.6), spread=0)
        h.shut.append((x, 2 * half, v - 0.04, 0.10, d, dye * 0.8))
        side = 1 if left % 2 else -1
        size = 0.30 * half + 0.03
        pan(x - side * half, v, 0.95 * half + 0.12, size, dye * r.uniform(0.95, 1.1))
        if left > 1:
            beam(x + side * half, v, half * 0.66, left - 1)
        else:
            pan(x + side * half, v, 0.95 * half + 0.12, size, dye)

    beam(u, y + 0.02, 1.50, 5)
    return True


def chute(k, h, clear, r, u0, u1):
    """A slide for sacks, from the hatch in the uppermost storey down across the whole front to over the cart. It is worn so smooth that children have
    asked. `u0` is where it begins and `u1` where it ends."""
    s, n = h.side, h.levels - 1
    p = part_at(h, u0)
    d = out_of(h, n) + 0.42
    top, low = p.feet[n] + 0.62, max(clear + 0.35, h.under["street"] + 3.74)
    a, b = s.at(u0, top, d), s.at(u1, low, d)
    way = unit(b - a)
    over = unit(np.cross(s.out, way) * (1 if np.cross(s.out, way)[1] > 0 else -1))
    g = Side(a, way, s.out)
    long, half, high = float(np.linalg.norm(b - a)), 0.31, 0.26
    at = lambda t, x, v: a + way * t + s.out * x + over * v
    # Its floor in lengths, pale where the sacks go, and two sides of boards.
    cuts = np.linspace(0, long, max(3, round(long / 1.5)) + 1)
    for t0, t1 in zip(cuts, cuts[1:]):
        t1 -= 0.01
        tone = OLD * r.uniform(0.86, 1.0)
        k.oak.brush, k.oak.shift = tone * 1.35, r.uniform(0, 1, 2)
        k.oak.quad(at(t0, -half, 0), at(t0, half, 0), at(t1, half, 0), at(t1, -half, 0), normal=over)
        k.oak.brush = tone * 0.42
        k.oak.quad(at(t0, -half, -0.05), at(t0, half, -0.05), at(t1, half, -0.05), at(t1, -half, -0.05), normal=-over)
        for x in (-half, half):
            k.tint(k.oak, tone * 0.72, 0.12)
            e = 0.02 if x > 0 else -0.02
            k.oak.quad(at(t0, x + e, -0.07), at(t1, x + e, -0.07), at(t1, x + e, high), at(t0, x + e, high), normal=s.out * np.sign(x), long=0)
            k.oak.quad(at(t0, x - e, 0.0), at(t1, x - e, 0.0), at(t1, x - e, high), at(t0, x - e, high), normal=-s.out * np.sign(x), long=0)
            k.oak.quad(at(t0, x - e, high), at(t1, x - e, high), at(t1, x + e, high), at(t0, x + e, high), normal=over, long=0)
        k.beam(at(t0 + 0.05, -half - 0.05, -0.09), at(t0 + 0.05, half + 0.05, -0.09), 0.08, 0.08, OLD * 0.5, chip=0)
    # The lip at its end throws them a little outwards.
    k.oak.brush = OLD * 1.1
    k.oak.quad(at(long, -half, 0), at(long, half, 0), at(long + 0.42, half + 0.03, 0.16), at(long + 0.42, -half - 0.03, 0.16), normal=over)
    k.oak.brush = OLD * 0.4
    k.oak.quad(at(long, -half, -0.02), at(long, half, -0.02), at(long + 0.42, half + 0.03, 0.14), at(long + 0.42, -half - 0.03, 0.14), normal=-over)
    # It lies on brackets, one from each storey that it goes past, and hangs in a rope at its foot.
    for t in np.linspace(0.8, long - 0.5, 5):
        q = at(t, 0, -0.14)
        u, y = float((q - s.o) @ s.along), float(q[1])
        q = part_at(h, u)
        wall = max((q.outs[m] for m in q.outs if q.feet[m] < y), default=0.0)
        k.beam(s.at(u, y - 0.03, wall - 0.1), s.at(u, y - 0.03, d + half + 0.06), 0.12, 0.13, p.oak * 0.85, chip=0)
        if y - 0.62 > clear:
            k.beam(s.at(u, y - 0.60, wall), s.at(u, y - 0.08, d + 0.10), 0.09, 0.10, p.oak * 0.8, chip=0)
    # A sack that has stopped half-way.
    f = Side(at(long * 0.42, 0, 0), way, over).frame(0, 0, 0)
    k.sack.brush, k.sack.shift = opposite.SACKING * 1.6, r.uniform(0, 1, 2)
    g = s.frame(float((f.o - s.o) @ s.along), float(f.o[1]) + 0.21, d).on(roll=np.degrees(np.arctan2(way[1], way @ s.along)) + 90)
    k.lathe(k.sack, g, [(0.0, -0.42), (0.20, -0.40), (0.25, -0.15), (0.23, 0.18), (0.11, 0.38), (0.05, 0.44), (0.09, 0.52), (0.0, 0.50)], n=8)
    # From far away it goes down in as many pieces as the eye needs to see that it slopes.
    count = 9
    for i in range(count):
        t = (i + 0.5) / count
        h.shut = getattr(h, "shut", []) + [(u0 + (u1 - u0) * t, abs(u1 - u0) / count + 0.04, top + (low - top) * t - abs(top - low) / count / 2 - 0.12, abs(top - low) / count + 0.30, d + half, vec(0.165, 0.125, 0.082))]
    return True


def bird(k, f, size, dye, r):
    """A bird of clay, as a child makes one: a lump, a head pinched out of it, a beak and a tail."""
    k.dark.brush = plain(dye)
    q = f.on(turn=r.uniform(-35, 35), pitch=0)
    k.lathe(k.dark, q, [(0.0, 0.0), (0.30 * size, 0.04 * size), (0.42 * size, 0.30 * size), (0.30 * size, 0.60 * size), (0.0, 0.68 * size)], n=7)
    g = q.on(0, 0.62 * size, 0.18 * size)
    k.lathe(k.dark, g, [(0.0, -0.12 * size), (0.21 * size, 0.06 * size), (0.17 * size, 0.24 * size), (0.0, 0.32 * size)], n=6)
    k.dark.brush = plain(dye * 0.7)
    k.dark.face([g.at(-0.07 * size, 0.09 * size, 0.17 * size), g.at(0.07 * size, 0.09 * size, 0.17 * size), g.at(0, 0.06 * size, 0.42 * size)], UP + q.z * 0.2, [(0, 0)] * 3)
    k.dark.face([g.at(-0.07 * size, 0.09 * size, 0.17 * size), g.at(0.07 * size, 0.09 * size, 0.17 * size), g.at(0, 0.06 * size, 0.42 * size)], -UP + q.z * 0.2, [(0, 0)] * 3)
    k.dark.brush = plain(dye * 0.85)
    for way in (1, -1):
        k.dark.face([q.at(-0.12 * size, 0.36 * size, -0.34 * size), q.at(0.12 * size, 0.36 * size, -0.34 * size), q.at(0.20 * size, 0.62 * size, -0.82 * size), q.at(-0.20 * size, 0.62 * size, -0.82 * size)], (UP - q.z * -0.4) * way, [(0, 0)] * 4)


def birds(k, h, clear, r, count=None):
    """An errand child of ten has a bird of clay in the pocket. These are the others: they sit in a row on the beam, as swallows do in autumn, and one of
    them is blue. The neighbour in the next house got one."""
    s = h.side
    h.shut = getattr(h, "shut", [])
    for p in h.parts:
        n = min(p.feet)
        y, d = p.feet[n] + 0.35, p.outs[n]
        if count:
            u = p.mid + 0.8
            k.plain(k.oak, s.frame(u, y, d), (-0.22, 0.22), (-0.04, 0.0), (0.0, 0.26), OLD * 0.6, skip="b")
            bird(k, s.frame(u, y, d + 0.15), 0.24, CLAY * 1.1, r)
            return True
        k.plain(k.oak, s.frame(p.mid, y, d), (-p.wide / 2 + 0.05, p.wide / 2 - 0.05), (-0.045, 0.0), (0.02, 0.27), OLD * 0.55, skip="b")
        room = p.a + 0.30
        blue, i = int((p.wide - 0.6) / 0.33 * 0.6), 0
        while room < p.b - 0.28:
            size = r.uniform(0.20, 0.30)
            dye = WOAD * 1.5 if i == blue else CLAY * r.uniform(0.72, 1.25) * vec(1, r.uniform(0.92, 1.12), r.uniform(0.9, 1.15))
            bird(k, s.frame(room, y, d + 0.15), size, dye, r)
            h.shut.append((room, size * 0.75, y, size * 0.9, d + 0.18, dye * 0.8))
            # A gap here and there, for some were sold.
            room += r.uniform(0.27, 0.37) + (0.34 if r.random() < 0.12 else 0.0)
            i += 1
    return True


def stripes(k, h, clear, r):
    """He who weighs for the city sees a sack and no longer a figure. His daughter has had the house boarded in black and white, a hand's breadth broad
    and more, so that he finds his own door from the end of the street."""
    s, broad = h.side, 0.46
    black, white = vec(0.040, 0.036, 0.033), vec(0.390, 0.370, 0.320)
    for p in h.parts:
        for n in sorted(p.outs):
            out, foot = p.outs[n], p.feet[n] + 0.12
            head = (p.feet[n + 1] if n + 1 in p.outs else h.eave - 0.08) - 0.02
            d, patches = out + 0.115, []
            holes = [(u - w / 2 - 0.09, u + w / 2 + 0.09, f - 0.09, f + t + 0.09) for u, f, w, t, e, _ in h.panes if p.a < u < p.b and foot < f < head and abs(e - (out - 0.065)) < 0.02]
            frames = []
            for a, b, lo, hi in sorted(holes):
                if frames and a - frames[-1][1] < 0.2 and frames[-1][2:] == [lo, hi]:
                    frames[-1][1] = b
                else:
                    frames.append([a, b, lo, hi])
            rows = max(2, round((head - foot) / broad))
            tall = (head - foot) / rows
            for j in range(rows):
                low, high, dye = foot + tall * j, foot + tall * (j + 1), white if (j + n) % 2 else black
                gone = sorted((a, b, lo, hi) for a, b, lo, hi in holes if lo < high and hi > low)
                at, pieces = p.a, []
                for a, b, lo, hi in gone:
                    if a > at:
                        pieces.append((at, a, low, high))
                    # Over and under the window, where it does not take the whole of the row.
                    for v0, v1 in ((low, min(high, lo)), (max(low, hi), high)):
                        if v1 - v0 > 0.03:
                            pieces.append((max(a, at), b, v0, v1))
                    at = max(at, b)
                pieces.append((at, p.b, low, high))
                for a, b, v0, v1 in pieces:
                    if b - a < 0.02:
                        continue
                    parts = max(1, round((b - a) / 2.2))
                    for i in range(parts):
                        x0, x1 = a + (b - a) * i / parts, a + (b - a) * (i + 1) / parts
                        # The rain has run over the white ones, most of all at their foot.
                        t = r.uniform(0.86, 1.05)
                        sheet(k, s, (x0 + 0.003, x1 - 0.003), (v0 + 0.004, v1 - 0.004), d, dye * t, lit=0.35, tones=[0.84, 0.84, 1.03, 1.03] if dye is white else None)
                    if v0 == low:
                        k.dark.brush = plain(dye * 0.35)
                        k.dark.quad(s.at(a, v0 + 0.004, d), s.at(b, v0 + 0.004, d), s.at(b, v0 + 0.004, d - 0.10), s.at(a, v0 + 0.004, d - 0.10), normal=-UP)
                # From far off too the windows look out between the boards, those beside each other as one.
                at = p.a
                for a, b, lo, hi in frames:
                    if lo < high and hi > low:
                        patches += [(at, a, low, high, dye * 0.90)] + [(a, b, v0, v1, dye * 0.90) for v0, v1 in ((low, lo), (hi, high)) if v1 - v0 > 0.05]
                        at = b
                patches.append((at, p.b, low, high, dye * 0.90))
            for a, b, lo, hi in holes:
                for u in (a, b):
                    k.plain(k.oak, s.frame(u, lo, d), (-0.05, 0.05), (0.0, hi - lo), (-0.14, 0.03), p.oak * 1.1, skip="b")
                k.plain(k.oak, s.frame((a + b) / 2, 0, d), (a - (a + b) / 2, b - (a + b) / 2), (lo - 0.05, lo + 0.05), (-0.14, 0.04), p.oak * 1.1, skip="b")
                k.plain(k.oak, s.frame((a + b) / 2, 0, d), (a - (a + b) / 2, b - (a + b) / 2), (hi - 0.05, hi + 0.05), (-0.14, 0.04), p.oak * 1.1, skip="b")
            for e, way in ((p.a, -1), (p.b, 1)):
                k.plain(k.oak, s.frame(e - way * 0.05, foot, d), (-0.07, 0.07), (0.0, head - foot), (-0.14, 0.03), p.oak * 0.95, skip="b")
            h.shut = getattr(h, "shut", []) + [((a + b) / 2, b - a, low, high - low, out + 0.05, dye * 0.72) for a, b, low, high, dye in patches]
            h.striped = holes
    return True


def shells(k, h, clear, r):
    """The widow who sells fish has a string of nutshells round one wrist, and this is where the rest of them are: a curtain before the whole front, from
    the gable to over the door. One hears from the wind in it what tomorrow will be."""
    s = h.side
    h.shut = getattr(h, "shut", [])
    p = h.parts[0]
    d, low = p.front + 0.38, clear + 0.10
    apart = 0.235
    count = int((p.wide - 0.5) / apart)
    slope = lambda u: h.eave + min(h.rise, p.wide / 2 * 1.3) * (1 - abs(u - p.mid) / (p.wide / 2)) - 0.42
    # Two bars that follow the gable, and the strings in them.
    for way in (-1, 1):
        a, b = p.mid + way * (p.wide / 2 - 0.12), p.mid
        k.pole(s.at(a, slope(a), d), s.at(b, slope(b), d), 0.032, OLD * 0.5, n=5)
    for u in (p.mid - p.wide * 0.33, p.mid, p.mid + p.wide * 0.33):
        k.beam(s.at(u, slope(u) + 0.05, d - 0.7), s.at(u, slope(u) + 0.05, d + 0.08), 0.08, 0.09, OLD * 0.45, chip=0)
    hem = lambda u: low + 0.55 * abs(sin(2.4 * (u - p.mid))) + 0.12 * cos(5.0 * u)
    for i in range(count):
        u = p.a + 0.25 + (p.wide - 0.5) * (i + 0.5) / count
        top, foot = slope(u) - 0.02, hem(u)
        side = r.uniform(-0.03, 0.03)
        k.pole(s.at(u, top, d), s.at(u + side, foot, d), 0.007, plain(HEMP * 0.9), k.dark, 3, 1.0, ends=False, spread=0)
        v = foot
        while v < top - 0.15:
            size = r.uniform(0.036, 0.056)
            q = s.at(u + side * (top - v) / (top - foot), v, d)
            k.dark.brush = plain((vec(0.300, 0.190, 0.095) if r.random() < 0.78 else vec(0.150, 0.080, 0.045)) * r.uniform(0.75, 1.15))
            ends = [q + UP * size * 1.15, q - UP * size * 1.15]
            belt = [q + s.along * size * cos(a) + s.out * size * sin(a) for a in (0.3, 0.3 + 2 * pi / 3, 0.3 + 4 * pi / 3)]
            for one, two in zip(belt, belt[1:] + belt[:1]):
                for e in ends:
                    k.dark.face([one, two, e], one + two + e - 3 * q, [(0, 0)] * 3)
            v += r.uniform(0.17, 0.27)
    wide = (p.wide - 0.5) / 12
    for i in range(12):
        u = p.a + 0.25 + wide * (i + 0.5)
        # Between them one sees the wall, so from far away each is a third as broad as its place.
        h.shut.append((u, wide * 0.34, hem(u), slope(u) - hem(u), d, vec(0.190, 0.125, 0.070)))
    return True


def chest(k, h, clear, r, where=0.0):
    """The one who lends money keeps what he lends in a chest over the street, on four chains, where the whole quarter can see that nobody takes it down.
    Some say that it is empty."""
    s = h.side
    u, y, d = pole_of(h, where, 1.35, h.levels - 1)
    p, tip = part_at(h, u), d + 1.12
    for way in (-1, 1):
        k.beam(s.at(u + way * 0.62, y, d - 0.3), s.at(u + way * 0.62, y + 0.05, tip + 0.42), 0.18, 0.22, p.oak * 0.95, chip=0)
        k.beam(s.at(u + way * 0.62, y - 0.78, d), s.at(u + way * 0.62, y - 0.06, d + 0.76), 0.13, 0.15, p.oak * 0.85, chip=0)
    k.beam(s.at(u - 0.80, y + 0.17, tip), s.at(u + 0.80, y + 0.17, tip), 0.16, 0.18, p.oak * 0.85, chip=0)
    low, wide, high, deep = y - 2.05, 0.68, 0.62, 0.40
    if low < max(clear, h.under["street"] + h.street.load):
        return False
    f = s.frame(u, low, tip)
    # The chest: boards, iron straps, a round lid and three locks.
    k.plain(k.oak, f, (-wide, wide), (0.0, high), (-deep, deep), OLD * 0.46, skip="u")
    lid = [(deep * 1.04 * cos(t), high + 0.26 * sin(t)) for t in np.linspace(0, pi, 6)]
    for (z0, y0), (z1, y1) in zip(lid, lid[1:]):
        k.tint(k.oak, OLD * 0.52, 0.08)
        k.oak.quad(f.at(-wide - 0.02, y0, z0), f.at(wide + 0.02, y0, z0), f.at(wide + 0.02, y1, z1), f.at(-wide - 0.02, y1, z1), normal=f.way(0, y0 + y1 - 2 * high + 0.05, z0 + z1), long=0)
    for way in (-1, 1):
        k.oak.brush = OLD * 0.42
        k.oak.face([f.at(way * (wide + 0.02), y0, z0) for z0, y0 in lid], s.along * way, [(z, v) for z, v in lid])
    iron = plain(IRON * 1.3)
    for x in (-0.50, 0.0, 0.50):
        k.plain(k.dark, f, (x - 0.045, x + 0.045), (-0.012, high), (-deep - 0.014, deep + 0.014), iron, spread=0.1)
        for (z0, y0), (z1, y1) in zip(lid, lid[1:]):
            grow = lambda z, v: (z * 1.035, high + (v - high) * 1.05 + 0.006)
            a, b = grow(z0, y0), grow(z1, y1)
            k.dark.brush = iron
            k.dark.quad(f.at(x - 0.045, a[1], a[0]), f.at(x + 0.045, a[1], a[0]), f.at(x + 0.045, b[1], b[0]), f.at(x - 0.045, b[1], b[0]), normal=f.way(0, y0 + y1 - 2 * high + 0.05, z0 + z1))
        k.plain(k.dark, f, (x - 0.09, x + 0.09), (high - 0.20, high + 0.02), (deep + 0.012, deep + 0.055), plain(BRASS * 0.75), skip="b", spread=0.1)
        paint(k, Side(f.o, f.x, f.z), [(x - 0.018, high - 0.14), (x + 0.018, high - 0.14), (x + 0.012, high - 0.05), (x - 0.012, high - 0.05)], deep + 0.062, SOOT)
    # Four chains, each of long links that turn by quarters.
    for x in (-1, 1):
        for z in (-1, 1):
            a, b = f.at(x * (wide - 0.05), high, z * (deep - 0.05)), s.at(u + x * 0.62, y - 0.02, tip + z * 0.30)
            count = 9
            for i in range(count):
                q0, q1 = a + (b - a) * (i - 0.12) / count, a + (b - a) * (i + 1.0) / count
                k.beam(q0, q1, 0.052 if i % 2 else 0.018, 0.018 if i % 2 else 0.052, iron, m=k.dark, up=s.out, chip=0, ends=False, spread=0.1)
    seen(h, (u - wide, u + wide), (low, low + high + 0.2), (tip - deep, tip + deep), vec(0.078, 0.056, 0.038))
    seen(h, (u - 0.75, u + 0.75), (y - 0.08, y + 0.22), (d, tip + 0.4), vec(0.070, 0.052, 0.036))
    return True


def vat(k, h, clear, r):
    """The vat that went over four winters ago and scalded her husband to death. She has turned it upside down for a roof over her door, so that nothing
    will ever be boiled in it."""
    s = h.side
    f = s.frame(0, clear + 0.02, 0.76)
    copper, green = vec(0.165, 0.080, 0.045), vec(0.130, 0.165, 0.130)
    big, n = 0.80, 18
    outside = [(big + 0.05, 0.0), (big + 0.05, 0.05), (big, 0.07), (big * 0.985, 0.42), (big * 0.90, 0.68), (big * 0.62, 0.90), (big * 0.25, 0.98), (0.0, 1.0)]
    # Verdigris has run down it from the seams, and it is still black where the fire was, which is now uppermost.
    for a in range(n):
        one, two = 2 * pi * a / n, 2 * pi * (a + 1) / n
        run = 0.5 + 0.5 * sin(3.1 * a) * cos(1.7 * a)
        for (r0, y0), (r1, y1) in zip(outside, outside[1:]):
            t = (y0 + y1) / 2
            dye = copper * (1 - 0.55 * run) + green * 0.55 * run if t < 0.6 else copper * 0.45 + SOOT * 0.6
            quad = [(r0, y0, one), (r0, y0, two), (r1, y1, two), (r1, y1, one)]
            normal = [f.way(cos(e) * max(0.05, y1 - y0), r0 - r1, sin(e) * max(0.05, y1 - y0)) for _, _, e in quad]
            k.dark.brush = plain(dye * r.uniform(0.92, 1.08))
            k.dark.face([f.at(q * cos(e), v, q * sin(e)) for q, v, e in quad], sum(normal), [(0, 0)] * 4, normals=normal)
        inner = [(big + 0.05, 0.0), (big - 0.02, 0.02), (big * 0.93, 0.55), (0.0, 0.80)]
        for (r0, y0), (r1, y1) in zip(inner, inner[1:]):
            k.dark.brush = plain(copper * 0.42)
            quad = [f.at(r0 * cos(one), y0, r0 * sin(one)), f.at(r0 * cos(two), y0, r0 * sin(two)), f.at(r1 * cos(two), y1, r1 * sin(two)), f.at(r1 * cos(one), y1, r1 * sin(one))]
            k.dark.face(quad, f.way(-cos((one + two) / 2) * 0.6, -1, -sin((one + two) / 2) * 0.6), [(0, 0)] * 4)
    # The rivets of its two plates, and its two handles.
    for e in np.linspace(0.12, pi - 0.12, 13):
        k.plain(k.dark, f, (big * 1.0 * cos(e) - 0.018, big * 1.0 * cos(e) + 0.018), (0.36, 0.396), (big * 1.0 * sin(e) - 0.018, big * 1.0 * sin(e) + 0.018), plain(copper * 1.3), spread=0.1)
    for way in (-1, 1):
        q = [f.at(way * big * 0.98, 0.30, -0.12), f.at(way * (big + 0.16), 0.24, -0.10), f.at(way * (big + 0.16), 0.24, 0.10), f.at(way * big * 0.98, 0.30, 0.12)]
        for a, b in zip(q, q[1:]):
            k.pole(a, b, 0.024, plain(IRON * 1.5), k.dark, 5, 1.0, ends=False, spread=0)
        # It lies on two arms of iron, each with a stay.
        k.beam(s.at(way * 0.52, clear + 0.0 + 0.06, 0.0), s.at(way * 0.52, clear + 0.06, 1.38), 0.05, 0.06, plain(IRON * 1.2), m=k.dark, chip=0, spread=0)
        k.beam(s.at(way * 0.52, clear + 1.02, 0.03), s.at(way * 0.70, clear + 0.50, 0.42), 0.04, 0.04, plain(IRON * 1.2), m=k.dark, chip=0, spread=0)
    h.shut = getattr(h, "shut", []) + [(0.0, 1.5, clear + 0.05, 0.62, 1.40, copper * 0.75 + green * 0.2), (0.0, 1.0, clear + 0.67, 0.26, 1.25, copper * 0.4)]
    h.flown = getattr(h, "flown", []) + [(0.0, clear + 0.05, clear + 0.80, 0.02, 1.52, copper * 0.7 + green * 0.2)]
    return True


def flue(k, h, clear, r, where):
    """The new flue of the brewhouse: it broke the vault of the baker next door, and she does not apologise for it. It stands on stones out of the first
    storey and goes up before the gable, and it is the only red thing in the street."""
    s = h.side
    u = where * h.wide
    p = part_at(h, u)
    first = min(p.feet)
    foot, d = p.feet[first] + 0.55, p.top + 0.92
    wide, deep = 0.44, 0.36
    top = min(h.eave + h.rise - 0.35, h.eave + 2.5)
    base = p.outs[first]

    def course(half, back, near, y0, y1, dye):
        q = [(-half, back), (-half, near), (half, near), (half, back)]
        k.dark.brush = plain(dye)
        for (x0, z0), (x1, z1), way in zip(q, q[1:], (-s.along, s.out, s.along)):
            k.dark.quad(s.at(u + x0, y0, z0), s.at(u + x1, y0, z1), s.at(u + x1, y1, z1), s.at(u + x0, y1, z0), normal=way)

    # What carries it: courses that each go out a little farther than the one under it.
    count = 7
    for i in range(count):
        t = (i + 1) / count
        near = base + 0.10 + (d + deep - base - 0.10) * t
        half = 0.20 + (wide - 0.20) * min(1.0, t * 1.15)
        y0, y1 = foot + 0.17 * i, foot + 0.17 * (i + 1)
        course(half, base - 0.05, near, y0, y1, BRICK[i % 4] * r.uniform(0.85, 1.1))
        k.dark.brush = plain(BRICK[1] * 0.35)
        k.dark.quad(s.at(u - half, y0, base - 0.05), s.at(u + half, y0, base - 0.05), s.at(u + half, y0, near), s.at(u - half, y0, near), normal=-UP)
    y = foot + 0.17 * count
    # Then the shaft, in rows of bricks with their joints, and iron round it at each storey.
    rows = round((top - y) / 0.155)
    tall = (top - y) / rows
    for j in range(rows):
        v0, v1 = y + tall * j, y + tall * (j + 1)
        smoke = max(0.0, (v1 - top + 1.1) / 1.1)
        cuts = np.linspace(-wide, wide, 5) if j % 2 else np.array((-wide, -wide * 0.75, -wide * 0.25, wide * 0.25, wide * 0.75, wide))
        ends = [(-deep, 0.0), (0.0, deep)] if j % 2 else [(-deep, deep)]
        dye = lambda: (BRICK[int(r.integers(4))] * r.uniform(0.82, 1.15)) * (1 - 0.75 * smoke) + SOOT * 0.75 * smoke
        for a, b in zip(cuts, cuts[1:]):
            k.dark.brush = plain(dye())
            k.dark.quad(s.at(u + a + 0.005, v0 + 0.006, d + deep), s.at(u + b - 0.005, v0 + 0.006, d + deep), s.at(u + b - 0.005, v1 - 0.006, d + deep), s.at(u + a + 0.005, v1 - 0.006, d + deep), normal=s.out)
        for way in (-1, 1):
            for a, b in ends:
                k.dark.brush = plain(dye() * 0.95)
                k.dark.quad(s.at(u + way * wide, v0 + 0.006, d + a + 0.005), s.at(u + way * wide, v0 + 0.006, d + b - 0.005), s.at(u + way * wide, v1 - 0.006, d + b - 0.005), s.at(u + way * wide, v1 - 0.006, d + a + 0.005), normal=s.along * way)
    cut = np.linspace(y, top, 6)
    for v0, v1 in zip(cut, cut[1:]):
        inner = wide - 0.012, deep - 0.012
        q = [(-inner[0], -deep), (-inner[0], inner[1]), (inner[0], inner[1]), (inner[0], -deep)]
        k.dark.brush = plain(vec(0.210, 0.185, 0.150) * 0.8)
        for (x0, z0), (x1, z1), way in zip(q, q[1:], (-s.along, s.out, s.along)):
            k.dark.quad(s.at(u + x0, v0, d + z0), s.at(u + x1, v0, d + z1), s.at(u + x1, v1, d + z1), s.at(u + x0, v1, d + z0), normal=way)
        k.dark.brush = plain(BRICK[1] * 0.5)
        k.dark.quad(s.at(u - wide, v0, d - deep), s.at(u + wide, v0, d - deep), s.at(u + wide, v1, d - deep), s.at(u - wide, v1, d - deep), normal=-s.out)
    course(wide + 0.07, d - deep - 0.07, d + deep + 0.07, top - 0.02, top + 0.16, vec(0.165, 0.120, 0.095))
    k.plain(k.dark, s.frame(u, top, d), (-wide - 0.07, wide + 0.07), (-0.02, 0.16), (-deep - 0.07, deep + 0.07), plain(vec(0.150, 0.105, 0.085)), spread=0.05)
    for x in (-0.21, 0.21):
        k.dark.brush = plain(CLAY * 0.6)
        k.lathe(k.dark, s.frame(u + x, top + 0.16, d), [(0.15, 0.0), (0.125, 0.30), (0.145, 0.36), (0.10, 0.36), (0.09, 0.10)], n=8)
    # The bricks nearest the wall go in under the eaves of the gable, so a band of iron goes round and into the wall.
    for v in [p.feet[n] + 0.1 for n in p.feet if n > first] + [h.eave + 0.15]:
        for way in (-1, 1):
            k.plain(k.dark, s.frame(u + way * (wide + 0.012), v, 0), (-0.012, 0.012), (0.0, 0.07), (p.outs[first] - 0.05, d + deep + 0.02), plain(IRON * 1.4), spread=0)
        k.plain(k.dark, s.frame(u, v, d + deep + 0.012), (-wide - 0.02, wide + 0.02), (0.0, 0.07), (-0.012, 0.012), plain(IRON * 1.4), spread=0)
    red = np.mean(BRICK, 0)
    seen(h, (u - wide, u + wide), (foot + 0.7, top - 0.9), (d - deep, d + deep), red * 0.92)
    seen(h, (u - wide, u + wide), (top - 0.9, top + 0.2), (d - deep, d + deep), red * 0.45)
    return True


def plates(k, h, clear, r):
    """He grinds lenses by daylight, and there is little of it here, so each window has a plate of polished tin on an arm that throws the sky in. That one
    also sees in them who comes along the street, both ways, is a thing he has never mentioned."""
    s = h.side
    h.shut, turn, last = getattr(h, "shut", []), 0, {}
    for c, f, w, t, d, _ in sorted(h.panes, key=lambda q: (round(q[1], 1), q[0])):
        out = d + 0.065
        if out < 0.3 or abs(c - last.get(round(f, 1), -99.0)) < 0.7 * w + 0.45:
            continue
        last[round(f, 1)] = c
        way = 1 if turn % 2 else -1
        turn += 1
        # Out from the foot of the window and leaning away from it, so that it looks up at the sky and in at the window. The street sees its back.
        g = s.frame(c, f - 0.16, out + 0.62).on(turn=way * 16, pitch=-128)
        wide, high = 0.40, 0.33
        if min(g.at(0, v, 0)[1] for v in (-high, high)) - s.o[1] < clear:
            continue
        tin = vec(0.520, 0.545, 0.560) * r.uniform(0.9, 1.05)
        ring = [(-wide, -high), (wide, -high), (wide, high), (-wide, high)]
        k.dark.brush = plain(tin)
        for x0, x1, tone in ((-wide, -0.08, 0.82), (-0.08, 0.12, 1.12), (0.12, wide, 0.70)):
            k.dark.face([g.at(x, v, 0.008) for x, v in ((x0, -high), (x1, -high), (x1, high), (x0, high))], g.z, [(0, 0)] * 4, tones=[tone * 0.8, tone * 0.9, tone * 1.1, tone])
        k.dark.brush = plain(tin * 0.80)
        k.dark.face([g.at(x, v, -0.008) for x, v in ring], -g.z, [(0, 0)] * 4)
        for a, b in zip(ring, ring[1:] + ring[:1]):
            k.beam(g.at(*a, 0), g.at(*b, 0), 0.035, 0.035, plain(IRON * 1.6), m=k.dark, chip=0, ends=False, spread=0)
        root = s.at(c + way * 0.05, f - 0.30, out - 0.03)
        k.pole(root, g.at(0, -0.02, -0.02), 0.020, plain(IRON * 1.4), k.dark, 4, 1.0, ends=False, spread=0)
        k.pole(s.at(c + way * 0.05, f - 0.62, out - 0.03), root + (g.o - root) * 0.55, 0.015, plain(IRON * 1.4), k.dark, 4, 1.0, ends=False, spread=0)
        h.shut.append((c, 2 * wide, f - 0.36, 0.41, out + 0.62, tin * 0.42))
    return turn > 3


def gallery(k, h, clear, r, storey, linen=False):
    """The open storey of `airy` as one sees it from far away: dark within, the rail, and the linen if there is any. Near by it is there already."""
    h.shut = getattr(h, "shut", [])
    for p in h.parts:
        if storey not in p.feet:
            continue
        foot, head, d = p.feet[storey] + 0.24, p.feet.get(storey + 1, h.eave), p.outs[storey]
        h.shut += [
            (p.mid, p.wide - 0.45, foot + 0.95, head - foot - 1.20, d + 0.05, vec(0.040, 0.030, 0.022)),
            (p.mid, p.wide - 0.30, foot + 0.10, 0.80, d + 0.05, vec(0.115, 0.082, 0.054)),
        ]
        for i in range(5 if linen else 0):
            wide, deep = p.wide * r.uniform(0.10, 0.14), (head - foot - 1.0) * r.uniform(0.6, 0.9)
            h.shut.append((p.a + p.wide * (0.12 + 0.19 * i), wide, head - 0.36 - deep, deep, d + 0.10, vec(0.330, 0.325, 0.300)))
    return True


MADE = dict(
    gallery=gallery,
    arches=arches, tun=tun, steps=steps, mugs=mugs, pulpit=pulpit, rims=rims, bier=bier, pots=pots, ribs=ribs, horns=horns, henhouse=henhouse, scales=scales, chute=chute,
    birds=birds, stripes=stripes, shells=shells, chest=chest, vat=vat, flue=flue, plates=plates,
)


def both(k, h, clear, r, *more):
    """More than one of them on the same house, each with its own numbers."""
    return all([MADE[what](k, h, clear, r, *rest) for what, *rest in more])


opposite.HUNG.update(MADE, both=both)
