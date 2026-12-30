---
name: movement-feature-status
description: "Status of the 8-milestone movement feature, now COMPLETE (M0-M7) and living at features/implemented/movement/; per-milestone build notes and gotchas for the clock, nav bake, water round, daily round, go_to, crowds+lamps, and the night office"
metadata: 
  node_type: memory
  type: project
  originSessionId: 7ebd6189-ecf9-4fd9-92af-e570b5e137b9
  modified: 2026-07-26T08:09:08.465Z
---

`features/movement/` is an 8-milestone plan (M0–M7) to make the city move: a clock, a walkable
nav bake, then LLM-driven "smart actors" that walk their day. The sim owns NPC position (not Bevy);
pathfinding/steering will be pure Rust inside `crates/cathedral-sim`.

**Done (as of 2026-07-15): M0 — the clock.**
- `crates/cathedral-sim/src/clock.rs` — pure `WorldClock`/`Office`/`Weekday`/`WorldTime`, 15 tests. A
  projection of the host's `now`; no clock read in the sim.
- Engine: `EngineConfig.clock` + `ring_the_offices`; `poll` rings offices crossed + emits
  `EngineMessage::Clock` **every poll**; `EngineCommand::CycleTimeScale` (1×/10×/60×, continuity-preserving).
- The town bell is a **player-only `Sound`** (recipient = player only, no NPC percept, no nudge) — the
  offices are "a clock, not events" (`01_the_clock.md` §7). Do not route it through `emit_sound`.
- Host `src/smart_actors/clock.rs`: `WorldClockState` resource ← Clock message; `drive_sun` rotates the
  `Sun` marker (added in scene.rs) + sets illuminance/ambient from brightness; clock HUD; `T` key.
- Config under `smart_actors.clock` (`default_config.ron`).
- **The clock reaches the NPC prompt** (pulled forward from M5): `World.current_time: Option<WorldTime>`
  (engine sets it each poll, no revision bump) → sheet's `you_are.the_hour` = `"{office.label()} —
  {office.prompt_phrase()}"`. Optional/skipped when no clock, so the frozen golden fixtures stay
  byte-identical. So M5's sheet work now only needs `places_you_know` + `moving`.
- **Audit follow-ups also done:** office+scale mirrored to `logs.jsonl` on change (source `"clock"`, §6, for
  drive assertions); the **inbox is now bounded** (`INBOX_MAX_ENTRIES=64`, `character.rs::cap_front`; the
  §5.3 latent leak); invalid `clock.start_office` in config.ron warns instead of silently defaulting.
