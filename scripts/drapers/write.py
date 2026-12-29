# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy"]
# ///
"""Write the shaded halls for the game: assets/places/drapers.bin, which src/city/drapers/pack.rs reads.

    uv run scripts/drapers/write.py SHADED.npz [OUT.bin]

The numbers are small, for there are many corners: places in steps of a fraction of a millimetre from the lowest
corner of each mesh, pictures in steps of their widest reach, and colours by their square root, since most of them
are dark.
"""
import sys
from pathlib import Path
from struct import pack

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
from reach import HALLS, ROOT  # noqa: E402

MAGIC = b"DRAPERS1"
# The largest colour that a corner can have.
BRIGHT = 4.0
ORDER = ("core", "curb", "plaster", "rubble", "tile", "flags", "pane", "lit", "oak", "stone", "ware", "wool", "small", "slats", "veil")


def tangents(a):
    """Which way the picture runs over each corner, for its relief. The fourth number is the hand of it as the game
    has it, with the green of a relief towards the top of the picture."""
    p, uv, i, n = a["p"].astype(float), a["uv"].astype(float), a["i"].astype(int), a["n"].astype(float)
    e1, e2 = p[i[:, 1]] - p[i[:, 0]], p[i[:, 2]] - p[i[:, 0]]
    d1, d2 = uv[i[:, 1]] - uv[i[:, 0]], uv[i[:, 2]] - uv[i[:, 0]]
    turn = np.sign(d1[:, 0] * d2[:, 1] - d2[:, 0] * d1[:, 1])[:, None]
    t, b = np.zeros_like(p), np.zeros_like(p)
    for k in range(3):
        np.add.at(t, i[:, k], (e1 * d2[:, 1:] - e2 * d1[:, 1:]) * turn)
        np.add.at(b, i[:, k], (e2 * d1[:, :1] - e1 * d2[:, :1]) * turn)
    t -= n * (t * n).sum(1, keepdims=True)
    long = np.linalg.norm(t, axis=1, keepdims=True)
    side = np.cross(n, np.where(np.abs(n[:, 1:2]) < 0.9, (0.0, 1.0, 0.0), (1.0, 0.0, 0.0)))
    t = np.where(long > 1e-9, t / np.maximum(long, 1e-9), side / np.linalg.norm(side, axis=1, keepdims=True))
    hand = np.where((np.cross(n, t) * b).sum(1) > 0, -1.0, 1.0)
    return np.concatenate([t, hand[:, None]], 1)


def batch(name, a):
    p, uv, count = a["p"].astype(float), a["uv"].astype(float), len(a["p"])
    assert count < 65536 and a["i"].max() < count, f"{name}: {count} corners"
    low = p.min(0)
    step, span = max(np.ptp(p, 0).max() / 65535, 1e-9), max(np.abs(uv).max() / 32767, 1e-9)
    rows = [name.encode().ljust(8, b"\0"), pack("<2I5f", count, a["i"].size, *low, step, span)]
    rows.append(np.concatenate([np.uint16(np.round((p - low) / step)), np.int16(np.round(a["h"][:, None] * 1000)).view(np.uint16)], 1).astype("<u2").tobytes())
    for way in (np.pad(a["n"], ((0, 0), (0, 1))), tangents(a)):
        rows.append(np.int8(np.round(way * 127)).tobytes())
    rows.append(np.int16(np.round(uv / span)).astype("<i2").tobytes())
    colour = np.concatenate([np.sqrt(np.clip(a["c"][:, :3] / BRIGHT, 0, 1)), np.ones((count, 1))], 1)
    rows.append(np.uint8(np.round(colour * 255)).tobytes())
    rows.append(a["i"].astype("<u2").tobytes())
    return b"".join(rows)


if __name__ == "__main__":
    made = np.load(sys.argv[1])
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "assets/places/drapers.bin"
    data, total, corners = [MAGIC], {}, 0
    # First the six halls, and then what is within the lofts over two of them, each with its count before it.
    lofts = [n for n in HALLS if f"{n}/~lights" in made.files]
    for k, (mark, n) in enumerate([*(("", n) for n in HALLS), *(("~", n) for n in lofts)]):
        if k in (0, len(HALLS)):
            data.append(pack("<I", len(lofts) if mark else len(HALLS)))
        h = HALLS[n]
        meshes = {name: {key: made[f"{n}/{mark}{name}/{key}"] for key in ("p", "n", "uv", "c", "i", "h")} for name in ORDER if f"{n}/{mark}{name}/i" in made.files}
        solids, lights = made[f"{n}/{mark}solids"], made[f"{n}/{mark}lights"]
        flues = np.zeros((0, 4)) if mark else made[f"{n}/flues"]
        data.append(h.id.encode().ljust(24, b"\0") + pack("<2f4I", *h.place, len(meshes), len(solids), len(lights), len(flues)))
        for name, a in meshes.items():
            data.append(batch(name, a))
            total[mark + name] = total.get(mark + name, 0) + len(a["i"])
            corners += len(a["p"])
        for row in solids:
            ring = row[:16][~np.isnan(row[:16])]
            data.append(pack("<I3f", len(ring) // 2, *row[16:]) + ring.astype("<f4").tobytes())
        data.append(lights[:, :5].astype("<f4").tobytes())
        data.append(flues[:, :3].astype("<f4").tobytes())
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(b"".join(data))
    print("wrote", out, out.stat().st_size, "bytes,", sum(total.values()), "triangles,", corners, "corners", total)
