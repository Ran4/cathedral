---
name: lore-items-wave
description: "Tier 1+2 lore items implemented 2026-07-24 — ~55-kind catalog, drinks (Edible.thirst), 5 new stalls, 65 seed items backing ambient goals"
metadata: 
  node_type: memory
  type: project
  originSessionId: 81369d04-362f-4411-834c-27ee66055352
  modified: 2026-07-24T16:21:56.418Z
---

`features/implemented/add_items_described_in_the_lore.md` implemented 2026-07-24: all Tier 1+2
kinds live in `assets/world/items.json` (~55 kinds). Key seams for future item work:

- **Drinks**: `Edible {satiety, thirst}`; `eat` + the round's `silent_eat` apply both gauges and
  narrate `drank` when `thirst > satiety` (`ItemCatalog::is_drink`). Ale 1 spark/quench 160.
- **New stalls** (food.json + matching awnings in shelters.json — every stall pitch MUST lie
  inside an authored shelter polygon on walkable ground, or `every_food_pitch_uses_the_shared_shelter_map`
  and the pitch-offset fallback bite): chandlery (Wickmarket, dpcrk), wares ×2 (Wickmarket +
  Maren's Green, market_seller), simples bench (Maren's Green, healer), badge stall (Gradine,
  p0014 Gude Crake). Stall count pinned at 13 in round/tests.rs.
- **Silent purchase tie-break**: cheapest, then most-filling, then id — keeps "a spark buys a
  herring" against 1-spark apples/eggs.
- **65 seed items** in seed.json (ap/kn/fw/bl/lf/bn/bg/dc prefixes) held via lore sheets'
  `holds` back the recurring ambient goals; "Recover a dropped wooden button" (was impossible —
  no ground items/pickup verb exists) became "Buy a wooden button…" (wares stalls sell
  `keepsake {kind: wooden button}` at 1 spark).
- Public-snapshot size canary in cathedral-backends/world_data.rs raised 128→160 KiB for the
  seeded items; turn.j2 changed one line ("Eat (or drink)") — golden fixtures regenerated via
  `cargo test -p cathedral-sim --test golden_prompts regenerate_golden_fixtures -- --include-ignored`.

Related: [[food-and-items-design]], [[no-procedural-characters]].
