#!/usr/bin/env bash
# En dold bildvärd i en egen process och monteringsrymd. Bara inne i tjänsten.
#   promenad.sh BINÄR SHA256 KÄLLTRÄD INDATA PROFIL PORT GÅNG UTMAPP TRÄDPLATS [VARIANT [NAMN=VÄRDE]]
# VARIANT är en av dessa, en åt gången, och bara i hela staden:
#   nej       standard
#   trappa    provtrappan, A-stad och B-stad (bilds leverans 79)
#   kulle25   katedralen på 25 m, A-stad (bilds leverans 90), kulle30 likaså på 30 m
#   ljus-vaggar  husväggarna vända mot ljuset, ljus-allt även tak, dörrar och fönster (bilds leverans 95)
#   ljus-hus     väggar och tak vända mot ljuset, men inte fönster och dörrar (bilds leverans 105)
#   ljus-mark    som ljus-hus, och husväggarna ner i jorden, bara N-stad (bilds leverans 116)
#   ljus-utan    samma kameror som de andra ljuslägena men utan ljusändring, så värden ska säga standard
#   lyktor       handlyktor och krogens lykta, N-stad (105), lyktor-vaggar även med väggarna vända
#   cut          trappan i T6, från Cut upp mot Bell, A-stad och B-stad (bilds leverans 98)
#   cut-hus      T6 med väggar och tak vända mot ljuset (bilds leverans 115)
#   utan-cut     samma kameror som cut men utan trappa, så värden ska säga standard
#   cut-mur      T6 och provmuren vid Cut med stenräcke, A-stad (murs leverans 138), cut-ek med ekräcke mot Cut (145)
#   igen         samma som nej en gång till, för att mäta hur mycket bilderna skiljer av sig själva
#   forsta       den nya staden, bara C-stad: bilds första kameror (leverans 186), alla likaså med alla kameror, sikt med längre sikt (217)
# Bygger på bilds förslag terrang/bild/verktyg/vard.sh. Skillnader:
# - /home, /tmp och /run/user är tomma i monteringsrymden, processerna är egna.
# - Det frysta källträdet monteras skrivskyddat på TRÄDPLATS, sökvägen som är inbyggd i binären.
# - Indata är en fryst kopia i planmappen. Körningen har en yttre tidsgräns.
set -euo pipefail
umask 077
[[ $# -ge 9 && $# -le 11 ]]
mer=${11:-}
# Flera spakar skrivs med plus emellan: A=1+B=1.
[[ -z $mer || $mer =~ ^CATHEDRAL_[A-Z_]+=[A-Za-z0-9.,_-]+(\+CATHEDRAL_[A-Z_]+=[A-Za-z0-9.,_-]+)*$ ]]
bin=$(realpath -e "$1"); wanted=$2; kalla=$(realpath -e "$3"); input=$(realpath -e "$4")
profile=$5; port=$6; walk=$7; out=$8; tree=$9; variant=${10:-nej}
main=/home/ran/src/rust/cathedralbevy
grep -Fq '/cathedral-alibi-build.service' /proc/self/cgroup
[[ $profile =~ ^(N0|(N|A|B|C)-stad)$ && $port =~ ^(open|closed)$ && $walk == no ]]
val=()
# C-stad har egna kameror och inga andra tabeller, så den tas alltid med en av sina två varianter.
if [[ $profile == C-stad || $variant =~ ^(forsta|alla|sikt)$ ]]; then [[ $profile == C-stad && $variant =~ ^(forsta|alla|sikt)$ ]]; fi
case $variant in
    # Från och med bilds d54a8bf kommer den nya staden ur spelet, med spelarens eget val av stad (leverans 198).
    forsta | alla | sikt) if grep -Fq 'CATHEDRAL_CITY=terraces' "$kalla/src/terrain_trial/host.rs"; then val=(CATHEDRAL_CITY=terraces); fi ;;
    # Från och med livs förval (459) är den nya staden förval, och då måste den platta nämnas.
    nej | igen) if grep -Fq 'CATHEDRAL_CITY=level' "$kalla/src/terrain_trial/host.rs"; then val=(CATHEDRAL_CITY=level); fi ;;
    trappa) [[ $profile =~ ^(A|B)-stad$ ]]; val=(CATHEDRAL_TERRAIN_STAIR=yes) ;;
    kulle25 | kulle30) [[ $profile == A-stad && -s "$input/kulle-${variant#kulle}.tsv" ]]; val=("CATHEDRAL_TERRAIN_HILL=${variant#kulle}") ;;
    ljus-vaggar) [[ $profile == *-stad ]]; val=(CATHEDRAL_TERRAIN_LIGHT=walls) ;;
    ljus-allt) [[ $profile == *-stad ]]; val=(CATHEDRAL_TERRAIN_LIGHT=all) ;;
    ljus-hus) [[ $profile == *-stad ]]; val=(CATHEDRAL_TERRAIN_LIGHT=houses) ;;
    ljus-mark) [[ $profile == N-stad ]]; val=(CATHEDRAL_TERRAIN_LIGHT=grounded) ;;
    ljus-utan) [[ $profile == *-stad ]] ;;
    lyktor | lyktor-vaggar) [[ $profile == N-stad && -s "$input/lyktor.tsv" ]]; val=(CATHEDRAL_TERRAIN_LANTERNS=yes)
        if [[ $variant == lyktor-vaggar ]]; then val+=(CATHEDRAL_TERRAIN_LIGHT=walls); fi ;;
    cut | cut-hus) [[ $profile =~ ^(A|B)-stad$ ]]; val=(CATHEDRAL_TERRAIN_STAIR=cut)
        if [[ $variant == cut-hus ]]; then val+=(CATHEDRAL_TERRAIN_LIGHT=houses); fi ;;
    utan-cut) [[ $profile =~ ^(A|B)-stad$ ]] ;;
    cut-mur) [[ $profile == A-stad ]]; val=(CATHEDRAL_TERRAIN_STAIR=cut CATHEDRAL_TERRAIN_WALL=yes) ;;
    cut-ek) [[ $profile == A-stad ]]; val=(CATHEDRAL_TERRAIN_STAIR=cut CATHEDRAL_TERRAIN_WALL=open) ;;
    *) echo "okänd variant $variant"; exit 64 ;;
