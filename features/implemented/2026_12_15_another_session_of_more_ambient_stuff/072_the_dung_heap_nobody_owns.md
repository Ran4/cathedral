Status: Implemented and verified (2026-12-18)

# 72. The dung heap nobody owns

*Small dramas, no quests* · S · [Article n72](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n72) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/072.webp)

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

## Integrated result

`city::dung_heap` moves one heap and shovel, selects one trail from the
previous court and places the buzz directly over the heap at Y = 0.90 m.
Only a flat stain crosses the road. No new save field,
collision shape or resident route is needed.

The 40% worker ran `ambient-067-068-072-075-20261218-01` on `deb801e`.
All five `dung_heap` tests and the six related well and soundscape checks
passed. The two failures in the wider selection were in #75.

* The clock test stepped across midnight and immediately before, at and
  after 03:00. It checked the same heap entity, active trail and fly anchor
  across jumps, backwards loads, Bellday and a missing clock. The geometry
  test checked all three fronts against the actual mesh, door nodes, road
  widths, walking corridors, resident spots and paths, and the 10 m square
  around the well.
* The loop selector moved source 39 through all three courts and back.
  The three older sources, Three-Curb ropes and Cinder Row furnace remained
  available. The 14 m range, hysteresis, daylight, rain and storm checks
  passed. The in-memory stereo mixer decoded the seven-second `snd_259`
  recording at 44,100 Hz. Left/right RMS was 0.003666/0.006003 at 2 m and
  0.000148/0.000285 at 10 m. Speech reduced the level to 8.2% of the
  reference. It recovered to 99.6%, looped across the seam in the daylight
  run and reached silence at night in the mixed run. No device played audio.

One hidden, silent start with the fake backend loaded three private,
read-only noon checkpoints. Each contained 520 characters and the same nine
keepers, including Havise Rasp at Three-Curb. The copies retained their
hashes. After discarding the warm-up, all six 1920 × 1080 frames had distinct
nonblank centres. Frame metadata confirmed clear weather at High Wick,
1× and 3,600 seconds per day.

| Day | Street view | Overview | Visual inspection |
|---|---|---|---|
| 2 | `storehouse` 12:02:23 | `from_trade` 12:03:18 | The flattened patch by the shop leads across the lane to the straw-flecked heap opposite the barrel. The well apron is clear. |
| 3 | `bencher` 12:02:26 | `by_well` 12:03:17 | The drag curves from the old storehouse patch along the cobbled edge. The shovel stands beside Petronel’s step, clear of the doorway. |
| 4 | `trade` 12:02:25 | `crossing` 12:03:13 | Parallel streaks cross the lane to the heap beside the shop sacks. The iron blade, tilted shaft, T grip and loose clods are distinct. |

Deep shade at Petronel’s wall makes that end of the drag faint. These
daylight views verify the three outcomes. The 03:00 transition and the
night-time mix were verified in the focused tests.
