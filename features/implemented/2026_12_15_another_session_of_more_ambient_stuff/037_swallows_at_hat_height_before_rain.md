Status: Implemented and verified (2026-12-19)

# 37. Swallows at hat height before rain

*Animals and green things* · M · Animation · [Article n37](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n37) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/037.webp)

On clear mornings, let swallows circle above the roofs of Burnt Court
and the lanes by the Bellstand. An hour before a shower, bring them
down to skim between people’s heads with a click and a rush of wings.

## Encounter

- Keep the three summer flocks where the calls already are. Circle over
  Burnt Court, Tenter Cistern on Tenterhook Lane, and Step Cistern behind
  the Bellstand. From Dayspring to Lamplight (07:00–18:00), show about
  twenty small birds per court. At street height follow the open lane
  beside each cistern, clear of its canopy, the troughs and the gaol.
- Start near 20 m. As rain enters the next game hour, descend to about
  1.5 m. Stay low through light rain and climb back as the shower passes.
  Hide the flock and quiet the calls during `wildlife_suppressed` weather.
  An approaching downpour should still give its warning while it is dry.
- Borrow the running simulation’s `WeatherTimeline` read-only. Check
  precipitation 60 and 30 game minutes ahead so a passing shower cannot
  leave a gap in the warning. Include the current rain and a sample
  15 minutes back for the climb. Keep the saved seed, clock, weather
  overrides and disabled weather intact. Leave forecasts out of prompts,
  saves and the current-weather sample.
- Stagger turns, wingbeats, glides and dips. Give each swallow long
  pointed blue wings, a forked tail, a pale belly and a red throat.
  Lift over people crossing a low run. Reuse a single mesh batch and
  cull distant flocks. Keep the ravens, pigeons, windows and routes intact.
- Move each existing `snd_244` loop with its flock, retaining its decoder
  key, range, individual speed and speech ducking. Let a nearby low bird
  carry a short click and wing rush past the listener. Limit repeats.
  Keep both sounds in the spatial soundscape, outside actor hearing.

## Verification

All seven `swallows::` cases passed on the 40% worker in
`ambient-011-002-004-037-game-20261219-04` at `4ece17c`. The same run
passed five raven, seven pigeon, four urban sound, four host weather and
six weather reaction cases. All 20 simulation weather cases passed in
`ambient-011-002-004-037-sim-20261219-01`.

- The five flight tests covered all 60 birds against the built streets,
  lifting over a passer-by, mesh detail, culling, wing motion, daylight,
  clock changes, short showers, overrides and disabled weather. With
  seed 7553 on day 2 the flock was high at 09:42, partway down at 09:46
  and low at 10:00. The timeline stayed unchanged through the downpour
  (10:43:39–13:33:56), recovery and a jump back to 09:42.
- `each_existing_loop_descends_with_its_flock_ducks_and_fades_in_heavy_rain`
  decoded the court recording and measured spatial RMS at all three sites.
  At street height it exceeded three times the overhead level. The same
  loop followed each flock through speech and light rain, faded out in
  the downpour and returned overhead.
- `one_click_and_two_wing_pulses_follow_the_passing_bird_only` checked the
  decoded 300 ms pass, speech gain and the moving source on one bird as
  rain began. Both sound tests ran offline without an output device.

I inspected 13 distinct 1920×1080 frames from the hidden, silent game
with the fake backend in the same game job. A warm-up frame was discarded.
Each capture used 1× speed on a 432-second day.

| Day 2 | Observed in the game |
| --- | --- |
| 08:52:36–08:57:43 | The flock circled above the roofs of Burnt Court. The lane was clear at eye level. |
| 10:00:11–10:02:31 | A red throat, pale breast and forked tail passed close to the camera. The next view showed the flock farther along the same dry lane. |
| 10:06:45–10:09:03 | Birds banked past Step Cistern at head height. |
| 10:13:07–10:15:22 | The flock crossed in front of Cobb at Tenter Cistern. All six warning frames recorded zero precipitation. |
| 11:10:37 | No swallows remained in the same Burnt Court view during the natural downpour at 0.903 precipitation. |
| 15:38:54 | After advancing through the rain, the flock was back above the roofs under an overcast sky. |
| 15:50:08–15:52:07 | Only this last pair used a rain override (0.40). The swallows crossed the lane low, changing position and wing angle between frames. |
