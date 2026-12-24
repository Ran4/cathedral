"""Draw Skinners' Court and the way in under the malt-house, in either city.

    blender --background --threads 2 --python scripts/skinners/view.py -- OUT lore court [options of scripts/bellstand/stage.py]

Without `--pack` it draws the court as it was.
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "bellstand")]
from build import PLACE  # noqa: E402
from stage import *  # noqa: E402,F403

VIEWS = {
    # Under the malt-house, at the mouth to the court: as the picture has it, only the other way round.
    "lore": towards((143.6, 121.4), (116.0, 113.6), 9, 52),
    "mouth": towards((137.6, 121.4), (112.0, 114.0), 11, 62),
    "in": towards((165.0, 120.6), (134.0, 121.4), 2, 58),
    # From the lodge, from the fields of the wagon, and from the way in off the Gradine.
    "lodge": towards((134.0, 134.4), (112.0, 112.0), 10, 62),
    "wagon": towards((133.2, 111.6), (108.0, 116.0), 9, 62),
    "gradine": towards((86.5, 106.6), (120.0, 122.0), 8, 58),
    "heart": towards((108.1, 122.1), (134.0, 121.0), 8, 66),
    "back": towards((117.0, 146.0), (122.0, 118.0), 8, 62),
    "south": towards((112.6, 93.6), (121.0, 124.0), 8, 62),
    "over": towards((92.0, 146.0), (120.0, 118.0), -22, 58, 24.0),
}

if OPT["pack"]:
    rows = [row.split("\t") for row in Path(OPT["pack"]).with_suffix(".tsv").read_text().splitlines()]

    def height(name, p):
        """Every part goes up with its own place."""
        up, column = np.zeros(len(p)), rows[0].index(name)
        for row in rows[1:]:
            if row[column]:
                first_, last = map(int, row[column].split(","))
                up[first_:last] = float(ground(*map(float, row[0].split(",")))) if "," in row[0] else lifted(row[0])
        return up

    read_pack(PLACE, height, own)
soil((-60, 240), (-90, 230), 1.0, ((66, 186), (66, 176)))
soil((66, 186), (66, 176), 0.5)
terraces((40, 200), (40, 200))
houses((112.0, 112.0), 150.0)
church()
people([(108.4, 121.6), (110.2, 123.4), (104.0, 118.2), (119.0, 135.4), (98.0, 112.6), (126.4, 122.0), (150.0, 117.6)])
shoot(VIEWS)
