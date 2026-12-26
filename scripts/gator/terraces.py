"""The ground of the city that climbs, and the stone that src/city sets on it, for look.py.

Ground follows crates/cathedral-sim/src/terrain, Walls src/city/terrace_wall and Steps
src/city/street_ground/steps.rs, name for name. Places in the plan are complex numbers, x + zj,
so that a turn to the upper side of a wall is a times 1j. Run by itself it compares the ground,
the buttresses and the rails of the stairs with the tables of the city.
"""
from functools import cached_property
from math import ceil, floor, sqrt
from pathlib import Path

import numpy as np

from gator import share
from town import PLAN, ROOT, area, stable

TABLES = ROOT / "crates/cathedral-sim/src/terrain"
LOWEST, HIGHEST = -1e30, 1e30
dot = lambda a, b: a.real * b.real + a.imag * b.imag
turn = lambda a, b: a.real * b.imag - a.imag * b.real
unit = lambda v: v / abs(v)
clamp = lambda v, lo, hi: min(max(v, lo), hi)


def lines(name):
    return [[complex(*map(float, p.split(","))) for p in row.split("\t")] for row in (TABLES / name).read_text().splitlines()[1:]]


def numbers(path):
    return [[float(v) for v in row.split("\t")] for row in path.read_text().splitlines()[1:]]


def chunks(items, same):
    """From where to where the items go that are each the same as the one before."""
    out, first = [], 0
    for i in range(1, len(items) + 1):
        if i == len(items) or not same(items[i - 1], items[i]):
            out.append((first, i))
            first = i
    return out


def away(p, a, b):
    return abs(p - a - (b - a) * nearest(p, a, b))


def nearest(p, a, b):
    d = b - a
    return clamp(dot(p - a, d) / dot(d, d), 0.0, 1.0)


def cross(a, b, c, d):
    whole = turn(b - a, d - c)
    return whole != 0 and 0 <= turn(c - a, d - c) / whole <= 1 and 0 <= turn(c - a, b - a) / whole <= 1


def inside(ring, p):
    odd = False
    for a, b in zip(ring, ring[1:] + ring[:1]):
        if (a.imag > p.imag) != (b.imag > p.imag) and p.real < (b.real - a.real) * (p.imag - a.imag) / (b.imag - a.imag) + a.real:
            odd = not odd
    return odd


class Ground:
    """terrain/city.rs: four nets of heights, and which of them every square metre reads."""
    NX, NZ, CELLS, CORNER = 266, 301, (726, 832), (-368.0, -484.0)

    def __init__(self):
        raw = (TABLES / "city.bin").read_bytes()
        cut = 4 * self.NX * self.NZ * 2
        self.nets = np.frombuffer(raw[:cut], "<i2").reshape(4, self.NX, self.NZ).astype(float)
        four = np.frombuffer(raw[cut:], np.uint8)
        self.number = np.stack([four >> 2 * k & 3 for k in range(4)], 1).reshape(self.CELLS)
        # Where every square around has the same number no wall has to be asked.
        same = np.ones(self.CELLS, bool)
        for i in range(-2, 3):
            for j in range(-2, 3):
                same &= np.roll(self.number, (i, j), (0, 1)) == self.number
        same[:2] = same[-2:] = same[:, :2] = same[:, -2:] = False
        self.same = same
        self.boxes, self.known = {}, {}
        for wall in lines("edges.tsv"):
            ways = [[a, b] for a, b in zip(wall, wall[1:])]
            ways[0][0] += 0.75 * unit(ways[0][0] - ways[0][1])
            ways[-1][1] += 0.75 * unit(ways[-1][1] - ways[-1][0])
            for a, b in ways:
                for i in range(floor((min(a.real, b.real) - 3.6) / 8), floor((max(a.real, b.real) + 3.6) / 8) + 1):
                    for j in range(floor((min(a.imag, b.imag) - 3.6) / 8), floor((max(a.imag, b.imag) + 3.6) / 8) + 1):
                        self.boxes.setdefault((i, j), []).append((a, b))
        self.around = sorted(((i, j) for i in range(-2, 3) for j in range(-2, 3)))

    def net(self, p):
        i, j = (int(clamp(floor(v - c), 0, n - 1)) for v, c, n in zip((p.real, p.imag), self.CORNER, self.CELLS))
        ways = self.boxes.get((floor(p.real / 8), floor(p.imag / 8)))
        if self.same[i, j] or not ways:
            return self.number[i, j]
        left = lambda a, b, q: turn(b - a, q - a) < 0
        cells = [(k, l) for k, l in ((i + a, j + b) for a, b in self.around) if 0 <= k < self.CELLS[0] and 0 <= l < self.CELLS[1]]
        middle = lambda cell: complex(cell[0] + self.CORNER[0] + 0.5, cell[1] + self.CORNER[1] + 0.5)
        for cell in sorted(cells, key=lambda cell: abs(middle(cell) - p)):
            q = middle(cell)
            if not any(left(a, b, p) != left(a, b, q) and left(p, q, a) != left(p, q, b) for a, b in ways):
                return self.number[cell]
        return self.number[i, j]

    def many(self, xz, normals=False):
        """The height at many places, as rows of x and z, and the way up from the ground there."""
        xz = np.asarray(xz, float).reshape(-1, 2)
        cell = np.clip(np.floor(xz - self.CORNER).astype(int), 0, np.array(self.CELLS) - 1)
        net = self.number[cell[:, 0], cell[:, 1]].copy()
        for k in np.flatnonzero(~self.same[cell[:, 0], cell[:, 1]]):
            net[k] = self.net(complex(*xz[k]))
        g = (np.clip(xz, (-402.5, -500), (385, 390)) - (-406, -504)) / 3
        knot = np.floor(g).astype(int)
        t = g - knot
        r = 1 - t
        w = np.stack([r**3, 3 * t**3 - 6 * t**2 + 4, -3 * t**3 + 3 * t**2 + 3 * t + 1, t**3], 1) / 6
        d = np.stack([-0.5 * r**2, (9 * t**2 - 12 * t) / 6, (-9 * t**2 + 6 * t + 3) / 6, 0.5 * t**2], 1) / 3
        out = np.zeros((3, len(xz)))
        for a in range(4):
            for b in range(4):
                at = self.nets[net, knot[:, 0] - 1 + a, knot[:, 1] - 1 + b] / 1000
                out += w[:, a, 0] * w[:, b, 1] * at, d[:, a, 0] * w[:, b, 1] * at, w[:, a, 0] * d[:, b, 1] * at
        if normals:
            up = np.stack([-out[1], np.ones(len(xz)), -out[2]], 1)
            return out[0] + 15, up / np.linalg.norm(up, axis=1, keepdims=True)
        return out[0] + 15

    def __call__(self, p):
        y = self.known.get(p)
        if y is None:
            y = self.known[p] = float(self.many([(p.real, p.imag)])[0])
        return y


class Stair:
    def __init__(self, row):
        self.foot, self.head, self.steps = complex(*row[:2]), complex(*row[2:4]), int(row[4])
        self.sides, self.heights = (row[5:7], row[7:9]), (row[9:11], row[11:13])
        self.long = abs(self.head - self.foot)
        self.way = unit(self.head - self.foot)

    def local(self, p):
        v = self.way.conjugate() * (p - self.foot)
        return v.real, v.imag

    def place(self, along, side):
        return self.foot + self.way * complex(along, side)

    @cached_property
    def outline(self):
        (a, b), (c, d) = self.sides
        return [self.place(*v) for v in ((0, a), (self.long, c), (self.long, d), (0, b))]

    def reach(self, part):
        return [f + (h - f) * part for f, h in zip(*self.sides)]

    def holds(self, p):
        along, side = self.local(p)
        left, right = self.reach(clamp(along / self.long, 0, 1))
        return -0.02 <= along <= self.long + 0.02 and left <= side <= right

    def at(self, part, side):
        left, right = self.reach(part)
        across = (side - left) / (right - left)
        foot, head = (a + (b - a) * across for a, b in self.heights)
        return foot + (head - foot) * part

    def tread(self, p):
        along, side = self.local(p)
        steps = max(self.steps, 1)
        return self.at(clamp(floor(along / self.long * steps + 0.5), 0, steps) / steps, side)


class Shoulder:
    def __init__(self, row):
        self.outline = [complex(*row[2 * i:2 * i + 2]) for i in range(4)]
        self.tops, self.stones = row[8:10], int(row[10])

    def holds(self, p):
        return all(turn(b - a, p - a) >= 0 for a, b in zip(self.outline, self.outline[1:] + self.outline[:1]))

    def height(self, p):
        a, b, _, d = self.outline
        along = lambda p: turn(p - a, d - a)
        stone = min(int(max(along(p) / along(b) * self.stones, 0)), self.stones - 1)
        return self.tops[0] + (self.tops[1] - self.tops[0]) * (stone + 0.5) / self.stones


class Faces:
    """Flat sides of four corners, with the picture laid as each builder lays it."""

    def __init__(self):
        self.laid, self.given, self.brush = [], [], (1.0, 1.0, 1.0)

    def __len__(self):
        return 4 * len(self.laid)

    def flat(self, p, span, shift=(0.0, 0.0), grain=(0j, 0j)):
        self.laid.append((*(v for q in p for v in q), span, *shift, grain[0].real, grain[0].imag, grain[1].real, grain[1].imag, *self.brush))

    def quad(self, p, uv):
        self.given.append((*(v for q in p for v in q), *(v for q in uv for v in q), *self.brush))

    def block(self, plan, y, span, seed, grain=(0j, 0j)):
        """An upright stone. Each corner of its plan has its own bottom and top."""
        h = stable(f"terrace stone {seed}")
        shift = (h % 97 * 0.05, h // 97 % 89 * 0.05)
        at = lambda i, end: (plan[i].real, y[i][end], plan[i].imag)
        for i in range(4):
            k = (i + 1) % 4
            self.flat([at(k, 0), at(i, 0), at(i, 1), at(k, 1)], span, shift, grain)
        self.flat([at(i, 1) for i in (3, 2, 1, 0)], span, shift, grain)
        self.flat([at(i, 0) for i in range(4)], span, shift, grain)

    def rows(self):
        """For every side its corners, its normal, the picture at each corner and its colour."""
        norm = lambda v: v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-12)
        out = []
        if self.laid:
            v = np.array(self.laid)
            p = v[:, :12].reshape(-1, 4, 3)
            right = norm(p[:, 1] - p[:, 0])
            normal = norm(np.cross(right, p[:, 3] - p[:, 0]))
            up = np.cross(normal, right)
            local = p - p[:, :1]
            uv = np.stack([np.einsum("nki,ni->nk", local, right), np.einsum("nki,ni->nk", local, up)], -1)
            uv = (uv + v[:, None, 13:15]) / v[:, None, 12:13]
            # The grain of a rail follows it.
            way = v[:, 17:19]
            along = np.einsum("nki,ni->nk", p[..., ::2] - v[:, None, 15:17], way) / v[:, 12:13]
            uv = np.where((np.abs(way).sum(1) > 0)[:, None, None], np.stack([uv[..., 1], along], -1), uv)
            out.append((p, normal, uv, v[:, 19:22]))
        if self.given:
            v = np.array(self.given)
            p = v[:, :12].reshape(-1, 4, 3)
            out.append((p, norm(np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])), v[:, 12:20].reshape(-1, 4, 2), v[:, 20:23]))
        if not out:
            return [np.zeros((0, 4, 3)), np.zeros((0, 3)), np.zeros((0, 4, 2)), np.zeros((0, 3))]
        return [np.concatenate(part) for part in zip(*out)]


