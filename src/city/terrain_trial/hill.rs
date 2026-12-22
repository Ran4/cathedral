//! A steeper hill for pictures alone, off unless it is asked for. The town is
//! built on proposal A as always and then raised, the ground at every point and
//! each house by the rise at its own street door. Nobody has asked whether the
//! result can be built or walked. Houses may stand deep in the slope.

const SPACING_M: f32 = 5.;
/// The same net of controls as the regional terrain.
const ORIGIN: [f32; 2] = [-425., -520.];
const COUNT: [usize; 2] = [168, 187];

pub(super) struct Hill {
    /// How far each control stands above that of proposal A.
    rise_m: Vec<f32>,
}

/// The first of four controls, their weights and the slopes of the weights.
fn basis(u: f32) -> (usize, [f32; 4], [f32; 4]) {
    let knot = u.floor();
    let t = u - knot;
    let r = 1. - t;
    let (t2, t3) = (t * t, t * t * t);
    let weights = [
        r * r * r / 6.,
        (3. * t3 - 6. * t2 + 4.) / 6.,
        (-3. * t3 + 3. * t2 + 3. * t + 1.) / 6.,
        t3 / 6.,
    ];
    let slopes = [
        -0.5 * r * r,
        1.5 * t2 - 2. * t,
        -1.5 * t2 + t + 0.5,
        0.5 * t2,
    ];
    (knot as usize - 1, weights, slopes.map(|s| s / SPACING_M))
}

impl Hill {
    /// One line for each X, from the river inland, in whole millimetres.
    pub(super) fn read(text: &str) -> Self {
        assert_eq!(text.lines().count(), COUNT[0]);
        let rows = text.lines().map(|line| {
            let row: Vec<f32> = line
                .split('\t')
                .map(|mm| f32::from(mm.parse::<i16>().unwrap()) / 1000.)
                .collect();
            assert_eq!(row.len(), COUNT[1]);
            row
        });
        Self {
            rise_m: rows.flatten().collect(),
        }
    }

    /// The rise at a point inside the terrain, with its slopes along X and Z.
    pub(super) fn at(&self, xz: [f64; 2]) -> [f32; 3] {
        let [x, z] = [0, 1].map(|k| basis((xz[k] as f32 - ORIGIN[k]) / SPACING_M));
        let mut rise = [0.; 3];
        for i in 0..4 {
            for j in 0..4 {
                let control = self.rise_m[(x.0 + i) * COUNT[1] + z.0 + j];
                rise[0] += control * x.1[i] * z.1[j];
                rise[1] += control * x.2[i] * z.1[j];
                rise[2] += control * x.1[i] * z.2[j];
            }
        }
        rise
    }
}

#[test]
fn the_hill_rises_as_its_table_says() {
    // A plane is its own spline: 10 mm for each control along X, 20 along Z.
    let text: String = (0..COUNT[0])
        .map(|i| {
            let row = (0..COUNT[1]).map(|j| (10 * i + 20 * j).to_string());
            row.collect::<Vec<_>>().join("\t") + "\n"
        })
        .collect();
    let hill = Hill::read(&text);
    for at in [[-402.5, -500.], [0., 0.], [213.7, -88.1], [385., 390.]] {
        let [y, dx, dz] = hill.at(at);
        let steps = [0, 1].map(|k| (at[k] as f32 - ORIGIN[k]) / SPACING_M);
        assert!((y - 0.01 * steps[0] - 0.02 * steps[1]).abs() < 0.0001);
        assert!((dx - 0.002).abs() < 0.0001 && (dz - 0.004).abs() < 0.0001);
    }
}
