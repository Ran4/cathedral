"""The Harne Gate, the oldest: a pointed arch from the wall that stood there before this one, on boulders.

Messengers, carriers and pilgrims on foot come in here from the downstream road. Renn Skell keeps it on their father's roll, and would
rather be a carter: they know "every carter through that gate by name and half their dogs besides", and owe forty-eight sparks at dice
(`hrnsk`). The watch has a hut on the wall, and its washing hangs there.
"""
from math import cos, pi, sin

import numpy as np

import parts
from parts import CUT, DARK, FEET, OAK, RUBBLE, RUST, UP, WALL, Frame, Gate, Side, noise, span, vec
from stone import stroke

GATE = Gate(
    name="harne", middle=(10.5, -465.5), turn=-90.0, half=7.0, inner=(3.35, 9.3, "pointed"), towers=("gate_harne_1", "gate_harne_2"),
    string=14.0, grate=(-3.0, 8.05, 8.05), seed=3090, lanes=(0.0,), track=1.1, mend=0.16, tone=(0.90, 0.90, 0.88), boulders=3.0,
)
FIRES = ((-6.15, -2.35),)
# The hut on the wall, along it.
HUT = (-6.2, -1.3)


def store(k, gate, wood):
    """No store: a parapet that has lost half its teeth, and the hut of the watch."""
    half, foot = gate.half, gate.string
    for s, high, seed in ((gate.country, (1.0, 0.95, 0.35, 1.0, 0.0, 0.7), 21), (gate.city, (0.9, 0.0, 1.0, 0.5, 1.0, 0.95), 25)):
        parts.ledge(k, s, (-half, half), foot - 0.20, 0.22, 0.20, CUT * 0.80)
        parts.coursed(k, s, (-half, half), (foot + 0.02, foot + 1.0), WALL * vec(*gate.tone) * 0.98, step=1.6, seed=gate.seed + seed, top=foot + 1.8, d=0.06, new=parts.mended(seed, 0.2), most=2)
        k.plain(k.cut, s.frame(), (-half, half), (foot + 1.0, foot + 1.10), (-0.38, 0.11), CUT * 0.80, skip="blrd")
        k.plain(k.cut, s.frame(), (-half, half), (foot, foot + 1.0), (-0.38, -0.36), CUT * 0.6, skip="flrud")
        pitch = 2 * half / 6
        for i, h in enumerate(high):
            if h:
                parts.merlon(k, s, -half + pitch * (i + 0.5), foot + 1.10, 0.06, WALL * vec(*gate.tone), gate.seed + seed + i, 1.35, h, h > 0.8)
    k.tint(k.cut, CUT * 0.5, 0)
    k.cut.quad(vec(-3.2, foot + 0.1, -half), vec(3.2, foot + 0.1, -half), vec(3.2, foot + 0.1, half), vec(-3.2, foot + 0.1, half), normal=UP)
    hut(k, gate)
    # What the watch has washed.
    a, b = vec(0.6, foot + 5.0, sum(HUT) / 2 + 1.45), vec(0.4, foot + 5.25, half)
    k.rope([a + (b - a) * t - UP * 0.35 * sin(pi * t) for t in np.linspace(0, 1, 7)], 0.012, n=3)
    for t, wide, long, tone in ((0.18, 0.62, 0.85, (0.86, 0.82, 0.72)), (0.36, 0.55, 1.05, (0.42, 0.46, 0.52)), (0.56, 0.70, 0.75, (0.80, 0.70, 0.58)), (0.74, 0.30, 0.62, (0.86, 0.84, 0.78))):
        c = a + (b - a) * t - UP * (0.35 * sin(pi * t) + 0.01)
        way = parts.unit(b - a)
        for side in (-1, 1):
            k.sack.brush, k.sack.shift = vec(*tone) * 1.5, np.zeros(2)
            q = [c - way * wide / 2, c + way * wide / 2, c + way * wide * 0.46 - UP * long + vec(0.10, 0, 0), c - way * wide * 0.52 - UP * (long * 0.94) + vec(0.06, 0, 0)]
            k.sack.face([p + vec(0.004 * side, 0, 0) for p in q], vec(side, 0, 0), [(0, 0), (wide, 0), (wide, long), (0, long)])


