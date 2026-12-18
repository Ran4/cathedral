Status: Code and focused tests ready (2026-12-18). Shared build, test runs, image review and sign-off pending.

# 85. The tower the ravens already live on

*Up high and outside the walls* · M · [Article n85](../index.html#n85) · [Sketch](../sketches/085.webp)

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
world clock. Record results here after the shared tests and image review.

## Handoff

The two static batches centre on X = 34, Z = 72. The highest stones
reach 47.1 m and the tallest pole reaches 55.04 m. The existing flock
now uses the level top of the outer rail at (34, 54.01, 80.95).
`city::north_tower::ladders()` yields six flights in order. Each has a
world-space `foot`, `rungs()` and `head`. Between flights, follow the
outer board to Z = 72 before walking across to the next foot. The
climb starts at 18 m and ends at 52.8 m.

Run the three `city::north_tower::tests` and five `city::ravens::tests`
on the integrated game target. Check the existing animal calls and bell
silence as well. The camera script uses one Highmarket start at 15:00
with an 864 s day. At 1× inspect `yard`, `hidden`, `bend`, `turn`,
`gradine`, `ladders`, `crown` and `pair`. At 10× inspect `lamplight`
and `home` in the same evening. The final arrival is 23.71 clock seconds
after the bell, just after 18:39. Flight and landing tests run at 1×.
