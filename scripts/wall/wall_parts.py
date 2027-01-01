"""What all of the wall is built of: its two faces, its foot, its piers, the crown over the walk, and the towers.

The stone and the tools are those of the gates (`scripts/gates/parts.py`). Everything is in plan metres.
What stops a body goes 0.48 m farther out than the wall, but no farther than a tower.
"""
import sys
from pathlib import Path

import numpy as np

sys.path.append(str(Path(__file__).resolve().parents[1] / "gates"))
import parts  # noqa: E402
from parts import CUT, OAK, PICTURE, RUBBLE, RUST, UP, WALL, Side, corbels, coursed, ledge, noise, quoins, soiled, stains, unit, vec  # noqa: E402,F401

import wall_plan  # noqa: E402
import wall_way  # noqa: E402
from wall_plan import REACH, THICK, WALK  # noqa: E402

FOOT = -1.2
# How high the plinth is, up to its slope.
PLINTH = 0.62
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


# The stone that a gap was filled with, as light as the file can hold it with room for its dirt.
FILL = RUBBLE * vec(1.05, 1.025, 0.95)
# Where a wall needs corners when water has been at its foot.
MARKS = (0.4, 0.8, 1.2, 1.6, 2.1)


def filled(k, s, rows, base, seed, sag=None, fill=FILL, span=None, wash=None):
    """A place that fell and was filled with whatever stone there was. `rows` are its courses from below, as (y0, y1, from, to). None of
    its stones is cut through where it ends: the stones of the wall go into it there, one more and the next less, as whoever filled it
    had to lay them. Within `span`, as (from, to), the wall itself ends, and nothing does that."""
    r = np.random.default_rng(seed)
    sunk = lambda q, d: [s.at(u, y - (sag(u, y) if sag else 0.0), d) for u, y in q]
    inside = lambda u: span is None or span[0] + 0.05 < u < span[1] - 0.05
    wet = lambda p, q: [t * (wash(*c) if wash else 1.0) for t, c in zip(soiled(stains(p, None, 0.0, seed)), q)]

    def stone(u0, u1, y0, y1, d):
        k.tint(k.cut, base((u0 + u1) / 2, (y0 + y1) / 2) / WALL * CUT * vec(1.00, 0.935, 0.885) * r.uniform(0.84, 1.08), 0.0)
        q = [(u0 + 0.004, y0 + 0.004), (u1 - 0.004, y0 + 0.004), (u1 - 0.004, y1 - 0.004), (u0 + 0.004, y1 - 0.004)]
        p = sunk(q, d)
        k.cut.face(p, s.out, [(u, -y) for u, y in q], tones=wet(p, q))

    def bed(u0, u1, y, low, high):
        """Flat stones along the top of it, or under it."""
        while u0 < u1 - 0.12:
            long = r.uniform(0.40, 0.86)
            long = u1 - u0 if u1 - u0 - long < 0.3 else long
            stone(u0, u0 + long, y - low - r.uniform(0, 0.03), y + high + r.uniform(0, 0.03), 0.0105)
            u0 += long

    for i, (y0, y1, a, b) in enumerate(rows):
        us = np.linspace(a, b, max(1, round((b - a) / 2.6)) + 1)
        k.stone.brush, k.stone.shift = np.asarray(fill, float), np.zeros(2)
        for u, v in zip(us, us[1:]):
            q = [(u, y0), (v, y0), (v, y1), (u, y1)]
            p = sunk(q, 0.003)
            k.stone.face(p, s.out, [(u, -y) for u, y in q], tones=wet(p, q))
        if span is None and b - a > 1.7 and r.random() < 0.75:
            # Here and there a stone of the old wall was used again.
            c, half = r.uniform(a + 0.75, b - 0.75), r.uniform(0.14, 0.30)
            stone(c - half, c + half, y0, y1, 0.008)
        above, below = rows[i + 1] if i + 1 < len(rows) else None, rows[i - 1] if i else None
        for way, u in ((-1, a), (1, b)):
            if not inside(u):
                continue
            # As far out as the courses over and under it go farther, so that these end behind a stone too.
            more = max([way * (row[2 if way < 0 else 3] - u) for row in (above, below) if row] + [0.0])
            out, into = min(max(more + 0.04, 0.07), 0.55), 0.24 + 0.30 * (i % 2) + r.uniform(-0.07, 0.07)
            p, q = sorted((u + way * out, u - way * min(into, (b - a) * 0.4)))
            stone(*((max(p, span[0]), min(q, span[1])) if span else (p, q)), y0, y1, 0.008)
        # What nothing of it lies on.
        if above is None:
            bed(a - 0.12 * inside(a), b + 0.12 * inside(b), y1, 0.09, 0.13)
        else:
            for u, v in ((a, above[2] - 0.3), (above[3] + 0.3, b)):
                if v - u > 0.25:
                    bed(u, v, y1, 0.09, 0.13)
        if below is None and y0 > PLINTH + 0.1:
            bed(a - 0.12, b + 0.12, y0, 0.14, 0.08)


