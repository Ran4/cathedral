#!/usr/bin/env python3
"""The same view of two cities side by side: python pair.py OUT_FOLDER BEFORE AFTER VIEW... [--half 0.22] [--size 960]

BEFORE and AFTER are folders that the dump has written. VIEW is NAME:X,Z,ABOVE,YAW,PITCH:HOUR, with `church` for YAW to look at the
Lanthorn. Of the picture the middle is drawn, half of it each way from there. Prints how much differs on average, of 255, and
how much of the picture by more than 30."""
import argparse
from pathlib import Path

import numpy as np
from PIL import Image

import look
from city import City
from cost import view


def main():
    asked = argparse.ArgumentParser()
    asked.add_argument("out", type=Path)
    asked.add_argument("before")
    asked.add_argument("after")
    asked.add_argument("views", nargs="+")
    asked.add_argument("--half", type=float, default=0.22)
    asked.add_argument("--size", type=int, default=960)
    asked = asked.parse_args()
    cities, half = [City(asked.before), City(asked.after)], asked.half
    zoom = (0.5 - half, 0.5 - half, 0.5 + half, 0.5 + half)
    for told in asked.views:
        name, place, hour = told.split(":")
        x, z, up, yaw, pitch = place.split(",")
        if yaw == "church":
            yaw = np.degrees(np.arctan2(float(x), float(z)))
        # Both from the same eye, wherever the ground of the second city is.
        eye = view(cities[0], f"{x},{z},{up},{yaw},{pitch}")
        two = [look.shown_as(look.draw(city, eye, asked.size, float(hour), zoom=zoom)[0]) for city in cities]
        differs = np.abs(two[0].astype(float) - two[1])
        print(f"{name} at {hour}: differs by {differs.mean():.3f}, by more than 30 in {(differs.max(2) > 30).mean():.3%}", flush=True)
        gap = np.full((two[0].shape[0], 8, 3), 255, np.uint8)
        Image.fromarray(np.concatenate([two[0], gap, two[1]], 1)).save(asked.out / f"{name}.png")


if __name__ == "__main__":
    main()
