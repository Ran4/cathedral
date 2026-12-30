---
name: alibi-in-stone-reset
description: "2026-10-03 the GPT-6 Astra \"An Alibi in Stone\" M1–M6 attempt (~140k lines, forked tokio/bevy_ecs, save/load never on) was nuked from history at the user's request; restart from M0"
metadata:
  node_type: memory
  type: project
  originSessionId: b7d3f3ef-5c72-475c-b2fe-1209ebb86884
  modified: 2026-12-17T20:18:53.265Z
---

On 2026-10-03 the user had the whole first implementation attempt of the
An Alibi in Stone plan (M1–M6 by GPT-6 Astra, 2026-09-07 → 10-02, 64 commits)
removed from local and GitHub history. `develop` restarts at the M0 commit
`36b1443`, plus a re-added capped-worker commit and a lessons doc
(`features/2026-09-04_gpt-6_astra…/implementation/plan/LESSONS_FROM_THE_FIRST_ATTEMPT.md`).
A backup bundle may exist at `~/cathedralbevy-astra-backup-2026-10-03.bundle`.

**Why:** reviews found ~12k lines of M1 with ~300 worth keeping, M2 ~10× too big,
and a self-invented 1 GiB memory-proof regime (from `RUNTIME_BUDGETS.md`, not from
the user) that led to forking tokio/hyper/reqwest/serde_json/bevy_ecs/bevy_render.
User's reaction to the forks: "What the flying fuck?"; to the whole thing: "dumb as fuck".

**How to apply:** user decisions live in `DECISIONS.md` (D05 never pause, D06 full
save/load); everything else in that plan is Astra's and open to challenge. Prefer the
smallest design (derive(Serialize), ordinary errors), never fork dependencies, no
verification ceremony or evidence dumps, no status logs in CLAUDE.md. Builds go
through the user-requested 40%-of-one-core capped worker (see CLAUDE.md header).
Related: [[headless-drive-runs]], [[worktree-builds-fill-the-disk]], [[capped-worker-gotchas]].

**2026-10-04 restart:**
- `PLAN_REVIEW.md` in the plan dir trims M0–M19 to R1–R11. The new order and 13 questions (Q1–Q13) are
  awaiting the user's answers.
- M0 is closed.
- M1, now "baseline fixes" (office cursors on the calendar, seize prices its route first, 1 MiB LLM
  body cap, D05 overlay test), is committed as `eeeabd1`.
- M2, now "sim checkpoints + boot-from-save" (serde on the real types, `Engine::checkpoint`/`restore`,
  lockstep tests in `crates/cathedral-backends/tests/checkpoints.rs`, F6 quicksave, `CATHEDRAL_LOAD=<slot>`,
  drive `save <slot>`), is done.
- M2 is committed as `e5866f5`.
- 2026-10-07: the user accepted the whole review ("I'm okay with the suggestions"). It is recorded as
  D08 in DECISIONS.md, adopting R1–R11, proposed changes 1–8, and every default answer to Q1–Q13
  (Q5 means R3 is an in-process load).
- 2026-10-07: changes 1–8 applied (8a5d19e). The plan now has M0–M11 = R1–R11, old M3–M19 in plan/archive/.
- 2026-10-07: R3 / M3 load during play is committed (7a1441a). It covers F9, drive `load <slot>` and the Esc slot list.
  Each engine gets a fresh cognition channel, and STT/TTS work is generation-tagged.
  Queued old-world commands are dropped at the swap.
  Prod was ~1.1k lines against the 300–600 estimate; the speech tagging was the unforeseen part.
- Gotcha: checkpoint.rs's `Fnv` multiplier is 0x10000000001B3, not the FNV prime. It is kept on purpose,
  because changing it refuses every existing slot.
- Next: M4 (accounts, inquiries and findings, the first playable dev case).

