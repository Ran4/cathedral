Status: Code and five focused tests ready (2026-12-18). Shared build, test runs, image review and sign-off pending.

# 72. The dung heap nobody owns

*Small dramas, no quests* · S · [Article n72](../index.html#n72) · [Sketch](../sketches/072.webp)

Set a dung heap with a shovel sticking out of it beside the Three-Curb
well off Cinder Row. Let flies buzz over it.

At 03:00 move the heap between the three courts, from the storehouse
to the bencher’s door and on. Leave a brown smear across the cobbles.

## Starting point

The three roofed mouths share one shaft at (-91.7, 116.2). The windlasses,
queue apron, bucket sounds and water errands already existed. All three
waste fly loops were elsewhere. The city had no heap here and the
finished features contained no earlier implementation.

Each location follows a rendered door edge on a neighbouring frontage
off Cinder Row.

| First daylight | Front | Heap centre (X, Z) | Placement |
|---|---|---|---|
| Day 2, Highmarket | Storehouse `omb_f0173` | −98.83, 119.72 | On the free side of the door, opposite the hen's barrel |
| Day 3, Fourth | House `omb_f0146` | −103.77, 129.87 | Outside the door of Petronel of the Row, the bencher `bnpro`, on the well side of the step |
| Day 4, Fifth | Trade court `omb_i0320` | −84.75, 128.60 | Beyond the sacks, clear of the diagonal approach from the well |

## What changes

* One low, irregular dark heap, broken clods, straw and a leaning shovel
  with an exposed blade, wooden shaft and cross grip. Leave a flattened
  brown patch at the previous spot and a dragged, streaky trail to the new
  pile. Follow the street surface around the apron. Only the last move
  should be legible. No witnesses, new errand, collider or change to the
  people, navigation, well or doors.
* Use the absolute simulation day and unrounded fraction. The opening
  morning has the storehouse pile. Midnight changes nothing. At 03:00
  advance one place and repeat every three days, including across Bellday.
  A jump or reload immediately shows that date's heap and previous trail.
  Until a clock is available show and sound nothing new. No saved state.
* The fourth `FliesAtWaste` source follows the one heap. A single fixed
  point would leave the buzz behind when the pile crosses the lane. Use
  the reviewed clip, local 14 m reach, daylight and storm rules and speech
  ducking of the three older sources. Keep their locations and mix intact.
  The heap and marks remain at night.

## Acceptance

* Exercise the rendered positions against the plan, household door,
  street graph, road widths and well apron. Check the actual mesh and
  trail selection, missing clock, midnight, either side of 03:00, wrap,
  skipped days and a backwards load.
* Exercise the real loop selector and recording offline. Check one source
  above the current pile, the older three, coexistence with well sounds,
  range, weather, speech and recovery. No desktop playback.
* Photograph days 2, 3 and 4 at High Wick in a single hidden, silent
  session of the integrated build. Use fresh private full-town checkpoints
  at 12:00 with all nine keepers, at 1× and 3,600 seconds per day. Discard
  the warm-up. Check the frame clocks and distinct nonblank images, then
  inspect each front, tool, stain and the clear lane around the well.

## Integrated review

The `dung_heap` filter in the game target covers three city tests and two
offline sound tests. For the image run only, give the full-town test a
fresh private parent in `CATHEDRAL_72_EVIDENCE_DIR`. The test writes to a
new child and prints `DUNG_72_FIXTURES`. With the variable absent it writes
nothing. Each checkpoint starts with the full cast, Havise Rasp at Three-Curb,
the same eight other keepers and the player's usual starting pose.

Load `storehouse`, `bencher` and `trade` in order. At each stop check a
street-level shot with that name and a higher view of the last move
(`from_trade`, `by_well`, `crossing`, respectively). All six views should
fall between 12:00 and 12:06 on the days above. Check the flattened patch
at the former door, three streaks across the cobbles and only one shovel.
