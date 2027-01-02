Status: 2027-01-02 · **Inne i develop** sedan 2027-01-01 17:41. Kvar: en natt i rummet i spelet, och höra trappan och knackningen. Bilder i 60:s natt.

# Ett eget rum att hyra

Rasmus 2027-01-01, när idén togs upp i ett röstsamtal: "Ja, men det låter ju roligt. Ta med det som en grej. Och när du väl
bygger det här då, se till att den tråd som börjar bygga det här verkligen utreder ordentligt och gör det liksom till en stor
feature, inte bara en liksom här bara minimum grej."

Idén som hen sa ja till: du hyr ett rum ovanför ett värdshus och betalar per vecka med pengar du har tjänat. Du får en riktig
nyckel. Där kan du sova, spara saker och ställa dem där du vill. Missar du hyran blir värden sur, och till slut byts låset.
Grannarna lär känna dig, hälsar i trappan och märker när du kommer hem sent.

Gränsen från Rasmus: **ingen ny person i rollistan.** Värd och grannar är folk som redan finns.

## Det här blir det

Du kliver in under den målade oxen på The Hungry Ox. Tre meter in i gången är det en öppning på höger hand, med en lykta och en
trappa. Tredje steget knarrar. Där uppe ligger loftet: en smal korridor med grannarnas dörrar, och längst in, runt hörnet, din
egen. Nyckeln går runt i låset. Rummet har snedslitna golvtiljor, ett fönster mot The Cut, en varm skorsten från Bertrans eld
som går upp genom väggen, en målad säng med oxar på, en kista, ett bord och en hylla. En målare som inte kunde betala har bott här och
betalade med penseln: brädorna ovanför sängen är en stjärnhimmel. Det luktar gryta. Under golvet
sorlar krogen till klockan två.

Du ställer ljuset i fönstret, lägger dig, hör klockorna i sömnen och vaknar när Dayspring ringer. Nere i gränden står Bertran
redan vid sin gryta. "You were late. The stair told me."

## Var, och varför just där

**The Hungry Ox, rummet ovanför krogrummet.** Det finns redan i berättelsens värld. Om krögaren Bertran står det att hans mor Nan
"will not take the room above your taproom because she says she is not finished yet". Gazetteern säger att huset har "loft lodging".
Det finns alltså ett tomt rum, en värd med ett skäl att ha det tomt, och ett skäl att inte vilja hyra ut det till vem som helst.

| Prövat | Varför inte |
|---|---|
| Renna Tapsters Bell and Ladle på Bellstand | inget rum är byggt i huset, och ingen text säger att hon hyr ut. Betriss Marle som granne hade varit fint |
| Clemence Pikes pilgrimshärbärge vid Gradinen | licens, stängda priser och pilgrimer: en säng för natten, inte ett eget rum. Hon blir i stället den som ogillar ditt rum |
| Pantbankens loft vid Tallage | rummen är byggda, men fallet An Alibi in Stone spelas där |
| Ett hus som vetter mot en lugn gata | inget liv under golvet, och allt måste byggas från grunden |

**Värd, inte värdinna.** Röstassistenten föreslog en värdinna. Bertran står redan i berättelsen som den som har rummet, och han är den
mjukaste mannen under sitt tak: han driver aldrig in en skuld ("next week, next week"), gråter vid tredje versen och blir lätt sårad.
Att göra just honom besviken känns mer än att bli utkastad av någon hård. Hans mor Nan är den hårda.

**Grannarna** är fyra som i dag saknar fast säng men arbetar på krogen, och vars egna blad säger "a night-to-night lodging, easily
lost". Nu bor de på loftet:

| Vem | Dörr | Vad man märker |
|---|---|---|
| Gude Mere, krogkock, 32 (`p001l`) | den första till höger | pratar när hon är nervös, skrattar åt sig själv |
| Lise Mere, pojken vid kannorna fast flicka, 17 (`p001f`) | samma rum som Gude | talar lågt men låter sig inte pratas över |
| Rohese Dunn, diskar, 52 (`p001d`) | den andra till höger | ställer en rak fråga innan hon hjälper någon |
| Jonet Pell, kock utan arbete, 47 (`p001m`) | till vänster | talar långsamt och prövar varje påstående |

De arbetar till klockan 02:00, som allt krogfolk, och går sedan upp och lägger sig. De sover alltså när du vaknar, och de är på väg upp när
du kommer hem riktigt sent. Att de får en säng ändrar var de är mellan 02 och 07, och ingenting annat.

