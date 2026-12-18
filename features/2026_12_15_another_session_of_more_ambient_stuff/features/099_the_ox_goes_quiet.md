Status: Code and tests ready (2026-12-18). Shared build, test runs and visual verification pending.

# 99. The Ox goes quiet

*The city notices you* · S · [Article n99](../index.html#n99) · [Sketch](../sketches/099.webp)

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
