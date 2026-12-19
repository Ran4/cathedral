Status: Implemented and verified (2026-12-19)

# 34. Idonea covers her basket

*The market sells something* · M · Simulation · [Article n34](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n34) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/034.webp)

At the mouth of the Draper’s Reach, show Idonea Pell selling pies from
a basket on her arm. When Sergeant Havise Ashe approaches on her
Dayspring or Waning patrol, have Idonea cover the basket, walk to the
next corner, look back and uncover the pies when the way is clear.

## Before this change

The cast already includes the unlicensed seller `p0013` and the bench
sergeant `p009x`. There is a generic carried basket, but no pie display
or reaction between the two. On the opening Highmarket the sellers'
shared round sends Idonea to Coswald's Yard. Ashe already walks from
Bell-and-Sluice to the Wickmarket, leaves for the Gradine at High Wick
and returns at the Waning. Keep that beat, including its 16 m leash.

The map pin for the Reach is halfway up the street at (100.125, 214.125).
Its mouth is at (22.125, 241.125). The paved approach runs past Osanne's
stall to the junction at (−7.875, 224.875). Ashe enters from the north
and walks towards (−17.375, 248.375). Even the mouth is about 40 m from
the centre. Idonea needs to work the market side of that approach for
the two walks to meet.

## What should happen

- Give Idonea three pitches around the entrance. Walk to each on the
  baked surface, including the last few steps round the stalls. Work the
  open side of the basket towards passing customers. Keep ordinary needs,
  shelter, conversations, orders, Bellday prayers and the walk home.
- Measure from Idonea's feet to Havise Ashe's actual position. At 25 m
  put the cloth over the pies and walk on. A player, another sergeant,
  a market bell or proximity to a map pin cannot trigger the dodge.
  Keep the destination through the walk. Stop there and turn to check
  where Ashe is. Keep the cloth on until clear, then sell again.
- Show woven willow, a bowed handle, individual golden pies and the
  sketch's red cloth with a pale hem. Follow the arm through the turn
  and the walk. A real load, offer or custody grip keeps its hand.
  Reserve the carrying arm through the usual hand activity signal so
  idle poses including #9 stay out of the way. No new goods, inventory
  changes, purchases or simulated offence.

## Acceptance

Start with the shipped case, full cast and all nine usual well keepers.
Check the route from the actual spawn, both office windows, the
approaching sergeant, each swept crossing, the covered walk, the pause,
the turn and the return to trade. Check a restore during the encounter
and release back to ordinary life. Exercise the articulated body, grip
priority and hand prop lifetime too.

Review the first sale, approach, covered walk and reopened basket in
one hidden, silent run. Use the same town captured by the walking test,
private read-only slots and the shared debug binary. Record the actual
clock and both actors' positions. Discard the warm-up and exclude blank,
repeated or obstructed views.

## Implementation

Idonea starts at the north row (6.125, 236.375) in Dayspring and
beside the stall (4.375, 248.625) in the Waning. The third pitch is
the mouth (20.125, 240.125). Her route loops north row → mouth →
stall → north row. The street graph gets her to work. A bounded local
walk connects the pitches, including the bend around the blocked stall.
At High Wick she can walk home for dinner as soon as she is hungry
and no ordinary food errand takes precedence. She finishes at her
existing hearth before walking back to the Wickmarket. Ashe's
workplaces, route, leash and needs are unchanged.

The round remembers the corner and phase across a restore. Idonea
takes one second to cover the basket, then commits to the crossing.
She looks back for at least 2.5 seconds and sells again at 26 m or
more. The extra metre prevents flicker at the 25 m boundary. The host
animates the linen and both arms from the round and existing hand
priorities. The basket and pies are shared meshes only.

The `pie_basket` tests span simulation, checkpoints and the body rig.
The checkpoint test starts at 07:00 on day 2 with the shipped case and
weather timeline. With `CATHEDRAL_34_EVIDENCE_DIR` set it exports the
approach and first covered stride to a fresh private directory.

## Highmarket walk

Day 2 started at 07:00:01 with 520 characters, 514 on the round, the
nine usual well keepers and 3,600 seconds per day at 1×. Idonea and
Ashe started 685.31 m apart. Both walked from their actual spawns.

- Idonea opened at 07:59:22. At 10:11:41 Ashe closed from 25.18 to
  24.70 m. Idonea had walked 299.3 m and Ashe 983.1 m. Idonea left
  at 10:12:10, turned at the mouth at 10:15:03 and reopened at
  10:16:10, 37.32 m from Ashe. The uninterrupted spells of selling
  before and after the crossing lasted 330.8 and 86.8 simulation seconds.
- The downpour interrupted trade at 10:50:53. Idonea reached the
  bread awning and left shelter at 13:43:32. She set out for dinner at
  13:44:49, reached the hearth at 14:36:01 and finished at 14:56:20.
  She was back at the market at 15:44:58. Her water assignment stayed
  unchanged. Ashe kept her midday duty at the Gradine.
- At 16:04:01 Ashe was already 21.75 m from the stall. Idonea covered
  the pies and walked round to the north row, reopening at 16:08:01.
  The test records this separately from the two approaches.
- At 16:28:10 Ashe closed from 25.43 to 24.63 m. Idonea left at
  16:28:39, looked back at 16:31:32 and reopened at 16:32:39,
  35.89 m from Ashe. The clear spells lasted 50.4 and 218.4 seconds.
  She put the basket away at 18:00:01 and was home by 19:02:44.

## Visual review

Both silent, hidden runs used the two read-only checkpoints from the
walk, with clear weather. The camera followed the two ordinary rounds. All 18
captures were distinct at 1920×1080 after discarding the warm-ups.
The handle met the left palm with zero measured gap throughout.

- In game 01 the first load message crossed the rim. The clearer
  10:11:24 view shows all six pies at 25.55 m. The 10:11:58 view
  shows the red cover at 23.96 m. At 62.906 seconds on the presentation
  clock Idonea kept her grip through an opportunity to scratch.
- At 10:13:28 and 10:14:17 she walked away at 2.10 m/s, still covered.
  She stopped at the mouth, faced Ashe at 10:15:43 and showed the
  pies again at 10:16:58, 38.08 m from Ashe.
- Six closer views in game 02 caught the right hand drawing the hem
  at 10:11:48, the covered stride at 10:12:20 and the pause at
  10:15:55. At 10:16:11 her hand was drawing the cloth back.
  At 10:16:28 it was fully open.

## Verification record

The 40% service ran the following jobs under the prefix
`ambient-009-034-`. Counts are distinct named cases.

- `sim-20261219-02` at `d4c380b` passed 94 independent tests.
  `sim-20261219-04` at `b0eb775` passed the revised full-day
  checkpoint and exported both starts for 95/95. The crossing also
  matched after a restore.
- `game-20261219-01` at `b0eb775` passed 132 cases including all
  92 regressions and built the shared executable. The two basket
  tests had left firewood `fw016` without its owner. They now keep
  Osanne Brant and use real transfers to Idonea and the player.
- `game-20261219-02` at `3fc09de` passed both basket tests and the
  corrected carrier clock test for #9, giving 135/135. Only the two
  test files changed. Both image runs used the same executable from
  `b0eb775` with SHA-256
  `338c896fc32ce2b68ffdb316156c9d2bb58bb90679bf2c0ae1756f537c8df8ae`.
