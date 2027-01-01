"""The way along the top of the wall: what one walks on, the rail towards the city, and within the towers a passage with a low door at
either end and a room between. `wall_way.py` has the measures, and the stone of the wall and of the towers is that of `wall_parts.py`.

    uv run --no-project --with numpy python scripts/wall/wall_walk.py

counts the triangles. A part has solids of its own beside its meshes. Heights count from the line of the wall, and those of a room from
the line at the middle of its tower. In the city that climbs the wall is higher or lower at the doors than there, so a corner
in a passage tells how much of that it follows: 1 at the door where the way goes on, -1 at the one where it came, and 0 in the room.
"""
import sys
from math import ceil
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE)]
sys.dont_write_bytecode = True

import wall_parts as w  # noqa: E402  (it knows the way to scripts/gates)
import wall_plan  # noqa: E402
import wall_traits  # noqa: E402
import wall_way as way  # noqa: E402
from wall_parts import CUT, OAK, RUST, UP, WALL, Side, parts, soiled, stains, vec  # noqa: E402
from wall_way import CEILING, DECK, DEEP, FLOOR, FRONT, HALF, INNER, NICHE, PORCH, PORTAL, THICK, TOP  # noqa: E402

BROAD = w.THICK / 2 + w.OVER
# Where the rail stands, and how high it is.
RAIL, HIGH = 2.27, 0.92
# The heads of the stairs along their side of the wall, as (side, from, to). They lie a little differently in the two cities
# (`stair` in scripts/tally/wallfoot.py). The one in the yard of the militia is not for everybody, and a rope hangs across it.
HEADS = ((1, 63.30, 64.66, False), (1, 408.47, 409.86, False), (1, 245.87, 247.46, True))
# The flags on the walk are as light as the slab that lay there.
FLAGS = vec(0.84, 0.82, 0.78)
SOOT = vec(0.05, 0.043, 0.036)


class Part:
    """Meshes near and far, and what stops a body, as (ring of (x, z), low, high, how much of the door it follows)."""

    def __init__(self, name, middle, seed, doors=()):
        self.name, self.middle, self.doors = name, np.asarray(middle, float), list(doors)
        self.near, self.far, self.solids = parts.Works(seed), parts.Works(1), []
        # For each mesh, from which corner on it follows a door, and how.
        self.follows = {}

    def solid(self, ring, low, high, follows=0.0):
        if way.area(ring) > 0.004 and high - low > 0.004:
            self.solids.append(([np.asarray(p, float) for p in ring], low, high, follows))

    def rises(self, k, name):
        """How much each corner of a mesh follows a door."""
        out = np.zeros(len(k.batches[name].p))
        for first, last, end, sign in self.follows.get((id(k), name), ()):
            p = np.array(k.batches[name].p[first:last])[:, [0, 2]] - end.o
            out[first:last] = sign * np.clip((p @ end.out - PORTAL) / (FRONT - PORTAL), 0.0, 1.0)
        return out


def flat(k, m, ring, y, base, up=True, tile=1.5, probe=0.0, tone=None):
    """A level face with corners every `tile` metres, so that it can have shade."""
    ring = [np.asarray(p, float) for p in ring]
    low, high = np.min(ring, 0), np.max(ring, 0)
    counts = [max(1, round((b - a) / tile)) for a, b in zip(low, high)]
    xs, zs = (np.linspace(a, b, n + 1) for a, b, n in zip(low, high, counts))
    for a, b in zip(xs, xs[1:]):
        for c, d in zip(zs, zs[1:]):
            cell = ring
            for normal, reach in (((-1, 0), -a), ((1, 0), b), ((0, -1), -c), ((0, 1), d)):
                cell = way.clip(cell, normal, reach) if len(cell) > 2 else []
            if way.area(cell) < 1e-3:
                continue
            p = [vec(x, y, z) for x, z in cell]
            m.brush, m.shift = np.asarray(base, float), np.zeros(2)
            m.face(p, UP if up else -UP, [(q[0], q[2]) for q in p], tones=[tone(q) for q in p] if tone else None, probes=[q + (UP if up else -UP) * probe for q in p] if probe else None)


# The walk.


def along(edge):
    a, d, _, n = wall_plan.side(edge)
    return lambda u, v: a + d * u + n * v


def trodden(edge):
    """Four hundred years of boots have gone along the middle. Rain stands by the battlements, and something green there."""
    place = along(edge)
    a, d, _, n = wall_plan.side(edge)

    def tone(p):
        q = np.array((p[0], p[2])) - a
        u, v = q @ d, q @ n
        worn = 1.0 - 0.34 * min(abs(v - 0.15) / 2.2, 1.0) ** 1.6
        patch = 0.10 * w.noise([(u * 0.16, v * 0.5, edge)], 61)[0]
        return (worn + patch) * (vec(0.93, 1.0, 0.90) if v < -1.5 else vec(1, 1, 1))

    return tone


