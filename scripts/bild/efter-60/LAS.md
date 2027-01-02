# Bilderna som prövar det som är rättat efter bygge 60

Inte körda. Sex körningar, 94 bilder, 38 minuter räknat plus starterna. Raderna har samma kolumner som `../natten-60/bilder.tsv`, så `natt.py` därifrån kan köra dem med den här mappen som `HERE`. Gör om dem med `python3 scripts/bild/efter-60/rader.py`.

Felen och deras bilder står i `scripts/bild/granskning-60.md` på `claude/project-thread-3ckfl1`.

| Bilder | Det här ska synas |
|---|---|
| `bradet-mitten`, `bradet-gatans-parti` | Alla tre fyrkanterna hela, också den högra halvan i den klättrande staden. Stenarna matta: ljusa, inte vita, och teglet mörkrött |
| `bradet-ringen`, `bradet-lagd`, `bradet-lyft` | Ringen på D6, och en sten där efteråt. `stone` siktade förut 4 cm fel på punkterna vid pollaren, så inget drag togs |
| `bradet-inte-din-tur` | En rad på skärmen som säger att det inte är ens tur |
| `bradet-lykta-hand`, `-over`, `-nere` | Teglet skiljer sig från gatan i lyktans sken |
| `ansikte-original-*` | Ansiktet har drag på 1,2 och 1,6 m. På 2,6 m är det som i `lykta-ansikte-3` från 60. Gatan bakom blir mörkare när någon står nära. Är det för mycket ska `FACE_M` i `src/lantern/rig.rs` sänkas |
| `ansikte-kalk-*`, `ansikte-glas-*` | Hudfärg, ingen brandorange mask. Röda kläder är kvar röda |
| `karta-kalk`, `karta-glas` | Namnen går att läsa. Jämför med `lyktan-stilar/karta-stil-2` och `karta-stil-3` från 60 |
| `oxen`, `fiolen`, `flojten`, `gittern`, `tamburinen` | Instrumenten har samma varma ljus som den som spelar |
| `elden`, `degen`, `kniven`, `disken`, `masken`, `kylkaret` | Detsamma för redskapen i köket och brygghuset. Är en bild svart stod kameran i en vägg: platserna är uträknade, inte prövade |

Lyssna också: inne på krogen ska det inte stå att en ståndhållare ropar ut sina varor.
