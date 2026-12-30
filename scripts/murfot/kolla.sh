#!/bin/bash
# Alla kontroller på sträckorna i norr och öster, fyra i taget, omkring två minuter på fyra kärnor. Körs från repots rot.
#   scripts/murfot/kolla.sh                    alla tretton
#   scripts/murfot/kolla.sh wall_kiln ...      hörn, pelare och trianglar bara för dessa. Det som gäller gatorna körs för alla ändå
# PY kan vara en python som har numpy, scipy, pillow och shapely. Loggarna hamnar i scripts/murfot/ut/kolla.
set -u
cd "$(dirname "$0")/../.."
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
export PY="${PY:-uv run --no-project --with numpy --with scipy --with pillow --with shapely python}" L=scripts/murfot/ut/kolla
H=scripts/murfot; mkdir -p $L; rm -f $L/*.log $L/fel $L/mal?.json
ALLA="wall_masons wall_stone_gate wall_wheels wall_kiln wall_muster wall_sleeper wall_fire wall_moulds wall_rakers wall_bakers wall_leases wall_low_leases wall_river_gates"
# Målen innanför grindarna tar längst tid, så de delas på tre.
$PY -c "
import json
m = json.load(open('$H/indata/mal.json'))
for i in range(3): json.dump(m[i::3], open('$L/mal%d.json' % i, 'w'))"
{
  for i in 0 1 2; do echo "ingang$i $H/ingang.py $L/mal$i.json"; done
  echo "ingang3 $H/ingang.py $H/indata/mal2.json"
  for t in personer gang hinder prova_vagar tak; do echo "$t $H/$t.py"; done
  echo "farg scripts/murfot_soder/farg.py ${*:-$ALLA}"
  for n in ${*:-$ALLA}; do for t in svavar krock stoppar; do echo "$t-$n $H/$t.py $n"; done; echo "fronts-$n scripts/tally/fronts.py $n"; done
} | xargs -L1 -P"${SAMTIDIGT:-4}" sh -c 'n=$0; $PY "$@" > $L/$n.log 2>&1 || echo "avbruten: $n" >> $L/fel'
cat $L/fel 2>/dev/null
echo "utanför gränserna: $(cat $L/fronts-*.log | grep -c WRONG)"
echo "för starka färger (ska vara tomt): $(cat $L/farg.log)"
echo "hörn utan hinder: $(cat $L/stoppar-*.log | awk '/^summa/ {n += $2} END {print n + 0}')"
echo "hinder.py: $(grep 'fel:' $L/hinder.log)"
echo "rollistan: $(tail -1 $L/personer.log) (0 ska det vara)"; grep FEL $L/personer.log
grep 'i vagen' $L/gang.log
echo "tak.py: $(tail -1 $L/tak.log)"
echo "mål som inte nås: $(cat $L/ingang?.log | grep ' mal ' | grep -vc nadd) av $(cat $L/ingang?.log | grep -c ' mal ')"
echo "vägar som inte går: $(grep ' i vagen ' $L/prova_vagar.log | grep -vc 'i vagen 0 kontroll True') av $(grep -c ' i vagen ' $L/prova_vagar.log)"
echo "möter murens pelare (tak och högar får göra det):"; cat $L/krock-*.log | grep pelare | cut -c1-120
echo "svävar kanske (virke och ris ger falska träffar):"; tail -qn1 $L/svavar-*.log | grep -v 'svavar 0'
