Status: 2026-12-26 · **Vägen in från Wool Gate är skriven i spelkod och räknad, inte byggd.** Orkestratorn sa ja till förhandsbilden (951). Gren: `vertical/t10-maren-50`, ovanpå bygge 50.
Utkastet från 2026-12-19 ligger på `vertical/m10b-handelsgard` och är skrivet före terrasserna. Det som gäller av det står sist här.

# M10B · Handelsgårdarna innanför Wool Gate

**Sex hus längs `west_approach`,** från Wool Gate in till Vaxporten vid Wickmarket. Här kommer packdjuren in, räknas och väntar. I dag är det en bred
öppen plats mellan släta husväggar.

## Varför just den vägen

Räknat på alla vägar som 519 personer går en vanlig dag, på näten i 48. Passager förbi de mest gångna 50 metrarna:

| Gata | Klättrande | Platt |
|---|---:|---:|
| **`west_approach`, från porten till Vaxporten** | **33** | **omkring 190** |
| `wick_north` | 10 | 13 |
| `west_residential_1` | 7 | 27 |
| `west_residential_2` | 2 | 14 |

De tre andra gatorna är de som den gamla beställningen nämner. Där går få i båda städerna, och de kan få vanliga fronter senare.

Loren (`00_city_plan.md`, `03_new_places_and_infrastructure.md`) säger att packdjuren räknas i en kil innanför porten, och att billiga rum, foder,
seldon, mäklare och matstånd trängs vid första kröken.

