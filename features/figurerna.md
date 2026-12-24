Status: 2026-12-24 · Pågår på grenen `vertical/t9-figurer`, arbetskopia `~/tmp/cathedralbevy/vertikalitet/t9-figurer`.
Inget i develop än.

# Figurerna ska se ut som människor

Användaren 2026-12-23: "karaktärerna ser fula ut (gjordes med en gammal opusmodell typ, whatever de
är fula). Gör så de ser mycket snyggare ut, proper modellerade (kanske med blender?) t.ex. är huvuden
nu typ utdragna sfärer med påklistrade ansikten liksom."

I dag (`src/smart_actors/body.rs`): huvudet är en äggform med ett målat porträtt projicerat framifrån,
kroppen är stela delar i leder, och händerna är klossar.

## Vad som ska komma

- **F1 Huvudet:** riktigt modellerat med näsa, ögonhålor, ögonlock, läppar, käke, öron och nacke. De 38
  porträtten i `assets/textures/npc` är bra och behålls, så att alla går att känna igen, men formen
  under dem följer varje ansikte. Hår, skägg och huvudbonader som egna former.
- **F2 Kroppen:** axlar, midja, knän och riktiga händer med fingrar. Kläder med fall, veck, skärp och
  fållar för varje klädslag. Barn, kvinnor, gamla och kraftiga ska ha egna proportioner.
- **F3 Folkmassan:** samma figurer på håll med färre trianglar, utan synliga hopp.
- **F4 Rörelsen:** mjuka leder i stället för delar som går isär, blinkningar och en mun som rör sig när
  någon talar.

## Krav

- Allt som figurerna redan kan ska fungera: gester, saker i händerna, haltande, sittande, blickar,
  fyllan, lyktor, bördor, barn på axlar, sorgkläder.
- Modellerna görs med skript i Blender som ligger i repot. Inget laddas ner. Binära filer i LFS.
- Inte långsammare än i dag med 1 000 extra invånare.
- Inga ändringar i simuleringen, och sparningar påverkas inte.