# ---------------------------------------------------------------- terrace_wall.rs
HALF, PARAPET, HIGHEST_M, FOOT, INTO = 0.25, 1.3, 1.6, 0.4, 0.12
BESIDE, SAMPLE = (0.01, 0.35, 0.7), 0.25
PLINTH, RAIL, RAIL_THICK, BEHIND = 0.3, (0.10, 0.25), 0.125, 0.01
UPRIGHTS = ((1 / 6, 0.056), (0.5, 0.134), (5 / 6, 0.056))
ROD, POST_OF_OAK = 0.056, 0.134
OAK, TIMBER, FIELDSTONE = (2.35, 2.10, 1.80), 2.4, (3.5, 3.5, 3.5)
COPING, LIP, JOINT, STONE_M, PLAY = 0.14, 0.05, 0.006, 1.1, 0.1
POST, POST_EAVES, POST_TOP, POST_HEAD = 0.62, 0.06, 0.12, 0.24
KERB_M, KERB_PLAY, JUMP, POSTS_M, PIER_M, NARROW = 0.08, 0.06, 0.35, 1.3, 2.25, 1.65
BY_OTHER, TURN = (1.0, 0.5), 0.5
COURSE, COURSE_OUT = 0.16, (0.04, 0.13)
BUTTRESS, BUTTRESS_HEAD, BUTTRESS_FALL, BUTTRESS_CAP = (0.7, 0.4), 0.4, 0.2, 0.12
FIELD_M, DRESSED = 3.5, 2.4
# ---------------------------------------------------------------- terrace_wall/town.rs
FALL, VIEW, SHUT = 1.0, 6, (0.6, 1.0)
LEAST_KERB, LEAST_PARAPET, LEAST_RAIL = 1.8, 2.2, 3.3
RUN, CHANGE, LOW, NOTCH, ALONG, STUB, LEAST_STONE = (1.12, 4.2), (0.1, 0.05), 0.45, 0.05, 1.0, 4.0, 0.5
BY_KERB, OVER_KERB = 1.4, (0.15, 1.2)
BAY, LEAST_BAY, PROPPED, GREAT, GREAT_BUTTRESS = 6.5, 4.0, 2.0, 3.6, (1.0, 0.8)
BY_POST, PASS, CLEAR, EVEN = (0.2, 0.5), 4, 1.5, 0.25
STAIR, CLIMB = (0.3, 0.9), (0.35, 0.7)
NEAR, SQUARE = 0.06, 0.55
KERB, STONE, OPEN = "kerb", "stone", "rail"


class Leg:
    """A straight part between two joints, each a place and the way of the cut there."""

    def __init__(self, a, b):
        self.joints = a, b
        self.long, self.way = abs(b[0] - a[0]), unit(b[0] - a[0])
        self.up = self.way * 1j

    def at(self, part, out):
        a, b = self.joints
        if part <= 0:
            return a[0] + a[1] * out
        if part >= 1:
            return b[0] + b[1] * out
        return a[0] + (b[0] - a[0]) * part + self.up * out

    def spot(self, part, out, y):
        p = self.at(part, out)
        return p.real, y, p.imag

    def outline(self, span, across):
        (s, t), (low, up) = span, across
        return [self.at(*v) for v in ((s, low), (t, low), (t, up), (s, up))]

    def solid(self, span, across):
        plan = self.outline(span, across)
        if self.way.real and self.way.imag:
            return plan
        x, z = [p.real for p in plan], [p.imag for p in plan]
        return [complex(min(x), min(z)), complex(max(x), min(z)), complex(max(x), max(z)), complex(min(x), max(z))]

    def beside(self, part, side, ground):
        return [ground(self.at(part, side * (HALF + out))) for out in BESIDE]

    def highest(self, part, grounds):
        return max(self.beside(part, -1, grounds[0]) + self.beside(part, 1, grounds[1]))


def samples(long, span):
    s, t = span
    count = max(ceil((t - s) * long / SAMPLE), 1)
    return [s + (t - s) * i / count for i in range(count)] + [t]


stepped = lambda ys: any(abs(b - a) > JUMP for a, b in zip(ys, ys[1:]))


class Piece:
    """The wall under one coping stone."""

    def __init__(self, number, leg, span, edge, height, grounds):
        at = samples(leg.long, span)
        wanted = [leg.highest(part, grounds) + height for part in at]
        if stepped(wanted):
            wanted = [max(wanted)] * len(wanted)
        first, last = wanted[0], wanted[-1]
        over = max(0.0, *(y - first - (last - first) * k / (len(wanted) - 1) for k, y in enumerate(wanted)))
        self.foot = [min(y for part in at for y in leg.beside(part, side, ground)) - FOOT for side, ground in zip((-1, 1), grounds)]
        self.leg, self.span, self.edge = number, list(span), edge
        self.top = [first + over, last + over]
        self.street = [y - height for y in self.top]
        self.coping = [y + PLINTH for y in self.street] if edge == OPEN else list(self.top)
        self.course = self.bare = False

    def split(self, leg, play):
        s, t = self.span
        count = int(max(ceil(max(abs(self.top[1] - self.top[0]), abs(self.coping[1] - self.coping[0])) / play), 1))
        slant = [0.0 if (along := abs(dot(joint[1], leg.way)) * HALF) < 0.001 else (along + 0.1) / leg.long for joint in leg.joints]
        marks = [0.0] + [m for m in (k / count for k in range(1, count)) if slant[0] <= s + (t - s) * m <= 1 - slant[1]] + [1.0]
        between = lambda ends, m: ends[0] + (ends[1] - ends[0]) * m
        return [dict(span=[s + (t - s) * m for m in part], coping=[between(self.coping, m) for m in part],
                     top=[between(self.top, m) for m in part], deepest=self.deepest) for part in zip(marks, marks[1:])]

    @property
    def deepest(self):
        return min(self.foot)

    def length(self, legs):
        return legs[self.leg].long * (self.span[1] - self.span[0])

    def raise_to(self, level):
        self.edge = STONE
        self.top = [max(y, level) for y in self.top]
        self.coping = list(self.top)

    def alone(self):
        self.top = [max(self.top)] * 2
        self.coping, self.bare = list(self.top), True

    @property
    def bed(self):
        return [y - (0 if self.bare else COPING) for y in self.coping]

    def apart(self, then):
        return (self.edge == KERB) != (then.edge == KERB) or abs(self.top[1] - then.top[0]) > JUMP


def even(pieces, legs):
    lengths = [piece.length(legs) for piece in pieces]
    pairs = list(zip(pieces, pieces[1:]))
    joints = [None if a.apart(b) else LOWEST if a.edge == KERB else min(a.street[1], b.street[0]) + HIGHEST_M for a, b in pairs]
    streets, tops, copings = ([list(getattr(piece, name)) for piece in pieces] for name in ("street", "top", "coping"))
    meet(streets, lengths, joints)
    meet(tops, lengths, joints)
    meet(copings, lengths, [most if a.edge == b.edge else None for most, (a, b) in zip(joints, pairs)])
    for piece, street, top, coping in zip(pieces, streets, tops, copings):
        piece.street, piece.top, piece.coping = street, top, coping if piece.edge == OPEN else list(top)


def meet(ends, lengths, joints):
    joints = [(i, most) for i, most in enumerate(joints) if most is not None]
    for i, _ in joints:
        ends[i][1] = ends[i + 1][0] = max(ends[i][1], ends[i + 1][0])
    first = [e[1] for e in ends]
    for _ in range(4):
        before = [list(e) for e in ends]
        for i, most in joints:
            a, b = lengths[i], lengths[i + 1]
            straight = (before[i][0] * b + before[i + 1][1] * a) / (a + b)
            ends[i][1] = ends[i + 1][0] = max(min(straight, most, first[i] + 0.1), before[i][1])


def end(at, out, normal, kind):
    """Where a line ends: ("house", a, b), ("post",) or ("on", metres)."""
    if kind[0] != "house":
        return at + out * (kind[1] if kind[0] == "on" else 0.0), normal
    _, a, b = kind
    along = unit(b - a)
    square = turn(out, along)
    return at + out * (turn(a - at, along) / square + INTO / abs(square)), along / dot(along, normal)


def legs_of(line, ends):
    ways = [unit(b - a) for a, b in zip(line, line[1:])]
    joints = [end(line[0], -ways[0], ways[0] * 1j, ends[0])]
    for a, b, at in zip(ways, ways[1:], line[1:]):
        joints.append((at, (a * 1j + b * 1j) / (1 + dot(a, b))))
    joints.append(end(line[-1], ways[-1], ways[-1] * 1j, ends[1]))
    return [Leg(a, b) for a, b in zip(joints, joints[1:])]


def divide(number, leg, stops):
    spans = []
    marks = [0.0, *stops, 1.0]
    for a, b in zip(marks, marks[1:]):
        count, first = max(ceil(leg.long * (b - a) / STONE_M), 1), len(spans)
        uneven = lambda i: stable(f"terrace {number} {first + i}") % 101 * 0.0012 - 0.06
        cuts = [a] + [a + (b - a) * (i + uneven(i)) / count for i in range(1, count)] + [b]
        spans += zip(cuts, cuts[1:])
    return spans


def square(middle, way, half):
    long, wide = half
    return [middle + way * complex(s, out) for s, out in ((-long, -wide), (long, -wide), (long, wide), (-long, wide))]


