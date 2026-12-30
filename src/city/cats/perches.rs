//! Addresses in the shipped plan, on the ground floor but for the roofs.
//! Faces and windows are zero-based. The sun comes from +X in the morning, +Z at High Wick and
//! −X late in the day, almost perpendicular to the map's east.

use std::collections::HashMap;

use bevy::{math::vec3, prelude::*};

use super::{CAT_ROOF_ANCHORS, MeshData, Perches, model::Coat};
use crate::city::{
    Building, CityPlan, OpeningKind, add_awning_batten, add_barrel, add_building_roof,
    add_oriented_box, building_verticals, ilvane, jetty_bands, plan, plan_facade_openings,
};

#[derive(Clone, Copy)]
enum Spot {
    Step(&'static str),
    Sill(&'static str, usize, usize),
    // Lid of an existing street prop, metres right of its door, then height.
    Lid(&'static str, f32, f32),
    // A new barrel on a particular wall, metres along that wall.
    Cask(&'static str, usize, f32),
    // The end of a ridge nearest the voice.
    Roof(&'static str),
}

pub(super) struct Round {
    pub(super) name: &'static str,
    pub(super) coat: Coat,
    day: [Spot; 3],
    awning: &'static str,
    roof: &'static str,
}

use Spot::*;

/// The houses whose doorstep has what one of them lies on.
#[cfg(test)]
pub(super) fn lids() -> Vec<&'static str> {
    let spots = ROUNDS.iter().flat_map(|round| round.day);
    let lids = spots.filter_map(|spot| match spot {
        Lid(house, ..) => Some(house),
        _ => None,
    });
    lids.collect()
}

// Keep the order of the five calls. Each gable presents its near end
// to the corresponding sound position, which may be over an open court.
pub(super) const ROUNDS: [Round; CAT_ROOF_ANCHORS.len()] = [
    Round {
        name: "Eelback Alley cat",
        coat: Coat::Silver,
        day: [
            Sill("omb_f0170", 2, 1),
            Step("omb_f0170"),
            Lid("omb_f0170", 1.64, 0.84),
        ],
        awning: "omb_f0167",
        roof: "omb_f0170",
    },
    Round {
        name: "Burnt Court cat",
        coat: Coat::Ginger,
        day: [
            Step("omb_f0144"),
            Sill("omb_f0136", 0, 0),
            // Farther up the oak rail of the terrace stands close beside the house.
            Cask("omb_f0144", 0, 7.0),
        ],
        awning: "omb_f0437",
        roof: "omb_f0436",
    },
    Round {
        name: "Crookneck Lane cat",
        coat: Coat::Tuxedo,
        day: [
            Sill("omb_i0396", 2, 1),
            Sill("omb_f0164", 0, 1),
            // The Lanthorn takes the late sun from every barrel near the lane.
            Roof("named_ilvane_chapel"),
        ],
        awning: "omb_f0164",
        roof: "omb_f0164",
    },
    Round {
        name: "Slate Cistern cat",
        coat: Coat::Cream,
        day: [
            Step("omb_i0545"),
            Sill("omb_f0220", 2, 1),
            Cask("omb_f0219", 2, 10.36),
        ],
        awning: "omb_f0220",
        roof: "omb_f0232",
    },
    Round {
        name: "Gaunt Passage cat",
        coat: Coat::Mackerel,
        day: [
            // The low crate beside the storehouse. The hen keeps her barrel.
            Lid("omb_i0474", -2.15, 0.58),
            Sill("named_gaunt_house", 2, 2),
            Lid("named_ferrant_house", 2.48, 0.84),
        ],
        awning: "omb_i0474",
        roof: "named_gaunt_house",
    },
];

/// Keep all the usual checks for signs, galleries and headroom.
pub(in crate::city) fn shelters(building: &str) -> bool {
    ROUNDS.iter().any(|round| round.awning == building)
}

// Local +X runs along the wall to the viewer's right, +Z looks out.
fn frame(at: Vec3, out: Vec2) -> Transform {
    Transform::from_translation(at).with_rotation(Quat::from_rotation_y(out.x.atan2(out.y)))
}

/// The same frame on lifted ground.
fn raised(frame: Transform, lift: f32) -> Transform {
    frame.with_translation(frame.translation + Vec3::Y * lift)
}

fn facade(b: &Building, edge: usize, along: Option<f32>) -> Transform {
    let a = Vec2::from_array(b.polygon[edge]);
    let end = Vec2::from_array(b.polygon[(edge + 1) % b.polygon.len()]);
    let dir = (end - a).normalize();
    let at = a + dir * along.unwrap_or(a.distance(end) * 0.5);
    frame(
        vec3(at.x, 0.0, at.y),
        -dir.perp() * plan::signed_area(&b.polygon).signum(),
    )
}

fn roof(b: &Building, voice: Vec3) -> Transform {
    if b.id == ilvane::CHAPEL {
        let (tip, out) = ilvane::tip(b);
        return frame(tip, out);
    }
    let (base, eave) = building_verticals(b);
    if b.id == "named_gaunt_house" {
        // The voice is exactly above the inset passage wall. The flat
        // roof starts there, so set the paws just inside its parapet.
        return frame(vec3(voice.x + 0.24, eave + 0.08, voice.z), Vec2::NEG_X);
    }
    let bands = jetty_bands(b, base, eave);
    let outline = bands
        .as_ref()
        .and_then(|bands| bands.last())
        .map_or(&b.polygon, |band| &band.polygon);
    let (_, ridge) = add_building_roof(
        &mut MeshData::default(),
        &mut MeshData::default(),
        outline,
        eave,
    );
    let [a, b] = ridge.expect("a gabled house");
    let (near, far) = if a.distance_squared(voice) < b.distance_squared(voice) {
        (a, b)
    } else {
        (b, a)
    };
    let along = (near - far).normalize();
    // The ridge cap stands 9 cm above the pitch and slopes down on
    // either side. Straddle it with the forepaws, facing the verge.
    frame(near + along * 0.06 + Vec3::Y * 0.068, along.xz().perp())
}

pub(in crate::city) fn build_perches(
    plan: &CityPlan,
    doors: &HashMap<String, usize>,
    timber: &mut MeshData,
    iron: &mut MeshData,
    trial: Option<&crate::city::terrain_trial::View>,
) -> Perches {
    let house = |id: &str| plan.buildings.iter().find(|b| b.id == id).expect(id);
    let door = |id: &str| facade(house(id), doors[id], None);
    // Steps, sills and roofs go up with their house, lids and casks with the
    // ground they stand on.
    let lift = |id: &str| trial.map_or(0., |view| view.town_lift(id));
    let ground = |at: Vec3| trial.map_or(0., |view| view.ground(at.xz()));
    let mut place = |spot, voice: Vec3| match spot {
        Step(id) => {
            let wall = door(id);
            // The step goes with the foot of the door.
            let wall = raised(
                wall,
                lift(id) + trial.and_then(|view| view.town_landing(id)).unwrap_or(0.),
            );
            wall * Transform::from_xyz(0.32, 0.095, 0.205)
        }
        Lid(id, right, height) => {
            let wall = door(id);
            let wall = raised(wall, ground(wall * vec3(right, 0.0, 0.55)));
            wall * Transform::from_xyz(right, height, 0.55)
        }
        Cask(id, edge, distance) => {
            let wall = facade(house(id), edge, Some(distance));
            let base = wall * vec3(0.0, -0.035, 0.55);
            let base = base + Vec3::Y * ground(base);
            add_barrel(timber, iron, base);
            wall.with_translation(base + Vec3::Y * 0.84)
        }
        Sill(id, edge, index) => {
            let b = house(id);
            let (base, eave) = building_verticals(b);
            let openings = plan_facade_openings(b, doors.get(id).copied(), base, eave);
            let window = openings[edge]
                .iter()
                .filter(|o| o.min_y() < 2.0 && o.kind == OpeningKind::Window { shutters: false })
                .nth(index)
                .expect("an unshuttered ground-floor window");
            let wall = facade(b, edge, Some(window.along));
            let wall = raised(wall, lift(id));
            // The ordinary lip projects only 14 cm. Continue it with a
            // bracketed board in the same timber batch as the barrels.
            let y = window.min_y();
            add_oriented_box(
                timber,
                wall * vec3(0.0, y - 0.04, 0.29),
                vec3(window.width * 0.5 + 0.08, 0.04, 0.16),
                (wall.rotation * Vec3::X).xz(),
            );
            for x in [-0.31, 0.31] {
                add_awning_batten(
                    timber,
                    wall * vec3(x, y - 0.36, 0.0),
                    wall * vec3(x, y - 0.07, 0.39),
                    0.035,
                );
            }
            wall * Transform::from_xyz(0.0, y, 0.26)
        }
        Roof(id) => raised(roof(house(id), voice), lift(id)),
    };
    Perches(std::array::from_fn(|i| {
        let round = &ROUNDS[i];
        let mut place = |spot| place(spot, CAT_ROOF_ANCHORS[i]);
        let [morning, noon, evening] = round.day.map(&mut place);
        let shelter = place(Step(round.awning));
        [morning, noon, evening, shelter, place(Roof(round.roof))]
    }))
}
