# Provspelet och röktestet

Provspelet är ett färdigbyggt spel i en egen mapp, som användaren startar med ett kommando utan att
bygga något. Röktestet startar samma program dolt i båda städerna, innan det läggs in där.

Mappen är `/home/ran/tmp/cathedralbevy/provspel`. Hur man spelar står i
[SA_PROVAR_DU_NYA_STADEN.md](SA_PROVAR_DU_NYA_STADEN.md).

## Pröva ett bygge och lägg in det

```sh
bash scripts/provspel/prova.sh JOBB [BEVISMAPP]         # ur ett av integrs jobb
bash scripts/provspel/prova.sh --trad TRÄD [PROGRAM]    # ur ett träd som är byggt där det ligger
bash scripts/provspel/byt_program.sh …                  # samma ord, när prova.sh blev grön
```

`prova.sh` startar spelet, så den körs i byggtjänsten som ett jobb vars namn börjar på `game-`, med
`DISPLAY=:0 WINIT_UNIX_BACKEND=x11 XDG_RUNTIME_DIR=/run/user/1000`. Den tar omkring tre minuter och
arbetar i `provspel/kandidat`. `byt_program.sh` vägrar medan någon spelar. Kör skripten från samma
version som programmet, för gångvägarna i röktestet hör ihop med stadens trappor.

| Fil | Gör |
|---|---|
| `prova.sh` | lägger programmet i `kandidat/` och kör röktestet på det |
| `byt_program.sh` | lägger in programmet med assets, lore, startaren och anvisningen |
| `spela.sh` | startar spelet i en låda där bara provspelets egen mapp `arbete/`, `/tmp`, `/run/user/…` och `~/.cache` går att skriva i |
| `rokprov.sh` | röktestet |
| `test_provspel.py` | prövar skripten med ett låtsasspel, utan fönster och bygge |

## Vad röktestet kräver

I den nya staden går spelaren till fots uppför hela den stora trappan från Wickmarket till kyrkan och
ner igen. Spelet sparar vid varje bild, och platsen läses ur sparfilen. Det blir rött om

- spelaren inte står vid foten, mitt i trappan eller på toppen när det ska vara så, eller flyger
- en bild eller sparfil saknas, eller en sparning inte går att ladda
- gången nekar ett steg, spelet kraschar eller loggar ett fel, till exempel om en shader eller textur
  inte går att läsa
- något av användarens eget har ändrats, eller fler rader än `city` skiljer mot hens `config.ron`.

Det finns för att alla prov en gång var gröna medan spelaren fastnade i den stora trappan.

**Det prövar inte** ljud, mikrofon, riktiga svar eller ett synligt fönster.

## När något ändras

- **Flyttas den stora trappan** blir röktestet rött. Ändra då raderna `trappa` och gångvägarna i
  `rokprov.sh`. Trappornas mått är de två första raderna i `crates/cathedral-sim/src/terrain/stairs.tsv`.
- **Före varje byte:** läs igenom "Det som inte är klart" i anvisningen.
- **Ändras skripten**, kör

  ```sh
  uv run --no-project --offline python -I -B scripts/provspel/test_provspel.py
  ```
