#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["pillow", "numpy"]
# ///
"""Hur en yta skulle se ut med en annan färg i koden, utan att bygga eller rita om.

    uv run scripts/bild/ton.py IN.png UT.png --faktor 0.80,0.93,1.20 --yta 0.63,0.56 0.88,0.55 1,0.53 1,0.71 0.63,0.63

`--faktor` är det man gångar färgen med i linjärt ljus, alltså ny färg delad med gammal. Varje `--yta` är hörnen på en
månghörning, i andelar av bilden. Skuggor och dimma följer med, så det duger för att välja ett tal, inte för att godkänna.
"""
import argparse

import numpy as np
from PIL import Image, ImageDraw


def main():
    asked = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    asked.add_argument("bild")
    asked.add_argument("ut")
    asked.add_argument("--faktor", required=True, type=lambda text: np.array([float(n) for n in text.split(",")]))
    asked.add_argument("--yta", action="append", nargs="+", required=True, help="x,y x,y x,y ...")
    asked = asked.parse_args()
    image = Image.open(asked.bild).convert("RGB")
    mask = Image.new("L", image.size)
    for ring in asked.yta:
        corners = [tuple(float(n) for n in word.split(",")) for word in ring]
        ImageDraw.Draw(mask).polygon([(x * image.width, y * image.height) for x, y in corners], fill=255)
    shown = np.asarray(image) / 255
    light = np.where(shown <= 0.04045, shown / 12.92, ((shown + 0.055) / 1.055) ** 2.4)
    light = np.where(np.asarray(mask)[..., None] > 0, light * asked.faktor, light)
    shown = np.where(light <= 0.0031308, light * 12.92, 1.055 * np.maximum(light, 0) ** (1 / 2.4) - 0.055)
    Image.fromarray((shown * 255).clip(0, 255).astype("uint8")).save(asked.ut)
    print(asked.ut)


if __name__ == "__main__":
    main()
