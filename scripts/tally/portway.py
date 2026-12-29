"""The way from the Stone Gate down to Coswald's Yard, and what the people there have made of their houses.

Sible Wren grinds lenses and needs all the daylight there is, so her storey is glass from post to post, with a
round eye in the gable. Bertran Crake owns one wall of his uncle's house and argues in court for the others:
half of it stands, and the other half is bare timbers behind the shores that the Bench has ordered. Betriss
Skell is held in the Stone House, and her shutters are nailed up. Past them goes the line with the basket
between the windows of Aldith Sedge, who is six, and her mother.
"""
from math import atan2, cos, pi, sin

import numpy as np

import yard
from frame import OLD
from kit import UP, Mason, Side, vec
from square import SACKING

HEMP = vec(0.34, 0.27, 0.19)
# Timbers that were cut this year.
NEW = OLD * vec(0.92, 0.84, 0.72)


def glass_storey(k, wood, h, p, y, out, r):
    """Windows from one corner post to the other, taller than a man, on a low wall."""
    face, (foot, head) = h.side.moved(out), y
    count = round((p.wide - 0.40) / 0.80)
    step = (p.wide - 0.40) / count
    low, high = foot + 0.52, head - foot - 0.52 - 0.34
    windows = [(p.a + 0.20 + step * (i + 0.5), low, step - 0.17, high, "lattice") for i in range(count)]
    wood.framed(face, (p.a, p.b), (foot, head), windows, 1.4, base=p.oak, lime=p.lime, seed=int(r.integers(90)), joined=True)
    wood.rail(face, (p.a + 0.12, p.b - 0.12), low + high * 0.64, 0.11, 0.17, p.oak, 0.005)
    h.panes += [(u, f, w, t, out - 0.065, out - 0.065 - 0.15) for u, f, w, t, _ in windows]
    return [(u - w / 2, u + w / 2, f, f + t) for u, f, w, t, _ in windows]


def glass_end(k, wood, end, d, y, p, r):
    """The short wall at the end of that storey: a window as well, towards the gate and the yard."""
    foot, head = y
    wide, low, high = d[1] - d[0] - 0.42, foot + 0.52, head - foot - 0.52 - 0.42
    mid = (d[0] + d[1]) / 2
    wood.framed(end, d, (foot, head), [(mid, low, wide, high, "lattice")], 1.3, base=p.oak, lime=p.lime * 0.92, seed=int(r.integers(90)))
    # The bar goes on round the corner from those of the front (`glass_storey`), and one more stands under it.
    wood.rail(end, (d[0] + 0.12, d[1] - 0.12), low + high * 0.64, 0.11, 0.17, p.oak, 0.005)
    wood.stud(end, mid, (low - 0.02, low + high * 0.64), 0.07, 0.12, p.oak)
    # The game makes glass only over the street. Here it is painted, with the light of the sky in its upper half.
    k.dark.brush = vec(0.120, 0.150, 0.172) / vec(0.08, 0.07, 0.06)
    a, b = mid - wide / 2 - 0.08, mid + wide / 2 + 0.08
    k.dark.face([end.at(a, low - 0.08, -0.06), end.at(b, low - 0.08, -0.06), end.at(b, low + high + 0.08, -0.06), end.at(a, low + high + 0.08, -0.06)], end.out, [(0, 0)] * 4, tones=[0.55, 0.55, 1.15, 1.15])


