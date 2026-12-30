---
name: worktree-builds-fill-the-disk
description: "cathedralbevy slunga worktrees must share the main repo's cargo target dir — a fresh in-worktree build fills the disk"
metadata: 
  node_type: memory
  type: project
  originSessionId: 7c3cdd2a-5868-491a-afec-f3c315b17096
  modified: 2026-08-01T07:47:26.954Z
---

A fresh `cargo build`/`test` inside a cathedralbevy slunga worktree writes a new multi-GB `target/` and can fill the disk outright (2026-08-01: the 863 GB root fs hit 0 bytes free mid-build; even Claude Code's own output capture failed with ENOSPC until the worktree `target/` was deleted). The main repo already carries a ~55 GB `/home/ran/src/rust/cathedralbevy/target` with all Bevy dep artifacts.

**Why:** disk headroom on this machine is ~13 GB — one Bevy debug build is bigger than that, and the dep artifacts are content-keyed so they are fully reusable across worktrees.

**How to apply:** in any [[slunga-project]] worktree of this repo, prefix every cargo command with `CARGO_TARGET_DIR=/home/ran/src/rust/cathedralbevy/target` (deps hit the cache; only the local crates rebuild). Also: the Bash tool's cwd persists between calls — run `cargo run` from the worktree root or the game nests a whole `logs/` tree wherever you happen to stand.
