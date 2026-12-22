//! One question about heights for every builder of the private city: the ground
//! at a point, the lift of a house, and the lift of the Lanthorn.
//!
//! A lift is added to the local heights a builder already has. Ask once for
//! each object, and use the same number for its mesh, its solids and its loose
//! parts. On the River street every answer here is zero, so that delivery keeps
//! its own measured seats.

use super::{Profile, Terrain, View, hill::Hill, land::Land};
use crate::city::{
    self, CUT_STEP_M, CityMaterials, plan,
    street_ground::{self, StreetGround},
    wall_ground::stand::River,
};
use crate::controller::CollisionWorld;
use bevy::prelude::*;
use cathedral_sim::street_surface::SupportId;
use std::{collections::BTreeMap, sync::OnceLock};

const LANTHORN: &str = "named_lanthorn";
/// The closed domain of the regional terrain.
const X: [f64; 2] = [-402.5, 385.];
pub(super) const Z: [f64; 2] = [-500., 390.];
/// Where the land ends and the bed of the Serle begins.
pub(in crate::city) const BANK_X: f32 = X[0] as f32;

pub(super) struct Heights {
    field: Terrain,
    /// Only for pictures of a steeper town. The lifts have it already.
    hill: Option<Hill>,
    lifts: BTreeMap<String, f32>,
    /// The landing outside each street door, above its shell. Empty when flat.
    landings: BTreeMap<String, f32>,
    /// The street ground with all its landings. Only a whole town has it.
    land: Option<&'static Land>,
}

impl Heights {
    /// The table is input, so a house can move without a new build. Every
    /// building in the plan has a row, and no row is left over.
    fn load(profile: Profile, river: &River) -> Self {
        static LANDS: [OnceLock<Land>; 3] = [const { OnceLock::new() }; 3];
        let mut heights = Self::read(profile, &crate::terrain_trial::input::data("lyft.tsv"));
        heights.landings = landings(profile, &crate::terrain_trial::input::data("dorrar.tsv"));
        let city = super::plan::load();
        for building in &city.buildings {
            heights.lift(&building.id);
        }
        assert_eq!(heights.lifts.len(), city.buildings.len());
        if profile != Profile::Flat {
            assert!(heights.landings.keys().eq(heights.lifts.keys()));
        }
        if let Some(text) = crate::terrain_trial::input::hill() {
            assert_eq!(profile, Profile::A, "the hill is measured from A");
            heights.climb(&city, Hill::read(&text));
        }
        let hill = heights.hill.as_ref();
        let land = LANDS[profile as usize].get_or_init(|| {
            let land = Land::new(profile, river);
            match hill {
                Some(hill) => land.raised(hill),
                None => land,
            }
        });
        // A town with trial steps can have a house or two at another height, and
        // so a table of its own. The wrong one would show in no picture.
        if hill.is_none() && profile != Profile::Flat {
            for seat in &land.seats {
                let (id, wanted) = (&seat.building, seat.datum_y);
                let lift = heights.lifts[id];
                assert!(
                    (f64::from(lift) - wanted).abs() < 0.001,
                    "{id} is at {lift} in the table and at {wanted} on the ground"
                );
            }
        }
        heights.land = Some(land);
        heights
    }

    /// Each house goes up as far as the ground at its street door, or at its
    /// middle if it has none. Its landing is then as good as before.
    fn climb(&mut self, city: &plan::CityPlan, hill: Hill) {
        let doors = city::door_edges();
        for building in &city.buildings {
            let ring = &building.polygon;
            let at = match doors.get(&building.id) {
                Some(&edge) => {
                    let ends = [ring[edge], ring[(edge + 1) % ring.len()]];
                    let [a, b] = ends.map(Vec2::from_array);
                    a.midpoint(b)
                }
                None => city::polygon_center(ring),
            };
            let rise = hill.at(at.to_array().map(f64::from))[0];
            *self.lifts.get_mut(&building.id).unwrap() += rise;
        }
        self.hill = Some(hill);
    }

