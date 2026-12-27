Status: 2026-12-27 · **Beslutat till bygge 51** (958). Skriven på `vertical/t3c-51`, inte byggd. Folk äger vem som går, vart och när. Figurer gör det som bärarna bär (962).

# Ärenden mellan klockorna

På bilds promenad från Gradine till Bellstand, klockan 10 till 13, syntes ingen människa på 11 av 13 bilder.

**Skälet:** en runda byter plats bara när en klocka ringer. Från halv tio till tolv och från halv två till tre är nästan ingen på väg någonstans, i hela staden. The Cut ser levande ut för att 48
personer har sin post där.

**Lösningen:** trettio av dem som står många tillsammans på samma post går ut mellan klockorna, från 08:30 till 12 och från 13 till 15, alla dagar utom Bellday. Inga nya personer.

## Vem går vart

| Ärende | Vem | Den klättrande staden | Den platta staden |
|---|---|---|---|
| Bud | fyra tjänare på The Wickmarket | upp förbi Gradine och kröken på Fabric Way till Coswald's Yard, och ned igen | till kröken och ned igen |
| Bud | fyra budbärare på The Bellstand | Bell Way, bakom katedralen, Ilvane, Crookneck, Coswald's Yard, och tillbaka | Bell Way till husen bakom katedralen |
| Bud | Mote på Coswald's Yard | samma väg åt andra hållet | till gatan ovanför stora trappan |
| Laga något | fem vagnmakare och snickare | Coswald's Yard till husen bakom katedralen | till hörnet nedanför gården och till kröken |
| Bära till bygget | sju arbetare och snickare | Coswald's Yard till norra sidan av katedralen, och tomhänta tillbaka | samma |
| Titta på bygget | nio, från fyra olika poster | några stopp i närheten, där de står en stund och ser upp mot tornet | samma eller kortare |

I den platta staden är vägen mellan Bellstand och Coswald's Yard en lång omväg, så där är turerna kortare.

**Det bärarna bär:** plankor (Ansel Dask, Colm Quern, Gile Crake), säckar (Sibbe Stott, Ewart Lark) och ok med hinkar (Renna Crake, Noll Hobbe).

## Regler

* **Klockslaget ensamt säger var var och en ska vara** (`round/outings.rs`). Därför sparas ingenting, och gamla sparningar går att ladda. Lasten syns inte direkt efter en laddning, utan nästa gång
  någon lämnar gården.
* **Posten i rundan är orörd.** Hunger, törst, regn, lagen och ett samtal går före ärendet, och nästa stopp avbryter inget samtal.
* **Den som är hungrig vid middagen går hem och äter sig mätt först,** och går ut sedan.
* **Köpen ska inte ändras:** den som är ute letar efter mat från sin vanliga post, eller från hemmet på eftermiddagen. Ingen av dem säljer, vaktar en brunn eller har en plats i de öppna husen.
* **Lasten är bara bild,** aldrig ett föremål. De tar upp den när de går från gården, behåller den om de stannar på vägen och har ställt ned den när de är framme. Den som inte hinner fram före
  klockan stannar på gården. I den platta staden, där vägen är dubbelt så lång, bär ingen något på eftermiddagen.
* **Den som frågar får veta vart de är på väg,** till exempel "the bend of Fabric Way, with a message".

## Räknat, inte sett i spelet

Personer som passerar per timme, klockan 9 till 12, i Python med riktiga gångtider:

| Plats | Klättrande | Platta |
|---|---:|---:|
| Gradine | 3,7 | 0 |
| kröken på Fabric Way | 4,0 | 9,3 |
| Fabric Way mot Coswald's Yard | 12,3 | 10,3 |
| hörnet nedanför Coswald's Yard | 7,7 | 10,3 |
| Ilvanes ankarhus | 7,0 | 0 |
| husen bakom katedralen | 5,3 | 4,0 |
| Bell Way | 2,3 | 6,3 |

Av bilds tretton bilder väntas i den klättrande staden omkring sju ha någon i bild mot 0,1 i dag.

## Kvar

* Bygge, prov och tre dygn i båda städerna, med köpen och alibigåtan jämförda mot bygget före.
* Resten av staden står fortfarande still mellan klockorna. Orkestratorn avgör om fler ska gå i bygge 52.
