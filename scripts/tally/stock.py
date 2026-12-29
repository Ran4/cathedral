"""What lies in the stalls that have a lantern of their own (`lanterns.py`): enough of it, and light enough, that one
sees in the evening what is sold there. In the others there are a few dark pots, as ever.

A stall is no deeper than a hand is long, so all of it is flatter than it looks, and it stands on the counter and on
the shelf, clear of the lantern under the lintel.
"""
from math import cos, pi, sin

import numpy as np

import glaziers
from kit import UP, Frame

COUNTER, SHELF = 0.925, 1.665
# How high something may be on the counter, and on the shelf under the lantern.
UNDER, OVER = 0.62, 0.36
# Where the middle of a thing is, out from the wall, and how deep it may be from there.
OUT, HALF = 0.078, 0.052

CRUST = ((0.300, 0.165, 0.070), (0.235, 0.120, 0.048), (0.345, 0.215, 0.105))
GLAZE = ((0.205, 0.105, 0.052), (0.110, 0.135, 0.060), (0.260, 0.190, 0.105), (0.135, 0.075, 0.045))
CLOTHS = ((0.175, 0.045, 0.035), (0.045, 0.062, 0.125), (0.330, 0.295, 0.220), (0.260, 0.180, 0.060), (0.085, 0.110, 0.062))
PEWTER, CHEESE, RIND, WICKER, WAX = (0.235, 0.240, 0.245), (0.280, 0.200, 0.074), (0.270, 0.150, 0.060), (0.215, 0.145, 0.075), (0.285, 0.250, 0.170)
FRUIT = ((0.290, 0.060, 0.035), (0.235, 0.215, 0.055), (0.330, 0.200, 0.070))


def flat(f, x, y, wide, turn=0.0):
    """A frame on a board, in which what is as deep as it is `wide` is no deeper than the stall."""
    g = f.on(x, y, OUT, roll=turn)
    made = Frame()
    share = min(1.0, HALF / wide)
    made.o, made.x, made.y, made.z = g.o, g.x, g.y, g.z * share
    # What is pressed flat looks more straight out than it did.
    made.way = lambda x, y, z: g.x * x + g.y * y + g.z * z / share
    return made


def dye(k, tone, r, spread=0.14):
    k.dark.brush, k.dark.shift = glaziers.colour(np.array(tone) * r.uniform(1 - spread, 1 + spread)), np.zeros(2)


def loaf(k, f, x, y, r, wide=0.115):
    dye(k, CRUST[int(r.integers(3))], r)
    high = wide * r.uniform(0.72, 0.9)
    k.lathe(k.dark, flat(f, x, y, wide), [(wide * 0.98, 0.0), (wide * 0.74, high * 0.80), (0.0, high)], 8)
    return high


def jug(k, f, x, y, r, high, wide):
    dye(k, GLAZE[int(r.integers(4))], r)
    k.lathe(k.dark, flat(f, x, y, wide), [(wide * 0.62, 0.0), (wide, high * 0.38), (wide * 0.52, high * 0.78), (wide * 0.62, high)], 7)


def plate(k, f, x, y, r, wide=0.125):
    """It stands on its edge and leans on the wall."""
    ring = lambda share, d: [f.at(x + wide * share * cos(t), y + wide + wide * share * sin(t), d - 0.03 * share * sin(t)) for t in np.linspace(0, 2 * pi, 11)[:-1]]
    look = f.way(0, 0.25, 1)
    dye(k, PEWTER, r, 0.10)
    k.dark.face(ring(1.0, 0.085), look, [(0, 0)] * 10, tones=[1.0 + 0.35 * sin(t) for t in np.linspace(0, 2 * pi, 11)[:-1]])
    dye(k, np.array(PEWTER) * 0.72, r, 0.05)
    k.dark.face(ring(0.66, 0.088), look, [(0, 0)] * 10, tones=[1.0 - 0.30 * sin(t) for t in np.linspace(0, 2 * pi, 11)[:-1]])