    fn read(profile: Profile, text: &str) -> Self {
        let mut lines = text.lines();
        assert_eq!(lines.next(), Some("hus\tA\tB\tkalla"));
        let mut lifts = BTreeMap::new();
        for line in lines {
            let row = line.split('\t').collect::<Vec<_>>();
            assert_eq!(row.len(), 4, "{line}");
            let [a, b] = [1, 2].map(|i| {
                let lift = row[i].parse::<f32>().unwrap();
                assert!((0. ..=20.).contains(&lift), "{line}");
                lift
            });
            let lift = match profile {
                Profile::Flat => 0.,
                Profile::A => a,
                Profile::B => b,
            };
            assert!(lifts.insert(row[0].to_owned(), lift).is_none(), "{line}");
        }
        Self {
            field: Terrain::new(profile).unwrap(),
            hill: None,
            lifts,
            landings: BTreeMap::new(),
            land: None,
        }
    }

    pub(super) fn lift(&self, id: &str) -> f32 {
        *self
            .lifts
            .get(id)
            .unwrap_or_else(|| panic!("{id} has no lift"))
    }

    /// Height and slope. Beyond the terrain the land keeps the height of the
    /// nearest limit. The Serle and its far bank are not land, and stay on
    /// today's level.
    fn sample(&self, at: Vec2) -> [f32; 3] {
        let [x, z] = at.to_array().map(f64::from);
        if x < X[0] {
            return [0.; 3];
        }
        let nearest = [x.min(X[1]), z.clamp(Z[0], Z[1])];
        let mut ground = self
            .field
            .sample(nearest)
            .unwrap_or_else(|| panic!("no ground at {at:?}"))
            .map(|v| v as f32);
        if let Some(hill) = &self.hill {
            for (value, rise) in ground.iter_mut().zip(hill.at(nearest)) {
                *value += rise;
            }
        }
        let [y, dx, dz] = ground;
        [
            y,
            if nearest[0] == x { dx } else { 0. },
            if nearest[1] == z { dz } else { 0. },
        ]
    }
}

/// The division of the streets with the raised banks of the Cut, and with the
/// trial steps if they are asked for. No height is part of it, so every profile
/// has the same one.
pub(super) fn streets() -> &'static StreetGround {
    static STREETS: OnceLock<StreetGround> = OnceLock::new();
    STREETS.get_or_init(|| {
        let (city, land) = (plan::load(), SupportId(3));
        let ramps = std::array::from_fn(|i| SupportId(21 + i as u32));
        match crate::terrain_trial::input::steps() {
            Some(which) => {
                StreetGround::with_steps(&city, land, ramps, &[], which, SupportId(28)).unwrap()
            }
            None => StreetGround::new(&city, land, ramps, &[]).unwrap(),
        }
    })
}

fn landings(profile: Profile, text: &str) -> BTreeMap<String, f32> {
    let column = match profile {
        Profile::Flat => return BTreeMap::new(),
        Profile::A => 1,
        Profile::B => 2,
    };
    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some("hus\tA\tB\tsockel_A_m\tmark_mot_vagg_A_m")
    );
    lines
        .map(|line| {
            let row = line.split('\t').collect::<Vec<_>>();
            let landing = row[column].parse::<f32>().unwrap();
            assert!((-0.56..=0.26).contains(&landing), "{line}");
            (row[0].to_owned(), landing)
        })
        .collect()
}

impl View {
    /// The whole city on one profile, for pictures. The River delivery inside
    /// it still owns the gate.
    pub(crate) fn town(profile: Profile, closed: bool) -> Self {
        let view = Self::new(profile, closed);
        Self {
            heights: Some(Heights::load(profile, &view.river)),
            ..view
        }
    }

