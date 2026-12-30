"""The poles of Ede Nett, who has worked on scaffolds for forty years. They stand on end against a rail, the long ones at one
end and the short ones at the other, so that the rain runs off them. Beside them are the hurdles that one walks on up there,
and hanks of rope under a little roof.
"""
from math import cos, pi, sin

import numpy as np

from kit import UP, unit, vec
from square import OLD
from ruin import hurdle, roof_row
from wares import WITHY, colour, planks

ASH = OLD * vec(0.62, 0.57, 0.48)
# Where along the rail a bundle leans, how many poles it has, how long they are, and from which side.
BUNDLES = ((10.10, 6, 7.3, -1), (11.80, 5, 6.6, -1), (14.05, 5, 5.7, -1), (15.45, 4, 5.0, 1), (16.75, 5, 4.2, -1))


# Her mark on all that she lends out: two rings of ruddle, a broad one and over it a narrow one, from and to along the pole.
RUDDLE = vec(0.150, 0.036, 0.022)
RINGS = ((1.30, 1.46), (1.53, 1.58))


def mark(k, a, b, radius, thin, r, n=6):
    """The mark on a round pole from `a` to `b`, as `Kit.pole` makes it. The paint is worn, and not of one pot."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    long, way = float(np.linalg.norm(b - a)), unit(b - a)
    wide = lambda s: radius * (1 - (1 - thin) * s / long) + 0.003
    for low, high in RINGS:
        k.pole(a + way * low, a + way * high, wide(low), colour(RUDDLE * r.uniform(0.75, 1.15)), m=k.dark, n=n, thin=wide(high) / wide(low), ends=False, spread=0.0)


def mat(k, f, r, wide=1.75, high=0.92):
    """A hurdle that lies or leans by itself, in the plane z = 0 of its frame."""
    for x in np.linspace(-wide / 2, wide / 2, 6):
        k.pole(f.at(x, -0.04, 0), f.at(x, high + 0.05, 0), 0.016, WITHY * 0.72, n=4, ends=False)
    for j in range(8):
        y0, y1 = high * j / 8 + 0.01, high * (j + 1) / 8
        k.tint(k.oak, WITHY * r.uniform(0.60, 0.92), 0.05)
        for i in range(5):
            x0, x1 = -wide / 2 + wide * i / 5, -wide / 2 + wide * (i + 1) / 5
            d = 0.02 if (i + j) % 2 else -0.02
            for face in (1, -1):
                k.oak.quad(f.at(x0, y0, d + 0.004 * face), f.at(x1, y0, d + 0.004 * face), f.at(x1, y1, d + 0.004 * face), f.at(x0, y1, d + 0.004 * face), normal=f.z * face, long=0)


def build(k, w, plot, r):
    # The rail on its three posts.
    x0, x1, z, rail = 9.4, 17.2, 5.7, 2.75
    posts = (x0, (x0 + x1) / 2, x1)
    for x in posts:
        k.beam(plot.at(x, -0.3, z), plot.at(x, rail, z), 0.20, 0.20, ASH * 0.75, up=plot.f.z, chip=0.02)
        for way in (-1, 1):
            k.beam(plot.at(x, -0.05, z + way * 0.95), plot.at(x, rail - 0.45, z + way * 0.08), 0.11, 0.12, ASH * 0.72, up=plot.f.x, chip=0.01, ends=False)
    k.beam(plot.at(x0 - 0.45, rail + 0.09, z), plot.at(x1 + 0.45, rail + 0.09, z), 0.19, 0.19, ASH * 0.8, chip=0.02, cut=2.5)
    # In bundles by their length, the longest by the crossing, and each is tied to the rail. They lean away from the way,
    # all but one bundle, which has been put back from the other side.
    for x, count, long, side in BUNDLES:
        for i in range(count):
            u = (i - (count - 1) / 2) * 0.118
            foot = plot.at(x + u * 1.25 - 0.22 + r.uniform(-0.04, 0.04), 0.0, z + side * r.uniform(1.06, 1.26))
            rest = plot.at(x + u, rail + 0.20, z + side * 0.13)
            way = (rest - foot) / np.linalg.norm(rest - foot)
            tip, thick = foot + way * (long + r.uniform(-0.45, 0.45)), r.uniform(0.050, 0.064)
            k.pole(foot, tip, thick, ASH * r.uniform(0.78, 1.15), n=6, thin=0.62)
            mark(w, foot, tip, thick, 0.62, r)
        half = count * 0.118 / 2 + 0.03
        tie = [(-half, 0.24, 0.24), (half, 0.24, 0.24), (half, 0.02, -0.12), (-half, 0.02, -0.12), (-half, 0.24, 0.24)]
        w.rope([plot.at(x + u, rail + y, z + side * d) for u, y, d in tie], 0.014, base=vec(0.62, 0.47, 0.30) * 0.9, n=3)
    k.solid(plot.spot((x0 + x1) / 2, z), (-(x1 - x0) / 2 - 0.3, (x1 - x0) / 2 + 0.3), (-1.35, 1.35), (-0.3, rail + 0.2))
    # Short ones, that go into the wall, in a stack with their ends out.
    for row in range(4):
        for i in range(8 - row):
            c = 3.15 + (i + row * 0.5) * 0.125
            k.pole(plot.at(17.0 + r.uniform(-0.08, 0.08), 0.05 + row * 0.108, c), plot.at(18.75 + r.uniform(-0.1, 0.1), 0.05 + row * 0.108, c), 0.058, ASH * r.uniform(0.75, 1.15), n=6, thin=0.95)
    k.solid(plot.spot(17.9, 3.6), (-0.95, 0.95), (-0.55, 0.55), (-0.3, 0.48))
    # The hurdles, against the end of the rail.
    for i in range(4):
        mat(k, plot.spot(18.0 + 0.10 * i, 5.55 + 0.03 * i, 90).on(0, 0, 0.0, pitch=-13 - 2 * i), r)
    k.solid(plot.spot(18.15, 5.55), (-0.45, 0.35), (-0.95, 0.95), (-0.3, 0.95))
    # Ropes in hanks on pegs under a roof of boards, on two posts.
    f = plot.spot(8.0, 7.6, 90)
    for x in (-0.85, 0.85):
        k.beam(f.at(x, -0.25, 0), f.at(x, 2.16, 0), 0.13, 0.13, ASH * 0.72, up=f.z, chip=0.012)
    k.beam(f.at(-1.0, 1.62, 0), f.at(1.0, 1.62, 0), 0.10, 0.12, ASH * 0.75, chip=0.01)
    k.solid(f, (-1.0, 1.0), (-0.09, 0.22), (-0.3, 2.2))
    planks(k, f, (-1.25, 1.25), (-0.55, 2.42), (0.62, 2.06), r, OLD * vec(0.36, 0.34, 0.28))
    for i, x in enumerate((-0.62, -0.22, 0.18, 0.60)):
        peg = f.at(x, 1.60, 0.12)
        k.pole(f.at(x, 1.61, 0.0), f.at(x, 1.65, 0.17), 0.014, ASH, n=4)
        deep = r.uniform(0.62, 0.86)
        for j in range(4):
            wide = 0.05 + 0.025 * j
            ring = [peg + f.way(wide * 1.6 * sin(a), -deep * (0.5 - 0.5 * cos(a)) * (1 + 0.02 * j), 0.012 * j - 0.02) for a in np.linspace(0, 2 * pi, 11)]
            w.rope(ring, 0.014, base=vec(0.62, 0.47, 0.30) * r.uniform(0.75, 1.1), n=3)
    k.told.append(roof_row(plot, 1, 2.25, (7.4, 8.6), (6.35, 8.85)))
    # A fence towards the way, with a gap to carry them out by.
    hurdle(k, plot, (7.4, 2.5), (12.4, 2.5), r, 0.92)
    hurdle(k, plot, (16.0, 2.5), (19.6, 2.5), r, 0.92)
    hurdle(k, plot, (7.4, 2.5), (7.4, 6.4), r, 0.92)
    hurdle(k, plot, (19.6, 2.5), (19.6, 8.6), r, 0.92)
