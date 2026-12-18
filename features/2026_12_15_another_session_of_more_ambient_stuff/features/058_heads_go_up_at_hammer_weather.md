Status: Revised after the first integrated test run (2026-12-18). Retest and hidden city review pending.

# 58. Heads go up at hammer-weather

*Night, wind and weather* · S · [Article n58](../index.html#n58) · [Sketch](../sketches/058.webp)

When cloud flattens the morning light at the Wickmarket on Highmarket,
let one person look up, then a chandler, then most of the square.
Turn their heads towards the same dark edge of cloud.

Hold the glance for about three seconds before they return to work.
Keep the reaction staggered and leave conversations undisturbed.

## What makes the square look up

The existing head reflex follows speech, handovers and audible events.
The weather feature left Hammer-weather as a story idea. This beat is
silent. It adds no hail, memories, sound, commands or changes to the sky.

The Highmarket morning is the example in the scene. The build note says
“by day” and the sketch shows 10:12. In the Wickmarket, watch the sky
**every day from 07:00 to 18:00**, through Dayspring, High Wick and the
Waning. Read the smoothed cloud cover.
A rise of **more than 0.10 within ten game minutes** starts one reaction.
A sustained front must not keep restarting it. Wait for cover to drop
at least 0.10 from its peak before watching for another rise. Opening
under cloud, loading another world, a clock discontinuity or the first
weather reading must not count as a rise.

## A shared direction

Take the upwind bearing at the crossing. Look about 25° above the horizon,
keeping the existing limits on the neck. Use the actual puppet's facing
and eye height. Check the city's static solids and the oriented bounds
of the rendered stall cloth along the rising ray. The rain grid covers
trading pitches where the actual stalls leave sky visible. Someone with
the cloud behind them keeps working. Leave the root, torso, arms, gait,
routes and simulation untouched.

Keep the existing budget of the nearest 64 bodies within 40 m. Start
with the nearest free onlooker (0–0.25 s), then the nearest free chandler
if one can see (0.90–1.25 s). Let the others follow at 1.65–2.55 s so
several heads can be up together. Vary the delay by stable actor ID,
well within the 15 second limit. Each person has one
2–4 second window on the animation clock, independent of the speed of
the town clock. Use the ordinary head blend to lift and lower the chin.

Only settled people take part. Leave talking, listening, a live offer
or handover and the brief turn to a sound their full precedence, even
when the preferred target is behind the actor. Respect gestures and
other occupied poses. An interruption ends the glance for this front.

## Acceptance

- Exercise the rolling threshold, a real weather front, a long plateau,
  clearing and a second rise. Check clock speed, opening, load and market
  boundaries. Check the direction holds when the wind changes.
- On the ordinary timeline with seed 7553, keep the day 2 morning as a
  negative control. Its downpour approaches an already cloudy square.
  Check one natural crossing before day 5's drizzle and another on
  Highmarket day 51. Check both normal time and 10×.
- Exercise the real Bevy head joints, including different facings and
  heights, actual obstructions, stagger, priority, interruption and
  return to idle. Compare the other joints with the ordinary pose.
- Separately, in the shared hidden debug build, keep the full city and
  its regular rounds. Use the drive weather control to go from a clear sky
  to cloud at the bread board around 07:56 on day 2, as the first buyers
  settle. At a fixed street-level view, discard the warm-up
  and inspect a baseline, successive lifts, overlap and the return to
  work while still overcast. Record the clock, wind and actual poses
  for the frames. Check for empty or duplicate captures and empty saves.
  This controlled transition tests the visible response, not the
  frequency of natural fronts.

The test filter is `hammer_weather`. The private drive sets
`CATHEDRAL_DRIVE_GLANCES=1` to log the propagated head direction, screen
position, smoothed cloud cover and each glance's start and end at the
requested shots. Inspect the profiles beside the first sale. Its coin
can legitimately cut short a look, as can taking a step up the line.
