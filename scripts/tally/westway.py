"""The way from the Cut to the Wickmarket, what those who live along it have at their houses.

First comes the store of the glaziers' guild, with an open loft: panes on edge in straw, and lead in long loops. Across
from it lodges Ansel of Ostrelle, whom all call Magister though he is none. He has a slate for his pupils, as high as
they are, and a strap for five books with one in it; the rest are in pawn. One pane of his room under the roof is of
oiled cloth. Tobin Vell lights the lamps and would rather cast bells. Gile Skell sells pies, and
where his mother's copper pot should be there is an empty hook. Petronel Clove has the tray that she sells from, and by
the market she asks everybody for a key that she has lost. All of it lies flat on the walls, for the way is narrow and everybody goes close by them.
"""
from math import cos, pi, sin

import numpy as np

import glaziers
import yard
from frame import OLD
from kit import vec

HEMP = vec(0.62, 0.47, 0.30)
STRAW = vec(0.330, 0.255, 0.125)
CAME = vec(0.105, 0.112, 0.122)
CHALK = vec(0.42, 0.41, 0.38)
IRON = (0.030, 0.029, 0.028)
COPPER = (0.150, 0.070, 0.040)
BRONZE = vec(0.165, 0.112, 0.045)
# Boards with lime on them, that the grain shows through.
LIMED = vec(2.30, 2.46, 2.62)


def dull(albedo):
    """A colour for the plain material."""
    return glaziers.colour(albedo)


# The loft of the glaziers' guild (`lane.gallery`).


def panes(k, h, p, y, out, posts, r):
    """What the guild keeps up there: panes on edge in crates of straw that stand where one sees them over the rail, and
    between them lead for the leads of windows, in long loops from a pole."""
    s, (foot, head) = h.side, y
    names = ("green", "blue", "amber", "pale", "teal", "red")
    turn = h.parts.index(p)
    for a, b in zip(posts, posts[1:]):
        if a < p.mid < b and len(posts) > 3:
            # Before the door there is only the way out to it.
            continue
        if turn % 2:
            cames(k, s, (a + 0.24, b - 0.24), head - 0.40, out - 0.30, min(1.25, head - foot - 0.70), r)
        else:
            # A plank on the floor of the loft, high enough for the panes to show, and the crate on it.
            u, wide, z = (a + b) / 2, min(1.30, b - a - 0.42), out - 0.42
            for way in (-1, 1):
                k.plain(k.oak, s.frame(u + way * (wide / 2 - 0.12), foot, z), (-0.06, 0.06), (0.0, 0.62), (-0.24, 0.24), OLD * 0.42, skip="d")
            straw_crate(k, s.frame(u, foot + 0.62, z), (wide, 0.36, 0.52), [names[(turn + i) % 6] for i in range(5)], r, tall=min(0.80, head - foot - 1.35))
        turn += 1


def straw_crate(k, f, size, hues, r, tall=0.74):
    """A low crate of slats with whole panes on edge in it, straw between them and over the sides."""
    w, high, d = size
    tone = OLD * r.uniform(0.44, 0.54)
    k.plain(k.oak, f, (-w / 2, w / 2), (0.0, 0.03), (-d / 2, d / 2), tone * 0.8, skip="")
    for sx in (-1, 1):
        for sz in (-1, 1):
            k.plain(k.oak, f, sorted((sx * w / 2, sx * (w / 2 - 0.055))), (0.03, high), sorted((sz * d / 2, sz * (d / 2 - 0.055))), tone, skip="d")
    for y in (0.05, high - 0.13):
        for sz in (-1, 1):
            k.plain(k.oak, f, (-w / 2 - 0.02, w / 2 + 0.02), (y, y + 0.11), sorted((sz * d / 2, sz * (d / 2 + 0.02))), tone, skip="", grain=0, spread=0.2)
        for sx in (-1, 1):
            k.plain(k.oak, f, sorted((sx * w / 2, sx * (w / 2 + 0.02))), (y, y + 0.11), (-d / 2, d / 2), tone, skip="", spread=0.2)
    glaziers.mound(k, f.on(0, high * 0.55, 0), (w * 0.47, d * 0.47), high * 0.55, STRAW, r, 9)
    # The panes stand across the crate, a little askew, so that one sees both how broad they are and their edges.
    n = len(hues)
    for i, hue in enumerate(hues):
        g = f.on(-w * 0.34 + w * 0.68 * i / max(1, n - 1), 0.10, 0, turn=r.uniform(24, 44), roll=r.uniform(-4, 4))
        half, up = d * r.uniform(0.40, 0.48), tall * r.uniform(0.86, 1.0)
        glass = glaziers.GLASS[hue]
        for way in (-1, 1):
            k.dark.brush = dull(glass * r.uniform(1.0, 1.35))
            k.dark.face([g.at(x, y, 0.006 * way) for x, y in ((-half, 0), (half, 0), (half, up), (-half, up))], g.z * way, [(0, 0)] * 4)
        # Its upper edge is lighter: there one looks along the pane.
        k.dark.brush = dull(glass * 0.6 + vec(0.10, 0.17, 0.15))
        k.dark.face([g.at(x, up, z) for x, z in ((-half, -0.006), (half, -0.006), (half, 0.006), (-half, 0.006))], g.y, [(0, 0)] * 4)
    # What hangs out between the slats.
    for _ in range(int(w * 11)):
        x, sz, long = r.uniform(-w / 2, w / 2), r.choice((-1, 1), p=(0.25, 0.75)), r.uniform(0.09, 0.20)
        q = f.at(x, high * r.uniform(0.55, 1.0), sz * (d / 2 + 0.004))
        k.pole(q, q + f.way(r.uniform(-0.09, 0.09), -long, sz * 0.045), 0.007, STRAW * r.uniform(0.8, 1.5), k.sack, 3, 0.5, ends=False, spread=0.05)


