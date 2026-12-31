Status: 2026-12-29 · Eel Bridge och Alder Moorings finns i develop (43) och är sedda i spelet. Tanners' Slip finns i develop sedan 49, sedd i spelet i båda städerna och mätt till 0,00 ms.

# M6B · Eel Bridge, Alder Moorings och Tanners' Slip

## Eel Bridge och Alder Moorings

Specen skrevs 2026-12-19, före terrasserna. Den här delen är ny 2026-12-24.

**Facit**

* `lore/inspiration_images/places/the_eel_bridge/the_eel_bridge_001.png`
* `lore/inspiration_images/places/the_alder_moorings/the_alder_moorings_001.png`

### Vad som gäller

* **Marken i den klättrande staden:** torget och bron ligger på 9,0 m, magasin 1 på 2,877, magasin 2 på 5,077, magasin 3 på 8,75 och magasin 4 på 4,876. En stödmur längs X −278 delar gården i en låg gränd (3 m) och en övre mark (4,5 m). I den platta staden är allt 0.
* **Fryst:** magasinens och brons grundplan, dörrarna 726–729, alla noder och ståplatser, skyddet `eel_bridge_passage`, Warins plats (−274, −292,6), tvättlinorna, pilen, järnringarna och årorna.
* **Gångnätet** går runt pelaren vid (−248,5, −242,7). Den står kvar på samma plats, nu av huggen sten.
* **Inga vagnar kör här.** Färdvagnarnas väg går inte närmare än stadens östra halva.

### Bron

| Del | Mått |
|---|---|
| Gången | 14,7 m lång, 4,4 m bred, golv 4,25 m över gatan, nock 8,3 m |
| Fri höjd under | 3,5 m, så att en lastad vagn går fri |
| Sidorna | öppna räcken ytterst, bräder med gluggar i mitten, putsade fack mot magasinet. Bräderna är glesa och några är brutna, så att dagen syns igenom. |
| Yttertrappan | 20 steg om 0,21 m mot torget. Spelaren kan gå upp på bron. |
| Seglen | två gamla segel på bommar, över dem som väntar ut regnet |

* **Bron är smalare än sin grundplan.** Planens hus är 12 m brett och till hälften inne i magasin 3. Skyddet under den är lika brett som planen, och därför hänger seglen där.
* **Metspöet** är surrat vid den nya sulan, 3,8 m längre in än förut. Kroken hänger fortfarande över gränden.
* **Borttaget:** det gamla husets valv, innertak, anslag, trösklar, tre lyktor och vindspel. En lykta på en järnarm mot torget brinner där dygnet runt.

### Gården

| Del | Plats | Mått |
|---|---|---|
| Porthuset | mellan magasin 1 och 2, Z −309 till −306 | rundvalv 4,9 m över gränden, flackt valv 6,8 m över övre vägen, timmervåning ovanpå |
| Lastgalleriet | längs magasin 1, Z −305 till −289 | golv på 3,95 m, fem stolpar, segel, lyftbom med block, dörr till magasinet |
| Galleriet runt hörnet | vidare längs magasin 1 till Z −266 och framför det stora loftet | 1,8 m brett på konsoler. I den klättrande staden stiger det 2 m, för loftet hänger på magasin 4 som ligger högre. |
| Tre loft | två på magasin 4 (X −282 och −267) och ett på magasin 1 (Z −282) | puts och korsvirke under en gavel med hisshjul |
| Väggarna | magasin 1, 2 och 4 mot gården | luckor med järnband och långa strävor mellan de få fönstren |
| I luften | tvärs över gården | två segel på master, sex rep med block, rephärvor och dukar på tork |
| Lasten | mot väggarna och runt stolparna, aldrig där någon går | 33 högar: balar, lådor, tunnor, fiskkorgar, rep, virke, rullade segel, två handkärror och ett skrivbord med papper |

