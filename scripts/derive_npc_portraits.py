#!/usr/bin/env -S uv run
# /// script
# requires-python = ">=3.10"
# dependencies = ["numpy", "pillow", "scipy>=1.7"]
# ///
"""Derive the town's younger faces and three intermediate ages offline.

Run with uv after changes to the first 24 framed paintings, then sample
the full palette with generate_npc_surface_maps.py --skin. Each new face
has its own layout for the front hemisphere of the existing head. Use a
thin plate spline to bring two paintings into register, keep the first
sitter's features and blend the modelling of the cheeks and brow.
"""

from pathlib import Path

import numpy as np
from PIL import Image
from scipy.interpolate import RBFInterpolator
from scipy.ndimage import gaussian_filter, map_coordinates

NPC = Path(__file__).resolve().parents[1] / "assets/textures/npc"

# Measured directly in the 256px paintings.
# pupils, brow, base of nose, mouth and half-width, chin, temple and jaw.
LANDMARKS = {
    1: (95, 160, 129, 110, 173, 198, 25, 248, 71, 57),
    2: (95, 159, 122, 103, 167, 193, 26, 245, 74, 61),
    4: (93, 162, 134, 114, 180, 207, 25, 249, 73, 62),
    9: (94, 164, 130, 109, 176, 203, 26, 249, 74, 63),
    12: (95, 159, 118, 100, 158, 185, 26, 226, 70, 57),
    13: (98, 156, 117, 101, 156, 182, 22, 222, 65, 53),
    15: (98, 159, 118, 98, 161, 189, 24, 226, 67, 55),
    17: (98, 161, 131, 115, 173, 197, 23, 236, 68, 54),
    21: (95, 161, 124, 104, 170, 197, 29, 243, 73, 62),
    23: (95, 163, 138, 119, 182, 208, 24, 249, 71, 62),
}
Y, X = np.mgrid[:256, :256].astype(float)
UV = np.stack((X, Y), axis=-1)


def anchors(layout, eye_scale=1):
    left, right, eye, brow, nose, lip, mouth, chin, temple, jaw = layout
    landmarks = [(128, 6), (128, brow), (128, nose), (128, lip), (128, chin)]
    for side, pupil in ((-1, left), (1, right)):
        landmarks += [
            (128 + side * 72, 45),
            (128 + side * temple, eye),
            (128 + side * (temple + 2), nose),
            (128 + side * jaw, lip),
            (128 + side * 16 * eye_scale**0.5, nose),
            (128 + side * mouth, lip),
            (128 + side * 18 * eye_scale**1.5, chin - 4),
            (pupil, brow),
            (pupil, eye - 6 * eye_scale**0.45),
            (pupil, eye + 6 * eye_scale**0.45),
            (pupil - 16 * eye_scale, eye),
            (pupil + 16 * eye_scale, eye),
        ]
    return np.array(landmarks, dtype=float)


def paint(num, target, eye_scale):
    base = np.asarray(Image.open(NPC / f"face_{num:02}.png").convert("RGB")).astype(float)
    uv = RBFInterpolator(anchors(target, eye_scale), anchors(LANDMARKS[num]), smoothing=1)
    x, y = uv(UV.reshape(-1, 2)).T.reshape(2, 256, 256)
    return np.stack(
        [map_coordinates(c, (y, x), order=3, mode="nearest") for c in base.transpose(2, 0, 1)],
        axis=-1,
    )


def patch(cx, cy, w, h):
    return np.exp(-(((X - cx) / w) ** 2) - ((Y - cy) / h) ** 2)[..., None]