def gap(r, u, wide, foot, count):
    """The courses of a gap that begins at `u`: it is narrower towards its top, and no two of its courses end alike."""
    rows, y, lean = [], foot, r.uniform(0.02, 0.16, 2)
    for i in range(count):
        high = r.uniform(0.31, 0.45)
        a, b = u + lean[0] * i + r.uniform(-0.30, 0.30), u + wide - lean[1] * i + r.uniform(-0.30, 0.30)
        if b - a < 0.8:
            break
        rows.append((y, y + high, a, b))
        y += high
    return rows


def gaps(piece, inner, bare, holes):
    """Where a piece of the wall was filled. Half of the places begin at the plinth, where carts and floods come."""
    r = np.random.default_rng(2600 + 100 * piece.edge + 10 * inner + 1000 * piece.run + piece.first)
    u, out = piece.u0 + r.uniform(1.5, 9.0), []
    while u < piece.u1 - 3.0:
        wide = r.uniform(1.8, 5.4)
        rows = gap(r, u, wide, PLINTH if r.random() < 0.5 else r.uniform(1.4, 6.8), int(r.integers(4, 9)))
        a, b = min(row[2] for row in rows) - 0.7, max(row[3] for row in rows) + 0.7
        free = not any(lo < b and hi > a for lo, hi in bare) and not any(h[0] < b and h[1] > a for h in holes)
        if a > piece.u0 and b < piece.u1 and free and len(rows) > 2:
            out.append(rows)
        u += wide + r.uniform(8, 20)
    return out


def face(k, piece, s, inner, holes=(), sag=None, bare=(), wash=None, more=()):
    """One side of a piece of the wall. Nothing stands out from it in `bare`, as (from, to) along it. `more` are gaps that somebody
    has chosen a place for."""
    u, seed = (piece.u0, piece.u1), 5000 + 100 * piece.edge + 10 * inner
    coursed(k, s, u, (FOOT, WALK), campaign(piece.edge, inner), holes, piece.bay / 4, seed, WALK, 0.0, seams=seed + 7 * piece.first + piece.run, sag=sag,
            wash=wash, marks=MARKS if wash else (), clear=0.02 if wash else 0.0)
    taken = [(min(row[2] for row in rows) - 0.7, max(row[3] for row in rows) + 0.7) for rows in more]
    fallen = [*gaps(piece, inner, [*bare, *taken], holes), *more]
    for i, rows in enumerate(fallen):
        filled(k, s, rows, campaign(piece.edge, inner), seed + 50 * piece.first + i, sag, wash=wash)
    whole = lambda x, y: not any(y0 - 0.55 < y < y1 + 0.2 and a - 0.9 < x < b + 0.9 for rows in fallen for y0, y1, a, b in rows)
    free = lambda x: not any(a - 1.0 < x < b + 1.0 for a, b in bare)
    r = np.random.default_rng(seed + 3 * piece.first + 1)
    ledge(k, s, u, WALK - 0.30, 0.28, 0.20, CUT * 0.92, 4.0)
    corbels(k, s, u, WALK - 0.74, 0.44, 0.52, CUT * 0.84, 1.5 if not inner else 2.62)
    plinth(k, s, piece, free, wash=wash)
    # The holes that the scaffolds of the masons stood in were never filled.
    for row, y in enumerate((3.35, 6.1, 8.9, 11.7)):
        for x in np.arange(u[0] + 1.2 + 0.7 * (row % 2), u[1] - 0.3, 2.9):
            x, h = x + r.uniform(-0.25, 0.25), y + r.uniform(-0.1, 0.1)
            if r.random() < 0.25 or not free(x) or not whole(x, h) or any(a - 0.4 < x < b + 0.4 and c - 0.4 < h < e + 0.4 for a, b, c, e in holes):
                continue
            k.iron.brush, k.iron.shift = vec(0.30, 0.25, 0.2), np.zeros(2)
            k.iron.quad(*(s.at(x + a, h + b, 0.006) for a, b in ((-0.075, -0.08), (0.075, -0.08), (0.075, 0.08), (-0.075, 0.08))), normal=s.out)
    # Pits of the hail, above the eyes, and stones that were set in anew.
    for _ in range(int((u[1] - u[0]) * (0.55 if not inner else 0.35))):
        x, y = r.uniform(*u), 13.4 - 9.5 * r.random() ** 1.7
        w, h = r.uniform(0.28, 0.62), r.uniform(0.18, 0.34)
        if free(x) and whole(x, y) and u[0] + 0.5 < x < u[1] - 0.5:
            k.tint(k.cut, CUT * vec(1.0, 0.97, 0.90) * r.choice([0.72, 1.05, 1.18]), 0.12)
            k.cut.quad(*(s.at(x + a, y + b, 0.010) for a, b in ((-w / 2, 0), (w / 2, 0), (w / 2, h), (-w / 2, h))), normal=s.out)