* **Lorens vy** får man från det övre valvet, vid (−273,7, −310,6).
* **Fönster** som hamnade bakom bron, porthuset eller loftet är igenmurade.
* **Kod:** `src/city/alder.rs` och `src/city/alder/`. Virket är Coswalds ek, stenen Ilvanes och korgarna Wickmarkets flätning, så inga nya texturer behövs.
* **Solider** ställs dit efter att gångnätet är räknat, som i `maren::stand`. Bron själv byts i `build_buildings`.
* **Regnet:** bron, dess segel, porthuset och lastgalleriet är inlagda av bild i `src/weather/cover.rs` på `vertical/t0-regn-alder`. De två nya seglen över gården är föreslagna till bild.
* **Galleriet nås inte till fots.** Stegen är bara att se på. Den som flyger upp kan gå hela vägen till loftet, i båda städerna.

### Vad som skulle fälla det

* Något fast under 2,5 m i vägen för en gånglinje, en stig eller en plats där någon står, i någon av städerna.
* Att spelaren fastnar i trappan eller inte kommer in på bron.
* Regn på dem som står under seglen.
* Mer än 0,2 ms per bildruta på platsen.

## Tanners' Slip

Ny del 2026-12-26. Den ersätter planen från 2026-12-19, som räknade med väggar som inte finns: gränden går över ett tomt
fält. Arbetet ligger på `vertical/t10-tanners`, och ska in i bygge 49 eller 50.

**Facit:** `lore/inspiration_images/places/tanners_slip/tanners_slip_001.png`. En trång, helt torr arbetsgränd: till vänster ett
öppet arbetsrum med hudar, en svartbränd och lagad brandmur, och en brädvägg med lyftblock. Till höger puts och sten med
utkragade våningar på konsoler. Bänkar, ramar med spända hudar, travar, säckar med bark och tunnor. Längst bort stänger husen
till vid en krök. Loren (`02_canonical_gazetteer.md`): inget vatten syns, murverket är lagat efter branden F.157.

### Hur det är i dag

| Sträcka | Vad som står där |
|---|---|
| Från korsningen (−250, −186) till kröken (−295,5, −213,6), 58 m | två stenhus på norra sidan (`omb_f0165`, `omb_f0166`), på södra ingenting |
| Från kröken till magasinen (−302,6, −263,5), 50 m | ingenting. `river_east_lane` går jämsides och möter gränden vid (−299,4, −240,9) |
| De sista 46 m | går in i magasin 1, som är stängt |

* **Koden:** inget hus och ingen rekvisita hör till platsen. Den har en råttkoloni vid (−296, −229), en ljudruta där, och
  sista tvättlinorna, som Alder redan har i sina prov.
* **Fältet runt om** är gården `tanners_yard`, 45 × 90 m bar jord med stadsmuren bakom.

### Marken i den klättrande staden

* **Gränden** stiger från 3,7 m vid magasinen till 5,1 vid kröken och 6,9 vid korsningen, omkring 1 på 25.
* **En stödmur** går längs X −303,4 från Z −258 till −197. Väster om den ligger gården på 2,5 m, alltså 1,2–2,5 m lägre.
* I den platta staden är allt 0.

### Vad som är fryst

* **Gånglinjerna** i båda näten. Med plats för den som går är banden 5,6 m breda. Utkragningar får gå över dem från 3 m.
* **Dörrarna** på de fem husen norr om gränden, de boendes platser framför dem och deras vägar dit.
* **Tre garvares egna platser** i kröken: (−295,3, −228,2), (−296,8, −226,8) och (−294,9, −230,8), och Cobb Hawsers vid
  (−299,9, −227,6). Där ska arbetet se ut att ske.
* **Noden för gården** (−305,4, −243,6), och i den klättrande staden stigen från den längs muren.
* **Tvättlinorna** mellan magasin 1 och 4, råttorna, och stödmuren.
* Inga vagnar kör här.

### Där det går att bygga

Räknat mot båda näten samtidigt, med 0,6 m runt varje plats där någon står. Tre fält är fria:

| Fält | Var | Vad det blir |
|---|---|---|
| Söder om första sträckan | X −297 till −262, Z −210 till −184, en triangel | **Vänster sida i loren:** öppet arbetsrum med hudar, brandmuren, brädväggen med lyftblocket |
| Inre hörnet, öster om andra sträckan | X −292 till −283, Z −239 till −210 | garveriet med torkloft, utkragat över gränden |
| Väster om kröken | X −321 till −304, Z −218 till −201 | **Slutet av vyn:** höga hus tvärs över, med foten på den lägre gården |

### Plan

1. Förhandsbild i Blender i båda städerna, från lorens håll och från magasinen.
2. Efter ditt ja: `src/city/tanners.rs` med packfil, kollision, regn, kvällsljus och prov, på samma sätt som `drapers.rs`.
3. **Farten:** inga nya materialsorter. Högst 65 000 trianglar nära och 6 000 på håll (beslut 2026-12-26). Högst 0,2 ms.
4. **Stenhällar** i gränden i stället för gatsten: gator, i ett eget steg (leverans 855).
5. **Folk som går runt husen:** den andra bakningen, `features/implemented/gangvagarna_bakas_om.md` steg 10.

### Formen, 2026-12-26

Tretton delar i `scripts/tanners`, ritade med samma verktyg som Draper's Reach (`--site tanners`). Ritad i Blender i båda
städerna, dag och kväll. **Godkänd 2026-12-26.** I spelet är den `src/city/tanners.rs` och `assets/places/tanners.bin`.

| Del | Vad |
|---|---|
| `S1` | det öppna arbetsrummet, med hudar, skärbord, kar, säckar med bark och en brädvind |
| `S2`, `E3` | brandmurarna från F.157, svarta av sot och lagade |
| `S3` | barkboden, med loft och lyftblock |
| `S4`, `S5`, `N3`, `E1` | hus av sten med två våningar som lutar ut över gränden |
| `N1`, `N2` | utbyggnader på konsoler över de två stenhusen, och flagnande puts på deras vägg |
| `E2` | skjulet där garvarna skrapar |
| `W1`, `W2` | husen tvärs över slutet, med galleri över en stängd port |

* **Trianglar:** omkring 63 500 nära och 2 800 på håll, från 96 000 och 19 100. Varje hus har två former, och den enkla tar över 80 m från
  mitten av sin grupp. Inga nya materialsorter: ytorna är hallarnas och Wickmarkets.
* **Kollision:** räknad mot båda städernas nät efter bakningen i 48. Inget fast under 2,5 m står i vägen.
* **Muren över gården** har en 1,3 m hög bröstning i den klättrande staden. `W1` och `W2` står på muren, med bröstningen inne i bottenvåningen.
  I den platta staden går folk där muren skulle ha stått, så där står de 1,15 m längre in.
* **Kvällen:** sju lyktor utan skugga, vid arbetsrummet, skjulet, brandmurarna, hudramarna i kröken och utbyggnaden. De släcks klockan 21 som de andra gatlyktorna
  (användaren, 2026-12-31). Fönstren som lyser gör det till morgonen.
* **Inga hål:** packaren behåller varje yta som syns från gränden, och en strålsökare letar efter baksidor.
* Fönstren på `omb_f0165` och `omb_f0166` bakom utbyggnaderna är igenmurade, som vid Alder.

### Vad som skulle fälla det

* Något fast under 2,5 m i vägen för en gånglinje, en stig eller en plats där någon står, i någon av städerna.
* Att gränden ser ner mot vatten, eller att något ser blött ut.
* Att de boende i husen norr om gränden får en vägg framför dörren.
* Springor under golv och murar, eller hål där man faller ner vid stödmuren.

## Vindarnas tak på Alder Moorings, till 52

Skrivet 2026-12-29 av bellstand efter bilds dom (1060, `TK08`), inte byggt.

* **De tre vindarna har magasinens eget tegel** i stället för blek ekspån. De läggs i samma nät som husets tak (`alder::tile_lofts`), så färg, ålder
  och mossa följer med.
* **Hammarbandet på vindarnas sidor** stack upp genom taket vid takfoten. Virket slutar nu under brädorna.
* **Trianglar:** 819 i stället för 8 184.
* **Porthuset och Eel Bridge** har kvar sina spån.