## Så ser huset ut

Allt räknas från husets första hörn: `u` längs framsidan, `v` inåt och höjden över husets golv. Huset står fem grader snett.
Rummen ligger på samma plats och samma höjd över husets golv i båda städerna. I den klättrande staden ligger krogrummet 0,60 m
högre än gången, så dess tak slutar 3,72 m upp. Loftets golv ligger därför på 3,90 m i båda.

```
 v 27,55 ┌──────────────┬────────skorsten───┐
         │              │                   │
         │ (Bertrans    │   DITT RUM        ▒ fönster mot The Cut
         │  linneförråd,│   4,7 x 6,2 m     │ v 22,03–23,03
         │  slutet)     │   säng, kista,    │
 v 21,2  │    ┌─────────┴──/dörr/───────────┤
         │    │ korridoren runt hörnet      │
 v 19,7  ├────┤   ┌─────────────────────────┤
         │ C  │ k │ B  Rohese Dunn          ▒ v 16,5–17,5
         │Jo- │ o ├─────────────────────────┤
         │net │ r │ A  Gude och Lise Mere   ▒ v 10,6–11,6
 v 9,3   └────┤ r └─────────────────────────┘
              │ trappa, 20 steg à 19,5 cm
 v 3,3   gången ← öppning i gångens högra vägg
 v 0     ═══ dörren under den målade oxen ═══
         u 9       u 11,25  12,45      u 19,55
```

* Trappan är brant men går att gå: 19,5 cm per steg, och spelaren kliver upp 22.
* Fönstret är det fönster som huset redan har på utsidan (1,00 × 1,35 m, underkant 4,52 m). Det, och grannarnas två, är riktiga hål med glas
  som man ser igenom på nära håll, som krogens två fönster. Ditt står på glänt.
* Skorstenen ovanför Bertrans eld går upp genom rummets bortre vägg. I den sitter ett galler, och genom det lyser elden i krogrummet.
* Ljudet: krogens sorl hörs dovt genom golvet och klarare med dörren öppen. Spelmännen som en annan tråd bygger hörs också.
* **Ingen ny bakning.** Folk går på ett nät som bakas från det som stoppar en kropp i gatuhöjd. Allt nytt ligger över det, och trappans
  fot fyller samma yta som väggen gjorde. Prov jämför hindren före och efter.
* Det gamla rummet i Blender rörs inte. Öppningen i gången skärs ur formen när spelet startar, med en karm runt snittet.

## Pengar och villkor

| Val | Värde | Skäl |
|---|---|---|
| Hyra | 12 gnistor i veckan | en limpa kostar 2, en gesälls dag ger omkring 36. "Cloth-poor lodge high and lodge cheap" |
| Pruta | ner till 8, upp till 16 | bara i samtal, om Bertran själv går med på det. Utan språkmodell är det alltid 12 |
| Första veckan | i handen, eller på griffeltavlan | spelaren börjar utan en enda gnista. Bertran skriver upp folk i gränden för mindre |
| Förfallodag | samma veckodag varje vecka, klockan 18 (Lamplight) | sju dygn efter att du flyttade in |
| Hur man betalar | P hos Bertran, eller håll fram gnistor åt honom | båda räknas som hyra så länge du är skyldig något |
| I förskott | högst fyra veckor | så att en lång frånvaro går att lösa |

En speldag är en timme i verkligheten och en natt man sover igenom tar sekunder. En vecka är alltså ungefär fyra timmar för den som sover
varje natt.

## Besluten jag har tagit, lätta att ändra

1. Bertran är värd i stället för en värdinna, av skälet ovan.
2. Man får flytta in på kredit en vecka. Annars ser den som just börjat spela aldrig rummet.
3. Det som ligger i rummet är alltid säkert. Ingen stjäl ur det, och även när låset är bytt får du ut dina saker.
4. Man kan aldrig bli inlåst. Inifrån öppnas dörren utan nyckel.
5. Staden lever natten på riktigt medan du sover, i hög fart bakom svart bild. Ingen hoppar till sin plats på morgonen.
6. Sömnen kräver ingenting och ger ingen kraft. Trötthet för spelaren finns inte i spelet och läggs inte till här.
7. Spelet sparar när du vaknar i din egen säng, på en egen plats (`room`), aldrig över dina egna sparningar.
8. Hela funktionen fungerar utan språkmodell. Med språkmodell gör folk samma saker med egna ord.
9. All text i spelet är på engelska, som resten av spelet.

