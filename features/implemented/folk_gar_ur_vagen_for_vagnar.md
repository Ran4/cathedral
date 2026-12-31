# Folk går ur vägen för vagnar

Status: 2026-12-31 · **Klar i develop.** Steg 1 i 40, steg 2 i 41, köpmännens inköp i 43, och att vagnen stannar för spelaren (steg 3) i 44. Över sex
dagar hade folk och vagnar 219 möten före, 7 på 43 och **inget på 56**, räknat i `cathedral-headless`.

## Vad som hände

En vagn körde rakt genom folk, och folk gick rakt genom vagnen. Det finns två vagnar: Bredes ylle från Wool Gate
(Highmarket och Fourth) och Lantern Roads från Stone Gate (Second, Fifth och Lowmarket). Fem dagar av sju är en av
dem i staden, från Dayspring till Lamplight. På en dag kör den två eller tre resor, 730 till 1 320 m sammanlagt.

Simuleringen hade bara köpmannen som går först och medhjälparna bredvid. Hästen och vagnen, sju meter till, lades
till i spelet längs köpmannens spår (`src/smart_actors/road_carts/team.rs`). Därför visste ingen i staden om dem, och
vagnen visste inte om någon.

## Hur ofta

**Räknat i cathedral-headless** en Second, en Highmarket och en Lowmarket, i båda städerna, från klockan 02
till 22:24. Möten sammanlagt på de sex dagarna:

| | Före | Efter steg 1 | Efter steg 2 |
|---|---|---|---|
| Vagnen kör rakt genom någon som står | 15 | 2 | 0 |
| Vagnen snuddar vid någon som står | 10 | 5 | 1 |
| Någon går genom en vagn som står stilla | 122 | 126 | 6 |
| Någon går in i en vagn som kör, eller den i hen | 75 | 86 | 0 |
| **Summa** | **222** | **219** | **7** |
| Klättrande staden | 164 | 166 | 3 |
| Platta staden | 58 | 53 | 4 |
| Köp i stånden | 1 342 | 1 343 | 1 344 |

Steg 1 gjorde det det skulle, men **det var den minsta delen.** De flesta gick rakt igenom en parkerad vagn: till brunnen
och hem över Draper's Reach mellan 16 och 18, och hela dagen vid The Tallage. Klockan 18 gick många hem samtidigt som
vagnen körde. Det löste steg 2. Den sista kolumnen är räknad på 43, där köpmännen inte heller går på egna inköp med vagnen
(se nedan).

**Inget är kvar.** På 43 var det sju möten, och på 56 inget, räknat om 2026-12-31 på samma tre dagar i båda städerna, från klockan 02 till 22.
Sedan dess har alla fått en egen plats och gångvägarna är bakade om. De sju: sex av dem var Rohese Nett, som har ståndet vid The Tallage. Hen gick tre gånger på en Lowmarket längs den
parkerade vagnen och 28 cm in i den, likadant i båda städerna. Det sjunde var en snudd vid Draper's Reach när vagnen börjar köra.

**Modellen före räkningen** såg bara dem som står på sin plats.

Räknat i modell: de som har **sin egen plats** närmare vagnens mittlinje än 1,45 m, alltså halva vagnen och en halv
kropp, de timmar den kör. Alla räknas som framme på sin plats. Den som går, strosar eller köar är inte med.

| Resa | Klättrande | Platta | Var | Efter steg 1 |
|---|---|---|---|---|
| Brede till Seven Lofts, 07 | 4 | 4 | Wool Gate, Seven Lofts | 0 |
| Brede till Draper's Reach, 15 | 7 | 7 | Draper's Reach | 0 |
| Brede hem, 18 | 3 | 3 | Wool Gate | 0 |
| Lantern Road till Seven Lofts, 07 | 0 | 0 | | 0 |
| Lantern Road till Draper's Reach, 15 | 9 | 9 | Draper's Reach | 0 |
| Lantern Road hem, 18 | 1 | 1 | Stone Gate, en av vakterna | 0 |
| Lantern Road till The Tallage, 07 | 0 | 12 | Coswald's Yard i den platta | 0 |
| Lantern Road hem därifrån, 18 | 1 | 1 | Stone Gate, samma vakt | 0 |
| **Per vecka** | **49** | **61** | | **0** |

