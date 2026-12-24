# Folk går ur vägen för vagnar

Status: steg 1 finns i develop sedan 2026-12-24 (40). Över sex dagar gick de som blir överkörda där de står från 15 till 2. Steg 2, att folk går runt vagnarna, är skrivet till bygge 41. Räkneverket finns (`--trace-carts` i
cathedral-headless). Siffrorna nedan kommer ur en modell. Räkningen före och efter steg 1 är gjord (leverans 638). Steg 3,
att vagnen väntar, görs bara om räkningen efter steg 2 visar att det behövs.

## Vad som händer

En vagn kör rakt genom folk, och folk går rakt genom vagnen. Det finns två vagnar: Bredes ylle från Wool Gate
(Highmarket och Fourth) och Lantern Roads från Stone Gate (Second, Fifth och Lowmarket). Fem dagar av sju är en av
dem i staden, från Dayspring till Lamplight. På en dag kör den två eller tre resor, 730 till 1 320 m sammanlagt.

Simuleringen har bara köpmannen som går först och medhjälparna bredvid. Hästen och vagnen, sju meter till, läggs
till i spelet längs köpmannens spår (`src/smart_actors/road_carts/team.rs`). Därför vet ingen i staden om dem, och
vagnen vet inte om någon.

## Hur ofta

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

**Körningen fyller i det som saknas:** hur många som går in i vagnen, och hur många som faktiskt har hunnit fram.

## Lösning, enklast först

**1. Ingen har sin plats i vagnens spår. Skrivet.** Ett villkor till i `Round::leaves_room` (`round/standing.rs`),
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

Räkna sedan om. Steg 2 och 3 görs bara så långt siffrorna kräver.

**2. Den som ändå är i vägen tar ett steg åt sidan.** Folk gör redan så för bödeln vid the Bell and Ladle
(`hangman::Space`): den som står inom hans krets går ut ur den och kommer sedan tillbaka av sig själv. Vagnen blir en
sådan yta, från 3 m framför köpmannen till vagnens bakkant. Den som står i ett samtal får ta steget utan att samtalet
bryts. Den som är på väg tvärs över stannar vid kanten tills vagnen har passerat, omkring tre sekunder.

**3. Vagnen väntar om det inte går.** Köpmannen stannar när någon är kvar framför hästen, även spelaren, och
medhjälparna med honom. Efter 10 s kör han vidare som i dag, så att en vagn aldrig blir stående.

## Får inte hända

* **Köer och stånd löses inte upp.** Steg 2 rör inte den som köar, handlar, äter vid ett stånd, säljer, hämtar vatten,
  hålls av lagen eller är bunden vid ett märke. Bödelns yta hoppar redan över dem.
* **Inga nya nät, och gamla sparningar laddar.** Inget nytt sparas. Var vagnen är räknas ur köpmannens spår, som i
  spelet, och läggs rakt bakom honom efter en laddning.
* **Ingen kostnad att tala om.** Steg 1 räknas bara när någon väljer plats. Steg 2 och 3 bara medan en vagn rör sig.
* Vagnen kommer fram i tid: till Seven Lofts före 12, till Draper's Reach före 18 och ut genom porten före mörkret.

## Klart när

Räknat med `--trace-carts` på en Second, en Highmarket och en Lowmarket i båda städerna:

* Efter steg 1 kör vagnen inte genom någon som står på sin plats.
* Efter steg 2 och 3 kör den inte genom någon alls, utom den som den har väntat 10 s på.
* `--trace-food` visar lika många köp som förut, på någon procent när.
* `[work]` visar inga fler tilldelningar i ett steg utan vagn, och staden är densamma en dag när ingen vagn är ute.

Alla gränser är förslag. Sätt om dem när körningen är klar.

## Så räknas det

`cathedral-headless --city terraces --start-office watch --start-day 2 --watch-clock 0.85 --weather clear --trace-carts`
ger en `[cart]`-rad för var och en som vagnen träffar: om hen stod eller gick, vad som håller hen där, och om det finns
fri mark åt sidan. `[carts]` sist är summan. Modellen ligger i
`underlag/evidence/terrang/t3c/08-jamna-rutor/nya_platser.py`, och kontrollen mot utskrivna punkter i `utskrivet.py`.