def cames(k, s, along, y, d, long, r):
    """Strips of lead for the leads of windows, bent double over a pole."""
    a, b = along
    k.pole(s.at(a - 0.10, y, d), s.at(b + 0.10, y, d), 0.030, OLD * 0.5, k.oak, 6, 1.0)
    for e in (a - 0.02, b + 0.02):
        k.pole(s.at(e, y, d), s.at(e, y + 0.34, d), 0.010, HEMP * 0.6, k.sack, 4, 1.0, ends=False)
    u = a + 0.05
    while u < b - 0.03:
        deep, tone = long * r.uniform(0.72, 1.0), dull(CAME * r.uniform(0.8, 1.25))
        for way in (-1, 1):
            q = s.at(u + r.uniform(-0.012, 0.012), y - deep * r.uniform(0.93, 1.0), d + way * 0.052)
            k.pole(s.at(u, y + 0.030, d), s.at(u, y - 0.02, d + way * 0.040), 0.011, tone, k.dark, 4, 1.0, ends=False, spread=0.05)
            k.pole(s.at(u, y - 0.02, d + way * 0.040), q, 0.011, tone, k.dark, 4, 1.0, ends=False, spread=0.05)
        u += r.uniform(0.045, 0.075) if r.random() < 0.9 else 0.16


# What stands on the ground or lies on the wall (`glaziers.stand`). `f` is at the wall, and its z goes out.

LETTERS = {
    "A": [[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)], [(0.2, 0.38), (0.8, 0.38)]],
    "B": [[(0.0, 0.0), (0.0, 1.0), (0.62, 0.95), (0.72, 0.74), (0.55, 0.54), (0.0, 0.52)], [(0.55, 0.54), (0.88, 0.40), (0.86, 0.13), (0.55, 0.0), (0.0, 0.0)]],
    "C": [[(0.95, 0.83), (0.62, 1.0), (0.22, 0.88), (0.05, 0.50), (0.22, 0.12), (0.62, 0.0), (0.95, 0.17)]],
    "D": [[(0.0, 0.0), (0.0, 1.0), (0.55, 0.93), (0.92, 0.50), (0.55, 0.07), (0.0, 0.0)]],
    "E": [[(0.85, 1.0), (0.0, 1.0), (0.0, 0.0), (0.88, 0.0)], [(0.0, 0.52), (0.66, 0.52)]],
}


def chalk(k, f, points, z, r, wide=0.017):
    """A line of chalk, broad where the hand pressed and grey where it did not."""
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        long = max(np.hypot(x1 - x0, y1 - y0), 1e-4)
        half = wide / 2 * r.uniform(0.7, 1.15)
        a, b = -(y1 - y0) / long * half, (x1 - x0) / long * half
        k.dark.brush = dull(CHALK * r.uniform(0.55, 1.05))
        k.dark.face([f.at(*q, z) for q in ((x0 - a, y0 - b), (x1 - a, y1 - b), (x1 + a, y1 + b), (x0 + a, y0 + b))], f.z, [(0, 0)] * 4)


