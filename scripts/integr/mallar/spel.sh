#!/usr/bin/env bash
# Det riktiga spelet, dolt, ljudlöst, nätlöst och med egna tomma datamappar. Bara inne i tjänsten.
#   spel.sh BINÄR SHA256 KÄLLTRÄD TRÄDPLATS UTMAPP STAD DRIVE [NAMN=VÄRDE,...]
# SPEL_GRANS=6600 ger spelet längre tid än 1800 s.
# RUST_LIB_BACKTRACE=0: wgpu sparar annars en stackspårning vid varje lås i ett utvecklingsbygge (figurer, 919). En krasch visar ändå sin spårning.
# RUST_LIB_BACKTRACE=1 som NAMN=VÄRDE ger det som förut, för jämförelse.
# STAD kan vara "ingen": då nämns ingen stad, varken i miljön eller i config.ron, och spelet får sitt eget förval.
# SPEL_SPARNING=FIL lägger en kopia av filen som slot quick (i den stadens mapp) i körningens egen låda.
# SPEL_CACHE=MAPP tar med grafikkortets cache från en tidigare körning, som när någon startar spelet en andra gång.
# SPEL_CACHE_I_MINNET=1 håller grafikkortets cache i minnet i stället för i UTMAPP. Den börjar tom i båda fallen.
# SPEL_KONTOR=lamplight och SPEL_DAG=16 i miljön ställer när spelet börjar, i körningens egen config.ron.
# Lådan är bilds natt-gemensamt.sh (13c). Skillnad: trädet byggs av en tom mapp med källträdets delar monterade
# skrivskyddat, så att saves/ finns utan att röra det frysta trädet.
set -euo pipefail
umask 077
[[ $# -eq 7 || $# -eq 8 ]]
IFS=, read -ra mer <<< "${8:-}"
for m in "${mer[@]}"; do [[ $m =~ ^(CATHEDRAL_[A-Z_]+=[A-Za-z0-9._/~-]+|RUST_LIB_BACKTRACE=[01])$ && $m != *..* ]]; done
# Ett ~ i värdet står för ett komma, eftersom kommat skiljer variablerna åt (CATHEDRAL_SHADE=6400~18).
mer=("${mer[@]//\~/,}")
# TRADET i värdet står för spelets eget träd, där src/ ligger utanför assets/.
mer=("${mer[@]//TRADET/$4}")
bin=$(realpath -e "$1"); wanted=$2; kalla=$(realpath -e "$3"); tree=$4; out=$5; stad=$6; drive=$7
main=/home/ran/src/rust/cathedralbevy
grans=${SPEL_GRANS:-1800}; [[ $grans =~ ^[0-9]+$ ]]
grep -Fq '/cathedral-alibi-build.service' /proc/self/cgroup
[[ $stad =~ ^(level|terraces|ingen)$ && -n $drive ]]
for p in "$bin" "$kalla" "$tree" "$out"; do [[ $p == /home/ran/tmp/cathedralbevy/* && $p != "$main"/* && $p != *..* ]]; done
printf '%s  %s\n' "$wanted" "$bin" | sha256sum --quiet --check
[[ ! -e "$kalla/saves" && ! -e "$kalla/logs" && ! -e "$kalla/config.ron" && ! -e "$kalla/prompt_playgound/.env" && ! -e "$out" ]]
mkdir "$out"
[[ $(realpath -e "$out") == "$out" ]]
mkdir "$out"/{saves,logs,cache,tmp,runtime}
sed -e 's/tts_backend: "local"/tts_backend: "off"/' -e 's/fake_backend: false/fake_backend: true/' "$kalla/default_config.ron" > "$out/config.ron"
grep -Fq 'tts_backend: "off"' "$out/config.ron"
grep -Fq 'fake_backend: true' "$out/config.ron"
stadsval=(CATHEDRAL_CITY="$stad")
if [[ $stad == ingen ]]; then
    stadsval=()
    sed -i -E '/^ *city: *"[a-z]+",? *(\/\/.*)?$/d' "$out/config.ron"
    if grep -Eq '^ *city:' "$out/config.ron"; then echo "M2_GRANSKA config.ron nämner fortfarande en stad"; exit 1; fi
fi
if [[ -n ${SPEL_SPARNING:-} ]]; then
    [[ $SPEL_SPARNING == /home/ran/tmp/cathedralbevy/*.save && $SPEL_SPARNING != *..* && -f $SPEL_SPARNING ]]
    # Den klättrande staden har sina sparningar i saves/terraces. "ingen" är spelets förval, som är den klättrande.
    sparmapp="$out/saves"; [[ $stad == level ]] || sparmapp="$out/saves/terraces"
    mkdir -p "$sparmapp"
    cp "$SPEL_SPARNING" "$sparmapp/quick.save"
fi
if [[ -n ${SPEL_CACHE:-} ]]; then
    [[ $(realpath -e "$SPEL_CACHE") == /home/ran/tmp/cathedralbevy/underlag/evidence/integr/bevis/* ]]
    cp -r "$SPEL_CACHE/." "$out/cache/"
fi
# En dag utan stund gäller från dagens början. Förut hoppades dagen över utan ett ord, och spelet gick på dag 2 (42, djur-dag5).
[[ -z ${SPEL_DAG:-} || -n ${SPEL_KONTOR:-} ]] || SPEL_KONTOR=dayspring
if [[ -n ${SPEL_KONTOR:-} ]]; then
    [[ $SPEL_KONTOR =~ ^(watch|dayspring|kindling|high_wick|waning|lamplight|snuffing)$ && ${SPEL_DAG:-} =~ ^[0-9]+$ ]]
    sed -i -e "s/start_office: \"[a-z_]*\"/start_office: \"$SPEL_KONTOR\"/" -e "s/start_day: [0-9]*/start_day: $SPEL_DAG/" "$out/config.ron"
    [[ $(grep -Fc "start_office: \"$SPEL_KONTOR\"" "$out/config.ron") == 1 && $(grep -Ec "^ *start_day: $SPEL_DAG," "$out/config.ron") == 1 ]]
fi
box=(bwrap --die-with-parent --unshare-net --unshare-pid --ro-bind / / --proc /proc --dev-bind /dev /dev
    --tmpfs /home --tmpfs /tmp --tmpfs /run/user --ro-bind /tmp/.X11-unix /tmp/.X11-unix
    --ro-bind-try "${XAUTHORITY:-/home/ran/.Xauthority}" /home/ran/xauth
    --bind "$out/runtime" /run/user/1000 --tmpfs "$tree")
while IFS= read -r -d '' p; do box+=(--ro-bind "$p" "$tree/${p##*/}"); done < <(find "$kalla" -mindepth 1 -maxdepth 1 -print0)
box+=(--bind "$out/saves" "$tree/saves" --remount-ro "$tree" --ro-bind "$bin" "$bin" --bind "$out" "$out" --chdir "$out")
if [[ -n ${SPEL_CACHE_I_MINNET:-} ]]; then box+=(--tmpfs "$out/cache" --tmpfs "$out/.nv"); mkdir "$out/.nv"; fi
date -u '+%Y-%m-%dT%H:%M:%SZ' > "$out/start-utc.txt"
rc=0
env -i HOME="$out" PATH=/usr/bin:/bin LANG=C.UTF-8 TMPDIR="$out/tmp" XDG_CACHE_HOME="$out/cache" \
    DISPLAY=:0 WINIT_UNIX_BACKEND=x11 WINIT_X11_SCALE_FACTOR=1 XDG_RUNTIME_DIR=/run/user/1000 \
    XAUTHORITY=/home/ran/xauth BEVY_ASSET_ROOT="$tree" \
    ALSA_CONFIG_PATH=/dev/null PULSE_SERVER="unix:$out/no-audio" RUST_LOG=info RUST_BACKTRACE=1 RUST_LIB_BACKTRACE=0 \
    CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_RES=1920x1080 "${stadsval[@]}" \
    CATHEDRAL_DRIVE_TIMEOUT="$grans" CATHEDRAL_DRIVE="$drive" "${mer[@]}" \
    timeout --kill-after=30 "$((grans + 200))" "${box[@]}" "$bin" > "$out/game.log" 2>&1 || rc=$?
date -u '+%Y-%m-%dT%H:%M:%SZ' > "$out/slut-utc.txt"
bilder=$(find "$out/logs" -mindepth 3 -maxdepth 3 -path '*/screenshots/*.png' | wc -l)
begarda=$({ grep -o 'shot [a-z0-9_-]*' <<< "$drive" || true; } | wc -l)
echo "M2_SPEL stad=$stad kod=$rc bilder=$bilder av $begarda $out"
grep -E '^\[drive\]' "$out/game.log" | cut -c1-160 || true
# Murs gång skriver en rad varje gång någon hamnat där ingen kan vara (leverans 215).
sed 's/\x1b\[[0-9;]*m//g' "$out/game.log" | grep -F '[walk]' | cut -c1-300 | tee "$out/walk.txt" || true
echo "M2_WALK stad=$stad rader=$(wc -l < "$out/walk.txt")"
if (( rc )); then tail -60 "$out/game.log" | cut -c1-600; exit "$rc"; fi
if grep -Eiq 'failed to (process|compile|load).*shader|shader.*(validation|compilation) error|wgpu error|panicked at' "$out/game.log"; then echo "M2_GRANSKA $out/game.log"; exit 1; fi
# En sparning som inte går att ladda fäller inte spelet: det säger varför och kör vidare med en ny stad.
if [[ -n ${SPEL_SPARNING:-} ]] && ! sed 's/\x1b\[[0-9;]*m//g' "$out/game.log" | grep -E '\[save\] slot quick: loaded ' > "$out/laddad.txt"; then
    echo "M2_GRANSKA sparningen laddades inte i $stad:"; sed 's/\x1b\[[0-9;]*m//g' "$out/game.log" | grep -F '[save]' | cut -c1-300 | head -5 || true
    exit 1
fi
# En kamera som inte hittar den den ska följa tar sina bilder där den råkar stå (42, djur-dag5 och vagn-draper).
if grep -F 'warning: no actor named like' "$out/game.log" | sort | uniq -c > "$out/saknade.txt" && [[ -s "$out/saknade.txt" ]]; then
    echo "M2_GRANSKA kameran hittade inte:"; sed 's/.*named like/  /' "$out/saknade.txt" | sort | uniq -c | head -5; exit 1
fi
[[ $bilder == "$begarda" ]]