**2026-11-10: "ok, finish it. ultracode" — the user asked for M4–M11 to be finished by directed subagents.**
- The user's instructions for this run: the main session only directs (subagents do the work); "Phoenix
  strategy": past ~600k context tokens, start a new `claude --permission-mode auto` session in a new tmux
  window (tmux session `2`, cwd the repo) with a handoff prompt that repeats these instructions (including
  the word ultracode), confirm it is running, then kill the old session. Do it between milestones: a
  running workflow cannot be resumed from another session.
- Context size is measurable: the last `"usage"` record in
  `~/.claude/projects/-home-ran-src-rust-cathedralbevy/<session-id>.jsonl` (input + cache_creation + cache_read).
- One generic workflow script runs one milestone (scouts → 3 designs + critics → sequential slices with
  `wip(Mn sK)` commits → 7 review lenses + acceptance runner → fixer loop → finalizer squashes to one
  commit). It lives at
  `~/.claude/projects/-home-ran-src-rust-cathedralbevy/3d77ca27-bd5e-4073-82dc-69499958d765/workflows/scripts/alibi-milestone-wf_f3ea71fd-9f1.js`;
  run it with `Workflow({scriptPath, args: {m, file, title, next, base, directorNotes}})`, `base` = the
  previous milestone's commit. It returns `status: done | needs-director | stuck`.
- Commits: one per milestone on `develop`, never pushed (my reading of "finish it" plus the M1–M3 precedent).
- `target/debug` was deleted 2026-10-11, so the first capped build was a cold one (hours).
- Human-only checks the agents cannot do, to list for the user at the end: voice input, M8 check 7
  (developer tries to beat the detour), M9 check 6 and M11 check 1 (developer playtests). M9 is D01's
  review point; the user chose to carry on to M10/M11 regardless.
- Progress: M4 workflow launched 2026-11-10 (base `7a1441a`).
- 2026-11-11: that run returned `stuck` at slice s6 — "You've reached your Fable limit" after ~7M tokens / 25 agents
  in 9 h. s1–s5 were committed as `wip(M4 sN)`; s6 sat uncommitted (its last job had in fact passed).
- 2026-11-23: the user came back with only "Keep working on the feature you were working on." (no "ultracode"
  keyword in that session). I treated the 2026-11-10 opt-in as still covering this job (my reading) and resumed M4
  as run `wf_62fb6d4e-116` in session `356515f4-10eb-492d-bbd3-9997fb8dc928`.
- How a dead run is resumed from another session: `<old-session>/subagents/workflows/<run>/journal.jsonl` holds every
  agent's full result. A generator embeds acceptance + design + slices + finished handoffs as a `const R` and makes
  Plan/Understand/Design no-ops. The generator and script are in that session's scratchpad (may be gone after a
  reboot); a run's full script text is also kept in `<session>/workflows/wf_<run>.json` under `script`.
- Script changes made 2026-11-23 to fit the usage limit: review findings get ONE verifier agent per lens (was a
  trace/refute pair + tie-breaker per finding, ~100+ agents a round); a reviewer that dies twice is reported as an
  unreviewed lens instead of counting as "no findings".
- 2026-11-23 → 25: s6 committed (`a62b3f1`); the weekly limit hit again during s7 (after only ~0.5M tokens here —
  the weekly pool is shared with the user's other sessions) and reset 2026-11-25 14:00. The user ran
  `/rate-limit-options` → "continue automatically", and the same run was relaunched with `resumeFromRunId`
  (same-session resume works: finished agents replay from cache if their prompt is byte-identical, so put new
  per-slice notes in a separate const, not in `directorNotes`).
- 2026-11-25: s7 (`878f01b`) and fix round 1 (`8310915`) landed; round 1 acceptance 8/8, suite green. The Fable
  weekly limit then killed round 2 (resets 2026-12-02). The user switched the session to Opus 5.5 and said "keep
  going"; round 2 restarted as run `wf_82baffa7-b4e` from `make_round2_script.py` (embeds round 1's seen keys,
  lastAccept, fixBase, deferred, fixLog — so a model switch never forces a replay). Squash trailer now Opus 5.5.
