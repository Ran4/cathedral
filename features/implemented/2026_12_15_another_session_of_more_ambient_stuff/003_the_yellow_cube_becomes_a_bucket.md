Status: Implemented and verified (2026-12-17)

# 3. The yellow cube becomes a bucket

*People stop being mannequins* · S · [Article n3](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n3) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/003.webp)

Osanne Sark (`p0036`) should be recognisable by the uneven ends of her kindling
and the two ties across it. Havise Vell (`p002o`) carries a blanket folded over
her arm, with a striped hem. A pail hangs by its bail from a lowered arm.
The ten borrowed knives should have a grip and a short, tapered blade.

## Scope

- Replace the mustard placeholder for the 49 affected starting hands. The
  authored sheets and seed give 18 loads of firewood, 15 blankets, 10 knives,
  four small tied bundles, one pair of dice and one badge. The bundles use
  `generic`, a visual key also used by `tool`. Resolve that ambiguity from the
  snapshot kind, independent of names, actor IDs and language.
- Distinguish an empty bucket from a pail of water. Include a handled basket,
  coiled rope, gathered sacks (including salt), cheese and a handled tool.
  Group related catalog goods by shape. Use a neutral wrapped parcel for an
  unknown item. Build shared, low-detail meshes once and retain crowd fade.
- Only carried firewood rests on the left shoulder. Bring the hand up under
  the sticks. Use the existing rig's local space so a walk, turn or smaller
  body moves the load with its owner. Hang pails clear of the legs. Other
  goods stay at the hand or over the forearm.
- Keep snapshot selection, pockets, wallets and oldest-offer priority. An
  offered load goes to the extended right hand. Use the same model for a
  handover, once in flight and once on landing, at the appropriate grip.
  No changes to inventories, simulation, streets or first-person controls.

## Verification criteria

- Run `smart_actors::hands::tests::` and `smart_actors::body::tests::` in the
  capped worker. Check the real catalog and seed, mesh reuse and bounds,
  grip contact while walking and at a distance, and carry → offer → flight
  → smaller receiver → release through the Bevy systems.
- With the shared debug build and fake backend, inspect Osanne from in front
  and beside her left shoulder, Havise's hem, Colm's knife, Pin Quern's
  bundle and Sible Hobbe's firewood. Check the two children's proportions
  with #1. Use a private drive fixture for the water pail, empty bucket,
  basket, salt sack, rope, hammer and cheese. Look for clipping, detached
  grips and duplicated props.

## Result

All 47 catalog kinds that used the cube now resolve to shared models. Each
new model merges its coloured parts into one mesh with crowd fade. Related
goods share shapes. The wood follows the torso and a dedicated arm pose
brings the palm to the front binding. The blanket folds over the wrist and
the pail hangs from the lowered hand. The grips follow #1's stature scale.
Cloth and water use static geometry.

- The 40% worker built the game in `ambient-001-003-013-016-20261217-01`.
  After the #16 fixture fix, `ambient-001-003-013-016-20261217-03` passed
  105 focused tests, including 13 hand and 36 body tests, with no failures.
  The manual release timing test stayed ignored. A Bevy test tracked one
  load through the offer, flight, landing on a 65% scale rig and release.
- Reviewed 47 hidden, silent captures on the same binary with private
  fixtures and the fake backend. Discarded the blank first run and excluded
  obscured views as evidence. In `ambient-003-013-016-20261217-02`,
  `shoulder` shows Osanne supporting the front tie mid-stride. `parcel`,
  `basket` and `salt` show Pin's knot, a handled basket and a gathered sack.
- In `ambient-003-extra-20261217-04`, `water` shows the same seller as
  `bucket` in the previous run. The blue surface distinguishes the full
  pail. Both hang clear of the legs. `havise_side` shows the striped hem,
  `knife` the grip and taper, and `sible` the child's shoulder load. The
  coil, hammer, dice and badge were also visible.
- The first cheese views were inconclusive. In `ambient-003-cheese-20261217-05`
  each carrier received four portions. `corin_side` and `skell` show one
  wedge resting on the palm while walking. The unobstructed views showed
  no detached or duplicate props. The captures sample the catalog. Only
  the Bevy test covered the handover.
