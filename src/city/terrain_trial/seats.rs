//! Bind the three measured doorways before the street is made. Local
//! opening rules run first, on the same frames as the old city.
use super::*;
use crate::city::{self, OpeningKind, home_doors};
use std::collections::{BTreeMap, BTreeSet};

const HOUSE: u32 = 0x2000_0000;
const ADDRESSES: [(usize, usize); 3] = [(82, 1032), (87, 1046), (85, 1043)];

pub(super) struct Addresses {
    pub(super) plans: Vec<f::FoundationPlan>,
    pub(super) doors: BTreeMap<u32, home_doors::Threshold>,
}

pub(super) fn prepare(
    city: &CityPlan,
    nav: &NavData,
    profile: Profile,
    field: &Terrain,
    with_1043: bool,
) -> Addresses {
    let edge_table = city::door_edges();
    let mut homes = home_doors::Builder::new(Some(nav));
    let margin = city::cut_margin_profile(city);
    let stop = |node| f::Stop {
        node,
        xz: nav.node_xz(node),
    };
    let mut selected = Vec::new();
    let mut doors = BTreeMap::new();
    for (number, node) in ADDRESSES {
        if node == 1043 && !with_1043 {
            continue;
        }
        let key = format!("omb_f{number:04}");
        let b = city.buildings.iter().find(|b| b.id == key).unwrap();
        let (base, eave) = city::building_verticals(b);
        let edge = edge_table[&key];
        assert_eq!(
            (nav.door(&key).unwrap().node, edge, base, eave),
            (node, 2, 0., 6.75)
        );
        let mut cuts = city::plan_facade_openings(b, Some(edge), base, eave);
        homes.mark(b, &mut cuts, &margin);
        let cut = cuts[edge]
            .iter()
            .find(|c| c.kind == OpeningKind::HomeDoor)
            .unwrap();
        let original = home_doors::tests::threshold(node);
        let probe = original.sill + 0.3 * original.out;
        let local_rise = margin.ground_lift(probe.x, probe.z);
        assert_eq!(
            (cut.min_y(), cut.width, cut.height, local_rise),
            (0., 1.35, 2.50, 0.)
        );
        let door = f::StreetDoor {
            edge,
            along: cut.along,
            bottom: cut.min_y(),
            width: cut.width,
            height: cut.height,
            local_rise,
            home: true,
            minimum: [1.45, 0.],
        };
        let neighbours: Vec<_> = nav.adjacency()[node]
            .iter()
            .map(|e| f::Approach {
                target: stop(e.to),
                way: f::Way::Street,
                local_rise: 0.,
            })
            .collect();
        let id = node as u32;
        let a = f::Access {
            id,
            support: STREET,
            landing: f::Landing::Street(door),
            blend_m: 2.,
            stop: Some(stop(node)),
            approaches: &neighbours,
            crossings: &[],
            sweeps: &[],
            allowed_y: None,
        };
        let accesses = [a];
        let make = |datum, maxima: [f64; 4], grade| {
            let walls: Vec<_> = maxima
                .into_iter()
                .enumerate()
                .map(|(i, max_local_y)| f::Wall::Ground {
                    boundary: f::BoundaryKey {
                        support: STREET,
                        id: 10000 + id * 10 + i as u32,
                    },
                    solid: HOUSE + number as u32,
                    max_local_y,
                })
                .collect();
            let top = maxima.into_iter().reduce(f64::max).unwrap();
            let limits = f::TrialLimits {
                wall: Some([-0.90, top]),
                pad_change: Some(0.10),
                street_grade: grade,
                ramp_grade: None,
            };
            let input = f::HouseInput {
                building: &key,
                polygon: &b.polygon,
                shell: [base, eave],
                datum,
                walls: &walls,
                accesses: &accesses,
                limits,
                retaining: &[],
                spans: &[],
            };
            f::plan(&input, |q| field.sample(q))
        };
        // These are preselected local experiments. A refused unmodified
        // proposal remains a negative control, not a branch choosing a datum.
        let raw = f::Datum::Door(id);
        let (datum, maxima, grade) = match (profile, node) {
            (Profile::A, 1032) => (f::Datum::Fixed(1.640), [0.30; 4], Some(0.12)),
            (Profile::A, 1043) => (raw, [0.38, 0.38, 0.30, 0.30], Some(0.12)),
            (Profile::B, 1032) => (raw, [0.50, 0.60, 0.60, 0.30], None),
            (Profile::B, 1043) => (raw, [0.60, 0.60, 0.45, 0.30], None),
            _ => (raw, [0.30; 4], Some(0.12)),
        };
        if !matches!(profile, Profile::Flat) && node != 1046 {
            let old = make(raw, [0.30; 4], Some(0.12)).expect_err("unchanged survey conflict");
            assert_eq!(old.fault, f::Fault::ConflictingLevel);
            let range = old.range.unwrap();
            let empty = range.lower.y > range.upper.y;
            assert_eq!(empty, !(profile == Profile::A && node == 1032));
            eprintln!("M2_RAW_REFUSAL {profile:?} {node} empty={empty} {range:?}");
        }
        let p = make(datum, maxima, grade).unwrap_or_else(|e| panic!("{profile:?} {node} {e:?}"));
        let pad = &p.pads[0];
        let seat = pad.door.unwrap();
        assert_eq!(pad.world_y, p.datum_y);
        assert_eq!(pad.stop, Some(stop(node)));
        let mut threshold = original;
        threshold.sill.y = seat.sill_y as f32;
        assert_eq!(seat.clear_height as f32, original.height);
        assert_eq!(threshold.sill.xz(), original.sill.xz());
        for swing in [0., 0.5, 1.] {
            let old = original.pose(swing);
            let now = threshold.pose(swing);
            assert_eq!(old.translation.xz(), now.translation.xz());
            assert_eq!((old.rotation, old.scale), (now.rotation, now.scale));
            assert_eq!(now.translation.y, threshold.sill.y);
        }
        assert_eq!(original.latch().xz(), threshold.latch().xz());
        eprintln!(
            "M2_HOUSE {profile:?} node={node} frame={:.9} sill={:.9} max_local_y={maxima:?} grade={grade:?} samples={} range={:?} doors={} windows={} transitions={:?}",
            p.datum_y,
            seat.sill_y,
            p.samples,
            p.range,
            cuts.iter()
                .flatten()
                .filter(|o| o.kind == OpeningKind::HomeDoor)
                .count(),
            cuts.iter()
                .flatten()
                .filter(|o| matches!(o.kind, OpeningKind::Window { .. }))
                .count(),
            pad.approaches
        );
        assert_eq!(threshold.node, node);
        assert!(doors.insert(HOUSE + number as u32, threshold).is_none());
        selected.push(p);
    }
    Addresses {
        plans: selected,
        doors,
    }
}

