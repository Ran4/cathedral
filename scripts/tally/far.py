"""The same fronts as one sees them from far away: plain faces where the near ones have timbers with round
edges, and nothing thinner than a hand. `fronts.py` makes both from the same houses.

What is small has no material of its own here. `fold` lays it into the plain dark one, whose colour is
in its corners.
"""
from math import cos, pi, sin

import numpy as np

import portway
from kit import UP, Kit, Side, vec

# The plain material (`tally::Stuff::dark`), and what the others look like on average: the tint of each
# times its picture.
DARK = vec(0.08, 0.07, 0.06)
ALBEDO = dict(
    clay=vec(0.0569, 0.0513, 0.0408), iron=vec(0.0045, 0.0049, 0.0049), rope=vec(0.384, 0.340, 0.234),
    sack=vec(0.332, 0.301, 0.257), cloth=vec(0.364, 0.250, 0.103), cut=vec(0.353, 0.308, 0.2325),
)
# The largest colour that a corner can have (`pack.py`).
BRIGHT = 4.0


# What the near form shows in the places where this one has the material, against what it has there itself: before the
# plaster there are more posts, braces and frames than are drawn here, and in the oak there are cracks. Without this
# the walls would light up where the one takes over from the other.
SEEN = dict(plaster=vec(0.655, 0.62, 0.565), oak=vec(0.52, 0.51, 0.51), tile=vec(1.0, 1.05, 1.06))


def plain(name, colour):
    """A colour of another material, as one for the plain one."""
    return np.minimum(np.asarray(colour, float) * ALBEDO[name] / DARK, BRIGHT)


def fold(k, names):
    """Lay the meshes of these materials into the plain dark one."""
    dark = k.batches["dark"]
    for name in names:
        b = k.batches[name]
        first = len(dark.p)
        dark.p += b.p
        dark.s += b.s
        dark.n += b.n
        dark.uv += b.uv
        dark.c += [plain(name, colour[:3]) for colour in b.c]
        dark.i += [(p + first, q + first, r + first) for p, q, r in b.i]
        dark.moved |= b.moved
        b.p, b.s, b.n, b.uv, b.c, b.i = [], [], [], [], [], []


# The corners of a plain face lie in its worst shade: a post between two rails would be black all along. Measured in
# the four places that stand for a whole face, so far from its middle and clear of the timbers beside them, the shade
# of the corners has the mean of the face.
INNER, CLEAR = 0.577, 0.12


def probes(ring, way):
    middle = sum(ring) / len(ring)
    return [middle + (p - middle) * INNER + np.asarray(way, float) * CLEAR for p in ring]


def coarse(k, least=0.03):
    """Leave out the faces that are smaller than so many square metres, such as the broken edges of a beam."""
    for b in k.batches.values():
        p = np.array(b.p).reshape(-1, 3)
        b.i = [t for t in b.i if np.linalg.norm(np.cross(p[t[1]] - p[t[0]], p[t[2]] - p[t[0]])) > 2 * least]
        used = sorted({n for t in b.i for n in t})
        again = {n: m for m, n in enumerate(used)}
        b.p, b.s, b.n, b.uv, b.c = ([q[n] for n in used] for q in (b.p, b.s, b.n, b.uv, b.c))
        b.i = [tuple(again[n] for n in t) for t in b.i]
    return k


def flat(m, s, u, y, d, tone, long=1):
    """An upright piece that looks out to the street."""
    m.brush, m.shift = np.asarray(tone, float), np.zeros(2)
    ring = [s.at(u[0], y[0], d), s.at(u[1], y[0], d), s.at(u[1], y[1], d), s.at(u[0], y[1], d)]
    m.quad(*ring, normal=s.out, long=long, probes=probes(ring, s.out))


def under(m, s, u, y, d, tone):
    """The underside of what goes out over the street."""
    m.brush, m.shift = np.asarray(tone, float), np.zeros(2)
    m.quad(s.at(u[0], y, d[0]), s.at(u[1], y, d[0]), s.at(u[1], y, d[1]), s.at(u[0], y, d[1]), normal=-UP)


def side(m, s, u, y, d, way, tone):
    """An end of it, that looks along the street."""
    m.brush, m.shift = np.asarray(tone, float), np.zeros(2)
    ring = [s.at(u, y[0], d[0]), s.at(u, y[0], d[1]), s.at(u, y[1], d[1]), s.at(u, y[1], d[0])]
    m.quad(*ring, normal=s.along * way, probes=probes(ring, s.along * way))