class Stone:
    def __init__(self):
        self.faces, self.copings, self.oak = Faces(), Faces(), Faces()
        self.faces.brush, self.oak.brush = FIELDSTONE, OAK
        self.solids, self.floors, self.posts, self.piers = [], [], [], []

    def lay(self, leg, piece, number):
        (s, t), (c, d), (a, b) = piece.span, piece.coping, piece.bed
        for out, (start, to), (y, z), foot in ((-HALF, (t, s), (b, a), piece.foot[0]), (HALF, (s, t), (a, b), piece.foot[1])):
            along = dot(leg.at(start, out) - leg.joints[0][0], leg.way) * (1 if out > 0 else -1)
            self.faces.flat([leg.spot(start, out, foot), leg.spot(to, out, foot), leg.spot(to, out, z), leg.spot(start, out, y)], FIELD_M, (along, foot))
        self.faces.flat([leg.spot(s, HALF, a), leg.spot(t, HALF, b), leg.spot(t, -HALF, b), leg.spot(s, -HALF, a)], FIELD_M)
        if piece.bare:
            return
        joint = JOINT * 0.5 / leg.long
        span = s + joint if s > 0 else s, t - joint if t < 1 else t
        out = HALF + LIP
        self.copings.block(leg.outline(span, (-out, out)), [(a, c), (b, d), (b, d), (a, c)], DRESSED, number)
        if piece.course:
            e, f = piece.street
            y = [(e - COURSE, e), (f - COURSE, f), (f - COURSE, f), (e - COURSE, e)]
            self.copings.block(leg.outline(span, (-HALF - COURSE_OUT[0], COURSE_OUT[1] - HALF)), y, DRESSED, 7000 + number)

    def close(self, leg, which, piece):
        part, foot, head = piece.span[which], piece.deepest, piece.bed[which]
        out = HALF if which == 0 else -HALF
        self.faces.flat([leg.spot(part, -out, foot), leg.spot(part, out, foot), leg.spot(part, out, head), leg.spot(part, -out, head)], FIELD_M, (0, foot))

    def rail(self, leg, piece):
        self.grip(leg, piece.span, piece.top, 5000 + piece.leg)
        s, t = piece.span
        for part, thick in UPRIGHTS:
            low, high = (e[0] + (e[1] - e[0]) * part for e in (piece.coping, piece.top))
            self.upright(leg, s + (t - s) * part, thick, (low, high - RAIL_THICK))

    def grip(self, leg, span, tops, seed):
        a, b = tops
        c, d = a - RAIL_THICK, b - RAIL_THICK
        self.oak.block(leg.outline(span, RAIL), [(c, a), (d, b), (d, b), (c, a)], TIMBER, seed, (leg.joints[0][0], leg.way))

    def upright(self, leg, part, thick, y):
        middle = leg.at(part, sum(RAIL) * 0.5)
        self.oak.block(square(middle, leg.way, (thick * 0.5,) * 2), [(y[0] - 0.04, y[1] + 0.04)] * 4, TIMBER, 5100 + len(self.oak))

    def fill(self, leg, run):
        edge = run[0].edge
        play = KERB_PLAY if edge == KERB else PLAY
        rest = [part for piece in run for part in piece.split(leg, play)]
        while rest:
            tops, beds, count = (HIGHEST, LOWEST), (HIGHEST, LOWEST), 0
            for part in rest:
                then = [(min(low, *ends), max(high, *ends)) for (low, high), ends in ((tops, part["top"]), (beds, part["coping"]))]
                if count and any(high - low > play for low, high in then):
                    break
                (tops, beds), count = then, count + 1
            these, rest = rest[:count], rest[count:]
            foot, span = min(part["deepest"] for part in these), (these[0]["span"][0], these[-1]["span"][1])
            stone = leg.solid(span, (-HALF, HALF - (BEHIND if edge == OPEN else 0)))
            (self.floors if edge == KERB else self.solids).append((stone, (foot, beds[1])))
            if edge == OPEN:
                self.solids.append((leg.solid(span, RAIL), (tops[0] - RAIL_THICK, tops[1])))

    def has_post(self, others, at, near, top):
        return any(abs(post - at) < near and y > top - JUMP for post, y in self.posts[:others])

    def has_pier(self, at, top):
        return any(abs(pier - at) < HALF and y > top - JUMP for pier, y in self.piers)

    def set_post(self, middle, way, foot, parapet, seed):
        """The post of terrace_wall.rs. Gives the solid of it back."""
        mesh, half = self.copings, POST * 0.5
        mesh.block(square(middle, way, (half, half)), [(foot, parapet)] * 4, DRESSED, seed)
        eaves, top, wide = parapet + POST_EAVES, parapet + POST_TOP, half + LIP
        mesh.block(square(middle, way, (wide, wide)), [(parapet - COPING, eaves)] * 4, DRESSED, seed + 500)
        low, high = ([(p.real, y, p.imag) for p in square(middle, way, (h, h))] for h, y in ((wide, eaves), (POST_HEAD * 0.5, top)))
        for i in range(4):
            k = (i + 1) % 4
            mesh.flat([low[k], low[i], high[i], high[k]], DRESSED, (i, i))
        mesh.flat([high[i] for i in (3, 2, 1, 0)], DRESSED)
        return square(middle, way, (half, HALF)), (foot, top)

    def post(self, leg, which, piece, stand, corner=0.0):
        inward = leg.way if which == 0 else -leg.way
        part = piece.span[which]
        long = (piece.span[1] - piece.span[0]) * leg.long
        rise = lambda along: (piece.top[1 - which] - piece.top[which]) * along / long
        inset, up, foot = {"end": lambda: (HALF, rise(HALF), piece.deepest), "corner": lambda: (0.0, max(rise(POST * 0.25), 0.0), min(corner, piece.deepest)),
                           "joint": lambda: (0.0, 0.0, piece.deepest)}[stand]()
        middle = leg.at(part, 0.0) + inward * inset
        top = piece.top[which] + up
        self.posts.append((middle, top))
        plan, y = self.set_post(middle, leg.way, foot, top, 1000 + 2 * piece.leg + which)
        if stand == "corner":
            plan = square(middle, leg.way, (HALF, HALF))
        elif stand == "joint":
            step = POST * 0.5 / leg.long
            plan = leg.solid(((part, part + step), (part - step, part))[which], (-HALF, HALF))
        self.solids.append((plan, y))

    def buttress(self, leg, along, size, ground):
        (wide, deep), way = size, leg.way
        at = lambda s, out: leg.joints[0][0] + way * complex(along + s, out)
        back, front, half = -HALF + LIP, -HALF - deep, wide * 0.5
        high = ground(at(0.0, HALF + BESIDE[0])) - BUTTRESS_HEAD
        foot = min(ground(at(-half, front)), ground(at(half, front))) - FOOT
        head = lambda out: high - BUTTRESS_FALL * (back - out) / (back - front)
        plan = lambda half, front: [at(-half, front), at(half, front), at(half, back), at(-half, back)]
        seed, body = 2000 + len(self.solids), plan(half, front)
        self.faces.block(body, [(foot, y) for y in (head(front), head(front), high, high)], FIELD_M, seed)
        y = [(y, y + BUTTRESS_CAP) for y in (head(front - LIP), head(front - LIP), high, high)]
        self.copings.block(plan(half + LIP, front - LIP), y, DRESSED, seed)
        self.solids.append((body, (foot, high + BUTTRESS_CAP * 0.5)))
        return body


def build(stone, legs, pieces, free):
    """TerraceWall::build"""
    low = lambda piece: piece.edge == KERB
    for number, piece in enumerate(pieces):
        stone.lay(legs[piece.leg], piece, number)
    for a, b in chunks(pieces, lambda a, b: a.leg == b.leg and a.edge == b.edge):
        leg = legs[pieces[a].leg]
        stone.fill(leg, pieces[a:b])
        if pieces[a].edge == OPEN:
            for piece in pieces[a:b]:
                stone.rail(leg, piece)
    length = lambda run: sum(piece.length(legs) for piece in run)
    turns = lambda a, b: abs(turn(legs[a.leg].way, legs[b.leg].way)) > TURN
    others = len(stone.posts)
    for first, after in chunks(pieces, lambda a, b: not a.apart(b)):
        run = pieces[first:after]
        beyond = pieces[first - 1] if first else None, pieces[after] if after < len(pieces) else None
        piers = []
        if not low(run[0]):
            for a, b in chunks(run, lambda a, b: a.edge == b.edge):
                if run[a].edge == STONE and b - a < len(run):
                    piers.append(dict(a=a, b=b, long=length(run[a:b]), ends=(a == 0, b == len(run)),
                                      turns=(a > 0 and turns(run[a - 1], run[a]), b < len(run) and turns(run[b - 1], run[b]))))
        posts = [False, False]
        for which, piece in enumerate((run[0], run[-1])):
            then = beyond[which]
            if then and then.top[1 - which] > piece.top[which]:
                continue
            leg = legs[piece.leg]
            stone.close(leg, which, piece)
            if low(piece) or length(run) <= POSTS_M or not then and not free[which]:
                continue
            if any(pier["ends"][which] and pier["long"] < NARROW and pier["turns"][1 - which] for pier in piers):
                continue
            then = then if then and turns(then, piece) else None
            if piece.edge == STONE:
                middle = leg.at(piece.span[which], 0.0) + (leg.way if which == 0 else -leg.way) * (0.0 if then else HALF)
                if stone.has_post(others, middle, BY_OTHER[0], piece.top[which]):
                    continue
            stone.post(leg, which, piece, "corner" if then else "end", then.deepest if then else 0.0)
            posts[which] = True
        for pier in piers:
            ends = pier["ends"]
            if pier["long"] >= PIER_M:
                wanted = True, True
            elif any(pier["turns"]):
                wanted = pier["turns"]
            elif any(e and p for e, p in zip(ends, posts)):
                wanted = False, False
            elif not any(ends):
                wanted = True, pier["long"] >= NARROW
            else:
                wanted = (any(ends[k] and beyond[k] is None for k in (0, 1)),) * 2
            for which in (0, 1):
                piece, at = run[(pier["a"], pier["b"] - 1)[which]], (pier["a"] - 1, pier["b"])[which]
                if not 0 <= at < len(run):
                    continue
                rail, leg = run[at], legs[piece.leg]
                joint = leg.at(piece.span[which], 0.0)
                if wanted[which] and not stone.has_post(others, joint, BY_OTHER[1], LOWEST) and not stone.has_pier(joint, rail.top[1 - which]):
                    stone.post(legs[rail.leg], 1 - which, rail, "joint")
                else:
                    stone.close(leg, which, piece)


class Place:
    """What decides how a piece is built."""

    def __init__(self, number, leg, span, town):
        grounds = town.ground, town.street
        ext = lambda ys: (min(ys), max(ys))
        sides = lambda part: (ext(leg.beside(part, -1, grounds[0])), ext(leg.beside(part, 1, grounds[1])))
        at = samples(leg.long, span)
        both = [sides(part) for part in at]
        self.fall = min(up[1] - low[1] for low, up in both), max(max(up[1] - low[0], low[1] - up[0]) for low, up in both)
        part = (span[0] + span[1]) * 0.5
        seen = town.view(leg.at(part, 0.0), -leg.up, leg.highest(part, grounds), VIEW)
        highest = [leg.highest(part, grounds) for part in at]
        step, slopes = ALONG / leg.long, []
        for other in (max(part - step, 0.0), min(part + step, 1.0)):
            ys = [leg.highest(p, grounds) for p in samples(leg.long, (min(part, other), max(part, other)))]
            slopes.append(0.0 if stepped(ys) else abs(ys[-1] - ys[0]) / (abs(other - part) * leg.long))
        self.step = max(abs(up[1] - low[1]) for low, up in both)
        self.low = PLINTH
        for p, (low, up) in zip(at, both):
            treads = [town.stone(leg.at(p, -HALF - out)) for out in CLIMB]
            self.low = max(self.low, PARAPET - (up[1] - max([low[1]] + [y for y in treads if y is not None])))
        self.fits = self.low <= LOW and not stepped(highest)
        self.leg, self.span, self.length = number, span, leg.long * (span[1] - span[0])
        self.ground = highest[0], highest[-1]
        self.open = self.fits and seen == VIEW
        self.height = clamp(RUN[0] + RUN[1] * max(slopes), PARAPET, HIGHEST_M)
        self.over = LOWEST
        self.edge = KERB if self.fall[1] < FALL else STONE


