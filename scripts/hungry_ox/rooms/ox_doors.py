"""The leaves of the doors between the rooms of the Hungry Ox, which the game hangs in their frames and swings.

    uv run --no-project --with numpy --with zstandard python scripts/hungry_ox/rooms/ox_doors.py

writes `assets/places/ox_doors.bin`. Run it once more when a room has been baked again: each side of a leaf has the light that lies on
the lime round its frame, read out of `assets/places/ox_rooms/*.bin` and the files of the older rooms, in the same three layers.

A leaf is five planks on three ledges with a brace between them, all painted in `ox_leaf` (`paint_doors.py`). It has the ledges, the
straps and the latch on the side of the room that it swings into, and a ring on the other. In the file it is pressed into a cube of one
metre, which the game stretches (`door_leaves` in `src/city/dev_house.rs`): X from the hinge to the latch, Y up, and Z as the leaf turns.
A mesh is called after its layer, the number of its door in `plan.DOORS`, and in the evening the room that lights it.
"""
import struct
import sys
from math import cos, pi, sin
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE)]
import pictures  # noqa: E402
import plan  # noqa: E402
from paint_doors import HIGH, LONG, NAILS, PLANK, ROWS  # noqa: E402

pictures.FILES["leaf"] = "ox_leaf"
GAP, DEEP = -0.01, 0.06  # `LAPS_M` and `LEAF_M` in `dev_house.rs`.
# How far a dark edge goes past the leaf, where the lining of the wall lies so far outside the hole.
OVER = dict(larder=0.014)
LATH = -0.062  # So far the laths go into the hole, where the wall begins at -0.03.
ALONG, INTO = np.array((0.9961947, -0.08715574)), np.array((0.08715574, 0.9961947))
LEAVES = [key for key, door in plan.DOORS.items() if door.leaf]
PAINT = dict(orange="orange", lilac="lilac", white="white", kitchen="sea", games="night")
# What lies over the bare oak of the others.
STAIN = dict(orange=(1.15, 0.92, 0.72), store=(0.90, 0.86, 0.80), larder=(1.05, 0.98, 0.88), brew=(1.25, 1.05, 0.82), closet=(1.10, 1.0, 0.90), brown=(0.95, 0.60, 0.40))
# The lime of every room, and how much of the light it gives back. The older ones have it in another picture. In the corridor the lime
# is painted over, and there the frames of the doors tell it: their colours are the light itself.
LIME = dict(kitchen=("kitlime",), store=("store",), dance=("dalime",), games=("galime",), brewhouse=("bhlime",), landing=("trim",), orange=("orwalls",), lilac=("lilwall",), dormitory=("dormlim",), brown=("brlime",), closet=("clolim",))
GIVES = 0.60
# Where it is painted.
PAINTED = dict(games=0.24, lilac=0.27, orange=0.28)


def read(path):
    d = path.read_bytes()
    assert d[:2] == b"OX" or d[:2] == b"HU", f"{path}: git lfs pull?"
    (n, _), at, out = struct.unpack("<2I", d[8:16]), 16, {}
    for _ in range(n):
        name = d[at:at + 8].rstrip(b"\0").decode()
        v, i = struct.unpack("<2I", d[at + 8:at + 16])
        at += 16
        p = np.frombuffer(d, "<f4", v * 3, at).reshape(-1, 3)
        normal = np.frombuffer(d, np.int8, v * 4, at + 12 * v).reshape(-1, 4)[:, :3] / 127
        uv = np.frombuffer(d, "<f4", v * 2, at + 20 * v).reshape(-1, 2)
        c = np.frombuffer(d, np.uint8, v * 4, at + 28 * v).reshape(-1, 4)[:, :3] * (4 / 255)
        at += 32 * v + 4 * i
        out[name] = p, normal, uv, (c / 2) ** 2
    return out


