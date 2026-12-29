"""The form of Maren's Green: what is built there and what has been put out.

    uv run --no-project --with numpy python scripts/green/form.py

prints how much there is of each material. pack.py shades it and writes it for the game.
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "tally")]
sys.dont_write_bytecode = True

import far  # noqa: E402
import houses  # noqa: E402
import wares  # noqa: E402
from form_ import arrays  # noqa: E402
from kit import Batch, Frame, Kit  # noqa: E402

# What has been put out: X and Z from the middle, which way it is turned, and what.
OUT = [
    # The boards before the hall, and along the lane to the bridge.
    (-20.9, 12.6, 3, "slab herring"), (-23.2, 12.0, -6, "slab split"),
    (-18.75, 12.9, 0, "basket"), (-18.2, 12.45, 0, "cask"), (-22.1, 13.35, 0, "crate"), (-24.9, 13.4, 20, "casks"),
    (-7.35, 13.3, 0, "basket"), (-6.7, 13.95, 0, "basket small"), (-7.45, 14.3, 0, "cask open"), (-8.6, 12.6, 0, "basket"), (-13.7, 12.2, -8, "crates"),
    (-16.0, 7.6, 12, "wagon"), (-12.9, 9.7, -28, "handcart"),
    # The bench by the steps of the fish hall, and the roof of boards where wares are sold. Whoever sells there
    # stands before them, on the side of the Cut.
    (-5.75, 9.6, 82, "herbs"), (-5.4, 11.2, 0, "basket small"), (-5.6, 8.1, 14, "crate"), (-5.2, 7.35, 0, "basket"), (-6.0, 7.0, 0, "basket small"), (-7.3, 6.7, -8, "crates"), (-6.4, 6.2, 0, "net"),
    # Close to whoever stands there: more boards, nets to mend, rope and what is not yet sold.
    (-7.35, 10.2, 80, "slab herring"), (-7.0, 8.7, 0, "basket"), (-7.75, 8.35, 0, "basket small"), (-5.9, 11.7, 0, "casks"), (-7.6, 12.0, 0, "basket"),
    (-5.75, 5.35, 25, "nets"), (-6.75, 5.2, 0, "coil"), (-8.3, 7.3, 0, "basket"), (-8.6, 8.3, 14, "crate"),
    (-8.42, 2.75, 90, "booth"), (-9.92, 3.25, 91, "slab herring"), (-9.92, 1.08, 89, "slab split"), (-9.6, 5.7, 0, "basket"), (-8.7, 5.6, 0, "basket"), (-11.3, 2.4, 90, "crates"), (-11.2, 1.1, 0, "cask open"), (-7.85, 5.8, 0, "basket small"), (-10.6, 5.2, 12, "crate"),
    # The ground between the stalls.
    (6.7, 7.4, 4, "crates"), (6.6, 5.9, -10, "basket"), (7.3, 6.4, 0, "basket small"), (6.9, 3.9, 0, "net"), (7.45, 1.2, 88, "slab herring"), (7.5, -0.8, 0, "basket"),
    (8.1, -5.2, -16, "crates"), (7.9, -6.4, 0, "basket"), (1.2, -7.4, 0, "cask open"), (-9.8, -8.4, 0, "cask open"),
    (-8.9, -5.6, 5, "crates"), (-9.5, -7.0, 0, "basket"), (-8.7, -8.1, 0, "basket small"),
    (-12.1, -12.0, 0, "crate"), (-12.0, -13.4, 0, "cask"), (-11.9, -14.2, 0, "basket"),
    # Freight that waits for a cart, east of the Cut.
    (9.4, 13.4, 78, "freight"), (12.6, 12.0, 20, "crates"), (11.6, 14.6, 0, "casks"), (8.0, 35.0, 8, "freight"), (10.5, 35.8, 0, "casks"), (11.2, 26.9, -12, "handcart"),
    # The gate, and the traps by the wall.
    (-22.6, -13.0, 88, "crates low"), (-22.6, -14.4, 90, "casks"), (-7.1, 34.9, 0, "traps"), (-9.4, 35.1, 4, "crates"), (-13.9, 35.0, 0, "casks"),
]
# The racks of the plan that stand free, in place of two posts and a beam.
RACKS = [(9.5, -3.4, -19.5), (26.8, -16.7, -8.9)]
# And more of them, where the smoke drifts over the Cut.
MORE = [(8.2, 29.6, 84), (11.6, 30.4, 88)]
# A short one before the counter of the hall, where the light falls on it.
SHORT = (-10.4, 10.35, 72)


def put(k, f, what, r):
    name, _, how = what.partition(" ")
    small = lambda x, z, wide, high: k.solid(f, (x - wide, x + wide), (z - wide, z + wide), (-0.3, high))
    if name == "slab":
        wares.slab(k, f, r, what=how)
    elif name == "basket":
        wide = 0.27 if how else 0.36
        wares.basket(k, f, r, wide, wide * 1.2, "fish")
        small(0, 0, wide * 0.9, wide * 1.3)
    elif name == "net":
        wares.basket(k, f, r, 0.38, 0.42, "net")
        small(0, 0, 0.35, 0.55)
    elif name in ("cask", "casks"):
        wares.cask(k, f, r, lid=how != "open")
        small(0, 0, 0.27, 0.8)
        if name == "casks":
            wares.cask(k, f.on(0.66, 0, 0.12), r)
            small(0.66, 0.12, 0.27, 0.8)
    elif name in ("crate", "crates"):
        # Nobody sees what is in the lower of two.
        wares.crate(k, f, (0.95, 0.34, 0.60), r, "fish" if name == "crate" else "")
        if name == "crates":
            wares.crate(k, f.on(0.06, 0.36, 0.02, turn=r.uniform(-9, 9)), (0.85, 0.34, 0.55), r, "fish" if how != "low" else "lid")
        k.solid(f, (-0.5, 0.5), (-0.32, 0.32), (-0.3, 0.75))
    elif name == "nets":
        wares.nets(k, f, r)
        k.solid(f, (-0.55, 0.55), (-0.4, 0.4), (-0.3, 0.4))
    elif name == "coil":
        wares.coil(k, f, r)
        small(0, 0, 0.3, 0.22)
    elif name == "wagon":
        wares.wagon(k, f, r)
    elif name == "handcart":
        wares.handcart(k, f, r)
    elif name == "herbs":
        wares.herbs(k, f, r)
    elif name == "booth":
        wares.booth(k, f, 1.4, 2.13, r)
    elif name == "freight":
        wares.freight(k, f, r)
    elif name == "traps":
        for x, y in ((-0.3, 0.0), (0.28, 0.0), (0.0, 0.42)):
            wares.bow_net(k, f.on(x, y, 0, turn=r.uniform(-8, 8)), r)
        k.solid(f, (-0.6, 0.6), (-0.65, 0.65), (-0.3, 0.9))
    else:
        raise KeyError(what)


def parts():
    """The houses and the wares, each with its meshes by material. Then the solids, and what the game makes itself:
    smoke, fires and lights."""
    k, w = Kit(6260), Kit(6262)
    k.batches["lit"] = Batch(1.0)
    r = np.random.default_rng(6261)
    houses.lofts(k, r)
    houses.fish_hall(k, r)
    houses.third(k, r)
    houses.sheds(k, r)
    houses.gate(k, w, r)
    # The rack of the plan before the corner of the lofts: under a roof of boards, close by the Cut.
    wares.rack(w, Frame(-5.55, 19.4, 90), r, half=2.35, high=3.0)
    for x, z, turn in RACKS:
        wares.rack(w, Frame(x, z, turn), r, cover=False, close=0.19)
    for n, (x, z, turn) in enumerate(MORE):
        wares.rack(w, Frame(x, z, turn), r, cover=n == 0, close=0.19)
    x, z, turn = SHORT
    wares.rack(w, Frame(x, z, turn), r, half=1.15, high=2.6, cover=False)
    # Those that hang along the counter of the hall, over everybody's heads.
    # The outermost hang before the roof, in the light of the morning.
    for z, y in ((12.75, 3.16), (11.72, 2.98)):
        wares.pole_of_fish(w, np.array((-13.5, y, z)), np.array((-8.1, y, z)), r, "both", 0.13)
    for x in (-13.5, -10.8, -8.1):
        k.beam(np.array((x, 3.36, 14.0)), np.array((x, 3.00, 11.62)), 0.09, 0.10, houses.OAK * 0.3, chip=0)
    wares.planks(k, Frame(-10.8, 14.0, 180), (-2.95, 2.95), (0.02, 3.95), (1.95, 3.36), r)
    for x, z, turn, what in OUT:
        put(w, Frame(x, z, turn), what, r)
    return arrays(k), arrays(w), k.solids + w.solids, k.told + w.told


def build():
    """The same with one mesh to a material, for the pictures and the counting."""
    first, more, solids, told = parts()
    out = dict(first)
    for name, a in more.items():
        if name in out:
            b = out[name]
            out[name] = {key: np.concatenate([b[key], a[key] + (len(b["p"]) if key == "i" else 0)]) for key in b if key in a}
        else:
            out[name] = a
    return out, solids, told


if __name__ == "__main__":
    first, more, solids, told = parts()
    for title, meshes in (("houses", first), ("wares", more)):
        print(title, sum(len(a["i"]) for a in meshes.values()))
        for name, a in meshes.items():
            print(f"  {name:8} {len(a['i']):7} triangles {len(a['p']):7} corners  y {a['p'][:, 1].min():.1f} to {a['p'][:, 1].max():.1f}")
    print("all", sum(len(a["i"]) for m in (first, more) for a in m.values()), "and", len(solids), "solids,", {w: sum(t[0] == w for t in told) for w in sorted({t[0] for t in told})})
