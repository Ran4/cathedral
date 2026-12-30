#!/bin/bash
# Lead people round what is new in both cities, twice, and check what came of it.
#
#     bash scripts/folk/baka.sh [COMMIT]
#
# COMMIT has the streets to begin from: those of the last build, and never those of a trial. It
# takes some four minutes, 2 GB and one thread. "export_collision_footprints" comes first
# ("After a change" in scripts/terrain/README.md).
set -eu
cd "$(git rev-parse --show-toplevel)"
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 NUMBA_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
export FOLK_ARBETE=${FOLK_ARBETE:-$PWD/target/folk}
FORE=$FOLK_ARBETE/fore/assets/world EFTER=$FOLK_ARBETE/efter/assets/world
FILES="navigation.json navigation.bin terraces/navigation.json terraces/navigation.bin homes.json places.json shelters.json"
mkdir -p "$FORE/terraces" "$EFTER/terraces"
for f in $FILES; do
    git show "${1:-HEAD}:assets/world/$f" > "$FORE/$f"
    cp "$FORE/$f" "assets/world/$f"
done
echo "=== the bake"
uv run --quiet --script scripts/shut_streets.py
python3 scripts/bake_places.py
python3 scripts/nav_numbers.py "$FORE/navigation.json" | head -40
python3 scripts/bake_homes.py --doors
for f in $FILES; do cp "assets/world/$f" "$EFTER/$f"; done
echo "=== the same once more"
uv run --quiet --script scripts/shut_streets.py --check 2> /dev/null && echo same || echo "NOT THE SAME"
echo "=== what came of it"
cd scripts/folk/indata
run() { echo "--- $1"; uv run --quiet --no-project --with numpy --with scipy --with pillow python -B "$@" || echo "FAILED: $1"; }
run kolla.py
run omvagar.py "$FORE" "$EFTER"
run omvagar.py "$FORE/terraces" "$EFTER/terraces"
for check in ut gris_prov stangda_hus tretton grupper genvag hona rum vagn koer bellfoot_prov tal; do run $check.py; done
run avtryck.py "$OLDPWD"
