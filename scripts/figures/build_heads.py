"""Model, paint and pack the 38 heads and the hats of the town.

    nice blender --background --threads 4 --python scripts/figures/build_heads.py
    nice blender --background --threads 4 --python scripts/figures/build_heads.py -- --only 4,7 --no-pack

Writes assets/figures/heads.bin (all shapes, see `pack`), assets/textures/npc/heads/head_XX.ktx2 (one
painting per sitter with its mip chain) and assets/textures/npc/hats.ktx2 (one for all the hats). The shapes follow scripts/figures/measures.json, which
trace_portraits.py takes from assets/textures/npc/face_XX.png. Run that first if a portrait changes.
Every run gives the same bytes.
"""

import argparse
import sys
from pathlib import Path
from struct import pack as struct_pack

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]

import hat_paint  # noqa: E402
import hats  # noqa: E402
import paint  # noqa: E402
import surface  # noqa: E402
from field import COUNT  # noqa: E402
from generate_lanthorn_limestone import ktx2  # noqa: E402

ROOT = HERE.parents[1]
MAGIC = b"HEADS\x02\0\0"
DETAILS = ("near", "mid", "far")
# The game counts from the neck joint, in metres, with -Z forward and the sitter's right at +X.
EYE_Y, MIDDLE_F = 124.0, -3.0


def block(mesh, down=0.0, shade=None):
    """One mesh: counts, then positions (1/100 mm), normals, picture, movement and triangles.

    A hat has no lids to move. It keeps the shade in its folds there, and in the jaw's place how
    much of the way it goes with the shoulders. Its linen may hang far down the back, so its
    positions are kept to 1/50 mm."""
    fine = 100 if shade is None else 50
    P = np.column_stack([-mesh.P[:, 0], mesh.P[:, 1] + EYE_Y - down, MIDDLE_F - mesh.P[:, 2]])
    N = np.column_stack([-mesh.N[:, 0], mesh.N[:, 1], -mesh.N[:, 2]])
    v = len(P)
    assert v < 65536 and np.abs(P).max() * fine < 32700
    out = np.zeros(v, dtype=[("p", "<i2", 3), ("n", "i1", 3), ("eye", "u1"), ("uv", "<u2", 2), ("move", "i1", 4)])
    out["p"] = np.round(P * fine)
    out["n"] = np.round(np.clip(N, -1, 1) * 127)
    # The picture of a head goes round it, and the last strip at the nape lies past its edge.
    assert mesh.uv.min() > -1e-3 and mesh.uv.max() < 2
    out["uv"] = np.round(np.maximum(mesh.uv, 0) * 8192)
    # How a closing lid carries the vertex (1/8 mm down and forward), and how it follows the jaw.
    out["move"][:, 0] = np.round(np.clip(mesh.move[:, 0] * 8, -127, 127) if shade is None else shade * 127)
    out["move"][:, 1] = np.round(np.clip(mesh.move[:, 1] * 8, -127, 127))
    out["move"][:, 2] = np.round(np.clip(mesh.move[:, 2], 0, 1) * 127)
    out["eye"] = mesh.move[:, 3] > 0.5
    # Handedness: x and f both turned, so the winding stands.
    T = mesh.T.astype("<u2")
    return struct_pack("<II", v, T.size) + out.tobytes() + T.tobytes() + b"\0" * (-(T.size * 2 + v * 18) % 4)


def landmarks(h, bare):
    """What poses and hands need to know of each head, in the game's metres: the crown over the
    hair, the back of the head, the nape, the reach of the ears, the chin."""
    top = bare.P[np.abs(bare.P[:, 0]) < 25, 1].max()
    back = bare.P[:, 2].min()
    nape = bare.P[(np.abs(bare.P[:, 1] + 100) < 14) & (np.abs(bare.P[:, 0]) < 25), 2].min()
    side = np.abs(bare.P[:, 0]).max()
    y = lambda v: (v + EYE_Y) / 1000
    return struct_pack("<5f", y(top), (MIDDLE_F - back) / 1000, (MIDDLE_F - nape) / 1000, side / 1000, y(h.chin))


def main(argv):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--only", help="numbers of the portraits to paint")
    p.add_argument("--no-paint", action="store_true")
    p.add_argument("--no-pack", action="store_true")
    a = p.parse_args(argv)
    chosen = [int(v) for v in a.only.split(",")] if a.only else range(COUNT)
    if not a.no_paint:
        out = ROOT / "assets/textures/npc/heads"
        out.mkdir(parents=True, exist_ok=True)
        for index in chosen:
            picture, _ = paint.paint(index, ROOT / "assets/textures/npc")
            (out / f"head_{index:02}.ktx2").write_bytes(ktx2(picture))
            print("painted", index, flush=True)
        if not a.only:
            (ROOT / "assets/textures/npc/hats.ktx2").write_bytes(ktx2(hat_paint.paint_hats()))
            print("painted the hats", flush=True)
    if a.no_pack:
        return
    marks, blocks = [], []
    for index in range(COUNT):
        for covered in (False, True):
            for detail in DETAILS:
                h, mesh = surface.build(index, detail, covered)
                blocks.append(block(mesh))
                if detail == "near" and not covered:
                    marks.append(landmarks(h, mesh))
        print("modelled", index, flush=True)
    # In the order of `Hat` in the game (heads.rs).
    for name, make in hats.HATS.items():
        near = make()
        for mesh in (near, hats.simpler(near, 420 if name in ("wrapped", "veil") else 260)):
            blocks.append(block(mesh, 119.0, hats.hollows(mesh)))
            print(name, len(mesh.P), "vertices", len(mesh.T), "triangles", flush=True)
    at = len(MAGIC) + 8 + 20 * COUNT + 4 * (len(blocks) + 1)
    offsets = [at]
    for b in blocks:
        offsets.append(offsets[-1] + len(b))
    data = MAGIC + struct_pack("<II", COUNT, len(blocks)) + b"".join(marks)
    data += struct_pack(f"<{len(offsets)}I", *offsets) + b"".join(blocks)
    target = ROOT / "assets/figures/heads.bin"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(data)
    print("wrote", target, len(data), "bytes")


main(sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else [])
