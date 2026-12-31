Status: 2026-12-31 · **Valen är godkända, koden skrivs på grenen `claude/project-thread-8vd5z6`.** Byggs ovanpå 55 och går in efter 55.

# Wool Gate och Harne Gate stängs på natten

Användaren 2026-12-30, på frågan om de två portarna ska stängas på natten: "Ja, absolut, och se till att hantera alla edgecases där."

Klockan 21, vid The Snuffing, går ett fällgaller ner i båda portarna. Klockan 7, vid Dayspring, går det upp igen. Det är samma tider
som River Gate och Stone Gate har i dag. Fällgallren finns redan: de hänger uppe i valven sedan bygge 53 och stoppar ingen.

## Så fungerar River Gate och Stone Gate i dag

Läst i `src/city/gates.rs` på `1fdfe43d`:

* Bladen är stängda under The Snuffing, The Watch och The Kindling, 21 till 7. Klockan i simuleringen bestämmer, ingen person.
  Vakten går hem klockan 21, och bladen stängs även om vakten är någon annanstans.
* Rörelsen går i verklig tid: 5,5 sekunder för bladen, 3,5 för River Gates bom. Den är likadan när tiden går 60 gånger så fort.
* Går klockan över 7 eller 21 rör de sig, med ljud. Vid start står de rätt från början, utan ljud. Finns ingen klocka står de öppna.
* Hindret slås på först när bladen har mötts. Den som då står i springan knuffas ut åt det håll som är närmast.
* **Simuleringen vet ingenting om portarna.** Den säger bara åt folk att "the gates are shutting" klockan 21.

## Vad som är läst och vad som är påhittat

| Läst i loren | Påhittat här |
|---|---|
| Vid The Snuffing stängs portarna, och brunnarna låses | att det är fällgaller som stänger de två |
| Common Bench bestämmer tiderna | att vakten i tornet sköter gallret på natten |
| Renn Skell håller Harne Gate "from Dayspring to the Snuffing" och har två gånger nekat pengar för att vara långsam med bommen | att den som kommer sent utifrån blir insläppt, utan pengar |
| Colm Vell håller Wool Gate, talar långsamt och prövar varje påstående | att ingen släpps ut före Dayspring |
| Vakten har en stuga uppe på Harne Gate, och loft och torn finns i Wool Gate | vad den i tornet säger |

Ingen ny person läggs till. Den som sköter gallret på natten syns inte, precis som ingen syns när River Gates bom går upp.

## Räknat före bygget

Ett dygn i varje körning av simuleringen i bygge 55, i båda städerna, med Brede-vagnen (dag 2) och Lantern Road-vagnen (dag 5):

* **Ingen i staden kan komma utanför muren.** Inget ställe i gångnäten ligger utanför den. Alla som bor, arbetar eller har ärenden gör det innanför.
* **Wool Gate:** ingen kom närmare gallret än 19 meter, varken dag eller natt. Nätet slutar där.
* **Harne Gate:** djurskötarna arbetar i valvet från klockan 5. Den som stod längst ut stod på z −467,9. Gallret hänger i dag på
  z −466,8, så en till åtta personer hade stått i det eller på fel sida om det före klockan 7, och en plats för den som söker skydd för regn ligger också där.
* **Vagnarna:** Brede-vagnen var ute klockan 18.36 och Lantern Road-vagnen mellan 19.52 och 20.04. De har alltså en till två och en halv timme
  till godo. De kan bara bli sena om någon håller kvar dem, till exempel spelaren i ett samtal eller lagen.

## Så ska det bli

### Gallren

* Gallret tas ut ur murverket och blir en egen rörlig del i `assets/places/gates.bin`, en för varje port, med en enklare form på håll.
  Uppdraget ser det ut som i dag. Nere står järnspetsarna på hällarna.
* **Wool Gates galler** fyller hela valvet. Uppdraget göms det i ulloftet.
* **Harne Gates galler** är 8 meter högt. Valvet är 12,6 meter. I spetsen ovanför sitter ett **fast galler** i muren, från 8 meter upp till valvet,
  20 centimeter innanför det rörliga. Det rör sig aldrig. På dagen hänger det rörliga framför det. Uppdraget sticker överkanten upp två
  meter bakom tinnarna på muren, bredvid vaktens stuga.
* Det fasta gallret är åtta meter upp och är inte i vägen för folk eller vagnar. Det rörliga går fritt förbi det, med minst två centimeter emellan.
* Kragstenarna under valvet har en springa som gallret går i, i båda portarna.
* **Harne Gates galler flyttas 1,7 meter utåt**, till z −468,5. Då är varje plats där någon kan stå på stadens sida. Gångnäten behöver inte
  bakas om, och sparningar från 55 går att ladda.
