Status: Code and seven focused tests ready (2026-12-18). Shared build, test run and visual verification pending.

# 28. Averil’s twenty loaves, going down

*The market sells something* · S · [Article n28](../index.html#n28) · [Sketch](../sketches/028.webp)

Show Averil Quern’s real bread stock on her Wickmarket board. Stack up to
twenty brown loaves in a pyramid and expose the planks as the stack shrinks.
A sale or a loaf eaten by Averil should remove exactly that much bread.
Make sure there is stock for the first morning.

Check the board at Dayspring, High Wick and the Waning against the actual
loaf count. Watch a sale at the head of the bread line and check an empty
board and the next replenishment.

## What belongs to Averil

* The 45 stands in #27 already have their own goods. Use a separate low
  trestle at the simulation's Wickmarket bread pitch, the point where a
  sale sounds. On the shipped map that is X −13.875, Z 249.875. The keeper
  stands 0.75 m toward −X and the first buyer 0.75 m toward +X. Run the
  planks along Z, leave both positions and both sideways exits clear, and
  keep the baked walking surface and the #30 queue untouched.
* Give the trestle splayed legs, pale worked planks and traces of flour.
  Stack brown, round-shouldered loaves with three slashes in the crust.
  Start with four by three, then three by two, then two on top. Take from
  the top first. Leave gaps across the base as in the sketch, with the
  last loaf near the front. No loaf moves or floats when its neighbour goes.
* Use the named pitch and its actual vendor. During Dayspring, High Wick
  and the Waning show one loaf per unit of Averil Quern's plain bread
  stock, up to the twenty places on the board. Read the held stacks from
  the world mirror. A sale, a meal, exhaustion, a new stack and loading
  another city all follow the same count. Never count flour, a promised
  batch, another seller's stock or a buyer's meal. Leave the planks
  visible at zero. Avoid a second copy of the stock in her idle hand.
* Give the shipped Averil (`davqn`) one stack of twenty on her starting
  sheet. The sheet and its item are composed once for a fresh city. A
  global `historical_stock` row would also top up the independent worlds
  in #30, which supply their own three or eight loaves. Keep those worlds
  independent. No extra flour, sparks, daily restock, festival rule, save
  migration or change to #26. The normal recipe takes one sack for five
  loaves only when a whole batch fits under the target of twenty.

## Keeping the mill supplied

The proposed display assumes that baking already replenishes the board.
In both two-day traces, before and after the cart changes, Bertran bought
grain but went home late. Hunger can take priority over work. He walked
through the mill on Highmarket and missed it altogether on Fourth. His
brief pass opened the counter long enough for Averil to set out, but
neither day produced flour.

Give Bertran the ordinary day worker's High Wick meal at home. He still
trades at Seven Lofts from Dayspring and works at the Wool Gate from the
Waning. The meal shortens his time at Seven Lofts, so check the grain
purchase as well as the mill. Use the normal hearth refill.
Keep the prices, work times, hunger rules and all other routes unchanged.

## Verification

* Walk the grain and bread trades from one morning to the next on the
  committed routes. Check a paid grain purchase, a completed mill job,
  a paid flour purchase, a completed bake and the next morning's sale.
  Repeat with the whole city over two days in the ordinary simulator.
* Use the shipped seed, nav and trading rules. Check the first twenty,
  position and direction of service, a purchase for two sparks, Averil's
  own meal and a bare board. Check that a checkpoint preserves depletion
  and that only a finished ordinary bake replenishes it. Check the
  rendered slots at each count, including repeated counts, and that
  remaining loaves have support. Run #30's existing bread line tests
  and all eight oven and sound tests for #26 in the same capped workspace job.
* Use the shared debug binary with an unmapped, muted, offline drive,
  private data and no save actions. Discard a warm-up image on each run.
  Inspect a fresh town's twenty before staging any buyers. For the sale
  run move Averil to the keeper's spot and bring hungry customers close
  enough to buy. Leave the starting bread untouched in both runs.
* Compare identical viewpoints across a two-spark sale. Check the queue
  in profile and the bare planks from above. Match each capture's virtual
  time and office to the `bread_board` debug records of held and visible
  units. Check Dayspring, High Wick and the Waning. With four sacks for
  sale at Bertran's counter as in #26, follow the empty board through the
  ordinary night bake to the next Dayspring.
* The simulation tests use in-memory checkpoints and cross seven mornings,
  including both market days and Bellday, with no free replacement stock.
  Use the `city::bread_board::tests` filter alongside `bread_line_tests`,
  `city::oven::tests`, `city::market_stalls::tests` and `smart_actors::hands::tests`.
