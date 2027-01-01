"""What the houses have round the cathedral and on the way down to the Tallage (`PRECINCT` in `streets.py`).

Sixteen of them have one great thing that only the one who lives there would have, and the table in features/implemented/vertikalitet/M1E_runt_katedralen.md
says who that is. `Street.across` says which house has what, as for the houses across from the city wall, and where a thing needs the wall for
itself `Street.kept` keeps the windows away from it.

All of it hangs `CLEAR` over the street or lies flat on the wall, so nothing here stops a body. Each thing is drawn by a `form(k, fine)`: once for
one who stands before it, and once plainer, in the painted material alone, for one who sees it from far away.
"""
from math import cos, pi, sin

import numpy as np

import opposite
from backlanes import BRASS, IRON, OCHRE, RUSTY, SOOT, WOAD, part_at
from frame import OLD, Carpenter
from kit import UP, Mason, Side, unit, vec
from opposite import CHALK, HEMP, plain
from westside import keep

# What a piece of old oak of the brush `OLD` looks like, for the painted material.
TIMBER = vec(0.300, 0.208, 0.127)
RED = vec(0.290, 0.050, 0.030)
LIMED = vec(0.315, 0.285, 0.235)
GOLD = vec(0.320, 0.205, 0.045)
WAX = vec(0.320, 0.265, 0.165)
MINT = [vec(0.075, 0.135, 0.050), vec(0.100, 0.165, 0.062), vec(0.058, 0.108, 0.044), vec(0.120, 0.180, 0.080)]
GREEN = vec(0.060, 0.115, 0.050)
PLUM = vec(0.120, 0.045, 0.075)
FELT = vec(0.150, 0.148, 0.145)
HIDE = [vec(0.150, 0.070, 0.032), vec(0.085, 0.045, 0.026), vec(0.205, 0.115, 0.055), vec(0.060, 0.034, 0.024), vec(0.175, 0.085, 0.030), vec(0.110, 0.072, 0.045)]


def made(k, h, form):
    """It as it is, and the plainer one for far away."""
    form(k, True)
    keep(h, lambda k: form(k, False))
    return True


def bar(k, fine, a, b, wide, high, tone, up=UP, ends=True):
    """A piece of wood: of oak near by, and painted like it from far away."""
    if fine:
        k.beam(a, b, wide, high, OLD * tone, up=up, chip=0, ends=ends)
    else:
        k.beam(a, b, wide, high, plain(TIMBER * tone * 0.88), up=up, m=k.dark, chip=0, ends=False, spread=0)


def rod(k, fine, a, b, r, dye, n=6, ends=False):
    """A round piece in a painted colour, with fewer sides far away."""
    k.pole(a, b, r, plain(dye * (1.0 if fine else 0.88)), k.dark, n if fine else 3, 1.0, ends=ends and fine, spread=0)


def flat(k, fine, s, ring, d, dye, lit=0.30, tones=None):
    """A flat painted piece with any corners. Its shade is that of the air before it, for it lies close on something else."""
    k.dark.brush = plain(np.asarray(dye, float) * (1.0 if fine else 0.90))
    k.dark.face([s.at(*q, d) for q in ring], s.out, [(0, 0)] * len(ring), tones=tones, probes=[s.at(*q, d + lit) for q in ring])


def board(k, fine, s, u, y, d, dye, **more):
    flat(k, fine, s, [(u[0], y[0]), (u[1], y[0]), (u[1], y[1]), (u[0], y[1])], d, dye, **more)


def box(k, fine, s, u, y, d, dye, skip="b"):
    k.plain(k.dark, s.frame(), u, y, d, plain(np.asarray(dye, float) * (1.0 if fine else 0.90)), skip=skip, spread=0)


def round_of(c, r, n, turn=0.0):
    return [(c[0] + r * cos(turn + 2 * pi * i / n), c[1] + r * sin(turn + 2 * pi * i / n)) for i in range(n)]


# South of the cathedral.


def wheel(k, h, clear, r, u, big=1.42):
    """Ansel Hobbe is master of the ringers and stone deaf. Nobody knocks at his door: one pulls the rope, and the wheel of an old bell goes round over the
    street. It is red and white by turns, so that he sees from his chair that it moves."""
    s, n = h.side, h.levels - 1
    p = part_at(h, u)
    d, y, off = p.outs[n] + 0.36, p.feet[n] + 1.72, u + big - 0.03
    eye, low = clear + 0.55, 1.15

    def form(k, fine):
        f = s.frame(u, y, d)
        m, at = 20 if fine else 10, lambda q, a, z: f.at(q * cos(a), q * sin(a), z)
        for i in range(m):
            a, b = 2 * pi * i / m, 2 * pi * (i + 1) / m
            way = f.way(cos((a + b) / 2), sin((a + b) / 2), 0)
            k.dark.brush = plain((RED if i % 2 else LIMED) * (1.0 if fine else 0.9))
            inner = big - 0.24
            for z, look in ((0.07, s.out), (-0.07, -s.out)):
                k.dark.quad(at(inner, a, z), at(inner, b, z), at(big, b, z), at(big, a, z), normal=look)
            k.dark.quad(at(big, a, -0.07), at(big, b, -0.07), at(big, b, 0.07), at(big, a, 0.07), normal=way)
            k.dark.quad(at(inner, a, -0.07), at(inner, b, -0.07), at(inner, b, 0.07), at(inner, a, 0.07), normal=-way)
        # The spokes go past the axle on both sides of it, as on the wheel of a bell.
        for a in (0.0, pi / 2):
            for e in (-0.16, 0.16):
                across = f.way(-sin(a), cos(a), 0) * e
                bar(k, fine, at(-big + 0.12, a, 0) + across, at(big - 0.12, a, 0) + across, 0.10, 0.08, 0.95, up=s.out, ends=False)
        for a in (pi / 4, 3 * pi / 4) if fine else ():
            bar(k, fine, at(-big + 0.12, a, -0.02), at(big - 0.12, a, -0.02), 0.07, 0.05, 0.80, up=s.out, ends=False)
        bar(k, fine, s.at(u, y, d - 0.42), s.at(u, y, d + 0.20), 0.26, 0.26, 0.55)
        for way in (-1, 1):
            bar(k, fine, s.at(u + way * 0.10, y - 0.10, d - 0.08), s.at(u + way * 0.62, y - 1.10, d - 0.38), 0.10, 0.10, 0.50)
        # The rope lies over the rim, goes through an eye under the house and in to the wall, and ends where a hand is.
        rope = [at(big + 0.03, a, 0) for a in np.linspace(pi * 0.72, 0, 7 if fine else 4)] + [s.at(off + 0.06, eye, d), s.at(off + 0.10, clear + 0.06, 0.10), s.at(off + 0.10, low, 0.075)]
        for a, b in zip(rope, rope[1:]):
            rod(k, fine, a, b, 0.030, HEMP * 0.95, 5)
        bar(k, fine, s.at(off + 0.06, eye + 0.03, p.outs[1] - 0.1), s.at(off + 0.06, eye + 0.03, d + 0.10), 0.10, 0.12, 0.60)
        if fine:
            for i in range(5):
                rod(k, fine, s.at(off + 0.10, low + 0.17 * i, 0.085), s.at(off + 0.10, low + 0.17 * (i + 1), 0.085), 0.058, (LIMED, RED)[i % 2], 6, ends=True)

    return made(k, h, form)


# How long the woollen grip of a bell rope is.
GRIP = 1.65
SALLIES = [(RED, LIMED), (WOAD * 1.1, OCHRE), (GREEN, LIMED), (OCHRE, RED), (LIMED, WOAD), (PLUM, LIMED), (RED, WOAD), (OCHRE, GREEN)]


