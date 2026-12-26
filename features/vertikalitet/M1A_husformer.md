Status: Beslutad 2026-12-26 (943, orkestratorn) · del 1 pågår hos tally, del 2 hos bellstand · ersätter uppdragstexten från 2026-12-19

# M1A · Hus som bildar olika gaturum

Texten från 2026-12-19 skrevs före terrasserna och fronterna och bad först om en inventering av alla vanliga hus. Den behövs
inte längre: räkningen nedan säger var arbetet gör nytta.

**Räknat 2026-12-26.** Staden har 1 043 vanliga hus med fyra hörn. 178 av dem har en front, på tio gator. Alla 1 043 får sitt
tak ur samma funktion, `add_building_roof` i `src/city/mod.rs`: ett rakt sadeltak med en skorsten, ibland två.

## 1 · Fronter där folk går, närmast katedralen först

Samma verktyg och samma regler som på de andra gatorna, se [M5A](M5A_ostra_husrader.md).

| Ordning | Gata | Passager per dag | Hus utan front | Vad som syns |
|---|---|---:|---:|---|
| 1 | `fabric_south_cross`, längs Gradines östra sida | 119 | 16 | husen mitt emot katedralen: finare, med knoppar, spetsiga fönster och fanor |
| 2 | `fabric_way`, den övre delen vid katedralen | 80 | 11 | stenhuggarna och muraren. De första 55 metrarna från Stone Gate är [M10A](M10A_norra_portstrak.md) |
| 3 | The Cut, båda ändarna, den södra först | 51 | 21 | |

**De släta långsidorna** där en front slutar tas med: några bjälkar till, en stötta eller en vedtrave. The Cuts södra ände är först.

**Godkännande.** Förhandsbild av den första gatan till orkestratorn före koden. Därefter samma väg som de andra gatorna: räknade
regler, prov, bygge, bilder ur spelet i båda städerna, och högst 60 000 trianglar och 0,2 ms per gata.

## 2 · Taken

Från Gradine, Bellstand och de stora trapporna ser man ner på taken. Där ska de sluta se ut som klossar: kvistar med lucka på
magasinen, tvärgavlar och fönsterkvistar på handelshusen, avvalmade gavlar, nockar som svackar lite och skorstenar i grupp.

**Krav (bild, 945):** ingen nock högre än i dag, inget tak som sticker ut genom grannens, regnet slutar vid de nya ytorna, och
den enklare formen på håll (`src/city/afar.rs`) har samma siluett. Först ett prov med tio till femton hus som syns från Gradines
kant, med samma vy före och efter.

## Det som utgår

Indragna bottenvåningar och flyttade fasader, eftersom näten är frysta. Högre hus, efter användarens beslut.
