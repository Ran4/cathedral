# Granskning av formerna i bygge 55

Status 2026-12-30, 18:05: **inget slutligt ja är givet.** Platserna är dömda ur blad som är äldre än de senaste rättelserna. De tio sträckorna
emellan och trappan vid Stone Gate är dömda ur nya blad från Blender, men också de före rättelserna (`632f35b` och `d548559`).

**Vad jag har sett:** `lage-2026-12-30.jpg` (norr och öster), `ritat-i-blender-2026-12-30.jpg` och `efter-rattelserna-snabbritare.jpg` (söder och
väster), i full storlek. Dessutom har jag ritat dagens kod från gatan med snabbritarna (`titt.py` på `fff30df`, `fort.py` på `a865dbd`). De visar form
och läge men inte färg och ljus. Söders snabbritning gjordes utan målade bilder. De nya bladen ligger i projektets filer, i
`bygge-55/soder-emellan/` och `murfot-norr-1/`.
**Vad jag inte har sett:** något i spelet, något i den platta staden, och fronterna mitt emot.

**Provat i en egen kopia** med snabbritaren, sedan återställt: förslagen för slussluckorna, hjulmakaren, murarna, ugnen och gaturensarna (de som
är märkta *provat*). Övriga förslag är inte provade.

Orden: **ja, preliminärt** = formen håller, visa den igen efter rättelserna. **Nej** = ändra det som står och visa igen.

## Norr och öster

| Plats | Dom | Ändra |
|---|---|---|
| `wall_moulds`, klockformarna | **ja, preliminärt** | Bäst i norr. Handkärran vid u 91 kan strykas: kärror finns på fyra andra ställen |
| `wall_river_gates`, slussluckorna | **nej** | Den yttre tvättlinan, `(376.6, 12.6)` till `(397.2, 12.4)`, hänger mellan gatan och luckorna och skymmer dem från `kv-O-08`. Ta bort den och de två stolparna. Behåll linan från ringen i luckan. Lakanen över gatan kommer från fronten mitt emot. *Provat: båda luckorna syns då tydligt* |
| `wall_muster`, övningsplatsen | **nej** | 1. De tre tomma krokarna syns inte i skuggan. Kalka hela bakväggen vit (omkring 0,55, 0,52, 0,45), låt spetsarna vara mörka mot den, och måla konturen av de tre som saknas i svart. 2. Från gatan är platsen ett brunt fält med sex käppar. Måla övre halvan av varje påle i var sin klar färg, en för varje kvarter som övar där |
| `wall_masons`, murarna | **nej** | Valvet är bra. Stenraderna ser ut som betongblock och storlekarna syns inte. Flytta dem från d 5,6 ut till d 10–13, längs gatan, med 0,30 m mellan stenarna i stället för 0,14. *Provat: det räcker inte. Från `kv-N-03` ser man raden från änden, och den läses fortfarande som en låg mur.* Vrid därför också varje sten 5–20 grader åt olika håll, låt höjderna skilja sig, och ställ varje storlek för sig med 2 m gång emellan. Marken framför den gamla lagningen ska förbli tom |
| `wall_wheels`, hjulmakaren | **nej** | Från gatan (`kv-N-06`) står skjulet framför hjulen, så att det man ska minnas inte syns. Byt plats på dem: hjulen vid u 121–132, skjulet efter. Största hjulet från 0,86 till 1,05 m radie, och två hjul målade, ett rött och ett blått. *Provat utan färg: hela raden hjul syns då från gatan* |
| `wall_kiln`, ugnen | **nej** | Ugnen och torkskjulet är bra. Skärvhögarna är släta lerkullar: gör skärvorna 0,10–0,24 m i stället för 0,05–0,13, 120 i stället för 70, och ge båda kullarna samma kantiga ljus som `crumbled` ger. *Provat: skärvorna syns, men den högra högen är fortfarande slät och behöver fler.* Stryk riset (`faggots`) här, för galleriet mitt emot är fullt av ved |
| `wall_leases`, lott 1 och 2 | **ja, preliminärt** | Stängslet av dörrar och garnet över gatan är bra. Flätverket, se nedan |
| `wall_low_leases`, lott 3 och 4 | **ja, preliminärt** | Visa nässlorna från gatan |
| `wall_stone_gate`, trappan | nära: **ja, med två ändringar**. På håll: **nej** | Mötet med murgången är bra: avsatsen ligger jäms, utan glapp, i båda städerna. 1. Räckena är svarta, i trappan och på stängslet. De ska ha samma gråa trä som stolparna. 2. Avsatsens räcke slutar i luften. Dra det ända till murgångens kant. På håll, se "Den enkla formen" |
| `wall_sleeper`, sovplatsen | **nej** | Rummet är helt svart, 0 av 255, och nötskalen svävar som sex prickar. Rita snöret de hänger på, och gör väggarna så ljusa att de syns |
| `wall_fire`, brandskjulet | **nej** | Stegarna och hakarna syns inte bakom hinkarna. Dubbelt så ljust trä på dem. Häng en hink på den tomma kroken, se "Samma idé" |
| `wall_rakers`, gaturensarna | **nej** | Högarna ser ut som skrynklat papper. Lägre `rough` (0,34 till omkring 0,14) och `crumbled` bara på klumparna. *Provat: de läses då som högar av aska, kalk och sand.* Sänk planket mot gatan till 0,8 m så att facken syns |
| `wall_bakers`, riset | **nej** | Riset ser fortfarande ut som svarta stockar. Färre och tjockare knippen (0,30 m radie, tre varv i stället för sex), kantig genomskärning, kvistar 0,3–0,5 m ut i båda ändar och rödbrunt i stället för svart |

