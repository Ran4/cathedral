Status: Implemented and verified (2026-12-18)

# 85. The tower the ravens already live on

*Up high and outside the walls* · M · [Article n85](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n85) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/085.webp)

Give the Lanthorn its unfinished north tower. Wrap the uneven limestone
crown in weathered poles and planks and perch a few ravens on the rail
where their calls already sound.

From Coswald’s Yard the crown should show above the roofs. Let the
fronts on Fabric Way hide it until the bend reveals the tower ahead
on the way to the Gradine.

## Starting point and design

The city plan puts north at +X and the west doors at +Z. The north
aisle roof ends at Y = 17.775, the outer wall at 18 and the broad west
wall at 30. Before #85 there was no tower in the built scene or the
implemented backlog. The calls already came from (34, 46, 75). In #38
ten ravens shared a temporary perch at (34, 30, 80.8) on the west wall.

* Raise one square limestone shaft over the west end of the north
  aisle. Bed it into the roof and the existing front. Give it dressed
  corners, pointed openings and a broken run of courses around an open
  crown near 46 m. Leave sky above the gaps. The scaffold went up in F.390.
* Wrap the stone in sun-grey uprights, ledgers, braces, ties and boarded
  lifts reaching roughly 55 m. The posts over the west wall start on
  that wall. Keep the top light enough to see through the cage from the
  yard. Let the north run of ladders lead from the roof to the highest
  boards. Share the actual rungs and landings with the future #86 climb.
  Leave Tobin and his lantern for that ticket.
* Put the existing flock's toes on the top west rail. Keep the two
  residents together and the eight commuters on their own seats at
  both ends of each day's flight. Retain the bell delay, all three
  routes, Bellday, calls, weather rules and single animated flock.
* Batch the fixed geometry once. Keep it out of the collision world and
  navigation. Leave the west doors, rose, interior rites, procession,
  yard stone, streets, other towers and city plan untouched.

## Acceptance

Check the emitted stone and timber against the actual church roof and
front. Check the ladder route against its rungs, the rail against all ten
birds and both directions of flight against the new geometry. Use the
existing clock and city tests for #38. Sample sight lines at walking
height through the built streets.

For the integrated build, follow the working approach in clear daylight.
Frame only the crown above the roofs from Coswald's Yard, lose it behind
a near house on Fabric Way, then recover the tower between the fronts
and at the service-lane turn. Look up from the Gradine, check the north
ladders and inspect the pair on the rail. At Lamplight check the home
flock in silhouette. Discard the first capture and read each image's
world clock.

## Handoff

The two static batches centre on X = 34, Z = 72. The highest stones
reach 47.1 m and the tallest pole reaches 55.04 m. The existing flock
now uses the level top of the outer rail at (34, 54.01, 80.95).
`city::north_tower::ladders()` yields six flights in order. Each has a
world-space `foot`, `rungs()` and `head`. Between flights, follow the
outer board to Z = 72 before walking across to the next foot. The
climb starts at 18 m and ends at 52.8 m.

## Verification

The 40% worker built the integrated game at `d8eac83` in
`ambient-071-085-087-097-game-20261218-01`. All ten checks for #85
passed in the game target. Three `city::north_tower::tests` checked
the masonry, the six ladder flights and sight lines in the built city.
Five `city::ravens::tests` covered the single flock, feet, wings, the
week and flights in both directions at 1×. The two soundscape checks
`animal_approaches_rearm_with_hysteresis_and_ravens_clear_the_bells`
and `urban_nature_schedules_and_locations_follow_the_city_clock_and_map`
passed without audible playback. The same run passed the nave shell,
west doors, procession, yard stone and city batch checks. Two separate
tests for #87 and #97 failed in that first run.

A hidden, silent start used the fake backend, clear weather and a fresh
Highmarket at 15:00 with 864 seconds per day. After discarding the
warm-up, I inspected ten distinct 1920 × 1080 frames. Times below come
from the game clock. Only the two evening views used 10×.

| Frame | Day 2 | Observation |
| --- | --- | --- |
| `yard` | 16:12:22 | The roofs hide the shaft. A street lamp overlaps the right edge of the distant scaffold. The uneven crown and upper boards are visible. |
| `hidden` | 16:15:31 | A timber front on Fabric Way hides the tower entirely. Part of the dome remains visible to the right. |
| `bend` | 16:18:47 | The tower fills the gap straight ahead, with daylight through the pointed opening. |
| `turn` | 16:22:07 | The closer view shows the open top and the braced outer bays above the roofline. |
| `gradine` | 16:25:19 | The tower stands to the right of the rose as seen from the west. The open doorway still looks into the nave. |
| `ladders` | 16:28:15 | The ladders alternate across the north face. The projecting landings, rungs and crossed ties are clear. |
| `crown` | 16:31:25 | The high corner view shows the stepped stonework below two open lifts and the final climb to the boards. |
| `pair` | 16:34:27 | Two residents face inwards, feet on the west rail. |
| `lamplight` | 18:56:23 | From street level the broken courses, empty bays and perched birds stand out against the sky. |
| `home` | 19:55:43 | Ten separate silhouettes sit along one rail, five on either side of centre. The last arrival was due at 18:39:31. |
