# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "pillow", "scipy", "scikit-image", "mapbox-earcut"]
# ///
"""Cut the stone tracery of the Great Rose along the broad dark bands of its own glass.

Reads assets/textures/rose_window.png and writes flat triangles and the outlines round
them, in units of the radius of the glass, for src/city/cathedral/rose.rs.
"""
import argparse
import json
from pathlib import Path

import mapbox_earcut as earcut
import numpy as np
from PIL import Image
from scipy import ndimage as ndi
from skimage.measure import approximate_polygon, find_contours
from skimage.measure import label
from skimage.morphology import disk, skeletonize


def stone(picture):
    """The bands that are wide enough for stone, a little narrower than they are drawn."""
    soft = ndi.gaussian_filter(picture, (1.6, 1.6, 0)).max(2)
    ys, xs = np.nonzero(soft > 70)
    centre = np.array([(xs.min() + xs.max()) / 2, (ys.min() + ys.max()) / 2])
    radius = ((xs.max() - xs.min()) + (ys.max() - ys.min())) / 4
    size = picture.shape[0]
    y, x = np.mgrid[0:size, 0:size]
    r = np.hypot(x - centre[0], y - centre[1])
    band = ndi.binary_opening(soft < 62, disk(5)) & (r < radius + 30)
    band |= (r > radius - 4) & (r < radius + 30)
    # The two halves of the window are one drawing. Take the noise out with the mirror.
    mirrored = np.clip(np.rint(2 * centre[0] - np.arange(size)), 0, size - 1).astype(int)
    band = (band.astype(float) + band[:, mirrored]) / 2
    band = ndi.gaussian_filter(band, 3.2) > 0.46
    band = ndi.binary_opening(ndi.binary_closing(band, disk(4)), disk(4))
    # Free crumbs in the middle belong to the lead, not to the stone.
    parts = label(band)
    band = parts == np.bincount(parts.ravel())[1:].argmax() + 1
    # Slender: a hand's breadth of the band stays dark along the glass, as lead and shadow.
    # Where the band is narrow the stone keeps to its middle line.
    middle = ndi.binary_dilation(skeletonize(band), disk(4))
    slender = ndi.binary_erosion(band, disk(6)) | middle
    slender |= (r > radius - 7) & (r < radius + 30)
    return ndi.gaussian_filter(slender.astype(float), 3), centre, radius


def cut(rings):
    """The outlines one after the other, and flat triangles between them."""
    points = np.concatenate(rings)
    ends = np.cumsum([len(ring) for ring in rings]).astype(np.uint32)
    return {
        "points": [[round(float(x), 4), round(float(y), 4)] for x, y in points],
        "outlines": [int(e) for e in ends],
        "faces": [int(i) for i in earcut.triangulate_float64(points, ends)],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("picture", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    picture = np.asarray(Image.open(args.picture).convert("RGB")).astype(float)
    band, centre, radius = stone(picture)
    rings = []
    for line in find_contours(band, 0.5):
        line = approximate_polygon(line, 0.75)[:-1]
        area = 0.5 * np.sum(line[:, 1] * np.roll(line[:, 0], -1) - np.roll(line[:, 1], -1) * line[:, 0])
        if abs(area) > 260:
            rings.append((abs(area), (line[:, ::-1] - centre) / radius * [1, -1]))
    # The largest outline is the rim, the rest are the openings in it.
    rings = [ring for _, ring in sorted(rings, key=lambda pair: -pair[0])]
    # The rim runs counterclockwise, so the stone lies to the left of every outline.
    rim = rings[0]
    if np.sum(rim[:, 0] * np.roll(rim[:, 1], -1) - np.roll(rim[:, 0], -1) * rim[:, 1]) < 0:
        rings = [ring[::-1] for ring in rings]
    # What is seen from more than a hundred and fifty metres away: 6 cm on the Great Rose.
    simple = [approximate_polygon(np.concatenate([ring, ring[:1]]), 0.009)[:-1] for ring in rings]
    far = cut([ring for ring in simple if len(ring) > 2])
    doc = {
        "note": "made by scripts/trace_rose_tracery.py",
        "picture_radius": round(picture.shape[0] / 2 / radius, 5),
        "picture_centre": [round((picture.shape[0] / 2 - centre[0]) / radius, 5), round((centre[1] - picture.shape[0] / 2) / radius, 5)],
        **cut(rings),
        "far": {key: told for key, told in far.items() if key != "outlines"},
    }
    args.out.write_text(json.dumps(doc, separators=(",", ":")) + "\n")
    print(len(doc["points"]), "points", len(rings), "outlines", len(doc["faces"]) // 3, "triangles, from afar",
          len(far["faces"]) // 3, "triangles, radius", radius, "px")


if __name__ == "__main__":
    main()