Coswald's Yard, som har nämnts förut, gäller bara den platta staden. Den nya vägen går inte där.

Den första modellen gav 64 och 72. Den saknade tre regler som redan fanns: markiserna, vagnens plats vid The Tallage
och att vakterna vid en port har egna märken.

## Lösning, enklast först

**1. Ingen har sin plats i vagnens spår. Klart.** Ett villkor till i `Round::leaves_room` (`round/standing.rs`),
bredvid dem för stånden och bödeln: 1,6 m från spåren i `round/cart_road.rs`. Samma villkor gäller dit någon strosar och
var vakterna vid en port står. Spåren är fasta, så det räknas bara när någon väljer plats, inte per tick.

Räknat i modell, med alla regler som gäller i rundan:

* 22 personer i den klättrande staden och 44 i den platta får en ny plats vid samma arbete, som mest 8,3 m bort, och
  två vakter vid Stone Gate byter sida. **Ingen blir utan plats.** Inget stånd, ingen brunn och inget hem ligger i spåret.
* **Ingen av dem är med i alibit,** varken som person eller på en av dess poster. Närmaste post är 17 m bort. Ingen ny
  plats ligger inom en meter från en punkt som är utskriven för någon annan i koden eller i `assets/world`.
* Tre av dem säljer vid en utskriven disk: Betriss Skep, Bertran Hobbe och Ewart Skell. De får stå högst 8 m från den och
  hamnar 6,8, 3,8 och 6,1 m bort.

**Staden blir inte densamma sekund för sekund som förut,** för folk står och strosar på andra ställen vid de arbetena.
Näten och sparningarnas fingeravtryck är oförändrade. Den som står i spåret i en gammal sparning går därifrån nästa gång
hen strosar, ofta inom en minut.

**2. Den som går rundar en vagn som står, och släpper förbi en som kör. Klart.** `round/wagon.rs`. Simuleringen har
nu köpmannens spår och därmed var hästen och vagnen är, med spelets mått. Den som går inom 14 m från köpmannen frågar i
varje steg:

* **Vagnen har stått en sekund:** vägen leds runt dess hörn, 0,55 m utanför, den kortaste sidan som är fri. Räknat på
  gångnätet går det vid alla fyra uppställningarna i båda städerna, och vägen blir högst 1,6 m längre.
* **Vagnen kör:** den har gatan för sig själv 1,6 m åt sidorna och 4 m framåt. Den som står utanför väntar tills den har
  passerat, högst 6 till 8 sekunder. Den som är inne i spåret tar ett steg åt sidan först. I en kurva genar vagnen, och
  då backar den som väntar i innerkurvan ett steg till. Den som går före, åt samma håll, fortsätter.
* **Finns det ingen plats** går hen vidare som förut. Ingen blir instängd.

Räknat i modell längs alla spårens böjar, på öppen mark: 766 av 1 616 slumpade gångvägar går in i vagnen utan regeln och
ingen av 3 241 med den (`08-jamna-rutor/kurvor.mjs`). I staden finns väggar, så där blir det några kvar.

Den som står stilla flyttas inte av steg 2. Det rör sju möten på sex dagar, och två av dem är annat än en snudd.

**3. Vagnen stannar för spelaren. Klart.** Folket behöver det inte: efter steg 2 går ingen längre in i en vagn som kör. Men
spelaren styr sina egna fötter, och vagnen har ingen kropp, så den körde rakt igenom den som stod i vägen. Nu stannar
köpmannen och medhjälparna när spelaren är inom 1,5 m från köpmannen eller hästen, fram till där vagnen börjar. De går vidare
så snart spelaren har gått undan, och efter 10 s även om hen står kvar, så att en vagn aldrig blir stängd inne. Står spelaren
vid sidan om vagnens väg, eller mer än en meter upp, händer ingenting. Går spelaren ur vägen och in i den igen börjar tiden om. Tiden
finns i en sparning bara medan spelaren står i vägen.