## Etapperna

Varje etapp är spelbar för sig, går att pröva i båda städerna och pushas när den är grön.

### R1 · Trappan, loftet och rummet

**Vad spelaren upplever.** Öppningen i gången, trappan med det knarrande steget, korridoren med lyktan, grannarnas dörrar och ett rum att
längta efter, men dörren är låst: en skylt säger "ROOM TO LET · ASK BERTRAN AT THE POT". Utifrån ser man ett fönster i The Cut som
verkligen har ett rum bakom sig.

* `assets/world/rooms.json`: fem rum (ditt, tre grannrum, loftet), fem dörrar, noder för trappan och en möbel som öppnas med U, kistan (`ox_chest`). Hyllan,
  bordet, spishyllan, fönsterbrädan, sängen och golvet är ytor som man ställer saker på i R4. Rum och möbler får stå snett: raden `in` pekar ut en ram
  i `frames`, som har hörnet och riktningen, så att dörrar, räckvidd, hörsel och tak följer väggarna.
* `scripts/hungry_ox/loft.py`: formen och ljuset görs i Blender som krogrummets, med ljuset från eld, lyktor, himmel och ljus inräknat i ytorna.
  `src/city/hungry_ox/loft.rs` läser dem, och har hindren ur samma tal. Ett prov lägger dem på varandra.
* Loftet är 48 meshar och ungefär 113 000 trianglar. Ett rum ritas bara när man är på loftet, i trappan eller ser in genom dess fönster.
* Marken: loftet följer husets golv i den klättrande staden (`src/ground.rs`).
* Tak: ingen regnar på i rummet. Karta, rykten och väder säger "a roof".

**Kantfall.** Hoppar man i krogrummet ska man inte räknas som på loftet. Kameran får inte se ut genom en springa mellan golv och fasad.
Gå baklänges nerför trappan. Flyga in genom väggen: dörren öppnas inifrån. Det som förr var fast bakom gångens vägg får
inte släppa igenom någon till gatan. En NPC som hamnat i gången får inte ta trappan som genväg.

**Prov.** Varje kant i `rooms.json` har golv under sig och luft över sig, i båda städerna. Hindren i gatuhöjd är desamma som före. En kropp
går från gatan till rummets dörr till fots med spelets riktiga rörelse, i båda städerna. Hela huset är tätt: inga öppna kanter mot tomrum.

### R2 · Hyran och nyckeln

**Vad spelaren upplever.** Du frågar Bertran om rummet, med rösten, med text eller med P. Han torkar händerna, säger vad det kostar och att det var
tänkt åt hans mor. Du betalar eller får skriva upp första veckan. Han lägger en nyckel i din hand. Skylten är borta nästa gång du går upp.

* Ny modul `crates/cathedral-sim/src/tenancy.rs`, fältet `World.tenancy`. Lägen: ledigt, uthyrt, låset bytt.
* P vid Bertran (inom 4 m): fråga om rummet, ta det, betala. Raden vid siktet säger alltid vad P gör just nu och vad det kostar.
* I samtal: Bertran får ett stycke i sin prompt om rummet och ett verb, `let_room {"sparks": 12}`. Det är ett erbjudande som du själv tar med P.
  Det gäller dygnet ut. Ingen annan persons prompt ändras.
* Nyckeln är ett vanligt föremål (`key` med mönstret `ox chamber`). Den går att ge bort, lägga ner eller glömma. Bertran behöver ingen: dörren är hans.
* Dörren har en klinka: inifrån öppnas den alltid, utan nyckel.
* En skuld lever längre än hyran: den som flyttar ut med hyran på tavlan är skyldig den ändå.
* Ett blad i din ficka, "The reckoning for the room above the Ox", säger vad du har betalat och när nästa hyra ska in. Det läses som andra papper.
* Journalen får en rad: hyran, dagen och hur det står till mellan dig och Bertran.

**Kantfall.** Du har 11 gnistor. Gnistorna är lovade till någon annan (pantsatta i ett avtal): de räknas inte. Bertran är gripen, sover eller är inte på plats.
Du flyttar ut: lämna nyckeln till honom, så slutar hyran och det som är betalt för hela veckor betalas tillbaka. Du tappar bort nyckeln: en ny kostar 4 gnistor.
Fickorna är fulla. Du ger nyckeln till någon annan: den som har den kommer in. Du tar rummet två gånger.

