Status: Implemented and verified (2026-12-19)

# 7. Eleven limps, each its own

*People stop being mannequins* · M · [Article n7](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n7) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/007.webp)

Give each of the eleven residents a gait that reflects their condition.
Let Petronel Skell roll from side to side, Bertran Nett swing a stiff
right leg and Gile Tarn plant his stick with each step on his bad leg.

## What should be visible

The sketch shows Petronel from the far end of a lane. Follow her hood
and shoulders across the line of her walk. At street level the two knees
should explain what the silhouette already tells us. Check the other
ten by the way each takes weight, clears the paving and steps off again.

| Sheet | Walk |
|---|---|
| Petronel Skell `c6pkl` | Both knees are worn out. Short, wide steps, each carrying the hips and shoulders over the planted shoe. |
| Bertran Nett `p002d` | Stiff right knee. The straight leg comes round the outside while the left knee still folds. |
| Gile Tarn `eatan` | Crooked left hip. Lean on a stick in the right hand as the left shoe lands. Lift the tip and bring it forward on the other step. |
| Gile Pike `a2gpk` | A badly set left hip. Slow transfer of weight and a pronounced pelvic tilt, with both knees still able to bend. |
| Ewart Crake `b5ewk` | His fall cost him his right knee. A long rigid swing and a brief stay on that leg. |
| Ansel Quern `danqn` | A vault fell on his left knee. Haul the foot through low and take the weight off it early. |
| Ewart Tarn `fe2tn` | The weigher still stands all day on his bad knee. A guarded right step, smaller than Crake's sweep. |
| Corin Skell `hewsk` | His right knee is finished. A measured watchman's step with a stiff right leg and a marked hitch. |
| Cobb Hawser `g6cbb` | A hawser took a leg. Sidle slowly on one shoe and a right wooden peg, with no second boot under it. |
| Bertran Brant `p002k` | Club foot. Turn the left boot in and lift it clear. Keep the Ford Well assignment. |
| Havise Bram `p0021` | The sheet only says lame. Favour the left foot with a short, uneven step. |

Nett and Skell the watchman have an authored side. Other sides and
Hawser's below-knee wooden leg are staging choices. Require both the
sheet id and its matching condition. Leave every other walk, including
the generated crowd, alone. Preserve the age groups, stature, clothes,
inventory and facial choices already on each sheet.

## Boundaries and acceptance

- Use the simulation's actual distance and speed for the rhythm. Keep
  phase through waypoints, and leave the round, jobs and stops alone.
  Distinguish the eleven walks in both near and middle distance.
- Pose from the existing rig dimensions. Inspect knee flexion, lateral
  swing, hip drop, weight transfer and boot contacts over a whole stride.
  Check Gile's grip and the planted tip in world space over successive
  samples. Keep one object per hand, including loads, offers, gestures
  and walking lanterns. Release the walking pose at a stop.
- Share Crake, Quern, Pike and Hawser with #5. Keep Hawser's right knee
  joint and one wooden lower leg in every pose. Leave the seated pose,
  getting up, stools, work and daily routes to #5. Preserve #4's
  standing arms, including the weigher's thumbs in his belt.
- Check all eleven in the actual cast and through the public mirror.
  Use the shipped case and all nine ordinary well keepers for route
  checks. Exercise the articulated Bevy bodies as well as the numbers.
- Review the three principal walks in a single hidden, silent run of
  the shared debug build. Use a disposable warm-up, daylight, the fake
  backend and private data. Check the actual clock, framing and movement
  at each capture. Exclude blank and repeated frames.

## Implementation

The sheet supplies one optional walk. Restore it from the stored conditions
on older saves. The mover varies speed as weight transfers between feet.
The rig reads that distance back as a fraction of a personal two-step
stride. The legs reach for footprints using the rig's own hip scales,
joint lengths and sole depth. Gile's right hand follows the handle of a
rigid stick while the tip stays on one spot. Cobb's wooden leg occupies
his right shin joint. Its end reaches the old sole line. The empty ankle
stays available to #5, whose seated pose and rise write after locomotion.

## Verification

All seven `limps` tests passed across the simulation and client. In
`ambient-005-007-sim-20261219-07` (`a45af5b`, 119/119), the shipped case
opened on Bellday, day 7 at 07:00 with 520 people, 514 on the round and
all nine usual well keepers. At tick 160 of 300, the street test restored
an in-memory checkpoint without `limp` or `face_age`. The public snapshot
matched exactly. Petronel, Nett and Tarn varied their speed with the step.
For each, distance from the stride agreed with travel to within 0.00001 m
per full movement sample. Ansel Pell kept his usual 2.10 m/s.

All 185 tests in `ambient-005-007-012-045-game-20261219-08` (`b1b6acc`)
passed. The eleven bodies planted a sole or the peg within 1 mm of the
ground. Over two strides, Tarn's stick tip and left sole stayed within
1 mm of their respective planting points for 22 samples. In eight swing
samples the tip cleared 45 mm and the sole cleared 22 mm. His hand stayed
within 1 mm of the handle throughout. Offers, lamps, a gesture, ordinary
walking, distant rest and the weigher's standing arms also passed.

All four rises at 18:00 with #5 returned control to the individual walk.
The first free step was 0.557 m from Crake's seat, 0.388 m from Hawser's,
0.546 m from Pike's and 0.577 m from Quern's. Hawser kept one peg and one
boot. The same view of Pike showed him seated with his tray at 17:59:23
and walking clear of the stool and tray at 18:01:18.

### Street review

Both runs used the same hidden, silent debug build, private data, the
fake backend, a discarded warm-up and a clear Bellday at 1×. Of the 14
views in 08, a passer-by blocked the long view of Petronel. Her close
views showed the roll through the shoulders and hood. The recorded
lateral shift went from −8.46 cm at 07:18:57 (phase 0.299) through
−0.64 cm at 07:19:40 to +5.03 cm at 07:20:06 (phase 0.920).

Run 08 returned 1 because the captures missed Nett's outward swing and
Tarn's high lift. `ambient-007-phases-20261219-09` reused the verified
binary and sampled those two walks at different times. All four phase
checks passed. Of 27 views, `nett12` was obstructed. The remaining
views included four clear outward swings and six lifts.

- At 07:20:47 (`nett6`, phase 0.115) Nett's right knee was straight
  while the left bent 46.2°. At 07:22:45 (`nett9`, phase 0.411) the
  front view showed the right boot coming round with the knee still
  straight and the left bent 38.4°.
- Tarn planted the stick at 07:27:29 (`tarn4`, phase 0.494). Sunlight
  separated the tip from its shadow at 07:29:26 (`tarn7`, 7.53 cm
  clear). At 07:30:08 (`tarn8`, phase 0.774) the measured clearance was
  7.89 cm. At 07:30:38 (`tarn9`, phase 0.181) the tip was back on the
  ground. These views sample several steps. The body test follows each
  contact frame by frame through the supporting half of the stride.