def tiles(m, a, b, c, d, tone):
    m.brush, m.shift = np.asarray(tone, float), np.zeros(2)
    way = np.cross(b - a, d - a)
    m.quad(a, b, c, d, normal=way if way[1] > 0 else -way)


def front(h):
    """All that the house carries out, but for what stands on the ground."""
    k, s = Kit(1), h.side
    for n, p in enumerate(h.parts):
        other = h.parts[1 - n] if len(h.parts) > 1 else None
        wood = p.oak * 0.8
        if p.roof[0] == "bones":
            portway.far_bones(k, h, p, wood)
            continue
        for storey in sorted(p.outs):
            out, before = p.outs[storey], p.outs.get(storey - 1, 0.0)
            foot = p.feet[storey]
            head = p.feet[storey + 1] + 0.1 if storey + 1 in p.outs else h.eave
            boards = p.boarded[storey]
            clad = getattr(p, "clad", {}).get(storey)
            if clad is not None:
                # A wall hung with tiles (`opposite.py`).
                for a, b, low, high, tone in clad:
                    flat(k.dark, s, (a, b), (low, high), out - 0.09, np.minimum(tone / DARK, BRIGHT))
            else:
                flat(k.oak if boards else k.plaster, s, (p.a, p.b), (foot, head), out - 0.09, p.oak * 0.75 if boards else p.lime * 0.85)
            flat(k.oak, s, (p.a, p.b), (foot, foot + 0.34), out + 0.03, wood, 0)
            flat(k.oak, s, (p.a, p.b), (head - 0.2, head), out, wood, 0)
            if out - before > 0.05:
                under(k.oak, s, (p.a, p.b), foot, (before, out + 0.03), wood * 0.4)
            panes = [(u, w, f, t) for u, f, w, t, d, _ in h.panes if p.a < u < p.b and foot < f < head and abs(d - (out - 0.065)) < 0.02]
            # Those beside each other have one frame.
            frames = []
            for u, w, f, t in sorted(panes):
                if frames and u - w / 2 - frames[-1][1] < 0.3 and frames[-1][2:] == [f, t]:
                    frames[-1][1] = u + w / 2
                else:
                    frames.append([u - w / 2, u + w / 2, f, t])
            for a, b, f, t in frames:
                flat(k.oak, s, (a - 0.18, b + 0.18), (f - 0.20, f + t + 0.16), out - 0.08, wood)
            # The same timbers as near by, but for the short ones under the windows.
            studs, braces, rail = p.timbers.get(storey, ((), (), None)) if not boards else ((), (), None)
            tall = [q for q in studs if q[2] - q[1] > 1.1 and not any(a < q[0] < b for a, b, *_ in frames)]
            for u, low, high in tall or [(u, foot + 0.3, head - 0.1) for u in (p.a + 0.1, p.b - 0.1)]:
                # One sees their sides as well, for they stand out from the plaster.
                if h.street.nearer:
                    k.plain(k.oak, s.frame(u, low, out - 0.01), (-0.10, 0.10), (0, high - low), (-0.09, 0.0), p.oak, skip="udb", spread=0)
                    continue
                flat(k.oak, s, (u - 0.13, u + 0.13), (low, high), out - 0.01, p.oak)
            for u0, y0, u1, y1 in braces:
                lean = 0.12 * np.hypot(u1 - u0, y1 - y0) / abs(y1 - y0)
                ring = [s.at(u0 - lean, y0, out - 0.02), s.at(u0 + lean, y0, out - 0.02), s.at(u1 + lean, y1, out - 0.02), s.at(u1 - lean, y1, out - 0.02)]
                k.oak.brush, k.oak.shift = p.oak, np.zeros(2)
                k.oak.quad(*ring, normal=s.out, probes=probes(ring, s.out))
            if rail is not None:
                flat(k.oak, s, (p.a, p.b), (rail - 0.09, rail + 0.09), out - 0.03, wood, 0)
            for e, way in ((p.a, -1), (p.b, 1)):
                inner = 0.0 if other is None or other.roof[0] == "bones" or abs(e) > h.half - 0.01 else other.outs[storey]
                if out - inner > 0.05:
                    side(k.plaster, s, e, (foot, head), (inner, out), way, p.lime * 0.70)
                    side(k.oak, s, e + 0.01 * way, (foot, head), (out - 0.18, out + 0.03), way, wood)
            if other is not None and p.up < other.up:
                near = other.outs.get(storey - 1, 0.0)
                if min(out, other.outs[storey]) - near > 0.05:
                    side(k.oak, s, p.b if n == 0 else p.a, (foot, other.feet[storey] + 0.24), (near, min(out, other.outs[storey])), 1 if n == 0 else -1, wood * 0.6)
        top(k, h, p, wood)
    for c, half, deep, foot, head, out, lime, oak, tone in h.bay:
        flat(k.oak, s, (c - half, c + half), (foot, head - 0.5), out + deep - 0.09, oak * 0.75)
        under(k.oak, s, (c - half, c + half), foot, (out, out + deep), oak * 0.35)
        for way in (-1, 1):
            side(k.plaster, s, c + half * way, (foot, head - 0.5), (out, out + deep), way, lime * 0.75)
        if any(c == at for at, *_ in h.heads):
            continue
        tiles(k.tile, *(s.at(*q) for q in ((c - half - 0.2, head - 0.6, out + deep + 0.26), (c + half + 0.2, head - 0.6, out + deep + 0.26), (c + half + 0.2, head - 0.05, out), (c - half - 0.2, head - 0.05, out))), tone)
    for c, half, foot, peak, wall, near, back in h.heads:
        p, e = h.parts[0], half + 0.3
        k.plaster.brush, k.plaster.shift = p.lime * 0.8, np.zeros(2)
        k.plaster.face([s.at(c - half, foot, wall - 0.05), s.at(c + half, foot, wall - 0.05), s.at(c, peak, wall - 0.05)], s.out, [(-half, 0), (half, 0), (0, foot - peak)])
        low = foot - 0.3 * (peak - foot) / half
        for way in (-1, 1):
            tiles(k.tile, s.at(c + way * e, low, near), s.at(c + way * e, low, wall - 1.0), s.at(c, peak + 0.05, back), s.at(c, peak + 0.05, near), p.tiles * 0.9)
            k.oak.brush, k.oak.shift = p.oak * 0.8, np.zeros(2)
            k.oak.quad(s.at(c + way * e, low - 0.2, near), s.at(c + way * e, low, near), s.at(c, peak + 0.05, near), s.at(c, peak - 0.15, near), normal=s.out)
        k.tile.brush, k.tile.shift = p.tiles * 0.8, np.zeros(2)
        k.tile.face([s.at(c - half, foot, wall - 0.9), s.at(c + half, foot, wall - 0.9), s.at(c, peak, wall - 0.9)], -s.out, [(-half, 0), (half, 0), (0, foot - peak)])
    for u, foot, drop, out in h.long:
        k.beam(s.at(u, foot - drop, 0.08), s.at(u, foot, out * 0.8), 0.16, 0.18, h.parts[0].oak * 0.8, chip=0, ends=False)
    # What hangs in it has its colour and its breadth from `opposite.py`, across from the wall of the city.
    load, full = getattr(h, "load", (vec(0.75, 0.56, 0.36), 1.0))
    for u, root, tip, reach, wall, low, size, tone in h.hung:
        size = (size[0] * full, size[1], size[2] * full)
        k.beam(s.at(u, root, wall - 0.3), s.at(u, tip, reach), 0.24, 0.30, vec(0.42, 0.42, 0.42) * tone, chip=0)
        f = s.frame(u, low, reach - 0.25)
        k.plain(k.dark, f, (-size[0] / 2, size[0] / 2), (0, size[1]), (-size[2] / 2, size[2] / 2), load, spread=0)
        k.plain(k.dark, f, (-0.02, 0.02), (size[1], tip - low - 0.2), (-0.02, 0.02), vec(0.6, 0.45, 0.3), skip="ud", spread=0)
    for a, b in h.shored:
        k.beam(a, b, 0.16, 0.19, vec(0.42, 0.42, 0.42) * h.parts[0].oak, chip=0, ends=False)
    for u, f, w, t, out in h.lofts if h.street.nearer else ():
        # A hatch that stands open, with its frame and its two leaves.
        k.oak.brush, k.oak.shift = h.parts[0].oak * 0.85, np.zeros(2)
        for way in (-1, 1):
            hinge = u + way * w / 2
            ring = [s.at(hinge + way * 0.24 * w * a, y, out + 0.09 + 0.42 * w * a) for a, y in ((0, f), (1, f), (1, f + t), (0, f + t))]
            for turn in (-1, 1):
                k.oak.quad(*ring, normal=s.way(0.42 * turn, 0, -0.24 * way * turn))
        flat(k.oak, s, (u - w / 2 - 0.18, u + w / 2 + 0.18), (f - 0.20, f + t + 0.16), out - 0.08, h.parts[0].oak * 0.8)
        flat(k.dark, s, (u - w / 2, u + w / 2), (f, f + t), out - 0.06, vec(0.05, 0.05, 0.052))
    for u, arm_y, out, near, wide, high, middle, tone in h.boards:
        k.beam(s.at(u, arm_y, out - 0.1), s.at(u, arm_y + 0.06, near + wide + 0.22), 0.13, 0.16, tone, chip=0, ends=False)
        k.plain(k.dark, s.frame(u, middle, 0), (-0.035, 0.035), (-high / 2, high / 2), (near, near + wide), vec(0.75, 0.34, 0.26), skip="ud", spread=0)
    if h.id in h.street.across:
        import opposite

        opposite.afar(k, h)
    for name, share in SEEN.items():
        b = k.batches[name]
        b.c = [np.asarray(colour, float)[:3] * share for colour in b.c]
    return k


