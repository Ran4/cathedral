# The new rooms of the Hungry Ox

Eleven rooms in what was solid in the house (`features/vardshuskvallen.md`, part 9). Each is made by a file of its own, `the_ROOM.py`, so that
many can work at the same time. What is the same for all lies here:

| File | What it has |
|---|---|
| `plan.py` | Where every room, door and window is. Nobody but the one who puts the house together changes it. |
| `shell.py` | `Room`, with its walls, floor, ceiling, doorways and windows, and `Ox`, the tools that things are made with. |
| `pictures.py` | The pictures that lie on things, and which mesh each material goes into. |
| `paint.py` | Makes the pictures of brick, copper, forged iron, linen, hay, hide, bread and earthenware. |
| `ox_check.py` | Without light, in seconds: leaks, what sticks out, doors that do not open, places nobody can come to. |
| `ox_bake.py` | The light. `--draft` while one works, `--write` for the game. |
| `ox_look.py` | Pictures, as the game draws the room. |
| `ox_doors.py` | The ten leaves of the doors, with the light of the rooms on both sides of each. Writes `assets/places/ox_doors.bin`. Run it after any room has been baked. |
| `paint_doors.py` | Their planks and their iron, `assets/textures/ox_leaf.ktx2`. |

```sh
cd scripts/hungry_ox/rooms
blender --background --python ox_check.py -- kitchen
blender --background --threads 4 --python ox_bake.py -- kitchen /tmp/ox/kitchen.npz --draft
blender --background --threads 4 --python ox_look.py -- kitchen /tmp/ox/kitchen.npz /tmp/ox/look all=noon,lamp --person 15.3,14.5,30
blender --background --threads 4 --python ox_bake.py -- kitchen /tmp/ox/kitchen.npz --write      # the whole light, for the game
```

It needs Blender 5.3 and the pictures: `git lfs pull --include "assets/textures/ox_*.ktx2,assets/textures/coswald_stone.ktx2,assets/textures/wickmarket_*.ktx2,assets/textures/tally_sacking.ktx2"`.
No Rust has to be built. The game reads `assets/places/ox_rooms/ROOM.bin` and `.tsv`, which `--write` makes.

## To make a room

* U is east, V south, as in the plan, Y up from the floor of the room. `place(u, y, v, turn)` is a frame there; turn 0 looks south, 90 east. `r.w["east"].f` is a
  frame in a wall: X along it, Z out into the room. `r.w["east"].at(v)` tells where a place in the house lies along it.
* `r.k` has the tools: `beam`, `pole`, `lathe`, `block`, `plain`, `rope`, `heap`, `barrel`, `basket`, `sack`, `table`, `long_table`, `bench`, `stool`, `jug`, `mug`, `bowl`, `candle`, `dip`, `fire`, `blaze`, `carved`
  (`../tools.py`, `../../wickmarket/works.py`, `../../coswald/kit.py`). `../loft.py` has `candle`, `lantern`, `bed`, `bedding`, `pillow`, `chest`, `clogs`, `shelf`, `pegs`, `rug`, `curtain` and painted figures, and `../room.py` has `hearth`, `hanging`, `cloak`, `ware`. They
  are a start. What is looked at closely is made for its room.
* Wood: `k.oak` has one picture, `ox_board` (`paint_board.py`), with eight kinds of wood side by side: 0 cleft oak, 1 sawn oak, 2 weathered, 3 pine, 4 smoked, 5 silver oak, 6 ash, 7 elm. `grain.py` gives each
  timber of the house and each piece of furniture (what touches, and is no longer than a bed) a kind and a place of its own. `k.oak.kind = 6` before `k.tint` or `k.beam` chooses one, and `k.oak.kind = None` leaves it
  to `grain.py` again. `k.beam` of oak has worn edges, paler than the rest, and ends where one sees across the years. A room that sets `pictures.KINDS["oak"]` itself has its own picture, and none of this but the edges.
* Materials: `k.oak`, `k.plaster`, `k.stone`, `k.brick`, `k.copper`, `k.forged`, `k.linen`, `k.hide`, `k.hay`, `k.crust`, `k.earthen`, `k.sacking`, `k.wicker`, `k.tile`, `k.clay` (no picture, any colour), `k.iron`, `k.cloth`, `k.straw`, `k.wax`. `k.tint(k.copper, vec(0.45, 0.17, 0.08))` sets the colour: for
  those with a picture of ours, and for `clay`, it is the share of the light that the thing gives back. For `wicker` and `tile` a brush of 1 is the picture as it is. Each picture costs up to three meshes. A picture of one's own: `pictures.add("felt", 0.6)` at the top of the
  file of the room, and a `paint_ROOM.py` that makes `assets/textures/ox_felt.ktx2` with the functions of `paint.py`.
