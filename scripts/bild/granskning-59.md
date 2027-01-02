# Domen över bygge 59, bilddel 1

2027-01-02. Alla 863 bilder i commit `252b26a4` (`scripts/bild/natten-59/ut/bilder`) är sedda. Koden i bilderna är `037416e1`. Det som ska rättas läggs ovanpå develop, `88057a07`. Jag har bara tittat, räknat och läst kod. Inget är rättat.

**Domen: 59 kan ligga kvar i develop.** Inget i bilderna är trasigt så att spelet inte går att spela. Fyra fel ska rättas, det första syns varje natt i båda städerna. Resten är smått.

## Ska rättas, de värsta först

### 1. Wool Gate: fällgallret går rakt genom kartan
- **Ser man:** när gallret är nere eller på halva vägen sticker det genom tavlan "Road Supply Routes" på norra väggen i porten. Uppe på dagen syns spåret som ett svart streck ovanför och under tavlan.
- **Bilder:** `portar-dag-nere-klattrande/wool-nara`, `wool-ut-nara`, `portar-dag-nere-platt/wool-nara`, `portar-dag-halv-klattrande/wool-ut-nara`, `portar-natt-klattrande/wool-nara`, `portar-rop-*/rop-wool-1-nere`, `dag-platt/alltid-karta-wool`.
- **Orsak, läst i koden:** tavlan går från z 354,02 till 359,98 (`src/city/route_boards.rs`, mitt 357,00). Gallret står på z 358,3 och når in till x -17,5 (`src/city/gates/grates.rs`). Det skär tavlan 1,3 m från mitten. Båda är likadana i develop.
- **Förslag:** flytta tavlan och dess lykta inåt staden, mittpunkten till högst z 355,1. Lägg till ett prov som säger att ingen tavla står i ett galler eller ett spår.

### 2. Soluret visar ingen tid
- **Ser man:** stavens skugga saknas klockan 12 och 15, fast solen lyser på tavlan. Klockan 9 ligger hela tavlan i skugga, fast den har ett streck för 9. Huset är `omb_f0404`.
- **Bilder:** `solur-klattrande/solur-09`, `solur-12`, `solur-15`, `nya-eftermiddag-klattrande/solur`.
- **Trolig orsak, inte prövad:** staven är 4,8 cm tjock och 0,60 m lång (`sundial()` i `scripts/tally/eastside.py`) och kan vara för tunn för solens skuggkarta. Takets skugga syns på samma tavla.
- **Förslag:** låt spelet måla skuggan efter klockan, eller gör staven grövre och pröva i bild. Ta bort strecket för 9 om solen inte når dit.

### 3. Dimma uppifrån i Målad kalk och Blyglas
- **Ser man:** från ett torn eller över taken blir marken ett blekt fält med en rak, hård kant mot himlen. I Original tonar staden bort mjukt. Körplanen säger att kanten inte får finnas.
- **Bilder:** `stil-dimma/tornet-g`, `tornet-k`, `495-over-taken-g`, `495-over-taken-k`. Jämför med `tornet-o` och `495-over-taken-o`. Nere på gatorna är dimman rätt i båda stilarna.
- **Orsak, läst i koden:** `fog_response` i `src/weather/render.rs` ger längre sikt ju högre kameran är, från 12 till 50 m. `thickness()` i `assets/shaders/art_style.wgsl` räknar sikt över 180 till 255 m som torrt väder och slutar då tona. Båda är likadana i develop.
- **Förslag:** ge shadern vädrets dimma för sig, så att den tonar också när sikten är lång.

### 4. Nästan vita rutor i markiserna
- **Ser man:** underifrån i eftermiddagssol har markiserna fyrkanter som lyser nästan vita, som hål i tyget. Uppifrån på dagen är samma slags rutor mörkare än tyget. Ljuset ser alltså ut att ligga på fel sida av dem.
- **Bilder:** `eftermiddag-klattrande/cut-sol`, `cut-syd-sol`, `tally-sol`. Uppifrån: `nya-egna-klattrande/fargat-tyg`.
- **Vad jag vet:** de är lika ljusa med och utan genomlyst tyg (`tyg-eftermiddag-klattrande-fore`), så det ljuset är inte orsaken. I tre av gatornas packar jag räknade igenom ligger ingen triangel åt fel håll. **Orsaken har jag inte hittat.**
- **Förslag:** leta upp var rutorna kommer ifrån. Är de lappar ska de vara lite mörkare än duken underifrån, inte ljusare.