def runs(places, alike):
    return [(a, b, alike(places[a])) for a, b in chunks(places, lambda p, q: alike(p) == alike(q))]


metres = lambda places: sum(place.length for place in places)


def choose(places):
    low, count = lambda place: place.edge == KERB, len(places)
    for a, b, kerb in runs(places, low):
        while not kerb and metres(places[a:b]) < LEAST_PARAPET and (a > 0 or b < count):
            a, b = max(a - 1, 0), min(b + 1, count)
        if not kerb:
            for place in places[a:b]:
                place.edge = STONE
    for a, b, kerb in runs(places, low):
        if kerb and not (a == 0 and b == count) and metres(places[a:b]) < (POSTS_M if a == 0 or b == count else LEAST_KERB):
            for place in places[a:b]:
                place.edge = STONE


def rails(places):
    for a, b, wide in runs(places, lambda place: place.edge != KERB and place.open):
        if wide and metres(places[a:b]) >= LEAST_RAIL:
            for place in places[a:b]:
                place.edge = OPEN
    for a, b, stone in runs(places, lambda place: place.edge == STONE):
        between = a > 0 and b < len(places) and places[a - 1].edge == places[b].edge == OPEN
        if stone and between and all(place.fits and place.over == LOWEST for place in places[a:b]) and metres(places[a:b]) < NARROW:
            for place in places[a:b]:
                place.edge = OPEN


def ease(places):
    def follow(i, before):
        here, then = places[i], places[before]
        if KERB not in (here.edge, then.edge) and abs(here.ground[1] - here.ground[0]) <= JUMP:
            here.height = max(here.height, then.height - CHANGE[0])
        if here.edge == then.edge == OPEN:
            here.low = max(here.low, then.low - CHANGE[1])
    for i in range(1, len(places)):
        follow(i, i - 1)
    for i in range(len(places) - 2, -1, -1):
        follow(i, i + 1)


class Walls:
    """terrace_wall/town.rs: all the walls of the town, on its ground."""

    def __init__(self, ground, stairs, rows):
        self.ground, self.stairs, self.rows = ground, stairs, rows
        self.houses = [[complex(*p) for p in house["polygon"]] for house in PLAN["buildings"]]
        self.near = {}
        for ring in self.houses:
            x, z = [p.real for p in ring], [p.imag for p in ring]
            for i in range(floor(min(x) / 16), floor(max(x) / 16) + 1):
                for j in range(floor(min(z) / 16), floor(max(z) / 16) + 1):
                    self.near.setdefault((i, j), []).append(ring)
        self.lines = lines("walls.tsv")
        faces = [(a, b) for ring in self.houses for a, b in zip(ring, ring[1:] + ring[:1]) if a != b]
        self.faces = np.array([f[0] for f in faces]), np.array([f[1] for f in faces])
        self.ends = [[self.meets(k, first) for first in (True, False)] for k in range(len(self.lines))]
        self.legs = [legs_of(line, ends) for line, ends in zip(self.lines, self.ends)]
        self.holes = [leg.outline((0.0, 1.0), (-HALF, HALF)) for legs in self.legs for leg in legs]

    # What the ground is like
    def stairs_at(self, p):
        return [stair for stair in self.stairs if abs(p - stair.foot) < stair.long + 12 and stair.holds(p)]

    def street(self, p):
        y = self.ground(p)
        for stair in self.stairs_at(p):
            along, side = stair.local(p)
            y = max(y, stair.at(clamp(along / stair.long, 0, 1), side))
        return y

    def stone(self, p):
        return max([stair.tread(p) for stair in self.stairs_at(p)] + [row.height(p) for row in self.rows if row.holds(p)], default=None)

    def built(self, p):
        return any(inside(ring, p) for ring in self.near.get((floor(p.real / 16), floor(p.imag / 16)), ()))

    def view(self, start, out, upper, most):
        for metre in range(1, most + 1):
            p = start + out * metre
            if self.built(p) or self.ground(p) > upper + SHUT[0]:
                return metre - 1
        return most

    def meets(self, number, first):
        line = self.lines[number]
        at, before = (line[0], line[1]) if first else (line[-1], line[-2])
        out = unit(at - before)

        def squarest(faces):
            found = [(abs(turn(out, unit(b - a))), a, b) for a, b in faces if a != b and away(at, a, b) < NEAR]
            return max(found, key=lambda f: f[0], default=None)

        def cut(found):
            sine, a, b = found
            return ("house", a, b) if sine > SQUARE else ("on", min(HALF * sqrt(1 - sine * sine) / max(sine, 1e-9), 2 * HALF))

        a, b = self.faces
        close = np.flatnonzero((np.abs(a - at) + np.abs(b - at)) < np.abs(b - a) + 0.2)
        if found := squarest([(complex(a[k]), complex(b[k])) for k in close]):
            return cut(found)
        parts = lambda line: list(zip(line, line[1:]))
        others = [(k, line) for k, line in enumerate(self.lines) if k != number]
        shares = lambda line: any(abs(at - p) < NEAR for p in (line[0], line[-1]))
        found = squarest([part for _, line in others if not shares(line) for part in parts(line)])
        found = found or squarest([part for k, line in others if shares(line) and k < number for part in parts(line)])
        if not found:
            return ("on", HALF) if any(shares(line) for _, line in others) else ("post",)
        sine, a, b = found
        across = unit(b - a) * 1j
        side = across * HALF * (1 if dot(across, -out) > 0 else -1)
        return cut((sine, a + side, b + side))

    def stops(self, number, leg):
        a, b = (joint[0] for joint in leg.joints)
        found = []
        for k, line in enumerate(self.lines):
            if k == number:
                continue
            for at, then, first in ((line[0], line[1], True), (line[-1], line[-2], False)):
                if abs(at - a) > leg.long + 1 or away(at, a, b) >= NEAR:
                    continue
                way = unit(then - at)
                up = dot((way if first else -way) * 1j, leg.way)
                if abs(up) > SQUARE:
                    found.append((dot(at - a, leg.way) - (1 if dot(way, leg.up) > 0 else -1) * HALF / up) / leg.long)
        out, before = [], 0.0
        for part in sorted(found):
            if min(part - before, 1 - part) * leg.long >= LEAST_STONE:
                out.append(part)
                before = part
        return out

    def plan(self, number):
        places = [Place(i, leg, span, self) for i, leg in enumerate(self.legs[number]) for span in divide(i, leg, self.stops(number, leg))]
        if metres(places) < STUB and all(place.step < FALL for place in places):
            for place in places:
                place.edge = KERB
        choose(places)
        return places

    def ends_of(self, wall, place):
        leg = self.legs[wall][place.leg]
        return leg.at(place.span[0], 0.0), leg.at(place.span[1], 0.0)

    def over_kerbs(self, plans):
        kerbs = [(wall, *self.ends_of(wall, place), [y + KERB_M for y in place.ground]) for wall, places in enumerate(plans) for place in places if place.edge == KERB]
        at = np.array([kerb[1] for kerb in kerbs])
        for wall, places in enumerate(plans):
            for place in places:
                if place.edge == KERB:
                    continue
                a, b = self.ends_of(wall, place)
                for k in np.flatnonzero(np.abs(at - a) <= 4):
                    other, c, d, tops = kerbs[k]
                    if other == wall:
                        continue
                    here, there = (away(a, c, d), away(b, c, d)), (away(c, a, b), away(d, a, b))
                    street, kerb = place.ground[here[1] < here[0]], tops[there[1] < there[0]]
                    if min(*here, *there) < BY_KERB and OVER_KERB[0] <= kerb - street < OVER_KERB[1]:
                        place.over = max(place.over, max(tops) + PARAPET)
                        place.open = False

    def hide(self, plans):
        stones = []
        for wall, places in enumerate(plans):
            for a, b, wide in runs(places, lambda place: place.edge != KERB and place.open):
                if not (wide and metres(places[a:b]) >= LEAST_RAIL):
                    stones += [(wall, *self.ends_of(wall, place), max(place.ground) + PARAPET) for place in places[a:b] if place.edge != KERB]
        at = np.array([stone[1] for stone in stones])
        for wall, places in enumerate(plans):
            for place in places:
                if not place.open:
                    continue
                leg = self.legs[wall][place.leg]
                start = leg.at(sum(place.span) * 0.5, 0.0)
                sight, least = start - leg.up * VIEW, max(place.ground) + SHUT[1]
                near = (stones[k] for k in np.flatnonzero(np.abs(at - start) < 2 * VIEW))
                place.open = not any(top > least and other != wall and cross(start, sight, a, b) for other, a, b, top in near)

    def props(self, number, part, places):
        leg = self.legs[number][part]
        if leg.long < LEAST_BAY:
            return []
        others = [ends for wall, line in enumerate(self.lines) for i, ends in enumerate(zip(line, line[1:]))
                  if (wall, i) != (number, part) and away(leg.at(0.5, 0), *ends) < leg.long + 8]
        count, found = max(floor(leg.long / BAY + 0.5), 1), []
        for k in range(count):
            at = (k + 0.5) / count
            place = next((place for place in places if at <= place.span[1]), None)
            if place is None or place.fall[0] < PROPPED or place.edge == KERB:
                continue
            size = BUTTRESS if place.fall[0] < GREAT else GREAT_BUTTRESS
            out, middle = -leg.up, leg.at(at, 0.0)
            upper = leg.highest(at, (self.ground,) * 2)
            front = middle + out * (HALF + size[1])
            if any(away(front, a, b) <= CLEAR for a, b in others):
                continue
            foot = [self.ground(middle + leg.way * along + out * (HALF + far)) for along in (-1, 0, 1) for far in (0.1, 0.7, 1.3)]
            if max(foot) - min(foot) >= EVEN:
                continue
            starts = [middle + leg.way * size[0] * side for side in (-0.5, 0, 0.5)]
            if not all(self.view(p, out, upper, PASS) == PASS and not any(cross(p, p + out * PASS, *other) for other in others) for p in starts):
                continue
            beside, before = size[0] * 0.5 + STAIR[0], size[1] + STAIR[1]
            if any(self.stairs_at(middle + leg.way * along + out * (HALF + far)) for along in (-beside, 0, beside) for far in (0.2, before * 0.5, before)):
                continue
            found.append((part, at * leg.long, size))
        return found

    def beside(self, pieces, number, at, start, reach):
        highest = LOWEST
        for other, own in enumerate(pieces):
            if other == number or all(abs(at - p) > 60 for p in self.lines[other]):
                continue
            for piece in own:
                leg = self.legs[other][piece.leg]
                a, b = (leg.at(part, 0.0) for part in piece.span)
                if away(at, a, b) < reach:
                    y, z = piece.coping if dot(start, leg.up) < 0 else piece.top
                    highest = max(highest, y + (z - y) * nearest(at, a, b))
        return highest

    def notches(self, pieces):
        for number, own in enumerate(pieces):
            legs, found = self.legs[number], []
            for a, b in chunks(own, lambda a, b: not a.apart(b)):
                run = own[a:b]
                if run[0].edge == KERB or sum(piece.length(legs) for piece in run) >= NARROW:
                    continue
                stands = []
                for which, piece in enumerate((run[0], run[-1])):
                    then = (own[a - 1] if a else None, own[b] if b < len(own) else None)[which]
                    if then:
                        stands.append(LOWEST if then.edge == KERB else then.top[1 - which])
                    else:
                        leg = legs[piece.leg]
                        stands.append(self.beside(pieces, number, leg.at(piece.span[which], 0.0), leg.way if which == 0 else -leg.way, HALF + INTO))
                if min(stands) > max(y for piece in run for y in piece.top) + NOTCH:
                    found.append((run, min(stands)))
            for run, level in found:
                for piece in run:
                    piece.raise_to(level)
                    piece.course = False

    def free(self, pieces, number, which):
        piece, kind = pieces[number][-which], self.ends[number][which][0]
        if kind == "post":
            return True
        if kind == "house" and piece.edge != OPEN:
            return False
        leg = self.legs[number][piece.leg]
        at, start = leg.at(piece.span[which], 0.0), leg.way if which == 0 else -leg.way
        return not self.built(at - start * INTO) and self.beside(pieces, number, at, start, 2 * HALF) < piece.top[which] - JUMP

    def raise_all(self):
        plans = [self.plan(k) for k in range(len(self.lines))]
        self.over_kerbs(plans)
        self.hide(plans)
        pieces, props = [], []
        for number, places in enumerate(plans):
            rails(places)
            ease(places)
            own = []
            for place in places:
                kerb = place.edge == KERB
                piece = Piece(place.leg, self.legs[number][place.leg], place.span, place.edge, KERB_M if kerb else place.height, (self.ground, self.street))
                if place.edge == OPEN:
                    piece.coping = [y + place.low for y in piece.street]
                piece.course = not kerb and place.fall[0] >= GREAT
                if place.over > min(piece.top):
                    piece.raise_to(place.over)
                    piece.course = False
                if kerb and len(places) == 1 and place.fall[1] >= FALL:
                    piece.alone()
                own.append(piece)
            pieces.append(own)
            props.append([prop for a, b in chunks(places, lambda a, b: a.leg == b.leg) for prop in self.props(number, places[a].leg, places[a:b])])
        self.notches(pieces)
        for own, legs in zip(pieces, self.legs):
            even(own, legs)
        stone, self.buttresses = Stone(), []
        for line, own, legs in zip(self.lines, pieces, self.legs):
            if sum(piece.length(legs) for piece in own) < NARROW and all(piece.edge == STONE for piece in own):
                stone.piers += [(line[0], own[0].top[0]), (line[-1], own[-1].top[1])]
        for number, (own, legs) in enumerate(zip(pieces, self.legs)):
            others = len(stone.posts)
            build(stone, legs, own, [self.free(pieces, number, which) for which in (0, 1)])
            for part, along, size in props[number]:
                leg = legs[part]
                middle = leg.at(along / leg.long, 0.0)
                if not any(BY_POST[0] <= abs(post - middle) < (size[0] + POST) * 0.5 + BY_POST[1] for post, _ in stone.posts[others:]):
                    self.buttresses.append(stone.buttress(leg, along, size, self.ground))
        self.climbs = climbs(self.stairs)
        for number, climb in enumerate(self.climbs):
            climb.rail(stone, self.ground, 8000 + 10 * number)
        self.sides = open_sides(stone, self)
        for number, (side, reach) in enumerate(self.sides):
            side.rail(stone, reach, 8500 + 10 * number)
        return stone