def foot_of(edge):
    """The colour of the plinth."""
    return WALL * vec(*TONES[edge]) * 0.80


def plinth(k, s, piece, free=lambda x: True, high=PLINTH, out=0.15, wash=None):
    """The foot of the wall stands a little farther out, and throws the rain off."""
    us = np.linspace(piece.u0, piece.u1, piece.count * 2 + 1)
    for a, b in zip(us, us[1:]):
        if not free((a + b) / 2):
            continue
        k.wall.brush, k.wall.shift = foot_of(piece.edge), np.zeros(2)
        for (y0, d0), (y1, d1) in (((FOOT, out), (high, out)), ((high, out), (high + 0.16, 0.0))):
            q = [s.at(a, y0, d0), s.at(b, y0, d0), s.at(b, y1, d1), s.at(a, y1, d1)]
            k.wall.face(q, s.way(0, out if d1 < d0 else 0, 0.16 if d1 < d0 else 1), [(a, -y0), (b, -y0), (b, -y1 - 0.1), (a, -y1 - 0.1)],
                        tones=[t * (wash(u, y) if wash else 1.0) for t, (u, y) in zip(soiled(stains(q, None, 0.0, 9)), ((a, y0), (b, y0), (b, y1), (a, y1)))])
        for x, way, e in ((a, -1, a - 0.5), (b, 1, b + 0.5)):
            if not free(e):
                k.wall.face([s.at(x, FOOT, 0), s.at(x, FOOT, out), s.at(x, high, out), s.at(x, high + 0.16, 0)], s.way(way, 0, 0), [(0, 1.2), (out, 1.2), (out, -high), (0, -high)])


def pier(k, s, u, wide, top, out, tone, seed, stages=2, wash=None):
    """A buttress, set back once on its way up, with cornerstones and a sloping head."""
    y = FOOT
    for stage in range(stages):
        d, half = out * (1.0 - 0.42 * stage / max(stages - 1, 1)) if stages > 1 else out, wide / 2 * (1 - 0.06 * stage)
        high = top if stage == stages - 1 else top * 0.52
        coursed(k, s, (u - half, u + half), (y, high), WALL * tone, step=wide, seed=seed + stage, top=high + 1, foot=0.0, d=d, most=3, clear=0.08, wash=wash, marks=MARKS if wash else ())
        for way in (-1, 1):
            f = Side(s.at(u + way * half, 0, 0), s.out, s.along * way)
            coursed(k, f, (0, d), (y, high), WALL * tone * 0.92, step=2, seed=seed + stage, top=high + 1, foot=0.0, most=3, clear=0.08,
                    wash=(lambda _, v: wash(u, v)) if wash else None, marks=MARKS if wash else ())
            at, i = max(y, 0.0), 0
            while at < high - 0.2:
                h = min(k.r.uniform(0.36, 0.58), high - at)
                k.tint(k.cut, CUT * 0.86 * (wash(u, at + h / 2) if wash else 1.0), 0.14)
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


def outside(u, within):
    """What of a stretch lies outside of others."""
    parts_ = [u]
    for lo, hi in within:
        parts_ = [(p, q) for a, b in parts_ for p, q in ((a, min(b, lo)), (max(a, hi), b)) if q - p > 0.02]
    return parts_


