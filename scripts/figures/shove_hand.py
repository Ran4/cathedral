# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy"]
# ///
"""The player's right hand on a coin at the long board of the Hungry Ox, for `src/evening/shove/rig.rs`.

It is made as the two that hold the map (`map_hands.py`): two fingertips lie on the coin behind its middle, and
the others are drawn in. Writes assets/figures/shove_hand.bin, with one block as they have:

    SHOVHAND, then u32 corners, u32 indices, corners of 9 x f32, indices of u32

    uv run --script scripts/figures/shove_hand.py
"""

import map_hands

map_hands.SHAPES["shoving"] = dict(
    fingers=(
        (27.5, -86, 73, 8.7, -1.4, (17, 25, 13)),
        (9.5, -90, 80, 9.0, 1.0, (22, 30, 16)),
        (-9.0, -87, 75, 8.6, -0.8, (40, 50, 28)),
        (-26.0, -79, 59, 7.6, -2.8, (46, 52, 30)),
    ),
    thumb=((24, -38, 8), 65, 10.5, (4, 12, 14), 30, -52),
    ball=8,
)

if __name__ == "__main__":
    data = b"SHOVHAND" + map_hands.block("shoving", True)
    target = map_hands.ROOT / "assets/figures/shove_hand.bin"
    target.write_bytes(data)
    print("wrote", target, len(data), "bytes")
