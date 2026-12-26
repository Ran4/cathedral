# Coswald's Yard

The masons' workshop with its scaffolds, the hand crane and what lies round them, after
`lore/inspiration_images/places/coswalds_yard/coswalds_yard_001.png`.

| File | What it does |
|---|---|
| `paint.py` | the oak, the stone, the tiles and the mud with their reliefs, as `assets/textures/coswald_*.ktx2` |
| `kit.py` | the tools of a carpenter, a mason and a smith. Plain numpy |
| `workshop.py` | the house, its loft, the scaffolds and the window that is put together behind it |
| `yard.py` | the crane, the bench, the stones, the lime, the carts, the chips and the mud, by their places in the plan |
| `form.py` | puts the two together, and counts them |
| `pack.py` | shades the corners and writes `assets/places/coswald.bin`, which `src/city/coswald.rs` reads |
| `look.py` | draws that file in its yard, in either city, about as the game lights it |

After a change, from the root of the repository:

```sh
uv run --no-project --with numpy python scripts/coswald/form.py             # counts
blender --background --threads 2 --python scripts/coswald/pack.py           # a minute; -- --draft is quicker
uv run scripts/coswald/paint.py --png TEX                                   # once, for look.py
blender --background --threads 2 --python scripts/coswald/look.py -- OUT lore gable --tex TEX
```

The streets go round what stops a body here, and nothing of it may stand in anybody's way. After a change to the solids
they have to be baked anew (`scripts/terrain/README.md`). People walk
as far beside a link of the net as it is wide. In the city that climbs one link goes through the workshop, in at the
middle of the gable and out at the first bay of the far side. `src/city/coswald/tests.rs` holds all of that, and it
wants a solid for whatever is drawn between knee and head.