* Gallret går ner på 5,5 sekunder och upp på 7. Rörelsen går i verklig tid, som de andra portarna.
* Hindret följer gallret, så att det stoppar från järnspetsarna och uppåt och aldrig mitt i luften där inget galler syns.
* Man ser genom gallret. Det går att tala, peka och byta saker genom det. Bladen i River Gate och Stone Gate skymmer som förut.
* Ljudet är det som finns, kedjan i Chain Well. Inget nytt ljud köps.
* I båda städerna sitter gallret på samma höjd över gatan, den höjd som portens torn har.

### Kantfallen

| Läge | Vad som händer |
|---|---|
| Någon står under gallret när det ska ner: spelaren, en person eller en hund | Det stannar 2,6 meter upp och väntar. När de har gått därifrån, åt vilket håll som helst, går det ner |
| De står kvar, eller går in och ut under det | Efter 20 sekunder går det upp igen hela vägen. Det går ner först när ingen har varit där på tre sekunder. **Det står aldrig halvvägs för alltid** |
| Spelaren springer in under det medan det går ner | Det väntar redan när spelaren är två meter bort. Har det kommit lägre än 1,9 meter går det inte att gå under, och det stoppar som en vägg |
| Spelaren hoppar under det | Det stannar högre upp. Det går aldrig ner genom någon och trycker aldrig ner någon i marken |
| Spelaren är utanför när det är stängt | Vakten i tornet säger till på 22 meters håll att det går att ropa. Från 8 meter står det "O: call the watch to lift the grate" tills någon ropar. Gallret går upp, väntar tills spelaren är inne och går ner två sekunder senare. Det kostar inget |
| Den som håller porten sover, är borta, gripen eller upptagen | Det gör ingenting: den som svarar är vakten i tornet, som inte är en person i simuleringen och alltid är där |
| Mikrofonen, språkmodellen eller hela simuleringen är av | Det gör ingenting: ropet är en tangent, och varken den eller texten går genom dem |
| Spelaren siktar på någon innanför gallret medan det går att ropa | Raden om att ropa står kvar först, och vad man kan göra med personen står efter |
| Spelaren ropar men går inte in | Gallret är uppe så länge spelaren står kvar, som mest 90 sekunder, och 20 sekunder efter att ingen är nära. Det går alltid att ropa igen |
| Andra står nära när spelaren blir insläppt | Ingen annan går ut, för ingen i staden har någon väg dit. Den som står under gallret väntar det på. De som står bredvid är inte i vägen |
| Någon annan än spelaren står utanför | Ingen kan komma dit i dag. Händer det ändå ser vakten dem på 8 meter och lyfter gallret utan rop, tills de är inne |
| Spelaren är innanför och vill ut på natten | Vakten säger nej: "Nobody goes out before Dayspring." |
| Spelaren står vid River Gate eller Stone Gate på natten | Det står att porten är stängd till Dayspring. Utanför står också att vakten släpper in sena vid Wool Gate och Harne Gate. Det går att gå runt muren |
| Spelaren flyger | Gallret stoppar där det är, och det fasta i Harne Gates spets likaså. Det går att flyga över muren |
| Spelet sparas medan gallret rör sig | Rörelsen sparas inte. Efter laddning står gallret där klockan säger, utan ljud. Står någon rakt under det väntar det uppe |
| En sparning laddas där det är en annan tid på dygnet | Alla fyra portarna står rätt direkt, utan ljud. I dag kan River Gate och Stone Gate börja röra sig efter en laddning |
| Tiden går 10 eller 60 gånger så fort | Gallret rör sig i sin egen fart. Vid 60 är natten 25 sekunder, och vänder klockan mitt i går gallret tillbaka därifrån det är |
| Klockan ställs om eller går baklänges | Gallret ställs rätt direkt, utan ljud |
| Simuleringen har inte startat eller är av | Portarna är öppna, så att ingen låses in |
| Brede-vagnen är sen | Gallret går inte ner, eller går upp, så länge vagnen är inom 60 meter från Wool Gate mellan klockan 21 och 2. Det går ner när den är borta |
| Lantern Road-vagnen är sen | Den går genom Stone Gate, och där är det som i dag: den går rakt genom de stängda bladen. Se `folk_i_de_stangda_bladen.md` |
| Vagnen hinner inte alls | Som i dag: sällskapet stannar i staden över natten, och nästa resa ställs in |
| Vagnen på morgonen | Kommer klockan 7, när gallret går upp. Hästen är 11 meter innanför gallret, så inget går genom det |
| Djurskötarna i Harne Gate före klockan 7 | Arbetar innanför gallret, som i dag |
| Extra invånare och folk på ärenden | Har inga platser utanför. De som står i valvet på Harne Gate står innanför |
| Hundar, grisar, katter och hönor | Går aldrig ut ur staden |
| Regn | Platserna för den som söker skydd ligger innanför gallret |
| Någon förs till porten av lagen | Porten är också en vaktplats. Den som hålls står innanför |
| Någon går hem sent | Alla hem ligger innanför muren, så ingen stängs ute från sin säng eller mat |
| Vägar runt en stängd port | Behövs inte, för ingen väg går genom gallret. Ett prov håller fast det i båda städerna |

