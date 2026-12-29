"""The streets as the game lays them (`src/city/paving.rs`): some go along another line than in the plan."""
from pathlib import Path

ROWS = [row.split("\t") for row in (Path(__file__).resolve().parents[2] / "src/city/paving/laid.tsv").read_text().splitlines()[1:]]


def laid(road):
    """How broad a street is and where it goes, stretch by stretch."""
    own = [(float(breadth), [tuple(map(float, point.split(","))) for point in points]) for name, breadth, *points in ROWS if name == road["id"]]
    return own or [(road["width_m"], road["points"])]
