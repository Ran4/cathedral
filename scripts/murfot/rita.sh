#!/bin/bash
# Packar sträckor av ringgatan och ritar dem i Blender. Körs från repots rot.
#   scripts/murfot/rita.sh lista wall_moulds wall_kiln      packar utkast och ritar alla vyer i halv storlek
#   scripts/murfot/rita.sh hel wall_moulds=kvO03,valsprak   ritar bara, i hel storlek
#   scripts/murfot/rita.sh packa wall_moulds ...            slutlig packning, utan --draft
# Vyerna står i indata/vyer.json. Bilder och loggar hamnar i scripts/murfot/ut (inte i git).
# Före första gången: se README.md, "Förbered".
set -u
cd "$(dirname "$0")/../.."
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
H=scripts/murfot; U=$H/ut; mkdir -p $U
P="uv run --no-project --with numpy --with pillow python"
B="${BLENDER:-blender} --background --threads ${TRADAR:-4} --python-exit-code 7 --python"
WALL=${WALL:-scripts/wall}
mark() { case $1 in wall_moulds|wall_river_gates|wall_leases|wall_low_leases|wall_rakers|wall_bakers|wall_fire) echo ost;; *) echo norr;; esac; }
packa() { $B scripts/tally/pack.py -- --fronts "$@" > $U/pack-$1.log 2>&1 || tail -25 $U/pack-$1.log; grep "packed\|rror" $U/pack-$1.log; }
rita() { # sträcka utmapp storlek vyer
  local g=$1 ut=$2 halv=$3; shift 3
  local mur=(); [ -d "$WALL" ] && mur=(--citywall "$WALL")
  $B scripts/tally/look.py -- $U/$ut $($P $H/vyer.py $g "$@") --street $g --around 75 $halv --tex $U/tex --city terraces --ground $U/mark-$(mark $g).npz --red no "${mur[@]}" > $U/look-$g.log 2>&1 || tail -25 $U/look-$g.log
  grep "drew\|rror" $U/look-$g.log; }
sort=$1; shift
case $sort in
  lista) for g in "$@"; do packa $g --draft; rita $g $g --half; done;;
  packa) for g in "$@"; do packa $g; done;;
  hel) for x in "$@"; do g=${x%%=*}; v=${x#*=}; rita $g $g-hel "" ${v//,/ }; done;;
  *) sed -n 2,7p "$0"; exit 2;;
esac
