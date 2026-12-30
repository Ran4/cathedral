#!/bin/bash
# Packar sträckor av ringgatan och ritar dem i Blender. Körs från repots rot.
#   scripts/murfot/rita.sh lista wall_moulds wall_kiln      packar utkast och ritar alla vyer i halv storlek
#   scripts/murfot/rita.sh hel wall_moulds=kvO03,valsprak   ritar bara, i hel storlek
#   scripts/murfot/rita.sh packa wall_moulds ...            slutlig packning, utan --draft
#   CITY=level scripts/murfot/rita.sh hel wall_moulds=      den platta staden, alla vyer
#   FAR=yes scripts/murfot/rita.sh hel ...              den enkla formen; hamnar i wall_...-hel-far. VYER=fil.json: egna vyer
#   scripts/murfot/rita.sh fotter wall_moulds ...           räcker det som står på marken ner till den (feet.py), efter packa
# Vyerna står i indata/vyer.json. Bilder och loggar hamnar i scripts/murfot/ut (inte i git).
# Sträckorna kan ritas samtidigt i flera processer, med TRADAR=1 eller 2 för var och en.
# Före första gången: se README.md, "Förbered".
set -u
cd "$(dirname "$0")/../.."
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
H=scripts/murfot; U=$H/ut; mkdir -p $U
P="uv run --no-project --with numpy --with pillow python"
B="${BLENDER:-blender} --background --threads ${TRADAR:-4} --python-exit-code 7 --python"
WALL=${WALL:-scripts/wall}
CITY=${CITY:-terraces}; FAR=${FAR:-}
mark() { case $1 in wall_moulds|wall_river_gates|wall_leases|wall_low_leases|wall_rakers|wall_bakers|wall_fire) echo ost;; *) echo norr;; esac; }
packa() { $B scripts/tally/pack.py -- --fronts "$@" > $U/pack-$1.log 2>&1 || tail -25 $U/pack-$1.log; grep "packed\|rror" $U/pack-$1.log; }
rita() { # sträcka utmapp storlek vyer
  local g=$1 ut=$2 halv=$3; shift 3
  local mur=(); [ -d "$WALL" ] && mur=(--citywall "$WALL")
  local jord=(); [ "$CITY" = terraces ] && jord=(--ground $U/mark-$(mark $g).npz)
  local logg=$U/look-$g-$CITY${FAR:+-$FAR}.log; [ "$FAR" = yes ] && ut=$ut-far
  $B scripts/tally/look.py -- $U/$ut $(CITY=$CITY $P $H/vyer.py $g "$@") --street $g --around 75 $halv --tex $U/tex --city $CITY "${jord[@]}" --red no ${FAR:+--far $FAR} "${mur[@]}" > $logg 2>&1 || tail -25 $logg
  grep "drew\|rror" $logg; }
sort=$1; shift
case $sort in
  lista) for g in "$@"; do packa $g --draft; rita $g $g --half; done;;
  packa) for g in "$@"; do packa $g; done;;
  fotter) uv run --script scripts/tally/feet.py "$@";;
  hel) for x in "$@"; do g=${x%%=*}; v=${x#*=}; rita $g $g-hel "" ${v//,/ }; done;;
  *) sed -n 2,11p "$0"; exit 2;;
esac
