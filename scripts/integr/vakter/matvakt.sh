#!/bin/bash
# Vaktar en mätning på morgonen: rör sig muspekaren, börjar någon spela eller blir klockan SLUT, återkallas mina väntande
# mätjobb och det som går avslutas. Bara mina egna measure-m53-*.   matvakt.sh HHMM JOBB...
slut=$1; shift; jobb=("$@"); for j in "${jobb[@]}"; do [[ $j == measure-m53-* ]] || exit 64; done
Q=/home/ran/src/rust/cathedralbevy/logs/capped_verification
var() { DISPLAY=:0 xdotool getmouselocation 2> /dev/null | grep -oE 'x:[0-9]+ y:[0-9]+'; }
under() { local b; for b in $(pgrep -P "$1"); do under "$b"; echo "$b"; done; }
spelar() { local p a; for p in $(pgrep -x cathedralbevy); do IFS= read -r -d '' a < "/proc/$p/cmdline" 2> /dev/null || true; case ${a:-} in /home/ran/tmp/cathedralbevy/provspel/program/cathedralbevy | *target/release/cathedralbevy | *target/debug/cathedralbevy) return 0 ;; esac; done; return 1; }
bas=$(var); echo "vaktar, pekaren $bas, slut $slut, $(date +%H:%M:%S)"; skal=
while :; do
    kvar=0; for j in "${jobb[@]}"; do [[ -e $Q/claimed/$j/result.json || -e $Q/withdrawn/$j ]] || kvar=1; done
    (( kvar )) || { echo "alla klara $(date +%H:%M:%S)"; exit 0; }
    nu=$(var); if [[ -n $nu && $nu != "$bas" ]]; then skal="muspekaren rörde sig $bas till $nu"; fi
    if spelar; then skal='användaren spelar'; fi
    if (( 10#$(date +%H%M) >= 10#$slut )); then skal="klockan är $slut"; fi
    if [[ -n $skal ]]; then
        echo "STOPP $skal $(date +%H:%M:%S)"; python3 -I -B /home/ran/tmp/cathedralbevy/claude-1000/s/962308477669/scratchpad/nu27/aterkalla.py "$skal" "${jobb[@]}"
        for j in "${jobb[@]}"; do
            [[ -d $Q/claimed/$j && ! -e $Q/claimed/$j/result.json ]] || continue
            for p in $(pgrep -f "/jobs/$j\.sh" | sort -n); do case "$(ps -o args= -p "$p")" in *bash*) alla=$(under "$p"); kill -TERM $alla "$p" 2> /dev/null; echo "avslutade $j ($p)"; break ;; esac; done
        done; exit 3
    fi
    sleep 10
done