def deck(part, piece):
    """The slab on the wall, that stands out over both its faces. Where a tower stands it ends in the thickness of its walls, and its middle
    before the porch, which has a floor of its own."""
    place, towers = along(piece.edge), way.near(piece.edge, 0.0)
    tone = trodden(piece.edge)
    us = sorted({*np.linspace(piece.u0, piece.u1, piece.count * 4 + 1)})
    for v0, v1, short in ((-BROAD, -1.30, 5.5), (-1.30, -0.45, FRONT - 0.15), (-0.45, 0.45, FRONT - 0.15), (0.45, 1.30, FRONT - 0.15), (1.30, BROAD, 5.5)):
        for a, b in zip(us, us[1:]):
            for p, q in w.outside((a, b), [(c - short, c + short) for c, _ in towers]):
                ring = [place(p, v0), place(q, v0), place(q, v1), place(p, v1)]
                flat(part.near, part.near.paving, ring, DECK, FLAGS, tile=9, tone=tone)
                for v, out in ((v0, -1), (v1, 1)):
                    if abs(abs(v) - BROAD) < 1e-6:
                        rim(part.near, piece.edge, p, q, v, out)


def rim(k, edge, a, b, v, out):
    """The edge of the slab, and what of its underside stands out from the wall."""
    place, n = along(edge), vec(*np.insert(wall_plan.side(edge)[3], 1, 0)) * out
    at = lambda u, v, y: vec(*np.insert(place(u, v), 1, y))
    k.paving.brush, k.paving.shift = FLAGS * 0.74, np.zeros(2)
    low, back = w.WALK, out * w.THICK / 2
    k.paving.face([at(a, v, low), at(b, v, low), at(b, v, DECK), at(a, v, DECK)], n, [(a, -low), (b, -low), (b, -DECK), (a, -DECK)])
    k.paving.brush = FLAGS * 0.50
    k.paving.face([at(a, v, low), at(b, v, low), at(b, back, low), at(a, back, low)], -UP, [(a, 0), (b, 0), (b, w.OVER), (a, w.OVER)])


def heads(edge):
    return [(a, b, rope) for e, a, b, rope in HEADS if e == edge]


def rail(part, piece):
    """A rail of wood towards the city, with a gap where a stair comes up. On the side in the north there are boards towards the country
    too, for the battlements fell there and the roof stands on posts."""
    k, place = part.near, along(piece.edge)
    city, _ = w.faces(piece)
    s = Side(city.o - city.out * w.THICK / 2, city.along, city.out)
    pitch, stairs = piece.bay / 3, heads(piece.edge)
    towers = [(a, b) for a, b in way.near(piece.edge, 6.25)]
    grey = OAK * vec(1.30, 1.32, 1.36)
    marks = [piece.u0 + pitch * i for i in range(piece.count * 3 + 1)]
    last = abs(piece.u1 - max(p.u1 for p in wall_plan.pieces() if (p.edge, p.run) == (piece.edge, piece.run))) < 1e-6
    sides = [(RAIL, stairs)] + ([(-RAIL, [])] if piece.edge == 2 else [])
    for v, gaps in sides:
        shut = [*towers, *((a, b) for a, b, _ in gaps)]
        # A post at every joint of the bays, at the towers and at the gaps.
        posts = sorted({*(u for u in (marks if last else marks[:-1]) if not any(a - 0.7 < u < b + 0.7 for a, b in shut)), *(u for a, b in shut for u in (a - 0.06, b + 0.06) if piece.u0 <= u < piece.u1)})
        for u in posts:
            lean = k.r.uniform(-0.012, 0.012)
            k.beam(s.at(u, DECK - 0.02, v), s.at(u + lean, DECK + HIGH + 0.02, v + lean), 0.115, 0.115, grey * 0.94, up=s.out, chip=0, spread=0.16)
        # To the first post of the next piece, which is a mark of this one's.
        line = [*posts, *([] if last or any(a - 0.7 < piece.u1 < b + 0.7 for a, b in shut) else [piece.u1])]
        for a, b in zip(line, line[1:]):
            if any(lo < (a + b) / 2 < hi for lo, hi in shut):
                continue
            # No rail of these has lain there for more than forty years.
            fresh = vec(1.5, 1.28, 1.0) if k.r.random() < 0.08 else 1.0
            if v > 0:
                for y, high in ((HIGH - 0.05, 0.10), (0.50, 0.085)):
                    k.beam(s.at(a - 0.03, DECK + y, v), s.at(b + 0.03, DECK + y, v), 0.07, high, grey * fresh, chip=0, ends=False, spread=0.18)
            else:
                for i in range(3):
                    y = 0.05 + 0.345 * i
                    k.plain(k.oak, s.frame(0, 0, v), (a - 0.05, b + 0.05), (DECK + y, DECK + y + 0.335 + k.r.uniform(-0.01, 0.004)), (-0.022, 0.022), grey * k.r.uniform(0.78, 1.12), skip="lrd", grain=0)
            part.solid([place(a, v - 0.07), place(b, v - 0.07), place(b, v + 0.07), place(a, v + 0.07)], DECK - 0.3, DECK + (1.0 if v > 0 else 1.08))
    for a, b, rope in stairs:
        if rope and piece.u0 <= a < piece.u1:
            # The stair in the yard is the militia's: a rope with a rag on it.
            for y, slack in ((0.90, 0.10), (0.52, 0.13)):
                k.rope([s.at(a - 0.06, DECK + y, RAIL), s.at(b + 0.06, DECK + y, RAIL)], 0.019, slack=slack, parts=7)
            m = s.frame((a + b) / 2 + 0.1, DECK + 0.80, RAIL)
            k.sack.brush, k.sack.shift = vec(0.95, 0.20, 0.13), np.zeros(2)
            for out in (1, -1):
                k.sack.quad(m.at(-0.13, 0.0, 0.012 * out), m.at(0.13, -0.01, 0.012 * out), m.at(0.10, -0.34, 0.03 * out), m.at(-0.11, -0.28, 0.02 * out), normal=s.out * out)
            part.solid([place(a, RAIL - 0.05), place(b, RAIL - 0.05), place(b, RAIL + 0.05), place(a, RAIL + 0.05)], DECK - 0.3, DECK + 1.0)


