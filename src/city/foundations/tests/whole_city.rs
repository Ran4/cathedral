//! Every ordinary house on A and B in one run. One line per house and profile
//! goes to stdout, then all deviations together. Nothing stops at the first.
//!
//! The ground is the regional terrain, the Cut's raised bank, the level places
//! and the landings with the street builder's blend. The contact check
//! builds each lot alone on the terrain, so the bank and a neighbour's landing
//! are missing there. delivered.rs has the whole street.

use super::{
    addresses::{CUTS, try_street},
    *,
};
use city::{
    OpeningKind,
    street_ground::{Stairs, StreetGround},
};
use std::collections::BTreeSet;

/// The band, the landing change and the grades are the agreed comparisons.
/// The door's travel and the plinth are working limits until seen in the game.
pub(super) const RULES: TownRules = TownRules {
    wall: [-0.9, 0.3],
    pad_change: 0.10,
    street_grade: 0.12,
    ramp_grade: 0.16,
    door: 0.25,
    plinth: 1.80,
    cellars: &[],
};
/// The street comes down or up to a landing over this distance. Agreed with
/// the owner of the street, who builds the same.
const BLEND_M: f64 = 3.;
/// Wall left between the ground and a window, measured below that window.
const BELOW_WINDOW: f32 = 0.60;
/// Without a window: 2.10 m left under a jetty or gallery at 3.15 m.
const BLIND_WALL: f32 = 1.05;
/// The final triangles have other stations than the survey. Aim lower.
pub(super) const AIM: f64 = 0.01;

pub(super) const REBUILD: [&[&str]; 2] = [
    &[
        "named_bonded_warehouse",
        "named_gaunt_house",
        "named_gaunt_salt_1",
        "named_glaziers_guild",
        "named_saint_marens",
        "omb_f0190",
        "omb_i0036",
        "omb_i0124",
        "omb_i0169",
    ],
    &[
        "named_bellfounders_2",
        "named_bellfounders_3",
        "named_bonded_warehouse",
        "named_gaunt_house",
        "named_gaunt_salt_1",
        "named_ilvane_chapel",
        "named_saint_marens",
        "named_shambles_4",
        "named_shambles_5",
        "named_shambles_6",
        "omb_f0011",
        "omb_f0013",
        "omb_f0017",
        "omb_f0092",
        "omb_f0190",
        "omb_f0351",
        "omb_f0352",
        "omb_f0365",
        "omb_f0455",
        "omb_i0036",
        "omb_i0092",
        "omb_i0106",
        "omb_i0124",
        "omb_i0169",
        "omb_i0288",
        "omb_i0299",
        "omb_i0476",
        "reserve_church_river",
    ],
];

/// The core and the street links leave no common level for these landings. The
/// street links go first.
const NO_LEVEL: [&[&str]; 2] = [
    &[
        "omb_f0173",
        "omb_f0191",
        "omb_f0446",
        "omb_f0456",
        "omb_i0081",
        "omb_i0115",
        "omb_i0128",
        "omb_i0202",
        "omb_i0214",
        "omb_i0372",
        "omb_i0383",
        "omb_i0402",
        "omb_i0416",
        "omb_i0460",
        "omb_i0480",
        "omb_i0556",
    ],
    &[
        "named_shambles_1",
        "omb_f0049",
        "omb_f0065",
        "omb_f0082",
        "omb_f0083",
        "omb_f0085",
        "omb_f0173",
        "omb_f0186",
        "omb_f0191",
        "omb_f0446",
        "omb_f0456",
        "omb_i0020",
        "omb_i0028",
        "omb_i0081",
        "omb_i0087",
        "omb_i0115",
        "omb_i0128",
        "omb_i0137",
        "omb_i0156",
        "omb_i0186",
        "omb_i0202",
        "omb_i0211",
        "omb_i0230",
        "omb_i0288",
        "omb_i0299",
        "omb_i0369",
        "omb_i0372",
        "omb_i0374",
        "omb_i0383",
        "omb_i0402",
        "omb_i0416",
        "omb_i0460",
        "omb_i0480",
        "omb_i0495",
        "omb_i0530",
    ],
];

