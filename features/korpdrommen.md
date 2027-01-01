Status: 2027-01-01 · **BYGGS, till bygge 60** ovanpå 59 (`037416e1`). Rasmus har valt vad man gör i drömmen. Hen får frågan en gång till,
med film eller bilder ur spelet och en mätning från luften, innan bygget görs klart.

# Korpdrömmen

När man sover i sitt eget rum kan man drömma. Då är man en korp som flyger över staden i 3–4 minuter. Det finns tre saker att göra, och man
väljer själv i luften.

**Rasmus ord (röstsamtal 2027-01-01):** "om man går och lägger sig och sover så kan man ju då drömma. Och det hade ju varit coolt om
man då kan ha en scen som är liksom att man är korpen som flyger runt ... måste det vara tydligt då att det är en drömscen ...
Och så har man typ så här kanske 3-4 minuter på sig som korp att göra någonting."

## Vad Rasmus har bestämt

* **En och samma dröm**, inte tre olika. "men så får man välja vad man ska göra i drömmen då."
* **Tre saker att göra:** riva tornet innan klockan slår, stjäla till boet, och flyga med flocken.
* **Det är realistiskt.** "Ingenting här är ju omöjligt att det skulle kunna hända." Tornet bygger sig inte självt. "däremot ska du ju kunna då
  plocka ut delarna på tornet och då faller det ner."
* **Flocken slutar i rosfönstret.** Alla korpar flyger in i katedralens stora fönster. Man ser dem före en slå i, falla ihop och dö. Målet är
  att man också flyger in i det. Man faller i första person, med blicken mot marken, och vaknar precis när man slår i den.
* Att se genom en korps ögon i vaket tillstånd blir det inte ("lite väl magi").
* **Inte avgjort:** om något i drömmen ska vara sant när man vaknar. Frågan är ställd, se nedan.

## Drömmen, från säng till säng

1. **Man somnar i sin säng.** Det blir mörkt. Man hör klor mot trä, och sitter på räcket högst upp på ställningen runt det norra tornet, där
   korparna bor.
2. **Man flyger.** Musen styr, W slår med vingarna, och släpper man glider man. Man dyker fort och stiger långsamt. Röken ur skorstenarna
   lyfter den som flyger genom den. Man ser sin näbb och sina vingspetsar i bildens kanter.
3. **Det syns direkt att det är en dröm**, på ljuset, färgerna och tystnaden. Gatorna ligger under en vit dimma så att bara tak och torn sticker
   upp, och bilden är som målat glas. Man hör bara vinden och vingarna. Ingen text och inga mätare syns. Det som händer är sådant som kan hända.
4. **Från räcket syns allt man kan göra, utan någon meny:** något glimmar nere i dimman, flocken lyfter, och en kil sitter
   löst precis bredvid en.
5. **Ett enda fönster i staden lyser, och det är ditt.** Landar man på fönsterblecket ser man in på sig själv, som ligger och sover. Då vaknar
   man. Så kan man sluta när man vill. Esc väcker också.
6. **Annars slutar den när morgonen kommer.** Ljuset stiger över taken, klockan slår, och man vaknar i sängen.

### Riv tornet innan klockan slår

I drömmen är det norra tornet skadat. En stor spricka går genom murverket högst upp, och kronan hålls uppe av stöttor och av ställningen, där
korparna bor. Stöttorna sitter med kilar och rep. Med näbben drar man ut kilarna och repar upp knutarna, en i taget. Det som satt fast där
lossnar och faller. Det knakar, sprickan öppnar sig, och kronan lutar mer och mer. När tillräckligt är borta ger ställningen vika och tar med
sig det spruckna murverket, så att tornets topp rasar ner över torget. Hinner man inte innan klockan slår står det kvar.

Rasmus ville att ett torn verkligen rasar ("det hade ju varit väldigt coolt om det var verkligen en scen där liksom ett torn rasar") och svarade
"Ja, det blir bra" på frågan med två vägar. Samordnaren tolkar det som sprickan och stöttorna, inte spiran av trä och bly. Raset ska visas för hen
innan bygget görs klart. Katedralen i den vakna staden är oförändrad. Loren har en ställning som rasade (F.132,
`lore/core_lore/calendar_and_history.md`).

### Stjäl till boet

Tre saker glimmar genom dimman, långt från varandra. Man dyker, tar en i näbben och bär den till boet i ställningen. Den är tung, så man
sjunker och får leta upp rök att stiga på. Sakerna kommer ur ens egen dag: myntet man betalade med, nyckeln till rummet. Boet minns från
natt till natt. När man vaknar är ingenting stulet på riktigt.

### Flyg med flocken

Korparna lyfter, och man flyger med dem genom staden. De flyger fortare och fortare, och vänder till sist hemåt mot katedralen, rakt mot rosen.
Den första slår i glaset och faller, sedan nästa. Den som följer efter in i glaset faller också, landar, och vaknar. Den som viker av lever,
och får flyga vidare bland dem som inte är kvar.

## Är något sant när man vaknar?

