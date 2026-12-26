"""Where the bowls, the mugs and the jugs stand on the tables of the Hungry Ox, for the hands of the guests.

    uv run --no-project --with numpy python scripts/figures/ox_ware.py

writes src/smart_actors/body/seated/ware.rs. Run it again when scripts/hungry_ox/room.py lays the tables
differently.
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(HERE / "hungry_ox"))
sys.dont_write_bytecode = True

import form  # noqa: E402
import tools  # noqa: E402

OUT = HERE.parent / "src/smart_actors/body/seated/ware.rs"
TOP = 0.76
stands = []


class Watched(tools.Inn):
    """The kit of the room, which writes down what it puts on a table."""

    def note(self, f, r):
        x, y, z = f.at(0, 0, 0)
        if abs(y - TOP) < 0.03:
            stands.append((x + tools.CORNER[0], z + tools.CORNER[1], r))

    def jug(self, f, r=0.09, *rest, **more):
        self.note(f, r)
        return super().jug(f, r, *rest, **more)

    def mug(self, f, r=0.042, *rest, **more):
        self.note(f, r)
        return super().mug(f, r, *rest, **more)

    def bowl(self, f, r=0.11, *rest, **more):
        self.note(f, r)
        return super().bowl(f, r, *rest, **more)


form.Inn = Watched
form.build("level")
rows = "".join(f"    [{x:.3f}, {z:.3f}, {r:.3f}],\n" for x, z, r in stands)
OUT.write_text(f"""//! What stands on the tables of the Hungry Ox: where in the city, and how wide. Written by
//! `scripts/figures/ox_ware.py` from the room as `scripts/hungry_ox` lays it.
pub(super) const WARE: [[f32; 3]; {len(stands)}] = [
{rows}];
""")
print(len(stands), "things on the tables")
