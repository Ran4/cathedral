# Granskning av formerna i bygge 55

Status 2026-12-30, 18:30. **Formen är godkänd för alla nio platser i söder och väster, fem i norr och öster, sju av sträckorna emellan och nio av de tolv
fronterna.** De får packas slutligt när småsakerna i tabellen är rättade; de behöver inte visas igen före packningen. **Sista ordet sägs i spelet**, för
inget här är sett där.

**Väntar på en rättelse:** riset (bagarna, `ovens`, `byre`, `corner`), nässlorna, dyngan, sovplatsens kalk, och front 9, 11 och 12. **Väntar på nya bilder:** murarna,
hjulmakaren, ugnen och Stone Gate.

**Vad jag har sett:** nya bilder ur Blender av allt som har fått en dom efter klockan 18, på dagen. Klockformarna, övningsplatsen, slussluckorna och flera av sträckorna
också i den platta staden; söder och väster där bara i snabbritaren `fort.py`, som visar form men ungefärlig färg.
**Vad jag inte har sett:** något i spelet, fronterna i platta staden eller på håll, och natt och regn.

**Provat i en egen kopia** med snabbritaren, sedan återställt: det som är märkt *provat*. Övriga förslag är inte provade.

Orden: **ja till formen** = får packas slutligt efter det som står under Ändra. **Ja, preliminärt** = formen håller, visa den igen efter
rättelserna. **Nej** = ändra det som står och visa igen.

## Norr och öster

| Plats | Dom | Ändra |
|---|---|---|
| `wall_moulds`, klockformarna | **ja till formen** | Bäst i norr. Mottot läses spegelvänt från gatan |
| `wall_river_gates`, slussluckorna | **ja till formen** | Båda luckorna syns nu från gatan |
| `wall_muster`, övningsplatsen | **ja till formen** | De tre tomma krokarna läses direkt. Före packningen: dämpa pålarnas färger, för de ser ut som plast. Blanda in omkring en tredjedel av varje färgs egen gråton och ta ner ljuset till 0,75. Orange blir rost, blått blir vejde. Den vita får vara |
| `wall_masons`, murarna | **nej** | Valvet är bra. Stenraderna ser ut som betongblock och storlekarna syns inte. Flytta dem från d 5,6 ut till d 10–13, längs gatan, med 0,30 m mellan stenarna i stället för 0,14. *Provat: det räcker inte. Från `kv-N-03` ser man raden från änden, och den läses fortfarande som en låg mur.* Vrid därför också varje sten 5–20 grader åt olika håll, låt höjderna skilja sig, och ställ varje storlek för sig med 2 m gång emellan. Marken framför den gamla lagningen ska förbli tom |
| `wall_wheels`, hjulmakaren | **nej** | Från gatan (`kv-N-06`) står skjulet framför hjulen, så att det man ska minnas inte syns. Byt plats på dem: hjulen vid u 121–132, skjulet efter. Största hjulet från 0,86 till 1,05 m radie, och två hjul målade, ett rött och ett blått. *Provat utan färg: hela raden hjul syns då från gatan* |
| `wall_kiln`, ugnen | **nej** | Ugnen och torkskjulet är bra. Skärvhögarna är släta lerkullar: gör skärvorna 0,10–0,24 m i stället för 0,05–0,13, 120 i stället för 70, och ge båda kullarna samma kantiga ljus som `crumbled` ger. *Provat: skärvorna syns, men den högra högen är fortfarande slät och behöver fler.* Stryk riset (`faggots`) här, för galleriet mitt emot är fullt av ved |
| `wall_leases`, lott 1 och 2 | **ja till formen** | Litet: varje härva är bredast upptill och ser ut som en vimpel. Vänd på det, smalast vid linan och bredast nertill. Gäller `wall_yarn` också |
| `wall_low_leases`, lott 3 och 4 | **nej** | Nässlorna syns inte från gatan: de står mest vid muren (`1 + 11·r^1,7`), är högst 1,05 m och har för små blad, så lotten ser nyplanterad ut. *Provat: fler av samma sort hjälper inte. Med blad på 0,34 gånger 0,17 m, sex par per stjälk, 1,0–1,6 m höga och närmast stängslet (d 12,2 och inåt) syns de över stängslet.* 75 är för glest, ta omkring 110. Stryk grönkålen och varannan bädd; det betalar trianglarna. `nettle` i `parish.py` används på fler ställen, så skriv en egen |
| `wall_stone_gate`, trappan | nära: **ja, med två ändringar**. På håll: **nej** | Mötet med murgången är bra: avsatsen ligger jäms, utan glapp, i båda städerna. 1. Räckena är svarta, i trappan och på stängslet. De ska ha samma gråa trä som stolparna. 2. Avsatsens räcke slutar i luften. Dra det ända till murgångens kant. På håll, se "Den enkla formen" |
| `wall_sleeper`, sovplatsen | **ja, med en ändring** | Snöret och rummet syns. Men kalken är ljusare än muren i sol, så från gränden ser den ut som en vit dörr. Halva ljuset, lite varmare, och sotad över eldstaden |
| `wall_fire`, brandskjulet | **ja till formen** | Stegar, hakar och en hink på varje krok. Litet: hinkarna är rosa, gör dem läderbruna |
| `wall_rakers`, gaturensarna | **ja, med en ändring** | Slam och aska läses rätt, och facken syns från gatan. Dyngan är gul och spetsig och läses som sand: mörkbrun, 0,9 m hög i stället för 1,35, med rund topp och ljusa halmstrån i ytan |
| `wall_bakers`, riset | **nej** | Bakdukarna är rätta. Riset, se "Knippena av ris" |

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
| `wall_corner`, ved bakom stängsel | **väntar på riset** | I övrigt klar |
| `wall_stair`, trappa och kåltäppa | **ja till formen** | Bäst av de tio, för täppan syns från gatan |
| `wall_alley`, ved och tvätt | **ja till formen** | Två travar, en hel och en nästan slut |
| `wall_west`, två skjul | **ja till formen** | Gaveln är vit nära och på håll |
| `wall_mended`, strävpelare och plank | **ja till formen** | Pelaren och planken syns som en sak |
| `wall_ovens`, ris och tunnor | **väntar på riset** | I övrigt klar. Riset syns över stängslet |
| `wall_yarn`, plank och garn | **ja till formen** | Härvorna, se `wall_leases` |
| `wall_byre`, ris och hage | **väntar på riset** | I övrigt klar |

