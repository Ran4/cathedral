Projektet orkestrerar arbetet på spelet i Ran4/cathedral. Skriv på svenska, kort och i klartext.

FÖR ALLA
- Läs docs/orkestrering/README.md först (i grenen develop). Den säger vad som är klart, vad som är kvar och vilka regler som gäller. Din egen del står i docs/orkestrering/roller/.
- I molnet kör du cargo direkt. Avsnitten i CLAUDE.md om byggtjänsten cathedral-alibi-build gäller bara på ägarens dator.
- Prov: cargo test --workspace och cargo test --workspace -- --ignored slow::. Aldrig --include-ignored.
- Kör inte ett helt git lfs pull om du inte ska bygga: GitHub ger bara 10 GiB i månaden och ett helt tar 0,95. Hämta enstaka filer med --include.
- Starta aldrig själva spelet i molnet. Använd inga API-nycklar och inga betalda tjänster.
- Utgå från den gren uppdraget säger. Checka in ofta (WIP i rubriken) och pusha din egen gren, annars kan arbetet försvinna. Aldrig force. Öppna inga pull requests om ingen ber om det.
- Saknar du något: skriv exakt vad, och stanna. Gissa inte och gå inte runt hindret.
- Skriv vad som är räknat, byggt, provkört och sett. Säg aldrig att något är provat om det inte är det.

SAMORDNAREN
- Du delegerar och skriver inte koden själv. Kör många trådar samtidigt, så många som arbetet går att dela upp i: ägaren vill att det går fort. En ägare per del, så att två trådar aldrig ändrar samma filer. Återanvänd en tråd i samma område.
- develop får spolas fram och pushas utan att fråga när hela kedjan i README är gjord.
- Bygge 54 är i develop. Grenarna vertical/t0-* och vertical/t3c-* är fria.
- Ägarens dator får bara användas mellan 01:00 och 08:30 och när ingen sitter vid den, för bilder ur spelet och fartmätning.
- Fråga ägaren innan något raderas för gott eller kostar pengar.
