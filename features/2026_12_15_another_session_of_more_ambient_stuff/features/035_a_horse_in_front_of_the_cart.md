Status: Code and tests ready (2026-12-18). Shared build, offline run and visual verification pending.

# 35. A horse in front of the cart

*Animals and green things* · S · [Article n35](../index.html#n35) · [Sketch](../sketches/035.webp)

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

## Pending checks

- Run the `supply_chain_host_tests` integration target, filtering on
  `road_cart_` and `committed_default_enters_brede`. The real-route test
  keeps the player and both crews from the shipped cast and walks the
  committed city at 20 Hz. It covers both gates to Seven Lofts (days 1
  and 2), the Draper's Reach, Lowmarket at the Tallage (day 5), and the
  return through each gate. Check the printed arrival times and positions.
- Check the wheel mesh and roll, planted beats, hitch in a tight turn,
  cargo replacement, a halt with chewing, a discontinuity and retirement.
- In the hidden game with the full cast, compare two moving frames at the
  Wool Gate after 07:00, the turn and a side view with Colin. At Seven
  Lofts check the stationary wheels, jaw and passing traffic before 15:00.
  Repeat the travel and rest comparison on Lowmarket. Confirm the day and
  time recorded with each frame. File after the integrated checks.
