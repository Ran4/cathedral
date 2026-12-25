"""The bodies under the bronze, as distance fields in the millimetres of a person of 1.754 m.

x runs to the figure's left, y up from the soles and f forward. The statues are twelve times as
large: `metres` takes a body to its place over the street. The heads and the trunk are those of
the people in the streets, from scripts/figures.
"""

import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "figures"), str(HERE.parent)]

from clothes import trunk  # noqa: E402
from field import Head, capsule, carve, curve, ellipsoid, smoothstep, union  # noqa: E402
from hand import FINGERS, THUMB  # noqa: E402
from surface import lid_line  # noqa: E402
from volume import frame, turn  # noqa: E402

SCALE, FOOT = 0.012, 3.0
HIP = 900.0
EYES = 1642.0


def metres(P):
    return np.column_stack([-P[:, 0], P[:, 1], -P[:, 2]]) * SCALE + [0, FOOT, 0]


def millimetres(P):
    P = (np.asarray(P, float).reshape(-1, 3) - [0, FOOT, 0]) / SCALE
    return np.column_stack([-P[:, 0], P[:, 1], -P[:, 2]])


def chain(P, points, radii, k):
    d = None
    for a, b, ra, rb in zip(points, points[1:], radii, radii[1:]):
        c = capsule(P, a, b, ra, rb)
        d = c if d is None else union(d, c, k)
    return d


def bones(base, length, fan, bends):
    """Where a finger's joints lie, as scripts/figures/hand.py bends them."""
    at, out, angle, lean = np.array(base, float), [], np.radians(bends[0]), np.radians(fan)
    out.append(at)
    for k, bone in enumerate(np.array([0.45, 0.31, 0.24]) * length):
        d = np.array([np.sin(lean), -np.cos(angle), np.sin(angle)])
        at = at + d / np.linalg.norm(d) * bone
        out.append(at)
        if k < 2:
            angle += np.radians(bends[k + 1])
    return out


class Hand:
    """A left hand hanging from the wrist, with its palm forward and the thumb at +x."""

    def __init__(self, wrist, turned, right=False, bends=None, spread=1.0, thumb=None, size=1.06):
        self.wrist, self.turned, self.right, self.size = np.asarray(wrist, float), turned, right, size
        bends = bends or [f[5] for f in FINGERS]
        self.fingers = [
            (bones((x, y, 0), length, fan * spread, b), thick)
            for (x, y, length, thick, fan, _), b in zip(FINGERS, bends)
        ]
        self.thumb = thumb or [(20, -30, 6), (41, -62, 16), (50, -88, 24), (50, -108, 33)]

    def __call__(self, P):
        Q = (P - self.wrist) @ self.turned / self.size
        if self.right:
            Q = Q * [-1, 1, 1]
        # The palm, hollow between the ball of the thumb and the edge of the hand.
        d = ellipsoid(Q, (0, -52, -1), (40, 52, 14.5))
        d = union(d, ellipsoid(Q, (0, -8, 0), (27, 32, 18)), 16)
        d = union(d, ellipsoid(Q, (22, -44, 9), (17, 31, 13)), 9)
        d = union(d, ellipsoid(Q, (-24, -50, 7), (14, 34, 11)), 9)
        d = carve(d, ellipsoid(Q, (-1, -58, 21), (17, 27, 12)), 9)
        for joints, r in self.fingers:
            f = chain(Q, joints, [r * 1.08, r * 1.0, r * 0.93, r * 0.74], 3.0)
            for j in joints[1:3]:  # the knuckles
                f = union(f, ellipsoid(Q, j, (r * 1.10, r * 0.95, r * 1.08)), 3)
            d = union(d, f, 4.5)
            root = np.asarray(joints[0])
            d = union(d, capsule(Q, root + [0, 4, -6.5], root * [0.55, 0.45, 0] + [0, 0, -8.5], 5.6, 3.6), 7)  # sinews
        d = union(d, chain(Q, self.thumb, [13.5, 11.2, 10.4, 7.6], 4), 9)
        return d * self.size


