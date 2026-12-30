"""The house without walls. It came down in the Hammering, and whoever should have it cannot be found, so nobody may build
there. What stands is the stack with a hearth on the ground and one in the air, where there was a storey, the door in its
frame, and the walls as high as a knee. The neighbours lease the rooms by the strip and grow what they eat in them.
"""
from math import cos, pi, sin

import numpy as np

import plants
from frame import OLD
from glaziers import WARM
from kit import UP, Frame, Mason, Side, noise, unit, vec
from wares import WITHY, basket, colour, embers, planks

# X and Z of the walls from their middles, the wall between the two rooms, and how thick they are.
# The street is 2.25 m broad to this side, and its gutter runs along that. The wall stands outside it.
X, Z, BETWEEN, THICK = (7.6, 17.4), (2.6, 8.7), 12.7, 0.46
# The stack: its middle, and half its size in the wall and across it.
# Where the wall by the way is down to its last course, and how high that is: whoever plays goes up 22 cm at a step.
GAP, SILL = (10.0, 11.15), 0.13
STACK, HALF = (12.7, 5.35), (0.62, 1.28)
TOP = 9.5
DOOR = (14.05, 15.05)
CUT, RUBBLE, SOOT = vec(0.50, 0.455, 0.395), vec(1.9, 2.04, 2.02), vec(0.10, 0.09, 0.085)
OCHRE, ROSE = vec(0.62, 0.42, 0.20), vec(0.50, 0.20, 0.15)


def low_wall(k, plot, a, b, tops, thick=THICK, seed=5, ends="", loose=True):
    """What is left of a wall between two places. `tops` are its heights from one end to the other. Stones lie loose on it."""
    m, (ax, az), (bx, bz) = k.stone, a, b
    long = float(np.hypot(bx - ax, bz - az))
    ux, uz = (bx - ax) / long, (bz - az) / long
    n = max(2, round(long / 0.42))
    cuts = np.linspace(0, long, n + 1)
    highs = np.interp(cuts, np.linspace(0, long, len(tops)), tops) + k.r.uniform(-0.05, 0.05, n + 1) * (1 if loose else 0.3)
    out = lambda side: plot.f.way(-uz * side, 0, ux * side)
    wide = [thick / 2 * (1 + k.r.uniform(-0.07, 0.05)) for _ in cuts]
    place = lambda i, side, y, more=0.0: plot.at(ax + ux * cuts[i] - uz * side * (wide[i] + more), y, az + uz * cuts[i] + ux * side * (wide[i] + more))
    m.shift = k.r.uniform(0, 1, 2)
    shade = lambda p, y: 0.66 + 0.24 * min(1.0, y / 0.35) + 0.20 * float(noise([p / 0.7], seed)[0])
    moss = vec(0.78, 0.86, 0.62)
    m.brush = RUBBLE
    for i in range(n):
        j = i + 1
        for side in (-1, 1):
            q = [place(i, side, -0.35, 0.04), place(j, side, -0.35, 0.04), place(j, side, highs[j]), place(i, side, highs[i])]
            m.brush = RUBBLE
            m.face(q, out(side), [(cuts[i], 0.35), (cuts[j], 0.35), (cuts[j], -highs[j]), (cuts[i], -highs[i])], tones=[shade(p, h) for p, h in zip(q, (0, 0, highs[j], highs[i]))])
        m.brush = RUBBLE * (moss if k.r.random() < 0.4 else 1.0) * k.r.uniform(0.92, 1.10)
        m.face([place(i, -1, highs[i]), place(j, -1, highs[j]), place(j, 1, highs[j]), place(i, 1, highs[i])], UP, [(cuts[i], 0), (cuts[j], 0), (cuts[j], thick), (cuts[i], thick)])
        # What lies on it, now one stone and now two.
        if loose and k.r.random() < 0.62:
            t, w = (cuts[i] + cuts[j]) / 2, k.r.uniform(0.13, 0.21)
            e = k.r.uniform(-0.05, 0.05)
            g = plot.spot(ax + ux * t - uz * e, az + uz * t + ux * e, np.degrees(np.arctan2(-uz, ux)) + k.r.uniform(-9, 9))
            y = (highs[i] + highs[j]) / 2
            k.block(g, (-w, w), (y - 0.06, y + k.r.uniform(0.07, 0.15)), (-thick / 2 * k.r.uniform(0.75, 1.0), thick / 2 * k.r.uniform(0.75, 1.0)), CUT * k.r.uniform(0.62, 0.92) * (vec(0.90, 0.96, 0.78) if k.r.random() < 0.3 else 1.0), 0.03, skip="d")
    for i, way in ((0, -1), (n, 1)):
        m.brush = RUBBLE * 0.9
        m.face([place(i, -1, -0.35), place(i, 1, -0.35), place(i, 1, highs[i]), place(i, -1, highs[i])], plot.f.way(ux * way, 0, uz * way), [(0, 0.35), (thick, 0.35), (thick, -highs[i]), (0, -highs[i])])
    turn = np.degrees(np.arctan2(-uz, ux))
    pieces = max(1, round(long / 1.7))
    for i in range(pieces):
        t0, t1 = long * i / pieces, long * (i + 1) / pieces
        top = max(h for c, h in zip(cuts, highs) if t0 - 0.43 <= c <= t1 + 0.43)
        k.solid(plot.spot(ax + ux * (t0 + t1) / 2, az + uz * (t0 + t1) / 2, turn), (-(t1 - t0) / 2, (t1 - t0) / 2), (-thick / 2, thick / 2), (-0.4, float(top) + (0.05 if loose else 0.01)))


