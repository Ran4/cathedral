#!/bin/bash
# scripts/maren/allt.sh UTMAPP STAD SOL "platser" draft|full|nej [nara|alla]
# Packar varje plats (draft: grov skugga) och ritar den till scripts/maren/ut/UTMAPP. STAD: terraces eller level. SOL: noon, lamplight, grey ...,
# eller dag: den timme da solen nar varje plats (norr 9:30, soder 15, oster 17:36).
# Fjarde argumentet "" ger alla sju. Sjatte: "" vyerna langs gatan, nara, alla. Kor scripts/maren/mark.py en gang forst.
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
cd "$(dirname "$0")/../.." || exit 1
declare -A V
V[masons]="m1=332,184,34.3,8,58 m2=330,141,145.6,8,58"
V[kiln]="k1=329,-48,46.5,8,58 k2=322,-90,28.6,8,58 k3=319,-124,36.9,9,58 k4=324,-164,143,8,58"
V[moulds]="f1=142,-446,121.8,9,58 f2=98,-447,-128.3,9,58"
V[river_gates]="t1=-104,-445,113,9,46 t2=-134,-446,132.0,11,58 t3=-176,-442,-121.0,10,58"
V[loads]="l1=-335,-6,-138.0,9,58 l2=-334,8,-175.4,8,58 l3=-316,52,51.6,10,50"
V[sacks]="s1=324,280,166.0,9,58 s2=329,236,36.9,8,58 s3=327,205,141.8,9,58"
V[bark]="b1=-335,-218,-144.0,8,58 b2=-336,-172,-35.5,8,58"
# Nara, rakt mot det som man ska minnas: SJATTE argumentet "nara" ritar de har i stallet, "alla" bada.
declare -A N
N[masons]="mn=329.5,182.2,31.3,10,40"
N[kiln]="kn1=317.8,-88.8,157.8,9,40 kn2=326.6,-54.4,67.8,9,40 kn3=325.3,-97.1,56.1,9,40 kn4=318.5,-151.5,133,9,44"
N[moulds]="fn=131.1,-452.0,156.2,11,42"
N[river_gates]="tn1=-103.5,-442.8,133.8,10,40 tn2=-172.5,-444.5,-134.7,12,46"
N[loads]="ln1=-337.5,5.8,-120.8,12,42 ln2=-323.3,13.4,154.8,9,40"
N[sacks]="sn1=317.6,285.5,-176.1,10,44 sn2=337.4,224.4,85.5,10,40 sn3=331.3,205.0,127.6,9,40"
N[bark]="bn=-337.2,-204.2,-127.2,9,42"
[ "$6" = nara ] && for p in "${!V[@]}"; do V[$p]=${N[$p]}; done
[ "$6" = alla ] && for p in "${!V[@]}"; do V[$p]="${V[$p]} ${N[$p]}"; done
declare -A H=([masons]="noon --hour 9.5" [kiln]="noon --hour 9.5" [sacks]="noon --hour 9.5" [loads]="noon --hour 15" [bark]="noon --hour 15" [moulds]="evening" [river_gates]="evening")
D="--draft"; [ "$5" = full ] && D=""
U=scripts/maren/ut; mkdir -p $U
for p in ${4:-masons kiln moulds river_gates loads sacks bark}; do
  if [ "$5" != nej ]; then blender --background --threads 2 --python-exit-code 7 --python scripts/tally/pack.py -- --fronts across_$p $D > $U/pack-$p.log 2>&1 || tail -12 $U/pack-$p.log; grep packed $U/pack-$p.log; fi
  S=$3; [ "$3" = dag ] && S=${H[$p]}
  G=""; [ "$2" = terraces ] && G="--city terraces --ground $U/mark-across_$p.npz"
  blender --background --threads 2 --python-exit-code 7 --python scripts/maren/look.py -- $U/$1 ${V[$p]} --street across_$p --wood yes $G --sun $S --behind 1.35 --around 80 --tex scripts/maren/indata/tex > $U/look-$p.log 2>&1 || tail -12 $U/look-$p.log
  grep -c drew $U/look-$p.log
done
