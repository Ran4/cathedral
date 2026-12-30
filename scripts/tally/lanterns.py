"""Where the lanterns of the streets hang: a table by house, and `assets/places/lanterns.tsv` from it.

    uv run --with numpy python scripts/tally/lanterns.py

`src/city/hung_lanterns.rs` draws and lights them. Each hangs from an iron arm where someone would have one: by
a tavern, a well or a great gate, and at the ends of a street. It takes the free place on the wall that is
nearest to the one asked for: no knee, awning, sign, washing or trade is there, and it is over the heads of
all who pass in both cities.

In every third open stall a small one hangs under the lintel, over the highest wares. Within the Wool Gate, by
Maren's Green and by the Ilvane Chapel some hang from hooks under what the houses have there, and have no arm (`hook` in `approach.py`).
So does the one of the tavern across from the garden by the wall of the city, under the pole of its bush.
"""
import sys
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

import streets  # noqa: E402
import trades  # noqa: E402
from fronts import CLEAR, LEVEL, ROOT, TERRACES, build  # noqa: E402

# How far out the ring is, how far the lantern goes down from it, and half its breadth (`hung_lanterns.rs`).
ARM, DEEP, HALF = 0.80, 0.56, 0.13
# How much higher than it must be it hangs, where there is room.
MORE = 0.22
# In a stall (`stall` in `fronts.py`): the lintel over the ground, and how far out the ring is there.
LINTEL, INSIDE = 2.42 - 0.04, 0.09
# No stall so near to a lantern on an arm has one of its own.
APART = 6.0

# The house, and where along its wall from the middle. Then why there.
WHERE = {
    "the_cut": [
        ("omb_f0019", 2.2),  # the tavern
        ("omb_f0045", 3.1),  # under the beam from house to house, by the tubs
        ("omb_f0012", -0.6),  # a great gate
        ("omb_f0007", 0.5),  # the merchant of salt, nearest to the Tallage
    ],
    "cut_to_shambles": [
        ("omb_f0035", -0.6),  # a great gate
        ("omb_f0031", 1.6),  # the end at the Shambles
        ("omb_f0001", -2.7),  # between two gates in the lane under the street
    ],
    "east_cut_to_bell": [
        ("omb_f0176", 3.2),  # the verger
        ("omb_f0184", 0.4),  # between two gates
        ("omb_f0189", -1.8),  # a gate
        ("omb_f0200", 4.6),  # the end at the Bellstand
    ],
    "harne_road": [
        ("omb_f0096", -1.2),  # a great gate, nearest to the Bellstand
        ("omb_f0104", -2.6),  # a gate, by the beam from house to house
        ("omb_f0121", 3.4),  # shops
        ("omb_f0120", 0.4),  # the last house before the Harne Gate
    ],
    "east_residential_1": [
        ("omb_f0381", 0.4),  # between two gates
        ("omb_f0388", 0.0),  # a gate, by the gallery
        ("omb_f0395", -1.0),  # a great gate
        ("omb_f0398", 0.0),  # a great gate, where the street ends
    ],
    "crookneck": [
        ("omb_f0149", -0.4),  # the great gate of the builder
        ("omb_f0154", -1.2),  # the lodging-house
        ("omb_f0164", 3.4),  # the corner
    ],
    "bellfounder_spur": [
        ("omb_f0313", -1.4),  # a great gate, where the street begins
        ("omb_f0316", 2.1),  # beside the keeper of the well
        ("omb_f0321", 1.2),  # the bend
        ("omb_f0330", -0.6),  # the gate of a foundry
        ("omb_f0332", -3.6),  # the First Seat, beside the banner
        ("omb_f0327", 2.8),  # a storehouse with two gates
        ("omb_f0335", 1.0),  # the man of the watch, where the street ends
    ],
    "maren_to_bell": [
        ("omb_f0205", 2.9),  # a gate, where the street begins
        ("omb_f0203", -2.4),  # the brewer
        ("omb_f0216", -0.8),  # a great gate
    ],
    "fabric_south_cross": [
        ("omb_f0419", -1.2),  # the tavern
        ("omb_f0428", -1.0),  # the seller of fish
        ("omb_f0426", -0.6),  # the licensed beds for pilgrims
        ("omb_f0430", 2.0),  # the last house, and the way on to the Stone Gate
    ],
    "gradine": [
        ("omb_f0421", 2.0),  # the house of the scales, towards the square
        ("omb_f0423/1", 0.0),  # the last house on the square
    ],
    "great_stair": [
        ("omb_f0059/3", -5.0),  # the seller of candles, on the side towards the Wickmarket
        ("omb_i0499", 0.0),  # halfway up, over the slope beside the steps
    ],
    "fabric_way_upper": [
        ("omb_f0080", 2.4),  # the mason
        ("omb_f0076", -1.0),  # a house with a painted board
        ("omb_f0075", 0.5),  # the last house before Coswald's Yard
    ],
    "cut_to_chain_bridge": [
        ("omb_f0030", 0.0),  # the store with two great gates
        ("omb_i0326", 1.6),  # the workshop, in the middle
        ("omb_f0026", -1.8),  # by the door of the seamstress, at the Chain Bridge
    ],
    "cut_to_old_sluice": [
        ("omb_f0051", 3.0),  # the seller of herbs, nearest to the Green
        ("omb_f0055", 0.0),  # a great house of the river trade
        ("omb_f0025", -0.9),  # the last house before the Old Sluice
    ],
    # They have hooks of their own.
    "west_approach": [],
    "wool_yards": [],
    "cut_by_the_green": [],
    "green_stores": [],
    "way_to_ilvane": [
        ("omb_f0376", -2.6),  # beside the workshop, where the way leaves Fabric Way
        ("omb_i0022", 1.9),  # the door of the boy, where the lanes meet
        ("omb_i0001", 2.2),  # the gate of the pilgrims
    ],
    "ilvane_nursery": [],
    # Under the roof of the gate.
    "parish_close": [],
    "east_wall_road": [],
}
# Along these there are only those on hooks. No stall has one, and so `fronts.py` lays no more in the stalls there.
HOOKS_ALONE = ("across_river_gates",)


