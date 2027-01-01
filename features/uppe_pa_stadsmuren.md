Status: 2027-01-02 · **S1 och S3 är inne i develop** sedan 2027-01-01 20:23. S2 är gjord till hälften: bilder är ritade utan grafikkort, ingen har sett den i spelet och farten är inte mätt. **Kvar att bygga: S4, resten av varvet.** Den bygger på muren från M14 och trapporna från M15.

# Uppe på stadsmuren

Rasmus 2027-01-01: "15 uppe på stadsmuren är kul, lägg med det till features/-mappen och lägg in i TODO.md som grej man kan påbörja."

Förslaget hen sa ja till: en trappa öppnas, och man kan gå på muren från port till port med taken på ena sidan och fälten på den andra. Där går också en vakt som
gärna pratar.

## Så blev det

* **Vägen går från Stone Gate till tornet vid Harne Gate,** 870 meter, genom sju torn. Man kommer upp och ner vid Stone Gate (`wall_stone_gate`) och vid sovarens trappa
  (`wall_sleeper`), som står på norra muren och inte vid Harne Gate. Den sista biten, från hörnet och västerut, är därför en återvändsgränd: man går ut till porten och vänder.
  En trappa där kräver en ny trappform och en ny bakning av gångnätet, så den är inte byggd.
* **Spjutspetsarna syns inte uppifrån.** Golvet skjuter ut över stället i mönstringens mur där de sitter. De syns från gatan. Rohese letar efter dem, så spelaren kan tala om för
  henne var de är.
* **Grinden vid trappans fot** står öppen 07:00 till 21:00. Efter det ber man vakten om att få gå upp (O), och inifrån öppnas den av sig själv för den som kommer ner.
* **Rohese Bram** går hela vägen fram och tillbaka och vänder i ändarna på halvtimmen. Hon går ner för att äta och sova, och när lagen vill ha någon. När det regnar står hon under
  taket i hörnet. Pratar man med henne går hon med så länge man går.
* **En vanlig dag** går hon upp vid sovarens trappa på morgonen, är vid Harne Gate omkring halv tio, går ner och äter vid tolv, är uppe igen strax före tre och går hem vid nio. Så gick
  det i båda städerna i `cathedral-headless` med hela rollistan.
* **I staden som klättrar är trätrappan ett steg kortare** än i den platta, så överst går hon på en egen lutning (`slopes` i `src/city/wall_walk.rs`) och genom öppningen mitt emellan
  de båda städernas (`scripts/wall/wall_nodes.py`).
* **Det man ser uppifrån** är rättat på två ställen: de flesta gluggarna mellan tinnarna är öppna där man kan gå (förut var var tredje igenmurad), och åkrarna fortsätter runt det
  nordöstra hörnet, där marken var en grå yta (`src/city/rye/land.rs`).
* **Framför trappan på norra muren** ligger en vedtrave. Man går runt den från gatan.
* **Vem som hör vem:** mer än åtta meter upp eller ner når bara den som ropar.
* **Sparningar från 59 går inte att ladda,** och inte från 60 heller, för rummen har andra nummer (`CHECKPOINT_VERSION` 9).

| Del | Fil |
|---|---|
| Golvet, räcket, trapporna och tornens rum | `scripts/wall/wall_walk.py` till `assets/places/wall_walk.bin`, måtten i `wall_way.py` |
| Det som stoppar en kropp där uppe, och lutningen i staden som klättrar | `src/city/wall_walk.rs` |
| Var det regnar och blåser | `src/city/wall_walk/rain.rs`, `src/weather/cover.rs`, `src/soundscape.rs` |
| Grindarna vid trapporna | `src/city/gates/stairs.rs` |
| Vakten: vägen, sällskapet, regnet | `crates/cathedral-sim/src/round/wall_guard.rs`, raden `p00a4` i `assets/world/rounds.json` |
| Vem som hör vem, och var man är där uppe | `crates/cathedral-sim/src/wall_top.rs` |
| Hennes väg, som rummen har sina | `scripts/wall/wall_nodes.py`, skriver sist i `assets/world/rooms.json` |
| Vad man ser därifrån, till språkmodellen | `assets/prompts/strings.toml`, `from_the_wall` |

Gångnätet är inte bakat om.

## Så spelar man det

