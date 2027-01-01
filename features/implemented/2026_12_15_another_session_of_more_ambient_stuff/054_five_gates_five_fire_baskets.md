Status: Implemented and verified (2026-12-18)

# 54. Five gates, five fire baskets

*Night, wind and weather* · S · [Article n54](index.html#n54) · [Sketch](sketches/054.webp)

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
| Wool | −30.65, 355.40 | Against tower 2, opposite the route map |
| Stone | 336.20, 90.20 | Free between the towers, clear of the arc of a leaf and of the road |
| Harne | 16.75, −461.60 | Right of the outward view, where the passage opens to the city |
| River | −340.84, −113.80 | Against the city-facing wall of tower 1 |
| Reed | −305.05, −379.20 | Free in the street, 4 m from the city-facing wall and beside the mouth of the passage |

The fires of Stone and River burned beyond the hinges until 2027-01-01,
and so outside the leaves that the watch shuts at the Snuffing. Open, the
leaves cover both walls of the passage. At Harne the fire stood 2.8 m
further out until the same day, where one to four of the soldiers of the
gate had their places in it.

The centre of Reed Postern is *inside* its single tower. Its fire stood
against the street-side wall until 2027-01-01. But people walk close
along the whole of that wall, and three of them went through the fire
every day. So it stands on the other side of them. At Wool the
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

## Result

Five iron baskets share meshes for grates, logs and coals. One batch
draws nearby flames and sparks. Each fire has its own flicker and
shadowless light. One clock drives the light and the fireplace loop.
The moon, lanterns, scheduled sounds, routes and collision data are unchanged.

The first review on `a2761c6` found dark masonry and a fire in front of
the Wool map. Reversing triangle winding on just the five faces beside
the fires lets the double-sided stone take light from the baskets.
Wool's basket, light and sound moved together to the opposite tower.

### Checks on e941653

The 40% worker built the game and passed all 35 selected tests in
`ambient-054-058-recheck-20261218-02`, including all six for #54.

- Rays from each light hit the front of the rendered wall 0.84–0.85 m
  away. Rims cleared the roads by at least 2.28 m. Wool's rim stood
  12.62 m from the plane of the board. Checks included all four moving
  leaves, the bar, the full fade, sparks, point lights and cold iron.
- `each_gate_owns_one_local_loop_until_the_watch` checked all five
  sources, gain and range.
  `harne_crackles_round_the_corner_ducks_recovers_and_burns_out_in_stereo`
  decoded the 44.1 kHz recording into a stereo mixer in memory. Behind
  the tower, out of sight of the post, RMS was 6.1% of the near level.
  Speech reduced the near level to 22.6%, with recovery above 97%.
  Midnight gave 40% and the Watch silence. The loop crossed the 12 s
  seam without a dropout.

### Renn on the ordinary clock

`renn_skell_harne_round_trip_on_the_shipped_clock` used the full town,
all nine well keepers and day 2 at 07:00, 3,600 seconds/day, 1×.
From his actual start 447.9 m away in a straight line, Renn walked
1,483.1 m to the post by 11:47. He left at 13:38, sought food and
returned by 15:43. At 18:00 he was 12.3 m from the basket. By 18:02
he was back on post. The separate encounter check measured a closest
distance of 6.2 m to the lit basket and 417.8 of 450 seconds standing
within 9 m, totalling 167.12 game minutes across his stops. He headed
home at 21:00 and arrived on day 3 at 01:25.

### Visual review

The hidden, muted debug run used clear weather and the fake backend.
Of 15 distinct 1920 × 1080 captures after warm-up, 14 showed the intended
view. All five fires lit the limestone orange between 20:15 and 20:37.
At Harne the sparks and flames moved between frames. In the closer view
the flame shrank by 23:11, only red coals remained at 03:40 and the iron
and logs were cold by 08:26. Stone, Wool and Reed also showed cold
baskets against textured masonry. The whole Wool map was visible at
08:41. The run used 480 seconds/day and 10× for the fading fire and
embers. Renn's presence was measured separately in the route test.

The 08:34 River view was obscured during the accelerated opening. The
bar and leaves take 9.039 real seconds to open. On the same binary,
`ambient-054-river-20261218-03` started at Dayspring with the gate
open, 3,600 seconds/day and 1×. All three views from walkable ground
at 07:16:48–07:17:51 showed cold iron, logs and stone clearly, including
the original angle.