def roof_row(plot, kind, y, x, z):
    """Where the rain ends on something, so high over the street: on tiles (0) or on boards (1). Its corners are on the map."""
    corners = [plot.f.at(a, 0, b) for a, b in ((x[0], z[0]), (x[1], z[0]), (x[1], z[1]), (x[0], z[1]))]
    return ("roof", kind, y, *(float(e) for p in corners for e in (p[0], p[2])))


def ragged(r, n, low, high):
    """Heights of a broken wall: each near the last."""
    y, out = r.uniform(low, high), []
    for _ in range(n):
        y = float(np.clip(y + r.uniform(-0.16, 0.16), low, high))
        out.append(round(y, 2))
    return out


def opening(k, s, u, y, deep, lit=False):
    """A hearth in the side of a stack, black from smoke, brightest at its floor. Where a fire burns in it, its light is in
    the colours of the stones, as in the workshops of Cinder Row: no lamp reaches in there."""
    m = k.hearth if lit else k.stone
    m.shift = np.zeros(2)
    a, b, c, d = u[0], u[1], y[0], y[1]
    e = deep
    for q, way, tones, fire in (
        ([(a, c, -e), (b, c, -e), (b, d, -e), (a, d, -e)], s.out, (1.6, 1.6, 0.7, 0.7), (0.70, 0.70, 0.12, 0.12)),
        ([(a, c, 0), (a, c, -e), (a, d, -e), (a, d, 0)], s.along, (2.4, 1.4, 0.7, 1.4), (0.20, 0.50, 0.06, 0.06)),
        ([(b, c, 0), (b, c, -e), (b, d, -e), (b, d, 0)], -s.along, (2.4, 1.4, 0.7, 1.4), (0.20, 0.50, 0.06, 0.06)),
        ([(a, d, 0), (b, d, 0), (b, d, -e), (a, d, -e)], -UP, (1.0, 1.0, 0.5, 0.5), (0.08, 0.08, 0.08, 0.08)),
        ([(a, c, 0), (b, c, 0), (b, c, -e), (a, c, -e)], UP, (4.0, 4.0, 2.2, 2.2), (0.90, 0.90, 0.90, 0.90)),
    ):
        m.brush, tones = (WARM, fire) if lit else (SOOT * 1.5, tones)
        m.face([s.at(*p) for p in q], way, [(p[0] + p[2], -p[1]) for p in q], tones=tones)


def prism(k, mason, f, x, z, y, holes, base, seed, quoins=True):
    """One storey of the stack: four walls round its middle. `holes` go by "x" and "-x"."""
    sides = {"x": (Side(f.at(x, 0, 0), -f.z, f.x), z), "-x": (Side(f.at(-x, 0, 0), f.z, -f.x), z), "z": (Side(f.at(0, 0, z), f.x, f.z), x), "-z": (Side(f.at(0, 0, -z), -f.x, -f.z), x)}
    for name, (s, half) in sides.items():
        mason.wall(k.stone, s, (-half, half), y, holes.get(name, ()), step=0.55, base=base, top=y[1] if y[1] > 6 else None, seed=seed)
        if quoins and name in ("x", "-x"):
            for way in (-1, 1):
                mason.quoins(s, way * half, (max(y[0], -0.1), y[1]), -way, CUT, long=(0.34, 0.20), high=0.27, d=0.016)
    return sides


def shoulder(k, f, low, high, y, base):
    """The slope from a broad storey to the narrower one over it, in dressed stones."""
    (x0, z0), (x1, z1) = low, high
    ring = lambda x, z, h: [f.at(-x, h, -z), f.at(x, h, -z), f.at(x, h, z), f.at(-x, h, z)]
    a, b = ring(x0 + 0.05, z0 + 0.05, y[0]), ring(x1, z1, y[1])
    under = ring(x0 + 0.05, z0 + 0.05, y[0] - 0.10)
    for i in range(4):
        j = (i + 1) % 4
        out = unit((a[i] + a[j]) / 2 - f.at(0, y[0], 0))
        k.tint(k.cut, base, 0.08)
        k.cut.quad(a[i], a[j], b[j], b[i], normal=out + UP * 0.6)
        k.cut.quad(under[i], under[j], a[j], a[i], normal=out)


