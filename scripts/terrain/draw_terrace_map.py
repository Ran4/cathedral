# /// script
# requires-python = ">=3.11"
# dependencies = ["pillow"]
# ///
"""Draw the walls and the stairs of the terraced city on the map of the game.

Takes `assets/textures/city_map.png`, the houses alone as `scripts/render_map_texture.py`
bakes them for both cities, and writes `assets/textures/city_map_terraces.png` with the
lines of `walls.tsv` in grey and the stairs of `stairs.tsv` in gold. A stair is dark at
its foot and bright at its head, so one sees which way is up. Run it after a change to
either table or to the houses:

    uv run --script scripts/terrain/draw_terrace_map.py
"""
from math import hypot
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
TABLES = ROOT / "crates/cathedral-sim/src/terrain"
TEXTURES = ROOT / "assets/textures"
# The corner of the picture in metres to the right and down, and its size. The same
# four numbers are in `src/map.rs` and come from `scripts/render_map_texture.py`.
LEFT, RIGHT, TOP, BOTTOM = -375.5, 484.0, -371.5, 364.5
# Drawn so many times larger and then made smaller, which makes the edges smooth.
FINER = 4
WALL, WALL_M = (206, 206, 204, 255), 1.6
RIM, RIM_M = (22, 18, 12, 255), 0.9
FOOT, HEAD = (150, 84, 18), (255, 226, 96)
# A flight of a few steps is hard to see. None is drawn shorter than this.
LEAST_M = 6.0


def main() -> None:
    houses = Image.open(TEXTURES / "city_map.png").convert("RGBA")
    size = [side * FINER for side in houses.size]
    scale = size[0] / (RIGHT - LEFT)
    over = Image.new("RGBA", size)
    draw = ImageDraw.Draw(over)

    def at(x: float, z: float) -> tuple[float, float]:
        """The map has east (-z) to the right and north (+x) down."""
        return (-z - LEFT) * scale, (x - TOP) * scale

    for row in (TABLES / "walls.tsv").read_text().splitlines()[1:]:
        line = [at(*map(float, corner.split(","))) for corner in row.split("\t")]
        draw.line(line, WALL, round(WALL_M * scale), "curve")

    flights = [list(map(float, row.split("\t"))) for row in (TABLES / "stairs.tsv").read_text().splitlines()[1:]]
    for rim in (RIM_M, 0.0):
        for x0, z0, x1, z1, steps, *sides in flights:
            long = hypot(x1 - x0, z1 - z0)
            ux, uz = (x1 - x0) / long, (z1 - z0) / long
            more = max(LEAST_M - long, 0.0) / 2 if steps else 0.0

            def corner(way: float, right: bool) -> tuple[float, float]:
                """A corner of the stair, so far from its foot (0) to its head (1)."""
                side = sides[right] + (sides[2 + right] - sides[right]) * way
                side += rim if right else -rim
                along = way * long + (2 * way - 1) * (more + rim)
                return at(x0 + ux * along - uz * side, z0 + uz * along + ux * side)

            parts = 1 if rim else 24
            for part in range(parts):
                a, b = part / parts, (part + 1) / parts
                bright = (part + 0.5) / parts if steps else 1.0
                gold = tuple(round(f + (h - f) * bright) for f, h in zip(FOOT, HEAD))
                shape = [corner(a, False), corner(b, False), corner(b, True), corner(a, True)]
                draw.polygon(shape, RIM if rim else (*gold, 255))

    houses.alpha_composite(over.resize(houses.size, Image.Resampling.LANCZOS))
    houses.save(TEXTURES / "city_map_terraces.png", optimize=True)
    print(f"{len(flights)} stairs and landings, {houses.size[0]}x{houses.size[1]}")


if __name__ == "__main__":
    main()