def stops(part, piece):
    """The battlements, and in the north the posts of the roof and what is stored under it, where their own builders set them."""
    city, country = w.faces(piece)
    k, place = parts.Works(1), along(piece.edge)
    if piece.edge == 2:
        wall_traits.roofed(k, piece, city)
    else:
        w.crown(k, piece, country)
    for (a, b), (v0, v1), high in k.solids:
        part.solid([place(a, v0), place(b, v0), place(b, v1), place(a, v1)], DECK - 0.3, DECK + high)


def walk(piece):
    """A few bays of it. It has so few faces that it is drawn the same from everywhere."""
    part = Part(piece.name.replace("wall", "walk"), piece.middle, 7000 + 100 * piece.edge + piece.first)
    deck(part, piece)
    rail(part, piece)
    stops(part, piece)
    return part


# The towers.


class Tower:
    """What is within one of them."""

    def __init__(self, tower):
        self.tower, self.ends, self.sides = tower, way.PASSES[tower.index], way.sides(tower)
        edge = self.ends[0].edge
        self.tone = vec(*w.TONES[edge])
        room = [tower.middle + np.array(c) * INNER for c in ((0, -1), (1, 0), (0, 1), (-1, 0))]
        for e in self.ends:
            room = way.clip(room, e.out, e.o @ e.out + PORTAL)
        self.room = room
        self.part = Part(tower.name.replace("tower", "room"), tower.middle, 7900 + tower.index, self.ends)

    def faces(self):
        """The walls of the room: for each side of the tower what of it can be seen in there, as (the side, from, to along it)."""
        for side in self.sides:
            on = [side.u(p) for p in self.room if abs(side.depth(p) - THICK) < 1e-6]
            yield side, min(on), max(on)

    def portal(self, end):
        """The wall round a passage in the room, as (from, to across the way)."""
        on = [end.of(p)[1] for p in self.room if abs(end.of(p)[0] - PORTAL) < 1e-6]
        return min(on), max(on)


def over(y):
    return FLOOR + y


def gabled(k, s, v, y, arch, base, seed, ridge=None):
    """A wall with an arched door in it, from `v[0]` to `v[1]`, up to a level line or to a ridge."""
    spring, top = y[0] + 0.0, y[1]
    door = arch.y
    step = 1.6
    for a, b in ((v[0], -HALF), (HALF, v[1])):
        if b - a > 0.02:
            parts.coursed(k, s, (a, b), (spring, door), base, step=step, seed=seed, top=top + 1, foot=FLOOR, most=2, clear=0.06)
    line = (lambda u: top + (ridge - top) * (1 - abs(u) / v[1])) if ridge else None
    for a, b in ((v[0], -HALF), (-HALF, 0.0), (0.0, HALF), (HALF, v[1])):
        if b - a > 0.02:
            inner = abs(a + b) / 2 < HALF
            parts.coursed(k, s, (a, b), (door, ridge or top), base, step=0.4 if inner else step, seed=seed, top=top + 1, most=2, clear=0.06,
                          low=(lambda u: arch.high(u, 0.16)) if inner else None, high=line)


def dressed(k, s, arch, foot, deep, n=9, wide=0.27):
    """The cut stones round a door: those of its arch and those of its legs."""
    parts.ring(k, s, arch, (0.0, wide), (-deep, 0.028), n, CUT * 0.84, uneven=0.010)
    for side in (-1, 1):
        y, i = foot, 0
        while y < arch.y - 0.05:
            h = k.r.uniform(0.30, 0.46)
            h = arch.y - y if arch.y - y - h < 0.22 else h
            far = (0.36, 0.22)[i % 2] + k.r.uniform(-0.03, 0.03)
            k.plain(k.cut, s.frame(), sorted((side * HALF, side * (HALF + far))), (y + 0.004, y + h - 0.004), (-deep, 0.026), CUT * 0.82, skip="bud" + ("r" if side > 0 else "l"), spread=0.13)
            y, i = y + h, i + 1


