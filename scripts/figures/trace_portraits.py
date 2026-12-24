#!/usr/bin/env -S uv run
# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow", "scipy"]
# ///
"""Measure the painted portraits, so that each head can be modelled after its own sitter.

    uv run scripts/figures/trace_portraits.py            # writes scripts/figures/measures.json
    uv run scripts/figures/trace_portraits.py --sheet X.png   # and draws the measures over the paintings

The irises, the outline and the hairline are found in the pictures. The lids, the nose, the
mouth, the ears and the chin were read off enlargements by hand and stand in the tables below.
All numbers are pixels in the 256 px paintings, y downwards.
"""

import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import (
    binary_closing,
    binary_fill_holes,
    binary_opening,
    gaussian_filter,
    gaussian_filter1d,
    label,
    map_coordinates,
)

ROOT = Path(__file__).resolve().parents[2]
NPC = ROOT / "assets/textures/npc"
COUNT = 38

# Per eye, first the one on the left of the picture, from the middle of the iris:
# outer corner x, y, inner corner x, y, the height of the upper and of the lower lid.
EYES = {
    0: [[-14,4,16,3,-4,6],[13,4,-16,4,-4,6.5]],
    1: [[-16,2,17,4,-4.5,7],[15,2.5,-17,4.5,-4.5,7]],
    2: [[-13,1.5,17,4,-4.5,8],[14,3,-17,4.5,-4.5,8]],
    3: [[-12,1,17,4.5,-4,7],[14,1.5,-16,4,-4,7]],
    4: [[-16,1.5,17,5.5,-5,8],[17,2,-18,5,-5,8]],
    5: [[-15,1.5,18,3.5,-4.5,7],[15,2,-18,4,-4.5,7]],
    6: [[-13,1,17,3.5,-4,7.5],[13,2,-17,4.5,-4,7]],
    7: [[-13,1.5,16,3.5,-4,6.5],[13,2,-17,3.5,-4,7]],
    8: [[-14,1,17,4.5,-4,6.5],[14,1.5,-17,4.5,-4,6.5]],
    9: [[-15,2.5,17,4,-4.7,8],[15,2.5,-18,4.5,-4,8.5]],
    10: [[-14,1,17,3.5,-4.5,7],[14,2,-16,4,-4,7]],
    11: [[-14,2.5,15,3,-3,6],[14,2,-16,3.5,-3,6]],
    12: [[-13,2,17,3.5,-4,7],[13,2.5,-16,4,-4,7]],
    13: [[-14,1,16,4.5,-4,7],[15,2,-16,4,-4,7]],
    14: [[-14,1.5,16,3,-2.5,5.5],[14,2.5,-17,3,-2.7,5]],
    15: [[-14,1,17,4,-4,8],[15,2,-17,4.5,-4,8]],
    16: [[-13,2.5,17,4,-3.5,7.5],[15,2.5,-17,4.5,-3.5,7.5]],
    17: [[-15,1.5,17,5,-4.5,7.5],[15,2.5,-17,5,-4.5,7.5]],
    18: [[-14,2.5,16,3,-4,6],[14,3,-16,4,-3.5,6]],
    19: [[-13,1.5,17,5,-4,8],[13,2,-16,5,-4,8]],
    20: [[-14,2.5,17,3.5,-4,7],[15,2.5,-17,5,-4,7]],
    21: [[-14,1.5,17,3.5,-4.3,7],[15,1.5,-18,4.5,-4.3,7]],
    22: [[-14,1,16,4,-4,7],[14,3,-17,3,-2,6]],
    23: [[-15,2.5,17,4,-4,8],[15,3.5,-17,5,-4,8]],
    24: [[-17,1.5,18,4,-5,8],[17,2,-19,4.5,-5,8]],
    25: [[-17,1,18,4,-5,8],[18,1.5,-19,3.5,-5.3,8]],
    26: [[-17,1.5,19,3.5,-4.7,8.5],[17,2,-18,3.5,-4.7,8]],
    27: [[-17,2,18,3,-4.3,8],[17,2.5,-17,3.5,-4.7,8]],
    28: [[-17,1.5,18,4,-5,7.5],[17,1.5,-19,4.5,-5,8]],
    29: [[-16,3,18,4,-4.3,8.5],[16,2,-19,3.5,-4.3,8.5]],
    30: [[-17,2,18,3.5,-4.5,8],[17,2.5,-18,4.5,-4.7,8]],
    31: [[-17,2,18,3,-4.3,7.5],[16,2.5,-17,4,-4.5,8]],
    32: [[-15,1,17,4,-4.5,8],[16,2,-17,5,-4.3,8]],
    33: [[-16,3,18,4,-4.3,8.5],[16,2,-19,4,-4.3,8.5]],
    34: [[-15,1.5,17,4,-4,7.5],[15,2.5,-17,4.5,-4,7]],
    35: [[-15,1,16,4.5,-4,7.5],[15,2,-17,5,-4,7.5]],
    36: [[-16,1.5,17,5,-4.5,8],[17,2,-19,5,-4.7,8]],
    37: [[-14,1.5,16,3.5,-4,6.7],[14,3,-18,4.5,-4,7]],
}
# Tip x, y, the wings' x, their height, the nostrils' height, the foot of the nose.
NOSE = {
    0: [124,146,103,150,150,155,159],
    1: [124,162,109,147,166,171,176],
    2: [127,160,109,148,161,166,171],
    3: [126,148,112,146,152,157,162],
    4: [123,171,109,146,175,180,185],
    5: [128,156,107,150,158,164,169],
    6: [127,158,109,150,161,166,172],
    7: [125,148,108,146,152,156,160],
    8: [126,150,111,144,153,158,164],
    9: [124,166,109,149,169,174,179],
    10: [124,150,106,147,153,159,165],
    11: [126,143,109,147,145,150,155],
    12: [123,149,108,146,153,158,163],
    13: [123,149,109,146,152,157,162],
    14: [123,144,108,150,147,152,157],
    15: [126,155,111,145,158,163,168],
    16: [125,156,105,148,160,165,170],
    17: [126,165,112,147,168,174,179],
    18: [125,134,110,150,137,142,146],
    19: [126,173,109,146,176,180,187],
    20: [124,162,109,146,164,169,174],
    21: [125,159,109,148,162,167,172],
    22: [126,148,108,148,151,156,160],
    23: [126,173,111,147,176,181,186],
    24: [125,155,110,149,157,160,163],
    25: [125,154,108,149,156,160,163],
    26: [125,153,109,149,156,160,163],
    27: [124,155,108,150,157,161,165],
    28: [123,157,108,148,159,163,167],
    29: [125,157,108,149,160,163,168],
    30: [126,157,109,149,159,163,167],
    31: [124,156,108,150,158,162,167],
    32: [125,161,111,148,164,168,173],
    33: [125,159,110,149,162,166,171],
    34: [125,160,108,147,163,168,172],
    35: [126,160,110,149,163,169,174],
    36: [123,163,108,146,166,171,176],
    37: [124,156,107,147,159,163,168],
}
# Corners x, y (left, right), then in the middle: the gap, the top and the bottom of the lips.
MOUTH = {
    0: [98,186,158,185,183.5,178,190],
    1: [102,199,154,199,198.5,191,208],
    2: [102,193,158,193,192.5,189,199],
    3: [104,182,152,182,181.5,177.5,188],
    4: [103,206,153,206,206,197.5,216.5],
    5: [99,194,160,194,191.5,186,200.5],
    6: [100,196,159,196,193,191,196],
    7: [102,183,153,183,182,177,189],
    8: [104,183,154,182.5,182,176,191.5],
    9: [102,203,156,202.5,202,194.5,212],
    10: [98,187.5,156,187.5,188,182,196.5],
    11: [104,178.5,153,178.5,178,174.5,182.5],
    12: [102,184,154,184,184,179,192],
    13: [104,182.5,149,182,182.5,176,191.5],
    14: [101,178.5,157,178.5,177.5,173.5,185],
    15: [105,187.5,151,187.5,187,181,196],
    16: [101,194.5,156,194.5,194,190.5,200.5],
    17: [106,197.5,152,197.5,197,190,207],
    18: [102,171,154,171,168.5,164,177],
    19: [101,207,155,207,207,204,212.5],
    20: [102,196,153,195.5,195.5,190,205],
    21: [101,197,157,196.5,196.5,190,206],
    22: [99,186,156,185.5,184,180.5,191.5],
    23: [105,208,152,207.5,207.5,201,217],
    24: [105,181,152,181,181,173.5,192.5],
    25: [103,179.5,151,179,179,172,189.5],
    26: [103,180.5,152,180.5,180.5,174.5,190.5],
    27: [104,184,151,184,183.5,176,194],
    28: [101,187.5,153,187,187,178.5,198],
    29: [103,188.5,155,188,188,180.5,198.5],
    30: [103,188.5,152,188.5,188.5,181,199],
    31: [102,191,154,191,190.5,181.5,200.5],
    32: [104,193,152,193,193,185,205],
    33: [102,193.5,155,193,193,185.5,203.5],
    34: [101,194,151,194,194.5,187.5,203.5],
    35: [105,193,153,192.5,193,186,202.5],
    36: [101,197.5,153,197,197,190,207.5],
    37: [102,190.5,154,190.5,190,185,199],
}
# Chin, top and bottom of the ears, hairline in the middle, eyebrows over the pupil.
FACE = {
    0: [240,108,169,42,98],
    1: [248,119,178,63,110],
    2: [238,112,176,36,98],
    3: [224,104,159,31,94],
    4: [249,122,176,55,112],
    5: [246,108,172,50,98],
    6: [236,112,178,37,96],
    7: [229,118,172,38,101],
    8: [226,106,161,55,99],
    9: [249,121,178,48,107],
    10: [238,109,168,42,98],
    11: [226,103,168,31,84],
    12: [226,114,170,44,98],
    13: [223,105,159,64,98],
    14: [229,106,171,45,92],
    15: [226,110,168,44,98],
    16: [244,111,177,42,104],
    17: [236,124,173,55,112],
    18: [222,105,161,38,87],
    19: [248,119,181,50,116],
    20: [246,115,174,59,106],
    21: [245,113,174,45,104],
    22: [238,103,168,45,98],
    23: [249,125,182,76,117],
    24: [230,128,160,54,109],
    25: [227,120,160,50,108],
    26: [229,119,161,69,109],
    27: [231,123,167,62,110],
    28: [236,117,163,50,107],
    29: [237,118,168,52,106],
    30: [237,117,164,67,107],
    31: [236,118,170,62,107],
    32: [239,126,170,54,109],
    33: [239,118,171,49,107],
    34: [238,112,170,66,106],
    35: [238,117,173,52,107],
    36: [242,114,170,50,104],
    37: [238,112,173,43,99],
}
# Sex, age 0..1 (folds and hollows), fullness -1..1, beard 0..1, the cut of the hair.
WHO = {
    0: ["m",0.75,0.1,0.8,"short"],
    1: ["m",0.05,0,0,"short"],
    2: ["f",0.95,-0.2,0,"back"],
    3: ["m",0.5,-0.7,0,"cropped"],
    4: ["f",0.05,0.05,0,"parted"],
    5: ["m",0.4,0.1,0.7,"cropped"],
    6: ["m",1,-0.4,0,"thin"],
    7: ["f",0.45,0.9,0,"parted"],
    8: ["m",0.25,-0.8,0,"short"],
    9: ["f",0.1,0.25,0,"parted"],
    10: ["m",0.45,0,0.6,"cropped"],
    11: ["m",0.85,0.7,0,"thin"],
    12: ["f",0.6,0.1,0,"parted"],
    13: ["m",0.1,-0.2,0,"fringe"],
    14: ["m",0.5,0.8,0,"short"],
    15: ["f",0.25,-0.3,0,"parted"],
    16: ["m",0.85,0,1,"cropped"],
    17: ["f",0.05,0.05,0,"parted"],
    18: ["m",0.45,1,0,"short"],
    19: ["f",0.95,-0.5,0,"back"],
    20: ["m",0.2,-0.1,0,"fringe"],
    21: ["f",0.45,0.1,0,"back"],
    22: ["m",0.7,-0.1,1,"cropped"],
    23: ["m",0,0.1,0,"short"],
    24: ["f",0,0.6,0,"parted"],
    25: ["f",0,0.6,0,"parted"],
    26: ["m",0,0.5,0,"short"],
    27: ["m",0,0.6,0,"short"],
    28: ["f",0,0.35,0,"parted"],
    29: ["f",0,0.35,0,"parted"],
    30: ["m",0,0.3,0,"short"],
    31: ["m",0,0.4,0,"short"],
    32: ["f",0,0.2,0,"parted"],
    33: ["f",0,0.2,0,"parted"],
    34: ["m",0,0.1,0,"fringe"],
    35: ["f",0.25,0.1,0,"parted"],
    36: ["f",0.2,0,0,"parted"],
    37: ["f",0.8,0,0,"parted"],
}
# The paintings are lit from the left, so the hairline is taken there and mirrored.
# These two have next to no hair on that side.
HAIR_FROM_THE_RIGHT = {6, 11}


