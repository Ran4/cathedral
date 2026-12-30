---
name: spelets-fart-dev-mot-release
description: cathedralbevy frame-time work - which thread is the brake depends on the build; RUST_BACKTRACE=1 makes wgpu capture a stack trace at every lock in a dev build
metadata:
  node_type: memory
  type: project
  originSessionId: 6a3bc23e-0c9a-4455-af69-0931fafa9cf4
  modified: 2026-12-26T07:07:36.166Z
---

Found 2026-12-26 while looking for why a full Hungry Ox "costs 14 ms" (delivery 919, figurer).

- **Every measurement and the provspel are dev builds** (opt-level 1 for own code, debug_assertions on in Bevy and wgpu). There the render thread is the brake (about 9 ms) and the main thread waits. In the one release measurement (332, Wickmarket, 1000 extra) it was the other way: PostUpdate 4.7-4.8 of about 6 ms. The newest session in the main tree on that date had been started from target/release.
- **RUST_BACKTRACE=1 is set in spel.sh and spela.sh**, and wgpu-core's snatch.rs then captures a whole stack trace at every lock when debug_assertions are on. RUST_LIB_BACKTRACE=0 stops that and keeps the trace on a panic. How much it costs had not been measured.
- **Read per frame, not per two-second window:** the 14 ms was the median of disturbed windows; quiet ones were 9.4-9.8.
- Bevy lays out hidden UI nodes every frame; name labels now exist only for who is near (CATHEDRAL_ALL_LABELS=1 brings the old way back).

**Why:** a saving on the thread that waits does not show in the frame time, so a good change can look worthless in the wrong build.
**How to apply:** before optimising, ask which build and which thread; read PostUpdate and the wait separately. See [[mat-farten-fore-develop]], [[stotar-i-matning]] and [[figurer-ombyggnad]].
