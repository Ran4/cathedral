#!/usr/bin/env python3
"""What is drawn from a place, thing by thing: python cost.py FOLDER VIEW [ROWS]

FOLDER is what the dump has written. The ground under the eye is found in it. For each thing: triangles for the eye, of
which in the simple form, triangles for the four shadow maps together, and how many meshes."""
import sys
from collections import defaultdict

import numpy as np

from city import EYE_M, VIEWS, City, Eye, cascades, plain, sun


def ground(city, x, z):
    """How high the ground is here: the highest face of it over the place."""
    best = -1e9
    for k in np.flatnonzero([t["kind"] == "ground" for t in city.things]):
        low, high = city.middle[k] - city.reach[k], city.middle[k] + city.reach[k]
        if not (low[0] <= x <= high[0] and low[2] <= z <= high[2]):
            continue
        told, faces = city.mesh(k)
        p = told[:, :3] @ city.place[k, :3, :3].T + city.place[k, :3, 3]
        a, b, c = (p[faces[:, i]][:, [0, 2]] - (x, z) for i in range(3))
        cross = lambda p, q: p[:, 0] * q[:, 1] - p[:, 1] * q[:, 0]
        u, v, w = cross(b, c), cross(c, a), cross(a, b)
        inside = ((u >= 0) & (v >= 0) & (w >= 0) | (u <= 0) & (v <= 0) & (w <= 0)) & (abs(u + v + w) > 1e-9)
        for i in np.flatnonzero(inside):
            part = np.array([u[i], v[i], w[i]]) / (u[i] + v[i] + w[i])
            best = max(best, part @ p[faces[i], 1])
    return best


def view(city, name):
    if name in VIEWS:
        (x, z), (yaw, pitch) = VIEWS[name]
        up = EYE_M
    else:
        x, z, up, yaw, pitch = map(float, name.split(","))
    return Eye((x, ground(city, x, z) + up, z), yaw, pitch)


def main():
    folder, name = sys.argv[1:3]
    rows = int(sys.argv[3]) if len(sys.argv) > 3 else 45
    city = City(folder)
    eye = view(city, name)
    shown = city.shown(eye.at)
    seen = shown & city.within(eye.planes())
    shade = sum((shown & city.shadow & city.within(p)).astype(int) for p in cascades(eye, sun(12.6)))
    table = defaultdict(lambda: np.zeros(5, int))
    for k in np.flatnonzero(seen | (shade > 0)):
        simple = city.margins[k, 0] > 0
        table[plain(city.names[k])] += [
            seen[k] * city.faces[k], seen[k] * simple * city.faces[k], shade[k] * city.faces[k], seen[k], shade[k]]
    total = sum(table.values())
    print(f"{name}: eye {eye.at.round(2)}  seen {total[0]}, of which simple {total[1]}, shadows {total[2]}, meshes {total[3]} + {total[4]}")
    for thing, row in sorted(table.items(), key=lambda r: -r[1][0])[:rows]:
        print(f"{row[0]:9}{row[1]:9}{row[2]:9}{row[3]:5}{row[4]:5}  {thing}")


if __name__ == "__main__":
    main()