def stack(k, plot, r):
    """The stack. On each side of its foot there is a hearth, and on one side one hangs in the air."""
    mason = Mason(k)
    f = plot.spot(*STACK)
    hx, hz = HALF
    low, hole = (-0.5, 2.35), (-0.80, 0.80, 0.10, 1.42)
    sides = prism(k, mason, f, hx, hz, low, {"x": [hole], "-x": [(-0.62, 0.62, 0.10, 1.25)]}, RUBBLE, 11)
    shoulder(k, f, HALF, (0.50, 0.90), (2.35, 2.95), CUT * 0.9)
    upper = (-0.42, 0.42, 3.22, 4.05)
    second = prism(k, mason, f, 0.50, 0.90, (2.95, 5.15), {"x": [upper]}, RUBBLE * 1.02, 13)
    shoulder(k, f, (0.50, 0.90), (0.40, 0.50), (5.15, 5.65), CUT * 0.85)
    # It went up through the attic and out over the ridge, and so it stands higher than the roofs about it.
    prism(k, mason, f, 0.40, 0.50, (5.65, 8.95), {}, RUBBLE * 0.92, 17, quoins=False)
    k.plain(k.cut, f, (-0.45, 0.45), (7.62, 7.75), (-0.55, 0.55), CUT * 0.80)
    # Its head has gone on one side, with the pots.
    k.plain(k.cut, f, (-0.47, 0.47), (8.93, 9.08), (-0.57, 0.57), CUT * 0.82)
    k.plain(k.cut, f, (-0.40, 0.40), (9.08, 9.30), (-0.50, 0.06), CUT * 0.72, skip="d")
    k.plain(k.cut, f, (-0.38, 0.05), (9.30, TOP), (-0.48, -0.10), CUT * 0.66, skip="d")
    # The two hearths on the ground, with a beam of stone over each.
    for name, (a, b, c, d) in (("x", hole), ("-x", (-0.62, 0.62, 0.10, 1.25))):
        s = sides[name][0]
        opening(k, s, (a, b), (c, d), 0.50, lit=name == "x")
        k.block(s.frame(), (a - 0.22, b + 0.22), (d - 0.02, d + 0.27), (-0.12, 0.09), CUT * 1.05, 0.02, skip="b")
        for u in (a - 0.10, b + 0.10):
            k.block(s.frame(), (u - 0.11, u + 0.11), (-0.1, d - 0.03), (-0.10, 0.045), CUT, 0.016, skip="b")
        k.block(s.frame(), (a - 0.15, b + 0.15), (-0.12, 0.10), (-0.05, 0.42), CUT * 0.8, 0.02, skip="bd")
        # Smoke has come out over it for a hundred years.
        for i, (wide, y0, y1, dark) in enumerate(((0.62, d + 0.27, d + 0.60, 0.15), (0.42, d + 0.60, 2.32, 0.225))):
            k.stone.brush, k.stone.shift = RUBBLE, np.zeros(2)
            w = (b - a) / 2
            q = [(-w * wide * 1.3, y0), (w * wide * 1.3, y0), (w * wide, y1), (-w * wide, y1)]
            k.stone.face([s.at(u, y, 0.006 + 0.002 * i) for u, y in q], s.out, [(u, -y) for u, y in q], tones=[dark, dark, dark + 0.28, dark + 0.28])
    # The upper one, and what is left of the room that it warmed: the holes of the joists, and plaster with a painted band.
    s = second["x"][0]
    opening(k, s, upper[:2], upper[2:], 0.34)
    k.block(s.frame(), (upper[0] - 0.16, upper[1] + 0.16), (upper[3] - 0.02, upper[3] + 0.18), (-0.1, 0.07), CUT * 1.05, 0.016, skip="b")
    k.block(s.frame(), (upper[0] - 0.12, upper[1] + 0.12), (upper[2] - 0.13, upper[2]), (-0.05, 0.16), CUT * 0.9, 0.016, skip="b")
    m = k.plaster
    m.shift = np.zeros(2)
    def patch(ring, base, d):
        m.brush = base
        m.face([s.at(u, y, d) for u, y in ring], s.out, [(u, -y) for u, y in ring], tones=[r.uniform(0.80, 1.05) for _ in ring])
    patch([(-0.86, 3.05), (-0.62, 2.99), (-0.55, 3.55), (-0.60, 4.30), (-0.70, 4.86), (-0.86, 4.95)], OCHRE, 0.012)
    patch([(0.60, 3.30), (0.86, 3.12), (0.86, 4.55), (0.72, 4.72), (0.58, 4.40)], OCHRE * 0.95, 0.012)
    patch([(-0.58, 4.28), (0.56, 4.28), (0.70, 4.70), (0.30, 4.98), (-0.20, 4.80), (-0.68, 4.88)], OCHRE * 1.05, 0.012)
    for u0, u1 in ((-0.86, -0.60), (-0.58, 0.56), (0.59, 0.86)):
        patch([(u0, 4.40), (u1, 4.40), (u1, 4.52), (u0, 4.52)], ROSE, 0.016)
    k.dark.shift = np.zeros(2)
    for name in ("x", "-x"):
        s = second[name][0]
        for u in (-0.70, 0.0, 0.70):
            if name == "x" and u == 0.70:
                # The stub of one is still there, burnt to a point.
                k.beam(s.at(u, 2.80, -0.1), s.at(u, 2.78, 0.42), 0.17, 0.19, OLD * 0.10, chip=0.03)
                continue
            k.dark.brush = colour((0.012, 0.010, 0.009))
            y = 2.80
            d = 0.10 if abs(u) > 0.5 else 0.14
            k.dark.face([s.at(u + x, y + h, d) for x, h in ((-0.09, -0.10), (0.09, -0.10), (0.09, 0.10), (-0.09, 0.10))], s.out + UP * 0.4, [(0, 0)] * 4)
    k.solid(f, (-hx, hx), (-hz, hz), (-0.5, 2.6))
    k.solid(f, (-0.5, 0.5), (-0.9, 0.9), (2.6, TOP))
    return f


