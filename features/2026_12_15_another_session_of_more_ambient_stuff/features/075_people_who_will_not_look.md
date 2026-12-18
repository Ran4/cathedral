Status: In progress (2026-12-18). Seven integrated tests passed before the
first city review failed. The corner correction, three more tests and a
second city review await integrated verification.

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

The renderer now moves only these eight visitors, only where their bodies
would touch the stone on the final 4.4 m of the approach. Each has a place
on the pavement next to the corner. At the shared node the largest offset
is 3.89 m. The two principal pairs stand 2.06 m and 1.97 m apart.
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

## Verification plan

Run the ten `smart_actors::body::averted_gaze::tests::` cases with the
existing speech, gesture, weather and chapel checks. The crossing test
measures the visible head joints as the two people pass and separate.
The city test starts the shipped case and checks all nine well keepers
before looking up the eight people's Bellday destinations. The three
new presentation tests cover the limits of the correction, the eight
standing bodies against the built masonry and the navigation grid, and
Warin's approach and departure on the last three street edges. Check each
step and its midpoint, both heads at rest and the return to idle.

For the second hidden city pass, resume a read-only copy of the mothers'
full Bellday departure checkpoint at 11:17:31, 3,600 seconds per day,
normal speed. Watch the Pikes first, then Warin returning from the well
and leaving at High Wick. Compare the latest movement or snapshot position
at rest with the visible root. Match speech and root records from
`averted_gaze` to projected heads from `hammer_weather` by ID and frame
time. Inspect the actual faces and check that both chins come down after
the pair separate. Keep separate portraits as a fallback if the noon
crowd takes one head outside the nearest 64 animated people.
