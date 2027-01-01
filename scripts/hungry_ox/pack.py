"""Write the Hungry Ox for the game, one file for each city.

    uv run --no-project --with numpy python scripts/hungry_ox/pack.py ROOM-level.npz ROOM-terraces.npz [OUT]
    uv run --no-project --with numpy python scripts/hungry_ox/pack.py --told   # hungry_ox.tsv alone

The rooms come from bake.py. `src/city/pack.rs` reads the files; their batches are, in this order:

* oak, stone, plaster, plain, glow, flame: what is within, with the light of its flames in its corners;
* a "+" before the name: the same faces again where the sky comes to them, to lay on top in the colour of the sky;
* out oak, out iron, out ston: what hangs and lies outside, in the light of the city.

The colours of the first two are the squares of what the file says, over 4: a dark room needs fine steps near
black. All counts from the corner of the house, and up from its floor. `hungry_ox.tsv` has what stands in the
rooms in each city, and the lamps and the fires. The walls and the floors are those of hollow.py.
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

PICTURE = dict(oak=(0.152, 0.126, 0.100), stone=(0.569, 0.513, 0.408), plaster=(0.410, 0.351, 0.257), plain=(1, 1, 1))
NOON = np.array([1.8, 1.7, 1.5])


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


def told(out):
    """What stands in the rooms, the lamps and the fires."""
    rows = []
    for city, drop in form.DROP.items():
        _, _, inside, outside = form.build(city)
        for ring, low, high in [*inside.solids, *outside.solids]:
            numbers = [low + drop, high + drop, *np.asarray(ring, float).ravel()]
            rows.append("\t".join([city, *(f"{n:.4f}" for n in numbers)]))
        if city == "level":
            for x, y, z, _, lumens, _ in outside.lights:
                rows.append(f"light\t{x:.3f}\t{y:.3f}\t{z:.3f}\t{lumens:.0f}")
            pot = min(inside.lights, key=lambda l: abs(l[4] - 300_000))
            rows.append(f"light\t{pot[0]:.3f}\t{pot[1]:.3f}\t{pot[2]:.3f}\t{pot[4]:.0f}")
            for (x, y, z), wide, high in inside.fires:
                rows.append(f"fire\t{x:.3f}\t{y:.3f}\t{z:.3f}\t{wide:.3f}\t{high:.3f}")
    (out / "hungry_ox.tsv").write_text("\n".join(rows) + "\n")


def main():
    out = Path(sys.argv[3]) if len(sys.argv) > 3 else HERE.parents[1] / "assets/places"
    if sys.argv[1:] == ["--told"]:
        return told(HERE.parents[1] / "assets/places")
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
        data = b"".join([b"HUNGRYO1", struct.pack("<2I", len(parts), 0), *parts])
        (out / f"hungry_ox_{city}.bin").write_bytes(data)
        print(f"{city}: {len(data)} bytes, {count[0]} corners and {count[1]} triangles, {count[2]} and {count[3]} again for the day")
    told(out)


if __name__ == "__main__":
    main()
