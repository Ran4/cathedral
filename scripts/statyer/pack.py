# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5"]
# ///
"""Pack the two statues for the game: assets/places/statues.bin.

    uv run --script scripts/statyer/pack.py FOLDER

FOLDER holds what model.py left. src/city/monuments.rs reads the file, and says what each number is.
"""

import sys
from pathlib import Path
from struct import pack

import numpy as np

OUT = Path(__file__).resolve().parents[2] / "assets/places/statues.bin"
MAGIC = b"STATUES1"
LEVELS = {"bronze": ("near", "mid", "far"), "gold": ("near", "mid", "far"), "light": ("near",), "stone": ("near", "mid"), "mortar": ("near",)}
# The pictures are laid over the colours, and their mean is less than white.
OVER_PICTURE = {"bronze": 1.28, "stone": 1.28}


def tangents(p, n, uv, i):
    """Which way the picture runs over each corner, and the hand of it as the game has it."""
    e1, e2 = p[i[:, 1]] - p[i[:, 0]], p[i[:, 2]] - p[i[:, 0]]
    d1, d2 = uv[i[:, 1]] - uv[i[:, 0]], uv[i[:, 2]] - uv[i[:, 0]]
    turn = np.sign(d1[:, 0] * d2[:, 1] - d2[:, 0] * d1[:, 1])[:, None]
    along = (e1 * d2[:, 1:] - e2 * d1[:, 1:]) * turn
    down = (e2 * d1[:, :1] - e1 * d2[:, :1]) * turn
    t, b = np.zeros_like(p), np.zeros_like(p)
    for k in range(3):
        np.add.at(t, i[:, k], along)
        np.add.at(b, i[:, k], down)
    t -= n * (t * n).sum(1, keepdims=True)
    long = np.linalg.norm(t, axis=1, keepdims=True)
    side = np.cross(n, np.where(np.abs(n[:, 1:2]) < 0.9, (0.0, 1.0, 0.0), (1.0, 0.0, 0.0)))
    t = np.where(long > 1e-9, t / np.maximum(long, 1e-9), side / np.linalg.norm(side, axis=1, keepdims=True))
    return t, np.where((np.cross(n, t) * b).sum(1) > 0, -1.0, 1.0)


def used(q):
    """Only the corners that a triangle has, and only triangles that are any."""
    P = q["V"][q["T"]]
    big = np.linalg.norm(np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]), axis=1) > 1e-7
    T = q["T"][big]
    keep, back = np.unique(T, return_inverse=True)
    return {**{k: q[k][keep] for k in ("V", "N", "C", "uv")}, "T": back.reshape(-1, 3)}


def main(folder):
    out, count = [], 0
    for who in ("dawn", "seraph"):
        z = np.load(Path(folder) / f"{who}-model.npz")
        for material, levels in LEVELS.items():
            if f"{material}/near/V" not in z.files:
                continue
            for level in levels:
                q = used({k: z[f"{material}/{level}/{k}"] for k in ("V", "N", "C", "uv", "T")})
                p, n, uv, i = q["V"], q["N"], q["uv"] - np.floor(q["uv"].min(0)), q["T"]
                if material not in OVER_PICTURE:
                    uv = 0 * uv  # there is no picture on it
                assert np.abs(p[:, [0, 2]]).max() < 8 and -1 < p[:, 1].min() and p[:, 1].max() < 31 and uv.max() < 16, (who, material, level, uv.max(0))
                t, hand = tangents(p, n, uv, i)
                colour = np.clip(q["C"][:, :3] * OVER_PICTURE.get(material, 1.0), 0, 1)
                out += [s.encode().ljust(8, b"\0") for s in (who, material, level)]
                out.append(pack("<2I", len(p), i.size))
                out.append(np.round((p + [8, 1, 8]) * 2048).astype("<u2").tobytes())
                out.append(np.round(uv * 4096).astype("<u2").tobytes())
                out.append(np.int8(np.round(n * 127)).tobytes())
                out.append(np.int8(np.round(np.column_stack([t, hand]) * 127)).tobytes())
                out.append(np.uint8(np.round(np.sqrt(colour) * 255)).tobytes())  # finer among the dark ones
                out.append(i.astype("<u4").tobytes())
                count += 1
                print(who, material, level, len(p), "corners", len(i), "triangles")
    data = MAGIC + pack("<I", count) + b"".join(out)
    OUT.write_bytes(data)
    print("packed", len(data), "bytes")


main(sys.argv[1])
