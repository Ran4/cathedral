#!/usr/bin/env bash
# Lägger in ett färdigbyggt spel i provspelets mapp, med startaren och anvisningen från samma version.
#   bash byt_program.sh JOBB [BEVISMAPP]         ur ett av integrs jobb, till exempel 29a2-bygge
#   bash byt_program.sh --trad TRÄD [PROGRAM]    ur ett träd som är byggt där det ligger
# JOBB är jobbets mapp under integr/plan. BEVISMAPP behövs bara om den inte heter vertikalitet-JOBB.
# PROGRAM är TRÄD/target/debug/cathedralbevy om inget annat sägs.
# Kör prova.sh med samma ord först, och byt bara om den blir grön.
set -euo pipefail
umask 077
hjalp() { echo "Så här: bash byt_program.sh JOBB [BEVISMAPP], eller --trad TRÄD [PROGRAM]"; exit 2; }
har=$(dirname "$(realpath -e "${BASH_SOURCE[0]}")")
yta=${PROVSPEL_YTA:-/home/ran/tmp/cathedralbevy}
egna=${PROVSPEL_EGNA:-/home/ran/src/rust/cathedralbevy}
hem=${PROVSPEL:-$yta/provspel}
[[ $hem == "$yta"/* && $hem != *..* ]] || { echo "Provspelets mapp ska ligga under $yta."; exit 1; }

if [[ ${1:-} == --trad ]]; then
    [[ $# -eq 2 || $# -eq 3 ]] || hjalp
    trad=$(realpath -e "$2")
    bin=$(realpath -e "${3:-$trad/target/debug/cathedralbevy}")
    namn=$(basename "$trad")
    revision=$(git -C "$trad" rev-parse HEAD 2> /dev/null || echo okänd)
    plats=$trad
    summa=$(sha256sum "$bin" | cut -d' ' -f1)
    # Filerna i ett träd som någon arbetar i kan ändras, så de kopieras.
    kopiera=(cp -a)
else
    [[ $# -eq 1 || $# -eq 2 ]] || hjalp
    integr="$yta/underlag/evidence/integr"
    namn=$1
    plan=$(realpath -e "$integr/plan/$namn")
    bevis=$(realpath -e "${2:-$integr/bevis/vertikalitet-$namn}")
    [[ $plan == "$integr"/plan/* && $bevis == "$integr"/bevis/* ]]
    trad="$plan/trad"
    bin="$bevis/spel/cathedralbevy"
    revision=$(cat "$plan/revision.txt")
    # Den mapp där jobbet byggde, inte den där jobbets källor ligger.
    plats=$(sed -n 's/^tree=//p' "$plan/jobb.sh" | head -1)
    summa=$(cut -d' ' -f1 "$bevis/spel/program.sha256" | head -1)
    # Ett jobbs filer ändras aldrig. Hårda länkar tar ingen plats, och ligger kvar om jobbet städas.
    kopiera=(cp -al)
fi
printf '%s  %s\n' "$summa" "$bin" | sha256sum --quiet --check
[[ ($plats == "$yta"/* || $plats == "$egna") && $plats != *..* ]] || { echo "Programmet är byggt i $plats, och det klarar inte spela.sh."; exit 1; }
# Mappen är inbyggd i programmet. Stämmer den inte hittar spelet varken assets eller sin sparmapp.
grep -aFq "$plats" "$bin" || { echo "Programmet är inte byggt i $plats."; exit 1; }
# Texten finns också i ett program från en mapp bredvid vars namn börjar likadant.
for annan in "$plats"?*/; do
    [[ -d $annan ]] || continue
    ! grep -aFq "${annan%/}" "$bin" || { echo "Programmet är byggt i ${annan%/}, inte i $plats."; exit 1; }
done

# Aldrig medan någon spelar: då försvinner assets under fötterna på spelet.
command -v pgrep > /dev/null
if pgrep -f -- "$hem/program/cathedralbevy" > /dev/null; then
    echo "Provspelet är igång. Inget är bytt. Försök igen när det är avslutat."
    exit 3
fi

ny="$hem/program.ny"
mkdir -p "$hem"
rm -rf -- "$ny"
mkdir "$ny"
"${kopiera[@]}" "$bin" "$ny/cathedralbevy"
"${kopiera[@]}" "$trad/assets" "$trad/lore" "$trad/default_config.ron" "$ny/"
printf 'jobb=%s\nrevision=%s\nplats=%s\nsha256=%s\ninlagt=%s\n' \
    "$namn" "$revision" "$plats" "$summa" "$(date '+%Y-%m-%d %H:%M')" > "$ny/INFO"
rm -rf -- "$hem/program.gammalt"
[[ ! -e $hem/program ]] || mv "$hem/program" "$hem/program.gammalt"
mv "$ny" "$hem/program"
rm -rf -- "$hem/program.gammalt"
for fil in spela.sh SA_PROVAR_DU_NYA_STADEN.md; do
    cp "$har/$fil" "$hem/$fil.ny"
    mv "$hem/$fil.ny" "$hem/$fil"
done
chmod u+x "$hem/spela.sh"
cat "$hem/program/INFO"