def busy(h, high):
    """What else is on the wall below this height: the middle of each and half its breadth."""
    street = h.street
    made = [(u, half + 0.12) for u, half, *_ in h.sails] + [(u, 0.14) for u, low in h.props if low < high] + [(u, 0.20) for u, *_ in h.long]
    trade = street.trades.get(h.id)
    if trade in trades.WIDE:
        found = trades.spot(h, trades.WIDE[trade])
        made += [(found[1], trades.WIDE[trade] / 2 + 0.10)] if found else []
    if h.id in street.wash:
        start, knee = street.wash[h.id]
        ends = h.hooks[start][1] if type(start) is int else start, h.hooks[knee][1]
        made.append((sum(ends) / 2, abs(ends[1] - ends[0]) / 2))
    return made


def hang(h, wish):
    """The place nearest to the wish, and how high the ring is over the floor of the house."""
    low = max(h.under["reach"], h.street.bank) + CLEAR + 0.03 + DEEP
    best = None
    for p in h.parts:
        # Under the joists of the storey that goes out, or under the eaves.
        top = (p.feet[min(p.feet)] if p.feet else h.eave) - 0.06
        if not p.feet and getattr(p, "roof", None) and p.roof[0] == "pent":
            # The roof comes down over the arm.
            _, _, _, foot, ridge, back, out, _ = p.roof
            top = min(top, foot + (ridge - foot) * (out - ARM - HALF) / (out - back) - 0.12)
        high = min(top, low + MORE)
        taken = busy(h, high + 0.1)
        for u in np.arange(p.a + 0.40, p.b - 0.39, 0.05) if top >= low else ():
            if all(abs(u - v) > half + HALF + 0.08 for v, half in taken) and h.free((u - HALF, u + HALF), (2.6, low + 0.2)):
                if best is None or abs(u - wish) < abs(best[0] - wish):
                    best = float(u), high
    if best is None:
        raise SystemExit(f"no room for a lantern at {h.id}")
    return best


