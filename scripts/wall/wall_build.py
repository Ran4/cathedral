"""The wall as the game gets it: a piece of eight bays at a time, and the towers.

    uv run --no-project --with numpy python scripts/wall/wall_build.py

counts the triangles, close by and from afar.
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE)]
sys.dont_write_bytecode = True

import wall_parts as w  # noqa: E402
import wall_plan  # noqa: E402
import wall_traits  # noqa: E402
from wall_parts import CUT, OAK, WALL, Side, parts, soiled, stains, vec  # noqa: E402
from wall_plan import REACH, THICK, WALK  # noqa: E402

TOWERS = wall_plan.towers()


def ends(piece):
    """Where the wall stops at a gate: as the place along the side, and the way from there into the wall. At the corners of the city
    it stops within a tower, where nobody sees it."""
    a, d, _, _ = wall_plan.side(piece.edge)
    run = [p for p in wall_plan.pieces() if (p.edge, p.run) == (piece.edge, piece.run)]
    marks = ((piece.u0, 1, min(p.u0 for p in run)), (piece.u1, -1, max(p.u1 for p in run)))
    # A tower stands with a corner to every side of the plan, and the wall is 1.6 m broad to each side of its middle.
    within = lambda at: any(np.abs(t.middle - at).sum() < REACH - 1.5 * THICK / 2 for t in TOWERS)
    return [(u, way) for u, way, last in marks if abs(u - last) < 1e-6 and not within(a + d * u)]


def close(k, piece, u, way, crown, far=False):
    """The end of the wall, with cornerstones up both its edges."""
    city, country = w.faces(piece)
    s = Side(city.at(u, 0), -city.out, -city.along * way)
    tone, seed = w.campaign(piece.edge, True)(u + way, 3.0), 5900 + 20 * piece.edge + 2 * piece.run + (way > 0)
    # The river has been here too.
    wet = wall_traits.silt(lambda x, y: tone) if piece.edge == 4 else (lambda x, y: tone)
    dirt = lambda x, y: wet(u, y)
    if far:
        for y0, y1 in ((w.FOOT, 2.0), (2.0, WALK)):
            k.wall.brush, k.wall.shift = np.asarray(dirt(0, (y0 + y1) / 2), float), np.zeros(2)
            q = [(0, y0), (THICK, y0), (THICK, y1), (0, y1)]
            p = [s.at(*e) for e in q]
            k.wall.face(p, s.out, [(x, -y) for x, y in q], tones=list(soiled(stains(p, WALK, 0.0, 3))))
        for x in ((0.0, 0.6), (THICK - 0.6, THICK)):
            k.cut.brush, k.cut.shift = CUT * 0.72, np.zeros(2)
            k.cut.quad(s.at(x[0], 0, 0.02), s.at(x[1], 0, 0.02), s.at(x[1], WALK, 0.02), s.at(x[0], WALK, 0.02), normal=s.out)
    else:
        w.coursed(k, s, (0, THICK), (w.FOOT, WALK), dirt, step=1.6, seed=seed, top=WALK, foot=0.0, clear=0.08)
        w.ledge(k, s, (0, THICK), WALK - 0.30, 0.28, 0.12, CUT * 0.92, 4.0)
        for f in (city, country):
            w.quoins(k, f.at(u, 0), (f.along * way, -f.out), (0.0, WALK - 0.30))
            # The ends of the plinth and of the string under the walk, that stand out from the wall.
            k.wall.brush, k.wall.shift = w.foot_of(piece.edge), np.zeros(2)
            k.wall.face([f.at(u, w.FOOT, 0), f.at(u, w.FOOT, 0.15), f.at(u, 0.62, 0.15), f.at(u, 0.78, 0)], s.out, [(0, -w.FOOT), (0.15, -w.FOOT), (0.15, -0.62), (0, -0.78)])
            k.cut.brush, k.cut.shift = CUT * 0.92, np.zeros(2)
            k.cut.quad(f.at(u, WALK - 0.30, 0), f.at(u, WALK - 0.30, 0.20), f.at(u, WALK - 0.02, 0.20), f.at(u, WALK - 0.02, 0), normal=s.out)
    if crown and piece.edge != 2:
        # And the end of the battlements.
        y, d = WALK + w.FLOOR, (w.OVER - 0.46, w.OVER)
        k.wall.brush, k.wall.shift = tone * 0.96, np.zeros(2)
        k.wall.quad(country.at(u, y, d[0]), country.at(u, y, d[1]), country.at(u, y + 0.72, d[1]), country.at(u, y + 0.72, d[0]), normal=s.out)


def piers(piece, inner, bare):
    """Where buttresses stand: some twenty-five metres apart, and nowhere near a tower or a gate."""
    a, d, long, _ = wall_plan.side(piece.edge)
    r, u, out = np.random.default_rng(1900 + 10 * piece.edge + inner), 13.0, []
    blocked = [((t.middle - a) @ d, 12.5) for t in TOWERS if abs(np.cross(np.append(d, 0), np.append(t.middle - a, 0))[2]) < 12]
    for at, half in ((v, h) for v, h in (((np.array(o[0]) - a) @ d, 46.0 if n in ("river", "stone") else 33.0) for n, o in wall_plan.OPENINGS.items() if abs(np.cross(np.append(d, 0), np.append(np.array(o[0]) - a, 0))[2]) < 32)):
        blocked.append((at, half))
    while u < long - 8:
        wide, top, tone = r.uniform(1.4, 2.1), r.uniform(8.6, 11.8), vec(*w.TONES[piece.edge]) * r.uniform(0.84, 1.06)
        if piece.u0 + 0.6 < u - 1.2 and u + 1.2 < piece.u1 - 0.6 and not any(abs(u - c) < half for c, half in blocked) and not any(lo - 1.8 < u < hi + 1.8 for lo, hi in bare):
            out.append((u, wide, top, tone, int(u * 10)))
        u += r.uniform(17, 34)
    return out


def near(piece, crown=True):
    k = parts.Works(6000 + 100 * piece.edge + 10 * piece.run + piece.first)
    for s, inner in zip(w.faces(piece), (True, False)):
        holes, bare, more, sag, base = wall_traits.of(piece.edge, piece.u0, piece.u1, inner)
        plain = w.campaign
        if base:
            w.campaign = lambda edge, side, make=base, own=plain: make(own(edge, side))
        try:
            w.face(k, piece, s, inner, holes, sag, bare=bare)
        finally:
            w.campaign = plain
        for u, wide, top, tone, seed in piers(piece, inner, bare):
            w.pier(k, s, u, wide, top, 0.42, tone, seed)
        for make in more:
            make(k, s, piece)
        if not inner and crown and piece.edge != 2:
            w.crown(k, piece, s)
    if piece.edge == 2:
        wall_traits.roofed(k, piece, w.faces(piece)[0])
    for u, way in ends(piece):
        close(k, piece, u, way, crown)
    return k


def tower(t):
    k = parts.Works(6900 + t.index)
    for _ in w.tower(k, t):
        pass
    return k


def far(piece, crown=True):
    """The same outline and the same colours, in few faces."""
    k = parts.Works(1)
    n = max(3, piece.count // 2)
    for s, inner in zip(w.faces(piece), (True, False)):
        base = w.campaign(piece.edge, inner)
        if piece.edge == 4:
            base = wall_traits.silt(base)
        us = np.linspace(piece.u0, piece.u1, n + 1)
        for a, b in zip(us, us[1:]):
            for y0, y1 in ((w.FOOT, 2.0), (2.0, WALK - 0.6), (WALK - 0.6, WALK)):
                shade = 0.62 if y0 > 12 else 1.0
                k.wall.brush, k.wall.shift = base((a + b) / 2, (y0 + y1) / 2) * shade, np.zeros(2)
                q = [(a, y0), (b, y0), (b, y1), (a, y1)]
                p = [s.at(*e) for e in q]
                k.wall.face(p, s.out, [(u + 0.7 * y0, -y) for u, y in q], tones=list(soiled(stains(p, WALK, 0.0, 3))))
        # The buttresses are what one sees of it from the side, however far off.
        for u, wide, top, tone, _ in piers(piece, inner, wall_traits.of(piece.edge, piece.u0, piece.u1, inner)[1]):
            half = wide / 2
            for y0, y1, d in ((-0.3, top * 0.52, 0.42), (top * 0.52, top + 0.2, 0.24)):
                k.plain(k.cut, s.frame(), (u - half, u + half), (y0, y1), (0.0, d), CUT * tone * 0.80, skip="bd", spread=0)
        if not inner and crown and piece.edge != 2:
            r = np.random.default_rng(900 + 31 * piece.edge + piece.first)
            y, d, pitch = WALK + w.FLOOR, (w.OVER - 0.46, w.OVER), piece.bay / 3
            for a, b in zip(us, us[1:]):
                w.slab(k, k.wall, s, (a, b), (y, y + 0.72), d, base((a + b) / 2, 9.0) * 0.96, "fb", 41, y + 2.2)
            for i in range(piece.count * 3):
                c = piece.u0 + pitch * (i + 0.5)
                full = w.noise([(c * 0.045, 0.0, piece.edge)], 51)[0] > 0.22
                lost = r.random() < 0.07
                # As many as `crown` draws for a tooth, or others would be lost here.
                r.random(4 if full else 2)
                if not lost:
                    half = pitch / 2 if full else 0.80
                    w.slab(k, k.wall, s, (c - half, c + half), (y + 0.72, y + 1.95), d, base(c, 9.0) * 0.97, "fb", 42, y + 2.3)
    if piece.edge == 2:
        s = w.faces(piece)[0]
        mid = Side(s.o - s.out * THICK / 2, s.along, s.out)
        y = WALK + w.FLOOR
        for way in (-1, 1):
            k.oak.brush, k.oak.shift = OAK * vec(1.5, 1.55, 1.65), np.zeros(2)
            for a, b in zip(us, us[1:]):
                q = [mid.at(a, y + 2.15, way * 2.7), mid.at(b, y + 2.15, way * 2.7), mid.at(b, y + 4.0, 0), mid.at(a, y + 4.0, 0)]
                k.oak.quad(*q, normal=mid.way(0, 2.4, way * 1.7))
                k.oak.quad(*(p - vec(0, 0.05, 0) for p in q), normal=-mid.way(0, 2.4, way * 1.7))
    for u, way in ends(piece):
        close(k, piece, u, way, crown, far=True)
    return k


def far_tower(t):
    k, ring = parts.Works(1), w.corners(t)
    middle, r = sum(ring) / 4, np.random.default_rng(300 + t.index)
    edge = min(range(len(wall_plan.RING)), key=lambda e: abs(np.cross(np.append(wall_plan.side(e)[1], 0), np.append(t.middle - wall_plan.side(e)[0], 0))[2]))
    tone = vec(*w.TONES[edge]) * r.uniform(0.92, 1.06)
    old = r.uniform(2.6, 5.4) if t.corner else (r.uniform(1.2, 3.2) if r.random() < 0.35 else 0.0)
    for e in range(4):
        a, b = ring[e], ring[(e + 1) % 4]
        out = w.unit(np.cross(b - a, w.UP))
        out = out if out @ (a - middle) > 0 else -out
        s = Side(a, b - a, out)
        levels = [w.FOOT, max(old, 2.0), 9.0, t.high - 0.9, t.high]
        for y0, y1 in zip(levels, levels[1:]):
            m, base = (k.stone, w.RUBBLE * 0.9) if old and y0 == w.FOOT else (k.wall, WALL * tone * (0.66 if y1 == t.high else 1.0))
            m.brush, m.shift = np.asarray(base, float), np.zeros(2)
            for u0, u1 in ((0, 6), (6, 12)):
                q = [(u0, y0), (u1, y0), (u1, y1), (u0, y1)]
                p = [s.at(*c) for c in q]
                m.face(p, s.out, [(u, -y) for u, y in q], tones=list(soiled(stains(p, t.high, 0.0, 3))))
        # Broader than they are, or one would not see them from there.
        for u, y in w.loops(t)[e]:
            k.dark.brush = vec(0.05, 0.043, 0.036)
            k.dark.quad(s.at(u - 0.19, y, 0.02), s.at(u + 0.19, y, 0.02), s.at(u + 0.19, y + 1.10, 0.02), s.at(u - 0.19, y + 1.10, 0.02), normal=s.out)
        for x in ((0, 0.6), (11.4, 12)):
            k.cut.brush, k.cut.shift = CUT * 0.78, np.zeros(2)
            k.cut.quad(s.at(x[0], 0, 0.02), s.at(x[1], 0, 0.02), s.at(x[1], t.high - 0.9, 0.02), s.at(x[0], t.high - 0.9, 0.02), normal=s.out)
    return k


def packed(a):
    """What the file can hold: no colour over 4, but the hue it had, and pictures that are counted from where the face is and not from
    the corner of the city, five hundred metres off."""
    c, uv, i = a["c"][:, :3], a["uv"], a["i"].astype(int)
    c /= np.maximum(c.max(1, keepdims=True) / 4.0, 1.0)
    # Every face has corners of its own, and all its triangles begin at the first of them.
    first = np.arange(len(uv))
    first[i.reshape(-1)] = np.repeat(i[:, 0], 3)
    a["uv"] = uv - 8 * np.round(uv[first] / 8)


def made(k):
    return {name: b.arrays() for name, b in k.batches.items() if b.i}


if __name__ == "__main__":
    size = lambda k: sum(len(b.i) for b in k.batches.values())
    corners = lambda k: sum(len(b.p) for b in k.batches.values())
    rows = [(p.name, near(p), far(p)) for p in wall_plan.pieces()] + [(t.name, tower(t), far_tower(t)) for t in TOWERS]
    for name, a, b in rows:
        print(name, size(a), size(b), {m: len(x.i) for m, x in a.batches.items() if x.i})
    print("near", sum(size(a) for _, a, _ in rows), "afar", sum(size(b) for *_, b in rows), "corners", sum(corners(a) for _, a, _ in rows))
