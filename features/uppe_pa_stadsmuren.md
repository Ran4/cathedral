Status: 2027-01-01 · **Beslutad, inte påbörjad.** Rasmus valde den som något man kan påbörja. Den bygger på muren från M14 och trapporna från M15, som är inne i bygge 59.

# Uppe på stadsmuren

Rasmus 2027-01-01: "15 uppe på stadsmuren är kul, lägg med det till features/-mappen och lägg in i TODO.md som grej man kan påbörja."

Förslaget hen sa ja till: en trappa öppnas, och man kan gå på muren från port till port med taken på ena sidan och fälten på den andra. Där går också en vakt som
gärna pratar.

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
| S1 | Upp och fram: två trappor att gå i, räcket, bröstvärnets hinder, tornens gångar, grinden vid foten | Spelaren går från Stone Gate till Harne Gate och ner igen i båda städerna, utan att flyga |
| S2 | Det man ser: bilder i dagsljus, skymning och natt från tio punkter, och rättning av det som ser fel ut uppifrån | En granskare har dömt bilderna, och fartmätningen håller gränsen |
| S3 | Vakten: vägen däruppe, hens dag, vem som hör vem, och vad hen ser därifrån i prompten | Man kan gå bredvid hen från ena änden till den andra och prata |
| S4 | Resten av varvet: Harne Gate till Reed Postern, floden, Wool Gate och tillbaka till Stone Gate | Hela muren går att gå, utom över portarna, där man går ner och upp |

**Storlek:** medel. S1 är störst, för tornen. S3 rör simuleringen och ska inte köras samtidigt som andra ändringar i `round.rs`.

**Att läsa först:** `features/implemented/vertikalitet/M14_stadsmuren.md`, `features/vertikalitet/M15_vid_murens_fot.md`, `features/reed_postern.md` (så gjordes en gång
genom ett torn), `scripts/wall/wall_plan.py` (facken och tornen), och `crates/cathedral-sim/AGENTS.md`.

## Inte i den här

Att slåss eller skjuta från muren, att larma med horn, att andra än vakten går där uppe, och bron över portarna.
