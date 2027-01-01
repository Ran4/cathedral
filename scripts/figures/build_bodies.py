"""Model, paint and pack the bodies: seven classes of dress for men and women, grown, under twelve
and stout, and their hands.

    nice blender --background --threads 4 --python scripts/figures/build_bodies.py
    nice blender --background --threads 4 --python scripts/figures/build_bodies.py -- --no-paint

Writes assets/figures/bodies.bin, assets/textures/npc/clothes/<class>_<m|f>.ktx2 and, for the hands,
assets/textures/npc/skin.ktx2.
Every run gives the same bytes.
"""

import argparse
import sys
from pathlib import Path
from struct import pack as struct_pack

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]

import cloth_paint  # noqa: E402
import clothes  # noqa: E402
import hand  # noqa: E402
import skin_paint  # noqa: E402
from generate_lanthorn_limestone import ktx2  # noqa: E402

ROOT = HERE.parents[1]
MAGIC = b"BODIES\x03\0"
DETAILS = ("near", "mid", "far")
# The order of cathedral_sim's outfit classes in the game (`class_index`).
CLASSES = ("cleric", "merchant", "craftsman", "laborer", "watch", "notable", "poor")
STEP = 1 / 30.0  # millimetres in the file


def turned(P):
    """From the picture's axes to the game's: x and forward both change sign."""
    return P * [-1, 1, -1]


def skinned(P, T, N, uv, w, kind, counts):
    """Counts, how many triangles belong to each of `clothes.OPTIONS`, the vertices and the triangles."""
    v = len(P)
    out = np.zeros(v, dtype=[("p", "<i2", 3), ("n", "i1", 3), ("kind", "u1"), ("uv", "<u2", 2), ("j", "u1", 4), ("w", "u1", 4)])
    assert v < 65536 and np.abs(P).max() / STEP < 32767
    out["p"] = np.round(turned(P) / STEP)
    out["n"] = np.round(np.clip(turned(N), -1, 1) * 127)
    out["kind"] = kind
    out["uv"] = np.round(np.clip(uv, 0, 1) * 65535)
    order = np.argsort(-w, axis=1)[:, :4]
    top = np.take_along_axis(w, order, 1)
    top = top / top.sum(1, keepdims=True)
    whole = np.floor(top * 255).astype(int)
    whole[:, 0] += 255 - whole.sum(1)  # they add up exactly
    out["j"], out["w"] = order, whole
    T = T.astype("<u2")
    head = struct_pack("<II", v, T.size) + np.asarray(counts, "<u2").tobytes()
    return head + out.tobytes() + T.tobytes() + b"\0" * (-(T.size * 2 + v * 22) % 4)


def wardrobe():
    """The cuts of every class, women before men: what is worn, how long, what is swapped and how the skirt falls."""
    out = b""
    bits = lambda names, those: sum(1 << names.index(name) for name in those)
    for name in CLASSES:
        for build in (1, 0):
            for length, worn, swapped, fall in clothes.WORN[name][build]:
                out += struct_pack("<HBB", bits(clothes.OPTIONS, ["always", *worn]), round(length * 100), bits(clothes.SWAPS, swapped))
                out += struct_pack("<9b3x", *(round(v * per) for v, per in zip(fall, clothes.FALL_STEPS)))
    return out


def rigid(mesh, colour):
    v = len(mesh.P)
    out = np.zeros(v, dtype=[("p", "<i2", 3), ("n", "i1", 3), ("rest", "u1"), ("c", "u1", 4), ("uv", "<u2", 2)])
    out["p"] = np.round(turned(mesh.P) / STEP)
    out["n"] = np.round(np.clip(turned(mesh.N), -1, 1) * 127)
    out["c"][:, :3] = np.round(np.clip(colour, 0, 2) * 127)
    out["c"][:, 3] = 127
    out["uv"] = np.round(np.clip(mesh.uv, 0, 1) * 65535)
    T = mesh.T.astype("<u2")
    return struct_pack("<II", v, T.size) + out.tobytes() + T.tobytes() + b"\0" * (-(T.size * 2 + v * 18) % 4)


def main(argv):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--no-paint", action="store_true")
    a = p.parse_args(argv)
    blocks = []
    if not a.no_paint:
        out = ROOT / "assets/textures/npc/clothes"
        out.mkdir(parents=True, exist_ok=True)
        for name in CLASSES:
            for male in (False, True):
                (out / f"{name}_{'m' if male else 'f'}.ktx2").write_bytes(ktx2(cloth_paint.paint_clothes(name, male)))
            print("painted", name, flush=True)
        (ROOT / "assets/textures/npc/skin.ktx2").write_bytes(ktx2(skin_paint.paint_hands()))
    # All three shapes of a class share its picture.
    for shape in clothes.SHAPES:
        for name in CLASSES:
            for male in (False, True):
                for detail in DETAILS:
                    blocks.append(skinned(*clothes.build(name, male, detail, shape)))
        print("dressed", shape, flush=True)
    for detail in ("near", "mid"):
        # The wearer's left is on the picture's right. The game wants left first.
        left, colour = hand.hand(detail)
        blocks += [rigid(left, colour), rigid(hand.mirror(left), colour)]
    # And at work, for those who stand near: `Doing` in the game has the same order.
    for doing in hand.BUSY:
        left, colour = hand.hand("near", doing=doing)
        blocks += [rigid(left, colour), rigid(hand.mirror(left), colour)]
    blocks.append(wardrobe())
    offsets = [len(MAGIC) + 4 + 4 * (len(blocks) + 1)]
    for b in blocks:
        offsets.append(offsets[-1] + len(b))
    data = MAGIC + struct_pack("<I", len(blocks)) + struct_pack(f"<{len(offsets)}I", *offsets) + b"".join(blocks)
    target = ROOT / "assets/figures/bodies.bin"
    target.write_bytes(data)
    print("wrote", target, len(data), "bytes")


main(sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else [])
