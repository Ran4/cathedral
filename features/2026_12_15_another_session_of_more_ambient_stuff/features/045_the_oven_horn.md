Status: Code and tests ready (2026-12-19). Integrated audio verification pending.

# 45. The oven horn

*The city by ear* · S · Sound · [Article n45](../index.html#n45) · [Sketch](../sketches/045.webp)

Sound the common oven’s cow horn across the Wick Ward on baking days.
Give one long blast at 04:30 for people to bring their dough and two
short blasts at 06:30 when the loaves come out. Keep Bellday quiet.

## What the player hears

| Town time | Office | Call |
| --- | --- | --- |
| 04:30 | Watch | One rough, sustained 2.14 s note for the hot oven |
| 06:30 | Kindling | A 0.46 s blast, a 0.30 s breath and a 0.56 s blast |

Use the common oven's existing sound position at Ansel Quern's door,
node 3497 on edge 3 of `omb_i0363`. The current home for `danqn` is at
(−95.875, 324.875) in the Wick Ward. It already accounts for the city
shrink. Keep the horn at that door, 1.2 m up, even if Averil moves.
Give it 180 m of spatial carry. Keep the kneading, morning flour sack
and iron scrape at their existing 20 m and let the cocks and bells
keep their own turns.

- Use the oven's Watch and Kindling shift, including both market days
  and the existing explicit work override. No flour or active batch
  is required. Leave the half-door, seats, actors and routes alone.
- Observe forward crossings on the projected town clock. Allow a fast
  poll to step across a minute. Allow two 20 Hz polls, bounded to 1–3
  town minutes. Consume each call once even out of range.
  Never catch up on a missed morning, start with a call on first sight
  of the clock or repeat a call on pause or rewind. A world load stops
  the old horn and establishes a new starting reading.
- Synthesise the same cow horn locally for both calls. Let the pitch
  catch, waver and fall as the breath runs out. Keep the pair in one
  mono recording so its gap is independent of frame rate and clock speed.
  Like the oven scrape and the cocks, feed the generated clips directly
  into the soundscape's spatial one-shot mix. Cache each 22,050 Hz
  recording on first use. Speech and microphone use bring the horn down
  to 16% of its normal gain. No actor percepts, downloads or save state.

## Verification plan

Exercise the production sound systems with the shipped day 2 Dayspring
clock. Check a full week, both boundaries, shared starts with other
morning sounds, fast polls, skips, pauses, reloads and the 3D range limit.
Compare the emitter with the baked door and a listener across the ward.
Decode the actual players and measure the notes, silence, overtones,
headroom, stereo direction, falloff, speech duck and recovery in memory.
Run the nine tests under `soundscape::oven::horn::tests::` through the
shared capped worker with `--nocapture`. Keep the PCM, simultaneous
horn and iron peak, Wickmarket stereo levels and gain readings in the
worker log. No game, screen or audio device is needed.
