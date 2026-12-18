Status: Implemented and verified (2026-12-18)

# 92. The bell swings when it rings

*Up high and outside the walls* · S · [Article n92](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n92) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/092.webp)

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

## Result

The axle at (33.8, 29.55, −183.375) turns 47° each way. The clapper
hangs back on a second pivot and touches the sound bow on alternate
sides. A single lantern at (31.40, 25.20, −186.00) reaches past the
mouth on a longer bracket. The bronze and the worn iron ball reflect
its light. The soundscape keeps the nine queued deadlines, including
their timing variation, for the two pivots. Playback remains unchanged.

The 40% worker ran 111/111 game tests on `710ed9f` in
`ambient-086-088-098-092-game-20261218-02`. Job `-04` verified that log,
built the same revision from clean workspace crates and passed all 142
Scold capture checks. All five tests matching `scold` passed.

* `scold_headstock_contacts_are_the_nine_actual_playback_deadlines`
  checked the real stroke asset and tower at ±1 µs around each deadline
  without opening an audio device.
* `square_sees_the_lit_bell_at_rest_and_at_all_nine_muted_contacts`
  checked one casting, both pivots, all nine contacts, eight crossings
  and rest. Rays from two walkable positions at eye height 1.56 m reached
  the lip and glass, and the ball whenever the mouth faced the square.
  Other tests covered clearance, summons, startup, speed and loading.

## View from the square

The hidden, silent 1920 × 1080 run in `ambient-086-088-098-092-game-20261218-04`
used the same walking cameras, clear weather and 432 s day at 1× as
job `-01` on `04acc5f`. Both series were inspected side by side.
After a discarded warm-up, `square` shows the tower from (8.125, −158.875).
From (8.125, −174.875) the once dark lip and ball are visible on all
five outward strokes. The four returns show the bronze skirt. The
lantern stays lit on the left. The bell hangs vertical in `still`,
`bell11` during grace and `rest` 11.584 s after the last strike.
`bell19` catches the return 0.214 s past the first vertical crossing.

The log gives elapsed seconds. The clock and offsets below are for the
nearest screenshot requests. The exact contacts were checked in tests.

| Stroke | Deadline (s) | Frame | Day | City time | Offset (s) |
|---|---:|---|---:|---|---:|
| 1 | 89.139 | bell17 | 2 | 22:57:26 | +0.192 |
| 2 | 92.091 | bell21 | 2 | 23:06:35 | −0.014 |
| 3 | 95.139 | bell25 | 2 | 23:15:56 | −0.254 |
| 4 | 98.091 | bell30 | 2 | 23:27:25 | +0.214 |
| 5 | 101.139 | bell34 | 2 | 23:37:10 | +0.033 |
| 6 | 104.091 | bell38 | 2 | 23:47:02 | +0.040 |
| 7 | 107.139 | bell42 | 2 | 23:55:27 | −0.401 |
| 8 | 110.091 | bell47 | 3 | 00:06:49 | +0.045 |
| 9 | 113.139 | bell51 | 3 | 00:16:44 | −0.018 |
