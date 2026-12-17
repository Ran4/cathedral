Status: Code and focused tests ready (2026-12-17). Shared build, test run and
visual verification pending. Keep queued until integration and review.

# 21. The man inside the wheel

*Work you can watch* · S · [Article n21](../index.html#n21) · [Sketch](../sketches/021.webp)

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
  Leave the ticket here for the integrator until the checks have run.

## Shared verification plan

- Use the workspace test filter `treadwheel` for the sim, geometry, motion,
  puppet and silent audio checks. Also run
  `the_round_content_parses_and_every_destination_resolves` and
  `the_built_rooms_agree_with_rooms_json` against the expanded graph.
- Start the integrated debug game on Highmarket at 07:00. Discard the first
  capture. Compare the empty wheel to Noll's arrival, then the two close
  views of his boots. Follow the marked spoke and stone together for a
  whole cycle. Each lift should take 20 strides and 2½ turns for a rise of
  about 3.14 m.
- Compare two High Wick frames four seconds apart. Look for an unchanged
  spoke angle, line length and block height but a different facing of the
  stone. Check that the wheel resumes at the Waning. Inspect each frame at
  1920×1080 with scale 1, check its recorded office and reject blank or
  repeated frames. Keep the game hidden and muted throughout.
