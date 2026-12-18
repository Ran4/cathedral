Status: Implemented and verified (2026-12-18)

# 83. Follow the drips home

*What yesterday left behind* · M · Animation · [Article n83](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n83) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/083.webp)

At Dayspring and High Wick, follow people carrying water back from
Ford Well and Chain Well. Leave a line of dark drops along the actual
walk to the door, close together at the curb and farther apart on
the way home.

Let the trail dry from the well end over a game hour. Leave no drops
on streets that are already wet.

## What makes a trail

The round already chooses the well, keeps the queue, refills thirst
and sends the drawer to a home or a trade post. Its nine keepers,
the ladder, deliveries and street graph stay as they are. Ford and
Chain are the two curbs in this scene. Observe actual draws there at
Dayspring or High Wick and follow each return to its own end, even if
the bell changes on the way. A passer-by, an approach, a queue and a
draw without a delivery leave no trail.

The refill gives the drawer no inventory item. Borrow #3's filled
`water_pail` for the return on the existing hand rig. Restore the
ordinary carry when the errand ends. Preserve offers, handovers, the
cradles and #67's practice props. No new inventory or save data.

Measure horizontal distance along successive positions from the local
engine, including bends, independently for each walker. Start with a
few closely spaced spills, about a third of a metre apart. Open out
to roughly a metre and a half away from the apron. Leave small,
uneven dark patches on the pail side of the walk. Use the existing
water material. Seat them on the actual apron, cobble ribbons, paving
and ground. A pause adds nothing. Never draw across a jump, a loaded
world or a gap left by rain.

Each patch fades from its own game-clock birth and is gone after one
game hour. The oldest end disappears first. Rain and wet streets wash
the evidence away, including while the street stays wet after rain.
Keep at most 4,096 drops, oldest out first, and 64 active or pending
walks. Share one mesh with reusable vertex and index buffers. Park it
when no marks are near the camera. On load, forget the old street,
pick up any live returns and paint only the steps taken from then on.

## Integrated checks

Job `ambient-070-081-082-083-20261218-02` passed 29/29 game tests
on `413f842`, including all eight `drips` cases. The joint hand test
kept #70's pot on Gile and the pail on Sible while she offered a loaf.
The carry, handover, cradle and procession checks also passed.

The `drips` test filter includes the hand rig, distance, drying, weather,
geometry, buffer limits and the local host. The host opens the full town
on day 2 at 07:00 for Ford and 12:00 for Chain, with clear weather.
All nine regular keepers were in place. Both drawers queued, refilled
after 3.2 s at 0.4 s polling and walked to their registered doors.

| Well and opening | Drawer | Walk | Drops | On cobbles |
| --- | --- | ---: | ---: | ---: |
| Ford, 07:00 | Sible Hobbe (`p005v`) | 280.40 m | 201 | 112 |
| Chain, 12:00 | Clemence Husk (`p005j`) | 262.67 m | 190 | 48 |

The first four gaps on both walks were within 0.312–0.368 m and the
last two within 1.378–1.622 m. Tests also covered bends, interruptions,
oldest-first expiry across a speed change, residual wetness, the drop
limit and reuse of the mesh buffers after repeated full batches.

## Picture review

Only when `CATHEDRAL_83_EVIDENCE_DIR` names a private temporary parent
does the test make new checkpoints. Use the printed `DRIPS_83_FIXTURES`
directory for the shared debug drive. The hidden, silent replay gave
nine distinct 1920×1080 views after warm-up. Times are day 2 requests.

- Ford at 07:38:31 was in shadow, with a post hiding part of the bend.
  At 07:38:50 Sible held one full pail in her left hand, with the trail
  curving back to the well.
- The same lane showed fresh drops at 07:40:03, fainter marks at
  08:08:59 and bare ground at 08:48:29. The last two views used 10×.
- At Chain at 12:35:51 nine drops crossed the apron, cobbles and earth.
  Rain cleared the whole line in the same view at 12:37:06.
- A separate clear-weather checkpoint showed Clemence carrying the
  pail at 13:24:20. By 13:25:49 she had left the frame and three
  widely spaced drops led to her doorstep.