def portrait(first, second, weight, target, eye_scale, child):
    left, right, eye, brow, nose, lip, *_ = target
    base = paint(first, target, eye_scale)
    under = paint(second, target, eye_scale)
    cheeks = patch(left - 9, nose + 8, 26, 23) + patch(right + 9, nose + 8, 26, 23)
    skin = patch(128, eye + 16, 88, 103)
    eyes = patch(left, eye, 21, 10) + patch(right, eye, 21, 10)
    detail = eyes + patch(128, nose, 19, 10) + patch(128, lip, 28, 8)
    shade = base + (under - base) * weight * np.minimum(1, 1.6 * skin)
    shade += (base - shade) * detail * 0.65
    # Round the lower face, reduce the brow and carry the warmth of blood
    # across the cheeks. Preserve the brush grain and crisp iris detail.
    if child:
        shade += child * (
            (gaussian_filter(shade, (2.3, 2.3, 0)) - shade) * skin * (1 - detail) * 0.38
        )
        shade += child * (cheeks * [37, 14, 8] + skin * [6, 5, 4])
        shade += child * patch(128, lip + 22, 48, 20) * [19, 15, 12]
        shade += child * patch(128, nose - 7, 20, 12) * [9, 7, 5]
        for x in (left, right):
            shade += child * patch(x, brow, 29, 9) * [20, 16, 12]
            shade += child * patch(x, eye + 13, 22, 6) * [16, 13, 10]
    shade += (base - gaussian_filter(base, (1.25, 1.25, 0))) * (0.30 + 0.25 * child) * skin
    # Soften the apprentice's first stubble on the two younger boys.
    if first == 1:
        chin = patch(128, lip + 27, 55, 20) * (1 - detail)
        shade += chin * (gaussian_filter(shade, (2, 2, 0)) - shade + [12, 8, 4]) * 0.8
    # The clamped edge continues around the back of the head.
    edge = np.minimum.reduce([X, Y, 255 - X, 255 - Y])
    blend = np.clip(edge / 15, 0, 1)[..., None]
    shade = [64, 53, 45] + (shade - [64, 53, 45]) * blend * blend * (3 - 2 * blend)
    return Image.fromarray(shade.clip(0, 255).astype("uint8"))


# First painting, second, contribution, layout, eye scale, cheek softness.
VARIANTS = [
    # 24–27. Two small girls, two small boys.
    (17, 9, 0.27, (92, 164, 134, 112, 160, 181, 24, 229, 83, 74), 1.2, 1.0),
    (4, 17, 0.21, (93, 162, 135, 111, 160, 180, 24, 227, 83, 74), 1.21, 1.0),
    (23, 17, 0.29, (91, 165, 132, 111, 160, 181, 25, 228, 86, 74), 1.2, 1.0),
    (1, 9, 0.35, (94, 163, 134, 112, 162, 183, 23, 230, 84, 74), 1.2, 1.0),
    # 28–31. Two schoolgirls, two schoolboys.
    (4, 9, 0.37, (93, 163, 131, 110, 163, 188, 26, 235, 79, 71), 1.12, 0.70),
    (9, 17, 0.35, (91, 163, 129, 109, 164, 188, 25, 236, 78, 69), 1.10, 0.73),
    (23, 4, 0.28, (93, 162, 130, 110, 164, 189, 25, 236, 78, 69), 1.13, 0.77),
    (1, 23, 0.39, (93, 165, 130, 109, 164, 190, 25, 235, 77, 70), 1.12, 0.73),
    # 32–34. Two adolescent girls and a second boy to accompany 23.
    (17, 4, 0.32, (95, 161, 130, 111, 168, 193, 25, 239, 73, 61), 1.06, 0.32),
    (9, 4, 0.41, (94, 163, 129, 109, 167, 194, 26, 239, 76, 65), 1.06, 0.37),
    (13, 23, 0.37, (93, 163, 129, 109, 167, 194, 25, 237, 76, 64), 1.07, 0.38),
    # 35–36. Sibbe and Renna at about thirty, retaining their original
    # eyes and hair. 37 fills the gap from fifty to the late sixties.
    (17, 21, 0.48, (95, 161, 125, 107, 169, 193, 25, 237, 71, 59), 1, 0),
    (4, 15, 0.5, (94, 162, 125, 105, 171, 199, 26, 242, 73, 60), 1, 0),
    (12, 2, 0.56, (94, 160, 120, 101, 163, 191, 26, 237, 73, 58), 1, 0),
]


if __name__ == "__main__":
    for index, recipe in enumerate(VARIANTS, 24):
        portrait(*recipe).save(NPC / f"face_{index:02}.png")
