Status: Implemented and verified (2026-12-19)

# 5. The eight who sit all day

*People stop being mannequins* · M · Animation · [Article n5](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n5) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/005.webp)

Give the eight seated workers a place to sit at their work. Let Gile of
Brede write across his knees by the Tally Bridge, Ewart Crake carve with
one leg outstretched in Coswald’s Yard and Tib tend her rushlights at the
Needle. Keep the outdoor workers at their pitches through the working day.

## Workplaces and hours

The first five workers below have outdoor posts from Dayspring at
07:00 through High Wick and Waning. The other three work beside the
oven or inside the Lanthorn. The Needle's place node is the pinch,
the Lanthorn's is a side wall and the choir is still closed beyond
the walkable nave runner. Each post has its own point and facing.

`round::seated` checks the current leg, arrival within 0.12 m,
stopped feet and the last turn. An older save keeps its route. Even
at the new stool position, a leg for the old workplace cannot trigger
the pose. No new save fields are needed. Real
errands, meals, shelter, orders, procession and custody take priority.
The stool goes away at Lamplight, 18:00. Kindling, evening rounds,
Bellday prayers and the Night Office keep their usual rules.

| Worker | Where and when | Readable work |
| --- | --- | --- |
| Gile of Brede, `fg4br` | Foot of the Tally Bridge, with the case exception below | A writing board on both knees, paper, ink and a moving quill |
| Ewart Crake, `b5ewk` | Beside the tracing floor and limestone in Coswald's Yard, including noon | A carved stone, tool strokes and the straight right leg |
| Tib, `dtib0` | Just off the Wickmarket mouth of the Needle at (−53.875, 218.375), clear of the pedestrian route | Rushlights in threes and candle ends on her board |
| Cobb Hawser, `g6cbb` | Tanners' Slip, away from the Cut ropewalk | A coil with a loose strand to pick |
| Gile Pike, `a2gpk` | The church end of the Gradine, clear of the file and the staffed badge stall. Keep his Bellday visit to the Lanthorn with Dunstan (#75) | A tray of lead badges |
| Ansel Quern, `danqn` | Beside the half-door at node 3497 on `omb_i0363`. Leave room for Averil and the oven (#26), including deliveries. Keep his work at home and the door exclusion (#11) | A baker's peel and dough |
| Betriss Marle, `em3rl` | On the crossing side of the open nave, outside the four mothers' turns (#66). She is the seamstress, distinct from Betriss Dunn, `p0037` | Coloured stitching in linen and a drawing hand |
| Hamel Crake, `a3crk` | At the open end towards the quire in the Lanthorn. On Fourth and Seventh yield the whole Waning to his duty at the west doors (#67) | A raised right foot and counted wax stubs |

### The writer's two addresses

The shipped case posts Gile on legs 1, 2 and 4 of his bedless day
worker's round. Its writer's station at (−171, 27) is about 63 m from
the bridge node. The notary's cry is audible there and the lower beam
is visible. The account, his counterfoil and the player's ability to
find and borrow it all depend on the post. Gile sits and writes there
for as long as his round bears the assignment. In a full town without
that assignment his own day's work takes him to the bridge. Neither
the case nor its tests changed.

With *An Alibi in Stone*, go past the Tallage toll-house and take
the lane by the salt cellar into the court behind the pawnshop.
From Averil Tarn at the lower beam, look four metres north-east
towards the wooden writing desk. Ask the old man in front of it about
the cry and Odo's counterfoil. Without that posting, follow the Cut
to the Tally Bridge. Look under the upper passage at the edge facing
the Tallage, towards the toll-house (−205.875, 67.625). In both towns,
try High Wick on a working day. He goes to prayer on Bellday.

### Food and water on the working day

Gile of Brede, Tib and Cobb already had no home hearth. None lost a
scheduled meal. They can still eat what they hold or buy a portion
when a staffed stall within reach has food they can afford. Moving a
pitch can change which vendors are near enough, and stock and staffing
vary. In both Highmarket runs 06 and 07, Cobb bought and ate stew
and all three had zero satiety at 17:57:37. Tib's purse was unchanged
in 06. There was no evidence of a lost purchase for her at the former
yard. Their food rules are unchanged.

Marle still draws a trade vessel and carries it back through the
west doors. The staffed well choice counts the walk both ways and
the chalk tally. Only while sewing at her nave post can she defer a
routine top-up. She reserves the outward walk with 15% to spare, a
short queue, her own draw, the next decision and polling time. The
straight nave approach and cached street distances keep route searches
out of the decision loop. The ordinary rule applies when the clock is
fast, the route is uncertain, the reserve is low or dinner would fall
due before the draw. Household priority, thirst decay, urgent draws
and deliveries are unchanged.

Marle and Pike can finish dinner at their own hearths on these work
legs. Marle follows the bend to the door even though she briefly
passes through the hearth radius earlier. Both eat at the usual rate
only while inside that radius. A pressing draw or a new destination
can still interrupt them.

## Getting down and up

Keep the stool on the paving, its seat about 0.45 m high. Lower the
pelvis until the clothed seat meets it. Bring the thighs forward,
bend the knees and keep soles on the ground. Fold the garment clear
of the timber. Make the hands follow the work and let the shoulders
breathe. Respect the ground on the nave runner. Lower the name,
speech and focus with the seated silhouette.

`body::seated` takes over from #4 at the worker's own place. The
worker settles over 0.82 s. A load, reach, gesture requiring a hand
or departure releases the work. On rising, the stool stays planted
and the body stands within 0.56 s, sooner if already moving. The
ankles return to #7's gait and the empty hands to #4 at the next
standing rest. Ewart's right knee, Ansel's left knee, Pike's left
hip and Cobb's wooden right lower leg use the same joints throughout.

On the current rig the pelvis pivot is 0.91 m high and the clothed
seat reaches 0.125 m below it. The pivot drops 0.35 m and slides
0.18 m back. This gives 15 mm of compression on the 0.45 m stool.
Apply the 0.105 m lift of the tracing floor and the 0.05 m lift of
the nave runner to the whole assembly. The simulation keeps its
original walk plane. Use Cobb's existing shin pivot all the way down
to the tip of #7's peg.

## Acceptance

- Check the real day 2 opening with the case, all 520 characters,
  514 enrolled, the nine regular well keepers, food stalls, needs,
  navigation and clear weather. Follow walks from spawn, the work
  locations and the end of the shift. Check the bridge in a second
  full city, the weekly exceptions, a changed assignment and a restore.
- Run the actual Bevy body and hand systems. Measure support, feet,
  hands and tools on the eight rigs, including the writer's real
  document. Check release, walking, the return of idle arms, distance
  changes and the absence of the kit on other townspeople.
- In the shared hidden debug build use private checkpoints from those
  walks. Discard a warm-up. Inspect a side and writing view of Gile,
  Ewart's knee and carving, Tib's board and the two approaches in
  the church. Check the oven and a departure. Record each clock and
  reject dark, repeated or mistimed frames. All execution belongs to
  the shared `cathedral-alibi-build` job. No player saves or live backend.

The `seated::` test filter covers the weekly calendar, the two full
towns and the articulated rigs. For review, the walk test can export
the first frame of each continuous six-second stop and the last
seconds before Lamplight to a new private directory under
`CATHEDRAL_5_EVIDENCE_DIR`. The hidden drive loads those checkpoints
for twelve views. Check the original `the_case_posts_stand_where_they_must`
and `everyone_the_case_posts_works_from_a_spot_of_their_own` alongside them.

## What happened on Highmarket

`ambient-005-007-sim-20261219-07` on `a45af5b` passed 119/119 tests
and exported ten private checkpoints. The first stop and total seated
minutes below come from the full day 2 opening at 1×, 07:00–18:00.
The bridge row comes from the separate full town without the posting.
The last column records the actual game clock in the reviewed images.

| Worker | First seated | Minutes | Picture and visible detail |
| --- | --- | ---: | --- |
| Gile of Brede, posted | 08:57:17 | 542.7 | 08:59:17 stool at the desk, 09:00:01 separate counterfoil under his left hand beside the ruled letter and ink |
| Gile without the post | 08:31:42 | — | 08:33:50 one sheet and a quill at the bridge, no case paper |
| Ewart | 07:38:53 | 366.7 | 07:40:57 straight right leg, mallet and a rosette in the limestone |
| Tib | 07:18:05 | 641.9 | 07:20:02 tied threes and candle ends |
| Cobb | 10:30:53 | 449.1 | 10:32:58 loose tow, one shoe and one wooden leg on the paving |
| Pike | 08:50:15 | 306.6 | 08:52:24 rows of badges on blue cloth, left foot forward |
| Ansel | 07:54:44 | 605.3 | 07:56:47 two pieces of dough on the peel, clear threshold |
| Marle | 08:08:10 | 241.0 | 08:10:11 red cross-stitch on the folded cloth over her knees |
| Hamel | 07:44:58 | 352.5 | 07:46:59 wax ends and right foot supported on a block |

Compared with run 06 (`207af44`), Marle sewed for 240.96 minutes
instead of 130.72 (36.5% up from 19.8%). She sat from 08:08:10 to
09:57:08, 11:20:10 to 11:52:20 and 16:20:10 to 18:00. She completed
four real draws at Three-Curb, each returning 255 water. In 06 she
completed five and started a sixth. Both days had 3.52 minutes of
acute thirst before the first draw and no time with an empty vessel.
After restoring a sewing stop she worked another 70.08 minutes before
setting out with 95.54 water for the 212.2 m walk. The threshold was
38 and the reserve 49.32. The saved queue, draw, return, delivery and
old workplace checks also passed.

A delivery took precedence over dinner. Marle first ate at 14:25:18
instead of 13:14:25, spending 70.88 more minutes at zero satiety.
She gained no food during the 0.64 minutes outside the hearth radius,
reached the door at 14:28:39 and finished at 14:46:34. Pike finished
at 14:09:27 and worked again from 16:03:42 until 18:00. Both spent
20.64 minutes eating. Neither the delivery nor the meal was cut short.

Both meal tests also passed at 60×. A new order and acute thirst
each interrupted dinner in separate checks. At sustained 60× the
top-up delay is disabled. As in 06, at 18:00 Marle was still walking
to Three-Curb with zero water and Pike was finishing the walk towards
the Gradine. Lamplight ends the seated work and sets the home leg
without moving either worker instantly or cancelling an active trip.

## Integrated review

`ambient-005-007-012-045-game-20261219-08` on `b1b6acc` passed
185/185 tests, including 15 seated checkpoints, both original case
tests, five door and procession checks and the eight actual rigs.
The writer lent and recovered the same counterfoil. The rigs kept
hands within 3 mm of their work and feet or peg within 2 mm of their
supports, then released the joints. In the four shared `seated::tests::rising`
checks, the first free step was 0.557 m from Ewart's seat, 0.388 m
from Cobb's, 0.546 m from Pike's and 0.577 m from Ansel's. Cobb kept
the same peg and Pike resumed his hip hitch without a stick.

After discarding the warm-up I inspected all twelve distinct 1920×1080
frames from the hidden, muted debug game. The desk and Tib are shaded,
the interaction prompt partly covers the hands in some views and
Marle's linen hides much of the stool from the front. The work remains
legible. With the camera fixed, Pike sat with stool and tray at 17:59:23
and walked upright without either at 18:01:18. All twelve pose checks,
`rise-5-a2gpk`, `drive-5` and `inspect-5` passed. The shared job exited
1 solely on two independent #7 reviews, `phase-p002d-sweep` and
`phase-eatan-clear`.
