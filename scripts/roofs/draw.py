# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow", "wgpu==0.33.0"]
# ///
"""Draw the roofs of the city before and after, with the shaders of the game (scripts/gator/look.py).

    LP_NUM_THREADS=2 uv run --script scripts/roofs/draw.py DIRECTORY --tex DIRECTORY [--only ID,ID] [--far-shape] VIEW ...
"""
import argparse
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "gator")]
sys.dont_write_bytecode = True
import city  # noqa: E402
import form  # noqa: E402
import look  # noqa: E402
from terraces import Terraces  # noqa: E402
from town import Town  # noqa: E402

# Eye in the plan, yaw and pitch, and how high over the street, or with a third number how high over the sea.
VIEWS = {
    # From the edges of the Gradine, and from the head of the great stair.
    "west": ((-12, 156), (75, 1)), "corner": ((-38, 108), (135, 0)), "north": ((-12, 156), (235, 1)), "stair": ((1, 166), (150, -4)),
    # From the Lanthorn, as in the walk through build 49.
    "lwest": ((-46, 72), (90, -24), 56.65), "lsouth": ((-34, 84), (180, -24), 56.65), "least": ((20, 100), (-120, -22), 62.0),
    "near": ((-46, 72), (96, -33), 56.65), "nearsouth": ((-34, 84), (196, -30), 56.65),
    "T04": ((-190, 150), (-51.71, -6), None, 52.0),
}


class Roofed(Town):
    """The town of scripts/gator with other roofs. Only `only` get them, if it says who. `shape` is that from far away."""

    def __init__(self, where, far, land, old, only=None, shape=False):
        self.old, self.only, self.shape, self.tally = old, only, shape, {}
        super().__init__(where, far, True, land)

    def house(self, house):
        self.now = house
        super().house(house)

    def roof(self, ring, eave, kind, wall, paint):
        if len(ring) != 4 and self.now["id"] != "named_gaunt_house":
            return super().roof(ring, eave, kind, wall, paint)
        old = self.old or (self.only is not None and self.now["id"] not in self.only)
        k = city.roof(self.now, ring, eave, old)
        self.tally[self.now["id"]] = city.count(k, self.shape)
        for p in k.pieces:
            if self.shape and p["small"]:
                continue
            mesh = self.mesh({"roof": kind, "wall": wall, "stone": "fieldstone", "oak": "sills", "dark": "sills", "pot": "sills"}[p["of"]])
            r, g, b, age = {"roof": paint["roof"], "wall": paint[wall], "stone": paint["fieldstone"], "oak": paint["timber"], "dark": (*form.DARK, 1), "pot": (*form.POT, 1)}[p["of"]]
            if p["of"] == "roof" and p["tile"]:
                r, g, b = p["tile"]
            mesh.colour = (r * p["shade"], g * p["shade"], b * p["shade"], 0.03 if p["clean"] else age)
            for i in range(2, len(p["points"])):
                pick = lambda row: [row[0], row[i - 1], row[i]]
                points, ways = pick(p["points"]), pick(p["normals"])
                mesh.rows += [(*q, *n, *uv, q[1], 0.0, *mesh.colour) for q, n, uv in zip(points, ways, pick(p["uv"]))]


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("out", type=Path)
    a.add_argument("views", nargs="+")
    a.add_argument("--tex", type=Path, required=True)
    a.add_argument("--only", type=lambda t: set(t.split(",")))
    a.add_argument("--old", action="store_true")
    a.add_argument("--far-shape", action="store_true")
    a.add_argument("--name", default="")
    a.add_argument("--hour", type=float, default=12.0)
    a.add_argument("--size", default="1280x720")
    a.add_argument("--fov", type=float, default=60)
    a.add_argument("--far", type=float, default=190)
    a.add_argument("--city", default="terraces", choices=("terraces", "level"))
    a = a.parse_args()
    a.out.mkdir(parents=True, exist_ok=True)
    land = Terraces(a.tex / "terraces.npz") if a.city == "terraces" else None
    artist = look.Artist(a.tex, True, 0.0, a.hour, 1.0, False, a.city)
    for name in a.views:
        # A view of its own is NAME=X,Z,YAW,PITCH,HEIGHT, with the height over the street.
        if "=" in name:
            name, view = name.split("=")
            x, z, yaw, pitch, up = map(float, view.split(","))
            VIEWS[name] = ((x, z), (yaw, pitch), up)
        (x, z), (yaw, pitch), *high = VIEWS[name]
        street = land.ground(complex(x, z)) if land else 0.0
        eye = (x, high[1] if len(high) > 1 else street + (high[0] if high else 1.65), z)
        town = Roofed((x, z), a.far, land, a.old, a.only, a.far_shape)
        path = a.out / f"{name}-{a.name or ('fore' if a.old else 'efter')}{'' if land else '-platt'}.png"
        artist.draw(town, eye, yaw, pitch, tuple(map(int, a.size.split("x"))), path, a.fov)
        print(path, "roofs", sum(town.tally.values()), "triangles on", len(town.tally), "houses", flush=True)


if __name__ == "__main__":
    main()