## Smått

5. **Siktet ser genom en stängd dörr.** `hemdorren-klattrande/hem-27` och `hem-28` erbjuder "a stranger (id p006i) · Right click to offer chalk pen" genom den stängda dörren.
6. **Två gator i öster är nästan mörka på kvällen.** `nya-kvall-klattrande/kvall-gata-east-wall-lower-1` (19:41) har inget tänt fönster på fem eller sex hus, `kvall-gata-east-residential-2-2` (19:40) ett svagt långt bort. Körplanen kallar en gata utan ljus för ett fel, och regeln om skrivarna (`clerks` i `src/city/window_candles.rs`) ska ge ett ljus per tre mörka gavlar. Varför det inte syns har jag inte sett efter.
7. **Spåren för gallren i Wool Gate och Harne Gate är becksvarta** och ser ut som fristående stolpar: `dag-platt/wool-nara`, `wool-ut-nara`, `harne-ut-nara`. En mörk stenfärg räcker.
8. **Ett bälte står ut från midjan** på vänster sida: `nya-folk-klattrande/gar-4-a`, `gar-4-b`.
9. **Gången i Reed Postern är nästan helt svart på natten.** Man ser inte dörren man står vid: `portar-rop-*/natt-7` till `natt-9`, `portar-natt-*/reed-dorren`. Lyktan man bär i 60 kan räcka. Se efter i den nattens bilder.

## Smak, inget fel
- Burspråket `karnap` är beställt vitt men läses som svart på dagen, för bara ramarna är vita. På kvällen är det fint.
- I Blyglas ritas fogar stora som stenar på kläderna på nära håll (`stil-dag/lise-copp-g`, `ilse-g`). Ansikten och händer går att läsa.
- Rummet bakom den öppnade hemdörren är slätt orange utan puts.

## Stora kala väggar
Till de glesa väggarna, som kommer i en egen bilddel: `gata-cut-south-mid-2`, `gata-west-residential-1-2`, `gata-west-residential-1-3`, `gata-wick-north-3`, `gata-river-ward-cross-2` (i den platta staden ett stenhus utan ett enda fönster), `gata-weigh-north-lane-1`, `gata-west-cut-link-2`, `gata-stone-west-spur-1`.

## Godkänt
- **De nya husen och gatorna:** alla egna saker sitter på husen, ingen svävar. Alla bytespar är lika på båda sidor om bytet, också portarna på natten.
- **Portarna:** gallren och dörren i Reed Postern går upp och ner när de ska, ropen och raderna på skärmen är rätt, och man blir insläppt i båda städerna. Ingen står i ett blad eller i en eld.
- **Folket:** mjuka knän, hela händer, ingen ljus kant i nacken, inga ben genom tyget.
- **Genomlyst tyg:** duken lyser och skuggan av nocken syns på den, som beställt.
- **Regn:** slutar under taken och utsprången, och stänket ligger på Ilvanes skiffer.
- **Katedralen grövre på håll:** tio par, högst 0,17 procent av bildpunkterna skiljer sig synligt.
- **Stilarna i övrigt:** Ö går runt rätt, chatten tar emot "öl Örebro", fogarna ligger still på väggen när man går, och regnet är ljust mot väggen.
- **Småfelen från 55 är rättade:** strävan på 93 och 97 m, kranarna vid Chain Bridge på 97 och 103 m, broarna över gränderna, linet i skymning, lyktorna i Tanners' Slip efter 21.

## Farten
**Bilden:** hindrar inget. 59 mot 55 på 52 ställen: i mitten 0,02 ms mer per bild. Tre ställen låg över gränsen 0,2 ms, men omkörningen gav högst 0,05 ms mer på dem. Kvar att se på är `gata-east-wall-lower-1`, +0,17 ± 0,08 ms, och `tapporna`, +0,23 ± 0,15 ms, som är osäkert.

**Starten är över körplanens gräns:** 7,46 s mot 7,24 s, alltså 0,22 s längre, och gränsen är 0,1 s. Den hindrar inte spelet, men någon bör se var tiden går med `scripts/perf_start.py --steps`.

Ur `siffror-fart.md` och `siffror-vem.md` på samma gren.

## Inte med i del 1
Stilarna på kvällen, natten och i två storlekar, tyget mitt på dagen och i den platta staden, och de glesa väggarna. De döms när del 2 och 3 är pushade.