class Face:
    """A head of the town, with open eyes, set on its neck and turned."""

    def __init__(self, index, turned, eyes=EYES, forward=6.0, open_eyes=True, age=None, full=None):
        self.head = Head(index)
        if age is not None:
            self.head.age, self.head.full = age, full
        self.turned, self.pivot = turned, np.array([0.0, eyes - 95.0, forward - 14.0])
        self.lift, self.open_eyes = np.array([0.0, eyes, forward]), open_eyes

    def local(self, P):
        return (P - self.pivot) @ self.turned + self.pivot - self.lift

    def world(self, Q):
        return (np.asarray(Q, float) + self.lift - self.pivot) @ self.turned.T + self.pivot

    def __call__(self, P):
        Q, h = self.local(P), self.head
        near = np.abs(Q).max(1) < 260
        d = np.linalg.norm(Q - [0, -10, 0], axis=1) - 150
        if near.any():
            # A narrower jaw, rounder below, than people have who are seen face to face.
            q = Q[near]
            low = smoothstep(-28, -88, q[:, 1]) * smoothstep(-20, 20, q[:, 2])
            q = q * np.column_stack([1 + 0.13 * low, np.ones(len(q)), np.ones(len(q))])
            e = h.field(q)
            e = union(e, ellipsoid(q, (0, h.chin + 14, 48), (32, 20, 36)), 16)
            if self.open_eyes:
                e = self._eyes(q, e)
            d[near] = e
        return d

    def _eyes(self, Q, d):
        h = self.head
        for eye in h.eyes:
            x, y = eye["centre"]
            up, low = lid_line(eye, 25, True), lid_line(eye, 25, False)
            order = np.argsort(up[:, 0])
            top, foot = np.interp(Q[:, 0], up[order, 0], up[order, 1]), np.interp(Q[:, 0], low[order, 0], low[order, 1])
            ends = np.minimum(Q[:, 0] - up[:, 0].min(), up[:, 0].max() - Q[:, 0])
            slit = -np.minimum(np.minimum(top - Q[:, 1], Q[:, 1] - foot), ends * 0.7)
            ball = ellipsoid(Q, (x, y - 0.5, h.EYE_F), h.LID - 3.4)
            before = np.maximum(slit, 74 - Q[:, 2])
            d = np.minimum(carve(d, before, 1.2), ball)
            # The heavier upper lid of a bronze, and the drilled ring of the iris.
            ridge = np.exp(-(((Q[:, 1] - top - 1.6) / 1.5) ** 2)) * smoothstep(-2, 3, ends) * smoothstep(58, 70, Q[:, 2])
            d = d - 1.1 * ridge
            r = np.hypot(Q[:, 0] - x, Q[:, 1] - y - 0.6)
            d = d + 0.9 * np.exp(-(((r - 5.6) / 0.9) ** 2)) * (slit < 0.4) * (Q[:, 2] > 60)
            d = d + 2.2 * np.exp(-((r / 2.1) ** 4)) * (slit < 0.4) * (Q[:, 2] > 60)
        return d


