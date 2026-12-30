"""Marken som staden har den, en ruta runt en plats: mark.py UTFIL X Z"""
import sys, numpy as np
from pathlib import Path
WT = Path(__file__).resolve().parents[3]; sys.dont_write_bytecode = True; sys.path.insert(0, str(WT / "scripts/gator"))
import terraces
x, z = float(sys.argv[2]), float(sys.argv[3]); xs, zs = np.arange(x - 150, x + 150.1, 1.0), np.arange(z - 150, z + 150.1, 1.0)
X, Z = np.meshgrid(xs, zs, indexing="ij")
np.savez(sys.argv[1], h=terraces.Ground().many(np.stack([X.ravel(), Z.ravel()], 1)).reshape(X.shape), x0=xs[0], z0=zs[0], step=1.0)