esac
if [[ -n $mer ]]; then IFS=+ read -ra fler <<< "$mer"; val+=("${fler[@]}"); fi
for p in "$bin" "$kalla" "$input" "$out" "$tree"; do [[ $p == /home/ran/tmp/cathedralbevy/* && $p != "$main"/* ]]; done
printf '%s  %s\n' "$wanted" "$bin" | sha256sum --quiet --check
[[ ! -e "$kalla/saves" && ! -e "$kalla/logs" && ! -e "$kalla/config.ron" && ! -e "$out" ]]
mkdir "$out"
[[ $(realpath -e "$out") == "$out" ]]
mkdir "$out"/{saves,logs,cache,tmp,runtime,bilder}
sed -e 's/tts_backend: "local"/tts_backend: "off"/' -e 's/fake_backend: false/fake_backend: true/' \
    "$kalla/default_config.ron" > "$out/config.ron"
grep -Fq 'tts_backend: "off"' "$out/config.ron"
grep -Fq 'fake_backend: true' "$out/config.ron"
printf '%s  %s\n' "$wanted" "$bin" > "$out/binary.sha256"
box=(bwrap --die-with-parent --unshare-net --unshare-pid --ro-bind / / --proc /proc --dev-bind /dev /dev
    --tmpfs /home --tmpfs /tmp --tmpfs /run/user --ro-bind /tmp/.X11-unix /tmp/.X11-unix
    --ro-bind-try "${XAUTHORITY:-/home/ran/.Xauthority}" /home/ran/xauth
    --bind "$out/runtime" /run/user/1000 --ro-bind "$kalla" "$tree" --ro-bind "$input" "$input"
    --ro-bind "$bin" "$bin" --bind "$out" "$out" --tmpfs "$out/cache" --chdir "$out") # grafikcachen i minnet: ingen läser den efteråt
date -u '+%Y-%m-%dT%H:%M:%SZ' > "$out/start-utc.txt"
rc=0
env -i HOME="$out" PATH=/usr/bin:/bin LANG=C.UTF-8 TMPDIR="$out/tmp" XDG_CACHE_HOME="$out/cache" \
    DISPLAY=:0 WINIT_UNIX_BACKEND=x11 WINIT_X11_SCALE_FACTOR=1 XDG_RUNTIME_DIR=/run/user/1000 \
    XAUTHORITY=/home/ran/xauth BEVY_ASSET_ROOT="$tree" \
    ALSA_CONFIG_PATH=/dev/null PULSE_SERVER="unix:$out/no-audio" \
    RUST_LOG='warn,cathedralbevy::city=info' RUST_BACKTRACE=1 RUST_MIN_STACK=16777216 \
    CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_NO_ACTORS=1 CATHEDRAL_NO_WEATHER=1 \
    CATHEDRAL_NO_VERMIN=1 CATHEDRAL_DRIVE_RES=1920x1080 \
    CATHEDRAL_TERRAIN_HOST="$profile" CATHEDRAL_TERRAIN_GATE="$port" CATHEDRAL_TERRAIN_WALK="$walk" \
    CATHEDRAL_TERRAIN_INPUT="$input" CATHEDRAL_TERRAIN_TRACE="$out/bilder" "${val[@]}" \
    timeout --kill-after=30 3600 "${box[@]}" "$bin" --ignored --exact terrain_trial::host::private_street_host \
    --test-threads=1 --nocapture > "$out/game.log" 2>&1 || rc=$?
date -u '+%Y-%m-%dT%H:%M:%SZ' > "$out/slut-utc.txt"
# Bilder och spår sparas även efter ett avbrott.
(cd "$out" && find bilder -type f -print0 | sort -z | xargs -0r sha256sum > utfall.sha256)
echo "M2_PROMENAD $profile $port $walk variant=$variant kod=$rc bilder=$(find "$out/bilder" -name '*.png' | wc -l) $out/bilder"
if (( rc )); then tail -60 "$out/game.log" | cut -c1-600; exit "$rc"; fi
grep -Eq '^test result: ok\. 1 passed; 0 failed' "$out/game.log"
if grep -Eiq 'failed to (process|compile|load).*shader|shader.*(validation|compilation) error|wgpu error|panicked at' "$out/game.log"; then
    echo "M2_GRANSKA $out/game.log"; exit 1
fi
# Värden skriver själv vad som är påslaget. Det ska vara den valda varianten och inget mer.
# Från och med 25 finns varken provtrappor eller ljuslägen, och raden slutar efter namnet på staden.
rad=$(grep -m1 -oE "M2_HOST $profile( steps=.*)?$" "$out/game.log" || true)
if [[ $rad == "M2_HOST $profile" ]]; then rad+=' steps=None lit=None'; fi
pa=()
if [[ $rad == *' steps=true'* || $rad == *' steps=Some(WestApproach)'* ]]; then pa+=(trappa); fi
if [[ $rad == *' steps=Some(EastCut)'* ]]; then pa+=(cut); fi
# Muren står inte på värdens rad utan har en egen.
if grep -Eq 'TERRACE_WALL yes solids=[1-9]' "$out/game.log"; then pa+=(mur); fi
if grep -Eq 'TERRACE_WALL open solids=[1-9]' "$out/game.log"; then pa+=(ek); fi
if [[ $rad =~ hill=Some\(\"([0-9]+)\"\) ]]; then pa+=("kulle${BASH_REMATCH[1]}"); fi
if grep -Eq 'M2_LANTERNS [1-9][0-9]* carried, one at the Ox' "$out/game.log"; then pa+=(lyktor); fi
# Från och med bilds de8d880 har värden ingen egen ljusomkopplare, och raden säger ingenting om ljuset.
if [[ -n $rad && $rad != *' lit='* ]]; then rad+=' lit=None'; fi
case $rad in
    *' lit=None'*) ;;
    *' lit=Some(Walls)'*) pa+=(ljus-vaggar) ;;
    *' lit=Some(Houses)'*) pa+=(ljus-hus) ;;
    *' lit=Some(All)'*) pa+=(ljus-allt) ;;
    *' lit=Some(Grounded)'*) pa+=(ljus-mark) ;;
    *) pa+=(okänt-ljus) ;;
esac
vantat=$variant
case $variant in utan-cut | ljus-utan | igen | forsta | alla | sikt) vantat=nej ;; lyktor-vaggar) vantat='lyktor ljus-vaggar' ;; cut-hus) vantat='cut ljus-hus' ;; cut-mur) vantat='cut mur' ;; cut-ek) vantat='cut ek' ;; esac
if [[ "${pa[*]:-nej}" != "$vantat" ]]; then echo "M2_GRANSKA valt $variant men värden säger ${pa[*]:-nej}, $out/game.log"; exit 1; fi
# Antalet stillbilder läses ur samma kameratabell som värden läser (bilds leveranser 23 och 39).
# Sedan 16 läser även N0 stadens kameror, och ingen går (murs leverans 149).
tabell=kameror-stad.tsv
[[ $walk == no ]]
if [[ $profile == *-stad ]]; then
    [[ $(wc -l < "$out/bilder/$profile-$port-ting.tsv") -gt 1 ]]
fi
# Utan bildvärden svarar provprogrammet kod 0 utan att köra något (bilds leverans 314).
[[ $(find "$out/bilder" -name '*.png' | wc -l) -gt 0 ]]
n=$(awk -F '\t' -v port="$port" 'NR > 1 && ($2 == port || $2 == "both")' "$input/$tabell" | wc -l)
(( n > 0 ))
m=3
if [[ $port == open ]]; then m=33; fi
if [[ $walk == no ]]; then m=0; fi
[[ $(find "$out/bilder" -name '*.png' | wc -l) == $((n + m)) ]]
[[ $(wc -l < "$out/bilder/$profile-$port-bilder.tsv") == $((n + m + 1)) ]]
grep -E 'M2_HOST|M2_CAMERA|M2_CENSUS|M2_TOWN|M2_LAYERS|M2_LIGHT|M2_LANTERNS|TERRACE_WALL' "$out/game.log" | cut -c1-300
