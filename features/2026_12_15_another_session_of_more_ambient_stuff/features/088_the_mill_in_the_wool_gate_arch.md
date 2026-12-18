Status: Code and focused tests ready (2026-12-18). Awaiting the shared build, tests and visual review on develop.

# 88. The mill in the Wool Gate arch

*Up high and outside the walls* · M · [Article n88](../index.html#n88) · [Sketch](../sketches/088.webp)

Frame a timber post mill in the Wool Gate arch as seen from the
West Approach. Use the clearing left by #87 at (−33, 432).

Let its four patched sails turn faster as the wind rises and the
mill turn to face a passing shower. On Bellday, let the sails
hang still in a cross.

## What should be visible

From walking height on West Approach, look past the open gate and
the break in the hedge. The Brede road bends left of the mill. A fixed
oak post with four braces on stone pads supports a boarded house with
a pitched roof, trailing pole and four pale cloth sails. Give each
sail its own russet repair, visible from either side. Keep the stocks,
sail ribs and patches together as they pass the gable.

Use the level ground 75 m beyond the gate at XZ (−33, 432). Sink the
pads through the visible soil at −0.035 m. The floor supports walkers
at 0 m. Put the shaft about 9 m up so even the outer corners of the
cloth clear a standing person. The entire sweep, including the offset
of the shaft from the post, must fit inside the reserved 8 m radius.
Use one player barrier at the trestle, as for the hayricks. Leave the
road, static collision export, navigation, gate, fields, miller and
flour schedule alone.

## Movement

Build the mill with the city just after #87 lays the ground. Keep the
timbers under the body fixed. Turn the whole house, roof, tail and
shaft together about the upright post. The sail side faces into the
wind, opposite the air velocity used for the rain. Follow changes in
the smoothed weather by the shorter turn at a bounded speed. In calm
air keep the last heading and let the sails stand.

Rotate the stocks about the horizontal shaft using elapsed frame time
and wind speed. A stronger breeze speeds up the existing turn without
changing its phase. Clock acceleration must not multiply the speed.
On Bellday set one stock vertical and one horizontal, hold that cross
even in a shower, and start again from rest on Second. Use the existing
weekday and weather, with no new save data or work for the actors.

## Implementation

The post mill uses six permanent meshes. The trestle stands on four
piers sunk 55 mm below the soil. The shaft sits 9 m above the walking
plane and projects 3.65 m from the post. The sails use the city's
two-sided canvas, with the repairs sewn into the panels. The timber,
slate and canvas take the same rain as the surrounding buildings.

The house turns at most 15° per second. The sails start above 0.35 m/s
and reach their limit at 16 rpm. At midnight into Bellday, chock the
tail and brake at the nearest quarter turn so the repairs stay on the
same arms. Hold both through changes of weather. A load takes a fresh
bearing from the incoming sky.

## Acceptance

- Check the real city ground, hedge, gate opening, player barrier and
  road. Sight the built mill through the opening from eye height.
  Measure the moving meshes at the shaft, including every repair and
  clearance from the roof, ground and fixed woodwork.
- Exercise the transform hierarchy with the game clock and weather.
  Compare a light breeze and rain, a veering wind, calm, the midnight
  crossing, a windy Bellday, resumption and a return to Bellday.
- In one shared hidden run, discard the first frame and record the
  arch at Dayspring, the working sails at a fixed closer camera, the
  changed bearing and faster sails in rain at the Waning, then the
  stopped cross on the next morning. Confirm the day, time, weather
  and distinct moments from the screenshot records.

The test filter is `city::post_mill::tests::`. For the pictures, use
weather seed 66338 in the private run, starting on day 6 at Dayspring
with an 1800 s day. The timeline brings stronger wind and rain during
the Waning. Return to the same cameras on day 7. Call a final shower
to check that the cross holds when the wind changes. The shipped
settings stay unchanged.
