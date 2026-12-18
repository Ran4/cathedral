Status: Implemented and verified (2026-12-18)

# 75. People who will not look

*Small dramas, no quests* · S · [Article n75](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n75) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/075.webp)

Late on Bellday morning, let Warin Bluehand and Rohese Skell meet
in the Lanthorn crowd. Two metres apart, both turn their heads away
from each other and lift their chins. Let the verger and his son do the same.

Hold the averted glance while the pair are close and neither is speaking.
Release it when they part.

## Result on `782f6e1`

Each pair uses its two visible positions. The ordinary head animation
turns both people away and raises their chins while they are silent and
less than 6 m apart. Either voice releases both heads. At the Lanthorn
only these eight visitors step around the wall and make room for each
other. All eight rejoined the original walk. The simulation, schedules,
arm poses, other residents and saves are unchanged.

The 40% worker finished `ambient-075-corner-20261218-01` with exit 0.
All 36 named tests passed on the game target, none ignored. The 16 for
this feature include all four pairs, both voices, the 6 m boundary,
weather priority, the three recorded walks and all seven previously
failing start orders in both directions. The other 20 cover projection,
head animation, ordinary gaze and camera behaviour. The worker built
the game and passed all 75 checks of the city run.

### What the player can see

I reviewed all 25 distinct 1920 × 1080 captures after warm-up. The hidden,
silent run used the fake backend and a read-only copy of the full Bellday
departure at 11:17:31, with all nine well keepers. Times below come from
the capture clock. Positions, speech and head angles share the same frame.

- At 11:19:48 and 11:20:18, `pikes` and `side` show Dunstan and Gile Pike
  separately, 2.043 m apart. In the first view the two silent men look
  away with their chins up 14.0° and 10.8°. They stay within 6 m throughout
  the recording, so this run cannot show their release at separation.
- In `nearer` at 11:56:10, Warin Bluehand and Rohese Skell are 7.449 m
  apart with ordinary gaze. Both start to turn in `crossing`. They are
  clear in `turn`, `cloth`, `profiles` and `pair`. At 11:59:08 in `pair`
  the gap is 2.510 m on screen and 3.999 m in the simultaneous engine
  interpolation. Both are silent with full gaze weight. Their chins are
  up 15.5° and 12.0° and each head points within 0.4° of the outward
  bearing. Neither speaks in any of their 118 frames within 6 m.
- After they part, both return to ordinary gaze. Skell is visible in
  `free` at 12:01:55 and `street` at 12:02:24, Warin in `warin` at
  12:04:34. Both gaze weights are zero in these frames. The crowd
  hides Skell in the final `rohese` view.
- `return` and `exit_a` show Hobbe passing Limeburn. Their smallest gap
  over ten frames with Limeburn waiting is 1.292 m. Across the run
  their minimum is 1.232 m in rendered positions and 1.218 m in the
  calculated substeps.

### Movement and limits

The trace covers 1,366 frames and all 28 pairings, giving 38,248
distances. The 760 internal substeps across 154 intervals add 21,280
distances. Every final substep matches the next propagated position.
Neither the frames nor the substeps introduced or worsened a close
pass. The estimates along straight lines between successive frames
and between successive substeps also found no new loss of clearance.

All 10,920 frame-to-frame distances and all 1,232 measured path lengths
stayed within the original movement limit. The peak was 57.7% of the limit.
Hobbe left ahead of the Pikes this time. The table compares each person's
longest step while the corner correction was active on departure. The
earlier build logged only the endpoints. Internal distances in the last
column sum the segments within one frame interval.

| Visitor | Previous displacement (m) | New displacement (m) | New path length (m) |
| --- | ---: | ---: | ---: |
| Dunstan Pike | 0.527 | 0.339 | 0.339 |
| Noll Limeburn | 0.388 | 0.199 | 0.200 |
| Tobin Crake | 0.389 | 0.317 | 0.317 |

Pike's largest lateral step continued the turn by 8.5°. He moved 0.333 m
over eight segments totalling 0.334 m against a 0.292 m engine step
and a 0.606 m limit. This interval spanned 9.4 ms of virtual time and
82 ms between log entries. In the preceding interval the straight line
between frames suggested a 0.642 m pass with Limeburn. Their measured
separation stayed near 0.660 m through all eight internal steps.

**Remaining crowding.** Bodies can still overlap in the departing crowd.
Of 26 short distances in rendered frames, 20 were unchanged and six
improved. At 12:00:50.824 in the movement log, the Pikes were 0.094 m
apart before the correction and 0.160 m apart after it. They spent
seven consecutive frames below 0.46 m. At 12:04:18.314, Gile and Hobbe
were 0.171 m apart more than 20 m from the node, with identical engine
and displayed positions. Both minima fell between screenshots. These
are root distances, so they cannot measure the exact intersection of
animated limbs. General crowd collision handling remains unchanged.

## Whose eyes

