# /// script
# requires-python = ">=3.10,<3.11"
# dependencies = ["numpy==1.21.5", "scipy==1.8.0"]
# ///
"""Check the frozen Ombreval terrain coefficients, or emit Rust to stdout.

Only the design recipe and the cadastral plan feed the fit. Use --recipe to
measure a trial against the standard recipe. No option opens a file for writing.
"""
import argparse
import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np
from scipy import sparse
from scipy.interpolate import PchipInterpolator
from scipy.sparse.linalg import spsolve

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
RECIPE = HERE / "profiles.json"
PLAN = ROOT / "lore/places/ombreval_buildings.json"
CONTROLS = ROOT / "crates/cathedral-sim/src/terrain/controls.rs"

# Match the sim's stencil, including the guard rows on every side.
STEP = 5
XS = np.arange(-425, 411, STEP)
ZS = np.arange(-520, 411, STEP)
X, Z = np.meshgrid(XS, ZS, indexing="ij")
NX, NZ = X.shape
STRONG = {
    "east_cut_to_bell", "maren_north_lane", "east_residential_2",
    "east_residential_1", "south_service", "north_service",
}
WEIGHT = {"major": 0.95, "cut": 1.4, "service": 0.52, "minor": 0.46}


def digest(data):
    raw = json.dumps(data, separators=(",", ":"), allow_nan=False).encode()
    return hashlib.sha256(raw).hexdigest()


def unique(pairs):
    result = dict(pairs)
    if len(result) != len(pairs):
        raise ValueError("Duplicate key in terrain recipe")
    return result


def read_recipe(path, roads):
    spec = json.loads(path.read_bytes(), object_pairs_hook=unique)
    if set(spec) != {"roads_sha256", "x_m", "z_m", "A_m", "B_m", "landings"}:
        raise ValueError(f"Unexpected recipe fields in {path}")
    if digest(roads) != spec["roads_sha256"]:
        raise ValueError(f"Review the changed streets before accepting {digest(roads)}")
    if len(spec["x_m"]) < 2 or len(spec["z_m"]) < 2:
        raise ValueError("Expected at least two ridge targets per axis")
    shape = (len(spec["z_m"]), len(spec["x_m"]))
    for key in ("A_m", "B_m"):
        if np.shape(spec[key]) != shape:
            raise ValueError(f"Expected {shape} heights in {key}, outer rows along Z")
    return spec


def differences(n, order):
    values = [-1, 1] if order == 1 else [1, -2, 1]
    return sparse.diags(values, range(order + 1), shape=(n - order, n), format="csr")


