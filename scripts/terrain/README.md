# The ground of the terraced city

`make_city_ground.py` makes the ground of `Profile::City` from its design: heights in
cells of one metre and the lines of the walls between the terraces. The design is in
`design`. The script writes four files to `crates/cathedral-sim/src/terrain`:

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
uv run --script scripts/terrain/make_city_ground.py scripts/terrain/design
uv run --script scripts/terrain/make_city_ground.py scripts/terrain/design --check
```

It takes about four minutes, or twenty when other work fills the machine; then set
`OPENBLAS_NUM_THREADS=2`. In the end it says how far the open ground is from the design
and where most. Never edit the four files by hand. That takes 6 GB of memory, so nothing
else may run beside it.

After a small change, say to the level of one place, `--around=X,Z` finds the ground anew
within 12 m of it and keeps every other control to the millimetre. That takes 20 seconds
and 1 GB. The ground of today was made so, in several rounds. The first command makes it
anew from nothing, and that can move it by some centimetres.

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
