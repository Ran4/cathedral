"""What only the Needle has: the two walls that one squeezes between, three metres apart. They are patched
with plaster that has cracked and come off, propped with timbers of which none stands upright any more,
and stand on stones that every load has scraped. All of it lies flat, for people walk close by.
"""
from math import cos, pi, sin

import numpy as np

import glaziers
from kit import UP, Mason, Side, vec
from square import OLD, shingles

PLASTER = vec(0.378, 0.306, 0.182)
# Old plaster in a lane without sun, on the lower house and on the higher.
LIMES = dict(low=vec(0.300, 0.255, 0.192), high=vec(0.345, 0.292, 0.220))
TARRED = OLD * vec(0.37, 0.365, 0.36)
STONES = vec(0.50, 0.465, 0.38)
# What the lantern sends out, in lumens.
LANTERN = 900_000


def scab(k, s, u, y, wide, high, r, lime, foot=None):
    """Where the plaster has come off the small stones of the wall, with a ragged edge. Over `foot` it
    goes on into the stones that the wall stands on."""
    n = 72 if wide > 3 else 40 if wide > 1.2 else 22
    turn = np.linspace(0, 2 * pi, n + 1)[:-1]
    a, b, c, d = r.uniform(0, 2 * pi, 4)
    far = 0.72 + 0.13 * np.sin(2 * turn + a) + 0.10 * np.sin(3 * turn + b) + 0.07 * np.sin(7 * turn + c) + 0.05 * np.sin(12 * turn + d) + r.uniform(-0.045, 0.045, n)
    ring = [(u + wide / 2 * f * cos(t), y + high / 2 * f * sin(t)) for f, t in zip(far, turn)]
    if foot is not None:
        ring = [(p, max(q, foot)) for p, q in ring]
    k.stone.brush, k.stone.shift = vec(1.05, 0.90, 0.72) * r.uniform(0.85, 1.1), r.uniform(0, 1, 2)
    k.plaster.brush, k.plaster.shift = lime * 0.92 / PLASTER, r.uniform(0, 1, 2)
    # The plaster over it throws a little shade on the stones. Its broken edge is as grey as the rest.
    edge = [0.5 if sin(t) > 0.2 else 0.9 for t in turn]
    thick = r.uniform(0.006, 0.026, n)
    lip = [(p + w * cos(t), q + w * sin(t)) for (p, q), w, t in zip(ring, thick, turn)]
    for i in range(n):
        j = (i + 1) % n
        tri = [(u, y), ring[i], ring[j]]
        # The stones are small here: the picture is drawn at less than half its size.
        k.stone.face([s.at(*q, 0.010) for q in tri], s.out, [(q[0] * 2.3, -q[1] * 2.3) for q in tri], tones=[1.0, edge[i], edge[j]], probes=[s.at(*q, 0.2) for q in tri])
        if foot is None or max(ring[i][1], ring[j][1]) > foot + 0.01:
            four = [ring[i], ring[j], lip[j], lip[i]]
            k.plaster.face([s.at(*q, e) for q, e in zip(four, (0.020, 0.020, 0.007, 0.007))], s.out, [(q[0], -q[1]) for q in four], probes=[s.at(*q, 0.2) for q in four])


