# Tally Bridge och Tallage

Formen till bron, tullens torn, magasinets lofter, vågen med sin bod, varorna och oket. Specen är
`features/implemented/vertikalitet/M7A_tallage_tally_cut.md`.

| Fil | Vad |
|---|---|
| `kit.py` | Verktygen: balkar, stenar, rep, hjul, murar och valv. Bygger på `scripts/coswald/kit.py` |
| `frame.py` | Korsvirke, fönster, svalgångar, tak och skorstenar |
| `bridge.py` | Bron, pelaren, tornet och lofterna |
| `square.py` | Vågen, vågboden, varorna och oket. Oxarna själva är `src/smart_actors/oxen.rs` |
| `form.py` | Sätter ihop allt och skriver ut hur många trianglar varje material har |
| `pack.py` | Lägger skugga i hörnens färg och skriver `assets/places/tally.bin` |
| `paint.py` | Målar balarnas väv |
| `fronts.py` | Fronterna som husen bär ut över sin gata: våningar av ek och puts, gavlar, bodar, portar, markiser och lyftbommar. Filen känner ingen plats |
| `streets.py` | En tabell per gata: husen, måtten och det som hänger där. The Cut (`M7A_the_cut.md`) och tre gator i öster (`M5A_ostra_husrader.md`) |
| `chapter.py` | Det som husen runt Gradine har mer än andra: knoppar, bågar, spiror, fanor och en griffeltavla (`M1A_husformer.md`) |
| `sides.py` | Några bjälkar på de släta väggarna bredvid en front |
| `trades.py` | Det som hänger under första våningen och visar vad de som bor där lever av |
| `lanterns.py` | Var gatornas lyktor hänger, till `assets/places/lanterns.tsv` |
| `stock.py` | Varorna i de bodar som har en lykta: bröd, tyg, krus, ostar, tenn och frukt. De andra bodarna har kvar några mörka krukor |
| `banners.py` | Fanorna längs stora trappan på Bellday, till `assets/places/stair_banners.bin` (`M1D_fanorna_vid_trappan.md`) |
| `far.py` | Samma fronter så som man ser dem på håll, med en tiondel av trianglarna. Den tar över tvärt, så den ska vara lika ljus som den nära: `SEEN` är uppmätt |
| `lane.py` | Köpmannens lyfthus och tvätterskans torkgalleri i gränden på muren (`M5B_sodra_gardar.md`) |
| `slip.py` | Rökloftet, torkloftet, stängerna och kärran på Maren's Slip (`M5B_sodra_gardar.md`) |
| `northside.py` | Mössorna, benet, lapptäcket, skorna, lapparna, ostarna och det andra som bara en bor bakom, på bågen och ringgatan i norr och öster (`M10A_norra_portstrak.md`) |
| `precinct.py` | Det egna som sexton hus runt katedralen och mot Tallage har: klockhjulet, ljusen, altarskåpet, rocken, kritpilarna (`M1E_runt_katedralen.md`) |
| `eastside.py` | Soluret, händerna, gåsen, nätet, höskullen, uppslaget, korgarna, knappen, draken, larmbrädan, de målade rutorna och seglet över gatan i öster, in mot muren (`features/implemented/vertikalitet/M5D_ostra_muren.md`) |
| `sixlanes.py` | Lejonet, armarna, korgen, trådrullen, gäddan och de andra sex sakerna som bara en bor bakom, i sex gränder mellan kvarteren (`M17_sex_grander.md`) |
| `cartway.py` | Det som de boende har vid River Cartway och på gården bakom tullmagasinet: sängkläder, rep, vaktens handrep, köpmannens varor (`M5B_sodra_gardar.md`) |
| `parish.py` | Runt den lilla kyrkan i nordost: muren med bikuporna, grinden med tak, äppelträdet, vedskjulet och de två murarna om en remsa som ingen äger (`M5D_kyrkans_gard.md`). Räknar i kartans mått, med marken ur `ground/parish_close.json` |
| `ways.py` | Väggarna i de täckta gångar som går mellan två hus med front |
| `ground.py` | Mäter marken framför husen i den klättrande staden och skriver `ground/GATA.json` |
| `market.py` | Frukten, ostarna och vaxet på stadens gemensamma stånd (`src/city/market_stalls.rs`). Packas med `pack.py -- --market` till `assets/places/market.bin` |
| `look.py` | Ritar platsen i Blender med spelets ljus, utan att bygga spelet |
| `feet.py` | Tar ner fötterna på det som står bredvid gatan, där jorden ligger lägre än planens mark |
| `prov/` | Små speglar av proven i Rust, och `hojder.py` som gör höjdfilen till `--ground`. Se `prov/README.md` |
| `indata/` | Bilderna till `--tex`, höjderna i nordöstra hörnet, kameror och listan över gårdens hinder |