/// These of NO_LEVEL need no more than the agreed change over the core after
/// all. A neighbour in the same row does, or the natural height is kept.
const NOT_REGRADED: [&[&str]; 2] = [
    &["omb_f0191", "omb_f0456", "omb_i0214", "omb_i0556"],
    &["omb_f0085", "omb_i0137"],
];
/// Largest step between any landing and the ground on its edge.
const MOST_REGRADED: [f64; 2] = [0.1534, 0.1565];

/// Even the street links alone leave no level here. These keep the natural
/// height of the door, and one link is steeper than the agreed grade.
const STEEP_LINK: [&[&str]; 2] = [
    &["omb_f0456", "omb_i0214", "omb_i0402"],
    &["omb_f0085", "omb_f0456", "omb_i0137", "omb_i0402"],
];

/// In REBUILD, yet accepted by the contact check. The base is too tall at
/// Gaunt-salt, the shambles and the reserve church. At f0011 and f0017 the lot
/// lacks the Cut's raised margin.
const NOT_A_CONTACT_FAULT: [&[&str]; 2] = [
    &["named_gaunt_salt_1"],
    &[
        "named_gaunt_salt_1",
        "named_shambles_6",
        "omb_f0011",
        "omb_f0017",
        "reserve_church_river",
    ],
];

/// Ground and street continue below these four.
const PASSABLE: [&str; 4] = [
    "named_malt_house",
    "named_chain_bridge",
    "named_tally_bridge",
    "named_eel_bridge",
];

/// The door landings that reach each other, in lanes with two facing doors.
/// The street builder needs one level for each pair.
const TOUCHING: [(&str, &str); 4] = [
    ("omb_f0015", "omb_f0016"),
    ("omb_f0276", "omb_f0277"),
    ("omb_f0305", "omb_f0306"),
    ("omb_i0310", "omb_i0446"),
];

#[derive(Clone)]
pub(super) struct Lot {
    pub building: &'static city::plan::Building,
    pub door: StreetDoor,
    pub node: usize,
    /// Highest ground against each original edge, above the shell base.
    pub clear: Vec<f64>,
    /// Edge, stretch and highest ground below each ground-floor window.
    pub windows: Vec<(usize, [f64; 2], f64)>,
    /// Boundary of the ground at each original edge.
    pub ids: Vec<u32>,
    /// Edges that stand partly or wholly in another house, and what shows.
    pub shown: Vec<(usize, Vec<(BoundaryKey, [Xz; 2])>)>,
    /// Outlines of the houses that a landing might reach.
    pub facing: Vec<&'static [Xz]>,
}

/// Every house that fills its plot down to the ground. The number is its
/// place in the plan, from one.
pub(super) fn solid() -> impl Iterator<Item = (u32, &'static city::plan::Building, &'static [Xz])> {
    static RINGS: LazyLock<Vec<Vec<Xz>>> = LazyLock::new(|| {
        let ring = |b: &city::plan::Building| b.polygon.iter().map(|p| p.map(f64::from)).collect();
        CITY.buildings.iter().map(ring).collect()
    });
    (1..)
        .zip(CITY.buildings.iter().zip(RINGS.iter()))
        .map(|(id, (b, ring))| (id, b, ring.as_slice()))
        .filter(|(_, b, _)| !PASSABLE.contains(&b.id.as_str()))
}

/// Could a landing at one house reach the other?
fn within_reach(a: &[Xz], b: &[Xz]) -> bool {
    let low = |ring: &[Xz], k: usize| ring.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min);
    let high = |ring: &[Xz], k: usize| ring.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max);
    (0..2).all(|k| low(a, k) <= high(b, k) + 3. && low(b, k) <= high(a, k) + 3.)
}

