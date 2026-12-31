# Mätplan: katedralen grövre på håll

För en natt på Rasmus dator, **efter att bygge 55 är mätt och ligger i develop.** Omkring 75 minuter mätning, 10 minuter bilder och 10 för starten.
Tiderna är räknade, inget är kört. Den som kör behöver inte välja något: raderna står i `matning.tsv` och `bilder.tsv`.

**Frågan:** hur mycket fortare blir bildrutan när katedralen ritas med 236 000 trianglar i stället för 529 000 på mer än 250 meters håll, och syns det?

## Så körs den

Raderna har samma kolumner som `scripts/bild/natten-55/matning.tsv`, så nattens skript från bygge 55 (`natt.py`, `skicka.sh`) kan ta dem:
byt SHA i `natt.py`, peka `fart` på `scripts/afar/matning.tsv` och kameralistan på `scripts/afar/matkameror.tsv`. Finns de inte i develop
än ligger de på `claude/project-thread-3ckfl1` (`e398b397`). Reglerna i dess `KORPLAN.md` gäller också här: allt genom byggtjänsten, inget spel
när någon sitter vid datorn, inget raderas.

1. **Bygg** den här grenens SHA i release. Bara ett bygge behövs, för allt jämförs med spakar i samma program.
2. **Mät** de tre raderna i `matning.tsv`, åtta varv, vartannat baklänges, ensamma i tjänsten (`measure-`). Release, 1920x1080,
   `CATHEDRAL_PERF=1`, `CATHEDRAL_EXTRA_NPCS=1000`, den klättrande staden, från klockan 12.
3. **Starten:** tre kalla och tre varma starter av `nu` och `fin-kyrka` med `wait-online; sleep 6; quit`, läst med `scripts/perf_start.py`.
4. **Fotografera** raderna i `bilder.tsv`, 52 bilder. `grov` och `fin` har samma kameror och läggs bredvid varandra.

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
@TABELL@

* **`gradine` är kontrollen:** där står man närmare än 250 m, så skillnaden ska vara noll. Är den inte det har datorn stört mätningen.
* **`himlen` ser rakt upp** och ritar nästan inget. Också där ska skillnaden vara nära noll.

## Så döms den

* **Farten:** `nu` ska vara minst lika snabb som `fin-kyrka` på varje kamera, inom felet. Då är målet nått, för poängen är platsen åt nya saker och inte
  farten. Är `nu` långsammare någonstans: skriv var, och låt spaken stå på tills någon har läst loggen.
* **Starten:** högst 0,1 s längre. Kyrkan huggs två gånger, men samtidigt på två trådar.
* **`glesa-vaggar`:** är den minst 0,1 ms snabbare på Wickmarket eller i The Cut är den värd att slå på för alla. Annars tas spaken och
  `without_runs` i `src/city/gator.rs` bort.
* **Bilderna:** `grov` och `fin` ska inte gå att skilja i full storlek. Titta på krönens blommor, rosens spröjs, blindbågarna och helgonen, i lågt ljus på
  morgonen och kvällen. `byte_fore` och `byte_efter` är tagna på var sida om bytet i foten av den stora trappan.
* **Till fots:** gå en gång från Wickmarket upp mot kyrkan. Bytet sker på en gång, omkring 250 m från kyrkans mitt. Syns det ett ryck är det ett nej.
