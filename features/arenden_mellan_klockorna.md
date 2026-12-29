Status: 2026-12-29 · **I bygge 51** (`08aebc2`), och trettio är ute mellan klockorna. Buden till Wickmarket är skrivna till 52, inte byggda. Folk äger vem som går, vart och när. Figurer gör det som bärarna bär (962).

# Ärenden mellan klockorna

På bilds promenad från Gradine till Bellstand, klockan 10 till 13, syntes ingen människa på 11 av 13 bilder.

**Skälet:** en runda byter plats bara när en klocka ringer. Från halv tio till tolv och från halv två till tre är nästan ingen på väg någonstans, i hela staden. The Cut ser levande ut för att 48
personer har sin post där.

**Lösningen:** trettio av dem som står många tillsammans på samma post går ut mellan klockorna, från 08:30 till 12 och från 13 till 15, alla dagar utom Bellday. Inga nya personer.

## Vem går vart

| Ärende | Vem | Den klättrande staden | Den platta staden |
|---|---|---|---|
| Bud | tre skrivare och en präst från Grey Press | kröken på Fabric Way, Gradine, nedför stora trappan till Wickmarket, och tillbaka (från bygge 52, förut Coswald's Yard) | kröken, Gradine och tillbaka |
| Bud | fyra budbärare på The Bellstand | Bell Way, bakom katedralen, Ilvane, Crookneck, Coswald's Yard, och tillbaka | Bell Way till husen bakom katedralen |
| Bud | Mote på Coswald's Yard | samma väg åt andra hållet | till gatan ovanför stora trappan |
| Laga något | fem vagnmakare och snickare | Coswald's Yard till husen bakom katedralen | till hörnet nedanför gården och till kröken |
| Bära till bygget | sju arbetare och hantverkare | Coswald's Yard till norra sidan av katedralen, och tomhänta tillbaka | samma |
| Titta på bygget | nio, från fyra olika poster | några stopp i närheten, där de står en stund och ser upp mot tornet | samma eller kortare. Två krukmakare från Cinder Row stannar hemma, för dit är det 850 m |

I den platta staden är vägen mellan Bellstand och Coswald's Yard en lång omväg, så där är turerna kortare.

**Det bärarna bär:** plankor (Ansel Dask, Colm Quern, Gile Crake), säckar (Sibbe Stott, Lise Tarn) och ok med hinkar (Renna Crake, Noll Hobbe).

## Regler

* **Klockslaget säger var var och en ska vara** (`round/outings.rs`). Därför sparas inget nytt, och gamla sparningar går att ladda. En sen bärare går klart sin väg, och det syns redan på den gång som sparas. Lasten syns inte direkt efter en laddning, utan nästa gång
  någon lämnar gården.
* **Posten i rundan är orörd.** Hunger, törst, regn, lagen och ett samtal går före ärendet, och nästa stopp avbryter inget samtal.
* **Den som är hungrig vid middagen går hem och äter sig mätt först,** och går ut sedan.
* **Köpen ska inte ändras:** den som är ute letar efter mat från sin vanliga post, eller från hemmet på eftermiddagen. Ingen av dem säljer, vaktar en brunn eller har en plats i de öppna husen.
* **Ingen av dem hämtar vatten.** Den som gör det vänder hem efter en dryg timme. Därför är tjänarna på The Wickmarket inte med, som de var i förslaget.
* **Ingen går ut i regnet från en torr bostad,** och ingen vänder om på vägen hem till middagen. Tre som har ett hem men står kvar på posten vid middagen går bara ut på förmiddagen.
* **Lasten är bara bild,** aldrig ett föremål. De tar upp den när de går från gården, behåller den om de stannar på vägen och har ställt ned den när de är framme. Den som inte hinner fram före
  klockan stannar på gården. I den platta staden, där vägen är dubbelt så lång, bär ingen något på eftermiddagen.
* **Den som frågar får veta vart de är på väg,** till exempel "the bend of Fabric Way, with a message".

## Räknat, inte sett i spelet

Personer som passerar per timme, klockan 9 till 12, i Python med riktiga gångtider. I dag är det nära noll på alla raderna i den klättrande staden:

| Plats | Klättrande | Platta |
|---|---:|---:|
| Gradine | 1,7 | 0 |
| kröken på Fabric Way | 4,3 | 12,0 |
| Fabric Way mot Coswald's Yard | 12,3 | 10,3 |
| hörnet nedanför Coswald's Yard | 7,7 | 10,3 |
| Ilvanes ankarhus | 7,0 | 0 |
| husen bakom katedralen | 5,3 | 4,0 |
| Bell Way | 2,3 | 6,3 |

## Kvar

* Bygge, prov och tre dygn i båda städerna, med köpen och alibigåtan jämförda mot bygget före.
* **Till 52, skrivet 2026-12-29 (1064):** buden från Grey Press går ända ner till Wickmarket, för stora trappan var den tommaste vägen av alla. Räknat blir det 12 passager mitt i trappan
  mellan 08:24 och 11:30. De 1 000 extra får 45 platser i grupper om två och tre vid trappan och längs Fabric Way (`features/gangvagarna_bakas_om.md`, den andra bakningen).
* **Till 53, skrivet 2026-12-29, inte byggt:** korta ärenden för högst 80 av de extra (`round/residents/visits.rs`), 09:00–10:30 och 13–16. De går över en av nio tomma gator till en ledig
  plats vid en dörr på andra sidan, står där 20–60 sekunder och går hem. Högst 20 är ute samtidigt. Platsen är en av de bakade, så ingen kan stå i någon. Räknat ger det 2 till 10 fler
  förbipasserande i timmen på varje gata i den klättrande staden. I den platta staden är trappan och vägen till Ilvane avskurna, så där går de längs Fabric Way och bakom katedralen.
  Spaken är `CATHEDRAL_NO_VISITS=1`. Mät från en ny värld, för vilka som går bestäms när staden börjar. Över 0,3 ms per bildruta tas de bort igen.
