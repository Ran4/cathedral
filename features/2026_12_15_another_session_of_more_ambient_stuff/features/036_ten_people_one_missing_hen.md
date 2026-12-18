Status: In progress (2026-12-18). Code and focused tests ready. Shared build, test run and visual verification pending.

# 36. Ten people, one missing hen

*Animals and green things* · S · [Article n36](../index.html#n36) · [Sketch](../sketches/036.webp)

Give the missing brown hen sought by ten townsfolk a single visible body.
Choose a perch out of sight each day from places including a barrel in
Gaunt Passage and the Bellstand platform. Let her peck, look round, flap
about three metres away when approached and turn to watch the player.

## Encounter

- One host-side mesh for the whole city. The ten sheets from Jos Sedge to
  Jonet Crake already say “Find the owner of a missing hen”. Leave them,
  the five yard sound sources, other animals, navigation and saves alone.
- During Dayspring, High Wick and Waning, settle at the first nearby perch
  the player cannot see. Prefer the nearest if more than one qualifies.
  Keep that choice and any later landing when the player leaves and returns.
  On a new day give yesterday's perch a rest. Avoid popping in or out while
  watched. A load starts a fresh encounter without carrying over a flight.
- Use thirty sites. Put one coopered barrel against the Gaunt House
  wall inside the narrow walkable gap beside Ferrant's house. The ordinary
  door props here are outside the passage. Use the edge of the Bellstand
  crier's platform (0.80 m high), within reach from the square. Take other
  barrel tops from the street props actually drawn in different wards. Pick
  a hidden site between 2.6 and 18 m from the player, at street level.
- Give her a russet breast, darker tail fan and flight feathers, bright comb
  and wattles, pointed beak, eyes and splayed toes. Plant her feet while
  she scans the lane and dips her beak to the surface.
- On an approach within 2 m at street level with a clear sight line, spring up,
  beat both wings, travel about 3 m away and land. Check the route and
  landing against the city's walking surface and solids. The platform is
  itself a solid, so she can hop along its top. Turn to follow the player
  for 3.5 s after landing. Allow another approach once the player and hen
  are more than 2.6 m apart. If cornered, stand and watch.

## Verification plan

- Run the focused `city::missing_hen::` tests in the shared build. Exercise
  real perches, the city collision world and committed walk grid, including
  two successive flights in Gaunt Passage and on the platform. Cover sight
  lines, elevation, day changes, the single body and its moving parts.
- In one silent, hidden drive on the integrated debug binary, warm up, look
  away near Gaunt Passage, turn back to the barrel and close in twice.
  Compare the perched, airborne and landed poses with the player's view.
  Visit the platform on the same day, advance overnight out of sight, then
  find her there and approach again. Check the captured day and office and
  inspect distinct, nonblank frames at 1920 × 1080. Isolate settings, logs
  and the compiled-in save directory. Issue no save or load commands.
- At High Wick on day 2 look along −Z from (−158.375, 0.91, 16.825).
  The lid is at (−158.375, 0.805, 13.625). Expect landings near Z 10.625
  and 7.625. On day 3 compare the same view of the platform from
  (10.9, 0.91, −160.4). Expect her at (10.9, 0.80, −163.6), then 3 m
  along −Z. Approach the next time from the side to see her turn and
  fly along +X. Match the four takeoffs and landings to the session log.
