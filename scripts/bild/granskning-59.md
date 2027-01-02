# Domen över bygge 59

2027-01-02. Alla 1 068 bilder är sedda: 863 i `252b26a4` (del 1) och 205 till i `92de326a` (del 2 och 3), i `scripts/bild/natten-59/ut/bilder` på `claude/project-thread-crqpga`. Koden i bilderna är `037416e1`. Det som ska rättas läggs ovanpå develop, `88057a07`. Jag har bara tittat, räknat och läst kod. Inget är rättat av mig.

**Domen: 59 kan ligga kvar i develop.** Inget i bilderna är trasigt så att spelet inte går att spela.

- **Fel 1 till 4 kommer från del 1.** De är rättade på `claude/project-thread-v9g9it` (`cd64959d`), men inte sedda i spelet och inte inne i develop.
- **Fel 5 är nytt från del 2** och rättas inte av den grenen: den hårda kanten mot himlen syns i de två stilarna också i torrt väder.
- **De glesa väggarna: nej.** De sparar ingen tid.
- Del 3, tyget, är godkänd.

## Ska rättas, de värsta först

### 1. Wool Gate: fällgallret går rakt genom kartan
- **Ser man:** när gallret är nere eller på halva vägen sticker det genom tavlan "Road Supply Routes" på norra väggen i porten. Uppe på dagen syns spåret som ett svart streck ovanför och under tavlan.
- **Bilder:** `portar-dag-nere-klattrande/wool-nara`, `wool-ut-nara`, `portar-dag-nere-platt/wool-nara`, `portar-dag-halv-klattrande/wool-ut-nara`, `portar-natt-klattrande/wool-nara`, `portar-rop-*/rop-wool-1-nere`, `dag-platt/alltid-karta-wool`.
- **Orsak, läst i koden:** tavlan går från z 354,02 till 359,98 (`src/city/route_boards.rs`, mitt 357,00). Gallret står på z 358,3 och når in till x -17,5 (`src/city/gates/grates.rs`). Det skär tavlan 1,3 m från mitten. Båda är likadana i develop.
- **Rättat i `778e878a`, inte sett:** mitten ligger på z 350,35, och ett prov gäller alla tavlor och galler.
- **Förslag från del 1:** flytta tavlan och dess lykta inåt staden, mittpunkten till högst z 355,1. Lägg till ett prov som säger att ingen tavla står i ett galler eller ett spår.

### 2. Soluret visar ingen tid
- **Ser man:** stavens skugga saknas klockan 12 och 15, fast solen lyser på tavlan. Klockan 9 ligger hela tavlan i skugga, fast den har ett streck för 9. Huset är `omb_f0404`.
- **Bilder:** `solur-klattrande/solur-09`, `solur-12`, `solur-15`, `nya-eftermiddag-klattrande/solur`.
- **Orsak, funnen av tråden som rättar:** staven låg i partiet "dark", och inget i det kastar skugga (`src/city/fronts.rs`). Min gissning att den var för tunn var fel.
- **Rättat i `2d57e39f`, inte sett:** staven är av ek, 38 mm, och strecken går bara från 10 till 16.

### 3. Dimma uppifrån i Målad kalk och Blyglas
- **Ser man:** från ett torn eller över taken blir marken ett blekt fält med en rak, hård kant mot himlen. I Original tonar staden bort mjukt. Körplanen säger att kanten inte får finnas.
- **Bilder:** `stil-dimma/tornet-g`, `tornet-k`, `495-over-taken-g`, `495-over-taken-k`. Jämför med `tornet-o` och `495-over-taken-o`. Nere på gatorna är dimman rätt i båda stilarna.
- **Orsak, läst i koden:** `fog_response` i `src/weather/render.rs` ger längre sikt ju högre kameran är, från 12 till 50 m. `thickness()` i `assets/shaders/art_style.wgsl` räknar sikt över 180 till 255 m som torrt väder och slutar då tona. Båda är likadana i develop.
- **Rättat för dimma i `3071a7d8`, inte sett:** shadern får vädrets sikt nere på gatan. För torrt väder, se fel 5.

### 4. Nästan vita rutor i markiserna
- **Ser man:** underifrån i eftermiddagssol har markiserna fyrkanter som lyser nästan vita, som hål i tyget. Uppifrån på dagen är samma slags rutor mörkare än tyget. Ljuset ser alltså ut att ligga på fel sida av dem.
- **Bilder:** `eftermiddag-klattrande/cut-sol`, `cut-syd-sol`, `tally-sol`. Uppifrån: `nya-egna-klattrande/fargat-tyg`.
- **Också i del 3:** samma rutor i den platta staden (`tyg-eftermiddag-platt/cut-sol`, `cut-syd-sol`, `tally-sol`) och svagare i mulet och regn (`cut-under`).
- **Orsak, funnen av tråden som rättar:** varje tyg är två ark med 12 mm emellan, vikta längs olika diagonaler, så att de går igenom varandra.
- **Rättat i `9df90536`, inte sett:** båda viks lika när filen läses.