def oven(k, f, r):
    """An oven of clay like a beehive on a foot of stones, which a woman has built herself."""
    k.plain(k.stone, f, (-0.62, 0.62), (-0.3, 0.72), (-0.60, 0.60), RUBBLE * 0.95, skip="d")
    k.block(f, (-0.66, 0.66), (0.72, 0.80), (-0.64, 0.64), CUT * 0.85, 0.02, skip="d")
    # Smeared by hand, patched where it has cracked, and black over the mouth.
    clay = vec(0.40, 0.285, 0.205)
    n, rows = 16, 7
    k.plaster.shift = r.uniform(0, 1, 2)
    lump = lambda a, b: 1 + 0.045 * float(noise([(cos(a) * 1.9, b * 2.2, sin(a) * 1.9)], 23)[0])
    skin = lambda i, j: f.at(0.56 * lump(2 * pi * i / n, pi / 2 * j / rows) * cos(pi / 2 * j / rows) * cos(2 * pi * i / n), 0.80 + 0.52 * lump(2 * pi * i / n, pi / 2 * j / rows) * sin(pi / 2 * j / rows), 0.56 * lump(2 * pi * i / n, pi / 2 * j / rows) * cos(pi / 2 * j / rows) * sin(2 * pi * i / n))
    middle = f.at(0, 0.80, 0)
    for i in range(n):
        for j in range(rows):
            c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            q = [skin(a % n, b) for a, b in c]
            front = [max(0.0, sin(2 * pi * a / n)) ** 6 * (0.3 + b / rows) for a, b in c]
            k.plaster.brush = clay * (0.80 if (i * 7 + j * 3) % 11 == 0 else 1.0)
            k.plaster.face(q, sum(q) / 4 - middle, [(0.22 * a, -0.13 * b) for a, b in c], [p - middle for p in q], tones=[max(0.16, 1.0 - 0.85 * e) for e in front])
    # Its mouth, black, with a board to shut it leaning beside it.
    s = Side(f.at(0, 0, 0.50), f.x, f.z)
    arch = [(0.19 * cos(a), 0.86 + 0.26 * sin(a)) for a in np.linspace(0, pi, 7)]
    k.dark.brush, k.dark.shift = colour((0.010, 0.008, 0.007)), np.zeros(2)
    k.dark.face([s.at(-0.19, 0.81, 0.085), s.at(0.19, 0.81, 0.085), *(s.at(u, y, 0.085) for u, y in arch)], s.out, [(0, 0)] * 9)
    for a, b in zip([(0.19, 0.81), *arch, ], [*arch, (-0.19, 0.81)]):
        k.beam(s.at(*a, 0.06), s.at(*b, 0.06), 0.10, 0.07, vec(1, 1, 1) * 0.0 + clay * 0.95, up=s.out, chip=0, m=k.plaster, ends=False)
    k.beam(f.at(0.40, 0.80, 0.66), f.at(0.46, 1.22, 0.56), 0.36, 0.03, OLD * 0.35, up=f.x, chip=0)
    k.solid(f, (-0.66, 0.66), (-0.64, 0.64), (-0.4, 1.3))


def pies(k, f, r):
    """A door on two trestles, and what has come out of the oven, some of it under a cloth."""
    tone = OLD * 0.40
    for x in (-0.62, 0.62):
        for z in (-0.24, 0.24):
            k.beam(f.at(x, -0.02, z * 1.25), f.at(x, 0.72, z * 0.5), 0.06, 0.06, tone * 0.8, up=f.x, chip=0, ends=False)
        k.beam(f.at(x, 0.72, -0.30), f.at(x, 0.72, 0.30), 0.08, 0.08, tone * 0.8, chip=0)
    for i in range(4):
        z = -0.36 + 0.24 * i
        k.plain(k.oak, f, (-0.98, 0.98), (0.76, 0.80), (z - 0.117, z + 0.117), tone * r.uniform(0.85, 1.15), grain=0)
    crust = [vec(0.300, 0.165, 0.070), vec(0.235, 0.120, 0.048), vec(0.345, 0.215, 0.105)]
    for x, z in ((-0.80, 0.16), (-0.52, 0.20), (-0.74, -0.16), (-0.44, -0.12), (-0.18, 0.18)):
        k.dark.brush, k.dark.shift = colour(crust[int(r.integers(3))] * r.uniform(0.85, 1.1)), np.zeros(2)
        k.lathe(k.dark, f.on(x, 0.80, z), [(0.105, 0.0), (0.125, 0.055), (0.112, 0.062), (0.05, 0.085), (0.0, 0.088)], 10)
    # The cloth over the rest, in a few soft heaps.
    linen = vec(0.95, 0.92, 0.84)
    k.rope_batch.shift = np.zeros(2)
    n, m = 14, 9
    high = lambda x, z: 0.812 + 0.072 * max(0.0, cos((x - 0.38) * 9.0) * cos(z * 8.0)) ** 0.7 + 0.004 * sin(x * 31)
    grid = [[f.at(-0.02 + 0.95 * i / n, high(-0.02 + 0.95 * i / n, -0.36 + 0.72 * j / m) if j < m else 0.62, -0.36 + 0.72 * j / m + (0.17 if j == m else 0)) for j in range(m + 1)] for i in range(n + 1)]
    for i in range(n):
        for j in range(m):
            q = [grid[i][j], grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]]
            k.rope_batch.brush = linen * 0.92
            up = np.cross(q[1] - q[0], q[3] - q[0])
            up = up if up[1] > 0 else -up
            if j < m - 1:
                slope = lambda a, b: UP - (f.x * (high(a[0] + 0.01, a[1]) - high(a[0] - 0.01, a[1])) + f.z * (high(a[0], a[1] + 0.01) - high(a[0], a[1] - 0.01))) / 0.02
                k.rope_batch.face(q, up, [(0, 0)] * 4, [slope((-0.02 + 0.95 * a / n, -0.36 + 0.72 * b / m), 0) for a, b in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))])
            else:
                k.rope_batch.face(q, up, [(0, 0)] * 4)
    k.solid(f, (-1.0, 1.0), (-0.5, 0.5), (-0.3, 0.85))


