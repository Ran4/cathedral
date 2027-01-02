Status: 2027-01-01 · **Byggt i molnet ovanpå bygge 58 (`ae17abf1`), prövat på de prov som rör ändringen.** Inte sett i spelet, inte mätt. Ska in i bygge 59.

# M5D · De sista släta husen i öster, in mot muren

Gatan från den lilla kyrkan ner mot muren (`east_residential_2`) och vägen innanför muren åt båda håll från `omb_f0290`–`0295` (`east_wall_road`) hade 48 hus
utan front: släta väggar med fönster i. Nu har de bodar, utskjut, gavlar, svalgångar och färg. Regeln är den i
[M5B_sodra_gardar.md](../implemented/vertikalitet/M5B_sodra_gardar.md): **huset ser ut som den som bor där.**

Det som är nytt här är **stora former och hela fält av färg.** De tidigare gatorna har fem rader småsaker på bjälken under våningen, och fler behövs inte.

| Fil | Väg i planen | Hus |
|---|---|---:|
| `east_residential_2` | samma | 18 |
| `east_wall_upper` | `east_wall_road`, norr om `omb_f0290` | 11 |
| `east_wall_lower` | `east_wall_road`, söder om `omb_f0295` | 19 |

`omb_f0290`–`0295` har sin front sedan bygge 54 (`east_wall_road.bin`) och är orörda. Filerna får inte heta `wall_…`: så heter det som står vid murens fot, och det
slutar ritas på 450 m.

## Vem som bor där, och vad man ser

"Läst" står i `assets/world/homes.json` och i personens blad i `lore/characters`. Resten är påhittat.

| Hus | Vem | Läst | Vad man ser (påhittat) |
|---|---|---|---|
| `omb_f0404` | Renn Brant, 20, murvakt | "Learn why a promised cart is late" | **Ett solur över gaveln, som går rätt.** Staven ligger längs himlens axel, och varje streck är där skuggan faller den timmen i spelets ljus. Staven är av ek sedan 2027-01-02, för det som är litet och mörkt kastar ingen skugga i spelet. Vid High Wick är ett tänt ljus målat, vid the Waning ett som har brunnit ner till hälften. Vid tio står ett hjul, för då skulle kärran komma, och under det ett streck för varje dag sedan dess |
| `omb_f0399` | Corin Quern, 27 | "You wear mismatched woollen gloves" | **Två händer av ull, stora som barn,** på stänger från fronten: en röd vante och en blå handske med lagat finger. Huset räcker upp händerna |
| `omb_f0402` | Gile Skep, 30, husföreståndare | "Find the owner of a missing hen", gåsfjäder i mössan | **En vit gås av trä som flyger ut över gatan** |
| `omb_f0409` | Warin Bram, 7, hjälper till vid ett matstånd | "Carry a small bundle without dropping it" | **Ett fisknät brett som ett rum under fönstret,** med det som har ramlat hittills: tre knyten, en sko, en mössa, en boll |
| `omb_f0413` | Noll Kett, 12, hjälper till vid ett matstånd | arbetet | Kakor under utskjuten |
| `omb_f0280` | Aubin Toll, 11, stallbarn | "Buy lamp oil before dusk", en röd lapp på vänster manschett | **Halva översta våningen är en höskulle** bakom en krubbas spjälor, med en urlegad håla i barnets storlek och en lampa utan olja. I takfotens båda ändar en häst av plank, en vit och en brun, med röda tränsar |
| `omb_f0283` | Segwin Mott, 59, skriver i tullhusets bok | "enter it in your book in their words and not yours", boken blir kvar i tullhuset | **Gavelns luckor är ett uppslag** med röda anfanger och pris i marginalen. Sista raden är inte klar |
| `omb_f0289` | Ingen, magasin. Mellan Jos Fitch (`omb_f0284`) och Colm Vell (`omb_i0099`) | båda: "Learn who moved your market basket" | **Båda korgarna hänger i magasinets bom,** där alla utom de två ser dem |
| `omb_f0304` | Segwin Vell, 24, rättsvaktmästare | "A brass button replaces the clasp at your neck" | **Gaveln har krage:** två vita slag längs takfallen, hopknäppta med en mässingsknapp stor som ett tunnlock |
| `omb_f0300` | Grigor Wren, 54, milisman, med Osanne, 7, och Pin, 9 | hushållet och åldrarna | **En röd och gul drake har fastnat på taket,** och svansen hänger ner framför väggen, just så högt att ingen av dem når |
| `omb_i0419` | Colm Bram, 62, den äldste av murvakterna | åldern och arbetet | **En larmbräda av bok i två kedjor,** lång som en båt, röd i ändarna och vit där man slår, med två klubbor |
| `omb_f0406`, `omb_f0308` | Ingen | | **Väggen är målad i rutor** mellan stolparna: krapp, gult och kalk på det ena, vejde, krapp och gult på det andra |
| `omb_f0305`, `omb_f0296` | Ingen, handel | | **Ett segel över gatan mellan de två bodarna,** sju våder i rött, gult och vitt. Solen går igenom tyget (`src/city/sheer.rs`) |
| `omb_f0400`, `omb_f0401`, `omb_f0411`, `omb_f0285`, `omb_f0296`, `omb_f0303`, `omb_f0305` | Ingen, handel | | Bodar med **randiga markiser,** två färger var |
| `omb_f0412`, `omb_i0187` | Ingen | | Öppen svalgång med linne |
| `omb_f0409`–`omb_f0413` | | | En stötta av ek över gatan, 6,5 m upp, som de andra lagade husen har |

De övriga har tallys vanliga verktyg: utskjut, gavlar, luckor och bommar med last. Där ingen bor lovar huset inget yrke. Inget hus säger något om det som står som hemligt i bladen.

