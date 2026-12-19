Status: Implemented and verified (2026-12-19)

# 9. Everybody itches

*People stop being mannequins* · S · Animation · [Article n9](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n9) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/009.webp)

Let idle townspeople scratch their heads, armpits or necks, more often
in poor clothes. Occasionally have them pinch something between their
thumbnails. Look for Aubin Clove, Sible Rud and Ede Clove in the Stone
House and for the same habit in the Shambles.

## What the sketch asks for

The opening on ad8f4de had breathing, glances, weight shifts and #4's
six resting arm positions. The hands had a thumb and a single block
of fingers. The Needle already changed a hand for one passing stride.
There was no scratch or follow-up pinch in the body layers or in the
implemented tickets.

At conversation distance, break the resting silhouette for a few
seconds. Let the arms come loose, lift the right hand, work the fingers
back and forth about six times in 1.5 seconds, then settle back into
the person's own stance. Leave the feet planted and keep breathing.

- Crown. Reach up to the hairline or under the edge of a hood or
  hat. Show the index finger below the iron brim on Ede Clove
  (`p009w`). Do not drive the hand through the hat.
- Armpit. Raise the left elbow and work across the front of the ribs
  to the exposed left armpit, as on Sible Rud (`p005f`).
- Nape. Bow the head, open the elbow outwards and reach behind the
  collar. The fingers must be visible from the side or back.
- Once in five, draw the fingers into view, look down, close the
  thumbnails together in front of the chest, then separate them.
  Leave the item system and prop anchors alone.

Use the ordinary pose clock, at any office. Give each person an
independent phase, a changing target and some variation in the stroke.
Allow one opportunity per 30 seconds in `OutfitClass::Poor` and per
120 seconds in every other outfit. Aubin Clove (`p00b0`) wears the
hood, Sible wears a labourer's clothes and Ede wears the watch uniform.
Apply the same rules in the Shambles and elsewhere in town.

## When hands are free

Use the near standing pose only. Allow a settled inmate in the Stone
House with free hands. Exclude the real occupant of the Bellstand
stocks, an escort or a person in their grip. A pending walk or errand
still owns a body while its speed is zero. Respect speech, listening
to a direct address, gestures including a beckon, sale, offer, dance,
carrying in any grip, a cane, a lantern, a cradle, the wheel, seated
work and the entire wall lean. Yield both wrists and fingers together.
Skip an interrupted opportunity, including its pinch. Leave no bent
wrists or special hands behind when the camera moves away.

## Acceptance

Count the opportunities, targets and pinches for different neighbours
and clothes. Inspect the propagated arm and finger positions through
the stroke and the gap between both thumbnails. Check the return to
rest, interruptions and distance changes on articulated puppets. Use
the shipped case, full opening cast and all nine well keepers for
simulation checks. Distinguish Aubin at liberty within the room from
Aubin physically locked in the stocks on a market day.

In the integrated debug game, use a fresh, hidden, silent opening
with the fake backend and private data. Let the city come online and
discard a warm-up. Inspect a sequence in the Stone House, including
the approach, working fingers, pinch and release. Match the actual
clock, person and pose to the pictures. Reject black, repeated,
obscured or mistimed frames. Check the other targets against the
articulated bodies and the same timing outside the gaol.

## Implementation

The close pose uses three shared skin meshes. A two-link arm reaches
a moving index pad, follows the rim, ribs or neck and withdraws. The
pinch turns both wrists and closes two small, lighter thumbnail plates.
The first 0.48 seconds let the usual clasp unfold. The 0.64-second
lift leads to 1.50 seconds of rubbing at 3.88–4.12 Hz. The optional
pinch adds 1.76 seconds before the 0.64-second return. No simulation
command, prop, sound, save field or route is added.

## Simulation and rig checks

All simulation fixtures open the installed case on day 2 with the
normal player start, 520 characters, 514 enrolled and the nine named
well keepers. The Waning wall test also requests 1,000 residents.
The fake backend, disabled speech synthesis and clear weather keep
the tests local and reproducible.

Only the renderer's private copy selects people, their existing held
items and the player. Its presentation clock can skip quiet intervals
while the full simulation stays at the sampled instant. The priority
tests inject presentation signals for speech, gestures, gait and the
arrival of a handle. The catch and the shoulder load are ordinary
inventory. The stock test uses the real High Wick transfer and checks
both forearms against the holes in the boards.

- The half-hour cadence test covered the opening cast, including Noll
  Mott in the Shambles. It counted 60 opportunities per person in poor
  clothes and 15 otherwise, evenly split across the three sites. Every
  fifth included the pinch. Busy people skip their turn.
- At the Stone House, 61 samples at 40 Hz per rub showed five to seven
  peaks, over 30 mm of fingertip travel along each target and over
  8 mm of forearm movement. Aubin’s thumbnail vertices went from
  over 85 mm apart to under 2 mm and back beyond 85 mm. The three
  bodies returned to rest with unchanged roots and prop anchors.
- `ede_under_the_iron_brim_at_her_post_drawer_and_seated_worker`
  followed Ede Clove on her ordinary route until she settled within
  6 m of the Stone House, hands free and still wearing her kettle helm.
  The renderer sampled her crown reach at that position. At all 61
  samples the index pad was 7–24 mm below the mounted brim, the whole
  hand stayed below it and the fingertip swept over 30 mm. Ede and the
  Shambles were checked without screenshots.
- A stationary well drawer, a seated worker and a resident leaning on
  a wall kept their jobs or poses. The High Wick stock kept both of
  Aubin’s forearms within 2 mm of the openings. Speech, direct address,
  wave, beckon, walking, distance and a pail arriving mid-pinch all
  released the special hands. The brass catch and firewood kept their
  original parents and arm rotations through a scratch opportunity.

## Stone House pictures

The 40% worker ran two fresh, hidden, silent day 2 openings at
1920×1080 with the full cast, fake backend and same `b0eb775` binary.
After discarding the warm-ups, I matched each frame to camera targets,
joint records and the Dayspring clock. Nearby name labels can overlap.

- `ambient-009-034-game-20261219-01` caught seven frames of Aubin
  (`p00b0`) at 07:17:48–07:19:38. He unfolds his arms, works under
  the hood, bows, brings his hands together and lowers them. The dark
  hood limits the view of the fingertip. The recorded nail gap falls
  from 97.7 mm in `apart` to zero in `pinch`. The first image write
  delayed both later camera moves past their targets.
- `ambient-009-034-game-20261219-02` took the first warm-up
  asynchronously. Five frames of Osanne Tarn (`p0057`, 07:20:42–07:21:50)
  show her elbow lifting and fingers working behind the collar. Five of
  Sible Rud (`p005f`, 07:23:09–07:24:18) show her left arm lifting and
  right hand crossing to the armpit. The prompt overlaps part of her
  hand in `rub`. The fingers show below it in `back`. The logged
  fingertip positions in these two frames differ by 35 mm.
  She is at rest in `after` at 07:25:36.
- In #34’s separate private market checkpoints, Idonea Pell keeps
  the basket in `lane`, `watch` and `linen` at 61.806–64.212 s, within
  her calculated 60.960–64.220 s opportunity. The handle stayed at
  the palm in all 12 recorded samples, including the covered walk.

## Integrated results

The pair passed 95 simulation checks, 43 client checks (all eight
for #9) and 92 regressions across the jobs. The first client run
passed 40 of 43. `catch_firewood_and_incoming_handle_keep_their_grips`
now takes each carrier’s next opportunity on the shared clock, keeping
every grip assertion. It and both basket tests passed on `3fc09de`.
Only test code changed between revisions.
