"""The lane on the wall behind the bonded warehouse: the house of the merchant's hoist, which goes out over the
stair and stands on the wall of the terrace, and the open gallery where the laundress hangs her linen.
"""
from math import cos, pi, sin

import numpy as np

import cartway
import westway
import yard
from frame import OLD
from kit import UP, Mason, Side, vec

# Linen that has been washed and bleached for years. Any lighter, and it shines in the shade and at night.
WHITE = [vec(0.400, 0.368, 0.300), vec(0.350, 0.318, 0.252), vec(0.300, 0.270, 0.208)]


def sheet(k, at, ends, deep, dye, r):
    """A sheet over a line. It hangs in folds that get deeper towards the hem."""
    way = at(ends[1]) - at(ends[0])
    wide = float(np.linalg.norm(way))
    way = way / wide
    out = np.cross(way, UP)
    m, rows = max(5, round(wide / 0.10)), 3
    waves, phase, swing = r.uniform(1.5, 2.6) / 0.42, r.uniform(0, 6), r.uniform(-0.05, 0.05)
    turn = lambda i: waves * wide * i / m + phase + 0.6 * sin(1.7 * i + phase)
    size = lambda j: 0.010 + 0.032 * j / rows
    point = lambda i, j: at(ends[0] + (ends[1] - ends[0]) * i / m) - UP * deep * j / rows * (1 + 0.025 * sin(2.1 * i + phase)) + out * (size(j) * sin(turn(i)) + swing * (j / rows) ** 2)
    normal = lambda i, j: out - way * (size(j) * waves * cos(turn(i)))
    grid = [[point(i, j) for j in range(rows + 1)] for i in range(m + 1)]
    for i in range(m):
        for j in range(rows):
            quad = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            for face in (1, -1):
                k.cloth.brush, k.cloth.shift = dye / yard.CANVAS, np.zeros(2)
                # Little light gets into a fold.
                tones = [0.86 + 0.16 * face * sin(turn(a)) * (0.4 + 0.6 * b / rows) for a, b in quad]
                k.cloth.face([grid[a][b] + out * 0.003 * face for a, b in quad], out * face, [(wide * a / m, -deep * b / rows) for a, b in quad], normals=[normal(a, b) * face for a, b in quad], tones=tones)