### Vad folk vet och säger

I dag vet alla vad klockan är, med en rad som följer med i prompten. Tre av raderna ändras:

| Tid | I dag | Blir |
|---|---|---|
| The Snuffing | curfew; the gates are shutting and the streets are clearing | curfew; the gates are shut and the streets are clearing |
| The Watch | deep night; the streets are empty but for the watch | deep night; the gates are shut and the streets are empty but for the watch |
| The Kindling | before first light; the working city is already stirring | before first light; the gates are still shut, but the working city is already stirring |

De som står vid Wool Gate eller Harne Gate på natten får en rad till: vakten i tornet lyfter gallret för den som kommer sent utifrån, men släpper
ingen ut före Dayspring. Raden kostar inget mellan 7 och 21.

## Det som inte ändras

Gångnäten, sparningarnas format, personerna, husens höjd, River Gates och Stone Gates blad och tider. 55 har 3 924 meshar, och med gallren blir det 3 931.
Trianglarna i vyn från Wickmarket går från 3 228 386 till 3 228 482, av högst 3 230 000.

## Prov

* Schemat, rörelsen och väntan för gallren: upp, ner, vändning mitt i, spelare under, laddning, 60 gånger fart, ingen klocka.
* Rop utifrån och nej inifrån. Vagnen som är sen.
* Spelarens kropp mot gallret i båda städerna: stoppas nere, går fritt när det är uppe, hamnar aldrig inne i det.
* Ingen plats i gångnäten ligger i gallret eller utanför det, i båda städerna, och ingen väg går genom det.
* Sikten går genom gallret men inte genom bladen.
* Formen: gallret når marken, fyller valvet och ryms i loftet, och uppdraget är det på samma ställe som förut.
* Raderna i prompten.
* En slump av kroppar som hoppar in och ut under gallret i tjugo minuter: det är aldrig mer än en halv minut mellan uppe och nere.

Kvar till datorn, en natt: bilder av båda portarna öppna, stängda och halvvägs, i båda städerna, och en gång genom med spelaren. Granskaren sa ja till
formerna 2026-12-31 och vill se det här i spelet:

* Syns gallret mot natthimlen, från gatan och utifrån?
* Flimrar de dubbla stängerna i Harne Gates spets på dagen när man går?
* Bytet till den enkla formen på 120 meter, med gallret nere och uppe.
* Går stadens fönsterkarm vid gluggen i Harne Gate fri när gallret rör sig?

## Fel i dag som hittades på vägen

I 55 syns himlen i en springa ovanför bågen i Harne Gate, Wool Gate och Stone Gate, från landsidan på mer än 120 meters håll. Den fanns bara i den enkla formen
och är rättad i samma packning här.

Folk står i River Gates och Stone Gates stängda blad. Det rättas nästa gång näten bakas: `folk_i_de_stangda_bladen.md`.

## Valen

Orkestratorn sa ja till alla sju 2026-12-31. Tilläggen då: vakten går alltid att nå, gallret väntar på alla och aldrig för alltid,
och Harne Gate visas i bild. De står i tabellen ovan.

1. **Fällgaller, inte blad.** De finns redan i båda portarna, och ett valv på 14 meter behöver annars två nya blad.
2. **Samma tider som de andra: 21 till 7.**
3. **Den som är ute sent blir insläppt utan att betala, men ingen släpps ut.** Annars står spelaren ute i upp till 25 minuter. Det andra är att ta
   betalt, men loren säger att Renn Skell inte tar emot pengar för porten.
4. **Harne Gates galler flyttas 1,7 meter utåt i stället för att näten bakas om.**
5. **Harne Gates galler är 8 meter högt, och i spetsen ovanför sitter ett fast galler.** Ett helt galler skulle sticka upp sex meter över muren på dagen.
   Först föreslogs en öppen spets, men den såg ut som ett staket i valvet. Granskaren dömde ut den och orkestratorn ändrade valet 2026-12-31.
6. **Gallret väntar på en sen vagn.**
7. **Felet med folk i bladen** får en egen fil och görs när näten bakas nästa gång.
