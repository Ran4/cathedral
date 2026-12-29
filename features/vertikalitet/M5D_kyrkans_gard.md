Status: 2026-12-29 · förslag i Blender, väntar på bilds och orkestratorns ja. Inte byggt och inte sett i spelet.

# M5D · Den lilla kyrkans gård i nordost

**Ytan kring kyrkan i nordost var en av stadens största tomma ytor:** ungefär 80 gånger 90 meter sten, med hus som stod var för sig runt om (bild, 1145,
`X02` och `H01`). Punkt 1a i bygge 54. Användarens första klagomål var "the same houses splattered about with not much interesting between each".

## Varför just det här

Kyrkan är `reserve_church_north_east`. Loren (`lore/places/03_new_places_and_infrastructure.md`) håller platsen fri för en församling av folk vid muren, åkare och
små metallyrken. Där får finnas "an unnamed small church, yard, priest's rooms, and poor-relief space", men inget helgon och inget namn än. Den har alltså ingen
inkomst. **Därför lever den på sina bin:** varje församling är "a wick of the one flame", och en veke behöver vax.

| Del | Vad man ser | Vem | Ur loren |
|---|---|---|---|
| **Bikupemuren** | En mur som går i trappa ner mot grinden, med små tegeltak och sju valvade hål mot söder. I fem står halmkupor, en är gammal och grå, ett är tomt. En halvgjord kupa står på en pall | Ewart Skep, 69 (`omb_i0005`), och Gile Skep, 30 (`omb_f0402`) | "A *skep* is a straw beehive" (`family_skep.md`). Släkten har sitt namn av kupan |
| **Grinden** | Fyra stolpar med ett eget litet tegeltak i hörnet där gatorna möts, bänkar på båda sidor, grinden öppen, en lykta | den som väntar på hjälp | "poor-relief space" |
| **Äppelträdet** | Gammalt och lutande, hålls uppe av två klykor. Högt gräs, fallfrukt | | täppor är "narrow leases, not pastoral parks" |
| **Vedskjulet** | Ett långt, lågt tak av kluvna bräder på tolv fack med ett ristat märke över varje. **Fem är fulla, ett är halvt, resten nästan tomma** | Corin Quern (`omb_f0399`) vill hämta kvistar utan böter, Osanne Stott, 78 (`omb_i0399`), och Ewart Skep vill hålla veden torr | staden är byggd för 15 000 och har 5 000 |
| **Ingens remsa** | Två murar av olika sten med en och en halv meter emellan. I springan nässlor, ett halvt hjul, en trasig kruka och en fläder som ingen får fälla. Ett snöre på pinnar | Betriss Clove (`omb_i0192`) och Osanne Stott synar gränser, Grigor Pike (`omb_i0397`) mäter | "a party wall, or a boundary" (`ward_politics.md`), talesättet "Nobody's ward" |
| **Den täckta brunnen** | En låg ring av nött sten under ett ekluck med järn och bom. Två ämbar och ett ok som någon har ställt ifrån sig | grannarna, som har 201 meter till Bitter Well | "abandoned wells capped beneath yards" (`wells_and_water.md`) |

Vad folk gör där är min tolkning av deras blad. Simuleringen skickar ingen dit.

**Inget av det finns någon annanstans i staden.** Maren har husgrund, skorsten, odling och bro på marken i väster (1148).

## Gatan

Muren gör vägen smal och låter den öppna sig igen. Torget med brunnen är det öppna som är kvar. **Inga hus flyttas, inget blir högre, inga dörrar rörs.**
Fri bredd mellan hinder och vägg, räknad ur planen (folks gräns i 1163 är 2,4 m, eller 1,6 m på högst 5 m):

| Var | Fritt |
|---|---|
| Genom grinden, mellan bänkarna | 1,8 m på 2 m längd |
| Norr om gården, mellan kupmuren och terrassmuren | 3,0 m i den klättrande staden, 5,0 m i den plana |
| Mellan muren och `omb_f0405` | 4,0 m |
| Mellan vedskjulet och `omb_i0399` | 4,5 m |
| Mellan ingens remsa och `omb_f0290` | 3,5 m |
| Mellan ingens remsa och `omb_f0405` | 6,6 m |
| Vid korsningen, från muren till `omb_f0293` | 9,7 m |

Ingen vagnsväg går inom 60 m (folk, 1163).

## Så är det gjort

* **Formen** är `scripts/tally/parish.py`, i kartans mått, med marken ur `scripts/tally/ground/parish_close.json` (`ground.py`). Raden heter `PARISH` i `streets.py`.
  Packas som en gata: `pack.py -- --fronts parish_close`.
* **I spelet** är den en rad i `YARDS` i `src/city/fronts.rs`. Spak: `CATHEDRAL_NO_FRONTS=parish_close`.
* **Hindren** är `thing` i `assets/places/parish_close.tsv`, 38 stycken i varje stad: murarna, grindens stolpar och bänkar, den öppna grinden, skjulet, trädets
  stam och klykor, pallen och halmen, brunnen med ämbarna, och remsan. De kräver att näten bakas om. Bara löv, gräs och brunnens hällar är mjuka.
* **Lyktan** hänger i grinden på en egen krok, 2,7 m över marken (`scripts/tally/lanterns.py`).
* **Fria murar kastar skugga.** På gator är skuggan av för sten, för där ligger stenen platt på huset. Det gäller nu alla gårdar i `YARDS`.
* **Ingen ny materialsort.** Löven och gräset är stadens puts, som syns från båda håll.
