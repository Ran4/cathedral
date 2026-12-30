#!/usr/bin/env bash
# integr. Hela provsviten på @REV@, patchar: @PATCHAR@.
# Först cargo test --workspace, sedan cargo test --workspace -- --ignored slow::. Allt i en privat kopia, utan nät.
set -euo pipefail
umask 077
export TMPDIR=/home/ran/tmp/cathedralbevy LC_ALL=C.UTF-8
root=/home/ran/src/rust/cathedralbevy
integr=/home/ran/tmp/cathedralbevy/underlag/evidence/integr
job=@JOBB@
own=@OWN@
work="$integr/bevis/$job"
tree=@TREE@
bas_mal=@MAL@
production="$root/target/debug/cathedralbevy"
unit=/sys/fs/cgroup/system.slice/cathedral-alibi-build.service
grep -Fq '/cathedral-alibi-build.service' /proc/self/cgroup
sources() {
    [[ "$PWD" == "$root" && $(realpath -e "$own") == "$own" && ! -e "$root/logs/capped_verification/STOP" ]]
    [[ $(cat "$unit/cpu.max") =~ ^(40000|800000|1600000)\ 100000$ && $(cat "$unit/cpu.max.burst") == 0 ]]
    cmp "$0" "$own/jobb.sh"
    sha256sum --quiet -c "$own/indata.sha256"
    (cd "$own/trad" && sha256sum --quiet -c "$own/kallor.sha256")
    [[ $(find "$own/trad" -type f | wc -l) == $(wc -l < "$own/kallor.sha256") ]]
}
tillbaka() { [[ ! -e "$own/TILLBAKA" ]] || { echo 'M2_TILLBAKA=ja, jobbet är återkallat'; exit 98; }; }
sources
tillbaka
mkdir "$work"
echo "M2_EVIDENCE=$work"
private=$(mktemp -d "$integr/isolering/@KORT@-XXXXXXXX")
[[ $(realpath -e "$private") == "$private" && $(stat -c %a "$private") == 700 ]]
printf '%s\n' "$private" > "$work/privat-sokvag.txt"
stoppa_barn() {
    local p
    for p in $(ps -eo pid=,ppid= | awk -v rot=$$ '{far[$1] = $2} END {for (p in far) {q = p; while (q in far && q != rot) q = far[q]; if (q == rot && p != rot) print p}}'); do
        kill -TERM "$p" 2>/dev/null || true
    done
}
stage() { printf '%s\t%s\t%s\n' "$(date -u '+%Y-%m-%dT%H:%M:%SZ')" "$1" "$(df -B1 --output=avail "$private" | tail -1 | tr -d ' ')" | tee -a "$work/etapper.tsv"; }
# Huvudträdets program får saknas (borta sedan 2026-12-22). Saknas det före ska det saknas efter: jobbet bygger aldrig där.
product() { if [[ -e "$production" ]]; then sha256sum "$production"; else echo "saknas $production"; fi; if [[ -e "$root/target" ]]; then echo 'target finns'; else echo 'target saknas'; fi; }
nummer() { if [[ -e "$1" ]]; then stat -c '%d:%i' "$1"; else echo "saknas $1"; fi; }
product > "$work/ren-fore.txt"
finish() {
    local rc=$?
    trap - EXIT
    stoppa_barn
    if [[ $rc == 0 && ! -e "$work/klart-utc.txt" ]]; then rc=143; echo 'M2_AVBRUTET jobbet avslutades utifrån'; fi
    ( set -e; sources )
    product | cmp -s - "$work/ren-fore.txt" && echo 'M2_PRODUKT=oförändrad' || echo 'M2_PRODUKT=ändrad under jobbet'
    stage "slut-$rc"
    echo "M2_KALLOR_VERIFIERADE=ja status=$rc"
    exit "$rc"
}
trap finish EXIT
/usr/bin/python3 -I -B "$own/matare.py" "$work" $$ < /dev/null &
stage kopia
# Kopian tar omkring 3 GB utan de stegvisa mellanfilerna, och alla provprogram omkring 8. Minst 20 GB ska vara kvar.
# Orkestratorn 2026-12-25 08:03: 44 får gå ner till 29 GB, för sviten skriver omkring 0,3. Andra byggen har kvar 33.
# Samma dag 09:20: 45 också, om golvet håller. Den får börja först vid 30,5, och matare.py avslutar den vid 29,2.
golv=33285996544; if [[ $job == s44* ]]; then golv=29000000000; elif [[ $job == s45* ]]; then golv=30500000000; elif [[ $job == s46c-hela-sviten ]]; then golv=27500000000; elif [[ $job == s46d-hela-sviten ]]; then golv=26200000000; elif [[ $job == s46* ]]; then golv=29500000000; fi # 46: orkestratorn sänkte golvet till 28, och till 27,3 bara för s46c
[[ $(df -B1 --output=avail "$private" | tail -1 | tr -d ' ') -gt $golv ]]
if [[ @FLYTTA@ == ja ]]; then
    # Svitens egen byggyta byter mapp på samma disk. Inget kopieras. Varje fils storlek och tid prövas mot låset.
    [[ $(realpath -e "$bas_mal") == "$bas_mal" && $(stat -c %d "$bas_mal") == $(stat -c %d "$private") ]]
    mv --no-target-directory "$bas_mal" "$private/mal"
    (cd "$private/mal" && find . -type f -printf '%P\t%s\t%T@\n' | LC_ALL=C sort) | cmp - "$own/mal-bas.tsv"
