Status: 2026-12-29 · **I develop sedan 50,** alla fem rörelserna, sedda i spelet i båda städerna och godkända (997, 1008). Kvar till 51: den som stryker tyg i hall 5 når bänken och inte tyget, Svens hammare följer med när järnet lyfts, och Rohese Sparrs pensel.

# Folket arbetar

De 26 som har en plats i verkstäderna, hallarna och på kyrkogården (`round/at_work.rs`, i bygge 49) står nästan alla med händerna i sidan. Skälet är att 19 av dem är klädda som
hantverkare, och hantverkarens vana är tummarna vid bältet (`idle_arms.rs`). De ska arbeta med det som redan finns framför dem.

**Villkor:** bara nära kameran, inga nya material, köpen och alibigåtan orörda.

## De fem rörelserna

| | Rörelse | Vem | Finns i dag | Behöver |
|---|---|---|---|---|
| **1** | **Järnet i elden.** Båda händerna på en stång. Skjut in, vrid långsamt, dra ut och titta | Ansel Vell, Dunstan Crake, Sven, Petronel Rud, Ewart Bram. Jonet Sparr i gryningen, Rohese Sparr på eftermiddagen | nästan: `grip()` i `procession.rs` lägger två händer på ett skaft | en stång, omkring 1 m |
| **2** | **Arbete vid bordet.** Vänster hand håller, höger drar ett snitt eller klipper, kroppen lutar sig fram | Ede Pike, Tobin Crake och Jonet Sparr med glas och bly. Sible Toll, Hamel Rud och deras två lärlingar med tyg. Aubin Quern | nästan: de sittande arbetena (`seated.rs`) har slag, verktyg och armar som når en punkt | samma sak stående, ett kort järn och en sax |
| **3** | **Stryka och känna på tyget.** Händerna går över tyget som ligger där | Ewart och Rohese Skell vid alnen, Osanne Mott, Clemence Mere, Idonea Nett. Rohese Pell bara med höger hand | degen i `seated.rs` är samma rörelse | inget nytt föremål |
| **4** | **Spaden.** Ewart Fitch gräver och kastar upp på högen. Noll Fitch lutar sig på sin | de två | luta sig: samma `grip()`. Gräva: inget | en spade på 1,4 m och böjda knän |
| **5** | **Hammaren.** Några slag, en paus, titta på järnet | Sven, på förmiddagen | stenhuggarens sittande knackning är för liten. Hammaren finns som sak | att den modellerade hammaren på städet tas bort |

**Mest för minst arbete:** 1 och 2 ger 13 personer arbete, och båda bygger på kod som finns. 4 och 5 är en eller två personer var, men de starkaste bilderna.

**Bortvalt:** *bära* finns redan när någon verkligen håller något, och den som står stilla har inget att bära. *Vika* kräver ett tyg som rör sig, en rad färdiga nät som byts. Det kan komma i 51.

## De som ska stå stilla

Warin Skell väntar under grinden, Rohese Varn läser vägtavlan, Noll Fitch står vid klockan klockan 12 och vid bendörren på eftermiddagen, Ansel of Brede och Lise Kern tar emot folk.
De får en annan vana än händerna i sidan: händerna i varandra framför sig eller bakom ryggen, som redan finns. Rohese Sparr vid stafflet får en liten ruta i vänster hand och en pensel i höger,
för den stora rutan är två meter bort.

## Regler

* **Bara nivå A:** inom 40 m och högst 64 personer. Där byts armarnas ställning redan i dag.
* **Den som talar med spelaren slutar arbeta,** liksom den som bjuder ut något, säljer, gör en gest eller förs bort. En nick stör inte. `Round::at_work` räknar också den som vänt sig mot
  spelaren, så rörelsen måste även fråga efter riktningen (`Place::yaw`).
* **Inget hopp:** in på omkring 1 s, ut på 0,2 s. Lagret får inte läggas i `reserved` i `body.rs`, för då släpps armarna på en bildruta.
* **Ingen takt:** varje person har sin egen fas, med pauser på några sekunder efter 8–20 s arbete.
* **Verktygen är bara bild,** aldrig föremål i simuleringen. Annars hamnar de i samtal, köp och sparningar. Mönstret är krogens kruka (`LadlePot`), med det gemensamma materialet för saker.
* **Det en person bär göms medan hen arbetar,** som för den som ber. Annars står Ewart Bram kvar med veden på axeln. Ägandet rörs inte.
* **Regnet:** den som står ute utan tak slutar arbeta tills det är över.
* **Tobin Crake är aldrig vid elden,** och Rohese Pell lyfter inget med vänster arm. Båda står i deras blad.
* **Inget rör ekonomin:** av de 26 finns bara Ewart Skell i `food.json`, och han är inte vid alnen när han väver och säljer. Ingen av dem är med i alibigåtan.

