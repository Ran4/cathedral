# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy"]
# ///
"""The two hands that the player sees with the map, for `src/map/rig.rs`.

They are those of `hand.py`, which everybody in the city has, with two things to do that nobody in the
city does: one points, and one holds a sheet with the thumb on it. Writes assets/figures/map_hands.bin:

    MAPHANDS, then for the right hand that points and the left one that holds:
    u32 corners, u32 indices, corners of 9 x f32 (place, normal, picture, shade), indices of u32

Metres from the wrist, as the hands in bodies.bin: the fingers along -Y and the back of the hand along +Z.

    uv run --script scripts/figures/map_hands.py
"""

import sys
from pathlib import Path
from struct import pack
from types import ModuleType

import numpy as np

# `surface.py` takes one thing from Blender, and no hand needs it.
for name in ("mathutils", "mathutils.geometry"):
    sys.modules.setdefault(name, ModuleType(name))
sys.modules["mathutils.geometry"].delaunay_2d_cdt = None

import hand  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]

SHAPES = {
    # The forefinger straight out, the others half shut and the thumb against the middle one.
    "pointing": dict(
        fingers=(
            (27.5, -86, 75, 8.6, -1.0, (4, 7, 5)),
            (9.5, -90, 80, 9.1, 0.6, (66, 84, 52)),
            (-9.0, -87, 75, 8.6, -0.6, (74, 88, 56)),
            (-26.0, -79, 59, 7.6, -1.6, (78, 88, 58)),
        ),
        thumb=((16, -40, 7), 66, 10.4, (4, 14, 22), (9, -86, 43), (-0.2, 0.25, -0.95)),
        ball=13,
    ),
    # The sheet lies on four long fingers, and the thumb on the sheet.
    "sheet": dict(
        fingers=(
            (27.5, -86, 72, 8.8, 3.0, (10, 13, 8)),
            (9.5, -90, 80, 9.1, 0.8, (11, 14, 9)),
            (-9.0, -87, 75, 8.6, -1.8, (13, 16, 10)),
            (-26.0, -79, 59, 7.6, -5.0, (16, 18, 11)),
        ),
        thumb=((24, -38, 9), 66, 10.6, (4, 8, 8), (38, -100, 30), (-0.15, -0.1, -0.98)),
        ball=10,
    ),
}


def block(name, right):
    V, T, N, c, uv = hand.near_hand(SHAPES[name])
    if right:
        V, N, T = V * [-1, 1, 1], N * [-1, 1, 1], T[:, ::-1]
    flat = np.linalg.norm(np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]]), axis=1)
    T = T[flat > 0.05]
    # From the way the hand is modelled, palm forward, to the way the game has it.
    turn = np.array([-1.0, 1.0, -1.0])
    rows = np.column_stack([V * turn / 1000, N * turn, uv, c[:, 0]]).astype("<f4")
    return pack("<II", len(V), T.size) + rows.tobytes() + T.astype("<u4").tobytes()


if __name__ == "__main__":
    data = b"MAPHANDS" + block("pointing", True) + block("sheet", False)
    target = ROOT / "assets/figures/map_hands.bin"
    target.write_bytes(data)
    print("wrote", target, len(data), "bytes")
