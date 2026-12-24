Status: 2026-12-24 · Formen är ritad i Blender i båda städerna på `vertical/t10-drapers` och väntar på klartecken. Ingen Rustkod är skriven. Kartläggningen från 2026-12-19 finns kvar i incheckningen `30b22b0`.

# M8A · Draper's Reach, tyghallarna mellan Wickmarket och Coswalds gård

Facit är `lore/inspiration_images/places/the_drapers_reach/the_drapers_reach_001.png`: en lång öppen timmerhall
med takstolar man ser underifrån, gatan öppen till vänster, hängande tyger i ockra, krapp och vejde till höger,
rullar i travar, den fasta järnalnen på sin bänk och våta hällar. Loren står i
`lore/places/02_canonical_gazetteer.md` under The Draper's Reach.

## Specen från 2026-12-19 mot dagens kod

**Gäller:** husens mått, dörrarna, vägtavlan på hall 4, saxskylten på hall 2, handeln vid nod 539 och att två korta
öppna gårdar bryter av taken. Vagnarna går tätt förbi hall 1.

**Överspelat:** valet mellan förslag A och B. Det som byggs är en blandning: hallen ligger till hälften innanför
husets gamla vägg och till hälften utanför. Bildmappen under `/tmp` är borta. Kamerorna D01–D19 visar den gamla gatan.

**Nytt sedan dess:** den klättrande staden. Marken framför hallarna ligger mellan 0,3 m under och 0,9 m över husens
egen höjd, som står i `src/city/foundations/houses.tsv`.

## Vad som byggs

Mått i varje halls eget system: s längs framsidan från hörnet närmast Wickmarket, d ut från dagens vägg.

| Hall | Vad | Från d till d | Dragbjälkens höjd |
|---|---|---|---|
| 1 | Takstolshall med öppen gavel mot Wickmarket. Stolparna står i den gamla vägglinjen, för Bredes vagn går 1,1 m utanför | −6,4 till 0 | 3,85 m |
| 2 | Det slutna ullagret. Två låga arkader, och mellan dem en stenvägg med dörren och saxen | −5,0 till 0 | tak på 3,0 m |
| 3 | Takstolshall med järnalnen. Den slutar i gården där vagnarna står | −3,0 till 3,4 | 4,1 m |
| 4 | Två låga arkader, och mellan dem väggen med vägtavlan | −5,0 till 0 | tak på 3,0 m |
| 5 | Den bredaste takstolshallen, under torkloftets spjälor | −3,0 till 4,6 | 4,1 m |
| 6 | Takstolshall i linje med hall 5, så att man ser 50 m. Trappa mot loftet, och en bro över gränden till hall 5 | −4,4 till 2,4 | 4,4 m |

* **Husen bakom** får dras in till hallens inre vägg och ritas om med egna väggar, tak, kupor och fönster. Plan, nock och
  dörrar är som förut.
* **Spår efter Hammering:** inget tak är lagat med samma tegel som grannens, enstaka nya bindbjälkar med kraftiga stag,
  och några fack står tomma med luckan nere.
* **Höjden:** det som står på marken följer gatan i den klättrande staden, och det som sitter i huset följer huset. Hur
  mycket varje hörn lyfts räknas i `scripts/drapers` och följer med i filen.

## Vad som är fryst

* Näten, noderna, dörrarna, ståplatserna och vagnvägarna. 34 ståplatser hamnar under tak. Bara spelaren kommer in
  innanför de gamla vägglinjerna (`src/city/carved.rs`).
* Allt fast under 2,5 m har kollision och står fritt från gånglinjer, vagnar, ståplatser och de boendes egna vägar till och
  från sina platser. Räknat i båda städerna med dagens form: inget står i vägen.
* Högst 0,2 ms mer per bildruta. Formen har i dag 270 000 trianglar i sex hus. Smått försvinner på håll.

## Var allt finns

| Fil i `scripts/drapers` | Vad |
|---|---|
| `ground.py` | skriver markens höjder i den klättrande staden till `ground.npz`, som inte checkas in |
| `reach.py` | hallarnas lägen och mått |
| `tools.py` | tyg i längder, rullar, vikta stackar, balar, järnalnen, vagnar, spjälor, krokiga timmer |
| `gallery.py` | stolpar, takstolar, tak, golv och kantsten |
| `halls.py` | de sex hallarna |
| `form.py`, `pack.py` | sätter ihop och räknar, bakar skuggan |
| `paint.py` | kläde och rullarnas ändar. Ek, sten, puts, tegel och hällar är de andra platsernas |
| `look.py` | ritar platsen i sin gata i någon av städerna |

```sh
uv run scripts/drapers/ground.py
uv run --no-project --with numpy --with pillow python scripts/drapers/paint.py --png TEX
blender --background --threads 2 --python scripts/drapers/pack.py -- UTKAST.npz --draft
blender --background --threads 2 --python scripts/drapers/look.py -- BILDER lore street5 far --pack UTKAST.npz --tex TEX:ANDRA --city terraces
```

## Kvar

1. Klartecken på formen.
2. Beslut om loftet: ska man kunna gå upp? Loren vill ha en trappa i var ände, vägen genom torkloften och bron i norr.
3. `src/city/drapers.rs` med packfil, material, kollision och prov, rader i `carved.rs`, regnets tak och ljus på kvällen.
4. Bilder ur spelet i båda städerna, dag, kväll och regn, och fartmätning.
