//! Where Ilse, Conny and Sven stand when a new city is first seen.
//!
//! Their sheets have them nearer to the church. A run without the game leaves them there,
//! and so do the tests, which stand beside them. A save has everybody where they were.

use cathedral_sim::WorldSeed;

pub struct Standing {
    pub id: &'static str,
    /// `x` and `z` on the plan.
    pub at: [f64; 2],
    /// As the player's: 0 looks at the church, and more turns to the left.
    pub yaw_degrees: f64,
}

/// Seven to nine metres before the player, on either side of the way to the doors. All
/// three are half turned to the player, and to the sun, which is over +X in the morning.
pub const FIRST_SCENE: [Standing; 3] = [
    // Sven owes Conny for a fish, and has his eyes on him.
    Standing {
        id: "sv3n1",
        at: [-3.0, 131.7],
        yaw_degrees: -137.0,
    },
    Standing {
        id: "cb947",
        at: [-1.8, 133.0],
        yaw_degrees: -145.0,
    },
    // Ilse is hungry, and over there they sell apples.
    Standing {
        id: "k0fb1",
        at: [2.0, 131.3],
        yaw_degrees: -135.0,
    },
];

pub(super) fn set(scene: &[Standing], seed: &mut WorldSeed) {
    for who in scene {
        let mut sheets = seed.characters.iter_mut();
        if let Some(sheet) = sheets.find(|sheet| sheet.id.as_str() == who.id) {
            [sheet.position_m.x, sheet.position_m.z] = who.at;
            sheet.facing_yaw = who.yaw_degrees.to_radians();
        }
    }
}
