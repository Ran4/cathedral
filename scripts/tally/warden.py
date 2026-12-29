"""The street behind the workshops of the Stone Gate, where the warden of the masons lives.

Hamel Stott holds that stone doesn't lie, and has a plumb line as long as his house hanging from its ridge. Stone carries
his storeys, and not oak. His daughter Sibbe keeps the tallies of the lime carts, on sticks as tall as a man with notches as
long as a hand: she says that it is for the carters. The long ladder and the hooks of the ward for a fire hang under the eaves
of the first house within the gate. And an errand child of nine has drawn with coal on the wall there, as high as it reaches.
"""
from math import cos, pi, sin

import numpy as np

from frame import OLD
from glaziers import colour
from kit import Arch, noise, unit, vec

PLASTER = vec(0.378, 0.306, 0.182)
STONE = vec(0.62, 0.57, 0.47)
LIME = vec(0.41, 0.395, 0.355)


def plumb(k, h, r):
    """A line from a beam under the ridge down over the whole front, with a bob of stone at its end. It hangs as
    high over the street as a load in a beam."""
    low = h.under["street"] + 3.56
    s, tiles = h.side, k.tile.arrays()["p"]
    u, d = (tiles - s.o) @ s.along, (tiles - s.o) @ s.out
    ridge, reach = float(tiles[np.abs(u) < 0.5, 1].max()), float(d.max())
    y, out = ridge - 0.42, reach + 0.34
    oak = OLD * 0.62
    k.beam(s.at(0, y, reach - 1.1), s.at(0, y, out + 0.14), 0.17, 0.20, oak)
    # A strut from the wall of the gable to the beam.
    k.beam(s.at(0, y - 0.85, reach - 0.62), s.at(0, y - 0.06, out - 0.12), 0.11, 0.12, oak * 0.95)
    top = low + 0.66
    k.rope([s.at(0, y + 0.12, out), s.at(0, top, out)], r=0.024, base=(0.60, 0.48, 0.34), n=5, parts=1)
    k.lathe(k.iron, s.frame(0, top - 0.09, out), [(0.0, 0.0), (0.05, 0.0), (0.05, 0.09), (0.0, 0.10)], n=7)
    k.cut.brush = STONE * 1.15
    k.lathe(k.cut, s.frame(0, low, out), [(0.0, 0.0), (0.04, 0.05), (0.16, 0.24), (0.23, 0.40), (0.215, 0.50), (0.10, 0.57), (0.0, 0.58)], n=12)


def corbels(k, h, foot, out, r, places):
    """Three stones over each other under the joists, each a hand farther out than the one below it."""
    for u in places:
        base = STONE * r.uniform(0.82, 1.02)
        wide = r.uniform(0.30, 0.36)
        for i, part in enumerate((0.86, 0.58, 0.30)):
            top = foot - 0.02 - 0.145 * i
            k.plain(k.cut, h.side.frame(u, 0, 0), (-wide / 2, wide / 2), (top - 0.14, top), (0.0, out * part), base * r.uniform(0.92, 1.06), skip="b")


def doorway(k, mason, h, r):
    """A flat arch of cut stones over the door of the house."""
    mason.ring(h.side, Arch(0.0, 2.74, 0.98, 0.20), (0.0, 0.32), (0.0, 0.10), 9, STONE)