def in_stalls(street, by_id, arms):
    """Every third stall along the street, as the house, where along its wall, and how high in either city."""
    out = [h for h in by_id.values()]
    middles = np.array([h.middle for h in out], float)
    way = np.linalg.svd(middles - middles.mean(0))[2][0]
    found = []
    for h in out:
        for u, half, kind in h.openings:
            if kind != "stall":
                continue
            at = h.side.at(u, 0, 0)[[0, 2]]
            high = [min(h.foot(u - half, city), h.foot(u + half, city)) + LINTEL for city in (LEVEL, TERRACES)]
            stall = u, half
            # Between two posts.
            u += 0.0 if 2 * half > 3.4 else -half / 2
            found.append((float(at @ way), h, u, high, at, stall))
    found.sort(key=lambda one: one[0])
    made, since = [], 1
    for _, h, u, high, at, stall in found:
        since += 1
        if since >= 3 and all(np.hypot(*(at - arm)) > APART for arm in arms):
            made.append((h, u, high, stall))
            since = 0
    return made, len(found)


def lit(street, by_id, hooks=()):
    """The lanterns on arms, as the house, where along it and how high. Those in stalls, with the middle of the stall
    and half its breadth. And how many stalls there are."""
    arms = [(by_id[house], wish, *hang(by_id[house], wish)) for house, wish in WHERE.get(street.name, ())]
    places = [h.side.at(u, 0, 0)[[0, 2]] for h, _, u, _ in arms] + [np.array((x, z)) for x, _, z, *_ in hooks]
    return arms, *(in_stalls(street, by_id, places) if by_id and street.name in WHERE and not street.own else ([], 0))


def main():
    lines = []
    for name in (*WHERE, *HOOKS_ALONE):
        street = streets.STREETS[name]
        made = build(street)
        by_id = {h.id: h for h, *_ in made}
        hooks = [(h, cities, numbers) for h, cities, *_, more in made for word, *numbers in more["told"] if word == "hook"]
        arms, small, of = lit(street, by_id, [numbers for _, _, numbers in hooks])

        def add(h, u, y, away, *what):
            at, out = h.side.at(u, y, away), h.side.out
            x, z = at[0] + street.middle[0], at[2] + street.middle[1]
            lines.append("\t".join([name, h.house, *what, *(f"{v:.4f}" for v in (x, y, z, out[0], out[2]))]))
            return x, z

        for h, wish, u, y in arms:
            x, z = add(h, u, y, ARM, "3", "arm")
            print(f"{name} {h.id}: asked for {wish:+.1f} and got {u:+.2f}, {y - DEEP - max(h.under['reach'], street.bank):.2f} m free, at {x:.1f} {z:.1f}")
        for h, cities, (x, y, z, *out) in hooks:
            at = [x + street.middle[0], y, z + street.middle[1], *out]
            lines.append("\t".join([name, h.id, str(cities), "hook", *(f"{v:.4f}" for v in at)]))
            print(f"{name} {h.id}: from a hook at {at[0]:.1f} {at[2]:.1f}, {y - DEEP - max(0.0, h.under["reach"]):.2f} m free over the highest ground by the wall")
        for h, u, high, _ in small:
            if abs(high[0] - high[1]) < 1e-4:
                add(h, u, high[0], INSIDE, "3", "stall")
            else:
                for city, y in zip("12", high):
                    add(h, u, y, INSIDE, city, "stall")
        print(f"{name}: in {len(small)} of {of} stalls: {' '.join(h.id[-4:] for h, *_ in small)}")
    (ROOT / "assets/places/lanterns.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
