"""The banners on tall poles along the great stair, which hang there on Bellday: `assets/places/stair_banners.bin`.

    blender --background --threads 2 --python scripts/tally/banners.py

The old picture of the Gradine has them: narrow and as long as two people are high, each from a bar across a pole with a
gilded knob, in madder, two blues, weld and bleached linen, with one star with eight rays and no letters. Star and
edge are gold, and madder on the two of weld. One star: the Church allows no picture of two lights.

`assets/places/stair_banners.tsv` says where they stand, how they are turned and which it is. A pole counts from the step
beside it, and a cloth from the bar that it hangs from, since it swings about that (`src/city/stair_banners.rs`).
"""
import sys
from math import cos, pi, sin
from pathlib import Path
from struct import pack as packed

import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from chapter import DYES, GOLD  # noqa: E402
from kit import UP, Frame, Kit, vec  # noqa: E402
from yard import CANVAS  # noqa: E402

FILE = Path(__file__).resolve().parents[2] / "assets/places/stair_banners"
MAGIC = b"BANNER01"
# From below the coping of the wall that it stands in up to the top, and where the bar is: how high and how far before it.
FOOT, TOP, BAR, BEFORE = -0.25, 6.30, 5.78, 0.085
WIDE, LONG = 1.10, 2.95
# Oak that has gone dark, times the picture of the timber, and its gilding.
OAK, GILT = vec(0.42, 0.36, 0.31), vec(2.6, 1.75, 0.62)
CLOTHS = dict(
    red=(DYES["red"], GOLD), blue=(vec(0.036, 0.045, 0.078), GOLD), pale=(vec(0.125, 0.150, 0.185), GOLD),
    gold=(DYES["gold"], DYES["red"]), white=(DYES["white"], GOLD * vec(0.95, 0.85, 0.75)),
)


def frame(x=0.0, y=0.0, z=0.0):
    f = Frame()
    f.o = vec(x, y, z)
    return f


def pole():
    k = Kit(3)
    k.pole(vec(0, FOOT, 0), vec(0, TOP, 0), 0.047, OAK, n=7, thin=0.8, ends=False, spread=0.0)
    half = WIDE / 2 + 0.13
    k.pole(vec(-half, BAR, BEFORE - 0.012), vec(half, BAR, BEFORE - 0.012), 0.024, OAK * 0.9, n=6, thin=1.0, ends=False, spread=0.0)
    # The gilded knob, and a small one at both ends of the bar.
    k.oak.brush, k.oak.shift = GILT, np.zeros(2)
    k.lathe(k.oak, frame(0, TOP, 0), [(0.040, -0.05), (0.075, 0.02), (0.040, 0.08), (0.070, 0.17), (0.0, 0.42)], 7)
    for way in (-1, 1):
        f = frame(way * half, BAR, BEFORE - 0.012)
        f.x, f.y, f.z = UP, vec(way, 0, 0), vec(0, 0, way)
        k.lathe(k.oak, f, [(0.024, -0.01), (0.045, 0.03), (0.0, 0.11)], 5)
        # Cords from the ends of the bar up to the pole.
        k.pole(vec(way * (half - 0.05), BAR + 0.02, BEFORE - 0.012), vec(0, BAR + 0.36, 0.03), 0.009, vec(1.10, 0.80, 0.42), n=3, thin=1.0, ends=False, spread=0.0)
    return k


def halves(ring, axis, line):
    """What of a convex ring lies on each side of a line across the cloth."""
    found = []
    for way in (1, -1):
        kept = []
        for a, b in zip(ring, ring[1:] + ring[:1]):
            p, q = (a[axis] - line) * way, (b[axis] - line) * way
            if p >= 0:
                kept.append(a)
            if p * q < 0:
                kept.append(tuple(c + (d - c) * p / (p - q) for c, d in zip(a, b)))
        if abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(kept, kept[1:] + kept[:1]))) > 1e-6:
            found.append(kept)
    return found


