#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["pillow", "numpy"]
# ///
"""Hur ljus en yta är och vilken färg den har, i en eller flera bilder från samma kamera.

    uv run scripts/bild/mat.py --yta mur=0.76,0.57,0.81,0.64 --yta hus=0.34,0.53,0.38,0.57 FÖRE.png EFTER.png

En yta anges i andelar av bilden från 0 till 1: vänster, över, höger, under. För varje bild skrivs medelfärgen av 255,
medelvärdet i linjärt ljus, rött delat med blått, och hur ljus ytan är mot den första ytan (linjärt).
Jämför aldrig skärmvärden med en faktor i koden: faktorn gäller det linjära ljuset.
"""
import argparse

import numpy as np
from PIL import Image


def linear(shown):
    return np.where(shown <= 0.04045, shown / 12.92, ((shown + 0.055) / 1.055) ** 2.4)


def main():
    asked = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    asked.add_argument("bilder", nargs="+")
    asked.add_argument("--yta", action="append", required=True, help="namn=x0,y0,x1,y1")
    asked = asked.parse_args()
    for name in asked.bilder:
        shown = np.asarray(Image.open(name).convert("RGB")) / 255
        high, wide = shown.shape[:2]
        print(name)
        first = None
        for word in asked.yta:
            label, box = word.split("=")
            x0, y0, x1, y1 = (float(n) for n in box.split(","))
            part = shown[int(y0 * high):int(y1 * high), int(x0 * wide):int(x1 * wide)].reshape(-1, 3)
            light = linear(part).mean(0)
            bright = float(light @ (0.2126, 0.7152, 0.0722))
            first = first or bright
            print(f"  {label:16} {np.round(part.mean(0) * 255).astype(int)}  linjärt {np.round(light, 4)}  r/b {light[0] / max(light[2], 1e-5):.2f}  mot första {bright / max(first, 1e-6):.2f}")


if __name__ == "__main__":
    main()
