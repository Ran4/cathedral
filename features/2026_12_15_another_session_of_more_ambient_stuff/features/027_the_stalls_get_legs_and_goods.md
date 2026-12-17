Status: Code and tests ready (2026-12-17). Shared build, test run and daylight inspection pending.

# 27. The stalls get legs and goods

*The market sells something* · S · [Article n27](../index.html#n27) · [Sketch](../sketches/027.webp)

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
stone pile. All adjustments stay inside the original plots. Three Tallage
fixtures (03, 05 and 10) already lie inside building footprints. Leave the
city plan and those colliders in place.

* Run `city::market_stalls::tests` in the capped workspace job. The fixture
  test builds the plan stalls and Osanne’s, checks their shared handles,
  all vertices against the old bounds, canopy separation and all 45 boxes
  against the committed collision export. The geometry tests check supports,
  sag, stock heights and face winding.
* Use the fixed afternoon sun with the actor engine and save writer off.
  Discard the first capture. Compare `wick_overview`, `wick_approach` and
  `wick_goods` for the cloth, trestles, wicks, comb cells and stacked fruit.
  View Osanne’s wax from the other side in `wick_osanne`. Check the two
  close roofs in `wick_pair` from above.
* In `maren_lane` and `maren_stall` check that fish stands read differently
  from the Wickmarket. In `maren_eels` and `maren_fish` check the reed,
  tails and inclined boards. Inspect `coswald_stone` for clipping.
