#!/bin/bash
# Ritar en av de fyra portarna ur assets/places/gates.bin, på processorn (Cycles).
#   rita-portar.sh river|stone|wool|harne UTMAPP "namn=x,z,yaw,lutning,vinkel[,höjd] ..." TIMME [mer]
# --open 0 stänger bladen, --far yes ritar den enkla formen. Kör rita.sh en gång först: den målar bilderna i tex.
H=$(cd "$(dirname "$0")" && pwd); ROOT=$(cd "$H/../../.." && pwd); B=${BILDER:-$ROOT/target/forhandsbilder}; cd "$ROOT" || exit 1
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
case "$1" in river) S=river_cartway; C="-322 -94";; stone) S=fabric_way; C="318 95";; wool) S=west_approach; C="-24 325";; harne) S=harne_road; C="12 -434";; *) exit 2;; esac
M="$B/mark-$1.npz"; [ -f "$M" ] || uv run --no-project --with numpy --with scipy python "$H/mark.py" "$M" $C || exit 1
blender --background --threads "${THREADS:-2}" --python-exit-code 7 --python "$H/look_portar.py" -- "$B/$2" $3 --street $S --gate $1 --city terraces --ground "$M" --sun noon --hour "$4" --tex "$B/tex" --red no "${@:5}" > "$B/look.log" 2>&1 || { tail -25 "$B/look.log"; exit 1; }
grep drew "$B/look.log"
