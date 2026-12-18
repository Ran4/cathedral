Status: Implemented and verified (2026-12-18)

# 68. Two fingers on the eyelid

*Rites and small superstitions* · S · Animation · [Article n68](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n68) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/068.webp)

At the narrowest point of the Needle, let passers-by bow their heads,
lay two fingers flat over the left eye and hurry on.

Let a mason cover both eyes with one palm for a breath. Lower the hand
as the walker passes and leave the gesture unexplained.

## What should be visible

* From either end, at any hour, the chin dips as the left hand rises.
  Two distinct fingers rest diagonally across the walker's own left lid.
  The other eye stays visible. A mason instead lays one broad palm across
  both eyes. The hand falls on the far side, about a second after it rose.
* Keep walking throughout. The feet, route, pace and the Needle's rule for
  yielding stay with the ordinary walk. Give the hand and head back to
  their usual poses on interruption. Existing gestures, speech, offers,
  custody and carried goods keep priority. Leave the right hand free for
  its lantern at night.
* Only a passage through the bend qualifies. The 1.2 m road runs from
  (-91, 189) through (-113.4, 161) towards (-157.5, 112). The baked
  waypoint is (-113.375, 161.125). Allow for the lanes walkers actually
  use there. The two side approaches, the 14 m waiting circle, an idle
  person at the bend and someone walking away from a fresh start there
  must not start the gesture. Once per crossing, including a return trip.
* This is a local pose on the visible puppet. No new action, perception,
  dialogue, prompt, player instruction or persisted state.

## Acceptance

Exercise both directions on the shipped street graph with real lane
offsets. Measure the fingers and palm relative to the bowed face, compare
the legs and held objects with the ordinary walk, and check release on
exit, stopping, interruption and leaving close view. Check the mason
choice against the authored cast. In one private, silent, offline drive,
discard a warm-up frame and inspect both variants from the front and the
return to normal walking. Record the actual time and position at capture.

## Verification setup

The route test and the private drive open at Dayspring on day 2 with
the whole city and the normal case. Dunstan Hook heads for the Tallage
on his own round. Two test-only work posts send Jonet Quern and Renn
of Ostrelle the other way. These change only the destinations of their
Dayspring legs. Both keep their original homes, starting positions and
jobs. The test checks the nine well keepers before following the walkers.

The debug observer only reads the pose. It is gated on a named,
headless, offline drive.

## Verified on 2026-12-18

All six `smart_actors::body::needle::tests` cases and
`body_assets_are_a_bounded_shared_set` passed on `deb801e` in the
capped job `ambient-067-068-072-075-20261218-01`. The two procession
tests passed with the same rig. It has 29 shared meshes and 119 materials.

* Across four lane offsets in both directions, all 16 through passages
  triggered once and all eight side crossings stayed clear. The ten
  masons matched the full cast.
* `full_opening_walks_bow_in_both_directions_and_release_their_hands`
  sampled contact for Dunstan at 19.40–19.60 s, Jonet at 52.00–52.40 s
  and Renn at 87.60–87.80 s. Each had the ordinary hand, wrist, forearm
  and head pose back beyond 1.25 m.
* The rig checks measured both reaches against the bowed face. The legs
  and lantern arm were unchanged. Firewood kept its grip. A nod, stale
  motion and loss of close view restored the wrist.

One silent 1× run (3,600 s per day) produced four distinct 1920 × 1080
frames after a discarded warm-up at 34.654 s. No saves were loaded or
created. Recorded day 2 times use the full clock fraction.

| Walker | Contact time | Position (x, z) in m | Bow | After passing | Pitch after |
| --- | --- | --- | ---: | --- | ---: |
| Jonet Quern | 07:20:50 | (−113.75, 161.21) | −17.7° | 07:23:56 | 0.0° |
| Renn of Ostrelle | 07:35:00 | (−114.78, 161.99) | −16.9° | 07:39:01 | 0.0° |

In `two_fingers`, two distinct tips cross Jonet’s left lid diagonally
and her right eye is clear. In `palm`, Renn’s broad left hand spans
both eyes under his hat brim. In `jonet_after` and `renn_after`, both
eyes are visible, the head is level and the hands are back down.
