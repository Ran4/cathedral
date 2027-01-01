Status: 2027-01-01 · Byggt på grenen `claude/project-thread-mfkwja`, ovanpå `claude/project-thread-yx52bf` (fler spelmän) och bygge 59. Rasmus har
valt ljudet. Det är inte hört i spelet än.

# Fiolen ska låta som en fiol

Rasmus 2027-01-01 om videon av den dåliga fiolspelaren: "konceptet och så är bra, men tonen låter inte alls realistisk." Ljudet var räknat fram,
tolv deltoner och ett brus. Hen fick höra fyra: det gamla, en riktig nybörjare, en van violinist och stråk från ElevenLabs. Hen valde det fjärde.

## Den dåliga fiolspelaren

- Fem färdiga ljud, ett per version, och två katter och en applåd. De ligger i `assets/sounds/fiddler/`, där det också står hur de är gjorda.
  Det är precis de ljud som Rasmus hörde, bara packade som MP3.
- Noterna, dagarna och misstagen är de som förut: för högt dag 2, för lågt dag 4, sex takter dag 6, sur sista ton dag 8 och rent dag 10.
  Katten har nu två läten, ett för varje misslyckat språng.
- Styrkan är satt så att fiolen är lika stark i gränden som förut, mätt i LUFS på lyssningsplatsen i provet. Hur långt den hörs, platserna och klockslagen är orörda.

## Bandets fiol på The Hungry Ox

`crates/cathedral-music/src/synth/strokes.rs` sätter ihop en van violinists inspelade stråk efter noterna. En ton tar det stråk som ligger närmast
i höjd, spolar det till rätt ton och släpper där noten slutar. Samma ton två gånger tar två olika stråk, en bunden ton börjar mitt i ett stråk, och
en ton som är längre än stråket går runt i dess mitt. Källan och villkoren står i `crates/cathedral-music/assets/SOURCES.md`. En annan fiol är en ny
lista i `scripts/music/strokes.py`: ton, inspelning, start och slut i sekunder.

## Kvar

- Höra det i spelet, i gränden och på The Hungry Ox.
