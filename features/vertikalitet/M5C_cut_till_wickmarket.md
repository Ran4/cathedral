Status: 2026-12-30 · **Formen är packad och ritad i Blender. Inget är kompilerat, sett i spelet eller mätt.** Beställd ur bilds promenad (954, punkt 10) och nu punkt 6 i bygge 54. Wickmarket började, gator fortsätter på `vertical/t10-vaggar-54`.

# M5C · Från The Cut till Wickmarket

`cinder_west_cross` i planen, 180 m från The Cut vid (−213; 182) till torget vid (−45; 231). Det är den vägen man går mellan de två platser som är mest färdiga i
staden, och husen längs den är de vanliga. Regeln i M5B gäller: **huset ser ut som de som bor där.**

## Vad man ser i dag

Ur `dag-2-ner-014` och `-016` (bygge 49f, i spelet):

* **Vid svängen** står man på en liten öppen plats. Till vänster `omb_i0559`, till höger `omb_f0349`, och rakt fram **långsidan** av `omb_f0435`: fyra våningar,
  tolv likadana fönster och ingen dörr. Det är den väggen som är platsens fond, inte den smala gaveln mot vägen.
* **Vid torget** går man tätt förbi `omb_f0431` med en slät bottenvåning av sten i axelhöjd, medan Wickmarkets hus står färdiga framför en.
* En täckt gång går redan över vägen vid `omb_f0435`. Den är stadens egen och ska stå kvar.

## Vem som bor där

Uppslaget i `assets/world/homes.json` och `lore/characters`. "Förslag" är just det tills det är mätt vad som får plats.

| Hus | Vem | Förslag |
|---|---|---|
| `omb_i0559`, tre våningar **(först)** | Ingen. Magasin, granne med glasmästarnas gillehus | **Gillets förråd:** glasskivor på högkant i halm bakom en bred lucka, askfat och sand vid porten, och en låda halm i lyftbommen |
| `omb_f0435`, fyra våningar | Ansel of Ostrelle, 44, lärare. Alla kallar honom magister, och han är det inte. Fyra månader efter med hyran | **Ett rum högst upp på långsidan utan rök och med oljad duk i en ruta.** Bokhyllan i fönstret har fler luckor än böcker, för han bär dem en i taget till pantbanken. Nere vid väggen en griffeltavla i barnhöjd och en rem. Bänken ströks 2026-12-29 av samma skäl som kistan |
| `omb_f0349`, två våningar | Ingen. Magasin | Port, lucka och bom på gaveln mot platsen |
| `omb_f0431`, tre våningar **(närmast torget)** | Petronel Clove, 67, gatuförsäljare som letar efter nyckeln till en delad kista | Hennes bricka på väggen. Kistan ströks 2026-12-29: ingenting på vägen får bli ett hinder |
| `omb_f0432`, en våning | Tobin Vell, 16, lykttändarens lärling som hellre vill gjuta klockor | **Stegen** på krokar längs väggen och lyktor på rad under takfoten. **En av dem är alltid släckt,** olika för varje kväll om det går. I gaveln en liten klocka av brons |
| `omb_f0433`, två våningar | Gile Skell, 22, säljer pajer genom att prata | **En lucka med pajbräda,** och pannor på en stång där **en krok är tom**: mors kopparkittel står i pant |
| `omb_f0434`, `f0437` | Ingen. Handel | Bodar |
| `omb_f0436`, `f0438`, `f0440` | Ingen. Verkstäder | Yrkestecken (`trades`) och öppna luckor |
| `omb_f0439`, en våning | Ingen. Handel | Vanlig front |

**Inte med:** `named_glaziers_guild` är en namngiven byggnad med egen form och får en egen uppgift om den ska göras om. `omb_f0030` och `omb_f0031` har redan fronter mot The Cut.

## Att mäta innan formerna ritas

1. **Fritt utrymme vid väggarna** på båda näten. Vägen är 4 m bred, så räkna med att det mesta måste hänga platt.
2. **Långsidan av `omb_f0435`** (kant 1) och gaveln (kant 2) är två väggar på samma hus och på samma gata. Verktyget tar i dag en vägg per hus och gata. Alternativ: en egen liten fil för platsen vid svängen, som gården bakom tullmagasinet.
3. **Den täckta gången** vid `omb_f0435`: var den fäster i väggen, så att fronten lämnar plats (`kept`).
4. **Vid `omb_f0431`** går man tätt intill väggen, och marken stiger mot torget. Där avgörs hur lågt första våningen får gå ut.
5. **Lyktorna:** tallys `hung_lanterns.rs` tänder och släcker. Tobins släckta lykta ska använda samma kod, ingen egen.

