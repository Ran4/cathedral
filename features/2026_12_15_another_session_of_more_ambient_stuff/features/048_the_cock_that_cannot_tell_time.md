Status: Code and eight tests ready (2026-12-18). Shared build and verification pending.

# 48. The cock that cannot tell time

*The city by ear* · S · Sound · [Article n48](../index.html#n48) · [Sketch](../sketches/048.webp)

Just before the Kindling bell at 05:00, let the cocks in the five hen
yards crow one after another across the dark city.

Every night at 02:40 the cock near Malt Passage starts early. Follow
it with a shutter banging, a shoe landing, an offended cluck and silence.

## What the player hears

Use the five existing daylight hen sources, even while their beds are
silent. Give each bird a consistent voice. Alternate a low, drawn-out crow
with a higher, quicker one as the call crosses the city.

| Watch, game time | Hen yard index | Nearest cue for the listener |
| --- | --- | --- |
| 02:40 | 2 | Malt Passage, with the angry reply |
| 04:35–04:40 | 3 | Reed Cistern |
| 04:40–04:45 | 0 | Off the precinct, towards the Bellstand |
| 04:45–04:50 | 2 | Malt Passage again, this time in turn |
| 04:50–04:55 | 4 | Stone Gate |
| 04:55–05:00 | 1 | Wool Gate |

Hash the day and yard into the first two minutes of each five-minute
slot. This leaves at least three game minutes between calls and before
Kindling. Use the projected Watch, including Bellday, and consume each
turn once even if the player is out of earshot. Do not replay old calls
on joining late, skipping time or loading a different world. Use game
time for the calls and elapsed seconds for the reply, so the shoe always
lands after the shutter even if the clock speed changes.

At 60× a single 20 Hz poll can cross the whole of 02:40. Accept the
crossing on the next reading. In the compressed dawn, consume a turn
that would overlap an audible bird. Never start a new one at Kindling.

## Sound and scope

- Make three original mono PCM sources locally and cache them on demand.
  Give both crows distinct syllable lengths, pitch bends and a rough,
  sustained last note. In one timed answer, let the wooden shutter rattle,
  the duller heel and sole land, then cut off a short indignant cluck.
  Leave air between the three sounds and silence at the end.
- Let calls carry 250 m. Keep the answer closer, within 160 m of yard 2.
  Its daytime anchor is about 82 m from the baked Malt Passage navigation
  point. The whole exchange should be audible from there. Use the existing
  spatial one-shot mix and yield to speech and microphone use.
- Register a private scheduler in the audio chain. Leave the daytime
  hens, bells, shared sound catalogue, residents and world state alone.
  No routes, new actors, visuals, services, downloads or save data.

## Verification handoff

Run `cargo test --workspace --locked soundscape::cockcrow::tests:: -- --show-output`
in the shared `cathedral-alibi-build` job. No game session, audio device
or screenshots are needed.

- Two tests decode the 22,050 Hz sources and check repeatability,
  headroom, the syllables and falling pitches, wood and shoe resonances,
  the cluck and the gaps.
- Four drive the scheduler with the simulation clock from the shipped
  day 2 Dayspring start. Check the five daylight hen emitters against
  their calls, both sides of midnight and the week boundary, the bell,
  range, a late arrival, a load, a repeated reading and a 60× crossing.
- Two feed scheduled players into one 44,100 Hz stereo mixer in memory.
  Check direction, attenuation, speech ducking and recovery. The Malt
  Passage test takes its listener from navigation node 548 at
  (170.125, 0.91, 118.125), **81.63 m** from hen yard 2 at
  (148.625, 1.0, 39.375). It measures each sound and the intervening
  silence. Record the four RMS readings from the shared job here.