class Leaf:
    def __init__(self, key):
        self.key, self.door = key, plan.DOORS[key]
        self.r = np.random.default_rng(700 + LEAVES.index(key))
        long = self.door.along[1] - self.door.along[0]
        self.wide, self.high = long - 2 * GAP, self.door.high - 2 * GAP
        self.p, self.n, self.uv, self.tone, self.i = [], [], [], [], []
        # Which way Z goes, and on which side of it the ledges are.
        p, q = (np.array(x) for x in plan.leaf(key, 0))
        d = (q - p) / np.linalg.norm(q - p)
        self.hinge, self.along, self.z = p, d, np.array((-d[1], d[0]))
        axis, low, high = self.door.line
        middle = (low + high) / 2
        self.within = 1 if (p["uv".index(axis)] - middle) * self.z["uv".index(axis)] > 0 else -1
        other = next(room for room in self.door.rooms if room != plan.into(self.door))
        self.rooms = {self.within: plan.into(self.door), -self.within: other}
        paint = PAINT.get(key, "oak")
        rows = [k for k, name in enumerate(ROWS) if name == paint]
        self.latch, self.rows, self.stain = rows[0], rows[1:], np.array(STAIN.get(key, (1, 1, 1)))
        self.make()

    # --- One face after the other, in metres from the middle of the leaf; z is out from the side with the ledges -----------------
    def face(self, points, n, uv, tone):
        first = len(self.p)
        s = self.within
        for (x, y, z), t, c in zip(points, uv, tone):
            self.p.append((x, y, z * s))
            self.n.append((n[0], n[1], n[2] * s))
            self.uv.append(t)
            self.tone.append(np.ones(3) * c)
        a, b, c = (np.array(self.p[first + k]) for k in range(3))
        turn = np.cross(b - a, c - a) @ np.array(self.n[first]) < 0
        for k in range(1, len(points) - 1):
            self.i.append((first, first + k + 1, first + k) if turn else (first, first + k, first + k + 1))

    def wood(self, row, up, across):
        """A place in the picture: so many metres from the foot of a plank, and so far over its breadth, from 0 to 1."""
        up = up if up < 1.84 else 1.84 + (up - 1.84) * (LONG - 0.005 - 1.84) / max(0.01, self.high - 1.84)
        return up / LONG, (row * HIGH + 1.5 + across * (HIGH - 3)) / 4096

    def board(self, row, x, y, z, along, flip=False, tone=1.0, chip=0.004, breaks=(), back=False, from_=0.0, shade=None, taper=(0, 0)):
        """A board with worn edges: from where to where in X and Y, and from the face that it lies on to its own in Z. Its grain goes
        up, or along X, and its picture begins `from_` metres from the foot. `back`: one sees its other face as well."""
        (x0, x1), (y0, y1), (z0, z1) = x, y, z
        out = 1 if z1 > z0 else -1
        upright = along == "y"
        cuts = sorted({y0, y1, *[b for b in breaks if y0 < b < y1]} if upright else {x0, x1, *[b for b in breaks if x0 < b < x1]})
        low, high = (x0, x1) if upright else (y0, y1)
        # Across the board: its edge, its face, and its edge again.
        lines = [(low, z0), (low, z1 - out * chip), (low + chip, z1), (high - chip, z1), (high, z1 - out * chip), (high, z0)]
        across = [0.0, 0.004, 0.02, 0.98, 0.996, 1.0]
        tones = [0.45, 0.80, 1.0, 0.80, 0.45]
        side = ((-1, 0), (-0.7, 0.7), (0, 1), (0.7, 0.7), (1, 0))
        shade = shade or (lambda s: 1.0)
        for a, b in zip(cuts, cuts[1:]):
            for k, (s, o) in enumerate(side):
                (l0, zz0), (l1, zz1) = lines[k], lines[k + 1]
                f = [1 - t if flip else t for t in across[k:k + 2]]
                here = lambda s_, l, zz: (l, s_, zz) if upright else (s_, l, zz)
                u = lambda s_, t: self.wood(row, s_ + self.high / 2 if upright else from_ + s_ + self.wide / 2, t)
                n = (s, 0, o * out) if upright else (0, s, o * out)
                t = tone * tones[k] * self.stain
                self.face([here(a, l0, zz0), here(b, l0, zz0), here(b, l1, zz1), here(a, l1, zz1)], n, [u(a, f[0]), u(b, f[0]), u(b, f[1]), u(a, f[1])], [t * shade(a), t * shade(b), t * shade(b), t * shade(a)])
        for s, sign in ((cuts[0], -1), (cuts[-1], 1)):
            here = (lambda l, zz: (l, s, zz)) if upright else (lambda l, zz: (s, l, zz))
            at = (s + self.high / 2 if upright else from_ + s + self.wide / 2) - sign * 0.01
            self.face([here(l, zz) for l, zz in lines], (0, sign, 0) if upright else (sign, 0, 0), [self.wood(row, at - sign * abs(zz - z0), t) for (l, zz), t in zip(lines, across)], [tone * 0.55 * self.stain] * 6)

    def iron(self, points, n, tone=1.0):
        self.face(points, n, [self.metal(x, y) for x, y, _ in points], [tone] * len(points))

    def metal(self, x, y):
        row = ROWS.index("iron")
        return (x + self.wide / 2 + 0.3) / LONG, (row * HIGH + 20 + ((y * 1000 + 60) % 150)) / 4096

    def nail(self, x, y, z, out, size=0.0075, tone=1.5):
        """A head from the smith: four faces that his hammer left."""
        top = (x + self.r.uniform(-0.001, 0.001), y + self.r.uniform(-0.001, 0.001), z + out * 0.0045)
        turn = self.r.uniform(0, pi / 2)
        ring = [(x + size * cos(turn + pi / 2 * k), y + size * sin(turn + pi / 2 * k), z - out * 0.0006) for k in range(4)]
        for k in range(4):
            a, b = ring[k], ring[(k + 1) % 4]
            way = np.array((a[0] + b[0] - 2 * x, a[1] + b[1] - 2 * y, out * 0.02))
            lit = tone * (1.0 + 0.45 * np.sign(way[1]) * min(1, abs(way[1]) * 90))
            self.face([a, b, top], way / np.linalg.norm(way), [self.metal(*p[:2]) for p in (a, b, top)], [lit * 0.8, lit * 0.8, lit * 1.25])

    def bar(self, a, b, r, out, n=6, tone=1.0):
        """A round rod between two places."""
        a, b = np.array(a, float), np.array(b, float)
        way = (b - a) / np.linalg.norm(b - a)
        x = np.cross(way, (0, 0, 1)) if abs(way[2]) < 0.9 else np.array((1.0, 0, 0))
        x = x / np.linalg.norm(x)
        y = np.cross(way, x)
        ring = [x * cos(2 * pi * k / n) + y * sin(2 * pi * k / n) for k in range(n)]
        for k in range(n):
            o, q = ring[k], ring[(k + 1) % n]
            m = (o + q) / np.linalg.norm(o + q)
            lit = tone * (0.75 + 0.30 * m[1] + 0.45 * max(0.0, m[2] * out))
            self.iron([tuple(a + o * r), tuple(b + o * r), tuple(b + q * r), tuple(a + q * r)], tuple(m), lit)

    def ring(self, x, y, z, out, big=0.046, thin=0.0052):
        """It hangs in a staple on a plate with a cut edge, and has polished the plank under it."""
        plate = [(x + 0.030 * cos(pi * k / 4 + pi / 8), y + 0.030 * sin(pi * k / 4 + pi / 8), z + out * 0.003) for k in range(8)]
        self.iron(plate, (0, 0, out), 1.25)
        for k in range(8):
            a, b = plate[k], plate[(k + 1) % 8]
            self.iron([a, b, (b[0], b[1], z), (a[0], a[1], z)], ((a[0] + b[0]) / 2 - x, (a[1] + b[1]) / 2 - y, 0), 0.8)
        for s in (-1, 1):
            self.nail(x + 0.019 * s, y - 0.004, z + out * 0.003, out, 0.0045)
        self.bar((x, y + 0.004, z), (x, y + 0.004, z + out * 0.016), 0.0055, out, 5, 1.2)
        middle, n = np.array((x, y - big + 0.004, z + out * 0.0115)), 16
        round_ = [middle + np.array((big * sin(2 * pi * k / n), big * cos(2 * pi * k / n), 0)) for k in range(n)]
        for k in range(n):
            self.bar(round_[k], round_[(k + 1) % n], thin, out, 5, 1.45)

    def strap(self, y, long, z):
        """A hinge: a long iron that grows narrow, with a leaf beaten out at its end, and the eye that turns on the hook."""
        x0 = -self.wide / 2
        steps = [(0.0, 0.021), (0.30 * long, 0.019), (0.62 * long, 0.015), (0.84 * long, 0.0125), (0.90 * long, 0.021), (0.95 * long, 0.018), (long, 0.002)]
        thick = 0.0045
        for (a, ha), (b, hb) in zip(steps, steps[1:]):
            self.iron([(x0 + a, y - ha, z + thick), (x0 + b, y - hb, z + thick), (x0 + b, y + hb, z + thick), (x0 + a, y + ha, z + thick)], (0, 0, 1), 1.1)
            for s, tone in ((1, 1.7), (-1, 0.45)):
                self.iron([(x0 + a, y + s * ha, z), (x0 + b, y + s * hb, z), (x0 + b, y + s * hb, z + thick), (x0 + a, y + s * ha, z + thick)], (0, s, 0), tone)
        for share in (0.10, 0.36, 0.60, 0.905):
            self.nail(x0 + share * long, y + self.r.uniform(-0.002, 0.002), z + thick, 1, 0.0070, 1.7)
        self.bar((x0 - 0.006, y - 0.030, z - 0.002), (x0 - 0.006, y + 0.030, z - 0.002), 0.0115, 1, 8, 1.15)

    def make(self):
        r, w, h = self.r, self.wide, self.high
        on, out = 0.003, 0.0285  # The face of the planks on the side of the ledges, and that of the ledges.
        other = -0.0265
        ledges = [(y - 0.068 - h / 2, y + 0.068 - h / 2) for y in NAILS]
        share = r.uniform(0.86, 1.14, 5)
        edges = -w / 2 + np.concatenate([[0], np.cumsum(share / share.sum())]) * w
        rows = [*self.rows * 3][:4]
        for k in range(1, 4):
            if r.uniform() < 0.5:
                rows[k], rows[k - 1] = rows[k - 1], rows[k]
        rows = [*rows, self.latch]
        # Light goes in the corners by the ledges last of all, and a ledge throws a shadow on the planks under it.
        under, over = ((0, 0.016, 0.05), (0.40, 0.74, 1.0)), ((0, 0.014, 0.04), (0.62, 0.86, 1.0))
        near = lambda s: min(np.interp(a - s, *under) if s <= a else np.interp(s - b, *over) if s >= b else 1.0 for a, b in ledges)
        breaks = [e + d * k for a, b in ledges for e, d, far in ((a, -1, under[0]), (b, 1, over[0])) for k in far[1:]]
        plain, planks = np.linspace(-h / 2, h / 2, 9)[1:-1], []
        for k in range(5):
            x0, x1 = edges[k] + 0.0012, edges[k + 1] - 0.0012
            foot, top = -h / 2 - r.uniform(0.010, 0.013), h / 2 - r.uniform(0.0, 0.002)
            tone, flip = (r.uniform(0.84, 1.12), r.uniform() < 0.5) if k < 4 else (1.0, False)
            # One side has every plank whole, and the other what is between the ledges.
            warp = r.uniform(-0.0012, 0.0012)
            self.board(rows[k], (x0, x1), (foot, top), (-0.012, other + warp), "y", flip, tone, breaks=plain)
            for j, (a, b) in enumerate(zip([foot, *[b for _, b in ledges]], [*[a for a, _ in ledges], top])):
                turned, here = not flip if k < 4 else False, tone * r.uniform(0.95, 1.03)
                self.board(rows[k], (x0, x1), (a, b), (-0.010, on + warp), "y", turned, here, breaks=[*breaks, *plain], shade=near)
                planks.append((j, rows[k], x0, x1, on + warp, turned, here, a, b))
            for y in NAILS:
                for across in (0.22, 0.78):
                    x, up = x0 + (x1 - x0) * across + r.uniform(-0.004, 0.004), y - h / 2 + r.uniform(-0.006, 0.006)
                    self.nail(x, up, other + warp, -1)
                    self.nail(x, up, out, 1, 0.0060)
        # Laths round the other side, which go into the hole when the door is shut, and keep out the draught. The lining of the wall ends
        # two centimetres before the leaf, and past the edge one would see the sky, for the room behind is not drawn then.
        x, y, thick = w / 2 + GAP - 0.004, h / 2 + GAP - 0.004, 0.018
        for a, b in ((-x, -x + thick), (x - thick, x)):
            self.board(self.rows[0], (a, b), (-y, y), (other + 0.006, LATH), "y", tone=r.uniform(0.70, 0.80), chip=0.003, breaks=plain)
        for a, b, tone in ((-y - 0.016, -y + 0.010, 0.30), (y - thick, y, 0.85)):
            self.board(self.rows[-1], (-x + thick, x - thick), (a, b), (other + 0.006, LATH), "x", tone=tone, chip=0.003)
        # The lining of the wall lies a little outside the hole there, and a dark edge reaches over it.
        if more := OVER.get(self.key):
            x, y, z = w / 2, h / 2, other - 0.002
            for x0, x1, y0, y1 in ((-x - more, -x + 0.01, -y, y + more), (x - 0.01, x + more, -y, y + more), (-x, x, y - 0.01, y + more)):
                self.face([(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)], (0, 0, -1), [self.wood(self.rows[0], 0.3, 0.4)] * 4, [0.12] * 4)
        # What one sees between two planks.
        for z, s in ((-0.013, -1), (-0.009, 1)):
            self.face([(-w / 2, -h / 2, z), (w / 2, -h / 2, z), (w / 2, h / 2, z), (-w / 2, h / 2, z)], (0, 0, s), [self.wood(self.rows[0], 0.1, 0.1)] * 4, [0.02] * 4)
        cuts = np.linspace(-w / 2, w / 2, 6)
        for j, (a, b) in enumerate(ledges):
            self.board(self.rows[j % len(self.rows)], (-w / 2 + r.uniform(0.008, 0.02), w / 2 - r.uniform(0.012, 0.03)), (a, b), (on - 0.002, out), "x", j % 2 == 0, r.uniform(0.90, 1.08), chip=0.006, breaks=cuts[1:-1], from_=0.36 + 0.14 * j)
        self.brace(ledges, on, out - 0.004, planks, near)
        self.gap(planks, ledges, out, near)
        for j in (0, 2):
            self.strap((ledges[j][0] + ledges[j][1]) / 2, 0.60 * w, out)
        # The latch lies on the ledge in the middle, and goes into the frame.
        y = (ledges[1][0] + ledges[1][1]) / 2 + 0.030
        x0, x1 = w / 2 - 0.215, w / 2 + 0.018
        for (a, b), (c, d), z in (((x0, x1), (y - 0.0085, y + 0.0085), out + 0.0085), ((w / 2 - 0.062, w / 2 - 0.046), (y - 0.022, y + 0.022), out + 0.0125)):
            self.iron([(a, c, z), (b, c, z), (b, d, z), (a, d, z)], (0, 0, 1), 1.3)
            for s, e, tone in ((1, d, 1.9), (-1, c, 0.4)):
                self.iron([(a, e, out), (b, e, out), (b, e, z), (a, e, z)], (0, s, 0), tone)
            for s, e in ((-1, a), (1, b)):
                self.iron([(e, c, out), (e, d, out), (e, d, z), (e, c, z)], (s, 0, 0), 0.8)
        self.nail(x0 + 0.014, y, out + 0.0085, 1, 0.0085, 1.8)
        self.ring(w / 2 - 0.145, y - 0.018, out, 1, 0.034, 0.0045)
        self.ring(w / 2 - 0.092, NAILS[1] + 0.055 - h / 2, other, -1)

    def shadow(self, plank, corners, near, lift=0.0007):
        """A shadow on one plank: corners with X, Y and how much of the light is left, and what of it lies on the plank."""
        _, row, x0, x1, z, turned, tone, *_ = plank
        for edge, sign in ((x0 + 0.004, 1), (x1 - 0.004, -1)):
            kept = []
            for p, q in zip(corners, corners[1:] + corners[:1]):
                a, b = (p[0] - edge) * sign, (q[0] - edge) * sign
                if a >= 0:
                    kept.append(p)
                if (a >= 0) != (b >= 0):
                    kept.append(tuple(np.array(p) + (np.array(q) - np.array(p)) * (a / (a - b))))
            corners = kept
            if len(corners) < 3:
                return
        across = [0.02 + 0.96 * (x - x0 - 0.004) / (x1 - x0 - 0.008) for x, *_ in corners]
        uv = [self.wood(row, y + self.high / 2, 1 - t if turned else t) for (_, y, _), t in zip(corners, across)]
        self.face([(x, y, z + lift) for x, y, _ in corners], (0, 0, 1), uv, [tone * self.stain * near(y) * left for _, y, left in corners])

    def gap(self, planks, ledges, out, near):
        """The leaf lies in its frame with a narrow gap round it, now wider and now less, and no light gets in there."""
        w, r = self.wide, self.r
        y = np.linspace(-self.high / 2, self.high / 2 - 0.006, 14)
        for plank, side in [(p, -1) for p in planks if p[2] < -w / 2 + 0.01] + [(p, 1) for p in planks if p[3] > w / 2 - 0.01]:
            inner = [r.uniform(0.0125, 0.0165) for _ in y]
            for (a, i), (b, j) in zip(zip(y, inner), zip(y[1:], inner[1:])):
                low, high = max(a, plank[7]), min(b, plank[8])
                if high - low < 0.004:
                    continue
                i, j = (np.interp(at, (a, b), (i, j)) for at in (low, high))
                # From the edge in to where the leaf comes out of the dark, and on to where nothing is left of it.
                for (a0, b0, l0), (a1, b1, l1) in (((0.004, 0.004, 0.05), (i, j, 0.10)), ((i, j, 0.10), (i + 0.014, j + 0.014, 1.0))):
                    at = lambda off: side * (w / 2 - off)
                    self.shadow(plank, [(at(a0), low, l0), (at(b0), high, l0), (at(b1), high, l1), (at(a1), low, l1)], near, 0.0011)
        for plank in planks:
            if plank[0] == len(ledges):
                top = plank[8]
                for (o0, l0), (o1, l1) in zip(((0.003, 0.05), (0.014, 0.12), (0.034, 1.0)), ((0.014, 0.12), (0.034, 1.0))):
                    self.shadow(plank, [(plank[2], top - o0, l0), (plank[3], top - o0, l0), (plank[3], top - o1, l1), (plank[2], top - o1, l1)], near, 0.0011)

    def brace(self, ledges, z0, z1, planks, near):
        """From the lowest hinge up to the latch, and once more over that: they keep it from sinking."""
        w, r = self.wide, self.r
        for j in (0, 1):
            (_, y0), (y1, _) = ledges[j], ledges[j + 1]
            a, b = np.array((-w / 2 + 0.075, y0)), np.array((w / 2 - 0.10, y1))
            half = 0.055
            row, tone, n = self.rows[(j + 1) % len(self.rows)], r.uniform(0.86, 1.04), 6
            long = np.linalg.norm(b - a)
            # Its ends are cut level, and lie on the ledges.
            side = np.array((half * long / abs(b - a)[1], 0))
            # It throws its shadow down on the planks, and a little of one up.
            for s_, reach, left in ((1, (0, 0.016, 0.050), (0.40, 0.72, 1.0)), (-1, (0, 0.012, 0.030), (0.62, 0.86, 1.0))):
                off = lambda d: side * s_ * (1 + d / half)
                for d0, d1, l0, l1 in zip(reach, reach[1:], left, left[1:]):
                    for k in range(8):
                        p, q = a + (b - a) * (k / 8), a + (b - a) * ((k + 1) / 8)
                        for plank in (plank for plank in planks if plank[0] == j + 1):
                            self.shadow(plank, [(*(p + off(d0)), l0), (*(q + off(d0)), l0), (*(q + off(d1)), l1), (*(p + off(d1)), l1)], near)
            t = np.linspace(0, 1, n + 1)
            for t0, t1 in zip(t, t[1:]):
                p = [a + (b - a) * t0, a + (b - a) * t1]
                c = 0.005 / half
                strips = ((-1, -1, z0, z1 - 0.005, 0.42), (-1, -1 + c, z1 - 0.005, z1, 0.8), (-1 + c, 1 - c, z1, z1, 1.0), (1 - c, 1, z1, z1 - 0.005, 0.8), (1, 1, z1 - 0.005, z0, 0.55))
                way = np.array(((b - a)[1], -(b - a)[0])) / long
                for s0, s1, za, zb, dark in strips:
                    o = (s0 + s1) / 2
                    n_ = np.array((*(way * (o if abs(o) > 0.99 else 0)), 0.0 if s0 == s1 else 1.0))
                    u = lambda t_, s: self.wood(row, 0.42 + long * t_, 0.5 + 0.48 * s)
                    f = dark * tone * self.stain
                    self.face([(*(p[0] + side * s0), za), (*(p[1] + side * s0), za), (*(p[1] + side * s1), zb), (*(p[0] + side * s1), zb)], n_ / np.linalg.norm(n_), [u(t0, s0), u(t1, s0), u(t1, s1), u(t0, s1)], [f] * 4)

    # --- The light ------------------------------------------------------------------------------------------------------------------
    def arrays(self):
        """All of it, with the light of each layer by itself: `c` always, `d` by day, and `e` for every room that lights it at dusk."""
        p, n = np.array(self.p), np.array(self.n, float)
        out = dict(p=p, n=n, uv=np.array(self.uv), i=np.array(self.i), e={})
        out["c"], out["d"] = np.zeros_like(p), np.zeros_like(p)
        tone = np.array(self.tone)
        # A face that looks sideways has the light of the side that it is on.
        side = np.where(np.abs(n[:, 2]) > 0.3, np.sign(n[:, 2]), np.where(p[:, 2] * self.within > -0.011, self.within, -self.within))
        for s, room in self.rooms.items():
            on = side == s
            light = self.light(room, s, p[on, 0], p[on, 1])
            # From the other side one sees it at the end of a hole in the wall, where less light comes the nearer one is to its edge.
            edge = np.minimum(np.minimum(p[on, 0] + self.wide / 2, self.wide / 2 - p[on, 0]), self.high / 2 - p[on, 1])
            deep = 0.90 if s == self.within else 0.55 + 0.37 * np.clip(edge / 0.22, 0, 1) ** 0.7
            for layer, k in ((" ", "c"), ("+", "d")):
                out[k][on] = light[layer] * tone[on] * np.broadcast_to(deep, on.sum())[:, None]
            if light["*"].max() > 0.002:
                out["e"][room] = np.zeros_like(p)
                out["e"][room][on] = light["*"] * tone[on] * np.broadcast_to(deep, on.sum())[:, None]
        return out

    def light(self, room, s, x, y):
        """What falls on that side of the leaf, from what the lime beside the door gives back."""
        axis = "uv".index(self.door.line[0])
        wall = min(self.door.line[1:], key=lambda e: abs(e - (self.hinge[axis] + self.z[axis] * s)))
        out, middle = {}, self.hinge + self.along * (self.wide / 2 + GAP)
        foot = max(plan.floor_of(a, "level") for a in self.door.rooms) - (plan.floor_of(room, "level") if room in plan.ROOMS else 0.0) + plan.SILLS.get(self.key, 0.0)
        for layer in " +*":
            at, c = [], []
            for p, n, uv, colour in lime(room, layer):
                plan_ = np.stack([p[:, [0, 2]] @ ALONG, p[:, [0, 2]] @ INTO], 1)
                way = np.stack([n[:, [0, 2]] @ ALONG, n[:, [0, 2]] @ INTO], 1)
                near = (way @ (self.z * s) > 0.9) & (np.abs(plan_[:, axis] - wall) < 0.10)
                at.append(np.stack([(plan_[near] - middle) @ self.along, p[near, 1] - foot - self.high / 2], 1))
                c.append(colour[near])
            at, c = (np.concatenate(v) if v else np.zeros((0, 3)) for v in (at, c))
            if len(at):
                close = (np.abs(at[:, 0]) < self.wide / 2 + 1.1) & (np.abs(at[:, 1]) < self.high / 2 + 0.3)
                at, c = at[close], c[close]
            if len(at) < 8:
                # Where there is no such light, or no lime: what the doors of the loft have (`ON_A_DOOR` in `loft.rs`).
                alone = layer == " " and room not in plan.ROOMS
                out[layer] = np.stack([0.27 + 0.14 * y / self.high] * 3, 1) * alone
                continue
            # Soot, straw and the shade of a nail are not the light.
            least, most = np.percentile(c.max(1), (35, 97))
            keep = (c.max(1) >= least) & (c.max(1) <= most)
            at, c = at[keep], c[keep]
            far = ((x[:, None] - at[None, :, 0]) / 1.0) ** 2 + ((y[:, None] - at[None, :, 1]) / 0.55) ** 2
            weight = np.exp(-far / 0.30) + 1e-5
            out[layer] = weight @ c / weight.sum(1, keepdims=True) / PAINTED.get(room, GIVES)
        return out


