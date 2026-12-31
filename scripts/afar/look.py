#!/usr/bin/env python3
"""Draws what the game would: python look.py OUT.png FOLDER VIEW [--fine] [--zoom X0,Y0,X1,Y1] [--hour 12.6] [--size 1920]
               [--only WORD]

Every material has the colour that its picture has on average, and there is no haze: what is wrong far away is seen
better here than in the game. --fine draws the form of close by everywhere. Four samples in each point."""
import argparse
import ctypes
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image

from city import VIEWS, City, sun
from cost import view

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def library():
    out = Path("/tmp/afar/raster.so")
    source = HERE / "raster.c"
    if not out.exists() or out.stat().st_mtime < source.stat().st_mtime:
        out.parent.mkdir(exist_ok=True)
        subprocess.run(["gcc", "-O3", "-march=native", "-fopenmp", "-shared", "-fPIC", "-o", out, source, "-lm"], check=True)
    return ctypes.CDLL(str(out))


def pointer(array, kind=ctypes.c_float):
    return array.ctypes.data_as(ctypes.POINTER(kind))


PICTURES = {}


def picture(name):
    """The light of a picture on average, as scripts/tally/tints.py reckons it."""
    if name not in PICTURES:
        sys.path.insert(0, str(ROOT / "scripts/tally"))
        import tints
        try:
            PICTURES[name] = tints.picture(name.removeprefix("textures/"))
        except (SystemExit, OSError, ValueError) as error:
            print("no colour for", name, error)
            PICTURES[name] = np.full(3, 0.3)
    return PICTURES[name]


def colour(thing):
    look = thing["look"]
    if thing["kind"] == "glass" or not look:
        return np.array([0.05, 0.06, 0.08])
    if thing["kind"] == "ground":
        return np.array([0.25, 0.23, 0.20])
    base = np.array(look["colour"][:3])
    return base * picture(look["picture"]) if look["picture"] else base


def gathered(city, chosen):
    """All the triangles of these things, in one mesh of the world."""
    points, normals, colours, faces, both, first = [], [], [], [], [], 0
    for k in chosen:
        told, own = city.mesh(k)
        turn = city.place[k, :3, :3]
        points.append(told[:, :3] @ turn.T + city.place[k, :3, 3])
        normals.append(told[:, 3:6] @ np.linalg.inv(turn))
        colours.append(told[:, 6:] * colour(city.things[k]))
        faces.append(own.astype(np.int32) + first)
        look = city.things[k]["look"]
        both.append(np.full(len(own), bool(look and look["both_sides"]), np.uint8))
        first += len(told)
    return np.concatenate(points), np.concatenate(normals), np.concatenate(colours), np.concatenate(faces), np.concatenate(both)


def chosen(city, eye, fine):
    if fine:
        # The nearest form of everything, as far as one sees any form of it.
        near = (city.margins[:, 0] <= 0) & ~city.hidden
        return near & (city.away(eye.at) < np.where(city.margins[:, 3] < 200, 1e9, city.margins[:, 3]))
    return city.shown(eye.at)


