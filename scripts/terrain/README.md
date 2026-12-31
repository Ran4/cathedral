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

The design of the ground of today is three files:

* `terrass-v2d.json` has the cells, `nx` along X and `nz` along Z from the corner at `x0`,
  `z0`. `hojd` is how high each is, in millimetres in 16 bits, and `art` a byte for what is
  there: 255 a house, 2 a stair, and any other number open ground.
* `murlinjer-v2d.json` has the lines of the walls. `p` is the corners of one, from either
  end.
* `utanfor-v2.json` has places beyond the cells as X, Z and height.

This changes one cell. Do the same with a few round it, for without a wall between them a
net follows no steeper slope than three in ten:

```python
import base64, json, zlib
import numpy as np

path = "scripts/terrain/design/terrass-v2d.json"
raw = json.load(open(path))
cells = np.frombuffer(zlib.decompress(base64.b85decode(raw["hojd"])), "<i2")
cells = cells.reshape(raw["nx"], raw["nz"]).copy()
cells[int(-58 - raw["x0"]), int(-228 - raw["z0"])] = 15_480
raw["hojd"] = base64.b85encode(zlib.compress(cells.tobytes(), 9)).decode()
json.dump(raw, open(path, "w"))
```

Then make the ground anew there, as below. `--check` sees the walls and the places in
`readings.tsv`, not every cell, so it can pass though the ground is still the old one.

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
`navigation.bin` from the graph of the level city, the ground and its walls. It is shut
where a wall, a buttress, a rail or a stone beside a stair stands, and open where a stair
goes through a wall. That takes about a minute and 1.2 GB of memory. The file that it writes
over is a source as well: for what beside the doors has yielded to the people of a house, the
ways that were laid again, and the places where people stand.

```sh
uv run --script scripts/terrain/bake_terrace_navigation.py
uv run --script scripts/terrain/bake_terrace_navigation.py --check
```

`--check` compares without writing. Run it after any change to the tables. The ignored test
`the_streets_are_what_the_tables_of_today_make` does the same. The script names the versions
of its libraries, because others may round the last digit of a number differently.

Every node of the level city keeps its number. So `homes.json`, `places.json` and
`shelters.json` are the same for both cities and need no bake of their own. `MOVED` has the
stalls that stand elsewhere than in the level city, as in
`src/city/terrain_trial/stalls.rs`, and `MOVED_FROM` what else of the Wickmarket does.
No link leads through a house in `ROOMS`.

**New streets shut out every save from before.** A save tells what ground it was made on, in
one number, and the game refuses any other. The two of today, a city each, are in the test
`navigation_the_saves_of_both_cities_still_load`, and the one of the level city also in
`a_save_of_the_level_city_has_the_number_of_its_streets_and_names_no_city`. When you bake, put
the new ones there.

## After a change

The streets of this city come last of all. Begin where the change is.

**A house, or something else that stops a body, in both cities:**

1. `cargo test export_collision_footprints -- --ignored --nocapture` writes
   `collision_footprints.json`, and `door_props.json` with the barrels, crates, sacks and firewood
   beside the doors. Those stop nobody, but people go round them. A house with a room that only the player goes into has a row
   in `src/city/carved.rs` and is written whole. What is put in the city after `build_city` is
   not in the file, and people walk through it.
2. Keep a copy of `navigation.json`, and then `uv run scripts/bake_navigation.py` makes the
   streets of the level city. It reads the file that it writes over: a node that lies where
   one lay before keeps its number, and a place stays where it was while one can stand there. So does a place to wait under a
   roof, and a door hangs on the wall where it hung. The streets of the plan go round every
   house, also one with rooms. A way through an opened house has a row in `WAYS`, for
   otherwise nodes only lie along those streets. The log names the ways that something shuts.
   What stands beside a door and would shut an alley, a door or a place goes into `cleared_props`,
   and the game does not put it out in that city (`scripts/door_props.py`). So does one that would
   take the last place where the people of a house can stand. That one is in `props_for_homes` as
   well and yields in every bake after that, so take its name out when the door has moved. A way that people had,
   and that the ground still lets be, is laid again if the streets would lead them a long way
   round (`scripts/nav_links.py`). It keeps off the places where people stand if there is room.
   Every door, place and company keeps the way that it had for as long as nothing shuts it, and
   nobody gets a place where nobody stood unless ground has been opened there, for the bake does not
   know all that stands about. All of these ways are written down, in `kept_ways` and `leaf_ways`.
   The log names the ways that were lost and the houses that have no room left for their people. If a door has moved, what stands beside it has moved too: then
   take steps 1 and 2 once more. The tests in `src/city/door_props` tell.
   **Before you try once more, take back `navigation.json` and `navigation.bin` of both cities**
   with `git checkout`. Otherwise what a faulty bake moved stays where that put it.
