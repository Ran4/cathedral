#!/usr/bin/env python3
"""Lays the two forms of a thing side by side where they change places: python swap.py OUT.png FOLDER HOUR NAME...

NAME is the whole name in `things.jsonl`, as "Saint Maren's blocks" or "Lanthorn carving". Seen from two sides, one metre beyond the
change, as large as on a screen of 1920 dots and then twice that: the near form, the far one, and four times what differs. The rest
of the city is as the game has it from there. Prints how much differs on average, of 255, and how much of the picture by more
than 30."""
import sys

import numpy as np
from PIL import Image

import look
from city import City, Eye

SIDES, LIFT, SIZE = (200, 20), 0.15, 1920


def pair(city, name, hour):
    names = np.array(city.names)
    simple = np.flatnonzero(names == name + " from afar")
    if not len(simple):
        raise SystemExit(f"{name} has no simple form")
    far = max(simple, key=lambda k: city.faces[k])
    near = [k for k in np.flatnonzero(names == name) if np.allclose(city.place[k], city.place[far])]
    start, middle = city.margins[far, 1], city.middle[far]
    goes_by = middle if city.by_middle[far] else city.place[far, :3, 3]
    keep, rows = city.margins.copy(), []
    for side in SIDES:
        way = np.array([np.sin(np.radians(side)), LIFT, np.cos(np.radians(side))])
        at = goes_by + way / np.linalg.norm(way) * (start + 1)
        look_at = middle - at
        away = np.linalg.norm(look_at)
        eye = Eye(at, np.degrees(np.arctan2(-look_at[0], -look_at[2])), np.degrees(np.arcsin(look_at[1] / away)))
        half = min(np.linalg.norm(city.reach[far]) / away * 0.42, 1 / 6)
        zoom = (0.5 - half, 0.5 - 1.2 * half, 0.5 + half, 0.5 + 1.2 * half)
        two = []
        for form in ("near", "far"):
            city.margins = keep.copy()
            if form == "near":
                city.margins[near] = [0, 0, 1e9, 1e9]
                city.margins[far] = 1e9
            picture, _ = look.draw(city, eye, int(SIZE * 2 * half) // 2 * 2, hour, zoom=zoom)
            two.append(look.shown_as(picture).astype(float))
        differs = np.abs(two[0] - two[1])
        print(f"{name}, from {side} degrees at {start:.0f} m: {city.faces[near[0]]} -> {city.faces[far]} triangles, differs by "
              f"{differs.mean():.2f}, by more than 30 in {(differs.max(2) > 30).mean():.2%}, lighter by {(two[1] - two[0]).mean():+.2f}", flush=True)
        rows.append(np.concatenate([*two, 255 - np.clip(differs * 4, 0, 255)], 1).astype(np.uint8))
    city.margins = keep
    picture = Image.fromarray(np.concatenate(rows))
    return picture.resize((picture.width * 2, picture.height * 2), Image.NEAREST)


def main():
    out, folder, hour, *names = sys.argv[1:]
    city = City(folder)
    pairs = [pair(city, name, float(hour)) for name in names]
    sheet = Image.new("RGB", (max(p.width for p in pairs), sum(p.height for p in pairs)), "white")
    down = 0
    for each in pairs:
        sheet.paste(each, (0, down))
        down += each.height
    sheet.save(out)


if __name__ == "__main__":
    main()
