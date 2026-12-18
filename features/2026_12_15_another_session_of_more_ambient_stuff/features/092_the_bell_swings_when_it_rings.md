Status: Code and focused tests ready (2026-12-18). Shared build, test runs and visual verification pending.

# 92. The bell swings when it rings

*Up high and outside the walls* · S · [Article n92](../index.html#n92) · [Sketch](../sketches/092.webp)

Hang the Scold in the Bellstand arch, lit by one lantern and
visible from the square. At the Snuffing, let the Lanthorn finish
its seven strokes first.

After a pause, rock the bell towards the square and away again
in time with all nine strokes of the curfew.

## What the square sees

The original Scold stands at (44.8, 26.4, −189) behind the parapet.
The floor is at 24 m, the parapet reaches 25.05 m and the stone lintel
starts at 31.2 m. The open side facing the paving is the −X face.
Use its bay between the middle pier and the corner by Bellfoot Passage.

* Replace the centre bell with one hollow bronze casting. Dress the bay
  with an arch, brace the axle against the piers and hang the bell and
  clapper from the moving headstock. Swing about Z. At the odd strokes
  the mouth opens towards the square. At the even strokes the observer
  sees the outside of the skirt. The lip must clear the stone throughout.
* Keep one lantern fixed to the left of the opening. Its warm glass
  must be visible from the street and a local light must pick out the
  bronze as it turns. Keep the rest of the stage, the other bells, the
  walkable surfaces, the pillory and the city's lighting controls intact.

## One peal

Use the nine times actually enqueued by `schedule_curfew_bell`, including
the seeded variation of individual strokes. The existing delay covers
six intervals of 3 s, the seventh stroke's 9.04 s tail and 8 s of grace.
The first strike is therefore about 35.04 s after the Snuffing edge.
Keep those times available even when a muted host discards the audio.

Ease out of rest just before the first strike. Reach a stationary extreme
on each real contact and pass through vertical halfway between contacts.
Ease back to vertical after the ninth, with no tenth swing. Use the same
elapsed time as sound playback, so changing the city clock's rate or
crossing midnight cannot restart or speed up a peal. Loading a world
clears the old motion. Starting inside the Snuffing must be quiet and
still. Keep the existing sounds, source, mix, rope ownership and sim
messages. Leave the Lanthorn's seven steps, summons and knells alone.

## Acceptance

Compare the moving assembly against the scheduled Scold strokes, including
the first and last, the eight crossings and rest on either side. Check
the muted path, clock changes and world replacement. Cast rays from a
walking eye on the actual square to the bronze and lantern in both
extreme poses and at rest.

On the shared debug build start at Lamplight in clear weather at 1×.
Wait for the ordinary Snuffing and keep a fixed walking view across
the pause, both directions of swing and final rest. Discard a warm-up,
check the captured clock against the peal and inspect the light and lip
in the images. Record the shared test and image results before closure.

## Handoff

The axle at (33.8, 29.55, −183.375) turns 47° each way. The clapper
hangs back on a second pivot and touches the sound bow on alternate
sides. The lantern stays at (32.75, 26.20, −186.25). The soundscape
retains the enqueued times with its existing curfew state and lists
them in the peal log in elapsed seconds.

Run the game tests matching `scold`. The playback test brackets each
deadline by a microsecond with no audio device. The city tests use the
muted plugin, the two real pivots, a 432 s day, the built city and a
walking eye at 1.56 m. The ninth stroke falls after midnight at this rate.

For the images, look across the paving from (8.125, −158.875), then
stand at (8.125, −174.875). Match the fixed view to the logged times
using the virtual seconds and city clock captured with each frame.
Review the lantern and silhouette in the pause, at all nine ends of
the swing, near the first crossing and after the brake.
