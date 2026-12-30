#!/bin/bash
# lista.sh STRACKA [--draft|hel|nej]: ratt mark, soltid och kameror for varje stracka, till rita.sh. 
G=$1; LAGE=${2:---draft}; R=$(dirname "$0")/rita.sh
export T
case $G in
wall_river)   T=9.5;  [ -f "$(dirname "$0")/../../assets/places/wall_loads.bin" ] && export MER='--with wall_loads'; bash $R $G $LAGE syd $G 'S-07=-336,-58.3,180,3,55' 'gallret=-337,-42,80,0,50' 'gallret-nara=-342.6,-41.6,83,2,50' 'cellerna=-338,-33,75,0,62' 'hon=-331,-52,150,-4,60';;
wall_loads)   T=9.5;  export MER='--with wall_river'; bash $R $G $LAGE syd $G 'stallet=-334,-12,78,2,62' 'facket=-337,-11.5,88,0,55' 'bommen=-334,-34,165,4,58' 'bakifran=-332,14,25,2,58';;
wall_barrow)  T=9.5;  bash $R $G $LAGE syd $G 'S-08=-331,1,190,0,55' 'huset=-330.5,11,130,-2,55' 'bortifran=-338,52,5,3,60';;
wall_slips)   T=15.0; bash $R $G $LAGE nord $G 'N-01=322,300,20,-2,62' 'skyltarna=318.5,297,-80,-5,58' 'linet=319,284,-92,-6,60' 'linet-kant=328,276,-150,-12,55' 'rutorna=319.5,272,-85,-6,60';;
wall_sacks)   T=15.0; export MER='--with wall_slips'; bash $R $G $LAGE nord $G 'sackarna=320,291,8,5,56' 'under=321,268,20,12,66' 'bortifran=324,206,172,4,58' 'tapporna=317,236,-75,-5,62';;
wall_bark)    T=9.5;  bash $R $G $LAGE syd $G 'S-04=-336,-196,8,2,60' 'kvarnen=-334,-200,-42,0,58' 'oket=-329.5,-203,-28,-2,55' 'fran-soder=-331,-258,176,2,58';;
wall_shores)  T=17.6; bash $R $G $LAGE vast $G 'V-03=128,333.5,-88,6,58' 'inunder=136,334,-90,14,64' 'avtalet=139.5,333.5,-85,22,40' 'fran-norr=192,333.5,90,5,58' 'tavlan=140.6,334.6,-90,43,34';;
wall_boat)    T=9.5;  bash $R $G $LAGE syd $G 'S-02=-322,-300,-13,4,52' 'under=-323,-318,-85,8,68' 'sida=-308.5,-318,88,5,62' 'fran-soder=-317,-341,175,4,56';;
wall_saddles) T=9.0;  bash $R $G $LAGE vast $G 'V-05=62,333.6,82,0,58' 'sadlarna=20.6,334.6,0,-2,60' 'kroken=24.3,333.4,0,6,42' 'bogtran=42,334.2,0,-3,60';;
wall_stair)   T=17.6; bash $R $G $LAGE vast $G 'trappan=236,331,-90,5,60' 'tappan=276,328,-125,-3,60';;
wall_watch)   T=9.5;  bash $R $G $LAGE syd $G 'trappan=-338,-176,170,6,60' 'fran-porten=-341,-128,8,4,58';;
wall_reed)    T=9.5;  bash $R $G $LAGE syd $G 'hornet=-303,-440,150,2,62';;
wall_yarn)    T=9.5;  bash $R $G $LAGE syd $G 'gatan=-337,68,175,4,60';;
wall_byre)    T=9.5;  bash $R $G $LAGE syd $G 'gatan=-338,140,172,2,60';;
wall_corner)  T=9.5;  bash $R $G $LAGE syd $G 'gatan=-324,287,170,2,60';;
wall_west)    T=17.6; bash $R $G $LAGE vast $G 'gatan=-321,330,-88,2,60';;
wall_mended)  T=17.6; bash $R $G $LAGE vast $G 'gatan=-257,331,-88,4,60';;
wall_alley)   T=17.6; bash $R $G $LAGE vast $G 'gatan=-195,331,-88,4,60';;
wall_ovens)   T=17.6; bash $R $G $LAGE vast $G 'gatan=-96,333,-85,1,60';;
*) echo "okand $G"; exit 2;;
esac