def porch(t, end, sign):
    """The door that one goes in by, in a porch of stone that stands before the corner of the tower, and the passage behind it."""
    k, far = t.part.near, t.part.far
    before = {(id(m), name): len(b.p) for m in (k, far) for name, b in m.batches.items()}
    base, seed = WALL * t.tone * 0.98, 7100 + 10 * t.tower.index + (sign > 0)
    # `u` runs to the city, and `d` out along the way.
    s = Side(vec(*np.insert(end.o, 1, 0)), vec(*np.insert(end.city, 1, 0)), vec(*np.insert(end.out, 1, 0)))
    arch = parts.Segment(over(way.ARCH[0]), HALF, way.ARCH[1])
    front = s.moved(FRONT)
    gabled(k, front, (-PORCH, PORCH), (DECK - 0.30, over(way.EAVE)), arch, base, seed, over(way.RIDGE))
    dressed(k, front, arch, DECK - 0.02, 0.34)
    # The way in, its vault and its floor.
    # It lies a little behind the stones of the arches, that have joints between them.
    parts.vault(k, s, parts.Segment(arch.y, HALF + 0.012, way.ARCH[1] + 0.012), (PORTAL + 0.24, FRONT - 0.25), base * 0.80, n=8, step=1.1)
    for side in (-1, 1):
        face = Side(s.at(side * HALF, 0, 0), s.out, -s.along * side)
        parts.coursed(k, face, (PORTAL + 0.28, FRONT - 0.30), (FLOOR - 0.35, arch.y), base * 0.80, step=1.1, seed=seed + 2, top=arch.y + 1, foot=FLOOR, most=2)
        # Its walls outside, back to the face of the tower.
        outer = Side(s.at(side * PORCH, 0, 0), s.out, s.along * side)
        p = end.at(0, side * PORCH)
        hits = [(f.a - p) @ f.out / (end.out @ f.out) for f in t.sides if end.out @ f.out > 0.1]
        back = min(hits)
        if FRONT - back > 0.05:
            parts.coursed(k, outer, (back - 0.05, FRONT), (DECK - 0.30, over(way.EAVE)), base, step=1.2, seed=seed + 4, top=over(way.EAVE) + 1, foot=DECK, most=2)
            far.wall.brush, far.wall.shift = base * 0.84, np.zeros(2)
            far.wall.quad(outer.at(back - 0.05, DECK - 0.3), outer.at(FRONT, DECK - 0.3), outer.at(FRONT, over(way.EAVE)), outer.at(back - 0.05, over(way.EAVE)), normal=outer.out)
        # Slabs of stone for a roof.
        drop = (way.RIDGE - way.EAVE) / PORCH
        cuts = np.linspace(min(back, FRONT - 0.9) - 0.15, FRONT + 0.14, 4)
        edge_ = PORCH + 0.13
        line = lambda v: over(way.RIDGE) + 0.02 - drop * v
        for n_, (a, b) in enumerate(zip(cuts, cuts[1:])):
            k.tint(k.cut, CUT * 0.66, 0.12)
            lift = 0.012 * (n_ % 2)
            top = [s.at(side * v, line(v) + 0.09 + lift, d) for v, d in ((0.0, a), (0.0, b), (edge_, b), (edge_, a))]
            under = [q - UP * (0.09 + lift) for q in top]
            k.cut.quad(*top, normal=s.way(side * drop, 1, 0))
            k.cut.quad(under[3], under[2], top[2], top[3], normal=s.along * side)
            k.cut.quad(*(s.at(side * v, line(v), d) for v, d in ((PORCH, a), (PORCH, b), (edge_, b), (edge_, a))), normal=-UP)
            if n_ == 2:
                k.cut.quad(under[1], under[2], top[2], top[1], normal=s.out)
                k.cut.quad(*(s.at(side * v, line(v), d) for v, d in ((0.0, FRONT), (0.0, b), (edge_, b), (edge_, FRONT))), normal=-UP)
        far.cut.brush, far.cut.shift = CUT * 0.56, np.zeros(2)
        far.cut.quad(*(s.at(side * v, line(v) + 0.09, d) for v, d in ((0.0, cuts[0]), (0.0, cuts[-1]), (edge_, cuts[-1]), (edge_, cuts[0]))), normal=s.way(side * drop, 1, 0))
    far.wall.brush, far.wall.shift = base * 0.84, np.zeros(2)
    gable = [(-PORCH, DECK - 0.3), (PORCH, DECK - 0.3), (PORCH, over(way.EAVE)), (0, over(way.RIDGE)), (-PORCH, over(way.EAVE))]
    far.wall.face([front.at(*q) for q in gable], front.out, [(u, -y) for u, y in gable])
    far.dark.brush = SOOT
    far.dark.quad(*(front.at(u, y, 0.02) for u, y in ((-HALF, DECK), (HALF, DECK), (HALF, arch.y + 0.2), (-HALF, arch.y + 0.2))), normal=front.out)
    # Flags, a little hollow, from the walk to the room, and the sill of the door.
    cuts = np.linspace(PORTAL, FRONT - 0.16, 5)
    for a, b in zip(cuts, cuts[1:]):
        for v0, v1, tone in ((-HALF, -0.24, 0.80), (-0.24, 0.24, 0.94), (0.24, HALF, 0.80)):
            k.paving.brush, k.paving.shift = FLAGS * tone * k.r.uniform(0.92, 1.05), np.zeros(2)
            k.paving.face([s.at(v0, FLOOR, a), s.at(v1, FLOOR, a), s.at(v1, FLOOR, b), s.at(v0, FLOOR, b)], UP, [(a, v0), (a, v1), (b, v1), (b, v0)])
    k.plain(k.cut, s.frame(), (-HALF, HALF), (DECK - 0.3, FLOOR + 0.004), (FRONT - 0.16, FRONT + 0.10), CUT * 0.72, skip="bdlr")
    # The leaf stands open against the wall on the side of the country, and nobody has shut it for years.
    hung = Side(s.at(-HALF + 0.03, 0, 0), s.out, s.along)
    a0, wide, n = FRONT - 0.42 - 2 * HALF + 0.08, 2 * HALF - 0.08, 6
    for i in range(n):
        a, b = a0 + wide * i / n, a0 + wide * (i + 1) / n
        k.tint(k.oak, OAK * k.r.uniform(0.8, 1.15), 0.05)
        k.oak.quad(hung.at(a + 0.004, FLOOR + 0.03, 0.045), hung.at(b - 0.004, FLOOR + 0.03, 0.045), hung.at(b - 0.004, arch.y - 0.02, 0.045), hung.at(a + 0.004, arch.y - 0.02, 0.045), normal=hung.out)
    for x, turn in ((a0, -1), (a0 + wide, 1)):
        k.oak.quad(hung.at(x, FLOOR + 0.03, -0.03), hung.at(x, FLOOR + 0.03, 0.045), hung.at(x, arch.y - 0.02, 0.045), hung.at(x, arch.y - 0.02, -0.03), normal=s.out * turn)
    for y in (0.42, 1.38):
        k.plain(k.iron, hung.frame(0, over(y), 0.045), (a0 + 0.10, a0 + wide), (-0.035, 0.035), (0.0, 0.012), RUST * 0.9, skip="b")
    for m in (k, far):
        for name, b in m.batches.items():
            first = before[id(m), name]
            if len(b.p) > first:
                t.part.follows.setdefault((id(m), name), []).append((first, len(b.p), end, sign))
    # And from within.
    back = Side(s.at(0, 0, PORTAL), -s.along, -s.out)
    v0, v1 = t.portal(end)
    inside(k, back, (-v1, -v0), arch, base * 0.86, seed + 6)
    # What stops a body there.
    ring = lambda v0, v1, a, b: [end.at(a, v0), end.at(b, v0), end.at(b, v1), end.at(a, v1)]
    for side in (-1, 1):
        t.part.solid(ring(*sorted((side * HALF, side * PORCH)), PORTAL, FRONT), DECK - 0.6, over(way.RIDGE), sign)
    # Whoever steps up on its floor is lifted by 0.22 m before they go on (`step_up` in `src/controller.rs`), and has to have room for that.
    t.part.solid(ring(-PORCH, PORCH, PORTAL, FRONT), over(sum(way.ARCH)), over(way.RIDGE), sign)
    cuts = np.linspace(PORTAL, FRONT, 9)
    for a, b in zip(cuts, cuts[1:]):
        t.part.solid(ring(-PORCH, PORCH, a, b), FLOOR - 0.5, FLOOR, sign * ((a + b) / 2 - PORTAL) / (FRONT - PORTAL))