- 2026-11-26: **M4 shipped as `8f7aa67`** (rounds 2–4, then a closing fixer + independent checker + finalizer run
  `make_close_script.py`: the review loop's MAX_ROUNDS=4 ended `needs-director` on one low finding, so a small
  fix→check→finalize workflow closed it). Owed to the user: an on-screen look at M4's dated account rows and
  reworded caption once the GPU works (NVIDIA userspace 580 vs kernel module 535 since 2026-11-24; needs a reboot).
- M5 launched 2026-11-26 as run `wf_91093a36-d8a` with the generic `alibi-milestone-v2.js` (base `8f7aa67`).
- M5 run: 6 slices + 4 review rounds in ~18 h, 65 agents, ~14.6M subagent tokens; ended `needs-director` on one
  medium test-weakness finding, like M4. Closing pattern is now generic: `make_close.py <config.json> <out.js>`
  (config picks verified findings by label/index + deferred ones by title prefix) → fixer, independent checker,
  finalizer. M5 close launched 2026-11-26 as run `wf_dc87d9c1-c27`.
- 2026-11-26: **M5 shipped as `c4ba691`** (saves now format 3). The closer declined to make pocketed keys open locks
  because the user's own `features/keys_and_locked_places.md` says a pocketed key must be retrieved first — user
  design docs outrank director instructions. Mutation-test gotcha: restoring a file with `cp -p` keeps its old mtime,
  so cargo keeps the mutant-built artifacts "fresh"; `touch` the file. M6 launched as run `wf_64c6d1ee-00a`.
