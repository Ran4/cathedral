Status: 2026-12-30 · **I develop sedan 51:** trettio är ute mellan klockorna. Sedan 52 står grupper vid trappan, på Gradine och på Fabric Way. Åttio korta ärenden för de extra invånarna är i 53. Tjugo till är skrivna till 54, inte byggda. Till 55 är grupper vid bodarna i The Cut skrivna, och sex ärenden förbi packsadlarna vid Wool Gate. Folk äger vem som går, vart och när. Figurer gör det som bärarna bär (962).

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
* **I 52 (1064):** buden från Grey Press går ända ner till Wickmarket, för stora trappan var den tommaste vägen av alla. Räknat blir det 12 passager mitt i trappan
  mellan 08:24 och 11:30. De extra får 43 platser (45 i den platta staden) i grupper om två och tre vid trappan och längs Fabric Way (`features/implemented/gangvagarna_bakas_om.md`, den andra bakningen).
* **I 53: korta ärenden för 80 av de extra** (`round/residents/visits.rs`), 08:00–11:30 och 12:30–15:30, inte på Bellday och inte i regn. De går till en ledig plats vid en dörr på andra
  sidan en tom gata, står där 20–60 sekunder och går hem. Högst 36 är ute samtidigt. Platsen är en av de bakade, så ingen kan stå i någon. Gatorna är de som var tomma på bilds promenad genom
  52 (1117).
* **Till 54, skrivet 2026-12-29, inte byggt: 20 till,** alltså högst 100, och högst 48 ute samtidigt. De går längs The Cut norr om Tally Bridge, åtta vid bron och tolv vid repslagarbanan. De 80 första går som förut.
  Vägen bakom Wickmarket har redan folk (1166). I den platta staden är trappan och vägen till Ilvane avskurna, och ingen har närmaste vägen längs The Cut. Där går omkring 35, som i 53.
* **I 53: grupperna byts ut** (`round/residents/turns.rs`). De 43 som står tillsammans (45 i den platta staden) har ingen ledig plats bland sig, så ingen av dem rörde sig på hela
  dagen. Nu går en i taget bort till en grannes hus mellan 07:30 och 14:30, och den grannen står i stället för dem i en till två timmar. Var och en går en gång om dagen innan någon går igen, och alla är tillbaka före 18. På natten går de in genom
  sin egen dörr, som alla som har en. Det ritar spelet redan i 52, men i spelmotorns spår ser det ut som att de står kvar.
* **När klockan går fort** (T-tangenten) ger sig ingen av, för de går lika sakta ändå och skulle komma hem mitt i natten. Ingen går heller till en plats där alla platser har en boende.
* **Till 55, skrivet 2026-12-30, inte sett i spelet: folk vid bodarna i The Cut.** Tio platser på östra sidan: två grupper om tre som pratar med varandra (z 113 och 166) och två par som ser på varorna (z 117 och 169,5).
  De ligger i `BOOTHS` i `scripts/bake_resident_groups.py` och är med i 55:s nät. De är grupper som de andra, så de byts ut med grannar på dagen och går in på natten.
* **Till 55, skrivet: sex av de hundra ärendena går förbi packsadlarna** innanför Wool Gate, dit ingen gick. De är tagna från trappan, vägen till Ilvane och gränden vid Fabric Way, två från varje, så att det fortfarande är hundra.
* Spaken för båda är `CATHEDRAL_NO_VISITS=1`. Över 0,3 ms per bildruta tas ärendena bort igen.

Andel av tiden mellan 9 och 12 när någon alls syns i bilds kameror, med 1 000 extra i den klättrande staden, räknat ur simuleringens spår:

| Kamera | 51 | 52 | 53 |
|---|---:|---:|---:|
| Trappan nerifrån (`002`) | 36 % | 48 % | 93 % |
| Mitt i trappan (`003`) | 17 % | 29 % | 69 % |
| Gränden vid Fabric Way (`005`) | 57 % | 38 % | 81 % |
| Vägen till Ilvane (`013`) | 33 % | 31 % | 64 % |
| Mot Bellstand (`016`) | 45 % | 48 % | 69 % |

Sextio bilder ur 53 bekräftar det i stort (1164). Räkningen känner inte till trappans sidomurar, så `002` är 8 av 10 i bilderna. På själva trappstegen är någon 64 % av tiden i den nedre
trappan och 71 % i den övre.

Norr om Tally Bridge räknade spåret till ingen före middag i 53. I bilderna gick där en eller två (1166). För 54 är det en modell i Python på spåret från 53 (`turer_ner.py`), med ett enda slumptal:

| Kamera | 53 | 54, modell |
|---|---:|---:|
| The Cut norr om Tally Bridge (`ner-011`) | 0 % | 90 % |
| The Cut vid repslagarbanan (`ner-012`) | 0 % | 83 % |
| Därifrån mot Wickmarket (`ner-013`) | 0 % | 83 % |

Andel av tiden mellan 10 och 11 när någon syns närmare än 30 m i The Cut, med 1 000 extra, räknat i simuleringen en gång i sekunden. Räkningen tar med den som är framför kameran, men vet inte om något skymmer. 55 är räknat på provbakade nät med samma platser:

| Kamera | 54, klättrande | 55, klättrande | 54, platta | 55, platta |
|---|---:|---:|---:|---:|
| `cut-syd` | 35 % | 100 % | 11 % | 100 % |
| `cut-mitt` | 46 % | 100 % | 0 % | 100 % |

Vid packsadlarna, mellan 08:00 och 11:30, är någon där 24 % av tiden i den klättrande staden och 42 % i den platta. Utan de sex ärendena är det 0 % i båda.
