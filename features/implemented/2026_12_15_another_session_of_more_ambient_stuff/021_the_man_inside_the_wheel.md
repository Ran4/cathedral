Status: Implemented and verified (2026-12-18)

# 21. The man inside the wheel

*Work you can watch* · S · Animation · [Article n21](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n21) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/021.webp)

Fit a timber treadwheel to the existing crane in Coswald’s Yard. While Noll
Limeburn works at Dayspring and Waning, match his steps to the wheel and
hoist a dressed block. Let it hang and turn when he rests at High Wick.

Check the worker, wheel and block together in motion and at rest. Keep the
yard walkable and the existing navigation intact.

## What the player sees

- Keep the post and reach of `coswald_crane` at (244.5, 99.4). Replace its
  short, loose chain with a continuous line from a winding drum, over two
  sheaves, down to a sling around a dressed limestone block. Scatter cutting
  chips under it. Keep the outer Serle cranes as they are.
- Put a roughly two-man-high timber wheel beside the post. Give it separate
  treads, rims, spokes, a supported axle and an open view of the worker.
  At normal speed the ascent in the sketch takes 30 seconds. Noll's feet
  drive the tread back under him. On the way down he checks the returning
  wheel. A pause stops his gait, the wheel and the windlass together. The
  suspended block still turns a little on its line.
- Work at Dayspring (07:00–12:00) and the Waning (15:00–18:00), with a
  longer hold at High Wick. Park on the chips for the night. Keep Bellday
  prayer, the walk home at Lamplight and ordinary interruptions. When asked
  about ropes at the wheel, Noll asks what the stone weighs. His sheet ties
  that evasion to his father's fall. This is a roleplaying cue.

## Implementation boundaries

- Give `b0nll` a zero-leash route. Use a short spur in the rooms graph so
  the last step puts his soles on the tread and faces him along its travel.
  A single street point would leave both height and approach yaw to chance.
  No new collider, street bake, duplicate actor, or movement of his root by
  the renderer. The yard's stone piles and stalls remain untouched.
- Use one clock and one measure of travel for the winding, the changing
  rope length and the gait. Only the real operator at his post can drive
  the wheel. Project the steps through the existing walking layer, retaining
  body proportions, idle breathing, hand grips, speech and gaze.
- The axle groan belongs at the wheel and follows its motion. Use a short
  deterministic spatial sound that ducks for conversation. No new actor
  percepts or edits to the oven, market or bread queue.

## Checks

- Load the shipped rooms and routes against the baked map. Walk Noll onto
  and off the tread and check endpoint, heading, leash and office changes.
  Check linked motion, rest, absent operator, clock boundaries and the real
  rig. Check the axle's samples and playback policy without a sound device.
- In the shared hidden debug build, view the full crane and a close side
  view across several strides, a lift, a hold and a return. Inspect the
  soles, spokes and axle, both rope ends, the load above the chips and the
  High Wick hold. Use clear weather, a private session and the fake backend.

## Result

Noll enters through the open side of the wheel. The final two steps
put his feet on the boards and turn him along the tread. Twenty strides
turn the drum 2½ times and lift the stone 3.14 m in 30 s at 1×. When
Noll steps away the brake holds the load. The stone still turns on its
sling. His sheet prompts him to ask about the stone’s weight when asked
about ropes. The fake backend cannot verify a live reply.

- The 40% worker built the game on `3d6236f` in
  `ambient-021-026-027-030-20261218-01`. The ordinary workspace run
  passed 2,218 tests with 44 ignored and no failures. The job returned
  exit 1 because the bread queue images missed the intended hours.
  The follow-up below passed all three image checks.
- All ten `treadwheel` tests passed, two in the sim and eight in the game.
  They cover the route home, approach and facing, board contact, the
  full shift and an empty wheel. The sound tests checked deterministic
  samples, ducking and spatial playback requests without opening a device.
  Both room checks, 36 body tests and 13 hand tests passed.
- Reviewed 22 distinct 1920×1080 captures after warm-up in a hidden,
  muted session. The empty wheel at 07:11 and Noll mid-step at 08:17
  show his arrival from his regular start. In the 13 side views the
  stone reaches the chips, rises, hangs and descends again. The sling
  knot tracks the expected line length within about two pixels.
- At 12:44 and 12:46 the spoke angle and load height match while the
  stone turns in the sling. At 15:41 and 15:45 Noll is off the tread and
  the brake holds again.
- In `ambient-021-026-030-20261218-02` the same debug binary started
  at the Waning with Noll at his normal spawn. All 12 further captures
  were distinct. The high view shows the line over both sheaves. A stall
  partly obscures the stone in the side view, but the load is down on the
  chips at 16:12 and rising again by 16:16. The close views at 16:25 and
  16:26 show Noll shifting his weight as the axle turns. All 34 captures
  used clear weather and 1× speed after discarding both warm-up frames.