# ---------------------------------------------------------------- terrace_wall/flights.rs
ROOM, INTO_POST, OVER_RAIL, FOOT_OUT, ROD_M, FLAGS, UNDER, BELOW, BACK, SLAB = 0.31, 0.08, 0.05, 0.1, 0.37, 0.024, 0.07, 0.01, 0.02, 0.12
PROUD = POST * 0.5 - HALF
thick = lambda number: POST_OF_OAK if number % 3 == 2 else ROD


def climbs(stairs):
    found = []
    for landing in (stair for stair in stairs if not stair.steps):
        flight = min((stair for stair in stairs if stair.steps), key=lambda stair: abs(stair.head - landing.foot))
        corners = [flight.local(p) for p in landing.outline]
        (start, to), (left, right) = ((min(v), max(v)) for v in zip(*corners))
        first, second = flight.sides[1]
        if abs(right - second) < 0.1:
            found.append(Climb(flight, 1, second, first, left, (start, to)))
        elif abs(left - first) < 0.1:
            found.append(Climb(flight, -1, -first, -second, -right, (start, to)))
    return found


class Climb:
    def __init__(self, flight, side, edge, treads, inner, landing):
        self.flight, self.open, self.edge, self.treads, self.inner, self.landing = flight, side, edge, treads, inner, landing
        self.way = flight.way

    def at(self, along, out):
        return self.flight.place(along, out * self.open)

    def slope(self, along):
        return self.flight.at(clamp(along / self.flight.long, 0, 1), self.edge * self.open)

    def leg(self, ends):
        a, b = ends[::-1] if self.open > 0 else ends
        across = unit(b - a) * 1j
        return Leg((a, across), (b, across))

    def share(self, part):
        return 1 - part if self.open > 0 else part

    def plan(self, along, out, ground):
        half = (along[1] - along[0]) * 0.5, (out[1] - out[0]) * 0.5
        plan = square(self.at(sum(along) * 0.5, sum(out) * 0.5), self.way, half)
        return plan, half, min(map(ground, plan)) - FOOT

    def over_treads(self, stone, line, start, seed):
        long, top = self.flight.long, lambda along: self.slope(along) + PARAPET
        tread, leg = long / self.flight.steps, self.leg([self.at(start, line), self.at(long, line)])
        part = lambda along: self.share((along - start) / (long - start))
        ends = [top(start), top(long)]
        stone.grip(leg, (0, 1), ends[::-1] if self.open > 0 else ends, seed)
        for step in range(self.flight.steps + 1):
            middle = step * tread
            a, b = (clamp(middle + tread * half, start, long) for half in (-0.5, 0.5))
            if b <= a:
                continue
            floor_ = self.slope(middle)
            stone.solids.append((leg.solid(sorted((part(a), part(b))), RAIL), (top(a) - RAIL_THICK, floor_ + PARAPET)))
            if a > start:
                middle = (a + b) * 0.5
                stone.upright(leg, part(middle), thick(step), (floor_, top(middle) - RAIL_THICK))

    def over_landing(self, stone, ends, seed):
        leg, floor_ = self.leg(ends), self.slope(self.flight.long)
        top = floor_ + PARAPET
        stone.grip(leg, (0, 1), (top, top), seed)
        stone.solids.append((leg.solid((0, 1), RAIL), (top - RAIL_THICK, top)))
        count = max(floor(leg.long / ROD_M + 0.5), 1)
        for i in range(count):
            stone.upright(leg, (i + 0.5) / count, thick(i + 1), (floor_, top - RAIL_THICK))

    def rail(self, stone, ground, seed):
        long, (first, last), floor_ = self.flight.long, self.landing, self.slope(self.flight.long)
        line, corner, half = self.edge + RAIL[0], last + RAIL[0], POST * 0.5
        for i, (along, out, top) in enumerate(((half, self.edge + FOOT_OUT - half, self.slope(POST) + PARAPET), (corner, line, floor_ + PARAPET))):
            _, _, foot = self.plan((along - half, along + half), (out - half, out + half), ground)
            stone.solids.append(stone.set_post(self.at(along, out), self.way, foot, top + OVER_RAIL, seed + i))
        into, face = half - INTO_POST, self.inner + 2 * HALF
        self.over_treads(stone, line, POST - INTO_POST, seed + 2)
        self.over_landing(stone, [self.at(long, line), self.at(corner - into, line)], seed + 3)
        self.over_landing(stone, [self.at(corner, line - into), self.at(corner, face - INTO_POST)], seed + 4)
        along = last - (RAIL[1] - RAIL[0]) - 0.01, last + ROOM - PROUD + INTO_POST
        plan, half, foot = self.plan(along, (self.inner, face), ground)
        top = max([floor_ + OVER_RAIL] + [ground(self.at(a, self.inner - out)) for a in along for out in BESIDE]) + PARAPET
        stone.faces.block(plan, [(foot, top - COPING)] * 4, FIELD_M, seed + 5)
        middle = self.at(sum(along) * 0.5, (self.inner + face) * 0.5)
        stone.copings.block(square(middle, self.way, [h + LIP for h in half]), [(top - COPING, top)] * 4, DRESSED, seed + 5)
        stone.solids.append((plan, (foot, top)))
        plan, _, foot = self.plan((first - ROOM + PROUD - INTO_POST, first), (self.inner, face), ground)
        stone.copings.block(plan, [(foot, floor_ + FLAGS)] * 4, DRESSED, seed + 6)
        stone.floors.append((plan, (foot, floor_)))
        # Stone in the slits beside the treads and before the landing.
        def fill(along, across, level, below):
            plan, _, foot = self.plan(along, across, ground)
            stone.faces.block(plan, [(foot, level - below)] * 4, FIELD_M, seed + 7)
            stone.floors.append((plan, (foot, level)))
        tread, under, steps = long / self.flight.steps, first + UNDER, self.flight.steps
        front = lambda step: (step - 0.5) * tread + BACK
        for step in range(steps + 1):
            along = front(step) if step else 0.0, under if step == steps else front(step + 1)
            fill(along, (face - 0.02, self.treads + UNDER), self.flight.at(step / steps, self.treads * self.open), BELOW - FLAGS)
        fill((long - UNDER, under), (self.treads + UNDER, self.edge - 0.02), self.slope(long), SLAB)


# ---------------------------------------------------------------- terrace_wall/sides.rs
STANDS, OUTS, EVERY, MIDDLE, BEAM = 0.5, (0.05, 0.2, 0.35, 0.5, 0.7), 0.1, (RAIL[1] - RAIL[0]) * 0.5, 0.2