def burning_glass(k, h, way):
    """The great lens of the house in a ring of brass, on an arm at one end of the front, for all who come down
    the street."""
    p = h.parts[0]
    out, rad, brass = p.front, 0.43, vec(0.190, 0.120, 0.036) / vec(0.08, 0.07, 0.06)
    u, y, d = way * (h.half - 0.45), h.eave - 0.42, out + 0.74
    s = h.side
    tone = p.oak * 0.9
    k.beam(s.at(u, h.eave + 0.24, p.top - 0.2), s.at(u, h.eave + 0.28, out + 1.35), 0.13, 0.15, tone, chip=0.012)
    k.beam(s.at(u, h.eave - 0.62, p.top + 0.02), s.at(u, h.eave + 0.18, out + 0.42), 0.09, 0.10, tone, chip=0, ends=False)
    at = lambda t, e, x=0.0: s.at(u + x, y + e * sin(t), d + e * cos(t))
    turns = np.linspace(0, 2 * pi, 17)
    for a, b in zip(turns, turns[1:]):
        k.dark.brush = brass
        k.pole(at(a, rad), at(b, rad), 0.034, brass, k.dark, 5, 1.0, ends=False, spread=0.02)
    ring = [at(t, rad) for t in turns[:-1]]
    for side in (1, -1):
        # The sky in its upper half, small and upside down, as a lens has it.
        k.dark.brush = vec(0.085, 0.118, 0.124) / vec(0.08, 0.07, 0.06)
        for i in range(16):
            j = (i + 1) % 16
            k.dark.face([at(0, 0, 0.055 * side), ring[i], ring[j]], s.along * side, [(0, 0)] * 3, tones=[1.0, 1.2 - 0.75 * sin(turns[i]), 1.2 - 0.75 * sin(turns[j])])
    for t in (-0.26, 0.26):
        k.pole(at(pi / 2 + t, rad), s.at(u, h.eave + 0.24, d - 0.2 * np.sign(t)), 0.011, vec(1.2, 1.0, 0.9), k.iron, 4, 1.0, ends=False)


def eye(k, wood, h, p, face, half, top, out, r):
    """A gable with a round window in it, set in a ring of oak like a lens in its frame."""
    eave, rad = h.eave, 0.66
    c = eave + min(1.42, top * 0.42)
    corners = [(-half, eave), (half, eave), (0.0, eave + top)]

    def edge(t):
        """Where a ray from the middle of the window leaves the gable."""
        way, best = (cos(t), sin(t)), 1e9
        for a, b in zip(corners, corners[1:] + corners[:1]):
            e = (b[0] - a[0], b[1] - a[1])
            over = way[0] * e[1] - way[1] * e[0]
            if abs(over) > 1e-9:
                run = ((a[0]) * e[1] - (a[1] - c) * e[0]) / over
                best = run if 1e-6 < run < best else best
        return best * way[0], c + best * way[1]

    turns = sorted([2 * pi * i / 24 for i in range(24)] + [atan2(y - c, x) % (2 * pi) for x, y in corners])
    k.plaster.brush, k.plaster.shift = p.lime * 0.95, r.uniform(0, 1, 2)
    for a, b in zip(turns, turns[1:] + [turns[0] + 2 * pi]):
        if b - a < 1e-4:
            continue
        ring = [(rad * cos(a), c + rad * sin(a)), (rad * cos(b), c + rad * sin(b)), edge(b), edge(a)]
        k.plaster.face([face.at(*q, -0.055) for q in ring], face.out, [(u, -v) for u, v in ring], tones=[1.0, 1.0, 0.82, 0.82], probes=[face.at(*q, 0.05) for q in ring])
    # The ring: its face, and the edge that one sees from below and from the side.
    n = 20
    for i in range(n):
        a, b = 2 * pi * i / n, 2 * pi * (i + 1) / n
        k.tint(k.oak, p.oak * 1.05, 0.08)
        at = lambda e, t, d: face.at(e * cos(t), c + e * sin(t), d)
        k.oak.face([at(rad - 0.03, a, 0.05), at(rad - 0.03, b, 0.05), at(rad + 0.17, b, 0.05), at(rad + 0.17, a, 0.05)], face.out, [(0, 0), (0, 0.27), (0.20, 0.27), (0.20, 0)])
        for e, way in ((rad - 0.03, -1), (rad + 0.17, 1)):
            t = (a + b) / 2
            k.oak.face([at(e, a, 0.05), at(e, b, 0.05), at(e, b, -0.10 if way < 0 else -0.055), at(e, a, -0.10 if way < 0 else -0.055)], face.way(way * cos(t), way * sin(t), 0), [(0, 0), (0.27, 0), (0.27, 0.12), (0, 0.12)])
    lead = (1.3, 1.2, 1.1)
    for i in range(8):
        t = 2 * pi * (i + 0.5) / 8
        k.beam(face.at(0.24 * cos(t), c + 0.24 * sin(t), -0.05), face.at(rad * cos(t), c + rad * sin(t), -0.05), 0.024, 0.024, lead, up=face.out, chip=0, m=k.iron, ends=False)
        q = 2 * pi * (i + 1.5) / 8
        k.beam(face.at(0.24 * cos(t), c + 0.24 * sin(t), -0.05), face.at(0.24 * cos(q), c + 0.24 * sin(q), -0.05), 0.03, 0.03, lead, up=face.out, chip=0, m=k.iron, ends=False)
    h.panes.append((p.mid, c - rad, 2 * rad, 2 * rad, out - 0.065, out - 0.065 - 0.15))
    line = lambda u: eave + top * (1 - abs(u) / half) + 0.05
    wood.stud(face, 0.0, (c + rad + 0.17, eave + top + 0.05), 0.17, 0.15, p.oak)
    for u in (-half * 0.46, half * 0.46):
        wood.stud(face, u, (eave, line(u)), 0.17, 0.15, p.oak)
        wood.brace(face, (u * 1.5, eave + 0.15), (u * 1.06, eave + 0.95), 0.14, 0.13, p.oak, -0.012)
    for u in (-0.42, 0.42):
        wood.stud(face, u, (eave, c - rad * 0.86), 0.15, 0.14, p.oak)