    /// The same town on another ground, to look at that ground alone.
    pub(super) fn on(mut self, land: &'static Land) -> Self {
        self.heights.as_mut().expect("the whole town").land = Some(land);
        self
    }

    pub(crate) fn is_town(&self) -> bool {
        self.heights.is_some()
    }

    pub(super) fn land(&self) -> Option<&'static Land> {
        self.heights.as_ref()?.land
    }

    /// The street's height at a point, landings and level places included, but
    /// without paving, kerbs and the bank of the Cut. Below the houses and
    /// beyond the plan it is the terrain's.
    pub(crate) fn ground(&self, at: Vec2) -> f32 {
        let street = self.land().and_then(|land| land.street(at));
        street.unwrap_or_else(|| self.terrain(at)[0])
    }

    /// The regional terrain alone, with its rise along X and along Z.
    pub(in crate::city) fn terrain(&self, at: Vec2) -> [f32; 3] {
        self.heights
            .as_ref()
            .map_or([0.; 3], |town| town.sample(at))
    }

    /// How far the bank of the Cut stands above the street at a point.
    pub(crate) fn bank(&self, at: Vec2) -> f32 {
        if self.is_town() {
            streets().bank_y(at.to_array().map(f64::from)) as f32
        } else {
            0.
        }
    }

    /// The lift of what is made for the level flags, a full step above the
    /// street. The bank slopes down towards every opening in it.
    pub(crate) fn flags(&self, at: Vec2) -> f32 {
        if self.is_town() {
            self.ground(at) + self.bank(at) - CUT_STEP_M
        } else {
            0.
        }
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
            streets(),
            &|at| self.ground(at),
        );
        street_ground::build_stair(commands, meshes, materials, solids, streets(), &|at| {
            self.ground(at)
        });
    }

    /// The lift of a building by its id in the plan. Unlike [`View::lift`] it
    /// is zero for the River houses, whose solids move when the walk begins.
    pub(crate) fn town_lift(&self, id: &str) -> f32 {
        if self.is_town() {
            self.lift(id).unwrap()
        } else {
            0.
        }
    }

    /// The landing outside a street door, above the shell of its house. There
    /// is no answer on the River street or on the flat control.
    pub(crate) fn town_landing(&self, id: &str) -> Option<f32> {
        self.heights.as_ref()?.landings.get(id).copied()
    }

    /// The Lanthorn stands on one level, floor and towers alike.
    pub(crate) fn church(&self) -> f32 {
        self.town_lift(LANTHORN)
    }
}

#[test]
fn the_land_keeps_its_edge_and_the_river_its_level() {
    let head = "hus\tA\tB\tkalla\nnamed_lanthorn\t16.4\t19.4\tprov\n";
    let field = Terrain::new(Profile::A).unwrap();
    let town = Heights::read(Profile::A, head);
    let ground = |x: f64, z: f64| town.sample(Vec2::new(x as f32, z as f32));
    assert_eq!(town.lift(LANTHORN), 16.4);
    // The church stands on its own level ground, and the mill beyond the wall
    // on that of the nearest limit.
    assert!((ground(0., 0.)[0] - 16.4).abs() < 0.001);
    let edge = field.sample([-33., Z[1]]).unwrap().map(|v| v as f32);
    assert!(edge[0] > 8.);
    assert_eq!(ground(-33., Z[1]), edge);
    assert_eq!(ground(-33., 432.), [edge[0], edge[1], 0.]);
    assert!(ground(X[0], -94.)[0] > 0.);
    assert_eq!(ground(-402.6, -94.), [0.; 3]);
    let flat = Heights::read(Profile::Flat, head);
    assert_eq!(flat.lift(LANTHORN), 0.);
    assert_eq!(flat.sample(Vec2::new(100., 100.)), [0.; 3]);
}

#[test]
#[should_panic(expected = "named_missing has no lift")]
fn a_house_without_a_lift_is_never_left_behind_in_silence() {
    Heights::read(Profile::A, "hus\tA\tB\tkalla\n").lift("named_missing");
}