class Side:
    def __init__(self, stair, right):
        self.stair, self.right = stair, right

    def edge(self, along):
        return self.stair.reach(clamp(along / self.stair.long, 0, 1))[self.right]

    def at(self, along, out):
        return self.stair.place(along, self.edge(along) + (out if self.right else -out))

    def slope(self, along):
        return self.stair.at(clamp(along / self.stair.long, 0, 1), self.edge(along))

    def top(self, along, out, solids):
        p = self.at(along, out)
        return max((y[1] for plan, y in solids if inside(plan, p)), default=LOWEST)

    def fall(self, along, solids, walls):
        slope, street = self.slope(along), LOWEST
        for out in OUTS:
            top = self.top(along, out, solids)
            if top > slope + STANDS:
                return None
            p = self.at(along, out)
            steps = next((stair.tread(p) for stair in walls.stairs if stair.holds(p)), None)
            if steps is None:
                steps = next((row.height(p) for row in walls.rows if row.holds(p)), LOWEST)
            street = max(street, top, steps, walls.ground(p))
        return slope - street

    def open(self, solids, walls):
        long = self.stair.long
        count = int(long / EVERY)
        falls = [self.fall(i * EVERY, solids, walls) for i in range(count + 1)]
        deep = [i for i, fall in enumerate(falls) if fall is not None and fall >= FALL]
        if not deep:
            return None
        to = next((i * EVERY + INTO_POST for i in range(deep[-1], count + 1) if self.top(i * EVERY, MIDDLE, solids) > self.slope(i * EVERY) + STANDS), long)
        return max(deep[0] * EVERY - long / self.stair.steps, 0.0), min(to, long)

    def rail(self, stone, reach, seed):
        start, to = reach
        ends = [to, start] if self.right else [start, to]
        a, b = (self.at(along, RAIL[1]) for along in ends)
        across = unit(b - a) * 1j
        leg = Leg((a, across), (b, across))
        for over, k in ((PARAPET, seed), (-BEAM, seed + 1)):
            stone.grip(leg, (0, 1), [self.slope(along) + over for along in ends], k)
        first, last = start + POST_OF_OAK * 0.5 + 0.01, to - POST_OF_OAK * 0.5 - 0.01
        count = max(floor((last - first) / ROD_M + 0.5), 1)
        steep = abs(self.slope(to) - self.slope(start)) / (to - start)
        for i in range(count + 1):
            along = first + (last - first) * i / count
            wide = POST_OF_OAK if i in (0, count) or i % 3 == 0 and i + 1 < count else ROD
            slope, into = self.slope(along), steep * wide * 0.5
            stone.upright(leg, (along - ends[0]) / (ends[1] - ends[0]), wide, (slope - BEAM - into, slope + PARAPET - RAIL_THICK + into))


def open_sides(stone, walls):
    found, solids = [], stone.solids + stone.floors
    bounds = lambda plan: (min(p.real for p in plan), min(p.imag for p in plan), max(p.real for p in plan), max(p.imag for p in plan))
    around = np.array([bounds(plan) for plan, _ in solids])
    for stair in walls.stairs:
        if not stair.steps or any(climb.flight is stair for climb in walls.climbs):
            continue
        x0, z0, x1, z1 = bounds(stair.outline)
        near = np.flatnonzero((around[:, 0] <= x1 + 1) & (around[:, 1] <= z1 + 1) & (around[:, 2] >= x0 - 1) & (around[:, 3] >= z0 - 1))
        for right in (False, True):
            side = Side(stair, right)
            if reach := side.open([solids[k] for k in near], walls):
                found.append((side, reach))
    return found


# ---------------------------------------------------------------- street_ground/steps.rs
PAVING, SIDE_SLAB, END_SLAB, BY, PLACES, MEETS, EDGE = 0.024, 0.14, 0.05, 0.03, 17, 0.25, 0.25
IN_KERB, KERB_OVER, KERB_DEEP, KERB_LONG, LEAST_ROW, KERB_WIDE, REACH, INTO_WALL, KERB_STEP = 0.05, 0.13, 0.42, 1.2, 0.15, 0.25, 0.45, 0.06, 0.1
DEEP, OVER_STREET, SUNK, DARK = 1.5, 0.03, 0.012, (0.6, 0.6, 0.6)
SHOULDER_M, LEVEL, EASE, EASE_STONE, LEAST_FALL, FLAG = 1.1, 0.12, 1.6, 0.9, 0.05, 0.8
SIX = [np.array(v, float) for v in (((0, 1, 0), (0, 0, 1), (1, 0, 0)), ((0, -1, 0), (1, 0, 0), (0, 0, 1)), ((1, 0, 0), (0, 1, 0), (0, 0, 1)),
                                    ((-1, 0, 0), (0, 0, 1), (0, 1, 0)), ((0, 0, 1), (1, 0, 0), (0, 1, 0)), ((0, 0, -1), (0, 1, 0), (1, 0, 0)))]
grain = lambda part, i, j: stable(f"{part} {i} {j}") % 1024 / 1023
rounded = lambda v: max(floor(v + 0.5), 1)


def joints(lo, hi, n, part, row):
    long = (hi - lo) / n
    return [lo] + [lo + long * (i + 0.5 * (grain(part, row, i) - 0.5)) for i in range(1, n)] + [hi]


def fitted(mesh, place, s0, s1, tall, sides, y, shift=(0.0, 0.0)):
    """A dressed stone between two lines up a stair. place gives the plan of (along, side)."""
    a, b = sides((s0 + s1) * 0.5)
    half = np.array(((b - a) * 0.5, tall * 0.5, (s1 - s0) * 0.5))
    middle = np.array((a + half[0], 0.0, -(s0 + s1) * 0.5))
    moved = {}
    for n, r, u in SIX:
        face = middle + n * (half @ np.abs(n))
        r, u = r * (half @ np.abs(r)), u * (half @ np.abs(u))
        made = [face - r - u, face + r - u, face + r + u, face - r + u]
        uv = [[p @ np.sign(r) / 2.4 + shift[0], p @ np.sign(u) / 2.4 + shift[1]] for p in made]
        drawn = []
        for p in made:
            key = p[0] > middle[0], p[1] > 0, p[2] > middle[2]
            if key not in moved:
                s, part = (s0 if key[2] else s1), float(key[0])
                left, right = sides(s)
                q = place(s, left + (right - left) * part)
                moved[key] = q.real, y(s, part, key[1]), q.imag
            drawn.append(moved[key])
        for i in range(4):
            k = (i + 1) % 4
            foot, head = (i, k) if made[i][1] < made[k][1] else (k, i)
            rise = made[head][1] - made[foot][1]
            if rise > 1e-9:
                scale = (drawn[head][1] - drawn[foot][1]) / rise
                uv[head] = [f + (h - f) * scale for f, h in zip(uv[foot], uv[head])]
        mesh.quad(drawn, uv)


def panel(mesh, a, b, tops):
    """An upright face of fieldstone from two feet (x, y, z)."""
    if min(tops) <= a[1] or a == b:
        return
    way = unit(complex(b[0] - a[0], b[2] - a[2]))
    points = [a, b, (b[0], tops[1], b[2]), (a[0], tops[0], a[2])]
    mesh.quad(points, [((p[0] * way.real + p[2] * way.imag) / FIELD_M, p[1] / FIELD_M) for p in points])


class Flight:
    def __init__(self, stair, street):
        self.stair, self.over = stair, [[0.0] * PLACES] * 2
        if stair.steps:
            self.over = [self.meet(-BY, 0.0, street), self.meet(stair.long + BY, 1.0, street)]

    def meet(self, along, part, street):
        left, right = self.stair.reach(part)
        found = {}
        for i in range(PLACES):
            side = left + (right - left) * i / (PLACES - 1)
            over = street(self.stair.place(along, side)) - self.stair.at(part, side)
            if abs(over) < MEETS:
                found[i] = over
        return [found[min(found, key=lambda k: abs(k - i))] if found else 0.0 for i in range(PLACES)]

    def slope(self, up, side):
        left, right = self.stair.reach(up)
        side = clamp(side, left, right)
        across = (side - left) / (right - left) * (PLACES - 1)
        i = min(int(across), PLACES - 2)
        foot, head = (over[i] + (over[i + 1] - over[i]) * (across - i) for over in self.over)
        return self.stair.at(up, side) + foot + (head - foot) * up

    def top(self, step, side):
        return self.slope(step / max(self.stair.steps, 1), side)


def within(ring, p):
    turns = [turn(b - a, p - a) for a, b in zip(ring, ring[1:] + ring[:1])]
    return all(v >= 0 for v in turns) or all(v <= 0 for v in turns)


def box(ring):
    return min(p.real for p in ring), min(p.imag for p in ring), max(p.real for p in ring), max(p.imag for p in ring)


