//! The few tools that the instruments are made of.

use crate::RATE;
use std::f32::consts::TAU;

pub(crate) const SR: f32 = RATE as f32;

pub(crate) fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// White noise from -1 to 1, the same for the same seed.
#[derive(Clone)]
pub(crate) struct Noise(pub u32);

impl Noise {
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as i32 as f32 / i32::MAX as f32
    }
}

/// A second-order filter, by the usual recipes for peaks, bands and shelves.
#[derive(Clone, Copy)]
pub(crate) struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    fn made(b: [f32; 3], a: [f32; 3]) -> Self {
        Self {
            b: b.map(|b| b / a[0]),
            a: [a[1] / a[0], a[2] / a[0]],
            z: [0.0; 2],
        }
    }

    fn corner(f: f32, q: f32) -> (f32, f32) {
        let w = TAU * (f / SR).min(0.49);
        (w.cos(), w.sin() / (2.0 * q))
    }

    pub fn low(f: f32, q: f32) -> Self {
        let (c, al) = Self::corner(f, q);
        let b = (1.0 - c) / 2.0;
        Self::made([b, 2.0 * b, b], [1.0 + al, -2.0 * c, 1.0 - al])
    }

    pub fn high(f: f32, q: f32) -> Self {
        let (c, al) = Self::corner(f, q);
        let b = (1.0 + c) / 2.0;
        Self::made([b, -2.0 * b, b], [1.0 + al, -2.0 * c, 1.0 - al])
    }

    pub fn peak(f: f32, q: f32, db: f32) -> Self {
        let (c, al) = Self::corner(f, q);
        let g = 10.0_f32.powf(db / 40.0);
        Self::made(
            [1.0 + al * g, -2.0 * c, 1.0 - al * g],
            [1.0 + al / g, -2.0 * c, 1.0 - al / g],
        )
    }

    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

pub(crate) fn filter(samples: &mut [f32], chain: &mut [Biquad]) {
    for sample in samples {
        *sample = chain.iter_mut().fold(*sample, |x, stage| stage.run(x));
    }
}

/// The walls of a small timbered room: a few early answers, and then four
/// delays that feed each other and lose their top as they go.
pub(crate) fn walls(samples: &[f32], wet: f32) -> Vec<f32> {
    const EARLY: [(f32, f32); 5] = [
        (0.0071, 0.42),
        (0.0113, -0.33),
        (0.0174, 0.27),
        (0.0231, -0.22),
        (0.0317, 0.18),
    ];
    const LATE: [usize; 4] = [1187, 1423, 1709, 1999];
    let mut lines: [Vec<f32>; 4] = LATE.map(|len| vec![0.0; len]);
    let mut damped = [0.0; 4];
    let early = EARLY.map(|(t, g)| ((t * SR) as usize, g));
    (0..samples.len())
        .map(|i| {
            let first: f32 = early
                .iter()
                .filter(|(back, _)| *back <= i)
                .map(|(back, g)| samples[i - back] * g)
                .sum();
            let taps: [f32; 4] = std::array::from_fn(|k| lines[k][i % LATE[k]]);
            let half = 0.5 * taps.iter().sum::<f32>();
            for k in 0..4 {
                // Gone in some seven tenths of a second.
                let back = 0.80 * (taps[k] - half);
                damped[k] += 0.45 * (back - damped[k]);
                lines[k][i % LATE[k]] = damped[k] + 0.5 * (samples[i] + first);
            }
            samples[i] + wet * (first + 0.5 * (taps[0] - taps[1] + taps[2] - taps[3]))
        })
        .collect()
}
