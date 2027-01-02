# Bild: så döms en bild av staden

Rollen "bild" säger ja eller nej till varje plats innan den går till `develop`. Här ligger måttstocken, kamerorna och tre
små verktyg. **Inget här kräver grafikkort.** Bilderna ur spelet gör det, och dem tar den som har ett.

## Så gör man

1. **Titta först, mät sedan.** Lägg hela omgången på ark (`ark.py`), högst 24 bilder per ark. Öppna sedan de misstänkta och
   minst fyra till i full storlek. På ett ark missar man flisor, svarta ytor och prickmönster.
2. **Jämför med samma kamera i förra bygget** och med loren (`lore/places`, `lore/inspiration_images`, `docs/reference_image.png`).
3. **Mät det som ser fel ut** mot något bredvid i samma bild (`mat.py`). En färg för sig säger inget.
4. **Leta orsaken i koden och ge ett färdigt tal.** Pröva talet på bilden (`ton.py`) innan du skickar det.
5. **Döm plats för plats,** så att en underkänd plats inte håller de andra. Småsaker och gamla fel får en ägare och nästa version.
6. **Skriv vad du har sett, vad du har räknat och vad du inte vet.** Säg aldrig att en bild är sedd om den inte är öppnad.

## Det här fäller en bild

- Himmel eller hål genom hus, tak, mur eller mark. Något som svävar, eller som står i en vägg eller i marken.
- Flisor, flimmer, prickmönster, eller ett synligt hopp när formen byter på håll (gatorna 90 till 120 m).
- Helt svarta eller helt vita ytor, bjärta färger, eller något som lyser på natten utan att vara tänt.
- **Natt:** marken ska ligga omkring 12 till 25 av 255. Lägre går inte att läsa, högre är inte natt. Inget otänt får vara ljusare än
  vägen bredvid.
- **Dag i skugga:** marken klart mörkare än putsen i skugga, och högst hälften av putsen i sol.
- **Himlen:** en vågrät linje, en ring, en kant eller två solar.
- **Regn:** pölar eller golv som ser ut som snö, eller regn som faller under ett tak.
- **Folk:** hattar som svävar, glipor i axlar, någon som står i en tunna, två grannar som är lika.
- **Platsen går inte att känna igen** i ögonhöjd från de håll man kommer, eller två platser har samma idé.

En bild ska hålla i **båda städerna** (`terraces` och `level`), på dagen, kvällen och natten, och i regn.

## Kamerorna

| Fil | Vad |
|---|---|
| `indata/alltid.tsv` | **de 18 som alltid ska med.** Lägg till de egna för platsen som är ny |
| `indata/korningar.tsv` | 184 hela körningar från bygge 48 till 54, med 1 104 kameror. Sista kolumnen går rakt in i `CATHEDRAL_DRIVE` |
| `indata/kameror-55.tsv`, `indata/dis-55.tsv`, `indata/korningar-55.tsv` | bygge 55: 213 lägen, disets 14 körningar med och utan spakarna, och de 33 färdiga körningarna, gjorda av `korningar55.py`. Domen står i `granskning-55.md` |
| `indata/nacke-nara.tsv` | en körning, tolv bilder: fyra som böjer sig över sitt arbete, 45 och 80 cm bort. Ingen ljus kant eller springa får synas där halsen går ner i kragen. Inte körd än |
| `natten-56/` | natten med bygge 56: en körplan för portarna på natten, tyget, stilarna, katedralen på håll, nacken och gatan mot Wickmarket, med mätningen mot 55. **Körs inte:** `natten-58/` tar dess bilder. Tabellen över vad som ska synas gäller |
| `natten-57/` | natten med bygge 57: de sexton nya filerna med fronter, småfelen ur `granskning-55.md` och mätningen mot 56. `kameror.tsv` har varje läge och vad det visar, **Körs inte:** `natten-58/` tar dess bilder. Tabellerna och `kameror.tsv` gäller |
| `natten-58/` | en gemensam natt för 56, 57 och 58, tagen på bygge 58. **Körs inte:** `natten-59/` tar dess bilder, rad för rad |
| `natten-59/` | **en gemensam natt för 56 till 59,** tagen på bygge 59: en körplan, en mätning mot 55 som själv tar reda på vilket bygge en sämre fart kommer från, och 1 068 bilder i tre delar med det viktigaste först. `kameror.tsv` har lägena för det nya i 59. Inte körd än, och ska inte köras före 55 |
| `natten-60/` | natten med bygge 60: 60 mot 59 på tretton ställen, vad lyktan, dess skuggor, kartan och korpdrömmen kostar, och 304 bilder av brädet, kartan, lyktan, bandet, vevliran, det egna rummet och drömmen. Mätt mot 59 natten till 2 januari 2027: +0,80 ms i mitten |
| `natten-vyer/` | en kort mätning, 23 minuter: vad de sex skuggvyerna av spelarens lykta kostade i 60, och om något mer är kvar mot 59. Går på skripten i `natten-60/`. Inte körd än |
| `indata/facit/` | tolv bilder ur spelet i 53 och 54: så här bra ska det vara, och två tomma gator som 55 ska rätta |

