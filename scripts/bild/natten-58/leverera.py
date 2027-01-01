#!/usr/bin/env python3
"""Tar nattens resultat till `ut/` bredvid det här skriptet, så att de kan checkas in och dömas i molnet. Går att köra hur ofta som helst:
bara det som är nytt tas med. Rör inte originalen, som ligger kvar på datorn.

    uv run --no-project --with pillow python leverera.py       eller bara python3, om ffmpeg finns

Bilderna blir JPEG, 1280 breda. Mätningens loggar packas ett varv i taget, så att `las.py` går att köra om i molnet, och
bildkörningarnas i en fil var, för spakarnas rader och tiden på dagen läses också där.
"""
import os
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
FROM = Path(os.environ.get("NATT_YTA", "/home/ran/tmp/cathedralbevy")) / "natt58"
TO = HERE / "ut"
try:
    from PIL import Image
except ImportError:
    Image = None


def shrink(png, jpg):
    part = jpg.with_suffix(".del.jpg")
    if Image:
        with Image.open(png) as picture:
            picture.convert("RGB").resize((1280, round(1280 * picture.height / picture.width)), Image.LANCZOS).save(part, quality=80, optimize=True)
    else:
        subprocess.run(["ffmpeg", "-nostdin", "-loglevel", "error", "-y", "-i", str(png), "-vf", "scale=1280:-2:flags=lanczos", "-q:v", "4", str(part)], check=True)
    part.rename(jpg)


def main():
    if not Image and not shutil.which("ffmpeg"):
        sys.exit("varken pillow eller ffmpeg finns: kör med uv run --no-project --with pillow python")
    new = 0
    for run in sorted((FROM / "ut/bilder").glob("*/KLAR")):
        for png in sorted(run.parent.glob("logs/session_*/screenshots/*.png")):
            jpg = TO / "bilder" / run.parent.name / f"{png.stem}.jpg"
            if not jpg.exists():
                jpg.parent.mkdir(parents=True, exist_ok=True)
                shrink(png, jpg)
                new += 1
        packed = TO / "bilder" / run.parent.name / "loggar.tar.gz"
        if not packed.exists():
            packed.parent.mkdir(parents=True, exist_ok=True)
            with tarfile.open(packed.with_suffix(".del"), "w:gz") as tar:
                for path in [*run.parent.glob("logs/session_*/logs.jsonl"), *run.parent.glob("logs/session_*/perf_stages.jsonl")]:
                    tar.add(path, str(path.relative_to(run.parent)))
            packed.with_suffix(".del").rename(packed)
            new += 1
    TO.mkdir(exist_ok=True)
    for path in [*(FROM / "ut").glob("siffror-*.md"), FROM / "ut/prova.log", FROM / "ut/andra.tsv", FROM / "ut/dom-fart.json", FROM / "ut/mer.tsv", FROM / "ut/vem.tsv", *FROM.glob("program-*.json")]:
        if path.exists():
            shutil.copyfile(path, TO / path.name)
    for mark in sorted((FROM / "ut").glob("*/varv-*")):
        where, lap = mark.parent, mark.name.rpartition("-")[2]
        packed = TO / f"matt-{where.name}-{lap}.tar.gz"
        if packed.exists():
            continue
        with tarfile.open(packed.with_suffix(".del"), "w:gz") as tar:
            for run in sorted(where.glob(f"spel-*-{lap}")):
                for path in [*run.glob("logs/session_*/perf_stages.jsonl"), *run.glob("logs/session_*/logs.jsonl")]:
                    tar.add(path, f"{where.name}/{path.relative_to(where)}")
        packed.with_suffix(".del").rename(packed)
        new += 1
    pictures = list((TO / "bilder").glob("*/*.jpg"))
    print(f"{new} nya. {len(pictures)} bilder i {TO}, {sum(p.stat().st_size for p in pictures) / 1e6:.0f} MB. "
          f"Mätta varv: {', '.join(sorted(p.name[5:-7] for p in TO.glob('matt-*.tar.gz'))) or 'inga'}.")


if __name__ == "__main__":
    main()