def read(points):
    """What has a right way round, as one who stands before the wall sees it: the X of a wall goes to the left of them."""
    return [(-x, y) for x, y in points]


def letters(k, f, r):
    """The slate of the teacher, as high as a child. His own row is above. Below a pupil has begun on the same one,
    and has turned a letter the wrong way round."""
    k.plain(k.oak, f, (-0.72, 0.72), (0.52, 1.36), (0.0, 0.045), OLD * 0.52, skip="b")
    k.plain(k.oak, f, (-0.74, 0.74), (0.47, 0.52), (0.0, 0.12), OLD * 0.46, skip="b", grain=0)
    k.dark.shift, k.dark.brush = np.zeros(2), dull((0.024, 0.026, 0.028))
    k.dark.face([f.at(x, y, 0.048) for x, y in ((-0.66, 0.57), (0.66, 0.57), (0.66, 1.31), (-0.66, 1.31))], f.z, [(0, 0)] * 4)
    for i, name in enumerate("ABCDE"):
        for line in LETTERS[name]:
            chalk(k, f, read((-0.60 + 0.25 * i + 0.17 * x, 1.01 + 0.23 * y) for x, y in line), 0.050, r)
    for x0, x1 in ((-0.62, 0.62),):
        chalk(k, f, [(x0, 0.955), (0.0, 0.952), (x1, 0.956)], 0.050, r, 0.007)
    for i, name in enumerate("ABC"):
        big, tilt = r.uniform(0.85, 1.2), r.uniform(-0.05, 0.05)
        for line in LETTERS[name]:
            turned = [((1 - x) if name == "C" else x, y) for x, y in line]
            chalk(k, f, read((-0.57 + 0.29 * i + 0.17 * big * x + tilt * y + r.uniform(-0.008, 0.008), 0.66 + 0.19 * big * y + r.uniform(-0.010, 0.010)) for x, y in turned), 0.050, r, 0.020)
    # A piece of chalk that is almost used up.
    k.plain(k.dark, f.on(0.42, 0.52, 0.085, turn=30), (-0.024, 0.024), (0.0, 0.014), (-0.007, 0.007), dull(CHALK * 1.1), skip="d")


def strap(k, f, r):
    """A strap with a buckle, long enough for five books. One is left in it."""
    leather = dull((0.052, 0.032, 0.019))
    k.pole(f.at(0, 1.62, 0.0), f.at(0, 1.635, 0.085), 0.014, OLD * 0.5, k.oak, 5, 1.0)
    for x, z in ((-0.075, 0.050), (0.075, 0.050)):
        path = [f.at(0, 1.645, 0.055), f.at(x * 0.8, 1.52, z), f.at(x, 1.30, z), f.at(x, 0.98, z)]
        for a, b in zip(path, path[1:]):
            k.pole(a, b, 0.011, leather, k.dark, 4, 1.0, ends=False, spread=0.05)
    g = f.on(0, 0.985, 0.055)
    k.plain(k.dark, g, (-0.115, 0.115), (0.0, 0.052), (-0.050, 0.075), dull((0.070, 0.026, 0.020)), skip="")
    k.plain(k.dark, g, (-0.107, 0.118), (0.007, 0.045), (-0.042, 0.078), dull((0.235, 0.205, 0.150)), skip="")
    k.plain(k.dark, g, (-0.085, -0.066), (-0.012, 0.064), (-0.054, 0.082), leather, skip="b")
    k.plain(k.dark, g, (0.066, 0.085), (-0.012, 0.064), (-0.054, 0.082), leather, skip="b")


