# Mätplan: katedralen grövre på håll

Raderna går i en enda natt med resten av bygge 56: `scripts/bild/natten-56/KORPLAN.md`.

För en natt på Rasmus dator, **efter att bygge 55 är mätt och ligger i develop.** Omkring 75 minuter mätning, 10 minuter bilder och 10 för starten.
Tiderna är räknade, inget är kört. Den som kör behöver inte välja något: raderna står i `matning.tsv` och `bilder.tsv`.

**Frågan:** hur mycket fortare blir bildrutan när katedralen ritas med 236 000 trianglar i stället för 529 000 på mer än 250 meters håll, och syns det?

## Så körs den

Raderna har samma kolumner som natten för bygge 55, så dess skript kan köra dem. De ligger i `scripts/bild/natten-55/` på
`claude/project-thread-3ckfl1` (`e398b397`), om de inte är i develop än. Reglerna i `KORPLAN.md` där gäller också här: allt genom byggtjänsten, inget
spel när någon sitter vid datorn, inget raderas.

1. **Kopiera** `matning.tsv`, `matkameror.tsv` och `bilder.tsv` härifrån över filerna med samma namn i den mappen. Ändra tre saker i `natt.py`:
   `SHA["55"]` till det bygge som ska mätas (programmet heter 55 i raderna, och 54 behövs inte), `NIGHT` till en ny mapp, för annars tror skriptet att
   varven redan är körda, och 4 till 8 varv i `fart`.
2. **Bygg** i release: `natt.py bygg`. Ett bygge räcker, för allt jämförs med spakar i samma program.
3. **Mät:** `natt.py fart`. Release, 1920x1080, `CATHEDRAL_PERF=1`, 1 000 extra invånare, den klättrande staden från klockan 12, vartannat varv
   baklänges. Efter varje varv skriver skriptet att `las.py` föll. Det är väntat, för den läsaren kan bara raderna för 55. Läs med
   `python3 scripts/perf_places.py UT/fart` i stället. Den skriver också hörnen, som ska stämma med tabellen nedan (tre hörn per triangel).
4. **Starten:** tre kalla och tre varma starter av `nu` och `fin-kyrka` med `wait-online; sleep 6; quit`, läst med `scripts/perf_start.py`.
5. **Fotografera:** `natt.py bilder 1`, 72 bilder. `grov` och `fin` har samma kameror och läggs bredvid varandra.

Åtta varv behövs. Skillnaden är liten, och fyra varv räckte inte för taken: de såg först ut att kosta 0,5 ms och kostade 0,0 och 0,2.

| Rad | Spak | Vad den är |
|---|---|---|
| `nu` | ingen | spelet som det är |
| `fin-kyrka` | `CATHEDRAL_FINE_EVERYWHERE=3` | katedralen fint huggen på alla håll, och ställningen, som i 55 |
| `glesa-vaggar` | `CATHEDRAL_FAR_WALLS=1` | husens väggar utan rinnmärkena under fönstren bortom 190 m. Spaken har funnits länge och är aldrig mätt |

## Vad som väntas

Räknat ur formerna, inte mätt. Priset är 0,105 ms per miljon hörn i ett pass, ur mätningen av formerna på håll i bygge 47.

| Kamera | Trianglar i sikte, `nu` mot `fin-kyrka` | I skuggkartorna | Väntad skillnad |
|---|---:|---:|---:|
| `himlen` | 530 924 mot 530 924 | 2 133 814 mot 2 133 814 | 0,00 ms |
| `wickmarket` | 2 838 859 mot 3 152 058 | 5 541 545 mot 5 996 503 | 0,24 ms |
| `cut` | 1 958 197 mot 2 271 396 | 5 647 327 mot 6 082 047 | 0,24 ms |
| `vaster` | 2 468 920 mot 2 782 119 | 5 763 181 mot 6 197 901 | 0,24 ms |
| `hojden` | 2 816 247 mot 3 129 446 | 4 682 198 mot 5 137 156 | 0,24 ms |
| `gradine` | 758 273 mot 758 273 | 5 246 740 mot 5 246 740 | 0,00 ms |

* **`gradine` är kontrollen:** där står man närmare än 250 m, så skillnaden ska vara noll. Är den inte det har datorn stört mätningen.
* **`himlen` ser rakt upp intill kyrkan.** Också där ska skillnaden vara noll, för kyrkan är närmare än 250 m.

## Så döms den

* **Farten:** `nu` ska vara minst lika snabb som `fin-kyrka` på varje kamera, inom felet. Då är målet nått, för poängen är platsen åt nya saker och inte
  farten. Är `nu` långsammare någonstans: skriv var, och lägg inte in
  det i develop förrän någon har läst loggen.
* **Starten:** högst 0,1 s längre. Kyrkan huggs två gånger, men samtidigt på två trådar.
* **`glesa-vaggar`:** är den minst 0,1 ms snabbare på Wickmarket eller i The Cut är den värd att slå på för alla. Annars tas spaken och
  `without_runs` i `src/city/gator.rs` bort.
* **Bilderna:** `grov` och `fin` ska inte gå att skilja i full storlek. Titta på krönens blommor, rosens spröjs, blindbågarna och helgonen, i lågt ljus på
  morgonen och kvällen. `byte_*_fore` och `byte_*_efter` är tagna på var sida om bytet, nedanför den stora trappan och väster om kyrkan.
* **Till fots:** gå en gång från Wickmarket upp mot kyrkan. Bytet sker på en gång, omkring 250 m från kyrkans mitt. Syns det ett ryck är det ett nej.