def crown(k, piece, s, bare=()):
    """The battlements over the country. "Old crenellations may be filled" (`lore/places/03_new_places_and_infrastructure.md`): some of the
    gaps were built up with rubble, and here and there a tooth has gone. Between them one sees whether anybody is on the walk.
    Where one can go on it most of them are open, or there is no country to look at.
    What stops a body goes to `k.solids`, as (from, to) along the wall and across it, and how high over the walk."""
    r = np.random.default_rng(900 + 31 * piece.edge + piece.first)
    y, d, base = WALK + FLOOR, (OVER - 0.46, OVER), campaign(piece.edge, 0)
    pitch = piece.bay / 3
    # Within a tower that one goes through there are none.
    within = wall_way.near(piece.edge, wall_way.CLEAR)
    most = 0.5 if (piece.edge, piece.run) in wall_way.STRETCH else 0.22

    def row(m, u, ys, *more):
        for p, q in outside(u, within):
            slab(k, m, s, (p, q), ys, *more)
            if m is not k.cut:
                k.solids.append(((p, q), (-THICK / 2 - d[1], -THICK / 2 - d[0]), ys[1] - y + (0.13 if ys[1] - y > 1.85 else 0.0)))

    for i in range(piece.count * 3):
        a = piece.u0 + pitch * i
        c = a + pitch / 2
        if any(lo < c < hi for lo, hi in bare):
            continue
        tone = base(c, 9.0)
        row(k.wall, (a, a + pitch), (y, y + 0.72), d, tone * 0.96, "fb", 41, y + 2.2)
        tooth, gap = (c - 0.78, c + 0.78), noise([(c * 0.045, 0.0, piece.edge)], 51)[0]
        lost = r.random() < 0.07
        top = y + (0.72 + r.uniform(0.15, 0.5) if lost else 1.86)
        row(k.wall, tooth, (y + 0.72, top), d, tone * r.uniform(0.92, 1.06), "fblr" + ("u" if lost else ""), 42, top + 0.4)
        if not lost:
            cap = CUT * vec(1.0, 0.96, 0.88) * r.uniform(0.62, 0.80)
            # Whoever walks up there sees it from below too, for it juts out over their side.
            # One that is within a tower is made of nothing, so that the dice fall as they did.
            for p, q in outside((c - 0.84, c + 0.84), within) or [(c, c)]:
                k.plain(k.cut, s.frame(c, top, 0), (p - c, q - c), (0, 0.13), (d[0] - 0.05, d[1] + 0.06), cap, skip="" if q > p else "lr")
        for lo, hi in ((a, tooth[0]), (tooth[1], a + pitch)):
            if gap > most:
                row(k.stone, (lo, hi), (y + 0.72, y + 1.78 + r.uniform(-0.12, 0.05)), (d[0] + 0.05, d[1] - 0.06), RUBBLE * vec(1.9, 1.75, 1.5), "fbu", 43, y + 4.0)
            else:
                row(k.cut, (lo, hi), (y + 0.70, y + 0.76), (d[0] - 0.03, d[1] + 0.03), CUT * 0.86, "fbu", 44)


# The towers.


def corners(tower):
    x, z = tower.middle
    return [vec(x + a * REACH, 0, z + b * REACH) for a, b in ((0, -1), (1, 0), (0, 1), (-1, 0))]


def loops(t):
    """The slits of a tower on each of its sides, as (along, foot). Both of its forms have them."""
    r = np.random.default_rng(800 + t.index)
    rows = [t.high - 3.4] + ([9.2] if r.random() < 0.6 or t.corner else [])
    out = [[(12.0 * (i + 0.5) / n, y) for y, n in zip(rows, (3, 2)) for i in range(n) if r.random() < 0.85] for _ in range(4)]
    # Where one goes through, the room that one comes into has windows of its own there.
    return [[(u, y) for u, y in side if not WALK - 1.4 < y < WALK + 3.5] for side in out] if t.index in wall_way.PASSES else out


def old_foot(r, long, high):
    """What is left of an older tower: whole courses of boulders, and on them some that do not go all the way."""
    rows, y, a, b = [(FOOT, 0.4, 0.0, long)], 0.4, 0.0, long
    while y < high + 0.9:
        h = r.uniform(0.36, 0.52)
        if y > high - 0.7:
            a, b = (a + r.uniform(0.2, 2.6) if r.random() < 0.7 else a), (b - r.uniform(0.2, 2.6) if r.random() < 0.7 else b)
        if b - a < 1.2:
            break
        rows.append((y, y + h, a, b))
        y += h
    return rows


