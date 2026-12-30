---
name: headless-drive-runs
description: "Always run cathedralbevy drive scripts with CATHEDRAL_HEADLESS=1 — the window is never mapped, so screenshots work while the user's desktop is left alone"
metadata: 
  node_type: memory
  type: feedback
  originSessionId: 449ebe39-81ef-4cc8-b4eb-d611ade3435e
  modified: 2026-08-07T20:09:39.902Z
---

Every `CATHEDRAL_DRIVE` / `CATHEDRAL_SHOT` run I start in cathedralbevy must set
**`CATHEDRAL_HEADLESS=1`** (added 2026-08-07, `src/main.rs`). The window is created but
never mapped: it renders on the real GPU, `shot` captures the frame, and nothing appears
on screen, takes the focus, confines the pointer, or makes a sound.

```sh
CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 \
  CATHEDRAL_DRIVE='wait-online; tp 0 40 200 180 -12; sleep 2; shot skyline; quit' cargo run
```

**Why:** the user is working at that desktop while I verify changes; a window popping up
and stealing focus every run is the annoyance that prompted this. Xvfb is NOT installed
and there is no passwordless sudo on this machine, so a virtual X server was never an
option — the unmapped-window route needs no packages, just `DISPLAY` set.

**How to apply:** prefer it always; drop it only when the user asks to watch a run. Three
things that came out of building it, and that a later change could quietly break:

- The cursor stays `grab_mode: Locked` headless *on purpose* — chat (Enter), the
  interaction prompt (E) and the menus all gate on it meaning "gameplay owns the input".
  X refuses to confine the pointer to an unmapped window, so the one
  `Unable to grab cursor: … not viewable` ERROR at startup is the mechanism working.
- Winit's X11 backend reports **raw device motion to unfocused clients**, so `mouse_look`
  ignores motion while the window is hidden; without that the user's real mouse steers the
  headless camera and screenshots face somewhere nobody chose. Guarded by the test
  `a_hidden_window_does_not_let_the_real_mouse_steer_the_camera`.
- Muting drops `AudioPlugin`, which means `init_asset::<AudioSource>()` has to be done by
  hand or the ungated sound-effect loader panics on handle allocation. Expected fallout:
  no `[soundscape] bed in: …` lines and a few "no asset loader matching sounds/*.wav"
  errors. `CATHEDRAL_HEADLESS_AUDIO=1` keeps sound for soundscape work.

Documented at the top of `.claude/rules/CATHEDRAL_DRIVE.md` and in [[cathedralbevy-agents-md]]
territory (`AGENTS.md` → "Agent drive mode").
