Status: Code and tests ready (2026-12-18). Shared build, test run and visual review pending.

# 55. The wind takes hold of the washing

*Night, wind and weather* · S · [Article n55](../index.html#n55) · [Sketch](../sketches/055.webp)

Let a gust travel down Crookneck Lane, lifting the washing one line at a
time until a sheet stretches out overhead. Keep the cloth fixed to the
rope and let the hems fall back in the same order.

Follow the weather’s wind direction and strength. Check the passing gust
in both Crookneck Lane and Tanners’ Slip.

## What moves

The city already strings the ropes and picks the pieces, colours, creases
and clearances. The old two-row strips hang still. Keep the rope sag,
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
hide the entire spans from the street. Rehang just these lines in the open
corner at the lane’s approach, between that warehouse and the facing end
of `named_moorings_4`. Seat both ends in the existing walls, keeping the
original heights and the same amount of washing centred on each span.
Keep every other line in place. No posts, new colliders or ground changes.

## Implementation

The 146 lines share a vertex shader and one storage buffer. The buffer
holds the current and previous swing about each rope and a ripple phase.
The mesh carries the line index and drop in UV1 and the peg-to-hem weight
in vertex alpha. Splitting a sheet between city tiles preserves these
attributes. A gust travels 36 m between crests. Its speed follows the wind
and its lift depends on the component across each rope. The still-air
threshold is 0.35 m/s. Once the last hem settles, buffer uploads stop.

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

### Views for the shared check

Use the normal day length, seed 7553, day 3 at High Wick. At Tanners’ Slip
use `tp -303.093 0.95 -256.895 -78.13 18` in the dry timeline wind.
Expect the inner, middle and outer spans to lift in turn. Use
`weather fog 0` and wait for the wind to die before taking two still
references here and two at `tp 159.001 1.30 20.518 82.68 22` on Crookneck
Lane. Then use `weather downpour 0` for strong wind with zero rainfall.
Track the far, middle and near hems against their rope at each capture’s
virtual time. Compare both the lift and the return across the sequence.
