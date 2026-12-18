Status: Implemented and verified (2026-12-18)

# 88. The mill in the Wool Gate arch

*Up high and outside the walls* · M · [Article n88](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n88) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/088.webp)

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
and reach their limit at 16 rpm. At midnight into Bellday the tail
locks and the sails brake at the nearest quarter turn. The house and
stocks hold that position through changes of weather. A load takes a
fresh bearing from the incoming sky.

## Integrated tests

On `04acc5f`, all three `city::post_mill::tests::` cases passed.
They checked the full sweep and clearances, steering across ±180°,
calm, acceleration and the speed limit. The city test checked the
soil, piers, barrier and road, sighted all four repairs through the
gate in both winds and exercised the midnight brake, restart on
Second and a world load.

All six gate and three outfield tests passed. The controller walked
110.68 m beyond Wool Gate with at least 7.0 m clear at the gate.
The shared run passed 109 of 111 tests. Only #86 and #92 had failures.

## Visual review

In `ambient-086-088-098-092-game-20261218-01` all 34 mill checks passed.
I reviewed the 11 distinct 1920 × 1080 frames after warm-up. The hidden,
silent run used the shared debug build, full town, fake backend, empty
read-only saves, seed 66338 and an 1800 s day. Times are from the
capture records at 1×.

| Day | Town time | Frames | Observation |
|---|---|---|---|
| 6 | 07:32:19 | `arch` | Sails clear the hedge. Ruts bend left of the mill. |
| 6 | 07:33:52, 07:34:30 | `breeze_a`, `breeze_b` | Sails turn 21° in 0.785 s at 1.74 m/s. |
| 6 | 07:36:20 | `foot` | Braces on stone pads, tail wheel on soil. |
| 6 | 15:57:44, 15:58:15, 15:58:44 | `rain_a`, `rain_b`, `rain_c` | House turned 33° on the fixed stand. Sails turn 113° in 1.174 s at 6.54 m/s. |
| 6 | 16:00:08 | `arch_rain` | All four arms visible in the rain haze. |
| 7 | 08:09:29 | `arch_cross` | Upright cross above the sheaves. |
| 7 | 08:11:05, 08:15:25 | `cross`, `wet_cross` | House and cross hold through a forced shower, 3.03 to 3.47 m/s. |

Angles are estimates from the four repair centres at the fixed near
camera. Each stayed within two pixels over 5.413 s on Bellday. Day 6
rain came from the timeline. Sheaves partly hide the footings from
the gate, so I checked them from the side.
