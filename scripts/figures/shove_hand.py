# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy"]
# ///
"""The player's right hand on a coin at the long board of the Hungry Ox, for `src/evening/shove/rig.rs`.

It is made as the two that hold the map (`map_hands.py`): flat and low over the wood, so that the player sees the
coin before the fingers and not under them, with two fingertips on it behind its middle. Writes assets/figures/shove_hand.bin, with one block as they have:

    SHOVHAND, then u32 corners, u32 indices, corners of 9 x f32, indices of u32

    uv run --script scripts/figures/shove_hand.py
"""

import map_hands

map_hands.SHAPES["shoving"] = dict(
    fingers=(
        (27.5, -86, 73, 8.7, 3.0, (9, 13, 8)),
        (9.5, -90, 80, 9.0, 0.8, (10, 14, 9)),
        (-9.0, -87, 75, 8.6, -2.2, (11, 16, 10)),
        (-26.0, -79, 59, 7.6, -7.0, (12, 17, 11)),
    ),
    thumb=((24, -38, 8), 65, 10.5, (4, 8, 10), 40, -40),
    ball=8,
)

if __name__ == "__main__":
    data = b"SHOVHAND" + map_hands.block("shoving", True)
    target = map_hands.ROOT / "assets/figures/shove_hand.bin"
    target.write_bytes(data)
    print("wrote", target, len(data), "bytes")