def inside(k, s, v, arch, base, seed):
    """The wall of the room with the door of a passage in it. It is not in the middle of that wall where the way does not go straight at the
    corner."""
    parts.coursed(k, s, (v[0], -HALF), (FLOOR, arch.y), base, step=1.2, seed=seed, top=over(CEILING) + 1, foot=FLOOR, most=2, clear=0.05) if v[0] < -HALF - 0.01 else None
    parts.coursed(k, s, (HALF, v[1]), (FLOOR, arch.y), base, step=1.2, seed=seed, top=over(CEILING) + 1, foot=FLOOR, most=2, clear=0.05) if v[1] > HALF + 0.01 else None
    marks = sorted({max(v[0], -HALF), 0.0, min(v[1], HALF), *v})
    for a, b in zip(marks, marks[1:]):
        inner = abs(a + b) / 2 < HALF
        parts.coursed(k, s, (a, b), (arch.y, over(CEILING)), base, step=0.36 if inner else 1.2, seed=seed, top=over(CEILING) + 1, most=2, clear=0.05, low=(lambda u: arch.high(min(max(u, -HALF), HALF), 0.14)) if inner else None)
    parts.ring(k, s, arch, (0.0, 0.25), (-0.28, 0.022), 9, CUT * 0.74, uneven=0.008)
    for side in (-1, 1):
        y = FLOOR
        for i, h in enumerate((0.46, 0.40, 0.50, arch.y - FLOOR - 1.36)):
            far = min((0.34, 0.20)[i % 2], abs(v[0] if side < 0 else v[1]) - HALF - 0.01)
            k.plain(k.cut, s.frame(), sorted((side * HALF, side * (HALF + max(far, 0.02)))), (y + 0.003, y + h - 0.003), (-0.28, 0.02), CUT * 0.70, skip="bud" + ("r" if side > 0 else "l"), spread=0.13)
            y += h