## Det staden redan hänger där

Räknat ur stadens färdiga former (`scripts/afar`), i båda städerna, och infört i `kept` så att fronterna lämnar plats: tre täckta gångar över gatan
(`omb_f0403`–`0401`, `omb_f0415`–`0411`, `omb_f0286`–`0282`), tolv fästen för tvättlinor och skylten på `omb_f0303`. Gångarna har fått väggar i filerna, som de andra.

## Räknat

| | Trianglar nära | På håll, från 92 m | Meshar |
|---|---:|---:|---:|
| `east_residential_2` | 37 235 | 2 205 | 29 |
| `east_wall_upper` | 21 827 | 1 301 | 10 |
| `east_wall_lower` | 34 546 | 1 883 | 20 |
| Gräns per fil | 60 000 | 5 000 | 45 |

Hela den klättrande staden, räknad ur spelets egna former (`scripts/afar`) före och efter:

| | 58 | Med fronterna |
|---|---:|---:|
| Meshar i närformen | 4 270 | 4 305 |
| Trianglar från Wickmarket | 2 835 311 | 2 838 244 |

**Taken** (`assets/places/roofs.tsv`) är omräknade med `scripts/roofs/plan.py`: de 48 husen, och 48 andra som har fått ett annat tak eller annat tegel för att grannar inte ska se lika ut.
De sex klädeshallarna är borta ur tabellen. De kom in i 57 för att skriptet då kördes utan `drapers.bin` från LFS, och regnet slutade på tak som inte finns. Skriptet
stannar nu om en sådan fil bara är en pekare.

**De 91 äldre gatorna är oförändrade:** `scripts/tally/prov/samma.py` ger samma summa för var och en före och efter ändringarna i de gemensamma skripten.

* **Inga nya hinder, ingen ny bakning.** Allt hänger minst 2,6 m över gatan, 3,5 m under laster och 5,5 m under det som går från hus till hus, eller ligger mot väggen.
* **Inget nytt material, ingen ny bild, ingen ny person, inga högre hus.**
* **Formerna** ligger i `scripts/tally/eastside.py`, husen i `EASTSIDE` i `streets.py`, marken i `scripts/tally/ground/`.
* **Spak:** `CATHEDRAL_NO_FRONTS=east_residential_2,east_wall_upper,east_wall_lower`.

**Prov i molnet 2027-01-01, på slutkoden:** 975 av spelets prov är gröna, alla under `city::` och `weather::`. Två föll för att de läser bilder ur LFS som inte var hämtade
(`street_stone.ktx2`, `road_supply_routes.png`), och säger inget om ändringen. Resten av sviten är inte körd. Den körs vid hopslagningen till 59.

**Ritat i Blender och med stadens utskrivna former,** nära, på håll och i båda städerna. Inget av det staden hänger där går in i fronterna.

## Kameror

Höjden är över gatan, så raderna går i båda städerna.

| Vad | `tp` |
|---|---|
| Gåsen, `omb_f0402` | `tp 293.5 1.0 -245.7 60.1 20.4` |
| Händerna, `omb_f0399` | `tp 284.8 1.0 -250.0 -153.9 29.0` |
| Soluret, `omb_f0404` | `tp 257.0 1.0 -248.9 -51.2 28.5` |
| Rutorna, `omb_f0406` | `tp 192.2 1.0 -272.8 -157.7 28.4` |
| Nätet, `omb_f0409` | `tp 170.3 1.0 -280.9 -161.0 26.5` |
| Höskullen, `omb_f0280` | `tp 286.0 1.0 -119.6 168.5 39.0` |
| Uppslaget, `omb_f0283` | `tp 269.3 1.0 -140.8 102.8 16.7` |
| Korgarna, `omb_f0289` | `tp 251.9 1.0 -165.9 79.0 24.2` |
| Knappen, `omb_f0304` | `tp 245.1 1.0 -307.0 -79.2 30.3` |
| Seglet, `omb_f0305` och `omb_f0296` | `tp 256.6 1.0 -326.2 165.3 10.9` |
| Draken, `omb_f0300` | `tp 272.6 1.0 -353.5 98.1 17.5` |
| Larmbrädan, `omb_i0419` | `tp 285.0 1.0 -387.9 17.3 30.5` |

## Kvar

1. Bilder ur spelet, dag, kväll och regn, i båda städerna. Se särskilt efter om soluret går rätt (skuggan av staven klockan tio, tolv och femton; före tio och efter fyra ligger tavlan i gavelns skugga, och där finns inga streck) och hur seglets färger faller på stenen.
2. Fartmätning med och utan spaken. Gränsen är 0,2 ms per plats.
3. Vid hopslagningen till 59 läggs de här talen ihop med de andra grenarnas. Alla är skillnaden mot 58:

| Var | Tal |
|---|---|
| `STREETS` i `src/city/fronts.rs`, `RULES` i `fronts/tests.rs` | +3 (52 till 55) |
| Listorna med alla filer i `fronts/tests.rs` (`a_street_can_be_left_out` och `washed`) | +3 namn |
| Låga hus i `fronts/tests.rs`, och `gables` | +7 namn, +6 (52 till 58) |
| Öppna svalgångar i `fronts/tests.rs` | `omb_f0412`, `omb_i0187` |
| `under` i `only_one_sign_hung_in_a_front` | +1 (13 till 14) |
| Täckta gångar i `src/city/spans/tests.rs` | +3 (8 till 11) |
| `nobody` i `src/city/window_candles/tests.rs` | +15 (173 till 188) |
| `ACROSS`, `BETWEEN` | +0 |
| `assets/places/roofs.tsv` | kör `scripts/roofs/plan.py` en gång när alla fronter är inne och **alla** `assets/places/*.bin` är hämtade, slå inte ihop rader |
