Status: 2026-12-31 · **Del 1 är i develop (bygge 54),** godkänd i spelet och mätt: högst 0,2 ms per plats. Del 2 är inne i bygge 55 och väntar på resten av bilderna och mätningen. Del 3 är hopslagen till bygge 57 i molnet och väntar på bilder och mätning.

# Bostadskvarteren och gatan innanför stadsmuren

Användarens första klagomål i [vertikalitet.md](vertikalitet.md) var "the same houses splattered about with not much
interesting between each". På de namngivna platserna är det löst. Promenaden i bygge 53 och en runda på 52 bilder längs
insidan av hela stadsmuren (2026-12-29) visade att det fortfarande stämmer i bostadskvarteren.

**Orsaken är måttet:** mellan stadsmuren och husen är det 30 till 34 meter i median. Där gatorna fungerar är de bara några
meter breda, och något hänger eller går över dem. Därför ska skjul, odlingar och stängsel ta 10 till 20 meter av bredden,
i stället för att saker strös ut på en stor yta.

## Del 1, bygge 54

- **Fälten i väster,** kring (192; 327): Huset utan väggar, Bron utan gränd och Ede Netts stänger. Godkänt.
- **Fälten i öster,** kring (235; -237) och (266; -251). Förslag 2026-12-30.
- **Hela stadsmuren** i stadsportarnas sten. Förslag 2026-12-30.
- Kala väggar mellan The Cut och Wickmarket, moln på den klara himlen, fronter som ser ut som nät på håll, och folk norr om
  Tally Bridge.
- **Folk går runt tunnor, lådor och ved** vid dörrarna. Förut gick de rakt igenom.

## Del 2, bygge 55: vid murens fot

Trettiotvå platser längs ringgatan, tretton i norr och öster ([M15](vertikalitet/M15_vid_murens_fot.md)) och nitton i söder, väster och
det nordvästra hörnet ([M15B](vertikalitet/M15B_murens_fot_soder.md)), med högst 35 meter tomt mellan dem, och tolv hus mitt emot dem
([M15C](vertikalitet/M15C_mitt_emot_muren.md)). Allt är inne i 55. Kvar är resten av bilderna och mätningen.

## Del 3: gatorna där husen ännu var släta (bygge 57)

**Byggt i molnet 2026-12-31 och hopslaget till bygge 57, ovanpå 56. Inte sett i spelet, inte mätt.** Sexton nya filer i `assets/places`, inga nya hinder, så gångvägarna
ligger. Vem som bor var, vad man ser och vad som är läst och påhittat står i varje spec.

| Gator | Spec | Fronter |
|---|---|---|
| `north_east_arc` och `north_arc_upper`, bågen från Fabric Way till Bellstand | [M10A](implemented/vertikalitet/M10A_norra_portstrak.md), "Bågen och ringgatan" | 31 |
| `north_inner_wall`, `north_ring_lower`, `east_inner_wall` och `east_ring_lower`, ringgatan innanför muren i öster och norr | samma | 49 |
| `wick_north`, `west_residential_1` och `west_residential_2`, från västra muren till Wickmarket | [M10C](vertikalitet/M10C_vastra_gatorna.md) | 26 |
| `reed_cross`, `eelback`, `cut_south_mid`, `river_ward_cross`, `cut_south_west`, `river_east_lane` och `west_cut_link`, bakgatorna i söder | [M5B](implemented/vertikalitet/M5B_sodra_gardar.md), "De sju sista bakgatorna" | 47 |

Bilderna och mätningen ligger i `scripts/bild/natten-57/KORPLAN.md`.

**Till bygge 59, ovanpå 58 (2027-01-01),** byggt i molnet, inte sett i spelet och inte mätt:

* de sju gatorna runt katedralen och bort mot Tallage, `south_service` med flera, 37 fronter ([M1E](vertikalitet/M1E_runt_katedralen.md)),
* `east_residential_2`, `east_wall_upper` och `east_wall_lower`, gatorna i öster in mot muren, 48 fronter ([M5D](vertikalitet/M5D_ostra_muren.md)),
* `maren_north_lane`, `loft_lane`, `stone_west_spur`, `sluice_lane`, `shambles_lane` och de fyra sista husen i `west_cut_link`, 38 fronter ([M17](vertikalitet/M17_sex_grander.md)).

Varje gata till är ett eget stycke arbete av samma slag som de som finns: egen rad i `scripts/tally/streets.py`, egen pack, inga nya hinder.

## Klart när

- ingen sträcka innanför muren är tom i mer än 60 meter,
- varje plats är sedd i spelet i båda städerna och har boende och skäl i loren,
- ingen plats kostar mer än 0,2 ms per bildruta.
