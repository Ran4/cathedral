//! The wagon itself: the bed with its sides, a wheel, the bar and the shafts before it, and the load.
//! `scripts/animals/wagon.py` makes them, and `build_animals.py --forms` says how they are packed.
use super::super::forms::Form;
use bevy::prelude::*;

static PACK: &[u8] = include_bytes!("../../../assets/figures/wagon.bin");

/// In the order of `PARTS` in wagon.py.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    /// With the axles, in the frame of the wagon, as the load is.
    Bed,
    /// About its hub, rolling along Z.
    Wheel,
    /// One metre long about its middle.
    Bar,
    /// In the frame of the horse, and joined to its harness.
    Shafts,
    GrainLeft,
    GrainRight,
    Wool,
    Cloth,
}

impl Part {
    pub const ALL: [Self; 8] = [
        Self::Bed,
        Self::Wheel,
        Self::Bar,
        Self::Shafts,
        Self::GrainLeft,
        Self::GrainRight,
        Self::Wool,
        Self::Cloth,
    ];

    fn form(self) -> Form {
        Form::of(PACK, b"WAGON001", self as usize)
    }

    pub fn mesh(self) -> Mesh {
        self.form().mesh()
    }
}

#[cfg(test)]
mod tests {
    use super::super::team::{RADIUS, TRACK};
    use super::*;
    use std::f32::consts::TAU;

    fn points(part: Part) -> (Vec<Vec3>, Vec<u16>) {
        (part.form().places(), part.form().triangles())
    }

    #[test]
    fn road_cart_wheel_has_timber_from_hub_to_rim_and_a_matching_rolling_radius() {
        let (points, triangles) = points(Part::Wheel);
        let radius = points.iter().map(|p| p.y.hypot(p.z)).fold(0., f32::max);
        assert!((radius - RADIUS).abs() < 0.0001, "{radius}");
        // Count directions with a triangle spanning the gap. A tyre and
        // hub alone can rotate correctly without any visible motion.
        let mut spokes = [false; 12];
        for face in triangles.chunks_exact(3) {
            let face = [face[0], face[1], face[2]].map(|i| points[usize::from(i)]);
            if face.iter().any(|p| p.length() < 0.12)
                && let Some(p) = face.iter().find(|p| p.length() > 0.42)
            {
                let sector = (p.y.atan2(p.z) * 12. / TAU).round() as i32;
                spokes[sector.rem_euclid(12) as usize] = true;
            }
        }
        assert!(spokes.into_iter().all(|present| present));
    }

    /// People go round it by the measures in the simulation (`PARTS` in wagon.rs there): half its
    /// length is 1.6 m, and half its breadth 1.2 m, over which the hubs have always stood 3 cm.
    #[test]
    fn the_wagon_and_its_load_keep_within_the_measures_that_people_go_by() {
        for part in Part::ALL {
            let (points, triangles) = points(part);
            assert!(
                triangles.iter().all(|&k| usize::from(k) < points.len()),
                "{part:?}"
            );
            assert!(!triangles.is_empty(), "{part:?}");
            if matches!(part, Part::Wheel | Part::Bar | Part::Shafts) {
                continue;
            }
            for p in points {
                assert!(p.x.abs() < 1.24 && p.z.abs() < 1.6, "{part:?} {p}");
                assert!(p.y > 0.3 && p.y < 1.6, "{part:?} {p}");
                // Clear of the wheels, but for the axles that they turn on.
                let hub = Vec2::new(RADIUS, p.z.signum());
                let in_wheel = Vec2::new(p.y, p.z).distance(hub) < RADIUS + 0.02;
                let on_axle = Vec2::new(p.y, p.z).distance(hub) < 0.10;
                assert!(
                    !in_wheel || on_axle || p.x.abs() < TRACK - 0.03,
                    "{part:?} {p}"
                );
            }
        }
    }
}
