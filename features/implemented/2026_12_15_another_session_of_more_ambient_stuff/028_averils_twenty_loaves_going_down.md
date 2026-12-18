Status: Implemented and verified (2026-12-18)

# 28. Averil’s twenty loaves, going down

*The market sells something* · S · Animation · [Article n28](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n28) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/028.webp)

Show Averil Quern’s real bread stock on her Wickmarket board. Stack up to
twenty brown loaves in a pyramid and expose the planks as the stack shrinks.
A sale or a loaf eaten by Averil should remove exactly that much bread.
Make sure there is stock for the first morning.

Check the board at Dayspring, High Wick and the Waning against the actual
loaf count. Watch a sale at the head of the bread line and check an empty
board and the next replenishment.

## The board and the bread

The 45 stands in #27 keep their own goods. Averil’s splayed trestle has
four planks with flour marks and a stack of three layers, 12 + 6 + 2.
Each upper loaf rests on four others. The upper layers sell first, then
gaps open across the base. The remaining loaves stay in place.

During Dayspring, High Wick and the Waning, count the plain loaves held
by the actual vendor of the Wickmarket bread stall, Averil (`davqn`).
Read all matching stacks in `WorldMirror` and show up to 20 loaves. The
wood remains at zero. A new item id or a loaded world with the same
revision still updates the board. The idle hand omits bread on display.

A fresh city gives Averil one stack of 20 on her own sheet. The suggested
`historical_stock` entry would also change #30’s independent test towns
with their own three or eight loaves. The starting stack enters once.
There is no save migration, extra flour, free daily refill or festival
exception. The usual bake takes one sack for five loaves when the whole
batch fits under the target of 20.

## Keeping the mill supplied

The original two-day trace for #26 and `ambient-028-035-trace-20261218-01`
both showed Bertran buying grain but producing no flour. Hunger took him
home late. He crossed the mill radius on Highmarket without stopping.
Averil set out but lost the seller. He missed the mill entirely on Fourth.

To keep the ordinary bakery working, Bertran now takes the day worker’s
High Wick meal at home. He still trades at Seven Lofts from Dayspring
and works at the Wool Gate from the Waning. His trading window is shorter.
Other schedules, prices, hunger, production and restock rules are unchanged.

`ambient-028-ordinarie-20261218-01` rebuilt the simulator on `f0a41b4`.
It followed the full city in clear weather at 3,600 seconds per day,
from day 2 at 07:00 to day 4 at 07:00, without staged goods. The repeat
on `a1b4a24` in `ambient-028-035-043-20261218-02` included #35’s revised
cart turns and crew pace. All 192 stock readings, 40 trades in this chain
and 24 mill and oven events matched.

| Day | Grain sold by Brede to Betriss | Grain bought by Bertran | Flour milled | Flour bought by Averil | Loaves sold that morning | Loaves baked that night |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2, Highmarket | 4 | 3 | 3 | 3 | 20 | 15 |
| 3, Fourth | 3 | 1 | 6 | 4 | 13 | 20 |

Bertran stopped at the mill around 16:51 each day. The second milling job
paused at Lamplight and finished the following afternoon. Averil paid
15 then 20 sparks for flour. Each finished bake consumed one sack and
made five loaves. On each night two loaves left her stock before opening
without a sale, consistent with her own meals. The next two mornings
opened with 13 and 18. The first 20 sales earned 40 sparks and the next
13 earned 26.

## From the stall to a buyer’s hand

The former hand prop made the bread a yellow block during a sale. The
board, handover and buyer’s palm now use the same scored loaf. The old
grip and carried dimensions of 27 × 13.5 × 18 cm before body scaling
are preserved. The regression test follows one loaf through four frames
of flight and two in the left hand, checking its geometry, colours,
attachment and identity. No other prop changed.

## Verification before moving the trestle

