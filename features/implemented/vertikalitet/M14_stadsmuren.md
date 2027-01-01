Status: 2026-12-31 · **Klar i develop (bygge 54).** Godkänd i spelet i båda städerna, och 0,2 ms snabbare vid muren än de gamla lådorna.

# M14 · Stadsmuren och dess torn

Muren är 3 km lång och 14 m hög, och har 24 fristående torn. I dag är den släta lådor i en enda ljus sten. Den syns mer än man tror:
längs de fyra gatorna innanför är det i mitten 10 till 21 m till närmaste hus, så muren är hela den ena sidan av gatan.

Den får portarnas sten (M13) och samma delar. **Inga nya hinder, inga ändrade mått:** det som stoppar en kropp går 48 cm utanför muren
och precis i tornens yta, och allt nytt ryms där eller sitter högre än 1,81 m.

## Vad hela muren får

| Del | Varför (loren) |
|---|---|
| Sten från många lagningar, tolv till fyrtio meter åt gången, i trappsteg där den ena möter den andra | "Stone changes at repair campaigns" (`lore/places/03_new_places_and_infrastructure.md`) |
| Hagelgropar och omlagda skift högst upp, aldrig nertill | "Hammering history belongs above eye level" (`00_city_plan.md`) |
| Bröstvärn mot landet, med krön som murats igen och några som fattas | "Old crenellations may be filled" (03) |
| Sockel, strävpelare med ett steg, kragstenar under vaktgången, hål efter murarnas ställningar | byggteknik, loren säger inget |
| Torn som inte är lika: grund av gråsten eller inte, gluggar i en eller två rader. Hörntornen är äldst | "Foundation, repair date, roof, stair, and attached use differ. None receives a grand proper name" (03) |

**Ingen vakt går däruppe.** Gången har ingen trappa i spelet, så tecknen på vakt är saker och inte folk. (Från bygge 61 går det att gå där uppe mellan Stone Gate och
tornet vid Harne Gate, och där går en vakt: `features/uppe_pa_stadsmuren.md`.)

## Ett eget drag per sträcka

| Kant | Sträcka | Draget | Vem och varför | Läst eller gissat |
|---:|---|---|---|---|
| 0 | nordvästra hörnet till Stone Gate | **Coswalds bräsch:** skiften som hänger inåt mot en punkt, lagda i brådska av allt som fanns, med murarmärken och ett mynt i första skiftet | "In the old siege the wall was breached by engines"; "the breach-stones carry true masons' marks; the lodge disputes two"; "the coin a mason sets in the first course" (`lives_of_the_saints.md`) | platsen är gissad |
| 0 | nordvästra hörnet, z 302 till 213 | **Arrendena:** åtta päronträd på spaljé mot muren, två i var sin av fyra täppor i M15B. Bikuporna som fanns i förslaget är borta, för tally har bina (1221) | "Small productive gardens survive along the inner wall … They are narrow leases" (00). Solen når den här muren från klockan 12, och den västra aldrig (1165) | päronen är gissade |
| 1 | norra muren | **Mönstringens mur:** tre övningstavlor av kalk, och tre spjutspetsar som sitter kvar alldeles för högt upp | Alla femton i milisen bor här. Rohese Bram (`p00a4`) har målet "Find three missing muster spearheads" | att de sitter i muren är gissat, och det svarar på hennes mål. Orkestratorn sa ja 2026-12-30 (1214) |
| 2 | nordöstra hörnet | **Tak över vaktgången,** med skyddsgångarna av trä staplade under | "wall walks roofed in exposed stretches, and timber hoardings stored rather than permanently mounted" (03) | platsen är gissad |
| 3 | östra muren, x −220 | **Den igenmurade vattenbågen,** där The Cut lämnade staden, med spår efter luckan och skift som sjunkit 20 cm | "multiple heavy arches, blocked side apertures, worn lifting grooves" (`02_canonical_gazetteer.md`, om slussen); The Cut fylldes F.363–369 | att bågen syns i muren är gissat |
| 4 | Reed Postern till River Gate | **Flodlinjerna:** tre linjer av salt på olika höjd, den högsta i brösthöjd, och slam som tonar ut uppåt | "a work entrance in flood-scarred masonry" (03); "Flood history belongs below waist height"; floder F.204, F.323, F.362 | att de går längs hela sträckan är gissat |
| 5 | River Gate västerut | **Det gamla Stone House:** kalken, bjälkhålen, taklinjen och två igenmurade fönster efter huset som revs, dagstreck, och gången bredvid som stängdes | "the ward hands closed the passage beside it … The old shell still stands by the water" (`secular_government.md`), F.415 | att det lutade sig mot muren är gissat |
| 6 | västra muren | inget eget: slät mellan x 140 och 184, där stöttorna från muren till husen kommer i bygge 55 (M15B plats 4) | | |

## Hur det görs

* `scripts/wall`: `wall_plan.py` räknar facken och tornen med spelets egna regler (354 fack, 24 torn), `wall_parts.py` är stenen,
  `wall_traits.py` de sju dragen och `wall_build.py` bitarna. En bit är åtta fack, omkring 64 m.
* Höjderna räknas från murens egen linje. I den klättrande staden lyfts varje hörn så som facket lutar (högst 5,6 %), i den platta inte alls.
* Den enkla formen tar över på håll från början. Den har kvar siluetten: krönen, taket och tornen.
* Den gamla stenen ritas inte längre. Gången, tornens tak och alla hinder är orörda.
* Muren vid Wool Gate i `gates.bin` (1140) är borttagen igen, för den är en del av det här.
* Tornet vid Reed Postern (`gate_reed_1`) har murens sten och inget eget, för annars står en blek låda bredvid. Staden hänger fönstren, dörren och taket som förut.
* En lagning av gråsten slutar i trappsteg, ett skift i taget, och murens egna stenar går in i den. Ingen sten är avskuren (1221).
* De tre spjutspetsarna är bara form: inget att ta, och ingen regel. Bröstvärnet uppe på gången stoppar ingen, för dit når bara den som flyger. (Från bygge 60 stoppar det, på biten som går att gå på.)
* Där muren slutar vid en port har den en gavel med hörnkedjor. Muren är ihålig, så utan den ser man in i den.
* Den enkla formen får sitt ljus av den nära, medelvärdet över några meter. Tornens gluggar och strävpelarna finns i båda.
* `CATHEDRAL_OLD_WALL=1` ritar de gamla lådorna, för att mäta och jämföra.
* Filen packas med `blender --background --threads 2 --python scripts/wall/wall_pack.py` till `assets/places/wall.bin`.