3. `uv run scripts/bake_places.py`. Then `uv run scripts/nav_numbers.py COPY` tells which
   numbers have another place now, and what names them: a shelter, whose `route_node` is set
   by hand, or a line of the code.
4. `uv run scripts/bake_homes.py --doors` gives every home the door that its house has now.
   **Never run it without `--doors`.** `p00a3` has had another start since it last ran, so it
   moves that one to another house, and `p00a4` and `p00aj` in their turn.
5. Steps 7 to 9 below. The ground stays.

**Something that stood in the way in both cities is gone, and nothing new stands there:**

Everybody can still walk as before, so the streets, the doors and the places can stay as they
are. After step 1, `bake_navigation.py --opened-only` and then `bake_terrace_navigation.py
--opened-only` write the new ground alone. They stop if a cell has shut. No number gets another
place, and the saves from before still load. The streets do not make use of the new ground until
the next full bake, and until then `--check` without `--opened-only` says that they differ.

**Something new stands in the way in both cities, and nothing is gone:**

After step 1, `uv run --script scripts/shut_streets.py` leads people round it in both cities, and
the same with `--check` says whether it would make the same again. It lays again only the links
that are shut, from the last node before the thing to the first after it. Every other link and
number stays, so that people go where they went. After a full bake one of them can find a door by
another street: thirteen tests failed that way once. Then steps 3 and 4 and 11. In the level city it also lays a
link where two streets meet without one, but over nobody's place, and none that would make one of the
ways in `KEPT` shorter. Those are in `unpaved_ways`, and step 11 gives them no path.
`scripts/folk/baka.sh` does it with all the checks. What the places in `assets/places` call a `thing` and
the export has not, such as the crown of a tree over the heads of people, is gone round as well. It stops if a door
or a place is shut, and then a full bake has to find another. New ground is not made use of, and
`--check` of the full bakes says that they differ.

**The ground, a wall or a stair:**

6. `make_city_ground.py DESIGN --around=X,Z` for one place, or `--stairs` if only
   `stairs.tsv` is new. Without either it finds the whole ground anew, which can move it by a
   few centimetres anywhere. Then see that the corners in `stairs.tsv` and the rows in
   `shoulders.tsv` still fit.
7. `cargo test bake_the_places_of_the_houses -- --ignored --nocapture` makes
   `src/city/foundations/houses.tsv`, how high every house stands, fit the new ground. A
   house that still fits keeps its row, so no change in the file means that none had to
   move. If it stops and names a house, no floor fits there: then the ground has to change.
   With `HOUSES_ANEW=1` it finds them all anew. That moves some houses to other places
   that are as good, so do it only if you no longer trust the table.
8. `buttresses.tsv` and `stair_rails.tsv`, the corners in plan of what the builder of the
   walls, `src/city/terrace_wall`, sets beside them and on the stairs. No script here makes
   them. The test `the_table_of_the_paths_has_the_buttresses_that_stand` compares the first
   with the builder and nothing compares the second, so look at that one after any change
   to a stair. The rail on the open side of the stair at (−50.9, 121) is left out on
   purpose: it stands beside the treads and takes no room on them.
9. `bake_terrace_navigation.py`. It stops if something shuts a way in `KEPT`: people walked
   there before, and the script would not find it worth a link by its own rule.
10. `uv run --script scripts/terrain/draw_terrace_map.py` draws the walls and the stairs on the
    map of the game. It takes the houses from `city_map.png`, so after a change to them run
    `scripts/render_map_texture.py` first.
11. `uv run --script scripts/gator/mask.py`, and then the same with `--check`. The pictures of
    what lies on the streets have a path along every link of both cities but the `unpaved_ways`, and
    flags before every door.