def load(index):
    return np.asarray(Image.open(NPC / f"face_{index:02}.png").convert("RGB")).astype(float)


def irises(grey):
    """A dark disc between lighter whites. The lids cover the top and bottom, so only the sides count."""
    turn = np.linspace(0, 2 * np.pi, 48, endpoint=False)
    side = np.abs(np.cos(turn)) > 0.6
    found = []
    for guess in (95, 161):
        best = None
        for cy in np.arange(104, 146, 0.5):
            for cx in np.arange(guess - 9, guess + 9.1, 0.5):
                for r in (5, 5.5, 6, 6.5, 7, 7.5):
                    disc = [
                        map_coordinates(grey, [cy + q * r * np.sin(turn), cx + q * r * np.cos(turn)], order=1)[side]
                        for q in (0.3, 0.6, 0.85)
                    ]
                    rim = [cy + 1.25 * r * np.sin(turn)[side], cx + 1.25 * r * np.cos(turn)[side]]
                    white = map_coordinates(grey, rim, order=1)
                    score = white.mean() - np.mean(disc) - 0.3 * white.std()
                    if best is None or score > best[0]:
                        best = (score, cx, cy, r)
        found.append([float(v) for v in best[1:]])
    return found


def outline(image):
    """Left and right edge of the head on each row, just inside the pale halo around it."""
    ground = np.array([64, 53, 45.0]).mean()
    rows = []
    for y in range(256):
        edges = []
        for flip in (False, True):
            line = image[y][::-1] if flip else image[y]
            light = gaussian_filter1d(line.mean(1), 0.8)
            over = np.where(light - ground > 14)[0]
            if len(over) == 0 or over[0] > 120:
                edges.append(None)
                continue
            k = over[0]
            while k < 125 and light[k + 1] >= light[k]:
                k += 1
            change = np.abs(np.diff(gaussian_filter1d(line[k : k + 11], 0.7, axis=0), axis=0)).sum(1)
            e = k + int(np.argmax(change)) + 0.5
            edges.append(float(255 - e if flip else e))
        rows.append(edges)
    return rows


