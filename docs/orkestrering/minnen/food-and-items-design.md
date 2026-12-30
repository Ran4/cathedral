---
name: food-and-items-design
description: "features/food_and_items/ — designed 2026-07-17, M0–M4 IMPLEMENTED 2026-07-18; M5 supply chain SCOPED 2026-07-19 in 07_the_supply_chain.md, not started"
metadata: 
  node_type: memory
  type: project
  originSessionId: 46fe6413-0250-45ce-adfe-8762d2a5907f
  modified: 2026-07-19T22:08:33.582Z
---

`features/food_and_items/` (designed 2026-07-17, triggered by session 224 where three NPCs
hallucinated bread stalls for Ilse) is **implemented through M4** on 2026-07-18: `d25c30f` M0
kinds/stacks, `5fd7f28` M1 spark standard, `b814b3c` M2 hunger, `08e2cf3` M3 bread round,
`4a6c714` M4 you_sell + coin picker.

Rasmus's binding rulings (kept during implementation): items are `{id, kind, quantity, metadata}`
stacks with an embedded catalog (`assets/world/items.json`, 4 food kinds + the spark — no item
explosion, no generic fish; Sven's `fzbn9` → herring); **one coin, the spark** (bell/lantern
excised at ×12; penny/copper are street slang); skip day-old bread; no player hunger. Vendor
restock at the Kindling + the Watch ledger (nightly wallet/stock reset) are **confessed
placeholders** that M5's real chain (bakehouse → miller → Wool Gate grain carts) must replace;
`features/the_near_countryside__aka_add_market_stalls.md` merges in when M5 starts.

Implementation notes that corrected the design: Bell and Ladle needed no new area (The
Bellstand already existed in areas.json + nav); rung-3 home-to-hearth is gated on a meal office
being active (else the famished cast deserts morning work); tavern nodes are hearths (else ~39
tavern-trade NPCs starve forever); ladder auto-eats are silent (self-percept only, no bystander
inbox flood); `you_sell` is template-derived per stall, written via two-phase vendor rebinding.
Steady state by design: whole cast famished at dawn (10-game-h gauge vs 13h supper→dinner gap,
no breakfast) — that famine is what feeds M3's morning market. Sparks conserved between Watch
resets, asserted per sale under `--trace-food`.

**M5 scoped 2026-07-19/20** in `features/food_and_items/07_the_supply_chain.md` (spec only, no code):
named **merchants** with carter retinues through the Wool + Stone gates → `grain` → miller mills
`flour` at the Wool Gate → baker bakes at a bakehouse on the grain road → the M3 market, unchanged.
Split M5a (merchants + `Presence`) / M5b (flour + the `Transform` verb) / M5c (bakehouse — kills
`restock`) / M5d (the return load — kills `close_books`).

Three binding rulings from Rasmus: the cast is fixed and hand-authored
([[no-procedural-characters]]); **the gate is the edge of the world** — nav stops dead at the gate
nodes and M5 does not extend it, so travellers flip an off-map `Presence` flag there (the Bevy host
already despawns actors that leave the snapshot, `src/smart_actors/actors.rs:120-131`); and the
arrivals must be **merchants/businesspeople, not peasants** — he pushed back on a first draft that
leaned on farmers hauling their own sacks.

That push-back produced the best idea in the spec: merchants **buy as well as sell**, so the cart
goes out loaded with Ombreval `cloth`. Sparks out for grain, sparks in for cloth — the economy
closes at the gate instead of via institutions printing money. Lore had already written the whole
network: `fp6ck` **Clemence Crake** (wholesale merchant, Tallage counter — her sheet literally says
"Brede wool bought…, Ombreval cloth sold out along the river and the Lantern Road"), her son
`fr9ck` **Renn Crake** (cargo broker, dodgy figures), `e1skl` Ewart Skell (draper), `fb3sk` Dunstan
Skell (money broker), `fa4sg` Ansel of Salorge (foreign merchant). New characters = the *road end*
of those families (~5-6), per the near-countryside brief's "one branch inside a gate, another on a
holding outside".

Related: [[movement-feature-status]], [[no-procedural-characters]].
