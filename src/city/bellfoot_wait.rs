//! Goods along the posted wall. The two baskets and the crate are dressing,
//! not new street solids. Shelter walks must still respect their visible feet.
use bevy::prelude::Vec3;

pub(super) const CRATE_CENTER: Vec3 = Vec3::new(35.55, 0.32, -172.65);
pub(super) const CRATE_SIZE: Vec3 = Vec3::new(0.7, 0.64, 0.5);
pub(super) const BASKETS: [(f32, f32, f32, f32); 2] = [
    (35.15 + 0.55, -170.0, 0.34, 0.42),
    (35.15 + 0.5, -171.1, 0.30, 0.36),
];

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::Vec2;
    use bevy::math::Vec3Swizzles;

    #[test]
    fn bellfoot_goods_rest_along_the_wall_beyond_the_four_weather_approaches() {
        let c = CRATE_CENTER;
        let half = CRATE_SIZE * 0.5;
        let low = c - half;
        let high = c + half;
        // The porch flags run from -0.03 through +0.05, as under the baskets.
        assert!((-0.03..=0.05).contains(&low.y));
        assert!(low.x > 35.15 && high.x < 36.0 && low.z > -176.5 && high.z < -163.5);
        let distance = |p: Vec2| p.distance(p.clamp(low.xz(), high.xz()));
        for (x, z, r, _) in BASKETS {
            assert!(distance(Vec2::new(x, z)) - r > 0.99);
        }
        let nav = cathedral_sim::NavData::from_parts(
            include_str!("../../assets/world/navigation.json"),
            include_bytes!("../../assets/world/navigation.bin"),
        )
        .unwrap();
        for spot in &nav.resident_places().shelter_spots {
            assert!(distance(Vec2::new(spot.spot.xz[0] as f32, spot.spot.xz[1] as f32)) > 1.0);
        }
        for spot in nav.resident_places().patches.iter().flat_map(|p| &p.spots) {
            assert!(distance(Vec2::new(spot.xz[0] as f32, spot.xz[1] as f32)) > 1.0);
        }
        // Last legs saved in the continuing downpour. The former box cut all four.
        let node = nav.node_xz(562);
        let start = Vec2::new(node[0] as f32, node[1] as f32);
        for (x, z) in [
            (35.6609, -169.3288),
            (36.1301, -169.0143),
            (35.6500, -169.4752),
            (35.8555, -169.4570),
        ] {
            let end = Vec2::new(x, z);
            for (a, b) in [(start, end), (end, start)] {
                let t = (-168.36 - a.y) / (b.y - a.y);
                let crossing = a.lerp(b, t);
                assert!((0.0..1.0).contains(&t) && (35.35..=36.05).contains(&crossing.x));
                assert!(distance(crossing) > 2.9 && a.y.min(b.y) - high.z > 2.9);
            }
        }
    }
}