def hairline(index, image, iris, edges):
    """How far from the middle line the hair begins, row by row from the crown to the eyes."""
    chin, ear_top, ear_foot, line, brow = FACE[index]
    cx = (iris[0][0] + iris[1][0]) / 2
    ey = (iris[0][1] + iris[1][1]) / 2
    Y, X = np.mgrid[:256, :256]
    inside = np.zeros((256, 256), bool)
    for y, (a, b) in enumerate(edges):
        if a is not None and b is not None:
            inside[y, int(a) + 2 : int(b) - 1] = True
    top = np.where(inside.any(1))[0].min()
    soft = gaussian_filter(image, (1.2, 1.2, 0))
    grey = image.mean(2)
    rough = np.sqrt(np.maximum(gaussian_filter(grey**2, 2) - gaussian_filter(grey, 2) ** 2, 0))
    F = np.dstack([soft, rough * 1.5])
    out = np.abs(X - cx)
    hair = F[inside & (Y < line - 7) & (Y > top + 3) & (out < 45)]
    skin = F[
        inside
        & (((Y > line + 9) & (Y < brow - 9) & (out < 34)) | ((np.abs(out - 44) < 8) & (Y > ey + 14) & (Y < ey + 34)))
    ]
    # Fisher's line between a sample of the hair and one of the forehead and the cheeks.
    w = np.linalg.solve(np.cov(hair.T) + np.cov(skin.T) + np.eye(4) * 4, hair.mean(0) - skin.mean(0))
    score = (F - (hair.mean(0) + skin.mean(0)) / 2) @ w / ((hair.mean(0) - skin.mean(0)) / 2 @ w)
    mask = (gaussian_filter(score, 1.3) > -0.05) & inside
    mask &= (Y < line + 4) | (out > 28)
    mask |= inside & (Y < line - 6) & (out < 50)
    mask = binary_closing(binary_opening(mask), iterations=2)
    lab, count = label(mask)
    mask = binary_fill_holes(lab == np.bincount(lab[mask]).argmax())
    side = 1 if index in HAIR_FROM_THE_RIGHT else -1
    begin = []
    last = 0.0
    for y in range(int(top), int(ey) + 1):
        if y < line - 3:
            begin.append(0.0)
            continue
        span = np.arange(0, 92)
        hit = mask[y, np.clip((cx + side * span).astype(int), 0, 255)]
        d = float(span[hit][0]) if hit.any() else last
        if y > brow - 9:  # an eyebrow is not hair, and none reaches out this far
            beyond = span[hit & (span >= max(last, 62))]
            d = min(float(beyond[0]), last + 1.6) if len(beyond) else last + 0.35
        last = min(max(last, d), 90.0)
        begin.append(last)
    begin = np.maximum.accumulate(gaussian_filter1d(np.array(begin), 1.5))
    return int(top), [round(float(v), 1) for v in begin]