def old_boards(k, s, u, line, foot, base, r, gaps=0.08):
    """What was at hand, nailed over a hole: planks of all kinds, up to a line."""
    x = u[0]
    while x < u[1] - 0.03:
        to = min(x + r.uniform(0.17, 0.36), u[1])
        k.tint(k.oak, base * (r.uniform(0.62, 1.0) if r.random() < 0.8 else 1.25), 0.1)
        lo, d = foot + r.uniform(-0.05, 0.10), r.uniform(0.0, 0.03)
        ring = [(x + 0.006, lo), (to - 0.006, lo + r.uniform(-0.05, 0.05)), (to - 0.006, max(line(to), lo + 0.1)), (x + 0.006, max(line(x), lo + 0.1))]
        k.oak.face([s.at(*q, d) for q in ring], s.out, [(q[0], -q[1]) for q in ring])
        x = to


def bones(k, wood, h, p, y, out, r, inward):
    """The storey that fell: joists without a floor, posts without walls, and boards over the room behind. `y` is from
    under the joists up to the head beam, and `inward` the side where the house still stands. Gives where its wall begins."""
    s, (under, head) = h.side, y
    foot = under + 0.22
    face, back = s.moved(out), s.moved(0.10)
    outer, inner = (p.a, p.b) if inward > 0 else (p.b, p.a)
    at = lambda t: outer + (inner - outer) * t
    # The dark between the joists, as in every jetty (`Framer.jetty`), and another behind the boards.
    wood.dark(s, (p.a, p.b), (under - 0.02, foot), 0.02)
    wood.dark(s, (p.a, p.b), (foot - 0.03, h.eave + 0.06), 0.03)
    middle = at(0.42)
    a, b = sorted((middle, inner))
    wood.framed(back, (a, b), (foot - 0.05, h.eave + 0.02), (), 1.0, base=p.oak * 0.8, lime=p.lime * vec(0.62, 0.60, 0.56), seed=int(r.integers(90)))
    a, b = sorted((outer, middle))
    old_boards(k, back, (a, b), lambda u: h.eave + 0.04, foot - 0.12, p.oak * 0.9, r)
    # One sees them from the side as well. Nobody looks in past them.
    end = Side(s.at(outer, 0, 0), s.out, s.along * -inward)
    k.tint(k.oak, p.oak * 0.7, 0.05)
    k.oak.quad(end.at(-0.08, foot - 0.12), end.at(0.135, foot - 0.12), end.at(0.135, h.eave + 0.05), end.at(-0.08, h.eave + 0.05), normal=end.out)
    for t0, t1, v in ((0.0, 0.46, 0.55), (0.03, 0.44, 0.24), (0.30, 0.95, 0.80)):
        q = (at(t0), foot + (head - foot) * v), (at(t1), foot + (head - foot) * (v + r.uniform(-0.05, 0.05)))
        wood.timber(back.at(*q[0], 0.075), back.at(*q[1], 0.075), 0.20, 0.035, OLD * r.uniform(0.40, 0.62), s.out)
    # The joists, some of them broken off.
    n = 5
    for i in range(n + 1):
        u = at(i / n) + 0.10 * (1 - 2 * i / n) * inward
        reach = out + 0.10 if i not in (0, 2) else out * (0.45 if i == 0 else 0.74)
        wood.timber(s.at(u, foot - 0.11, 0), s.at(u, foot - 0.11 - (0.06 if i == 0 else 0.0), reach), 0.17, 0.22, p.oak * r.uniform(0.75, 1.0), -UP, ends=True)
    # The sill and the head beam reach only as far as a post still carries them.
    span = lambda t0, t1: tuple(sorted((at(t0), at(t1))))
    wood.rail(face, span(0.30, 1.0), foot + 0.10, 0.22, 0.20, p.oak)
    wood.rail(face, span(0.16, 1.0), head - 0.10, 0.21, 0.20, p.oak)
    for t in (0.34, 0.68):
        wood.stud(face, at(t), (foot + 0.18, head - 0.18), 0.20, 0.18, p.oak)
    wood.brace(face, (at(0.36), head - 0.85), (at(0.60), head - 0.20), 0.15, 0.13, p.oak)
    # The shores of the Bench, of new timber. A sill of oak lies under the ends of the joists, on struts that go back to the
    # posts at the wall (`dead_shores`). Two shores stand on it, and lean on the half of the house that is whole.
    front, low = s.moved(out + 0.21), under - 0.02
    k.beam(front.at(at(-0.02), low + 0.13, -0.02), front.at(at(1.02), low + 0.13, -0.02), 0.26, 0.28, NEW * 0.92, up=UP, chip=0.02)
    for t in SHORED:
        lean = min(0.62, low - 0.02 - (max(h.under["reach"], h.street.bank) + 2.64))
        k.beam(s.at(at(t), low - lean, 0.10), s.at(at(t), low + 0.05, out + 0.12), 0.20, 0.20, NEW * r.uniform(0.86, 0.96), up=s.along, chip=0.014)
    for t0, t1, rise, v in ((0.03, 0.985, 1.0, 0.33), (0.45, 1.05, 0.62, 0.30)):
        lo, hi = (at(t0), low + 0.25), (at(t1), foot + (head - foot) * rise + 0.06)
        k.beam(front.at(*lo, 0), front.at(*hi, 0), 0.28, 0.24, NEW * r.uniform(0.92, 1.0), up=s.out, chip=0.018)
        # A block on the sill, that its foot cannot slip from, and a cleat with a wedge at its head.
        k.plain(k.oak, front.frame(lo[0] - 0.21 * inward, low + 0.27, -0.02), (-0.11, 0.11), (0.0, 0.17), (-0.13, 0.13), NEW * 0.8, skip="d")
        k.plain(k.oak, front.frame(hi[0] + 0.03 * inward, hi[1], 0), (-0.17, 0.17), (-0.14, 0.26), (-0.22, 0.13), NEW * 0.85, skip="b")
        # The mark of the Bench in red ochre: nobody may take them away.
        k.dark.brush = vec(0.135, 0.040, 0.026) / vec(0.08, 0.07, 0.06)
        a, b = front.at(*lo), front.at(*hi)
        long = float(np.linalg.norm(b - a))
        way = (b - a) / long
        side = np.cross(way, s.out)
        k.dark.quad(*(a + way * long * e + side * f + s.out * 0.127 for e, f in ((v, -0.135), (v, 0.135), (v + 0.10 / long, 0.135), (v + 0.10 / long, -0.135))), normal=s.out)
    return foot


