Status: Implemented and verified (2026-12-18)

# 87. Rye to the horizon

*Up high and outside the walls* · M · [Article n87](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n87) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/087.webp)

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
At midnight on each new working day, one strip per road switches to
stubble. After twelve cuts, the oldest strip also returns to rye.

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

## Verification on 2026-12-18

In `ambient-071-085-087-097-game-20261218-01` the sight test failed.
Stone's wall hides the far rick from the middle of Fabric Way. Test
fix `94fea63` sights both caps beside the right leaf and measures the
asymmetric passage. The wall, ground and road stayed in place.

`ambient-087-097-game-recheck-20261218-01` on `edaf29c` passed 72/72
steps and 13/13 tests, including all three `city::rye::tests::` cases.

- Across 24 midnights both markets advanced the cut and Bellday held
  it. Jumps, rewind and a missing clock passed. Mesh checks covered all
  54 strips in both states, stalk heights, stook spacing and bindings.
- At Snuffing the closed Stone gate stopped the player at X = 345.628.
  At Dayspring the player walked from 20 m inside each gate with ground
  contact throughout. All 18 rays from eye height (1.56 m) to six rick
  caps were clear. Width samples were 0.1 m apart across the lane.

| Gate | Old edge outside gate | Walk ended outside gate | Clear width at least |
|---|---:|---:|---:|
| Stone | 38.5 m | 110.13 m | 4.9 m |
| Wool | 98 m | 110.68 m | 7.0 m |
| Harne | 56 m | 110.51 m | 7.0 m |

## Visual review

Both hidden, silent runs used the same `d8eac83` debug binary, full
town, fake backend and empty read-only save directories. After warm-up
I reviewed 13 retained views and a new `stone` from XZ (337.5, 102.1)
at 1920 × 1080. Game clock at 1× with 2,400 s per day.

| Day | Town time | View | Observation |
|---|---|---|---|
| 2 | 07:27:26 | `stone` | Both caps visible. Rye left of the ruts, stooks right. |
| 2 | 07:27:26 | `wool` | Two ricks left. Board and basket flank the gate. |
| 2 | 07:28:33 | `brede` | Clear tracks bend left of the mill site. |
| 2 | 07:29:45 | `harne` | Bend framed by the arch, both ricks right. |
| 2 | 07:30:59 | `east` | Tracks pass through the hedge gap. |
| 2 | 13:07:31 | `before` | Tall rye on the first left strip. |
| 2 | 13:08:41 | `clear` | Both ricks and the far bend visible at 350 m range. |
| 2 | 13:12:45 | `fog` | Same eye at 72 m range. Bend fades, near ruts clear. |
| 2 | 13:17:36 | `ruts` | On foot approaching X = 385. |
| 2 | 13:19:30 | `past_edge` | After 1.9 s walking, no step or gap. |
| 2 | 16:17:55 | `back` | Both ruts lead back into the gate. |
| 2 | 16:19:13 | `overview` | Two hedge gaps, continuous road into haze. |
| 2 | 19:36:08 | `lamps` | Basket alight, hedge and near rick in silhouette. |
| 3 | 13:59:59 | `after` | Same eye as `before`. Stubble and a new row of tied sheaves. |

Grain and sheaves partly mask the base of #88's clearing. The hedge
opening and sightline to 4 m above XZ (-33, 432) are clear. Both wheel
tracks passed collision checks out to 350 m. No cart journey was staged.
