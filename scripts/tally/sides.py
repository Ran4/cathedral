"""The bare walls beside a front: a few timbers, so that a house does not end where its front does.

A wall that the city built of plaster or stone gets posts at its corners, a beam at every floor and braces that
keep clear of its windows and their shutters. Its gable gets struts, boards along the edges of the roof and, by
the cathedral, a knob. All of it but the boards and the knob under the roof lies within a hand of the wall.
`streets.py` says which walls (`beside`).
"""
import numpy as np

import chapter
from kit import Mason, Side
from square import OLD

# So far from the middle of a window over its half breadth an open shutter reaches, and where the timbers begin.
SHUTTER, FOOT = 0.74, 2.98


def wall(h, edge):
    """Another wall of the house: its plane, how wide it is, and whether it is a gable."""
    p = np.array(h.plan["polygon"], float)
    a, b = p[edge], p[(edge + 1) % 4]
    wide, deep = (float(np.linalg.norm(p[(edge + 1 + k) % 4] - p[(edge + k) % 4])) for k in (0, 1))
    way = (b - a) / wide
    out = np.array((way[1], -way[0]))
    middle = (a + b) / 2
    out = out if out @ (middle - p.mean(0)) > 0 else -out
    x, z = middle - h.street.middle
    side = Side((x, 0, z), (-out[1], 0, out[0]), (out[0], 0, out[1]))
    # The windows count from the first corner of the wall.
    turn = 1.0 if side.along[0] * way[0] + side.along[2] * way[1] > 0 else -1.0
    return side, wide, wide <= deep, lambda along: turn * (along - wide / 2)


def dress(k, h, edge, framer, windows, r, foot=FOOT):
    """The timbers on one wall of the house, from this height up."""
    s, wide, gable, at = wall(h, edge)
    wood = framer(k, Mason(k), True)
    wood.fine = False
    tone, half = OLD * r.uniform(0.40, 0.50) * np.array((0.96, 0.97, 1.0)), wide / 2
    holes = [(at(u), w / 2, y - t / 2, y + t / 2) for u, y, w, t in windows]
    taken = lambda u, lo, hi, room: any(abs(u - v) < e + room and lo < d + 0.25 and hi > c - 0.25 for v, e, c, d in holes)
    # Where only the gable gets timbers a post would end in the middle of the wall.
    for way in (-1, 1) if h.eave - foot > 1.5 else ():
        wood.stud(s, way * (half - 0.10), (foot, h.eave), 0.22, 0.16, tone)
    floors = [y for y in (FOOT + 0.06, *(3.15 * n for n in range(2, h.levels)), h.eave - 0.10) if y > foot]
    for y in floors:
        if not any(c - 0.1 < y < d + 0.1 for _, _, c, d in holes):
            wood.rail(s, (-half, half), y, 0.20, 0.15, tone, 0.0)
    for lo, hi in zip(floors, floors[1:]):
        n = max(1, round(wide / 1.7))
        for i in range(1, n):
            u = -half + wide * i / n
            if not taken(u, lo, hi, SHUTTER):
                wood.stud(s, u, (lo + 0.08, hi - 0.08), 0.16, 0.13, tone)
        for way in (-1, 1):
            a, b = way * (half - 0.2), way * (half - 0.2 - min(1.5, wide * 0.2))
            if not taken((a + b) / 2, lo, hi, abs(a - b) / 2 + 0.1):
                wood.brace(s, (b, lo + 0.1), (a, hi - 0.35), 0.15, 0.12, tone)
    if not gable:
        return
    rise = h.rise
    slope = rise / half
    peak = h.eave + rise
    for t in (0.0, -0.36, 0.36, -0.70, 0.70):
        wood.stud(s, half * t, (h.eave, h.eave + rise * (1 - abs(t)) - 0.04), 0.16, 0.14, tone)
    for way in (-1, 1):
        wood.brace(s, (way * half * 0.64, h.eave + 0.12), (way * 0.08, h.eave + rise * 0.60), 0.15, 0.12, tone)
        # Along the edge of the city's own roof, which goes a little out over the wall.
        e = half + 0.50
        wood.brace(s.moved(0.345), (way * e, h.eave - 0.50 * slope - 0.10), (0.0, peak - 0.08), 0.24, 0.05, tone * 0.9)
    if h.street.carved:
        chapter.knob(k, s.at(0, peak + 0.10, 0.28), tone)