def top(k, h, p, wood):
    """The gable of a part of the house and its roof, or the roof with its eaves to the street."""
    s, (kind, *roof) = h.side, p.roof
    tone = p.tiles * 0.9
    if kind == "none":
        return
    if kind == "pent":
        a, b, low, high, back, out, hips = roof
        left, right = s.at(a + hips[0], high, back), s.at(b - hips[1], high, back)
        tiles(k.tile, s.at(a, low, out), s.at(b, low, out), right, left, tone)
        if hips[0]:
            tiles(k.tile, s.at(a, low, back), s.at(a, low, out), left + s.out * 0.03, left, tone)
        if hips[1]:
            tiles(k.tile, s.at(b, low, out), s.at(b, low, back), right, right + s.out * 0.03, tone)
        flat(k.oak, s, (a, b), (low - 0.14, low), out - 0.02, wood * 0.8, 0)
        return
    out, peak, slope, ends, single = roof
    half = p.wide / 2
    if out - p.top > 0.05:
        under(k.oak, s, (p.a, p.b), h.eave - 0.2, (p.top, out + 0.02), wood * 0.4)
    face = k.oak if p.boarded[-1] else k.plaster
    face.brush, face.shift = (p.oak * 0.7 if p.boarded[-1] else p.lime * 0.8), np.zeros(2)
    ring = [(-half, h.eave), (half, h.eave), (0.0, peak)]
    # Its corners are all under the roof, and there the whole gable would be black.
    lit = [(x * 0.35, y * 0.35 + (h.eave * 2 + peak) / 3 * 0.65) for x, y in ring]
    face.face([s.at(p.mid + x, y, out - 0.06) for x, y in ring], s.out, [(x, h.eave - y) for x, y in ring], probes=[s.at(p.mid + x, y, out - 0.06) for x, y in lit])
    flat(k.oak, s, (p.a, p.b), (h.eave - 0.2, h.eave + 0.2), out + 0.015, wood, 0)
    for t in (0.0, -0.4, 0.4):
        flat(k.oak, s, (p.mid + half * t - 0.08, p.mid + half * t + 0.08), (h.eave + 0.2, h.eave + (peak - h.eave) * (1 - abs(t))), out - 0.01, wood)
    near = out + 0.42
    for way, (e, far, end) in zip((-1, 1), ends if h.id not in h.street.flush else ()):
        low = lambda x: h.eave - (abs(x) - (h.wide / 2 if single else half)) * slope
        q = [s.at(p.mid + e, low(e) + 0.1, near), s.at(p.mid + end, low(end) + 0.1, far), s.at(p.mid, peak + 0.1, far), s.at(p.mid, peak + 0.1, near)]
        tiles(k.tile, *q, tone)
        # The boards under its edge, that one sees from the street, and the edge itself.
        k.oak.brush, k.oak.shift = wood * 0.7, np.zeros(2)
        down = UP * 0.12
        ring = [q[0] - down, s.at(p.mid + e, low(e), out), s.at(p.mid, peak, out), q[3] - down]
        k.oak.quad(*ring, normal=s.way(-way * slope, -1, 0), probes=probes(ring, s.way(-way * slope, -1, 1.2)))
        k.oak.brush = wood * 1.15
        edge = [q[0] - UP * 0.2, q[0], q[3], q[3] - UP * 0.2]
        k.oak.quad(*edge, normal=s.out, probes=probes(edge, s.out * 1.5))
        # And those behind it, from the wall on. One who stands higher up on the other side of the house sees in under
        # the roof there.
        k.oak.brush = wood * 0.45
        k.oak.quad(ring[1], q[1] - down, q[2] - down, ring[2], normal=s.way(-way * slope, -1, 0))
    if not single:
        # Behind it goes down into the old roof, as the near one does. Without this one saw the sky through it.
        k.tile.brush, k.tile.shift = p.tiles * 0.8, np.zeros(2)
        k.tile.face([s.at(p.mid - half, h.eave, -1.2), s.at(p.mid + half, h.eave, -1.2), s.at(p.mid, peak, -1.2)], -s.out, [(-half, 0), (half, 0), (0, h.eave - peak)])


