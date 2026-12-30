"""What all of the wall is built of: its two faces, its foot, its piers, the crown over the walk, and the towers.

The stone and the tools are those of the gates (`scripts/gates/parts.py`). Everything is in plan metres.
What stops a body goes 0.48 m farther out than the wall, but no farther than a tower.
"""
import sys
from math import cos, pi, sin
from pathlib import Path

import numpy as np

sys.path.append(str(Path(__file__).resolve().parents[1] / "gates"))
import parts  # noqa: E402
from parts import CUT, OAK, PICTURE, RUBBLE, RUST, UP, WALL, Side, corbels, coursed, ledge, noise, quoins, soiled, stains, unit, vec  # noqa: E402,F401

import wall_plan  # noqa: E402
from wall_plan import REACH, THICK, WALK  # noqa: E402

FOOT = -1.2
# How far the walk stands out over the wall on both sides, and how thick it is.
OVER, FLOOR = 0.75, 0.24
# How the stone of a side differs from that of the gates: by the river it is grey of mud, by the fields yellow.
TONES = {0: (1.02, 1.01, 0.98), 1: (1.0, 0.97, 0.92), 2: (0.96, 0.96, 0.96), 3: (1.0, 0.98, 0.95), 4: (0.86, 0.90, 0.92), 5: (0.92, 0.94, 0.94), 6: (1.05, 1.0, 0.92)}


def faces(piece):
    """The side towards the city and the one towards the country. `u` is counted from the corner of the plan on both."""
    a, d, _, n = wall_plan.side(piece.edge)
    along, out = vec(d[0], 0, d[1]), vec(n[0], 0, n[1])
    foot = vec(a[0], 0, a[1])
    return Side(foot + out * THICK / 2, along, out), Side(foot - out * THICK / 2, along, -out)


def campaign(edge, inner):
    """The wall was mended for four hundred years, some twenty metres at a time, and never twice with the same stone. A piece ends in
    steps, a course at a time."""
    r = np.random.default_rng(700 + 10 * edge + inner)
    ends, tones, u = [], [], -20.0
    while u < 700:
        ends.append(u)
        tones.append(vec(*TONES[edge]) * r.choice([0.76, 0.86, 0.95, 1.04, 1.14]) * r.uniform(0.96, 1.04) * vec(1, r.uniform(0.95, 1.0), r.uniform(0.84, 0.97)))
        u += r.uniform(12, 38)

    def base(u, y):
        at = u + 5.5 * noise([(round(y / 0.8) * 1.37, 0.0, edge + 5.0 * inner)], 21)[0]
        tone = tones[int(np.searchsorted(ends, at)) - 1]
        # The hail of F.415 broke the uppermost courses, and they were laid anew.
        crown = 1.14 if y > 11.6 + 1.4 * noise([(u * 0.09, 0.0, edge)], 22)[0] and noise([(u * 0.05, 1.0, edge)], 23)[0] > -0.15 else 1.0
        return WALL * tone * crown

    return base


def mended(edge, inner, share=0.56):
    """Where it was made good with whatever stone there was."""

    def new(u, y):
        row = round(y / 0.75)
        # Every course ends somewhere else, or it would look like a cloth hung on the wall.
        at = u + 2.6 * noise([(row * 1.71, 3.0, 4.0 * edge + inner)], 32)[0]
        return y < 11 and noise([(at * 0.20, row * 0.34, 4.0 * edge + inner)], 31)[0] > share

    return new