def roll(k, f, x, y, r, long, thick=0.05):
    """A bolt of cloth that lies along the board."""
    dye(k, CLOTHS[int(r.integers(5))], r)
    k.pole(f.at(x - long / 2, y + thick, OUT), f.at(x + long / 2, y + thick, OUT), thick, k.dark.brush, k.dark, 7, 1.0, spread=0.0)


def pile(k, f, x, y, r, n, wide=0.17):
    for i in range(n):
        tone, w, high = CLOTHS[int(r.integers(5))], wide * r.uniform(0.86, 1.0), r.uniform(0.045, 0.062)
        k.plain(k.dark, f, (x - w, x + w), (y, y + high - 0.004), (0.02, OUT + HALF * r.uniform(0.7, 1.0)), glaziers.colour(np.array(tone)), skip="bd", spread=0.12)
        y += high


def cheese(k, f, x, y, r, wide=0.125):
    high = r.uniform(0.085, 0.115)
    dye(k, RIND if r.random() < 0.5 else CHEESE, r)
    k.lathe(k.dark, flat(f, x, y, wide), [(wide, 0.0), (wide * 0.97, high), (0.0, high)], 9)
    return high


def basket(k, f, x, y, r, wide=0.15):
    dye(k, WICKER, r)
    g = flat(f, x, y, wide)
    k.lathe(k.dark, g, [(wide * 0.72, 0.0), (wide, 0.12), (0.0, 0.10)], 8)
    tone = FRUIT[int(r.integers(3))]
    for i, (u, v) in enumerate(((-0.62, 0.115), (-0.22, 0.125), (0.20, 0.120), (0.60, 0.115), (-0.40, 0.185), (0.02, 0.195), (0.42, 0.185))):
        dye(k, tone, r, 0.25)
        half = wide * 0.27
        k.lathe(k.dark, flat(f, x + u * wide, y + v, half), [(half * 0.95, -half * 0.5), (half * 0.80, half * 0.55), (0.0, half * 0.95)], 5)


def candles(k, f, x, y, r, n=5):
    """They hang by their wicks from the board over them, whose underside is at `y`."""
    for i in range(n):
        dye(k, WAX, r, 0.10)
        at, long = x + 0.052 * (i - (n - 1) / 2), r.uniform(0.21, 0.27)
        k.pole(f.at(at, y - 0.05 - long, OUT), f.at(at, y - 0.05, OUT), 0.014, k.dark.brush, k.dark, 4, 0.7, ends=False, spread=0.0)


def bread(k, f, a, b, r):
    for y, rows in ((COUNTER, 2), (SHELF, 1)):
        for row in range(rows):
            n = max(1, int((b - a) / 0.245) - row)
            for i in range(n):
                loaf(k, f, (a + b) / 2 + 0.245 * (i - (n - 1) / 2) + r.uniform(-0.012, 0.012), y + 0.092 * row, r)


def cloth(k, f, a, b, r):
    c, long = (a + b) / 2, min(b - a - 0.10, 1.05)
    for row, n in enumerate((2, 1)):
        for i in range(n):
            roll(k, f, c + (i - (n - 1) / 2) * long / n, COUNTER + 0.098 * row, r, long / n - 0.03)
    n = max(1, int((b - a) / 0.42))
    for i in range(n):
        pile(k, f, c + 0.42 * (i - (n - 1) / 2), SHELF, r, int(r.integers(3, 6)))


def pots(k, f, a, b, r):
    for y, most, step in ((COUNTER, 0.40, 0.25), (SHELF, 0.27, 0.21)):
        x = a + 0.13
        while x < b - 0.10:
            jug(k, f, x, y, r, most * r.uniform(0.62, 1.0), step * r.uniform(0.34, 0.46))
            x += step * r.uniform(0.92, 1.15)


