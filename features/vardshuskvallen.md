Status: 2027-01-02 · **Rummen i del 9 och grunden är inne i develop, men inte sedda i spelet: man sätter sig vid ett bord, får sällskap, och några gäster sitter
kvar till 02.** Kvar att bygga är delarna A till E under "Så byggs den". Utvecklaren sa ja till dem 11:54. Det som fanns före rummen är läst och räknat i bygge 59
(`037416e1`).

# En lång kväll på värdshuset

Utvecklaren 2027-01-01, i röstsamtal (avskriften kan ha hört fel på något ord):

> "Nej, men tanken är att man ska kunna gå till värdshuset och snacka med folk liksom i flera timmar kanske. Ska kunna köpa bärs och vad det nu är för
> någonting man drack back then. Ska kunna snacka med folk, kanske dansa lite, prata spel med, prata med bartendern, ja, höra lite rykten kanske. Nej, vi
> väntar med rykten. Men liksom den typen av grejer. Skriv ner de förslagen i liksom en features to do, eller som en egen feature markdown då."

## Det här har utvecklaren sagt

1. Man går till värdshuset och pratar med folk, kanske i flera timmar (spelets tid).
2. Man köper öl, och det andra som man drack på den tiden.
3. Man dansar lite, kanske.
4. Man spelar spel med folk. Avskriften säger "prata spel med", och jag läser det som "spela spel med".
5. Man pratar med bartendern.
6. **Rykten väntar.** De är inte en del av det här.
7. **Klockan går som vanligt.** En blöt utekväll får ta omkring 25 minuter på riktigt (sagt 2027-01-01 20:47).
8. **Vissa gäster sitter kvar till sent,** också efter klockan 21 (sagt 2027-01-01 20:51).
9. **Fler rum på bottenvåningen och på loftet.** Köket ska finnas på riktigt. Norr om det ligger ett eget förråd, till höger om trappan. Man når det både
   från köket och från gången, genom en ingång strax norr om trappan. Först en skiss (sagt 2027-01-01 21:01). En skrubb norr om det
   bruna gästrummet på loftet (sagt 21:05). Precis när man kommer upp för trappan finns en stängd dörr till höger, strax norr om det gula rummet. Den går
   inte att öppna. Tanken är en korridor med fler rum där i framtiden (sagt 21:21).
10. **Alla rum på skissen byggs.** "Se till att det blir bra, lägg mycket tid på det och feel free att använda många trådar. Det ska vara extremt realistiskt, ha
   massa props osv., och gauntlet-loopa utseendet i 3h per rum" (sagt 21:23).

11. **Man kan bli lite full, och det går att stänga av.** Man spelar om nästa runda och inte om pengar. Att skjuta slant byggs först av spelen (sagt
    2027-01-02 11:54, som ja till tre förslag).

Allt under rubriken "Mina förslag" är Claudes och kan strykas rad för rad.

## Vad som finns i dag, och vad som saknas

| Önskan | Finns i bygge 59 | Saknas |
|---|---|---|
| Platsen | Krogrummet i The Hungry Ox: eld, fyra bord, 23 sittplatser och 28 som hör till huset. The Bell and Ladle är en eldstad på torget Bellstand, utan rum | Spelaren kan inte sätta sig |
| Prata länge | Man kan tala med vem som helst, med rösten eller i skrift. Upp till sex i taget omkring en tänker och svarar | Var och en minns de 32 senaste raderna, och därefter bara det som hen själv valt att lägga på minnet. Efter en lång kväll är början borta |
| Öl och annat | En sorts öl, "pot of ale" för en gnista, samt vatten, mjölk, gryta och paj. Man köper genom att prata | Andra drycker. Knappen säger "Eat" när man dricker, ingen syns dricka tillsammans med en, och ingen blir full: staplandet finns i figurerna men inget sätter igång det |
| Dans | Folk har en dansgest, var och en för sig och utan takt | Spelaren har inga gester alls. Ingen dansar tillsammans |
| Spel | Tärningar går att köpa men inte att kasta. Ede Rook har tillstånd för spelrummet och kollar pjäserna varje kväll | Själva spelen |
| Bartendern | Bertran på The Hungry Ox (44 år, störst och mjukast i huset, skriver upp skulder på en griffeltavla och ber aldrig om pengarna) och hans syster Renna Tapster på The Bell and Ladle, rak och bestämd | Bertran står ute vid sin gryta i gränden hela kvällen och kommer aldrig in till borden |