def energy(roads):
    # Penalise squared curvature (including the mixed term), then slope.
    ix, iz = sparse.eye(NX, format="csr"), sparse.eye(NZ, format="csr")
    dx, dz = differences(NX, 1), differences(NZ, 1)
    terms = [
        sparse.kron(differences(NX, 2), iz, format="csr"),
        sparse.kron(ix, differences(NZ, 2), format="csr"),
        math.sqrt(2) * sparse.kron(dx, dz, format="csr"),
        0.055 * sparse.kron(dx, iz, format="csr"),
        0.055 * sparse.kron(ix, dz, format="csr"),
    ]

    # Discourage crossfall along the drawn streets. Keep contributions
    # from both directions where streets meet. No graph or walk mesh.
    rows, cols, vals = [], [], []
    for rid, tier, points in roads:
        for a, b in zip(points, points[1:]):
            length = math.dist(a, b)
            if not length:
                raise ValueError(f"Zero length street segment on {rid}")
            tx, tz = np.subtract(b, a) / length
            coeff = np.array([-tz, tz, tx, -tx]) * WEIGHT.get(tier, 0.41)
            coeff *= 1.15 if rid in STRONG else 0.50
            count = max(1, round(length / STEP))
            for x, z in np.linspace(a, b, count, endpoint=False):
                i, j = round((x - XS[0]) / STEP), round((z - ZS[0]) / STEP)
                if not (0 < i < NX - 1 and 0 < j < NZ - 1):
                    raise ValueError(f"Street {rid} outside control net at {x}, {z}")
                c = i * NZ + j
                rows.extend([len(rows) // 4] * 4)
                cols.extend([c + NZ, c - NZ, c + 1, c - 1])
                vals.extend(coeff)
    terms.append(sparse.coo_matrix((vals, (rows, cols)), shape=(len(rows) // 4, NX * NZ)))
    op = sparse.vstack(terms, format="csr")
    return (op.T @ op).tocsc()


def landings(spec, key):
    # A cubic coefficient has support out to two grid steps in both axes.
    # Lock every coefficient contributing to the requested level rectangle.
    fixed = np.full(X.shape, np.nan)
    for name, pad in spec["landings"].items():
        if set(pad) != {"x_m", "z_m", "A_m", "B_m"}:
            raise ValueError(f"Unexpected fields in {name}")
        left, right = pad["x_m"]
        east, west = pad["z_m"]
        height = pad[key]
        if not (-402.5 <= left < right <= 385 and -500 <= east < west <= 390):
            raise ValueError(f"Invalid bounds for {name}")
        if not (-32.768 <= height <= 32.767 and abs(height*1000 - round(height*1000)) < 1e-8):
            raise ValueError(f"Expected signed whole millimetres for {name} in {key}")
        radius = 2 * STEP
        mask = ((X > left - radius) & (X < right + radius)
                & (Z > east - radius) & (Z < west + radius))
        if name == "Serle bank":
            if left != -402.5 or (east, west) != (-500, 390):
                raise ValueError("Serle bank must span the southern boundary")
            mask |= X <= right  # Continue through all outer guard rows.
        clash = mask & np.isfinite(fixed) & (fixed != height)
        if clash.any():
            i, j = np.argwhere(clash)[0]
            raise ValueError(f"{name} in {key} conflicts at X {XS[i]}, Z {ZS[j]} "
                             f"({height} m against {fixed[i, j]} m)")
        fixed[mask] = height
    if "Serle bank" not in spec["landings"]:
        raise ValueError("Missing Serle bank")
    return fixed.ravel()


def fit(spec, matrix, key):
    # Interpolate the broad targets first along X, then Z. The river-side
    # guard rows repeat the first target. Only landings are hard constraints.
    xs = spec["x_m"]
    rows = PchipInterpolator(xs, spec[key], axis=1)(np.maximum(XS, xs[0]))
    prior = PchipInterpolator(spec["z_m"], rows, axis=0)(ZS).T
    target = landings(spec, key)
    free = np.flatnonzero(np.isnan(target))
    lock = np.flatnonzero(np.isfinite(target))
    weight = 0.052**2
    matrix = matrix + sparse.diags(np.full(NX * NZ, weight))
    reduced = matrix[free, :][:, free].tocsc()
    rhs = weight * prior.ravel()[free] - matrix[free, :][:, lock] @ target[lock]
    target[free] = spsolve(reduced, rhs, permc_spec="COLAMD", use_umfpack=False)
    mm = 1000 * target.reshape(X.shape)
    if not np.all(np.isfinite(mm) & (mm >= -32768) & (mm <= 32767)):
        raise ValueError(f"Non-finite or out of i16 range in {key}")
    rounded = np.rint(mm)
    margin = 0.5 - np.abs(mm - rounded).max()
    print(f"{key} {len(lock)} locked, nearest rounding boundary {margin:.8g} mm",
          file=sys.stderr)
    return rounded.astype(int)


def render(nets):
    # The identifier covers the ordered, rounded control nets. Changing a
    # recipe without changing its result need not change the terrain identity.
    signature = digest({k: v.tolist() for k, v in nets.items()})
    print(f"Controls SHA-256 {signature}", file=sys.stderr)
    lines = [f"""//! Frozen control net of T1A-{signature[:12]} on the df0dfb0 plan.
//!
//! Each row is a constant X in metres. Columns run from Z = -520 to
//! Z = 410, at 5 m intervals. Values are signed millimetres. They specify
//! the coefficients of the surface, including its outer guard rows.
//! Keep all rows to make comparison to the design data unambiguous.
//!
//! The two fits use the same street corridors and level precincts. A has
//! one broad cathedral ridge. B also has the north-east ridge and the
//! intervening valley. Changing a coefficient constitutes a new model.

use super::Grid;"""]
    for key, mm in nets.items():
        lines.append(f"\n#[rustfmt::skip]\npub(super) static {key}: Grid = [")
        for x, row in zip(XS, mm):
            lines.append(f"    [ // X = {x}")
            for j in range(0, NZ, 11):
                lines.append("        " + ", ".join(f"{n:5d}" for n in row[j:j+11]) + ",")
            lines.append("    ],")
        lines.append("];")
    return ("\n".join(lines) + "\n").encode()


def report_change(key, delta):
    i, j = np.nonzero(delta)
    if not len(i):
        print(f"{key} unchanged", file=sys.stderr)
        return
    # Non-negative basis weights sum to one. The maximum absolute
    # coefficient change bounds the surface displacement everywhere.
    radius = 2 * STEP
    print(f"{key} {len(i)} changed controls, height change <= {np.abs(delta).max()} mm, "
          f"support inside X [{XS[i.min()]-radius}, {XS[i.max()]+radius}], "
          f"Z [{ZS[j.min()]-radius}, {ZS[j.max()]+radius}]", file=sys.stderr)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--recipe", type=Path, help="Trial recipe to compare with the original")
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--check", type=Path, nargs="?", const=CONTROLS, default=CONTROLS,
                        metavar="FILE", help="Compare bytes with FILE or the tracked table (default)")
    action.add_argument("--emit", action="store_true", help="Send Rust to stdout instead of checking")
    args = parser.parse_args()
    city = json.loads(PLAN.read_bytes())
    roads = [[r["id"], r["tier"], r["points"]] for r in city["roads"]]
    spec = read_recipe(args.recipe or RECIPE, roads)
    matrix = energy(roads)
    nets = {k: fit(spec, matrix, k + "_m") for k in "AB"}
    if args.recipe:
        original = read_recipe(RECIPE, roads)
        for k, mm in nets.items():
            report_change(k, mm - fit(original, matrix, k + "_m"))
    data = render(nets)
    print(f"Rust {len(data)} bytes, SHA-256 {hashlib.sha256(data).hexdigest()}", file=sys.stderr)
    if args.emit:
        sys.stdout.buffer.write(data)
    elif data != args.check.read_bytes():
        raise SystemExit(f"Terrain mismatch against {args.check}")
    else:
        print(f"Byte-identical to {args.check}", file=sys.stderr)


if __name__ == "__main__":
    main()