### R3 · Sömnen

**Vad spelaren upplever.** P vid sängen och du ligger med huvudet på kudden. Du ser fönstret, skorstenen och taket. Skrivet över bilden:
vilken klocka du vill vakna till. P igen, och ögonen faller ihop. I mörkret hör du klockorna räkna timmarna, svagt. Sedan ljusnar det, det är morgon,
och The Cut nedanför fönstret har vaknat före dig. Folk kommer ut ur sina dörrar, för de har verkligen gått hem och sovit.

* Simuleringen pumpas i hög fart medan bilden är svart. Hela natten lever på riktigt: folk går hem, vakten går sin rond, ugnarna tänds, hyran förfaller.
  Hastigheten mäts i båda städerna innan den bestäms. Målet är högst tio verkliga sekunder för tio timmar.
* Lägen som andra delar av spelet kan läsa: vaken, ligger, somnar, mörkt, natten går, vaknar. I läget mörkt kan något annat hålla kvar natten.
  Där kopplas korpdrömmen in, som Rasmus har valt (egen tråd, `features/implemented/korpdrommen.md`).
  **Uppmätt i molnet:** tio timmar är 3 750 steg om 0,4 sekunder och tar 7 till 9 sekunder i båda städerna. Spelet låter dem ta högst 70 millisekunder
  av varje bild, så att klockan i mörkret går jämnt.
* Det man kan välja med hjulet eller `[` och `]`: Dayspring (förvalt från Lamplight till Kindling), på dagen nästa klocka, eller någon av de andra
  inom ett dygn. På kudden kan man se sig om, men inte bakåt. Går man kliver man upp.
* **Väcker i förtid:** vilken tangent som helst, att någon talar till dig, lagen, och i R6 att Bertran kommer upp om hyran.
* På morgonen säger simuleringen allt på nytt, som efter en laddning, och det sker bakom ögonlocken. Den svarta öppningsbilden syns aldrig.
* Ingen språkmodell anropas för folk omkring dig medan du sover. Nattens eftertanke (`night.rs`) hinner inte med sina omkring 38 frågor på
  tio sekunder. Den får fortsätta under morgonen fram till High Wick de dagar du har sovit, annars tappar staden sitt minne.
* När du vaknar sparas staden på platsen `room`.

**Kantfall.** Du sover när en gripen ska dömas eller när en sak i fallet förfaller: då händer det, och du läser om det på morgonen. F9 och F6 i mörkret är tangenter som andra
och väcker dig. En sparning som ett skript gör mitt i natten laddas vaken. Motorn svarar inte: ögonen öppnas igen. Du blir bortförd medan du ligger: du står på fötterna. Du har T på 60×: klockan går tillbaka till 1× när du vaknar. En röst talar när du somnar: den tonar ut. Fönstret minimeras. Du laddar en sparning som gjordes när
du låg ner: du vaknar. Dörren är olåst: det är tillåtet, men det sägs.

### R4 · Dina saker

**Vad spelaren upplever.** Du ställer ljuset på fönsterbrädan, oxen du vann på tärning på bordet och filten på sängen. De står kvar där i morgon, nästa vecka
och efter en laddning. Från The Cut ser du ljuset i ditt eget fönster.

* Kistan är en möbel som spelet redan kan: U tittar i den. Hyllan, bordet, spishyllan, fönsterbrädan, sängen, golvet och kistans lock är ytor.
* **Ställ var du vill:** det du håller fram med siffertangenterna syns som av glas där siktet pekar, ljust där det går och rött där det inte går, med skälet på raden vid
  siktet. Höger musknapp ställer det, hjulet vrider det, och U tar upp det som siktet vilar på. Sakerna ritas med samma former som i händerna. Det som är långt och smalt läggs på sidan.
* Ljus och lampor går att tända (P när du siktar på dem). De lyser i rummet och syns utifrån i fönstret. De släcks när du somnar, och ett ljus är slut efter sex timmar.
* Högst 40 saker. Mynt och bunt läggs som en hög.
* Kistan går att titta i med U även när något står på locket.
* Lämnar du rummet för gott får du med dig allt som står framme och allt i kistan.

