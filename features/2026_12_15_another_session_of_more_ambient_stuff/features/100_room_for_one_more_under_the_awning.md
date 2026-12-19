Status: Code ready (2026-12-19). Shared build, tests and picture review pending.

# 100. Room for one more under the awning

*The city notices you* · S · [Article n100](../index.html#n100) · [Sketch](../sketches/100.webp)

In steady rain, have one idle person under the Wickmarket bread awning
beckon the exposed player in once per shower. When the player steps
under cover, the people sheltering there glance over and then turn back
to the rain. The same courtesy can happen in Bellfoot Passage.

## What stands there

At `a22cfd7` the two places in the article are over 420 m apart.
The bread shelter is centred at (−14, 250), over Averil Quern's pitch
at (−13.875, 249.875). Bellfoot has its own stone porch at the foot of
the Bellstand stair, by node 562 at (35.875, −167.125). Keep both in
place. A wordless invitation belongs to the player across both places.

The round already sends up to five people to the bread shelter. The
rain grid puts its canvas west of the pitch and misses the east edge.
None of the twelve Wickmarket stall roofs reaches it. Averil's board
has legs, planks, flour and loaves but no cloth. Put up a local sheet
over the actual 6.4 × 4.8 m shelter. Keep the queue, the handover,
the return walks, the bread and a place for a visitor clear. At
Bellfoot count only people under the porch itself, inside the walls.
The social shelter extends several metres out into the square.

## The invitation

- During Dayspring, High Wick and Waning use the town's precipitation
  reading, starting at 0.22. Require a player on foot in the open.
  Check real cover at eye height. A player already dry, in flight,
  behind a wall or behind the people leaves the opportunity unused.
- Find company under one roof. At least two people must have arrived
  and stopped to shelter. No passing shoppers, buyers waiting in line,
  people in custody or people still on their way. Choose the closest
  available person within 12 m who roughly faces the player and has
  a clear view. Break ties consistently. Keep their feet planted.
- Let the inviter look at the player, unfold their arms, curl the
  hand towards them and settle. Keep the ordinary gesture, speech,
  offer, custody and occupied-hand priorities. Respect the scratch
  and pinch in #9, Idonea's basket and linen in #34 and the drinkers
  in #99. Use the existing head aim, tracking and release. No general
  reaction to approaching strangers, dialogue or changes to the round.
- On the first step into the invited shelter, let the waiting group
  look over at slightly different times. Track the moving player
  briefly, then release the heads to look out again. Crossing into
  another roof does not count. A retreat, return, change of office
  or brief easing of rain cannot buy another invitation. A dry spell
  ends the shower. A world load starts a fresh presentation.

## Acceptance

Check the edges of the sheet, the board and line, a clear WALK approach
and the covered part of Bellfoot. Exercise distance, facing, visibility,
company, both roofs, interruptions, a second shower and the actual
articulated hand and heads. Check the return to rest.

Start the installed case at 07:00 on Highmarket, day 2, with the normal
player spawn, full cast and all nine ordinary well keepers. Follow the
real weather and shelter claims through the market day. Check Idonea's
trade on either side of the rain. Use a private instant from that walk
for the hidden, silent shared debug build. Discard a warm-up. Inspect
the approach, beckon, step into the dry, shared glance and release
against the recorded clock, weather and joints. Separate any controlled
rain probes from observations of the natural shower.

## What changed

The two addresses, the round, the five places at the bread pitch and
the eighteen at Bellfoot stay where they were. A new ochre sheet spans
the bread pitch. The shared stall mesh supplies its sag and hem. Four
slender corner poles leave the board and both long sides open. The
rain and listener sample follows that sheet out to x = −10.8, including
the 1.2 m strip the old grid missed. The poles are scenery. There is
no new stall collider or change to the walkable surface.

The host reads the live shelter claims, resident reservations and
settled bodies. An unobstructed neighbour facing within 60° has the
first chance, nearest first. One latch covers both addresses until
precipitation reaches zero. The head leads the hand by 0.28 s. The
existing 1.5 s Beckon rhythm curls up above the board, leaving the
deliberate gesture slot free. Enter mid-curl and the hand lowers over
0.20 s. The heads follow the moving eye for 1.95 s each, starting
0.06–0.38 s apart from entry, through the same local tracking used at
the Ox. There is no dependency on #93.

## Checks prepared

- The `awning` filter covers the sheet, clearance, line of sight,
  occupied hands, the partial curl and both roofs. The threshold
  and second-shower checks use controlled samples only.
- `the_shipped_highmarket_walks_in_under_real_rain_and_trades_again`
  follows the installed day from 07:00 to Lamplight on weather seed
  7553. It checks the stalls and wells, Idonea's break and return,
  and records the peak number waiting under each real roof. Between
  polls the camera chooses a free path from the actual group and uses
  the ordinary fixed-step WALK controller and built city solids. Check
  the raised wrist, two curls, planted feet, at least two turned heads,
  their release and the return to the open.
- With `CATHEDRAL_100_EVIDENCE_DIR` set to a private temporary directory,
  the same run exports a Wickmarket instant and, if a second group can
  see the player through the mouth of Bellfoot, a separate Bellfoot
  instant. Each view starts in flight for a neutral reference. Walk
  forward into shelter and back out without changing the weather.
  Inspect the bread, sight lines, posture, hands and faces in the
  actual frames. Record the observed clock times and both groups here
  after the integrated run.
