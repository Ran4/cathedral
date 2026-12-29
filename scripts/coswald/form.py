"""The form of Coswald's Yard, put together from the workshop and what stands before it.

    uv run --no-project --with numpy python scripts/coswald/form.py

prints how much there is of each material. pack.py shades it and writes it for the game.
"""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True

import workshop  # noqa: E402
import yard  # noqa: E402
from kit import UP, Frame, Kit, unit  # noqa: E402


class Masons(Kit):
    """The kit, with the hemp of this yard."""

    def rope(self, points, r=0.018, base=workshop.HEMP, n=5, slack=0.0, parts=8):
        super().rope(points, r, base, n, slack, parts)

    def lashing(self, at, axis, r, wide=0.1, base=workshop.HEMP):
        """Three turns of rope about a pole, each a little askew."""
        axis = unit(np.asarray(axis, float))
        self.tint(self.rope_batch, base, 0.1)
        side = unit(np.cross(axis, (0.3, 0.2, 1.0)))
        brush = self.rope_batch.brush
        for k, (lean, tone) in enumerate(((0.10, 0.85), (-0.05, 1.12), (0.14, 0.95))):
            way = unit(axis + side * lean)
            self.turn(at + axis * wide * (k - 1) * 0.36, way, r + 0.004 * (k % 2), wide * 0.27, brush * tone)
        self.rope_batch.brush = brush

    def turn(self, at, axis, r, wide, brush, n=5):
        """One turn, as a narrow band. There are some 270 lashings, so it has no more corners than it needs."""
        m = self.rope_batch
        m.brush = brush
        x = unit(np.cross(axis, UP if abs(axis[1]) < 0.9 else (1.0, 0.0, 0.0)))
        z = np.cross(axis, x)
        out = [x * np.cos(2 * np.pi * k / n) + z * np.sin(2 * np.pi * k / n) for k in range(n)]
        for k in range(n):
            o, p = out[k], out[(k + 1) % n]
            c = [at + axis * wide * s + q * r for q, s in ((o, -0.5), (p, -0.5), (p, 0.5), (o, 0.5))]
            m.face(c, o + p, [(k * 0.1, 0), (k * 0.1 + 0.1, 0), (k * 0.1 + 0.1, -wide), (k * 0.1, -wide)], [o, p, p, o])


def build():
    """The meshes by material, and the solids as (corners in the plan, foot, top)."""
    k = Masons(1207)
    workshop.build(k, Frame(0, 0, yard.TURN, 0.012))
    yard.build(k)
    meshes = {name: b.arrays() for name, b in k.batches.items() if b.i}
    meshes["mud"] = yard.mud()
    meshes["earth"] = yard.earth()
    return meshes, k.solids


if __name__ == "__main__":
    meshes, solids = build()
    for name, a in meshes.items():
        print(f"{name:6} {len(a['i']):7} triangles {len(a['p']):7} corners  up to {a['p'][:, 1].max():.1f} m")
    print("all", sum(len(a["i"]) for a in meshes.values()), "and", len(solids), "solids")
