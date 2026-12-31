# Granskning av formerna i bygge 55

Status 2026-12-30, 19:10. **Allt är godkänt till formen, nära och på håll:** alla platser, alla tio sträckor emellan och alla tolv fronter. Rättelserna i tabellerna är
gjorda och packade: norr och öster i `b8066883`, söder och väster i `0b48a31d`, fronterna i `946072a1`. Allt är hopslaget i `0dc20ab1` på `claude/project-thread-lpwqsx`, och nattens bilder tas på den eller en senare. **Sista ordet sägs i spelet**: se nästa avsnitt. Resten av dokumentet är skrivet innan något var sett där.

**Vad jag har sett:** nya bilder ur Blender av allt som har fått en dom efter klockan 18, på dagen. Hela norr och öster och flera av sträckorna
också i den platta staden, med samma dom; söder och väster där bara i snabbritaren `fort.py`, som visar form men ungefärlig färg. De slutliga formerna i norr och öster och
fronternas har jag ritat om nära och på håll med nattens kameror i `fort.py`; de i söder har jag bara sett på ägarens tre bilder.
**Vad jag inte har sett:** något i spelet, och natt och regn. Kvällens bilder visar himlens ljus klockan 19.30, utan ljus i fönstren. Den enda lyktan jag har sett är krogens, och den får hänga där den hänger: ruskan syns som en mörk boll mot en varm vägg.

**Provat i en egen kopia** med snabbritaren, sedan återställt: det som är märkt *provat*. Övriga förslag är inte provade.

Orden: **ja till formen** = får packas slutligt efter det som står under Ändra. **Ja, preliminärt** = formen håller, visa den igen efter
rättelserna. **Nej** = ändra det som står och visa igen.

## Sett i spelet

Status 2026-12-31, eftermiddag. **De första 135 bilderna: inget i dem hindrar att 55 går in i develop.** De visar den klättrande staden på dagen: alla platser vid murens
fot och fronterna mitt emot (83 bilder, utan extra folk) och ringen runt staden (52 bilder, 1 000 extra invånare). Bygget är `3b9ddc79`, bilderna ligger på `claude/natten-55-bilder`
i `scripts/bild/natten-55/ut/bilder/`.

**Inte sett än**, tas natten till 2027-01-01: kväll, natt, regn, hela den platta staden, den enkla formen på håll, diset, folket i The Cut, taken på nära håll och de tre bilderna av gatan runt tornen i väster.

Jag har letat efter hål, svävande delar, tak som går in i fronter, sten som går in i torn och ytor utan bild, och inte hittat något. De tolv fronternas nya tak sitter rätt i alla bilder där de
syns, och grannarnas tegelfärg tar inte över. Där gatan runt tornen syns (`kv-V-02`, `kv-V-10`, `kv2-V-04`, `-06`, `-08`) följer den svängen.

| Bäst i spelet | Bilder |
|---|---|
| Det gamla Stone House och kärran bakom gallret | `SM01`, `SM02` |
| Säckarna över gatan | `SM05`, `SM06` |
| Klockformarna med det spegelvända mottot | `mf-moulds-*`, `kv-O-03` |
| Sadlarna med tavlan, båten, barkkvarnen | `SM15`, `SM16`, `SM13`, `SM14`, `SM09` |
| Blått lin och spaljéer, murarna, slussluckorna, ugnen | `SM07`, `mf-masons-*`, `mf-river_gates-*`, `mf-kiln-*` |
| Fronterna: barkdammet, de främmande luckorna, murgrönan, lakanen, vedgalleriet | `mitt-bark-bn`, `mitt-moulds-f1`, `mitt-river_gates-t1`, `mitt-river_gates-t3`, `kv-N-08` |

### Små fel, inget av dem stoppar 55

