Status: Implemented (2026-12-12). The pawnshop on the Tallage's north side is a shop one step up off the square (the pawn counter, a stone stair to the pledge loft with its rack and the private desk) that meets the comparison room in the stone house behind only upstairs, at the service door; the room's court door lets out on to a covered stone stair down into a court closed by four walls, so on foot the two entrances are some 250 m apart. One box table in `src/city/tallage.rs` draws and collides it, `assets/world/rooms.json` holds its spaces, doors and furniture, and the rooms layer now takes several stair feet and street posts without letting a street route cut through a building. A hoist on the front keeps the clock (`cathedral_sim::hoist`, nothing saved): from 07:00 a load leaves the loading stone every 22 minutes and rises for 12 (30 s at 1×), the last at 17:38. The keeper, her assistant (`p004s`), the salt-porter and two hoist tenders work the house by their rounds, and the Lantern Road cart stands at the Tallage on the Lowmarket. The stand-in demonstration is `assets/world/dev_tallage.json`'s walk: asked from the Case tab, the assistant waits for the next lift, walks up through the service door to the comparison room and back, and is held only if she passes every stop in order, is back with 8 s of the lift to spare and the player saw her go and come back; a locked door, a skipped stop, a late return or a call away breaks it off with its reason. The street graph was rebaked once, and places, homes, shelters, resident spots, collision footprints and the maps re-pinned. Saves are checkpoint format 6: an older slot is refused on screen ("from another build of the game"), one saved before a rebuild as "the city has been rebuilt since this save was made", and the running city carries on. Verified under the capped worker: `cargo test --workspace` green on the final code (2095 passed, 9 manual tests ignored), golden prompts and the snapshot canary unchanged, the bake reproducible, and lockstep twins saved with the assistant in the shut service door and with a walk under way on the shop stair. The measurement searches the colliders with jumps, roofs and the Cut and prints: unseen 33.4 s (the 30 s lift and the keeper's 7.1 m to the hoist yard and back), private route 26.3 s, best public detour 41.8 s (250.7 m there and 250.8 m back, never above 3.33 m), so a margin of 8.4 s against the 4 s chosen; 0 of 18 sightlines from the hoist yard reach the counter, and a cry at the table reaches the lower beam (11.8 m) and the writer's station (16.3 m). Headless drives in daylight showed checks 1, 3, 4 and 6: the yard sees only the shop's stone side and door, the load rides the cycle by the HUD clock, everyone at their posts, a walk held and one broken off by the locked door, and an M7 save refused while the clock ran on; 1,000 extra residents were all placed, 98–99 % stationary. Measured cost: +0.4 % vertices and −4 % fragments by the GPU pipeline counters. Pass times are not comparable under the 40 % cap, which leaves the GPU in a low-power state (one binary ranged 3–13 ms), and CPU frame time there is the cap's. Still owed, and for a person: check 7, and an uncapped perf look. For check 7, stand behind the counter (`tp -193.5 1.1 44.3 35; key Quote`), start as a load leaves the stone (07:00 plus a multiple of 22 minutes, e.g. 10:18) and, without the service door, reach the comparison table and get back within 33.4 s by street doors, jumps, roofs or the Cut. Deferred: the court stair and landing are in no space or shelter, so rain falls through their roof and walkers there are told they are exposed (M11 put them under a private shelter and the host's rain cover; they are still in no space); the pledge rack is drawn with pledges but holds none (M9's pack should stock it); the measurement copies the player's jump speed and gravity by hand, so a controller change must re-run it; an ask in the last lift's first half minute is refused as after the last lift; and on a fresh Dayspring start the tenders, like the whole cast, reach the hoist after its first lift.

# M8 — The Tallage district

From: old M14 ([archive](archive/M14_tallage_district.md)); replaces
[archive/SPATIAL_PROOF_PROTOCOL.md](archive/SPATIAL_PROOF_PROTOCOL.md) with the design rule below and one
route-measurement script. R8 in [PLAN_REVIEW](PLAN_REVIEW.md). Entry: M7.

The largest risk in the quest, and the first real consumer of rooms, doors and containers. The discovery should come
from understanding the architecture: two distant public entrances belong to rooms connected above the street (Q4).
D03 authorises a larger redesign.

## Scope

- **The places** ([CASE_CONTRACT](CASE_CONTRACT.md), manuscript §C): pawn counter (A), hoist yard (Y), comparison
  room (C), lower beam (W), writer's station (G), loft rack (H), Corin's private desk and a review site, with real
  interiors, doors and containers from M5/M6. Current anchors (Tallage ≈ `(-213.5, 63)`, pawnshop ≈
  `(-188.8, 33.1)`, beam ≈ `(-214.2, 45.5)`, the Tally Bridge over the Cut) are references, not fixed coordinates.
- **The hoist (Q10).** A visible hoist cycle the player can watch and time, plus tenders who can testify that it ran
  uninterrupted. Its lift, 12 minutes of each 22-minute cycle, is the blind interval.
- **The stand-in demonstration (Q10; deferred from M6).** On the player's request a consenting stand-in walks the
  private route during a hoist cycle, as an M6 examination whose pack row teaches a walk rather than a comparison
  (not a dated errand, which has no player request), while the player watches. The result is recorded as
  completed or interrupted; a stand-in who skips a step or finds a doorway blocked gives an interrupted
  demonstration, never a completed one.
- **Design rule.** Geometry, nav, places, doors, housing and collision describe the same spaces. No invisible
  blockers, no hidden speed changes, and a route that actually works is legal. The public detour must be measurably
  longer than the blind interval, with a margin chosen before measuring. If it is not, change the site or the
  interval, not the rules.
- **One route-measurement script.** It measures the private route and the best public detour (nav, player jumps,
  roofs, the Cut), plus the hoist interval, and prints them with the margin. Sightline check: the counter is not
  visible from Lise's yard position. Acoustic check: the cry reaches the two witness positions. Measured, not
  exhaustively proved (Q11); the developer also tries to beat the route. The script is the game crate's test
  `the_public_way_is_longer_than_the_hoist` (`src/city/tallage.rs`), which prints all of it on every run.
- **Rebake chain.** After the rebake, re-pin places, homes, shelters and `resident_places`, and re-assign household
  doors (the bake is four steps; node pins rot silently on a renumber).
- **Saves.** An old save against the new map is refused before replacing the world, with a readable reason.

## Not in scope

Certification maths, a permissive lower-bound model, observer-coverage proofs, the cast, history or evidence (M9).

## Dev fixture (D01) and lockstep (D06)

The district works with the case disabled: tenants, carts, toll keepers and residents use it, and guards can search
and escort through it. Lockstep: save with NPCs on the upper route and a door in mid-use.

## Acceptance (player-visible)

1. Walk the district: from Lise's yard position the counter cannot be seen.
2. The script prints the private route, the best public detour (including jumps, roofs and the Cut) and the hoist
   interval; the detour is longer than the interval by the chosen margin.
3. The hoist runs a cycle the player can watch and time with the clock.
4. NPCs walk the upper route and use its doors; carts and residents go about their business.
5. After the rebake no one starts inside masonry, and every home and shelter still resolves.
6. A save from before the redesign is refused with a reason; the current city keeps running.
7. The developer, playing, cannot beat the measured detour.

Edge cases worth reusing: archive V20 (a jump or roof shortcut absent from the nav graph), V35 (a demonstration
whose stand-in skips a step), V59 (an ordinary district with the quest disabled), V60 (historical versus present
configuration).
