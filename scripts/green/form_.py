"""The meshes of a kit by material."""


def arrays(k):
    return {name: b.arrays() for name, b in k.batches.items() if b.i}
