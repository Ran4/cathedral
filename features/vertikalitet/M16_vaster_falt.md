Status: 2026-12-30 · På `vertical/t10-vasterfalt-54`, för bygge 54. Formen är godkänd av orkestratorn och bild (1174, 1175). Spelkoden är levererad men inte byggd, inget är sett i spelet och farten är inte mätt.

# M16 · De öppna fälten innanför västra muren

Där vägen från Stone Gate kommer ner och korsar gatan längs husen, kring (190; 300), låg två öppna ytor på omkring 20 × 25 m med bar jord. De delas nu av
sådant som har en anledning att stå där. Regeln i `M5B_sodra_gardar.md` gäller: huset ser ut som den som bor där.

## Vad som står där

| Plats | Vad | Vem |
|---|---|---|
| (178; 304) | **Huset utan väggar.** Skorstenen, 9,5 m, med en eldstad på marken och en i luften där det fanns en våning. Dörren hänger i sin karm med rättens papper på. Ett päronträd har växt upp i ena rummet, och tre arrenden med purjo, bönor och bikupor fortsätter längs gatan | Idonea Pell (`p0013`), matförsäljare utan tillstånd, bakar i den gamla eldstaden. Jos Sedge (`p0016`), 8 år, letar efter en höna och har gillrat en fälla: korg på en pinne, korn, och ett snöre till hans dörr |
| (200; 290) | **Bron utan gränd.** En loftbro på 9,6 m, färdigbyggd på bockar. Halva taket är lagt och sista takstolen hänger i en resning av tre stänger. Fogarna är märkta med streck | Ansel Pell (`p002e`), brolagare. Hans hyrda pall står bunden vid en bock |
| (186; 319) | **Stängerna.** Ställningsstänger i fem knippen mot ett räcke, flätade gångbryggor, och rep under tak. På varje stång två ringar i röd ockra | Ede Nett (`p0029`), ställningsbyggare. Ringarna är hennes märke och finns också på stöttorna i M15B |
| (204; 270) | Ekstockar med barken på, vid vägen från Stone Gate | till bron |

**Fronter** (`scripts/tally`, `west_field`) på åtta hus och tio väggar:

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0242` | Idonea Pell | ingen bod och ingen skylt, för hon säljer utan tillstånd |
| `omb_f0244`, två väggar | Jos Sedge | ett vanligt bostadshus, med fällans snöre till dörren |
| `omb_f0251` | Ansel Pell | verktyg vid väggen |
| `omb_i0319` | Ede Nett | rep |
| `omb_f0243`, `omb_f0250`, `omb_f0252` (två väggar), `omb_i0297` | ingen | förråd: bom med korg, bal eller plankor på tre av dem |

**Loren:** hus vars arvingar inte går att hitta efter hagelstormen (`secular_government.md`), smala arrenden längs muren (`00_city_plan.md`), täppor,
timmerstaplar och djurfållor på udda tomter (`03_new_places_and_infrastructure.md`), broar mellan loften, och att timmermännen inte har något skrå.
**Finns redan i spelet:** Idonea går runt på Wickmarket med pajer i en korg och drar duken över dem när vakten kommer (`pie_basket.rs`). Bordet
framför eldstaden har samma pajer, några under duk. Den bortsprungna hönan (`src/city/missing_hen.rs`) sitter på andra ställen i staden, inte här.
**Vår tolkning:** att Idonea bakar just där, att Jos har gillrat en fälla, att just det här huset föll, och Edes märke.

## Hur det är gjort

* `scripts/west` gör formen för varje stad, eftersom marken lutar i den som klättrar, och packar den med sina hinder:
  `blender --background --threads 2 --python scripts/west/write.py`. `ground.py` mäter marken först, och behövs bara om terrängen ändras.
* `src/city/west_field.rs` ritar den, ställer hindren, tänder elden och röken och säger var regnet slutar. `CATHEDRAL_NO_WEST=1` ritar inget av det.
* **Eldens ljus går bara utåt från eldstaden.** Ett ljus åt alla håll hade lyst på marken bakom skorstenen också.
* **Röken syns på kvällen:** ett ljus nere i pipan lyser på den underifrån. Det slocknar med röken efter klockan 21.
* **Man kan gå in.** I ruinen där muren är nött till ett varv, och upp i bron på fem block. Inget steg är högre än 20 cm i någon av städerna.
* **Arrendena är inhägnade.** Dit når ingen, och därför har bönstörar och purjo ingen kollision.
* **Marken:** spelet lägger gatsten till 9 m från gatans kant, även där det inte går någon. De fyra tomterna står därför i `scripts/gator/plots.tsv`, så
  att stenen och rännstenen slutar vid dem. Murarna står utanför gatan, och allt på marken räknas från jorden, 3,5 cm under gatan (`SOIL` i `place.py`).
* Inga nya materialsorter och inga nya texturer.

| Räknat | |
|---|---:|
| Trianglar, platsen | 37 225 |
| Trianglar, fronterna nära och på håll | 21 242 och 1 184 |
| Tillsammans nära (riktmärke 60 000) | 58 467 |
| Hinder | 70 |

## Vägarna

* **En genväg skärs av i båda städerna:** den raka linjen mellan (202; 283) och (195; 297). `stone_west_spur` går fri bredvid.
* **Smalast:** 5,2 m mellan bron och `omb_f0250`, 6,6 m på gatan förbi arrendena, 8,0 m förbi stängerna, 3,7 m mellan arrendena och Idoneas hus.
* Inget nytt hinder står närmare ett hus än 2,5 m. Ingen vagn går här (folk, 1163).

## Kvar

* Se det i spelet, dag, kväll och regn, i båda städerna, och mäta det.
* Näten bakas om av folk. **Röda tills dess:** `everybody_walks_round_what_stands_here`, `the_cut_collides_exactly_the_riser_and_the_bollards` (jämför stadens hinder
  med `collision_footprints.json`) och det långsamma `no_walkable_cell_is_solid`. `names_are_seen_along_the_streets_and_not_through_the_terraces` kan bli det.
* `scripts/gator/mask.py` körs efter bakningen (gator eller integr). Till dess växer kålen ur gatsten.
* Efter bakningen får två prov i `home_doors` nya tal, eftersom de räknar platserna i nätet: `src/smart_actors/home_doors/tests.rs` och
  `src/city/home_doors/tests.rs`.
* Taket i `the_city_is_drawn_in_fewer_corners_from_where_it_was_measured` berörs i vyn "The Cut", som ser hit genom husen på 617 meters håll.