| Plats | Vad som syns | Bild |
|---|---|---|
| `wall_rakers` | Svagast på nära håll: aska och dynga är släta kupoler med pålimmade flagor | `mf-rakers-facken` |
| `wall_bakers` | Knippenas ändar är svarta månghörningar, och från sidan ser riset ut som brädor | `mf-bakers-riset`, `emellan-byre` |
| `wall_muster` | Pålarna i grönt, rött och blått är fortfarande för mättade och liknar plast | `mf-muster-planen` |
| Markiserna på fronterna | Mörka rektanglar med skarp kant, som luckor i duken. **Orsaken är inte hittad.** På `across_sacks` är duken hel åt båda hållen, bilden på duken har inga sådana lappar, och husets egen skugga ger dem inte (räknat med ungefärlig sol). Duken byggs som i 54, så felet är troligen äldre än 55. Finns de kvar i regnet är de inte skugga: titta på `mitt-kiln-k2` i natt | `mitt-bark-bn`, `mitt-sacks-sn4`, `kv-N-03`, `kv-N-08` |
| `wall_river` | Kopparpannan har synliga kanter när man står intill | `SM02` |
| `wall_masons` | En liten svart trekant nere till vänster vid lagningen i muren | `mf-masons-brackan` |
| Stödmurarna, troligen från före 55 | Strävpelarnas ljusa hattar ser ut som lösa skivor i solen | `kv-S-12`, `kv-S-07`, `kv-S-09` |

### Kamerorna

- `mf-low_leases-nasslorna`: en främling stod för linsen, så nässlorna är **inte dömda**. Två nya kameror tas i natt i `tak-och-mark-klattrande`: `…-nasslorna-igen` och `…-nasslorna-nara`.
- `kv-S-06` fylls av portbladet, som i 53, och `kv2-V-04` har en stolpe i högra kanten. De får stå.

### Farten, två varv av fyra

- **Hela bildrutan, 55 mot 54:** +0,06 ms i mitten, +0,23 som mest (`mf-bakers-kvO06`, +0,30 och +0,17). Inget fönster ströks.
- **Varje plats för sig:** alla under gränsen 0,2 ms. Närmast är `wall_slips` med +0,13 (varven +0,06 och +0,20).
- **Meshar:** högst 0,02 ms per 100 mot bygget utan fronter och utan de andra platserna. Räknat, inte mätt, blir bildrutan omkring 0,1 ms längre med 5 000 än med 3 924.
- **Ärendena är inte mätta.** Tabellen säger att spelet går 0,4 till 0,7 ms *snabbare* med dem, och det är fel i mätningen, inte en vinst. Den långa rundan jämfördes med en kort körning som i båda varven
  väntade 0,6 ms längre på renderaren vid samma kameror, med nästan lika mycket att rita. Varför vet jag inte. Rättat: `med-arenden` och `utan-arenden` har nu samma manus och mäts i varv 3 och 4. Tills dess: 55 med ärenden är 0,05 till 0,13 ms långsammare än 54 vid
  samma tre kameror, och gränsen för ärendena är 0,3.
- **Stone Gate, den gamla mätningen av 53:** grafikkortet tar lika lång tid med och utan de nya portarna (omkring 3,5 ms), och två körningar av samma port skiljer lika mycket som 0,34. Talet är alltså inte visat vara portens. Mäts om i natt.

## Norr och öster

| Plats | Dom | Ändra |
|---|---|---|
| `wall_moulds`, klockformarna | **ja till formen** | Bäst i norr. Mottot läses spegelvänt från gatan |
| `wall_river_gates`, slussluckorna | **ja till formen** | Båda luckorna syns nu från gatan |
| `wall_muster`, övningsplatsen | **ja till formen** | De tre tomma krokarna läses direkt. Före packningen: dämpa pålarnas färger, för de ser ut som plast. Blanda in omkring en tredjedel av varje färgs egen gråton och ta ner ljuset till 0,75. Orange blir rost, blått blir vejde. Den vita får vara |
| `wall_masons`, murarna | **ja till formen** | Tre storlekar var för sig, med gång emellan, och marken framför den gamla lagningen är tom. I den klättrande staden ligger de delvis på kullerstenen. Det får de: räknat är det omkring 3 m fritt till vägens mitt |
| `wall_wheels`, hjulmakaren | **ja till formen** | Hjulen står framför skjulet, och det röda och det blåa syns från gatan |
| `wall_kiln`, ugnen | **ja till formen** | Båda skärvhögarna sticker nu upp över stenmuren i båda städerna, och kupolens rutor är lugna (`ddcb0d5c`). Toppen på den stora högen är hel |
| `wall_leases`, lott 1 och 2 | **ja till formen** | Litet: varje härva är bredast upptill och ser ut som en vimpel. Vänd på det, smalast vid linan och bredast nertill. Gäller `wall_yarn` också |
| `wall_low_leases`, lott 3 och 4 | **ja till formen** | 110 nässlor, 1,0–1,6 m, tätast vid stängslet (`nasslorna.patch`). Lotten ser övergiven ut från gatan och från hörnet. Från kv-O-07 skymmer grannens plank, och det får det |
| `wall_stone_gate`, trappan | **ja till formen** | Räckena är inte svarta längre, och avsatsen möter murgången i båda städerna. På håll ligger avsats, räcke och steg på samma ställe, och träet är lika mörkt mot muren |
| `wall_sleeper`, sovplatsen | **ja till formen** | *Gjort.* Snöret och rummet syns. Kalken var ljusare än muren i sol, så från gränden ser den ut som en vit dörr. Halva ljuset, lite varmare, och sotad över eldstaden |
| `wall_fire`, brandskjulet | **ja till formen** | Stegar, hakar och en hink på varje krok. Litet: hinkarna är rosa, gör dem läderbruna |
| `wall_rakers`, gaturensarna | **ja till formen** | Slam och aska läses rätt, och facken syns från gatan. Dyngan är gjord mörkbrun och rund (`b8066883`). Den var gul och spetsig: mörkbrun, 0,9 m hög i stället för 1,35, med rund topp och ljusa halmstrån i ytan |
| `wall_bakers`, riset | **ja till formen** | Bakdukarna är rätta. Riset, se "Knippena av ris" |