## Söder och väster

| Plats | Dom | Ändra |
|---|---|---|
| `wall_river`, det gamla Stone House | **ja, med en ändring** | Kärran bakom gallret är svart mot svart. Hjulen från 0,70 till 0,95 m radie, stängerna med 0,24 m mellanrum i stället för 0,178, och kalkad vägg bakom |
| `wall_loads`, stallet och bommen | **ja, preliminärt** | Facket med tre namn läses direkt |
| `wall_sacks`, säckarna | **ja, preliminärt** | De nya säckarna är rätt. Visa dem i Blender från `kv-N-01` |
| `wall_slips`, arrendena | **visa igen** | Linet är omgjort och bara sett i snabbritaren. Kanten på det är en rak grön låda: låt stråna spreta |
| `wall_bark`, barkkvarnen | **ja, preliminärt** | Siluetten är stark. Barkens ändar ska vara bruna, inte rosa |
| `wall_shores`, stöttorna | **ja, preliminärt** | Visa en av tavlorna på 4 m |
| `wall_boat`, båten | **ja, preliminärt** | Bäst i söder |
| `wall_saddles`, packsadlarna | **nej** | Bladet visar den gamla, åt fel håll. Under taket är det nästan svart. Visa den från `SM15` klockan 9 och 12. Ändra den tomma kroken, se "Samma idé" |
| `wall_barrow`, handkärrans hus | **ja, preliminärt** | |

## Sträckorna emellan

**Mycket av detta är redan ändrat av ägarna** (`fe64e74` i söder och `4a3e05a` i norr, 18:04): riset, flätverket, de svarta räckena, planken vid
strävpelaren, stängslet framför riset, garnet och trappan på håll. Jag har läst ändringarna i koden men inte sett dem i bild, så domen står kvar
tills de är ritade. **Kvar att ändra:** veden i `wall_alley`, gaveln i `wall_west`, och ved och flätverk i sin enkla form.

De ska vara vardag mellan platserna, så ett ja här betyder att de fyller sin längd utan att störa.