class Hair:
    """Long hair drawn back in waves over the ears to a knot, under a rolled band."""

    KNOT = np.array([0.0, -30.0, -110.0])

    def __init__(self, face):
        self.face, self.head = face, face.head

    def __call__(self, P):
        Q = self.face.local(P)
        d = np.linalg.norm(Q - [0, 0, -30], axis=1) - 185
        near = d < 40
        if near.any():
            d[near] = np.minimum(self.local(Q[near]), 60)
        return d

    def local(self, Q):
        h = self.head
        x, y, f = Q.T
        deep = h.hair_depth(Q)
        rise = np.sqrt(1 - (1 - np.clip(deep / 26, 0, 1)) ** 2)
        side = np.exp(-(((y + 8) / 34) ** 2)) * smoothstep(40, 62, np.abs(x))
        thick = np.where(deep > 0, 3.0 + rise * (13 + 7 * side + 5 * smoothstep(20, -70, f)), -14.0)
        parting = np.exp(-((x / 5.0) ** 2)) * smoothstep(-40, 0, f)
        thick = thick - 7 * parting * (deep > 0)
        d = h.field(Q) - thick
        # The waves over the ears.
        for s in (-1, 1):
            d = union(d, ellipsoid(Q, (s * 70, -12, -6), (13, 34, 38)), 18)
            d = union(d, ellipsoid(Q, (s * 56, -34, -58), (22, 24, 40)), 18)
        # Locks: each a round roll of its own, waving on its way back to the knot.
        round_it = np.arctan2(x, y - self.KNOT[1] * smoothstep(20, -105, f))
        wave = 0.17 * np.sin(f / 15 + 2.0 * np.sign(x) + round_it * 1.5) + 0.05 * np.sin(f / 6.0 + 4 * round_it)
        lock = (round_it + wave) * 8.0
        fine = (round_it + wave * 1.2) * 33
        roll = 1 - 2 * np.abs(((lock / np.pi) % 1.0) - 0.5)
        strands = 1 - 2 * np.abs(((fine / np.pi) % 1.0) - 0.5)
        on = smoothstep(0, 14, deep) * smoothstep(-108, -88, f)
        on = np.maximum(on, np.exp(-(((y + 14) / 34) ** 4)) * smoothstep(50, 62, np.abs(x)) * smoothstep(42, 24, f))
        d = d - on * (8.5 * np.sqrt(np.clip(roll, 0, 1)) + 1.6 * strands - 6.0)
        # The knot, wound round itself.
        q = Q - self.KNOT
        a = np.arctan2(q[:, 0], q[:, 1])
        out = np.hypot(q[:, 0], q[:, 1])
        k = ellipsoid(q, (0, 0, 0), (48, 43, 30))
        wound = np.abs(np.sin(out / 9.5 * np.pi / 2 + a * 1.5))  # three strands, coiled
        k = k - (6.5 * np.sqrt(wound) - 3.5) * smoothstep(3, 9, out)
        d = union(d, k, 5)
        # The band, twisted, round the whole head: over the brow and above the knot.
        n = np.array([0.0, 0.914, -0.406])
        off = Q @ n - 37.0
        skull = h.plain(Q) - 13.0 - 9 * smoothstep(40, -70, f)
        d = d + 4.0 * np.exp(-((off / 9.0) ** 2))  # it sinks into the hair
        a = np.arctan2(x, f + 10)
        band = (np.hypot(off / 8.0, (skull - 1.5) / 6.5) - 1) * 6.5 - 1.5 * np.abs(np.sin(a * 21 + off / 5.0))
        d = np.minimum(d, band)
        return d


