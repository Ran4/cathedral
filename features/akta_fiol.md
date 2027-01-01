Status: 2027-01-01 · Byggt på grenen `claude/project-thread-mfkwja`, ovanpå `claude/project-thread-yx52bf` (fler spelmän) och bygge 59. Rasmus har
inte valt ljud än, och det är inte hört i spelet.

# Fiolen ska låta som en fiol

Rasmus 2027-01-01 om videon av den dåliga fiolspelaren: "konceptet och så är bra, men tonen låter inte alls realistisk." Ljudet var räknat fram,
tolv deltoner och ett brus. Nu är varje ton ett stråk som någon har spelat in, och koden sätter ihop dem efter samma noter som förut.

## Så fungerar det

- `crates/cathedral-music/src/synth/strokes.rs` har två fioler: en **nybörjares** på en kvartsfiol (den dåliga fiolspelaren) och en **van
  violinists** (bandets fiol). Varifrån de kommer och vad man får göra med dem står i `crates/cathedral-music/assets/SOURCES.md`.
- En ton tar det stråk som ligger närmast i höjd, spolar det till rätt ton och släpper där noten slutar. Samma ton två gånger tar två olika stråk.
  En bunden ton börjar mitt i ett stråk, utan ansats. En ton som är längre än stråket går runt i dess mitt.
- **Den dåliga spelningen är kvar.** Dag, fel och omtagning är de som stod i `recording.rs`. Hur osäker hen är bestämmer hur mycket av nybörjarens
  egen falskhet som blir kvar, hur mycket armen skakar och hur ojämn takten är. De två misslyckade sprången (dag 2 för högt, dag 4 för lågt) är
  nybörjarens egna misstag ur samma inspelning.
- Katten, applåderna, platsen, styrkan och klockslagen är orörda.
- Att räkna fram ett försök tar lika lång tid som förut, omkring 20 ms en gång per version.

## Byta ljud

En annan fiol är en ny lista i `scripts/music/strokes.py`: ton, inspelning, start och slut i sekunder. Skriptet hämtar, stämmer av och packar.

## Kvar

- Rasmus väljer: nybörjaren, den vana fiolen eller stråk från ElevenLabs (`/mnt/project-files/fiolspelaren/prov-riktiga-strak/fyra-ljud.mp3`).
- Höra det i spelet, i gränden och på The Hungry Ox.
