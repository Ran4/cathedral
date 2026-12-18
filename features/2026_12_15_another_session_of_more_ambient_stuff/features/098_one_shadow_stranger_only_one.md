Status: In progress (2026-12-18). Code and checks written. Shared build, test run and picture review pending.

# 98. One shadow, stranger, only one

*The city notices you* · L · [Article n98](../index.html#n98) · [Sketch](../sketches/098.webp)

Late in the Waning, let the player cast a long shadow across the
Wickmarket. Have two errand children run up from behind, stamp on
the shadow’s head and shout “One!” before scattering back to the
stalls.

## What makes a shadow

The player is currently just a controller and camera. Give the controller
a walking silhouette on the sun's shadow maps, invisible even looking
straight down. Keep the existing daylight, cascades and first-person
camera. Hide the caster in flight and when the key belongs to #52's moon.
No second light or painted shadow.

Use the daylight transform that actually lights the street. Its target
is 40 m along Z from the origin. Project the middle of the caster's head
onto the paving along that ray. At about 17:20 the shadow should reach
roughly four metres, mostly towards +X and a little towards +Z. Test for
solid obstructions and the cloth above the stall counters. A roof, an
absent light or a disabled shadow map cannot start a game.

## The errand

Nan Skep (`p005t`, seven) and Corin Rook (`p0060`, ten) already work
at the Wickmarket in the Waning. Use their real rounds and #1's bodies.
The title alone also matches adults. Keep both out of play on Bellday
and whenever another duty replaces the market leg.

There is a scheduling problem even with all nine wells staffed. At the
ordinary 3,600 s day an early, optional refill falls due after about
380 m of walking. From Step Cistern via their household doors the baked
routes to work measure about 585 m and 707 m. Give just these two time
to finish that leg. If necessary draw water before setting out, carry it
home on the usual route, and leave the next optional trip until after
the errand. On the walk to work alone they hurry at 2.6 m/s. Keep
real thirst, priority for a parched child, the normal
queues and the return with the pail. Preserve meals, other errands,
conversations, shelter, custody, hand props and every keeper's post.

On clear evenings in the last hour before 18:00, look for the player
on foot in the market with a long shadow on open, walkable paving. Require
both children free and present. Take separate paths behind the player,
pass on opposite sides, and converge on the projected head. Follow a
small step and the moving sun. Give up if the player gets away, the
light fails or either child's duty intervenes. Never place a child by
changing coordinates. Let both reach the head before lifting a knee,
stamping together and throwing their arms up. Play one local, spatial
“One!” with a readable caption. The mono take mixes two short sole
impacts with two pitches of the same offline CMU Flite SLT utterance.
Corin's ordinary speech anchor carries the word even with audio off.
Scatter to two different stalls and
resume the ordinary round. Count once per day, including across reloads.

## Acceptance

- Check the actual light and projected head against the clock, weather,
  street surface, cover and night handover. Check layer isolation,
  child stature, sole contact and one voiced, captioned impact offline.
- Walk the full town with the shipped case, ordinary keepers, food,
  water, crowd and clock. Verify a working day separately from the
  controlled clear evening. Measure both walks, the distance from each
  foot to the head, interruptions, dispersal, reload and repeat limits.
- Use a private checkpoint taken before the encounter, with both children
  on their own routes. In the shared hidden, silent game inspect a clear
  view down the shadow, both arrivals, the stamp and caption, then the
  return. Record the actual clock, day and weather with the frames.

## Verification plan

The `one_shadow::` filter covers the clock, the compositor, the rigs,
the caption and decoded sound, and two full-city walks. One takes the
normal Highmarket opening at 07:00 with weather seed 7553. For the other,
start at High Wick on the same day and hold the weather clear. Keep
the 3,600 s day throughout. The test can export a private checkpoint
with `CATHEDRAL_98_EVIDENCE_DIR`. It waits for the real arrivals and
17:26, when the head should fall just short of four metres away.

Stand at X −11.5, Z 244.5 and face −104° with −24° pitch. Compare
the same paving in flight and on foot. On each shot compare the actual
right soles against the projected hood and match the image by virtual
time. Inspect both approaches, the raised knees, contact, the single
caption and the separation back to the provisions and bread pitches.
