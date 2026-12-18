Status: Implemented and verified (2026-12-19)

# 99. The Ox goes quiet

*The city notices you* · S · Sound · [Article n99](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n99) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/099.webp)

At Lamplight and the Snuffing, let the Hungry Ox by Maren’s Green
carry twenty metres. The first time each evening the player steps
up to the door, hush the room to a scraping stool and a cough.

Let the drinkers outside turn to look. After three seconds bring
the chatter back louder, then let it settle.

## Which door, which people

The painted ox hangs on edge 0 of `named_hungry_ox`, above the lane by
door node 718. The place `pl_lc5o` uses node 530 for work and the cooking
pot, about 29 m away on the other side of the building. Keep that business
where it is. Anchor the sound at the signed opening. Keep the existing
24 × 30 m box for counting company, the ordinary Watch hours and
the 22 m spill limit. With a fixed source, eight metres at full volume
gives about 16% of the near level at twenty metres. The tankard across
the lane must stay independent.

No adult starts beside the sign. Ewart Alder drinks here and Renn of the
Slip settles his father's tab here. Give those two a real evening visit.
They walk to separate places beside the jambs on the baked surface, leave
the walking line open and face out into the lane. Keep their daytime
work, the well keepers, the pot vendor, needs, conversations and other
people's rounds intact. The visit ends by the Watch. Show an ale pot
only in a free hand during the visit. Hang one of the existing horn
lanterns beneath the painted sign while they are there. The lane is in
deep shade even by day.

## First approach

- At Lamplight or the Snuffing, enter the four metres in front of the
  occupied Ox on foot. Exclude flight, the back wall and the opposite
  threshold. Count the Snuffing after midnight with the preceding evening.
  Walking out, looking away and crossing again cannot restart the pause.
- Take just the doorway murmur (`snd_337`) down to 10% for three seconds
  on the presentation clock. The wooden drag starts at 0.32 s and
  ends with a low knock. Prepare that mono recording once at startup.
  At 1.25 s play the shipped cough (`snd_034`) from the opening.
  At 3 s aim for 110% on the running loop, easing that target back to
  the current room level between 5 and 6 s. The clock
  continues even out of range. Keep distance, speech ducking and all
  other sounds, including the theatre and the children, independent.
- Give the settled guests a slightly staggered glance at the player's
  moving eyes through the existing head aim and blend. Release as the
  noise returns. Yield to conversation, offers and existing reflexes.
  This should work in a silent host too. No general staring behaviour,
  new speech, sound percepts or reactions from passers-by.

## Acceptance

1. Check the doorway against the rendered plan and baked street. Follow
   both guests from a normal Lamplight start with the whole cast, the
   shipped case, all nine regular keepers and Bertran at the pot. Check
   arrival, continued presence after a restore and departure.
2. Exercise the real Bevy selector, decoders, spatial sinks and an
   in-memory stereo mixer. Measure spill at 20 m and outside the range,
   both isolated sounds, the three-second dip, overshoot, settling,
   speech ducking and a quick retreat. Check an empty house, another
   approach, the office boundaries, midnight and the next evening.
3. Check actual posed heads and wrists. In one private, silent hidden run
   use the first test's unmodified city checkpoint. Warm up out of range,
   take a neutral reference at eye height in flight, walk into range
   and compare both faces during and after the pause. Repeat the walk.
   Check actual time, entry speed, directed gaze, angles and images.
   The test filter `hungry_ox` covers the checkpoint and game targets.
   Only the full-town test can export the optional private `ox99` slot.

## Implementation and verification

`18f62e8` puts the two evening stops on the street and anchors all three
sounds at the sign. One arrival time drives the room and both heads.
Ewart starts looking at +0.08 s and Renn at +0.32 s. They use the existing
head aim and blend. The once-per-evening flag resets on world load.

All six `hungry_ox` cases passed in the shared run. Job 02 on `0b972e9`
passed all 33 simulation cases. Job 03 confirmed the same town inputs
and private exports on `e53345c`, passed all 34 game cases and built the
hidden run. These included the children's rounds, the puppet theatre
and the existing interruptions to a glance.

### The walk

The plan and navigation check confirmed edge 0 and both walkable jambs.
`regulars_walk_to_the_sign_and_resume_their_round` started at Lamplight
with the shipped case, clear weather, 520 characters and 514 on rounds.
All nine keepers retained their posts and Bertran kept the pot.
Ewart walked 164.68 m and Renn 223.23 m. At 18:48:49 they stood 1.52 m
and 1.58 m from the door. They stayed through a restore and midnight,
then left at the Watch. The drive loaded that exact private checkpoint.

### Sound without speakers

`stereo_murmur_at_twenty_metres_three_second_hush_scrape_cough_and_recovery`
decoded the shipped loop and cough and the generated 22,050 Hz stool.
In 50 ms stereo blocks the room measured 0.010268 RMS at 2.58 m and
0.001721 at 20 m (16.76%). Peak block RMS on the separate effects bus
was 0.065549 for the scrape and 0.049246 for the cough.

| Seconds after entry | 0.50 | 1.00 | 2.95 | 3.05 | 3.60 | 4.95 | 7.00 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Room as % of the same passage without entry | 10.37 | 10.00 | 10.00 | 26.61 | 79.31 | 107.36 | 100.00 |
| With speech during the first three seconds | 1.01 | 0.60 | 0.60 | 18.77 | 76.43 | 107.11 | 100.00 |

The other two sound tests covered the empty room, flight, other doors,
midnight and the next evening. A quick turn and exit to the pot retired
the loop. On re-entry the new decoder reached normal gain within 1%.

### Picture review

Reviewed six distinct 1920×1080 frames after warm-up in the hidden,
muted fake-backend run on clear Highmarket, day 2 at 1×. Each pass
crossed the radius on foot before the camera returned to the same
close view. The two walks triggered one arrival, 3.42 m from the sign
at 8.0 m/s. The rig test also checked the wrists, stagger, moving
target, bystander, conversation priority and release.

| Request time | Observations |
| --- | --- |
| 18:51:11 | `lane` shows both pots, the ox above the lantern and the separate tankard opposite. The lane is dark. |
| 18:52:00 | `before` is an eye-height flight reference. Ewart has an idle side glance. Neither head is tracking. |
| 18:53:37 and 18:53:51 | On foot in `turn` and `hold` (+1.817 s and +2.431 s), both faces turn towards the player. Ewart on the right faces −30.9° and Renn on the left +41.7°. Both match the bearing to the player within 0.02° before rounding. |
| 18:56:10 and 18:57:47 | In `after` and the second approach `repeat`, both face out at about +5° with zero directed gaze. The minimap partly covers Ewart’s pot in the close views. |
