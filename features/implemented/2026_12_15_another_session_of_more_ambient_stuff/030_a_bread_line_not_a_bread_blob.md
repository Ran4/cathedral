Status: Implemented and verified (2026-12-18)

# 30. A bread line, not a bread blob

*The market sells something* · S · Simulation · [Article n30](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n30) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/030.webp)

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

## Result

In `3d6236f` the bread FIFO assigns walkable places on the existing map.
The host receives the final turn and stop even without another step.

- The 40% worker built the game in `ambient-021-026-027-030-20261218-01`.
  The workspace had 2,218 passes, 0 failures and 44 ignored tests. All 79
  required tests passed, including all seven `round::tests::bread_line_tests`.
  Five buyers on the real map advanced in order with four seconds between
  sales. Tests covered spacing, facing, wallets, stock, exits, cancellations,
  blocked steps, an absent seller, a late buyer and restoring a sale.
- The first drive failed its clock check after warm-up delayed the first
  capture to 14:34. In `ambient-021-026-030-20261218-02` the same debug
  binary ran with a longer morning. I checked the on-screen clocks in all
  eight distinct 1920×1080 captures.
- At Dayspring 08:47 and 08:54 six buyers faced Averil in single file.
  At 09:00 the red-haired buyer had stepped aside and the next five had
  advanced one place. They held those places at 09:08. The overhead views
  at 09:11 and 09:23 show four then three buyers, Ede Kett slightly aside
  at the back and a served buyer carrying a loaf clear of the line.
- At High Wick 14:13 Ede stood opposite Averil. By 14:54 Ede was walking
  away and Averil still faced the pitch.

The hidden, silent run with the fake backend placed Averil at the pitch
with 20 loaves and eleven hungry people nearby in a private seed. The sim
decided who bought. Averil normally starts elsewhere with no loaves.
Held loaves appear as yellow blocks. The stock display belongs to #28.
