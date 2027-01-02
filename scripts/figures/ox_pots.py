#!/usr/bin/env python3
"""Where a pot stands before each seat of the Hungry Ox that has a table: clear of the bowls, the jugs and the dice that
lie there, and of the hands of whoever sits.

    uv run --no-project --with numpy python scripts/figures/ox_pots.py          # write it
    uv run --no-project --with numpy python scripts/figures/ox_pots.py --check  # say whether it is up to date

writes src/evening/mug/places.rs from the meshes of the rooms, so it wants `git lfs pull --include "assets/places/**"`. Run
it again when the tables or the seats are others.
"""
import re
import struct
import sys
from math import atan2, cos, hypot, pi, radians, sin
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "src/evening/mug/places.rs"
SIM = ROOT / "crates/cathedral-sim/src"
CORNER, ALONG, INTO = (-248.68213, -351.67517), (0.9961947, -0.08715574), (0.08715574, 0.9961947)
# The floor of the rooms behind lies so high over that of the taproom.
STEP = 0.12
# A pot, and the room that it is given. The hand comes to it from the right.
ROUND, CLEAR, GRID = 0.050, 0.012, 0.004
# It is to stand here, from the middle of the seat: to the right and ahead.
OWN = (0.25, 0.56)
# How far off an arm reaches on a table, and how near the body nobody has a pot.
REACH, NEAR = 0.80, 0.34


def triangles(path, magic):
    """All of a pack (`src/city/pack.rs`), without what it is made of."""
    data = path.read_bytes()
    assert data.startswith(magic), f"{path}: git lfs pull?"
    at = len(magic)
    batches, _ = struct.unpack_from("<2I", data, at)
    at += 8
    for _ in range(batches):
        corners, indices = struct.unpack_from("<2I", data, at + 8)
        at += 16
        points = np.frombuffer(data, "<f4", corners * 3, at).reshape(-1, 3)
        at += corners * 32
        order = np.frombuffer(data, "<u4", indices, at).reshape(-1, 3)
        at += indices * 4
        yield points[order]


def seats():
    """The number of each seat with a table, its middle in the city and which way it looks."""
    number = r"(-?[\d.]+)"
    pair = rf"\[{number}, {number}\]"
    text = (SIM / "round/ox_room.rs").read_text()
    block = text[text.index("pub const SEATS"):]
    block = block[:block.index("];\n")]
    n = 0
    for row in re.finditer(rf"(seat|by_the_fire)\({pair}, {pair}, {number}\)", block):
        *_, x, z, looks = row.groups()
        if row[1] == "seat":
            yield n, "taproom", float(x), float(z), radians(float(looks)), 0.0
        n += 1
    text = (SIM / "evening/rooms.rs").read_text()
    for row in re.finditer(rf"sit\({pair}, {pair}, {number}, {number}, (true|false)\)", text):
        *_, u, v, looks, _, table = row.groups()
        u, v = float(u), float(v)
        if table == "true":
            x = CORNER[0] + ALONG[0] * u + INTO[0] * v
            z = CORNER[1] + ALONG[1] * u + INTO[1] * v
            yield n, "games", x, z, radians(float(looks) + 185), STEP
        n += 1