## Söder och väster

Dömt ur `68bc8117`. Alla nio läses också i den platta staden, och den enkla formen har samma siluett och läge på 95 m (*sett i snabbritaren*; för barken,
stöttorna, båten och sadlarna skymmer ett hus eller tornet nästan allt från gatan på det hållet).

| Plats | Dom | Ändra före packningen |
|---|---|---|
| `wall_river`, det gamla Stone House | **ja till formen** | Kärran, kedjan och låset syns nu mot den kalkade väggen |
| `wall_loads`, stallet och bommen | **ja till formen** | |
| `wall_sacks`, säckarna | **ja till formen** | |
| `wall_slips`, arrendena | **ja till formen** | Linet är blått från gatan. Litet: närmast stängslet är ytan en slät grön filt, släpp fram fler strån i den yttersta metern |
| `wall_bark`, barkkvarnen | **ja till formen** | 1. Taket över barken är öppet i nocken: på gaveln (`S-04`) ser man himlen mellan de två halvorna. Lägg en nockbräda. 2. I bilden `oket` svävar en tunn rad takbrädor ovanför kvarnens takfot med himmel under |
| `wall_shores`, stöttorna | **ja till formen** | |
| `wall_boat`, båten | **ja till formen** | Bäst i söder |
| `wall_saddles`, packsadlarna | **ja till formen** | Ljust tak, tavla med streck som går att räkna, och grimman över en tom plats. Samma öppna nock på gaveln (`V-05b`): lägg en nockbräda |
| `wall_barrow`, handkärrans hus | **ja till formen** | |

## Sträckorna emellan

Dömda ur de nya bladen i `bygge-55/soder-emellan-2/` (`68bc8117`).

De ska vara vardag mellan platserna, så ett ja här betyder att de fyller sin längd utan att störa.

| Plats | Dom | Ändra |
|---|---|---|
| `wall_reed`, halmskjul med tunnor | **ja till formen** | |
| `wall_watch`, vaktens trappa | **ja till formen** | |
| `wall_corner`, ved bakom stängsel | **ja till formen** | Packas om när den slutliga `faggot` är inne |
| `wall_stair`, trappa och kåltäppa | **ja till formen** | Bäst av de tio, för täppan syns från gatan |
| `wall_alley`, ved och tvätt | **ja till formen** | Två travar, en hel och en nästan slut |
| `wall_west`, två skjul | **ja till formen** | Gaveln är vit nära och på håll |
| `wall_mended`, strävpelare och plank | **ja till formen** | Pelaren och planken syns som en sak |
| `wall_ovens`, ris och tunnor | **ja till formen** | Packas om när den slutliga `faggot` är inne |
| `wall_yarn`, plank och garn | **ja till formen** | Härvorna, se `wall_leases` |
| `wall_byre`, ris och hage | **ja till formen** | Packas om när den slutliga `faggot` är inne |

