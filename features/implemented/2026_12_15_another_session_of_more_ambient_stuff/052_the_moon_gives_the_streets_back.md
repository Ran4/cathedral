Status: Implemented and verified (2026-12-18)

# 52. The moon gives the streets back

*Night, wind and weather* · S · [Article n52](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n52) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/052.webp)

Give the moon a visible disc and a 28-day cycle. On clear nights let cold
light pick out one side of the street and leave the other in shadow.
Let cloud dim the light and bring the sky and fog along with the hour.

Check the Draper’s Reach and Maren’s Green after the Snuffing and during
the Watch. At full moon a face should be legible at ten metres. Return
two weeks later to see the same street under a new moon.

## Starting point

The clock already publishes the day, fraction and brightness. The weather
compositor turns the city's one shadow-casting sun down to zero at 21:00.
The physical atmosphere draws its own solar disc, while the fallback sky,
distance fog and two moving cloud sheets keep their daytime colours. The
clock proposal mentions a moon but neither it nor the weather pass supplies
a lunar light or phases.

## Night lighting

- Count nights from the shipped opening day. Full on day 2 at the Snuffing,
  last quarter on day 9, new on day 16, first quarter on day 23, full again
  on day 30. The Watch belongs to the preceding evening. Neither midnight,
  a reload nor a jump in clock speed should move the terminator abruptly.
- Reuse the same directional light and shadow maps when the sun has set.
  Follow the solar arc offset by phase, rising later each night. Fade the
  key and disc together at the horizon, from 21:00 to 21:15 and from
  04:45 to 05:00. The peak of 21,000 lux before weather compensates
  for the fixed daylight exposure. This is an artistic lighting level.
  Keep the existing daylight direction, exposure (EV100 12.8), clock and
  weather authority. The sky before the first clock sample stays as it was.
- A cold key should pick out stonework, faces and cast shadows. Let the
  opposite fronts stay dark. Dim the key and disc with smoothed cloud and
  storm cover. Blend sky, mist and cloud colours through twilight. Keep
  existing shelter, wind and visibility behaviour.
- Hide the atmosphere's solar disc while the moon owns the light. Place
  one phase-shaped disc in the same direction as the light, behind roofs
  and clouds. It should stay fixed in the sky as the player walks, show
  opposite lit limbs either side of new, and disappear at new moon.
  Regenerate its 128 × 128 texture only when the visible phase changes.

## Acceptance

- Exercise the clock across a whole cycle, including midnight, moonrise,
  sunset and dawn. Check the real compositor's light, sky, fog, cloud and
  disc outputs, the unchanged daytime pose and a missing clock.
- In separate clear starts two weeks apart, repeat the same street-level
  view down the Draper's Reach and across Maren's Green. Compare faces
  at 10 m, opposite façades and the moon against the roofline at the
  same exposure. Close the cloud deck on day 2. Start a third run
  during the Watch on day 10 for the last quarter and the Kindling.
  Keep clock and weather evidence with each frame.

## Result

The host drives the existing shadow-casting light, moon disc, fog and sky
from one clock sample. Daylight keeps its original direction. The moon
needs no new simulation or save state.

The 40% worker built `ac1870e` in `ambient-038-039-041-052-20261218-01`.
All four `weather::render::moon::tests` passed, covering the cycle, lit
limbs, horizon and bell fades, and the compositor through cloud, camera
motion, reload and return to daylight. Both shared weather tests passed.
The group run had one unrelated #39 test failure.

Visual review covered 21 distinct 1920 × 1080 frames from four hidden,
silent starts with the fake backend, excluding the warm-up frames.

- At EV100 12.8 the same clear Reach view shows cold light on the gable,
  a deep blue sky and shadows across the cobbles on day 2 at 21:31:33.
  Day 16 at 21:32:51 leaves warm windows and roof silhouettes. The crop's
  mean pixel value fell from 0.05133 to 0.00996. The original comparison
  failed because the decimal locale made awk read both values as zero.
  Recomputing from the PNGs and repeating the comparison on the original
  logs with `LC_ALL=C` confirmed the 5.15× difference.
- Over Maren’s Green the full disc at 21:33:00 dimmed at 21:37:49 and
  disappeared behind the cloud deck by 21:44:56. The overcast Reach
  at 21:46:23 measured 0.01256.
- On day 10 the left half was lit at 04:39:37. The Reach was dim at
  04:46:27. By 05:39:05 the disc was gone and the sky pale. At 06:18:06
  the sun edged the tower roof and lit the awning. The images bracket
  the handover at 05:00. The fade test covers the intervening minutes.
- `ambient-039-052-20261218-02` verified the binary's SHA-256 and reused it.
  The reverse view `fronts` shows a row of lit gables opposite the dark
  timber fronts. In `pike` and `marle` the brow, eye sockets and nose
  are visible in moonlight. The camera framed walkers at 10 m, so they could
  move slightly before capture. Faces are small at this distance. Renna
  and Ede were hard to read in shadow, and labels obscured Halfbell.