#[test]
fn every_building_has_one_lift_and_the_street_answers_zero() {
    for profile in [Profile::Flat, Profile::A, Profile::B] {
        let town = View::town(profile, false);
        let church = town.church();
        assert_eq!(
            church,
            match profile {
                Profile::Flat => 0.,
                Profile::A => 16.4,
                Profile::B => 19.4,
            }
        );
        assert_eq!(town.town_lift("gate_river_1"), town.river.gate.bottom_y);
        assert!((town.ground(Vec2::ZERO) - church).abs() < 0.001);
        let street = View::new(profile, false);
        assert!(!street.is_town());
        assert_eq!([street.church(), street.ground(Vec2::ZERO)], [0.; 2]);
        assert_eq!(street.town_lift("omb_f0082"), 0.);
    }
}

#[test]
fn the_flags_of_the_cut_rise_from_the_street_and_slope_to_its_openings() {
    let town = View::town(Profile::A, false);
    let street = View::new(Profile::A, false);
    let mut heights = [0; 3];
    for z in -420..325 {
        let at = Vec2::new(-221., z as f32);
        let bank = town.bank(at);
        heights[match bank {
            0. => 0,
            CUT_STEP_M => 2,
            _ => 1,
        }] += 1;
        assert!((0. ..=CUT_STEP_M).contains(&bank), "{bank} at {at}");
        assert!((town.flags(at) - town.ground(at) - bank + CUT_STEP_M).abs() < 0.00001);
        assert_eq!(town.bank(Vec2::new(-213.5, at.y)), 0.);
        assert_eq!([street.bank(at), street.flags(at)], [0.; 2]);
    }
    // Squares, slopes and full height.
    assert!(heights.iter().all(|count| *count > 20), "{heights:?}");
}

/// The tables place the houses, and the surface is made from the same seats.
/// Both would still look right alone if one of them were an older copy.
#[test]
fn the_tables_and_the_one_ground_agree_at_every_street_door() {
    let city = plan::load();
    let edges = city::door_edges();
    for profile in [Profile::A, Profile::B] {
        let town = View::town(profile, false);
        let seats = &town.land().unwrap().seats;
        let (mut doors, mut wrong) = (0, Vec::new());
        for seat in seats {
            let id = seat.building.as_str();
            let mut check = |what: &str, found: f32, wanted: f64| {
                if (f64::from(found) - wanted).abs() > 0.001 {
                    wrong.push(format!("{id} {what} {found} not {wanted}"));
                }
            };
            check("lift", town.town_lift(id), seat.datum_y);
            let landing = town.town_landing(id).unwrap();
            check("landing", landing, seat.landing_y - seat.datum_y);

            let building = city.buildings.iter().find(|b| b.id == id).unwrap();
            let (base, eave) = city::building_verticals(building);
            let edge = edges.get(id).copied();
            let openings = city::plan_facade_openings(building, edge, base, eave);
            let Some(edge) = edge else { continue };
            let ring = &building.polygon;
            let [a, b] = [ring[edge], ring[(edge + 1) % ring.len()]].map(Vec2::from_array);
            let along = (b - a).normalize();
            let outward = -along.perp() * plan::signed_area(ring).signum();
            for door in &openings[edge] {
                if door.kind == city::OpeningKind::Door {
                    let step = a + along * door.along + outward * 0.3;
                    let y = town.ground(step) + town.bank(step);
                    check("step", y, seat.landing_y);
                    doors += 1;
                }
            }
        }
        eprintln!(
            "M2_DOORS {profile:?} seats={} doors={doors} wrong={}",
            seats.len(),
            wrong.len()
        );
        assert!(doors > 1_000, "{doors}");
        assert!(wrong.is_empty(), "{profile:?} {wrong:#?}");
    }
}