1. Vid murens fot, nära Stone Gate, går en av trappgångarna som redan syns där att gå uppför. Man kommer upp 14 meter över gatan.
2. Man går på murkrönet. På ena sidan ligger stadens tak, rökarna och katedralen, på andra sidan rågen, vägen och kvarnen.
3. Tornen går man rakt igenom: en låg dörr in, ett mörkt rum med glugg, en dörr ut. Det är där utsikten byts.
4. Uppe går en vakt fram och tillbaka. Man kan gå bredvid hen och prata. Hen vet vad som syns därifrån: vilken väg som kommer in, vems skorsten som ryker, var
   stenen är lagad.
5. I andra änden kommer man ner vid nästa port. På natten ser man vilka fönster som lyser, och vem som går med lykta på gatan.

Ingen uppgift och inget att samla. Det är en promenad med utsikt och sällskap.

## Vad som finns i dag

| Finns | Var |
|---|---|
| Muren, 3 km lång, 14 m hög och 3,2 m tjock, med en gång ovanpå som är 4,7 m bred. Gångens golv ligger på 14,24 m | `src/city/mod.rs`, `build_fortifications` |
| Ett bröstvärn mot landet, som bara är form. Det stoppar ingen, för i dag kommer bara den som flyger dit | `scripts/wall`, `assets/places/wall.bin` |
| Hindret under gången är ett enda block per bit, 14,5 m högt. Man kan alltså redan stå där uppe | samma ställe, `add_box` |
| 24 torn, 12 m i fyrkant och 18 till 23 m höga, som står mitt i gången och stoppar den helt | `build_fortifications` |
| Fem portar, där muren slutar i en gavel | `WALL_OPENINGS` |
| Fem trappor vid murens fot, bara form: tre i norr och öster, två i söder och väster | `wall_stone_gate`, `wall_muster`, `wall_sleeper`, `wall_watch`, `wall_stair` |
| Taket över gången i nordöstra hörnet, med skyddsgångarna av trä staplade under | M14, plats 2 |
| Gångnätet för folk, där murkrönet är uteslutet med flit: "standable, but there is no stair up to it" | `features/implemented/movement/02_navigation.md` §6 |

Det är alltså trappan, tornen, kanterna och vakten som är arbetet, inte muren.

## Det som är valt

**Första sträckan är Stone Gate till Harne Gate,** ungefär 870 meter: förbi mönstringens mur, runt det nordöstra hörnet med taket, och västerut till porten. Tre av de
fem trapporna står redan längs den. Det tar knappt två minuter att gå, och man möter det mesta av det som M14 har lagt på muren. Resten av varvet är ett steg för sig.

**En trappa i var ände.** `wall_stone_gate` och `wall_sleeper` blir riktiga att gå i. Trappan vid mönstringens mur stannar som den är, med ett rep för: den är milisens.
Stegen har samma mått som stadens andra trappor, så att spelaren går upp utan att hoppa.

**Tornen får en gång rakt igenom,** som Reed Postern fick i 58: två låga dörrhål och ett rum med glugg mot landet. Hindret runt tornet delas på samma sätt. Av de
omkring åtta tornen på sträckan (de står ungefär 115 m isär) räcker två olika rum.

**Man kan inte ramla ner av misstag, men man kan hoppa.** Mot landet stoppar bröstvärnet i brösthöjd. Mot staden finns ett räcke av trä, 90 cm, med luckor vid
trapporna. Den som hoppar över det faller som överallt annars i spelet.

**Det är öppet så länge portarna är det,** sju till nio. Klockan nio stänger vakten grinden vid trappans fot. Den som är uppe då blir inte instängd: från insidan går
grinden alltid att öppna. Den som vill upp på natten får be vakten, precis som vid portarna.

**Vakten är någon som redan finns.** Ingen ny person. Förslaget är Rohese Bram (`p00a4`), murkaptenen, som har målet att hitta tre försvunna spjutspetsar. De
sitter i mönstringens mur, för högt för att nå från gatan, men uppifrån syns de. De fyra murvakterna har redan varsin port. Hon har ingen egen rad i
`assets/world/rounds.json` i dag och får en. Före bygget: läs hennes kort i `lore/characters`, och välj någon annan om det krockar.

**Vakten går på en egen väg, inte i gångnätet.** Det nätet är stadens golv, och muren ligger rakt över gatorna. Simuleringen är platt: två som står i samma punkt på
kartan men på olika höjd räknas som nära varandra. Därför behöver muren en regel för vem som hör vem, se fallgroparna.