**Kantfall.** En sak ovanpå en sak: den hamnar bredvid. En sak i dörröppningen eller i sängen du ska ligga i: nekas med ett skäl. Saken är lovad till någon.
Bordet har saker när låset byts: allt ligger kvar. Mat blir inte gammal. Fler än 40. En fast sak i fallet An Alibi in Stone: den som vill ha den kan inte hämta den i ditt rum, och spelet säger det innan du ställer den.

### R5 · Grannarna

**Vad spelaren upplever.** Klockan två kommer stegen i trappan, en dörr, någon som skrattar lågt. Gude Mere nickar åt dig i korridoren. Andra veckan säger hon vad du heter,
om du har sagt det. Kom hem klockan tre, och morgonen efter undrar Jonet Pell långsamt var du egentligen har varit.

* De fyra får sina sängar på loftet. De går trappan, öppnar sina dörrar och syns gå in. Mellan 02 och 07 ligger de i sina sängar under var sitt randigt täcke, utan huva och med slutna ögon.
  En hel natt i båda städerna är provad: klockan fyra ligger alla fyra i sina egna sängar bakom stängda dörrar, och halv åtta är alla nere.
* Det knarrande steget är ett ljud i staden. Den som ligger vaken eller halvt sover på loftet hör det, och den som står i gången ser dig.
* **Sent** betyder att du kom in från gatan mellan 21:00 och 05:00. Den som suttit i krogrummet hela kvällen och går upp har inte kommit hem sent.
* `tenancy` minns de sju senaste gångerna du kom hem: när, och vem som hörde det. Det blir en rad i de grannarnas prompt och i Bertrans, och inget annat. Grannarna
  håller reda på om de känner dig: främling, ansikte, granne. Det växer av möten på loftet, högst ett steg per dygn, och efter tre dagar är man grannar.
* Utan språkmodell hälsar de med en nick eller en kort färdig rad när ni möts i korridoren, högst en gång per bell och granne. Morgonen efter en sen kväll är det den de talar om.
* Du kan knacka på deras dörrar med O. Sover de, eller är ingen hemma, är det tyst. Är du en främling säger de nej genom dörren. En granne släpper in dig.
* Gude och Lise Mere bor ihop på loftet, och deras blad säger nu att de är mor och dotter, vilket namnen och åldrarna redan antydde. De fyra känner varandra. Bladen om var de bor är omskrivna.
* Trappsteget och knackningen är två nya ljud, räknade fram i `scripts/sounds/house.py`. Ingen har lyssnat på dem än.

**Kantfall.** Du kommer hem tre gånger samma natt: en rad, inte tre. Grannen sitter i Stone House: dörren är tyst. Du står i vägen i den smala korridoren: folk väntar som i staden.
Du är inne i ditt rum när de går upp. Ingen granne hemma.

### R6 · När hyran uteblir

**Vad spelaren upplever.** Det är inte ett straff, det är Bertran som blir ledsen. Dag ett säger han "next week, next week" och menar det nästan. Dag två kommer han
uppför trappan och knackar, och står och vrider på förklädet. Dag tre står det på dörren, med krita. Dag fyra passar nyckeln inte längre. Folk nere på krogen vet det före dig.

| När | Vad som händer |
|---|---|
| Förfallodagen 18:00 | skulden skrivs på griffeltavlan. Bertran säger det nästa gång ni ses |
| Dagen efter, 12:00 | han går upp och knackar, om du är hemma. Annars säger han det till grannarna |
| Två dagar efter | sur: inga prutningar, inga vänliga rader. Ett besked med krita på dörren |
| Tre dagar efter, 18:00 | låset byts. Nyckeln passar inte. Dina saker är kvar inne |
| Sedan | P hos Bertran: betala skulden och 4 gnistor för låset, och du får en ny nyckel. Eller H: "let me fetch my things", så öppnar han en timme |

* **Så går han upp:** han lämnar grytan mellan 12:00 och 20:00, går upp för trappan på egna ben, knackar en gång till efter åtta minuter och väntar högst tjugo. Är du inne säger
  han sitt i dörren, och P där betalar. Är du ute går han ner igen och säger det nästa gång ni ses. Sover du väcks du av knackningen.
