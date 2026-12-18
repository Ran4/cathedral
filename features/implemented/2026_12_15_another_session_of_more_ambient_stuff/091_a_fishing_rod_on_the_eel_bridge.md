Status: Implemented and verified (2026-12-19)

# 91. A fishing rod on the Eel Bridge

*Up high and outside the walls* · S · [Article n91](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n91) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/091.webp)

Rig a fishing rod on the Eel Bridge above Maren’s Green. Let the
line hang straight down over the dry paving, clear of passers-by.

Change the catch each day. There should always be something on
the hook, from a shoe to a grey clerk’s glove.

## The last fishing place

The former Cut is dry. Keep this an unattended still life, with no fisherman,
water, prompt, new collision, route or save state. Lowmarket is a good day to
notice it. The tackle stays up at every hour on every day.

The plan's centre for place 31 is inside the overlap with Alder Moorings
warehouse 3. The fish board at `maren_fixture_07` and the warehouse arcade
also crowd that end. Use the exposed +X side of `named_eel_bridge` towards
the other end, 5.06 m back from its +Z corner. The gallery is closed. Lash
the butt to the actual bottom rail at the stud near (-242.50, 4.34, -247.16),
where the lane opens onto Maren's Green. Keep the existing wall intact.

Give the cane the sketch's taper, dark bindings and loaded, downturned tip.
Drop one taut line straight down from it, with a red and white float and a
curled iron hook. Its bend sits about 2.82 m high, a little over three metres
out from the gallery. The catch hangs around 2.6 m above the flags. Leave at
least 2.40 m of clear air even under the longest catch.

## What was biting

Use the signed simulation day modulo five. Day 4 to Lowmarket on day 5
plays the scene in the article. The five-day cycle drifts across the week.

| Remainder | Catch |
| --- | --- |
| 0 | A russet shoe with its dark sole coming away |
| 1 | A long brass key with an open bow and cut teeth |
| 2 | A green bottle tied by the neck |
| 3 | A small copper pail on its bail |
| 4 | A grey clerk's glove hanging by the cuff |

Build the five shapes once. Show one from the first frame, using the shoe
until there is a clock. Follow the published day at midnight, including a
large jump or a return to an earlier day. Keep the rig fixed.

## Acceptance

* Exercise the actual visibility system against the simulation clock across
  midnight, five distinct catches, wraparound and a backwards jump. Check
  the meshes, including attachment to the hook and clearance over the paving.
* In the built city, check the contact with the gallery framing, free paving
  below and sightlines to the line and hook from standing eye height.
* In one shared hidden run, discard a warm-up shot, frame the gallery from
  the lane and compare the glove and shoe from the same spot on consecutive
  days. Check the captured clocks and the visible shapes in the images.

## Verification

All three `city::fishing_rod::tests::` cases passed in the integrated
`--workspace --bin cathedralbevy` run on `e53345c` in
`ambient-091-074-099-game-20261218-03`.

* Bevy showed exactly one catch before and at each of six midnights. The
  same five entities survived clock jumps in both directions.
* Rays through the five meshes distinguished the loose sole, key bow and
  teeth, bottle neck, pail handle and separate fingers. Each catch reached
  within 12 mm of the bend and left at least 2.40 m above the paving.
* In the built city the saddle straddled the sill surface at X = −242.37.
  The paving below was walkable. From both approaches and beside the hook,
  rays from standing eye height reached the line on both sides of the float,
  the shank, the upturned point and the catch without hitting the buildings.

I reviewed six distinct 1920 × 1080 views on foot in one hidden run after
discarding the warm-up. The capture records show clear weather and normal
speed in every view. The camera stayed at (−239.65, 0.91, −245.66) as the
clock advanced from day 4 to Lowmarket. The hook stayed in place while the
glove changed to the shoe. The other three catches were checked in the mesh
and clock tests.

| View | Day | Game time | Visible detail |
| --- | --- | --- | --- |
| `green` | 4 | 13:09:37 | Glove above the dry lane and passing walkers |
| `lashings` | 4 | 13:13:48 | Bindings around the saddle against the gallery rail at the stud |
| `glove` | 4 | 13:17:42 | Grey cuff, thumb and four fingers under the iron bend |
| `shoe` | 5 | 13:16:19 | Russet toe and dark sole hanging loose |
| `rod` | 5 | 13:20:23 | Bent cane and taut line through the red and white float |
| `lane` | 5 | 13:24:49 | Line, hook point and shoe against the sky from the other side |