class Steps:
    """The stairs and the rows of stone beside them."""

    def __init__(self, walls):
        self.stairs, self.rows, self.holes, self.street = walls.stairs, walls.rows, walls.holes, walls.ground
        self.light, self.paving, self.sides = Faces(), Faces(), Faces()
        self.sides.brush = FIELDSTONE
        for number, stair in enumerate(self.stairs):
            self.raise_stair(number, stair)
        for number, row in enumerate(self.rows):
            self.shoulder(number, row)

    def near(self, rings, own):
        x0, z0, x1, z1 = box(own)
        return [ring for ring in rings if (lambda b: b[0] < x1 + 1 and b[1] < z1 + 1 and b[2] > x0 - 1 and b[3] > z0 - 1)(box(ring))]

    def raise_stair(self, number, stair):
        flight, long, street = Flight(stair, self.street), stair.long, self.street
        lows = [street(stair.place(long * part, side)) for part in (0.02, 0.25, 0.5, 0.75, 0.98) for side in (stair.reach(part)[0] - BY, stair.reach(part)[1] + BY)]
        bottom = min([*stair.heights[0], *lows]) - 0.4
        mesh = self.light if stair.at(1.0, 0.0) > 29.5 else self.paving
        if stair.steps:
            self.treads(mesh, number, flight)
            for right in (False, True):
                KerbSide(self, number, flight, right).draw(mesh)
        else:
            self.landing(mesh, number, stair)
        mesh.brush = (1.0, 1.0, 1.0)

        def corner(along, side):
            p = stair.place(along, side)
            return p.real, bottom, p.imag
        tread = long / max(stair.steps, 1)
        for step in range(stair.steps + 1):
            a, b = (0.0, long) if not stair.steps else (clamp((step - 0.5) * tread, 0, long), clamp((step + 0.5) * tread, 0, long))
            up = step / max(stair.steps, 1)
            for k, (c, d) in enumerate(((b, a), (a, b))):
                top = flight.top(step, stair.reach(up)[k]) + PAVING - SIDE_SLAB
                panel(self.sides, corner(c, stair.reach(c / long)[k]), corner(d, stair.reach(d / long)[k]), (top, top))
        count = ceil(long / EDGE)
        for k, out in enumerate((-BY, BY)):
            def beside(i):
                along = long * i / count
                side = stair.reach(along / long)[k]
                edge = street(stair.place(clamp(along, BY, long - BY), side + out))
                return corner(along, side), edge, edge > stair.at(along / long, side)
            for i in range(count):
                a, b = (beside(j) for j in ((i, i + 1) if k == 0 else (i + 1, i)))
                if a[2] or b[2]:
                    panel(self.sides, a[0], b[0], (a[1], b[1]))
        slab = END_SLAB if stair.steps else SIDE_SLAB
        for along, step, (start, to) in ((0.0, 0, (0.0, 1.0)), (long, stair.steps, (1.0, 0.0))):
            left, right = stair.reach(along / long)
            for i in range(4):
                a, b = (left + (right - left) * (start + (to - start) * j / 4) for j in (i, i + 1))
                panel(self.sides, corner(along, a), corner(along, b), [flight.top(step, side) + PAVING - slab for side in (a, b)])

    def treads(self, mesh, number, flight):
        stair = flight.stair
        long, steps = stair.long, stair.steps
        tread = long / steps
        for step in range(steps + 1):
            row = 100 * (number + 1) + step
            left, right = stair.reach(step / steps)
            middle, half, riser = (left + right) * 0.5, (right - left) * 0.5, tread * (step - 0.5)
            reach = (-0.08, tread * 0.5 + 0.06) if step == 0 else (riser, long + 0.10) if step == steps else (riser, riser + tread + 0.06)
            proud, worn, about = (0.004, 0.0, 0.63) if step % steps == 0 else (0.0, 0.008, 1.26)
            top = lambda side: flight.top(step, side) + PAVING + proud
            places = [(right - left) * k / 16 + left for k in range(17)]
            below = min(flight.top(max(step - 1, 0), side) + PAVING for side in places) - 0.10
            tall = top(middle) - below
            ends = top(left), top(right)
            sunk = SUNK + max(0.0, *(ends[0] + (ends[1] - ends[0]) * (side - left) / (right - left) - top(side) for side in places))
            mesh.brush = DARK
            wide = left - 0.02, right + 0.02
            across = lambda part, a, b: a + (b - a) * part
            fitted(mesh, stair.place, reach[0] + SUNK, reach[1], tall, lambda s: wide, lambda s, part, up: top(across(part, *wide)) - sunk if up else below)
            cuts = joints(*wide, rounded((right - left) / about), "step", row)
            for i, (a, b) in enumerate(zip(cuts, cuts[1:])):
                mesh.brush = (0.74 + 0.10 * grain("shade", row, i),) * 3
                a, b = a + 0.004, b - 0.004
                y = lambda s, part, up: top(across(part, a, b)) - worn * (1 - min(((across(part, a, b) - middle) / half) ** 2, 1.0)) if up else below
                fitted(mesh, stair.place, reach[0] + 0.006 * grain("front", row, i), reach[1], tall, lambda s: (a, b), y,
                       (grain("pattern across", row, i), grain("pattern up", row, i)))

    def landing(self, mesh, number, stair):
        long, (left, right), top = stair.long, stair.sides[0], stair.at(0.0, 0.0) + PAVING
        rows = rounded(long / FLAG)
        for row in range(rows):
            cuts = joints(left, right, rounded((right - left) / FLAG), "landing", number * 8 + row)
            for i, (a, b) in enumerate(zip(cuts, cuts[1:])):
                mesh.brush = (0.74 + 0.10 * grain("landing shade", number * 8 + row, i),) * 3
                fitted(mesh, stair.place, long * row / rows + 0.003, long * (row + 1) / rows - 0.003, SIDE_SLAB, lambda s: (a + 0.003, b - 0.003),
                       lambda s, part, up: top if up else top - SIDE_SLAB)

    def shoulder(self, number, row):
        a, b, c, d = row.outline
        way = unit((d - a) * -1j)
        local = lambda p: ((v := way.conjugate() * (p - a)).real, v.imag)
        on = lambda s, side: a + way * complex(s, side)
        (long, to_left), (_, to_right), (_, wide) = local(b), local(c), local(d)
        sides = lambda s: (to_left * s / long, wide + (to_right - wide) * s / long)
        place = lambda s, part: on(s, sides(s)[0] + (sides(s)[1] - sides(s)[0]) * part)
        ground, holes = self.street, self.near(self.holes, row.outline)
        table = lambda s: row.tops[0] + (row.tops[1] - row.tops[0]) * s / long
        goes_on = any([v.outline[0], v.outline[3]] == [b, c] for v in self.rows)
        follows = any([v.outline[1], v.outline[2]] == [a, d] for v in self.rows)
        left = lambda s: 1 - s / long if goes_on else 1.0
        lift = 0.0
        for i in range(8 * row.stones + 1):
            s = long * i / (8 * row.stones)
            for k in range(1, 8):
                p = place(s, k / 8)
                if left(s) <= 0 or any(within(hole, p) for hole in holes) or any(stair.holds(p) for stair in self.stairs):
                    continue
                lift = max(lift, (ground(p) + OVER_STREET + LEVEL * 0.5 - table(s)) / left(s))
        top = lambda s: table(s) + lift * left(s)
        inner = (a + b) * 0.5, (c + d) * 0.5
        flights = [(Flight(stair, self.street), ends) for p, ends in zip(inner, ((a, b), (d, c))) for stair in self.stairs[:] if stair.holds(p)]

        def ease_at(which, s):
            if not flights:
                return None
            low = max(flight.slope(clamp(flight.stair.local(ends[which])[0] / flight.stair.long, 0, 1), flight.stair.local(ends[which])[1]) + KERB_OVER for flight, ends in flights)
            spots = [place(s, k / 8) for k in range(9)]
            low = max([low] + [ground(p) + PAVING + OVER_STREET for p in spots if not any(within(hole, p) for hole in holes)])
            fall = top(s) + PAVING - low
            return (fall, min(fall * EASE, EASE_STONE * long / row.stones)) if fall > LEAST_FALL else None
        eased = None if follows else ease_at(0, 0.0), None if goes_on else ease_at(1, long)
        drawn = lambda s: top(s) + PAVING - sum(e[0] * max(1 - v / e[1], 0) for e, v in zip(eased, (s, long - s)) if e)
        bends = [eased[0][1] if eased[0] else None, long - eased[1][1] if eased[1] else None]
        mesh = self.light if any(stair.at(1.0, 0.0) > 29.5 and any(stair.holds(p) for p in inner) for stair in self.stairs) else self.paving
        last = long + SUNK if goes_on else long - SUNK
        for i in range(row.stones):
            start, to = long * i / row.stones, long * (i + 1) / row.stones
            (l0, r0), (l1, r1) = sides(start), sides(to)
            seed = number * 16 + i
            parts = joints(0.0, 1.0, rounded((r0 - l0 + r1 - l1) * 0.5 / SHOULDER_M), "shoulder", seed)
            ends = sorted([start, to] + [s for s in bends if s is not None and start < s < to])
            for s0, s1 in zip(ends, ends[1:]):
                bottom = min([top(s0), top(s1)] + [ground(place(s, part)) for s in (s0, s1) for part in (0, 1)]) - 0.4
                tall = max(drawn(s0), drawn(s1)) - bottom
                y = lambda s, part, up: drawn(clamp(s, 0, long)) if up else bottom
                mesh.brush = DARK
                fitted(mesh, on, s0 + SUNK, min(s1 + SUNK, last), tall, lambda s: (sides(s)[0] + SUNK, sides(s)[1] - SUNK), lambda s, part, up: y(s, part, up) - SUNK)
                for k, (p, q) in enumerate(zip(parts, parts[1:])):
                    mesh.brush = (0.70 + 0.10 * grain("shoulder shade", seed, k),) * 3
                    between = lambda s: (sides(s)[0] + (sides(s)[1] - sides(s)[0]) * p + 0.003, sides(s)[0] + (sides(s)[1] - sides(s)[0]) * q - 0.003)
                    fitted(mesh, on, s0 + 0.003, s1 - 0.003, tall, between, y)
        mesh.brush = (1.0, 1.0, 1.0)


class KerbSide:
    """One side of a flight, with the kerb along it."""

    def __init__(self, steps, number, flight, right):
        self.flight, self.stair, self.number, self.right, self.street = flight, flight.stair, number, right, steps.street
        own = flight.stair.outline
        self.holes = steps.near(steps.holes, own)
        self.others = [(i, other) for i, other in enumerate(steps.stairs) if i != number and steps.near([other.outline], own)]
        self.rows = [row for row in steps.rows if steps.near([row.outline], own)]

    def share(self, along):
        return clamp(along / self.stair.long, 0, 1)

    def edge(self, along):
        return self.stair.reach(self.share(along))[self.right]

    def slope(self, along):
        return self.flight.slope(self.share(along), self.edge(along))

    def place(self, along, out):
        along = clamp(along, BY, self.stair.long - BY)
        return self.stair.place(along, self.edge(along) + (out if self.right else -out))

    def in_a_wall(self, p):
        return any(within(hole, p) for hole in self.holes)

    def leads_on(self, along):
        p, y = self.place(along, 0.12), self.slope(along)
        for _, other in self.others:
            if not other.steps or abs(dot(other.way, self.stair.way)) >= 0.7:
                continue
            up, side = other.local(p)
            for part, past in ((0.0, -up), (1.0, up - other.long)):
                left, right = other.reach(part)
                if -0.15 <= past < 0.5 and left < side < right and abs(other.at(part, side) - y) < 0.35:
                    return True
        return False

    def wide(self, along):
        if self.leads_on(along):
            return None
        for i in range(15):
            out = 0.02 + (REACH - 0.03) / 14 * i
            p, wide = self.place(along, out), max(out + INTO_WALL, 0.15)
            if any(row.holds(p) for row in self.rows):
                return wide if out > 0.1 else None
            other = next((k for k, other in self.others if other.holds(p)), None)
            if other is not None:
                return wide if other > self.number else None
            if self.in_a_wall(p):
                return wide
        return KERB_WIDE

    def kerb(self):
        long, ground = self.stair.long, self.street
        count = max(floor(long / KERB_STEP + 0.5), 4)
        along = [long * i / count for i in range(count + 1)]
        walled = lambda s: any(self.in_a_wall(self.place(s, REACH / 9 * k)) for k in range(1, 10))
        deep = [not walled(s) and self.slope(s) - ground(self.place(s, KERB_WIDE)) > DEEP for s in along]
        if sum(deep) * KERB_STEP > 1.0:
            return []
        wide = [None if d else self.wide(s) for d, s in zip(deep, along)]
        i = 0
        while i <= count:
            free = 0
            while i + free <= count and wide[i + free] == KERB_WIDE:
                free += 1
            beside = [w for w in (wide[i - 1] if i else None, wide[i + free] if i + free <= count else None) if w is not None]
            if 1 <= free <= 5 and beside:
                wide[i:i + free] = [min(max(beside), KERB_WIDE)] * free
            i += max(free, 1)
        widest = [max([w for w in wide[max(i - 5, 0):i + 6] if w is not None], default=0.0) for i in range(count + 1)]
        rows, start = [], 0
        while start <= count:
            run = 0
            while start + run <= count and wide[start + run] is not None:
                run += 1
            last = start + max(run, 1) - 1
            if along[last] - along[start] >= LEAST_ROW:
                under = []
                for i in range(start, last + 1):
                    ys = []
                    for k in range(8):
                        out = BY + 0.06 * k
                        if out >= widest[i]:
                            break
                        p = self.place(along[i], out)
                        if not self.in_a_wall(p):
                            ys.append(ground(p))
                    under.append((max(ys), min(ys)) if ys else (self.slope(along[i]) - PAVING,) * 2)
                rows.append(self.row(start, last, along, widest, under, last == count))
            start += run + 1
        return rows

    def row(self, start, last, along, widest, under, to_the_head):
        stones = rounded((along[last] - along[start]) / KERB_LONG)
        cuts = joints(along[start], along[last], stones, "string", self.number * 2 + self.right)
        index = lambda s: int(clamp(floor(s / along[1] + 0.5), start, last))
        street = lambda i: under[i - start][0] + PAVING - self.slope(along[i])
        over = [max([KERB_OVER] + [street(i) + OVER_STREET for i in range(index(cuts[max(j - 1, 0)]), index(cuts[min(j + 1, stones)]) + 1)]) for j in range(stones + 1)]
        if to_the_head:
            first = index(cuts[stones - 1])
            low = max(street(last) + 0.01, 0.012)
            for i in range(first + 1, last):
                part = (i - first) / (last - first)
                if part > 0.3:
                    low = max(low, (street(i) + 0.02 - over[stones - 1] * (1 - part)) / part)
            over[stones] = low
        out = []
        for i in range(stones):
            reach = cuts[i], cuts[i + 1]
            a, b = map(index, reach)
            bottom = min([self.slope(s) - KERB_DEEP for s in reach] + [ys[1] for ys in under[a - start:b - start + 1]]) - 0.1
            out.append((reach, (widest[a], widest[b]), (over[i], over[i + 1]), bottom))
        return out

    def draw(self, mesh):
        for row, stones in enumerate(self.kerb()):
            for i, (reach, wide, over, bottom) in enumerate(stones):
                between = lambda ends, s: ends[0] + (ends[1] - ends[0]) * (s - reach[0]) / (reach[1] - reach[0])
                sides = lambda s: (self.edge(s) - IN_KERB, self.edge(s) + between(wide, s)) if self.right else (self.edge(s) - between(wide, s), self.edge(s) + IN_KERB)
                y = lambda s, part, up: self.slope(s) + between(over, s) if up else bottom
                tall = KERB_OVER + KERB_DEEP
                mesh.brush = DARK
                fitted(mesh, self.stair.place, reach[0] + SUNK, reach[1] + (SUNK if i + 1 < len(stones) else -SUNK), tall,
                       lambda s: (sides(s)[0] + SUNK, sides(s)[1] - SUNK), lambda s, part, up: y(s, part, up) - SUNK)
                mesh.brush = (0.70 + 0.10 * grain("string shade", self.number * 2 + self.right, row * 100 + i),) * 3
                fitted(mesh, self.stair.place, reach[0] + 0.003, reach[1] - 0.003, tall, sides, y)


