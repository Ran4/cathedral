# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy"]
# ///
"""The left hand that carries the player's lantern, for `src/lantern/rig.rs`.

It is made as the two that hold the map (`map_hands.py`), shut round a grip that lies across the palm.
Writes assets/figures/lantern_hand.bin, with one block as they have:

    LAMPHAND, then u32 corners, u32 indices, corners of 9 x f32, indices of u32

    uv run --script scripts/figures/lantern_hand.py
"""

import map_hands

# As `hand.BUSY["gripping"]`, but hanging from the first joints of the fingers, and the thumb along the
# grip over the forefinger.
map_hands.SHAPES["carrying"] = dict(
    fingers=(
        (27.5, -86, 72, 8.8, 0.8, (62, 74, 44)),
        (9.5, -90, 80, 9.1, 0.2, (70, 78, 48)),
        (-9.0, -87, 75, 8.6, -0.6, (68, 76, 46)),
        (-26.0, -79, 59, 7.6, -1.8, (56, 62, 44)),
    ),
    thumb=((22, -38, 7), 66, 10.4, (6, 24, 28), (10, -70, 50), (-0.1, -0.45, -0.9)),
    ball=11,
)

if __name__ == "__main__":
    data = b"LAMPHAND" + map_hands.block("carrying", False)
    target = map_hands.ROOT / "assets/figures/lantern_hand.bin"
    target.write_bytes(data)
    print("wrote", target, len(data), "bytes")