### Räknat: hur en kväll ser ut nu

Jag lät simulatorn gå tre kvällar i båda städerna och räknade vilka som var i rummet.

* **27 av husets 28 är inne nästan hela kvällen,** senast från klockan halv åtta och till 02. Den som saknas är Bertran vid grytan.
* **Gästerna är få och går tidigt.** Första kvällen kom ingen, andra fyra eller fem, tredje som mest åtta. Klockan 21 ringer det, och då går alla hem.
  Det beror på utegångsförbudet: vid The Snuffing stängs portarna, och alla som har ett hem går dit om inte deras arbete håller dem ute. Ewart Alder och
  Renn of the Slip har redan ett eget undantag till 02 (`crates/cathedral-sim/src/round/hungry_ox.rs`), så regeln går att öppna för fler.
* Från 21 till 02 är det alltså bara de som arbetar där, samt Ewart Alder och Renn of the Slip ute vid dörren.
* **En kväll är kort.** Från 18 till 02 går det 20 minuter på riktigt, och medan gästerna är där sju och en halv.

Längden är bra som den är, säger utvecklaren. Det som saknas är gäster: av kvällens 20 minuter är rummet utan dem i minst tolv.

## Andra trådar bygger redan delar av det

| Vad | Vem | Vad den här featuren gör med det |
|---|---|---|
| Bandet på The Hungry Ox klockan 18 till 02, Colm Sedges vevlira på The Bell and Ladle och låtar man kan önska | `features/implemented/spelman.md`, tråden "Ge staden fler spelmän" | Använder musiken. Dansen behöver takten och vilken låt som spelas, och lägger inte till någon egen musik |
| Kvarnspelet: reglerna, motspelaren och vad folk vet | `features/implemented/kvarnspelet.md`, tråden "Bygg kvarnspelet på gatan" | Kan ställa ett bräde på ett av borden och spela med samma regler. Inga egna kvarnregler |
| Rummet ovanför The Hungry Ox, hyran och Bertrans griffeltavla | `features/implemented/eget_rum.md`, tråden "Bygg ett eget rum att hyra" | Kvällen slutar uppför trappan. Öl på krita skrivs på samma tavla som hyran |

Alla tre går in i bygge 60. De här filerna ligger på sina egna grenar tills dess, så den här featuren byggs tidigast ovanpå 60.

## Mina förslag

### 1. Sätt dig, så får du sällskap

* Man går fram till en ledig plats och sätter sig. Händerna hamnar på bordet och muggen står framför en.
* Två till fyra gäster sitter vid samma bord. Det var så man drack då: i små sällskap som höll ihop hela kvällen.
* **Några stannar till sent.** Ungefär hälften går hem klockan 21, och fyra till sex sitter kvar till 02: båtfolket först, sedan de som har druckit mest.
  Vilka det är växlar från kväll till kväll.
* De som sitter vid ditt bord stannar så länge du sitter kvar.
* De pratar med varandra också, så att man kan luta sig tillbaka och lyssna. Någon reser sig, någon annan slår sig ned.
* Alla är folk som redan finns. Loren säger att det är båtfolk som dricker här. Cobb Hawser berättar om dem som
  floden har tagit mot en skål gryta, och Ewart Alder skäller i fyllan om att sälja familjens båtvarv. Ewart står ute vid dörren hela kvällen, och de
  andra är nästan aldrig där. Släpp in dem.

### 2. De minns kvällen

