Status: Code and focused tests ready (2026-12-17). Shared build, test run
and headless visual inspection with #1 pending.

# 3. The yellow cube becomes a bucket

*People stop being mannequins* · S · [Article n3](../index.html#n3) · [Sketch](../sketches/003.webp)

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

## Verification

- Run `smart_actors::hands::tests::` and `smart_actors::body::tests::` in the
  capped worker. Check the real catalog and seed, mesh reuse and bounds,
  grip contact while walking and at a distance, and carry → offer → flight
  → smaller receiver → release through the Bevy systems.
- With the shared debug build and fake backend, inspect Osanne from in front
  and beside her left shoulder, Havise's hem, Colm's knife, Pin Quern's
  bundle and Sible Hobbe's firewood. Check the two children's proportions
  with #1. Use a private drive fixture for the water pail, empty bucket,
  basket, salt sack, rope, hammer and cheese. Look for clipping, detached
  grips and duplicated props. Keep the ticket here until verified.