def gallery(k, wood, h, p, y, out, r, what="linen"):
    """An open storey: posts with arched heads, a rail of boards, and the wall of the house behind. Sheets hang
    between the posts and over the rail, or there is what `cartway.py` and `westway.py` put there."""
    s, (foot, head) = h.side, y
    face, back = s.moved(out), s.moved(0.14)
    windows = [(p.a + p.wide * t, foot + 0.75, 0.8, min(1.15, head - foot - 1.0), "lattice") for t in (0.2, 0.8)]
    wood.framed(back, (p.a, p.b), (foot, head), windows, 1.4, base=p.oak * 0.8, lime=p.lime * 0.75, seed=int(r.integers(90)))
    h.panes += [(u, f, a, b, 0.14 - 0.065, 1.5) for u, f, a, b, _ in windows]
    # A door out to it, that stands open.
    wood.dark(back, (p.mid - 0.42, p.mid + 0.42), (foot + 0.05, foot + 1.95), 0.035)
    k.tint(k.oak, p.oak * 0.8, 0.1)
    for level, way in ((foot + 0.03, UP), (head - 0.02, -UP)):
        cuts = np.linspace(p.a, p.b, 5)
        for a, b in zip(cuts, cuts[1:]):
            k.oak.quad(s.at(a, level, 0.0), s.at(b, level, 0.0), s.at(b, level, out), s.at(a, level, out), normal=way)
    # The wall at each end has a face to the inside as well.
    for e, way in ((p.a, 1), (p.b, -1)):
        k.oak.brush, k.oak.shift = p.oak * 0.7, np.zeros(2)
        k.oak.quad(s.at(e + way * 0.02, foot, 0.14), s.at(e + way * 0.02, foot, out), s.at(e + way * 0.02, head + 0.05, out), s.at(e + way * 0.02, head + 0.05, 0.14), normal=s.along * way)
    wood.rail(face, (p.a, p.b), foot + 0.11, 0.24, 0.22, p.oak, 0.015)
    wood.rail(face, (p.a, p.b), head - 0.10, 0.22, 0.20, p.oak, 0.01)
    posts = np.linspace(p.a + 0.11, p.b - 0.11, 5)
    for u in posts:
        wood.stud(face, u, (foot + 0.2, head - 0.16), 0.20, 0.20, p.oak)
        for way in (-1, 1):
            if p.a < u + way * 0.3 < p.b:
                wood.brace(face, (u + way * 0.04, head - 0.72), (u + way * 0.55, head - 0.18), 0.13, 0.12, p.oak, -0.01)
    # The rail: a beam to lean on, and boards under it with gaps between them.
    wood.rail(face, (p.a, p.b), foot + 0.98, 0.12, 0.16, p.oak * 1.1, 0.02)
    x = p.a + 0.2
    while x < p.b - 0.2:
        wide = r.uniform(0.13, 0.19)
        k.tint(k.oak, p.oak * 0.95, 0.2)
        q = ((x, foot + 0.2), (x + wide, foot + 0.2), (x + wide, foot + 0.94), (x, foot + 0.94))
        for d, way in ((0.03, 1), (0.0, -1)):
            k.oak.face([face.at(*e, d) for e in q], s.out * way, [(e[0], -e[1]) for e in q])
        x += wide + r.uniform(0.05, 0.09)
    if what != "linen":
        dict(beds=cartway.beds, goods=cartway.goods, glass=westway.panes)[what](k, h, p, y, out, posts, r)
        return
    # The lines are under the beam, one in front and one farther in.
    for d, dice, share in ((-0.14, 0.95, 1.0), (-0.75, 0.6, 0.8)):
        for a, b in zip(posts, posts[1:]):
            if r.random() > dice:
                continue
            line = lambda t, a=a, b=b, d=d: face.at(a + 0.1 + (b - a - 0.2) * t, head - 0.34 - 0.05 * sin(pi * t), d)
            k.pole(line(0), line(1), 0.010, vec(0.34, 0.27, 0.19), k.batches["rope"] if "rope" in k.batches else k.rope_batch(), 4, 1.0, ends=False)
            t = r.uniform(0.04, 0.12)
            while t < 0.75:
                wide = min(r.uniform(0.34, 0.62), 0.96 - t)
                deep = min(r.uniform(0.9, 1.75), head - foot - 0.75) * share
                sheet(k, line, (t, t + wide), deep, WHITE[int(r.integers(3))] * r.uniform(0.9, 1.05), r)
                t += wide + r.uniform(0.05, 0.14)
    # Two sheets over the rail, on the side of the street.
    for u, wide in ((p.a + p.wide * r.uniform(0.12, 0.2), 1.25), (p.a + p.wide * r.uniform(0.62, 0.7), 0.95)):
        over = lambda t, u=u, wide=wide: face.at(u + wide * t, foot + 1.05, 0.13)
        sheet(k, over, (0, 1), r.uniform(0.75, 1.05), WHITE[int(r.integers(2))], r)
        k.cloth.brush, k.cloth.shift = WHITE[1] / yard.CANVAS, np.zeros(2)
        k.cloth.quad(face.at(u, foot + 1.055, -0.08), face.at(u + wide, foot + 1.055, -0.08), face.at(u + wide, foot + 1.055, 0.13), face.at(u, foot + 1.055, 0.13), normal=UP)


# The wall of the terrace beside the stair, which carries the posts (crates/cathedral-sim/src/terrain/walls.tsv).
CROWN = ((-301.0, 82.0), (-303.0, 73.0))