## Hus, vem, vad

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0230`, värdshus | ingen bor där | **En loftgång** utanför kamrarna, bred och på stolpar mot porten, smal på knän runt hörnet. Ölkvast på stång, filtar på räcket, lykta över dörren |
| `omb_f0231` | Ede Fenn, ljusdopperska och änka | **Taket går ner över väggen,** och under det hänger ljus i rader. Tre ställ med dagens ljus, och karet |
| `omb_f0336` | Jos Skep, mjölnare | **En kvarnvinge** på bock ute på gården, med duken på bara en del, och två kvarnstenar. Vingen har samma form som stubbkvarnens |
| `omb_f0057` | Osanne Vell, ljushandlare | **Ett burspråk med egen gavel** mot porten, och en lykta under nocken. Det är den första lyktan man ser på vägen in |
| `omb_i0245`, handel | ingen bor där | Uppköparnas gård: en bal i lyftbommen, ullen på en brygga av plank, en stolpe med ringar och en höhäck. Lykta över ullen |
| `omb_f0058`, verkstad | ingen bor där | Vanlig front med ett fat i bommen. Den lovar inget yrke |

* **Vaxporten** (X −22,7 till −12,3; Z 278 till 284,5) hör till Wickmarket och är orörd.
* **Osanne Vell** är inte Osanne Sedge vid pantdisken, som med flit inte visar något (M5A). Loren har mer om Vell, och inget av det syns i huset.

## Så är det gjort

Två filer, för två av husen har ingen front utan bara det som deras folk har framför dem:

| Fil i `assets/places` | Vad | Trianglar nära, i vardera staden | På håll, från 95 m |
|---|---|---:|---:|
| `west_approach` | fyra vanliga fronter: `omb_i0245`, `omb_f0336`, `omb_f0057` och `omb_f0058` | 9 260 | 439 |
| `wool_yards` | loftgången, Edes tak och ställ, vingen och stenarna, ullen och höet | 15 780 | 320 |

* **Fronterna** är gatornas verktyg (`scripts/tally`, M5A) med raden `WOOL` i `streets.py`. Osannes burspråk har fått en egen gavel (`oriels`).
* **Gårdarna** är raden `YARDS` och formen i `scripts/tally/approach.py`. I spelet är de `YARDS` i `src/city/fronts.rs`. **Staden bygger husen som förut,** med egna fönster
  och egen färg, så värdshuset är grönt. Regnet slutar på loftgången och på Edes tak.
* **Fyra lyktor** i Tallys lista (`scripts/tally/lanterns.py`), tända i skymningen och släckta klockan 21. De hänger i krokar under loftgången, taket, nocken och
  en arm, så listan har fått ordet `hook` bredvid `arm` och `stall`. Minst 2,67 m fritt i båda städerna.
* **Inga nya materialsorter, inga högre hus, inga nya personer.** Spakar: `CATHEDRAL_NO_FRONTS=west_approach,wool_yards` och `CATHEDRAL_NO_LANTERNS` med samma namn.

## Vad som är fryst, och vad som är nytt på marken

* **Fryst:** nätens noder, dörrar, hem och ståplatser, vagnvägen, husens plan och de bakade hindren.
* **Nästan allt hänger högt,** för folk går tätt längs väggarna. På marken står bara det här, som `later` till den andra bakningen
  (`../gangvagarna_bakas_om.md`):

| Sak | Fritt till närmaste väg eller ståplats, minst i båda städerna |
|---|---:|
| Kvarnvingen | 1,40 m |
| Kvarnstenarna | 1,71 m |
| Ullbryggan | 1,20 m |
| Höhäcken | 1,14 m |
| Stolpen med ringar | 2,11 m |
| Loftgångens fyra stolpar | 0,35 till 0,71 m |
| Edes tre ställ och karet | 0,27 m (platta staden), 0,91 m (klättrande) |

Räknat på näten i bygge 50. Allt lågt som syns stoppar en kropp, i båda städerna.

## Vad som skulle fälla det

* Något fast under 2,5 m som stänger en gånglinje, vagnvägen eller en plats där någon står.
* Mer än 0,2 ms per bildruta från porten.
* En gård som är svart på kvällen: varorna ska gå att läsa, som bild kräver i 930.

## Ur utkastet från 2026-12-19

* Vagnvägen går tvärs över det som ser ut som ledig gårdsmark. Därför står inget nytt där.
* De sju Seven Lofts och tyghallarna ska synas fritt från båda håll. Inget här rör dem.

<details><summary>Den ursprungliga beställningen</summary>

**Leverera här** en karta för H02, X09 och X10. Avgränsa
`west_residential_1`, `west_residential_2` och `wick_north` mot
marknaden, tyghallarna och bostädernas hemvägar. Utgå från
`/home/ran/src/rust/cathedralbevy/features/vertikalitet/KVARTER.md` och de öppna bilderna i
`/tmp/cathedral-vertical-20261219-smRFIY/dev/day01` och
`/tmp/cathedral-vertical-20261219-smRFIY/dev/cathedral-vyer-street01-ZvBuyZHd`.

* Gå igenom H02:s ungefär 36 m breda rum och X09:s 33,12 m mot
  två gula gavlar och en svart fond i vinkel. Följ X10 ända fram
  till trösklarna. Jämför på vilken plats det blir möjligt att se
  skillnad på bakväg hem, upplag och väg vidare. Ange var det öppna
  rummet behövs för last och möten. Skydda X09:s fond och samtliga
  sju Seven Lofts från båda håll under hela par 38.
* Mät nollbaserade huskanter, intervall, fria passager, golv, takfot,
  överhäng, dagsljus, regnskydd, dörrar och ståplatser. Följ gång och
  last mot 676, 677 och mellan 59 och 453 med M8A. Särskilj en fri
  kartruta från verklig sväng och var skydd eller en bild redan brister.
  Lämna M5:s båda kartsnitt, tyghallarnas skal, lastanordningar och
  Wickmarkets funktioner orörda.
* Prioritera X09/X10 i gångläge före husbytet. Begär retur, sidosteg
  och mellanbilder med sparad kropp. Ange M2:s saknade vyer i formatet
  `/home/ran/src/rust/cathedralbevy/features/vertikalitet/kameror.tsv`. En annan läsare väljer
  egen infart från lyftloftet och sned motvy utan tillgång till bilder
  eller ägarval. Håll serierna åtskilda.

Ägaren ansvarar för denna spec och senare avgränsning av
`west_cloth_yards`. Redovisa vad M1A och de färdiga M5-promenaderna
löser innan fortsatt spridning prövas. Ingen spelkod, bakning, låsning
av mått eller ändring i gemensamma underlag här. Samråd med M2 och
grannarna före nästa steg.

</details>
