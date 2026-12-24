Status: ARBETAR 2026-12-24 · gren `vertical/t10-alder` · Eel Bridge och Alder Moorings är skrivna i Rust men inte byggda än. Tanners' Slip är inte påbörjad.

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

Det som följer är den äldre planen från 2026-12-19. Den gäller bara Tanners' Slip nu: det som står om Alder är ersatt av delen ovan.

**Första leverans.** Lämna här en måttsatt gång från F01 (−296 / −215)
via F02 mot den verkligt nåbara magasinsgården J01/J02. Ange minst tre
snitt per rum med hus, nollbaserad kant, s från första hörnet, XZ, fria
bredder, höjd, sikt, dörrar, ståplatser, möten och vagnens svep. Håll
fasta planmått isär från tak, luckor och väggliv som måste mätas efter M1A.
Lämna M2 ett kort förslag på saknade före-vyer med start, blick och gångtid,
inklusive en obruten rundning och återblick från ljuset.

* `/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/tanners_slip/tanners_slip_001.png`.
  Följ F01_1 vid (−298,18 / −230,51) till F02 (−302 / −254).
  Undersök var den långa väggen kan bli en lagad brandsida och motsidan
  få ett indraget arbetsrum under sneda, bärande övervåningar. Pröva
  höjd på skinn, torkramar och händer, en riktig krök och öppning mot
  fraktvägen. Spara F03 för granskning från andra hållet.
* `/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_alder_moorings/the_alder_moorings_001.png`.
  Pröva sträckan från lågt, mörkt förvalv till en djup lastplats och ljus
  hög gång. Se över och under last, följ rep och upplag till marken.
  Mät inre sidor av `named_moorings_1` till `named_moorings_4`.
  Sista ritade vägsegmentet går in i magasin 1. Hitta farbar väg i
  verklig kollision och graf. Skydda befintliga tre tvättlinor mellan
  magasin 1 kant 2 och magasin 4 kant 3. Mät 1,00 / 5,25 / 9,50 m från
  hörn 3 mot hörn 2 respektive 0, med 0,15 m inbäddning. Avgränsa magasin 3 mot Eels
  överlapp. Lämna bron, pilen, ringarna, saltvägen och torra marken
  intakta. Granska J03 och en ny blick tillbaka mot mörkret.

**Ägare och nästa beslut.** Samma ägare behåller denna spec till verifiering
och får efter klartecken egna modeller och prov i
`/home/ran/src/rust/cathedralbevy/src/city/tanners_slip.rs` och
`/home/ran/src/rust/cathedralbevy/src/city/moorings_yards.rs` med motsvarande undermappar.
Avsluta före Green, Ox, broarna, Sluice och M5:s båda kartsnitt.
Ändra inga befintliga moduler, kartor eller kameror. M2 avtalar anrop och
samordnar väggsnitt, regn, mark, nav, sparningar och verifiering.
Prova senare `all_three_slip_lines_clear_the_warehouse_and_reach_solid_walls`,
dörrar, möten, last, vändning, kväll, regn, skugga och kostnad.