**Knippena av ris** (`faggots`: bagarna, `ovens`, `byre` och `corner`): **ja till formen**, sett i Blender nära och från gatan (`riset-slutlig.patch` hos tråden som ritar norr). Kärvar med midja, mörk botten med
avskurna kviständar, och ingen svart vägg där översta knippen är tagna. Trianglar: 14 804 hos bagarna (testet i `fronts/tests.rs` tillåter 15 000), 5 396, 4 862 och 5 687 i de andra tre.
Provat och förkastat: kvistar också i änden mot muren; de syns inte från sidan.

**Flätverket** (`wattle`) är rättat och läses inte längre som en korg.

## Den enkla formen

Den tar över 95 m från **sträckans mitt**, inte från saken. Därför ser man den på närmare håll än 95 m: veden i `wall_stair` från omkring 60 m, tvätten i `wall_alley` från 62, veden där från 66 och
strävpelaren i `wall_stair` från 79. Räknat från platser på gatan, med fri sikt förbi husen men **utan tornen**. Räknat med dem syns veden i `wall_stair` aldrig så
nära (först på 117 m), men veden i `wall_alley` från 63 (rättat efter tråden som ritade om sträckorna). Den måste alltså likna mer än den gör nu.

| Sak | Ljuset, enkel mot riktig, i samma bild | Ändra |
|---|---:|---|
| Strävpelare | 0,36 | Lika ljus som den riktiga, och ljusa hörnstenar i två lodräta band |
| Trappans trädel | | **Nej, och den finns på tre ställen.** Den blir lösa klossar, och avsatsen är borta. Rita trappstegen som en hel yta, två vangar och ett räcke som balkar på 0,12 m, och avsatsen med sitt räcke. *Provat på `wall_watch`: då läses den som en trappa, för 28 trianglar till* |
| Vedtrave | 1,1–1,5 | Blir en ljusare brädlåda. Omkring 0,7 av tonen och ingen lodrät ådring |
| Ris | 1,6 | Mörkare, och ådringen åt samma håll som riset |
| Flätat stängsel | 0,8 | Ådringen ska ligga ner. Nu blir flätverket ett plank |
| Plank på strö | 0,8 | Gavlarna lika ljusa som långsidan |

**Norr på 100 m, ur `ddcb0d5c`:** `masons`, `wheels` och `muster` **ja**: siluett, tak (0,90–1,29 av den riktigas ljus) och stolpar stämmer i båda städerna; skjulens brädsidor är 1,2–2,2 gånger för ljusa, ta dem till
omkring 0,6. `kiln` **ja** när stenmuren är omkring 1,75 gånger ljusare (0,57 nu); den svarta lådan under taket får hyllans bruna ton. Trappan vid `stone_gate` var 0,48–0,59 av ljuset. **Allt det här är rättat i `b8066883`, och trappan har fått ja.**
Alla 13 är ritade om nära och på håll. Kvar och litet: de gröna och blåa dörrarna i stängslet på lott 2 (`wall_leases`) är bruna på håll. Titta på dem vid bytet på 95 m; packa inte om bara för det.

**Rättat av ägarna i `4a3e05a` och `68bc8117`,** men de nya är inte mätta. **Nytt på bladen från norr** (`7-langt-hall.jpg`), att rätta: garnet blir sju breda flaggor i andra färger än de riktiga (samma färger, en smal remsa per grupp av härvor); bönstörarna
blir svarta taggar (en ljus stång på två stolpar räcker); skjulens tak blir omkring dubbelt så ljusa och stolparna försvinner (halva tonen, och behåll de två yttersta stolparna); murtrappans steg blir svarta och ljusa ränder
(hälften så stor skillnad mellan dem). Uppmätt i söder: plankens gavel och trappans stenfot är 0,2 av ljuset, och risets framsida 2,5.

Talen är mätta i bilderna över ett område där lite av bakgrunden är med, så skillnaden är snarast större.

## Samma idé två gånger

