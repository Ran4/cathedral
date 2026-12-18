Status: Code and tests ready (2026-12-19). Shared build, test runs and visual verification pending.

# 37. Swallows at hat height before rain

*Animals and green things* · M · [Article n37](../index.html#n37) · [Sketch](../sketches/037.webp)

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

## Verification plan

- Run the seven `swallows::` tests against the shared build. Follow the
  shipped seed 7553 on day 2. Compare clear flight with the dry warning
  before the 10:43:39 downpour, the storm itself and recovery after
  13:33:56. Also cover light rain, overrides, disabled weather, a clock
  jump, a stopped clock and the office boundaries.
- Trace the birds over the built streets, inspect the animated geometry
  and check the actual sound sources, samples, range, fades and mix
  offline. Exercise the existing bird and weather tests alongside them.
- In the integrated hidden, silent game, discard a warm-up frame and
  record the clock and weather with every view. Take pairs looking up
  in Burnt Court in clear weather and along each of the three low runs
  before the first drops. Repeat the Burnt Court lane in the downpour
  and the upward view after recovery. Only then force rain at 0.40 and
  capture two more low passes.