def tallies(k, h, u, city, r):
    """Sticks as tall as a man, each on a cord from its peg. A notch is a cart of lime, and the fifth goes right across."""
    s, apart, long, wide, thick = h.side, 0.40, 1.92, 0.17, 0.05
    foot = max(h.foot(e, city) for e in np.linspace(u - 0.9, u + 0.9, 5)) + 0.40
    counts = (20, 20, 20, 13, 0)
    across, rail = apart * (len(counts) - 1) / 2 + 0.20, foot + long + 0.17
    k.plain(k.oak, s.frame(u, rail, 0), (-across, across), (-0.05, 0.05), (0.0, 0.045), OLD * 0.42, skip="b", grain=0)
    for i, count in enumerate(counts):
        x, d = u + apart * (i - (len(counts) - 1) / 2), 0.03
        up, turn = r.uniform(-0.03, 0.03), r.uniform(-0.016, 0.016)
        # It hangs by its upper end, so it is the foot that swings.
        at = lambda e, y, off=thick: s.at(x + e + turn * (y - long), foot + up + y, d + off)
        # Fresh hazel: pale, or the notches would not be seen across the street.
        k.oak.brush, k.oak.shift = vec(1.55, 1.42, 1.16) * r.uniform(0.82, 1.0), r.uniform(0, 1, 2)
        half = wide / 2
        k.oak.quad(at(-half, 0), at(half, 0), at(half, long), at(-half, long), normal=s.out)
        for e in (-half, half):
            k.oak.quad(at(e, 0, 0), at(e, 0), at(e, long), at(e, long, 0), normal=s.along * e)
        for y in (0, long):
            k.oak.quad(at(-half, y, 0), at(half, y, 0), at(half, y), at(-half, y), normal=vec(0, y - 1, 0), long=0)
        # Behind it the wall is dark.
        k.dark.brush = colour((0.028, 0.024, 0.020))
        k.dark.quad(at(-half - 0.02, 0.0, -0.02), at(half + 0.02, 0.0, -0.02), at(half + 0.02, long, -0.02), at(-half - 0.02, long, -0.02), normal=s.out)
        # The hole, and the cord from it over the peg.
        hole = long - 0.10
        k.dark.brush = colour((0.020, 0.016, 0.012))
        ring = [(0.026 * cos(t), hole + 0.026 * sin(t)) for t in np.linspace(0, 2 * pi, 7)[:-1]]
        k.dark.face([at(e, y, thick + 0.003) for e, y in ring], s.out, ring)
        peg = s.at(x, rail + 0.02, 0.075)
        k.pole(s.at(x, rail + 0.005, 0.03), s.at(x, rail + 0.02, 0.115), 0.016, OLD * 0.7, n=5)
        for e in (-0.017, 0.017):
            k.rope([at(e * 0.6, hole, thick + 0.012), peg + s.along * e], r=0.008, base=(0.62, 0.50, 0.36), n=4, parts=1)
        # Five and five from the foot, with room for a thumb between them.
        for n in range(count):
            y = 0.20 + n // 5 * 0.375 + n % 5 * 0.055 + r.uniform(-0.004, 0.004)
            left = -half if n % 5 == 4 else half - 0.105 + r.uniform(-0.012, 0.008)
            lean = r.uniform(-0.006, 0.006)
            k.dark.brush = colour(vec(0.050, 0.034, 0.022) * r.uniform(0.8, 1.2))
            k.dark.quad(at(left, y + 0.011 + lean, thick + 0.003), at(half, y, thick + 0.003), at(half, y + 0.028, thick + 0.003), at(left, y + 0.015 + lean, thick + 0.003), normal=s.out)
            k.dark.quad(at(half + 0.003, y, thick - 0.03), at(half + 0.003, y, thick), at(half + 0.003, y + 0.028, thick), at(half + 0.003, y + 0.028, thick - 0.03), normal=s.along)


def lime(k, h, u, city, r, hatch):
    """A shut hatch that the lime goes in by, and what has run down and blown from it over the wall."""
    s = h.side
    ground = h.foot(u, city)
    sill, high = ground + 1.0, 1.25
    # From one foot of it up over the hatch and down to the other. Below the sill it has run in streaks.
    left = [(-1.38, -0.25), (-1.22, 0.20), (-1.30, 0.42), (-1.02, 0.80), (-1.08, 1.20), (-0.92, 1.70), (-0.95, 2.15), (-0.62, 2.42)]
    ring = [(u + x * r.uniform(0.93, 1.07), ground + y + r.uniform(-0.05, 0.05) * (y > 0)) for x, y in left + [(0.1, 2.52)] + [(-x, y) for x, y in reversed(left)]]
    k.plaster.brush, k.plaster.shift = LIME / PLASTER, r.uniform(0, 1, 2)
    flaked(k, s, ring, ground)
    hatch(k, s, u, sill, 1.35, high, r)


