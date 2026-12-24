Status: 2026-12-24 · Pågår på grenen `vertical/t9-figurer`, arbetskopia `~/tmp/cathedralbevy/vertikalitet/t9-figurer`.
F1, huvudena, finns i develop (`a8945d1`). F2, kroppen, är under arbete.

# Figurerna ska se ut som människor

Användaren 2026-12-23: "karaktärerna ser fula ut (gjordes med en gammal opusmodell typ, whatever de
är fula). Gör så de ser mycket snyggare ut, proper modellerade (kanske med blender?) t.ex. är huvuden
nu typ utdragna sfärer med påklistrade ansikten liksom."

I dag (`src/smart_actors/body.rs`): huvudet är en äggform med ett målat porträtt projicerat framifrån,
kroppen är stela delar i leder, och händerna är klossar.

## Vad som ska komma

- **F1 Huvudet** (klar 2026-12-24, så här blev den nedan): riktigt modellerat med näsa, ögonhålor, ögonlock, läppar, käke, öron och nacke. De 38
  porträtten i `assets/textures/npc` är bra och behålls, så att alla går att känna igen, men formen
  under dem följer varje ansikte. Hår, skägg och huvudbonader som egna former.
- **F2 Kroppen:** axlar, midja, knän och riktiga händer med fingrar. Kläder med fall, veck, skärp och
  fållar för varje klädslag. Barn, kvinnor, gamla och kraftiga ska ha egna proportioner.
- **F3 Folkmassan:** samma figurer på håll med färre trianglar, utan synliga hopp.
- **F4 Rörelsen:** mjuka leder i stället för delar som går isär, blinkningar och en mun som rör sig när
  någon talar.

## Krav

- Allt som figurerna redan kan ska fungera: gester, saker i händerna, haltande, sittande, blickar,
  fyllan, lyktor, bördor, barn på axlar, sorgkläder.
- Modellerna görs med skript i Blender som ligger i repot. Inget laddas ner. Binära filer i LFS.
- Inte långsammare än i dag med 1 000 extra invånare.
- Inga ändringar i simuleringen, och sparningar påverkas inte.

## Så är F1 gjord

- `scripts/figures/trace_portraits.py` mäter de 38 målningarna (ögon, näsa, mun, öron, hårfäste, käklinje) och skriver
  `measures.json`. `field.py` gör formen av måtten, `surface.py` nätet, `hats.py` de fyra huvudbonaderna och
  `paint.py` bilden runt huvudet. `build_heads.py` kör alltihop i Blender och skriver `assets/figures/heads.bin` och
  `assets/textures/npc/heads/head_XX.ktx2`. Målningarna `face_XX.png` är fortfarande källan.
- Varje huvud finns barhuvat och under hatt, i tre detaljnivåer (byts vid 10 och 32 m). Alla under hatt har samma
  skalle ovanför brynen, så att fyra hattar passar alla.
- Hår och skägg hör till huvudet. Hårfärgen är målningens egen och lottas inte längre.
- Ögonen är egna ytor. Filen har redan med hur lock och käke rör sig, men inget i spelet läser det förrän i F4.
- `src/smart_actors/body/heads.rs` läser filen och väljer detaljnivå.
- Farten med 1 000 extra invånare är densamma som före (median 10,8 mot 10,9 ms).
- Kvar att rätta: brun ring med strimmor på de yngstas halsar (24 med flera), en fläck vid Ilses mungipa, inmålade
  skuggor på kinder, porträtt 19 är för insjunket, och halsen är ett rakt rör i en vid krage (rättas i F2).
- Kroppen blir ett skinnat nät på dagens leder (F2 och F3). Antalet nät bromsar, inte posen.

## Plan för F2 och F3 (kroppen)

- **Ett skinnat nät per person** på dagens delar som leder (`BodyRig` är oförändrad: samma entiteter, vila och kedja).
  Därtill huvudet, hatten och två händer som egna stela nät. 4–5 nät per person i stället för 18–20.
- **Klädslag:** sju klasser gånger man och kvinna. Män i skärptuckad tunika till knäet eller låret, kvinnor i lång
  kjol till ankeln, förkläde för hantverk och arbete, uppkavlade ärmar som i dag, kåpa och krage för präst och
  notabel, trasig fåll för fattig. Förlaga: lore/inspiration_images/places (Wickmarket, Drapers' Reach).
- **En målad bild per klädslag** med veck, sömmar, slitage och smuts i neutral ton. Färgen på tyg, hosor och hud
  väljs per person med ett tal (`MeshTag`) i ett litet bildpunktsprogram, så att materialen blir 14 och inte 146.
- **Undantag som behåller stela delar:** de fyra mödrarna (armar, kjol), de åtta sittande (kjol), Cobb (träbenet),
  Tobin (ärmarna). De får en kropp utan just den delen, så att dagens byten av nät fungerar som förut.
- **Tre detaljnivåer** som huvudet. Fast låda för beskärningen, för den räknas annars om varje bildruta.
- Kroppens ytor hålls inom dagens mått där händerna vilar (bål 0,19 × 0,114, bälte 0,176 × 0,144), så att korslagda
  armar, käppen, korgen och väggvilan passar.
