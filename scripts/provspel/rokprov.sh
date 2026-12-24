#!/usr/bin/env bash
# Röktest: startar provspelet dolt, utan ljud, nät och nycklar, i båda städerna. Körs av prova.sh.
# I den nya går spelaren till fots uppför hela den stora trappan från Wickmarket och ner igen, och
# uppför den övre halvan en gång till i ett svep. Spelet sparar vid varje bild, och sparfilen
# säger om spelaren verkligen stod vid foten, mitt i trappan eller på toppen.
# Sist flyttas spelaren långt bort och sparningen laddas. Då ska hen stå där sparningen gjordes.
# Körs inne i byggtjänsten med DISPLAY=:0 WINIT_UNIX_BACKEND=x11 XDG_RUNTIME_DIR=/run/user/1000.
# Prövar också att inget av användarens eget och inget i arbetskopian har ändrats.
set -euo pipefail
umask 077
export HOME="${HOME:-/home/ran}"
hem=${PROVSPEL:-${PROVSPEL_YTA:-/home/ran/tmp/cathedralbevy}/provspel}
egna=${PROVSPEL_EGNA:-/home/ran/src/rust/cathedralbevy}
plats=$(sed -n 's/^plats=//p' "$hem/program/INFO")
ut="$hem/rokprov-$(date '+%Y%m%d-%H%M%S')"
mkdir -p "$ut/arbete/logs"

# Namn, storlek och tid för allt som spelet skulle kunna skriva. Inget innehåll läses.
avtryck() {
    # Tjänstens egen logg under logs/capped_verification växer medan provet går.
    find "$egna"/{saves,logs,config.ron,cathedral_meta.json,prompt_playgound} \
        "$plats"/{saves,logs,config.ron,cathedral_meta.json} \
        -path "$egna/logs/capped_verification" -prune -o -printf '%p\t%s\t%T@\n' 2> /dev/null | LC_ALL=C sort || true
}
avtryck > "$ut/fore.txt"

dag='wait-online; weather clear; key KeyT; sleep 20; key KeyT; key KeyT; sleep 2'
# Varje ben börjar vid trappans fot eller topp. tp slår på flygning och Quote slår av den igen.
# Bilderna heter VÄG-TRAPPA-PLATS. Trappa 1 är den nedre och 2 den övre.
upp='tp -13.2 1 224 -12.1 8; key Quote; sleep 1; shot upp-1-foten; hold KeyW 1.15; sleep 0.5; shot upp-1-mitten; hold KeyW 1.5; sleep 0.5; shot upp-1-toppen'
emellan='tp -9.4 1 205.9 -17.3 4; key Quote; sleep 1; hold KeyW 2.8; sleep 0.5; shot upp-2-foten'
topp='tp -1.4 1 180.4 -1 8; key Quote; sleep 1; hold KeyW 1.5; sleep 0.5; shot upp-2-mitten; hold KeyW 2.2; sleep 0.5; shot upp-2-toppen'
svep='tp -1.4 1 180.4 -1 8; key Quote; sleep 1; hold KeyW 3.6; sleep 0.5; shot svep-2-toppen'
ner='tp -1 1 155.1 179 -8; key Quote; sleep 1; shot ner-2-toppen; hold KeyW 1.6; sleep 0.5; shot ner-2-mitten; hold KeyW 1.5; sleep 0.5; shot ner-2-foten'
sist='tp -9.4 1 205.9 167.9 -8; key Quote; sleep 1; hold KeyW 0.7; sleep 0.5; shot ner-1-mitten; hold KeyW 1.7; sleep 0.5; shot ner-1-foten'
allt="$upp; $emellan; $topp; $svep; $ner; $sist; "
platser=$(grep -oP 'shot \K[a-z0-9-]+' <<< "$allt")
# Spelaren står still vid bilden, så sparfilen strax efter har samma plats.
declare -A vag=([nya]="$(sed -E 's/shot ([a-z0-9-]+)/shot \1; save \1/g' <<< "$allt")" [platt]="")

