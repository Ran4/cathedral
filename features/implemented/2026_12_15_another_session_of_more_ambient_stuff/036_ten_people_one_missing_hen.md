Status: Implemented and verified (2026-12-18)

# 36. Ten people, one missing hen

*Animals and green things* · S · Animation · [Article n36](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n36) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/036.webp)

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

## Result

`6068992` gives one host entity the model, daily choice and 0.88 s flight.
Only the player startles her. She tries a 2.5 m hop if 3 m is blocked.
The ten goals and other animals' routes are unchanged.

- The 40% worker built `f0a41b4` in `ambient-028-035-036-043-20261218-01`.
  All four `city::missing_hen::` tests passed. They checked support and
  escape at all 30 sites in the built city, repeated approaches, blocked
  sight and flight, day change, reload, pecking and both wings. The workspace
  had 2,237 passes, 44 ignored and three failures in #28, #35 and #43.
- On day 2 Grigor Ashe blocked the first view of the barrel. At 12:36
  `glare` shows her facing back on the ground. Walking closer sent her
  airborne at 12:37 (`wings_again`) and she faced back at 12:39 (`second`).
- The same view of Bellstand was empty at 12:41 on day 2 and showed her
  on the platform at 13:13 on day 3. She pecked at 13:15, flew as the
  player walked up at 13:16, turned to watch and tracked a sidestep.
  At 13:21 she flew across the platform and by 13:23 faced back again.
  The log confirms four 3 m flights, two along the lane and two on the
  platform, first along −Z and then +X.
- `ambient-036-gaunt-20261218-01` used the same binary. From the other end
  of the shaded lane the day 2 views at 12:29 and 12:31 show her feet on
  the lid. Looking over Grigor's hat caught her wings spread at 12:33 and
  the landing at Z 10.625 by 12:35. The chalk prompt partly covers her head.

I inspected all 15 original and five additional distinct 1920×1080 frames.
Both silent, hidden drives used High Wick, clear weather, a fake backend
and isolated saves. The other 28 sites were checked by tests only.
