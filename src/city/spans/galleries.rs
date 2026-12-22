//! Timber galleries across the narrower streets, with steps where the two
//! houses stand at different heights.

use super::{Ground, Lift};
use crate::city::{
    CityMaterials, CityMeshes,
    plan::{Building, CityPlan},
    point_in_polygon, spawn_rotated_box_named, stable_hash,
};
use crate::controller::CollisionWorld;
use bevy::prelude::*;

/// The middle of a gallery floor over the house's own zero.
const FLOOR_Y: f32 = 4.55;
const FLOOR_THICK: f32 = 0.26;
const DEPTH: f32 = 2.5;
const PARAPET_OUT: f32 = 1.13;
const PARAPET_THICK: f32 = 0.24;
/// The parapet and the roof, measured from the middle of the floor.
const PARAPET: [f32; 2] = [0.125, 1.975];
const ROOF_Y: f32 = 2.35;
const ROOF_THICK: f32 = 0.16;
const RIDGE_Y: f32 = 2.55;
/// Two houses this close in height share one level floor. Both ends are buried
/// in masonry, so nobody sees the half of it that each house is off by.
const LEVEL: f32 = 0.25;
const RISER: f32 = 0.18;
const TREAD: f32 = 0.30;
/// Least height from the ground to the underside of a gallery. One with less
/// lies inside the house it hangs on, where a road in the plan runs through
/// the house, and a corner of it could stick out through the wall.
pub(super) const HEADROOM: f32 = 2.1;

/// One gallery the plan calls for. Distances along it run from `shifted` in
/// the direction of `across`.
pub(super) struct GallerySpan<'a> {
    pub shifted: Vec2,
    pub street_dir: Vec2,
    pub across: Vec2,
    pub span: f32,
    pub road_width: f32,
    pub hash: u32,
    road: &'a str,
    /// The houses at the far and the near end.
    pub homes: [&'a str; 2],
    /// Where the middle of the street lies.
    street: f32,
}

/// Every gallery in the city. A gallery only spawns where a building of two
/// storeys or more actually stands on each side, so every one is seated in
/// masonry rather than floating.
pub(super) fn plan_galleries(plan: &CityPlan) -> Vec<GallerySpan<'_>> {
    let tall_building_at = |point: Vec2| -> Option<&Building> {
        plan.buildings.iter().find(|building| {
            building.levels >= 2
                && building.use_name != "bridge"
                && point_in_polygon(point, &building.polygon)
        })
    };
    let mut galleries = Vec::new();
    for road in &plan.roads {
        if !(2.0..=5.5).contains(&road.width_m) {
            continue;
        }
        for (segment_index, pair) in road.points.windows(2).enumerate() {
            let a = Vec2::from_array(pair[0]);
            let b = Vec2::from_array(pair[1]);
            let length = a.distance(b);
            if length < 12.0 {
                continue;
            }
            let hash = stable_hash(&format!("gallery-{}-{segment_index}", road.id));
            if hash % 2 != 0 {
                continue;
            }
            let t = 0.3 + (hash % 41) as f32 / 100.0;
            let center = a.lerp(b, t);
            let street_dir = (b - a) / length;
            let across = Vec2::new(-street_dir.y, street_dir.x);
            // Both flanks must carry a tall building right at the street edge;
            // façades sit at varying setbacks, so probe outward until one is
            // found and seat the gallery that deep into it.
            let seat = |side: f32| {
                [0.7_f32, 1.6, 2.6].into_iter().find_map(|extra| {
                    tall_building_at(center + across * side * (road.width_m * 0.5 + extra))
                        .map(|building| (extra, building.id.as_str()))
                })
            };
            let (Some((seat_a, home_a)), Some((seat_b, home_b))) = (seat(1.0), seat(-1.0)) else {
                continue;
            };
            let shift = (seat_a - seat_b) * 0.5;
            galleries.push(GallerySpan {
                shifted: center + across * shift,
                street_dir,
                across,
                span: road.width_m + seat_a + seat_b + 1.6,
                road_width: road.width_m,
                hash,
                road: &road.name,
                homes: [home_a, home_b],
                street: -shift,
            });
        }
    }
    galleries
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Part {
    Floor,
    Step,
    Parapet,
    Gable,
    Roof,
    Ridge,
}

/// One box of a gallery. `along` and `y` are its two limits along the gallery
/// and in height, `out` its middle along the street and `depth` its size there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Piece {
    pub part: Part,
    pub along: [f32; 2],
    pub y: [f32; 2],
    pub out: f32,
    pub depth: f32,
}

/// The floor of one gallery: level, or two levels joined by a flight over the
/// middle of the street. Distances run toward the higher house, so they carry
/// the sign `toward`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Deck {
    pub low: f32,
    pub high: f32,
    /// Where the flight leaves the low floor and where it meets the high one.
    pub flight: [f32; 2],
    risers: usize,
    toward: f32,
    half: f32,
}

impl GallerySpan<'_> {
    /// From the ground under its middle to its underside.
    pub fn headroom(&self, ground: Ground, lift: Lift) -> f32 {
        self.deck(lift).low - FLOOR_THICK * 0.5 - ground(self.shifted)
    }

    pub fn deck(&self, lift: Lift) -> Deck {
        let [far, near] = self.homes.map(|id| lift(id) + FLOOR_Y);
        let toward = if far < near { -1.0 } else { 1.0 };
        let (low, high) = (far.min(near), far.max(near));
        let street = self.street * toward;
        let half = self.span * 0.5;
        if high - low <= LEVEL {
            let middle = (low + high) * 0.5;
            return Deck {
                low: middle,
                high: middle,
                flight: [half; 2],
                risers: 0,
                toward,
                half,
            };
        }
        let risers = ((high - low) / RISER).ceil() as usize;
        let run = ((risers - 1) as f32 * TREAD).min(self.road_width - 0.8);
        Deck {
            low,
            high,
            flight: [street - run * 0.5, street + run * 0.5],
            risers,
            toward,
            half,
        }
    }
}

