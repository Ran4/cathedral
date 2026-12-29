"""What is seen of a gate from a hundred metres on: the same outline and the same colours, with few faces."""
from math import pi

import numpy as np

from parts import COAT, CUT, DARK, GAP, LAP, OAK, RUBBLE, RUST, THICK, UP, WALK, WALL, Frame, Side, gable, noise, soiled, span, stains, town, unit, vec


def sheet(k, m, s, us, ys, base, seed=3, top=None, foot=None, d=0.0, holes=()):
    """A wall in few squares."""
    m.brush, m.shift = np.asarray(base, float), np.zeros(2)
    for a, b in zip(us, us[1:]):
        for y0, y1 in zip(ys, ys[1:]):
            q = [(a, y0), (b, y0), (b, y1), (a, y1)]
            places = np.array([s.at(*p, d) for p in q])
            m.face(places, s.out, [(p[0] + 0.7 * y0, -p[1]) for p in q], tones=list(soiled(stains(places, top, foot, seed))))


def strip(k, m, s, arch, r, d, base, n, soffit):
    """The stones of an arch as one band, and its underside."""
    turn = np.linspace(pi, 0, n + 1)
    m.brush, m.shift = np.asarray(base, float), np.zeros(2)
    for a, b in zip(turn, turn[1:]):
        p, q, e, f = arch.at(a, r[0]), arch.at(a, r[1]), arch.at(b, r[1]), arch.at(b, r[0])
        wide = arch.r * 2 * arch.turn / n
        m.face([s.at(*c, d[1]) for c in (p, q, e, f)], s.out, [(0, 0), (0, r[0] - r[1]), (wide, r[0] - r[1]), (wide, 0)])
        if soffit:
            m.face([s.at(*p, d[0]), s.at(*f, d[0]), s.at(*f, d[1]), s.at(*p, d[1])], s.way(-p[0] - f[0], 2 * arch.low - p[1] - f[1], 0), [(0, 0), (wide, 0), (wide, 2), (0, 2)])


def over(k, m, s, base, low, high, half, n, seed, top):
    """A wall between two lines."""
    m.brush, m.shift = np.asarray(base, float), np.zeros(2)
    us = np.linspace(-half, half, n + 1)
    for a, b in zip(us, us[1:]):
        q = [(a, low(a)), (b, low(b)), (b, high(b)), (a, high(a))]
        places = np.array([s.at(*p) for p in q])
        m.face(places, s.out, [(p[0], -p[1]) for p in q], tones=list(soiled(stains(places, top, None, seed))))


def masonry(k, gate):
    half, n = gate.half, max(8, round(gate.half * 0.9))
    inner = span(gate.inner, half)
    m, c, r = gate.country, gate.city, gate.middle_wall
    first = inner
    if gate.outer:
        first = span(gate.outer, half)
        strip(k, k.cut, m, first, (0.0, 1.2), (gate.rebate * -1 - gate.deep, 0.08), CUT * 0.90, n, True)
        strip(k, k.cut, r, first, (0.0, 0.62), (0.0, 0.03), CUT * 0.76, n, False)
        over(k, k.wall, r, WALL * 0.76, lambda u: min(first.high(u, 0.6), inner.high(u)), inner.high, half, n, 13, inner.y + inner.b)
    else:
        strip(k, k.cut, m, inner, (0.0, 0.98), (-gate.deep, 0.06), CUT * 0.92, n, False)
    strip(k, k.cut, c, inner, (0.0, 1.05), (gate.rebate - gate.deep if gate.outer else -2 * gate.deep, 0.07), CUT * 0.90, n, True)
    for s, arch, grow in ((m, first, 1.15), (c, inner, 1.0)):
        over(k, k.wall, s, WALL * 0.95, lambda u: min(arch.high(u, grow), gate.string - 0.01), lambda u: gate.string, half, n, 5, gate.string)