def doorway(k, plot, r):
    """The door still hangs in its frame. Whoever comes to weed goes in by it and shuts it after them, though a child
    could step over the wall beside it."""
    a, b = DOOR
    f = plot.spot((a + b) / 2, Z[0])
    oak = OLD * 0.42
    half = (b - a) / 2
    for way in (-1, 1):
        k.beam(f.at(way * (half + 0.09), -0.3, 0), f.at(way * (half + 0.09) + 0.015, 2.12, 0.0), 0.18, 0.20, oak * r.uniform(0.9, 1.1), up=f.z, chip=0.02)
    k.beam(f.at(-half - 0.42, 2.22, 0), f.at(half + 0.30, 2.24, 0), 0.20, 0.22, oak, chip=0.02)
    # One brace is left of the wall, and a peg that holds nothing.
    k.beam(f.at(half + 0.12, 1.35, 0), f.at(half + 0.72, 0.62, 0), 0.13, 0.13, oak * 0.9, up=f.z, chip=0.015)
    # The threshold, worn hollow in the middle.
    for x0, x1, y in ((-half - 0.05, -0.22, 0.13), (-0.22, 0.22, 0.10), (0.22, half + 0.05, 0.13)):
        k.plain(k.cut, f, (x0, x1), (-0.25, y), (-0.24, 0.26), CUT * 0.95, spread=0.02, skip="d")
    # The leaf stands ajar, into the room.
    leaf = f.on(-half + 0.02, 0, 0.02, turn=-24)
    wide, high = b - a - 0.05, 1.93
    for i in range(4):
        x0, x1 = wide * i / 4 + 0.004, wide * (i + 1) / 4 - 0.004
        k.plain(k.oak, leaf, (x0, x1), (0.17, high + 0.10), (-0.022, 0.022), vec(0.62, 0.98, 1.02) * r.uniform(0.80, 1.10), spread=0.08)
    for y in (0.50, 1.68):
        k.plain(k.iron, leaf, (0.0, wide * 0.82), (y - 0.03, y + 0.03), (-0.034, 0.034), (1.3, 1.1, 1.0), grain=0)
    k.lathe(k.iron, leaf.on(wide - 0.11, 1.08, -0.03, pitch=-90), [(0.055, 0), (0.055, 0.012), (0.0, 0.016)], 10)
    # What the court has nailed to it: nobody is to build here until an heir has come. It has hung for years.
    paper = Side(leaf.at(wide * 0.52, 1.44, -0.026), -leaf.x, -leaf.z)
    k.plaster.brush, k.plaster.shift = vec(0.95, 0.86, 0.66), np.zeros(2)
    sheet = [(-0.13, -0.19), (0.12, -0.18), (0.13, 0.19), (-0.12, 0.18)]
    k.plaster.face([paper.at(u, y, 0.004 + (0.012 if u > 0 and y < 0 else 0)) for u, y in sheet], paper.out, [(u, -y) for u, y in sheet])
    k.dark.brush, k.dark.shift = colour((0.055, 0.045, 0.035)), np.zeros(2)
    for i in range(6):
        y, w = 0.13 - 0.04 * i, 0.19 * (0.55 if i == 5 else r.uniform(0.85, 1.0))
        k.dark.face([paper.at(u, h, 0.010) for u, h in ((-0.095, y), (-0.095 + w, y), (-0.095 + w, y + 0.012), (-0.095, y + 0.012))], paper.out, [(0, 0)] * 4)
    k.dark.brush = colour((0.200, 0.030, 0.022))
    g = Frame()
    g.o, g.x, g.y, g.z = paper.at(0.05, -0.14, 0.012), paper.along, paper.out, -UP
    k.lathe(k.dark, g, [(0.030, 0.0), (0.024, 0.010), (0.0, 0.011)], 8)
    for way in (-1, 1):
        k.solid(f, sorted((way * half, way * (half + 0.18))), (-0.1, 0.1), (-0.3, 2.3))
    tip = leaf.at(wide, 0, 0)
    k.solids.append(([leaf.at(x, 0, z)[[0, 2]] for x, z in ((0, -0.04), (wide, -0.04), (wide, 0.04), (0, 0.04))], f.o[1] - 0.2, f.o[1] + 2.0))
    return tip


