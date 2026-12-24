# Så provar du den nya staden

Vilken version det är, och när den lades in, står på första raden i terminalen när du startar.

## Starta

```sh
bash /home/ran/tmp/cathedralbevy/provspel/spela.sh
```

Dagens stad med samma program, för jämförelse:

```sh
bash /home/ran/tmp/cathedralbevy/provspel/spela.sh platt
```

Det är det vanliga spelet med ljud, mikrofon, röster och riktiga svar, så det kostar som vanligt. Inget behöver byggas. Avsluta med Ctrl+C i terminalen, eller stäng fönstret som du brukar, men **vänta omkring 15 sekunder efter att staden syns**. Stänger du direkt kan grafikdrivrutinen krascha och ge ett felmeddelande.

**Dina egna sparningar, loggar och inställningar ändras inte.** Provspelet har egna i `/home/ran/tmp/cathedralbevy/provspel/arbete`. Inställningarna är en kopia av dina, med den nya staden vald. Nycklarna läser spelet ur din vanliga fil, och de kopieras aldrig.

## Åtta ställen, i ordning

Staden börjar klockan 07:00. Tryck **T** en gång för tio gånger fortare tid, och två gånger till för vanlig fart igen.

| | Ställe | Titta på | På kartan, från vänster och uppifrån |
|---|---|---|---|
| 1 | **Katedralplanen**, 30 m upp. Här börjar du | vänd dig om och se kyrkan, som är helt ny utifrån. Gå sedan fram till räcket åt andra hållet och se ut över taken | 28 %, 50 % |
| 2 | **Trapporna ner mot Wickmarket**, rakt fram | den övre i ljus sten, den nedre mellan höga murar | 24 %, 50 % |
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
| **M** | karta |
| **T** | tidens fart: 1, 10 och 60 gånger |
| **Enter** / **V** | skriv / mikrofon av och på |
| **F5** | skärmbild, hamnar i `arbete/logs/latest_session/screenshots` |
| **F6** / **F9** | spara / ladda. Den nya staden har egna sparningar, och de kan sluta gälla när en ny version läggs in (se nedan) |
| **Esc** | inställningar |

## Det som inte är klart

- **Sparningar i den nya staden kan sluta gälla när nästa version läggs in**, för de slutar fungera varje gång murar eller gator ändras. Spelet säger till om en sparning inte går att ladda. I dagens stad fungerar de som vanligt.
- **Kyrkan är inte klar inuti.** Golvet är blått, fönstren enfärgade och taket svart.
- **Mark i djup skugga är nästan svart**, också mitt på dagen.
- **Kartan visar varken trappor eller murar.** Den är densamma för båda städerna.
- **Den korta sidotrappan nära toppen av den övre stora trappan** ser lite vriden ut nerifrån. De översta stegen lutar åt sidan för att möta den stora trappan.
- **I pantbankens trappa ner mot gården slår man huvudet i taket**, så det går ryckigt. Så är det i dagens stad också.
- **Programmet är ett provbygge**, så det kan gå lite segare än ditt vanliga.

**Sådant vi gärna vill veta:** om du fastnar någonstans, om någon svävar eller sjunker, om någon går genom en mur, och om trapporna känns bra att gå i. En skärmbild med F5 och ungefär var du stod räcker.
