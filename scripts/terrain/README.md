# The ground of the terraced city

`make_city_ground.py` makes the ground of `Profile::City` from its design: heights in
cells of one metre and the lines of the walls between the terraces. The design is too
large for the repository and is kept with the other evidence of the terrain work. The
script writes four files to `crates/cathedral-sim/src/terrain`:

* `city.bin` has four nets of heights over the whole city, one control to every 3 m, in
  millimetres from 15 m. After them come two bits for every square metre, the number of
  the net that is read there. Two terraces with a wall between them read different nets,
  so the ground steps at the wall and nowhere else.
* `edges.tsv` has a line for every place where the ground steps, with its corners. The
  lower ground is on the left. A point reads the net of the nearest square whose middle
  it sees past the edges.
* `walls.tsv` has the walls that are built there: the edges less what stands in a stair.
* `readings.tsv` has places with their height in the design and the height read from the
  nets, for the test in Rust.

```sh
uv run --script scripts/terrain/make_city_ground.py DESIGN
uv run --script scripts/terrain/make_city_ground.py DESIGN --check
```

It takes about four minutes, or twenty when other work fills the machine; then set
`OPENBLAS_NUM_THREADS=2`. In the end it says how far the open ground is from the design
and where most. Never edit the four files by hand.

`stairs.tsv` is a source beside them, a row for every flight or landing: a point on its
foot and one on its head, the number of steps (none for a landing), how far each end
goes to the left and to the right of the line between the two, and the heights of the
four corners in the same order. A stair changes no height of the ground. After a change
there, `--stairs` opens the walls anew in a moment.

`shoulders.tsv` is another, a row for every row of stones beside a stair: its corners on
the left where it begins and where it ends, those on the right where it ends and where it
begins, the height of the slope through its stones at both ends, and their number. They
lie on the street where it would be too steep between a stair and a wall. Nobody walks
there. No stone may let the ground through, so look at them after a change to the ground
or to a stair.

## The streets on it

`bake_terrace_navigation.py` makes `assets/world/terraces/navigation.json` and
`navigation.bin` from the graph of the level city, the ground, its walls and their
buttresses. It is open where a stair goes through a wall. It takes about a minute. The stones in
`shoulders.tsv` are closed too. After any change to the ground, to `buttresses.tsv`, `stair_rails.tsv` or to the files in
`assets/world`, run it with `--check`: that compares without writing. `MOVED` has the
stalls that stand elsewhere than in the level city, as in
`src/city/terrain_trial/stalls.rs`.

```sh
uv run --script scripts/terrain/bake_terrace_navigation.py
```

Every node of the level city keeps its number. So `homes.json`, `places.json` and
`shelters.json` are the same for both cities and need no bake of their own.

# Ombreval terrain controls

These are the grounds before the terraces, `Profile::A` and `Profile::B`.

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