def hurdle(k, plot, a, b, r, high=0.85):
    """A fence of woven withies."""
    (ax, az), (bx, bz) = a, b
    long = float(np.hypot(bx - ax, bz - az))
    n = max(2, round(long / 0.52))
    at = lambda t, y: plot.at(ax + (bx - ax) * t, y, az + (bz - az) * t)
    out = plot.f.way(-(bz - az) / long, 0, (bx - ax) / long)
    tops = [high * r.uniform(0.92, 1.12) for _ in range(n + 1)]
    for i, y in enumerate(tops):
        k.pole(at(i / n, -0.12), at(i / n, y + 0.08), 0.022, WITHY * 0.70, n=4)
    rows = 5
    m = k.oak
    for j in range(rows):
        y0 = 0.05 + (high - 0.10) * j / rows
        y1 = y0 + (high - 0.10) / rows * 0.94
        k.tint(m, WITHY * r.uniform(0.62, 0.92), 0.06)
        for i in range(n):
            sag = lambda e: 0.02 * sin(e * 1.9 + j)
            # Now before a stake and now behind it.
            d = 0.028 * (1 if (i + j) % 2 else -1)
            a_, b_ = at(i / n, 0) + out * d, at((i + 1) / n, 0) - out * d
            q = [a_ + UP * (y0 + sag(i)), b_ + UP * (y0 + sag(i + 1)), b_ + UP * (y1 + sag(i + 1)), a_ + UP * (y1 + sag(i))]
            for face in (1, -1):
                m.quad(*(p + out * 0.004 * face for p in q), normal=out * face, long=0)
    g = plot.spot((ax + bx) / 2, (az + bz) / 2, np.degrees(np.arctan2(-(bz - az), bx - ax)))
    k.solid(g, (-long / 2, long / 2), (-0.05, 0.05), (-0.3, high))


def skeps(k, f, r):
    """Three hives of straw on a bench, under a little roof of boards."""
    tone = OLD * 0.34
    k.beam(f.at(-1.05, 0.48, 0), f.at(1.05, 0.48, 0), 0.42, 0.06, tone, chip=0.01)
    for x in (-0.95, 0.95):
        for z, y in ((-0.24, 1.42), (0.24, 1.22)):
            k.beam(f.at(x, -0.15, z), f.at(x, y, z), 0.08, 0.08, tone, up=f.z, chip=0, ends=False)
    planks(k, f, (-1.18, 1.18), (-0.40, 1.52), (0.42, 1.20), r, OLD * vec(0.34, 0.33, 0.27))
    for x in (-0.66, 0.02, 0.68):
        g = f.on(x, 0.51, 0.02, turn=r.uniform(0, 90))
        s = r.uniform(0.92, 1.06)
        rings = [(0.205, 0.0), (0.225, 0.08), (0.220, 0.16), (0.195, 0.25), (0.145, 0.33), (0.075, 0.385), (0.0, 0.40)]
        for (a, b) in zip(rings, rings[1:]):
            k.tint(k.rope_batch, vec(0.62, 0.44, 0.22) * r.uniform(0.85, 1.1), 0.02)
            k.lathe(k.rope_batch, g, [(a[0] * s, a[1] * s), (b[0] * s, b[1] * s)], 10)
        s_ = Side(f.at(x, 0.51, 0.02), f.x, f.z)
        k.dark.brush, k.dark.shift = colour((0.012, 0.010, 0.008)), np.zeros(2)
        k.dark.face([s_.at(u, y, 0.232) for u, y in ((-0.045, 0.005), (0.045, 0.005), (0.035, 0.05), (-0.035, 0.05))], f.z, [(0, 0)] * 4)
    k.solid(f, (-1.1, 1.1), (-0.35, 0.35), (-0.3, 1.5))


