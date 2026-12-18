//! Two original crows and one answer. Stamp the three parts of the answer
//! into the same mono clip so a slow frame can't bring the shoe down early.

use super::pcm16_wav;
use std::f32::consts::TAU;

const RATE: u32 = 22_050;

#[derive(Clone, Copy)]
pub(super) enum Clip {
    Low,
    High,
    Reply,
}

fn samples(ms: usize) -> usize {
    ms * RATE as usize / 1000
}

impl Clip {
    fn length(self) -> usize {
        samples(match self {
            Self::Low => 2200,
            Self::High => 1820,
            Self::Reply => 1700,
        })
    }

    pub(super) fn seconds(self) -> f64 {
        self.length() as f64 / f64::from(RATE)
    }

    pub(super) fn render(self) -> Vec<u8> {
        let mut pcm = vec![0.0; self.length()];
        // Two short pickups, a higher cry and a long, fraying last vowel.
        // Each bend gives the pitch at onset, under pressure and on release.
        match self {
            Self::Low => {
                call(&mut pcm, 0, 210, [315., 448., 388.], 0.68);
                call(&mut pcm, 235, 405, [391., 500., 432.], 0.77);
                call(&mut pcm, 430, 740, [470., 622., 514.], 0.95);
                call(&mut pcm, 760, 2180, [492., 552., 365.], 1.0);
            }
            Self::High => {
                call(&mut pcm, 0, 160, [421., 534., 487.], 0.78);
                call(&mut pcm, 180, 335, [475., 598., 495.], 0.65);
                call(&mut pcm, 345, 560, [550., 759., 666.], 1.0);
                call(&mut pcm, 590, 1800, [605., 689., 474.], 0.94);
            }
            Self::Reply => {
                // A hollow plank against its stop, then the latch rattles.
                let wood = [279., 723., 1681.];
                knock(&mut pcm, 140, wood, 0.96);
                knock(&mut pcm, 211, wood, 0.39);
                knock(&mut pcm, 257, wood, 0.16);
                // A much duller heel, the slap of the sole and a short squawk.
                knock(&mut pcm, 760, [113., 192., 345.], 0.87);
                knock(&mut pcm, 822, [147., 275., 407.], 0.49);
                call(&mut pcm, 1190, 1440, [341., 796., 246.], 0.89);
            }
        }
        pcm16_wav(&pcm, RATE)
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn noise(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    *seed as i32 as f32 / i32::MAX as f32
}

fn call(pcm: &mut [f32], start: usize, end: usize, bend: [f32; 3], gain: f32) {
    let [low, crest, fall] = bend;
    let pulse = &mut pcm[samples(start)..samples(end)];
    let length = (pulse.len() - 1) as f32 / RATE as f32;
    let mut seed = 0x7d89_351a ^ start as u32;
    let mut phase = 0.0;
    let mut air = 0.0;
    for (i, sample) in pulse.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let u = t / length;
        let attack = ease(t / 0.018);
        let release = ease((length - t) / (0.16 * length).min(0.19));
        let hz = low + (crest - low) * ease(u * 4.0) + (fall - crest) * ease((u - 0.47) / 0.53);
        let trill = (TAU * (8.5 * t + 0.24 * (17.0 * t).sin())).sin();
        let breath = noise(&mut seed);
        air += 0.16 * (breath - air);
        phase += TAU * hz * (1.0 + 0.013 * trill + 0.035 * air) / RATE as f32;
        if phase >= 2.0 * TAU {
            phase -= 2.0 * TAU;
        }
        // Uneven alternate pulses, with bright upper partials as the beak
        // opens. More air and less pitch as the long note runs out.
        let (s, c) = phase.sin_cos();
        let second = 2.0 * c * s;
        let third = 2.0 * c * second - s;
        let fourth = 2.0 * c * third - second;
        let fifth = 2.0 * c * fourth - third;
        let open = 0.65 + 0.35 * ease(t / 0.06) * release;
        let rasp = 0.12 * (phase * 0.5).sin() + 0.08 * trill + 0.18 * air;
        let tone = 0.66 * s + open * (0.61 * second + 0.39 * third + 0.31 * fourth + 0.17 * fifth);
        let hiss = (breath - air) * (0.07 + 0.24 * (1.0 - release));
        *sample = 0.84 * gain * attack * release * (tone * (1.0 + rasp) + hiss).tanh();
    }
}

fn knock(pcm: &mut [f32], start: usize, modes: [f32; 3], gain: f32) {
    let mut seed = 0x35fe_6571 ^ start as u32;
    let mut dust = 0.0;
    for (i, sample) in pcm[samples(start)..samples(start + 240)]
        .iter_mut()
        .enumerate()
    {
        let t = i as f32 / RATE as f32;
        let [body, edge, click] = modes.map(|hz| (TAU * hz * t).sin());
        dust += 0.36 * (noise(&mut seed) - dust);
        let contact = (0.52 * edge + 0.38 * click + 1.8 * dust) * (-24.0 * t).exp();
        let ring = (0.81 * body + contact) * (-17.0 * t).exp();
        let strike = ease(t / 0.001) * ease((0.24 - t) / 0.03);
        *sample += 0.83 * gain * strike * ring.tanh();
    }
}
