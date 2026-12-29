"""All the parts of `wallfoot.py` side by side, for a look at them. It is not in the game.

    uv run scripts/tally/ground.py wall_proof
    blender -b -t 2 --python scripts/tally/pack.py -- --fronts wall_proof --draft
"""
from wallfoot import beds, buttress, casks, cordwood, faggots, fence, filled, leaning, line, lumber, many, place, shed, shore, stair, weeds


@place("wall_proof", 3)
def proof(k, foot, r):
    buttress(k, foot, 264.0, r, time="old")
    shed(k, foot, 267.0, 7.2, 3.4, roof="shakes", sides=("boards", "low"), within=many(filled("wood", share=0.55), filled("casks", start=0.6, share=0.4)), r=r)
    # A garden within pales, that takes the ground out to the lane.
    fence(k, foot, [(276.0, 0.5), (276.0, 13.6), (290.0, 13.6), (290.0, 0.5)], "pales", 1.25, gate=(20.0, 1.3, 70), r=r)
    beds(k, foot, 277.0, (1.6, 11.6), ("cabbage", "leek", "beans", "kale", "bare", "cabbage", "fallow", "leek"), r)
    weeds(k, foot, (276.2, 289.8), (12.6, 13.4), 40, r)
    buttress(k, foot, 292.0, r, time="hammering", high=7.2, wide=2.6)
    shed(k, foot, 295.0, 5.6, 3.0, back=3.4, front=2.2, roof="thatch", sides=("wattle", "wattle"), before="low", within=filled("hay", up=0.8), r=r)
    stair(k, foot, 304.0, r)
    shore(k, foot, 328.0, r)
    lumber(k, foot, (333.0, 339.0), (2.0, 3.6), 1.3, r)
    leaning(k, foot, (334.0, 339.0), 9, 7.0, r)
    cordwood(k, foot, (341.0, 346.0), (1.0, 2.1), 1.6, r)
    faggots(k, foot, (341.5, 346.5), (3.6, 4.9), 5, r)
    fence(k, foot, [(348.0, 0.5), (348.0, 10.0), (355.0, 12.0)], "wattle", 1.15, r=r)
    fence(k, foot, [(355.0, 12.0), (361.0, 12.0), (361.0, 0.5)], "rails", 1.25, gate=(3.0, 2.4, 35), r=r, inside=1)
    shed(k, foot, 349.5, 6.5, 3.8, back=4.0, front=2.4, roof="boards", sides=("low", "boards"), before="doors", r=r)
    buttress(k, foot, 363.0, r, time="rains", high=9.0, wide=1.9)
    line(k, foot, (-45.9, -436.45), (277.5, 13.0), r)
    line(k, foot, (-86.7, -436.25), (318.0, 9.0), r, hung="yarn", seed=9)