| Idé | Var | Beslut |
|---|---|---|
| **Tom krok** | övningsplatsen, packsadlarna, brandskjulet | **Övningsplatsen behåller den,** för loren bär den. Brandskjulet får en hink till. Hos sadlarna hänger grimman kvar över en tom plats på stången: ett djur saknas, inte en krok. Orkestratorn har tidigare berömt båda, så säg till om det ska vara tvärtom |
| **Tvätt** | slussluckorna, fronten `omb_i0254`, brandskjulet, bagarna, handkärran, gränden | Lise Pikes två (luckorna och fronten) är en plats och får vara kvar. Bagarnas lina får bara vita, lika långa bakdukar. De andra är vardag och får vara |
| **Ved och ris** | galleriet `omb_i0240` och nästan alla sträckor | Galleriet är det man ska minnas. Därför bort med riset vid ugnen mitt emot |
| **Udda dörrar, luckor och brädor** | stängslet på lott 2, fronten `omb_i0015`, båten | Ja till alla tre om färgerna skiljer sig. Luckorna får inte ha båtens rött och grönt |
| **Vedtravar** | `wall_reed`, `wall_alley`, `wall_stair`, i skjulet i `wall_corner` | Får vara vardag, men de tre fria ska inte vara lika. `wall_alley` ändras |
| **Last i bommen** | fronterna 1, 8, 11 och 12 | Hinkarna och balen är det man minns på 1 och 8. På 11 tar falluckan över, och på 12 dammet. Säckarna i de bommarna får vara vardag |
| **Garn över gatan** | `wall_leases`, `wall_yarn` | Blandade färger i norr, en färg per lina i söder |
| **Skjul med verktyg** | `wall_watch`, `wall_west` och flera av arrendena | Vakten behåller dem. I väster behövs de inte |
| **Kärror** | Stone House, handkärrans hus, hjulmakaren, gaturensarna, klockformarna | Handkärran i gården med klockformarna stryks |

## Mitt emot

Dömt ur `11bcb2a`, och 9, 11 och 12 ur `a276c668`, i Blender på dagen, den klättrande staden. Den platta staden och kvällen klockan 19.30 är sedda i Blender (`09565faf`): **ja på alla tolv** i båda. Pannorna, lakanen, rockarna och den röda fronten bär bäst på kvällen. Barnens
tavlor syns bara nära då, och det får de. Ruskan vid krogen är mörk mot mörkt, så lyktan där behövs: häng den **vid ruskan** på vägg 0, inte vid dörren, så att den lyser på bladen och ruskan. Ritaren tänder
varken fönster eller lyktor. I spelet kan fem hus få ljus i fönstren (6, 4, 7, 9 och 10), så de har alla fått en kvällsbild i kameralistan.

**På håll** är siluetten rätt för alla, men fem hade fel färg och skulle ha hoppat vid 95 m: 12 (gavlarna röda i stället för vita, säcken nästan svart), 11 (säckarna i bommen nästan svarta, säcken i luckan för ljus),
6 (gavelns murgröna borta), 9 (burspråket dubbelt för ljust) och 1 (hinkarna en stor mörk låda). **Rättat och packat i `946072a1`, och ja** efter att alla tolv ritats om: också pannväggen på 2 har sina färgfält, och vedgalleriet på 3 är mörkt med stolpar. Raderna från andra gator är
oförändrade, siffra för siffra (`harne_road`, `cinder_row`, `needle`, `fabric_way`, `river_cartway` jämförda). Kvar och litet: den röda biten av markisen på 1 är vit på håll.

| Hus | Dom | Ändra före packningen |
|---|---|---|
| 1. Hinkarna i bommen | **ja till formen** | |
| 2. Väggen av felbrända pannor | **ja till formen** | Starkast av de tolv |
| 3. Galleriet fullt av ved | **ja till formen** | |
| 4. De tre rockarna | **ja till formen** | Läses som tre karlar. Litet: fållen är en rund ring som på en lampskärm. Tryck ihop den framifrån och bak, till omkring hälften |
| 5. Luckorna från andra hus | **ja till formen** | |
| 6. Krogen | **ja till formen** | Bladen bär huset. Ruskan är liten och mörk mot ett mörkt hus: gör den omkring en och en halv gång så stor |
| 7. Lakanen | **ja till formen** | |
| 8. Den fulla luckan | **ja till formen** | |
| 9. Det röda burspråket | **ja till formen** | Bredare och djupare i `a276c668`, och nu ett burspråk. Rött får det vara, det hör ihop med den röda namntavlan i stallet mitt emot |
| 10. Barnens tavlor | **ja till formen** | Katten syns från gatan |
| 11. Säcken i falluckan | **ja till formen** | Säcken sticker ner ur golvet mitt över dörren mot gatan (`a276c668`), och skuggan av den faller på dörren |
| 12. Barkdammet | **ja till formen** | Nu en av de starkaste. Fronten är röd med timret, och de bleka fälten efter luckorna syns nära (`a276c668`). Litet: markisen och säckarna är korallröda i solen, ta ner dem till 0,8 av ljuset och lite mot brunt |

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