class Dawn:
    """She strides into the wind, the lantern on her right hand, and looks after its light."""

    SITTER = 9
    LANTERN = (-137.5, 2000.0, 16.7)
    SHOULDERS = np.array([[-140.0, 1392.0, -4.0], [142.0, 1362.0, -6.0]])
    RIGHT = np.array([[-140.0, 1392.0, -4.0], [-203.0, 1672.0, 26.0], [-108.0, 1938.0, 44.0]])
    LEFT = np.array([[142.0, 1362.0, -6.0], [236.0, 1128.0, -44.0], [226.0, 1072.0, 178.0]])
    LEGS = (
        np.array([[-84.0, 905.0, 6.0], [-104.0, 520.0, 118.0], [-98.0, 92.0, 62.0]]),
        np.array([[84.0, 895.0, -6.0], [96.0, 490.0, -26.0], [106.0, 88.0, -98.0]]),
    )

    def __init__(self):
        # Young and round of cheek: she is seen from far below, where a face looks its hardest.
        self.face = Face(self.SITTER, turn("y", -17) @ turn("x", -7) @ turn("f", 4), EYES - 15, age=0.0, full=0.12)
        self.hair = Hair(self.face)
        out = np.array([-0.80, 0.16, -0.58])
        # Flat under the lantern, the fingers up round its foot.
        self.bearing = Hand(self.RIGHT[2], frame(out, (0.10, 1, 0.06)), True, [(20, 26, 16), (24, 30, 18), (24, 30, 18), (22, 30, 18)], 2.4,
                            [(22, -26, 4), (52, -46, 10), (68, -68, 26), (70, -84, 46)])
        self.holding = Hand(self.LEFT[2], frame((-0.10, -0.42, 0.9), (-0.85, -0.45, -0.25)), False, [(48, 78, 50), (56, 84, 52), (60, 86, 54), (62, 88, 56)], 0.5,
                            [(20, -30, 10), (33, -58, 26), (26, -80, 40), (12, -94, 46)])

    def arms(self, P):
        d = chain(P, self.RIGHT, [47, 38, 26], 14)
        d = union(d, ellipsoid(P, (-176, 1530, 12), (41, 88, 42)), 24)
        d = union(d, ellipsoid(P, (-176, 1752, 34), (40, 82, 39)), 22)
        e = chain(P, self.LEFT, [47, 38, 26], 14)
        e = union(e, ellipsoid(P, (228, 1112, 24), (36, 40, 74)), 22)
        return np.minimum(union(d, self.bearing(P), 13), union(e, self.holding(P), 13))

    def legs(self, P):
        d = None
        for s, leg in zip((-1, 1), self.LEGS):
            e = chain(P, leg, [88, 60, 40], 30)
            calf = leg[1] * 0.68 + leg[2] * 0.32
            e = union(e, ellipsoid(P, calf + [0, 0, -22], (50, 105, 50)), 25)
            d = e if d is None else union(d, e, 20)
        return d

    def feet(self, P):
        """Bare, for whoever stands under the hem."""
        d = None
        for s, leg, out in zip((-1, 1), self.LEGS, (12, 16)):
            back = 44.0 if leg[2][2] > 20 else 0.0  # the foot in front keeps to the plate
            Q = (P - leg[2] * [1, 0, 1] + [0, 0, back]) @ turn("y", s * out)
            e = union(ellipsoid(Q, (0, 34, -28), (31, 36, 40)), chain(Q, [(0, 88, -6), (0, 52, 40), (4 * s, 26, 104)], [36, 34, 27], 16), 18)
            e = union(e, ellipsoid(Q, (3 * s, 20, 108), (44, 19, 36)), 14)
            for k, (r, at, long) in enumerate(((13.0, -27, 176), (9.6, -9, 180), (9.0, 7, 173), (8.4, 21, 163), (8.0, 33, 150))):
                e = union(e, chain(Q, [(-s * at * 0.9, 22, 118), (-s * at, 16, long - 22), (-s * at, r * 0.95, long)][::1], [r * 1.05, r, r * 0.92], 3), 4)
            e = np.maximum(e, -Q[:, 1])
            d = e if d is None else np.minimum(d, e)
        return d

    def torso(self, P):
        d = trunk(P - [0, HIP, 0], False)
        for s, joint in zip((-1, 1), self.SHOULDERS):  # the shoulder that rises with the arm
            d = union(d, ellipsoid(P, joint + [s * -8, -4, 0], (56, 54, 50)), 34)
        return union(d, chain(P, [(-60, 1445, -14), self.SHOULDERS[0] + [6, 6, 0]], [34, 42], 20), 34)

    def under(self, P):
        """All that cloth can lie on."""
        d = union(self.torso(P), self.legs(P), 46)
        d = union(d, chain(P, self.RIGHT, [47, 38, 26], 14), 26)
        return union(d, chain(P, self.LEFT, [47, 38, 26], 14), 26)

    def bare(self, P):
        """What is seen of her: the head, the neck, the arms and the feet."""
        # Under the gown it is drawn in, so that it never comes through the cloth.
        chest = np.maximum(self.torso(P) + 3 + 13 * smoothstep(1398, 1350, P[:, 1]) * smoothstep(118, 96, np.abs(P[:, 0])), 1240 - P[:, 1])
        neck = chain(P, [(0, 1432, -18), (0, 1486, -13), (-4, 1560, -8)], [66, 53, 51], 12)
        for s, joint in zip((-1, 1), self.SHOULDERS):
            neck = union(neck, capsule(P, (s * 22, 1482, -24), joint + [s * -34, 20, -14], 30, 32), 26)
        skin = union(union(self.face(P), neck, 14), chest, 18)
        return np.minimum(np.minimum(skin, self.arms(P)), self.feet(P))