**Knippena av ris** (`faggots`: bagarna, `ovens`, `byre` och `corner`): de är nu kapade stockar i orange med vässade pålar i änden, och rakt framifrån
ihåliga rör med svart botten. Pålarna kom av mitt eget råd om kvistar 0,3–0,5 m ut, så det drar jag tillbaka. Inga fler kvistar:

1. Kvistarna i änden hälften så långa (0,1–0,2 m) och hälften så breda, lika många.
2. Botten i änden brun, omkring hälften av knippets ton, inte svart.
3. De sex långsidorna i olika ton, 0,6 till 1,3 omväxlande.
4. Färgen från orange till gråbrun.

Visa det en gång hos bagarna, nära och från gatan. Blir det ja där är de andra tre också ja.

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

**Rättat av ägarna i `4a3e05a` och `68bc8117`,** men de nya är inte mätta. **Nytt på bladen från norr** (`7-langt-hall.jpg`), att rätta: garnet blir sju breda flaggor i andra färger än de riktiga (samma färger, en smal remsa per grupp av härvor); bönstörarna
blir svarta taggar (en ljus stång på två stolpar räcker); brandskjulets tak blir ljusbeige (0,7 av tonen); murtrappans steg blir svarta och ljusa ränder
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

Dömt ur `11bcb2a` i Blender på dagen, den klättrande staden. Platta staden, lyktljus och den enkla formen är inte sedda.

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
| 9. Det röda burspråket | **ja, med en ändring** | Nu läses det som en röd dörr. Gör det bredare och djupare: `oriels` från `(0.85, 1.0)` till `(1.45, 1.15)`. *Provat: då är det ett rött burspråk också från 40 m, för 34 trianglar till.* Rött får det vara, det hör ihop med den röda namntavlan i stallet mitt emot |
| 10. Barnens tavlor | **ja till formen** | Katten syns från gatan |
| 11. Säcken i falluckan | **ja, med en ändring** | Falluckan syns bara från gränden, och från gatan är huset ännu en last i en bom, som hus 1, 8 och 12. Byt plats på dem: falluckan på gatusidan, `("trap", -0.02)`, och listen runt gaveln, `("ledge",)`. *Provat: säcken sticker ner ur golvet över gatan mellan portarna, syns från `mitt-sacks-s2` och på 14 m, för lika många trianglar* |
| 12. Barkdammet | **nej** | Fronten blir svagt rosa, och rosa puts finns redan på flera hus i staden. De bleka fälten efter luckorna, som gör det till damm och inte färg, finns inte i koden: `stain` gör bara mörkare. 1. Lägg ett blekt fält i luckans form, med skarp kant, bredvid varje fönster. 2. Färga timret mer (0,30 till 0,55) och markisen (omkring 0,8). *Provat bara punkt 2: fronten blir rödare men det räcker inte ensamt.* |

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

`indata/kameror-55.tsv` har 154 lägen, och `korningar55.py` gör dem och disets lista till 27 körningar med 464 bilder i `indata/korningar-55.tsv`. Räknat är drygt en
och en halv timme tillsammans, och därtill 27 starter av spelet. Det är inte provkört.

| Jobb | Bilder | Vad |
|---|---:|---|
| `55-a-ringen` | 52 | samma kameror som i 53, med 1 000 extra. Lägg dem bredvid 53. Sex lägen i väster är flyttade in innanför muren |
| `55-b-platser` | 111 | varje plats i sitt eget ljus: söder 9:30, norr 13, öster och nordväst 15, väster 17:36. De avgörande också i platta staden |
| `55-c-ljus` | 155 | de 18 som alltid tas, och kväll, natt och regn |
| `55-d-byte` | 16 | åtta platser på 97 och 93 m. Bilderna i ett par ska se lika ut |
| `55-e-folk` | 12 | The Cut klockan 10, 10:30 och 11. Någon ska stå närmare än 30 m i två av tre |
| `55-f-dis` | 118 | diset, med och utan spakarna. Se nedan |

- **Räcker inte natten:** ta `a`, `b` och `c` i den klättrande staden först, och de sex första i `f` (omkring 6 minuter och sex starter). De räcker för att välja disets styrka på dagen.
- **Kontrollerat:** ingen kamera står i ett hus, utanför muren eller i ett hinder, räknat på formen i `fff30df` och `a865dbd`. Flyttas en plats, flytta kameran.
- **Flyttade efter fronternas rättelser:** `mitt-kiln-k3`, `mitt-river_gates-t1` och `mitt-loads-l3`. Ny: `mitt-sacks-s2b`.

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
