#!/usr/bin/env bash
# Slutar när det finns en leverans med högre nummer än $1 som är ställd till integr (…-till-…integr…). Andra leveranser väcker inte.
set -u
d=/home/ran/tmp/cathedralbevy/underlag/state/opus-orkester/leveranser
for ((i = 0; i < 2800; i++)); do
    for f in "$d"/[0-9]*-till-*integr*.md; do
        n=${f##*/}; n=${n%%-*}
        [[ $n =~ ^[0-9]+$ ]] && (( 10#$n > $1 )) && { echo "$f"; exit 0; }
    done
    sleep 10
done
echo 'ingen på åtta timmar'
