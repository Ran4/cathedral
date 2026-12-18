Status: Implemented and verified (2026-12-18)

# 97. The dog that followed the herring

*The city notices you* · M · [Article n97](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n97) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/097.webp)

When the player buys herring on Maren’s Green, let a small white
dog lift its head. Nearby dogs here and at the Wickmarket should
notice herring, smoked eel, pie or meat the player carries.

Have the dog trot after the player, arrive a little late at each
stop and sit three metres away with its eyes on the food.

At the edge of its own patch, let it stop and watch the player
go out of sight before resuming its usual wander.

## What the dogs notice

Pip (`dog_green`, 24 m leash) and Bracken (`dog_wick`, 30 m) keep
their own homes, coats and ordinary drifts. During Dayspring, High Wick
and Waning, check the player in the live world once for the pack. Read
positive stacks of `herring`, `smoked_eel`, `pie` or `meat` by kind in
that person's holds. A pending offer still travels with its giver.
Stock on the stall, another person's fish and lookalike names have no
effect. Eating or handing over the last portion ends the interest on
the next movement tick. There is no purchase hook or extra item.

Acquire within 6 m, at street level, on the dog's side of its leash
with a clear stretch of ground between them. Give the dog 0.45 s to
look up and turn. Then use its own planted turns, acceleration, trot,
braking and distance clock. An 8 m/s walker pulls ahead of a 1.7 m/s
dog. After the first sighting let the gap open to 12 m so it can catch
up when the player pauses. Lose sight across a wall or beyond 12 m.

Stop 3 m short. Leave room if crowded where the paving allows it.
After 0.35 s facing the carrier, settle onto the haunches and stay
seated through the ordinary idle cycle. Track the carrying hand even
when the player looks away. A small shuffle turns only the head. A new
departure releases the same seated pose naturally. Check
the whole step on the baked surface and keep the pursuit inside the
home circle. When the carrier leaves the patch, plant the feet and
watch for up to 3 s. Leave 1.5 s to stand before the next ordinary
drift. Never follow a stale waypoint after the last fish goes.

Only the existing dog channel carries the change of pose. Leave the
other eight dogs, NPC turns, movement schedules, vendors, custody,
sounds and public snapshots alone. Older checkpoints start with no
food interest.

## Checks

- Compare the normal pack with the ineligible cases. Exercise all four
  kinds, a wrong kind, another holder, partial stacks, consumption and
  handover. Pin the 6 m boundary, office changes, a blocked approach,
  a walk with repeated stops, planted turns, the seated hold, the rim
  and the return to wandering.
- Run the `herring_dog` tests in both crates. The full shipped host
  opens on Lowmarket, day 5 at 07:00, with its case, navigation, stalls
  and nine ordinary well keepers. The visitor starts without a purse.
  Supply one spark in the test and buy through `market_sale` from a
  staffed Green counter with a priced herring in stock. Check the
  debit, credit, transfer and published dog poses. Only the player is
  positioned by command. Walk from the counter over the baked ground
  and approach Pip when he stops on a clear stretch of the Green.
- An explicit private `CATHEDRAL_97_EVIDENCE_DIR` opts into two
  checkpoints, one settled stop with the fish and one just inside the
  rim. No slots are written by default. In one hidden, silent run of
  the shared binary, discard a warm-up image and compare ordinary
  wandering, a stop with the fish, a backwards walk, the late arrival
  and the release after eating through the inventory. Cross the rim
  with fish still held and compare Pip's position while watching and
  after leaving. Check actual office, times, dimensions and image
  content before visual review.

## Result

The 40% worker confirmed 47/47 simulation cases in
`ambient-071-097-sim-recheck-20261218-01`, including all six
`dogs::herring_dog` tests. These cover both market dogs, the other
eight dogs' ordinary walks, the four foods, offers and transfers,
obstacles, timing, the leash and older saves. The game recheck
`ambient-087-097-game-recheck-20261218-01` on `edaf29c` passed 13/13
tests and 72/72 steps. The rig test also checked the lifted gaze,
planted paws through a sideways shift and release from sitting.

### Lowmarket transaction and walk

The original noon test required a staffed counter and a clear walk
at the same instant. Starting at Dayspring let the two happen apart.
At 08:46:04.8 Sibbe Skell (`g9sib`) was 11.912 m from the pitch
and Pip was 63.885 m away. The seller's purse rose from 3 to 4
sparks and stock fell from 10 to 9. The visitor spent the single
test spark. Only the player held herring `5254s`, quantity one, in
both private checkpoints. All nine usual well keepers were present.

Pip noticed the carrier at 5.25 m. Times below are on the day 5
clock. The delay is measured in simulation seconds, sampled every
0.2 s from the player's stop to the published seated pose.

| Player stopped | Initial gap | Delay | Seated gap |
| --- | ---: | ---: | ---: |
| 12:56:57.6 | 5.250 m | 2.8 s | 3.007 m |
| 12:58:20.4 | 7.598 m | 3.4 s | 3.000 m |
| 12:59:57.6 | 7.591 m | 3.4 s | 3.000 m |
| 13:01:27.6 | 5.484 m | 2.2 s | 3.000 m |

The final stop was 0.75 m short of the boundary along the walk.
At 13:02:37.2 the player had crossed the 24 m boundary. The player
was 25.490 m from Pip's home and Pip stood watching 20.286 m from
home. At 13:02:42 the player had eaten `5254s`. No herring or food
focus remained.

### In-game views

Reviewed ten distinct 1920×1080 frames after warm-up in the hidden,
silent fake-backend run. The recheck used the same game binary as
`ambient-071-085-087-097-game-20261218-01` on `d8eac83`. All captures
were in clear weather at 1× during High Wick. The purchase was
verified in the full-town test. The images use two separate reloads
after the ordinary walk.

- At 12:15:48 `ordinary` shows Pip walking past the stalls with only
  chalk in the player's inventory.
- In `first` at 13:00:24 Pip sits facing the player. After a backwards
  walk, `approach` at 13:01:31 and `second` at 13:04:53 show him
  catching up and sitting again from the same camera. He moved 3.93 m.
- At 13:06:15 `fish` shows the carried herring and Eat action. At
  13:07:06 `eaten` confirms the meal and only chalk remains. At
  13:07:58 `released` shows Pip up and turning away.
- Reloading the last stop restored the fish. Between `rim` at 13:04:47
  and `watch` at 13:05:34 Pip moved 0.000 m. A post fills part of
  the right side but leaves him visible. The camera reframed for
  `wandering` at 13:09:20. The position log shows a 2.50 m drift.
  Bracken and the other foods were checked in simulation.
