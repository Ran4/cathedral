Status: 2026-12-31 · Klar i develop: gästrummet (46), gästerna, som går in, sitter vid borden och lyses av rummets ljus (48), och händerna på bordet (49). Sedd i spelet i båda städerna. **Kvar: att någon hör sorlet i spelet.** Det når hela rummet sedan 2026-12-31, byggt ovanpå 56.

# M8B · The Hungry Ox, gästrummet

**I dag är krogen ett massivt hus.** 28 personer har den som arbetsplats, och alla står i gränden bakom den, från förmiddagen till 02:00. Vid dörren under oxen står två. Loren visar det omvända: ett lågt, rökigt rum med eld, långbord och folk, och kvällen blå i en öppen dörr.

**Vi öppnar rummet längst bak i huset**, där folket redan står. Väggen mot gränden blir tre öppna fack med elden bredvid. Ingen person, nod, dörr eller gånglinje flyttas. Spelaren kan gå in från tre håll.

Facit: `lore/inspiration_images/places/the_hungry_ox/the_hungry_ox_001.png`. Det tidigare, långa utkastet finns kvar på `vertical/m8b-oxhallen`.

## Rummet

Husets axlar: `u` längs framsidan från hörnet (−248,682; −351,675), `v` in i huset. Huset är 20 × 28 m och vridet 5°.

| Del | Var | Mått |
|---|---|---|
| Gästrummet | u 8,90–19,55, v 18,25–27,55 | 10,65 × 9,30 m, 3,10 till bräderna, 2,66 under bjälkarna |
| Dörr mot The Cut | sida 1, s 21,55–22,95 | 1,40 × 2,32. Den blå dörren i loren |
| Tre fack mot gränden | sida 2, u 11,50–13,10, 13,32–14,92 och 17,86–19,24 | 2,42 höga. Bertran står utanför det mittersta, och hans gryta fyller det. Man går genom de andra två |
| Eldstaden | sida 2, u 16,4 | öppning 1,90 × 1,72 |
| Gången från oxen | u 9,06–10,92, från dörren till rummet | 17,8 m lång, 1,86 bred, 2,56 hög |
| Taket över gränden | u 10,6–20,15, från väggen till magasinet | 2,9–3,0 m över marken. Slutar 2 cm före magasinets vägg och bärs av krogen |

Lorens bild är uppmätt som ett rum. Man står 4,3 m från väggen med dörren, elden sitter 3,3 m från samma vägg och bjälkarna ligger med två meters mellanrum. Rummet följer det.

## De två städerna

* **Platt:** allt på höjden 0. Trottoaren längs The Cut börjar 1,6 m utanför dörren och är 0,25 m hög.
* **Klättrande:** husets golv är 4,757. Gränden bakom ligger 0,6 m högre, så rummet ligger på +0,60. Då är de tre facken inom 8 cm från marken, dörren mot The Cut får ett steg på 0,17 (gränsen är 0,22), och gången får fyra steg på 0,15.
* Genom dörren mot The Cut syns i den klättrande staden gården och terrassmuren med ekräcket, i den platta gatan och husen mitt emot. The Cuts hällar börjar vid X −225,2 i båda städerna, och där slutar krogens. The Cut är torr. Inget vatten och inga båtar, fast bilden har det.

* Utanför dörren mot The Cut ligger ljusa, slitna hällar. De tar upp himlens ljus och ger den blå kvällen i dörren.

## Så kopplas det in

Förlagan är Gaunt, som redan har ett uthugget rum.

* `src/city/hungry_ox.rs` med mapp för proven. Formen kommer ur `scripts/hungry_ox/` och packas i `assets/places/`.
* `src/city/mod.rs`: modulen, `install`, `wall_up`, `cut` och `add_solids`. `cut` måste veta vilken stad det är, för hålen sitter 0,60 m olika högt.
* `src/city/carved.rs`: en rad, i samma incheckning som rummet, med lådan [−248,7; −353,5; −226,3; −323,7].
* `src/weather/cover.rs`: ett exakt tak över rummet, gången och gränden, och rummet i `is_in_deep_shade`. Inte i `is_indoors`, som gör även kvällen utanför dörren mörk.
* Två bottenfönster försvinner: sida 1 s 22,13 och sida 2 s 8,07.
* `navigation.json`, `collision_footprints.json`, `homes`, `areas`, `shelters`, `rooms` och `houses.tsv` rörs inte.