## Gränser

Som för de andra gatorna: högst 0,2 ms per bildruta, inga nya materialsorter, inga nya personer, inget hinder alls: allt hänger platt på väggen eller över huvudet, samma form i båda städerna och en egen spak i `CATHEDRAL_NO_FRONTS`.

## Terrassmuren under Dawn Bearer

Bilds promenad i 53 (`ner-015`) visar 78 m jämn grå mur med en strävpelare var sjunde meter. Den finns bara i den klättrande staden. Mitt emot ligger
glasmästarnas gillehus, ovanför ligger statyns gård med pilgrimer och gatuförsäljare, och den östra änden vetter mot Wickmarket.

**Det man ska minnas: gillets mästarstycken hänger på muren mitt emot gillets hus.**

| Fack, från The Cut | Vad | Varför |
|---|---|---|
| 1 | En båge i muren, och ett stenodjur som spyr ut gårdens regn. Muren är våt och mossig under det | Gården ovanför måste bli av med sitt vatten |
| 2 och 4 | Tre blyinfattade rutor i varje, i spetsbågiga nischer med kalk bakom, under ett tegeltak | Den som blir mästare gör en ruta. Ingen har samma mönster |
| 3 | Två rutor av ofärgat glas och **en tom ram** | Glasmästarnas rättegång F.288: tre gesäller pinades, två bars hem och en till sin grav |
| 5 | En markis i gårdens kant, och en korg i ett rep | En gatuförsäljare däruppe säljer till dem som går nere på vägen |
| 6 och 9 | Ankarkryss av järn och nya stenar | Muren har börjat luta och har dragits tillbaka |
| 7 | Murgröna från gården, över en båge | |
| 8 | Ljusstöparnas skylt, målad på kalk: ett ljus mellan två bin | Det första av Wickmarket man ser |

**Ur loren:** gillehusets plats, rättegången och dess utgång, att Wickmarket lever på vax och honung, och att färgat glas aldrig lyser av sig självt.
**Mitt förslag, inte lore:** att mästarstyckena hänger just här, den tomma ramen, skylten, odjuret och korgen. Rutorna har inget eget ljus, varken dag eller natt.

* **Form:** `scripts/tally/trialwall.py`, raden `DAWN` i `scripts/tally/streets.py`, och `assets/places/dawn_bearer_wall.bin`. I spelet en rad i `YARDS`.
* **Spak:** `CATHEDRAL_NO_FRONTS=dawn_bearer_wall`. Gatan har sin egen: `cinder_west_cross`.
* **Inga hinder:** det som är lägre än 2,6 m över gatan ligger inom 16 cm från muren. Provet `the_lights_of_the_guild_hang_on_their_wall` räknar det ur packfilen.
* **Glaset** sitter mot sten och får inget ljus bakifrån: ljuset går genom det två gånger. Rött, blått och grönt är därför mycket mörkare än i ett fönster (`HUES`,
  bilds tabell i 1224), och ljust glas nästan som förut. Den tomma ramen har samma ljusa kalk som grannarna, och ändarna av avklippta blyspröt längs kanten.
* **På håll:** den enkla formen tar över tvärt vid 95 m. Dess färger är därför uppmätta i packfilen (`MEANS`), ruta för ruta. Ändras glaset ska de mätas om.
* **Murens sten** är husens (`wall_stone`), i alla terrassmurar och på den stora trappans sidor. I medeltal är den en procent ljusare än den gamla.
* **Trianglar:** omkring 20 600 nära och 380 på håll. Inga nya materialsorter.
* **Att läsa ur första provkörningen** (2026-12-30, gissade tal i proven): `RULES` för `cinder_west_cross` (`broad`, `loads`, `near`, `panes`, `joists`, `tiles`), gavlarna i
  `a_low_house_carries_out_its_gable_alone` (28), ljusen i `window_candles` (+4) och skyltarna i `only_one_sign_hung_in_a_front` (10, räknat för hand ur namnens hash).
