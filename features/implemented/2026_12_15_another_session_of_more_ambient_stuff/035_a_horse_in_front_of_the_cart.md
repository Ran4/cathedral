Status: Implemented and verified (2026-12-18)

# 35. A horse in front of the cart

*Animals and green things* · S · Animation · [Article n35](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n35) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/035.webp)

Put a heavy brown horse between the leader and each of the two road carts.
Set it in the shafts, match its gait to the journey and turn spoked wheels
with the distance travelled. Let the cart follow the leader’s path through
corners. At a stop the horse stands and chews.

Watch Colin Barley bring the Brede cart through the Wool Gate after
Dayspring on Highmarket. Check a turn, the halt at Seven Lofts and how
pedestrians pass. Check the other market run on Lowmarket too.

## Starting point

The two scheduled parties already enter, trade, change load and depart.
Their merchants Hugh Crake (`rbrde`) and Mabile Skell (`rlant`) own the
journey. Colin Barley (`cbred`) and Clement Rode (`clant`) are the carters.
The old bed with four fixed rings sat 2.7 m behind the merchant and
swung with every turn of their head. Neither animal pass added a horse.

## The team on the road

- Keep one cart per visible party and the same cargo, people, markets and
  calendar. Put a stocky bay between two timber shafts. Give it a heavy
  neck and quarters, dark mane and tail, a pale blaze and fetlocks, a
  working collar and a bridle. Reuse the dogs' closed surfaces. A horse
  belongs to its cart and has no independent actor, inventory or turns.
- Follow the last few metres actually walked. The head, shoulders and axles
  should take a bend in succession. Keep both shafts attached through the
  turn. A change of load must leave the team in place. A fresh arrival or
  discontinuous move must not sweep the cart across town.
- Use metres travelled for a four-beat walk with planted hooves and for the
  roll of the four spoked wheels. At a halt settle all feet, keep the wagon
  and wheels still even if the merchant looks around, and work the jaw.
- Check the width of the real roads, the carter at the horse's cheek and
  room for passers-by. Any route adjustment belongs only to these road
  parties. Leave ordinary routes, dogs, trade and saves alone.

## Implementation

Each visible cart now owns a bay, its harness and four twelve-spoke wheels.
The horse and bed sample a short trail 2.12 m and 5.55 m behind the merchant.
Their headings come from different spans of the trail. The two shafts pivot
with the horse and a drawbar joins the cross-tree to the bed. The hubs roll
at their own speeds on a bend. Cargo swaps replace only the goods.

The two crews take the wide side of the existing streets. At Seven Lofts
they finish across the open apron, clear of the diagonal foot lane. Each
leg is checked against the walk surface. Personal errands retain ordinary
routing. No change to pedestrian navigation, market hours or dog movement.

The horse uses the dogs' surface builder and a four-beat walk with planted
hooves. The Lantern team turns in a wider arc at the Draper's Reach and the
Tallage. Colin, Clement and Douce adjust their pace on their offset lanes
to stay alongside through bends and when setting out again.

## Verification

- The first run found a 2.499 m gap leaving the Draper's Reach on day 1.
  The test now waits for the whole party at stops and reports faults
  across all eight legs. The limit remains 2.55 m to under 3.65 m.
- The 40% worker ran `ambient-028-035-043-20261218-02` at `a1b4a24`.
  All five focused tests passed, then all 26 in `supply_chain_host_tests`.
  The workspace had 2,241 passes, no failures and 44 ignored tests.
- At 20 Hz the two crews completed the shipped routes via Seven Lofts
  and the Draper's Reach (days 1 and 2) and the Tallage (day 5), including
  all three returns. Horse and bed centres stayed 2.643–3.430 m apart,
  with a day 1 return minimum of 2.894 m. The carter was within 2 m of
  the cheek in all 6,331 samples at 5 Hz. The full-city trace also shows
  Brede selling grain at Seven Lofts and leaving on days 2 and 3.

## Visual review

Inspected 23 distinct 1920×1080 frames from hidden, silent runs with the
fake backend. Times come from the game clock. Warm-ups are excluded.

- `ambient-028-035-036-043-20261218-01` on `f0a41b4` before the fix.
  Day 2 shows the Wool Gate at 07:06, the turn at 07:14–07:22 and Colin
  alongside at 07:29. At Seven Lofts the jaw moves at 12:50–12:51 while
  wheels, shafts and hooves stay put. Day 5 shows the second team moving
  at 08:22–08:26 and standing at the Tallage at 17:15.
- `ambient-035-svang-20261218-01` on the rebuilt `a1b4a24` binary.
  Day 1 shows the stop at 17:50:10 and 17:59:24. At 18:02:35–18:08:57
  the horse turns first, the shafts pivot and the bed follows. The views
  at 18:10:11 and 18:11:31 show the team straight again with Clement.

The return lies in deep shade. Day 2's `team` and `chewing` show spokes,
harness and hooves most clearly. No pedestrian passed in the Seven Lofts
stills. The route test checked the west footpath past both parked teams.
The wheel check starts after 8 m on entry at the Wool Gate because its
open throat extends beyond the walk grid.