def tower(k, t, river=None):
    """A tower on the wall. "Foundation, repair date, roof, stair, and attached use differ" (`lore/places/03_new_places_and_infrastructure.md`)."""
    ring, r = corners(t), np.random.default_rng(300 + t.index)
    middle = sum(ring) / 4
    edge = min(range(len(wall_plan.RING)), key=lambda e: abs(np.cross(np.append(wall_plan.side(e)[1], 0), np.append(t.middle - wall_plan.side(e)[0], 0))[2]))
    tone = vec(*TONES[edge]) * r.uniform(0.92, 1.06)
    # The oldest stand on boulders. Those at the corners are of that kind.
    boulders = r.uniform(2.6, 5.4) if t.corner else (r.uniform(1.2, 3.2) if r.random() < 0.35 else 0.0)
    string = 14.35
    # What the river has made of the colour of those that stand by it.
    wash = river if edge == 4 else None
    ways = wall_way.openings(t) or [([], [])] * 4
    for e, (slits, (doors, windows)) in enumerate(zip(loops(t), ways)):
        a, b = ring[e], ring[(e + 1) % 4]
        out = unit(np.cross(b - a, UP))
        out = out if out @ (a - middle) > 0 else -out
        s, long, seed = Side(a, b - a, out), 12.0, 3100 + 10 * t.index + e
        inward = out @ vec(*np.insert(wall_plan.RING.mean(0) - t.middle, 1, 0)) > 0
        slots = [(u - 0.13, u + 0.13, y, y + 1.10) for u, y in slits]
        seen = [(u - half, u + half, wall_way.FLOOR + y0, wall_way.FLOOR + y1) for u, (half, _, y0, y1) in windows]
        behind = [(u0, u1, wall_way.LOW, wall_way.HIGH) for u0, u1 in doors]
        soot = [(u, y, 0.13, r.uniform(1.4, 3.0)) for u, y in slits if r.random() < 0.6]
        coursed(k, s, (0, long), (FOOT, t.high), WALL * tone, [*slots, *seen, *behind], 2.0, seed, t.high, 0.0, soot=soot, wash=wash, marks=MARKS if wash else ())
        if boulders:
            filled(k, s, old_foot(np.random.default_rng(seed), long, boulders), lambda *_: WALL * tone, seed, fill=RUBBLE, span=(0, long), wash=wash)
        for u0, u1, y0, y1 in slots:
            slit(k, s, u0, u1, y0, y1)
        for hole in seen:
            slit(k, s, *hole, through=True)
        for u in outside((0, long), doors):
            ledge(k, s, u, string, 0.20, 0.13, CUT * 0.92, 4.0)
        ledge(k, s, (0, long), t.high - 0.52, 0.30, 0.22, CUT * 0.92, 4.0)
        corbels(k, s, (0, long), t.high - 0.94, 0.42, 0.18, CUT * 0.84, 1.7)
        # A corner that is behind a porch has none there.
        open_ = any(u0 < 0.01 for u0, _ in doors)
        for y in ((0.0, wall_way.LOW), (wall_way.HIGH, t.high - 0.94)) if open_ else ((0.0, t.high - 0.94),):
            quoins(k, a, (ring[e - 1] - a, b - a), y, base=CUT * (0.70 if boulders else 0.80), high=(0.40, 0.70) if t.corner else (0.36, 0.60))
        for _ in range(14):
            u, y, w, h = r.uniform(0.9, 10.8), t.high - 1.2 - 8 * r.random() ** 1.6, r.uniform(0.3, 0.6), r.uniform(0.2, 0.34)
            if not any(x0 - 0.7 < u < x1 + 0.7 and y0 - 0.6 < y < y1 + 0.5 for x0, x1, y0, y1 in (*slots, *seen, *behind)):
                k.tint(k.cut, CUT * r.choice([0.72, 1.05, 1.16]), 0.12)
                k.cut.quad(*(s.at(u + p, y + q, 0.010) for p, q in ((-w / 2, 0), (w / 2, 0), (w / 2, h), (-w / 2, h))), normal=s.out)
        yield s, inward, r


def slit(k, s, u0, u1, y0, y1, through=False):
    """A loop with dressed stones round it. One that goes `through` is the window of a room, and what is in it is with that."""
    if not through:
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