# Where the posts under the fallen half stand, from its outer end to the other.
SHORED = (0.10, 0.52, 0.96)


def rafters(k, wood, h, p, r, inward):
    """The gable that fell: the rafters over it, some broken, a few tiles, and a sail against the rain."""
    s, eave, half, mid = h.side, h.eave, p.wide / 2, p.mid
    rise = min(half * 1.12, h.rise - 0.3)
    peak, out = eave + rise, p.top
    p.front, p.roof = out, ("bones", out, peak)
    outer, inner = (p.a, p.b) if inward > 0 else (p.b, p.a)
    # The gable of the house behind it, boarded up under the slope of the old roof.
    roof = lambda u: eave + h.rise * max(0.0, 1 - abs(u) / (h.wide / 2)) - 0.10
    old_boards(k, s.moved(0.07), (p.a, p.b), roof, eave - 0.10, p.oak * 0.85, r)
    sides = ((outer, "outer"), (inner, "inner"))
    for n, d in enumerate((out - 0.02, out * 0.52, 0.16)):
        for e, side in sides:
            tone = p.oak * r.uniform(0.8, 1.05)
            if n == 0 and side == "outer":
                # Nothing is left there that would bear the foremost rafter. In its place the end of the old plate comes out of
                # the wall, under the feet of the two behind it, and the sail is lashed to it.
                wood.timber(s.at(e, eave - 0.17, 0.05), s.at(e, eave - 0.17, out * 0.74), 0.15, 0.17, tone, UP, ends=True)
                continue
            wood.timber(s.at(e, eave - 0.02, d), s.at(mid, peak, d), 0.15, 0.17, tone, s.out, ends=True)
        if n < 2:
            wood.timber(s.at(outer + (mid - outer) * 0.62, eave + rise * 0.62 - 0.05, d), s.at(inner + (mid - inner) * 0.62, eave + rise * 0.62 - 0.05, d), 0.12, 0.13, p.oak * 0.9, s.out, ends=True)
    wood.timber(s.at(mid, peak - 0.03, 0.05), s.at(mid, peak - 0.03, out + 0.30), 0.14, 0.17, p.oak, UP, ends=True)
    # The battens, with their ends uneven.
    for e, side in sides:
        for v in (0.12, 0.34, 0.56, 0.78):
            reach = out + r.uniform(0.02, 0.32) if side == "inner" or v > 0.5 else out * r.uniform(0.35, 0.9)
            u, up = e + (mid - e) * v, eave + rise * v + 0.10
            wood.timber(s.at(u, up, 0.06), s.at(u, up, reach), 0.075, 0.04, p.oak * r.uniform(0.7, 1.1), UP, ends=True)
    # Some of the old tiles have stayed, high up on the side of the other gable.
    u = lambda v: inner + (mid - inner) * v
    a, b = (s.at(u(0.50), eave + rise * 0.50 + 0.14, d) for d in (0.05, out * 0.72))
    c, e = (s.at(u(0.98), peak + 0.12, d) for d in (out * 0.60, 0.05))
    wood.slope(a, b, c, e, sag=0.02, step=0.8, rolls=0.7, base=p.tiles * 0.85, seed=int(r.integers(90)), verge="r")
    sail(k, s, outer, mid, (eave, rise), out, r)
    # The rain comes in here, and ends on the roof of the house. A narrow house has one tent (`fronts/tests.rs`).


