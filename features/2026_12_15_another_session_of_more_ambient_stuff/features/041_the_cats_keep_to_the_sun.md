Status: Code ready (2026-12-18). Five bodies, 25 sites and seven focused tests in place. Shared build, test run and visual verification pending.

# 41. The cats keep to the sun

*Animals and green things* · S · [Article n41](../index.html#n41) · [Sketch](../sketches/041.webp)

Give each of the five rooftop voices a cat. Find sunlit places nearby for
the morning, High Wick and the Waning. Let each cat curl up, sit or tuck
its paws under it. Change perches only while the player looks away.

Check the doorstep, sill and barrel in Burnt Court against the light on
screen. Look under an awning in rain and up at the calling roof at night.

## What the player sees

The ginger tabby in the sketch belongs to Burnt Court. Look for its striped
tail and pale bib in all three poses. Give Eelback Alley, Crookneck Lane,
the back lanes of Slate Cistern and Gaunt Passage their own coats too.
Each cat has one body and five local resting places.

| Hour or condition | Burnt Court | Pose |
| --- | --- | --- |
| Kindling and Dayspring, 05:00–12:00 | On the step that catches the morning sun | Loaf, eyes closed |
| High Wick, 12:00–15:00 | Across the lane on a window ledge | Curled asleep |
| Waning, 15:00–18:00 | On a coopered barrel facing the afternoon light | Paws tucked |
| Daytime drizzle, rain or storm | Under canvas | Sitting, eyes open |
| Lamplight through the Watch, 18:00–05:00 | On the roof nearest the voice | Sitting against the sky |

Use the live office and weather. The night call continues in wet weather,
so the roof takes precedence during the three calling offices. Keep all
five original sound positions and timings. Some positions are over open
ground, including the centre of Burnt Court. Seat the cats on real roof
geometry within earshot. Leave the Gaunt hen's barrel to her.

Choose the other four rounds by the same light. At Dayspring sunlight
comes from the Stone Gate side (+X), swings toward +Z at High Wick and
comes from −X in the Waning. Account for the renderer's aim at (0, 0, 40),
the opposite roofs and the overhanging storeys. Confirm the sunny spots
on screen. Let the existing lights and shadows fall on the fur, including
moonlight. No changes to lighting, weather, sound playback or the sim.

## Where to look

The numbered houses below use the city plan's `omb_` prefix. The two
named houses use `named_gaunt_house` and `named_ferrant_house`.

| Cat | Morning | High Wick | Waning | Rain | Roof |
| --- | --- | --- | --- | --- | --- |
| Eelback, silver | f0170 sill | f0170 step | f0170 barrel | f0167 | f0170 |
| Burnt Court, ginger | f0144 flask shop step | f0136 sill across the Needle | f0144 side barrel | f0437 | f0436 |
| Crookneck, black and white | i0396 sill | f0164 sill | i0396 barrel | f0164 | f0164 |
| Slate Cistern, cream | i0545 step | f0220 sill | f0219 side barrel | f0220 | f0232 |
| Gaunt Passage, brown tabby | i0474 crate | Gaunt House sill | Ferrant House barrel | i0474 | Gaunt House |

The six shallow sills have bracketed wooden extensions. Two new barrels
stand at the side walls of f0144 and f0219. The rest of the cooperage and
the low crate are already there. Keep f0164's canvas and use the same
awning builder at the other four rain doors. At dusk use the near end
of each ridge and the flat roof above the Gaunt passage wall.

## Changing places

Test the whole body at **both** ends against the current player camera.
Looking at the old step keeps the sleeper there. Watching the empty sill
keeps it empty. Once both are out of sight, take the place due *now*,
even if more bells have rung or the rain has stopped. A different cat
across town can move independently. No visible pose swap, despawn or
travel, and no new saved state.

## Verification plan

- Run `city::cats::tests::` through the shared capped job. Check all five
  rounds against the built city, including support under paws, overhead
  cover, roof proximity and clear sun rays at 09:45, 13:15 and 16:30
  using the rendered direction.
  Exercise office boundaries, wet weather, changing the destination
  while watched, the edge of frame and looking back.
- Use the integrated debug executable in a hidden, silent, isolated drive.
  Discard a warm-up shot and record the actual clock at each capture.
  Start on day 2 at 02:00 with 144 seconds per day. Compare the dry
  Burnt Court step with the same view in rain. Check the empty awning,
  turn away from both places, then return to the identical view and
  check the sitting cat. Look for three sleepers at High Wick and three
  barrel tops in the Waning. Check the ginger silhouette at Lamplight
  and again after 21:00.