## Vagnarna och det som byggs på gatorna

Spåren ligger som punkter i `round/cart_road.rs`. När Coswald's Yard fylldes 2026-12-24 körde Lantern Roads vagn genom
stenarna där, för spåren prövades bara mot gångnätet, som är äldre. Den kör nu på gatan bredvid gården i båda städerna, lika
långt som förut. Provet `the_wagons_go_through_nothing_that_stands_in_the_streets` (`src/city/wagon_ways.rs`) kör båda
vagnarna från port till port, alla deras dagar, mot allt fast i den byggda staden. Ting som ritas utan kropp ser det inte.
Kranen på gården är ett sådant, och är inskriven för sig.

**Köpmannen går inte på egna inköp med vagnen.** Vagnen följer sin köpman vart hen än går. Lantern Road köper kläde på
Draper's Reach, och på en Lowmarket, när vagnen står vid The Tallage, gick köpmannen dit därifrån. I den klättrande staden
är det 438 m på gångvägarna, nedför trappor med 4, 11 och 34 steg och genom hörnen på elva ting. Räkneverket visade det: 1 807
och 1 998 m körda på en dag som är 1 323 m, och 25 av dagens 70 möten låg utanför spåret. Nu handlar köpmannen bara där
vagnen har stannat. Ber någon köpmannen att gå någonstans följer vagnen med som förut, men aldrig i trappor.

## Får inte hända

* **Köer och stånd löses inte upp.** Steg 2 rör inte den som köar, handlar, äter vid ett stånd, säljer, hämtar vatten,
  hålls av lagen eller är bunden vid ett märke. Bödelns yta hoppar redan över dem.
* **Inga nya nät, och gamla sparningar laddar.** Spåret sparas medan en vagn är i staden, annars skulle en laddad stad
  inte gå vidare som den sparade. Det är ett frivilligt fält: i en äldre sparning står vagnen rakt bakom köpmannen. Spelet
  får samma spår, så att vagnen ritas där folk rundar den även efter en laddning.
* **Ingen kostnad att tala om.** Steg 1 räknas bara när någon väljer plats. Steg 2 bara när en vagn är i staden, och bara
  för dem som går nära den.
* Vagnen kommer fram i tid: till Seven Lofts före 12, till Draper's Reach före 18 och ut genom porten före mörkret.

## Klart när

Räknat med `--trace-carts` på en Second, en Highmarket och en Lowmarket i båda städerna:

* Efter steg 1 kör vagnen inte genom någon som står på sin plats. **Uppfyllt.**
* Efter steg 2 går ingen genom en vagn som står, utom den som ska till den eller redan var i den när den stannade.
  **Uppfyllt** på 56. På 43 var det en kvar, Rohese Nett.
* Efter steg 2 går högst några få om dagen in i en vagn som kör, där gatan är för trång för att väja. **Uppfyllt, ingen gör det.**
* `--trace-food` visar lika många köp som förut, på någon procent när. **Uppfyllt,** 1 344 mot 1 343.
* `[work]` visar inga fler tilldelningar i ett steg utan vagn, och staden är densamma en dag när ingen vagn är ute.
  **Uppfyllt.** En Bellday i den klättrande staden är lika med och utan steg 2 från klockan 02 till 18. Då börjar lyktrundan, som
  ändrades i samma bygge.

I tre dygn med alibit fastnar ingen, i någon av städerna.

## Så räknas det

`cathedral-headless --city terraces --start-office watch --start-day 2 --watch-clock 0.85 --weather clear --trace-carts`
ger en `[cart]`-rad för var och en som vagnen träffar: om hen stod eller gick, vad som håller hen där, och om det finns
fri mark åt sidan. `[carts]` sist är summan. Modellen ligger i
`underlag/evidence/terrang/t3c/08-jamna-rutor/nya_platser.py`, och kontrollen mot utskrivna punkter i `utskrivet.py`.