else
    mkdir -p "$private/mal/debug"
    find "$bas_mal" -mindepth 1 -maxdepth 1 ! -name debug -exec ionice -c3 cp -a -t "$private/mal" {} +
    find "$bas_mal/debug" -mindepth 1 -maxdepth 1 ! -name incremental -exec ionice -c3 cp -a -t "$private/mal/debug" {} +
    (cd "$private/mal" && sha256sum --quiet -c "$own/mal-bas.sha256")
fi
rust=/home/ran/.rustup/toolchains/stable-x86_64-unknown-linux-gnu
expect=$(stat -c '%d:%i' "$private/mal")
[[ $expect != "$(nummer "$root/target")" && $expect != "$(nummer "$bas_mal")" ]]
mkdir "$private/guard"
kor() {
    local steg=$1 kod=0 p l="$private/$1"
    tillbaka
    stage "$steg"
    mkdir "$l" "$l"/{home,tmp,cache,runtime,saves,logs}
    local tradar=${2:-$(/usr/bin/python3 -I -B "$own/kor_prov.py")}
    # Proven bygger var sin stad: 16 trådar tog 23 GB och stoppades (s47c). Högst 8 även på natten, bara kompileringen får 16 (orkestratorn 2026-12-26).
    if [[ $steg != bygg ]] && (( tradar > 8 )); then tradar=8; fi
    # s51 och framåt: 6 provtrådar så länge webbläsaren är öppen (minnesvakten stoppade s50f 2026-12-29 07:14).
    # Användaren sitter vid datorn natten mot 2026-12-27: högst 8 även i bygget (orkestratorn 00:3x), och 6 i proven, för s50b var nere i 3,3 GB ledigt.
    if [[ $job == s50[cg]-* || $job == s51* || $job == s5[2-9]* ]]; then if [[ $steg == bygg ]]; then (( tradar > 8 )) && tradar=8; else (( tradar > 6 )) && tradar=6; fi; fi
    # s52-2-snabba var nere i 4,2 GB ledigt med 6 provtrådar medan användaren satt vid datorn (2026-12-29).
    if [[ $job == s5[2-9]* && $steg != bygg ]] && (( tradar > 5 )); then tradar=5; fi
    echo "M2_TRADAR $steg $tradar"
    printf '%s\n' "$tradar" > "$work/$steg.tradar"
    local box=(bwrap --die-with-parent --unshare-net --unshare-pid --ro-bind / /
        --proc /proc --dev /dev --tmpfs /home --tmpfs /tmp --tmpfs /run/user
        --bind "$l/runtime" /run/user/1000 --ro-bind "$rust" "$rust"
        --ro-bind /home/ran/.cargo/registry /home/ran/.cargo/registry --ro-bind "$own" "$own" --tmpfs "$tree")
    while IFS= read -r -d '' p; do box+=(--ro-bind "$p" "$tree/${p##*/}"); done < <(find "$own/trad" -mindepth 1 -maxdepth 1 -print0)
    box+=(--bind "$l/saves" "$tree/saves" --bind "$l/logs" "$tree/logs" --ro-bind "$own/config.ron" "$tree/config.ron" --remount-ro "$tree"
        --bind "$l" "$l" --bind "$private/guard" "$private/guard" --bind "$private/mal" "$root/target" --chdir "$tree")
    env -i HOME="$l/home" CARGO_HOME=/home/ran/.cargo PATH="$rust/bin:/usr/bin:/bin" LANG=C.UTF-8 TMPDIR="$l/tmp" \
        XDG_CACHE_HOME="$l/cache" XDG_RUNTIME_DIR=/run/user/1000 \
        CARGO_NET_OFFLINE=true CARGO_INCREMENTAL=0 CARGO_TERM_COLOR=never CARGO_BUILD_JOBS="$tradar" CARGO_TARGET_DIR="$root/target" \
        RUSTC_WRAPPER="$own/warm.sh" M2_GUARD="$private/guard" M2_TREE="$tree" M2_EXPECT="$expect" \
        BEVY_ASSET_ROOT="$tree" WINIT_UNIX_BACKEND=x11 WINIT_X11_SCALE_FACTOR=1 DISPLAY=:0 \
        ALSA_CONFIG_PATH=/dev/null PULSE_SERVER="unix:$l/no-audio" CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE=quit \
        RUST_TEST_THREADS="$tradar" RUST_BACKTRACE=1 \
        timeout --kill-after=30 9000 "${box[@]}" /bin/bash "$own/lada.sh" "$steg" > "$work/$steg.log" 2>&1 < /dev/null || kod=$?
    if [[ -f "$private/guard/blocked" ]]; then cat "$private/guard/blocked"; exit 97; fi
    [[ $(cat "$private/guard/namespace-$steg") == "$expect" ]]
    echo "M2_STEG $steg kod=$kod"
    return "$kod"
}
if ! kor bygg; then grep -A12 '^error' "$work/bygg.log" | head -80 || tail -40 "$work/bygg.log"; exit 1; fi
fel=0
# Var allt redan byggt på samma SHA kördes kompilatorn aldrig, och då finns ingen lista (s49a).
[[ -e "$private/guard/compiler.tsv" ]] || : > "$private/guard/compiler.tsv"
# Jobb som heter …-bara-bygg kompilerar spelet och alla prov men kör inga (folks nätbak, 829).
if [[ $job == *-bara-bygg ]]; then cp "$private/guard/compiler.tsv" "$work/kompilator.tsv"; /usr/bin/python3 -I -B "$own/matare.py" --summera "$work" || true; echo "M2_BARA_BYGG $(grep -c '^warning' "$work/bygg.log" || true) varningar"; date -u '+%Y-%m-%dT%H:%M:%SZ' > "$work/klart-utc.txt"; exit 0; fi
# Bilder före och efter, med spelet byggt ur samma träd (bilds leverans 206). FÖRE är ett redan byggt program.
if [[ -s "$own/skript/bottenvaning-bilder.sh" ]]; then
    if ! kor spel; then grep -A12 '^error' "$work/spel.log" | head -80 || tail -40 "$work/spel.log"; exit 1; fi
    mkdir "$work/program"
    mv -- "$private/mal/debug/cathedralbevy" "$work/program/efter"
    fotografera() {
        local namn=$1 program=$2 trad=$3 kod=0
        stage "bilder-$namn"
        GEMENSAMT="$own/skript/natt-gemensamt.sh" bash "$own/skript/bottenvaning-bilder.sh" "$program" "$(sha256sum "$program" | cut -d' ' -f1)" "$trad" "$tree" "$work/bilder-$namn" "$spara" < /dev/null || kod=$?
        echo "M2_BILDER $namn kod=$kod"
        if (( kod )); then fel=1; fi
    }
    # fore.txt: programmet före ändringen, dess källträd och sparningarna, var sin rad. Summorna står i indata.sha256.
    { read -r fore_program; read -r fore_trad; read -r spara; } < "$own/fore.txt"
    fotografera fore "$fore_program" "$fore_trad"
    fotografera efter "$work/program/efter" "$own/trad"
