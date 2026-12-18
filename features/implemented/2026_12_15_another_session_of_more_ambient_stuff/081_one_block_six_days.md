Status: Implemented and verified (2026-12-18)

# 81. One block, six days

*What yesterday left behind* · S · [Article n81](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n81) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/081.webp)

On a stone stack beside the tracing floor in Coswald’s Yard, turn a
limestone cube into a carved capital over six days. Show a drum on
Highmarket, a bell on Fourth and rough leaves on Fifth. Let the chips
gather around the stack.

Finish the capital on Seventh, keep it through Bellday and replace it
with a fresh cube on Second.

## The stone and its setting

The five stacks were plain limestone boxes in the city plan. No weekly
carving was present in the city or the implemented features. Use just
`coswald_fixture_03` at (244.355, 115.520), beside the edge of
`coswald_tracing`. The top is 5.0 × 2.8 m at Y = 1.30 m, turned −14.09°.
Keep the existing stack, the other four, the tracing floor and the crane
intact. All six bases sit flat on the same spot. There is no new collision,
navigation, NPC behaviour, interaction or sound.

Read the sketch from left to right. The shoulders and leaves must read in
silhouette from the ground, with the same warm, fresh cut stone throughout.

| Weekday | Stone left on the stack |
|---|---|
| Second | A roughly squared cube with chipped arrises. Sweep away all the old chips. |
| Highmarket | Knock off the corners to make a faceted drum. |
| Fourth | Taper the foot and flare the bell under a heavy round rim. |
| Fifth | Leave broad, blunt leaf blanks standing proud of the cut-back bell. |
| Lowmarket | Cut the lobes and midribs into those leaves. |
| Seventh | Finish the veins, curled tips, neck ring and mouldings under the top. |
| Bellday | Keep Seventh's entire carving and debris until midnight. |

Build the relief and lofts locally, leaving the other sculptures alone.
With every cut, add flat angular flakes to those already on the stack and
around its foot. Keep the scatter on the support and the yard paving
(Y = 0.012 m), clear of the higher lip of the tracing floor (Y = 0.105 m).
Old chips stay put. Show one stage from the published simulation weekday
at any hour, including on first arrival or a backwards load. Hide it until
a clock is present. No timer, additional save data or daily mesh rebuild.

## Acceptance and integrated review

* Check the actual city fixture and mesh bounds, base contact, top and
  ground flakes, outward faces, successive profiles and a clear street
  view. Exercise the presentation system through midnight, a skipped day,
  Bellday, the Second reset, a missing clock and a restored clock.
* Use full-town starts with the shipped cast, doors, navigation, shelters,
  cases and all nine well keepers. Check an actual checkpoint restore.
  Export six private High Wick checkpoints only on explicit request.
* In one hidden, silent start of the integrated build, discard a warm-up,
  see the finished stone from across the yard on Bellday (day 7), then
  load Second (day 8) and days 2–6 at 12:00. Compare all six from the
  same angle, then look closely at the finished cuts and the ring of chips.
  Check real frame times, nonblank distinct images and the line of contact
  between stone and stack. Use read-only private slots throughout.

## Reproducing the checkpoint run

The game test filter `city::yard_capital::tests` covers the weekday change,
ray hits on the six profiles, support and debris in the built city, and
fresh starts and restores with the complete town. Without an output
directory the last test restores in memory. For the drive, set
`CATHEDRAL_81_EVIDENCE_DIR` to an existing private temporary directory.
The test creates a fresh child and reads each checkpoint back before
reporting `CAPITAL_81_FIXTURES`. Pass that child directory to the drive.

## Verification on 2026-12-18

All four cases passed in `ambient-070-081-082-083-20261218-02` (29/29
selected game tests). The job verified the hash of the shared build
from `23f4b62` after the test-only query fix in `413f842`.

* Seven midnight crossings showed one stone at a time. Seventh and
  Bellday shared one entity. Second brought back the clean block.
  Skipped days, backwards loads and loss of the clock all passed.
* Front-face rays distinguished all six profiles, including the notches,
  scrolls and mouldings. In the built city all five stacks remained.
  Each foot touched the support on four sides at Y = 1.30 m. Both
  scatters grew in place. Standing-height rays reached the foot, middle
  and rim from both long sides without obstruction.
* Seven full-town restores showed the right cut on the first clock
  update. Each of the six read-only slots held 520 characters, 514 people
  in the round and the same nine well keepers. All six hashes held.

One hidden, silent start used the fake backend. After discarding the
warm-up, nine distinct 1920 × 1080 frames showed the yard at High Wick
in clear weather, 1× and 3,600 seconds per day. All six restores used
one camera angle, including the jump from day 8 back to day 2.

| Day | Frame | Town time | Visual inspection |
|---|---|---|---|
| 7 | `bellday` | 12:17:41 | From walking height, the finished curls and rings stand out under the crane. Flakes lie along the foot of the stack. |
| 8 | `second` | 12:02:29 | The broad square block has uneven bevels and the stack top is swept clean. |
| 2 | `highmarket` | 12:02:25 | The corners are gone. A faceted drum rests among the first flakes. |
| 3 | `fourth` | 12:02:28 | A narrow foot flares out beneath the thick lip. The earlier chips remain. |
| 4 | `fifth` | 12:02:28 | Broad leaf blanks stand proud of the bell with deep gaps between them. |
| 5 | `lowmarket` | 12:02:20 | Notches separate the lobes along the raised ribs. |
| 6 | `seventh` | 12:02:31 | Scrolls, two grooves around the rim and a rounded foot complete the carving. |
| 6 | `profile` | 12:03:23 | The base sits flush with the stack. Both curls and the leaf cuts are visible below the rim. |
| 6 | `chips` | 12:04:17 | Flat chips surround the foot above and spill onto the paving below, stopping short of the tracing floor. |

The pale chips are easiest to see against the darker paving. At the fixed
angle, names above nearby townspeople overlap a small part of the top
edge. The profile and walking-height views leave the carving clear. The
midnight changes were checked by the clock test.
