Status: Code ready (2026-12-19). Shared build, tests and street-level
review pending.

# 7. Eleven limps, each its own

*People stop being mannequins* · M · [Article n7](../index.html#n7) · [Sketch](../sketches/007.webp)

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

## Implementation and verification plan

The sheet supplies one optional walk. Restore it from the stored conditions
on older saves. The mover varies speed as weight transfers between feet.
The rig reads that distance back as a fraction of a personal two-step
stride. The legs reach for footprints using the rig's own hip scales,
joint lengths and sole depth. Gile's right hand follows the handle of a
rigid stick while the tip stays on one spot. Cobb's wooden leg occupies
his right shin joint. Its end reaches the old sole line. The empty ankle
stays available to #5, whose seated pose and rise write after locomotion.

Use the `limps` filter across the workspace. The city test opens the
shipped case on Bellday, day 7 at 07:00, checks all nine keepers, follows
three residents and an ordinary carpenter, then restores an older save
in memory midway through the walk. The body tests use actual portraits,
clothes and limb transforms. Compare heel and toe height through two
strides, check the hand, shaft and tip together, and check an offer, wave,
distance cut and return to the weigher's standing pose.

For the street review use the same clear Bellday opening. After warm-up
take five views of Petronel down the lane and close up, four of Nett from
the right and five of Tarn across the stick. Compare both sides of the
roll, the straight knee on the outward swing and the ferrule at left
footfall and in the air. Record the observed clock and stride phase for
the selected frames. Retain the ticket here until the integrated review.
