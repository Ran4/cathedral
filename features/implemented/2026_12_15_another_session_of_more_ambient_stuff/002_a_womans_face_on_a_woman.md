Status: Implemented and verified (2026-12-19)

# 2. A woman’s face on a woman

*People stop being mannequins* · S · [Article n2](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n2) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/002.webp)

Match each resident’s painted face to their sex and age. At talking
distance, let Nan, Rohese Ashe and Petronel Skell look their parts
and give two-year-old Gude Rill a child’s face.

## What should be visible

| Resident | Sheet | At conversation distance |
| --- | --- | --- |
| Nan, washerwoman | `e9nan`, 66 | Grey hair and fine lines, a bare chin under her hood |
| Rohese Ashe, salt-factor | `fr5as`, 36 | A woman in her thirties, distinct from her son Cobb, 15 |
| Petronel Skell, midwife | `c6pkl`, 63 | A different older woman with a lined face |
| Gude Rill | `p00ar`, 2 | Round cheeks, a short nose and small chin, visibly younger than her brother Grigor, 15 |

## Scope

- The 24 paintings include nine women and fifteen men. The youngest
  subject is about fifteen. Make local child portraits in the same muted
  palette, with the eyes, nose, mouth and shaded edges registered to the
  existing head projection. Distinguish small children from schoolchildren.
- Use the sheet age already passed to appearance composition by #1.
  Stature alone stops conveying age at sixteen. Carry a visual age group
  through the appearance and recover it from the stored sheet on load.
  Keep the adult fallback for a body without a sheet.
- Pick deterministically within the matching build and age group for both
  authored people and generated residents. Keep the same portrait through
  changes of clothing, recognition and activity. Match the neck, bare arms
  and hands to the chosen painting using shared materials.
- Keep Betriss Dunn, Sibbe Rusk, Osanne Brant and Renna Marle individually
  recognisable throughout the week. Their ages are 28, 30, 31 and 28.
  Check their four existing choices against the new groups. Leave the
  infants, veils, prayer sequence, poses, movements and heights alone.

## Implementation

The sheet supplies both stature and a portrait group at creation and on
restore. The groups cover 0–5, 6–11, 12–15, 16–23, 24–32, 33–42, 43–54,
55–64 and 65+. The renderer uses the existing per-person seed to select
among at least two paintings per build in each group. Visible hair uses
the same six materials, with ash and grey for the older portraits.

The offline derivation script adds eleven young faces and three adult
studies to the original 24. Nan, Rohese, Petronel and Gude draw portraits
02, 15, 19 and 25. For #66, Betriss and Osanne keep 09 and 15. Sibbe and
Renna draw 35 and 36, painted from their original 17 and 04 with older
features from 21 and 15. All four use the common selector all week.

## Verification

The 40% worker passed all 20 tests for #2 in the `ambient-011-002-004-037` jobs.

- `sim-20261219-01` (`18b513b`), 7/7. With 100 chalk marks the public
  snapshot occupied 158,191 bytes, 5,649 below the limit.
- `sim-20261219-02` (`a8385b3`), 3/3, completing 64/64 for the group.
  Removing all portrait groups and all 73 children's statures in memory
  yielded the same public snapshot after restore. #66 retained nine well
  keepers, the lift order, a mid-lift restore and all four departures.
- `game-20261219-04` (`4ece17c`), 10/10. Tested both sexes at ages 0–81
  and 65,535 with 66 seeds. All 38 paintings decoded and matched their
  skin samples. A portrait swap updated bare skin and hair, leaving sleeves
  intact. The four #66 rigs kept their faces and palm colours through prayer.
  The mirror covered all 519 authored residents, including Ashe, Rill and
  Quern family links, and 256 generated residents (ages 16–65, no named kin).

## In-game review

The same debug build passed `drive-2` and `files-2`. Reviewed 16 distinct
1920×1080 captures after warm-up, hidden and silent with the fake backend
and empty read-only save folders. Capture times are High Wick, day 2, 1×.

| Time | View | Observation |
| --- | --- | --- |
| 12:15:12 | `gude_side` | Round cheeks, short nose and small chin below a deep hood. |
| 12:15:43–12:16:14 | `nan`, `nan_side` | Lined cheeks and bare chin, unchanged as she folds her arms. |
| 12:16:47–12:17:13 | `rohese`, `rohese_near` | Younger adult with brown hair under the brim. |
| 12:17:45 | `petronel` | Grey temples and creases under the eyes, distinct from Nan. |
| 12:18:46–12:19:12 | `grigor`, `pin` | Grigor (15) has a longer face than his sister Gude. Pin (7) has a small jaw and full cheeks. |
| 12:19:37–12:20:01 | `young`, `older` | Smooth-faced young man `x00009` (18) and lined older woman `x00004` (64). |
| 12:20:27–12:21:58 | `betriss`, `sibbe`, `osanne`, `renna` | Four distinct adults in everyday dress. Osanne carries wood. |

Discarded `gude` (below frame) and `petronel_near` (out of view).
Gude's usable face is small. Nan's hood hides most of her hair. Shaded
faces look darker than sunlit hands. The tests cover the ritual itself.