def draw(index, m):
    S = 3
    im = Image.fromarray(load(index).astype("uint8")).resize((256 * S, 256 * S), Image.BICUBIC)
    d = ImageDraw.Draw(im)
    p = lambda x, y: ((x + 0.5) * S, (y + 0.5) * S)
    for (cx, cy, r), (ox, oy, ix, iy, up, low) in zip(m["iris"], m["eyes"]):
        t = np.linspace(0, 1, 17)
        for peak, colour in ((up, (0, 255, 0)), (low, (0, 255, 255))):
            y = oy + (iy - oy) * t + (peak - (oy + iy) / 2) * (1 - np.abs(2 * t - 1) ** 2.2)
            d.line([p(cx + ox + (ix - ox) * a, cy + b) for a, b in zip(t, y)], fill=colour)
        d.ellipse([*p(cx - r, cy - r), *p(cx + r, cy + r)], outline=(255, 0, 255))
    n, q = m["nose"], m["mouth"]
    marks = [(n[0], n[1]), (n[2], n[4]), (n[3], n[4]), ((n[2] + n[3]) / 2, n[6]), (q[0], q[1]), (q[2], q[3])]
    marks += [((q[0] + q[2]) / 2, v) for v in q[4:]] + [(128, m["face"][0])]
    for x, y in marks:
        X, Y = p(x, y)
        d.ellipse([X - 3, Y - 3, X + 3, Y + 3], outline=(255, 255, 0))
    for y in range(0, 256, 2):
        for e in m["outline"][y]:
            if e is not None:
                d.point(p(e, y), fill=(255, 60, 60))
    cx = (m["iris"][0][0] + m["iris"][1][0]) / 2
    for s in (-1, 1):
        d.line([p(cx + s * v, m["crown"] + k) for k, v in enumerate(m["hairline"]) if v > 0], fill=(255, 40, 40), width=2)
    d.text((6, 6), str(index), fill=(255, 255, 0))
    return im


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--sheet", type=Path)
    args = parser.parse_args()
    measures = []
    for index in range(COUNT):
        image = load(index)
        iris = irises(np.asarray(Image.fromarray(image.astype("uint8")).convert("L")).astype(float))
        edges = outline(image)
        crown, begin = hairline(index, image, iris, edges)
        sex, age, full, beard, cut = WHO[index]
        measures.append(
            dict(
                iris=iris, eyes=EYES[index], nose=NOSE[index], mouth=MOUTH[index], face=FACE[index],
                sex=sex, age=age, full=full, beard=beard, cut=cut, crown=crown, hairline=begin, outline=edges,
            )
        )
    text = "[\n" + ",\n".join(json.dumps(m) for m in measures) + "\n]\n"
    (Path(__file__).parent / "measures.json").write_text(text)
    if args.sheet:
        sheet = Image.new("RGB", (8 * 384, 5 * 384))
        for index, m in enumerate(measures):
            sheet.paste(draw(index, m).resize((384, 384), Image.LANCZOS), (index % 8 * 384, index // 8 * 384))
        sheet.save(args.sheet)