def skin(k, h, city, side, top, r):
    """The wall of one of the houses, from the street up to what it carries out: `top` where that is lowest."""
    s, mason = h.side.moved(0.028), Mason(k)
    half, lime = h.half, LIMES[side]
    foot = lambda u: h.foot(u, city)
    low = min(foot(u) for u in (-half, 0, half))
    door = [(-0.98, 0.98, -1.0, 3.02)] * h.under["door"]
    for p in h.parts:
        # One half of a broad house begins higher than the other. Both have their squares at the same heights,
        # or one would see the wall behind through the seams.
        full = p.feet[min(p.feet)] + 0.05
        ends = max(p.a, -half + 0.02), min(p.b, half - 0.02)
        mason.wall(k.plaster, s, ends, (low - 0.3, full), holes=door, step=0.75, base=lime / PLASTER, top=full, foot=low + 0.2, seed=11 if side == "low" else 23)
    # Stones at the foot, worn round, with moss between them.
    u = -half + 0.03
    while u < half - 0.1:
        to = min(half - 0.03, u + r.uniform(0.38, 0.78))
        if not (h.under["door"] and u < 1.12 and to > -1.12):
            y = foot((u + to) / 2)
            for n, (tall, out) in enumerate(((r.uniform(0.26, 0.36), 0.125), (r.uniform(0.18, 0.28), 0.10))):
                base = y - 0.25 if n == 0 else y + 0.31
                k.block(h.side.frame(0, 0, 0), (u + 0.006, to - 0.006), (base, y + 0.30 if n == 0 else base + tall), (0, out + r.uniform(-0.02, 0.02)), base=STONES * (vec(0.62, 0.68, 0.50) if n == 0 else vec(0.85, 0.83, 0.76)) * r.uniform(0.7, 1.05), skip="bd", chip=0.03)
        u = to
    # Where the plaster has gone, in great tongues by the ground and in scabs higher up.
    busy = [(-1.3, 1.3, -9, 3.3)] * h.under["door"] + [q for q in h.doors_here]
    clear = lambda a, b, c, d: all(b < q[0] or a > q[1] or d < q[2] or c > q[3] for q in busy)
    fields = []
    for u, y, wide, high in h.bare_here:
        # A whole field where nothing is left of it.
        scab(k, s, u, foot(u) + y, wide, high, r, lime, foot(u) + 0.5)
        fields.append((u, foot(u) + y, wide, high))
        busy.append((u - wide * 0.45, u + wide * 0.45, -9, foot(u) + y + high * 0.45))
    count = 0
    for n in range(90):
        big = n < 14
        wide, high = (r.uniform(1.5, 2.6), r.uniform(1.0, 1.7)) if big else (r.uniform(0.35, 1.0), r.uniform(0.3, 0.8))
        u = r.uniform(-half + wide / 2 + 0.1, half - wide / 2 - 0.1)
        y = foot(u) + (0.62 + high * 0.30 if big else r.uniform(0.9, max(1.0, top - foot(u) - 0.5)))
        if count < 13 and y + high / 2 < top - 0.1 and clear(u - wide / 2, u + wide / 2, y - high / 2, y + high / 2):
            scab(k, s, u, y, wide, high, r, lime, foot(u) + 0.5 if big else None)
            fields.append((u, y, wide, high))
            busy.append((u - wide / 2 - 0.25, u + wide / 2 + 0.25, y - high / 2 - 0.2, y + high / 2 + 0.2))
            count += 1
    # Under the beams and over the doors the mortar has rotted, and whole fields have come down. They are as far
    # under the top as the table says, where nothing else lies.
    own = np.random.default_rng(97 if side == "low" else 98)
    for u, down, wide, high in h.fallen_here:
        y = top - down
        apart = lambda v, z, w, t: abs(u - v) > (wide + w) * 0.46 or abs(y - z) > (high + t) * 0.46
        if y - high / 2 > foot(u) + 0.7 and all(apart(*q) for q in fields):
            scab(k, s, u, y, wide, high, own, lime)
            fields.append((u, y, wide, high))


def timbers(k, h, city, posts, rails, braces, top, r):
    """Posts that lean, a rail that sags, and long braces."""
    s = h.side
    for u, lean in posts:
        ground = h.foot(u, city)
        k.beam(s.at(u, ground - 0.2, 0.07), s.at(u + lean, top, 0.075), 0.23, 0.17, TARRED * r.uniform(0.85, 1.2), up=s.out, chip=0.02, ends=False, cut=1.6)
    for a, b, y0, y1 in rails:
        k.beam(s.at(a, y0, 0.065), s.at(b, y1, 0.065), 0.16, 0.24, TARRED * r.uniform(0.9, 1.15), up=UP, chip=0.018, cut=1.8)
    for a, y0, b, y1 in braces:
        k.beam(s.at(a, y0, 0.055), s.at(b, y1, 0.055), 0.20, 0.13, TARRED * r.uniform(0.95, 1.2), up=s.out, chip=0.015, cut=1.6)


def plank_door(k, h, city, u, wide, tall, r, hood):
    """An old door of planks that nobody opens, deep in its frame, and perhaps a small roof over it."""
    s = h.side
    y = h.foot(u, city)
    f = s.frame(u, y, 0.03)
    k.dark.brush = vec(0.10, 0.09, 0.08)
    k.dark.quad(f.at(-wide / 2, 0, 0.004), f.at(wide / 2, 0, 0.004), f.at(wide / 2, tall, 0.004), f.at(-wide / 2, tall, 0.004), normal=f.z)
    n = max(3, round(wide / 0.19))
    for i in range(n):
        k.plain(k.oak, f, (-wide / 2 + wide * i / n + 0.004, -wide / 2 + wide * (i + 1) / n - 0.004), (0.04, tall + 0.05), (0, 0.03 + r.uniform(0, 0.012)), TARRED * 1.55, skip="bdu", spread=0.25)
    for e in (0.32, tall - 0.42):
        k.plain(k.dark, f, (-wide / 2 + 0.02, wide / 2 - 0.12), (e, e + 0.06), (0.03, 0.055), glaziers.colour((0.016, 0.015, 0.014)), skip="b")
    for way in (-1, 1):
        k.beam(f.at(way * (wide / 2 + 0.08), -0.1, 0.05), f.at(way * (wide / 2 + 0.07), tall + 0.05, 0.055), 0.17, 0.15, TARRED, up=f.z, chip=0.015, ends=False)
    k.beam(f.at(-wide / 2 - 0.24, tall + 0.10, 0.055), f.at(wide / 2 + 0.24, tall + 0.13, 0.055), 0.15, 0.19, TARRED * 1.1, chip=0.018)
    k.block(f, (-wide / 2 - 0.12, wide / 2 + 0.12), (-0.2, 0.05), (-0.03, 0.125), base=STONES * 0.8, skip="bd")
    if hood:
        # Over the heads of all who pass, and no farther out than a hand reaches.
        low, high, out = max(2.80, tall + 0.42), max(2.80, tall + 0.42) + 0.46, 0.62
        a, b = -wide / 2 - 0.42, wide / 2 + 0.42
        shingles(k, f.at(a, low, out), f.at(b, low - 0.03, out), f.at(b, high, 0.0), f.at(a, high, 0.0), 77)
        for x in (a + 0.12, b - 0.12):
            k.beam(f.at(x, low - 0.03, 0.02), f.at(x, low - 0.05, out - 0.06), 0.08, 0.10, TARRED, chip=0)
            k.beam(f.at(x, low - 0.02, out - 0.16), f.at(x, high - 0.05, 0.03), 0.07, 0.07, TARRED, chip=0, ends=False)


