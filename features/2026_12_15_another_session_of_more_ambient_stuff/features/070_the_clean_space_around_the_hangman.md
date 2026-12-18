Status: In progress (2026-12-18). Evening round, crowd response, ale and tests written. Awaiting the shared build, simulation and visual check.

# 70. The clean space around the hangman

*Small dramas, no quests* · S · [Article n70](../index.html#n70) · [Sketch](../sketches/070.webp)

At Lamplight, give Gile of Harne a pot of ale among the crowd outside
the Bell and Ladle on the Bellstand. Let the other townsfolk leave
three metres clear around him, even when he moves.

The player can step into the gap. Send Gile home to Bellfoot Passage
after Lamplight.

## One evening at the Bell and Ladle

Only Gile of Harne (`hgiha`) has this round. Keep the day worker's
morning, dinner at home, afternoon and Bellday prayers. Leave Gile Pike
(`a2gpk`) and the other trades alone. The High Wick leg can later take
the market-day exception in #71 independently of the evening.

At 18:00 Gile makes for Renna Tapster's end of the Bellstand. Walk
there from his actual position. Two places a few steps apart on the
paving outside the hearth-room let him shift his weight and walk on
every quarter hour. Keep the counter and its queue clear of both.
Give him a handled pot with ale in his left hand during this visit,
including the short walk. Like supper at the hearth, this is local
hospitality. Leave the stock, purses, deliveries and deliberate
right-hand offers alone.

At 21:00 put the pot down, release the crowd and let curfew take him
to the lodging under the tower stair. Stay through the Watch. His
baked household door is by the River Gate, over a kilometre away on
the street graph. Keep it for daytime meals and household business.
An explicit sleep leg at Bellfoot Passage must survive the curfew
rule that ordinarily sends a housed walker to that door.

## The space people leave

Centre the three metres on Gile's actual feet at the tavern. No
painted circle, invisible wall or player collision. Check both the
social pull towards a friend and the random wander, including the
actual end of a walk once routed. When he steps towards a stander or
across a destination already chosen, let the neighbour take a new
walkable spot promptly, even between ordinary decisions. Walk each
step over the checked paving. Never move a body by rewriting its
position. Leave conversations, custody, explicit trips, shelter,
food, water, work and supply errands in charge of their walkers.

## Checks for review

- Check the named route across the week, the two kinds of optional
  target, a walker already committed to a spot, a stander within
  three metres, a player beside him and a change of office.
- Start the complete town at High Wick on Fifth. Gile starts hungry
  by the River Gate. Let him eat at his door before he leaves in the
  Waning. Use the shipped case, nav, needs, nine ordinary well keepers
  and working counters. Follow the walk across town, measure real
  neighbours and the moving gap, reload during the visit and follow
  the return into the passage.
- Check the actual hand rig and the removal of the pot. Use private
  checkpoints of the full walk for a silent hidden inspection of
  the crowd before and after a shift, the pot from inside the gap,
  and the passage after curfew. Verify each capture's clock.

The early simulation filter is `hangman::` in the `checkpoints`
integration tests. The full walk checks the chosen and routed ends
of live wanders at each poll. Both crowd views require six neighbours
within eleven metres, at least four posted at the Bellstand, and
three metres clear. Set `CATHEDRAL_70_EVIDENCE_DIR` to a private
temporary directory to export `first`, `shifted`, `returning` and
`home` from that walk. The test writes nothing by default.

The wider `hangman` filter also covers redrawing a random destination,
a street junction inside the gap and the left-hand grip. Run the
round content and hand catalogue checks alongside it.