def flaked(k, s, ring, ground, seed=1060):
    """A coat of lime within a ring, as it wears off stone: whole at its heart, and round it a band where it has let go in
    spots, with islands left past them. It is thin, and so dark, where it ends."""
    cell, band, whole = 0.058, 0.21, 0.80
    ring = np.array(ring)
    low, high = ring.min(0) - 0.22, ring.max(0) + 0.22
    xs, ys = (np.arange(a, b + cell, cell) for a, b in zip(low, high))
    at = np.stack(np.meshgrid(xs, ys, indexing="ij"), -1)
    flat = at.reshape(-1, 2)
    a, b = ring, np.roll(ring, -1, 0)
    t = np.clip(((flat[:, None] - a) * (b - a)).sum(-1) / ((b - a) ** 2).sum(-1), 0, 1)
    far = np.linalg.norm(flat[:, None] - a - t[..., None] * (b - a), axis=-1).min(1)
    over = (a[:, 1] > flat[:, None, 1]) != (b[:, 1] > flat[:, None, 1])
    cross = a[:, 0] + (flat[:, None, 1] - a[:, 1]) / np.where(b[:, 1] == a[:, 1], 1, b[:, 1] - a[:, 1]) * (b[:, 0] - a[:, 0])
    far *= np.where((over & (flat[:, None, 0] < cross)).sum(1) % 2, 1, -1)
    spots = lambda often, own: noise(np.stack([flat[:, 0] * often, flat[:, 1] * often * 1.25, flat[:, 0] * 0 + own], 1), seed)
    coat = (np.clip(far / band, -4, 4) + 0.50 * spots(3.1, 1.5) + 0.70 * spots(8.3, 7.5) + 0.75 * spots(16.5, 13.5)).reshape(at.shape[:2])
    tone = 0.44 + 0.56 * np.clip(coat / whole, 0, 1) ** 0.8
    # Uneven, or one sees the net. Where it is whole its rows are straight.
    at = at + np.random.default_rng(seed).uniform(-0.28, 0.28, at.shape) * cell * (coat < whole)[..., None]

    def laid(points, tones):
        k.plaster.face([s.at(*p, 0.012) for p in points], s.out, [(p[0], -p[1]) for p in points], tones=tones, probes=[s.at(*p, 0.2) for p in points])

    for j in range(len(ys) - 1):
        run = None
        for i in range(len(xs)):
            corners = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            last = i == len(xs) - 1
            full = not last and all(coat[c] >= whole for c in corners)
            if full:
                run = i if run is None else run
                continue
            if run is not None:
                laid([at[run, j], at[i, j], at[i, j + 1], at[run, j + 1]], [1.0] * 4)
                run = None
            if last:
                break
            points, tones = [], []
            for c, d in zip(corners, corners[1:] + corners[:1]):
                if coat[c] > 0:
                    points.append(at[c])
                    tones.append(tone[c])
                if (coat[c] > 0) != (coat[d] > 0):
                    share = coat[c] / (coat[c] - coat[d])
                    points.append(at[c] + (at[d] - at[c]) * share)
                    tones.append(0.44)
            if len(points) > 2 and max(p[1] for p in points) > ground - 0.3:
                laid(points, tones)


def coal(k, s, points, r, wide=0.028):
    """A line of coal through these places on the wall. The hand does not press as hard all the way, and the plaster is
    rough: it is broad and dark, then thin and grey, and here and there it has not taken at all."""
    way, last = [np.array(points[0], float)], None
    for p, q in zip(points, points[1:]):
        p, q = np.array(p, float), np.array(q, float)
        way += [p + (q - p) * t for t in np.linspace(0, 1, max(1, round(np.linalg.norm(q - p) / 0.045)) + 1)[1:]]
    way = np.array(way)
    way[1:-1] += r.uniform(-0.0035, 0.0035, (len(way) - 2, 2))
    seat = np.column_stack([way, np.zeros(len(way))])
    press = 0.60 + 0.55 * noise(seat * 5.5, 31) + 0.50 * noise(seat * 17.0, 32) + r.uniform(-0.10, 0.10, len(way))
    # It begins hard, and is lifted off.
    press = np.clip(press * np.interp(np.arange(len(way)), (0, len(way) - 3, len(way) - 1), (1.0, 1.0, 0.6)), 0.0, 1.0)
    k.dark.brush = vec(1.0, 1.0, 1.0)
    grey = lambda e: colour(vec(0.245, 0.225, 0.195) * (1 - e) + vec(0.050, 0.048, 0.046) * e)
    for i, (p, q) in enumerate(zip(way, way[1:])):
        a, b = press[i], press[i + 1]
        if (a + b) / 2 < 0.17:
            continue
        on = (q - p) / max(1e-6, np.linalg.norm(q - p))
        side, more = np.array((-on[1], on[0])), on * 0.004
        at = lambda e, share: side * wide * (0.30 + 0.75 * e) * share
        ring = [p - more - at(a, r.uniform(0.35, 0.60)), q + more - at(b, r.uniform(0.35, 0.60)), q + more + at(b, r.uniform(0.35, 0.60)), p - more + at(a, r.uniform(0.35, 0.60))]
        k.dark.face([s.at(*e, 0.012) for e in ring], s.out, [(0, 0)] * 4, tones=[grey(e) for e in (a, b, b, a)])


