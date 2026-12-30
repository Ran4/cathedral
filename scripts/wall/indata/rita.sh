#!/bin/bash
# Ritar stadsmuren som scripts/wall bygger den, på processorn (Cycles), utan grafikkort.
#   rita.sh UTMAPP GATA X,Z "namn=x,z,yaw,lutning,vinkel[,höjd] ..." TIMME [mer till look.py]
#   rita.sh prov south_inner_wall -350,-38 "fangelset=-338,-31,68,13,64" 10 --wide 1200
# GATA är den väg i planen som ligger närmast: north_, east_, south_ eller west_inner_wall. X,Z är mitten av det som byggs (140 m runt).
# FAR=yes ritar den enkla formen, OLD=yes de gamla lådorna, CROWN=no utan bröstvärn. BILDER är mappen för bilderna.
H=$(cd "$(dirname "$0")" && pwd); ROOT=$(cd "$H/../../.." && pwd); B=${BILDER:-$ROOT/target/forhandsbilder}
mkdir -p "$B/tex"; cd "$ROOT" || exit 1
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
# Bilderna av eken, den huggna stenen, teglet och säcken målas en gång.
[ -f "$B/tex/coswald_tile.png" ] || uv run scripts/coswald/paint.py --png "$B/tex" || exit 1
[ -f "$B/tex/tally_sacking.png" ] || uv run --no-project --with numpy --with pillow python scripts/tally/paint.py --png "$B/tex" || exit 1
M="$B/mark-${3/,/_}.npz"
[ -f "$M" ] || uv run --no-project --with numpy --with scipy python "$H/mark.py" "$M" ${3/,/ } || exit 1
blender --background --threads "${THREADS:-2}" --python-exit-code 7 --python "$H/look.py" -- "$B/$1" $4 --street "$2" --at "$3" --bare yes --city terraces --ground "$M" --sun noon --hour "$5" --tex "$B/tex" --red no "${@:6}" > "$B/look.log" 2>&1 || { tail -25 "$B/look.log"; exit 1; }
grep drew "$B/look.log"