def hut(k, gate):
    (z0, z1), foot, d = HUT, gate.string + 0.1, 2.35
    eave, ridge, c = foot + 2.35, foot + 4.35, (z0 + z1) / 2
    for s, at in ((Side((-d, 0, 0), (0, 0, 1), (-1, 0, 0)), 0), (Side((d, 0, 0), (0, 0, 1), (1, 0, 0)), 1)):
        # Its two gables look out over the road and in over the city.
        k.stone.brush, k.stone.shift = RUBBLE * 0.98, k.r.uniform(0, 1, 2)
        w, y0 = 0.42, foot + 1.35
        for a, b, low, high in ((z0, c - w, foot, eave), (c + w, z1, foot, eave), (c - w, c + w, foot, y0), (c - w, c + w, y0 + 0.8, eave)):
            k.stone.quad(*(s.at(u, y) for u, y in ((a, low), (b, low), (b, high), (a, high))), normal=s.out)
        k.stone.face([s.at(z0, eave), s.at(z1, eave), s.at(c, ridge)], s.out, [(z0, -eave), (z1, -eave), (c, -ridge)], tones=[1, 1, 0.8])
        k.dark.brush = vec(0.08, 0.065, 0.05)
        k.dark.quad(*(s.at(u, y, -0.22) for u, y in ((c - w, y0), (c + w, y0), (c + w, y0 + 0.8), (c - w, y0 + 0.8))), normal=s.out)
        for u in (c - w - 0.06, c, c + w + 0.06):
            k.plain(k.oak, s.frame(u, y0, 0), (-0.05, 0.05), (-0.05, 0.85), (-0.15, 0.03), OAK, skip="b")
        k.plain(k.cut, s.frame(c, y0, 0), (-w - 0.25, w + 0.25), (-0.18, -0.04), (0, 0.12), CUT * 0.9, skip="b")
        k.plain(k.oak, s.frame(c, y0 + 0.8, 0), (-w - 0.25, w + 0.25), (0.02, 0.20), (0, 0.05), OAK * 0.9, skip="b")
    for z, way in ((z0, -1), (z1, 1)):
        k.stone.brush = RUBBLE * 0.98
        s = Side((0, 0, z), (1, 0, 0), (0, 0, way))
        k.stone.quad(*(s.at(u, y) for u, y in ((-d, foot), (d, foot), (d, eave), (-d, eave))), normal=s.out)
        low, top = (z + way * 0.42, eave - 0.28), (c, ridge + 0.10)
        n = 3
        for i in range(n):
            p, q = (np.array(low) + (np.array(top) - low) * t for t in (i / n, (i + 1) / n))
            k.slate.brush, k.slate.shift = vec(1, 1, 1) * k.r.uniform(0.9, 1.1), np.zeros(2)
            k.slate.face([vec(-d - 0.35, p[1], p[0]), vec(d + 0.35, p[1], p[0]), vec(d + 0.35, q[1], q[0]), vec(-d - 0.35, q[1], q[0])], vec(0, 1, way * 0.8), [(0, -i), (5.4, -i), (5.4, -i - 1), (0, -i - 1)])
        k.oak.brush = DARK * 0.4
        k.oak.quad(vec(-d - 0.35, low[1] - 0.05, low[0]), vec(d + 0.35, low[1] - 0.05, low[0]), vec(d + 0.35, top[1] - 0.05, top[0]), vec(-d - 0.35, top[1] - 0.05, top[0]), normal=vec(0, -1, -way * 0.8))
        for x in (-d - 0.33, d + 0.33):
            k.beam(vec(x, low[1] - 0.05, low[0]), vec(x, top[1] - 0.05, top[0]), 0.06, 0.16, OAK, chip=0)
    # The stack goes up through the roof beside the ridge.
    f = Frame(0.6, c + 1.15)
    k.plain(k.cut, f, (-0.36, 0.36), (eave + 0.4, ridge + 1.05), (-0.32, 0.32), CUT * 0.72, skip="d", spread=0.05)
    k.plain(k.cut, f, (-0.45, 0.45), (ridge + 0.80, ridge + 0.98), (-0.41, 0.41), CUT * 0.85, spread=0.05)
    k.dark.brush = vec(0.03, 0.027, 0.024)
    k.dark.quad(f.at(-0.2, ridge + 1.056, -0.17), f.at(0.2, ridge + 1.056, -0.17), f.at(0.2, ridge + 1.056, 0.17), f.at(-0.2, ridge + 1.056, 0.17), normal=UP)


def flues(gate):
    """Where the smoke of the watch comes out (`hut`)."""
    return [(0.6, gate.string + 0.1 + 4.35 + 1.05, sum(HUT) / 2 + 1.15)]


def cart(k, s, u, y, size):
    """As a child would draw it, or a guard who wants one."""
    line = lambda *p: [stroke(k, s, np.array((u + a[0] * size, y + a[1] * size)), np.array((u + b[0] * size, y + b[1] * size)), 0.005, 0.016) for a, b in zip(p, p[1:])]
    line((0.1, 0.42), (1.0, 0.40), (1.06, 0.72), (0.05, 0.75), (0.1, 0.42))
    line((1.0, 0.45), (1.55, 0.36))
    for c in (0.3, 0.8):
        line(*((c + 0.20 * cos(2 * pi * i / 7), 0.22 + 0.20 * sin(2 * pi * i / 7)) for i in range(8)))


