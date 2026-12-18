Status: In progress (2026-12-18). Code and focused tests ready. Shared build, test run and visual verification pending.

# 83. Follow the drips home

*What yesterday left behind* · M · [Article n83](../index.html#n83) · [Sketch](../sketches/083.webp)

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

## Checks

- Start the shipped town with the case, navigation, homes, needs,
  stalls and all nine ordinary keepers. Observe the queue, timed draw,
  refill and real return at both wells. Check the trail against walked
  distances and street surfaces, and follow a household delivery to
  the door. Do not force a phase, reposition a drawer or cut a route.
- Check the pail and restored hand, pauses, bends, interruptions, clock
  changes, rain residue, expiry order and the limits on histories and
  mesh buffers. Run the focused tests with the shared build.
- From private checkpoints of these walks, let the same people walk
  again. Compare the curb with a later stretch, a delivery, the same
  ground as it dries and a wet interval. Use a hidden, silent fake
  session, discard the first frame and check the recorded times.

## Shared verification plan

The `drips` test filter includes the hand rig, distance, drying, weather,
geometry, buffer limits and the local host. The host opens the full town
on day 2 at 07:00 for Ford and 12:00 for Chain, with clear weather.
It selects the actual drawer and records the walked distance, marks
and cobble hits. At High Wick the goal must match the drawer's own
registered home.

Only when `CATHEDRAL_83_EVIDENCE_DIR` names a private temporary parent
does the test make new checkpoints. Use the printed `DRIPS_83_FIXTURES`
directory for the shared debug drive. Inspect the pail and close drops,
then the same lane fresh, fading and dry. Compare Chain before and
during rain. Finally check the approach and the last drops at the door.
