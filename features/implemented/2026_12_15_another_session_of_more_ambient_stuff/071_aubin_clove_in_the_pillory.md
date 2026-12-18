Status: Implemented and verified (2026-12-18)

# 71. Aubin Clove in the pillory

*Small dramas, no quests* · M · Simulation · [Article n71](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n71) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/071.webp)

From 12:00 to 15:00 on Highmarket and Lowmarket, put Aubin Clove
in the pillory beside the crier’s platform on the Bellstand. Hang
a whetstone for liars round his neck. Have Gile of Harne stand by
with a ladle of water.

Let something wet strike the plank beside Aubin’s ear with no
thrower in sight. Return him to the Stone House after High Wick.

## Custody and the two bells

The timber stays on the paving beside the north end of the crier's
platform. The punishment lasts from 12:00 inclusive until 15:00
exclusive on Highmarket and Lowmarket. Only the original, committed
Stone House inmate Aubin Clove (`p00b0`) can be put in it. A release
stands. A new arrest or a finding has its own terms. Keep the other
seven inmates, the keeper, the cap, rations and the escape check intact.

Move the point of custody and the prisoner together. An unseen change
of station requires BOTH ends outside the full crowd draw range, even
if the player is flying or has their back turned. If either end could
be seen, walk the prisoner on checked paving through the broken door
and round the tower. Allow time for this journey. Keep him committed
within `COMMITTED_ROAM_M` all the way. Only a settled prisoner at the
board takes the bent pose. Release the pose and stop the effects at
15:00 even when somebody is watching the return. Restore a real free
standing in the Stone House, including after a checkpoint.

## The hangman's day

Append a High Wick exception for Gile of Harne (`hgiha`) on those two
days. Let him reach the square on foot from his real morning round.
His market post is close enough for the existing Bell and Ladle hearth
to serve dinner there. Keep ordinary needs, explicit business and
orders. The other five dinners remain at his household by the River
Gate. Keep the afternoon, the moving three metres and pot at Lamplight
and the bed under the tower stair unchanged.

## What the square sees and hears

Use the real articulated bodies. Frame the head and both wrists with
the split wood, braces, ironwork and dark stains. Hang the blue-grey
whetstone on a loop over Aubin's chest. Turn Gile towards him with
water visible in the bowl of a long ladle. Borrow only a free hand
while at work. No extra inventory, double grip, new thrower, dog
behaviour, quest, accusation or speech.

Time the wet burst, falling drops, runnels and a short spatial sound
from the same point on the board just beside the ear. The sound has a
wooden attack and a wet tail. Use local audio, respect distance and
speech ducking, and keep the visual action working without playback.

## Implementation and verification

Custody follows Aubin's feet and saves his destination. Direct moves
require over 165 m of horizontal clearance from the player at both
ends. Gile approaches from 11:30 and takes the ladle in his left
hand once both men are in place during High Wick.

### Full town on `d8eac83`

`ambient-071-097-sim-recheck-20261218-01` passed 47/47 tests and
31/31 steps on the original six saves after correcting the 15:00:00
clock check. The town of 520 kept all nine well keepers, Renna at
the pot and the seven other inmates at the Stone House.

- **Highmarket** · Gile was at his post at 11:52:09. Watched both
  walks (100.1 m) and reloaded on the way out. Aubin set off back
  at 15:00:00 and was in his cell by 15:14:04. Gile walked 1,189.6 m
  and served for 426 of 450 simulation seconds.
- **Lowmarket** · With the player far away, both transfers avoided
  cross-town interpolation. Gile walked 1,315.3 m and served all
  450 seconds. Both markets had both men in place at 13:00:09.
- **Fifth** · Dinner at the River Gate at 12:11:02. The nearest
  neighbours were 3.87 m and 3.30 m away at 18:48:49 and 19:03:51.
  Gile left at 21:01:46 and reached Bellfoot Passage at 21:06:44.

### Hidden game and in-memory sound

`ambient-071-085-087-097-game-20261218-01` passed all 32 checks for
this ticket, including six pillory and six related hand tests. The
shared suite passed 39/41 (#87 and #97 failed). Reviewed ten muted
1920×1080 captures after warm-up at 1× with the fake backend.

| Day | Game time | Observation |
| --- | --- | --- |
| Highmarket | 11:54:27 | `before` · Three open holes beside the platform. Gile has no ladle. |
| Highmarket | 13:02:23, 13:03:08 | `market`, `ladle` · Both wrists through the wood, the blue stone on its loop and water in Gile's bowl. Aubin's bowed head hides his eyes. |
| Lowmarket | 13:02:30 | `lowmarket` · Both men at the clean board. |
| Lowmarket | 13:03:55, 13:04:46 | `burst`, `wet` · Yellow strike by his head. The middle runnel grew 33 pixels in a fixed view. The airborne drops had already fallen. |
| Highmarket | 15:02:11, 15:02:54 | `returning`, `walking` · Empty board, then Aubin upright on the left with the frame behind him. |
| Highmarket | 15:16:29 | `cell` · Camera on `p00b0` in the dark cell. The offer prompt selects another inmate. |
| Fifth | 12:13:17 | `ordinary` · Empty frame at lunchtime. |

Tests tracked the falling drops and the muted strike three seconds
after approach within 14 m. Decoding 11,025 mono samples at 22,050 Hz
confirmed the 191 and 473 Hz knock, spray and a final drop at 338–360 ms
above four times the preceding quiet window's RMS. Rodio mixed stereo
at 44,100 Hz in memory. Swapping sides swapped channels. At 12 m the
first block measured under 12% of the level at 1.5 m. Ongoing speech
reduced it to 32% (±0.5 percentage point). Mid-clip speech produced a
gradual fall and recovery.

### Repeating the checks

The workspace filter `pillory` covers the custody, checkpoint, puppet,
mesh and audio tests. The checkpoint walk starts at 07:00 with all nine
ordinary keepers. Watch both journeys on Highmarket, stay away on
Lowmarket, and check dinner at the River Gate on Fifth. Interrupt an
observed walk, test a new arrival in the cell and reload in transit
and at the board. Also run `hangman` and the hand catalogue check.

To opt into private checkpoints set `CATHEDRAL_71_EVIDENCE_DIR` to a
private temporary directory. The walk prints `PILLORY_71_FIXTURES`.
The six slots are `before`, `market`, `lowmarket`, `returning`, `cell`
and `ordinary`. Inspect the clean board, the water and stone, the
burst three seconds after approaching on Lowmarket, the drips, the
empty frame after 15:00, the walk and the standing back in the cell.
The test writes no slots by default.
