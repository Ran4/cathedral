"""Write the Hungry Ox for the game, one file for each city.

    uv run --no-project --with numpy python scripts/hungry_ox/pack.py ROOM-level.npz ROOM-terraces.npz [OUT]

The rooms come from bake.py. `src/city/pack.rs` reads the files; their batches are, in this order:

* oak, stone, plaster, plain, glow, flame: what is within, with the light of its flames in its corners;
* a "+" before the name: the same faces again where the sky comes to them, to lay on top in the colour of the sky;
* out oak, out iron, out ston: what hangs and lies outside, in the light of the city.

The colours of the first two are the squares of what the file says, over 4: a dark room needs fine steps near
black. All counts from the corner of the house, and up from its floor. `hungry_ox.tsv` has the solids of each city: the
house as the plan has it with the rooms cut out, and what stands in them. It has the lamps and the fires as well.
"""
import struct
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import form  # noqa: E402
from mesh import curve  # noqa: E402
from room import BAYS, CEIL, CUT, HALL, HEARTH, HOUSE, INTO, PASSAGE, U0, U1, V0, V1, WALL  # noqa: E402

PICTURE = dict(oak=(0.152, 0.126, 0.100), stone=(0.569, 0.513, 0.408), plaster=(0.410, 0.351, 0.257), plain=(1, 1, 1))
NOON = np.array([1.8, 1.7, 1.5])
WIDE, DEEP = 20.0, 28.0
HEAD = 2.56  # Of the way in from the ox, over the floor of the room.


def house(drop):
    """What is left of the ground floor, as (u from, u to, v from, v to, foot, top) over the floor of the room."""
    end, foot, top = V1 + WALL, -1.0 - drop, CEIL + 0.02
    a, b = HALL
    solids = [
        (0, U0, -INTO, end, foot, top),
        (U0, a, -INTO, V0 - WALL, foot, top),
        (a, PASSAGE[0], -INTO, -INTO + WALL, foot, top),
        (PASSAGE[1], b, -INTO, -INTO + WALL, foot, top),
        (PASSAGE[0], PASSAGE[1], -INTO, -INTO + WALL, 2.28 - drop, top),
        (b, WIDE, -INTO, V0 - WALL, foot, top),
        (a, b, -INTO + WALL, V0 - WALL, HEAD, top),
        # Between the way in and the room.
        (U0, PASSAGE[0], V0 - WALL, V0, foot, top),
        (PASSAGE[1], WIDE, V0 - WALL, V0, foot, top),
        (PASSAGE[0], PASSAGE[1], V0 - WALL, V0, PASSAGE[3], top),
        # The side to the Cut.
        (U1, WIDE, V0, CUT[0], foot, top),
        (U1, WIDE, CUT[0], CUT[1], CUT[3], top),
        (U1, WIDE, CUT[1], end, foot, top),
    ]
    # The side to the lane.
    at = U0
    for u0, u1, _, high in BAYS:
        solids += [(at, u0, V1, end, foot, top), (u0, u1, V1, end, high, top)]
        at = u1
    solids.append((at, U1, V1, end, foot, top))
    if drop:
        # There is no street under a house in the city that climbs.
        solids += [
            (U0, WIDE, V0 - WALL, end, -1.0, 0.0),
            (a, b, -INTO, V0 - WALL, -drop - 1.0, -drop),
        ]
        steps = round(drop / 0.15)
        first = V0 - WALL - 0.25 - 0.30 * steps
        for j in range(steps):
            solids.append((a, b, first + 0.30 * j, V0 - WALL, -drop, -drop + drop / steps * (j + 1)))
        solids.append((U1 + 0.12, WIDE, CUT[0], CUT[1], -0.02, 0.17))
    for u0, u1, v0, v1, low, high in solids:
        ring = [HOUSE.at(u, 0, v) for u, v in ((u0, v0), (u1, v0), (u1, v1), (u0, v1))]
        yield [(p[0], p[2]) for p in ring], low, high