- 2026-11-27: M6's fix r1 died on "weekly limit · out of usage credits", leaving a half-done fix uncommitted.
  2026-12-02 the user ("fuck... can you see what up? you have more credits btw") — resumed the same run with
  `resumeFromRunId` (39 cached agents replayed, only the fixer re-ran; fixer prompt now always says "continue any
  uncommitted work in the tree").
- Git divergence found 2026-12-02: origin/develop was pushed from this machine (not by me) on 2026-11-23 20:50 and
  11-25 22:55 while M4 was still `wip(M4 …)` commits; the finalizer's `reset --soft` squash then rewrote them locally,
  so local and origin diverged (local ahead 9 / behind 8; origin's content is all inside 8f7aa67). Asked the user
  about a `--force-with-lease` push and about whether to stop squashing milestones.
- 2026-12-02 user: "feel free to push, and keep on going." Force-pushed develop (8310915 → f735840; needs
  `allowed_domains` github.com AND lfs.github.com because of the LFS pre-push hook). My reading: during this Alibi
  run, pushing develop (with `--force-with-lease=develop:<old origin sha>` after a milestone squash) is fine.
- 2026-12-03 01:18: **M6 shipped as `c11a673`** (saves format 4) and force-pushed; origin/develop == local. Stopped
  there for the user's reboot; M7 not started. Deferred into later plan files by M6's fixer: the stand-in
  demonstration → M8, entry grants + revocation → M10.
- 2026-12-02 user: "tell me when [M6 finishes], then stop there, so I can reboot." So: after M6's squash, push,
  and do NOT start M7. After the reboot (GPU back), the owed on-screen work is the headless drive scripts in the
  capped worker's jobs dir: M4's recheck of dated account rows + "looking your way" caption, `claude-m5-accept-a/-b`,
  `claude-m6-accept-a/-b/-c`; then M7 with `alibi-milestone-v2.js` (scratchpad; if gone after reboot, regenerate
  from the run JSON under `<session>/workflows/wf_*.json` → `script`).
- 2026-12-09 (session `bc0865a3-92a8-4c50-b6fd-330c49043a19`, Opus 5.5): user rebooted, said "OK, the build we were
  at, continue it." GPU works (driver 580 both sides; `nvidia-smi` needs the sandbox off to see the device). The
  reboot cleared /tmp, so `alibi-milestone-v2.js` and `alibi-m6-close.js` were regenerated from the run JSONs into
  `/tmp/claude-1000/s/046440939833/scratchpad/`. The M4 recheck had never been written as a script, only described.
  One background agent was sent to write/repair and run all six owed drive checks in one capped job; M7 waits for it
  because the drive job builds the working tree that M7's slices edit.
- 2026-12-09 user: "feel free to fan out sessions etc as needed ultracode" — fresh opt-in. M7 launched at once as run
  `wf_3a77041f-fbe` (base `c11a673`; directorNotes drafted in the scratchpad `m7-director-notes.md`) beside the drive
  agent, which was told to snapshot the binary as `target/debug/cathedralbevy-c11a673-verify` and never rebuild once
  HEAD moves. M4–M6 bugs the drive checks find get their own small fix workflow after M7, not M7's slices.
- 2026-12-09 20:00: **all six owed on-screen checks PASS** on c11a673 (jobs `claude-verify-a/-b-20261209-01`,
  sessions 853–862). No product bug. Queued for the post-M7 fix run: refusal toasts show the error code
  ("invalid_action: no key you hold fits…", `src/smart_actors/mod.rs:~2011`, test only checks `ends_with`).
  Drive lessons: headless first shot is black (warm up); after any overlay U/H/O/L/Enter are dead (grab_mode).
- 2026-12-11: M7 run ended `needs-director` after 4 rounds (68 agents, 17.5M tokens, ~34 h): s1–s7 + fix r1–r3 as
  wip commits (HEAD 47611b8), acceptance 6/6, suite 2021 green, but 6 confirmed findings left — the hearsay rule had
  been re-fixed every round and r3 regressed it. Close launched as run `wf_994c9d8f-576` with a NEW pattern
  `alibi-m7-close.js` (generator `make_m7_close_js.py`, both in the scratchpad): two read-only rule analysts
  (documents-first / code-first) + a judge settle ONE rule and case matrix → fixer implements it as tests → checker
  and an on-screen re-run of checks 1/2/6 in parallel → one more fix+gate if needed → finalizer (told to shrink the
  plan README's status line, which had grown into a status log). The fixer also gets the "invalid_action:" toast fix.
- 2026-12-11: user asked to shrink target/ (49 → 36 GB by removing pre-M7 workspace units, stale incremental caches,
  the -verify copies, release's 10-24 workspace units; kept release third-party deps). **User approved: between M7's
  squash+push and M8's launch**, add `debug = false` to `[profile.dev.package."*"]` (it has opt-level = 3) and
  `debug = "line-tables-only"` to `[profile.dev]` (opt-level = 1) in the root Cargo.toml, commit it on its own,
  `rm -rf target/debug` with no job running (new profile = new hashes, so old artifacts would only be garbage), then
  one capped warm-up job (`cargo build` + `cargo test --workspace --no-run`, hours) before launching M8. Report the
  new target size.
- 2026-12-11: **M7 shipped as `a912b2a`** (saves format 5; the close run settled one hearsay rule with a 30-case
  matrix; 2056 tests green). origin/develop had again been pushed from this machine at a wip commit (`7f4fbe7`,
  12-10 22:21, not by me); force-pushed over it with lease. Profile change committed as `82a6efd` and pushed;
  target/debug wiped (disk 49 → 84 GB free); warm-up job `claude-debuginfo-warmup-20261211-01` running. Owed to the
  user: the target size when it ends.
- 2026-12-11: M8 launched as run `wf_06cad6b0-1fb`, base **`82a6efd`** (the squash must not swallow the profile
  commit), with `alibi-milestone-v3.js` = v2 plus an automatic Close phase (what the 4-round loop leaves gets a fixer,
  an independent checker and a gate re-run, at most twice; M4–M7 all needed that by hand). Use v3 for M9–M11; if /tmp
  is cleared, take it from `<session>/workflows/wf_06cad6b0-1fb.json` → `script`. (Bash cannot write under
  ~/.claude/projects in the sandbox; the Edit tool can.) Left by M7 for later: M9 must know a full finding refused
  by a full ward never gives its order; M10 gets the one-use favour and cast-to-cast agreements.
- 2026-12-12: **M8 shipped as `d38d015`** (70 agents, 18.3M tokens, ~30 h; 6 fix rounds incl. the new auto-close;
  saves format 6; 2095 tests). origin had again been pushed at a wip commit (`4c2a708`, 12-11 22:50) — force-pushed
  over with lease; this happens every milestone, so it is someone's routine push, not a problem. target/ is now
  15 GB (game binary 307 MB, was 2.1 GB). Owed to the user: M8 check 7 (`tp -193.5 1.1 44.3 35; key Quote`, beat
  33.4 s from a lift start, e.g. 10:18, without the service door) and an uncapped perf look.
- 2026-12-12: M9 launched as run `wf_49a9b942-72c` (v3, base `d38d015`). Beside it, one agent investigates M8's GPU
  rise (passes 13.3–13.8 → 16.1–16.6 ms for +0.4 % vertices) from logs and ≤3 perf jobs with the saved binary
  `target/debug/cathedralbevy-d38d015-perf` (delete it afterwards); it reports, M9 is not touched. M9 check 6 is the
  developer's play-through (D01 review point); the user chose earlier to carry on to M10/M11 regardless.
- 2026-12-12 perf finding: **no M8 GPU regression** — under the 40% CPU cap the game renders 5–7 fps, so the RTX 4070
  parks in P5/P8 and `elapsed_gpu` swings ~4× with the clock (same binary 3.1–13 ms); every pass scaled together, and
  the pipeline counters show +0.4 % vertices, −4 % fragments. Bevy 0.19 does not time shadow passes at all. Owed:
  after M9's squash, correct M8's status sentence ("GPU work +0.4 % vertices, −4 % fragments; elapsed_gpu not
  comparable under the cap"), as its own small commit (not mid-run: a tracked edit would stop M9's finalizer). For
  M11's perf work: compare `perf_summary.json` pipeline counters, log `nvidia-smi --query-gpu=pstate,clocks.gr,clocks.mem
  -lms 500` beside each run, or fix clocks (`nvidia-smi -lgc/-lmc` needs root → the user). Evidence:
  logs/claude-perf-m8gpu-20261212-01/ (git-ignored).
- 2026-12-14: **M9 shipped as `910f6c6`** (70 agents, 18.7M tokens, ~29 h; saves format 7; 2149 tests; the case is
  ON by default; to play: `cargo run`, Tallage toll-house, Mott at his bench, Odo at the counter, journal Case tab).
  Its finalizer refused to edit CLAUDE.md / .claude/rules (agents treat instruction files as off-limits), so I made
  those edits myself in docs commit `e0f78f8` (plan sentence, CATHEDRAL_DRIVE's "fresh city has the shipped case",
  and M8's GPU sentence corrected). Pushed (origin was not pushed mid-run this time). From M10 on, directorNotes tell
  agents to return instruction-file edits in their report and the director applies them after the squash.
- 2026-12-14: M10 launched as run `wf_cdaa73db-297` (v3, base `e0f78f8`). Owed to the user after M9: check 6 (their
  play-through) and a live-LLM look.
- **2026-12-15 16:40 HANDOFF (user near the usage cap, switching accounts).** M10 state: slices s1–s7 and fix r1–r3
  committed as `wip(M10 …)` (HEAD `564dc34`, tree clean); review round 4's reviewers and verifiers are done; only
  `accept r4` (agent abc16bdac10355051) is running, waiting on capped job `claude-m10-acceptance-20261215-06` (the
  worker runs it regardless of Claude). Next in the script: round 4 has no fixer, so whatever r4 confirms goes to the
  automatic Close phase, then Finalize (squash onto `e0f78f8`). **To resume in this same session** after `/login`:
  `Workflow({scriptPath: '/tmp/claude-1000/s/046440939833/scratchpad/alibi-milestone-v3.js', resumeFromRunId:
  'wf_cdaa73db-297', args: <the exact args>})` — args must be byte-identical or every agent re-runs; exact copy in
  `scratchpad/m10-workflow-input.json`, backed up with the script in `target/m10-workflow-input.json.bak` and
  `target/alibi-milestone-v3.js.bak` (survive a reboot). From a NEW session a run cannot be resumed: build a
  continuation script from `<session bc0865a3>/subagents/workflows/wf_cdaa73db-297/journal.jsonl` (every finished
  agent's result) as was done for M4. After M10: push (check origin first), apply the instruction-file edits its
  finalizer lists in `problems`, then M11 with v3 (base = M10's commit or the docs commit after it).
- 2026-12-15: the account switch (`/login` in this same session) did not disturb the running workflow. **M10 shipped
  as `83a093f`** (saves format 8, 2203 tests, playthroughs 3/4/6/7/8/9 as route tests); its finalizer's seven
  instruction-file edits applied in docs commit `9019eb1`; pushed (fast-forward).
- 2026-12-15: **M11 launched** as run `wf_55e92147-22d` (v3, base `9019eb1`); exact input backed up in
  `target/m11-workflow-input.json.bak`. Told: fix the known playtest wording (favour ACCEPTED, brokered pill,
  repeated hush terms, seal wording, H after withdrawal, 300-char toast, TTS "code:" toast, court stair shelter);
  perf A/B against 36b1443 both under the cap (git archive into target/baseline-src, shared target dir with the
  current profile as --config), pipeline counters not pass times; do NOT move the feature folder (the worker's
  runner and all job scripts live in it) — the director does the `git mv` to features/implemented/ after the squash,
  then fixes CLAUDE.md's paths (header submit command + plan links) and checks the worker still accepts jobs
  (completed claims don't re-validate runner paths; aborted ones would — there were none on 2026-12-15).
- 2026-12-16: **M11 shipped as `ccab46a`** — ALL milestones M0–M11 built (2208 tests). Director commit `a47…`/HEAD
  "An Alibi in Stone is implemented: move the plan to features/implemented" = the `git mv` of the whole folder (the
  worker runner + 264 job scripts moved with it; a test job `claude-move-check-20261216-01` passed on the new
  runner path) + CLAUDE.md/scripts README/plan-link path fixes + M11's instruction-file edits. **The plan now lives at
  `features/implemented/2026-09-04_gpt-6…/implementation/plan/`; job scripts and --runner use that path.**
  NOT pushed: origin was again at an M11 wip commit (`c5ad083`, pushed 12-15 22:14, contained in M11's history),
  and this time the auto-mode classifier denied the force-push → asked the user.
- 2026-12-16: user approved splitting slow tests ("#[ignore] on everyday runs, full suite only at the acceptance
  gate"). Measured: pollen_cadence 998 s (15 tests) + checkpoints 929 s (62) = 84 % of a 38-min suite. An agent is
  doing it (marker + name filter so the 9 manual #[ignore] tests — export_collision_footprints rewrites assets,
  knowledge_provider_probe costs money — never run at the gate; never `--include-ignored`); it returns a CLAUDE.md
  note for me to add.
- 2026-12-16: slow tests split (`1ea569a`) + CLAUDE.md note (`2154c29`): everyday `cargo test --workspace` 548 s
  (2,173 passed, 44 ignored = 35 slow + 9 manual); gate adds `cargo test --workspace -- --ignored slow::` (exactly the
  35, 1,888 s). Wrappers in each file's `mod slow` call the original fns (names unchanged).
- 2026-12-17: user said "ok kör på" → force-pushed with lease; origin/develop == local == `2154c29`. The Alibi
  build is DONE; nothing is running. Only the user's human checks remain (below).
- Still owed to the user: M8 check 7, M9 check 6, M11 check 1 (playtests, guide in M11's file), voice input, a
  live-LLM look, optionally an uncapped perf look.
- Both dead implementers died minutes before their capped job finished green; check
  `logs/capped_verification/claimed/<run>/result.json` before assuming a dead slice needs rebuilding.
- Sandbox gotchas (the 2026-11-23 session ran sandboxed): `/tmp/cathedral-uv-cache` is read-only there, so submit
  jobs with `uv --cache-dir "$TMPDIR/uv-cache" …`; tmux is unreachable from inside the sandbox, so the Phoenix
  handoff's tmux commands need the sandbox off.