def store(k, gate):
    half, foot = gate.half, gate.string
    crown, pitch = foot + 2.32, 2 * half / gate.merlons
    for s, fell in ((gate.country, gate.fell[0]), (gate.city, gate.fell[1])):
        k.plain(k.cut, s.frame(), (-half, half), (foot - 0.5, foot), (0.0, 0.2), CUT * 0.80, skip="blr", spread=0)
        k.stone.brush, k.stone.shift = RUBBLE * 0.62, np.zeros(2)
        k.stone.quad(*(s.at(u, y, -0.02) for u, y in ((-half, foot), (half, foot), (half, crown), (-half, crown))), normal=s.out)
        for i in range(gate.merlons):
            if i in fell:
                continue
            c, w = -half + pitch * (i + 0.5), pitch - 0.98
            k.tint(k.wall, WALL * 0.95, 0.08)
            k.wall.quad(*(s.at(u, y, 0.02) for u, y in ((c - w / 2, foot), (c + w / 2, foot), (c + w / 2, crown), (c - w / 2, crown))), normal=s.out)
        k.oak.brush, k.oak.shift = OAK * 0.45, np.zeros(2)
        k.oak.quad(*(s.at(u, y) for u, y in ((-half, crown), (half, crown), (half, gate.eave), (-half, gate.eave))), normal=s.out)
    rise, out = gate.ridge - gate.eave, gate.deep + 0.55
    zs = np.linspace(-half - 0.2, half + 0.2, 5)
    for side in (-1, 1):
        k.slate.brush, k.slate.shift = vec(1, 1, 1), np.zeros(2)
        for a, b in zip(zs, zs[1:]):
            dip = lambda z: 0.01 * half * np.cos(z / half * np.pi / 2)
            q = [vec(side * out, gate.eave - 0.05, a), vec(side * out, gate.eave - 0.05, b), vec(0, gate.ridge - 0.05 - dip(b), b), vec(0, gate.ridge - 0.05 - dip(a), a)]
            k.slate.face(q, vec(side * rise, out, 0), [(a, 0), (b, 0), (b, -5), (a, -5)], tones=[0.86 + 0.22 * noise([(p[2] * 0.3, p[1], side)], 6)[0] for p in q])
    if gate.hoist is None:
        return
    s, c, top, tip = gate.city.moved(0.68), gate.hoist, gate.eave + 0.4, gate.eave + 1.95
    f = gate.city.frame(c, 0, 0)
    k.plain(k.oak, f, (-1.45, 1.45), (foot, top), (0.0, 0.68), OAK * 0.75, skip="bu", spread=0)
    k.dark.brush = vec(0.09, 0.075, 0.06)
    k.dark.quad(*(s.at(c + u, y, 0.01) for u, y in ((0.02, foot + 0.2), (0.95, foot + 0.2), (0.95, top - 0.1), (0.02, top - 0.1))), normal=s.out)
    k.oak.brush = OAK * 0.75
    k.oak.face([s.at(c - 1.45, top), s.at(c + 1.45, top), s.at(c, tip)], s.out, [(0, 0), (2.9, 0), (1.45, -1.5)])
    for way in (-1, 1):
        low, up = (c + way * 1.8, top - 0.22), (c, tip + 0.14)
        k.slate.brush = vec(1, 1, 1) * 0.95
        k.slate.face([s.at(*low, -2.9), s.at(*low, 0.47), s.at(*up, 0.47), s.at(*up, -2.9)], s.way(way * 0.8, 1, 0), [(0, 0), (3.3, 0), (3.3, -2.3), (0, -2.3)])


def holed(k, s, long, ys, holes, brush, seed, top):
    """A wall in few squares that leaves the windows open, as (u, y, wide, high). The city hangs its panes 19 cm behind the wall, and
    one sees them, and the light in them, four hundred metres off. `brush` tells the material and its colour by the height."""
    edges = sorted({*ys, *(round(y + way * h / 2, 3) for _, y, _, h in holes for way in (-1, 1) if ys[0] < y + way * h / 2 < ys[-1])})
    edges = [edges[0]] + [b for a, b in zip(edges, edges[1:]) if b - a > 0.02]
    for y0, y1 in zip(edges, edges[1:]):
        mid = (y0 + y1) / 2
        here = sorted((u - w / 2, u + w / 2) for u, y, w, h in holes if abs(y - mid) < h / 2)
        # Without a window it is one piece, as broad as the corners of the near form allow.
        at = [0.0, *(e for hole in here for e in hole), long] if here else [0.0, long / 2, long / 2, long]
        for a, b in zip(at[::2], at[1::2]):
            if b - a > 0.02:
                m, base = brush(mid)
                sheet(k, m, s, (a, b), (y0, y1), base, seed, top, 0.0)


