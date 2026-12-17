Status: Implemented and verified (2026-12-17)

# 1. Children at children’s height

*People stop being mannequins* · S · Animation · [Article n1](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n1) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/001.webp)

In the Wickmarket and the Bell-and-Sluice streets at Kindling, Dayspring and
Waning, the children should be easy to spot below the adults. Pin Quern
(`p005s`, seven) carries her bundle at about elbow height to a grown-up and
takes roughly three steps to an adult’s two. Look down to talk to her.
Gude Rill (`p00ar`, two) stands only hip-high beside a grown woman.

## Scope

- Derive one stature factor from sheet age when composing the appearance for
  all 73 authored under-sixteens. Aim for half scale at two, about 1.20 m at
  seven and the existing full size from sixteen. Keep an adult fallback for
  appearances without age data.
- Scale the articulated body from the soles, shrinking head and headwear less.
  Keep clothes and held items attached, and place names, speech and the
  conversation target at the child's height.
- Shorten the stride and increase cadence at the same travel speed. Preserve
  urgency, walking continuity, adult poses and simulation routes.

## Verification required

- Check the real sheets, age bounds, adult compatibility, planted feet,
  proportions, anchors, targeting and walking cadence with focused workspace
  tests. Compile the game cleanly under the 40% worker.
- Inspect headless in-game captures with the fake backend. Check Pin, Gude,
  a nearby adult for scale, ground contact, carried items and label placement.

## Result

The appearance carries only a stature percentage for under-sixteens. Older
saves recover it from the stored sheet. The body scales about the soles and
keeps a proportionally larger head. With the female rig, Gude stands about
0.91 m tall and Pin about 1.19 m. Pin's 68% stride gives 1.47 times the
cadence at the same speed. Roots and routes stay fixed. Labels, speech,
focus and gaze track the lower head.

- The 40% worker built the game in `children-001-20261217-01`. The focused
  workspace run passed 87 tests with no failures. The manual release timing
  test stayed ignored. The build retained the existing unused variants
  warning in `src/perf.rs`.
- Tests covered all 73 children, a pre-stature checkpoint recreated in
  memory, sole height within 2 mm on both builds, head and label heights,
  gaze, focus bounds and a child's gait phase relative to an adult's.
- Inspected hidden, silent game captures with the fake backend in that job
  and `children-001-20261217-02` using the same binary. `pin_front` and
  `pin_noon` show the bundle moving with Pin's hand. `gude_profile` shows
  both feet at street level. Aiming down by 20° in `gude_look_down`
  selects Gude (`p00ar`) under her label. The Dayspring views `wickmarket`
  and `market_lane` show shorter children crossing between adults on the
  same paving. `pin_market_side` shows Pin mid-stride with her load.
