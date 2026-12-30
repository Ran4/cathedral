---
name: capped-worker-gotchas
description: "The 40%-cap build worker (scripts/capped_verification) breaks on deleted Astra evidence; how it was unstuck 2026-10-04, restart rules, and real build/test timings under the cap"
metadata:
  node_type: memory
  type: reference
  originSessionId: c7d8fb2b-a7bc-4a7e-8b10-4caca22597a7
  modified: 2026-12-24T14:42:24.724Z
---

The `cathedral-alibi-build` worker (CLAUDE.md header) is Astra-built and brittle:

- 2026-10-07 (8a5d19e): `identities()` no longer hashes `component_input_sources.py`, and
  `RUNNER_PATTERN` accepts any repo-relative `<dirs>/owner/run_capped.py` (not tied to the
  plan folder). Worker restarted with `control.py restart` (idle queue), hash `c045ce89…`.
  Editing worker.py changes its hash → a running worker refuses jobs until restarted;
  editing test_*.py or README does not.
- Job scripts: don't run `python3 -I -m unittest` (isolation drops cwd from sys.path).
- `claim_next()` re-validates EVERY dir in `logs/capped_verification/claimed/` before
  taking work. An Astra-era abort (`cpu40-admission-retirement-20261001-02`) pointed at
  deleted evidence, so the worker exited 2 (REFUSED) — and `RestartPreventExitStatus=2`
  means systemd never restarts it. Fix used: move the bad claim to
  `logs/capped_verification/archived_claims/`, then
  `uv … python -I -B scripts/capped_verification/control.py start` (no sudo).
- `control.py start` requires an idle queue: move pending jobs to `withdrawn/` first and
  resubmit under a NEW run name (names are never reusable).
- If a submit "succeeds" but nothing runs, check
  `journalctl -u cathedral-alibi-build.service -n 5 -o cat` for REFUSED.

Timings under the cap (2026-10-04, warm deps):
- full `cargo test -p cathedral-sim -p cathedral-backends` takes 19–32 min (pollen_cadence ~14 of it);
- a game-crate test or build compile takes 5–30 min;
- the game reaches a city frame in about 60 s.

Disk: `target/` was 157 GB with the disk at 98%. `target/debug/incremental` (64 GB, all
dead Astra forks/test targets) was removed 2026-10-04; the ~39 GB of stale `cathedral*`
artifacts in `target/debug/deps` were left in place. Related: [[worktree-builds-fill-the-disk]], [[alibi-in-stone-reset]].

**2026-12-17 additions:**
- Never run `--list` (or anything) on an executable in `target/debug/deps` without checking
  it is a *test* binary: `cathedralbevy-<hash>` without the test harness is the game itself —
  it starts, panics, and still creates a `logs/session_N` dir and repoints `latest_session`.
- Drive runs that `save <slot>` leave slots in `saves/`, and every slot shows in the Esc
  menu's list — 246 leftover M7/M8 slots once buried the settings. Delete a run's slots when
  it ends (`trap 'rm -f saves/<prefix>*.save' EXIT`).

**2026-12-24:** since the two queues (worker `900ff98b`), a waiting `measure-` job goes BEFORE every
waiting `game-` job as soon as no build waits, and holds the game queue while it runs (measured: a
ten-run timing delayed urgent pictures by ~20 min). Submit `measure-` only when the game queue is empty.

**2026-12-24, 15:35:** never `cd` into `logs/capped_verification/pending` (or let a command end there). The
Claude Code sandbox leaves an empty `.claude/.cc-writes` in whatever directory a sandboxed command stands in, and the worker refuses
any pending entry that is not a job (`Invalid pending queue entry`): the build lane fails at once and
the service exits 2 when the other lane's job ends. Use full paths and `ls -la` to look at the queue.
