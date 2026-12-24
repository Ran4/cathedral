# The Old Sluice

The gatehouse at the end of the Cut, after `lore/inspiration_images/places/the_sluice/the_sluice_001.png`.

| File | What it does |
|---|---|
| `paint.py` | the stone, its relief, a dressed block and old lime, as `assets/textures/sluice_*.ktx2` |
| `form.py` | the form: walls, timber, iron, and the solids that stop a body. Plain numpy |
| `stone.py` | the tools that `form.py` builds with |
| `pack.py` | shades the corners and writes `assets/city/old_sluice.bin`, which `src/city/sluice.rs` reads |
| `look.py` | draws that file in its street, in either city |

After a change to the form, from the root of the repository:

```sh
uv run --no-project --with numpy python scripts/sluice/form.py             # counts, and how far out it reaches
blender --background --threads 2 --python scripts/sluice/pack.py           # a minute; -- --draft is quicker
blender --background --threads 2 --python scripts/sluice/look.py -- OUT lore cut38
```

`look.py` wants the pictures as PNG in `OUT/../tex`: `paint.py --png DIRECTORY` writes them there. For the city that
climbs, give it `--city terraces --ground FILE.npz`, with `x0`, `z0`, `step` and the heights `h` in rows along X.

The pictures have the light of the game: sun and sky as they were measured in one, no face seen from behind, and the
same curve from light to colour. `pack.py` does not pack a house that one can see through from the street.

Below 2.5 m nothing may pass Z = 0 in `form.py`: a node of the walking net lies 0.375 m before the wall. What stands
in the two open corners needs a solid of its own, and nobody may get farther than 3 m from the street, where an
officer still reaches them. The tests in `src/city/sluice/tests.rs` hold all three.