def towers(k, gate, outlines, openings):
    for t, outline in enumerate(outlines):
        ring = [vec(x, 0, z) for x, z in outline]
        inside = sum(ring) / 4
        for e in range(4):
            a, b = ring[e], ring[(e + 1) % 4]
            long, out = float(np.linalg.norm(b - a)), np.cross(b - a, UP)
            s = Side(a, b - a, out if out @ (a - inside) > 0 else -out)
            seed, foot = gate.seed + 31 + 10 * t + e, gate.boulders - 0.2 if gate.boulders else 0.0
            wall = lambda y: (k.stone, RUBBLE * 0.9) if y < foot else (k.wall, WALL * 0.98 * vec(*gate.tone))
            holed(k, s, long, (-0.05, *((foot,) if foot else ()), 14.0, gate.tower_eave), [o[:4] for o in openings[t][e]], wall, seed, gate.tower_eave)
            # The slits at the top, where the near form has them.
            away = abs((a + b)[2] / 2) > abs(inside[2]) + 1
            for i in range(0 if away else 5):
                if (i + e + t) % 3:
                    k.dark.brush, u = vec(0.05, 0.043, 0.036), long * (i + 0.5) / 5
                    k.dark.quad(*(s.at(u + x, 15.6 + y, 0.02) for x, y in ((-0.15, 0), (0.15, 0), (0.15, 1.1), (-0.15, 1.1))), normal=s.out)
            k.plain(k.cut, s.frame(), (0, long), (gate.tower_eave - 0.8, gate.tower_eave - 0.22), (0.0, 0.22), CUT * 0.80, skip="blr", spread=0)
            rise = gable(ring, e)
            if rise:
                q = [(0, gate.tower_eave - 0.2), (long, gate.tower_eave - 0.2), (long / 2, gate.tower_eave + rise)]
                k.wall.face([s.at(*p, 0.02) for p in q], s.out, [(u, -y) for u, y in q], tones=[0.95, 0.95, 0.75])
            for x in ((0, 0.7), (long - 0.7, long)):
                for y0, y1 in ((0.0, 2.4), (2.4, gate.tower_eave - 0.8)):
                    k.cut.brush, k.cut.shift = CUT * 0.80, np.zeros(2)
                    k.cut.quad(*(s.at(u, y, 0.02) for u, y in ((x[0], y0), (x[1], y0), (x[1], y1), (x[0], y1))), normal=s.out)


def corner(k, s, u, y):
    """The long and short stones up a corner as one band."""
    for y0, y1 in ((0.0, 2.4), (2.4, y)):
        k.cut.brush, k.cut.shift = CUT * 0.80, np.zeros(2)
        k.cut.quad(*(s.at(a, b, 0.02) for a, b in ((u[0], y0), (u[1], y0), (u[1], y1), (u[0], y1))), normal=s.out)


def wall_end(k, gate, at, way, long, seed):
    """The end of the wall of the city beside a gate (`parts.wall_end`)."""
    d, side = unit(vec(way[0], 0, way[1])), town(way)
    first, half, tone = vec(at[0], 0, at[1]) - d * COAT, THICK / 2 + COAT, WALL * 0.98 * vec(*gate.tone)
    ys = (-0.4, 2.5, 8.0, WALK)
    for n, out in enumerate((side, -side)):
        s = Side(first + out * half, d, out)
        sheet(k, k.wall, s, np.linspace(0, long + COAT, 5), ys, tone, seed + n, WALK, 0.0)
        corner(k, s, (0.0, 0.7), WALK - 0.30)
        k.plain(k.cut, s.frame(), (0, long), (WALK - 0.55, WALK - 0.02), (0.0, 0.25), CUT * 0.60, skip="blr", spread=0)
    s = Side(first - side * half, side, -d)
    sheet(k, k.wall, s, np.linspace(0, 2 * half, 3), ys, tone, seed + 2, WALK, 0.0)
    for u in ((0.0, 0.7), (2 * half - 0.7, 2 * half)):
        corner(k, s, u, WALK - 0.30)


