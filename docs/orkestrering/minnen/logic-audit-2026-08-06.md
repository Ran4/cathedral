---
name: logic-audit-2026-08-06
description: Codex SOL logic audit (10 findings LE-01..10) all fixed on develop 2026-08-06; the flagged-but-unfixed twins and the no-lib-target test gotcha
metadata: 
  node_type: memory
  type: project
  originSessionId: 1145101e-1f16-461a-9094-d9a25dfc3a45
  modified: 2026-08-06T13:47:40.502Z
---

The 2026-08-06 "Codex SOL" logic audit (docs/logic_errors_codex_sol_2026-08-06/) — 10 findings — was fully fixed 2026-08-06, one commit per finding on develop (ad7bdea..b55c334, LE-05 first per the report's priority). Every fix carries a regression test and passed adversarial review.

Durable leftovers flagged during the work but deliberately NOT fixed (out of scope):

- `route_path_to_point` (crates/cathedral-sim/src/round.rs ~:8228, the *human* path helper) has the same endpoint-only gap LE-02 fixed for dogs: it point-checks only the target, no segment validation — NPCs can in principle cut a corner the dogs no longer can.
- A dog's *leading* stride (position → snapped start node) is likewise unvalidated; benign in practice because dogs only stand where validated segments took them.
- Mark-focus residual: the host measures eye-to-glyph while the sim measures actor-to-anchor, so at exactly the 2 m chalk-reach boundary the two can disagree by centimetres; the sim's refusal is the authoritative fallback.

Gotcha: the `cathedralbevy` package has **no lib target** — `cargo test -p cathedralbevy --lib` fails; use plain `cargo test -p cathedralbevy` or `--bin cathedralbevy`. Related: [[bug-hunt-2026-07-28]], [[rats-feature-status]], [[chalking-the-walls-spec]].
