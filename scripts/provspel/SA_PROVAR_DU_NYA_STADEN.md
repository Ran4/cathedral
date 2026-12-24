# Så provar du den nya staden

Vilken version det är, och när den lades in, står på första raden i terminalen när du startar.

## Starta

```sh
bash /home/ran/tmp/cathedralbevy/provspel/spela.sh
```

Den platta staden med samma program, för jämförelse:

```sh
bash /home/ran/tmp/cathedralbevy/provspel/spela.sh platt
```

Det är det vanliga spelet med ljud, mikrofon, röster och riktiga svar, så det kostar som vanligt. Inget behöver byggas. Avsluta med Ctrl+C i terminalen, eller stäng fönstret som du brukar, men **vänta omkring 15 sekunder efter att staden syns**. Stänger du direkt kan grafikdrivrutinen krascha och ge ett felmeddelande.

**Dina egna sparningar, loggar och inställningar ändras inte.** Provspelet har egna i `/home/ran/tmp/cathedralbevy/provspel/arbete`. Inställningarna är en kopia av dina, med den nya staden vald. Nycklarna läser spelet ur din vanliga fil, och de kopieras aldrig.

## Ditt vanliga spel

**Ditt vanliga spel öppnar också den nya staden**, från och med den här versionen. Den platta startar du så här, i `/home/ran/src/rust/cathedralbevy`:

```sh
CATHEDRAL_CITY=level cargo run --release
```

Vill du alltid ha den platta, skriv `city: "level",` på en egen rad i din `config.ron`, direkt under den första raden, som bara är en parentes.

**Dina gamla sparningar finns kvar, men de hör till den platta staden.** Därför hittar F9 och Esc-menyn dem inte i den nya. Spelet säger då hur du startar den stad där de ligger.

## Åtta ställen, i ordning

Staden börjar klockan 07:00. Tryck **T** en gång för tio gånger fortare tid, och två gånger till för vanlig fart igen.

| | Ställe | Titta på | På kartan, från vänster och uppifrån |
|---|---|---|---|
| 1 | **Katedralplanen**, 30 m upp. Här börjar du, med kyrkan framför dig | kyrkan, och gå in. Den är helt ny, både utanpå och inuti. Gå sedan till räcket åt andra hållet och se ut över taken | 28 %, 50 % |
| 2 | **Trapporna ner mot Wickmarket**, rakt bakom dig när du börjar | den övre i ljus sten, den nedre mellan höga murar | 24 %, 50 % |
| 3 | **Wickmarket**, 14 m | vänd dig om och se upp mot katedralen. Det är stadens bästa vy | 15 %, 48 % |
| 4 | **Seraph**, 20 m, till vänster om trapporna på väg ner | statyn på sin egen bastion | 21 %, 60 % |
| 5 | **Three-Curb**, 22 m, till höger om trapporna på väg ner | brunnarna, och trapporna upp och ner i kvarteret | 30 %, 38 % |
| 6 | **The Tallage**, 13 m, längre bort åt samma håll | torget med pantbanken och lyften | 36 %, 21 % |
| 7 | **River Gate**, under 1 m | stadens lägsta punkt vid floden. Se dig om uppåt | 55 %, 2 % |
| 8 | **South Service**, på vägen upp igen | höga murar med räcke. Bäst runt klockan 15, då ligger de i sol | 42 %, 35 % |

**Snabbaste vägen dit:** tryck **B** och sedan **M**, och klicka på kartan. Då hamnar du där, på marken. Klickar du nära en känd plats hamnar du på den. Tryck **B** igen för att ta bort hjälprutorna.

## Tangenter

| Tangent | Gör |
|---|---|
| **W A S D**, mus | gå och se dig om |
| **Skift** / **mellanslag** | spring / hoppa |
| **Ä** (till höger om Ö) | flyg av och på. Mellanslag stiger, Ctrl sjunker |
| **M** | karta. I den nya staden är trapporna guld, ljusast där de är högst, och murarna vita |
| **T** | tidens fart: 1, 10 och 60 gånger |
| **Enter** / **V** | skriv / mikrofon av och på |
| **F5** | skärmbild, hamnar i `arbete/logs/latest_session/screenshots` |
| **F6** / **F9** | spara / ladda. Varje stad har egna sparningar. Murar och gator är låsta nu, så de ska gälla i nästa version också. Går en inte att ladda säger spelet varför |
| **Esc** | inställningar |

## Det som inte är klart

- **Folk har fått nya huvuden, men kropparna är de gamla.** Några av de yngsta har en brun ring runt halsen.
- **Kyrkan har småfel kvar på nära håll:** rutiga stenblock i valven, och figurerna vid huvudporten saknar ansikten.
- **Den korta sidotrappan nära toppen av den övre stora trappan** ser lite vriden ut nerifrån. De översta stegen lutar åt sidan för att möta den stora trappan.
- **I pantbankens trappa ner mot gården slår man huvudet i taket**, så det går ryckigt. Så är det i den platta staden också.
- **Programmet är ett provbygge**, så det kan gå lite segare än ditt vanliga.

**Sådant vi gärna vill veta:** om du fastnar någonstans, om någon svävar eller sjunker, om någon går genom en mur, och om trapporna känns bra att gå i. En skärmbild med F5 och ungefär var du stod räcker.
