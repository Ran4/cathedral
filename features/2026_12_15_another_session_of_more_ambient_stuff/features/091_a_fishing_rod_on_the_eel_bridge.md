Status: Code and tests ready (2026-12-18). Shared build, test run and visual review pending.

# 91. A fishing rod on the Eel Bridge

*Up high and outside the walls* · S · [Article n91](../index.html#n91) · [Sketch](../sketches/091.webp)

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

## Verification plan

Run the `city::fishing_rod::tests::` filter in the integrated workspace. The
three tests check visibility after Bevy propagation, ray-cast the five actual
profiles and inspect the built city with its shipped walkable surface.

Use the shared debug binary with a private clear-weather clock starting at
12:00 on day 4. All six views are on foot. Inspect the dry approach in
`green` and the joint at the fourth stud in `lashings`. Keep the camera at
(-239.65, 0.91, -245.66) across the change from `glove` to `shoe`. Compare
the cuff and fingers with the toe and loose sole below the same iron bend.
Check the whole cane, float and line in `rod` and the reverse view in `lane`
on Lowmarket. Confirm the day and time in each capture's clock record.