* `src/city/marks.rs`: kritmärket på krogen flyttar till väggen bakom elden, för dagens plats är nu en öppning.

## Ljus och kostnad

* **Ingen egen materialsort.** Allt inne ritas med stadens vanliga `StandardMaterial` utan ljusberäkning (`unlit`). Ljuset från elden, ljusen och dörrarna är uträknat i förväg och ligger i hörnens färg. Rummet självt behöver ingen lampa.
* **Folket inne har rummets ljus och inte himlens** (till 48, `src/smart_actors/body/firelight.rs`). Kameran har ett enda skuggljus för hela staden, och på kvällen är det blått. Den som är inne bär därför en kopia av sina vanliga material, samma sort med andra tal: 3 till 65 % av himlens ljus, efter hur nära dörrarna hen står, och ett svagt varmt sken från alla håll. Tre lampor utan skuggor, över långbordet, mot köket och vid elden, ger resten. De tänds och släcks med rummet, och rummets ytor påverkas inte. Styrkan är anpassad till ljuskällorna i `bake.py`. Katedralen dämpar i stället allt som kameran ser, men här skulle gatan i dörrarna bli svart. Spak för mätning: `CATHEDRAL_SKY_WITHIN=1`.
* Dagen och kvällen i dörrarna är ett tunt lager till, som läggs ovanpå (`AlphaMode::Add`) och får himlens färg. Katedralen gör likadant med ljuset från fönstren (`src/scene/nave/stains.rs`).
* Taket över gränden, lyktorna ute och hällarna får vanliga, belysta material. Fem riktiga ljus utan skuggkartor: tre lyktor i gränden, grytan och lyktan över dörren mot The Cut. De behövs för att folkets ansikten ska bli varma.
* Lågorna är genomskinliga band som slocknar mot kanten. De är samma som på Cinder Row (`src/city/fronts/works.rs`): 72 färdiga lågor per eld görs när staden byggs, och en eld inom 60 m som syns byter mellan dem 30 gånger i sekunden. Inget nät räknas om efter starten.
* Rummet ritas bara när en öppning syns, som `src/scene/glimpse.rs`: högst 60 m ut mot The Cut, 8 m framför oxen och 4 m bakom.

| | Platt | Klättrande |
|---|---|---|
| Trianglar inne | 71 264 | 71 189 |
| Hörn inne | 94 721 | 94 805 |
| Samma ytor igen, för dagsljuset | 17 680 trianglar | 17 725 |
| Ute | 1 144 trianglar | samma |
| Nät | 6 inne, 4 för dagen, 3 ute, 2 eldar | samma |
| Fil | 5,1 MB | 5,1 MB |

Gränsen är 72 000 trianglar och 100 000 hörn inne, bara taket över gränden i skuggkartorna (604 trianglar) och högst 0,2 ms. Som jämförelse: Ilvane 64 685, Gaunt 108 134, Wickmarket 211 291. Tiden är inte mätt.

## Prov

In och ut genom alla tre vägarna i båda städerna, aldrig genom en vägg. Golvet bär. Allt ritat under 2,5 m står i sin kropp. Gångvägarna i gränden och längs sida 1 är fria i båda näten. Torrt inne och under taket. Rummet döljs när ingen öppning syns. Trianglar och ljus inom gränserna.

## Vad som inte går, och vad som är osäkert

* Gästerna sitter vid borden sedan 48. Hur de kom in när näten bakades om står i `features/implemented/gangvagarna_bakas_om.md`.
* **Rummet var nästan tyst,** för sorlet spelades från oxdörren och nådde bara en tredjedel av golvet. Rättat 2026-12-31: sorlet kommer från den närmaste öppningen för den som är ute, och från borden för den som är inne (`heard_from` i `src/city/hungry_ox.rs`). Prövat i kod, inte hört i spelet.
* Elden sitter 17 m från husets skorsten. En egen pipa på taket mot The Cut är möjlig.
* #099, där krogen tystnar, utlöses utanför oxdörren som i dag och inte inifrån.
* Tiden per bildruta är inte mätt.

## Överspelat ur utkastet

Rum innanför oxdörren (därifrån syns inget av folket), Gaunts materialsort, öppning vid sidan av dörr 718, och all höjdräkning på plan mark. Mått på hus, fönster och gränd i utkastet är kontrollerade och gäller.