## Vem gör vad

**Folk** (`round/at_work.rs`):

* `Place::craft` säger vilket arbete det är, och `Place::bench` var arbetsytan ligger: kanten, själva arbetet och höjden, i meter rakt fram. Måtten är tagna ur de packade modellerna
  (`arbetsytor.py` och `arbetsytor2.py` i underlaget).
* `Round::busy(world, talks)` ger dem som arbetar just nu: de är på plats, har vänt sig mot arbetet, har något att göra, talar inte med spelaren (`talks`) och står inte i regnet.
  Den vet inget om det som någon bjuder ut, säljer eller gestikulerar, så det frågar lagret själv.
* Tolv punkter flyttas 0,25–1,6 m, så att den som står där når det den arbetar med. Alla punkter är öppna i båda näten, så ingen ny bakning behövs.

| Vem | Ny punkt (X; Z) | Riktning |
|---|---|---|
| Sible Toll | (142,625; 202,125) | som nu |
| Hamel Rud | (152,625; 193,875) | som nu |
| Noll Thorn | (141,625; 203,625) | som nu |
| Havise Skep | (152,125; 195,375) | som nu |
| Aubin Quern | (31,375; 252,625) | som nu |
| Osanne Mott | (30,625; 253,125) | som nu |
| Ewart Skell | (83,625; 233,875) | som nu |
| Clemence Mere | (127,125; 211,875) | som nu |
| Idonea Nett | (129,375; 209,875) | som nu |
| Rohese Skell, från 12 | (82,875; 234,875) | −125° i stället för −86° |
| Rohese Pell | (80,875; 234,125) | 41° i stället för −19°, med ansiktet mot gatan |
| Sven, 07–12 | (−95,875; 147,125) | 165°, mot städet. Vid elden 05–07 och 15–18. På eftermiddagen är Sven tillbaka först omkring 16:40, så städet hade annars stått tomt nästan hela dagen |

**Figurer** (`src/smart_actors`): ett lager i `animate_body_pose` direkt efter vanorna, före bärandet och gesterna. Fyra små verktyg. Helst också en hand som sluter sig om ett skaft:
den finns nästan i `hand.py`, och bild har bett om den för kniven (916). `bodies.bin` packas då en gång.

**Tally:** tar bort hammaren på städet (`scripts/tally/glaziers.py`, `anvil()`) nästa gång `cinder_row.bin` packas. Annars slår Sven med en hammare rakt genom en annan.

**Maren:** tar bort spaden i jordhögen, om de två männen får varsin.

## Ljudet av hammaren

Ett slag kan göras i koden, som ugnens järn redan görs, och spelas på samma tid som rörelsen, bara för den närmaste smeden. **Det får aldrig gå genom `catalog.toml`.** Där blir varje slag något
som alla i närheten hör, också genom väggar, och den närmaste får ett betalt svar i sitt huvud.

## Farten

En arbetande person kostar omkring 2 µs mer i posen (uppskattat ur 919). Högst nio av de 26 är nära samtidigt, på Cinder Row. Det som kostar är näten: ett verktyg är ett nät till per person, utan
egen skugga. Spak: `CATHEDRAL_NO_WORK_POSES=1`, mätt med och utan i samma jobb.

## Prov

* Handen ligger vid arbetsytan i varje rörelse, för den kortaste och den längsta.
* Den som talar med spelaren arbetar inte, och armarna hoppar aldrig mer än en liten vinkel per bildruta.
* Verktyget är borta efter klockan 12 och 18, bortom 40 m och efter en laddning vid en annan timme.
* Tobin har aldrig en stång i elden, och Rohese Pells vänstra hand lyfter aldrig.
* Antalet föremål i staden och ögonblicksbilden är desamma med och utan lagret.
* De flyttade punkterna klarar proven i `round/city_tests.rs`, och `natprov` visar samma köp som 49.

## Ordning

1. Folk lämnar arbetet, arbetsytan och de flyttade punkterna i `at_work.rs`.
2. Figurer bygger lagret med rörelse 1 och 2, och de nya vanorna för dem som står stilla.
3. Rörelse 3 och 4.
4. Rörelse 5 med ljudet, när hammaren är borta från städet. Hinner den inte till 50 går den i 51.