* Skulden växer aldrig över två veckors hyra. Låset kostar 4 gnistor till, och de skrivs på tavlan i stället för att krävas på en gång.
* Det som står på dörren är det du är skyldig just då: "28 OWED, PLEASE, BERTRAN", och när låset är bytt "LOCK CHANGED, ASK BERTRAN".
* Ryktet: att du har mist rummet är en nyhet som sprids som andra, med Bertran som den som vet och grannarna som de som pratar. Betalar du tillbaka sprids det också.
* Dagarna räknas inte medan lagen håller dig, och inte förrän dagen efter att du är fri.

**Kantfall.** Du är i rummet när låset ska bytas: han väntar tills du går ut, och du kan alltid gå ut. Du sover: han väcker dig. Du sitter i Stone House: klockan står stilla tills dagen efter att du är fri.
Du är skyldig mer än en vecka: högst två veckors hyra räknas. Bertran själv är gripen. Du betalar en del: då köper det dagar. Du har pengar men orkar inte gå ner: lägg dem på bordet med en lapp går inte, men han tar dem vid dörren när han knackar.
En sparning från mitt i alltihop. Nyckeln är utlånad när låset byts.

### R7 · Bertrans griffeltavla

**Vad spelaren upplever.** Bakom tappen hänger tavlan med alla skulder som Bertran aldrig driver in. Du kan göra det åt honom. Någon betalar med en suck, någon säger
nästa vecka, någon bjuder på en historia i stället. Du får behålla en del av det du kommer hem med, och det räcker till hyran.

* H hos Bertran: fråga vem som är skyldig honom. Han nämner en i taget, den med längst tavla först, säger var man brukar hitta dem och ser olycklig ut. Du kan ha tre ärenden åt gången.
* P hos den som är skyldig, eller ett samtal. Vad som händer beror på vem det är:

| Vem | Så gör de |
|---|---|
| Ewart Alder (`g4ewt`) | betalar bara när han har druckit, alltså på kvällen vid krogen |
| Tobin Alder (`g7tbn`) | betalar, men aldrig så att Wyn hör det |
| Renn of the Slip (`g8rnn`) | "i morgon". Kom tillbaka samma eftermiddag, så betalar han |
| Ansel of Harne (`g3ans`) | blir rädd och betalar genast |
| Jonet Galt (`p0039`) | berättar en historia först. Lyssnar du klart betalar hon |
| Renn Skell (`hrnsk`) | singlar slant om det |

* **Pengarna kommer någonstans ifrån.** Var och en lägger undan av sin lön till tavlan, 4 gnistor från början och 3 till varje kväll, och behåller alltid 2 i börsen. En lång skuld betalas i flera omgångar.
  Tavlan växer av sig själv med vad de dricker.
* H hos Bertran när du kommer tillbaka: du lämnar pengarna och behåller var tredje gnista. Är du själv skyldig hyra är P fortfarande att betala den.
* Behåller du alltihop saknar han det efter två dagar, och efter fyra är det ett rykte. Då får du inga fler ärenden förrän du har lämnat det, och en vecka till.
* Med språkmodell har gäldenären ett eget verb, `pay_tab {"sparks": n}`, och kan inte betala mer än de har.

**Kantfall.** Gäldenären är fattig, gripen eller borta. Du har redan fått pengarna och sover på dem. Du är själv skyldig Bertran: då dras din del av på hyran om du vill. Skulden är betald av någon annan under tiden.

### R8 · Nan och Clemence Pike

**Vad spelaren upplever.** En morgon står Nan i din dörr med armarna i kors och ser på sängen som gjordes åt henne. Och en dag vill Clemence Pike, som har licens på
sina egna sängar, veta vem som sover ovanför The Hungry Ox utan en.

* **Nan** (`e9nan`) går hemifrån klockan 05:00 första Bellday efter att du har flyttat in och står utanför den röda dörren till klockan 10. Hon knackar när Dayspring har ringt. Öppnar du säger hon vad hon
  tycker i fyra repliker, som beror på om du är skyldig hyra och om du har ställt något i rummet, och ger dig två ljus: ett ska stå i fönstret, så att hon ser det från The Cut. Är du inte där försöker hon två Belldays till.
* Efter det kan man be henne om tvätten (P vid hennes sida). Det kostar en gnista i veckan som läggs på hyran, för hon skulle aldrig be sin son om den. Då ligger rent linne på pallen vid bordet,
  och hon säger till om hyran en och en halv dag innan den ska in.
