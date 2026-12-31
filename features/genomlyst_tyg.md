Status: byggt 2026-12-31 på `claude/project-thread-2u6mn1`, ovanpå 55 (`3b9ddc79`), och går in efter 55. **Inte sett och inte mätt i spelet.** Kvar är en natt på datorn: `scripts/bild/natten-tyg/KORPLAN.md`.

**Så blev det.** Koden är `src/city/sheer.rs`. Hela listan under "Vad som ska lysa" är med, inget av "Kanske senare". Allt annat behåller `canvas` och `linen`, och ett prov går igenom båda städerna och ser att bara dukarna i listan släpper igenom ljus.

- **Styrkan är 0,4, inte 0,35.** Prövat med äkta markiser ur The Cut i en egen liten scen med Bevys skuggare, på processorn och utan spelet: i sol blir undersidan tre gånger ljusare, i skugga av ett hus en fjärdedel ljusare, under mulen himmel hälften ljusare. Med en lykta under blir den en femtedel mörkare.
- **Solsidan** får grundfärgen höjd med en tredjedel och blir en femtedel mörkare än förut.
- **Dubbla dukar:** `thickness` 0,05 räcker. Med 0 lyser de inte alls, som väntat.
- **Mörkmålad undersida:** formerna behövde inte packas om.
- **Madrasserna** lyser inte, för de är tjockare än 5 cm och skuggar sig själva.
- **Meshar och trianglar är lika många som i 55:** 3 924, och 3 228 386 från Wickmarket. Varje duk hade redan en egen mesh, så materialet byttes där det satt.
- **Provat i molnet:** hela sviten är grön, 3 664 vardagsprov (tre nya) och 43 långsamma.
- **Spakar:** `CATHEDRAL_NO_SHEER=1` stänger av allt, `CATHEDRAL_SHEER=0.3` prövar en annan styrka.

Resten av filen är förslaget som det skrevs 2026-12-30.

# Ljuset går genom tunt tyg

I dag är en markis svart underifrån, också när solen står rakt på den. Riktig duk lyser då i sin egen färg: en röd markis ger ett rött tak över ståndet, och ett lakan på en lina lyser mot solen. Det syns på långt håll och finns överallt i staden, så en liten ändring ger mycket.

Hud ingår inte, det har användaren valt bort.

## Idén

Bevy 0.19 har ingen subsurface scattering, men tyg behöver ingen. `StandardMaterial::diffuse_transmission` låter ljus från baksidan komma igenom i tygets egen färg. Ingen egen skuggare behövs.

```rust
// Ett eget material för tunt tyg, bredvid `canvas` i CityMaterials
StandardMaterial { diffuse_transmission: 0.35, ..canvas }
// Och på varje sådant tyg
commands.entity(tyg).insert(TransmittedShadowReceiver);
```

Utan `TransmittedShadowReceiver` lyser tyget även när ett hus skuggar det.

## Vad som ska lysa

| Vad | Antal | Var i koden |
|---|---|---|
| Tvättlinor | 146 | `src/city/laundry.rs`, har redan eget material |
| Markiser över butiksdörrar | ca 47 | `build_shopfront_awnings` i `src/city/mod.rs` |
| Marknadsstånd och brödståndet | knappt 30 | `src/city/market_stalls.rs`, `market_stalls/bread_awning.rs` |
| Segel vid Eel Bridge och Alder Moorings | 8 | `src/city/alder.rs` |
| Kvarnens vingar | 4 | `src/city/post_mill.rs` |
| Markiser på Wickmarket | ca 15 | `src/city/wickmarket.rs` |
| Markiser på husfronterna | ca 140 | `"cloth"` i `src/city/fronts.rs` |
| Lakan, filtar och tygbanér på fasader | ca 70 | samma `"cloth"` |
| Markiser vid Tally Bridge | 3 | `src/city/tally.rs` |
| Fanorna vid stora trappan, bara på Bellday | 8 | `src/city/stair_banners.rs` |

**Kanske senare:** våderna på torkloftet (ca 40, solen faller in mellan ribborna), de uppspända hudarna i Skinners' Court och pilen vid Alder Moorings.

**Inte med:** ylletyget i klädeshallarna, rågen (täcker mycket av bilden och kan bli dyr), säckar, balar, rep, lyktor och vaxljus.

## Fällor

- **Ändra inte `canvas` och `linen` själva.** `canvas` sitter också på säckar och `linen` på rep, och de ska inte lysa.
- **Våta markiser:** `canvas` står i listan med `WetResponse::CANVAS` i `src/city/mod.rs`. Det nya materialet måste dit också, annars blir tyget aldrig vått.
- **Dubbla dukar:** på husfronterna, Tally Bridge och fanorna är tyget två dukar några millimeter isär, en för varje sida. Den ena skuggar då den andra. `thickness` på ungefär 0,05 flyttar punkten där skuggan läses och bör räcka.
- **Mörkmålad undersida:** på fronternas markiser är undersidan målad i ungefär 0,6 av färgen (`sail` i `scripts/tally/fronts.py`). Den kan behöva ljusas upp, men då måste formerna packas om. Pröva först utan.
- **Solsidan blir mörkare** med lika mycket som släpps igenom. Justera grundfärgen om markiserna ser smutsiga ut uppifrån.
- **Blandade nät:** fronternas `"cloth"` innehåller också madrasser och rockar. Titta att de inte lyser konstigt.
- **Skuggan på marken** blir lika mörk som förut, och inget färgat ljus faller på varorna. Det är väntat.
- **Få nät kvar** (tillägg från orkestratorn 2026-12-30): vänta tills bygge 55 är i develop. Det ändrar `src/city/fronts.rs` nu, och där har staden 3 924 av högst 4 000 mesh-entiteter (provet `batched_city_keeps_render_entity_count_bounded` i `src/city/mod.rs`). Ett nytt material på en plats blir ett eget nät, så omkring 76 är kvar till allt tyg. Räkna näten innan resten av listan byggs.

## Ordning

1. **De enkla dukarna:** tvätten, dörrmarkiserna och marknadsstånden. Ta bilder, ställ in styrkan och mät farten.
2. **Resten av listan,** om det första ser bra ut. Börja med The Cut, som har flest markiser (25).

Lägg in en miljövariabel som stänger av allt, till exempel `CATHEDRAL_NO_SHEER=1`, så att bilder och fart kan jämföras i samma program. Skriv in den i `.claude/rules/CATHEDRAL_DRIVE.md`.

## Klart när

- En markis sedd underifrån mot solen lyser i sin egen färg, och en som står i skugga av ett hus gör det inte.
- Tvätt i motljus lyser, och vecken syns fortfarande.
- Säckar och rep ser ut som förut.
- Det ser rätt ut i sol, mulet, regn och på kvällen med lyktorna tända under markiserna, i båda städerna.
- Farten är mätt med och utan i samma jobb, på Wickmarket och i The Cut. Ljuset räknas två gånger för tygets pixlar, och det blir fler skuggarprogram, så titta också på starttiden.
- Användaren har fått se bilder före och efter.
