//! One question about heights for every builder of the private city: the ground
//! at a point, the lift of a house, and the lift of the Lanthorn.
//!
//! A lift is added to the local heights a builder already has. Ask once for
//! each object, and use the same number for its mesh, its solids and its loose
//! parts.

use super::{Profile, Terrain, View, land::Land};
use crate::city::{
    self, CUT_STEP_M, CityMaterials,
    foundations::{FLOORS, LANDINGS, TERRACED, column, places, terraced_ground},
    plan,
    street_ground::{self, StreetGround},
    wall_ground::stand::{River, river},
};
use crate::controller::CollisionWorld;
use bevy::prelude::*;
use cathedral_sim::street_surface::SupportId;
use std::{collections::BTreeMap, sync::OnceLock};

#[cfg(test)]
mod tests;

const LANTHORN: &str = "named_lanthorn";
/// The closed domain of the regional terrain.
const X: [f64; 2] = [-402.5, 385.];
pub(super) const Z: [f64; 2] = [-500., 390.];
/// Where the land ends and the bed of the Serle begins.
pub(in crate::city) const BANK_X: f32 = X[0] as f32;

pub(super) struct Heights {
    field: Terrain,
    lifts: BTreeMap<String, f64>,
    /// The landing outside each street door, above its shell. Empty when flat.
    landings: BTreeMap<String, f64>,
    /// The street ground with all its landings. Only a whole town has it.
    land: Option<&'static Land>,
}

impl Heights {
    /// Every building in the plan has a row, and no row is left over. The level city takes
    /// the houses from the table of the terraced one, but none of its heights. The tables
    /// of A and B are input, so a house there can move without a new build.
    fn load(profile: Profile, river: &River) -> Self {
        static LANDS: [OnceLock<Land>; 4] = [const { OnceLock::new() }; 4];
        let tables = ["lyft.tsv", "dorrar.tsv"].map(|name| match profile {
            Profile::Flat | Profile::City => TERRACED.to_owned(),
            #[cfg(test)]
            _ => crate::terrain_trial::input::data(name),
            #[cfg(not(test))]
            _ => panic!("{name} of {profile:?} is not in the game"),
        });
        let mut heights = Self::read(profile, &tables[0]);
        heights.landings = landings(profile, &tables[1]);
        let city = super::plan::load();
        for building in &city.buildings {
            heights.lift(&building.id);
        }
        assert_eq!(heights.lifts.len(), city.buildings.len());
        let places = match profile {
            Profile::Flat => BTreeMap::new(),
            _ => places(&heights.lifts, &heights.landings),
        };
        heights.land =
            Some(LANDS[profile as usize].get_or_init(|| Land::new(profile, &places, river)));
        heights
    }

    fn read(profile: Profile, text: &str) -> Self {
        let mut lifts = column(text, names(profile)[0], FLOORS);
        if profile == Profile::Flat {
            lifts.values_mut().for_each(|lift| *lift = 0.);
        }
        Self {
            field: Terrain::new(profile).unwrap(),
            lifts,
            landings: BTreeMap::new(),
            land: None,
        }
    }

    pub(super) fn lift(&self, id: &str) -> f32 {
        let lift = self.lifts.get(id);
        *lift.unwrap_or_else(|| panic!("{id} has no lift")) as f32
    }
}

/// Height and slope. Beyond the terrain the land keeps the height of the nearest
/// limit. The Serle and its far bank are not land, and stay on today's level.
fn sample(field: Terrain, at: Vec2) -> [f32; 3] {
    let [x, z] = at.to_array().map(f64::from);
    if x < X[0] {
        return [0.; 3];
    }
    let nearest = [x.min(X[1]), z.clamp(Z[0], Z[1])];
    let [y, dx, dz] = field
        .sample(nearest)
        .unwrap_or_else(|| panic!("no ground at {at:?}"))
        .map(|v| v as f32);
    [
        y,
        if nearest[0] == x { dx } else { 0. },
        if nearest[1] == z { dz } else { 0. },
    ]
}

/// The division of the streets with the raised banks of the Cut, and with the
/// trial steps if they are asked for. No height is part of it, so every profile
/// has the same one but the terraced city, whose streets end at its walls.
pub(super) fn streets(profile: Profile) -> &'static StreetGround {
    static STREETS: OnceLock<StreetGround> = OnceLock::new();
    if profile == Profile::City {
        return terraced_ground();
    }
    STREETS.get_or_init(|| {
        let (city, land) = (plan::load(), SupportId(3));
        let ramps = std::array::from_fn(|i| SupportId(21 + i as u32));
        #[cfg(test)]
        if let Some(which) = crate::terrain_trial::input::steps() {
            let steps = SupportId(28);
            return StreetGround::with_steps(&city, land, ramps, &[], which, steps).unwrap();
        }
        StreetGround::new(&city, land, ramps, &[]).unwrap()
    })
}

fn in_the_church(at: Vec2) -> bool {
    static RING: OnceLock<Vec<[f32; 2]>> = OnceLock::new();
    let ring = RING.get_or_init(|| {
        let mut houses = plan::load().buildings.into_iter();
        let church = houses.find(|house| house.id == LANTHORN);
        church.expect("the Lanthorn").polygon
    });
    city::point_in_polygon(at, ring)
}

/// The columns with the floors and the landings of a city. The level one has neither,
/// but every house of it is in the table.
fn names(profile: Profile) -> [&'static str; 2] {
    match profile {
        Profile::A => ["A"; 2],
        Profile::B => ["B"; 2],
        Profile::Flat | Profile::City => ["floor", "landing"],
    }
}