def hoist_house(k, h, c, r, far=False):
    """A gallery from the first storey out over the stair to a boarded house on two posts. They stand on the wall
    of the terrace, and its beam reaches over the street below. Gives its two roofs, as the rain meets them."""
    from fronts import Framer

    s, wood = h.side, Framer(k, Mason(k), True)
    local = lambda q: (h.along(q), float((np.asarray(q) - h.middle) @ np.array((s.out[0], s.out[2]))))
    (u0, d0), (u1, d1) = (local(q) for q in CROWN)
    crown = lambda u: d0 + (d1 - d0) * (u - u0) / (u1 - u0)
    top_of_wall = h.street.ground["crown"]
    oak, tiles = OLD * 0.60, vec(1, 1, 1)
    floor, eave, half, near = 2.95, 5.25, 1.6, 0.6
    inner = crown(c) - 1.35
    outer = inner + 3.5
    peak = eave + 1.55
    slim = 1.0
    tone = lambda: oak * r.uniform(0.85, 1.12)
    beam = lambda a, b, w, t, up=UP, **m: k.beam(a, b, w, t, tone(), up=up, chip=0 if far else 0.02, **m)
    # Two great beams from the wall of the house to the front of the hoist, and two under the sides of its house.
    for way in (-1, 1):
        beam(s.at(c + way * slim * 0.92, floor - 0.32, near - 0.5), s.at(c + way * slim * 0.92, floor - 0.32, outer + 0.12), 0.26, 0.32)
        beam(s.at(c + way * (half - 0.12), floor - 0.10, inner - 0.12), s.at(c + way * (half - 0.12), floor - 0.10, outer + 0.10), 0.20, 0.22)
    feet = []
    for way in (-1, 1):
        u = c + way * slim * 0.92
        d = crown(u)
        base = float(np.interp(u, *zip(*sorted(top_of_wall))))
        feet.append((u, d, base))
        beam(s.at(u, base - 0.2, d), s.at(u, floor - 0.48, d), 0.34, 0.34, s.out)
        # A block under the post, and struts out and in.
        if not far:
            k.plain(k.cut, s.frame(u, base, d), (-0.27, 0.27), (-0.05, 0.28), (-0.27, 0.27), vec(0.62, 0.52, 0.40), skip="d")
        beam(s.at(u, floor - 3.0, d + 0.1), s.at(u, floor - 0.45, outer - 0.35), 0.20, 0.24)
        beam(s.at(u, floor - 2.5, d - 0.1), s.at(u, floor - 0.45, d - 2.3), 0.18, 0.22)
    (ua, da, ya), (ub, db, yb) = feet
    # What stops a body: each post with its block, and the ties between them.
    ring = lambda corners: [e for u, d in corners for q in (s.at(u, 0, d),) for e in (q[0], q[2])]
    for u, d, base in feet:
        k.told.append(("thing", base - 0.3, floor - 0.4, *ring(((u - 0.28, d - 0.28), (u + 0.28, d - 0.28), (u + 0.28, d + 0.28), (u - 0.28, d + 0.28)))))
    k.told.append(("thing", min(ya, yb), floor - 0.4, *ring(((ua, da - 0.14), (ub, db - 0.14), (ub, db + 0.14), (ua, da + 0.14)))))
    if not far:
        # A tie and a cross between the posts.
        low = max(ya, yb) + 0.7
        beam(s.at(ua, low, da), s.at(ub, low, db), 0.18, 0.22)
        beam(s.at(ua, floor - 3.1, da), s.at(ub, floor - 3.1, db), 0.20, 0.24)
        beam(s.at(ua, low + 0.1, da), s.at(ub, floor - 3.2, db), 0.14, 0.16, s.out)
        beam(s.at(ua, floor - 3.2, da), s.at(ub, low + 0.1, db), 0.14, 0.16, s.out)
    beam(s.at(ua - 0.5, floor - 0.62 + 0.14, da), s.at(ub + 0.5, floor - 0.62 + 0.14, db), 0.26, 0.28)
    # The floor, seen from below.
    k.tint(k.oak, oak * 0.55, 0.08)
    for a, b, d in ((c - slim, c + slim, (near - 0.6, inner)), (c - half, c + half, (inner, outer))):
        cuts = np.linspace(*d, 4)
        for e, f in zip(cuts, cuts[1:]):
            k.oak.quad(s.at(a, floor - 0.02, e), s.at(b, floor - 0.02, e), s.at(b, floor - 0.02, f), s.at(a, floor - 0.02, f), normal=-UP)
            k.oak.quad(s.at(a, floor + 0.02, e), s.at(b, floor + 0.02, e), s.at(b, floor + 0.02, f), s.at(a, floor + 0.02, f), normal=UP)
    joists = [] if far else np.arange(near + 0.45, outer - 0.1, 0.62)
    for d in joists:
        w = slim if d < inner else half
        beam(s.at(c - w - 0.05, floor - 0.10, d), s.at(c + w + 0.05, floor - 0.10, d), 0.13, 0.15, ends=True)
    # The gallery: a rail of boards, posts, and a small roof.
    low = 2.05
    for way in (-1, 1):
        side = Side(s.at(c + way * slim, 0, 0), s.out, s.along * way)
        for d in np.linspace(near - 0.1, inner - 0.05, 2 if far else 4):
            wood.stud(side, d, (floor, floor + low + 0.1), 0.14, 0.14, tone())
        wood.rail(side, (near - 0.3, inner), floor + low + 0.08, 0.16, 0.15, tone())
        wood.rail(side, (near - 0.3, inner), floor + 0.98, 0.11, 0.13, tone())
        if far:
            k.oak.quad(side.at(near - 0.3, floor), side.at(inner, floor), side.at(inner, floor + 0.95), side.at(near - 0.3, floor + 0.95), normal=side.out)
        else:
            planks(k, side, (near - 0.3, inner), (floor, floor + 0.95), oak, r)
        e, crest = c + way * (slim + 0.42), floor + low + 0.95
        wood.slope(s.at(e, floor + low - 0.12, near - 0.35), s.at(e, floor + low - 0.12, inner + 0.1), s.at(c, crest, inner + 0.1), s.at(c, crest, near - 0.35), sag=0.03, step=3.0 if far else 1.6, rolls=9.0 if far else 0.7, base=tiles, seed=int(r.integers(90)))
    # The house of the hoist: boards on a frame.
    dark = lambda side, u, y: wood.dark(side, u, y, -0.05)
    for way in (-1, 1):
        side = Side(s.at(c + way * half, 0, 0), s.out, s.along * way)
        hole = [] if way < 0 or far else [(inner + 1.2, inner + 1.85, floor + 0.95, floor + 1.65)]
        wood.boards(side, (inner, outer), (floor - 0.12, eave), hole, tone()) if not far else flat(k, side, (inner, outer), (floor - 0.12, eave), oak)
        for d in (inner + 0.08, outer - 0.08):
            wood.stud(side, d, (floor - 0.1, eave), 0.18, 0.12, tone(), 0.05)
        wood.rail(side, (inner, outer), eave - 0.08, 0.18, 0.14, tone(), 0.04)
    front, rear = Side(s.at(c, 0, outer), s.along, s.out), Side(s.at(c, 0, inner), s.along, -s.out)
    gate, lintel = 0.82, floor + 1.95
    for wall, holes in ((front, [(-gate, gate, floor + 0.04, lintel)]), (rear, [(-slim + 0.1, slim - 0.1, floor, floor + low)])):
        if far:
            flat(k, wall, (-half, half), (floor - 0.12, eave), oak)
        else:
            wood.boards(wall, (-half, half), (floor - 0.12, eave), holes, tone())
        # The gable over it.
        n = 2 if far else 11
        cuts = np.linspace(-half, half, n + 1)
        for a, b in zip(cuts, cuts[1:]):
            k.tint(k.oak, oak * 0.95, 0.18)
            t = [eave + (peak - eave) * (1 - abs(v) / half) for v in (a, b)]
            if far:
                t = [eave + (peak - eave) * (1 - abs(v) / half) for v in (a, b)]
            q = [(a + 0.004, eave), (b - 0.004, eave), (b - 0.004, max(t[1], eave)), (a + 0.004, max(t[0], eave))]
            k.oak.face([wall.at(*e, 0.0) for e in q], wall.out, [(e[0], -e[1]) for e in q])
        wood.rail(wall, (-half - 0.04, half + 0.04), eave + 0.04, 0.2, 0.16, tone(), 0.04)
    if not far:
        # What one sees through the open gate: its floor, a dark wall behind and the drum of the winch.
        wood.dark(Side(s.at(c, 0, inner + 0.4), s.along, s.out), (-half, half), (floor, eave), 0.0)
        k.pole(s.at(c - 1.1, floor + 1.05, outer - 1.0), s.at(c + 1.1, floor + 1.05, outer - 1.0), 0.19, oak * 0.7, k.oak, 9, 1.0)
        for way in (-1, 1):
            beam(s.at(c + way * 1.15, floor, outer - 1.0), s.at(c + way * 1.15, floor + 1.3, outer - 1.0), 0.14, 0.18, s.out)
        # Its leaves stand open against the front.
        for way in (-1, 1):
            wood.shutter(front, way * gate, floor + 0.05, gate - 0.03, lintel - floor - 0.08, way, 148 + 14 * way, oak * 0.9)
    roofs = {}
    for way in (-1, 1):
        e = c + way * (half + 0.42)
        lower = eave - 0.30
        roofs[way] = wood.slope(s.at(e, lower, inner - 0.25), s.at(e, lower, outer + 0.55), s.at(c, peak + 0.05, outer + 0.55), s.at(c, peak + 0.05, inner - 0.25), sag=0.04, step=3.0 if far else 1.3, rolls=9.0 if far else 0.6, base=tiles, seed=int(r.integers(90)), verge="lr")
        if not far:
            for d in (outer + 0.5, inner - 0.2):
                k.beam(s.at(e, lower - 0.07, d), s.at(c, peak - 0.02, d), 0.06, 0.2, tone(), up=UP, chip=0)
    ridge_tiles(k, s, c, roofs, (inner - 0.25, outer + 0.55), tiles)
    # The beam, the wheel, the rope and a cask on its way up.
    tip, y = outer + 1.15, eave + 0.55
    beam(s.at(c, y, outer - 1.6), s.at(c, y + 0.12, tip), 0.24, 0.30)
    end = s.frame(c, y - 0.24, tip - 0.25)
    if far:
        k.beam(end.at(0, 0, 0), end.at(0, -5.2, 0), 0.05, 0.05, vec(0.3, 0.22, 0.15), up=s.out, chip=0)
        k.beam(end.at(0, -6.2, 0), end.at(0, -5.2, 0), 0.7, 0.7, oak * 0.7, up=s.out, chip=0)
        return []
    beam(s.at(c, y - 1.0, outer + 0.05), s.at(c, y - 0.08, outer + 0.8), 0.15, 0.17)
    k.pulley(end, 0.2, OLD * 0.45)
    load = end.on(0, -6.3, 0)
    k.barrel(load, 0.46, 1.15, OLD * 0.5, n=12, solid=False)
    k.oak.brush, k.oak.shift = OLD * 0.35, np.zeros(2)
    ring = [(0.43 * cos(2 * pi * j / 12), 0.43 * sin(2 * pi * j / 12)) for j in range(12)]
    k.oak.face([load.at(x, 0.0, z) for x, z in ring], -UP, ring)
    hemp = vec(0.30, 0.22, 0.145)
    knot = load.at(0, 1.95, 0)
    for a, b in ((1, 1), (-1, 1), (-1, -1), (1, -1)):
        k.rope([knot, load.at(a * 0.345, 1.1, b * 0.345), load.at(a * 0.33, 0, b * 0.33), load.at(0, -0.03, 0)], 0.026, base=hemp, n=4)
    head = end.at(0, -0.3, 0)
    k.rope([head, head - UP * 0.35, knot + UP * 0.3, knot], 0.030, base=hemp, n=4)
    k.rope([end.at(0, -0.1, -0.15), s.at(c, floor + 1.2, outer - 0.9)], 0.024, base=hemp, slack=0.05, n=4, parts=3)
    roof = lambda wide, low, high, a, b: (c - wide, c + wide, c, a, b, high, (high - low) / wide)
    return [roof(slim + 0.42, floor + 2.05 - 0.12, floor + 2.05 + 0.95, near - 0.35, inner), roof(half + 0.42, eave - 0.30, peak + 0.05, inner - 0.25, outer + 0.55)]


