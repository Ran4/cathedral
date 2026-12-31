#!/usr/bin/env python3
"""What two dumps cost from every camera of the measuring plan, as rows for MATPLAN.md: python table.py THIS THAT

THIS and THAT are folders that the dump has written, THAT the one with the lever. The last number is what the difference comes to in
milliseconds: three corners to a triangle, once for the eye and once for each shadow map."""
import sys
from pathlib import Path

import numpy as np

from city import City, cascades, sun
from cost import view

MS_PER_CORNER = 0.105e-6
EYE_OVER_BODY_M = 0.65


def cost(city, name):
    eye = view(city, name)
    shown = city.shown(eye.at)
    seen = city.faces[shown & city.within(eye.planes())].sum()
    return np.array([seen, sum(city.faces[shown & city.shadow & city.within(p)].sum() for p in cascades(eye, sun(12.6)))])


def main():
    cities = [City(folder) for folder in sys.argv[1:3]]
    rows = Path(__file__).with_name("matkameror.tsv").read_text().splitlines()[1:]
    for row in rows:
        name, tp = row.split("\t")[:2]
        x, up, z, yaw, pitch = tp.split()
        this, that = (cost(city, f"{x},{z},{float(up) + EYE_OVER_BODY_M},{yaw},{pitch}") for city in cities)
        ms = (that - this).sum() * 3 * MS_PER_CORNER
        told = lambda n: f"{n:,}".replace(",", " ")
        print(f"| `{name}` | {told(this[0])} mot {told(that[0])} | {told(this[1])} mot {told(that[1])} | {ms:.2f} ms |".replace(".", ","))


if __name__ == "__main__":
    main()
