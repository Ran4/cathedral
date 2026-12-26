"""Draw Skinners' Court and the way in under the malt-house, in either city.

    blender --background --threads 2 --python scripts/skinners/view.py -- OUT lore court [options of scripts/bellstand/stage.py]

Without `--pack` it draws the court as it was.
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "bellstand")]
from build import PLACE  # noqa: E402
from court import COURT, DECK  # noqa: E402
from stage import *  # noqa: E402,F403

VIEWS = {
    # Under the malt-house, at the mouth to the court: as the picture has it, only the other way round.
    "lore": towards((138.1, 121.5), (112.0, 119.6), 10, 62),
    "mouth": towards((136.3, 121.3), (112.0, 117.4), 12, 62),
    "in": towards((143.6, 121.4), (116.0, 118.6), 3, 58),
    "malt": towards((144.6, 95.6), (152.6, 90.4), 0, 58),
    "sacks": towards((160.4, 112.4), (146.0, 101.0), 0, 62),
    "maltway": towards((167.2, 116.9), (147.0, 117.2), 1, 58),
    # The fire of the kiln from the passage, and the hides from the way in and from the gallery of the loft.
    "kiln": towards((156.2, 118.2), (153.6, 92.0), -2, 58),
    "hides": towards((131.2, 120.6), (118.0, 119.0), 4, 58),
    # From the lodge, from the fields of the wagon, and from the way in off the Gradine.
    "lodge": towards((134.0, 134.4), (112.0, 112.0), 10, 62),
    "wagon": towards((133.2, 111.6), (108.0, 117.0), 9, 62),
    "gradine": towards((86.5, 106.6), (120.0, 122.0), 8, 58),
    "heart": towards((109.4, 120.4), (134.0, 121.0), 8, 66),
    "back": towards((117.0, 146.0), (122.0, 118.0), 8, 62),
    "south": towards((112.6, 93.6), (121.0, 124.0), 8, 62),
    "gallery": towards((129.6, 120.2), (124.0, 127.6), 18, 66),
    "over": towards((99.0, 146.0), (121.0, 118.0), -24, 58, 24.0),
}

# In the game they are 1.3 times as light as their picture, and in the shade 1.8 times more.
own["flags"] = material("flags", (1.95, 1.95, 1.95), raw("ilvane_flags"), raw("ilvane_flags_relief"), raw("ilvane_flags_wet"), mirror=0.15)
own["core"] = own["oak"]
# The candles behind the windows are lit in the evening only.
own["lit"] = material("lit", (0.030, 0.028, 0.026)) if OPT["sun"] != "evening" else material("lit", (1.0, 0.47, 0.135), glow=3.4)
own["ember"] = material("ember", (1.0, 0.34, 0.064), glow=5.0)
own["lime"] = own["flake"] = material("plaster", (0.95, 0.94, 0.95), raw("wickmarket_plaster"), raw("wickmarket_plaster_relief"))
own["cloth"] = material("sacking", (0.95, 0.95, 0.95), raw("tally_sacking"), raw("tally_sacking_relief"), both=True)
own["wicker"] = material("wicker", (0.8, 0.8, 0.8), raw("wickmarket_wicker"))
own["dry"] = material("dry", (1.6, 1.6, 1.6), raw("ilvane_flags"), raw("ilvane_flags_relief"), mirror=0.1)

if OPT["pack"]:
    rows = [row.split("\t") for row in Path(OPT["pack"]).with_suffix(".tsv").read_text().splitlines()]

    def height(name, p):
        """Every part goes up with its own place."""
        up, column = np.zeros(len(p)), rows[0].index(name)
        for row in (row for row in rows[1:] if row[0] != "lamp"):
            if row[column]:
                a, b = map(int, row[column].split(","))
                if row[0] == "ground":
                    up[a:b] = ground(p[a:b, 0], p[a:b, 2])
                else:
                    up[a:b] = float(ground(*map(float, row[0].split(",")))) if "," in row[0] else lifted(row[0])
        return up

    read_pack(PLACE, height, own)
soil((-60, 240), (-90, 230), 1.0, ((66, 186), (66, 176)))
soil((66, 186), (66, 176), 0.5)
terraces((40, 200), (40, 200))
houses((112.0, 112.0), 150.0)
# The boards over the open ground floor of the malt-house, which the game has.
ring = next(b["polygon"] for b in gators.PLAN["buildings"] if b["id"] == "named_malt_house")
boards = np.array([(x, 3.77 + lifted("named_malt_house"), z) for x, z in ring])
mesh("boards", boards, None, boards[:, [0, 2]] / 2, np.full_like(boards, 0.20), np.array([(0, 1, 2), (0, 2, 3)]), own["oak"])
church()
# And its joists.
for i in range(20):
    t = (i + 0.5) / 20
    (ax, az), (bx, bz), (cx, cz), (dx, dz) = ring
    p, q = np.array((ax + (dx - ax) * t, az + (dz - az) * t)), np.array((bx + (cx - bx) * t, bz + (cz - bz) * t))
    side = np.array((q - p)[::-1]) * (-1, 1) / np.linalg.norm(q - p) * 0.07
    low, high = 3.625 + lifted("named_malt_house"), 3.77 + lifted("named_malt_house")
    c = np.array([(v[0] + s * side[0], y, v[1] + s * side[1]) for v in (p, q) for s in (-1, 1) for y in (low, high)])
    mesh("joist", c, None, np.array([(0.1 * (k % 4), 12.0 * (k // 4)) for k in range(8)]), np.full_like(c, 0.26), np.array([(0, 2, 6), (0, 6, 4), (0, 4, 5), (0, 5, 1), (2, 3, 7), (2, 7, 6)]), own["oak"])
lamps([((float(x), float(y) + lifted("named_malt_house"), float(z)), float(lumens), float(reach)) for word, x, y, z, lumens, reach in (row[:6] for row in rows if row[0] == "lamp")])
people([(105.4, 121.0), (110.2, 124.6), (104.0, 118.2), (119.0, 135.4), (98.0, 112.6), (121.0, 116.2), (125.3, 121.0), (131.6, 122.9), (125.6, 118.0), (152.0, 112.6), *((x, z, DECK + float(ground(*COURT) - ground(x, z))) for x, z in ((123.0, 116.2), (127.0, 126.2)))])
shoot(VIEWS)