def cloth(name, seed):
    """A cloth from the bar at 0 down to `-LONG`. It falls in folds that grow on the way down."""
    k, r = Kit(5), np.random.default_rng(seed)
    colour, edge = CLOTHS[name]
    turns, swell = r.uniform(0, 2 * pi, 3), r.uniform(0.85, 1.15)

    def depth(u, v):
        deep = swell * v * (0.062 * sin(u * 8.2 + turns[0]) + 0.030 * sin(u * 15.0 + turns[1])) + 0.050 * sin(v * 2.6 + turns[2]) * v
        # In the middle it does not go back into its pole.
        return max(deep, -0.025) if abs(u) < 0.1 else deep

    def at(u, v, off=0.0):
        # In the folds it is a little narrower at the foot.
        return vec(u * WIDE * (1 - 0.07 * v), -v * LONG, depth(u, v) + off)

    def look(u, v):
        e = 1e-3
        n = np.cross(at(u + e, v) - at(u - e, v), at(u, v - e) - at(u, v + e))
        return n / np.linalg.norm(n)

    us = [-0.5, -0.41, -0.25, -0.08, 0.08, 0.25, 0.41, 0.5]
    vs = [0.0, 0.035, 0.20, 0.40, 0.60, 0.80, 0.955, 1.0]
    for i, (a, b) in enumerate(zip(us, us[1:])):
        for j, (c, d) in enumerate(zip(vs, vs[1:])):
            rim = i in (0, len(us) - 2) or j in (0, len(vs) - 2)
            ring = [(a, c), (b, c), (b, d), (a, d)]
            # Its hem is worn, and no two parts of it are as long.
            low = {q: 0.012 * sin(9 * q + turns[1]) for q in (a, b)}
            places = [(u, v + (low[u] if v == 1.0 else 0.0)) for u, v in ring]
            for way in (1, -1):
                k.cloth.brush, k.cloth.shift = (edge if rim else colour) / CANVAS, np.zeros(2)
                # Both sides bend along the same line, or the one behind would come out through the other.
                for part in (places[:3], [places[0], *places[2:]]):
                    tones = [(0.88 + 1.9 * depth(u, v) * way) * (1.0 - 0.16 * max(0.0, v - 0.7) / 0.3) for u, v in part]
                    k.cloth.face([at(u, v, 0.002 * way) for u, v in part], look((a + b) / 2, (c + d) / 2) * way, [(u * WIDE, v * LONG) for u, v in part], normals=[look(u, v) * way for u, v in part], tones=tones)

    def sewn(ring, way):
        """What is sewn on lies on the cloth as that is drawn, flat between its lines."""
        parts = [ring]
        for axis, lines in enumerate((us, vs)):
            for line in lines[1:-1]:
                parts = [half for part in parts for half in halves(part, axis, line)]
        for part in parts:
            places = [at(u, v) for u, v in part]
            for p, (u, v) in zip(places, part):
                p[2] = np.interp(u, us, [np.interp(v, vs, [depth(a, b) for b in vs]) for a in us]) + 0.012 * way
            k.cloth.face(places, vec(0, 0, way), [(u * WIDE, v * LONG) for u, v in part])

    # The star: four long rays and four short, in the upper half.
    share = WIDE / LONG
    middle = 0.36
    for way in (1, -1):
        k.cloth.brush, k.cloth.shift = edge / CANVAS, np.zeros(2)
        for i in range(8):
            t, long = i * pi / 4, 0.385 if i % 2 == 0 else 0.225
            ray = [(0.075, t - pi / 8), (long, t), (0.075, t + pi / 8)]
            places = [(0.0, middle), *((q * sin(e), middle + q * cos(e) * share) for q, e in ray)]
            sewn(places, way)
        # Under it a row of three lozenges.
        for i in range(3):
            v = 0.66 + 0.085 * i
            places = [(-0.062, v), (0.0, v - 0.030), (0.062, v), (0.0, v + 0.030)]
            sewn(places, way)
    return k


def build():
    meshes = dict(pole=pole().oak.arrays())
    for n, name in enumerate(CLOTHS):
        meshes[name] = cloth(name, 40 + n).cloth.arrays()
    return meshes


def places():
    """Where each stands on the map, which way it is turned, and what hangs there."""
    rows = (line.split("\t") for line in FILE.with_suffix(".tsv").read_text().splitlines())
    return [(float(x), float(z), float(turn), name) for x, z, turn, name in rows]


def step(x, z):
    """How high the stair is beside a place, by `stairs.tsv`, as `Stair::at` has it: the one whose flight passes it."""
    root = Path(__file__).resolve().parents[2]
    best = None
    for row in (root / "crates/cathedral-sim/src/terrain/stairs.tsv").read_text().splitlines()[1:]:
        q = [float(v) for v in row.split("\t")]
        foot, head, sides, high = np.array(q[:2]), np.array(q[2:4]), np.array(q[5:9]).reshape(2, 2), np.array(q[9:13]).reshape(2, 2)
        long = np.linalg.norm(head - foot)
        way = (head - foot) / long
        d = np.array((x, z)) - foot
        along, side = d @ way, d[1] * way[0] - d[0] * way[1]
        share = along / long
        if not 0 <= share <= 1:
            continue
        left, right = sides[0] + (sides[1] - sides[0]) * share
        off = max(left - side, side - right, 0.0)
        if best is None or off < best[0]:
            across = np.clip((side - left) / (right - left), 0, 1)
            low, top = high[:, 0] + (high[:, 1] - high[:, 0]) * across
            best = off, low + (top - low) * share
    return best


def write():
    # It does its work only when it is the program itself.
    from pack import batches

    out = build()
    FILE.with_suffix(".bin").write_bytes(b"".join([MAGIC, packed("<2I", len(out), 0), *batches(out)]))
    print("packed", FILE.with_suffix(".bin").stat().st_size, "bytes,", {name: len(a["i"]) for name, a in out.items()})


if __name__ == "__main__":
    write()
