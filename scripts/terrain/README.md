# Ombreval terrain controls

Edit the **profiles.json** recipe here. The ordinary city plan supplies the
street polylines. Only the generated Rust coefficients go into the sim.
Python, NumPy and SciPy are authoring tools. No build step, runtime loader
or second sampler is needed.

## Shape the ground

* Coordinates and heights are in metres. +X is north and +Z west. Each
  `A_m` or `B_m` row belongs to the corresponding `z_m` entry. Its columns
  follow `x_m`. These are **soft** targets. To raise the north-east shoulder
  in A, try 7.6 instead of 7.1 at X 295, Z −265. The frozen fit gained
  0.307 m there for a 0.5 m target increase. Leave B alone for comparison.
* Each named landing has closed X and Z ranges and one absolute height
  per profile, in whole millimetres expressed as metres. Change both
  cathedral landings together. A 5 m cubic spline needs coefficients up to
  10 m away. Even disjoint rectangles can conflict or extend the level area
  further than requested. The generator rejects contradictory locks.
  The Serle bank continues through the southern guard rows.
* For example, raising only the A landing at the River Cartway turn from
  2.8 to 3.0 m raises door node 1046 by 0.2 m and node 1032 by 0.076 m.
  The maximum measured grade on 28–31 rises from 6.66% to 7.29%.
  An exact threshold or a single stair belongs to the local surface.

## Review a change

Run in a checkout with the script's pinned authoring environment. The
default action and `--check` compare every byte with the tracked table.
The second command below deliberately compares with an empty file and
must report a mismatch with exit status 1.

```sh
tool="$(git rev-parse --show-toplevel)/scripts/terrain/generate_terrain_controls.py"
uv run --script "$tool" --check
uv run --script "$tool" --check /dev/null
```

For a private trial, edit a copy of the recipe, then run the following
with absolute paths to that copy and a fresh output file. Only the shell
redirection writes a file. The report goes to standard error.

```sh
set -C
uv run --script "$tool" --recipe "$trial" --emit > "$output"
uv run --script "$tool" --recipe "$trial" --check "$output"
```

The fit uses monotone piecewise cubic interpolation along X and then Z.
It penalises bending, slope and crossfall at the plan's street lines.
Intersecting streets contribute both directions. The fit runs once per
profile and rounds to the nearest millimetre, ties to even. The road
digest covers the ordered IDs, tiers and points used by the fit. Review
changes to these before accepting a new digest.

Compare the number, extent and maximum displacement of changed controls.
The bounds include the spline support. Use the existing Rust sampler for
actual heights and signed gradients. Check residential cross streets,
door landings, bridge clearance, the cart bends and the procession
through Z 120. Recheck street and support geometry separately. Compare
the model identifier and byte hash before any replacement. Review
`terrain::tests::` fingerprints and route readings as part of an intentional
model change. Never hand-edit the coefficient table.
