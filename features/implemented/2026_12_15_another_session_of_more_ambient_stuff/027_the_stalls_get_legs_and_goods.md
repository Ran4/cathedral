Status: Implemented and verified (2026-12-18)

# 27. The stalls get legs and goods

*The market sells something* · S · [Article n27](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n27) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/027.webp)

Build the 45 market stalls with a trestle, four posts and sagging cloth.
Show candles, honeycombs and apples at the Wickmarket, and rows of herring
and eels threaded on reeds at Maren’s Green.

Check both squares in daylight. Preserve the existing stall colliders,
navigation and trading locations.

## What goes on the paving

The plan has 44 stall fixtures (12 Wickmarket, 4 Coswald’s Yard, 10 Tallage,
8 Maren’s Green and 10 Gradine). Osanne Vell’s separately placed wax stall
makes 45. Keep the fixture names, plots and collider yaw. Replace the two solid
slabs with a slatted counter at hand height, two braced trestles with daylight
between them, and four timber uprights. Stretch the existing woven canvas
between the posts. Bow the cloth across its span and give it a hanging hem.
Where old boxes overlap, fit the visible stands into the available part of
their footprints. Keep the original rotated box, 1.35 m high, once per stall,
in its existing build order.

## Reading the trade from either side

* Pick displays by stable fixture ID. In the Wickmarket mix paired tapers
  hanging from their wicks, upright golden combs with individual cells and
  heaps of red and green apples. Osanne gets wax. Vary what a walker sees
  at neighbouring tables.
* On Maren’s Green lay silver herring side by side, with dark backs and
  forked tails. Hang long, curved eels on split reeds. Use the same fish
  trade at Coswald’s Yard, provisions at the Tallage and goods for passing
  pilgrims on the Gradine.
* Share static meshes between stands. No entity per fruit or fish, no new
  update system, inventory, bread, vendor, queue, sound or clock rule.
  Leave the pitches alone. Averil’s real loaves belong to #28 and the
  service line to #30.

## Acceptance

* Exercise the real plan plus Osanne. Check the visible geometry, the
  specialities at both markets and the existing collider footprints and
  height, including the angled stalls. No navigation or data edits.
* In the integrated debug build inspect both squares in daylight from
  walking height, then up close. Check silhouettes, the open underside,
  cloth touching all four posts, legible goods on the board or hanging
  from supports and clearance between the closest neighbours.

## Implementation and inspection notes

The shared frame, three canvas colours and six displays are in
`city::market_stalls`. Each stand has three mesh instances. The detailed
goods fade between 60 and 85 m. At four overlapping pairs the visible parts
stop short of the adjoining stand. Two boards at the Moorings clear the
warehouse and the narrow board at Coswald’s Yard runs along the end of the
stone pile. All adjustments stay inside the original plots. The original
colliders still cover each full plot, even where the counter is narrower.

After the first run, a geometry check found a post clipping the smoke
rack beam at Maren 08 and older overlaps at the cistern and arcades.
Only the models at Wick 10–11, Maren 07, 08 and 10 and Tallage 02 needed
adjustment. The bread pitch, food stocks and navigation are unchanged.

## Verification

The 40% worker rebuilt `fae5729` with the adjustments in `6848908`.
Job `ambient-026-027-20261218-03` passed 2,219 workspace tests with
44 ignored and no failures. All 80 required tests passed.

* All four `city::market_stalls::tests` passed. The fixture
  test builds the plan stalls and Osanne’s, checks their shared handles,
  all vertices against the old bounds, canopy separation and all 45 boxes
  against the committed collision export. The geometry tests check supports,
  sag, stock heights and face winding.
* The fourth test requires 2 cm of clearance up to the 2.80 m post tops
  against walls, window recesses and the mesh triangles of the cistern,
  arcade posts, smoke racks and stone stacks.

I inspected 20 distinct 1920 × 1080 views from `27day` and `27` after
discarding both warmups. Both hidden, silent runs used the fake backend
and fixed afternoon light with actors, weather and the save writer off.

* `wick_overview` and `wick_approach` show the sag and open trestles.
  `wick_goods` shows paired wicks, comb cells and stacked apples.
  `wick_osanne` shows wax. The roofs in `wick_pair` are apart.
* `maren_lane` and `maren_stall` show fish counters. The split reeds,
  eels and forked herring tails are clear in `maren_eels` and `maren_fish`.
  In `coswald_stone` the legs stand clear of the pile.
* `wick_drain`, `wick_cistern` and `tallage_arcade` show the gaps beside
  the drain cover and posts. `maren_recess`, `maren_recess_end` and
  `maren_corner` show one stand behind the colonnade and one outside it.
  The beam obscures part of the hem in `maren_rack`. The plan gives
  11 cm between their projected edges.

### Tallage limitation

Three old plots remain inside buildings. The exterior views `tallage_03`,
`tallage_05` and `tallage_10` show no cloth, timber or goods emerging
through the walls or windows. The warehouse at 10 is in deep shade.

| Plot | Building | Old roof to nearest wall | New canopy to nearest wall |
| --- | --- | ---: | ---: |
| 03 | Tallage toll-house | 9.04 m | 9.38 m |
| 05 | Tallage toll-house | 1.61 m | 1.95 m |
| 10 | Tallage bonded warehouse | 3.74 m | 4.11 m |

These are plan distances at the original angles. Even the closest canopy
clears the 1.50 m window recess by 45 cm. The three stands remain hidden
from the street.