* `ambient-028-035-036-043-20261218-01` on `f0a41b4` passed both bread
  drives. A normal start showed 20 at 07:14. The other drive brought
  27 hungry buyers to the line and put four sacks on Bertran’s counter.
  At High Wick the same view at 12:17, 12:18 and 12:19 showed 12, 11 and
  10 loaves as the till rose from 40 to 42 to 44 sparks. The last loaf
  at 13:52 sold by 13:57. Both views at 16:04 showed bare planks.
  Four ordinary bakes consumed the four sacks overnight. The next
  Dayspring at 08:15 showed 18 after two single loaves left stock.
* The reduced supply test initially missed the flour purchase. Eight
  missing well keepers and one missing grain counter changed who bought
  the last loaf. Bertran detoured to the bread line. The corrected test
  keeps both carts and all nine well keepers among 42 actors on normal
  routes. It checks delivery, grain purchase, milling, flour purchase,
  an empty board, baking and a paid sale the following morning.
* The full workspace on `a1b4a24` passed 2,241 tests across 38 suites,
  with 44 ignored. The seven board tests at this point covered all 21
  stock levels, support, ownership, a paid purchase, Averil’s meal and
  the supply chain. Restoring checkpoints with 18 and zero loaves
  preserved both counts. No bread appeared across seven mornings,
  including Lowmarket, Bellday and Highmarket.
* The repeat sale drive on `a1b4a24` caught the loaf 202 ms into a sale
  at 12:24 in `palm09` and in the buyer’s hand in `palm10`. In `exit05`
  at 12:27 the three cuts stand out against the tunic. Five loaves
  remain and the till holds 54 sparks. The old transfer frames had
  1,014 to 4,010 bright yellow pixels in a central crop. Each new
  transfer frame had six. The 31 carrying frames had at most 42.

## Keeping the return walk open

The handover and sale sound stay at X −13.875, Z 249.875. Averil stands
0.75 m toward −X and the first buyer 0.75 m toward +X. Buyers sometimes
double back through that gap after stepping out of the line. In
`ambient-028-bordspassager-20261218-01`, 16 people walked through the
original footprint in 18 passes on the first morning. Over two days
43 people crossed it. A separate 20 Hz morning trace recorded 23.

The visual trestle now sits at X −14.475, Z 251.575, turned 50° about Y.
Its nearest edge is 1.05 m from Averil and 0.68 m from the nearer exit
path. Neither #30’s queue nor the walking map changed. Projecting the
same traces onto the final footprint in `ambient-028-bordslage-20261218-02`
found no centreline crossings. The closest approach was 14 cm. Three
people passed within 35 cm, so an arm or body can still brush a corner.
This visual prop does not divert future walkers. A regression test
checks the first buyer’s return path and the three closest walkers.

## Verification beside the pitch

`ambient-028-bordsida-20261218-01` on `84d1f42` passed all 41 focused
tests, including eight for the board, seven for the bread line, eight
for the oven and its sounds, four for market stalls and fourteen for
hands. The worker rebuilt the game from that same revision.

* On a normal start the 07:15 views showed a full pyramid before
  Averil arrived. The first six sales reduced 20 loaves to 14 and
  raised her till from 24 to 36 sparks by 08:06. In `b` at 08:00 a
  buyer carries the scored loaf beside the board. The 08:05 view from
  above shows the space between the board and the head of the line.
* High Wick used the same private sheets for Averil and the 27 buyers
  as the earlier handover drive, with no change to the starting stock.
  The side view in `line3` at 12:16 shows a buyer returning between
  Averil and the queue clear of the board. In the fixed view at 12:19
  (`e` and `f`) stock fell from 11 to 10 and the till rose from 42 to
  44 sparks. In `path2` at 12:20 the next buyer walked away carrying
  a loaf. At 12:22 eight loaves were visible on the planks.
* Both private drives ran offline, hidden and muted at 1×. I checked
  all 12 morning and 25 High Wick frames against their clocks and
  `bread_board` records. All 37 were distinct at 1920 × 1080 after
  discarding the two warm-ups. Both save directories stayed empty.
