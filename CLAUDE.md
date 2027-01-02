# The Cathedral-City of Impossible Light

## In a cloud session

The work is led from a Claude project; start with [docs/orkestrering/README.md](docs/orkestrering/README.md). A cloud
machine has no `cathedral-alibi-build` service, so the next section does not apply there: run `cargo` directly, with
`RUST_TEST_THREADS=3` in 16 GB of memory. It has no graphics card either, so never start the game there. The build needs
the real LFS files; fetch only what you need unless you build, for the account has 10 GiB of downloads a month.

## Builds, tests and game runs: capped CPU

The developer asked for builds to be capped at 40% of the machine by day (8 of its 20
threads) and 80% from 00:00 to 08:30 (16 threads). Run cargo and the
game through the persistent `cathedral-alibi-build` system service
(`scripts/capped_verification/README.md`), not directly. Write a bash job to
`features/implemented/2026-09-04_gpt-6_astra_xhigh_suggestions_for_things_to_make_the_game_more_fun_to_play/implementation/plan/evidence/m0_dev/owner/jobs/<run-name>.sh`
(it runs from the repo root; run names can't be reused), then:

```sh
uv --cache-dir /tmp/cathedral-uv-cache run --no-project --offline python -I -B \
  scripts/capped_verification/worker.py submit --run-name <run-name> \
  --runner features/implemented/2026-09-04_gpt-6_astra_xhigh_suggestions_for_things_to_make_the_game_more_fun_to_play/implementation/plan/evidence/m0_dev/owner/run_capped.py
```

The service reads only the queue of the main checkout, `/home/ran/src/rust/cathedralbevy`. From a git worktree, write
the job and submit it there, and let the job `cd` to your worktree first.

The worker runs one build or test job at a time. A run name that starts with `game-`
(a game run) goes beside it, and `measure-` (a timing) runs alone when no build waits.

Output goes to `logs/capped_verification/claimed/<run-name>/output.log`, and
`result.json` appears there when the job ends. A game run from the worker needs
`DISPLAY=:0 WINIT_UNIX_BACKEND=x11 XDG_RUNTIME_DIR=/run/user/1000 BEVY_ASSET_ROOT=$PWD`
plus `CATHEDRAL_HEADLESS=1`. The times here were measured at the old cap, 40% of one core:
a debug rebuild took tens of minutes and the game ~60 s to show a city frame.

The everyday `cargo test --workspace` skips the seventy or so slowest tests (most of
`pollen_cadence`, the longest `checkpoints` scenarios and a few unit tests, each in
its file's `mod slow`). An acceptance gate runs both. With 8 threads the build takes
about 3 minutes, the everyday tests 3 and the slow ones 2:

```sh
cargo test --workspace
cargo test --workspace -- --ignored slow::
```

Never use `--include-ignored`, or `--ignored` without the `slow::` filter: the
other ignored tests rewrite assets, need a committed tree or a private display, or
call the paid LLM provider. Prefer `--workspace` to `-p <crate>` in jobs, since a different
feature set rebuilds the crate.

## An Alibi in Stone

The [plan](features/implemented/2026-09-04_gpt-6_astra_xhigh_suggestions_for_things_to_make_the_game_more_fun_to_play/implementation/plan/README.md)
has M0–M11 shipped and is complete once the developer has playtested it (M11's acceptance check 1). A first attempt at M1–M6 was removed from history on 2026-10-03; read
[LESSONS_FROM_THE_FIRST_ATTEMPT.md](features/implemented/2026-09-04_gpt-6_astra_xhigh_suggestions_for_things_to_make_the_game_more_fun_to_play/implementation/plan/LESSONS_FROM_THE_FIRST_ATTEMPT.md)
before working on it.

Untracked user paths to leave alone: `docs/codex_gdd/`, `reference/`,
`features/2026-09-18_glm5_3_flash_logic_bugs.md`,
`features/2026_09_14_more_ambient_stuff.md`,
`features/2026_09_19_bugs_found_by_the_jev_survey.md`. Never push unless asked.

---

A first-person, procedural cathedral-city inspired by the monumental engraving in `docs/reference_image.png`.
The scene is assembled entirely in Rust with Bevy 0.19 and uses original generated material artwork for
cathedral limestone, weathered city plaster, half-timber infill, dark fieldstone, terracotta and slate roofs,
and the rose window.

The cathedral opens into a roughly 840 × 700 m fortified medieval city. Most streets pinch and change width
between independently offset façades; each block contains a 4.6 m route that doglegs twice, lateral alleys,
projecting upper floors, covered passages, small courts, and frequent overhead bridges. Those dense quarters
open selectively into five town squares, markets, a canal and bridges, secondary churches and towers, and the
cathedral's ceremonial forecourt. For developer playtesting, "flying" support makes the full skyline
explorable.

There are two cities on that one plan: one that climbs 30 m from the river to the cathedral on terraces, with
retaining walls and stairs, which is the default, and one on level ground (`config.ron: city: "level"`, or
`CATHEDRAL_CITY=level` for one run). A change to the plan, the houses or the colliders must hold in both.
See `features/implemented/vertikalitet.md`.

## Smart actors

NPCs are LLM-driven "smart actors". The authoritative simulation is **`crates/cathedral-sim`**: a pure,
IO-free Rust crate that owns world state, the prompt format, the action parser and the NPC turn scheduler.

See `.claude/rules/SMART_ACTORS.md` for more info.

### Running the sim without Bevy

The whole cast plays out headlessly, which is the fastest way to change the
prompt, the scheduler or an action verb and see what it does:

```sh
cargo run -p cathedral-backends --bin cathedral-headless -- --fake -t 6    # offline, instant
cargo run -p cathedral-backends --bin cathedral-headless -- -t 10 -v       # live provider, full prompts
cargo run -p cathedral-backends --bin cathedral-headless -- --fake -t 6 --stage  # gate idle turns on proximity
cargo run -p cathedral-backends --bin cathedral-headless -- --one-shot FILE  # send one file, print the reply
cargo run -p cathedral-backends --bin cathedral-headless -- --fake --city level -t 6  # the city on level ground
# a whole game night in a few seconds: every major, 8 wards, the ambient roll
cargo run -p cathedral-backends --bin cathedral-headless -- \
    --fake --night-office --start-office waning --seconds-per-day 300 --watch-clock 0.6
# the shipped case for three game days, asserting a coherent city (non-zero exit on a
# fault); --load SLOT continues a game save
cargo run -p cathedral-backends --bin cathedral-headless -- \
    --fake --night-office --cases assets/world/alibi_in_stone.json --start-day 2 --watch-clock 3 --coherence
# what the sim costs a frame, part by part, and its longest polls; with --trace-work in place of
# --frame-rate, hashes that are the same before and after a change that nobody is to notice
cargo run --release -p cathedral-backends --bin cathedral-headless -- \
    --fake --extra-ambient 1000 --watch-clock 0.007 --frame-rate 116
```

stdout is the transcript, the final world state and the run cost in USD;
diagnostics (and, with `-v`, the prompts and raw replies) go to stderr.

## Agent drive mode

To verify a change in a running game, see .claude/rules/CATHEDRAL_DRIVE.md (do NOT use xdotool/XTEST (winit
never sees synthetic core events).

Run those scripts with **`CATHEDRAL_HEADLESS=1`**: the window is created but never mapped, so the game renders
and screenshots exactly as usual while nothing appears on screen, takes the focus, grabs the pointer or makes
a sound. Somebody is usually working at that desktop.

```sh
CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 \
  CATHEDRAL_DRIVE='wait-online; tp 0 40 200 180 -12; sleep 2; shot skyline; quit' cargo run
```

## Lore

Extensive lore, in markdown format (as well as inspiration images generated by
scripts/generate_lore_inspiration_images.py) is found at `lore/`.

Note: most of the things that is part of the lore isn't part of the game in any way!

## Backlog

Found in `features/`, see features/AGENTS.md

----------

## Session logs

Every game start creates a session directory (the counter lives in `cathedral_meta.json`) and repoints the
`logs/latest_session` symlink at it — that's usually what I'll talk about:

```
logs/
    latest_session -> session_35_2026-07-13_10_12_02
    session_35_2026-07-13_10_12_02/        # session 35, started 2026-07-13 10:12:02
        logs.jsonl                         # structured logs, one JSON object per line:
                                           #   game (source "rust"), actor-engine diagnostics
                                           #   ("engine"), speech-worker stderr ("stt"/"tts"),
                                           #   drive evidence lines ("drive")
        screenshots/
            cathedral_screenshot_2026-07-13_10_14_31__00.png   # __nn counts up within a second
            <name>.png                     # named drive-mode `shot` captures
        prompts/                           # every LLM exchange, written by the engine's host
            2026-07-13_10_12_45__00__k0fb1__Ilse_prompt.md     # Prompt / Answer / Meta sections
            2026-07-13_10_12_45__00__k0fb1__Ilse_prompt.json   # same data: {prompt, answer, meta}
```

If I refer to screenshots, F5 captures are the timestamped files in
`logs/latest_session/screenshots/`.

See `.claude/rules/LOGS_FOLDER.md` for more info.
