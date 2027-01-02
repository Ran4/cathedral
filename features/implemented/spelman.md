Status: 2027-01-02 · **Inne i develop** sedan 2027-01-01 20:23. Kvar: höra bandet, vevliran och sången i spelet. Bilder i 60:s natt.

# Fler spelmän

Rasmus 2027-01-01, i röstsamtal: fler spelmän, framför allt på värdshusen, "kanske ett litet band", och en till ute på ett torg. Man ska
kunna be dem spela olika låtar.

I dag har staden en enda som spelar, den dåliga fiolspelaren ovanför Crookneck Lane (`implemented/…/049_the_bad_fiddler_of_crookneck_lane.md`).
Hen hörs bara genom ett fönster. De musiker som finns i rollistan sitter på The Hungry Ox hela kvällen utan instrument.

**Gränser:** inga nya personer i rollistan. Musiken skrivs som noter och görs till ljud av spelets egen kod. Spelet ringer aldrig någon
tjänst för den. Ingen ny bakning av gångvägarna. Den stora värdshusfeaturen som Rasmus nämnde är något annat och byggs inte här.

## När staden utspelar sig, och hur spelmän fungerade då

Loren säger "medieval city-state" och räknar egna år (F.437). Korsvirke, gotisk katedral, skrån, inget krut och inga tryckta böcker
motsvarar ungefär 1300- och 1400-talet hos oss, alltså något före det 1500-tal som Rasmus gissade på. Så var det då:

- **Instrument.** Man skilde på starka instrument för utomhus (skalmeja, trumpet, trumma) och svaga för inomhus (fiddla, harpa, luta).
  Den som ledde dansen kunde vara en enda person med flöjt i ena handen och trumma i andra. Vevliran var folkets instrument från 1200-talet.
- **Storlek.** Två till fyra som spelade ihop var det vanliga. Stadens egna pipare var oftast tre.
- **Musiken.** En melodi, en liggande ton under den och en trumma, inga ackord. Dansen estampie har korta stycken som spelas två gånger,
  först med ett öppet slut och sedan med ett stängt.
- **Betalt.** Stadens och adelns spelmän hade lön och kläder. De andra fick mynt, mat och öl av dem som lyssnade.
- I loren: "Musicians, singers, storytellers … work for coins in taverns, markets, lodging houses" (`occupations.json`). The Hungry Ox är
  hemmet för **The Water Knows One**, båtfolkets sång, med fem verser och en refräng. Den ska höras 30 m ut i gränden och sjungs
  **högre när en grå rock går förbi** (`lore/second_sun/08_folk_culture.md`).