def tray(k, f, r):
    """The tray that a street seller carries before her, on its strap from a peg, and the trestle that it stands on when
    she has a place, folded."""
    tone = OLD * 0.62
    g = f.on(-0.34, 0.86, 0.020)
    k.plain(k.oak, g, (-0.36, 0.36), (0.0, 0.46), (0.0, 0.022), tone, skip="b", grain=0)
    for x, y in (((-0.36, 0.36), (0.0, 0.03)), ((-0.36, 0.36), (0.43, 0.46)), ((-0.36, -0.33), (0.03, 0.43)), ((0.33, 0.36), (0.03, 0.43))):
        k.plain(k.oak, g, x, y, (0.022, 0.082), tone * 0.9, skip="b")
    k.pole(f.at(-0.34, 1.80, 0.0), f.at(-0.34, 1.815, 0.085), 0.014, OLD * 0.5, k.oak, 5, 1.0)
    for way in (-1, 1):
        k.pole(f.at(-0.34, 1.82, 0.055), f.at(-0.34 + way * 0.33, 1.31, 0.055), 0.012, dull((0.052, 0.034, 0.021)), k.dark, 4, 1.0, ends=False)
    for x, lean in ((0.26, 0.10), (0.36, -0.07)):
        k.beam(f.at(x, 0.0, 0.10), f.at(x + lean, 0.92, 0.045), 0.05, 0.045, OLD * 0.5, chip=0)
        k.beam(f.at(x + 0.42, 0.0, 0.10), f.at(x + 0.42 + lean, 0.92, 0.045), 0.05, 0.045, OLD * 0.5, chip=0)
    k.beam(f.at(0.24, 0.90, 0.052), f.at(0.86, 0.90, 0.052), 0.05, 0.05, OLD * 0.55, chip=0)
    k.beam(f.at(0.28, 0.36, 0.105), f.at(0.80, 0.36, 0.105), 0.035, 0.04, OLD * 0.5, chip=0)


def flat(k, f, points, z, colour, tones=None):
    """A piece of paint on the wall. Its shade is measured before it, for the wall would make it black."""
    at = read(points)
    k.dark.brush = dull(colour)
    k.dark.face([f.at(x, y, z) for x, y in at], f.z, [(0, 0)] * len(at), tones=tones, probes=[f.at(x, y, z + 0.10) for x, y in at])


def key_shape(k, f, x, y, long, z, colour, n, teeth, r, thick=0.032):
    """A key that lies along the wall with its bow at `x`, as flat faces: the ring with `n` corners, the shank and the bit under its
    end. `teeth` is where the bit begins and ends along the last fifth, and how deep it goes."""
    big, worn = long * 0.155, lambda count: r.uniform(0.72, 1.12, count)
    ring = [(cos(2 * pi * i / n) * e, sin(2 * pi * i / n) * e) for i, e in enumerate(r.uniform(0.94, 1.06, n))]
    for (c0, s0), (c1, s1) in zip(ring, ring[1:] + ring[:1]):
        flat(k, f, [(x + big * (e * c + 1), y + big * e * s) for e, c, s in ((1.0, c0, s0), (1.0, c1, s1), (0.55, c1, s1), (0.55, c0, s0))], z, colour, worn(4))
    half = long * thick
    flat(k, f, [(x + a, y + b) for a, b in ((big * 1.9, -half * 1.15), (long, -half * 0.9), (long * 0.99, half * 0.85), (big * 1.9, half))], z, colour, worn(4))
    for a, b, deep in teeth:
        flat(k, f, [(x + long * e, y + d) for e, d in ((0.78 + 0.2 * a, -half * 0.9), (0.78 + 0.2 * b, -half * 0.9), (0.785 + 0.2 * b, -long * deep), (0.775 + 0.2 * a, -long * deep * 0.94))], z, colour, worn(4))


def lost_key(k, f, r):
    """What Petronel Clove asks of all who come by: the key to a chest that she shares with others. She has had it painted on
    limed boards as she remembers it, as long as an arm, and from the ledge under it hang the keys that people have brought.
    None is like it."""
    for (x0, x1), (y0, y1) in (((-0.84, 0.80), (1.255, 1.465)), ((-0.79, 0.85), (1.475, 1.690)), ((-0.86, 0.78), (1.700, 1.900))):
        k.plain(k.oak, f, (x0, x1), (y0, y1), (0.0, 0.026), LIMED * r.uniform(0.86, 1.06), skip="b", grain=0, spread=0.05)
    key_shape(k, f, -0.55, 1.63, 1.10, 0.030, vec(0.150, 0.040, 0.026), 11, ((0.0, 0.40, 0.20), (0.40, 0.66, 0.11), (0.66, 1.0, 0.19)), r)
    k.plain(k.oak, f, (-0.70, 0.70), (1.15, 1.20), (0.0, 0.085), OLD * 0.60, skip="b")
    kinds = (((0.0, 1.0, 0.19),), ((0.0, 0.35, 0.24), (0.65, 1.0, 0.24)), ((0.3, 1.0, 0.16),), ((0.0, 1.0, 0.28),), ((0.5, 1.0, 0.22),))
    for i, teeth in enumerate(kinds):
        # Each hangs by its bow from a nail in the edge of the ledge.
        tone = vec(*IRON) * r.uniform(1.0, 2.0) if i != 3 else vec(*COPPER) * 0.9
        g, long = f.on(-0.54 + 0.27 * i + r.uniform(-0.04, 0.04), 1.185, 0.088, roll=90 + r.uniform(-6, 6)), r.uniform(0.24, 0.36)
        key_shape(k, g, 0.0, 0.0, long, 0.0, tone, 7, teeth, r, thick=0.042)


