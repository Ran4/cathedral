#!/usr/bin/env bash
# Lägger mätningen i byggtjänstens kö. Körs av tråden på datorn, från dess egen kopia av repot.
#   skicka.sh NAMN      a första gången, sedan b, c: ett jobbnamn går aldrig att använda igen
# NATT_TIDER=0300-0825 i miljön följer med in i jobbet. Annars gäller nattens 01:00 till 08:25.
set -euo pipefail
huvud=/home/ran/src/rust/cathedralbevy
agare=features/implemented/2026-09-04_gpt-6_astra_xhigh_suggestions_for_things_to_make_the_game_more_fun_to_play/implementation/plan/evidence/m0_dev/owner
har=$(dirname "$(realpath -e "${BASH_SOURCE[0]}")")
[[ $# -eq 1 && $1 =~ ^[a-z0-9]{1,8}$ ]] || { sed -n '2,4p' "${BASH_SOURCE[0]}"; exit 2; }
namn=measure-vyer-$1
[[ ! -e $huvud/$agare/jobs/$namn.sh ]] || { echo "$namn finns redan. Välj ett nytt NAMN."; exit 1; }
tider=""
[[ -z ${NATT_TIDER:-} ]] || { [[ $NATT_TIDER =~ ^[0-9]{4}-[0-9]{4}$ ]] || { echo "NATT_TIDER ska se ut som 0100-0825"; exit 2; }; tider="export NATT_TIDER=$NATT_TIDER"$'\n'; }
cd "$huvud"
printf 'cd %q\n%sexport NATT_JOBB=%s\nexec /usr/bin/python3 -I -B %q\n' "$har" "$tider" "$namn" "$har/natt.py" > "$agare/jobs/$namn.sh"
${NATT_UV:-uv} --cache-dir /tmp/cathedral-uv-cache run --no-project --offline python -I -B scripts/capped_verification/worker.py submit \
    --run-name "$namn" --runner "$agare/run_capped.py"
echo "skickat: $namn   utskriften: $huvud/logs/capped_verification/claimed/$namn/output.log"
