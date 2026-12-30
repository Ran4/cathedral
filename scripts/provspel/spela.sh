#!/usr/bin/env bash
# Provspela staden som klättrar, i ett vanligt fönster med ljud, mikrofon och riktiga svar.
#   bash spela.sh          den nya staden
#   bash spela.sh platt    den platta staden med samma program, för jämförelse
#
# byt_program.sh lägger skriptet i provspelets mapp bredvid programmet, och det är där det körs.
#
# Spelet körs i en låda (bwrap). I den är hela disken skrivskyddad, utom provspelets egen mapp
# arbete/ (sparningar, loggar och inställningar), /tmp, ljudets mapp under /run/user och ~/.cache.
# Programmet letar efter assets, lore och sparningar i den mapp där det byggdes. Därför visas
# provspelets egna mappar på den platsen i lådan, och inget annat därifrån syns.
set -euo pipefail
umask 077

har=$(dirname "$(realpath -e "${BASH_SOURCE[0]}")")
yta=${PROVSPEL_YTA:-/home/ran/tmp/cathedralbevy}
egna=${PROVSPEL_EGNA:-/home/ran/src/rust/cathedralbevy}          # läses bara
program="$har/program"
arbete="${PROVSPEL_ARBETE:-$har/arbete}"

case "${1:-nya}" in
    nya) stad=terraces ;;
    platt) stad=level ;;
    *) echo "Så här: bash $har/spela.sh [platt]"; exit 2 ;;
esac

stopp() { echo "Provspelet startade inte: $1" >&2; exit 1; }
[[ $har == "$yta"/* && $arbete == "$har"/* && $arbete != *..* ]] || stopp "$har är inte provspelets mapp."
[[ -x $program/cathedralbevy && -r $program/INFO ]] || stopp "programmet saknas. Kör byt_program.sh först."
[[ -n ${DISPLAY:-} ]] || stopp "DISPLAY är inte satt. Starta från ett fönster på skrivbordet."
[[ -d ${XDG_RUNTIME_DIR:-} ]] || stopp "XDG_RUNTIME_DIR är inte satt."
command -v bwrap > /dev/null || stopp "bwrap finns inte."
plats=$(sed -n 's/^plats=//p' "$program/INFO")
[[ ($plats == "$yta"/* || $plats == "$egna") && $plats != *..* ]] || stopp "okänd byggplats i $program/INFO."

mkdir -p "$arbete"/{saves,logs,prompt_playgound} "$HOME/.cache"

# Inställningarna är en kopia av dina egna med den nya staden vald. Det du ändrar i provspelet
# ligger kvar i kopian tills du ändrar i din egen config.ron.
kalla="$egna/config.ron"
[[ -r $kalla ]] || kalla="$program/default_config.ron"
if [[ ! -s $arbete/config.ron || $kalla -nt $arbete/config.ron ]]; then
    awk '/^    city:/ { next }
         { print }
         /^\($/ && !satt { print "    city: \"terraces\","; satt = 1 }' "$kalla" > "$arbete/config.ron.ny"
    grep -q '^    city: "terraces",$' "$arbete/config.ron.ny" || stopp "kunde inte läsa $kalla."
    mv "$arbete/config.ron.ny" "$arbete/config.ron"
fi

lada=(bwrap --die-with-parent --ro-bind / / --dev-bind /dev /dev
    --bind /tmp /tmp --bind "$XDG_RUNTIME_DIR" "$XDG_RUNTIME_DIR" --bind "$HOME/.cache" "$HOME/.cache"
    --tmpfs "$yta" --tmpfs "$plats"
    --ro-bind "$program" "$program" --bind "$arbete" "$arbete"
    --ro-bind "$program/default_config.ron" "$arbete/default_config.ron"
    # Nycklarna läser spelet själv, ur din egen mapp. De kopieras inte.
    --ro-bind "$egna/prompt_playgound" "$arbete/prompt_playgound"
    --ro-bind "$program/assets" "$plats/assets" --ro-bind "$program/lore" "$plats/lore"
    --bind "$arbete/saves" "$plats/saves"
    --chdir "$arbete")
# Rösternas nyckel (ElevenLabs) ligger i roten av din egen mapp. Den läser spelet också själv.
if [[ -e $egna/.env ]]; then lada+=(--ro-bind "$egna/.env" "$arbete/.env"); fi
if ! grep -Eqs '^[[:space:]]*(export[[:space:]]+)?ELEVENLABS_API_KEY[[:space:]]*=[[:space:]]*[^[:space:]]' "$egna/.env"; then
    echo "Rösterna från ElevenLabs är avstängda: ELEVENLABS_API_KEY saknas i $egna/.env."
fi
if [[ ${PROVSPEL_DOLT:-} == 1 ]]; then
    # Bara för röktestet: inget fönster, inget ljud, inget nät och inga nycklar.
    lada+=(--unshare-net)
    [[ ! -e $egna/prompt_playgound/.env ]] || lada+=(--ro-bind /dev/null "$arbete/prompt_playgound/.env")
    [[ ! -e $egna/.env ]] || lada+=(--ro-bind /dev/null "$arbete/.env")
    export CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1
    export ALSA_CONFIG_PATH=/dev/null PULSE_SERVER="unix:$arbete/inget-ljud"
fi

echo "Provspel: $([[ $stad == terraces ]] && echo 'den nya staden' || echo 'den platta staden'), $(sed -n 's/^jobb=/jobb /p' "$program/INFO"), inlagt $(sed -n 's/^inlagt=//p' "$program/INFO"). Det tar omkring tio sekunder innan staden syns."
rc=0
# Vid en krasch skrivs spårningen ändå. Utan RUST_LIB_BACKTRACE=0 sparar grafikbiblioteket en vid varje lås det tar.
env -u TMPDIR -u CATHEDRAL_LOAD BEVY_ASSET_ROOT="$plats" CATHEDRAL_CITY="$stad" RUST_BACKTRACE=1 RUST_LIB_BACKTRACE=0 \
    "${lada[@]}" "$program/cathedralbevy" || rc=$?
echo "Slut (kod $rc). Loggar och skärmbilder: $arbete/logs/latest_session"
exit "$rc"