def face(k, piece, s, inner, holes=(), sag=None, new=None, soot=(), bare=()):
    """One side of a piece of the wall. Nothing stands out from it in `bare`, as (from, to) along it."""
    u, seed = (piece.u0, piece.u1), 5000 + 100 * piece.edge + 10 * inner
    fresh = mended(piece.edge, inner)
    coursed(k, s, u, (FOOT, WALK), campaign(piece.edge, inner), holes, piece.bay / 5, seed, WALK, 0.0, soot=soot, seams=seed + 7 * piece.first + piece.run, sag=sag,
            new=(lambda x, y: new(x, y) or fresh(x, y)) if new else fresh)
    free = lambda x: not any(a - 1.0 < x < b + 1.0 for a, b in bare)
    r = np.random.default_rng(seed + 3 * piece.first + 1)
    ledge(k, s, u, WALK - 0.30, 0.28, 0.20, CUT * 0.92, 4.0)
    corbels(k, s, u, WALK - 0.74, 0.44, 0.52, CUT * 0.84, 1.31 if not inner else 2.62)
    plinth(k, s, piece, free)
    # The holes that the scaffolds of the masons stood in were never filled.
    for row, y in enumerate((3.35, 6.1, 8.9, 11.7)):
        for x in np.arange(u[0] + 1.2 + 0.7 * (row % 2), u[1] - 0.3, 2.9):
            x, h = x + r.uniform(-0.25, 0.25), y + r.uniform(-0.1, 0.1)
            if r.random() < 0.25 or not free(x) or any(a - 0.4 < x < b + 0.4 and c - 0.4 < h < e + 0.4 for a, b, c, e in holes):
                continue
            k.iron.brush, k.iron.shift = vec(0.30, 0.25, 0.2), np.zeros(2)
            k.iron.quad(*(s.at(x + a, h + b, 0.006) for a, b in ((-0.075, -0.08), (0.075, -0.08), (0.075, 0.08), (-0.075, 0.08))), normal=s.out)
    # Pits of the hail, above the eyes, and stones that were set in anew.
    for _ in range(int((u[1] - u[0]) * (0.75 if not inner else 0.45))):
        x, y = r.uniform(*u), 13.4 - 9.5 * r.random() ** 1.7
        w, h = r.uniform(0.28, 0.62), r.uniform(0.18, 0.34)
        if free(x) and u[0] + 0.5 < x < u[1] - 0.5:
            k.tint(k.cut, CUT * vec(1.0, 0.97, 0.90) * r.choice([0.72, 1.05, 1.18]), 0.12)
            k.cut.quad(*(s.at(x + a, y + b, 0.010) for a, b in ((-w / 2, 0), (w / 2, 0), (w / 2, h), (-w / 2, h))), normal=s.out)


def foot_of(edge):
    """The colour of the plinth. By the river it stood in the mud every spring."""
    return WALL * vec(*TONES[edge]) * (vec(0.44, 0.50, 0.40) if edge == 4 else 0.80)


def plinth(k, s, piece, free=lambda x: True, high=0.62, out=0.15):
    """The foot of the wall stands a little farther out, and throws the rain off."""
    us = np.linspace(piece.u0, piece.u1, piece.count * 2 + 1)
    for a, b in zip(us, us[1:]):
        if not free((a + b) / 2):
            continue
        k.wall.brush, k.wall.shift = foot_of(piece.edge), np.zeros(2)
        for (y0, d0), (y1, d1) in (((FOOT, out), (high, out)), ((high, out), (high + 0.16, 0.0))):
            q = [s.at(a, y0, d0), s.at(b, y0, d0), s.at(b, y1, d1), s.at(a, y1, d1)]
            k.wall.face(q, s.way(0, out if d1 < d0 else 0, 0.16 if d1 < d0 else 1), [(a, -y0), (b, -y0), (b, -y1 - 0.1), (a, -y1 - 0.1)], tones=list(soiled(stains(q, None, 0.0, 9))))
        for x, way, e in ((a, -1, a - 0.5), (b, 1, b + 0.5)):
            if not free(e):
                k.wall.face([s.at(x, FOOT, 0), s.at(x, FOOT, out), s.at(x, high, out), s.at(x, high + 0.16, 0)], s.way(way, 0, 0), [(0, 1.2), (out, 1.2), (out, -high), (0, -high)])


