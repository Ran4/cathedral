# Granskning av formerna i bygge 55

Status 2026-12-30: **första omgången. Inget slutligt ja är givet,** för bladen är äldre än de senaste rättelserna.

**Vad jag har sett:** `lage-2026-12-30.jpg` (norr och öster), `ritat-i-blender-2026-12-30.jpg` och `efter-rattelserna-snabbritare.jpg` (söder och
väster), i full storlek. Dessutom har jag ritat dagens kod från gatan med snabbritarna (`titt.py` på `fff30df`, `fort.py` på `a865dbd`). De visar form
och läge men inte färg och ljus. Söders snabbritning gjordes utan målade bilder.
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
| `wall_stone_gate`, trappan | **ja, preliminärt** | Visa mötet med murgången på nära håll |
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

Bara sedda i snabbritaren, så ingen dom ännu. Visa var och en i Blender från gatan.

- `wall_byre` och `wall_ovens` har samma ris som bagarna, och ska rättas på samma sätt.
- `wall_mended` ser tom ut från (−257; 331): planken ligger 40 m bort. Räcker om den syns från andra hållet.
- **Flätverket** (`wattle`) läses som en stor korg. Varje band är 11,5 cm högt och stolparna står exakt 0,60 m isär. Variera banden mellan 7 och
  14 cm och stolparna mellan 0,45 och 0,80, och ta bort skuggan från under- till överkant på varje band. Det kostar inga trianglar.

## Samma idé två gånger

| Idé | Var | Beslut |
|---|---|---|
| **Tom krok** | övningsplatsen, packsadlarna, brandskjulet | **Övningsplatsen behåller den,** för loren bär den. Brandskjulet får en hink till. Hos sadlarna hänger grimman kvar över en tom plats på stången: ett djur saknas, inte en krok. Orkestratorn har tidigare berömt båda, så säg till om det ska vara tvärtom |
| **Tvätt** | slussluckorna, fronten `omb_i0254`, brandskjulet, bagarna, handkärran, gränden | Lise Pikes två (luckorna och fronten) är en plats och får vara kvar. Bagarnas lina får bara vita, lika långa bakdukar. De andra är vardag och får vara |
| **Ved och ris** | galleriet `omb_i0240` och nästan alla sträckor | Galleriet är det man ska minnas. Därför bort med riset vid ugnen mitt emot |
| **Udda dörrar, luckor och brädor** | stängslet på lott 2, fronten `omb_i0015`, båten | Ja till alla tre om färgerna skiljer sig. Luckorna får inte ha båtens rött och grönt |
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

`indata/kameror-55.tsv` har 149 lägen, och `korningar55.py` gör dem till 13 körningar med 341 bilder i `indata/korningar-55.tsv`. Räknat är 39 minuter
tillsammans, och därtill 13 starter av spelet. Det är inte provkört.

| Jobb | Bilder | Vad |
|---|---:|---|
| `55-a-ringen` | 52 | samma kameror som i 53, med 1 000 extra. Lägg dem bredvid 53. Sex lägen i väster är flyttade in innanför muren |
| `55-b-platser` | 110 | varje plats i sitt eget ljus: söder 9:30, norr 13, öster och nordväst 15, väster 17:36. De avgörande också i platta staden |
| `55-c-ljus` | 155 | de 18 som alltid tas, och kväll, natt och regn |
| `55-d-byte` | 12 | sex platser på 97 och 93 m. Bilderna i ett par ska se lika ut |
| `55-e-folk` | 12 | The Cut klockan 10, 10:30 och 11. Någon ska stå närmare än 30 m i två av tre |

- **Räcker inte natten:** ta `a`, `b` och `c` i den klättrande staden först.
- **Kontrollerat:** ingen kamera står i ett hus, utanför muren eller i ett hinder, räknat på formen i `fff30df` och `a865dbd`. Flyttas en plats, flytta kameran.
- **Diset** har egna körningar i `korningar.tsv`: `him-dag-klattrande` och `dis-kvall-klattrande`.
