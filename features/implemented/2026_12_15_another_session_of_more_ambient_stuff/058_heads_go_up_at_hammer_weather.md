Status: Implemented and verified (2026-12-18)

# 58. Heads go up at hammer-weather

*Night, wind and weather* · S · Animation · [Article n58](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n58) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/058.webp)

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

## Result

`hammer_weather` keeps a rolling minimum of `SmoothedWeather.cloud_cover`
in `ReflexState` and schedules a single wave of head turns at the crossing.
It reads the existing weather and uses the ordinary gaze layer. The 40%
worker built `e9416535` in `ambient-054-058-recheck-20261218-02` and
passed all 35 selected tests, including all six `hammer_weather` tests,
two gaze regressions and four weather projection tests.

The tests covered all seven weekdays and interruptions by speech, offers
and sound. In the four-person Bevy pose test, at least three heads were
up together after staggered starts. They held the original bearing as
the wind veered, then returned to idle after their 2–4 s windows.
The roots, torso, arm and leg checks matched ordinary idle.

### Ordinary weather

The first test wrongly expected a glance on day 2. The corrected test
measured smoothed cover from 07:00 to 12:30 on the shipped clock.
Each cell gives the largest ten-minute rise and the first time the rise
exceeded 0.10. Each positive run triggered once.

| Morning | 1× | 10× |
| --- | --- | --- |
| Day 2, Highmarket, downpour | 0.08796, none | 0.08072, none |
| Day 5, Lowmarket, drizzle | 0.17555, 11:24 | 0.15978, 11:33 |
| Day 51, Highmarket, downpour | 0.13418, 10:12 | 0.12235, 10:22 |

The unsmoothed timeline suggests opportunities on days 5, 7, 10, 11, 12
and 14 in the first fortnight. The first takes about 3 h 11 min at 1×
from day 2 at 07:00. A player can miss the entire reaction by playing
for less time or being away from settled people with a view of the sky.

### Controlled city capture

Reviewed all 13 distinct 1920×1080 frames after the warm-up. The hidden,
silent fake-backend run kept the ordinary cast and rounds at 1×, with
private saves still empty. The day 2 transition was drive-controlled.
Times come from the frame clock. Angles come from the propagated heads
logged with `CATHEDRAL_DRIVE_GLANCES=1`.

| Frame | Time | Smoothed cloud | Noll Stott | Petronel Crake |
| --- | --- | ---: | ---: | ---: |
| `clear` | 07:55:27 | 0.060 | −0.7° | +1.9° |
| `sky_02` | 07:56:15 | 0.419 | +25.7° | −0.2° |
| `sky_03` | 07:56:30 | 0.534 | +24.7° | +23.8° |
| `sky_04` | 07:56:51 | 0.652 | +24.6° | +25.3° |
| `sky_05` | 07:57:10 | 0.719 | −9.3° | −6.9° |
| `after` | 07:59:46 | 0.907 | −1.2° | 0.0° |

Noll's hat brim lifts on the right, then the chandler's profile tilts
back on the left. Their scheduled starts were 1.06 s apart. Both look
upwind. A child's label partly covers Petronel's face. At the sale the
coin caption appears, the queue moves and both heads drop. The sale
cuts short the wave before a third clear lift. No glance restarts as
the sky darkens. The pose test covers the uninterrupted group return.