def walls(t):
    """The walls of the room, and in them niches that one steps into, each with a window."""
    k, base = t.part.near, WALL * t.tone * 0.84
    for n, (side, u0, u1) in enumerate(t.faces()):
        spots = way.NICHES[side.kind]
        s = Side(vec(*np.insert(side.at(0, THICK), 1, 0)), vec(*np.insert(side.way, 1, 0)), -vec(*np.insert(side.out, 1, 0)))
        holes = [(u - NICHE, u + NICHE, FLOOR, over(TOP)) for u in spots]
        assert all(u0 + 0.05 < a and b < u1 - 0.05 for a, b, *_ in holes), (t.tower.name, n, side.kind, u0, u1, holes)
        seed = 7500 + 10 * t.tower.index + n
        parts.coursed(k, s, (u0, u1), (FLOOR, over(CEILING)), base, holes, 1.5, seed, over(CEILING) + 1.2, FLOOR, most=2, clear=0.04)
        half, wide, y0, y1 = way.SLIT[side.kind]
        for a, b, *_ in holes:
            c = (a + b) / 2
            # A lintel of oak, and the two sides, the back, the floor and the ceiling of the niche.
            k.plain(k.oak, s.frame(c, over(TOP), 0), (-NICHE - 0.20, NICHE + 0.20), (-0.01, 0.20), (-0.20, 0.025), OAK * 0.95, skip="bu", grain=0)
            for x, turn in ((a, 1), (b, -1)):
                face = Side(s.at(x, 0, 0), -s.out, s.along * turn)
                parts.coursed(k, face, (0, DEEP), (FLOOR, over(TOP)), base * 0.96, step=1.2, seed=seed + 1, top=over(TOP) + 1, foot=FLOOR, most=2)
            behind = s.moved(-DEEP)
            hole = (c - wide, c + wide, over(y0) - 0.12, over(y1) + 0.05)
            parts.coursed(k, behind, (a, b), (FLOOR, over(TOP)), base, [hole], 1.3, seed + 2, over(TOP) + 1, FLOOR, most=2)
            k.wall.brush, k.wall.shift = base * 0.72, np.zeros(2)
            k.wall.quad(s.at(a, over(TOP), 0), s.at(b, over(TOP), 0), s.at(b, over(TOP), -DEEP), s.at(a, over(TOP), -DEEP), normal=-UP)
            k.paving.brush, k.paving.shift = FLAGS * 0.74, np.zeros(2)
            k.paving.face([s.at(a, FLOOR, 0), s.at(b, FLOOR, 0), s.at(b, FLOOR, -DEEP), s.at(a, FLOOR, -DEEP)], UP, [(a, 0), (b, 0), (b, DEEP), (a, DEEP)])
            # The window, which gets narrower outwards.
            into, out = -DEEP, -THICK
            lo, hi = (c - wide, c + wide, hole[2], hole[3]), (c - half, c + half, over(y0), over(y1))
            for p, q, normal, tone in (
                ((0, 2), (0, 3), (1, 0), 0.94), ((1, 2), (1, 3), (-1, 0), 0.94), ((0, 2), (1, 2), (0, 1), 1.10), ((0, 3), (1, 3), (0, -1), 0.72),
            ):
                k.tint(k.cut, CUT * tone, 0.05)
                corner = lambda e, d, which: s.at(which[e[0]], which[e[1]], d)
                points = [corner(p, into, lo), corner(q, into, lo), corner(q, out, hi), corner(p, out, hi)]
                # Light comes in through it, which a corner in the crack between two stones cannot tell.
                k.cut.face(points, s.way(*normal, 0), [(0, 0), (1, 0), (1, 0.5), (0, 0.5)], probes=[q_ + s.way(*normal, 0) * 0.05 for q_ in points])
    flat(k, k.paving, t.room, FLOOR, FLAGS * 0.80, tile=1.4)
    flat(k, k.oak, t.room, over(CEILING), OAK * 0.62, up=False, tile=2.2)
    solids(t)


def beams(t):
    """What carries the floor of the loft: two beams from one side of the way to the other, and joists on them."""
    k, end = t.part.near, t.ends[1]
    # Square to the way out, whichever way that goes.
    f = lambda s_, v, y: vec(*np.insert(end.at(s_, v), 1, over(CEILING) + y))

    def reach(line):
        """From where to where a line is within the room, as `p + w * (from, to)`."""
        (p, e), lo, hi = line, -99.0, 99.0
        for a, b in zip(t.room, [*t.room[1:], t.room[0]]):
            n = np.array(((b - a)[1], -(b - a)[0]))
            n = n if n @ (a - t.tower.middle) > 0 else -n
            slope, room = e @ n, (a - p) @ n
            if abs(slope) < 1e-9:
                lo, hi = (lo, hi) if room > 0 else (0.0, 0.0)
            elif slope > 0:
                hi = min(hi, room / slope)
            else:
                lo = max(lo, room / slope)
        return lo, hi

    for s_ in (-1.7, 1.7):
        a, b = reach((end.at(s_, 0), end.city))
        if b - a > 1:
            k.beam(f(s_, a - 0.1, -0.30), f(s_, b + 0.1, -0.30), 0.26, 0.28, OAK * 0.95, chip=0.02)
    for v in np.arange(-4.5, 4.6, 0.9):
        a, b = reach((end.at(0, v), end.out))
        if b - a > 0.8:
            k.beam(f(a - 0.1, v, -0.08), f(b + 0.1, v, -0.08), 0.13, 0.15, OAK * 0.85, chip=0, ends=False)