Källor: [LRB om Rastalls bok om spelmän](https://www.lrb.co.uk/the-paper/v46/n10/irina-dumitrescu/pimps-and-prodigals),
[Civic minstrels in late medieval England](https://www.cambridge.org/core/product/0D2CDECDF4C6E528E0F8D0EB9B67A22B/core-reader),
[Medievalists.net om instrumenten](https://www.medievalists.net/2025/03/musical-instruments-medieval-europe/),
[Estampie](https://en.wikipedia.org/wiki/Estampie).

## Vilka som spelar, var och när

Alla finns redan. Varken hemmen, arbetsplatserna eller deras dagar ändras, utom där det står.

| Var | När | Vem | Med vad |
|---|---|---|---|
| The Hungry Ox | Lamplight till Watch, 18–02 | Havise Fitch, 16, musiker | fiddla |
| | | Grigor Rill, 15, musiker | flöjt och trumma |
| | | Gude Tarn, 44, sångerska | gittern, en liten luta |
| | | Petronel Ashe, 48, sångerska | rösten och en tamburin |
| Wickmarket | Dayspring till Lamplight, 07–18 | Colm Sedge, 57, sagoberättare | vevlira |
| | | Tobin Kett, 7, dansare | dansar till |
| The Bell and Ladle vid Bellstand | Lamplight till Watch | Colm Sedge | vevlira |

- **Bandet på The Hungry Ox** står framför köksluckan med ansiktet mot rummet. På dagen sitter de på sina vanliga platser.
- **Colm** har i dag hela dagen och halva natten på Wickmarket. På kvällen går han nu till Renna Tapsters krog, som ligger på hans väg hem. Där sitter
  bödeln, utroparen och kyrkvaktaren redan. Det är stadens andra krog. Tobin är sju år och går hem när det mörknar.

## Låtarna

Sju stycken, 40 till 90 sekunder. Skrivna för spelet, i kyrkotonarter och med liggande bas.

| Låt | Slag | Varifrån |
|---|---|---|
| The Water Knows One | båtfolkets sång, med ord. Gästerna sjunger med i refrängen | loren |
| The Dry Race | snabb hoppdans | båtloppet i den torra kanalen |
| The Butchers' Ox | tung ringdans | oxen som helstektes i den stora kölden |
| Rain on the Reeds | långsam klagan, med ord | barnramsan om de tre veckornas regn |
| Three Went In Walking | gångmelodi, med ord | hopprepsramsan om glasmästarna |
| One More Turn | vaggande visa | den som den dåliga fiolspelaren övar på, här spelad som den ska låta |
| Three Notes for the Lamplighter | stilla, för vevlira | lykttändarnas tre visslade toner |

## Så fungerar det

- **De spelar i omgångar:** en låt, en paus på 20 till 45 sekunder, nästa låt. Ordningen växlar från kväll till kväll.
- **Man ber dem om en låt** genom att prata med dem, som med alla andra. Språkmodellen avgör, och har för det verbet `play_tune`. Bandet
  bryter av, låter tonen dö ut, och börjar på den man bad om inom tio sekunder. De kan säga nej, vara sura eller vilja ha betalt. En gnista räcker man fram som i
  dag.
- **Pratar man med en av dem slutar just den att spela** och vänder sig om, medan de andra fortsätter.
- **Alla som hör vet vad som spelas.** Den som står inom 20 m har en rad om det i sin prompt, så att man kan tala om musiken med vem som helst.
  En rad säger också åt spelmannen vad hen spelar, med vilka och vilka låtar de kan, även på dagen: då kan hen svara "kom till Oxen i kväll".
- **Folk samlas.** På Wickmarket går ljusstöparna och Sibbe Rusk, högst tre åt gången, fram till Colm och lyssnar i en halvtimme av stadens
  tid, och går sedan tillbaka till sitt. Tobin dansar i takt så länge vevliran går. På The Hungry Ox sitter gästerna redan där. De applåderar
  när låten är slut.
- **Grå rockar:** går någon av dem förbi The Hungry Ox medan The Water Knows One sjungs, sjunger de högre.

## Ljud och rörelse

- **Varje ljud går att byta ut för sig, och noterna är kvar.** `cathedral_music::Instruments` har ett ljud för varje instrument, för var och en som
  sjunger, för klapparna och för tamburinen. `Instruments::default().with(Instrument::Fiddle, …)` sätter in ett annat: något som räknar fram
  tonerna (`Sound`) eller en färdig inspelning av varje låt (`Recorded`). Rörelserna går efter noterna och märker inget.
- **Instrumenten är inspelade toner** (Rasmus 2027-01-01: "Spela in ljudet med elevenlabs också som i fioltråden", "få med en hurdy gurdy
  också"). ElevenLabs har gjort en ton eller ett slag i taget: fiol, flöjt, trumma, luta, tamburin, vevlira med bordunsträngar, två par händer och två
  applåder. `scripts/music/takes.py` mäter tonhöjden och klipper, och koden sätter ihop dem efter noterna (`synth/takes.rs`): närmaste ton, stämd
  rätt, och omväxlande två när det finns två. En ton som är längre än tagningen går runt i dess mitt. Vad som frågades efter och hur det gick står i
  `crates/cathedral-music/assets/SOURCES.md`. Spelet behöver ingen nyckel och inga krediter.
- **Sången är ElevenLabs** (Rasmus 2027-01-01 om de uträknade rösterna: "rösten är bajs, kan vi sjunga med elevenlabs eller nått istället?", och efter ett
  prov: "kör på då, gör klart grejerna för typ 8k krediter"). ElevenLabs Music sjunger orden utan band på en egen melodi, och `scripts/music/voices.py`
  flyttar varje stavelse till sin not. Petronel, Gudes andrastämma, Colm och sju gäster har var sin röst i de tre låtar som har ord. De färdiga sångerna ligger
  i `crates/cathedral-music/assets/sung/` (9 MB). Ändras en not säger ett prov till, och då körs skriptet om. Det kostar inga krediter.
- Ny liten crate, `crates/cathedral-music`: noterna, och det som gör dem till ljud. Den känner varken till spelet eller simuleringen, så att
  låtarna går att skriva ut som ljudfiler på några sekunder.
- **Var och en hörs från sin plats, och den man står närmast hörs mest** (Rasmus 2027-01-01: "det är inspelat som separata Tracks va? Så om man är
  närmare sångaren låter han mer osv?"). Alla spår har samma klocka. I rummet räcker två steg för att en annan av de fyra ska höras mest (`near` i
  `src/soundscape/players.rs`), och på torget är Colm starkare när man står framför honom.
- Gästerna är sju egna spår. När en låt börjar får upp till fyra män och tre kvinnor eller barn som är på plats i rummet var sin röst och var sitt par
  händer. De behåller dem till nästa låt, och den som går eller pratar med en är tyst under tiden.
- Spåren räknas ut på en egen tråd innan låten börjar, så att ingen bildruta väntar.
- Genom väggen och golvet hörs bandet dovt, alla som ett enda ljud. Kammaren som går att hyra ligger ovanpå (egen tråd).
- Under samtal sänks musiken som allt annat ljud.
- Instrumenten är former i händerna, som verktygen på Cinder Row. Inne i The Hungry Ox har de rummets varma ljus som den som spelar
  (`light_their_tools` i `src/smart_actors/body/firelight.rs`). Annars blir de blå av himlen. Stråken byter håll med noterna och trumpinnen slår på slagen.
- `crates/cathedral-sim/src/music.rs` håller reda på vem som spelar vad och när. Det sparas med staden.
- **Spak:** `CATHEDRAL_NO_MUSIC=1` stänger av spelmännen för en körning.

## Prov

- Alla sex är på plats och spelar, i båda städerna, och går hem som förut.
- En låt man ber om börjar inom tio sekunder, också efter att staden sparats och laddats.
- Ljudet: rätt tonhöjd på varje not, ingen övermodulering, instrumenten i takt, tyst efter sista tonen.
- Händerna når instrumenten, och inget går in i kroppen.
- Den man står framför hörs mest, var man än står i rummet.
- Prompten är oförändrad för alla som varken spelar eller hör musik.