**Båda städerna.** Muren är likadan i dem. Gatan vid trappans fot är det inte, så trapporna prövas i båda.

## Fallgropar

| Läge | Vad som ska hända |
|---|---|
| Spelaren står på muren rakt över någon på gatan | De hör inte varandra, utom vid rop. Den som tänker i staden räknar spelaren som borta, så att ingen på gatan svarar någon som är 14 meter upp |
| Vakten är uppe när något annat vill ha hen: gripande, mat, möte, natt | Hen går ner för trappan på riktigt. Inget ärende flyttar någon genom muren |
| Staden sedd uppifrån | Husens enkla former är gjorda för att ses från gatan. Gå sträckan i bilder och lista vad som ser fel ut: tak som saknar baksida, rökar, gator som slutar i luften |
| Landet utanför | Rågen, vägen och kvarnen finns. Det som saknas ska hellre döljas av dis och krön än byggas |
| Ljudet | Platsernas ljud är gjorda för gatan. Uppe ska vinden vara starkare och gatan svagare |
| Dimma och regn | Taket i hörnet och tornens rum är de enda platserna där det inte regnar |
| Sparning och laddning uppe på muren | Man vaknar där man stod, inte på gatan under |
| Gripen av lagen uppe på muren | Den som för en i väg går ner för trappan |

## Steg

| Steg | Vad | Klart när |
|---|---|---|
| S1 ✓ | Upp och fram: två trappor att gå i, räcket, bröstvärnets hinder, tornens gångar, grinden vid foten | Spelaren går från Stone Gate till Harne Gate och ner igen i båda städerna, utan att flyga |
| S2 | Det man ser: bilder i dagsljus, skymning och natt från tio punkter, och rättning av det som ser fel ut uppifrån | En granskare har dömt bilderna, och fartmätningen håller gränsen |
| S3 ✓ | Vakten: vägen däruppe, hens dag, vem som hör vem, och vad hen ser därifrån i prompten | Man kan gå bredvid hen från ena änden till den andra och prata |
| S4 | Resten av varvet: Harne Gate till Reed Postern, floden, Wool Gate och tillbaka till Stone Gate | Hela muren går att gå, utom över portarna, där man går ner och upp |

**Storlek:** medel. S1 är störst, för tornen. S3 rör simuleringen och ska inte köras samtidigt som andra ändringar i `round.rs`.

**Att läsa först:** `features/implemented/vertikalitet/M14_stadsmuren.md`, `features/implemented/vertikalitet/M15_vid_murens_fot.md`, `features/implemented/reed_postern.md` (så gjordes en gång
genom ett torn), `scripts/wall/wall_plan.py` (facken och tornen), och `crates/cathedral-sim/AGENTS.md`.

## Inte i den här

Att slåss eller skjuta från muren, att larma med horn, att andra än vakten går där uppe, och bron över portarna.

## Att se och mäta på datorn

Till den gemensamma natten för 61. Ögonhöjd på gången är `tp x 15.15 z`, i båda städerna.

| Nr | Vad | Skript efter starten | Frågan |
|---|---|---|---|
| 1 | Upp för trappan till fots | `tp 348.2 0.91 46.5 3; key Quote; hold KeyW 4; shot uppe` | Kommer man upp utan att fastna? |
| 2 | Längs muren mot katedralen | `tp 351.7 15.15 55 30 -8; shot langs_muren` | Håller bilden, och ser staden hel ut uppifrån? |
| 3 | Genom ett torn | `tp 349 15.15 -5.5 0; key Quote; hold KeyW 1.5; shot i_tornet` | Är det mörkt men går att se i? |
| 4 | Under taket i hörnet, i regn | `weather rain 0.7; tp 283 15.15 -463.2 78; sleep 6; shot taket` | Torrt under taket, regn utanför? |
| 5 | Kvällen över taken | 20:30 och 22:00: `tp 340 15.15 -170 78 -9; shot kvall` | Syns fönstren och lyktorna? |
| 6 | Vakten | `frame p00a4 4; shot vakten` klockan 10 | Går hon på golvet, inte i det? |

Mätningen: `CATHEDRAL_PERF=1`, femton sekunder på 2, 4 och 5 och på gatan under 2, mot bygge 59 på samma ställen. Gränsen är 0,2 ms.
