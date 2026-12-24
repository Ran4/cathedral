Status: 2026-12-24 · I develop sedan 39, med rättningar i 40. Sett i spelet i båda städerna.
Terrassernas sten, stenarna som griper in i varandra vid gatans kant och de starkare färgerna på vart
femte hus är skrivna till 42, med prov, men inte byggda. Farten mäts natten till 2026-12-25.

# M12 · Gator och puts

Bilds genomgång (leverans 508) säger att två saker drar ned hela staden mer än någon enskild plats:

1. **Marken mellan gata och hus är bar brun jord.** I loren går stenen ända fram till väggarna,
   sliten och ojämn, med rännsten, skräp, halm och pölar.
2. **Putsen är för ren och för lika.** Samma ljusa beige på nästan varje hus. I loren är den
   mörkare, fläckig och lagad, och inget hus har samma ton som grannen.

Facit: `the_cut_001.png`, `cinder_row_001.png` och `the_tallage_001.png` under
`lore/inspiration_images/places`. Portar, bodar, skärmtak och skyltar är nästa steg, inte det här.

## Marken

Jorden, gatstenen, torgens hällar och The Cut ritas som förut av samma nät på samma höjder. Det nya
är ett gemensamt material (`assets/shaders/street_ground.wgsl`) som för varje bildpunkt frågar en
karta över staden vad som ligger där. En gata går då i ett med marken bredvid sig, och kanten på
hennes nät syns inte.

Kartan (`assets/city/streets_level.ktx2` och `streets_terraces.ktx2`, en bildpunkt per halvmeter)
görs av `scripts/gator/mask.py` ur planen, dörrarna och terrassernas murar:

| Var | Vad som ligger där |
|---|---|
| Gator och gränder, ut till husen längs dem | grov gatsten |
| Framför portar, längs bodar och krogar, runt torgen, The Cuts bankar | hällar |
| The Cut | packad lera över gammal sten, med fyra hjulspår, i stället för ljus sand |
| Gångvägarna mellan husen, inne i kvarteren | gatsten, smalare än längs gatorna |
| Gårdar mer än 5,5–9 m från en gata, utanför stadsmuren | jord |
| Gatorna innanför stadsmuren | sten i mitten, jord på sidorna |

Där gatsten möter hällar är den högsta stenen av de två hel, så att de griper in i varandra upp till
en halv meter på var sida om nätets raka kant. Grundtonerna för gata, gård och torg står i shadern, och
gatans går över i gårdens tvärs över kanten.

Smuts och halm samlas längs väggar, i rännstenen vid gatans kant och i fickor, och gräs växer vid
väggfoten. Rännstenen vandrar och är igentrampad här och där. Pölar står i den och blir fler när det
regnar. Vått och natt följer bilds regler (leverans 500): materialet läser
samma värden som `weather/materials.rs` räknar fram för dagens gatsten och hällar.

## Putsen och timret

* **En ton per hus** ur husets id: gammal vit kalk, grädde, ockra, grå kalk, umbra, tegeldamm, sot
  och grön jord. Listan står i `src/city/gator.rs`. Ockra, tegel och grönt är de starka, på vart
  femte putsat hus. Ungefär var tredje hus är omskött: ljusare och nästan helt.
* **Väder på väggen** (`assets/shaders/walls.wgsl`): puts som släppt eller lagats, rinnmärken under
  fönster och takfot, stänk från gatan. Putsen släpper mest nedtill och där vatten rinner. Hur
  mycket beror på husets ålder, också ur dess id.
* **Timret** får träets ådring och fyra åldrar, från tjärat till silvergrått. I dag är det helt svart.
* **Taken** får sex toner, sot, mossa på de gamla och nylagda pannor här och där. Skiffern är
  gråare än förut.

## Terrasserna

I staden som klättrar har murarna, trapporna och räckena samma väder som husen:

* **Krön och trappor** är huggen sten utan målade fogar, för fogarna finns i nätet. Varje krönsten
  har sin egen ton. Trappor, kantstenar i gatan och stolparnas fötter är mörka av fötter.
* **Murarna** får stänk och smuts efter höjden över gatan på sin egen sida.
* **Räckena** är grå ek som husens timmer.

## Gränser

Inga höjder, noder, dörrar, kollisioner eller personer ändras, och `navigation.json` rörs inte. Båda
städerna. Inga nya ritanrop per hus, och högst 0,3 ms mer per bildruta i hela staden.

## Att se på det utan att bygga

`scripts/gator/look.py` ritar en gata med spelets två shaderfiler, utan fönster och grafikkort.

    uv run --script scripts/gator/paint.py --png KATALOG
    uv run --script scripts/gator/mask.py --png KATALOG
    LP_NUM_THREADS=2 uv run --script scripts/gator/look.py UT --tex KATALOG T08 T14

## Prov

`src/city/gator/tests.rs`: grannar skiljer sig, regnet rinner under varje fönster utan att väggen
får hål, varje vägg i båda städerna vet sin höjd över gatan, ådringen följer virket, kartorna
stämmer med gator, dörrar och hus, och materialen följer regn och natt.