def solids(t):
    """The tower under its floor and over its ceiling, and its walls between, which are open at the doors and at the niches."""
    part, ring = t.part, [s.a for s in t.sides]
    part.solid(t.room, FLOOR - 0.5, FLOOR)
    part.solid(ring, over(CEILING), t.tower.high + 5.7)
    low, high = FLOOR - 0.5, over(CEILING)
    for side in t.sides:
        marks = [0.0, *(e for u in way.NICHES[side.kind] for e in (u - NICHE, u + NICHE)), 12.0]
        band = way.clip(ring, -side.out, -(side.a @ side.out - THICK))
        cut = lambda p, a, b: way.clip(way.clip(p, -side.way, -(side.a @ side.way + a)), side.way, side.a @ side.way + b)
        for a, b in zip(marks[::2], marks[1::2]):
            whole = [cut(band, a, b)]
            for end in (d for d in side.doors if d):
                # All of it but the passage.
                whole = [q for p in whole for v in (-1, 1) for q in [way.clip(p, -end.city * v, -(end.o @ end.city * v + HALF))] if way.area(q) > 0.004] if any(
                    abs(end.of(c)[1]) < HALF + 0.01 or end.of(c)[0] > 3 for c in whole[0]
                ) and crosses(whole[0], end) else whole
            for p in whole:
                part.solid(p, low, high)
        for a, b in zip(marks[1::2], marks[2::2]):
            thin = way.clip(cut(band, a, b), -side.out, -(side.a @ side.out - (THICK - DEEP)))
            part.solid(thin, low, high)
            part.solid(cut(band, a, b), low, FLOOR)
            part.solid(cut(band, a, b), over(TOP), high)
    # The corners beside the passages, behind the walls.
    for end in t.ends:
        room = way.clip([t.tower.middle + np.array(c) * (INNER + 0.01) for c in ((0, -1), (1, 0), (0, 1), (-1, 0))], -end.out, -(end.o @ end.out + PORTAL))
        for v in (-1, 1):
            part.solid(way.clip(room, -end.city * v, -(end.o @ end.city * v + HALF)), low, high)


def crosses(ring, end):
    """Whether a passage goes through a piece of a wall."""
    for normal, reach in ((end.city, end.o @ end.city + HALF), (-end.city, -(end.o @ end.city) + HALF), (-end.out, -(end.o @ end.out + 2.0))):
        ring = way.clip(ring, normal, reach) if len(ring) > 2 else []
    return way.area(ring) > 0.004


# What stands in the rooms.


def furnish(t):
    """The corners where nobody goes through: in every other tower the watch sits, and in the others lies what the wall is held with."""
    k, free = t.part.near, [(c, side) for side in t.sides for c, door in zip((side.a, side.b), side.doors) if door is None]
    seen, spots = set(), []
    for c, _ in free:
        key = tuple(np.round(c, 2))
        if key not in seen:
            seen.add(key)
            spots.append(c)
    spots.sort(key=lambda c: -((c - t.tower.middle) @ t.ends[0].city))
    things = ((table, bunk), (hoardings, stones))[t.tower.index % 2]
    for c, thing in zip(spots, things):
        # A frame with its back in the corner: X across, Z out into the room.
        out = (t.tower.middle - c) / np.linalg.norm(t.tower.middle - c)
        f = parts.Frame()
        f.o, f.z, f.y = vec(*np.insert(t.tower.middle - out * INNER, 1, FLOOR)), vec(*np.insert(out, 1, 0)), UP
        f.x = np.cross(f.y, f.z)
        thing(t, k, f)


def stand(t, f, x, z, high):
    """A thing that one walks round."""
    t.part.solid([f.at(a, 0, b)[[0, 2]] for a, b in ((x[0], z[0]), (x[1], z[0]), (x[1], z[1]), (x[0], z[1]))], FLOOR - 0.1, over(high))


def table(t, k, f):
    """A table on trestles, a bench, dice and two cups."""
    z = 1.75
    for i in range(3):
        k.plain(k.oak, f, (-0.85, 0.85), (0.72, 0.77), (z - 0.36 + 0.245 * i, z - 0.12 + 0.245 * i), OAK * 1.35, skip="", grain=0)
    for x in (-0.62, 0.62):
        for e in (-1, 1):
            k.beam(f.at(x, 0.0, z + 0.34 * e), f.at(x, 0.72, z + 0.10 * e), 0.07, 0.07, OAK, chip=0)
    k.plain(k.oak, f, (-0.95, 0.95), (0.42, 0.47), (z - 0.98, z - 0.68), OAK * 1.2, grain=0)
    for x in (-0.75, 0.75):
        k.plain(k.oak, f, (x - 0.04, x + 0.04), (0.0, 0.42), (z - 0.95, z - 0.71), OAK * 0.9, skip="ud")
    for x, e in ((-0.42, 0.06), (0.30, -0.14)):
        k.lathe(k.stone, f.on(x, 0.77, z + e), [(0.0, 0.0), (0.042, 0.0), (0.050, 0.05), (0.040, 0.11), (0.032, 0.11), (0.030, 0.03)], 8)
    for x, e in ((0.02, 0.1), (0.07, 0.03)):
        k.plain(k.plaster, f.on(x, 0.77, z + e, 30 + 400 * x), (-0.009, 0.009), (0, 0.018), (-0.009, 0.009), (1.0, 0.95, 0.85), skip="d")
    stand(t, f, (-0.95, 0.95), (z - 0.98, z + 0.40), 0.80)