def heights(faces, x, z, half):
    """How high the highest thing is in a square about a place, as one looks down on it."""
    wide = int(2 * half / GRID)
    field = np.zeros((wide, wide))
    low, high = faces.min(1), faces.max(1)
    near = (low[:, 0] < x + half) & (high[:, 0] > x - half) & (low[:, 2] < z + half) & (high[:, 2] > z - half)
    for a, b, c in faces[near & (low[:, 1] < 1.25)]:
        area = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0])
        if abs(area) < 1e-9:
            continue
        (i0, i1), (j0, j1) = (
            (max(int((min(a[k], b[k], c[k]) - o + half) / GRID), 0), min(int((max(a[k], b[k], c[k]) - o + half) / GRID) + 1, wide))
            for k, o in ((0, x), (2, z)))
        if i0 >= i1 or j0 >= j1:
            continue
        px, pz = np.meshgrid(x - half + (np.arange(i0, i1) + 0.5) * GRID, z - half + (np.arange(j0, j1) + 0.5) * GRID, indexing="ij")
        s = ((px - a[0]) * (c[2] - a[2]) - (pz - a[2]) * (c[0] - a[0])) / area
        t = ((b[0] - a[0]) * (pz - a[2]) - (b[2] - a[2]) * (px - a[0])) / area
        inside = (s >= -0.01) & (t >= -0.01) & (s + t <= 1.01)
        y = a[1] + s * (b[1] - a[1]) + t * (c[1] - a[1])
        part = field[i0:i1, j0:j1]
        part[inside] = np.maximum(part, y)[inside]
    return field


def written():
    rooms = {
        name: np.concatenate(list(triangles(ROOT / "assets/places" / path, magic))) + np.array([CORNER[0], 0, CORNER[1]], "f4")
        for name, path, magic in (("taproom", "hungry_ox_level.bin", b"HUNGRYO1"), ("games", "ox_rooms/games.bin", b"OXROOM01"))
    }
    half = 1.0
    steps = np.arange(-int((ROUND + CLEAR) / GRID), int((ROUND + CLEAR) / GRID) + 1)
    disc = [(i, j) for i in steps for j in steps if hypot(i, j) * GRID <= ROUND + CLEAR]
    rows, taken = [], []
    for n, room, x, z, yaw, floor in seats():
        field = heights(rooms[room], x, z, half)
        # The top of the table, and not a trencher or the stew in a bowl.
        level = np.round(field[(field > 0.60) & (field < 0.90)], 2)
        level = np.median(level[level == np.bincount((level * 100).astype(int)).argmax() / 100])
        best = None
        for right in np.arange(-0.34, 0.52, 0.01):
            for ahead in np.arange(NEAR, REACH, 0.01):
                if hypot(right, ahead) > REACH:
                    continue
                # Where the hands of guests lie (`Seat::lay_the_hands`), with the fingers and the arms.
                if abs(right) < 0.235 and ahead < 0.64:
                    continue
                px, pz = x + cos(yaw) * right - sin(yaw) * ahead, z - sin(yaw) * right - cos(yaw) * ahead
                if any(hypot(px - a, pz - b) < 0.15 for a, b in taken):
                    continue
                i, j = int((px - x + half) / GRID), int((pz - z + half) / GRID)
                spots = np.array([field[i + a, j + b] for a, b in disc])
                top, low = spots.max(), spots.min()
                if low < level - 0.015 or top > level + 0.020:
                    continue
                cost = hypot(right - OWN[0], ahead - OWN[1]) + (0.15 if right < 0 else 0.0)
                if best is None or cost < best[0]:
                    best = cost, px, pz, float(np.median(spots)), right, ahead
        assert best, f"no place for a pot before seat {n}"
        cost, px, pz, high, right, ahead = best
        taken.append((px, pz))
        rows.append(f"    ({n}, [{px:.3f}, {high + floor:.3f}, {pz:.3f}]),")
        print(f"seat {n:2} {room:8} {right:+.2f} to the right, {ahead:.2f} ahead, {high:.3f} high, {cost:.2f} off", file=sys.stderr)
    body = "\n".join(rows)
    return f"""//! Where a pot stands before each seat of the Hungry Ox that has a table: the number of the seat, and the foot
//! of the pot in the city, with its height over the floor of the taproom. Written by `scripts/figures/ox_pots.py`.
pub(super) const ON_THE_TABLE: [(usize, [f32; 3]); {len(rows)}] = [
{body}
];
"""


if __name__ == "__main__":
    text = written()
    if "--check" in sys.argv:
        sys.exit(0 if OUT.exists() and OUT.read_text() == text else "places.rs is not up to date")
    OUT.parent.mkdir(exist_ok=True)
    OUT.write_text(text)
