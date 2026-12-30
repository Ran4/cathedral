#!/bin/bash
# rita.sh STRACKA LAGE(--draft|hel|nej) MARK(syd|vast|nord) UT VYER...: mater marken, packar och ritar en stracka i Blender.
# Miljo: T timme, STAD terraces|level, MER fler val till look.py, WALL mappen scripts/wall, TRADAR
export PYTHONDONTWRITEBYTECODE=1
HERE=$(cd "$(dirname "$0")" && pwd); cd "$HERE/../.." || exit 1
UT_=${MURFOT_UT:-/tmp/murfot_soder}; TEX=${MURFOT_TEX:-$UT_/tex}; WALL=${WALL:-$PWD/scripts/wall}; mkdir -p "$UT_/bilder"
PY="uv run --no-project -q --with numpy --with scipy --with shapely python -B"
B="blender --background --threads ${TRADAR:-4} --python-exit-code 7 --python"
G=$1; LAGE=$2; M=$3; UT=$4; shift 4
[ -f "$UT_/mark-$M.npz" ] || $PY scripts/murfot_soder/marknat.py || exit 1
if [ "$LAGE" != nej ]; then
  $PY scripts/tally/ground.py $G > "$UT_/mark-$G.log" 2>&1 || { tail -8 "$UT_/mark-$G.log"; echo "KLAR FEL mark"; exit 1; }
  [ "$LAGE" = hel ] && FLAG= || FLAG=$LAGE
  $B scripts/tally/pack.py -- --fronts $G $FLAG > "$UT_/pack-$G.log" 2>&1 || { tail -25 "$UT_/pack-$G.log"; echo "KLAR FEL"; exit 1; }
  grep "packed\|rror" "$UT_/pack-$G.log"
fi
[ -f "$WALL/wall_build.py" ] && MUR="--citywall $WALL" || { MUR=; echo "utan stadsmur: $WALL saknas"; }
STEN=; [ -f "$TEX/wall_stone_0.png" ] && STEN="--stone $TEX/wall_stone_0.png --wall $TEX/wall_stone_0.png"
$B scripts/tally/look.py -- "$UT_/bilder/$UT" "$@" --street $G --around 75 ${HALV---half} $STEN --hour ${T:-12} $MER --tex "$TEX" --city ${STAD:-terraces} --ground "$UT_/mark-$M.npz" --red no $MUR > "$UT_/look-$G.log" 2>&1 || { tail -25 "$UT_/look-$G.log"; echo "KLAR FEL"; exit 1; }
grep "drew\|rror" "$UT_/look-$G.log"; echo "KLAR $G $(date +%H:%M:%S)"
