#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["pillow", "numpy"]
# ///
"""Ett ark med många bilder och en etikett över varje, för att se en hel omgång på en gång.

    uv run scripts/bild/ark.py UT.jpg [--bredd 640] [--kolumner 3] [--ruta x0,y0,x1,y1] "etikett@fil.png" ...

`--ruta` klipper samma del ur alla, i andelar av bilden från 0 till 1. Högst omkring 24 bilder på ett ark:
är de fler blir de för små för att man ska se något.
"""
import argparse
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROW = 26


def main():
    asked = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    asked.add_argument("ut", type=Path)
    asked.add_argument("bilder", nargs="+", help="etikett@fil")
    asked.add_argument("--bredd", type=int, default=640)
    asked.add_argument("--kolumner", type=int, default=3)
    asked.add_argument("--ruta", type=lambda text: [float(n) for n in text.split(",")], default=[0, 0, 1, 1])
    asked = asked.parse_args()
    font, cells = ImageFont.load_default(18), []
    for word in asked.bilder:
        label, name = word.rsplit("@", 1)
        image = Image.open(name).convert("RGB")
        x0, y0, x1, y1 = (round(n * size) for n, size in zip(asked.ruta, image.size * 2))
        image = image.crop((x0, y0, x1, y1))
        cells.append((label, image.resize((asked.bredd, round(asked.bredd * image.height / image.width)), Image.LANCZOS)))
    rows = [cells[i:i + asked.kolumner] for i in range(0, len(cells), asked.kolumner)]
    high = [max(image.height for _, image in row) + ROW for row in rows]
    sheet = Image.new("RGB", (asked.kolumner * (asked.bredd + 4), sum(high)), (20, 20, 22))
    pen, y = ImageDraw.Draw(sheet), 0
    for row, tall in zip(rows, high):
        for i, (label, image) in enumerate(row):
            pen.text((i * (asked.bredd + 4) + 4, y + 3), label, font=font, fill=(240, 225, 190))
            sheet.paste(image, (i * (asked.bredd + 4), y + ROW))
        y += tall
    sheet.save(asked.ut, quality=90)
    print(asked.ut, sheet.size, len(cells), "bilder")


if __name__ == "__main__":
    main()
