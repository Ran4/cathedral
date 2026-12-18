Status: Code and four focused tests ready (2026-12-18). Shared build, test runs, image review and sign-off pending.

# 81. One block, six days

*What yesterday left behind* · S · [Article n81](../index.html#n81) · [Sketch](../sketches/081.webp)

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

## Handoff for the shared build

The game test filter `city::yard_capital::tests` covers the weekday change,
ray hits on the six profiles, support and debris in the built city, and
fresh starts and restores with the complete town. Without an output
directory the last test restores in memory. For the drive, set
`CATHEDRAL_81_EVIDENCE_DIR` to an existing private temporary directory.
The test creates a fresh child and reads each checkpoint back before
reporting `CAPITAL_81_FIXTURES`. Pass that child directory to the drive.

The drive opens on day 7. After the warm-up check `bellday` at walking
height between 12:00 and 12:24. Compare `second`, `highmarket`, `fourth`,
`fifth`, `lowmarket` and `seventh` from the fixed camera between 12:00
and 12:06 on days 8, 2, 3, 4, 5 and 6 respectively. Inspect `profile`
and `chips` before 12:08 on day 6. The drive lists these windows in
`CAPITAL_81_WINDOWS` and reads the actual clock at each shot.