class Seraph:
    """It stands still, its arms crossed on its breast, its face under a veil."""

    LEFT = np.array([[140.0, 1372.0, -4.0], [198.0, 1112.0, 62.0], [-12.0, 1226.0, 198.0]])
    RIGHT = np.array([[-140.0, 1372.0, -4.0], [-198.0, 1106.0, 60.0], [22.0, 1168.0, 172.0]])
    LEGS = (
        np.array([[-84.0, 900.0, 0.0], [-88.0, 500.0, 30.0], [-88.0, 90.0, -14.0]]),
        np.array([[84.0, 900.0, 0.0], [88.0, 500.0, 8.0], [92.0, 90.0, -30.0]]),
    )
    feet = Dawn.feet
    legs = Dawn.legs

    def __init__(self):
        self.face = Face(36, turn("x", 11), open_eyes=False)
        self.hands = [
            Hand(self.LEFT[2], frame((-0.84, 0.46, -0.28), (-0.25, 0.10, -1)), False, [(8, 12, 8), (9, 13, 8), (10, 14, 9), (12, 16, 10)], 1.2, [(20, -30, 6), (38, -60, 10), (46, -86, 12), (49, -104, 14)]),
            Hand(self.RIGHT[2], frame((0.88, 0.42, -0.12), (0.10, 0.10, -1)), True, [(8, 12, 8), (9, 13, 8), (10, 14, 9), (12, 16, 10)], 1.2, [(20, -30, 6), (38, -60, 10), (46, -86, 12), (49, -104, 14)]),
        ]

    def torso(self, P):
        d = trunk(P - [0, HIP, 0], False)
        for joint in (self.LEFT[0], self.RIGHT[0]):
            d = union(d, ellipsoid(P, joint, (52, 52, 50)), 32)
        return d

    def arms(self, P):
        d = None
        for arm, hand in zip((self.LEFT, self.RIGHT), self.hands):
            e = union(chain(P, arm, [46, 37, 26], 14), hand(P), 13)
            d = e if d is None else np.minimum(d, e)
        return d

    def skull(self, P):
        """The head with its hair, as a veil finds it."""
        Q = self.face.local(P)
        h = self.face.head
        d = np.linalg.norm(Q - [0, -10, 0], axis=1) - 150
        near = np.abs(Q).max(1) < 260
        if near.any():
            q = Q[near]
            e = h.field(q) - 9 * smoothstep(-8, 12, h.hair_depth(q))
            d[near] = union(e, ellipsoid(q, (0, -30, -100), (40, 40, 36)), 20)
        return d

    def under(self, P):
        d = union(self.torso(P), self.legs(P), 46)
        d = np.minimum(d, self.arms(P))
        neck = chain(P, [(0, 1440, -18), (0, 1572, -4)], [52, 46], 10)
        return union(np.minimum(d, neck), self.skull(P), 14)

    def bare(self, P):
        neck = chain(P, [(0, 1440, -18), (0, 1572, -4)], [52, 46], 10)
        # Under the gown it is drawn in, so that it never comes through the cloth.
        chest = np.maximum(self.torso(P) + 3 + 13 * smoothstep(1398, 1350, P[:, 1]) * smoothstep(118, 96, np.abs(P[:, 0])), 1240 - P[:, 1])
        return np.minimum(np.minimum(self.arms(P), union(union(neck, self.skull(P), 14), chest, 18)), self.feet(P))
