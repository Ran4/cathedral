Status: Implemented and verified (2026-12-18)

# 55. The wind takes hold of the washing

*Night, wind and weather* · S · Animation · [Article n55](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n55) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/055.webp)

Let a gust travel down Crookneck Lane, lifting the washing one line at a
time until a sheet stretches out overhead. Keep the cloth fixed to the
rope and let the hems fall back in the same order.

Follow the weather’s wind direction and strength. Check the passing gust
in both Crookneck Lane and Tanners’ Slip.

## What moves

The city already strings the ropes and picks the pieces, colours, creases
and clearances. The old two-row strips hung still. Keep the rope sag,
cloth spacing, dyes and woven linen. Give the cloth enough rows
to bend from the pinned top through a belly to a loose hem. At the peak of
a strong crosswind a sheet should reach nearly horizontal. It should
settle between gusts, with smaller, faster folds near its free edge.

Read the smoothed weather's X/Z velocity in metres per second (the direction
the smoke travels) and its gust strength. Advance a common front through
world space. The crest and release reach the upwind line first, even if
two pieces fall in different mesh tiles. A turn in the wind changes which
line leads. Ease out to the resting drape in still air and ease back in
without a jump. The clear preset already has a light breeze.

## Rendering boundary

Only the tiled `Laundry washing` batch gets the vertex deformation. Share
one material across those tiles, preserve their distance fade and keep
the shadow and depth passes on the moving surface. Keep the rope, awnings,
other cloth and the crane's linen tackle on their existing materials.
No per-piece entities or frame-by-frame mesh uploads. Leave the weather
simulation, lighting, buildings and navigation alone.

## Exterior seats

Crookneck Lane already has a street view. Both wall probes for each of
Tanners’ Slip’s three lines (segment 2, slots 1, 7 and 14) land inside
the same closed warehouse, `named_moorings_1`. Its solid walls and roof
hide the entire spans from the street. Only these lines moved to the open
corner at the lane’s approach, between that warehouse and the facing end
of `named_moorings_4`. The ends sit in the existing walls at the original
heights, with the same amount of washing centred on each span. Every
other line stayed in place. No posts, new colliders or ground changes.

## Implementation

The 146 lines share a vertex shader and one storage buffer. The buffer
holds the current and previous swing about each rope and a ripple phase.
The mesh carries the line index and drop in UV1 and the peg-to-hem weight
in vertex alpha. Splitting a sheet between city tiles preserves these
attributes. A gust travels 36 m between crests. Its speed follows the wind
and its lift depends on the component across each rope. The still-air
threshold is 0.35 m/s. Once the last hem settles, buffer uploads stop.
Each piece has five columns and nine rows. Its pinned row stays fixed
while the lower rows swing and ripple. The same deformation runs in the
depth and shadow passes. The original linen still serves the crane.

## Acceptance

- Check pinned geometry, hem freedom, wind strength and reversal, the delay
  between lines, and the actual washing tiles and material in focused tests.
- Check the three old spans against the building footprints, the new seats
  against the façades and the space between them for clearance. Include
  unchanged lines from both Crookneck Lane and the adjoining river lane.
- In the integrated hidden game, use daylight and a fixed view along each
  street. Discard a warm-up frame. Record a quiet reference and a sequence
  through a gust at each spot, with the actual clock and wind for each
  capture. Compare the same hems against the fixed rope and façades as the
  nearer and farther sheets lift and fall. Check that the pegs stay put
  and that neither rain streaks nor a camera change account for the motion.

## Integrated verification

The 40% worker ran `ambient-040-046-053-055-20261218-01` on `91454d2`.
All 86 selected tests passed, including the five in `city::laundry::tests`.
They checked the three pegs across a tile boundary, lift and release one
second apart on ropes 6 m apart in either 6 m/s wind direction, easing to
rest, the three exterior spans and the real city's shared material and
pose buffer. The city entity budget test also passed.

`55-lanes` used one hidden, muted debug game with the fake backend, seed
7553 and a 3600 s day. The game reported 146 lines and no shader or
pipeline errors. After discarding the warm-up I reviewed 37 distinct
1920 × 1080 frames. All were dry, on day 3 at High Wick. The cloth kept
its weave and dyes. The rope and top edges stayed attached in both views.

- **Tanners’ Slip**, `tp -303.093 0.95 -256.895 -78.13 18`. All three
  lines were visible outdoors between the two warehouses. In the timeline
  wind (XZ about −1.44, +4.17 m/s), the inner red hem rose first in
  `slip_12` at 12:18:21, the middle white sheet followed in `slip_13`
  at 12:18:40 and the outer row swept up in `slip_14` at 12:18:59.
  The earlier wave in `slip_05` through `slip_08` settled in the same
  order. The inner red patch began at pixel row 599 in both calm views
  and `slip_15`. Its lowest visible row changed from 697 to 655.
- **Crookneck Lane**, `tp 159.001 1.30 20.518 82.68 22`. With
  `weather downpour 0` (XZ +6.20, +1.80 m/s), the far row lifted in
  `lane_06` at 12:29:50, the middle in `lane_07` at 12:30:01 and the
  nearest in `lane_08` at 12:30:18 (74.675, 75.168 and 75.880 virtual
  seconds). In `lane_09` the closest sheet stood out overhead against
  the sky as the far row fell. The middle dropped in `lane_10`, the
  nearest in `lane_11`–`lane_12`. At x = 1190 the exposed rope stayed
  on rows 351–357. Two `weather fog 0` references at each stop showed
  stationary hems in 0.26 m/s air.

Drive held the cameras in flight mode. Both XZ positions and all three
new span centres are on the baked walkable grid. The Slip eye was 1.60 m
above ground. Some distant pieces overlap and the nearest undersides are
dark against the sky. Frame times bracket the motion, with the exact
propagation delay checked separately in the timing test.