* Den man har suttit med länge får en kort minnesbild av kvällen: vad ni pratade om, vem som bjöd och vem som vann. Den fylls på medan man sitter.
* Dagen efter hälsar de och vet vad som hände. "You still owe me a throw."

### 3. Dryckerna

| Dryck | Vad det var | Förslag |
|---|---|---|
| Svagt öl, small ale | det alla drack till vardags, barn också | två kannor för en gnista |
| Öl, ale | det som finns i dag, utan humle | en gnista, som nu |
| Cider | vanligt där det växer äpplen | en gnista |
| Mjöd | honungsdryck, på väg ur modet | två gnistor |
| Varmt kryddat vin | vin med honung, ingefära och kanel. Dyrt, och hörde hemma på finare ställen | fyra gnistor, bara hos Renna Tapster |

Loren nämner varken cider, mjöd eller vin, så den behöver en rad om var de kommer ifrån. Öl med humle låter jag bli, för det kom
senare.

* **Man dricker med handen:** lyfter muggen, tar en klunk, och den blir tommare. Husets folk kommer förbi och fyller på.
* **En runda:** säg att du bjuder bordet, så kommer muggarna. Sedan bjuder någon annan.
* **Skål:** lyfter man muggen mot någon lyfter den sin.
* **På krita:** spelaren börjar utan en enda gnista. Bertran skriver upp det, på samma tavla som hyran.

### 4. Bartendern

* Bertran kommer in från gränden när det är lugnt vid grytan, lutar sig mot tunnorna under griffeltavlan och har tid att prata.
* Han vet vilka som sitter var, vad de brukar dricka och hur det gick för dig i går. Man kan fråga honom vem man ska sätta sig hos.
* Sent på kvällen sjunger han The Water Knows One och gråter, som det redan står om honom.
* Renna är hans motsats på The Bell and Ladle: kort, rak, och hon kastar ut den som bråkar.

### 5. Spel vid bordet

* **Skjuta slant.** Man knuffar ett mynt längs bordet så att det stannar mellan två streck. Det är gjort med handen, lätt att förstå, och alla runt
  bordet ser hur det går. Spelet är känt från engelska krogar på 1500-talet, alltså något senare än staden.
* **Tärning.** Två tärningar och enklaste regeln: högst vinner, lika slår om. Ede Rook ser på.
* **Kvarn** mitt emot någon, när kvarnspelet på gatan är klart.
* **Man spelar om nästa runda, inte om pengar.**
* **Inget fusk,** som utvecklaren har sagt om kvarnspelet. Märkta tärningar finns i spelet, men ingen använder dem här.

### 6. Dans

* När bandet spelar en dans flyttas ett bord åt sidan och folk tar varandra i händerna i en ring. Det var en vanlig dans på medeltiden: vänster fot ut, höger
  fot efter, medan en sjunger före och resten svarar.
* Någon sträcker fram handen mot dig. Tar du den är du med i ringen, som går av sig själv, och du trampar i takt med en tangent. Missar man skrattar de.
* Man kan alltid släppa och gå och sätta sig igen.

### 7. Lite på lyran

* Av starkt öl börjar bilden gunga mjukt, och folk märker det och säger något. Det går över, och svagt öl räknas knappt.
* De man dricker med blir också fulla: högljudda, sentimentala eller sömniga. Hur de går finns redan.
* Gungandet går att stänga av i inställningarna.
* Inget straff. Man dör inte, tappar inga pengar och blir inte gripen för att man har druckit.

**Byggt i molnet, inte sett i spelet.** En kanna starkt öl är 0,16 på en skala till 1, och 0,07 går ur kroppen varje timme i spelet. Räknat i simulatorn,
från klockan 18 till 02:

| Man dricker | vid midnatt | klockan 02 | nykter igen |
|---|---|---|---|
| två muggar svagdricka i timmen | 0,03 | 0 | genast |
| en kanna varannan timme | 0,22 | 0,08 | en timme senare |
| en kanna i timmen | 0,70 | 0,72 | tio timmar senare |
| tre kannor på två timmar | 1,0 | 0,95 | fjorton timmar senare |