def pier(k, s, u, wide, top, out, tone, seed, stages=2):
    """A buttress, set back once on its way up, with cornerstones and a sloping head."""
    y = FOOT
    for stage in range(stages):
        d, half = out * (1.0 - 0.42 * stage / max(stages - 1, 1)) if stages > 1 else out, wide / 2 * (1 - 0.06 * stage)
        high = top if stage == stages - 1 else top * 0.52
        coursed(k, s, (u - half, u + half), (y, high), WALL * tone, step=wide, seed=seed + stage, top=high + 1, foot=0.0, d=d, most=3, clear=0.08)
        for way in (-1, 1):
            f = Side(s.at(u + way * half, 0, 0), s.out, s.along * way)
            coursed(k, f, (0, d), (y, high), WALL * tone * 0.92, step=2, seed=seed + stage, top=high + 1, foot=0.0, most=3, clear=0.08)
            at, i = max(y, 0.0), 0
            while at < high - 0.2:
                h = min(k.r.uniform(0.36, 0.58), high - at)
                k.tint(k.cut, CUT * 0.86, 0.14)
                a = u + way * (half + 0.012)
                b = u + way * (half - (0.52 if i % 2 else 0.30))
                k.cut.quad(s.at(a, at + 0.005, d + 0.014), s.at(b, at + 0.005, d + 0.014), s.at(b, at + h - 0.005, d + 0.014), s.at(a, at + h - 0.005, d + 0.014), normal=s.out)
                k.cut.quad(f.at(d + 0.014, at + 0.005, 0.012), f.at(max(d - 0.26, 0.0), at + 0.005, 0.012), f.at(max(d - 0.26, 0.0), at + h - 0.005, 0.012), f.at(d + 0.014, at + h - 0.005, 0.012), normal=f.out)
                at, i = at + h, i + 1
        # Its head: a slope that ends in the next stage, or in the wall.
        d1 = 0.0 if stage == stages - 1 else out * (1.0 - 0.42 * (stage + 1) / max(stages - 1, 1))
        rise = (d - d1) * 1.5
        k.tint(k.cut, CUT * 0.74, 0.08)
        k.cut.quad(s.at(u - half - 0.05, high, d + 0.05), s.at(u + half + 0.05, high, d + 0.05), s.at(u + half + 0.05, high + rise, d1), s.at(u - half - 0.05, high + rise, d1), normal=s.way(0, 1, 1.5))
        k.cut.quad(s.at(u - half - 0.05, high - 0.14, d + 0.05), s.at(u + half + 0.05, high - 0.14, d + 0.05), s.at(u + half + 0.05, high, d + 0.05), s.at(u - half - 0.05, high, d + 0.05), normal=s.out)
        for way in (-1, 1):
            k.cut.face([s.at(u + way * (half + 0.05), high - 0.14, d1), s.at(u + way * (half + 0.05), high - 0.14, d + 0.05), s.at(u + way * (half + 0.05), high, d + 0.05), s.at(u + way * (half + 0.05), high + rise, d1)], s.way(way, 0, 0), [(0, 0), (d, 0), (d, -0.1), (0, -rise)])
        y = high


def slab(k, m, s, u, y, d, base, sides="fbulr", seed=3, top=None, step=None):
    """A box along the wall whose picture goes on from one to the next."""
    us = np.linspace(*u, max(1, round((u[1] - u[0]) / step)) + 1) if step else np.array(u)
    m.brush, m.shift = np.asarray(base, float), np.zeros(2)
    for a, b in zip(us, us[1:]):
        for name, way, q, flat in (
            ("f", (0, 0, 1), ((a, y[0], d[1]), (b, y[0], d[1]), (b, y[1], d[1]), (a, y[1], d[1])), ((a, -y[0]), (b, -y[0]), (b, -y[1]), (a, -y[1]))),
            ("b", (0, 0, -1), ((a, y[0], d[0]), (b, y[0], d[0]), (b, y[1], d[0]), (a, y[1], d[0])), ((a, -y[0]), (b, -y[0]), (b, -y[1]), (a, -y[1]))),
            ("u", (0, 1, 0), ((a, y[1], d[0]), (b, y[1], d[0]), (b, y[1], d[1]), (a, y[1], d[1])), ((a, 0), (b, 0), (b, d[1] - d[0]), (a, d[1] - d[0]))),
        ):
            if name in sides:
                p = [s.at(*c) for c in q]
                m.face(p, s.way(*way), flat, tones=list(soiled(stains(p, top, None, seed))))
    for name, x, way in (("l", u[0], -1), ("r", u[1], 1)):
        if name in sides:
            p = [s.at(x, y[0], d[0]), s.at(x, y[0], d[1]), s.at(x, y[1], d[1]), s.at(x, y[1], d[0])]
            m.face(p, s.way(way, 0, 0), [(d[0], -y[0]), (d[1], -y[0]), (d[1], -y[1]), (d[0], -y[1])], tones=list(soiled(stains(p, top, None, seed))))


