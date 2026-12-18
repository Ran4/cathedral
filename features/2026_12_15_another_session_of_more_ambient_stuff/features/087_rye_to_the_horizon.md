Status: Code and focused tests ready (2026-12-18). Awaiting the shared build, tests and visual review on develop.

# 87. Rye to the horizon

*Up high and outside the walls* · M · [Article n87](../index.html#n87) · [Sketch](../sketches/087.webp)

Carry the countryside beyond the Stone, Wool and Harne gates.
Looking out through the Stone Gate, follow the pale ruts of the
Lantern Road between strips of rye and stubble, past a hedge and
two hayricks, until the road disappears into the haze.

Each working day, cut another strip and leave a row of stooks
where the rye stood.

## What the player should see

From walking height the open Stone Gate frames a pale road with two
worn wheel tracks. On the opening Highmarket the near left strip still
carries tall ears and the right has short straw and a line of tied
sheaves. Two high, capped ricks rise beyond a broken hedge on the left.
Keep the bend in view between the banks. The road and furrows should
lose contrast in the normal weather haze before their far ends show.

At Wool and Harne give each road its own bend and field boundaries.
Keep the Wool Gate sightline and a level patch around XZ (-33, 432),
75 m out, for the later post mill in #88. Leave the gate furniture,
the cart teams, the birds and all the people to their existing systems.

## Ground and harvest

- The old floor ends 38.5 m, 98 m and 56 m from Stone, Wool and Harne
  respectively. Meet its four edges with matching ground and level
  collision out another 2 km. Keep the existing floor, Serle, streets,
  cadastral data, map, gate barriers and navigation unchanged.
- Join Fabric Way, West Approach and Harne Road at their round cobble
  ends. Carry the ruts at the cart's 2.20 m track. Leave a clear lane
  through the hedge and generous turning room outside each arch.
- Project the absolute game day onto the crops at midnight. Each view
  gains one newly cut strip per working day, including both markets.
  Keep Seventh's fields on Bellday, then continue on Second. Keep
  stooks for two working weeks before the oldest strip returns to rye
  as the harvest moves on. Leave some mixed fields in the distance.
  Jumps and rewinds must select the same scene as a fresh start on
  that day. No saved state, actor jobs or elapsed-time simulation.
- Build the shapes once in the city module. Switch whole strips together
  before visibility propagation. Keep both versions on the same soil.

## Implementation

The city’s rye module extends all four sides of the old floor and
branches the three tracks from the existing gate centres. The country
roads and hedges use the city's weather-reactive earth. Each road has
18 strips in three groups, two solid ricks and further bands of colour
behind them. Close to the player a masked spray of grain rises above
the field surface. Cut sprays keep the same roots. The distant fields,
stooks and ricks use the normal distance fog. The opening in the Wool
hedge faces an 8 m radius clearing for #88.

## Acceptance

Check the shipped city and its actual collision under the three routes,
including the old edges, the cart width, gate baskets, and mill clearing.
Inspect the meshes and the projected day changes, including midnight,
Bellday, the following week, jumps, rewind and a missing clock.

Use the shared hidden build with the full town and fake backend. Discard
a warm-up. Check all three arches at eye height, walk across the old
ground edge, compare clear and foggy views and look back at the gates.
Compare consecutive harvests from the same camera. Check the recorded
game day, office and time for each view. Inspect a higher view as a
second check on seams and the road through the hedge.

The test filter is `city::rye::tests::`. The planned single-session
review starts on day 2 at Dayspring, compares clear and foggy High Wick
views, looks back in the Waning, then checks the arch at Lamplight.
Day 3 at High Wick repeats the day 2 view of the first left strip.
