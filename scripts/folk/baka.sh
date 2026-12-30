#!/bin/bash
# Lead people round what is new in both cities, twice, and check what came of it.
#
#     bash scripts/folk/baka.sh COMMIT
#
# COMMIT has the streets to begin from: those of the last build, and never those of a trial. Only
# the four files of the streets are taken from it. It takes some ten minutes, 2 GB and one thread,
# and needs none of the files in Git LFS. "export_collision_footprints" comes first ("After a
# change" in scripts/terrain/README.md). indata/facit-55.txt is what it printed for build 55.
set -eu
cd "$(git rev-parse --show-toplevel)"
: "${1:?name the commit that has the streets of the last build}"
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 NUMBA_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
export FOLK_ARBETE=${FOLK_ARBETE:-$PWD/target/folk}
ROOT=$PWD FORE=$FOLK_ARBETE/fore/assets/world EFTER=$FOLK_ARBETE/efter/assets/world
STREETS="navigation.json navigation.bin terraces/navigation.json terraces/navigation.bin"
OTHERS="homes.json places.json shelters.json"
mkdir -p "$FORE/terraces" "$EFTER/terraces"
for f in $STREETS $OTHERS; do git show "$1:assets/world/$f" > "$FORE/$f"; done
for f in $STREETS; do cp "$FORE/$f" "assets/world/$f"; done
echo "=== the bake"
uv run --quiet --script scripts/shut_streets.py
python3 scripts/bake_places.py
python3 scripts/nav_numbers.py "$FORE/navigation.json"
python3 scripts/bake_homes.py --doors
for f in $STREETS $OTHERS; do cp "assets/world/$f" "$EFTER/$f"; done
echo "=== the same once more"
same=0
uv run --quiet --script scripts/shut_streets.py --check 2> /dev/null && echo same || { echo "NOT THE SAME"; same=1; }
echo "=== what came of it"
cd scripts/folk/indata
run() {
    echo "--- $*" | sed "s#$FOLK_ARBETE#target/folk#g"
    uv run --quiet --no-project --with numpy --with scipy --with pillow python -B "$@" || { echo "FAILED: $1"; same=1; }
}
run gardar.py  # Too near by some centimetres? Then "gardar.py --flytta", shut_streets.py, and this again.
run kolla.py
run spalter.py  # Something thin that the cells of the ground have missed.
run omvagar.py "$FORE" "$EFTER"
run omvagar.py "$FORE/terraces" "$EFTER/terraces"
for check in ut gris_prov grisvag stangda_hus tretton grupper genvag hona rum vagn koer bellfoot_prov tal; do run $check.py; done
run avtryck.py "$ROOT"
# This says whether the bake is the same twice and every check could run. What they say, one has to read.
exit $same