Vid 0,2 börjar bilden gunga, och den gungar som mest från 0,85: då lutar den 2,4 grader åt sidan, i vågor på omkring nio sekunder. Den som sitter gungar mindre.
Musen och benen lyder som vanligt. Den som är närmast får veta hur det står till när man passerar 0,3, 0,5 och 0,7, och säger vad hen vill om det.
Gästerna dricker i sin egen takt, en kanna på 50 till 85 minuter. Vid midnatt märks det på hälften av dem, och när huset stänger på alla. En eller två är rejält fulla då.

### 8. Hem igen

* Klockan 02 stänger Bertran. Den sista rundan, bandet packar ihop, och de du satt med säger god natt.
* Har man hyrt rummet går man uppför trappan, med grannarna som också har arbetat klart.

**Byggt i molnet, inte sett i spelet.** Bertran kommer in från gränden klockan 01:12 och ropar sista rundan 01:30. Bandet spelar One More Turn och packar ihop.
Ljusen släcks i fem omgångar: spelrummet 01:38, borden och väggarna i krogen 01:40, ringen mot köket 01:49, danssalen 01:56 och ringen över långbordet 01:58.
Sibbe Pell och Aldith Lark gör det för hand, och är de upptagna brinner ljusen ner av sig själva några minuter senare. De man sitter med säger god natt en och en
från 01:43 och går hem till sig. Härden, lyktorna och ljusen i gången brinner hela natten, så man hittar ut. Klockan fem tänds ljusen igen.
Ljuset på väggarna är uträknat för varje grupp för sig (`scripts/hungry_ox/candles.py`), så det som blir kvar är precis det som härden och lyktorna ger.

### 9. Fler rum i huset

Byggt i molnet, men inte sett i spelet. Skissen godkändes av utvecklaren innan rummen byggdes. Måtten nedan gäller, och de exakta talen med dörrar och fönster
står i `scripts/hungry_ox/rooms/plan.py`. Hur ett rum görs och granskas står i `README.md` bredvid. Huset blev inte större: rummen ligger i det som var
massivt. Måtten räknas som i `src/city/hungry_ox.rs`, `u` längs framsidan och `v` in i huset.

| Rum | Från | `u` | `v` | Ingång | Vad som finns där |
|---|---|---|---|---|---|
| Köket | utvecklaren | 11,12–19,55 | 11,10–17,80 | dörr till krogrummet bredvid luckan som fanns, och till förrådet | den stora eldstaden med steken, brödugnen, arbetsbordet, disken och bröden |
| Förrådet | utvecklaren | 12,65–19,55, och 11,12–12,65 norr om trappan | 0,45–10,90 | från gången vid `v` 1,3–2,35, och från köket med fyra steg emellan | skinkor och fläsk på krokar, saltkar, torkad fisk, säckar och fat |
| Danssalen | förslag | 0,45–8,45 | 17,00–27,55 | två breda öppningar mot krogrummet | scenen, det slitna golvet där ringen går, och båtfolkets stakar med band på väggen |
| Spelrummet, för Ede Rook | förslag | 0,45–8,86 | 10,00–16,80 | dörren i gångens vägg | tärningsbordet, det långa bordet för mynt, kvarnspelet, och panterna på väggen |
| Brygghuset, för de fyra bryggarna | förslag | 0,45–8,86 | 0,45–9,80 | från gången | brunnen, kitteln över elden, mäskkaret, jäskaren och faten, i den ordning som öl görs |
| Skrubben på loftet | utvecklaren | 9,10–11,05 | 17,40–21,00 | korridoren som fanns | Nans linne, ljusen, pottorna och kvastarna |
| Den stängda dörren på loftet | utvecklaren | 11,05–11,25 | 9,40–10,30 | går inte att öppna, inget finns bakom den än | spikade bräder över dörren |
| Ny korridor på loftet | förslag | 0,45–11,25 | 16,00–17,20 | från korridoren som fanns | floden målad längs väggen, kläder på krokar, och en bänk i fönstret |
| Orange gästrum | förslag | 0,45–4,80 | 10,50–15,80 | den nya korridoren | ett apelsinträd målat av någon som aldrig sett ett. Den som sov där sist gjorde falska reliker |
| Lila gästrum | förslag | 5,00–8,90 | 10,50–15,80 | den nya korridoren | inget fönster, utan ett målat. Den som sov där sist färgade garn |
| Vit, sovsalen med nio sängar | förslag | 0,45–8,90 | 17,40–27,55 | den nya korridoren | sängar från fyra andra rum och en båt, förhängen av segel, tvätt på lina |
| Brunt gästrum | förslag | 9,10–14,80 | 21,20–27,55 | korridoren som fanns | husets bästa säng, som en skepparänka hyr när floden står högt |

