"""Tools for the forms of animals: distance fields that melt into each other, in metres.

An animal stands with -Z ahead, as everything that walks in the game, and is the same on both sides.
A field gives for each point about how far outside the skin it lies. Only numpy.
"""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "figures"))
from field import curve, smoothstep, union, carve  # noqa: E402,F401


def unit(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def ball(P, at, r, tilt=0.0, turn=0.0):
    """An ellipsoid. `tilt` lifts its front end and `turn` takes the front end outwards (radians)."""
    q = P - np.asarray(at, float)
    if turn:
        c, s = np.cos(turn), np.sin(turn)
        q = np.stack([q[:, 0] * c + q[:, 2] * s, q[:, 1], q[:, 2] * c - q[:, 0] * s], 1)
    if tilt:
        c, s = np.cos(tilt), np.sin(tilt)
        q = np.stack([q[:, 0], q[:, 1] * c + q[:, 2] * s, q[:, 2] * c - q[:, 1] * s], 1)
    r = np.broadcast_to(np.asarray(r, float), 3)
    k0 = np.linalg.norm(q / r, axis=1)
    k1 = np.linalg.norm(q / r**2, axis=1)
    return k0 * (k0 - 1) / np.maximum(k1, 1e-9)


def rod(P, a, b, ra, rb=None, flat=1.0):
    """A muscle, a bone or a sinew from a to b. `flat` < 1 makes it thinner from side to side."""
    rb = ra if rb is None else rb
    a, b = np.asarray(a, float), np.asarray(b, float)
    ab = b - a
    t = np.clip(((P - a) @ ab) / (ab @ ab), 0, 1)
    q = P - (a + t[:, None] * ab)
    if flat != 1.0:
        q = q * [1 / flat, 1, 1]
        return (np.linalg.norm(q, axis=1) - (ra + (rb - ra) * t)) * (0.5 + 0.5 * flat)
    return np.linalg.norm(q, axis=1) - (ra + (rb - ra) * t)


class Loft:
    """A body drawn over cross-sections along a straight axis in the middle plane.

    `rows` are (t, up, down, half width, where between down and up it is widest, how square), with t
    in metres along the axis. The two ends are closed by the rows themselves, which should get small."""

    def __init__(self, start, end, rows, x=0.0):
        self.o = np.array([x, *start], float)
        self.axis = unit([0, *(np.asarray(end, float) - start)])
        # Up is over the back of a body, along the crest of a neck and out of the brow of a head.
        up = np.array([0, self.axis[2], -self.axis[1]])
        self.up = up if up[1] > 0 or abs(up[1]) < 1e-9 and up[2] < 0 else -up
        rows = np.array(rows, float)
        self.t0, self.t1 = rows[0, 0], rows[-1, 0]
        self.at = [curve(rows[:, 0], rows[:, k]) for k in range(1, rows.shape[1])]

    def local(self, P):
        q = P - self.o
        return q @ self.axis, q @ self.up, q[:, 0]

    def point(self, t, v, x=0.0):
        return self.o + self.axis * t + self.up * v + np.array([x, 0, 0])

    def __call__(self, P):
        t, v, x = self.local(P)
        inside = np.clip(t, self.t0, self.t1)
        up, down, half, mid, square = (f(inside) for f in self.at)
        middle = -down + (up + down) * mid
        high = np.where(v > middle, up - middle, middle + down)
        a, b = np.abs(x) / np.maximum(half, 1e-3), np.abs(v - middle) / np.maximum(high, 1e-3)
        q = (a**square + b**square) ** (1 / square)
        # How far it is to the skin along the way out, times how much the skin leans there.
        far = np.hypot(x, v - middle)
        d = np.where(q > 1e-6, far * (1 - 1 / np.maximum(q, 1e-6)), -np.minimum(half, high))
        d = np.maximum(d, -np.minimum(half, high))
        over = np.abs(t - inside)
        return np.where(over > 0, np.hypot(np.maximum(d, 0), over), d)


def melt(parts):
    """Join fields one after the other. A part is (field, how softly it goes over into the rest)."""
    out = None
    for d, k in parts:
        out = d if out is None else union(out, d, k) if k > 0 else np.minimum(out, d)
    return out


def slope(field, P, h=0.002):
    g = np.stack([field(P + e) - field(P - e) for e in np.eye(3) * h], 1)
    return g / np.maximum(np.linalg.norm(g, axis=1, keepdims=True), 1e-9)