pub(super) static LOTS: LazyLock<Vec<Lot>> = LazyLock::new(|| {
    let edges = city::door_edges();
    let lots = CITY.buildings.iter().filter_map(|building| {
        // The cathedral has its own builder and floor.
        if building.id == "named_lanthorn" {
            return None;
        }
        let node = NAV.door(&building.id)?.node;
        let door = *CUTS.get(&node)?;
        let (base, eave) = city::building_verticals(building);
        let edge = edges.get(&building.id).copied();
        let facade = city::plan_facade_openings(building, edge, base, eave);
        let mut windows = Vec::new();
        for (edge, wall) in facade.iter().enumerate() {
            for o in wall {
                let most = o.min_y() - base - BELOW_WINDOW;
                if matches!(o.kind, OpeningKind::Window { .. }) && most < BLIND_WALL {
                    let stretch = [-0.5, 0.5].map(|side| f64::from(o.along + o.width * side));
                    windows.push((edge, stretch, f64::from(most)));
                }
            }
        }
        let (.., own) = solid().find(|(_, b, _)| b.id == building.id)?;
        Some(Lot {
            building,
            door,
            node,
            clear: vec![f64::from(BLIND_WALL); facade.len()],
            windows,
            ids: (10..).take(facade.len()).collect(),
            shown: Vec::new(),
            facing: solid()
                .filter(|(_, b, ring)| b.id != building.id && within_reach(own, ring))
                .map(|(.., ring)| ring)
                .collect(),
        })
    });
    lots.collect()
});

impl Lot {
    /// The same lot after the changes agreed for proposal A.
    pub fn rebuilt(&self) -> Self {
        let mut lot = self.clone();
        for &change in changes(&self.building.id) {
            match change {
                Change::NoWindow { edge, along } => {
                    let count = lot.windows.len();
                    lot.windows
                        .retain(|w| w.0 != edge || along < w.1[0] || along > w.1[1]);
                    assert_eq!(lot.windows.len() + 1, count, "{}", self.building.id);
                }
                Change::StoneWall { edge, ground } => {
                    lot.windows.retain(|w| w.0 != edge);
                    lot.clear[edge] = ground;
                }
                Change::TallDoor(drop) => {
                    lot.door.bottom -= drop;
                    lot.door.height += drop;
                }
                Change::Cellar(_) | Change::Drain { .. } => {}
            }
        }
        lot
    }

    pub fn plan(
        &self,
        datum: Datum,
        local_rise: f32,
        aim: f64,
        sample: impl FnMut(Xz) -> Option<[f64; 3]>,
    ) -> Result<FoundationPlan, FoundationError> {
        let (base, eave) = city::building_verticals(self.building);
        let approaches: Vec<_> = NAV.adjacency()[self.node]
            .iter()
            .map(|edge| Approach {
                target: stop(edge.to),
                way: Way::Street,
                local_rise: 0.,
            })
            .collect();
        let access = Access {
            blend_m: BLEND_M,
            stop: Some(stop(self.node)),
            approaches: &approaches,
            ..entrance(StreetDoor {
                local_rise,
                ..self.door
            })
        };
        let walls: Vec<_> = self
            .clear
            .iter()
            .zip(&self.ids)
            .map(|(clear, &id)| Wall::Ground {
                boundary: BoundaryKey { support: ROAD, id },
                solid: HOUSE,
                max_local_y: clear - aim,
            })
            .collect();
        let mut house = plan(
            &HouseInput {
                building: &self.building.id,
                polygon: &self.building.polygon,
                shell: [base, eave],
                datum,
                walls: &walls,
                accesses: &[access],
                ..house()
            },
            sample,
        )?;
        for &(edge, along, most) in &self.windows {
            house.keep_below(edge, along, most - aim)?;
        }
        for ring in &self.facing {
            house.end_landings_at(ring)?;
        }
        for (edge, stretches) in &self.shown {
            house.show_wall(*edge, stretches)?;
        }
        Ok(house)
    }

    pub fn seated(
        &self,
        seat: &TownSeat,
        terrain: Terrain,
    ) -> Result<FoundationPlan, FoundationError> {
        self.plan(Datum::Fixed(seat.datum_y), seat.local_rise, 0., |q| {
            terrain.sample(q)
        })
    }
}

/// The regional ground less the agreed drains. The gradient is the terrain's.
pub(super) fn drained(terrain: Terrain, drains: &[Drain], q: Xz) -> Option<[f64; 3]> {
    let [h, x, z] = terrain.sample(q)?;
    Some([h - drains.iter().map(|d| d.at(q)).sum::<f64>(), x, z])
}

