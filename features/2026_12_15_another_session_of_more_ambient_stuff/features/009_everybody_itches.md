Status: Code ready (2026-12-19). Integrated build, tests and image review pending.

# 9. Everybody itches

*People stop being mannequins* · S · [Article n9](../index.html#n9) · [Sketch](../sketches/009.webp)

Let idle townspeople scratch their heads, armpits or necks, more often
in poor clothes. Occasionally have them pinch something between their
thumbnails. Look for Aubin Clove, Sible Rud and Ede Clove in the Stone
House and for the same habit in the Shambles.

## What the sketch asks for

The opening on ad8f4de has breathing, glances, weight shifts and #4's
six resting arm positions. The hands have a thumb and a single block
of fingers. The Needle already changes a hand for one passing stride.
There is no scratch or follow-up pinch in the body layers or in the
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

## Implementation and verification plan

The close pose uses three shared skin meshes. A two-link arm reaches
a moving index pad, follows the rim, ribs or neck and withdraws. The
pinch turns both wrists and closes two small, lighter thumbnail plates.
The first 0.48 seconds let the usual clasp unfold. The 0.64-second
lift leads to 1.50 seconds of rubbing at 3.88–4.12 Hz. The optional
pinch adds 1.76 seconds before the 0.64-second return. No simulation
command, prop, sound, save field or route is added.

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

The keeper test follows Ede's normal route until settled at the Stone
House with her own equipment. In that snapshot it measures a complete
crown beat against her mounted iron brim. It also checks a drawer at
the wells and a trade at a real seat. The cadence check covers the
cast, including Noll Mott in the Shambles.

The separate debug drive keeps the full opening crowd. The camera
visits Aubin, Osanne Tarn and Sible in turn. Expected opportunities
begin at 44.50, 51.70 and 57.88 seconds of presentation time. Compare
the propagated joints and actual game clock with the pictures before
accepting the sequence. Ede has a directed rig check of her own.
