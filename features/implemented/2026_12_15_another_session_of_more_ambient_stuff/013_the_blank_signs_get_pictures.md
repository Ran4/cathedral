Status: Implemented and verified (2026-12-17)

# 13. The blank signs get pictures

*Doors, windows and what leaks out* · S · [Article n13](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n13) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/013.webp)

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

## Verification

The 40% worker built `7607a8d` in `ambient-001-003-013-016-20261217-01`.
All four `city::shop_signs::tests` passed, covering placement, ward choices,
the unique ox, twelve atlas cells, arm reach, clearance, winding, UVs and
both faces in the street meshes. The city, door and Cut threshold checks
passed too. The only failure was a separate shutter test in #16.

The first captures were black. With X11 scale locked to 1, the rerun
`ambient-003-013-016-20261217-02` verified the same binary and atlas hashes
and passed. I inspected seven 1920 × 1080 views from `run-13.uSUg9q`.

* In `ox_lane` the ochre ox stands out from the tankard opposite at 11.8 m.
  The horns and ribs are clear and the animal faces right in both `ox_in`
  and `ox_out`, including the shaded side. Both straps meet the arm.
* `wick_lane` and `wick_candle` show an upright candle from both directions.
  `cloth_shears` shows shears on red at Draper's Reach and `cinder_flask`
  a turquoise flask near Cinder Row. The sampled signs show no atlas bleed
  or obstruction by canvas or balconies.

The hidden, silent run used the fake backend and fixed afternoon light with
actors and weather disabled. Shaded faces remained legible. Night and moving
crowds were outside this check.