pub(super) fn balcony(city: &CityPlan) -> [Vec3; 2] {
    // Measured box from the real deck constructor. The controller must
    // find exactly this collider in the rebuilt scene before any lift.
    let house = city.buildings.iter().find(|b| b.id == "omb_f0082").unwrap();
    assert_eq!(
        city::stable_hash(&format!("balcony-{}-2", house.id)),
        0xd70d17e0
    );
    [
        Vec3::new(-319.594391, 3.150000095, -98.562431),
        Vec3::new(-314.047394, 3.25, -97.258888),
    ]
}

pub(super) fn fit(
    city: &CityPlan,
    nav: &NavData,
    field: &Terrain,
    street: &StreetSurface,
    mut selected: Addresses,
    balcony: [Vec3; 2],
    scope: Scope,
    profile: Profile,
) -> (Vec<Shell>, Vec<Frontage>, Vec<Frontage>) {
    let mut neighbours = Vec::new();
    let mut refused = 0;
    let mut entrances = Vec::new();
    let mut used = BTreeSet::new();
    let mut shells = Vec::new();
    for &plot in &row::BLOCK {
        let key = plot.building.to_owned();
        if scope == Scope::Control && !key.starts_with("omb_f") {
            continue;
        }
        let house = city.buildings.iter().find(|b| b.id == key).unwrap();
        let polygon: Vec<_> = house
            .polygon
            .iter()
            .copied()
            .map(Vec2::from_array)
            .collect();
        let id = plot.solid;
        let Some(p) = selected.plans.iter().find(|p| p.building == key) else {
            assert_eq!(scope, Scope::Control);
            // Keep the rest of the block physically present with its
            // original footprint. No approval of a foundation is implied.
            let position = nav.node_xz(nav.door(&key).expect("known neighbour").node);
            let lift = field.sample(position).unwrap()[0] as f32;
            let bottom = polygon
                .iter()
                .map(|q| field.sample(q.as_dvec2().to_array()).unwrap()[0] as f32)
                .fold(lift, f32::min);
            shells.push(Shell {
                id,
                polygon,
                lift,
                bottom,
            });
            continue;
        };
        let mut assignments = Vec::new();
        for line in &p.boundaries {
            assert_eq!(line.solid, id);
            let c = street.boundary(line.key.support, line.key.id).unwrap();
            assert_eq!(c.parts.len() + 1, c.corners.len());
            for part in &c.parts {
                let slot = part
                    .forward
                    .xor(part.reverse)
                    .expect("single side of house hole");
                assert!(used.insert((slot.triangle, slot.edge)));
                assignments.push(f::Assignment {
                    slot,
                    owner: f::Owner::House(id),
                });
            }
        }
        let lift = p.datum_y as f32;
        let [lo, hi] = balcony;
        let rectangle =
            [[lo.x, lo.z], [hi.x, lo.z], [hi.x, hi.z], [lo.x, hi.z]].map(|q| q.map(f64::from));
        // No guessed Span joining the endpoints through f32 jamb stations.
        // The entire physical box remains an obstacle, including the part
        // over the shell. Its underside is tested independently by the body.
        let obstacles = [f::Obstacle {
            solid: BALCONY,
            outline: &rectangle,
            world_y: [f64::from(lo.y + lift), f64::from(hi.y + lift)],
        }];
        let ids = p.nearby(street);
        let view = f::SurfaceView {
            vertices: street.vertices(),
            triangles: street.triangles(),
            nearby: Some(&ids),
            boundaries: &street.boundaries().collect::<Vec<_>>(),
            assignments: &assignments,
            obstacles: if plot.node == 1032 { &obstacles } else { &[] },
        };
        let base = if scope == Scope::Display {
            let (f, conflict) = row::fit_display(p, &view, profile);
            refused += usize::from(conflict);
            f
        } else {
            f::fit(p, &view).unwrap_or_else(|e| panic!("foundation {key}: {e:?}"))
        };
        assert_eq!(base.seats.len(), 1);
        let seat = &base.seats[0];
        assert_eq!(seat.solid, id);
        let triangles: usize = base.faces.iter().map(|face| face.triangles().count()).sum();
        let threshold = selected.doors.remove(&id).expect("planned facade");
        assert_eq!(threshold.node, plot.node);
        let target = match p.pads.as_slice() {
            [pad] => {
                let stop = pad.stop.unwrap();
                let point = street.point_on(STREET, stop.xz).unwrap();
                assert_eq!(point.world_y as f32, lift);
                assert_eq!(threshold.node, stop.node);
                assert_eq!(threshold.sill.y, pad.door.unwrap().sill_y as f32);
                &mut entrances
            }
            [] if scope == Scope::Display => &mut neighbours,
            _ => panic!("invalid landing set {key}"),
        };
        eprintln!(
            "M2_FIT {key} id={id} patches={} wall_parts={} faces={triangles} seat={seat:?} clearance={:?}",
            base.checked_triangles,
            assignments.len(),
            base.min_clearance
        );
        shells.push(Shell {
            id,
            polygon,
            lift,
            bottom: seat.lowest_y.min(lift),
        });
        assert!(base.faces.iter().all(|face| face.solid == id));
        target.push(Frontage {
            building: key,
            solid: id,
            datum_y: p.datum_y,
            threshold,
            fit: base,
        });
    }
    assert!(selected.doors.is_empty());
    if scope == Scope::Display {
        assert_eq!(neighbours.len(), 12);
        assert_eq!(
            refused,
            match profile {
                Profile::Flat => 0,
                Profile::A => 5,
                Profile::B => 11,
            }
        );
        eprintln!(
            "M2_DISPLAY_REFUSALS {profile:?} rejected={refused} walls={} pads={}",
            used.len(),
            entrances.len()
        );
    }
    (shells, entrances, neighbours)
}
