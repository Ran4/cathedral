# The Bellstand

The watch-bell tower with its watch-house, the arch with the covered way, the platform of the crier and the wall of
edicts, after `lore/inspiration_images/places/the_bellstand/the_bellstand_001.png`.

| File | What it does |
|---|---|
| `mason.py` | walls that know the weather, arches, mouldings and offsets. It builds on `scripts/coswald/kit.py` |
| `tower.py` | the tower, from its plinth to the vane. The bell itself is in `src/city/scold.rs` |
| `watch.py` | the low ranges of the watch-house round it |
| `square.py` | the arch and the covered way, the platform, the posted wall and the galleries on the houses |
| `porch.py` | Bellfoot Passage under the stairs of the watch: its walls with the arch and the gate, the boards, the table and the papers |
| `build.py` | puts them together, and counts them |
| `paint.py` | the stone of the tower and its relief, as `assets/textures/bellstand_stone*.ktx2` |
| `pack.py` | shades the corners and writes `assets/places/bellstand.bin`, which `src/city/bell_square.rs` reads |
| `view.py` | draws that file in its town, in either city, about as the game lights it |

After a change, from the root of the repository:

```sh
uv run --no-project --with numpy python scripts/bellstand/build.py            # counts
blender --background --threads 2 --python scripts/bellstand/pack.py           # a minute; -- --draft is quicker
uv run scripts/bellstand/paint.py                                             # only if the stone has changed
blender --background --threads 2 --python scripts/bellstand/view.py -- OUT lore far --tex TEX
```

`TEX` has the game's pictures as PNG, by their names in `assets/textures`. Look at `far` first: down the south lane is
where most people see the tower.

The streets run a foot or two from the block that the plan has for the tower, and their lanes keep their breadth. So nothing
lower than 2.5 m may stand outside that block, but for what is on the platform, in the two walls of the porch, or close by
those walls where nobody walks. `src/city/bell_square/tests.rs` holds
that, and where the walls stand back from the block the places are in `OPEN` in `src/city/bell_square.rs`.