def trap(k, plot, x, z, door, r):
    """A basket on a stick, corn under it, and a string from the stick to a door. A boy of eight has set it for a hen that
    somebody has lost."""
    f = plot.spot(x, z, 215)
    # Upside down and tipped up on one side, open towards whoever comes from the crossing.
    g = f.on(0, 0.40, 0.03, pitch=-28)
    tone = vec(1.25, 0.98, 0.64)
    for y0, y1, w0, w1 in ((-0.36, -0.24, 0.34, 0.33), (-0.24, -0.12, 0.33, 0.30), (-0.12, 0.0, 0.30, 0.24)):
        for face in (1, -1):
            k.tint(k.oak, tone * r.uniform(0.42, 0.56) * (1.0 if face > 0 else 0.5), 0.03)
            n = 12
            for i in range(n):
                a, b = 2 * pi * i / n, 2 * pi * (i + 1) / n
                q = [g.at(w0 * cos(a), y0, w0 * sin(a)), g.at(w0 * cos(b), y0, w0 * sin(b)), g.at(w1 * cos(b), y1, w1 * sin(b)), g.at(w1 * cos(a), y1, w1 * sin(a))]
                k.oak.quad(*q, normal=g.way(cos((a + b) / 2) * face, 0.1 * face, sin((a + b) / 2) * face), long=0)
    ring = [g.at(0.24 * cos(a), 0, 0.24 * sin(a)) for a in np.linspace(0, 2 * pi, 13)[:-1]]
    k.tint(k.oak, tone * 0.5, 0.03)
    k.oak.face(ring, g.y, [(0, 0)] * 12)
    rim = [g.at(0.345 * cos(a), -0.36, 0.345 * sin(a)) for a in np.linspace(0, 2 * pi, 13)]
    for a, b in zip(rim, rim[1:]):
        k.pole(a, b, 0.017, tone * 0.5, n=4, ends=False, thin=1.0)
    stick = f.at(0.02, 0.0, 0.40)
    head = f.at(0.0, 0.31, 0.335)
    k.pole(stick, head, 0.011, OLD * 0.6, n=5)
    # The corn, a little of it leading there.
    k.dark.shift = np.zeros(2)
    for i in range(46):
        far = r.random() < 0.35
        p = f.on(r.normal(0, 0.10), 0.012, r.uniform(0.45, 1.5) if far else r.normal(0.05, 0.10), turn=r.uniform(0, 360))
        k.dark.brush = colour(vec(0.300, 0.210, 0.060) * r.uniform(0.8, 1.1))
        k.dark.face([p.at(-0.012, 0, 0), p.at(0, 0.004, 0.006), p.at(0.012, 0, 0), p.at(0, 0.004, -0.006)], UP, [(0, 0)] * 4)
    a, b = (x, z), door
    way = [(stick + UP * 0.10)] + [plot.at(a[0] + (b[0] - a[0]) * t + 0.10 * sin(9 * t), 0.012, a[1] + (b[1] - a[1]) * t) for t in np.linspace(0.2, 1, 7)]
    k.rope(way, 0.007, base=(0.72, 0.60, 0.42), n=3)
    k.solid(f, (-0.34, 0.34), (-0.34, 0.40), (-0.3, 0.45))


def build(k, w, plot, r):
    """`w` gets what is too small to be seen from far away."""
    (x0, x1), (z0, z1) = X, Z
    a, b = DOOR
    # Along the way, with the door in it, and a gap that is worn down to the last course: that is where one steps over.
    low_wall(k, plot, (x0, z0), (GAP[0], z0), ragged(r, 4, 0.34, 0.60), seed=5, ends="a")
    low_wall(k, plot, (GAP[0], z0), (GAP[1], z0), [SILL, SILL], seed=4, loose=False)
    low_wall(k, plot, (GAP[1], z0), (BETWEEN, z0), [0.42, 0.60, 0.72], seed=3)
    low_wall(k, plot, (BETWEEN, z0), (a - 0.22, z0), [0.72, 0.95, 1.12], seed=6)
    low_wall(k, plot, (b + 0.22, z0), (x1, z0), [1.05, 0.82, 0.70, 0.92], seed=7)
    low_wall(k, plot, (x1, z0), (x1, z1), [1.25, 0.96, 0.70, 0.62, 0.55, 0.78, 0.95, 1.22, 1.50, 1.92], seed=8)
    low_wall(k, plot, (x1, z1), (x0 + 3.4, z1), [1.92, 1.46, 1.10, 0.80, 0.62, 0.55, 0.48, 0.40, 0.44], seed=9, ends="b")
    low_wall(k, plot, (x0 + 1.4, z1), (x0, z1), [0.42, 0.55], seed=10, ends="a")
    low_wall(k, plot, (x0, z1), (x0, z0), ragged(r, 9, 0.30, 0.66), seed=12)
    low_wall(k, plot, (BETWEEN, z0), (BETWEEN, STACK[1] - HALF[1]), [0.72, 0.55, 0.60], thick=0.36, seed=13)
    low_wall(k, plot, (BETWEEN, STACK[1] + HALF[1]), (BETWEEN, z1), [SILL, SILL], thick=0.36, seed=15, loose=False)
    f = stack(k, plot, r)
    # The room towards the crossing: the tree, and cabbages in rows where there was a floor.
    plants.pear_tree(k, plot.spot(9.35, 6.55), r)
    k.solid(plot.spot(9.35, 6.55), (-0.2, 0.2), (-0.2, 0.2), (-0.3, 2.4))
    # One comes in between them.
    for i, x in enumerate((8.36, 9.40, 11.62)):
        plants.bed(w, plot, (x - 0.42, x + 0.42), (3.10, 5.3 if i == 1 else 5.6), r)
        for z in np.arange(3.42, 5.2 if i == 1 else 5.5, 0.52):
            for side in (-0.2, 0.2):
                if r.random() < 0.90:
                    plants.cabbage(w, plot.spot(x + side + r.uniform(-0.03, 0.03), z + 0.13 * np.sign(side)).on(0, 0.13, 0), r, r.uniform(0.17, 0.24))
    # The other room is hers who bakes. She has no leave to sell, and nobody sees the oven from the way.
    hearth = Side(f.at(HALF[0], 0, 0), -f.z, f.x)
    fire = f.on(HALF[0] - 0.24, 0.10, 0, turn=90)
    embers(k, fire, (0.42, 0.15), r, stones=False)
    k.told.append(("fire", *fire.at(0, 0.04, 0), 0.34, 0.62))
    k.told.append(("light", *f.at(HALF[0] + 0.40, 0.70, 0), 900_000.0))
    k.told.append(roof_row(plot, 1, 2.35, (13.2, 16.7), (4.1, 7.0)))
    # In the evening the fire shows on the smoke as it comes out. Its light is down in the flue, so that no stone outside has it.
    k.told.append(("chimney", *f.at(0.0, TOP + 0.05, 0.2)))
    k.told.append(("evening", *f.at(0.0, TOP - 0.65, 0.10), 6.5, 1.0))
    # A pot on a hook over it.
    k.rope([hearth.at(0.15, 1.38, -0.22), hearth.at(0.15, 0.86, -0.22)], 0.012, base=(0.05, 0.05, 0.05), n=4)
    k.tint(k.iron, (1.5, 1.4, 1.3), 0.05)
    k.lathe(k.iron, Frame().on(*hearth.at(0.15, 0.50, -0.22)), [(0.0, 0.0), (0.11, 0.02), (0.155, 0.12), (0.15, 0.22), (0.12, 0.28), (0.135, 0.31)], 10)
    oven(k, plot.spot(15.55, 7.72, 15), r)
    # It leaks smoke at its top, and the light of the fire is on that.
    k.told.append(("smoke", *plot.at(15.55, 1.40, 7.72), 0.42))
    pies(w, plot.spot(16.05, 5.35, 82), r)
    # A roof of old boards over her table, on two posts and the stack.
    roof = plot.spot(14.95, 5.55, 90)
    planks(k, roof, (-1.35, 1.35), (-1.55, 2.62), (1.75, 2.18), r, OLD * vec(0.36, 0.34, 0.28))
    for x in (-1.2, 1.2):
        k.beam(roof.at(x, -0.2, 1.55), roof.at(x, 2.14, 1.55), 0.11, 0.11, OLD * 0.34, up=roof.z, chip=0.01, ends=False)
        k.solid(roof.on(x, 0, 1.55), (-0.07, 0.07), (-0.07, 0.07), (-0.3, 2.1))
    k.beam(roof.at(-1.4, 2.16, 1.55), roof.at(1.4, 2.16, 1.55), 0.10, 0.13, OLD * 0.36, chip=0.01)
    k.beam(roof.at(-1.4, 2.56, -1.48), roof.at(1.4, 2.56, -1.48), 0.10, 0.13, OLD * 0.36, chip=0.01)
    doorway(k, plot, r)
    for x, z in ((16.9, 3.4), (8.1, 8.35), (15.6, 8.40), (11.9, 8.35)):
        plants.weeds(w, plot.spot(x, z), r)


