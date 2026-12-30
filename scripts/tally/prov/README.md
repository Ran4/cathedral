# Prov och räkningar till fronterna och kyrkans gård

Små speglar av proven i `src/city/fronts/tests.rs`, så att man ser ett fel innan spelet byggs. De läser de packade filerna i
`assets/places` eller bygger näten med `fronts.build`. Bilder hamnar i `ut/`, som git inte ser.

```sh
P="uv run --no-project --with numpy --with pillow python -B"
$P scripts/tally/prov/regler.py GATA        # talen till Rules i fronts/tests.rs, ur den packade filen
$P scripts/tally/prov/uppesitt.py [GATA]    # hur många som sitter uppe sent, gata för gata. Ger talet i window_candles/tests.rs
$P scripts/tally/prov/hal_prov.py           # ser man himmel genom gavlarna bakifrån
$P scripts/tally/prov/former.py [GATA]      # den enkla formen mot den nära: vad som saknas och hur ljus den är
$P scripts/tally/prov/stoppar.py            # kyrkans gård: står något utanför hindren
$P scripts/tally/prov/fritt.py              # kyrkans gård: går vägarna in och runt
$P scripts/tally/prov/gard_byte.py          # byter gårdarna form långt nog bort
$P scripts/tally/prov/hinder.py             # skriver indata/hinder-kyrkans-gard.tsv
$P scripts/tally/prov/samma.py SCRIPTS_TALLY GATA…   # en summa per gata: samma före och efter en ändring i verktyget?
$P scripts/tally/prov/snabbvy.py UT namn=x,z,yaw,pitch,vinkel   # bild utan Blender på några sekunder. GATA=a,b väljer gator
uv run scripts/tally/prov/hojder.py UT.npz X0 Z0 X1 Z1          # markens höjder till look.py --ground
```

`../indata` har bilderna till `look.py --tex`, höjderna för nordöstra hörnet (x 170 till 330, z −330 till −160), kamerorna och listan över gårdens hinder.