| First | Second | What passes between them |
| --- | --- | --- |
| Warin Bluehand (`e4bln`) | Rohese Skell (`e2rhs`) | Fourteen years of silence since Cobb was born. |
| Dunstan Pike (`amt4p`) | Gile Pike (`a2gpk`) | The verger turned the key at the Shut Door. His son still walks with a bad hip. |
| Tobin Crake (`c5tbo`) | Rohese Sparr (`c7kbd`) | The two glaziers have avoided each other since the rejected match. |
| Dunstan Hobbe (`bd7hb`) | Noll Limeburn (`b0nll`) | Noll cannot meet the builder's eye after his father's fall from the staging. |

The first two pairs are in the scene. The other two come from the character
sheets. Use stable IDs. The two Roheses and the two Dunstans must keep
their own partners. Cobb in the sketch is a witness.

## The turn

Use the two live puppet positions, measured root to root in metres.
At **less than 6 m**, if both are present and silent, look horizontally
away from the other person with the chin about 14° above level. A person
already facing away can just lift their chin. If the other is straight
ahead, turn to the side as far as the neck permits (70°). Never drop the
look because the ideal target would be behind the head. Use the usual
tracking and blend, including while walking. Re-evaluate as they pass.

Keep the look through crowd chatter, the usual brief distractions and
the low-priority weather glance. If **either** speaks, even to someone
else or without a named listener, give **both** heads back to the ordinary
conversation, offer, sound and weather rules. Resume after the last line
expires if still close. Release at 6 m, on disappearance or if the two
positions give no horizontal bearing. Keep deliberate gestures on top.

The Bellday crowd and the glaziers' working day are opportunities. No
calendar gate, rendezvous or change of destination. Stay within the normal
nearby head animation budget. Leave the bodies' facing, arms, the mothers'
visit, light, simulation, model calls and saves alone.

## What the city review exposed

The first 16 images in `ambient-066-064-061-075-20261218-02` identify
the four people on their way in. In all 12 views at the church the Pikes
stand at the same XZ point, (−44.375, −6.625). The corner of the nave and
transept covers that point. Neither a visible head nor a direction between
the two people exists there. Warin draws water on his way to prayers.
At 11:20:11 he was still 269.79 m from Rohese on the shortened day.

The renderer moves only these eight visitors at the masonry and the row
beside it on the final 4.4 m of the approach. Each has a place
on the pavement next to the corner. At the shared node the largest offset
is 3.98 m. The two principal pairs stand 2.18 m and 2.04 m apart.
The same projection applies to a new body, a snapshot and both ends of a
walking step before interpolation. It leaves clear positions alone in
either direction. The puppet keeps its height, facing, name and speech
anchors. The eyes follow the visible bodies. The engine retains the real
walk, destination, interaction rules and saved positions.

## Acceptance

- Check names and IDs in the shipped world. Exercise the actual head joints
  for all four pairs, both ways, at different bearings, across the distance
  boundary and after speech. Check the return to ordinary animation on both
  sides, a bystander and a missing partner. Check that the weather glance
  still works outside an encounter.
- For a city check use the full opening, normal well keepers, case and
  routes. Follow the verger and his son and the cloth pair at the Lanthorn
  on Bellday. Compare the time, live separation, silence and actual head
  directions with the frames before, during and after a close pass.
  Discard the warm-up shot and reject blank or repeated images.

## Review of the first correction

The worker passed all ten gaze tests in `ambient-066-075-20261218-01`.
The image check exited 1 because it required both people to stop at the
same node. Warin walked past. The separate `ambient-075-read-20261218-01`
check passed on the unchanged 21 views and measurements. Warin and Rohese
Skell went from 7.35 m apart to 2.45 m with both chins up, then back to
normal at 11.32 m. Dunstan and Gile Pike turned away at 1.97 m. They
stayed within 6 m throughout the captures.

The same series exposed a fault at 12:00:16. Hobbe stepped through
Limeburn's place on his way out. Their displayed roots came within
0.076 m while the latest engine samples were 1.95 m apart. Those samples
can lead the displayed step. The two standing places themselves were
1.05 m apart.

## Last steps at the corner

The visitors now step into the gap between two rows before following
the street. Hobbe and Limeburn use opposite sides of the gap. The Pikes
take the same sides as in their observed walk out. On the last 1.4 m of
the correction the normal lane and the crowd's movement take over.
The same calculation works in reverse on arrival.

Two more tests passed on the worker. One follows each visitor past all seven
occupied places on the real approach in both directions. The other
replays the six full-city observations from 11:59:37 to 12:03:14 in both
directions through the renderer. It interpolates movement between these
observations and checks all 28 distances at each step and midpoint.

Resume the verified full-city departure checkpoint at 11:17:31 on
Bellday, 3,600 seconds per day, at normal speed. Match actual speech and
the two head directions to the visible positions. Sample all eight
between screenshots as they leave. Check the nearest pass, the return
to unadjusted positions and the end of the averted glance after
separation. No check requires both people to stop together.

## When the departures coincide

