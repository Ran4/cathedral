#!/bin/bash
# allt.sh [mark]: alla prov pa formen i soder, vaster och nordvast, utan Blender. Omkring fyra minuter. "mark" mater om marken forst.
export PYTHONDONTWRITEBYTECODE=1
HERE=$(cd "$(dirname "$0")" && pwd); cd "$HERE/../.." || exit 1
N="uv run --no-project -q --with numpy --with scipy --with shapely python -B"
ALLA="wall_reed wall_boat wall_bark wall_watch wall_river wall_loads wall_barrow wall_yarn wall_byre wall_corner wall_west wall_mended wall_alley wall_ovens wall_saddles wall_shores wall_stair wall_slips wall_sacks"
if [ "$1" = mark ]; then for g in $ALLA; do $N scripts/tally/ground.py $g | tail -1 | cut -c1-60; done; fi
$N $HERE/hinderlista.py > $HERE/indata/hinder-55-soder-form.tsv
for p in ratt stoppar svavar farg tak krock ytor band gang ingang vagarna personer; do echo "== $p"; case $p in farg) $N $HERE/$p.py $ALLA;; *) $N $HERE/$p.py;; esac 2>&1 | tail -${RADER:-24}; done
echo "== vand"; $N $HERE/vand.py $ALLA | tail -5