* What always burns goes in `r.always` (`lantern(r, …)`, a fire: see `hearth` in `../room.py`, which has the light, the embers and `k.fires` for the flames that the game moves). What somebody lights at dusk is made with `candle(r, frame, lumens)`.
* `k.solid(frame, x, z, y)` and `k.drum(frame, radius, y)` are what stops a body. Everything over knee height that one could walk into has one, in large simple pieces. A stool, a pail or a basket, lower than 0.57 m and no wider than 0.52, does not stop the player (`gives_way` in `src/city/hungry_ox/rooms.rs`), and those who live in the city go round it.
* `r.spot("work", u, v, looks)` is where somebody works; `sit` and `lie` have `seat=(u, v)` and how `high` it is. People come to all of them by foot.
* The doors with a leaf are drawn by the game. Each swings into the room as far as `plan.py` says, and `ox_check.py` tells if something is in its way.
* `VIEWS` are the eyes that are worth looking from, and `TONE` and `FILL` (see `ox_bake.py`) are there for a room that needs its own.
* The light of a room is bent by a few names in its file, all read by `ox_bake.py`:

  | Name | What it does |
  |---|---|
  | `TONE` | How strong each part is: `always`, `day` and `evening`, `glare` (where the brightest is held back), `even` (what the darkest corner has by day), `about` (what the walls throw on) and `way` (the day from the open ways). A dark room wants less `about`, not less of all. |
  | `DAYSPILL` | The share of the sky that comes in by an open way, for each door. |
  | `SKIES` | Brighter pieces of sky far outside, each `(from, to, broad, high, how bright)`, so that the shape of a window falls on the floor. `way` in `TONE` is their strength. |
  | `BOUNCE` | What a single bounce of the day may bring, 0.03. A large room with few windows gets white specks by day; then 0.004, and a stronger `day`. |
  | `CALM` | How much and how often the day is smoothed from corner to corner, `(0.60, 6)`. `(0.30, 4)` leaves the faint shadow of a ladder on a wall. |
  | `SOFT` | For a material, over how many metres its light is taken together: `dict(stone=0.06)`. It takes the beads from the edge of a shadow that goes aslant, and the steps from a brace that is bent piece by piece. |
  | `TOUCHES` | Places where small triangles are wanted, for the shadow of what stands or hangs there: `(place, how far about it, the longest side, the material)`. |

  `--parts FILE` keeps each part of the light, and with the same shapes the next bake only tones it again, in a minute and a half.
* No readable writing anywhere, no bottles of clear glass, nothing later than about 1480 and nothing magic. People here are short of money, and everything has been mended.

Count: a room has the triangles and the meshes that `plan.py` gives it, with the two layers that are drawn again for the day and the evening. `ox_bake.py` says how many there are. About a third of them
can be modelled.

## The rooms

* **kitchen**, white walls gone brown, stone floor. Jonet Pell, Betriss Lark and Gude Mere cook, Rohese Dunn and Idonea Wren wash up. A great hearth with a spit, a crane and kettles, a bread oven beside it, one long work table in the middle, a tub to wash in, fish and onions and hams, a dresser with the house's pots. The hatch to the public room has a counter on this side. Six places
  to work: two at the fire, two at the table, one at the tub, one at the hatch. The way from the larder door to the kitchen door is free, a metre wide. A fire that always burns.
* **store**, rough stone, cool and dim. Casks on stillages, sacks of malt and meal off the floor, salt fish, cheeses, roots in sand, tallow, rope and boatmen's gear left as pledges, hooks with hams, a beam scale. Something for the cat. It goes round the foot of the stair, and the nook by the door to the passage is where the empties stand. In the city that climbs four steps go up to the larder door, and they stand in the shell (`--city terraces`): that room is
  baked twice.
* **dance**, the largest: a worn board floor, free in a ring of at least 5 m across, benches along the walls with at least twelve seats, a low platform for four who play, garlands and ribbons from some feast that nobody took down, lanterns and a ring of candles on a rope. Two wide openings to the public room.
* **games**, Ede Rook's room, sea green and dark. Ede keeps the dice, and watches. A table for dice with a rim, a long board for shoving coins, a merels board cut into a table top, at least ten seats, Ede's own high chair with a view of them all, a strongbox, low lamps over the tables that somebody lights. Snug, smoky, a little too warm.
* **brewhouse**, stone and steam. Bertran Clove, Averil Rasp and Ewart Rusk brew. A copper over its own fire in a brick furnace, a mash tun, a cooler, tubs, a pump or a windlass for the water, malt sacks, a rack of casks, wet flags with a drain. Four places to work. 3.4 m high. The fire always burns.
* **orange** and **lilac**, two rooms to let, one or two beds each, painted by the same hand as the blue, the green and the yellow one on the loft (`../loft.py`), yet each with its own idea and its own trace of whoever slept there last. The lilac room has no window. One or two places to lie.
* **dormitory**, long and white, nine beds under the beams for those who sat too long in the public room: one place to lie in each, pegs, chests, a long shelf with basins, a row of boots, curtains between some of them.
* **brown**, the best room in the house: a large bed with a curtain, a table by the window, a cushioned chest, a small brazier. A skipper's widow rents it by the month when the water is high.
* **closet**, the cupboard: brooms, pails, linen in piles, candles by the gross, pots for the night, straw for the beds, a broken chair that somebody means to mend, and room for one person to stand in it.
* **landing**, the new corridor. It is made with the loft.

## Round after round

1. Build, `ox_check.py`, a draft, and look at the pictures oneself: by day, in the evening, from every door and from close by, with a person in them.
2. Somebody who has not built it, and has not seen the verdicts before, gets the pictures, the lines on the room above and nothing else. They look for what gives it away as a computer's: bare walls, things that float, go through each other or stand in rows, the same thing twice, wrong sizes, edges that are too clean, cloth like cardboard,
   light without a source, flat or black corners, and things nobody would have put there. They give a mark from 1 to 10 against a photograph of a real house of that time, and the ten worst faults with where they are.
3. Mend them, the worst first, and take the next round with somebody new. Now and then they get the picture from before and after without being told which is which. Marks alone may go up from round to round while the room gets worse: the store had
   a mark more and lost eight of ten such pairs, for its mortar had become darker than its stones.

At the end: the whole light with `--write`, one look at all views, `ox_check.py` for both cities where it matters, and one commit with the `.bin` and `.tsv`. The `.bin` is in LFS and the account has little room, so it is committed once and not in every round.
