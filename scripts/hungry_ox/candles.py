"""What each group of candles in the public room has of the light in its corners, so that the game can put them out.

    blender --background --threads 4 --python scripts/hungry_ox/bake.py -- OUT.bin --city level|terraces
        --candles assets/places/hungry_ox_level.bin [--samples 40]

The room is as bake.py has it, and the probes stand before the corners of the meshes that the game draws. Each group
burns alone, and then all that burns until the morning: the hearth, the lanterns, and the candles of the passage. A
corner gets the share of its light that goes out with each group. The groups are `Candles` in
`crates/cathedral-sim/src/evening/closing.rs`, all but the one in the games room, and `src/city/hungry_ox/candles.rs`
reads the file: `OXCANDLE`, how many meshes, and for each its name, how many corners, and four bytes to a corner.
"""
import struct

import numpy as np

MAGIC = b"OXCANDLE"
# In the order of `Candles`, without the games room, which has its own light.
TABLES, KITCHEN_RING, DANCE, LONG_TABLE, STAYS = range(5)
NAMES = ("tables", "kitchen ring", "dance", "long table", "stays")
# The soft lights that nobody sees stand for what people, smoke and soot throw about. They go out with what they are
# thrown about from, by the lumens, and something of it stays as long as the hearth burns.
THROWN = np.array([0.28, 0.16, 0.03, 0.18, 0.35])
RINGS = {LONG_TABLE: (18.19, 22.10), KITCHEN_RING: (15.15, 21.51)}
# The lamps that shine in from the dancing floor.
FROM_THE_DANCE = ((9.389, 25.278), (8.857, 19.201))
CANDLE = 62_000


def group(x, y, z, lumens):
    """Which group a light of the room belongs to."""
    if any(np.hypot(x - a, z - b) < 0.1 for a, b in FROM_THE_DANCE):
        return DANCE
    if lumens != CANDLE or (x < 12 and z < 15):
        return STAYS
    for ring, (a, b) in RINGS.items():
        if y > 2.3 and np.hypot(x - a, z - b) < 0.6:
            return ring
    return TABLES


def read(path, drop):
    """The corners of the meshes within, from the file of pack.py, and the light that they have there."""
    b, at, meshes = open(path, "rb").read(), 16, {}
    for _ in range(struct.unpack_from("<I", b, 8)[0]):
        name = b[at:at + 8].rstrip(b"\0").decode()
        corners, indices = struct.unpack_from("<2I", b, at + 8)
        at += 16
        p = np.frombuffer(b, "<f4", corners * 3, at).reshape(-1, 3).astype(float)
        n = np.frombuffer(b, "i1", corners * 4, at + corners * 12).reshape(-1, 4)[:, :3] / 127
        at += corners * (12 + 4 + 4 + 8 + 4)
        c = np.frombuffer(b, "u1", corners * 4, at - corners * 4).reshape(-1, 4)[:, :3] / 255
        i = np.frombuffer(b, "<u4", indices, at).reshape(-1, 3)
        at += indices * 4
        if name in ("oak", "stone", "plaster", "plain", "flame"):
            meshes[name] = dict(p=p - (0, drop, 0), n=n, c=c * c * 4, i=i, leaf=np.ones(len(i), bool))
    return meshes


def even(a, share):
    """Take the grain out: a corner goes halfway to those beside it that look the same way, three times."""
    _, same = np.unique(np.concatenate([a["p"].round(3), a["n"].round(1)], 1), axis=0, return_inverse=True)
    same = same.ravel()
    n = same.max() + 1
    got = np.stack([np.bincount(same, v, n) / np.bincount(same, minlength=n) for v in share.T], 1)
    i = same[a["i"].astype(int)]
    e = np.concatenate([i[:, (0, 1)], i[:, (1, 2)], i[:, (2, 0)]])
    e = np.concatenate([e, e[:, ::-1]])
    for _ in range(3):
        near = (np.abs(got[e[:, 0]] - got[e[:, 1]]) < 0.15).all(1)
        total, many = got.copy(), np.ones(n)
        np.add.at(total, e[near, 1], got[e[near, 0]])
        np.add.at(many, e[near, 1], 1)
        got = (got + total / many[:, None]) / 2
    return got[same]


def write(out, meshes, light):
    """`light` has for each mesh what its corners get from each group."""
    parts = []
    for name, a in meshes.items():
        if name == "flame":
            continue
        got = light[name]
        share = even(a, got / np.maximum(got.sum(1, keepdims=True), 1e-5))[:, :STAYS]
        parts.append((name, share))
        # The sum of it all should be the light that is in the file already, but for the tint of each thing.
        alike = np.corrcoef(got.sum(1), a["c"].mean(1))[0, 1]
        print(f"{name:8} {len(share):6} corners, {alike:.2f} like the file,", ", ".join(f"{n} {s:.2f}" for n, s in zip(NAMES, share.mean(0))), flush=True)
    flames = meshes["flame"]["p"]
    parts.append(("flame", light["flame"]))
    assert len(light["flame"]) == len(flames)
    with open(out, "wb") as f:
        f.write(MAGIC + struct.pack("<I", len(parts)))
        for name, share in parts:
            f.write(name.encode().ljust(8, b"\0") + struct.pack("<I", len(share)))
            f.write(np.clip(np.floor(share * 255 + 0.5), 0, 255).astype(np.uint8).tobytes())