def dog(k, s, u, y, size, tail):
    line = lambda *p: [stroke(k, s, np.array((u + a[0] * size, y + a[1] * size)), np.array((u + b[0] * size, y + b[1] * size)), 0.005, 0.015) for a, b in zip(p, p[1:])]
    line((0.02, 0), (0.05, 0.42), (0.62, 0.44), (0.60, 0))
    line((0.20, 0), (0.18, 0.40))
    line((0.62, 0.44), (0.74, 0.62), (0.98, 0.52), (0.72, 0.42))
    line((0.76, 0.62), (0.74, 0.76))
    line((0.05, 0.42), (-0.16, 0.42 + tail))


def own(k, gate, openings):
    walls = {way: Side((0, 0, way * gate.half), (1, 0, 0), (0, 0, -way)) for way in (-1, 1)}
    # The bars that the watch puts up behind the grate if somebody rams it stand beside it, one to each side.
    for way, s in walls.items():
        k.pole(s.at(-4.75, 0.88, 0.085), s.at(-4.75, 7.7, 0.085), 0.075, OAK * 1.3, n=6, thin=0.75)
        k.plain(k.cut, s.frame(-4.75, 0, 0), (-0.27, 0.27), (0.22, 0.92), (0.01, 0.155), CUT * 0.62, skip="b")
        for y in (0.36, 0.78):
            k.plain(k.iron, s.frame(-4.75, y, 0), (-0.29, 0.29), (-0.035, 0.035), (0.0, 0.165), RUST, skip="b")
        k.plain(k.iron, s.frame(-4.75, 1.22, 0), (-0.13, 0.13), (-0.10, 0.10), (0.0, 0.03), RUST, skip="b")
        for y in (3.0, 5.4):
            k.plain(k.iron, s.frame(-4.75, y, 0), (-0.10, 0.10), (-0.03, 0.03), (0.0, 0.166), RUST, skip="b")
        for u in (-9.6, -10.6):
            parts.ringed(k, s, u, 1.15)
    # Every carter's cart and half their dogs, beside the fire of the watch.
    k.cut.brush, k.cut.shift = vec(1.30, 1.30, 1.25), np.zeros(2)
    s = walls[-1]
    for u, y, size in ((3.55, 1.72, 0.52), (4.75, 1.80, 0.58), (3.75, 1.12, 0.60), (5.95, 1.66, 0.46)):
        cart(k, s, u, y, size)
    for u, y, size, tail in ((5.0, 1.18, 0.44, 0.20), (5.75, 1.16, 0.34, 0.05), (6.35, 1.20, 0.40, 0.26)):
        dog(k, s, u, y, size, tail)
    # What they owe at dice, scratched where their father will not look: forty-eight sparks.
    k.cut.brush = CUT * 1.9
    for i in range(48):
        u, y = 3.75 + 0.075 * (i % 12) + 0.06 * (i % 12 // 6), 1.62 - 0.17 * (i // 12)
        stroke(k, walls[1], np.array((u, y)), np.array((u + 0.012, y + 0.125)), 0.005, 0.011)


def more(k, gate):
    """Where the grate goes: through the walk on the wall, just behind the parapet, and down on a sill of its own."""
    x = gate.grate[0]
    k.dark.quad(*(vec(x + a, gate.string + 0.104, b) for a, b in ((-0.12, -6.95), (0.16, -6.95), (0.16, 6.95), (-0.12, 6.95))), normal=UP)
    parts.threshold(k, gate, ((x - 0.36, x + 0.42),))
    crest(k, gate)


# The grate goes up before it, and its rows stand before these when it is up.
BEHIND, SILL, LIFT = 0.20, 8.09, 7.685


def crest(k, gate):
    """The grate is not as high as the arch. The point over it has bars of its own, that sit in the wall and never move."""
    x, arch = gate.grate[0] + BEHIND, span(gate.inner, gate.half)
    reach = lambda y: max(z for z in np.linspace(0, gate.half, 300) if arch.high(z) + 0.2 > y)
    for z in np.linspace(-gate.half + 0.24, gate.half - 0.24, round((2 * gate.half - 0.48) / 0.43) + 1):
        if arch.high(z) > SILL + 0.1:
            k.plain(k.oak, Frame(x, z), (-0.055, 0.055), (SILL, arch.high(z) + 0.2), (-0.055, 0.055), OAK * 0.95, skip="ud", spread=0.2)
    for y in np.arange(FEET + 0.30 + LIFT, arch.y + arch.b, 0.60):
        if reach(y) > 0.4:
            k.plain(k.oak, Frame(x + 0.075), (-0.035, 0.035), (y - 0.065, y + 0.065), (-reach(y), reach(y)), OAK * 0.85, skip="fb", spread=0.2)
    k.plain(k.oak, Frame(x), (-0.06, 0.12), (SILL - 0.14, SILL + 0.14), (-reach(SILL), reach(SILL)), OAK * 1.05, skip="fb", spread=0.1)


def own_afar(k, gate):
    x, arch = gate.grate[0] + BEHIND, span(gate.inner, gate.half)
    for way in (-1, 1):
        k.oak.brush, k.oak.shift = OAK * 0.75, np.zeros(2)
        for z in np.linspace(-gate.half + 0.3, gate.half - 0.3, round((2 * gate.half - 0.6) / 0.86) + 1):
            if arch.high(z) > SILL + 0.1:
                k.oak.quad(vec(x, SILL, z - 0.12), vec(x, SILL, z + 0.12), vec(x, arch.high(z), z + 0.12), vec(x, arch.high(z), z - 0.12), normal=vec(way, 0, 0))
        for y in np.arange(SILL, arch.y + arch.b - 0.1, 1.2):
            wide = max(z for z in np.linspace(0, gate.half, 100) if arch.high(z) > y)
            k.oak.quad(vec(x, y - 0.13, -wide), vec(x, y - 0.13, wide), vec(x, y + 0.13, wide), vec(x, y + 0.13, -wide), normal=vec(way, 0, 0))


def store_afar(k, gate):
    half, foot = gate.half, gate.string
    for s, high in ((gate.country, (1.0, 0.95, 0.35, 1.0, 0.0, 0.7)), (gate.city, (0.9, 0.0, 1.0, 0.5, 1.0, 0.95))):
        k.wall.brush, k.wall.shift = WALL * vec(*gate.tone) * 0.95, np.zeros(2)
        for side, out, tone in ((1, 0.06, 1.0), (-1, -0.38, 0.6)):
            k.wall.brush = WALL * vec(*gate.tone) * 0.95 * tone
            k.wall.quad(*(s.at(u, y, out) for u, y in ((-half, foot - 0.2), (half, foot - 0.2), (half, foot + 1.1), (-half, foot + 1.1))), normal=s.out * side)
        for i, h in enumerate(high):
            if h:
                k.plain(k.wall, s.frame(-half + half / 3 * (i + 0.5), 0, 0), (-0.67, 0.67), (foot + 1.1, foot + 1.1 + h), (-0.36, 0.06), WALL * vec(*gate.tone) * 0.9, skip="d", spread=0)
    (z0, z1), low, d = HUT, foot + 0.1, 2.35
    eave, ridge, c = low + 2.35, low + 4.35, (z0 + z1) / 2
    k.plain(k.stone, Frame(0, c), (-d, d), (low, eave), (z0 - c, z1 - c), RUBBLE * 0.9, skip="ud", spread=0)
    for x, way in ((-d, -1), (d, 1)):
        k.stone.face([vec(x, eave, z0), vec(x, eave, z1), vec(x, ridge, c)], vec(way, 0, 0), [(0, 0), (4.9, 0), (2.45, -2)])
    for z, way in ((z0, -1), (z1, 1)):
        k.slate.brush, k.slate.shift = vec(1, 1, 1), np.zeros(2)
        k.slate.face([vec(-d - 0.35, eave - 0.28, z + way * 0.42), vec(d + 0.35, eave - 0.28, z + way * 0.42), vec(d + 0.35, ridge + 0.1, c), vec(-d - 0.35, ridge + 0.1, c)], vec(0, 1, way * 0.8), [(0, 0), (5.4, 0), (5.4, -3), (0, -3)])
    k.plain(k.cut, Frame(0.6, c + 1.15), (-0.36, 0.36), (eave + 0.4, ridge + 1.05), (-0.32, 0.32), CUT * 0.72, skip="d", spread=0)


def finish(gate, meshes, moving=False, afar=False):
    """It lies in the wind and the rain from the river: moss at its foot and on everything that lies flat."""
    for name in ("wall", "cut", "stone"):
        a = meshes.get(name)
        if a is None:
            continue
        p, n, c = a["p"].astype(float), a["n"], a["c"][:, :3]
        share = 0.75 * np.exp(-np.maximum(p[:, 1] - 0.5, 0) / 0.9) + 0.65 * (n[:, 1] > 0.7) * (p[:, 1] > 2)
        share = share * (np.abs(p[:, 0]) > 3.0) * (0.7 + 0.8 * noise(p * 0.8, gate.seed))
        plain = np.ptp(c, axis=1) < 0.55 * np.maximum(c.max(1), 1e-6)
        share = (np.clip(share, 0, 0.8) * plain)[:, None]
        a["c"][:, :3] = (c * (1 - share) + c * vec(0.62, 0.86, 0.42) * share).astype(np.float32)
