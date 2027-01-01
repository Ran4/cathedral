"""The mean colour of every picture that the town is painted with, for `draw.rs`.

    uv run --with numpy --with pillow --with zstandard scripts/dream/means.py /tmp/afar/ny

reads `things.jsonl` there and writes `means.json` beside it."""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tally"))
import tints  # noqa: E402

city = Path(sys.argv[1])
names = set()
with (city / "things.jsonl").open() as things:
    for line in things:
        picture = (json.loads(line)["look"] or {}).get("picture")
        if picture:
            names.add(picture)
means = {}
for name in sorted(names):
    try:
        means[name] = [float(part) for part in tints.picture(name.removeprefix("textures/"))]
    except (OSError, ValueError) as error:
        print(f"{name}: {error}, so it is grey", file=sys.stderr)
        means[name] = [0.3] * 3
(city / "means.json").write_text(json.dumps(means))
print(f"{len(means)} pictures")
