# Verktygen till murens fot i söder, väster och nordväst (M15B)

Formen ligger i `scripts/tally/wallfoot_south.py`, sträckorna i `SOUTH_WALL` i `scripts/tally/streets.py`. Här finns det som prövar och ritar dem. Allt körs från repots rot.

```sh
scripts/murfot_soder/allt.sh                          # alla prov, omkring fyra minuter, utan Blender
R="uv run --no-project --with numpy --with scipy --with shapely --with pillow python -B"
$R scripts/coswald/paint.py --png /tmp/murfot_soder/tex   # en gång: ek, sten och tegel till ritaren
$R scripts/tally/paint.py --png /tmp/murfot_soder/tex     # en gång: säckväven
$R scripts/gator/paint.py --only wall_stone --only-png --png /tmp/murfot_soder/tex   # en gång: husens sten, så att fältstenen får spelets färg
$R scripts/murfot_soder/marknat.py                        # en gång: marken i den klättrande staden
$R scripts/murfot_soder/fort.py wall_river /tmp/a.jpg 'S-07=-336,-58.3,180,3,55'   # snabb bild utan Blender, 10 sekunder
scripts/murfot_soder/lista.sh wall_river --draft      # packar som utkast och ritar i Blender, omkring två minuter
scripts/murfot_soder/lista.sh wall_river hel          # packar på riktigt, för leveransen
$R scripts/murfot_soder/provrader.py                  # raderna till PLACES i src/city/fronts/tests.rs
```

| Fil | Prövar eller gör |
|---|---|
| `ratt.py` | trianglar (15 000 nära, 1 000 på håll), högst 45 m från mitten, färg högst 4 |
| `stoppar.py` | att varje hörn mellan 0,22 och 2,58 m har ett hinder |
| `svavar.py` | delar som slutar strax över jorden. Brädändar i virke och vedträn är falska träffar |
| `farg.py`, `vand.py` | färg över 4 som filen kapar, och ytor vända åt fel håll |
| `tak.py`, `krock.py` | regntaken, och murens pelare (`indata/pelare.json`) |
| `gang.py` | hinder närmare gånglinjerna än nätet tillåter. **65 och 61 träffar är väntat tills nätet är bakat om** |
| `ingang.py`, `vagarna.py` | att man går in genom grindarna, och att Rust-provets vägar går fria |
| `ytor.py`, `band.py` | raderna till `scripts/gator/plots.tsv`, och vad som står på gatans eget band |
| `personer.py` | hela rollistans startplatser mot hindren |
| `husets_sten.py` | hur mycket spelet färgar om fältstenen för varje sträcka |
| `hinderlista.py` | `indata/hinder-55-soder-form.tsv`, hindren till den som bakar gångnätet |
| `forslagsblad.py` | bildbladet, av bilderna i `MURFOT_UT/bilder` |

**`u`** är meter längs muren från hörnet där sidan börjar, **`d`** meter in från murens insida. En vy är `namn=x,z,yaw,pitch,bildvinkel`; yaw 0 ser mot −z och yaw 180 mot +z.

**På en ny maskin** räcker `git lfs pull --include="assets/textures/ombreval_*.png,assets/places/market.bin"`, omkring 35 MB, för att rita. Med fyra
kärnor tar en sträcka omkring en minut. Finns `wall_stone_0.png` bland de målade bilderna skickar `rita.sh` den till `look.py --stone`: då har
fältstenen husens bild och husets ton, som i spelet. Utan den blir den för blå, för `its_own_stone` räknar bort tonen.
