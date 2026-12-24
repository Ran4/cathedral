Status: 2026-12-24 · Skulpterade, packade och inkopplade på `vertical/t10-statyer`. Formen är godkänd på förhandsbilderna. Inte byggd, inte körd och inte sedd i spelet än.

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
* **De skiljs åt på håll:** Dawn Bearer är grön, Serafen mörkare och brunare. Loren säger inget om färgen, men så såg
  de ut förut. Ett prov håller Serafen under tre fjärdedelar av Dawn Bearers ljushet.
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
   De små har ingen baksida, så bronsen ritas från båda håll.
4. **Ljus och ålder** bakas i hörnen: skugga i veck, slitna kanter, rinnmärken. En upprepad textur ger ytan på nära
   håll. Inga stora unika texturer.
5. **Tre nät per staty** efter avstånd, så att den som ser dem över taken inte betalar för fjäderskaften.

## Gränser

* Högst 0,2 ms per bildruta.
* Siluetten jämförs med dagens, framifrån och från sidan: gemensam yta delad med sammanlagd yta. Målet är minst
  0,80 framifrån. Fjäderspetsar, lykta, gloria och axlar ska ligga där de gör i dag.
* Proven i `src/city/monuments.rs` om höjd, bredd och fri väg gäller kvar. Kravet på antal hörn handlar om det gamla
  sättet att bygga och skrivs om till att gälla modellfilen.

## Var allt finns

| Vad | Var |
|---|---|
| Inläsning, material, avstånd, ljus, kollision | `src/city/monuments.rs` |
| Prov | `src/city/monuments/tests.rs` |
| Modellen, 11,7 MB | `assets/places/statues.bin` |
| Ytorna, 2,1 MB | `assets/textures/statue_*.ktx2` |
| Kropparna | `scripts/statyer/body.py` |
| Tyget | `scripts/statyer/dress.py`, `cloth.py`, `drape.py` |
| Fjädrar, guld, sockel, fågelspillning | `scripts/statyer/wings.py`, `gold.py`, `plinth.py`, `birds.py` |
| Åldern | `scripts/statyer/age.py` |

Så görs de om, i den här ordningen. Tyget tar omkring tio minuter och behöver bara räknas om när kroppen eller
snittet ändras. `UTKORG` är en mapp utanför repot:

```sh
uv run --script scripts/statyer/surfaces.py --png UTKORG/png
for w in "dawn gown" "dawn cloak" "seraph gown" "seraph sleeves veil"; do
  blender -b -t 2 --python scripts/statyer/drape.py -- UTKORG ${=w}
done
blender -b -t 2 --python scripts/statyer/model.py -- UTKORG dawn
blender -b -t 2 --python scripts/statyer/model.py -- UTKORG seraph
uv run --script scripts/statyer/pack.py UTKORG
blender -b -t 2 --python scripts/statyer/preview.py -- UTKORG UTKORG/png BILDER nara nara-bak 150 --who dawn
```

Checka in `.bin` och `.ktx2` först när de ska levereras.

## Mått

| | Nära, till 67 m | Mellan, till 195 m | Långt håll |
|---|---:|---:|---:|
| Dawn Bearer, trianglar | 145 326 | 20 925 | 4 357 |
| Serafen, trianglar | 133 739 | 25 259 | 5 995 |

Siluetten framifrån mot dagens, gemensam yta delad med sammanlagd: Serafen 0,82, Dawn Bearer 0,78. Målet var 0,80.
Det som skiljer Dawn Bearer är manteln och tyget över armen. Från sidan är båda djupare än förr, 0,75 och 0,64.

## Kvar

1. Bygget, proven och bilderna ur spelet, i båda städerna.
2. Farten, högst 0,2 ms per bildruta.
3. Stenen mörknar inte när det regnar, för den är inte kopplad till vädret.
