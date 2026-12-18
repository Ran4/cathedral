Status: In progress (2026-12-18). Navigation verified. Code and tests ready for the shared build. Integrated tests and image review pending.

# 66. Held up for a spare shadow

*Rites and small superstitions* · S · [Article n66](../index.html#n66) · [Sketch](../sketches/066.webp)

On Bellday at Dayspring, bring four women into the middle of the
Lanthorn nave facing the Great Rose. One of them is a wick-priest.

Let each woman in turn hold a swaddled baby out towards the window
for a spare shadow, then draw the child back into her arms.

## The four families

Use the four existing women whose sheets say “nursing an infant”. Keep
their ages, trades, neighbours, inventory and ordinary weekday rounds.

| Mother | Sheet | Bellday outside the visit |
| --- | --- | --- |
| Betriss Dunn, rope-maker | `p0037` | Wharf work, then dinner at home |
| Sibbe Rusk, merchant | `p003m` | Merchant's day of prayer |
| Osanne Brant, barber | `p0048` | Home before the bell and at dinner |
| Renna Marle, wick-priest | `p004e` | Cleric's prayers |

During Dayspring on Bellday (07:00–12:00) walk them in from wherever
their last duty left them. Let the early arrivals cradle their children
until all four have reached their own marks. Give them room for sleeves
and elbows. Face their bodies west towards the glass at (0, 21.5, 78.83).
One raises her baby with both hands, holds it for one breath, then
gathers it back before the next begins. The priest takes her turn too.
Nothing appears in the light. Leave the lamps and people's gaze alone.

## Approach and departure

The baked congregation post “The Lanthorn” is against the side wall at
(−44.375, −6.625). Keep it there. “The Great Rose and eye” already
reaches the west entrance at (0.125, 81.625). Extend the walking surface
from there down the central runner to the middle of the six nave bays
(z ≈ 32). The stone face opens at x = ±5 m, the door leaves stand at
±5.3 m and the main piers at ±13 m. Stay well inside all three.

Use the existing street graph and checked local walks on the level
floor in both directions. Keep the bake reproducible, retain every
existing graph index, named place, lane and resident patch and leave
the choir closed. A new rooms graph would change the save fingerprint.
Keep the Gradine available for the later rehearsal. Never teleport a
mother, substitute another worshipper or recruit a keeper.

The round owns the visit. Respect the wells, stalls, conversations,
custody, player-directed walks and more pressing needs. An interruption
in the aisle must leave a route back out. Finish the sequence once and
resume normal duties. Preserve saves, including a save taken on the walk.

## What the player sees

Keep the real articulated bodies and their clothes. Make the priest's
vestment distinct among the women's work clothes and head coverings.
Nest a tiny face in each warm red swaddle with pale overlapping bands.
Support the head on the left in the cradle. Bring the bundle up and out
with the forearms as it turns upright. Keep both hands in contact, even
at full reach. Hide conflicting carried props during the hold and return
them afterwards. No tradeable infants, duplicate people, light effect,
new speech or head control.

The four women keep distinct adult portraits from the town's existing
atlas throughout the week. The usual palette draw gave three of these
women male faces. Their linen and longer skirts replace their ordinary
hats and hems only while they carry their children.

## Checks

- Compare the baked grid and manifest, route the actual approaches,
  check the doorway against the built cathedral and keep the street,
  map and checkpoint invariants.
- Start the real cast with their homes, needs, counters and well keepers.
  Follow all four through the doorway to their marks, check spacing,
  heading and turn order, then watch them leave by the same doors.
  Exercise absence, interruption and another weekday.
- Check the shipped rigs at rest and through the lift, including the
  priest's clothing and Osanne's firewood. Review a hidden, silent
  Bellday run of the shared build after warm-up. Check the actual clock,
  doorway, four bodies against the Rose, an oblique close view of the
  cradle, extension and return, the next mother and the walk out.

## Verification record

On 2026-12-18 the capped job `ambient-066-nave-20261218-01` ran the
`--nave-only` bake twice offline with byte-identical results. It opened
5,882 cells between x = −3.625 and 3.625, z = 29.125 and 81.375. No
cells were closed. Only the two bitset hashes changed in the manifest.

The shared build should run the `spare_shadow` tests, including the
full-town trip in `checkpoints`. Its optional private checkpoints let
the camera revisit the same morning at normal speed. Use the actual
first movement of each lift as the time reference. Check both palms,
the return to the cradle and the priest's turn from the front, then
check the direction of all four bodies against the Rose from behind.
