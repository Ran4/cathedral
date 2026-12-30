"""What people who live in a lane keep out there: a bench by the wall and the washing on a line under a jetty.

The casks, the tubs and the firewood beside them are those of `glaziers.py`. `streets.py` says where all of it
is. A line goes from the wall, or from a knee of the first jetty, out to the tip of another knee, and hangs over
everybody's heads.
"""
from math import cos, pi, sin

import numpy as np

from kit import UP, vec
from square import OLD

# Linen that has been washed often, wool in the colours of weld and of woad, and what nobody dyed. They are
# times the picture of the canvas, whose own colour is the second.
# Two blankets: undyed grey, and brown. The grey one is warm here, for in the shade the light of the sky makes it blue.
WOOL = [vec(0.165, 0.140, 0.104), vec(0.150, 0.098, 0.058)]
LINEN = [vec(0.400, 0.370, 0.300), vec(0.330, 0.300, 0.240), vec(0.250, 0.185, 0.090), vec(0.115, 0.150, 0.180), vec(0.290, 0.250, 0.185)]
CANVAS = vec(0.37, 0.254, 0.104)
# How short a piece can hang, how far from each other they do, and how far the sleeves of a shirt hang under it.
LEAST, APART, SLEEVE = 0.42, 0.10, 0.14


def bench(k, f, r, long=1.28):
    """A plank on two boards, with a bowl that somebody has left on it."""
    tone = OLD * r.uniform(0.44, 0.52)
    k.beam(f.at(-long / 2, 0.435, 0), f.at(long / 2, 0.435, 0), 0.29, 0.05, tone, chip=0.006)
    for x in (-long / 2 + 0.17, long / 2 - 0.17):
        k.beam(f.at(x, 0.0, 0), f.at(x, 0.41, 0), 0.24, 0.05, tone * 0.85, up=f.x, chip=0, ends=False)
    k.beam(f.at(-long / 2 + 0.17, 0.20, 0), f.at(long / 2 - 0.17, 0.20, 0), 0.04, 0.09, tone * 0.8, chip=0, ends=False)
    bowl = f.on(long / 2 - 0.33, 0.46, 0.02)
    k.tint(k.oak, OLD * 0.62, 0.05)
    k.lathe(k.oak, bowl, [(0.045, 0.0), (0.095, 0.062), (0.082, 0.062), (0.0, 0.018)], n=9)


def on_a_knee(hook, t):
    """A place on a knee of a jetty, from its foot in the wall at 0 to its tip under the joist at 1."""
    s, u, y, out, drop = hook
    return s.at(u, y - drop + drop * sin(t * pi / 2), 0.05 + (out - 0.05) * (1 - cos(t * pi / 2)))


def wash(k, a, b, floor, clear, r, wool=False):
    """A line from one place to another. `floor` is the highest ground under it, and `clear` what has to be
    free over that. With `wool` it has two blankets and nothing else. Gives how low the lowest piece hangs, or
    nothing without room."""
    long = float(np.linalg.norm(b - a))
    sag = 0.035 * long
    at = lambda t: a + (b - a) * t - UP * sag * 4 * t * (1 - t)
    parts = 7
    for n in range(parts):
        k.pole(at(n / parts), at((n + 1) / parts), 0.011, vec(0.34, 0.27, 0.19), k.batches["rope"], 4, 1.0, ends=False)
    run, lowest, last, count = 0.32, None, -1, 0
    while run < long - 0.55:
        wide = min(r.uniform(1.15, 1.35) if wool else r.uniform(0.42, 0.86), long - 0.28 - run)
        t0, t1 = run / long, (run + wide) / long
        run += wide + APART * r.uniform(0.6, 2.2)
        deep = min(r.uniform(0.55, 0.95), min(at(t0)[1], at(t1)[1]) - floor - clear - 0.05)
        if deep < LEAST or wide < 0.36:
            continue
        hue = int(r.choice([n for n in range(len(LINEN)) if n != last]))
        last = hue
        shirt = wide > 0.5 and deep > LEAST + SLEEVE and r.random() < 0.45
        dye = LINEN[hue]
        if wool:
            if count == len(WOOL):
                break
            dye, shirt, count = WOOL[count], False, count + 1
        hem = piece(k, at, (t0, t1), deep - SLEEVE * shirt, dye * r.uniform(0.88, 1.08), r, shirt)
        lowest = hem if lowest is None else min(lowest, hem)
    return lowest


def piece(k, at, ends, deep, dye, r, shirt=False):
    """A cloth over the line, in soft folds. A shirt hangs by its hem, with its sleeves down."""
    m, rows = 5, 2
    ts = np.linspace(*ends, m + 1)
    way = at(ts[-1]) - at(ts[0])
    wide = float(np.linalg.norm(way))
    out = np.cross(way / wide, UP)
    fold, swing = r.uniform(0, 6, 2), r.uniform(-0.05, 0.05)
    point = lambda i, j: at(ts[i]) - UP * deep * (j / rows) * (1 + 0.03 * sin(i * 2.1 + fold[1])) + out * (0.022 * sin(i * 2.4 + fold[0]) * j / rows + swing * (j / rows) ** 2)
    grid = np.array([[point(i, j) for j in range(rows + 1)] for i in range(m + 1)])
    faces = [[(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)] for i in range(m) for j in range(rows)]
    strips = [([grid[q] for q in quad], [(wide * i / m, -deep * j / rows) for i, j in quad]) for quad in faces]
    if shirt:
        # The sleeves come out at the bottom of both sides, and fall straight down.
        for i, side in ((0, -way / wide), (m, way / wide)):
            root = grid[i, rows]
            strips.append(([root + UP * 0.17, root + side * 0.13 + UP * 0.02, root + side * 0.12 - UP * SLEEVE, root - UP * SLEEVE], [(0, 0), (0.13, -0.15), (0.12, -0.31), (0, -0.31)]))
    for corners, uv in strips:
        up = np.cross(corners[1] - corners[0], corners[3] - corners[0])
        for face in (1, -1):
            k.cloth.brush, k.cloth.shift = dye / CANVAS, np.zeros(2)
            tones = [0.90 + 0.10 * sin(float(p @ way) * 5.0 + fold[0]) for p in corners]
            k.cloth.face([p + up / np.linalg.norm(up) * 0.003 * face for p in corners], up * face, uv, tones=tones)
    return float(min(p[1] for corners, _ in strips for p in corners))
