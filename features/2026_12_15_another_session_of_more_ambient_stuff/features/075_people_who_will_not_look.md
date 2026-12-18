Status: Implemented locally (2026-12-18). Integrated tests and hidden
visual review pending.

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

Run the seven `smart_actors::body::averted_gaze::tests::` cases with the
existing speech, gesture, weather and chapel checks. The crossing test
measures the visible head joints as the two people pass and separate.
The city test starts the shipped case and checks all nine well keepers
before looking up the eight people's Bellday destinations.

For the hidden city pass, start at 07:00 on day 0 with a clear sky,
1,800 seconds per day and normal walking speed. Identify Gile, Dunstan,
Warin and Rohese on their way in. Watch the west approach to the ordinary
Lanthorn gathering point, outside the nave. Match the root and speech
records from `averted_gaze` to the projected heads from `hammer_weather`
by actor ID and frame time. Check both faces are unobstructed in the
image. Record a visible return separately when both are still in view
after they part.