# Foten och toppen (x z x z) är de två första raderna i terrain/stairs.tsv. Flyttas en av
# trapporna blir provet rött, och då ska både raden här och vägarna ovan ändras.
declare -A trappa=([1]='-12 223 -8.7 207.6' [2]='-0.4 179.2 0.007 156.6')
# lage SPARFIL: x, y och z för spelaren, och om hen flyger. Tomt om filen inte går att läsa.
lage() {
    tail -n +2 "$1" 2> /dev/null | gzip -dc 2> /dev/null |
        jq -r '[.checkpoint.state.world.characters.player.state.position_m[], .host.flying] | @tsv' 2> /dev/null || true
}
# star_ratt NAMN SPARFIL: säger var spelaren stod, och lyckas bara om det är där namnet säger.
star_ratt() {
    local nr var lage
    IFS=- read -r _ nr var <<< "$1"
    lage=$(lage "$2")
    [[ -n $lage ]] || { echo "ROKPROV $1: ingen sparfil att läsa platsen ur"; return 1; }
    # Metrar uppför trappan från foten, och metrar åt sidan från dess mittlinje. Simens y är
    # höjden över gatan, 0,91 för den som står på den.
    LC_ALL=C awk -v namn="$1" -v var="$var" -v trappa="${trappa[$nr]}" '{
        split(trappa, t, " ")
        dx = t[3] - t[1]; dz = t[4] - t[2]; hel = sqrt(dx * dx + dz * dz)
        upp = (($1 - t[1]) * dx + ($3 - t[2]) * dz) / hel
        sida = (($3 - t[2]) * dx - ($1 - t[1]) * dz) / hel
        if (var == "foten") ratt = upp > -15 && upp < 0
        if (var == "mitten") ratt = upp > 1 && upp < hel - 1
        if (var == "toppen") ratt = upp > hel && upp < hel + 15
        ratt = ratt && sida > -4 && sida < 4 && $2 > 0.7 && $2 < 1.1 && $4 == "false"
        printf "ROKPROV %-13s x=%.1f z=%.1f y=%.2f, %.1f m uppför av %.1f: %s\n", namn, $1, $3, $2, upp, hel,
            ratt ? "rätt plats" : "FEL PLATS"
        exit !ratt
    }' <<< "$lage"
}
# samma_plats STAD SPARFIL EFTER: EFTER är sparad när SPARFIL hade laddats.
samma_plats() {
    local fore efter
    fore=$(lage "$2")
    efter=$(lage "$3")
    [[ -n $fore && -n $efter ]] || { echo "ROKPROV $1 laddning: ingen sparfil att läsa platsen ur"; return 1; }
    LC_ALL=C awk -v stad="$1" '{
        ifran = sqrt(($5 - $1) ^ 2 + ($6 - $2) ^ 2 + ($7 - $3) ^ 2)
        ratt = ifran < 0.25 && $4 == "false" && $8 == "false"
        printf "ROKPROV %s laddning: x=%.1f z=%.1f, %.2f m från sparningen: %s\n", stad, $5, $7, ifran,
            ratt ? "rätt plats" : "FEL PLATS"
        exit !ratt
    }' <<< "$fore $efter"
}
fel=0
for val in nya platt; do
    rc=0
    # 40 meter upp i luften, så en laddning som uteblir syns.
    ladda="tp 0 40 200 180 -12; sleep 1; load rok$val; sleep 8"
    PROVSPEL_DOLT=1 PROVSPEL_ARBETE="$ut/arbete" CATHEDRAL_DRIVE_TIMEOUT=900 CATHEDRAL_DRIVE_RES=1920x1080 \
        CATHEDRAL_DRIVE="$dag; shot rok-$val; ${vag[$val]}save rok$val; sleep 8; $ladda; save laddad$val; sleep 8; quit" \
        timeout --kill-after=30 1000 bash "$hem/spela.sh" "$val" > "$ut/$val.log" 2>&1 < /dev/null || rc=$?
    bild=$(find "$ut/arbete/logs" -name "rok-$val.png" -size +0 | head -1)
    if [[ $val == nya ]]; then
        for namn in $platser; do
            [[ -n $(find "$ut/arbete/logs" -name "$namn.png" -size +0) ]] || { echo "ROKPROV $namn: bilden saknas"; fel=1; }
            star_ratt "$namn" "$ut/arbete/saves/terraces/$namn.save" || fel=1
        done
    fi
    nekade=$(sed 's/\x1b\[[0-9;]*m//g' "$ut/$val.log" | grep -cF '[walk]' || true)
    echo "ROKPROV $val nekade steg: $nekade (ska vara 0)"
    [[ $nekade == 0 ]] || fel=1
    undermapp=$([[ $val == nya ]] && echo saves/terraces || echo saves)
    spar="$ut/arbete/$undermapp/rok$val.save"
    echo "ROKPROV $val kod=$rc bild=${bild:-saknas} sparfil=$([[ -s $spar ]] && echo ja || echo nej)"
    [[ $rc == 0 && -n $bild && -s $spar ]] || fel=1
    samma_plats "$val" "$spar" "$ut/arbete/$undermapp/laddad$val.save" || fel=1
    [[ $rc == 0 ]] || echo "ROKPROV $val slutade med: $(tail -1 "$ut/$val.log" | cut -c1-300)"
    # Varje rad som spelet loggar som fel är röd, utom muspekaren och ljuden, som en dold körning
    # alltid klagar på. Bevy spelar vidare när en shader eller en textur saknas.
    rader=$(sed 's/\x1b\[[0-9;]*m//g' "$ut/$val.log" | grep -E ' ERROR |panicked at|Could not parse' |
        grep -vE 'Unable to grab cursor|Could not find an asset loader matching.*sounds/' | cut -c1-300 || true)
    [[ -z $rader ]] || { echo "ROKPROV $val har fel i $ut/$val.log:"$'\n'"$rader"; fel=1; }
done
# Användarens fil kan sakna radbrytning sist. sed lägger till den i läsningen, inte i filen. Raden
# city finns där om någon har ändrat en inställning i spelet, och den ska skilja.
utan_stad() { sed '$a\' "$1" | grep -v '^    city:'; }
kalla="$egna/config.ron"
[[ -r $kalla ]] || kalla="$hem/program/default_config.ron"
skillnad=$(diff <(utan_stad "$kalla") <(utan_stad "$ut/arbete/config.ron") | grep '^[<>]' || true)
stad=$(grep '^    city:' "$ut/arbete/config.ron" || true)
if [[ -z $skillnad && $stad == '    city: "terraces",' ]]; then
    echo "ROKPROV inställningarna är användarens egna, med den nya staden vald"
else
    echo "ROKPROV inställningarna skiljer mot $kalla:"$'\n'"$stad"$'\n'"$skillnad"; fel=1
fi
[[ -r $egna/prompt_playgound/.env ]] && echo "ROKPROV nyckelfilen finns och går att läsa, innehållet är inte läst"
avtryck > "$ut/efter.txt"
if diff "$ut/fore.txt" "$ut/efter.txt" > "$ut/andrat.txt"; then
    echo "ROKPROV inget av användarens eget och inget i $plats har ändrats"
else
    echo "ROKPROV något ändrades under tiden, se $ut/andrat.txt (spelar användaren själv just nu?)"; fel=1
fi
[[ $fel == 0 ]] && echo "ROKPROV=grönt $ut" || echo "ROKPROV=rött $ut"
exit "$fel"
