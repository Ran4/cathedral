# Börjar användaren spela, provspelet eller sitt vanliga spel, avslutar jobbet sig självt: de delar grafikkort.
spelar() { local p a; for p in $(pgrep -x cathedralbevy); do IFS= read -r -d '' a < "/proc/$p/cmdline" 2> /dev/null || true; case ${a:-} in /home/ran/tmp/cathedralbevy/provspel/program/cathedralbevy | *target/release/cathedralbevy | *target/debug/cathedralbevy) return 0 ;; esac; done; return 1; }
if spelar; then echo 'M2_HOPPAR användaren provspelar, inget körs'; exit 1; fi
(
    # Vakten får inte avsluta sig själv först: då fick ingen annan signalen, och jobbet gick vidare (2026-12-30, game-0-54-kartor).
    jag=$BASHPID
    under() { local b; for b in $(pgrep -P "$1"); do [[ $b == "$jag" ]] || { under "$b"; echo "$b"; }; done; }
    while sleep 2; do
        if spelar; then
            trap '' TERM; : > "$work/avbrutet"; echo "M2_AVBRUTET användaren började spela $(date +%H:%M:%S)"; alla=$(under $$)
            kill -TERM $$ $alla 2> /dev/null; sleep 3; kill -KILL $alla 2> /dev/null; exit 0
        fi
    done
) &