`indata/kameror-55.tsv` har 213 lägen, och `korningar55.py` gör dem och disets lista till 33 körningar med 573 bilder i `indata/korningar-55.tsv`. Räknat är omkring
en timme och 40 minuter tillsammans, och därtill 33 starter av spelet. Det är inte provkört.

| Jobb | Bilder | Vad |
|---|---:|---|
| `55-a-ringen` | 52 | samma kameror som i 53, med 1 000 extra. Lägg dem bredvid 53. Sex lägen i väster är flyttade in innanför muren |
| `55-b-platser` | 132 | varje plats i sitt eget ljus: söder 9:30, norr 13, öster och nordväst 15, väster 17:36. De avgörande också i platta staden. Och husens nya tak och gatan i väster, se nedan |
| `55-c-ljus` | 161 | de 18 som alltid tas, och kväll, natt och regn |
| `55-d-byte` | 16 | åtta platser på 97 och 93 m. Bilderna i ett par ska se lika ut |
| `55-e-folk` | 12 | The Cut klockan 10, 10:30 och 11. Någon ska stå närmare än 30 m i två av tre |
| `55-g-hall` | 82 | den enkla formen på håll: stadsmuren, gator från 54 och utsikten från tornen. Se nedan |
| `55-f-dis` | 118 | diset, med och utan spakarna. Se nedan |

- **Räcker inte natten:** ta `a`, `b` och `c` i den klättrande staden först, de tre klättrande i `g`, och de sex första i `f` (omkring 6 minuter och sex starter). De räcker för att välja disets styrka på dagen.
- **Kontrollerat:** ingen kamera i gatuhöjd står i ett hus eller i ett hinder, och ingen har ett hus tätt framför sig, räknat på planen och på hindren i det hopslagna bygget `0dc20ab1`. De på 22 m och högre är bara räknade mot planen. Flyttas en plats, flytta kameran.
- **Flyttade efter hopslagningen:** `mitt-bark-b1`, `mitt-bark-bn` och `mitt-sacks-s2`. Barkens travar och ett stängsel stod i vägen, och det syntes först när fronten och murens fot ritades från samma plats.
- **Flyttade efter fronternas rättelser:** `mitt-kiln-k3`, `mitt-river_gates-t1` och `mitt-loads-l3`. Nya: `mitt-sacks-sn4` och `mitt-bark-bn`.

### Taken och gatan i väster

Det här kom först med hopslagningen (`b78eae26`, `0dc20ab1`), så ingen har sett det i någon förhandsbild. Körningarna heter `tak-och-mark-…`.

- **`tak-…` (13 lägen):** de tolv husen mitt emot muren har fått egna tak i stället för det enkla, 31 grannhus en annan pannfärg och `omb_i0037` ett nytt utsprång. **Nej** om taket sticker ut genom fronten, om det finns en glipa mellan dem,
  eller om bommen, vedgalleriet eller murgrönan går in i taket. Grannhusens nya färger får inte göra att de starka fronterna (2, 9 och 12) drunknar.
- **`mark-torn-…` (3 lägen):** gatan innanför västra muren går nu runt tornen. **Nej** om stenen går in i ett torn eller om svängen ser klippt ut.

### Den enkla formen på håll

Hopslagningen (`665764f9`) ritar det som är långt bort i färre nät, och det rör också former som fick ja i 54. Gatornas mörka ytor ligger i ekens nät, stadsmurens sten i ett enda nät med
omräknade färger, och det som står vid murens fot försvinner helt på 450 m. Bara i spelet ser man om färgerna stämmer.

**Muren byter form på 156 m från mitten av varje bit, tornen redan på 120 m.** På 100 till 150 m är alltså muren den riktiga och tornen den enkla. Därför är de flesta lägena på 145 m: mitten
av bilden är då riktig, och sidorna och tornen enkla, i samma bild. På 175 m är allt enkelt.