def bunk(t, k, f):
    """A bed of boards with a blanket, and spears against the wall."""
    z = 1.72
    k.plain(k.oak, f, (-1.0, 1.0), (0.30, 0.38), (z - 0.45, z + 0.40), OAK * 1.0, grain=0)
    for x in (-0.92, 0.92):
        for e in (z - 0.38, z + 0.33):
            k.plain(k.oak, f, (x - 0.045, x + 0.045), (0.0, 0.52), (e - 0.045, e + 0.045), OAK * 0.9, skip="d")
    k.plain(k.sack, f, (-0.95, 0.95), (0.38, 0.47), (z - 0.40, z + 0.35), (1.0, 0.92, 0.75), skip="d")
    k.plain(k.sack, f, (-0.30, 0.97), (0.44, 0.50), (z - 0.43, z + 0.385), (0.30, 0.36, 0.50), skip="d")
    k.plain(k.sack, f, (-0.90, -0.55), (0.47, 0.56), (z - 0.28, z + 0.22), (1.35, 1.25, 1.05), skip="d")
    stand(t, f, (-1.02, 1.02), (z - 0.48, z + 0.43), 0.56)
    k.beam(f.at(-0.62, 1.62, 0.66), f.at(0.62, 1.62, 0.66), 0.07, 0.10, OAK, chip=0)
    for x in (-0.40, -0.14, 0.12, 0.38):
        k.pole(f.at(x, 0.02, 0.95), f.at(x + 0.02, 2.05, 0.60), 0.017, OAK * 1.6, n=5, thin=1.0)
        k.lathe(k.iron, parts.Frame().on(*f.at(x + 0.023, 2.03, 0.603)), [(0.0, 0.0), (0.020, 0.0), (0.032, 0.07), (0.0, 0.26)], 4)


def hoardings(t, k, f):
    """Panels of boards on edge, that are hung out over the country when somebody comes."""
    for j in range(6):
        k.plain(k.oak, f, (-1.05 + k.r.uniform(-0.1, 0.1), 1.05 + k.r.uniform(-0.1, 0.1)), (0.01, 1.42 + k.r.uniform(-0.08, 0.1)), (1.15 + 0.11 * j, 1.205 + 0.11 * j), OAK * k.r.uniform(0.8, 1.6), skip="d", grain=0)
    for x in (-0.95, 0.95):
        k.pole(f.at(x, 0.0, 1.95), f.at(x * 0.98, 1.35, 1.80), 0.045, OAK * 1.1, n=6)
    stand(t, f, (-1.18, 1.18), (1.05, 1.98), 1.45)


def stones(t, k, f):
    """What is thrown from the wall, in three baskets, and a heap of it on the floor."""
    for x, z, r in ((-0.55, 1.35, 0.36), (0.38, 1.22, 0.34), (0.05, 1.98, 0.35)):
        g = f.on(x, 0, z)
        k.barrel(g, r, 0.52, OAK * vec(1.5, 1.3, 1.0), n=12, solid=False)
        k.heap(k.stone, g.on(0, 0.44, 0), (r * 0.95, r * 0.95), 0.20, w.RUBBLE * 0.9, n=10, rings=3, rough=0.35, seed=int(100 * (x + 2)))
    stand(t, f, (-0.95, 0.76), (0.85, 2.36), 0.60)
    k.ladder(f.at(-1.55, 0.02, 2.15), f.at(-1.25, 2.55, 1.36), 0.42, OAK * 1.2)


def room(tower):
    t = Tower(tower)
    for end, sign in zip(t.ends, (-1, 1)):
        porch(t, end, sign)
    walls(t)
    beams(t)
    furnish(t)
    return t.part


def towers():
    return [t for t in wall_plan.towers() if t.index in way.PASSES]


def pieces():
    return [p for p in wall_plan.pieces() if (p.edge, p.run) in way.STRETCH]


def leaf():
    """The gate at the foot of a stair, from where it turns: bars on two rails, as broad as the gap between the posts. It hangs shut along X."""
    part = Part("gate 1", (0, 0), 7990)
    k, wide = part.near, 0.90
    s = Side((0, 0, 0), (1, 0, 0), (0, 0, 1))
    for x in np.linspace(0.05, wide - 0.05, 7):
        k.pole(s.at(x, 0.08), s.at(x, 2.20 if 0.06 < x < wide - 0.06 else 2.16), 0.0135, (1.7, 1.45, 1.25), k.iron, n=4, thin=1.0)
    for y in (0.20, 1.12, 2.04):
        k.beam(s.at(0.0, y), s.at(wide, y), 0.025, 0.055, (1.7, 1.45, 1.25), chip=0, m=k.iron)
    k.plain(k.iron, s.frame(wide - 0.11, 1.03, 0), (-0.07, 0.07), (0, 0.19), (-0.035, 0.035), (2.0, 1.6, 1.3))
    return part


def build():
    return [walk(p) for p in pieces()] + [room(t) for t in towers()] + [leaf()]


if __name__ == "__main__":
    size = lambda k: sum(len(b.i) for b in k.batches.values())
    made = build()
    for p in made:
        print(p.name, size(p.near), size(p.far), len(p.solids), {m: len(b.i) for m, b in p.near.batches.items() if b.i})
    print("near", sum(size(p.near) for p in made), "afar", sum(size(p.far) for p in made), "solids", sum(len(p.solids) for p in made))