def cheeses(k, f, a, b, r):
    x = a + 0.16
    while x < b - 0.12:
        y = COUNTER
        for _ in range(int(r.integers(1, 4))):
            y += cheese(k, f, x, y, r)
        x += 0.285
    n = max(1, int((b - a) / 0.30))
    for i in range(n):
        x = (a + b) / 2 + 0.30 * (i - (n - 1) / 2)
        cheese(k, f, x, SHELF, r) if i % 2 == 0 else jug(k, f, x, SHELF, r, 0.24, 0.085)


def pewter(k, f, a, b, r):
    n = max(1, int((b - a) / 0.28))
    for i in range(n):
        plate(k, f, (a + b) / 2 + 0.28 * (i - (n - 1) / 2), SHELF, r)
    for i in range(n):
        x = (a + b) / 2 + 0.28 * (i - (n - 1) / 2)
        if i % 3 == 1:
            plate(k, f, x, COUNTER, r, 0.135)
        else:
            dye(k, PEWTER, r)
            high, wide = r.uniform(0.17, 0.30), r.uniform(0.055, 0.075)
            k.lathe(k.dark, flat(f, x, COUNTER, wide), [(wide, 0.0), (wide * 0.82, high * 0.25), (wide * 0.92, high * 0.7), (wide * 0.62, high), (0.0, high * 1.06)], 7)


def fruit(k, f, a, b, r):
    n = max(1, int((b - a) / 0.37))
    for i in range(n):
        basket(k, f, (a + b) / 2 + 0.37 * (i - (n - 1) / 2), COUNTER, r)
    n = max(1, int((b - a) / 0.33))
    for i in range(n):
        x = (a + b) / 2 + 0.33 * (i - (n - 1) / 2)
        loaf(k, f, x, SHELF, r) if i % 2 else jug(k, f, x, SHELF, r, 0.22, 0.08)


def wax(k, f, a, b, r):
    n = max(1, int((b - a) / 0.36))
    for i in range(n):
        x = (a + b) / 2 + 0.36 * (i - (n - 1) / 2)
        # Under the shelf, over what lies on the counter.
        candles(k, f, x, SHELF - 0.045, r)
        pile(k, f, x, COUNTER, r, 1, 0.13) if i % 2 else cheese(k, f, x, COUNTER, r, 0.11)
        jug(k, f, x, SHELF, r, 0.20, 0.075)


KINDS = (bread, cloth, pots, cheeses, pewter, fruit)
# What hangs before the house says what is sold in it.
OF = dict(candles=wax, cakes=wax, pots=pots, pans=pewter, skeins=cloth, badges=pewter, fruit=fruit, food=bread, spices=pots, kegs=pots, lenses=pewter)


def seen(b, first, start, out):
    """Leave out of a mesh what of it, from this corner and this face on, looks to the wall or lies on a board: nobody
    sees that from the street. What looks up one sees from close by."""

    def shows(face):
        high = max(b.n[c][1] for c in face)
        return high >= -0.95 and (high > 0.5 or max(b.n[c] @ out for c in face) > -0.05)

    kept = [face for face in b.i[start:] if shows(face)]
    corners = sorted({c for face in kept for c in face})
    again = {c: first + n for n, c in enumerate(corners)}
    for row in (b.p, b.s, b.n, b.uv, b.c):
        row[first:] = [row[c] for c in corners]
    b.i[start:] = [tuple(again[c] for c in face) for face in kept]


def fill(k, side, u, wide, posts, kind, r, at=None):
    """Lay it all out between the posts of a stall (`stall` in `fronts.py`), or only where its lantern hangs."""
    f, b = side.frame(u, 0, 0), k.dark
    first, start = len(b.p), len(b.i)
    places = np.linspace(-wide / 2, wide / 2, posts)
    for lo, hi in zip(places, places[1:]):
        if at is None or lo < at < hi:
            kind(k, f, lo + 0.09, hi - 0.09, r)
    seen(b, first, start, side.out)