def lamp_ladder(k, f, r):
    """The ladder of the lamplighter upright in two irons, with the can for his tapers and the pole with the wick."""
    k.ladder(f.at(-0.10, 0.02, 0.115), f.at(-0.10, 3.02, 0.075), 0.36, OLD * 0.72)
    iron = dull(IRON)
    for y in (0.78, 2.30):
        for x in (-0.33, 0.13):
            k.plain(k.dark, f, (x - 0.012, x + 0.012), (y - 0.02, y + 0.02), (0.0, 0.13), iron, skip="b")
    k.pole(f.at(0.42, 0.02, 0.10), f.at(0.40, 2.42, 0.070), 0.014, OLD * 0.62, k.oak, 5, 1.0)
    k.pole(f.at(0.40, 2.40, 0.070), f.at(0.40, 2.52, 0.070), 0.018, dull(COPPER), k.dark, 5, 0.6)
    g = f.on(0.66, 1.18, 0.080)
    k.dark.brush = dull((0.060, 0.058, 0.055))
    k.lathe(k.dark, g, [(0.0, 0.0), (0.066, 0.0), (0.066, 0.24), (0.058, 0.25), (0.056, 0.12), (0.0, 0.12)], n=9)
    for i in range(5):
        t = 2 * pi * i / 5
        k.pole(g.at(0.030 * cos(t), 0.12, 0.030 * sin(t)), g.at(0.036 * cos(t), r.uniform(0.29, 0.35), 0.036 * sin(t)), 0.0085, dull((0.300, 0.270, 0.190)), k.dark, 4, 0.8)
    path = [g.at(-0.066, 0.22, 0), g.at(-0.02, 0.62, -0.030), g.at(0.02, 0.62, -0.030), g.at(0.066, 0.22, 0)]
    for a, b in zip(path, path[1:]):
        k.pole(a, b, 0.009, dull((0.052, 0.034, 0.021)), k.dark, 4, 1.0, ends=False)


def lamp_row(k, f, r):
    """The small lanterns of the round on their hooks, and one that has no taper, for he leaves one dark every night. At
    the end hangs a bell of bronze that he has cast himself, no longer than a hand."""
    iron, half, high = dull((0.016, 0.015, 0.014)), 0.060, 0.20
    k.plain(k.oak, f, (-0.98, 0.98), (2.16, 2.23), (0.0, 0.030), OLD * 0.45, skip="b", grain=0)
    for i, x in enumerate((-0.80, -0.42, -0.04, 0.34)):
        k.pole(f.at(x, 2.185, 0.025), f.at(x, 2.205, 0.090), 0.009, iron, k.dark, 4, 1.0)
        g = f.on(x, 2.17 - high - half - 0.06, 0.084, roll=r.uniform(-2, 2))
        k.plain(k.dark, g, (-half, half), (0.0, 0.018), (-half, half), iron, skip="b")
        for sx in (-1, 1):
            k.plain(k.dark, g, sorted((sx * half, sx * (half - 0.012))), (0.018, high), (half - 0.012, half), iron, skip="dub")
        inner = half - 0.009
        k.plain(k.dark, g, (-inner, inner), (0.018, high), (-inner, inner), dull((0.020, 0.019, 0.018) if i == 2 else (0.110, 0.082, 0.038)), skip="dub", spread=0.05)
        k.dark.brush = iron
        k.lathe(k.dark, g, [(half * 1.32, high), (half * 0.40, high + half * 0.8), (0.0, high + half * 0.9)], n=4)
        k.pole(g.at(0, high + half * 0.7, 0), g.at(0, high + half + 0.06, 0), 0.006, iron, k.dark, 4, 1.0, ends=False)
    k.pole(f.at(0.80, 2.185, 0.025), f.at(0.80, 2.205, 0.090), 0.009, iron, k.dark, 4, 1.0)
    g = f.on(0.80, 2.17, 0.084)
    k.dark.shift, k.dark.brush = np.zeros(2), dull(BRONZE)
    k.lathe(k.dark, g, [(0.0, 0.0), (0.032, -0.008), (0.040, -0.065), (0.050, -0.125), (0.072, -0.168), (0.060, -0.164), (0.0, -0.08)], n=12)
    k.pole(g.at(0, -0.08, 0), g.at(0.004, -0.188, 0), 0.007, iron, k.dark, 4, 1.0)


