#!/bin/bash
# Börjar användaren spela: återkalla genast alla väntande spelkörningar i 51. Slutar när kön är tom.
Q=/home/ran/src/rust/cathedralbevy/logs/capped_verification
spelar() { local p a; for p in $(pgrep -x cathedralbevy); do IFS= read -r -d '' a < "/proc/$p/cmdline" 2> /dev/null || true; case ${a:-} in /home/ran/tmp/cathedralbevy/provspel/program/cathedralbevy | *target/release/cathedralbevy | *target/debug/cathedralbevy) echo "$p $a"; return 0 ;; esac; done; return 1; }
if [[ ${1:-} == test ]]; then echo "processer $(ps -e --no-headers | wc -l), cathedral* $(pgrep -c cathedral), spelar: $(spelar || echo nej)"; exit; fi
while true; do
    vantar=$(find "$Q/pending" -mindepth 1 -maxdepth 1 -type d -name 'game-*' -printf '%f ')
    if v=$(spelar); then
        echo "ANVÄNDAREN SPELAR $(date +%H:%M:%S) $v"
        [[ -z $vantar ]] || python3 -I -B "/home/ran/tmp/cathedralbevy/claude-1000/s/962308477669/scratchpad/nu27/aterkalla.py" "användaren började spela" $vantar
        exit 0
    fi
    [[ -n $vantar ]] || { echo "kön är tom $(date +%H:%M:%S)"; exit 0; }
    sleep 1
done
