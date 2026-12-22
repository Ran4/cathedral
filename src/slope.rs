//! How the street climbs under a body that is longer than it is wide.

use bevy::prelude::*;

use crate::ground::Ground;

/// No street is steeper than this. What measures more is the edge of something.
const STEEPEST: f32 = 0.5;

impl Ground {
    /// The rise per metre of the street along `ahead`, under a body that reaches so
    /// far each way. A kerb or a wall by its nose or its tail is no slope: of the two
    /// ways the gentler one counts. The level city does not rise.
    pub(crate) fn rise(&self, at: Vec2, ahead: Vec2, reach: f32) -> f32 {
        let here = self.y(at);
        let nose = ahead.normalize_or_zero() * reach;
        let (fore, hind) = (self.y(at + nose) - here, here - self.y(at - nose));
        if fore * hind <= 0.0 {
            return 0.0;
        }
        let gentler = if fore.abs() < hind.abs() { fore } else { hind };
        (gentler / reach).clamp(-STEEPEST, STEEPEST)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ground::City;

    #[test]
    fn a_slope_leans_a_body_and_an_edge_does_not() {
        let hill =
            |step: f32| Ground::on(move |at| 0.2 * at.x + if at.x > 1.0 { step } else { 0.0 });
        let rise =
            |ground: &Ground, x: f32, ahead: Vec2| ground.rise(Vec2::new(x, 0.0), ahead, 0.5);
        for (ahead, wanted) in [
            (Vec2::X, 0.2),
            (Vec2::NEG_X, -0.2),
            (Vec2::Y, 0.0),
            (Vec2::ONE * 7.0, 0.2 * std::f32::consts::FRAC_1_SQRT_2),
        ] {
            let found = rise(&hill(0.0), 0.3, ahead);
            assert!((found - wanted).abs() < 1e-5, "{ahead}: {found}");
        }
        // A wall of three metres, before, under and behind the body.
        for x in [0.7, 0.999, 1.001, 1.3] {
            let found = rise(&hill(3.0), x, Vec2::X);
            assert!((found - 0.2).abs() < 1e-4, "at {x}: {found}");
        }
        // On a stair every way is an edge, and then the body leans no further.
        assert_eq!(rise(&Ground::on(|at| 2.0 * at.x), 0.0, Vec2::X), STEEPEST);
        for at in [Vec2::ZERO, Vec2::new(-275.5, -328.6)] {
            let level = Ground::of(City::Level).rise(at, Vec2::X, 0.5);
            assert_eq!(level.to_bits(), 0.0_f32.to_bits());
        }
    }
}
