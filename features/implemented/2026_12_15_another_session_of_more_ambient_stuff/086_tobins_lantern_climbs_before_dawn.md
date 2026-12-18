Status: Implemented and verified (2026-12-18)

# 86. Tobin’s lantern climbs before dawn

*Up high and outside the walls* · S · [Article n86](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n86) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/086.webp)

At Kindling, let Tobin Hobbe’s yellow lantern emerge on the
Lanthorn’s aisle roof and climb the north tower scaffold from #85.
Make the climb visible from Fabric Way and the north lane.

From 05:00 to 05:25, let the light hesitate longer on the higher
ladders, then go out at the top as the tower comes into view.
Leave the ladders dark on Bellday.

## What the street sees

The scaffold and its ten raven seats came with #85. Tobin Hobbe
(`bt4hb`) already has a body and work round. Keep both. From the
bend on Fabric Way and the turn onto the north lane, the only sign
of him up here is one yellow light and a little reflected light on
the wood.

At the Kindling bell the light comes along the outer aisle wall to
the first ladder. Follow all six flights from 18 m to 52.8 m. Use
the same feet, rungs and heads that build the scaffold. Carry the
wick just above and outside them so the wood stays behind it. At each
landing follow the narrow outer board to Z = 72 before crossing the
projecting platform to the opposite ladder. Keep clear of the west rail.

Each flight breaks on a real rung. The lower stops are brief. On the
fifth ladder he should be motionless at 05:15, as in the sketch. On
the sixth he waits even longer before finishing. Give him a moment
on the highest boards. At 05:25 extinguish the wick and its spill
together, leaving the scaffold in the city's rising daylight.

## Clock and boundaries

Read the sim's day fraction directly. Rewinding, jumping to the
middle of a climb, changing speed or loading a game must immediately
show the corresponding pose. Keep the lamp dark with no clock, outside
05:00–05:25 and throughout Bellday. The existing sky, bells, raven
flights, actor schedules, collision and saves stay as they are.

## Climb

The city builds a single lantern and its path at startup. The horn,
ironwork and short-range shadowless light move and disappear together.
Each step takes six game seconds. After a flight allow 18 seconds to
reach the middle post and 24 to cross to the next foot.

| Ladder | Foot | Pause on the ladder | Landing |
|---|---|---|---|
| 1 | 05:00:18 | 05:01:12–05:01:24 | 05:02:24 |
| 2 | 05:03:06 | 05:04:06–05:04:36 | 05:05:42 |
| 3 | 05:06:24 | 05:07:18–05:08:12 | 05:09:06 |
| 4 | 05:09:48 | 05:10:42–05:12:06 | 05:13:00 |
| 5 | 05:13:42 | 05:14:36–05:17:00 | 05:17:54 |
| 6 | 05:18:36 | 05:19:24–05:22:54 | 05:23:48 |

With the usual 3600 s day the last two pauses last 6 s and 8.75 s.
The light then rests on the highest boards for 3 s before going out.

## Acceptance

* Sample a complete week on the sim clock, including both boundaries,
  both markets and the next working morning. Trace all six flights,
  all five crossings, the increasing stops and the final wait. Check
  the rendered light and its visibility on jumps and loss of the clock.
* Use the shared hidden debug build with the full city, clear weather
  and the fake backend. Discard a warm-up. Check the bend before the
  bell and during the first ascent, then the lane and upper ladders.
  Compare two stops, the top, the same view after extinction and
  the brightening tower. Check a Bellday morning inside the usual
  climb window. Read the actual clock from every capture.

Run `city::tobin::tests::` alongside `city::north_tower::tests::` and
`city::ravens::tests::`. The street pass starts at the Watch on day 2
with a 480 s day. The upper and Bellday passes start at the Kindling
on days 2 and 7 with a 5040 s day. Both use the same lane and ladder
views. Only the final daylight view on the street uses 10×.

## Verification

The 40% worker ran the game tests in `ambient-086-088-098-092-game-20261218-02`
at `710ed9f`. All four `city::tobin::tests` passed, along with the three
north tower and five raven tests from #85. The test log recorded all
111 selected game tests passing. The worker stopped before the new
build when it detected an unrelated change in the checkout.

* From the normal Dayspring start, the clock test checked days 3–9,
  each second around the climb and each minute outside it. The wick
  comes on at 05:00:00 and goes out at 05:25:00 on all six working
  mornings. Seeking, rewinding, changing speed and losing the clock
  kept the single lamp, its frame and its light together.
* The path test followed every rung and all five crossings. The street
  test hit the lit pane first from both roads at Kindling, all six
  pauses and the top. It also checked the hidden approach and cast
  down onto the boards at 3 s intervals through each crossing.
  The first run used a movement collider that filled the gap above
  a sloping roof at the first pause. The corrected test uses the
  visible triangles of the built city.

I reviewed 52 distinct 1920 × 1080 frames from the shared debug build
at `04acc5f` in `ambient-086-088-098-092-game-20261218-01`. Three hidden, silent
starts used clear weather and the fake backend. Each discarded a
warm-up. The retest changed only the sight test for this tower.
The other lighting change was confined to the distant Bellstand.

| View | Game clock | Observation |
| --- | --- | --- |
| Fabric Way, day 2 | 04:58:15, 05:00:24 | A dark scaffold, then one yellow point above the aisle. It climbs from side to side as the stone emerges. |
| Fabric Way, day 2 | 05:14:37, 05:16:47 | The point stays on the same rung of the fifth ladder as the sky brightens. |
| North lane, day 2 | 05:13:22–05:15:13 | A landing briefly hides the light. It reappears at 05:13:35 and rises to the fifth stop. |
| Upper ladders, day 2 | 05:15:49–05:19:02 | A still light on the fifth, then a short climb, a crossing and the start of the sixth. |
| Upper ladders, day 2 | 05:19:49–05:22:57 | The light holds the same rung in four frames through 05:22:13, then rises again. |
| Highest boards, day 2 | 05:23:48–05:27:07 | Still lit at 05:24:31. Both the wick and its glow on the wood are gone at 05:25:17. |
| Fabric Way, day 2 | 05:40:20, 07:30:00 | Sunlight reaches the stone and boards, then full daylight reveals the empty scaffold. |
| Same lane and upper views, Bellday | 05:13:22–05:20:24 | All seven frames show unlit ladders, including both long pauses. |

Times come from the game clock recorded with each frame.
