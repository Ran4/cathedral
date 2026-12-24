Status: 2026-12-24 · Pågår på `vertical/t10-statyer`. Specen är skriven och dagens siluetter är mätta. Förhandsbilden är nästa steg, ingen Rustkod innan den är sedd.

# Statyerna · The Dawn Bearer och The Seraph

De två bronsstatyerna vid vägen mot katedralen är 30 m höga och syns över taken från halva staden. I dag
är de 900 och 1 416 plana trianglar på en slät ljus sockel. Från gatan ser man varje kant.

Loren (`lore/places/02_canonical_gazetteer.md`, `lore/places/04_routes_and_sightlines.md`) vill att de läses
på två sätt: på håll som siluetter över taken, på nära håll som verkliga ting i mänsklig skala. Barn klättrar
på den nedersta sockeln, pilgrimer möts där. De är inte övernaturliga och är inga kända helgon.

## Vad som är fryst

| Vad | Värde |
|---|---|
| Läge | Dawn Bearer (−72, 190), Seraph (72, 190), på gatans höjd i båda städerna |
| Höjd | 30,0 m till lyktans topp, 29,8 m till Serafens vingspetsar |
| Bredd | högst 10 m (i dag 9,7 och 10,0) |
| Kollision | en låda, ±5,0 × ±4,2 m, 30 m hög. Näten är bakade mot den |
| Riktning | ansiktet mot −Z, mot katedralen |
| Ljus | lyktans punktljus: 90 000 lm, 38 m, utan skugga |

**De vänder ryggen mot pilgrimerna.** Den som kommer från Wool Gate ser vingarna och mantelns baksida först.
Baksidan ska därför vara lika genomarbetad som framsidan.

## Gestalterna

Dagens former är mänskliga i skala 12:1: 21,05 m från fotsula till hjässa är 1,754 m. De modelleras i mänsklig
storlek och skalas upp.

* **Dawn Bearer** går framåt i motvind. Höger arm lyfter lyktan rakt upp, vänster håller undan manteln. Livklädnad
  med skärp, mantel som blåser bakåt, öppet ansikte, uppsatt hår. Två korta vingar med sex stora pennor vardera,
  med spetsarna där de är i dag.
* **Serafen** står stilla med korsade armar. Slöjan täcker hela ansiktet och faller i en spets på bröstet, med en
  smal gyllene springa. Sex vingar: två uppåt runt den brutna glorian, två utåt, två nedåt som en andra mantel.
  Tio gyllene ögon i vingarna.
* **Bronsen** är ärgad: grön där regnet rinner, mörkt brun i vecken, ljusare på kanter, med rinnmärken nedåt.
  Inte svart och inte blank.
* **Socklarna** är tolvsidiga med dagens profil och mått, huggna i block med fogar och lister. Det nedersta steget
  är nött där folk sitter och barn klättrar. Sprickor, mossa i fogarna, fågelspillning under listen och gröna
  rinnmärken av koppar från bronsen.

## Så byggs de

1. **Kroppen** som avståndsfält i numpy, med huvud och bål ur `scripts/figures`.
2. **Tyget** läggs med Blenders tygberäkning över kroppen, i mänsklig storlek. Det ger verkliga veck i stället för
   räfflor. Resultatet blir en volym tillsammans med kroppen.
3. **Fjädrarna** är egna nät i lager: täckfjädrar, armpennor och handpennor, med skaft och svag böjning.
4. **Ljus och ålder** bakas i hörnen: skugga i veck, slitna kanter, rinnmärken. En upprepad textur ger ytan på nära
   håll. Inga stora unika texturer.
5. **Tre nät per staty** efter avstånd, så att den som ser dem över taken inte betalar för fjäderskaften.

## Gränser

* Högst 0,2 ms per bildruta.
* Siluetten jämförs med dagens, framifrån och från sidan: gemensam yta delad med sammanlagd yta. Målet är minst
  0,80 framifrån. Fjäderspetsar, lykta, gloria och axlar ska ligga där de gör i dag.
* Proven i `src/city/monuments.rs` om höjd, bredd och fri väg gäller kvar. Kravet på antal hörn handlar om det gamla
  sättet att bygga och skrivs om till att gälla modellfilen.

## Ordning

1. Förhandsbild på nära håll och på 150 m, bredvid dagens.
2. Rustkod, prov och leverans till integr.
3. Rättelser efter bilderna ur spelet.