def sail(k, s, outer, mid, y, out, r):
    """Old canvas over the bare rafters, lashed down where they end."""
    eave, rise = y
    dye = vec(0.255, 0.228, 0.175)
    n, m = 5, 4
    grid = np.empty((n + 1, m + 1, 3))
    for i in range(n + 1):
        for j in range(m + 1):
            v, w = i / n, j / m
            d = -0.10 + (out * (0.80 - 0.18 * v) + 0.10) * w
            sag = 0.13 * sin(pi * w) * (0.4 + 0.6 * sin(pi * v)) + 0.05 * sin(3.1 * i + 2.3 * j)
            u = mid + (outer - mid) * (1.10 * v)
            grid[i, j] = s.at(u, eave + rise * (1 - 1.10 * v) + 0.22 - sag, d)
    for i in range(n):
        for j in range(m):
            quad = [grid[i, j], grid[i + 1, j], grid[i + 1, j + 1], grid[i, j + 1]]
            up = np.cross(quad[1] - quad[0], quad[3] - quad[0])
            up = up / np.linalg.norm(up) * (1 if up[1] > 0 else -1)
            for way in (1, -1):
                k.cloth.brush, k.cloth.shift = dye / yard.CANVAS * r.uniform(0.94, 1.04), np.zeros(2)
                k.cloth.face([q + up * 0.004 * way for q in quad], up * way, [(0.7 * e, 0.4 * f) for e, f in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))])
    for j in (0, m):
        k.pole(grid[n, j], s.at(outer, eave - 0.05, 0.12 if j == 0 else out * 0.62), 0.012, HEMP, k.batches["rope"], 4, 1.0, ends=False)


