Status: In progress (2026-12-18). Code, focused tests and private capture script ready. Shared build, test run and visual review pending.

# 97. The dog that followed the herring

*The city notices you* · M · [Article n97](../index.html#n97) · [Sketch](../sketches/097.webp)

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
  opens on Lowmarket, day 5 at 12:00, with its case, navigation, stalls
  and nine ordinary well keepers. The visitor starts without a purse.
  Supply one spark in the test and buy through `market_sale` from a
  staffed Green counter with a priced herring in stock. Check the
  debit, credit, transfer and published dog poses. Only the player is
  positioned by command. Approach Pip if the counter is out of range.
- An explicit private `CATHEDRAL_97_EVIDENCE_DIR` opts into two
  checkpoints, one settled stop with the fish and one just inside the
  rim. No slots are written by default. In one hidden, silent run of
  the shared binary, discard a warm-up image and compare ordinary
  wandering, a stop with the fish, a backwards walk, the late arrival
  and the release after eating through the inventory. Cross the rim
  with fish still held and compare Pip's position while watching and
  after leaving. Check actual office, times, dimensions and image
  content before visual review.
