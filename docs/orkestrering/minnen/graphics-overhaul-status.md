---
name: graphics-overhaul-status
description: Graphics/verticality state — overhead layer + overhead-life kit done 2026-07-18; storey increase declined by user
metadata: 
  node_type: memory
  type: project
  originSessionId: d58877cf-32c1-4db6-9818-3cc7cc45d7a0
  modified: 2026-07-24T09:20:05.910Z
---

The 2026-07-17 overnight overhaul (more-verticality branch, since merged to develop) delivered
SSAO/SMAA/bloom, capped sun arc, punched openings, eaves/chimneys, tint+grime vertex colors,
jetties, the Bellstand belfry + parish bell stages, 23 street galleries, 2,380 batched prop
clusters. On 2026-07-18 the verticality feature was finished on develop
(features/implemented/verticality.md): geometric timber framing, dressed covered passages,
19 arcade strips, ~36 yard stairs — and later that day the **overhead-life kit**: 398 laundry
lines, 133 hoist gantries with hanging loads, 32 open railed balconies, bridge-mouth voussoir
arches, 166 shopfront awnings, plus gpt-image-2 cloth artwork (ombreval_linen/canvas.png via
scripts/generate_cloth_textures.py). The **plan-generator storey increase was explicitly
declined by Rasmus** ("houses are high enough") — do not propose it again; the wanted feel is
overhead life, not taller fabric. Chimney smoke landed later on 2026-07-18
(features/implemented/smokey_town.md, src/city/smoke.rs): all puffs in ONE per-frame-rewritten
billboard mesh, procedural puff atlas via scripts/generate_smoke_texture.py. Clock-aware smoke
followed the same day (features/implemented/handle_the_snuffing.md): `hearth_heat` gates each
plume on the sim clock (lit after the Kindling, doused at the Snuffing, ~10% early bakehouse
hearths firing at the Watch, per-puff birth-time sampling), warehouses excluded from the census
(561 of 2,858 flues smoke), `seconds_per_day` now on WorldClockState (re-exported at
`crate::smart_actors::WorldClockState`); fallback with no/silent clock = full burn. Remaining
graphics work: AutoExposure, volumetric fog,
texture v2 with normal maps (features/its_at_least_2011_now_baby.md).

**2026-07-19 sun-model change (Rasmus, "too dark/grey at 07:00"):** the old capped
`arc.sqrt()*0.42` fudge-curve sun in `src/smart_actors/clock.rs::drive_sun` was replaced with a
**real solar-position transform** for a **temperate-summer sky** (`SUN_LATITUDE_DEG=48.0`,
`SUN_DECLINATION_DEG=23.44`, June solstice) — user picked this over a stylized re-tune AND over
adding AutoExposure. Consequence: sun rises ~04:00 so 07:00 is ~27° (was ~13°) and noon is now
~65° (was capped ~50°) → **midday is more overhead / façade shadows shorter than before** (an
accepted tradeoff, not a regression). Also `crates/cathedral-sim/src/clock.rs::brightness_at`
dawn ramp now finishes 06:30 (`DAWN_END = 6.5/24`, was 8.0/24) so the Dayspring (07:00) opens at
full illuminance/ambient instead of ~67%/84%; its ramp test now samples 05:45. Distance fog
lightened to `srgba(0.74,0.82,0.88,1.0)` (was 0.58,0.68,0.73) so the far city reads as bright
haze. To retune the sky, change the two SUN_* consts (latitude/season) and fog visibility (300). NOTE: rustfmt on
src/city/mod.rs reformats child modules and non-fmt-clean sibling code — use targeted edits and
revert unrelated hunks.

**2026-07-23 window glass v2 + see-through near panes:** the buildings are hollow shells (real
openings since 44332fb 2026-07-17) with NO interiors; the near-black opaque glass read as
"gaping holes into empty rooms". Fixed in two steps: (1) glass rebalanced (lighter quarrel
tint, roughness 0.28, reflectance 0.62 — panes catch the atmosphere env map); (2) glass is now
`ExtendedMaterial<StandardMaterial, WindowGlassExtension>` (`src/materials.rs` +
`assets/shaders/window_glass.wgsl`): alpha fades per-fragment from 0.06 point-blank to opaque
past 22 m, and every window got a batched "room shell" box behind it ("Ombreval window rooms",
~890k verts, NotShadowCaster, fade 120–150 m) so near-clear panes show a warm chamber instead
of x-ray. The room material MUST be `unlit` with hand-baked vertex shading (back wall 1.0,
floor 0.78, cheeks 0.58, ceiling 0.35): `AtmosphereEnvironmentMapLight` has no occlusion, so
any lit "interior" surface facing the horizon renders street-bright — a lit dark material can
never read as an unlit room. Tuned dark twice (base 0.055 then 0.13 sRGB) and the user
reported "can't see anything" both times — the legible floor is base ~0.36 sRGB warm with
near-alpha ≤0.06; err bright, judge screenshots harshly. **Critical trap found:** bevy's VisibilityRange GPU crossfade gauges the
ENTITY TRANSLATION (mesh.wgsl passes world_from_local[3]), not the AABB — origin-anchored
batch tiles faded by |camera−origin|, so any band tighter than that was invisible everywhere
and the perf-pass fades silently vanished whole batches at the city edges. Fix in
`spawn_batch`: every tile's vertices are re-centered and the entity sits at its tile center.

**Why:** the user's stated goal is scene density + verticality ("bells in towers", overarching
sections), not bleeding-edge tech.

**How to apply:** respect the two test contracts —
`batched_city_keeps_render_entity_count_bounded` (<1,500 entities → batch, don't spawn) and
`no_walkable_cell_is_solid` (no ground-level colliders on walkable cells; props/posts/stairs are
non-colliding scenery, overhead colliders ≥ 2 m are fine without a re-bake). The drive action
`tp x y z [yaw [pitch]]` takes deterministic screenshots (yaw 0 → -Z, yaw -90 → +X); start
screenshot sessions at `start_office: "high_wick"` with `fake_backend: true` and always restore
the user's config.ron. NOTE: do NOT run plain `cargo fmt` — the workspace is not fmt-clean;
format only the files you touched. Full suite needs `cargo test --workspace` (plain `cargo test`
at the root only runs the root package's 199 tests).