# ---------------------------------------------------------------- what gator.rs makes of it
def over_the_street(mesh, ground):
    """The corners of a wall with their height over the street of their own side."""
    p, n, uv, colour = mesh
    high = p[..., 1] - ground.many((p + n[:, None] * 0.3)[..., [0, 2]].reshape(-1, 2)).reshape(-1, 4)
    return corners(p, n, uv, np.stack([high, 0 * high], -1), np.repeat(colour[:, None], 4, 1), 0.5)


def stone_by_stone(mesh, ground):
    """Each stone of a coping with a shade of its own, and dark where feet have been."""
    p, n, uv, _ = mesh
    high = p[..., 1] - ground.many(p[..., [0, 2]].reshape(-1, 2)).reshape(-1, 4)
    trodden = 0.6 + 0.4 * np.clip((high - 0.12) / 0.33, 0, 1)
    u, v = uv[:, 0].astype(np.float32).view(np.uint32).T
    shade = np.array([1.0 if a == b else 0.84 + 0.30 * share(int(a) ^ (int(b) << 16 | int(b) >> 16) & 0xFFFFFFFF, 13) for a, b in zip(u, v)])
    return corners(p, n, uv, np.zeros((*high.shape, 2)) + (3, 0), (trodden * shade[:, None])[..., None].repeat(3, -1), 1.0)


def edges(mesh, rows):
    """How far each corner of a worked stone is from the edges of its side, as `edges` in gator.rs."""
    p, normal = mesh[0], mesh[1]
    side = np.roll(p, -1, 1) - p
    long = np.linalg.norm(side, axis=-1)
    steep = np.abs(side[..., 1]) / np.maximum(long, 1e-9)
    first = (steep[:, 0] + steep[:, 2] > steep[:, 1] + steep[:, 3]).astype(int)
    n, mean = np.arange(len(p)), p[..., 1] + np.roll(p[..., 1], -1, 1)
    first = np.where(mean[n, first] <= mean[n, first + 2], first, first + 2)
    first = np.where(np.abs(normal[:, 1]) < 0.6, first, 0)
    at = lambda k: (first + k) % 4
    lower, right, upper, left = (long[n, at(k)] for k in range(4))
    zero, four = 0 * lower, np.zeros((len(p), 4, 4))
    for k, values in enumerate(((zero, zero, lower, left), (lower, zero, zero, right), (upper, right, zero, zero), (zero, left, upper, zero))):
        four[n, at(k)] = np.stack(values, -1)
    rows[:, 6:10] = four[:, [0, 1, 2, 0, 2, 3]].reshape(-1, 4)
    return rows


CHURCH_STONE = 1.38, 1.42, 1.50


def as_built(mesh):
    p, n, uv, colour = mesh
    return corners(p, n, uv, np.zeros((*p.shape[:2], 2)) + (3, 0), np.repeat(colour[:, None], 4, 1), 1.0)


def corners(p, n, uv, second, colour, age):
    rows = np.concatenate([p, np.repeat(n[:, None], 4, 1), uv, second, colour, np.full((*p.shape[:2], 1), age)], -1)
    return rows[:, [0, 1, 2, 0, 2, 3]].reshape(-1, 14).astype(np.float32)


def left_of(ring, a, b):
    """The part of a convex outline to the left of the way from a to b."""
    part = []
    for p, q in zip(ring, ring[1:] + ring[:1]):
        start, to = turn(b - a, p - a), turn(b - a, q - a)
        if start >= 0:
            part.append(p)
        if start * to < 0:
            part.append(p + (q - p) * start / (start - to))
    return part


class Terraces:
    """All of it. The stone takes a minute, so it is kept in a file until the city changes."""

    def __init__(self, keep):
        self.ground = Ground()
        self.stairs = [Stair(row) for row in numbers(TABLES / "stairs.tsv")]
        self.rows = [Shoulder(row) for row in numbers(TABLES / "shoulders.tsv")]
        self.lift = {row[0]: float(row[1]) for row in (line.split("\t") for line in (ROOT / "src/city/foundations/houses.tsv").read_text().splitlines()[1:])}
        self.landing = {row[0]: float(row[2]) for row in (line.split("\t") for line in (ROOT / "src/city/foundations/houses.tsv").read_text().splitlines()[1:])}
        self.walls = Walls(self.ground, self.stairs, self.rows)
        if keep.exists():
            with np.load(keep) as kept:
                parts = {name: [kept[f"{name} {k}"] for k in range(4)] for name in ("faces", "copings", "oak", "light", "paving", "sides")}
        else:
            stone, steps = self.walls.raise_all(), Steps(self.walls)
            parts = dict(faces=stone.faces.rows(), copings=stone.copings.rows(), oak=stone.oak.rows(), light=steps.light.rows(), paving=steps.paving.rows(), sides=steps.sides.rows())
            np.savez(keep, **{f"{name} {k}": v for name, part in parts.items() for k, v in enumerate(part)})
        self.parts = parts

    def lay(self, triangles, middle, far):
        """Cut the ground up so finely that it bends with its height, and leave out what walls and stairs stand on."""
        t, out = triangles, []
        while len(t):
            away = lambda p: np.hypot(*(p - middle).T)
            sides = np.stack([t[:, k] - t[:, (k + 1) % 3] for k in range(3)], 1)
            long = np.hypot(sides[..., 0], sides[..., 1])
            k = long.argmax(1)
            n = np.arange(len(t))
            a, b, c = t[n, k], t[n, (k + 1) % 3], t[n, (k + 2) % 3]
            near = away((a + b) / 2) - long[n, k] / 2
            keep = near < far
            split = keep & (long[n, k] > np.where(near < 40, 1.2, np.where(near < 100, 2.5, 6.0)))
            out.append(t[keep & ~split])
            m = (a + b) / 2
            t = np.concatenate([np.stack([a, m, c], 1)[split], np.stack([m, b, c], 1)[split]])
        t = np.concatenate(out)
        lo, hi = t.min(1), t.max(1)
        holes = [ring for ring in self.walls.holes + [stair.outline for stair in self.stairs] if abs(ring[0] - complex(*middle)) < far + 40]
        met, pieces = np.zeros(len(t), bool), []
        reach = {}
        for ring in holes:
            x0, z0, x1, z1 = box(ring)
            for k in np.flatnonzero((lo[:, 0] < x1) & (lo[:, 1] < z1) & (hi[:, 0] > x0) & (hi[:, 1] > z0)):
                reach.setdefault(k, []).append(ring)
        for k, rings in reach.items():
            met[k] = True
            parts = [[complex(*p) for p in t[k]]]
            for ring in rings:
                left = []
                for hidden in parts:
                    for a, b in zip(ring, ring[1:] + ring[:1]):
                        left.append(left_of(hidden, b, a))
                        hidden = left_of(hidden, a, b)
                parts = [part for part in left if len(part) > 2]
            pieces += [[[p.real, p.imag] for p in (part[0], q, r)] for part in parts for q, r in zip(part[1:], part[2:]) if abs(turn(q - part[0], r - part[0])) > 1e-6]
        return np.concatenate([t[~met], np.array(pieces).reshape(-1, 3, 2)])

    def meshes(self, new):
        g, p = self.ground, self.parts
        rail = over_the_street(p["oak"], g)
        if new:
            rail[:, 10:13] *= 1.2, 2.0, 3.5
        walls = [over_the_street(p[name], g) for name in ("faces", "sides")]
        # CHURCH_STONE in src/city/street_ground/steps.rs: it is cut as the other stairs are, and paler.
        church = as_built(p["light"])
        if new:
            church[:, 10:13] *= CHURCH_STONE
            stairs, church = np.concatenate([edges(p["paving"], as_built(p["paving"])), edges(p["light"], church)]), church[:0]
        return dict(terrace=np.concatenate(walls), rail=rail, church=church,
                    coping=edges(p["copings"], stone_by_stone(p["copings"], g)) if new else as_built(p["copings"]),
                    stairs=stairs if new else as_built(p["paving"]))


def check():
    """Do the buttresses and the rails of the stairs stand where the tables of the paths have them?"""
    ground = Ground()
    readings = np.array(numbers(TABLES / "readings.tsv"))
    print("the ground is off by at most", np.abs(ground.many(readings[:, :2]) - readings[:, 3]).max(), "m at", len(readings), "places")
    walls = Walls(ground, [Stair(row) for row in numbers(TABLES / "stairs.tsv")], [Shoulder(row) for row in numbers(TABLES / "shoulders.tsv")])
    stone = walls.raise_all()
    print("walls", len(walls.lines), "climbs", len(walls.climbs), "sides", len(walls.sides), "buttresses", len(walls.buttresses), "kerbs", len(stone.floors), "solids", len(stone.solids))
    middles = lambda rows: np.array([sum(complex(*row[2 * i:2 * i + 2]) for i in range(4)) / 4 for row in rows])
    built = {"buttresses.tsv": np.array([sum(body) / 4 for body in walls.buttresses]), "stair_rails.tsv": np.array([sum(plan) / 4 for plan, _ in stone.solids])}
    for name, have in built.items():
        table = middles(numbers(ROOT / "scripts/terrain" / name))
        far = np.abs(table[:, None] - have[None]).min(1)
        print(name, len(table), "rows, without one of ours within 1 cm:", int((far > 0.01).sum()), "largest", far.max().round(3))
        if name == "buttresses.tsv":
            print("  ours without a row:", int((np.abs(table[:, None] - have[None]).min(0) > 0.01).sum()))


if __name__ == "__main__":
    check()
