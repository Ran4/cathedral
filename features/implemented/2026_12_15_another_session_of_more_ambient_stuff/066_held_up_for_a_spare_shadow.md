Status: Implemented and verified (2026-12-18)

# 66. Held up for a spare shadow

*Rites and small superstitions* · S · [Article n66](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n66) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/066.webp)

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

## Result

The four prayer routes now use the west doors in both directions. Once
everyone has stopped on the runner, the women wait two seconds. Each
raises her child for 1.6 seconds, holds for 2.8, lowers for 1.7 and rests
for 1.2. The visit runs once. An interruption during the turns ends the
sequence. The mothers take their children back to their ordinary rounds.

The existing arms support the child at the neck and lower body. The
hands roll under the bundle as it returns to the cradle. The first
image review showed red cloth through the hands and hair through the
linen. The carrying pose now uses closed, outward-facing arm and hand
meshes and a veil fitted over the crown. The ordinary meshes and props
return when the carry ends. Lighting and head direction stay independent.

## Verification record

On 2026-12-18 the capped job `ambient-066-nave-20261218-01` ran the
`--nave-only` bake twice offline with byte-identical results. It opened
5,882 cells between x = −3.625 and 3.625, z = 29.125 and 81.375. No
cells were closed. Only the two bitset hashes changed in the manifest.

The 40% worker passed 33 focused tests in `ambient-066-sim-20261218-01`.
`spare_shadow_whole_town_walks_in_lifts_once_and_walks_out` started the
shipped city at 07:00, kept all nine well keepers and followed all four
women through the west doors, to their marks and back out. It checked
the facing, turn order, interruption on approach and restores mid-walk
and mid-lift. The companion test covered a missing priest, a weekday
and saves without the visit field.

After the mesh correction, `ambient-066-075-20261218-01` on `5335bf4`
passed all 46 selected game tests and both cart tests. These included
the built doorway, both palms against the actual wrap at 121 points
through the lift, scalp and hair clearance, elbow and wrist coverage,
and the return of Osanne's firewood.

Reviewed nine distinct 1920×1080 captures from that build after warm-up.
The hidden, silent game used the fake backend and private checkpoints
from the same morning at 1×. Times below come from the capture clock.

| Bellday | View | Observation |
| --- | --- | --- |
| 09:07:33 | `entrance` | Betriss strides inside the open west doors with her child. |
| 11:03:31 | `cradle` | All four hold their children low. |
| 11:05:20 | `first` | Betriss extends both arms. The near hand covers the red cloth. |
| 11:05:23 | `rose` | Four intact white veils face the Rose. Only one child is raised. |
| 11:06:42 | `returned` | Betriss cradles her child again before Sibbe starts. |
| 11:08:04 | `next` | Sibbe lifts alone between the other carriers. |
| 11:11:05 | `third` | Both hands support Osanne's child. Her shoulder is clear of wood. |
| 11:13:58 | `priest` | Renna lifts last in her gold-edged stole. |
| 11:19:59 | `departure` | The women walk back along the runner with the children lowered. |

Nameplates and interaction prompts cover parts of some close views.
The departure frame crops the leading walkers at the left edge. The
full-town test verifies each outbound threshold crossing.
