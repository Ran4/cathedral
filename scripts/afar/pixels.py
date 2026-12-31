#!/usr/bin/env python3
"""What each thing gives for its triangles: python pixels.py FOLDER VIEW [ROWS]

For each mesh in sight: triangles, how many of them one sees anything of in a picture of 1920 x 1080 and in how many points,
how far away it is, and from where to where it is drawn."""
import ctypes
import sys

import numpy as np

from city import City
from cost import view
from look import gathered, library, pointer


def main():
    city = City(sys.argv[1])
    eye = view(city, sys.argv[2])
    rows = int(sys.argv[3]) if len(sys.argv) > 3 else 60
    wide, high = 1920, 1080
    chosen = np.flatnonzero(city.shown(eye.at) & city.within(eye.planes()))
    points, _, _, faces, both = gathered(city, chosen)
    owner = np.repeat(np.arange(len(chosen)), city.faces[chosen])
    corners = (np.c_[points, np.ones(len(points))] @ eye.clip.T).astype(np.float32)
    near, seen, where = np.empty((high, wide), np.float32), np.empty((high, wide), np.int32), np.empty((high, wide, 2), np.float32)
    faces = np.ascontiguousarray(faces)
    library().draw(pointer(corners), pointer(faces, ctypes.c_int), ctypes.c_long(len(faces)), pointer(both, ctypes.c_ubyte), wide, high,
                   pointer(near), pointer(seen, ctypes.c_int), pointer(where))
    hit = seen[seen >= 0]
    points_of = np.bincount(owner[hit], minlength=len(chosen))
    seen_of = np.bincount(owner[np.unique(hit)], minlength=len(chosen))
    away = np.linalg.norm(city.middle[chosen] - eye.at, axis=1)
    order = np.argsort(-city.faces[chosen])
    print("triangles     seen   points  away  from..to   thing")
    for k in order[:rows]:
        t = chosen[k]
        a, b = city.margins[t, 0], min(city.margins[t, 3], 9999)
        print(f"{city.faces[t]:9}{seen_of[k]:9}{points_of[k]:9}{away[k]:6.0f}  {a:.0f}..{b:.0f}   {city.names[t]}  ({city.things[t]['kind']}{'' if city.shadow[t] else ', no shadow'})")
    print(len(faces), "triangles,", len(np.unique(hit)), "seen")


if __name__ == "__main__":
    main()
