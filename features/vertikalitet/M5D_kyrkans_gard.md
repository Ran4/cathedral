Status: 2026-12-30 · ja från bild (1220) och orkestratorn till alla sex delarna, två ändringar i formen gjorda. Koden skriven, inte byggd och inte sett i spelet.

# M5D · Den lilla kyrkans gård i nordost

**Ytan kring kyrkan i nordost var en av stadens största tomma ytor:** ungefär 80 gånger 90 meter sten, med hus som stod var för sig runt om (bild, 1145,
`X02` och `H01`). Punkt 1a i bygge 54. Användarens första klagomål var "the same houses splattered about with not much interesting between each".

## Varför just det här

Kyrkan är `reserve_church_north_east`. Loren (`lore/places/03_new_places_and_infrastructure.md`) håller platsen fri för en församling av folk vid muren, åkare och
små metallyrken. Där får finnas "an unnamed small church, yard, priest's rooms, and poor-relief space", men inget helgon och inget namn än. Loren säger inte
vad den ska leva av, bara att en församling behöver en inkomst innan den får ett namn. **Mitt förslag är bin:** varje församling är "a wick of the one flame",
och en veke behöver vax. Helgon, namn, gravplats och fest lämnas öppna.

| Del | Vad man ser | Vem | Ur loren |
|---|---|---|---|
| **Bikupemuren** | En mur som går i trappa ner mot grinden, med små tegeltak och sju valvade hål mot söder. I sex står halmkupor, en av dem gammal och grå, och ett är tomt. En halvgjord kupa står på en pall | Clemence Skep, honungssäljare på Wickmarket, har tjugo kupor bortom södra muren | Hennes blad: "What you want is a second stand of skeps before winter". Släkten Skep har sitt namn av halmkupan, och två av dem bor i grannhusen (`omb_i0005`, `omb_f0402`). Deras blad säger inget om bin |
| **Grinden** | Fyra stolpar med ett eget litet tegeltak i hörnet där gatorna möts, bänkar på båda sidor, grinden öppen, en lykta | den som väntar på hjälp | "poor-relief space" |
| **Äppelträdet** | Gammalt och lutande, tyngst åt det håll det lutar, och där håller en klyka uppe det. Fallfrukt, och gräs bara där ingen går | | min egen idé, inget i loren kräver det |
| **Vedskjulet** | Ett långt, lågt tak av kluvna bräder på tolv fack med ett ristat märke över varje. **Fem är fulla, ett är halvt, resten nästan tomma** | Corin Quern (`omb_f0399`) vill hämta kvistar utan böter, Osanne Stott, 78 (`omb_i0399`), och Ewart Skep vill hålla veden torr | staden är byggd för 15 000 och har 5 000 |
| **Ingens remsa** | Två murar av olika sten med knappt en meter emellan. I springan nässlor, ett hjul som har sjunkit ner till navet, en trasig kruka och en fläder som ingen får fälla. Ett snöre på pinnar | Betriss Clove (`omb_i0192`) och Osanne Stott synar gränser, Grigor Pike (`omb_i0397`) mäter | "a party wall, or a boundary" (`ward_politics.md`), talesättet "Nobody's ward" |
| **Den täckta brunnen** | En låg ring av nött sten under ett ekluck med järn och bom. Två ämbar och ett ok som någon har ställt ifrån sig | grannarna, som har 201 meter till Bitter Well | "abandoned wells capped beneath yards" (`wells_and_water.md`) |

I den plana staden är trappstegen i muren och i skjulets tak 12 cm höga, eftersom marken inte ger dem några.

Vad folk gör där är min tolkning av deras blad. Simuleringen skickar ingen dit.

**Inget av det finns någon annanstans i staden.** Maren har husgrund, skorsten, odling och bro på marken i väster (1148).

## Gatan

Muren gör vägen smal och låter den öppna sig igen. Torget med brunnen är det öppna som är kvar. **Inga hus flyttas, inget blir högre, inga dörrar rörs.**
Fri bredd mellan hinder och vägg, räknad ur planen (folks gräns i 1163 är 2,4 m, eller 1,6 m på högst 5 m):

| Var | Fritt |
|---|---|
| Genom grinden, mellan bänkarna | 1,8 m på 2 m längd |
| Genom öppningen i muren vid (213,9; −242,5) | 1,65 m på en halv meters längd |
| Norr om gården, mellan kupmuren och terrassmuren | 3,0 m i den klättrande staden. Den plana har ingen mur där, och 17 m till `omb_f0401` |
| Mellan muren och `omb_f0405` | 4,0 m |
| Mellan vedskjulet och `omb_i0399` | 4,5 m |
| Mellan ingens remsa och `omb_f0290` | 2,8 m, från gränsstenen |
| Mellan ingens remsa och `omb_f0405` | 6,4 m |
| Vid korsningen, från muren till `omb_f0293` | 9,7 m |

**Öppningen** finns för Grigor Pike (`p009u`), som börjar dagen under trädet. Hem är det 29 m den vägen och 78 m genom grinden.

Ingen vagnsväg går inom 60 m (folk, 1163).

## Så är det gjort

* **Formen** är `scripts/tally/parish.py`, i kartans mått, med marken ur `scripts/tally/ground/parish_close.json` (`ground.py`). Raden heter `PARISH` i `streets.py`.
  Packas som en gata: `pack.py -- --fronts parish_close`.
* **I spelet** är den en rad i `YARDS` i `src/city/fronts.rs`. Spak: `CATHEDRAL_NO_FRONTS=parish_close`.
* **Hindren** är `thing` i `assets/places/parish_close.tsv`, 41 stycken i varje stad: murarna, stenarna vid öppningen, grindens stolpar och bänkar, den öppna grinden, skjulet, trädets
  stam och klykor, pallen och halmen, brunnen med ämbarna, och remsan. De kräver att näten bakas om. Löv, gräs, fallfrukt, träflis, brunnens hällar och
  mätsnöret, som man kliver över, stoppar ingen.
* **Lyktan** hänger i grinden på en egen krok, 2,7 m över marken (`scripts/tally/lanterns.py`).
* **Det som står fritt kastar skugga,** både sten och trä, också i den enkla formen. På gator är den av, för där kastar huset bakom. Det gäller nu alla gårdar i `YARDS`.
* **På håll** byter gården till sin enkla form 110 m från gårdens mitt (226; −234). Prov: `a_yard_changes_its_form_far_from_all_that_stands_there`.
* **Ingen ny materialsort.** Löven och gräset är stadens puts, som syns från båda håll.