/// The one ground of the city, without any height. The river side is straight.
pub(super) fn street_ground(steps: Option<Stairs>) -> StreetGround {
    let ramps = std::array::from_fn(|i| SupportId(900 + i as u32));
    match steps {
        Some(which) => StreetGround::with_steps(&CITY, ROAD, ramps, &[], which, STEPS),
        None => StreetGround::new(&CITY, ROAD, ramps, &[]),
    }
    .unwrap_or_else(|e| panic!("{e}"))
}

/// The city without trial steps.
pub(super) static STREET: LazyLock<StreetGround> = LazyLock::new(|| street_ground(None));

pub(super) fn town(
    plans: &[FoundationPlan],
    rules: &TownRules<'_>,
    terrain: Terrain,
    drains: &[Drain],
) -> Vec<TownSeat> {
    town_beside(plans, rules, terrain, drains, |_| Some(0.))
}

/// The same with what trial steps add to the height of their street.
pub(super) fn town_beside(
    plans: &[FoundationPlan],
    rules: &TownRules<'_>,
    terrain: Terrain,
    drains: &[Drain],
    steps: impl Fn(Xz) -> Option<f64>,
) -> Vec<TownSeat> {
    let ground = |q: Xz| Some(drained(terrain, drains, q)?[0]);
    let places = STREET.levels();
    let outlines = places.each_ref().map(street::Platform::outline);
    let levels: Vec<_> = places
        .iter()
        .zip(&outlines)
        .map(|(place, xz)| street::Pad {
            id: 0,
            support: ROAD,
            xz,
            world_y: place.world_y(&ground).unwrap(),
            blend_m: place.reach_m,
        })
        .collect();
    seat_town(plans, rules, &levels, |q| {
        Some(ground(q)? + STREET.bank_y(q) + steps(q)?)
    })
    .unwrap_or_else(|e| panic!("{e}"))
}

/// How much too high or low a landing is for its steepest street link, in
/// metres. A link to another landing is left to the pairs of the town.
pub(super) fn past_its_links(
    plan: &FoundationPlan,
    seat: &TownSeat,
    terrain: Terrain,
    street: &StreetGround,
) -> f64 {
    static STOPS: LazyLock<BTreeSet<usize>> =
        LazyLock::new(|| LOTS.iter().map(|lot| lot.node).collect());
    let ground = |q: Xz| Some(terrain.sample(q)?[0]);
    let legs = plan.pads[0].approaches.iter();
    legs.filter(|leg| leg.run > 0. && !STOPS.contains(&leg.target.node))
        .map(|leg| {
            let q = leg.target.xz;
            let y = street.street_y(ground, q).unwrap() + street.bank_y(q);
            (y - seat.landing_y).abs() - leg.run * RULES.street_grade
        })
        .fold(f64::MIN, f64::max)
}