def below(h, city, great):
    """The gates, the stalls and the awnings, on the ground of a city."""
    k, s = Kit(1), h.side
    wood = vec(0.30, 0.25, 0.19)
    if h.under["door"]:
        for way in (-1, 1):
            flat(k.dark, s, sorted((way * 0.71, way * 1.02)), (-0.1, 2.95), 0.11, plain("cut", (0.8, 0.67, 0.5)))
        flat(k.dark, s, (-0.71, 0.71), (2.66, 3.0), 0.14, plain("cut", (0.8, 0.67, 0.5)))
    for u, w, kind in h.openings:
        ground = min(h.foot(u - w, city), h.foot(u + w, city)) - 0.04
        if kind == "work":
            import glaziers

            glaziers.far_away(k, Side(s.at(0, h.floor(u, city), 0), s.along, s.out), u, h.shape(u), vec(0.86, 0.72, 0.55))
            continue
        if kind == "stall":
            flat(k.dark, s, (u - w, u + w), (ground - 0.3, ground + 2.42), 0.02, (0.35, 0.24, 0.15))
            flat(k.oak, s, (u - w - 0.08, u + w + 0.08), (ground + 2.42, ground + 2.6), 0.155, wood, 0)
            flat(k.oak, s, (u - w, u + w), (ground - 0.3, ground + 0.92), 0.10, wood * 0.75)
            for x in (-w, 0, w):
                flat(k.oak, s, (u + x - 0.08, u + x + 0.08), (ground + 0.9, ground + 2.5), 0.15, wood)
            continue
        half, foot, rise = great if kind == "great" else (w, 1.62, w * 0.92)
        for more, d, m, tone in ((0.3 * half / 1.05, 0.10, k.dark, plain("cut", (0.75, 0.63, 0.48))), (0.0, 0.12, k.oak, wood * 0.7)):
            m.brush, m.shift = np.asarray(tone, float), np.zeros(2)
            ring = [(-half - more, 0.0), (half + more, 0.0)] + [((half + more) * cos(t), foot + (rise + more) * sin(t)) for t in np.linspace(0, pi, 7)]
            m.face([s.at(u + x, ground + y, d) for x, y in ring], s.out, [(x, -y) for x, y in ring])
    for (u, half, top_, near, _), (hem, out, colour) in zip(h.sails, h.cloths.get(city, ())):
        q = [s.at(u - half, top_, near), s.at(u + half, top_, near), s.at(u + half, hem, out), s.at(u - half, hem, out)]
        way = np.cross(q[1] - q[0], q[3] - q[0])
        way = way if way[1] > 0 else -way
        for turn, share in ((1, 0.85), (-1, 0.45)):
            # The colour is that of the cloth as one sees it, with its picture.
            k.dark.brush = np.minimum(colour * share / DARK, BRIGHT)
            k.dark.quad(*(p + UP * 0.01 * turn for p in q), normal=way * turn)
    return k
