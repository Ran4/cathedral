//! A walk belongs to one sheet. Only the visible movement crosses the
//! snapshot boundary, never the description of the injury.

use crate::{ActorId, world::GAIT_CADENCE};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Limp {
    Roll,
    StraightRight,
    Stick,
    HipHitch,
    Sweep,
    Drag,
    Guarded,
    LockedRight,
    Peg,
    TurnedIn,
    ShortStep,
}

impl Limp {
    pub(crate) fn from_sheet(id: &ActorId, conditions: &[String]) -> Option<Self> {
        let (walk, condition) = match id.as_str() {
            "c6pkl" => (Self::Roll, "lame"), // Petronel Skell
            "p002d" => (Self::StraightRight, "stiff right knee"), // Bertran Nett
            "eatan" => (Self::Stick, "lame"), // Gile Tarn
            "a2gpk" => (Self::HipHitch, "lame"), // Gile Pike
            "b5ewk" => (Self::Sweep, "lame"), // Ewart Crake
            "danqn" => (Self::Drag, "lame"), // Ansel Quern
            "fe2tn" => (Self::Guarded, "lame"), // Ewart Tarn
            "hewsk" => (Self::LockedRight, "lame"), // Corin Skell
            "g6cbb" => (Self::Peg, "lame"),  // Cobb Hawser
            "p002k" => (Self::TurnedIn, "club foot"), // Bertran Brant
            "p0021" => (Self::ShortStep, "lame"), // Havise Bram
            _ => return None,
        };
        conditions.iter().any(|c| c == condition).then_some(walk)
    }

    /// Two footfalls, measured in metres. The middle number is the
    /// cruising speed in m/s. A positive bias gets off the left foot
    /// early, a negative one off the right.
    fn rhythm(self) -> (f64, f64, f64) {
        match self {
            Self::Roll => (0.90, 1.12, 0.0),
            Self::StraightRight => (1.18, 1.55, -0.15),
            Self::Stick => (0.96, 1.10, 0.19),
            Self::HipHitch => (1.02, 1.23, 0.21),
            Self::Sweep => (1.04, 1.18, -0.23),
            Self::Drag => (0.98, 1.20, 0.17),
            Self::Guarded => (1.16, 1.50, -0.10),
            Self::LockedRight => (1.12, 1.36, -0.19),
            Self::Peg => (0.84, 1.02, -0.24),
            Self::TurnedIn => (1.14, 1.51, 0.12),
            Self::ShortStep => (1.08, 1.42, 0.14),
        }
    }

    pub fn stride_m(self) -> f32 {
        self.rhythm().0 as f32
    }

    /// Keep the existing distance accumulator, including saves, reroutes
    /// and the host's last few steps across a threshold. Only leg length
    /// and the walk's fixed stride convert it to personal cycles.
    pub fn cycles(self, gait_phase: f64) -> f64 {
        gait_phase / (GAIT_CADENCE * self.rhythm().0)
    }

    pub fn pace(self, gait_phase: f64) -> f64 {
        let (_, speed, bias) = self.rhythm();
        let load = (self.cycles(gait_phase) * std::f64::consts::TAU).sin();
        // Ease at both transfers. Even Petronel, who favours neither
        // side, pauses a little as she shifts her weight across.
        speed * (0.94 + 0.12 * load * load + bias * load)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limps_require_both_a_matching_id_and_an_authored_condition() {
        let walk = |who, fact: &str| Limp::from_sheet(&ActorId::from_raw(who), &[fact.into()]);
        assert_eq!(walk("eatan", "lame"), Some(Limp::Stick));
        assert_eq!(walk("eatan", "failing sight"), None);
        assert_eq!(walk("p002d", "lame"), None);
        assert_eq!(walk("p002k", "stiff right knee"), None);
        assert_eq!(walk("x0001", "lame"), None);
        assert_eq!(walk("a3crk", "gout"), None);
    }
}