/// The drains and the taller bases that belong to the agreed rebuilds.
pub(super) fn agreed(lots: &[Lot]) -> (Vec<Drain>, Vec<(&'static str, f64)>) {
    let (mut drains, mut cellars) = (Vec::new(), Vec::new());
    for lot in lots {
        for &change in changes(&lot.building.id) {
            drains.extend(Drain::new(&lot.building.polygon, change));
            if let Change::Cellar(tallest) = change {
                cellars.push((lot.building.id.as_str(), tallest));
            }
        }
    }
    (drains, cellars)
}

pub(super) fn drafts(lots: &[Lot], terrain: Terrain) -> Vec<FoundationPlan> {
    let (plans, refused): (Vec<_>, Vec<_>) = lots
        .iter()
        .map(|lot| {
            lot.plan(Datum::Door(1), lot.door.local_rise, AIM, |q| {
                terrain.sample(q)
            })
        })
        .partition(Result::is_ok);
    let refused: Vec<_> = refused.into_iter().filter_map(Result::err).collect();
    assert!(refused.is_empty(), "{refused:#?}");
    plans.into_iter().filter_map(Result::ok).collect()
}

/// Largest gap between the flat landing and the street under the stone.
pub(super) fn under_the_stone(pad: &Pad, s: &street::StreetSurface) -> f64 {
    let door = pad.door.unwrap();
    let mut gap = 0_f64;
    for across in [-0.72, 0., 0.72] {
        for ahead in [0.01, 0.19, 0.37] {
            let q = [
                door.center[0] - door.out[1] * across + door.out[0] * ahead,
                door.center[1] + door.out[0] * across + door.out[1] * ahead,
            ];
            let y = s.point_on(ROAD, q).map_or(f64::INFINITY, |h| h.world_y);
            gap = gap.max((y - pad.world_y).abs());
        }
    }
    gap
}

#[test]
fn every_house_on_a_and_b_gets_a_level_or_a_named_refusal() {
    let mut wrong = Vec::new();
    println!(
        "profile\thouse\tuse\tverdict\tdatum\tlanding\tdoor_rise\tstep\tground\tbase\trow\tclash\tjoint\tfit"
    );
    for (i, (profile, tally, unmoved, moved)) in [
        (GroundProfile::A, [909, 182, 9], 26, 283),
        (GroundProfile::B, [766, 306, 28], 66, 337),
    ]
    .into_iter()
    .enumerate()
    {
        let terrain = Terrain::new(profile).unwrap();
        let plans = drafts(&LOTS, terrain);
        let seats = town(&plans, &RULES, terrain, &[]);
        let mut check = |what: &str, actual: String, expected: String| {
            if actual != expected {
                wrong.push(format!("{profile:?} {what}: {actual} expected {expected}"));
            }
        };

        let mut names: [BTreeSet<&str>; 3] = Default::default();
        let mut clashes = BTreeSet::new();
        let (mut regraded, mut steep) = (BTreeSet::new(), BTreeSet::new());
        let mut refused = BTreeSet::new();
        let mut other = Vec::new();
        let (mut shifted, mut widest, mut most) = (0, 0_f64, 0_f64);
        for ((lot, plan), seat) in LOTS.iter().zip(&plans).zip(&seats) {
            let id = lot.building.id.as_str();
            assert_eq!(id, seat.building);
            names[seat.verdict as usize].insert(id);
            if seat.clash.is_some() {
                clashes.insert(id);
            }
            most = most.max(seat.regraded);
            if seat.regraded > RULES.pad_change + 1e-6 {
                regraded.insert(id);
                println!("T2B_REGRADED\t{profile:?}\t{id}\t{:.3}", seat.regraded);
            }
            let past = past_its_links(plan, seat, terrain, &STREET);
            if past > 1e-5 {
                steep.insert(id);
                println!("T2B_STEEP_LINK\t{profile:?}\t{id}\t{past:.3}");
            }
            shifted += usize::from(seat.local_rise != lot.door.local_rise);
            let low = seat.walls.iter().map(|w| w.1[0]).fold(f64::MAX, f64::min);
            let high = seat.walls.iter().map(|w| w.1[1]).fold(f64::MIN, f64::max);

            let mut joint = f64::NAN;
            let outcome = match lot.seated(seat, terrain) {
                Err(e) => format!("plan {:?}", e.fault),
                Ok(p) => match try_street(&p, |q| terrain.sample(q)) {
                    Err(e) => format!("street {e}"),
                    Ok(s) => {
                        let pad = &p.pads[0];
                        joint = under_the_stone(pad, &s);
                        widest = widest.max(joint);
                        assert_eq!(pad.world_y, seat.landing_y, "{id}");
                        match finish(&p, &s, &[]) {
                            Ok(f) => match open_doorway(&p, &f) {
                                Ok(()) => "ok".to_owned(),
                                Err(e) => e,
                            },
                            Err(e) if e.fault == Fault::GroundTooHigh => {
                                refused.insert(id);
                                let [limit, y] = e.comparison.unwrap();
                                format!("ground {:.3} over its limit", y - limit)
                            }
                            Err(e) => format!("fit {:?}", e.fault),
                        }
                    }
                },
            };
            if outcome != "ok" && !outcome.starts_with("ground") {
                other.push(format!("{id} {outcome}"));
            }
            let clash = seat.clash.as_ref().map_or("-".to_owned(), |c| {
                format!("{}..{} {:.4}", c.low, c.high, c.short)
            });
            println!(
                "{profile:?}\t{id}\t{}\t{:?}\t{:.6}\t{:.6}\t{:+.3}\t0.095\t{high:.3}\t{:.3}\t{}\t{clash}\t{joint:.6}\t{outcome}",
                lot.building.use_name,
                seat.verdict,
                seat.datum_y,
                seat.landing_y,
                seat.local_rise,
                -low,
                seat.row,
            );
        }

        let set = |names: &[&str]| format!("{:?}", names.iter().collect::<BTreeSet<_>>());
        let count = names.each_ref().map(BTreeSet::len);
        check("verdicts", format!("{count:?}"), format!("{tally:?}"));
        check("rebuild", format!("{:?}", names[2]), set(REBUILD[i]));
        check("no level", format!("{clashes:?}"), set(NO_LEVEL[i]));
        let mut deeper: BTreeSet<&str> = NO_LEVEL[i].iter().copied().collect();
        deeper.retain(|id| !NOT_REGRADED[i].contains(id));
        check("regraded", format!("{regraded:?}"), format!("{deeper:?}"));
        check(
            "most regraded",
            format!("{most:.4}"),
            format!("{:.4}", MOST_REGRADED[i]),
        );
        check("steep links", format!("{steep:?}"), set(STEEP_LINK[i]));
        check("doors moved", shifted.to_string(), moved.to_string());
        check("other faults", format!("{other:?}"), "[]".to_owned());
        check(
            "open joint",
            (widest > 1e-6).to_string(),
            "false".to_owned(),
        );
        let mut touching = BTreeSet::new();
        for (i, a) in plans.iter().enumerate() {
            for (j, b) in plans.iter().enumerate().skip(i + 1) {
                let [p, q] = [a, b].map(|plan| &plan.pads[0].outline);
                let near = geometry::len(geometry::sub(p[0], q[0])) < 8.;
                if near && geometry::touches(p, q) {
                    let level = seats[i].landing_y == seats[j].landing_y;
                    touching.insert((a.building.as_str(), b.building.as_str(), level));
                }
            }
        }
        check(
            "touching landings",
            format!("{touching:?}"),
            format!("{:?}", BTreeSet::from(TOUCHING.map(|(a, b)| (a, b, true)))),
        );
        // The list above holds the only differences from the town.
        let mut contact: BTreeSet<&str> = REBUILD[i].iter().copied().collect();
        contact.retain(|id| !NOT_A_CONTACT_FAULT[i].contains(id));
        check(
            "ground refusals",
            format!("{refused:?}"),
            format!("{contact:?}"),
        );

        // No house comes first: another order gives the very same numbers.
        let mut turned = plans.clone();
        turned.reverse();
        turned.rotate_left(417);
        let mut again = town(&turned, &RULES, terrain, &[]);
        again.rotate_right(417);
        again.reverse();
        assert_eq!(again, seats);

        // Control: a door that cannot move leaves more houses without a seat.
        let stiff = TownRules { door: 0., ..RULES };
        let lost = town(&plans, &stiff, terrain, &[])
            .iter()
            .filter(|s| s.verdict == Verdict::Rebuild)
            .count();
        check("fixed doors", lost.to_string(), unmoved.to_string());
        println!(
            "{profile:?} {count:?} moved {shifted} widest joint {widest:.7} fixed doors {lost}"
        );
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A lowered door reaches the street through the base of its wall. The base
/// must be open between the jambs and closed right beside them, for the five
/// centimetres that the stone is wider. A street builder may divide the wall
/// anywhere, so measure the wall and count no parts.
pub(super) fn open_doorway(p: &FoundationPlan, f: &FoundationFit) -> Result<(), String> {
    if p.pads[0].world_y >= p.shell_world[0] - 1e-6 {
        return Ok(());
    }
    let door = p.pads[0].door.unwrap();
    let jamb = f64::from(door.opening.width) * 0.5;
    let stone = jamb + 0.05;
    let strips = [[-jamb, jamb], [-stone, -jamb], [jamb, stone]];
    let mut base = [0.; 3];
    for face in &f.faces {
        let line = p.boundaries.iter().find(|b| b.key == face.key).unwrap();
        if line.edge != Some(door.opening.edge) {
            continue;
        }
        let [a, b] = face
            .foot
            .map(|v| geometry::cross(door.out, geometry::sub(geometry::xz(v), door.center)));
        for (metres, [from, to]) in base.iter_mut().zip(strips) {
            *metres += (a.max(b).min(to) - a.min(b).max(from)).max(0.);
        }
    }
    let wanted = [0., 0.05, 0.05];
    if base.iter().zip(wanted).all(|(m, w)| (m - w).abs() < 1e-3) {
        return Ok(());
    }
    let [across, left, right] = base;
    Err(format!(
        "doorway: {across:.4} m of base across it, {left:.4} and {right:.4} beside it"
    ))
}

#[test]
fn a_base_across_a_lowered_door_or_missing_beside_it_is_found() {
    let terrain = Terrain::new(GroundProfile::A).unwrap();
    let seats = town(&drafts(&LOTS, terrain), &RULES, terrain, &[]);
    let at = LOTS
        .iter()
        .position(|l| l.building.id == "named_moorings_4")
        .unwrap();
    let p = LOTS[at].seated(&seats[at], terrain).unwrap();
    let good = finish(&p, &try_street(&p, |q| terrain.sample(q)).unwrap(), &[]).unwrap();
    assert_eq!(open_doorway(&p, &good), Ok(()));

    let door = p.pads[0].door.unwrap();
    let front = p
        .boundaries
        .iter()
        .find(|b| b.edge == Some(door.opening.edge))
        .unwrap();
    let across = |v| geometry::cross(door.out, geometry::sub(geometry::xz(v), door.center));
    let beside: Vec<_> = (0..good.faces.len())
        .filter(|&i| {
            let face = &good.faces[i];
            let [a, b] = face.foot.map(across);
            face.key == front.key && (0.675..0.725).contains(&((a + b) * 0.5).abs())
        })
        .collect();
    assert!(beside.len() >= 2, "{}", beside.len());
    for &i in &beside {
        let mut open = good.clone();
        open.faces.remove(i);
        assert!(open_doorway(&p, &open).is_err());
    }
    // One of the same parts, moved in front of the door.
    let mut face = good.faces[beside[0]].clone();
    let [a, b] = face.foot.map(across);
    let shift = (a + b) * 0.5;
    for v in &mut face.foot {
        v[0] += (door.out[1] * shift) as f32;
        v[2] -= (door.out[0] * shift) as f32;
    }
    let mut shut = good;
    shut.faces.push(face);
    assert!(open_doorway(&p, &shut).is_err());
}

#[test]
fn the_known_addresses_keep_the_street_and_move_only_the_door_in_its_wall() {
    // 1032, 1043 and 1055, then a door on the Cut's raised margin.
    for (profile, expected) in [
        (
            GroundProfile::A,
            [
                ("omb_f0082", 1.636112, 1.591646),
                ("omb_f0085", 1.868994, 1.807512),
                ("omb_f0089", 3.466972, 3.466972),
                ("omb_f0002", 7.182180, 7.432180),
            ],
        ),
        (
            GroundProfile::B,
            [
                ("omb_f0082", 2.042604, 2.042604),
                ("omb_f0085", 2.453371, 2.453371),
                ("omb_f0089", 5.355522, 5.242216),
                ("omb_f0002", 11.416756, 11.632208),
            ],
        ),
    ] {
        let terrain = Terrain::new(profile).unwrap();
        let seats = town(&drafts(&LOTS, terrain), &RULES, terrain, &[]);
        for (id, datum, landing) in expected {
            let seat = seats.iter().find(|s| s.building == id).unwrap();
            close(seat.datum_y, datum, 1e-4);
            close(seat.landing_y, landing, 1e-5);
            assert_eq!(seat.datum_y + f64::from(seat.local_rise), seat.landing_y);
        }
    }
}

#[test]
fn a_house_pushed_past_its_window_or_its_door_travel_is_refused() {
    let terrain = Terrain::new(GroundProfile::A).unwrap();
    let seats = town(&drafts(&LOTS, terrain), &RULES, terrain, &[]);
    let at = LOTS
        .iter()
        .position(|l| l.building.id == "omb_f0082")
        .unwrap();
    let (lot, good) = (&LOTS[at], &seats[at]);
    let moved = |by: f64| TownSeat {
        datum_y: good.datum_y + by,
        local_rise: good.local_rise - by as f32,
        ..good.clone()
    };
    let result = |seat: &TownSeat| {
        let p = lot.seated(seat, terrain)?;
        finish(&p, &try_street(&p, |q| terrain.sample(q)).unwrap(), &[])
    };
    assert!(result(good).is_ok());
    assert_eq!(
        result(&moved(-0.80)).unwrap_err().fault,
        Fault::GroundTooHigh
    );
    assert_eq!(
        result(&moved(0.25)).unwrap_err().fault,
        Fault::InvalidOpening
    );
}

/// Six named houses are changed, and only the three that no single level suits
/// are left to split. Two landings beside the drains follow their street links
/// down. No other house gets another level.
#[test]
fn the_agreed_rebuilds_on_a_leave_three_houses_to_split() {
    let terrain = Terrain::new(GroundProfile::A).unwrap();
    let before = town(&drafts(&LOTS, terrain), &RULES, terrain, &[]);
    let lots: Vec<_> = LOTS.iter().map(Lot::rebuilt).collect();
    let (drains, cellars) = agreed(&lots);
    let rules = TownRules {
        cellars: &cellars,
        ..RULES
    };
    let after = town(&drafts(&lots, terrain), &rules, terrain, &drains);

    let mut left = Vec::new();
    let mut followed = Vec::new();
    let mut done = Vec::new();
    for ((lot, old), new) in lots.iter().zip(&before).zip(&after) {
        let id = lot.building.id.as_str();
        if new.verdict == Verdict::Rebuild {
            left.push(id);
        }
        if changes(id).is_empty() {
            assert_eq!(old.verdict, new.verdict, "{id}");
            let moved = [new.datum_y - old.datum_y, new.landing_y - old.landing_y];
            if moved != [0., 0.] {
                followed.push((id, moved));
            }
            continue;
        }
        assert_eq!(old.verdict, Verdict::Rebuild, "{id} needs no change");
        assert_eq!(old.landing_y, new.landing_y, "{id}");
        let low = new.walls.iter().map(|w| w.1[0]).fold(f64::MAX, f64::min);
        let high = new.walls.iter().map(|w| w.1[1]).fold(f64::MIN, f64::max);
        println!(
            "{id}\tdatum {:.6}\tdoor {:+.3}\tground {high:.3}\tbase {:.3}",
            new.datum_y,
            new.landing_y - new.datum_y,
            -low
        );
        let p = lot.seated(new, terrain).unwrap();
        let s = try_street(&p, |q| drained(terrain, &drains, q)).unwrap();
        let f = finish(&p, &s, &[]).unwrap_or_else(|e| panic!("{e}"));
        open_doorway(&p, &f).unwrap_or_else(|e| panic!("{id} {e}"));
        done.push((id, new.landing_y - new.datum_y, high, -low));
    }
    left.sort_unstable();
    assert_eq!(
        left,
        [
            "named_gaunt_house",
            "named_glaziers_guild",
            "named_saint_marens"
        ]
    );
    followed.sort_by_key(|f| f.0);
    let expected = [("omb_i0081", -0.0049), ("omb_i0460", -0.0741)];
    assert_eq!(followed.len(), expected.len(), "{followed:?}");
    for ((id, moved), (wanted, by)) in followed.into_iter().zip(expected) {
        assert_eq!(id, wanted);
        for actual in moved {
            close(actual, by, 1e-4);
        }
    }
    done.sort_by_key(|d| d.0);
    // Door in its wall, highest ground and tallest base.
    let expected = [
        ("named_bonded_warehouse", -0.550, 0.919, 0.781),
        ("named_gaunt_salt_1", 0.242, 0.374, 2.160),
        ("omb_f0190", -0.236, 1.040, 0.468),
        ("omb_i0036", -0.244, 1.490, 0.465),
        ("omb_i0124", -0.238, 1.040, 0.629),
        ("omb_i0169", -0.243, 1.040, 0.383),
    ];
    assert_eq!(done.len(), expected.len());
    for (a, b) in done.iter().zip(expected) {
        assert_eq!(a.0, b.0);
        for (actual, wanted) in [(a.1, b.1), (a.2, b.2), (a.3, b.3)] {
            close(actual, wanted, 2e-3);
        }
    }
}
