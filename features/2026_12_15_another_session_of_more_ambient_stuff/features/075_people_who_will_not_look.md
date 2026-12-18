Status: In progress (2026-12-18). Both principal encounters were visible
on `deb801e`. Twelve of fourteen focused tests passed. Two movement tests
and the full-city departure check failed. A local correction and a
fifteenth test await integrated verification.

# 75. People who will not look

*Small dramas, no quests* · S · [Article n75](../index.html#n75) · [Sketch](../sketches/075.webp)

Late on Bellday morning, let Warin Bluehand and Rohese Skell meet
in the Lanthorn crowd. Two metres apart, both turn their heads away
from each other and lift their chins. Let the verger and his son do the same.

Hold the averted glance while the pair are close and neither is speaking.
Release it when they part.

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

The renderer moves only these eight visitors, only where their bodies
would touch the stone on the final 4.4 m of the approach. Each has a place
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

The new test replays 96 frames of the latest departure including the
return to ordinary positions. Both recordings also exercise six start
orders in both directions. Offline geometry predicts no new crowding
or jumps in these cases. Independently shifting all eight people can
still produce abrupt steps or close passes in artificial combinations.
Recheck the recorded walks, actual heads and uninterrupted movement
trace in the next full-city run.
