Status: Implemented and verified (2026-12-18)

# 98. One shadow, stranger, only one

*The city notices you* · L · Simulation · [Article n98](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n98) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/098.webp)

Late in the Waning, let the player cast a long shadow across the
Wickmarket. Have two errand children run up from behind, stamp on
the shadow’s head and shout “One!” before scattering back to the
stalls.

## What makes a shadow

The player started with just a controller and camera. Give the controller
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
Scatter to two different stalls and resume the ordinary round.
Count once per day, including across reloads.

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

## Result

The sun and its cascades share a private layer with the walking body.
The host projects the hood onto stone or cobbles and checks light at
both ends and halfway along. From 17:00 a 3.0–5.6 m shadow can start
play with at least 12 real seconds left before Lamplight. Both children
follow their work routes, then trot at 2.95 m/s. The pose leaves gaze
alone. Contact at 0.72 s triggers one spatial clip and a 1.8 s caption.
Reload preserves the count but requires fresh light to continue a chase.

## Integrated checks

`ambient-086-088-098-092-sim-20261218-02` passed both checkpoint tests
on `04acc5f` after correcting when the test reads each shadow report.
Combined simulation result 63/63. Both walks used the shipped case,
all nine regular keepers and Highmarket day 2.

- From 07:00 with ordinary weather, Nan and Corin walked
  2,695.1 m and 2,692.0 m by 17:20. Both returned water, reached their
  stalls and left after the bell without playing.
- From 12:00 with clear weather, both delivered water and walked
  907.6 m and 1,139.7 m. The private checkpoint at 17:26:04 caught
  them free at their stalls with the player still at the Lanthorn. After
  a 0.34 m player step the pair reached the head at +4.35 s and were
  back at their posts at +10.35 s. Separate branches checked loss of
  light, rain, a fleeing player and a new `go_to` order.

`ambient-086-088-098-092-game-20261218-01` passed all five #98 game
tests and eight related bridge and caption tests. The shared run passed
109/111, with failures in #86 and #92. Tests covered the real daylight
compositor, moon handover, walls, stall cloth and the 68% and 79% rigs.

### Sound and caption

`decoded_take_has_two_sole_attacks_a_voiced_count_and_a_quiet_tail`
decoded the shipped mono take at 22,050 Hz. Its 19,845 samples peak
at 0.781. The two sole windows (0–12 and 26–38 ms) measured 0.328 and
0.385 RMS. All seven 800-sample windows from 120–400 ms passed the
voicing check. The last 170 ms were silent.
`a_single_spatial_one_and_caption_even_muted_no_replay_after_load`
checked the same bytes at the head, gain 0.86 or 0.24 during speech,
spatial scale 0.25, a single caption even when muted, expiry and no
repeat on load. These checks used no audio device.

### Picture review

Reviewed eleven distinct 1920×1080 frames after warm-up in the hidden,
muted fake-backend drive. Times are requests on clear Highmarket at 1×.
The HUD rounds to minutes.

| Time | Views and observations |
| --- | --- |
| 17:28:21–17:29:04 | `air` showed bare paving. On foot in `shadow`, the 3.97 m silhouette darkened the torso patch by a median 59 levels out of 255. The view stayed unobstructed. |
| 17:30:02–17:30:19 | `cross` showed two smaller shadows arriving from behind. In `near` the children ran past on opposite sides. |
| 17:30:38–17:30:56 | `lift` caught the turn at +0.10 s. In `count` at +0.82 s both children had their arms up and their boots on the 4.03 m shadow's head. Its centre projected to pixel (984, 498). The right soles were 0.140 m and 0.097 m from that centre. One readable “One!” appeared above Corin. |
| 17:31:13–17:31:46 | In `cheer` the arms came down. The caption followed Corin in `away` and had expired by `home` as the pair split up. |
| 17:32:30–17:34:51 | `return` and `clear` showed the player's shadow alone again. The stalls were behind the camera. The final position log put both children exactly back on their separate marks in `Counted`. |

The frames bracketed the peak knee lift. The rig test measured both
right soles above 0.145 m at +0.45 s and within 3 mm of ground height
at impact. Night handover was checked in the compositor test.

## Repeating the checks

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