def leases(k, w, plot, r):
    """Three strips further down, each with a fence of its own and something else in it."""
    x0, x1, z0, z1 = 23.4, 34.2, Z[0], 9.6
    cuts = (x0, 27.0, 30.6, x1)
    hurdle(k, plot, (x0, z0), (x1, z0), r, 0.92)
    for i, x in enumerate(cuts):
        hurdle(k, plot, (x, z0), (x, z1), r, 0.92 if i in (0, 3) else 0.62)
    # To the doors behind they have a pole across, which is lifted off.
    for a, b in zip(cuts, cuts[1:]):
        k.pole(plot.at(a + 0.03, 0.64, z1), plot.at(b - 0.03, 0.61, z1), 0.032, OLD * 0.42, n=5)
        k.solid(plot.spot((a + b) / 2, z1), ((a - b) / 2, (b - a) / 2), (-0.05, 0.05), (-0.3, 0.68))
    # Leeks and onions.
    for x in (24.05, 25.2, 26.35):
        plants.bed(w, plot, (x - 0.40, x + 0.40), (3.1, 8.9), r)
        for z in np.arange(3.35, 8.8, 0.32):
            for side in (-0.20, 0.20):
                if r.random() < 0.88:
                    plants.leek(w, plot.spot(x + side, z).on(0, 0.12, 0), r)
    # Beans up their poles.
    for x, z in ((27.95, 3.8), (29.6, 3.9), (27.95, 5.5), (29.6, 5.7), (27.95, 7.3), (29.6, 7.5)):
        plants.beans(w, plot.spot(x, z, r.uniform(0, 70)), r)
    # Bees, and earth that has just been dug, with the spade in it.
    skeps(k, plot.spot(32.4, 8.8, 180), r)
    for x in (31.4, 32.5, 33.5):
        plants.bed(w, plot, (x - 0.42, x + 0.42), (3.1, 6.9), r, 0.17)
    g = plot.spot(32.5, 4.6, 40)
    k.pole(g.at(0, 0.10, 0), g.at(0.07, 1.02, 0.05), 0.018, OLD * 0.5, n=6)
    k.beam(g.at(-0.05, 1.03, 0.05), g.at(0.19, 1.03, 0.05), 0.035, 0.035, OLD * 0.5, chip=0)
    k.plain(k.iron, g, (-0.09, 0.09), (-0.02, 0.24), (-0.012, 0.012), (2.2, 2.0, 1.8), grain=0)
