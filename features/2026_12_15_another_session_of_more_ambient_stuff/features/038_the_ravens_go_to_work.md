Status: In progress (2026-12-18). Code and five focused tests ready. Shared build, test run and visual verification pending.

# 38. The ravens go to work

*Animals and green things* · S · [Article n38](../index.html#n38) · [Sketch](../sketches/038.webp)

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

## Verification plan

- Run the focused `city::ravens::` tests in the shared build. Compare
  all seven weekdays with the shipped butcher template. Sample both
  flights, the Cinder Row crossing, roof and landing clearance, ground
  contact, the waiting pair, the Bellday roost and the visible mesh.
  Check a clock jump, a frozen clock and a camera far from the flock.
- On the integrated debug binary, start before Dayspring on an ordinary
  day. Compare the full ledge with the launch and the remaining pair.
  Look across Cinder Row, down the lane at the feeding flock, then back
  along the flight at Lamplight. Check both markets and the full roost
  at midday on Bellday. Use hidden, silent drives, a warm-up shot, private
  run data and masked save slots. Check the actual day and time at each
  capture and inspect distinct, nonblank 1920 × 1080 frames.
- With a 480 s day starting at 05:00 on day 1, expect departure at
  07:45–07:56, Cinder Row at 08:21–08:32 and eight down by 09:33.
  Compare the pair from (34, 29.82, 83.1) with the wide ledge view
  from Z 88.8. Look into the returning line from (−83, 26.3, 149)
  and (28, 27.1, 92.4). All ten should be back by 19:48. Advance
  between visits and return to 1× for each picture. On days 2 and 5
  look towards −Z at (229.7, 91.6) and (−217.8, −255.6) respectively.
  Repeat both the wide ledge and Shambles Lane views on day 7.
