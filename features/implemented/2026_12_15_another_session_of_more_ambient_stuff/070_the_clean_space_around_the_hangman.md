Status: Implemented and verified (2026-12-18)

# 70. The clean space around the hangman

*Small dramas, no quests* · S · Simulation · [Article n70](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n70) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/070.webp)

At Lamplight, give Gile of Harne a pot of ale among the crowd outside
the Bell and Ladle on the Bellstand. Let the other townsfolk leave
three metres clear around him, even when he moves.

The player can step into the gap. Send Gile home to Bellfoot Passage
after Lamplight.

## One evening at the Bell and Ladle

Only Gile of Harne (`hgiha`) has this round. Keep the day worker's
morning, dinner at home, afternoon and Bellday prayers. Leave Gile Pike
(`a2gpk`) and the other trades alone. The High Wick leg can later take
the market-day exception in #71 independently of the evening.

At 18:00 Gile makes for Renna Tapster's end of the Bellstand. Walk
there from his actual position. Two places a few steps apart on the
paving outside the hearth-room let him shift his weight and walk on
every quarter hour. Keep the counter and its queue clear of both.
Give him a handled pot with ale in his left hand during this visit,
including the short walk. Like supper at the hearth, this is local
hospitality. Leave the stock, purses, deliveries and deliberate
right-hand offers alone.

At 21:00 put the pot down, release the crowd and let curfew take him
to the lodging under the tower stair. Stay through the Watch. His
baked household door is by the River Gate, over a kilometre away on
the street graph. Keep it for daytime meals and household business.
An explicit sleep leg at Bellfoot Passage must survive the curfew
rule that ordinarily sends a housed walker to that door.

## The space people leave

Centre the three metres on Gile's actual feet at the tavern. No
painted circle, invisible wall or player collision. Check both the
social pull towards a friend and the random wander, including the
actual end of a walk once routed. When he steps towards a stander or
across a destination already chosen, let the neighbour take a new
walkable spot promptly, even between ordinary decisions. Walk each
step over the checked paving. Never move a body by rewriting its
position. Leave conversations, custody, explicit trips, shelter,
food, water, work and supply errands in charge of their walkers.

## Implementation and verification

Gile's position at the Ladle now controls both the pot and the
gap, even after a reload. Essential trips can still cross the gap.

The early simulation filter is `hangman::` in the `checkpoints`
integration tests. The full walk checks the chosen and routed ends
of live wanders at each poll. Both crowd views require six neighbours
within eleven metres, at least four posted at the Bellstand, and
three metres clear. Set `CATHEDRAL_70_EVIDENCE_DIR` to a private
temporary directory to export `first`, `shifted`, `returning` and
`home` from that walk. The test writes nothing by default.

### The walk on Fifth

`ambient-070-sim-20261218-01` passed 22/22 on `18e11c0`. The town
kept all nine well keepers and Renna at her counter. Gile started
hungry by the River Gate at 12:00, ate at his door and was still
walking at 18:00. He covered 1,303.9 m.

| Checkpoint | Time | Observation |
| --- | --- | --- |
| `first` | 18:48:49 | 25 neighbours within 11 m, nearest 3.87 m away. |
| `shifted` | 19:03:51 | After a 2.50 m shift, 26 neighbours within 11 m, nearest 3.30 m away. |
| `returning` | 21:01:46 | Walking to Bellfoot Passage. |
| `home` | 21:06:44 | At his lodging. He stayed there for over ten simulation seconds. |

After reload the player stood undisturbed 1.20 m from Gile. The
walk tracked 16 wandering neighbours. Separate tests covered the
week, random and social destinations, a route ending inside the
gap, a committed walk interrupted early and a stander stepping away.

### Shared game checks

`ambient-070-081-082-083-20261218-01` on `23f4b62` passed all 17
#70 checks in a hidden, silent run with the fake backend. The five
1920×1080 views below were reviewed after warm-up. Times are from
the 1× capture clock in clear weather. Distances above are from the saves.

| Time | View |
| --- | --- |
| 18:51:09 | `first` shows Gile left of the crosshair, with bare paving between him and the crowd. |
| 18:51:59 | `pot` shows the handle at his left hand and the ale inside the rim. |
| 19:06:14 | `shifted` shows Gile and the gap right of the crosshair from the same camera. |
| 21:04:06 | `returning` shows him on the way back with his lantern. |
| 21:09:11 | `home` identifies Gile in the covered passage. It is too dark to read his grip. |

An unrelated test compile error (E0596) stopped the first test run.
`ambient-070-081-082-083-20261218-02` on `413f842` retained the same
binary and views and passed 29/29 game tests. The four `70-hand`
tests checked the models, the upright pot on Gile's left palm,
right-hand offers, pot removal and restored carry. The shared
`70-83-hand` test kept the pot and well pail on separate people
even with a stale pail claim on Gile.
