Status: Code and focused tests ready (2026-12-18). Shared build, test results and visual review pending.

# 54. Five gates, five fire baskets

*Night, wind and weather* · S · [Article n54](../index.html#n54) · [Sketch](../sketches/054.webp)

At dusk put an iron basket of burning logs in each of the five gate
vaults. Throw sparks and warm light up the stone. At the Harne Gate
let the player hear the fire before they can see Renn Skell beside it.

As the guard goes home at the Snuffing, let the flames die down.
By the Watch only red embers remain.

## Five actual thresholds

The city has four upper stores and one postern. Stand a three-legged,
flared iron grate with hooped ribs and crossed billets on bare ground
against the limestone. Leave the entire street ribbon, tower doors and
the swept volume of the freight gates clear. The baskets are scenery.
Keep the collision export, navigation, gate mechanisms and all routes intact.

| Gate | X, Z in metres | Siting |
|---|---|---|
| Wool | −18.35, 355.40 | Under the store, off the west approach |
| Stone | 348.40, 105.65 | Beyond the inward swing, against tower 2 |
| Harne | 16.65, −464.35 | Right of the outward view, across from the tower door |
| River | −355.40, −110.15 | Outboard of the hinges and lifting bar |
| Reed | −308.11, −378.80 | Against the angled, city-facing wall next to the postern's walkable stop |

The centre of Reed Postern is *inside* its single solid tower. The
nearest street-side wall is the place to see a fire there. At Wool the
named navigation stop is on the inner wall lane well short of the vault.
Use the masonry for siting, and the graph for checking the approaches.

## One clock for light and sound

Read the sim's office and day fraction on every update. Light the fires at
Lamplight (18:00). At the Snuffing (21:00) wind the flames, sparks, orange
spill and crackle down together over the five hours across midnight.
At the Watch (02:00) keep just the red coals and a small, steady pool.
At the Kindling (05:00) leave cold iron and logs until dusk. A missing
clock is cold. Joining, rewinding or skipping a bell picks up that instant.

Move the flames and rising sparks independently at each gate. Give each
basket one shadowless, flickering point light, starting near the pawnshop's
350,000 lumens at full flame. Keep the moon, exposure, lamplighters and
the six handheld lights independent. Use the existing fireplace WAV once
through the spatial loop mixer. Its source belongs at the logs. It should
carry up Harne Road, duck under conversation and fall silent out of range.
No scheduled cues or actor percepts.

## Acceptance

- Check the five built positions, ground contact, stone, road edges and
  moving leaves. Drive the real rendering system across each bell, through
  midnight and back to daylight. Check spark motion and the change in
  light colour, intensity and extent.
- Decode the shipped recording and exercise the loop selector, source
  positions, distance, stereo, mixer fades, speech and release offline.
- Follow Renn Skell (`hrnsk`) from his real start on day 2 at Dayspring
  (07:00, 3,600 seconds/day, 1×). Keep all townsfolk including the nine
  well keepers, the shipped weather, needs, homes and doors. His starting
  point is about 448 m from Harne even in a straight line. Measure his
  arrival, distance to the burning basket, time standing in range, actual
  departures and arrival home. Compare the trip with the 21:00 bell.
  A successful round trip alone does not establish that he is at the
  fire during Lamplight. Report any missed encounter for coordination
  without altering the guard, the schedule or the streets.
- Use one private, muted, hidden debug run in clear weather. Start at
  18:00 with 480 seconds/day, switching to 10× after the tour. This run
  checks the scenery separately from the guard's walk. Check evening
  views at all five gates, two distinct frames at Harne, then the same
  stone as the fire sinks, glows red and goes cold. Check recorded game
  times, days and speed at capture. Discard the warm-up.