Gästerna i rummen är bara berättade genom sakerna som ligger där. Inga nya personer finns i staden.

* Kockarna, diskarna och bryggarna har flyttat från krogrummet till köket och brygghuset, och arbetar där: de knådar, hackar, skurar och rör i mäsken.
* Sovsalen är för gäster som sitter länge och inte hinner hem före utegångsförbudet. Ännu sover ingen där, för gästerna går hem som förut.
* De tio dörrarna mellan rummen har blad av målade bräder med järn, i ljuset från rummen på båda sidor (`scripts/hungry_ox/rooms/ox_doors.py`).
* Ett rum ritas bara när man kan se in i det, genom öppna dörrar och hål. Räknat är de elva rummen 2 857 399 trianglar i 174 meshar, och dörrbladen
  74 972 i 30. Bilderna på väggar, golv och saker tar omkring 430 MB på grafikkortet. Hela staden har nu 4 929 meshar, och taket är
  5 000. Inget av det är mätt på datorn.
* Pallar, hinkar och korgar stoppar inte spelaren i de nya rummen, för de står så tätt vid borden att halva spelrummet annars var stängt.
* Folk når rummen genom `rooms.json`, från gatan, från gränden bakom huset och genom gången. Gångvägarna i staden är inte ombakade.
* `CATHEDRAL_NO_OX_ROOMS=1` ritar inget av dem, för att mäta vad de kostar. Platserna att titta från står i `.claude/rules/CATHEDRAL_DRIVE.md`.
* Sparningar från innan rummen fanns går inte att ladda, för staden har fått nya vägar.

Det här sa granskarna till sist, rum för rum, på bilder ritade utanför spelet. De flesta rummen stannade mellan 5 och 6,5 av 10 mot ett krav på 7: tyg som
hänger stelt, trä som ser utsmetat ut på nära håll, och svaga lågor. Det är det första att göra om, när rummen är sedda i spelet.

## Gränser

* **Inga nya personer i rollistan.**
* Barnen och de unga i huset (Tib och Ansel Mott, Grigor Rill, Havise Fitch och Lise Mere, 9 till 17 år) dricker inte starkt, spelar inte om något och
  blir inte fulla.
* Åtta av husets folk är prostituerade enligt rollistan. De sitter där som i dag, och kvällen lägger inte till något sådant.
* Allt ska gå att göra genom att prata, men också utan språkmodell.
* Det ska hålla i båda städerna, utan ny bakning av gångvägarna.

## Så byggs den

Kvällen är delad så att delarna kan byggas samtidigt, var och en i sin tråd. Grunden håller ihop dem: `crates/cathedral-sim/src/evening.rs` säger vad varje tangent
gör där spelaren är, vem som är var i huset, och vad språkmodellen får veta. Varje del har sin egen fil under `evening/`, med samma handfull funktioner,
och rör inte de andras.

