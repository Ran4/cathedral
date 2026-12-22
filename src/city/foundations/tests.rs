//! Small independent solids and controlled wrong deliveries, plus the
//! original city data and the two public terrain modules in integration.

use super::*;
use crate::city::{self, home_doors::tests::NAV};
use cathedral_sim::street_surface as street;
use cathedral_sim::terrain::{Profile as GroundProfile, Terrain};
use std::sync::LazyLock;

mod addresses;
mod contacts;
pub(in crate::city) mod delivered;
mod landings;
mod settling;
mod table;
mod tallage;
mod whole_city;

/// The street of the city, in the tests and in the private pictures.
pub(in crate::city) const ROAD: SupportId = SupportId(30);
/// The trial steps in one of the streets, if the city has any.
const STEPS: SupportId = SupportId(907);
const COURT: SupportId = SupportId(52);
const A: BoundaryKey = BoundaryKey {
    support: ROAD,
    id: 21,
};
const B: BoundaryKey = BoundaryKey {
    support: COURT,
    id: 22,
};
const HOUSE: SolidId = 707;
const LOT: [[f32; 2]; 4] = [[-2., 0.], [2., 0.], [2., 3.], [-2., 3.]];
const OPEN: [Wall; 4] = [Wall::Open; 4];
const GROUND: Wall = Wall::Ground {
    boundary: A,
    solid: HOUSE,
    max_local_y: 1.,
};
const FRONT: [Wall; 4] = [GROUND, Wall::Open, Wall::Open, Wall::Open];
const SQUARE: [Xz; 4] = [[0., 0.], [0., 2.], [2., 2.], [2., 0.]];

static CITY: LazyLock<city::plan::CityPlan> = LazyLock::new(city::plan::load);
const PROFILES: [GroundProfile; 3] = [GroundProfile::Flat, GroundProfile::A, GroundProfile::B];

fn building(id: &str) -> &'static city::plan::Building {
    CITY.buildings.iter().find(|b| b.id == id).unwrap()
}

fn stop(node: usize) -> Stop {
    Stop {
        node,
        xz: NAV.node_xz(node),
    }
}

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} expected {expected} ± {tolerance}"
    );
}

fn plane([x, z]: Xz) -> Option<[f64; 3]> {
    (x.abs() <= 8. && z.abs() <= 8.).then_some([3. + 0.04 * x - 0.02 * z, 0.04, -0.02])
}

fn flat(y: f64) -> impl Fn(Xz) -> Option<[f64; 3]> {
    move |_| Some([y, 0., 0.])
}

fn house<'a>() -> HouseInput<'a> {
    HouseInput {
        building: "two fronts",
        polygon: &LOT,
        shell: [0., 7.],
        datum: Datum::Fixed(0.),
        limits: TrialLimits::default(),
        walls: &OPEN,
        accesses: &[],
        retaining: &[],
        spans: &[],
    }
}

fn site(id: u32, support: SupportId, outline: &[Xz], level: Level) -> Access<'_> {
    Access {
        id,
        support,
        landing: Landing::Site { outline, level },
        blend_m: 2.,
        stop: None,
        approaches: &[],
        crossings: &[],
        sweeps: &[],
        allowed_y: None,
    }
}

fn door() -> StreetDoor {
    StreetDoor {
        edge: 0,
        along: 2.,
        bottom: 0.,
        width: 1.35,
        height: 2.5,
        local_rise: 0.,
        home: true,
        minimum: [1.60, 1.20],
    }
}

fn entrance<'a>(d: StreetDoor) -> Access<'a> {
    Access {
        landing: Landing::Street(d),
        stop: Some(Stop {
            node: 1,
            xz: [0., -0.8],
        }),
        ..site(1, ROAD, &SQUARE, Level::Local(0.))
    }
}