| | Vad det betyder | Omdöme |
|---|---|---|
| **A. Bara sådant du redan har hört (rekommenderas)** | När man lyfter en sak ur dimman hör man igen vad någon sade om den, hämtat ur ens egen journal. | Det är minne och inte magi. Man får nytta av att drömma, men den som aldrig drömmer går inte miste om något. |
| **B. Inget** | Drömmen är bara en dröm. | Enklast, och det kan räcka. |
| **C. Ibland något du inte visste** | Man ser till exempel vem som smög i gränden i natt, och det stämmer. | Det är korpens ögon igen, som Rasmus har sagt nej till. |

Oavsett val: ingen i staden vet vad man har drömt om man inte berättar det.

## Vad som redan finns och vad som går

Läst i koden i bygge 59 (`037416e1`), inte provkört i spelet.

* **Korparna** (`src/city/ravens.rs`): tio stycken på tornets yttersta räcke (34; 54; 81). Åtta flyger till slaktarna när morgonklockan har
  slagit, 32 sekunder till Shambles, och hem klockan 18. Boet kan ligga bredvid dem. Ljudet av dem finns (`snd_241`).
* **Flygningen.** Spelet har ett flygläge, men det är byggt för att se sig om: 8 m/s och ingen tyngd. Korpen behöver ett eget, räknat 15 m/s i
  vanlig flykt och 25 i en dykning. Staden är 840 × 700 m. Tre saker på i snitt 250 m håll blir sex vägar, omkring 1 min 40 s i luften, och 3
  till 3,5 minuter med start, letande och dykningar. Det ryms.
* **Taken stoppar för mycket.** Ett hus stoppar en kropp som en låda ända upp till nocken, så korpen skulle stanna i luften ovanför
  takfallet. Regnet känner redan takens riktiga form (`roofs::Rain`), och korpen kan använda samma form för att flyga tätt och landa.
* **Staden står stilla medan man drömmer.** Bakom bilden som spelet öppnar med går ingen tid och ingen rör sig
  (`local_engine::stand_still`). Drömmen kan göra likadant: simuleringen vilar, och natten går först efteråt. Då behövs inga svar från
  språkmodellen, och drömmen kostar inga pengar.
* **Ljuset.** Nästan allt i staden frågar en enda klocka hur ljust det är (`WorldClockState`). När simuleringen vilar kan drömmen ställa den på
  sin egen timme och lämna tillbaka den sedan. Det är inte prövat.
* **Glaset.** Bildstilen Blyglas finns redan på Ö (`assets/shaders/art_style.wgsl`). Drömmen får en egen variant med dimma upp till takfoten, räknad i
  samma steg i bilden. Den som spelar i Blyglas ser ändå skillnad, för dimman, tystnaden och det enda ljusa fönstret finns bara i drömmen.
  Vädrets egen dimma duger inte: den lättar när man kommer över 12 m, och den kostade 6 ms per bildruta på Wickmarket.
* **Farten är den stora frågan.** Från luften syns hela staden på en gång. Den enda gamla mätningen därifrån, från sommaren 2026 och före alla
  förbättringar, är 21 ms mot 13,5 på gatan. Dimman hjälper, för det som ligger under den behöver inte ritas: folk, varor och allt på
  marken. Det måste mätas på datorn innan något lovas.

## Så hakar den i sömnen

Sömnen byggs i "Bygg ett eget rum att hyra" till bygge 60 (`features/eget_rum.md` på dess gren). Rummet ligger en trappa upp i The Hungry Ox, med
fönstret mot The Cut vid x −226,8, z −329,2, mot +x, 4,52 m över husets golv. Spelet får en resurs för hur man sover: vaken, ligger, somnar,
mörkt, natten går, vaknar. Drömmen håller kvar i "mörkt" och släpper när den är slut. Tills den finns startas drömmen med ett ord i
`CATHEDRAL_DRIVE`.

**Hur ofta** (lätt att ändra, avgörs när den går att spela): första natten i eget rum alltid, sedan ungefär var tredje natt och aldrig två i rad.
Man kan inte spara eller ladda mitt i en dröm.

## Gränser från berättelsens värld

* **Ingen andra sol på drömmens himmel.** Den syns bara genom rosfönstret inifrån katedralen, aldrig utifrån, och spelet får aldrig
  avslöja vad den är (`lore/second_sun/00_canon.md`, 2 och 3f).
* **Folktron om korparna** (`lore/second_sun/08_folk_culture.md`, punkt 19) får anas men inte bekräftas: inget i den vakna staden ändras av vad man
  gör i drömmen.
* **Inga nya personer.**

## Etapper

| | Vad | Klar när |
|---|---|---|
| D1 | Korpens flygning och kamera, taken som den kan landa på | Den går att flyga från tornet till Wickmarket och landa, med prov för farten och taken |
| D2 | Drömmens utseende och ljud, somna och vakna, det ljusa fönstret | Man ser på en bild att det är en dröm, och staden är densamma efteråt |
| D3 | Flocken och rosfönstret | Den som följer med till slutet slår i, faller och vaknar |
| D4 | Det spruckna tornet, stöttorna och kilarna | Toppen rasar när tillräckligt är borta, och står kvar annars |
| D5 | Boet och de tre sakerna | Det som man burit hem ligger kvar nästa natt |
| D6 | **Fråga Rasmus igen**, med film eller bilder ur spelet, och mätningen från luften | Rasmus säger ja |