def pie_board(k, f, r):
    """The board that the pies are sold from, at the edge of the market. At night it hangs by its strap at home."""
    g = f.on(0, 0.92, 0.018, roll=-3.0)
    k.plain(k.oak, g, (-0.52, 0.52), (0.0, 0.40), (0.0, 0.030), OLD * vec(0.80, 0.70, 0.60), skip="b", grain=0)
    # What the fat has done to it.
    for _ in range(9):
        x, y, wide = r.uniform(-0.40, 0.40), r.uniform(0.08, 0.32), r.uniform(0.045, 0.062)
        k.dark.brush = dull(vec(0.075, 0.048, 0.026) * r.uniform(0.8, 1.2))
        k.dark.face([g.at(x + wide * cos(2 * pi * i / 8), y + wide * sin(2 * pi * i / 8), 0.0315) for i in range(8)], g.z, [(0, 0)] * 8)
    k.pole(f.at(0, 1.78, 0.0), f.at(0, 1.795, 0.085), 0.014, OLD * 0.5, k.oak, 5, 1.0)
    for way in (-1, 1):
        k.pole(f.at(0, 1.80, 0.050), g.at(way * 0.50, 0.37, 0.036), 0.011, dull((0.052, 0.034, 0.021)), k.dark, 4, 1.0, ends=False)


# These lie as flat on the wall as its timbers.
FLAT = {"letters", "strap", "tray", "lost key", "lamp ladder", "lamp row", "pie board"}
THINGS = {"letters": letters, "strap": strap, "tray": tray, "lost key": lost_key, "lamp ladder": lamp_ladder, "lamp row": lamp_row, "pie board": pie_board}


# What hangs under the joists (`trades.hang`).


def pawned(k, f, room, r):
    """What a cook has: ladles and a pan, and a hook with nothing on it. His mother's copper pot is at the pawnshop."""
    import trades

    trades.pans(k, f, room, r, pot=False)
    iron, at = dull((0.050, 0.049, 0.047)), f.on(0.36, 0, 0)
    path = [(0.0, 0.03), (0.0, -0.17), (0.018, -0.215), (0.050, -0.215), (0.062, -0.175)]
    for (x0, y0), (x1, y1) in zip(path, path[1:]):
        k.pole(at.at(x0, y0, 0), at.at(x1, y1, 0), 0.0095, iron, k.dark, 4, 1.0, ends=False, spread=0.05)


def oiled(k, h, r):
    """One pane in the highest storey of this house is not of glass but of cloth with oil in it, nailed to the frame."""
    # The one farthest to one side: his is the last room.
    top = max(foot for _, foot, *_ in h.panes)
    u, foot, wide, high, out, _ = min((q for q in h.panes if q[1] > top - 1.0), key=lambda q: q[0])
    s, d = h.side, out + 0.022
    dye = vec(0.300, 0.235, 0.120) / yard.CANVAS
    n, m = 3, 3
    for i in range(n):
        for j in range(m):
            k.cloth.brush, k.cloth.shift = dye * r.uniform(0.90, 1.08), np.zeros(2)
            x0, x1 = (u - wide / 2 + wide * (i + e) / n for e in (0, 1))
            y0, y1 = (foot + high * (j + e) / m for e in (0, 1))
            k.cloth.face([s.at(x, y, d) for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))], s.out, [(x, -y) for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))])
    # The laths that hold it.
    for x in (u - wide / 2 + 0.03, u + wide / 2 - 0.03):
        k.plain(k.oak, s.frame(x, foot, d), (-0.022, 0.022), (0.0, high), (0.0, 0.016), OLD * 0.8, skip="b")
    for y in (foot + 0.02, foot + high - 0.05):
        k.plain(k.oak, s.frame(u, y, d), (-wide / 2, wide / 2), (0.0, 0.04), (0.0, 0.016), OLD * 0.8, skip="b", grain=0)