| Del | Innehåll | Filer |
|---|---|---|
| Grunden | **Byggd.** Sätta sig, sällskapet vid bordet, båtfolket in i rummet, gäster från klockan 18 och till 02 | `evening.rs`, `evening/seats.rs`, `evening/guests.rs`, `round/ox_room.rs`, `src/evening.rs` |
| A | Dryckerna, klunken, rundan, skålen och kritan | `evening/drinks.rs`, `src/evening/mug.rs`, `items.json`, `food.json`, `slate.rs`, en rad i loren |
| B | Minnet av kvällen, och Bertran inne vid tunnorna | `evening/memory.rs`, `evening/keeper.rs`, `strings.toml` |
| C | Skjuta slant, sedan tärning, sedan kvarn vid bordet | `evening/shove.rs`, `src/evening/shove.rs` |
| D | Ringdansen i danssalen | `evening/ring.rs`, `src/evening/ring.rs`, `music.rs`, `round/players.rs` |
| E | Lyran, inställningen för den, och stängningen klockan 02 | `evening/ale.rs`, `evening/closing.rs`, `src/evening/sway.rs`, `config_menu.rs` |

* **Tangenterna är desamma överallt:** E gör det man är framme vid, H ber om något, P är det tredje, och hjulet väljer. Raden under siktet säger vad de gör
  just där. Tangenterna som man går med reser en upp.
* **Platserna är de som redan finns:** 23 i krogrummet, 23 i spelrummet och 19 i danssalen. De nya rummens platser läses ur ritningarna av
  `scripts/hungry_ox/rooms/evening_seats.py`.
* **Vilka som kommer** lottas för varje kväll bland sexton vuxna som bor nära, båtfolket oftare än andra. Nio till elva är där samtidigt, och fyra till sex av dem
  sitter kvar till 02. Ewart Alder och Renn of the Slip kommer in från gränden när klockan har ringt 21.
* **Meshar:** staden har 4 929 av 5 000. Grunden lägger inte till någon. Mugg och dryck får ta 15, spelen 15 och dansen 5. Resten sparas.

**Kostnaden är räknad i simulatorn:** sitter man vid långbordet från 20 till 02 frågar staden språkmodellen högst 37 gånger i minuten, lika ofta som på ett fullt
torg. En hel kväll på 20 minuter blir det högst omkring 750 frågor med 21 000 tecken i varje, och det är knappt en halv dollar med den modell som används nu. Det är ett
tak: i simulatorn kommer svaren genast, och i spelet tar de några sekunder. Räkna om med provet `measure_what_an_evening_asks_of_the_model`.

## Senare, inte en del av det här

* **Rykten.** Utvecklaren vill vänta. Journalen visar redan i dag ord som går runt i staden, och det ändras inte.
* The Bell and Ladle med ett eget rum inomhus. I dag är det eldstaden på torget.

## Källor

* Vad folk drack: [What people drank in the Middle Ages](https://www.alcoholprofessor.com/blog-posts/what-people-drank-middle-ages),
  [What people ate in medieval taverns](https://www.mentalfloss.com/history/what-people-eat-medieval-taverns).
* Öl utan och med humle, tärning, skjuta slant och sång på krogen, mest 1500-tal:
  [Internet Shakespeare Editions, Taverns](https://internetshakespeare.uvic.ca/Library/SLT/society/city%20life/tavern.html).
* Små sällskap, skålar och att hålla takten med de andra: [recension av en bok om engelska ölstugor](https://reviews.history.ac.uk/review/1738).
* Ringdansen: [Medieval dance](https://en.wikipedia.org/wiki/Medieval_dance).
* I koden: rummet och platserna `crates/cathedral-sim/src/round/ox_room.rs`, rummet som det ser ut `features/implemented/vertikalitet/M8B_hungry_ox.md`, varorna
  `assets/world/items.json` och `food.json`, klockan `crates/cathedral-sim/src/clock.rs`. I loren: lagen om spel `lore/core_lore/secular_government.md`.