- `tp x y z yaw pitch`: `y` är höjden över gatan, och 0,91 till 0,95 är ögonhöjd. Yaw 0 ser mot −Z (öster), 90 mot −X (söder), 180 mot +Z
  (väster) och −90 mot +X (norr).
- **Kontor och dag** är `start_office` och `start_day` i spelets `config.ron`. En speltimme är 150 s på 1×.
- **Klockslag:** dag 12:00. Kväll 19:30 till 20:55, för gatlyktorna släcks klockan 21. Natt 23:30.
- **Dag 2 börjar våt.** För torra gator: låt ett dygn gå på 60× (`key KeyT` två gånger), eller börja på dag 3.
- **Folk:** ta gatorna både med 0 och 1 000 extra (`CATHEDRAL_EXTRA_NPCS`). Användaren spelar med 1 000.
- Storleken är 1920×1080 (`CATHEDRAL_DRIVE_RES`).

## Verktygen

```sh
uv run scripts/bild/ark.py ark.jpg --kolumner 3 "före@a.png" "efter@b.png"
uv run scripts/bild/mat.py --yta mur=0.76,0.57,0.81,0.64 --yta hus=0.34,0.53,0.38,0.57 bild.png
uv run scripts/bild/ton.py in.png ut.png --faktor 0.80,0.93,1.20 --yta 0.63,0.56 0.88,0.55 1,0.53 1,0.71 0.63,0.63
```

En yta anges i andelar av bilden. Faktorn gäller **linjärt ljus**: 0,6 på skärmen är ungefär 0,35 i koden.

## Döma utan grafikkort

- **Förslag:** `look.py` i platsens mapp ritar med Blender Cycles på processorn. Det räcker för form, siluett, läge och för att
  jämföra före och efter från samma kamera.
- **Det Blender inte visar,** och som därför aldrig godkänns där: hål bakifrån (Blender ritar baksidor, spelet hoppar över dem),
  dimman, natten, regnet, röken, folk, grannhusens riktiga tak och fönster, och **stenens färg**: fältstenen är gulare i spelet.
- **Slutdomen kräver bilder ur spelet.** Den som har ett grafikkort kör raderna och lämnar bilderna som JPEG, 1280 bred,
  kvalitet 80, omkring 150 kB styck. Det räcker för allt utom flisor. Be om de misstänkta i full storlek som PNG.
- **Spelet på en maskin utan grafikkort har ingen prövat.** Mesas programvarudrivrutin för Vulkan (lavapipe) kan kanske rita
  det. Går det duger bilderna för form och hål, men aldrig för att mäta fart.
