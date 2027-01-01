#!/usr/bin/env bash
# Lägger nattens jobb i byggtjänstens kö. Körs av tråden på datorn, från dess egen kopia av repot.
#   skicka.sh NAMN STEG...     till exempel: skicka.sh a koll      skicka.sh a bygg prova natten
# NAMN skiljer försöken åt, för ett jobbnamn går aldrig att använda igen: a första gången, sedan b, c. Stegen läggs i den ordning
# de skrivs. Tjänsten kör bygget först, prova.sh bredvid och sedan `natten` helt ensam. `fart`, `lykta`, `bilder` och `bilder2` finns
# för den som bara vill ha en del av den.
# Andra tider än nattens 01:00 till 08:25 ges i miljön och följer med in i jobbet: NATT_TIDER=1145-1528 skicka.sh a koll
# NATT_FORTSATT=0120: ett brutet mätvarv görs klart om det började för högst så många minuter sedan. Annars gäller en timme.
# Ändrar inget i huvudmappen utom jobbfilerna i jobs/, som git inte ser.
set -euo pipefail
huvud=/home/ran/src/rust/cathedralbevy
agare=features/implemented/2026-09-04_gpt-6_astra_xhigh_suggestions_for_things_to_make_the_game_more_fun_to_play/implementation/plan/evidence/m0_dev/owner
har=$(dirname "$(realpath -e "${BASH_SOURCE[0]}")")
[[ $# -ge 2 && $1 =~ ^[a-z0-9]{1,8}$ ]] || { sed -n '2,9p' "${BASH_SOURCE[0]}"; exit 2; }
forsok=$1; shift
declare -A namn=([koll]=game-n60-$forsok-0-koll [bygg]=n60-$forsok-1-bygg [prova]=game-n60-$forsok-2-prova [natten]=measure-n60-$forsok-3-natten
    [fart]=measure-n60-$forsok-4-fart [bilder]=game-n60-$forsok-5-bilder [bilder2]=game-n60-$forsok-6-bilder2 [lykta]=measure-n60-$forsok-7-lykta
    [drommen]=measure-n60-$forsok-8-drommen)
declare -A gor=([koll]=koll [bygg]=bygg [prova]=prova [natten]=natten [fart]=fart [bilder]="bilder 1" [bilder2]="bilder 2" [lykta]=lykta [drommen]=drommen)
for steg in "$@"; do [[ -v namn[$steg] ]] || { echo "okänt steg: $steg"; exit 2; }; done
for steg in "$@"; do [[ ! -e $huvud/$agare/jobs/${namn[$steg]}.sh ]] || { echo "${namn[$steg]} finns redan. Välj ett nytt NAMN."; exit 1; }; done
tider=""
for t in NATT_TIDER NATT_FORTSATT; do [[ -z ${!t:-} ]] || { [[ ${!t} =~ ^[0-9]{4}(-[0-9]{4})?$ ]] || { echo "$t ska se ut som 0100-0825 eller 0060"; exit 2; }; tider+="export $t=${!t}"$'\n'; }; done
cd "$huvud"
for steg in "$@"; do
    printf 'cd %q\n%sexport NATT_JOBB=%s\nexec /usr/bin/python3 -I -B %q %s\n' "$har" "$tider" "${namn[$steg]}" "$har/natt.py" "${gor[$steg]}" > "$agare/jobs/${namn[$steg]}.sh"
    ${NATT_UV:-uv} --cache-dir /tmp/cathedral-uv-cache run --no-project --offline python -I -B scripts/capped_verification/worker.py submit \
        --run-name "${namn[$steg]}" --runner "$agare/run_capped.py"
    echo "skickat: ${namn[$steg]}   utskriften: $huvud/logs/capped_verification/claimed/${namn[$steg]}/output.log"
done