def dead_shores(k, h, city, r):
    """Posts flat against the wall under the storey that fell, on plates and wedges, and the order of the Bench."""
    s, n = h.side, h.street.ruined[h.id]
    p = h.parts[n]
    top = p.feet[1] - 0.02
    inward = 1 if n == 0 else -1
    outer, inner = (p.a, p.b) if inward > 0 else (p.b, p.a)
    places = [outer + (inner - outer) * t for t in SHORED]
    for u in places:
        ground = min(h.foot(u - 0.1, city), h.foot(u + 0.1, city))
        k.beam(s.at(u, ground + 0.12, 0.085), s.at(u, top, 0.085), 0.21, 0.145, NEW * r.uniform(0.85, 1.0), up=s.out, chip=0.012, ends=False)
        k.plain(k.oak, s.frame(u, ground, 0), (-0.27, 0.27), (-0.08, 0.10), (0.0, 0.155), NEW * 0.7, skip="bd")
        k.plain(k.oak, s.frame(u, top, 0), (-0.34, 0.34), (0.0, 0.17), (0.0, 0.158), NEW * 0.8, skip="b")
    # A brace between two of them, no thicker than they are.
    a, b = places[0], places[1]
    way = 1 if b > a else -1
    lo, hi = h.foot(a, city) + 0.35, top - 0.35
    k.beam(s.at(a + 0.10 * way, lo, 0.07), s.at(b - 0.10 * way, hi, 0.07), 0.15, 0.10, NEW * 0.9, up=s.out, chip=0, ends=False)
    paper = s.frame(places[2], h.foot(places[2], city) + 1.42, 0)
    k.dark.brush = vec(0.330, 0.290, 0.205) / vec(0.08, 0.07, 0.06)
    k.dark.quad(*(paper.at(x, y, 0.1595) for x, y in ((-0.095, 0.0), (0.095, 0.01), (0.09, 0.30), (-0.095, 0.29))), normal=s.out)


def shut(wood, s, c, f, w, h, base):
    """A window with its two leaves shut and a plank nailed over them."""
    k = wood.k
    for e, way in ((c - w / 2, -1), (c + w / 2, 1)):
        wood.shutter(s, e, f, w * 0.5 - 0.006, h, way, k.r.uniform(0.5, 2.5), base * 0.8)
    lean = k.r.uniform(-0.22, 0.22)
    y = f + h * 0.5
    wood.timber(s.at(c - w / 2 - 0.16, y - lean, 0.145), s.at(c + w / 2 + 0.16, y + lean, 0.145), 0.17, 0.03, OLD * 0.62, s.out)


def nailed(k, h, city, r):
    """The shop of one who is away: its opening boarded up from the ground to the lintel. The window of the house that is
    behind it has no light then, for the game leaves out what is covered."""
    s, u, half = h.side, h.street.vacant[h.id], 0.98
    ground = min(h.foot(u - half, city), h.foot(u + half, city)) - 0.04
    top = ground + 2.34
    f = s.frame(u, ground, 0)
    k.dark.brush = vec(0.16, 0.14, 0.12) * 0.5
    k.dark.quad(f.at(-half, -0.3, 0.02), f.at(half, -0.3, 0.02), f.at(half, 2.34, 0.02), f.at(-half, 2.34, 0.02), normal=s.out)
    for way in (-1, 1):
        k.plain(k.oak, f, sorted((way * half, way * (half + 0.17))), (-0.3, 2.42), (0, 0.13), OLD * 0.46, skip="bd")
    k.plain(k.oak, f, (-half - 0.26, half + 0.26), (2.34, 2.56), (0, 0.155), OLD * 0.50, skip="b", grain=0)
    # The shutters behind, and what was nailed over them in haste.
    x = -half
    while x < half - 0.03:
        to = min(x + r.uniform(0.19, 0.30), half)
        k.tint(k.oak, OLD * r.uniform(0.34, 0.50), 0.1)
        ring = [(x + 0.005, -0.3), (to - 0.005, -0.3), (to - 0.005, 2.33), (x + 0.005, 2.33)]
        k.oak.face([f.at(*q, 0.05) for q in ring], s.out, [(q[0], -q[1]) for q in ring])
        x = to
    for y, lean in ((0.52, 0.05), (1.02, -0.09), (1.50, 0.03), (1.98, -0.04)):
        lean, wide = lean + r.uniform(-0.03, 0.03), r.uniform(0.17, 0.25)
        k.tint(k.oak, OLD * r.uniform(0.52, 0.80), 0.1)
        ring = [(-half - 0.09, y - lean), (half + 0.09, y + lean), (half + 0.09, y + lean + wide), (-half - 0.09, y - lean + wide)]
        k.oak.face([f.at(*q, 0.158) for q in ring], s.out, [(q[1], -q[0]) for q in ring])
        a, b = ring[0], ring[1]
        k.oak.face([f.at(*a, 0.158), f.at(*b, 0.158), f.at(*b, 0.05), f.at(*a, 0.05)], -UP, [(0, 0), (0, 2), (0.1, 2), (0.1, 0)])
    # The course of stone ends a quarter of a metre inside this (`COURSE_IN_M` in `fronts.rs`), behind the posts.
    h.covered.append((u - half - 0.32, u + half + 0.32, ground, ground + 2.56))


