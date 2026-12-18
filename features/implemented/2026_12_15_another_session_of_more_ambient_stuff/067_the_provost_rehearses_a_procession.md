Status: Implemented and verified (2026-12-18)

# 67. The Provost rehearses a procession

*Rites and small superstitions* · S · [Article n67](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n67) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/067.webp)

At the Waning on Fourth and Seventh, send four churchfolk in single
file across the Gradine towards the west doors. Give them broom handles
to carry in place of candles.

Let Hamel Crake favour his gouty foot at the doors, shake his head
and send them back. A pilgrim waits behind the rehearsal.

## Who is called

On Fourth and Seventh alone give the following people a Waning leg
(15:00–18:00). Keep the rest of each person's day, including the verger's
evening at the Bellstand. Keep the existing indices of the other legs.

| Place | Person | Duty |
| --- | --- | --- |
| 1 | Sibbe Pike, `a5sbp` | The Taper leads with a broom in place of a candle. |
| 2 | Clemence of Ostrelle, `a1clo` | The nave sweeper knows the brooms. |
| 3 | Averil Hobbe, `a6avh` | The apprentice ringer follows the Taper's cue. |
| 4 | Dunstan Pike, `amt4p` | The verger brings up the rear. |
| West doors | Hamel Crake, `a3crk` | Watch the file, shake his head and send it back. |
| Behind Dunstan | Ilse, `k0fb1` | Wait for a clear way to the Rose. |

Use the people's actual duties and bodies. Leave Gile Pike at his own
work and Renna Marle's Bellday visit alone. The rite has no authority
over a keeper, a vendor, a prisoner, an absent person or a changed post.
A conversation, an errand or an urgent need has its usual priority.
Ilse may miss the show without holding up the clergy.

## Across the stones

Let each arrive from their real position. The Gradine starts at z = 105.
Form up on the square, a little to one side of the player's usual path.
The baked posts for the square and the Rose are 49.5 m apart but the
street graph takes an 883 m detour. Use the existing street approaches
and checked local walking surface on the open apron. Leave the graph,
the nave runner and the map intact.

Start only with all four in their places and Crake at the open doors.
Give the leader two seconds' start, then the same interval between
neighbours. Walk at a measured pace, leaving space for the handles.
Stop short of Crake, who stands to one side so he can see down the file.
Ilse follows the last broom and has to stand aside. Wait for the last
actual arrival before the refusal. Crake looks them over for 3.25 seconds
on the first three attempts and five on the fourth. Let the four turn and walk briskly
back to their own places. Only then can Sibbe lead off again. The
fourth refusal ends the practice with one last walk back. Ilse can
finally approach the doors. Keep the attempt and phase through a save.
End the duty by Lamplight even if somebody never gets there.

## What to look for

Use both hands on the upright shafts. Leave the cut wood visible above
the heads and the tied brush ends below the hands, clear of the stones.
No flame, inventory item, speech or new prompt verb. At the doors Crake
leans off one foot, makes the existing head shake and directs the file
back out. Release that stance outside the rite so a resting pose (#5)
can use his legs. Keep this work in the hands presentation, separate
from the Needle gesture (#68) and the cradle (#66).

## Result

The Waning legs and the saved rehearsal use the town's existing routes
and checked paving. The four set off at two-second intervals at 1.4 m/s.
Actual arrivals start Crake's inspection and each return to the square
must finish before the next attempt. Hungry participants can go home
for supper. Ilse can join a later pass behind Dunstan. The hands system
provides the brooms, cane, wrapped right foot and dismissal. Crake's head
shake uses the existing one-shot gesture. The props and stance clear when
practice ends.

## Verification

The `procession` test filter covers the full-town walks, calendar,
interruptions, grips, gesture and built doors. With
`CATHEDRAL_67_EVIDENCE_DIR` set to a private temporary directory, the
walks emit `PROCESSION_67_FIXTURES` after both days pass. The six slots
are the first assembly, the moving fourth file, the last arrival,
Crake's dismissal, the clear path and Seventh's fourth pass.

### Results on `deb801e`

- `ambient-067-sim-20261218-02` passed 55/55 tests with the shipped
  town, case, nine well keepers and staffed counters in the two
  `procession` tests. The four walked out and back four times each day.
  Crake refused them 236.8, 277.6, 318.4 and 360.8 seconds after the bell.
  Dunstan and Gile were at least 106.58 m apart at those refusals. Ilse
  ate at home, followed on the second pass, waited 97.6 seconds and walked
  on after the fourth return. The tests also covered a restored pass,
  interruption, missing and reassigned people and the weekly schedule.
- `ambient-067-068-072-075-20261218-01` passed both `procession` game
  tests. Across 16 walking frames both palms stayed within 25 mm of each
  shaft, with the brush over 10 cm clear of the stones. The rig test
  followed Crake's head in both directions over 18 frames of 50 ms,
  checked the free arm, cane and raised leg, then checked recovery.
  The built entrance gave clear sight to all four from inside and from
  Crake's position. Two separate #75 Lanthorn tests failed in this job.

Reviewed nine distinct 1920×1080 captures after warm-up in the hidden,
silent debug build with the fake backend. All 24 `67-gradine` checks
passed. Each view reloads a checkpoint from the walks. Times are from
the 1× capture clock in clear weather.

| Day | Time | View |
| --- | --- | --- |
| Fourth | 16:26:09 | `setting_out` shows the staggered start on the square. |
| Fourth | 17:18:27 | `march` shows Sibbe, Clemence, Averil and Dunstan in order. |
| Fourth | 17:18:26 | `grip` shows Averil's two hands and the tied brush clear of the ground. |
| Fourth | 17:24:12 | `doorway` looks out past Crake at the halted file, 4.939 s after arrival. |
| Fourth | 17:24:24 | `shake` catches Crake's turned head, cane and raised right arm at 5.406 s. |
| Fourth | 17:24:38 | `again` shows the dismissal, the wrapped foot and Ilse waiting behind Dunstan at 5.999 s. |
| Fourth | 17:26:38 | `back` shows Dunstan leading the return past Ilse. |
| Fourth | 17:31:58 | `pilgrim` shows Ilse beside Crake at the cleared entrance. |
| Seventh | 17:18:30 | `seventh` shows the same four approaching on the fourth pass. |

The doorway lies in deep shade and the labels overlap from inside.
The side view separates all six people. The close-up falls within the
5.0–5.9 s capture window after the last arrival. It shows one instant
of the shake. The simulation verifies the gesture event and the rig
test verifies the full sweep.
