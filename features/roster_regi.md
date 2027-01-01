Status: byggt 2027-01-01 ovanpå bygge 58, på grenen `claude/project-thread-tt63py`. Ljudproven är gjorda och mätta, men ingen har
lyssnat på dem, och regin är inte hörd i spelet.

# Rösterna får regi

Invånarna talar med olika röster sedan 2026-12-30 (`features/implemented/elevenlabs_roster/`), men alltid i samma ton. ElevenLabs v4
Turbo tar regi i hakparentes före texten: `[whispering] Not here.`

Rasmus 2027-01-01: "De skulle kunna viska på natten, låta trötta sent på kvällen eller ropa på torget." "Absolut gör det också. jag
orkar inte lyssna nu, kör på bara!"

## Så fungerar det

- `say` får ett valfritt `how`: `"whispering"`, `"tired"` eller `"shouting"` (`crates/cathedral-sim/src/delivery.rs`). Språkmodellen
  väljer själv, och prompten säger när: viska i djupa natten och om hemligheter, låt trött sent efter en lång dag, ropa över torget, vid
  fara och till den som inte hör.
- Bara de tre orden räknas. Skriver modellen något annat sägs repliken som vanligt, för en replik ska inte gå förlorad för det.
- Molnrösten får ordet i hakparentes före texten (`directed` i `tts_elevenlabs.rs`). Texten på skärmen, det folk minns och de lokala
  rösterna är desamma med regi som utan.
- Prompten nämner `how` bara när molnrösten är vald. Med lokala röster, utan röster och i `cathedral-headless` är den oförändrad.
- `cathedral-headless --voice-directions -v` visar prompten med `how` och vad modellen svarar, utan ljud.
- I `logs.jsonl` (källa `tts`) slutar raden om repliken med ordet: `…, 35 characters, whispering`.

**Spaken:** `config.ron: smart_actors.voice_directions: false`, eller `CATHEDRAL_NO_VOICE_DIRECTIONS=1` för en körning. Då är allt som före
ändringen, också prompten.

## Ljudproven, 2027-01-01

Samma replik utan och med regi, tre röster, ett försök var, med `features/roster_regi/ljudprov.py`. Filerna ligger i projektets mapp
`roster-regi/`. Skillnaderna är **mätta i ljudet, inte hörda**:

| Röst, replik | Regi | Till första ljudet | Styrka | Annat |
|---|---|---|---|---|
| `emmaline`, "Not here. They listen." | `whispering` | 115 → 130 ms | 9 dB svagare | ton i 11 % av ljudet mot 69 %: en riktig viskning |
| `sterling`, "Go home. I am done." | `tired` | 112 → 129 ms | 3 dB svagare | tonhöjd 130 → 99 Hz, en halv sekund längre |
| `poppy`, "Fresh bread! Fresh bread!" | `shouting` | 119 → 136 ms | 2 dB starkare | tonhöjd 356 → 414 Hz. Minst skillnad: hon ropade nästan redan utan |

Ordet i hakparentesen läses inte upp: en taligenkänning på maskinen (Whisper `base.en`) hör bara replikens ord, också i viskningen.
Första ljudet kom 15 till 17 ms senare. Proven tog 176 tecken och 40 krediter.

**Kontot är nästan tomt:** 120 948 av 121 001 krediter var använda före provet, 120 988 efter, och det fylls på 2027-01-24. Till dess är
molnrösterna i spelet i praktiken tysta.

## Språkmodellen, 2027-01-01

Den andra tråden körde scenerna i `features/roster_regi/scener.py` mot `gpt-6-luna`, 220 svar. Prompten skrevs om tre gånger efter hand, så
talen kommer ur olika omgångar. Utan betänketid, som svaren till spelaren går från bygge 59:

| Scen | Rätt `how` | Prövad på |
|---|---|---|
| mitt i natten, någon sover bakom dörren | 5 av 5 | näst sista prompten |
| en hemlighet, sent | 5 av 5 | prompten före den |
| "du ser trött ut", "på benen än?" | 10 av 10 | prompten före den |
| den som säger att den inte hör | 5 av 5 | näst sista prompten |
| eld på torget | 20 av 20 | sista prompten |
| vanliga frågor, dag och kväll | inget `how` i 10 av 10, som det ska | sista prompten |

Modellen skrev aldrig något annat ord, aldrig regin i texten, och alltid `how` före `text`. Alla scener är med samma person, Dunstan
Pike, och i första repliken. Ett långt samtal är inte prövat.

## Provat

Simuleringens och rösternas vardagsprov är gröna (1 817), och av spelets de som rör folket, rösterna och inställningarna (545). 18 av de
senare behöver gatornas filer, bilder eller ljud ur LFS och kunde inte köras i tråden. Resten av sviten är inte körd: det görs vid
hopslagningen av bygge 59. Spelet är inte startat.

## Kvar

1. Lyssna på filerna, och sedan i spelet: viskar, tröttnar och ropar de lagom ofta?
2. Den som viskar hörs lika långt som alla andra i simuleringen, 20 m. Prompten säger därför att andra i närheten kan uppfatta det. Ska en
   viskning nå kortare är det en egen ändring.