| Plats | Dom | Ändra |
|---|---|---|
| `wall_reed`, halmskjul med tunnor | **ja, preliminärt** | |
| `wall_watch`, vaktens trappa | **ja, preliminärt** | Bara på nära håll. Trappan på håll, se nedan |
| `wall_corner`, ved bakom stängsel | **ja, preliminärt** | Riset i hörnet rättas som hos bagarna |
| `wall_stair`, trappa och kåltäppa | **ja, preliminärt** | Bäst av de tio, för täppan syns från gatan |
| `wall_alley`, ved och tvätt | **ja, med en ändring** | Veden är samma trave som i `wall_reed` och `wall_stair`. Dela den i två korta med en lucka emellan, en på 1,9 m och en nästan slut på 0,6 m |
| `wall_west`, två skjul | **ja, med en ändring** | Det första man ser är en stor, nästan svart gavel. Kalka den (omkring 0,55, 0,52, 0,45). Verktygen i det andra skjulet syns knappt, och vakten har likadana: de behövs inte |
| `wall_mended`, strävpelare och plank | **nej** | Tornet skymmer planken från ena hållet, och från det andra är de en prick. Flytta dem från u 100,1–107,1 till **u 84,2–92,2**, intill pelaren, och gör traven 1,6 m hög. *Provat: då syns pelare och plank som en sak från tre kameror, även den bakom tornet.* Det blir 49 m till veden i `wall_alley` |
| `wall_ovens`, ris och tunnor | **nej** | Stängslet är 1,25 m och står mellan gatan och riset, så platsen är ett stängsel. Sänk det flätade mot gatan till 0,7 m, och låt riset gå upp till 1,6 m |
| `wall_yarn`, plank och garn | **nej** | Garnet läses som vimplar. En härva var 0,45 m utan hål i raden, 0,28 m bred och 0,9 m lång. Helst hela den ena linan blå och hela den andra röd, så skiljer de sig från den blandade linan i `wall_leases`. Planken ska inte gå att se igenom |
| `wall_byre`, ris och hage | **nej** | Hagen och skjulet är bra. Från gatan ser man först riset, och det är svarta stockar. Rättas som hos bagarna |

**Flätverket** (`wattle`) läses som en stor korg. Varje band är 11,5 cm högt och stolparna står exakt 0,60 m isär. Variera banden mellan 7 och
14 cm och stolparna mellan 0,45 och 0,80, och ta bort skuggan från under- till överkant på varje band. Det kostar inga trianglar.

## Den enkla formen

Den tar över 95 m från **sträckans mitt**, inte från saken. Därför ser man den på närmare håll än 95 m: veden i `wall_stair` från omkring 60 m, tvätten i `wall_alley` från 62, veden där från 66 och
strävpelaren i `wall_stair` från 79. Räknat från platser på gatan, med fri sikt. Den måste alltså likna mer än den gör nu.

| Sak | Ljuset, enkel mot riktig, i samma bild | Ändra |
|---|---:|---|
| Strävpelare | 0,36 | Lika ljus som den riktiga, och ljusa hörnstenar i två lodräta band |
| Trappans trädel | | **Nej, och den finns på tre ställen.** Den blir lösa klossar, och avsatsen är borta. Rita trappstegen som en hel yta, två vangar och ett räcke som balkar på 0,12 m, och avsatsen med sitt räcke. *Provat på `wall_watch`: då läses den som en trappa, för 28 trianglar till* |
| Vedtrave | 1,1–1,5 | Blir en ljusare brädlåda. Omkring 0,7 av tonen och ingen lodrät ådring |
| Ris | 1,6 | Mörkare, och ådringen åt samma håll som riset |
| Flätat stängsel | 0,8 | Ådringen ska ligga ner. Nu blir flätverket ett plank |
| Plank på strö | 0,8 | Gavlarna lika ljusa som långsidan |

Talen är mätta i bilderna över ett område där lite av bakgrunden är med, så skillnaden är snarast större.

## Samma idé två gånger

