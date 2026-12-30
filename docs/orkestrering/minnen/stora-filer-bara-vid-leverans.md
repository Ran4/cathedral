---
name: stora-filer-bara-vid-leverans
description: "Large LFS assets (.ktx2, .bin) are committed only when delivered, never in WIP commits"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 6a3bc23e-0c9a-4455-af69-0931fafa9cf4
  modified: 2026-12-24T12:21:52.798Z
---

Commit large textures and mesh packs (`.ktx2`, `.bin`, anything in LFS) only when they are to be delivered. WIP commits hold code and scripts as usual.

**Why:** every version in between is uploaded to GitHub when the branch is pushed. Build 36 came to 525 MB that way (orchestrator, 2026-12-24).

**How to apply:** keep the rebuilt file in the working tree while it changes, commit the script, and commit the binary once, with the delivery. See [[figurer-ombyggnad]] and [[staden-ska-klattra]].