def line(k, first, second, more, r):
    """A line on two small wheels between the windows of two houses, over the head of the one between them,
    with a basket on it. `more` is how much higher the floor of the second is."""
    ends = []
    for h, way, up in ((first, 1, 0.0), (second, -1, more)):
        p = h.parts[-1 if way > 0 else 0]
        u, y, out = way * (h.wide / 2 - 0.62), p.feet[1] + 1.62, p.outs[1]
        s = h.side.moved(0.0)
        tip = 1.86
        at = lambda d, dy=0.0, u=u, y=y, up=up, s=s: s.at(u, y + up + dy, d)
        k.beam(at(out - 0.05, 0.10), at(tip + 0.08, 0.10), 0.09, 0.10, p.oak * 1.1, chip=0.006)
        k.beam(at(out - 0.02, -0.42), at(tip - 0.35, 0.06), 0.07, 0.08, p.oak, chip=0, ends=False)
        wheel = h.side.frame(u, y + up - 0.06, tip).on(turn=90, pitch=90)
        k.tint(k.oak, OLD * 0.42, 0.05)
        k.lathe(k.oak, wheel, [(0.0, 0.022), (0.105, 0.022), (0.105, -0.022), (0.0, -0.022)], n=9)
        ends.append(at(tip, -0.06))
    a, b = ends
    long = float(np.linalg.norm(b - a))
    for side, sag in ((0.10, 0.22), (-0.10, 0.34)):
        path = lambda t, side=side, sag=sag: a + (b - a) * t + UP * (side - sag * 4 * t * (1 - t))
        for i in range(8):
            k.pole(path(i / 8), path((i + 1) / 8), 0.015, HEMP * 1.1, k.batches["rope"], 4, 1.0, ends=False)
    t = 0.40
    knot = a + (b - a) * t - UP * (0.10 + 0.34 * 4 * t * (1 - t))
    way = (b - a) / long
    f = first.side.frame(0, 0, 0)
    f.o = knot - UP * 0.62
    for e in (-1, 1):
        k.pole(knot, f.o + way * 0.15 * e + UP * 0.21, 0.012, HEMP, k.batches["rope"], 4, 1.0, ends=False)
    wicker = OLD * vec(0.50, 0.40, 0.28)
    k.tint(k.oak, wicker, 0.05)
    k.lathe(k.oak, f, [(0.0, 0.0), (0.135, 0.004), (0.175, 0.12), (0.185, 0.22), (0.165, 0.22), (0.15, 0.13)], n=10)
    k.tint(k.sack, SACKING * vec(0.95, 0.42, 0.34), 0.05)
    k.lathe(k.sack, f, [(0.160, 0.17), (0.11, 0.245), (0.0, 0.265)], n=8)


# The outlines that they cut: down along the edge of the board, how far in the cut goes at each height, of 1.
MOULDS = [
    ((0.00, 0.00), (0.16, 0.00), (0.18, 0.30), (0.30, 0.46), (0.44, 0.44), (0.54, 0.26), (0.62, 0.10), (0.72, 0.10), (0.74, 0.40), (1.00, 0.40)),
    ((0.00, 0.35), (0.10, 0.12), (0.22, 0.02), (0.34, 0.12), (0.44, 0.36), (0.52, 0.36), (0.60, 0.16), (0.72, 0.16), (0.80, 0.42), (1.00, 0.42)),
    ((0.00, 0.00), (0.24, 0.00), (0.26, 0.42), (0.44, 0.50), (0.62, 0.42), (0.64, 0.12), (0.84, 0.12), (0.86, 0.30), (1.00, 0.30)),
    ((0.00, 0.10), (0.30, 0.10), (0.46, 0.18), (0.60, 0.36), (0.68, 0.54), (0.76, 0.54), (0.78, 0.20), (1.00, 0.20)),
]


