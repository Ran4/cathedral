Status: Code and tests ready (2026-12-17). Shared build, test run and daylight inspection pending.

# 13. The blank signs get pictures

*Doors, windows and what leaks out* · S · [Article n13](../index.html#n13) · [Sketch](../sketches/013.webp)

Turn sign arms and boards out over the street so a walker can see the faces
from either direction. Keep roughly the current count, using trade, workshop
and tavern doors. Pick from twelve painted pictures by ward and building use,
including the thin ox at The Hungry Ox, shears, a candle and a flask.

Test placement and picture choice. Inspect headless daylight views along the
lanes at The Hungry Ox and around the Wickmarket.

## What goes over a door

Of the old 77 blank boards, 33 hung at houses. The iron arm projected out
from the wall but the board lay crosswise to it, floating below it. Both long
axes now point out into the lane. Two straps carry the board, with a dark rim
and a separate upright painted face for each approach. Its bottom at 2.42 m
leaves headroom even on the raised Cut margin.

Of 402 baked trade, workshop and tavern doors, the selection gives 80 signs
on the current plan. A stable draw by building ID is independent of the
barrels and sacks. It admits only street-level façades and always includes
The Hungry Ox. The canvas and balcony builders reserve the same doors.
Ground clutter, navigation, opening geometry and actor behaviour stay as before.

## Paint and acceptance

One shared, wordless atlas, read across each row. The lean, ribbed ox on
ochre belongs only to The Hungry Ox. Cloth merchants get shears on red,
chandlers a candle on blue and Cinder Ward glassworkers a flask. A tankard
marks other taverns, a fish marks the Reed trade. A hammer, scales, bell,
wheat, boot and key distinguish the other trades and workshops. Build once
with the tiled street props, with no new per-frame systems or colliders.

* Run the `city::shop_signs::tests` filter through the shared capped job.
  Exercise the committed plan and navigation doors. Check density, allowed
  uses, the unique ox, landmarks around the Wickmarket, Draper's Reach and
  Cinder Row, and coverage of all twelve pictures.
* Inspect emitted geometry and UVs for both approaches, including the
  direction of the iron, clearance, upright paint and separation from wood.
* In the shared debug build, check `ox_lane` from 11.8 m and compare
  `ox_in` and `ox_out` from either side. The ribs and horns should read
  against the ochre and the ox should face right in both close views.
  Compare `wick_lane` and `wick_candle` at the Wickmarket, then inspect
  `cloth_shears` on Draper's Reach and `cinder_flask` near Cinder Row.
  Look for neighbouring atlas colours, floating supports and overlaps with
  awnings or balconies. The static scene uses its fixed afternoon light with
  the save writer and actor engine disabled.
