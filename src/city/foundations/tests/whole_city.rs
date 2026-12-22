//! Every ordinary house on A and B in one run. One line per house and profile
//! goes to stdout, then all deviations together. Nothing stops at the first.
//!
//! The ground is the regional terrain, the Cut's raised margin and the
//! landings with the street builder's blend. The delivered street replaces it.
//! The contact check builds each lot alone, so a neighbour's landing is
//! missing there.

use super::{
    addresses::{CUTS, try_street},
    *,
};
use city::OpeningKind;
use std::collections::BTreeSet;

/// The band, the landing change and the grades are the agreed comparisons.
/// The door's travel and the plinth are working limits until seen in the game.
const RULES: TownRules = TownRules {
    wall: [-0.9, 0.3],
    pad_change: 0.10,
    street_grade: 0.12,
    ramp_grade: 0.16,
    door: 0.25,
    plinth: 1.80,
    cellars: &[],
};
/// Wall left between the ground and a window, measured below that window.
const BELOW_WINDOW: f32 = 0.60;
/// Without a window: 2.10 m left under a jetty or gallery at 3.15 m.
const BLIND_WALL: f32 = 1.05;
/// The final triangles have other stations than the survey. Aim lower.
const AIM: f64 = 0.01;

const REBUILD: [&[&str]; 2] = [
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

/// The core and the street links leave no common level for these landings.
const NO_LEVEL: [&[&str]; 2] = [
    &[
        "omb_f0446",
        "omb_f0456",
        "omb_i0081",
        "omb_i0115",
        "omb_i0128",
        "omb_i0202",
        "omb_i0214",
        "omb_i0326",
        "omb_i0372",
        "omb_i0383",
        "omb_i0402",
        "omb_i0416",
        "omb_i0460",
        "omb_i0480",
    ],
    &[
        "named_shambles_1",
        "omb_f0065",
        "omb_f0082",
        "omb_f0083",
        "omb_f0085",
        "omb_f0186",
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
        "omb_i0326",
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

#[derive(Clone)]
struct Lot {
    building: &'static city::plan::Building,
    door: StreetDoor,
    node: usize,
    /// Highest ground against each original edge, above the shell base.
    clear: Vec<f64>,
    /// Edge, stretch and highest ground below each ground-floor window.
    windows: Vec<(usize, [f64; 2], f64)>,
}

static LOTS: LazyLock<Vec<Lot>> = LazyLock::new(|| {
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
        Some(Lot {
            building,
            door,
            node,
            clear: vec![f64::from(BLIND_WALL); facade.len()],
            windows,
        })
    });
    lots.collect()
});

impl Lot {
    /// The same lot after the changes agreed for proposal A.
    fn rebuilt(&self) -> Self {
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

    fn plan(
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
            .zip(10..)
            .map(|(clear, id)| Wall::Ground {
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
        Ok(house)
    }

    fn seated(&self, seat: &TownSeat, terrain: Terrain) -> Result<FoundationPlan, FoundationError> {
        self.plan(Datum::Fixed(seat.datum_y), seat.local_rise, 0., |q| {
            terrain.sample(q)
        })
    }
}

fn sunk(drains: &[Drain], q: Xz) -> f64 {
    drains.iter().map(|d| d.at(q)).sum()
}

fn town(
    plans: &[FoundationPlan],
    rules: &TownRules<'_>,
    terrain: Terrain,
    drains: &[Drain],
) -> Vec<TownSeat> {
    static PAVING: LazyLock<city::CutMarginProfile> =
        LazyLock::new(|| city::cut_margin_profile(&CITY));
    seat_town(plans, rules, |q| {
        let [h, ..] = terrain.sample(q)?;
        Some(h + f64::from(PAVING.ground_lift(q[0] as f32, q[1] as f32)) - sunk(drains, q))
    })
    .unwrap_or_else(|e| panic!("{e}"))
}

fn drafts(lots: &[Lot], terrain: Terrain) -> Vec<FoundationPlan> {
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
fn under_the_stone(pad: &Pad, s: &street::StreetSurface) -> f64 {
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
        (GroundProfile::A, [910, 181, 9], 26, 289),
        (GroundProfile::B, [766, 306, 28], 65, 342),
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
        let mut refused = BTreeSet::new();
        let mut other = Vec::new();
        let (mut shifted, mut widest) = (0, 0_f64);
        for (lot, seat) in LOTS.iter().zip(&seats) {
            let id = lot.building.id.as_str();
            assert_eq!(id, seat.building);
            names[seat.verdict as usize].insert(id);
            if seat.clash.is_some() {
                clashes.insert(id);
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
                            Ok(f) => {
                                open_doorway(&p, &f);
                                "ok".to_owned()
                            }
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
        check("doors moved", shifted.to_string(), moved.to_string());
        check("other faults", format!("{other:?}"), "[]".to_owned());
        check(
            "open joint",
            (widest > 1e-6).to_string(),
            "false".to_owned(),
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
/// must be open between the jambs and closed right beside them.
fn open_doorway(p: &FoundationPlan, f: &FoundationFit) {
    if p.pads[0].world_y >= p.shell_world[0] - 1e-6 {
        return;
    }
    let door = p.pads[0].door.unwrap();
    let mut beside = 0;
    for face in &f.faces {
        if face.key.id != door.opening.edge as u32 + 10 {
            continue;
        }
        let [a, b] = face.foot.map(geometry::xz);
        let middle = geometry::sub(geometry::lerp(a, b, 0.5), door.center);
        let across = geometry::len(middle);
        assert!(across > 0.67, "{} {across}", p.building);
        beside += usize::from(across < 0.725);
    }
    assert_eq!(beside, 2, "{}", p.building);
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
                ("omb_f0082", 2.080296, 2.080296),
                ("omb_f0085", 2.453371, 2.453371),
                ("omb_f0089", 5.355522, 5.242216),
                ("omb_f0002", 11.481508, 11.632208),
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

/// Six named houses are changed. No other house gets another level, and only
/// the three that no single level suits are left to split.
#[test]
fn the_agreed_rebuilds_on_a_leave_three_houses_to_split() {
    let terrain = Terrain::new(GroundProfile::A).unwrap();
    let before = town(&drafts(&LOTS, terrain), &RULES, terrain, &[]);
    let lots: Vec<_> = LOTS.iter().map(Lot::rebuilt).collect();
    let (mut drains, mut cellars) = (Vec::new(), Vec::new());
    for lot in &lots {
        for &change in changes(&lot.building.id) {
            drains.extend(Drain::new(&lot.building.polygon, change));
            if let Change::Cellar(tallest) = change {
                cellars.push((lot.building.id.as_str(), tallest));
            }
        }
    }
    let rules = TownRules {
        cellars: &cellars,
        ..RULES
    };
    let after = town(&drafts(&lots, terrain), &rules, terrain, &drains);

    let mut left = Vec::new();
    let mut done = Vec::new();
    for ((lot, old), new) in lots.iter().zip(&before).zip(&after) {
        let id = lot.building.id.as_str();
        if new.verdict == Verdict::Rebuild {
            left.push(id);
        }
        if changes(id).is_empty() {
            assert_eq!(
                (old.datum_y, old.landing_y, old.verdict),
                (new.datum_y, new.landing_y, new.verdict),
                "{id}"
            );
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
        let s = try_street(&p, |q| {
            let [h, x, z] = terrain.sample(q)?;
            Some([h - sunk(&drains, q), x, z])
        })
        .unwrap();
        let f = finish(&p, &s, &[]).unwrap_or_else(|e| panic!("{e}"));
        open_doorway(&p, &f);
        done.push((id, new.landing_y - new.datum_y, high, -low));
    }
    assert_eq!(
        left,
        [
            "named_gaunt_house",
            "named_glaziers_guild",
            "named_saint_marens"
        ]
    );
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