fn wall_house<'a>(accesses: &'a [Access<'a>]) -> HouseInput<'a> {
    HouseInput {
        walls: &FRONT,
        accesses,
        datum: Datum::Door(1),
        ..house()
    }
}

#[test]
fn datum_is_anchored_once_even_with_a_second_front_and_a_separate_platform() {
    let other = Wall::Ground {
        boundary: B,
        solid: HOUSE,
        max_local_y: 1.,
    };
    let approach = Approach {
        target: Stop {
            node: 7,
            xz: [5., -2.],
        },
        local_rise: 0.,
        way: Way::Street,
    };
    let back = StreetDoor {
        edge: 2,
        local_rise: 0.25,
        ..door()
    };
    let accesses = [
        Access {
            approaches: &[approach],
            ..entrance(door())
        },
        Access {
            id: 2,
            support: COURT,
            stop: Some(Stop {
                node: 2,
                xz: [0., 3.8],
            }),
            approaches: &[Approach {
                local_rise: 0.25,
                ..approach
            }],
            ..entrance(back)
        },
        site(3, COURT, &SQUARE, Level::GroundAt([5., -2.])),
    ];
    let walls = [GROUND, Wall::Open, other, Wall::Open];
    let input = HouseInput {
        walls: &walls,
        ..wall_house(&accesses)
    };
    let p = plan(&input, plane).unwrap();
    let f = 3. + 0.02 * f64::from(0.3_f32);
    close(p.datum_y, f, 1e-14);
    assert_eq!(p.shell_world, [f, f + 7.]);
    assert_eq!(p.boundaries.len(), 2);
    assert_eq!(p.reserved.len(), 4);
    let [a, b, c] = &p.pads[..] else { panic!() };
    assert_eq!(a.world_y, f);
    assert_eq!(b.world_y, f + 0.25);
    close(c.world_y, 3.24, 1e-14);
    close(a.approaches[0].target_y, 3.24, 1e-14);
    close(b.approaches[0].target_y, 3.49, 1e-14);
    assert_eq!(a.door.unwrap().center, [0., 0.]);
    assert_eq!(b.door.unwrap().center, [0., 3.]);
    assert_eq!(a.door.unwrap().lintel_y, b.door.unwrap().lintel_y);
    assert_eq!(b.door.unwrap().opening, back);
    close(b.door.unwrap().clear_height, 2.155, 2e-7);
    for pad in [a, b] {
        close(pad.door.unwrap().sill_y - pad.world_y, 0.095, 2e-7);
    }
    for line in &p.boundaries {
        let i = line.edge.unwrap();
        assert_eq!(line.xz.len(), 8); // endpoints, jambs, slab ends and pad ends
        assert_eq!(line.xz[0], LOT[i].map(f64::from));
        assert_eq!(line.xz[7], LOT[i + 1].map(f64::from));
        for (&q, &y) in line.xz.iter().zip(line.raw_y.as_ref().unwrap()) {
            assert_eq!(y, plane(q).unwrap()[0]);
        }
    }
    let incompatible = [
        accesses[0],
        Access {
            allowed_y: Some([2.9, 3.2]),
            ..accesses[1]
        },
    ];
    let e = plan(
        &HouseInput {
            accesses: &incompatible,
            ..input
        },
        plane,
    )
    .unwrap_err();
    assert_eq!(
        (e.fault, e.access, e.support),
        (Fault::ConflictingLevel, Some(2), Some(COURT))
    );
}

#[test]
fn absolute_height_never_classifies_an_opening_or_shortens_a_leaf() {
    for h in [-19., 0., 0.079, 0.081, 0.11, 18.6] {
        for rise in [0_f32, 0.25] {
            let d = StreetDoor {
                local_rise: rise,
                ..door()
            };
            let p = plan(&wall_house(&[entrance(d)]), flat(h)).unwrap();
            let seat = p.pads[0].door.unwrap();
            assert_eq!(p.datum_y, h);
            assert_eq!(seat.opening, d);
            assert_eq!(seat.sill_y, h + f64::from(rise + 0.095));
            assert_eq!(seat.lintel_y, h + 2.5);
            assert_eq!(seat.clear_height, f64::from(2.5_f32 - 0.095 - rise));
            assert_eq!(p.pads[0].world_y, h + f64::from(rise));
            assert_eq!(p.shell_world, [h, h + 7.]);
            let expected = [[-0.8, 0.], [0.8, 0.], [0.8, -1.2], [-0.8, -1.2]];
            for (&[x, z], [u, v]) in p.pads[0].outline.iter().zip(expected) {
                close(x, u, 1e-14);
                close(z, v, 1e-14);
            }
        }
    }
    for bottom in [0.1_f32, 0.1_f32.next_up(), 0.11] {
        let d = StreetDoor {
            bottom,
            height: 2.5 - bottom,
            ..door()
        };
        let res = plan(&wall_house(&[entrance(d)]), flat(-3.));
        assert_eq!(res.is_ok(), bottom <= 0.1);
    }
    let a = [entrance(door())];
    let raised = HouseInput {
        shell: [0.11, 7.],
        ..wall_house(&a)
    };
    assert_eq!(
        plan(&raised, flat(-13.)).unwrap_err().fault,
        Fault::InvalidOpening
    );
}

#[test]
fn a_home_door_may_start_lower_only_if_its_head_stays() {
    let low = StreetDoor {
        bottom: -0.55,
        height: 2.5 + 0.55,
        ..door()
    };
    for rise in [-DOOR_DROP, 0., 0.25] {
        let d = StreetDoor {
            local_rise: rise,
            ..low
        };
        let p = plan(&wall_house(&[entrance(d)]), flat(4.)).unwrap();
        let seat = p.pads[0].door.unwrap();
        close(p.pads[0].world_y, 3.45 + f64::from(rise), 5e-7);
        close(seat.sill_y, p.pads[0].world_y + 0.095, 5e-7);
        close(seat.lintel_y, 6.5, 5e-7);
        close(seat.clear_height, seat.lintel_y - seat.sill_y, 5e-7);
    }
    for bad in [
        // The ordinary leaf from the lower foot takes the head down with it.
        StreetDoor { height: 2.5, ..low },
        // The longer leaf from the ordinary foot goes above the head.
        StreetDoor { bottom: 0., ..low },
        // A lower foot gives the landing no more play.
        StreetDoor {
            local_rise: (-DOOR_DROP).next_down(),
            ..low
        },
        StreetDoor { width: 1.36, ..low },
    ] {
        let e = plan(&wall_house(&[entrance(bad)]), flat(4.)).unwrap_err();
        assert_eq!(
            (e.fault, e.access, e.edge),
            (Fault::InvalidOpening, Some(1), Some(0))
        );
    }
}

#[test]
fn gradient_flags_measure_the_run_from_the_pad_not_between_node_centres() {
    let approaches = [Way::Street, Way::Ramp].map(|way| Approach {
        target: Stop {
            node: 4,
            xz: [3., 1.],
        },
        way,
        local_rise: 0.14,
    });
    let a = Access {
        approaches: &approaches,
        stop: Some(Stop {
            node: 3,
            xz: [1., 1.],
        }),
        ..site(3, ROAD, &SQUARE, Level::Local(0.))
    };
    let p = plan(
        &HouseInput {
            accesses: &[a],
            ..house()
        },
        flat(0.),
    )
    .unwrap();
    let roads = &p.pads[0].approaches;
    assert_eq!(roads[0].nearest, [2., 1.]);
    assert_eq!((roads[0].run, roads[0].rise), (1., 0.14));
    assert!(roads[0].review && !roads[1].review);
}

#[test]
fn distinct_levels_are_allowed_only_on_distinct_supports_at_the_same_point() {
    let a = site(1, ROAD, &SQUARE, Level::Local(0.));
    let b = site(2, ROAD, &SQUARE, Level::Local(0.00001));
    let stacked = Access {
        support: COURT,
        ..b
    };
    assert_eq!(
        plan(
            &HouseInput {
                accesses: &[a, b],
                ..house()
            },
            flat(0.)
        )
        .unwrap_err()
        .fault,
        Fault::ConflictingLevel
    );
    assert_eq!(
        plan(
            &HouseInput {
                accesses: &[a, stacked],
                ..house()
            },
            flat(0.)
        )
        .unwrap()
        .pads
        .len(),
        2
    );
}

#[test]
fn rejects_remote_stops_missing_domain_uncut_and_duplicate_openings() {
    let a = entrance(door());
    for bad in [
        Access { stop: None, ..a },
        Access {
            stop: Some(Stop {
                node: 2,
                xz: [0., -1.11],
            }),
            ..a
        },
        Access {
            stop: Some(Stop {
                node: 2,
                xz: [0.46, -0.8],
            }),
            ..a
        },
        Access {
            support: COURT,
            ..a
        },
        entrance(StreetDoor {
            along: 0.5,
            ..door()
        }),
        entrance(StreetDoor {
            height: 2.49,
            ..door()
        }),
        entrance(StreetDoor { edge: 4, ..door() }),
        entrance(StreetDoor {
            local_rise: f32::NAN,
            ..door()
        }),
    ] {
        assert_eq!(
            plan(&wall_house(&[bad]), flat(0.)).unwrap_err().fault,
            Fault::InvalidOpening
        );
    }
    for bad in [Access { id: 2, ..a }, a] {
        assert!(plan(&wall_house(&[a, bad]), plane).is_err());
    }
    let e = plan(&wall_house(&[a]), |_| None).unwrap_err();
    assert_eq!(
        (e.fault, e.access, e.edge),
        (Fault::UnknownHeight, Some(1), Some(0))
    );
    let e = plan(&wall_house(&[a]), |p| (p[0] > -2.).then_some([0.; 3])).unwrap_err();
    assert_eq!(
        (e.boundary, e.station, e.xz),
        (Some(A), Some(0.), Some([-2., 0.]))
    );
    assert!(plan(&wall_house(&[a]), |_| Some([0., f64::NAN, 0.])).is_err());
    let e = plan(
        &HouseInput {
            datum: Datum::At([9., 0.]),
            ..house()
        },
        plane,
    )
    .unwrap_err();
    assert_eq!(e.xz, Some([9., 0.]));
}

#[test]
fn clockwise_plots_keep_their_edges_and_unrepresentable_cores_do_not_survive() {
    let p = [LOT[1], LOT[0], LOT[3], LOT[2]];
    let a = [entrance(door())];
    let input = HouseInput {
        polygon: &p,
        ..wall_house(&a)
    };
    let clockwise = plan(&input, plane).unwrap();
    assert_eq!(clockwise.pads[0].door.unwrap().out, [0., -1.]);
    assert_eq!(clockwise.boundaries[0].xz[0], [2., 0.]);
    let crossed = [LOT[1], LOT[0], LOT[2], LOT[3]];
    assert_eq!(
        plan(
            &HouseInput {
                polygon: &crossed,
                ..house()
            },
            plane
        )
        .unwrap_err()
        .fault,
        Fault::InvalidHouse
    );
    let collapse = [[320., 1.], [320.000001, 1.], [321., 2.], [320., 2.]];
    let a = site(1, ROAD, &collapse, Level::Local(0.));
    assert_eq!(
        plan(
            &HouseInput {
                accesses: &[a],
                ..house()
            },
            flat(0.)
        )
        .unwrap_err()
        .fault,
        Fault::InvalidAccess
    );
}

/// Test host only. In the actual host M2 assigns each visible side, including
/// reserved solids, and provides only the chains and obstacles for this lot.
fn finish(
    p: &FoundationPlan,
    s: &street::StreetSurface,
    blocks: &[Obstacle<'_>],
) -> Result<FoundationFit, FoundationError> {
    finish_on(p, s, &s.boundaries().collect::<Vec<_>>(), blocks)
}

/// The same with only the listed boundaries of a large surface.
fn finish_on(
    p: &FoundationPlan,
    s: &street::StreetSurface,
    boundaries: &[&BoundaryChain],
    blocks: &[Obstacle<'_>],
) -> Result<FoundationFit, FoundationError> {
    let ids = p.nearby(s);
    assert!(ids.windows(2).all(|w| w[0] < w[1]));
    let mut assignments = Vec::new();
    for line in &p.boundaries {
        let c = s.boundary(line.key.support, line.key.id).unwrap();
        for part in &c.parts {
            assignments.push(Assignment {
                slot: part.forward.or(part.reverse).unwrap(),
                owner: Owner::House(line.solid),
            });
        }
    }
    fit(
        p,
        &SurfaceView {
            vertices: s.vertices(),
            triangles: s.triangles(),
            nearby: Some(&ids),
            boundaries,
            assignments: &assignments,
            obstacles: blocks,
        },
    )
}

fn locked(p: &Pad) -> street::Pad<'_> {
    street::Pad {
        id: p.id,
        support: p.support,
        xz: &p.outline,
        world_y: p.world_y,
        blend_m: p.blend_m,
    }
}

fn patch<'a>(
    id: u32,
    support: SupportId,
    outer: &'a [street::EdgeRef],
    profile: street::Profile<'a>,
) -> street::Patch<'a> {
    street::Patch {
        id,
        support,
        outer,
        holes: &[],
        profile,
        spacing_m: 0.65,
    }
}