def drawings(k, h, u, r):
    """The crane of Coswald's Yard with the man in its wheel, a horse with its cart, and a key."""
    s, base = h.side, 1.16
    circle = lambda x, y, a, n=11: [(x + a * cos(t), y + a * sin(t)) for t in np.linspace(0, 2 * pi, n + 1)]
    draw = lambda *points: coal(k, s, [(u + x + r.uniform(-0.008, 0.008), base + y + r.uniform(-0.008, 0.008)) for x, y in points], r)
    # The crane, its braces and a stone on the rope.
    draw((-0.95, 0.0), (-0.94, 0.62))
    draw((-1.24, 0.55), (-0.62, 0.60))
    draw((-0.94, 0.38), (-1.12, 0.56))
    draw((-0.94, 0.38), (-0.76, 0.58))
    draw((-1.21, 0.55), (-1.20, 0.24))
    draw((-1.27, 0.24), (-1.13, 0.24), (-1.13, 0.12), (-1.27, 0.12), (-1.27, 0.24))
    # The wheel is larger than the crane, and so is the man.
    draw(*circle(-0.36, 0.27, 0.27))
    draw((-0.64, 0.58), (-0.40, 0.53))
    draw((-0.36, 0.05), (-0.36, 0.28))
    draw(*circle(-0.36, 0.34, 0.06, 7))
    draw((-0.46, 0.20), (-0.26, 0.22))
    draw((-0.44, 0.02), (-0.36, 0.11), (-0.27, 0.02))
    # A horse with too many legs, and the cart.
    draw((0.12, 0.22), (0.46, 0.22), (0.56, 0.38), (0.66, 0.34))
    for x in (0.14, 0.22, 0.32, 0.41, 0.46):
        draw((x, 0.21), (x + 0.01, 0.02))
    draw((0.10, 0.22), (0.05, 0.10))
    draw((0.80, 0.14), (1.24, 0.14), (1.28, 0.30))
    draw((0.80, 0.14), (0.77, 0.29))
    draw((0.48, 0.18), (0.80, 0.18))
    draw(*circle(1.02, 0.08, 0.08, 8))
    # The key to the chest, which it is looking for.
    draw(*circle(0.72, 0.52, 0.06, 7))
    draw((0.78, 0.52), (1.08, 0.53), (1.08, 0.45))
    draw((1.00, 0.53), (1.00, 0.46))