impl Deck {
    /// The floor under the roof that covers this distance along the gallery.
    /// The high roof begins at the foot of the flight.
    pub fn floor_at(&self, along: f32) -> f32 {
        if along * self.toward < self.flight[0] + 0.15 {
            self.low
        } else {
            self.high
        }
    }

    pub fn pieces(&self) -> Vec<Piece> {
        let mut pieces = Vec::new();
        let mut add = |part, along: [f32; 2], y: [f32; 2], out: f32, depth: f32| {
            // Back to the gallery's own direction.
            let [a, b] = along.map(|w| w * self.toward);
            pieces.push(Piece {
                part,
                along: [a.min(b), a.max(b)],
                y,
                out,
                depth,
            });
        };
        let slab = |y: f32, thick: f32| [y - thick * 0.5, y + thick * 0.5];
        let [foot, head] = self.flight;
        let half = self.half;
        let stepped = self.risers > 0;

        add(
            Part::Floor,
            [-half, foot],
            slab(self.low, FLOOR_THICK),
            0.0,
            DEPTH,
        );
        if stepped {
            add(
                Part::Floor,
                [head, half],
                slab(self.high, FLOOR_THICK),
                0.0,
                DEPTH,
            );
            let treads = self.risers - 1;
            let tread = (head - foot) / treads as f32;
            let rise = (self.high - self.low) / self.risers as f32;
            for index in 0..treads {
                let start = foot + tread * index as f32;
                add(
                    Part::Step,
                    [start, start + tread],
                    slab(self.low + rise * (index + 1) as f32, FLOOR_THICK),
                    0.0,
                    // Between the parapets, which close off its ends.
                    DEPTH - PARAPET_THICK * 2.0,
                );
            }
        }
        // Half-timbered parapet walls. Along the flight they reach from under
        // the low floor to the high floor's own parapet.
        for side in [-1.0, 1.0] {
            let mut wall =
                |along, y| add(Part::Parapet, along, y, side * PARAPET_OUT, PARAPET_THICK);
            wall([-half, foot], PARAPET.map(|y| self.low + y));
            if stepped {
                wall(
                    [foot, head],
                    [self.low - FLOOR_THICK * 0.5, self.high + PARAPET[1]],
                );
                wall([head, half], PARAPET.map(|y| self.high + y));
            }
        }
        // A slate hood. The high one starts over the foot of the flight, which
        // keeps the headroom on every step.
        let end = half + 0.3;
        let low_end = if stepped { foot } else { end };
        for (part, y, thick, depth) in [
            (Part::Roof, ROOF_Y, ROOF_THICK, 3.1),
            (Part::Ridge, RIDGE_Y, 0.14, 1.1),
        ] {
            add(part, [-end, low_end], slab(self.low + y, thick), 0.0, depth);
            if stepped {
                add(
                    part,
                    [foot - 0.15, end],
                    slab(self.high + y, thick),
                    0.0,
                    depth,
                );
            }
        }
        if stepped {
            // The board that closes the gap between the two hoods and carries
            // the end of the high one on the parapets.
            let under = ROOF_Y - ROOF_THICK * 0.5;
            add(
                Part::Gable,
                [foot - 0.10, foot],
                [
                    (self.low + under).min(self.high + PARAPET[1]),
                    self.high + under,
                ],
                0.0,
                DEPTH,
            );
        }
        pieces
    }
}

/// Timber galleries spanning the narrower streets at first-floor height — the
/// bridges full of onlookers in `the_bellstand_001.png`.
pub(in crate::city) fn build_street_galleries(
    commands: &mut Commands,
    meshes: &CityMeshes,
    materials: &CityMaterials,
    plan: &CityPlan,
    collision_world: &mut CollisionWorld,
    ground: Ground,
    lift: Lift,
) {
    let mut galleries = plan_galleries(plan);
    galleries.retain(|gallery| gallery.headroom(ground, lift) >= HEADROOM);
    for gallery in &galleries {
        let yaw = (-gallery.across.y).atan2(gallery.across.x);
        for piece in gallery.deck(lift).pieces() {
            let [a, b] = piece.along;
            let at =
                gallery.shifted + gallery.across * ((a + b) * 0.5) + gallery.street_dir * piece.out;
            let center = Vec3::new(at.x, (piece.y[0] + piece.y[1]) * 0.5, at.y);
            let size = Vec3::new(b - a, piece.y[1] - piece.y[0], piece.depth);
            let (material, name) = match piece.part {
                Part::Floor => (
                    &materials.timber,
                    format!("Street gallery over {}", gallery.road),
                ),
                Part::Step => (&materials.timber, "Street gallery step".into()),
                Part::Parapet => (&materials.half_timber, "Street gallery parapet".into()),
                Part::Gable => (&materials.timber, "Street gallery gable board".into()),
                Part::Roof => (&materials.slate, "Street gallery roof".into()),
                Part::Ridge => (&materials.slate, "Street gallery roof ridge".into()),
            };
            spawn_rotated_box_named(commands, meshes, material, center, size, yaw, name);
            if matches!(piece.part, Part::Floor | Part::Step) {
                crate::city::add_rotated_box_collider_at(collision_world, center, size, yaw);
            }
        }
    }
    info!("spanned {} street galleries", galleries.len());
}