* **Clemence Pike** (`bn4cp`) får veta om rummet genom ryktet, senast tolv dagar efter att du flyttade in. Dagen efter kommer hon till Bertrans gryta mellan 10 och 17 och vill ha ett namn och ett skäl, och
  dagen därpå kommer hon för svaret. Däremellan säger Bertran det till dig, och du väljer:

| Du | Så slutar det |
|---|---|
| låter honom köpa licensen (H), eller svarar inte | en gnista mer i veckan, och en blå tavla med sigill vid den röda dörren |
| säger att ni är släkt (P) | hon frågar på loftet. Känner minst två av grannarna dig skriver hon upp dig som släkt. Annars blir det licens och fyra gnistor i böter på tavlan |
| går och talar med Nan (P vid hennes sida) | Nan går ner dit själv. "I washed your sheets the year you opened." Ingen frågar mer |

**Kantfall.** Du har redan flyttat: de stannar hemma, och nästa gång du hyr börjar det om med Pike men inte med Nan. Nan eller Pike är gripen: en annan dag, från början. Bertran är inte vid grytan: de står där han står.
Nan hinner inte ner i tid: Pike säger att de har träffats i The Cut.

## Med kartan och lyktan i samma bygge

* Med kartan i händerna gör P, höger musknapp och U ingenting i rummet, och man lägger sig inte.
* Håller man lyktan när man lägger sig ställs den ner bredvid sängen och brinner där. Kliver man upp igen är den i handen. Efter en natt står den kvar vid sängen.
* På kudden gör M, Q och E ingenting: händerna är under täcket.
* Väggarna i kammaren har sitt ljus inräknat, så lyktans sken läggs på dem särskilt, både när den hålls och när den står. I korridoren och i grannarnas rum gör den det inte.
* Folk, täcken och det man ställer ut har det ljus som rummet har just då: det som brinner där, och dagen genom fönstret. I ett släckt rum på natten lyser ingen av sig själv. (Nattens bilder av bygge 60 visade motsatsen: orange ansikten, svarta täcken och svart linne mitt på dagen.)

## Vad det kostar

* **Sparningar från bygge 59 går inte att ladda i bygget som det här går in i.** Husets rum ingår i det som en sparning jämförs mot, och sparningens form får ett nytt fält
  (`CHECKPOINT_VERSION` 9). Kvarnspelet, kartan och spelmännen ändrar samma siffra i samma bygge, så det blir en gång och inte fyra.
* **Ingen ny bakning** av gångnäten. Det höll.
* **Språkmodellen:** inga nya anrop av sig själva. Bertrans prompt blir omkring 120 ord längre, grannarnas omkring 40. Alla andras är oförändrade tecken för tecken.
* **Farten:** loftet är 48 meshar som bara ritas när man ser dem, och lampor utan skuggor. Mäts den gemensamma natten.
  Går man omkring i kammaren med lyktan tänd räknas ljuset på väggarna om i varje bild. I provet i molnet tar det 1,7 millisekunder, och omkring lika mycket till för varje ljus man har ställt ut. Spelets eget bygge är inte mätt.
* **Folk steg åt sidan lite för sent.** Flyttningarna runt krogarna gjorde att två kunde stå knappt 0,6 m från varandra i över en minut. Nu tar den ett steg som saknar en centimeter också
  (`step_out_of` i `round/standing.rs`), och `slow::nobody_stands_in_anybody_all_day` är godkänt i båda städerna.
* **Filer som andra trådar också rör** är uppdelade med kvarnspelet, kartan och spelmännen 2027-01-01.

## Vad som måste ses på datorn

**Se:** trappan till fots upp och ner i båda städerna, rummet på morgonen och på kvällen med tänt ljus, fönstret utifrån i skymningen, en hel natts sömn med klockan i hand, en granne som går upp klockan två,
de fyra i sina sängar, dörren med krita på, tavlan med licensen, linnet på pallen, saker på bordet och fönsterbrädan, och lyktan vid sängen.

**Höra:** sorlet genom golvet, det knarrande trappsteget och knackningen. De två sista är uträknade ljud som ingen har lyssnat på.

**Känna:** om siktet hittar rätt när man ställer ner saker, om huvudet på kudden känns rätt, och om natten är lagom lång i mörkret.

**Med en riktig språkmodell:** om Bertran prutar lagom (`let_room`) och om de skyldiga betalar när man frågar dem (`pay_tab`). Båda verben är bara provade med den låtsade.
