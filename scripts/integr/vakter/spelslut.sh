#!/bin/bash
# Väntar tills användaren har slutat spela, i minst fem minuter i rad. make run / cargo run i huvudkopian räknas som spel.
aktiv() { local p a; for p in $(pgrep -x cathedralbevy); do IFS= read -r -d '' a < "/proc/$p/cmdline" 2> /dev/null || true; case ${a:-} in /home/ran/tmp/cathedralbevy/provspel/program/cathedralbevy | *target/release/cathedralbevy | *target/debug/cathedralbevy) echo "spel $p"; return 0 ;; esac; done
    for p in $(pgrep -x cargo) $(pgrep -x make); do a=$(tr '\0' ' ' < "/proc/$p/cmdline" 2> /dev/null) || true; case ${a:-} in *cargo\ run* | make\ run*) case $(readlink "/proc/$p/cwd") in /home/ran/src/rust/cathedralbevy*) echo "bygger spelet $p"; return 0 ;; esac ;; esac; done; return 1; }
if [[ ${1:-} == nu ]]; then aktiv || echo nej; exit 0; fi
sist=$(date +%s); var=; while :; do
    if v=$(aktiv); then sist=$(date +%s); [[ "$v" == "$var" ]] || echo "$(date +%H:%M:%S) $v"; var=$v; elif [[ -n $var ]]; then echo "$(date +%H:%M:%S) stängt"; var=; fi
    (( $(date +%s) - sist < ${1:-300} )) || { echo "LUGNT i fem minuter $(date +%H:%M:%S)"; exit 0; }
    sleep 3
done