```sh
blender --background --threads 2 --python scripts/tally/pack.py               # --draft går fortare, för en första titt
blender --background --threads 2 --python scripts/tally/look.py -- UTMAPP lore tallage --sun evening --tex TEXTURMAPP
```

`TEXTURMAPP` är `scripts/tally/indata` och har PNG-kopior av `coswald_stone`, `coswald_oak`, `coswald_tile` och `tally_sacking` med reliefer. Den sista
skrivs av `paint.py --png TEXTURMAPP`, och utan `--png` blir det `.ktx2` till spelet. Checka in `tally.bin` och `.ktx2`
först när de levereras.

**Rita alltid i båda städerna,** med `--city terraces --ground HÖJDER.npz` först. Den klättrande är spelets förval, och där
ligger husen olika högt: det som följer ett hus kan inte ställas på torgets höjd.

`look.py` har också `--around METER` (hur långt från vägen husen ritas), `--bellday yes` (fanorna vid stora trappan) och `--church MAPP`
(katedralen, ur de nät som dess byggare har skrivit ut ur sin källa).

**En gata som är nära sitt tak** har `full=True` i `streets.py`. Då utelämnas ytor som ligger tätt mot andra (`bury` i `pack.py`), och bara
facket under lyktan får nya varor. Två brädor på var sida om en springa skulle ta bort varandras sidor. Det får de bara om något annat stänger
springan inom 30 cm, som den mörka skivan bakom ett stånd. Annars ser man förbi dem, och då är sidorna kvar. Det gäller The Cut, `east_cut_to_bell` och Harne Road.

Flyttas vågens arm ska `PIVOT` ändras på tre ställen: `square.py`, `look.py` och `src/city/tally.rs`. Där står också
skorstenarnas mynningar, lyktorna och takens höjder, och proven i `src/city/tally/tests.rs` håller dem mot formen.

## En ny gata med fronter

0. Slå upp vem som bor i husen. Ett till tre av dem får sin form av det (regeln i `M5A_ostra_husrader.md`).
1. Lägg en rad i `STREETS` i `streets.py`: varje hus med numret på den vägg som är gatans, och måtten. `kept` ska ha allt som
   staden redan hänger på väggarna där.
   Är filen bara en del av en väg i planen ska `road` ha vägens namn. `dyes` ger en markis ränder i två färger, `spanned` hänger något från hus till hus,
   och ett tredje tal i `oriels` säger var längs huset burspråket sitter. En fil får inte heta `wall_…`: så heter det vid murens fot, och det slutar ritas på 450 m.
2. `uv run scripts/tally/ground.py GATA` mäter marken.
3. `uv run --no-project --with numpy python scripts/tally/fronts.py GATA` skriver ut antalet trianglar och vad som bryter mot
   reglerna. Raderna `WRONG` ska vara borta.
4. `pack.py -- --fronts GATA --draft` och sedan `look.py -- UTMAPP on-40 back-90 up-60 --street GATA` ritar den. `on-40` står
   40 meter in på vägen och ser framåt. Rött i bilden är där man ser in genom hålet bakom fronten.
   Har bara `far.py` ändrats räcker `pack.py -- --fronts GATA --far`: den byter de enkla formerna i filen och låter allt annat vara, på några sekunder.
   **Efter en hel packning:** `uv run scripts/tally/feet.py GATA`. Jorden bredvid en gata ligger i spelet 3,5 cm under planens mark, så det som står där svävar annars.
5. `pack.py -- --fronts GATA` skriver filen till spelet. Lägg sedan gatan i `STREETS` i `src/city/fronts.rs` och i
   `RULES` i dess prov.

`CATHEDRAL_NO_FRONTS=harne_road,the_cut` bygger de gatorna som om de inte hade fronter, och `all` alla. Så mäts var och en för
sig.
