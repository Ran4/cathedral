#!/bin/bash
# Dagens vakt (orkestratorn 2026-12-30 08:18): startar användaren spelet eller en cargo i huvudkopian stannar mina jobb.
# Bygg- och provjobb pausas med SIGSTOP, spelkörningar avslutas, väntande jobb återkallas. Rör bara processer i mina jobb.
#   dagvakt.sh JOBB...      dagvakt.sh nu
Q=/home/ran/src/rust/cathedralbevy/logs/capped_verification
mitt() { grep -q cathedral-alibi-build "/proc/$1/cgroup" 2> /dev/null; }
aktiv() { local p a
    for p in $(pgrep -x cathedralbevy); do mitt "$p" && continue; IFS= read -r -d '' a < "/proc/$p/cmdline" 2> /dev/null || true
        case ${a:-} in /home/ran/tmp/cathedralbevy/provspel/program/cathedralbevy | *target/release/cathedralbevy | *target/debug/cathedralbevy) echo "spel $p"; return 0 ;; esac; done
    for p in $(pgrep -x cargo) $(pgrep -x rustc) $(pgrep -x make); do mitt "$p" && continue
        case $(readlink "/proc/$p/cwd") in /home/ran/src/rust/cathedralbevy*) echo "bygge i huvudkopian $p"; return 0 ;; esac; done; return 1; }
if [[ ${1:-} == nu ]]; then aktiv || echo nej; exit 0; fi
under() { local b; for b in $(pgrep -P "$1"); do under "$b"; echo "$b"; done; }
jobb=("$@"); while :; do
    kvar=(); for j in "${jobb[@]}"; do [[ -e $Q/claimed/$j/result.json || -e $Q/withdrawn/$j ]] || kvar+=("$j"); done
    (( ${#kvar[@]} )) || { echo "alla klara $(date +%H:%M:%S)"; exit 0; }
    if v=$(aktiv); then
        echo "STANNAR $(date +%H:%M:%S): $v"
        for j in "${kvar[@]}"; do
            if [[ -d $Q/pending/$j ]]; then python3 -I -B /home/ran/tmp/cathedralbevy/claude-1000/s/962308477669/scratchpad/nu27/aterkalla.py "användaren: $v" "$j"; continue; fi
            rot=$(pgrep -f "/jobs/$j[.]sh" | sort -n | head -1); [[ -n $rot ]] || continue; mitt "$rot" || { echo "$rot är inte mitt"; continue; }
            alla=$(under "$rot"); for p in $alla; do mitt "$p" || { echo "$p är inte mitt, rör inget"; exit 1; }; done
            if [[ $j == game-* || $j == measure-* ]]; then kill -STOP "$rot"; kill -TERM $alla 2> /dev/null; sleep 2; kill -KILL $alla "$rot" 2> /dev/null; echo "avslutade $j"
            else kill -STOP "$rot" $alla 2> /dev/null; echo "pausade $j: $rot"; fi
        done; exit 3
    fi
    sleep 2
done