def crown(k, piece, s, bare=()):
    """The battlements over the country. "Old crenellations may be filled" (`lore/places/03_new_places_and_infrastructure.md`): some of the
    gaps were built up with rubble, and here and there a tooth has gone. Between them one sees whether anybody is on the walk."""
    r = np.random.default_rng(900 + 31 * piece.edge + piece.first)
    y, d, base = WALK + FLOOR, (OVER - 0.46, OVER), campaign(piece.edge, 0)
    pitch = piece.bay / 3
    for i in range(piece.count * 3):
        a = piece.u0 + pitch * i
        c = a + pitch / 2
        if any(lo < c < hi for lo, hi in bare):
            continue
        tone = base(c, 9.0)
        slab(k, k.wall, s, (a, a + pitch), (y, y + 0.72), d, tone * 0.96, "fb", 41, y + 2.2)
        tooth, gap = (c - 0.78, c + 0.78), noise([(c * 0.045, 0.0, piece.edge)], 51)[0]
        lost = r.random() < 0.07
        top = y + (0.72 + r.uniform(0.15, 0.5) if lost else 1.86)
        slab(k, k.wall, s, tooth, (y + 0.72, top), d, tone * r.uniform(0.92, 1.06), "fblr" + ("u" if lost else ""), 42, top + 0.4)
        if not lost:
            k.plain(k.cut, s.frame(c, top, 0), (-0.84, 0.84), (0, 0.13), (d[0] - 0.05, d[1] + 0.06), CUT * vec(1.0, 0.96, 0.88) * r.uniform(0.62, 0.80), skip="d")
        for lo, hi in ((a, tooth[0]), (tooth[1], a + pitch)):
            if gap > 0.22:
                slab(k, k.stone, s, (lo, hi), (y + 0.72, y + 1.78 + r.uniform(-0.12, 0.05)), (d[0] + 0.05, d[1] - 0.06), RUBBLE * vec(1.9, 1.75, 1.5), "fbu", 43, y + 4.0)
            else:
                slab(k, k.cut, s, (lo, hi), (y + 0.70, y + 0.76), (d[0] - 0.03, d[1] + 0.03), CUT * 0.86, "fbu", 44)


# The towers.


def corners(tower):
    x, z = tower.middle
    return [vec(x + a * REACH, 0, z + b * REACH) for a, b in ((0, -1), (1, 0), (0, 1), (-1, 0))]


def loops(t):
    """The slits of a tower on each of its sides, as (along, foot). Both of its forms have them."""
    r = np.random.default_rng(800 + t.index)
    rows = [t.high - 3.4] + ([9.2] if r.random() < 0.6 or t.corner else [])
    return [[(12.0 * (i + 0.5) / n, y) for y, n in zip(rows, (3, 2)) for i in range(n) if r.random() < 0.85] for _ in range(4)]


def tower(k, t):
    """A tower on the wall. "Foundation, repair date, roof, stair, and attached use differ" (`lore/places/03_new_places_and_infrastructure.md`)."""
    ring, r = corners(t), np.random.default_rng(300 + t.index)
    middle = sum(ring) / 4
    edge = min(range(len(wall_plan.RING)), key=lambda e: abs(np.cross(np.append(wall_plan.side(e)[1], 0), np.append(t.middle - wall_plan.side(e)[0], 0))[2]))
    tone = vec(*TONES[edge]) * r.uniform(0.92, 1.06)
    # The oldest stand on boulders. Those at the corners are of that kind.
    boulders = r.uniform(2.6, 5.4) if t.corner else (r.uniform(1.2, 3.2) if r.random() < 0.35 else 0.0)
    string = 14.35
    for e, slits in enumerate(loops(t)):
        a, b = ring[e], ring[(e + 1) % 4]
        out = unit(np.cross(b - a, UP))
        out = out if out @ (a - middle) > 0 else -out
        s, long, seed = Side(a, b - a, out), 12.0, 3100 + 10 * t.index + e
        inward = out @ vec(*np.insert(wall_plan.RING.mean(0) - t.middle, 1, 0)) > 0
        slots = [(u - 0.13, u + 0.13, y, y + 1.10) for u, y in slits]
        soot = [(u, y, 0.13, r.uniform(1.4, 3.0)) for u, y in slits if r.random() < 0.6]
        old = (lambda u, y, seed=seed: y < boulders + 1.6 * noise([(u * 0.23, 0.0, seed)], 9)[0]) if boulders else None
        coursed(k, s, (0, long), (FOOT, t.high), WALL * tone, slots, 2.0, seed, t.high, 0.0, new=old, soot=soot)
        for u0, u1, y0, y1 in slots:
            slit(k, s, u0, u1, y0, y1)
        ledge(k, s, (0, long), string, 0.20, 0.13, CUT * 0.92, 4.0)
        ledge(k, s, (0, long), t.high - 0.52, 0.30, 0.22, CUT * 0.92, 4.0)
        corbels(k, s, (0, long), t.high - 0.94, 0.42, 0.18, CUT * 0.84, 1.7)
        quoins(k, a, (ring[e - 1] - a, b - a), (0.0, t.high - 0.94), base=CUT * (0.70 if boulders else 0.80), high=(0.40, 0.70) if t.corner else (0.36, 0.60))
        for _ in range(14):
            u, y, w, h = r.uniform(0.9, 10.8), t.high - 1.2 - 8 * r.random() ** 1.6, r.uniform(0.3, 0.6), r.uniform(0.2, 0.34)
            if not any(x0 - 0.7 < u < x1 + 0.7 and y0 - 0.6 < y < y1 + 0.5 for x0, x1, y0, y1 in slots):
                k.tint(k.cut, CUT * r.choice([0.72, 1.05, 1.16]), 0.12)
                k.cut.quad(*(s.at(u + p, y + q, 0.010) for p, q in ((-w / 2, 0), (w / 2, 0), (w / 2, h), (-w / 2, h))), normal=s.out)
        yield s, inward, r


