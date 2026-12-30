#!/bin/bash
# Körs i den privata namnrymden: bygg | workspace | slow. Bara den privata byggytan syns, inte huvudträdets.
set -euo pipefail
umask 077
[[ "$PWD" == "$M2_TREE" && "$(stat -c '%d:%i' "$CARGO_TARGET_DIR")" == "$M2_EXPECT" ]]
[[ ! -e "$CARGO_TARGET_DIR/../.git" && ! -e "$CARGO_TARGET_DIR/../src" && ! -e "$CARGO_TARGET_DIR/../saves" && ! -e "$M2_TREE/.git" ]]
[[ "$CARGO_TARGET_DIR" == /home/ran/src/rust/cathedralbevy/target && -x "$RUSTC_WRAPPER" && -d "$M2_GUARD" ]]
[[ $(grep -c : /proc/net/dev) == 1 ]]
printf '%s\n' "$M2_EXPECT" > "$M2_GUARD/namespace-$1"
# De prov som föll, ett namn per rad (helprov_jobb.sh). Saknas filen körs hela steget.
namn=()
if [[ $1 == *-ensam && -s "$M2_GUARD/ensam-${1%-ensam}" ]]; then
    mapfile -t namn < "$M2_GUARD/ensam-${1%-ensam}"
    if [[ $1 == slow-ensam ]]; then exec cargo test --workspace --offline --locked --no-fail-fast -- --ignored --exact "${namn[@]}"; fi
    exec cargo test --workspace --offline --locked --no-fail-fast -- --exact "${namn[@]}"
fi
case "$1" in
    bygg) exec cargo test --workspace --offline --locked --no-run ;;
    spel) exec cargo build --offline --locked -p cathedralbevy --bin cathedralbevy ;;
    workspace | workspace-ensam) exec cargo test --workspace --offline --locked --no-fail-fast ;;
    # Utskriften från namngivna långsamma prov, också när de är gröna (folk, 1100).
    visa) exec cargo test --workspace --offline --locked --no-fail-fast -- --ignored --exact slow::a_reopened_correction_recalls_by_mouth_while_a_distant_guard_acts_on_the_old_order slow::nobody_stands_in_anybody_all_day --show-output ;;
    # Riktade prov med utskrift, i samma byggyta som sviten (--workspace, annars byggs lådan om). Folks lista i 1100.
    riktad) exec cargo test --workspace --offline --locked --no-fail-fast -- city::wall_stone city::gates city::gate_fires city::wall_ground batched_city_keeps_render_entity_count_bounded wall_openings_interrupt_the_curtain a_light_to_the_yard_does_not_count_over_the_cut --show-output ;;
    # Simuleringens prov utan spelets egna (…-simprov, orkestratorn 2026-12-29 13:28): spelets moduler hoppas över, simuleringens egna "city" tas i simmark.
    sim) exec cargo test --workspace --offline --locked --no-fail-fast -- --skip city:: --skip weather:: --skip materials:: --skip opening:: --skip figures:: ;;
    simmark) exec cargo test --workspace --offline --locked --no-fail-fast -- street_surface ;;
    # Inga långsamma i den här omgången: filtret träffar inget prov.
    riktadslow) exec cargo test --workspace --offline --locked --no-fail-fast -- --ignored inga_langsamma_i_riktad ;;
    slow | slow-ensam) exec cargo test --workspace --offline --locked --no-fail-fast -- --ignored slow:: ;;
esac
exit 64
