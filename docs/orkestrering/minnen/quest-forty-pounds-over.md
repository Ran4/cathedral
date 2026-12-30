---
name: quest-forty-pounds-over
description: "2026-08-30: quest 02 of systemic_quest_suggestions promoted to spec at features/quest_the_bale_that_gained_forty_pounds/ (SPEC ONLY); the arithmetic-not-a-flag design rule, the 3 general capabilities it would add, and the two cross-cutting gaps it exposed"
metadata:
  type: project
---

`features/quest_the_bale_that_gained_forty_pounds/` — "Forty Pounds Over", SPEC ONLY, written
2026-08-30. README.md (spec), PLAYTHROUGHS.md (10 routes + storyboards), a 4-page
implementation docx/pdf, and two regenerator scripts (`generate_storyboards.py` uses gpt-image-2,
`generate_implementation_summary.py` uses python-docx).

**The design rule that governs it:** *the discrepancy is arithmetic, not a flag.* A sealed lot's
weight is the sum of its real contents; the manifest is a separate written claim; the seal records
what the beam called. There is deliberately no `is_tampered` boolean, so removing the smuggled bolt
genuinely fixes the weight and an improvising player gets a coherent answer instead of a scripted
one. Worth reusing for any future investigation quest.

**Three general (non-quest-gated) capabilities it would add:** `weight_lb` on the item catalog
keyed like `price_sparks`; `crates/cathedral-sim/src/lots.rs` (sealed weighed consignments with an
append-only custody chain); and a public spoken weighing at the Tallage. Suggestions 13/14/16 in the
idea bank all silently assume these.

**Two cross-cutting gaps it exposed** (both bigger than this quest):
- Three quest specs now each propose their own quest-state scaffolding (`KnellQuest`, `DrainQuest`,
  `BaleQuest`). A shared `quest.rs` host is overdue and should be decided before any of them starts.
- `settle_notice` in `notices.rs` settles by returning `taken` or by the wronged party's say-so;
  neither fits "the accused did not do it". A false accusation has no discharge path today.
- (Also the 4th feature to hit "no general credit path outside `round::try_purchase`" — see
  [[chalking-the-walls-spec]].)

**Canon trap:** two shipped characters are called Clemence — Clemence Hobbe (`e5hob`, the weaver
whose bolt it is) and Clemence Crake (`fp6ck`, Renn's mother, who owns the warehouse). Both are
load-bearing. Never render a bare "Clemence".

Related: [[gdd-one-bell-is-not-a-name]], [[law-and-order-status]], [[stone-house-m5]].
