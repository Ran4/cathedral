Status: Implemented and verified (2026-12-19)

# 100. Room for one more under the awning

*The city notices you* · S · [Article n100](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n100) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/100.webp)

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
0.06–0.38 s after entry, through the same local tracking used at
the Ox. There is no dependency on #93.

In the first pictures faces disappeared in the canvas shadow. The sheet
still casts that shadow. A downward light models reflected daylight near
the open edge. It follows sky brightness, reaches 4.45 m and fades in at
06:00–07:00 and out at 17:00–18:00. Global lighting, exposure, weather
and other roofs are unchanged. Only the overview camera moved to clear
a street lamp.

## Verification on 2026-12-19

Job `ambient-100-markis-20261219-02` passed all nine `awning` tests
and 56 related checks with three in common. These covered market
geometry, rain cover, the board and line, idle arms, weather reactions,
#9, #34 and #99. Only the separate 42-person mill test for #28 missed
its 18:00 deadline, giving the job exit code 1.

### Full Highmarket

`the_shipped_highmarket_walks_in_under_real_rain_and_trades_again`
ran from 07:00 to Lamplight on day 2 with 520 characters, 514 on
rounds, all nine regular well keepers and the shipped player start.
Weather followed seed 7553. At most four people waited under the bread
awning and ten under the Bellfoot roof.

At 11:04:49 precipitation was 0.903. The test found a walkable approach
to Idonea Pell, Sibbe Vell, Osanne Skell and Tobin Kett. Averil Quern
kept the counter. Idonea sold pies before and after the rain and put
the basket away while sheltering. The test used the city solids and
WALK controller to check both curls, planted feet, four head turns,
release and exit. With `CATHEDRAL_100_EVIDENCE_DIR` set, the next
ordinary poll at 11:04:59 supplied the private checkpoint.

### Picture review

Both hidden, silent runs used the same debug build, checkpoint and
natural downpour at 1×. Manual review covered nine Wickmarket frames
and seven from the Bellfoot trip at 1920×1080 after discarding both
warm-ups. Times come from the game clock at capture.

| Highmarket | Wickmarket |
| --- | --- |
| 11:06:56 and 11:07:39 | The overview shows the sheet and open approach. In the flight reference Idonea's hands rest together. |
| 11:08:16 and 11:08:28 | In WALK at (−8.20, 249), Idonea looks over and beckons from 5.96 m. Her wrist rises from 41 cm below the neck to 2 cm and then 4 cm above it. |
| 11:09:16 and 11:09:59 | The hand rests again. WALK registers entry at x = −10.94. The player stops at −11.93, 1.13 m inside the hem. |
| 11:10:16 | All four heads track the player. Idonea, Osanne and Sibbe are visible. Averil obscures Tobin, whose turn is recorded at his head joint. |
| 11:11:19 and 11:12:04 | All four gaze weights return to zero. Idonea turns from −48° to −76°. Walking back into the rain draws no second gesture. |

Compared with the first build, the median grey value on Idonea's
face in the curl frame rose from 8 to 33 and on the palm from 8 to
26 on a 0–255 scale. The distant facade stayed at 103. From inside,
the median on her face rose from 4 to 26. The back row remains dim.

### Bellfoot Passage

In WALK the player went from open rain at 11:07:21 through the rain
grid's dry strip at 11:08:03 (z = −161.53) and under the lintel at
11:08:50 (−166.06), then back out at 11:09:53. Nobody beckoned or
turned to greet them. The available guests under the roof faced inwards.
Corin Sedge faced out from x = 32.06, within the social shelter but
beyond the west wall at 35.15.

The camera jumped between addresses without a reload. Each observation
was in WALK. Idonea beckoned at 11:11:00. Returning to Bellfoot at
11:12:38 and to the pitch at 11:13:51 drew no further invitation.

The positive Bellfoot case belongs to
`the_two_real_roofs_share_one_invitation_until_a_dry_spell`. It uses
controlled rain and two facing guests on the real cover map. It checks
the 0.22 threshold, the shared limit across both places, a dry break
and a fresh invitation and two glances under the lintel. The real
shower supplied only the negative case there.