fn landings(profile: Profile, text: &str) -> BTreeMap<String, f64> {
    match profile {
        Profile::Flat => BTreeMap::new(),
        _ => column(text, names(profile)[1], LANDINGS),
    }
}

impl View {
    /// The terraced city, as the game plays in it.
    pub(crate) fn terraces() -> Self {
        Self::on_ground(Profile::City)
    }

    fn on_ground(profile: Profile) -> Self {
        let river = river(&plan::load(), &Terrain::new(profile).unwrap());
        Self {
            #[cfg(test)]
            closed: false,
            profile,
            river,
            #[cfg(test)]
            nav: None,
            heights: Heights::load(profile, &river),
        }
    }

    /// Any of the four cities.
    #[cfg(test)]
    pub(crate) fn town(profile: Profile, closed: bool) -> Self {
        Self {
            closed,
            ..Self::on_ground(profile)
        }
    }

    /// The same town on another ground, to look at that ground alone.
    #[cfg(test)]
    pub(super) fn on(mut self, land: &'static Land) -> Self {
        self.heights.land = Some(land);
        self
    }

    pub(super) fn land(&self) -> &'static Land {
        self.heights.land.expect("the ground of the town")
    }

    /// The street's height at a point, landings and level places included, but
    /// without paving, kerbs and the bank of the Cut. Below the houses and
    /// beyond the plan it is the terrain's.
    pub(crate) fn ground(&self, at: Vec2) -> f32 {
        let street = self.land().street(at);
        street.unwrap_or_else(|| self.terrain(at)[0])
    }

    /// What a foot stands on: the street with its landings and level places, the bank
    /// of the Cut with its kerb and its ramps, the treads of the stairs, and the floor
    /// of the church. `None` in every other house, in a wall and beyond the plan.
    #[allow(dead_code)] // The game asks when it stands on the terraces.
    pub(crate) fn height(&self, at: Vec2) -> Option<f32> {
        let p = at.to_array().map(f64::from);
        let mut stairs = match self.profile {
            Profile::City => cathedral_sim::terrain::stairs().iter(),
            _ => [].iter(),
        };
        if let Some(stair) = stairs.find(|stair| stair.holds(p)) {
            return Some(stair.tread(p) as f32);
        }
        self.stands()(at)
    }

    /// The same without the stairs, for whoever has no view at hand.
    fn stands(&self) -> impl Fn(Vec2) -> Option<f32> + Send + Sync + use<> {
        let (land, field, church) = (self.land(), self.heights.field, self.church());
        let streets = streets(self.profile);
        move |at| {
            let p = at.to_array().map(f64::from);
            if let Some(street) = land.street(at) {
                return Some(street + streets.bank_y(p) as f32);
            }
            if let Some(stone) = streets.stone_y(p) {
                return Some(sample(field, at)[0] + stone as f32);
            }
            in_the_church(at).then_some(church)
        }
    }

    /// The regional terrain alone, with its rise along X and along Z.
    pub(in crate::city) fn terrain(&self, at: Vec2) -> [f32; 3] {
        sample(self.heights.field, at)
    }

    /// How far the bank of the Cut stands above the street at a point.
    pub(crate) fn bank(&self, at: Vec2) -> f32 {
        streets(self.profile).bank_y(at.to_array().map(f64::from)) as f32
    }

    /// The height under a foot everywhere, for whoever has no view at hand: that of
    /// `height`, but without the stairs, which `Ground` makes a slope of. Where nobody
    /// can stand it is the terrain's.
    pub(crate) fn feet(&self) -> impl Fn(Vec2) -> f32 + Send + Sync + use<> {
        let (stands, field) = (self.stands(), self.heights.field);
        let streets = streets(self.profile);
        move |at| {
            stands(at).unwrap_or_else(|| {
                sample(field, at)[0] + streets.bank_y(at.to_array().map(f64::from)) as f32
            })
        }
    }

    /// The lift of what is made for the level flags, a full step above the
    /// street. The bank slopes down towards every opening in it.
    pub(crate) fn flags(&self, at: Vec2) -> f32 {
        self.ground(at) + self.bank(at) - CUT_STEP_M
    }

    /// The Cut's stone on its sloping street, and that of the trial steps if
    /// the town has them. The heights here already have the bank, so nothing
    /// may add the old profile to them again.
    pub(in crate::city) fn build_cut(
        &self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &CityMaterials,
        plan: &plan::CityPlan,
        solids: &mut CollisionWorld,
    ) {
        commands.insert_resource(city::CutMarginProfile::default());
        street_ground::build_cut(
            commands,
            meshes,
            materials,
            plan,
            solids,
            streets(self.profile),
            &|at| self.ground(at),
        );
        let ground = streets(self.profile);
        street_ground::build_stair(commands, meshes, materials, solids, ground, &|at| {
            self.ground(at)
        });
        street_ground::build_steps(commands, meshes, materials, solids, ground, &|at| {
            self.ground(at)
        });
    }

    /// The lift of a building by its id in the plan. The towers of River Gate
    /// stand on its own level ground.
    pub(crate) fn town_lift(&self, id: &str) -> f32 {
        match id {
            "gate_river_1" | "gate_river_2" => self.river.gate.bottom_y,
            _ => self.heights.lift(id),
        }
    }

    /// The landing outside a street door, above the shell of its house. The
    /// flat control has none.
    pub(crate) fn town_landing(&self, id: &str) -> Option<f32> {
        self.heights.landings.get(id).map(|&y| y as f32)
    }

    /// The Lanthorn stands on one level, floor and towers alike.
    pub(crate) fn church(&self) -> f32 {
        self.town_lift(LANTHORN)
    }
}