def draw(city, eye, size, hour=12.6, fine=False, zoom=(0, 0, 1, 1), samples=2):
    lib, light = library(), sun(hour)
    x0, y0, x1, y1 = zoom
    wide = size * samples
    high = int(round(wide * (y1 - y0) / (x1 - x0) * 9 / 16))
    shown = chosen(city, eye, fine)
    clip = eye.clip.copy()
    # The piece of the picture that is asked for fills it.
    sx, sy = 1 / (x1 - x0), 1 / (y1 - y0)
    clip[0] = sx * eye.clip[0] + (1 - 2 * x0 - (x1 - x0)) * sx * eye.clip[3]
    clip[1] = sy * eye.clip[1] - (1 - 2 * y0 - (y1 - y0)) * sy * eye.clip[3]
    points, normals, colours, faces, both = gathered(city, np.flatnonzero(shown & city.within(eye.planes())))
    corners = (np.c_[points, np.ones(len(points))] @ clip.T).astype(np.float32)
    near, seen, where = np.empty((high, wide), np.float32), np.empty((high, wide), np.int32), np.empty((high, wide, 2), np.float32)
    faces = np.ascontiguousarray(faces)
    lib.draw(pointer(corners), pointer(faces, ctypes.c_int), ctypes.c_long(len(faces)), pointer(both, ctypes.c_ubyte), wide, high,
             pointer(near), pointer(seen, ctypes.c_int), pointer(where))
    picture = np.empty((high, wide, 3), np.float32)
    v = np.linspace(1, 0, high)[:, None, None]
    picture[:] = np.array([0.45, 0.6, 0.85]) * v + np.array([0.75, 0.82, 0.9]) * (1 - v)
    hit = seen >= 0
    face = faces[seen[hit]]
    # The weights are those of the picture, and nearer corners count for more.
    ys, xs = np.nonzero(hit)
    ray = np.stack([(x0 + (xs + 0.5) / wide * (x1 - x0)) * 2 - 1, 1 - 2 * (y0 + (ys + 0.5) / high * (y1 - y0))], 1)
    away = 1 / near[hit].astype(np.float64)
    spot = eye.at + (np.c_[ray[:, 0] * eye.across, ray[:, 1] * eye.up, -np.ones(len(ray))] * away[:, None]) @ eye.turn.T
    a, b, c = (points[face[:, k]] for k in range(3))
    across = np.cross(b - a, c - a)
    whole = np.maximum((across**2).sum(1), 1e-18)
    u = (np.cross(c - b, spot - b) * across).sum(1) / whole
    w = (np.cross(a - c, spot - c) * across).sum(1) / whole
    part = np.clip(np.stack([u, w, 1 - u - w], 1), 0, 1)
    normal = sum(normals[face[:, k]] * part[:, k:k + 1] for k in range(3))
    normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-9)
    tint = sum(colours[face[:, k]] * part[:, k:k + 1] for k in range(3))
    lit = np.clip(normal @ light, 0, 1) * shadow(lib, city, eye, light, shown, spot, normal)
    sky = 0.22 + 0.16 * normal[:, 1]
    picture[hit] = tint * (lit[:, None] * 2.6 * np.array([1.0, 0.95, 0.86]) + sky[:, None] * 2.0 * np.array([0.85, 0.95, 1.1]))
    picture = picture.reshape(high // samples, samples, wide // samples, samples, 3).mean((1, 3))
    return picture, near


def shadow(lib, city, eye, light, shown, spot, normal, last=320.0, side=4096):
    """How much of the sun comes to each spot, from one map for all of them."""
    x = np.cross((0, 1, 0), light)
    x /= np.linalg.norm(x)
    axes = np.stack([x, np.cross(light, x), light])
    out = np.ones(len(spot), np.float32)
    away = np.linalg.norm(spot - eye.at, axis=1)
    casts = shown & city.shadow
    for n, f in ((0, 40), (40, 130), (130, last)):
        mine = np.flatnonzero((away >= n) & (away < f))
        if not len(mine):
            continue
        flat = (spot[mine] + normal[mine] * 0.05 * max(1, f / 80)) @ axes.T
        low, high = flat[:, :2].min(0) - 0.5, flat[:, :2].max(0) + 0.5
        planes = [np.r_[axes[k], -low[k]] for k in (0, 1)] + [np.r_[-axes[k], high[k]] for k in (0, 1)]
        planes.append(np.r_[axes[2], -flat[:, 2].min()])
        points, _, _, faces, _ = gathered(city, np.flatnonzero(casts & city.within(planes)))
        scale = side / (high - low).max()
        corners = points @ axes.T
        corners[:, :2] = (corners[:, :2] - low) * scale
        zero = flat[:, 2].min()
        corners[:, 2] -= zero
        corners, faces = corners.astype(np.float32), np.ascontiguousarray(faces)
        map_ = np.empty((side, side), np.float32)
        lib.depth(pointer(corners), pointer(faces, ctypes.c_int), ctypes.c_long(len(faces)), side, side, pointer(map_))
        at = np.clip(((flat[:, :2] - low) * scale).astype(int), 0, side - 1)
        out[mine] = map_[at[:, 1], at[:, 0]] < flat[:, 2] - zero + 0.05
    return out


def shown_as(picture):
    """For the eye: a soft shoulder, and the curve of a screen."""
    picture = 1 - np.exp(-1.6 * np.maximum(picture, 0))
    return (np.clip(picture, 0, 1) ** (1 / 2.2) * 255 + 0.5).astype(np.uint8)


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("out")
    ask.add_argument("folder")
    ask.add_argument("view", help=f"{', '.join(VIEWS)}, or X,Z,OVER_GROUND,YAW,PITCH")
    ask.add_argument("--fine", action="store_true")
    ask.add_argument("--zoom", default="0,0,1,1")
    ask.add_argument("--hour", type=float, default=12.6)
    ask.add_argument("--size", type=int, default=1920)
    ask.add_argument("--only", default="", help="nothing but the things with this in their names")
    ask = ask.parse_args()
    city = City(ask.folder)
    eye = view(city, ask.view)
    city.hidden |= [ask.only not in name for name in city.names]
    picture, _ = draw(city, eye, ask.size, ask.hour, ask.fine, tuple(map(float, ask.zoom.split(","))))
    Image.fromarray(shown_as(picture)).save(ask.out)


if __name__ == "__main__":
    main()