- **Still deferred (correctly):** the Scold's second curfew bell + dusk-grace enforcement (needs the watch
  layer, M4+); market-day *behavior* (M4); the countergait / second sun (M-later; sun angle is already a
  pure fn of `WorldTime` so it's easy to add).

**Gotcha:** the game clock advances in `Time<Virtual>` (what the engine `now` uses), which **lags
`Time<Real>`** (drive `sleep`s) when debug frames are slow — a real-time sleep advances game-time less
than `scale × sleep`. Reach a target hour via `clock.start_office` or a higher scale, not long sleeps.

**Done (as of 2026-07-15): M1 — the nav bake.**
- `scripts/bake_navigation.py` → `assets/world/navigation.json` (street graph: ~9k nodes, places,
  sites, ~2560 doors) + `navigation.bin` (2.4 MB walkable bitset, 0.25 m cells, main component only).
  Deterministic/reproducible (byte-stable re-bake; `bake_is_reproducible` ignored game test).
- **Load-bearing decision:** the walkable surface is the *exact complement of `CollisionWorld` at walk
  height*, not re-derived from the plan. A game test `export_collision_footprints` (ignored) writes
  `assets/world/collision_footprints.json` — every collider footprint crossing y=0.91 — and the bake
  subtracts those. This makes "roads win" automatic (overhead structures — bridges, malt-house — have
  colliders starting >3.8 m, so they're absent from the export and the covered way stays open) and
  makes the wall thickness / towers / gatehouses / bridge piers / ropewalk all handled for free.
  **Regenerate `collision_footprints.json` whenever scene collision changes, then re-bake.** The
  cathedral (Lanthorn) is built by CathedralPlugin (not build_city), so its footprint is subtracted
  explicitly in the bake.
- **Graph** = 49 road centrelines split at crossings, welded, snapped to walkable; every edge validated
  against the bitset and re-routed with a windowed grid-A* where a schematic centreline clips a building
  (St Maren's etc.), so every edge lies on walkable ground. Places/sites/doors attach as leaves.
- **Door fix done:** `choose_door_edge` picks the `stable_hash`-tie-broken edge *only among edges you
  can stand at* (midpoint+0.8 m outward walkable, length ≥3.2 to stay render-eligible); the chosen edge
  is baked and `city/mod.rs::add_facade_openings` now consumes it (`door_edges_from_json`), so the
  visible door == the nav door. Sealed buildings (2) get no door.
- **Rust nav module** `crates/cathedral-sim/src/nav/` — `NavData::from_parts(json, bitset)`, `is_walkable`,
  `nearest_node`, A*/Dijkstra (`route_nodes`/`distances_from`/`route_between`), `Route`. Pure, frozen deps.
- **Tests:** `cargo test -p cathedral-sim navigation` (11: reachability, every-door, graph↔bitset,
  roads/Cut/Reach/Malt passable, manifest FNV drift guard). Game crate: `no_walkable_cell_is_solid`,
  `the_door_you_see_is_the_door_you_walk_to`. F7 overlay (`src/nav_overlay.rs`, `NavDebugPlugin`) draws
  the graph; verified via `CATHEDRAL_DRIVE='sleep 3; key F7; shot navgraph; quit'`.
- **Well queue aprons are already walkable** (74–99% of each well area) — because the bake subtracts the
  *real* exported colliders, and `water.rs` deliberately colludes the well stonework (curb/posts/troughs)
  while leaving the apron/queue space open. So M3's water round does NOT need an apron carve-back; that
  was only true of an earlier (abandoned) full-OBB approach.
- **Not done in M1 (correct):** interior nav (cathedral floor is subtracted, not carved); no NPC moves yet.

**M1 code-review fixes (done 2026-07-15, before M2):** an adversarial review of the M1 bake found and
I fixed 4 real issues, then **re-baked** `assets/world/{navigation.json,navigation.bin,collision_footprints.json}`:
(1) the collision export sampled a single plane at y=0.91, so solids topping out below it (water troughs,
the bellstand platform, cistern boxes) were baked *walkable* though the player's full-height AABB hits them
— `solid_footprints_at_height(y)` is now `solid_footprints_in_band(lo,hi)` over the standing band
`[WALK_Y-PLAYER_HALF.y, +] = [0.01,1.81]` (`src/controller.rs`), footprints 3288→3321; (2) the bake emitted
**phantom doors** for the 2 bridges + malt-house that the renderer never draws — the door loop now mirrors
`add_facade_openings`' skip (`use=="bridge" || id=="named_malt_house"`), doors 2562→2559; (3)+(4) the two
guard tests (`no_walkable_cell_is_solid`, `the_door_you_see_is_the_door_you_walk_to`, `every_named_place_is_reachable`)
were strengthened to actually catch these. Door-count floor lowered 2560→2555 (the old floor was propped up by
the phantom doors). Places still 68.

**Done (as of 2026-07-15): M2 — one NPC walks.**
- The sim owns the walk. `EngineConfig.nav: Option<Arc<NavData>>` (`None` default ⇒ frozen fixtures untouched);
  `NavData` now loaded into the engine (host `local_engine.rs` + headless bin both `include`/read
  `assets/world/navigation.{json,bin}`). `CharacterState.movement: Option<Movement>` (remaining polyline, speed,
  continuous `gait_phase`, a `Patrol` ping-pong). `World::step_movement(dt, nav)` advances movers **without
  `touch_public_state`** — the hot/cold split: positions ride `EngineMessage::Movement { moved: Vec<ActorMotion> }`
  (like `Clock`, no `world_revision` bump), cold name/knows snapshot only rebuilds on a real revision.
- Engine drives a **fixed 20 Hz accumulator** in `poll` (`MOVEMENT_TICK_SECONDS=0.05`, `WALK_SPEED_MPS=1.8`,
  `MAX_MOVEMENT_CATCHUP_SLICES=64` bounds a big `now` jump), before the stage block. `tick_movement`/`movement_now`
  in `engine.rs`.
- **§5.1 novelty fix shipped here:** `attention.rs::context_hash` counts a neighbour only if `Character::is_settled()`
  (`speed() < SETTLED_SPEED_MPS=0.15`); a passer-by doesn't churn the hash, a stopper does. Player has `movement:None`
  ⇒ settled ⇒ always counted (unchanged).
- Host: `MovementInbox` resource ← `Movement` message; `drive_npc_bodies` (`src/smart_actors/actors.rs`) interpolates
  each mover's `Transform` prev→current over the 50 ms window, ordered **after** `reconcile_actor_views` so it owns the
  mover transform. **No second `Time<Fixed>`** (avoids fighting the player's 120 Hz controller); `NpcMotion` component +
  `lerp_angle` shortest-arc helper.
- Hard-coded pacer = `p0012` (market-seller) on the west forecourt between "Tenterhook Lane" and "Seraph statue",
  visible from spawn; `Engine::new::seed_pacing_actor` (diagnostic-and-skip, never panics). **M4 replaces the patrol
  with the real round.**
- Verified: `cargo test -p cathedral-sim` 373 pass (incl. the 20 golden fixtures unchanged); game builds; headless
  `--fake -t 60 --trace-positions` shows p0012 at 1.8 m/s; in-game drive shows it visibly walk left across two shots.
- **Gotcha:** in-game *visible* travel per real second trails 1.8 m/s because the engine runs on `Time<Virtual>`,
  which lags wall-clock under heavy frames — same lag the clock/sun have. The sim speed itself is exactly 1.8 m/s.

**Done (as of 2026-07-15): M3 — the water round (the ⭐ vertical slice).**
- New pure module `crates/cathedral-sim/src/round.rs` = the whole non-LLM behaviour layer. `WaterRound` lives on
  the `Engine`, seeded in `Engine::new` (gated on `nav`, diagnostic-and-skip like the pacer), ticked via
  `round::tick(...)` in `poll` right **after** `tick_movement` (also nav-gated ⇒ inert without nav ⇒ fixtures
  byte-identical).
- **Dynamic `statuses` axis = `CharacterState.needs: Needs { thirst }`** (0–255, high=satisfied; `Needs` in
  `character.rs`). NOT rendered in M3 (M5's sheet job) ⇒ golden prompts unchanged. Decays by **game time** via new
  `WorldClock::game_days(now)` (was private `total_days`), so the `T` scale speeds thirst up too.
- **`Movement.patrol` is now `Option<Patrol>`**: `Some` = M2 pacer ping-pong; `None` = the ladder owns arrival
  (step_movement just stops on empty path). Updated all constructors (pacer, walker fixture, attention/engine tests).
- **Ladder (rungs 2,6,11,12 only)** — flat first-match, jittered 1–6 s cadence, **pure hashes not RNG**
  (`hash01(salt,id,epoch)`, the attention.rs idiom): 2 parched(`<38`)→well now; 6 thirsty(`<178`)→well if queue short;
  11 social→drift to a known settled neighbour ≤8 m; 12 wander within a leash of home (40% gate).
- **9 sources** resolved from nav by DISPLAY NAME (`nav.place("Chain Well")`, not the `chain_well` id — key trap).
  `lore/wells_and_water.md` names exactly nine ward DRINKING sources; the Shambles well (slaughter-yard *work* well)
  and Seven Lofts fire tanks are both excluded. Each gets a **keeper** = nearest idle **ambient** NPC (significance
  filter so no named character is pinned), pinned at the curb; a source with no ambient nearby goes unkept (fine).
- **Queue** at the curb, **household vessels before trade** (`domestic_servant` households + `cloth_worker`/
  `garment_worker` trade vessels — ~69 drawers). Draw refills thirst→MAX, then **home again** (route to spawn).
- **THE SOUND MODEL (a review caught the token-budget trap):** the windlass is emitted like the BELL — an
  **unattributed WORLD sound (`actor_id=None`) heard only by the player**, NO NPC recipient, NO nudge. Reason:
  `flush_sound` hands the scheduler's single **proximity-UNGATED priority slot** to the nearest LLM hearer
  (`scheduler.rs:754` returns priority before the stage gate), so a per-NPC-recipient sound every ~4s × 8 wells
  would pin that slot and fire back-to-back LLM turns at off-stage ambients — a continuous token bill, the opposite
  of "zero tokens". The "ask the drawer" affordance is served instead by the **drawer `remember_percept`-ing their
  own draw** at draw start (no sound, no nudge). Do NOT route well sounds through `emit_sound` (it delivers NPC
  recipients → nudge).
- **Catalog:** the 4 water sounds gained a `seen` line (PAST tense so "{actor}"→"You" reads: "You drew water…") used
  for the drawer's self-memory, but kept **`actor_emittable=false`** — flipping it would add them to the `make_sound`
  verb list and regenerate all 20 golden fixtures (M5, not M3). So M3 is genuinely zero-token / prompt-neutral.
- Verified: `cargo test -p cathedral-sim` 378 pass (5 new `round` tests incl. end-to-end slice); game runs the round
  in-engine (`water round: 9 sources, 8 staffed, 69 drawers`), no regression. Headless
  `--fake --watch-clock 0.15 --trace-water` shows the whole cast cycling (thirsty count waves; draw sounds show as
  unattributed `? :: <sound> (0 heard)` when no player is near — proof nobody is nudged).
- **Adversarial review** (multi-agent workflow) confirmed exactly 2 defects, both fixed: (1) the priority-nudge token
  blowup above; (2) the Shambles off-by-one. Determinism/hot-cold/keeper-pin/integration all verified clean.
- **Gotcha:** `CATHEDRAL_DRIVE key` is a single-frame tap ⇒ can't walk the player the ~107 m from spawn (0,95) to the
  nearest well, so in-game *audibility* is proven headless (recipient counts), not by an automated screenshot.

**Done (as of 2026-07-15): M4 — the daily round.**
- **Generalised M3 in place:** `WaterRound`→`Round` (`round.rs`, ~1160 lines; tests moved to `round/tests.rs`).
  Enrols the **whole LLM cast** — each `Townsperson` has `home: Option<Vec3>` (baked; `None`=homeless), `base`
  (home or spawn, for the wander/water-return leash), resolved `legs: Vec<RoundLeg>`, `leash_m`, `curfew_exempt`,
  and the M3 `source: Option<usize>` (water only for `domestic_servant`/`cloth_worker`/`garment_worker`). Water is
  now 2 rungs of the one ladder.
- **Ladder (decide()):** curfew(5, night∈{Snuffing,Watch} & housed & !exempt → home) → parched(2) → thirsty(6) →
  round(9, walk to the active leg's anchor) → social(11) → wander(12). `active_leg(legs,office,weekday)` = the
  eligible leg with the greatest `from`, later array-position wins a tie (so a market-day `only_on` leg placed
  AFTER the generic one wins on its day, filtered out otherwise); deep-night-before-first-leg carries the day's tail.
- **TWO load-bearing bugs found in bring-up:** (1) **wander/social leash must be anchored at the current POST,
  not `base`/home** — anchoring at home yanked every worker who reached a square straight back to his door, so
  nobody settled by day (`anchor = active_leg.map_or(base, |l| l.at)`). (2) the census must count **post-proximity
  first (walking or standing)**, else a 3 m wander at a post reads as "walking".
- **Content, all embedded via `include_str!`** (like the game host embeds nav) so both hosts get M4 with no wiring,
  inert without nav: `assets/world/rounds.json` (authored: `workplaces` occ→nav-place names; 8 `archetypes`
  day_worker/market_trader/cleric/tavern/night_watch/lamplighter/wharf/stationary; `occupations` all 65 →
  archetype; `routes` = 19 majors by 5-char id) + `assets/world/homes.json` (baked).
- **`scripts/bake_homes.py`** → homes.json: char sorted by id, skip homeless circumstances {pauper,unhoused,
  insecure_lodging} (=100 → no bed = the streets-at-curfew cohort), else nearest unclaimed residential DOOR in own
  ward (`planning_ward`→building `district`; bell_and_sluice absorbs Bell/Sluice Ward), **fall back city-wide when
  the ward runs out** (Weigh/Reed/Wick short → 290 ward-local + 110 fallback = 400 housed). Byte-reproducible.
- **Curfew-exempt** (stay out at the Snuffing) = the tavern/night_watch/lamplighter archetypes + Renna/Corin route
  flags; the ~100 homeless linger by default (home None → curfew skipped → wander near base).
- **Census:** `Round::census(world,clock,now)`→`Census{total,walking,at_home,at_post,in_street,by_place}`; engine
  `round_census(now)`; headless **`--census-by-area`** samples WITHIN each office (not at the bell). Verified over a
  game day: Moorings/taverns at the Kindling, squares full at High Wick (Wickmarket ~45, Coswald's ~30), streets
  clear at the Snuffing (home >240) but the Hungry Ox(27)/Bell-and-Ladle(~18) do NOT empty. Exactly the milestone.
- Verified: `cargo test -p cathedral-sim` 167 lib +others all green (20 golden fixtures byte-identical — round inert
  w/ nav None); water round still flows in the integrated run; full workspace builds; backends 136 tests green.
- **Deferred (correctly, not in M4's ship list):** gate-caught boatmen (needs `outer_wharves` + gate nodes OUTSIDE
  the wall — the baked graph has none there); `hunger`/`fatigue` needs; `Indoors` render-hide.
- **Gotcha:** `--watch-clock`'s default 18 s step exceeds the mover catch-up budget (3.2 s) → walkers never arrive;
  the census/water paths cap the step at ≤3.0 s. Sample the census mid-office, never at the bell (whole cast just re-routed).
- **Adversarial review (multi-agent workflow) confirmed 5 defects, all fixed:** (1) Dame Aldith (aq7ld) — her route
  override dropped `curfew_exempt`, so the walled anchoress was marched to a nominal home nightly → added the flag;
  (2) the ladder checked **curfew (5) before parched (2)** — spec says a parched drawer goes to the well *regardless of
  the hour* → split the water rungs so parched precedes curfew, thirsty follows it; (3) the `tavern` archetype (+Renna)
  had **no sleep leg** and was curfew-exempt → 39 staff pinned 24 h → added a `watch → home sleep` leg (they close in
  the deep Watch); (4) `Decision::Wander` left `movement=Some(empty)` uncleared → now sets `Phase::Travelling` like every
  other errand; (5) doc said "20 routes", it's 19 (Ede dropped, uncertain join). **General lesson:** a route override
  REPLACES the occupation archetype wholesale (build_legs takes the route branch first), so any flag the archetype set
  (`curfew_exempt`, a sleep leg) must be repeated in the override — it is NOT merged.
- **WARNING (process):** the *understand* workflow's read-only agents overstepped and edited `attention.rs`/`character.rs`
  (a `counts_as_present` refactor) + wrote `features/refactor_long_rust_code.md` — all UNREQUESTED; reverted. Give
  read-only mapping subagents Explore-type/read-only tools, or they may "helpfully" refactor.

**Done (as of 2026-07-16): M5 — `go_to` + the wayfinding whitelist.**
- **New registry:** `scripts/bake_places.py` → `assets/world/places.json` (68 nav places + 8 ward anchors under
  opaque `pl_xxxx` ids; ward classification via the authored `00_city_plan.md` ward BOUNDS first — nearest-building
  fell wrong on the Gradine — nearest mapped building as fallback). `crates/cathedral-sim/src/places.rs` loads it into
  `World.places` (`PlaceRegistry`); the 401 baked homes are added at `Round::seed` as "<Name>'s house" (never in the
  name lookup — two Tam Ruds would collide). Rust generates home ids with the same FNV/base-36 scheme, collision-bumped.
- **Verbs** (`actions.rs`): `go_to {place_id|person}` sets `CharacterState.intent` (`TravelIntent`; budget =
  max(30 s, 2.5× route/1.8) real seconds; **deadline stamped by the round's first tick — the action layer has no
  clock**); `stop {}` clears it (no percept); `tell_way {person, place_id}` writes the target's
  `CharacterState.places_known` + one inbox line. Errors `unknown_place`/`no_route` (+`TooFar` reserved, unraised).
  Engine sets `World.nav` so actions can route at intent time. `go_to` person is sight-gated (20 m), self-percept
  "You set off for/after …" via remember_percept.
- **Ladder rung 8** (between thirsty 6 and round 9) walks the intent (`Decision::TravelIntent` + Townsperson
  `travel_for_intent` so `stop` halts exactly that walk); per-poll `round::tick_intents` owns the endings: arrival
  ("You have arrived at X."), expiry lapse, pressing-rung preemption ("The curfew/Thirst turned you back before you
  reached X." — detected via the pressure line), person-follow (re-path each poll while visible, degrade to last-seen
  + "You have lost sight of …", catch at 2 m). **`round::tick` now RETURNS nudge ids** → engine feeds
  `scheduler.prioritize(…, false)`; `tell_way`'s person gets the same handoff as an addressed `say` (scheduler
  `apply_reply`). **The intent rung is EXEMPT from the conversation hold** (post-playtest fix: holding it left the
  "meet me at the Gradine" walker standing ~20–30 s — the warm-exchange memory — after their goodbye): a go_to is
  self-willed and a **fresh intent sets off the same tick** (`tick_intents` lays the first walk on its
  deadline-stamping tick; even the 1–6 s ladder cadence read as hesitation in play). `interrupt_for_conversation`
  still stops them for each fresh addressed line; the resume goes through the ladder cadence (1–6 s — the answer's
  beat); `stop {}` is how the mind chooses to stay. Only fresh-lay and visible-follow re-path run per poll; lost-target
  and post-interrupt walks stay on the cadence so the rung order (needs above errand) keeps ruling.
- **KEY GOTCHA — the final off-graph stride:** routed paths end at the nearest nav NODE; a followed person (or
  last-seen spot) stands metres off it, so a follow stalls ~12 m short. `route_path_to_point` appends the target
  itself when `nav.is_walkable` — used by the follow re-path and TravelIntent walks. (Also why test targets must
  stand ON the street midline: e.g. Gradine-node+12 m east is NOT walkable per the bitset.)
- **Seeding** (`Round::seed`): everyone gets the 7 `kind:"major"` places + all 8 wards (coarse = legal first step);
  plus own-ward places (`lore.planning_ward.as_str()`), own home, workplace/leg labels via `registry.named()`, homes
  of everyone in `knows` (all homes registered BEFORE whitelists — roster order). Diagnostic: "wayfinding: 477 places
  in the registry (401 homes)".
- **Sheet:** `places_you_know` after `you_are` (sorted by name then id; `place_id` key; rendered even when empty) and
  `moving: !is_settled()` on `you_see` people only (offer sections stay flag-free). `turn.j2` lost the "(like walking
  somewhere)" clause, gained the 4 verb examples + a places_you_know paragraph. The 4 water sounds flipped
  `actor_emittable=true` (the M3 deferral). **All 20 golden fixtures regenerated** via a new `#[ignore]`d
  `regenerate_golden_fixtures` test in golden_prompts.rs — the documented regen path from now on.
- Verified: 423 sim tests green (40 round incl. full errand/follow/lapse/preempt/tell_way loops on the committed
  graph; engine-level nudge test; sheet tests), backends 143, workspace builds, headless smoke clean. In-game
  live-provider "meet me at the Gradine" test is manual (fake cognition never issues go_to).

**Done (as of 2026-07-17): M7 — crowds and the lamplighters (gait data still NOT rendered).**
- **Lane offsets:** `NavData::offset_route(route, lane)` shifts every walk's polyline once at route-set
  time — keep-right 0.4 + per-actor jitter ±0.3 (`world::lane_fraction` off the shared
  `world::hash01`, moved there from round.rs), budget = *traversed edge's* half-width (not the node's
  widest — that overstates alley mouths) − 0.35 agent radius, every vertex `is_walkable`-clamped,
  **final vertex exact** (arrival semantics). Applied in `round.rs::route_path`(+`_to_point`, now
  taking `id`) and the patrol refill in `step_movement`.
- **Avoidance on stage:** `World::step_movement(dt, nav, stage: Option<Vec3>)` — engine passes the
  player pos; movers within 32 m get separation from ≤6 neighbours in a 1.2 m bubble off a
  start-of-tick position snapshot (order-independent), right-biased on head-on (each to their OWN
  right so streams break apart), capped 0.9 m/s·dt, walkable-clamped. Tests pass `None` ⇒ unchanged.
- **Needle claim:** `World.needle_claim` (`NeedleClaim{holder, dir}`), 14 m circle around nav place
  "The Needle" (node 90; ALL its edges are 0.6 hw — the narrow component spans 196 nodes, so the
  claim is a local circle, not width-derived). Opposing entrant waits at the mouth
  (`Movement.choke_wait` accumulates dt); ≥18 s ⇒ reroute via new `route_nodes_avoiding(start, goal,
  avoid)`; same-direction followers file in; claim releases when holder exits or stops walking
  (conversation ⇒ movement=None ⇒ release) — deadlock-free.
- **Lamplighters = BEATS, not one round (the honest departure from #21):** measured on the baked
  graph, Gradine→Coswald's is 1,360 m on foot (281 m crow), Coswald's→Tallage 2,037 m ⇒ a 5-square
  solo circuit ≈5 km vs a ~27 min night (3600 s/day) — impossible. `rounds.json: lamp_keepers` maps
  dtbvl (Tobin Vell, authored taper-can) → Wickmarket+Gradine; drhcr/p004m/p004l → Coswald's/
  Tallage/Maren's Green. 20 `Lamp`s (ring of 4/square, probed onto pavement from the site node) in
  `Round`; rung 8½ (deferrable ⇒ **conversation delays the quarter's light** — the acceptance line);
  `Decision::WalkToLamp` (MUST use `route_path_to_point` — lamps are off-graph; plain Travel strands
  the keeper at the nearest node) + `LightLamp` (remember_percept "You light the lamp at X.");
  **committed target per keeper** (`lamp_targets` — re-running nearest-unlit from a MOVING body
  oscillates between far posts and walks the night away; found in bring-up); **one Belwyn's lamp per
  square per night** (canon), rolled off keeper+day+`stable_hash(square)`; Kindling snuffs all.
  `EngineMessage::Lamps{Vec<LampView>}` republished on `lamp_revision` change (seed=1 ⇒ first poll
  announces the dark posts); host `src/smart_actors/lamps.rs` (CityLamps resource ← drain via a
  `HotChannels` SystemParam — drain_bridge_messages hit Bevy's 16-param limit) spawns post+emissive
  head+shadow-off PointLight (30k lm, 18 m) per lamp; headless prints `[lamps] N/20 lit`.
- **VisibilityRange:** on the 3 mesh CHILDREN (body/head/nose) — the component is per-mesh-entity,
  NOT inherited from the root (checked bevy_camera 0.19 source: `check_visibility_ranges` queries
  only entities WITH it). 120–150 m dither. Bevy light views respect it (bevy_light checks
  `entity_is_in_range_of_view`) ⇒ faded NPCs leave the sun's shadow pass — so the cascade keeps the
  graphics pass's deliberate 14/320 m (do NOT shorten it; that regresses the raking building shadows).
  Import path: `bevy::camera::visibility::VisibilityRange`.
- **GAIT NOW VISUAL (as of 2026-07-19, via npc_bodies M1 — see [[npc-bodies-status]]):** the M1
  walk cycle reads `speed`/`gait_phase` from MotionSample into the body pose pipeline
  (`src/smart_actors/body.rs`). Retuned `GAIT_CADENCE` 1.4→0.67 so feet don't skate. At M7 ship
  time this was still unbuilt (`drive_npc_bodies` ignored them); that note is now historical.
- Verified: 438 sim tests (7 new: lanes/avoidance×2/Needle×3 in world.rs, lamps×2 in round/tests.rs),
  195 game tests, headless night shows publish-dark → climb → Kindling snuff, in-game dusk drive run.
- **Gotcha:** piping `cargo run` (drive mode) through `| head` SIGPIPE-kills the game mid-script —
  redirect to a file instead.

**Done (as of 2026-07-26): M6 — the Night Office. The feature is now COMPLETE (M0–M7).**
The folder moved to `features/implemented/movement/`, and every `features/movement/...` citation in
the source doc comments was rewritten to the new path. Details in [[night-office-status]].

Headless demos: clock `cargo run -p cathedral-backends --bin cathedral-headless -- --fake --seconds-per-day 60 --watch-clock 2`;
movement `... --fake -t 60 --trace-positions`; water round `... --fake --watch-clock 0.15 --trace-water`;
daily round `... --fake --start-office watch --watch-clock 1 --census-by-area`.
