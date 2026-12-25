# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy", "pillow"]
# ///
"""Model, paint and pack the horse of the road parties, the oxen of the Tallage, the wagon and a child.

    uv run scripts/animals/build_animals.py [--skins DIR] [--forms]

Writes assets/figures/animals.bin and assets/textures/npc/animals/{horse,ox}.ktx2. Blender takes out
the triangles that a flat side does not need; its result is kept in DIR, and used if it is there.
The pack, little endian:

    "ANIMALS1", then for each animal u32 where its block begins
    a block:  u32 joints, u32 corners, u32 triangles
              each joint's place at rest, 3 f32, in metres from the street, facing -Z
              the fetlock of a fore leg and of a hind leg, each (y, z) f32
              each corner: 3 i16 place in tenths of a millimetre, 3 i8 normal, a byte for nothing,
                           2 u16 picture, 4 u8 joints, 4 u8 weights
              3 u16 for each triangle

With --forms it writes assets/figures/wagon.bin and child.bin and nothing else, for they have no picture of
their own:

    "WAGON001" or "CHILD001", then for each part (`PARTS` in wagon.py) u32 where its block begins
    a block:  u32 corners, u32 triangles
              each corner: 3 i16 place in tenths of a millimetre, 3 i8 normal, a byte for nothing,
                           2 i16 picture in 4096ths, 3 u8 colour, a byte for nothing
              3 u16 for each triangle
"""
import argparse
import importlib
import subprocess
import sys
from pathlib import Path
from struct import pack

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(HERE.parent)]

import coat  # noqa: E402
from generate_ilvane_stone import ktx2  # noqa: E402

COATS = dict(horse=("bay", "grey"), ox=("black", "pale"))


def skin_of(name, folder):
    kept = folder / f"{name}.npz"
    if not kept.exists():
        blender = ["blender", "--background", "--threads", "2", "--python", str(HERE / "simplify.py"), "--", name, str(kept)]
        subprocess.run(blender, check=True)
    z = np.load(kept)
    return z["P"], z["T"]


def picture_places(mesh, animal):
    box = np.array([animal.BOXES[c] for c in mesh.chart], float)
    return (box[:, :2] + mesh.uv * (box[:, 2:] - box[:, :2])) / animal.SHEET


def block(mesh, animal):
    count = len(mesh.P)
    assert count < 65536 and np.abs(mesh.P).max() < 3.27
    heaviest = np.argsort(-mesh.w, 1, kind="stable")[:, :4]
    share = np.take_along_axis(mesh.w, heaviest, 1)
    share = share / share.sum(1, keepdims=True)
    parts = np.floor(share * 255)
    # The largest share takes what rounding left, so that the four are whole.
    parts[:, 0] += 255 - parts.sum(1)
    uv = picture_places(mesh, animal)
    assert uv.min() >= 0 and uv.max() <= 1, (uv.min(), uv.max())
    corners = np.zeros(count, [("at", "<i2", 3), ("up", "i1", 3), ("_", "u1"), ("uv", "<u2", 2), ("joint", "u1", 4), ("weight", "u1", 4)])
    corners["at"] = np.round(mesh.P * 10000)
    corners["up"] = np.round(mesh.N / np.linalg.norm(mesh.N, axis=1, keepdims=True) * 127)
    corners["uv"] = np.round(uv * 65535)
    corners["joint"], corners["weight"] = heaviest, parts
    rest = np.array([animal.REST[name] for name in animal.JOINTS], "<f4")
    fetlocks = np.array([animal.FORE["fetlock"], animal.HIND["fetlock"]], "<f4")
    return pack("<3I", len(rest), count, len(mesh.T)) + rest.tobytes() + fetlocks.tobytes() + corners.tobytes() + mesh.T.astype("<u2").tobytes()


def form_block(P, T, N, uv, colour):
    assert len(P) < 65536 and np.abs(P).max() < 3.27 and np.abs(uv).max() < 7.99
    corners = np.zeros(len(P), [("at", "<i2", 3), ("up", "i1", 3), ("_", "u1"), ("uv", "<i2", 2), ("colour", "u1", 3), ("__", "u1")])
    corners["at"], corners["up"] = np.round(P * 10000), np.round(N * 127)
    corners["uv"], corners["colour"] = np.round(uv * 4096), np.round(colour * 255)
    return pack("<2I", len(P), len(T)) + corners.tobytes() + T.astype("<u2").tobytes()


def packed(magic, blocks):
    at, table, blocks = len(magic) + 4 * len(blocks), b"", [b + b"\0" * (-len(b) % 4) for b in blocks]
    for b in blocks:
        table += pack("<I", at)
        at += len(b)
    return magic + table + b"".join(blocks)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--skins", type=Path, default=ROOT / "target" / "animals")
    p.add_argument("--no-pictures", action="store_true")
    p.add_argument("--forms", action="store_true")
    a = p.parse_args()
    if a.forms:
        import child
        import wagon

        for name, parts in ("wagon", wagon.PARTS), ("child", {"child": child.child}):
            pack = packed(f"{name.upper()}001".encode(), [form_block(*make()) for make in parts.values()])
            (ROOT / f"assets/figures/{name}.bin").write_bytes(pack)
            print(name, len(pack), "bytes")
        return
    a.skins.mkdir(parents=True, exist_ok=True)
    pictures = ROOT / "assets/textures/npc/animals"
    pictures.mkdir(parents=True, exist_ok=True)
    blocks = []
    for name, looks in COATS.items():
        animal = importlib.import_module(name)
        coats = importlib.import_module(f"{name}_coat").COATS
        mesh = animal.build(*skin_of(name, a.skins))
        blocks.append(block(mesh, animal))
        print(name, len(mesh.P), "corners", len(mesh.T), "triangles", len(blocks[-1]), "bytes")
        if not a.no_pictures:
            both = np.concatenate([coat.paint(mesh, animal, coats[look]) for look in looks])
            assert both.shape == (1024, 1024, 3)
            (pictures / f"{name}.ktx2").write_bytes(ktx2(both))
            Image.fromarray(both).save(a.skins / f"{name}.png")
    (ROOT / "assets/figures/animals.bin").write_bytes(packed(b"ANIMALS1", blocks))


if __name__ == "__main__":
    main()
