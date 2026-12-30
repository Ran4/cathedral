"""Where the wall of the city stands: its runs between the gates, its bays and its towers, by the rules of the game
(`build_fortifications` in src/city/mod.rs and `layout` in src/city/wall_ground/ring.rs).

Plan metres. Along a side of the wall one counts from its corner in the plan. Heights are over the line that the wall follows,
which is level in the one city and goes with the ground in the other.
"""
import json
from dataclasses import dataclass
from math import ceil, floor
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
RING = np.array(json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())["wall_polygon_xz"], float)
# As `WALL_OPENINGS`: the middle of every way through, and how wide it is.
OPENINGS = dict(wool=((-24.5, 357.0), 18.0), stone=((346.5, 94.5), 28.0), harne=((10.5, -465.5), 18.0), river=((-353.5, -94.5), 37.0), reed=((-318.5, -374.5), 6.0))
THICK, WALK, REACH = 3.2, 14.0, 6 * 2**0.5
# So many bays are drawn as one piece.
PIECE = 8


def side(edge):
    """A side of the wall: its first corner, its way, its length and the way to the city."""
    a, b = RING[edge], RING[(edge + 1) % len(RING)]
    long = float(np.hypot(*(b - a)))
    d = (b - a) / long
    n = np.array((-d[1], d[0]))
    return a, d, long, n if n @ (RING.mean(0) - a) > 0 else -n


def cut(edge):
    """What the gates take out of a side, as (from, to), and what is left of an opening that goes on round the corner."""
    a, d, long, _ = side(edge)
    gaps, over = [], 0.0
    for at, wide in OPENINGS.values():
        u = (np.array(at) - a) @ d
        if 0 <= u <= long and np.hypot(*(a + d * u - at)) <= 32:
            gaps.append((max(u - wide / 2, 0.0), min(u + wide / 2, long)))
        c, e, back, _ = side(edge - 1)
        v = (np.array(at) - c) @ e
        if 0 <= v <= back and np.hypot(*(c + e * v - at)) <= 32:
            over = max(over, v + wide / 2 - back)
    return sorted(gaps), over


@dataclass
class Piece:
    """A few bays of one run, from `u0` to `u1` along the side."""

    edge: int
    run: int
    first: int
    count: int
    bay: float
    u0: float

    @property
    def u1(self):
        return self.u0 + self.bay * self.count

    @property
    def name(self):
        return f"wall {self.edge} {self.run} {self.first:02}"

    @property
    def middle(self):
        a, d, _, _ = side(self.edge)
        return a + d * (self.u0 + self.u1) / 2


def pieces():
    out = []
    for edge in range(len(RING)):
        gaps, over = cut(edge)
        long = side(edge)[2]
        ends = [0.0, *(e for gap in gaps for e in gap), long]
        for run, (u0, u1) in enumerate((a, b) for a, b in zip(ends[::2], ends[1::2]) if b - a > 0.2):
            count = ceil((u1 - u0) / 8 - 1e-9)
            bay = (u1 - u0) / count
            first = ceil((over + THICK * 0.65) / bay) if over > 0 and u0 == 0 else 0
            # How far off a piece is, is measured from its middle, so none may be much longer than the others.
            parts = max(round((count - first) / PIECE), ceil((count - first) / 10))
            marks = [first + round((count - first) * i / parts) for i in range(parts + 1)]
            out += [Piece(edge, run, a, b - a, bay, u0 + a * bay) for a, b in zip(marks, marks[1:])]
    return out


def number(text):
    """`stable_hash` of the game."""
    seed = 2166136261
    for letter in text.encode():
        seed = (seed ^ letter) * 16777619 & 0xFFFFFFFF
    return seed


@dataclass
class Tower:
    index: int
    middle: np.ndarray
    high: float
    corner: bool

    @property
    def name(self):
        return f"tower {self.index + 1:02}"


def towers():
    points = [(p, True) for p in RING]
    for edge in range(len(RING)):
        a, d, long, _ = side(edge)
        count = floor(long / 115) + 1
        points += [(a + d * long * i / count, False) for i in range(1, count)]
    arches = []
    for edge in range(len(RING)):
        a, d, _, _ = side(edge)
        arches += [(a + d * u, a + d * v) for u, v in cut(edge)[0]]

    def far(p, a, b):
        t = np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
        return np.hypot(*(a + (b - a) * t - p))

    kept = [(k, p, c) for k, (p, c) in enumerate(points) if all(far(p, *arch) >= REACH for arch in arches)]
    return [Tower(k, np.asarray(p, float), 18 + number(f"wall-tower-{k}") % 500 / 100, c) for k, p, c in kept]


if __name__ == "__main__":
    all_ = pieces()
    print(len(all_), "pieces", sum(p.count for p in all_), "bays", [(p.name, round(p.u0, 1), round(p.u1, 1)) for p in all_])
    print(len(towers()), "towers", [(t.name, t.middle.round(1).tolist(), t.high, t.corner) for t in towers()])