def ladder(k, h, r):
    """The long ladder of the ward on its irons under the eaves, over the windows, and two hooks to pull burning boards
    down with. All of it lies as flat to the wall as a shutter."""
    s, wood = h.side, OLD * vec(0.50, 0.53, 0.58)
    a, b, low, high, d = -6.15, 2.95, 2.765, 3.105, 0.070
    irons = (-5.75, -3.25, -0.45, 1.40)
    sag = lambda u: -0.016 * abs(sin(pi * np.interp(u, irons, range(len(irons)))))
    line = np.linspace(a, b, 8)
    for y, thin in ((low, 1.0), (high, 0.94)):
        tone = wood * r.uniform(0.92, 1.08)
        for i, (p, q) in enumerate(zip(line, line[1:])):
            k.pole(s.at(p, y + sag(p), d), s.at(q, y + sag(q), d), 0.037 * thin, tone, n=6, thin=1.0, ends=i in (0, len(line) - 2), spread=0.03)
    for u in np.arange(a + 0.22, b - 0.1, 0.305):
        e = u + r.uniform(-0.012, 0.012)
        k.pole(s.at(e, low - 0.052 + sag(e), d), s.at(e + r.uniform(-0.01, 0.01), high + 0.05 + sag(e), d), 0.0165, wood * r.uniform(0.95, 1.35), n=5, thin=1.0, ends=False)
    rust = (1.5, 1.05, 0.8)
    under = low - 0.043
    # The first two irons go on down and carry the hooks.
    hung = (2.36, 2.16)
    for n, u in enumerate(irons):
        foot = hung[1] - 0.10 if n < 2 else under - 0.16
        f = s.frame(u, 0, 0)
        k.plain(k.iron, f, (-0.022, 0.022), (foot, under + 0.10), (0.0, 0.010), rust, skip="b")
        for y in (under, *(e - 0.024 for e in (hung if n < 2 else ()))):
            k.plain(k.iron, f, (-0.018, 0.018), (y - 0.012, y), (0.008, 0.122), rust, skip="b")
            k.plain(k.iron, f, (-0.018, 0.018), (y, y + 0.055), (0.110, 0.122), rust, skip="d")
    for y, way in zip(hung, (1, -1)):
        p, q = (-6.10, -3.05) if way > 0 else (-3.02, -6.02)
        k.pole(s.at(p, y, d), s.at(q, y + r.uniform(-0.01, 0.01), d), 0.025, wood * r.uniform(1.1, 1.3), n=5, thin=0.9)
        # Its iron: a socket, a spike, and the hook that comes back under it.
        tip = lambda e, up: s.at(p - way * e, y + up, d)
        k.pole(tip(-0.20, 0), tip(0.02, 0), 0.030, rust, k.iron, 5, 1.0)
        k.pole(tip(0.0, 0), tip(0.20, 0.0), 0.014, rust, k.iron, 4, 0.3)
        for (e0, u0), (e1, u1) in zip(((0.02, 0.0), (0.10, -0.045), (0.10, -0.10)), ((0.10, -0.045), (0.10, -0.10), (0.0, -0.155))):
            k.pole(tip(e0, u0), tip(e1, u1), 0.013, rust, k.iron, 4, 0.85, ends=False)


def shed(k, h, city, r):
    """The long low house: Sibbe Stott's tallies between its windows, and the hatch for the lime at its far end."""
    from fronts import hatch

    if city:
        tallies(k, h, 0.33, city, r)
        lime(k, h, 5.0, city, r, hatch)


def drawn(k, h, city, r):
    """The house of the errand child, with its drawings under the ladder of the ward."""
    if not city:
        drawings(k, h, 0.2, r)
        ladder(k, h, r)


def shed_afar(k, h, city):
    if not city:
        return
    s, foot = h.side, h.foot(0.33, city) + 0.40
    k.oak.brush = vec(1.55, 1.42, 1.16) * 0.8
    for i in range(5):
        x = 0.33 + 0.40 * (i - 2)
        k.oak.quad(s.at(x - 0.085, foot, 0.08), s.at(x + 0.085, foot, 0.08), s.at(x + 0.085, foot + 1.92, 0.08), s.at(x - 0.085, foot + 1.92, 0.08), normal=s.out)


def drawn_afar(k, h, city):
    """The rails of the ladder. Nobody sees its rungs or lines of coal from there."""
    if city:
        return
    k.oak.brush = OLD * 0.8
    for y in (2.765, 3.105):
        k.oak.quad(h.side.at(-6.15, y - 0.037, 0.1), h.side.at(2.95, y - 0.037, 0.1), h.side.at(2.95, y + 0.037, 0.1), h.side.at(-6.15, y + 0.037, 0.1), normal=h.side.out, long=0)


PIECES, AFAR = dict(shed=shed, drawn=drawn), dict(shed=shed_afar, drawn=drawn_afar)
