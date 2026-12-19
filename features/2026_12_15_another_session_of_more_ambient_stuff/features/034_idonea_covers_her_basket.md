Status: In verification (2026-12-19). Pair 28. The afternoon walk needs a repeat after the dinner change.

# 34. Idonea covers her basket

*The market sells something* · M · [Article n34](../index.html#n34) · [Sketch](../sketches/034.webp)

At the mouth of the Draper’s Reach, show Idonea Pell selling pies from
a basket on her arm. When Sergeant Havise Ashe approaches on her
Dayspring or Waning patrol, have Idonea cover the basket, walk to the
next corner, look back and uncover the pies when the way is clear.

## The street on 2026-12-19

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

## Implementation and review plan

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
approach and first covered stride to a fresh private directory. Review
the open pies, Ashe approaching, the covered walk, the stop and turn,
then the open basket at the mouth. Check the actual clock, distance,
hand contact and cloth state alongside each frame.