def slit(k, s, u0, u1, y0, y1):
    """A loop with dressed stones round it."""
    k.dark.brush = vec(0.05, 0.043, 0.036)
    k.dark.quad(s.at(u0, y0, -0.35), s.at(u1, y0, -0.35), s.at(u1, y1, -0.35), s.at(u0, y1, -0.35), normal=s.out)
    k.wall.brush, k.wall.shift = WALL * 0.45, np.zeros(2)
    for p, q, way in (((u0, y0), (u0, y1), (1, 0)), ((u1, y0), (u1, y1), (-1, 0)), ((u0, y0), (u1, y0), (0, 1)), ((u0, y1), (u1, y1), (0, -1))):
        k.wall.quad(s.at(*p, 0), s.at(*q, 0), s.at(*q, -0.35), s.at(*p, -0.35), normal=s.way(*way, 0))
    for x in ((u0 - 0.17, u0), (u1, u1 + 0.17)):
        k.tint(k.cut, CUT * 0.86, 0.10)
        k.cut.quad(s.at(x[0], y0, 0.02), s.at(x[1], y0, 0.02), s.at(x[1], y1, 0.02), s.at(x[0], y1, 0.02), normal=s.out)
    k.plain(k.cut, s.frame((u0 + u1) / 2, y0 - 0.15, 0), (-0.36, 0.36), (0, 0.15), (0.0, 0.07), CUT * 0.86, skip="b")
    k.plain(k.cut, s.frame((u0 + u1) / 2, y1, 0), (-0.34, 0.34), (0, 0.2), (0.0, 0.03), CUT * 0.86, skip="b")


def recess(k, s, hole, deep, base, arch=0.0):
    """What one sees in a hole in the wall: its back and its four sides, and a stone frame if it is to be looked at."""
    u0, u1, y0, y1 = hole
    k.wall.brush, k.wall.shift = np.asarray(base, float), np.zeros(2)
    k.wall.quad(s.at(u0, y0, -deep), s.at(u1, y0, -deep), s.at(u1, y1, -deep), s.at(u0, y1, -deep), normal=s.out)
    for p, q, way in (((u0, y0), (u0, y1), (1, 0)), ((u1, y0), (u1, y1), (-1, 0)), ((u0, y0), (u1, y0), (0, 1)), ((u0, y1), (u1, y1), (0, -1))):
        k.wall.quad(s.at(*p, 0), s.at(*q, 0), s.at(*q, -deep), s.at(*p, -deep), normal=s.way(*way, 0))


def skep(k, at, r=0.23, high=0.36):
    """A hive of coiled straw."""
    f = parts.Frame(at[0], at[2], 0.0, at[1])
    k.sack.brush, k.sack.shift = vec(1.5, 1.05, 0.52), np.zeros(2)
    n, rings = 7, []
    for i in range(n + 1):
        t = i / n * pi / 2
        rings.append((r * cos(t) * (1.0 + 0.05 * (i % 2)), high * sin(t)))
    rings[-1] = (0.03, high)
    k.lathe(k.sack, f, rings, 10)