The 25 views and 299 movement frames in `ambient-075-exit-20261218-01`
showed why two fixed paths were insufficient. At 12:00:42 in the movement
trace Gile Pike and Limeburn were drawn 0.060 m apart while their latest
engine samples were 1.324 m apart. Dunstan Pike and Hobbe were together
in the engine too. At 12:00:45 Hobbe and Limeburn came within 0.587 m.

The eight retain their standing places. Where two corrected steps meet,
the walkers share the space available on either side of the aisle.
The previous visible positions carry the turn across movement ticks.
The extra movement is limited to 0.90 m and fades out with the correction
at the wall. A person already on the unmodified street stays there.
The movement inbox, ordinary routes, saves and other people are unchanged.

Two tests exposed problems on the worker. One replays the second departure using
all 299 recorded frames, including intervals without a new movement tick.
The other follows those walks in both directions with the original timing
order and four sets of earlier and later starts. The six observations
from the first departure remain a separate check in both directions.

For all 28 distances, compare each rendered position to the unadjusted
position at the same interpolation instant. Also check the closest point
between successive frames, comparing both walks at the same fraction
of the interval. Below 0.60 m (0.80 m for Hobbe and Limeburn), flag any
further loss of more than 1 mm. Report existing crowding separately.
Keep the silent meetings, raised chins, departure and the return to
ordinary gaze in the full-city check.

## Rejoining the street

I reviewed the 25 images and the measurements from
`ambient-067-068-072-075-20261218-01`. The silent Pikes were 2.04 m
apart at 11:20:14. Warin and Rohese Skell went from 8.04 m at 11:56:01
to 2.34 m at 11:58:47. Both pairs looked away with raised chins.
Skell's ordinary gaze is visible at 12:02:05 and Warin's at 12:04:10.
The last view of Skell was obstructed. The Pikes did not part on camera.

Across 1,645 frames and all 28 pairings, the correction made two close
passes worse. Between frames at 12:00:58, Pike and Hobbe went from
0.482 m to 0.462 m. At 12:00:59, Pike and Limeburn went from 1.296 m
to 0.549 m. Hobbe and Limeburn cleared 0.85 m even between frames.
The earlier recorded walk also exposed a jump as Pike left the corner.

The sidestep used to end too late. It now shrinks with the remaining
offset, keeping the walkers in their street order as they rejoin the
unmodified lane. The wall row retains the stagger from the crowd.
On the way in, the walker going deeper passes on the open side.
The standing places, gaze rules and engine paths are unchanged.

The fifteenth test replays 96 frames of that departure including the
return to ordinary positions. At that stage both recordings exercised
six start orders in both directions. Independent shifts of all eight
people exposed further abrupt steps and close passes.

## A sideways step at the wall

On `91cf94c`, `ambient-075-passage-20261218-01` passed 35 of 35 tests.
I reviewed the 25 images. The silent Pikes were 2.04 m apart with both
chins raised. Warin and Rohese Skell went from 7.86 m apart to 2.36 m
at 11:58:50, looking away with chins up, then back to ordinary gaze.
The street views show each recovery separately. The Pikes stayed close.

The check exited 1. Across 1,392 frames and 28 pairings no displayed
position made existing crowding worse or introduced a new close pass.
However, in 100 ms of animation time at 12:00:55–12:00:58, Dunstan Pike
moved 0.527 m against an unadjusted 0.148 m. Limeburn moved 0.388 m
against 0.191 m, almost backwards. Crake later moved 0.389 m against
0.134 m. Pike and Limeburn were 0.660 and 0.749 m apart in the two
frames. The 0.533 m minimum was an estimate along the straight chord.
Neither screenshot caught that interval. The 0.60 m clearance measures
root spacing. It cannot establish contact between animated limbs.

The wall blend now starts a shoulder earlier and tapers back to the
same pavement. A visitor returns the sidestep gradually as space opens.
The turn into street order is limited at each substep while the full
clearance still applies. A neighbour already on the pavement can also
move towards a visitor between that visitor's own ticks. The standing
places, heads, heights and unmodified street remain the same.

The sixteenth test uses 100 more recorded frames. Gile and Hobbe leave
together ahead of Dunstan Pike. It checks both 100 ms intervals above
and all crossings. The three recordings now cover 13 start orders
each way, including all seven that previously lost clearance under
independent shifts of up to three frames.

Offline geometry using the original samples predicts displacements of
0.228 m for Pike, 0.119 m for Limeburn and 0.233 m for Crake. Across 30
sets of shifts per recording each way (180 combinations), the projection
adds no close passes. In one artificial order Hobbe and Limeburn come
within 0.438 m on the street, where their positions are unmodified.
Their closest projected gap in the three recorded walks is 0.870 m.
The longest estimated quarter step along the internal path is 0.1988 m
against 0.20 m. This leaves little margin. The shifts combine observed
motions without recomputing crowd reactions. Reversed walks are artificial.
These estimates give no frequency of occurrence in play. The result
above uses the measurements from the subsequent full-city run.