def ropes(k, h, clear, r, *groups):
    """Averil Hobbe learns to ring from her father, and has charge of the ropes. Those that got wet hang over a pole on the front until they are dry, each with its
    woollen grip in the colours of its bell. A group is where along the house, how many, and how far apart."""
    s, n = h.side, h.levels - 1
    lines = []
    for u, count, apart in groups:
        p = part_at(h, u)
        y, d = p.feet[n] + 0.30, p.outs[n] + 0.46
        half = apart * (count - 1) / 2
        lines.append((u, half, y, d, [(u - half + apart * i, y - r.uniform(1.15, 1.95), r.uniform(0.8, 1.3)) for i in range(count)]))

    def form(k, fine):
        i = 0
        for u, half, y, d, hung in lines:
            bar(k, fine, s.at(u - half - 0.40, y, d), s.at(u + half + 0.40, y, d), 0.10, 0.10, 0.85)
            for way in (-1, 1):
                bar(k, fine, s.at(u + way * (half + 0.20), y, d + 0.06), s.at(u + way * (half + 0.20), y, d - 0.55), 0.09, 0.11, 0.65)
                bar(k, fine, s.at(u + way * (half + 0.20), y - 0.02, d - 0.05), s.at(u + way * (half + 0.20), y - 0.50, d - 0.45), 0.07, 0.07, 0.60)
            for x, grip, tail in hung:
                one, two = SALLIES[i % len(SALLIES)]
                i += 1
                # Over the pole, and the short end down behind it.
                rod(k, fine, s.at(x, y + 0.07, d + 0.07), s.at(x, grip, d + 0.07), 0.034, HEMP, 5)
                if fine:
                    rod(k, fine, s.at(x, y + 0.07, d + 0.07), s.at(x + 0.03, y + 0.07, d - 0.08), 0.034, HEMP, 5)
                    rod(k, fine, s.at(x + 0.03, y + 0.07, d - 0.08), s.at(x + 0.05, y - 0.85, d - 0.09), 0.034, HEMP, 5)
                # The grip, in rings of wool by turns, and the rest of the rope in a long loop under it.
                f = s.frame(x, grip - GRIP, d + 0.07)
                thick = [0.05, 0.160, 0.190, 0.190, 0.180, 0.150, 0.05]
                steps = range(6) if fine else range(0, 6, 2)
                for j in steps:
                    to = j + 1 if fine else j + 2
                    k.dark.brush = plain((one if (j if fine else j // 2) % 2 == 0 else two) * (1.0 if fine else 0.9))
                    k.lathe(k.dark, f, [(thick[j] if fine else 0.150, GRIP * j / 6), (thick[to] if fine else 0.150, GRIP * to / 6)], n=8 if fine else 4)
                end = grip - GRIP - tail
                for a, b in (((0.0, grip - GRIP + 0.02), (-0.05, end)), ((-0.05, end), (0.04, end - 0.07)), ((0.04, end - 0.07), (0.09, end + 0.30)), ((0.09, end + 0.30), (0.02, grip - GRIP + 0.10))) if fine else (((0.0, grip - GRIP + 0.02), (0.0, end)),):
                    rod(k, fine, s.at(x + a[0], a[1], d + 0.07), s.at(x + b[0], b[1], d + 0.07), 0.034, HEMP, 5)
        return True

    if min(grip - GRIP - tail - 0.10 for *_, hung in lines for _, grip, tail in hung) < clear:
        return False
    return made(k, h, form)


def candles(k, h, clear, r, u, half):
    """Hamel Crake is Provost of the Rite and counts the ends of its candles. They stand in order of length behind a grille on his front, where he sees them from
    his bed, with a lock on it. One is gone, and everybody in the street knows which."""
    s, n = h.side, h.levels - 2
    p = part_at(h, u)
    d, low, high = p.outs[n], p.feet[n] + 0.50, h.eave if n + 1 == h.levels else p.feet[n + 1] - 0.20
    count, tall, deep = 15, high - low - 0.42, 0.40
    gone = 4
    long = [tall * (1.0 - 0.93 * (i / (count - 1)) ** 0.85) for i in range(count)]
    step = (2 * half - 0.30) / count

    def form(k, fine):
        board(k, fine, s, (u - half, u + half), (low, high), d + 0.055, vec(0.030, 0.026, 0.024), lit=0.03)
        bar(k, fine, s.at(u - half - 0.12, low, d + deep / 2), s.at(u + half + 0.12, low, d + deep / 2), deep + 0.06, 0.16, 0.75)
        bar(k, fine, s.at(u - half - 0.12, high, d + deep / 2), s.at(u + half + 0.12, high, d + deep / 2), deep + 0.06, 0.16, 0.65)
        for way in (-1, 1):
            bar(k, fine, s.at(u + way * half, low, d + deep / 2), s.at(u + way * half, high, d + deep / 2), 0.16, deep, 0.70, up=s.out)
            # What carries it.
            bar(k, fine, s.at(u + way * half * 0.7, low - 0.02, d + deep - 0.08), s.at(u + way * half * 0.7, low - 0.48, d - 0.02), 0.12, 0.12, 0.60)
        for i, tip in enumerate(long):
            x = u - half + 0.15 + step * (i + 0.5)
            if i == gone:
                if fine:
                    board(k, fine, s, (x - 0.10, x + 0.10), (low + 0.10, low + 0.30), d + deep - 0.05, CHALK)
                continue
            f, rad = s.frame(x, low + 0.08, d + deep * 0.48), 0.125
            k.dark.brush = plain(WAX * (0.92 + 0.10 * ((i * 7) % 3) / 2) * (1.0 if fine else 0.92))
            if fine:
                # Wax that has run down, and a wick.
                k.lathe(k.dark, f, [(rad + 0.03, 0.0), (rad, 0.10), (rad, tip - 0.06), (rad * 0.75, tip), (0.0, tip - 0.02)], n=8)
                rod(k, fine, f.at(0, tip - 0.03, 0), f.at(0.02, tip + 0.09, 0), 0.012, SOOT, 3)
            else:
                box(k, fine, s, (x - rad, x + rad), (low + 0.08, low + 0.08 + tip), (d + 0.10, d + deep * 0.48 + rad), WAX, skip="bdlr")
        # The grille, and the lock in the middle of it.
        for x in np.linspace(u - half, u + half, 13 if fine else 7)[1:-1]:
            k.beam(s.at(x, low, d + deep), s.at(x, high, d + deep), 0.034, 0.034, plain(IRON * 1.3), up=s.out, m=k.dark, chip=0, ends=False, spread=0)
        for v in (low + (high - low) * 0.34, low + (high - low) * 0.70):
            k.beam(s.at(u - half, v, d + deep + 0.02), s.at(u + half, v, d + deep + 0.02), 0.030, 0.055, plain(IRON * 1.3), m=k.dark, chip=0, ends=False, spread=0)
        v = low + (high - low) * 0.34
        box(k, fine, s, (u + 0.55, u + 1.00), (v - 0.56, v - 0.10), (d + deep + 0.02, d + deep + 0.16), BRASS)
        if fine:
            ring = [s.at(u + 0.775 + 0.14 * cos(a), v - 0.12 + 0.24 * sin(a), d + deep + 0.09) for a in np.linspace(0, pi, 6)]
            for a, b in zip(ring, ring[1:]):
                rod(k, fine, a, b, 0.028, IRON * 1.8, 5)
            board(k, fine, s, (u + 0.745, u + 0.805), (v - 0.44, v - 0.24), d + deep + 0.166, SOOT, lit=0.1)

    return made(k, h, form)


def mint(k, h, clear, r):
    """Aubin Sedge smells of mint and wood smoke, and one need not ask why: it grows in boxes over the whole front, up between the windows, and nobody has seen the
    wall behind it since the year it was planted."""
    s, n = h.side, 1
    zones = []
    for p in h.parts:
        d, foot, head = p.outs[n], p.feet[n], h.eave - 0.30
        panes = sorted((u - w / 2, u + w / 2, f, f + t) for u, f, w, t, *_ in h.panes if p.a < u < p.b and foot < f < head)
        sill = min((f for _, _, f, _ in panes), default=foot + 1) - 0.06
        zones.append((p.a + 0.05, p.b - 0.05, max(foot - 0.30, clear + 0.16), sill, d + 0.30))
        at = p.a + 0.05
        for a, b in [(min(x for x, *_ in g), max(x for _, x, *_ in g)) for g in groups_of(panes)] + [(p.b - 0.05, None)]:
            if a - at > 0.45:
                zones.append((at + 0.06, a - 0.06, sill - 0.1, head + 0.05, d + 0.14))
            at = b if b is not None else at
        # And over the windows, where it has met from both sides.
        top = max((t for *_, t in panes), default=head)
        if head - top > 0.10:
            zones.append((p.a + 0.05, p.b - 0.05, top + 0.05, head + 0.10, d + 0.14))
    grown = []
    for a, b, low, high, d in zones:
        for _ in range(int((b - a) * (high - low) * 24) + 4):
            grown.append((r.uniform(a, b), r.uniform(low, high), d + r.uniform(-0.05, 0.14), r.uniform(0.26, 0.40), r.integers(len(MINT)), r.uniform(0, pi), r.uniform(0.75, 1.25)))

    def form(k, fine):
        for a, b, low, high, d in zones:
            board(k, fine, s, (a + 0.05, b - 0.05), (low + 0.08, high - 0.05), d - 0.07, MINT[2] * (0.45 if fine else 0.85), lit=0.15)
        for p in h.parts:
            a, b, low, high, d = zones[0] if p is h.parts[0] else next(z for z in zones if z[0] > p.a)
            box(k, fine, s, (p.a + 0.10, p.b - 0.10), (p.feet[n] + 0.28, p.feet[n] + 0.52), (p.outs[n] + 0.02, p.outs[n] + 0.34), TIMBER * 0.62, skip="b")
        for u, y, d, size, which, turn, tone in grown if fine else ():
            # A leaf hangs a little, and looks out and up.
            way = unit(s.out * 1.2 + UP * 0.5 + s.along * 0.7 * cos(3 * turn))
            x = unit(np.cross(UP, way)) * cos(turn) + UP * sin(turn)
            x = unit(x - way * (x @ way))
            z, o = np.cross(way, x), s.at(u, y, d)
            k.dark.brush = plain(MINT[which] * tone)
            q = [o - x * size * 0.5, o - z * size * 0.27, o + x * size * 0.5, o + z * size * 0.27]
            k.dark.face(q, way, [(0, 0)] * 4, probes=[e + s.out * 0.22 for e in q])

    return made(k, h, form)


def groups_of(panes, apart=0.5):
    """The windows that stand together."""
    groups = []
    for q in panes:
        if groups and q[0] - groups[-1][-1][1] < apart:
            groups[-1].append(q)
        else:
            groups.append([q])
    return groups


def altar(k, h, clear, r, u, half):
    """Tobin Brant painted altars for fifty years, and the last of them is round his own window, with the wings open. He sits in the middle himself and is not
    finished, he says."""
    s, n = h.side, h.levels - 1
    p = part_at(h, u)
    back = p.outs[n]
    d, low, high = max(back, getattr(p, "front", back)) + 0.10, p.feet[n] + 0.32, h.eave - 0.10
    panes = [(x - w / 2 - 0.09, x + w / 2 + 0.09, f - 0.09, f + t + 0.09) for x, f, w, t, *_ in h.panes if abs(x - u) < half and p.feet[n] < f]
    if not panes:
        print("no window in the middle of the altar")
        return False
    x0, x1, y0, y1 = (e(q[i] for q in panes) for i, e in enumerate((min, max, min, max)))
    wing, ajar = half * 0.96, np.radians(32)

    def form(k, fine):
        # The gold round the window, in four pieces, and the gable over it.
        for a, b, lo, hi in ((u - half, x0, low, high), (x1, u + half, low, high), (x0, x1, low, y0), (x0, x1, y1, high)):
            board(k, fine, s, (a, b), (lo, hi), d, GOLD)
        flat(k, fine, s, [(u - half, high), (u + half, high), (u, high + half * 0.95)], d, GOLD)
        # It stands before the eaves, so the window is at the bottom of a frame, gilded as well.
        for a, b, lo, hi, look in ((x0, x0, y0, y1, s.along), (x1, x1, y0, y1, -s.along), (x0, x1, y0, y0, UP), (x0, x1, y1, y1, -UP)):
            k.dark.brush = plain(GOLD * (0.55 if fine else 0.50))
            q = [s.at(a, lo, back + 0.03), s.at(b, lo if lo == hi else hi, back + 0.03), s.at(b, lo if lo == hi else hi, d), s.at(a, lo, d)]
            k.dark.face(q, look, [(0, 0)] * 4)
        for e, way in ((u - half, -1), (u + half, 1)):
            k.dark.brush = plain(TIMBER * 0.35)
            k.dark.quad(s.at(e, low, back), s.at(e, low, d), s.at(e, high, d), s.at(e, high, back), normal=s.along * way)
        k.dark.quad(s.at(u - half, low, back), s.at(u + half, low, back), s.at(u + half, low, d), s.at(u - half, low, d), normal=-UP)
        if fine:
            # Rays in the gold, pressed with a wheel.
            mid = ((x0 + x1) / 2, (y0 + y1) / 2)
            for a in np.linspace(0, 2 * pi, 24, endpoint=False):
                e, c = vec(cos(a), sin(a), 0), 0.018
                lo, hi = 1.03 * max(0.0, 0.5 * np.hypot(x1 - x0, y1 - y0)), half * 1.02
                q = [(mid[0] + e[0] * t - e[1] * w, mid[1] + e[1] * t + e[0] * w) for t, w in ((lo, -c), (hi, -c), (hi, c), (lo, c))]
                if all(u - half < x < u + half and low < y < high for x, y in q):
                    flat(k, fine, s, q, d + 0.012, GOLD * 0.55)
        for a, b in (((u - half, low), (u + half, low)), ((u - half, low), (u - half, high)), ((u + half, low), (u + half, high)), ((u - half - 0.10, high - 0.03), (u, high + half * 0.95 + 0.05)), ((u + half + 0.10, high - 0.03), (u, high + half * 0.95 + 0.05))):
            bar(k, fine, s.at(*a, d + 0.05), s.at(*b, d + 0.05), 0.16, 0.16, 0.42, up=s.out)
        # The wings. On each is one in a cloak, with a light round the head, who looks to the middle.
        for way, cloak, lining in ((-1, WOAD, LIMED), (1, RED, GREEN)):
            along = s.along * way * cos(ajar) + s.out * sin(ajar)
            out = -s.along * way * sin(ajar) + s.out * cos(ajar)
            g = Side(s.at(u + way * (half + 0.10), 0, d + 0.04), along, out)
            top = high + 0.35
            ring = [(0.0, low), (wing, low), (wing, high - 0.25), (0.0, top)]
            flat(k, fine, g, ring, 0.03, GOLD * 1.0)
            k.dark.brush = plain(RED * 0.5)
            k.dark.face([g.at(*q, -0.03) for q in ring], -out, [(0, 0)] * 4)
            for a, b in zip(ring, ring[1:] + ring[:1]):
                bar(k, fine, g.at(*a, 0), g.at(*b, 0), 0.11, 0.11, 0.42, up=out)
            c, m = wing * 0.52, 10 if fine else 6
            head, face = low + 1.72, (c - 0.06, low + 1.72)
            flat(k, fine, g, round_of((c, head), 0.37, m), 0.045, vec(0.320, 0.270, 0.130))
            flat(k, fine, g, [(c - 0.44, low + 0.10), (c + 0.44, low + 0.10), (c + 0.25, head - 0.24), (c - 0.19, head - 0.24)], 0.052, cloak)
            flat(k, fine, g, [(c - 0.16, low + 0.10), (c + 0.10, low + 0.10), (c + 0.02, head - 0.26), (c - 0.06, head - 0.26)], 0.060, lining)
            flat(k, fine, g, round_of(face, 0.20, m), 0.060, vec(0.300, 0.205, 0.140))
            if fine:
                flat(k, fine, g, [(c - 0.16, head + 0.02), (c + 0.18, head - 0.02), (c + 0.15, head + 0.20), (c - 0.02, head + 0.25)], 0.068, vec(0.085, 0.050, 0.030))

    return made(k, h, form)


def crate(k, h, clear, r, u, wide=2.9, deep=0.98):
    """Segwin Sedge forwards other people's goods. His bay is the crate that one of them came in and was never sent for. It was nailed up upside down, as the cup on
    it shows, and he says that whoever reads it from the sky will see that it is right."""
    s, wood, n = h.side, Carpenter(k, Mason(k)), 1
    p = part_at(h, u)
    d, low, high = p.outs[n], p.feet[n] + 0.12, h.eave - 0.14
    face, out = s.moved(d + deep), d + deep
    w, t, sill = 1.02, 1.12, low + 0.62
    rows = 7
    up = (high - low) / rows
    raw = [r.uniform(0.80, 1.15) for _ in range(rows * 3)]

    def form(k, fine):
        def wall(g, a, b, hole, shades):
            """Broad boards that lie, with gaps between them."""
            for i in range(rows):
                y0, y1 = low + up * i + 0.018, low + up * (i + 1) - 0.018
                spans = [(a, b)] if not hole or y1 < hole[2] + 0.02 or y0 > hole[3] - 0.02 else [(a, hole[0]), (hole[1], b)]
                for e, f in spans:
                    q = [(e, y0), (f, y0), (f, y1), (e, y1)]
                    if fine:
                        k.tint(k.oak, OLD * shades[i], 0.06)
                        k.oak.face([g.at(*c, 0) for c in q], g.out, [(y, x) for x, y in q], probes=[g.at(*c, 0.25) for c in q])
            if not fine:
                for e, f, lo, hi in ((a, hole[0], low, high), (hole[1], b, low, high), (hole[0], hole[1], low, hole[2]), (hole[0], hole[1], hole[3], high)) if hole else ((a, b, low, high),):
                    board(k, fine, g, (e, f), (lo, hi), 0, TIMBER * 1.1)

        a, b = u - wide / 2, u + wide / 2
        # As high as whole boards, so that none is cut for it.
        hole = (u - w / 2 - 0.02, u + w / 2 + 0.02, low + up * 2, low + up * 5.0)
        if fine:
            board(k, fine, s, (a, b), (low, high), out - 0.05, SOOT, lit=0.02) if not hole else None
            for e, f, lo, hi in ((a, hole[0], low, high), (hole[1], b, low, high), (hole[0], hole[1], low, hole[2]), (hole[0], hole[1], hole[3], high)):
                board(k, fine, s, (e, f), (lo, hi), out - 0.05, SOOT, lit=0.02)
        wall(face, a, b, hole, raw)
        for e, way in ((a, -1), (b, 1)):
            wall(Side(s.at(e, 0, d), s.out, s.along * way), 0.0, deep, None, raw[rows:])
        for v, way in ((low, -UP), (high, UP)):
            q = [s.at(a, v, d), s.at(b, v, d), s.at(b, v, out), s.at(a, v, out)]
            k.dark.brush = plain(TIMBER * 0.55)
            k.dark.face(q, way, [(0, 0)] * 4)
        # Posts in the corners, a brace across each end, and the rim.
        for e in (a + 0.09, b - 0.09):
            bar(k, fine, s.at(e, low, out + 0.03), s.at(e, high, out + 0.03), 0.20, 0.07, 1.20, up=s.out)
        for v in (low + 0.09, high - 0.09):
            bar(k, fine, s.at(a, v, out + 0.05), s.at(b, v, out + 0.05), 0.07, 0.20, 1.15)
        for e, way in ((a, -1), (b, 1)):
            x = e + way * 0.03
            bar(k, fine, s.at(x, low + 0.05, out - 0.08), s.at(x, high - 0.05, d + 0.10), 0.16, 0.06, 1.10, up=s.along)
        # It hangs in two ropes that go under it and up to the beams.
        for e in (a + 0.50, b - 0.50):
            line = [s.at(e, high + 0.16, d + 0.02), s.at(e, high + 0.03, out + 0.09), s.at(e, low - 0.05, out + 0.09), s.at(e, low - 0.05, d)]
            for one, two in zip(line, line[1:]):
                rod(k, fine, one, two, 0.040, HEMP * 0.9, 5)
        # An arrow that tells what is up, and a cup, and both stand on their heads.
        black, y = vec(0.030, 0.026, 0.024), (low + high) / 2 + 0.05
        c = a + 0.60 if u < p.mid else b - 0.60
        o = b - 0.55 if u < p.mid else a + 0.55
        for q in ([(-0.24, 0.55), (0.24, 0.55), (0.24, 0.47), (-0.24, 0.47)], [(-0.045, 0.47), (0.045, 0.47), (0.045, 0.14), (-0.045, 0.14)], [(-0.09, 0.14), (0.09, 0.14), (0.27, -0.45), (-0.27, -0.45)]):
            flat(k, fine, s, [(c + x * 0.9, y + v) for x, v in q], out + 0.012, black)
        flat(k, fine, s, [(o - 0.10, y + 0.62), (o + 0.10, y + 0.62), (o + 0.10, y - 0.10), (o - 0.10, y - 0.10)], out + 0.012, RED)
        flat(k, fine, s, [(o - 0.30, y - 0.08), (o + 0.30, y - 0.08), (o, y - 0.58)], out + 0.018, RED)
        if not fine:
            board(k, fine, s, hole[:2], hole[2:], out - 0.02, vec(0.020, 0.024, 0.032))
        return hole

    hole = (u - w / 2, low + up * 2, w, up * 3)
    wood.window(face, u, hole[1] + 0.04, w, hole[3] - 0.08, "lattice", p.oak)
    h.panes.append((u, hole[1] + 0.04, w, hole[3] - 0.08, out - 0.065, deep - 0.15))
    return made(k, h, form)


def sewn(k, h, clear, r, u):
    """The wall of Lise Ashe has come apart from the gable to the door. She kept house for others for fifty years, and did with this what she did with everything
    else: sewed it together, with sail thread. The needle is still in it."""
    s = h.side
    way, y, x, turn = [], h.eave + 0.55, u + 0.22, 1
    foot = min(p.feet[1] for p in h.parts) + 0.34
    while y > foot + 0.25:
        way.append((x, y))
        y -= r.uniform(0.42, 0.66)
        turn = -turn if r.random() < 0.72 else turn
        x = float(np.clip(x + turn * r.uniform(0.16, 0.34), u - 0.42, u + 0.42))
    way.append((x, foot))
    off = lambda x, y: max((p.outs[n] for p in h.parts if p.a <= x <= p.b for n in p.feet if p.feet[n] - 0.02 <= y), default=0.0) + 0.045

    def cut(a, b):
        """A length of it in pieces that each lie on one storey."""
        p = part_at(h, a[0])
        at = sorted({a[1], b[1], *(p.feet[n] + e for n in p.feet for e in (0.0,) if b[1] < p.feet[n] + e < a[1])}, reverse=True)
        on = lambda y: a[0] + (b[0] - a[0]) * (a[1] - y) / (a[1] - b[1])
        return [((on(c), c), (on(e), e)) for c, e in zip(at, at[1:])]

    wide = [0.04 + 0.15 * sin(pi * (i + 0.5) / len(way)) for i in range(len(way) + 1)]
    stitches = []
    long = [0.0]
    for a, b in zip(way, way[1:]):
        long.append(long[-1] + float(np.hypot(b[0] - a[0], b[1] - a[1])))
    at = 0.30
    while at < long[-1] - 0.15:
        i = next(i for i in range(len(way) - 1) if long[i + 1] >= at)
        t = (at - long[i]) / (long[i + 1] - long[i])
        c = vec(way[i][0] + (way[i + 1][0] - way[i][0]) * t, way[i][1] + (way[i + 1][1] - way[i][1]) * t, 0)
        stitches.append((c[0], c[1], r.uniform(0.44, 0.58), r.uniform(-0.10, 0.24)))
        at += r.uniform(0.46, 0.58)

    def form(k, fine):
        for i, (a, b) in enumerate(zip(way, way[1:])):
            for (x0, y0), (x1, y1) in cut(a, b):
                one, two = wide[i], wide[i + 1]
                flat(k, fine, s, [(x0 - one, y0), (x1 - two, y1), (x1 + two, y1), (x0 + one, y0)], off((x0 + x1) / 2, (y0 + y1) / 2), SOOT * 0.8, lit=0.05)
        for x, y, half, lean in stitches[:: 1 if fine else 2]:
            d, big = off(x, y), 1.0 if fine else 1.25
            a, b = (x - half * big, y - lean * 0.5), (x + half * big, y + lean * 0.5)
            line = [s.at(*a, d - 0.05), s.at(a[0] + 0.06, a[1] + 0.01, d + 0.035), s.at(b[0] - 0.06, b[1] - 0.01, d + 0.035), s.at(*b, d - 0.05)]
            for one, two in zip(line, line[1:]) if fine else ((line[1], line[2]),):
                rod(k, fine, one, two, 0.058 if fine else 0.070, RED * 1.15, 6)
        # Where she stopped: the thread hangs down to the eye of a needle as long as an arm.
        x, y = way[-1]
        d = off(x, y) + 0.05
        drop = max(clear + 0.12, y - 1.55)
        eye = s.at(x + 0.50, drop + 1.05, d)
        line = [s.at(x - 0.05, y + 0.20, d - 0.05), s.at(x + 0.16, y + 0.06, d + 0.03), s.at(x + 0.34, y - 0.30, d + 0.05), eye]
        for one, two in zip(line, line[1:]):
            rod(k, fine, one, two, 0.045, RED * 1.15, 5)
        rod(k, fine, eye + UP * 0.10, s.at(x + 0.44, drop + 0.30, d), 0.060, vec(0.300, 0.290, 0.270), 6, ends=True)
        k.pole(s.at(x + 0.44, drop + 0.30, d), s.at(x + 0.41, drop, d), 0.060, plain(vec(0.300, 0.290, 0.270)), k.dark, 5 if fine else 3, 0.1, ends=False, spread=0)

    return made(k, h, form)


def sunburst(k, h, clear, r, u, y, big):
    """Sibbe Pike is sixteen and the most devout of the Tapers. Every lath that the gilders threw away after the great altar she has carried home and nailed up round
    her window, so that it shines as she thinks that the window of a saint does."""
    s = h.side
    p = part_at(h, u)
    d = max(p.top, getattr(p, "front", p.top)) + 0.06
    inner, count = 0.66, 28
    rays = [(2 * pi * (i + 0.5) / count, big * (1.0 if i % 2 else 0.74) * r.uniform(0.95, 1.05), r.uniform(0.85, 1.10)) for i in range(count)]

    def form(k, fine):
        for a, long, tone in rays:
            x, z = s.along * cos(a) + UP * sin(a), -s.along * sin(a) + UP * cos(a)
            o = s.at(u, y, d)
            root, tip, wide = o + x * inner, o + x * long, 0.095
            # A lath with a ridge: one side of it is always lighter than the other.
            ridge = s.out * 0.055
            for e, m in ((1, 1.0), (-1, 0.62)):
                k.dark.brush = plain(GOLD * tone * m * (1.0 if fine else 0.92))
                q = [root + ridge, root + z * wide * 0.45 * e, o + x * (long - 0.20) + z * wide * e, tip, o + x * (long - 0.20) + ridge]
                k.dark.face(q, s.out + z * e * 0.5, [(0, 0)] * 5, probes=[b + s.out * 0.3 for b in q])
            if fine:
                k.dark.brush = plain(TIMBER * 0.5)
                k.dark.face([root - ridge * 0.2, tip, o + x * (long - 0.2) - z * wide, root - z * wide * 0.45], -s.out, [(0, 0)] * 4)
        # The ring that they are nailed to, and the window in it.
        m = 16 if fine else 8
        for one, two in zip(round_of((u, y), 1.0, m), round_of((u, y), 1.0, m)[1:] + round_of((u, y), 1.0, m)[:1]):
            q = lambda c, t: (u + (c[0] - u) * t, y + (c[1] - y) * t)
            flat(k, fine, s, [q(one, 0.56), q(two, 0.56), q(two, 0.72), q(one, 0.72)], d + 0.075, GOLD * 0.80)
        flat(k, fine, s, round_of((u, y), 0.57, m), d + 0.03, vec(0.020, 0.024, 0.032), lit=0.2)
        if fine:
            for a in (0, pi / 2):
                k.beam(s.at(u - 0.56 * cos(a), y - 0.56 * sin(a), d + 0.05), s.at(u + 0.56 * cos(a), y + 0.56 * sin(a), d + 0.05), 0.05, 0.05, plain(TIMBER * 0.5), up=s.out, m=k.dark, chip=0, ends=False, spread=0)
        # Two struts hold it off the gable.
        for way in (-1, 1):
            bar(k, fine, s.at(u + way * 0.50, y - 0.40, d), s.at(u + way * 0.50, y - 0.62, d - 0.42), 0.07, 0.07, 0.6)

    return made(k, h, form)


def badge(k, h, clear, r, u, big=1.45):
    """Gile Pike sells badges that make fun of the pilgrims. The sign of the trade is the best that was ever cast, and the Custody has ordered a curtain before it. One
    sees two webbed feet and a tail, and the rest one may ask for inside."""
    s, n = h.side, h.levels - 1
    p = part_at(h, u)
    d, y = p.outs[n] + 0.16, p.feet[n] + 1.72
    tin = vec(0.200, 0.200, 0.195)
    folds = [r.uniform(0.85, 1.12) for _ in range(12)]

    def form(k, fine):
        m = 24 if fine else 10
        f = s.frame(u, y, d).on(pitch=90)
        g = s.frame(u, y, d)
        k.dark.brush = plain(tin * (1.0 if fine else 0.85))
        # The disc, its rim, and round that a row of shells.
        flat(k, fine, s, round_of((u, y), big - 0.14, m), d + 0.03, tin * 0.62)
        for i in range(m):
            a, b = 2 * pi * i / m, 2 * pi * (i + 1) / m
            at = lambda q, c, z: g.at(q * cos(c), q * sin(c), z)
            k.dark.brush = plain(tin * (1.15 if i % 2 else 0.95))
            k.dark.quad(at(big - 0.17, a, 0.04), at(big - 0.17, b, 0.04), at(big - 0.08, b, 0.12), at(big - 0.08, a, 0.12), normal=s.out * 1.5 - g.way(cos(a), sin(a), 0))
            k.dark.quad(at(big - 0.08, a, 0.12), at(big - 0.08, b, 0.12), at(big, b, 0.0), at(big, a, 0.0), normal=s.out + g.way(cos(a), sin(a), 0))
            k.dark.brush = plain(tin * 0.5)
            k.dark.quad(at(big, a, 0.0), at(big, b, 0.0), at(big, b, -0.14), at(big, a, -0.14), normal=g.way(cos(a), sin(a), 0))
        # What shows of the goose in the mitre: its feet, its tail, and the end of the staff.
        pale = tin * 1.60
        for x in (-0.28, 0.16):
            flat(k, fine, s, [(u + x - 0.045, y - 0.62), (u + x + 0.045, y - 0.62), (u + x + 0.045, y - 0.20), (u + x - 0.045, y - 0.20)], d + 0.07, pale)
            flat(k, fine, s, [(u + x - 0.26, y - 0.90), (u + x - 0.06, y - 0.84), (u + x + 0.08, y - 0.92), (u + x + 0.22, y - 0.82), (u + x + 0.03, y - 0.56), (u + x - 0.03, y - 0.56)], d + 0.07, pale)
        flat(k, fine, s, [(u + 0.52, y - 0.40), (u + 1.00, y - 0.28), (u + 0.92, y - 0.10), (u + 0.98, y + 0.06), (u + 0.52, y + 0.05)], d + 0.07, pale)
        # The curtain on its rod. It is drawn so that the disc is seen on one side and below.
        rodding, a, b, low = y + big + 0.16, u - big - 0.15, u + big * 0.45, y - 0.18
        rod(k, fine, s.at(u - big - 0.45, rodding, d + 0.26), s.at(u + big + 0.45, rodding, d + 0.26), 0.035, IRON * 1.6, 5)
        for x in (u - big - 0.38, u + big + 0.38):
            rod(k, fine, s.at(x, rodding, d + 0.26), s.at(x, rodding, d - 0.16), 0.030, IRON * 1.6, 4)
        m = 12 if fine else 6
        for i in range(m):
            x0, x1 = a + (b - a) * i / m, a + (b - a) * (i + 1) / m
            z0, z1 = (0.20 + 0.10 * (j % 2) for j in (i, i + 1))
            # The hem is not even, for one has pulled at it.
            v0, v1 = (low + 0.10 * sin(1.3 * j * 12 / m) - 0.16 * (j / m) for j in (i, i + 1))
            q = [s.at(x0, v0, d + z0), s.at(x1, v1, d + z1), s.at(x1, rodding, d + 0.26 + (z1 - 0.25) * 0.6), s.at(x0, rodding, d + 0.26 + (z0 - 0.25) * 0.6)]
            dye = PLUM * 1.35 * folds[i] * (1.1 if z1 > z0 else 0.72)
            for e in (1, -1):
                k.dark.brush = plain(dye * (1.0 if fine else 0.9))
                k.dark.face([c + s.out * 0.004 * e for c in q], s.out * e + s.along * (0.4 if z1 < z0 else -0.4) * e, [(0, 0)] * 4, probes=[c + s.out * 0.25 * e for c in q] if e > 0 else None)

    return made(k, h, form)


def boots(k, h, clear, r, u, foot=1):
    """Osanne Rud mends shoes. When the spout of her gutter rusted through she drew the shafts of boots over each other, as many as it took, and the last one still
    has its foot, with a hole at the toe. It has never leaked anywhere else."""
    s = h.side
    p = part_at(h, u)
    top, d = h.eave - 0.56, p.top + 0.50
    low = clear + 0.56
    count = 8
    step = (top - low) / count
    turn = [r.uniform(-0.045, 0.045) for _ in range(count + 1)]

    def form(k, fine):
        n = 9 if fine else 4
        # A gutter of split and hollowed wood along the eaves of this half.
        m = 5 if fine else 3
        ring = [(d + 0.17 * cos(a), top + 0.20 + 0.17 * sin(a)) for a in np.linspace(pi, 2 * pi, m + 1)]
        for (d0, y0), (d1, y1) in zip(ring, ring[1:]):
            look = s.out * ((d0 + d1) / 2 - d) + UP * ((y0 + y1) / 2 - top - 0.20)
            for e in (1, -1):
                k.dark.brush = plain(TIMBER * (0.62 if e > 0 else 0.35))
                k.dark.quad(s.at(p.a - 0.2, y0, d0), s.at(p.b, y0, d0), s.at(p.b, y1, d1), s.at(p.a - 0.2, y1, d1), normal=look * e)
        for i in range(count):
            # Each is pulled up over the one under it, and they are of as many hides as there were feet.
            y1, y0 = top + 0.06 - step * i, top - step * (i + 1) - 0.06
            f = s.frame(u, y0, d)
            f.o = s.at(u + turn[i + 1], y0, d)
            tone = HIDE[i % len(HIDE)]
            a, b = s.at(u + turn[i + 1], y0, d), s.at(u + turn[i], y1, d)
            k.pole(a, b, 0.215, plain(tone * (1.0 if fine else 0.9)), k.dark, n, 0.78, ends=False, spread=0)
            if fine:
                # The cuff, turned down, and the lace.
                k.pole(a + UP * 0.02, a + UP * 0.20, 0.235, plain(tone * 1.35), k.dark, n, 1.0, ends=False, spread=0)
                k.dark.brush = plain(SOOT)
                k.dark.face([a + s.along * 0.21 * cos(c) + s.out * 0.21 * sin(c) for c in np.linspace(0, 2 * pi, n, endpoint=False)], -UP, [(0, 0)] * n)
                for v in (0.34, 0.50, 0.66):
                    if v < step - 0.1:
                        q = a + UP * v + s.out * 0.205
                        k.beam(q - s.along * 0.09 - UP * 0.03, q + s.along * 0.09 + UP * 0.03, 0.03, 0.025, plain(HEMP), m=k.dark, chip=0, ends=False, spread=0)
        # Irons that hold it to each storey.
        for n_ in p.feet:
            y = p.feet[n_] + 1.9 if p.feet[n_] + 1.9 < h.eave else p.feet[n_] + 0.6
            rod(k, fine, s.at(u, y, p.outs[n_] - 0.05), s.at(u, y, d), 0.035, IRON * 1.5, 4)
        # The foot of the last one points along the street, so that what comes out of it falls beside the one who stands there.
        end, way = s.at(u + turn[count], low - 0.06, d), s.along * foot
        sole = end - UP * 0.36
        last = HIDE[(count - 1) % len(HIDE)]
        rings = [(-0.20, 0.13, 0.52), (0.05, 0.19, 0.50), (0.28, 0.17, 0.34), (0.52, 0.18, 0.26), (0.66, 0.15, 0.20)]
        for (x0, w0, h0), (x1, w1, h1) in zip(rings, rings[1:]):
            q = lambda x, w, v, e: sole + way * x + s.out * w * e + UP * v
            for look, c in ((UP, [(x0, w0 * 0.6, h0, -1), (x0, w0 * 0.6, h0, 1), (x1, w1 * 0.6, h1, 1), (x1, w1 * 0.6, h1, -1)]), (s.out + UP * 0.3, [(x0, w0, 0, 1), (x1, w1, 0, 1), (x1, w1 * 0.6, h1, 1), (x0, w0 * 0.6, h0, 1)]),
                            (-s.out + UP * 0.3, [(x0, w0, 0, -1), (x1, w1, 0, -1), (x1, w1 * 0.6, h1, -1), (x0, w0 * 0.6, h0, -1)]), (-UP, [(x0, w0, 0, -1), (x0, w0, 0, 1), (x1, w1, 0, 1), (x1, w1, 0, -1)])):
                k.dark.brush = plain(last * (1.1 if look[1] > -0.5 else 0.5))
                k.dark.face([q(*e) for e in c], look, [(0, 0)] * 4)
        x, w, v = rings[-1]
        k.dark.brush = plain(SOOT)
        k.dark.face([sole + way * x + s.out * w * e * m + UP * t for e, m, t in ((-1, 1, 0), (1, 1, 0), (1, 0.6, v), (-1, 0.6, v))], way, [(0, 0)] * 4)
        if fine:
            x, w, v = rings[0]
            k.dark.brush = plain(last * 0.8)
            k.dark.face([sole + way * x + s.out * w * e * m + UP * t for e, m, t in ((-1, 1, 0), (1, 1, 0), (1, 0.6, v), (-1, 0.6, v))], -way, [(0, 0)] * 4)
            k.beam(sole + way * -0.24 - UP * 0.03, sole + way * 0.70 - UP * 0.03, 0.36, 0.06, plain(HIDE[2] * 1.3), m=k.dark, chip=0, spread=0)
            k.beam(sole + way * -0.22 - UP * 0.09, sole + way * 0.02 - UP * 0.09, 0.30, 0.08, plain(HIDE[3]), m=k.dark, chip=0, spread=0)

    return made(k, h, form)


# North of the cathedral.


def around(span, holes, least=0.06):
    """What is left of a piece of wall when its windows are cut out: (a, b, low, high)."""
    a, b, low, high = span
    cuts = sorted({low, high, *(min(high, max(low, e)) for _, _, f, t in holes for e in (f, t))})
    pieces = []
    for lo, hi in zip(cuts, cuts[1:]):
        if hi - lo < least:
            continue
        at = a
        for x0, x1, *_ in sorted(q for q in holes if q[2] < (lo + hi) / 2 < q[3]):
            if x0 - at > least:
                pieces.append((at, min(x0, b), lo, hi))
            at = max(at, x1)
        if b - at > least:
            pieces.append((at, b, lo, hi))
    return pieces


def coat(k, h, clear, r):
    """Sible Mott is clerk of the Custody, always cold and always in grey. The house has got a coat as well, of the same felt, with lapels up to the gable, a row
    of buttons and a flap over every window. It is buttoned as far as it goes, like its clerk."""
    s, p, mid = h.side, h.parts[0], 0.0
    tail, flaps, buttons, spans, lie = 0.66, [], [], [], 0.19
    for n in sorted(p.feet):
        foot, head = p.feet[n], p.feet.get(n + 1, h.eave - 0.16)
        holes = [(u - w / 2 - 0.02, u + w / 2 + 0.02, f - 0.02, f + t + 0.02) for u, f, w, t, *_ in h.panes if foot < f < head]
        spans.append((n, foot - (tail if n == min(p.feet) else 0.16), head + (0.10 if n + 1 in p.feet else 0.0), holes))
        for g in groups_of(sorted(holes)):
            flaps.append((min(q[0] for q in g) - 0.14, max(q[1] for q in g) + 0.14, max(q[3] for q in g) + 0.04, p.outs[n] + lie))
    neck = h.eave - 1.45
    for v in np.arange(neck - 0.35, min(p.feet.values()) - tail + 0.35, -0.98):
        buttons.append((v, max(p.outs[n] for n in p.feet if n == min(p.feet) or p.feet[n] - 0.2 < v) + lie))
    cuts = np.linspace(p.a - 0.06, p.b + 0.06, 1 + round(p.wide / 0.45))

    def form(k, fine):
        for n, low, high, holes in spans:
            d = p.outs[n] + lie
            for a, b, lo, hi in around((p.a - 0.06, p.b + 0.06, low, high), holes):
                # Long folds, the same ones from the collar to the hem, so that one sees that it is cloth and no wall.
                ends = [a, *(x for x in cuts if a + 0.02 < x < b - 0.02), b] if fine else [a, b]
                for x0, x1 in zip(ends, ends[1:]):
                    tone = 1.0 + 0.10 * sin(2.3 * np.searchsorted(cuts, (x0 + x1) / 2)) if fine else 1.0
                    q = [(x0, lo), (x1, lo), (x1, hi), (x0, hi)]
                    flat(k, fine, s, q, d, FELT * tone, tones=[1.14, 0.88, 0.88, 1.14] if fine else None)
            # The cloth is thick where it has been cut for a window.
            for a, b, f, t in holes if fine else ():
                k.dark.brush = plain(FELT * 0.42)
                for q, look in (([(a, f), (a, t)], s.along), ([(b, f), (b, t)], -s.along), ([(a, f), (b, f)], UP), ([(a, t), (b, t)], -UP)):
                    k.dark.quad(s.at(*q[0], d - lie + 0.02), s.at(*q[1], d - lie + 0.02), s.at(*q[1], d), s.at(*q[0], d), normal=look)
            # It goes round the corners of the house, and has a hem.
            for e, way in ((p.a - 0.06, -1), (p.b + 0.06, 1)):
                k.dark.brush = plain(FELT * 0.80)
                k.dark.quad(s.at(e, low, d - 0.75), s.at(e, low, d), s.at(e, high, d), s.at(e, high, d - 0.75), normal=s.along * way)
            k.dark.brush = plain(FELT * 0.35)
            k.dark.quad(s.at(p.a - 0.06, low, d - 0.30), s.at(p.b + 0.06, low, d - 0.30), s.at(p.b + 0.06, low, d), s.at(p.a - 0.06, low, d), normal=-UP)
            if n == min(p.feet):
                board(k, fine, s, (p.a - 0.06, p.b + 0.06), (low, low + 0.16), d + 0.012, FELT * 0.62)
            # The side that lies over the other.
            board(k, fine, s, (mid + 0.42, mid + 0.48), (low, min(high, neck + 0.5)), d + 0.012, FELT * 0.35)
        for a, b, v, d in flaps:
            box(k, fine, s, (a, b), (v - 0.10, v + 0.28), (d + 0.01, d + 0.09), FELT * 0.70)
        for v, d in buttons:
            if fine:
                k.dark.brush = plain(vec(0.300, 0.260, 0.190))
                k.lathe(k.dark, s.frame(mid, v, d).on(pitch=90), [(0.25, 0.0), (0.25, 0.06), (0.19, 0.08), (0.17, 0.05), (0.0, 0.05)], n=10)
                for x, z in ((-0.06, -0.06), (0.06, 0.06), (-0.06, 0.06), (0.06, -0.06)):
                    board(k, fine, s, (mid + x - 0.022, mid + x + 0.022), (v + z - 0.022, v + z + 0.022), d + 0.058, SOOT, lit=0.1)
            else:
                flat(k, fine, s, round_of((mid, v), 0.25, 6), d + 0.07, vec(0.300, 0.260, 0.190))
        # It is open at the neck, and there is something white under it. The lapels go up before the gable.
        top = max(p.outs.values())
        d = max(p.top, getattr(p, "front", p.top)) + 0.10
        flat(k, fine, s, [(mid, neck), (mid + 1.02, h.eave - 0.06), (mid - 1.02, h.eave - 0.06)], top + lie + 0.014, LIMED * 1.05)
        for way in (-1, 1):
            lapel = [(0.02, -1.45, 0), (1.00, 0.0, 1), (1.62, 1.30, 1), (2.55, 0.95, 1), (2.30, 0.10, 1), (1.72, 0.01, 1), (1.80, -0.34, 0.6)]
            at = lambda q, e: s.at(mid + way * q[0], h.eave + q[1], (top + lie + 0.03) * (1 - q[2]) + d * q[2] + e)
            for look, e, dye in ((s.out, 0.06, FELT * 0.66), (-s.out, -0.01, FELT * 1.2)):
                k.dark.brush = plain(dye)
                # In two pieces, for it is not hollow-cornered then.
                for ring in ((0, 1, 5, 6), (1, 2, 3, 4, 5)):
                    q = [at(lapel[i], e) for i in ring]
                    k.dark.face(q, look, [(0, 0)] * len(q), probes=[c + look * 0.25 for c in q])
            c = np.mean([q[:2] for q in lapel], 0)
            for one, two in zip(lapel, lapel[1:] + lapel[:1]) if fine else ():
                k.dark.brush = plain(FELT * 0.42)
                k.dark.quad(at(one, 0.06), at(two, 0.06), at(two, -0.01), at(one, -0.01), normal=s.along * way * ((one[0] + two[0]) / 2 - c[0]) + UP * ((one[1] + two[1]) / 2 - c[1]))

    return made(k, h, form)


def petitions(k, h, clear, r, u, half=1.25, deep=0.85):
    """Havise Dorn is Praelucent, and has the finest bay near the cathedral: white, two storeys high, and with a point of gold. Those who want something of her tie what
    they want to its lattice, and she lets it hang there until the rain has answered."""
    s, p = h.side, part_at(h, u)
    n = min(p.feet) if min(p.feet) > 1 else 2
    low, high, d = p.feet[n] + 0.10, h.eave - 0.10, p.outs[h.levels - 1]
    out = d + deep
    mid = (low + high) / 2
    sash = [(low + 1.00, mid - 0.34 - low - 1.00 + 0.30), (mid + 0.62, high - 0.42 - mid - 0.62)]
    wide = half * 0.62
    # Five sides of eight.
    ring = [(-half, d - 0.05), (-half, d + deep * 0.34), (-wide, out), (wide, out), (half, d + deep * 0.34), (half, d - 0.05)]
    slips = []
    for f, t in sash:
        for _ in range(26):
            side, x, y = int(r.choice(4, p=(0.16, 0.34, 0.34, 0.16))), r.uniform(0.04, 0.96), r.uniform(f - 0.25, f + t + 0.05)
            if side == 2 and abs(x - 0.5) < 0.16 and -0.14 < y - f - t / 2 < 0.66:
                # She can see out in the middle.
                x = 0.5 + (0.24 if x > 0.5 else -0.24)
            slips.append((side, x, y, r.uniform(0.15, 0.22), r.uniform(0.30, 0.48), r.uniform(-16, 16), r.uniform(0.82, 1.05), r.random() < 0.16))

    def form(k, fine):
        at = lambda q, y, big=1.0: s.at(u + q[0] * big, y, d + (q[1] - d) * big)
        white = LIMED * 1.05
        for i, (a, b) in enumerate(zip(ring, ring[1:])):
            look = unit(np.cross(at(b, 0) - at(a, 0), UP))
            look = look if look @ (at(a, 0) + at(b, 0) - 2 * s.at(u, 0, d)) > 0 else -look
            front = i == 2
            side = float(np.linalg.norm(at(b, 0) - at(a, 0)))
            # Whole below, between the two windows and above them.
            for lo, hi in ((low, sash[0][0]), (sash[0][0] + sash[0][1], sash[1][0]), (sash[1][0] + sash[1][1], high)):
                k.dark.brush = plain(white * (1.0 if fine else 0.9) * (1.0 if front else 0.92))
                k.dark.quad(at(a, lo), at(b, lo), at(b, hi), at(a, hi), normal=look)
                if fine and side > 0.5 and hi - lo > 0.5:
                    # A gilded panel in each.
                    e = lambda t, y: at(a, y) + (at(b, y) - at(a, y)) * t + look * 0.012
                    k.dark.brush = plain(GOLD * 0.85)
                    k.dark.face([e(0.16, lo + 0.14), e(0.84, lo + 0.14), e(0.84, lo + 0.19), e(0.16, lo + 0.19)], look, [(0, 0)] * 4)
                    k.dark.face([e(0.16, hi - 0.19), e(0.84, hi - 0.19), e(0.84, hi - 0.14), e(0.16, hi - 0.14)], look, [(0, 0)] * 4)
            for f, t in sash:
                if not front or not fine:
                    # The game glazes what looks to the street alone.
                    k.dark.brush = plain(vec(0.022, 0.026, 0.034) if not fine else vec(0.040, 0.044, 0.050))
                    g = look * -0.03 if fine else look * 0.0
                    k.dark.quad(at(a, f) + g, at(b, f) + g, at(b, f + t) + g, at(a, f + t) + g, normal=look)
                if fine and front:
                    # Nothing goes across the very middle, where the game asks whether one sees the glass.
                    for j in (1, 2):
                        k.beam(s.at(u - wide + 2 * wide * j / 3, f, out - 0.02), s.at(u - wide + 2 * wide * j / 3, f + t, out - 0.02), 0.05, 0.05, plain(white), up=look, m=k.dark, chip=0, ends=False, spread=0)
                    for j in (0.0, 0.36, 1.0):
                        k.beam(s.at(u - wide, f + t * j, out - 0.02), s.at(u + wide, f + t * j, out - 0.02), 0.05, 0.05, plain(white), m=k.dark, chip=0, ends=False, spread=0)
                if fine and not front and side > 0.5:
                    for j in (1, 2):
                        e = at(a, 0) + (at(b, 0) - at(a, 0)) * j / 3
                        k.beam(e + UP * f, e + UP * (f + t), 0.05, 0.05, plain(white), up=look, m=k.dark, chip=0, ends=False, spread=0)
                    k.beam(at(a, f + t * 0.5), at(b, f + t * 0.5), 0.05, 0.05, plain(white), m=k.dark, chip=0, ends=False, spread=0)
            for y, high_ in ((low + 0.03, 0.16), (mid, 0.22), (high - 0.03, 0.18)):
                k.beam(at(a, y, 1.03), at(b, y, 1.03), 0.16, high_, plain(GOLD if y == mid else white * 0.95), m=k.dark, chip=0, ends=False, spread=0)
        for q in ring[1:-1]:
            k.beam(at(q, low), at(q, high), 0.11, 0.11, plain(white), up=s.out, m=k.dark, chip=0, ends=False, spread=0)
        # What carries it, drawn in to a gilded knob.
        for a, b in zip(ring, ring[1:]):
            look = unit(np.cross(at(b, 0) - at(a, 0), UP))
            look = look if look @ (at(a, 0) + at(b, 0) - 2 * s.at(u, 0, d)) > 0 else -look
            drop = min(0.95, low - clear - 0.20)
            k.dark.brush = plain(white * 0.72)
            k.dark.quad(at(a, low - 0.04), at(b, low - 0.04), at(b, low - drop, 0.20), at(a, low - drop, 0.20), normal=look - UP * 0.8)
            # The roof over it, in strips of lead and gold by turns, to a point.
            k.dark.brush = plain(GOLD * (1.0 if fine else 0.9))
            tip = s.at(u, high + 2.30, d + deep * 0.30)
            k.dark.face([at(a, high + 0.05, 1.10), at(b, high + 0.05, 1.10), tip], look + UP * 0.5, [(0, 0)] * 3)
        drop = min(0.95, low - clear - 0.20)
        k.dark.brush = plain(GOLD)
        k.lathe(k.dark, s.frame(u, low - drop - 0.14, d + deep * 0.10), [(0.0, 0.0), (0.16, 0.10), (0.10, 0.20)], n=8 if fine else 4)
        k.lathe(k.dark, s.frame(u, high + 2.20, d + deep * 0.30), [(0.05, 0.0), (0.05, 0.16), (0.15, 0.28), (0.15, 0.36), (0.0, 0.50)], n=8 if fine else 4)
        for side, t, y, w, t2, lean, tone, sealed in slips if fine else slips[::3]:
            a, b = at(ring[side if side < 2 else side], 0), at(ring[side + 1], 0)
            if side == 0 or side == 3:
                a, b = at(ring[1 if side == 0 else 3], 0), at(ring[2 if side == 0 else 4], 0)
            look = unit(np.cross(b - a, UP))
            look = look if look @ (a + b - 2 * s.at(u, 0, d)) > 0 else -look
            along, big = unit(b - a), 1.0 if fine else 1.6
            o = a + (b - a) * t + UP * y + look * 0.085
            e = along * cos(np.radians(lean)) + UP * sin(np.radians(lean))
            down = -np.cross(look, e)
            down = down if down[1] < 0 else -down
            q = [o - e * w / 2 * big, o + e * w / 2 * big, o + e * w / 2 * big + down * t2 * big + look * 0.05, o - e * w / 2 * big + down * t2 * big + look * 0.05]
            k.dark.brush = plain(vec(0.320, 0.275, 0.195) * tone)
            k.dark.face(q, look, [(0, 0)] * 4, probes=[c + look * 0.25 for c in q])
            if fine and sealed:
                k.dark.brush = plain(RED)
                c = o + down * t2 * 0.72 + look * 0.045
                k.dark.face([c + e * 0.045 * cos(z) + down * 0.045 * sin(z) for z in np.linspace(0, 2 * pi, 6, endpoint=False)], look, [(0, 0)] * 6, probes=[c + look * 0.25] * 6)

    for f, t in sash:
        h.panes.append((u, f + 0.02, 2 * wide - 0.14, t - 0.04, out - 0.065, deep - 0.20))
    return made(k, h, form)


# Behind the choir.


def dark_boards(k, wood, h, p, y, n, out, r):
    """A storey of boards as dark as a slate, with its windows in twos."""
    foot, head = y
    face, lie = h.side.moved(out), opposite.windows_of(p, foot, min(1.05, head - foot - 1.15), min(0.85, max(0.55, head - foot - 1.75)))
    windows = [w for w in lie if h.free((w[0] - w[2] / 2, w[0] + w[2] / 2), (w[1], w[1] + w[3]))]
    holes = [(u - w / 2, u + w / 2, f, f + t) for u, f, w, t, _ in windows]
    wood.boards(face, (p.a, p.b), (foot - 0.12, head), holes, OLD * 0.36)
    for u, f, w, t, kind in windows:
        wood.window(face, u, f, w, t, kind, p.oak)
    h.panes += [(u, f, w, t, out - 0.065, out - 0.065 - 0.15) for u, f, w, t, _ in windows]
    h.blackened = getattr(h, "blackened", []) + [(p, n, foot, head, out, holes)]
    return holes


def arrows(k, h, clear, r, *ways):
    """Ede Rud is five and goes errands for the kitchen of the chapter. The older ones have hidden the cup again, and have drawn where it is, and each says another way. It
    hangs from the gable, where nobody that high ever looks. An arrow is where its middle is, how long, and its turn in degrees."""
    s, p = h.side, h.parts[0]
    off = lambda y: max((p.outs[n] for n in p.feet if p.feet[n] - 0.05 <= y), default=0.0) + 0.055

    def form(k, fine):
        for p_, n, foot, head, out, holes in getattr(h, "blackened", ()) if not fine else ():
            for a, b, lo, hi in around((p_.a, p_.b, foot, head), holes):
                board(k, fine, s, (a, b), (lo, hi), out + 0.035, TIMBER * 0.36)
        for u, y, long, turn in ways:
            a = np.radians(turn)
            e = lambda x, v: (u + x * cos(a) - v * sin(a), y + x * sin(a) + v * cos(a))
            c, d = 0.115, off(y)
            chalk = CHALK * 0.80
            shaft = [(-long / 2, -c), (long / 2 - 0.10, -c), (long / 2 - 0.10, c), (-long / 2, c)]
            for q in (shaft, [(long / 2 - 0.80, 0.62), (long / 2 - 0.64, 0.76), (long / 2 + 0.06, 0.02), (long / 2 - 0.10, -0.06)], [(long / 2 - 0.80, -0.62), (long / 2 - 0.64, -0.76), (long / 2 + 0.06, -0.02), (long / 2 - 0.10, 0.06)]):
                flat(k, fine, s, [e(*c_) for c_ in q], d, chalk, tones=[0.9, 1.05, 0.85, 1.1] if fine else None)
        # The cup: red, on a cord from the ridge.
        top, d = h.eave + 1.30, max(p.top, getattr(p, "front", p.top)) + 0.34
        u = p.mid + 0.55
        bar(k, fine, s.at(u, top + 0.75, p.top - 0.1), s.at(u, top + 0.75, d + 0.10), 0.10, 0.12, 0.6)
        rod(k, fine, s.at(u, top + 0.72, d), s.at(u, top + 0.16, d), 0.018, HEMP, 4)
        k.dark.brush = plain(RED * 1.1)
        f = s.frame(u - 0.04, top - 0.30, d).on(roll=24)
        k.lathe(k.dark, f, [(0.0, 0.0), (0.15, 0.0), (0.19, 0.20), (0.21, 0.44), (0.17, 0.44), (0.0, 0.10)], n=10 if fine else 5)
        if fine:
            ear = [f.at(0.19 + 0.15 * sin(a), 0.12 + 0.24 * a / pi, 0) for a in np.linspace(0, pi, 5)]
            for a, b in zip(ear, ear[1:]):
                rod(k, fine, a, b, 0.026, RED * 0.9, 5)

    return made(k, h, form)


# Down towards the Tallage.


def shoe_hammer(k, fine, s, at, swing, tone, sole, deep=0.26):
    """A hammer as the fulling mills have them: a beam, and under it a foot as long as a child. `at` is where it hangs, `swing` how far it is turned."""
    u, y, d, long = at
    a = np.radians(swing)
    g = Side(s.at(u, y, d), s.along * cos(a) + UP * sin(a), s.out)
    down = -(UP * cos(a) - s.along * sin(a))
    e = lambda x, v, z=0.0: g.o + g.along * x + down * v + s.out * z
    bar(k, fine, e(0, -0.25), e(0, long - 0.35), 0.24, 0.20, tone, up=s.out)
    heel, toe, top = -0.55, 1.25, long - 0.80
    ring = [(heel, long), (toe - 0.20, long), (toe, long - 0.17), (toe - 0.07, long - 0.36), (0.50, top + 0.16), (0.28, top), (heel + 0.06, top), (heel - 0.02, top + 0.22)]
    for z, look in ((deep, s.out), (-deep, -s.out)):
        if fine:
            k.tint(k.oak, OLD * tone, 0.04)
            k.oak.face([e(x, v, z) for x, v in ring], look, [(x, v) for x, v in ring])
        else:
            k.dark.brush = plain(TIMBER * tone * 0.88)
            k.dark.face([e(x, v, z) for x, v in ring], look, [(0, 0)] * len(ring))
    mid = np.mean(ring, 0)
    for (x0, v0), (x1, v1) in zip(ring, ring[1:] + ring[:1]):
        look = g.along * (v0 - v1) * -1 + down * (x0 - x1)
        look = look if look @ (g.along * ((x0 + x1) / 2 - mid[0]) + down * ((v0 + v1) / 2 - mid[1])) > 0 else -look
        m, brush = (k.oak, OLD * tone * 0.85) if fine else (k.dark, plain(TIMBER * tone * 0.75))
        m.brush = brush
        m.quad(e(x0, v0, -deep), e(x1, v1, -deep), e(x1, v1, deep), e(x0, v0, deep), normal=look)
    # The sole, and on the worn one a hole.
    k.beam(e(heel - 0.03, long + 0.05), e(toe - 0.12, long + 0.05), 2 * deep + 0.06, 0.17, plain(sole), up=-down, m=k.dark, chip=0, spread=0)


def hammers(k, h, clear, r, u):
    """Sibbe Rud is a fuller and a widow, and one of her own shoes has got a new wooden sole. The two hammers over the lane are from the mill where she and her husband
    trod, and when hers was worn through she gave it one too."""
    s, n = h.side, h.levels - 1
    p = part_at(h, u)
    y, d, long = p.feet[n] - 0.45, p.outs[n] + 0.52, 3.15

    def form(k, fine):
        for way in (-1, 1):
            bar(k, fine, s.at(u + way * 1.30, y + 0.05, d + 0.42), s.at(u + way * 1.30, y + 0.05, p.outs[n - 1] - 0.1), 0.18, 0.22, 0.60)
            bar(k, fine, s.at(u + way * 1.30, y - 0.02, d + 0.25), s.at(u + way * 1.30, y - 0.95, p.outs[n - 1]), 0.13, 0.13, 0.55)
        bar(k, fine, s.at(u - 1.55, y + 0.05, d), s.at(u + 1.55, y + 0.05, d), 0.20, 0.20, 0.70)
        # One hangs straight down, and the other is lifted as if it were about to fall.
        shoe_hammer(k, fine, s, (u - 0.72, y, d + 0.02, long), 0, 0.34, TIMBER * 0.35)
        shoe_hammer(k, fine, s, (u + 0.48, y, d + 0.06, long - 0.25), 27, 0.42, vec(0.320, 0.250, 0.150))

    if y - long - 0.15 < clear:
        return False
    return made(k, h, form)


def fire_hooks(k, h, clear, r, u):
    """Dunstan Hook has charge of what the ward has against fire. All of it hangs on a red board where he can count it from the bench across the way: the ladder, two hooks and the
    place for the third, which is painted there because he never puts it down."""
    s, n = h.side, h.levels - 1
    p = part_at(h, u)
    low, high, half = p.feet[n - 1] + 0.30, h.eave - 0.22, 1.50
    d = p.outs[n] + 0.14

    def hook(k, fine, x, dye, flat_=None):
        """A pole with a spike, and a hook beside it, or only its shape in paint."""
        y0, y1 = low + 0.10, high - 0.45
        if flat_:
            board(k, fine, s, (x - 0.06, x + 0.06), (p.feet[n] + 0.10, y1), flat_, dye)
            flat(k, fine, s, [(x - 0.06, y1), (x + 0.06, y1), (x, y1 + 0.38)], flat_, dye)
            flat(k, fine, s, [(x + 0.06, y1 - 0.12), (x + 0.40, y1 - 0.10), (x + 0.30, y1 - 0.22), (x + 0.06, y1 - 0.24)], flat_, dye)
            flat(k, fine, s, [(x + 0.40, y1 - 0.10), (x + 0.42, y1 - 0.48), (x + 0.32, y1 - 0.46), (x + 0.30, y1 - 0.22)], flat_, dye)
            return
        bar(k, fine, s.at(x, y0, d + 0.06), s.at(x, y1, d + 0.06), 0.12, 0.12, 1.05, up=s.out)
        k.pole(s.at(x, y1 - 0.05, d + 0.06), s.at(x, y1 + 0.42, d + 0.06), 0.080, plain(dye), k.dark, 5 if fine else 3, 0.1, ends=False, spread=0)
        bend = [(x, y1 - 0.02), (x + 0.28, y1 + 0.02), (x + 0.40, y1 - 0.14), (x + 0.36, y1 - 0.46)]
        for a, b in zip(bend, bend[1:]):
            rod(k, fine, s.at(*a, d + 0.06), s.at(*b, d + 0.06), 0.060, dye, 5)

    def form(k, fine):
        for m in (n - 1, n):
            foot, head = (low, p.feet[n] - 0.02) if m == n - 1 else (p.feet[n] + 0.06, high)
            e = p.outs[m] + 0.06
            board(k, fine, s, (u - half, u + half), (foot, head), e, RED * 0.72)
            if fine:
                for x in np.linspace(u - half, u + half, 9)[1:-1]:
                    board(k, fine, s, (x - 0.012, x + 0.012), (foot, head), e + 0.006, RED * 0.30)
            for v in (foot + 0.07, head - 0.07):
                bar(k, fine, s.at(u - half - 0.05, v, e + 0.03), s.at(u + half + 0.05, v, e + 0.03), 0.07, 0.14, 0.55)
        # The ladder, as long as the board is high.
        x, wide = u - 0.62, 0.30
        for way in (-1, 1):
            bar(k, fine, s.at(x + way * wide, low + 0.05, d + 0.06), s.at(x + way * wide * 0.85, high + 0.10, d + 0.06), 0.085, 0.085, 1.25, up=s.out)
        for v in np.arange(low + 0.30, high - 0.05, 0.36 if fine else 0.72):
            rod(k, fine, s.at(x - wide, v, d + 0.06), s.at(x + wide, v, d + 0.06), 0.032, TIMBER * 1.3, 5)
        hook(k, fine, u + 0.10, IRON * 3.0)
        hook(k, fine, u - 1.28, IRON * 3.0)
        hook(k, fine, u + 0.82, LIMED, p.outs[n] + 0.075)
        # Pegs for them under the eaves and on the beam.
        for v in (p.feet[n] + 0.55, high - 0.80):
            bar(k, fine, s.at(u - half + 0.05, v, d + 0.14), s.at(u + 0.35, v, d + 0.14), 0.06, 0.09, 0.50)

    return made(k, h, form)


def stuck(k, h, clear, r, u, y, far):
    """A bale that was let down into the lane twelve years ago and did not come out at the bottom. Two houses quarrel about whose it is, and as long as they do it
    holds them apart. `far` is where the wall of the other begins."""
    s = h.side
    p = part_at(h, u)
    n = max(m for m in p.feet if p.feet[m] <= y)
    near = p.outs[n] - 0.05
    mid, half, wide = (near + far) / 2, (far - near) / 2, 0.92
    sag = [(-0.95, 0.30), (-0.80, 0.52), (-0.30, 0.70), (0.30, 0.72), (0.82, 0.55), (0.96, 0.28)]
    cloth = vec(0.235, 0.170, 0.095)

    def form(k, fine):
        # A box that has been squeezed: it swells where no wall holds it, and hangs in the middle.
        m, rows = (7, 10) if fine else (3, 6)
        at = lambda i, j: (lambda t, a: s.at(u + wide * cos(a) * abs(cos(a)) ** -0.45 * (1 + 0.12 * sin(pi * t)), y - 0.24 * sin(pi * t) + 0.66 * sin(a) * abs(sin(a)) ** -0.45 * (1 + 0.14 * sin(pi * t)), near + 2 * half * t))(i / m, 2 * pi * (j + 0.5) / rows)
        for i in range(m):
            for j in range(rows):
                q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]
                look = (q[0] + q[1] + q[2] + q[3]) / 4 - s.at(u, y - 0.2, mid)
                look = look - s.out * (look @ s.out) * 0.8
                k.dark.brush = plain(cloth * (0.86 + 0.22 * ((i * 5 + j * 3) % 4) / 3) * (1.0 if fine else 0.85))
                k.dark.face(q, look, [(0, 0)] * 4)
        # Two cords round it, and the rope that let it down and was cut.
        for t in (0.30, 0.70):
            line = [(lambda a: s.at(u + 1.03 * wide * cos(a) * abs(cos(a)) ** -0.45 * (1 + 0.12 * sin(pi * t)), y - 0.24 * sin(pi * t) + 1.03 * 0.66 * sin(a) * abs(sin(a)) ** -0.45 * (1 + 0.14 * sin(pi * t)), near + 2 * half * t))(2 * pi * (j + 0.5) / 10) for j in range(11)]
            for a, b in zip(line, line[1:]) if fine else ():
                rod(k, fine, a, b, 0.040, HEMP * 0.85, 4)
        top = s.at(u, y + 0.52, mid)
        for a, b in ((top, top + UP * 0.8 + s.along * 0.06), (top + UP * 0.8 + s.along * 0.06, top + UP * 1.05 + s.along * 0.30), (top + UP * 1.05 + s.along * 0.30, top + UP * 0.72 + s.along * 0.44)):
            rod(k, fine, a, b, 0.035, HEMP, 5)
        # Ferns have taken root on it, and a shirt that somebody dropped has stayed.
        for i in range(14 if fine else 4):
            a, t = 2.4 * i, 0.25 + 0.5 * ((i * 7) % 10) / 10
            o = s.at(u + 0.5 * cos(a), y + 0.50 - 0.2 * sin(pi * t), near + 2 * half * t)
            tip = o + s.along * 0.42 * cos(a) + s.out * 0.30 * sin(a) + UP * (0.38 if i % 2 else 0.18)
            side = unit(np.cross(tip - o, UP)) * 0.09
            for e in (1, -1):
                k.dark.brush = plain(MINT[i % 4] * 0.8)
                k.dark.face([o - side, o + side, tip], UP * e + s.out * 0.2 * e, [(0, 0)] * 3)

    return made(k, h, form)


MADE = dict(
    bell_wheel=wheel, ropes=ropes, candles=candles, mint=mint, altar=altar, crate=crate, sewn=sewn, sunburst=sunburst, badge=badge, boots=boots,
    coat=coat, petitions=petitions, arrows=arrows, hammers=hammers, fire_hooks=fire_hooks, stuck=stuck,
)
opposite.HUNG.update(MADE)
opposite.OWN_STOREYS["arrows"] = dark_boards