### 5. Nytt: hård kant mot himlen i stilarna också i torrt väder
- **Ser man:** från höjden slutar staden i Målad kalk och Blyglas i ett blekt fält med en rak kant mot himlen. I Original syns ingen kant alls.
- **Bilder:** `stil-kvall/495-over-taken-k` och `-g` (brutet väder, 18:05, 31 m upp) är värst. Svagare, för katedralen skymmer, i `stil-storlek-*/362-stallningen-k` och `-g` (klart, 12:05, 28 m upp).
- **Mätt över kanten, rött av 255:** i kvällsbilden Original 178 till 175, kalk 172 till 235, glas 202 till 231. Mitt på dagen Original 177 till 177, kalk 175 till 224, glas 201 till 225.
- **Orsak, läst i koden:** längst bort har spelets dimma redan gett marken himlens färg. I torrt väder är `thick` 0 och `clear` 1 i `assets/shaders/art_style.wgsl`, så shadern målar den marken som sten och gör den ljusare. Himlen går en annan väg.
- **Varför rättningen av fel 3 inte räcker:** där står att inget ändras i torr luft. Klart och brutet väder har minst 300 m sikt, över gränsen på 255 m.
- **Förslag, inte prövat:** låt målningen gå över i luftens färg där spelets dimma nästan helt har tagit marken, i alla väder, men bara så långt bort att gator och tak inte ändras.
- **Var det märks:** från tak och torn, i luften och troligen från gången på stadsmuren. Nere på gatorna skymmer husen kanten. Felet är äldre än 59.

## Smått

6. **Siktet såg ut att se genom en stängd dörr.** `hemdorren-klattrande/hem-27` och `hem-28` erbjuder "a stranger (id p006i) · Right click to offer chalk pen". Det var inte dörren: hen gick 30 cm bakom spelarens rygg. Rättat i `dabc4f4c`.
7. **Två gator i öster är nästan mörka på kvällen.** `nya-kvall-klattrande/kvall-gata-east-wall-lower-1` (19:41) har inget tänt fönster på fem eller sex hus, `kvall-gata-east-residential-2-2` (19:40) ett svagt långt bort. Körplanen kallar en gata utan ljus för ett fel, och regeln om skrivarna (`clerks` i `src/city/window_candles.rs`) ger ett ljus per tre mörka gavlar. Regeln gör som den ska: fönstret som lyser sitter snett från kameran. Ljusare gator är en smaksak (`DARK_GABLES`).
8. **Spåren för gallren i Wool Gate och Harne Gate är becksvarta** och ser ut som fristående stolpar: `dag-platt/wool-nara`, `wool-ut-nara`, `harne-ut-nara`. Rättat till stenfärg i `af0eef91`.
9. **Ett bälte står ut från midjan** på vänster sida: `nya-folk-klattrande/gar-4-a`, `gar-4-b`.
10. **Gången i Reed Postern är nästan helt svart på natten.** Man ser inte dörren man står vid: `portar-rop-*/natt-7` till `natt-9`, `portar-natt-*/reed-dorren`. Lyktan man bär i 60 kan räcka. Se efter i den nattens bilder.
11. **Ett knä av ek sticker genom en markis på Wickmarket**, och en bit av stången i framkanten: `tyg-middag-klattrande/wick-sol`, `tyg-mulet-klattrande/wick`. Troligen det i mitten under utsprånget (`brackets` i `tall()`, `scripts/wickmarket/east.py`), som går upp genom duken på raden `k.awning` i samma hus. Äldre än 59.
12. **I 1280x720 ligger rutor över varandra:** röstrutan nere till vänster under raden INVENTORY, och klockan över titelrutan (`stil-storlek-1280x720`, alla stilar). I 2560x1440 är det rätt.

## Smak, inget fel
- Burspråket `karnap` är beställt vitt men läses som svart på dagen, för bara ramarna är vita. På kvällen är det fint.
- I Blyglas ritas fogar stora som stenar på kläderna på nära håll (`stil-dag/lise-copp-g`, `ilse-g`). Ansikten och händer går att läsa.
- Rummet bakom den öppnade hemdörren är slätt orange utan puts.

