"""The poles of Ede Nett, who has worked on scaffolds for forty years. They stand on end against a rail, the long ones at one
end and the short ones at the other, so that the rain runs off them. Beside them are the hurdles that one walks on up there,
and hanks of rope under a little roof.
"""
from math import cos, pi, sin

import numpy as np

from kit import UP, vec
from square import OLD
from ruin import hurdle
from wares import WITHY, planks

ASH = OLD * vec(0.62, 0.57, 0.48)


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


def build(k, plot, r):
    # The rail on its three posts.
    x0, x1, z, rail = 9.4, 17.2, 5.7, 2.75
    posts = (x0, (x0 + x1) / 2, x1)
    for x in posts:
        k.beam(plot.at(x, -0.3, z), plot.at(x, rail, z), 0.20, 0.20, ASH * 0.75, up=plot.f.z, chip=0.02)
        for way in (-1, 1):
            k.beam(plot.at(x, -0.05, z + way * 0.95), plot.at(x, rail - 0.45, z + way * 0.08), 0.11, 0.12, ASH * 0.72, up=plot.f.x, chip=0.01, ends=False)
    k.beam(plot.at(x0 - 0.45, rail + 0.09, z), plot.at(x1 + 0.45, rail + 0.09, z), 0.19, 0.19, ASH * 0.8, chip=0.02, cut=2.5)
    # Longest by the crossing. They lean on the rail from both sides.
    n = 25
    for i in range(n):
        t = i / (n - 1)
        side = 1 if i % 2 else -1
        x = x0 - 0.15 + (x1 - x0 + 0.3) * t + r.uniform(-0.06, 0.06)
        long = 7.4 - 3.4 * t + r.uniform(-0.35, 0.35)
        foot = plot.at(x + r.uniform(-0.12, 0.12), 0.0, z + side * r.uniform(0.95, 1.35))
        rest = plot.at(x, rail + 0.20, z + side * 0.13)
        way = (rest - foot) / np.linalg.norm(rest - foot)
        k.pole(foot, foot + way * long, r.uniform(0.050, 0.066), ASH * r.uniform(0.78, 1.15), n=6, thin=0.62)
    k.solid(plot.spot((x0 + x1) / 2, z), (-(x1 - x0) / 2 - 0.3, (x1 - x0) / 2 + 0.3), (-1.35, 1.35), (-0.3, rail + 0.2))
    # Short ones, that go into the wall, in a stack with their ends out.
    for row in range(4):
        for i in range(8 - row):
            c = 3.15 + (i + row * 0.5) * 0.125
            k.pole(plot.at(17.0 + r.uniform(-0.08, 0.08), 0.07 + row * 0.108, c), plot.at(18.75 + r.uniform(-0.1, 0.1), 0.07 + row * 0.108, c), 0.058, ASH * r.uniform(0.75, 1.15), n=6, thin=0.95)
    k.solid(plot.spot(17.9, 3.6), (-0.95, 0.95), (-0.55, 0.55), (-0.3, 0.48))
    # The hurdles, against the end of the rail.
    for i in range(4):
        mat(k, plot.spot(18.0 + 0.10 * i, 5.55 + 0.03 * i, 90).on(0, 0, 0.0, pitch=-13 - 2 * i), r)
    k.solid(plot.spot(18.15, 5.55), (-0.45, 0.35), (-0.95, 0.95), (-0.3, 0.95))
    # Ropes in hanks on pegs under a roof of boards, on two posts.
    f = plot.spot(8.0, 7.6, 90)
    for x in (-0.85, 0.85):
        k.beam(f.at(x, -0.25, 0), f.at(x, 2.16, 0), 0.13, 0.13, ASH * 0.72, up=f.z, chip=0.012)
        k.solid(f.on(x, 0, 0), (-0.08, 0.08), (-0.08, 0.08), (-0.3, 2.2))
    k.beam(f.at(-1.0, 1.62, 0), f.at(1.0, 1.62, 0), 0.10, 0.12, ASH * 0.75, chip=0.01)
    planks(k, f, (-1.25, 1.25), (-0.55, 2.42), (0.62, 2.06), r, OLD * vec(0.36, 0.34, 0.28))
    for i, x in enumerate((-0.62, -0.22, 0.18, 0.60)):
        peg = f.at(x, 1.60, 0.12)
        k.pole(f.at(x, 1.61, 0.0), f.at(x, 1.65, 0.17), 0.014, ASH, n=4)
        deep = r.uniform(0.62, 0.86)
        for j in range(5):
            w = 0.05 + 0.020 * j
            ring = [peg + f.way(w * 1.6 * sin(a), -deep * (0.5 - 0.5 * cos(a)) * (1 + 0.02 * j), 0.012 * j - 0.02) for a in np.linspace(0, 2 * pi, 11)]
            k.rope(ring, 0.013, base=vec(0.62, 0.47, 0.30) * r.uniform(0.75, 1.1), n=3)
    # A fence towards the way, with a gap to carry them out by.
    hurdle(k, plot, (7.4, 2.5), (12.4, 2.5), r, 0.92)
    hurdle(k, plot, (16.0, 2.5), (19.6, 2.5), r, 0.92)
    hurdle(k, plot, (7.4, 2.5), (7.4, 6.4), r, 0.92)
    hurdle(k, plot, (19.6, 2.5), (19.6, 8.6), r, 0.92)
