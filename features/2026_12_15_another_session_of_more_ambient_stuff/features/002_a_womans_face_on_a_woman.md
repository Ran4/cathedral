Status: Code ready (2026-12-19). Shared build, tests and in-game review pending.

# 2. A woman’s face on a woman

*People stop being mannequins* · S · [Article n2](../index.html#n2) · [Sketch](../sketches/002.webp)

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

## Shared verification plan

- Exercise both builds across every boundary and extreme seeds. Decode
  the portraits and compare the four skin samples to the material table.
  Refresh existing rigs with covered and bare forearms.
- Check the shipped cast through the mirror, including the Ashe, Rill
  and Quern families, plus 256 generated residents. Generated profiles
  currently supply ages 16–65 and no named kin. Reload a checkpoint
  without portrait groups in memory and check the public snapshot bound.
- Check #66 on the actual rigs from cradle to lift and back. Use its
  existing full-town route test with the usual well keepers.
- Use one private, silent, hidden run of the shared debug build with the
  fake backend and no player saves. At High Wick on day 2, discard a warm-up
  shot and inspect two talking-distance angles per principal. Compare
  Grigor, Pin, two generated residents aged 18 and 64, and the four women
  from #66 in ordinary dress. Check the captured time, visibility, features,
  hairline and exposed skin in the 16 distinct daylight views.
