Status: 2026-12-27 · **Plan, inget byggt eller mätt.** Beställd av orkestratorn ur bilds promenad (954, punkt 10), efter de södra bakgatorna. Gren: ovanpå `vertical/t10-sodra-2`.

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
| `omb_f0435`, fyra våningar | Ansel of Ostrelle, 44, lärare. Alla kallar honom magister, och han är det inte. Fyra månader efter med hyran | **Ett rum högst upp på långsidan utan rök och med oljad duk i en ruta.** Bokhyllan i fönstret har fler luckor än böcker, för han bär dem en i taget till pantbanken. Nere vid väggen en griffeltavla i barnhöjd och en låg bänk för två |
| `omb_f0349`, två våningar | Ingen. Magasin | Port, lucka och bom på gaveln mot platsen |
| `omb_f0431`, tre våningar **(närmast torget)** | Petronel Clove, 67, gatuförsäljare som letar efter nyckeln till en delad kista | **Kistan** vid dörren, med ett stort lås. Hennes bricka och ihopfällda bord mot väggen, utom räckhåll för gången |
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

Som för de andra gatorna: högst 0,2 ms per bildruta, inga nya materialsorter, inga nya personer, inget hinder i nätet (nya saker heter `later`), samma form i båda städerna och en egen spak i `CATHEDRAL_NO_FRONTS`.