cache = {}


def lime(room, layer):
    """The corners of the lime of a room, with what they give back in one layer."""
    if (room, layer) in cache:
        return cache[room, layer]
    if room in plan.ROOMS:
        here = [(layer + name, name) for name in LIME[room]]
        path = plan.PLACES / f"ox_rooms/{room}.bin"
    else:
        name = "0" + layer + "lime" if room == "hall" else layer.strip() + "plaster"
        here = [(name, "lime")] if room == "hall" or layer != "*" else []
        path = plan.PLACES / ("hungry_ox_loft.bin" if room == "hall" else "hungry_ox_level.bin")
    if path not in cache:
        cache[path] = read(path)
    out = []
    for name, picture in here:
        if name not in cache[path]:
            continue
        pictures.FILES.setdefault(picture, "ox_" + picture)
        p, n, uv, c = cache[path][name]
        im = pictures.picture(picture)
        even = im.mean((0, 1)) if picture != "trim" else GIVES
        h, w = im.shape[:2]
        # In a picture with other things in it one wants only what is as light as lime.
        small = im[: h // 8 * 8, : w // 8 * 8].reshape(h // 8, 8, w // 8, 8, 3).mean((1, 3))
        k = small[(uv[:, 1] % 1 * (h // 8)).astype(int) % (h // 8), (uv[:, 0] % 1 * (w // 8)).astype(int) % (w // 8)]
        pale = k.max(1) > 0.30 if picture in ("store", "orwalls", "lilwall") else np.ones(len(p), bool)
        out.append((p[pale], n[pale], uv[pale], (c * (k if picture in ("store", "orwalls", "lilwall") else even))[pale]))
    # Lime is a little yellow, and the light of the day is grey in all the files: so the day tells what the lime adds.
    if room in plan.ROOMS and room != "landing":
        if layer == "+":
            seen = np.concatenate([c for *_, c in out]) if out else np.zeros((1, 3))
            cache[room, "hue"] = seen.mean(0) / seen.mean(0).max() if seen.max() > 0.05 else np.array((1, 0.93, 0.80))
        else:
            lime(room, "+")
        out = [(p, n, uv, c / cache[room, "hue"]) for p, n, uv, c in out]
    cache[room, layer] = out
    return out


def write():
    from pack import batch

    files, count, fine = [], 0, lambda c: 2 * np.sqrt(np.clip(c, 0, 4))
    names = list(plan.ROOMS)
    for number, key in enumerate(LEAVES):
        leaf = Leaf(key)
        a = leaf.arrays()
        pressed = a["p"] / (leaf.wide, leaf.high, DEEP)
        layers = [(f" {number}", a["c"]), (f"+{number}", a["d"]), *((f"*{number}{names.index(room):x}", c) for room, c in a["e"].items())]
        for name, c in layers:
            i = a["i"] if name[0] == " " else a["i"][(c.max(1) > 0.0015)[a["i"]].any(1)]
            if not len(i):
                continue
            used, i = np.unique(i, return_inverse=True)
            files.append(batch(name, pressed[used], a["n"][used], a["uv"][used], fine(c[used]), i.reshape(-1, 3)))
            count += i.size // 3
        side = lambda s: " ".join(f"{k}{v.mean():.3f}" for k, v in leaf.light(leaf.rooms[s], s, np.zeros(1), np.zeros(1)).items())
        print(f"{key:8} {len(a['i'])} triangles; {leaf.rooms[leaf.within]}: {side(leaf.within)}; {leaf.rooms[-leaf.within]}: {side(-leaf.within)}", flush=True)
    (plan.PLACES / "ox_doors.bin").write_bytes(b"".join([b"OXROOM01", struct.pack("<2I", len(files), 0), *files]))
    print(len(files), "meshes,", count, "triangles")


if __name__ == "__main__":
    write()