def wall_tower(k, gate, middle, reach, high, seed):
    near, far = (vec(middle[0] + x * reach, 0, middle[1] + z * reach) for x, z in ((0, -1), (1, 0)))
    out, long = unit(vec(1, 0, -1)), reach * 2**0.5
    s = Side(near + out * COAT, far - near, out)
    sheet(k, k.wall, s, np.linspace(0, long, 5), (-0.4, 2.5, 8.0, 14.0, high), WALL * 0.98 * vec(*gate.tone), seed, high, 0.0)
    corner(k, s, (long - 0.7, long), high - 0.4)
    k.plain(k.cut, s.frame(), (0, long), (high - 0.75, high - 0.14), (0.0, 0.18), CUT * 0.75, skip="blr", spread=0)


def portcullis(k, gate, half):
    """Half as many bars, twice as broad. `half` is how far to each side it is seen."""
    x, foot = gate.grate
    arch = span(gate.inner, gate.half)
    rows = [y for y in np.arange(foot + 0.35, arch.y + arch.b - 0.3, 1.2)]
    for way in (-1, 1):
        k.oak.brush, k.oak.shift = OAK * 0.75, np.zeros(2)
        for z in np.arange(-half, half + 0.01, 0.86):
            k.oak.quad(vec(x, foot - 0.25, z - 0.12), vec(x, foot - 0.25, z + 0.12), vec(x, arch.high(z), z + 0.12), vec(x, arch.high(z), z - 0.12), normal=vec(way, 0, 0))
        for y in rows:
            wide = max(z for z in np.linspace(0, gate.half, 100) if arch.high(z) > y)
            k.oak.quad(vec(x, y - 0.13, -wide), vec(x, y - 0.13, wide), vec(x, y + 0.13, wide), vec(x, y + 0.13, -wide), normal=vec(way, 0, 0))


def leaf(k, gate, side):
    form = gate.leaves
    long, tall, d = form.long, form.high, form.thick / 2
    f = Side((0, 0, 0), (0, 0, side), (-1, 0, 0))
    k.oak.brush, k.oak.shift = OAK * 0.80, np.zeros(2)
    for out, tone in ((f, 1.0), (Side((0, 0, 0), (0, 0, side), (1, 0, 0)), 0.85)):
        for y0, y1, e in ((0.1, 0.72, 0.5), (0.72, tall, 1.0)):
            k.oak.brush = OAK * 0.66 * tone * e
            k.oak.quad(*(out.at(u, y, d - 0.06) for u, y in ((0, y0), (long, y0), (long, y1), (0, y1))), normal=out.out)
    k.plain(k.oak, f.frame(), (0, long), (0.1, tall), (-d + 0.06, d - 0.06), OAK * 0.75, skip="bfd", spread=0)
    if side == -1:
        # The lath over the gap.
        k.lath.brush = OAK * 0.75
        for way in (1, -1):
            k.lath.quad(*(f.at(u, y, d + 0.05) for u, y in ((long - LAP, 0.1), (long + GAP + LAP, 0.1), (long + GAP + LAP, tall), (long - LAP, tall))), normal=f.out * way)
    for y, share in ((1.62, 0.79), (3.95, 0.70), (6.25, 0.83)):
        k.iron.brush = RUST
        k.iron.quad(*(f.at(u, v, d - 0.045) for u, v in ((0, y - 0.09), (long * share, y - 0.09), (long * share, y + 0.09), (0, y + 0.09))), normal=f.out)


def bar(k, gate):
    k.plain(k.oak, Frame(), (-0.3, 0.3), (-0.23, 0.23), (-gate.half - 0.9, gate.half + 0.9), OAK * 1.2, skip="bf", spread=0)