## Stora kala väggar
Hus utan egen front, som ingen har beställt: `gata-cut-south-mid-2`, `gata-west-residential-1-2`, `gata-west-residential-1-3`, `gata-wick-north-3`, `gata-river-ward-cross-2` (i den platta staden ett stenhus utan ett enda fönster), `gata-weigh-north-lane-1`, `gata-west-cut-link-2`, `gata-stone-west-spur-1`. I del 1 skrev jag att de hörde till de glesa väggarna. Det var fel: de glesa väggarna är en mätning av fart, se nedan.

## Godkänt i del 1
- **De nya husen och gatorna:** alla egna saker sitter på husen, ingen svävar. Alla bytespar är lika på båda sidor om bytet, också portarna på natten.
- **Portarna:** gallren och dörren i Reed Postern går upp och ner när de ska, ropen och raderna på skärmen är rätt, och man blir insläppt i båda städerna. Ingen står i ett blad eller i en eld.
- **Folket:** mjuka knän, hela händer, ingen ljus kant i nacken, inga ben genom tyget.
- **Genomlyst tyg:** duken lyser och skuggan av nocken syns på den, som beställt.
- **Regn:** slutar under taken och utsprången, och stänket ligger på Ilvanes skiffer.
- **Katedralen grövre på håll:** tio par, högst 0,17 procent av bildpunkterna skiljer sig synligt.
- **Stilarna i övrigt:** Ö går runt rätt, chatten tar emot "öl Örebro", fogarna ligger still på väggen när man går, och regnet är ljust mot väggen.
- **Småfelen från 55 är rättade:** strävan på 93 och 97 m, kranarna vid Chain Bridge på 97 och 103 m, broarna över gränderna, linet i skymning, lyktorna i Tanners' Slip efter 21.

## Godkänt i del 2 och 3
- **Katedralen grövre på håll, morgon, kväll och i den platta staden:** 24 par, och jag ser ingen skillnad i något. Högst 0,24 procent av bildpunkterna skiljer sig synligt.
- **Stilarna i duggregn, på kvällen och natten:** regnet är svagt, månen och natthimlen saknar rutnät, och ljuset inne på krogen är varmt. Kvällen har fel 5.
- **Två storlekar:** samma bild i 1280x720 och 2560x1440, med rena kantlinjer.
- **Loggarna:** inget fel från någon shader i de nya mapparna och stilmapparna.
- **Tyget i sol, mulet och regn, och på kvällen:** duken lyser i sin egen färg, skuggan av nocken syns på den, tvätten i skugga lyser inte, madrasserna är som förut, och duken över en lykta är varm. I regn är den mörk. Lika bra i den platta staden.
- **Fanorna:** lyser lite mer mot solen, och märket är rättvänt.
- **Styrkan i tyget:** behåll 0,4. Med 0,3 syns skillnaden knappt på tjockt tyg, och med 0,55 blir lakan och segel nästan vita.
- **Dörren i Reed Postern klockan 21:** står på glänt i första bilden och är stängd i nästa. Om den rycker går inte att se, för bara en bild togs medan den rörde sig.

Inte fotograferat: bytet på 250 m mellan fin och grov katedral medan man går.

## De glesa väggarna: nej
Regnets märken under fönstren lämnas bort på mer än 190 m (`CATHEDRAL_FAR_WALLS=1`). Det är en mätning, inga bilder. På åtta ställen gav det 0,01 ms i mitten och som mest 0,12 ± 0,12 ms. Planen kräver 0,1 ms. Slå inte på det, och ta gärna bort spaken och `without_runs` i `src/city/gator.rs`. Ur `siffror-glesa.md`.

## Farten
**Bilden:** hindrar inget. 59 mot 55 på 52 ställen: i mitten 0,02 ms mer per bild. Tre ställen låg över gränsen 0,2 ms, men omkörningen gav högst 0,05 ms mer på dem. Kvar att se på är `gata-east-wall-lower-1`, +0,17 ± 0,08 ms, och `tapporna`, +0,23 ± 0,15 ms, som är osäkert.

**Starten är över körplanens gräns:** 7,46 s mot 7,24 s, alltså 0,22 s längre, och gränsen är 0,1 s. Den hindrar inte spelet, och tråden som rättar har sett var tiden går: 0,1 s för 98 MB fler meshar och 0,1 s för sex fler program, som bara byggs vid en ny versions första start.

Ur `siffror-fart.md` och `siffror-vem.md` på samma gren.

**Stilarna:** målningen tar 0,05 till 0,09 ms av grafikkortet i 1280x720 och 0,22 till 0,32 ms i 2560x1440, Blyglas mest. Körplanen sätter ingen gräns. Ur `stil-fart-*`, två körningar var.