fi
cp "$private/guard/compiler.tsv" "$work/kompilator.tsv"
byggda=$(wc -l < "$work/kompilator.tsv")
# Ett prov som faller körs om i en tråd. Blir det grönt då tål det inte att köras samtidigt (kor_prov.py). Bara de som föll:
# hela steget i en tråd tar tjugo minuter (s38, 2026-12-24). Går de inte att räkna ihop ur loggen körs hela steget.
fallna() { # STEG
    local antal
    antal=$({ grep -oP '^test result: FAILED\. \d+ passed; \K\d+(?= failed)' "$work/$1.log" || true; } | awk '{s+=$1} END {print s+0}')
    { grep -oP '^test \K\S+(?= \.\.\. FAILED$)' "$work/$1.log" || true; } | LC_ALL=C sort > "$private/guard/ensam-$1"
    if [[ $1 == slow ]] && grep -qv 'slow::' "$private/guard/ensam-$1"; then antal=-1; fi
    [[ $antal == $(wc -l < "$private/guard/ensam-$1") && $antal -gt 0 ]] || rm "$private/guard/ensam-$1"
}
# Jobb som heter …-snabba kör bara vardagsproven, för att ägarna ska få fel tidigt. De räknas inte som hela sviten.
steg=(workspace slow); if [[ $job == *-snabba ]]; then steg=(workspace); echo "M2_SNABBA bara cargo test --workspace, inga slow::"; elif [[ $job == *-riktad ]]; then steg=(riktad riktadslow); echo "M2_RIKTAD bara listan i lada.sh"; elif [[ $job == *-simprov ]]; then steg=(sim simmark slow); echo "M2_SIMPROV simuleringen och de långsamma, inte spelets egna"; fi
for s in "${steg[@]}"; do
    if ! kor "$s"; then
        fel=1
        if [[ $job != *-riktad && $(cat "$work/$s.tradar") != 1 ]]; then fallna "$s"; kor "$s-ensam" 1 || true; fi
    fi
done
if [[ $job == s52* && $job != *-snabba && $job != *-riktad ]]; then kor visa 1 || true; fi
# Proven får inte ha byggt om något: då vore det ett annat program än det som bygget lämnade.
[[ $(wc -l < "$private/guard/compiler.tsv") == "$byggda" ]] || { echo 'M2_GRANSKA proven byggde om'; fel=1; }
for s in "${steg[@]}"; do
    echo "M2_LAST $s"
    python3 -I -B "$own/las_prov.py" "$work/$s.log" || fel=1
    if [[ -s "$work/$s-ensam.log" ]]; then
        echo "M2_SAMTIDIGT $s: de fallna proven en gång till i en tråd. Det som är rött ovan men inte här tål inte att köras samtidigt."
        python3 -I -B "$own/las_prov.py" "$work/$s-ensam.log" || true
    fi
done
/usr/bin/python3 -I -B "$own/matare.py" --summera "$work" || fel=1
[[ $(for s in "${steg[@]}"; do du -s --apparent-size -B1 "$private/$s/saves"; done | awk '{s+=$1} END {print s}') -ge 0 ]]
date -u '+%Y-%m-%dT%H:%M:%SZ' > "$work/klart-utc.txt"
exit "$fel"
