# The Wickmarket

The chandlers' square after `lore/inspiration_images/places/the_wickmarket/`: the Wax Gate over the street from
the Wool Gate, the pound-house, the chandlers' row with the bridge between them, and the stalls.

| File | What it does |
|---|---|
| `paint.py` | the plaster, the roof tiles and the willow with their reliefs, and the spilt wax, as `assets/textures/wickmarket_*.ktx2` |
| `works.py` | the tools: walls of oak and plaster, tiled roofs, awnings, candles, kettles, baskets and carts. It builds on `../coswald/kit.py` |
| `houses.py` | the pound-house, the two houses of the row and the bridge |
| `east.py` | the two houses on posts that shut the square to the east |
| `gate.py` | the gate, the chandler's fire and bench before it, and the dipping house in the corner |
| `stalls.py` | the thirteen stalls, each where the plan has it, and what stands between them |
| `form.py` | puts them together, and counts them |
| `wares.py` | puts what is sold and used in groups of a few metres, and makes one corner of those that are the same |
| `pack.py` | leaves out the faces that no eye can come to, shades the corners and writes `assets/places/wickmarket.bin`, and `wickmarket.tsv` with the lights, the flues and the groups. `src/city/wickmarket.rs` reads both |
| `look.py` | draws that file in its square, in either city, about as the game lights it |

The oak and the dressed stone are the pictures of Coswald's Yard, and the rubble is that of the Ilvane.

After a change, from the root of the repository:

```sh
uv run --no-project --with numpy python scripts/wickmarket/form.py             # counts
blender --background --threads 2 --python scripts/wickmarket/pack.py           # ten minutes; -- --draft is a little quicker
uv run scripts/wickmarket/paint.py --png TEX                                   # once, for look.py
blender --background --threads 2 --python scripts/wickmarket/look.py -- OUT lore stairs --tex TEX
```

`look.py` wants `coswald_oak`, `coswald_stone` and `ilvane_rubble` with their reliefs in TEX as well
(`scripts/coswald/paint.py --png` and `scripts/generate_ilvane_stone.py`).

A piece of ware (`@ware` in `works.py`) is made in two forms: as it is, and with a few sides and no broken edges where
`self.far` is set. The game draws the second from twelve metres on. So a new ware needs both, and in both it has to ask
for as many random numbers. `look.py --wares fine` and `--wares simple` draw one of them everywhere, to lay side by side.

The streets go round what stops a body here, and after a change to the solids they have to be baked anew
(`scripts/terrain/README.md`). Nothing of it may stand in anybody's way: not in a
lane, not where somebody has a place of their own, and not within six metres of the middle, where everybody works. The
near end of the row and the pound-house are open below for that reason. `src/city/wickmarket/tests.rs` holds all of
that, and it wants a solid for whatever is drawn between knee and head.
