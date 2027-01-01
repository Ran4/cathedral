# Överlämning · figurer · 2026-12-30

Folkets utseende: huvuden, kroppar, kläder, händer, hur de står och rör sig, saker i händerna, hundar, häst, oxar och vagn. **Inget är kvar att göra. Allt till och med kjolens foder är inne i bygge 54. Händerna, kjolarnas veck och knäna vid arbetet är byggda ovanpå 58 för bygge 59 och ska ses i spelet (sist i filen).**

## 1. Vad rollen äger

- **Specen är `features/implemented/figurerna.md`.** Där står hur allt är gjort, vad som medvetet lämnats och vad som ser sämst ut. Börja där.
- `scripts/figures/build_heads.py` gör `assets/figures/heads.bin` och `assets/textures/npc/heads/` och `hats.ktx2`. Formen i `field.py`, `surface.py`, `hair.py`, `hats.py`, målningen i `paint.py`, `hat_paint.py`. `measures.json` är mått ur porträtten (`trace_portraits.py`).
- `scripts/figures/build_bodies.py` gör `assets/figures/bodies.bin`, `assets/textures/npc/clothes/` och `skin.ktx2`. Snitten i `clothes.py`, målningen i `cloth_paint.py`, `skin_paint.py`, händerna i `hand.py`.
- `scripts/figures/thing_paint.py` målar sakerna i händerna. `ox_ware.py` skriver var kärlen står i The Hungry Ox (`body/seated/ware.rs`).
- `scripts/animals/` gör häst, oxar, vagn och lindebarn: `animals.bin`, `wagon.bin`, `child.bin` i `assets/figures/`.
- `src/smart_actors/body.rs` och `body/`: leder, ställningar, gång och arbete. Viktigast: `figures.rs` (läser och klipper kropparna), `heads.rs`, `idle_arms.rs` (armarna i vila), `footing.rs` (hur de står), `at_work.rs`, `loads.rs` (bördor), `seated.rs`, `wall_rest.rs` (vilar mot väggen).
- `src/smart_actors/hands.rs` och `hands/models/` (sakerna i händerna), `dogs.rs` och `dogs/`, `assets/shaders/clothes.wgsl`.

**Att packa om:** `blender --background --threads 2 --python scripts/figures/build_bodies.py -- --no-paint` tar under en halv minut. Utan `--no-paint` målas bilderna också, det tar några minuter. Blender 5.3.1 och programmet `zstd`. Skripten läser inget utanför repot, och samma källa ska ge samma byte. `.bin` och `.ktx2` ligger i Git LFS.

## 2. Läget

- Gren `vertical/t9-54`, `225015a0a68b75d30a33c999b09da1c49dd6ed0e`. Den är helt inne i `vertical/t0-bygge-54`, liksom alla äldre `vertical/t9-*`. Inget ligger oincheckat.
- **Byggt och provat:** hela sviten var grön 2026-12-30 på 54 med ändringen i (3 677 prov). **Sett i spelet:** allt till och med bygge 52, men inte det sista.
- Det sista är nackens ton per huvud och ett tak i kjolens foder. Kontrollera i spelet: någon i lång kjol nedifrån i stora trappan, 3–10 m bort (stegen får inte synas genom fållen), och någon som böjer sig över ett bord, på 30 cm håll (ingen skarv i nacken). Klädernas skuggare är ändrad, så fel färg på någons kläder eller hud fäller också.
- **Ett förslag utan svar:** låt de som bor vid de nya platserna vid muren (bygge 55) arbeta där. Grävandet finns (`dig` i `at_work.rs`), en rörelse vid en ugn finns inte.

## 5. Fällor

1. **Kod och `bodies.bin` hör ihop.** Ändras formatet, färgslagen eller måtten ska båda checkas in samtidigt.
2. **Triangelgränsen är nästan nådd:** 7 976 av 8 000 på nära håll. Nästa rad i ett plagg måste betalas med en annan.
3. **Antalet nät per person kostar tid i bildrutan, inte posen.** Lägg inte till nät. Inga nya materialsorter.
4. **Blender visar baksidor, spelet gör det inte.** Lita på `body/inside_out.rs`, inte på förhandsbilden.
5. **Flyttas huvudet eller nacken** ska allt som går dit räkna med `neck_gives`: `itch.rs`, `needle.rs`, `wall_rest/pose.rs`.
6. **Händerna vid borden är inpassade i millimeter.** Flyttas ett bord eller en vara hänger de i luften. Kör `ox_ware.py` igen om `scripts/hungry_ox/room.py` ändras.
7. **Bålen får inte vridas i vila,** för blickarna räknas från roten.
8. **Simuleringen säger aldrig att någon har stannat.** Den sista rörelsen har kvar sin fart, så fråga om det kommer nya.
9. **Blankt järn, hud och små glipor syns bara i spelet,** inte i förhandsbilder.
10. **Mina verktyg för förhandsbilder och räkningar ligger inte i repot** och följer inte med. Provens regler finns i Rust, så kör dem. `CATHEDRAL_BODY_LINEUP=6` ställer upp alla klädslag framför katedralen, men bilden kräver grafikkort.

## Att se i spelet till 59

Räknat, provat och sett i bilder ur spelets egna former (`scripts/figures/look.py`), inte i spelet:

- **Händerna** på 1 till 2 m: någon som står med händerna ihop, och någon som håller om ett skaft. Ingen skarv där fingrarna och
  tummen lämnar handen.
- **Kjolarna** i en folksamling, till exempel Wickmarket med 1 000 extra, och `CATHEDRAL_BODY_LINEUP=6`. Inget ben genom tyget när
  de går, och ingen kant som skär genom förklädet.
- **De som arbetar** i Cinder Row och hallarna, från sidan på 4 m: mjuka knän, fötterna still, inga knän i bordet. Spaden och städet
  är desamma som förut ovanför midjan.
- **Starten:** spelet syr nu fallen på 588 kroppar när det startar. I ett prov i molnet tar det 0,06 s till. Raden `[start]` säger vad
  det blir i spelet.
