#!/usr/bin/env bash
# Röktestar ett färdigbyggt spel i mappen kandidat/, bredvid det som användaren spelar. Provspelet
# rörs inte. Tar samma ord som byt_program.sh:
#   bash prova.sh JOBB [BEVISMAPP]
#   bash prova.sh --trad TRÄD [PROGRAM]
# Slutar det med ROKPROV=grönt är det dags för byt_program.sh med samma ord.
set -euo pipefail
umask 077
har=$(dirname "$(realpath -e "${BASH_SOURCE[0]}")")
export PROVSPEL="${PROVSPEL:-${PROVSPEL_YTA:-/home/ran/tmp/cathedralbevy}/provspel}/kandidat"
bash "$har/byt_program.sh" "$@"
exec bash "$har/rokprov.sh"