| Körning | Bilder | Så döms den |
|---|---:|---|
| `hall-muren-klattrande` | 30 | utifrån och inifrån på alla fyra sidor, längs muren från ringgatan, och från tornen. **Nej** om man ser var en bit slutar och nästa börjar, eller om tornen har en annan ton än muren |
| `hall-muren-fin-klattrande` | 30 | samma lägen med `CATHEDRAL_FINE_EVERYWHERE=1`: muren har sin riktiga form överallt, och namnen slutar på `-fin`. Lägg paren bredvid varandra. Raden `[afar] CATHEDRAL_FINE_EVERYWHERE` ska stå i loggen. Spaken ändrar också annat på håll, men inte gatornas fronter |
| `hall-gator-klattrande` | 12 | sex gator från 54, ett par var: tre meter före och tre meter efter bytet. Bilderna i ett par ska ha samma ton i portar, luckor och under utsprången |
| `hall-platt` | 10 | de avgörande i den platta staden |

- `mur-grans-…` och `mur-luft` har samma namn, läge, dag och klockslag som i 54. Lägg dem bredvid de bilderna.
- `hall-450-nara` och `hall-450-bort` är gaturensarnas gård strax före och efter 450 m. **Nej** om man ser att den försvinner. `hall-torn-sydost` visar ett hörn där allt vid foten redan är borta.
- Gatorna har ingen spak för den riktiga formen på håll. Är ett par tveksamt: kör `hall-gator-klattrande` en gång till med spelet från 54, om det ligger kvar på datorn.
- Flyttad: `mf-sleeper-trappaC` stod med ett hus framför sig. Nu ser den trappan och sovplatsen.

## Diset

Diset är ljusare i klart väder i 55 (`50ddf61e`). Det går bara att döma i spelet. Listan är disets egen, `indata/dis-55.tsv` (`260a18f5`), 14 körningar med samma kameror:

| Namn | Spak | Diset | Raden i loggen |
|---|---|---|---|
| utan ändelse | ingen | 1,44 gånger ljusare, som det är i 55 | |
| `-125` | `CATHEDRAL_FAIR_HAZE=1.25` | 1,25 gånger, bara mitt på dagen, i båda städerna | `[weather] CATHEDRAL_FAIR_HAZE` |
| `-forut` | `CATHEDRAL_DARK_HAZE=1` | som i 54 | `[weather] CATHEDRAL_DARK_HAZE` |

`CATHEDRAL_FAIR_HAZE` finns först i `260a18f5`. Saknas raden i loggen är den ändringen inte med i bygget, och då är bilderna inte till någon nytta. De går på dag 2, som i 53 och 54, så att de går att lägga bredvid.

**Räknat mitt på dagen, inte sett** (avstånd till disbandet i steg av 255; sikten är antagen till 700 m i den klättrande staden och 340 i den platta):

| Yta | Klättrande | Platt | Betyder |
|---|---|---|---|
| Mörka tak | 200 m: 65 blir 72. 300 m: 44 blir 45 | 100 m: 65 blir 71. 200 m: 27 blir 25 | De blir ljusare, men skiljer sig lika mycket från diset som förut |
| Rött tegel, hur rött det är | 200 m: 58 blir 48. 300 m: 26 blir 15 | 100 m: 58 blir 47. 200 m: 2 blir −4 | Tappar en femtedel eller mer av färgen |
| **Ljus puts och kalksten** | 100–300 m: från 14–22 steg ljusare än bandet till 1–2 | 100 m: från 18 till 2. 200 m: från 7 till 0 | **Här är risken:** ljusa hus kan smälta ihop med diset |

**Titta först på** ljusa hus mot bandet i `him-torn-vast-dag`, `him-torn-ost-dag`, `dis-bort-dag`, `him-cut-dag`, `him-gradine-dag` och `kv-S-07`, och börja med den platta staden.
**Nej** om ljusa hus försvinner mot bandet, eller om tegel inte längre läses som rött på 100 m i den platta staden och 200 m i den klättrande. Är `-125` bättre
blir `FAIR_HAZE` 1,25; räknat ger det 5–10 stegs skillnad i stället för 1–2. Syns bandet ännu: höj mot 1,6. Disets tråd har räknat om talen och fått detsamma.
