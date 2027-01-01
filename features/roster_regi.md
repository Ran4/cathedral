Status: byggt 2027-01-01 ovanpå bygge 58, på grenen `claude/project-thread-tt63py`. Ljudproven är gjorda och mätta, men ingen har
lyssnat på dem, och regin är inte hörd i spelet.

# Rösterna får regi

Invånarna talar med olika röster sedan 2026-12-30 (`features/implemented/elevenlabs_roster/`), men alltid i samma ton. ElevenLabs v4
Turbo tar regi i hakparentes före texten: `[whispering] Not here.`

Rasmus 2027-01-01: "De skulle kunna viska på natten, låta trötta sent på kvällen eller ropa på torget." "Absolut gör det också. jag
orkar inte lyssna nu, kör på bara!"

## Så fungerar det

- `say` får ett valfritt `how`: `"whispering"`, `"tired"` eller `"shouting"` (`crates/cathedral-sim/src/delivery.rs`). Språkmodellen
  väljer själv, och prompten säger när: viska en hemlighet eller när gatan sover, låt trött sent på kvällen, ropa över torget.
- Bara de tre orden räknas. Skriver modellen något annat sägs repliken som vanligt, för en replik ska inte gå förlorad för det.
- Molnrösten får ordet i hakparentes före texten (`directed` i `tts_elevenlabs.rs`). Texten på skärmen, det folk minns och de lokala
  rösterna är desamma med regi som utan.
- Prompten nämner `how` bara när molnrösten är vald. Med lokala röster, utan röster och i `cathedral-headless` är den oförändrad.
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

Ordet i hakparentesen läses inte upp, att döma av längden. Första ljudet kom 15 till 17 ms senare. 176 tecken gick åt.

**Kontot är nästan tomt:** 120 948 av 121 001 krediter var använda före provet, och det fylls på 2027-01-24. Till dess är
molnrösterna i spelet i praktiken tysta.

## Kvar

1. Lyssna på filerna, och sedan i spelet: viskar, tröttnar och ropar de lagom ofta? Språkmodellen har inte provkörts med den nya
   prompten, så det är okänt hur ofta den använder `how`.
2. Den som viskar hörs lika långt som alla andra i simuleringen, 20 m. Prompten säger därför att andra i närheten kan uppfatta det. Ska en
   viskning nå kortare är det en egen ändring.
