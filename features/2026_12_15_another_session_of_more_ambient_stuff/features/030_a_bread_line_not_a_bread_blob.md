Status: In progress (2026-12-18). Code and focused tests ready. Shared build, test run and visual verification pending.

# 30. A bread line, not a bread blob

*The market sells something* · S · [Article n30](../index.html#n30) · [Sketch](../sketches/030.webp)

Give each buyer at Averil Quern’s Wickmarket board a walkable place about
0.9 m behind the next. Face them toward the bread, let the last buyer stand
a little aside and keep Averil at the board. Advance the line as each buyer
is served, preserving queue order and the four-second service cadence.

## Behaviour

- The existing Wickmarket bread pitch is the centre of the board. The
  shipped square node plus (3.5, 1.5) gives X −13.875, Z 249.875. Keep
  Averil on the seller's side during her open trading leg, even between
  sales. Let other duties, weather closures and the Lamplight return to
  the oven take their usual precedence. No trade from across the square.
- Pick a straight run of clear ground from the pitch at seed, using the
  baked walking surface with collision clearance. Check the steps between
  places, the offset tail and the way off the front. Aim north (+X), away
  from the other pitches. Derive the same places after restoring a game.
- The keeper and first buyer stand 0.75 m either side of the pitch. Each
  place behind the first adds 0.90 m. In a line of two or more the last
  customer steps 0.38 m east (−Z). When another person joins, the old
  tail steps back in. Everyone at rest looks at the pitch, including the keeper.
  The host must see the final turn even when no further step follows it.
- The existing FIFO determines the positions. Join at the back on arrival,
  walk to the new place after each sale or cancellation and step clear of
  the next buyer to eat. Preserve the four-second sales clock, the actual
  coin and loaf exchange, refusal and meal rules. The four seconds include
  the step to the front. Delay the exchange if the buyer has yet to reach
  the board. Let departing buyers walk 1.5 m clear of the line, choosing
  the less crowded side since the five-second meals can overlap.
- No extra shoppers, starting stock or new geometry in the shipped city.
  Leave the other trades, wells, baking, stock plan, other routes and
  collision map alone. Stalls belong to #27 and the visible loaves to #28.

## Verification plan

- Run the simulation tests filtered by `round::tests::bread_line_tests`.
  Exercise the real map and movement ticks with the player nearby. Check
  arrival order, spacing and yaw for five buyers, the offset changing hands,
  sale times, wallets, remaining stock, the space left by an eater and the
  steps after a cancellation. Cover simultaneous arrivals, a changed
  destination, an absent seller, the end of trade and a blocked path.
  Verify that the final facing reaches the movement channel and that
  restoring a checkpoint preserves the queue and sale in progress.
- In the shared debug build use a private, read-only seed overlay for the
  first morning. Averil normally starts far from the pitch with no loaves.
  Give her 20 loaves and start eight hungry workers nearby, leaving the choice to
  buy, walks, queue and sales to the simulation. Use an unmapped, silent
  fake-backend drive with a discarded warm-up. Compare the four Dayspring
  side views before and after a sale, then inspect the two elevated views
  for the tail and the High Wick views for the vendor and buyers' orientation.
  Check each capture's clock, resolution, brightness and pixel signature.