def batch(name, p, n, uv, c, i):
    name = name.encode().ljust(8, b"\0")
    assert len(name) == 8 and len(p) and i.max() < len(p), name
    n = np.asarray(n, float)
    n = n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
    along = np.cross(n, np.where(np.abs(n[:, 1:2]) < 0.9, (0.0, 1.0, 0.0), (1.0, 0.0, 0.0)))
    along /= np.maximum(np.linalg.norm(along, axis=1, keepdims=True), 1e-9)
    small = lambda v, w: np.concatenate([np.round(v * 127), np.full((len(v), 1), w)], 1).astype(np.int8).tobytes()
    c = np.concatenate([np.clip(np.round(c * 255 / 4), 0, 255), np.full((len(c), 1), 64)], 1).astype(np.uint8)
    return b"".join([name, struct.pack("<2I", len(p), i.size), p.astype("<f4").tobytes(), small(n, 0), small(along, 127), uv.astype("<f4").tobytes(), c.tobytes(), i.astype("<u4").tobytes()])


def some(a, faces):
    used, i = np.unique(a["i"][faces], return_inverse=True)
    return {**{k: a[k][used] for k in ("p", "n", "uv", "c", "d")}, "i": i.reshape(-1, 3)}


def main():
    out = Path(sys.argv[3]) if len(sys.argv) > 3 else HERE.parents[1] / "assets/places"
    lamps = []
    for city, path in zip(("level", "terraces"), sys.argv[1:3]):
        drop, room = form.DROP[city], np.load(path)
        _, without, inside, outside = form.build(city)
        up = np.array([0, drop, 0])
        parts, count = [], [0, 0, 0, 0]
        fine = lambda c: 2 * np.sqrt(np.clip(c, 0, 4))
        for name in ("oak", "stone", "plaster", "plain", "glow", "flame"):
            a = {k: room[f"{name}_{k}"] for k in ("p", "n", "uv", "c", "d", "i")}
            parts.append(batch(name, a["p"] + up, a["n"], a["uv"], fine(a["c"]), a["i"]))
            count[0] += len(a["p"])
            count[1] += len(a["i"])
        for name, picture in PICTURE.items():
            a = {k: room[f"{name}_{k}"] for k in ("p", "n", "uv", "c", "d", "i")}
            seen = (curve(a["d"] * picture * NOON).max(1) * 255 > 5)[a["i"]].any(1)
            a = some(a, seen)
            parts.append(batch("+" + name, a["p"] + up, a["n"], a["uv"], fine(a["d"]), a["i"]))
            count[2] += len(a["p"])
            count[3] += len(a["i"])
        for name, a in without.items():
            tint = dict(oak=(1, 1, 1), iron=(1, 1, 1), apron=(1, 1, 1))[name]
            parts.append(batch(dict(oak="out oak", iron="out iron", apron="out ston")[name], a["p"] + up, a["n"], a["uv"], a["c"][:, :3] * tint, a["i"]))
        solids = [*house(drop), *inside.solids, *outside.solids]
        for ring, low, high in solids:
            numbers = [low + drop, high + drop, *np.asarray(ring, float).ravel()]
            lamps.append("\t".join([city, *(f"{n:.4f}" for n in numbers)]))
        data = b"".join([b"HUNGRYO1", struct.pack("<2I", len(parts), 0), *parts])
        (out / f"hungry_ox_{city}.bin").write_bytes(data)
        print(f"{city}: {len(data)} bytes, {count[0]} corners and {count[1]} triangles, {count[2]} and {count[3]} again for the day, {len(solids)} solids")
        if city == "level":
            for x, y, z, _, lumens, _ in outside.lights:
                lamps.append(f"light\t{x:.3f}\t{y:.3f}\t{z:.3f}\t{lumens:.0f}")
            pot = min(inside.lights, key=lambda l: abs(l[4] - 300_000))
            lamps.append(f"light\t{pot[0]:.3f}\t{pot[1]:.3f}\t{pot[2]:.3f}\t{pot[4]:.0f}")
            for (x, y, z), wide, high in inside.fires:
                lamps.append(f"fire\t{x:.3f}\t{y:.3f}\t{z:.3f}\t{wide:.3f}\t{high:.3f}")
    (out / "hungry_ox.tsv").write_text("\n".join(lamps) + "\n")


if __name__ == "__main__":
    main()