def ridge_tiles(k, s, c, roofs, d, base, piece=(0.8, 0.95)):
    """Half round tiles over the ridge of the two slopes in `roofs`. Their feet lie in the tiles on either side, however
    those sag. The game shows no face from behind, so past a foot that hangs in the air one sees the sky, through the
    tile itself."""
    place = lambda p: (abs(float((p - s.o) @ s.along) - c), float(p[1] - s.o[1]), float((p - s.o) @ s.out))
    rows = {way: np.array([[place(p) for p in row] for row in grid]) for way, grid in roofs.items()}
    high = lambda way, across, at: float(np.interp(at, rows[way][:, 0, 2], [np.interp(-across, -row[:, 0], row[:, 1]) for row in rows[way]]))
    m, long, at = k.tile, d[1] - d[0], 0.0
    while at < long - 0.05:
        to = min(at + k.r.uniform(*piece), long)
        k.tint(m, base, 0.18)
        rings = []
        for e, wide, over in ((at, 0.201, 0.055), (to + 0.03, 0.175, 0.042)):
            top = max(high(way, 0.0, d[0] + e) for way in (-1, 1)) + over
            ring = [(wide, high(1, wide, d[0] + e) - 0.045), (wide * 0.49, top), (-wide * 0.49, top), (-wide, high(-1, wide, d[0] + e) - 0.045)]
            rings.append([s.at(c + x, y, d[0] + e) for x, y in ring])
        p, q = rings
        ways = [s.way(x, y, 0) for x, y in ((0.95, 0.31), (0.45, 0.89), (-0.45, 0.89), (-0.95, 0.31))]
        for i in range(3):
            m.face([p[i], p[i + 1], q[i + 1], q[i]], ways[i] + ways[i + 1], [(i * 0.12, 0), (i * 0.12 + 0.12, 0), (i * 0.12 + 0.12, -0.4), (i * 0.12, -0.4)], [ways[j] for j in (i, i + 1, i + 1, i)])
        # They are closed at their ends, where one looks into them from the street.
        for ring, way in ((p, -1), (q, 1)) if to >= long else ((p, -1),):
            m.face(ring, s.out * way, [(0.12 * j, 0.0) for j in range(4)], tones=[0.55] * 4)
        at = to


def flat(k, side, u, y, base):
    k.tint(k.oak, base, 0.05)
    k.oak.quad(side.at(u[0], y[0]), side.at(u[1], y[0]), side.at(u[1], y[1]), side.at(u[0], y[1]), normal=side.out)


def planks(k, side, u, y, base, r):
    """Upright boards that are seen from both sides."""
    x = u[0]
    while x < u[1] - 0.05:
        to = min(x + r.uniform(0.2, 0.32), u[1])
        k.tint(k.oak, base, 0.2)
        q = ((x + 0.006, y[0]), (to - 0.006, y[0]), (to - 0.006, y[1]), (x + 0.006, y[1]))
        for d, way in ((0.02, 1), (-0.02, -1)):
            k.oak.face([side.at(*e, d) for e in q], side.out * way, [(e[0], -e[1]) for e in q])
        x = to
