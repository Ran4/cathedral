Status: Implemented and verified (2026-12-18)

# 38. The ravens go to work

*Animals and green things* · S · Animation · [Article n38](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n38) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/038.webp)

When the Dayspring bell stops, send eight ravens from the cathedral’s west
front over Cinder Row to hop beside Gnaw at the Shambles. Bring them home
at Lamplight. Keep two more birds with the calls at the west front.

Follow the butchers’ week. Check Coswald’s Yard on Highmarket, Maren’s
Green on Lowmarket and the whole flock staying home on Bellday.

## Encounter

- Give the north end of the west front a single flock, ten birds in all.
  Until #85 builds the tower, set their toes on the actual 30 m wall at
  Z 80.8, under the existing calls at (34, 46, 75). Keep the two residents
  close together there throughout the week. Give #85 one roost to move
  onto its rail, including both ends of every journey. Keep the existing
  daylight, weather and bell rules for the sound.
- Wait out the three Dayspring strokes and the tail of the last one
  (15.04 s at 1×), then drop away from the masonry one after another.
  Pass over Cinder Row at (−91, 143.5) on the roughly 360 m south-west
  trip. Vary wingbeats, glides, height and spacing. Allow 32 s to the
  Shambles, 20 s to Coswald's and 42 s round the dome to Maren's, with
  0.53 s between birds. At Lamplight (18:00) fly the route back and
  settle on the same stones.
- Follow the butcher's `market_trader_green` legs at Dayspring and
  the Waning. On Second, Fourth, Fifth and Seventh, hop and peck on
  Shambles Lane by Gnaw's home patch at (−294, 220). Leave him free to
  wander. On Highmarket use the stalls in Coswald's Yard, on Lowmarket
  those on Maren's Green. Keep all ten at the church on Bellday.
- Project the week and motion from the host's world clock. A pause,
  jump or restored game should need no saved bird state. Use one
  reusable, culled mesh batch for the whole flock. Give each bird a
  heavy hooked bill, dark blue-black plumage, fingered wings and a
  wedge tail. Plant the feet between hops, turn the head and open the
  bill on the parapet. Leave all other animals, actors, routes, collision,
  navigation and saves alone.

## Result

`61c5077` gives the flock one roost and one reusable mesh. When #85
adds a rail, move `ROOST` and check its support and all three routes
against the new masonry. The existing calls still use the north tower.

The 40% worker built `ac1870e` in `ambient-038-039-041-052-20261218-01`.
All five `city::ravens::` tests passed in the game target, as did the
shared bell and animal sound checks. The tests compared all seven days
with the shipped butcher schedule, followed all three routes through
the built city and checked both crossings of Cinder Row. They also
checked ground contact, wing motion, the resident pair, camera culling,
a stopped clock and a jump between days. Both market yards and the
Bellday roost were checked by tests only.

I checked all 18 distinct 1920×1080 images against the day 1 clock.
Both hidden, silent runs used clear weather, a 432 s day at 1×, a fake
backend and isolated saves. I excluded both warm-up frames.

- At 07:12:05 all ten stood on the ledge. At 07:50:57 the first had
  spread its wings. At 07:52:56 it had dropped below the edge as the
  second took off. At 08:03:31 the two residents faced one another.
- At 08:28:09 and 08:30:59 the line passed over the chimneys at
  different heights, some gliding and others beating their wings.
  At 09:23:18 the flock came in over the roofs above Shambles Lane.
  At 09:51:58 I counted eight on the lane, one mid-hop. The closer
  views at 09:56:51 and 09:59:46 show the birds taking turns to peck.
  A townsperson partly hides one bird. The city test places all eight
  within 3 m of Gnaw’s home. The dog can still wander freely.
- Eight were still feeding at 17:00:56. The same view of the lane
  just before and after Lamplight shows the flock down at 17:59:26
  and the first bird off the ground at 18:01:42. The line approached
  Cinder Row at 18:59:40 and 19:01:58 and the west wall at 19:33:48
  and 19:35:48. By 20:00:04 all ten were back. The ledge was dark,
  so I also compared a brighter view of its silhouettes with the
  morning frame from the same camera. All ten positions matched.