def lantern(k, h, city, u, out, high):
    """An iron arm and a lantern that burns by day as well, for no sun gets down here."""
    s, y = h.side, h.foot(u, city) + high
    iron = glaziers.colour((0.014, 0.013, 0.013))
    f = s.frame(u, 0, 0)
    k.plain(k.dark, f, (-0.014, 0.014), (y + 0.52, y + 0.55), (0.02, out + 0.05), iron, skip="b")
    k.plain(k.dark, f, (-0.02, 0.02), (y + 0.30, y + 0.62), (0.02, 0.045), iron, skip="b")
    for a, b in (((y + 0.33, 0.05), (y + 0.52, out * 0.7)),):
        k.beam(s.at(u, a[0], a[1]), s.at(u, b[0], b[1]), 0.022, 0.022, iron, chip=0, m=k.dark)
    k.plain(k.dark, s.frame(u, y + 0.46, out), (-0.008, 0.008), (0, 0.07), (-0.008, 0.008), iron)
    glaziers.lantern(k, s.frame(u, y, out), size=0.095, high=0.34)
    # Its light comes from a little farther out than the flame, or the wall right beside it would be white.
    k.told.append(("lamp", *s.at(u, y + 0.15, out + 0.32), LANTERN))


def build(k, h, city, r):
    """The wall that this house has on the lane, in the heights of a city."""
    top = min(h.low, *(p.feet[min(p.feet)] for p in h.parts)) - 0.02
    street = lambda u: h.foot(u, city)
    if h.id == "omb_f0136":
        # The lower house, with the door that is used and one that nobody opens any more.
        h.doors_here, h.bare_here = [(2.55, 4.05, -1, 2.9)], ()
        h.fallen_here = [(4.62, 0.82, 1.15, 1.05), (3.12, 0.76, 1.35, 0.72), (-4.35, 0.70, 1.25, 1.0)]
        skin(k, h, city, "low", top, r)
        timbers(k, h, city, [(-5.0, 0.05), (-2.55, -0.10), (1.55, 0.08), (4.75, -0.06)], [(-5.15, -1.05, top - 0.22, top - 0.30), (1.1, 5.1, top - 0.26, top - 0.16)],
                [(-4.75, top - 1.7, -2.75, top - 0.35), (4.55, street(4.5) + 1.35, 1.85, top - 0.4)], top, r)
        plank_door(k, h, city, 3.3, 0.92, 1.92, r, False)
        lantern(k, h, city, 1.15, 0.62, 2.78)
        return
    # The higher one is a tall bare wall, with a small roof over an old door.
    ground = street(-2.9)
    h.doors_here, h.bare_here = [(-3.75, -2.05, ground - 1, ground + 3.4)], [(0.35, 1.2, 6.2, 3.9)]
    h.fallen_here = [(-5.0, 0.68, 1.5, 0.95), (1.9, 1.05, 1.6, 1.2), (4.75, 0.56, 1.35, 0.85), (-3.0, 0.60, 1.5, 0.8)]
    skin(k, h, city, "high", top, r)
    rail = min(street(0) + 3.28, top - 0.3)
    timbers(k, h, city, [(-6.1, 0.08), (-1.35, -0.12), (1.9, 0.10), (5.9, -0.05)], [(-6.3, 6.3, rail, rail + 0.10)], [(-1.2, rail - 1.6, 1.7, rail - 0.2), (5.7, rail - 1.9, 3.3, rail - 0.1)], top, r)
    if top - rail > 1.8:
        timbers(k, h, city, [], [(-6.3, 6.3, top - 0.28, top - 0.2)], [(-6.0, rail + 0.25, -3.6, top - 0.4), (1.6, rail + 0.25, -0.9, top - 0.4)], top, r)
    plank_door(k, h, city, -2.9, 0.98, 1.95, r, True)
