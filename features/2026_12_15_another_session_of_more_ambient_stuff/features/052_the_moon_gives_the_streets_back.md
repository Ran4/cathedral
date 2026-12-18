Status: Code and tests ready (2026-12-18). Shared build, test run and visual review pending.

# 52. The moon gives the streets back

*Night, wind and weather* · S · [Article n52](../index.html#n52) · [Sketch](../sketches/052.webp)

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
  04:45 to 05:00. Start with a peak of 21,000 lux before weather,
  compensating for the fixed daylight exposure. Judge it on the street.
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
  Keep clock and weather evidence with each frame. Review in the shared
  hidden, offline build before filing this ticket.
