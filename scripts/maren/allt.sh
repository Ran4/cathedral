#!/bin/bash
# scripts/maren/allt.sh UTMAPP STAD SOL "platser" draft|full|nej
# Packar varje plats (draft: grov skugga) och ritar den till scripts/maren/ut/UTMAPP. STAD: terraces eller level. SOL: noon, lamplight, grey ...
# Fjarde argumentet "" ger alla sju. Kor scripts/maren/mark.py en gang forst.
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
cd "$(dirname "$0")/../.." || exit 1
declare -A V
V[masons]="m1=332,184,34.3,8,58 m2=330,141,145.6,8,58"
V[kiln]="k1=329,-48,46.5,8,58 k2=322,-90,28.6,8,58 k3=319,-124,36.9,9,58"
V[moulds]="f1=142,-446,121.8,9,58 f2=98,-447,-128.3,9,58"
V[river_gates]="t1=-92,-446,119.7,8,58 t2=-134,-446,132.0,11,58 t3=-176,-442,-121.0,10,58"
V[loads]="l1=-335,-6,-138.0,9,58 l2=-334,8,-175.4,8,58 l3=-329,56,5.7,8,58"
V[sacks]="s1=324,280,166.0,9,58 s2=329,236,36.9,8,58 s3=327,205,141.8,9,58"
V[bark]="b1=-335,-218,-144.0,8,58 b2=-336,-172,-35.5,8,58"
D="--draft"; [ "$5" = full ] && D=""
U=scripts/maren/ut; mkdir -p $U
for p in ${4:-masons kiln moulds river_gates loads sacks bark}; do
  if [ "$5" != nej ]; then blender --background --threads 2 --python-exit-code 7 --python scripts/tally/pack.py -- --fronts across_$p $D > $U/pack-$p.log 2>&1 || tail -12 $U/pack-$p.log; grep packed $U/pack-$p.log; fi
  G=""; [ "$2" = terraces ] && G="--city terraces --ground $U/mark-across_$p.npz"
  blender --background --threads 2 --python-exit-code 7 --python scripts/maren/look.py -- $U/$1 ${V[$p]} --street across_$p --wood yes $G --sun $3 --behind 1.35 --around 80 --tex scripts/maren/indata/tex > $U/look-$p.log 2>&1 || tail -12 $U/look-$p.log
  grep -c drew $U/look-$p.log
done