def moulds(k, h, u, city, r):
    """The boards that masons cut stone by, each on its peg under a rail on the wall."""
    s, count, apart = h.side, 4, 0.60
    y = h.foot(u, city) + 2.22
    k.plain(k.oak, s.frame(u, y, 0), (-apart * count / 2, apart * count / 2), (-0.05, 0.06), (0.0, 0.05), OLD * 0.40, skip="b", grain=0)
    for i, n in enumerate(r.permutation(len(MOULDS))[:count]):
        shape, x = MOULDS[int(n)], u + apart * (i - (count - 1) / 2)
        wide, long, way = r.uniform(0.36, 0.44), r.uniform(0.66, 0.92), 1 if r.random() < 0.5 else -1
        turn, d = r.uniform(-0.04, 0.04), 0.085
        tone = OLD * r.uniform(0.62, 0.90)
        point = lambda cut, down, off=0.0: s.at(x + way * (wide / 2 - cut * wide) + turn * down, y - 0.04 - down * long, d + off)
        edge = lambda down, off=0.0: s.at(x - way * wide / 2 + turn * down, y - 0.04 - down * long, d + off)
        for (d0, c0), (d1, c1) in zip(shape, shape[1:]):
            k.oak.brush = tone
            k.oak.face([edge(d0), point(c0, d0), point(c1, d1), edge(d1)], s.out, [(0, d0), (wide, d0), (wide, d1), (0, d1)])
            # Its edge, which is as thick as a thumb.
            across = s.along * way * (d1 - d0) * long + UP * (c0 - c1) * wide * -1
            k.oak.brush = tone * 0.6
            k.oak.face([point(c0, d0), point(c1, d1), point(c1, d1, -0.035), point(c0, d0, -0.035)], across, [(0, 0), (0.1, 0), (0.1, 0.035), (0, 0.035)])
        k.dark.brush = vec(0.10, 0.09, 0.08)
        k.dark.quad(edge(0.0, -0.075), point(0.0, 0.0, -0.075), point(0.1, 1.04, -0.075), edge(1.04, -0.075), normal=s.out)
        k.plain(k.iron, s.frame(x, y - 0.02, 0), (-0.012, 0.012), (-0.012, 0.012), (0.05, 0.12), (1.2, 1.0, 0.9), skip="b")


def far_bones(k, h, p, wood):
    """The half that fell, from far away: boards in the dark, two posts, two rafters and the shore."""
    import far

    s, foot = h.side, p.feet[1]
    out, n = p.outs[1], h.street.ruined[h.id]
    outer, inner = (p.a, p.b) if n == 0 else (p.b, p.a)
    at = lambda t: outer + (inner - outer) * t
    far.flat(k.oak, s, (p.a, p.b), (foot - 0.24, h.eave + 0.2), 0.12, p.oak * 0.55)
    _, front, peak = p.roof
    k.oak.brush = p.oak * 0.55
    k.oak.face([s.at(p.a, h.eave + 0.1, 0.10), s.at(p.b, h.eave + 0.1, 0.10), s.at(p.mid, peak, 0.10)], s.out, [(0, 0), (1, 0), (0.5, 1)])
    beam = lambda a, b, w, tone: k.beam(s.at(*a), s.at(*b), w, w, tone, chip=0, ends=False)
    far.flat(k.oak, s, tuple(sorted((at(0.16), at(1.0)))), (h.eave - 0.4, h.eave - 0.2), out, wood, 0)
    far.flat(k.oak, s, (p.a, p.b), (foot - 0.22, foot + 0.1), out + 0.2, NEW * 0.8, 0)
    for t in (0.34, 0.68):
        beam((at(t), foot, out), (at(t), h.eave - 0.2, out), 0.2, wood)
    beam((at(0.02), foot - 0.05, out + 0.21), (at(0.98), h.eave - 0.1, out + 0.21), 0.24, NEW * 0.9)
    for e, d in ((outer, out * 0.52), (inner, out)) if n == 0 else ((inner, out), (outer, out * 0.52)):
        beam((e, h.eave, d), (p.mid, peak, d), 0.16, wood)
    mid = p.mid
    k.dark.brush = vec(0.255, 0.228, 0.175) / vec(0.08, 0.07, 0.06)
    for way in (1, -1):
        q = [s.at(mid, peak + 0.2, 0), s.at(outer, h.eave + 0.05, 0), s.at(outer, h.eave + 0.05, out * 0.6), s.at(mid, peak + 0.2, out * 0.75)]
        k.dark.quad(*(e + UP * 0.01 * way for e in q), normal=UP * way)
