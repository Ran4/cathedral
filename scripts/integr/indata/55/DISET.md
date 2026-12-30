# Diset i klart väder · bilderna som behövs till 55

2026-12-30 · **räknat, inte sett i spelet.** Koden är `src/weather/render.rs` (`FAIR_HAZE`, `fair_day`, `GOLD_SPREADS_DEG`).
Bilderna måste komma från datorn med grafikkort, på natten.

**Vad som har ändrats**

- **Diset har 1,44 gånger så mycket ljus** när solen står högt och molnen är få. Klockan 18 till 6 är det som förut, och under
  brutna moln (`weather broken_cloud`) och mulet också. Däremellan växer det sakta: hälften klockan 7 och 17, allt från 8 till 16.
- **Efter solnedgången (19:55) sprider sig guldet i diset.** Zonen mellan blått och rosa blir 598 bildpunkter bred av 1 920, mot 501.
- **Molnens färg är som förut.** De får sitt ljus av det gamla talet.
- **Spak:** `CATHEDRAL_DARK_HAZE=1` ger båda delarna som de var. Raden `[weather] CATHEDRAL_DARK_HAZE` i loggen säger att den tog.
- **Spak för styrkan:** `CATHEDRAL_FAIR_HAZE=1.25` prövar ett annat tal än 1,44, från 1 till 2, utan att bygga om.

**Körningarna** står i `dis-korningar.tsv`, i samma form som `scripts/bild/indata/korningar.tsv`. Varje körning finns två gånger, med
och utan spaken (`-forut`), och dagen en tredje gång med 1,25 (`-125`), så att en natt räcker för att välja. Räcker inte natten: ta
`dis-dag`, `dis-dag-125` och `dis-dag-forut` i den platta staden, och sedan i den klättrande.

## Vad bilderna ska visa

Räknat med Bevys atmosfär, dimman och tonkurvan, utan moln och hus. Prövat mot diset i `53-solen-i-diset-1951.jpg`: i medel ett steg av
255 fel, som mest fyra. Läget är andelar av bilden, som i `mat.py`. Skiljer sig bilden mer än fem steg är något fel i räkningen.
`uv run scripts/sky/haze.py --hour 12.1 --at 0.5,0.4` räknar om talen utan grafikkort, och `--fair-haze 1.25` prövar ett annat tal.

| Bild | Yta | Läge | Före | Efter |
|---|---|---|---|---|
| `him-torn-vast-dag`, `him-torn-ost-dag` | bandet | 0,50; 0,40 | 155, 172, 184 | 179, 193, 201 |
| samma | himlen 8 grader upp, mellan molnen | 0,50; 0,27 | 183, 204, 219 | 189, 209, 222 |
| `dis-0700`, `dis-1700` | bandet | 0,20; 0,40 | 153, 169, 177 | 166, 181, 188 |
| `dis-0800`, `dis-1600` | bandet | 0,20; 0,40 | 154, 171, 180 | 178, 192, 198 |
| `dis-1730` | bandet | 0,20; 0,40 | 153, 168, 175 | 157, 172, 179 |
| `dis-1800` | bandet | 0,20; 0,40 | 153, 166, 171 | samma |
| `him-torn-vast-halvklart` | bandet | 0,50; 0,40 | 138, 157, 170 | samma |
| `sken-1830` | diset | 0,50; 0,24 | 179, 170, 160 | samma |
| `bort-1935` | diset | 0,50; 0,24 | 79, 87, 91 | samma |
| `sken-1955` (19:51) | diset mitt i | 0,50; 0,24 | 81, 81, 83 | samma |
| `sken-2005` | till vänster | 0,20; 0,24 | 40, 52, 73 | samma |
| `sken-2005` | mitt i | 0,50; 0,24 | 50, 59, 78 | 63, 68, 84 |
| `sken-2005` | under solen | 0,86; 0,24 | 134, 124, 125 | 122, 114, 117 |

## Titta särskilt efter

1. **Tak och hus på håll blir ljusare.** Räknat i den klättrande staden: ett mörkt tak 200 m bort går från 95, 93, 95 till 108, 108, 112, och
   300 m bort från 113, 120, 126 till 133, 142, 149. I den platta staden, där man ser hälften så långt, går taket 100 m bort från
   94, 92, 93 till 107, 108, 111, och 200 m bort från 128, 139, 146 till 151, 163, 171. Se `him-gradine-dag`, `him-cut-dag`, `him-oster-dag`
   och `kv-S-07` i båda städerna. Ser staden urblekt ut: sänk `FAIR_HAZE` mot 1,25.
2. **Bandet är fortfarande 15 steg mörkare än himlen,** mot 33 förut. Syns det ännu: höj `FAIR_HAZE` mot 1,6. Taken blir ljusare då också.
3. **Ljusa hus på håll kan flyta ihop med diset.** En ljus vägg (190 av 255 på nära håll) var så många steg ljusare än bandet:

   | Stad, avstånd | Före | 1,25 | 1,44 |
   |---|---|---|---|
   | klättrande, 100 m | 20 | 7 | 0 |
   | klättrande, 200 m | 17 | 6 | 0 |
   | klättrande, 300 m | 12 | 4 | −1 |
   | platt, 100 m | 16 | 6 | 0 |
   | platt, 200 m | 6 | 1 | −2 |

   Mörka tak skiljer sig ungefär lika mycket från bandet som förut. Försvinner de ljusa husen: välj 1,25. Bandet är då omkring 22 steg
   mörkare än himlen.
4. **Molnen** ska ha samma färg i bilden med och utan spaken.
5. **Ingen ny linje** där landet slutar, och inget hopp i `him-torn-…` när man går runt.

**Byts talet** måste landets färg i provet `no_band_lies_between_the_land_and_the_sky` bytas med det. Den ligger rakt mellan det gamla
och det nya: klockan 12 är den 0,4144, 0,5537, 0,6723 vid 1,00 och 0,5833, 0,7677, 0,9038 vid 1,44.