| Idé | Var | Beslut |
|---|---|---|
| **Tom krok** | övningsplatsen, packsadlarna, brandskjulet | **Övningsplatsen behåller den,** för loren bär den. Brandskjulet får en hink till. Hos sadlarna hänger grimman kvar över en tom plats på stången: ett djur saknas, inte en krok. Orkestratorn har tidigare berömt båda, så säg till om det ska vara tvärtom |
| **Tvätt** | slussluckorna, fronten `omb_i0254`, brandskjulet, bagarna, handkärran, gränden | Lise Pikes två (luckorna och fronten) är en plats och får vara kvar. Bagarnas lina får bara vita, lika långa bakdukar. De andra är vardag och får vara |
| **Ved och ris** | galleriet `omb_i0240` och nästan alla sträckor | Galleriet är det man ska minnas. Därför bort med riset vid ugnen mitt emot |
| **Udda dörrar, luckor och brädor** | stängslet på lott 2, fronten `omb_i0015`, båten | Ja till alla tre om färgerna skiljer sig. Luckorna får inte ha båtens rött och grönt |
| **Vedtravar** | `wall_reed`, `wall_alley`, `wall_stair`, i skjulet i `wall_corner` | Får vara vardag, men de tre fria ska inte vara lika. `wall_alley` ändras |
| **Garn över gatan** | `wall_leases`, `wall_yarn` | Blandade färger i norr, en färg per lina i söder |
| **Skjul med verktyg** | `wall_watch`, `wall_west` och flera av arrendena | Vakten behåller dem. I väster behövs de inte |
| **Kärror** | Stone House, handkärrans hus, hjulmakaren, gaturensarna, klockformarna | Handkärran i gården med klockformarna stryks |

## Mitt emot

Inga bilder ännu. Idéerna är sedda i koden och krockar inte med annat än det som står ovan. De tre vadderade rockarna får inte ha pålarnas färger.

## Går att döma i Blender

Form, siluett, läge, vad som skymmer vad, om gatan blir smalare, om platsen går att känna igen från gatan, om bokstäver och märken går att läsa.

## Måste ses i spelet

- Hål bakifrån i tak, gavlar, tunnor och tyg. Blender ritar baksidor, spelet gör det inte.
- Fältstenens färg. Den är gulare i spelet.
- Allt under tak: hur mörkt det blir i skjulen, i sovplatsen, bakom gallret och under sadlarnas tak.
- Natt, regn, dimma och folk.
- Gatstenen genom odlingarna, och om något svävar 3,5 cm.
- Bytet mellan enkel och riktig form på 95 m.
- Farten.

## Kamerorna till natten

`indata/kameror-55.tsv` har 153 lägen, och `korningar55.py` gör dem till 13 körningar med 345 bilder i `indata/korningar-55.tsv`. Räknat är 39 minuter
tillsammans, och därtill 13 starter av spelet. Det är inte provkört.

| Jobb | Bilder | Vad |
|---|---:|---|
| `55-a-ringen` | 52 | samma kameror som i 53, med 1 000 extra. Lägg dem bredvid 53. Sex lägen i väster är flyttade in innanför muren |
| `55-b-platser` | 110 | varje plats i sitt eget ljus: söder 9:30, norr 13, öster och nordväst 15, väster 17:36. De avgörande också i platta staden |
| `55-c-ljus` | 155 | de 18 som alltid tas, och kväll, natt och regn |
| `55-d-byte` | 16 | åtta platser på 97 och 93 m. Bilderna i ett par ska se lika ut |
| `55-e-folk` | 12 | The Cut klockan 10, 10:30 och 11. Någon ska stå närmare än 30 m i två av tre |

- **Räcker inte natten:** ta `a`, `b` och `c` i den klättrande staden först.
- **Kontrollerat:** ingen kamera står i ett hus, utanför muren eller i ett hinder, räknat på formen i `fff30df` och `a865dbd`. Flyttas en plats, flytta kameran.
- **Diset** har egna körningar i `korningar.tsv`: `him-dag-klattrande` och `dis-kvall-klattrande`.
